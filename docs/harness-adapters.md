# Harness adapters: local-first, design-stage

The portable [Ideate skill](../skills/ideate/SKILL.md) packages the workflow once. A user installs it deliberately; there is no auto-install, model provider configuration change or blanket permission. Current upstream docs were checked December 23, 2026. Integration smoke tests are outstanding; command below refers to each host's documented skill mechanism, not a released Ideate integration.

| Host | Documented entry point | Planned Ideate adapter |
|---|---|---|
| Google Antigravity | Agent skill named `ideate` in a configured workspace/user skill directory; the slash command is `/ideate`. Legacy IDE workflows also support slash names. | Prefer the skill mechanism; optionally a thin workflow shim if needed. User types `/ideate`, reviews candidates, chooses one, and separately asks to build. |
| Pi | Discover skill under `.agents/skills/ideate/SKILL.md` or configured skill locations; explicit `/skill:ideate`. | Same portable skill. Optional Pi prompt template can alias `/ideate` after a real test, not a requirement. |
| Claude Code | `SKILL.md` under supported skills directory, typically `.claude/skills/ideate/`; invoke `/ideate`. | Same skill, no model/provider assumptions. |
| Codex | Supported skill discovery, manual invocation via `$ideate` or skill picker; plugin packaging optional. | Same skill; use the local CLI as a tool, without requiring network. |
| Other local harnesses | Shell/subprocess or Rust library; optional local MCP stdio server after implementing and testing. | Pass bounded JSON request and consume typed JSON/JSONL result, exact exit statuses and stderr diagnostics. |

## Local harness path

For users wanting no provider charges, the standalone generator is the stable path. An external Pi session can optionally connect to an already installed local model server; Pi's official docs describe direct llama.cpp integration and compatible endpoints for Ollama, LM Studio and vLLM. Pick a local model/tool only if already available and suitable, with user control of model configuration. No assertion that every model handles coding accurately, no automatic model download or provider selection, no paid fallback, and no hidden network dependency in Ideate. Hardware/energy costs and model license remain the user's consideration. If research is permitted, use freely accessible primary sources; if offline, report freshness limits. Paywalled, remote-only and paid sources are not required.

## Acceptance

Test one concrete flow from each qualified entry point: discover the skill, generate a seeded batch with explicit constraints, validate and classify, keep/cull/lock/reroll, export ten retained ideas, expand one locally, then build only that one after explicit instruction. Use the same JSON fixture from CLI and host, test local-only with a suitable existing model, capture tool invocation and result schema, ensure no network/paid fallback and that no unintended repository/file writes occur. Record host version, operating system, exact invocation, model/source type, failures and recovery. Do not claim support merely because the host recognizes Markdown.

Primary references:
- [Antigravity agent skills](https://antigravity.google/docs/skills/), [slash commands](https://antigravity.google/docs/slash-commands/), [IDE workflows](https://antigravity.google/docs/ide/workflows/), [workflow-to-skills migration](https://antigravity.google/docs/migration/workflows-to-skills/)
- [Pi skills](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/skills.md), [Pi local model configuration](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/models.md)
- [Claude Code skills](https://code.claude.com/docs/en/skills)
- [Codex skills](https://learn.chatgpt.com/docs/build-skills), [OpenAI skill authoring](https://developers.openai.com/plugins/build/skills)
- [Agent Skills specification](https://agentskills.io/specification), [MCP tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
