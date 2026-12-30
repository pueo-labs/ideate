# Research notes

Ideate pairs original pitches with implementation routes that have explicit constraints and test plans. Evidence varies from published capabilities to local experiments. See [validation](validation.md) for the distinction.

## Research library

- [From a pair to a pitch](research/ingredients.md) covers the expanded deck, filter logic and two readings of running and gators.

- [Would someone switch?](research/idea-lab.md) explains the operator review, what the team remembers and how to test its judgment.
- [How to keep an idea intact](research/workshop-engineering.md) maps prompting, context, retries, harnesses and workflow graphs to the workshop.

- [What makes an idea generator good](research/generators.md) is the research behind the current deck, and what we got wrong first.
- [How the workshop finds a good idea](research/workshop.md) shows why the old judge picked by position, and what replaced it.
- [What great writers' rooms do](research/writers-rooms.md) compares The Simpsons, South Park and studies of groups with our workshop, and says what we tried.
- [100-draw editorial review](research/quality.md) covers offline revisions, local model critique and an image trial.

- [Creative teams](research/creativity.md) compares independent work, critique and prototyping. It includes a 20-minute session and a proposed study of which ideas still matter two days later.
- [Culture and perspectives](research/perspectives.md) explores historical and online humor, including a third direction for a familiar choice.
- [The catalog](research/catalog.md) covers platform and language recommendations, constraints, evidence aging, diversity and quality control.
- [Tried build routes](research/routes.md) lists which stacks were really built or run, and which were not.
- [Legacy hardware](research/legacy.md) includes a C64 build experiment and current mobile checks.
- [Native Rust](research/native.md) reports measured dependency counts and theme design.
- [Languages](research/languages.md) separates interface language, translation, script and culture.
- [Agent integration](research/integrations.md) compares six hosts and local model routes. [Current model suggestions](models.md) cover smaller machines through Qwen4.

## Existing approaches worth studying
- [Artbohr's game idea generator](https://github.com/artbohr/game-idea-generator) combines genres and tags for unusual pairs. The insight is that curated recombination can trigger creative ideas without inference. Its own description acknowledges some combinations make little sense; Ideate adds capability checks, constraints, explanations and variations.
- [StoryGame](https://github.com/gplord/StoryGame) uses configurable prompts spanning themes, mechanisms, settings and constraints as a group creativity activity. Ideate can offer a similar prompt-card rhythm but focuses on software ideas with realistic implementation paths and a local reusable backlog.
- [Genfoc](https://github.com/camdez/genfoc) emphasizes inspiration rather than a turnkey finished design. Keep that distinction: generated proposals are hypotheses, not proof of quality.
- [Spandrel](https://github.com/gordonbrander/spandrel), a compact Tracery-style implementation, demonstrates how a grammar and seed can generate deterministic text. Use this pattern for original templates; create an independent Rust implementation and do not copy third-party catalog data.
- [RPG generator MCP example](https://github.com/guyroyse/rpg-generator-mcp-server) shows random-table generation exposed to an agent. The valuable lesson is to offer a reproducible tool the harness can call rather than force a model to invent every field.

None of these is assumed obsolete or directly adopted. No comparative benchmark or dependency audit has been done. The proposed difference is the combined product/stack validity model, deterministic replay, rapid local candidate triage and optional evidence-backed expansion.

## Technical reference points
- [Rust standard library](https://doc.rust-lang.org/std/) and [Cargo features](https://doc.rust-lang.org/cargo/reference/features.html): keep the baseline binary lightweight; isolate optional GUI and integration dependencies. Validate the exact target toolchain and test without network.
- [egui/eframe](https://github.com/emilk/egui/blob/main/crates/eframe/README.md) documents native desktop targets. Candidate, not selected dependency; compare package sizes, startup, accessibility and Linux system prerequisites. A native app may need platform libraries; "Rust-only" and "zero dependencies" are different claims.
- [Ratatui](https://ratatui.rs/) is a candidate for polished interactive TUI. Compare against a simpler single-backend implementation; verify terminal cleanup, key handling, accessibility and dependency tree before adopting.
- [MCP specification 2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28) and [tool schema](https://modelcontextprotocol.io/specification/2026-07-28/server/tools) define structured results and explicit protocol metadata. Qualify stdio interoperability with at least two compatible clients before claiming support. The optional integration need not add network behavior to the core.
- [JSON Schema 2020-12 specification](https://json-schema.org/draft/2020-12/json-schema-core.html): typed, versioned interchange and fixtures; only validated schema revisions should be consumed by downstream automation.

## Research backlog
1. Systematically catalog capabilities and known compatibility across languages, platforms, game engines, GUIs and data tools with version-specific primary sources; use soft preferences until suitability is measured. Review costs/rights by pack update, rather than assuming that ecosystems never change.
2. Compare uniform random, weighted conditional sampling, bounded constraint propagation, weighted search and diversity filtering with the same objective test data; look for bias, dead ends, repetition and runtime. Fixed corpus and known-answer replay, not marketing metrics.
3. Test whether a rapid review deck actually helps people retain more actionable ideas than an unconstrained prompt generator. Measure time-to-ten-keeps, revisits, reasons for culls and later ability to build the first validated slice. Keep history local and optional.
4. Compare generated briefs with source-backed harness expansion and independent review. Assess practical scope, distinct value proposition, falsifiable acceptance criteria, platform constraints, dependency/rights/cost fit and path from first slice to a real release. Do not score based on the verbosity of an agent's prose.
