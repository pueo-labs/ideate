# Roadmap

[Overview](README.md) | [Validation record](docs/validation.md) | [Research](docs/research.md)

The work goes in waves, and each one repeats the same loop: deal a lot of cards, read them, fix the rules, measure again. A wave is finished when its check passes, not when its code is written.

## 1. Cards worth a second look · on main

A card is now raw material: what kind of thing to make, and two concepts that do not belong together. Earlier decks kept deciding too much. The first wrote a whole scene, and the second still joined a theme and a rule for you. [What we learned](docs/research/generators.md)

- **Done when** a person who did not write the lists reads 50 cards and wants to try at least five.
- **So far** nobody outside the work on the lists has read them. [Method and results](docs/research/quality.md)

## 2. Long sessions stay fresh, and filters make sense · on main

- **Done:** every main filter gives 100 cards before a concept repeats. `ideate audit` measures it and CI fails below 30.
- **Done:** filters for what an idea is for, and for whether it runs locally or in the cloud. Each one narrows the lists to things that suit it.
- **Next:** more concepts, and cut the ones that keep making dull pairs.

## 3. A workshop develops a complete idea · on main

- **Done:** the writers start by themselves: Ideate finds a local server on any port, starts Ollama if it has to, picks a model that fits, and waits if the computer is busy.
- **Done:** model files that are already on the computer load by themselves with llama.cpp, and the best one that fits is used.
- **Done:** every idea is read twice by a hard-to-please reader, which drops gimmicks and nonsense, and goes by what you say you are into.
- **Done:** four writers research, pitch, argue and write up the concept with an optional mock image, always in the same layout.
- **Done:** they work ahead while the app is open, take your own ideas, and change an idea when you talk to them.
- **Done:** export a folder with the idea, research and optional mock image.
- **Done:** twenty ideas per card, each judged alone. The judge used to favor whatever it read last. [What we measured](docs/research/workshop.md)
- **Done:** weak ingredients are dropped, the best idea comes first, and the writers learn from what you like.
- **Done:** the language and tools are checked against the finished design.
- **Done:** pick four writers or let everyone pitch and send four finalists to the table. Seventeen characters with their own taste and method, ready-made teams, and [a skill for making your own](skills/ideate-character/SKILL.md).
- **Done:** redrew the eight newer characters and checked their gestures on dark and light. Glitch, Sterling, Morse and Riff keep their original drawings and reactions. See [issue 13](https://github.com/pueo-labs/ideate/issues/13).
- **Done:** copy the idea, team discussion and an optional draft approach as Markdown for use outside Ideate.
- **Done:** we looked at [what great writers' rooms do](docs/research/writers-rooms.md) and wrote down what is still missing.
- **Done:** the app counts how often its judge agrees with what you keep, once there are enough decisions to say.
- **Next:** try three habits of writers' rooms: name the obvious ideas first, work out two finalists, and make every step follow from the last.
- **Measured:** spelling out what goes in and what comes back helped apps, tools and services with the initial threshold. The stricter threshold still kept three of eight. [Comparison](docs/research/workshop.md#a-clearer-pitch-for-apps-tools-and-services)
- **Next:** a fixed set of good and bad ideas that every change to the judge has to pass.
- **Windows preview:** dictate an idea and hear a finished pitch through local Windows speech. Voices and reading speeds depend on the writer and the voices installed. Next, test with speakers and a microphone, add voice to chat and support macOS and Linux.
- **Next:** a blind comparison by a person who did not write the prompts, and a check on macOS and Linux.
- **Done when** readers can point to what each ingredient contributes, how those contributions fit together and why the whole idea works in the chosen format.

## 4. AI helps write the offline deck

A model drafts new concepts in small batches. The audit and a person decide what goes in, and most drafts should be thrown away. What ships is still plain text that works offline.

- **Done when** a drafted batch passes the audit, reads as well as the current deck in a blind mix, and ships as a new edition without changing saved cards.

## 5. Your coding agent joins in [#6](https://github.com/pueo-labs/ideate/issues/6)

- **Done:** an agent can deal cards, run the same workshop with real web research, and leave its write-up under the card with `ideate annotate`. It goes through the same rule check as a local model's and shows up in the app.
- **Done:** Codex, Claude Code, Pi and OpenCode complete the round trip on a real install, with a script in place of the model. [Details](docs/harness-adapters.md#what-has-been-tried)
- **Done:** an agent on a plan you already have can stand in for the local model. What it writes goes on the shelf like everything else.
- **Local preview:** ask the installed Codex CLI for one idea with a connected llama.cpp model. Next, test hosted agents with real plans and verify their billing controls before adding launches for them.
- **Local preview:** paste a variation from your agent, compare revisions and accept or discard it. Repeat the round trip with real models, and in Hermes, Antigravity and Grok Build.
- **Done when** each one has completed the round trip on a real install.

## 6. Prove it and release [#2](https://github.com/pueo-labs/ideate/issues/2)

Version 0.2.0 came out on December 25, 2026 with everything marked done above. What it still has to prove needs people and other machines.

Take three cards to working prototypes and write down what the card got wrong. Then test installers, startup, screen readers and saved-data recovery on Windows, macOS and Linux before the next release.

## What still needs checking

The scope for [#2](https://github.com/pueo-labs/ideate/issues/2) ends at a Markdown handoff and an optional draft approach. Building, repository creation and deployment belong to a separate tool the recipient controls. Prototype observations are external evidence.

The one-slide recap leads with the ingredients and constraints. Check it without the supporting design notes. For games, can someone describe the repeated move, the risk and how a run ends? For a tool, can someone name the input, the decision and what they would do with the result? Compare literal, mixed and translated interpretations before and after a reroll. A memorable line alone is insufficient.

## Still open in earlier areas

| Area | What is left |
| --- | --- |
| Build routes [#3](https://github.com/pueo-labs/ideate/issues/3) | Try the rest. [44 of 117 have been built](docs/research/routes.md) |
| Creative quality [#7](https://github.com/pueo-labs/ideate/issues/7) | Watch people use it, and enough of them answering "still want it?" after two days, which the app now asks |
| Retro targets [#10](https://github.com/pueo-labs/ideate/issues/10) | Real hardware. One small game has been played on an emulated C64, Plus/4 and PET |
| Overnight batches [#11](https://github.com/pueo-labs/ideate/issues/11) | Compare the shortlist with human picks |
| Desktop app [#5](https://github.com/pueo-labs/ideate/issues/5) | Independently trusted release manifests, signing, a real screen reader, and real sessions on macOS and Linux |
| Languages [#12](https://github.com/pueo-labs/ideate/issues/12) | A translated interface, native readers for the ideas, and right-to-left text |
| Appearance [#13](https://github.com/pueo-labs/ideate/issues/13) | A look at the themes on real macOS and Linux screens |
| Local AI [#9](https://github.com/pueo-labs/ideate/issues/9) | Measure time to a matching pitch after switching filters at capacity, GPU use, AMD and Intel support, and lettering in pictures |

## Later, native mobile [#14](https://github.com/pueo-labs/ideate/issues/14)

Explore a native Android and iOS edition of Ideate after the desktop review loop is stable. Share the Rust generator, support offline touch review and local export, and verify accessibility and receipt parity on physical phones. The engine already compiles for both, and CI keeps it that way. Generating ideas for phones works independently of these planned interfaces.

## Later, multiplayer and Parties

Invite another person running Ideate on the same LAN or over Tailscale. Pick a card together, suggest changes and vote on which idea to cook. Two people form a **Duo**. When the third person joins, the group becomes a **Party**. Play a one-time party emote with confetti around the pot, then keep a Party badge while three or more people are connected. Show only the badge with reduced motion. Count people separately from writers and agents. Show each vote after everyone has voted, then let the group discuss a split decision and vote again.

Let each person bring a local model or a coding harness such as Claude Code, Codex, Antigravity or Grok. Each person picks a writer and a model independently. Hush can question what leaves the device while Pulse tests whether the same idea would move a crowd. Show the writer, participant and model on each contribution. Send one approved brief, collect independent pitches, then let each seat answer one objection before a final revision. One person gets one vote, however many agents they bring.

Run harnesses on their owners' machines. Preview the shared text and name the provider before sending. Keep credentials, source files and private research local. Set a round limit and a time limit, support Stop, and let the group continue if a harness leaves. No participant can run commands on somebody else's machine.

Keep solo play offline by default. Only start listening when someone hosts a session. Let the host approve each join, share only cards people bring to the table and let each person decide what to save. Leaving ends sharing without changing anyone's collection.

## Later, YOLO mode

An optional extended brainstorm can use local AI or an agent. Generate 1,000 candidates with the offline engine. Group similar concepts, then let the local model narrow the field in rounds. Compare the finalists on originality, usefulness or play value, platform fit and the smallest convincing prototype. Keep the original cards, elimination reasons and a resumable run log. Allow a round to end without a winner.

For a winning idea, return the brief, critique, revisions, optional mock image and a suggested first experiment. The group can export a Markdown handoff. Any implementation is a separate decision outside Ideate.

## Release gates

Keep formatting clean, deny lint warnings and require at least 80% line coverage. Check impossible filters, malformed inputs, replay parity, atomic saves, private data handling and a fresh offline run. Record the exact toolchain, dependency graph and supported architectures. Use isolated hosted runners only with approval. Never run public contributor code on personal machines through CI. Do not describe untested platforms or host integrations as supported releases.
