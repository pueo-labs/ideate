use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

// Only change when replay semantics change. UI patch releases must preserve
// saved receipts and batch identities.
const ENGINE_VERSION: &str = "0.1.0";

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
static IDEAS: LazyLock<Vec<Idea>> =
    LazyLock::new(|| serde_json::from_str(PACKS[5]).expect("embedded pitches"));
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Variation {
    id: String,
    ideas: Vec<String>,
    rule: String,
    test: String,
}
static RULES: LazyLock<Vec<Variation>> =
    LazyLock::new(|| serde_json::from_str(PACKS[6]).expect("embedded variations"));
static BY_ID: LazyLock<BTreeMap<&'static str, Vec<&'static Variation>>> = LazyLock::new(|| {
    let mut map = BTreeMap::<&str, Vec<&Variation>>::new();
    for rule in RULES.iter() {
        for id in &rule.ideas {
            map.entry(id).or_default().push(rule)
        }
    }
    map
});
static DIGEST: LazyLock<String> = LazyLock::new(|| {
    let mut hash = Sha256::new();
    for data in PACKS {
        hash.update(data.replace("\r\n", "\n").trim_end().as_bytes());
        hash.update([0]);
    }
    format!("{:x}", hash.finalize())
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
    match value {
        "ios" => "iOS".into(),
        "ipados" => "iPadOS".into(),
        "macos" => "macOS".into(),
        "visionos" => "visionOS".into(),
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
    pub fn markdown(&self) -> String {
        format!(
            "# {}{}\n\n{} · {} · {} · {}\n\n{}\n\n{}\n\nFor {}. {}\n\n## First build\n\n{}\n\nAcceptance test: {}\n\n## Stack\n\n{} on {} using {}. {}\n\nRequirements: {}\n\nLimits: {}\n\nPlatform test: {}\n\n## Sources to recheck before building\n\n{}\n\nSeed {} / index {} / {}\n",
            self.title,
            if self.shiny { " [Shiny]" } else { "" },
            display_name(&self.tone),
            display_name(&self.kind),
            display_name(&self.platform),
            display_name(&self.language),
            if self.lens.is_empty() {
                self.premise.clone()
            } else {
                format!("{}\n\nPerspective: {}", self.premise, self.lens)
            },
            self.start,
            self.user,
            self.why,
            self.slice,
            self.test,
            self.language,
            self.platform,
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
        if Deck::new(self.filter.clone(), seed)?.at(self.index) != *self {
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
}
impl Deck {
    pub fn new(filter: Filter, seed: u64) -> Result<Self, String> {
        filter.check()?;
        if !filter.start.is_empty() && !STARTS.contains(&filter.start.as_str()) {
            return Err("Start with name, language, platform, stack or constraint".into());
        }
        let mut pool = vec![];
        for r in routes().iter().filter(|r| filter.matches(r)) {
            for i in IDEAS.iter().filter(|i| {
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
        let hash =
            Sha256::digest(serde_json::to_vec(&(seed, &filter, &*DIGEST, ENGINE_VERSION)).unwrap());
        let key = u64::from_le_bytes(hash[..8].try_into().unwrap());
        Ok(Self {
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
                    "constraint" => BY_ID[i.id.as_str()].iter().map(|v| v.id.as_str()).collect(),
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
            let language = if start == "language" {
                first.to_string()
            } else {
                languages[rng.pick(languages.len())].clone()
            };
            let platform = if !f.platform.is_empty() {
                f.platform.clone()
            } else if start == "platform" {
                first.to_string()
            } else {
                r.targets[rng.pick(r.targets.len())].clone()
            };
            let rules = &BY_ID[i.id.as_str()];
            let variant = if start == "constraint" {
                rules.iter().copied().find(|v| v.id == first)
            } else if rng.pick(2) == 0 {
                Some(rules[rng.pick(rules.len())])
            } else {
                None
            };
            let mut premise = i.premise.clone();
            let mut test = i.test.clone();
            if let Some(v) = variant {
                premise.push_str(&format!(" {}", v.rule));
                test.push_str(&format!(" Then test the variation. {}", v.test));
            }
            return Card {
                id: format!("{:016x}-{index}", self.key),
                seed: format!("{:016x}", self.seed),
                index,
                engine: ENGINE_VERSION.into(),
                catalog: DIGEST.clone(),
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
    fn all_pitches_and_potential_routes() {
        let ids: BTreeSet<_> = IDEAS.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids.len(), IDEAS.len());
        assert_eq!(ids, BY_ID.keys().copied().collect());
        let mut rules = BTreeSet::new();
        for rule in RULES.iter() {
            assert!(rules.insert(&rule.id));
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
