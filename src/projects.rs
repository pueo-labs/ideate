//! Historical project starts. Store the idea receipt only, never a machine-specific path.
use crate::Card;
use serde_json::Value;
use std::{
    fs,
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
};

/// A folder name for a finished idea.
pub fn slug(name: &str) -> String {
    let plain: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let slug = plain.split_whitespace().collect::<Vec<_>>().join("-");
    let slug: String = slug.chars().take(48).collect();
    if slug.is_empty() {
        "new-idea".into()
    } else {
        slug.trim_end_matches('-').into()
    }
}

/// Turn a card into a local Git repository. A finished idea brings its write-up, its research
/// and its picture along. Returns a remark when only the bookkeeping failed.
pub fn start(
    dir: &Path,
    card: &Card,
    saved: Option<&Value>,
    picture: Option<&Path>,
) -> Result<Option<String>, String> {
    write_files(dir, card, saved, picture)?;
    let status = quietly("git")
        .current_dir(dir)
        .args(["init", "--quiet"])
        .status()
        .map_err(|e| format!("The files are ready, but Git did not start. {e}"))?;
    if !status.success() {
        return Err("Files created but Git initialization failed".into());
    }
    Ok(record_export(card))
}

fn record_export(card: &Card) -> Option<String> {
    crate::home()
        .and_then(|root| record(&root, card))
        .err()
        .map(|e| format!("Could not record the project in Hall of Fame. {e}"))
}

/// Write the idea and supporting notes without initializing a project.
pub fn export(
    dir: &Path,
    card: &Card,
    saved: Option<&Value>,
    picture: Option<&Path>,
) -> Result<Option<String>, String> {
    write_files(dir, card, saved, picture)?;
    Ok(record_export(card))
}

fn write_files(
    dir: &Path,
    card: &Card,
    saved: Option<&Value>,
    picture: Option<&Path>,
) -> Result<(), String> {
    card.validate()?;
    let text = |e: std::io::Error| e.to_string();
    if let Some(parent) = dir.parent() {
        fs::create_dir_all(parent).map_err(text)?;
    }
    fs::create_dir(dir).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => {
            "That folder already exists. Choose another name.".into()
        }
        _ => e.to_string(),
    })?;
    let receipt = serde_json::to_vec(card).map_err(err)?;
    fs::write(dir.join("idea.json"), receipt).map_err(text)?;
    let mut readme = crate::fidelity::brief(card, saved);
    if let Some(picture) = picture.filter(|p| p.is_file()) {
        fs::copy(picture, dir.join("concept.png")).map_err(text)?;
        if let Some(end) = readme.find("\n\n") {
            readme.insert_str(end, "\n\n![Concept art](concept.png)");
        }
    }
    fs::write(dir.join("README.md"), readme).map_err(text)?;
    let note = crate::handoff::handoff(card, saved, true);
    fs::write(dir.join("HANDOFF.md"), note).map_err(text)?;
    fs::write(dir.join("RESEARCH.md"), research(card, saved)).map_err(text)?;
    Ok(())
}

/// Show a folder in the system's file manager.
pub fn reveal(dir: &Path) -> Result<(), String> {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    if !dir.is_dir() {
        return Err("That folder is gone".into());
    }
    let opened = Command::new(program).arg(dir).spawn();
    opened.map(drop).map_err(|e| e.to_string())
}
/// Run a system tool without flashing a console window.
pub(crate) fn quietly(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut command = Command::new(program);
    command.stdin(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

fn research(card: &Card, saved: Option<&Value>) -> String {
    let name = saved
        .and_then(|s| s["notes"]["name"].as_str())
        .filter(|n| !n.trim().is_empty())
        .unwrap_or(&card.title);
    let mut out = format!("# Research for {name}\n\n");
    if !card.why.is_empty()
        && !saved.is_some_and(|s| s["asked"].as_str().is_some_and(|q| !q.is_empty()))
    {
        out.push_str(&format!("Preserve this interaction: {}\n\n", card.why));
    }
    let checks = crate::handoff::checks(card, saved, &card.built(saved), true);
    out.push_str(&format!("## What to verify\n\n{checks}\n\n"));
    let work = saved.map_or(&Value::Null, |s| &s["workshop"]);
    let list = |key: &str| work[key].as_array().into_iter().flatten();
    if work["study"].is_array() {
        out.push_str("## What the workshop knew\n\nWorkshop observations are unverified. Check anything the design depends on.\n\n");
    }
    for row in list("study") {
        out.push_str(&format!("### {}\n\n", line(&row["concept"])));
        for (label, key) in [
            ("How it works", "how_it_works"),
            ("Surprises", "surprises"),
            ("What people want", "wants"),
        ] {
            out.push_str(&format!("{label}. {}\n\n", line(&row[key])));
        }
    }
    if work["pitches"].is_array() {
        out.push_str("## What was pitched\n\n");
    }
    for (n, row) in list("pitches").enumerate() {
        let doubt = &work["verdict"]["doubts"][n];
        out.push_str(&format!(
            "### {}\n\n{}\n\nDoubt. {}\n\n",
            line(&row["title"]),
            line(&row["idea"]),
            line(&doubt["doubt"])
        ));
    }
    let first = crate::handoff::experiment(card, saved);
    out.push_str(&format!("## First experiment\n\n{first}\n"));
    out
}
fn line(value: &Value) -> &str {
    value.as_str().unwrap_or("Nothing noted.").trim()
}

fn record(root: &Path, card: &Card) -> Result<(), String> {
    card.validate()?;
    let dir = root.join("projects");
    fs::create_dir_all(&dir).map_err(err)?;
    let path = dir.join(format!("{}.json", card.id));
    let lock = fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("index.lock"))
        .map_err(err)?;
    lock.try_lock().map_err(|_| "Project index busy")?;
    if path.try_exists().map_err(err)? {
        return if read(&path)? == *card {
            Ok(())
        } else {
            Err("Conflicting project receipt".into())
        };
    }
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut output = fs::File::create_new(&tmp).map_err(err)?;
    output
        .write_all(&serde_json::to_vec(card).map_err(err)?)
        .map_err(err)?;
    output.sync_all().map_err(err)?;
    drop(output);
    fs::rename(tmp, path).map_err(err)
}

fn err(e: impl std::fmt::Display) -> String {
    format!("Project history: {e}")
}

fn read(path: &Path) -> Result<Card, String> {
    if !path.symlink_metadata().map_err(err)?.is_file() {
        return Err("Expected a regular receipt file".into());
    }
    let mut data = Vec::new();
    fs::File::open(path)
        .map_err(err)?
        .take(131073)
        .read_to_end(&mut data)
        .map_err(err)?;
    if data.len() > 131072 {
        return Err("Oversize project receipt".into());
    }
    let card: Card = serde_json::from_slice(&data).map_err(err)?;
    if path.file_stem() != Some(card.id.as_ref()) {
        return Err("Mismatched project receipt".into());
    }
    card.validate()?;
    Ok(card)
}

pub fn list(root: &Path) -> Result<Vec<Card>, String> {
    let dir = root.join("projects");
    if !dir.try_exists().map_err(err)? {
        return Ok(vec![]);
    }
    let mut cards = Vec::new();
    for entry in fs::read_dir(dir).map_err(err)? {
        let path = entry.map_err(err)?.path();
        if path.extension() == Some("json".as_ref()) {
            cards.push(read(&path)?);
        }
    }
    cards.sort_by(|a, b| (&a.title, &a.id).cmp(&(&b.title, &b.id)));
    Ok(cards)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_finished_idea_becomes_a_repository_with_everything_in_it() {
        assert_eq!(slug("Good Boy: Tax & Dogs!"), "good-boy-tax-dogs");
        assert_eq!(slug("..\\.."), "new-idea");
        let card = crate::Deck::new(Default::default(), 9).unwrap().at(0);
        let saved = json!({"model":"small","asked":"dogs","notes":{"name":"Good Boy","next":"Try two scents."},
            "sources":[{"kind":"comparison","url":"https://example.invalid/scents","excerpt":"PRIVATE"}],
            "text":"Good Boy · It sniffs.\n\nWhat's in it · Nose: Finds paper.\nTail: Wags.",
            "workshop":{"study":[{"concept":"dogs","how_it_works":"They sniff."}],
                "pitches":[{"title":"Good Boy","idea":"Sniffs."}],"verdict":{"doubts":[]}}});
        let brief = crate::fidelity::brief(&card, Some(&saved));
        assert!(
            brief.starts_with("# Good Boy\n\nIt sniffs.\n\n## What's in it\n\n- **Nose.** Finds")
        );
        assert!(brief.contains("What was asked for\n\ndogs"));
        assert!(
            brief.contains("\n## Platform\n\n### Before you build"),
            "{brief}"
        );
        assert!(
            !brief.contains(&card.title),
            "an own idea has no ingredients"
        );
        let mut dealt = saved.clone();
        dealt["asked"] = json!("");
        let brief = crate::fidelity::brief(&card, Some(&dealt));
        assert!(brief.contains(&format!("\n## {}", card.title)) && !brief.contains("Workshop\n"));
        assert_eq!(crate::fidelity::brief(&card, None), card.markdown());
        let dir =
            std::env::temp_dir().join(format!("ideate-export-{}", crate::session::seed_now()));
        write_files(&dir, &card, Some(&saved), None).unwrap();
        assert!(!dir.join(".git").exists());
        assert!(dir.join("HANDOFF.md").exists());
        let copy = crate::handoff::handoff(&card, Some(&saved), false);
        let research_path = dir.join("RESEARCH.md");
        let before = fs::read_to_string(&research_path).unwrap();
        for text in [&before, &copy] {
            assert!(text.contains("Saved notes (comparison) <https://example.invalid/scents>"));
            assert!(text.contains("Try two scents."));
            assert!(!text.contains("PRIVATE") && !text.contains(&card.title));
        }
        assert!(write_files(&dir, &card, None, None).is_err());
        assert_eq!(fs::read_to_string(research_path).unwrap(), before);
        fs::remove_dir_all(dir).unwrap();
        let notes = research(&card, Some(&saved));
        assert!(notes.contains("### dogs\n\nHow it works. They sniff."));
        assert!(!research(&card, None).contains("workshop knew"));
    }
}
