# From a kept idea to working software

Evidence review, 2026-12-23. All Ideate integrations below are proposals. This review checked published interfaces. No host was installed, account inspected, model benchmarked or integration certified. See the [research index](../research.md), [adapter plan](../harness-adapters.md) and [workflow](../harness-workflow.md).

## Where the work happens

A person should be able to browse a hundred cards on an airplane, keep one, then ask an agent at home to find out whether its central trick actually works. Only that selected idea needs to travel. The program can also stop at a folder containing a human-readable plan and replayable JSON.

| Choice | Who runs what | What leaves the machine |
| --- | --- | --- |
| Offline generator, default | Rust generates, validates, reviews and exports. No inference or account. | Nothing. No startup model discovery, remote fonts or update check. |
| Local assistance | An explicitly selected local runner proposes variations or renders a mockup. | Nothing in a verified offline configuration. Loopback alone cannot guarantee this. |
| Existing harness | The user's chosen host calls the CLI or local MCP server. Its enabled tools may research, illustrate, code and test. | The host may send inputs, tool results and workspace context to its providers. Show the handoff scope before sharing. |
| Repository handoff | Local Git can record the project independently. An authorized Git host operation can create a remote and push reviewed files. | Remote creation sends metadata. Pushing shares committed content and history. |

These are independent choices. A networked assistant can help design an offline game. A local model can suggest a cloud service only if the project constraints permit one. Keep the generator's runtime policy separate from the proposed product's requirements.

## Host evidence and expected entry points

The [Agent Skills specification](https://agentskills.io/specification) defines a directory, required metadata and Markdown instructions. It leaves execution, tool permissions, billing and user interfaces to each host. Maintain [one workflow](../../skills/ideate/SKILL.md) and generate only the host-specific packaging that testing demonstrates is necessary.

| Host and primary source | Candidate entry point after deliberate setup | First failure to test |
| --- | --- | --- |
| [Pi skills](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/skills.md) and [models](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/models.md) | `.agents/skills/ideate/SKILL.md`, then `/skill:ideate`. Try a locally provisioned llama.cpp model or configured Ollama endpoint. | A model can load the skill yet fail to call the CLI or honor structured output. Compare the actual tool transcript with the CLI fixture. |
| [Hermes Agent](https://hermes-agent.nousresearch.com/docs/user-guide/features/skills) | Install under the active Hermes skills directory or opt into a shared path via `skills.external_dirs`. Try `/ideate`. | Test a profile without the external directory and a session without terminal access. Never assume the host has the local binary. |
| [Codex CLI and IDE](https://learn.chatgpt.com/docs/build-skills) and [plugin packaging](https://developers.openai.com/plugins/build/skills) | Use `.agents/skills/ideate/` and `$ideate` or the skill picker. A plugin can package the workflow with tool instructions. | Test duplicate skill names and blocked subprocess execution. Check the source of the selected skill. |
| [Google Antigravity](https://antigravity.google/docs/skills/) | Use the workspace `.agents/skills/ideate/` and `/ideate` when slash invocation is enabled. | A remote session may see a repository skill without access to the laptop's executable or backlog. Test local and remote separately. |
| [Claude Code](https://code.claude.com/docs/en/skills) | Try `.claude/skills/ideate/SKILL.md` and `/ideate`. Plugin skills use `/plugin-name:skill-name`. | Check project trust, managed policy and the actual command name after plugin installation. |
| [Grok Build Terminal UI](https://docs.grok.com/build/features/skills-plugins-marketplaces) | Try `.grok/skills/ideate/SKILL.md` and `/ideate` with user invocation enabled. | Verify terminal discovery independently of the desktop app, consumer chat and API. Rights in one surface establish nothing about another. |

If the host cannot launch a local tool, offer an explicit file handoff of the selected idea. A model reading that file can critique it. Only a successful engine call can establish a new deterministic result. Never open a network port to bridge a remote session automatically.

## One card, several independent experiments

Consider a game about a municipal clerk who decides which laws of physics apply to each room. The play test is moving a parcel through three rooms using two rule stamps. A beautiful picture of the clerk answers a different question.

1. **Generate and review.** The offline engine supplies a plausible mechanic and compatible stack. Keep or Delete decides a card's fate. Undo covers the last ten decisions. Optional More like this explores related cards. A delayed image or research response cannot revive a deleted card.
2. **Ask for a variation.** Request a different failure condition while keeping the platform and scope. Validate the resulting proposal against the original constraints and preserve its parent ID. A plausible explanation cannot override an incompatible platform.
3. **Ask for a mockup.** Show the stamp controls, parcel and consequence in a single frame. Label it concept art. Keep it out of the default ranking and allow review to continue during generation.
4. **Ask for evidence.** Check engine export targets, input support and distribution requirements against primary sources. Record the exact version, date, URL, relevant claim, conflicting evidence and remaining uncertainty. Preserve the pinned pack and original card. A proposed catalog correction needs separate review and replay tests.
5. **Ask for a build.** Pass the selected card, approved changes, evidence and success criterion to a coding host. Have it implement, run and test the parcel puzzle, then iterate toward the agreed release targets. Report working builds, test logs and remaining gaps per target. Keep documentation, screenshots and runnable behavior distinct.

## Local inference without a new runtime requirement

For text, a candidate Rust adapter can query a preconfigured [Ollama model inventory](https://docs.ollama.com/api/tags), record the installed digest and request [schema-constrained output](https://docs.ollama.com/api/generate) with streaming disabled for a small bounded response. [Ollama's local-only mode](https://docs.ollama.com/faq) disables cloud models and web search. Verify with outbound networking denied, including the runner process. A local proxy may otherwise call a hosted service. Reject missing weights, unexpected redirects, malformed results, unsupported capabilities and expired deadlines without switching providers. Validate both structure and meaning in Rust.

For images, [stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp) documents a standalone `sd-cli` for Windows, Linux and macOS. Qualify an existing external executable and a user-chosen checkpoint. This keeps C++ inference outside the Rust application and avoids bundling model weights. Pass a fixed argument list directly, use a private scratch directory and validate file type, byte size and decoded dimensions before preview. Never execute text supplied by a card. Cancel or discard stale jobs, limit concurrent renders and let users clear previews.

Local generation may incur no provider fee. Hardware capacity, electricity, storage, runtime licensing, weight licensing and rights to distribute outputs still matter. Record model identity, runner version, prompt digest, dimensions, settings, optional seed and output digest in a separate attachment. Save the actual output for exact recall. A seed alone does not establish reproducibility across runners and hardware.

## Quota is a property of a route

Offer the current harness as a handoff destination where supported. Let the host own authentication, provider selection and metering. Never import session tokens, scrape quota displays or infer API credit from a subscription. [OpenAI distinguishes API billing from ChatGPT](https://developers.openai.com/api/docs/quickstart). [Claude Code distinguishes API usage estimates from subscriber usage](https://code.claude.com/docs/en/costs). A host's text allowance alone says nothing about image generation, web search or an external tool's separate account.

Show the destination, data scope, requested capabilities and whether cost is known. If the user specifies zero additional spend and the route cannot enforce it, leave the action pending or offer a verified local option. On quota exhaustion, missing credentials or unavailable tools, retain the card and return a clear status. Never silently retry through a paid API. A skill cannot guarantee that a separately configured host will refrain from cloud calls.

## Transport and repository boundaries

- Keep JSON over the CLI as the reference. Use [MCP stdio](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio) for clients that launch local subprocesses. Use only protocol messages on stdout. Return [structured results](https://modelcontextprotocol.io/specification/2026-07-28/server/tools) validated against an output schema and equivalent serialized text where required for compatibility.
- Pin the [MCP revision](https://modelcontextprotocol.io/specification/2026-07-28/basic/lifecycle) in interoperability tests. The 2026-07-28 revision uses per-request version metadata. The 2025-11-25 revision uses an initialization handshake. Test each claimed revision explicitly, including unsupported-version errors.
- Keep the generator tool set read-only by default. Keep build execution and publication in the authorized host. Treat imported packs, tool results, model text and web pages as untrusted data. Never derive permissions from them.
- Preview destination, owner, visibility, file list and branch. Support local initialization independently. [GitHub CLI](https://cli.github.com/manual/gh_repo_create) supports creating from an existing source directory and pushing separately. Only perform operations covered by the request. Check the staged contents and history for secrets, caches, large weights and unwanted assets. If creation succeeds and pushing fails, report the existing remote and resume from that point.

## Qualification plan

Publish a result for each host, OS, host version, skill revision, transport and model route. Record missing capabilities as untested or unavailable. Do not infer support from a slash command appearing in a menu.

| Experiment | Evidence required to pass |
| --- | --- |
| Replay the same fixture through the CLI, every claimed skill and two independent MCP clients | Same canonical card IDs, content and receipts after removing transport envelopes. Impossible constraints produce matching reasons. No fabricated fallback on missing binaries. |
| Exercise review with eleven decisions, ten undos, a restart and an in-flight preview | The oldest decision remains applied. No lost state or stale attachment. Only the explicitly selected retained card appears in the handoff. |
| Deny outbound traffic, remove credentials, then simulate missing weights, timeout and quota exhaustion | The offline deck works. Verified local jobs complete without egress. Each unavailable route fails visibly with zero paid retries or downloads. |
| Feed invalid JSON, contradictory stack claims, oversized media and instructions embedded in research | Reject invalid data. Observe zero unauthorized writes, host commands, external repositories or published issues. |
| Test a local build in a disposable workspace and simulate interrupted publication using a fake remote | Demonstrate a user-visible behavior test, inspect the file diff and verify retry creates no duplicate repository. Require a separately authorized live test before claiming remote support. |

For a usefulness study, randomize matched sessions across the offline deck, optional text assistance and optional images. Keep the starting cards and review time comparable, counterbalance order and hide provenance during independent feasibility review. Measure retained ideas that reach a working prototype, diversity of underlying mechanics, time to first working behavior, extra cost and invalid proposals. Report all assigned sessions including failed jobs, paired differences and uncertainty by participant. An increase in keeps without an increase in playable or useful outcomes may reflect presentation bias. Measure image latency, peak memory and cancellation separately on named hardware.
