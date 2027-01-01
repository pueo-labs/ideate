//! Independent offline hypotheses. Never write a recipe into a dealt card.
use super::{Card, dice, display_name, seed};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, sync::LazyLock};

const PACK: &str = include_str!("../../catalog/lab.deck");
mod activities;

const VERSION: &str = "lab-2";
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
    /// Legacy beach/picnic study indicator; not the new dice full-model coverage flag.
    pub authored_study: bool,
    pub route_check: String,
    pub limits: Vec<String>,
    pub ingredients: [Ingredient; 2],
    pub omitted: Option<String>,
    pub directions: Vec<Direction>,
    // Omitted for historical lab-2 reports: keep their exact serialized bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dice: Option<dice::DiceReport>,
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

// A workflow mixes one decision with a separate safeguard. The operator
// can replay each failure on a fresh copy without corrupting the input.
struct Rule {
    name: &'static str,
    principle: &'static str,
    task: &'static str,
    sample: &'static str,
    job: &'static str,
    guard: &'static str,
    check: &'static str,
}
fn rule(role: &str) -> &'static Rule {
    match role {
        "trail" => &Rule {
            name: "Breadcrumbs",
            principle: "the order of past steps affects the next choice",
            task: "path tracer",
            sample: "Trace one case through stops A, B, A and another through A, B, C.",
            job: "Trace each case through its handoffs and flag the first place it doubles back.",
            guard: "Flag a repeated stop and keep the previous one for undo.",
            check: "Flag only the second A in the looping case.",
        },
        "signal" => &Rule {
            name: "Call and Response",
            principle: "a cue matters only if someone responds to it",
            task: "missing reply tracker",
            sample: "Send two requests and reply twice to the first.",
            job: "Catch requests that were sent but never acknowledged and draft one reminder per owner.",
            guard: "Wait for a matching acknowledgement before clearing the pending flag.",
            check: "Clear only the first request and leave one reminder for the second.",
        },
        "reserve" => &Rule {
            name: "Last Scoop",
            principle: "using the last unit now removes a later option",
            task: "capacity planner",
            sample: "Offer one free slot to two requests, then cancel the winner.",
            job: "Set a daily allowance of review slots. Preview who loses a slot when a rush request jumps the queue.",
            guard: "Never assign the last slot twice. Free it on cancellation for the next request.",
            check: "The waiting request must advance exactly once when the slot reopens.",
        },
        "relay" => &Rule {
            name: "Change of Hands",
            principle: "one participant takes over where another stopped",
            task: "shift handover log",
            sample: "Interrupt an ownership transfer and replay it twice.",
            job: "Find cases stranded between shifts and propose a successor for each.",
            guard: "Keep the previous owner responsible until a successor accepts.",
            check: "Keep one owner after both retries.",
        },
        "gate" => &Rule {
            name: "Guest List",
            principle: "one condition must be met before the next action",
            task: "permission checkpoint",
            sample: "Withdraw one approval between preview and commit.",
            job: "Separate approved cases from those waiting for permission to proceed.",
            guard: "Block unapproved changes but leave a visible preview.",
            check: "Only the revoked case should return to review.",
        },
        "window" => &Rule {
            name: "Last Crossing",
            principle: "the same action works at one time and fails at another",
            task: "deadline simulator",
            sample: "Delay a shift by ten minutes with five and twenty minutes of slack on two tasks.",
            job: "Group requests by deadline. Preview what will slip if the next shift starts late.",
            guard: "Flag an expired time slot before confirming a change.",
            check: "Only the shorter margin should fail.",
        },
        "disguise" => &Rule {
            name: "Borrowed Badges",
            principle: "the visible identity can differ from the underlying one",
            task: "alias exporter",
            sample: "Export two records for one person, including one malformed row.",
            job: "Prepare a review copy with stable aliases in place of real names.",
            guard: "Use local aliases in shared reports and error messages.",
            check: "Two records for one person must use one alias. Search the export and its errors for the original name.",
        },
        "match" => &Rule {
            name: "Odd Couples",
            principle: "a match depends on which difference matters",
            task: "duplicate finder",
            sample: "Submit two records with one shared label but different dates.",
            job: "Pair incoming records with likely counterparts and let a reviewer split a mistaken match.",
            guard: "Leave ambiguous matches in a separate queue.",
            check: "Keep both dated records available until the operator confirms a match.",
        },
        "transform" => &Rule {
            name: "Switchyard",
            principle: "a change of form should preserve something recognizable",
            task: "label translator",
            sample: "Give two sources the same code with different meanings.",
            job: "Translate conflicting labels from two lists into a common vocabulary with a reversible map.",
            guard: "Retain the original labels so a bad conversion can be undone.",
            check: "Both meanings must survive a round trip to the original format.",
        },
        "proof" => &Rule {
            name: "Paper Trail",
            principle: "a claim can be checked against an independent trace",
            task: "evidence audit",
            sample: "Remove a supporting record and duplicate another.",
            job: "Catch cases marked complete without a supporting record and draft an exception list.",
            guard: "Link each decision to its original evidence.",
            check: "Reopen only the case with missing evidence.",
        },
        _ => unreachable!("validated lab deck"),
    }
}

fn playground(card: &Card) -> Result<&'static str, String> {
    let caps = &card.route.capabilities;
    let has = |tag: &str| caps.iter().any(|s| s == tag);
    match (card.kind.as_str(), card.family.as_str()) {
        ("game", "grid") if card.platform == "c64" => Ok(
            "Use an 8 by 8 character map and a joystick cursor. Fire selects a cell. Count tile bytes separately from code and screen memory.",
        ),
        ("game", "grid") if has("cli") || has("tui") => Ok(
            "Print an 8 by 8 character board. Replay the same typed moves and compare the final text grids.",
        ),
        ("game", "grid") => Ok(
            "Mark selectable cells on an 8 by 8 board. Keep the turn count visible and allow a wait.",
        ),
        ("game", "spatial") => Ok(
            "Block out two levels. Stack two selectable locations vertically and check that changing height changes which one you can reach.",
        ),
        ("app", "utility")
            if card
                .platform
                .split(',')
                .all(|p| matches!(p, "ios" | "android" | "ipados")) =>
        {
            Ok("On each touch target, preview a change with one finger and undo it.")
        }
        ("app", "utility") => Ok(
            "Compare before and after in two panes. Repeat one edit with the keyboard on every target.",
        ),
        ("tool", "data") => {
            Ok("Pipe synthetic records through a dry run. Verify the input stays byte-identical.")
        }
        ("service", "service") => {
            Ok("Use a local handler. Interrupt after one acknowledgement and redeliver the batch.")
        }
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

fn compose(card: &Card, a: Ingredient, b: Ingredient, target: &str) -> Direction {
    let (lead, partner) = (rule(a.role), rule(b.role));
    let name = format!("{} / {}", lead.name, partner.name);
    let (base, second, mode, change, recovery) = match card.kind.as_str() {
        "game" => (
            activities::game(a.role),
            activities::game(b.role),
            "Mechanic",
            "Next board",
            "Rewind one turn to try a different choice.",
        ),
        "firmware" => (
            activities::device(a.role),
            activities::device(b.role),
            "Analogy",
            "Reporting phase",
            "Reset to a clean round without replaying the last input.",
        ),
        _ => {
            let host = match card.kind.as_str() {
                "tool" => "command",
                "service" => "service",
                _ => "app",
            };
            let recovery = match card.kind.as_str() {
                "tool" => {
                    "Print the proposed changes separately from rejected rows. Fix one row and rerun against the original."
                }
                "service" => {
                    "Process incoming events once per ID. Replay a failed event without repeating successful changes."
                }
                _ => "Preview the difference, undo one change and reopen the saved view.",
            };
            return Direction {
                name,
                mode: "Utility",
                pitch: format!(
                    "{} {host} for {}. {} {} {recovery}",
                    display_name(partner.task),
                    a.audience,
                    partner.job,
                    lead.guard
                ),
                connection: format!(
                    "The safeguard comes from {} (“{}”), where {}. The main decision comes from {} (“{}”), where {}.",
                    a.name, a.action, lead.principle, b.name, b.action, partner.principle
                ),
                experiment: format!(
                    "{target} {} On a fresh copy, try the safeguard. {}",
                    partner.sample, lead.sample
                ),
                test: format!("{} Safeguard · {}", partner.check, lead.check),
            };
        }
    };
    Direction {
        name,
        mode,
        pitch: format!("{} {change} · {} {recovery}", base.goal, second.constraint),
        connection: format!(
            "Take a rule from {} (“{}”), where {}. Add a twist from {} (“{}”), where {}.",
            a.name, a.action, lead.principle, b.name, b.action, partner.principle
        ),
        experiment: format!(
            "{target} {} Then add the constraint. {}",
            base.setup, second.variation
        ),
        test: format!("{} Second pass · {}", base.expected, second.changed),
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
        let dice_report = if self.engine == super::DICE_ENGINE_VERSION {
            let modifier = self.modifier();
            let wide = self.filter.die == "d20";
            if !matches!(self.filter.die.as_str(), "d6" | "d20")
                || modifier.is_some() != wide
                || (!wide && !self.variation.is_empty())
                || self.concepts().len() != 2
            {
                return Err("Invalid dice composition receipt".into());
            }
            let seed_value = u64::from_str_radix(&self.seed, 16).map_err(|_| "Invalid seed")?;
            let rolled = super::face(seed_value, self.index, wide);
            if wide && modifier != dice::Modifier::from_face(rolled) {
                return Err("Dice modifier does not match the receipt".into());
            }
            // The existing route qualification remains authoritative. Full
            // authored game design covers one concrete pair, not every draw.
            let complete = (self.kind == "game"
                && self.family == "grid"
                && pair.contains(&"origami")
                && pair.contains(&"lighthouse keepers"))
            .then(|| dice::fold_light(modifier, &self.route.id, &self.route.test));
            if let Some(m) = modifier {
                for d in &mut directions {
                    d.connection
                        .push_str(&format!(" Modifier hypothesis: {}", m.constraint()));
                    d.test.push_str(" Compare the same decisions with and without that constraint; do not call it qualified from prose alone.");
                }
            }
            if let Some(full) = &complete {
                directions.push(Direction {
                    name: full.title.into(),
                    mode: "Authored full concept (abstract model, unplaytested)",
                    pitch: full.description(),
                    connection: "Origami toggles the modeled orientation; lighthouse illumination attempts delivery. Removing either action prevents completing the voyage; no geometric optics or grid simulation is implemented.".into(),
                    experiment: format!("Follow the modeled three-voyage action witness: {}. A separate implementation experiment is proposed, not executed: {experiment}", full.witness_text()),
                    test: format!("The model witness must deliver all three vessels within its lamp budget. A wrong attempt spends one lamp without delivering. Separate route qualification (not executed by the model): {}", full.route_test),
                });
            } else {
                // UI renders these same Direction strings in CLI, TUI, desktop
                // and copy/export; no fabricated complete recipe or capability.
                directions.push(Direction {
                    name: "Full concept coverage".into(),
                    mode: "Not yet authored",
                    pitch: "These directions are hypotheses, not a complete authored experience for this pair and route.".into(),
                    connection: modifier.map_or_else(|| "No extra constraint on d6.".into(), |m| format!("Retain the typed d20 constraint: {}", m.constraint())),
                    experiment: "Develop a goal, repeated choices, consequences, progression and a finite ending before calling this a full concept.".into(),
                    test: "A playable or executable full-loop witness is still missing.".into(),
                });
            }
            Some(dice::DiceReport {
                version: dice::VERSION,
                die: self.filter.die.clone(),
                face: rolled,
                modifier,
                coverage: if complete.is_some() {
                    "authored-state-model-not-playtested"
                } else {
                    "hypotheses-only"
                },
                complete,
            })
        } else {
            None
        };
        let mut output = Lab {
            version: if dice_report.is_some() {
                "lab-3-dice"
            } else {
                VERSION
            },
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
            dice: dice_report,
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
    fn dice_lab_full_concept_is_shared_and_versioned() {
        for die in ["d6", "d20"] {
            let filter = Filter {
                die: die.into(),
                pair: "origami,lighthouse-keepers".into(),
                kind: "game".into(),
                family: "grid".into(),
                platform: "c64".into(),
                ..Default::default()
            };
            let card = Deck::new(filter, 42).unwrap().at(0);
            let lab = card.lab("auto").unwrap();
            let report = lab.dice.as_ref().unwrap();
            assert_eq!(lab.version, "lab-3-dice");
            assert!(!lab.authored_study, "legacy study indicator only");
            assert_eq!(report.modifier, card.modifier());
            assert_eq!(
                report
                    .complete
                    .as_ref()
                    .unwrap()
                    .witness
                    .last()
                    .unwrap()
                    .after
                    .voyage,
                3
            );
            assert!(lab.text().contains("Fold the Light"));
            assert!(lab.text().contains("Voyage one"));
            assert_eq!(lab.digest, card.lab("auto").unwrap().digest);
            let json = serde_json::to_value(&lab).unwrap();
            assert_eq!(
                json["dice"]["coverage"],
                "authored-state-model-not-playtested"
            );
            assert_eq!(json["dice"]["modifier"].is_null(), die == "d6");
            if let Some(m) = report.modifier {
                assert!(lab.text().contains(m.constraint()));
            }
        }
    }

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
    #[test]
    fn changing_the_rule_changes_the_experiment_even_without_a_title() {
        // One known example of each role. Keep all chosen routes fixed.
        let inputs = [
            "maps",
            "bees",
            "dragons",
            "postcards",
            "passwords",
            "tides",
            "art-forgery",
            "auctions",
            "seeds",
            "alibis",
        ];
        for (kind, family, target) in [
            ("game", "grid", "c64"),
            ("game", "spatial", "windows"),
            ("app", "utility", "ios"),
            ("tool", "data", "linux"),
            ("service", "service", "linux"),
            ("firmware", "device", "esp32-c3"),
        ] {
            let card = Deck::new(
                Filter {
                    kind: kind.into(),
                    family: family.into(),
                    platform: target.into(),
                    ..Default::default()
                },
                517,
            )
            .unwrap()
            .at(0);
            let mut experiments = std::collections::BTreeSet::new();
            let mut checks = std::collections::BTreeSet::new();
            for a in inputs {
                for b in inputs {
                    if a == b {
                        continue;
                    }
                    let lab = card.lab(&format!("{a},{b}")).unwrap();
                    let d = &lab.directions[0];
                    assert!(experiments.insert(d.experiment.clone()), "{kind} {a} {b}");
                    assert!(checks.insert(d.test.clone()), "{kind} {a} {b}");
                    assert_ne!(d.pitch, lab.directions[1].pitch);
                    assert_eq!(lab.receipt, card.id);
                    assert_eq!(lab.limits, card.route.limits);
                    if kind == "game" {
                        assert_eq!(lab.directions[2].mode, "Setting");
                    }
                }
            }
            // A new noun in the same role is not a different decision.
            let same = card.lab("maps,bees").unwrap();
            let swapped = card.lab("maps,fireflies").unwrap();
            assert_ne!(same.ingredients[1].name, swapped.ingredients[1].name);
            assert_eq!(
                same.directions[0].experiment,
                swapped.directions[0].experiment
            );
            assert_eq!(same.directions[0].test, swapped.directions[0].test);
            card.validate().unwrap();
        }
    }

    #[test]
    fn trials_include_a_failure_and_a_way_back() {
        for (kind, family, platform, pair, setup, outcome, repair) in [
            (
                "game",
                "grid",
                "c64",
                "bees,tides",
                "two-turn delay",
                "Reverse the order",
                "Rewind",
            ),
            (
                "game",
                "spatial",
                "windows",
                "auctions,postcards",
                "blue-only shard",
                "strands red",
                "Undo",
            ),
            (
                "firmware",
                "device",
                "esp32-c3",
                "tides,maps",
                "tick five",
                "fall outside",
                "Reset",
            ),
            (
                "app",
                "utility",
                "ios",
                "bees,dragons",
                "two requests",
                "waiting request",
                "undo",
            ),
            (
                "service",
                "service",
                "linux",
                "dragons,postcards",
                "ownership transfer",
                "one owner",
                "Replay",
            ),
            (
                "tool",
                "data",
                "linux",
                "alibis,seeds",
                "two sources",
                "round trip",
                "rerun",
            ),
        ] {
            let card = Deck::new(
                Filter {
                    kind: kind.into(),
                    family: family.into(),
                    platform: platform.into(),
                    ..Default::default()
                },
                129,
            )
            .unwrap()
            .at(0);
            let lab = card.lab(pair).unwrap();
            let d = &lab.directions[0];
            assert!(d.experiment.contains(setup), "{pair}: {}", d.experiment);
            assert!(d.test.contains(outcome), "{pair}: {}", d.test);
            assert!(
                d.pitch.contains(repair) || d.test.contains(repair),
                "{pair}"
            );
        }
    }
}
