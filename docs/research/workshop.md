# How the workshop finds a good idea

[Research notes](../research.md) | [Models](../models.md) | [How cards are put together](../../catalog/README.md)

On 2026-12-25 we took the workshop apart because services kept drifting into ordinary software. The cause was not where we expected. This page records what was measured, what other people have found and what changed. The work was read mostly from abstracts and summaries, so follow the links before quoting it.

## The judge was reading positions

Until now one request scored four pitches in a list and chose one. We showed the same six sets forward and backward. Whichever pitch was read last got the best score, or close to it, 10 times out of 12. The workshop was choosing by position.

| How it judges | Same winner in both orders | Found a strong pitch hidden among the others |
| --- | ---: | ---: |
| A score next to each argument, all in one request | 4 of 12 | 4 of 6 |
| All the arguments first, then a ranking by name | 14 of 24 | 4 of 12 |
| Every pair against each other | 7 of 12 | 5 of 6 |
| **One pitch at a time, with nothing next to it** | **9 of 10** | **5 of 5** |

The hidden pitches were written by us, so that column measures whether the judge shares our taste. Studies of model judges report the same [order effect](https://www.mdpi.com/2078-2489/16/8/652) for larger models too.

A single score out of 100 put half the ideas on 84. Four marks out of ten separate them better. What they ask changed later the same day.

## Culling what a person would cull

A person flicking through ideas says no in seconds, mostly for two reasons: it would be done in two minutes, or it sounds lovely and makes no sense. The first set of marks missed both. "Press a button and a goose honks" got 9 out of 10 for being clear, which made up for everything else.

The reader now answers four questions, always about one idea at a time:

1. **How much is there?** Enough for a small team to work on for months, or over in two minutes. This counts double.
2. **Does it hang together?** Each step leads to the next, or it is a mood and a metaphor.
3. **Is it new**, and a pleasure to hear about?
4. **Would it make an ordinary week better**, or would somebody play one more round?

Only the better of the last two counts, so plainly useful is enough and so is strange. Too low on either of the first two, or on both of the others, and the idea is out. An old or unusual platform is never a reason against it.

We tested this on 42 ideas written for the purpose. The rule was settled on the first 22. The other 20 had not been seen before.

| Let through, in two rounds | Settled on | Not seen before |
| --- | ---: | ---: |
| Two-minute gimmicks | 0 and 0 of 8 | 0 and 0 of 6 |
| Nonsense that sounds good | 0 and 0 of 6 | 0 and 0 of 6 |
| Whole products, plain ones and retro games among them | 8 and 6 of 8 | 7 and 7 of 8 |

We wrote both the good and the bad ones, and real ones are less clear cut. The same reader looks twice: at each of the twenty pitches, and at the finished write-up. When the app is working ahead, a finished idea that fails is dropped. One you asked for is always shown, with what the reader worried about.

If you say what you are into, a fifth mark asks how well an idea suits you, and what you said you do not want is dropped too.

## Many ideas, few survivors

- **The best idea counts, not the average one.** It depends on how many there are, how good they are and how much they differ. ([Girotra, Terwiesch and Ulrich](https://www.nonformality.org/wp-content/uploads/2010/03/girotra-terwiesch-ulrich.pdf))
- **Different methods beat asking one method for more.** Mixing small pools from several prompts gives more variety. ([Meincke, Mollick and Terwiesch](https://arxiv.org/abs/2402.01727))
- **Choosing is the bottleneck.** Model rankings often disagree with people. ([Si and others](https://arxiv.org/abs/2409.04109))
- **A model cannot fix its own work by looking again.** Without something new to go on, a second look can make it worse. ([Huang and others](https://proceedings.iclr.cc/paper_files/paper/2024/file/8b4add8b0aa8749d80a34ca5d941c355-Paper-Conference.pdf))
- **Your own choices say more about your taste than everybody else's.** ([DesignPref](https://arxiv.org/abs/2511.20513), for screen designs)

So each writer now works alone, with a method and an audience of their own, and brings five ideas. Twenty ideas are marked one at a time. The best from each writer goes on the table and the best of those is written up. When the app works ahead by itself, it drops ingredients that led nowhere good and moves on.

## What we learned about prompts

| What we tried | What happened |
| --- | --- |
| A long list of things to avoid | The model kept circling them. Saying what a service is worked better: a library, a pen pal club, a lost property office |
| "It is software that works with what people type" | Every idea became "the app tracks your…" |
| Telling writers that people use it in a browser | Ideas about software instead of ideas about people |
| Asking for the choice that hurts | Several games contained the words "the choice that hurts is" |
| Letting the model think in private first | 6,000 to 7,000 tokens and over a minute for one table, and one answer never arrived |
| Letting Qwen4 think for at most 1,200 tokens before it pitches | Lost to not thinking, 3 to 6 with 3 undecided, and took longer |
| Starting each idea from something people do, hide or argue over | Lost to leaving it out, 1 to 5 with 6 undecided |
| A second round when nothing was good | 40 more seconds for the same marks |

Keep prompts short, give each request only what it needs, and put a few different examples where a rule would go. Anthropic describes the same approach as [context engineering](https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents).

## Tools follow the idea

A card is dealt with a language before there is an idea, so a strategy game could land on a tool for visual novels. Once the design is settled the model now checks the dealt tools against it. It keeps them unless the design needs something else, and can only trade within the platform and your filters. The card itself never changes.

## Old against new

A different local model, qwen3.8:27b, compared the winners for the same 19 cards without knowing which was which. Each pair was asked in both orders and only counted when both answers agreed.

| | New | Old | Undecided |
| --- | ---: | ---: | ---: |
| Services | 9 | 0 | 1 |
| Games, apps and tools | 4 | 1 | 4 |

About half of these cards were also used while changing the prompts, so expect less on new ones. It compares pitches and not finished cards, and no person has done the same comparison yet.

### A newer writer

On the same day Qwen4 35B A3B, released this month, wrote for the same 12 new cards as gemma4:26b, with the same prompts. Gemma 4 31B compared the winners blind, so any family feeling would have helped the other side. Qwen4 won 8, lost 1 and 3 were undecided. It is now the first choice when it runs from a file. Before that we tried devstral-small-2 as the judge. It chose by position every single time, so its verdicts were thrown out.

The price is time. Twenty ideas and twenty readings take about twice as long as before.


## A clearer pitch for apps, tools and services

On December 25 we replayed the eight non-game cards from the twelve-card team comparison with the original four writers and Qwen4 35B A3B IQ4_XS. Each writer now says what goes in, what happens to it and what comes back, then shows one real case. The first reader sees both lines. Game pitches keep their old instructions.

| Same eight cards | Earlier wording | New wording |
| --- | ---: | ---: |
| Finished write-up scored above 16 | 4 | 7 |
| Pitch scored at least 26 and finished above 16 | 4 | 7 |
| Pitch scored at least 28 and finished above 16 | 3 | 3 |

The card about weddings and repairs used to tell us how someone felt about finishing a repair. The new version compared the cost of a temporary fix, a kit and a tailor. One service went the other way. A proposal to record a minute of sound every night failed the final check.

This was one run on familiar cards with the same model writing and judging. The first twelve ideas for a filter use the lower pitch threshold. The change helped there. It has yet to improve the stricter result or win a blind comparison with people.

## Keeping the original combination

A saved service from the pair “villains on a budget” and “tipping” became Field Cast, an audio marketplace. The study interpreted the first concept as making low-budget films. The pitch tipped a recorder, then the write-up changed the tip to a fixed revenue share. A match to one ingredient used to be enough.

Now the study gets the intended meaning from each deck entry. The reader traces what each ingredient contributes to a single experience. A setting, a rule and a consequence can come from different ingredients. For English pitches and write-ups, the reader can support a creative transformation with distinct excerpts from the experience itself when the original words are gone. Titles and the explanation of the inspiration do not count. Other output languages use the reader for the final check.

One local Qwen4 IQ4_XS replay rejected the result. It did not produce a replacement. A subsequent change allows one new set of pitches if no combination survives, and one rewrite if the final draft drifts. The automated tests exercise the pitch retry with scripted answers. This is still an experiment, and the word check may reject a good paraphrase.
