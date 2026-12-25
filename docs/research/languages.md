# Languages, scripts and local humor

Design research, 2026-12-23. [Research index](../research.md) | [Native UI](native.md) | [Creative process](creativity.md)

A user might read the controls in French, browse jokes in Brazilian Portuguese, choose Kotlin for the project and ask for ideas about the early Japanese mobile web. Keep all four choices independent. Do not infer cultural identity from language, keyboard, IP address or country. This document proposes an offline design. No translation pack or script rendering is certified here. Since then, finished ideas can be [written in other languages](../models.md#ideas-in-your-language) by a local model. The rest of this page is still a proposal.

## What a language setting means

| Setting | Example | Effect on replay |
| --- | --- | --- |
| Interface locale | `fr-CA` | Changes controls, dates and numbers. Leaves the deck alone. |
| Card language | `pt-BR` | Selects a presentation of the same semantic card. Record the actual fallback and text pack digest to reproduce the wording. |
| Programming language | `kotlin` | Existing `--language` filter. Constrains eligible implementation routes. |
| Inspiration packs | Early mobile web, specific decade and place | Changes the eligible concepts. Include their versions and digests in the generation receipt. |

Use separate semantic and presentation fixtures. A visual language switch must preserve IDs, selection order, saved cards, undo history and the next random draw. An explicit filter for ideas available in a particular translation changes the eligible set and therefore belongs in the generation receipt. An original local joke that changes the rule or user benefit needs a new concept ID linked to its parent.

## Identifiers and missing translations

Follow [BCP 47 language tags](https://www.rfc-editor.org/info/rfc5646/) and [RFC 4647 lookup](https://www.rfc-editor.org/info/rfc4647/). Pin a snapshot of the [IANA Language Subtag Registry](https://www.iana.org/assignments/language-subtag-registry/language-subtag-registry) for offline validation. These examples were checked against that registry.

| User choice | Tag | Decision |
| --- | --- | --- |
| Klingon | `tlh` | Accept deprecated `i-klingon` on import and record its preferred form `tlh`. Preserve case in the translated words. |
| Quenya | `qya` | Store separately from Sindarin. Require an explicit orthography and editorial conventions for coined terms. |
| Sindarin | `sjn` | A search for Elvish can offer both languages for the user to choose. Neither language automatically supplies missing terms for the other. |
| Tengwar | `Teng` script subtag | For example, `qya-Teng` identifies Quenya written in Tengwar. Language, writing system, spelling conventions and font coverage require separate checks. |
| User-invented language | `x-orbit` | A private-use tag has meaning by agreement. Namespace the pack by author and stable ID to prevent collisions. |

Normalize tag casing and preferred aliases at import. Resolve ordered user preferences by lookup, skipping incompatible scripts unless a pack declares a reviewed alternate rendering. For example, `zh-Hant-HK` may fall back to `zh-Hant`. Do not silently use a generic Chinese pack that only contains simplified characters. Fall back to the original complete card with a visible language label when needed. Keep translated navigation available. Show coverage separately for controls, cards, implementation guidance and briefs. A tag supplies no vocabulary or permission to redistribute a dictionary.

## Designing author-supplied packs

Start with two kinds of data. A translation overlays stable message IDs. A content pack contributes original ideas and must pass the same product, compatibility and rights checks as the starter catalog. The following is an illustrative translation record, not an importable file.

```json
{
  "schema": 1,
  "id": "example.board.es",
  "version": "0.1.0",
  "locale": "es",
  "sourceLocale": "en",
  "concept": "permit-office",
  "sourceRevision": 3,
  "review": "draft",
  "messages": {
    "title": "Permiso para salvar el mundo",
    "premise": "El asteroide llega en seis minutos. La junta solo permite construir glorietas. Disfraza tu cañón de jardín."
  }
}
```

1. **Export a template.** Include the original text, screenshot context, typed placeholders, glossary, target audience, tone, non-negotiable mechanic and the premise behind the joke. Include expected plural variants and reference examples without forcing English word order.
2. **Validate locally.** Bound input size, nesting, record count, text length and substitution output. Reject duplicate keys, unknown IDs, invalid UTF-8, placeholder type changes, missing fallback branches, control sequences, path traversal and executable content. Accept data only. Import no remote assets, scripts or external formatters.
3. **Review provenance.** Record author, attribution terms, source revisions, allowed redistribution, reviewer language proficiency and review date. Keep private material local by default. Check licenses for vocabulary, fonts, images and excerpts independently. Community review can flag invented terminology, disputed reconstructions and material unsuitable for redistribution.
4. **Preview before enabling.** Show exact coverage, stale strings, conflicts, proposed overrides, missing glyphs and a representative sample in context. Store immutable versions with digests and user-defined precedence. Retain prior versions for replay and rollback. An unavailable pack must never silently change a replay.
5. **Keep AI optional.** Send only selected text to an authorized translation route. Save suggestions as drafts with model and source provenance. A successful schema check establishes structure only. Human review decides whether a joke or technical recommendation survives.

## Preserve intent, then test the joke

Translate action labels, hard requirements, numbers, costs, restrictions and test outcomes precisely. For comic pitches, let a writer recreate the tension in a familiar local setting. A planning committee might become a festival jury if the same deadline, approval constraint and camouflage puzzle remain. Replacing camouflage with bribery changes play and deserves another card. Keep the user-facing title independent of the canonical ID.

Give writers complete sentences and permission to reorder named fields. [W3C's composite-message guidance](https://www.w3.org/International/articles/composite-messages/index.en.html) explains the trouble with joining translated fragments. Evaluate a constrained subset of [Unicode MessageFormat](https://www.unicode.org/reports/tr35/tr35-messageFormat.html) for plural, gender and other choices. Provide a plain full-sentence fallback where locale data is missing.

Maintain independent collections for historical references, living traditions, older online communities and current jokes. Label every time-sensitive reference with place, period, context, sources and a review date. Preserve an archival version even after retiring a stale default. Invite contributors with relevant lived experience to review contemporary and historical context. For living heritage, use [UNESCO's ethical principles](https://ich.unesco.org/en/ethics-and-ich-00866) to guide community participation and respect limits on sharing. No region or language represents one sense of humor.

## Rendering and search

- Preserve the original UTF-8. Build a separate normalized search key using [Unicode normalization](https://unicode.org/standard/reports/tr15/). Test canonical equivalents such as precomposed and decomposed accents. Make case and diacritic folding language-aware. An insensitive search can merge distinct words, especially where case carries meaning.
- Move the cursor and erase by [extended grapheme cluster](https://unicode.org/reports/tr29/). Use [line-break opportunities](https://www.unicode.org/reports/tr14/) and measured widths. Test Thai word boundaries and Japanese punctuation without relying on spaces.
- Apply the [bidirectional algorithm](https://unicode.org/reports/tr9/) and isolate embedded IDs, dates and commands in right-to-left text. Render logical source order in machine exports. Never reverse a string by hand.
- Qualify font fallback and [text shaping](https://harfbuzz.github.io/shaping-concepts.html) for Arabic joining, Indic clusters and combining marks. Verify cursor positions, selection, copying and accessible names. Test the actual desktop renderer and each supported terminal. The current terminal's conservative character-width estimate and whitespace wrapping cannot establish these guarantees.
- A custom font using [private-use characters](https://unicode.org/faq/private_use.html) requires an explicit mapping and compatible font. Offer reviewed transliteration, readable export and a visible fallback when unavailable. Do not require a community font for the main controls.

## Validation before declaring support

Exercise accented, expanded and mirrored pseudo-locales first. Then test real text with readers across Latin, Han, right-to-left, Indic and Southeast Asian scripts, plus volunteer-reviewed constructed languages. Cover installation offline, tag aliases, malformed data, missing translations, removal, replay and rendering after resize. Require identical underlying card IDs across display-only switches and zero changed platform, cost or feasibility claims in reviewed fixtures.

Compare literal and locally rewritten pitches using counterbalanced sets of matched concepts. Each reader sees only one version of a concept. Have readers explain the action before rating amusement, clarity and willingness to try it. Measure later prototype attempts separately. Report uncertainty by reader and concept, translation coverage, cohort size and disagreements without ranking cultures. [IGDA's localization QA guidance](https://igda.org/news-archive/how-to-get-the-most-from-lqa-what-it-is-and-best-practices/) supports testing in context. [Zangari et al.](https://aclanthology.org/2025.emnlp-main.1419/) found weaknesses in model understanding of puns. That evidence motivates review but does not predict how any particular language community will receive these cards.
