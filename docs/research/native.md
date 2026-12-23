# Native Rust feasibility and appearance

[Overview](../../README.md) | [Research index](../research.md) | [Architecture](../architecture.md)

## Engineering recommendation

Yes, plan on Rust for all Ideate application code. Isolate the core, CLI, TUI and native application in separate Cargo packages. Prefer std for generation and use audited serialization for complex untrusted manifests. A native window still relies on OS libraries, drivers and a graphics backend. [egui](https://github.com/emilk/egui) draws its own widgets. This gives a consistent palette across platforms, with more accessibility and platform-behavior testing than a system widget might need. No WebView or browser runtime.

Start with a simple [Crossterm](https://docs.rs/crossterm/0.29.0/crossterm/) two-view prototype. Compare Ratatui if focus, scrolling, resize or Unicode layout leads to maintaining a widget toolkit. Prototype [eframe](https://docs.rs/eframe/0.38.1/eframe/) with one renderer per build. Keep accessibility and font support in the comparison. Require clean keyboard navigation, text input and recovery before choosing the smaller graph.

## Dependency experiment, 2026-12-23

On Windows with Cargo 1.99.1, I resolved a disposable package with the optional dependencies below. Counts are distinct external package and version pairs in the normal and build graph, including direct dependencies. Each column is a separate target resolution. No target binary was compiled or run.

| Enabled feature | Windows x64 MSVC | macOS ARM64 | Linux x64 GNU |
| --- | ---: | ---: | ---: |
| crossterm | 13 | 18 | 19 |
| ratatui | 57 | 62 | 63 |
| gl | 125 | 128 | 214 |
| gpu | 154 | 149 | 235 |

The terminal widget layer adds 44 packages in this configuration. The OpenGL route resolves 21 to 29 fewer than wgpu. These differences say nothing by themselves about build time, FPS, binary size or platform reliability. Neither desktop graph belongs in a headless distribution.

### Replication

Use an empty lib crate, edition 2024, no other dependencies. Keep one resolution for all runs.

```toml
[dependencies]
crossterm = { version = "=0.29.0", optional = true, default-features = false, features = ["events","windows"] }
ratatui = { version = "=0.30.2", optional = true, default-features = false, features = ["crossterm_0_29"] }
eframe = { version = "=0.38.1", optional = true, default-features = false, features = ["accesskit","default_fonts","system_fonts","wayland","x11"] }

[features]
gl = ["eframe/glow"]
gpu = ["eframe/wgpu"]
```

Run [cargo tree](https://doc.rust-lang.org/cargo/commands/cargo-tree.html) for each row and each of `x86_64-pc-windows-msvc`, `aarch64-apple-darwin`, `x86_64-unknown-linux-gnu`.

```sh
cargo tree -e normal,build --prefix none --format '{p}' --features gl --target x86_64-pc-windows-msvc
```

Strip trailing repeated-node markers ` (*)`, count unique lines and subtract the root. Direct versions were exact. Transitive versions may drift on fresh resolution. Archive the lockfile and full trees with future application benchmarks. Measure cold and warm startup, CPU at idle, peak memory, package size and input latency on named hardware. Include high DPI, remote desktops, missing adapters, both Linux display systems and actual screen-reader sessions.

## Appearance

[egui exposes System, Light and Dark](https://docs.rs/egui/latest/egui/enum.ThemePreference.html). Default to System. Test live transitions on each backend because [window theme reporting varies](https://docs.rs/winit/latest/winit/window/struct.Window.html). Use the last known mode or Light if unavailable. Preserve explicit overrides.

Borrow [Omarchy's shared palette approach](https://learn.omacom.io/2/the-omarchy-manual/92/making-your-own-theme). An Ideate theme is a local data file containing paired light and dark sets. Map canvas, surface, text, muted text, border, accent and focus to both UIs. Provide a neutral default, warm paper and ink, and cool graphite. Use a single quiet accent for focus or selection. Let the content and typography carry the rest.

- Show a live preview with a real card and Collection row. Reject malformed values, support reset, and load no theme scripts, fonts or URLs. This is inspiration, with no claim of Omarchy format compatibility.
- Target [4.5:1 for normal text](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum) and [3:1 for essential non-text indicators](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast). Test actual rendered states, zoom, high contrast, reduced motion, monochrome terminals and limited palettes. Preserve labels, keyboard focus and screen-reader names for every decision and shiny badge.
- Keep filters behind a shortcut. Discover leads with the pitch. Collection favors a dense searchable list. Neither theme nor UI changes a roll.
