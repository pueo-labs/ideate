# Ideate

**Wild ideas. Sensible ways to build them.**

Ideate deals you ideas for games, apps, tools and gadgets, one card at a time. Each card joins two things that don't usually meet and adds one rule that makes them worth building. It is a Rust app that runs offline, with no account.

> **Dungeon crawler × a war between Monday and Tuesday**
> Where doing nothing is often the best move. Nobody ever dies.

> **Bulk renamer × mushrooms talking underground**
> Where it leaves a note for the next person. It never touches the original file.

> **Demolition game × a dragon with hay fever**
> Where you're tied to something heavier than you.

A card is a spark, not a plan. It stays short on purpose. If you have a local model, one switch lets it take the idea further, underneath the original.

![Ideate showing an exploration game set in an elevator to 1904, with a local model taking the idea further underneath](docs/screenshots/native-writers.png)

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

The [latest release](https://github.com/pueo-labs/ideate/releases/latest) is older than this page. **Only on main for now:** the short cards shown above, topic filters, the four writers, the retro picker, favorites and exclusions, backups, `ideate audit` and AI that connects by itself. Build from source to try them.

## Use it

Vote on the first card. Nothing needs setting up.

- **Thumbs up** (K) saves to your Collection. **Thumbs down** (D) passes. **Undo** (U) takes back the last ten decisions, even after a restart.
- **More like this** (M) keeps the rule and changes the theme, or the other way around.
- The **die** decides how often a card comes with an extra limit. A d6 is steadier, a d20 is stranger.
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

- 211 things to build, 228 themes, 320 rules and 50 extra limits, all plain text written in advance, then cut down by reading what they produced.
- 14 core subjects, such as trust, luck, memory and scarcity. A theme and a rule only meet when they share one, which is what keeps a strange card from being a random one. [How cards are put together](catalog/README.md) · [The research behind it](docs/research/generators.md)
- 116 documented ways to build them, from iOS and Android to Godot, web, cloud services, small boards, the NES, C64 and Amiga. Each lists its requirements, limits, sources and a platform test. Documented does not mean we have built it. [Validation](docs/validation.md) lists what has actually run.
- By default, three grounded, five twisted and two wild cards in every ten.
- One roll in 12,000 is shiny. It means nothing and you will want one anyway.

The interface and decks are in English. [Languages](docs/research/languages.md) · [Culture and perspectives](docs/research/perspectives.md)

## Turn AI on

Click **Turn AI on**. Ideate finds [Ollama](https://ollama.com) or llama.cpp on whatever port it is using, starts Ollama if it is installed but not running, and picks a model you already have. It remembers the choice next time. If something is missing, it says what, offers to download a starter model, and can copy a request for an AI assistant to sort it out with you.

The card always comes first. Under it, the model adds what the idea becomes, how it plays or works, the biggest risk and what to build first. **Your card never changes.** Plain rules catch filler and notes that lose the idea, ask for a rewrite, and remove any note that still fails. They cannot catch everything, so read the notes as suggestions.

Everything runs on your own computer unless you ask it to check documentation online, and it never falls back to a paid service. [Models, setup and image previews](docs/models.md)

## Build the one you like

```sh
ideate brief --seed 42 --index 0 --format json > idea.json
ideate init --idea idea.json --path my-new-project
```

This creates a new local Git repository with the card, a README and a research plan. It pushes nothing and installs nothing. **Copy brief** puts the same card on your clipboard. The [portable skill](skills/ideate/SKILL.md) tells a coding agent how to build from it or leave checked notes under it, and a read-only MCP server lets one deal cards. Work with specific agents is [still being tested](docs/harness-adapters.md).

## Build from source

Use Rust 1.95 or later and your system's native build tools.

```sh
cargo run --locked --features desktop --bin ideate-desktop
cargo install --locked --path . --features desktop,local-ai
```

[Build and test instructions](docs/validation.md)

[Roadmap](ROADMAP.md) · [Architecture](docs/architecture.md) · [Research library](docs/research.md) · [Card schema](schema/card-v1.json) · [Apache-2.0](LICENSE)
