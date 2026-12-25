//! Whether an idea still sounds good after a couple of days. A thumbs-up says it was fun to
//! read. Wanting to build it on Sunday says it was good. The answers stay in one small file.
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// How long to leave an idea alone before asking.
pub const WAIT: u64 = 48 * 60 * 60;

#[derive(Clone, Serialize, Deserialize)]
struct Like {
    since: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    still: Option<bool>,
    /// It was a finished idea by the time they answered, and not just the raw card.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    finished: bool,
}

#[derive(Default)]
pub struct Later {
    path: Option<PathBuf>,
    likes: BTreeMap<String, Like>,
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

impl Later {
    /// A file that cannot be read costs a few answers and never stops the app.
    pub fn open(home: &Path) -> Self {
        let path = home.join("later.json");
        let likes = fs::read(&path)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        Self {
            path: Some(path),
            likes,
        }
    }
    /// Start the clock for new likes and forget the ones that were taken out unanswered.
    pub fn note<'a>(
        &mut self,
        liked: impl Iterator<Item = &'a str>,
        now: u64,
    ) -> Result<(), String> {
        let liked: BTreeSet<_> = liked.collect();
        let before = self.likes.len();
        self.likes
            .retain(|id, like| like.still.is_some() || liked.contains(id.as_str()));
        let mut changed = self.likes.len() != before;
        for id in liked {
            self.likes.entry(id.to_owned()).or_insert_with(|| {
                changed = true;
                Like {
                    since: now,
                    still: None,
                    finished: false,
                }
            });
        }
        if changed { self.store() } else { Ok(()) }
    }
    /// The like that has waited longest, once it has waited long enough.
    pub fn due<'a>(&self, liked: impl Iterator<Item = &'a str>, now: u64) -> Option<&'a str> {
        liked
            .filter_map(|id| Some((self.likes.get(id)?, id)))
            .filter(|(like, _)| like.still.is_none() && now.saturating_sub(like.since) >= WAIT)
            .min_by_key(|(like, _)| like.since)
            .map(|(_, id)| id)
    }
    pub fn answer(&mut self, id: &str, still: bool, finished: bool) -> Result<(), String> {
        let like = self.likes.get_mut(id).ok_or("Missing idea")?;
        like.still = Some(still);
        like.finished = finished;
        self.store()
    }
    /// Liked once and not any more. No example for the writers to follow.
    pub fn faded(&self) -> BTreeSet<String> {
        let gone = self.likes.iter().filter(|(_, l)| l.still == Some(false));
        gone.map(|(id, _)| id.clone()).collect()
    }
    /// How many still appealed and how many were asked about, raw cards or finished ideas.
    pub fn tally(&self, finished: bool) -> (usize, usize) {
        let asked = self.likes.values().filter(|like| like.finished == finished);
        let answers: Vec<_> = asked.filter_map(|like| like.still).collect();
        (answers.iter().filter(|yes| **yes).count(), answers.len())
    }
    fn store(&self) -> Result<(), String> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let data = serde_json::to_vec(&self.likes).map_err(|e| e.to_string())?;
        crate::session::replace(path, &data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_asks_once_after_two_days_and_oldest_first() {
        let dir = std::env::temp_dir().join(format!("ideate-later-{}", crate::session::seed_now()));
        let mut later = Later::open(&dir);
        later.note(["a", "b"].into_iter(), 1000).unwrap();
        later.note(["c", "a", "b"].into_iter(), 1060).unwrap();
        let all = || ["c", "b", "a"].into_iter();
        assert_eq!(later.due(all(), 999 + WAIT), None);
        assert!(later.due(all(), 1000 + WAIT).is_some_and(|id| id != "c"));
        // A clock that was set back is not an error.
        assert_eq!(later.due(all(), 5), None);
        let mut later = Later::open(&dir);
        later.answer("a", true, false).unwrap();
        later.answer("b", false, true).unwrap();
        assert!(later.answer("z", true, true).is_err());
        assert_eq!(later.due(all(), 1060 + WAIT), Some("c"));
        assert_eq!(later.faded().into_iter().collect::<Vec<_>>(), ["b"]);
        // Taking a like out keeps the answer and drops the question.
        later.note([].into_iter(), 2000).unwrap();
        let later = Later::open(&dir);
        assert_eq!((later.tally(false), later.tally(true)), ((1, 1), (0, 1)));
        assert_eq!(later.due(all(), 9000 + WAIT), None);
        fs::write(dir.join("later.json"), "{").unwrap();
        assert_eq!(Later::open(&dir).tally(true), (0, 0));
        fs::remove_dir_all(dir).unwrap();
    }
}
