# The writers

[Overview](../README.md) | [Discovery](discovery.md) | [Roadmap](../ROADMAP.md) | [Make your own](../skills/ideate-character/SKILL.md)

Choose **Change the team** in the workshop. Pick four writers for 20 pitches, or **Everyone** for 85. Each writer brings five ideas. The reader scores them separately, without seeing names. When everyone pitches, up to four writers develop proposals through six rounds of debate. Four finalists take the seats for the closing discussion. The larger group takes longer and is always optional.

![The team screen. Four characters around a cooking pot, eight ready-made teams, and a grid of all seventeen characters to choose from](screenshots/team.png)

**The team changes the decisions.** The card keeps its ingredients and constraints. In a C64 workshop, Sterling suggested a choice between cheap and rich food. Morse turned that into two keys. Glitch proposed making rich trails more expensive for a rival to cross. The reader scores the resulting pitch without seeing who proposed it.

Open **Team notes > Pitch history** to follow a writer through a saved debate. Choose a round to compare the previous pitch, comments, revision and initial score. The terminal equivalent is **5 Rounds**, then `[` or `]`. A later version can lose to an earlier one. [See a recorded round](screenshots/rounds.png).

## Who is who

| | Role | Looks like | Leans toward | Good for |
| --- | --- | --- | --- | --- |
| **Glitch** | Tinkerer | A cream CRT robot | Parts misused on purpose, honest machines | Surprise, craft |
| **Sterling** | Merchant | A silver-haired man in pinstripes | Solid desktop programs, services somebody gladly pays for | Use, lasting |
| **Morse** | Archivist | An owl with round spectacles | Keyboards, files you can keep, one job done well | Craft, lasting |
| **Riff** | Painter | A painter with copper curls | Color, stagecraft, things made by hand | Play, people |

### Thirteen ways to approach the same idea

Give everyone the same card, a rescue game in a flooded city. Pick the perspective you want on the team.

| Writer | Role | Perspective | What they pitch |
| --- | --- | --- | --- |
| **Bea** | Beekeeper | Many hands, one goal | Each rescue boat leaves a wake. Other crews see which streets have already been searched. |
| **Combo** | Speedrunner | Rewards practice and timing | Brake just before a corner and the current swings your boat around it. |
| **Fathom** | Cartographer | Reveals hidden patterns | Line up the old subway map with the flood map to find where the water will rise next. |
| **Moxie** | Illusionist | Plays with expectations | Some distress lights are reflections. Watch which ones move when the water ripples. |
| **Amina Miles** | Dispatcher | Connects people across shifts | The night crew ties ropes between rooftops so the morning crew can ferry supplies. |
| **Scraps** | Scavenger | Turns waste into a resource | Strip doors off abandoned houses to turn a fishing boat into a raft. |
| **Pulse** | Rave DJ | Rave energy and EDM drops | Rescue boats answer a bass pulse. Time the drop to light up every boat at once. |
| **Flint** | Caveman | Makes the first move obvious | A loose rope goes taut when you grab it. Pull and the boat comes to you. |
| **Timber** | Dam builder | Finds the weak link | Open a spillway to save the hospital, knowing it will flood your fastest route home. |
| **Sloptimus** | SF AI superfan | AI in everything! | A rescue bot writes epic tributes to each survivor. The crews keep just its roll call. |
| **Hush** | Digital rights | Free speech and privacy | People can broadcast a warning anonymously and share exact coordinates only with a rescue crew. |
| **Foil** | Conspiracy theorist | Assume the weirdest case | What if every beacon is the same parrot? Check a second signal before rerouting the fleet. |
| **Hem** | Fashionista | Style and self-expression | A rescue coat unfolds into a bright sail, but catches the wind on rooftops. |

**Ready-made teams:** The originals, Open for business, Game night, Art house, Odd jobs, Public good, After hours and Chaos lab. **Surprise me** picks any four. You can pick writers by name or ID. Existing teams keep working with the IDs `echo` for Pulse and `quill` for Timber. The six strengths on the team screen say where a team leans. The originals cover all six. Pick Public good to explore cooperation and privacy or After hours for style and a crowd reaction. Custom groups draw their direction from strengths they share.

Each writer tries the shared direction on two pitches and pursues three independent angles. During discussion the team checks a question about a strength it may have overlooked. The reader awards no bonus for matching a preset.

Changing the team affects the next idea. One that is being made keeps its team, and a finished idea remembers who pitched it, so you can still talk to that character after they have left.

In a terminal:

```sh
ideate team
ideate team --pick all
ideate team --pick "art house"
ideate team --pick bea,flint,timber,moxie
ideate assist --idea card.json --team "game night"
```

## Make your own

A character is one JSON file with a perspective, a taste, a method and a drawing made of letters. You draw them once, standing still and without arms. Ideate makes them blink, nod, wave, dance, drink coffee and fall asleep. The eight newest characters above are [files of exactly this kind](../assets/writers).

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

Apart from the team, one writer keeps you company in Discover. New profiles see [optional setup](discovery.md) above a live pitch. Choose Steady or Adventurous, switch writer, or make a separate personal mix for each writer. Existing preferences follow the writer that was active before the update. Off has a separate mix and characters you made share one additional mix. Appearance, motion and the writer influence switch are global. Returning users can open Settings > Rolls for the mix and Settings > Lead for the companion. Read a pitch immediately. Give it a thumbs-up or pass. The full experience and any twist appear directly under the pitch. Open Advanced for scope and targeting or the gear for writer preferences. Quick and Complex refer to the intended project size. Neither guarantees a duration.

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
3. If the selected starting value has no preferred family, the writer gets a one-in-six chance to redraw once. This affects presentation order among legal choices. **Favor this perspective** stays on across rolls and filter changes until you switch it off. It leaves the current card and saved ideas alone. Disable influence for a purely visual companion. The design pass also uses the writer's perspective for one alternative. Engineering reviews both on the same terms.
4. Shiny draws are independent of the die and writer preferences. No animation advances the generator.

## Silent reactions

Click a writer in the workshop or Discover for a short reaction. The team screen still uses clicks to pick seats. Type a topic they love and watch who lights up. Pulse picks up on EDM and Bea on teamwork. These cues match words and never change a score.

The 21 original poses combine into 15 more reactions. Pick a seat under **Change the team** and expand **Character preview** below the roster. **Settings > Appearance > Hide mascots** switches to a text roster and keeps your picks.

Pulse bounces with equalizer bars, a nod to [CatJAM](https://knowyourmeme.com/memes/catjam-vibing-cat). Hem catches camera flashes, Hush raises a megaphone and Sloptimus charts explosive growth. The winner gets a [mic drop](https://www.dictionary.com/browse/mic-drop). One writer keeps drinking coffee during repairs, a nod to [This Is Fine](https://www.dictionary.com/culture/memes/this-is-fine).

The double take borrows the pause from [Blinking White Guy](https://knowyourmeme.com/memes/blinking-white-guy) and the arithmetic borrows the floating symbols from [Confused Math Lady](https://knowyourmeme.com/memes/confused-math-lady). Writers also take notes, wake up with a start, show a heart, throw confetti, get stuck, buffer and run out of tokens.

Glitch waves on arrival, thinks on a pass, pitches and waits hopefully. A save gets a short celebration and every tenth saved idea gets a dance. A shiny gets stars and a text label. Copying a brief or viewing Hall of Fame earns a proud pose. More like this can trigger Eureka. Failed actions get a shrug, a sideways glance or an oops. A failed copy gets a facepalm. Idle writers breathe and blink, get nervous briefly, drink coffee, get bored, then nap and keep snoring until you come back. After 70 seconds of idle time the writer takes an eight-second smoke break before settling back down. AI requests move the writer to the center during work. Return to pitch keeps the job running. A newly arrived image gets the cinema pose.

The original motion studies drew on [awkward side-eye](https://knowyourmeme.com/memes/awkward-look-monkey-puppet) and the [exhausted smoke break](https://trending.knowyourmeme.com/editorials/guides/whats-the-ben-affleck-smoking-meme-the-origin-and-history-of-the-famous-photo-of-the-actor-with-a-cigarette-explained). Reduce motion keeps the writer still.

## Animate every frame yourself

A drawing is enough for most characters. The original four use full sprite sheets instead, and yours can too. Leave `art` out of the file and put a PNG with the same name next to it. `IDEATE_WRITER` loads one more character from any path for as long as the app is open.

Use a transparent 1920 by 1596 PNG up to 4 MiB. Each row contains twenty 96 by 76 frames. Hold a pose by repeating frames. Keep feet near pixel 64 and reserve space for raised hands. Idle uses frames 0 and 9 for rest and blink. Most rows run at 100 milliseconds per frame, Smoke break at 400, Nap at 300, Facepalm at 250 and Hopeful at 200. Idle, Hopeful, Bored and Nap also breathe: everything above pixel 58 dips by one pixel while the feet stay put, so those rows can be a single repeated picture. The [renderer](../src/bin/desktop/writers.rs) defines the following row order, starting at zero.

```text
0 Idle       1 Pitch      2 Hopeful   3 Keep       4 Shiny     5 Proud     6 Thinking
7 Eureka     8 Nervous    9 Oops     10 Bored     11 Nap      12 Smoke    13 Coffee
14 Side-eye 15 Wave      16 Focus    17 Dancing   18 Shrug    19 Cinema   20 Facepalm
```

Check the sheet on light and dark backgrounds, verify the blink is subtle and confirm reduced motion works. Run `cargo test --locked --all-features writers` for loader and timing checks.
