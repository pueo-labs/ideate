//! Compose inside a reviewed family. Settings never supply new route capabilities.
use super::{Card, Idea, Rng};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

pub(super) const SOURCES: &[(&str, &str)] = &[
    ("audio", include_str!("../../catalog/mixes/audio.json")),
    ("data", include_str!("../../catalog/mixes/data.json")),
    ("device", include_str!("../../catalog/mixes/device.json")),
    ("sketch", include_str!("../../catalog/mixes/sketch.json")),
    ("spatial", include_str!("../../catalog/mixes/spatial.json")),
    ("grid", include_str!("../../catalog/mixes/grid.json")),
    ("arcade", include_str!("../../catalog/mixes/arcade.json")),
    (
        "narrative",
        include_str!("../../catalog/mixes/narrative.json"),
    ),
    ("service", include_str!("../../catalog/mixes/service.json")),
    ("utility", include_str!("../../catalog/mixes/utility.json")),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pack {
    user: String,
    scenes: BTreeMap<String, Scene>,
    mechanics: Vec<Mechanic>,
    rules: Vec<Rule>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scene {
    name: String,
    setup: String,
    subject: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Mechanic {
    name: String,
    action: String,
    test: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule {
    text: String,
    test: String,
    extra: String,
    check: String,
}

pub(super) const ENCOUNTERS: &str = include_str!("../../catalog/encounters.json");
static ADDITIONS: LazyLock<BTreeMap<String, Vec<Rule>>> =
    LazyLock::new(|| serde_json::from_str(ENCOUNTERS).expect("encounters"));

static PACKS: LazyLock<BTreeMap<&str, Pack>> = LazyLock::new(|| {
    SOURCES
        .iter()
        .map(|&(family, json)| (family, serde_json::from_str(json).expect("mix catalog")))
        .collect()
});

/// Deterministic die face, independently of shiny draws. Historical editions
/// use thresholds for optional twists; explicit dice-v1 uses typed d20 modifiers.
pub fn face(seed: u64, index: u64, wide: bool) -> usize {
    1 + Rng(seed ^ 0x64696365 ^ Rng(index).next()).pick(if wide { 20 } else { 6 })
}

pub(super) fn compose(
    card: &mut Card,
    order: &[&Idea],
    key: u64,
    seed: u64,
    start: &str,
    expanded: bool,
) {
    let Some(pack) = PACKS.get(card.family.as_str()) else {
        return;
    };
    let scene = &pack.scenes[&card.idea];
    let rank = order
        .iter()
        .filter(|i| i.family == card.family)
        .position(|i| i.id == card.idea)
        .expect("dealt scene");
    let cycle = card.index / order.len() as u64;
    let count = pack.mechanics.len();
    let mut random = Rng(key
        ^ 0x6d6978
        ^ card
            .family
            .bytes()
            .fold(0u64, |n, b| n.wrapping_mul(31) + u64::from(b)));
    let mut choices: Vec<_> = (0..count).collect();
    random.shuffle(&mut choices);
    // Spread new mechanics over the first hand. Every setting gets every
    // mechanic before any pairing is reused. Later passes rotate the stakes.
    let extra_rules = ADDITIONS
        .get(&card.family)
        .filter(|_| expanded)
        .map_or(&[][..], Vec::as_slice);
    let rule_count = pack.rules.len() + extra_rules.len();
    let first = rank < count;
    let slot = (cycle % (1 + count * rule_count) as u64) as usize;
    if (slot == 0 && !first) || (slot == 1 && first) {
        return;
    }
    let turn = slot.saturating_sub(1);
    let m = choices[(turn + rank) % count];
    let r = (random.pick(rule_count) + rank + turn % count + turn / count) % rule_count;
    let mechanic = &pack.mechanics[m];
    let rule = pack
        .rules
        .get(r)
        .unwrap_or_else(|| &extra_rules[r - pack.rules.len()]);
    let action = mechanic.action.replace('@', &scene.subject);
    let extra = start == "constraint" || face(seed, card.index, card.filter.die == "d20") > 4;
    card.idea = format!("mix-{}-{m}-{r}", card.idea);
    card.lens.clear();
    card.title = format!("{} · {}", scene.name, mechanic.name);
    card.user = pack.user.clone();
    card.why = scene.setup.clone();
    card.slice = format!("{} {}", mechanic.test, rule.text);
    card.premise = format!("{} {action} {}", scene.setup, rule.text);
    card.test = rule.test.clone();
    card.variation.clear();
    if extra {
        card.variation = format!("{}-{r}", card.family);
        card.premise.push(' ');
        card.premise.push_str(&rule.extra);
        card.test.push(' ');
        card.test.push_str(&rule.check);
    }
    match start {
        "name" => card.start = format!("Started with name · {}", scene.name),
        "constraint" => card.start = format!("Started with constraint · {}", rule.text),
        _ => {}
    }
}

pub(super) fn split(card: &Card) -> Option<(&str, Option<&str>)> {
    if !card.idea.starts_with("mix-") || card.variation.is_empty() {
        return None;
    }
    let pack = PACKS.get(card.family.as_str())?;
    let r = card.variation.rsplit_once('-')?.1.parse::<usize>().ok()?;
    let text = pack
        .rules
        .get(r)
        .or_else(|| {
            ADDITIONS
                .get(&card.family)?
                .get(r.checked_sub(pack.rules.len())?)
        })?
        .extra
        .as_str();
    Some((
        card.premise.strip_suffix(text)?.strip_suffix(' ')?,
        Some(text),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_match_routes_and_actions_have_checks() {
        let catalog = &super::super::CURRENT;
        let mut combinations = 0;
        for (&family, p) in PACKS.iter() {
            assert_eq!(
                p.scenes.len(),
                catalog.ideas.iter().filter(|i| i.family == family).count()
            );
            for (id, scene) in &p.scenes {
                assert!(
                    catalog
                        .ideas
                        .iter()
                        .any(|i| i.id == *id && i.family == family)
                );
                for m in &p.mechanics {
                    assert!(!m.action.replace('@', &scene.subject).contains('@'));
                    assert!(!m.test.is_empty());
                    assert!(!m.action.contains('@') || !scene.subject.is_empty());
                    for r in p
                        .rules
                        .iter()
                        .chain(ADDITIONS.get(family).into_iter().flatten())
                    {
                        assert!(!r.test.is_empty() && !r.check.is_empty() && !r.extra.is_empty());
                        assert!(
                            !(m.action.contains("opposite exits") && r.text.contains("The exit"))
                        );
                        combinations += 1;
                    }
                }
            }
        }
        assert_eq!(PACKS.len(), 10);
        assert!(combinations > 1000);
    }

    #[test]
    fn historical_dice_change_twists_without_changing_shiny_or_targets() {
        use crate::{Deck, Filter};
        let build = |die: &str, prefer: &str| {
            Deck::edition_five(
                Filter {
                    die: die.into(),
                    prefer: prefer.into(),
                    platform: "ios,android".into(),
                    start: "name".into(),
                    ..Default::default()
                },
                71,
            )
            .unwrap()
        };
        let steady = build("d6", "");
        let wild = build("d20", "arcade,grid");
        let mut extras = [0, 0];
        for index in 0..200 {
            assert_eq!(steady.shiny(index), wild.shiny(index));
            for (n, d) in [&steady, &wild].iter().enumerate() {
                let c = d.at(index);
                assert_eq!(c.platform, "ios,android");
                let floor = [5, 12][n];
                assert_eq!(!c.variation.is_empty(), face(71, index, n == 1) > floor);
                extras[n] += usize::from(!c.variation.is_empty());
                if index % 20 == 0 {
                    c.validate().unwrap();
                }
            }
        }
        assert!(extras[1] > extras[0] + 25, "{extras:?}");
    }

    #[test]
    fn explicit_dice_change_modifier_not_concept_count_or_shiny() {
        use crate::{Deck, Filter};
        let build = |die: &str, prefer: &str| {
            Deck::new(
                Filter {
                    die: die.into(),
                    prefer: prefer.into(),
                    platform: "ios,android".into(),
                    start: "name".into(),
                    ..Default::default()
                },
                71,
            )
            .unwrap()
        };
        let steady = build("d6", "");
        let wild = build("d20", "arcade,grid");
        for index in 0..200 {
            assert_eq!(steady.shiny(index), wild.shiny(index));
            let a = steady.at(index);
            let b = wild.at(index);
            assert_eq!(a.platform, "ios,android");
            assert_eq!(b.platform, "ios,android");
            assert_eq!(a.concepts().len(), 2);
            assert_eq!(b.concepts().len(), 2);
            assert!(a.variation.is_empty() && a.modifier().is_none());
            assert_eq!(
                b.modifier(),
                super::super::dice::Modifier::from_face(face(71, index, true))
            );
            assert!(b.modifier().is_some());
            if index % 20 == 0 {
                a.validate().unwrap();
                b.validate().unwrap();
            }
        }
    }

    #[test]
    fn scope_and_profiles_replay() {
        use crate::{Deck, Filter};
        for scope in ["quick", "complex"] {
            for platform in ["amiga", "c64", "android", "ios", ""] {
                let deck = Deck::new(
                    Filter {
                        scope: scope.into(),
                        platform: platform.into(),
                        ..Default::default()
                    },
                    107,
                )
                .unwrap();
                for index in [0, 1, 105] {
                    let card = deck.at(index);
                    assert_eq!(card.filter.scope, scope);
                    assert!(!card.premise.contains('@'));
                    card.validate().unwrap();
                }
            }
        }
        for unknown in [
            Filter {
                die: "d8".into(),
                ..Default::default()
            },
            Filter {
                scope: "bad".into(),
                ..Default::default()
            },
            Filter {
                prefer: "missing".into(),
                ..Default::default()
            },
        ] {
            assert!(unknown.check().is_err());
        }
    }
}
