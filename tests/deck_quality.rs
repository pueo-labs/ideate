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
    ];
    for (i, filter) in filters.into_iter().enumerate() {
        audit_session(filter, 731 + i as u64);
    }
}

fn audit_session(filter: Filter, seed: u64) {
    let deck = Deck::new(filter.clone(), seed)
        .unwrap_or_else(|error| panic!("seed {seed}, {filter:?}: {error}"));
    let mut first_seen = BTreeMap::new();
    let mut last_seen = BTreeMap::new();
    let mut worlds = BTreeSet::new();
    let mut matches = BTreeMap::new();
    let wide = filter.die == "d20";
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
        let extra =
            filter.start == "constraint" || face(seed, index, wide) > if wide { 12 } else { 5 };
        assert_eq!(
            parts.len(),
            2 + usize::from(extra),
            "seed {seed}, index {index}, {filter:?} dealt {}",
            card.title
        );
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
