# Optional agent-assisted expansion

Ideate is useful without a model. A harness can optionally become a research and planning collaborator, not a hidden dependency.

## Skill contract (proposed)

**Use when:** a user wants ideas to explore, a portfolio of candidates, or a retained idea developed into an implementable plan.

1. Establish requested project scope: app/game/tool, target platform, language/stack constraints, cost/dependency budget, offline/network requirements, intended audience and desired product outcome.
2. If sufficient, run the local generator and read structured output. If the user volunteers relevant interests, project context or asks to use a specific document, a harness may also propose tailored candidates; never scan private repos, chat history, files or connected services by default. All harness proposals remain distinct from deterministic programmatic generation and pass the same constraints.
3. Present a small ranked/diverse batch; let the human or authorized agent keep, cull, defer or lock and reroll. Do not pressure adoption. Keep a local backlog; export only when requested.
4. For a kept concept and an explicit request to expand it, ask only materially important unresolved questions (e.g. supported OS, deployment boundary, paid dependency, license, collaboration model). Use reasonable defaults for low-consequence facts and disclose assumptions.
5. Research current primary sources for platform/stack fit, alternatives, best practices, compatibility, security, licensing and testing. Record evidence date, URL, version where relevant, countercases and gaps. Separate validated facts from suggestions and unverified marketing claims.
6. Produce a local, inspectable brief: value hypothesis and target user; what existing approaches miss; product experience; credible technical architecture; constrained cost/dependency/rights profile; first vertical slice; tests and release acceptance; roadmap; research record; draft issue bodies. A project is not complete because its README looks impressive. Prefer proven functionality, real user-visible capabilities and actual validation.
7. Stop at draft or approved local artifact. Creating/publishing a repo, writing external issues, downloading or executing tools, ordering services, spending money or changing user environments is a separate action requiring explicit authority.

## MCP tool surface (proposed)
- `ideate_roll`: constraints, explicit seed, count (bounded), pack ID/digest, preferences -> idea batch with schema and status.
- `ideate_reroll`: full original card, locked fields, requested field, deterministic event index -> proposed card + diff + constraint result.
- `ideate_validate`: a supplied card/constraints -> validity and reasons; no generation or writes.
- `ideate_brief`: retained card -> deterministic template brief, not live research.
- `ideate_review`: optionally manage local queue state with explicit queue ID and action. Read-only by default, write only when requested, no external storage.
- `ideate_packs`: list locally available versioned packs and evidence metadata. No auto-install.

MCP adapter should use standard stdio transport and return schema-conforming structured results; no provider or model calls from the server. Respect current protocol version/metadata and client negotiation. Explicit result sizes, request bounds, visible errors, no arbitrary tool execution or shell evaluation.

## Harness research output
A separate `expanded-brief` record references immutable original idea ID, seed/pack receipt where present, user-approved constraints, researched claims with source/date and fact-vs-interpretation markers, decisions and open questions. Versioned local JSON and Markdown export must not amend or re-label the deterministic core receipt. Owner-defined approval controls remain independent of generated instructions.
