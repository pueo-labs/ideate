# From one kept idea to a working project

[Discovery](discovery.md) | [Skill](../skills/ideate/SKILL.md) | [Adapters](harness-adapters.md) | [Integration evidence](research/integrations.md)

The Rust generator supplies the card. The chosen harness can research, plan and implement it using the tools available in that session. The following is a workflow for the agent. Running a roll or requesting a brief alone does not start a build.

## 1. Preserve the idea

Start from the selected card. Keep its title, pitch, audience, action, consequence, first experiment and route together with the seed, index, options and available version information. Keep the original separate from new proposals. A person who asks for a specific saved idea should never get a different card because a catalog changed.

```sh
ideate collection --format json
ideate routes --format json
ideate roll --count 10 --seed 42 --format json
ideate brief --seed 42 --index 0 --format json
```

These are independent examples. The brief refers to the first unfiltered roll with seed 42. A saved card may have different inputs. Compare the regenerated content before using it. If exact replay is unavailable, work from the preserved card and explain the gap.

**Example.** In *Terms and Conditions Apply*, unlimited arrows come with a wolf every thirty seconds. The fun is discovering how to use the penalty against a stronger enemy. Preserve the bargain, the warning and the chance to exploit it. Cut the second dungeon, character editor and elaborate art first. Ask the user only about decisions that change the product, such as whether both mobile stores are required.

## 2. Research the actual build on the day it starts

A catalog entry gives a plausible direction. It cannot certify current releases, license terms or this project's interaction on a specific device. Begin with the exact uses of the chosen stack. A turn-based text game and a 3D editor need different evidence even when both use Rust.

| Question | Evidence to capture | Decision it changes |
| --- | --- | --- |
| What is current and compatible? | Dated stable release pages, maintenance status, dependency compatibility tables, migration notes, local compiler and SDK output, existing manifest and lockfile | Select a supported combination and explain any difference from the newest release. Separate prereleases. |
| What must run where? | OS and architecture, build host, SDK, compiler, packaging and signing requirements, hardware and minimum device capabilities | Separate a supported library target from a distributable product. |
| Which practice applies to this feature? | Version-matched documentation, an upstream example and a small executable countercheck | Pick the time model, input method, persistence boundary or concurrency strategy. |
| What could invalidate the choice? | Dependency tree, known advisories, asset and model licenses, permissions, network behavior, recurring cost and missing infrastructure | Drop a dependency, narrow the experiment or offer a compatible alternative. Honor hard constraints. |
| How does it compare? | Try one relevant alternative on the same action and target. Compare startup, artifact size, latency, reliability or development effort where material. | Explain what would justify switching, including the cost of changing an existing project. |

For the wolf game on Rust and Bevy, check [Bevy releases](https://github.com/bevyengine/bevy/releases), [platform setup](https://bevy.org/learn/quick-start/getting-started/setup/) and the [fixed timestep example](https://bevy.org/examples/movement/physics-in-fixed-timestep/). Check the [touch API](https://docs.rs/bevy/latest/bevy/input/touch/index.html) against the exact resolved release and enabled features before promising phone controls. Check the [Android NDK route](https://doc.rust-lang.org/rustc/platform-support/android.html) and [iOS SDK targets](https://doc.rust-lang.org/rustc/platform-support/apple-ios.html) independently. A fixed update schedule is one candidate for making the wolf timer consistent across render rates. Explicitly decide whether the clock stops when paused. Test that decision on a real device.

When online, record the exact page or release tag, retrieval date and relevant version for each claim. Distinguish documented support, local observation, design judgment and unresolved risk. If sources disagree, record the conflicting versions and reproduce the relevant behavior. Offline, use the available lockfile, local docs and fixtures. Flag every remaining currency or compatibility question.

## 3. Leave useful evidence in the project

For an expanded project, tailor these files to the requested scope. Use existing conventions where available. The paths refer to the selected project's workspace.

- **README.md** should explain the experience in one paragraph and give verified setup, run, test and recovery steps. Mark untested platforms.
- **docs/research.md** should index focused notes under **docs/research/**. For each consequential choice record the question, date, sources, competing options, observed result, decision, uncertainty and what would change it. Include reproduction steps and failed experiments. Avoid a list of links without conclusions.
- **docs/research/compatibility.md** should record latest stable, selected and actually tested versions separately for each component. Include target, host, flags, reason for pinning and upgrade trigger. Keep a lockfile where the ecosystem supports it.
- **ROADMAP.md** should start with the smallest working behavior and its acceptance test. Order later milestones by unresolved risk. Include issue drafts with reproduction steps, dependencies and pass criteria where requested.
- **Test evidence** should identify revision, inputs, machine, commands, pass or failure, and untested cases. Keep only the selected idea and its provenance in the project. Leave the rest of Collection private.

A useful first research note might ask whether rendering affects the wolf's arrival. Propose running the same ninety seconds of simulated play at 30, 60 and 120 rendered frames per second with one ten-second pause. Require three arrivals at active seconds 30, 60 and 90 and no spawn during the pause. This is a proposed experiment. Record measured traces only after running it.

## 4. Build and verify when requested

1. Inspect the authorized workspace and preserve unrelated work. Establish a baseline. If a build is requested, proceed through implementation and verification without stopping at the plan.
2. Implement the central action, feedback, consequence and retry together. For the wolf game, accept the contract, fire, see the warning, dodge, cause the wolf to hit an enemy and restart. Test that declining the deal prevents the penalty.
3. Add repeatable unit and integration tests. Exercise the installed product on each available target, including keyboard or touch access, resize or suspend, failure recovery and an offline launch where promised. Separate simulator, real hardware and compilation evidence.
4. Run project formatting, lint, tests and coverage. Respect the repository's gates, including at least 80% coverage where required. Report metric, scope and gaps. Inspect failures, fix them and rerun. Confirm CI status on the exact revision. Mark missing workflows or unavailable runners as unverified.
5. Compare the result to the original promise. A screenshot can show the warning. A playtest can show whether someone understands the bargain and uses the wolf deliberately. Record both observations separately.

For a Rust application with a checked-in lockfile, [Cargo's dependency view](https://doc.rust-lang.org/cargo/commands/cargo-tree.html), [Clippy](https://doc.rust-lang.org/clippy/usage.html) and [locked tests](https://doc.rust-lang.org/stable/cargo/commands/cargo-test.html) provide a starting point. Adapt features and test commands to the project. Test mutually exclusive backends independently.

```sh
cargo tree --locked -e features
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

## 5. Hand off deliberately

Local Git, a remote repository, a push, live issues and publication are separate effects. Perform the ones the user requested. Confirm the intended owner, visibility and destination from the request or existing settings. Inspect staged files and history for private context, credentials, generated caches and large weights. [GitHub CLI](https://cli.github.com/manual/gh_repo_create) can create from a local source and optionally push commits. If creation succeeds and the push fails, retain the remote identity and resume instead of creating a duplicate.

End with the working path, the exact behavior exercised, the evidence location and remaining risks. Label mockups, model-generated variations and unverified claims clearly. A host's quota or connectivity failure leaves the selected card usable offline.
