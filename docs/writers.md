# The writers

[Overview](../README.md) | [Discovery](discovery.md) | [Roadmap](../ROADMAP.md)

All four writers are included in the Rust desktop build. Choose one in Settings or turn them off. The original design sheet below shows the characters side by side. [Current native screen](screenshots/native-writers.png).

![Four pixel writers pitching their ideas. Glitch is a cream CRT robot, Sterling is a gray-haired man in a suit, Morse is an owl with round spectacles and Riff is a landscape painter showing a miniature sunset.](screenshots/writers-draft.png)

## Read an idea before making a choice

New profiles see [optional setup](discovery.md) above a live pitch. Choose Steady or Adventurous, switch writer, or make a separate personal mix for each writer. Existing preferences follow the writer that was active before the update. Off has a separate mix and external packs share one additional mix. Appearance, motion and the writer influence switch are global. Returning users can open Settings > Rolls for the mix and Settings > Writer for the companion. Read a pitch immediately. Give it a thumbs-up or pass. The full experience and any twist appear directly under the pitch. Open Advanced for scope and targeting or the gear for writer preferences. Quick and Complex refer to the intended project size. Neither guarantees a duration.

## Four ways to see the same problem

Imagine a community theater with a tiny budget, a crowded backstage area and a show on Friday.

### Glitch

Glitch used to diagnose broken computers. One night his test program turned into a game. He has been finding good uses for unexpected behavior ever since.

A friendly cream CRT on a mechanical body, with a green phosphor face, rectangular glasses and a springy antenna. His screen stays green even when he gets excited. No suit, paper, pencil or blush. When he sleeps, a tiny screensaver bounces around the glass.

**Tends toward** inventive utilities, playful technology and mechanics with a surprising use. He is the all-rounder.

**His pitch** is a cue light that doubles as a rehearsal game. Tap the right cue during a run-through, then replay only the transitions where the crew hesitated.

### Sterling

Sterling kept the books for a covered market. His first venture matched an idle bakery oven to a pie maker who worked nights. He notices what people already pay for and where they still waste a morning.

A silver-haired market veteran with reading glasses, a mustache, polished shoes and a pinstripe suit. A small nod from him should feel earned.

**Tends toward** useful business apps, niche services, pricing experiments and real operational problems. A business pitch needs a plausible customer and a reason to switch.

**His pitch** lets neighboring theaters share set pieces between runs. The first booking includes pickup, return and the time needed to repaint the scenery before the next show.

### Morse

Morse kept a library of abandoned machines running after hours. He still believes a trick from an old home computer might rescue a modern design.

An owl with round brass spectacles, a waistcoat, visible feathers and no bow tie. He leans in to inspect a detail, then tucks his wings in for a nap.

**Tends toward** retro systems, strategy, history, simulations and unusual technical constraints. A modern Fortran simulation and an Amiga 500 game have different hardware budgets.

**His pitch** turns scenery changes into a small keyboard puzzle. Move flats across a grid during a blackout without trapping the next actor behind the castle.

### Riff

Riff painted scenery for a traveling theater. A spilled tin of blue became an inland sea, and the actors finished the play in a boat. He still starts with the accident.

A soft-spoken landscape painter with copper curls, a blue denim shirt and a paint-flecked apron. When he pitches, a tiny mountain scene appears over his hand.

**Tends toward** experimental play, visual jokes, internet culture and unusual perspectives. The joke has to change what someone does.

**His pitch** puts the player in charge of sound effects for a play they cannot see. A perfectly timed thunderclap covers a missed entrance. A second one convinces the cast to improvise a shipwreck.

## How the dice and writers interact

1. Enforce every user constraint and remove incompatible paths first. A writer cannot put a cloud dependency on a standalone retro machine or override a pinned language.
2. Click the die for the next decision. Rolls above four add a twist, two faces out of six or sixteen out of twenty. Constraint starts always include one. An unconfigured CLI deck uses its original shuffle for authored cards.
3. If the selected starting value has no preferred family, the writer gets a one-in-six chance to redraw once. This affects presentation order among legal choices. Writer influences every roll stays on across rolls and filter changes until you switch it off. It leaves the current card and saved ideas alone. Disable influence for a purely visual companion. The design pass also uses the writer's perspective for one alternative. Engineering reviews both on the same terms.
4. Shiny draws are independent of the die and writer preferences. No animation advances the generator.

## Silent reactions

Glitch waves on arrival, thinks on a pass, pitches and waits hopefully. A save gets a short celebration and every tenth saved idea gets a dance. A shiny gets stars and a text label. Copying a brief or viewing Hall of Fame earns a proud pose. More like this can trigger Eureka. Failed actions get a shrug, a sideways glance or an oops. A failed copy gets a facepalm. Idle writers breathe and blink, get nervous briefly, drink coffee, get bored, then nap and keep snoring until you come back. After 70 seconds of idle time the writer takes an eight-second smoke break before settling back down. AI requests move the writer to the center during work. Return to pitch keeps the job running. A newly arrived image gets the cinema pose.

The original motion studies drew on [awkward side-eye](https://knowyourmeme.com/memes/awkward-look-monkey-puppet) and the [exhausted smoke break](https://trending.knowyourmeme.com/editorials/guides/whats-the-ben-affleck-smoking-meme-the-origin-and-history-of-the-famous-photo-of-the-actor-with-a-cigarette-explained). Try any pose in Settings. Reduce motion keeps the writer still.

## Add a local writer

Copy an [existing sprite sheet](../assets/writers/glitch.png) as `nova.png` and put `nova.json` beside it. Start with this profile and replace the pixels with your own art.

```json
{"id":"nova","name":"Nova","focus":"Tools for rehearsal","story":"Nova ran a traveling stage crew.","prefer":"audio,utility"}
```

```powershell
$env:IDEATE_WRITER = (Resolve-Path ./nova.json).Path
ideate-desktop
```

```sh
IDEATE_WRITER="$PWD/nova.json" ideate-desktop
```

One optional pack loads per process. Choose it in Settings. The profile is UTF-8 JSON up to 8 KiB. Use a unique ID of 1 to 40 lowercase ASCII letters, digits or hyphens. Name, focus and story limits are 24, 80 and 500 characters. The optional preference is a comma-separated list of [family identifiers](../catalog/mixes). External writers influence offline sampling. Only the four built-in writers have curated local model instructions. Files cannot supply executable hooks or model prompts.

Use a transparent 1920 by 1596 PNG up to 4 MiB. Each row contains twenty 96 by 76 frames. Hold a pose by repeating frames. Keep feet near pixel 64 and reserve space for raised hands. Idle uses frames 0 and 9 for rest and blink. Most rows run at 100 milliseconds per frame, Smoke break at 400, Nap at 300, Facepalm at 250 and Hopeful at 200. Idle, Hopeful, Bored and Nap also breathe: everything above pixel 58 dips by one pixel while the feet stay put, so those rows can be a single repeated picture. The [renderer and loader](../src/bin/desktop/writers.rs) define the following row order, starting at zero.

```text
0 Idle       1 Pitch      2 Hopeful   3 Keep       4 Shiny     5 Proud     6 Thinking
7 Eureka     8 Nervous    9 Oops     10 Bored     11 Nap      12 Smoke    13 Coffee
14 Side-eye 15 Wave      16 Focus    17 Dancing   18 Shrug    19 Cinema   20 Facepalm
```

Check the sheet on light and dark backgrounds, verify the blink is subtle and confirm reduced motion works. Run `cargo test --locked --all-features writers` for loader and timing checks.

## Later, the Writers' Room

Try one shared idea with four contributions. Riff suggests the unexpected constraint. Sterling identifies a real user. Morse finds a useful precedent. Glitch connects the parts into a first build. Drop a contribution if it weakens the central interaction. This experiment can run offline. Optional model research, polishing and image generation come afterward.
