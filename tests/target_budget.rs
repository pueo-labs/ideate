mod support;
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    process::{Command, Output, Stdio},
};
use support::Sandbox;

fn pipe(cmd: &mut Command, input: &str) -> Output {
    pipe_bytes(cmd, input.as_bytes())
}

fn pipe_bytes(cmd: &mut Command, input: &[u8]) -> Output {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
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
        ("retro", "pet", "c", "character-grid", Some("pet-cc65")),
        ("retro", "plus4", "c", "character-grid", Some("plus4-cc65")),
        ("retro", "pet", "go", "cli", None),
        ("modern", "windows,linux", "go", "cli", Some("go-cli")),
        ("modern", "windows,pet", "go", "cli", None),
    ];
    let initialize = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-11-25","clientInfo":{"name":"test","version":"1"},"capabilities":{}
    }});
    let ready = json!({"jsonrpc":"2.0","method":"notifications/initialized"});
    let mut frames = format!("{initialize}\n{ready}\n");
    let mut expected = vec![];
    for (i, &(era, platform, language, capability, route)) in cases.iter().enumerate() {
        let kind = if capability == "cli" { "tool" } else { "game" };
        let seed = 821 + i;
        let args = json!({"seed":seed,"kind":kind,"platform":platform,"era":era,"language":language,"capability":capability});
        let out = cli()
            .args([
                "brief",
                "--format",
                "json",
                "--seed",
                &seed.to_string(),
                "--kind",
                kind,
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
            let selected = serde_json::from_value::<ideate::Card>(card.clone()).unwrap();
            selected.validate().unwrap();
            let notes = json!({"parent":selected.id,"asked":"A fictional club project.","text":"Club workshop."});
            for text in [
                selected.markdown(),
                ideate::fidelity::brief(&selected, Some(&notes)),
                ideate::handoff::handoff(&selected, Some(&notes), false),
            ] {
                assert!(text.contains(&ideate::display_name(platform)), "{text}");
                assert!(text.contains("catalog match"));
                assert_eq!(text.matches(&selected.route.test).count(), 1, "{text}");
                for item in selected
                    .route
                    .limits
                    .iter()
                    .chain(&selected.route.requires)
                    .chain(&selected.route.sources)
                {
                    assert!(text.contains(item), "missing {item} in {text}");
                }
            }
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

fn write_soup(root: &Sandbox) {
    let doc = include_str!("../docs/research/legacy.md").replace("\r\n", "\n");
    let source = doc
        .split_once("```c\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    fs::write(root.0.join("soup.c"), format!("{source}\n")).unwrap();
}

#[test]
#[ignore = "requires cc65 with C64 and sim6502 targets"]
fn linked_soup_and_all_keyboard_traces() {
    let root = Sandbox::new("soup");
    write_soup(&root);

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

#[test]
#[ignore = "requires cc65 with PET and Plus/4 targets"]
fn pet_and_plus4_link_boundaries() {
    let root = Sandbox::new("commodore");
    write_soup(&root);
    let link = |compiler: &str, target: &str, source: &str, image: &str| {
        Command::new(compiler)
            .current_dir(&root.0)
            .args(["-t", target, "-O", "-o", image, source])
            .output()
    };
    let missing = root.0.join("absent-cl65");
    let err = link(missing.to_str().unwrap(), "pet", "soup.c", "missing.prg").unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
    assert!(!root.0.join("missing.prg").exists());
    // Stock cc65 linker configurations, little-endian PRG load addresses.
    let fits = |image: &[u8], address: u16| {
        image.len() > 2 && image.len() <= 4096 && image.starts_with(&address.to_le_bytes())
    };
    for (target, address, wrong) in [("pet", 0x0401, 0x1001), ("plus4", 0x1001, 0x0401)] {
        let file = format!("{target}.prg");
        let output = link("cl65", target, "soup.c", &file).unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let image = fs::read(root.0.join(file)).unwrap();
        println!("{target}: {} bytes, load {address:#06x}", image.len());
        assert!(fits(&image, address));
        assert!(!fits(&image, wrong));
        let mut over = image;
        over.resize(4097, 0);
        assert!(!fits(&over, address));
    }
    // The very same BSS allocation fits Plus/4 MAIN and overruns PET RAM.
    fs::write(
        root.0.join("large.c"),
        "volatile unsigned char pool[30000];\nint main(void) { return pool[0]; }\n",
    )
    .unwrap();
    assert!(
        link("cl65", "plus4", "large.c", "large.prg")
            .unwrap()
            .status
            .success()
    );
    let rejected = link("cl65", "pet", "large.c", "overflow.prg").unwrap();
    let reason = String::from_utf8_lossy(&rejected.stderr);
    assert!(
        !rejected.status.success() && reason.contains("overflow") && reason.contains("BSS"),
        "{reason}"
    );
    assert!(!root.0.join("overflow.prg").exists());
}

#[test]
#[ignore = "requires Go on Windows x86_64"]
fn go_cli_native_streams_and_linux_cross_build() {
    let root = Sandbox::new("go-cli");
    fs::write(
        root.0.join("count.go"),
        r#"package main
import ("fmt"; "io"; "os"; "unicode/utf8")
func main() {
    data, err := io.ReadAll(os.Stdin)
    if err != nil || !utf8.Valid(data) {
        fmt.Fprintln(os.Stderr, "invalid input")
        os.Exit(2)
    }
    fmt.Println(utf8.RuneCount(data))
}
"#,
    )
    .unwrap();
    for (os, file) in [("windows", "count.exe"), ("linux", "count.elf")] {
        let status = Command::new("go")
            .current_dir(&root.0)
            .env("GOTOOLCHAIN", "local")
            .env("GOPROXY", "off")
            .env("GOWORK", "off")
            .env("CGO_ENABLED", "0")
            .env("GOOS", os)
            .env("GOARCH", "amd64")
            .args(["build", "-p=1", "-trimpath", "-o", file, "count.go"])
            .status()
            .unwrap();
        assert!(status.success());
        let path = root.0.join(file);
        let bytes = fs::read(&path).unwrap();
        println!("{os}/amd64: {} bytes", bytes.len());
        let mut run = if os == "linux" {
            assert!(bytes.starts_with(b"\x7fELF\x02\x01"));
            assert_eq!(&bytes[18..20], &[62, 0]);
            let Some(distro) = std::env::var_os("IDEATE_TEST_WSL") else {
                println!(
                    "Linux build only. Set IDEATE_TEST_WSL to an installed distribution to run it."
                );
                continue;
            };
            // Keep WSL's working directory outside the disposable fixture.
            let translated = Command::new("wsl.exe")
                .arg("-d")
                .arg(&distro)
                .args(["--exec", "wslpath", "-u"])
                .arg(&path)
                .output()
                .unwrap();
            assert!(translated.status.success());
            let mut wsl = Command::new("wsl.exe");
            wsl.arg("-d")
                .arg(distro)
                .arg("--exec")
                .arg(String::from_utf8(translated.stdout).unwrap().trim());
            wsl
        } else {
            assert!(bytes.starts_with(b"MZ"));
            let pe = u32::from_le_bytes(bytes[60..64].try_into().unwrap()) as usize;
            assert_eq!(&bytes[pe..pe + 6], b"PE\0\0\x64\x86");
            Command::new(&path)
        };
        for (input, code, stdout, stderr) in [
            ("caf\u{e9}\n".as_bytes(), 0, "5\n", ""),
            (b"", 0, "0\n", ""),
            (b"\xff", 2, "", "invalid input\n"),
        ] {
            let out = pipe_bytes(&mut run, input);
            assert_eq!(out.status.code(), Some(code));
            assert_eq!(out.stdout, stdout.as_bytes());
            assert_eq!(out.stderr, stderr.as_bytes());
        }
        println!("{os}: 3 stream cases passed");
    }
}
