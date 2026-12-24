# Roadmap

[Overview](README.md) | [Validation record](docs/validation.md) | [Research](docs/research.md)

The work goes in waves, and each one repeats the same loop: deal a lot of cards, read them, fix the rules, measure again. A wave is finished when its check passes, not when its code is written.

## 1. Every card makes sense · on main

Settings and activities now carry tags, so a pairing only happens where it fits. Every card has its own reason and its own test.

- **Done when** a 200-card read finds under 5% poor fits, and no card repeats its pitch as its reason.
- **So far** the last read of 100 fresh cards found four clear misfits and about three borderline ones. The four are fixed. That was the author reading their own work, so a reader who has not seen the rules still needs to try it. [Method and results](docs/research/quality.md)

## 2. Long sessions stay fresh · partly on main

- **Done:** every main filter gives at least 30 cards before an activity repeats. `ideate audit` measures it and CI fails if it drops. Before this, services repeated at card 7.
- **Done:** the app remembers the last 30 cards and skips their activities when you change filters. **More like this** looks for the same activity somewhere else, then the same setting with something else to do.
- **Next:** more activities for services, firmware and retro games, which are the thinnest. Search by action, audience or payoff.

## 3. AI notes you can trust · partly on main

- **Done:** one short pass replaces the old four. A rule check, up to two repairs, and removal of anything that still fails. Notes are saved with a like. Twelve fixed cards for comparing models in [evals](evals/notes.py).
- **Next:** a blind comparison by a person who did not write the prompts. Catch reversed cause and effect, which the rules cannot see today.
- **Done when** no known kind of broken rule gets through on the fixed cards, and readers prefer a card with notes to one without.

## 4. AI helps write the offline deck

A model drafts new settings, activities and rules. The audit and a person decide what goes in. What ships is still plain text that works offline.

- **Done when** a drafted batch passes the audit, reads as well as the hand-written deck in a blind mix, and ships as a new edition without changing saved cards.

## 5. Your coding agent joins in [#6](https://github.com/pueo-labs/ideate/issues/6)

- **Done:** an agent can deal cards, and `ideate annotate` lets it leave notes under one. They go through the same rule check as a local model's and show up in the app.
- **Next:** send back a variation of a card for you to accept or refuse. Run the round trip in Claude Code and Codex, then Pi, Hermes, Antigravity and Grok Build.


- **Done when** each one has completed the round trip on a real install.

## 6. Prove it and release [#2](https://github.com/pueo-labs/ideate/issues/2)

Take three cards to working prototypes and write down what the card got wrong. Then test installers, startup, screen readers and saved-data recovery on Windows, macOS and Linux before the next release.

## Still open in earlier areas

| Area | What is left |
| --- | --- |
| Engine [#1](https://github.com/pueo-labs/ideate/issues/1) | Performance budgets |
| Build routes [#3](https://github.com/pueo-labs/ideate/issues/3) | Review stale versions and try real target builds |
| Creative quality [#7](https://github.com/pueo-labs/ideate/issues/7) | Ask people what they still want to build after 48 hours |
| Review and Collection [#4](https://github.com/pueo-labs/ideate/issues/4) | Interrupted imports and sync conflicts on each system |
| Shiny cards [#8](https://github.com/pueo-labs/ideate/issues/8) | Cancel and resume a hunt, screen-reader tests |
| Retro targets [#10](https://github.com/pueo-labs/ideate/issues/10) | Run on real hardware. Only a C64 build has run, in a simulator |
| Overnight batches [#11](https://github.com/pueo-labs/ideate/issues/11) | Compare the shortlist with human picks |
| Desktop app [#5](https://github.com/pueo-labs/ideate/issues/5) | Signing, packaging and assistive technology |
| Languages [#12](https://github.com/pueo-labs/ideate/issues/12) | Reviewed translations, fonts and right-to-left text |
| Appearance [#13](https://github.com/pueo-labs/ideate/issues/13) | Contrast and theme changes on each system |
| Local AI [#9](https://github.com/pueo-labs/ideate/issues/9) | More models, timeouts and image quality |

## Later, native mobile [#14](https://github.com/pueo-labs/ideate/issues/14)

Explore a native Android and iOS edition of Ideate after the desktop review loop is stable. Share the Rust generator, support offline touch review and local export, and verify accessibility and receipt parity on physical phones. Generating ideas for phones already works independently of these planned interfaces.

## Later, YOLO mode

An optional autonomous run requires local AI and a configured build agent. Generate 1,000 candidates with the offline engine. Group similar concepts, then let the local model narrow the field in rounds. Compare the finalists on originality, usefulness or play value, platform fit and the smallest convincing prototype. Keep the original cards, elimination reasons and a resumable run log. Allow a round to end without a winner.

For a winning idea, hand the selected agent the original brief and critique. Have it research current practice, create a new local Git repository, build a working slice and run its acceptance tests. Set the workspace, tool permissions and stop conditions before starting. No paid fallback, remote push or publication by default.

## Release gates

Keep formatting clean, deny lint warnings and require at least 80% line coverage. Check impossible filters, malformed inputs, replay parity, atomic saves, private data handling and a fresh offline run. Record the exact toolchain, dependency graph and supported architectures. Use isolated hosted runners only with approval. Never run public contributor code on personal machines through CI. Do not describe untested platforms or host integrations as supported releases.
