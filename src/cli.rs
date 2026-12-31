use crate::{
    Card, Deck, Filter, Session, routes,
    session::seed_now,
    team::{self, Character, Roster},
};
use serde_json::json;
use std::{collections::BTreeMap, path::Path};
const HELP:&str="ideate roll | ingredients | review | projects | routes | hunt | pitch | brief | collection | validate | init | mcp
roll --pair running,gators [filters] | ingredients lists available IDs. Use --format markdown for workshop notes.
brief --lab auto|ID,ID [filters] | pitch --view lab | handoff --idea CARD.json --lab auto
batch --path DIR --seed N --count 1000 --top 12    --era mixed|modern|retro --family grid
curate --path DIR --model NAME:TAG --max-new 0 inspects saved reviews offline. A positive cap limits fresh text workshops.\ncurate --path DIR --take 3 [--model NAME:TAG] [--images N] [--locale TAG] works up every finalist and ranks them. Run it again to go on
With local-ai: assist --idea CARD.json [--model NAME:TAG] [--port N] [--locale TAG] [--research docs] [--writer ID] or preview --idea CARD.json --output NEW.png [--scene TEXT | --notes RESULT.json]
--kind game|app|tool|service|firmware --topic puzzle|story|productivity|money|... --runs local|cloud --platform ios,android --language rust,swift\nroutes [filters] --priority auto|minimal-setup,reach,budget,accessibility,maintenance,offline,footprint,evidence compares feasible stacks and evidence gaps offline\nExperimental Blood terminal route: routes --language blood; roll --language blood --kind tool --runs local
--scope quick|complex --die d6|d20 --prefer FAMILY --favorites LIST --exclude LIST --tone grounded|twisted|wild --stack ID --capability TAG --start language|platform|stack|name|constraint
--seed N --index N --count 1..100 --format text|markdown|json|jsonl
audit [filters] --seed N --count 200 checks for repeats and broken sentences
pitch --idea CARD.json [--notes RESULT.json] [--view pitch|details|team|questions|rounds] [--format tui|text|markdown|json] or pitch --seed N --index N\nhunt --max-attempts N [--path HUNT.json keeps your place]   brief --idea CARD.json [--notes RESULT.json] or brief --seed N --index N [--notes RESULT.json]   validate --idea CARD.json   handoff --idea CARD.json [--notes RESULT.json] writes a request for further ideation   init --idea CARD.json --path NEW_DIR [--notes RESULT.json]
team lists the characters and who is on your team. --pick a,b,c,d, --pick \"game night\" or --pick all changes it. assist and curate take --team too
character --name NAME --from ID --path NEW.json starts one of your own. --check FILE [--output NEW.png] looks it over, --add FILE moves it in
assist --asking \"YOUR IDEA\" workshops your own idea    talk --idea CARD.json --notes RESULT.json --say TEXT asks for a change
annotate --idea CARD.json --notes NOTES.json --author NAME [--locale TAG] adds checked notes to a card
feedback --format json | collection [--outcome all|to-try|interested|laughed|untried|stalled|worked] --format markdown | export --path NEW.json | import --path LIKES.json\nreview opens an interactive local session";
/// The same JSON in plain ASCII. Windows PowerShell reads what a program prints with an old code
/// page and turns "×" into "├ù", after which a saved card no longer matches its receipt. Text
/// that is not JSON comes back as it was.
pub fn ascii_json(text: &str) -> String {
    let is_json = |line: &str| serde_json::from_str::<serde::de::IgnoredAny>(line).is_ok();
    if text.is_ascii() || !text.lines().all(is_json) {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len() + 64);
    for c in text.chars() {
        if c.is_ascii() {
            out.push(c);
        } else {
            for unit in c.encode_utf16(&mut [0; 2]) {
                out.push_str(&format!("\\u{unit:04x}"));
            }
        }
    }
    out
}
fn json<T: serde::Serialize>(v: &T) -> Result<String, String> {
    serde_json::to_string(v).map_err(|e| e.to_string())
}
fn render(cards: &[Card], fmt: &str) -> Result<String, String> {
    match fmt {
        "json" => json(&cards),
        "jsonl" => cards
            .iter()
            .map(json)
            .collect::<Result<Vec<_>, _>>()
            .map(|v| v.join("\n")),
        _ => Ok(cards
            .iter()
            .map(Card::markdown)
            .collect::<Vec<_>>()
            .join("\n")),
    }
}
/// Fill in whichever of the port and the model was left out. Without a port this may start a
/// server, which [`Quit`] ends.
#[cfg(feature = "local-ai")]
fn find_model(port: &str, model: &str) -> Result<(u16, String), String> {
    if port.is_empty() {
        let link = crate::connect::connect(model, true).map_err(|e| e.to_string())?;
        if !model.is_empty() && link.model != model {
            return Err(format!(
                "{model} is not on this computer. `ideate models` lists what is."
            ));
        }
        return Ok((link.port, link.model));
    }
    let port = port.parse().map_err(|_| "Invalid port")?;
    let models = crate::local::detect(port);
    if !model.is_empty() {
        return Ok((port, model.into()));
    }
    crate::connect::choose(&models)
        .map(|model| (port, model))
        .ok_or_else(|| crate::connect::Trouble::NoModels { port }.to_string())
}
/// The team for one job: the one that was named, or the one that was picked before.
#[cfg(feature = "local-ai")]
fn seated(ids: &str) -> Result<Vec<Character>, String> {
    let roster = Roster::open(&crate::home()?);
    if ids.is_empty() {
        Ok(roster.team())
    } else {
        roster.pick(party(ids).as_deref().unwrap_or(ids))
    }
}
/// The members of a ready-made team, by its name.
fn party(name: &str) -> Option<String> {
    let found = team::PARTIES
        .iter()
        .find(|(n, ..)| n.eq_ignore_ascii_case(name.trim()));
    found.map(|(.., ids)| ids.join(","))
}
fn team(pick: &str, fmt: &str) -> Result<String, String> {
    let roster = Roster::open(&crate::home()?);
    let team = if pick.is_empty() {
        roster.team()
    } else {
        let team = roster.pick(party(pick).as_deref().unwrap_or(pick))?;
        roster.remember(&team)?;
        team
    };
    let seated = |id: &str| team.iter().any(|c| c.id == id);
    if matches!(fmt, "json" | "jsonl") {
        // Drawings are long and nobody asking for a list wants to read them.
        let bare = |c: &Character| Character {
            art: None,
            ..c.clone()
        };
        let characters: Vec<_> = roster.characters.iter().map(bare).collect();
        return json(&json!({
            "team": team.iter().map(bare).collect::<Vec<_>>(),
            "characters": characters,
            "direction":team::direction(&team),
            "questions":team::blind_spot(&team),
            "strengths":team::Strength::ALL.into_iter().zip(team::balance(&team)).map(|((_,name,_),count)|(name,count)).collect::<BTreeMap<_,_>>(),
            "parties": team::PARTIES.map(|(name, line, ids)| json!({"name":name,"line":line,"team":ids})),
            "problems": roster.problems.iter()
                .map(|(path, why)| json!({"file":path,"why":why})).collect::<Vec<_>>(),
        }));
    }
    let mut out = format!("{}\n", team::direction(&team));
    let gap = team::blind_spot(&team);
    if !gap.is_empty() {
        out.push_str(&format!("Check this too. {gap}\n"));
    }
    out.push_str("Your team is marked with *\n");
    for c in &roster.characters {
        let mark = if seated(&c.id) { '*' } else { ' ' };
        out.push_str(&format!(
            "{mark} {:<10} {:<14} {:<12} {}\n",
            c.id, c.name, c.role, c.focus
        ));
    }
    out.push_str("\nReady-made teams\n");
    out.push_str("  all: Every built-in writer pitches, four reach the table\n");
    for (name, line, ids) in team::PARTIES {
        out.push_str(&format!("  {name}: {line} ({})\n", ids.join(", ")));
    }
    for (path, why) in &roster.problems {
        out.push_str(&format!(
            "\nCould not use {}\n{}\n",
            path.display(),
            why.join("\n")
        ));
    }
    Ok(out.trim_end().into())
}
fn character(opts: &BTreeMap<&str, &str>) -> Result<String, String> {
    let get = |k: &str| opts.get(k).copied().unwrap_or_default();
    let jobs = ["name", "check", "add"].map(|k| usize::from(opts.contains_key(k)));
    if jobs.iter().sum::<usize>() != 1 {
        return Err("Use one of --name NAME, --check FILE or --add FILE".into());
    }
    if opts.contains_key("name") {
        if get("path").is_empty() {
            return Err("Supply --path NEW.json".into());
        }
        let from = if get("from").is_empty() {
            "bea"
        } else {
            get("from")
        };
        let roster = Roster::open(&crate::home()?);
        let from = roster
            .named(from)
            .ok_or_else(|| format!("Nobody here is called {from}"))?;
        let new = team::starter(get("name"), from)?;
        create(get("path"), team::written(&new).as_bytes())?;
        return Ok(format!(
            "Wrote {}. Change who they are and redraw them, then run ideate character --check {0}",
            get("path")
        ));
    }
    if opts.contains_key("add") {
        let who = team::add(&crate::home()?, Path::new(get("add")))?;
        return Ok(format!(
            "{} moved in. Pick them under Your team, or with ideate team --pick",
            who.name
        ));
    }
    let who = team::read(Path::new(get("check"))).map_err(|bad| bad.join("\n"))?;
    let mut said = format!("{} is ready.", who.name);
    for (key, empty) in [
        ("taste", who.taste.trim().is_empty()),
        ("manner", who.manner.trim().is_empty()),
        ("strengths", who.strengths.is_empty()),
    ] {
        if empty {
            said.push_str(&format!(" They have no {key} yet."));
        }
    }
    if !get("output").is_empty() {
        let art = who
            .art
            .as_ref()
            .ok_or("A sprite sheet is already a picture. Open the PNG instead.")?;
        let puppet = crate::puppet::Puppet::new(art)?;
        let smokes = who.pause == team::Pause::Smoke;
        create(
            get("output"),
            &crate::puppet::contact_sheet(&puppet, smokes),
        )?;
        said.push_str(&format!(" Look at {} to see them move.", get("output")));
    }
    Ok(said)
}
/// Write a new file and never replace one.
fn create(path: &str, data: &[u8]) -> Result<(), String> {
    use std::io::Write;
    std::fs::File::create_new(path)
        .and_then(|mut file| file.write_all(data))
        .map_err(|e| format!("Could not write {path}. {e}"))
}
/// Ends a model server that one command started.
#[cfg(feature = "local-ai")]
struct Quit;
#[cfg(feature = "local-ai")]
impl Drop for Quit {
    fn drop(&mut self) {
        crate::connect::stop();
    }
}
pub fn dispatch(args: &[String]) -> Result<String, String> {
    #[cfg(feature = "local-ai")]
    let _quit = Quit;
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    // Coding agents ask for both of these before anything else.
    if matches!(cmd, "version" | "-V" | "--version") {
        if args
            .get(1..)
            .is_some_and(|tail| tail == ["--format", "json"])
        {
            return json(
                &json!({"program":"ideate","version":env!("CARGO_PKG_VERSION"),
                "capabilities":{"bounded_curate":cfg!(feature="local-ai"),"offline_batch":true,"tui":cfg!(feature="tui")}}),
            );
        }
        return Ok(format!("ideate {}", env!("CARGO_PKG_VERSION")));
    }
    if matches!(cmd, "help" | "-h" | "--help")
        || matches!(args.get(1).map(String::as_str), Some("-h" | "--help"))
    {
        return Ok(HELP.into());
    }
    let mut opts = BTreeMap::new();
    for pair in args[1..].chunks(2) {
        if pair.len() != 2
            || !pair[0].starts_with("--")
            || pair[1].trim().is_empty()
            || pair[1].starts_with("--")
            || opts.insert(&pair[0][2..], pair[1].as_str()).is_some()
        {
            return Err(format!(
                "Expected unique --option value pairs near {}",
                pair[0]
            ));
        }
    }
    for &key in opts.keys() {
        let ok = match key {
            "era" | "kind" | "platform" | "language" | "stack" | "capability" | "family"
            | "runs" => {
                matches!(
                    cmd,
                    "routes" | "roll" | "review" | "hunt" | "brief" | "pitch" | "batch" | "audit"
                )
            }
            "priority" => cmd == "routes",
            "topic" | "scope" | "die" | "favorites" | "exclude" | "prefer" | "seed" | "tone"
            | "start" => {
                matches!(
                    cmd,
                    "roll" | "review" | "hunt" | "brief" | "pitch" | "batch" | "audit"
                )
            }
            "pair" => matches!(cmd, "roll" | "brief" | "pitch"),
            "count" => matches!(cmd, "roll" | "batch" | "audit"),
            "top" => cmd == "batch",
            "take" | "images" | "image-port" | "max-new" => cmd == "curate",
            "index" => matches!(cmd, "roll" | "brief" | "pitch" | "hunt" | "init"),
            "max-attempts" => cmd == "hunt",
            "idea" => matches!(
                cmd,
                "validate"
                    | "brief"
                    | "pitch"
                    | "handoff"
                    | "init"
                    | "assist"
                    | "preview"
                    | "annotate"
                    | "talk"
            ),
            "writer" | "asking" => cmd == "assist",
            "team" => matches!(cmd, "assist" | "curate"),
            "pick" => cmd == "team",
            "name" | "from" | "check" | "add" => cmd == "character",
            "say" => cmd == "talk",
            "research" => cmd == "assist" && opts[key] == "docs",
            "lab" => matches!(cmd, "brief" | "handoff"),
            "view" => cmd == "pitch",
            "outcome" => cmd == "collection",
            "notes" => matches!(
                cmd,
                "pitch" | "preview" | "annotate" | "talk" | "init" | "brief" | "handoff"
            ),
            "author" => cmd == "annotate",
            "model" => matches!(cmd, "assist" | "curate" | "talk"),
            "locale" => matches!(cmd, "assist" | "curate" | "annotate" | "talk"),
            "port" => matches!(cmd, "assist" | "preview" | "curate" | "models" | "talk"),
            "output" => matches!(cmd, "preview" | "character"),
            "scene" => cmd == "preview",
            "path" => matches!(
                cmd,
                "init" | "batch" | "curate" | "import" | "export" | "hunt" | "character"
            ),
            "format" => cmd != "review" && cmd != "init",
            _ => false,
        };
        if !ok {
            return Err(format!("Unsupported option --{key} for {cmd}"));
        }
    }
    let get = |k: &str| opts.get(k).copied().unwrap_or_default();
    let number = |k: &str, default: u64| -> Result<u64, String> {
        opts.get(k).map_or(Ok(default), |s| {
            s.parse().map_err(|_| format!("Invalid --{k}"))
        })
    };
    let fmt = get("format");
    let lab = |card: &Card| -> Result<String, String> {
        if opts.contains_key("notes") {
            return Err(
                "Open the raw card without --notes to explore offline alternatives.".into(),
            );
        }
        let report = card.lab(get("lab"))?;
        if cmd == "handoff" {
            if matches!(fmt, "json" | "jsonl") {
                return Err("Use brief --lab for structured output.".into());
            }
            return Ok(format!(
                "# Offline idea handoff\n\nThese are hypotheses. Compare the directions and their tests before choosing one. No implementation is authorized.\n\n{}",
                report.text()
            ));
        }
        if matches!(fmt, "json" | "jsonl") {
            json(&report)
        } else {
            Ok(report.text())
        }
    };
    if !matches!(fmt, "" | "json" | "jsonl" | "text" | "markdown")
        && !(cmd == "pitch" && fmt == "tui")
    {
        return Err("Unknown format".into());
    }
    if matches!(cmd, "import" | "export") {
        if get("path").is_empty() {
            return Err("Supply --path LIKES.json".into());
        }
        let path = Path::new(get("path"));
        let mut session = Session::open()?;
        if cmd == "import" {
            let count = session.import_likes(path)?;
            return json(&json!({"added": count, "total": session.saved.len()}));
        }
        session.export_likes(path)?;
        return json(&json!({"exported": session.saved.len()}));
    }
    if cmd == "team" {
        return team(get("pick"), fmt);
    }
    if cmd == "character" {
        return character(&opts);
    }
    if cmd == "projects" {
        return render(&crate::projects::list(&crate::home()?)?, fmt);
    }
    if cmd == "feedback" {
        if !matches!(fmt, "" | "json") {
            return Err("Use feedback --format json".into());
        }
        let home = crate::home()?;
        let session = Session::load(&home)?;
        return json(&crate::later::Later::open(&home).report(&session.saved));
    }
    if cmd == "collection" {
        let home = crate::home()?;
        let mut cards = Session::load(&home)?.saved;
        if let Some(key) = opts.get("outcome") {
            let (outcome, _, _) = crate::later::Outcome::OPTIONS
                .into_iter()
                .find(|(_, k, _)| k == key)
                .ok_or("Unknown collection outcome. See ideate help.")?;
            let log = crate::later::Later::open(&home);
            cards.retain(|c| log.matches(&c.id, outcome));
        }
        return render(&cards, fmt);
    }
    if cmd == "models" {
        #[cfg(feature = "local-ai")]
        {
            let tools = crate::local::installed_runtimes();
            let files: Vec<_> = crate::connect::files("")
                .into_iter()
                .flat_map(|(_, files)| files)
                .map(|f| f.model())
                .collect();
            let (port, models) = if opts.contains_key("port") {
                let port = number("port", 0)?.try_into().map_err(err)?;
                (port, crate::local::detect(port))
            } else {
                crate::connect::find().unwrap_or((crate::local::text_port(), vec![]))
            };
            if fmt == "json" {
                return json(&json!({"runtimes":tools,"models":models,"port":port,"files":files}));
            }
            return Ok(format!(
                "Installed tools and files\n{}\n\nModel files that fit this graphics card\n{}\n\nModel server on 127.0.0.1:{port}\n{}",
                tools.join("\n"),
                if files.is_empty() {
                    "None found. Files also need llama.cpp, and IDEATE_MODELS can name their folder.".into()
                } else {
                    files.join("\n")
                },
                if models.is_empty() {
                    "No local model answered. Offline generation is ready. Open Ideate and let the team cook, or start Ollama yourself.".into()
                } else {
                    models.join("\n")
                }
            ));
        }
        #[cfg(not(feature = "local-ai"))]
        return Err("Rebuild with --features local-ai".into());
    }
    if cmd == "ingredients" {
        let list = crate::ingredients();
        return match fmt {
            "json" | "jsonl" => {
                let rows = list
                    .iter()
                    .map(|c| json!({"id":c.id,"name":c.name,"world":c.world,"odd":c.odd}))
                    .collect::<Vec<_>>();
                if fmt == "json" {
                    json(&rows)
                } else {
                    Ok(rows
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("\n"))
                }
            }
            _ => Ok(list
                .iter()
                .map(|c| format!("{} | {} | {}", c.id, c.world, c.name))
                .collect::<Vec<_>>()
                .join("\n")),
        };
    }
    let filter = Filter {
        pair: get("pair").into(),
        family: get("family").into(),
        topic: get("topic").into(),
        runs: get("runs").into(),
        scope: get("scope").into(),
        die: get("die").into(),
        prefer: get("prefer").into(),
        favorites: get("favorites").into(),
        exclude: get("exclude").into(),
        era: get("era").into(),
        kind: get("kind").into(),
        language: get("language").into(),
        platform: get("platform").into(),
        stack: get("stack").into(),
        tone: get("tone").into(),
        start: get("start").into(),
        capability: get("capability").into(),
    };
    filter.check()?;
    if cmd == "routes" {
        if opts.contains_key("priority") {
            let priorities = crate::Priority::parse_list(get("priority"))?;
            let advice = crate::evaluate_routes(&filter, &priorities)?;
            return match fmt {
                "json" | "jsonl" => json(&advice),
                _ => Ok(advice.text()),
            };
        }
        let rows: Vec<_> = routes().iter().filter(|r| filter.lists(r)).collect();
        return match fmt {
            "json" => json(&rows),
            "jsonl" => Ok(rows
                .iter()
                .map(json)
                .collect::<Result<Vec<_>, _>>()?
                .join("\n")),
            _ => Ok(rows
                .iter()
                .map(|r| {
                    format!(
                        "{} | {} | {} | {}",
                        r.id,
                        r.languages.join("/"),
                        r.targets.join(", "),
                        r.capabilities.join(", ")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")),
        };
    }
    if cmd == "audit" {
        let count = number("count", 200)?.try_into().map_err(err)?;
        let report = crate::audit::audit(filter, number("seed", 1)?, count)?;
        let text = if fmt == "json" {
            json(&report)?
        } else {
            report.to_string()
        };
        return if report.passed { Ok(text) } else { Err(text) };
    }
    let seed = number("seed", seed_now())?;
    let index = number("index", 0)?;
    if matches!(cmd, "batch" | "curate") && get("path").is_empty() {
        return Err("Supply --path DIR".into());
    }
    if cmd == "batch" {
        if !opts.contains_key("seed") {
            return Err("Specify --seed for repeatable batches".into());
        }
        return crate::batch(
            Path::new(get("path")),
            seed,
            filter,
            number("count", 1000)?.try_into().map_err(err)?,
            number("top", 12)?.try_into().map_err(err)?,
        );
    }
    if cmd == "curate" {
        #[cfg(feature = "local-ai")]
        {
            if opts.contains_key("max-new") {
                let limit = number("max-new", 0)?;
                let model = get("model");
                let locale = opts.get("locale").copied().unwrap_or("en");
                if model.is_empty() || number("images", 0)? != 0 || opts.contains_key("image-port")
                {
                    return Err(
                        "Use --max-new with an explicit --model and no image generation".into(),
                    );
                }
                let dir = Path::new(get("path"));
                let take = number("take", 3)?;
                let queue = crate::local::ReviewQueue::inspect(dir, take, 0, model, locale)?;
                if limit == 0 {
                    return Ok(queue.receipt(model, locale));
                }
                if queue.pending() == 0 {
                    return json(
                        &queue.bounded(model, 0, locale, &[], limit, |line| eprintln!("{line}"))?,
                    );
                }
                let team = seated(get("team"))?;
                let (port, model) = find_model(get("port"), model)?;
                return json(&queue.bounded(&model, port, locale, &team, limit, |line| {
                    eprintln!("{line}")
                })?);
            }
            let (port, model) = find_model(get("port"), get("model"))?;
            return crate::local::curate(
                Path::new(get("path")),
                &model,
                port,
                number("image-port", 7860)?.try_into().map_err(err)?,
                number("take", 3)?,
                number("images", 0)?,
                &seated(get("team"))?,
                opts.get("locale").copied().unwrap_or("en"),
                |line| eprintln!("{line}"),
            );
        }
        #[cfg(not(feature = "local-ai"))]
        return Err("Rebuild with --features local-ai".into());
    }
    if cmd == "review" {
        #[cfg(feature = "tui")]
        {
            let mut s = Session::open()?;
            if !opts.is_empty() {
                s.restart(seed, filter)?
            }
            crate::tui::run(s)?;
            return Ok(String::new());
        }
        #[cfg(not(feature = "tui"))]
        return Err("Rebuild with the tui feature".into());
    }
    #[cfg(feature = "local-ai")]
    if cmd == "assist" && opts.contains_key("asking") {
        if opts.contains_key("idea") {
            return Err("Use --asking for your own idea or --idea for a card".into());
        }
        let (port, model) = find_model(get("port"), get("model"))?;
        let team = seated(get("team"))?;
        let with = crate::local::Refinement {
            writer: get("writer"),
            team: &team,
            asked: get("asking"),
            discuss: true,
            warm: true,
            ..crate::local::Refinement::new(
                &model,
                port,
                opts.get("locale").copied().unwrap_or("en"),
            )
        };
        let card = crate::local::place(with.asked, &filter, with)?;
        let with = crate::local::Refinement {
            warm: false,
            ..with
        };
        let result = crate::local::refine(&card, with, |_| {})?;
        let mut result: serde_json::Value = serde_json::from_str(&result).map_err(err)?;
        result["card"] = json!(card);
        return json(&result);
    }
    if opts.contains_key("idea") {
        if opts.keys().any(|k| {
            !matches!(
                *k,
                "idea"
                    | "path"
                    | "format"
                    | "port"
                    | "model"
                    | "output"
                    | "locale"
                    | "scene"
                    | "research"
                    | "writer"
                    | "team"
                    | "notes"
                    | "lab"
                    | "view"
                    | "author"
                    | "say"
            )
        }) {
            return Err("A saved card already contains its constraints".into());
        }
        let path = Path::new(get("idea"));
        let card: Card = serde_json::from_slice(
            &crate::session::read_data(path, 1024 * 1024).map_err(|e| format!("Idea file: {e}"))?,
        )
        .map_err(|e| format!("Invalid idea file {}: {e}", path.display()))?;
        card.validate()?;
        if opts.contains_key("lab") {
            return lab(&card);
        }
        if cmd == "annotate" {
            if get("notes").is_empty() {
                return Err("Supply --notes NOTES.json and --author NAME".into());
            }
            let notes = crate::session::read_data(Path::new(get("notes")), 64 * 1024)?;
            let dir = std::env::var_os("IDEATE_PREVIEWS")
                .filter(|v| !v.is_empty())
                .map_or_else(
                    || crate::home().map(|h| h.join("previews")),
                    |v| Ok(v.into()),
                )?;
            let locale = opts.get("locale").copied().unwrap_or("en");
            let notes = String::from_utf8(notes).map_err(err)?;
            crate::fidelity::annotate(&dir, &card, &notes, get("author"), locale)?;
            return json(&json!({"saved": card.id}));
        }
        let saved = result_for(&card, get("notes"))?;
        #[cfg(feature = "local-ai")]
        if cmd == "talk" {
            let Some(saved) = saved.as_ref().filter(|_| !get("say").trim().is_empty()) else {
                return Err("Supply --notes RESULT.json from assist, and --say TEXT".into());
            };
            crate::local::revision_notes(&card, saved)?;
            let (port, model) = find_model(get("port"), get("model"))?;
            let with = crate::local::Refinement::new(
                &model,
                port,
                opts.get("locale").copied().unwrap_or("en"),
            );
            return crate::local::talk(&card, with, saved, get("say"), |_| {});
        }
        if matches!(cmd, "assist" | "preview" | "talk") {
            #[cfg(feature = "local-ai")]
            {
                let link = if cmd == "assist" && (get("port").is_empty() || get("model").is_empty())
                {
                    find_model(get("port"), get("model"))?
                } else {
                    (
                        number("port", 7860)?.try_into().map_err(err)?,
                        get("model").into(),
                    )
                };
                let (port, model): (u16, String) = link;
                if cmd == "assist" {
                    return crate::local::refine(
                        &card,
                        crate::local::Refinement {
                            discuss: true,
                            read_docs: opts.contains_key("research"),
                            writer: get("writer"),
                            team: &seated(get("team"))?,
                            asked: get("asking"),
                            ..crate::local::Refinement::new(
                                &model,
                                port,
                                opts.get("locale").copied().unwrap_or("en"),
                            )
                        },
                        |_| {},
                    );
                }
                if let Some(saved) = saved {
                    if opts.contains_key("scene") {
                        return Err("Choose either --notes or --scene".into());
                    }
                    crate::pitch::Pitch::new(&card, Some(&saved), 0)?;
                    let notes = serde_json::from_value(saved["notes"].clone()).map_err(err)?;
                    let built = card.built(Some(&saved));
                    crate::local::paint(&built, &notes, get("output"), port, false)?;
                    return json(
                        &json!({"origin":"concept_image","parent":card.id,"path":get("output")}),
                    );
                }
                return crate::local::preview_scene(&card, get("output"), port, get("scene"));
            }
            #[cfg(not(feature = "local-ai"))]
            return Err("Rebuild with --features local-ai".into());
        }
        if cmd == "pitch" {
            return pitch(&card, saved, get("view"), fmt);
        }
        return single(cmd, &card, fmt, get("path"), saved.as_ref());
    }
    if cmd == "hunt" && opts.contains_key("path") {
        return json(&crate::hunt::hunt(
            Path::new(get("path")),
            filter,
            opts.contains_key("seed").then_some(seed),
            opts.contains_key("index").then_some(index),
            hunting(number("max-attempts", 12000)?)?,
        )?);
    }
    let deck = Deck::new(filter, seed)?;
    match cmd {
        "roll" => {
            let n = number("count", 1)?;
            if !(1..=100).contains(&n) {
                return Err("Count must be 1..100".into());
            }
            let mut cards = vec![];
            for i in 0..n {
                let c = deck.at(index.checked_add(i).ok_or("Index overflow")?);
                if !cards.iter().any(|x: &Card| {
                    x.idea == c.idea
                        && x.variation == c.variation
                        && x.route.id == c.route.id
                        && x.language == c.language
                        && x.platform == c.platform
                }) {
                    cards.push(c)
                }
            }
            if matches!(fmt, "" | "text") {
                return Ok(cards
                    .iter()
                    .map(|c| {
                        let topic = if c.filter.topic.is_empty() {
                            String::new()
                        } else {
                            format!("{} ", c.filter.topic.replace(',', " or "))
                        };
                        format!(
                            "{} · {} {topic}{} in {}{}",
                            c.title,
                            crate::display_name(&c.platform),
                            c.kind,
                            crate::display_name(&c.language),
                            if c.shiny { " [Shiny]" } else { "" }
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n"));
            }
            render(&cards, fmt)
        }
        "pitch" | "brief" => {
            let card = deck.at(index);
            if opts.contains_key("lab") {
                return lab(&card);
            }
            let saved = result_for(&card, get("notes"))?;
            if cmd == "pitch" {
                pitch(&card, saved, get("view"), fmt)
            } else {
                single(cmd, &card, fmt, "", saved.as_ref())
            }
        }
        "init" => Err("Select a card first with --idea CARD.json".into()),
        "validate" | "assist" | "preview" | "annotate" | "talk" => {
            Err("Use --idea CARD.json".into())
        }
        "hunt" => {
            let n = hunting(number("max-attempts", 12000)?)?;
            let end = index.checked_add(n).ok_or("Index overflow")?;
            let hit = (index..end).find(|&i| deck.shiny(i));
            let next = hit.map_or(end, |i| i + 1);
            json(
                &json!({"seed":seed,"attempts":next-index,"next_index":next,"reason":if hit.is_some(){"shiny"}else{"limit"},"card":hit.map(|i|deck.at(i))}),
            )
        }
        _ => Err(format!("Unknown command {cmd}. Try ideate help")),
    }
}
fn hunting(most: u64) -> Result<u64, String> {
    if (1..=1_000_000).contains(&most) {
        Ok(most)
    } else {
        Err("Hunt budget must be 1..1000000".into())
    }
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn result_for(card: &Card, path: &str) -> Result<Option<serde_json::Value>, String> {
    if path.is_empty() {
        return Ok(None);
    }
    let bytes = crate::session::read_data(Path::new(path), 256 * 1024)?;
    let saved = serde_json::from_slice(&bytes).map_err(err)?;
    crate::fidelity::check_parent(card, &saved)?;
    Ok(Some(saved))
}

fn pitch(
    card: &Card,
    saved: Option<serde_json::Value>,
    view: &str,
    fmt: &str,
) -> Result<String, String> {
    if fmt == "tui" {
        #[cfg(feature = "tui")]
        return crate::tui::pitch(card, saved, view);
        #[cfg(not(feature = "tui"))]
        return Err("Rebuild with the tui feature".into());
    }
    let structured = matches!(fmt, "json" | "jsonl");
    if matches!(view, "" | "pitch") {
        let summary = crate::pitch::Pitch::new(card, saved.as_ref(), 0)?;
        if structured {
            json(&summary)
        } else {
            Ok(summary.render(fmt == "markdown"))
        }
    } else {
        let body = crate::pitch::section(card, saved.as_ref(), view)?;
        if structured {
            json(&json!({"view":view,"body":body}))
        } else {
            Ok(body)
        }
    }
}
fn single(
    cmd: &str,
    card: &Card,
    fmt: &str,
    path: &str,
    saved: Option<&serde_json::Value>,
) -> Result<String, String> {
    if cmd == "init" {
        if path.is_empty() {
            return Err("Supply --path NEW_DIR".into());
        }
        let mut result = format!("Initialized {path} locally");
        if let Some(remark) = crate::projects::start(Path::new(path), card, saved, None)? {
            result.push_str(&format!("\n{remark}"));
        }
        return Ok(result);
    }
    if cmd == "handoff" {
        Ok(crate::handoff::handoff(card, saved, false))
    } else if matches!(fmt, "json" | "jsonl") {
        json(card)
    } else {
        Ok(crate::fidelity::brief(card, saved))
    }
}
