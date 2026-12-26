//! An independent shuffle bag. Looking at examples never moves a session's dice.
use super::{Rng, seed::CONCEPTS};

const IDEAS: [&str; 50] = [
    "A co-op game about rescuing a stranded night train",
    "A pocket studio for making EDM from street sounds",
    "A map of places to sit and watch a storm",
    "A way for neighbors to share spare garden space",
    "A tool that turns a broken test into a puzzle",
    "A cooking club for friends in different time zones",
    "A game where ghosts run a lost and found",
    "A library of tools you can borrow for an afternoon",
    "A field guide to the birds outside my window",
    "A race where you build the track as you go",
    "A comic drawn by passing one panel at a time",
    "A way to rehearse a tricky conversation",
    "A radio station for the last bus home",
    "A tiny museum for objects found in coat pockets",
    "A tool for matching spare fabric to sewing projects",
    "A game about delivering mail to moving islands",
    "A community fridge that plans tonight's dinner",
    "A notebook for learning a new alphabet",
    "A puzzle about sneaking through a silent orchestra",
    "A planner for an accessible day out",
    "A game where you teach a robot to dance",
    "A workshop for repairing old toys",
    "A time capsule for a changing neighborhood",
    "A calendar that finds time for a band to practice",
    "A tool for sorting photos by the stories behind them",
    "A cafe run by two players who speak different languages",
    "A service that pairs new gardeners with seed savers",
    "A way to remember where I put every loose screw",
    "A game about guiding ships through fog",
    "A pocket coach for learning drum fills",
    "A walking tour built from family recipes",
    "A trading post for half-finished art projects",
    "A way for volunteers to clean up a river together",
    "A tool for rehearsing stage lighting at home",
    "A detective game set inside a vending machine",
    "A map for finding the quietest route to school",
    "A puzzle where shadows build the bridges",
    "A planner for sharing a single telescope",
    "A tool that teaches color mixing through mistakes",
    "A way for strangers to finish a song together",
    "A strategy game where bees vote on their next home",
    "A virtual pet that grows from daily sketches",
    "A way to lend out camping gear without losing pieces",
    "A tool for deciding what to pack for a move",
    "A shop that sells memories by the minute",
    "A game about running a lighthouse in space",
    "A way to swap skills during a lunch break",
    "A service that matches leftover paint to community murals",
    "A way to build a tiny town with distant friends",
    "A game where rival chefs share one stove",
];
const RULES: [&str; 20] = [
    "Give it just one button",
    "Make it work in the dark",
    "Give two people different clues",
    "Make every mistake useful",
    "Let the next person inherit my progress",
    "Hide a shortcut for experts",
    "Make the first ten seconds teach the rules",
    "Let it change with the weather",
    "Make sound optional but rewarding",
    "Give it a daily surprise",
    "Make it work without a screen",
    "Give it a secret two-player mode",
    "Let it fit on a watch",
    "Make it playable in one minute",
    "Make it work with no written words",
    "Let the audience steer it",
    "Give it a satisfying ending",
    "Make it work offline",
    "Let the slowest person set the pace",
    "Use just two colors",
];
pub struct Starters {
    rng: Rng,
    remaining: Vec<usize>,
    current: String,
    previous: Option<usize>,
}
impl Default for Starters {
    fn default() -> Self {
        let mut deck = Self {
            rng: Rng(crate::session::seed_now()),
            remaining: vec![],
            current: String::new(),
            previous: None,
        };
        deck.shuffle();
        deck
    }
}
impl Starters {
    pub fn text(&self) -> &str {
        &self.current
    }
    pub fn shuffle(&mut self) {
        if self.remaining.is_empty() {
            self.remaining.extend(0..IDEAS.len() * RULES.len());
            self.rng.shuffle(&mut self.remaining);
            if self.remaining.last() == self.previous.as_ref() {
                self.remaining.reverse();
            }
        }
        let index = self.remaining.pop().unwrap();
        self.previous = Some(index);
        let ingredient = CONCEPTS[self.rng.pick(CONCEPTS.len())].name;
        self.current = format!(
            "{}. {}. Borrow a trick from {}.",
            IDEAS[index / RULES.len()],
            RULES[index % RULES.len()],
            ingredient
        );
    }
}
#[test]
fn every_starter_has_its_own_combination() {
    let mut deck = Starters::default();
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..1000 {
        let (idea, ingredient) = deck.text().split_once(" Borrow a trick from ").unwrap();
        assert!(seen.insert(idea.to_owned()) && ingredient.len() > 1);
        let previous = deck.previous;
        deck.shuffle();
        assert_ne!(previous, deck.previous);
    }
}
