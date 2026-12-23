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

Version 0.1.1 retains the 0.1.0 generator version in receipts. A regression test checks the earlier game seed 34 identity and the four labels in exported briefs. UI-only changes should preserve replay and saved cards.

## Evidence on Windows, December 23, 2026

- All-feature tests cover deterministic replay, filters, seed corpus, MCP frames, terminal events and restoration paths, GUI keyboard and pointer actions, themes, data integrity, concurrent writers, undo across restart, local Git initialization, interrupted batch recovery and local inference protocols. The generator test enumerated 5,783 pitch, route, target and language tuples. These are logical checks, not 5,783 working builds.
- The 10,000-seed corpus exercises five constrained profiles at index zero. Other fixtures test full ten-card blocks. The generator uses exact receipt validation, but catalog changes require the earlier executable and data to replay a historical card.
- A real 1,000-attempt batch with seed 42 reached 89 distinct premises. A loopback Ollama run with cloud disabled and qwen2.5:14b returned two choices from eight finalists. An earlier ministral-3:8b attempt returned HTTP 500. Different models may fail or produce unhelpful answers. The local protocol tests use fixtures for model and PNG responses. No live image generator or remote provider was qualified.
- The [C64 experiment](research/legacy.md) produced a PRG and passed two simulator traces. Real C64 play, Amiga, classic Mac, phone exports and store submission remain open.
- The [screenshots](screenshots/discover.png) were captured from the Windows native app with eframe's screenshot feature using isolated local settings. Native macOS and Linux visual sessions, accessibility tools, packaging signatures and external harness qualification remain open.

## Known limits

Use the CLI for overnight batch creation and repository initialization. A first slice describes observable behavior to implement. Ideate itself does not create a finished product automatically. Filter coverage is finite and requirements outside the catalog still need research. UI strings and standard cards are English. Terminal layouts, accessibility and text shaping need hardware and language-specific review. Checksum files protect against corrupt downloads. They are not independent publisher signatures.
