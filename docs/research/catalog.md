# How Ideate can recommend a stack for a ridiculous idea

[Research index](../research.md) | [Architecture](../architecture.md) | [Roadmap](../../ROADMAP.md)

Research snapshot, 2026-12-23. This is a design for the catalog and generator. The platform examples below come from documentation. No target builds, benchmarks or user studies were run for this note.

**The game can break physics. The build still has to work on the player's machine.** Ideate itself targets Rust. The projects it suggests should earn their language, engine and deployment choices on their own merits.

## One idea, three decisions

**Small Claims Dungeon**. Every monster you defeat can sue for property damage. A speedrunner wants to clear each room quickly. A good defense requires positioning the monsters so they break their own furniture. Replay the final five moves in court.

1. **Keep the joke playable.** A tiny turn-based grid, two monsters, one vase and a move log suffice. The first test is whether a player can lure a monster into breaking the vase and overturn the verdict using the replay. A canned punchline would miss the mechanic.
2. **Ask what has to ship.** Require Windows, Linux, macOS and browser play from one Godot 4 project. Prefer C#. The [web exporter](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_web.html) rules out C# and requires WebAssembly, WebGL 2 and the Compatibility renderer. Suggest GDScript with that renderer, explain the missed preference and test identical verdicts on all four exports. If C# is required, show the three conflicting requirements together. Offer a change to language, engine or targets and preserve all requirements until the user chooses.
3. **Change one constraint.** For browser-only play with TypeScript required, consider Phaser. For an iOS export from Godot, check access to macOS and Xcode separately. For a couch game, test both controllers through the courtroom menus. None of these changes requires a cloud service or a generative model.

## Which questions should the generator ask?

Discover has two decisions, **Keep** and **Delete**. Undo covers the last ten decisions across restarts. **More like this** can generate variations without changing the original. Keep detailed filters in saved profiles and expose them through structured requests.

| Dimension | Useful choices and distinctions |
| --- | --- |
| Purpose | Game, creative tool, utility, accessibility aid, learning, developer tool, automation, service or physical device. Capture the person, frustration or desired feeling and the observable payoff. |
| Interaction | For games, choose verbs, genre, camera, 2D/3D, session length, local or online players, real time or turn based, win condition and replay incentive. For apps, choose input, transformation, output, frequency, recovery and data sensitivity. |
| Creative direction | Grounded, twisted, wild or mixed. Separately choose voice, themes to include or avoid, and a transformation such as reversing roles, making a side effect the goal or imposing a silly rule with real consequences. |
| Delivery | Installed app, portable binary, CLI, TUI, browser, plug-in, firmware or service. Distinguish build host from target OS, CPU, minimum OS version, browser, store and packaging route. |
| Device | Desktop, low-end laptop, phone, tablet, handheld, console, headset, wearable, single-board computer or microcontroller. Include memory, graphics, controls, sensors, screen size, text scaling, captions and keyboard access. |
| Implementation | Choose acceptable and required languages by role, engine, toolkit, processor architecture, license policy, toolchain, deployment size and direct or transitive dependency budget. Distinguish project source language from engine internals and platform tooling. |
| Operations | Offline, LAN, self-hosted or managed. Limit providers, regions, accounts, network access, persistent storage, billing, data retention and recurring spend. Separate build-time downloads from runtime connectivity. |
| Delivery risk | Time, experience, team size, hardware already available, content production, test devices and maintenance horizon. A weekend prototype and a store release have different requirements. |

**Require all** means every listed target must work. **Allow only** bounds the set of eligible choices. **Require any** needs at least one member. **Exclude** vetoes a choice. **Prefer** influences ranking among valid plans. For example, a Rust server plus Swift client can satisfy two language requirements in different roles. An allowlist of Rust and Swift alone requires neither language individually. Reject contradictions before rolling. The [draft schema](../../schema/idea-v0.json) still has scalar constraint values. Specify versioned grouped operators and role scopes before promising these settings can round-trip.

## Evidence for representative decisions

Treat each row as a starting hypothesis. The linked sources describe capabilities and limits. The project fit and suggested acceptance tests are design judgments. A missing row means the pack lacks evidence.

| Project | Candidate and source | What to check before recommending it |
| --- | --- | --- |
| Small multiplatform puzzle | GDScript and [Godot exports](https://docs.godotengine.org/en/stable/tutorials/export/index.html) | Check every export, renderer and plug-in. [iOS export](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_ios.html) needs macOS with Xcode and flags C# support as experimental. |
| Browser arcade game | JavaScript or TypeScript with [Phaser](https://github.com/phaserjs/phaser) | Test touch, keyboard, load time and rendering on the specified browsers. Native distribution needs separate evidence. |
| Rust simulation with many interacting entities | [Bevy](https://bevy.org/) offers ECS and 2D/3D rendering | Measure startup, dependency graph and frame times on the lowest device. A grid puzzle may only need a simple renderer. |
| Cinematic 3D game | Unreal Engine with [feature-specific hardware requirements](https://dev.epicgames.com/documentation/unreal-engine/hardware-and-software-specifications-for-unreal-engine) | Check the requested lighting and geometry features against the actual GPU, driver and rendering API. Include art production in the estimate. |
| Handheld or console game | [Steam Deck review criteria](https://partner.steamgames.com/doc/steamhardware/compat) and [Nintendo developer access](https://developer.nintendo.com/register) | Check controller navigation and text readability for Deck. Track Switch access separately. Never infer store approval from a desktop build. |
| Apple utility or 2D game | Swift with [SwiftUI](https://developer.apple.com/tutorials/develop-in-swift/welcome-to-swiftui) or [SpriteKit](https://developer.apple.com/documentation/SpriteKit) | Match the tool to forms or sprite interaction. Check the specific OS and input path. SpriteKit has a visionOS restriction. |
| Android utility | Kotlin and [Jetpack Compose](https://developer.android.com/develop/ui/compose/first) | Check required OS APIs, permissions, assistive navigation and restoration after process death. |
| Windows desktop tool | C# or C++ with [WinUI 3](https://learn.microsoft.com/en-us/windows/apps/winui) | Check packaging, supported Windows versions and runtime. A shared macOS UI requires another route. |
| Mobile and desktop app | Dart and [Flutter's deployment matrix](https://docs.flutter.dev/reference/supported-platforms) | Verify each native plug-in on each OS and architecture, including the named Linux distributions. |
| Portable terminal utility | Rust with [compiler target tiers](https://doc.rust-lang.org/rustc/platform-support.html) | Distinguish host tooling, standard library availability and automated runtime testing. Check terminal behavior separately. |
| ESP32-C3 sensor toy | Rust with [esp-hal and no_std](https://docs.espressif.com/projects/rust/no_std-training/01_intro.html) | Require the exact board, peripheral support, flashing tools and a real sensor test. |
| Self-hosted service | [Multi-platform container](https://docs.docker.com/build/building/multi-platform/) or per-architecture binary | Confirm ARM64 and AMD64 dependencies, durable state, backup and restore. Test on target hardware. |
| Managed job or API | Compare [AWS Lambda quotas](https://docs.aws.amazon.com/lambda/latest/dg/gettingstarted-limits.html), [Azure Functions plans](https://learn.microsoft.com/en-us/azure/azure-functions/functions-scale) and [Cloud Run's container contract](https://docs.cloud.google.com/run/docs/container-contract) | Model the invocation type, execution limit, HTTP response deadline and storage lifetime separately. A long-running job may need asynchronous completion. Check region, price and egress before making a cost claim. |

## What goes into code

1. **Pin facts.** A pack stores stable IDs, a predicate, version range, target, feature flags, source URL and section, date reviewed, reviewer, evidence level, counterexamples and a reproduction test where possible. Separate a vendor statement from a successful local build and a tested release. Each recommendation points back to the applied rules.
2. **Define the premise fields.** Link a problem or player goal, recurring action, constraint and consequence through compatible original entries. Fill them in the order selected in step 3. A twist must change a decision or outcome. Give the first slice an observable pass condition. For a mixed ten-card deck, try three grounded, five twisted and two wild slots in seeded order. This is a tuning hypothesis.
3. **Find a complete plan.** Apply fixed requirements before the [starting field](../discovery.md) steers premise composition. Honor a chosen field and any supplied value. For Surprise me, draw from a seeded shuffle of viable fields before choosing a value. Apply the field's rule to constrain the next decision. Use the fewest remaining options to break ties among otherwise independent follow-up fields. For every required target, find a build route providing every required capability. Enforce shared-code requirements across routes. Record automatic retries, budget limits and the original starting choice.
4. **Check hard rules twice.** A failed hard rule rejects the plan. An unresolved hard rule leaves it outside the compatible deck with a named research question. Recheck the assembled card, including agent proposals. Distinguish a proven contradiction from running out of search budget. Report shortfalls and avoid duplicate padding.
5. **Rank within the valid pool.** Reward matched preferences, clear first tests and lower measured burdens. Penalize similarity to the closest selected card using shared action, audience, mechanism and payoff IDs. Changing only a title or framework should earn no variety credit. Use bounded integers, canonical ordering and seeded tie resolution. Record weights, ignored preferences and the strongest alternative.
6. **Replay exactly.** Save the pack digest, input profile, engine and scoring versions, seed, batch size and position, plus the source card and variation choices for More like this. Diversity depends on prior picks, so test that a replay reconstructs the same prefix. Never consult the live clock or network inside seeded generation.

### Keeping recommendations current

Review stable release notes, target matrices and support policies such as the [.NET lifecycle](https://learn.microsoft.com/en-us/dotnet/articles/core/versions/lts-current). Qualify the latest *compatible supported* release against the actual project. An upgrade that drops a required device is a regression. Keep preview technologies opt-in.

An authorized harness can check live documentation, collect contrary evidence and propose a dated pack diff with affected tests. Publish a new reviewed pack separately. Preserve old receipts and show freshness warnings outside replayed content. Offline, name the snapshot date and mark unresolved changes. Prioritize rechecks at major releases, announced retirements, pricing changes and before a real build. A moving documentation URL alone cannot reproduce a historical decision.

## How to curate an offline pack

Start with the [offline routes](../../catalog/README.md). Expand from observed gaps in reachable ideas. An extra thousand adjectives can make a catalog bigger while leaving every playable decision unchanged.

Adapt [Gebru et al.'s dataset documentation questions](https://arxiv.org/abs/1803.09010) to each release. Document who chose the entries, intended users, selection methods, excluded domains, languages, known gaps, provenance, redistribution terms, review owner and correction process. This is curated creative material. Its frequencies say nothing about market share or user demand.

| Stage | Required evidence for a proposed pack release |
| --- | --- |
| Write | For each route, give an original pitch, a causal link from the starting value to an action, an observable payoff, a small test and a plausible failure. A second reader should be able to explain what changes if the starting choice changes. |
| Normalize | Use stable IDs with aliases for spelling and renamed tools. Group entries by problem, action and consequence. Flag identical normalized text and near matches for review. Keep genuinely different mechanics with similar titles. Give alternate wordings one shared sampling weight. |
| Validate offline | Check data types, bounds, references, duplicate IDs, positive weights, missing evidence and impossible predicates. Treat imported strings as inert text. Require a complete valid example for each advertised route, a counterexample for each exclusion and an unknown-evidence fixture. Quarantine incomplete records outside the eligible pool. |
| Review in context | Show independent readers shuffled rendered cards with source and score hidden. Ask what they would actually do, whether the twist changes that action, and what they would test first. Record disagreement, including jokes that miss across audiences. Have a technical reviewer check prerequisites separately. |
| Release | Compare coverage and exposure against the last pack on the same profiles. Explain newly unreachable choices and changed recommendations. Publish the digest, migration map, known gaps and reproducible fixtures. Retain old versions for replay. Verify a clean offline install without a model, cache or network. |

### Audit sampling bias at every stage

Suppose language A permits one game and B permits nine. Equal language weights followed by a uniform game choice give A's game half the draws and each B game one eighteenth. Uniform sampling of the ten complete games gives A one tenth. Both policies use fair random draws. They answer different questions. [Research on sampling constrained solutions](https://cs.stanford.edu/~ermon/papers/uai_sampling_final.pdf) illustrates why a solver's ability to find valid solutions gives no automatic guarantee about their distribution.

For each profile, log local benchmark counts at eligibility, starting choice, successful completion, ranking and final display. Break down by field, value, tone, mechanism, device and deck position. A rare language may lose exposure because it lacks entries, hits the search limit or consistently loses to a heavier preference. Each cause needs a different fix. Keep technical unknowns and impossible combinations separate from low exposure.

For tiny packs, enumerate the intended probabilities under the actual policy. Compare observed shares with those probabilities using half the sum of absolute share differences, including an exhaustion outcome. For larger packs, report measured changes against a pinned baseline and resample whole seeded sessions for uncertainty. Cards in a shuffled deck are dependent. Hold back fresh seeds and unseen profiles for release evaluation. As a regression test, adding nine aliases to a language should leave its aggregate selection probability unchanged.

### Cover interactions that random seeds can miss

Use [NIST's combinatorial testing approach](https://csrc.nist.gov/pubs/sp/800/142/final) and [coverage measures](https://csrc.nist.gov/pubs/ir/7878/final) alongside random trials. Model the factors independently from the production validator so a faulty rule cannot erase its own test.

- Cover every feasible pair of values across starting field, tone, kind, target, language, renderer, budget and network mode in the declared test model. Count distinct exercised feasible pairs divided by all feasible pairs. Publish denominators and excluded combinations with reasons.
- Enumerate higher-risk groups such as engine version × language × export target × renderer and build host × SDK × device. A test may cover C# on desktop and web with GDScript while entirely missing the Godot 4 C# web conflict.
- Test forbidden tuples explicitly for the expected diagnostic. Remove one rule at a time in a test copy and check that a fixture fails. Test missing evidence, version boundaries and budget exhaustion separately. Even perfect pair coverage cannot establish correctness for every higher-order interaction.

## How to tell if it works

Three research precedents motivate experiments. [Tanagra](https://users.soe.ucsc.edu/~ejw/papers/smith-tanagra-fdg2010.pdf) combines designer edits and constraints in platform levels. [Carbonell and Goldstein](https://www.cs.cmu.edu/afs/cs/Web/People/jgc/publication/MMR_DiversityBased_Reranking_SIGIR_1998.pdf) balance relevance and redundancy in retrieval. [Smith and Whitehead](https://www.pcgworkshop.com/archive/smith2010analyzing.pdf) visualize the distribution of generated levels to find gaps and bias. Their domains differ from product ideation. None establishes the best weights, humor mix or commercial potential of an idea.

| Question | Test and failure signal |
| --- | --- |
| Are decisions correct? | Enumerate all solutions in tiny packs with an independent reference implementation. Compare accepted, rejected and unknown plans. Include deliberately false claims, a missing build host, unavailable devices, conflicting requirements and a changed exporter. False rejection matters alongside false acceptance. |
| Is the generator reliable? | Run the roadmap's fixed 10,000-seed corpus across OS and architecture with broad, narrow and impossible profiles. Require zero hard violations and byte-identical replay. Record search nodes, exhaustion, latency percentiles and actual deck lengths so empty output cannot pass as success. |
| Does ranking add value? | Compare uniform valid sampling, preference weighting and weighting with a repetition penalty on the same pools. Plot mechanism by audience and tone by platform against reachable combinations. Track duplicate premises, concentration and missing categories separately for each profile. |
| Are recommendations useful? | Hide the algorithm label. Have independent developers judge fit and attempt the first slice on the stated hardware. Record completion, missing prerequisites, costs, time and disagreements. Evaluate fun separately with intended players or app users. A valid build can still be boring. |

Publish the inputs, decision traces and failures for synthetic fixtures. For opt-in studies report participant counts and uncertainty by participant and task. Repeated cards from a single session do not represent independent people.
