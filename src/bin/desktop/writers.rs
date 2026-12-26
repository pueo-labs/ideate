//! Presentation only. The sprite clock never advances the idea generator.
use super::{decode_preview, egui, read_bounded};
use ideate::{
    puppet::Puppet,
    team::{Character, Pause, Roster},
};
use std::{
    collections::BTreeMap,
    path::Path,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub(super) enum Pose {
    Idle,
    Pitch,
    Hopeful,
    Keep,
    Shiny,
    Proud,
    Thinking,
    Eureka,
    Nervous,
    Oops,
    Bored,
    Nap,
    Smoke,
    Coffee,
    SideEye,
    Wave,
    Focus,
    Dance,
    Shrug,
    Cinema,
    Facepalm,
}
use super::emotes;
use Pose::*;

const REACTIONS: [&str; 21] = [
    "Idle",
    "Pitch",
    "Hopeful",
    "Keep",
    "Shiny",
    "Proud",
    "Thinking",
    "Eureka",
    "Nervous",
    "Oops",
    "Bored",
    "Nap",
    "Smoke break",
    "Coffee",
    "Side-eye",
    "Wave",
    "Focus",
    "Dancing",
    "Shrug",
    "Cinema",
    "Facepalm",
];
const COLUMNS: usize = 20;
const SIZE: [usize; 2] = [96 * COLUMNS, 76 * REACTIONS.len()];

struct Writer {
    profile: Character,
    look: Look,
}
enum Look {
    Sheet(std::borrow::Cow<'static, [u8]>),
    Puppet(Box<Puppet>),
}

fn sheet(png: &[u8]) -> Result<egui::ColorImage, String> {
    decode_preview(png)
        .filter(|image| image.resolution() == SIZE)
        .ok_or_else(|| "Expected a 1920 by 1596 writer PNG".into())
}

impl Writer {
    /// Somebody who came with the app, or a file from the characters folder.
    fn new(profile: &Character, dir: Option<&Path>) -> Result<Self, String> {
        let look = match (&profile.art, profile.id.as_str()) {
            (Some(art), _) => Look::Puppet(Puppet::new(art)?.into()),
            (None, "glitch") => built_in(include_bytes!("../../../assets/writers/glitch.png")),
            (None, "sterling") => built_in(include_bytes!("../../../assets/writers/sterling.png")),
            (None, "morse") => built_in(include_bytes!("../../../assets/writers/morse.png")),
            (None, "riff") => built_in(include_bytes!("../../../assets/writers/riff.png")),
            (None, id) => {
                let path = dir.unwrap_or(Path::new("")).join(format!("{id}.png"));
                let png = read_bounded(&path, 4 * 1024 * 1024)?;
                sheet(&png)?;
                Look::Sheet(png.into())
            }
        };
        Ok(Self {
            profile: profile.clone(),
            look,
        })
    }
}
fn built_in(png: &'static [u8]) -> Look {
    Look::Sheet(png.into())
}

pub(super) struct Cast {
    pub roster: Roster,
    pub team: Vec<Character>,
    writers: Vec<Writer>,
    pub selected: String,
    textures: BTreeMap<String, egui::TextureHandle>,
    start: Instant,
    event: Option<Pose>,
    preview: Option<usize>,
}

impl Default for Cast {
    fn default() -> Self {
        Self::with(Roster::default())
    }
}

fn picture(frame: ideate::puppet::Frame) -> egui::ColorImage {
    let bytes: Vec<u8> = frame.0.into_iter().flatten().collect();
    egui::ColorImage::from_rgba_unmultiplied([ideate::puppet::WIDE, ideate::puppet::TALL], &bytes)
}

pub(super) fn default_id() -> String {
    "glitch".into()
}

/// Sprite pixels per frame, and the line between the body that breathes and the planted feet.
const TALL: f32 = 76.;
const WAIST: f32 = 58.;

/// Poses drawn as one still picture breathe instead. Returns whether the body is down a
/// pixel and how long until that changes.
fn breath(row: usize, ms: u64, reduced: bool) -> Option<(bool, u64)> {
    let (period, down) = match row {
        r if r == Idle as usize || r == Hopeful as usize => (3200, 1300),
        r if r == Bored as usize => (4000, 1800),
        r if r == Nap as usize => (4800, 2400),
        _ => return None,
    };
    if reduced {
        return None;
    }
    let time = ms % period;
    let up = period - down;
    Some(if time < up {
        (false, up - time)
    } else {
        (true, period - time)
    })
}

// End times are absolute within a reaction, so a delayed paint skips missed frames.
fn frame(
    ms: u64,
    event: Option<Pose>,
    shiny: bool,
    preview: Option<usize>,
    reduced: bool,
) -> (usize, usize, u64) {
    if reduced {
        return (
            preview.unwrap_or(0),
            if preview == Some(Facepalm as usize) {
                6
            } else {
                0
            },
            0,
        );
    }
    let step = |row| match row {
        2 => 200,
        11 => 300,
        12 => 400,
        20 => 250,
        _ => 100,
    };
    let animated = |row, elapsed: u64| {
        let interval = step(row);
        (
            row,
            (elapsed / interval % COLUMNS as u64) as usize,
            interval - elapsed % interval,
        )
    };
    let blink = |time: u64| match time % 7500 {
        n @ 0..7350 => (Idle as usize, 0, 7350 - n),
        n => (Idle as usize, 9, 7500 - n),
    };
    if let Some(row) = preview {
        return if row == 0 {
            blink(ms)
        } else {
            animated(row, ms)
        };
    }
    let mut time = ms;
    if let Some(pose) = event {
        let duration = match pose {
            Keep | Wave | Thinking => 800,
            Facepalm => 3700,
            Dance | Cinema => 2000,
            _ => 1400,
        };
        if time < duration {
            let (row, col, wait) = animated(pose as usize, time);
            return (row, col, wait.min(duration - time));
        }
        time -= duration;
    }
    // A reaction to the current card should not re-announce it.
    let fresh = matches!(event, None | Some(Keep | Wave | Dance | Thinking | Eureka));
    if fresh && time < 2000 {
        return animated(if shiny { Shiny } else { Pitch } as usize, time);
    }
    if fresh && time < 6000 {
        return animated(Hopeful as usize, time - 2000);
    }
    if time >= 90000 {
        return animated(Nap as usize, time - 90000);
    }
    let mut next = 90000;
    for (at, pose, duration) in [
        (15000, Nervous, 700),
        (30000, Coffee, 1700),
        (50000, Bored, 1600),
        (70000, Smoke, 8000),
    ] {
        if time < at {
            next = at;
            break;
        }
        if time < at + duration {
            return animated(pose as usize, time - at);
        }
    }
    let (row, col, wait) = blink(time);
    (row, col, wait.min(next - time))
}

pub(super) fn dock(area: egui::Rect) -> egui::Rect {
    let width = (area.width() * 0.24)
        .min(192.)
        .min(area.height().max(0.) * 96. / 76.)
        .max(0.);
    let size = egui::vec2(width, width * 76. / 96.);
    egui::Rect::from_min_size(area.right_bottom() - size, size)
}

// The stage overlaps adjacent 96-pixel frames by 12 pixels. Give each writer
// their own seat and the name printed underneath, keeping the art full size.
fn seat(rect: egui::Rect) -> egui::Rect {
    let mut hit = rect.shrink2(egui::vec2(rect.width() / 16., 0.));
    hit.max.y += 20.;
    hit
}

impl Cast {
    pub fn preference(&self) -> String {
        self.writers
            .iter()
            .find(|w| w.profile.id == self.selected)
            .map(|w| w.profile.prefer.clone())
            .unwrap_or_default()
    }
    fn with(mut roster: Roster) -> Self {
        let dir = roster.folder();
        let mut writers = vec![];
        for profile in std::mem::take(&mut roster.characters) {
            match Writer::new(&profile, dir.as_deref()) {
                Ok(writer) => {
                    writers.push(writer);
                    roster.characters.push(profile);
                }
                Err(why) => roster
                    .problems
                    .push((format!("{}.png", profile.id).into(), vec![why])),
            }
        }
        Self {
            team: roster.team(),
            roster,
            writers,
            selected: default_id(),
            textures: BTreeMap::new(),
            start: Instant::now(),
            event: Some(Wave),
            preview: None,
        }
    }
    pub fn open(home: &Path) -> Self {
        Self::with(Roster::open(home))
    }
    /// Somebody may have been drawn again, so nothing of the old pictures is kept.
    #[cfg(feature = "local-ai")]
    pub fn reload(&mut self) {
        let Some(dir) = self.roster.folder() else {
            return;
        };
        let next = Self::open(dir.parent().unwrap_or(&dir));
        let selected = std::mem::take(&mut self.selected);
        *self = Self { selected, ..next };
    }
    #[cfg(feature = "local-ai")]
    pub fn sit(&mut self, team: Vec<Character>) -> Result<(), String> {
        let result = self.roster.remember(&team);
        self.team = team;
        result
    }
    /// Any four people, in any order.
    #[cfg(feature = "local-ai")]
    pub fn shuffled(&self) -> Vec<Character> {
        let mut rest = self.roster.characters.clone();
        let mut dice = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(7, |t| t.as_nanos() as usize / 100);
        (0..ideate::team::SEATS)
            .map(|_| {
                let who = rest.swap_remove(dice % rest.len());
                dice = dice / 13 + 5;
                who
            })
            .collect()
    }
    pub fn knows(&self, id: &str) -> bool {
        self.writers.iter().any(|w| w.profile.id == id)
    }
    /// One more character from anywhere, for as long as the app is open.
    pub fn add(&mut self, path: &Path) -> Result<(), String> {
        let profile = ideate::team::read(path).map_err(|bad| bad.join(" "))?;
        if self.knows(&profile.id) {
            return Err(format!("{} is already here", profile.id));
        }
        let look = match &profile.art {
            Some(art) => Look::Puppet(Puppet::new(art)?.into()),
            None => {
                let png = read_bounded(&path.with_extension("png"), 4 * 1024 * 1024)?;
                sheet(&png)?;
                Look::Sheet(png.into())
            }
        };
        self.roster.characters.push(profile.clone());
        self.writers.push(Writer { profile, look });
        Ok(())
    }

    pub fn react(&mut self, event: Option<Pose>) {
        self.start = Instant::now();
        self.event = event;
        self.preview = None;
    }

    pub fn choose(&mut self, ui: &mut egui::Ui) {
        let old = self.selected.clone();
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.selected, String::new(), "Off");
            for writer in &self.writers {
                let p = &writer.profile;
                ui.selectable_value(&mut self.selected, p.id.clone(), &p.name)
                    .on_hover_text(format!("{}\n{}", p.focus, p.story));
            }
        });
        if old != self.selected {
            self.react(Some(Wave));
        }
    }
    pub fn focus_label(&self) -> &str {
        self.writers
            .iter()
            .find(|w| w.profile.id == self.selected)
            .map_or("No writer", |w| &w.profile.focus)
    }
    pub fn controls(
        &mut self,
        ui: &mut egui::Ui,
        influence: &mut bool,
        reduced: bool,
        hidden: bool,
    ) {
        ui.strong("Discover lead");
        ui.weak(
            "Pick a personal mix for Discover. Choose who pitches separately in Change the team.",
        );
        self.choose(ui);
        if self.selected.is_empty() {
            ui.weak("The writer and their influence are both off.");
        } else {
            ui.horizontal(|ui| {
                if !hidden {
                    ui.allocate_ui(egui::vec2(96., 76.), |ui| self.show(ui, false, reduced));
                }
                if let Some(writer) = self.writers.iter().find(|w| w.profile.id == self.selected) {
                    ui.vertical(|ui| {
                        ui.strong(&writer.profile.name);
                        ui.label(&writer.profile.focus);
                    });
                }
            });
            if let Some(writer) = self.writers.iter().find(|w| w.profile.id == self.selected) {
                ui.weak(&writer.profile.story);
            }
            ui.checkbox(influence, "Favor this perspective");
            ui.weak("Gives matching categories a small boost within your filters and asks local AI to consider this perspective. Everyone on your team still pitches.");
        }
    }

    #[cfg(feature = "local-ai")]
    pub fn studio(&mut self, ui: &mut egui::Ui, id: &str, reduced: bool) {
        ui.collapsing("Character preview", |ui| {
            let saved = self.selected.clone();
            let old = (self.start, self.event, self.preview);
            let key = ui.scope_id().with(id);
            let (start, row) = ui
                .data(|data| data.get_temp::<(Instant, Option<usize>)>(key))
                .unwrap_or((Instant::now(), None));
            self.start = start;
            self.preview = row;
            self.event = Some(Idle);
            self.selected = id.into();
            ui.allocate_ui(egui::vec2(144., 114.), |ui| self.show(ui, false, reduced));
            self.selected = saved;
            ui.horizontal_wrapped(|ui| {
                for (row, name) in REACTIONS
                    .iter()
                    .copied()
                    .chain(emotes::EXTRA.iter().map(|p| p.1))
                    .enumerate()
                {
                    if ui.button(name).clicked() {
                        self.react(None);
                        self.preview = Some(row);
                    }
                }
            });
            ui.data_mut(|data| data.insert_temp(key, (self.start, self.preview)));
            (self.start, self.event, self.preview) = old;
        });
    }

    pub fn show(&mut self, ui: &mut egui::Ui, shiny: bool, reduced: bool) {
        let elapsed = self.start.elapsed().as_millis() as u64;
        if self.preview.is_some() && elapsed >= 8000 {
            self.react(Some(Idle));
            return self.show(ui, shiny, reduced);
        }
        self.paint(ui, shiny, reduced, elapsed)
    }
    fn paint(&mut self, ui: &mut egui::Ui, shiny: bool, reduced: bool, elapsed: u64) {
        if !self.writers.iter().any(|w| w.profile.id == self.selected) {
            return;
        }
        let now = frame(
            elapsed,
            self.event,
            shiny,
            self.preview.filter(|&n| n < REACTIONS.len()),
            reduced,
        );
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), egui::Sense::click());
        let id = self.selected.clone();
        // The studio has its own clock. A repeated selection restarts at zero
        // and a cut to another pose takes effect immediately.
        let now = match self.preview {
            Some(n) if n >= REACTIONS.len() => emotes::EXTRA[n - REACTIONS.len()]
                .0
                .paint(ui, rect, elapsed, reduced),
            Some(_) => now,
            None => emotes::play(&response, rect, &id, None, now, reduced, ui),
        };
        self.sprite(ui, &id, now, breath(now.0, elapsed, reduced), rect);
        let writer = self.writers.iter().find(|w| w.profile.id == id).unwrap();
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, true, &writer.profile.name)
        });
        response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(&writer.profile.focus);
        if self.preview.is_some() {
            ui.ctx()
                .request_repaint_after(Duration::from_millis(8000 - elapsed));
        }
    }
    /// Any writer, in any pose, wherever they are needed. `late` keeps them out of step.
    pub fn perform(
        &mut self,
        ui: &mut egui::Ui,
        id: &str,
        (pose, cue): (Pose, Option<emotes::Beat>),
        late: u64,
        reduced: bool,
        rect: egui::Rect,
    ) -> egui::Response {
        let elapsed = self.start.elapsed().as_millis() as u64 + late;
        let now = frame(elapsed, None, false, Some(pose as usize), reduced);
        let hit = seat(rect);
        let response = ui.interact(hit, ui.scope_id().with(id), egui::Sense::click());
        let now = emotes::play(&response, rect, id, cue, now, reduced, ui);
        self.sprite(ui, id, now, breath(now.0, elapsed, reduced), rect);
        if response.has_focus() {
            ui.painter().rect_stroke(
                hit,
                4,
                egui::Stroke::new(2., ui.visuals().selection.stroke.color),
                egui::StrokeKind::Inside,
            );
        }
        let Some(writer) = self.writers.iter().find(|w| w.profile.id == id) else {
            return response;
        };
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, true, &writer.profile.name)
        });
        response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(&writer.profile.story)
    }
    /// Somebody without a button around them.
    #[cfg(feature = "local-ai")]
    pub fn portrait(
        &mut self,
        ui: &egui::Ui,
        id: &str,
        pose: Pose,
        late: u64,
        reduced: bool,
        rect: egui::Rect,
    ) {
        let elapsed = self.start.elapsed().as_millis() as u64 + late;
        let now = frame(elapsed, None, false, Some(pose as usize), reduced);
        self.sprite(ui, id, now, breath(now.0, elapsed, reduced), rect);
    }
    fn sprite(
        &mut self,
        ui: &egui::Ui,
        id: &str,
        (row, col, wait): (usize, usize, u64),
        breath: Option<(bool, u64)>,
        rect: egui::Rect,
    ) {
        let Some(writer) = self.writers.iter().find(|w| w.profile.id == id) else {
            return;
        };
        // A sheet holds every frame. A puppet is drawn one frame at a time, when it is needed.
        let (key, across, down) = match writer.look {
            Look::Sheet(_) => (id.to_owned(), COLUMNS, REACTIONS.len()),
            Look::Puppet(_) => (format!("{id} {row} {col}"), 1, 1),
        };
        if !self.textures.contains_key(&key) {
            let image = match &writer.look {
                Look::Sheet(png) => match sheet(png) {
                    Ok(image) => image,
                    Err(_) => return,
                },
                Look::Puppet(puppet) => {
                    let smokes = writer.profile.pause == Pause::Smoke;
                    picture(puppet.frame(row, col, smokes))
                }
            };
            let options = egui::TextureOptions::NEAREST;
            self.textures
                .insert(key.clone(), ui.ctx().load_texture(&key, image, options));
        }
        let (row, col) = (row % down, col % across);
        let texture = &self.textures[&key];
        let part = |from: f32, to: f32, drop: f32| {
            let y = |line: f32| rect.top() + rect.height() * line / TALL;
            let u = |col: usize| col as f32 / across as f32;
            let v = |line: f32| (row as f32 + line / TALL) / down as f32;
            ui.painter().image(
                texture.id(),
                egui::Rect::from_min_max(
                    egui::pos2(rect.left(), y(from + drop)),
                    egui::pos2(rect.right(), y(to + drop)),
                ),
                egui::Rect::from_min_max(
                    egui::pos2(u(col), v(from)),
                    egui::pos2(u(col + 1), v(to)),
                ),
                egui::Color32::WHITE,
            );
        };
        if breath.is_some_and(|(down, _)| down) {
            part(WAIST, TALL, 0.);
            part(0., WAIST, 1.);
        } else {
            part(0., TALL, 0.);
        }
        let next = [wait, breath.map_or(0, |(_, wait)| wait)];
        if let Some(wait) = next.into_iter().filter(|wait| *wait > 0).min() {
            ui.ctx().request_repaint_after(Duration::from_millis(wait));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seats_meet_at_their_edges_and_include_the_name() {
        for scale in [0.5, 1., 2.] {
            let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(96., 76.) * scale);
            let first = seat(rect);
            let next = seat(rect.translate(egui::vec2(84. * scale, 0.)));
            assert_eq!(first.right(), next.left());
            assert_eq!(first.top(), rect.top());
            assert_eq!(first.bottom(), rect.bottom() + 20.);
        }
    }

    #[test]
    fn facepalm_repaints_at_the_cut_even_between_frames() {
        assert_eq!(frame(3690, Some(Facepalm), false, None, false).2, 10);
        assert_eq!(
            frame(3700, Some(Facepalm), false, None, false).0,
            Idle as usize
        );
    }

    #[test]
    fn every_pose_keeps_moving_and_milestones_play_once() {
        for row in 0..REACTIONS.len() {
            for t in (0..8000).step_by(37) {
                let (r, col, wait) = frame(t, None, false, Some(row), false);
                assert_eq!(r, row);
                assert!(col < COLUMNS && wait > 0);
            }
        }
        for (ms, pose) in [
            (0, Keep),
            (800, Shiny),
            (2800, Hopeful),
            (6800, Idle),
            (15800, Nervous),
            (30800, Coffee),
            (50800, Bored),
            (70800, Smoke),
            (90800, Nap),
            (100000, Nap),
        ] {
            assert_eq!(frame(ms, Some(Keep), true, None, false).0, pose as usize);
            assert_eq!(frame(ms, Some(Keep), true, None, true), (0, 0, 0));
        }
        assert_eq!(frame(70000, None, false, None, false).0, Smoke as usize);
        assert_eq!(frame(78000, None, false, None, false).0, Idle as usize);
        assert_eq!(frame(7400, None, false, None, false).1, 9);
        // Asleep for an hour, still snoring. Nothing moves when motion is reduced.
        let hour = 3_600_000;
        let asleep: std::collections::BTreeSet<_> = (0..6000)
            .step_by(100)
            .map(|t| frame(hour + t, None, false, None, false))
            .map(|(row, col, _)| (row, col))
            .collect();
        assert_eq!(asleep.len(), COLUMNS);
        assert!(asleep.iter().all(|(row, _)| *row == Nap as usize));
        assert_eq!(frame(hour, None, false, None, true).2, 0);
    }

    /// A frame changes, or the body breathes, in every pose of every built-in writer.
    #[test]
    fn no_pose_is_a_still_picture() {
        for writer in &Cast::default().writers {
            let whole = match &writer.look {
                Look::Sheet(png) => Some(sheet(png).unwrap()),
                Look::Puppet(_) => None,
            };
            let look_at = |row: usize, col: usize| match &writer.look {
                Look::Sheet(_) => {
                    let image = whole.as_ref().unwrap();
                    (0..76)
                        .flat_map(|y| (0..96).map(move |x| (col * 96 + x, row * 76 + y)))
                        .map(|at| image[at])
                        .collect::<Vec<_>>()
                }
                Look::Puppet(puppet) => picture(puppet.frame(row, col, true)).pixels().to_vec(),
            };
            for (row, name) in REACTIONS.iter().enumerate() {
                let mut seen = BTreeMap::new();
                let mut look = |t: u64| {
                    let (row, col, _) = frame(t, None, false, Some(row), false);
                    let pixels = seen.entry(col).or_insert_with(|| look_at(row, col)).clone();
                    (pixels, breath(row, t, false).map(|b| b.0))
                };
                let first = look(0);
                let moves = (0..5000).step_by(100).any(|t| look(t) != first);
                assert!(moves, "{} {name}", writer.profile.id);
                assert!(breath(row, 3000, true).is_none());
            }
        }
    }

    #[test]
    fn writer_files_are_data_only_and_bounded() {
        let mut cast = Cast::default();
        assert_eq!(cast.writers.len(), ideate::team::cast().len());
        let root = std::env::temp_dir().join(format!("ideate-packs-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let file = root.join("test.json");
        let profile =
            r#"{"id":"test","name":"Test","focus":"tools","story":"One story","prefer":"data"}"#;
        std::fs::write(&file, profile.replace("test", "../test")).unwrap();
        assert!(cast.add(&file).is_err());
        std::fs::write(&file, profile).unwrap();
        std::fs::write(file.with_extension("png"), b"not an image").unwrap();
        assert!(cast.add(&file).is_err());
        let Look::Sheet(png) = &cast.writers[0].look else {
            panic!("Glitch has a sheet")
        };
        std::fs::write(file.with_extension("png"), png).unwrap();
        cast.add(&file).unwrap();
        assert!(cast.add(&file).is_err());
        cast.selected = "test".into();
        assert_eq!(cast.preference(), "data");
        std::fs::remove_dir_all(root).unwrap();
    }
}
