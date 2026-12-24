//! Match settings with activities that actually suit them.
//!
//! A setting names its parts, such as a `watcher` or a `load`, and the kinds of
//! trouble it `suits`. An activity is written around those parts and only fits a
//! setting that supplies all of them and has a problem it can help with.
//! A schedule then spends every fitting activity before any comes back.
use super::{Card, Idea, Rng};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{LazyLock, OnceLock},
};

pub(super) const SOURCES: &[(&str, &str)] = &[
    ("arcade", include_str!("../../catalog/decks/1/arcade.deck")),
    ("audio", include_str!("../../catalog/decks/1/audio.deck")),
    ("data", include_str!("../../catalog/decks/1/data.deck")),
    ("device", include_str!("../../catalog/decks/1/device.deck")),
    ("grid", include_str!("../../catalog/decks/1/grid.deck")),
    (
        "narrative",
        include_str!("../../catalog/decks/1/narrative.deck"),
    ),
    (
        "service",
        include_str!("../../catalog/decks/1/service.deck"),
    ),
    ("sketch", include_str!("../../catalog/decks/1/sketch.deck")),
    (
        "spatial",
        include_str!("../../catalog/decks/1/spatial.deck"),
    ),
    (
        "utility",
        include_str!("../../catalog/decks/1/utility.deck"),
    ),
];

/// Visits to one setting before its schedule starts over.
const PERIOD: usize = 32;

#[derive(Default)]
struct Pack {
    seats: Vec<Seat>,
    plays: Vec<Play>,
    twists: Vec<Twist>,
}
struct Seat {
    id: String,
    name: String,
    user: String,
    setup: String,
    tone: Option<String>,
    retro: bool,
    /// The kinds of trouble this setting has.
    suits: BTreeSet<String>,
    words: BTreeMap<String, String>,
}
struct Play {
    id: String,
    name: String,
    action: String,
    why: String,
    build: String,
    test: String,
    session: String,
    needs: BTreeSet<String>,
    touch: BTreeSet<String>,
    /// The kinds of trouble this activity helps with. Empty suits anyone.
    suits: BTreeSet<String>,
}
struct Twist {
    id: String,
    rule: String,
    test: String,
    needs: BTreeSet<String>,
    touch: BTreeSet<String>,
}

fn list(value: Option<String>) -> BTreeSet<String> {
    value
        .iter()
        .flat_map(|s| s.split(','))
        .map(|s| s.trim().to_owned())
        .collect()
}

/// Every `{part}` mentioned in a template. `{Part}` starts a sentence.
fn slots(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split('{')
        .skip(1)
        .filter_map(|s| Some(s.split_once('}')?.0.to_ascii_lowercase()))
}

fn fill(text: &str, words: &BTreeMap<String, String>) -> String {
    let mut out = String::with_capacity(text.len() + 32);
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        let (key, tail) = after.split_once('}').expect("closed part");
        let word = &words[&key.to_ascii_lowercase()];
        out.push_str(before);
        // Templates always write `a {part}`. Let the word decide.
        let article = before.ends_with(" a ") || before.ends_with(" A ") || out == "A ";
        if article && word.starts_with(['a', 'e', 'i', 'o', 'u']) {
            out.insert(out.len() - 1, 'n');
        }
        let mut letters = word.chars();
        match letters.next() {
            Some(first) if key.starts_with(|c: char| c.is_ascii_uppercase()) => {
                out.extend(first.to_uppercase());
                out.push_str(letters.as_str());
            }
            _ => out.push_str(word),
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}

fn parse(text: &str) -> Result<Pack, String> {
    let mut pack = Pack::default();
    for block in text.replace("\r\n", "\n").split("\n\n") {
        let mut lines = block.trim().lines();
        let Some(head) = lines.next() else { continue };
        let (kind, id) = head
            .split_once(' ')
            .ok_or_else(|| format!("Expected a kind and an id, found {head}"))?;
        let mut fields = BTreeMap::new();
        for line in lines {
            let (key, value) = line
                .split_once(": ")
                .ok_or_else(|| format!("{id}: expected `name: text`, found {line}"))?;
            if fields
                .insert(key.to_owned(), value.trim().to_owned())
                .is_some()
            {
                return Err(format!("{id}: {key} appears twice"));
            }
        }
        let mut take = |key: &str| {
            fields
                .remove(key)
                .filter(|v| !v.is_empty())
                .ok_or_else(|| format!("{id}: missing {key}"))
        };
        match kind {
            "seat" => {
                let mut words = BTreeMap::new();
                for part in take("words")?.split(';') {
                    let (key, value) = part
                        .trim()
                        .split_once('=')
                        .ok_or_else(|| format!("{id}: expected part=word, found {part}"))?;
                    words.insert(key.to_owned(), value.to_owned());
                }
                pack.seats.push(Seat {
                    id: id.into(),
                    name: take("name")?,
                    user: take("user")?,
                    setup: take("setup")?,
                    tone: take("tone").ok(),
                    suits: list(take("suits").ok()),
                    retro: take("retro").is_ok_and(|v| v == "yes"),
                    words,
                });
            }
            "play" => {
                let (action, why) = (take("do")?, take("why")?);
                let (build, test) = (take("build")?, take("test")?);
                let session = take("session")?;
                let mut needs = list(take("needs").ok());
                for text in [&action, &why, &build, &test, &session] {
                    needs.extend(slots(text));
                }
                pack.plays.push(Play {
                    id: id.into(),
                    name: take("name")?,
                    touch: list(take("touch").ok()),
                    suits: list(take("suits").ok()),
                    action,
                    why,
                    build,
                    test,
                    session,
                    needs,
                });
            }
            "twist" => {
                let (rule, test) = (take("rule")?, take("test")?);
                let mut needs = list(take("needs").ok());
                needs.extend(slots(&rule).chain(slots(&test)));
                pack.twists.push(Twist {
                    id: id.into(),
                    touch: list(take("touch").ok()),
                    rule,
                    test,
                    needs,
                });
            }
            _ => return Err(format!("Unknown record {head}")),
        }
        if let Some(extra) = fields.keys().next() {
            return Err(format!("{id}: unknown field {extra}"));
        }
    }
    Ok(pack)
}

static PACKS: LazyLock<BTreeMap<&str, Pack>> = LazyLock::new(|| {
    SOURCES
        .iter()
        .map(|&(family, text)| {
            let pack = parse(text).unwrap_or_else(|e| panic!("{family} deck. {e}"));
            (family, pack)
        })
        .collect()
});

impl Seat {
    fn supplies(&self, needs: &BTreeSet<String>) -> bool {
        needs.iter().all(|n| self.words.contains_key(n))
    }
    /// Shared nouns make a sentence. A shared problem makes an idea.
    fn hosts(&self, play: &Play) -> bool {
        self.supplies(&play.needs)
            && (play.suits.is_empty() || !play.suits.is_disjoint(&self.suits))
    }
}

/// Settings with no authored pitch of their own still take a place in the deck.
pub(super) fn settings() -> impl Iterator<Item = Idea> {
    PACKS.iter().flat_map(|(family, pack)| {
        pack.seats.iter().filter_map(|seat| {
            Some(Idea {
                tone: seat.tone.clone()?,
                family: (*family).into(),
                id: seat.id.clone(),
                retro: seat.retro,
                ..Default::default()
            })
        })
    })
}

#[derive(Clone, Copy)]
struct Step {
    /// None keeps the authored pitch.
    play: Option<usize>,
    twist: usize,
    /// A setting met this activity before, so the twist has to differ.
    again: bool,
}

pub(super) struct Schedule {
    key: u64,
    families: BTreeMap<&'static str, Family>,
}
struct Family {
    seats: Vec<&'static Seat>,
    steps: OnceLock<Vec<Step>>,
}

impl Schedule {
    pub(super) fn new(order: &[&Idea], key: u64) -> Self {
        let mut families = BTreeMap::new();
        for idea in order {
            let (&family, pack) = PACKS
                .get_key_value(idea.family.as_str())
                .expect("known family");
            let seat = pack.seats.iter().find(|s| s.id == idea.id);
            families
                .entry(family)
                .or_insert_with(|| Family {
                    seats: vec![],
                    steps: OnceLock::new(),
                })
                .seats
                .push(seat.expect("every idea has a setting"));
        }
        Self { key, families }
    }

    /// Replace a dealt card with the activity scheduled for this visit.
    pub(super) fn compose(&self, card: &mut Card, visit: u64, start: &str, extra: bool) {
        let family = &self.families[card.family.as_str()];
        let pack = &PACKS[card.family.as_str()];
        let steps = family
            .steps
            .get_or_init(|| plan(&family.seats, pack, self.key));
        let place = family
            .seats
            .iter()
            .position(|s| s.id == card.idea)
            .expect("dealt setting");
        let visit = (visit % PERIOD as u64) as usize;
        let step = steps[visit * family.seats.len() + place];
        let Some(play) = step.play else { return };
        let (seat, play) = (family.seats[place], &pack.plays[play]);
        let text = |s: &str| fill(s, &seat.words);
        card.idea = format!("{}+{}", seat.id, play.id);
        card.lens.clear();
        card.title = format!("{} · {}", seat.name, play.name);
        card.user = seat.user.clone();
        card.premise = format!("{} {}", seat.setup, text(&play.action));
        card.why = text(&play.why);
        card.slice = text(&play.build);
        card.test = text(&play.test);
        card.product = text(&play.session);
        card.variation.clear();
        let twist = &pack.twists[step.twist];
        if extra || step.again {
            card.variation = twist.id.clone();
            card.idea = format!("{}+{}", card.idea, twist.id);
            card.premise = format!("{} {}", card.premise, text(&twist.rule));
            card.test = format!("{} Then the twist. {}", card.test, text(&twist.test));
        }
        match start {
            "name" => card.start = format!("Started with name · {}", seat.name),
            "constraint" => {
                card.start = format!("Started with constraint · {}", text(&twist.rule));
            }
            _ => {}
        }
    }
}

/// Find an unused activity for this step, moving earlier steps if that frees one.
/// Matching this way puts off the first repeat for as long as the deck allows.
fn seat_fresh(
    step: usize,
    options: &[Vec<usize>],
    holder: &mut [Option<usize>],
    tried: &mut [bool],
) -> bool {
    for &play in &options[step % options.len()] {
        if std::mem::replace(&mut tried[play], true) {
            continue;
        }
        if holder[play].is_none_or(|other| seat_fresh(other, options, holder, tried)) {
            holder[play] = Some(step);
            return true;
        }
    }
    false
}

fn plan(seats: &[&Seat], pack: &Pack, key: u64) -> Vec<Step> {
    let salt = seats
        .iter()
        .flat_map(|s| s.id.bytes())
        .fold(key ^ 0x0077_6561_7665, |n, b| {
            n.wrapping_mul(31).wrapping_add(u64::from(b))
        });
    let mut rng = Rng(salt);
    let mut shuffled: Vec<_> = (0..pack.plays.len()).collect();
    rng.shuffle(&mut shuffled);
    let fits: Vec<Vec<usize>> = seats
        .iter()
        .map(|s| {
            shuffled
                .iter()
                .copied()
                .filter(|&p| s.hosts(&pack.plays[p]))
                .collect()
        })
        .collect();
    let total = PERIOD * seats.len();

    // First give each step something new, an authored pitch or an unused activity.
    let mut holder = vec![None; pack.plays.len()];
    let mut authored = vec![false; total];
    let mut told = vec![false; seats.len()];
    for (now, authored) in authored.iter_mut().enumerate() {
        let s = now % seats.len();
        let open = seats[s].tone.is_none() && !told[s];
        let keep = open && rng.pick(2) == 0;
        // Stop searching once every activity has a place.
        let mut fresh = || {
            holder.iter().any(Option::is_none)
                && seat_fresh(now, &fits, &mut holder, &mut vec![false; pack.plays.len()])
        };
        if keep || (!fresh() && open) {
            told[s] = true;
            *authored = true;
        }
    }
    let mut first = vec![None; total];
    for (play, step) in holder.iter().enumerate() {
        if let Some(step) = step {
            first[*step] = Some(play);
        }
    }

    // Then fill the rest with whatever this setting has gone longest without.
    let mut last = vec![0; pack.plays.len()];
    let mut met = BTreeMap::<(usize, usize), usize>::new();
    let mut twist_last = vec![0; pack.twists.len()];
    let mut twists_met = BTreeSet::new();
    let mut steps = Vec::with_capacity(total);
    for now in 0..total {
        let s = now % seats.len();
        if authored[now] {
            steps.push(Step {
                play: None,
                twist: 0,
                again: false,
            });
            continue;
        }
        let play = first[now].unwrap_or_else(|| {
            *fits[s]
                .iter()
                .min_by_key(|&&p| {
                    // Meeting the same pair again counts as much more recent.
                    let pairs = met.get(&(s, p)).unwrap_or(&0);
                    let soon = holder[p].is_some_and(|h| h > now);
                    (soon, last[p] + pairs * 2 * pack.plays.len())
                })
                .expect("a setting hosts at least one activity")
        });
        let again = met.contains_key(&(s, play));
        let twist = (0..pack.twists.len())
            .filter(|&t| {
                let twist = &pack.twists[t];
                seats[s].supplies(&twist.needs) && twist.touch.is_disjoint(&pack.plays[play].touch)
            })
            .min_by_key(|&t| {
                (
                    twists_met.contains(&(s, play, t)),
                    twist_last[t],
                    rng.pick(1 << 16),
                )
            })
            .expect("an activity accepts at least one twist");
        last[play] = now + 1;
        twist_last[twist] = now + 1;
        *met.entry((s, play)).or_default() += 1;
        twists_met.insert((s, play, twist));
        steps.push(Step {
            play: Some(play),
            twist,
            again,
        });
    }
    steps
}

/// The concept and its optional rule, for a card this module composed.
pub(super) fn split(card: &Card) -> Option<(&str, Option<&str>)> {
    let seat = card.idea.split_once('+')?.0;
    let pack = PACKS.get(card.family.as_str())?;
    let seat = pack.seats.iter().find(|s| s.id == seat)?;
    let twist = pack.twists.iter().find(|t| t.id == card.variation)?;
    let rule = fill(&twist.rule, &seat.words);
    let concept = card.premise.strip_suffix(&rule)?.strip_suffix(' ')?;
    Some((concept, Some(&card.premise[concept.len() + 1..])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decks_are_complete_and_every_activity_has_a_home() {
        for (family, pack) in PACKS.iter() {
            let unique = |ids: Vec<&String>| {
                assert_eq!(
                    ids.len(),
                    ids.iter().collect::<BTreeSet<_>>().len(),
                    "{family}"
                );
            };
            unique(pack.seats.iter().map(|s| &s.id).collect());
            unique(pack.seats.iter().map(|s| &s.name).collect());
            unique(pack.plays.iter().map(|p| &p.id).collect());
            unique(pack.plays.iter().map(|p| &p.name).collect());
            unique(pack.twists.iter().map(|t| &t.id).collect());
            for play in &pack.plays {
                let homes = pack.seats.iter().filter(|s| s.hosts(play));
                assert!(homes.count() >= 2, "{family} {} needs more homes", play.id);
                assert!(
                    pack.twists
                        .iter()
                        .filter(|t| t.touch.is_disjoint(&play.touch))
                        .count()
                        >= 3,
                    "{family} {} needs more twists",
                    play.id
                );
            }
            for seat in &pack.seats {
                let known: BTreeSet<_> = pack
                    .plays
                    .iter()
                    .flat_map(|p| &p.needs)
                    .chain(pack.twists.iter().flat_map(|t| &t.needs))
                    .collect();
                for part in seat.words.keys() {
                    assert!(known.contains(part), "{family} {} unused {part}", seat.id);
                }
                let fits = pack.plays.iter().filter(|p| seat.hosts(p));
                assert!(fits.count() >= 5, "{family} {} fits too little", seat.id);
            }
        }
    }

    #[test]
    fn mistakes_in_a_deck_name_the_record() {
        for (text, clue) in [
            ("seat", "kind"),
            ("seat a\nname: A", "missing words"),
            ("twist t\nrule: x\nrule: y", "twice"),
            ("twist t\nrule: x\ntest: y\nfoo: z", "unknown field foo"),
            ("poem p\nrule: x", "Unknown record"),
            ("twist t\nrule", "expected `name: text`"),
        ] {
            let error = parse(text).err().unwrap();
            assert!(error.contains(clue), "{error}");
        }
        let words = BTreeMap::from([("cat".to_owned(), "tabby".to_owned())]);
        assert_eq!(fill("{Cat} and the {cat}.", &words), "Tabby and the tabby.");
        let words = BTreeMap::from([("bird".to_owned(), "owl".to_owned())]);
        assert_eq!(fill("A {bird} saw a {bird}.", &words), "An owl saw an owl.");
    }
}
