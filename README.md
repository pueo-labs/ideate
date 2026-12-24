# Ideate

**Wild ideas. Sensible ways to build them.**

Ideate is an offline Rust app for discovering games, apps and tools. Browse for fun. Keep the ones you would actually play or use. When one sticks, take its rules, technical constraints and first experiment into a coding agent or build it yourself.

The [latest release](https://github.com/pueo-labs/ideate/releases/latest) includes the CLI, terminal deck, native desktop app, local Collection, batch search and read-only MCP server. AI features are optional. See [validation](docs/validation.md) for exactly what has run and [the roadmap](ROADMAP.md) for open work.

The screenshot and new controls below show the **main branch**. The release installer still downloads the published release. Build from source for the writers, retro picker, category preferences, backups and four-pass editor.

![Native Ideate showing Meeting Tax, thumb controls, the die and Glitch](docs/screenshots/native-writers.png)

**Your first idea is ready immediately.** Ignore setup and vote, or choose Steady for occasional twists and Adventurous for frequent ones. Pick a writer and choose **Make my own mix**. Each of the four writers remembers its own die, favorites and exclusions. A favorite can come earlier. Excluding a category removes it from future rolls. Click the active choice again for neutral. Your first card stays put.

Returning users can open **Settings > Rolls** for the same choices. Use **Writer** for the character, story, reactions and influence. Use **Appearance** for system mode, themes and motion. [First run](docs/screenshots/first-run.png) · [Roll preferences](docs/screenshots/rolls.png) · [How the controls work](docs/discovery.md)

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

## A few cards you might get

**Last Good Take** · An audio recorder for rehearsals. Hit save *after* you finally play the solo right. Start with a rolling buffer and check that the saved clip contains the passage before the keypress.

**Terms and Conditions Apply** · Every dungeon upgrade carries fine print. Unlimited arrows come with a wolf every thirty seconds. Can a player turn the wolf into an advantage?

**The Floor Is Soup** · A restaurant tilts one degree each turn. Move bread baskets to absorb the flood before it reaches a critic. We [compiled a tiny Commodore 64 experiment](docs/research/legacy.md) to check whether this ridiculous premise could fit.

## Build from source

Use Rust 1.95 or later and the native build tools for your OS. Cargo needs the dependencies cached for an offline build. Once built, ordinary use requires no model, account, API, subscription or network.

```sh
cargo run --locked -- review
cargo run --locked --features desktop --bin ideate-desktop
cargo run --locked --no-default-features -- roll --seed 42 --count 10
```

For the commands below, install the binaries locally with `cargo install --locked --path . --features desktop` or use the corresponding Cargo commands. Add `local-ai` to the feature list only for the optional model commands. [Build and test instructions](docs/validation.md)

## Discover and Collection

**Thumbs up** (K) saves, **thumbs down** (D) passes and **Undo** reverses the last ten decisions across restarts. Collection is searchable and stored locally. Collection has Likes and a Hall of Fame for ideas started with `ideate init`. Removing a like leaves the project alone. New profiles use Documents/Ideate. Set `IDEATE_HOME` for a different location. Existing .ideate directories stay in use. **More like this** searches for another pitch in the same family. Browse with the keyboard in either interface.

The default aims for **3 grounded, 5 twisted and 2 wild** cards per ten. One slot tries a retro route if eligible. Change the era, limit the tone or pin any combination of filters. Leave the rest to the seed. Start with a name, language, stack, platform or creative constraint.

For games, apps and tools, the default favors **iOS + Android** on phones and **macOS + Windows + Linux** on desktop. Nine in ten eligible draws try the whole group. A single stack must support every target. Platform-specific ideas still appear, especially for native device features or a fixed stack. Use `--platform ios` for just iOS, `--platform ios,android` for both phones or `--platform macos,windows,linux` for all three desktop systems.

```sh
ideate review --kind game --platform android
ideate roll --platform ios,android --language rust --kind game --seed 42 --count 5
ideate roll --start language --language fortran --tone wild
ideate roll --era retro --platform amiga
ideate roll --favorites grid,arcade --exclude service,device --count 10
ideate roll --platform nes --scope quick --die d20
ideate projects --format json
ideate routes --platform web --kind game --format json
ideate hunt --max-attempts 12000 --seed 42
```

A shiny gets a small star mark and a text label. The chance is one in 12,000 eligible rolls. Rarity never improves the recommendation. A replay preserves the result. [Discovery and creative methods](docs/discovery.md)

### Meet the writers

[Glitch, Sterling, Morse and Riff](docs/writers.md) have different tastes. Glitch starts you off. Click the lower-left die to switch between a steadier **d6** and a **d20** that adds more twists. Open the gear to change writer, disable their influence or hide them. **Advanced** includes Quick and Complex scope.

**Try the offline generator first.** Read the next paragraph to see what someone would do over an entire session and why they would come back. For a promising idea, we recommend **AI off > Refine just this idea** with a configured local model. This is a deliberate action. Four local passes explore alternatives, challenge feasibility, draft the product and compare the revision with the original. Keep the original test handy. A model can still change the rules. Optional source checks and mockups have separate controls. The [portable skill](skills/ideate/SKILL.md) gives a coding harness the same workflow with broader research.

## The intelligence lives in the catalog

The Discover footer in the source build gives you **All ideas**, **Games**, **Console games**, **Native apps**, **Cloud services** and **Retro games**. Choosing a preset replaces the current filters. Open **Advanced** or press F to refine a preset, then use Back or Escape to cancel. The bulb briefly lights up gold when a neutral theme is active. Reduce motion keeps it still.

**Retro games** offers 23 historical machines, including NES, Genesis, Nintendo 64, Game Boy, Amiga and classic Macintosh. Choose a specific machine for its controls, constraints and test plan. See the [hardware evidence](docs/research/legacy.md).

Modern console SDK routes are opt-in. The [console route](catalog/consoles.json) supports a desktop controller prototype. [Unity console exports](https://unity.com/solutions/console) require approval from each platform holder and a qualifying license. Try `ideate roll --kind game --capability console` or pin a target with `--platform switch`, `--platform playstation` or `--platform xbox`. The cloud shortcut selects managed service ideas. Choosing one never creates or pays for infrastructure.

Discover starts with a short concept. Cards with a variation show the twist inline. Build details and sources are available separately. See the [100-draw editorial review](docs/research/quality.md).

The [source catalog](catalog/README.md) contains 100 core pitches, 112 variation rules, 116 documented routes and ten families of compatible scenes, mechanics and constraints. It covers current phones and desktops, browser games, cloud and self-hosted services, boards, C64, Amiga, classic Macintosh and more. Every eligible route has prerequisites, limitations, sources and a platform test. Filters require a single route that covers every requested target. Inspect the reason to build it, the first real behavior and what could break. A documented route still needs a device test.

The interface and built-in pitches are in English. Some cards draw on different languages, places and eras. [Culture and perspectives](docs/research/perspectives.md) · [Language support and gaps](docs/research/languages.md)

## A thousand rolls before breakfast

```sh
ideate batch --path overnight --seed 42 --count 1000 --top 12
ideate-desktop --batch overnight --finalists
ideate-desktop --batch overnight
```

Open **Collection > Backups** to save likes or import a JSON backup. Every card must replay before the merge. One Undo removes just the new likes.

Use `ideate models` or the desktop AI status button to detect available local tools on request. The offline shortlist rewards variety. The raw batch preserves every roll. Multiple rolls can explore the same premise. Optionally ask an installed local model to select and expand a few finalists, or generate concept images through a separate local image server. [Overnight workflow, recommended models and cost controls](docs/models.md)

## From a card to a project

```sh
ideate collection --format markdown
ideate export --path likes.json
ideate import --path likes.json
ideate brief --seed 42 --index 0 --format json > idea.json
ideate validate --idea idea.json
ideate init --idea idea.json --path my-new-project
```

The last command creates a **new local Git repository** with the card, README and research plan. No remote, push, package installation or generated code execution. The [portable skill](skills/ideate/SKILL.md) instructs a coding agent to preserve the central interaction, check current language and platform guidance, document research and build through practical acceptance tests when requested.

Pi, Hermes, Codex, Antigravity, Claude Code and Grok Build are [integration targets](docs/harness-adapters.md). A host controls its tools and quota. Ideate has no direct paid fallback. [Build workflow](docs/harness-workflow.md) · [MCP and integration evidence](docs/research/integrations.md)

## Native appearance

![Ideate showing Shadow Department in neutral light mode](docs/screenshots/light.png)

The native desktop app follows your system appearance in grayscale by default. Use the **Settings** gear to choose Light or Dark, reduce motion or explore [seven fixed themes and a local theme](docs/themes.md), including three inspired by Sanzo Wada. The [transparent mark](assets/mark.png) pulses on a new roll and celebrates Keep.

**Want AI on for the whole session?** In Discover, click **AI off**, select **Discover installed models**, choose a trusted local model and click **Turn AI on**. This refines the current idea and new Discover rolls until you turn it off, a request fails or you quit. Choose **Refine just this idea** for a single pass through the workflow. Online source checks and image generation are separate choices.

**AI assisted** identifies a card with feedback or a preview when automatic mode is inactive. **Copy brief** keeps the original intact. **Copy with AI notes** appends the unverified proposal. Choose **Create and save mockup** for an image through a separate server. See [research notes and image setup](docs/models.md).

In Discover or Collection, **Copy brief** puts the original Markdown brief on your system clipboard. The title is followed by a line like **Twisted · App · iOS · Swift**, then the pitch, starting constraint, audience, first build, acceptance test, stack, sources and replay details. Optional model suggestions stay separate. On Linux, keep Ideate open until you paste if your desktop has no clipboard manager.

[Roadmap and issues](ROADMAP.md) · [Architecture](docs/architecture.md) · [Research library](docs/research.md) · [Card schema](schema/card-v1.json) · [Apache-2.0](LICENSE)
