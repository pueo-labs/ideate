# Architecture

[Overview](../README.md) | [Catalog](../catalog/README.md) | [Validation](validation.md)

## Execution boundaries

The library and both binaries share one generator and local state model. All application source is Rust. The headless build has three direct crates for serialization and digesting. Optional terminal, native graphics and loopback model dependencies are feature gated. Native means an OS window with directly rendered widgets. No web wrapper. [Dependency research](research/native.md)

| Source | Responsibility |
| --- | --- |
| [engine.rs](../src/engine.rs) | Embedded packs, hard eligibility, seeded deck, card rendering and exact replay |
| [session.rs](../src/session.rs) | Collection, cursor, ten undo records, storage lock and revision |
| [batch.rs](../src/batch.rs) | Immutable chunks, integrity checks, distinct ideas and diversity ranking |
| [cli.rs](../src/cli.rs) | Parsing, formats, export, optional local project setup |
| [tui.rs](../src/tui.rs) and [desktop.rs](../src/bin/desktop.rs) | Keyboard and native rendering over the same session |
| [agent.rs](../src/agent.rs) | Read-only MCP over stdin/stdout with bounded JSON frames |
| [seed.rs](../src/engine/seed.rs) | The current deck. Pairs concepts from distant worlds, tracks recent uses and favors less frequent world combinations |
| [mash.rs](../src/engine/mash.rs) | Edition 2. Still decides which kinds of project suit a filter |
| [weave.rs](../src/engine/weave.rs) | An older deck, kept so saved cards still open |
| [connect.rs](../src/connect.rs) | Finds or starts a local model server and picks a model |
| [audit.rs](../src/audit.rs) | Measures repeats and broken sentences over long sessions |
| [fidelity.rs](../src/fidelity.rs) | Checks model notes against the card they were written for |
| [pantry.rs](../src/pantry.rs) | The shelf of finished ideas, as plain files in the previews folder |
| [studio.rs](../src/studio.rs) | Downloads, checks, starts and stops the image program |
| [projects.rs](../src/projects.rs) | Exports notes and records the card in the Hall of Fame |
| [local_panel.rs](../src/bin/desktop/local_panel.rs) | Decides which one job the models do next |
| [local.rs](../src/local.rs) | Opt-in loopback assistance, optional HTTPS reads of catalog sources and local image requests |
| [combine.rs](../src/local/combine.rs) | Maps ingredients to actions and separates the writer’s rationale from the ballot |
| [exchange.rs](../src/local/exchange.rs) | Runs up to four independent proposal threads, rotates critics and keeps earlier versions eligible |
| [contributions.rs](../src/local/contributions.rs) | Looks for evidence of each ingredient in the actual experience |
| [inputs.rs](../src/local/inputs.rs) and [adoption.rs](../src/local/adoption.rs) | Check service inputs, authority, costs and alternatives |

## Replay contract

Use the [actual card schema](../schema/card-v1.json). The [original idea draft](../schema/idea-v0.json) describes a different proposed envelope and is retained for design history. Do not send a card to a draft-v0 validator. The engine version and catalog digest identify the saved deal. Earlier supported editions can reopen saved cards. A bare seed can produce a different draw when the catalog changes.

The engine hashes the ordered embedded JSON files after normalizing line endings and trimming trailing whitespace. It derives a 64-bit stream key from the seed, serialized filter, catalog digest and engine version. Receipts store the input seed as 16 lowercase hexadecimal digits. CLI input is decimal. Filter ordering matters. SplitMix64 uses wrapping arithmetic with rejection sampling for bounded draws. This is for replay and has no security purpose.

The candidate pool joins eligible pitches and routes before sampling. The current [deal planner](../src/engine/deal.rs) counts each eligible pitch once regardless of its route count. It reserves retro slots, fills tone quotas and tries 100 swaps between groups of ten. Only same-tone swaps that reduce repeated families survive. After dealing, [composition](../src/engine/mix.rs) selects a compatible scene, action and additional rule. A separate die controls optional twists. Project scope selects editorial groups. Preferences can redraw a starting value once without overriding constraints. Each ten-card block has a shuffled tone schedule and starting field schedule. A soft slot favors a legacy route, and the engine avoids immediate family repeats when possible. Within each slot, it selects a starting value from sorted viable values, then a compatible pair. A constraint start selects an applicable variation. Other starts can keep the base pitch. Requirements always outrank variety. A very narrow profile can cycle after exhausting distinct concepts.

Random access replays at most one ten-card block. Rarity uses a separate stream. The hunt checks that stream first and constructs a complete card only for a hit. Reopening an existing card cannot change the result. Exact replay compares the entire card. Edited receipts fail validation. The digest is an identity aid, not a trust signature.

## Local state and side effects

New profiles use Documents/Ideate under the user home. Existing .ideate directories take priority. IDEATE_HOME overrides both. Use that override for a redirected Documents folder or a local-only location. Projects stores validated card receipts without absolute repository paths. A decision prepares a new snapshot, acquires a file lock, checks the previous revision, syncs a temporary file and renames it before committing the in-memory change. A competing writer gets a conflict. Invalid JSON is preserved and reported. The snapshot limit is 64 MiB. Collection > Backups and the CLI export a portable JSON array of likes. Import replays all receipts before committing, skips existing IDs and records a single undo decision. Project history, settings, previews and the active deck stay separate. This does not synchronize concurrent edits across devices.

Raw batch files are separate from Collection. [Batch format](models.md) uses checksummed chunks and hard links for no-overwrite publication. The UI reads the selected card and optional preview. Model results remain separate and unverified. Never execute card contents. Only explicit CLI `init` runs Git, and only for a new local folder. A skill, uploaded content or an MCP call cannot itself authorize remote writes, installations or spend.

Exit 0 means success, 3 means no compatible route, and 2 covers other CLI errors. A hunt reaching its budget is a successful query with a limit reason. The MCP server has no build, publish, model or write tool.
