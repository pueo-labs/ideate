# Discover and Collection

[Overview](../README.md) | [Architecture](architecture.md) | [Research](research.md)

Product design and experiments. See [implemented behavior](architecture.md) for the current subset. The generator should be fun to read even on a day you have no intention of starting a project.

## Choose how much to steer

| What you want | Where to start |
| --- | --- |
| Pick a pair | In Advanced, choose a preset first. Open Choose two ingredients. Type part of an ID and click a suggestion for each side. Apply filters. Voting releases the pair and keeps the target. Undo brings back the exact card. |
| Browse for fun | Read the pitch, then vote. First-run setup closes on a vote or Done. On a small screen expand Personalize your ideas to see it. |
| Find a project you can build | Open Advanced. Choose a kind, what it's for, a platform and whether it runs locally. Pick a specific machine in Retro games. |
| See more of a subject | Choose Settings > Rolls. Favorite moves a category forward. Exclude removes it from future rolls. Neither changes a card already on screen. |
| Keep a collection | Save a backup under Collection > Backups. To merge one, drop its file or paste its path and select Import likes. A whole `collection.json` from another computer works too. |
| Find out what lasts | Two days after you like something, Collection asks once whether you still want to build it. |
| Take an idea further | Turn on AI to have the writers develop a pitch. The app remembers your preference. Documentation lookup is a separate online choice. |

## Find an idea to try

Open **Collection > Likes** and choose **All outcomes**. Search still works within a filtered list. Try searching for `wild` with **Made me laugh**, then look for a decision the joke changes. Use **Clear** to reset the search and filters and see the two-day question again.

| Collection filter | `ideate collection --outcome` | What qualifies |
| --- | --- | --- |
| Still want to try | `to-try` | Both **Still want it** after 48 hours and **Not tried** |
| Still interested | `interested` | **Still want it**, regardless of prototype progress |
| Made me laugh | `laughed` | An explicit laugh |
| Not tried | `untried` | An explicit **Not tried** |
| Got stuck | `stalled` | A prototype attempt stalled |
| Working prototype | `worked` | You reported a working prototype outside Ideate |
| All outcomes | `all` | Every saved card, including unanswered ones |

The answers stay local. Removing a card hides it from results and counts. Undo can restore its answers even after a restart. Clear a humor or prototype answer by clicking it again under **How did it go?**. An unanswered question never counts as a negative answer. A backup of likes carries the cards only.

![First-run controls above a live pitch](screenshots/first-run.png)

**Steady** uses a six-sided die (D6) and deals exactly two concepts. **Adventurous** uses twenty sides (D20) and deals exactly two concepts plus one typed constraint: resource budget, signal range, action cadence or inspection before delivery. Starting with a constraint does not add a third concept to either explicit die. The die does not control rarity, tone or compatibility. [Writer profiles](writers.md) have a separate, smaller influence. The CLI without an explicit die retains edition-5 behavior, and saved cards replay their recorded edition. These offline rolls are separate from angle browsing and local-team rerolls.

![Category favorites and exclusions](screenshots/rolls.png)

Each writer has a separate saved mix of die, favorites and exclusions. Pick a writer under Settings > Lead and adjust that mix under Rolls. A writer you have never used starts with the current die and neutral categories. Switching writers leaves the current idea and explicit target filters alone. If a restored mix excludes everything for your target, change the filters or restore a category before rolling. Select a choice again to clear it, or clear all categories at once. A new exclusion that would empty the current deck is refused. A later target selection can still conflict with earlier exclusions. For example, restore Grid puzzles before choosing NES. Favorites move earlier when the same tone and retro eligibility can be preserved. They cannot guarantee a particular subject or increase its total count over a complete deal.

CLI and read-only MCP rolls accept `favorites` and `exclude` as comma-separated category IDs. The choices are `utility`, `service`, `data`, `device`, `sketch`, `audio`, `grid`, `arcade`, `narrative` and `spatial`. The CLI uses two leading hyphens. The desktop stores its own preferences. A fixed batch keeps the choices in its manifest.

### When something goes wrong with the file

- **Cut short by a crash or a full disk.** Ideate puts the version before the last change back, tells you, and keeps the damaged file next to it. A file that is whole but from a newer Ideate is never touched.
- **Changed on two computers.** If your sync service keeps a second copy such as `collection-LAPTOP.json`, Collection says how many likes it has that you don't, and brings them in with one click. One Undo takes them out again. This recognizes the names used by Dropbox, OneDrive, Syncthing, iCloud and Google Drive.
- **Changed in another window.** The second window catches up and asks you to press the button again.

### Still want it?

A thumbs-up says a card was fun to read. Wanting to build it days later says it was good. Collection asks once per like, after 48 hours, and shows how many still appealed, separately for raw cards and finished ideas. The answers are in `later.json`, stay on your computer, and never remove anything. What you no longer want stops being an example for the writers.

### A long hunt

`ideate hunt --kind game --path hunt.json --max-attempts 1000000` looks for a shiny card and writes down its place as it goes. Stop it whenever you like. Run `ideate hunt --path hunt.json` again and it goes on with the same seed and filters.

The task paths above are implemented. The following sections also include design goals and experiments.

## What comes first?

**Surprise me** chooses a different starting field on each roll when possible. You can also pick the field or supply its value. A person who picks “language first” might get Fortran. A person who supplies Fortran gets it every time until they change the setting. Both can still get a serious utility or a wonderfully stupid game.

| Start | How that choice drives the rest | Smallest experiment |
| --- | --- | --- |
| Language first, Fortran | **The Floor Is Soup.** A restaurant tilts one degree each turn. Simulate broth flowing through a grid of tables. Move a bread basket to absorb the spill before it reaches a critic. | Two numeric arrays, a text grid and a fixed input trace. Check that liquid left plus liquid absorbed equals the starting volume. Play three turns. |
| Stack first, SQLite | **Alibi Engine.** You are a detective querying train tickets and receipts. Every witness tells exactly one lie. | Solve one hand-authored case by joining two tables. |
| Name first, Exit Interview | A boss fight where defeated enemies resign. Their exit interviews reveal how to retain the next wave. You run the dungeon. | Change one policy and see if the healer stays. |
| Platform first, watch | **One Thumb Orchestra.** Conduct with short taps while haptics cue the next entrance. | Test timing and haptics on one supported device with its screen dimmed. |
| Constraint first, no screen | **Wrong Number.** Route ghost callers through a haunted switchboard by ear. | Play three local sound cues through headphones and route with two keys. Check an equivalent visual mode when required. |
| Problem first, interrupted work | **Where Was I?** Leave yourself a one-key snapshot of the task, next step and relevant files. | Reopen one explicitly chosen folder tomorrow and resume without searching. |

Fortran has [multidimensional arrays](https://fortran-lang.org/learn/quickstart/arrays_strings/). That makes it an interesting route into a grid simulation. Confirm compiler availability and terminal behavior on each target before marking the build verified. The proposals above are sketches.

## How to make order matter

1. Resolve explicit requirements across **all** fields first. A required language always survives a name-first roll. Filter to viable starting fields and values with at least one compatible continuation. Use bounded lookahead and report uncertainty when the search budget runs out.
2. Choose among eligible fields before choosing a value. Otherwise a pack with 500 titles and five platforms would almost always start with a title. For mixed runs, shuffle a bag of eligible fields with the seed, exhausting distinct fields before refilling where feasible.
3. Apply a field-specific rule. A name has a double meaning linked to a verb. A platform suggests input and context. A stack suggests a capability. A constraint removes a familiar solution. Derive the next choice from that consequence. A uniform draw over complete tuples followed by a rearranged explanation would give identical distributions.
4. Complete the card with the [catalog rules](research/catalog.md). Backtrack within a supplied starting value. If impossible, explain the conflict. Automatic choices can retry a different viable branch within budget. Record the route, selected value, rule IDs, retries and dependent choices. Show **Started with Fortran** under Details.
5. Test against a fixed-order baseline with the same packs, constraints and compute budget. Compare repeated mechanics, target coverage, failures and blinded ratings of whether the first choice mattered. Check each routing rule with a fixture where changing the starting field changes the conditional choices. Report selection bias toward popular stacks.

## Give the joke a job

Try three grounded, five twisted and two wild cards per shuffled ten. A grounded card solves a recognizable problem. A twisted one changes a familiar rule. A wild one follows an absurd premise to its logical conclusion. Keep voice independent of premise. A deadpan explanation can carry a very strange game.

Use original writing with the energy of a late-night forum thread. [An alarm-clock thread](https://www.reddit.com/r/CrazyIdeas/comments/quf8np) illustrates how readers immediately try to game an absurd rule. Write the exploit into the next variation. No scraping or copied posts. A serious card can have character too, as [CARROT Weather](https://www.meetcarrot.com/weather/) illustrates.

For short sessions take a prefix of the same deck. When the mix is impossible, redistribute soft slots across eligible tones and disclose the realized mix. Never weaken an explicit requirement or pad with duplicates. People can adjust the mix, exclude topics and save [profiles](research/catalog.md). Test the mix against grounded-only and unconstrained alternatives in the [workshop study](research/creativity.md).

## Two views, two decisions

- **Discover** leads with title, one-sentence hook and what you actually do. Details show the build path, alternatives, costs, unknowns and first test. Thumbs up (K) saves once. Thumbs down (D on desktop, X in the terminal) passes. Both advance immediately.
- **Collection** opens locally even offline. Show newest saves first, a count, text search, filters for kind, platform, language and shiny status, and an empty state linking to Discover. Open the full card, export selected cards, request variations, research or start one project. Delete removes only the saved card. Show “Undo” after either decision.
- **Undo (U)** reverses the most recent decision across both views. Restore the exact card, previous membership and position. Persist up to ten decisions across restart. An eleventh evicts the oldest undo record. Viewing, searching and rolling consume no slots. A saved idea stays until deleted, however old it gets.
- **More like this** offers a related idea based on the part you enjoyed, such as the mechanic or the language. Keep it separate from the original. A fresh roll always remains available.

## Shiny hunting

“Find me a shiny offline game I can build in Fortran. Stop after 12,000 attempts.” A harness can delegate the entire hunt to one bounded local job. No model call per card. The agent can return a rare find, the count and a replay receipt. Keep is still a choice.

```sh
ideate hunt --seed 42 --kind game --language fortran --max-attempts 12000 --format json
```

- Use a separate versioned random stream for cosmetics, keyed by seed, pinned generator and pack, normalized profile and absolute roll index. One unbiased draw in 12,000 per eligible programmatic roll. A rejected candidate earns no draw. Reopening, importing, changing themes or asking AI to rewrite a card earns no new draw. Preserve the original badge on its linked preview. AI-authored proposals cannot claim seeded rarity.
- Current hunts cap attempts and return a next index. Future work should limit elapsed time, support cancellation and return a checkpoint with the next index and deck state. Stop on hit, exhaustion or limit. Report attempts, eligible draws and stop reason. Never loop to a guaranteed win. Agents may split disjoint ranges if they reconstruct the same deck state and return the lowest matching index. Keep bulk output out of model context and the undo history.
- With independent uniform draws, the chance of at least one hit in n eligible rolls is `1 - (11999/12000)^n`. At 12,000 it is about 63.2%. A fixed seed has a fixed outcome. The rate is a design choice. Test forced hits, misses, replay, cancellation, partition boundaries, exact rejection sampling and unchanged card content with effects off.
- On reveal, a few tiny stars glint once beside the title. Retain a quiet **Shiny** label in Collection, text exports, JSON and screen-reader output. Reduced motion gets a static mark. No flashing, sounds or modal. Rarity never affects rank, fit, capability, cost or publication.
- Other optional surprises can include a tiny receipt for the hundredth local roll, a deadpan compiler note for a vintage language, hidden title acrostics, seasonal palette names chosen by the user and a constellation formed by related saves. Use original, versioned cosmetic rules. Keep them out of the idea identity and let people turn effects off.
