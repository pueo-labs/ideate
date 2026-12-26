//! Plan the interaction before naming it. Only the writers see the plan.
use super::{Value, json, list_of, object};

pub(super) fn schema(count: usize, game: bool, sources: usize) -> Value {
    let mut fields = vec!["fact", "idea", "title", "who"];
    if !game {
        fields.insert(1, "gist");
    }
    if sources > 0 {
        fields.insert(0, "actions");
    }
    let mut pitch = object(&fields);
    if sources > 0 {
        pitch["properties"]["actions"] =
            list_of("actions", sources, json!({"type":"string"}))["properties"]["actions"].take();
    }
    list_of("ideas", count, pitch)
}

// Keep the existing saved workshop format. The design and discussion passes
// need the intended reading, even when it is a nonliteral one.
pub(super) fn plan(mut pitch: Value, sources: &[String]) -> Value {
    if let Some(actions) = pitch.as_object_mut().and_then(|obj| obj.remove("actions"))
        && let Some(rows) = actions
            .as_array()
            .filter(|rows| rows.len() == sources.len())
    {
        let mut fact = String::new();
        for (name, rule) in sources.iter().zip(rows) {
            if let Some(s) = rule.as_str() {
                fact.push_str(&format!("{name}: {s}\n"));
            }
        }
        fact.push_str(pitch["fact"].as_str().unwrap_or(""));
        pitch["fact"] = json!(fact);
    }
    pitch
}

pub(super) fn instructions(parts: &[String]) -> String {
    if parts.is_empty() {
        return "fact: State the one true fact it stands on. At most 15 words.".into();
    }
    format!(
        "actions: One per source in this order {parts:?}. In at most 14 words each, turn a signature behavior into a concrete action in the SAME case. Keep a detail a generic timer, log or reward would lose.\nfact: In 20 words, join the actions. What does one make possible, costly or surprising about the next? Change the result if any action is removed.\nShow that chain happening in idea. A reader sees only the pitch and must be able to rediscover every source. Never explain the analogy in place of showing it."
    )
}

pub(super) fn ballot(idea: &Value, game: bool) -> Value {
    let mut pitch = json!({"title":idea["title"],"idea":idea["idea"]});
    if !game && idea["gist"].is_string() {
        pitch["what_it_is"] = idea["gist"].clone();
    }
    pitch
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ingredient_gets_a_turn_before_the_joint_decision() {
        for n in [0, 2, 3] {
            let shape = schema(5, false, n);
            let item = &shape["properties"]["ideas"]["items"];
            if n == 0 {
                assert!(item["properties"].get("actions").is_none());
                assert!(!instructions(&[]).contains("actions:"));
            } else {
                assert_eq!(item["required"][0], "actions");
                for key in ["minItems", "maxItems"] {
                    assert_eq!(item["properties"]["actions"][key], n);
                }
            }
        }
    }

    #[test]
    fn only_the_writer_sees_the_source_mapping() {
        let pair = ["footprints".into(), "tides".into()];
        let raw = json!({"title":"Track","idea":"Follow the prints until the sea washes them away.","gist":"Trace a route","actions":["leave a trail","erase it"],"fact":"Race the water."});
        let saved = plan(raw.clone(), &pair);
        assert_eq!(
            saved["fact"],
            "footprints: leave a trail\ntides: erase it\nRace the water."
        );
        assert!(saved.get("actions").is_none());
        assert_eq!(
            ballot(&saved, false),
            json!({"title":"Track","idea":raw["idea"],"what_it_is":"Trace a route"})
        );
        assert!(ballot(&saved, true).get("what_it_is").is_none());
        assert_eq!(plan(raw, &[])["fact"], "Race the water.");
        assert_eq!(plan(saved.clone(), &pair), saved);
        let text = instructions(&pair);
        assert!(text.find("footprints") < text.find("tides"));
    }
}
