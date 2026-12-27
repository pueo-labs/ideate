//! Ideas that are already worked out, waiting to be read.
//!
//! Reading a card takes seconds and working one out takes a minute, so Ideate works ahead while
//! nobody is looking. Everything is a plain file next to the notes and pictures of liked cards.
use crate::Card;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fs,
    path::{Path, PathBuf},
};

/// As many as anybody could want for one evening.
pub const FULL: usize = 420;
/// Leave two small batches for new filters and four places for hand-picked pairs.
pub const FIRST_FEW: usize = 12;
const RESERVED: usize = 4;
/// Undo reaches back ten decisions, so files outlive a no for a little longer than that.
const GRACE: usize = 12;
const REMEMBERED: usize = 4000;
pub(crate) const LIMIT: u64 = 256 * 1024;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Ledger {
    /// Seeds somebody asked for by hand. They go first.
    wanted: Vec<Card>,
    /// Decided cards, oldest first.
    passed: VecDeque<String>,
    /// What the reader said about finished ideas and what somebody then did with them.
    #[serde(skip_serializing_if = "VecDeque::is_empty")]
    decided: VecDeque<Decision>,
}

/// Kept after the idea itself is gone, so the reader can be compared with the person it works for.
#[derive(Clone, Serialize, Deserialize)]
struct Decision {
    id: String,
    liked: bool,
    /// The reader's marks out of 40, before anybody had decided.
    marks: u64,
    model: String,
    /// The character whose pitch it was.
    who: String,
}
/// Fewer decisions than this say nothing about anybody.
const ENOUGH: usize = 30;
const EACH_WAY: usize = 8;

pub struct Pantry {
    dir: PathBuf,
    ledger: Ledger,
    gone: BTreeSet<String>,
    /// Finished cards in the order they were finished.
    shelf: Vec<Card>,
    /// The ones that started as somebody's own idea.
    mine: BTreeSet<String>,
    drawn: BTreeSet<String>,
    /// What the workshop thought of each idea, out of 40. Older notes have none.
    marks: BTreeMap<String, u64>,
    /// Cards with notes of any kind, including ones an agent left.
    noted: BTreeSet<String>,
}

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn valid(id: &str) -> bool {
    (1..=128).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

pub(crate) fn marks(value: &Value) -> u64 {
    // Somebody read the finished thing. That says more than the pitch did.
    if let Some(total) = value["review"]["total"].as_u64() {
        return total;
    }
    let verdict = &value["workshop"]["verdict"];
    let pick = verdict["pick"].as_u64().unwrap_or(1).max(1) as usize - 1;
    verdict["doubts"][pick]["total"]
        .as_u64()
        .unwrap_or_default()
}
fn asked(value: &Value) -> bool {
    value["asked"].as_str().is_some_and(|a| !a.is_empty())
}
/// A filter without the settings that only tilt the odds.
pub fn goal(filter: &crate::Filter) -> crate::Filter {
    crate::Filter {
        die: String::new(),
        prefer: String::new(),
        favorites: String::new(),
        ..filter.clone()
    }
}

/// What was saved for one card, if it can be read.
pub fn read(dir: &Path, id: &str) -> Option<Value> {
    if !valid(id) {
        return None;
    }
    let data = crate::session::read_data(&dir.join(format!("{id}.json")), LIMIT).ok()?;
    let value: Value = serde_json::from_slice(&data).ok()?;
    let ours = value.get("parent").is_none_or(|p| p.as_str() == Some(id));
    ours.then_some(value)
}

/// Written by somebody's agent. It stands on the shelf and is never replaced or deleted.
fn guest(value: &Value) -> bool {
    value["by"].as_str() == Some("agent")
}

impl Pantry {
    pub fn open(dir: &Path) -> Self {
        let ledger: Ledger = crate::session::read_data(&dir.join("pantry.list"), 16 << 20)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        let mut pantry = Self {
            dir: dir.into(),
            gone: ledger.passed.iter().cloned().collect(),
            ledger,
            shelf: vec![],
            mine: BTreeSet::new(),
            drawn: BTreeSet::new(),
            marks: BTreeMap::new(),
            noted: BTreeSet::new(),
        };
        pantry.look();
        pantry
    }
    /// Put whatever is new in the folder on the shelf. An agent may leave something at any time.
    pub fn look(&mut self) {
        let mut found = BTreeMap::new();
        for entry in fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            let path = entry.path();
            let Some(id) = path
                .file_stem()
                .and_then(|s| s.to_str())
                .filter(|s| valid(s))
            else {
                continue;
            };
            match path.extension().and_then(|e| e.to_str()) {
                Some("png") => {
                    self.drawn.insert(id.into());
                }
                Some("json") if !self.noted.contains(id) => {
                    // Half a file is read again next time.
                    let Some(mut value) = read(&self.dir, id) else {
                        continue;
                    };
                    self.noted.insert(id.into());
                    if asked(&value) {
                        self.mine.insert(id.into());
                    }
                    self.marks.insert(id.into(), marks(&value));
                    let card = serde_json::from_value::<Card>(value["card"].take()).ok();
                    if let Some(card) = card.filter(|c| c.id == id) {
                        let when = entry.metadata().and_then(|m| m.modified()).ok();
                        found.insert((when, card.id.clone()), card);
                    }
                }
                _ => {}
            }
        }
        self.shelf.extend(found.into_values());
    }
    pub fn dir(&self) -> &Path {
        &self.dir
    }
    pub fn read(&self, id: &str) -> Option<Value> {
        read(&self.dir, id)
    }
    /// Are there notes for this card already?
    pub fn has(&self, id: &str) -> bool {
        self.noted.contains(id)
    }
    pub fn drawn(&self, id: &str) -> bool {
        self.drawn.contains(id)
    }
    /// Cards there is no point in dealing again.
    pub fn taken(&self) -> BTreeSet<String> {
        self.noted.union(&self.gone).cloned().collect()
    }
    /// Would working on this card be useful to anybody?
    pub fn open_seat(&self, card: &Card) -> bool {
        card.is_seed() && !self.has(&card.id) && !self.gone.contains(&card.id)
    }
    /// Finished cards nobody has judged, that suit these filters. Taste settings such as the
    /// writer only steer what gets made, so they do not hide what is already there.
    pub fn ready<'a>(&'a self, filter: &crate::Filter) -> impl Iterator<Item = &'a Card> {
        let wanted = goal(filter);
        let open = wanted == crate::Filter::default();
        self.shelf.iter().filter(move |c| {
            !self.gone.contains(&c.id)
                && !self.mine.contains(&c.id)
                && (open || goal(&c.filter) == wanted)
        })
    }
    /// Somebody's own ideas, finished and not judged yet.
    pub fn mine(&self) -> impl Iterator<Item = &Card> {
        self.shelf
            .iter()
            .filter(|c| self.mine.contains(&c.id) && !self.gone.contains(&c.id))
    }
    /// Best first, and the oldest of equals. The longer it cooks, the better the next one gets.
    fn best<'a>(&self, cards: impl Iterator<Item = &'a Card>) -> Vec<&'a Card> {
        let mut cards: Vec<_> = cards.collect();
        cards.sort_by_key(|c| std::cmp::Reverse(self.marks.get(&c.id).copied()));
        cards
    }
    /// The next one to read. Your own go first, then the ones with a picture, since those are
    /// complete.
    pub fn next(&self, filter: &crate::Filter, not: &str) -> Option<Card> {
        let mut queue: Vec<_> = self.mine().collect();
        queue.extend(self.best(self.ready(filter)));
        queue.retain(|c| c.id != not);
        let complete = queue.iter().find(|c| self.drawn(&c.id));
        complete.or(queue.first()).map(|c| (*c).clone())
    }
    /// Everything finished that nobody has judged.
    pub fn stocked(&self) -> usize {
        self.shelf
            .iter()
            .filter(|c| !self.gone.contains(&c.id))
            .count()
    }
    /// A requested pair can use the last slot, even when automatic dealing ran dry.
    pub fn room_for_more(&self, filter: &crate::Filter) -> bool {
        let total = self.stocked();
        if !self.wanted().is_empty() {
            return total < FULL;
        }
        total < FULL - RESERVED - 2 * FIRST_FEW
            || (total < FULL - RESERVED && self.ready(filter).take(FIRST_FEW).count() < FIRST_FEW)
    }
    /// Finished cards without a picture, the next ones to be read first.
    pub fn bare(&self) -> impl Iterator<Item = &Card> {
        self.bare_for(&crate::Filter::default())
    }
    /// Pictures for another filter can wait until somebody switches back.
    pub fn bare_for(&self, filter: &crate::Filter) -> std::vec::IntoIter<&Card> {
        let bare = self
            .mine()
            .chain(self.ready(filter))
            .filter(|c| !self.drawn.contains(&c.id));
        self.best(bare).into_iter()
    }

    /// Keep a finished card. Replaces an earlier version of the same one, and nothing else.
    pub fn put(&mut self, card: &Card, result: &Value) -> Result<(), String> {
        if !valid(&card.id) || result["parent"].as_str() != Some(&card.id) {
            return Err("These notes belong to another card".into());
        }
        if self.dir.is_symlink() {
            return Err("Choose a real preview folder instead of a symbolic link.".into());
        }
        let path = self.dir.join(format!("{}.json", card.id));
        if path.exists()
            && self
                .read(&card.id)
                .is_none_or(|old| old["card"].is_null() || guest(&old))
        {
            return Err("This card already has notes from somebody else".into());
        }
        let mut kept = json!({"card":card,"verified":false});
        for key in [
            "parent", "asked", "model", "text", "scene", "notes", "sources", "workshop", "chat",
            "before", "build", "review",
        ] {
            if !result[key].is_null() {
                kept[key] = result[key].clone();
            }
        }
        self.store(&path, &kept)?;
        self.noted.insert(card.id.clone());
        self.marks.insert(card.id.clone(), marks(&kept));
        if asked(&kept) {
            self.mine.insert(card.id.clone());
        }
        self.ledger.wanted.retain(|c| c.id != card.id);
        match self.shelf.iter_mut().find(|c| c.id == card.id) {
            Some(old) => *old = card.clone(),
            None => self.shelf.push(card.clone()),
        }
        self.write()
    }
    fn store(&self, path: &Path, value: &Value) -> Result<(), String> {
        let data = value.to_string();
        if data.len() as u64 > LIMIT && path.extension() == Some("json".as_ref()) {
            return Err("These notes are too long to keep".into());
        }
        fs::create_dir_all(&self.dir).map_err(text)?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, data).map_err(text)?;
        fs::rename(&tmp, path).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            text(e)
        })
    }
    fn write(&self) -> Result<(), String> {
        self.store(&self.dir.join("pantry.list"), &json!(self.ledger))
    }
    pub fn picture(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.png"))
    }
    pub fn hung(&mut self, id: &str) {
        self.drawn.insert(id.into());
    }
    /// Take a picture down because the idea changed.
    pub fn redraw(&mut self, id: &str) {
        if valid(id) && self.shelf.iter().any(|c| c.id == id) {
            let _ = fs::remove_file(self.picture(id));
            self.drawn.remove(id);
        }
    }

    /// What somebody has liked and passed on lately, for the people coming up with the next
    /// ones. Collection has the newest like first. Says nothing until there are a few.
    pub fn taste(&self, liked: &[Card]) -> String {
        self.taste_excluding(liked, &BTreeSet::new())
    }

    /// Losing interest later is neutral. The pass ledger also contains saved cards.
    pub fn taste_excluding(&self, liked: &[Card], faded: &BTreeSet<String>) -> String {
        const LATEST: usize = 6;
        let line = |id: &str| {
            if faded.contains(id) {
                return None;
            }
            let notes = self.read(id)?["notes"].take();
            let (name, tagline) = (notes["name"].as_str()?, notes["tagline"].as_str()?);
            (!name.is_empty() && !tagline.is_empty()).then(|| format!("{name} ({tagline})"))
        };
        let kept: Vec<_> = liked
            .iter()
            .filter_map(|c| line(&c.id))
            .take(LATEST)
            .collect();
        if kept.len() < 3 {
            return String::new();
        }
        let passed: Vec<_> = self
            .ledger
            .passed
            .iter()
            .rev()
            .filter(|id| !liked.iter().any(|c| c.id == **id))
            .filter_map(|id| line(id))
            .take(LATEST)
            .collect();
        let mut out = format!("Kept: {}", kept.join("; "));
        if !passed.is_empty() {
            out.push_str(&format!("\nPassed on: {}", passed.join("; ")));
        }
        out
    }

    pub fn wanted(&self) -> &[Card] {
        &self.ledger.wanted
    }
    pub fn want(&mut self, card: Card) -> Result<(), String> {
        if !self.ledger.wanted.iter().any(|c| c.id == card.id) {
            self.ledger.wanted.push(card);
        }
        self.write()
    }
    /// Somebody decided. A no loses its files once Undo can no longer reach it.
    pub fn pass(&mut self, id: &str, liked: &BTreeSet<&str>) -> Result<(), String> {
        if self.gone.insert(id.into()) {
            self.ledger.passed.push_back(id.into());
            self.remember(id, liked.contains(id));
        }
        self.ledger.wanted.retain(|c| c.id != id);
        if let Some(at) = self.ledger.passed.len().checked_sub(GRACE + 1) {
            let old = self.ledger.passed[at].clone();
            if !liked.contains(old.as_str()) {
                self.discard(&old);
            }
        }
        if self.ledger.passed.len() > REMEMBERED
            && let Some(old) = self.ledger.passed.pop_front()
        {
            self.gone.remove(&old);
        }
        self.write()
    }
    fn remember(&mut self, id: &str, liked: bool) {
        let Some(saved) = self.read(id).filter(|v| v["workshop"].is_object()) else {
            return;
        };
        let [who, ..] = crate::team::pitcher(&saved, crate::team::winner(&saved));
        self.ledger.decided.push_back(Decision {
            id: id.into(),
            liked,
            marks: marks(&saved),
            model: saved["model"].as_str().unwrap_or_default().into(),
            who,
        });
        if self.ledger.decided.len() > REMEMBERED {
            self.ledger.decided.pop_front();
        }
    }
    /// How many of a character's ideas somebody kept.
    pub fn kept_from(&self, who: &str) -> usize {
        let kept = self.ledger.decided.iter().filter(|d| d.liked);
        kept.filter(|d| d.who == who).count()
    }
    /// How often the reader gave an idea that was kept more than one that was not, out of 100.
    /// 50 is a coin. Says nothing until there are enough of both.
    pub fn agreement(&self) -> Option<(usize, usize)> {
        let all = &self.ledger.decided;
        let (kept, passed): (Vec<_>, Vec<_>) = all.iter().partition(|d| d.liked);
        if all.len() < ENOUGH || kept.len() < EACH_WAY || passed.len() < EACH_WAY {
            return None;
        }
        let halves: usize = kept
            .iter()
            .flat_map(|k| passed.iter().map(|p| k.marks.cmp(&p.marks)))
            .map(|order| match order {
                std::cmp::Ordering::Greater => 2,
                std::cmp::Ordering::Equal => 1,
                std::cmp::Ordering::Less => 0,
            })
            .sum();
        Some((halves * 50 / (kept.len() * passed.len()), all.len()))
    }
    /// Only files the workshop made. Notes from an agent have no card in them and stay.
    fn discard(&mut self, id: &str) {
        let Some(at) = self.shelf.iter().position(|c| c.id == id) else {
            return;
        };
        if self.read(id).is_some_and(|v| guest(&v)) {
            return;
        }
        self.shelf.remove(at);
        let _ = fs::remove_file(self.dir.join(format!("{id}.json")));
        let _ = fs::remove_file(self.picture(id));
        self.noted.remove(id);
        self.mine.remove(id);
        self.drawn.remove(id);
        self.marks.remove(id);
    }
    /// Undo brought this one back.
    pub fn back(&mut self, id: &str) -> Result<(), String> {
        if self.gone.remove(id) {
            self.ledger.passed.retain(|p| p != id);
            self.ledger.decided.retain(|d| d.id != id);
            return self.write();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Deck, Filter};

    #[test]
    fn new_filters_and_picked_pairs_share_a_bounded_shelf() {
        let dir = std::env::temp_dir().join(format!("ideate-reserve-{}", std::process::id()));
        let mut pantry = Pantry::open(&dir);
        let all = Filter::default();
        let games = Filter {
            kind: "game".into(),
            ..Default::default()
        };
        let deck = Deck::new(all.clone(), 7).unwrap();
        let game = Deck::new(games.clone(), 8).unwrap();
        pantry
            .shelf
            .extend((0..(FULL - RESERVED - 2 * FIRST_FEW)).map(|i| deck.at(i as u64)));
        assert!(!pantry.room_for_more(&all));
        assert!(pantry.room_for_more(&games));
        assert!(pantry.next(&games, "").is_none());
        assert!(pantry.bare_for(&games).next().is_none());
        pantry
            .shelf
            .extend((0..FIRST_FEW).map(|i| game.at(i as u64)));
        assert!(!pantry.room_for_more(&games));
        let id = pantry.next(&games, "").unwrap().id;
        pantry.pass(&id, &BTreeSet::new()).unwrap();
        assert!(pantry.room_for_more(&games));
        pantry.back(&id).unwrap();
        assert!(!pantry.room_for_more(&games));
        assert_eq!(pantry.next(&all, "").unwrap(), deck.at(0));
        pantry
            .shelf
            .extend((0..FIRST_FEW).map(|i| deck.at(500 + i as u64)));
        pantry.want(deck.at(600)).unwrap();
        assert!(pantry.room_for_more(&all));
        pantry
            .shelf
            .extend((0..RESERVED).map(|i| deck.at(700 + i as u64)));
        assert_eq!(pantry.stocked(), FULL);
        assert!(!pantry.room_for_more(&games));
        assert_eq!(pantry.wanted().len(), 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn what_an_agent_leaves_stands_on_the_shelf_and_stays() {
        let dir = std::env::temp_dir().join(format!("ideate-guest-{}", std::process::id()));
        let mut pantry = Pantry::open(&dir);
        let deck = Deck::new(Filter::default(), 7).unwrap();
        let card = deck.at(0);
        assert_eq!(pantry.stocked(), 0);
        // Half a file is left for the next look.
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("{}.json", card.id));
        fs::write(&path, "{\"parent\":").unwrap();
        pantry.look();
        assert_eq!(pantry.stocked(), 0);
        let left = json!({"parent":card.id,"by":"agent","card":card,"notes":{"name":"Kept"}});
        fs::write(&path, left.to_string()).unwrap();
        pantry.look();
        pantry.look();
        assert_eq!(pantry.stocked(), 1);
        assert_eq!(pantry.next(&Filter::default(), "").unwrap().id, card.id);
        // A local model does not write over it, and passing on it does not delete it.
        assert!(pantry.put(&card, &json!({"parent":card.id})).is_err());
        pantry.discard(&card.id);
        assert!(path.exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn taste_needs_a_few_likes_and_leaves_out_what_was_only_passed_by_accident() {
        let dir = std::env::temp_dir().join(format!("ideate-taste-{}", crate::session::seed_now()));
        let deck = Deck::new(Filter::default(), 9).unwrap();
        let cards: Vec<_> = (0..5).map(|n| deck.at(n)).collect();
        let mut pantry = Pantry::open(&dir);
        for (n, card) in cards.iter().enumerate() {
            let notes = json!({"name":format!("Idea {n}"),"tagline":format!("Line {n}.")});
            let result = json!({"parent":card.id,"text":"A · b","notes":notes});
            pantry.put(card, &result).unwrap();
        }
        let liked: BTreeSet<_> = cards[..3].iter().map(|c| c.id.as_str()).collect();
        for card in &cards[..4] {
            pantry.pass(&card.id, &liked).unwrap();
        }
        assert_eq!(pantry.taste(&cards[..2]), "", "too early to tell");
        let faded = BTreeSet::from([cards[3].id.clone()]);
        let taste = pantry.taste_excluding(&cards[..4], &faded);
        assert_eq!(
            taste,
            "Kept: Idea 0 (Line 0.); Idea 1 (Line 1.); Idea 2 (Line 2.)"
        );
        assert_eq!(pantry.taste_excluding(&cards[..3], &faded), taste);
        assert_eq!(pantry.taste_excluding(&cards[1..4], &faded), "");
        assert_eq!(
            pantry.taste(&cards[..3]),
            "Kept: Idea 0 (Line 0.); Idea 1 (Line 1.); Idea 2 (Line 2.)\nPassed on: Idea 3 (Line 3.)"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_reader_is_compared_with_what_people_really_kept() {
        let dir = std::env::temp_dir().join(format!("ideate-judge-{}", crate::session::seed_now()));
        let deck = Deck::new(Filter::default(), 5).unwrap();
        let mut pantry = Pantry::open(&dir);
        for n in 0..40u64 {
            let card = deck.at(n);
            // Bea pitched them all. Every third is kept, and those have the better marks.
            let team = crate::team::minutes(&crate::team::cast()[4..8]);
            let result = json!({"parent":card.id,"text":"A · b","model":"m","review":{"total":if n % 3 == 0 { 35 } else { 25 }},
                "workshop":{"team":team,"verdict":{"pick":1}}});
            pantry.put(&card, &result).unwrap();
            let liked: BTreeSet<_> = (n % 3 == 0)
                .then_some(card.id.as_str())
                .into_iter()
                .collect();
            pantry.pass(&card.id, &liked).unwrap();
            assert_eq!(pantry.agreement().is_some(), n >= 29, "{n}");
        }
        let mut pantry = Pantry::open(&dir);
        assert_eq!(pantry.agreement(), Some((100, 40)));
        assert_eq!((pantry.kept_from("bea"), pantry.kept_from("riff")), (14, 0));
        pantry.back(&deck.at(39).id).unwrap();
        assert_eq!(pantry.kept_from("bea"), 13);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn finished_ideas_wait_survive_a_restart_and_leave_after_a_no() {
        let dir =
            std::env::temp_dir().join(format!("ideate-pantry-{}", crate::session::seed_now()));
        let filter = Filter::default();
        let deck = Deck::new(filter.clone(), 7).unwrap();
        let cards: Vec<_> = (0..20).map(|n| deck.at(n)).collect();
        let mut pantry = Pantry::open(&dir);
        assert!(!dir.exists(), "looking changes nothing");
        let result = |c: &Card, text: &str| json!({"parent":c.id,"text":text,"draft":"scratch"});
        for card in &cards {
            assert!(pantry.open_seat(card));
            pantry.put(card, &result(card, "A · b")).unwrap();
        }
        assert!(pantry.put(&cards[0], &result(&cards[1], "x")).is_err());
        assert!(pantry.read(&cards[0].id).unwrap()["draft"].is_null());
        pantry
            .put(&cards[0], &result(&cards[0], "Changed"))
            .unwrap();
        fs::write(pantry.picture(&cards[0].id), "png").unwrap();
        let mut better = result(&cards[9], "Best");
        better["workshop"] = json!({"verdict":{"pick":2,"doubts":[{"total":9},{"total":33}]}});
        pantry.put(&cards[9], &better).unwrap();
        assert_eq!(pantry.next(&filter, "").unwrap(), cards[9]);
        assert_eq!(pantry.bare().next().unwrap(), &cards[9]);
        // An agent's notes are never replaced.
        let theirs = deck.at(30);
        let note = json!({"parent":theirs.id,"text":"Mine"}).to_string();
        fs::write(dir.join(format!("{}.json", theirs.id)), note).unwrap();
        // Your own idea is kept apart from the ones that were dealt.
        let own = deck.at(32);
        let mut asked = result(&own, "Lighthouse");
        asked["asked"] = json!("A lighthouse for ghosts");
        pantry.put(&own, &asked).unwrap();
        pantry.want(deck.at(31)).unwrap();

        let mut pantry = Pantry::open(&dir);
        assert_eq!(pantry.ready(&filter).count(), 20);
        assert_eq!(pantry.bare().count(), 20);
        assert_eq!(pantry.mine().collect::<Vec<_>>(), [&own]);
        assert_eq!(pantry.stocked(), 21);
        assert_eq!(pantry.next(&filter, "").unwrap(), cards[0]);
        assert_eq!(pantry.next(&filter, &cards[0].id).unwrap(), own);
        let writer = Filter {
            prefer: "device".into(),
            ..filter.clone()
        };
        assert_eq!(pantry.ready(&writer).count(), 20);
        assert_eq!(pantry.wanted().len(), 1);
        assert!(pantry.has(&theirs.id) && !pantry.open_seat(&theirs));
        assert!(pantry.put(&theirs, &result(&theirs, "Taken")).is_err());
        let other = Filter {
            kind: "game".into(),
            ..Default::default()
        };
        assert_eq!(pantry.ready(&other).count(), 0);

        // The first two are decided. One is liked. Ten decisions later only that one is left.
        let liked = BTreeSet::from([cards[1].id.as_str()]);
        for card in &cards[..2] {
            pantry.pass(&card.id, &liked).unwrap();
        }
        assert!(pantry.read(&cards[0].id).is_some(), "Undo still works");
        pantry.back(&cards[0].id).unwrap();
        assert_eq!(pantry.ready(&filter).count(), 19);
        for card in &cards[..16] {
            pantry.pass(&card.id, &liked).unwrap();
        }
        assert!(pantry.read(&cards[0].id).is_none());
        assert!(!pantry.picture(&cards[0].id).exists());
        assert!(pantry.read(&cards[1].id).is_some());
        assert!(pantry.read(&theirs.id).is_some());
        assert!(read(&dir, "../up").is_none());
        fs::remove_dir_all(dir).unwrap();
    }
}
