# Which build routes have been tried

[Research index](../research.md) | [How stacks are recommended](catalog.md) | [Retro machines](legacy.md) | [Roadmap](../../ROADMAP.md)

Each card comes with a build route: a language, tools and the platforms they reach. The routes were written from documentation. On 2026-12-25 one tiny program per route was built with the newest releases on one Windows computer. That shows the tools still install, fit together and reach the platform. It says nothing about store approval, speed or a finished game.

## Ran

| Route | What happened |
| --- | --- |
| `godot-4-gdscript` | Godot 4.8 exported one scene for Windows, Linux, macOS and the web. It ran on Windows and in Edge. Ubuntu 20.04 refused it, because the export needs glibc 2.34. The macOS one was not opened. |
| `phaser` 4.3.0 | Opened its canvas in Edge |
| `pixijs` 8.24.0, `playcanvas` 2.25.0, `babylonjs` 9.40.0 | Started in Edge without an error. The picture was not looked at. |
| `ink-web` 2.4.1 | Compiled a story and offered a choice, in Node |
| `blazor-wasm` .NET 10 | The published page opened in Edge |
| `go-http` 1.27.5 | Answered a request on Windows. The Linux build was not run. |
| `pygame` 2.6.1 | Drew into a surface with no window |

## Built, not run

| Route | Version | Built for |
| --- | --- | --- |
| `go-cli` | 1.27.5 | Windows, macOS, Linux |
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

## Not tried

Swift, Kotlin, Java, Dart, C++, Unity, Unreal, Lua, Haxe and Fortran routes, consoles, cloud services and anything running on a phone. Their tools are not installed on that computer. The nine cc65 routes for retro machines were linked, and three of those were [played in an emulator](legacy.md).
