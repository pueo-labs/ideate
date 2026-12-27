# Would someone switch to this service?

[Research library](../research.md) | [Workshop experiments](workshop-engineering.md) | [Harness trials](../harness-adapters.md)

Suppose a clinic has a cancellation. A receptionist usually calls down a list. Offering the slot to willing patients could save calls. Automatically moving another patient's appointment could cost them a day's wages. The distinction turns on who can say yes and what happens when someone declines.

## What Ideate does today

The [local workshop](../../src/local.rs) sends up to eight qualifying service pitches per round to an [operator review](../../src/local/adoption.rs). Each writer's best candidate gets priority over second choices. The model sees the brief, platform, operator, action, rules and example. It gets neither the author's name nor the first reader's marks.

The reviewer must identify the current workaround, a decision that improves and who bears the cost of an error. A repair needs a specific change. A keep outranks a repair. The workshop checks the finished service again because a rewrite can introduce a new permission or cost. It allows one corrective rewrite, then drops a draft that still fails. A keep is a prediction about a pilot.

The desktop tracks two different kinds of feedback.

- [Interest](../../src/later.rs) starts with a like. After 48 hours the oldest eligible like can come up again. The tally separates raw cards from finished ideas at answer time. A negative answer removes that card from both lists of [taste examples](../../src/pantry.rs). Writers get examples only after three usable likes, with at most six kept and six passed over.
- [Editing](../../src/local.rs) preserves the visible conversation. Undo removes the reverted change and subsequent questions about that version from the next prompt. Up to six active turns remain.

## Engineering proposals

| Published practice | Experiment for Ideate |
| --- | --- |
| [Pi reconstructs the active branch](https://docs.earendil.com/pi/latest/how-pi-works). Its [event stream](https://docs.earendil.com/pi/latest/json) distinguishes a finished attempt from a settled run. | Give each revision a parent ID. Replay two undos and a different edit after reopening. Check the prompt against the restored branch and count one terminal outcome across retries. |
| [Hermes snapshots a bounded memory at session start](https://hermesagent.com/docs/user-guide/features/memory) and searches older sessions separately. | Pin the selected example IDs for one workshop. Apply new answers on the next deal. Check that a mid-round change cannot give competing drafts different feedback. |
| [Zep's temporal graph](https://arxiv.org/html/2501.13956v1) links facts to source episodes and separates when a fact held from when the system learned it. | Link local feedback to the exact card revision with event and recording times. Replay a Monday like and a Wednesday decline recorded Thursday. Wednesday's run still sees the like. Thursday's sees neither a like nor a pass. |
| [Context engineering](https://www.anthropic.com/research/effective-context-engineering-for-ai-agents) describes fetching details on demand. [Evaluator loops](https://www.anthropic.com/research/building-effective-agents) work best with clear criteria and measurable gains. | Test a shorter repair prompt carrying the brief, failed step and relevant rule. Recheck the whole example afterward. Count fixes that preserved both ingredients and new errors introduced by the edit. |

## Proposed evaluation

1. Freeze a set of unseen briefs, studies and candidate pitches. Compare the current review with one change at a time. The existing [team replay](../../src/local/paired.rs) reuses studies and generates fresh pitches, so it cannot isolate a reviewer change on its own.
2. Change only how the clinic fills a slot. Expect a keep if the patient accepts an offer, a repair if acceptance is required but the patient has no way to reply, and a rejection if the clinic forces a move. Inspect false rejections as well as harmful approvals.
3. Follow [agent evaluation guidance](https://www.anthropic.com/research/demystifying-evals-for-ai-agents) with repeated trials and human review of outcomes. Hold model, team and budget fixed. Randomize sides, hide versions and allow ties or two misses. Report useful drafts per attempted brief, including empty rounds, plus calls and elapsed time.
4. Measure likes per card shown, follow-up answers per card due and renewed interest per answer. Leave silence unknown. Evidence of adoption would require observing a consenting clinic use the service again. Compare calls per filled slot and unwanted moves with its previous process.

## Local calibration on December 26

We replayed 21 saved cases against the same local Qwen4 35B A3B BF16 server. Six initial finalists, six alternatives, three finished drafts with known problems and six editorial examples gave us both weak and promising cases. The service reviewer saw each in isolation. The team did not regenerate the proposals.

| Review | Keep | Repair | Reject |
| --- | ---: | ---: | ---: |
| Ask for the smallest improvement | 5 | 16 | 0 |
| Require a concrete blocker before asking for a repair | 10 | 11 | 0 |
| Also supply the finished audience and omit absent fields | 15 | 5 | 1 |
| Also classify the affected person's control separately | 14 | 4 | 3 |

The second reader sometimes treated a null operator field as evidence that a pitch lacked an operator. On the third pass, all six editorial examples received a keep. Two flawed finished drafts did too. The reader accepted an involuntary keyboard pause and overlooked a conflicting runtime. The fourth pass rejected two of the three flawed finished drafts, kept the runtime mismatch and flagged the lost reservation privilege in one editorial example. Five of the six editorial examples still received a keep. The table shows the raw votes. The selector also excludes any imposed intervention regardless of the vote. Language and example checks operate separately.

In a separate five-case check, the first reader identified three forced interruptions and allowed two optional prompts. A game review found that a proposed sorting game penalized rejecting flawless panels while making every panel flawed. It quoted the actual rule and suggested adding some flawless panels. Its attempted playthrough also made a scoring error, so inspect both the quoted rule and the proposed fix.

The operator review alone is insufficient. Each configuration had one pass, the cases informed the changes, and the editorial examples are judgments. These results describe prompt behavior on this set and cannot establish an improvement on new ideas.

## Checking each ingredient

The [contribution check](../../src/local/contributions.rs) gives each required ingredient a separate reading of a finished proposal. It asks what behavior transfers and which decision, risk or outcome would vanish without it. The writer's explanation is a hypothesis. Only a span from the pitch, rules or worked example counts as evidence. The reader may supply a second excerpt so two readers can choose different evidence when the idea is tightly integrated. The check recovers the original typography before display. A missing role triggers the existing bounded rewrite. A person's own request skips the unrelated seed ingredients.

Five variations ran on the same nine cases, each with two ingredients. The first prompt accepted one of six editorial examples. The last accepted five of six. Both questioned a phone validator derived from lighthouse keepers and vending machines. The last version still credited generic logging as a keeper behavior and failed the validator on the vending machine side. It also questioned the dragon's role in a reciprocal tool loan. Check these disagreements instead of treating the overall verdict as proof.

A game also gets a separate paper playtest. A reviewer tries a shortcut, tests the end threshold and looks for impossible outcomes. A finding must include both a concrete defect and a matching quote to trigger revision. These checks describe model judgments. They do not establish whether the game is fun.

## Planning before voting

For a generated brief, each writer now proposes one action per ingredient before describing their interaction. The [planning step](../../src/local/combine.rs) uses the same model call as the pitch. The first reader sees the pitch and any plain description, without the writer's explanation of the analogy. The team gets that explanation back during design. A custom request skips this mapping. Service writers explore a literal use of each end of the combination as well as a distant translation.

The [operator review](../../src/local/adoption.rs) now reads the component descriptions alongside the rules. A warning can change a decision even if the recipient is free to ignore it. Check actual authority when an action blocks a transaction or changes someone's rights.

### Replaying a decision

Two teams tried the same three service briefs with shared research. Both completed the gardening brief, and neither finished the other two. In one finished example a service compared a photo location with a location first recorded from that upload. In the other, two visits satisfied a three-site requirement. Both cleared the previous review.

The [service replay](../../src/local/inputs.rs) now records the prerequisite and its source before calculating the outcome. On these two examples the local reviewer identified both defects and quoted the relevant rules. It accepted a location captured at registration. When given a third visit it still questioned when the reminder clock started. The design prompt now asks for the event that starts each deadline. These examples were used to tune the prompt. They measure regression behavior on familiar cases, not the quality of a new workshop.

## A table read before the final vote

[Six rounds](../../src/local/exchange.rs) keep up to four proposals in play. Each thread starts with a different writer. Three peers take turns trying the design, challenging a causal step and resolving a disagreement. The author can defend a choice, cut a feature or introduce a better rule. The next round sees the brief, current design, latest criticism and last author decision. The other threads proceed independently. This keeps unrelated proposals out of the working context.

Each revision receives its own blind reading. The writer's identity, rationale and peer comments stay off the ballot. Earlier versions remain candidates. The saved rounds record the previous and revised pitch, replies and initial scores. Clearing that first screen does not guarantee a final draft. A service must still survive operator review, and finished proposals must show how the ingredients work in the example. The history stays outside the pitch and handoff.

A full four-proposal table can generate 96 design contributions before the closing discussion. Missing responses, duplicate pitches, rejected proposals and cancellation can shorten the run. The model also makes separate scoring and writing calls. Measure quality against concrete cases and time spent. A turn count by itself says nothing about quality.

### When the reviewer mistakes a new opportunity for a penalty

In a repeat of the three service briefs with identical research, only one of six workshops finished. On the gardening brief, 44 of 48 proposals were marked as imposing control, including a voluntary test to earn a seed grant. This replay predates the six-round exchange. The shared review guidance now distinguishes failure to earn something extra from losing an existing right. In a small isolated classification check, the revised rule caught the forced pauses and loss of property, but still mistook an immediate written waiver for a block. Check the actual workflow before accepting any such judgment.

### A complete local game workshop

A single-slot Qwen4 35B BF16 run used a supplied peanut butter and ants brief on the Commodore 64. It took about 30 minutes. The saved history contained 23 revisions, 89 design comments and four closing comments. Two writers independently pitched bridges made of workers. Another explored how an ant trail could fill the character display. One useful proposal made the choice of food change the cost of a rival crossing the trail.

The first bridge proposal beat its more detailed revisions. The written example lost track of the ant count, and a game audit quoted the component list, which the matching code ignored. The closing discussion now sees the strongest eligible later revision on the same author's path, even when an earlier draft wins. The replay now checks the example counts and accepts component quotes. No additional model can establish that a game is fun without a playtest.

A repeat of the closing discussion exposed another failure. An audit flagged an unreachable target but wrote a number in words where the original used digits. The unsupported quote used to let the draft through. An audit now needs an explicit clean verdict. An objection with no matching quote gives the writer a neutral request to replay the case. The unverified allegation is discarded. The existing rewrite and alternate limits still apply.
