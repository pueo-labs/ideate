use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

// Only change when replay semantics change. UI patch releases must preserve
// saved receipts and batch identities.
const ORIGINAL_VERSION: &str = "0.1.0";
const PREVIOUS_VERSION: &str = "0.1.1";
const MIX_VERSION: &str = "0.1.2";
const WOVEN_VERSION: &str = "0.1.3";
const MASH_VERSION: &str = "0.1.4";
const ENGINE_VERSION: &str = "0.1.5";
const DICE_ENGINE_VERSION: &str = "0.1.6";
fn seed_engine(version: &str) -> bool {
    matches!(version, ENGINE_VERSION | DICE_ENGINE_VERSION)
}
mod deal;
mod dice;
pub use dice::{
    Action as ConceptAction, DiceReport, FullConcept, Modifier, Outcome as ConceptOutcome,
    Stage as ConceptStage, State as ConceptState, Step as ConceptStep,
};
mod lab;
pub use lab::Lab;
mod mash;
mod mix;
mod route_fit;
pub use route_fit::{
    EvaluatedRoute, EvidenceStatus, ExclusionGroup, FitSignal, Priority, PriorityAssessment,
    ROUTE_FIT_VERSION, RouteAdvice, RouteEvidence, RouteTradeoff, compare_routes, evaluate_routes,
    evidence_record_ids, route_evidence,
};
mod seed;
mod starters;
pub use starters::Starters;
mod weave;
pub use mash::{Blocks, topics, topics_for};
pub use mix::face;
pub use seed::{Concept, ingredients, label};

const PRODUCTS: &str = include_str!("../catalog/products.json");
static EXPERIENCES: LazyLock<BTreeMap<String, String>> =
    LazyLock::new(|| serde_json::from_str(PRODUCTS).expect("product outlines"));
const RETRO: &str = include_str!("../catalog/retro.json");
const GO_DESKTOP: &str = include_str!("../catalog/go-desktop.json");
const BLOOD_CLI: &str = include_str!("../catalog/blood-cli.json");
const CONSOLES: &str = include_str!("../catalog/consoles.json");
const PACKS: [&str; 7] = [
    include_str!("../catalog/mobile.json"),
    include_str!("../catalog/games.json"),
    include_str!("../catalog/rust.json"),
    include_str!("../catalog/platforms.json"),
    include_str!("../catalog/legacy.json"),
    include_str!("../catalog/ideas.json"),
    include_str!("../catalog/variations.json"),
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Route {
    pub id: String,
    pub kinds: Vec<String>,
    pub languages: Vec<String>,
    pub targets: Vec<String>,
    pub capabilities: Vec<String>,
    pub requires: Vec<String>,
    pub limits: Vec<String>,
    pub sources: Vec<String>,
    pub test: String,
}
pub fn routes() -> &'static [Route] {
    static DATA: LazyLock<Vec<Route>> = LazyLock::new(|| {
        let mut v: Vec<Route> = PACKS[..5]
            .iter()
            .flat_map(|s| serde_json::from_str::<Vec<Route>>(s).expect("embedded route catalog"))
            .collect();
        v.extend(serde_json::from_str::<Vec<Route>>(CONSOLES).expect("embedded console catalog"));
        v.extend(serde_json::from_str::<Vec<Route>>(RETRO).expect("retro homebrew routes"));
        v.extend(serde_json::from_str::<Vec<Route>>(GO_DESKTOP).expect("desktop Go route"));
        v.extend(serde_json::from_str::<Vec<Route>>(BLOOD_CLI).expect("experimental Blood route"));
        v.sort_by(|a, b| a.id.cmp(&b.id));
        v
    });
    &DATA
}
#[derive(Clone, Default, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Idea {
    #[serde(default)]
    retro: bool,
    #[serde(default)]
    lens: String,
    id: String,
    title: String,
    premise: String,
    user: String,
    why: String,
    slice: String,
    test: String,
    family: String,
    tone: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Twist {
    rule: String,
    test: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Variation {
    id: String,
    ideas: Vec<String>,
    rule: String,
    test: String,
    #[serde(default)]
    specific: BTreeMap<String, Twist>,
}
impl Variation {
    fn for_idea(&self, id: &str) -> (&str, &str) {
        match self.specific.get(id) {
            Some(twist) => (&twist.rule, &twist.test),
            None => (&self.rule, &self.test),
        }
    }
}

struct Catalog {
    ideas: Vec<Idea>,
    rules: Vec<Variation>,
    by_id: BTreeMap<String, Vec<usize>>,
    digest: String,
}

impl Catalog {
    fn load(ideas: &str, variations: &str) -> Self {
        let rules: Vec<Variation> = serde_json::from_str(variations).expect("embedded variations");
        let mut by_id = BTreeMap::<String, Vec<usize>>::new();
        for (index, rule) in rules.iter().enumerate() {
            for id in &rule.ideas {
                by_id.entry(id.clone()).or_default().push(index);
            }
        }
        let mut hash = Sha256::new();
        for data in PACKS[..5].iter().copied().chain([ideas, variations]) {
            hash.update(data.replace("\r\n", "\n").trim_end().as_bytes());
            hash.update([0]);
        }
        Self {
            ideas: serde_json::from_str(ideas).expect("embedded pitches"),
            rules,
            by_id,
            digest: format!("{:x}", hash.finalize()),
        }
    }
}

fn study_mix() -> Catalog {
    let mut catalog = Catalog::load(PACKS[5], PACKS[6]);
    let mut hash = Sha256::new();
    hash.update(&catalog.digest);
    for (family, source) in mix::SOURCES {
        hash.update(family);
        hash.update(source.replace("\r\n", "\n").trim_end().as_bytes());
        hash.update([0]);
    }
    catalog.digest = format!("{:x}", hash.finalize());
    catalog
}
static STUDY_MIX: LazyLock<Catalog> = LazyLock::new(study_mix);
static STUDY_MIX_CONSOLES: LazyLock<Catalog> = LazyLock::new(|| with_consoles(study_mix()));
fn first_products() -> Catalog {
    let mut data = study_mix();
    let mut hash = Sha256::new();
    hash.update(&data.digest);
    hash.update(PRODUCTS.replace("\r\n", "\n").trim_end().as_bytes());
    hash.update(RETRO.replace("\r\n", "\n").trim_end().as_bytes());
    data.digest = format!("{:x}", hash.finalize());
    data
}
static FIRST_PRODUCTS: LazyLock<Catalog> = LazyLock::new(first_products);
static FIRST_CONSOLES: LazyLock<Catalog> = LazyLock::new(|| with_consoles(first_products()));
fn current() -> Catalog {
    let mut data = first_products();
    let mut hash = Sha256::new();
    hash.update(&data.digest);
    hash.update(mix::ENCOUNTERS.replace("\r\n", "\n").trim_end().as_bytes());
    data.digest = format!("{:x}", hash.finalize());
    data
}

fn woven() -> Catalog {
    let mut data = current();
    let mut hash = Sha256::new();
    hash.update(&data.digest);
    for (family, source) in weave::SOURCES {
        hash.update(family);
        hash.update(source.replace("\r\n", "\n").trim_end().as_bytes());
        hash.update([0]);
    }
    data.digest = format!("{:x}", hash.finalize());
    data.ideas.extend(weave::settings());
    data
}
static WOVEN: LazyLock<Catalog> = LazyLock::new(woven);
static WOVEN_CONSOLES: LazyLock<Catalog> = LazyLock::new(|| with_consoles(woven()));
// Identity checks should not parse every archived catalog on the first roll.
// A catalog passed here has already been initialized by its caller.
fn is_edition(catalog: &Catalog, edition: &LazyLock<Catalog>) -> bool {
    LazyLock::get(edition).is_some_and(|loaded| std::ptr::eq(catalog, loaded))
}
fn is_woven(catalog: &Catalog) -> bool {
    is_edition(catalog, &WOVEN) || is_edition(catalog, &WOVEN_CONSOLES)
}

/// Edition 2. Its lists replace the authored ideas instead of adding to them.
fn mashed() -> Catalog {
    let base = woven();
    let mut hash = Sha256::new();
    hash.update(&base.digest);
    for (name, source) in mash::SOURCES {
        hash.update(name);
        hash.update(source.replace("\r\n", "\n").trim_end().as_bytes());
        hash.update([0]);
    }
    Catalog {
        ideas: mash::places(),
        rules: vec![],
        by_id: BTreeMap::new(),
        digest: format!("{:x}", hash.finalize()),
    }
}
static MASHED: LazyLock<Catalog> = LazyLock::new(mashed);
static MASHED_CONSOLES: LazyLock<Catalog> = LazyLock::new(|| with_consoles(mashed()));

/// Editions 3 through 5 use the places and fits from edition 2.
fn seeded(sources: &[(&str, &str)]) -> Catalog {
    let base = mashed();
    let mut hash = Sha256::new();
    hash.update(&base.digest);
    for (name, source) in sources {
        hash.update(name);
        hash.update(source.replace("\r\n", "\n").trim_end().as_bytes());
        hash.update([0]);
    }
    Catalog {
        digest: format!("{:x}", hash.finalize()),
        ..base
    }
}
fn with_go(mut catalog: Catalog) -> Catalog {
    let mut hash = Sha256::new();
    hash.update(&catalog.digest);
    hash.update(GO_DESKTOP.replace("\r\n", "\n").trim_end().as_bytes());
    catalog.digest = format!("{:x}", hash.finalize());
    catalog
}

// The first source alone is the exact ordered snapshot used for edition 3.
static THIRD: LazyLock<Catalog> = LazyLock::new(|| seeded(&seed::SOURCES[..1]));
static THIRD_CONSOLES: LazyLock<Catalog> =
    LazyLock::new(|| with_consoles(seeded(&seed::SOURCES[..1])));
static THIRD_GO: LazyLock<Catalog> = LazyLock::new(|| with_go(seeded(&seed::SOURCES[..1])));
static FOURTH: LazyLock<Catalog> = LazyLock::new(|| seeded(&seed::SOURCES[..2]));
static FOURTH_CONSOLES: LazyLock<Catalog> =
    LazyLock::new(|| with_consoles(seeded(&seed::SOURCES[..2])));
static FOURTH_GO: LazyLock<Catalog> = LazyLock::new(|| with_go(seeded(&seed::SOURCES[..2])));
static FOURTH_BLOOD: LazyLock<Catalog> = LazyLock::new(|| with_blood(seeded(&seed::SOURCES[..2])));
static SEEDED: LazyLock<Catalog> = LazyLock::new(|| seeded(seed::SOURCES));
static SEEDED_CONSOLES: LazyLock<Catalog> = LazyLock::new(|| with_consoles(seeded(seed::SOURCES)));
static SEEDED_GO: LazyLock<Catalog> = LazyLock::new(|| with_go(seeded(seed::SOURCES)));
// Blood is explicit opt-in. Preserve every earlier route pool and catalog digest.
static SEEDED_BLOOD: LazyLock<Catalog> = LazyLock::new(|| with_blood(seeded(seed::SOURCES)));
// Explicit dice rolls have different replay semantics. Distinct catalog
// digests preserve every earlier receipt without changing catalog data.
fn with_dice(mut catalog: Catalog) -> Catalog {
    let mut hash = Sha256::new();
    hash.update(&catalog.digest);
    hash.update(dice::VERSION);
    catalog.digest = format!("{:x}", hash.finalize());
    catalog
}
static DICE: LazyLock<Catalog> = LazyLock::new(|| with_dice(seeded(seed::SOURCES)));
static DICE_CONSOLES: LazyLock<Catalog> =
    LazyLock::new(|| with_dice(with_consoles(seeded(seed::SOURCES))));
static DICE_GO: LazyLock<Catalog> = LazyLock::new(|| with_dice(with_go(seeded(seed::SOURCES))));
static DICE_BLOOD: LazyLock<Catalog> =
    LazyLock::new(|| with_dice(with_blood(seeded(seed::SOURCES))));
fn is_dice(catalog: &Catalog) -> bool {
    [&DICE, &DICE_CONSOLES, &DICE_GO, &DICE_BLOOD]
        .iter()
        .any(|c| is_edition(catalog, c))
}

fn with_blood(mut catalog: Catalog) -> Catalog {
    let mut hash = Sha256::new();
    hash.update(&catalog.digest);
    hash.update(BLOOD_CLI.replace("\r\n", "\n").trim_end().as_bytes());
    catalog.digest = format!("{:x}", hash.finalize());
    catalog
}
fn is_fourth(catalog: &Catalog) -> bool {
    [&FOURTH, &FOURTH_GO, &FOURTH_CONSOLES, &FOURTH_BLOOD]
        .iter()
        .any(|c| is_edition(catalog, c))
}

fn is_third(catalog: &Catalog) -> bool {
    is_edition(catalog, &THIRD_GO)
        || is_edition(catalog, &THIRD)
        || is_edition(catalog, &THIRD_CONSOLES)
}
fn is_seeded(catalog: &Catalog) -> bool {
    is_dice(catalog)
        || is_edition(catalog, &SEEDED_BLOOD)
        || is_edition(catalog, &SEEDED_GO)
        || is_edition(catalog, &SEEDED)
        || is_edition(catalog, &SEEDED_CONSOLES)
        || is_fourth(catalog)
        || is_third(catalog)
}
fn is_mashed(catalog: &Catalog) -> bool {
    is_edition(catalog, &MASHED) || is_edition(catalog, &MASHED_CONSOLES)
}

fn expanded(catalog: &Catalog) -> bool {
    is_seeded(catalog)
        || is_mashed(catalog)
        || is_woven(catalog)
        || is_edition(catalog, &CURRENT)
        || is_edition(catalog, &WITH_CONSOLES)
}

fn has_products(catalog: &Catalog) -> bool {
    expanded(catalog)
        || is_edition(catalog, &FIRST_PRODUCTS)
        || is_edition(catalog, &FIRST_CONSOLES)
}

const SCOPE: &str = include_str!("../catalog/complex.txt");
static COMPLEX: LazyLock<BTreeSet<&str>> = LazyLock::new(|| SCOPE.split_whitespace().collect());
static CURRENT: LazyLock<Catalog> = LazyLock::new(current);
static STUDY: LazyLock<Catalog> = LazyLock::new(|| Catalog::load(PACKS[5], PACKS[6]));
static STUDY_CONSOLES: LazyLock<Catalog> =
    LazyLock::new(|| with_consoles(Catalog::load(PACKS[5], PACKS[6])));
// Optional expansions have their own receipts. Regular and archived decks
// must replay exactly as they did before adding restricted console targets.
static WITH_CONSOLES: LazyLock<Catalog> = LazyLock::new(|| with_consoles(current()));
fn with_consoles(mut catalog: Catalog) -> Catalog {
    let mut hash = Sha256::new();
    hash.update(&catalog.digest);
    hash.update(CONSOLES.replace("\r\n", "\n").trim_end().as_bytes());
    catalog.digest = format!("{:x}", hash.finalize());
    catalog
}
fn previous() -> Catalog {
    Catalog::load(
        include_str!("../catalog/history/0.1.1/ideas.json"),
        include_str!("../catalog/history/0.1.1/variations.json"),
    )
}
static PREVIOUS: LazyLock<Catalog> = LazyLock::new(previous);
static PREVIOUS_CONSOLES: LazyLock<Catalog> = LazyLock::new(|| with_consoles(previous()));
fn edition(console: bool, digest: &str) -> Option<(&'static Catalog, &'static str)> {
    let editions = if console {
        &[&SEEDED_CONSOLES, &FOURTH_CONSOLES, &THIRD_CONSOLES][..]
    } else {
        &[&SEEDED, &SEEDED_GO, &FOURTH, &FOURTH_GO, &THIRD, &THIRD_GO][..]
    };
    for &catalog in editions {
        if catalog.digest == digest {
            return Some((catalog, ENGINE_VERSION));
        }
    }
    let dice_editions = if console {
        &[&DICE_CONSOLES][..]
    } else {
        &[&DICE, &DICE_GO, &DICE_BLOOD][..]
    };
    for &catalog in dice_editions {
        if catalog.digest == digest {
            return Some((catalog, DICE_ENGINE_VERSION));
        }
    }
    let mashed = if console { &*MASHED_CONSOLES } else { &*MASHED };
    if mashed.digest == digest {
        return Some((mashed, MASH_VERSION));
    }
    let woven = if console { &*WOVEN_CONSOLES } else { &*WOVEN };
    if woven.digest == digest {
        return Some((woven, WOVEN_VERSION));
    }
    let current = if console { &*WITH_CONSOLES } else { &*CURRENT };
    if current.digest == digest {
        return Some((current, MIX_VERSION));
    }
    let first = if console {
        &*FIRST_CONSOLES
    } else {
        &*FIRST_PRODUCTS
    };
    if first.digest == digest {
        return Some((first, MIX_VERSION));
    }
    let mix = if console {
        &*STUDY_MIX_CONSOLES
    } else {
        &*STUDY_MIX
    };
    if mix.digest == digest {
        return Some((mix, MIX_VERSION));
    }
    let study = if console { &*STUDY_CONSOLES } else { &*STUDY };
    if study.digest == digest {
        return Some((study, MIX_VERSION));
    }
    let old = if console {
        &*PREVIOUS_CONSOLES
    } else {
        &*PREVIOUS
    };
    if old.digest == digest {
        return Some((old, PREVIOUS_VERSION));
    }
    if digest == ORIGINAL.digest {
        return Some((&*ORIGINAL, ORIGINAL_VERSION));
    }
    if !console && FOURTH_BLOOD.digest == digest {
        return Some((&FOURTH_BLOOD, ENGINE_VERSION));
    }
    (!console && SEEDED_BLOOD.digest == digest).then_some((&*SEEDED_BLOOD, ENGINE_VERSION))
}
static ORIGINAL: LazyLock<Catalog> = LazyLock::new(|| {
    Catalog::load(
        include_str!("../catalog/history/0.1.0/ideas.json"),
        include_str!("../catalog/history/0.1.0/variations.json"),
    )
});

#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Filter {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub pair: String,
    /// What it is for, such as `productivity` or `puzzle`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub topic: String,
    /// `local` keeps everything on the person's own machines. `cloud` asks for hosting.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub runs: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub scope: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub die: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub prefer: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub favorites: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub exclude: String,
    pub era: String,
    pub family: String,
    pub kind: String,
    pub language: String,
    pub platform: String,
    pub stack: String,
    pub tone: String,
    pub start: String,
    pub capability: String,
}
fn values(s: &str) -> impl Iterator<Item = &str> {
    s.split(',').map(str::trim).filter(|x| !x.is_empty())
}
fn allows(list: &str, target: &str) -> bool {
    list.is_empty() || values(list).any(|v| v == target)
}

// A terminal Blood route can present only these documented kind/family pairs.
const BLOOD_PLACES: [(&str, &str); 2] = [("tool", "data"), ("game", "grid")];
fn blood_place(kind: &str, family: &str) -> bool {
    BLOOD_PLACES.iter().any(|&(k, f)| k == kind && f == family)
}
impl Route {
    pub fn legacy(&self) -> bool {
        self.capabilities.iter().any(|v| v == "legacy")
    }
    fn for_targets(&self, platform: &str) -> Self {
        let mut r = self.clone();
        for target in values(platform) {
            match target {
                "ios" | "ipados" => {
                    r.requires.push("Plan for a Mac with compatible Xcode, export tooling, signing and a test device. Check the current SDK and deployment minimums before submission.".into());
                    r.sources
                        .push("https://developer.apple.com/support/upcoming-requirements/".into());
                    r.test.push_str(" Install a signed build, complete the loop with touch and resume after interruption.");
                }
                "android" => {
                    r.requires.push("Match the Android SDK and target API to the distribution channel. Verify native dependencies on a 16 KB page-size system.".into());
                    r.sources
                        .push("https://developer.android.com/guide/practices/page-sizes".into());
                    r.test.push_str(
                        " Exercise back navigation, touch and process recreation on Android.",
                    );
                }
                _ => {}
            }
        }
        r
    }
}
impl Filter {
    fn requests_blood(&self) -> bool {
        values(&self.language).any(|language| language == "blood")
            || values(&self.stack).any(|stack| stack == "blood-cli")
    }

    fn allows_blood_place(&self) -> bool {
        BLOOD_PLACES
            .iter()
            .any(|(kind, family)| allows(&self.kind, kind) && allows(&self.family, family))
    }

    fn admits_blood_route(&self) -> bool {
        self.requests_blood()
            && !self.requests_consoles()
            && routes()
                .iter()
                .any(|route| route.id == "blood-cli" && self.matches(route))
    }

    fn requests_consoles(&self) -> bool {
        values(&self.capability).any(|c| matches!(c, "console" | "controller"))
            || values(&self.platform).any(|p| matches!(p, "switch" | "playstation" | "xbox"))
            || values(&self.stack).any(|s| s == "unity-console")
    }

    pub fn check(&self) -> Result<(), String> {
        if !matches!(self.scope.as_str(), "" | "quick" | "complex") {
            return Err("Choose quick or complex scope".into());
        }
        if !matches!(self.runs.as_str(), "" | "local" | "cloud") {
            return Err("Choose local or cloud".into());
        }
        if let Some(unknown) = values(&self.topic).find(|t| !topics().contains(t)) {
            return Err(format!(
                "Unknown topic {unknown}. Choose from {}",
                topics().into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        if values(&self.prefer)
            .chain(values(&self.favorites))
            .chain(values(&self.exclude))
            .any(|family| !mix::SOURCES.iter().any(|(name, _)| *name == family))
        {
            let known: Vec<_> = mix::SOURCES.iter().map(|(name, _)| *name).collect();
            return Err(format!(
                "Unknown idea category. Choose from {}",
                known.join(", ")
            ));
        }
        if values(&self.favorites).any(|f| values(&self.exclude).any(|e| e == f)) {
            return Err("A category cannot be both a favorite and excluded".into());
        }
        if !matches!(self.die.as_str(), "" | "d6" | "d20") {
            return Err("Choose d6 or d20".into());
        }
        for s in [
            &self.pair,
            &self.topic,
            &self.prefer,
            &self.favorites,
            &self.exclude,
            &self.platform,
            &self.language,
            &self.capability,
            &self.kind,
            &self.tone,
            &self.stack,
            &self.family,
        ] {
            if !s.is_empty()
                && (s.len() > 512
                    || s.split(',').any(|part| {
                        part.is_empty()
                            || !part
                                .bytes()
                                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                    }))
            {
                return Err("Use lowercase identifiers separated by commas".into());
            }
        }
        if !matches!(self.era.as_str(), "" | "mixed" | "modern" | "retro") {
            return Err("Era must be mixed, modern or retro".into());
        }
        Ok(())
    }
    // Route discovery has no card yet. Check the requested family against the
    // current ideas here, keeping historical deck replay on its own catalog.
    pub fn lists(&self, route: &Route) -> bool {
        self.matches(route)
            && (self.family.is_empty()
                || SEEDED.ideas.iter().any(|idea| {
                    allows(&self.family, &idea.family)
                        && idea.fits(route)
                        && idea.kinds().iter().any(|k| {
                            allows(&self.kind, k) && route.kinds.iter().any(|name| name == k)
                        })
                }))
    }

    pub fn matches(&self, r: &Route) -> bool {
        (r.id != "blood-cli"
            || (self.requests_blood() && self.allows_blood_place() && !self.requests_consoles()))
            && (matches!(self.era.as_str(), "" | "mixed") || r.legacy() == (self.era == "retro"))
            && allows(&self.stack, &r.id)
            && (self.runs.is_empty()
                || (self.runs == "cloud") == r.capabilities.iter().any(|c| c == "managed"))
            && r.kinds.iter().any(|k| allows(&self.kind, k))
            && r.languages.iter().any(|l| allows(&self.language, l))
            && values(&self.platform).all(|p| r.targets.iter().any(|t| p == t))
            && values(&self.capability).all(|p| r.capabilities.iter().any(|t| p == t))
    }
}
impl Idea {
    fn kinds(&self) -> &'static [&'static str] {
        match self.family.as_str() {
            "utility" | "audio" | "sketch" => &["app", "tool"],
            "grid" | "narrative" | "arcade" | "spatial" => &["game"],
            "service" => &["service"],
            "device" => &["firmware"],
            "data" => &["tool"],
            _ => &[],
        }
    }
    fn fits(&self, r: &Route) -> bool {
        let has = |tags: &[&str]| r.capabilities.iter().any(|c| tags.contains(&c.as_str()));
        if r.legacy() {
            return self.family == "grid"
                && (self.retro
                    || matches!(
                        self.id.as_str(),
                        "the-floor-is-soup"
                            | "conservation-of-trouble"
                            | "continental-breakfast"
                            | "last-train-across"
                            | "the-long-way-home"
                            | "quiet-car"
                            | "two-shifts"
                            | "small-claims-dungeon"
                            | "thermostat-sideways"
                            | "market-day-math"
                            | "the-buggy-whip-pivot"
                    ));
        }
        if has(&["shared-core"]) {
            return false;
        }
        if r.id == "blood-cli"
            && !self
                .kinds()
                .iter()
                .any(|kind| blood_place(kind, &self.family))
        {
            return false;
        }
        match self.family.as_str() {
            "narrative" => has(&["branching-dialogue"]),
            "grid" if r.id == "gfortran-arrays" => {
                self.retro
                    || matches!(
                        self.id.as_str(),
                        "the-floor-is-soup"
                            | "conservation-of-trouble"
                            | "continental-breakfast"
                            | "last-train-across"
                    )
            }
            "grid" => {
                has(&["turn-based", "board-game", "2d", "game-2d", "pixel-art"])
                    && !has(&["custom-renderer"])
            }
            "arcade" => {
                has(&["2d", "game-2d", "pixel-art"]) && !has(&["board-game", "custom-renderer"])
            }
            "spatial" => has(&["3d", "game-3d"]) && !has(&["custom-renderer"]),
            "data" => has(&["cli"]) && r.id != "gfortran-arrays",
            "service" => has(&["http", "event"]),
            "device" => has(&["gpio", "bare-metal"]),
            "sketch" => has(&["drawing", "stylus"]) && r.id != "rust-ggez",
            "audio" => has(&["audio-input", "low-latency-audio"]),
            "utility" => {
                has(&[
                    "forms",
                    "widgets",
                    "native-gui",
                    "native-ui",
                    "shared-ui",
                    "web-ui",
                    "dashboards",
                    "declarative-ui",
                ]) && !has(&["wearable"])
            }
            _ => false,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Card {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub product: String,
    pub id: String,
    pub seed: String,
    pub index: u64,
    pub engine: String,
    pub catalog: String,
    pub filter: Filter,
    pub idea: String,
    #[serde(default)]
    pub variation: String,
    pub title: String,
    pub lens: String,
    pub premise: String,
    pub user: String,
    pub why: String,
    pub slice: String,
    pub test: String,
    pub family: String,
    pub tone: String,
    pub kind: String,
    pub language: String,
    pub platform: String,
    pub start: String,
    pub shiny: bool,
    pub route: Route,
}
pub fn display_name(value: &str) -> String {
    if value.contains(',') {
        return values(value)
            .map(display_name)
            .collect::<Vec<_>>()
            .join(" + ");
    }
    match value {
        "aws" => "AWS".into(),
        "gcp" => "GCP".into(),
        "nes" => "NES".into(),
        "snes" => "SNES".into(),
        "genesis" => "Genesis / Mega Drive".into(),
        "n64" => "Nintendo 64".into(),
        "game-boy" => "Game Boy".into(),
        "game-boy-color" => "Game Boy Color".into(),
        "gba" => "Game Boy Advance".into(),
        "nds" => "Nintendo DS".into(),
        "master-system" => "Master System".into(),
        "game-gear" => "Game Gear".into(),
        "apple2" => "Apple II".into(),
        "atari-xl" => "Atari 800XL".into(),
        "c128" => "Commodore 128".into(),
        "plus4" => "Commodore Plus/4".into(),
        "pet" => "Commodore PET".into(),
        "lynx" => "Atari Lynx".into(),
        "pc-engine" => "PC Engine".into(),
        "spectrum" => "ZX Spectrum".into(),
        "msx" => "MSX".into(),
        "amstrad-cpc" => "Amstrad CPC".into(),
        "c64" => "Commodore 64".into(),
        "amiga" => "Amiga 500".into(),
        "classic-mac" => "Classic Macintosh".into(),
        "switch" => "Nintendo Switch".into(),
        "playstation" => "PlayStation".into(),
        "xbox" => "Xbox".into(),
        "ios" => "iOS".into(),
        "ipados" => "iPadOS".into(),
        "macos" => "macOS".into(),
        "visionos" => "visionOS".into(),
        "tvos" => "tvOS".into(),
        "watchos" => "watchOS".into(),
        "javascript" => "JavaScript".into(),
        "typescript" => "TypeScript".into(),
        "objc" => "Objective-C".into(),
        "cpp" => "C++".into(),
        "renpy" => "Ren'Py".into(),
        "rp2040" => "RP2040".into(),
        "esp32-c3" => "ESP32-C3".into(),
        "csharp" => "C#".into(),
        "gdscript" => "GDScript".into(),
        "p8-lua" => "PICO-8 Lua".into(),
        _ => {
            let mut chars = value.chars();
            chars.next().map_or_else(String::new, |c| {
                format!("{}{}", c.to_uppercase(), chars.as_str().replace('-', " "))
            })
        }
    }
}

impl Card {
    /// Only split a recognized, exact pitch. Unknown receipts stay visible in full.
    pub fn concept(&self) -> (&str, Option<&str>) {
        let Some((catalog, _)) = edition(self.filter.requests_consoles(), &self.catalog) else {
            return (&self.premise, None);
        };
        if let Some(parts) = self.parts() {
            return parts;
        }
        if !self.variation.is_empty()
            && let Some(idea) = catalog.ideas.iter().find(|idea| idea.id == self.idea)
            && let Some(twist) = self
                .premise
                .strip_prefix(&idea.premise)
                .and_then(|s| s.strip_prefix(' '))
        {
            (&idea.premise, Some(twist))
        } else {
            (&self.premise, None)
        }
    }

    fn parts(&self) -> Option<(&str, Option<&str>)> {
        if seed_engine(&self.engine) {
            return seed::split(self);
        }
        if self.engine == MASH_VERSION {
            return mash::split(self);
        }
        mix::split(self).or_else(|| weave::split(self))
    }

    /// Typed modifier is present only on a dice-v1 D20 card, never a third concept.
    pub fn modifier(&self) -> Option<Modifier> {
        if self.engine == DICE_ENGINE_VERSION && self.filter.die == "d20" {
            Modifier::from_id(&self.variation)
        } else {
            None
        }
    }

    /// The concepts of a card. Historical receipts may have three; new dice cards have two.
    pub fn concepts(&self) -> Vec<&'static Concept> {
        if seed_engine(&self.engine) {
            seed::concepts(self)
        } else {
            vec![]
        }
    }

    /// Every documented way to build this kind of thing on this card's platform, starting with
    /// the one it was dealt. Languages and stacks somebody ruled out stay out.
    pub fn ways(&self) -> Vec<(&Route, &str)> {
        let mut ways = vec![(&self.route, self.language.as_str())];
        // An old machine is the whole point of its card.
        if self.route.legacy() {
            return ways;
        }
        // Recover the exact pre-composition slot. A seed's public idea ID names
        // the ingredients, not the slot that qualified it (e.g. Fortran grids).
        let Ok(deck) = self.deck() else { return ways };
        let (original, slot) = deck.deal(self.index);
        if original != *self {
            return ways;
        }
        let special = |r: &Route, tag: &str| r.capabilities.iter().any(|c| c == tag);
        // These only make sense for a card that was about them from the start.
        let odd = [
            "shared-core",
            "custom-renderer",
            "wearable",
            "android-tv",
            "android-xr",
            "home-screen-widget",
            "console",
        ];
        // The original edition's pool already applied Idea::fits, topic,
        // family, capability, target and language constraints. Keep the actual
        // drawn kind and platform set even when the filter was broader.
        for &(idea, route) in &deck.pool {
            let fits = idea.id == slot.id
                && route.id != self.route.id
                && !route.legacy()
                && route.kinds.contains(&self.kind)
                && values(&self.platform).all(|p| route.targets.iter().any(|t| t == p))
                && !odd.iter().any(|tag| special(route, tag));
            if !fits {
                continue;
            }
            let language = route
                .languages
                .iter()
                .find(|l| **l == self.language)
                .or_else(|| {
                    let mut all = route.languages.iter();
                    all.find(|l| allows(&self.filter.language, l))
                });
            if let Some(language) = language {
                ways.push((route, language));
            }
        }
        ways
    }
    /// The same card with the tools its finished idea was matched with. For showing and
    /// copying only: the receipt is still the card that was dealt.
    pub fn built(&self, saved: Option<&serde_json::Value>) -> Self {
        self.resolve_build(saved).0
    }

    /// Keep the original notes intact. A rejected choice must never lend its
    /// explanation to the fallback stack.
    pub fn resolve_build(&self, saved: Option<&serde_json::Value>) -> (Self, Option<String>) {
        let mut card = self.clone();
        let Some(build) = saved.and_then(|s| s.get("build")).filter(|b| !b.is_null()) else {
            return (card, None);
        };
        let requested = build["route"].as_str();
        if let Some((route, language)) = self
            .ways()
            .into_iter()
            .find(|(r, _)| Some(r.id.as_str()) == requested)
            && build
                .get("language")
                .is_none_or(|v| v.as_str() == Some(language))
        {
            card.language = language.into();
            card.route = route.clone();
            return (card, None);
        }
        let reason = match routes().iter().find(|r| Some(r.id.as_str()) == requested) {
            None => "is unknown in this catalog".to_string(),
            Some(r) if !values(&self.platform).all(|p| r.targets.iter().any(|t| t == p)) => {
                format!("{} does not cover every target in {}", r.id, self.platform)
            }
            Some(r)
                if !r.kinds.contains(&self.kind)
                    || edition(self.filter.requests_consoles(), &self.catalog).is_some_and(
                        |(catalog, _)| {
                            !catalog
                                .ideas
                                .iter()
                                .any(|i| i.family == self.family && i.fits(r))
                        },
                    ) =>
            {
                format!(
                    "{} lacks a documented match for this {} {}",
                    r.id, self.family, self.kind
                )
            }
            Some(r) => format!(
                "{} cannot be verified with the saved language, constraints and deck edition",
                r.id
            ),
        };
        let warning = format!(
            "Saved route {reason}. Showing the original {} route. The saved notes are unchanged.",
            self.route.id
        );
        (card, Some(warning))
    }

    /// Whether the card is only a starting point, with the idea itself still to be worked out.
    pub fn is_seed(&self) -> bool {
        seed_engine(&self.engine) || self.engine == MASH_VERSION
    }

    /// Form, theme, rule and limit, for cards from edition 2.
    pub fn blocks(&self) -> Option<Blocks> {
        (self.engine == MASH_VERSION)
            .then(|| mash::blocks(self))
            .flatten()
    }

    /// What someone does, whatever the setting. Two cards that share this feel alike.
    pub fn activity(&self) -> String {
        if seed_engine(&self.engine) {
            return self.idea.split('+').nth(1).unwrap_or_default().into();
        }
        if let Some(play) = self.idea.split('+').nth(1) {
            return format!("{}/{play}", self.family);
        }
        match self
            .idea
            .strip_prefix("mix-")
            .and_then(|s| s.rsplit('-').nth(1))
        {
            Some(mechanic) => format!("{}/{mechanic}", self.family),
            None => self.idea.clone(),
        }
    }

    /// The setting behind a card, without its activity or rule.
    pub fn setting(&self) -> &str {
        if let Some((setting, _)) = self.idea.split_once('+') {
            return setting;
        }
        self.idea
            .strip_prefix("mix-")
            .and_then(|s| s.rsplitn(3, '-').nth(2))
            .unwrap_or(&self.idea)
    }

    pub fn markdown(&self) -> String {
        let (concept, twist) = self.concept();
        if seed_engine(&self.engine) {
            return self.workshop();
        }
        if self.engine == MASH_VERSION {
            return self.brief(concept, twist);
        }
        let mut pitch = concept.to_owned();
        if !self.product.is_empty() {
            pitch.push_str(&format!("\n\n## Full experience\n\n{}", self.product));
        }
        if let Some(rule) = twist {
            pitch.push_str(&format!("\n\nOptional twist: {rule}"));
        }
        if !self.lens.is_empty() {
            pitch.push_str(&format!("\n\nPerspective: {}", self.lens));
        }
        format!(
            "# {}{}\n\n{} · {} · {} · {}\n\n{}\n\n{}\n\nFor {}. {}\n\n## First build\n\n{}\n\nAcceptance test: {}\n\n## Stack\n\n{} on {} using {}. {}\n\nRequirements: {}\n\nLimits: {}\n\nPlatform test: {}\n\n## Sources to recheck before building\n\n{}\n\nSeed {} / index {} / {}\n",
            self.title,
            if self.shiny { " [Shiny]" } else { "" },
            display_name(&self.tone),
            display_name(&self.kind),
            display_name(&self.platform),
            display_name(&self.language),
            pitch,
            self.start,
            self.user,
            self.why,
            self.slice,
            self.test,
            display_name(&self.language),
            display_name(&self.platform),
            self.route.id,
            self.route.capabilities.join(", "),
            self.route.requires.join(" "),
            self.route.limits.join(" "),
            self.route.test,
            self.route.sources.join("\n\n"),
            self.seed,
            self.index,
            self.id
        )
    }
    /// A starting question for people using the deck without a model.
    pub fn spark(&self) -> String {
        self.angle(0)
    }

    /// Explore a different direction without consuming a roll or altering a saved card.
    pub fn angle(&self, offset: usize) -> String {
        let parts = self.concepts();
        let [a, b, rest @ ..] = parts.as_slice() else {
            return self.slice.clone();
        };
        let first = (self.index % 5) as usize;
        let (x, y) = (a.angle, b.angle);
        let turn = offset % 20;
        let question = match (
            self.kind.as_str(),
            if turn < 5 { (first + turn) % 5 } else { turn },
        ) {
            (_, 5) => format!(
                "Take both literally. Where would {} and {} collide, and who needs a way out?",
                a.name, b.name
            ),
            (_, 6) => format!(
                "Borrow the rules of {}. How would that change what it takes to {y}?",
                a.name
            ),
            (_, 7) => {
                format!("Give someone one minute to {x}. How could they buy more time if they {y}?")
            }
            (_, 8) => format!("Who gets paid to {y}, and why would they secretly prefer to {x}?"),
            (_, 9) => format!(
                "What clue left behind by {} could help someone {y}?",
                a.name
            ),
            (_, 10) => format!("What goes wrong when you {x} too well? Could you {y} to fix it?"),
            (_, 11) => format!(
                "Use {} as a real test case. What could you learn if you {y}?",
                a.name
            ),
            (_, 12) => format!("Could a beginner learn to {y} just by trying to {x}?"),
            (_, 13) => format!(
                "Someone can {x} only once. What would persuade them to let you {y} instead?"
            ),
            (_, 14) => format!(
                "Turn {} into a scarce resource. What must you spend to {x}?",
                b.name
            ),
            (_, 15) => format!(
                "What would a specialist in {} notice first about {}?",
                a.name, b.name
            ),
            (_, 16) => format!(
                "One person can {x}, another can {y}. What must pass between them without words?"
            ),
            (_, 17) => {
                format!("What if you could undo the decision to {x}, but only if you {y} first?")
            }
            (_, 18) => {
                format!("How could you {x} today to make it easier for a stranger to {y} tomorrow?")
            }
            (_, 19) => format!(
                "Hide both names. What unmistakable behavior of {} could change the rules of {}?",
                a.name, b.name
            ),
            ("game", 0) => format!("You get one chance to {x}. Could that help you {y}?"),
            ("game", 1) => format!("You {x}. Your rival gets to {y}. Fair trade?"),
            ("game", 2) => format!("What if you had to {y} before you could {x}?"),
            ("game", 3) => format!("Can you {x} while everyone else tries to {y}?"),
            ("game", _) => format!("What if trying to {y} made it harder to {x}?"),
            ("firmware", 0) => {
                format!("What would a device need to detect to help you {x} and {y}?")
            }
            ("service", 0) => format!(
                "You can {x}, but you need to {y}. What could you lend out overnight, and what would guarantee its return?"
            ),
            ("service", 1) => format!(
                "Each time you {x}, you leave a trace. What pattern should the service notice before it helps you {y}?"
            ),
            ("service", 2) => format!(
                "To {x}, you have to keep something hidden. What signal could travel privately between two people to help you {y}?"
            ),
            ("service", 3) => format!(
                "You get paid to {x} every Friday. What could run unattended all week so you can {y} instead?"
            ),
            ("service", 4) => format!(
                "You forgot to {x}. What would catch the mistake while you still have time to {y}?"
            ),
            ("app" | "tool", 0) => format!(
                "You have ten minutes to {x}. What could you open, change and take away that would let you {y}?"
            ),
            ("app" | "tool", 1) => {
                format!("Open a file you use to {x}. What pattern in it could teach you to {y}?")
            }
            ("app" | "tool", 2) => format!(
                "You already know how to {x}. Can you turn your last decision into a shortcut that helps you {y}?"
            ),
            ("app" | "tool", 3) => format!(
                "Imagine a mistake you make when you {x}. Could a preview of the consequences help you {y}?"
            ),
            ("app" | "tool", 4) => {
                format!("You want to {y}. How could you compare two ways to {x} before committing?")
            }
            (_, 0) => format!("Could a trick that helps you {x} also help you {y}?"),
            (_, 1) => format!("Someone needs to {y}. What if the first step is to {x}?"),
            (_, 2) => format!(
                "One person wants to {x}. Another wants to {y}. Where do they need each other?"
            ),
            (_, 3) => {
                format!("What would you measure to {x}? Could the same numbers help you {y}?")
            }
            _ => format!("How could you {y} without losing the chance to {x}?"),
        };
        let question = match rest.first() {
            Some(c) => format!("{question} One more twist. Could you also {}?", c.angle),
            None => question,
        };
        match self.modifier() {
            Some(m) => format!("{question} Modifier: {}", m.constraint()),
            None => question,
        }
    }

    /// Shared by the offline brief, local writers, reader and external agents.
    pub fn concept_goal(&self) -> String {
        let form = label(self);
        let goal = match (self.kind.as_str(), form) {
            ("game", "retro game") => {
                "Use the original controls and screen limits as a rule of play. Show a move, its cost, the response, how play escalates and how a run ends."
            }
            ("game", _) => {
                "Show a player's goal, a control, a risky move and the response. Explain how the loop changes with mastery and how a round ends."
            }
            ("service", "online service") => {
                "Show the recurring need, who submits what, what the host tracks or does between visits, who gets the result and how a failed delivery is retried. Explain why separate clients cannot do this alone."
            }
            ("service", _) => {
                "Name a real operator and a recurring job worth running on this host. Trace an actual event through state kept between visits to a useful result delivered to a person or another system. Explain why self-hosting helps and what happens after a missed event or restart. Translate fictional subjects into useful behavior unless the request specifically needs fiction."
            }
            ("tool", _) => {
                "Trace a real input through the operator's choice to a usable output. Show where it goes next and how to recover from a bad input."
            }
            ("firmware", _) => {
                "Show the physical input, device response, feedback and recovery when a signal or power disappears. Stay within the board's capabilities."
            }
            _ => {
                "Follow one person's task from the moment of need through an action to a useful result. Show what changes on returning or undoing the action."
            }
        };
        let topic = if self.filter.topic.is_empty() {
            String::new()
        } else {
            format!(" for {}", self.filter.topic.replace(',', " or "))
        };
        let terminal = self.route.id == "blood-cli";
        let kind = if self.kind == "tool" && !terminal {
            "tool"
        } else {
            form
        };
        let mut constraint = String::new();
        if terminal {
            constraint.push_str(if self.kind == "game" {
                " Draw a text grid and show how one typed move changes the next turn."
            } else {
                " Show a local input record, the command and its text output, including an invalid record."
            });
        }
        if self.kind == "game" && self.route.legacy() {
            constraint.push_str(" Show the move using stock controls and visible feedback. Represent speech or complex actions with simple choices. ");
            constraint.push_str(&self.route.limits.join(" "));
        }
        if !self.filter.language.is_empty() {
            constraint.push_str(&format!(" Use {}.", display_name(&self.language)));
        }
        if !self.filter.stack.is_empty() {
            constraint.push_str(&format!(" Keep the {} stack.", self.route.id));
        }
        if let Some(m) = self.modifier() {
            constraint.push_str(&format!(" Modifier: {}", m.constraint()));
        }
        let article = if kind.starts_with(['a', 'e', 'i', 'o', 'u']) {
            "an"
        } else {
            "a"
        };
        let runs = match self.filter.runs.as_str() {
            "local" => " Keep all processing on the owner's devices.",
            "cloud" => " Explain what requires hosting.",
            _ => "",
        };
        format!(
            "Aim for {article} {kind}{topic} on {}.{runs}{constraint} {goal}",
            display_name(&self.platform)
        )
    }

    /// Only ingredients, and how to work them into an idea. Meant for pasting into an assistant.
    fn workshop(&self) -> String {
        let list: Vec<_> = self
            .concepts()
            .iter()
            .map(|c| {
                let page = c.article.replace(' ', "_");
                format!("- {} (https://en.wikipedia.org/wiki/{page})", c.name)
            })
            .collect();
        let what = label(self);
        let spark = self.spark();
        let goal = self.concept_goal();
        format!(
            "# {}{}\n\n{}\n\n{} · {} · {} · {}\n\n## Ingredients\n\n{}\n\n{spark}\n\n{goal}\n\n## Workshop\n\nSkip this if there is a write-up below.\n\n1. Research each concept. Find how it really works, what surprises people, and what they love or put up with.\n2. Pitch at least four different {what}s that need every ingredient. Try a literal meeting, then borrow a distinctive behavior as a rule in another setting. Try reversing cause and effect. Show how each ingredient contributes to one experience. One can supply the world, another the rules, another the stakes.\n3. Argue against each pitch. Check what already exists. Keep the one people would use, play or tell friends about, and fix its worst flaw.\n4. Write it up as one complete {what} with a title, who it is for, how it works from start to finish, what the full version holds, why it lasts and the biggest open question. Stop at the concept. Do not implement it.\n\nYou'll know the idea works when: {}\n\n## Before you build\n\n{} on {} using {}. This catalog match does not establish a successful build or device test.\n\nRequirements: {}\n\nLimits: {}\n\nPlatform test: {}\n\nSources to recheck:\n\n{}\n\nSeed {} / index {} / {}\n",
            self.title,
            if self.shiny { " [Shiny]" } else { "" },
            self.premise,
            display_name(&self.tone),
            display_name(&self.kind),
            display_name(&self.platform),
            display_name(&self.language),
            list.join("\n"),
            self.test,
            self.route.id,
            display_name(&self.platform),
            display_name(&self.language),
            self.route.requires.join(" "),
            self.route.limits.join(" "),
            self.route.test,
            self.route.sources.join("\n\n"),
            self.seed,
            self.index,
            self.id
        )
    }
    /// A short card gets a short brief. Working out the details is the reader's job.
    fn brief(&self, concept: &str, limit: Option<&str>) -> String {
        let limit = limit.map_or_else(String::new, |l| format!("\n\nLimit: {l}"));
        format!(
            "# {}{}\n\n{concept}{limit}\n\nAt its core: {}\n\n{} · {} · {} · {}\n\n## Start here\n\n{}\n\nYou'll know it works when: {}\n\n## Stack\n\n{} on {} using {}. {}\n\nRequirements: {}\n\nLimits: {}\n\nPlatform test: {}\n\n## Sources to recheck before building\n\n{}\n\n{}\n\nSeed {} / index {} / {}\n",
            self.title,
            if self.shiny { " [Shiny]" } else { "" },
            self.lens,
            display_name(&self.tone),
            display_name(&self.kind),
            display_name(&self.platform),
            display_name(&self.language),
            self.slice,
            self.test,
            display_name(&self.language),
            display_name(&self.platform),
            self.route.id,
            self.route.capabilities.join(", "),
            self.route.requires.join(" "),
            self.route.limits.join(" "),
            self.route.test,
            self.route.sources.join("\n\n"),
            self.start,
            self.seed,
            self.index,
            self.id
        )
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.deck()?.at(self.index) != *self {
            return Err(UNLIKE.into());
        }
        Ok(())
    }
    /// The deck this card says it came from.
    fn deck(&self) -> Result<Deck, String> {
        let seed = u64::from_str_radix(&self.seed, 16).map_err(|_| "Invalid seed")?;
        Deck::for_catalog(self.filter.clone(), seed, &self.catalog)
    }
}

/// Check many cards at once. Dealing the deck again is nearly all of the work, so cards from
/// the same one share it, and the decks are split between threads. On failure this returns the
/// place of the first bad card.
pub fn check_all<'a>(cards: impl IntoIterator<Item = &'a Card>) -> Result<(), (usize, String)> {
    let mut hands = BTreeMap::<_, Vec<(usize, &Card)>>::new();
    for (n, card) in cards.into_iter().enumerate() {
        let filter = serde_json::to_string(&card.filter).unwrap_or_default();
        hands
            .entry((&card.seed, &card.catalog, filter))
            .or_default()
            .push((n, card));
    }
    let hands: Vec<_> = hands.into_values().collect();
    let check = |hand: &[(usize, &Card)]| -> Option<(usize, String)> {
        let (first, card) = hand[0];
        let deck = match card.deck() {
            Ok(deck) => deck,
            Err(e) => return Some((first, e)),
        };
        let bad = hand.iter().find(|(_, card)| deck.at(card.index) != **card);
        bad.map(|(n, _)| (*n, UNLIKE.to_owned()))
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        let mut worst: Option<(usize, String)> = None;
        while let Some(hand) = hands.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let bad = check(hand);
            worst = worst.into_iter().chain(bad).min();
        }
        worst
    };
    let bad = if hands.len() < 2 {
        work()
    } else {
        std::thread::scope(|scope| {
            let hired: Vec<_> = (0..threads.min(hands.len()))
                .map(|_| scope.spawn(work))
                .collect();
            hired
                .into_iter()
                .filter_map(|h| h.join().expect("a card check never panics"))
                .min()
        })
    };
    bad.map_or(Ok(()), Err)
}
const UNLIKE: &str = "Card differs from its receipt or needs its original catalog";

// SplitMix64 with rejection sampling. No dependency on platform pointer width.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^ (x >> 31)
    }
    fn pick(&mut self, n: usize) -> usize {
        let n = n as u64;
        loop {
            let x = self.next();
            if x >= n.wrapping_neg() % n {
                return (x % n) as usize;
            }
        }
    }
    fn shuffle<T>(&mut self, a: &mut [T]) {
        for i in (1..a.len()).rev() {
            a.swap(i, self.pick(i + 1))
        }
    }
}
const STARTS: [&str; 5] = ["name", "language", "platform", "stack", "constraint"];
type Pair = (&'static Idea, &'static Route);
pub struct Deck {
    pool: Vec<Pair>,
    order: Vec<&'static Idea>,
    filter: Filter,
    seed: u64,
    key: u64,
    composed: bool,
    weave: Option<weave::Schedule>,
    mash: Option<mash::Schedule>,
    seeds: Option<seed::Schedule>,
    receipt: u64,
    engine: &'static str,
    catalog: &'static Catalog,
}
impl Deck {
    pub fn new(filter: Filter, seed: u64) -> Result<Self, String> {
        let typed = matches!(filter.die.as_str(), "d6" | "d20");
        if filter.admits_blood_route() {
            let digest = if typed {
                &DICE_BLOOD.digest
            } else {
                &SEEDED_BLOOD.digest
            };
            return Self::for_catalog(filter, seed, digest);
        }
        if typed {
            Self::from_sources(filter, seed, [&DICE, &DICE_CONSOLES, &DICE_GO])
        } else {
            Self::from_sources(filter, seed, [&SEEDED, &SEEDED_CONSOLES, &SEEDED_GO])
        }
    }

    /// Repeat a pre-expansion deal when only the seed and filter are known.
    /// Saved cards and batches select their own edition from their catalog digest.
    pub fn edition_three(filter: Filter, seed: u64) -> Result<Self, String> {
        Self::from_sources(filter, seed, [&THIRD, &THIRD_CONSOLES, &THIRD_GO])
    }

    /// Replay edition 5 exactly, including its historical optional third concept
    /// for explicit d6/d20 filters. New explicit dice use the distinct dice catalog.
    pub fn edition_five(filter: Filter, seed: u64) -> Result<Self, String> {
        if filter.admits_blood_route() {
            return Self::for_catalog(filter, seed, &SEEDED_BLOOD.digest);
        }
        Self::from_sources(filter, seed, [&SEEDED, &SEEDED_CONSOLES, &SEEDED_GO])
    }

    pub fn edition_four(filter: Filter, seed: u64) -> Result<Self, String> {
        if filter.admits_blood_route() {
            return Self::for_catalog(filter, seed, &FOURTH_BLOOD.digest);
        }
        Self::from_sources(filter, seed, [&FOURTH, &FOURTH_CONSOLES, &FOURTH_GO])
    }

    fn from_sources(
        filter: Filter,
        seed: u64,
        [base, consoles, go]: [&LazyLock<Catalog>; 3],
    ) -> Result<Self, String> {
        let catalog = if filter.requests_consoles() {
            consoles
        } else if (filter.language == "go" && filter.kind == "app") || filter.stack == "go-fyne" {
            go
        } else {
            base
        };
        Self::for_catalog(filter, seed, &catalog.digest)
    }

    pub(crate) fn for_catalog(filter: Filter, seed: u64, digest: &str) -> Result<Self, String> {
        let console = filter.requests_consoles();
        let (catalog, engine) = edition(console, digest).ok_or("Unknown catalog revision")?;
        filter.check()?;
        if is_dice(catalog) && !matches!(filter.die.as_str(), "d6" | "d20") {
            return Err("Dice catalog requires d6 or d20".into());
        }
        let blood = is_edition(catalog, &DICE_BLOOD)
            || is_edition(catalog, &SEEDED_BLOOD)
            || is_edition(catalog, &FOURTH_BLOOD);
        let pair = if filter.pair.is_empty() {
            None
        } else {
            if !is_seeded(catalog) || is_third(catalog) || is_fourth(catalog) {
                return Err("Pinned pairs require deck edition 5".into());
            }
            Some(seed::pair(&filter.pair)?)
        };
        let pinned_tone = pair.map(|p| {
            ["grounded", "twisted", "wild"][p.iter().filter(|&&i| seed::CONCEPTS[i].odd).count()]
        });
        if blood && !filter.admits_blood_route() {
            return Err("Blood catalog requires an explicit compatible Blood route".into());
        }
        if !filter.start.is_empty() && !STARTS.contains(&filter.start.as_str()) {
            return Err("Start with name, language, platform, stack or constraint".into());
        }
        if !expanded(catalog) && (!filter.favorites.is_empty() || !filter.exclude.is_empty()) {
            return Err("Category preferences require the new catalog".into());
        }
        let mashed = is_mashed(catalog) || is_seeded(catalog);
        if !mashed && !(filter.topic.is_empty() && filter.runs.is_empty()) {
            return Err("Topics require the current catalog".into());
        }
        let current_routes = has_products(catalog);
        let mut pool = vec![];
        for r in routes()
            .iter()
            .filter(|r| {
                (console || r.id != "unity-console")
                    && (r.id != "go-fyne"
                        || is_edition(catalog, &DICE_GO)
                        || is_edition(catalog, &SEEDED_GO)
                        || is_edition(catalog, &FOURTH_GO)
                        || is_edition(catalog, &THIRD_GO))
                    && (r.id != "blood-cli" || blood)
                    && filter.matches(r)
            })
            .filter(|r| {
                current_routes
                    || !r.legacy()
                    || matches!(
                        r.id.as_str(),
                        "c64-cc65" | "amiga-ace" | "classic-mac-retro68" | "fixed-form-fortran"
                    )
            })
        {
            for i in catalog.ideas.iter().filter(|i| {
                pinned_tone.is_none_or(|t| t == i.tone)
                    && allows(&filter.tone, &i.tone)
                    && allows(&filter.family, &i.family)
                    && !values(&filter.exclude).any(|e| e == i.family)
                    && (mashed
                        || filter.scope.is_empty()
                        || (filter.scope == "complex") == COMPLEX.contains(i.id.as_str()))
                    && i.fits(r)
                    && (!mashed || mash::serves(i, &r.targets, &filter))
            }) {
                if i.kinds()
                    .iter()
                    .any(|k| allows(&filter.kind, k) && r.kinds.iter().any(|s| s == k))
                {
                    pool.push((i, r))
                }
            }
        }
        if pool.is_empty() && !filter.exclude.is_empty() {
            return Err("No documented route with these filters and exclusions. Change the target or restore categories in Settings > Rolls.".into());
        }
        if pool.is_empty() {
            return Err(format!(
                "No documented complete route for {filter:?}. Check the target intersection, language and capabilities with ideate routes."
            ));
        }
        // Preserve the shuffle across copy edits, but bind card IDs to the exact edition.
        let composed = current_routes
            || is_edition(catalog, &STUDY_MIX)
            || is_edition(catalog, &STUDY_MIX_CONSOLES);
        if !composed
            && (!filter.scope.is_empty() || !filter.die.is_empty() || !filter.prefer.is_empty())
        {
            return Err("These controls require the current catalog".into());
        }
        let make_key = |digest: &str, version: &str, filter: &Filter| {
            let hash =
                Sha256::digest(serde_json::to_vec(&(seed, &filter, digest, version)).unwrap());
            u64::from_le_bytes(hash[..8].try_into().unwrap())
        };
        let base = Filter {
            die: String::new(),
            prefer: String::new(),
            favorites: String::new(),
            exclude: String::new(),
            ..filter.clone()
        };
        let key = make_key(&ORIGINAL.digest, ORIGINAL_VERSION, &base);
        let order = if matches!(
            engine,
            DICE_ENGINE_VERSION | ENGINE_VERSION | MASH_VERSION | WOVEN_VERSION | MIX_VERSION
        ) {
            let mut plan = deal::plan(&pool, key);
            if !filter.favorites.is_empty() {
                deal::prioritize(&mut plan, &pool, &filter.favorites);
            }
            plan
        } else {
            vec![]
        };
        let receipt = if filter.scope.is_empty() {
            make_key(&catalog.digest, engine, &filter)
        } else {
            make_key(
                &format!(
                    "{}{:x}",
                    catalog.digest,
                    Sha256::digest(SCOPE.replace("\r\n", "\n").trim_end().as_bytes())
                ),
                engine,
                &filter,
            )
        };
        let weave = is_woven(catalog).then(|| weave::Schedule::new(&order, key));
        let seeds = is_seeded(catalog).then(|| {
            seed::Schedule::new(
                &order,
                key,
                if is_third(catalog) {
                    seed::THIRD_LEN
                } else if is_fourth(catalog) {
                    seed::FOURTH_LEN
                } else {
                    seed::CONCEPTS.len()
                },
                pair,
            )
        });
        let mash = is_mashed(catalog).then(|| mash::Schedule::new(&order, &pool, &filter, key));
        Ok(Self {
            mash,
            seeds,
            catalog,
            weave,
            order,
            receipt,
            composed,
            engine,
            pool,
            filter,
            seed,
            key,
        })
    }
    pub fn shiny(&self, index: u64) -> bool {
        Rng(self.key ^ 0x52e5615c892321f3 ^ Rng(index).next()).pick(12000) == 0
    }
    pub fn at(&self, index: u64) -> Card {
        self.deal(index).0
    }

    fn deal(&self, index: u64) -> (Card, &'static Idea) {
        let mut rng = Rng(self.key ^ Rng(index / 10).next());
        let mut tones = [
            "grounded", "grounded", "grounded", "twisted", "twisted", "twisted", "twisted",
            "twisted", "wild", "wild",
        ];
        rng.shuffle(&mut tones);
        let mut starts = STARTS;
        rng.shuffle(&mut starts);
        let mut used = BTreeSet::new();
        let mut visits = BTreeMap::<&str, u64>::new();
        let mut families = BTreeSet::new();
        let mut last = None;
        let mut retro_slot = rng.pick(10);
        let mut block = self.pool.as_slice();
        let mut selected;
        let mut remaining = BTreeSet::new();
        if !self.order.is_empty() {
            let len = self.order.len();
            let offset = ((index / 10 * 10) % len as u64) as usize;
            if len >= 10 && offset + 10 > len {
                remaining.extend(self.order[offset..].iter().map(|i| i.id.as_str()));
            }
            let ids: BTreeSet<_> = (0..10.min(len))
                .map(|n| self.order[(offset + n) % len].id.as_str())
                .collect();
            selected = self
                .pool
                .iter()
                .copied()
                .filter(|(i, _)| ids.contains(i.id.as_str()))
                .collect::<Vec<_>>();
            // Reserve one eligible concept so a modern pick cannot consume the retro slot.
            if let Some((idea, _)) = selected.iter().find(|(_, r)| r.legacy()) {
                if let Some(slot) = tones.iter().position(|&t| t == idea.tone) {
                    tones.swap(slot, retro_slot);
                }
                let reserved = idea.id.as_str();
                // A second retro-capable concept must use its modern route when
                // possible. A filter that allows only retro hardware still wins.
                let modern: BTreeSet<_> = selected
                    .iter()
                    .filter(|(_, r)| !r.legacy())
                    .map(|(i, _)| i.id.as_str())
                    .collect();
                selected.retain(|(i, r)| {
                    if i.id == reserved {
                        r.legacy()
                    } else {
                        !r.legacy() || !modern.contains(i.id.as_str())
                    }
                });
            } else {
                retro_slot = 10;
            }
            block = &selected;
        }
        for pos in 0..=(index % 10) as usize {
            let mut pairs: Vec<_> = block
                .iter()
                .copied()
                .filter(|(i, _)| !used.contains(i.id.as_str()))
                .collect();
            if pairs.is_empty() {
                pairs.extend_from_slice(block);
                used.clear()
            }
            // Finish a partial filtered pass before taking any repeats.
            if pos < remaining.len() {
                pairs.retain(|(i, _)| remaining.contains(i.id.as_str()));
            }
            if !self.order.is_empty()
                && pairs.iter().any(|(_, r)| r.legacy() == (pos == retro_slot))
            {
                pairs.retain(|(_, r)| r.legacy() == (pos == retro_slot));
            }
            if pairs.iter().any(|(i, _)| i.tone == tones[pos]) {
                pairs.retain(|(i, _)| i.tone == tones[pos])
            }
            let retro = retro_slot == pos;
            if pairs.iter().any(|(_, r)| r.legacy() == retro) {
                pairs.retain(|(_, r)| r.legacy() == retro)
            }
            if pairs.iter().any(|(i, _)| Some(i.family.as_str()) != last) {
                pairs.retain(|(i, _)| Some(i.family.as_str()) != last);
            }
            if rng.pick(3) != 0
                && pairs
                    .iter()
                    .any(|(i, _)| !families.contains(i.family.as_str()))
            {
                pairs.retain(|(i, _)| !families.contains(i.family.as_str()));
            }
            let f = &self.filter;
            let start = if f.start.is_empty() {
                starts[pos % 5]
            } else {
                &f.start
            };
            let keys = |i: &'static Idea, r: &'static Route| -> Vec<&'static str> {
                match start {
                    "language" => r
                        .languages
                        .iter()
                        .filter(|l| allows(&f.language, l))
                        .map(String::as_str)
                        .collect(),
                    "platform" => r
                        .targets
                        .iter()
                        .filter(|p| allows(&f.platform, p))
                        .map(String::as_str)
                        .collect(),
                    "stack" => vec![&r.id],
                    "constraint" if self.catalog.by_id.contains_key(&i.id) => self.catalog.by_id
                        [&i.id]
                        .iter()
                        .map(|&idx| self.catalog.rules[idx].id.as_str())
                        .collect(),
                    _ => vec![&i.id],
                }
            };
            let options: Vec<_> = pairs
                .iter()
                .flat_map(|&(i, r)| keys(i, r))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            let mut first = options[rng.pick(options.len())];
            // An independent one-in-six redraw gives a preferred option up to
            // 20 percent more weight without changing any hard constraints.
            if !f.prefer.is_empty() {
                let preferred = |key: &str| {
                    pairs
                        .iter()
                        .any(|&(i, r)| allows(&f.prefer, &i.family) && keys(i, r).contains(&key))
                };
                let mut bias =
                    Rng(self.key ^ Rng(index / 10 * 10 + pos as u64).next() ^ 0x62696173);
                if !preferred(first) && bias.pick(6) == 0 {
                    first = options[bias.pick(options.len())];
                }
            }
            pairs.retain(|&(i, r)| keys(i, r).contains(&first));
            let (i, r) = pairs[rng.pick(pairs.len())];
            used.insert(i.id.as_str());
            *visits.entry(i.id.as_str()).or_default() += 1;
            families.insert(i.family.as_str());
            last = Some(i.family.as_str());
            if pos != (index % 10) as usize {
                continue;
            }
            let kind = i
                .kinds()
                .iter()
                .find(|k| allows(&f.kind, k) && r.kinds.iter().any(|s| s == **k))
                .unwrap();
            let languages: Vec<_> = r
                .languages
                .iter()
                .filter(|l| allows(&f.language, l))
                .collect();
            let mut language = if start == "language" {
                first.to_string()
            } else {
                languages[rng.pick(languages.len())].clone()
            };
            let mut platform = if !f.platform.is_empty() {
                f.platform.clone()
            } else if start == "platform" {
                first.to_string()
            } else {
                r.targets[rng.pick(r.targets.len())].clone()
            };
            let mut r = r;
            if self.engine != ORIGINAL_VERSION
                && f.platform.is_empty()
                && matches!(*kind, "game" | "app" | "tool")
            {
                // A separate stream keeps platform preferences independent of the twist.
                let mut breadth = Rng(self.key ^ Rng(index).next() ^ 0x74617267657473);
                let group = match platform.as_str() {
                    "ios" | "android" => "ios,android",
                    "macos" | "windows" | "linux" => "macos,windows,linux",
                    _ => "",
                };
                if !group.is_empty() && breadth.pick(10) < 9 {
                    let covers = |route: &Route| {
                        values(group).all(|target| route.targets.iter().any(|p| p == target))
                    };
                    // Pairs already satisfy the filter and the chosen starting field.
                    if !covers(r) {
                        let alternatives: Vec<_> = pairs
                            .iter()
                            .filter_map(|&(idea, route)| {
                                (idea.id == i.id
                                    && route.kinds.iter().any(|k| k == *kind)
                                    && covers(route))
                                .then_some(route)
                            })
                            .collect();
                        if !alternatives.is_empty() {
                            r = alternatives[breadth.pick(alternatives.len())];
                            if !r.languages.contains(&language) {
                                let choices: Vec<_> = r
                                    .languages
                                    .iter()
                                    .filter(|l| allows(&f.language, l))
                                    .collect();
                                language = choices[breadth.pick(choices.len())].clone();
                            }
                        }
                    }
                    if covers(r) {
                        platform = group.into();
                    }
                }
            }
            let rules = self.catalog.by_id.get(&i.id).map_or(&[][..], Vec::as_slice);
            let draw_extra = if start == "constraint" {
                false
            } else if f.die.is_empty() {
                rng.pick(2) == 0
            } else {
                face(self.seed, index, f.die == "d20") > 4
            };
            let variant = if start == "constraint" {
                rules
                    .iter()
                    .map(|&idx| &self.catalog.rules[idx])
                    .find(|v| v.id == first)
            } else if draw_extra && !rules.is_empty() {
                Some(&self.catalog.rules[rules[rng.pick(rules.len())]])
            } else {
                None
            };
            let mut premise = i.premise.clone();
            let mut test = i.test.clone();
            if let Some(v) = variant {
                let (rule, check) = v.for_idea(&i.id);
                premise.push_str(&format!(" {rule}"));
                test.push_str(&format!(" Then test the variation. {check}"));
            }
            let mut card = Card {
                product: String::new(),
                id: format!("{:016x}-{index}", self.receipt),
                seed: format!("{:016x}", self.seed),
                index,
                engine: self.engine.into(),
                catalog: self.catalog.digest.clone(),
                filter: f.clone(),
                idea: i.id.clone(),
                variation: variant.map(|v| v.id.clone()).unwrap_or_default(),
                title: i.title.clone(),
                lens: i.lens.clone(),
                premise,
                user: i.user.clone(),
                why: i.why.clone(),
                slice: i.slice.clone(),
                test,
                family: i.family.clone(),
                tone: i.tone.clone(),
                kind: kind.to_string(),
                language,
                route: r.for_targets(&platform),
                platform,
                start: format!("Started with {start} · {first}"),
                shiny: self.shiny(index),
            };
            // A short deck repeats places within one hand of ten.
            let len = self.order.len().max(1) as u64;
            let visit = if len < 10 {
                index / 10 * 10u64.div_ceil(len) + visits[i.id.as_str()] - 1
            } else {
                index / len
            };
            let extra = start == "constraint" || face(self.seed, index, f.die == "d20") > 4;
            if let Some(schedule) = &self.seeds {
                if self.engine == DICE_ENGINE_VERSION {
                    // New dice semantics: exactly two primaries, including explicit
                    // pairs and constraint-first deals. D20 adds one typed constraint.
                    schedule.compose(&mut card, f, visit, false);
                    card.variation.clear();
                    card.slice = "Develop the complete experience from first decision to ending: repeated choices, consequences, progression and a reason to return.".into();
                    card.test = "Remove either primary ingredient; the full loop should change. Test a successful and a failing sequence, not just a first scene.".into();
                    if f.die == "d20" {
                        let m =
                            Modifier::from_face(face(self.seed, index, true)).expect("d20 face");
                        card.variation = m.id().into();
                        card.premise
                            .push_str(&format!(" Modifier: {}", m.constraint()));
                        card.test.push_str(
                            " Compare the same full loop with and without the typed modifier.",
                        );
                        if start == "constraint" {
                            card.start = format!("Started with modifier · {}", m.constraint());
                        }
                    }
                } else {
                    // Historical replay semantics, untouched.
                    let extra = f.start == "constraint"
                        || face(self.seed, index, f.die == "d20")
                            > if f.die == "d20" { 12 } else { 5 };
                    schedule.compose(&mut card, f, visit, extra);
                }
                return (card, i);
            }
            if let Some(schedule) = &self.mash {
                schedule.compose(&mut card, f, visit, start, extra);
                return (card, i);
            }
            if let Some(schedule) = &self.weave {
                schedule.compose(&mut card, visit, start, extra);
            } else if self.composed {
                mix::compose(
                    &mut card,
                    &self.order,
                    self.key,
                    self.seed,
                    start,
                    expanded(self.catalog),
                );
            }
            if has_products(self.catalog) && card.product.is_empty() {
                let key = if card.idea.starts_with("mix-") {
                    let index = card.idea.rsplit('-').nth(1).expect("mechanic key");
                    format!("mix-{}-{index}", card.family)
                } else {
                    card.idea.clone()
                };
                card.product = EXPERIENCES[&key].clone();
            }
            return (card, i);
        }
        unreachable!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_dice_keep_two_concepts_and_legacy_self_consistency() {
        for die in ["d6", "d20"] {
            for start in ["", "constraint"] {
                for pair in ["", "origami,lighthouse-keepers"] {
                    let filter = Filter {
                        die: die.into(),
                        start: start.into(),
                        pair: pair.into(),
                        kind: "game".into(),
                        family: "grid".into(),
                        platform: "c64".into(),
                        ..Default::default()
                    };
                    let historical = Deck::for_catalog(filter.clone(), 42, &SEEDED.digest).unwrap();
                    let old = historical.at(0);
                    // Self-consistency only, not a pre-change executable golden.
                    let old_bytes = serde_json::to_vec(&old).unwrap();
                    let deck = Deck::new(filter.clone(), 42).unwrap();
                    for index in 0..12 {
                        let card = deck.at(index);
                        assert_eq!(card.engine, DICE_ENGINE_VERSION);
                        assert_ne!(card.catalog, old.catalog);
                        assert_eq!(card.concepts().len(), 2);
                        assert_eq!(card.modifier().is_some(), die == "d20");
                        assert_eq!(card.variation.is_empty(), die == "d6");
                        assert_eq!(card, Deck::new(filter.clone(), 42).unwrap().at(index));
                        assert!(card.validate().is_ok());
                        if let Some(m) = card.modifier() {
                            assert!(card.premise.contains(m.constraint()));
                            assert!(card.markdown().contains(m.constraint()));
                            assert!(card.angle(7).contains(m.constraint()));
                        }
                    }
                    assert_eq!(old_bytes, serde_json::to_vec(&historical.at(0)).unwrap());
                    assert!(old.validate().is_ok());
                }
            }
        }
    }

    #[test]
    fn blood_route_is_explicit_and_receipt_bound() {
        let route = routes().iter().find(|r| r.id == "blood-cli").unwrap();
        assert!(!Filter::default().matches(route));
        assert!(
            Filter {
                language: "blood".into(),
                ..Default::default()
            }
            .matches(route)
        );
        for (kind, family) in [("tool", "data"), ("game", "grid")] {
            let filter = Filter {
                language: "blood".into(),
                kind: kind.into(),
                family: family.into(),
                platform: "windows,macos,linux".into(),
                runs: "local".into(),
                ..Default::default()
            };
            let deck = Deck::new(filter.clone(), 42).unwrap();
            assert_eq!(deck.catalog.digest, SEEDED_BLOOD.digest);
            assert_ne!(deck.catalog.digest, SEEDED.digest);
            assert!(Deck::for_catalog(filter.clone(), 42, &SEEDED.digest).is_err());
            assert!(Deck::edition_three(filter.clone(), 42).is_err());
            for index in 0..12 {
                let card = deck.at(index);
                assert_eq!(card.language, "blood");
                assert_eq!(card.route.id, "blood-cli");
                assert!(
                    card.premise.contains("terminal") && card.concept_goal().contains("terminal")
                );
                card.validate().unwrap();
                assert_eq!(card, Deck::new(filter.clone(), 42).unwrap().at(index));
            }
        }
        let stack = Filter {
            stack: "blood-cli".into(),
            ..Default::default()
        };
        assert_eq!(Deck::new(stack, 7).unwrap().at(0).language, "blood");
        for filter in [
            Filter {
                platform: "ios".into(),
                ..Default::default()
            },
            Filter {
                kind: "app".into(),
                ..Default::default()
            },
            Filter {
                runs: "cloud".into(),
                ..Default::default()
            },
            Filter {
                era: "retro".into(),
                ..Default::default()
            },
            Filter {
                capability: "native-gui".into(),
                ..Default::default()
            },
        ] {
            assert!(
                Deck::new(
                    Filter {
                        language: "blood".into(),
                        ..filter
                    },
                    42
                )
                .is_err()
            );
        }

        // An archived multi-language filter could already include an unknown
        // language alongside a working one. Replay it on its original edition.
        let mixed = Filter {
            language: "blood,go".into(),
            kind: "tool".into(),
            ..Default::default()
        };
        let old = Deck::for_catalog(mixed.clone(), 42, &SEEDED.digest).unwrap();
        let archived_card = old.at(0);
        assert_eq!(archived_card.language, "go");
        archived_card.validate().unwrap();
        assert!(
            archived_card
                .ways()
                .iter()
                .all(|(r, _)| r.id != "blood-cli")
        );
        let new = Deck::new(mixed, 42).unwrap();
        assert_eq!(new.catalog.digest, SEEDED_BLOOD.digest);
        assert!(new.pool.iter().any(|(_, r)| r.id == "blood-cli"));
        assert!(Deck::for_catalog(Filter::default(), 42, &SEEDED_BLOOD.digest).is_err());
        let default = Deck::new(Filter::default(), 42).unwrap();
        assert_eq!(default.catalog.digest, SEEDED.digest);
        assert!(default.pool.iter().all(|(_, r)| r.id != "blood-cli"));
    }

    #[test]
    fn blood_does_not_offer_terminal_replacements_for_nonterminal_game_families() {
        let blood = routes().iter().find(|r| r.id == "blood-cli").unwrap();
        for family in ["arcade", "spatial", "narrative"] {
            let filter = Filter {
                language: "blood".into(),
                kind: "game".into(),
                family: family.into(),
                platform: "linux".into(),
                ..Default::default()
            };
            assert!(!filter.matches(blood));
            assert!(Deck::new(filter, 42).is_err());
        }
        let mixed_arcade = Filter {
            language: "blood,rust".into(),
            kind: "game".into(),
            family: "arcade".into(),
            platform: "linux".into(),
            ..Default::default()
        };
        let old = Deck::for_catalog(mixed_arcade.clone(), 42, &SEEDED.digest).unwrap();
        let current = Deck::new(mixed_arcade, 42).unwrap();
        assert_eq!(current.catalog.digest, SEEDED.digest);
        assert_eq!(old.at(0), current.at(0));
        assert!(
            current
                .at(0)
                .ways()
                .iter()
                .all(|(r, _)| r.id != "blood-cli")
        );

        let mixed = Filter {
            language: "blood,rust".into(),
            kind: "game".into(),
            family: "grid,arcade".into(),
            platform: "linux".into(),
            ..Default::default()
        };
        let deck = Deck::new(mixed, 42).unwrap();
        assert_eq!(deck.catalog.digest, SEEDED_BLOOD.digest);
        assert!(deck.pool.iter().any(|(_, r)| r.id == "blood-cli"));
        let card = (0..256)
            .map(|index| deck.at(index))
            .find(|card| card.family == "arcade")
            .expect("mixed grid/arcade deck must include an arcade card");
        card.validate().unwrap();
        assert_ne!(card.route.id, "blood-cli");
        assert!(card.ways().iter().all(|(r, _)| r.id != "blood-cli"));
        let saved = serde_json::json!({"build": {"route": "blood-cli"}});
        assert_eq!(card.built(Some(&saved)), card);
        let grid = (0..256)
            .map(|index| deck.at(index))
            .find(|card| card.family == "grid" && card.route.id != "blood-cli")
            .expect("mixed language deck must include a grid card on its alternative route");
        grid.validate().unwrap();
        assert!(grid.ways().iter().any(|(r, _)| r.id == "blood-cli"));
    }

    #[test]
    fn blood_does_not_share_the_console_catalog() {
        let blood = routes().iter().find(|r| r.id == "blood-cli").unwrap();
        let console = routes().iter().find(|r| r.id == "unity-console").unwrap();
        for language in ["", "blood,csharp"] {
            let mixed = Filter {
                stack: "unity-console,blood-cli".into(),
                language: language.into(),
                kind: "game".into(),
                family: "grid".into(),
                platform: "linux".into(),
                ..Default::default()
            };
            assert!(!mixed.matches(blood));
            assert!(!mixed.matches(console));
            assert!(Deck::new(mixed.clone(), 42).is_err());
            let mixed = Filter {
                platform: String::new(),
                ..mixed
            };
            assert!(!mixed.matches(blood));
            assert!(mixed.matches(console));
            let deck = Deck::new(mixed, 42).unwrap();
            assert_eq!(deck.catalog.digest, SEEDED_CONSOLES.digest);
            assert!(deck.pool.iter().all(|(_, route)| route.id != "blood-cli"));
            deck.at(0).validate().unwrap();
        }
        let pure_console = Filter {
            stack: "unity-console".into(),
            language: "csharp".into(),
            kind: "game".into(),
            family: "grid".into(),
            ..Default::default()
        };
        assert!(pure_console.matches(console));
        let deck = Deck::new(pure_console, 42).unwrap();
        assert_eq!(deck.catalog.digest, SEEDED_CONSOLES.digest);
        assert!(
            deck.pool
                .iter()
                .all(|(_, route)| route.id == "unity-console")
        );
        let card = deck.at(0);
        assert_eq!(card.route.id, "unity-console");
        card.validate().unwrap();
    }

    #[test]
    fn archived_receipts_keep_their_shuffle_but_reject_edits() {
        let filter = Filter {
            kind: "game".into(),
            ..Default::default()
        };
        let original = Deck::for_catalog(filter.clone(), 34, &ORIGINAL.digest).unwrap();
        let mut card = original.at(0);
        assert_eq!(card.id, "8ffa3e03e7dc7284-0");
        card.validate().unwrap();
        let revised = Deck::for_catalog(filter, 34, &PREVIOUS.digest)
            .unwrap()
            .at(0);
        revised.validate().unwrap();
        assert_eq!(revised.idea, card.idea);
        assert_ne!(revised.id, card.id);
        card.premise.push('!');
        assert!(card.validate().is_err());
    }

    #[test]
    fn previous_receipts_include_the_console_expansion() {
        let mut card = Deck::for_catalog(Filter::default(), 42, &PREVIOUS.digest)
            .unwrap()
            .at(0);
        assert_eq!(card.id, "b51feb650d33489c-0");
        assert_eq!(card.idea, "names-as-given");
        card.validate().unwrap();
        card.engine = MIX_VERSION.into();
        assert!(card.validate().is_err());
        let filter = Filter {
            platform: "switch".into(),
            ..Default::default()
        };
        Deck::for_catalog(filter, 42, &PREVIOUS_CONSOLES.digest)
            .unwrap()
            .at(0)
            .validate()
            .unwrap();
    }

    #[test]
    fn a_finished_idea_can_trade_its_tools_within_the_filter() {
        let deal = |language: &str, stack: &str| {
            let filter = Filter {
                family: "grid".into(),
                kind: "game".into(),
                platform: "windows,macos,linux".into(),
                language: language.into(),
                stack: stack.into(),
                era: "modern".into(),
                ..Default::default()
            };
            Deck::new(filter, 3).unwrap().at(0)
        };
        let card = deal("", "");
        let ways = card.ways();
        assert_eq!(ways[0].0.id, card.route.id);
        let ids: BTreeSet<_> = ways.iter().map(|(r, _)| r.id.as_str()).collect();
        assert_eq!(ids.len(), ways.len(), "nothing is offered twice");
        assert!(ids.contains("godot-4-gdscript") && !ids.contains("phaser"));
        let rust = deal("rust", "");
        assert!(rust.ways().iter().all(|(_, language)| *language == "rust"));
        assert_eq!(deal("", "love2d").ways().len(), 1);

        let saved = serde_json::json!({"build":{"route":"godot-4-gdscript"}});
        let built = card.built(Some(&saved));
        assert_eq!((built.language.as_str(), &built.id), ("gdscript", &card.id));
        // Notes from elsewhere cannot name something the filter ruled out.
        assert_eq!(rust.built(Some(&saved)), rust);
        assert_eq!(card.built(None), card);
    }
    #[test]
    fn full_pass_before_repeats() {
        for kind in ["", "game", "app", "firmware", "service", "tool"] {
            let deck = Deck::new(
                Filter {
                    kind: kind.into(),
                    ..Default::default()
                },
                731,
            )
            .unwrap();
            let n = deck.order.len();
            let cards: Vec<_> = (0..n).map(|i| deck.at(i as u64)).collect();
            assert_eq!(
                cards.iter().map(|c| &c.idea).collect::<BTreeSet<_>>().len(),
                n,
                "{kind}"
            );
            if kind.is_empty() {
                assert_eq!(n, 100);
                for ten in cards.chunks(10) {
                    assert_eq!(ten.iter().filter(|c| c.route.legacy()).count(), 1);
                    for (tone, count) in [("grounded", 3), ("twisted", 5), ("wild", 2)] {
                        assert_eq!(ten.iter().filter(|c| c.tone == tone).count(), count);
                    }
                }
            }
        }
    }

    #[test]
    fn concept_and_optional_twist_round_trip() {
        let deck = Deck::new(Filter::default(), 731).unwrap();
        for index in 0..100 {
            let card = deck.at(index);
            let (concept, twist) = card.concept();
            assert!(!concept.is_empty());
            assert_eq!(twist.is_none(), card.variation.is_empty());
            assert_eq!(
                twist.map_or_else(|| concept.to_string(), |v| format!("{concept} {v}")),
                card.premise
            );
            card.validate().unwrap();
        }
    }

    #[test]
    fn console_exports_are_explicit_and_replayable() {
        let normal = Deck::new(Filter::default(), 34).unwrap();
        assert!(
            normal
                .pool
                .iter()
                .all(|(_, route)| route.id != "unity-console")
        );
        for platform in ["switch", "xbox", "playstation", "switch,xbox,playstation"] {
            let card = Deck::new(
                Filter {
                    platform: platform.into(),
                    ..Default::default()
                },
                42,
            )
            .unwrap()
            .at(0);
            assert_eq!(card.platform, platform);
            assert_eq!(card.route.id, "unity-console");
            assert_eq!(card.kind, "game");
            assert!(card.markdown().contains("platform-holder approval"));
            assert_ne!(card.catalog, MASHED.digest.as_str());
            card.validate().unwrap();
        }
    }

    #[test]
    fn go_desktop_app_replays_without_changing_previous_decks() {
        let filter = Filter {
            kind: "app".into(),
            topic: "productivity".into(),
            language: "go".into(),
            platform: "windows,macos,linux".into(),
            ..Default::default()
        };
        let deck = Deck::new(filter.clone(), 42).unwrap();
        for i in 0..5 {
            let c = deck.at(i);
            assert_eq!(c.route.id, "go-fyne");
            assert_eq!(c.kind, "app");
            assert!(c.concept_goal().contains("Go"));
            c.validate().unwrap();
        }
        assert!(Deck::for_catalog(filter, 42, &SEEDED.digest).is_err());
        assert_eq!(
            Deck::new(Filter::default(), 42).unwrap().at(0).catalog,
            SEEDED.digest
        );
    }

    #[test]
    fn target_groups_preserve_starting_choices_and_allow_specialists() {
        let mut mobile = [0usize; 2];
        let mut desktop = [0usize; 2];
        for seed in 0..500 {
            let card = Deck::new(Filter::default(), seed).unwrap().at(0);
            let targets = &card.platform;
            assert!(values(targets).all(|p| card.route.targets.iter().any(|t| t == p)));
            assert!(card.route.languages.contains(&card.language));
            let (start, first) = card.start.split_once(" · ").unwrap();
            match start {
                "Started with platform" => assert!(values(targets).any(|p| p == first)),
                "Started with stack" => assert_eq!(card.route.id, first),
                "Started with language" => assert_eq!(card.language, first),
                _ => {}
            }
            if !matches!(card.kind.as_str(), "app" | "game" | "tool") {
                continue;
            }
            match targets.as_str() {
                "ios,android" => mobile[0] += 1,
                "macos,windows,linux" => desktop[0] += 1,
                "ios" | "android" => mobile[1] += 1,
                "macos" | "windows" | "linux" => desktop[1] += 1,
                _ => {}
            }
        }
        println!("Grouped and single: mobile {mobile:?}, desktop {desktop:?}");
        for counts in [mobile, desktop] {
            assert!(counts[0] > counts[1] && counts[1] > 0);
        }
        for platform in [
            "android",
            "ios",
            "macos",
            "windows",
            "linux",
            "ios,android",
            "linux,windows,macos",
        ] {
            let f = Filter {
                platform: platform.into(),
                kind: "game".into(),
                ..Default::default()
            };
            let deck = Deck::new(f, 78).unwrap();
            for i in 0..10 {
                assert_eq!(deck.at(i).platform, platform);
            }
        }
    }

    #[test]
    fn all_pitches_and_potential_routes() {
        let ids: BTreeSet<_> = WOVEN.ideas.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids.len(), WOVEN.ideas.len());
        assert_eq!(
            CURRENT.ideas.iter().map(|i| &i.id).collect::<BTreeSet<_>>(),
            CURRENT.by_id.keys().collect()
        );
        let mut rules = BTreeSet::new();
        let mut pairings = BTreeSet::new();
        let mut checks = BTreeSet::new();
        for rule in CURRENT.rules.iter() {
            for id in &rule.ideas {
                let (text, check) = rule.for_idea(id);
                assert!(pairings.insert(text), "Repeated twist for {id}");
                assert!(checks.insert(check), "Repeated test for {id}");
            }
            assert!(rules.insert(&rule.id));
            if rule.ideas.len() > 1 {
                assert_eq!(rule.ideas.len(), rule.specific.len(), "{}", rule.id);
                for id in &rule.ideas {
                    let twist = &rule.specific[id];
                    assert!(!twist.rule.trim().is_empty() && !twist.test.trim().is_empty());
                }
            }
            assert!(!rule.ideas.is_empty() && !rule.rule.is_empty() && !rule.test.is_empty());
        }
        let d = Deck::for_catalog(Filter::default(), 42, &WOVEN.digest).unwrap();
        assert_eq!(ids, d.pool.iter().map(|(i, _)| i.id.as_str()).collect());
        let mut count = 0;
        for (i, r) in d.pool {
            let authored = CURRENT.by_id.contains_key(&i.id);
            assert_eq!(authored, !i.test.is_empty() && !i.slice.is_empty());
            assert!(!r.capabilities.iter().any(|t| t == "shared-core"));
            for target in &r.targets {
                if r.legacy() {
                    assert_eq!(i.family, "grid")
                }
                if target == "ios" || target == "ipados" {
                    assert!(
                        r.for_targets(target)
                            .requires
                            .iter()
                            .any(|s| s.contains("Xcode"))
                    )
                }
                if target == "android" {
                    assert!(
                        r.for_targets(target)
                            .requires
                            .iter()
                            .any(|s| s.contains("16 KB"))
                    )
                }
                if target == "web" {
                    assert_ne!(r.id, "godot-4-csharp")
                }
                for lang in &r.languages {
                    let f = Filter {
                        platform: target.clone(),
                        language: lang.clone(),
                        stack: r.id.clone(),
                        ..Default::default()
                    };
                    assert!(f.matches(r));
                    count += 1;
                }
            }
        }
        println!("Enumerated {count} pitch, route, target and language tuples");
    }
    /// Two hundred shinies are expected from each set of filters. Four standard deviations
    /// either side leaves room for luck and none for odds that are really different.
    #[test]
    fn shiny_odds_are_the_same_whatever_is_asked_for() {
        for (seed, kind, platform) in [(3, "", ""), (4, "game", "nes"), (5, "app", "ios,android")] {
            let filter = Filter {
                kind: kind.into(),
                platform: platform.into(),
                ..Default::default()
            };
            let deck = Deck::new(filter, seed).unwrap();
            let hits: Vec<_> = (0..2_400_000).filter(|&i| deck.shiny(i)).collect();
            assert!(
                (144..=256).contains(&hits.len()),
                "{} in {kind}",
                hits.len()
            );
            let early = hits.iter().filter(|&&i| i < 1_200_000).count();
            assert!((60..=140).contains(&early), "{early} in the first half");
            let card = deck.at(hits[0]);
            assert!(card.shiny);
            card.validate().unwrap();
        }
    }

    #[test]
    fn known_stream_and_era() {
        assert_eq!(Rng(0).next(), 0xe220a8397b1dcdaf);
        for seed in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 12] {
            let d = Deck::new(Filter::default(), seed).unwrap();
            for start in [0, 10] {
                assert_eq!(
                    (start..start + 10)
                        .filter(|&i| d.at(i).route.legacy())
                        .count(),
                    1
                );
            }
        }
        for platform in routes()
            .iter()
            .filter(|r| r.legacy() && r.id != "fixed-form-fortran")
            .map(|r| r.targets[0].as_str())
        {
            let f = Filter {
                platform: platform.into(),
                start: "constraint".into(),
                ..Default::default()
            };
            let c = Deck::new(f.clone(), 0).unwrap().at(0);
            assert!(!c.variation.is_empty());
            assert_eq!(c.family, "grid");
            assert!(
                Deck::new(
                    Filter {
                        era: "modern".into(),
                        ..f.clone()
                    },
                    0
                )
                .is_err()
            );
            assert!(
                Deck::new(
                    Filter {
                        family: "spatial".into(),
                        ..f
                    },
                    0
                )
                .is_err()
            );
        }
    }
}
