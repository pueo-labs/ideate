//! One card, from the initial combination to a decision-ready pitch.
use crate::{Card, display_name, fidelity::Notes};
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
pub struct Pitch {
    pub origin: String,
    pub kind: String,
    pub platform: String,
    pub language: String,
    pub name: String,
    pub pitch: String,
    pub audience: String,
    pub payoff: String,
    pub finished: bool,
}

impl Pitch {
    pub fn new(card: &Card, saved: Option<&Value>, angle: usize) -> Result<Self, String> {
        let built = card.built(saved);
        let (origin, name, pitch, audience, payoff) = if let Some(value) = saved {
            if value["parent"].as_str() != Some(card.id.as_str()) {
                return Err("These notes belong to another card".into());
            }
            let notes: Notes =
                serde_json::from_value(value["notes"].clone()).map_err(|e| e.to_string())?;
            if notes.name.trim().is_empty() || notes.moment.trim().is_empty() {
                return Err("These notes have no finished pitch.".into());
            }
            let origin = match value["asked"].as_str().filter(|a| !a.trim().is_empty()) {
                Some(ask) => format!("You asked for: {ask}"),
                None => format!("Grew out of {}", card.title.to_lowercase()),
            };
            (
                origin,
                notes.name.trim().to_string(),
                notes.moment,
                notes.who,
                notes.hook,
            )
        } else {
            (
                card.title.clone(),
                "Starting point".into(),
                if card.concepts().is_empty() {
                    card.concept().0.into()
                } else {
                    format!("{}\n{}", card.premise, card.angle(angle))
                },
                card.user.clone(),
                card.why.clone(),
            )
        };
        Ok(Self {
            origin,
            kind: display_name(&card.kind),
            platform: display_name(&card.platform),
            language: display_name(&built.language),
            name,
            pitch,
            audience,
            payoff,
            finished: saved.is_some(),
        })
    }
    pub fn render(&self, markdown: bool) -> String {
        let title = if markdown { "# " } else { "" };
        let bold = if markdown { "**" } else { "" };
        let mut text = format!(
            "{}\n{} / {} / {}\n\n{title}{}\n{}",
            self.origin, self.kind, self.platform, self.language, self.name, self.pitch
        );
        for (label, value) in [
            ("Who it's for", &self.audience),
            ("Why it lasts", &self.payoff),
        ] {
            if !value.trim().is_empty() {
                text.push_str(&format!("\n\n{bold}{label}{bold}  {value}"));
            }
        }
        text
    }
}

/// Keep the operator's assumptions available for discussion without crowding the pitch.
pub fn tradeoffs(saved: &Value) -> impl Iterator<Item = (&'static str, &str)> {
    let review = &saved["review"]["adoption"];
    [
        ("Current workaround", "alternative"),
        ("Expected gain", "benefit"),
        ("Who bears the cost", "cost"),
        ("Change to consider", "revision"),
    ]
    .into_iter()
    .filter_map(move |(label, key)| {
        let text = review[key].as_str()?.trim();
        (!text.is_empty()).then_some((label, text))
    })
}

/// Only the team debate belongs here. The top-level round count tracks writing retries.
pub(crate) fn rounds<'a>(card: &Card, saved: Option<&'a Value>) -> Vec<&'a Value> {
    let Some(saved) = saved.filter(|v| v["parent"].as_str() == Some(&card.id)) else {
        return Vec::new();
    };
    let mut entries: Vec<_> = saved["workshop"]["verdict"]["rounds"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| {
            matches!(row["round"].as_u64(), Some(1..=6))
                && row["after"].as_str().is_some_and(|s| !s.trim().is_empty())
        })
        .take(24)
        .collect();
    entries.sort_by_key(|row| row["round"].as_u64());
    entries
}

pub(crate) fn revision(row: &Value) -> String {
    let name = row["name"].as_str().unwrap_or("Team");
    let title = row["title"].as_str().unwrap_or("Pitch");
    let mut heading = format!("Round {} / {name} / {title}", row["round"]);
    if let Some(score) = row["score"].as_i64() {
        heading.push_str(&format!(" / Score {score}"));
    }
    if row["eligible"] == false {
        heading.push_str(" / Screened out");
    }
    let mut lines = vec![heading];
    let mut add = |label: &str, body: &Value| {
        if let Some(text) = body.as_str().map(str::trim).filter(|s| !s.is_empty()) {
            lines.push(format!("{label}  {text}"));
        }
    };
    add("Before", &row["before"]);
    for line in row["lines"].as_array().into_iter().flatten() {
        add(line["name"].as_str().unwrap_or("Team"), &line["comment"]);
    }
    add("After", &row["after"]);
    lines.join("\n\n")
}

/// Plain text for the terminal's drill-down screens.
pub fn section(card: &Card, saved: Option<&Value>, view: &str) -> Result<String, String> {
    if let Some(v) = saved
        && v["parent"].as_str() != Some(&card.id)
    {
        return Err("These notes belong to another card".into());
    }
    let v = saved.unwrap_or(&Value::Null);
    let notes = &v["notes"];
    let mut lines = Vec::new();
    let mut add = |label: &str, body: &Value| {
        if let Some(text) = body.as_str().filter(|s| !s.trim().is_empty()) {
            lines.push(format!("{label}  {text}"));
        }
    };
    match view {
        "lab" => return card.lab("auto").map(|lab| lab.text()),
        "details" => return Ok(crate::fidelity::brief(card, saved)),
        "questions" => {
            add("Risk", &notes["risk"]);
            add("First experiment", &notes["next"]);
            add("Review", &v["review"]["breaks"]);
            lines.extend(tradeoffs(v).map(|(label, text)| format!("{label}  {text}")));
            if saved.is_none() {
                lines.push(card.test.clone());
            }
        }
        "team" => {
            add("How the pieces fit", &v["review"]["connection"]);
            let verdict = &v["workshop"]["verdict"];
            add("Decision", &verdict["why"]);
            for line in verdict["discussion"].as_array().into_iter().flatten() {
                add(line["name"].as_str().unwrap_or("Team"), &line["comment"]);
            }
            for pitch in v["workshop"]["pitches"].as_array().into_iter().flatten() {
                add(pitch["title"].as_str().unwrap_or("Pitch"), &pitch["idea"]);
            }
        }
        "rounds" => lines.extend(rounds(card, saved).into_iter().map(revision)),
        _ => return Err("Choose pitch, details, team, questions, rounds or lab.".into()),
    }
    if lines.is_empty() {
        lines.push("No notes yet for this view.".into());
    }
    Ok(lines.join("\n\n"))
}

#[test]
fn a_pitch_keeps_its_origin_and_separates_the_decision() {
    let card = crate::Deck::new(Default::default(), 12).unwrap().at(0);
    let mut saved = serde_json::json!({"parent":card.id,"notes":{"name":"Lantern","moment":"Share a light.","example":"Night","full":"Path","hook":"Return","risk":"Glare","next":"Test outdoors","scene":"Warm"},"workshop":{"verdict":{"discussion":[{"name":"Hem","comment":"Change the lamp."}]}}});
    assert_eq!(tradeoffs(&saved).count(), 0);
    saved["review"] = serde_json::json!({"adoption":{"alternative":"Manual rota","benefit":"Fewer gaps","cost":"A missed handoff","revision":" "}});
    let questions = section(&card, Some(&saved), "questions").unwrap();
    assert!(
        questions.contains("Manual rota")
            && questions.contains("Fewer gaps")
            && questions.contains("A missed handoff")
    );
    assert!(!questions.contains("Change to consider"));
    let raw = Pitch::new(&card, None, 2).unwrap();
    assert!(!raw.finished && raw.render(false).contains(&card.angle(2)));
    let pitch = Pitch::new(&card, Some(&saved), 0).unwrap();
    assert!(pitch.render(true).contains("# Lantern"));
    assert!(!pitch.render(false).contains("Glare"));
    assert!(
        section(&card, Some(&saved), "questions")
            .unwrap()
            .contains("Glare")
    );
    assert!(
        section(&card, Some(&saved), "team")
            .unwrap()
            .contains("Change the lamp.")
    );
    saved["parent"] = "wrong".into();
    assert!(Pitch::new(&card, Some(&saved), 0).is_err());
}

#[test]
fn only_the_rounds_view_shows_the_saved_revisions() {
    use serde_json::json;
    let card = crate::Deck::new(Default::default(), 12).unwrap().at(0);
    let mut saved = json!({
        "parent":card.id,
        "notes":Notes { name:"Lantern".into(), moment:"Share a light.".into(), ..Default::default() },
        "rounds":2,
        "workshop":{"verdict":{"rounds":[
            {"round":6,"title":"Glow","name":"Bea","after":"Share a light.","score":27},
            {"round":1,"title":"Flame","name":"Hem","before":"Light one lamp.",
             "lines":[{"name":"Bea","comment":"Try a red shade."},{"name":"Hem","comment":"I will."}],
             "after":"Light a red lamp.","score":0,"eligible":false},
            {"round":7,"after":"Invalid round."},
            {"round":1,"after":" "}
        ]}}
    });
    let text = section(&card, Some(&saved), "rounds").unwrap();
    assert_eq!(
        text,
        "Round 1 / Hem / Flame / Score 0 / Screened out\n\nBefore  Light one lamp.\n\nBea  Try a red shade.\n\nHem  I will.\n\nAfter  Light a red lamp.\n\nRound 6 / Bea / Glow / Score 27\n\nAfter  Share a light."
    );
    let pitch = Pitch::new(&card, Some(&saved), 0).unwrap();
    for body in [
        pitch.render(false),
        pitch.render(true),
        serde_json::to_string(&pitch).unwrap(),
        section(&card, Some(&saved), "team").unwrap(),
        crate::handoff::handoff(&card, Some(&saved), false),
    ] {
        assert!(!body.contains("Try a red shade."));
    }
    saved["parent"] = "another".into();
    assert!(rounds(&card, Some(&saved)).is_empty());
    assert!(section(&card, Some(&saved), "rounds").is_err());
}

#[test]
fn command_outputs_preserve_a_single_roll() {
    let run = |tail: &str| {
        crate::dispatch(
            &format!("pitch --seed 42 --index 4 {tail}")
                .split_whitespace()
                .map(String::from)
                .collect::<Vec<_>>(),
        )
    };
    let value: Value = serde_json::from_str(&run("--format json").unwrap()).unwrap();
    assert_eq!(value["finished"], false);
    assert!(
        run("--format markdown")
            .unwrap()
            .contains("# Starting point")
    );
    assert!(
        run("--view details")
            .unwrap()
            .contains(value["origin"].as_str().unwrap())
    );
    assert!(
        run("--view team --format json")
            .unwrap()
            .contains("No notes yet")
    );
    assert!(run("--view rounds").unwrap().contains("No notes yet"));
    assert!(run("--view unknown").is_err());
}
