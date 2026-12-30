# Roadmap

[Overview](README.md) · [Validation record](docs/validation.md) · [Idea Lab experiments](docs/research/idea-lab.md) · [Open issues](https://github.com/pueo-labs/ideate/issues)

## Where things stand

[Ideate 1.0.0](https://github.com/pueo-labs/ideate/releases/tag/v1.0.0) continues the offline-first workflow from 0.4.0. [Release notes](docs/releases.md) cover upgrades and compatibility. The [live issue list](https://github.com/pueo-labs/ideate/issues) tracks work after this release.

New profiles start offline. The deck has 896 concepts across 60 worlds, with 377,096 eligible pairs. A one-line roll leaves the interpretation open. The optional Concept Lab offers directions. A local workshop can debate four proposals across six rounds, show its history and illustrate the chosen pitch. A person decides what to keep.

## Shipped in 1.0 and what comes next

| Wave | Available in 1.0 | Next evidence needed |
| --- | --- | --- |
| 1 · Creative range | [New worlds and pinned pairs](docs/research/ingredients.md), shorter rolls, saved outcomes, alternate route checks | Blind review of 50 draws across games, apps, tools and services. Count decisions that repeat and pitches readers want after two days. |
| 2 · Targets and batches | Target tests, resumable bounded review, offline inspection, shortlist checks | Run the same finalists through an overnight outage and compare recovered results. Try real hardware before extending target claims. |
| 3 · Desktop and language | Business and SaaS presets, compatible language and stack menus, a one-card pair picker, paired colors and annotation locale checks | Screen readers, keyboard and high DPI on installed builds, native-language readers, independent signing. |
| 4 · Models and agents | Local debate, optional art, service previews and read-only MCP pairing | Compare matched raw, short and full workshops. Measure time to a matching card on a full shelf, resource use, image fidelity and cancellation on real hosts. |
| 5 · Handoff | Reopen checked notes, export the selected pitch, compare a compatible route | Have three people choose a card and report what they could prototype from its handoff and what they had to guess. |

## What comes next and why

1. **Check whether debate improves the pitch.** A C64 workshop produced 23 revisions in about 30 minutes. Two first drafts beat their revisions, and the chosen example lost track of five ants. We fixed gaps in the closing discussion and replay checks. We still need fresh cases. Compare a short workshop and the full debate on identical draws across games, apps, tools and services. For dream ideas, rotate the lead on the same deal and ask independent readers to match decisions to profiles. Count rejections and timeouts too. Hide the author and version. Ask readers to explain the payoff, both ingredients and the platform constraint from the pitch alone. Record failures, time and which ideas they still want after 48 hours. [What happened at the table](docs/research/idea-lab.md#a-complete-local-game-workshop)
2. **Keep the offline deck interesting and the shelf useful.** The [offline pilot](docs/offline-lab.md) in [#31](https://github.com/pueo-labs/ideate/issues/31) keeps raw receipts intact. Before changing the default, compare the raw draw, a simple title blend and the proposed directions blind. Check that each ingredient changes the intended experience, then test whether the same decision keeps resurfacing in different clothes. More pairs can still mean the same decisions. Have an independent reader review 50 draws and flag at least five they want to try. Audit the weakest groups, then measure time to the first matching finished pitch after a narrow filter change on a full shelf. Keep a small set of known good and broken examples to rerun when review rules change.
3. **Check desktop usability on installed builds.** Run fresh installs, upgrades, recovery, keyboard navigation, screen readers, high DPI, live theme changes and reduced motion on Windows, macOS and Linux. Compare the same pitch and history across GUI, CLI and TUI. CI tests packages and code. It cannot tell us whether a person can find the winning idea or hear a useful announcement.
4. **Extend collaboration after the solo loop works.** Test a bounded handoff on each supported host before adding more launchers. Keep the user in charge of what leaves the machine. A shared session should compare real differences between proposals without changing the one-person, one-vote rule.

## Issue review for 1.0

The missing-card diagnostic in [#27](https://github.com/pueo-labs/ideate/issues/27) shipped in 0.4.0. [#37](https://github.com/pueo-labs/ideate/issues/37) updates CI and dependency monitoring for 1.0. The following items have work remaining. Each can ship independently.

| Issue | What works today | What remains |
| --- | --- | --- |
| [#29 · Maker inventory](https://github.com/pueo-labs/ideate/issues/29) | Firmware routes constrain targets. | Future opt-in inventory mode needs part quantities, variants and unknown compatibility checks. |
| [#31 · Offline lab](https://github.com/pueo-labs/ideate/issues/31) | One-line draw, optional directions, experiments, tests and per-ingredient roles. | Compare usefulness against raw cards and title blends. |
| [#32 · Route fit](https://github.com/pueo-labs/ideate/issues/32) | [Family checks](https://github.com/pueo-labs/ideate/pull/34) apply to alternatives. Advanced narrows languages and stacks. | Compare trade-offs and explain evidence gaps against a held-out route matrix. |
| [#33 · Blood web](https://github.com/pueo-labs/ideate/issues/33) | Only the opt-in terminal route is in the catalog. | Require a pinned compiler and a playable browser example with input, rendering and restart before adding a web route. |
| [#2 · Handoff](https://github.com/pueo-labs/ideate/issues/2) | Reopen a revised brief with its saved references by receipt or seed. Export the selected discussion, a first experiment and catalog checks. Compare a compatible route when available. | Observe three independent handoffs. Can each recipient identify the first experiment, trace a claim and explain a target constraint? Record missing information. Implementation, remote repositories and deployment belong outside Ideate. |
| [#3 · Catalog](https://github.com/pueo-labs/ideate/issues/3) | Versioned deck, filters, source links and 118 documented build routes, including opt-in unqualified Blood. [Route trials](docs/research/routes.md) cover a subset. | Verify remaining routes, age out stale claims and test when a recommendation should be excluded. |
| [#5 · Desktop](https://github.com/pueo-labs/ideate/issues/5) | Native desktop, collection recovery, undo, terminal review and five desktop build targets. | Test installed binaries with real assistive technology, X11 and Wayland. Resolve signing and independent trust of release manifests. |
| [#6 · Agent integrations](https://github.com/pueo-labs/ideate/issues/6) | Skills, read-only MCP, annotations and a bounded local Codex preview. [Cold-start checks](docs/harness-adapters.md#windows-check-on-2026-12-28) cover skill discovery, plugin validation and CLI/MCP replay separately. | Test real round trips, cancellation, blocked networking, billing limits and missing capabilities. Check Hermes, Antigravity and Grok Build before advertising support. |
| [#7 · Creative quality](https://github.com/pueo-labs/ideate/issues/7) | Different teams, independent scoring, six rounds, a one-screen pitch, a delayed interest check and [Collection filters for humor, intent and prototype progress](docs/discovery.md#find-an-idea-to-try). | Blind human comparisons, humour, usefulness, delayed intent and external prototype feedback. Include cases with no winner. |
| [#9 · Local models and images](https://github.com/pueo-labs/ideate/issues/9) | Local discovery, opt-in research, a background shelf, image support and service event previews. | Measure narrow-filter latency, resource use and AMD and Intel behaviour. Compare the mockup against the requested device and actual rules. |
| [#10 · Target constraints](https://github.com/pueo-labs/ideate/issues/10) | [23 CLI and MCP target cases, 125 simulated sequences and C64, PET and Plus/4 link checks](docs/research/legacy.md#reproduce-the-input-and-size-checks). | Extend the [Windows and WSL2 stream checks](docs/research/routes.md#go-cli-stream-checks) to macOS and test the latest retro images on physical hardware. Keep signed mobile device results separate from exports. |
| [#11 · Overnight batches](https://github.com/pueo-labs/ideate/issues/11) | Offline batch creation, [shortlist diversity checks](docs/validation.md#offline-shortlist-audit), saved finalists and [resumable local review](docs/models.md#batch-workflow). Release binaries check model names, languages and PNGs, stop after three consecutive failures and support [offline inspection and workshop limits](docs/models.md#check-before-starting-a-workshop). | Compare shortlists with delayed human choices and observe a full night including a live server outage. Keep any future paid path opt-in and bounded. |
| [#12 · Languages](https://github.com/pueo-labs/ideate/issues/12) | Annotations retain the requested locale. Local models can write pitches in other languages. The deck and interface are English. | Native review of meaning and humour, interface translation, right-to-left layout, fonts, search and fallback. |
| [#13 · Characters and themes](https://github.com/pueo-labs/ideate/issues/13) | Seventeen writers, clickable reactions, paired local palettes with persistent colors and an option to hide mascots. [Desktop checks](docs/validation.md#current-source-checks) cover Settings focus and theme persistence across restarts. [Create a writer](docs/writers.md#make-your-own). | Check focus, contrast, animation and live system changes on all three desktop systems. Review the newer characters against the original four. |
| [#14 · Native mobile](https://github.com/pueo-labs/ideate/issues/14) | CI checks the engine for mobile targets. | Native apps, touch, storage, accessibility, signing and receipt parity on physical phones. |

## Other work to validate

- **Voice.** Windows has dictation and read-aloud controls. Test microphones, speakers, voice selection and feedback in a real session. Explore macOS and Linux after that.
- **Deck editing.** Try model-assisted drafts in small batches. Require human review, an offline audit and a blind comparison before including new material. Preserve replay for earlier cards.
- **Personalization.** Keep public-repository review optional. Let a person inspect and accept suggested team members, languages and preferences before saving anything. [Existing controls](README.md#let-them-cook)

## Later, native mobile [#14](https://github.com/pueo-labs/ideate/issues/14)

Explore a native Android and iOS edition of Ideate after the desktop review loop is stable. Share the Rust generator, support offline touch review and local export, and verify accessibility and receipt parity on physical phones. The engine already compiles for both, and CI keeps it that way. Generating ideas for phones works independently of these planned interfaces.

## Later, multiplayer and Parties

Invite another person running Ideate on the same LAN or over Tailscale. Pick a card together, suggest changes and vote on which idea to cook. Two people form a **Duo**. When the third person joins, the group becomes a **Party**. Play a one-time party emote with confetti around the pot, then keep a Party badge while three or more people are connected. Show only the badge with reduced motion. Count people separately from writers and agents. Show each vote after everyone has voted, then let the group discuss a split decision and vote again.

Let each person bring a local model or a coding harness such as Claude Code, Codex, Antigravity or Grok. Each person picks a writer and a model independently. Hush can question what leaves the device while Pulse tests whether the same idea would move a crowd. Show the writer, participant and model on each contribution. Send one approved brief, collect independent pitches, then let each seat answer one objection before a final revision. One person gets one vote, however many agents they bring.

Run harnesses on their owners' machines. Preview the shared text and name the provider before sending. Keep credentials, source files and private research local. Set a round limit and a time limit, support Stop, and let the group continue if a harness leaves. No participant can run commands on somebody else's machine.

Keep solo play offline by default. Only start listening when someone hosts a session. Let the host approve each join, share only cards people bring to the table and let each person decide what to save. Leaving ends sharing without changing anyone's collection.

## Later, YOLO mode

An optional extended brainstorm can use local AI or an agent. Generate 1,000 candidates with the offline engine. Group similar concepts, then let the local model narrow the field in rounds. Compare the finalists on originality, usefulness or play value, platform fit and the smallest convincing prototype. Keep the original cards, elimination reasons and a resumable run log. Allow a round to end without a winner.

For a winning idea, return the brief, critique, revisions, optional mock image and a suggested first experiment. The group can export a Markdown handoff. Any implementation is a separate decision outside Ideate.

## How we release

Ship improvements as they are ready. Use patches for compatible fixes, minor versions for compatible additions and a major version for a breaking public change. Keep the app version separate from the deck edition and preserve old receipts. Human studies, new platforms and experiments continue across releases.

For each release, run formatting, Clippy, both test configurations and the 80% line coverage check. Check installer versions, replay and checksums against the same green commit on main. Publish tested assets with clear limits. [Release checklist](docs/releases.md#release-checklist)
