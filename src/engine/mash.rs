//! Collide ideas that do not normally meet, but only when they share a core.
//!
//! A card is a form (what gets built), a theme (where it happens or what it borrows
//! from), a rule (what makes it worth building) and sometimes a limit. The form and the
//! rule stay close to what a filter asked for. The theme is the part nobody expects, and
//! it may only join a rule that is about the same thing underneath, such as trust or time.
//! Everything longer than that is left for a person or a model to work out.
use super::{Card, Filter, Idea, Pair, Rng, allows, values};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{LazyLock, OnceLock},
};

pub(super) const SOURCES: &[(&str, &str)] = &[
    ("cores", include_str!("../../catalog/decks/2/cores.deck")),
    ("forms", include_str!("../../catalog/decks/2/forms.deck")),
    ("limits", include_str!("../../catalog/decks/2/limits.deck")),
    ("rules", include_str!("../../catalog/decks/2/rules.deck")),
    ("themes", include_str!("../../catalog/decks/2/themes.deck")),
];
pub(super) const FAMILIES: [&str; 10] = [
    "arcade",
    "audio",
    "data",
    "device",
    "grid",
    "narrative",
    "service",
    "sketch",
    "spatial",
    "utility",
];
/// Places in the deck for each family, matching the mix of tones in a hand of ten.
const TONES: [(&str, usize); 3] = [("grounded", 3), ("twisted", 5), ("wild", 2)];
/// Which places a family gives up last when only a few of its forms fit.
const ORDER: [&str; 10] = [
    "twisted-0",
    "grounded-0",
    "twisted-1",
    "wild-0",
    "twisted-2",
    "grounded-1",
    "twisted-3",
    "grounded-2",
    "wild-1",
    "twisted-4",
];
/// Cards to plan before the schedule starts over.
const HORIZON: usize = 1000;

type Tags = BTreeSet<&'static str>;

struct Form {
    family: &'static str,
    id: String,
    name: &'static str,
    topics: Tags,
    traits: Tags,
    on: Tags,
    big: bool,
    build: &'static str,
}
struct Theme {
    play: bool,
    tone: &'static str,
    id: String,
    name: &'static str,
    phrase: &'static str,
    cores: Tags,
}
struct Rule {
    family: &'static str,
    id: String,
    name: &'static str,
    text: &'static str,
    cores: Tags,
    traits: Tags,
}
struct Limit {
    id: String,
    families: Tags,
    text: &'static str,
}
struct Lists {
    forms: Vec<Form>,
    themes: Vec<Theme>,
    rules: Vec<Rule>,
    limits: Vec<Limit>,
    cores: BTreeMap<&'static str, Vec<&'static str>>,
}

pub(super) fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().filter(|c| *c != '\'') {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_owned()
}

fn rows(text: &'static str, columns: usize) -> impl Iterator<Item = Vec<&'static str>> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(move |line| {
            let row: Vec<_> = line.split('|').map(str::trim).collect();
            assert!(
                row.len() == columns && row.iter().all(|cell| !cell.is_empty()),
                "Expected {columns} filled columns, found {line}"
            );
            row
        })
}

/// Plain words are tags. `+word` is something the form has or the rule needs.
fn tags(cell: &'static str) -> (Tags, Tags) {
    let (mut plain, mut traits) = (Tags::new(), Tags::new());
    for word in cell.split([' ', ',']).filter(|w| !w.is_empty()) {
        match word.strip_prefix('+') {
            Some(name) => traits.insert(name),
            None => plain.insert(word),
        };
    }
    (plain, traits)
}

static LISTS: LazyLock<Lists> = LazyLock::new(|| {
    let source = |name| SOURCES.iter().find(|s| s.0 == name).expect("deck").1;
    let mut cores = BTreeMap::<_, Vec<_>>::new();
    for row in rows(source("cores"), 2) {
        cores.entry(row[0]).or_default().push(row[1]);
    }
    Lists {
        cores,
        forms: rows(source("forms"), 6)
            .map(|r| {
                let (topics, traits) = tags(r[2]);
                Form {
                    family: r[0],
                    id: slug(r[1]),
                    name: r[1],
                    topics,
                    traits,
                    on: tags(r[3]).0,
                    big: r[4] == "big",
                    build: r[5],
                }
            })
            .collect(),
        themes: rows(source("themes"), 5)
            .map(|r| Theme {
                play: r[0] == "play",
                tone: r[1],
                id: slug(r[2]),
                name: r[2],
                phrase: r[3],
                cores: tags(r[4]).0,
            })
            .collect(),
        rules: rows(source("rules"), 4)
            .map(|r| {
                let (cores, traits) = tags(r[3]);
                Rule {
                    family: r[0],
                    id: slug(r[1]),
                    name: r[1],
                    text: r[2],
                    cores,
                    traits,
                }
            })
            .collect(),
        limits: rows(source("limits"), 2)
            .map(|r| Limit {
                id: slug(r[1]),
                families: tags(r[0]).0,
                text: r[1],
            })
            .collect(),
    }
});

/// Every purpose a filter can ask for.
pub fn topics() -> BTreeSet<&'static str> {
    LISTS
        .forms
        .iter()
        .flat_map(|f| f.topics.iter().copied())
        .collect()
}
/// Purposes that make sense for one kind of project.
pub fn topics_for(kind: &str) -> BTreeSet<&'static str> {
    let of = |family: &str| match family {
        "arcade" | "grid" | "spatial" | "narrative" => &["game"][..],
        "utility" | "sketch" | "audio" => &["app", "tool"],
        "data" => &["tool"],
        "service" => &["service"],
        _ => &["firmware"],
    };
    LISTS
        .forms
        .iter()
        .filter(|f| kind.is_empty() || of(f.family).iter().any(|k| allows(kind, k)))
        .flat_map(|f| f.topics.iter().copied())
        .collect()
}

/// The deck deals places. What fills each one is decided by the schedule.
pub(super) fn places() -> Vec<Idea> {
    FAMILIES
        .iter()
        .flat_map(|family| {
            TONES.iter().flat_map(move |(tone, count)| {
                (0..*count).map(move |n| Idea {
                    id: format!("{family}-{tone}-{n}"),
                    family: (*family).into(),
                    tone: (*tone).into(),
                    retro: *family == "grid",
                    ..Default::default()
                })
            })
        })
        .collect()
}

fn device(target: &str) -> &'static str {
    match target {
        "ios" | "android" | "ipados" => "phone",
        "macos" | "windows" | "linux" => "desktop",
        "web" => "web",
        "switch" | "playstation" | "xbox" => "console",
        "tvos" => "tv",
        "watchos" | "wearos" => "watch",
        "visionos" => "headset",
        "rp2040" | "esp32-c3" => "board",
        "aws" | "azure" | "gcp" | "cloudflare" => "cloud",
        _ => "retro",
    }
}

impl Form {
    fn suits(&self, platform: &str, filter: &Filter) -> bool {
        (filter.topic.is_empty() || self.topics.iter().any(|t| allows(&filter.topic, t)))
            && (filter.scope.is_empty() || (filter.scope == "complex") == self.big)
            && values(platform).map(device).all(|d| {
                self.on.contains("any")
                    || self.on.contains(d)
                    || self
                        .on
                        .iter()
                        .any(|o| o.strip_prefix('!').is_some_and(|not| not != d))
            })
    }
    fn article(&self) -> &'static str {
        let vowel = self.name.starts_with(['a', 'e', 'i', 'o', 'u']);
        if vowel && !self.name.starts_with("one") {
            "An"
        } else {
            "A"
        }
    }
}

/// Every platform a card for this route could end up naming.
fn platforms<'a>(targets: &'a [String], filter: &'a Filter) -> Vec<&'a str> {
    if filter.platform.is_empty() {
        targets.iter().map(String::as_str).collect()
    } else {
        vec![&filter.platform]
    }
}

/// Whether this place has something sensible to build for this route and these filters.
/// A family with one suitable form gets one place, so it cannot crowd out the rest.
pub(super) fn serves(place: &Idea, targets: &[String], filter: &Filter) -> bool {
    let forms = platforms(targets, filter)
        .iter()
        .map(|p| {
            let forms = LISTS.forms.iter();
            forms
                .filter(|f| f.family == place.family && f.suits(p, filter))
                .count()
        })
        .min()
        .unwrap_or(0);
    let rank = ORDER.iter().position(|n| place.id.ends_with(n));
    forms > 0 && (!filter.tone.is_empty() || rank.is_some_and(|rank| rank < forms))
}

fn playful(family: &str) -> bool {
    matches!(family, "arcade" | "grid" | "spatial" | "narrative")
}

/// Go through a whole list before anything returns, in a slightly different order each time.
fn turn(len: usize, key: u64, count: usize) -> usize {
    let mut order: Vec<_> = (0..len).collect();
    Rng(key).shuffle(&mut order);
    let mut rng = Rng(key ^ (count / len) as u64);
    for block in order.chunks_mut((len / 4).max(1)) {
        rng.shuffle(block);
    }
    order[count % len]
}

#[derive(Clone, Copy)]
struct Step {
    rule: usize,
    theme: usize,
    limit: usize,
    core: &'static str,
    question: usize,
    /// How many cards of this family came before.
    count: usize,
}

pub(super) struct Schedule {
    key: u64,
    /// The places in dealt order, as a family and a tone.
    order: Vec<(&'static str, &'static str)>,
    ids: Vec<&'static str>,
    /// Rules that at least one form can carry on every platform in play.
    rules: BTreeMap<&'static str, Vec<usize>>,
    steps: OnceLock<Vec<Step>>,
}

impl Schedule {
    pub(super) fn new(order: &[&'static Idea], pool: &[Pair], filter: &Filter, key: u64) -> Self {
        let lists = &*LISTS;
        let mut rules = BTreeMap::new();
        for family in order.iter().map(|i| i.family.as_str()) {
            rules.entry(family).or_insert_with(|| {
                let targets: BTreeSet<_> = pool
                    .iter()
                    .filter(|(i, _)| i.family == family)
                    .flat_map(|(_, r)| platforms(&r.targets, filter))
                    .collect();
                (0..lists.rules.len())
                    .filter(|&n| {
                        let rule = &lists.rules[n];
                        rule.family == family
                            && targets.iter().all(|p| {
                                lists.forms.iter().any(|f| {
                                    f.family == family
                                        && f.suits(p, filter)
                                        && rule.traits.is_subset(&f.traits)
                                })
                            })
                    })
                    .collect()
            });
        }
        Self {
            key,
            order: order
                .iter()
                .map(|i| (i.family.as_str(), i.tone.as_str()))
                .collect(),
            ids: order.iter().map(|i| i.id.as_str()).collect(),
            rules,
            steps: OnceLock::new(),
        }
    }

    /// Always take what has gone longest without being used, among the things that fit.
    fn plan(&self) -> Vec<Step> {
        let lists = &*LISTS;
        let mut rng = Rng(self.key ^ 0x006d_6173_6832);
        let mut rule_last = vec![0; lists.rules.len()];
        let mut theme_last = vec![0; lists.themes.len()];
        let mut limit_last = vec![0; lists.limits.len()];
        let mut core_last = BTreeMap::new();
        let mut asked = BTreeMap::<&str, usize>::new();
        let mut counts = BTreeMap::<&str, usize>::new();
        let mut met = BTreeSet::new();
        let total = HORIZON.div_ceil(self.order.len()) * self.order.len();
        (1..=total)
            .map(|now| {
                let (family, tone) = self.order[(now - 1) % self.order.len()];
                let rule = *self.rules[family]
                    .iter()
                    .min_by_key(|&&r| (rule_last[r], rng.pick(1 << 16)))
                    .expect("every family keeps a rule");
                let cores = &lists.rules[rule].cores;
                let theme = (0..lists.themes.len())
                    .filter(|&t| {
                        let theme = &lists.themes[t];
                        theme.play == playful(family)
                            && theme.tone == tone
                            && !theme.cores.is_disjoint(cores)
                    })
                    .min_by_key(|&t| (met.contains(&(rule, t)), theme_last[t], rng.pick(1 << 16)))
                    .expect("every rule has themes in every tone");
                let core = *lists.themes[theme]
                    .cores
                    .intersection(cores)
                    .min_by_key(|c| core_last.get(*c).copied().unwrap_or(0))
                    .expect("a shared core");
                let limit = (0..lists.limits.len())
                    .filter(|&l| lists.limits[l].families.contains(family))
                    .min_by_key(|&l| (limit_last[l], rng.pick(1 << 16)))
                    .expect("every family has limits");
                rule_last[rule] = now;
                theme_last[theme] = now;
                limit_last[limit] = now;
                core_last.insert(core, now);
                met.insert((rule, theme));
                let question = asked.entry(core).or_insert_with(|| rng.pick(8));
                *question += 1;
                let count = counts.entry(family).or_default();
                *count += 1;
                Step {
                    rule,
                    theme,
                    limit,
                    core,
                    question: *question,
                    count: *count - 1,
                }
            })
            .collect()
    }

    pub(super) fn compose(
        &self,
        card: &mut Card,
        filter: &Filter,
        visit: u64,
        start: &str,
        extra: bool,
    ) {
        let lists = &*LISTS;
        let steps = self.steps.get_or_init(|| self.plan());
        let place = self
            .ids
            .iter()
            .position(|id| *id == card.idea)
            .expect("dealt place");
        let passes = (steps.len() / self.order.len()) as u64;
        let step = steps[(visit % passes) as usize * self.order.len() + place];
        let (rule, theme) = (&lists.rules[step.rule], &lists.themes[step.theme]);
        let forms: Vec<_> = lists
            .forms
            .iter()
            .filter(|f| f.family == card.family && f.suits(&card.platform, filter))
            .collect();
        // Take the next form in line that can carry this rule.
        let form = (step.count..step.count + 2 * forms.len())
            .map(|n| forms[turn(forms.len(), self.key ^ 0x666f_726d, n)])
            .find(|f| rule.traits.is_subset(&f.traits))
            .expect("a form for every scheduled rule");
        let questions = &lists.cores[step.core];
        let mut letters = form.name.chars();
        let first = letters.next().expect("a name").to_uppercase();
        card.title = format!("{first}{} × {}", letters.as_str(), theme.name);
        card.idea = format!("{}+{}+{}", theme.id, rule.id, form.id);
        card.premise = format!(
            "{} {} {}, {}.",
            form.article(),
            form.name,
            theme.phrase,
            rule.text
        );
        let mut core = step.core.to_owned();
        core[..1].make_ascii_uppercase();
        card.lens = format!("{core}. {}", questions[step.question % questions.len()]);
        card.slice = form.build.into();
        card.test = trial(&card.family).into();
        let limit = &lists.limits[step.limit];
        if extra {
            card.variation = limit.id.clone();
            card.idea = format!("{}+{}", card.idea, limit.id);
            card.premise = format!("{} {}", card.premise, limit.text);
        }
        match start {
            "name" => card.start = format!("Started with theme · {}", theme.name),
            "constraint" => card.start = format!("Started with limit · {}", limit.text),
            _ => {}
        }
    }
}

/// One cheap check for each family. A model can turn it into something specific.
fn trial(family: &str) -> &'static str {
    match family {
        "arcade" => {
            "Hand it over and say nothing. They find the rule within a minute and ask for another go."
        }
        "grid" => "Someone new makes one bad move, sees why, and wants to try that turn again.",
        "spatial" => "Someone new gets through one room without help and can tell you the rule.",
        "narrative" => "Two people make different choices and argue about who was right.",
        "utility" => "Use it for three real days. On the fourth, notice whether you miss it.",
        "data" => "Give it a real file you already know. It has to find something you forgot.",
        "service" => "Three people use it for one real thing without being shown how.",
        "device" => {
            "Leave it on a table with no instructions and watch what the first person does."
        }
        "sketch" => {
            "Make three things with it. At least one should be something you wouldn't have drawn otherwise."
        }
        _ => "Play the result to somebody. They should ask how you made it.",
    }
}

/// The separate parts of a card, for showing it as blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blocks {
    pub form: &'static str,
    pub theme: &'static str,
    pub rule: &'static str,
    pub rule_name: &'static str,
    pub limit: Option<&'static str>,
}
pub(super) fn blocks(card: &Card) -> Option<Blocks> {
    let lists = &*LISTS;
    let mut ids = card.idea.split('+');
    let (theme, rule, form) = (ids.next()?, ids.next()?, ids.next()?);
    let rule = lists
        .rules
        .iter()
        .find(|r| r.family == card.family && r.id == rule)?;
    Some(Blocks {
        form: lists
            .forms
            .iter()
            .find(|f| f.family == card.family && f.id == form)?
            .name,
        theme: lists
            .themes
            .iter()
            .find(|t| t.play == playful(&card.family) && t.id == theme)?
            .name,
        rule: rule.text,
        rule_name: rule.name,
        limit: match ids.next() {
            Some(id) => Some(lists.limits.iter().find(|l| l.id == id)?.text),
            None => None,
        },
    })
}

pub(super) fn split(card: &Card) -> Option<(&str, Option<&str>)> {
    let limit = blocks(card)?.limit?;
    let concept = card.premise.strip_suffix(limit)?.strip_suffix(' ')?;
    Some((concept, Some(&card.premise[concept.len() + 1..])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_are_complete_and_ids_never_clash() {
        let lists = &*LISTS;
        let mut ids = BTreeSet::new();
        for f in &lists.forms {
            assert!(FAMILIES.contains(&f.family), "{}", f.name);
            assert!(ids.insert(("form", f.family, &f.id)), "{}", f.name);
            assert!(!f.topics.is_empty() && f.build.ends_with('.'), "{}", f.name);
        }
        for t in &lists.themes {
            let realm = if t.play { "play" } else { "work" };
            assert!(ids.insert(("theme", realm, &t.id)), "{}", t.name);
            assert!(TONES.iter().any(|(tone, _)| *tone == t.tone), "{}", t.name);
        }
        for r in &lists.rules {
            assert!(ids.insert(("rule", r.family, &r.id)), "{}", r.name);
            assert!(r.text.starts_with("where "), "{}", r.name);
        }
        for l in &lists.limits {
            assert!(ids.insert(("limit", "", &l.id)), "{}", l.text);
        }
        let used = lists.themes.iter().map(|t| &t.cores);
        for core in used.chain(lists.rules.iter().map(|r| &r.cores)).flatten() {
            assert!(lists.cores.contains_key(core), "unknown core {core}");
        }
    }

    /// Some pairs should fit and some clearly should not. Neither extreme is any fun.
    #[test]
    fn every_rule_meets_some_themes_and_misses_others() {
        let lists = &*LISTS;
        for rule in &lists.rules {
            for (tone, _) in TONES {
                let (mut fits, mut all) = (0, 0);
                for theme in &lists.themes {
                    if theme.play == playful(rule.family) && theme.tone == tone {
                        all += 1;
                        fits += usize::from(!theme.cores.is_disjoint(&rule.cores));
                    }
                }
                assert!(fits >= 3 && fits < all, "{} {tone} {fits}/{all}", rule.name);
            }
            let homes = lists
                .forms
                .iter()
                .filter(|f| f.family == rule.family)
                .filter(|f| f.on.iter().any(|on| *on == "any" || on.starts_with('!')))
                .filter(|f| rule.traits.is_subset(&f.traits));
            assert!(homes.count() >= 3, "{} needs more forms", rule.name);
        }
    }

    #[test]
    fn filters_pick_forms_that_make_sense() {
        let deal = |filter: Filter| {
            let digest = &super::super::MASHED.digest;
            let deck = super::super::Deck::for_catalog(filter, 5, digest).unwrap();
            (0..60).map(|n| deck.at(n)).collect::<Vec<_>>()
        };
        let form = |card: &Card| {
            let name = blocks(card).unwrap().form;
            LISTS
                .forms
                .iter()
                .find(|f| f.family == card.family && f.name == name)
                .unwrap()
        };
        for card in deal(Filter {
            platform: "windows".into(),
            topic: "productivity".into(),
            runs: "local".into(),
            ..Default::default()
        }) {
            assert!(
                form(&card).topics.contains("productivity"),
                "{}",
                card.title
            );
            assert!(!form(&card).on.contains("phone"), "{}", card.title);
            assert!(!card.route.capabilities.iter().any(|c| c == "managed"));
            card.validate().unwrap();
        }
        let phone = deal(Filter {
            platform: "ios,android".into(),
            kind: "game".into(),
            ..Default::default()
        });
        assert!(phone.iter().any(|c| form(c).on.contains("phone")));
        assert!(phone.iter().all(|c| !form(c).on.contains("console")));
        for card in deal(Filter {
            scope: "complex".into(),
            ..Default::default()
        }) {
            assert!(form(&card).big, "{}", card.title);
        }
    }

    #[test]
    fn a_card_is_one_short_sentence_about_one_shared_thing() {
        let digest = &super::super::MASHED.digest;
        let deck = super::super::Deck::for_catalog(Filter::default(), 11, digest).unwrap();
        for card in (0..400).map(|n| deck.at(n)) {
            let concept = card.concept().0;
            assert!(concept.split_whitespace().count() <= 28, "{concept}");
            assert_eq!(concept.matches('.').count(), 1, "{concept}");
            let parts = card.blocks().unwrap();
            let core = card.lens.split('.').next().unwrap().to_lowercase();
            let theme = LISTS
                .themes
                .iter()
                .find(|t| t.play == playful(&card.family) && t.name == parts.theme)
                .unwrap();
            assert!(theme.cores.contains(core.as_str()), "{}", card.title);
        }
    }
}
