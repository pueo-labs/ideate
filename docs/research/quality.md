# Do 100 ideas hold together?

December 23, 2026. [Generator](../../src/engine.rs) | [Catalog](../../catalog/README.md) | [Model setup](../models.md)

## Sample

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

All 89 core pitches were revised. Each of 150 allowed pairings now has its own rule and test, including 61 applications of shared constraints. Discover shows the short concept first. Open **One more twist** to inspect a modifier. The full brief keeps both.

## What the local model caught and missed

Ollama ran Qwen 3.8 27B locally in groups of ten. It saw the title, target, route, pitch and first build. In a second pass it also received the product category and separate criteria for games and tools. It labeled 75 of the original 100 coherent, then 74 of 100 on the revision before final copy edits. The prompts differed. The scores do not establish improvement.

The model often treated a useful CLI as a failed game. It also confused recognizing a signal by ear with implementing speech recognition on a microcontroller. Those objections are useful prompts to clarify a pitch. They are poor automatic rejection rules. The next test should randomize old and new versions, blind independent readers to the source and ask which one they can explain, want to try and can prototype. Recheck interest after two days.

## Shadow Department

Draw 4 asks you to reconstruct a fugitive's profile using the shadows of desk objects. A stapler becomes a nose. The handle of a mug can ruin the outline.

For the local refinement trial we checked the [Babylon.js shadow guide](https://doc.babylonjs.com/features/featuresDeepDive/lights/shadows) and supplied a dated note through `IDEATE_RESEARCH`. The guide describes a shadow map from the light's viewpoint. The note proposed comparing a binary mask independently of the displayed soft shadow. Qwen echoed the mask idea and suggested comparing solve times under fixed and moving lights. That is an experiment to run. No browser performance or rendering result was verified.

The image below came from the Rust preview command connected to a temporary loopback adapter using locally installed [FLUX.2 Klein Base 4B](https://huggingface.co/black-forest-labs/FLUX.2-klein-base-4B) weights, 20 steps, guidance 4, seed 23. The external inference runtime used Diffusers. It is separate from the Rust app. The initial render emphasized the stapler. Describing the lamp, objects, wall and target in the scene field made the action more apparent. The lettering and physical shadow alignment still need work.

![Generated concept art for Shadow Department, with a lamp, desk and silhouette](../screenshots/shadow-concept.png)
