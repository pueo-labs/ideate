//! Run the timing comparison in its own test process, free of the other contract
//! tests that also deal thousands of decks and can finish halfway through a sample.
use ideate::{Deck, Filter, Session};
use std::fs;
mod support;
use support::Sandbox;

/// A shelf of 420 ideas, each from its own deck, once took seconds to open.
#[test]
fn a_full_collection_opens_quickly_and_one_bad_card_is_still_found() {
    let dir = Sandbox::new("full");
    let mut cards = Vec::new();
    for seed in 0..60 {
        let deck = Deck::new(Filter::default(), seed).unwrap();
        cards.extend((0..7).map(|index| deck.at(index)));
    }
    let file = dir.0.join("likes.json");
    fs::write(&file, serde_json::to_vec(&cards).unwrap()).unwrap();
    let mut session = Session::load(&dir.0).unwrap();
    assert_eq!(session.import_likes(&file).unwrap(), 420);
    let start = std::time::Instant::now();
    let session = Session::load(&dir.0).unwrap();
    let took = start.elapsed();
    assert_eq!(session.saved.len(), 420);
    // Checking a card alone deals its whole deck again. Seven cards share each deck here, so
    // opening them together has to beat that on any computer, however slow or busy it is.
    let start = std::time::Instant::now();
    for card in cards.iter().step_by(7) {
        card.validate().unwrap();
    }
    let alone = start.elapsed() * 7;
    assert!(took * 3 < alone, "{took:?} together, {alone:?} one by one");
    cards[300].title.push('!');
    cards[417].title.push('!');
    let (place, _) = ideate::check_all(&cards).unwrap_err();
    assert_eq!(place, 300);
}
