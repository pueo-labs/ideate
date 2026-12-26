//! Who is in the think tank. A character is one JSON file: who they are, what they lean
//! toward, how they work and a drawing. The ones that come with Ideate use the same files.
//!
//! A character colors the ideas. What the card asks for, the research and the reader who marks
//! every pitch are the same whoever sits down.
use crate::puppet::Art;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};

/// Seats at the table.
pub const SEATS: usize = 4;
const LIMIT: u64 = 32 * 1024;
/// More files than this in one folder is a mistake.
const MOST: usize = 200;
const PICKED: &str = "team.json";

/// What a character is good for. Shown next to them, so a team can be balanced or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Strength {
    Surprise,
    Use,
    Play,
    Craft,
    People,
    Lasting,
}
impl Strength {
    pub const ALL: [(Self, &str, &str); 6] = [
        (
            Self::Surprise,
            "Surprise",
            "Give a familiar action an unexpected payoff.",
        ),
        (Self::Use, "Use", "Show which workaround someone can drop."),
        (Self::Play, "Play", "Make the first move fun to try."),
        (Self::Craft, "Craft", "Let one part do two jobs."),
        (
            Self::People,
            "People",
            "Show who else feels the effect of a choice.",
        ),
        (
            Self::Lasting,
            "Lasting",
            "Give someone a reason to return tomorrow.",
        ),
    ];
}

/// How a character gets from ingredients to an idea. One way for everything, or one for each case.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Method {
    Any(String),
    Each {
        tool: String,
        game: String,
        /// For an idea somebody brought themselves.
        own: String,
    },
}
impl Default for Method {
    fn default() -> Self {
        Self::Any(String::new())
    }
}

/// What to do on a break.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pause {
    Smoke,
    #[default]
    Bubbles,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Character {
    pub id: String,
    pub name: String,
    /// One or two words, such as Keeper or Trickster.
    #[serde(default)]
    pub role: String,
    /// What they are good at, in one line.
    pub focus: String,
    /// Space-separated topic words that trigger a silent reaction.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub interests: String,
    pub story: String,
    /// How they talk and think. Written to them, starting with "You".
    #[serde(default)]
    pub manner: String,
    /// What they lean toward and what bores them, whatever the project is. Starts with a verb,
    /// such as "Loves", because the app shows it as well.
    #[serde(default)]
    pub taste: String,
    #[serde(default)]
    pub method: Method,
    #[serde(default)]
    pub strengths: Vec<Strength>,
    /// Kinds of older cards they would rather see.
    #[serde(default)]
    pub prefer: String,
    #[serde(default)]
    pub pause: Pause,
    /// Without one there has to be a sprite sheet next to the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub art: Option<Art>,
}

impl Character {
    pub fn parse(data: &[u8]) -> Result<Self, Vec<String>> {
        let character: Self =
            serde_json::from_slice(data).map_err(|e| vec![format!("Not a character file: {e}")])?;
        let bad = character.problems();
        if bad.is_empty() {
            Ok(character)
        } else {
            Err(bad)
        }
    }
    /// Everything that is wrong, so it can be fixed in one go.
    pub fn problems(&self) -> Vec<String> {
        let mut bad = vec![];
        let plain = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-';
        if !(1..=40).contains(&self.id.len()) || !self.id.bytes().all(plain) {
            bad.push("id: Use 1 to 40 lowercase letters, digits or hyphens.".into());
        }
        let ways = match &self.method {
            Method::Any(way) => vec![("method", way)],
            Method::Each { tool, game, own } => vec![
                ("method.tool", tool),
                ("method.game", game),
                ("method.own", own),
            ],
        };
        let texts = [
            ("name", &self.name, 24, true),
            ("role", &self.role, 24, false),
            ("focus", &self.focus, 80, true),
            ("interests", &self.interests, 160, false),
            ("story", &self.story, 500, true),
            ("manner", &self.manner, 300, false),
            ("taste", &self.taste, 300, false),
        ];
        let ways = ways.into_iter().map(|(key, way)| (key, way, 300, false));
        for (key, text, most, needed) in texts.into_iter().chain(ways) {
            if needed && text.trim().is_empty() {
                bad.push(format!("{key}: Write something."));
            }
            if text.chars().count() > most {
                bad.push(format!("{key}: Use at most {most} characters."));
            }
            if text.contains(char::is_control) {
                bad.push(format!("{key}: Use one line of plain text."));
            }
        }
        if self.strengths.len() > 2 {
            bad.push("strengths: Pick at most two.".into());
        }
        let filter = crate::Filter {
            prefer: self.prefer.clone(),
            ..Default::default()
        };
        if let Err(e) = filter.check() {
            bad.push(format!("prefer: {e}"));
        }
        let art = self.art.iter().flat_map(Art::problems);
        bad.extend(art.map(|e| format!("art: {e}")));
        bad
    }
    /// How they work on a tool, a game or somebody's own idea.
    pub fn way(&self, game: bool, own: bool) -> &str {
        let way = match &self.method {
            Method::Any(way) => way,
            Method::Each { own: way, .. } if own => way,
            Method::Each { game: way, .. } if game => way,
            Method::Each { tool: way, .. } => way,
        };
        match way.trim() {
            "" if own => "Keep what they care about most and rethink the part they left vague.",
            "" => {
                "Take one true thing about how an ingredient really works and give it a new job in the world of another."
            }
            way => way,
        }
    }
}

macro_rules! built_in {
    ($($id:literal),*) => {
        [$(include_str!(concat!("../assets/writers/", $id, ".json"))),*]
    };
}
/// Everybody who comes with Ideate. The first four are the original team.
pub fn cast() -> &'static [Character] {
    static CAST: OnceLock<Vec<Character>> = OnceLock::new();
    CAST.get_or_init(|| {
        built_in!(
            "glitch", "sterling", "morse", "riff", "bea", "combo", "fathom", "moxie", "amina",
            "scraps", "echo", "quill", "flint", "slop", "hush", "foil", "hem"
        )
        .iter()
        .map(|data| Character::parse(data.as_bytes()).expect("a character that comes with Ideate"))
        .collect()
    })
}
/// Who pitches when nobody chose.
pub fn originals() -> &'static [Character] {
    &cast()[..SEATS]
}

/// Teams that go well together, for somebody who does not want to pick one by one.
pub const PARTIES: [(&str, &str, [&str; SEATS]); 8] = [
    (
        "The originals",
        "Turn a constraint into an unexpected advantage. Keep it simple, playful and worth returning to.",
        ["glitch", "sterling", "morse", "riff"],
    ),
    (
        "Open for business",
        "Find a costly workaround. Show who saves time or money and who would pay to switch.",
        ["sterling", "amina", "scraps", "bea"],
    ),
    (
        "Game night",
        "Give someone a risky choice, a way to bluff and a reason to try a different move next time.",
        ["combo", "moxie", "quill", "morse"],
    ),
    (
        "Art house",
        "Make a change in what someone sees or hears alter what they can do next.",
        ["riff", "echo", "fathom", "hem"],
    ),
    (
        "Odd jobs",
        "Turn waste or a physical limit into a useful resource. Show what happens under pressure.",
        ["scraps", "flint", "quill", "fathom"],
    ),
    (
        "Public good",
        "Help strangers coordinate without giving up privacy. Show who could be excluded or misled.",
        ["hush", "bea", "foil", "amina"],
    ),
    (
        "After hours",
        "Let people signal who they are through style, timing and a shared reveal. Make the crowd part of the outcome.",
        ["hem", "echo", "combo", "moxie"],
    ),
    (
        "Chaos lab",
        "Exploit an absurd mistake. Turn an overconfident prediction or unlikely accident into a move anyone can use.",
        ["slop", "foil", "flint", "glitch"],
    ),
];

/// A preset is a group, not a seating order. Custom teams get a direction from shared strengths.
pub fn direction(team: &[Character]) -> String {
    if let Some((_, line, _)) = PARTIES.iter().find(|(_, _, ids)| {
        team.len() == SEATS && ids.iter().all(|id| team.iter().any(|c| c.id == *id))
    }) {
        return (*line).into();
    }
    if team.len() > SEATS {
        return "Explore competing interpretations. Keep the four strongest distinct pitches."
            .into();
    }
    // Lead with the widest agreement. Ties keep the order on the team screen.
    let mut shared = Strength::ALL
        .into_iter()
        .zip(balance(team))
        .filter(|(_, n)| *n >= 2)
        .collect::<Vec<_>>();
    if shared.is_empty() {
        return "Give each writer a different way to make the ingredients interact.".into();
    }
    shared.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    shared
        .into_iter()
        .map(|((_, _, action), _)| action)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Name a specific tradeoff for this lineup without assigning it a power score.
pub fn blind_spot(team: &[Character]) -> String {
    let questions = [
        "What would surprise someone familiar with the obvious solution?",
        "What makes this worth switching to?",
        "What makes the first interaction enjoyable?",
        "Which part could we cut without losing the payoff?",
        "Who might be left out?",
        "Why would someone return or tell a friend?",
    ];
    let counts = balance(team);
    questions
        .into_iter()
        .zip(counts)
        .filter(|(_, n)| *n == 0)
        .map(|(q, _)| q)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Everybody who can be picked, with whoever was made on this computer at the end.
pub struct Roster {
    pub characters: Vec<Character>,
    /// Files that could not be used, and why.
    pub problems: Vec<(PathBuf, Vec<String>)>,
    home: Option<PathBuf>,
}
impl Default for Roster {
    fn default() -> Self {
        Self {
            characters: cast().to_vec(),
            problems: vec![],
            home: None,
        }
    }
}

pub fn folder(home: &Path) -> PathBuf {
    home.join("characters")
}

/// Read one file. A drawing or a sprite sheet has to come with it.
pub fn read(path: &Path) -> Result<Character, Vec<String>> {
    let data = crate::session::read_data(path, LIMIT)
        .map_err(|e| vec![format!("Could not read it. {e}")])?;
    let character = Character::parse(&data)?;
    if character.art.is_none() && !path.with_extension("png").is_file() {
        return Err(vec![
            "art: Add a drawing, or put a sprite sheet with the same name next to the file.".into(),
        ]);
    }
    Ok(character)
}

impl Roster {
    /// A broken file is reported and never stops the others from loading.
    pub fn open(home: &Path) -> Self {
        let mut roster = Self {
            home: Some(home.into()),
            ..Self::default()
        };
        let mut files: Vec<_> = std::fs::read_dir(folder(home))
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|e| e == "json"))
            .collect();
        files.sort();
        files.truncate(MOST);
        for path in files {
            let result = read(&path).and_then(|c| match roster.find(&c.id) {
                Some(_) => Err(vec![format!("id: {} is taken.", c.id)]),
                None => Ok(c),
            });
            match result {
                Ok(character) => roster.characters.push(character),
                Err(why) => roster.problems.push((path, why)),
            }
        }
        roster
    }
    pub fn folder(&self) -> Option<PathBuf> {
        self.home.as_deref().map(folder)
    }
    pub fn find(&self, id: &str) -> Option<&Character> {
        self.characters.iter().find(|c| c.id == id)
    }
    pub fn named(&self, name: &str) -> Option<&Character> {
        self.find(&name.to_lowercase()).or_else(|| {
            self.characters
                .iter()
                .find(|c| c.name.eq_ignore_ascii_case(name))
        })
    }
    /// Four different characters by id or name, separated by commas.
    pub fn pick(&self, ids: &str) -> Result<Vec<Character>, String> {
        if ids.trim().eq_ignore_ascii_case("all") {
            return Ok(cast().to_vec());
        }
        let mut team: Vec<Character> = vec![];
        for id in ids.split(',').map(str::trim).filter(|id| !id.is_empty()) {
            let found = self.named(id).ok_or_else(|| {
                let names: Vec<_> = self.characters.iter().map(|c| c.id.as_str()).collect();
                format!(
                    "Nobody here is called {id}. Choose from {}",
                    names.join(", ")
                )
            })?;
            if team.iter().any(|c| c.id == found.id) {
                return Err(format!("{} can only sit in one chair", found.name));
            }
            team.push(found.clone());
        }
        if team.len() != SEATS {
            return Err(format!(
                "A team is {SEATS} characters, and that is {}",
                team.len()
            ));
        }
        Ok(team)
    }
    /// The team somebody chose. If one of them is gone, one of the originals fills in.
    pub fn team(&self) -> Vec<Character> {
        let ids: Vec<String> = self
            .home
            .as_ref()
            .and_then(|home| crate::session::read_data(&home.join(PICKED), LIMIT).ok())
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        // Earlier builds stored the full roster as a list of twelve IDs.
        if ids == ["*"] || (ids.len() == 12 && ids.iter().eq(cast()[..12].iter().map(|c| &c.id))) {
            return cast().to_vec();
        }
        self.seat(ids.iter().map(String::as_str))
    }
    /// Put whoever is still around in a chair and fill the rest.
    pub fn seat<'a>(&self, ids: impl Iterator<Item = &'a str>) -> Vec<Character> {
        let mut team: Vec<Character> = vec![];
        for id in ids.chain(originals().iter().map(|c| c.id.as_str())) {
            if team.len() < SEATS
                && !team.iter().any(|c| c.id == id)
                && let Some(character) = self.find(id)
            {
                team.push(character.clone());
            }
        }
        team
    }
    pub fn remember(&self, team: &[Character]) -> Result<(), String> {
        let Some(home) = &self.home else {
            return Ok(());
        };
        let ids: Vec<_> = if team == cast() {
            vec!["*"]
        } else {
            team.iter().map(|c| c.id.as_str()).collect()
        };
        std::fs::create_dir_all(home).map_err(|e| e.to_string())?;
        crate::session::replace(&home.join(PICKED), json!(ids).to_string().as_bytes())
            .map_err(|e| format!("Could not remember your team. {e}"))
    }
}

/// How much of each strength a team has, in the order of [`Strength::ALL`].
pub fn balance(team: &[Character]) -> [usize; 6] {
    Strength::ALL.map(|(strength, ..)| {
        team.iter()
            .filter(|c| c.strengths.contains(&strength))
            .count()
    })
}

/// Check a file and copy it to where the app looks. Never replaces somebody.
pub fn add(home: &Path, file: &Path) -> Result<Character, String> {
    let character = read(file).map_err(|bad| bad.join("\n"))?;
    if Roster::open(home).find(&character.id).is_some() {
        return Err(format!(
            "There is already a {}. Change the id, or edit the file in {}",
            character.id,
            folder(home).display()
        ));
    }
    let dir = folder(home);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut parts = vec!["json"];
    if character.art.is_none() {
        parts.insert(0, "png");
    }
    for part in parts {
        let to = dir.join(&character.id).with_extension(part);
        let data = std::fs::read(file.with_extension(part)).map_err(|e| e.to_string())?;
        use std::io::Write;
        std::fs::File::create_new(&to)
            .and_then(|mut file| file.write_all(&data))
            .map_err(|e| format!("Could not write {}. {e}", to.display()))?;
    }
    Ok(character)
}

/// A file to start from: somebody who already works, under a new name.
pub fn starter(name: &str, from: &Character) -> Result<Character, String> {
    if from.art.is_none() {
        let drawn: Vec<_> = cast().iter().filter(|c| c.art.is_some()).collect();
        let ids: Vec<_> = drawn.iter().map(|c| c.id.as_str()).collect();
        return Err(format!(
            "{} is a sprite sheet. Start from one of these: {}",
            from.name,
            ids.join(", ")
        ));
    }
    let id: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let character = Character {
        id: id.trim_matches('-').into(),
        name: name.trim().into(),
        ..from.clone()
    };
    match character.problems() {
        bad if bad.is_empty() => Ok(character),
        bad => Err(bad.join("\n")),
    }
}

/// A character as a file somebody can read and draw in, with one row of pixels to a line.
pub fn written(who: &Character) -> String {
    let mut text = serde_json::to_string_pretty(&Character {
        art: None,
        ..who.clone()
    })
    .unwrap_or_default();
    if let Some(art) = &who.art {
        let colors: Vec<_> = art
            .colors
            .iter()
            .map(|(letter, hex)| format!("{}: {}", json!(letter), json!(hex)))
            .collect();
        let rows: Vec<_> = art
            .rows
            .iter()
            .map(|r| format!("      {}", json!(r)))
            .collect();
        text.truncate(text.trim_end_matches(['}', '\n']).len());
        text.push_str(&format!(
            ",\n  \"art\": {{\n    \"neck\": {},{}\n    \"mirror\": {},\n    \"colors\": {{{}}},\n    \"rows\": [\n{}\n    ]\n  }}\n}}",
            art.neck,
            art.arms
                .map(|a| format!("\n    \"arms\": {},", json!(a)))
                .unwrap_or_default(),
            art.mirror,
            colors.join(", "),
            rows.join(",\n")
        ));
    }
    text + "\n"
}

/// What the workshop keeps about who was there, so an idea can still be talked about after its
/// writer has left.
pub fn minutes(team: &[Character]) -> Value {
    team.iter()
        .map(|c| json!({"id":c.id,"name":c.name,"manner":c.manner}))
        .collect()
}
/// Which pitch won, counted from zero.
pub fn winner(saved: &Value) -> usize {
    let pick = saved["workshop"]["verdict"]["pick"].as_u64().unwrap_or(1);
    (pick.max(1) as usize - 1).min(SEATS - 1)
}
/// Who sat in one chair when an idea was made: id, name and manner.
pub fn pitcher(saved: &Value, seat: usize) -> [String; 3] {
    chair(&saved["workshop"]["team"], seat)
}
/// The same from [`minutes`]. Older ideas have none and came from the originals.
pub fn chair(minutes: &Value, seat: usize) -> [String; 3] {
    let kept = &minutes[seat];
    let old = &originals()[seat % SEATS];
    let get = |key: &str, old: &str| match kept["id"].as_str() {
        Some(_) => kept[key].as_str().unwrap_or_default().to_owned(),
        None => old.to_owned(),
    };
    [
        get("id", &old.id),
        get("name", &old.name),
        get("manner", &old.manner),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ideate-team-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
    fn ids(team: &[Character]) -> Vec<&str> {
        team.iter().map(|c| c.id.as_str()).collect()
    }

    #[test]
    fn the_full_cast_is_an_explicit_persistent_choice() {
        let dir = home("full");
        let roster = Roster::open(&dir);
        roster.remember(&roster.pick("All").unwrap()).unwrap();
        assert_eq!(Roster::open(&dir).team(), cast());
        assert_eq!(
            ids(&roster.pick("Pulse,Timber,Flint,Bea").unwrap()),
            ["echo", "quill", "flint", "bea"]
        );
        roster.remember(&cast()[..12]).unwrap();
        assert_eq!(Roster::open(&dir).team(), cast());
        roster.remember(originals()).unwrap();
        assert_eq!(roster.team(), originals());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn everybody_who_comes_with_ideate_is_complete_and_works_in_their_own_way() {
        assert_eq!(cast().len(), 17);
        assert_eq!(ids(originals()), ["glitch", "sterling", "morse", "riff"]);
        let mut ways = std::collections::BTreeSet::new();
        for c in cast() {
            assert!(c.problems().is_empty(), "{} {:?}", c.id, c.problems());
            assert!(!c.role.is_empty() && !c.taste.is_empty(), "{}", c.id);
            assert!(c.manner.starts_with("You ") && c.taste.starts_with("Loves "));
            assert_eq!(c.strengths.len(), 2, "{}", c.id);
            for (game, own) in [(false, false), (true, false), (false, true)] {
                assert!(ways.insert(c.way(game, own).to_owned()), "{}", c.id);
            }
        }
        let roster = Roster::default();
        assert!(balance(originals()).iter().all(|n| (1..=2).contains(n)));
        assert!(balance(cast()).iter().all(|n| (5..=6).contains(n)));
        for writer in cast() {
            let seats = PARTIES
                .iter()
                .filter(|(_, _, ids)| ids.contains(&writer.id.as_str()))
                .count();
            assert!((1..=2).contains(&seats), "{}", writer.name);
        }
        let mut directions = std::collections::BTreeSet::new();
        let mut profiles = std::collections::BTreeSet::new();
        for (name, _, team) in PARTIES {
            let team = roster.pick(&team.join(",")).expect(name);
            // No ready-made team is only good for one thing.
            assert!(profiles.insert(balance(&team)), "{name}");
            assert!(directions.insert(direction(&team)));
            let mut swapped = team.clone();
            swapped.reverse();
            assert_eq!(direction(&team), direction(&swapped));
            let covered = balance(&team).iter().filter(|n| **n > 0).count();
            assert!(covered >= 4, "{name}");
            assert_eq!(blind_spot(&team).is_empty(), covered == 6);
        }
    }

    #[test]
    fn every_pair_of_strengths_has_a_writer() {
        for (i, (a, ..)) in Strength::ALL.into_iter().enumerate() {
            for &(b, ..) in &Strength::ALL[i + 1..] {
                assert!(
                    cast().iter().any(|writer| {
                        writer.strengths.contains(&a) && writer.strengths.contains(&b)
                    }),
                    "Nobody combines {a:?} and {b:?}"
                );
            }
        }
    }

    #[test]
    fn the_originals_cover_every_category_and_each_writer_has_a_distinct_mix() {
        use std::collections::{BTreeMap, BTreeSet};

        let mut mixes = BTreeSet::new();
        let mut counts = BTreeMap::new();
        for writer in cast() {
            let mix: BTreeSet<_> = writer.prefer.split(',').map(str::trim).collect();
            for &category in &mix {
                *counts.entry(category).or_insert(0) += 1;
            }
            assert!(mixes.insert(mix), "{}", writer.name);
        }
        assert_eq!(counts.len(), 10);
        for (category, count) in counts {
            assert!((3..=4).contains(&count), "{category} has {count} writers");
            assert!(
                originals()
                    .iter()
                    .any(|writer| writer.prefer.split(',').any(|s| s.trim() == category)),
                "Missing {category} in the starter team"
            );
        }
    }

    #[test]
    fn custom_teams_lead_with_the_strongest_shared_perspective() {
        let mut team = Roster::default().pick("echo,bea,riff,moxie").unwrap();
        // Three care about people, two about surprise and two about play.
        let expected = [Strength::People, Strength::Surprise, Strength::Play]
            .map(|strength| {
                Strength::ALL
                    .into_iter()
                    .find(|s| s.0 == strength)
                    .unwrap()
                    .2
            })
            .join(" ");
        assert_eq!(direction(&team), expected);
        team.reverse();
        assert_eq!(direction(&team), expected);
    }

    #[test]
    fn a_new_character_goes_from_a_starter_to_the_table() {
        let home = home("new");
        let bea = cast().iter().find(|c| c.id == "bea").unwrap();
        let nova = starter("Nova Ray", bea).unwrap();
        assert_eq!(nova.id, "nova-ray");
        let file = home.join("draft.json");
        std::fs::write(&file, written(&nova)).unwrap();
        assert_eq!(read(&file).unwrap(), nova);
        add(&home, &file).unwrap();
        assert!(add(&home, &file).unwrap_err().contains("already"));
        // Files from Notepad or PowerShell load as well.
        let mut data = b"\xef\xbb\xbf".to_vec();
        data.extend(written(&starter("Other", bea).unwrap()).bytes());
        std::fs::write(folder(&home).join("other.json"), data).unwrap();
        std::fs::write(folder(&home).join("broken.json"), "{").unwrap();
        std::fs::write(folder(&home).join("twin.json"), written(bea)).unwrap();
        let roster = Roster::open(&home);
        assert_eq!(roster.characters.len(), cast().len() + 2);
        assert_eq!(roster.problems.len(), 2);
        assert!(
            starter("Copy", &originals()[0])
                .unwrap_err()
                .contains("bea")
        );
        assert!(starter("!!!", bea).is_err());

        assert_eq!(ids(&roster.team()), ids(originals()));
        let team = roster.pick("nova-ray, Riff,echo,moxie").unwrap();
        roster.remember(&team).unwrap();
        assert_eq!(ids(&Roster::open(&home).team()), ids(&team));
        // Somebody who moved out leaves a chair, and an original takes it.
        std::fs::remove_file(folder(&home).join("nova-ray.json")).unwrap();
        let left = Roster::open(&home).team();
        assert_eq!(ids(&left), ["riff", "echo", "moxie", "glitch"]);
        for bad in ["riff,riff,echo,moxie", "riff", "riff,echo,moxie,nobody"] {
            assert!(roster.pick(bad).is_err(), "{bad}");
        }
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_character_file_is_bounded_data_and_says_everything_that_is_wrong() {
        let least = r#"{"id":"nova","name":"Nova","focus":"Stages","story":"Nova ran a crew."}"#;
        let nova = Character::parse(least.as_bytes()).unwrap();
        assert_eq!(nova.pause, Pause::Bubbles);
        assert!(!nova.way(false, false).is_empty() && !nova.way(true, true).is_empty());
        let mut bad = nova.clone();
        bad.id = "../nova".into();
        bad.name = "x".repeat(25);
        bad.taste = "one\ntwo".into();
        bad.prefer = "nonsense".into();
        bad.strengths = vec![Strength::Use; 3];
        bad.art = Some(Art {
            neck: 2,
            arms: None,
            mirror: false,
            colors: [('o', "black".to_owned())].into(),
            rows: vec!["oo?".into()],
        });
        let said = bad.problems().join("\n");
        for word in [
            "id:",
            "name:",
            "taste:",
            "prefer:",
            "strengths:",
            "neck",
            "black",
            "?",
            "eyelids",
            "pupils",
            "mouth",
        ] {
            assert!(said.contains(word) || word == "black", "{word}: {said}");
        }
        assert!(Character::parse(br#"{"id":"a","run":"cmd"}"#).is_err());
        // Without a drawing there has to be a sheet.
        let home = home("bare");
        let file = home.join("nova.json");
        std::fs::write(&file, least).unwrap();
        assert!(read(&file).unwrap_err()[0].contains("drawing"));
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn an_idea_remembers_who_pitched_it() {
        let old = json!({"workshop":{"pitches":[]}});
        assert_eq!(pitcher(&old, 1)[1], "Sterling");
        let new = json!({"workshop":{"team":minutes(&cast()[4..8])}});
        assert_eq!(pitcher(&new, 1)[0], "combo");
        assert_eq!(pitcher(&new, 0)[2], cast()[4].manner);
    }
}
