//! Follow a full run from each starting point. A fresh deck for every draw
//! would miss repeats at hand boundaries and when a filtered route cycles.
use ideate::{Deck, Filter, audit::FRESH, face};
use std::collections::{BTreeMap, BTreeSet};

const DRAWS: u64 = 1_000;

#[test]
fn long_sessions_keep_their_constraints_and_find_new_pairs() {
    let lane = |kind: &str, platform: &str, language: &str| Filter {
        kind: kind.into(),
        platform: platform.into(),
        language: language.into(),
        ..Filter::default()
    };
    let filters = [
        Filter::default(),
        Filter {
            era: "retro".into(),
            ..lane("game", "", "")
        },
        Filter {
            die: "d20".into(),
            ..lane("game", "web", "")
        },
        lane("game", "ios,android", "rust"),
        Filter {
            runs: "cloud".into(),
            ..lane("service", "", "")
        },
        Filter {
            runs: "local".into(),
            die: "d20".into(),
            ..lane("service", "", "")
        },
        Filter {
            exclude: "audio".into(),
            ..lane("app", "macos,windows,linux", "")
        },
        lane("app", "android", "kotlin"),
        Filter {
            die: "d20".into(),
            ..lane("tool", "windows,macos,linux", "rust")
        },
        lane("firmware", "", ""),
        Filter {
            die: "d20".into(),
            ..lane("game", "switch", "")
        },
        Filter {
            start: "constraint".into(),
            ..lane("app", "web", "")
        },
        Filter {
            die: "d6".into(),
            ..lane("game", "web", "")
        },
    ];
    for (i, filter) in filters.into_iter().enumerate() {
        audit_session(filter, 731 + i as u64, false);
    }
    // Preserve the former explicit D20 contract as a separate historical
    // session, including its original seed and every diversity check.
    audit_session(
        Filter {
            die: "d20".into(),
            ..lane("game", "web", "")
        },
        733,
        true,
    );
}

fn audit_session(filter: Filter, seed: u64, historical: bool) {
    let deck = if historical {
        Deck::edition_five(filter.clone(), seed)
    } else {
        Deck::new(filter.clone(), seed)
    }
    .unwrap_or_else(|error| panic!("seed {seed}, {filter:?}: {error}"));
    let mut first_seen = BTreeMap::new();
    let mut last_seen = BTreeMap::new();
    let mut worlds = BTreeSet::new();
    let mut matches = BTreeMap::new();
    let wide = filter.die == "d20";
    let explicit = !historical && matches!(filter.die.as_str(), "d6" | "d20");
    for index in 0..DRAWS {
        let card = deck.at(index);
        let route = &card.route;
        assert!(
            filter.matches(route)
                && (filter.kind.is_empty() || card.kind == filter.kind)
                && (filter.platform.is_empty() || card.platform == filter.platform)
                && (filter.language.is_empty() || card.language == filter.language)
                && !filter.exclude.split(',').any(|name| name == card.family)
                && route.kinds.contains(&card.kind)
                && route.languages.contains(&card.language)
                && card
                    .platform
                    .split(',')
                    .all(|p| route.targets.iter().any(|t| t == p)),
            "seed {seed}, index {index}, {filter:?} dealt {} on {} in {} via {}",
            card.kind,
            card.platform,
            card.language,
            route.id
        );

        let parts = card.concepts();
        let extra = !explicit
            && (filter.start == "constraint"
                || face(seed, index, wide) > if wide { 12 } else { 5 });
        assert_eq!(
            parts.len(),
            2 + usize::from(extra),
            "seed {seed}, index {index}, {filter:?} dealt {}",
            card.title
        );
        if explicit && wide {
            let expected = match face(seed, index, true) {
                1..=5 => "dice-v1:budget-5",
                6..=10 => "dice-v1:range-2",
                11..=15 => "dice-v1:cadence-2",
                16..=20 => "dice-v1:verify-first",
                _ => unreachable!("d20 roll"),
            };
            assert_eq!(card.modifier().map(|m| m.id()), Some(expected));
            assert_eq!(card.variation, expected);
        } else {
            assert!(card.modifier().is_none());
            if explicit {
                assert!(card.variation.is_empty());
            }
        }
        for (n, part) in parts.iter().enumerate() {
            assert!(
                parts[..n].iter().all(|other| part.world != other.world),
                "seed {seed}, index {index} used {} twice in {}",
                part.world,
                card.title
            );
        }

        // Reversing the ingredients or dealing a different third concept can
        // change the title and receipt while leaving the central pair intact.
        let [a, b] = [parts[0], parts[1]];
        let mut pair = [a.name, b.name];
        pair.sort_unstable();
        if let Some(first) = first_seen.insert(pair, index) {
            panic!(
                "seed {seed}, {filter:?} repeated {pair:?} at indices {first} and {index}: {:?} then {:?}",
                deck.at(first).title,
                card.title
            );
        }
        // Apply the freshness window across both roles, including a concept
        // moving from the first position on one card to the second on another.
        for name in pair {
            if let Some(last) = last_seen.insert(name, index) {
                assert!(
                    index - last > FRESH as u64,
                    "seed {seed}, {filter:?} reused {name:?} at indices {last} and {index}: {:?} then {:?}",
                    deck.at(last).title,
                    card.title
                );
            }
        }
        let mut origins = [a.world, b.world];
        origins.sort_unstable();
        worlds.extend(origins);
        *matches.entry(origins).or_insert(0_u64) += 1;
    }

    // Even unique concepts can feel repetitive if their worlds are always
    // paired the same way. Leave room for deliberately incompatible worlds.
    let possible = worlds.len() * (worlds.len() - 1) / 2;
    let (pair, count) = matches.iter().max_by_key(|&(_, n)| n).unwrap();
    assert!(
        matches.len() * 2 >= possible.min(DRAWS as usize) && *count <= DRAWS / 20,
        "seed {seed}, {filter:?} covered {} of {possible} world pairs. The most common was {pair:?} on {count} of {DRAWS} cards",
        matches.len()
    );
}
