//! What to give somebody who is going to build an idea. A write-up reads like a finished plan and
//! an agent follows it to the letter. This says that it is an idea, asks for the thinking first
//! and only then for the building.
use crate::{Card, display_name, fidelity, label};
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
        "# {name}: handoff\n\nI have an idea for {article} {what} and I want your help to build it exceptionally well. This is a starting point and not a specification. It came out of a brainstorm, nobody has checked it, and parts of it are probably wrong. Think it through with me before you write code.\n"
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
                "{} These do not belong together, and that is the point. There is no idea yet, only the ingredients. Before anything else, read about each of them, pitch me at least four different products that each grow out of a specific fact, and say which one you would build and why.",
                card.premise
            )
        } else {
            card.why.clone()
        },
    );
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
    section("What I would like you to do", &steps(&built, &name));
    section("How I want us to work", RULES);
    if !folder {
        section(
            "Everything I have so far",
            &fidelity::brief(card, saved)
                .replace("\n#", "\n###")
                .replacen("# ", "### ", 1),
        );
    }
    out
}

fn steps(card: &Card, name: &str) -> String {
    let platform = display_name(&card.platform);
    let language = display_name(&card.language);
    let sources = card.route.sources.join(" ");
    let old = if card.route.legacy() {
        " This is an older platform, so find out what people who still build for it use today: maintained compilers and libraries, accurate emulators, how it gets onto real hardware, and which limits are real."
    } else {
        ""
    };
    format!(
        "1. **Think it through.** Tell me in plain words what you understand {name} to be, what is strong about it and what does not hold up. Offer a better version if you see one.\n\
         2. **Research it in detail.** Look at the closest things that exist, the subject itself and what people complain about today. Use current, primary sources and write down the links and the date.\n\
         3. **Settle the stack.** The suggestion is {language} on {platform}. Check whether that really suits this idea. Look up the current stable versions, the official documentation and the best practices of today, even if the language or the platform is an old one.{old} Suggest something else if it is clearly better, and say why. Start from: {sources}\n\
         4. **Design it.** Work out how it looks, feels and behaves, including what goes wrong, an empty first start, and people who use a keyboard or a screen reader. Show me the main screen or the main loop before building the rest.\n\
         5. **Write it down.** Make a folder with a detailed README.md, a ROADMAP.md with the waves of work, and docs/ with the research, the design, the architecture and the decisions with their reasons.\n\
         6. **Set up a repository.** Use Git from the first day, and a private remote if I am signed in to one here. Never make anything public without asking me.\n\
         7. **Build it in waves.** Start with the riskiest part. Every wave ends in something I can run, with tests, and with notes on what was learned. Go around again on whatever is only good enough.\n\
         8. **Finish on one branch where CI passes**, with formatting, lint, tests and a build for every platform it promises."
    )
}

const RULES: &str = "- **It costs $0.** Electricity and the quota of this tool are fine. No paid services, API keys, hosting, assets or trials that turn into bills. If something needs money later, such as a store account or a signing certificate, put it on a list and carry on without it.\n\
- **Few dependencies.** Each one has a reason, a license that fits and somebody who still looks after it.\n\
- **Ask me only what changes the result.** For everything else pick what is sensible and write down why.\n\
- **Say what is true.** Tell me what you ran and what you did not. A plan, a mockup or a passing build does not prove that it works.\n\
- **Quality first.** I would rather have less that is excellent than more that is rushed.";

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_handoff_asks_for_thinking_before_building() {
        let card = crate::Deck::new(Default::default(), 42).unwrap().at(0);
        let raw = handoff(&card, None, false);
        assert!(raw.contains(&card.premise) && raw.contains("pitch me at least four"));
        let saved = json!({"model":"m","text":"Late Start · A clock for people who are late.","review":{"breaks":"Nobody sets it twice."},
            "notes":{"name":"Late Start","tagline":"A clock that forgives","moment":"m","example":"e","risk":"It gets boring.","next":"n","scene":"s","hook":"It waits for you.","full":"f"}});
        let full = handoff(&card, Some(&saved), false);
        assert!(full.starts_with("# Late Start: handoff"));
        for part in [
            "not a specification",
            "A clock that forgives",
            "It waits for you.",
            "Nobody sets it twice.",
            "It gets boring.",
            "ROADMAP.md",
            "docs/",
            "private remote",
            "waves",
            "CI passes",
            "$0",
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
