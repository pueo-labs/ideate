# Connecting Ideate to a coding agent

[Portable skill](../skills/ideate/SKILL.md) | [Loop test skill](../skills/ideate-loop-test/SKILL.md) | [Build workflow](harness-workflow.md) | [Integration research](research/integrations.md)

Use the main Ideate skill for discovery and the Rust engine for reproducible results. The focused loop-test skill starts from a selected brief and checks a causal model, failure and one-variable constraint experiment; no engine or additional model call is required for a paper witness. The skill does not claim a completed game or a real playtest. The skill directory in this repository is source material. A host must discover it and be able to reach the executable, server or a selected card file. A remote agent may have none of the files on your laptop.

## Cold start

Read the portable skill and run `ideate version --format json` inside the host. Check the program and capabilities before using new options. On Windows a scripted isolated directory contained one staged Ideate skill and a PATH pointing at the built CLI. The capability receipt identified the build without creating a profile. This checks file layout and subprocess discovery only. Each real host must still demonstrate skill selection and permission handling.

### Windows check on 2026-12-28

A fictional game club asked for eight C64 draws and chose draw 5, counting from zero. The test used temporary directories and locally installed binaries. The earlier [host trials](#what-has-been-tried) covered a different scope.

| Boundary | Fresh check | Remaining limit |
| --- | --- | --- |
| Codex CLI 0.180.0 | The local app server returned zero Ideate matches for an empty workspace. With the two folders staged in `.agents/skills`, `skills/list` returned both enabled at repository scope and both paths resolved inside the workspace. | Discovery only. No model turn, plugin install or live tool invocation. |
| Claude Code 2.1.358 | `claude plugin validate --json skills` and `claude plugin validate --json .claude-plugin/marketplace.json` succeeded on a local copy. A nonexistent manifest returned an error. | Manifest validation only. No installation or skill execution. |
| Executable discovery | The installed command on PATH rejected `version`. The current build at a trusted absolute path returned a capability object. | Check exit status before parsing. Keep the same executable for CLI and MCP. No changes to the installed copy. |
| Ideate subprocesses | Both transports returned identical cards, a seven-attempt hunt with no shiny, and the same selected receipt. The CLI wrote the selected handoff to stdout. | Direct stdio fixture. No model, billing check or proof of network isolation. |

Run `cargo test --locked --test contracts portable_marketplace` to check the manifest paths and all packaged skill headers. The recorded host discovery receipts cover the original two skills only; the added loop-test skill needs separate invocation and behavior validation. Run `cargo test --locked --test contracts cold_mcp` to replay the subprocess test. The latter sends an unsupported protocol version, recovers with discovery, lists tools, deals the deck, rejects a zero-attempt hunt, retries with seven attempts and replays the selection on the same connection. It compares structured results and JSON text with CLI output. Neither test requires a host account. No other harness was qualified in this check.

## What has been tried

On 2026-12-25 four agents went through the whole round trip on Windows: find the skill, deal cards over MCP, save one with the command line, leave a write-up that breaks two rules, read why it was refused, fix it and save it.

| Host | Version | How it reaches the MCP tools |
| --- | --- | --- |
| Codex CLI | 0.179.0 | Directly |
| Claude Code | 2.1.358 | Directly |
| Pi | 1.12.0 | Through its code tool. Set `"exposure": "direct"` for the server in `mcp.json` to offer them directly |
| OpenCode | 2.0.27 | Through its code tool |

**A fixed script played the model.** So this shows that the connection, the skill, the commands and the refusals work. It does not show how well a real model follows the skill. Codex with a local Qwen4 did load the skill, and when the engine was out of reach it said so and made nothing up.

Hermes found the skill but never connected to MCP, because its own Python packages failed to load from the long test path. Antigravity and Grok Build have not been tried. They only run on a paid account.

**Dream ideas.** In Settings > Agent, pick one member of the current team. The local CLI gets one fixed deal and the lead's profile. It simulates the other writers as critics in the same request. The pitch must show the lead's choice and its cost. A second, fresh CLI session sees the product, example and roster priorities without the selected seat. It must match a decision to the intended profile, quote the pitch and check what changes if each ingredient disappears. Only then can normal shelf validation save a card. Both sessions share a deadline and a model. They can share a blind spot too.

In an early comparison on one Linux service, Sterling favored a confirmed ledger over early notices. Hush favored narrow disclosure over reach. The reader identified both, yet the first design still worked without its dragon motif. That prompted the removal test. A profile match alone does not establish that the combination works. On a stricter rerun the reviewer attributed Sterling's ticket reminder to Morse and recognized Hush's single-use disclosure. The latter initially failed because the reviewer quoted the walkthrough. A saved replay after accepting quotes from any of the three reviewed fields admitted Hush and still rejected the mismatch. These are two leads on one deal. Compare fresh deals and keep rejected cases in the count.

**An agent instead of a local model.** Open **Settings > Agent > Copy workshop instructions**. It copies a request to run the whole workshop on one card and leave the result with `ideate annotate`. From 0.2.0 on, such an idea goes on the shelf and the app picks it up while it is open. Ideate never overwrites or deletes it. The copy button leaves the decision to run it with you.

**Local launch preview.** With llama.cpp connected and background work paused, **Settings > Agent > Ask Codex for one idea** runs the installed CLI once with a temporary profile and working folder, a read-only sandbox, web search disabled and a loopback provider. Ideate accepts one JSON answer for the card it dealt and applies the usual note checks. In a Windows command-line trial, Codex CLI 0.180.0 with local Qwen4 returned a wedding planning app that passed the checks. This trial covered one synthetic card and did not exercise a subscription or any other host.

Things to know on Windows:

- An agent's shell may find an older Ideate first. If it does not know a command from the skill, update it.
- Cards saved with `>` in Windows PowerShell work from this version on. Before, Ideate refused them.

## Setup for each host

Documentation reviewed December 23, 2026. A documented path only tells you how to load the instructions.

| Host | Candidate location for the `ideate` folder | Explicit invocation |
| --- | --- | --- |
| [Pi](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/skills.md) | Project `.agents/skills/` | `/skill:ideate` |
| [Hermes Agent](https://hermes-agent.nousresearch.com/docs/user-guide/features/skills) | Active profile's skills directory or configured `skills.external_dirs` | `/ideate` |
| [Codex CLI or IDE](https://developers.openai.com/codex/skills/) | Project `.agents/skills/` | `$ideate` or skill picker |
| [Antigravity](https://antigravity.google/docs/skills/) | Workspace `.agents/skills/` | `/ideate` with slash invocation enabled |
| [Claude Code](https://code.claude.com/docs/en/skills) | Project `.claude/skills/` | `/ideate` or the plugin's namespaced command |
| [Grok Build terminal](https://docs.grok.com/build/features/skills-plugins-marketplaces) | Project `.grok/skills/` | `/ideate` with user invocation enabled |

**As a plugin.** The repository is also a plugin marketplace with three packaged skills: `ideate`, `ideate-character` and `ideate-loop-test`. The original two skills were installed from a local copy into empty settings folders in Claude Code 2.1.358 and Codex CLI 0.179.0 on 2026-12-25. Host discovery and behavior for the added loop-test skill remain unqualified.

```sh
claude plugin marketplace add pueo-labs/ideate && claude plugin install ideate@ideate
codex plugin marketplace add pueo-labs/ideate && codex plugin add ideate@ideate
```

The plugin holds instructions only. It has no hooks and starts no server, and Ideate itself is installed separately.

**As a folder.** Install the whole folder deliberately, keeping `SKILL.md` directly inside `ideate/`. Check which copy the host loaded. Follow the [Agent Skills format](https://agentskills.io/specification). A host plugin can package the skill and a server configuration. Distribute only tested manifests and identify which host version each supports. CLI users can skip skill installation entirely.

## Connecting the engine

**Shell access.** Run the executable directly with an argument array. Parse JSON only after checking the process status. Keep diagnostics separate. This is the baseline fixture.

```sh
ideate roll --count 10 --seed 42 --format json
ideate brief --seed 42 --index 0 --format json
```

**Local MCP.** Configure a stdio server in a compatible client. Use the trusted absolute path to the Ideate executable as the command and `["mcp"]` as its arguments. The equivalent launch is `ideate mcp`. Use the host's own configuration format. No HTTP listener or model credentials are needed by the engine.

| Tool | Example arguments | Result to inspect |
| --- | --- | --- |
| `ideate_routes` | `{}` | Available implementation routes and their limits |
| `ideate_roll` | `{"seed":42,"count":10}` | Compare the cards with the CLI fixture |
| `ideate_hunt` | `{"seed":42,"max_attempts":12000}` | Report the outcome even when there is no shiny |
| `ideate_brief` | `{"seed":42,"index":0}` | Compare the selected card with the original roll |

Use `kind`, `platform`, `language`, `stack` and `capability` to narrow routes. Roll, hunt and brief also accept `tone` and `start`. Carry the same selectors into the brief to preserve the original choice.

Read [tools/list](https://modelcontextprotocol.io/specification/2026-07-28/server/tools) before calling. Respect advertised fields and bounds. Use `structuredContent.data` on success and surface tool errors. Compare the underlying payload rather than the transport envelope. The four tools are read-only. Collection changes, starting a build and creating a repository belong outside this server. For filters or hunt sizes unavailable in a client, use the matching CLI call or explain the limitation.

**File handoff.** A selected card and its constraints suffice for a planning session on another machine. Share only the agreed material. Treat generated text as untrusted input. File access alone cannot establish a new roll.

## Providers and testing

The host controls its credentials, model, quota and network use. A [Pi local model](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/models.md) is one candidate. Local text, local image generation, hosted search and coding access are separate capabilities. Test offline use with outbound traffic blocked. Report unavailable tools or exhausted quota without downloading weights, switching providers or spending money automatically.

For each host record date, OS, executable version or commit, host version, skill source, transport, model route and observed results. Check discovery, the two fixture commands, an impossible filter and missing binary handling. Exercise a real Keep, restart and Undo in Ideate separately. Hand off only the selected card and run one authorized build in a disposable workspace. Verify that missing credentials and offline failures leave the selection intact. Test protocol compatibility with independent clients before advertising it. See the [qualification matrix](research/integrations.md#qualification-plan).
