# Build and validation record

[Overview](../README.md) | [Roadmap](../ROADMAP.md) | [Hosted runs](https://github.com/pueo-labs/ideate/actions/workflows/ci.yml)

## Reproduce

Install a Rust toolchain, Git and the platform linker. Windows uses the MSVC build tools, macOS uses Xcode command line tools and Linux needs the graphics and desktop libraries for the chosen backend. See the [CI build environment](../.github/workflows/ci.yml). Rust 1.99.1 is the reference toolchain for this preview. Package metadata declares 1.95, which has not been independently qualified.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --no-default-features
cargo test --locked --all-features
cargo llvm-cov --locked --all-features --summary-only --fail-under-lines 80
cargo build --locked --release --all-features
```

Coverage requires cargo-llvm-cov and the matching llvm-tools-preview component. The CI matrix tests Windows x64, macOS Intel and Apple Silicon, and Ubuntu 24.04 x64 and ARM64. Each packaging job builds native executables, computes SHA-256 files, installs to a temporary directory and runs a seeded CLI roll. Standard hosted runners have read-only repository permissions. Publishing is separate.

Windows CI sets `IDEATE_TEST_NATIVE_CLIPBOARD=1` to click Copy brief in Discover and Collection and compare the system clipboard with the full expected Markdown. This overwrites the runner clipboard. Local tests use a private buffer by default. macOS and Linux clipboard behavior still needs a native session check.

Version 0.1.1 preserves the 0.1.0 shuffle and reads its original catalog for old receipts and batches. Revised cards get new IDs. Tests cover an archived game seed 34 receipt, tampering, exported labels and 100 revised concepts. See the [editorial audit](research/quality.md).

## Current source checks

Windows local tests include 61 all-feature tests and 29 without default features. The desktop suite checks the rendered writer bounds against the clipping rectangle at five sizes from 420 by 380 to 1280 by 900. It exercises thumb actions, Copy brief, settings, persistent themes, writer loading, idle timing and proposal ownership. [Composition and local inference](research/quality.md) and [retro link checks](research/legacy.md) document separate experiments. The README screenshot comes from the native renderer with a deterministic session, macOS as the idea target and a Windows host.

## Platform preference check

The first draw of seeds 0 through 499 included 84 phone and 226 desktop draws among games, apps and tools. Of these, 62 covered both phone targets and 192 covered all three desktops. The test checks every selected target and language against the chosen route. A separate set of explicit filters confirms that pinned targets remain exact.

The engine first chooses a compatible idea and platform. With no platform filter it tries to expand an eligible target to its full group 90% of the time. If needed, it looks for a matching stack for that same idea among candidates that satisfy the starting field and filters. Otherwise the original target remains. Web, tablet, embedded and retro targets retain their own identities. These are catalog support checks, not completed exports.

## Evidence on Windows, December 23, 2026

- All-feature tests cover deterministic replay, filters, seed corpus, MCP frames, terminal events and restoration paths, GUI keyboard and pointer actions, themes, data integrity, concurrent writers, undo across restart, local Git initialization, interrupted batch recovery and local inference protocols. The generator test enumerated 5,783 pitch, route, target and language tuples. These are logical checks, not 5,783 working builds.
- The 10,000-seed corpus exercises five constrained profiles at index zero. Other fixtures test full ten-card blocks. The generator uses exact receipt validation, but catalog changes require the corresponding data and generator for historical replay.
- A real 1,000-attempt batch with seed 42 reached 89 distinct premises. A loopback Ollama run with cloud disabled and qwen2.5:14b returned two choices from eight finalists. An earlier ministral-3:8b attempt returned HTTP 500. Different models may fail or produce unhelpful answers. The local protocol tests use fixtures for model and PNG responses. The later editorial audit tested a local FLUX model through a temporary loopback endpoint. Remote providers remain unqualified.
- The [C64 experiment](research/legacy.md) produced a PRG and passed two simulator traces. Real C64 play, Amiga, classic Mac, phone exports and store submission remain open.
- The [screenshots](screenshots/discover.png) were captured from the Windows native app with eframe's screenshot feature using isolated local settings. Native macOS and Linux visual sessions, accessibility tools, packaging signatures and external harness qualification remain open.

## Known limits

Use the CLI for overnight batch creation and repository initialization. A first slice describes observable behavior to implement. Ideate itself does not create a finished product automatically. Filter coverage is finite and requirements outside the catalog still need research. UI strings and standard cards are English. Terminal layouts, accessibility and text shaping need hardware and language-specific review. Checksum files protect against corrupt downloads. They are not independent publisher signatures.
