# Roadmap

[Overview](README.md) | [Validation record](docs/validation.md) | [Research](docs/research.md)

See the [latest binaries](https://github.com/pueo-labs/ideate/releases/latest) and [validation record](docs/validation.md). The table separates implemented work from remaining tests and improvements. Each issue stays open until its acceptance checks are met.

| Wave | Implemented | Next evidence or work |
| --- | --- | --- |
| 1. Offline engine [#1](https://github.com/pueo-labs/ideate/issues/1) | Seeded Rust CLI, typed filters, rotating starting fields, JSON, JSONL, replay and 10,000-seed test | Six cross-host golden receipts are in CI. Continue migration of older receipts and performance budgets |
| 1. Catalog [#3](https://github.com/pueo-labs/ideate/issues/3) | 116 routes, 100 core pitches, 112 transformations, target conditions and per-route tests | Review stale versions, component-only gaps, multi-role constraints, budgets, signed pack releases and actual target builds |
| 1. Creative quality [#7](https://github.com/pueo-labs/ideate/issues/7) | Mixed tones, original rules and [workshop study design](docs/research/creativity.md) | Compare enjoyment, diversity, intent after 48 hours and working prototypes |
| 2. Review [#4](https://github.com/pueo-labs/ideate/issues/4) | Discover presets, advanced filters, Collection, thumbs up, pass, Undo, search, variations, per-writer dice, favorites and exclusions, export and replay-checked likes import | Interrupted import and recovery testing on each supported OS, five-minute review task |
| 2. Rarity [#8](https://github.com/pueo-labs/ideate/issues/8) | Independent one-in-12,000 roll, bounded hunt, star mark, text badge and Collection filter | More original surprises, cancellation checkpoints, screen-reader tests and measure selection bias |
| 2. Target budgets [#10](https://github.com/pueo-labs/ideate/issues/10) | Modern preference, retro override, C64 simulation and PRG build | Run on target, qualify Amiga and 68K Mac, verify signed current mobile exports |
| 2. Overnight review [#11](https://github.com/pueo-labs/ideate/issues/11) | Resumable raw batches, ranking by setting and experience before platform, desktop review, optional local finalist critique | Compare with human choices, test image runtimes and resume interrupted inference |
| 3. Native app [#5](https://github.com/pueo-labs/ideate/issues/5) | Rust desktop using egui and OpenGL, keyboard TUI, shared state | Installed offline builds on Windows, macOS and Linux, startup, memory, packaging, signing and assistive tech |
| 3. Languages [#12](https://github.com/pueo-labs/ideate/issues/12) | English deck, international perspectives and locale hints for model output | Reviewed translation packs, shaping, bidirectional text, font and input tests, including constructed languages |
| 3. Appearance [#13](https://github.com/pueo-labs/ideate/issues/13) | Settings gear, System, Light, Dark, seven fixed themes, file import, responsive logo and reduced motion | Verify OS theme changes, palette persistence and contrast on supported machines |
| 4. Integrations [#6](https://github.com/pueo-labs/ideate/issues/6) | Portable skill and four read-only MCP tools | Verify Pi, Hermes, Codex, Antigravity, Claude Code and Grok Build independently. Package plugins only after host tests |
| 4. Local AI [#9](https://github.com/pueo-labs/ideate/issues/9) | Session and single-card modes, four local passes, source checks, writer perspectives and loopback mockups | Measure rule drift after the continuity pass. Check additional models, timeouts, quotas, rendering quality, resource use and blocked egress |
| 5. Real projects [#2](https://github.com/pueo-labs/ideate/issues/2) | Local Git initialization, brief, research plan and current-source skill | Build selected examples through user-visible behavior, tested packaging and separately authorized publishing |

## Next evidence for the current desktop build

1. The [four writers](docs/writers.md), d6 and d20, optional influence, Quick and Complex filters and 23 retro targets are implemented. Test first use on each host, including OS appearance changes and assistive technology.
2. The offline generator now combines compatible settings, interactions and rules across ten families. Review long sequences for repeated mechanics and awkward combinations. Compare prototype intent after 48 hours against the previous catalog.
3. Likes and Hall of Fame are separate. Check recovery after conflicting sync copies and test redirected Documents paths. Explicit IDEATE_HOME and older profiles retain priority.
4. Compare local design, engineering, product and continuity passes with a blind human review. Test additional runtimes and reference pages, handle uncertainty and compare the original with the revision. Later, explore a Writers' Room that combines perspectives.

## Later, native mobile [#14](https://github.com/pueo-labs/ideate/issues/14)

Explore a native Android and iOS edition of Ideate after the desktop review loop is stable. Share the Rust generator, support offline touch review and local export, and verify accessibility and receipt parity on physical phones. Generating ideas for phones already works independently of these planned interfaces.

## Later, YOLO mode

An optional autonomous run requires local AI and a configured build agent. Generate 1,000 candidates with the offline engine. Group similar concepts, then let the local model narrow the field in rounds. Compare the finalists on originality, usefulness or play value, platform fit and the smallest convincing prototype. Keep the original cards, elimination reasons and a resumable run log. Allow a round to end without a winner.

For a winning idea, hand the selected agent the original brief and critique. Have it research current practice, create a new local Git repository, build a working slice and run its acceptance tests. Set the workspace, tool permissions and stop conditions before starting. No paid fallback, remote push or publication by default.

## Release gates

Keep formatting clean, deny lint warnings and require at least 80% line coverage. Check impossible filters, malformed inputs, replay parity, atomic saves, private data handling and a fresh offline run. Record the exact toolchain, dependency graph and supported architectures. Use isolated hosted runners only with approval. Never run public contributor code on personal machines through CI. Do not describe untested platforms or host integrations as supported releases.
