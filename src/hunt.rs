//! A search for shiny cards that can be stopped at any time and picked up later.
//!
//! Every so many cards the place is written down. Closing the terminal costs at most the last
//! stretch, and going over it again gives the same answer.
use crate::{Card, Deck, Filter};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::Path;

/// Cards between two notes of where it is. About a tenth of a second.
const STRETCH: u64 = 50_000;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Log {
    seed: u64,
    filter: Filter,
    next_index: u64,
    tried: u64,
    found: Vec<Card>,
}

/// Look through `most` more cards. A file from an earlier run brings its own seed, filters and
/// place, and asking for different ones is an error so that two hunts never get mixed up.
pub(crate) fn hunt(
    path: &Path,
    filter: Filter,
    seed: Option<u64>,
    index: Option<u64>,
    most: u64,
) -> Result<Value, String> {
    let _lock = crate::session::lock(path)?;
    let mut log = if path.try_exists().map_err(|e| e.to_string())? {
        let data = crate::session::read_data(path, 4 * 1024 * 1024)?;
        let log: Log = serde_json::from_slice(&data)
            .map_err(|e| format!("Not a hunt that was started here. It was left alone. {e}"))?;
        for card in &log.found {
            card.validate()?;
        }
        if seed.is_some_and(|s| s != log.seed)
            || index.is_some()
            || (filter != Filter::default() && filter != log.filter)
        {
            return Err(
                "That file belongs to a hunt with other settings. Leave them out to go on with it, or use a new file."
                    .into(),
            );
        }
        log
    } else {
        Log {
            seed: seed.unwrap_or_else(crate::session::seed_now),
            filter,
            next_index: index.unwrap_or_default(),
            tried: 0,
            found: vec![],
        }
    };
    let deck = Deck::new(log.filter.clone(), log.seed)?;
    let mut left = most;
    let mut card = None;
    while left > 0 && card.is_none() {
        let end = log
            .next_index
            .checked_add(left.min(STRETCH))
            .ok_or("End of deck")?;
        let hit = (log.next_index..end).find(|&i| deck.shiny(i));
        let next = hit.map_or(end, |i| i + 1);
        left -= next - log.next_index;
        log.tried += next - log.next_index;
        log.next_index = next;
        card = hit.map(|i| deck.at(i));
        log.found.extend(card.clone());
        let data = serde_json::to_vec(&log).map_err(|e| e.to_string())?;
        crate::session::replace(path, &data)?;
    }
    Ok(
        json!({"seed":log.seed,"attempts":most - left,"tried":log.tried,"next_index":log.next_index,
        "found":log.found.len(),"reason":if card.is_some(){"shiny"}else{"limit"},"card":card}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hunt_in_pieces_finds_what_one_long_hunt_finds() {
        let dir = std::env::temp_dir().join(format!("ideate-hunt-{}", crate::session::seed_now()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("hunt.json");
        let filter = Filter {
            kind: "game".into(),
            ..Default::default()
        };
        let deck = Deck::new(filter.clone(), 7).unwrap();
        let real: Vec<_> = (0..).filter(|&i| deck.shiny(i)).take(2).collect();
        // One card short of the first, then on without repeating any setting.
        let first = hunt(&path, filter.clone(), Some(7), None, real[0]).unwrap();
        assert_eq!(first["reason"], "limit");
        assert!(first["card"].is_null());
        let hit = hunt(&path, Filter::default(), None, None, 1).unwrap();
        assert_eq!(hit["card"]["index"], real[0]);
        let more = hunt(&path, filter.clone(), Some(7), None, 1_000_000).unwrap();
        assert_eq!(more["card"]["index"], real[1]);
        assert_eq!(more["tried"], real[1] + 1);
        assert_eq!(more["found"], 2);
        let before = std::fs::read(&path).unwrap();
        for (filter, seed, index) in [
            (filter.clone(), Some(8), None),
            (filter.clone(), None, Some(0)),
            (
                Filter {
                    kind: "app".into(),
                    ..Default::default()
                },
                None,
                None,
            ),
        ] {
            assert!(hunt(&path, filter, seed, index, 5).is_err());
        }
        assert_eq!(std::fs::read(&path).unwrap(), before);
        // Somebody's other file is never written over.
        let other = dir.join("notes.json");
        std::fs::write(&other, "{\"mine\":1}").unwrap();
        assert!(hunt(&other, Filter::default(), None, None, 5).is_err());
        assert_eq!(std::fs::read(&other).unwrap(), b"{\"mine\":1}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
