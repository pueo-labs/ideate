# Roadmap

A small validated engine first, then progressively richer interfaces. Everything here is planned unless an implementation and reproducible tests land.

## 0. Define the product and data contract
- Stable idea schema, catalog pack schema, taxonomy (genre, format, audience, problem, mechanism, platform, language, stack, size, build/test constraints), constraints and source notes.
- Original curated starter catalogs: native desktop and terminal tools, local-first services, creative workbenches, games (2D, 3D, puzzle, simulation, adventure), embedded or retro only where a valid toolchain fits.
- Define distinction between hard validity (must fit) and optional preference (weighted choice). Preserve explanatory rejection reasons and provenance. Initial choices should not simply shuffle popular buzzwords.

## 1. Reliable headless Rust engine and CLI
- std-only core unless evidence warrants a small audited crate; exact dependency budget and MSRV recorded. Define stable seeded PRNG algorithm and canonical input ordering; unbiased bounded sampling; no external randomness for replay.
- Bounded search/backtracking, deterministic candidate ranking and variety; stable structured output with complete constraints, catalog digest/version, seed and selection/reroll history; no hidden model.
- Roll a single card or batch. Filter and lock fields; reroll field or subset; distinguish changed dependent fields and unsatisfiable locks. Replay exact results, not just similar ideas.
- Known-answer reproducibility tests across OS/arch, fixed 10,000-seed corpus with zero invariant violations, time/budget bound on pathological catalogs; quantify variety and rejection/exhaustion, not a false promise of originality.
- Standard text and JSON/JSONL outputs and precise exit semantics. CLI scriptability before UI.

## 2. Review deck, decisions and local backlog
- A fast keyboard-centered review loop. Keep, cull, defer, reroll, lock/unlock, explain, undo, search and bookmark. No forced feedback or annotation.
- Test gathering ten retained ideas with meaningful variety in a five-minute session; decisions reversible and recorded with deterministic seed, filters, lock/reroll events and catalog version. Atomic local writes; re-open interrupted queue with no dropped state.
- Export selected/all kept ideas as JSON or Markdown and portable brief. Import/replay version-pinned backlog. Data stays local. No automatic GitHub issue, repo or project creation.

## 3. TUI and desktop apps
- Same engine and review event model, no frontend-specific RNG. Full-screen TUI with terminal restoration after failures, resilient resize, accessibility and noninteractive fallback. Evaluate minimal single backend first.
- Native Windows/macOS/Linux app with accessible cards, visual chips and lock states, keyboard shortcuts, history and backlog; compare pure-Rust egui/eframe or another lightweight native approach with measured dependency footprint, packaging and accessibility. No Electron or required webview.
- Test Windows x64, macOS ARM64/x64 where supported, Linux x64/ARM64 where available. Exact installed commands, feature gates and releases only after actual verification. Do not use public untrusted PRs on private self-hosted runners; no CI until an owner-approved isolated route.

## 4. Harness integration
- Explicit local skill/plugin using the CLI and JSON schema, optional read-only MCP stdio tool adapter, bounded structured arguments and outputs; same deterministic core and validation.
- Optional harness can generate additional candidates tailored to supplied interests, approved constraints and voluntarily provided context. Mark as harness proposals, not seeded algorithm output. Validate every proposed stack and idea against the same filters.
- When asked, research current authoritative sources, verify real stack capabilities, ask only consequential alignment questions, and draft local README, roadmap, issue-ready acceptance criteria, architecture and research. Research is optional and separately identified; stale/unsupported facts remain unknown.
- High-quality idea test: meaningful user problem or delightful experience, distinct value hypothesis, practical platform and build path, credible verified first slice, dependency/cost/rights limits, and actual product outcome. Not just a mockup, fake feature list or generated landing page.
- Never execute generated text, install dependencies, create repos, publish research or write external issues on behalf of a user without explicit authority.

## 5. Polish and contribution
- Curated packs, pack validator/migration, community contributions, documented source/license provenance and adversarial malformed input testing.
- Local benchmark: generation latency on small and large packs, deterministic replay, native startup and memory, review throughput; report inputs and hardware.
- Release quality gates: actual installed app and offline tests on supported systems, SBOM/dependency review, verified version/cross-platform artifacts. No paid provider, hosted runtime or unapproved runner exposure.
