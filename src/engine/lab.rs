//! Independent offline hypotheses. Never write a recipe into a dealt card.
use super::{Card, display_name, seed};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, sync::LazyLock};

const PACK: &str = include_str!("../../catalog/lab.deck");
const VERSION: &str = "lab-1";
static ROLES: LazyLock<BTreeMap<&str, (&str, &str)>> = LazyLock::new(|| {
    PACK.lines()
        .map(|line| {
            let (role, rest) = line.split_once(" | ").expect("lab role");
            let (name, audience) = rest.split_once(" | ").expect("lab audience");
            (name, (role, audience))
        })
        .collect()
});

#[derive(Serialize, Clone, Copy)]
pub struct Ingredient {
    pub name: &'static str,
    pub action: &'static str,
    pub role: &'static str,
    pub audience: &'static str,
}
fn ingredient(id: &str) -> Result<Ingredient, String> {
    let (name, action, role, audience) = match id {
        "peanut-butter" => (
            "peanut butter",
            "spread a finite supply into a path",
            "reserve",
            "cafés planning sandwich orders",
        ),
        "ants" => (
            "ants",
            "follow a scent trail left by a worker",
            "trail",
            "naturalists mapping colony trails",
        ),
        "surfing" => (
            "surfing",
            "ride a swell with friends after work",
            "window",
            "surf clubs arranging night rides",
        ),
        _ => {
            let c = seed::CONCEPTS
                .iter()
                .find(|c| c.id == id)
                .ok_or("Unknown lab ingredient. Keep the raw spark or use a catalog identifier.")?;
            let &(role, audience) = ROLES
                .get(c.name)
                .ok_or("No authored role for this concept")?;
            (c.name, c.angle, role, audience)
        }
    };
    Ok(Ingredient {
        name,
        action,
        role,
        audience,
    })
}

#[derive(Serialize)]
pub struct Direction {
    pub name: String,
    pub mode: &'static str,
    pub pitch: String,
    pub connection: String,
    pub experiment: String,
    pub test: String,
}

#[derive(Serialize)]
pub struct Lab {
    pub version: &'static str,
    pub receipt: String,
    pub target: String,
    pub requested_pair: bool,
    pub authored_study: bool,
    pub route_check: String,
    pub limits: Vec<String>,
    pub ingredients: [Ingredient; 2],
    pub omitted: Option<String>,
    pub directions: Vec<Direction>,
    pub digest: String,
}

impl Lab {
    pub fn text(&self) -> String {
        let [a, b] = self.ingredients;
        let origin = if self.requested_pair {
            "Custom pair"
        } else {
            "Dealt pair"
        };
        let mut out = format!(
            "Offline Concept Lab · hypotheses\n{origin} · {} × {}\n{}\n",
            a.name, b.name, self.target
        );
        if self.authored_study {
            out.push_str("Authored study for this pair.\n");
        }
        for d in &self.directions {
            out.push_str(&format!(
                "\n{} · {}\n{}\n\n{}\n\nTry it · {}\nTest · {}\n",
                d.name, d.mode, d.pitch, d.connection, d.experiment, d.test
            ));
        }
        out.push_str(&format!("\nRoute check · {}\n", self.route_check));
        for limit in &self.limits {
            out.push_str(&format!("Limit · {limit}\n"));
        }
        if let Some(note) = &self.omitted {
            out.push_str(&format!("\n{note}\n"));
        }
        out.push_str(&format!(
            "\n{} / {} / {}",
            self.receipt, self.version, self.digest
        ));
        out
    }
}

// Each operator has a lead action and a different supporting consequence.
// Both sides act on the same board, request queue or GPIO trace.
struct Rule {
    name: &'static str,
    goal: &'static str,
    board: &'static str,
    job: &'static str,
    guard: &'static str,
    check: &'static str,
    input: &'static str,
    output: &'static str,
}
fn rule(role: &str) -> &'static Rule {
    match role {
        "trail" => &Rule {
            name: "Breadcrumbs",
            goal: "Connect both depots with one unbroken trail. Retracing a square erases its ink.",
            board: "Each move leaves an arrow. Crossing an arrow again forces the next step in its direction.",
            job: "Trace each case through its handoffs and flag the first place it doubles back.",
            guard: "Keep the previous stop so a reviewer can reverse a wrong turn.",
            check: "A case visiting A, B, A must flag the second A. Let A, B, C pass.",
            input: "record the order of three taps and play it back for the next player to copy",
            output: "replay the previous successful pattern as a hint after a miss",
        },
        "signal" => &Rule {
            name: "Call and Response",
            goal: "Light the two beacons on the same turn. One answers a step late, so plan the final approach backwards.",
            board: "A pulse lights the next safe square one move in advance. Taking it earns another step.",
            job: "Catch requests that were sent but never acknowledged and draft one reminder per owner.",
            guard: "Wait for a matching acknowledgement before clearing the pending flag.",
            check: "A duplicate reply must clear only its own request. One missing reply must leave one reminder.",
            input: "answer a short or long flash with a matching press",
            output: "flash a distinct receipt after each accepted press",
        },
        "reserve" => &Rule {
            name: "Last Scoop",
            goal: "Carry three charges to the depot. Spend one to cross a gap or take the long way around and pick up a spare.",
            board: "A bridge has two planks. Each crossing takes one away. The last crossing is one-way.",
            job: "Set a daily allowance of review slots. Preview who loses a slot when a rush request jumps the queue.",
            guard: "Hold the last slot for an exception and show who would have to wait.",
            check: "Two requests claim the last opening. Only one can win. Cancel it and the other must advance.",
            input: "bank up to three short taps and spend them with one long press",
            output: "show the remaining attempts as a countdown of flashes",
        },
        "relay" => &Rule {
            name: "Change of Hands",
            goal: "Move one parcel across town. Each courier can move only in its own district. Meet at the boundary to swap.",
            board: "Only one courier can move at a time. Pass control at a marked square to open a second route.",
            job: "Find cases stranded between shifts and propose a successor for each.",
            guard: "Keep the previous owner responsible until a successor accepts.",
            check: "Interrupt a transfer and retry it twice. The case must have just one owner.",
            input: "take turns extending the previous player's tap sequence by one",
            output: "signal the next player's turn with two quick flashes",
        },
        "gate" => &Rule {
            name: "Guest List",
            goal: "Get both couriers inside with one pass. The first can hold a side door open or press ahead to fetch another pass.",
            board: "The north shortcut opens only while a courier stands on the switch.",
            job: "Separate approved cases from those waiting for permission to proceed.",
            guard: "Block unapproved changes but leave a visible preview.",
            check: "Revoke permission after approval. The affected case alone must return to review.",
            input: "hold through the opening flash and release on the second to unlock a round",
            output: "keep the success lamp dark until the player confirms with a hold",
        },
        "window" => &Rule {
            name: "Last Crossing",
            goal: "Catch two ferries before the last bell. Waiting lines up the next boat but costs a move.",
            board: "The center lane closes every third turn. A marker shows the next closure.",
            job: "Group requests by deadline. Preview what will slip if the next shift starts late.",
            guard: "Flag an expired time slot before confirming a change.",
            check: "Add ten minutes of delay. The five-minute margin must fail and the twenty-minute margin must survive.",
            input: "tap inside a shrinking gap between two flashes",
            output: "show early, on-time and late attempts with one, two or three blinks",
        },
        "disguise" => &Rule {
            name: "Borrowed Badges",
            goal: "Spot the false courier by comparing footprints. Spend a move inspecting a clue or stake the delivery on a guess.",
            board: "Two exits look identical. A courier beside one can reveal its destination for a turn.",
            job: "Prepare a review copy with stable aliases in place of real names.",
            guard: "Use local aliases in shared reports and error messages.",
            check: "Two records for one person must use one alias. Search the export and its errors for the original name.",
            input: "recognize the original rhythm among two patterns with different pauses",
            output: "hide the last beat and reveal it only after the player guesses",
        },
        "match" => &Rule {
            name: "Odd Couples",
            goal: "Pair each parcel with its matching depot. Trade parcels when couriers meet so neither has to cross town twice.",
            board: "Matching floor marks form a two-way shortcut. Using one pair disables it for the round.",
            job: "Pair incoming records with likely counterparts and let a reviewer split a mistaken match.",
            guard: "Leave ambiguous matches in a separate queue.",
            check: "Submit two records with the same label but different dates. Neither can silently replace the other.",
            input: "pair short presses with long ones to clear a three-beat challenge",
            output: "blink once for a match and twice for an unmatched beat",
        },
        "transform" => &Rule {
            name: "Switchyard",
            goal: "Turn two scrap loads into a working cart at the workshop. Decide which courier brings parts and which clears the exit.",
            board: "A switch rotates a corner of the board. It can build a shortcut and strand the other courier.",
            job: "Translate conflicting labels from two lists into a common vocabulary with a reversible map.",
            guard: "Retain the original labels so a bad conversion can be undone.",
            check: "Give two sources the same code with different meanings. Both original meanings must be recoverable.",
            input: "turn a slow tap sequence into a double-speed challenge",
            output: "play the answer at half speed so the player can see the spacing between beats",
        },
        "proof" => &Rule {
            name: "Paper Trail",
            goal: "Visit two witnesses and return with matching stamps. A detour to check the ledger can rule out a false lead.",
            board: "Each checkpoint stamps the last square visited. An exit marked with that stamp opens a shortcut.",
            job: "Catch cases marked complete without a supporting record and draft an exception list.",
            guard: "Link each decision to its original evidence.",
            check: "Remove one supporting record and duplicate another. The missing case alone must reopen.",
            input: "catch the one missing beat in a four-pulse sequence",
            output: "replay the first mismatched beat before the next attempt",
        },
        _ => unreachable!("validated lab deck"),
    }
}

fn playground(card: &Card) -> Result<&'static str, String> {
    let caps = &card.route.capabilities;
    let has = |tag: &str| caps.iter().any(|s| s == tag);
    match (card.kind.as_str(), card.family.as_str()) {
        ("game", "grid") if card.platform == "c64" => Ok(
            "Lay out one 8 by 8 character map with two tokens. Use four joystick directions and fire to wait. Count tile bytes separately from code and screen memory.",
        ),
        ("game", "grid") if has("cli") || has("tui") => Ok(
            "Print an 8 by 8 character board. Replay the same typed moves and compare the final text grids.",
        ),
        ("game", "grid") => Ok(
            "Mark two routes on an 8 by 8 tile board. Use one move or a wait per turn and keep the turn count visible.",
        ),
        ("game", "spatial") => Ok(
            "Block out a two-level pier with ramps. Walk both levels and check that the overhead route changes the approach from below.",
        ),
        ("app", "utility") if card.platform == "ios" || card.platform == "android" => Ok(
            "Sketch a one-handed queue on a phone. Swipe a copy of one ticket, undo, then reopen the queue.",
        ),
        ("app", "utility") => Ok(
            "Sketch a local queue beside a before-and-after preview. Use three tickets and repeat one edit with the keyboard on every target.",
        ),
        ("tool", "data") => Ok(
            "Pipe three fictional work orders through a dry run. Emit a proposed change list and row errors separately. Never edit the input.",
        ),
        ("service", "service") => Ok(
            "Replay three synthetic work orders through a local handler. Interrupt after the first acknowledgement and redeliver the batch. Count each decision once.",
        ),
        ("firmware", "device") if has("gpio") => Ok(
            "Simulate a button and lamp with timestamped edges first. Inject a contact bounce, then a reset. Check board pins and peripherals separately.",
        ),
        ("firmware", "device") if has("timers") => Ok(
            "Use a timer trace with virtual press and lamp events. Simulate drift and a reset. Physical input and output support is unverified.",
        ),
        _ => Err(
            "No qualified offline recipe for this kind and family yet. Keep the original spark."
                .into(),
        ),
    }
}

fn compose(card: &Card, a: Ingredient, b: Ingredient, experiment: &str) -> Direction {
    let (lead, partner) = (rule(a.role), rule(b.role));
    let (mode, pitch, test, connection) = match card.kind.as_str() {
        "game" => {
            let place = if card.family == "spatial" {
                "a two-level harbor with ramps above the docks"
            } else {
                "a harbor drawn on a square grid"
            };
            (
                "Mechanic",
                format!(
                    "Guide two bicycle couriers through {place} on a job for {}. {} {} Finish in twelve moves or rewind the last junction. Later districts move the junctions.",
                    a.audience, lead.goal, partner.board
                ),
                format!(
                    "Play the same district with and without the {} rule. Can you find a junction where the winning move changes? Drop the rule if it never matters.",
                    b.role
                ),
                format!(
                    "Borrow the goal from {} (“{}”). Use {} (“{}”) to change which path pays off.",
                    a.name, a.action, b.name, b.action
                ),
            )
        }
        "firmware" => (
            "Analogy",
            format!(
                "A two-player pocket rhythm toy. The first player sets the tempo for a round inspired by {}. The other must {}. Use the indicator to {}. A miss replays the round. Three clean rounds swap the lead.",
                a.name, lead.input, partner.output
            ),
            format!(
                "Replay a winning pattern and one with a missing press. Only the complete one should advance. Can the player spot the difference from the {} cue alone?",
                b.role
            ),
            format!(
                "Turn {} (“{}”) into the player's challenge. Borrow the feedback pattern from {} (“{}”).",
                a.name, a.action, b.name, b.action
            ),
        ),
        _ => {
            let host = match card.kind.as_str() {
                "tool" => "A dry-run import checker",
                "service" => "An event reconciliation service",
                _ => "A daily review desk",
            };
            (
                "Utility",
                format!(
                    "{host} for {}. {} {} Correct a disputed entry and replay just that decision.",
                    a.audience, partner.job, lead.guard
                ),
                format!(
                    "{} Then try the second failure case. {}",
                    partner.check, lead.check
                ),
                format!(
                    "The idea of {} suggests the audience and what to protect (“{}”). Borrow the {} rule from {} (“{}”) to decide what needs attention.",
                    a.name, a.action, b.role, b.name, b.action
                ),
            )
        }
    };
    Direction {
        name: format!("{} / {}", lead.name, partner.name),
        mode,
        pitch,
        connection,
        experiment: experiment.into(),
        test,
    }
}

// A setting pitch earns its place through the encounter and what the player
// can remember about it. It need not introduce a survival penalty.
fn setting(a: Ingredient, b: Ingredient, experiment: &str) -> Direction {
    let (name, venue, activity, trial, test) = match a.role {
        "trail" => (
            "Scenic Route",
            "a midnight walking tour",
            "Lay out a route with three stops. Returning guests draw their own shortcuts on your map, gradually turning the district into a local guidebook.",
            "Sketch a shortcut past a landmark. Walk the same tour both ways.",
            "Which stop does a visitor remember well enough to draw without seeing the map?",
        ),
        "signal" => (
            "Request Line",
            "a pirate radio booth",
            "Place callers around town and tune in to two at a time. Mix their requests into a nightly broadcast and hang the best dedications on the wall.",
            "Move an antenna between two rooftops. Write a dedication for each audience.",
            "Can a listener identify both callers from a dedication without a name tag?",
        ),
        "reserve" => (
            "Just in Case",
            "a tiny lost property museum",
            "Arrange six donated objects in an impossibly small hall. Visitors leave notes correcting your labels. Each week you choose one exhibit for the permanent collection.",
            "Place two objects side by side, then separate them. Write the visitor notes.",
            "Does moving an exhibit change the story a visitor tells about its owner?",
        ),
        "relay" => (
            "Pass It On",
            "a traveling supper club",
            "Choose the seats and pass a mysterious parcel around the table. Every guest adds a souvenir. Deliver the parcel to a new host next weekend and see which tradition survives.",
            "Swap the seats of two guests. Sketch the parcel after each trip.",
            "Can someone tell who sat together by unpacking the parcel?",
        ),
        "gate" => (
            "On the List",
            "a rooftop social club",
            "Invite three regulars and let each bring an unexpected friend. Decorate new corners for the friendships that form. Your door policy becomes the neighborhood's social history.",
            "Run one party with assigned seats and one with an open table.",
            "Who would a player invite back and what would they change about the room?",
        ),
        "window" => (
            "Only Tonight",
            "a market that opens for one hour",
            "Place stalls, introduce two regulars and collect a postcard of the encounter. Over a week, turn the quietest corner into a local landmark.",
            "Stage a meeting at opening and again at closing. Draw each postcard.",
            "Can a player recognize the time of night and name a stall they would revisit?",
        ),
        "disguise" => (
            "Borrowed Faces",
            "a costume lending library",
            "Dress guests from a shared wardrobe. They return the outfits each morning with an unexpected alteration. Curate a parade from the week's most borrowed pieces.",
            "Swap hats between two recurring guests and sketch their next entrance.",
            "Can a player recognize the guests from their habits after the swap?",
        ),
        "match" => (
            "Plus One",
            "a matchmaking photo booth",
            "Pair strangers and arrange a backdrop. Each pair brings a new prop to the next session. Assemble an album of unlikely friendships across a season.",
            "Pose one guest with two partners and change only one prop.",
            "Which photo suggests a friendship worth following into the next chapter?",
        ),
        "transform" => (
            "Before Breakfast",
            "a pop-up makeover studio",
            "Remodel a visitor's favorite hangout overnight with three reclaimed objects. Guests copy your ideas in neighboring rooms until the whole block tells a shared story.",
            "Make two floor plans with the same three objects. Draw one borrowed detail next door.",
            "Can a visitor recognize the original room in the neighbor's version?",
        ),
        "proof" => (
            "Overheard",
            "a neighborhood newspaper",
            "Stage two witnesses at different corners of the same event. Choose a front-page picture and print a correction the next morning. Fill a scrapbook with rival versions of the year.",
            "Draw the same meeting from opposite corners and caption both views.",
            "Can a reader explain two plausible interpretations from the pictures alone?",
        ),
        _ => unreachable!("validated lab deck"),
    };
    let custom = match b.role {
        "trail" => "leave a chalk trail to their favorite spot",
        "signal" => "greet newcomers with a secret rhythm",
        "reserve" => "keep one souvenir for a stranger",
        "relay" => "pass a ceremonial hat from guest to guest",
        "gate" => "insist on bringing a handwritten invitation",
        "window" => "arrive together at the stroke of midnight",
        "disguise" => "swap identities for the evening",
        "match" => "arrive in pairs wearing matching pins",
        "transform" => "remake an ordinary object into a trophy",
        "proof" => "ask everyone to sign a wildly inaccurate guest book",
        _ => unreachable!("validated lab deck"),
    };
    Direction {
        name: name.into(),
        mode: "Setting",
        pitch: format!(
            "Run {venue} for {}. Tonight's visitors are {} who {custom}. {activity}",
            a.audience, b.audience
        ),
        connection: format!(
            "Let {} shape the venue (“{}”). Give the visitors a custom inspired by {} (“{}”).",
            a.name, a.action, b.name, b.action
        ),
        experiment: format!("{experiment} {trial}"),
        test: format!("Hide the labels. Can the player recognize both groups? {test}"),
    }
}

// Authored benchmarks are labeled separately. They are not evidence that a
// general recipe discovered their particular interactions.
fn studies(beach: bool, space: bool, experiment: &str) -> Vec<Direction> {
    let make =
        |name: &str, mode, pitch: &str, connection: &str, trial: &str, test: &str| Direction {
            name: name.into(),
            mode,
            pitch: pitch.into(),
            connection: connection.into(),
            experiment: if space {
                format!("Use a two-level scene with a ramp and a view from above. {trial}")
            } else {
                format!("{experiment} {trial}")
            },
            test: test.into(),
        };
    if beach {
        let riding = if space {
            "Carve under the pier, launch off a ramp and land beside a friend's board to link tricks."
        } else {
            "Pick a lane as each swell rolls up the grid. Match a friend's turn to link tricks."
        };
        vec![
            make(
                "Noon Is for Sleeping",
                "Setting",
                "You and three vampire roommates rent a beach shack. Ride the midnight break, trade photos for ridiculous furniture and host afterparties. Turn the garage into a board shop or a dance floor. Regulars bring new boards and party themes.",
                "Immortal beach bums have decades of tacky souvenirs and no reason to leave a good party. The shack becomes a scrapbook of your crew's best nights.",
                "Draw the same shack twice. Spend two surf photos on a neon board rack or a DJ booth. Choose who drops by next.",
                "Can a player tell which night the room commemorates and name a guest they want to invite back?",
            ),
            make(
                "Fang Ten",
                "Mechanic",
                &format!(
                    "A vampire longboard league where the trick is to surf in sync. {riding} A perfect chain lets the crew turn into bats and trace a luminous replay over the water. Collect duets from every beach for the final team show."
                ),
                "Surfing supplies the line. The bats can fly it again as a ghost partner, so last night's run becomes tonight's choreography.",
                "Record three turns. Let a bat repeat them one beat later, then try to meet it twice.",
                "Reverse the recorded turns but keep the swell fixed. The best place to meet the bat should move.",
            ),
            make(
                "The Afterparty Express",
                "Analogy",
                "Run a moonlit surf taxi. Pick up vampire DJs, cooks and board shapers at different piers. Ride a wave straight to a gig or take a longer line to introduce two strangers. Their collaborations open new stops on next weekend's map.",
                "A set of waves acts like a night bus timetable. The passengers are the same ageless locals you keep meeting at new clubs.",
                "Give three passengers two crossings. Try a fast solo delivery and a shared detour.",
                "Can the shared ride unlock a venue the fast route misses while leaving the solo route worth taking?",
            ),
        ]
    } else {
        vec![
            make(
                "One Spoon Left",
                "Mechanic",
                "Guide a scout and the queen across a picnic cloth. Every crossing eats one scoop of peanut butter. The queen needs a straight path. Send the scout around the bend to preserve her bridge, then tackle bigger colonies with the same spoon.",
                "The spread is both road and lunch. The ants have different jobs, so a shortcut for one can strand the next.",
                "Mark a straight trail with one scoop and a winding trail with two. Send the scout first, then the queen.",
                "Straight first must strand the queen. Detour first must save both. Make the trail inedible or let the queen turn and the solution should no longer be unique.",
            ),
            make(
                "Picnic Switchboard",
                "Analogy",
                "Dispatch lunch to three nests without steering a single ant. Workers follow the strongest scent and reinforce it on return. Put a dab of peanut butter on a quiet fork to divert the next wave before one nest gets the entire picnic.",
                "Scent creates a traffic jam that feeds itself. A movable lure lets you steer a crowd with one small intervention.",
                "Put four workers at a fork. Give the left arm two scent marks and the right one. A dab adds two for one trip.",
                "Move the dab one trip later. Does the busiest branch change, and can you explain the split from the scent marks?",
            ),
            make(
                "Spread the Word",
                "Setting",
                "Run a tiny ant diner inside a peanut butter jar. Arrange crumb tables, invent crunchy or smooth specials and seat rival marching bands together. Happy tables leave souvenir labels that decorate the next jar.",
                "A jar becomes an edible neighborhood. Ant-scale crumbs make furniture and a whole marching band fits on a spoon.",
                "Draw two table layouts with a spoon as the stage. Seat a parade and a quiet lunch party.",
                "Can a player describe a different lunch story from each layout and choose a souvenir to keep?",
            ),
        ]
    }
}

impl Card {
    pub fn lab(&self, selection: &str) -> Result<Lab, String> {
        if !self.filter.topic.is_empty() {
            return Err(
                "This offline pilot cannot guarantee the requested topic. Keep the original spark."
                    .into(),
            );
        }
        let experiment = playground(self)?;
        let custom = selection != "auto";
        let [a, b] = if custom {
            let (left, right) = selection
                .split_once(',')
                .ok_or("Choose auto or two ingredient identifiers separated by a comma")?;
            [ingredient(left)?, ingredient(right)?]
        } else {
            let mut ids = self.idea.split('+');
            if self.concepts().len() < 2 {
                return Err("This receipt has no recognized concept pair.".into());
            }
            [
                ingredient(ids.next().unwrap())?,
                ingredient(ids.next().unwrap())?,
            ]
        };
        if a.name == b.name
            || matches!(
                (a.name, b.name),
                ("ants", "ant colonies") | ("ant colonies", "ants")
            )
        {
            return Err("Choose two different ingredients.".into());
        }
        let pair = [a.name, b.name];
        let beach = pair.contains(&"surfing") && pair.contains(&"vampires");
        let picnic = pair.contains(&"peanut butter")
            && (pair.contains(&"ants") || pair.contains(&"ant colonies"));
        let (mut directions, reason) = if self.kind == "game" && (beach || picnic) {
            (studies(beach, self.family == "spatial", experiment), None)
        } else if a.role == b.role {
            // Reversing identical rules only changes the title. Instead, try
            // adding a complementary constraint and reversing the two roles.
            let (other, question) = match a.role {
                "trail" => ("proof", "Which trace proves where the trip went wrong?"),
                "proof" => ("trail", "Can you trace the claim to its source?"),
                "reserve" => ("window", "When does a reservation expire?"),
                "window" => ("reserve", "Who gets the last opening?"),
                "relay" => ("signal", "How will the sender know the handoff worked?"),
                "signal" => ("relay", "Who takes over when nobody answers?"),
                "gate" => ("disguise", "Can someone get in using a borrowed identity?"),
                "disguise" => ("gate", "What should still require permission?"),
                "match" => ("transform", "Does the match survive a change of format?"),
                "transform" => ("match", "Can the output find its original partner?"),
                _ => unreachable!("validated lab deck"),
            };
            let mut forward = compose(self, a, Ingredient { role: other, ..b }, experiment);
            let mut reverse = compose(self, Ingredient { role: other, ..b }, a, experiment);
            for d in [&mut forward, &mut reverse] {
                d.connection = format!(
                    "{} (“{}”) and {} (“{}”) share the {} rule. Add the {} rule as a thought experiment. {question}",
                    a.name, a.action, b.name, b.action, a.role, other
                );
            }
            (
                vec![forward,reverse],
                Some("Both ingredients suggest the same rule. Try adding a second constraint and swapping their jobs.".into()),
            )
        } else {
            (
                vec![
                    compose(self, a, b, experiment),
                    compose(self, b, a, experiment),
                ],
                None,
            )
        };
        if self.kind == "game" && !beach && !picnic {
            directions.push(setting(a, b, experiment));
        }
        let extra = if custom {
            Some("Only the route and constraints come from the receipt. This pair replaces the dealt ingredients.".to_string())
        } else {
            self.concepts().get(2).map(|third| {
                format!(
                    "Set aside {} to test the first two contributions in isolation.",
                    third.name
                )
            })
        };
        let omitted = match (reason, extra) {
            (Some(x), Some(y)) => Some(format!("{x} {y}")),
            (x, y) => x.or(y),
        };
        let mut output = Lab {
            version: VERSION,
            receipt: self.id.clone(),
            target: format!(
                "{} · {} · {} · {}",
                seed::label(self),
                display_name(&self.platform),
                display_name(&self.language),
                self.route.id
            ),
            requested_pair: custom,
            authored_study: self.kind == "game" && (beach || picnic),
            route_check: self.route.test.clone(),
            limits: self.route.limits.clone(),
            ingredients: [a, b],
            omitted,
            directions,
            digest: String::new(),
        };
        let mut hash = Sha256::new();
        hash.update(PACK.replace("\r\n", "\n").trim_end());
        hash.update(serde_json::to_vec(&output).map_err(|e| e.to_string())?);
        output.digest = format!("{:x}", hash.finalize());
        Ok(output)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Deck, Filter};

    #[test]
    fn lab_pack_covers_each_known_angle_once() {
        assert_eq!(ROLES.len(), seed::CONCEPTS.len());
        assert_eq!(ROLES.len(), PACK.lines().count());
        for c in seed::CONCEPTS.iter() {
            let i = ingredient(&c.id).unwrap();
            assert_eq!((i.name, i.action), (c.name, c.angle));
            assert!(!rule(i.role).name.is_empty() && !i.audience.is_empty());
        }
    }

    #[test]
    fn lab_is_bounded_and_does_not_rewrite_any_deal() {
        let deck = Deck::new(
            Filter {
                kind: "game".into(),
                family: "grid".into(),
                platform: "c64".into(),
                ..Default::default()
            },
            23071,
        )
        .unwrap();
        let mut overlapping = 0;
        for index in 0..1000 {
            let card = deck.at(index);
            let before = serde_json::to_vec(&card).unwrap();
            let lab = card.lab("auto").unwrap();
            assert_eq!(lab.directions.len(), 3);
            assert!(!lab.authored_study && !lab.requested_pair);
            assert_eq!(lab.digest, deck.at(index).lab("auto").unwrap().digest);
            assert_eq!(serde_json::to_vec(&card).unwrap(), before);
            assert_ne!(lab.directions[0].test, lab.directions[1].test);
            for d in &lab.directions {
                assert!(
                    lab.ingredients
                        .iter()
                        .all(|i| d.connection.contains(i.action))
                );
                assert!(d.experiment.contains("joystick"));
            }
            if lab.ingredients[0].role == lab.ingredients[1].role {
                assert!(lab.omitted.unwrap().contains("same rule"));
                let (lead, other) = lab.directions[0].name.split_once(" / ").unwrap();
                assert_ne!(lead, other);
                assert_eq!(lab.directions[1].name, format!("{other} / {lead}"));
                overlapping += 1;
            }
        }
        assert!(overlapping > 0);
    }
}
