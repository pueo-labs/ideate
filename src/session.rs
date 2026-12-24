use crate::{Card, Deck, Filter};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub fn seed_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
}

#[derive(Clone, Serialize, Deserialize)]
enum Decision {
    Imported { ids: BTreeSet<String> },
    Collected { id: String },
    Review { card: Card, added: bool },
    Remove { index: usize, card: Card },
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Session {
    pub current: Card,
    pub saved: Vec<Card>,
    pub filter: Filter,
    undo: Vec<Decision>,
    revision: u64,
    #[serde(skip)]
    path: Option<PathBuf>,
}
fn io_error(e: std::io::Error) -> String {
    format!("Collection storage: {e}")
}
pub fn home() -> Result<PathBuf, String> {
    std::env::var_os("IDEATE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
                .map(|h| storage_root(&PathBuf::from(h)))
        })
        .ok_or_else(|| "Set IDEATE_HOME to a local directory".into())
}
fn storage_root(user: &Path) -> PathBuf {
    let old = user.join(".ideate");
    if old.try_exists().unwrap_or(true) {
        return old;
    }
    user.join("Documents").join("Ideate")
}

const MAX_COLLECTION: u64 = 64 * 1024 * 1024;

pub(crate) fn read_data(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let meta = path.symlink_metadata().map_err(io_error)?;
    if !meta.is_file() || meta.len() > limit {
        return Err("Expected a bounded regular JSON file".into());
    }
    let mut data = Vec::new();
    File::open(path)
        .map_err(io_error)?
        .take(limit + 1)
        .read_to_end(&mut data)
        .map_err(io_error)?;
    if data.len() as u64 > limit {
        return Err("File grew beyond the size limit".into());
    }
    Ok(data)
}

impl Session {
    pub fn new(seed: u64, filter: Filter) -> Result<Self, String> {
        let current = Deck::new(filter.clone(), seed)?.at(0);
        Ok(Self {
            current,
            saved: vec![],
            filter,
            undo: vec![],
            revision: 0,
            path: None,
        })
    }
    pub fn open() -> Result<Self, String> {
        Self::load(&home()?)
    }
    pub fn load(dir: &Path) -> Result<Self, String> {
        let path = dir.join("collection.json");
        let mut s = if path.try_exists().map_err(io_error)? {
            Self::read(&path)?
        } else {
            Self::new(seed_now(), Filter::default())?
        };
        s.current.validate()?;
        for card in &s.saved {
            card.validate()?;
        }
        for action in &s.undo {
            if let Decision::Review { card, .. } | Decision::Remove { card, .. } = action {
                card.validate()?;
            }
        }
        s.path = Some(path);
        Ok(s)
    }
    fn read(path: &Path) -> Result<Self, String> {
        let s: Self = serde_json::from_slice(&read_data(path, MAX_COLLECTION)?)
            .map_err(|e| format!("Cannot read {}, original preserved: {e}", path.display()))?;
        if s.undo.len() > 10 || s.current.filter != s.filter {
            return Err("Invalid collection history".into());
        }
        Ok(s)
    }
    fn persist(&self) -> Result<(), String> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        fs::create_dir_all(path.parent().unwrap()).map_err(io_error)?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path.with_extension("lock"))
            .map_err(io_error)?;
        lock.try_lock().map_err(|_| "Collection busy. Try again.")?;
        let old = if path.try_exists().map_err(io_error)? {
            Self::read(path)?.revision
        } else {
            0
        };
        if Some(self.revision) != old.checked_add(1) {
            return Err("Collection changed in another window. Reopen it before editing.".into());
        }
        let tmp = path.with_extension(format!("{}-{}.tmp", std::process::id(), seed_now()));
        let data = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        if data.len() as u64 > MAX_COLLECTION {
            return Err("Collection full. Export before saving more.".into());
        }
        let mut file = File::create_new(&tmp).map_err(io_error)?;
        let result = file.write_all(&data).and_then(|_| file.sync_all());
        drop(file);
        let result = result.and_then(|_| fs::rename(&tmp, path));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result.map_err(io_error)
    }

    /// A portable export contains likes only. Never replace another file.
    pub fn export_likes(&self, path: &Path) -> Result<(), String> {
        let data = serde_json::to_vec(&self.saved).map_err(|e| e.to_string())?;
        let mut file = File::create_new(path).map_err(io_error)?;
        let result = file.write_all(&data).and_then(|_| file.sync_all());
        drop(file);
        if result.is_err() {
            let _ = fs::remove_file(path);
        }
        result.map_err(io_error)
    }

    /// Replay every receipt before committing the entire merge as one undo step.
    pub fn import_likes(&mut self, path: &Path) -> Result<usize, String> {
        let data = read_data(path, MAX_COLLECTION)?;
        let data = data.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&data);
        let cards: Vec<Card> = serde_json::from_slice(data)
            .map_err(|e| format!("Expected a JSON array of exported likes. {e}"))?;
        let existing: BTreeSet<_> = self.saved.iter().map(|card| &card.id).collect();
        let mut ids = BTreeSet::new();
        let mut added = Vec::new();
        for (index, card) in cards.into_iter().enumerate() {
            card.validate()
                .map_err(|e| format!("Like {} failed replay. {e}", index + 1))?;
            if !existing.contains(&card.id) && ids.insert(card.id.clone()) {
                added.push(card);
            }
        }
        let count = added.len();
        if count > 0 {
            let mut next = self.clone();
            added.append(&mut next.saved);
            next.saved = added;
            next.remember(Decision::Imported { ids });
            self.commit(next)?;
        }
        Ok(count)
    }
    fn commit(&mut self, mut next: Self) -> Result<(), String> {
        next.revision = next.revision.checked_add(1).ok_or("Invalid revision")?;
        next.persist()?;
        *self = next;
        Ok(())
    }
    fn remember(&mut self, d: Decision) {
        if self.undo.len() == 10 {
            self.undo.remove(0);
        }
        self.undo.push(d)
    }
    pub fn decide(&mut self, keep: bool) -> Result<(), String> {
        self.decide_with(keep, &self.filter.die.clone(), &self.filter.prefer.clone())
    }
    pub fn decide_with(&mut self, keep: bool, die: &str, prefer: &str) -> Result<(), String> {
        let filter = Filter {
            die: die.into(),
            prefer: prefer.into(),
            ..self.filter.clone()
        };
        self.decide_filtered(keep, filter)
    }
    pub fn decide_filtered(&mut self, keep: bool, filter: Filter) -> Result<(), String> {
        let mut next = self.clone();
        let added = keep && !self.saved.iter().any(|c| c.id == self.current.id);
        if added {
            next.saved.insert(0, self.current.clone())
        }
        next.remember(Decision::Review {
            card: self.current.clone(),
            added,
        });
        let seed = u64::from_str_radix(&self.current.seed, 16).map_err(|_| "Invalid seed")?;
        next.filter = filter;
        next.current = Deck::new(next.filter.clone(), seed)?.at(self
            .current
            .index
            .checked_add(1)
            .ok_or("End of deck")?);
        self.commit(next)
    }
    pub fn keep_card(&mut self, card: Card) -> Result<(), String> {
        card.validate()?;
        if self.saved.iter().any(|s| s.id == card.id) {
            return Err("Already in Collection".into());
        }
        let mut next = self.clone();
        next.remember(Decision::Collected {
            id: card.id.clone(),
        });
        next.saved.insert(0, card);
        self.commit(next)
    }
    pub fn remove(&mut self, index: usize) -> Result<(), String> {
        if index >= self.saved.len() {
            return Err("Missing idea".into());
        }
        let mut next = self.clone();
        let card = next.saved.remove(index);
        next.remember(Decision::Remove { index, card });
        self.commit(next)
    }
    pub fn undo(&mut self) -> Result<(), String> {
        let mut next = self.clone();
        match next.undo.pop().ok_or("Nothing to undo")? {
            Decision::Imported { ids } => next.saved.retain(|c| !ids.contains(&c.id)),
            Decision::Collected { id } => next.saved.retain(|c| c.id != id),
            Decision::Review { card, added } => {
                if added {
                    next.saved.retain(|c| c.id != card.id)
                }
                next.filter = card.filter.clone();
                next.current = card
            }
            Decision::Remove { index, card } => {
                if index > next.saved.len() {
                    return Err("Invalid history".into());
                }
                next.saved.insert(index, card)
            }
        }
        self.commit(next)
    }
    pub fn configure(&mut self, filter: Filter) -> Result<(), String> {
        self.restart(seed_now(), filter)
    }
    pub fn restart(&mut self, seed: u64, filter: Filter) -> Result<(), String> {
        let mut next = self.clone();
        next.current = Deck::new(filter.clone(), seed)?.at(0);
        next.filter = filter;
        self.commit(next)
    }
    pub fn more(&mut self) -> Result<(), String> {
        self.more_with(&self.filter.die.clone(), &self.filter.prefer.clone())
    }
    pub fn more_with(&mut self, die: &str, prefer: &str) -> Result<(), String> {
        let mut filter = self.filter.clone();
        filter.die = die.to_owned();
        filter.prefer = prefer.to_owned();
        self.more_filtered(filter)
    }
    pub fn more_filtered(&mut self, filter: Filter) -> Result<(), String> {
        let deck = Deck::new(filter, seed_now())?;
        for i in 0..100 {
            let card = deck.at(i);
            if card.family == self.current.family && card.idea != self.current.idea {
                let mut next = self.clone();
                next.filter = card.filter.clone();
                next.current = card;
                return self.commit(next);
            }
        }
        Err("No related variation found within these filters".into())
    }
}
