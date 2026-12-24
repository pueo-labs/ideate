//! Measure what a long session feels like. These checks find repetition and
//! broken sentences. They cannot tell a good idea from a dull one.
use crate::{Card, Deck, Filter};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// The shortest run of cards that should pass before any activity returns.
pub const FRESH: usize = 30;
const SEEDS: u64 = 3;

#[derive(Serialize)]
pub struct Lane {
    pub name: String,
    /// The earliest card, counting from one, that repeats an activity. Zero means none did.
    pub first_repeat: usize,
    pub activities: usize,
    pub settings: usize,
    /// Average share of a hand of ten that repeats an activity from the last thirty cards.
    pub stale: f64,
}
#[derive(Serialize)]
pub struct Report {
    pub count: usize,
    pub lanes: Vec<Lane>,
    pub problems: Vec<String>,
    pub passed: bool,
}

fn sentences(text: &str) -> impl Iterator<Item = &str> {
    text.split_inclusive(['.', '?', '!'])
        .map(str::trim)
        .filter(|s| s.split_whitespace().count() > 3)
}

/// Mistakes a reader would notice before thinking about the idea.
pub fn proofread(card: &Card) -> Vec<String> {
    let mut found = vec![];
    let mut seen = BTreeMap::new();
    for (name, text) in [
        ("pitch", &card.premise),
        ("session", &card.product),
        ("why", &card.why),
        ("first build", &card.slice),
        ("test", &card.test),
    ] {
        // Short cards leave the session and the reason to whoever fleshes them out.
        let optional = matches!(name, "session" | "why") && card.blocks().is_some();
        if text.trim().is_empty() && !optional {
            found.push(format!("{name} is empty"));
        }
        if text.contains(['{', '}']) {
            found.push(format!("{name} has an unfilled part"));
        }
        for s in sentences(text) {
            if let Some(first) = seen.insert(s, name) {
                found.push(format!("{name} repeats a sentence from {first}: {s}"));
            }
        }
        let words: Vec<_> = text.split_whitespace().collect();
        for pair in words.windows(2) {
            let next = pair[1].trim_start_matches(|c: char| !c.is_alphanumeric());
            if pair[0] == next && !matches!(next, "that" | "had") {
                found.push(format!("{name} says `{} {}`", pair[0], pair[1]));
            }
            let vowel = !matches!(next, "and" | "or" | "is")
                && next.starts_with(['a', 'e', 'i', 'o', 'u'])
                && !["one", "uni", "use", "usu", "eu"]
                    .iter()
                    .any(|p| next.starts_with(p));
            if matches!(pair[0], "a" | "A") && vowel
                || matches!(pair[0], "an" | "An")
                    && !vowel
                    && next.starts_with(|c: char| c.is_ascii_lowercase() && c != 'h')
            {
                found.push(format!("{name} says `{} {}`", pair[0], pair[1]));
            }
        }
    }
    let length = card.premise.split_whitespace().count();
    let most = if card.blocks().is_some() { 38 } else { 75 };
    if length > most {
        found.push(format!("pitch runs to {length} words"));
    }
    found
}

struct Sample {
    first: Option<usize>,
    activities: usize,
    settings: usize,
    stale: usize,
    problems: BTreeSet<String>,
}

fn sample(filter: &Filter, seed: u64, count: usize) -> Result<Sample, String> {
    let deck = Deck::new(filter.clone(), seed)?;
    let cards: Vec<_> = (0..count as u64).map(|i| deck.at(i)).collect();
    let kinds: Vec<_> = cards.iter().map(Card::activity).collect();
    let settings: BTreeSet<_> = cards.iter().map(Card::setting).collect();
    let mut seen = BTreeSet::new();
    let (mut first, mut stale) = (None, 0);
    for (n, kind) in kinds.iter().enumerate() {
        if !seen.insert(kind) {
            first.get_or_insert(n + 1);
        }
        stale += usize::from(kinds[n.saturating_sub(FRESH)..n].contains(kind));
    }
    Ok(Sample {
        first,
        activities: seen.len(),
        settings: settings.len(),
        stale,
        problems: cards
            .iter()
            .flat_map(|c| proofread(c).into_iter().map(|p| format!("{}: {p}", c.idea)))
            .collect(),
    })
}

/// Report the worst seed, so one lucky shuffle cannot hide a thin deck.
fn lane(
    name: &str,
    filter: &Filter,
    seed: u64,
    count: usize,
) -> Result<(Lane, BTreeSet<String>), String> {
    let samples = std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..SEEDS)
            .map(|n| scope.spawn(move || sample(filter, seed.wrapping_add(n), count)))
            .collect();
        jobs.into_iter()
            .map(|j| j.join().map_err(|_| "Audit stopped early".to_owned())?)
            .collect::<Result<Vec<_>, String>>()
    })?;
    let stale: usize = samples.iter().map(|s| s.stale).sum();
    let share = stale as f64 / (count as u64 * SEEDS) as f64;
    let lane = Lane {
        name: name.into(),
        first_repeat: samples.iter().filter_map(|s| s.first).min().unwrap_or(0),
        activities: samples.iter().map(|s| s.activities).min().unwrap_or(0),
        settings: samples.iter().map(|s| s.settings).min().unwrap_or(0),
        stale: (share * 1000.).round() / 1000.,
    };
    Ok((lane, samples.into_iter().flat_map(|s| s.problems).collect()))
}

/// With no filter, walk the choices people actually make in Discover.
pub fn audit(filter: Filter, seed: u64, count: usize) -> Result<Report, String> {
    if !(FRESH..=2000).contains(&count) {
        return Err(format!("Audit between {FRESH} and 2000 cards per seed"));
    }
    let mut problems = BTreeSet::new();
    let mut lanes = vec![];
    if filter == Filter::default() {
        for (name, kind, platform, era) in [
            ("everything", "", "", ""),
            ("games", "game", "", ""),
            ("phone games", "game", "ios,android", ""),
            ("retro games", "game", "", "retro"),
            ("NES games", "game", "nes", ""),
            ("console games", "game", "switch", ""),
            ("phone apps", "app", "ios,android", ""),
            ("desktop apps", "app", "macos,windows,linux", ""),
            ("tools", "tool", "", ""),
            ("services", "service", "", ""),
            ("firmware", "firmware", "", ""),
        ] {
            let filter = Filter {
                kind: kind.into(),
                platform: platform.into(),
                era: era.into(),
                ..Default::default()
            };
            let (row, found) = lane(name, &filter, seed, count)?;
            lanes.push(row);
            problems.extend(found);
        }
    } else {
        let (row, found) = lane("your filters", &filter, seed, count)?;
        lanes.push(row);
        problems.extend(found);
    }
    let passed = problems.is_empty()
        && lanes
            .iter()
            .all(|l| l.first_repeat == 0 || l.first_repeat > FRESH);
    Ok(Report {
        count,
        lanes,
        problems: problems.into_iter().collect(),
        passed,
    })
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        writeln!(
            f,
            "{} cards from each of {SEEDS} seeds. Worst seed shown.\n",
            self.count
        )?;
        writeln!(
            f,
            "{:<15}{:>14}{:>12}{:>10}{:>8}",
            "", "first repeat", "activities", "settings", "stale"
        )?;
        for l in &self.lanes {
            let first = if l.first_repeat == 0 {
                "none".into()
            } else {
                format!("card {}", l.first_repeat)
            };
            writeln!(
                f,
                "{:<15}{first:>14}{:>12}{:>10}{:>7.0}%",
                l.name,
                l.activities,
                l.settings,
                l.stale * 100.
            )?;
        }
        writeln!(f, "\n{} writing problems", self.problems.len())?;
        for p in self.problems.iter().take(40) {
            writeln!(f, "  {p}")?;
        }
        write!(f, "\n{}", if self.passed { "Passed" } else { "Failed" })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lane_stays_fresh_and_reads_cleanly() {
        let report = audit(Filter::default(), 731, 100).unwrap();
        assert!(report.passed, "{report}");
        assert!(audit(Filter::default(), 1, 5).is_err());
    }

    #[test]
    fn a_reader_would_notice_these() {
        let mut card = Deck::new(Filter::default(), 1).unwrap().at(0);
        assert!(proofread(&card).is_empty());
        card.why = "Take a apple to the the {goal}.".into();
        card.slice = card.why.clone();
        card.product.clear();
        card.engine = "0.1.3".into();
        let found = proofread(&card).join("\n");
        for clue in [
            "a apple",
            "the the",
            "unfilled",
            "repeats a sentence",
            "session is empty",
        ] {
            assert!(found.contains(clue), "{found}");
        }
    }
}
