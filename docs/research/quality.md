# Do 100 ideas hold together?

December 23, 2026. [Generator](../../src/engine.rs) | [Catalog](../../catalog/README.md) | [Model setup](../models.md)

## Concept cards, 2026-12-24

The short cards below were clear, but they had already decided what the idea was, and it was often a gimmick. The current deck deals a kind of project and two concepts, and leaves the idea to you or the workshop. [Why](generators.md#what-we-got-wrong)

`ideate audit` finds no repeated concept in 100 cards for any main filter, where the previous deck repeated a rule at card 41. The last reading round covered 60 cards, by one reader who worked on the list. Pairs like *moss × laundromats* and *abandoned stations × very old tortoises* suggest something at once. A few, like *gravity × parkour*, are closer to jelly than ants.

## Short cards, 2026-12-24

The matched deck below fixed poor pairings and left a bigger problem. Cards were long, very specific and sometimes unclear about what they were. One reader answered a game card with "how is that a game?"

The new deck joins a form, a theme and a rule in one sentence. [Why it is built this way](generators.md). It was corrected by dealing and reading several hundred cards, with the last two rounds covering about 260.

| Last problems found | Fix |
| --- | --- |
| Voice memo apps filled half of a productivity deal | Families get room in proportion to what fits |
| A metronome you search by humming, turns in a snake game | Rules now name what a form has to have |
| A group vote for the last person on Earth | The last four people on Earth |
| "The controls swap every time you score. There is no score." | The score is never shown |
| "The whole thing works by text message. It still makes sense printed on paper." | It still makes sense read out loud |

This was one reader who also worked on the lists, so it shows that known faults were removed. It does not show that people like the cards.

## Matched deck, 2026-12-24

The previous generator could pair any setting in a family with any activity. Reading its cards turned up the same complaint again and again: each half was fine, and they had nothing to do with each other. It also copied the pitch into the reason on every mixed card in a sample of 2,700.

That deck tagged both halves and was corrected over several rounds of dealing and reading.

| Round | Cards read | Poor fits |
| --- | ---: | ---: |
| 1 | 72 | about 17% |
| 2 | 75 | about 13% |
| 3 | 125 | about 6% |
| 4 | about 100 | 5 to 6% |
| 5 | 100 | 4 clear, about 3 borderline |

The four clear ones in round five were then fixed: a private vote about rebuilding a stage, a talking fridge that had to survive in a pocket, a laugh matched by finding the least similar takes, and lost-property photos for getting a dinosaur through a door.

These are one reader's judgments, made by the author of the rules with the rules in mind. Treat them as a record of progress, not a measured error rate.

| First repeated activity | Before | Now |
| --- | ---: | ---: |
| Services | card 7 | card 31 |
| Firmware | card 6 to 8 | card 31 |
| NES | card 12 to 15 | card 34 |
| All games | card 61 to 63 | card 88 |

"Before" is the range over three seeds of 200 cards. "Now" is the worst of three.

## Source build, 100 individual editorial rounds

At seed 42 the previous engine yielded 56 distinct core ideas in 100 positions. The revised deck has 100 eligible core ideas. We reviewed one position at a time with model servers stopped, edited its source and regenerated it before moving on. A temporary build loaded the working JSON on each invocation. The production build embeds those files. The 100 rounds changed 14 pitches, 61 first builds, 15 acceptance tests and 10 explanations of value. Related variations received a consistency pass afterward.

- **Meet Me Kal** had a test that sent the traveler to a party held yesterday. Now the past-tense branch lets them call home to hear what they missed.
- **Recipe Witness Protection** offers a change of texture. Choose crisp dumplings or cold noodles, then check only the relevant ingredients. This replaces the portion ledger.
- **Shadow Department** now tests the player's ability to rotate a stapler under a fixed lamp. Moving the lamp broke the premise.
- **One More Song** goes straight to the encore when every table nominates the same song. Otherwise nobody could vote for it.

Before adding procedural composition, a release-mode check of seeds 0 through 99 plus 731 and 19863 covered 10,200 cards. Each default run had 100 distinct core IDs, the 3/5/2 tone mix and one legacy route per ten. Across those runs all 161 eligible idea and variation pairings appeared. This measures scheduling and coverage. It cannot establish that every idea is good. That version repeated the same 100 concepts across seeds.

An earlier experimental critique gave 98 of 100 cards the same score and proposed game incentives for practical utilities. We discarded those scores. An optional local model may suggest a refinement after generation, but it does not judge the offline catalog.

## Composition and a second audit

The first composition study used ten families. Each setting has an activity, a compatible rule and corresponding checks. The [mix packs](../../catalog/mixes) contain 100 settings, 36 mechanics and 27 rules. Counting the Cartesian product within each family gives 1,302 combinations before optional twists. The 100 authored concepts also remain eligible. That count measures data combinations only. Reusing the same mechanic in different settings can still feel repetitive. A narrow profile can exhaust the available choices.

For example, an early version sent two mirrored pieces to opposite exits while relocating a single exit. The timed shortcut now works with one or two pieces. A skating game referred to a throttle. The revised control changes speed directly. The packing list became a dependency rehearsal. Each card now carries a longer product outline alongside a test small enough to try first.

Repeated the release-mode audit across the same 102 seeds after composition. All 10,200 cards passed the ID, tone and legacy distribution checks. The 1,020 groups of ten averaged 7.05 distinct families. This is an automated regression check. The 100 manual edits above were on the earlier authored material. Blind review of the new combinations remains open.

## Preference and continuity review on 2026-12-23

[Ten more rules](../../catalog/encounters.json) give the shorter audio, data, hardware, sketch and spatial decks two more decisions each. The current 37 rules give 1,470 family-compatible combinations plus 100 authored originals. A blind loudness comparison, for example, addresses a concrete problem when comparing takes. Each new rule carries a trial and a separate check for its optional twist.

Run `ideate batch --seed 731 --count 1000 --top 50 --path review-731-new` in a fresh directory. The previous build at 918fccc and the new build produced the following results.

| Measure | Previous | New |
| --- | ---: | ---: |
| Distinct idea IDs | 916 | 1,000 |
| Distinct premise strings | 961 | 1,000 |
| Distinct titles | 502 | 502 |
| Distinct product outlines | 136 | 136 |
| Distinct settings among 50 finalists | 37 | 50 |
| Distinct product outlines among 50 finalists | 36 | 50 |

The first twelve finalists already had twelve distinct outlines in both runs. The gains appeared in longer lists. This comparison changes both the pool and ranking. It does not isolate their individual effects or demonstrate greater human enjoyment. Other seeds, settings and filters can repeat.

A local Qwen4 35B A3B trial through llama.cpp rewrote a mirrored salt-marsh puzzle for NES. The draft changed the shortcut rule. A separate continuity pass restored the one-turn opening every third turn and its negative test but still imagined collapsing ground. The original test now accompanies every proposal. In a second test on a macOS repair-kit tool the model used a borrowed soldering station to illustrate missing dependencies. Two online sources were retrieved. These are individual observations, with no human preference scores. The scene direction is editable before any optional image request.

## Local design review on 2026-12-23

This review adapts the divergent and convergent work in the [Design Council Double Diamond](https://www.designcouncil.org.uk/our-resources/the-double-diamond/) and the practice of [testing risky assumptions first](https://www.gov.uk/service-manual/agile-delivery/how-the-alpha-phase-works). One model takes three roles, so the passes are correlated. The original remains available.

Used a local Qwen4 35B A3B IQ4_XS model served by llama.cpp on loopback. For a mirrored detective puzzle, Riff proposed using the detective's own evidence tape as a barrier for her reflection. A revision both removed and relied on the single-use jump. A comparison with [PuzzleScript](https://www.puzzlescript.net/Documentation/rules.html) also tempted the model to abandon the requested stack. The editor now asks for one consistent rule set and a target-specific test. Structured output rejects missing fields. It cannot prove semantic consistency.

For the macOS AppKit roll at seed 14, index 2, Sterling proposed indicating which repairs become impossible when a volunteer removes a tool. Removing the middle item in a chain of three gives the team a test. The [Trello overview](https://trello.com/guide/trello-101) was a workflow comparison. The [Xcode requirements table](https://developer.apple.com/xcode/system-requirements) supplied platform context. A model-suggested deployment minimum was unverified. The tool now separates the retrieved table row from the proposal. Verify current stable versions independently.

## Earlier sample, version 0.1.1

We compared the original and revised decks at seed 731, positions 0 through 99, with no filters. Use a fresh directory to reproduce the raw sample.

```sh
ideate batch --seed 731 --count 100 --top 12 --path review-731
ideate brief --seed 731 --index 4 --format markdown
```

There were **61 distinct core ideas, 84 distinct pitch texts and 53 stack routes before the platform preference change**. The sample contained 30 grounded, 50 twisted and 20 wild cards. Of the 100 draws, 64 included an optional variation. The same idea can surface again across ten-card blocks, including on a different platform. The shorter `roll` command suppresses duplicate combinations and returned 97 rows in the original sample.

We kept the same idea, variation and stack at every position for the writing comparison. A separate platform pass then changed five of those routes to cover more systems, leaving 52 distinct routes in the final sample. Each concept needed a person with a reason to use it, a specific action and a consequence. A game's mechanic should create a decision or skill to learn. A utility should address a recognizable problem. We checked whether the twist changes the central action and whether the proposed first build and test can demonstrate it. These are editorial and logical checks. Nobody has playtested 100 working products.

## What changed

| Draw | Problem | Revision |
| --- | --- | --- |
| 7 | A cable's direction rule sounded inconsistent with reversible links. | A link remembers the last trip. Choose which fault gets to use it first. |
| 11 | The score joke carried the game. | In a wall-ball duel a direct goal flips gravity at seven. A bank shot skips the flip. |
| 24 | A five-dodge target had just three attacks. | Three lunge patterns repeat until the boss surrenders. |
| 26 | A gazebo inspection sounded bolted onto an asteroid defense game. | The required roof tiles reflect the laser. A protected hydrangea constrains the path. |
| 41 | An oven somehow washed a pan. | Spend the last worker slot on either an order or cleanup for the next shift. |
| 44 | A knot inexplicably changed a glider's wingspan. | A catch releases extra towline for one gap. |
| 53 | The model assumed the hardware recognized audio. | The player hears the three-note cue and taps a button. The board only has to play the notes and read inputs. |
| 82 | A meeting calculator stopped at multiplication. | Compare which guests need to be there for each agenda item. |

All 89 core pitches were revised. Each of 150 allowed pairings now has its own rule and test, including 61 applications of shared constraints. Discover shows the short concept first. The current desktop shows the modifier inline. The full brief keeps both.

## What the local model caught and missed

Ollama ran Qwen 3.8 27B locally in groups of ten. It saw the title, target, route, pitch and first build. In a second pass it also received the product category and separate criteria for games and tools. It labeled 75 of the original 100 coherent, then 74 of 100 on the revision before final copy edits. The prompts differed. The scores do not establish improvement.

The model often treated a useful CLI as a failed game. It also confused recognizing a signal by ear with implementing speech recognition on a microcontroller. Those objections are useful prompts to clarify a pitch. They are poor automatic rejection rules. The next test should randomize old and new versions, blind independent readers to the source and ask which one they can explain, want to try and can prototype. Recheck interest after two days.

## Shadow Department

Draw 4 asks you to reconstruct a fugitive's profile using the shadows of desk objects. A stapler becomes a nose. The handle of a mug can ruin the outline.

For the local refinement trial we checked the [Babylon.js shadow guide](https://doc.babylonjs.com/features/featuresDeepDive/lights/shadows) and supplied a dated note through `IDEATE_RESEARCH`. The guide describes a shadow map from the light's viewpoint. The note proposed comparing a binary mask independently of the displayed soft shadow. Qwen echoed the mask idea and suggested comparing solve times under fixed and moving lights. That is an experiment to run. No browser performance or rendering result was verified.

The image below came from the Rust preview command connected to a temporary loopback adapter using locally installed [FLUX.2 Klein Base 4B](https://huggingface.co/black-forest-labs/FLUX.2-klein-base-4B) weights, 20 steps, guidance 4, seed 23. The external inference runtime used Diffusers. It is separate from the Rust app. The initial render emphasized the stapler. Describing the lamp, objects, wall and target in the scene field made the action more apparent. The lettering and physical shadow alignment still need work.

![Generated concept art for Shadow Department, with a lamp, desk and silhouette](../screenshots/shadow-concept.png)
