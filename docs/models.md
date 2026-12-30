# Optional models and overnight review

[Overview](../README.md) | [Skill](../skills/ideate/SKILL.md) | [Harness evidence](research/integrations.md)

## Offline annotations

`ideate annotate --idea card.json --notes notes.json --author fixture --locale pt-BR` saves the requested tag in the preview as `locale`. The default is `en`. This records the author's declaration. It cannot verify the language, culture or accuracy of a translation. Older notes without the field still open. The card's programming language stays untouched.

Use up to 64 ASCII characters in hyphen-separated groups of one to eight letters or digits. This syntax check accepts uncommon tags such as `tlh` and `zh-Hant` without consulting a registry. All spellings of the English primary tag, including `EN-gb`, use the same English prose checks.

## Start with what you own

No model is needed for generation, recommendations, variations, review, export or the offline shortlist. Prebuilt binaries include the optional adapters. In a source build, enable `--features desktop,local-ai`.

**Open AI in the desktop app and choose a local model.** Fresh profiles start offline. With AI enabled, Ideate follows these steps.

1. Looks for a server at `OLLAMA_HOST`, then on ports opened by `ollama` or `llama-server`, then on 11434. Any port works.
2. Looks for model files you already have, and a llama.cpp to run them with. [Where it looks](#model-files-you-already-have)
3. Picks the best model it has been tried with that fits your graphics memory, or the nearest thing that can write. Change it under **AI settings**.
4. Loads the file, or starts Ollama if that is all there is and it is not running. It only stops a server it started itself, when you close Ideate.
5. Remembers the choice for next time. **Turn AI off** under the AI button is remembered too, and then nothing starts by itself.

It first checks whether the computer is busy, for example with a game or another model. That means more than a quarter of an NVIDIA card's memory or more than three quarters of the ordinary memory is taken. Then it says so, waits and looks again every minute. **Let them cook now** starts anyway. Other graphics cards and macOS do not report this in a way Ideate reads yet, so there it does not wait for them.

If that fails, the panel says what is missing. With Ollama running and no suitable model, it lists the models below and marks the one that fits your graphics memory. Nothing is downloaded until you click. **Copy a request for an AI assistant** puts what Ideate found on your clipboard, so a coding agent can help fix it.

In a terminal, `ideate models` shows the server it found and its models. `ideate assist --idea card.json` needs no port or model name.

- For [Ollama](https://docs.ollama.com/api/tags), use an exact installed tag. Run a local-only instance with [cloud disabled](https://docs.ollama.com/faq). Ideate reads a custom port from a local `OLLAMA_HOST` such as `http://127.0.0.1:18426`. It ignores remote addresses and only ever connects to 127.0.0.1. Override the port with `--port` or under AI settings.
- For [llama.cpp](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md), serve a compatible GGUF with a short alias such as `studio` on 127.0.0.1. Supply `--model llamacpp:studio --port 8080`. The alias must appear in the server's model list. Verify support for chat and JSON output before curation.
- For Pi, Hermes, Codex, Antigravity, Claude Code or Grok Build, use [the portable skill](harness-adapters.md) with your host. Host subscriptions, model APIs, web tools and image quotas may be billed separately. Ideate neither borrows credentials nor assumes remaining allowance.

**No surprise spend.** Model and image adapters accept only loopback, disable HTTP proxies and redirects, and never switch providers. A local endpoint can itself forward requests. Use only a trusted, local-only service, preferably with outbound access blocked. For hosted work use a host with an enforceable zero additional spend limit. If the host cannot enforce that, keep the task offline. An external provider's billing policy is outside Ideate's control.

### Model files you already have

Ideate can load GGUF files itself, with no server to set up. It looks for files in a `models` folder in your home directory or at the top of a Windows drive, and where LM Studio, llama.cpp and Hugging Face keep theirs. Set `IDEATE_MODELS` to look in one folder only.

It runs them with `llama-server` from your PATH, or from a folder whose name starts with `llama.cpp` in your home directory, beside the models or in `runtime` beside them. If there are several it takes the newest build, because new models need one. `IDEATE_LLAMA_CPP` names an exact one. No other program is started.

- Files are read where they are. Nothing is moved, changed or downloaded.
- A split model counts when all its parts are there.
- Only files that fit are offered, with 3 GB to spare. This needs a graphics card Ideate can measure.
- Altered versions, such as uncensored ones, are listed but never picked for you.
- The server listens on 127.0.0.1 on a free port. It makes room when pictures are drawn, and gives its memory back five minutes after the last request.

`ideate models` lists what it found.

## Which model for which computer

| Graphics memory | Model | Download | A finished idea takes | How it did |
| --- | --- | ---: | ---: | --- |
| Under 7 GB, or no graphics card | `qwen3.5:4b` | 3.3 GB | 21 to 24 s | Writes complete cards that are often confused. Treat them as sparks |
| 8 GB | `qwen3.5:9b` | 6.6 GB | 25 to 27 s | Two of three were good ideas. The third made no practical sense |
| 11 to 16 GB | `gemma4:12b` | 7.7 GB | 30 to 40 s | Three complete, consistent ideas. Fonder of jargon than the next one |
| 20 to 32 GB | `gemma4:26b` | 16 GB | 23 to 35 s | The one the workshop was tuned with, on about 40 results |
| 24 GB, as a file | [Qwen4-35B-A3B-UD-IQ4_XS](https://huggingface.co/unsloth/Qwen4-35B-A3B-GGUF) | 32 GB | about 55 s, all twenty ideas included | **The best so far.** Beat gemma4:26b on 8 of 12 cards and lost 1. Needs a llama.cpp from December 2026 or later |
| 40 GB or more | `qwen4:35b-a3b` | 37 GB | not measured | The same model through Ollama, which wants all of it in graphics memory |

Qwen4 comes in two parts. About 20 GB goes on the graphics card, and an 11.5 GB table of word pairs is read from disk when needed. llama.cpp can split it that way, so it fits a 24 GB card. [Reported speeds](https://github.com/adeism/qwen4-35b-a3b-rtx4090-audit) through Ollama's defaults on the same card are far lower, so there Ideate keeps to gemma.

The other times are from one RTX 4090 with the workshop as it was before twenty ideas went on the table. They do not predict six-round latency. A single-slot Qwen4 35B BF16 workshop took about 30 minutes for one C64 brief with four writers. Automatic shelf filling skips those rounds. The small models had two or three cards each, read only by the author of the prompts, on 2026-12-24 and 25. `gemma4:e2b` was tried and dropped: it turns most ingredients into a dashboard. With `qwen3.5:9b` loaded for a workshop, Ollama reported 6.2 GB of graphics memory in use.

Ideate reads graphics memory with `nvidia-smi`, or takes two thirds of the shared memory on a Mac. On other cards it cannot tell, so it assumes 8 GB and leaves the choice to you. A model that does not fit still runs, only much slower. Sizes are the downloads listed on [ollama.com](https://ollama.com/library) on 2026-12-24.

An installed model Ideate knows is always used first, and **AI settings** has the full list. Models are never changed or updated for you.

## Batch workflow

```sh
ideate batch --path overnight --seed 42 --count 1000 --top 12
ideate-desktop --batch overnight
ideate-desktop --batch overnight --finalists
```

The first command writes a manifest, raw JSONL chunks of up to 100 receipts, individual finalists, a summary and an index explaining each selection. It accepts 1 to 10,000 attempts and 1 to 100 finalists. Repeat the same command to resume on storage supporting hard links. Different inputs or damaged chunks fail. A new batch keeps the first occurrence of each idea ID. Source builds write version 3 manifests. They favor unseen families, first ingredients, second ingredients, titles, tones, platforms and routes in that order. For equal scores, a pair with more ingredients unused in either primary position wins, then the earlier roll. A third ingredient can change the title but no longer stands in for the second one. This measures [variety in raw material](validation.md#offline-shortlist-audit), not whether the pitches will play differently.

Use a matching or newer build to reopen a batch. Older readers may reject version 3. Resuming preserves the original policy. Version 1 compares family, tone, platform and route. Version 2 uses settings and product outlines or rules where available, and the last ingredient on current raw cards. Both older policies break ties by draw order.

Use Previous and Skip to navigate the batch. Keep saves to your normal Collection. Reopening starts at the beginning. No background scheduling or network is required. If you want AI help, run one of the next steps **only with an appropriate local server already running**.

```sh
ideate assist --idea overnight/finalists/001.json --locale es
ideate curate --path overnight --take 3
```

`curate` takes every finalist through the whole workshop, one at a time, and ranks the results by the marks the reader gave them. It used to show a model the list and ask for favorites, but models lean toward whatever they read last. Leave out `--model` to use the best one on the computer. Expect about a minute per finalist.

### Check before starting a workshop

On a source build, run `ideate version --format json` and check that `capabilities.bounded_curate` is true. This describes the binary only. It says nothing about installed models or account limits.

```sh
ideate curate --path overnight --model NAME:TAG --take 1 --max-new 0
```

Use the exact model name recorded in the reviews and the same language. Zero returns a JSON inventory of saved and pending text reviews without writing files, discovering a provider or starting a model. It leaves the ranking alone. The inventory checks the finalists and their saved text, not images or server readiness.

To authorize up to two fresh local workshops, repeat with `--max-new 2`. A failed attempt counts. Cached reviews are free of this limit. If another workshop would exceed the cap, the command exits with an error, retains completed work and leaves the previous ranking intact. Each invocation grants a new allowance. Repeating a low cap can keep retrying the same failing finalist. With all reviews cached, a positive cap rebuilds the ranking without a provider.

`--take` controls how many results appear in the ranking. It must fit the batch even during inspection. Bounded mode requires an explicit model and excludes image generation. One workshop can involve many local inference calls. This cap does not bound tokens, time, electricity or spending through a separately configured proxy. Use only a trusted local server. Without the cap the original workflow still reviews all finalists.

Each finished idea is saved as soon as it is written. On a source build, keep the same `--model` and `--locale` when you resume. Before starting new reviews, `curate` checks saved results for the right parent ID, text, model name and language. A missing locale is treated as English. A changed automatic model selection stops the run. To compare different models, create a separate batch directory with the same seed and filters. The check compares model names only. It cannot tell whether someone replaced the weights behind the same name.

A missing or cut-off JSON review is retried. If a review is unreadable or has the wrong parent, inspect it and move it aside before retrying. A failed workshop is left out and tried again on the next run. Three consecutive workshop failures stop the pass even when some results were already saved. A successful new workshop resets the count. Completed reviews and the last published ranking remain available.

 `overnight/previews/picks.json` has the ranking, with `worth_it` set to false for anything the reader would have dropped. `--finalists` then opens them best first.

## Ideas in your language

**AI settings > Write ideas in** offers 20 languages, or any other by its [language tag](https://www.rfc-editor.org/info/rfc5646/), such as `ca` or `tlh`. In a terminal, add `--locale ja`. The writers and the reader still think in English, because that is what the marks were tuned on, and the winner is written up in your language. Buttons and raw cards stay in English.

Words from other languages sometimes slip in, mostly English and now and then Chinese. In languages with their own script, and for Chinese words in European text, Ideate notices and has those lines written again. English left in Spanish or German cannot be told apart by its letters, so a word or two may stay. No native speaker has judged the results yet.

Arabic, Hebrew and other right-to-left scripts are not offered in the app, because its toolkit cannot lay them out yet.

## Working ahead

The writers take care of things in this order:

1. Whatever you asked for: your own idea, something you said to them, or a pitch to build instead.
2. The raw card you are looking at.
3. A picture for the finished idea you are looking at.
4. Raw concepts you picked under **Sort raw concepts**.
5. The next cards your filters would deal, until 420 finished ideas are waiting.

Only one job runs at a time. A job nobody is waiting for makes way as soon as you want something, between two answers from the model. When the shelf has ideas, thumbs up or down goes straight to the next finished one. When it is empty you get the raw card, and can watch it being worked on.

Working ahead keeps the graphics card busy for as long as Ideate is open, which uses power and makes some noise. **Take a break** stops it and frees the memory. Ideate remembers that. Four failures in a row also stop it.

Each idea is a JSON file of about 15 KB and a picture of about 700 KB in the previews folder, so a full shelf takes about 300 MB. Files of ideas you turned down are deleted twelve decisions later, when Undo can no longer reach them. Liked ideas keep theirs. Notes left by an agent are never touched.

**Refine without the app** with `ideate assist`. It takes a card or an idea of your own, and `talk` asks for a change.

```sh
ideate assist --idea card.json > result.json
ideate assist --asking "a lighthouse keeper for ghost ships, on the NES" > result.json
ideate talk --idea card.json --notes result.json --say "make it for two players"
ideate init --idea card.json --notes result.json --path my-game
```

With `--asking`, the result has the card it was placed on under `card`. Save that as `card.json` for the next two commands.

Online checks default to off. If selected, they run for each idea.

For a quick source check in the current source build, select **Check docs and references online** under AI settings or add `--research docs` to `ideate assist`. This option defaults to off. The Rust adapter validates the card, requests up to two stack pages, a curated comparison and, for Apple platforms, the Xcode compatibility table. It passes short extracts to the local model. For current cards it also reads the opening of the Wikipedia article for each concept, so Wikipedia sees which articles were asked for. Sites see the page requests and your network address. They do not receive the pitch, local notes or model output. No search service, remote model or automatic redirect is involved. If no stack or platform evidence is readable, refinement stops and offers an offline retry. The links list pages fetched. They do not certify the model's interpretation.

For broader current research, give the [agent skill](../skills/ideate/SKILL.md) a card and authorize browsing if needed. Have the harness check the official release, migration guide and target-specific limits. Set `IDEATE_RESEARCH` to a directory of plain UTF-8 Markdown notes before starting Ideate. Name each file `<card-id>.md` using the exact JSON id. Include a date, source links beginning with `https://`, applicable versions, constraints and unresolved questions. Keep the file within 8 KiB. Only include material you intend to share with the configured local model.

The selected file is included only on an explicit refinement request. A missing note means no research was supplied. Invalid or oversized notes fail before inference. The CLI JSON reports `research_supplied`, which marks the presence of notes or source extracts and does not certify their accuracy. See the [live offline trial](research/quality.md).

## Pictures

Under the AI button, **Get the artist** downloads two things once and checks both against fixed SHA-256 sums:

- [stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp), one native program under the MIT license, built for Vulkan so it runs on cards from any maker. On Apple silicon it uses Metal.
- [FLUX.2 klein 4B](https://huggingface.co/black-forest-labs/FLUX.2-klein-4B) with its text reader and decoder, all Apache-2.0. Together 5.2 GB.

They go to `%LOCALAPPDATA%\Ideate\studio`, `~/Library/Application Support/Ideate/studio` or `~/.local/share/ideate/studio`. `IDEATE_STUDIO` moves them. Delete the folder to get rid of them. A download that was cut off carries on where it stopped.

Ideate starts the program on a free port at 127.0.0.1 when there is something to draw, and stops it when you close the app. A picture takes about a second on an RTX 4090 once it is loaded. Below 30 GB of graphics memory the writers' model is unloaded first, so pictures are drawn a few at a time.

Apps, tools and services are drawn as their main screen, games as a screenshot, and gadgets as a product photo. The lettering in them is often misspelled. They show a direction and are not a design.

There is no ready-made program for Intel Macs or for Linux on ARM. There, and anywhere else you prefer it, a server with the [Stable Diffusion WebUI API](https://github.com/AUTOMATIC1111/stable-diffusion-webui/wiki/API) works too. Port 7860 is checked by default, and another one goes under AI settings. Use trusted weights and check licenses. Never run an untrusted extension or expose an unauthenticated service publicly.

Add `--images 2` to the curate command to draw the top two. Run it again to draw what is missing. In the source build a saved preview must be a regular file up to 12 MiB that decodes at 768 by 512 through the PNG trailer. If the command flags a damaged file, move it aside and retry. Your text picks are saved first. The default is zero. Use `--image-port` for that server. If image work fails after text selection, keep the picks and retry individual missing PNGs with `ideate preview --idea CARD.json --output NEW.png --port 7860`. The adapter expects a 768 by 512 PNG. No overwrite.

### Service previews from finished notes

Save the original card and its matching workshop result. Run `ideate preview --idea card.json --notes result.json --output service.png`. Use a new filename. For a service, Ideate typesets a 1080 by 720 sample activity log in Rust with the same CPU graphics and font packages used by the desktop. The log shows an incoming event, a decision and the delivered result. Earlier notes without three entries use the worked example. This is an illustration of the proposal. No actual operations take place.

The desktop can draw these logs without the optional image model. Other formats, custom scenes and scripts outside the bundled typeface still use the image server. Choose either `--scene` or `--notes`. A saved picture stays as it was until you ask for a new preview.

The desktop looks for `<card-id>.png` and `<card-id>.json` in `IDEATE_PREVIEWS`, the batch previews folder or the local Ideate home previews folder, in that order. A supplied image must be at most 8 MiB and 2048 by 2048. A critique file has a text field and should carry the matching parent ID. AI content is illustrative. Never use it to certify a stack or release a project.


## What happens to the notes

```sh
ideate brief --seed 14 --index 2 --platform macos --stack mac-appkit --format json > card.json
ideate assist --idea card.json --model gemma4:26b --writer sterling
```

1. **Study.** What is true and surprising about each concept, from the model's own knowledge or from the articles if you allowed online checks.
2. **Pitch.** The [four characters on your team](writers.md) each work alone, with a method, a taste and an audience of their own, and bring five ideas.
3. **Debate.** A reader scores each proposal separately without seeing the author or the writer's explanation of the analogy. In a live workshop, up to four writers take one proposal each into six rounds of criticism and revision. Older versions remain in contention. Automatic shelf filling skips the six rounds.
4. **Choose and test.** The team discusses the winning pitch and can recover a useful rule from a later revision of the same idea. A generated brief keeps its drawn platform and language. The team works through a specific case, its risks and what happens next.
5. **Write it up.** A name, how it works from start to finish, the full product, why it lasts, the biggest risk and what to build first. The writer you choose changes what it looks for.
6. **Fill in the card.** One line that sums it up, who it is for, what is in it, how it looks, what already exists and which facts it grew out of.
7. **Read it again.** The same hard-to-please reader looks at the finished product. What it worried about is on the card. If it is not a whole product after all, an idea nobody asked for is dropped.

Cards from earlier decks already have an idea, so they skip most of this and get four short notes. Both kinds then go through the same check.

- **Check.** Plain rules in [fidelity.rs](../src/fidelity.rs), with no model involved. Older, longer cards also have a test, and the example has to keep every number and condition in it. Notes cannot repeat the card or each other, claim something was tested, or use developer talk in the moment. These rules read English. For other languages only length, links and repeats are checked.
- **Repair.** If something broke, the model gets the list and rewrites only those notes, at most twice.
- **Remove.** A note that still fails is left out. If fewer than two survive, nothing is shown and the card stays as it was.

For saved workshops, `workshop.verdict.rounds` contains the recorded revisions. Each entry includes the previous pitch, the exchange, the rewrite and its initial score. An eligible pitch can still fail the final review. The separate `workshop.verdict.discussion` holds the closing comments. Older saves can omit both. Read the revisions with `ideate pitch --idea card.json --notes result.json --view rounds`.

Games and services also get a replay. A supported objection can trigger a rewrite. A failed replay with no matching quotation is inconclusive and cannot clear the pitch. If automatic selection fails, one alternate can get a turn. A workshop can end without saving a pitch. [Examples and limitations](research/idea-lab.md)

**The rules cannot understand the idea.** They will miss a note that sounds right and takes a joke literally. In one trial a voice memo app that "works like a wishing well" became an actual well. The original is always shown above the notes.

### Which model

The workshop was tuned on 2026-12-24 with gemma4:26b, by reading about 40 results. That earlier version took 23 to 35 seconds per card on one RTX 4090. These faults came up on the way.

| Fault | Fix |
| --- | --- |
| Submarines and jet lag became a lighting service for basil growers | An ingredient has to stay visible in the idea |
| Services turned into sensors, logistics and Slack filters | Pitches start from a moment in somebody's life, and the host is no longer mentioned |
| The judge preferred whatever it read last. Scoring each pitch before choosing, in one request, did not fix that | Since 2026-12-25 every idea gets a request of its own |
| A strategy game was dealt a tool for visual novels | The tools are checked against the finished design |
| The fix replaced the idea with a subscription | It may change one rule, or nothing |

Games are now regularly worth reading. Apps and services are uneven. Nobody outside the project has judged them. A larger model or a coding agent with web access should do better, but that has not been measured.

With the previous short cards, gemma4:26b produced notes for 6 of 6 on 2026-12-24, in 11 to 14 seconds each on an RTX 4090. Later trials found it putting tools into costume, such as a file renamer on a pirate ship. The prompt now says the comparison is only a comparison, which fixed most of them. A backup checker for sore losers still became a gambling den every time. Read by whoever wrote the prompt. The comparison below used the earlier, longer cards.

Tried on 2026-12-24 with six of the twelve [test cards](../evals/cards.jsonl), on an RTX 4090. One run each, read only by the author of the prompts.

| Model | Cards with notes | Impression |
| --- | ---: | --- |
| qwen3.8:27b | 6 of 6 | Best at cause and effect. Sometimes pads |
| gemma4:26b | 6 of 6 | Fastest, about 5 seconds a card once loaded. Short and clear. Its moments sometimes miss the rule, and on a later card it got simple arithmetic wrong |
| ministral-3:8b | 5 of 6 | Long and often confused. Not recommended |

Letting qwen3.8 reason freely before answering was tried and dropped. It could spend over a minute and return nothing. So was asking the model to find its own contradictions, because nearly everything it flagged was correct.

To read them yourself, run `python evals/notes.py target/release/ideate gemma4:26b 11434`.

For current releases, licensing and competitors, use the [research skill](../skills/ideate/SKILL.md) and record dated sources.
