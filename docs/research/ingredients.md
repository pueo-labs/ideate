# From a pair to a pitch

30 December 2026 · [Catalog](../../catalog/README.md) · [Workshop evidence](idea-lab.md) · [Evaluation plan](../../ROADMAP.md)

## Leave the first decision open

A one-line roll supplies ingredients and a compatible medium. Try reading it aloud before opening the Lab. Can you imagine two different things? A direction that immediately prescribes a scoring system, business model or conflict can take that choice away.

[Doshi and Hauser's short-story experiment](https://pubmed.ncbi.nlm.nih.gov/38996021/) found that access to AI ideas could improve individual ratings while making stories more similar. It studied stories. Whether this happens with software pitches is an open question. Keep the original card visible, let writers start from different interpretations, and compare the decisions people make across pitches. A hundred different titles can still hide one familiar idea.

## What belongs in a deck

Edition 5 adds three sets of 128 entries, drafted with agent assistance. Each of the 24 new worlds has eight familiar and eight unusual entries. Each entry has a short name, a starting article, an action, a Lab role and a possible audience. The latter three are creative suggestions. Article checks varied by set, and some requests were rate limited. Recheck sources before treating an analogy as a fact.

| Source | A behavior to borrow | A question to leave open |
| --- | --- | --- |
| Gators | Leave a pool that others depend on when water recedes | Who gets through a shortage because of work done earlier? |
| Construction | Decide what has to go in before the wall closes | What becomes costly to change after the next step? |
| Running | Pick a sustainable pace | When does slowing down get more people to the finish? |

The [National Park Service](https://www.nps.gov/ever/learn/nature/alligator.htm) describes how alligator holes retain water and shelter other animals during dry periods. They can also attract predators. A source with two consequences gives a writer something to argue about. The biology supplies inspiration. It cannot establish demand for a product.

## Keep the target honest

[General morphological analysis](https://www.swemorph.com/blurbs/gma-blurb-eng.pdf) describes checking combinations of parameters for mutual consistency. In Ideate the concept pairing and the technical route answer separate questions. Different worlds keep the draw surprising. Platform intersection, language, family and capabilities constrain the route. The [cc65 project](https://cc65.github.io/) lists NES C support. Ideate's NES route specifically allows a turn-based character grid and controller input. The compiler alone cannot prove that a proposed game fits.

## One pair, two readings

Run these commands without a model.

```sh
ideate roll --pair running,gators --platform nes --kind game
ideate roll --pair running,gators --kind service --topic business --runs cloud
```

**Literal game sketch.** Get two runners to a finish flag on a marsh grid. A runner can sprint two spaces or walk one. A sprint draws the nearest gator one square toward the splash. Can the first runner lure it away without blocking the second? Try six turns on paper with a directional pad and one sprint button. Define ties before scoring a run.

**Business sketch.** An organizer knows the number of runners still on the course and the stock at each aid station. When a station requests a resupply, a dispatcher sees which earlier station can spare a crate while retaining a reserve for the slowest group. Compare with a fixed reserve using last year's check-ins. Count shortages and unnecessary transfers. A volunteer confirms each move. Reject the idea if the simple reserve works as well.

These are editorial examples. Neither is a measured result. Pacing changes when demand arrives. The refuge changes what the dispatcher may move. If deleting an ingredient leaves the same choice, ask for another pitch.

## Review the picture separately

Show one decision from the winning example. A game view should let someone point to the player, goal and consequence. A business view should show the triggering event, recommendation and remaining reserve. Ask a second reader to predict the next action from the image, then reveal the text. Record mismatches. A service event can use the local renderer. Model artwork remains an optional illustration and cannot establish device compatibility.

## Repeatable checks

The edition test enumerates eligible unordered pairs. Replay tests check four previous route packs. The long-session suite checks 1,000 draws per lane. For a manual sample use `ideate roll --seed 77 --count 100`. This sample included “Promises × juggling” and “Gators × room service”, but also “Little free libraries × stores with no cashiers”. Different worlds can still be close in meaning. Test for this with readers before adding more exclusion rules. Preserve the original schedule with each release.
