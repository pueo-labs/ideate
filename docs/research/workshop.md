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

A single score out of 100 put half the ideas on 84. Four marks out of ten separate them: is it new, does somebody want it, does it work, and is it clear from one sentence.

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

The price is time. Twenty ideas and twenty readings take about twice as long as before.
