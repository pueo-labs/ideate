use crate::{Card, Deck, Filter};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::Write,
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
        s.path = Some(path);
        Ok(s)
    }
    fn read(path: &Path) -> Result<Self, String> {
        if path.metadata().map_err(io_error)?.len() > 64 * 1024 * 1024 {
            return Err("Oversize collection".into());
        }
        let s: Self = serde_json::from_reader(File::open(path).map_err(io_error)?)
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
        let tmp = path.with_extension("tmp");
        let data = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        if data.len() > 64 * 1024 * 1024 {
            return Err("Collection full. Export before saving more.".into());
        }
        let mut file = File::create(&tmp).map_err(io_error)?;
        file.write_all(&data).map_err(io_error)?;
        file.sync_all().map_err(io_error)?;
        drop(file);
        fs::rename(tmp, path).map_err(io_error)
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
        next.filter.die = die.to_owned();
        next.filter.prefer = prefer.to_owned();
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
