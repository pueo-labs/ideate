# Ideate

**Wild ideas. Sensible ways to build them.**

Ideate deals you ideas for games, apps, tools and gadgets, one card at a time. Each card has something odd worth doing, a first version small enough to build and a test that tells you whether it works. It is a Rust app that runs offline, with no account and no model.

> **The Quiet Set · The Veto** · A drummer lives in an apartment and would like to keep living there. Nobody votes for anything. Each person crosses out one of the practice times they can't live with, and you do whatever is left.

> **Light Duty · Both Hands** · Climb a lighthouse in a storm to relight the lamp before the fishing boats turn in. With the oil can you can only go straight. Put it down to turn a corner, and it has to stay put while you find a better angle.

> **Tea and Biscuits · Off by One** · A choir treasurer is out by four pounds twenty and will not sleep until it's found. The totals don't match. It looks for one payment, or a pair, that would explain the exact difference.

![Native Ideate showing Meeting Tax, thumb controls, the die and Glitch](docs/screenshots/native-writers.png)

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

The [latest release](https://github.com/pueo-labs/ideate/releases/latest) is older than this page. **Only on main for now:** the larger idea decks shown above, the four writers, the retro picker, favorites and exclusions, backups, `ideate audit` and the AI notes. Build from source to try them.

## Use it

Vote on the first card. Nothing needs setting up.

- **Thumbs up** (K) saves to your Collection. **Thumbs down** (D) passes. **Undo** (U) takes back the last ten decisions, even after a restart.
- **More like this** (M) finds the same activity somewhere else, or the same setting with something new to do.
- The **die** decides how often a card comes with an extra rule. A d6 is steadier, a d20 is stranger.
- **Filters** (F) pin a platform, language, stack, tone or size. Or pick a preset such as Games, Native apps, Cloud services or Retro games.
- [Four writers](docs/writers.md) lean toward different ideas. Each remembers its own die, favorites and exclusions.

Everything stays on your computer, in Documents/Ideate for new profiles. Set `IDEATE_HOME` to move it. [How the controls work](docs/discovery.md) · [Themes](docs/themes.md)

The same deck works from a terminal.

```sh
ideate review
ideate roll --platform ios,android --kind game --seed 42 --count 5
ideate roll --start language --language fortran --tone wild
ideate roll --platform nes --die d20
ideate batch --path overnight --seed 42 --count 1000 --top 12
ideate audit --platform nes
```

`audit` deals long sessions and reports when activities start to repeat. A seed always gives the same cards, and cards you saved earlier keep opening after the decks change.

## What is in the deck

- 150 settings, 193 activities and 50 extra rules, written by hand and matched so that an activity only appears where it makes sense, plus 100 complete ideas. [Catalog](catalog/README.md)
- 116 documented ways to build them, from iOS and Android to Godot, web, cloud services, small boards, the NES, C64 and Amiga. Each lists its requirements, limits, sources and a platform test. Documented does not mean we have built it. [Validation](docs/validation.md) lists what has actually run.
- By default, three grounded, five twisted and two wild cards in every ten.
- One roll in 12,000 is shiny. It means nothing and you will want one anyway.

The interface and decks are in English. [Languages](docs/research/languages.md) · [Culture and perspectives](docs/research/perspectives.md)

## Optional AI notes

If you already run [Ollama](https://ollama.com) or llama.cpp, a local model can add four short notes under a card: a moment of somebody using it, the test worked through with real values, the biggest risk and one thing to try next. **Your card never changes.** A rule check looks for dropped conditions, missing numbers and filler, asks the model to fix them, and removes any note that still fails. It cannot catch everything, so the notes stay marked as unverified.

In Discover, click **AI off**, choose an installed model, then **Refine just this idea** or **Turn AI on** for the session. Liking a card keeps its notes. Ideate only talks to your own computer unless you ask it to check documentation, and it never falls back to a paid service. [Models, setup and image previews](docs/models.md)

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
