# Ideate

**Two unlikely ingredients. What could they become?**

Roll a pair of unlikely ingredients and a place to use them. Pick a format, platform or language, or leave them to chance. Ideate works offline with no account. The optional workshop turns the draw into a pitch you can question, reroll and take away.

> **Running × gators · NES game in C**

That's the whole offline roll. Are you racing a gator, running a refuge or trying to get a relay team across a swamp? Keep it, pass or ask the team to pitch it.

Try the same pair as a business service. Alligators dig holes that hold water through dry spells. What if race organizers could reserve a few aid stations for the last runners instead of exhausting supplies at the front? A useful pitch would show who moves the supplies, what they know and how the decision helps. [How we chose the ingredients](docs/research/ingredients.md)

**[Download v1.0.0](https://github.com/pueo-labs/ideate/releases/tag/v1.0.0)** · [Build the current source](#build-from-source) · [What’s next and why](ROADMAP.md)

New profiles start in **Discover** with AI off. Keep the original card, try an offline direction or turn on the Workshop. You choose what to save or share.

**Upgrading from 0.4.0?** Close the app and run the installer again. Both versions use deck edition 5 and the same receipt format. Keep your existing profile. [Release and compatibility notes](docs/releases.md)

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

## Your first idea

Open `ideate-desktop` or run `ideate review` in a terminal. To see the same two ingredients in three settings, try these offline rolls.

```sh
ideate roll --pair running,gators --kind game --platform nes
ideate roll --pair running,gators --kind app --topic business
ideate roll --pair running,gators --kind service --topic business --runs cloud
```

Leave off `--pair` for new ingredients. Run `ideate roll --count 5` to leave the setting open too.

### Desktop controls

- **Just surprise me** · Choose **All ideas**. Keep or pass on the ingredients alone.
- **Set a direction** · Open **Advanced** and pick **Business app**, **SaaS** or **Retro game**. Choose a platform to narrow languages and stacks. For a specific pairing, expand **Choose two ingredients** and type `running,gators`. The pair applies to one card. The other filters stay.
- **Develop a pitch** · Turn on local AI and open Workshop. Writers try different readings, challenge proposals and choose what survives. Review the pitch and optional illustration, then keep or pass. A workshop may reject every proposal.
- **Thumbs up** (K) saves to your Collection. **Thumbs down** (D) passes. **Undo** (U) takes back the last ten decisions, even after a restart.
- **Collection > How did it go?** Record whether an idea made you laugh and whether you tried a prototype elsewhere. Change either answer whenever you like or click it again to clear it. The separate two-day question still measures interest. Run `ideate feedback --format json` for local counts by tone across currently saved ideas. Missing answers count toward `saved` only. No titles or IDs appear in the report.
- **Collection > All outcomes > Still want to try** shows cards you still wanted after two days and explicitly marked **Not tried**. Use `ideate collection --outcome to-try --format markdown` for the same shortlist. This command prints the cards themselves. [Other outcome filters](docs/discovery.md#find-an-idea-to-try) help you revisit a laugh, a stalled experiment or a working prototype.
- **Offline Concept Lab** on the details page proposes different directions for the same ingredients. Press **6** in terminal review. Each proposal includes a first experiment and a test. [Explore a card without a model](docs/offline-lab.md).
- **Another angle** cycles through six questions with a d6 or twenty with a d20 about the same ingredients in Discover. It works offline and leaves your deck in place. Copy the brief or handoff to keep the question on screen. The original card stays unchanged in Collection.
- **Reroll d6** or **Reroll d20** asks the local team for another pitch from the same ingredients, format, platform and language. The d6 favors a recognizable interpretation. The d20 pushes for a different audience or setting. Use **Refine > Undo the last change** to go back one step.
- **Copy pitch** takes just the ingredients, constraints, name, pitch, audience and payoff as Markdown. Use **Details** for the walkthrough and full image, **Team notes** for the decision and alternatives, and **Open questions** for risks and the first experiment. Under **Refine**, type feedback or use **Dictate feedback** on Windows. Review it, then send it to the local writer or choose **Copy for agent** to continue in a separate chat. Paste the JSON under **Review an agent reply** in Refine, compare the changed fields and accept or discard the revision.
- **More like this** (M) keeps one concept and the kind of project, and swaps the other concept.
- For a new offline roll with an explicit **die**, D6 deals exactly two concepts; D20 deals exactly two concepts plus one typed constraint. This is separate from angle browsing and local-team rerolls above. With no explicit die, the CLI retains historical edition-5 behavior; saved receipts keep their original edition.
- **Filters** (F) narrow things down. Choose a kind, then what it's for, such as puzzle, story, productivity or music, and whether it runs on your own machine or in the cloud. You can also pin a platform, language, stack, tone or size, or pick a preset such as Games, Native apps, Cloud services or Retro games.
- [Seventeen writers](docs/writers.md) lean toward different ideas. Try the same ingredients with **Open for business** to find a costly workaround or **Public good** to explore privacy and cooperation. The original four cover all six strengths. Choose a Discover lead under **Settings > Lead**. Use **Appearance > Hide mascots** for a text-only team. Each remembers its own die, favorites and exclusions.

Everything stays on your computer, in Documents/Ideate for new profiles. Set `IDEATE_HOME` to move it. [How the controls work](docs/discovery.md) · [Themes](docs/themes.md)

For a finished service, the desktop can show a sample event, the rule it triggered and the result without an image model. [Export the same preview from the CLI](docs/models.md#service-previews-from-finished-notes).

### Terminal controls

The same deck works from a terminal. In `ideate review`, press **1** for the pitch, **2** for details, **3** for team notes, **4** for questions, **5** for saved rounds when available and **A** for another angle on a raw combination. Use Page Up and Page Down on small screens.

`ideate pitch --seed 42 --index 4` shows a starting point offline. For a finished card and the matching result from `assist`, use `ideate pitch --idea card.json --notes result.json`. Add `--view details`, `--view team`, `--view questions` or `--view rounds` to dig deeper. In the terminal Rounds view, use `[` and `]` to step between revisions. Use `--format markdown` for sharing, `--format json` for automation or `--format tui` for a read-only terminal viewer.

```sh
ideate review
ideate roll --count 5
ideate ingredients
ideate roll --pair running,gators --kind game --platform nes
ideate roll --kind app --topic business
ideate roll --kind service --topic business --runs cloud
ideate brief --pair running,gators --platform nes --kind game --format json > card.json
ideate roll --platform android --kind game --topic puzzle --count 5
ideate roll --platform windows --topic productivity --runs local
ideate brief --kind game --family grid --platform c64 --seed 42 --lab auto
ideate brief --kind game --family spatial --platform windows --seed 42 --lab surfing,vampires
ideate roll --kind app --topic productivity --language go --platform windows,macos,linux
ideate roll --start language --language fortran --tone wild
ideate routes --language blood --format json
ideate roll --language blood --kind tool --runs local --seed 42 --count 5
ideate roll --platform nes --die d20
ideate batch --path overnight --seed 42 --count 1000 --top 12
ideate audit --platform nes
```

Text rolls give one line per idea. Use `--format markdown` for the full workshop brief. JSON and JSONL retain receipts. `--pair` takes two catalog IDs from unrelated worlds. Explicit D6 has no added modifier; explicit D20 retains its typed constraint even with a chosen pair. Use it with `roll`, `brief` or `pitch`. Save the JSON brief to pass exactly that card to `assist` or `handoff`.

For a read-only inventory of saved reviews, use [bounded review](docs/models.md#check-before-starting-a-workshop) with `--max-new 0` and an explicit model name. For a long run, repeat the same `batch` command to resume. See the [batch workflow](docs/models.md#batch-workflow) for saved finalists, optional local review and recovery after a failed workshop.

**Experimental Blood route (opt-in):** `--language blood` or `--stack blood-cli` selects a documented pre-alpha data-family terminal tool/grid-family turn-based game route. Linux x64/arm64, macOS 15+ Apple Silicon and experimental Windows x64 require a pinned compiler and native checks; no application has been built or qualified by Ideate. It is not selected in ordinary rolls or archived decks. It does not install Blood or imply a GUI, mobile, console or production networking target. See the [catalog](catalog/README.md).

`audit` deals long sessions and reports when things start to repeat. The same seed, filters and deck edition reproduce a draw. Save the card for exact replay across deck updates. Model replies can vary.

## What is in the deck

- 896 concepts from 60 worlds yield 377,096 possible pairs. The deck ranges from backstage rituals to deep-sea creatures. Each has an authored prompt ([original deck](catalog/decks/3/angles.deck), [first expansion](catalog/decks/4/angles.deck), [new worlds](catalog/decks/5/angles.deck)) that gives the offline deck something to ask about. Each links to an article to start reading from.
- Two concepts on a card always come from different worlds, and worlds that are too close never meet. Grounded cards use two ordinary concepts, twisted ones add something odd, and wild cards use two odd ones. [How cards are put together](catalog/README.md) · [The research behind it](docs/research/generators.md)
- 118 documented ways to build them, from iOS and Android to Godot, web, cloud services, small boards, the NES, C64 and Amiga. Each lists its requirements, limits, sources and a platform test. Documented does not mean we have built it. [Validation](docs/validation.md) lists what has actually run.
- By default, three grounded, five twisted and two wild cards in every ten.
- One roll in 12,000 is shiny. It means nothing and you will want one anyway.

The interface and decks are in English. Finished ideas can be written in 20 languages or any other your model knows. [Languages](docs/research/languages.md) · [Culture and perspectives](docs/research/perspectives.md)

## Let them cook

![Glitch, Sterling, Morse and Riff in the workshop with the custom idea box and offline filters](docs/screenshots/workshop.png)

Click a writer during a live pitch to follow their idea and latest comment. Choose **Resume live** to return to the discussion. Click the pot to see all proposals during a workshop or start a wave when the team is idle. The visible starter can catch a writer's attention even with AI turned off.

For services, the team compares promising pitches with the current workaround. Select **Open questions** to see the expected gain, who bears the cost of a mistake and what to test. These are hypotheses for a pilot. [How the review works](docs/research/idea-lab.md)

The writers start on launch when you left AI on. Ideate finds [Ollama](https://ollama.com) or llama.cpp on whatever port it is using, and model files you have already downloaded. It picks the best one that fits your graphics card and starts whatever it needs. If you have none, it suggests one that fits your graphics memory. If something is missing, it says what, and can copy a request for an AI assistant to sort it out with you.

![Claim Check on Linux and Rust. The service holds a priority ticket against a GPU booking and releases it when the slot is used or returned.](docs/screenshots/finished-idea.png)

*Claim Check is an editorial example. The service preview shows a sample booking, the decision and its result.*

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
- **Pick your team.** Pick four writers for 20 pitches or **Everyone** for 85. In the larger group, up to four proposals go through the six rounds. Four finalists take the seats around the pot. Every team is held to the same standard. Who you pick changes where the ideas go. You can also [make your own](docs/writers.md#make-your-own), by hand or with a coding agent.
- **Share > Copy handoff** copies Markdown with the idea, team discussion when available, open questions and an optional approach for someone working outside Ideate. **Copy brief** copies only the write-up.

![Team notes with Pitch history expanded for Morse’s first revision of a Commodore 64 game](docs/screenshots/rounds.png)

*From a live local workshop. Sterling suggested a choice between safe and risky food. Morse put that choice on the J and K keys. A recorded round can still have problems. [Read what failed in this run](docs/research/idea-lab.md#a-complete-local-game-workshop).*

Generated artwork uses a separate 5.2 GB download offered under the AI button. Service event previews work without that download.

A live workshop can take time. One four-writer C64 run took about 30 minutes on a single local model slot. You can still roll offline or [use your agent](#no-graphics-card-use-your-agent). Treat pitches as proposals. Check the numbers, rules and assumptions before acting on them.

Local generation uses the model on your computer. Optional online research, downloads and external agents have separate controls. [Models, timing and pictures](docs/models.md)

## No graphics card? Use your agent

The offline deck needs no paid plan. If you already use a coding agent, you can ask it to play the team. Host support varies. [Check the integration evidence](docs/harness-adapters.md) before relying on automatic saving or web research.

1. Install Ideate and add its skill. In Claude Code and Codex it is a plugin:

   ```sh
   claude plugin marketplace add pueo-labs/ideate && claude plugin install ideate@ideate
   codex plugin marketplace add pueo-labs/ideate && codex plugin add ideate@ideate
   ```

2. In the app, open the gear, choose **Agent**, click **Copy workshop instructions** and paste what it copies. Any other agent that can run commands can read the skill from the link in there.
3. Ask the agent to deal a card and pitch as your team. If it supports writing checked notes, the finished idea appears on your shelf. Review any request to use the web or an external model.

The pasted request uses some of your plan. The request tells the agent to make one idea at a time, buy nothing and never switch to pay-per-use. Ideate cannot enforce that, so check the limits in your plan. [What has been tried with which agent](docs/harness-adapters.md)

### Give a teammate their dream idea

Open **Settings > Agent** and [pick someone](docs/screenshots/dream.png) under **Who has final say?** The same ingredients and platform still matter. The lead gets two attempts at a design, the others challenge a weak spot and the lead decides what to sacrifice. Look for that choice in the pitch and its cost in the example. Select **Whole team** to go back. This choice lasts for the session and leaves Discover and the automatic shelf alone.

**Copy workshop instructions** includes the selected profile and deal filters. With the local agent, a fresh session sees the pitch and team priorities with the lead hidden. It must identify the lead and judge the example workable before the idea reaches your shelf. Both passes use the same model, so check the reasoning yourself. The shared time limit starts at five minutes and can go up to fifteen for a dream idea.

### Ask a local agent for one idea

Open **Settings > Agent**, connect a llama.cpp model, pause automatic ideas and wait for the current job to finish. Choose a time limit and click **Ask Codex for one idea**. This preview needs the Codex CLI and a local server that supports the Responses API. It uses your filters and team methods to request one English pitch. **Stop Codex** cancels it. Whole team mode allows one to five minutes and checks the answer before saving one card. This runs separately from the twenty-pitch workshop.

## Take an idea with you

Reopen a revised brief with `ideate brief --idea CARD.json --notes RESULT.json`. If you only have the seed and index, use `ideate brief --seed N --index N --notes RESULT.json` with the original filters. Both return the same Markdown when the card ID matches. A saved link may predate the latest revision. Check the claim again before relying on it. JSON output remains the original card receipt.

Use `ideate handoff --idea CARD.json --notes RESULT.json` for the same Markdown from the terminal. Omit `--notes` to start from a raw card. The result must belong to that card. The handoff suggests a first experiment and compares one other route when the filters and a shared capability allow it. Saved source links and catalog references are leads to check. Exporting fetches nothing and verifies no claims.

**Share > Export idea** saves the write-up, research, original card, optional picture and Markdown handoff in a new folder. You decide whether to share it or use any of the suggestions. Only the separate CLI command below also initializes a local Git repository for the notes.

```sh
ideate brief --seed 42 --index 0 --format json > idea.json
ideate init --idea idea.json --path my-new-project
```

It pushes nothing and installs nothing. The [portable skill](skills/ideate/SKILL.md) tells a coding agent how to refine it and leave checked notes under it, and a read-only MCP server lets one deal cards. The plugin packages the discovery, character and [loop-test](skills/ideate-loop-test/SKILL.md) skills: `/plugin install ideate --marketplace pueo-labs/ideate`. Work with specific agents is [still being tested](docs/harness-adapters.md).

## Build from source

Use Rust 1.101.0 to match CI and install your system’s native build tools. The package declares Rust 1.95 as its minimum.

```sh
cargo run --locked --features desktop --bin ideate-desktop
cargo install --locked --path . --features desktop,local-ai
```

[Build and test instructions](docs/validation.md)

[Roadmap](ROADMAP.md) · [Architecture](docs/architecture.md) · [Research library](docs/research.md) · [Card schema](schema/card-v1.json) · [Apache-2.0](LICENSE)
