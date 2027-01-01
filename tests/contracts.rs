use ideate::{Card, Deck, Filter, Session, dispatch, routes};
use serde_json::Value;
use std::{collections::BTreeSet, fs, process::Command};
#[test]
fn briefs_include_the_labels_shown_on_cards() {
    let mut card = Deck::new(
        Filter {
            kind: "game".into(),
            tone: "twisted".into(),
            platform: "macos,windows,linux".into(),
            language: "rust".into(),
            ..Default::default()
        },
        34,
    )
    .unwrap()
    .at(0);
    assert!(card.markdown().starts_with(&format!("# {}", card.title)));
    assert!(
        card.markdown()
            .contains("Twisted · Game · macOS + Windows + Linux · Rust")
    );
    card.kind = "app".into();
    card.platform = "ios".into();
    card.language = "swift".into();
    assert_eq!(
        card.markdown().lines().find(|l| l.contains(" · ")),
        Some("Twisted · App · iOS · Swift")
    );
}

mod support;
use support::Sandbox;
fn cli(s: &str) -> Result<String, String> {
    dispatch(&s.split_whitespace().map(String::from).collect::<Vec<_>>())
}
fn data(s: &str) -> Value {
    serde_json::from_str(&cli(s).unwrap()).unwrap()
}
#[test]
fn feedback_counts_only_current_likes_without_exposing_their_contents() {
    use ideate::later::{Feedback, Later, Prototype};
    let dir = Sandbox::new("feedback");
    let mut session = Session::load(&dir.0).unwrap();
    session.decide(true).unwrap();
    let card = &session.saved[0];
    let id = card.id.as_str();
    let mut log = Later::open(&dir.0);
    log.note([id, "removed"].into_iter(), 100).unwrap();
    let mut vote = Feedback {
        funny: Some(true),
        prototype: Some(Prototype::Stalled),
    };
    log.record("removed", vote).unwrap();
    log.record(id, vote).unwrap();
    assert_eq!(log.report(&session.saved)[&card.tone].stalled, 1);
    vote.prototype = Some(Prototype::Worked);
    log.record(id, vote).unwrap();
    assert_eq!(
        log.due([id].into_iter(), 100 + ideate::later::WAIT),
        Some(id)
    );
    log.answer(id, false, false).unwrap();
    let run = || {
        let output = Command::new(env!("CARGO_BIN_EXE_ideate"))
            .args(["feedback", "--format", "json"])
            .env("IDEATE_HOME", &dir.0)
            .output()
            .unwrap();
        assert!(output.status.success());
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    assert_eq!(
        run(),
        serde_json::json!({(card.tone.clone()):{"saved":1,"humor_answers":1,"laughed":1,"intent_answers":1,"still_interested":0,"untried":0,"stalled":0,"worked":1}})
    );
    log.record(id, Feedback::default()).unwrap();
    assert_eq!(run()[&card.tone]["humor_answers"], 0);
    assert_eq!(run()[&card.tone]["worked"], 0);
    assert!(log.record("missing", vote).is_err());
}
#[test]
fn undo_after_restart_restores_early_feedback_without_counting_removed_cards() {
    use ideate::later::{Feedback, Later, Prototype};
    let root = Sandbox::new("early-feedback");
    let mut session = Session::load(&root.0).unwrap();
    let card = Deck::new(
        Filter {
            tone: "wild".into(),
            ..Default::default()
        },
        3217,
    )
    .unwrap()
    .at(4);
    session.keep_card(card.clone()).unwrap();
    let mut log = Later::open(&root.0);
    log.note([card.id.as_str()].into_iter(), 100).unwrap();
    let vote = Feedback {
        funny: Some(true),
        prototype: Some(Prototype::Stalled),
    };
    log.record(&card.id, vote).unwrap();
    session.remove(0).unwrap();
    let mut reopened = Session::load(&root.0).unwrap();
    let mut log = Later::open(&root.0);
    log.note(reopened.saved.iter().map(|c| c.id.as_str()), 200)
        .unwrap();
    assert!(log.report(&reopened.saved).is_empty());
    reopened.undo().unwrap();
    let log = Later::open(&root.0);
    assert_eq!(log.feedback(&card.id), vote);
    assert_eq!(
        log.due([card.id.as_str()].into_iter(), 100 + ideate::later::WAIT),
        Some(card.id.as_str())
    );
}

#[test]
fn collection_shortlist_uses_only_explicit_answers_and_preserves_order() {
    use ideate::later::{Feedback, Later, Prototype::*};
    let root = Sandbox::new("shortlist");
    let mut session = Session::load(&root.0).unwrap();
    let deck = Deck::new(Default::default(), 4571).unwrap();
    for i in (0..7).rev() {
        session.keep_card(deck.at(i)).unwrap();
    }
    let cards = &session.saved;
    let mut log = Later::open(&root.0);
    log.note(cards[..6].iter().map(|c| c.id.as_str()), 100)
        .unwrap();
    for (i, funny, prototype, still) in [
        (0, Some(true), Some(Untried), Some(true)),
        (1, None, Some(Worked), Some(true)),
        (2, Some(false), Some(Untried), Some(false)),
        (3, Some(true), Some(Stalled), None),
        (4, None, None, Some(true)),
        (5, Some(false), Some(Untried), Some(true)),
    ] {
        let id = &cards[i].id;
        log.record(id, Feedback { funny, prototype }).unwrap();
        if let Some(yes) = still {
            log.answer(id, yes, false).unwrap();
        }
    }
    let run = |key: &str| {
        Command::new(env!("CARGO_BIN_EXE_ideate"))
            .args(["collection", "--outcome", key, "--format", "json"])
            .env("IDEATE_HOME", &root.0)
            .output()
            .unwrap()
    };
    let bytes = || ["collection.json", "later.json"].map(|f| fs::read(root.0.join(f)).unwrap());
    let before = bytes();
    for (key, expected) in [
        ("to-try", vec![0, 5]),
        ("interested", vec![0, 1, 4, 5]),
        ("laughed", vec![0, 3]),
        ("untried", vec![0, 2, 5]),
        ("stalled", vec![3]),
        ("worked", vec![1]),
        ("all", (0..7).collect()),
    ] {
        let out = run(key);
        assert!(
            out.status.success(),
            "{key}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let rows: Vec<Card> = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            rows,
            expected
                .into_iter()
                .map(|i: usize| cards[i].clone())
                .collect::<Vec<_>>(),
            "{key}"
        );
    }
    let bad = run("unknown");
    assert!(!bad.status.success() && bad.stdout.is_empty());
    assert_eq!(before, bytes());
    log.record(&cards[0].id, Feedback::default()).unwrap();
    let rows: Vec<Card> = serde_json::from_slice(&run("to-try").stdout).unwrap();
    assert_eq!(rows, std::slice::from_ref(&cards[5]));
}

#[test]
fn cold_cli_reports_compiled_capabilities_without_a_profile() {
    let dir = Sandbox::new("cold");
    let home = dir.0.join("absent");
    let out = Command::new(env!("CARGO_BIN_EXE_ideate"))
        .current_dir(&dir.0)
        .env("IDEATE_HOME", &home)
        .args(["version", "--format", "json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["program"], "ideate");
    assert_eq!(v["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(
        v["capabilities"]["bounded_curate"],
        cfg!(feature = "local-ai")
    );
    assert!(!home.exists());
}

#[cfg(feature = "local-ai")]
#[test]
fn inspection_and_cached_reopen_never_probe_the_provider() {
    let root = Sandbox::new("inspect");
    let dir = root.0.join("batch");
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let run = |cmd: &str, args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ideate"))
            .current_dir(&root.0)
            .env("IDEATE_HOME", root.0.join("home"))
            .args([cmd, "--path", "batch"])
            .args(args)
            .output()
            .unwrap()
    };
    assert!(
        run("batch", &["--seed", "33", "--count", "20", "--top", "3"])
            .status
            .success()
    );
    let check = |n: &str, extra: &[&str]| {
        let mut args = vec!["--max-new", n, "--port", &port, "--model", "fixture"];
        args.extend_from_slice(extra);
        let out = run("curate", &args);
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        out
    };
    let read = |n: &str| {
        let out = check(n, &[]);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    let folder = dir.join("previews");
    let plan = read("0");
    assert_eq!(plan["pending"], 3);
    assert_eq!(plan["workshops_started"], 0);
    assert!(!folder.exists());
    assert!(!check("0", &["--images", "1"]).status.success());
    assert!(!check("bad", &[]).status.success());
    assert!(!run("curate", &["--max-new", "0"]).status.success());
    fs::create_dir(&folder).unwrap();
    let cards = ideate::finalists(&dir).unwrap();
    for (i, c) in cards.iter().enumerate() {
        let path = folder.join(format!("{}.json", c.id));
        fs::write(&path, "{").unwrap();
        assert_eq!(read("0")["saved"], i);
        assert_eq!(fs::read(&path).unwrap(), b"{");
        fs::write(
            path,
            serde_json::json!({"parent":c.id,"model":"fixture","text":"Saved."}).to_string(),
        )
        .unwrap();
    }
    assert!(!check("1", &["--locale", "fr"]).status.success());
    assert_eq!(read("0")["pending"], 0);
    assert!(!folder.join("picks.json").exists());
    let picks = read("1");
    assert_eq!(picks.as_array().unwrap().len(), 3);
    assert_eq!(picks, read("1"));
}

#[test]
fn portable_marketplace_resolves_all_skills() {
    let market: Value =
        serde_json::from_str(include_str!("../.claude-plugin/marketplace.json")).unwrap();
    let plugin = &market["plugins"][0];
    assert_eq!(plugin["name"], "ideate");
    assert_eq!(plugin["source"], "./skills");
    let manifest: Value =
        serde_json::from_str(include_str!("../skills/.claude-plugin/plugin.json")).unwrap();
    assert_eq!(manifest["name"], plugin["name"]);
    let paths: BTreeSet<_> = manifest["skills"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_str().unwrap())
        .collect();
    assert_eq!(
        paths,
        BTreeSet::from(["./ideate", "./ideate-character", "./ideate-loop-test"])
    );
    for path in paths {
        let body = fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("skills")
                .join(path)
                .join("SKILL.md"),
        )
        .unwrap();
        let mut lines = body.lines();
        assert_eq!(lines.next(), Some("---"));
        let header: Vec<_> = lines.by_ref().take_while(|s| *s != "---").collect();
        let name = format!("name: {}", &path[2..]);
        assert!(header.contains(&name.as_str()));
        assert!(header.iter().any(|s| s.starts_with("description: ")));
        assert!(lines.any(|s| s.starts_with("# ")));
    }
}

#[test]
fn a_cold_mcp_session_recovers_and_hands_off_one_selected_card() {
    use serde_json::json;
    let root = Sandbox::new("game-club");
    let profile = root.0.join("empty");
    let cli = || {
        let mut c = Command::new(env!("CARGO_BIN_EXE_ideate"));
        c.current_dir(&root.0)
            .env("IDEATE_HOME", &profile)
            .env_remove("IDEATE_PREVIEWS");
        c
    };
    // A fictional retro club wants eight C64 games and chooses the sixth.
    let direct = |command: &str, option: &str, n: &str| {
        let output = cli()
            .args([
                command,
                "--seed",
                "608",
                "--platform",
                "c64",
                "--kind",
                "game",
                option,
                n,
                "--format",
                "json",
            ])
            .output()
            .unwrap();
        assert!(output.status.success());
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    let deck = direct("roll", "--count", "8");
    assert_eq!(deck.as_array().unwrap().len(), 8);
    let selected = direct("brief", "--index", "5");
    assert_eq!(selected, deck[5]);
    let hunt = direct("hunt", "--max-attempts", "7");
    assert_eq!(hunt["attempts"], 7);
    assert_eq!(hunt["reason"], "limit");
    let version = "io.modelcontextprotocol/protocolVersion";
    let current = "2026-07-28";
    let call = |tool: &str, field: &str, n: u32| {
        json!({"name":tool,"arguments":{
            "seed":608,"platform":"c64","kind":"game",(field):n
        }})
    };
    let mut input = String::new();
    for (id, method, mut params) in [
        ("bad", "server/discover", json!({})),
        ("ready", "server/discover", json!({})),
        ("tools", "tools/list", json!({})),
        ("deck", "tools/call", call("ideate_roll", "count", 8)),
        (
            "invalid",
            "tools/call",
            call("ideate_hunt", "max_attempts", 0),
        ),
        ("hunt", "tools/call", call("ideate_hunt", "max_attempts", 7)),
        ("chosen", "tools/call", call("ideate_brief", "index", 5)),
    ] {
        params["_meta"] = json!({(version):if id=="bad"{"1900-01-01"}else{current},"io.modelcontextprotocol/clientCapabilities":{}});
        input.push_str(
            &json!({"id":id,"jsonrpc":"2.0","method":method,"params":params}).to_string(),
        );
        input.push('\n');
    }
    let path = root.0.join("requests.jsonl");
    fs::write(&path, input).unwrap();
    let out = cli()
        .arg("mcp")
        .stdin(fs::File::open(path).unwrap())
        .output()
        .unwrap();
    assert!(out.status.success());
    let mut replies = std::collections::BTreeMap::new();
    for line in String::from_utf8(out.stdout).unwrap().lines() {
        let msg: Value = serde_json::from_str(line).unwrap();
        assert!(
            replies
                .insert(msg["id"].as_str().unwrap().to_owned(), msg)
                .is_none()
        );
    }
    assert_eq!(replies.len(), 7);
    assert_eq!(replies["bad"]["error"]["code"], -32022);
    assert_eq!(
        replies["ready"]["result"]["supportedVersions"],
        json!([current])
    );
    assert_eq!(
        replies["tools"]["result"]["tools"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    assert_eq!(replies["invalid"]["error"]["code"], -32602);
    for (id, expected) in [("deck", &deck), ("hunt", &hunt), ("chosen", &selected)] {
        let result = &replies[id]["result"];
        assert_eq!(&result["structuredContent"]["data"], expected);
        let text: Value =
            serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(text, result["structuredContent"]);
    }
    let receipt = &replies["chosen"]["result"]["structuredContent"]["data"];
    fs::write(root.0.join("chosen.json"), receipt.to_string()).unwrap();
    let out = cli()
        .args(["handoff", "--idea", "chosen.json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let note = String::from_utf8(out.stdout).unwrap();
    assert!(note.contains(selected["title"].as_str().unwrap()));
    assert!(!note.contains(deck[0]["title"].as_str().unwrap()));
    assert!(note.contains("No second route") && note.contains("two rounds on paper"));
    assert!(note.contains(receipt["route"]["test"].as_str().unwrap()));
    let run = |cmd: &str| {
        cli()
            .args([cmd, "--idea", "chosen.json", "--notes", "notes.json"])
            .output()
            .unwrap()
    };
    let path = root.0.join("notes.json");
    for parent in [deck[0]["id"].clone(), Value::Null] {
        fs::write(
            &path,
            json!({"parent":parent,"text":"WRONG CARD"}).to_string(),
        )
        .unwrap();
        for cmd in ["brief", "handoff"] {
            let rejected = run(cmd);
            assert!(!rejected.status.success() && rejected.stdout.is_empty());
            assert!(String::from_utf8_lossy(&rejected.stderr).contains("another card"));
        }
    }
    fs::write(
        &path,
        json!({"parent":receipt["id"],"text":"Fictional club notes.",
        "sources":[{"kind":"platform","url":"https://example.invalid/club"}]})
        .to_string(),
    )
    .unwrap();
    let reopened = run("handoff");
    assert!(reopened.status.success());
    let text = String::from_utf8(reopened.stdout).unwrap();
    assert!(text.contains("Saved notes (platform) <https://example.invalid/club>"));
    assert!(text.contains("Fictional club notes.") && !text.contains("WRONG CARD"));
    assert_eq!(
        fs::read_to_string(root.0.join("chosen.json")).unwrap(),
        receipt.to_string()
    );
    assert!(!profile.exists());
}

#[test]
fn revised_brief_reopens_by_receipt_or_seed_without_losing_references() {
    use serde_json::json;
    let root = Sandbox::new("revised");
    let card = Deck::new(Filter::default(), 903).unwrap().at(2);
    fs::write(root.0.join("card.json"), serde_json::to_vec(&card).unwrap()).unwrap();
    let path = root.0.join("revision.json");
    let run = |cmd: &str, args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ideate"))
            .current_dir(&root.0)
            .env("IDEATE_HOME", root.0.join("empty"))
            .args([cmd, "--notes", "revision.json"])
            .args(args)
            .output()
            .unwrap()
    };
    let file = ["--idea", "card.json"];
    let seed = ["--seed", "903", "--index", "2"];
    let mut saved = json!({"parent":"other","text":"Revised field guide.",
        "notes":{"name":"Dawn","moment":"Chart a route.","scene":"Map","next":"Check","risk":"Rain","example":"Bus"},
        "sources":[{"kind":"comparison","url":"https://example.invalid/route","excerpt":"PRIVATE"}],
        "before":{"text":"OLD DRAFT"}});
    for bad in ["{".to_owned(), saved.to_string()] {
        fs::write(&path, &bad).unwrap();
        for args in [&file[..], &seed[..]] {
            let out = run("brief", args);
            assert!(!out.status.success() && out.stdout.is_empty());
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), bad);
    }
    #[cfg(feature = "local-ai")]
    {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port().to_string();
        for (cmd, option, value) in [
            ("talk", "--say", "Earlier"),
            ("preview", "--output", "new.png"),
        ] {
            let out = run(
                cmd,
                &["--idea", "card.json", option, value, "--port", &port],
            );
            assert!(!out.status.success() && out.stdout.is_empty());
            assert!(String::from_utf8_lossy(&out.stderr).contains("another card"));
        }
        fs::write(&path, json!({"parent":card.id,"notes":{}}).to_string()).unwrap();
        let out = run(
            "talk",
            &["--idea", "card.json", "--say", "Earlier", "--port", &port],
        );
        assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("workshop"));
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert!(!root.0.join("new.png").exists());
    }
    saved["parent"] = json!(card.id);
    fs::write(&path, saved.to_string()).unwrap();
    let brief = run("brief", &file);
    assert!(brief.status.success());
    assert_eq!(brief.stdout, run("brief", &seed).stdout);
    assert_eq!(
        brief.stdout,
        run("pitch", &["--idea", "card.json", "--view", "details"]).stdout
    );
    for output in [brief, run("handoff", &file)] {
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains("Revised field guide.") && text.contains("may predate revisions"));
        assert_eq!(text.matches("https://example.invalid/route").count(), 1);
        assert!(!text.contains("OLD DRAFT") && !text.contains("PRIVATE"));
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), saved.to_string());
    let revised = run("brief", &file).stdout;
    saved["text"] = json!("Revised field guide.\n[1] https://example.invalid/route");
    fs::write(&path, saved.to_string()).unwrap();
    assert_eq!(run("brief", &file).stdout, revised);
    assert!(!root.0.join("empty").exists());
}

#[test]
fn catalog_integrity() {
    let mut ids = BTreeSet::new();
    for r in routes() {
        assert!(ids.insert(&r.id));
        assert!(!r.test.is_empty());
        assert!(!r.sources.is_empty() && r.sources.iter().all(|s| s.starts_with("https://")));
        for v in [
            &r.kinds,
            &r.languages,
            &r.targets,
            &r.capabilities,
            &r.requires,
            &r.limits,
            &r.sources,
        ] {
            assert!(
                !v.is_empty() && v.iter().all(|s| !s.trim().is_empty()),
                "{}",
                r.id
            );
            assert_eq!(v.len(), v.iter().collect::<BTreeSet<_>>().len(), "{}", r.id)
        }
    }
    assert!(routes().len() >= 90)
}
#[test]
fn saved_routes_respect_the_dealt_family_in_cli_handoffs() {
    let dir = Sandbox::new("route-fit");
    for (kind, family, accepted, rejected) in [
        ("game", "spatial", "unreal-5", "renpy"),
        ("game", "spatial", "godot-4-gdscript", "rust-crossterm"),
        ("game", "narrative", "renpy", "unreal-5"),
        ("game", "grid", "rust-crossterm", "unreal-5"),
        ("tool", "audio", "rust-cpal", "rust-std-cli"),
    ] {
        let args = format!("--platform windows --kind {kind} --family {family} --seed 8061");
        let raw = cli(&format!("brief {args} --format json")).unwrap();
        let card: Card = serde_json::from_str(&raw).unwrap();
        let ways = card.ways();
        assert!(ways.iter().any(|(r, _)| r.id == accepted), "{family}");
        assert!(ways.iter().all(|(r, _)| r.id != rejected));
        let file = dir.0.join("idea.json");
        fs::write(&file, &raw).unwrap();
        for route in [accepted, rejected, "unknown-stack"] {
            let saved = serde_json::json!({"parent":card.id, "text":"Original finding",
                "build":{"route":route, "why":"A specific rationale"}});
            let notes = dir.0.join("notes.json");
            fs::write(&notes, saved.to_string()).unwrap();
            let result = Command::new(env!("CARGO_BIN_EXE_ideate"))
                .current_dir(&dir.0)
                .args(["handoff", "--idea", "idea.json", "--notes", "notes.json"])
                .output()
                .unwrap();
            assert!(result.status.success(), "{:?}", result.stderr);
            let text = String::from_utf8(result.stdout).unwrap();
            assert!(text.contains("Original finding"));
            assert_eq!(text.contains("Saved route "), route != accepted);
            assert_eq!(text.contains("A specific rationale"), route == accepted);
            let expected = if route == accepted {
                accepted
            } else {
                &card.route.id
            };
            assert!(
                text.contains(&format!("{expected} on Windows using")),
                "{text}"
            );
            assert_eq!(fs::read_to_string(&notes).unwrap(), saved.to_string());
            assert_eq!(fs::read_to_string(&file).unwrap(), raw);
        }
        card.validate().unwrap();
    }
}

#[test]
fn blood_cli_is_an_explicit_experimental_route() {
    assert_eq!(
        data("routes --language blood --format json")[0]["id"],
        "blood-cli"
    );
    assert!(
        data("routes --format json")
            .as_array()
            .unwrap()
            .iter()
            .all(|route| route["id"] != "blood-cli")
    );
    for stack in ["blood-cli", "rust-std-cli"] {
        let routes = |family: &str| {
            data(&format!(
                "routes --stack {stack} --family {family} --format json"
            ))
        };
        assert_eq!(routes("data")[0]["id"], stack);
        assert_eq!(routes("arcade"), serde_json::json!([]));
    }
    let command =
        "roll --language blood --kind tool --runs local --seed 42 --count 3 --format jsonl";
    let output = cli(command).unwrap();
    assert_eq!(output, cli(command).unwrap());
    let cards: Vec<Card> = output
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert!(!cards.is_empty());
    for card in cards {
        assert_eq!(card.language, "blood");
        assert_eq!(card.route.id, "blood-cli");
        assert!(card.route.capabilities.iter().any(|c| c == "experimental"));
        card.validate().unwrap();
    }
    assert_eq!(
        data("routes --language blood --platform ios --format json"),
        serde_json::json!([])
    );
    assert!(cli("roll --language blood --platform ios --format json").is_err());
    assert_eq!(
        data("routes --language blood --kind game --family arcade --format json"),
        serde_json::json!([])
    );
    assert!(cli("roll --language blood --kind game --family arcade --format json").is_err());
    assert_eq!(
        data(
            "routes --stack unity-console,blood-cli --kind game --family grid --platform linux --format json"
        ),
        serde_json::json!([])
    );
    assert!(
        cli("roll --stack unity-console,blood-cli --kind game --family grid --platform linux --format json").is_err()
    );
}

#[test]
fn ten_thousand_filtered_rolls() {
    // Every seed still runs. Independent ranges share the work.
    std::thread::scope(|scope| {
        for first in (0..10000).step_by(625) {
            scope.spawn(move || (first..first + 625).for_each(filtered_roll));
        }
    });
}
fn filtered_roll(seed: u64) {
    {
        let (kind, platform, language) = match seed % 5 {
            0 => ("game", "ios,android", "rust"),
            1 => ("game", "linux", "fortran"),
            2 => ("app", "android", "kotlin"),
            3 => ("tool", "windows,macos,linux", "rust"),
            _ => ("game", "web", "gdscript"),
        };
        let f = Filter {
            kind: kind.into(),
            platform: platform.into(),
            language: language.into(),
            ..Default::default()
        };
        let d = Deck::new(f.clone(), seed).unwrap();
        let c = d.at(0);
        assert!(f.matches(&c.route));
        assert_eq!(c.language, language);
        assert_eq!(c.platform, platform);
        assert_eq!(c.kind, kind);
        assert_eq!(c.shiny, d.shiny(0));
    }
}
#[test]
fn mix_replay_and_limits() {
    let d = Deck::new(Filter::default(), 77).unwrap();
    let cards: Vec<_> = (0..10).map(|i| d.at(i)).collect();
    assert_eq!(
        cards.iter().map(|c| &c.idea).collect::<BTreeSet<_>>().len(),
        10
    );
    for (tone, n) in [("grounded", 3), ("twisted", 5), ("wild", 2)] {
        assert_eq!(cards.iter().filter(|c| c.tone == tone).count(), n)
    }
    for c in &cards {
        c.validate().unwrap();
        assert!(c.markdown().contains(&c.test))
    }
    let mut changed = cards[0].clone();
    changed.shiny = !changed.shiny;
    assert!(changed.validate().is_err());
    for s in [
        "roll --stack godot-4-csharp --platform web",
        "roll --kind game --language swift --platform android",
        "roll --count 0",
        "roll --count 101",
        "roll --start nonsense",
        "roll --seed 0 --seed 1",
        "hunt --max-attempts 1000001",
        "roll --index 18446744073709551615 --count 2",
        "hunt --index 18446744073709551615",
        "roll --kind",
        "roll --format xml",
        "roll --fake ok",
        "brief --idea bad --seed 1",
        "roll --seed xyz",
        "oops",
        "init",
        "validate",
    ] {
        assert!(cli(s).is_err(), "{s}")
    }
}
#[test]
fn hunt_is_chunk_independent() {
    let h = data("hunt --seed 7 --max-attempts 1000000 --format json");
    let c: Card = serde_json::from_value(h["card"].clone()).unwrap();
    assert!(c.shiny);
    c.validate().unwrap();
    assert_eq!(c.index + 1, h["next_index"].as_u64().unwrap());
    if c.index > 0 {
        assert_eq!(
            data(&format!("hunt --seed 7 --max-attempts {}", c.index))["reason"],
            "limit"
        )
    }
    assert_eq!(
        data(&format!(
            "hunt --seed 7 --index {} --max-attempts 1",
            c.index
        ))["card"],
        h["card"]
    )
}
#[test]
fn session_history_and_conflicts() {
    let dir = Sandbox::new("session");
    let mut s = Session::load(&dir.0).unwrap();
    let mut stale = Session::load(&dir.0).unwrap();
    let mut before = vec![];
    for i in 0..11 {
        before.push(s.current.clone());
        s.decide(i % 2 == 0).unwrap()
    }
    // The second window catches up, keeps its card and loses nothing.
    let waiting = stale.current.clone();
    assert!(stale.decide(true).unwrap_err().contains("another window"));
    assert_eq!(stale.current, waiting);
    assert_eq!(stale.saved, s.saved);
    let mut s = Session::load(&dir.0).unwrap();
    for i in (1..11).rev() {
        s.undo().unwrap();
        assert_eq!(s.current, before[i])
    }
    assert!(s.undo().is_err());
    assert_eq!(s.saved, vec![before[0].clone()]);
    s.remove(0).unwrap();
    assert!(s.saved.is_empty());
    assert!(s.remove(0).is_err());
    s.undo().unwrap();
    assert_eq!(s.saved.len(), 1);
    s.configure(Filter {
        language: "fortran".into(),
        ..Default::default()
    })
    .unwrap();
    let id = s.current.idea.clone();
    s.more().unwrap();
    assert_ne!(id, s.current.idea);
    fs::remove_file(dir.0.join("collection.backup.json")).unwrap();
    fs::write(dir.0.join("collection.json"), "{").unwrap();
    assert!(Session::load(&dir.0).is_err());
}
#[test]
fn a_file_cut_short_comes_back_and_one_from_the_future_is_left_alone() {
    let dir = Sandbox::new("mend");
    let store = dir.0.join("collection.json");
    let mut s = Session::load(&dir.0).unwrap();
    s.decide(true).unwrap();
    s.decide(true).unwrap();
    let whole = fs::read(&store).unwrap();
    // Cut off anywhere, including a file of nothing but zeros after a power cut.
    for broken in [vec![], vec![0; 900], whole[..whole.len() / 2].to_vec()] {
        fs::write(&store, &broken).unwrap();
        let mended = Session::load(&dir.0).unwrap();
        assert_eq!(mended.saved, s.saved[1..]);
        let note = mended.recovered.unwrap();
        let kept = note.split("kept as ").nth(1).unwrap().trim_end_matches('.');
        assert_eq!(fs::read(kept).unwrap(), broken);
        assert!(Session::load(&dir.0).unwrap().recovered.is_none());
    }
    let newer = String::from_utf8(whole).unwrap().replace("0.1.5", "9.9.9");
    fs::write(&store, &newer).unwrap();
    assert!(Session::load(&dir.0).is_err());
    assert_eq!(fs::read_to_string(&store).unwrap(), newer);
}
#[test]
fn an_import_that_was_cut_off_leaves_nothing_behind() {
    let dir = Sandbox::new("cut");
    let mut s = Session::load(&dir.0).unwrap();
    s.decide(true).unwrap();
    let mut other = Session::new(5, Filter::default()).unwrap();
    other.decide(true).unwrap();
    let likes = dir.0.join("likes.json");
    other.export_likes(&likes).unwrap();
    // What is left when the program is killed between writing and renaming.
    let half = dir.0.join("collection.4242-1.tmp");
    fs::write(&half, "{\"current\":").unwrap();
    let mut s = Session::load(&dir.0).unwrap();
    assert_eq!(s.saved.len(), 1);
    assert_eq!(s.import_likes(&likes).unwrap(), 1);
    assert!(!half.exists());
    assert_eq!(Session::load(&dir.0).unwrap().saved.len(), 2);
}
#[test]
fn likes_from_a_sync_conflict_are_found_and_merged() {
    let (here, there) = (Sandbox::new("here"), Sandbox::new("there"));
    let mut a = Session::load(&here.0).unwrap();
    a.decide(true).unwrap();
    fs::copy(
        here.0.join("collection.json"),
        there.0.join("collection.json"),
    )
    .unwrap();
    let mut b = Session::load(&there.0).unwrap();
    b.decide(true).unwrap();
    b.decide(true).unwrap();
    a.decide(false).unwrap();
    assert!(a.conflicts().is_empty());
    // The names five sync services give the copy that lost.
    for name in [
        "collection (Desk's conflicted copy 2026-12-25).json",
        "collection-LAPTOP.json",
        "collection.sync-conflict-20261225-101010-ABCDEFG.json",
        "collection 2.json",
        "collection (1).json",
    ] {
        let copy = here.0.join(name);
        fs::copy(there.0.join("collection.json"), &copy).unwrap();
        assert_eq!(a.conflicts(), [(copy.clone(), 2)]);
        assert_eq!(a.import_likes(&copy).unwrap(), 2);
        assert!(a.conflicts().is_empty());
        a.undo().unwrap();
        assert_eq!(a.saved.len(), 1);
        fs::remove_file(copy).unwrap();
    }
}
#[test]
fn cli_formats_and_new_repository() {
    assert!(cli("help").unwrap().contains("review"));
    assert_eq!(cli("roll --help"), cli("help"));
    assert_eq!(
        cli("--version").unwrap(),
        concat!("ideate ", env!("CARGO_PKG_VERSION"))
    );
    assert!(!cli("routes --kind game").unwrap().is_empty());
    assert!(!cli("routes --format jsonl").unwrap().is_empty());
    assert!(data("routes --format json --platform ios,android").is_array());
    assert_eq!(
        cli("roll --count 2 --format jsonl")
            .unwrap()
            .lines()
            .count(),
        2
    );
    assert!(
        cli("roll --format markdown")
            .unwrap()
            .contains("## Workshop")
    );
    let dir = Sandbox::new("repo");
    let file = dir.0.join("receipt.json");
    let out = dir.0.join("new repo");
    let payload = cli("brief --seed 43 --index 2 --format json").unwrap();
    fs::write(&file, &payload).unwrap();
    let args = |cmd: &str| {
        vec![
            cmd.to_string(),
            "--idea".into(),
            file.to_string_lossy().into_owned(),
        ]
    };
    assert!(
        dispatch(&args("validate"))
            .unwrap()
            .contains("Platform test")
    );
    let mut init = args("init");
    init.extend(["--path".into(), out.to_string_lossy().into_owned()]);
    let initialize = || {
        Command::new(env!("CARGO_BIN_EXE_ideate"))
            .args(&init)
            .env("IDEATE_HOME", &dir.0)
            .output()
            .unwrap()
    };
    assert!(initialize().status.success());
    assert!(!initialize().status.success());
    let projects = ideate::projects::list(&dir.0).unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(serde_json::to_string(&projects[0]).unwrap(), payload);
    assert!(out.join(".git").exists());
    assert_eq!(fs::read_to_string(out.join("idea.json")).unwrap(), payload);
    let bin = env!("CARGO_BIN_EXE_ideate");
    let run = |a: &[&str]| {
        Command::new(bin)
            .args(a)
            .env("IDEATE_HOME", &dir.0)
            .output()
            .unwrap()
    };
    let collection = run(&["collection", "--format", "json"]);
    assert_eq!(String::from_utf8_lossy(&collection.stdout).trim(), "[]");
    let bad = run(&["roll", "--platform", "unknown"]);
    assert_eq!(bad.status.code(), Some(3));
    assert!(bad.stdout.is_empty());
}

/// `ideate brief > card.json` in Windows PowerShell once made a file Ideate refused.
#[test]
fn a_card_saved_by_any_shell_opens_again() {
    let dir = Sandbox::new("shell");
    let file = dir.0.join("card.json");
    let payload = cli("brief --seed 42 --index 1 --kind game --format json").unwrap();
    let title = |json: &str| serde_json::from_str::<Card>(json).unwrap().title;
    assert!(title(&payload).contains('×'));
    let safe = ideate::ascii_json(&payload);
    assert!(safe.is_ascii() && title(&safe) == title(&payload));
    // An emoji takes two units, every line of JSONL counts and plain text is left alone.
    assert_eq!(
        ideate::ascii_json("\"🐋\"\n[\"é\"]"),
        "\"\\ud83d\\udc0b\"\n[\"\\u00e9\"]"
    );
    assert_eq!(ideate::ascii_json("Packing × whales"), "Packing × whales");
    let wide = |order: fn(u16) -> [u8; 2]| -> Vec<u8> {
        "\u{feff}"
            .encode_utf16()
            .chain(payload.encode_utf16())
            .flat_map(order)
            .collect()
    };
    for bytes in [
        wide(u16::to_le_bytes),
        wide(u16::to_be_bytes),
        format!("\u{feff}{payload}").into_bytes(),
        safe.into_bytes(),
    ] {
        fs::write(&file, bytes).unwrap();
        let args = ["validate", "--idea", file.to_str().unwrap()].map(String::from);
        assert!(dispatch(&args).unwrap().contains("×"));
    }
}

#[test]
fn model_test_cards_still_replay() {
    let cards = include_str!("../evals/cards.jsonl").lines();
    let cards: Vec<ideate::Card> = cards.map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(cards.len(), 12);
    for card in cards {
        card.validate().unwrap();
    }
}

#[test]
fn published_schema_lists_every_card_and_filter_field() {
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../schema/card-v1.json")).unwrap();
    let fields = &schema["properties"];
    let card = cli(
        "brief --format json --seed 4 --kind game --platform android --topic action --runs local \
         --die d20 --scope quick --prefer arcade --favorites arcade --exclude device",
    )
    .unwrap();
    let card: serde_json::Value = serde_json::from_str(&card).unwrap();
    for (name, value) in card.as_object().unwrap() {
        assert!(fields[name].is_object(), "{name} is missing");
        if value == "" {
            assert!(fields[name]["minLength"].is_null(), "{name} can be empty");
        }
    }
    for name in card["filter"].as_object().unwrap().keys() {
        let known = &fields["filter"]["properties"][name];
        assert!(known.is_object(), "filter {name} is missing");
    }
    for name in ["topic", "runs", "die", "scope", "favorites", "exclude"] {
        assert!(card["filter"][name].is_string(), "{name} was not used");
    }
}

#[test]
fn stable_receipts_on_every_host() {
    use sha2::{Digest, Sha256};
    for (args, archived, expected) in [
        (
            "--seed 731 --index 400",
            "7caad62c29989fe8588e9839b7a0572f383054a96ddb6043afdb755b5fc497b9",
            "01e91da53b5fd7c4d94a0b3cea03275d731a0631964da09f11d9701b2fb75d10",
        ),
        (
            "--seed 18 --platform nes --index 1",
            "02fdac5f2a88c4e607412457365af82475da1bf0c01ca63f5c8e9b59958206f0",
            "527696e813735e6f252b462a74e5875fe19318b229f74fee6cbe967cc15b0b46",
        ),
        (
            "--seed 30 --platform ios,android --scope complex --prefer arcade --die d20",
            "3bcfaf9b4dd59de259d4f5a1703a61625368411e1ae3b3fb342b9ab5e01df673",
            "c98c623d0868e72a4559513026fb3494599e4809f3b3e23a4c1fec66f5db0fc9",
        ),
        (
            "--seed 1 --platform amiga --index 87",
            "46d4f2f99652d5b8709dc28a5196731a0cae0c3d6796a3602c7738120ffbfd8f",
            "e5434dc368c4fb69e91c63ceefc0366a4dec7a0daf3905c488f8cde8614317fc",
        ),
        (
            "--seed 19 --language fortran",
            "72c4c38af0f120625ded1d23d8e941f23540ace4448acdb784e42cf3cc9f594f",
            "6adacde3608852c5375cb9bdc9910a521a1f9d8b7381a474f958032628bccf9f",
        ),
        (
            "--seed 91 --platform switch",
            "64ddd587004c63bb535b1b534258e6a81cd2abe3f998bfefdc8935fd50cf889b",
            "47bc9fac18bcb53a37bbc7af5cef5ceabfef5be6e6ebeed5e300a8c74b45203b",
        ),
    ] {
        let card = cli(&format!("brief --format json {args}")).unwrap();
        let dealt: Card = serde_json::from_str(&card).unwrap();
        let seed = u64::from_str_radix(&dealt.seed, 16).unwrap();
        let previous = Deck::edition_four(dealt.filter.clone(), seed)
            .unwrap()
            .at(dealt.index);
        assert_eq!(
            format!(
                "{:x}",
                Sha256::digest(serde_json::to_vec(&previous).unwrap())
            ),
            archived,
            "edition four {args}"
        );
        // Preserve every original edition-5 golden, including the historical
        // explicit d20 row. New explicit dice intentionally change receipts.
        let legacy = Deck::edition_five(dealt.filter.clone(), seed)
            .unwrap()
            .at(dealt.index);
        legacy.validate().unwrap();
        let legacy_json = serde_json::to_string(&legacy).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(legacy_json.as_bytes())),
            expected,
            "edition five {args}"
        );
        if dealt.filter.die.is_empty() {
            assert_eq!(card, legacy_json, "unchanged implicit deal {args}");
        } else {
            assert_ne!(card, legacy_json, "new explicit dice {args}");
            assert_ne!(dealt.catalog, legacy.catalog);
            assert_eq!(dealt.concepts().len(), 2);
            assert!(dealt.modifier().is_some());
            dealt.validate().unwrap();
        }
    }
}

#[test]
fn explicit_dice_cli_retains_typed_modifier_and_lab_receipt() {
    for die in ["d6", "d20"] {
        let opts = format!("--seed 30 --kind game --family grid --platform c64 --die {die}");
        let raw = cli(&format!("brief --format json {opts}")).unwrap();
        let card: Card = serde_json::from_str(&raw).unwrap();
        assert_eq!(card.concepts().len(), 2);
        assert_eq!(card.variation.is_empty(), die == "d6");
        assert_eq!(card.modifier().is_some(), die == "d20");
        card.validate().unwrap();
        let report = card.lab("auto").unwrap();
        let lab = data(&format!("brief --lab auto --format json {opts}"));
        assert_eq!(lab, serde_json::to_value(&report).unwrap());
        assert_eq!(lab["dice"]["modifier"].is_null(), die == "d6");
        assert_eq!(lab["receipt"], card.id);
        assert_eq!(
            cli(&format!("brief --lab auto {opts}")).unwrap(),
            report.text()
        );
    }
}

#[test]
fn likes_merge_replays_before_writing_and_undo_survives_restart() {
    let root = Sandbox::new("portable");
    let file = root.0.join("likes.json");
    let mut session = Session::load(&root.0).unwrap();
    session.decide(true).unwrap();
    let original = session.saved.clone();
    let current = session.current.clone();
    let mut other = Session::new(33, Filter::default()).unwrap();
    other.decide(true).unwrap();
    other.decide(true).unwrap();
    other.saved.extend(original.clone());
    other.saved.push(other.saved[0].clone());
    other.export_likes(&file).unwrap();
    assert!(session.export_likes(&file).is_err());
    let store = root.0.join("collection.json");
    let before = fs::read(&store).unwrap();
    let mut broken = other.saved.clone();
    broken.last_mut().unwrap().title.push('!');
    let bad = root.0.join("bad.json");
    fs::write(&bad, serde_json::to_vec(&broken).unwrap()).unwrap();
    assert!(session.import_likes(&bad).is_err());
    assert_eq!(before, fs::read(&store).unwrap());
    assert_eq!(session.import_likes(&file).unwrap(), 2);
    assert_eq!(session.saved, other.saved[..3]);
    assert_eq!(session.current, current);
    assert_eq!(session.import_likes(&file).unwrap(), 0);
    let mut reopened = Session::load(&root.0).unwrap();
    reopened.undo().unwrap();
    assert_eq!(reopened.saved, original);
    assert_eq!(reopened.current, current);
    let mut doc: Value = serde_json::from_slice(&fs::read(&store).unwrap()).unwrap();
    doc["saved"][0]["id"] = "edited".into();
    fs::write(&store, doc.to_string()).unwrap();
    assert!(Session::load(&root.0).is_err());
}

#[test]
fn category_preferences_shape_the_first_hand_but_never_bypass_targets() {
    let mut wins = 0;
    for seed in 0..12 {
        let original = Deck::new(Filter::default(), seed).unwrap();
        let favored = Deck::new(
            Filter {
                favorites: "arcade,utility".into(),
                ..Default::default()
            },
            seed,
        )
        .unwrap();
        let count = |deck: &Deck| {
            (0..10)
                .filter(|i| matches!(deck.at(*i).family.as_str(), "arcade" | "utility"))
                .count()
        };
        assert!(count(&favored) >= count(&original));
        wins += usize::from(count(&favored) > count(&original));
        assert_eq!(original.shiny(11), favored.shiny(11));
    }
    assert!(wins > 4);
    for args in [
        "--favorites utility --exclude utility",
        "--exclude bogus",
        "--platform nes --exclude grid",
    ] {
        assert!(cli(&format!("roll {args}")).is_err());
    }
    let deck = Deck::new(
        Filter {
            exclude: "arcade,utility".into(),
            favorites: "grid".into(),
            platform: "ios,android".into(),
            ..Default::default()
        },
        25,
    )
    .unwrap();
    for i in 0..60 {
        let c = deck.at(i);
        assert!(!matches!(c.family.as_str(), "arcade" | "utility"));
        assert_eq!(c.platform, "ios,android");
        if i % 20 == 0 {
            c.validate().unwrap();
        }
    }
}

/// Real cards from builds before the matched decks. They have to replay forever.
#[test]
fn cards_from_earlier_editions_still_replay() {
    let mut count = 0;
    let decks = [
        ("0.1.2", include_str!("fixtures/receipts-0.1.2.jsonl")),
        ("0.1.3", include_str!("fixtures/receipts-0.1.3.jsonl")),
        ("0.1.4", include_str!("fixtures/receipts-0.1.4.jsonl")),
    ];
    for (engine, line) in decks
        .iter()
        .flat_map(|(engine, cards)| cards.lines().map(move |line| (engine, line)))
    {
        let card: Card = serde_json::from_str(line).unwrap();
        assert_eq!(card.engine, *engine);
        assert_eq!(card.blocks().is_some(), *engine == "0.1.4");
        assert!(card.concepts().is_empty());
        card.validate()
            .unwrap_or_else(|e| panic!("{}: {e}", card.id));
        assert!(!card.activity().is_empty() && !card.setting().starts_with("mix-"));
        count += 1;
    }
    assert_eq!(count, 36 + 27 + 30);
}

#[test]
fn twists_split_cleanly_from_matched_cards() {
    let deck = Deck::new(Filter::default(), 9).unwrap();
    let mut twisted = 0;
    for index in 0..300 {
        let card = deck.at(index);
        let (concept, twist) = card.concept();
        assert_eq!(twist.is_some(), !card.variation.is_empty(), "{}", card.idea);
        if let Some(rule) = twist {
            assert_eq!(format!("{concept} {rule}"), card.premise);
            twisted += 1;
        }
    }
    // About one card in six has a third concept.
    assert!((30..80).contains(&twisted), "{twisted}");
}

#[test]
fn alternatives_keep_all_targets_languages_and_hardware() {
    let deal = |filters: &str| -> Card {
        serde_json::from_value(data(&format!("brief --seed 9217 --format json {filters}"))).unwrap()
    };
    let game =
        deal("--kind game --family spatial --platform windows,macos,linux --language rust,cpp");
    let ways = game.ways();
    assert_eq!(
        ways.iter()
            .map(|(r, _)| r.id.as_str())
            .collect::<BTreeSet<_>>(),
        BTreeSet::from(["rust-bevy", "rust-bevy-rapier", "rust-fyrox", "unreal-5"])
    );
    let wrong = serde_json::json!({"build":{"route":"unreal-5","language":"rust"}});
    assert!(game.resolve_build(Some(&wrong)).1.is_some());
    let device = deal("--kind firmware --platform rp2040");
    assert!(
        device
            .ways()
            .iter()
            .all(|(r, _)| r.targets.iter().any(|t| t == "rp2040"))
    );
    let web = serde_json::json!({"build":{"route":"phaser"}});
    assert!(
        device
            .resolve_build(Some(&web))
            .1
            .unwrap()
            .contains("rp2040")
    );
    assert_eq!(deal("--kind game --platform c64").ways().len(), 1);
    let story = deal("--kind game --family narrative --platform windows");
    assert_eq!(story.ways().len(), 1);
    assert!(
        cli("brief --kind game --family spatial --stack renpy --platform windows --seed 9217")
            .unwrap_err()
            .contains("No documented")
    );
}

#[test]
fn offline_lab_keeps_the_deal_and_replays_custom_studies() {
    let sandbox = Sandbox::new("concept-lab");
    let opts = "--kind game --family grid --platform c64 --seed 12281";
    let raw = cli(&format!("brief {opts} --format json")).unwrap();
    let card: Card = serde_json::from_str(&raw).unwrap();
    fs::write(sandbox.0.join("card.json"), &raw).unwrap();
    let cmd = |command: &str, pair: &str| {
        let output = Command::new(env!("CARGO_BIN_EXE_ideate"))
            .current_dir(&sandbox.0)
            .args([command, "--idea", "card.json", "--lab", pair])
            .output()
            .unwrap();
        assert!(output.status.success(), "{:?}", output.stderr);
        String::from_utf8(output.stdout).unwrap()
    };
    let mut ids = BTreeSet::new();
    for pair in [
        "auto",
        "peanut-butter,ants",
        "surfing,vampires",
        "bees,fireflies",
    ] {
        let lab = card.lab(pair).unwrap();
        assert!(ids.insert(lab.digest.clone()));
        let result = data(&format!("brief {opts} --lab {pair} --format json"));
        assert_eq!(result, serde_json::to_value(&lab).unwrap());
        assert_eq!(cmd("brief", pair).trim(), lab.text());
        assert!(cmd("handoff", pair).contains(&lab.text()));
        assert_eq!(
            lab.authored_study,
            matches!(pair, "peanut-butter,ants" | "surfing,vampires")
        );
        assert_eq!(lab.directions.len(), 3);
    }
    assert!(
        card.lab("peanut-butter,ants")
            .unwrap()
            .text()
            .contains("strand the queen")
    );
    let night = card.lab("vampires,surfing").unwrap().text();
    for term in ["beach shack", "DJ booth", "bat", "surf taxi"] {
        assert!(night.contains(term));
    }
    assert!(!night.contains("hunger"));
    for bad in [
        "ants",
        "ants,ants",
        "ants,ant-colonies",
        "unknown,ants",
        "ants,surfing,bees",
    ] {
        assert!(card.lab(bad).is_err());
    }
    assert_eq!(
        cli(&format!("pitch {opts} --view lab")).unwrap(),
        card.lab("auto").unwrap().text()
    );
    assert_eq!(cli(&format!("brief {opts} --format json")).unwrap(), raw);
    assert_eq!(
        fs::read_to_string(sandbox.0.join("card.json")).unwrap(),
        raw
    );
    assert!(cli("brief --lab auto --family narrative --platform windows --seed 1").is_err());
    assert!(
        cli("brief --lab surfing,vampires --platform web --language blood --kind game --seed 1")
            .is_err()
    );
    assert!(cli("brief --lab auto --topic productivity --kind app --seed 1").is_err());
}

#[test]
fn compact_roll_is_the_same_pair_the_workshop_receives() {
    let opts = "--seed 42 --kind game --platform nes --pair running,gators";
    assert_eq!(
        cli(&format!("roll {opts}")).unwrap(),
        "Running × gators · NES game in C"
    );
    let receipt: Card =
        serde_json::from_str(&cli(&format!("brief {opts} --format json")).unwrap()).unwrap();
    receipt.validate().unwrap();
    assert_eq!(receipt.idea, "running+gators");
    assert!(receipt.variation.is_empty());
    assert_eq!(receipt.route.id, "nes-cc65");
    assert!(receipt.markdown().contains("literal meeting"));
    assert!(receipt.lab("auto").is_ok());
    for bad in ["--language rust", "--tone wild"] {
        assert!(cli(&format!("roll {opts} {bad}")).is_err());
    }
    for bad in [
        "gators",
        "gators,gators",
        "running,unknown",
        "running,gators,construction",
        "gators,herons",
    ] {
        assert!(cli(&format!("roll --pair {bad}")).is_err());
    }
    for opt in [
        "--kind app --topic business",
        "--kind service --topic business --runs cloud",
    ] {
        let output = cli(&format!(
            "roll --seed 8 --pair construction,gators {opt} --format json"
        ))
        .unwrap();
        let cards: Vec<Card> = serde_json::from_str(&output).unwrap();
        assert_eq!(cards[0].idea, "construction+gators");
        cards[0].validate().unwrap();
    }
    let list: Value = serde_json::from_str(&cli("ingredients --format json").unwrap()).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 896);
    assert!(cli("ingredients").unwrap().contains("gators | wetlands"));
}

#[test]
fn fourth_edition_keeps_its_original_receipts() {
    for (filter, id, title) in [
        (
            Filter::default(),
            "9f580ab49d4cfdf4-92",
            "Parkour × auctions",
        ),
        (
            Filter {
                language: "blood".into(),
                ..Default::default()
            },
            "405ebcb318a5829f-92",
            "Balconies × budgets decided by neighbors",
        ),
        (
            Filter {
                stack: "go-fyne".into(),
                ..Default::default()
            },
            "af29eb0d24721961-92",
            "Taxi drivers × bicycles",
        ),
        (
            Filter {
                platform: "switch".into(),
                ..Default::default()
            },
            "2f1cd04153276d0f-92",
            "Neighborhood watch × night shifts",
        ),
    ] {
        let card = Deck::edition_four(filter, 9103).unwrap().at(92);
        assert_eq!(card.id, id);
        assert_eq!(card.title, title);
        card.validate().unwrap();
    }
}

#[test]
fn missing_idea_names_the_input_file() {
    for cmd in ["brief", "handoff", "validate", "pitch"] {
        let error = cli(&format!("{cmd} --idea missing-idea.json")).unwrap_err();
        assert!(
            error.contains("Idea file")
                && error.contains("missing-idea.json")
                && !error.contains("Collection storage")
        );
    }
}

#[test]
fn release_links_track_the_package_version() {
    let version = env!("CARGO_PKG_VERSION");
    let download = format!("https://github.com/pueo-labs/ideate/releases/download/v{version}");
    for installer in [
        include_str!("../install.sh"),
        include_str!("../install.ps1"),
    ] {
        assert!(installer.contains(&download), "Expected {download}");
    }
    assert!(include_str!("../README.md").contains(&format!("releases/tag/v{version})")));
}
