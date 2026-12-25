//! Concept art on this computer, without anybody setting up an image server.
//!
//! The pictures come from stable-diffusion.cpp, one native program, and FLUX.2 klein, an
//! Apache-licensed model that finishes in four steps. Both are downloaded only after somebody
//! asks, from fixed addresses, and are checked before use. An image server that is already
//! running is used instead.
use crate::{local, projects::quietly};
use sha2::{Digest, Sha256};
use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

/// Where other tools that speak the same language usually listen.
pub const USUAL_PORT: u16 = 7860;
pub const SIZE: &str = "5.2 GB";

struct Asset {
    name: &'static str,
    url: &'static str,
    bytes: u64,
    sha: &'static str,
}
const PAINTER: &str = "flux-2-klein-4b-Q4_0.gguf";
const READER: &str = "Qwen3-4B-Q4_K_M.gguf";
const FINISH: &str = "flux2-vae.safetensors";
const WEIGHTS: [Asset; 3] = [
    Asset {
        name: FINISH,
        url: "https://huggingface.co/black-forest-labs/FLUX.2-small-decoder/resolve/a3efc24f613ef42d9428af62fdbd6f5fd8856c4a/full_encoder_small_decoder.safetensors",
        bytes: 249_519_092,
        sha: "ea4273f02d1fafbf8e1d1c2cf6018ed8748652eb0bf34f2dd91171f16f15ab62",
    },
    Asset {
        name: READER,
        url: "https://huggingface.co/unsloth/Qwen3-4B-GGUF/resolve/22c9fc8a8c7700b76a1789366280a6a5a1ad1120/Qwen3-4B-Q4_K_M.gguf",
        bytes: 2_497_281_312,
        sha: "f6f851777709861056efcdad3af01da38b31223a3ba26e61a4f8bf3a2195813a",
    },
    Asset {
        name: PAINTER,
        url: "https://huggingface.co/leejet/FLUX.2-klein-4B-GGUF/resolve/3b1f5a9dc3abb32238b053aeb3d823c30afdacbd/flux-2-klein-4b-Q4_0.gguf",
        bytes: 2_460_378_560,
        sha: "d1023499ef3f2f82ff7c50e6778495195c1b6cc34835741778868428111f9ff4",
    },
];
/// The Vulkan builds run on cards from every maker.
fn program() -> Option<Asset> {
    macro_rules! build {
        ($file:literal, $bytes:literal, $sha:literal) => {
            Asset {
                name: "server.zip",
                url: concat!(
                    "https://github.com/leejet/stable-diffusion.cpp/releases/download/master-1307-0a45f1e/",
                    $file
                ),
                bytes: $bytes,
                sha: $sha,
            }
        };
    }
    match (env::consts::OS, env::consts::ARCH) {
        ("windows", "x86_64") => Some(build!(
            "sd-master-0a45f1e-bin-win-vulkan-x64.zip",
            32_977_078,
            "c5243240d92027d2b59e835e8e863d83bfad5494b2ba551707189767ef56b8f8"
        )),
        ("linux", "x86_64") => Some(build!(
            "sd-master-0a45f1e-bin-Linux-Ubuntu-24.04-x86_64-vulkan.zip",
            48_913_075,
            "1ad5020b26750e9002e33926f6bcf2f9b94e9c5c3c0e83c04da697ddec0c31e8"
        )),
        ("macos", "aarch64") => Some(build!(
            "sd-master-0a45f1e-bin-Darwin-macOS-26.7.3-arm64.zip",
            48_843_882,
            "01c76ce533a1b1071a6e9c790de6a48f0cbdf254b19f039948e4b94caa6b3b11"
        )),
        _ => None,
    }
}

/// Large files stay out of Documents, which is often synced.
pub fn folder() -> Option<PathBuf> {
    let base = |name: &str| {
        env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if let Some(dir) = base("IDEATE_STUDIO") {
        return Some(dir);
    }
    if cfg!(windows) {
        base("LOCALAPPDATA").map(|d| d.join("Ideate").join("studio"))
    } else if cfg!(target_os = "macos") {
        base("HOME").map(|d| d.join("Library/Application Support/Ideate/studio"))
    } else {
        base("XDG_DATA_HOME")
            .or_else(|| base("HOME").map(|d| d.join(".local/share")))
            .map(|d| d.join("ideate/studio"))
    }
}
/// Can this computer get the built-in one?
pub fn offered() -> bool {
    program().is_some() && folder().is_some()
}
fn whole(dir: &Path, asset: &Asset) -> bool {
    fs::metadata(dir.join(asset.name)).is_ok_and(|m| m.is_file() && m.len() == asset.bytes)
}
fn server(dir: &Path) -> Option<PathBuf> {
    let file = format!("sd-server{}", env::consts::EXE_SUFFIX);
    let top = dir.join("server");
    let inner = fs::read_dir(&top)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir());
    [top.clone()]
        .into_iter()
        .chain(inner)
        .map(|d| d.join(&file))
        .find(|p| p.is_file())
}
pub fn installed() -> bool {
    folder()
        .is_some_and(|dir| server(&dir).is_some() && WEIGHTS.iter().all(|asset| whole(&dir, asset)))
}

/// Fetch what is missing. A download that was cut off picks up where it stopped.
pub fn install(progress: impl Fn(String), stop: &AtomicBool) -> Result<(), String> {
    let dir = folder().ok_or("No folder for the model")?;
    let program = program().ok_or("There is no ready-made image program for this computer. Any server with the Stable Diffusion WebUI API works instead.")?;
    fs::create_dir_all(&dir).map_err(text)?;
    let parts: Vec<_> = [&program]
        .into_iter()
        .chain(&WEIGHTS)
        .filter(|a| !whole(&dir, a))
        .collect();
    let total: u64 = parts.iter().map(|a| a.bytes).sum();
    let mut before = 0;
    for asset in &parts {
        fetch(&dir, asset, stop, &|have| {
            let have = before + have;
            progress(format!(
                "Downloading the concept artist · {:.1} of {:.1} GB",
                have as f64 / 1e9,
                total as f64 / 1e9
            ));
        })?;
        before += asset.bytes;
    }
    if server(&dir).is_none() {
        progress("Unpacking".into());
        unpack(&dir)?;
    }
    if installed() {
        Ok(())
    } else {
        Err("Something is still missing. Try again.".into())
    }
}
fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn fetch(
    dir: &Path,
    asset: &Asset,
    stop: &AtomicBool,
    progress: &dyn Fn(u64),
) -> Result<(), String> {
    let part = dir.join(format!("{}.part", asset.name));
    let mut have = fs::metadata(&part).map_or(0, |m| m.len());
    if have > asset.bytes {
        fs::remove_file(&part).map_err(text)?;
        have = 0;
    }
    if have < asset.bytes {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .https_only(true)
            .timeout_connect(Some(Duration::from_secs(15)))
            .build()
            .into();
        let mut request = agent.get(asset.url).header("User-Agent", "Ideate");
        if have > 0 {
            request = request.header("Range", format!("bytes={have}-"));
        }
        let mut response = request.call().map_err(text)?;
        // A server that ignores the range starts over.
        if response.status() != 206 {
            have = 0;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(have == 0)
            .append(have > 0)
            .open(&part)
            .map_err(text)?;
        let mut from = response.body_mut().as_reader();
        let mut buffer = vec![0; 1 << 20];
        let mut told = Instant::now();
        loop {
            if stop.load(Ordering::Relaxed) {
                return Err(local::STOPPED.into());
            }
            let n = from.read(&mut buffer).map_err(text)?;
            if n == 0 {
                break;
            }
            have += n as u64;
            if have > asset.bytes {
                return Err(format!("{} is larger than expected", asset.name));
            }
            file.write_all(&buffer[..n]).map_err(text)?;
            if told.elapsed() > Duration::from_millis(300) {
                progress(have);
                told = Instant::now();
            }
        }
        file.sync_all().map_err(text)?;
    }
    if have < asset.bytes {
        return Err("The download was cut off. Try again to carry on.".into());
    }
    if digest(&part)? != asset.sha {
        let _ = fs::remove_file(&part);
        return Err(format!(
            "{} did not match its checksum and was thrown away",
            asset.name
        ));
    }
    fs::rename(part, dir.join(asset.name)).map_err(text)
}
fn digest(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(text)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 1 << 20];
    loop {
        let n = file.read(&mut buffer).map_err(text)?;
        if n == 0 {
            return Ok(format!("{:x}", hash.finalize()));
        }
        hash.update(&buffer[..n]);
    }
}
/// Every system Ideate runs on can already open a zip, so no library is needed for it.
fn unpack(dir: &Path) -> Result<(), String> {
    let zip = dir.join("server.zip");
    let to = dir.join("server");
    fs::create_dir_all(&to).map_err(text)?;
    let mut command = if cfg!(target_os = "linux") {
        let mut c = quietly("unzip");
        c.arg("-oq").arg(&zip).arg("-d").arg(&to);
        c
    } else {
        // Git for Windows brings another tar that cannot do this.
        let tar = env::var_os("SystemRoot").map_or_else(
            || PathBuf::from("/usr/bin/tar"),
            |root| PathBuf::from(root).join("System32").join("tar.exe"),
        );
        let mut c = quietly(tar);
        c.arg("-xf").arg(&zip).arg("-C").arg(&to);
        c
    };
    let done = command.stdout(Stdio::null()).status();
    if !done.is_ok_and(|s| s.success()) || server(dir).is_none() {
        return Err("Could not unpack the image program. On Linux, install unzip first.".into());
    }
    #[cfg(unix)]
    if let Some(program) = server(dir) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(program, fs::Permissions::from_mode(0o755)).map_err(text)?;
    }
    Ok(())
}

static SERVER: Mutex<Option<(Child, u16)>> = Mutex::new(None);

/// Something that can draw, as a port and whether it is the built-in one.
pub fn open(port: u16) -> Result<(u16, bool), String> {
    if let Ok(mut server) = SERVER.lock()
        && let Some((child, port)) = server.as_mut()
    {
        if matches!(child.try_wait(), Ok(None)) {
            return Ok((*port, true));
        }
        *server = None;
    }
    if local::draws(port) {
        return Ok((port, false));
    }
    start().map(|port| (port, true))
}
fn start() -> Result<u16, String> {
    let dir = folder().ok_or("No folder for the model")?;
    if !installed() {
        return Err("No image server is running.".into());
    }
    let program = server(&dir).ok_or("The image program is missing")?;
    let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).map_err(text)?;
    let port = listener.local_addr().map_err(text)?.port();
    drop(listener);
    let child = quietly(&program)
        .current_dir(&dir)
        .args([
            "--listen-ip",
            "127.0.0.1",
            "--listen-port",
            &port.to_string(),
        ])
        .arg("--diffusion-model")
        .arg(dir.join(PAINTER))
        .arg("--llm")
        .arg(dir.join(READER))
        .arg("--vae")
        .arg(dir.join(FINISH))
        // Hand the graphics card back as soon as a picture is done. The writers need it.
        .args(["--weight-residency-ttl", "4", "--cfg-scale", "1.0"])
        .stdout(Stdio::null())
        .spawn()
        .map_err(text)?;
    if let Ok(mut server) = SERVER.lock() {
        *server = Some((child, port));
    }
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(60) {
        if local::draws(port) {
            return Ok(port);
        }
        let ended = SERVER.lock().is_ok_and(|mut s| {
            s.as_mut()
                .is_some_and(|(c, _)| matches!(c.try_wait(), Ok(Some(_))))
        });
        if ended {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    stop();
    Err("The image program did not start. A newer graphics driver may help.".into())
}
/// Stop the server Ideate started. Somebody else's is left alone.
pub fn stop() {
    if let Ok(mut server) = SERVER.lock()
        && let Some((mut child, _)) = server.take()
    {
        let _ = child.kill();
        let _ = child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finished_download_is_checked_before_it_counts() {
        let dir = env::temp_dir().join(format!("ideate-studio-{}", crate::session::seed_now()));
        fs::create_dir_all(&dir).unwrap();
        let asset = |sha| Asset {
            name: "small.bin",
            url: "https://127.0.0.1:1/never",
            bytes: 3,
            sha,
        };
        let part = dir.join("small.bin.part");
        fs::write(&part, "abc").unwrap();
        let wrong = fetch(&dir, &asset("00"), &AtomicBool::new(false), &|_| {});
        assert!(wrong.unwrap_err().contains("checksum"));
        assert!(!part.exists() && !dir.join("small.bin").exists());
        fs::write(&part, "abc").unwrap();
        let good = asset("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        fetch(&dir, &good, &AtomicBool::new(false), &|_| {}).unwrap();
        assert!(whole(&dir, &good) && !part.exists());
        assert!(server(&dir).is_none());
        let inner = dir.join("server").join("build");
        fs::create_dir_all(&inner).unwrap();
        fs::write(
            inner.join(format!("sd-server{}", env::consts::EXE_SUFFIX)),
            "",
        )
        .unwrap();
        assert!(server(&dir).unwrap().starts_with(&inner));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn everything_comes_from_a_fixed_address() {
        for asset in WEIGHTS.iter().chain(program().iter()) {
            assert!(asset.url.starts_with("https://") && asset.sha.len() == 64);
            assert!(!asset.url.contains("/main/") && !asset.url.contains("latest"));
        }
    }
}
