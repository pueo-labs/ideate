# Ideate

**Wild ideas. Sensible ways to build them.**

Ideate deals you ingredients for games, apps, services and gadgets, one card at a time. A card says what kind of thing to make and hands you two concepts that don't belong together. It is a Rust app that runs offline, with no account.

> **Shadows × animals who faked it** · a mobile game

> **Pickpockets × old photographs** · a mobile app

> **Trees older than countries × lost keys and locksmiths** · a retro game for the C64

Peanut butter and jelly has been done. This is peanut butter and ants. A card is not the idea, it is where to start looking.

If your computer can run a local model, one switch puts four **writers** to work. They read up on both concepts, come up with twenty ideas, judge each one alone, write up the winner as a whole product and draw what it could look like. While Ideate is open they keep going, so the next finished idea is already waiting when you turn one down.

![The workshop: four pixel-art writers around a steaming pot, working on the next idea](docs/screenshots/workshop.png)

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

The [latest release](https://github.com/pueo-labs/ideate/releases/latest) is older than this page. **Only on main for now:** the cards and the workshop shown above, topic filters, the twelve writers and your own team, the handoff note, the retro picker, favorites and exclusions, backups, `ideate audit` and AI that connects by itself. Build from source to try them.

## Use it

Vote on the first card. Nothing needs setting up.

- **Thumbs up** (K) saves to your Collection. **Thumbs down** (D) passes. **Undo** (U) takes back the last ten decisions, even after a restart.
- **More like this** (M) keeps one concept and the kind of project, and swaps the other concept.
- The **die** decides how often a third concept turns up. A d6 is steadier, a d20 is stranger.
- **Filters** (F) narrow things down. Choose a kind, then what it's for, such as puzzle, story, productivity or music, and whether it runs on your own machine or in the cloud. You can also pin a platform, language, stack, tone or size, or pick a preset such as Games, Native apps, Cloud services or Retro games.
- [Twelve writers](docs/writers.md) lean toward different ideas. Pick one for company in Discover. Each remembers its own die, favorites and exclusions.

Everything stays on your computer, in Documents/Ideate for new profiles. Set `IDEATE_HOME` to move it. [How the controls work](docs/discovery.md) · [Themes](docs/themes.md)

The same deck works from a terminal.

```sh
ideate review
ideate roll --platform android --kind game --topic puzzle --count 5
ideate roll --platform windows --topic productivity --runs local
ideate roll --start language --language fortran --tone wild
ideate roll --platform nes --die d20
ideate batch --path overnight --seed 42 --count 1000 --top 12
ideate audit --platform nes
```

`audit` deals long sessions and reports when things start to repeat. A seed always gives the same cards, and cards you saved earlier keep opening after the decks change.

## What is in the deck

- 304 concepts from 19 worlds, such as animals, crime, food, the body and things that don't exist. All plain text, written in advance. Each links to an article to start reading from.
- Two concepts on a card always come from different worlds, and worlds that are too close never meet. Grounded cards use two ordinary concepts, twisted ones add something odd, and wild cards use two odd ones. [How cards are put together](catalog/README.md) · [The research behind it](docs/research/generators.md)
- 116 documented ways to build them, from iOS and Android to Godot, web, cloud services, small boards, the NES, C64 and Amiga. Each lists its requirements, limits, sources and a platform test. Documented does not mean we have built it. [Validation](docs/validation.md) lists what has actually run.
- By default, three grounded, five twisted and two wild cards in every ten.
- One roll in 12,000 is shiny. It means nothing and you will want one anyway.

The interface and decks are in English. With AI on, finished ideas can be written in 20 languages or any other your model knows. [Languages](docs/research/languages.md) · [Culture and perspectives](docs/research/perspectives.md)

## Turn AI on

Click **Turn AI on**. Ideate finds [Ollama](https://ollama.com) or llama.cpp on whatever port it is using, and model files you have already downloaded. It picks the best one that fits your graphics card and starts whatever it needs. If you have none, it suggests one that fits your graphics memory. If something is missing, it says what, and can copy a request for an AI assistant to sort it out with you.

![The top of a finished card. Chain Shift, a cycling game that grew out of bicycles and islands that disappear, with a drawn screenshot](docs/screenshots/finished-idea.png)

- **Every finished idea has the same layout.** A name, a picture of the product itself, who it's for, how it works, what's in it, the full version, what already exists, the biggest risk and what to build first.
- **They work ahead.** Up to 420 finished ideas wait on the shelf, best first. A hard-to-please reader looks at every idea twice, and gimmicks and things that make no sense are dropped before you see them. This keeps your graphics card busy, so there is a **Take a break** button.
- **Say what you are into**, or leave it empty for a bit of everything. "Rust, puzzle games, tools for small shops, no social networks" steers the writers, the reader and the choice of tools.
- **They learn what you like.** After three likes, two of the writers and the judge go by what you kept and passed on. The other two keep surprising you. This stays on your computer.
- **Sort raw concepts** shows only the pairs. The ones you like get cooked first.
- **Bring your own idea.** Type it on the first screen and it goes through the same workshop.
- **Talk to whoever pitched it.** Ask a question or say what to change. They answer, rewrite the idea and can go one step back. You can also have them build a pitch that lost.
- **Two days later** it asks once whether you still want to build what you liked. What faded stops being an example for the writers.
- **Pick your team.** Twelve characters with their own stories, tastes and ways of working, and four seats. Every team is held to the same standard. Who you pick changes where the ideas go. You can also [make your own](docs/writers.md#make-your-own), by hand or with a coding agent.
- **Copy handoff** copies a note for a coding agent: what the idea is, what to question, what to research, and how to build it in waves without spending money. **Copy brief** copies only the write-up.

Pictures need a separate download of 5.2 GB, offered under the AI button. Without it you still get everything else.

A card takes about a minute on an RTX 4090. Results vary, and games come out strongest. Plain rules catch filler, repair it or take it out, but they cannot tell a good idea from a bad one. Nothing a model writes has been checked by anyone.

Everything runs on your own computer unless you ask it to check documentation online, and it never falls back to a paid service. [Models, sizes and pictures](docs/models.md)

## Build the one you like

In the app, **Start this project** makes a folder with the write-up, the research, the picture, a handoff note and a new local Git repository, and gives you a first prompt for a coding agent. The note says that this is an idea and not a plan. It asks for thinking and current research first, then a design, a roadmap and a build in waves. In a terminal:

```sh
ideate brief --seed 42 --index 0 --format json > idea.json
ideate init --idea idea.json --path my-new-project
```

It pushes nothing and installs nothing. The [portable skill](skills/ideate/SKILL.md) tells a coding agent how to build from it or leave checked notes under it, and a read-only MCP server lets one deal cards. For Claude Code there is a plugin with both skills: `/plugin install ideate --marketplace pueo-labs/ideate`. Work with specific agents is [still being tested](docs/harness-adapters.md).

## Build from source

Use Rust 1.95 or later and your system's native build tools.

```sh
cargo run --locked --features desktop --bin ideate-desktop
cargo install --locked --path . --features desktop,local-ai
```

[Build and test instructions](docs/validation.md)

[Roadmap](ROADMAP.md) · [Architecture](docs/architecture.md) · [Research library](docs/research.md) · [Card schema](schema/card-v1.json) · [Apache-2.0](LICENSE)
