# Offline catalog

Reviewed December 23, 2026. Built into the binary with no runtime lookup.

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
| [mixes](mixes) | 10 | Each family supplies compatible scenes, mechanics, rules and acceptance checks |
| [encounters.json](encounters.json) | 10 | Additional rules and paired tests in five families. Earlier receipts retain the original rule counts. |
| [products.json](products.json) | 136 | Full experiences for 100 authored ideas and 36 mechanics |
| [complex.txt](complex.txt) | 48 | Editorial scope groups. All other seed ideas are Quick. These are relative estimates, not build durations. |
| [legacy.json](legacy.json) | 4 | Classic machines and fixed-form source |

Use `ideate routes --platform ios,android --kind game --language rust --format json` to see documented routes. Catalog rows can describe components. The [engine](../src/engine.rs) checks pitch compatibility before any roll and excludes shared cores that lack a full host. Languages and stacks are alternatives. Platform and capability lists require every entry. Treat target names as specific catalog identifiers. A web browser target does not imply an installable iOS export.

**Evidence level is documented.** The requirements and limits describe work a builder must do. Only explicit [validation records](../docs/validation.md) establish an executed check. Extending a catalog requires rebuilding. The card digest pins the full ordered snapshot. Unknown combinations fail instead of borrowing features from a different route.

## Contribution review

1. Write the first real interaction and test before choosing a stack. Give the concept a unique stable ID, family and tone. A variation must change the decision and have its own test. Give it only the specific pitch IDs it fits.
2. Cite the platform owner or project for each new capability. Check export tooling, target restrictions, licenses, costs and hardware. Add a counterexample, the build prerequisite and a target test. Check the exact version again before starting a real project.
3. Add the smallest eligible family rule. Test an impossible neighbor such as C# with Godot 4 web export or a spatial game on a C64. Distinguish a documented route from one compiled and run on hardware.
4. Run the [verification suite](../docs/validation.md), inspect seeded distributions and manually review real outputs. Keep older snapshots available for replay. See [catalog evidence and gaps](../docs/research/catalog.md).

## Replay and review

The history/0.1.0 and history/0.1.1 directories freeze previous writing packs for old receipts. These packs share the five unchanged route files. Preserve those files too before changing their content. The original digest seeds the shuffle. The active digest identifies the exact edition of a card. See the [review method](../docs/research/quality.md).
