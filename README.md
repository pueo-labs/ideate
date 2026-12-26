# Ideate

**Two unlikely ingredients. What could they become?**

Ideate deals you ingredients for games, apps, services and gadgets, one card at a time. A card says what kind of thing to make and hands you two concepts that don't belong together. It is a Rust app that runs offline, with no account.

> **Shadows × animals who faked it** · a mobile game

> **Pickpockets × old photographs** · a mobile app

> **Trees older than countries × lost keys and locksmiths** · a retro game for the C64

Peanut butter and jelly has been done. This is peanut butter and ants. Every pair comes with a question to try offline. One ingredient might give you a world, another a rule, a third a reason to care. A business app might borrow a method from one and show it working on data from another. The fun is finding how they work together. Maybe there's a business in it. Maybe it's so funny you have to try it.

If your computer has a local model, four **writers** get to work as soon as you open Ideate. First it is a think tank: they read up on both concepts and pitch twenty ideas, and each one is judged alone. Then the winner goes in the pot and comes out as a complete concept with an optional mock image. Ideate stops at the idea. No graphics card? [A coding agent can do it](#no-graphics-card-use-your-agent) on the plan you already have. While Ideate is open they keep going, so the next finished idea is already waiting when you turn one down.

![The workshop: Glitch, Sterling, Morse and Riff around a cooking pot, with a box for your own idea below](docs/screenshots/workshop.png)

## Install the latest release

**macOS or Linux** on Intel/AMD x64 or ARM64

```sh
curl -fsSL https://github.com/pueo-labs/ideate/releases/latest/download/install.sh | sh
```

**Windows x64** in PowerShell

```powershell
irm https://github.com/pueo-labs/ideate/releases/latest/download/install.ps1 | iex
```

These commands run the release's [shell](install.sh) or [PowerShell](install.ps1) script. Review the scripts first if you prefer. They check both binary downloads against SHA-256 files and install under `~/.local/bin` or `%LOCALAPPDATA%\Ideate\bin`. Close Ideate before updating. The Windows installer adds its default directory to your user PATH. On Unix add the directory to PATH if necessary. Run `ideate-desktop` or `ideate review`. The binaries are unsigned. If there is no release for your system, build from source below.

[What is new in the latest release](https://github.com/pueo-labs/ideate/releases/latest)

## Use it

Vote on the first card. Nothing needs setting up.

- **Thumbs up** (K) saves to your Collection. **Thumbs down** (D) passes. **Undo** (U) takes back the last ten decisions, even after a restart.
- **Another angle** cycles through six questions with a d6 or twenty with a d20 about the same ingredients in Discover. It works offline and leaves your deck in place. Copy the brief or handoff to keep the question on screen. The original card stays unchanged in Collection.
- **Reroll d6** or **Reroll d20** asks the local team for another pitch from the same ingredients, format, platform and language. The d6 favors a recognizable interpretation. The d20 pushes for a different audience or setting. Use **Refine > Undo the last change** to go back one step.
- **Copy pitch** takes just the ingredients, constraints, name, pitch, audience and payoff as Markdown. Use **Details** for the walkthrough and full image, **Team notes** for the decision and alternatives, and **Open questions** for risks and the first experiment. Under **Refine**, type feedback or use **Dictate feedback** on Windows. Review it, then send it to the local writer or choose **Copy for agent** to continue in a separate chat. Paste the JSON under **Review an agent reply** in Refine, compare the changed fields and accept or discard the revision.
- **More like this** (M) keeps one concept and the kind of project, and swaps the other concept.
- The **die** decides how often a third concept turns up. A d6 is steadier, a d20 is stranger.
- **Filters** (F) narrow things down. Choose a kind, then what it's for, such as puzzle, story, productivity or music, and whether it runs on your own machine or in the cloud. You can also pin a platform, language, stack, tone or size, or pick a preset such as Games, Native apps, Cloud services or Retro games.
- [Seventeen writers](docs/writers.md) lean toward different ideas. Try the same ingredients with **Open for business** to find a costly workaround or **Public good** to explore privacy and cooperation. The original four cover all six strengths. Choose a Discover lead under **Settings > Lead**. Use **Appearance > Hide mascots** for a text-only team. Each remembers its own die, favorites and exclusions.

Everything stays on your computer, in Documents/Ideate for new profiles. Set `IDEATE_HOME` to move it. [How the controls work](docs/discovery.md) · [Themes](docs/themes.md)

For a finished service, the desktop can show a sample event, the rule it triggered and the result without an image model. [Export the same preview from the CLI](docs/models.md#service-previews-from-finished-notes).

The same deck works from a terminal. In `ideate review`, press **1** for the pitch, **2** for details, **3** for team notes, **4** for questions and **A** for another angle on a raw combination. Use Page Up and Page Down on small screens.

`ideate pitch --seed 42 --index 4` shows a starting point offline. For a finished card and the matching result from `assist`, use `ideate pitch --idea card.json --notes result.json`. Add `--view details`, `--view team` or `--view questions` to dig deeper. Use `--format markdown` for sharing, `--format json` for automation or `--format tui` for a read-only terminal viewer.

```sh
ideate review
ideate roll --platform android --kind game --topic puzzle --count 5
ideate roll --platform windows --topic productivity --runs local
ideate roll --kind app --topic productivity --language go --platform windows,macos,linux
ideate roll --start language --language fortran --tone wild
ideate roll --platform nes --die d20
ideate batch --path overnight --seed 42 --count 1000 --top 12
ideate audit --platform nes
```

`audit` deals long sessions and reports when things start to repeat. A seed always gives the same cards, and cards you saved earlier keep opening after the decks change.

## What is in the deck

- 512 concepts from 35 worlds yield 120,760 possible pairs. The deck ranges from backstage rituals to deep-sea creatures. Each has a handwritten angle ([original deck](catalog/decks/3/angles.deck), [expansion](catalog/decks/4/angles.deck)) that gives the offline deck something to ask about. Each links to an article to start reading from.
- Two concepts on a card always come from different worlds, and worlds that are too close never meet. Grounded cards use two ordinary concepts, twisted ones add something odd, and wild cards use two odd ones. [How cards are put together](catalog/README.md) · [The research behind it](docs/research/generators.md)
- 117 documented ways to build them, from iOS and Android to Godot, web, cloud services, small boards, the NES, C64 and Amiga. Each lists its requirements, limits, sources and a platform test. Documented does not mean we have built it. [Validation](docs/validation.md) lists what has actually run.
- By default, three grounded, five twisted and two wild cards in every ten.
- One roll in 12,000 is shiny. It means nothing and you will want one anyway.

The interface and decks are in English. Finished ideas can be written in 20 languages or any other your model knows. [Languages](docs/research/languages.md) · [Culture and perspectives](docs/research/perspectives.md)

## Let them cook

Click a writer during a live pitch to follow their idea and latest comment. Choose **Resume live** to return to the discussion. Click the pot to see all proposals during a workshop or start a wave when the team is idle. The visible starter can catch a writer's attention even with AI turned off.

For services, the team compares promising pitches with the current workaround. Select **Open questions** to see the expected gain, who bears the cost of a mistake and what to test. These are hypotheses for a pilot. [How the review works](docs/research/idea-lab.md)

The writers try your saved model at startup unless you switched AI off. Ideate finds [Ollama](https://ollama.com) or llama.cpp on whatever port it is using, and model files you have already downloaded. It picks the best one that fits your graphics card and starts whatever it needs. If you have none, it suggests one that fits your graphics memory. If something is missing, it says what, and can copy a request for an AI assistant to sort it out with you.

![The top of a finished card. Hoard Ledger, a service that grew out of dragons and pawn shops, with a drawn screenshot](docs/screenshots/finished-idea.png)

- **Every finished idea has the same layout.** A name, a picture of the product itself, who it's for, how it works, what's in it, the full version, what already exists, the biggest risk and what to build first.
- **They work ahead.** Up to 420 finished ideas wait on the shelf, best first. The team saves the last 28 spaces for new filters and pairs you pick. A hard-to-please reader looks at every idea twice, and gimmicks and things that make no sense are dropped before you see them. This keeps your graphics card busy, so there is a **Take a break** button. If the computer is busy with a game or another model when you open Ideate, they wait until there is room.
- **Say what you are into**, or leave it empty for a bit of everything. "Rust, puzzle games, tools for small shops, no social networks" steers the writers, the reader and the choice of tools.
- **They learn what you like.** After three likes, two of the writers and the judge go by what you kept and passed on. The other two keep surprising you. This stays on your computer.
- **Shuffle** cycles through 1,000 combinations of 50 starters and 20 twists, each with a random ingredient from the deck. Click the overlapping squares to copy one or **Use this idea** to edit it.
- **How the pieces fit** opens the reader's explanation on a reviewed idea. When the reader supplies a matching passage for every ingredient, you can see those excerpts together. A rewrite clears the earlier review. Undo restores it.
- **Watch the discussion.** The offline generator deals the brief within your filters. In a live local workshop, up to four writers each bring a promising idea. Three teammates try it, challenge an assumption and suggest a change. Its author responds and pitches again. Six rounds cover the promise, the ingredients, the platform, the middle, failure and the payoff. The local model plays every role and can make mistakes.
- **Follow the revisions.** Open Pitch history in Team notes or run `ideate pitch --idea CARD.json --notes RESULT.json --view rounds`. Earlier ideas can still win. The chosen pitch gets a final discussion before the write-up. With four proposals a full workshop can have 96 design turns plus four closing comments and may take several minutes. Automatic shelf filling skips the six design rounds.
- **Personalize from public repos** under **Settings > Agent** lets your own agent suggest a team and interests using the public projects you choose. Paste its suggestion for review. Limiting ideas to a language and platform is a separate choice.
- **Sort raw concepts** shows only the pairs. The ones you like get cooked first.
- **Bring your own idea.** Type in the workshop or drop a text file, Word document, Excel sheet, searchable PDF, PNG or JPEG into the box. Review the imported excerpt before sending. The box takes 1,200 bytes of text, or 800 with one picture. A local vision model describes pictures. Files are limited to 8 MB. Scanned PDFs need OCR first. On Windows, **Dictate** puts one spoken phrase into the box for you to edit. **Read pitch aloud** reads a finished pitch. Both use installed Windows speech offline.
- **Talk to whoever pitched it.** Ask a question or say what to change. They answer, rewrite the idea and can go one step back. You can also revisit a pitch that lost.
- **Two days later** it asks once whether you still want to build what you liked. What faded stops being an example for the writers.
- **Pick your team.** Pick four writers for 20 pitches or **Everyone** for 85. In the larger group, the four writers with the strongest pitches take the seats around the pot. Every team is held to the same standard. Who you pick changes where the ideas go. You can also [make your own](docs/writers.md#make-your-own), by hand or with a coding agent.
- **Share > Copy handoff** copies Markdown with the idea, team discussion when available, open questions and an optional approach for someone working outside Ideate. **Copy brief** copies only the write-up.

Pictures need a separate download of 5.2 GB, offered under the AI button. Without it you still get everything else.

A card can take a minute or more on an RTX 4090. Larger teams, discussion and rewrites take longer. Results vary, and games come out strongest. Plain rules catch filler, repair it or take it out, but they cannot tell a good idea from a bad one. Nothing a model writes has been checked by anyone.

Everything runs on your own computer unless you ask it to check documentation online, and it never falls back to a paid service. [Models, sizes and pictures](docs/models.md)

## No graphics card? Use your agent

Ideate never needs a paid plan. If you already have one with Claude Code, Codex, Antigravity, Grok or something similar, your agent can be the think tank instead of a local model.

1. Install Ideate and add its skill. In Claude Code and Codex it is a plugin:

   ```sh
   claude plugin marketplace add pueo-labs/ideate && claude plugin install ideate@ideate
   codex plugin marketplace add pueo-labs/ideate && codex plugin add ideate@ideate
   ```

2. In the app, open the gear, choose **Agent**, click **Copy workshop instructions** and paste what it copies. Any other agent that can run commands can read the skill from the link in there.
3. It deals a card, pitches as your team, checks the web if it can, and leaves the finished idea on your shelf. The app shows it within a few seconds.

The pasted request uses some of your plan. The request tells the agent to make one idea at a time, buy nothing and never switch to pay-per-use. Ideate cannot enforce that, so check the limits in your plan. [What has been tried with which agent](docs/harness-adapters.md)

### Ask a local agent for one idea

Open **Settings > Agent**, connect a llama.cpp model, pause automatic ideas and wait for the current job to finish. Choose a time limit and click **Ask Codex for one idea**. This preview needs the Codex CLI and a local server that supports the Responses API. It uses your filters and team methods to request one English pitch. **Stop Codex** cancels it. Ideate allows one to five minutes and checks the answer before saving one card. This runs separately from the twenty-pitch workshop.

## Take an idea with you

**Share > Export idea** saves the write-up, research, original card, optional picture and Markdown handoff in a new folder. You decide whether to share it or use any of the suggestions. Only the separate CLI command below also initializes a local Git repository for the notes.

```sh
ideate brief --seed 42 --index 0 --format json > idea.json
ideate init --idea idea.json --path my-new-project
```

It pushes nothing and installs nothing. The [portable skill](skills/ideate/SKILL.md) tells a coding agent how to refine it and leave checked notes under it, and a read-only MCP server lets one deal cards. For Claude Code there is a plugin with both skills: `/plugin install ideate --marketplace pueo-labs/ideate`. Work with specific agents is [still being tested](docs/harness-adapters.md).

## Build from source

Use Rust 1.95 or later and your system's native build tools.

```sh
cargo run --locked --features desktop --bin ideate-desktop
cargo install --locked --path . --features desktop,local-ai
```

[Build and test instructions](docs/validation.md)

[Roadmap](ROADMAP.md) · [Architecture](docs/architecture.md) · [Research library](docs/research.md) · [Card schema](schema/card-v1.json) · [Apache-2.0](LICENSE)
