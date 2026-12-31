use ideate::{
    Deck, EvidenceStatus, Filter, FitSignal, Priority, ROUTE_FIT_VERSION, compare_routes, dispatch,
    evaluate_routes, evidence_record_ids, handoff, route_evidence, routes,
};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    io::Write,
    process::{Command, Stdio},
    time::Instant,
};

fn cli(args: &[&str]) -> Result<String, String> {
    dispatch(&args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
}

#[test]
fn evidence_sidecar_covers_all_routes_honestly_without_fabricated_claims() {
    let catalog = routes();
    assert_eq!(catalog.len(), 118);
    let catalog_ids: BTreeSet<&str> = catalog.iter().map(|r| r.id.as_str()).collect();

    for record_id in evidence_record_ids() {
        assert!(
            catalog_ids.contains(record_id),
            "sidecar record {record_id} does not exist in catalog"
        );
    }

    let mut ran_count = 0usize;
    let mut built_count = 0usize;
    let mut linked_count = 0usize;
    let mut checked_count = 0usize;
    let mut doc_count = 0usize;

    for route in catalog {
        let ev = route_evidence(&route.id);
        assert_eq!(ev.version, "route-evidence-1");
        assert!(!ev.checked.is_empty(), "{} missing checked date", route.id);
        assert!(!ev.summary.is_empty(), "{} missing summary", route.id);
        assert!(!ev.gaps.is_empty(), "{} missing explicit gaps", route.id);
        assert!(!ev.source.is_empty(), "{} missing source", route.id);
        assert!(
            ev.hardware_tested.is_empty(),
            "{} claims physical hardware testing not in validation records",
            route.id
        );
        assert!(
            ev.store_tested.is_empty(),
            "{} claims store acceptance not in validation records",
            route.id
        );
        for target in ev
            .built_targets
            .iter()
            .chain(&ev.ran_targets)
            .chain(&ev.emulated_targets)
        {
            assert!(
                route.targets.contains(target),
                "{} evidence target {target} is not in route.targets {:?}",
                route.id,
                route.targets
            );
        }
        match ev.status {
            EvidenceStatus::Ran => {
                assert!(
                    !ev.ran_targets.is_empty() || !ev.emulated_targets.is_empty(),
                    "{} marked ran without ran_targets or emulated_targets",
                    route.id
                );
                ran_count += 1;
            }
            EvidenceStatus::BuiltOnly => {
                assert!(ev.ran_targets.is_empty() && ev.emulated_targets.is_empty());
                assert!(!ev.built_targets.is_empty());
                built_count += 1;
            }
            EvidenceStatus::LinkedOnly => {
                assert!(ev.ran_targets.is_empty() && ev.emulated_targets.is_empty());
                assert!(!ev.built_targets.is_empty());
                linked_count += 1;
            }
            EvidenceStatus::CheckedOnly => {
                assert!(ev.ran_targets.is_empty() && ev.built_targets.is_empty());
                checked_count += 1;
            }
            EvidenceStatus::DocumentedOnly => {
                assert!(
                    ev.built_targets.is_empty()
                        && ev.ran_targets.is_empty()
                        && ev.emulated_targets.is_empty()
                );
                doc_count += 1;
            }
        }
    }

    assert_eq!(ran_count, 13);
    assert_eq!(built_count, 24);
    assert_eq!(linked_count, 6);
    assert_eq!(checked_count, 1);
    assert_eq!(doc_count, 74);

    assert_eq!(
        route_evidence("blood-cli").status,
        EvidenceStatus::DocumentedOnly
    );
    assert_eq!(
        route_evidence("unity-console").status,
        EvidenceStatus::DocumentedOnly
    );
    let c64 = route_evidence("c64-cc65");
    assert_eq!(c64.status, EvidenceStatus::Ran);
    assert!(c64.ran_targets.is_empty());
    assert_eq!(c64.emulated_targets, vec!["c64"]);
}

#[test]
fn held_out_family_and_target_matrix_has_zero_false_positives_or_negatives() {
    struct MatrixCase {
        name: &'static str,
        filter: Filter,
        must_include: &'static [&'static str],
        must_exclude: &'static [&'static str],
    }

    let cases = [
        MatrixCase {
            name: "windows spatial game excludes dialogue and terminal stacks",
            filter: Filter {
                kind: "game".into(),
                family: "spatial".into(),
                platform: "windows".into(),
                ..Default::default()
            },
            must_include: &["godot-4-gdscript", "rust-bevy", "unity-6-player"],
            must_exclude: &[
                "renpy",
                "rust-crossterm",
                "ink-web",
                "c64-cc65",
                "blood-cli",
                "unity-console",
            ],
        },
        MatrixCase {
            name: "narrative game requires branching dialogue",
            filter: Filter {
                kind: "game".into(),
                family: "narrative".into(),
                ..Default::default()
            },
            must_include: &["renpy", "ink-web"],
            must_exclude: &["rust-bevy", "unreal-5", "phaser", "blood-cli"],
        },
        MatrixCase {
            name: "data tool excludes audio, gui and unrequested blood",
            filter: Filter {
                kind: "tool".into(),
                family: "data".into(),
                platform: "windows,macos,linux".into(),
                ..Default::default()
            },
            must_include: &["go-cli", "rust-std-cli"],
            must_exclude: &[
                "rust-cpal",
                "rust-egui-eframe",
                "gfortran-arrays",
                "blood-cli",
            ],
        },
        MatrixCase {
            name: "audio app keeps audio-input routes and excludes forms-only stacks",
            filter: Filter {
                kind: "app".into(),
                family: "audio".into(),
                ..Default::default()
            },
            must_include: &["rust-cpal", "android-oboe"],
            must_exclude: &["python-tk", "go-fyne", "rust-std-cli"],
        },
        MatrixCase {
            name: "firmware device excludes web and managed cloud routes",
            filter: Filter {
                kind: "firmware".into(),
                family: "device".into(),
                ..Default::default()
            },
            must_include: &["rust-rp2040-hal", "rust-embassy-rp", "rust-esp-hal"],
            must_exclude: &["web-offline", "aws-lambda", "go-cli", "rust-yew-trunk"],
        },
        MatrixCase {
            name: "mobile utility excludes shared-core native libraries",
            filter: Filter {
                kind: "app".into(),
                family: "utility".into(),
                platform: "android".into(),
                ..Default::default()
            },
            must_include: &["android-compose-adaptive", "flutter-dart", "rust-slint"],
            must_exclude: &["rust-android-ndk", "rust-apple-staticlib", "wearos-compose"],
        },
        MatrixCase {
            name: "web game excludes godot csharp and desktop-only stacks",
            filter: Filter {
                kind: "game".into(),
                family: "arcade".into(),
                platform: "web".into(),
                ..Default::default()
            },
            must_include: &["phaser", "pixijs", "godot-4-gdscript"],
            must_exclude: &["godot-4-csharp", "renpy", "babylonjs", "pygame"],
        },
        MatrixCase {
            name: "explicit blood tool request admits blood-cli only on compatible place",
            filter: Filter {
                kind: "tool".into(),
                family: "data".into(),
                language: "blood".into(),
                platform: "linux".into(),
                ..Default::default()
            },
            must_include: &["blood-cli"],
            must_exclude: &["rust-std-cli", "go-cli"],
        },
    ];

    for case in cases {
        let listed: BTreeSet<&str> = routes()
            .iter()
            .filter(|r| case.filter.lists(r))
            .map(|r| r.id.as_str())
            .collect();
        let advice = evaluate_routes(&case.filter, &Priority::DEFAULT).unwrap();
        assert_eq!(advice.status, "ok", "{}", case.name);
        for expected in case.must_include {
            assert!(
                listed.contains(expected),
                "{}: false negative, missing {expected}",
                case.name
            );
        }
        for &forbidden in case.must_exclude {
            assert!(
                !listed.contains(forbidden),
                "{}: false positive, unexpectedly included {forbidden}",
                case.name
            );
            assert_ne!(
                advice.recommended.as_ref().map(|r| r.route_id.as_str()),
                Some(forbidden),
                "{}: forbidden route {forbidden} was recommended",
                case.name
            );
            assert!(
                !advice.alternatives.iter().any(|r| r.route_id == forbidden),
                "{}: forbidden route {forbidden} appeared in alternatives",
                case.name
            );
        }
    }
}

#[test]
fn seven_quality_attribute_scenarios_and_infeasible_no_fit_cases() {
    // 1. Tiny offline cross-platform terminal tool
    let cli_tool = evaluate_routes(
        &Filter {
            kind: "tool".into(),
            family: "data".into(),
            platform: "windows,macos,linux".into(),
            ..Default::default()
        },
        &Priority::parse_list("minimal-setup,offline,footprint,evidence").unwrap(),
    )
    .unwrap();
    assert_eq!(cli_tool.version, ROUTE_FIT_VERSION);
    assert_eq!(cli_tool.status, "ok");
    let rec = cli_tool.recommended.as_ref().unwrap();
    assert!(
        matches!(rec.route_id.as_str(), "go-cli" | "rust-std-cli"),
        "unexpected CLI recommendation: {}",
        rec.route_id
    );
    assert!(
        cli_tool
            .alternatives
            .iter()
            .any(|a| a.route_id == "rust-std-cli" || a.route_id == "go-cli")
    );
    assert!(!cli_tool.tradeoffs.is_empty());
    assert!(
        cli_tool
            .exclusions
            .iter()
            .any(|g| g.reason == "opt_in_experimental_blood")
    );

    // 2. Accessible native utility (never claims verified assistive-tech compliance)
    let accessible = evaluate_routes(
        &Filter {
            kind: "app".into(),
            family: "utility".into(),
            platform: "windows,macos,linux".into(),
            ..Default::default()
        },
        &Priority::parse_list("accessibility,reach,evidence").unwrap(),
    )
    .unwrap();
    assert_eq!(accessible.status, "ok");
    let acc_rec = accessible.recommended.as_ref().unwrap();
    assert_ne!(acc_rec.route_id, "rust-egui-eframe");
    let acc_signal = acc_rec
        .assessments
        .iter()
        .find(|a| a.priority == Priority::Accessibility)
        .unwrap();
    assert_eq!(acc_signal.signal, FitSignal::Partial);
    assert!(
        acc_rec
            .unresolved
            .iter()
            .any(|u| u.to_ascii_lowercase().contains("assistive"))
    );

    // 3. Mobile touch app
    let mobile = evaluate_routes(
        &Filter {
            kind: "app".into(),
            family: "utility".into(),
            platform: "ios,android".into(),
            ..Default::default()
        },
        &Priority::parse_list("reach,accessibility,evidence").unwrap(),
    )
    .unwrap();
    assert_eq!(mobile.status, "ok");
    let mob_rec = mobile.recommended.as_ref().unwrap();
    assert!(mob_rec.targets.contains(&"ios".to_string()));
    assert!(mob_rec.targets.contains(&"android".to_string()));
    assert!(
        mobile
            .exclusions
            .iter()
            .any(|g| g.reason == "shared_core_component_only")
    );

    // 4. Browser game
    let browser = evaluate_routes(
        &Filter {
            kind: "game".into(),
            family: "arcade".into(),
            platform: "web".into(),
            ..Default::default()
        },
        &Priority::parse_list("minimal-setup,evidence").unwrap(),
    )
    .unwrap();
    assert_eq!(browser.status, "ok");
    let web_rec = browser.recommended.as_ref().unwrap();
    assert_eq!(web_rec.evidence.status, EvidenceStatus::Ran);
    assert!(matches!(web_rec.route_id.as_str(), "phaser" | "pixijs"));

    // 5. Low-memory retro game (creative constraint)
    let retro = evaluate_routes(
        &Filter {
            kind: "game".into(),
            family: "grid".into(),
            platform: "c64".into(),
            era: "retro".into(),
            ..Default::default()
        },
        &Priority::parse_list("budget,evidence").unwrap(),
    )
    .unwrap();
    assert_eq!(retro.status, "ok");
    let c64 = retro.recommended.as_ref().unwrap();
    assert_eq!(c64.route_id, "c64-cc65");
    assert!(c64.creative_constraint);
    assert!(c64.creative_note.as_deref().unwrap().contains("retro"));
    assert!(c64.evidence.hardware_tested.is_empty());

    // 6. Numerical simulation (Fortran fixed-form creative constraint)
    let sim = evaluate_routes(
        &Filter {
            kind: "game".into(),
            family: "grid".into(),
            language: "fortran".into(),
            platform: "linux,windows,macos".into(),
            ..Default::default()
        },
        &Priority::parse_list("budget,minimal-setup").unwrap(),
    )
    .unwrap();
    assert_eq!(sim.status, "ok");
    let fortran = sim.recommended.as_ref().unwrap();
    assert!(matches!(
        fortran.route_id.as_str(),
        "fixed-form-fortran" | "gfortran-arrays"
    ));
    assert_eq!(fortran.evidence.status, EvidenceStatus::DocumentedOnly);

    // 7. Microcontroller firmware
    let firmware = evaluate_routes(
        &Filter {
            kind: "firmware".into(),
            family: "device".into(),
            platform: "rp2040".into(),
            ..Default::default()
        },
        &Priority::parse_list("budget,footprint,evidence").unwrap(),
    )
    .unwrap();
    assert_eq!(firmware.status, "ok");
    let fw_rec = firmware.recommended.as_ref().unwrap();
    assert!(matches!(
        fw_rec.route_id.as_str(),
        "rust-rp2040-hal" | "rust-embassy-rp"
    ));
    assert_eq!(fw_rec.evidence.status, EvidenceStatus::BuiltOnly);
    assert!(
        fw_rec
            .unresolved
            .iter()
            .any(|g| g.contains("physical RP2040 hardware"))
    );

    // 8. Explicit exploratory language (Blood)
    let blood = evaluate_routes(
        &Filter {
            kind: "tool".into(),
            family: "data".into(),
            language: "blood".into(),
            platform: "linux".into(),
            ..Default::default()
        },
        &Priority::parse_list("minimal-setup,maintenance,evidence").unwrap(),
    )
    .unwrap();
    assert_eq!(blood.status, "ok");
    let b_rec = blood.recommended.as_ref().unwrap();
    assert_eq!(b_rec.route_id, "blood-cli");
    assert!(b_rec.creative_constraint);
    assert_eq!(
        b_rec
            .assessments
            .iter()
            .find(|a| a.priority == Priority::Maintenance)
            .unwrap()
            .signal,
        FitSignal::Cost
    );
    assert_eq!(
        b_rec
            .assessments
            .iter()
            .find(|a| a.priority == Priority::Evidence)
            .unwrap()
            .signal,
        FitSignal::Unknown
    );

    // 9. Infeasible intersections must produce an explicit no_fit diagnostic
    for infeasible in [
        Filter {
            kind: "game".into(),
            family: "spatial".into(),
            platform: "c64".into(),
            ..Default::default()
        },
        Filter {
            kind: "game".into(),
            language: "csharp".into(),
            platform: "web".into(),
            stack: "godot-4-csharp".into(),
            ..Default::default()
        },
        Filter {
            kind: "firmware".into(),
            runs: "cloud".into(),
            ..Default::default()
        },
        Filter {
            kind: "game".into(),
            family: "spatial".into(),
            language: "blood".into(),
            ..Default::default()
        },
    ] {
        let no_fit = evaluate_routes(&infeasible, &Priority::DEFAULT).unwrap();
        assert_eq!(no_fit.status, "no_fit", "{infeasible:?}");
        assert_eq!(no_fit.feasible_count, 0);
        assert!(no_fit.recommended.is_none());
        assert!(no_fit.alternatives.is_empty());
        assert!(
            no_fit
                .no_fit_reason
                .as_deref()
                .unwrap()
                .contains("No catalog route satisfies all hard constraints")
        );
        assert_eq!(
            no_fit.exclusions.iter().map(|g| g.count).sum::<usize>(),
            no_fit.total_routes
        );
        assert!(no_fit.text().contains("No compatible route found."));
    }
}

#[test]
fn cli_and_mcp_routes_priority_agree_byte_for_byte_and_stay_fast() {
    let start = Instant::now();
    let cli_json = cli(&[
        "routes",
        "--kind",
        "tool",
        "--family",
        "data",
        "--platform",
        "windows,macos,linux",
        "--priority",
        "minimal-setup,offline,evidence",
        "--format",
        "json",
    ])
    .unwrap();
    let elapsed = start.elapsed();
    assert!(
        elapsed.as_millis() < 500,
        "offline route evaluation took {}ms",
        elapsed.as_millis()
    );
    let parsed: Value = serde_json::from_str(&cli_json).unwrap();
    assert_eq!(parsed["status"], "ok");
    assert_eq!(parsed["version"], ROUTE_FIT_VERSION);

    // Repeat call produces identical digest and JSON.
    let repeat = cli(&[
        "routes",
        "--kind",
        "tool",
        "--family",
        "data",
        "--platform",
        "windows,macos,linux",
        "--priority",
        "minimal-setup,offline,evidence",
        "--format",
        "json",
    ])
    .unwrap();
    assert_eq!(cli_json, repeat);

    // Readable text output contains evidence, trade-offs, exclusions and digest.
    let text = cli(&[
        "routes",
        "--kind",
        "tool",
        "--family",
        "data",
        "--platform",
        "windows,macos,linux",
        "--priority",
        "minimal-setup,offline,evidence",
    ])
    .unwrap();
    for needle in [
        "Offline route decision support (route-fit-1)",
        "Recommended:",
        "Evidence:",
        "Alternatives:",
        "Hard exclusions:",
        "Digest:",
    ] {
        assert!(text.contains(needle), "missing {needle} in:\n{text}");
    }

    // Invalid priority fails clearly.
    let err = cli(&["routes", "--priority", "magic-best-language"]).unwrap_err();
    assert!(err.contains("Unknown priority magic-best-language"));

    // Read-only MCP ideate_routes returns exact same structured payload as CLI.
    let init = json!({
        "jsonrpc":"2.0",
        "id":1,
        "method":"initialize",
        "params":{"protocolVersion":"2025-11-25","clientInfo":{"name":"test","version":"1"},"capabilities":{}}
    });
    let ready = json!({"jsonrpc":"2.0","method":"notifications/initialized"});
    let req_ok = json!({
        "jsonrpc":"2.0",
        "id":2,
        "method":"tools/call",
        "params":{
            "name":"ideate_routes",
            "arguments":{
                "kind":"tool",
                "family":"data",
                "platform":"windows,macos,linux",
                "priority":"minimal-setup,offline,evidence"
            }
        }
    });
    let req_no_fit = json!({
        "jsonrpc":"2.0",
        "id":3,
        "method":"tools/call",
        "params":{
            "name":"ideate_routes",
            "arguments":{
                "kind":"firmware",
                "runs":"cloud",
                "priority":"auto"
            }
        }
    });
    let frames = format!("{init}\n{ready}\n{req_ok}\n{req_no_fit}\n");
    let mut child = Command::new(env!("CARGO_BIN_EXE_ideate"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(frames.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let replies: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(replies.len(), 3);
    assert_eq!(replies[1]["result"]["structuredContent"]["data"], parsed);
    assert_eq!(
        replies[2]["result"]["structuredContent"]["data"]["status"],
        "no_fit"
    );
}

#[test]
fn handoff_explains_evidence_gaps_and_alternative_tradeoffs() {
    let card = Deck::new(
        Filter {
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
    let note = handoff::handoff(&card, None, false);
    assert!(note.contains("Candidate evidence ("), "{note}");
    assert!(note.contains("route-evidence-1"), "{note}");
    assert!(
        note.contains("Recorded evidence (route-evidence-1):"),
        "{note}"
    );
    assert!(note.contains("Trade-offs vs "), "{note}");
    assert!(note.contains("gains ("), "{note}");
    assert!(note.contains("sacrifices ("), "{note}");

    // Compare two routes directly to verify symmetric, non-empty gains/sacrifices.
    let all = routes();
    let go_cli = all.iter().find(|r| r.id == "go-cli").unwrap();
    let rust_cli = all.iter().find(|r| r.id == "rust-std-cli").unwrap();
    let diff = compare_routes(
        go_cli,
        rust_cli,
        &["windows", "macos", "linux"],
        &Priority::ALL,
    );
    assert_eq!(diff.route_id, "rust-std-cli");
    assert!(!diff.gains.is_empty());
    assert!(
        diff.sacrifices
            .iter()
            .any(|s| s.contains("Lower recorded evidence"))
    );
    let reverse = compare_routes(
        rust_cli,
        go_cli,
        &["windows", "macos", "linux"],
        &Priority::ALL,
    );
    assert!(
        reverse
            .gains
            .iter()
            .any(|g| g.contains("Stronger recorded evidence"))
    );
}

#[test]
fn all_priorities_and_evidence_tiers_exercise_every_branch() {
    assert_eq!(Priority::parse_list("").unwrap(), Priority::DEFAULT);
    assert_eq!(Priority::parse_list("balanced").unwrap(), Priority::DEFAULT);
    assert_eq!(
        Priority::parse_list("offline,offline,footprint").unwrap(),
        vec![Priority::Offline, Priority::Footprint]
    );

    // Evaluate every route under all 8 priorities across diverse filter shapes so every
    // evidence tier (ran, built_only, linked_only, checked_only, documented_only),
    // creative constraint (retro, fantasy-console, experimental) and priority signal runs.
    let probes = [
        Filter {
            stack: "unity-console".into(),
            ..Default::default()
        },
        Filter {
            stack: "rust-android-ndk".into(),
            ..Default::default()
        },
        Filter {
            stack: "nes-cc65".into(),
            ..Default::default()
        },
        Filter {
            stack: "pico-8".into(),
            ..Default::default()
        },
        Filter {
            stack: "aws-lambda".into(),
            ..Default::default()
        },
        Filter {
            stack: "unreal-5".into(),
            ..Default::default()
        },
        Filter {
            stack: "rust-egui-eframe".into(),
            ..Default::default()
        },
        Filter {
            stack: "go-http".into(),
            platform: "linux".into(),
            ..Default::default()
        },
        Filter {
            kind: "service".into(),
            ..Default::default()
        },
        Filter {
            kind: "game".into(),
            platform: "windows,macos,linux".into(),
            language: "rust".into(),
            ..Default::default()
        },
    ];
    for filter in probes {
        let advice = evaluate_routes(&filter, &Priority::ALL).unwrap();
        assert_eq!(advice.status, "ok", "{filter:?}");
        let text = advice.text();
        assert!(text.contains("Recommended:"), "{text}");
    }

    // Empty priority slice falls back to Priority::DEFAULT cleanly.
    let fallback = evaluate_routes(
        &Filter {
            kind: "tool".into(),
            family: "data".into(),
            ..Default::default()
        },
        &[],
    )
    .unwrap();
    assert_eq!(fallback.priorities, Priority::DEFAULT);
}
