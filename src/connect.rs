//! Get from "let them cook" to a working local model without asking anyone for a port number.
//!
//! Only programs known to serve local models are looked up, and only on this computer.
//! The desktop app starts what is already here by itself, unless somebody switched it off or
//! the computer is busy with something else. Nothing is downloaded unasked.
use crate::{
    local,
    projects::quietly,
    weights::{self, Weights},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    env,
    io::{BufRead, BufReader},
    net::{Ipv4Addr, TcpListener},
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::{Mutex, OnceLock},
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
/// Is this a bad moment? Loading a model next to a game or another model can bring a computer
/// to its knees, so nothing starts there by itself.
fn busy() -> bool {
    let room = if cfg!(windows) {
        output(
            "powershell",
            &[
                "-NoProfile",
                "-Command",
                "$m = Get-CimInstance Win32_OperatingSystem; \"MemTotal: $($m.TotalVisibleMemorySize)\"; \"MemAvailable: $($m.FreePhysicalMemory)\"",
            ],
        )
    } else {
        // Only Linux has it.
        std::fs::read_to_string("/proc/meminfo").unwrap_or_default()
    };
    full(&room)
        || crowded(&output(
            "nvidia-smi",
            &[
                "--query-gpu=memory.used,memory.total",
                "--format=csv,noheader,nounits",
            ],
        ))
}
/// More than three quarters of the ordinary memory is taken.
fn full(info: &str) -> bool {
    let find = |name: &str| -> Option<u64> {
        let line = info.lines().find_map(|l| l.strip_prefix(name))?;
        line.split_whitespace().next()?.parse().ok()
    };
    match (find("MemAvailable:"), find("MemTotal:")) {
        (Some(free), Some(total)) => free * 4 < total,
        _ => false,
    }
}
/// Windows and a browser take a gigabyte or two. A quarter of the biggest card is more than that.
fn crowded(list: &str) -> bool {
    let cards = list.lines().filter_map(|l| {
        let (used, total) = l.split_once(',')?;
        Some((
            total.trim().parse::<u64>().ok()?,
            used.trim().parse::<u64>().ok()?,
        ))
    });
    cards.max().is_some_and(|(total, used)| used * 4 > total)
}
/// The biggest card counts. A 24 GB card reports slightly less than that.
fn largest(list: &str) -> Option<u32> {
    list.lines()
        .filter_map(|l| l.trim().parse::<u32>().ok())
        .max()
        .map(|mb| mb.div_ceil(1024))
}
/// Models that wrote usable notes in `evals`, best first.
const PROVEN: [&str; 7] = [
    "qwen4:35b-a3b",
    "gemma4:26b",
    "qwen3.8:27b",
    "gemma4:12b",
    "qwen3.5:9b",
    "gemma4:e4b",
    "gemma4",
];
/// Models built for some other job.
const UNSUITABLE: [&str; 16] = [
    "embed",
    "guard",
    "coder",
    "code",
    "ocr",
    "rerank",
    "minilm",
    "bge",
    "math",
    "base",
    "translat",
    "hy-mt",
    "flux",
    "image",
    "diffusion",
    "tts",
];
/// Somebody else's version of a proven model. It is there to be picked, never assumed.
const ALTERED: [&str; 6] = [
    "uncensored",
    "abliterated",
    "heretic",
    "unbound",
    "distill",
    "lora",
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
    /// Something else needs the computer, and nobody asked for this start.
    Busy,
    NotInstalled,
    NoModels {
        port: u16,
    },
    WouldNotStart(String),
}
impl Trouble {
    pub fn next_step(&self) -> String {
        match self {
            Self::Busy => "This computer is busy with something else. They start by themselves when there is room.".into(),
            Self::NotInstalled => "The team thinks with a model on this computer, and there is none yet. Install Ollama from ollama.com/download, then try again. Ideate handles the rest. A coding agent such as Claude Code or Codex can stand in for it too.".into(),
            Self::NoModels { .. } => "Ollama is running but has no model that can write. Download one to start.".into(),
            Self::WouldNotStart(why) => format!("The local model server did not start. Open Ollama or update llama.cpp, then try again. {why}"),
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

/// Every model server on this computer, with whatever it offers.
fn servers() -> Vec<(u16, Vec<String>)> {
    let ask = |ports: Vec<u16>| -> Vec<_> {
        ports
            .into_iter()
            .filter_map(|port| Some((port, local::inventory_at(port)?)))
            .collect()
    };
    let asked = local::text_port();
    // An explicit choice wins. Only guess when nobody made one.
    if asked != USUAL_PORT {
        let own = own_port().filter(|p| *p != asked);
        let found = ask([asked].into_iter().chain(own).collect());
        if found.iter().any(|(port, _)| *port == asked) {
            return found;
        }
    }
    let mut ports: Vec<_> = open_ports().into_iter().collect();
    // Ask the usual port first when it is known to be open, and last when it is a guess.
    ports.sort_by_key(|p| *p != USUAL_PORT);
    if !ports.contains(&USUAL_PORT) {
        ports.push(USUAL_PORT);
    }
    ask(ports)
}
/// The server with the best writer on it, or failing that one without any.
pub fn find() -> Option<(u16, Vec<String>)> {
    let mut found = servers();
    let all: Vec<_> = found.iter().flat_map(|(_, m)| m).cloned().collect();
    let best = choose(&all);
    let at = found
        .iter()
        .position(|(_, m)| best.as_ref().is_some_and(|b| m.contains(b)))
        .or_else(|| found.iter().position(|(_, m)| !m.is_empty()));
    (!found.is_empty()).then(|| found.swap_remove(at.unwrap_or(0)))
}

/// What to call a model in front of people. Servers may announce a whole path.
pub fn label(model: &str) -> &str {
    let name = model.strip_prefix("llamacpp:").unwrap_or(model);
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
    name.strip_suffix(".gguf").unwrap_or(name)
}
/// `gemma4:26b` and `gemma-4-26B-A4B-it-Q4_K_M` start with the same letters and digits.
fn plain(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}
/// Where a model stands among the proven ones. Lower is better.
fn rank(model: &str) -> Option<usize> {
    let name = plain(label(model));
    if !suits(model) || ALTERED.iter().any(|word| name.contains(word)) {
        return None;
    }
    let at = PROVEN
        .iter()
        .position(|good| name.starts_with(&plain(good)))?;
    // As a file, a third of Qwen4 waits on disk. Ollama wants all of it in memory, and where
    // that does not fit it writes at a fifth of the speed.
    let slow = at == 0 && !model.starts_with("llamacpp:") && !vast();
    Some(if slow { PROVEN.len() } else { at })
}
/// Enough graphics memory for the largest pick. Asked once, because windows are drawn often.
fn vast() -> bool {
    static VAST: OnceLock<bool> = OnceLock::new();
    *VAST.get_or_init(|| memory().is_some_and(|gb| gb >= PICKS[0].memory))
}
fn suits(model: &str) -> bool {
    let name = label(model).to_ascii_lowercase();
    !UNSUITABLE.iter().any(|bad| name.contains(bad))
}
/// The best installed writer. A known good one, or failing that the first general model.
pub fn choose(models: &[String]) -> Option<String> {
    models
        .iter()
        .filter(|m| rank(m).is_some())
        .min_by_key(|m| rank(m))
        .or_else(|| models.iter().find(|m| suits(m)))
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

/// A server that Ideate started.
struct Own {
    port: u16,
    /// Gone while a model file makes room for the artist.
    child: Option<Child>,
    file: Option<(PathBuf, Weights)>,
}
static SERVER: Mutex<Option<Own>> = Mutex::new(None);
fn own_port() -> Option<u16> {
    let server = SERVER.lock().ok()?;
    server.as_ref().map(|own| own.port)
}

fn start(program: &Path) -> Result<u16, String> {
    let port = free_port().ok_or("No free port.")?;
    let child = quietly(program)
        .arg("serve")
        .env("OLLAMA_HOST", format!("127.0.0.1:{port}"))
        // Leave half-finished downloads alone. They belong to the person, not to Ideate.
        .env("OLLAMA_NOPRUNE", "1")
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    own(port, child, None);
    answered(port, 20)
}
fn load(program: &Path, weights: &Weights) -> Result<u16, String> {
    // The usual port belongs to Ollama, which may still want it.
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    drop(listener);
    // Two models do not fit on one card.
    stop();
    clear_easel(weights);
    let child = weights::serve(program, weights, port)?;
    own(port, child, Some((program.to_owned(), weights.clone())));
    answered(port, 180)
}
/// The artist keeps 5 GB on the card. Most cards cannot hold both.
fn clear_easel(weights: &Weights) {
    if !memory().is_some_and(|gb| weights.fits(Some(gb.saturating_sub(5)))) {
        crate::studio::stop();
    }
}
fn own(port: u16, child: Child, file: Option<(PathBuf, Weights)>) {
    stop();
    if let Ok(mut server) = SERVER.lock() {
        *server = Some(Own {
            port,
            child: Some(child),
            file,
        });
    }
}
/// Wait until a new server answers. Loading a big file takes a while.
fn answered(port: u16, seconds: u64) -> Result<u16, String> {
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(seconds) {
        if local::inventory_at(port).is_some() {
            return Ok(port);
        }
        let running = SERVER.lock().is_ok_and(|mut s| {
            s.as_mut()
                .and_then(|own| own.child.as_mut())
                .is_some_and(|c| matches!(c.try_wait(), Ok(None)))
        });
        if !running {
            stop();
            return Err("It closed straight away.".into());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    stop();
    Err(format!("It did not answer within {seconds} seconds."))
}
fn end(child: &mut Option<Child>) {
    if let Some(mut child) = child.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}
/// Stop a server that Ideate started. One that was already running is left alone.
pub fn stop() {
    if let Ok(mut server) = SERVER.lock()
        && let Some(mut own) = server.take()
    {
        end(&mut own.child);
    }
}
/// Give back the graphics memory of a model file that Ideate loaded.
pub(crate) fn park(port: u16) {
    if let Ok(mut server) = SERVER.lock()
        && let Some(own) = server.as_mut().filter(|o| o.port == port)
        && own.file.is_some()
    {
        end(&mut own.child);
    }
}
/// Load a parked model again. Anything else is ready as it is.
pub fn ready(port: u16) -> Result<(), String> {
    {
        let mut server = SERVER.lock().map_err(|e| e.to_string())?;
        let Some(own) = server.as_mut().filter(|o| o.port == port) else {
            return Ok(());
        };
        let Some((program, weights)) = own.file.as_ref().filter(|_| own.child.is_none()) else {
            return Ok(());
        };
        clear_easel(weights);
        own.child = Some(weights::serve(program, weights, port)?);
    }
    answered(port, 180).map(|_| ())
}

/// Model files that could write here, and the program to run them. `prefer` may be too big.
pub fn files(prefer: &str) -> Option<(PathBuf, Vec<Weights>)> {
    let (program, mut files) = weights::look()?;
    let room = memory();
    files.retain(|f| f.model() == prefer || (f.fits(room) && suits(&f.name)));
    Some((program, files))
}

/// Everything the writers need. `prefer` keeps an earlier choice of model if it is still there.
/// Unless somebody asked for it, whatever else the computer is doing comes first.
pub fn connect(prefer: &str, asked: bool) -> Result<Link, Trouble> {
    if !asked && busy() {
        return Err(Trouble::Busy);
    }
    let mut servers = servers();
    let (program, mut files) = files(prefer).unwrap_or_default();
    let mut started = false;
    // A proven file is enough. Otherwise see what Ollama has.
    let enough = files
        .iter()
        .any(|f| f.model() == prefer || rank(&f.name).is_some());
    if servers.is_empty() && !enough {
        match installed() {
            Some(ollama) => {
                let port = start(&ollama).map_err(Trouble::WouldNotStart)?;
                started = true;
                servers.push((port, local::inventory_at(port).unwrap_or_default()));
            }
            None if files.is_empty() => return Err(Trouble::NotInstalled),
            None => {}
        }
    }
    let empty = servers.first().map(|(port, _)| *port);
    let mut wanted = prefer.to_owned();
    loop {
        let mut models: Vec<String> = servers.iter().flat_map(|(_, m)| m).cloned().collect();
        for file in &files {
            if !models.contains(&file.model()) {
                models.push(file.model());
            }
        }
        let model = models
            .iter()
            .find(|m| **m == wanted)
            .cloned()
            .or_else(|| choose(&models))
            .ok_or(empty.map_or(Trouble::NotInstalled, |port| Trouble::NoModels { port }))?;
        let link = |port, started| Link {
            port,
            models: models.clone(),
            model: model.clone(),
            started,
        };
        if let Some((port, _)) = servers.iter().find(|(_, m)| m.contains(&model)) {
            return Ok(link(*port, started));
        }
        let at = files.iter().position(|f| f.model() == model);
        let file = files.remove(at.unwrap_or_default());
        match load(&program, &file) {
            Ok(port) => return Ok(link(port, true)),
            // Too old a llama.cpp or a damaged file. There may be something else.
            Err(why) if servers.is_empty() && files.is_empty() => {
                return Err(Trouble::WouldNotStart(why));
            }
            Err(_) => wanted.clear(),
        }
    }
}

/// A model that is already here and has done better than the one in use.
pub fn better<'a>(models: &'a [String], model: &str) -> Option<&'a String> {
    let best = models
        .iter()
        .filter(|m| rank(m).is_some())
        .min_by_key(|m| rank(m))?;
    rank(model)
        .is_none_or(|now| rank(best) < Some(now))
        .then_some(best)
}

/// Where to ask for downloads. The current model may be a file with a server of its own.
pub fn downloader(port: u16) -> Result<u16, String> {
    [port]
        .into_iter()
        .chain(open_ports())
        .chain([USUAL_PORT])
        .find(|p| local::is_ollama(*p))
        .ok_or_else(|| "Downloads go through Ollama. Open it and try again.".into())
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
    fn a_computer_that_is_busy_is_left_alone() {
        let linux = "MemTotal:       65000000 kB\nMemFree: 1 kB\nMemAvailable:   7000000 kB\n";
        assert!(full(linux) && !full(&linux.replace("7000000", "40000000")) && !full(""));
        assert!(!crowded("1400, 24564\n"));
        assert!(crowded("11747, 24564\n"));
        // The small card next to the big one does not matter, and no answer is no reason to wait.
        assert!(!crowded("7000, 8192\n900, 24564\n"));
        assert!(!crowded("") && !crowded("[N/A], 24564\n"));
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
        // A file counts the same as the model it holds, wherever it is kept.
        let file = "llamacpp:D:\\codebase\\gemma-4-26B-A4B-it-UD-Q4_K_M.gguf";
        assert_eq!(pick(&["mistral:7b", file]), file);
        assert_eq!(label(file), "gemma-4-26B-A4B-it-UD-Q4_K_M");
        assert_eq!(label("gemma4:26b"), "gemma4:26b");
        assert_eq!(
            pick(&["llamacpp:flux-2-klein-9b", "llamacpp:Hy-MT3-7B"]),
            ""
        );
        let altered = "llamacpp:gemma-4-26B-A4B-uncensored";
        assert_eq!(pick(&[altered, "gemma4:12b"]), "gemma4:12b");
        let here = [altered, file].map(str::to_owned);
        assert_eq!(better(&here, "mistral:7b"), Some(&here[1]));
        assert_eq!(better(&here, "gemma4:26b"), None);
        let qwen = "llamacpp:Qwen4-35B-A3B-UD-IQ4_XS";
        assert_eq!(pick(&["gemma4:26b", qwen]), qwen);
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

        // A program that does not know the options closes at once, as an old llama.cpp does.
        let weights = Weights {
            name: "broken".into(),
            path: "nowhere.gguf".into(),
            needs: 1,
        };
        let began = Instant::now();
        let result = load(&env::current_exe().unwrap(), &weights);
        assert_eq!(result, Err("It closed straight away.".into()));
        assert!(began.elapsed() < Duration::from_secs(15) && own_port().is_none());
        // Nothing of ours is there, so there is nothing to put away or fetch back.
        park(1);
        assert_eq!(ready(1), Ok(()));
        stop();
    }

    /// Runs a second server beside any that is already up, so it is opt-in.
    #[test]
    fn opt_in_start_an_installed_server() {
        if env::var("IDEATE_TEST_START_OLLAMA").as_deref() != Ok("1") {
            return;
        }
        let port = start(&installed().unwrap()).unwrap();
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
