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
    #[serde(default, skip_serializing_if = "Feedback::empty")]
    feedback: Feedback,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Prototype {
    Untried,
    Stalled,
    Worked,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub struct Feedback {
    pub funny: Option<bool>,
    pub prototype: Option<Prototype>,
}
impl Feedback {
    fn empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Local answers are independent. In particular, silence is not "Not tried".
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Outcome {
    #[default]
    All,
    ToTry,
    Interested,
    Laughed,
    Untried,
    Stalled,
    Worked,
}

impl Outcome {
    pub const OPTIONS: [(Self, &'static str, &'static str); 7] = [
        (Self::All, "all", "All outcomes"),
        (Self::ToTry, "to-try", "Still want to try"),
        (Self::Interested, "interested", "Still interested"),
        (Self::Laughed, "laughed", "Made me laugh"),
        (Self::Untried, "untried", "Not tried"),
        (Self::Stalled, "stalled", "Got stuck"),
        (Self::Worked, "worked", "Working prototype"),
    ];
}

/// Counts only. No titles, free text, identifiers or file paths.
#[derive(Default, Serialize, Debug)]
pub struct Counts {
    pub saved: usize,
    pub humor_answers: usize,
    pub laughed: usize,
    pub intent_answers: usize,
    pub still_interested: usize,
    pub untried: usize,
    pub stalled: usize,
    pub worked: usize,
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
        self.likes.retain(|id, like| {
            like.still.is_some() || !like.feedback.empty() || liked.contains(id.as_str())
        });
        let mut changed = self.likes.len() != before;
        for id in liked {
            self.likes.entry(id.to_owned()).or_insert_with(|| {
                changed = true;
                Like {
                    since: now,
                    still: None,
                    finished: false,
                    feedback: Feedback::default(),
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
        let old = (like.still, like.finished);
        like.still = Some(still);
        like.finished = finished;
        if let Err(e) = self.store() {
            let like = self.likes.get_mut(id).unwrap();
            (like.still, like.finished) = old;
            return Err(e);
        }
        Ok(())
    }
    pub fn feedback(&self, id: &str) -> Feedback {
        self.likes.get(id).map(|l| l.feedback).unwrap_or_default()
    }

    pub fn record(&mut self, id: &str, feedback: Feedback) -> Result<(), String> {
        let like = self.likes.get_mut(id).ok_or("Missing idea")?;
        let old = std::mem::replace(&mut like.feedback, feedback);
        if let Err(e) = self.store() {
            self.likes.get_mut(id).unwrap().feedback = old;
            return Err(e);
        }
        Ok(())
    }

    /// Apply only to current Collection cards, just like the aggregate report.
    pub fn matches(&self, id: &str, outcome: Outcome) -> bool {
        let Some(like) = self.likes.get(id) else {
            return outcome == Outcome::All;
        };
        let interested = like.still == Some(true);
        let prototype = like.feedback.prototype;
        match outcome {
            Outcome::All => true,
            Outcome::ToTry => interested && prototype == Some(Prototype::Untried),
            Outcome::Interested => interested,
            Outcome::Laughed => like.feedback.funny == Some(true),
            Outcome::Untried => prototype == Some(Prototype::Untried),
            Outcome::Stalled => prototype == Some(Prototype::Stalled),
            Outcome::Worked => prototype == Some(Prototype::Worked),
        }
    }

    pub fn report(&self, cards: &[crate::Card]) -> BTreeMap<String, Counts> {
        let mut groups = BTreeMap::<String, Counts>::new();
        for card in cards {
            let c = groups.entry(card.tone.clone()).or_default();
            c.saved += 1;
            let Some(like) = self.likes.get(&card.id) else {
                continue;
            };
            c.humor_answers += usize::from(like.feedback.funny.is_some());
            c.laughed += usize::from(like.feedback.funny == Some(true));
            c.intent_answers += usize::from(like.still.is_some());
            c.still_interested += usize::from(like.still == Some(true));
            match like.feedback.prototype {
                Some(Prototype::Worked) => c.worked += 1,
                Some(Prototype::Stalled) => c.stalled += 1,
                Some(Prototype::Untried) => c.untried += 1,
                None => {}
            }
        }
        groups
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
    fn answers_are_independent_across_tones_and_unanswered_is_unknown() {
        let mut later = Later::default();
        let mut cards = vec![];
        for tone in ["grounded", "twisted", "wild"] {
            let deck = crate::Deck::new(
                crate::Filter {
                    tone: tone.into(),
                    ..Default::default()
                },
                731,
            )
            .unwrap();
            cards.extend((0..50).map(|i| deck.at(i)));
        }
        later.note(cards.iter().map(|c| c.id.as_str()), 0).unwrap();
        for (i, c) in cards.iter().enumerate() {
            let funny = match i / 50 {
                0 => None,
                1 => Some(false),
                _ => Some(true),
            };
            let prototype = match i % 5 {
                0 => Some(Prototype::Worked),
                1 => Some(Prototype::Stalled),
                2 => Some(Prototype::Untried),
                _ => None,
            };
            later.record(&c.id, Feedback { funny, prototype }).unwrap();
        }
        let report = later.report(&cards);
        assert_eq!(report.len(), 3);
        for group in report.values() {
            assert_eq!(
                (
                    group.saved,
                    group.untried,
                    group.stalled,
                    group.worked,
                    group.intent_answers
                ),
                (50, 10, 10, 10, 0)
            );
        }
        assert_eq!(report["grounded"].humor_answers, 0);
        assert_eq!(report["twisted"].humor_answers, 50);
        assert_eq!(report["twisted"].laughed, 0);
        assert_eq!(report["wild"].laughed, 50);
    }

    #[test]
    fn failed_intent_save_keeps_the_question_due() {
        let mut log = Later::default();
        log.note(["one"].into_iter(), 0).unwrap();
        // A file cannot serve as the settings directory.
        log.path = Some(std::env::current_exe().unwrap().join("later.json"));
        assert!(log.answer("one", true, true).is_err());
        assert!(!log.matches("one", Outcome::Interested));
        assert_eq!(log.due(["one"].into_iter(), WAIT), Some("one"));
    }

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
