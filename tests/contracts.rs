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
        card.markdown().lines().find(|l| l.contains(" · ")),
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
    for (args, expected) in [
        (
            "--seed 731 --index 400",
            "07f9b1e07e33dd5d790cab78347f78239a94e246dcc2daf2144391fa9d8afc99",
        ),
        (
            "--seed 18 --platform nes --index 1",
            "1ca9eb3955166d4bb7d4b4c6c34a8b993f89070fbc45eabcce214e45847186f3",
        ),
        (
            "--seed 30 --platform ios,android --scope complex --prefer arcade --die d20",
            "a180f8c4541adb56d1f5691959047fc2eb4f4435eeb0c05712070196fd073976",
        ),
        (
            "--seed 1 --platform amiga --index 87",
            "a81349fdcb3be2662ccce25267a8377fa30257e45d614ec5d5b2355a94c1eade",
        ),
        (
            "--seed 19 --language fortran",
            "c66810233639e8ed6d42e0bf11a4fa1a1e43864450bf533e1ab3cb163b5b6220",
        ),
        (
            "--seed 91 --platform switch",
            "c01bc26ce6facf2b427c87c97d528877fe22db568cbd514923a4731322869f7f",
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

/// A shelf of 420 ideas, each from its own deck, once took seconds to open.
#[test]
fn a_full_collection_opens_quickly_and_one_bad_card_is_still_found() {
    let dir = Sandbox::new("full");
    let mut cards = Vec::new();
    for seed in 0..60 {
        let deck = Deck::new(Filter::default(), seed).unwrap();
        cards.extend((0..7).map(|index| deck.at(index)));
    }
    let file = dir.0.join("likes.json");
    fs::write(&file, serde_json::to_vec(&cards).unwrap()).unwrap();
    let mut session = Session::load(&dir.0).unwrap();
    assert_eq!(session.import_likes(&file).unwrap(), 420);
    let start = std::time::Instant::now();
    let session = Session::load(&dir.0).unwrap();
    let took = start.elapsed();
    assert_eq!(session.saved.len(), 420);
    // Checking a card alone deals its whole deck again. Seven cards share each deck here, so
    // opening them together has to beat that on any computer, however slow or busy it is.
    let start = std::time::Instant::now();
    for card in cards.iter().step_by(7) {
        card.validate().unwrap();
    }
    let alone = start.elapsed() * 7;
    assert!(took * 3 < alone, "{took:?} together, {alone:?} one by one");
    cards[300].title.push('!');
    cards[417].title.push('!');
    let (place, _) = ideate::check_all(&cards).unwrap_err();
    assert_eq!(place, 300);
}
