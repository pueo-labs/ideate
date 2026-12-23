# Ideate

**Find an idea worth building. Keep the good ones. Explore the rest.**

Ideate is a planned open-source, offline-first idea generator for people and coding agents. It combines curated vocabularies, seeded randomness, compatibility rules and a rapid review queue to discover plausible software projects and games. It does not require a large language model, an account, network access or a subscription. A coding harness can consume the same structured ideas and, if invited, develop them into a researched project brief.

> Status: research and design bootstrap. Commands, interfaces and schemas below are proposed contracts, not an available release.

## How it should feel

1. Choose a direction, e.g. native desktop utilities, a retro game, or surprise me.
2. Optionally constrain platform, product type, language, dependency budget, scope, genre, audience, accessibility, multiplayer and more.
3. Roll a card. See a coherent premise, what it does, a compatible stack, why those choices fit, and a small first milestone.
4. Lock the parts that excite you. Reroll a genre, premise or stack without discarding the rest. Every dependent change is visible.
5. Quickly keep, cull or defer each card. After ten appealing ideas, export the backlog to JSON or Markdown. Resume later locally.

Example concept, illustrative rather than an actual generator result:

**Signal Garden** · Native desktop utility · Rust · Offline

A tiny audio-reactive ambient workspace that makes a living garden of abstract waveforms from locally selected sound. Start with a local input fixture, one responsive visual scene and a keyboard-accessible preset picker. Use a std-only deterministic data/scene core; qualify a native Rust GUI/audio backend as an optional layer. No hosted inference, online requirement or remote data storage.

## One engine, several interfaces

- **Library and CLI:** dependency-conscious Rust, portable deterministic core, batch and pipeable output. Usable without any AI.
- **TUI:** a full keyboard-first interactive review deck with lock/reroll controls, backlog, explanation view, undo and export.
- **Native desktop:** Windows, macOS and Linux; a real offline desktop application, not an embedded browser. Same generator and state model; evaluate lightweight Rust-native rendering before committing.
- **Agent skill / plugin:** run the CLI through a coding harness, request JSON and keep human-selected or agent-selected cards in a local backlog.
- **MCP:** optional local stdio adapter with typed tools. No web service and no additional model dependency.
- **Research mode via an external harness:** optionally investigate current stacks and practices, ask consequential alignment questions, and draft a README, roadmap, source-backed research notes and proposed issues. Ideate's local generator works independently; research never runs or publishes by itself.

## Proposed CLI

```sh
ideate roll --seed 42 --kind game --platform desktop --language rust --dependency-budget minimal --count 5 --format json
ideate review --seed 42 --kind utility --format tui
ideate reroll --idea idea.json --field premise --lock platform,stack --format json
ideate backlog export --format markdown --output ideas.md
ideate brief --idea kept-idea.json --format markdown
```

One JSON document by default in JSON mode; explicit JSONL for a stream. Machine data only on stdout; explainable errors on stderr. No timestamps in the deterministic idea identity or result content. A seed, pack digest, generator version, constraints and choices reproduce the result; explicit seeds are canonical 64-bit values, represented as 16 hex digits in JSON.

### Design principles

- Surprise without nonsense: weighted sampling of original curated content plus deterministic compatibility checks. Contradictory locks return a reason, not an arbitrary fallback.
- Hard constraints first; soft preferences guide ranking. Show uncertainties and tradeoffs. A fit score is not a prediction of profitability, novelty, safety or product quality.
- Prefer pure-language or small-dependency implementations where sensible, not Rust at all costs. Do not claim a std-only native GUI or hardware stack without evidence.
- Local only. No telemetry, hidden history, provider calls, automatic package installation, generated code execution or publishing.
- Curated, versioned data packs and cited stack capabilities; users can inspect, extend and pin packs.
- Keyboard first, readable, undoable, reproducible. Every frontend operates on the same data structures.

The optional portable [Ideate skill](skills/ideate/SKILL.md) has a documented adapter plan: Antigravity `/ideate`, Pi `/skill:ideate`, Claude Code `/ideate` and Codex `$ideate`. These are documented invocation conventions, not integration test results. Local models are a first-class optional path; a selected idea can become a project brief and, separately when requested, an actual build. No paid fallback.

Read [architecture](docs/architecture.md), [roadmap](ROADMAP.md), [research](docs/research.md), [idea schema](schema/idea-v0.json), [optional harness workflow](docs/harness-workflow.md), and [harness adapters](docs/harness-adapters.md).

Apache-2.0. Design contributions welcome. No CI workflows are enabled at bootstrap.
