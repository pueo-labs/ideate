# Optional models and overnight review

[Overview](../README.md) | [Skill](../skills/ideate/SKILL.md) | [Harness evidence](research/integrations.md)

## Start with what you own

No model is needed for generation, recommendations, variations, review, export or the offline shortlist. Prebuilt binaries include the optional adapters. In a source build, enable `--features desktop,local-ai`.

Open the AI status button, set the port and choose **Discover installed models**, or run `ideate models --port 11434`. Detection looks for tools on PATH and checks the local Ollama model list. If that request fails, it checks the same loopback port for llama.cpp aliases. They do not start servers, download weights or choose a paid route. A binary can be installed while its server is stopped.

- Point `IDEATE_MODELS` to one directory containing GGUF files. For a split model, choose its shard directory. `IDEATE_LLAMA_CPP` accepts an executable or bin directory. Detection lists names only. Loading and managing weights remains the runtime's job.
- For [Ollama](https://docs.ollama.com/api/tags), use an exact installed tag. Run a local-only instance with [cloud disabled](https://docs.ollama.com/faq). The desktop and CLI read a custom text port from a local `OLLAMA_HOST` such as `http://127.0.0.1:18426` or `localhost:18426`. They ignore remote addresses and still connect only to 127.0.0.1. The default is 11434. Override the port with `--port` or the desktop port control.
- For [llama.cpp](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md), serve a compatible GGUF with a short alias such as `studio` on 127.0.0.1. Supply `--model llamacpp:studio --port 8080`. The alias must appear in the server's model list. Verify support for chat and JSON output before curation.
- For Pi, Hermes, Codex, Antigravity, Claude Code or Grok Build, use [the portable skill](harness-adapters.md) with your host. Host subscriptions, model APIs, web tools and image quotas may be billed separately. Ideate neither borrows credentials nor assumes remaining allowance.

**No surprise spend.** Model and image adapters accept only loopback, disable HTTP proxies and redirects, and never switch providers. A local endpoint can itself forward requests. Use only a trusted, local-only service, preferably with outbound access blocked. For hosted work use a host with an enforceable zero additional spend limit. If the host cannot enforce that, keep the task offline. An external provider's billing policy is outside Ideate's control.

## Candidates reviewed December 23, 2026

Try an already installed model before choosing new weights. The figures below are published artifact sizes. Allow additional RAM or VRAM for runtime state, context, images, drivers and the OS. These suggestions are hypotheses to test on your own machine.

| Use | Example tag | Published size |
| --- | --- | ---: |
| Short rewrites on smaller systems | [qwen3.5:2b](https://ollama.com/library/qwen3.5/tags) | 2.7 to 3.1 GB |
| First choice for a small shortlist | [gemma4:e4b](https://ollama.com/library/gemma4/tags) | 6.6 to 9.5 GB |
| Longer critique on a larger workstation | [gemma4:26b](https://ollama.com/library/gemma4/tags) | 16 to 19 GB |
| Large local research or planning candidate | [qwen4:35b-a3b](https://ollama.com/library/qwen4/tags), [December release](https://github.com/QwenLM/Qwen4) | 37 GB |

Update this table when supported tags, licenses or local runtimes change. Keep the review date and artifact source. Never change a pinned model automatically. Compare on the same eight cards, checking invented capabilities, repetition, actionable tests, response latency and peak memory. A large context limit is no guarantee the machine can use it efficiently.

## Batch workflow

```sh
ideate batch --path overnight --seed 42 --count 1000 --top 12
ideate-desktop --batch overnight
ideate-desktop --batch overnight --finalists
```

The first command writes a manifest, raw JSONL chunks of up to 100 receipts, individual finalists, a summary and an index explaining each selection. It accepts 1 to 10,000 attempts and 1 to 100 finalists. Repeat the same command to resume on storage supporting hard links. Different inputs or damaged chunks fail. A new batch keeps the first occurrence of each idea ID. It ranks unseen families, settings, product outlines, titles, tones, platforms and routes in that order. Ties go to the earlier roll. A version 1 manifest retains its original family, tone, platform and route ranking on resume. This measures breadth. It cannot predict the best game.

Use Previous and Skip to navigate the batch. Keep saves to your normal Collection. Reopening starts at the beginning. No background scheduling or network is required. If you want AI help, run one of the next steps **only with an appropriate local server already running**.

```sh
ideate assist --idea overnight/finalists/001.json --model gemma4:e4b --locale es
ideate curate --path overnight --model gemma4:e4b --take 3
```

Use the exact model name reported by detection. Locale is a generation request, not a translation certification. Curation compares up to 32 finalists in one prompt and selects up to 20. The model returns indices and reasons. Out-of-range or repeated indices fail. Read `overnight/previews/picks.json` for the ranking and open the finalists again to see notes next to matching cards. Existing picks are preserved. The original offline index remains available.

## Refine a selected idea

In Discover, open the AI button, check the port, request discovery and choose a trusted local model. Select **Turn AI on** to refine the current idea and subsequent new Discover rolls. Choose **Refine just this idea** or use `ideate assist` for one card.

Only one job runs at once. If you return to the pitch and roll ahead, only the latest pending Discover card can start next. Collection browsing, Undo and moving between batch entries do not initiate automatic requests. **Turn AI off** clears queued work. An active request can finish. An error stops automatic refinement. Restarting the app always starts offline.

Online checks default to off. If selected before turning AI on, they run for each refinement. To change models or research settings, turn AI off first. Images still require a separate request. **Copy with AI notes** preserves the original and appends a clearly labeled proposal. The like itself stores only the original card.

The model sees the card, its platform limits and any notes you supply. It writes four short notes and a scene for the optional mockup. Liking the card saves the notes beside it in the previews folder. Notes that already exist are never replaced.

For a quick source check in the current source build, select **Check docs and a reference online** before refining or add `--research docs` to `ideate assist`. This option defaults to off. The Rust adapter validates the card, requests up to two stack pages, a curated comparison and, for Apple platforms, the Xcode compatibility table. It passes short extracts to the local model. Sites see the page requests and your network address. They do not receive the pitch, local notes or model output. No search service, remote model or automatic redirect is involved. If no stack or platform evidence is readable, refinement stops and offers an offline retry. The links list pages fetched. They do not certify the model's interpretation.

For broader current research, give the [agent skill](../skills/ideate/SKILL.md) a card and authorize browsing if needed. Have the harness check the official release, migration guide and target-specific limits. Set `IDEATE_RESEARCH` to a directory of plain UTF-8 Markdown notes before starting Ideate. Name each file `<card-id>.md` using the exact JSON id. Include a date, source links beginning with `https://`, applicable versions, constraints and unresolved questions. Keep the file within 8 KiB. Only include material you intend to share with the configured local model.

The selected file is included only on an explicit refinement request. A missing note means no research was supplied. Invalid or oversized notes fail before inference. The CLI JSON reports `research_supplied`, which marks the presence of notes or source extracts and does not certify their accuracy. See the [live offline trial](research/quality.md).

## Images

In desktop AI controls, enter the image server port, optionally describe the scene, and choose **Create and save mockup**. The prompt uses the core concept and scene direction. Include any desired details from a proposal yourself. The CLI accepts `--scene "show the decision just before the player commits"` on `preview`. Scene directions can contain up to 600 characters.

A text model does not render the mockups. A compatible local [Stable Diffusion WebUI API](https://github.com/AUTOMATIC1111/stable-diffusion-webui/wiki/API) can generate concept art. Default port 7860. Use trusted weights and check licenses. Never run an untrusted extension or expose an unauthenticated service publicly.

On a new batch, add `--images 2` to the curate command for the top two choices. The default is zero. Use `--image-port` for that server. If image work fails after text selection, keep the picks and retry individual missing PNGs with `ideate preview --idea CARD.json --output NEW.png --port 7860`. The adapter expects a 768 by 512 PNG. No overwrite.

The desktop looks for `<card-id>.png` and `<card-id>.json` in `IDEATE_PREVIEWS`, the batch previews folder or the local Ideate home previews folder, in that order. A supplied image must be at most 8 MiB and 2048 by 2048. A critique file has a text field and should carry the matching parent ID. AI content is illustrative. Never use it to certify a stack or release a project.


## What happens to the notes

```sh
ideate brief --seed 14 --index 2 --platform macos --stack mac-appkit --format json > card.json
ideate assist --idea card.json --model gemma4:26b --writer sterling
```

1. **Write.** One request. The model works through the card's test in scratch space first, which keeps its arithmetic straighter, then writes a moment, a worked example, the biggest risk and one thing to try next. The writer you choose changes what kind of moment it looks for.
2. **Check.** Plain rules in [fidelity.rs](../src/fidelity.rs), with no model involved. The example has to keep every number and condition in the card's test. Notes cannot repeat the card or each other, claim something was tested, or use developer talk in the moment. These rules read English. For other languages only length, links and repeats are checked.
3. **Repair.** If something broke, the model gets the list and rewrites only those notes, at most twice.
4. **Remove.** A note that still fails is left out. If fewer than two survive, nothing is shown and the card stays as it was.

The JSON output includes the first draft, every problem found and what was removed.

**The rules cannot understand the idea.** They will miss a note that keeps every word of a test and gets the result backward. Compare the example with the original test, which is always shown beside it.

### Which model

Tried on 2026-12-24 with six of the twelve [test cards](../evals/cards.jsonl), on an RTX 4090. One run each, read by one person.

| Model | Cards with notes | Impression |
| --- | ---: | --- |
| qwen3.8:27b | 6 of 6 | Best at cause and effect. Sometimes pads |
| gemma4:26b | 6 of 6 | Fastest, about 5 seconds a card once loaded. Short and clear. Its moments sometimes miss the rule, and on a later card it got simple arithmetic wrong |
| ministral-3:8b | 5 of 6 | Long and often confused. Not recommended |

Letting qwen3.8 reason freely before answering was tried and dropped. It could spend over a minute and return nothing. So was asking the model to find its own contradictions, because nearly everything it flagged was correct.

To read them yourself, run `python evals/notes.py target/release/ideate gemma4:26b 11434`.

For current releases, licensing and competitors, use the [research skill](../skills/ideate/SKILL.md) and record dated sources.
