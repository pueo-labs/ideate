# The writers

[Overview](../README.md) | [Discovery](discovery.md) | [Roadmap](../ROADMAP.md) | [Make your own](../skills/ideate-character/SKILL.md)

Choose **Change the team** in the workshop. Pick four writers for 20 pitches, or **All twelve** for 60. Each writer brings five ideas. The reader scores them separately, without seeing names. With all twelve, the four writers with the highest scoring individual pitches sit around the pot for the final choice. The larger group takes longer and is always optional.

![The team screen. Four characters around a cooking pot, five ready-made teams, and a grid of all twelve characters to choose from](screenshots/team.png)

**A team changes the flavor and never the standard.** The card decides what gets made. The research, the rules and the reader who marks every pitch are the same for everybody, and that reader never knows who pitched. Ask four business minds for an art project and you still get an art project. It will just have regulars.

## Who is who

| | Role | Looks like | Leans toward | Good for |
| --- | --- | --- | --- | --- |
| **Glitch** | Tinkerer | A cream CRT robot | Parts misused on purpose, honest machines | Surprise, craft |
| **Sterling** | Merchant | A silver-haired man in pinstripes | Solid desktop programs, services somebody gladly pays for | Use, lasting |
| **Morse** | Archivist | An owl with round spectacles | Keyboards, files you can keep, one job done well | Craft, lasting |
| **Riff** | Painter | A painter with copper curls | Color, stagecraft, things made by hand | Surprise, people |
| **Bea Keeper** | Caretaker | A beekeeper in a straw hat | Recovery after a missed day | Lasting, people |
| **Combo** | Speedrunner | A pink-haired arcade champion | Moves that reward practice | Play, lasting |
| **Fathom** | Cartographer | An octopus in a captain’s cap | The discovery between two maps | Surprise, lasting |
| **Moxie** | Illusionist | A fox with a card in a top hat | Decoys, tells and fair surprises | Play, surprise |
| **Amina Miles** | Dispatcher | A night bus driver in a teal headscarf | Asynchronous cooperation | People, use |
| **Scraps** | Scavenger | A raccoon with a headlamp | Waste as a resource | Use, craft |
| **Echo** | Night DJ | A ghost in studio headphones | Playing and working by ear | People, craft |
| **Skip Trace** | Sleuth | A frog in a checked cap | Small tests with decisive results | Craft, play |

### Who would you recruit?

Say the card calls for a game about a flooded city. Combo wants a risky turn that gets faster if you skim a wall. Amina Miles wants the morning ferry pilot to leave something for the night shift. Skip Trace wants you to spend your last flare finding out which way the water is moving. A writer's method changes the rules you play by.

**Bea Keeper** · On her rounds, Bea found a patient crossing seven days off a chart every Sunday. She traded him a jar of honey for the truth. He could manage the exercises or the chart. Bea went home and burned a box of charts.

**Combo** · Combo lost a regional final by one frame. Watching the tape, she caught her opponent braking on a straightaway. She spent the summer learning why. Now half the arcade does it and the other half calls it cheating.

**Fathom** · Captain Fathom charted an island three times and got three coastlines. The admiralty wanted two maps destroyed. Fathom laid them over a lamp and discovered the migration route of a very large whale.

**Moxie** · Moxie lost a stage act to an eight-year-old in the front row who spotted the trapdoor. The next night the kid got a microphone and a cut of the gate. Nobody saw the piano disappear.

**Amina Miles** · Amina drove the last bus out of town. One night a baker handed her a bag of rolls for the nurses getting on at dawn. By Friday the empty bag was coming back full of mended aprons.

**Scraps** · Scraps sold single gloves at the night market. Business was terrible until a puppeteer bought the whole stall. These days the first question at the salvage yard is who needs a hundred of the wrong thing.

**Echo** · Echo took the midnight shift at a radio station that closed in 1986. The transmitter has been unplugged for years. Every Thursday a trucker calls to request three minutes of rain on a tin roof.

**Skip Trace** · Skip solved the case of the missing lily pads with a pencil and a piece of string. The pads had stayed put. The pond had moved. He still keeps the string in an evidence bag.

**Ready-made teams:** The originals, Open for business, Game night, Art house and Odd jobs. **Surprise me** picks any four. The command line still uses the original IDs, including `bea`, `amina` and `quill` for Bea Keeper, Amina Miles and Skip Trace. The six strengths on the team screen say where a team leans. A gap is not a mistake.

Changing the team affects the next idea. One that is being made keeps its team, and a finished idea remembers who pitched it, so you can still talk to that character after they have left.

In a terminal:

```sh
ideate team
ideate team --pick all
ideate team --pick "art house"
ideate team --pick bea,riff,moxie,sterling
ideate assist --idea card.json --team "game night"
```

## Make your own

A character is one JSON file with a story, a taste, a method and a drawing made of letters. You draw them once, standing still and without arms. Ideate makes them blink, nod, wave, dance, drink coffee and fall asleep. The eight newest characters above are [files of exactly this kind](../assets/writers).

**With a coding agent.** Click **Copy a request for my agent** on the team screen and say who you have in mind. Or add the plugin, which brings the [character skill](../skills/ideate-character/SKILL.md) along:

```sh
claude plugin marketplace add pueo-labs/ideate
claude plugin install ideate@ideate
```

```sh
codex plugin marketplace add pueo-labs/ideate
codex plugin add ideate@ideate
```

**By hand:**

```sh
ideate character --name Nova --from bea --path nova.json
ideate character --check nova.json --output nova.png
ideate character --add nova.json
```

The first command writes a copy of Bea to change. The second lists everything that is wrong and draws twelve reactions on dark and light. The third copies the file to `characters` in your Ideate folder. Characters are only files, so sharing one means sending it. The [skill](../skills/ideate-character/SKILL.md) explains every field and is written for people as well.

A file can hold text and a drawing and nothing else. It cannot run or open anything. Its method and taste do become part of what your local model is asked, so read a file from somebody else before you add it. A file that is not right is skipped and the team screen says why.

## Read an idea before making a choice

Apart from the team, one writer keeps you company in Discover. New profiles see [optional setup](discovery.md) above a live pitch. Choose Steady or Adventurous, switch writer, or make a separate personal mix for each writer. Existing preferences follow the writer that was active before the update. Off has a separate mix and characters you made share one additional mix. Appearance, motion and the writer influence switch are global. Returning users can open Settings > Rolls for the mix and Settings > Writer for the companion. Read a pitch immediately. Give it a thumbs-up or pass. The full experience and any twist appear directly under the pitch. Open Advanced for scope and targeting or the gear for writer preferences. Quick and Complex refer to the intended project size. Neither guarantees a duration.

## The original four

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

## Animate every frame yourself

A drawing is enough for most characters. The original four use full sprite sheets instead, and yours can too. Leave `art` out of the file and put a PNG with the same name next to it. `IDEATE_WRITER` loads one more character from any path for as long as the app is open.

Use a transparent 1920 by 1596 PNG up to 4 MiB. Each row contains twenty 96 by 76 frames. Hold a pose by repeating frames. Keep feet near pixel 64 and reserve space for raised hands. Idle uses frames 0 and 9 for rest and blink. Most rows run at 100 milliseconds per frame, Smoke break at 400, Nap at 300, Facepalm at 250 and Hopeful at 200. Idle, Hopeful, Bored and Nap also breathe: everything above pixel 58 dips by one pixel while the feet stay put, so those rows can be a single repeated picture. The [renderer](../src/bin/desktop/writers.rs) defines the following row order, starting at zero.

```text
0 Idle       1 Pitch      2 Hopeful   3 Keep       4 Shiny     5 Proud     6 Thinking
7 Eureka     8 Nervous    9 Oops     10 Bored     11 Nap      12 Smoke    13 Coffee
14 Side-eye 15 Wave      16 Focus    17 Dancing   18 Shrug    19 Cinema   20 Facepalm
```

Check the sheet on light and dark backgrounds, verify the blink is subtle and confirm reduced motion works. Run `cargo test --locked --all-features writers` for loader and timing checks.
