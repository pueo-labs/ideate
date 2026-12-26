# How to keep an idea intact through a workshop

[Research library](../research.md) | [Earlier experiments](workshop.md) | [Implementation](../../src/local.rs)

Reviewed December 25, 2026. The test for a finished concept is whether each ingredient contributes to one coherent experience in the requested format. A person might want to use it, laugh at it, play it, share it or start a company around it. The original pair stays on the table throughout.

## Five decisions

| Area | What the sources suggest | What that means for Ideate |
| --- | --- | --- |
| Prompt | [Anthropic's prompting guide](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices) recommends separating examples from variable input and varying demonstrations. | A request for one replacement gets its own short task. The earlier prompt asked for five different approaches and at least two jokes even on a one-pitch retry. Keep examples of very different kinds of success in future trials. |
| Context | [Context engineering](https://www.anthropic.com/research/effective-context-engineering-for-ai-agents) treats attention as scarce and suggests fetching information when needed. | Give discussion and follow-up the actual brief, the target and the pertinent evidence. For a person's own idea the underlying roll supplies a platform only. Never inject its unrelated ingredients. Bigger windows alone cannot recover missing constraints. |
| Loop | [IBM's loop overview](https://www.ibm.com/think/topics/loop-engineering) and [Building effective agents](https://www.anthropic.com/research/building-effective-agents) put evaluation and stopping conditions inside the process. | Give the writer a concrete rejected attempt and the reason. Try one replacement per seat if the round fails. If the final case contradicts the description, allow one rewrite before dropping it. Invalid JSON and editorial repair have separate limits. Check cancellation during recovery. |
| Harness | [OpenAI's harness engineering report](https://openai.com/index/harness-engineering/) describes putting verifiable rules in the environment. [Anthropic's evaluation guide](https://www.anthropic.com/research/demystifying-evals-for-ai-agents) distinguishes a run from its outcome. | Rust owns the card, selection, evidence checks, cancellation and storage. The model proposes meaning. An excerpt can be checked against the text, but only a reviewer can decide if it really represents an ingredient. Rechecking numbers with the same model is fallible. No invented source or guarantee. |
| Graph | [LangGraph's graph engineering discussion](https://www.langchain.com/blog/3-years-of-graph-engineering-with-langgraph) describes explicit state and conditional transitions. | Keep the graph in Rust. Fan out independent pitches, join before judging and fan out again for independent marks. Collapse duplicate actions before voting. Only then allow a sequential discussion. Keep the author last. No extra orchestration service is required. |

These are engineering choices to test. Recommendations for coding agents or a different model do not establish that a local creative workshop produces better ideas.

## What runs

~~~mermaid
flowchart TD
  A[Offline deal or personal brief] --> B[Study the subjects]
  B --> C[Independent pitches]
  C --> D[Collapse identical actions]
  D --> E[Read each anonymously]
  E -->|No usable pitch, once| C
  E -->|Fails again or below threshold| X[Leave the idea unsaved]
  E -->|Winner| F[Optional discussion and author response]
  F --> G[Design and write one concept]
  G --> H[Review the whole case]
  H -->|One targeted rewrite| G
  H -->|Still fails| X
  H -->|Accept| I[Concept and optional mock image]
  I --> J[Optional Markdown handoff]
~~~

The single local Codex request has a separate five-minute limit and uses the local provider. It does not run this full graph. An external harness using the portable skill controls its own calls. Multiplayer remains a proposal. A future Party can exchange approved pitches and objections at the joins, keeping raw files and credentials on their owners' machines. Votes belong to people.

## What to measure next

In the older 40-card review folder, seven opening scenes mention Tuesday and seven taglines mention a stranger or strangers. The featured ledger's worked example says 60 plus 30 percent is 84. It is 78. Those are observations about one old batch. They motivate a diversity check and a consistency check. They don't justify banning a weekday or a setting.

1. Keep a fixed mix of games, retro targets, apps, tools, devices and services. Include third ingredients, narrow filters and user briefs. Record seed, index, filters, team, model, quantization, time and prompt revision. Use an isolated profile and count every attempt, including empty results.
2. Compare two executions of the same brief. Show the ingredients, hide the writer and version, randomize sides and allow a tie or two misses. [Shi and colleagues](https://arxiv.org/abs/2406.07791) describe position effects in model judges. Reversing a sample helps detect order effects.
3. For each ingredient, write down its contribution. A concept can supply a method, a motive, an example with specific inputs, a setting with consequences or a punchline. Check whether the result is possible in the requested format. Replay one example and reconcile quantities. Record what someone would tell a friend tomorrow.
4. Check the whole session for repeated interactions behind different titles. [Doshi and Hauser](https://arxiv.org/abs/2312.00506) observed greater similarity across AI-assisted stories. That finding suggests a test for this deck. Exact duplicate removal alone misses paraphrases.
5. Compare discussion on and off at equal budgets. Count a useful intervention only if it catches a specific mistake or changes a decision in the final idea. Track accepted ideas per minute, time to the first interesting line and next-day recall alongside model scores.

Protocol fixtures cover duplicate proposals, disagreement, a wrong format despite high marks, a contradictory final review followed by repair, and cancellation. They test routing. A fresh blind human comparison of outputs is still outstanding.

## Compare discussion on and off

The [paired check](../../src/local/paired.rs) uses the original four writers. It deals three fixed briefs from deck 3, seed 92, including a Go desktop productivity app, a three-ingredient NES game and a hosted service. Each runs the study, pitches and scoring once. Both drafts receive the same winner, research, objections and constraints. Only one gets the live discussion. The order alternates. The two generations can still differ by chance.

Ordinary tests use scripted loopback responses. They check that the drafts share a winner, only one includes a discussion and a missed round stays visible. They never start a model. To opt in to a live run with a downloaded local model, set `IDEATE_COMPARE_MODEL` to its full `llamacpp:` name and `IDEATE_COMPARE_DIR` to a new directory under an existing parent. Leave `IDEATE_RESEARCH` unset. The following command loads the selected model once and can use substantial GPU memory.

```sh
cargo test --locked --lib --features local-ai local::paired::live_comparison -- --ignored --exact --nocapture
```

Read each `review-*.md` before opening its `key-*.json`. The labels are randomized independently of generation order. The key records the model, team, original card, selected pitch, timing, outcomes and failures. Record the Git revision alongside your results. Do not put the key in a public folder if the model's output is private. Nothing goes on the shelf. This short exercise can identify failure modes. It cannot establish that one treatment is generally better.

## Compare teams and repeat a run

Use the same opt-in command above with `IDEATE_COMPARE_TEAMS=1`. It deals a self-hosted service, a cloud service and an NES game. Three teams per card share the first study. Each writer proposes five pitches. Scores are anonymous, and the lineup has no scoring bonus. The first run writes out the original team's winners and one business alternative in full. The other records stop after selection.

Use `IDEATE_COMPARE_TEAMS=fresh` with no replay directory for six full workshops. The originals and Open for business try service cards 5, 7 and 11 from deck 3, seed 9103, sharing a study per card. The run checks a 25 minute budget at stage boundaries. A separate reader replays each otherwise accepted service example against its own rules. A contradiction needs an exact quote and an explanation before it can trigger revision. Check the arithmetic and timing yourself when reviewing the saved cases.

Use `IDEATE_COMPARE_TEAMS=unseen` for the same two lineups and time budget on service cards 14, 19 and 23. Once you have tuned against these cards they are regression cases. Choose new indices for another blind comparison.

The service shortlist gives each writer one chance before taking second choices, up to eight reviews per round. The second reader sees the brief and the actual experience without the summary, first score or writer. It compares the benefit to an existing workaround and checks who bears the cost of a mistake. Inspect `adoption` in the comparison log for rejected alternatives as well as survivors. A keep outranks a repair. A repair can still go to discussion with a concrete change. The finished draft must earn a keep in its own review. These are judgments from the same model, so check them against the underlying case.

Set `IDEATE_COMPARE_TEAMS=services` to limit the exercise to the two services. For a second pass, set `IDEATE_COMPARE_REPLAY` to the first directory and choose a fresh output directory. This checks the model and card receipts, reuses the studies and runs full reviews for all nine workshops. The first pass has a 15 minute budget and the replay has 25 minutes. Both check at stage boundaries, so a request in flight can run longer.

Look at the actual decision and result in each winner. Would removing one ingredient change anything? Would the operator be able to obtain the input? Can the player make that move with the target controls? Read the final checks and compare the example with the end conditions. The screening log records the reader's decisions, including misses. When a reviewer paraphrases its evidence, a separate pass sees only the experience and looks for verbatim excerpts. It cannot change a score or reverse a rejection. The service review also checks for an operational blocker, a host action and a delivered result. An automatic draft that fails after revision can try one qualifying runner-up. Explicit picks and the original discussion experiment keep their chosen pitch. Read the saved verdict to see which pitch was used. Render the finished notes with the local artist separately and inspect the actual interface or playfield. Generated images can contain incorrect labels.
