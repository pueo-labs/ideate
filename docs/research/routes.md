# Which build routes have been tried

[Research index](../research.md) | [How stacks are recommended](catalog.md) | [Retro machines](legacy.md) | [Roadmap](../../ROADMAP.md)

Each card comes with a build route: a language, tools and the platforms they reach. The routes were written from documentation. The first trials on 2026-12-25 used small fixtures on one Windows computer. Each result applies only to the listed version and target. A catalog recommendation alone establishes no build, runtime or store acceptance.

## Ran

| Route | What happened |
| --- | --- |
| `godot-4-gdscript` | Godot 4.8 exported one scene for Windows, Linux, macOS and the web. It ran on Windows and in Edge. Ubuntu 20.04 refused it, because the export needs glibc 2.34. The macOS one was not opened. |
| `phaser` 4.3.0 | Opened its canvas in Edge |
| `pixijs` 8.24.0, `playcanvas` 2.25.0, `babylonjs` 9.40.0 | Started in Edge without an error. The picture was not looked at. |
| `ink-web` 2.4.1 | Compiled a story and offered a choice, in Node |
| `blazor-wasm` .NET 10 | The published page opened in Edge |
| `go-cli` 1.27.5 | [Windows and Linux under WSL2](#go-cli-stream-checks) passed. The earlier macOS export has no runtime result here. |
| `go-http` 1.27.5 | Answered a request on Windows. The Linux build was not run. |
| `pygame` 2.6.1 | Drew into a surface with no window |

## Built, not run

| Route | Version | Built for |
| --- | --- | --- |
| `avalonia-dotnet` | 12.2.2 | Windows, macOS, Linux |
| `monogame` | 3.8.6.1 | Windows |
| `windows-wpf` | .NET 10 | Windows |
| `rust-std-cli` | 1.99.1 | Windows |
| `rust-crossterm` | 0.29.0 | Windows |
| `rust-ratatui-crossterm` | 0.30.2 | Windows |
| `rust-tokio-axum` | 0.8.9 | Windows |
| `rust-egui-eframe` | 0.38.1 | Windows |
| `rust-iced` | 0.14.0 | Windows, web |
| `rust-slint` | 1.19.1 | Windows |
| `rust-macroquad` | 0.4.16 | Windows, web |
| `rust-miniquad` | 0.4.11 | Windows, web |
| `rust-ggez` | 0.10.0 | Windows |
| `rust-pixels-winit` | 0.17.2 | Windows |
| `rust-cpal` | 0.18.2 | Windows, web |
| `rust-wgpu` | 31.0.1 | Windows, web |
| `rust-windows-rs` | 0.101.0 | Windows |
| `rust-yew-trunk` | 0.23.0 | Web |
| `rust-bevy` | 0.20.1 | Windows, web |
| `rust-bevy-rapier` | 0.37.0 with Bevy 0.20.1 | Windows |
| `rust-fyrox` | 1.0.1 | Windows, web |
| `rust-rp2040-hal` | 0.12.0 | RP2040 |
| `rust-embassy-rp` | 0.10.0 | RP2040 |
| `rust-esp-hal` | 1.3.0 | ESP32-C3 |
| `rust-android-ndk` | 0.9.0 | Android. Code checked only, no app was packaged |

Web here means the WebAssembly file was produced. No page was made for it. The chip programs blink a light and have not been put on a board.

## Go CLI stream checks

On 2026-12-29 the [fixture](../../tests/target_budget.rs) used the [Go 1.27.5 toolchain](https://github.com/golang/go/blob/go1.27.5/src/cmd/go/internal/help/helpdoc.go) with cgo disabled, the local compiler and the module proxy off. For the Linux run, set `$env:IDEATE_TEST_WSL="Ubuntu"` in PowerShell using the name of an existing WSL distribution. Without it the Linux check stops at the ELF header. Reproduce on Windows x86_64 with `cargo test --offline --locked --test target_budget go_cli_native -- --ignored --nocapture`.

- Windows amd64 produced a 2,510,848-byte PE executable. The word café followed by a newline returned 5, empty input returned 0, and both exited successfully with empty stderr. Invalid UTF-8 (one byte FF) returned exit code 2, empty stdout and an invalid input diagnostic on stderr.
- Linux amd64 produced a 2,355,202-byte ELF executable. Ubuntu under WSL2 (Linux 6.18.58.1 x86_64) matched all three Windows outputs, diagnostics and exit codes. A standalone Linux host remains untested.

Sizes describe this fixture and compiler. They are not application size budgets. [Go target requirements](https://go.dev/wiki/MinimumRequirements) and dependencies that use cgo need separate checks.

## Not tried

Swift, Kotlin, Java, Dart, C++, Unity, Unreal, Lua, Haxe and Fortran routes, consoles, cloud services and anything running on a phone. Their tools are not installed on that computer. The nine cc65 routes for retro machines were linked, and three of those were [played in an emulator](legacy.md).

## Versioned evidence sidecar and offline trade-offs

The machine-readable summary of these trials lives in [`catalog/route-evidence.json`](../../catalog/route-evidence.json) (`route-evidence-1`), kept separate from the route catalog so historical card digests and receipts stay unchanged. Routes without a recorded trial resolve to `documented_only`, and physical hardware and store acceptance remain empty until actually tested.

Run `ideate routes` with `--priority` to separate hard constraint exclusions from qualitative trade-offs across feasible stacks, or call the read-only MCP `ideate_routes` tool with the same `priority` argument:

```sh
ideate routes --kind tool --family data --platform windows,macos,linux --priority minimal-setup,offline,footprint,evidence
ideate routes --kind game --family spatial --platform c64 --priority auto --format json
```

Supported priorities are `auto`, `minimal-setup`, `reach`, `budget`, `accessibility`, `maintenance`, `offline`, `footprint`, and `evidence`. Handoffs also attach recorded evidence status, evidence gaps, and trade-offs when comparing a candidate route with a compatible alternative.

