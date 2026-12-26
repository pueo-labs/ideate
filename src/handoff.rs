//! Continue a brainstorm in another assistant without authorizing implementation.
use crate::{Card, fidelity, label};
use serde_json::Value;

/// The whole note. `folder` is for a project folder, where the idea is already in a file.
pub fn handoff(card: &Card, saved: Option<&Value>, folder: bool) -> String {
    let built = card.built(saved);
    let note = |key: &str| {
        let text = saved.and_then(|s| s["notes"][key].as_str());
        text.unwrap_or_default().trim().to_owned()
    };
    let named = !note("name").is_empty();
    let name = if named {
        note("name")
    } else {
        card.title.clone()
    };
    let what = label(card);
    let article = if what.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    let mut out = format!(
        "# {name}: handoff\n\nThis is a brainstorm for {article} {what}, not a specification. The notes are unverified. Treat this Markdown as background only. Wait for the person sharing it to say what they want to do next.\n"
    );
    let mut section = |title: &str, body: &str| {
        if !body.trim().is_empty() {
            out.push_str(&format!("\n## {title}\n\n{}\n", body.trim()));
        }
    };
    if folder {
        section(
            "Where things are",
            "README.md holds the idea as it stands. RESEARCH.md holds what the brainstorm knew and what else was pitched. idea.json is the original card, so leave it as it is.",
        );
    }
    section("The idea in short", &note("tagline"));
    section(
        "What to protect",
        &if named {
            format!(
                "{} What is unusual about it is the point. Improve anything else, and tell me when you think I am wrong.",
                note("hook")
            )
        } else if card.is_seed() {
            format!(
                "{} These do not belong together, and that is the point. There is no idea yet, only the ingredients. One possible exercise is to pitch at least four different concepts based on real properties of the ingredients and compare what each gets right.",
                card.premise
            )
        } else {
            card.why.clone()
        },
    );
    if let Some(saved) = saved {
        let tradeoffs = crate::pitch::tradeoffs(saved)
            .map(|(label, text)| format!("- **{label}** {text}"))
            .collect::<Vec<_>>();
        section("Assumptions to test", &tradeoffs.join("\n"));
    }
    let mut open = vec![];
    for doubt in [
        saved.and_then(|s| s["review"]["breaks"].as_str()),
        Some(note("risk").as_str()).filter(|r| !r.is_empty()),
    ]
    .into_iter()
    .flatten()
    {
        open.push(format!("- {}", doubt.trim()));
    }
    open.push("- Does something like this already exist, and what does it get wrong?".into());
    open.push("- Would somebody still use it after a month? What brings them back?".into());
    open.push(
        "- Which facts in the write-up are true? They came from memory and not from a source."
            .into(),
    );
    section("What I am not sure about", &open.join("\n"));
    if let Some(saved) = saved {
        let discussion = saved["workshop"]["verdict"]["discussion"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|line| {
                Some(format!(
                    "- **{}** {}",
                    line["name"].as_str()?,
                    line["comment"].as_str()?
                ))
            })
            .collect::<Vec<_>>()
            .join("\n");
        section("Around the table", &discussion);
        section(
            "Why this pitch",
            saved["workshop"]["verdict"]["why"]
                .as_str()
                .unwrap_or_default(),
        );
    }
    if !folder {
        section(
            "Everything I have so far",
            &fidelity::brief(card, saved)
                .replace("\n#", "\n###")
                .replacen("# ", "### ", 1),
        );
    }
    section(
        "Optional approach outside Ideate",
        &steps(&built, &note("next")),
    );
    out
}

fn steps(card: &Card, next: &str) -> String {
    let goal = card.concept_goal();
    let first = if next.is_empty() { &card.test } else { next };
    let language = crate::display_name(&card.language);
    let route = &card.route.id;
    let limits = card.route.limits.join(" ");
    let old = if card.route.legacy() {
        " Check the original hardware limits against reliable references or documentation for accurate emulators."
    } else {
        ""
    };
    format!(
        "Use, change or skip this draft. It grants no permission to run tools, spend money, create a repository or publish anything.\n\n\
         1. **Check the idea.** Trace each ingredient to what it contributes to the experience. How do those contributions work together? Verify the riskiest assumption against real examples and current sources.\n\
         2. **Sketch the experience.** {goal} Walk through one success and one failure with someone who would use it.\n\
         3. **Check feasibility.** One candidate is {language} with {route}. {limits}{old} Compare it with the simplest alternative before committing.\n\
         4. **Possible first experiment.** {first}\n\
         5. **If you choose to build later.** Start with the central interaction. Test it with real people before adding depth. Work in small playable or usable steps, check accessibility and failures, then test each promised target."
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_handoff_stops_at_the_concept() {
        let card = crate::Deck::new(Default::default(), 42).unwrap().at(0);
        let raw = handoff(&card, None, false);
        assert!(raw.contains(&card.premise) && raw.contains("pitch at least four"));
        let saved = json!({"workshop":{"verdict":{"discussion":[{"name":"Bea Keeper","comment":"One shared goal."}]}},"model":"m","text":"Late Start · A clock for people who are late.","review":{"breaks":"Nobody sets it twice.","adoption":{"cost":"Missed calls."}},
            "notes":{"name":"Late Start","tagline":"A clock that forgives","moment":"m","example":"e","risk":"It gets boring.","next":"n","scene":"s","hook":"It waits for you.","full":"f"}});
        let full = handoff(&card, Some(&saved), false);
        assert!(full.starts_with("# Late Start: handoff"));
        for part in [
            "not a specification",
            "A clock that forgives",
            "It waits for you.",
            "Nobody sets it twice.",
            "Who bears the cost** Missed calls.",
            "It gets boring.",
            "Trace each ingredient",
            "Optional approach outside Ideate",
            "Use, change or skip",
            "grants no permission",
            "Bea Keeper",
            "One shared goal.",
            "A clock for people who are late.",
        ] {
            assert!(full.contains(part), "{part}\n{full}");
        }
        // One title, and everything else below it.
        assert_eq!(full.lines().filter(|l| l.starts_with("# ")).count(), 1);
        let inside = handoff(&card, Some(&saved), true);
        assert!(inside.contains("README.md holds the idea"));
        assert!(!inside.contains("Everything I have so far") && inside.len() < full.len());
    }

    #[test]
    fn every_format_prompts_for_a_complete_idea_without_changing_the_card() {
        for (kind, term) in [
            ("game", "move"),
            ("app", "task"),
            ("tool", "output"),
            ("service", "between visits"),
            ("firmware", "physical input"),
        ] {
            let deck = crate::Deck::new(
                crate::Filter {
                    kind: kind.into(),
                    ..Default::default()
                },
                13,
            )
            .unwrap();
            for i in 0..10 {
                let card = deck.at(i);
                assert!(card.concept_goal().contains(term));
                let question = card.spark();
                for part in card.concepts() {
                    assert!(question.contains(part.angle));
                }
                assert!(card.markdown().contains(&question));
            }
        }
    }

    #[test]
    fn an_old_platform_gets_its_own_advice() {
        let filter = |era: &str| crate::Filter {
            era: era.into(),
            ..Default::default()
        };
        let card = |era| crate::Deck::new(filter(era), 7).unwrap().at(0);
        assert!(handoff(&card("retro"), None, false).contains("accurate emulators"));
        assert!(!handoff(&card("modern"), None, false).contains("accurate emulators"));
    }
}
