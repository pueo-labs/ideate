//! Model files already on this computer, run with the llama.cpp that is already on it.
//!
//! Only the usual folders are looked in, and only once AI is on. Nothing is copied, changed or
//! downloaded, and no program is run except `llama-server` from one of the usual places.
use crate::projects::quietly;
use std::{
    collections::BTreeMap,
    env,
    fs::DirEntry,
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::mpsc,
    time::Duration,
};

/// How far down a models folder goes: publisher, model, size, and one to spare.
const DEEP: usize = 5;
const MANY: usize = 5000;
/// Smaller than this is a helper for some other model.
const SMALL: u64 = 1_500_000_000;
/// What the conversation and the screen need besides the model, in GB.
const SPARE: u64 = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Weights {
    /// The file name without its ending. The server announces itself under this name.
    pub name: String,
    pub path: PathBuf,
    /// Bytes that have to fit on the graphics card.
    pub needs: u64,
}
impl Weights {
    pub fn model(&self) -> String {
        format!("llamacpp:{}", self.name)
    }
    pub fn fits(&self, memory: Option<u32>) -> bool {
        memory.is_some_and(|gb| self.needs.div_ceil(1 << 30) + SPARE <= u64::from(gb))
    }
}

/// `model-00001-of-00003` is part 1 of 3 of `model`.
fn part(stem: &str) -> Option<(&str, u32, u32)> {
    let (rest, total) = stem.rsplit_once("-of-")?;
    let (name, number) = rest.rsplit_once('-')?;
    Some((name, number.parse().ok()?, total.parse().ok()?))
}
/// Turn a pile of files into models. Parts that are missing make a model unusable.
fn assemble(files: Vec<(PathBuf, u64)>) -> Vec<Weights> {
    let mut whole = Vec::new();
    // Folder, name and number of parts, then each part with its number and size.
    type Parts = Vec<(u32, PathBuf, u64)>;
    let mut split: BTreeMap<(PathBuf, String, u32), Parts> = BTreeMap::new();
    for (path, size) in files {
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()).map(str::to_owned) else {
            continue;
        };
        if let Some((name, number, total)) = part(&stem) {
            let folder = path.parent().map(Path::to_owned).unwrap_or_default();
            let parts = split.entry((folder, name.to_owned(), total)).or_default();
            parts.push((number, path, size));
        } else if size >= SMALL {
            let name = stem;
            whole.push(Weights {
                name,
                path,
                needs: size,
            });
        }
    }
    for ((_, name, total), mut parts) in split {
        parts.sort();
        if parts.len() != total as usize || parts[0].0 != 1 {
            continue;
        }
        // The last part of a Qwen4 file is a table of word pairs that stays in ordinary memory.
        let table = name.to_ascii_lowercase().starts_with("qwen4") && total > 1;
        let on_card = parts.len() - usize::from(table);
        whole.push(Weights {
            needs: parts[..on_card].iter().map(|p| p.2).sum(),
            path: parts.swap_remove(0).1,
            name,
        });
    }
    whole.retain(|w| {
        let name = w.name.to_ascii_lowercase();
        !["mmproj", "mtp-", "engram"]
            .iter()
            .any(|p| name.starts_with(p))
            && !w.name.chars().any(char::is_control)
    });
    whole.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.path.cmp(&b.path)));
    whole.dedup_by(|a, b| a.name == b.name);
    whole
}

fn hidden(entry: &DirEntry) -> bool {
    entry.file_name().to_string_lossy().starts_with('.')
}
fn walk(folder: &Path, deep: usize, left: &mut usize, files: &mut Vec<(PathBuf, u64)>) {
    let Ok(entries) = folder.read_dir() else {
        return;
    };
    for entry in entries.flatten() {
        if *left == 0 {
            return;
        }
        *left -= 1;
        let (path, Ok(kind)) = (entry.path(), entry.file_type()) else {
            continue;
        };
        if kind.is_dir() {
            if deep > 0 && !hidden(&entry) {
                walk(&path, deep - 1, left, files);
            }
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("gguf"))
            // Hugging Face keeps links to its files, so ask about what the link points at.
            && let Ok(meta) = path.metadata()
            && meta.is_file()
        {
            files.push((path, meta.len()));
        }
    }
}

/// Where people and the usual programs keep model files.
fn folders() -> Vec<PathBuf> {
    if let Some(chosen) = env::var_os("IDEATE_MODELS") {
        return vec![chosen.into()];
    }
    let mut found = Vec::new();
    if let Some(home) = env::home_dir() {
        for place in [
            "models",
            ".lmstudio/models",
            ".cache/lm-studio/models",
            ".cache/llama.cpp",
            ".cache/huggingface/hub",
        ] {
            found.push(home.join(place));
        }
    }
    if cfg!(windows) {
        found.extend(('C'..='Z').map(|drive| PathBuf::from(format!("{drive}:\\models"))));
    }
    found.retain(|f| f.is_dir());
    found
}

fn runners(models: &[PathBuf]) -> Vec<PathBuf> {
    let file = format!("llama-server{}", env::consts::EXE_SUFFIX);
    if let Some(chosen) = env::var_os("IDEATE_LLAMA_CPP").map(PathBuf::from) {
        return vec![if chosen.is_dir() {
            chosen.join(file)
        } else {
            chosen
        }];
    }
    let mut places: Vec<PathBuf> =
        env::split_paths(&env::var_os("PATH").unwrap_or_default()).collect();
    places.extend(["/usr/local/bin", "/opt/homebrew/bin"].map(PathBuf::from));
    // People unpack a release beside their models or in their home folder.
    let beside = models.iter().flat_map(|m| [m.clone(), m.join("runtime")]);
    for folder in beside.chain(env::home_dir()) {
        for entry in folder.read_dir().into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if name.starts_with("llama.cpp") || name.starts_with("llama-b") {
                places.push(entry.path());
                places.push(entry.path().join("build").join("bin"));
            }
        }
    }
    places
        .into_iter()
        .filter(|p| p.is_absolute())
        .map(|p| p.join(&file))
        .filter(|p| p.is_file())
        .collect()
}
/// `version: 1.1.1-dev (build 13171, commit 88405c1af)`, or `version: 8925 (0adede866)` before.
fn build(answer: &str) -> Option<u32> {
    let line = answer.lines().find(|l| l.starts_with("version:"))?;
    let number = line
        .split_once("build ")
        .map_or_else(|| line.trim_start_matches("version:").trim(), |(_, n)| n);
    let digits: String = number.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}
/// The newest one. New models need a recent build and old models run on any.
fn runner(models: &[PathBuf]) -> Option<PathBuf> {
    runners(models)
        .into_iter()
        .filter_map(|p| {
            let said = quietly(&p)
                .arg("--version")
                .stderr(Stdio::piped())
                .output()
                .ok()?;
            let text = [said.stderr, said.stdout].concat();
            Some((build(&String::from_utf8_lossy(&text))?, p))
        })
        .max()
        .map(|(_, p)| p)
}

/// Models this computer could run, and the program to run them with. A drive that does not
/// answer is not worth waiting for.
pub fn look() -> Option<(PathBuf, Vec<Weights>)> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let folders = folders();
        let mut files = Vec::new();
        for folder in &folders {
            walk(folder, DEEP, &mut { MANY }, &mut files);
        }
        let models = assemble(files);
        let found = if models.is_empty() {
            None
        } else {
            runner(&folders).map(|program| (program, models))
        };
        let _ = tx.send(found);
    });
    rx.recv_timeout(Duration::from_secs(8)).ok()?
}

/// Load one model. Only this computer can reach it.
pub fn serve(program: &Path, weights: &Weights, port: u16) -> Result<Child, String> {
    let mut command = quietly(program);
    command
        .arg("--model")
        .arg(&weights.path)
        .args(["--alias", &weights.name, "--host", "127.0.0.1"])
        .args(["--port", &port.to_string()])
        // Four at once: one for each writer.
        .args([
            "--ctx-size",
            "65536",
            "--parallel",
            "4",
            "--reasoning",
            "off",
        ])
        // Ideate stops this server when it closes. If Ideate is ever killed instead, the
        // memory comes back anyway.
        .args(["--sleep-idle-seconds", "300", "--offline", "--no-ui"]);
    if weights.name.to_ascii_lowercase().starts_with("qwen4") {
        // Its table of word pairs is read from disk when needed.
        command.args(["--load-mode", "mmap", "--lazy-mode", "on"]);
        command.args(["--override-tensor", "per_layer_token_embd=CPU"]);
    }
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_become_models_that_know_their_size() {
        const GB: u64 = 1 << 30;
        let file = |name: &str, gb: u64| (PathBuf::from("m").join(name), gb * GB);
        let models = assemble(vec![
            file("Qwen4-35B-A3B-UD-IQ4_XS-00002-of-00002.gguf", 11),
            file("Qwen4-35B-A3B-UD-IQ4_XS-00001-of-00002.gguf", 19),
            file("Big-00001-of-00002.gguf", 30),
            file("Big-00002-of-00002.gguf", 30),
            file("Broken-00001-of-00002.gguf", 5),
            file("mtp-Qwen3.8-27B.gguf", 2),
            file("tiny.gguf", 1),
            file("gemma-4-26B-A4B-it.gguf", 16),
        ]);
        let seen: Vec<_> = models
            .iter()
            .map(|m| (&*m.name, m.needs / GB, m.fits(Some(24))))
            .collect();
        assert_eq!(
            seen,
            [
                ("Big", 60, false),
                ("Qwen4-35B-A3B-UD-IQ4_XS", 19, true),
                ("gemma-4-26B-A4B-it", 16, true),
            ]
        );
        assert!(
            models[1]
                .path
                .ends_with("Qwen4-35B-A3B-UD-IQ4_XS-00001-of-00002.gguf")
        );
        assert_eq!(models[1].model(), "llamacpp:Qwen4-35B-A3B-UD-IQ4_XS");
        assert!(!models[1].fits(Some(16)) && !models[1].fits(None));
    }

    #[test]
    fn both_ways_of_giving_a_version_are_understood() {
        let new = "ggml_cuda_init: found 1\nversion: 1.1.1-dev (build 13171, commit 88405c1af)\n";
        assert_eq!(build(new), Some(13171));
        assert_eq!(build("version: 8925 (0adede866)"), Some(8925));
        assert_eq!(build("something else"), None);
    }

    #[test]
    fn a_folder_is_searched_only_so_far() {
        let root = env::temp_dir().join(format!("ideate-weights-{}", std::process::id()));
        let deep = root.join("a/b");
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::create_dir_all(root.join(".cache")).unwrap();
        for file in [
            "one.gguf",
            "a/b/two.GGUF",
            ".cache/three.gguf",
            "a/notes.txt",
        ] {
            std::fs::write(root.join(file), "x").unwrap();
        }
        let count = |deep, mut left| {
            let mut files = vec![];
            walk(&root, deep, &mut left, &mut files);
            files.len()
        };
        assert_eq!((count(5, 99), count(1, 99), count(5, 0)), (2, 1, 0));
        std::fs::remove_dir_all(root).unwrap();
    }
}
