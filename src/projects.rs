//! Historical project starts. Store the idea receipt only, never a machine-specific path.
use crate::Card;
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};

pub(crate) fn record(root: &Path, card: &Card) -> Result<(), String> {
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
