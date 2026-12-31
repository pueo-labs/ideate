//! Continue a brainstorm in another assistant without authorizing implementation.
use crate::{Card, fidelity, label};
use serde_json::Value;

/// The whole note. `folder` is for a project folder, where the idea is already in a file.
pub fn handoff(card: &Card, saved: Option<&Value>, folder: bool) -> String {
    let (built, warning) = card.resolve_build(saved);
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
    if folder && let Some(warning) = warning {
        section("Saved route check", &warning);
    }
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
        "- Which claims would change the decision if they were wrong? Check those first.".into(),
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
        section("What to verify", &checks(card, saved, &built, false));
    }
    section(
        "Optional approach outside Ideate",
        &steps(&built, experiment(card, saved)),
    );
    out
}

/// Keep the original receipt for eligibility even when the workshop switched routes.
pub(crate) fn checks(
    card: &Card,
    saved: Option<&Value>,
    built: &Card,
    include_candidate: bool,
) -> String {
    let mut out = String::from(
        "These are leads, not verified findings. For each target, record the date, supported versions, license, cost and evidence for or against the choice. Mark anything untested.\n",
    );
    let (_, links) = saved.map(fidelity::saved_references).unwrap_or_default();
    if links.is_empty() {
        out.push_str("\nNo source links recorded in the selected notes.");
    } else if include_candidate {
        out.push_str(&links);
    }
    let describe = |out: &mut String, label: &str, route: &crate::Route, language: &str| {
        let ev = crate::route_evidence(&route.id);
        out.push_str(&format!(
            "\n\n### {label} for {} | {} in {}\n\n{} {}\n\nRecorded evidence ({}): {}. {}\n\nTest to try: {}\n\nCatalog references:\n",
            crate::display_name(&card.platform),
            route.id,
            crate::display_name(language),
            route.requires.join(" "),
            route.limits.join(" "),
            ev.version,
            ev.line(),
            ev.gaps.first().map(String::as_str).unwrap_or_default(),
            route.test
        ));
        for url in &route.sources {
            out.push_str(&format!("\n- <{url}>"));
        }
    };
    // The inline brief already contains the candidate requirements and test.
    // RESEARCH.md stands alone; inline handoff still notes candidate evidence gaps.
    if include_candidate {
        describe(&mut out, "Candidate", &built.route, &built.language);
    } else {
        let ev = crate::route_evidence(&built.route.id);
        out.push_str(&format!(
            "\n\nCandidate evidence ({}, {}): {}. {}",
            built.route.id,
            ev.version,
            ev.line(),
            ev.gaps.first().map(String::as_str).unwrap_or_default()
        ));
    }
    // A matching OS alone can pair a command-line tool with an audio driver.
    let shared = |route: &crate::Route| {
        built
            .route
            .capabilities
            .iter()
            .filter(|tag| {
                !matches!(tag.as_str(), "offline" | "std-only" | "self-hosted")
                    && route.capabilities.contains(tag)
            })
            .cloned()
            .collect::<Vec<_>>()
    };
    let alternative = card
        .ways()
        .into_iter()
        .filter(|(r, _)| r.id != built.route.id)
        .map(|(r, lang)| (r, lang, shared(r)))
        .filter(|(_, _, tags)| !tags.is_empty())
        .max_by_key(|(r, lang, tags)| (tags.len(), *lang == built.language, r.id == card.route.id));
    if let Some((other, language, tags)) = alternative {
        describe(&mut out, "Alternative", other, language);
        let platforms: Vec<&str> = card
            .platform
            .split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        let diff =
            crate::compare_routes(&built.route, other, &platforms, &crate::Priority::DEFAULT);
        out.push_str(&format!(
            "\n\nShared capabilities: {}. Trade-offs vs {}: gains ({}); sacrifices ({}). Compare the same interaction on both routes. Which requirement or failure would rule one out?",
            tags.join(", "),
            built.route.id,
            diff.gains.join("; "),
            diff.sacrifices.join("; ")
        ));
    } else {
        out.push_str("\n\nNo second route found with matching constraints and a shared project capability. Keep the constraints fixed unless the owner changes them.");
    }
    out
}

pub(crate) fn experiment<'a>(card: &'a Card, saved: Option<&'a Value>) -> &'a str {
    if let Some(next) = saved
        .and_then(|s| s["notes"]["next"].as_str())
        .map(str::trim)
        .filter(|t| !t.is_empty())
    {
        return next;
    }
    if !card.is_seed() {
        return &card.test;
    }
    match card.kind.as_str() {
        "game" => {
            "Play two rounds on paper. After the first loss, can the player explain what they will try differently and why?"
        }
        "service" => {
            "Replay a missed event and a duplicate on paper. Can the operator tell which result was delivered and what still needs attention?"
        }
        "tool" => {
            "Give someone a sample input and a broken copy. Can they spot the correct output and recover without losing the original?"
        }
        "firmware" => {
            "Sketch a power cut midway through the main action. Can the owner tell what state the device resumed in and recover safely?"
        }
        _ => {
            "Give someone a sketch of the first screen and a real task. Can they finish unaided and find their work on a return visit?"
        }
    }
}

fn steps(card: &Card, first: &str) -> String {
    let goal = card.concept_goal();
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
         3. **Check feasibility.** One candidate is {language} with {route}. {limits}{old}\n\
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
    fn a_switched_route_compares_against_the_original_under_the_same_constraints() {
        let card = crate::Deck::new(
            crate::Filter {
                kind: "game".into(),
                platform: "windows,macos,linux".into(),
                language: "rust".into(),
                era: "modern".into(),
                ..Default::default()
            },
            3,
        )
        .unwrap()
        .at(0);
        let other = card.ways()[1].0;
        let saved = json!({"parent":card.id,"build":{"route":other.id},"sources":[
            {"kind":"stack","url":"https://example.invalid/docs"},
            {"kind":"stack","url":"https://example.invalid/docs"},
            {"kind":"stack","url":"https://example.invalid/>\nBAD"},
            {"kind":"platform","url":"file:///BAD"},
            {"kind":"BAD","url":"https://example.invalid/BAD"}
        ]});
        let text = checks(&card, Some(&saved), &card.built(Some(&saved)), true);
        assert_eq!(text.matches("https://example.invalid/docs").count(), 1);
        assert!(!text.contains("BAD"));
        let (candidate, alternative) = text.split_once("### Alternative").unwrap();
        for (part, route) in [(candidate, other), (alternative, &card.route)] {
            assert!(part.contains(&format!("{} in Rust", route.id)), "{part}");
            assert!(part.contains(&crate::display_name(&card.platform)));
            assert!(part.contains(&route.test) && part.contains(&route.sources[0]));
        }
    }

    #[test]
    fn sharing_only_the_os_or_offline_mode_is_not_a_useful_comparison() {
        let card = crate::Deck::new(
            crate::Filter {
                kind: "tool".into(),
                platform: "windows,macos,linux".into(),
                language: "rust".into(),
                ..Default::default()
            },
            739,
        )
        .unwrap()
        .at(3);
        assert_eq!(card.route.id, "rust-std-cli");
        assert!(!card.ways().iter().any(|(r, _)| r.id == "rust-cpal"));
        let text = checks(&card, None, &card, true);
        assert!(!text.contains("rust-cpal") && !text.contains("Shared capabilities: offline."));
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
