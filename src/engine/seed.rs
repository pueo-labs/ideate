//! Deal raw ingredients: what to build, where it runs, and two concepts from different worlds.
//!
//! A card says nothing about how the concepts fit. That is the whole job of whoever picks it
//! up, a person or a model, so the lists only have to be rich and the pairs far apart.
use super::{Card, Filter, Idea, Rng};
use std::{
    collections::BTreeSet,
    sync::{LazyLock, OnceLock},
};

pub(super) const SOURCES: &[(&str, &str)] = &[
    (
        "concepts",
        include_str!("../../catalog/decks/3/concepts.deck"),
    ),
    ("more", include_str!("../../catalog/decks/4/concepts.deck")),
    (
        "collisions",
        include_str!("../../catalog/decks/5/concepts.deck"),
    ),
];
const ANGLES: [&str; 3] = [
    include_str!("../../catalog/decks/3/angles.deck"),
    include_str!("../../catalog/decks/4/angles.deck"),
    include_str!("../../catalog/decks/5/angles.deck"),
];
/// Cards to plan before the schedule starts over.
const HORIZON: usize = 1000;
const HEAD: usize = 60;
/// Worlds that sit too close together to surprise anybody.
const NEAR: &[(&str, &str)] = &[
    ("animals", "nature"),
    ("nature", "science"),
    ("history", "machines"),
    ("history", "myth"),
    ("myth", "rituals"),
    ("machines", "science"),
    ("city", "home"),
    ("backstage", "cinema"),
    ("backstage", "music"),
    ("backstage", "rituals"),
    ("cinema", "music"),
    ("publishing", "language"),
    ("publishing", "learning"),
    ("language", "learning"),
    ("signals", "language"),
    ("signals", "machines"),
    ("delivery", "travel"),
    ("seafaring", "travel"),
    ("seafaring", "delivery"),
    ("athletics", "play"),
    ("athletics", "body"),
    ("architecture", "city"),
    ("architecture", "home"),
    ("civic", "city"),
    ("fashion", "craft"),
    ("astronomy", "science"),
    ("astronomy", "measure"),
    ("farming", "food"),
    ("farming", "nature"),
    ("farming", "animals"),
    ("measure", "science"),
    ("geology", "nature"),
    ("geology", "science"),
    ("wetlands", "nature"),
    ("wetlands", "animals"),
    ("wetlands", "shore"),
    ("canopy", "nature"),
    ("canopy", "animals"),
    ("canopy", "gardens"),
    ("shore", "nature"),
    ("shore", "animals"),
    ("shore", "seafaring"),
    ("burrows", "nature"),
    ("burrows", "animals"),
    ("weather", "nature"),
    ("weather", "icefields"),
    ("trails", "nature"),
    ("trails", "travel"),
    ("gardens", "nature"),
    ("gardens", "farming"),
    ("icefields", "nature"),
    ("icefields", "geology"),
    ("building", "architecture"),
    ("retail", "money"),
    ("logistics", "delivery"),
    ("factory", "machines"),
    ("office", "work"),
    ("railways", "travel"),
    ("railways", "logistics"),
    ("maintenance", "machines"),
    ("utilities", "city"),
    ("pursuits", "athletics"),
    ("pursuits", "play"),
    ("pursuits", "travel"),
    ("pursuits", "trails"),
    ("playground", "play"),
    ("playground", "athletics"),
    ("playground", "pursuits"),
    ("dance", "music"),
    ("dance", "backstage"),
    ("painting", "craft"),
    ("poetry", "language"),
    ("poetry", "publishing"),
    ("hospitality", "home"),
    ("hospitality", "food"),
    ("hospitality", "travel"),
    ("circus", "backstage"),
    ("collecting", "history"),
];

/// Something worth thinking about, and where to read about it.
#[derive(Debug, PartialEq, Eq)]
pub struct Concept {
    pub world: &'static str,
    pub odd: bool,
    pub name: &'static str,
    /// The title of an English Wikipedia article.
    pub article: &'static str,
    /// A creative prompt, never a factual source or a requirement.
    pub angle: &'static str,
    pub id: String,
}

// New editions append to the list. The first 304 indices always have their old meaning.
pub(super) const THIRD_LEN: usize = 304;
pub(super) const FOURTH_LEN: usize = 512;

pub fn ingredients() -> &'static [Concept] {
    &CONCEPTS
}

pub(super) fn pair(ids: &str) -> Result<[usize; 2], String> {
    let lookup = |id: &str| {
        CONCEPTS
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| format!("Unknown ingredient {id}. See ideate ingredients."))
    };
    let (first, second) = ids
        .split_once(',')
        .ok_or("Choose two ingredient IDs separated by a comma")?;
    let pair = [lookup(first)?, lookup(second)?];
    if !apart(&CONCEPTS[pair[0]], &CONCEPTS[pair[1]]) {
        return Err("Choose ingredients from two unrelated worlds".into());
    }
    Ok(pair)
}
pub(super) static CONCEPTS: LazyLock<Vec<Concept>> = LazyLock::new(|| {
    let angles: std::collections::BTreeMap<_, _> = ANGLES
        .into_iter()
        .flat_map(str::lines)
        .map(|l| l.split_once(" | ").expect("concept and angle"))
        .collect();
    SOURCES
        .iter()
        .flat_map(|(_, text)| text.lines())
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|line| {
            let row: Vec<_> = line.split('|').map(str::trim).collect();
            assert!(
                row.len() == 4 && matches!(row[1], "plain" | "odd"),
                "{line}"
            );
            Concept {
                world: row[0],
                odd: row[1] == "odd",
                name: row[2],
                article: row[3],
                angle: angles[row[2]],
                id: super::mash::slug(row[2]),
            }
        })
        .collect()
});

fn apart(a: &Concept, b: &Concept) -> bool {
    a.world != b.world && !NEAR.contains(&(a.world, b.world)) && !NEAR.contains(&(b.world, a.world))
}

// Each edition is a prefix of CONCEPTS. A world's first index stays stable
// when new entries are appended, so every schedule can share this table.
static HOMES: LazyLock<Vec<usize>> = LazyLock::new(|| {
    let mut first = std::collections::BTreeMap::new();
    CONCEPTS
        .iter()
        .enumerate()
        .map(|(i, c)| *first.entry(c.world).or_insert(i))
        .collect()
});

static FAR: LazyLock<Vec<Vec<bool>>> = LazyLock::new(|| {
    let row = |a| CONCEPTS.iter().map(|b| apart(a, b)).collect();
    CONCEPTS.iter().map(row).collect()
});

/// A filter word as it reads after "for".
fn purpose(topic: &str) -> &str {
    match topic {
        "cozy" => "quiet evenings",
        "creative" => "creative work",
        "desk" => "your desk",
        "developer" => "developers",
        "social" => "friends",
        "action" => "getting moving",
        "puzzle" => "puzzling things out",
        "simulation" => "simulating things",
        "story" => "stories",
        "toy" => "play",
        _ => topic,
    }
}

/// What a person would call this kind of project.
pub fn label(card: &Card) -> &'static str {
    let on = |names: &[&str]| card.platform.split(',').all(|p| names.contains(&p));
    match card.kind.as_str() {
        "game" if card.route.id == "blood-cli" => "turn-based terminal game",
        "tool" if card.route.id == "blood-cli" => "terminal data tool",
        "game" if card.route.legacy() => "retro game",
        "game" if on(&["ios", "android", "ipados"]) => "mobile game",
        "game" if on(&["web"]) => "browser game",
        "game" if on(&["switch", "playstation", "xbox"]) => "console game",
        "game" if on(&["macos", "windows", "linux"]) => "desktop game",
        "game" => "game",
        "service" if card.route.capabilities.iter().any(|c| c == "managed") => "online service",
        "service" => "self-hosted service",
        "firmware" => "gadget",
        "tool" if card.family == "data" => "data tool",
        _ if on(&["ios", "android", "ipados"]) => "mobile app",
        _ if on(&["web"]) => "web app",
        _ if on(&["macos", "windows", "linux"]) => "desktop app",
        _ => "app",
    }
}

pub(super) struct Schedule {
    key: u64,
    concepts: &'static [Concept],
    pair: Option<[usize; 2]>,
    /// The places in dealt order, as an id and a tone.
    order: Vec<(&'static str, &'static str)>,
    head: OnceLock<Vec<[usize; 3]>>,
    steps: OnceLock<Vec<[usize; 3]>>,
}

impl Schedule {
    pub(super) fn new(
        order: &[&'static Idea],
        key: u64,
        len: usize,
        pair: Option<[usize; 2]>,
    ) -> Self {
        Self {
            key,
            concepts: &CONCEPTS[..len],
            pair,
            order: order
                .iter()
                .map(|i| (i.id.as_str(), i.tone.as_str()))
                .collect(),
            head: OnceLock::new(),
            steps: OnceLock::new(),
        }
    }

    /// Always take what has gone longest without being used, among the things that fit.
    /// Planning fewer cards gives the start of the same plan.
    fn plan(&self, hands: usize) -> Vec<[usize; 3]> {
        let list = self.concepts;
        let homes = &*HOMES;
        let far = &*FAR;
        let mut rng = Rng(self.key ^ 0x7365_6564_3333);
        let mut last = vec![0_usize; list.len()];
        let mut visited = vec![0; list.len()];
        let mut met = BTreeSet::new();
        // Edition 5 can rotate through entire worlds in lockstep. Among
        // comparably old ingredients, prefer a less familiar pair of worlds.
        // Keep the exact ranking for saved editions and never penalize a
        // concept that has not appeared yet relative to a used one.
        let spread = list.len() > FOURTH_LEN;
        let mut meetings = vec![Vec::<usize>::new(); list.len()];
        let mut ties = Vec::new();
        (1..=hands * self.order.len())
            .map(|now| {
                // Grounded pairs are both ordinary, wild ones are both odd.
                let mut odd = match self.order[(now - 1) % self.order.len()].1 {
                    "grounded" => [false, false],
                    "wild" => [true, true],
                    _ => [false, true],
                };
                if rng.pick(2) == 0 {
                    odd.swap(0, 1);
                }
                let mut step = [0; 3];
                for n in 0..3 {
                    let mut best = (true, usize::MAX, usize::MAX, usize::MAX, usize::MAX);
                    ties.clear();
                    for c in 0..list.len() {
                        if (n < 2 && list[c].odd != odd[n]) || !step[..n].iter().all(|&t| far[t][c])
                        {
                            continue;
                        }
                        let (low, high) = (step[0].min(c), step[0].max(c));
                        let again = n == 1 && met.contains(&(low, high));
                        let (age, frequency) = if spread && n == 1 {
                            let frequency = meetings[homes[step[0]]]
                                .get(homes[c])
                                .copied()
                                .unwrap_or_default();
                            (last[c].div_ceil(32), frequency)
                        } else {
                            (last[c], 0)
                        };
                        let rank = (again, age, frequency, last[c], visited[homes[c]]);
                        if rank < best || ties.is_empty() {
                            best = rank;
                            ties.clear();
                        }
                        if rank == best {
                            ties.push(c);
                        }
                    }
                    let pick = ties[rng.pick(ties.len())];
                    step[n] = pick;
                    // The third one is often not shown, so it does not count as used.
                    if n < 2 {
                        last[pick] = now;
                        visited[homes[pick]] = now;
                    }
                }
                if spread {
                    let [a, b] = [homes[step[0]], homes[step[1]]];
                    for (from, to) in [(a, b), (b, a)] {
                        if meetings[from].is_empty() {
                            meetings[from].resize(list.len(), 0);
                        }
                        meetings[from][to] += 1;
                    }
                }
                met.insert((step[0].min(step[1]), step[0].max(step[1])));
                step
            })
            .collect()
    }

    pub(super) fn compose(&self, card: &mut Card, filter: &Filter, visit: u64, extra: bool) {
        let (step, extra) = if let Some([a, b]) = self.pair {
            ([a, b, a], false)
        } else {
            let hands = HORIZON.div_ceil(self.order.len());
            let near = HEAD.div_ceil(self.order.len());
            let place = self
                .order
                .iter()
                .position(|(id, _)| *id == card.idea)
                .expect("dealt place");
            let hand = (visit % hands as u64) as usize;
            // Most decks are only asked for their first cards.
            let steps = if hand < near {
                self.head.get_or_init(|| self.plan(near))
            } else {
                self.steps.get_or_init(|| self.plan(hands))
            };
            (steps[hand * self.order.len() + place], extra)
        };
        let [a, b, c] = step.map(|n| &CONCEPTS[n]);
        let mut first = a.name.to_owned();
        first[..1].make_ascii_uppercase();
        card.title = format!("{first} × {}", b.name);
        card.idea = format!("{}+{}", a.id, b.id);
        let what = label(card);
        let topics: Vec<_> = filter.topic.split(',').filter(|t| !t.is_empty()).collect();
        let what = match what.strip_suffix("game") {
            _ if topics.is_empty() => what.to_owned(),
            Some(sort) => format!("{sort}{} game", topics.join(" or ")),
            None => {
                let named: Vec<_> = topics.iter().map(|t| purpose(t)).collect();
                format!("{what} for {}", named.join(" or "))
            }
        };
        let article = if what.starts_with(['a', 'e', 'i', 'o']) {
            "An"
        } else {
            "A"
        };
        card.premise = format!(
            "{article} {what} that starts from {} and {}.",
            a.name, b.name
        );
        if extra {
            card.title = format!("{} × {}", card.title, c.name);
            card.idea = format!("{}+{}", card.idea, c.id);
            card.variation = c.id.clone();
            card.premise = format!("{} Also on the table: {}.", card.premise, c.name);
        }
        card.slice = "The smallest thing that shows why these belong together.".into();
        card.test = "Tell somebody the idea in one sentence. They ask when they can try it.".into();
        if card.start.starts_with("Started with name") {
            card.start = format!("Started with concept · {}", a.name);
        } else if card.start.starts_with("Started with constraint") {
            card.start = format!(
                "Started with concept · {}",
                if extra { c.name } else { b.name }
            );
        }
    }
}

/// The ingredients of a card, in order. Empty if one is unknown.
pub(super) fn concepts(card: &Card) -> Vec<&'static Concept> {
    card.idea
        .split('+')
        .map(|id| CONCEPTS.iter().find(|c| c.id == id))
        .collect::<Option<_>>()
        .unwrap_or_default()
}

pub(super) fn split(card: &Card) -> Option<(&str, Option<&str>)> {
    let delimiter = if card.engine == super::DICE_ENGINE_VERSION {
        " Modifier: "
    } else {
        " Also on the table: "
    };
    let at = card.premise.find(delimiter)?;
    Some((&card.premise[..at], Some(&card.premise[at + 1..])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concepts_are_short_and_never_clash() {
        let mut ids = BTreeSet::new();
        for c in &*CONCEPTS {
            assert!(ids.insert(&c.id), "{}", c.name);
            assert!(c.name.split_whitespace().count() <= 6, "{}", c.name);
            assert!(!c.name.contains(['.', ',', '+']) && !c.article.is_empty());
        }
        let prompts: BTreeSet<_> = CONCEPTS.iter().map(|c| c.angle).collect();
        assert_eq!(prompts.len(), CONCEPTS.len());
        assert!(prompts.iter().all(|s| !s.is_empty() && s.len() <= 80));
        assert_eq!(
            prompts.len(),
            ANGLES.into_iter().flat_map(str::lines).count()
        );
        assert_eq!(ANGLES[0].lines().count(), THIRD_LEN);
        assert_eq!(
            ANGLES[0..2].iter().flat_map(|a| a.lines()).count(),
            FOURTH_LEN
        );
        assert_eq!(
            FAR.iter().flatten().filter(|&&valid| valid).count() / 2,
            377_096
        );
        let worlds: BTreeSet<_> = CONCEPTS.iter().map(|c| c.world).collect();
        assert!(
            NEAR.iter()
                .all(|(a, b)| worlds.contains(a) && worlds.contains(b))
        );
    }

    #[test]
    fn both_decks_replay_every_route_pack() {
        use super::super::Deck;
        for platform in ["", "switch", "windows"] {
            let mut filter = Filter {
                platform: platform.into(),
                ..Default::default()
            };
            if platform == "windows" {
                filter.stack = "go-fyne".into();
            }
            let old = Deck::edition_three(filter.clone(), 9103).unwrap();
            let new = Deck::new(filter, 9103).unwrap();
            let old_card = old.at(92);
            let new_card = new.at(92);
            assert_ne!(old_card.catalog, new_card.catalog);
            old_card.validate().unwrap();
            new_card.validate().unwrap();
            assert!((0..150).all(|n| {
                old.at(n)
                    .concepts()
                    .iter()
                    .all(|c| CONCEPTS[..THIRD_LEN].contains(c))
            }));
            assert!((0..30).any(|n| {
                new.at(n)
                    .concepts()
                    .iter()
                    .any(|c| CONCEPTS[THIRD_LEN..].contains(c))
            }));
        }
    }

    #[test]
    fn pairs_come_from_different_worlds_and_match_their_tone() {
        let deck = super::super::Deck::new(Filter::default(), 3).unwrap();
        for card in (0..300).map(|n| deck.at(n)) {
            let parts = card.concepts();
            assert_eq!(parts.len(), if card.variation.is_empty() { 2 } else { 3 });
            for (n, a) in parts.iter().enumerate() {
                assert!(parts[..n].iter().all(|b| apart(a, b)), "{}", card.title);
            }
            let questions: BTreeSet<_> = (0..20).map(|i| card.angle(i)).collect();
            assert_eq!(questions.len(), 20);
            assert_eq!(card.angle(20), card.spark());
            assert!((0..5).all(|i| parts.iter().all(|c| card.angle(i).contains(c.angle))));
            assert!(questions.iter().all(|q| {
                parts
                    .iter()
                    .all(|c| q.contains(c.angle) || q.contains(c.name))
            }));
            let odd = parts[..2].iter().filter(|c| c.odd).count();
            let tone = ["grounded", "twisted", "wild"][odd];
            assert_eq!(card.tone, tone, "{}", card.title);
        }
    }

    #[test]
    fn a_card_says_what_kind_of_thing_it_is() {
        let first = |platform: &str, topic: &str| {
            let filter = Filter {
                platform: platform.into(),
                topic: topic.into(),
                ..Default::default()
            };
            super::super::Deck::new(filter, 5).unwrap().at(0).premise
        };
        assert!(first("nes", "").starts_with("A retro game that starts from "));
        assert!(first("android", "puzzle").starts_with("A mobile puzzle game that "));
        assert!(first("windows", "productivity").contains("app for productivity that "));
    }
}
