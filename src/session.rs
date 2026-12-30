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
#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Seen {
    idea: String,
    activity: String,
}
impl Seen {
    fn new(card: &Card) -> Self {
        Self {
            idea: card.idea.clone(),
            activity: card.activity(),
        }
    }
    fn setting(&self) -> &str {
        self.idea.split('+').next().unwrap_or_default()
    }
}
/// Fewer than the thinnest filter offers, so there is always something left to deal.
const RECENT: usize = 30;
const LOOK_AHEAD: u64 = 40;
/// More than the shelf holds, so there is always another card to work on.
const AHEAD: usize = 700;
/// Cards to look through for "More like this".
const SEARCH: u64 = 1_000;

/// How a card relates to the one before it, for the notice after "More like this".
pub fn relation(before: &Card, after: &Card) -> &'static str {
    if !after.concepts().is_empty() {
        let kept = before.concepts();
        return if after.concepts().iter().any(|c| kept.contains(c)) {
            "One concept kept, one new"
        } else {
            "Something else of the same kind"
        };
    }
    let short = before.blocks().is_some() && after.blocks().is_some();
    if before.activity() == after.activity() {
        if short {
            "The same rule, with a different theme"
        } else {
            "The same activity, somewhere else"
        }
    } else if before.family == after.family
        && before.idea.contains('+')
        && after.idea.contains('+')
        && before.setting() == after.setting()
    {
        if short {
            "The same theme, with a different rule"
        } else {
            "The same setting, something else to do"
        }
    } else {
        "Another from the same family"
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Session {
    pub current: Card,
    pub saved: Vec<Card>,
    pub filter: Filter,
    undo: Vec<Decision>,
    revision: u64,
    /// Recent cards, oldest first, so a new deck does not open with yesterday's activities.
    #[serde(default)]
    seen: Vec<Seen>,
    #[serde(skip)]
    path: Option<PathBuf>,
    /// What to tell somebody whose collection had to be put back together.
    #[serde(skip)]
    pub recovered: Option<String>,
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
const BACKUP: &str = "backup.json";
const CHANGED: &str =
    "Your collection changed in another window. It is up to date here now, so try that again.";

/// A subprocess can briefly inherit a duplicate descriptor during spawn.
/// End the lock with the critical section even if that descriptor is still open.
pub(crate) struct WriteLock(File);

impl Drop for WriteLock {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

pub(crate) fn lock(path: &Path) -> Result<WriteLock, String> {
    let lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_extension("lock"))
        .map_err(io_error)?;
    lock.try_lock()
        .map_err(|_| "Another window is writing this file. Try again.")?;
    Ok(WriteLock(lock))
}
/// Clear away half-written files from a run that was cut off. Only call it with the lock.
fn sweep(path: &Path) {
    let files = path.parent().and_then(|dir| fs::read_dir(dir).ok());
    for file in files.into_iter().flatten().flatten() {
        let name = file.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("collection.") && name.ends_with(".tmp") {
            let _ = fs::remove_file(file.path());
        }
    }
}
/// Swap in a whole new file or leave the old one alone.
pub(crate) fn replace(path: &Path, data: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension(format!("{}-{}.tmp", std::process::id(), seed_now()));
    let mut file = File::create_new(&tmp).map_err(io_error)?;
    let result = file.write_all(data).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result.map_err(io_error)
}
/// The likes in an export, or in a whole collection file from another computer.
fn portable(path: &Path) -> Result<Vec<Card>, String> {
    #[derive(Deserialize)]
    struct Collection {
        saved: Vec<Card>,
    }
    let data = read_data(path, MAX_COLLECTION)?;
    let whole = data.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'{');
    let cards = if whole {
        serde_json::from_slice::<Collection>(&data).map(|c| c.saved)
    } else {
        serde_json::from_slice(&data)
    };
    cards.map_err(|e| format!("Expected exported likes or a collection file. {e}"))
}

pub(crate) fn read_data(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let io_error = |e: std::io::Error| format!("Cannot read {}: {e}", path.display());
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
    Ok(plain(data))
}

/// Windows PowerShell writes `ideate brief > card.json` as UTF-16, and some editors put a mark
/// in front of UTF-8. Both come back as the text that was meant.
fn plain(data: Vec<u8>) -> Vec<u8> {
    let wide = |rest: &[u8], unit: fn([u8; 2]) -> u16| {
        let units: Vec<_> = rest.as_chunks().0.iter().map(|b| unit(*b)).collect();
        String::from_utf16_lossy(&units).into_bytes()
    };
    match data.as_slice() {
        [0xff, 0xfe, rest @ ..] => wide(rest, u16::from_le_bytes),
        [0xfe, 0xff, rest @ ..] => wide(rest, u16::from_be_bytes),
        [0xef, 0xbb, 0xbf, rest @ ..] => rest.to_vec(),
        _ => data,
    }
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
            seen: vec![],
            path: None,
            recovered: None,
        })
    }
    pub fn open() -> Result<Self, String> {
        Self::load(&home()?)
    }
    #[cfg(feature = "tui")]
    pub(crate) fn preview(&self, card: &Card) -> Option<serde_json::Value> {
        let folder = self.path.as_ref()?.parent()?.join("previews");
        crate::pantry::read(&folder, &card.id)
    }

    pub fn load(dir: &Path) -> Result<Self, String> {
        let path = dir.join("collection.json");
        // A successful typed read already establishes that the JSON is complete.
        // Only inspect a file for truncation and recovery if that read fails.
        let mut recovered = None;
        let mut s = if path.try_exists().map_err(io_error)? {
            match Self::read(&path) {
                Ok(session) => session,
                Err(_) => {
                    recovered = Self::mend(&path)?;
                    // A second window may also have repaired it in the meantime.
                    Self::read(&path)?
                }
            }
        } else {
            Self::new(seed_now(), Filter::default())?
        };
        let undo = s.undo.iter().filter_map(|action| match action {
            Decision::Review { card, .. } | Decision::Remove { card, .. } => Some(card),
            _ => None,
        });
        let cards = std::iter::once(&s.current).chain(&s.saved).chain(undo);
        crate::engine::check_all(cards).map_err(|(_, e)| e)?;
        s.path = Some(path);
        s.recovered = recovered;
        Ok(s)
    }
    /// A crash or a full disk can cut a file short. Put the version before it back and keep the
    /// broken one. A file that is whole but unreadable, such as one from a newer Ideate, is not
    /// broken and stays where it is.
    fn mend(path: &Path) -> Result<Option<String>, String> {
        let cut_short = |path: &Path| -> Result<bool, String> {
            let data = read_data(path, MAX_COLLECTION)?;
            Ok(serde_json::from_slice::<serde::de::IgnoredAny>(&data).is_err())
        };
        let backup = path.with_extension(BACKUP);
        if !path.try_exists().map_err(io_error)?
            || !cut_short(path)?
            || !backup.try_exists().map_err(io_error)?
            || Self::read(&backup).is_err()
        {
            return Ok(None);
        }
        let _lock = lock(path)?;
        // Another window may have mended it in the meantime.
        if !cut_short(path)? {
            return Ok(None);
        }
        let broken = path.with_extension(format!("damaged-{}.json", seed_now()));
        fs::copy(path, &broken).map_err(io_error)?;
        replace(path, &fs::read(&backup).map_err(io_error)?)?;
        Ok(Some(format!(
            "Your collection file was damaged, so the version before the last change is back. The damaged one is kept as {}.",
            broken.display()
        )))
    }
    fn read(path: &Path) -> Result<Self, String> {
        let s: Self = serde_json::from_slice(&read_data(path, MAX_COLLECTION)?)
            .map_err(|e| format!("Cannot read {}, original preserved: {e}", path.display()))?;
        if s.undo.len() > 10 || s.seen.len() > RECENT || s.current.filter != s.filter {
            return Err("Invalid collection history".into());
        }
        Ok(s)
    }
    fn persist(&self) -> Result<(), String> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        fs::create_dir_all(path.parent().unwrap()).map_err(io_error)?;
        let _lock = lock(path)?;
        let exists = path.try_exists().map_err(io_error)?;
        let old = if exists {
            Self::read(path)?.revision
        } else {
            0
        };
        if Some(self.revision) != old.checked_add(1) {
            return Err(CHANGED.into());
        }
        let data = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        if data.len() as u64 > MAX_COLLECTION {
            return Err("Collection full. Export before saving more.".into());
        }
        sweep(path);
        if exists {
            // Without a backup there is still the file itself, so carry on.
            let _ = fs::copy(path, path.with_extension(BACKUP));
        }
        replace(path, &data)
    }

    /// Copies a sync service left behind when two computers changed the collection, and how
    /// many likes each has that are not here.
    pub fn conflicts(&self) -> Vec<(PathBuf, usize)> {
        let Some(dir) = self.path.as_ref().and_then(|p| p.parent()) else {
            return vec![];
        };
        let have: BTreeSet<_> = self.saved.iter().map(|card| &card.id).collect();
        let mut found: Vec<_> = fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                let name = name.to_lowercase();
                name.starts_with("collection")
                    && name.ends_with(".json")
                    && name != "collection.json"
                    && name != "collection.backup.json"
                    && !name.starts_with("collection.damaged-")
            })
            .filter_map(|path| {
                let cards = portable(&path).ok()?;
                let new: BTreeSet<_> = cards.iter().map(|c| &c.id).collect();
                let new = new.difference(&have).count();
                (new > 0).then_some((path, new))
            })
            .collect();
        found.sort();
        found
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
        let cards = portable(path)?;
        crate::engine::check_all(&cards)
            .map_err(|(n, e)| format!("Like {} failed replay. {e}", n + 1))?;
        let existing: BTreeSet<_> = self.saved.iter().map(|card| &card.id).collect();
        let mut ids = BTreeSet::new();
        let mut added = Vec::new();
        for card in cards {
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
        let result = next.persist();
        if result.as_ref().is_err_and(|e| e == CHANGED) {
            // Take in what the other window did, and leave the card on screen where it is.
            let dir = self.path.as_ref().and_then(|p| p.parent());
            if let Some(theirs) = dir.and_then(|dir| Self::load(dir).ok()) {
                self.saved = theirs.saved;
                self.undo = theirs.undo;
                self.revision = theirs.revision;
            }
        }
        result?;
        *self = next;
        Ok(())
    }
    /// Note the card on screen before moving to another one.
    fn leave(&mut self) {
        let card = Seen::new(&self.current);
        self.seen.retain(|s| *s != card);
        if self.seen.len() == RECENT {
            self.seen.remove(0);
        }
        self.seen.push(card);
    }
    /// The next card whose activity has not come up lately. When everything nearby has, the
    /// one seen longest ago. Every choice is still an ordinary position in the deck.
    fn fresh(&self, deck: &Deck, start: u64) -> Card {
        let mut oldest: Option<(usize, Card)> = None;
        for index in start..start.saturating_add(LOOK_AHEAD) {
            let card = deck.at(index);
            let activity = card.activity();
            let Some(age) = self.seen.iter().rposition(|s| s.activity == activity) else {
                return card;
            };
            if oldest.as_ref().is_none_or(|(best, _)| age < *best) {
                oldest = Some((age, card));
            }
        }
        oldest.map_or_else(|| deck.at(start), |(_, card)| card)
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
        self.decide_to(keep, filter, None)
    }
    /// Decide, then go to a card that is already finished instead of the next in the deck.
    pub fn decide_to(
        &mut self,
        keep: bool,
        filter: Filter,
        ready: Option<Card>,
    ) -> Result<(), String> {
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
        next.leave();
        let start = self.current.index.checked_add(1).ok_or("End of deck")?;
        next.current = match ready {
            Some(card) => {
                card.validate()?;
                next.filter = card.filter.clone();
                card
            }
            None => next.fresh(&Deck::new(next.filter.clone(), seed)?, start),
        };
        self.commit(next)
    }
    /// Put a finished card on screen without judging the one that was there.
    pub fn show(&mut self, card: Card) -> Result<(), String> {
        card.validate()?;
        let mut next = self.clone();
        next.filter = card.filter.clone();
        next.current = card;
        self.commit(next)
    }
    /// Look ahead for the first card nobody has dealt with, the way the deck would deal them.
    pub fn upcoming(&self, filter: &Filter, open: impl Fn(&Card) -> bool) -> Option<Card> {
        if open(&self.current) && self.current.filter == *filter {
            return Some(self.current.clone());
        }
        let seed = u64::from_str_radix(&self.current.seed, 16).ok()?;
        let deck = Deck::new(filter.clone(), seed).ok()?;
        let mut ahead = Self {
            saved: vec![],
            undo: vec![],
            path: None,
            recovered: None,
            ..self.clone()
        };
        for _ in 0..AHEAD {
            ahead.leave();
            let start = ahead.current.index.checked_add(1)?;
            ahead.current = ahead.fresh(&deck, start);
            if open(&ahead.current) {
                return Some(ahead.current);
            }
        }
        None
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
                let shown = Seen::new(&card);
                next.seen.retain(|s| *s != shown);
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
        next.leave();
        next.current = next.fresh(&Deck::new(filter.clone(), seed)?, 0);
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
        self.more_from(seed_now(), filter)
    }
    fn more_from(&mut self, seed: u64, filter: Filter) -> Result<(), String> {
        let deck = Deck::new(filter, seed)?;
        let mut next = self.clone();
        next.leave();
        // After two cards with the same activity, a third place to do it is no longer news.
        let activity = self.current.activity();
        let tired = next.seen.iter().filter(|s| s.activity == activity).count() > 2;
        let place = |card: &Card| card.idea.contains('+').then(|| card.setting().to_owned());
        let here = place(&self.current);
        let mut best: Option<(u8, Card)> = None;
        for card in (0..SEARCH).map(|i| deck.at(i)) {
            // The same card with a different extra rule is not a new idea.
            let again = |s: &Seen| s.activity == card.activity() && s.setting() == card.setting();
            if next.seen.iter().any(again) {
                continue;
            }
            let concepts = card.concepts();
            if !concepts.is_empty() {
                // Keep one ingredient and the kind of project, and change the rest.
                let kept = self.current.concepts();
                let shared = concepts.iter().filter(|c| kept.contains(c)).count();
                if card.kind != self.current.kind || shared > 1 {
                    continue;
                }
                let rank = u8::from(shared == 0);
                if best.as_ref().is_none_or(|(b, _)| rank < *b) {
                    best = Some((rank, card));
                }
                if rank == 0 {
                    break;
                }
                continue;
            }
            if card.family != self.current.family {
                continue;
            }
            let rank = if card.activity() == activity {
                if tired { 3 } else { 0 }
            } else if here.is_some() && place(&card) == here {
                1
            } else {
                2
            };
            if best.as_ref().is_none_or(|(b, _)| rank < *b) {
                best = Some((rank, card));
            }
            if rank == 0 {
                break;
            }
        }
        if let Some((_, card)) = best {
            next.filter = card.filter.clone();
            next.current = card;
            return self.commit(next);
        }
        Err("No related variation found within these filters".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_duplicate_descriptor_cannot_extend_a_finished_write() {
        let dir =
            std::env::temp_dir().join(format!("ideate-lock-{}-{}", std::process::id(), seed_now()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("collection.json");
        let guard = lock(&path).unwrap();
        let duplicate = guard.0.try_clone().unwrap();
        assert!(lock(&path).is_err());
        drop(guard);
        let next = lock(&path).unwrap();
        drop(duplicate);
        assert!(lock(&path).is_err());
        drop(next);
        fs::remove_dir_all(dir).unwrap();
    }

    fn services() -> Filter {
        Filter {
            kind: "service".into(),
            die: "d6".into(),
            ..Default::default()
        }
    }

    #[test]
    fn a_new_deck_skips_what_was_just_seen() {
        for seed in 0..20 {
            let mut session = Session::new(seed, services()).unwrap();
            let mut shown = vec![session.current.activity()];
            for turn in 1..28 {
                // Change the filters every few cards, which used to start from scratch.
                if turn % 5 == 0 {
                    session.restart(seed * 100 + turn, services()).unwrap();
                } else {
                    session.decide(false).unwrap();
                }
                session.current.validate().unwrap();
                shown.push(session.current.activity());
            }
            let distinct: BTreeSet<_> = shown.iter().collect();
            assert_eq!(distinct.len(), shown.len(), "seed {seed}");
        }
    }

    #[test]
    fn undo_returns_to_the_same_path() {
        let mut session = Session::new(9, services()).unwrap();
        session.decide(false).unwrap();
        let second = session.current.clone();
        session.undo().unwrap();
        session.decide(true).unwrap();
        assert_eq!(session.current, second);
    }

    #[test]
    fn more_like_this_keeps_one_concept_and_the_kind() {
        let filter = Filter {
            kind: "game".into(),
            die: "d6".into(),
            ..Default::default()
        };
        let mut followed = BTreeSet::new();
        for seed in 0..6 {
            let mut session = Session::new(seed, filter.clone()).unwrap();
            while !session.current.idea.contains('+') {
                session.decide(false).unwrap();
            }
            let pair = |card: &Card| (card.activity(), card.setting().to_owned());
            let mut pairs = BTreeSet::from([pair(&session.current)]);
            for turn in 0..4 {
                let before = session.current.clone();
                session.more_from(seed * 10 + turn, filter.clone()).unwrap();
                let after = &session.current;
                after.validate().unwrap();
                assert_eq!(after.kind, before.kind);
                assert!(pairs.insert(pair(after)), "seed {seed}");
                followed.insert(relation(&before, after));
            }
        }
        assert_eq!(
            followed.into_iter().collect::<Vec<_>>(),
            ["One concept kept, one new"]
        );
    }
}
