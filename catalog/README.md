# Offline catalog

Reviewed December 30, 2026. Built into the binary with no runtime lookup.

| File | Records | Scope |
| --- | ---: | --- |
| [ideas.json](ideas.json) | 100 | Human-readable premise, audience, value hypothesis, smallest usable behavior and acceptance test |
| [variations.json](variations.json) | 112 | 100 individual rules plus 12 shared constraints. All 161 eligible pairings have their own wording and test. |
| [consoles.json](consoles.json) | 1 | Optional Unity console exports under platform-holder approval, with a separate digest |
| [games.json](games.json) | 25 | Game engines, libraries and interactive fiction |
| [mobile.json](mobile.json) | 25 | Native and shared mobile stacks, device inputs and platform components |
| [rust.json](rust.json) | 25 | Rust UI, terminal, game, simulation, service and hardware routes |
| [platforms.json](platforms.json) | 16 | Desktop, CLI, web, self-hosted and managed services |
| [retro.json](retro.json) | 20 | Additional consoles, handhelds and computers for small homebrew games |
| [decks/5](decks/5) | 384 | 24 more worlds, bringing the total to 896 concepts in 60 worlds |
| [decks/4](decks/4) | 208 | 16 more worlds, bringing the total to 512 concepts in 36 worlds |
| [decks/3](decks/3) | 304 | The original 20 worlds, kept in order for replay |
| [decks/2](decks/2) | 5 | Now decides which kinds of project suit a filter. Its own cards still open. 211 forms, 228 themes, 320 rules, 50 limits and 56 questions about 14 core subjects |
| [decks/1](decks/1) | 10 | An older deck, kept so saved cards still open |
| [mixes](mixes) | 10 | An older deck, kept so saved cards still open |
| [encounters.json](encounters.json) | 10 | Additional rules and paired tests in five families. Earlier receipts retain the original rule counts. |
| [products.json](products.json) | 136 | Full experiences for 100 authored ideas and 36 mechanics |
| [complex.txt](complex.txt) | 48 | Editorial scope groups. All other seed ideas are Quick. These are relative estimates, not build durations. |
| [legacy.json](legacy.json) | 4 | Classic machines and fixed-form source |

Use `ideate routes --platform ios,android --kind game --language rust --format json` to see documented routes. Catalog rows can describe components. The [engine](../src/engine.rs) checks pitch compatibility before any roll and excludes shared cores that lack a full host. Languages and stacks are alternatives. Platform and capability lists require every entry. Treat target names as specific catalog identifiers. A web browser target does not imply an installable iOS export.

For a specific card, alternatives come from the same deck edition and must fit the same underlying idea, family, kind and every dealt target. For example, a spatial game needs a documented 3D route. A visual novel engine or a turn-based terminal cannot replace it just because all three run on Windows. A handoff compares only alternatives with a shared project capability. If a saved choice no longer fits or is unknown, the brief and desktop details explain why the original route is shown. The saved card, notes and references stay intact.

**Evidence level is documented.** The requirements and limits describe work a builder must do. [Some have been built](../docs/research/routes.md). Only that list, the versioned [route-evidence.json](route-evidence.json) sidecar and the [validation records](../docs/validation.md) establish an executed check. Use `ideate routes [filters] --priority auto` (or specific priorities such as `minimal-setup,offline,evidence`) to inspect hard exclusions, qualitative trade-offs and recorded evidence gaps offline. Extending a catalog requires rebuilding. The card digest pins the full ordered snapshot. Unknown combinations fail instead of borrowing features from a different route.

## Contribution review

1. Write the first real interaction and test before choosing a stack. Give the concept a unique stable ID, family and tone. A variation must change the decision and have its own test. Give it only the specific pitch IDs it fits.
2. Cite the platform owner or project for each new capability. Check export tooling, target restrictions, licenses, costs and hardware. Add a counterexample, the build prerequisite and a target test. Check the exact version again before starting a real project.
3. Add the smallest eligible family rule. Test an impossible neighbor such as C# with Godot 4 web export or a spatial game on a C64. Distinguish a documented route from one compiled and run on hardware.
4. Run the [verification suite](../docs/validation.md), inspect seeded distributions and manually review real outputs. Keep older snapshots available for replay. See [catalog evidence and gaps](../docs/research/catalog.md).

## How a card is put together

Take **Pickpockets × old photographs, a mobile app.**

1. The filters decide what can be built. A watch rules out a dance game, and Windows with productivity leaves planners, trackers and launchers. Each family gets only as many places in the deal as it has things that fit.
2. The place in the deal has a tone. Grounded takes two ordinary concepts, twisted takes one ordinary and one odd, and wild takes two odd ones.
3. The first concept is whichever has gone longest without being used. The second must come from a distant world. Edition 5 favors unused pairs, groups last-use positions into 32-draw intervals and favors less frequent world combinations within each interval. Unused ingredients have their own group.
4. Historical edition 5 may add a third concept, about one card in six on a d6. The new explicit dice catalog uses exactly two concepts; D6 adds nothing, D20 adds one typed constraint.

No model is involved, and the card adds no premise of its own. Working out what the concepts have to do with each other is the part worth doing yourself, or with the workshop.

Edition 5 offers 470 plain concepts and 426 odd ones. After excluding pairs from the same world or from neighboring worlds, 377,096 different pairs remain. This counts each pair once regardless of order, platform or third concept.

Try **memory palaces × canal locks**. One stores a list along a familiar walk. The other moves a roomful of water between levels. What could someone remember by raising or lowering a room?

## Writing for the deck

The engine reads [edition 3](decks/3/concepts.deck) followed by [edition 4](decks/4/concepts.deck) and [edition 5](decks/5/concepts.deck). Each line lists the world, plain or odd, the concept and a Wikipedia article to start from.

- A concept is **something you could talk about for ten minutes**. "Homing pigeons" has rules, history and people who care. "Blue" does not.
- Six words at most, and no story. "Dogs with jobs" leaves room. "A guard dog who hates his job" has already decided.
- **Plain** means most people have met it. **Odd** means they would ask you to say that again.
- Put it in the world it belongs to. Neighboring worlds that make obvious pairs are listed in [seed.rs](../src/engine/seed.rs) and never meet.
- Check that the article exists and is not a disambiguation page.

Run `ideate audit` after a change, then deal a hundred cards and **read them**. The audit finds repeats and broken sentences. It cannot tell you that a pair is dull.

A published edition never changes, because saved cards depend on it. Put later changes in a new numbered folder.

## Replay and review

Editions 3 through 5 use engine `0.1.5`. The catalog digest on a saved card or batch identifies the edition and route pack, including the separate console and Go desktop packs. No conversion is needed. Implicit deals still use edition 5. New explicit d6/d20 deals use engine `0.1.6` and a distinct dice catalog digest. For historical seeds use `Deck::edition_three(filter, seed)`, `Deck::edition_four(filter, seed)`, or `Deck::edition_five(filter, seed)` in Rust. Saved receipts continue selecting their recorded edition.

The history/0.1.0 and history/0.1.1 directories freeze previous writing packs for old receipts. These packs share the five unchanged route files. Preserve those files too before changing their content. The original digest seeds the shuffle. The active digest identifies the exact edition of a card. See the [review method](../docs/research/quality.md).

## Offline questions and Go desktop apps

Each concept has an action in the matching list for [edition 3](decks/3/angles.deck), [edition 4](decks/4/angles.deck) or [edition 5](decks/5/angles.deck). The question combines actions from the card in order or in reverse. This text lives outside the saved receipt, so refining a question leaves the original deal intact. The team can use the actions as inspiration or find another link in the underlying concepts.

Select both `--kind app --language go` or choose `--stack go-fyne` for the [Fyne desktop route](go-desktop.json). It has a separate catalog digest to keep existing decks reproducible. See the [Fyne prerequisites](https://docs.fyne.io/started/quick/) and [desktop packaging guide](https://docs.fyne.io/started/packaging/). This route describes a possible target for an idea. No example application was built.

### Experimental Blood terminal route

Select Blood explicitly with `--language blood` or `--stack blood-cli`. This documented, unqualified route is kept in a separate catalog digest so ordinary draws and archived receipts retain their previous route pool. It is considered only when the requested constraints actually match it; a mixed language filter remains an alternatives list. Only data-family terminal tools and grid-family turn-based terminal games are in scope; compatible mixed filters can still return other languages, but an arcade, spatial or narrative card never gets a Blood replacement option. Blood cannot share a console-specific catalog: if a filter also requests a console stack, platform or capability, the console policy applies and Blood is not listed or dealt. Make a separate Blood request; no combined edition. Catalog admission checks the route and explicit kind/family filters, not whether every topic, scope or category yields a compatible Blood pitch. The current pinned Blood v0.0.27 official documentation lists Linux x64/arm64, macOS 15+ Apple Silicon, and experimental Windows x64. No physical device or native Blood application has been tested by Ideate. The route explicitly records compiler prerequisites, known pre-alpha ownership limits, no backward compatibility, and unaudited cryptography/TLS. No installation, model or remote action occurs when rolling. A qualified target requires actual compile/test/run receipts; no GUI/mobile/console/cloud route is inferred.
