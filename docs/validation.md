# Build and validation record

[Overview](../README.md) | [Roadmap](../ROADMAP.md) | [Hosted runs](https://github.com/pueo-labs/ideate/actions/workflows/ci.yml)

## 1.0.0 verification

[Release notes](releases.md) · [CI workflow](../.github/workflows/ci.yml) · [Hosted runs on main](https://github.com/pueo-labs/ideate/actions/workflows/ci.yml?query=branch%3Amain)

The package version changes independently of the deck. A contract test checks the README release link and both installer download paths against Cargo. On every desktop target, the installer check compares the installed binary’s version with package metadata, deals running and gators for NES, checks C and validates the saved JSON receipt. These checks require no model. The 1.95 core-only check on Linux passed with `cargo +1.95.0 check --locked --lib --no-default-features`. Full desktop builds use the CI toolchain below.

On Linux x64, the Rust 1.101.0 all-feature run passed 255 tests. The opt-in live model comparison and three platform or toolchain tests were skipped. Both Clippy configurations passed. In the desktop-only configuration Cargo reports three unused dependencies. The local AI attachment reader uses calamine, lopdf and unword when both features are enabled. The dependency audit reported zero known vulnerabilities and the four maintenance warnings listed below.

## 0.4.0 release checks

On 30 December 2026 the Linux offline suite exposed a related-card regression. The expanded deck could outlast the 400-card search in More like this. Searching the 1,000-card schedule restored the shared ingredient across the 24 transitions in the regression test. A first sample covered just 498 world combinations in 1,000 draws with seed 731. Favoring less frequent world pairs among comparably old ingredients passed the unchanged diversity and freshness thresholds across 12 lanes of 1,000 draws. The independent 420-card load test also passed. Six edition 4 JSON checksums remain pinned alongside the six new edition 5 checksums. Separate tests replay edition 4 receipts from regular, console, Go and Blood routes.

On a fresh profile, the pre-release desktop started a local writer without an explicit choice. New profiles now open Discover with AI off. Only a saved affirmative preference resumes the local worker. Color imports use a bounded regular-file read and persist only revalidated color values. Annotation checks cover malformed locale tags, mixed-case English and refusal before saving. The missing-card test covers brief, pitch, handoff and validate.

The lockfile now selects zbus 5.19.2 and zvariant 5.15.2 for [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html), [0740](https://rustsec.org/advisories/RUSTSEC-2026-0740.html) and [0741](https://rustsec.org/advisories/RUSTSEC-2026-0741.html). A repeat `cargo audit` reported zero known vulnerabilities. It still flagged maintenance status for fxhash, zbus_names, zvariant and zvariant_derive. Recheck at release time. This dependency review and the local input checks leave platform signing and independent installer trust open.

See [CI on main](https://github.com/pueo-labs/ideate/actions/workflows/ci.yml?query=branch%3Amain) for the exact build status. See [the ingredient review](research/ingredients.md) for editorial examples and the limits of the sample.

## Offline shortlist audit

On 2026-12-28, compared [the previous ranking](https://github.com/pueo-labs/ideate/commit/c8a063ade36a3a1cbb15ccc171036313073e9e6a) with the version 3 policy. Run `ideate batch --path NEW --count 1000 --top 50 --seed N` in a fresh directory for each row and version. The last two seeds exposed the activity mismatch and are regression cases, not independent evidence of preference.

| Seed | Extra options | Distinct second ingredients out of 50 | Distinct primary ingredients out of 100 | Platforms | Routes |
| --- | --- | --- | --- | --- | --- |
| 731 | None | 50 to 50 | 97 to 100 | 40 to 40 | 50 to 50 |
| 527 | `--tone wild` | 50 to 50 | 93 to 96 | 37 to 37 | 50 to 50 |
| 818 | `--kind service --platform linux` | 50 to 50 | 100 to 100 | 1 to 1 | 2 to 2 |
| 2333 | `--die d20` | 49 to 50 | 96 to 100 | 41 to 41 | 50 to 50 |
| 3901 | `--kind game --start constraint` | 48 to 50 | 96 to 100 | 34 to 33 | 49 to 49 |

All ten runs had 1,000 distinct idea IDs and 50 distinct finalist titles. Split the idea ID at plus signs. Discover uses the second position as a proxy for activity. Version 2 counted the last position instead, so two games with school uniforms in the second position earned separate novelty credit for different twists. Version 3 also checks whether a primary ingredient changed positions when scores tie. Count distinct primary ingredients across both positions in each shortlist.

These raw cards have no finished product outlines. The first 50 draws in every run already had 100 distinct primary ingredients. The new ranking still repeats four in the wild set and loses one platform in the game set. All 50 Linux service finalists share the same broad product form. A human test should include controls matched by target and tone, allow neither choice and ask what decision each idea creates.

The raw chunk hashes matched across versions. Reopening each batch from its manifest and first four chunks reproduced all published files byte for byte. Changed seeds and damaged chunks were refused. These are offline restarts at a chunk boundary. They do not exercise a live provider outage.

## Workshop and release status on 2026-12-26

[Source revision 79bae7a](https://github.com/pueo-labs/ideate/commit/79bae7ab0faba2cb0706dd70f341222e629786c1) passed [six CI jobs](https://github.com/pueo-labs/ideate/actions/runs/52032751221) with 84.02% line coverage. Local runs counted 307 passing tests across feature configurations, including overlapping suites. Formatting and Clippy passed. The Windows CLI and desktop artifact checksums matched. The published [v0.3.0](https://github.com/pueo-labs/ideate/releases/tag/v0.3.0) predates the six-round workshop.

| Check | Observation | Limit |
| --- | --- | --- |
| Offline draws | 120,000 draws across 12 filter scenarios and 10 seeds. No repeated core pair within each 1,000-card run. | Variety of pairs does not measure the quality of a pitch. [CI sample](../tests/deck_quality.rs) |
| Scripted debate | Four writers completed 96 design turns. Round four won when later revisions scored lower. | This tests selection and retention using scripted replies. |
| Live C64 brief | A single-slot local Qwen4 35B BF16 run recorded 89 design replies, 23 revisions and four closing comments in about 30 minutes. | The supplied brief was peanut butter and ants. The original output and a closing replay both had defects. |
| Targeted replay | The revised checks rejected both flawed drafts and accepted a separate hand-worked puzzle. | Three familiar examples, with no fresh full workshop after the final change. [Details](research/idea-lab.md#a-complete-local-game-workshop) |
| Windows review | The Rounds viewer advanced from Sterling to Riff in the recorded workshop. Desktop history has a headless interaction test. | Real screen reader and cross-platform user sessions remain open. |

The [workshop](screenshots/workshop.png), [team picker](screenshots/team.png), [service pitch](screenshots/finished-idea.png) and [round history](screenshots/rounds.png) are Windows captures from the current UI with isolated profiles and automatic AI off. The service is a hand-written example. The history uses the saved local workshop. Its initial score describes an intermediate vote.

## Recovery, speed, screen readers and an emulated C64 on 2026-12-25

- **Speed.** Opening a collection of 3,000 likes took 24 seconds, because every card dealt its whole deck again to prove itself. It now takes 0.2 seconds. 420 likes from 420 different decks take under half a second. One roll takes about 0.15 seconds, most of it starting the program. Measured on Windows with a release build. A test fails unless opening 420 likes together is at least three times faster than checking them one by one.
- **Recovery.** Tests cut the collection file off, fill it with zeros and leave a half-finished import behind. The version before the last change comes back and the damaged file is kept. Likes are merged from the file names five sync services use, made up for the test and not produced by the services themselves.
- **Screen readers.** A test reads what each screen tells a screen reader. Everything that can be pressed has a name, and a save or a shiny card is announced. It found one empty label, now gone. In the real window on Windows, every control on Workshop, Discover and Collection could be found by name through the interface screen readers use, and an idea was saved, opened and undone that way. Nobody has listened to it with a real screen reader yet.
- **Startup.** On the same Windows computer the window opens in about 1.6 seconds and uses about 110 MB.
- **Themes.** All eight pass contrast checks in both modes, and switching the device between light and dark is followed at once.
- **Emulated machines.** The soup experiment was played on a C64, Plus/4 and PET in VICE, winning and losing. [Details](research/legacy.md)
- **Coding agents.** Codex, Claude Code, Pi and OpenCode went through the whole round trip on Windows, with a fixed script in place of the model. [Details](harness-adapters.md#what-has-been-tried)
- **PowerShell.** `ideate brief > card.json` in Windows PowerShell made a file Ideate refused, because PowerShell changes the encoding and garbles characters such as ×. Both are handled now, and tried in Windows PowerShell 5.1, PowerShell 7 and the command prompt.
- **Build routes.** The first modern trials covered 35 of the 117 routes. Nine ran then and a tenth, Go CLI, passed stream checks on Windows and Ubuntu under WSL2 on 2026-12-29. Nine retro routes were linked earlier. [PET and Plus/4 link boundaries](research/legacy.md#pet-and-plus4-link-boundaries) cover two of those. [The list](research/routes.md)
- **Card format.** 1,000 new cards from ten filter sets match the [card schema](../schema/card-v1.json).
- **Shiny odds.** 7.2 million draws over three filter sets agree with 1 in 12,000.
- **Other languages.** Finished ideas in Spanish, Japanese and German read well, but English words were left in, and one Chinese word turned up in the German. The writers are now asked for the words people really use, and lines where another script gives a stray word away are written again. [Details](models.md#ideas-in-your-language)
- **Links.** 152 of the 153 source links behind the build routes answered. One Amiga manual mirror did not.
- **Learning from likes.** The writers were shown somebody's six oldest likes and never the newer ones. Fixed.
- The full test run on Windows went from about 110 to 28 seconds.

## Model files, a hard-to-please reader and tastes on 2026-12-25

- Windows, all features: 121 tests. Without default features: 63. Formatting and lint are clean. Line coverage is 82.8%.
- On one Windows computer with three llama.cpp builds and several model folders, Ideate found the Qwen4 files, chose the newest build, loaded the model in 25 seconds and wrote finished ideas in 55 to 73 seconds each. Nothing was configured. File discovery on macOS and Linux has only been tested with made-up folders.
- The reader let through none of 12 planted gimmicks and pieces of nonsense it had not seen, twice, and kept 7 of 8 whole products. [How it was measured](research/workshop.md#culling-what-a-person-would-cull)
- With "Rust, retro games, tools for small shops and repair people. No social networks and nothing about health", the reader kept the retro games and shop tools among 16 whole ideas, dropped a medicine planner and a supper club, and let through none of 26 gimmicks and pieces of nonsense. One run. Whether people like the results better has not been measured.
- An unattended run finished 16 ideas with pictures in 18 minutes. Four more were dropped at the second reading. The writing model made room for the artist and was back in 14 seconds.
- The model's built-in drafting was slower for this kind of writing, 227 tokens a second against 283 with four requests at once, so it is not used.

## Twenty ideas and a fair judge on 2026-12-25

- The old judge gave its best mark to whichever pitch it read last in 10 of 12 readings. Marked one at a time, the same winner came out in 9 of 10 tables read in both orders. [Method and numbers](research/workshop.md)
- qwen3.8:27b compared winners for 19 cards without knowing which version made them. The new workshop won 13, the old one won 1, and 5 changed with the order.
- Two games that were dealt visual novel tools finished as a puzzle game on Godot and a typing game on Phaser.
- The desktop workshop finished one card and then a second by itself in 91 seconds against a local Ollama server.
- The learned taste has only been tested with made-up likes.

## Working ahead, pictures and talking back on 2026-12-25

- The desktop app cooked on its own for six minutes in an isolated folder with gemma4:26b on an RTX 4090. It finished ten ideas with pictures. Sorting, liking, the project panel and Collection were stepped through by a script with screenshots.
- An idea typed in by hand came back as a finished card in about 35 seconds. One request to a writer changed it everywhere, including the name.
- Every file of the image download was fetched once and matched its SHA-256 sum. The picture program has only been run on Windows with an NVIDIA card.
- Four smaller models went through the workshop with two or three cards each. [Results](models.md#which-model-for-which-computer). Two of them returned the example from the prompt as if it were the idea. Such answers are now detected and asked for again without the example.
- Ideate now sets how much text Ollama keeps in mind. Before, graphics cards under 24 GB got Ollama's shorter default, which can cut off a long prompt.
- 60 new cards validate against the [card schema](../schema/card-v1.json). `ideate audit` with 200 cards found no writing problems.
- Windows, all features: 112 tests. Without default features: 61. Formatting and lint are clean. Line coverage is 83.2%.

## Concept cards and the workshop on 2026-12-24

- `ideate audit` with 100 cards and three seeds per filter found no repeats and no writing problems.
- 120 new cards validate against the [card schema](../schema/card-v1.json). 93 cards saved by three earlier engines open unchanged.
- The workshop ran on about 25 cards against a local Ollama server on Windows, including one with Wikipedia articles. [What went wrong and what changed](models.md#which-model).
- An agent-style write-up with all eight notes was saved with `ideate annotate`.
- Windows, all features: 105 tests. Without default features: 59. Formatting and lint are clean. Line coverage was 86.3% shortly before the last small edits.

## Short cards and one-switch AI on 2026-12-24

- `ideate audit` with 100 cards and three seeds per filter found no writing problems. The earliest repeat was at card 41.
- 140 new cards and 27 saved from the build before the change all validate against the [card schema](../schema/card-v1.json). The 27 still open unchanged.
- On Windows, Ideate found an Ollama server on a non-standard port in about a second, and in a separate opt-in test started a second one itself and stopped it again. Finding a server on macOS and Linux is covered only by unit tests.
- The model download is tested against a stand-in server. Nobody has run the real 9.5 GB download from the app.
- Windows, all features: 102 tests. Without default features: 56. Formatting and lint are clean. Line coverage was 86.6% shortly before the last small edits.

## Matched deck and AI notes on 2026-12-24

- Windows, all features: 85 tests. Without default features: 46. Formatting and lint are clean. Line coverage is 88.8%.
- `ideate audit` with 200 cards and three seeds per filter found no writing problems. The earliest repeated activity was at card 31, for services and firmware.
- 36 cards saved from the build before the change still open unchanged.
- AI notes ran against a local Ollama server. [What was tried and how it went](models.md#which-model). The desktop saves notes with a like in an automated test. Nobody has checked that by hand yet.

The section below describes the four-pass version these notes replaced.

## Desktop session checks on 2026-12-24

The Windows desktop test used a real local Ollama server with cloud disabled and the installed `qwen3.8:27b` model. The first card was Meeting Tax. Passing it started the next review automatically. Two complete text reviews took 48 seconds in this run, including model loading. Eight generation calls reached the loopback server. Disabling the mode before the third card prevented another call. Each response included the matching original test and its own proposed scene. This exercised the desktop worker and rendered the next roll headlessly. It did not test online research or image generation in that session.

The second suggestion omitted one requirement for distinguishing cables. Compare suggestions to the displayed original test. A successful response does not establish editorial quality. To repeat this optional test, set `IDEATE_TEST_LOCAL_MODEL` and `IDEATE_TEST_LOCAL_PORT` for a trusted local model, then run `cargo test --locked --all-features --bin ideate-desktop opt_in_two_live_desktop_rolls -- --nocapture`. Without those values, normal CI skips the live work. Other tests cover switching writers across restarts, failure handling, queued cards and offline desktop builds.

## Preferences and recovery checks on 2026-12-23

The Windows build passed 68 tests with all features and 34 without default features. CI checks the serialized contents of six fixed receipts against expected digests, including a console, NES, Amiga, Fortran and a shared mobile target. Keep these fixtures stable across platforms. Review the actual card before updating an expected digest.

A separate CLI run used 100 cards with two favorites and two exclusions. All passed the card schema. A second import added zero cards. Export reproduced the original array. Tests cover a tampered duplicate at the end of an import, a restart followed by one Undo, and a damaged saved card. The [long-run comparison](research/quality.md) includes both the improvement and the remaining repetition.

The [first-run](screenshots/first-run.png) and [Rolls](screenshots/rolls.png) examples use an isolated Windows screenshot build with a fixed seed. Pointer tests exercise creating a mix, switching preferences, closing setup, voting, theme selection and switching between the settings tabs. These checks do not measure usability with real participants or screen readers.

### Defensive review

Reviewed receipt reads, imports, temporary writes, loopback model inventory, proposal parsing and image input. Reads now check file type and enforce byte limits during the read. The app replays the active, liked and historical cards on load. Collection writes use a fresh exclusive temporary file. A malformed receipt stops the load or merge without overwriting the original. Recovery from an unreadable profile requires opening a clean profile with IDEATE_HOME and importing a prior likes backup. A likes export is plain JSON and may contain private ideas.

Local adapters validate source cards before inference, restrict locale syntax, and reject ambiguous llama.cpp aliases. Local services remain trusted processes. A loopback address alone cannot establish their billing or outbound network behavior. The model cannot approve a build. The separate dependency check with `cargo audit` reported no known vulnerabilities and four unmaintained dependencies, `fxhash`, `zbus_names`, `zvariant` and `zvariant_derive`. Monitor upstream replacements. This was a scoped review and regression run. No independent penetration test or managed scan was performed.

## Reproduce

Install a Rust toolchain, Git and the platform linker. Windows uses the MSVC build tools, macOS uses Xcode command line tools and Linux needs the graphics and desktop libraries for the chosen backend. See the [CI build environment](../.github/workflows/ci.yml). Rust 1.101.0 is the CI toolchain. The package minimum is 1.95. Full desktop builds at that minimum have not been qualified.

```sh
export RUSTUP_TOOLCHAIN=1.101.0
cargo fmt --all -- --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo clippy --locked --all-targets --no-default-features --features desktop -- -D warnings
cargo test --locked --no-default-features
cargo test --locked --all-features
cargo llvm-cov --locked --all-features --summary-only --fail-under-lines 80
cargo build --locked --release --all-features
```

Coverage requires cargo-llvm-cov and the matching llvm-tools-preview component. The CI matrix tests Windows x64, macOS Intel and Apple Silicon, and Ubuntu 24.04 x64 and ARM64. Each packaging job builds native executables, computes SHA-256 files, installs to a temporary directory and runs a seeded CLI roll. Standard hosted runners have read-only repository permissions. Publishing is separate.

Windows CI sets `IDEATE_TEST_NATIVE_CLIPBOARD=1` to click Copy brief in Discover and Collection and compare the system clipboard with the full expected Markdown. This overwrites the runner clipboard. Local tests use a private buffer by default. macOS and Linux clipboard behavior still needs a native session check.

Version 0.2.0 dealt from deck edition 3. Versions 0.4.0 and 1.0.0 use edition 5. All three use engine 0.1.5. [Replay details](../catalog/README.md#replay-and-review)

Version 0.1.1 preserves the 0.1.0 shuffle and reads its original catalog for old receipts and batches. Revised cards get new IDs. Tests cover an archived game seed 34 receipt, tampering, exported labels and 100 revised concepts. See the [editorial audit](research/quality.md).

## Current source checks

The desktop tests run against the same egui drawing and input code as the window. On 2026-12-29 a keyboard regression test opened Settings with Tab and Enter while sorting raw ideas at 480 by 420 logical points with two pixels per point. Before the fix, D and K behind the popup advanced two cards. The test now requires the original card and an empty queue, focus back on the gear after Escape, no vote from a held D and exactly one queued card after a fresh K.

The pointer test chooses Reduce motion and each of Light, Dark and System. For each choice it reloads a disposable collection and preferences into a new desktop and egui context, supplies light and dark system events and compares the collection bytes. These are simulated display and input events. Physical high-DPI displays and spoken output still need separate checks.

The desktop suite checks the rendered writer bounds against the clipping rectangle at five sizes from 420 by 380 to 1280 by 900. It exercises thumb actions, Copy brief, settings, persistent themes, writer loading, idle timing and proposal ownership. [Composition and local inference](research/quality.md) and [retro link checks](research/legacy.md) document separate experiments. The README screenshot comes from the native renderer with a deterministic session, macOS as the idea target and a Windows host.

## Platform preference check

The first draw of seeds 0 through 499 included 84 phone and 226 desktop draws among games, apps and tools. Of these, 62 covered both phone targets and 192 covered all three desktops. The test checks every selected target and language against the chosen route. A separate set of explicit filters confirms that pinned targets remain exact.

The engine first chooses a compatible idea and platform. With no platform filter it tries to expand an eligible target to its full group 90% of the time. If needed, it looks for a matching stack for that same idea among candidates that satisfy the starting field and filters. Otherwise the original target remains. Web, tablet, embedded and retro targets retain their own identities. These are catalog support checks, not completed exports.

## Evidence on Windows, December 23, 2026

- All-feature tests cover deterministic replay, filters, seed corpus, MCP frames, terminal events and restoration paths, GUI keyboard and pointer actions, themes, data integrity, concurrent writers, undo across restart, local Git initialization, interrupted batch recovery and local inference protocols. The generator test enumerated 5,783 pitch, route, target and language tuples. These are logical checks, not 5,783 working builds.
- The 10,000-seed corpus exercises five constrained profiles at index zero. Other fixtures test full ten-card blocks. The generator uses exact receipt validation, but catalog changes require the corresponding data and generator for historical replay.
- On 27 December 2026 a Windows test stopped a source build of `ideate batch --path overnight --seed 731 --count 1000 --top 12` after four published chunks. Rerunning it preserved those files. All 25 published files matched SHA-256 hashes from a fresh control, including the ten raw chunks and twelve finalists. Both runs produced 1,000 distinct ideas without a shortfall. This exercised process interruption on local storage, without a model.
- The [overnight workflow](models.md#batch-workflow) also has scripted tests for a provider outage with two cached results, incompatible saved reviews and damaged PNGs. Only three fresh failed calls were attempted among twelve finalists. The PNG test removes the [end chunk](https://www.w3.org/TR/png-3/#11IEND) after valid pixels and checks that the file survives a failed retry. The adapter calls [Reader::finish](https://docs.rs/png/0.18.1/png/struct.Reader.html#method.finish) after decoding. These fixtures do not measure a live model, reader preferences or power-loss durability.
- An earlier 1,000-attempt batch with seed 42 reached 89 distinct premises. A loopback Ollama run with cloud disabled and qwen2.5:14b returned two choices from eight finalists. An earlier ministral-3:8b attempt returned HTTP 500. Different models may fail or produce unhelpful answers. The local protocol tests use fixtures for model and PNG responses. The later editorial audit tested a local FLUX model through a temporary loopback endpoint. Remote providers remain unqualified.
- The [C64 experiment](research/legacy.md) produced a PRG and passed two simulator traces. Real C64 play, Amiga, classic Mac, phone exports and store submission remain open.
- The [screenshots](screenshots/discover.png) were taken again from the real 0.2.0 window on Windows on December 25, with separate settings. The finished idea in the README was written and drawn by local models. Native macOS and Linux visual sessions, accessibility tools, packaging signatures and external harness qualification remain open.

## Known limits

Use the CLI for overnight batch creation. A first slice describes observable behavior to implement. Ideate itself does not create a finished product automatically. Filter coverage is finite and requirements outside the catalog still need research. UI strings and standard cards are English. Terminal layouts, accessibility and text shaping need hardware and language-specific review. Checksum files protect against corrupt downloads. They are not independent publisher signatures.
