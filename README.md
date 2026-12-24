# Ideate

**Wild ideas. Sensible ways to build them.**

Ideate deals you ingredients for games, apps, services and gadgets, one card at a time. A card says what kind of thing to make and hands you two concepts that don't belong together. It is a Rust app that runs offline, with no account.

> **Shadows × animals who faked it** · a mobile game

> **Pickpockets × old photographs** · a mobile app

> **Trees older than countries × lost keys and locksmiths** · a retro game for the C64

Peanut butter and jelly has been done. This is peanut butter and ants. A card is not the idea, it is where to start looking.

If you have a local model, one switch puts a small **workshop** on it. It reads up on both concepts, makes four pitches, argues over them and writes up the winner as a whole product. From *waiting in line × hibernation*, gemma4:26b came up with this.

> **Frozen Paths.** This is a resource management strategy game for people who like slow, thoughtful planning. The unique part is that your units physically change the map. When you hibernate workers to survive the cold, they turn into permanent, frozen terrain that alters how you move next season.

The same card gave a different game on another run, shown here.

![Ideate showing the card Waiting in line × hibernation, with the workshop's game Slow Breath written up underneath](docs/screenshots/native-writers.png)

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

The [latest release](https://github.com/pueo-labs/ideate/releases/latest) is older than this page. **Only on main for now:** the cards and the workshop shown above, topic filters, the four writers, the retro picker, favorites and exclusions, backups, `ideate audit` and AI that connects by itself. Build from source to try them.

## Use it

Vote on the first card. Nothing needs setting up.

- **Thumbs up** (K) saves to your Collection. **Thumbs down** (D) passes. **Undo** (U) takes back the last ten decisions, even after a restart.
- **More like this** (M) keeps one concept and the kind of project, and swaps the other concept.
- The **die** decides how often a third concept turns up. A d6 is steadier, a d20 is stranger.
- **Filters** (F) narrow things down. Choose a kind, then what it's for, such as puzzle, story, productivity or music, and whether it runs on your own machine or in the cloud. You can also pin a platform, language, stack, tone or size, or pick a preset such as Games, Native apps, Cloud services or Retro games.
- [Four writers](docs/writers.md) lean toward different ideas. Each remembers its own die, favorites and exclusions.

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

The interface and decks are in English. [Languages](docs/research/languages.md) · [Culture and perspectives](docs/research/perspectives.md)

## Turn AI on

Click **Turn AI on**. Ideate finds [Ollama](https://ollama.com) or llama.cpp on whatever port it is using, starts Ollama if it is installed but not running, and picks a model you already have. It remembers the choice next time. If something is missing, it says what, offers to download a starter model, and can copy a request for an AI assistant to sort it out with you.

The card always comes first, and it never changes. The workshop's version appears below it with a name, how it plays or works from start to finish, the full product, why it would last, the biggest risk and what to build first. The three pitches that lost are listed too, in case you like one of them better.

It takes about 20 seconds a card with gemma4:26b on an RTX 4090. Results vary. Games come out strongest, and services sometimes drift toward something ordinary. Plain rules catch filler, repair it or take it out, but they cannot tell a good idea from a bad one.

Everything runs on your own computer unless you ask it to check documentation online, and it never falls back to a paid service. [Models, setup and image previews](docs/models.md)

## Build the one you like

```sh
ideate brief --seed 42 --index 0 --format json > idea.json
ideate init --idea idea.json --path my-new-project
```

This creates a new local Git repository with the card, a README and a research plan. It pushes nothing and installs nothing. **Copy brief** puts the ingredients and the workshop steps on your clipboard, ready to paste into any assistant. The [portable skill](skills/ideate/SKILL.md) tells a coding agent how to build from it or leave checked notes under it, and a read-only MCP server lets one deal cards. Work with specific agents is [still being tested](docs/harness-adapters.md).

## Build from source

Use Rust 1.95 or later and your system's native build tools.

```sh
cargo run --locked --features desktop --bin ideate-desktop
cargo install --locked --path . --features desktop,local-ai
```

[Build and test instructions](docs/validation.md)

[Roadmap](ROADMAP.md) · [Architecture](docs/architecture.md) · [Research library](docs/research.md) · [Card schema](schema/card-v1.json) · [Apache-2.0](LICENSE)
