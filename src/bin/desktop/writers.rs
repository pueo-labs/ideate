//! Presentation only. The sprite clock never advances the idea generator.
use super::{decode_preview, egui, read_bounded};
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

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    id: String,
    name: String,
    focus: String,
    #[serde(default)]
    prefer: String,
    story: String,
}

struct Writer {
    profile: Profile,
    png: std::borrow::Cow<'static, [u8]>,
}

impl Writer {
    fn image(&self) -> Result<egui::ColorImage, String> {
        decode_preview(&self.png)
            .filter(|image| image.resolution() == SIZE)
            .ok_or_else(|| "Expected a 1920 by 1596 writer PNG".into())
    }
}

pub(super) struct Cast {
    writers: Vec<Writer>,
    pub selected: String,
    textures: BTreeMap<String, egui::TextureHandle>,
    start: Instant,
    event: Option<Pose>,
    preview: Option<usize>,
}

impl Default for Cast {
    fn default() -> Self {
        let profiles: Vec<Profile> =
            serde_json::from_str(include_str!("../../../assets/writers/registry.json"))
                .expect("writer registry");
        let writers = profiles
            .into_iter()
            .map(|profile| {
                let png: &[u8] = match profile.id.as_str() {
                    "glitch" => include_bytes!("../../../assets/writers/glitch.png"),
                    "sterling" => include_bytes!("../../../assets/writers/sterling.png"),
                    "morse" => include_bytes!("../../../assets/writers/morse.png"),
                    "riff" => include_bytes!("../../../assets/writers/riff.png"),
                    _ => unreachable!("missing embedded sprite sheet"),
                };
                Writer {
                    profile,
                    png: png.into(),
                }
            })
            .collect();
        Self {
            writers,
            selected: default_id(),
            textures: BTreeMap::new(),
            start: Instant::now(),
            event: Some(Wave),
            preview: None,
        }
    }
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
            return animated(pose as usize, time);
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

impl Cast {
    pub fn preference(&self) -> String {
        self.writers
            .iter()
            .find(|w| w.profile.id == self.selected)
            .map(|w| w.profile.prefer.clone())
            .unwrap_or_default()
    }
    pub fn add(&mut self, path: &Path) -> Result<(), String> {
        let profile: Profile =
            serde_json::from_slice(&read_bounded(path, 8192)?).map_err(|e| e.to_string())?;
        if (ideate::Filter {
            prefer: profile.prefer.clone(),
            ..Default::default()
        })
        .check()
        .is_err()
            || !(1..=40).contains(&profile.id.len())
            || !profile
                .id
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
            || self.writers.iter().any(|w| w.profile.id == profile.id)
            || [&profile.name, &profile.focus, &profile.story]
                .iter()
                .any(|s| s.trim().is_empty() || s.contains(char::is_control))
            || profile.name.chars().count() > 24
            || profile.focus.chars().count() > 80
            || profile.story.chars().count() > 500
        {
            return Err("Invalid writer profile or duplicate id".into());
        }
        let writer = Writer {
            profile,
            png: read_bounded(&path.with_extension("png"), 4 * 1024 * 1024)?.into(),
        };
        writer.image()?;
        self.writers.push(writer);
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
    pub fn controls(&mut self, ui: &mut egui::Ui, influence: &mut bool, reduced: bool) {
        ui.strong("Choose a writer");
        self.choose(ui);
        if self.selected.is_empty() {
            ui.weak("The writer and their influence are both off.");
        } else {
            ui.horizontal(|ui| {
                ui.allocate_ui(egui::vec2(96., 76.), |ui| self.show(ui, false, reduced));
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
            ui.checkbox(influence, "Writer influences every roll");
            ui.weak("A small bias within your filters. Switch it off to keep just the character.");
            ui.separator();
            ui.strong("Try a reaction");
            ui.horizontal_wrapped(|ui| {
                for (row, name) in REACTIONS.iter().enumerate() {
                    if ui.button(*name).clicked() {
                        self.react(None);
                        self.preview = Some(row);
                    }
                }
            });
        }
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
        let now = frame(elapsed, self.event, shiny, self.preview, reduced);
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
        let id = self.selected.clone();
        self.sprite(ui, &id, now, breath(now.0, elapsed, reduced), rect);
        let writer = self.writers.iter().find(|w| w.profile.id == id).unwrap();
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Image, true, &writer.profile.name)
        });
        response.on_hover_text(&writer.profile.focus);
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
        pose: Pose,
        late: u64,
        reduced: bool,
        rect: egui::Rect,
    ) -> egui::Response {
        let elapsed = self.start.elapsed().as_millis() as u64 + late;
        let now = frame(elapsed, None, false, Some(pose as usize), reduced);
        self.sprite(ui, id, now, breath(now.0, elapsed, reduced), rect);
        let response = ui.interact(rect, ui.scope_id().with(id), egui::Sense::click());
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
    fn sprite(
        &mut self,
        ui: &egui::Ui,
        id: &str,
        (row, col, wait): (usize, usize, u64),
        breath: Option<(bool, u64)>,
        rect: egui::Rect,
    ) {
        if !self.textures.contains_key(id) {
            let writer = self.writers.iter().find(|w| w.profile.id == id);
            let Some(Ok(image)) = writer.map(Writer::image) else {
                return;
            };
            let options = egui::TextureOptions::NEAREST;
            self.textures
                .insert(id.into(), ui.ctx().load_texture(id, image, options));
        }
        let texture = &self.textures[id];
        let part = |from: f32, to: f32, drop: f32| {
            let y = |line: f32| rect.top() + rect.height() * line / TALL;
            let u = |col: usize| col as f32 / COLUMNS as f32;
            let v = |line: f32| (row as f32 + line / TALL) / REACTIONS.len() as f32;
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
            let image = writer.image().unwrap();
            for (row, name) in REACTIONS.iter().enumerate() {
                let look = |t: u64| {
                    let (row, col, _) = frame(t, None, false, Some(row), false);
                    let pixels: Vec<_> = (0..76)
                        .flat_map(|y| (0..96).map(move |x| (col * 96 + x, row * 76 + y)))
                        .map(|at| image[at])
                        .collect();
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
        for w in &cast.writers {
            assert!(w.image().is_ok());
        }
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
        std::fs::write(file.with_extension("png"), &cast.writers[0].png).unwrap();
        cast.add(&file).unwrap();
        assert!(cast.add(&file).is_err());
        cast.selected = "test".into();
        assert_eq!(cast.preference(), "data");
        std::fs::remove_dir_all(root).unwrap();
    }
}
