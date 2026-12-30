//! A trial describes two separate passes. First establish the goal on a small
//! fixture. Then add a constraint from the other concept and check the difference.
//! Games select cells, devices emit a binary result and workflows handle records.

pub(super) struct Trial {
    pub goal: &'static str,
    pub setup: &'static str,
    pub expected: &'static str,
    pub constraint: &'static str,
    pub variation: &'static str,
    pub changed: &'static str,
}

pub(super) fn game(role: &str) -> &'static Trial {
    match role {
        "trail" => &Trial {
            goal: "Carve a ski run between two flags. Every bend leaves a rut that the next skier must follow. Get both skiers home without crossing the thin ice.",
            setup: "Give the first skier a fork. One branch takes the second skier over ice.",
            expected: "The first skier can finish either way. Only the dry line brings both home.",
            constraint: "An action leaves a track. Following it repeats that action at the next stop.",
            variation: "Mark the first two stops with a track and try changing the second action.",
            changed: "Leaving the track should restore the choice that following it removed.",
        },
        "signal" => &Trial {
            goal: "Conduct a choir of lighthouse beams. Trigger lamps with different delays so their beams meet in one flash. Later verses add lamps with longer delays.",
            setup: "Use a slow lamp with a two-turn delay and a fast lamp with one.",
            expected: "Slow then fast should produce one joint flash. Reverse the order and they miss.",
            constraint: "A warning marks the next unsafe cell one turn early. Act there now or wait out the hazard.",
            variation: "Place a warning on the next planned action, then move it one cell away.",
            changed: "The same move on the same turn should be blocked only under the warning.",
        },
        "reserve" => &Trial {
            goal: "Nurse a rooftop garden through a dry spell. Spend water now to save seedlings or bank it for the final fruiting. Each harvest adds a thirstier crop.",
            setup: "Start with three drops. A seedling needs one today and two at harvest. Offer a decorative fountain for one drop.",
            expected: "Buying the fountain must cost the harvest. Rewind and save all three drops to grow fruit.",
            constraint: "Two restoration tokens can reopen spent cells. Keep one for a late mistake or spend both early.",
            variation: "Try reopening three spent cells with two tokens.",
            changed: "The third stays spent. Undo the second repair and the third becomes possible.",
        },
        "relay" => &Trial {
            goal: "Run a rescue bucket line across a broken aqueduct. Choose where to post each volunteer. Douse each flare before moving the team to the next leak.",
            setup: "Put a pump and a flare four steps apart. Each of three volunteers can pass water one step.",
            expected: "Three one-step passes fall short. Moving the pump one step closer should close the gap.",
            constraint: "Control alternates between the two halves of the map. Pass a turn to act on the same side twice.",
            variation: "Plan two actions on the left half, first consecutively and then with a pass.",
            changed: "Only the sequence with a pass should complete both left-side actions.",
        },
        "gate" => &Trial {
            goal: "Operate a canal lock. Admit a boat, equalize the water, then release it upstream. Chain locks while keeping the lower town dry.",
            setup: "Draw one chamber with a low entrance, high exit and a fill switch.",
            expected: "An open entrance must stop filling. Close it and fill before opening the high exit.",
            constraint: "A pressure plate grants one action behind a barrier. Choose which move earns the pass.",
            variation: "Put two actions behind the barrier and step on the plate just once.",
            changed: "Only the first action should work until the plate is pressed again.",
        },
        "window" => &Trial {
            goal: "Run a shadow theater. Position cutouts so their shadows meet at the right verse, then chain scenes into a performance without dropping the curtain.",
            setup: "One shadow lasts through turns two and three. Cue a second for one turn.",
            expected: "A cue on three makes the duet. Moving it to four must leave a solo.",
            constraint: "One marked cell accepts commands on even turns only. Waiting advances the clock.",
            variation: "Try the same marked cell on turns three and four.",
            changed: "Only the even turn accepts the action. Moving the marker frees the old cell.",
        },
        "disguise" => &Trial {
            goal: "Direct a costume chase. Identify the understudy by a repeated gesture before the masks change. Later casts trade costumes mid-scene.",
            setup: "Place two masked actors at opposite ends. Only one bows twice. Swap their masks after the first bow.",
            expected: "Following the gesture must still find the same actor. Following the mask should fail.",
            constraint: "A decoy copies one cell's appearance. Spend a turn inspecting the pair before committing.",
            variation: "Swap the decoy and original while keeping their pictures identical.",
            changed: "An inspection should reveal the swap. A remembered position alone should be unreliable.",
        },
        "match" => &Trial {
            goal: "Rebuild a shattered window by pairing shards with complementary edges. Each fitted pair locks into place. Leave an opening for the final pane.",
            setup: "Offer a universal shard and a blue-only shard for one blue and one red socket.",
            expected: "Filling blue with the universal shard strands red. Undo it and reserve the universal shard for red.",
            constraint: "Linked cells share one use. Activating either locks the other for the round.",
            variation: "Link two useful cells. Reverse which one gets used first.",
            changed: "The first selection should determine which later action becomes unavailable.",
        },
        "transform" => &Trial {
            goal: "Sculpt a tiny delta. Turn sand into channels and raise displaced sand into levees. Irrigate two farms without flooding the village.",
            setup: "Fork a stream toward a farm and a village. One dig creates one mound.",
            expected: "Placing the mound on the village branch should protect it. Reversing the branches should flood it.",
            constraint: "A switch exchanges the contents of two cells. Move a useful piece or clear an obstruction.",
            variation: "Put a useful piece opposite an empty space and toggle the switch twice.",
            changed: "The first toggle must change the available location. The second restores it without duplicating the piece.",
        },
        "proof" => &Trial {
            goal: "Excavate a buried street. Spend a limited dig budget to test competing maps. Publish a reconstruction only when a single map fits every find.",
            setup: "Draw two maps with one common well and a wall in different cells. Allow one dig.",
            expected: "Digging the well cannot distinguish the maps. Testing either disputed wall must eliminate one.",
            constraint: "A disputed cell can be used only after a neighboring cell has recorded a clue.",
            variation: "Try a disputed action before and after collecting its clue.",
            changed: "A clue from the wrong neighbor must leave the action locked. The matching clue releases it.",
        },
        _ => unreachable!("validated lab deck"),
    }
}

// A round has an input phase and a separate reporting phase. A reporting
// gesture must never accidentally become the first event of the next round.
pub(super) fn device(role: &str) -> &'static Trial {
    match role {
        "trail" => &Trial {
            goal: "A pocket route checker remembers a left or right turn as a short or long press. At the finish it reports whether the return path retraced the route in reverse with turns inverted.",
            setup: "Record left, left, right. Return left, right, right.",
            expected: "The return matches. Flip its last turn and it must fail.",
            constraint: "Keep the last two results for a reverse replay.",
            variation: "Record a pass followed by a failure and request history.",
            changed: "Read failure then pass. A third read must stop rather than invent an older result.",
        },
        "signal" => &Trial {
            goal: "A reaction booth times a response to a surprise cue. A press before the cue is a false start. Beat a personal threshold to pass the round.",
            setup: "Set a cue at tick ten and a three-tick allowance. Respond at tick twelve.",
            expected: "Twelve passes. Nine is a false start and fourteen is too late.",
            constraint: "Repeat the result until the recipient acknowledges it.",
            variation: "Skip one acknowledgement and then confirm twice.",
            changed: "One repeat should occur. The second confirmation must not create another round.",
        },
        "reserve" => &Trial {
            goal: "A shared rehearsal timer gives a band a fixed pool of solo time. Start and stop each solo with a press. The final player sees whether any time remains.",
            setup: "Give the group ten ticks. Use four ticks, pause for five and spend another five.",
            expected: "One tick remains. Spend it and the next solo must be refused until a new session.",
            constraint: "Buffer two unread results and flag overflow instead of dropping the oldest.",
            variation: "Finish three rounds without reading a result, then free one slot.",
            changed: "The first two results survive. The third must wait for space and appear only once.",
        },
        "relay" => &Trial {
            goal: "A talking stick tracks equal speaking time for two people. A tap hands the floor to the other speaker. End the discussion to check whether their totals are within one tick.",
            setup: "Hand over at tick four and end at tick eight.",
            expected: "Four ticks each passes. Hand over at two instead and the split must fail.",
            constraint: "Alternate which of two people can claim a result, using a tap for one and a hold for the other.",
            variation: "Claim twice with a tap, then try a hold.",
            changed: "The second tap must leave the result waiting for the other person.",
        },
        "gate" => &Trial {
            goal: "A tabletop exhibit lets a visitor arm a reveal with a long hold and trigger it with a short tap. A stray touch should leave the exhibit asleep.",
            setup: "Arm for three ticks, release and tap within two ticks.",
            expected: "The armed tap succeeds once. Repeating it without another hold must fail.",
            constraint: "Require a deliberate hold before clearing the result.",
            variation: "Try a one-tick tap and then a three-tick hold to clear.",
            changed: "Only the hold should clear the report and allow a fresh attempt.",
        },
        "window" => &Trial {
            goal: "A miniature photo finish judges whether two taps bracket a passing light. Move the cue between rounds and learn to anticipate its timing.",
            setup: "Put the cue at tick five. Tap at ticks four and six.",
            expected: "The cue is inside the window. Shift both taps three ticks later and it must fall outside.",
            constraint: "Allow a two-tick review window before archiving the result.",
            variation: "Request a review one tick after completion and then three ticks after completion.",
            changed: "Only the early request should show the live result. The late one should report expiry.",
        },
        "disguise" => &Trial {
            goal: "A bluff referee records a hidden short or long choice, then takes a guess from a second player. Report a match only after both have committed.",
            setup: "Hide a long choice. Try a short guess, then repeat with a long guess.",
            expected: "Only the second round matches. No output should reveal the first choice during guessing.",
            constraint: "Give a neutral completion cue and reveal the result only on request.",
            variation: "Compare a passing and a failing round before and after reveal.",
            changed: "Both completion cues must look identical until the reveal distinguishes the outcomes.",
        },
        "match" => &Trial {
            goal: "A calibration game asks a player to reproduce a duration from memory. Hold once to set a target, then hold again to match it within one tick.",
            setup: "Set a five-tick target and try holds of four and seven ticks.",
            expected: "Four passes and seven fails. A new target must replace the old one.",
            constraint: "Compare consecutive results and flag a change in outcome.",
            variation: "Submit two passes and one failure.",
            changed: "Only the transition to failure should flag a change. Clear the comparison before the next session.",
        },
        "transform" => &Trial {
            goal: "A pocket code tutor turns short and long presses into binary digits. Build a three-bit number to match a target and clear the register for the next puzzle.",
            setup: "Set the target to five. Enter long, short, long with the most significant bit first.",
            expected: "101 passes. Swap the last two presses to get 110 and a miss.",
            constraint: "Let a reader switch between counting flashes and timing one pulse.",
            variation: "Encode pass as one unit and fail as two. Change the representation after a round.",
            changed: "The representation must change while the decoded result stays identical.",
        },
        "proof" => &Trial {
            goal: "A practice lap verifier records start, checkpoint and finish presses. Accept a lap only if the checkpoint was logged between the two ends.",
            setup: "Use short, long, short for a complete lap. Omit the middle press on the next attempt.",
            expected: "Only the first lap qualifies. A late checkpoint cannot repair the closed lap.",
            constraint: "Attach a sequence number to each result and expose gaps on replay.",
            variation: "Replay results one, three and three, then restore the missing second entry.",
            changed: "Report one gap and one duplicate. Filling the gap must leave three distinct results.",
        },
        _ => unreachable!("validated lab deck"),
    }
}
