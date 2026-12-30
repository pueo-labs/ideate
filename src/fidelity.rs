//! Do a model's notes still belong to the card they were written for?
//!
//! These are plain rules, not a judgment of quality. They catch the mistakes models make
//! most often: a dropped condition, an invented number, developer talk in a story and the
//! same sentence used twice.
use crate::Card;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeSet, io::Write, path::Path};

pub(crate) fn check_locale(locale: &str) -> Result<(), String> {
    if locale.is_empty()
        || locale.len() > 64
        || locale
            .split('-')
            .any(|s| s.is_empty() || s.len() > 8 || !s.bytes().all(|c| c.is_ascii_alphanumeric()))
    {
        return Err("Use a language tag such as en, es, zh-Hant or tlh".into());
    }
    Ok(())
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Notes {
    /// What the finished product is called. Short cards only, like `full` and `hook`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The finished product: how it opens up, what is in it and where it ends up.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub full: String,
    /// Why somebody would pick this over what they have, and still use it months later.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hook: String,
    /// One specific time somebody uses it. On a short card, the whole product in brief.
    pub moment: String,
    /// The card's own test, worked through with real values.
    pub example: String,
    /// What is most likely to go wrong, and the cheapest way to find out.
    pub risk: String,
    /// One thing to try after the first build works.
    pub next: String,
    /// A still picture of the moment, for the optional mockup.
    pub scene: String,
    /// The idea in one short line.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tagline: String,
    /// Who it is for, and the moment they reach for it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub who: String,
    /// What is in it, one part to a line.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub parts: String,
    /// How it looks and sounds. Also directs the concept art.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub look: String,
    /// The closest things that exist, and what is different here.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rivals: String,
    /// Which true things about the ingredients it grew out of.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub roots: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Problem {
    pub field: &'static str,
    pub reason: String,
}

/// Every note, in reading order.
pub const FIELDS: [&str; 8] = [
    "name", "moment", "example", "full", "hook", "risk", "next", "scene",
];
/// Notes that make a finished idea easier to picture. Welcome, but never required.
pub const EXTRAS: [&str; 6] = ["tagline", "who", "parts", "look", "rivals", "roots"];
/// A short card grows into a whole product. A longer one only needs showing in use.
pub fn fields(card: &Card) -> impl Iterator<Item = &'static str> {
    let short = card.is_seed();
    FIELDS
        .into_iter()
        .filter(move |f| short || !matches!(*f, "name" | "full" | "hook"))
}
/// Longest useful note, in words. Prompts ask for less. A worked example has steps to show.
fn longest(field: &str) -> usize {
    match field {
        "name" => 8,
        "tagline" => 24,
        "example" | "full" | "parts" => 170,
        _ => 100,
    }
}

impl Notes {
    pub fn get(&self, field: &str) -> &str {
        match field {
            "name" => &self.name,
            "full" => &self.full,
            "hook" => &self.hook,
            "moment" => &self.moment,
            "example" => &self.example,
            "risk" => &self.risk,
            "next" => &self.next,
            "tagline" => &self.tagline,
            "who" => &self.who,
            "parts" => &self.parts,
            "look" => &self.look,
            "rivals" => &self.rivals,
            "roots" => &self.roots,
            _ => &self.scene,
        }
    }
    pub fn set(&mut self, field: &str, value: String) {
        *match field {
            "name" => &mut self.name,
            "full" => &mut self.full,
            "hook" => &mut self.hook,
            "moment" => &mut self.moment,
            "example" => &mut self.example,
            "risk" => &mut self.risk,
            "next" => &mut self.next,
            "tagline" => &mut self.tagline,
            "who" => &mut self.who,
            "parts" => &mut self.parts,
            "look" => &mut self.look,
            "rivals" => &mut self.rivals,
            "roots" => &mut self.roots,
            _ => &mut self.scene,
        } = value;
    }
    /// Everything except the scene, which only feeds the mockup.
    /// A short card has its idea filled out. A longer one already explains itself, so the same
    /// notes show it in use instead.
    pub fn text(&self, card: &Card) -> String {
        let (moment, example, full, next) = if !card.is_seed() {
            ("A moment", "Worked example", "", "Try next")
        } else {
            let name = self.name.trim();
            let moment = if name.is_empty() { "The idea" } else { name };
            let (example, full) = match card.kind.as_str() {
                "game" => ("How it plays", "The full game"),
                "app" => ("How it works", "The full app"),
                "service" => ("How it works", "The full service"),
                _ => ("How it works", "The full version"),
            };
            (moment, example, full, "Build this first")
        };
        [
            (moment, &self.moment),
            ("In one line", &self.tagline),
            ("Who it's for", &self.who),
            (example, &self.example),
            ("What's in it", &self.parts),
            (full, &self.full),
            ("Look and sound", &self.look),
            ("Why it lasts", &self.hook),
            ("What's out there", &self.rivals),
            ("Where it came from", &self.roots),
            ("Biggest risk", &self.risk),
            (next, &self.next),
        ]
        .into_iter()
        .filter(|(_, text)| !text.is_empty())
        .map(|(label, text)| format!("{label} · {text}"))
        .collect::<Vec<_>>()
        .join("\n\n")
    }
}

const SMALL: [&str; 21] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
    "twenty",
];
const TENS: [&str; 7] = [
    "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace('’', "'")
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .map(|w| w.trim_matches('\'').trim_end_matches("'s").to_owned())
        .filter(|w| !w.is_empty())
        .collect()
}

fn numbers(text: &str) -> BTreeSet<u64> {
    let mut found = BTreeSet::new();
    let mut ten = None;
    for word in words(text) {
        let small = SMALL.iter().position(|w| *w == word).map(|n| n as u64);
        if let (Some(t), Some(n @ 1..=9)) = (ten.take(), small) {
            found.remove(&t);
            found.insert(t + n);
            continue;
        }
        let tens = TENS
            .iter()
            .position(|w| *w == word)
            .map(|n| n as u64 * 10 + 30)
            .or(small.filter(|n| *n == 20));
        ten = tens;
        found.extend(tens.or(small).or_else(|| word.parse().ok()));
    }
    found
}

const FILLER: &str = "about above after again against all also although always and any are around as at away back be because been before being below between but by can come could day did do does doing done down during each else even ever every few find first for from get give go goes gone got had has have having he her here hers him his how if in inside into is it its just keep keeps know last leave let like look made make makes many may me might more most much must my need new next now of off on once one onto or other our out over own part past put rather real same say see seen set she should show side so some something still such take tell than that the their them then there these they thing this those though through to together too toward try turn two under until up upon us use used using very want was way we well were what when where which while who whose why will with within would yet you your someone somebody anyone person people";

pub(crate) fn content(text: &str) -> Vec<String> {
    let filler: BTreeSet<_> = FILLER.split(' ').collect();
    let mut found: Vec<String> = Vec::new();
    for word in words(text) {
        if word.chars().count() > 2 && !filler.contains(word.as_str()) && !found.contains(&word) {
            found.push(word)
        }
    }
    found
}

/// "mirrors" and "mirrored" are the same word here. So are "cancel" and "cancellation".
pub(crate) fn same(a: &str, b: &str) -> bool {
    let shared = a.chars().zip(b.chars()).take_while(|(a, b)| a == b).count();
    let (a, b) = if a.len() < b.len() { (a, b) } else { (b, a) };
    let ending = b.strip_prefix(a);
    ending.is_some_and(|e| matches!(e, "" | "s" | "d" | "es" | "ed" | "ing"))
        || (shared >= 4 && shared + 1 >= a.chars().count().min(6))
}

/// How much of `source` is still there in `text`, from 0 to 1.
fn kept(source: &str, text: &str) -> f64 {
    let source = content(source);
    let text = words(text);
    if source.is_empty() {
        return 1.;
    }
    let hits = source
        .iter()
        .filter(|a| text.iter().any(|b| same(a, b)))
        .count();
    hits as f64 / source.len() as f64
}

fn sentences(text: &str) -> impl Iterator<Item = &str> {
    text.split_inclusive(['.', '!', '?'])
        .map(str::trim)
        .filter(|s| s.chars().any(char::is_alphanumeric))
}

/// Small words that carry a rule. Losing one changes what gets built.
const HINGES: [(&str, &[&str]); 4] = [
    (
        "either",
        &["either", "both", "reverse", "reversed", "swap", "vice"],
    ),
    ("only", &["only", "just", "nothing", "except", "alone"]),
    ("both", &["both", "two", "each", "pair"]),
    ("exactly", &["exactly", "exact", "precisely"]),
];

fn refuses(text: &str) -> bool {
    words(text).iter().any(|w| {
        w.ends_with("n't")
            || matches!(
                w.as_str(),
                "no" | "not"
                    | "never"
                    | "cannot"
                    | "nothing"
                    | "nobody"
                    | "none"
                    | "without"
                    | "neither"
                    | "refuse"
                    | "refuses"
                    | "refused"
                    | "block"
                    | "blocks"
                    | "blocked"
                    | "exclude"
                    | "excludes"
                    | "excluded"
                    | "reject"
                    | "rejects"
                    | "rejected"
                    | "stays"
                    | "unchanged"
            )
    })
}

const JARGON: &str = "api apis backend frontend framework sdk runtime codebase refactor middleware endpoint endpoints json yaml sqlite postgres schema serialization boilerplate repo repository compiler binary async callback component components appkit uikit swiftui winui gtk electron tauri flutter dart react svelte javafx avalonia maui xaml kotlin compose godot unity bevy phaser haxe renpy lambda dynamodb kubernetes docker serverless ui ux mvp";

const MACHINES: &str = "windows linux macos ios android azure aws cloudflare software application interface database server deadlock algorithm node nodes user users";

const PUFF: [&str; 21] = [
    "high-stakes",
    "stakes feel",
    "seamless",
    "effortless",
    "game-changer",
    "game changer",
    "revolution",
    "say goodbye",
    "no longer a tax",
    "tapestry",
    "supercharge",
    "elevate your",
    "unlock the",
    "delightful",
    "intuitive",
    "cutting-edge",
    "leverage",
    "immersive",
    "like never before",
    "isn't just",
    "more than just",
];

const PROPS: &str = "coffee espresso tea mug";

const CLAIMS: [&str; 8] = [
    "tests passed",
    "test passed",
    "we tested",
    "has been tested",
    "was verified",
    "latest version",
    "latest stable",
    "guaranteed",
];

/// Everything wrong with the notes, in field order. Language rules only apply to English.
pub fn review(card: &Card, notes: &Notes, locale: &str) -> Vec<Problem> {
    let english = locale
        .split('-')
        .next()
        .is_some_and(|tag| tag.eq_ignore_ascii_case("en"));
    let mut found = Vec::new();
    let mut add = |field: &'static str, reason: String| found.push(Problem { field, reason });
    let source = [
        card.title.as_str(),
        &card.premise,
        &card.product,
        &card.why,
        &card.slice,
        &card.test,
        &card.user,
    ]
    .join(" ");
    let extras = EXTRAS
        .into_iter()
        .filter(|f| card.is_seed() && !notes.get(f).is_empty());
    for field in fields(card).chain(extras) {
        let text = notes.get(field);
        let length = text.split_whitespace().count();
        if text.trim().is_empty() {
            add(field, "It is empty.".into());
            continue;
        }
        if length > longest(field) {
            add(
                field,
                format!(
                    "It is {length} words long. Use at most {}.",
                    longest(field) / 2
                ),
            );
        }
        if text.contains("://")
            || text
                .chars()
                .any(|c| c.is_control() && (c != '\n' || field != "parts"))
        {
            add(field, "Remove links and formatting.".into());
        }
        for sentence in sentences(text).filter(|s| content(s).len() > 4) {
            let repeats = |text: &str| sentences(text).any(|s| words(s) == words(sentence));
            // The worked example may quote the test it works through.
            if fields(card)
                .take_while(|f| *f != field)
                .any(|f| repeats(notes.get(f)))
                || (field != "example" && repeats(&source))
            {
                add(
                    field,
                    format!("The reader has already seen this sentence: \"{sentence}\""),
                );
            }
        }
        if !english {
            continue;
        }
        let lower = text.to_lowercase().replace('’', "'");
        if let Some(phrase) = CLAIMS.iter().find(|p| lower.contains(**p)) {
            add(
                field,
                format!("\"{phrase}\" claims something nobody has checked."),
            );
        }
        // Models reach for a coffee cup whatever the card is about.
        if let Some(prop) = PROPS
            .split(' ')
            .find(|p| words(text).iter().any(|w| w == p) && !words(&source).iter().any(|w| w == p))
        {
            add(
                field,
                format!("\"{prop}\" is a stock detail. Use one that belongs to this card."),
            );
        }
        // A model with nothing left to say keeps going in tiny sentences.
        let short: Vec<_> = sentences(text)
            .map(|s| words(s).len() <= 4 && numbers(s).is_empty())
            .collect();
        if short.windows(5).any(|w| w.iter().all(|short| *short)) {
            add(
                field,
                "It trails off into very short sentences. Stop once the result is given.".into(),
            );
        }
        if let Some(phrase) = PUFF.iter().find(|p| lower.contains(**p)) {
            add(field, format!("\"{phrase}\" is filler. Say what happens."));
        }
    }
    if !english {
        return found;
    }
    let spoken = words(&source);
    if let Some(word) = words(&notes.moment)
        .iter()
        .find(|w| JARGON.split(' ').any(|j| j == **w) && !spoken.contains(w))
    {
        add(
            "moment",
            format!("\"{word}\" is developer talk. Say what the person sees or does."),
        );
    }
    // Talk of machines in a game grown from one line means the idea got lost.
    if card.is_seed() && card.kind == "game" {
        for field in ["moment", "example"] {
            if let Some(word) = words(notes.get(field))
                .into_iter()
                .find(|w| MACHINES.split(' ').any(|m| m == w) && !spoken.contains(w))
            {
                add(
                    field,
                    format!(
                        "\"{word}\" is about the computer. Say what the person does and why it matters to them."
                    ),
                );
            }
        }
    }
    // A short card is a seed that may be bent, so all of it only has to show where it came from.
    let (needed, scene) = if card.is_seed() {
        let grown = [&notes.moment, &notes.example, &notes.full, &notes.hook];
        (2, words(&grown.map(String::as_str).join(" ")))
    } else {
        (3, words(&notes.moment))
    };
    let shared = content(&source)
        .iter()
        .filter(|a| scene.iter().any(|b| same(a, b)))
        .count();
    // Concepts are only where a workshop starts. The idea it settles on may leave the words behind.
    let free = !card.concepts().is_empty();
    if shared < needed && !free && !notes.moment.is_empty() {
        add(
            "moment",
            format!(
                "It could be about anything. Use the people, objects and rule from the card: \"{}\"",
                card.premise
            ),
        );
    }
    // The rest compares a worked example with the card's own test. Short cards leave the
    // details open, so there is nothing to contradict.
    if card.is_seed() {
        return found;
    }
    let missing: Vec<_> = numbers(&card.test)
        .into_iter()
        .filter(|n| *n > 1 && !numbers(&notes.example).contains(n))
        .map(|n| n.to_string())
        .collect();
    if !missing.is_empty() {
        add(
            "example",
            format!(
                "The card's test uses the number {}. Keep it.",
                missing.join(" and ")
            ),
        );
    }
    for sentence in sentences(&card.test).filter(|s| *s != "Then the twist.") {
        if kept(sentence, &notes.example) < 0.4 {
            add(
                "example",
                format!("This part of the card's test is missing: \"{sentence}\""),
            );
        } else if refuses(sentence) && !refuses(&notes.example) {
            add(
                "example",
                format!("Say what must not happen, as in: \"{sentence}\""),
            );
        }
    }
    let example = words(&notes.example);
    for (hinge, equal) in HINGES {
        // "Charging-only" names a cable. "Only" on its own is a condition.
        let mut spaced = card.test.split_whitespace();
        if spaced.any(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
                == hinge
        }) && !example.iter().any(|w| equal.contains(&w.as_str()))
        {
            add(
                "example",
                format!("The card's test says \"{hinge}\". That condition is gone."),
            );
        }
    }
    found
}

/// Put notes where the desktop app looks for them. Existing notes are never replaced.
/// Returns false when the card already has some.
fn save(dir: &Path, card: &str, data: &Value) -> Result<bool, String> {
    if card.is_empty()
        || card.len() > 128
        || !card.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err("Invalid card ID".into());
    }
    if dir.is_symlink() {
        return Err("Choose a real preview folder instead of a symbolic link.".into());
    }
    let error = |e: std::io::Error| format!("Could not save notes: {e}");
    std::fs::create_dir_all(dir).map_err(error)?;
    match std::fs::File::create_new(dir.join(format!("{card}.json"))) {
        Ok(mut file) => file
            .write_all(data.to_string().as_bytes())
            .map(|()| true)
            .map_err(error),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(error(e)),
    }
}

/// Notes written elsewhere, by a coding agent for example, go through the same check as a
/// local model's. They are saved whole or not at all, so the author can fix what broke.
pub fn annotate(
    dir: &Path,
    card: &Card,
    notes: &str,
    author: &str,
    locale: &str,
) -> Result<(), String> {
    card.validate()?;
    check_locale(locale)?;
    if author.is_empty() || author.len() > 80 || author.contains(char::is_control) {
        return Err("Name the --author in at most 80 characters".into());
    }
    let notes: Notes = serde_json::from_str(notes).map_err(|e| {
        let wanted: Vec<_> = fields(card).collect();
        format!("Expected one JSON object with {}. {e}", wanted.join(", "))
    })?;
    let problems = review(card, &notes, locale);
    if !problems.is_empty() {
        let list: Vec<_> = problems
            .iter()
            .map(|p| format!("{}: {}", p.field, p.reason))
            .collect();
        return Err(format!(
            "Nothing saved. Fix these first.\n{}",
            list.join("\n")
        ));
    }
    let text = format!("Written by {author}\n\n{}", notes.text(card));
    let mut data = json!({"parent":card.id,"model":author,"by":"agent","locale":locale,"verified":false,"text":text,"notes":notes});
    // With its card it can stand on the shelf next to what a local model made.
    if card.is_seed() {
        data["card"] = json!(card);
    }
    if save(dir, &card.id, &data)? {
        Ok(())
    } else {
        Err("This card already has notes. They were left alone.".into())
    }
}

pub(crate) fn check_parent(card: &Card, saved: &Value) -> Result<(), String> {
    if saved["parent"].as_str() != Some(&card.id) {
        return Err("These notes belong to another card or lack its ID".into());
    }
    Ok(())
}

/// Initial write-ups append numbered URLs to the prose. Revisions retain only
/// the structured list. Replace exactly that generated footer in either view.
pub(crate) fn saved_references(s: &Value) -> (&str, String) {
    let text = s["text"].as_str().unwrap_or_default().trim();
    let mut footer = String::new();
    let mut recorded = Vec::new();
    let mut out = String::new();
    for (i, source) in s["sources"].as_array().into_iter().flatten().enumerate() {
        let Some(kind @ ("stack" | "platform" | "comparison")) = source["kind"].as_str() else {
            continue;
        };
        let Some(url) = source["url"].as_str() else {
            continue;
        };
        if let Some(rest) = url.strip_prefix("https://")
            && rest.starts_with(|c: char| c.is_ascii_alphanumeric())
            && url.len() <= 2048
            && url
                .bytes()
                .all(|c| c.is_ascii_graphic() && !b"<>\\\"".contains(&c))
        {
            let n = i + 1;
            footer.push_str(&format!("\n[{n}] {url}"));
            if !recorded.contains(&url) {
                recorded.push(url);
                out.push_str(&format!("\n- [{n}] Saved notes ({kind}) <{url}>"));
            }
        }
    }
    (text.strip_suffix(&footer).unwrap_or(text).trim_end(), out)
}

/// Finished ideas come first and the card they grew out of follows. A card nobody worked on is only itself.
pub fn brief(card: &Card, saved: Option<&Value>) -> String {
    let (built, warning) = card.resolve_build(saved);
    let card = &built;
    let mut own = card.markdown();
    if let Some(message) = &warning {
        own.push_str(&format!("\n\n**{message}**\n"));
    }
    let Some(saved) = saved else { return own };
    let (text, links) = saved_references(saved);
    if !links.is_empty() {
        own.push_str(&format!("\n## Saved references\n\nThese links may predate revisions. Check each claim against the source.\n{links}\n"));
    }
    if text.is_empty() {
        return own;
    }
    let author = saved["model"].as_str().unwrap_or("a local model");
    let mut out = String::new();
    let named = saved["notes"]["name"]
        .as_str()
        .is_some_and(|n| !n.is_empty());
    if !named {
        out.push_str(&format!("# {}\n\n", card.title));
    }
    for part in text.split("\n\n").filter(|p| !p.starts_with("Written by ")) {
        let (label, body) = match part.split_once(" · ") {
            Some((label, body)) if label.len() < 40 => (label, body),
            _ => ("", part),
        };
        let level = if named && out.is_empty() { "#" } else { "##" };
        if !label.is_empty() {
            out.push_str(&format!("{level} {label}\n\n"));
        }
        if matches!(label, "What's in it" | "Also pitched") {
            for line in body.lines() {
                out.push_str(&match line.split_once(": ") {
                    Some((name, does)) => format!("- **{name}.** {does}\n"),
                    None => format!("- {line}\n"),
                });
            }
            out.push('\n');
        } else {
            out.push_str(&format!("{body}\n\n"));
        }
    }
    let asked = saved["asked"].as_str().unwrap_or_default();
    if !asked.is_empty() {
        out.push_str(&format!("## What was asked for\n\n{asked}\n\n"));
    }
    if warning.is_none()
        && let Some(why) = saved["build"]["why"].as_str()
        && !why.is_empty()
    {
        own = own.replacen(
            "## Before you build\n\n",
            &format!("## Before you build\n\n{why}\n\n"),
            1,
        );
    }
    // The steps for working a pair into an idea have been taken. Somebody's own idea never
    // had ingredients, only a platform.
    let from = if asked.is_empty() {
        "## Workshop\n"
    } else {
        "## Ingredients\n"
    };
    if let (Some(from), Some(to)) = (own.find(from), own.find("## Before you build\n"))
        && from < to
    {
        own.replace_range(from..to, "");
    }
    if !asked.is_empty()
        && let Some(at) = own.find("## Before you build\n")
    {
        own = format!("# Platform\n\n{}", &own[at..]);
    }
    out.push_str(&format!(
        "Written with {author}. Nobody has checked it yet, so treat facts and names of other products as leads.\n\n---\n\n#{}",
        own.replace("\n#", "\n##")
    ));
    out
}

/// Remove every note that still has a problem. The card's own words are always on screen, so
/// leaving a gap is better than showing a note that gets the idea wrong.
/// Returns what was removed, or `None` when fewer than two notes survive or a grown idea has
/// lost the note that says what it is.
pub fn settle(card: &Card, notes: &mut Notes, problems: &[Problem]) -> Option<Vec<&'static str>> {
    let gone: Vec<_> = FIELDS
        .into_iter()
        .chain(EXTRAS)
        .filter(|f| problems.iter().any(|p| p.field == *f))
        .collect();
    for field in &gone {
        notes.set(field, String::new());
    }
    let left = fields(card).filter(|f| !matches!(*f, "name" | "scene") && !notes.get(f).is_empty());
    let whole = !card.is_seed() || !notes.moment.is_empty();
    (left.count() >= 2 && whole).then_some(gone)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(id: &str) -> Card {
        include_str!("../evals/cards.jsonl")
            .lines()
            .map(|l| serde_json::from_str::<Card>(l).unwrap())
            .find(|c| c.idea == id)
            .unwrap()
    }

    fn cable() -> (Card, Notes) {
        let notes = Notes {
            moment: "Ruth finds two black cables behind the printer. She tries the one nicknamed Gerald and her camera appears.".into(),
            example: "Look up camera then laptop, and laptop then camera. Either order finds both Gerald and the spare. The charging lead is listed apart from the tested data leads. A near match with a mini plug is not shown.".into(),
            risk: "Nobody labels a cable that already worked. Put masking tape by the drawer for a week and count the labels.".into(),
            next: "Let a cable be retired, so its nickname stays but a lookup skips it.".into(),
            scene: "A hand holds one tagged cable over a full drawer.".into(),
            ..Default::default()
        };
        (card("the-drawer-of-many-cables"), notes)
    }

    fn reasons(card: &Card, notes: &Notes) -> String {
        review(card, notes, "en")
            .iter()
            .map(|p| format!("{}: {}\n", p.field, p.reason))
            .collect()
    }

    #[test]
    fn good_notes_pass_and_broken_rules_are_named() {
        let (card, good) = cable();
        assert_eq!(reasons(&card, &good), "");
        let broken = |field: &str, text: &str| {
            let mut notes = good.clone();
            notes.set(field, text.into());
            reasons(&card, &notes)
        };
        // The mistake the first pipeline made: one direction only, and no near match.
        let found = broken(
            "example",
            "Look up a known pair. Find both matching leads and the charging lead beside the tested data lead.",
        );
        assert!(found.contains("must not happen"), "{found}");
        assert!(broken("risk", "").contains("empty"));
        assert!(broken("risk", "A seamless drawer.").contains("filler"));
        assert!(
            broken(
                "next",
                "Retire a cable. The total matches. It is done. The proof is done. All is well. It is over."
            )
            .contains("trails off")
        );
        assert!(broken("scene", "A cold mug.").contains("stock detail"));
        assert!(broken("risk", "The tests passed.").contains("nobody has checked"));
        assert!(broken("next", "See https://example.org").contains("links"));
        assert!(broken("next", &good.risk).contains("already seen"));
        assert!(broken("next", &"word ".repeat(110)).contains("110 words"));
        assert!(broken("moment", "Bo sits down. Bo smiles.").contains("about anything"));
        assert!(
            broken(
                "moment",
                "The JavaFX cable drawer shows a camera and a laptop."
            )
            .contains("developer talk")
        );
        assert!(broken("moment", &card.premise).contains("already seen"));
    }

    #[test]
    fn a_short_card_only_asks_its_first_two_notes_to_stay_on_topic() {
        let card = include_str!("../tests/fixtures/receipts-0.1.4.jsonl")
            .lines()
            .map(|l| serde_json::from_str::<Card>(l).unwrap())
            .find(|c| c.kind == "game")
            .unwrap();
        let parts = card.blocks().unwrap();
        let note = |text: &str| Notes {
            moment: "You are the smallest one there and want the scraps.".into(),
            example: text.into(),
            name: "Scraps".into(),
            full: "It opens with one place and grows to nine, each with its own habits.".into(),
            hook: "No two evenings go the same way, and the regulars remember you.".into(),
            risk: "Nobody may care. Ask a friend to try it on paper.".into(),
            next: "One place, three rivals and a way to win.".into(),
            scene: "Two figures face each other across a table.".into(),
            ..Default::default()
        };
        let found = reasons(
            &card,
            &note(&format!("{} and {}.", parts.theme, parts.rule)),
        );
        assert!(!found.contains("about anything"), "{found}");
        let found = reasons(&card, &note("Bo sits down. Then Bo smiles."));
        assert!(found.contains("about anything"), "{found}");
    }

    #[test]
    fn a_test_keeps_its_numbers() {
        let card = card("meeting-tax");
        let (_, mut notes) = cable();
        notes.example =
            "Cut ten minutes for everyone and show two hours returned. Remove one guest from the half-hour item and save thirty minutes.".into();
        assert!(reasons(&card, &notes).contains("number 12"));
        notes.example = notes.example.replace("everyone", "a 12-person session");
        assert!(!reasons(&card, &notes).contains("example:"));
    }

    #[test]
    fn numbers_and_words_read_the_way_people_write_them() {
        let found = numbers("Twenty-four jars, forty lids, 7 spoons and a ten-minute wait");
        assert_eq!(found.into_iter().collect::<Vec<_>>(), [7, 10, 24, 40]);
        assert!(same("mirrors", "mirrored") && same("cancel", "cancellation"));
        assert!(!same("card", "care") && !same("cat", "camera"));
    }

    #[test]
    fn unfixable_notes_are_removed_until_too_few_are_left() {
        let (card, mut notes) = cable();
        notes.risk = "Effortless.".into();
        let problems = review(&card, &notes, "en");
        assert_eq!(settle(&card, &mut notes, &problems), Some(vec!["risk"]));
        assert!(!notes.text(&card).contains("Biggest risk"));
        assert!(notes.text(&card).contains("Worked example"));
        notes.moment.clear();
        notes.next.clear();
        let problems = review(&card, &notes, "en");
        assert_eq!(settle(&card, &mut notes, &problems), None);
    }

    #[test]
    fn agents_notes_are_checked_and_never_overwrite() {
        let dir = std::env::temp_dir().join(format!("ideate-annotate-{}", std::process::id()));
        let (card, good) = cable();
        let text = serde_json::to_string(&good).unwrap();
        let mut bad = good.clone();
        bad.risk = "Seamless.".into();
        let bad = serde_json::to_string(&bad).unwrap();
        for tag in ["pt_BR", "en--US", "abcdefghij", ""] {
            assert!(
                annotate(&dir, &card, &text, "agent", tag)
                    .unwrap_err()
                    .contains("language tag")
            );
        }
        for tag in ["EN", "EN-gb", "en-GB"] {
            assert!(
                annotate(&dir, &card, &bad, "agent", tag)
                    .unwrap_err()
                    .contains("risk:")
            );
        }
        let error = annotate(&dir, &card, &bad, "agent", "en").unwrap_err();
        assert!(error.contains("risk:") && !dir.exists());
        assert!(annotate(&dir, &card, "{}", "agent", "en").is_err());
        assert!(annotate(&dir, &card, &text, "", "en").is_err());
        annotate(&dir, &card, &text, "agent", "en").unwrap();
        let file = dir.join(format!("{}.json", card.id));
        let saved = std::fs::read_to_string(&file).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&saved).unwrap()["locale"],
            "en"
        );
        assert!(saved.contains("Gerald") && saved.contains("Written by agent"));
        assert!(annotate(&dir, &card, &text, "other", "en").is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), saved);
        assert!(save(&dir, "../up", &json!({})).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn other_languages_skip_the_english_rules() {
        let (card, _) = cable();
        let notes = Notes {
            moment: "Ruth saca un cable del cajón.".into(),
            example: "Busca la pareja en los dos sentidos.".into(),
            risk: "Nadie pone etiquetas.".into(),
            next: "Retirar cables viejos.".into(),
            scene: "Una mano y un cable.".into(),
            ..Default::default()
        };
        assert!(review(&card, &notes, "es").is_empty());
        assert!(!review(&card, &notes, "en").is_empty());
    }
}
