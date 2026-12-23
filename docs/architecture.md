# Architecture and contracts

Ideate is a generator and decision tool, not an automatic project publisher.

## Boundaries

| Layer | Owns | Must not own |
|---|---|---|
| core | catalog, seeded sampling, constraints, validation, neutral idea cards | UI, HTTP, file I/O, model calls |
| CLI | argument parsing, stdin/stdout, batch, local storage adapter | alternate RNG, silent prompting |
| review | card states, append-only decision event model, undo, export | remote storage, edits to deterministic receipts |
| TUI/desktop | rendering, actions, accessibility and local session | alternate constraint interpretation |
| MCP/skill | validated local requests, schema-conforming results | model selection, arbitrary command execution, publication |
| optional harness | research, tailored proposals, expansion drafts | impersonating deterministic core, implied approval |

## Canonical data

A catalog consists of immutable packs with stable IDs and a content digest. Entries include selection dimensions, compatible platforms, capability predicates, required/forbidden relationships, dependency and cost notes, scope indicators, origin/source links, and evidence review dates. Starter content is original; outside data is only included with clear rights and provenance. Popular tags can inspire a taxonomy, but do not scrape/copy commercial catalogs.

Each idea has a stable contract version, engine version, pack IDs/digests, 64-bit seed (fixed-width lowercase hex string), roll index, original constraints, locked fields, selected IDs and readable content, compatibility checks, score breakdown, rationale and unresolved questions. JSON key order and candidate order are explicit for stable canonical bytes; user-facing labels are separate from IDs. Decision timestamps belong to local session events only, not deterministic generation.

Origin distinguishes `programmatic` and `harness_proposal`. Harness-generated text is not claimed to replay from a PRNG seed. Ideas expanded by a harness retain the original deterministic seed/lineage and attach external research separately, with a digest and source/date record. Missing data is unknown, not fabricated.

## Generation flow

1. Normalize and validate inputs; reject malformed IDs, contradictory constraints, excessive size or unsupported versions before attempting a roll.
2. Determine a canonical sorted candidate set from the pinned pack manifests.
3. Use a fixed documented PRNG for reproducibility (initial candidate SplitMix64 with specified wrapping 64-bit arithmetic, known-answer test vectors and unbiased bounded selection via rejection sampling; not security randomness).
4. Choose compatible attributes with weighted sampling, forward checking and bounded backtracking. Never silently loosen a hard constraint. Keep candidate evolution and deterministic tie-breakers independent of map/hash iteration, OS and architecture.
5. Validate the final card against all hard rules, annotate soft-fit suggestions and unknown evidence. Emit multiple diverse results when requested; if exhaustion, return partial results plus explicit exhaustion metadata, not duplicate padding.
6. Render readable prose using original templates. Scoring is deterministic and explainable, not AI-generated: fit, feasibility, dependency budget, novelty-of-combination and validation path are heuristic dimensions. A high score is not a claim that an idea is unprecedented, safe, monetizable or commercially viable.

### Representative rules

- Native desktop Windows/macOS/Linux: ensure every required product capability has a documented platform backend. Pure Rust std-only CLI/TUI-line-mode is plausible; a graphical desktop app needs OS bindings or an audited GUI backend. No implicit browser runtime.
- Offline-only: reject hosted services, required account, mandatory internet inference or remote databases. Optional local network may be an explicit feature.
- Rust preferred/minimal dependencies: rank std-only first when plausible. If the platform requires a native API, hardware SDK or GUI crate, show that cost; retain a non-Rust recommendation only if the user permits it and it serves the product.
- Games: enforce camera/interaction and engine-platform compatibility; multiplayer infrastructure and high-fidelity art imply scope costs, not automatically weekend-size. Embedded/retro needs explicit compiler/architecture compatibility and rights-cleared assets.
- Cost and rights are hard bounds when requested. No assumed paid API, license grant, available hardware, or production feasibility. Distinguish known compatibility from needs research.

## Locks, rerolls and queue

Each card has original seed, roll index and opaque deterministic ID. Lock exact selected IDs. A reroll gets a deterministic substream/event index for the field; retain locks and unchanged independent fields, recompute only affected dependencies, present the diff and explain every changed field. Incompatible locks produce a structured constraint conflict without consuming the accepted state. A valid alternative for a field need not exist. Reroll never discards kept cards.

The review state machine is a pure reducer: queued -> kept/cull/deferred; undo restores the previous state, replay applies explicit events. Keep a local versioned event log with monotonically increasing sequence, card ID, requested action, filters, locks, reroll delta, before/after decision and optional notes. Persist with temp-and-rename/recovery, validate checksum/version and preserve prior valid snapshot. Export stable JSON and human-readable Markdown; never store or import arbitrary executable code. User may clear/delete history. No tracking or remote sync.

## CLI contract

Proposed verbs: `roll`, `reroll`, `validate`, `review`, `backlog list/export/import`, `brief`, `packs list/validate`. Explicit flags for format and seed, no unexpected prompts in pipelines. Stdout is text result, one JSON object, or explicit JSONL records. Stderr diagnostics; exit 0 success, 2 invalid usage/input, 3 unsatisfiable, 4 bounded exhaustion/partial generation, 5 local IO/schema error. Fixture tests verify stdout cleanliness and replay across platforms.

## Native interfaces

TUI and desktop share review reducer and core. Suggested keys: Enter/ K keep, X cull, D defer, R reroll, L lock selected attribute, U undo, E explain, B backlog, / search, ? help, Q quit; allow remapping and accessible alternatives. Keep controls visible; require confirmation for clearing a backlog, never make a keep/cull mistaken key irreversible.

Candidate implementation: Rust workspace with dependency-free core and CLI first. Separate optional features or crates for terminal raw mode and native rendering; compare measured headless dependency counts with platform builds. Small serialization dependencies are acceptable if they improve robustness vs hand-rolled JSON, but explicitly qualify before adoption. Do not write ad hoc unsafe TUI/GUI platform code merely to claim zero deps. The optional GUI may use a Rust native toolkit (e.g. egui/eframe) but must prove accessibility and dependency/platform cost.

## Validation and privacy

Bound input bytes, count, depth, rule search, string length and output size. Data packs read as data, never scripts; ignore instruction-like labels. No secret scanning or access to personal source repositories by default. Optional harness receives explicit context only and outputs a proposal under the same constraints. Native and MCP entry points must not create remote resources or execute builds. Keep all caller decisions local unless the user explicitly requests export or publication.
