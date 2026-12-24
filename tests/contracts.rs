use ideate::{Card, Deck, Filter, Session, dispatch, routes};
use serde_json::Value;
use std::{collections::BTreeSet, fs, path::PathBuf, process::Command};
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
        card.markdown().lines().nth(2),
        Some("Twisted · App · iOS · Swift")
    );
}

struct Sandbox(PathBuf);
impl Sandbox {
    fn new(id: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "ideate-{}-{}-{id}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
fn cli(s: &str) -> Result<String, String> {
    dispatch(&s.split_whitespace().map(String::from).collect::<Vec<_>>())
}
fn data(s: &str) -> Value {
    serde_json::from_str(&cli(s).unwrap()).unwrap()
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
fn ten_thousand_filtered_rolls() {
    for seed in 0..10000 {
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
    assert!(stale.decide(true).is_err());
    assert!(stale.saved.is_empty());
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
    fs::write(dir.0.join("collection.json"), "{").unwrap();
    assert!(Session::load(&dir.0).is_err());
}
#[test]
fn cli_formats_and_new_repository() {
    assert!(cli("help").unwrap().contains("review"));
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
            .contains("First build")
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

#[test]
fn stable_receipts_on_every_host() {
    use sha2::{Digest, Sha256};
    for (args, expected) in [
        (
            "--seed 731 --index 400",
            "a03f5ea3c6238ca9e005832bda477a0497d19b2732ba79b49692e0c6ee4e3494",
        ),
        (
            "--seed 18 --platform nes --index 1",
            "8c5fcf0cac6b3de78c449d0ad4b04d24e71feee239711fd019c749009bdd2d54",
        ),
        (
            "--seed 30 --platform ios,android --scope complex --prefer arcade --die d20",
            "4547a7fa7581413199d21500381e859cf5547615dc866409e0d99fcb4bcd5257",
        ),
        (
            "--seed 1 --platform amiga --index 87",
            "9cca8ade6f35a82af43b4feb333e522ee07ccc0b6994318bac88b74bf1d79c4c",
        ),
        (
            "--seed 19 --language fortran",
            "20d0f25b3b257d11bf50b4a332f44035e4e24d00dee01ce9e7f506037136088a",
        ),
        (
            "--seed 91 --platform switch",
            "81aebf87b91c7ad74016aa29bfcc9db0d37d34a3bc59e230853daae85ceedaae",
        ),
    ] {
        let card = cli(&format!("brief --format json {args}")).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(card.as_bytes())),
            expected,
            "{args}"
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
