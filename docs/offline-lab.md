# Offline Concept Lab

This pilot needs a build from main. It runs entirely inside Ideate. The usual roll, receipt and workshop notes stay unchanged.

## Try the same draw in different places

Open **Offline Concept Lab** under the desktop details or press **6** in terminal review. Press **1** to return to the pitch. The desktop also offers two written example studies on eligible game cards. These borrow the target from the card and replace the pair temporarily. Copying the directions leaves the saved card intact.

~~~sh
ideate brief --kind game --family grid --platform c64 --seed 42 --lab auto
ideate pitch --kind game --family grid --platform c64 --seed 42 --view lab --format tui
ideate brief --kind game --family grid --platform c64 --seed 42 --format json > card.json
ideate brief --idea card.json --lab auto --format json
ideate handoff --idea card.json --lab auto
~~~

The read-only MCP tool ideate_brief accepts the same lab selector, seed, index and filters as the CLI. Omit lab to get the original card. A lab handoff is a separate Markdown note with a route check and limits. It cannot start a build. To include existing workshop notes instead, omit lab and use --notes.

## Two authored studies

~~~sh
ideate brief --kind game --platform c64 --family grid --seed 42 --lab peanut-butter,ants
ideate brief --kind game --platform windows --family spatial --seed 42 --lab surfing,vampires
~~~

For the picnic, send a scout and a queen along two trails with different amounts of food. Try the straight route first, then the detour. Change who eats the bridge and see whether the solution still holds.

For the beach, turn a rented shack into a shrine to a decade of midnight surf sessions. Test whether a board rack and a DJ booth make friends tell different stories about the room. The alternative duet game lets bats repeat a player's last line over the waves. Those are two different promises. One needs a memorable atmosphere. The other needs a move that changes the next ride.

Both examples set authored_study in JSON and are excluded from the general mixer results. Other custom pairs accept two comma-separated catalog identifiers, for example bees,fireflies. Use lowercase and replace spaces with hyphens. An unknown ingredient gets an explanation. The pilot does not infer meaning from arbitrary prose.

## How proposals are made

Each of the 512 original concepts has a handwritten angle plus an [editorial role and possible audience](../catalog/lab.deck). These are original project hypotheses, with no claim about actual customer demand. The engine borrows a goal from one ingredient and a constraint or response from the other, then swaps their jobs. When the roles overlap, it explains the extra constraint it introduced. Games also get a setting direction. A third ingredient stays on the original receipt and is set aside for this comparison.

The pilot covers grid and spatial games, utility apps, data tools, services and device firmware with documented GPIO or timers. It rejects unsupported families and explicit topics. It retains the card's target and route. Capability checks and proposed tests do not demonstrate that a target has run. A terminal, a phone and a C64 need different experiments. A timer-only board starts with simulated events until actual pins are verified.

The lab digest covers the normalized role pack and the serialized proposal with an empty digest field. It is separate from the deck receipt. Keep the JSON for an exact historical copy if a later recipe changes. No network access, model, new collection format or external language toolchain is required.

## Reproduce the offline checks

Use positions 0 through 4 for each filter row. Each column was fixed before running that version of the mixer. The 150 pairs do not overlap, even in reverse order. The picnic and night surf studies are separate controls. The raw reference is main at 85bc56b.

| Kind | Family | Platform | Language | First | Second | Final |
| --- | --- | --- | --- | ---: | ---: | ---: |
| game | grid | c64 | c | 3613338910 | 3805485376 | 3564319554 |
| game | spatial | windows | cpp | 4242363673 | 1819118566 | 136576862 |
| app | utility | ios | swift | 3054455919 | 2937432689 | 323088433 |
| app | utility | windows,macos,linux | go | 2296417327 | 3447258403 | 485017517 |
| tool | data | linux | rust | 4239140711 | 2943966289 | 2794955924 |
| tool | data | windows | blood | 258437512 | 2956436716 | 1331761186 |
| service | service | linux | rust | 4184735803 | 1372515260 | 3726458919 |
| service | service | linux | go | 2833724449 | 1263910219 | 63569585 |
| firmware | device | rp2040 | rust | 621119975 | 2542465386 | 897781785 |
| firmware | device | esp32-c3 | rust | 3901781412 | 1220041182 | 3273363751 |

For example, compare the saved receipt against a fresh seeded process. Repeat with the same filters through the read-only MCP brief to check structured equality.

~~~sh
ideate brief --kind game --family grid --platform c64 --language c --seed 3564319554 --index 0 --format json > frozen.json
ideate brief --idea frozen.json --lab auto --format json
ideate brief --kind game --family grid --platform c64 --language c --seed 3564319554 --index 0 --lab auto --format json
~~~

On the first 50 pairs, the initial version proposed 88 directions across 39 cards. Eleven had overlapping roles and returned nothing. Adding an explicit complementary constraint recovered those cases. The next 50 each had at least two proposals, but every setting direction repeated the same venue and postcard experiment. The last change split those into ten settings with distinct activities and tests.

### Final sample

All 50 raw cards stayed byte-identical. All 50 lab reports matched on saved and seeded CLI calls after restart and agreed with MCP as structured data. Each report kept its original route ID and route test. Eleven used the complementary constraint. Every proposal had an experiment and test, and its explanation referenced both original angles.

| Mode | Proposals | Distinct test texts | Distinct experiment texts |
| --- | ---: | ---: | ---: |
| Utility | 60 | 38 | 4 |
| Mechanic | 20 | 9 | 2 |
| Analogy | 20 | 8 | 2 |
| Setting | 10 | 5 | 7 |

The 50 raw cards shared one generic first-step and test combination. The 110 proposals used 15 experiment texts and 60 test texts. These counts describe repetition. They cannot establish novelty or quality. The general game directions still reuse a courier board, and the firmware directions still assume a rhythm exercise. The strongest setting contrast can be just an encounter, while a mechanical claim needs a changed decision.

For example, the first C64 pitch pairs a clock restorer's deadline with a one-turn advance signal. It suggests a concrete move to test at a ferry crossing. It still needs someone to judge whether the two ingredients are recognizable. The first firmware example maps knots to matching taps. That link is thin without more explanation or a physical tying gesture. Keep the lab opt-in while testing better transfers and a broader range of actions.

A separate regression test replays 1,000 C64 grid deals and verifies that the raw cards stay unchanged. It does not run a C64 game. Blind comparisons, a simple title-only control, delayed interest, and independent prototype trials remain open in [#31](https://github.com/pueo-labs/ideate/issues/31).
