mod support;
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    process::{Command, Output, Stdio},
};
use support::Sandbox;

fn pipe(cmd: &mut Command, input: &str) -> Output {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn machine_intersections_match_over_cli_and_mcp() {
    let root = Sandbox::new("target-contract");
    let cli = || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ideate"));
        cmd.current_dir(&root.0)
            .env("IDEATE_HOME", root.0.join("empty"));
        cmd
    };
    // Fixed expectations independent of the route catalog. Alternate good and
    // impossible requests on one transport so a failure cannot poison the next deal.
    let cases = [
        ("retro", "c64", "c", "character-grid", Some("c64-cc65")),
        ("retro", "c64", "c", "quickdraw", None),
        ("retro", "amiga", "c", "planar-graphics", Some("amiga-ace")),
        ("retro", "amiga", "c", "fixed-form", None),
        (
            "retro",
            "classic-mac",
            "cpp",
            "monochrome",
            Some("classic-mac-retro68"),
        ),
        ("retro", "classic-mac", "c", "planar-graphics", None),
        (
            "retro",
            "linux",
            "fortran",
            "fixed-form",
            Some("fixed-form-fortran"),
        ),
        ("modern", "linux", "fortran", "fixed-form", None),
        (
            "retro",
            "windows",
            "fortran",
            "numeric-arrays",
            Some("fixed-form-fortran"),
        ),
        ("retro", "c64", "fortran", "fixed-form", None),
        (
            "retro",
            "macos",
            "fortran",
            "fixed-form",
            Some("fixed-form-fortran"),
        ),
        ("modern", "c64", "c", "character-grid", None),
        (
            "modern",
            "linux",
            "csharp",
            "dotnet,scene-editor",
            Some("godot-4-csharp"),
        ),
        ("retro", "c64", "c", "3d", None),
        ("modern", "android", "rust", "ecs", Some("rust-bevy")),
        ("retro", "android", "rust", "ecs", None),
        (
            "modern",
            "ios",
            "csharp",
            "scene-editor",
            Some("unity-6-player"),
        ),
        ("retro", "ios", "csharp", "scene-editor", None),
    ];
    let initialize = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-11-25","clientInfo":{"name":"test","version":"1"},"capabilities":{}
    }});
    let ready = json!({"jsonrpc":"2.0","method":"notifications/initialized"});
    let mut frames = format!("{initialize}\n{ready}\n");
    let mut expected = vec![];
    for (i, (era, platform, language, capability, route)) in cases.into_iter().enumerate() {
        let seed = 821 + i;
        let args = json!({"seed":seed,"kind":"game","platform":platform,"era":era,"language":language,"capability":capability});
        let out = cli()
            .args([
                "brief",
                "--format",
                "json",
                "--seed",
                &seed.to_string(),
                "--kind",
                "game",
                "--platform",
                platform,
                "--era",
                era,
                "--language",
                language,
                "--capability",
                capability,
            ])
            .output()
            .unwrap();
        if let Some(route) = route {
            assert!(
                out.status.success(),
                "{args} {}",
                String::from_utf8_lossy(&out.stderr)
            );
            let card: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(card["route"]["id"], route);
            assert_eq!(card["platform"], platform);
            assert_eq!(card["language"], language);
            for feature in capability.split(',') {
                assert!(
                    card["route"]["capabilities"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|c| c == feature)
                );
            }
            serde_json::from_value::<ideate::Card>(card.clone())
                .unwrap()
                .validate()
                .unwrap();
            expected.push(Some(card));
        } else {
            assert_eq!(out.status.code(), Some(3), "{args}");
            assert!(out.stdout.is_empty());
            expected.push(None);
        }
        frames.push_str(&json!({"jsonrpc":"2.0","id":i+2,"method":"tools/call","params":{"name":"ideate_brief","arguments":args}}).to_string());
        frames.push('\n');
    }
    let out = pipe(cli().arg("mcp"), &frames);
    assert!(out.status.success());
    let replies: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(replies.len(), cases.len() + 1);
    for (i, card) in expected.into_iter().enumerate() {
        let reply = &replies[i + 1];
        assert_eq!(reply["id"], i + 2);
        let result = &reply["result"];
        if let Some(card) = card {
            assert_eq!(result["structuredContent"]["data"], card);
        } else {
            assert_eq!(result["isError"], true);
            assert!(
                result["content"][0]["text"]
                    .as_str()
                    .unwrap()
                    .starts_with("No documented")
            );
            assert!(result.get("structuredContent").is_none());
        }
    }
}

#[test]
#[ignore = "requires cc65 with C64 and sim6502 targets"]
fn linked_soup_and_all_keyboard_traces() {
    let root = Sandbox::new("soup");
    let doc = include_str!("../docs/research/legacy.md").replace("\r\n", "\n");
    let source = doc
        .split_once("```c\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    fs::write(root.0.join("soup.c"), format!("{source}\n")).unwrap();
    for (target, file, extra) in [
        ("sim6502", "test.sim", &["-DTEST"][..]),
        ("sim6502", "play.sim", &[]),
        ("c64", "soup.prg", &["-m", "soup.map"]),
    ] {
        let status = Command::new("cl65")
            .current_dir(&root.0)
            .args(["-t", target, "-O"])
            .args(extra)
            .args(["-o", file, "soup.c"])
            .status()
            .unwrap();
        assert!(status.success());
    }
    let image = fs::read(root.0.join("soup.prg")).unwrap();
    assert!(image.starts_with(&[1, 8]) && image.len() <= 4096);
    let map = fs::read_to_string(root.0.join("soup.map")).unwrap();
    let bss = map
        .lines()
        .find(|s| s.starts_with("BSS "))
        .unwrap()
        .split_whitespace()
        .nth(3)
        .unwrap();
    let bss = usize::from_str_radix(bss, 16).unwrap();
    assert!((52..=128).contains(&bss));
    let simulate = |file: &str, input: &str| {
        pipe(
            Command::new("sim65")
                .current_dir(&root.0)
                .args(["-x", "200000", file]),
            input,
        )
    };
    let traces = simulate("test.sim", "");
    assert!(traces.status.success());
    assert!(
        String::from_utf8_lossy(&traces.stdout)
            .contains("PASS: dry and wet traces, volume conserved")
    );
    let mut histogram = [0; 4];
    for n in 0..125 {
        let rows = [n / 25 + 1, n / 5 % 5 + 1, n % 5 + 1];
        let input = format!("x06\n{}\n{}\n{}\n", rows[0], rows[1], rows[2]);
        let play = simulate("play.sim", &input);
        assert!(play.status.success(), "{rows:?}");
        let text = String::from_utf8(play.stdout).unwrap();
        let mut reports = text
            .lines()
            .filter(|line| line.starts_with("SOUP ABSORBED"));
        let mut hits = 0;
        for row in rows {
            hits += usize::from(row == 3);
            assert_eq!(
                reports.next().unwrap(),
                format!("SOUP ABSORBED: {hits} OF 3")
            );
        }
        assert_eq!(reports.next(), None);
        assert_eq!(
            text.lines().last(),
            Some(if hits == 3 {
                "DRY CRITIC"
            } else {
                "WET CRITIC"
            })
        );
        histogram[hits] += 1;
    }
    assert_eq!(histogram, [64, 48, 12, 1]);
    for input in ["", "x06", "3\n3\n"] {
        let play = simulate("play.sim", input);
        assert_eq!(play.status.code(), Some(4));
        assert!(!String::from_utf8_lossy(&play.stdout).contains("DRY CRITIC"));
    }
    println!(
        "PRG {} bytes, BSS {bss} bytes, catches {histogram:?}",
        image.len()
    );
}
