use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

// Only change when replay semantics change. UI patch releases must preserve
// saved receipts and batch identities.
const ORIGINAL_VERSION: &str = "0.1.0";
const ENGINE_VERSION: &str = "0.1.1";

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
        v.sort_by(|a, b| a.id.cmp(&b.id));
        v
    });
    &DATA
}
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Idea {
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

static CURRENT: LazyLock<Catalog> = LazyLock::new(|| Catalog::load(PACKS[5], PACKS[6]));
// Optional expansions have their own receipts. Regular and archived decks
// must replay exactly as they did before adding restricted console targets.
static WITH_CONSOLES: LazyLock<Catalog> = LazyLock::new(|| {
    let mut catalog = Catalog::load(PACKS[5], PACKS[6]);
    let mut hash = Sha256::new();
    hash.update(&catalog.digest);
    hash.update(CONSOLES.replace("\r\n", "\n").trim_end().as_bytes());
    catalog.digest = format!("{:x}", hash.finalize());
    catalog
});
static ORIGINAL: LazyLock<Catalog> = LazyLock::new(|| {
    Catalog::load(
        include_str!("../catalog/history/0.1.0/ideas.json"),
        include_str!("../catalog/history/0.1.0/variations.json"),
    )
});

#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Filter {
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
    fn requests_consoles(&self) -> bool {
        values(&self.capability).any(|c| matches!(c, "console" | "controller"))
            || values(&self.platform).any(|p| matches!(p, "switch" | "playstation" | "xbox"))
            || values(&self.stack).any(|s| s == "unity-console")
    }

    pub fn check(&self) -> Result<(), String> {
        for s in [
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
    pub fn matches(&self, r: &Route) -> bool {
        (matches!(self.era.as_str(), "" | "mixed") || r.legacy() == (self.era == "retro"))
            && allows(&self.stack, &r.id)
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
                && matches!(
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
                );
        }
        if has(&["shared-core"]) {
            return false;
        }
        match self.family.as_str() {
            "narrative" => has(&["branching-dialogue"]),
            "grid" if r.id == "gfortran-arrays" => matches!(
                self.id.as_str(),
                "the-floor-is-soup"
                    | "conservation-of-trouble"
                    | "continental-breakfast"
                    | "last-train-across"
            ),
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
        "cpp" => "C++".into(),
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
        let catalog = if self.filter.requests_consoles() && self.catalog == WITH_CONSOLES.digest {
            &WITH_CONSOLES
        } else if self.catalog == CURRENT.digest {
            &CURRENT
        } else if self.catalog == ORIGINAL.digest {
            &ORIGINAL
        } else {
            return (&self.premise, None);
        };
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

    pub fn markdown(&self) -> String {
        let (concept, twist) = self.concept();
        let mut pitch = concept.to_owned();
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
    pub fn validate(&self) -> Result<(), String> {
        let seed = u64::from_str_radix(&self.seed, 16).map_err(|_| "Invalid seed")?;
        if Deck::for_catalog(self.filter.clone(), seed, &self.catalog)?.at(self.index) != *self {
            return Err("Card differs from its receipt or needs its original catalog".into());
        }
        Ok(())
    }
}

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
    filter: Filter,
    seed: u64,
    key: u64,
    receipt: u64,
    engine: &'static str,
    catalog: &'static Catalog,
}
impl Deck {
    pub fn new(filter: Filter, seed: u64) -> Result<Self, String> {
        let digest = if filter.requests_consoles() {
            &WITH_CONSOLES.digest
        } else {
            &CURRENT.digest
        };
        Self::for_catalog(filter, seed, digest)
    }

    pub(crate) fn for_catalog(filter: Filter, seed: u64, digest: &str) -> Result<Self, String> {
        let console = filter.requests_consoles();
        let catalog = if console && digest == WITH_CONSOLES.digest {
            &*WITH_CONSOLES
        } else if !console && digest == CURRENT.digest {
            &*CURRENT
        } else if digest == ORIGINAL.digest {
            &*ORIGINAL
        } else {
            return Err("Unknown catalog revision".into());
        };
        filter.check()?;
        if !filter.start.is_empty() && !STARTS.contains(&filter.start.as_str()) {
            return Err("Start with name, language, platform, stack or constraint".into());
        }
        let mut pool = vec![];
        for r in routes()
            .iter()
            .filter(|r| (console || r.id != "unity-console") && filter.matches(r))
        {
            for i in catalog.ideas.iter().filter(|i| {
                allows(&filter.tone, &i.tone) && allows(&filter.family, &i.family) && i.fits(r)
            }) {
                if i.kinds()
                    .iter()
                    .any(|k| allows(&filter.kind, k) && r.kinds.iter().any(|s| s == k))
                {
                    pool.push((i, r))
                }
            }
        }
        if pool.is_empty() {
            return Err(format!(
                "No documented complete route for {filter:?}. Check the target intersection, language and capabilities with ideate routes."
            ));
        }
        // Preserve the shuffle across copy edits, but bind card IDs to the exact edition.
        let make_key = |digest: &str, version: &str| {
            let hash =
                Sha256::digest(serde_json::to_vec(&(seed, &filter, digest, version)).unwrap());
            u64::from_le_bytes(hash[..8].try_into().unwrap())
        };
        let key = make_key(&ORIGINAL.digest, ORIGINAL_VERSION);
        let engine = if catalog.digest == ORIGINAL.digest {
            ORIGINAL_VERSION
        } else {
            ENGINE_VERSION
        };
        let receipt = make_key(&catalog.digest, engine);
        Ok(Self {
            catalog,
            receipt,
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
        let mut rng = Rng(self.key ^ Rng(index / 10).next());
        let mut tones = [
            "grounded", "grounded", "grounded", "twisted", "twisted", "twisted", "twisted",
            "twisted", "wild", "wild",
        ];
        rng.shuffle(&mut tones);
        let mut starts = STARTS;
        rng.shuffle(&mut starts);
        let mut used = BTreeSet::new();
        let mut families = BTreeSet::new();
        let mut last = None;
        let retro_slot = rng.pick(10);
        for pos in 0..=(index % 10) as usize {
            let mut pairs: Vec<_> = self
                .pool
                .iter()
                .copied()
                .filter(|(i, _)| !used.contains(i.id.as_str()))
                .collect();
            if pairs.is_empty() {
                pairs.clone_from(&self.pool);
                used.clear()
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
                    "constraint" => self.catalog.by_id[&i.id]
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
            let first = options[rng.pick(options.len())];
            pairs.retain(|&(i, r)| keys(i, r).contains(&first));
            let (i, r) = pairs[rng.pick(pairs.len())];
            used.insert(i.id.as_str());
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
            if self.engine == ENGINE_VERSION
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
            let rules = &self.catalog.by_id[&i.id];
            let variant = if start == "constraint" {
                rules
                    .iter()
                    .map(|&idx| &self.catalog.rules[idx])
                    .find(|v| v.id == first)
            } else if rng.pick(2) == 0 {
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
            return Card {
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
        }
        unreachable!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        let revised = Deck::new(filter, 34).unwrap().at(0);
        assert_eq!(revised.idea, card.idea);
        assert_ne!(revised.id, card.id);
        card.premise.push('!');
        assert!(card.validate().is_err());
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
            assert_ne!(card.catalog, CURRENT.digest.as_str());
            card.validate().unwrap();
        }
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
        let ids: BTreeSet<_> = CURRENT.ideas.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids.len(), CURRENT.ideas.len());
        assert_eq!(ids, CURRENT.by_id.keys().map(String::as_str).collect());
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
        let d = Deck::new(Filter::default(), 42).unwrap();
        assert_eq!(ids, d.pool.iter().map(|(i, _)| i.id.as_str()).collect());
        let mut count = 0;
        for (i, r) in d.pool {
            assert!(!i.test.is_empty() && !i.slice.is_empty() && !i.user.is_empty());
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
    #[test]
    fn known_stream_and_era() {
        assert_eq!(Rng(0).next(), 0xe220a8397b1dcdaf);
        for seed in 0..10 {
            let d = Deck::new(Filter::default(), seed).unwrap();
            assert_eq!((0..10).filter(|&i| d.at(i).route.legacy()).count(), 1);
        }
        for platform in ["amiga", "classic-mac", "c64"] {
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
