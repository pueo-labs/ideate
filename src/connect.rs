//! Get from "AI on" to a working local model without asking anyone for a port number.
//!
//! Only programs known to serve local models are looked up, and only on this computer.
//! Nothing here runs until somebody turns AI on, and nothing is downloaded unasked.
use crate::{local, projects::quietly};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    env,
    io::{BufRead, BufReader},
    net::{Ipv4Addr, TcpListener},
    path::PathBuf,
    process::{Child, Stdio},
    sync::Mutex,
    time::{Duration, Instant},
};

const USUAL_PORT: u16 = 11434;
/// A model worth downloading, for a computer with at least this much graphics memory in GB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pick {
    pub memory: u32,
    pub model: &'static str,
    pub size: &'static str,
}
/// Largest first. Sizes are downloads from ollama.com, checked 2026-12-24. Each leaves room for
/// what a workshop needs to keep in mind.
pub const PICKS: [Pick; 5] = [
    Pick {
        memory: 40,
        model: "qwen4:35b-a3b",
        size: "37 GB",
    },
    Pick {
        memory: 20,
        model: "gemma4:26b",
        size: "16 GB",
    },
    Pick {
        memory: 11,
        model: "gemma4:12b",
        size: "7.7 GB",
    },
    Pick {
        memory: 7,
        model: "qwen3.5:9b",
        size: "6.6 GB",
    },
    Pick {
        memory: 0,
        model: "qwen3.5:4b",
        size: "3.3 GB",
    },
];
/// What to offer somebody who has nothing installed.
pub fn pick(memory: Option<u32>) -> Pick {
    let memory = memory.unwrap_or(8);
    *PICKS
        .iter()
        .find(|p| memory >= p.memory)
        .unwrap_or(&PICKS[PICKS.len() - 1])
}
/// Graphics memory in GB, if the system says. Apple shares one pool, and part of it stays free.
pub fn memory() -> Option<u32> {
    if cfg!(target_os = "macos") {
        let bytes: u64 = output("sysctl", &["-n", "hw.memsize"])
            .trim()
            .parse()
            .ok()?;
        return u32::try_from((bytes >> 30) * 2 / 3).ok();
    }
    let list = output(
        "nvidia-smi",
        &["--query-gpu=memory.total", "--format=csv,noheader,nounits"],
    );
    largest(&list)
}
/// The biggest card counts. A 24 GB card reports slightly less than that.
fn largest(list: &str) -> Option<u32> {
    list.lines()
        .filter_map(|l| l.trim().parse::<u32>().ok())
        .max()
        .map(|mb| mb.div_ceil(1024))
}
/// Models that wrote usable notes in `evals`, best first.
const PROVEN: [&str; 6] = [
    "gemma4:26b",
    "qwen3.8:27b",
    "gemma4:12b",
    "qwen3.5:9b",
    "gemma4:e4b",
    "gemma4",
];
/// Models built for some other job.
const UNSUITABLE: [&str; 10] = [
    "embed", "guard", "coder", "code", "ocr", "rerank", "minilm", "bge", "math", "base",
];

#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub port: u16,
    pub models: Vec<String>,
    pub model: String,
    /// Ideate started the server and will stop it again.
    pub started: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Trouble {
    NotInstalled,
    NoModels { port: u16 },
    WouldNotStart(String),
}
impl Trouble {
    pub fn next_step(&self) -> String {
        match self {
            Self::NotInstalled => "Install Ollama from ollama.com/download, then turn AI on again. Ideate handles the rest.".into(),
            Self::NoModels { .. } => "Ollama is running but has no model that can write. Download one to start.".into(),
            Self::WouldNotStart(why) => format!("Ollama is installed but did not start. Open the Ollama app and turn AI on again. {why}"),
        }
    }
    /// Something to paste into an assistant that can run commands. It names no paths or people.
    pub fn help_prompt(&self) -> String {
        format!(
            "Help me connect a local model to Ideate, an offline idea generator.\nComputer: {} {}\nWhat Ideate found: {}\nWhat it needs: Ollama or llama.cpp answering on 127.0.0.1, on any port, with at least one model that writes text. {} is a good first one here, {}.\nIdeate looks at OLLAMA_HOST, then at ports opened by ollama or llama-server, then at {USUAL_PORT}. If something else holds that port, Ollama can use another through OLLAMA_HOST.\nCheck with `ideate models`. Keep the server on 127.0.0.1, ask me before downloading anything, and do not change reserved ports or firewall rules.",
            env::consts::OS,
            env::consts::ARCH,
            self.next_step(),
            pick(memory()).model,
            pick(memory()).size
        )
    }
}
impl std::fmt::Display for Trouble {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.next_step())
    }
}

fn output(program: &str, args: &[&str]) -> String {
    quietly(program)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

fn serves_models(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.starts_with("ollama") || name.starts_with("llama-se")
}
/// A listener reachable at 127.0.0.1.
fn local_port(address: &str) -> Option<u16> {
    let (host, port) = address.rsplit_once(':')?;
    matches!(host, "127.0.0.1" | "0.0.0.0" | "*" | "[::]")
        .then(|| port.parse().ok())
        .flatten()
}
/// `tasklist` in CSV form, then `netstat -ano`. The state column is translated on some
/// systems, so a listener is recognized by its empty remote address.
fn windows_ports(tasks: &str, sockets: &str) -> BTreeSet<u16> {
    let owners: BTreeSet<_> = tasks
        .lines()
        .filter_map(|l| {
            let mut cells = l.trim().trim_matches('"').split("\",\"");
            let name = cells.next()?;
            serves_models(name).then(|| cells.next()).flatten()
        })
        .collect();
    sockets
        .lines()
        .filter_map(|l| {
            let cells: Vec<_> = l.split_whitespace().collect();
            let [_, here, there, .., owner] = cells[..] else {
                return None;
            };
            (there == "0.0.0.0:0" && owners.contains(owner))
                .then(|| local_port(here))
                .flatten()
        })
        .collect()
}
/// `lsof -nP -iTCP -sTCP:LISTEN`
fn unix_ports(sockets: &str) -> BTreeSet<u16> {
    sockets
        .lines()
        .filter(|l| serves_models(l))
        .filter_map(|l| l.split_whitespace().rev().find_map(local_port))
        .collect()
}
fn open_ports() -> BTreeSet<u16> {
    if cfg!(windows) {
        windows_ports(
            &output("tasklist", &["/FO", "CSV", "/NH"]),
            &output("netstat", &["-ano", "-p", "TCP"]),
        )
    } else {
        unix_ports(&output("lsof", &["-nP", "-iTCP", "-sTCP:LISTEN"]))
    }
}

/// The first port with a model server behind it, with whatever models it offers.
fn search(ports: impl IntoIterator<Item = u16>) -> Option<(u16, Vec<String>)> {
    let mut empty = None;
    for port in ports {
        if let Some(models) = local::inventory_at(port) {
            if !models.is_empty() {
                return Some((port, models));
            }
            empty.get_or_insert((port, models));
        }
    }
    empty
}
pub fn find() -> Option<(u16, Vec<String>)> {
    let asked = local::text_port();
    // An explicit choice wins. Only guess when nobody made one.
    if asked != USUAL_PORT
        && let Some(found) = search([asked])
    {
        return Some(found);
    }
    let mut ports: Vec<_> = open_ports().into_iter().collect();
    // Ask the usual port first when it is known to be open, and last when it is a guess.
    ports.sort_by_key(|p| *p != USUAL_PORT);
    if !ports.contains(&USUAL_PORT) {
        ports.push(USUAL_PORT);
    }
    search(ports)
}

/// The best installed writer. A known good one, or failing that the first general model.
pub fn choose(models: &[String]) -> Option<String> {
    let suits = |m: &&String| {
        let name = m.to_ascii_lowercase();
        !UNSUITABLE.iter().any(|bad| name.contains(bad))
    };
    PROVEN
        .iter()
        .find_map(|good| models.iter().filter(suits).find(|m| m.starts_with(good)))
        .or_else(|| models.iter().find(suits))
        .cloned()
}

fn installed() -> Option<PathBuf> {
    let file = format!("ollama{}", env::consts::EXE_SUFFIX);
    let path = env::var_os("PATH").unwrap_or_default();
    let usual = [
        env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("Programs").join("Ollama")),
        Some("/usr/local/bin".into()),
        Some("/opt/homebrew/bin".into()),
        Some("/Applications/Ollama.app/Contents/Resources".into()),
    ];
    env::split_paths(&path)
        .chain(usual.into_iter().flatten())
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(&file))
        .find(|p| p.is_file())
}
/// The usual port if this computer allows it. Windows sometimes reserves it, and then any
/// free one will do.
fn free_port() -> Option<u16> {
    [USUAL_PORT, 0].into_iter().find_map(|port| {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).ok()?;
        Some(listener.local_addr().ok()?.port())
    })
}

static SERVER: Mutex<Option<Child>> = Mutex::new(None);

fn start(program: PathBuf) -> Result<u16, String> {
    let port = free_port().ok_or("No free port.")?;
    let child = quietly(program)
        .arg("serve")
        .env("OLLAMA_HOST", format!("127.0.0.1:{port}"))
        // Leave half-finished downloads alone. They belong to the person, not to Ideate.
        .env("OLLAMA_NOPRUNE", "1")
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    if let Ok(mut server) = SERVER.lock() {
        *server = Some(child);
    }
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(20) {
        if local::inventory_at(port).is_some() {
            return Ok(port);
        }
        let ended = SERVER.lock().is_ok_and(|mut s| {
            s.as_mut()
                .is_some_and(|c| matches!(c.try_wait(), Ok(Some(_))))
        });
        if ended {
            return Err("It closed straight away.".into());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    stop();
    Err("It did not answer within 20 seconds.".into())
}
/// Stop a server that Ideate started. One that was already running is left alone.
pub fn stop() {
    if let Ok(mut server) = SERVER.lock()
        && let Some(mut child) = server.take()
    {
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Everything "AI on" needs. `prefer` keeps an earlier choice of model if it is still there.
pub fn connect(prefer: &str) -> Result<Link, Trouble> {
    let mut started = false;
    let (port, models) = match find() {
        Some(found) => found,
        None => {
            let program = installed().ok_or(Trouble::NotInstalled)?;
            let port = start(program).map_err(Trouble::WouldNotStart)?;
            started = true;
            (port, local::inventory_at(port).unwrap_or_default())
        }
    };
    let model = models
        .iter()
        .find(|m| *m == prefer)
        .cloned()
        .or_else(|| choose(&models))
        .ok_or(Trouble::NoModels { port })?;
    Ok(Link {
        port,
        models,
        model,
        started,
    })
}

/// Fetch a model somebody asked for. Ollama keeps partial downloads, so trying again resumes.
pub fn download(port: u16, model: &str, progress: impl Fn(String)) -> Result<(), String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .timeout_connect(Some(Duration::from_secs(5)))
        .build()
        .into();
    let mut response = agent
        .post(format!("http://127.0.0.1:{port}/api/pull"))
        .header("Content-Type", "application/json")
        .send(json!({"model":model}).to_string().as_bytes())
        .map_err(|e| e.to_string())?;
    let mut done = false;
    for line in BufReader::new(response.body_mut().as_reader()).lines() {
        let row: Value = serde_json::from_str(&line.map_err(|e| e.to_string())?)
            .map_err(|_| "Ollama sent an unreadable reply")?;
        if let Some(error) = row["error"].as_str() {
            return Err(error.into());
        }
        done |= row["status"] == "success";
        progress(portion(&row));
    }
    done.then_some(())
        .ok_or_else(|| "The download stopped early. Try again to resume it.".into())
}
fn portion(row: &Value) -> String {
    match (row["completed"].as_u64(), row["total"].as_u64()) {
        (Some(have), Some(all)) if all > 0 => format!(
            "Downloading · {}% of {:.1} GB",
            have * 100 / all,
            all as f64 / 1e9
        ),
        _ => "Downloading · Getting ready".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    #[test]
    fn a_server_on_an_odd_port_is_found_by_its_program() {
        let tasks = "\"ollama app.exe\",\"505\",\"Console\",\"1\",\"50,516 K\"\n\"ollama.exe\",\"335\",\"Console\",\"1\",\"61,376 K\"\n\"other.exe\",\"77\",\"Console\",\"1\",\"9 K\"";
        let sockets = "  TCP    127.0.0.1:18426        0.0.0.0:0              LISTENING       335
  TCP    0.0.0.0:32347          0.0.0.0:0              ABH\u{d6}REN       505
  TCP    127.0.0.1:903          0.0.0.0:0              LISTENING       77
  TCP    192.168.1.5:5000       0.0.0.0:0              LISTENING       335
  TCP    127.0.0.1:18426        127.0.0.1:60000        ESTABLISHED     335";
        assert_eq!(
            windows_ports(tasks, sockets),
            BTreeSet::from([18426, 32347])
        );
        let unix = "COMMAND   PID USER   FD   TYPE DEVICE SIZE/OFF NODE NAME
ollama    812 me      3u  IPv4 0x1      0t0  TCP 127.0.0.1:18426 (LISTEN)
llama-ser 900 me      3u  IPv6 0x2      0t0  TCP *:8080 (LISTEN)
node      901 me      3u  IPv4 0x3      0t0  TCP 127.0.0.1:3000 (LISTEN)";
        assert_eq!(unix_ports(unix), BTreeSet::from([8080, 18426]));
        assert!(windows_ports("", "").is_empty() && unix_ports("").is_empty());
    }

    #[test]
    fn a_proven_writer_beats_a_bigger_stranger() {
        let pick = |names: &[&str]| {
            choose(&names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>()).unwrap_or_default()
        };
        assert_eq!(pick(&["llama3:70b", "gemma4:26b"]), "gemma4:26b");
        assert_eq!(pick(&["granite3-guardian:8b", "mistral:7b"]), "mistral:7b");
        assert_eq!(pick(&["llamacpp:studio"]), "llamacpp:studio");
        assert_eq!(pick(&["nomic-embed-text", "qwen2.5-coder:32b"]), "");
    }

    #[test]
    fn trouble_says_what_to_do_and_shares_nothing_private() {
        for trouble in [
            Trouble::NotInstalled,
            Trouble::NoModels { port: 1 },
            Trouble::WouldNotStart("It closed.".into()),
        ] {
            let prompt = trouble.help_prompt();
            assert!(prompt.contains(&trouble.to_string()));
            assert!(!prompt.contains(":\\") && !prompt.contains("/home"));
        }
        assert!(free_port().is_some_and(|p| p > 0));
        stop();
    }

    /// Runs a second server beside any that is already up, so it is opt-in.
    #[test]
    fn opt_in_start_an_installed_server() {
        if env::var("IDEATE_TEST_START_OLLAMA").as_deref() != Ok("1") {
            return;
        }
        let port = start(installed().unwrap()).unwrap();
        println!("started on {port}");
        assert!(local::inventory_at(port).is_some());
        stop();
        assert!(local::inventory_at(port).is_none());
    }

    #[test]
    fn downloads_report_progress_and_failures() {
        let run = |body: &'static str| {
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
            let port = listener.local_addr().unwrap().port();
            let server = std::thread::spawn(move || {
                let mut stream = listener.accept().unwrap().0;
                // Read the whole request, or closing the socket would cut the reply short.
                let mut request = String::new();
                while !request.contains("\"model\"") || !request.ends_with('}') {
                    let mut buffer = [0; 2048];
                    let n = stream.read(&mut buffer).unwrap();
                    request.push_str(std::str::from_utf8(&buffer[..n]).unwrap());
                }
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            });
            let seen = Mutex::new(vec![]);
            let result = download(port, "small", |s| seen.lock().unwrap().push(s));
            server.join().unwrap();
            (result, seen.into_inner().unwrap())
        };
        let (result, seen) = run(
            "{\"status\":\"pulling\",\"completed\":500000000,\"total\":2000000000}\n{\"status\":\"success\"}\n",
        );
        result.unwrap();
        assert_eq!(seen[0], "Downloading · 25% of 2.0 GB");
        assert!(run("{\"error\":\"no such model\"}\n").0.is_err());
        assert!(run("{\"status\":\"pulling\"}\n").0.is_err());
    }
}
