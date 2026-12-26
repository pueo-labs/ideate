//! Controlled workshop comparison. Both drafts start with exactly the same winner.
use super::*;
use crate::{Deck, Filter};
use std::{fs, time::Instant};

fn cases() -> Vec<Card> {
    let filters = [
        Filter {
            kind: "app".into(),
            topic: "productivity".into(),
            language: "go".into(),
            platform: "windows,macos,linux".into(),
            ..Default::default()
        },
        Filter {
            kind: "game".into(),
            platform: "nes".into(),
            die: "d20".into(),
            ..Default::default()
        },
        Filter {
            kind: "service".into(),
            runs: "cloud".into(),
            ..Default::default()
        },
    ];
    filters
        .into_iter()
        .zip([5, 1, 2])
        .map(|(f, i)| Deck::edition_three(f, 92).unwrap().at(i))
        .collect()
}

// Blind reviewers see the original ingredients and the experience, never a score or speaker.
fn sheet(card: &Card, outcomes: &[Value; 2], swap: bool) -> String {
    let mut text = format!("# {}\n\n{}\n\n", card.title, card.concept_goal());
    for (letter, i) in [('A', usize::from(swap)), ('B', usize::from(!swap))] {
        text.push_str(&format!("## {letter}\n\n"));
        let notes = &outcomes[i]["notes"];
        if !notes.is_object() {
            text.push_str("No finished concept.\n\n");
            continue;
        }
        for key in ["name", "tagline", "moment", "example", "full", "hook"] {
            if let Some(s) = notes[key].as_str().filter(|s| !s.is_empty()) {
                text.push_str(s);
                text.push_str("\n\n");
            }
        }
    }
    text.push_str("## Review\n\n");
    for part in card.concepts() {
        text.push_str(&format!(
            "- What does **{}** contribute in A and B?\n",
            part.name
        ));
    }
    text.push_str("- Do the steps and numbers check out in the requested format?\n- Which experience would you remember tomorrow? A, B, both or neither?\n- What detail decided it?\n");
    text
}

#[test]
fn blinded_review_preserves_every_piece_and_hides_the_treatment() {
    let cards = cases();
    assert_eq!(cards[1].concepts().len(), 3);
    let outcomes = [
        json!({"notes":{"name":"First draft"},"review":{"total":40}}),
        json!({"notes":{"name":"Other draft"},"workshop":{"verdict":{"discussion":"Spoiler"}}}),
    ];
    for card in cards {
        for swap in [true, false] {
            let s = sheet(&card, &outcomes, swap);
            assert_eq!(
                s.find("First draft").unwrap() > s.find("Other draft").unwrap(),
                swap
            );
            assert!(!s.contains("Spoiler") && !s.contains("total"));
            assert!(
                card.concepts()
                    .iter()
                    .all(|c| s.contains(&format!("**{}**", c.name)))
            );
        }
        assert_eq!(
            sheet(&card, &[Value::Null, Value::Null], false)
                .matches("No finished concept")
                .count(),
            2
        );
    }
}

// Use a specifically named local model only. No downloads, fallbacks or shelf writes.
#[test]
#[ignore = "explicit local model and new output directory required"]
fn live_comparison() -> Result<(), String> {
    let model = env::var("IDEATE_COMPARE_MODEL").map_err(err)?;
    let out = PathBuf::from(env::var_os("IDEATE_COMPARE_DIR").ok_or("Set IDEATE_COMPARE_DIR")?);
    if env::var_os("IDEATE_RESEARCH").is_some() {
        return Err("Clear IDEATE_RESEARCH for the comparison".into());
    }
    let (program, files) = crate::connect::files(&model).ok_or("No local model runner")?;
    let weights = files
        .iter()
        .find(|f| f.model() == model)
        .ok_or("Requested model file missing")?;
    fs::create_dir(&out).map_err(err)?;
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).map_err(err)?;
    let port = listener.local_addr().map_err(err)?.port();
    drop(listener);
    struct Server(std::process::Child);
    impl Drop for Server {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let mut server = Server(crate::weights::serve(&program, weights, port)?);
    let start = Instant::now();
    while !detect(port).contains(&model) {
        if server.0.try_wait().map_err(err)?.is_some() || start.elapsed() > Duration::from_secs(180)
        {
            return Err("The requested model did not become ready".into());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    if matches!(
        env::var("IDEATE_COMPARE_TEAMS").as_deref(),
        Ok("1" | "services" | "fresh" | "unseen")
    ) {
        compare_teams(&out, &model, port)
    } else {
        compare(&out, &cases(), &model, port)
    }
}

fn compare(out: &Path, cards: &[Card], model: &str, port: u16) -> Result<(), String> {
    use std::hash::{BuildHasher, RandomState};
    let random = RandomState::new();
    for (i, card) in cards.iter().enumerate() {
        let progress = |stage| eprintln!("{}: {stage}", card.title);
        let with = Refinement {
            warm: true,
            ..Refinement::new(model, port, "en")
        };
        let began = Instant::now();
        let round = workshop(card, with, &Value::Null, &progress);
        let mut record = json!({"card":card,"model":model,"team":team::minutes(with.team),
            "pitch_ms":began.elapsed().as_millis(),"trials":[]});
        let mut outcomes = [Value::Null, Value::Null];
        let swap = random.hash_one(i) & 1 == 1;
        record["discussion_side"] = json!(if swap { "A" } else { "B" });
        match round {
            Err(e) => record["pitch_failure"] = json!(e),
            Ok(session) => {
                record["winner"] = session.pitches[session.pick].clone();
                for discuss in [i % 2 == 0, i % 2 != 0] {
                    let now = Instant::now();
                    let mut trial = json!({"discuss":discuss});
                    let result = write_up(
                        card,
                        Refinement { discuss, ..with },
                        Some(session.clone()),
                        false,
                        progress,
                    );
                    trial["elapsed_ms"] = json!(now.elapsed().as_millis());
                    match result {
                        Ok(s) => {
                            let v: Value = serde_json::from_str(&s).map_err(err)?;
                            outcomes[usize::from(discuss)] = json!({"notes":v["notes"]});
                            trial["result"] = v;
                        }
                        Err(e) => trial["failure"] = json!(e),
                    }
                    record["trials"].as_array_mut().unwrap().push(trial);
                }
            }
        }
        fs::write(
            out.join(format!("review-{i}.md")),
            sheet(card, &outcomes, swap),
        )
        .map_err(err)?;
        fs::write(
            out.join(format!("key-{i}.json")),
            serde_json::to_vec_pretty(&record).map_err(err)?,
        )
        .map_err(err)?;
    }
    Ok(())
}

#[test]
fn one_winner_reaches_both_drafts_and_failed_rounds_stay_visible() {
    let cards = cases();
    let card = &cards[0];
    let ingredients = ingredients(card).1.join(" and ");
    let mark = json!({"consistent":true,"fits_format":true,"essential":true,"connection":"Shared cause","score_whole":8,"score_work":8,"score_fresh":8,"score_want":8});
    let mut responses = vec![json!({"concepts":[]})];
    for seat in 0..4 {
        responses.push(json!({"ideas":[{"idea":format!("Choice {seat} about {ingredients}")}]}));
    }
    responses.extend(vec![mark.clone(); 4]);
    responses.extend(vec![json!({"comment":"A specific objection."}); 4]);
    for _ in 0..2 {
        responses.push(json!({}));
        if card.ways().len() > 1 {
            responses.push(json!({}));
        }
        responses.push(json!(super::tests::notes(card)));
        responses.push(json!({}));
        responses.push(mark.clone());
        responses.extend(
            contributions::fixtures(card)
                .iter()
                .map(|s| serde_json::from_str::<Value>(s).unwrap()),
        );
    }
    // Empty study and four missing pitches on the next card.
    responses.extend(vec![json!({}); 5]);
    let port = super::tests::fixture(
        responses
            .into_iter()
            .flat_map(|r| {
                [
                    json!({"models":[{"name":"fixture","size":1}]}),
                    json!({"response":r.to_string()}),
                ]
            })
            .collect(),
    );
    let out = env::temp_dir().join(format!("ideate-paired-{}", crate::session::seed_now()));
    fs::create_dir(&out).unwrap();
    compare(&out, &cards[..2], "fixture", port).unwrap();
    let key = |n| {
        serde_json::from_slice::<Value>(&fs::read(out.join(format!("key-{n}.json"))).unwrap())
            .unwrap()
    };
    let record = key(0);
    let arms = &record["trials"];
    for i in [0, 1] {
        let work = &arms[i]["result"]["workshop"];
        assert_eq!(work["pitches"][0], record["winner"], "{record}");
        assert_eq!(work["verdict"]["discussion"].is_array(), i == 0);
    }
    assert!(key(1)["pitch_failure"].is_string());
    assert!(
        fs::read_to_string(out.join("review-1.md"))
            .unwrap()
            .contains("No finished concept")
    );
    fs::remove_dir_all(out).unwrap();
}

/// Identical research and constraints, different lineups. Keep every miss.
fn compare_teams(out: &Path, model: &str, port: u16) -> Result<(), String> {
    let service = Deck::edition_three(
        Filter {
            kind: "service".into(),
            ..Default::default()
        },
        9103,
    )?;
    let roster = team::Roster::default();
    let mode = env::var("IDEATE_COMPARE_TEAMS");
    let unseen = mode.as_deref() == Ok("unseen");
    let fresh = unseen || mode.as_deref() == Ok("fresh");
    let cards = if unseen {
        [service.at(14), service.at(19), service.at(23)]
    } else if fresh {
        [service.at(5), service.at(7), service.at(11)]
    } else {
        [service.at(5), service.at(1), cases()[1].clone()]
    };
    let replay = env::var_os("IDEATE_COMPARE_REPLAY").map(PathBuf::from);
    let started = Instant::now();
    let stop = AtomicBool::new(false);
    for (i, card) in cards.iter().enumerate() {
        if env::var("IDEATE_COMPARE_TEAMS").as_deref() == Ok("services") && card.kind != "service" {
            continue;
        }
        let mut facts = if let Some(previous) = &replay {
            let data = fs::read(previous.join(format!("{i}-0.json"))).map_err(err)?;
            let record: Value = serde_json::from_slice(&data).map_err(err)?;
            if record["card"] != json!(card)
                || !record["study"].is_array()
                || record["model"] != model
            {
                return Err("Replay requires matching cards, research and model".into());
            }
            record["study"].clone()
        } else {
            Value::Null
        };
        let teams: &[usize] = if fresh {
            &[0, 1]
        } else if card.kind == "game" {
            &[0, 2, 7]
        } else {
            &[0, 1, 5]
        };
        for &preset in teams {
            let (name, _, ids) = team::PARTIES[preset];
            let lineup = roster.pick(&ids.join(","))?;
            let began = Instant::now();
            let log = |stage| {
                eprintln!(
                    "{}s {} / {name}: {stage}",
                    started.elapsed().as_secs(),
                    card.title
                );
                if started.elapsed().as_secs() > if replay.is_some() || fresh { 1500 } else { 900 }
                {
                    stop.store(true, Ordering::Relaxed);
                }
            };
            let root = out.join(format!("{i}-{preset}"));
            let checked = std::cell::RefCell::new(Vec::new());
            let screened = std::cell::RefCell::new(Vec::new());
            let adoption = std::cell::RefCell::new(Vec::new());
            let study = std::cell::RefCell::new(facts.clone());
            let watch = |key: &'static str, v: &Value| {
                if key == "adoption" {
                    adoption.borrow_mut().push(v.clone());
                }
                if key == "screened" {
                    screened.borrow_mut().push(v.clone());
                }
                if key == "checked" {
                    checked.borrow_mut().push(v.clone());
                }
                if key == "study" {
                    study.replace(v.clone());
                }
                if key == "pitches" {
                    let _ = fs::write(root.with_extension("pitches.json"), v.to_string());
                }
            };
            let with = Refinement {
                team: &lineup,
                watch: &watch,
                warm: true,
                stop: &stop,
                discuss: true,
                ..Refinement::new(model, port, "en")
            };
            let round = if facts.is_null() {
                workshop(card, with, &Value::Null, &log)
            } else {
                pitch_round(card, with, facts.clone(), &log)
            };
            facts = study.borrow().clone();
            let mut record = json!({"card":card,"study":facts,"model":model,"name":name,"team":team::minutes(&lineup),"elapsed":began.elapsed().as_secs()});
            match round {
                Err(e) => record["failure"] = json!(e),
                Ok(session) => {
                    record["winner"] = session.pitches[session.pick].clone();
                    record["pitches"] = json!(session.pitches);
                    record["verdict"] = session.verdict.clone();
                    fs::write(root.with_extension("json"), record.to_string()).map_err(err)?;
                    if fresh || replay.is_some() || preset == 0 || (i == 0 && preset == 1) {
                        match write_up(card, with, Some(session), true, log) {
                            Ok(s) => record["draft"] = serde_json::from_str(&s).map_err(err)?,
                            Err(e) => record["write_failure"] = json!(e),
                        }
                    }
                }
            }
            record["checks"] = json!(checked.into_inner());
            record["screening"] = json!(screened.into_inner());
            record["adoption"] = json!(adoption.into_inner());
            fs::write(root.with_extension("json"), record.to_string()).map_err(err)?;
            if stop.load(Ordering::Relaxed) {
                return Err("Comparison reached the time limit".into());
            }
        }
    }
    Ok(())
}

#[test]
fn service_briefs_need_hosted_work_and_an_observable_result() {
    let deck = Deck::edition_three(
        Filter {
            kind: "service".into(),
            ..Default::default()
        },
        9103,
    )
    .unwrap();
    let linux = deck.at(5);
    let cloud = deck.at(1);
    let pitch = json!({"idea":"The daemon reserves a slot and sends a receipt."});
    let mut mark = json!({"service_job":"reserves a slot","service_result":"sends a receipt","critical_gap":false});
    assert!(service_evidence(&linux, &pitch, &mark));
    let expanded = json!({"idea":"The daemon reserves a slot.","parts":"Worker: sends a\nreceipt on completion."});
    assert!(service_evidence(&linux, &expanded, &mark));
    let explanation_only =
        json!({"idea":"The daemon reserves a slot.","interpretation":"sends a receipt"});
    assert!(!service_evidence(&linux, &explanation_only, &mark));
    mark["critical_gap"] = json!(true);
    assert!(!service_evidence(&linux, &pitch, &mark));
    mark["critical_gap"] = json!(false);
    mark["service_result"] = json!("claims a refund");
    assert!(!service_evidence(&linux, &pitch, &mark));
    assert!(reader_pass(&linux, false).schema()["properties"]["service_job"].is_object());
    let prompt = service_visual(
        &linux,
        "macOS browser with colored dots. Ticket 52 delivered.",
    );
    assert!(prompt.contains("Linux terminal") && prompt.contains("Ticket 52"));
    assert!(!prompt.contains("macOS") && !prompt.contains("browser"));
    assert!(service_visual(&cloud, "Events").contains("hosted service activity"));
}

#[test]
fn services_need_demand_and_the_backup_must_clear_the_bar() {
    let story = json!({"score_fresh":10,"score_whole":9,"score_work":7,"score_want":3});
    assert!(worth(&story) > UNRELATED);
    assert!(score(&story, true) <= UNRELATED);
    let useful = json!({"score_fresh":3,"score_whole":7,"score_work":9,"score_want":8});
    assert_eq!(score(&useful, true), 33);
    let session = Workshop {
        what: "service".into(),
        study: Value::Null,
        team: Value::Null,
        pick: 1,
        pitches: vec![json!("a"), json!("b"), json!("c"), json!("d")],
        verdict: json!({"pick":2,"doubts":[{"total":27},{"total":33},{"total":29,"doubt":"cost","already":"timely"},{"total":16}]}),
    };
    let next = reserve(&session, 29).unwrap();
    assert_eq!(next.pick, 2);
    assert_eq!(next.verdict["repair"], "cost");
    assert_eq!(next.verdict["rejected"], 2);
    assert_eq!(next.verdict["why"], "timely");
    assert_eq!(session.pick, 1);
    assert!(reserve(&session, 30).is_none());
}
