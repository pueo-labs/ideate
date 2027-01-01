#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(feature = "local-ai")]
#[path = "desktop/agent_run.rs"]
mod agent_run;
#[cfg(feature = "local-ai")]
#[path = "desktop/attachments.rs"]
mod attachments;
#[path = "desktop/dice.rs"]
mod dice;
#[path = "desktop/emotes.rs"]
mod emotes;
#[path = "desktop/idea_card.rs"]
mod idea_card;
#[path = "desktop/kitchen.rs"]
mod kitchen;
#[cfg(feature = "local-ai")]
#[path = "desktop/local_panel.rs"]
mod local_panel;
#[cfg(feature = "local-ai")]
#[path = "desktop/personalize.rs"]
mod personalize;
#[cfg(feature = "local-ai")]
#[path = "desktop/revision.rs"]
mod revision;
#[cfg(all(windows, feature = "local-ai"))]
#[path = "desktop/speech.rs"]
mod speech;
#[cfg(feature = "local-ai")]
#[path = "desktop/team_panel.rs"]
mod team_panel;
#[path = "desktop/writers.rs"]
mod writers;
use idea_card::{Bench, Page, Sheet};
use writers::Pose;

use eframe::egui::{
    self, Button, Color32, Frame, Key, RichText, Stroke, ThemePreference, Ui, vec2,
};
use ideate::{
    Card, Filter, Session, display_name,
    later::{self, Later},
    routes,
};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    ffi::OsString,
    io::Read,
    path::{Path, PathBuf},
};

fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let meta = path.symlink_metadata().map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.len() > limit {
        return Err("Expected a bounded regular file".into());
    }
    let mut data = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(limit + 1).read_to_end(&mut data))
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > limit {
        return Err("File exceeds size limit".into());
    }
    Ok(data)
}

// Keep at most one raw card in memory, even for a long overnight run.
struct Batch {
    dir: PathBuf,
    ranked: Option<Vec<Card>>,
    count: usize,
    index: usize,
    current: Result<Option<Card>, String>,
    // Some for a batch Keep, None for a removal in Collection. Skip is navigation.
    history: VecDeque<Option<usize>>,
}

impl Batch {
    fn from_args(mut args: impl Iterator<Item = OsString>) -> Result<Option<Self>, String> {
        let mut dir = None;
        let mut finalists = false;
        const USAGE: &str = "Use ideate-desktop --batch PATH [--finalists]";
        while let Some(arg) = args.next() {
            if arg == "--batch" && dir.is_none() {
                let path = args
                    .next()
                    .filter(|v| !v.is_empty() && v != "--finalists")
                    .ok_or(USAGE)?;
                dir = Some(PathBuf::from(path));
            } else if arg == "--finalists" && !finalists {
                finalists = true;
            } else {
                return Err(USAGE.into());
            }
        }
        let Some(dir) = dir else {
            return if finalists {
                Err(USAGE.into())
            } else {
                Ok(None)
            };
        };
        let mut ranked = finalists.then(|| ideate::finalists(&dir)).transpose()?;
        if let Some(cards) = &mut ranked {
            // Once the workshop has been over them, the best comes first.
            let picks: Vec<serde_json::Value> =
                read_bounded(&dir.join("previews").join("picks.json"), 4 * 1024 * 1024)
                    .ok()
                    .and_then(|data| serde_json::from_slice(&data).ok())
                    .unwrap_or_default();
            let place = |card: &Card| {
                picks
                    .iter()
                    .position(|pick| pick["parent"] == card.id.as_str())
            };
            cards.sort_by_key(|card| place(card).unwrap_or(usize::MAX));
        }
        let count = if let Some(cards) = &ranked {
            cards.len()
        } else {
            #[derive(serde::Deserialize)]
            struct Manifest {
                count: usize,
            }
            serde_json::from_slice::<Manifest>(&read_bounded(&dir.join("manifest.json"), 65536)?)
                .map_err(|e| e.to_string())?
                .count
        };
        if count == 0 {
            return Err("The batch is empty".into());
        }
        let mut review = Self {
            dir,
            ranked,
            count,
            index: 0,
            current: Ok(None),
            history: VecDeque::new(),
        };
        review.seek(0);
        review.current.as_ref().map_err(Clone::clone)?;
        Ok(Some(review))
    }
    fn seek(&mut self, index: usize) {
        self.index = index.min(self.count);
        self.current = if self.index == self.count {
            Ok(None)
        } else if let Some(cards) = &self.ranked {
            Ok(Some(cards[self.index].clone()))
        } else {
            ideate::batch_card(&self.dir, self.index).map(Some)
        };
    }
    fn remember(&mut self, index: Option<usize>) {
        if self.history.len() == 10 {
            self.history.pop_front();
        }
        self.history.push_back(index);
    }
    fn act(&mut self, session: &mut Session, action: Action) -> Result<&'static str, String> {
        match action {
            Action::Keep => {
                let card = self
                    .current
                    .as_ref()
                    .map_err(Clone::clone)?
                    .as_ref()
                    .ok_or("Batch complete")?;
                session.keep_card(card.clone())?;
                self.remember(Some(self.index));
                self.seek(self.index + 1);
                Ok("Saved to Collection")
            }
            Action::Delete => {
                if !matches!(self.current, Ok(Some(_))) {
                    return Err("No card to skip".into());
                }
                self.seek(self.index + 1);
                Ok("Skipped")
            }
            Action::Previous => {
                self.seek(self.index.saturating_sub(1));
                Ok("")
            }
            Action::Remove(index) => {
                session.remove(index)?;
                self.remember(None);
                Ok("Removed from Collection")
            }
            Action::Undo => {
                session.undo()?;
                if let Some(Some(index)) = self.history.pop_back() {
                    self.seek(index);
                }
                Ok("Decision undone")
            }
            _ => Err("This batch has a fixed set of cards".into()),
        }
    }
}

fn decode_preview(bytes: &[u8]) -> Option<egui::ColorImage> {
    // PNG signature and mandatory first IHDR chunk. Bound dimensions before allocating pixels.
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR") {
        return None;
    }
    let width = u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?);
    let height = u32::from_be_bytes(bytes.get(20..24)?.try_into().ok()?);
    if !(1..=2048).contains(&width) || !(1..=2048).contains(&height) {
        return None;
    }
    let image = eframe::icon_data::from_png_bytes(bytes).ok()?;
    Some(egui::ColorImage::from_rgba_unmultiplied(
        [width as usize, height as usize],
        &image.rgba,
    ))
}

fn critique(data: &[u8], id: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_slice(data).ok()?;
    if v.get("parent").is_some_and(|p| p.as_str() != Some(id)) {
        return None;
    }
    let text = v.get("text")?.as_str()?.trim();
    (!text.is_empty() && text.len() <= 64 * 1024).then(|| text.to_owned())
}

type Stamp = Option<(u64, std::time::SystemTime)>;

#[derive(Default)]
struct Preview {
    directory: Option<PathBuf>,
    key: Option<(String, Stamp, Stamp)>,
    image: Option<egui::TextureHandle>,
    text: Option<String>,
    sheet: Option<Sheet>,
    value: Option<serde_json::Value>,
}
impl Preview {
    fn load(&mut self, ui: &mut Ui, id: &str) {
        let Some(dir) = &self.directory else { return };
        if id.is_empty()
            || id.len() > 128
            || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            self.key = None;
            self.image = None;
            self.text = None;
            self.sheet = None;
            self.value = None;
            return;
        }
        let png = dir.join(format!("{id}.png"));
        let json = dir.join(format!("{id}.json"));
        let stamp = |p: &Path| -> Stamp {
            let m = p.symlink_metadata().ok()?;
            if !m.is_file() {
                return None;
            }
            Some((m.len(), m.modified().ok()?))
        };
        let key = (id.to_owned(), stamp(&png), stamp(&json));
        if self.key.as_ref() != Some(&key) {
            self.image = key
                .1
                .and_then(|_| read_bounded(&png, 8 * 1024 * 1024).ok())
                .and_then(|bytes| decode_preview(&bytes))
                .map(|image| {
                    ui.ctx()
                        .load_texture(id, image, egui::TextureOptions::LINEAR)
                });
            let notes = key.2.and_then(|_| read_bounded(&json, 256 * 1024).ok());
            self.text = notes.as_ref().and_then(|bytes| critique(bytes, id));
            self.value = notes
                .filter(|_| self.text.is_some())
                .and_then(|bytes| serde_json::from_slice(&bytes).ok());
            self.sheet = self.value.clone().and_then(Sheet::new);
            self.key = Some(key);
        }
    }

    fn show(&self, ui: &mut Ui) {
        if let Some(image) = &self.image {
            ui.add(
                egui::Image::new(image)
                    .max_size(vec2(ui.available_width(), 220.))
                    .corner_radius(8)
                    .alt_text("Concept preview"),
            );
            ui.weak("Concept preview");
        }
        // A write-up is the reason to come back to a card, so it is not tucked away.
        if let Some(text) = &self.text
            && text.contains("\n\nThe full ")
        {
            ui.separator();
            ui.strong("From the workshop");
            ui.weak("Nobody has checked it yet");
            ui.add_space(6.);
            written(ui, text);
        } else if let Some(text) = &self.text
            && show_more(ui, ("critique", &self.key), "Saved AI notes (unverified)")
        {
            ui.label(text);
        }
    }
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (family, paths) in [
        (
            egui::FontFamily::Proportional,
            [
                "C:/Windows/Fonts/segoeui.ttf",
                "/System/Library/Fonts/Supplemental/Arial.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            ],
        ),
        (
            egui::FontFamily::Name("headline".into()),
            [
                "C:/Windows/Fonts/seguisb.ttf",
                "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            ],
        ),
    ] {
        let path = paths[if cfg!(windows) {
            0
        } else if cfg!(target_os = "macos") {
            1
        } else {
            2
        }];
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(path.into(), egui::FontData::from_owned(bytes).into());
            let mut list = fonts.families[&egui::FontFamily::Proportional].clone();
            list.insert(0, path.into());
            fonts.families.insert(family, list);
        }
    }
    ctx.set_fonts(fonts);
}

fn headline(ui: &Ui, text: &str, size: f32) -> RichText {
    if ui.style().text_styles[&egui::TextStyle::Body].family == egui::FontFamily::Monospace {
        return RichText::new(text)
            .monospace()
            .size(size * 0.9)
            .color(ui.visuals().hyperlink_color);
    }
    let family = egui::FontFamily::Name("headline".into());
    let label = RichText::new(text).size(size);
    if ui.fonts(|fonts| fonts.families().contains(&family)) {
        label.family(family)
    } else {
        label.strong()
    }
}

fn main() -> eframe::Result {
    let mark = eframe::icon_data::from_png_bytes(include_bytes!("../../assets/mark.png"))
        .expect("embedded Ideate mark must be a valid PNG");
    let pixels = egui::ColorImage::from_rgba_unmultiplied(
        [mark.width as usize, mark.height as usize],
        &mark.rgba,
    );
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(mark)
            .with_inner_size([1120., 820.])
            .with_min_inner_size([420., 380.]),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Ideate",
        options,
        Box::new(move |cc| {
            install_fonts(&cc.egui_ctx);
            let session = Session::open().map_err(std::io::Error::other)?;
            let mut app = Desktop::new(session);
            cc.egui_ctx.set_theme(app.mode);
            app.batch =
                Batch::from_args(std::env::args_os().skip(1)).map_err(std::io::Error::other)?;
            app.preview.directory = std::env::var_os("IDEATE_PREVIEWS")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
                .or_else(|| app.batch.as_ref().map(|b| b.dir.join("previews")))
                .or_else(|| ideate::home().ok().map(|home| home.join("previews")));
            #[cfg(feature = "local-ai")]
            app.local.set_directory(app.preview.directory.clone());
            app.logo = Some(cc.egui_ctx.load_texture(
                "Ideate",
                pixels,
                egui::TextureOptions::LINEAR,
            ));
            if let Some(path) = std::env::var_os("IDEATE_PALETTE") {
                match read_palette(path.into()) {
                    Ok(palette) => {
                        app.custom = Some(palette);
                        app.palette = palette;
                    }
                    Err(error) => app.notice = format!("Could not load local palette. {error}"),
                }
            }
            app.cast = writers::Cast::open(&ideate::home().map_err(std::io::Error::other)?);
            #[cfg(feature = "local-ai")]
            app.seat_team();
            if let Some(path) = std::env::var_os("IDEATE_WRITER")
                && let Err(error) = app.cast.add(Path::new(&path))
            {
                app.notice = format!("Could not load writer. {error}");
            }
            app.kitchen.open = app.batch.is_none();
            app.later = Later::open(&ideate::home().map_err(std::io::Error::other)?);
            #[cfg(feature = "local-ai")]
            {
                app.local.faded = app.later.faded();
            }
            app.start_clocks();
            if let Some(note) = app.session.recovered.take() {
                app.notice = note;
            }
            app.settings = Some(
                ideate::home()
                    .map_err(std::io::Error::other)?
                    .join("appearance.json"),
            );
            app.welcome = app.batch.is_none()
                && app.settings.as_ref().is_some_and(|path| {
                    !path.exists() && !path.with_file_name("collection.json").exists()
                });
            if let Err(error) = app.restore_appearance(&cc.egui_ctx) {
                app.notice = format!("Could not restore appearance. {error}");
            }
            #[cfg(feature = "local-ai")]
            if app.local.wanted && app.batch.is_none() {
                app.local.begin(&cc.egui_ctx);
            }
            #[cfg(feature = "local-ai")]
            if !app.local.wanted {
                app.kitchen.open = false;
            }
            Ok(Box::new(app))
        }),
    );
    #[cfg(feature = "local-ai")]
    {
        ideate::studio::stop();
        ideate::connect::stop();
    }
    result
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Palette {
    #[default]
    Neutral,
    Paper,
    Graphite,
    Green,
    Amber,
    Indigo,
    Madder,
    Violet,
    Custom {
        light: [u32; 4],
        dark: [u32; 4],
    },
}

const MODES: [(ThemePreference, &str); 3] = [
    (ThemePreference::System, "System"),
    (ThemePreference::Light, "Light"),
    (ThemePreference::Dark, "Dark"),
];
const PALETTES: [(Palette, &str); 8] = [
    (Palette::Neutral, "Neutral"),
    (Palette::Paper, "Paper"),
    (Palette::Graphite, "Graphite"),
    (Palette::Green, "Green glow"),
    (Palette::Amber, "Amber"),
    (Palette::Indigo, "Indigo & Grenadine"),
    (Palette::Madder, "Madder & Fawn"),
    (Palette::Violet, "Violet & Ocher"),
];

#[derive(Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct WriterMix {
    wide: bool,
    favorites: String,
    exclude: String,
}

#[derive(serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Appearance {
    #[serde(default)]
    other_writers: BTreeMap<String, WriterMix>,
    #[serde(default)]
    favorites: String,
    #[serde(default)]
    exclude: String,
    #[serde(default)]
    wide: bool,
    #[serde(default)]
    influence: bool,
    /// AI was on when the app closed, so connect again next time.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    ai: bool,
    /// Somebody switched AI off, so nothing starts by itself.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    ai_off: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    model: String,
    /// The writers only work when asked.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    on_break: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    no_art: bool,
    /// What the ideas should be about, in their own words.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    likes: String,
    /// The language finished ideas are written in. Empty means English.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    language: String,
    // Read old profiles without keeping the retired switch.
    #[serde(default, skip_serializing, rename = "smoke")]
    legacy_smoke: bool,
    #[serde(default = "writers::default_id")]
    writer: String,
    #[serde(default)]
    mode: String,
    #[serde(default)]
    palette: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    local_colors: Option<serde_json::Value>,
    #[serde(default)]
    reduced_motion: bool,
    #[serde(default)]
    hide_mascots: bool,
    #[serde(default)]
    agent_minutes: u8,
}

impl Appearance {
    fn store(&self, path: &Path) -> std::io::Result<()> {
        use std::{fs, io::Write};
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let bytes = serde_json::to_vec_pretty(self)?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut file = fs::File::create_new(&tmp)?;
        let write = file.write_all(&bytes).and_then(|_| file.sync_all());
        drop(file);
        let result = write.and_then(|_| fs::rename(&tmp, path));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result
    }
}

fn rgb(value: u32) -> Color32 {
    Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

fn contrast(a: Color32, b: Color32) -> f32 {
    fn luminance(color: Color32) -> f32 {
        let [r, g, b, _] = egui::Rgba::from(color).to_array();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn read_palette(path: std::path::PathBuf) -> Result<Palette, String> {
    parse_palette(&read_bounded(&path, 4096)?)
}

fn parse_palette(data: &[u8]) -> Result<Palette, String> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Pair {
        light: [String; 4],
        dark: [String; 4],
    }

    fn colors(values: [String; 4]) -> Result<[u32; 4], String> {
        let mut out = [0; 4];
        for (slot, s) in out.iter_mut().zip(values) {
            let hex = s.strip_prefix('#').ok_or("Expected #RRGGBB colors")?;
            if hex.len() != 6 || !hex.bytes().all(|ch| ch.is_ascii_hexdigit()) {
                return Err("Expected #RRGGBB colors".into());
            }
            *slot = u32::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
        }
        let [canvas, surface, ink, accent] = out.map(rgb);
        for bg in [canvas, surface] {
            if [ink, accent, ink.lerp_to_gamma(surface, 0.30)]
                .into_iter()
                .any(|fg| contrast(fg, bg) < 4.5)
            {
                return Err("Text contrast must be at least 4.5 to 1.".into());
            }
        }
        Ok(out)
    }
    if data.len() > 4096 {
        return Err("Palette exceeds 4096 bytes.".into());
    }
    let p: Pair = serde_json::from_slice(data).map_err(|e| e.to_string())?;
    Ok(Palette::Custom {
        light: colors(p.light)?,
        dark: colors(p.dark)?,
    })
}

impl Palette {
    fn colors(self, dark: bool) -> [Color32; 4] {
        // Canvas, surface, ink, accent. Each Wada pair reverses roles in dark mode.
        match (self, dark) {
            (Self::Neutral, false) => [0xffffff, 0xf8f8f8, 0x191919, 0x191919],
            (Self::Neutral, true) => [0x171717, 0x202020, 0xf4f4f4, 0xf4f4f4],
            (Self::Indigo, false) => [0xfff8f6, 0xffffff, 0x051230, 0x051230],
            (Self::Indigo, true) => [0x051230, 0x101f40, 0xfff7f4, 0xf48067],
            (Self::Madder, false) => [0xfbf4f1, 0xfffbfa, 0x321f2e, 0x4e1d4c],
            (Self::Madder, true) => [0x271527, 0x361d35, 0xfff6f2, 0xd1b0a7],
            (Self::Violet, false) => [0xfffaf0, 0xfffdf8, 0x291f42, 0x4f4086],
            (Self::Violet, true) => [0x1d1931, 0x292340, 0xfaf7ff, 0xe2b540],
            (Self::Paper, false) => [0xf3ede3, 0xfffbf2, 0x34271b, 0x984522],
            (Self::Paper, true) => [0x211b17, 0x2d2620, 0xfff4db, 0xf5b584],
            (Self::Graphite, false) => [0xeff1f6, 0xfcfdff, 0x1e273b, 0x3a53a0],
            (Self::Graphite, true) => [0x12151d, 0x1e2330, 0xe7edf9, 0xabc0ff],
            (Self::Green, false) => [0xffffff, 0xf7f7f7, 0x09210e, 0x00651b],
            (Self::Green, true) => [0x07110c, 0x101d15, 0xa0efab, 0x87f49e],
            (Self::Amber, false) => [0xf9f3e4, 0xfffcf1, 0x271d11, 0x784511],
            (Self::Amber, true) => [0x140f06, 0x21190c, 0xffcc7c, 0xffbd5a],
            (Self::Custom { light, .. }, false) => light,
            (Self::Custom { dark, .. }, true) => dark,
        }
        .map(rgb)
    }

    fn effective_mode(self, preference: ThemePreference) -> ThemePreference {
        match self {
            Self::Neutral | Self::Custom { .. } => preference,
            Self::Paper | Self::Madder => ThemePreference::Light,
            _ => ThemePreference::Dark,
        }
    }

    fn crt(self, dark: bool) -> bool {
        dark && matches!(self, Self::Green | Self::Amber)
    }

    fn apply(self, ui: &mut Ui) {
        let ui_dark = match self.effective_mode(ThemePreference::System) {
            ThemePreference::System => ui.visuals().dark_mode,
            ThemePreference::Dark => true,
            ThemePreference::Light => false,
        };
        let [canvas, surface, ink, accent] = self.colors(ui_dark);
        let style = ui.style_mut();
        style.spacing.item_spacing = vec2(10., 9.);
        style.spacing.button_padding = vec2(12., 7.);
        style.spacing.interact_size.y = 30.;
        let font = if self.crt(ui_dark) {
            egui::FontId::monospace
        } else {
            egui::FontId::proportional
        };
        style.text_styles.insert(egui::TextStyle::Body, font(15.));
        style.text_styles.insert(egui::TextStyle::Button, font(14.));
        let v = &mut style.visuals;
        v.dark_mode = ui_dark;
        v.panel_fill = canvas;
        v.window_fill = surface;
        v.override_text_color = Some(ink);
        v.hyperlink_color = accent;
        v.weak_text_color = Some(ink.lerp_to_gamma(surface, 0.30));
        v.selection.bg_fill = canvas.lerp_to_gamma(accent, 0.09);
        v.window_corner_radius = 16.into();
        v.window_stroke = Stroke::new(1., canvas.lerp_to_gamma(ink, 0.12));
        for widget in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            widget.corner_radius = if self.crt(ui_dark) { 3 } else { 16 }.into();
            widget.weak_bg_fill = canvas.lerp_to_gamma(ink, 0.12);
            widget.fg_stroke.color = ink;
        }
        v.selection.stroke = Stroke::new(1.5, accent);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1., surface.lerp_to_gamma(ink, 0.16));
        v.widgets.active.fg_stroke.color = ink;
        v.widgets.inactive.weak_bg_fill = canvas.lerp_to_gamma(ink, 0.065);
        v.widgets.hovered.bg_stroke = v.selection.stroke;
        v.widgets.active.bg_stroke = v.selection.stroke;
    }
}

// Keep the original glyphs for crisp reading and accessibility. Each halo
// shares the shaped text and clip rect. Nothing moves between frames.
fn crt_finish(ui: &Ui) {
    let tint = ui.visuals().hyperlink_color;
    let screen = ui.clip_rect();
    let layer = ui.layer_id();
    ui.ctx().graphics_mut(|graphics| {
        let list = graphics.entry(layer);
        for i in 0..list.next_idx().0 {
            list.mutate_shape(egui::layers::ShapeIdx(i), |item| {
                let egui::Shape::Text(text) = &item.shape else {
                    return;
                };
                if !item.clip_rect.intersects(text.visual_bounding_rect()) {
                    return;
                }
                let mut shapes = Vec::with_capacity(17);
                for (radius, opacity) in [(3., 0.028), (1., 0.073)] {
                    for step in 0..8 {
                        let mut glow = text.clone();
                        glow.pos +=
                            egui::Vec2::angled(step as f32 * std::f32::consts::FRAC_PI_4) * radius;
                        glow.override_text_color = Some(tint);
                        glow.opacity_factor *= opacity;
                        shapes.push(egui::Shape::Text(glow));
                    }
                }
                shapes.push(item.shape.clone());
                item.shape = egui::Shape::Vec(shapes);
            });
        }
    });
    // Align the raster to physical pixels even at fractional desktop scaling.
    let pixel = 1. / ui.ctx().pixels_per_point();
    let painter = ui.painter();
    let rows = (screen.height() / (3. * pixel)).ceil() as usize;
    for row in 0..rows {
        let y = screen.top() + row as f32 * 3. * pixel;
        painter.rect_filled(
            egui::Rect::from_min_size(egui::pos2(screen.left(), y), vec2(screen.width(), pixel)),
            0,
            Color32::from_black_alpha(32),
        );
    }
    // A smooth falloff around the glass without a screen-sized texture.
    let mut mesh = egui::Mesh::default();
    const N: u32 = 16;
    for y in 0..=N {
        for x in 0..=N {
            let uv = vec2(x as f32, y as f32) / N as f32;
            let distance = (uv - vec2(0.5, 0.5)).length_sq();
            mesh.colored_vertex(
                screen.lerp_inside(uv),
                Color32::from_black_alpha((distance * distance * 300.) as u8),
            );
            if x < N && y < N {
                let i = y * (N + 1) + x;
                mesh.add_triangle(i, i + 1, i + N + 1);
                mesh.add_triangle(i + 1, i + N + 2, i + N + 1);
            }
        }
    }
    painter.add(mesh);
}

fn primary(ui: &mut Ui, title: &str) -> bool {
    let bg = ui.visuals().text_color();
    let text = RichText::new(title)
        .color(ui.visuals().window_fill)
        .strong();
    ui.add(
        Button::new(text)
            .fill(bg)
            .min_size(vec2(104., 38.))
            .corner_radius(20),
    )
    .on_hover_text(title)
    .clicked()
}

fn vote(ui: &mut Ui, like: bool) -> bool {
    let label = if like {
        "Save to Collection (K)"
    } else {
        "Pass (D)"
    };
    let response = ui.add(Button::new("").min_size(vec2(46., 42.)).corner_radius(21));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let center = response.rect.center();
    let point = |x: f32, y: f32| center + vec2(x, y) * if like { 1. } else { -1. };
    let stroke = Stroke::new(1.65, ui.visuals().text_color());
    let contour = [
        (-5., -2.),
        (-3., -3.),
        (0., -7.),
        (1., -10.),
        (3., -10.),
        (4., -8.),
        (3., -3.),
        (8., -3.),
        (9.5, -1.5),
        (8., 6.),
        (6., 8.),
        (-3., 8.),
        (-5., 7.),
    ];
    ui.painter().add(egui::Shape::closed_line(
        contour.map(|(x, y)| point(x, y)).to_vec(),
        stroke,
    ));
    ui.painter().rect_stroke(
        egui::Rect::from_two_pos(point(-10., -2.), point(-5., 8.)),
        1,
        stroke,
        egui::StrokeKind::Middle,
    );
    response.on_hover_text(label).clicked()
}

fn panel(ui: &Ui) -> Frame {
    Frame::new()
        .fill(ui.visuals().window_fill)
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .corner_radius(14)
        .inner_margin(if ui.available_width() < 520. { 16 } else { 28 })
}

fn tag(ui: &mut Ui, label: &str) -> egui::Response {
    ui.label(
        RichText::new(label.to_uppercase())
            .size(12.)
            .monospace()
            .color(ui.visuals().hyperlink_color),
    )
}

fn shiny(ui: &mut Ui) {
    let (area, _) = ui.allocate_exact_size(vec2(34., 20.), egui::Sense::hover());
    let color = ui.visuals().hyperlink_color;
    for (x, y, r) in [(7., 12., 4.), (18., 8., 7.), (29., 13., 3.)] {
        let center = area.min + vec2(x, y);
        for delta in [vec2(r * 0.8, 0.), vec2(0., r)] {
            ui.painter()
                .line_segment([center - delta, center + delta], Stroke::new(1.5, color));
        }
    }
    let said = tag(ui, "Shiny");
    announce(ui, &said);
}

/// Have a screen reader say this when it changes, without moving anybody's place.
fn announce(ui: &Ui, said: &egui::Response) {
    ui.ctx().accesskit_node_builder(said.id, |node| {
        node.set_live(egui::accesskit::Live::Polite);
    });
}

fn concept_lab(ui: &mut Ui, card: &Card) {
    let key = ui.make_persistent_id(("lab-study", &card.id));
    let options = [
        ("Dealt pair", "auto"),
        ("Picnic study", "peanut-butter,ants"),
        ("Night surf study", "surfing,vampires"),
    ];
    let mut index = ui.data(|d| d.get_temp::<usize>(key)).unwrap_or_default();
    if card.kind == "game"
        && matches!(card.family.as_str(), "grid" | "spatial")
        && card.filter.topic.is_empty()
    {
        ui.horizontal_wrapped(|ui| {
            for (i, (label, _)) in options.iter().enumerate() {
                ui.selectable_value(&mut index, i, *label);
            }
        });
        ui.data_mut(|d| d.insert_temp(key, index));
    }
    let lab = match card.lab(options[index].1) {
        Ok(report) => report,
        Err(message) => {
            ui.label(message);
            return;
        }
    };
    ui.weak(format!("Offline hypotheses · {}", lab.target));
    if lab.authored_study {
        ui.strong(format!(
            "Authored study · {} × {}",
            lab.ingredients[0].name, lab.ingredients[1].name
        ));
    }
    for direction in &lab.directions {
        ui.group(|ui| {
            ui.strong(format!("{} · {}", direction.name, direction.mode));
            ui.label(&direction.pitch);
            ui.weak(&direction.connection);
            ui.label(format!("Try it · {}", direction.experiment));
            ui.label(format!("Test · {}", direction.test));
        });
    }
    if let Some(reason) = &lab.omitted {
        ui.weak(reason);
    }
    if !lab.directions.is_empty() && ui.button("Copy offline directions").clicked() {
        ui.ctx().copy_text(lab.text());
    }
}

fn details(ui: &mut Ui, card: &Card, saved: Option<&serde_json::Value>) {
    let (built, warning) = card.resolve_build(saved);
    let card = &built;
    let short = card.is_seed();
    if short && saved.is_none() {
        ui.label(card.concept_goal());
    }
    if !short && !card.lens.trim().is_empty() {
        ui.strong("Creative lens");
        ui.label(&card.lens);
    }
    for (heading, text) in [
        ("Who it's for", &card.user),
        ("Why it works", &card.why),
        ("Start here", &card.slice),
        ("You'll know it works when", &card.test),
        ("Platform check", &card.route.test),
    ] {
        if text.trim().is_empty() {
            continue;
        }
        ui.strong(heading);
        ui.label(text);
    }
    if let Some(message) = warning {
        ui.strong(message);
    } else if let Some(why) = saved.and_then(|s| s["build"]["why"].as_str())
        && !why.is_empty()
    {
        ui.strong(format!("Why {}", display_name(&card.language)));
        ui.label(why);
    }
    ui.strong(format!("Requirements and tradeoffs · {}", card.route.id));
    for note in card.route.requires.iter().chain(&card.route.limits) {
        ui.label(note);
    }
    ui.strong("Sources");
    for url in &card.route.sources {
        // URLs remain selectable text. Browsing is always a separate action.
        ui.add(egui::Label::new(url).wrap().selectable(true));
    }
    ui.weak(&card.start);
    ui.weak(format!("Card {}  /  Seed {}", card.id, card.seed));
}

/// Notes arrive as paragraphs that start with a short label.
fn written(ui: &mut Ui, text: &str) {
    for part in text.split("\n\n") {
        match part.split_once(" · ") {
            Some((label, body)) if label.len() < 24 => {
                ui.strong(label);
                ui.label(body);
            }
            _ => {
                ui.label(part);
            }
        }
        ui.add_space(6.);
    }
}

fn show_more(ui: &mut Ui, key: impl std::hash::Hash + std::fmt::Debug, label: &str) -> bool {
    let id = ui.make_persistent_id(key);
    let mut open = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
    let caption = if open {
        format!("Hide {}", label.to_lowercase())
    } else {
        label.to_owned()
    };
    if ui.add(quiet(&caption)).clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(id, open));
    }
    open
}

fn angle_id(card: &Card) -> egui::Id {
    egui::Id::unique(("offline-angle", &card.id))
}

fn current_angle(ui: &Ui, card: &Card) -> usize {
    ui.data(|d| d.get_temp::<usize>(angle_id(card)).unwrap_or_default())
}

fn with_angle(ui: &Ui, card: &Card, text: String) -> String {
    let offset = current_angle(ui, card);
    if offset == 0 {
        text
    } else {
        text.replacen(&card.spark(), &card.angle(offset), 1)
    }
}

fn pitch(ui: &mut Ui, card: &Card, compact: bool) {
    let large = !compact && ui.available_width() > 480.;
    ui.label(headline(ui, &card.title, if large { 40. } else { 24. }));
    ui.horizontal_wrapped(|ui| {
        tag(ui, &card.tone);
        ui.weak(format!(
            "{}   /   {}   /   {}",
            display_name(&card.kind),
            display_name(&card.platform),
            display_name(&card.language)
        ));
        if card.shiny {
            shiny(ui);
        }
    });
    let size = if compact { 15. } else { 20. };
    // The title already says what it is and where. The rule is the news.
    if let Some(parts) = card.blocks() {
        let mut rule = parts.rule.to_owned();
        rule[..1].make_ascii_uppercase();
        ui.label(RichText::new(format!("{rule}.")).size(size));
        ui.add_space(6.);
        ui.weak(&card.lens)
            .on_hover_text("What the setting and the rule have in common");
        if let Some(limit) = parts.limit {
            ui.add_space(6.);
            ui.label(RichText::new(format!("Limit · {limit}")).italics());
        }
        if !compact {
            ui.add_space(20.);
        } else if show_more(ui, ("build", &card.id), "Build details and sources") {
            details(ui, card, None);
        }
        return;
    }
    if !card.concepts().is_empty() {
        let mut what = ideate::label(card).to_owned();
        what[..1].make_ascii_uppercase();
        ui.label(RichText::new(what).size(size));
        ui.label(
            RichText::new(card.angle(if compact { 0 } else { current_angle(ui, card) })).size(size),
        );
        if !compact {
            ui.add_space(20.);
        } else if show_more(ui, ("build", &card.id), "Build details and sources") {
            details(ui, card, None);
        }
        return;
    }
    let (concept, twist) = card.concept();
    ui.label(RichText::new(concept).size(size));
    if !card.product.is_empty() {
        ui.add_space(6.);
        ui.label(RichText::new(&card.product).size(if compact { 14. } else { 16. }));
    }
    if let Some(twist) = twist {
        ui.add_space(6.);
        ui.label(RichText::new(format!("Twist · {twist}")).italics());
    }
    if !compact {
        ui.add_space(20.);
    }
    if compact && show_more(ui, ("build", &card.id), "Build details and sources") {
        details(ui, card, None);
    }
}

fn toggle_csv(field: &mut String, entry: &str) {
    let mut values: BTreeSet<_> = field
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if !values.remove(entry) {
        values.insert(entry);
    }
    *field = values.into_iter().collect::<Vec<_>>().join(",");
}

fn picker<'a>(
    ui: &mut Ui,
    name: &str,
    field: &mut String,
    items: impl IntoIterator<Item = &'a str>,
    many: bool,
) {
    let mut combo = egui::ComboBox::from_label(name)
        .width(185.)
        .truncate()
        .selected_text(
            if field.is_empty() {
                "Any"
            } else {
                field.as_str()
            }
            .to_owned(),
        );
    if many {
        combo = combo.close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    }
    combo
        .show_ui(ui, |ui| {
            if ui.selectable_label(field.is_empty(), "Any").clicked() {
                field.clear();
            }
            for value in items.into_iter().collect::<BTreeSet<_>>() {
                if ui
                    .selectable_label(field.split(',').any(|entry| entry == value), value)
                    .clicked()
                {
                    if many {
                        toggle_csv(field, value);
                    } else {
                        *field = value.to_owned();
                    }
                }
            }
        })
        .response
        .on_hover_text(if field.is_empty() {
            "Any"
        } else {
            field.as_str()
        });
}

const RETRO_GROUPS: &[(&str, &[&str])] = &[
    ("Shuffle", &[""]),
    (
        "Consoles",
        &[
            "nes",
            "snes",
            "genesis",
            "n64",
            "master-system",
            "pc-engine",
        ],
    ),
    (
        "Handhelds",
        &[
            "game-boy",
            "game-boy-color",
            "gba",
            "nds",
            "game-gear",
            "lynx",
        ],
    ),
    (
        "Computers",
        &[
            "amiga",
            "c64",
            "classic-mac",
            "apple2",
            "atari-xl",
            "c128",
            "plus4",
            "pet",
            "spectrum",
            "msx",
            "amstrad-cpc",
        ],
    ),
];

fn quick_filters() -> [(&'static str, &'static str, Filter); 5] {
    let project = |kind: &str, capability: &str| Filter {
        kind: kind.into(),
        capability: capability.into(),
        ..Default::default()
    };
    [
        (
            "All ideas",
            "Clear filters and explore every category",
            Filter::default(),
        ),
        (
            "Games",
            "Games for phones, computers, the web and retro hardware",
            project("game", ""),
        ),
        (
            "Console games",
            "Console games. Exports require platform approval and a qualifying Unity license.",
            project("game", "console"),
        ),
        (
            "Native apps",
            "Apps built with native UI controls",
            project("app", "native-ui"),
        ),
        (
            "Cloud services",
            "Hosted services on managed cloud platforms",
            project("service", "managed"),
        ),
    ]
}

fn filters(ui: &mut Ui, draft: &mut Filter) -> bool {
    panel(ui)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.;
            ui.heading("Advanced filters");
            ui.horizontal_wrapped(|ui| {
                for (label, kind, runs, hint) in [
                    ("Business app", "app", "", "Apps for business tasks"),
                    (
                        "SaaS",
                        "service",
                        "cloud",
                        "A hosted service for businesses",
                    ),
                    ("Retro game", "game", "", "Games for classic hardware"),
                ] {
                    if ui.button(label).on_hover_text(hint).clicked() {
                        *draft = Filter {
                            kind: kind.into(),
                            topic: if kind == "game" {
                                String::new()
                            } else {
                                "business".into()
                            },
                            runs: runs.into(),
                            era: if kind == "game" {
                                "retro".into()
                            } else {
                                String::new()
                            },
                            ..Default::default()
                        };
                    }
                }
            });
            ui.collapsing("Choose two ingredients", |ui| {
                ui.weak("For the next card only. Type two IDs or pick suggestions.");
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut draft.pair)
                            .hint_text("running,gators")
                            .char_limit(128)
                            .desired_width(235.),
                    );
                    if ui.button("Clear pair").clicked() {
                        draft.pair.clear();
                    }
                });
                let (prefix, part) = draft
                    .pair
                    .rsplit_once(',')
                    .map_or((String::new(), draft.pair.clone()), |(a, b)| {
                        (format!("{a},"), b.to_owned())
                    });
                let query = part.to_ascii_lowercase().replace(' ', "-");
                ui.horizontal_wrapped(|ui| {
                    for c in ideate::ingredients()
                        .iter()
                        .filter(|c| {
                            c.id.contains(&query) && prefix.strip_suffix(',') != Some(c.id.as_str())
                        })
                        .take(5)
                    {
                        if ui.button(c.name).on_hover_text(c.world).clicked() {
                            draft.pair = format!(
                                "{prefix}{}{}",
                                c.id,
                                if prefix.is_empty() { "," } else { "" }
                            );
                        }
                    }
                });
            });
            let catalog = routes();
            picker(
                ui,
                "Kind",
                &mut draft.kind,
                catalog.iter().flat_map(|r| &r.kinds).map(String::as_str),
                false,
            );
            picker(
                ui,
                "What it's for (any)",
                &mut draft.topic,
                ideate::topics_for(&draft.kind),
                true,
            );
            picker(
                ui,
                "Platforms (all)",
                &mut draft.platform,
                catalog.iter().flat_map(|r| &r.targets).map(String::as_str),
                true,
            );
            picker(ui, "Runs", &mut draft.runs, ["local", "cloud"], false);
            picker(
                ui,
                "Start with",
                &mut draft.start,
                ["name", "stack", "platform", "language", "constraint"],
                false,
            );
            picker(
                ui,
                "Tone",
                &mut draft.tone,
                ["grounded", "twisted", "wild"],
                false,
            );
            picker(
                ui,
                "Project scope",
                &mut draft.scope,
                ["quick", "complex"],
                false,
            );
            picker(ui, "Era", &mut draft.era, ["modern", "retro"], false);
            picker(
                ui,
                "Family",
                &mut draft.family,
                [
                    "grid",
                    "arcade",
                    "spatial",
                    "narrative",
                    "data",
                    "utility",
                    "device",
                    "service",
                    "audio",
                    "sketch",
                ],
                false,
            );
            let language_filter = Filter {
                language: String::new(),
                ..draft.clone()
            };
            picker(
                ui,
                "Languages (any)",
                &mut draft.language,
                catalog
                    .iter()
                    .filter(|r| {
                        language_filter.lists(r)
                            || (r.id == "blood-cli"
                                && Filter {
                                    language: "blood".into(),
                                    ..language_filter.clone()
                                }
                                .lists(r))
                    })
                    .flat_map(|r| &r.languages)
                    .map(String::as_str),
                true,
            );
            let stack_filter = Filter {
                stack: String::new(),
                ..draft.clone()
            };
            picker(
                ui,
                "Stacks (any)",
                &mut draft.stack,
                catalog
                    .iter()
                    .filter(|r| {
                        stack_filter.lists(r)
                            || (r.id == "blood-cli"
                                && Filter {
                                    stack: r.id.clone(),
                                    ..stack_filter.clone()
                                }
                                .lists(r))
                    })
                    .map(|r| r.id.as_str()),
                true,
            );
            picker(
                ui,
                "Capabilities (all)",
                &mut draft.capability,
                catalog
                    .iter()
                    .flat_map(|r| &r.capabilities)
                    .map(String::as_str),
                true,
            );
            let candidates = catalog.iter().filter(|route| draft.matches(route)).count();
            if candidates == 0 {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    "No match. Clear a language, stack or platform with Any.",
                );
            } else {
                ui.weak(format!(
                    "{candidates} matching stacks before pitch and tone checks"
                ));
            }
            ui.horizontal_wrapped(|ui| {
                let apply = primary(ui, "Apply filters");
                if ui.button("Reset").clicked() {
                    *draft = Filter::default();
                }
                apply
            })
            .inner
        })
        .inner
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum Action {
    Previous,
    Keep,
    Delete,
    Undo,
    More,
    Filters,
    Apply,
    Remove(usize),
}

fn shortcut(key: Key, reviewing: bool) -> Option<Action> {
    match key {
        Key::U => Some(Action::Undo),
        Key::F if reviewing => Some(Action::Filters),
        Key::K if reviewing => Some(Action::Keep),
        Key::D if reviewing => Some(Action::Delete),
        Key::M if reviewing => Some(Action::More),
        _ => None,
    }
}

fn matches_search(card: &Card, query: &str, shiny_only: bool) -> bool {
    (!shiny_only || card.shiny)
        && (query.is_empty()
            || [
                &card.title,
                &card.lens,
                &card.premise,
                &card.id,
                &card.user,
                &card.language,
                &card.platform,
                &card.route.id,
                &card.tone,
            ]
            .into_iter()
            .chain(&card.route.kinds)
            .any(|s| s.to_lowercase().contains(query)))
}

fn active_card<'a>(
    session: &'a Session,
    batch: Option<&'a Batch>,
    hidden: bool,
) -> Option<&'a Card> {
    if hidden {
        return None;
    }
    match batch {
        Some(batch) => batch.current.as_ref().ok().and_then(Option::as_ref),
        None => Some(&session.current),
    }
}

fn settings_button(ui: &mut Ui) -> egui::Response {
    let response = ui.add(
        Button::new("")
            .min_size(vec2(34., 34.))
            .frame_when_inactive(false),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Settings"));
    let center = response.rect.center();
    let stroke = Stroke::new(1.6, ui.visuals().text_color());
    let mut outline = Vec::with_capacity(48);
    for tooth in 0..8 {
        for (offset, radius) in [
            (-0.38, 7.4),
            (-0.23, 7.6),
            (-0.16, 9.5),
            (0.16, 9.5),
            (0.23, 7.6),
            (0.38, 7.4),
        ] {
            let angle = tooth as f32 * std::f32::consts::FRAC_PI_4 + offset;
            outline.push(center + egui::Vec2::angled(angle) * radius);
        }
    }
    ui.painter().add(egui::Shape::closed_line(outline, stroke));
    ui.painter().circle_stroke(center, 3., stroke);
    response.on_hover_text("Settings")
}

fn quiet(label: &str) -> Button<'_> {
    Button::new(label).frame_when_inactive(false)
}

// On Linux the application may own the selection until another client copies.
#[derive(Default)]
struct BriefClipboard {
    native: Option<arboard::Clipboard>,
    #[cfg(test)]
    capture: Option<String>,
}

impl BriefClipboard {
    fn write(&mut self, text: String) -> Result<(), arboard::Error> {
        #[cfg(test)]
        if let Some(buffer) = &mut self.capture {
            *buffer = text;
            return Ok(());
        }
        let clipboard = match &mut self.native {
            Some(clipboard) => clipboard,
            None => self.native.insert(arboard::Clipboard::new()?),
        };
        clipboard.set_text(text)
    }

    fn copy_text(&mut self, text: String) -> String {
        match self.write(text) {
            Ok(()) => "Copied as Markdown".into(),
            Err(error) => {
                self.native = None;
                format!("Could not copy. {error}")
            }
        }
    }
}

/// Read a saved idea the first time it scrolls into view.
fn shelved<'a>(
    ui: &mut Ui,
    shelf: &'a mut BTreeMap<String, Preview>,
    directory: Option<&PathBuf>,
    id: &str,
) -> Option<&'a Preview> {
    let near = ui
        .clip_rect()
        .expand(600.)
        .contains(ui.next_widget_position());
    if near && !shelf.contains_key(id) {
        let mut preview = Preview {
            directory: directory.cloned(),
            ..Default::default()
        };
        preview.load(ui, id);
        shelf.insert(id.into(), preview);
    }
    shelf.get(id)
}

/// Turning an idea into a folder to work in.
struct Starting {
    id: String,
    path: String,
    ready: bool,
    problem: String,
}
impl Starting {
    fn toggle(slot: &mut Option<Self>, card: &Card, name: &str) {
        if slot.take().is_some_and(|s| s.id == card.id) {
            return;
        }
        let path = ideate::home().unwrap_or_default();
        *slot = Some(Self {
            id: card.id.clone(),
            path: path
                .join("started")
                .join(ideate::projects::slug(name))
                .display()
                .to_string(),
            ready: false,
            problem: String::new(),
        });
    }
    /// Returns something to say once the folder exists.
    fn show(
        slot: &mut Option<Self>,
        ui: &mut Ui,
        card: &Card,
        preview: &Preview,
        clipboard: &mut BriefClipboard,
    ) -> Option<String> {
        let start = slot.as_mut().filter(|s| s.id == card.id)?;
        let mut notice = None;
        panel(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let path = PathBuf::from(start.path.trim());
            if start.ready {
                ui.strong("Your idea folder is ready");
                ui.weak(&start.path);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Open the folder").clicked() {
                        start.problem = ideate::projects::reveal(&path).err().unwrap_or_default();
                    }
                    if ui
                        .button("Copy a first prompt")
                        .on_hover_text("For Claude Code, Codex, Pi or another coding agent, opened in that folder")
                        .clicked()
                    {
                        clipboard.copy_text(FIRST_PROMPT.into());
                        notice = Some("First prompt copied".into());
                    }
                });
            } else {
                let label = ui.label("New folder for this idea");
                ui.add(egui::TextEdit::singleline(&mut start.path).desired_width(f32::INFINITY))
                    .labelled_by(label.id);
                ui.weak("Holds the write-up, the research, the picture and a Markdown handoff. Nothing is uploaded.");
                if ui.button("Create it").clicked() {
                    let picture = preview
                        .directory
                        .as_ref()
                        .map(|d| d.join(format!("{}.png", card.id)));
                    let made = if path.is_absolute() {
                        ideate::projects::export(&path, card, preview.value.as_ref(), picture.as_deref())
                    } else {
                        Err("Give the whole path, starting from the drive or the root.".into())
                    };
                    match made {
                        Ok(remark) => {
                            start.ready = true;
                            start.problem = remark.unwrap_or_default();
                            notice = Some("Idea exported".into());
                        }
                        Err(error) => start.problem = error,
                    }
                }
            }
            if !start.problem.is_empty() {
                ui.label(&start.problem);
            }
        });
        notice
    }
}
const FIRST_PROMPT: &str = "Read HANDOFF.md as background. The approach is optional. Summarize the idea and its biggest open question, then wait for my direction.";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum SettingsPage {
    Look,
    Writer,
    Rolls,
    #[cfg(feature = "local-ai")]
    Agent,
}

struct Desktop {
    other_writers: BTreeMap<String, WriterMix>,
    welcome: bool,
    customize: bool,
    category_error: bool,
    favorites: String,
    exclude: String,
    settings_page: SettingsPage,
    #[cfg(feature = "local-ai")]
    suggestion: personalize::Suggestion,
    transfer: bool,
    import_path: String,
    transfer_result: String,
    projects: Option<Vec<Card>>,
    wide: bool,
    influence: bool,
    rolling: Option<std::time::Instant>,
    cast: writers::Cast,
    clipboard: BriefClipboard,
    session: Session,
    settings: Option<PathBuf>,
    #[cfg(feature = "local-ai")]
    local: local_panel::Panel,
    batch: Option<Batch>,
    preview: Preview,
    later: Later,
    /// Copies a sync service left next to the collection. Looked for when Collection opens.
    conflicts: Vec<(PathBuf, usize)>,
    /// Finished ideas in Collection, read once each time it opens.
    shelf: BTreeMap<String, Preview>,
    kitchen: kitchen::Kitchen,
    #[cfg(feature = "local-ai")]
    agent_run: Option<agent_run::Run>,
    #[cfg(all(windows, feature = "local-ai"))]
    speech: speech::Speech,
    #[cfg(feature = "local-ai")]
    casting: team_panel::Casting,
    /// What to go back to after a card from somewhere else, such as an idea of their own.
    aim: Option<Filter>,
    /// Half-typed words for whoever pitched the card with this ID.
    say: (String, String),
    starting: Option<Starting>,
    palette: Palette,
    mode: ThemePreference,
    collection: bool,
    draft: Option<Filter>,
    query: String,
    shiny_only: bool,
    outcome: later::Outcome,
    notice: String,
    custom: Option<Palette>,
    logo: Option<egui::TextureHandle>,
    reduced_motion: bool,
    hide_mascots: bool,
    agent_minutes: u8,
    #[cfg(feature = "local-ai")]
    dream_lead: Option<String>,
    #[cfg(feature = "local-ai")]
    dream_minutes: u8,
    reveal: Option<std::time::Instant>,
    celebrate: bool,
}

impl Desktop {
    fn new(session: Session) -> Self {
        Self {
            other_writers: BTreeMap::new(),
            welcome: false,
            customize: false,
            category_error: false,
            favorites: session.filter.favorites.clone(),
            exclude: session.filter.exclude.clone(),
            settings_page: SettingsPage::Look,
            #[cfg(feature = "local-ai")]
            suggestion: Default::default(),
            transfer: false,
            import_path: String::new(),
            transfer_result: String::new(),
            projects: None,
            wide: session.filter.die == "d20",
            influence: true,
            rolling: None,
            cast: writers::Cast::default(),
            session,
            clipboard: BriefClipboard::default(),
            settings: None,
            #[cfg(feature = "local-ai")]
            local: local_panel::Panel::default(),
            batch: None,
            preview: Preview::default(),
            later: Later::default(),
            conflicts: vec![],
            shelf: BTreeMap::new(),
            kitchen: Default::default(),
            #[cfg(feature = "local-ai")]
            agent_run: None,
            #[cfg(all(windows, feature = "local-ai"))]
            speech: Default::default(),
            #[cfg(feature = "local-ai")]
            casting: Default::default(),
            aim: None,
            say: Default::default(),
            starting: None,
            palette: Palette::Neutral,
            mode: ThemePreference::System,
            collection: false,
            draft: None,
            query: String::new(),
            shiny_only: false,
            outcome: later::Outcome::All,
            notice: String::new(),
            custom: None,
            logo: None,
            reduced_motion: false,
            hide_mascots: false,
            agent_minutes: 5,
            #[cfg(feature = "local-ai")]
            dream_lead: None,
            #[cfg(feature = "local-ai")]
            dream_minutes: 5,
            reveal: None,
            celebrate: false,
        }
    }

    fn appearance(&self) -> Appearance {
        Appearance {
            other_writers: self.other_writers.clone(),
            favorites: self.favorites.clone(),
            exclude: self.exclude.clone(),
            wide: self.wide,
            influence: self.influence,
            #[cfg(feature = "local-ai")]
            ai: self.local.wanted,
            #[cfg(not(feature = "local-ai"))]
            ai: false,
            #[cfg(feature = "local-ai")]
            ai_off: !self.local.wanted,
            #[cfg(not(feature = "local-ai"))]
            ai_off: false,
            #[cfg(feature = "local-ai")]
            model: self.local.model.clone(),
            #[cfg(not(feature = "local-ai"))]
            model: String::new(),
            #[cfg(feature = "local-ai")]
            on_break: !self.local.ahead,
            #[cfg(not(feature = "local-ai"))]
            on_break: false,
            #[cfg(feature = "local-ai")]
            no_art: !self.local.art,
            #[cfg(not(feature = "local-ai"))]
            no_art: false,
            #[cfg(feature = "local-ai")]
            likes: self.local.likes.clone(),
            #[cfg(not(feature = "local-ai"))]
            likes: String::new(),
            #[cfg(feature = "local-ai")]
            language: match self.local.locale.trim() {
                "en" => String::new(),
                other => other.into(),
            },
            #[cfg(not(feature = "local-ai"))]
            language: String::new(),
            writer: self.cast.selected.clone(),
            legacy_smoke: false,
            mode: MODES
                .iter()
                .find(|(mode, _)| *mode == self.mode)
                .map_or("System", |(_, name)| *name)
                .into(),
            local_colors: self.custom.map(|p| {
                let colors = |dark| {
                    p.colors(dark)
                        .map(|c| format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b()))
                };
                serde_json::json!({"light":colors(false),"dark":colors(true)})
            }),
            palette: PALETTES
                .iter()
                .find(|(palette, _)| *palette == self.palette)
                .map_or("Local palette", |(_, name)| *name)
                .into(),
            reduced_motion: self.reduced_motion,
            hide_mascots: self.hide_mascots,
            agent_minutes: self.agent_minutes,
        }
    }

    fn restore_appearance(&mut self, ctx: &egui::Context) -> Result<(), String> {
        let Some(path) = &self.settings else {
            return Ok(());
        };
        if !path.try_exists().map_err(|e| e.to_string())? {
            return Ok(());
        }
        let state: Appearance =
            serde_json::from_slice(&read_bounded(path, 16384)?).map_err(|e| e.to_string())?;
        for mix in state.other_writers.values() {
            Filter {
                favorites: mix.favorites.clone(),
                exclude: mix.exclude.clone(),
                ..Default::default()
            }
            .check()?;
        }
        self.other_writers = state.other_writers;
        self.mode = MODES
            .into_iter()
            .find(|(_, name)| *name == state.mode)
            .map_or(ThemePreference::System, |(mode, _)| mode);
        if self.custom.is_none()
            && let Some(saved) = state.local_colors
        {
            match parse_palette(saved.to_string().as_bytes()) {
                Ok(p) => self.custom = Some(p),
                Err(e) => self.notice = format!("Could not restore local colors. {e}"),
            }
        }
        self.palette = if state.palette == "Local palette" {
            self.custom.unwrap_or_default()
        } else {
            PALETTES
                .into_iter()
                .find(|(_, name)| *name == state.palette)
                .map_or(Palette::Neutral, |(palette, _)| palette)
        };
        let preferences = Filter {
            favorites: state.favorites,
            exclude: state.exclude,
            ..Default::default()
        };
        preferences.check()?;
        self.favorites = preferences.favorites;
        self.exclude = preferences.exclude;
        self.reduced_motion = state.reduced_motion;
        self.hide_mascots = state.hide_mascots;
        self.agent_minutes = match state.agent_minutes {
            n @ 1..=5 => n,
            _ => 5,
        };
        self.cast.selected = state.writer;
        self.wide = state.wide;
        self.influence = state.influence;
        #[cfg(feature = "local-ai")]
        {
            self.local.wanted = state.ai && !state.ai_off;
            self.local.model = state.model;
            self.local.ahead = !state.on_break;
            self.local.art = !state.no_art;
            self.local.likes = state.likes.chars().take(300).collect();
            if ideate::local::is_language(&state.language) {
                self.local.locale = state.language;
            }
        }
        self.mode = self.palette.effective_mode(self.mode);
        ctx.set_theme(self.mode);
        Ok(())
    }

    // The active mix keeps the original flat settings fields for migration.
    // Only built-in writers and Off get slots. External packs share one slot.
    fn switch_mix(&mut self, previous: String) {
        fn slot(id: &str) -> &str {
            let ours = ideate::team::cast().iter().any(|c| c.id == id);
            if ours || id.is_empty() {
                id
            } else {
                "external"
            }
        }
        let selected = slot(&self.cast.selected);
        if slot(&previous) == selected {
            return;
        }
        let mix = self.other_writers.remove(selected).unwrap_or(WriterMix {
            wide: self.wide,
            ..Default::default()
        });
        self.other_writers.insert(
            slot(&previous).to_owned(),
            WriterMix {
                wide: self.wide,
                favorites: std::mem::replace(&mut self.favorites, mix.favorites),
                exclude: std::mem::replace(&mut self.exclude, mix.exclude),
            },
        );
        self.wide = mix.wide;
        self.category_error = false;
    }

    fn personalized(&self, mut filter: Filter) -> Filter {
        let prefer = if self.influence {
            self.cast.preference()
        } else {
            String::new()
        };
        filter.die = if self.wide { "d20" } else { "d6" }.into();
        filter.prefer = prefer;
        filter.favorites.clone_from(&self.favorites);
        filter.exclude.clone_from(&self.exclude);
        filter
    }

    fn act(&mut self, action: Action) {
        let filter = self.personalized(self.target());
        let (result, success) = if let Some(batch) = &mut self.batch {
            match batch.act(&mut self.session, action) {
                Ok(message) => (Ok(()), message),
                Err(e) => (Err(e), ""),
            }
        } else {
            match action {
                Action::Previous => return,
                Action::Keep => (self.decide(true, filter), "Saved to Collection"),
                Action::Delete => (self.decide(false, filter), "Passed"),
                Action::More => {
                    let mut filter = self.personalized(self.session.filter.clone());
                    filter.pair.clear();
                    let before = self.session.current.clone();
                    let result = self.session.more_filtered(filter);
                    (result, ideate::relation(&before, &self.session.current))
                }
                Action::Remove(index) => (self.session.remove(index), "Removed from Collection"),
                Action::Undo => (self.undo(), "Decision undone"),
                Action::Filters => {
                    self.draft = if self.draft.is_some() {
                        None
                    } else {
                        Some(self.target())
                    };
                    self.notice.clear();
                    return;
                }
                Action::Apply => {
                    let Some(filter) = self.draft.clone() else {
                        return;
                    };
                    let result = self.session.configure(self.personalized(filter));
                    if result.is_ok() {
                        self.draft = None;
                        self.aim = None;
                        if !self.session.filter.pair.is_empty() {
                            self.kitchen.open = false;
                        } else if !self.kitchen.open {
                            self.open_ready();
                        }
                    }
                    (result, "Filters applied")
                }
            }
        };
        if self.welcome
            && result.is_ok()
            && matches!(
                action,
                Action::Keep | Action::Delete | Action::More | Action::Apply
            )
        {
            self.welcome = false;
        }
        if self.transfer && matches!(action, Action::Undo) && result.is_ok() {
            self.transfer_result.clear();
        }
        self.celebrate = result.is_ok() && action == Action::Keep;
        if self.celebrate {
            self.start_clocks();
        }
        let event = match (action, result.is_ok()) {
            (Action::Undo, false) => Some(Pose::Shrug),
            (Action::More, false) => Some(Pose::SideEye),
            (_, false) => Some(Pose::Oops),
            (Action::Keep, true)
                if !self.session.saved.is_empty()
                    && self.session.saved.len().is_multiple_of(10) =>
            {
                Some(Pose::Dance)
            }
            (Action::Keep, true) => Some(Pose::Keep),
            (Action::Undo | Action::Previous, true) => Some(Pose::Wave),
            (Action::Apply, true) => Some(Pose::Thinking),
            (Action::More, true) => Some(Pose::Eureka),
            _ => None,
        };
        self.rolling = (result.is_ok()
            && !self.reduced_motion
            && self.batch.is_none()
            && matches!(action, Action::Keep | Action::Delete | Action::More))
        .then(std::time::Instant::now);
        self.cast
            .react(if self.rolling.is_some() && action == Action::Delete {
                Some(Pose::Thinking)
            } else {
                event
            });
        if result.is_ok()
            && (self.celebrate
                || (self.batch.is_none()
                    && matches!(action, Action::Delete | Action::More | Action::Apply)))
            && !self.reduced_motion
        {
            self.reveal = Some(std::time::Instant::now());
        }
        self.notice = result.err().unwrap_or_else(|| success.to_owned());
    }

    /// The filters somebody chose, whatever card happens to be on screen.
    fn target(&self) -> Filter {
        let mut target = self
            .aim
            .clone()
            .unwrap_or_else(|| self.session.filter.clone());
        target.pair.clear();
        target
    }
    /// Decide on the card and go to one that is already finished, if there is one.
    #[cfg(feature = "local-ai")]
    fn decide(&mut self, keep: bool, target: Filter) -> Result<(), String> {
        let id = self.session.current.id.clone();
        let ready = self.next_ready(&target);
        let away = ready
            .as_ref()
            .is_some_and(|c| ideate::pantry::goal(&c.filter) != ideate::pantry::goal(&target));
        self.session.decide_to(keep, target.clone(), ready)?;
        self.aim = away.then_some(target);
        if let Some(pantry) = &mut self.local.pantry {
            let liked = self.session.saved.iter().map(|c| c.id.as_str()).collect();
            pantry.pass(&id, &liked)?;
        }
        Ok(())
    }
    #[cfg(not(feature = "local-ai"))]
    fn decide(&mut self, keep: bool, target: Filter) -> Result<(), String> {
        self.session.decide_filtered(keep, target)
    }
    /// The next finished idea, with somebody's own ideas first.
    #[cfg(feature = "local-ai")]
    fn next_ready(&self, target: &Filter) -> Option<Card> {
        let pantry = self.local.pantry.as_ref()?;
        pantry.next(target, &self.session.current.id)
    }
    fn undo(&mut self) -> Result<(), String> {
        self.session.undo()?;
        #[cfg(feature = "local-ai")]
        if let Some(pantry) = &mut self.local.pantry {
            pantry.back(&self.session.current.id)?;
        }
        Ok(())
    }
    /// Swap a raw card for a finished one. Nothing is judged and nothing is lost.
    fn open_ready(&mut self) {
        #[cfg(feature = "local-ai")]
        {
            let target = self.target();
            let current = &self.session.current.id;
            let done = self
                .local
                .pantry
                .as_ref()
                .is_some_and(|p| p.mine().chain(p.ready(&target)).any(|c| c.id == *current));
            if !done && let Some(card) = self.next_ready(&target) {
                self.open_card(card);
            }
        }
    }
    #[cfg(feature = "local-ai")]
    fn open_card(&mut self, card: Card) {
        let target = self.target();
        let away = ideate::pantry::goal(&card.filter) != ideate::pantry::goal(&target);
        match self.session.show(card) {
            Ok(()) => self.aim = away.then_some(target),
            Err(error) => self.notice = error,
        }
    }
    #[cfg(feature = "local-ai")]
    fn read_on(&mut self) {
        self.kitchen.open = false;
        self.notice.clear();
        self.open_ready();
    }
    #[cfg(feature = "local-ai")]
    fn save_look(&mut self) {
        if let Some(path) = &self.settings
            && let Err(error) = self.appearance().store(path)
        {
            self.notice = format!("Could not save appearance. {error}");
        }
    }
    /// Carry out what somebody asked for on a finished card.
    #[cfg(feature = "local-ai")]
    fn grant(&mut self, wish: idea_card::Wish) {
        let card = &self.session.current;
        match wish {
            #[cfg(windows)]
            idea_card::Wish::Dictate => self.dictate_feedback(),
            idea_card::Wish::CopyFeedback(feedback) => {
                if let Some(sheet) = self.preview.sheet.as_ref() {
                    self.notice = self
                        .clipboard
                        .copy_text(revision::request(card, sheet, &feedback));
                }
            }
            idea_card::Wish::Say(text) => self.local.say(card, &text),
            idea_card::Wish::Instead(pick) => self.local.instead(card, pick),
            idea_card::Wish::Redraw => self.local.draw_again(&card.id),
            idea_card::Wish::Back => {
                if let Err(error) = self.local.step_back(card) {
                    self.notice = error;
                }
            }
        }
    }
    /// Keep the workshop busy, and open an idea somebody brought in as soon as it is done.
    #[cfg(feature = "local-ai")]
    fn work(&mut self, ctx: &egui::Context) {
        if self.agent_run.is_some() {
            return;
        }
        if let Some(card) = self.local.finished.pop_front() {
            if self.at_home() && self.kitchen.idea.trim().is_empty() && !self.kitchen.sorting {
                self.open_card(card);
                self.kitchen.open = false;
                self.cast.react(Some(Pose::Eureka));
                self.notice = "Here is your idea, worked out".into();
            } else {
                self.notice = "Your idea is worked out. It comes up next in Discover.".into();
            }
        }
        let filter = self.personalized(self.target());
        let hidden = self.collection || self.draft.is_some() || self.at_home();
        let shown = active_card(&self.session, self.batch.as_ref(), hidden);
        self.local
            .advance(ctx, &self.session, &filter, shown, self.batch.is_none());
    }

    fn appearance_controls(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.settings_page, SettingsPage::Look, "Appearance");
            ui.selectable_value(&mut self.settings_page, SettingsPage::Writer, "Lead");
            ui.selectable_value(&mut self.settings_page, SettingsPage::Rolls, "Rolls");
            #[cfg(feature = "local-ai")]
            ui.selectable_value(&mut self.settings_page, SettingsPage::Agent, "Agent");
        });
        ui.separator();
        egui::ScrollArea::vertical()
            .id_salt(("preferences", self.settings_page))
            .max_height((ui.ctx().content_rect().height() - 144.).clamp(110., 580.))
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .show(ui, |ui| match self.settings_page {
                SettingsPage::Look => self.look(ui),
                #[cfg(feature = "local-ai")]
                SettingsPage::Agent => self.agent_settings(ui),
                SettingsPage::Writer => {
                    let old = self.cast.selected.clone();
                    self.cast.controls(
                        ui,
                        &mut self.influence,
                        self.reduced_motion,
                        self.hide_mascots,
                    );
                    self.switch_mix(old);
                    ui.weak("Each writer remembers their own die and categories under Rolls.");
                }
                SettingsPage::Rolls => {
                    self.roll_style(ui);
                    ui.weak("Both dice use two concepts; only D20 adds a typed constraint.");
                    ui.separator();
                    self.categories(ui);
                }
            });
    }

    fn roll_style(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.wide, false, "Steady");
            ui.selectable_value(&mut self.wide, true, "Adventurous");
            ui.weak(if self.wide {
                "Two concepts + one typed constraint"
            } else {
                "Two concepts"
            });
        });
    }

    fn categories(&mut self, ui: &mut Ui) {
        ui.strong(format!("My mix · {}", self.mix_name()));
        ui.weak("Favor a category to see it sooner. Click again to return to neutral.");
        let options = [
            ("utility", "Everyday tools"),
            ("service", "Services"),
            ("data", "Data tools"),
            ("device", "Electronics"),
            ("sketch", "Visual design"),
            ("audio", "Audio"),
            ("grid", "Grid puzzles"),
            ("arcade", "Arcade"),
            ("narrative", "Story games"),
            ("spatial", "3D puzzles"),
        ];
        ui.spacing_mut().item_spacing.y = 3.;
        ui.spacing_mut().interact_size.y = 24.;
        ui.spacing_mut().button_padding.y = 3.;
        for (key, label) in options {
            let favorite = self.favorites.split(',').any(|f| f == key);
            let excluded = self.exclude.split(',').any(|f| f == key);
            ui.horizontal_wrapped(|ui| {
                ui.allocate_ui_with_layout(
                    vec2(114., 22.),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.set_min_width(114.);
                        ui.label(label);
                    },
                );
                if ui.selectable_label(favorite, "Favorite").clicked() {
                    self.category_error = false;
                    toggle_csv(&mut self.favorites, key);
                    if excluded {
                        toggle_csv(&mut self.exclude, key);
                    }
                }
                if ui.selectable_label(excluded, "Exclude").clicked() {
                    let mut filter = self.personalized(self.session.filter.clone());
                    toggle_csv(&mut filter.exclude, key);
                    if favorite {
                        toggle_csv(&mut filter.favorites, key);
                    }
                    self.category_error =
                        !excluded && ideate::Deck::new(filter.clone(), 0).is_err();
                    if !self.category_error {
                        self.exclude = filter.exclude;
                        self.favorites = filter.favorites;
                    }
                }
            });
        }
        if ui.button("Clear category choices").clicked() {
            self.favorites.clear();
            self.exclude.clear();
            self.category_error = false;
        }
        if self.category_error {
            ui.label("That would remove every idea. Change your filters first.");
        }
    }

    fn mix_name(&self) -> String {
        if self.cast.selected.is_empty() {
            "No writer".into()
        } else {
            display_name(&self.cast.selected)
        }
    }

    fn first_run(&mut self, ui: &mut Ui) {
        let before = self.appearance();
        panel(ui).show(ui, |ui| {
            ui.strong("Want to personalize your ideas?");
            let old = self.cast.selected.clone();
            self.cast.choose(ui);
            self.switch_mix(old);
            ui.weak(self.cast.focus_label());
            self.roll_style(ui);
            ui.horizontal_wrapped(|ui| {
                if ui.button("Done").clicked() {
                    self.welcome = false;
                }
                if ui
                    .add(quiet(if self.customize {
                        "Hide categories"
                    } else {
                        "Make my own mix"
                    }))
                    .clicked()
                {
                    self.customize = !self.customize;
                    if self.customize {
                        self.cast.react(Some(Pose::Focus));
                    }
                }
                ui.weak("Saved per writer");
            });
            if self.customize {
                self.categories(ui);
            }
        });
        if (before != self.appearance() || !self.welcome)
            && let Some(path) = &self.settings
            && let Err(err) = self.appearance().store(path)
        {
            self.notice = format!("Could not save preferences. {err}");
        }
    }

    fn look(&mut self, ui: &mut Ui) {
        let system = match ui.ctx().system_theme() {
            Some(egui::Theme::Dark) => "Dark",
            Some(egui::Theme::Light) => "Light",
            None => "Unknown",
        };
        ui.horizontal_wrapped(|ui| {
            for (mode, name) in MODES {
                if ui
                    .selectable_label(self.palette == Palette::Neutral && self.mode == mode, name)
                    .clicked()
                {
                    self.palette = Palette::Neutral;
                    self.mode = mode;
                    ui.ctx().set_theme(mode);
                }
            }
        });
        ui.weak(format!("System follows your device · {system}"));
        ui.add_space(8.);
        if let Some(palette) = self.custom {
            ui.horizontal_wrapped(|ui| {
                ui.strong("Local palette");
                for (mode, name) in MODES {
                    if ui
                        .selectable_label(self.palette == palette && self.mode == mode, name)
                        .clicked()
                    {
                        self.palette = palette;
                        self.mode = mode;
                        ui.ctx().set_theme(mode);
                    }
                }
            });
        }
        ui.strong("Fixed themes");
        for (palette, name) in PALETTES.into_iter().skip(1) {
            let mode = palette.effective_mode(ThemePreference::System);
            let colors = palette.colors(mode == ThemePreference::Dark);
            ui.horizontal(|ui| {
                if ui.selectable_label(self.palette == palette, name).clicked() {
                    self.palette = palette;
                    self.mode = mode;
                    ui.ctx().set_theme(mode);
                }
                for i in [0, 2, 3] {
                    let (rect, _) = ui.allocate_exact_size(vec2(12., 16.), egui::Sense::hover());
                    ui.painter().circle_filled(rect.center(), 5., colors[i]);
                    ui.painter()
                        .circle_stroke(rect.center(), 5., ui.visuals().window_stroke);
                }
            });
        }
        ui.separator();
        ui.checkbox(&mut self.reduced_motion, "Reduce motion");
        ui.checkbox(&mut self.hide_mascots, "Hide mascots")
            .on_hover_text("Keep team perspectives and lead preferences with a text-only roster.");
        ui.weak("Keep the writer, dice and celebrations still.");
    }

    fn toolbar(&mut self, ui: &mut Ui, action: &mut Option<Action>) {
        let gear = settings_button(ui);
        let before = self.appearance();
        let card = active_card(
            &self.session,
            self.batch.as_ref(),
            self.collection || self.draft.is_some() || self.kitchen.open,
        );
        if let Some(card) = card {
            let waiting = self.preview.image.is_none()
                && self.preview.key.as_ref().is_some_and(|k| k.0 == card.id);
            self.preview.load(ui, &card.id);
            if waiting && self.preview.image.is_some() {
                self.cast.react(Some(Pose::Cinema));
            }
        }
        #[cfg(feature = "local-ai")]
        {
            self.local.writer = if self.influence
                && ideate::team::cast()
                    .iter()
                    .chain(&self.cast.team)
                    .any(|c| c.id == self.cast.selected)
            {
                self.cast.selected.clone()
            } else {
                String::new()
            };
            let ai = ui
                .add(Button::new(self.local.label()).corner_radius(18))
                .on_hover_text("Local AI · The raw concepts are always dealt offline");
            egui::Popup::from_toggle_button_response(&ai)
                .align(egui::RectAlign::BOTTOM_END)
                .layout(egui::Layout::top_down(egui::Align::Min))
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .show(|ui| {
                    self.palette.apply(ui);
                    egui::ScrollArea::vertical()
                        .max_height(ui.ctx().content_rect().height().clamp(230., 650.) - 130.)
                        .show(ui, |ui| self.local.controls(ui, card));
                });
        }
        #[cfg(not(feature = "local-ai"))]
        ui.weak(
            if card.is_some() && (self.preview.text.is_some() || self.preview.image.is_some()) {
                "AI critique"
            } else {
                "AI off"
            },
        );
        if self.draft.is_some()
            && ui
                .add(quiet("Back"))
                .on_hover_text("Cancel filters (Esc)")
                .clicked()
        {
            *action = Some(Action::Filters);
        }
        if ui.add(quiet("Undo")).on_hover_text("Undo (U)").clicked() {
            *action = Some(Action::Undo);
        }
        let settings = egui::Popup::from_toggle_button_response(&gear)
            .align(egui::RectAlign::BOTTOM_END)
            .layout(egui::Layout::top_down(egui::Align::Min))
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                self.palette.apply(ui);
                ui.set_width((ui.ctx().content_rect().width() - 52.).clamp(200., 354.));
                ui.set_max_height((ui.ctx().content_rect().height() - 110.).clamp(155., 630.));
                ui.spacing_mut().item_spacing.y = 6.;
                self.appearance_controls(ui);
            });
        if settings.is_some() && ui.input(|i| i.key_pressed(Key::Escape)) {
            gear.request_focus();
        }
        if before != self.appearance() {
            if let Some(path) = &self.settings
                && let Err(error) = self.appearance().store(path)
            {
                self.notice = format!("Could not save appearance. {error}");
            }
            ui.ctx().request_repaint();
        }
    }

    fn shortcuts_bar(&mut self, ui: &mut Ui, action: &mut Option<Action>) {
        if self.collection || self.batch.is_some() || self.draft.is_some() {
            return;
        }
        let choices = quick_filters();
        let base = Filter {
            die: String::new(),
            prefer: String::new(),
            favorites: String::new(),
            exclude: String::new(),
            ..self.target()
        };
        let custom = !choices.iter().any(|(_, _, filter)| filter == &base);
        let narrow = ui.available_width() < 755.;
        let crt = self.palette.crt(ui.visuals().dark_mode);
        egui::Panel::bottom("project-types")
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(ui.visuals().panel_fill))
            .exact_size(if narrow { 85. } else { 44. })
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.set_max_width(ui.available_width().min(780.));
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(5., 6.);
                        ui.spacing_mut().button_padding =
                            vec2(if narrow || crt { 4. } else { 8. }, 7.);
                        if crt {
                            ui.style_mut()
                                .text_styles
                                .insert(egui::TextStyle::Button, egui::FontId::monospace(13.));
                        }
                        for (i, (title, hint, filter)) in choices.into_iter().enumerate() {
                            if narrow && i == 3 {
                                ui.end_row();
                            }
                            let selected = base == filter;
                            if ui
                                .selectable_label(selected, title)
                                .on_hover_text(hint)
                                .clicked()
                                && !selected
                            {
                                self.draft = Some(filter);
                                *action = Some(Action::Apply);
                            }
                        }
                        let retro = base.era == "retro";
                        let button = ui
                            .selectable_label(retro, "Retro games")
                            .on_hover_text("Choose a console, handheld or computer");
                        egui::Popup::from_toggle_button_response(&button)
                            .align(egui::RectAlign::TOP_END)
                            .layout(egui::Layout::top_down(egui::Align::Min))
                            .show(|ui| {
                                self.palette.apply(ui);
                                egui::ScrollArea::vertical()
                                    .max_height((ui.ctx().content_rect().height() - 155.).max(120.))
                                    .show(ui, |ui| {
                                        for (label, targets) in RETRO_GROUPS {
                                            ui.weak(*label);
                                            for &platform in *targets {
                                                let name = if platform.is_empty() {
                                                    "Any retro machine".to_owned()
                                                } else {
                                                    display_name(platform)
                                                };
                                                if ui
                                                    .selectable_label(
                                                        retro && base.platform == platform,
                                                        name,
                                                    )
                                                    .clicked()
                                                {
                                                    self.draft = Some(Filter {
                                                        kind: "game".into(),
                                                        era: "retro".into(),
                                                        platform: platform.into(),
                                                        ..Default::default()
                                                    });
                                                    *action = Some(Action::Apply);
                                                    ui.close();
                                                }
                                            }
                                        }
                                    });
                            });
                        if ui
                            .selectable_label(custom && !retro, "Advanced")
                            .on_hover_text("Advanced filters (F)")
                            .clicked()
                        {
                            *action = Some(Action::Filters);
                        }
                    });
                });
            });
    }

    fn header(&mut self, ui: &mut Ui, action: &mut Option<Action>) {
        ui.horizontal_wrapped(|ui| {
            if let Some(texture) = &self.logo {
                let (rect, _) = ui.allocate_exact_size(vec2(32., 32.), egui::Sense::hover());
                let mut color = ui.visuals().hyperlink_color;
                if let Some(start) = self.reveal {
                    let t = start.elapsed().as_secs_f32() / 0.42;
                    if t < 1. && !self.reduced_motion {
                        let pulse = (t * std::f32::consts::PI).sin();
                        let light = if self.palette == Palette::Neutral {
                            let gold = rgb(if ui.visuals().dark_mode {
                                0xffce75
                            } else {
                                0xcc750a
                            });
                            color = color.lerp_to_gamma(gold, pulse);
                            rgb(0xffb737)
                        } else {
                            color
                        };
                        for radius in [14., 17., 20., 23., 26.] {
                            ui.painter().circle_filled(
                                rect.center(),
                                radius,
                                light.gamma_multiply(0.085 * pulse),
                            );
                        }
                        if self.celebrate {
                            for direction in [vec2(0.6, -0.8), vec2(1., 0.), vec2(-0.8, 0.6)] {
                                let center = rect.center() + direction * (16. + 11. * t);
                                for delta in [vec2(3., 0.), vec2(0., 3.)] {
                                    ui.painter().line_segment(
                                        [center - delta, center + delta],
                                        Stroke::new(1.6, light.gamma_multiply(pulse)),
                                    );
                                }
                            }
                        }
                        ui.ctx().request_repaint();
                    } else {
                        self.reveal = None;
                    }
                }
                ui.painter().image(
                    texture.id(),
                    rect,
                    egui::Rect::from_min_max(egui::pos2(0., 0.), egui::pos2(1., 1.)),
                    color,
                );
            }
            let narrow = ui.available_width() < 710.;
            if !narrow {
                ui.label(headline(ui, "Ideate", 21.));
                ui.add_space(14.);
            }
            let mut tab = (self.collection, self.kitchen.open);
            if self.batch.is_none() {
                ui.selectable_value(&mut tab, (false, true), "Workshop");
            }
            ui.selectable_value(&mut tab, (false, false), "Discover");
            // Collection does not care which of the other two was open.
            let label = format!("Collection  {}", self.session.saved.len());
            if ui.selectable_label(tab.0, label).clicked() {
                tab.0 = true;
            }
            if tab != (self.collection, self.kitchen.open) {
                (self.collection, self.kitchen.open) = tab;
                self.draft = None;
                self.projects = None;
                self.notice.clear();
                self.shelf.clear();
                self.kitchen.sorting = false;
                #[cfg(feature = "local-ai")]
                {
                    self.casting.open = false;
                }
                if self.collection {
                    self.look_back();
                }
            }
            if narrow {
                ui.end_row();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.toolbar(ui, action);
            });
        });
        ui.add_space(12.);
        #[cfg(all(windows, feature = "local-ai"))]
        self.speech_status(ui);
        #[cfg(feature = "local-ai")]
        self.check_agent(ui);
        if !self.notice.is_empty() {
            let said = ui.weak(&self.notice);
            announce(ui, &said);
        }
    }

    /// Everything Collection needs to know about once, when it opens.
    fn look_back(&mut self) {
        self.conflicts = self.session.conflicts();
        self.start_clocks();
    }
    /// Two days run from when somebody liked an idea.
    fn start_clocks(&mut self) {
        let liked = self.session.saved.iter().map(|c| c.id.as_str());
        if let Err(error) = self.later.note(liked, later::now()) {
            self.notice = error;
        }
    }
    /// Likes from another computer that a sync service could not merge.
    fn strays(&mut self, ui: &mut Ui) {
        let Some((path, count)) = self.conflicts.first().cloned() else {
            return;
        };
        panel(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let likes = if count == 1 { "like" } else { "likes" };
            ui.strong(format!("Another copy has {count} {likes} you don't have here"));
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            ui.weak(format!(
                "Your sync service kept both when two computers changed the collection. The copy is {name}."
            ));
            ui.horizontal_wrapped(|ui| {
                if ui.button("Bring them in").clicked() {
                    self.notice = match self.session.import_likes(&path) {
                        Ok(added) => format!("Added {added}. Undo takes them out again."),
                        Err(error) => error,
                    };
                    self.look_back();
                }
                if ui.button("Not now").clicked() {
                    self.conflicts.remove(0);
                }
            });
        });
    }
    fn feedback(ui: &mut Ui, log: &mut Later, id: &str, notice: &mut String) {
        ui.collapsing("How did it go?", |ui| {
            use later::Prototype::*;
            let old = log.feedback(id);
            let mut votes = old;
            ui.weak("Optional. Saved only on this device. Click a choice again to clear it.");
            ui.horizontal_wrapped(|ui| {
                ui.label("Did it make you laugh?");
                for (label, v) in [("Made me laugh", true), ("No laugh", false)] {
                    let selected = votes.funny == Some(v);
                    if ui.selectable_label(selected, label).clicked() {
                        votes.funny = (!selected).then_some(v);
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Tried a prototype outside Ideate?");
                for (label, v) in [
                    ("Not tried", Untried),
                    ("Got stuck", Stalled),
                    ("Working prototype", Worked),
                ] {
                    let selected = votes.prototype == Some(v);
                    if ui.selectable_label(selected, label).clicked() {
                        votes.prototype = (!selected).then_some(v);
                    }
                }
            });
            if votes != old
                && let Err(e) = log.record(id, votes)
            {
                *notice = e;
            }
        });
    }
    /// One question about one like, two days after it was fun.
    fn second_look(&mut self, ui: &mut Ui) {
        let liked = || self.session.saved.iter().map(|c| c.id.as_str());
        let Some(id) = self.later.due(liked(), later::now()).map(str::to_owned) else {
            return;
        };
        let Some(card) = self.session.saved.iter().find(|c| c.id == id).cloned() else {
            return;
        };
        let directory = self.preview.directory.as_ref();
        let sheet = shelved(ui, &mut self.shelf, directory, &id).and_then(|p| p.sheet.clone());
        let name = sheet.as_ref().map_or(card.title.as_str(), Sheet::name);
        let mut answer = None;
        panel(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.weak("You liked this a few days ago. Do you still want to build it?");
            ui.label(headline(ui, name, 24.));
            ui.label(match &sheet {
                Some(sheet) if !sheet.notes.tagline.is_empty() => &sheet.notes.tagline,
                _ => &card.premise,
            });
            ui.horizontal_wrapped(|ui| {
                for (words, still) in [("Still want it", true), ("Not any more", false)] {
                    if ui.button(words).clicked() {
                        answer = Some(still);
                    }
                }
            });
        });
        let Some(still) = answer else { return };
        if let Err(error) = self.later.answer(&id, still, sheet.is_some()) {
            self.notice = error;
            return;
        }
        #[cfg(feature = "local-ai")]
        if !still {
            self.local.faded.insert(id);
        }
        let (yes, asked) = self.later.tally(sheet.is_some());
        self.notice = format!(
            "Noted. {yes} of {asked} {} still sounded good after a few days.{}",
            if sheet.is_some() {
                "finished ideas"
            } else {
                "raw cards"
            },
            if still {
                ""
            } else {
                " It stays in Collection until you delete it."
            }
        );
    }

    fn discover(&mut self, ui: &mut Ui, action: &mut Option<Action>) {
        if let Some(draft) = &mut self.draft {
            if filters(ui, draft) {
                *action = Some(Action::Apply);
            }
            return;
        }
        if self.rolling.is_some() {
            ui.add_space((ui.available_height() * 0.42).max(0.));
            ui.horizontal(|ui| {
                ui.spinner();
                ui.weak("Thinking…");
            });
            return;
        }
        if self.welcome {
            if ui.ctx().content_rect().height() < 700. || ui.available_width() < 550. {
                ui.collapsing("Personalize your ideas", |ui| self.first_run(ui));
            } else {
                self.first_run(ui);
            }
        }
        let card = if let Some(batch) = &self.batch {
            ui.horizontal_wrapped(|ui| {
                let label = if batch.ranked.is_some() {
                    "Finalists"
                } else {
                    "Batch"
                };
                tag(ui, label);
                ui.weak(format!(
                    "{} of {}",
                    batch.index.saturating_add(1).min(batch.count),
                    batch.count
                ));
                if ui
                    .add_enabled(batch.index > 0, Button::new("Previous"))
                    .clicked()
                {
                    *action = Some(Action::Previous);
                }
            });
            match &batch.current {
                Ok(Some(card)) => card,
                Ok(None) => {
                    ui.heading("Review complete");
                    ui.label("Open Collection to revisit your saved ideas.");
                    return;
                }
                Err(error) => {
                    ui.label(error);
                    return;
                }
            }
        } else {
            #[cfg(feature = "local-ai")]
            let crowded =
                self.local.on() || self.local.connecting() || self.preview.sheet.is_some();
            #[cfg(not(feature = "local-ai"))]
            let crowded = self.preview.sheet.is_some();
            ui.add_space(if self.welcome || crowded {
                12.
            } else {
                ((ui.available_height() - 320.) * 0.42).clamp(8., 180.)
            });
            &self.session.current
        };
        let card = &card.clone();
        let mut wish = None;
        ui.vertical(|ui| {
            ui.set_min_width(ui.available_width());
            let sheet = self.preview.sheet.clone();
            let page = match &sheet {
                Some(sheet) => idea_card::overview(ui, card, sheet, self.preview.image.as_ref()),
                None => {
                    pitch(ui, card, false);
                    Page::All
                }
            };
            if card.route.id == "unity-console" {
                ui.weak(
                    "Console export requires platform approval and a qualifying Unity license.",
                );
            }
            ui.horizontal_wrapped(|ui| {
                if !matches!(page, Page::Pitch | Page::Share | Page::All) {
                    return;
                }
                if page != Page::Share {
                    if vote(ui, true) {
                        *action = Some(Action::Keep);
                    }
                    if vote(ui, false) {
                        *action = Some(Action::Delete);
                    }
                }
                if let Some(sheet) = &sheet
                    && ui.add(quiet("Copy pitch")).on_hover_text("A one-slide summary in Markdown").clicked()
                {
                    self.notice = self.clipboard.copy_text(sheet.recap(card));
                }
                #[cfg(all(windows, feature = "local-ai"))]
                if let Some(sheet) = &sheet {
                    self.speech_button(ui, Some(sheet));
                }
                #[cfg(feature = "local-ai")]
                if page == Page::Pitch && self.batch.is_none() && sheet.as_ref().is_some_and(|s| {
                    s.pitcher().is_some() && (!s.asked().is_empty() || !card.concepts().is_empty())
                }) {
                    let ready = self.local.on() && !self.local.waits_for(&card.id)
                        && self.local.stage(&card.id).is_none();
                    let die = if self.wide { "d20" } else { "d6" };
                    if ui.add_enabled(ready, quiet(&format!("Reroll {die}")))
                    .on_hover_text("Same ingredients, format, platform and language. Ask the team for a new pitch. Undo restores this one.")
                    .on_disabled_hover_text(if self.local.on() {
                        "The team is working on this idea."
                    } else {
                        "Connect local AI to reroll this pitch."
                    }).clicked() {
                        self.local.remix(card, self.wide);
                    }
                }
                if sheet.is_none()
                    && self.preview.value.is_none()
                    && !card.concepts().is_empty()
                    && ui.add(quiet("Another angle"))
                        .on_hover_text("Keep these ingredients and try a different question. Copy brief includes the question you see.")
                        .clicked()
                {
                    let next = (current_angle(ui, card) + 1) % if self.wide {20} else {6};
                    ui.data_mut(|d| d.insert_temp(angle_id(card), next));
                    self.cast.react(Some(Pose::Proud));
                    ui.ctx().request_repaint();
                }
                if page != Page::Share && self.batch.is_none()
                    && ui
                        .add(quiet("More like this"))
                        .on_hover_text("More like this (M)")
                        .clicked()
                {
                    *action = Some(Action::More);
                }
                if page == Page::Pitch { return; }
                if ui
                    .add(quiet("Copy handoff"))
                    .on_hover_text("Copy the idea, team notes and an optional approach as Markdown")
                    .clicked()
                {
                    let saved = self.preview.value.as_ref();
                    self.notice = self.clipboard.copy_text(with_angle(ui, card, ideate::handoff::handoff(card, saved, false)));
                }
                if ui
                    .add(quiet("Copy brief"))
                    .on_hover_text(if sheet.is_some() {
                        "The whole write-up and the card behind it, as Markdown"
                    } else {
                        "The card as Markdown"
                    })
                    .clicked()
                {
                    let saved = self.preview.value.as_ref();
                    self.notice = self.clipboard.copy_text(with_angle(ui, card, ideate::fidelity::brief(card, saved)));
                    self.cast.react(Some(if self.notice.starts_with("Copied") {
                        Pose::Proud
                    } else {
                        Pose::Facepalm
                    }));
                    ui.ctx().request_repaint();
                }
                if let Some(sheet) = &sheet
                    && ui
                        .add(quiet("Export idea"))
                        .on_hover_text(
                            "A local folder with the write-up, the research and the picture",
                        )
                        .clicked()
                {
                    Starting::toggle(&mut self.starting, card, sheet.name());
                }
            });
            if let Some(notice) = Starting::show(
                &mut self.starting,
                ui,
                card,
                &self.preview,
                &mut self.clipboard,
            ) {
                self.notice = notice;
                self.cast.react(Some(Pose::Dance));
            }
            // Below the buttons, so they stay put when notes arrive.
            #[cfg(feature = "local-ai")]
            let bench = Bench {
                page,
                stage: self.local.stage(&card.id).or_else(|| {
                    self.local
                        .waits_for(&card.id)
                        .then_some("Waiting for a free moment")
                }),
                art: (self.preview.image.is_none() && self.local.expects_art(card)).then(
                    || {
                        if self.local.drawing() {
                            "Drawing it now"
                        } else {
                            "The picture is still to come"
                        }
                    },
                ),
                open: self.local.on(),
            };
            #[cfg(not(feature = "local-ai"))]
            let bench = Bench{page,..Default::default()};
            #[cfg(feature = "local-ai")]
            if let Some((_, error)) = self.local.failure.as_ref().filter(|(id, _)| *id == card.id) {
                ui.label(error);
            }
            if let Some(sheet) = &sheet {
                if self.say.0 != card.id {
                    self.say = (card.id.clone(), String::new());
                }
                let image = self.preview.image.as_ref();
                wish = idea_card::body(ui, card, sheet, image, &bench, &mut self.say.1);
                #[cfg(feature = "local-ai")]
                if page == Page::Refine && self.batch.is_none() && sheet.pitcher().is_some() {
                    self.review_reply(ui, card, sheet, bench.stage.is_some() || wish.is_some());
                }
            } else {
                self.preview.show(ui);
                #[cfg(feature = "local-ai")]
                if let Some(stage) = bench.stage {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.strong(stage);
                    });
                    if let Some(table) = self.table() {
                        kitchen::on_table(ui, table);
                    }
                } else if self.local.on() && self.preview.text.is_none() {
                    let failed = self
                        .local
                        .failure
                        .as_ref()
                        .is_some_and(|(id, _)| *id == card.id);
                    if (failed || self.batch.is_some())
                        && ui
                            .button(if failed {
                                "Try again"
                            } else {
                                "Work on this one"
                            })
                            .clicked()
                    {
                        self.local.work_on(card);
                    }
                }
            }
            ui.add_space(14.);
            if matches!(page,Page::All|Page::Details) && !card.concepts().is_empty() && show_more(ui, ("lab", &card.id), "Offline Concept Lab") {
                concept_lab(ui,card);
            }
            if matches!(page,Page::All|Page::Details) && show_more(ui, ("build", &card.id), "Build details and sources") {
                details(ui, card, self.preview.value.as_ref());
            }
        });
        #[cfg(feature = "local-ai")]
        if let Some(wish) = wish {
            self.grant(wish);
        }
        #[cfg(not(feature = "local-ai"))]
        let _ = wish;
    }

    fn transfer_likes(&mut self, ui: &mut Ui) {
        ui.strong("Back up or restore likes");
        ui.weak("The backup includes your liked ideas only. Keep it somewhere safe.");
        if ui.button("Save a new backup").clicked() {
            let result = ideate::home().and_then(|root| {
                std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis();
                let path = root.join(format!("likes-{stamp}.json"));
                self.session.export_likes(&path)?;
                Ok(format!(
                    "Saved {} likes to {}",
                    self.session.saved.len(),
                    path.display()
                ))
            });
            self.transfer_result = result.unwrap_or_else(|e| format!("Backup failed. {e}"));
        }
        ui.separator();
        let label = ui.label("Drop a backup here or paste its file path");
        if let Some(path) = ui.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_owned())) {
            self.import_path = path.display().to_string();
        }
        ui.add(
            egui::TextEdit::singleline(&mut self.import_path)
                .desired_width(f32::INFINITY)
                .hint_text("likes.json"),
        )
        .labelled_by(label.id);
        ui.weak("New likes are added once. Undo reverses the entire import.");
        if ui
            .add_enabled(
                !self.import_path.trim().is_empty(),
                Button::new("Import likes"),
            )
            .clicked()
        {
            let path = Path::new(self.import_path.trim().trim_matches('"'));
            self.transfer_result = match self.session.import_likes(path) {
                Ok(0) => "No new likes in that backup.".into(),
                Ok(count) => {
                    if let Some(batch) = &mut self.batch {
                        batch.remember(None);
                    }
                    self.shiny_only = false;
                    self.outcome = later::Outcome::All;
                    self.query.clear();
                    self.start_clocks();
                    format!(
                        "Added {count}. Your collection now has {} likes.",
                        self.session.saved.len()
                    )
                }
                Err(e) => format!("Nothing imported. {e}"),
            };
        }
        if !self.transfer_result.is_empty() {
            let said = ui.label(&self.transfer_result);
            announce(ui, &said);
        }
    }

    fn saved(&mut self, ui: &mut Ui, action: &mut Option<Action>) {
        ui.horizontal(|ui| {
            if ui
                .selectable_label(self.projects.is_none() && !self.transfer, "Likes")
                .clicked()
            {
                self.projects = None;
                self.transfer = false;
            }
            if ui
                .selectable_label(self.projects.is_some(), "Hall of Fame")
                .clicked()
            {
                match ideate::home().and_then(|root| ideate::projects::list(&root)) {
                    Ok(cards) => {
                        self.transfer = false;
                        self.projects = Some(cards);
                        self.cast.react(Some(Pose::Proud));
                    }
                    Err(error) => self.notice = error,
                }
            }
            if ui.selectable_label(self.transfer, "Backups").clicked() {
                self.transfer = true;
                self.projects = None;
                self.transfer_result.clear();
            }
        });
        if self.transfer {
            self.transfer_likes(ui);
            return;
        }
        if let Some(projects) = &self.projects {
            ui.weak("Ideas you exported to take with you.");
            if !self.hide_mascots && !self.cast.selected.is_empty() {
                ui.allocate_ui(vec2(192., 152.), |ui| {
                    self.cast.show(ui, false, self.reduced_motion)
                });
            }
            if projects.is_empty() {
                ui.label("No ideas exported yet.");
            }
            for card in projects {
                ui.push_id(&card.id, |ui| {
                    let done = shelved(
                        ui,
                        &mut self.shelf,
                        self.preview.directory.as_ref(),
                        &card.id,
                    );
                    panel(ui).show(ui, |ui| match done.and_then(|p| p.sheet.as_ref()) {
                        Some(sheet) => {
                            ui.set_min_width(ui.available_width());
                            idea_card::top(ui, card, sheet, false);
                        }
                        None => pitch(ui, card, true),
                    });
                });
            }
            return;
        }
        ui.horizontal_wrapped(|ui| {
            let label = ui.label("Search");
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Title, stack, platform or tone"),
            )
            .labelled_by(label.id);
            ui.checkbox(&mut self.shiny_only, "Shiny only");
            let options = later::Outcome::OPTIONS;
            let label = options
                .iter()
                .find(|(o, _, _)| *o == self.outcome)
                .unwrap()
                .2;
            egui::ComboBox::from_id_salt("outcomes")
                .selected_text(label)
                .show_ui(ui, |ui| {
                    for (choice, _, name) in options {
                        ui.selectable_value(&mut self.outcome, choice, name);
                    }
                });
            if ui.button("Clear").clicked() {
                self.outcome = later::Outcome::All;
                self.query.clear();
                self.shiny_only = false;
            }
        });
        self.strays(ui);
        if self.outcome == later::Outcome::All {
            self.second_look(ui);
        } else if self.outcome == later::Outcome::ToTry {
            ui.weak(
                "You chose Still want it after two days and marked Not tried in How did it go?",
            );
        }
        let query = self.query.trim().to_lowercase();
        let mut found = false;
        for (index, card) in self.session.saved.iter().enumerate() {
            if !self.later.matches(&card.id, self.outcome) {
                continue;
            }
            let named = self
                .shelf
                .get(&card.id)
                .and_then(|p| p.text.as_ref())
                .is_some_and(|t| !query.is_empty() && t.to_lowercase().contains(&query));
            if !matches_search(card, if named { "" } else { &query }, self.shiny_only) {
                continue;
            }
            found = true;
            ui.push_id(&card.id, |ui| {
                let done = shelved(
                    ui,
                    &mut self.shelf,
                    self.preview.directory.as_ref(),
                    &card.id,
                );
                let sheet = done.and_then(|p| p.sheet.as_ref());
                panel(ui).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    if let Some(sheet) = sheet {
                        idea_card::top(ui, card, sheet, false);
                        let image = done.and_then(|p| p.image.as_ref());
                        if show_more(ui, ("sheet", &card.id), "The whole idea") {
                            let shut = Bench::default();
                            idea_card::body(ui, card, sheet, image, &shut, &mut String::new());
                        } else if let Some(image) = image {
                            ui.add(
                                egui::Image::new(image)
                                    .max_size(vec2(ui.available_width(), 180.))
                                    .corner_radius(10)
                                    .alt_text("Concept art"),
                            );
                        }
                    } else {
                        pitch(ui, card, true);
                    }
                    Self::feedback(ui, &mut self.later, &card.id, &mut self.notice);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Copy brief").clicked() {
                            let saved = done.and_then(|p| p.value.as_ref());
                            self.notice = self
                                .clipboard
                                .copy_text(ideate::fidelity::brief(card, saved));
                            ui.ctx().request_repaint();
                        }
                        if ui
                            .button("Copy handoff")
                            .on_hover_text("Copy the idea and an optional approach as Markdown")
                            .clicked()
                        {
                            let saved = done.and_then(|p| p.value.as_ref());
                            self.notice = self
                                .clipboard
                                .copy_text(ideate::handoff::handoff(card, saved, false));
                            ui.ctx().request_repaint();
                        }
                        if ui.button("Export idea").clicked() {
                            let name = sheet.map_or(card.title.as_str(), Sheet::name);
                            Starting::toggle(&mut self.starting, card, name);
                        }
                        if ui.button("Delete").clicked() {
                            *action = Some(Action::Remove(index));
                        }
                    });
                    if let Some(preview) = done
                        && let Some(notice) = Starting::show(
                            &mut self.starting,
                            ui,
                            card,
                            preview,
                            &mut self.clipboard,
                        )
                    {
                        self.notice = notice;
                    }
                });
            });
        }
        if !found {
            ui.add_space(30.);
            if self.session.saved.is_empty() {
                ui.heading("No saved ideas yet");
                ui.label("Give an idea a thumbs-up in Discover to save it here.");
            } else {
                ui.heading("No matching ideas");
            }
        }
    }

    fn draw(&mut self, ui: &mut Ui) {
        #[cfg(feature = "local-ai")]
        {
            self.local.poll(ui.ctx());
        }
        self.palette.apply(ui);
        let progress = if let Some(start) = self.rolling {
            (start.elapsed().as_secs_f32() / 0.8).min(1.)
        } else {
            1.
        };
        if progress >= 1. || self.reduced_motion || self.collection {
            self.rolling = None;
        } else {
            ui.ctx().request_repaint();
        }
        // Ignore held keys, text input and modified shortcuts to prevent accidental deletion.
        #[cfg(feature = "local-ai")]
        let working = self.local.working();
        let mut action = None;
        let home = self.at_home();
        if !ui.ctx().text_edit_focused() && !egui::Popup::is_any_open(ui.ctx()) {
            action = ui.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Key {
                        key,
                        modifiers,
                        pressed: true,
                        repeat: false,
                        ..
                    } if modifiers.is_none() => {
                        if home {
                            #[cfg(feature = "local-ai")]
                            if self.kitchen.sorting {
                                return match key {
                                    Key::K => Some(Action::Keep),
                                    Key::D => Some(Action::Delete),
                                    _ => None,
                                };
                            }
                            None
                        } else if self.draft.is_some() {
                            matches!(key, Key::F | Key::Escape).then_some(Action::Filters)
                        } else {
                            shortcut(*key, !self.collection && self.rolling.is_none()).filter(|a| {
                                self.batch.is_none() || !matches!(a, Action::More | Action::Filters)
                            })
                        }
                    }
                    _ => None,
                })
            });
            #[cfg(feature = "local-ai")]
            if home && let Some(vote) = action.take() {
                self.pick_raw(matches!(vote, Action::Keep));
            }
        }
        egui::CentralPanel::default()
            .frame(Frame::new().fill(ui.visuals().panel_fill).inner_margin(18))
            .show(ui, |ui| {
                self.shortcuts_bar(ui, &mut action);
                self.header(ui, &mut action);
                #[cfg(feature = "local-ai")]
                self.work(ui.ctx());
                #[cfg(feature = "local-ai")]
                if !working && self.local.working() {
                    self.cast.react(Some(Pose::Focus));
                }
                let scroll = egui::ScrollArea::vertical().id_salt((
                    "ideas",
                    self.collection,
                    self.draft.is_some(),
                ));
                let area = ui.available_rect_before_wrap();
                if self.at_home() {
                    egui::ScrollArea::vertical()
                        .id_salt("kitchen")
                        .show(ui, |ui| {
                            self.home(ui);
                        });
                    return;
                }
                let writer = active_card(
                    &self.session,
                    self.batch.as_ref(),
                    self.collection
                        || self.draft.is_some()
                        || self.hide_mascots
                        || self.cast.selected.is_empty(),
                )
                .map(|card| card.shiny);
                let dock = writer.map(|_| writers::dock(area));
                let mut content = area;
                if let Some(rect) = dock {
                    content.max.x = rect.left() - 6.;
                }
                if !self.collection && self.draft.is_none() && self.batch.is_none() {
                    let size = vec2(52., area.height().clamp(0., 72.));
                    let rect =
                        egui::Rect::from_min_size(area.left_bottom() - vec2(0., size.y), size);
                    content.min.x = rect.right() + 6.;
                    let card = &self.session.current;
                    let value = ideate::face(
                        u64::from_str_radix(&card.seed, 16).unwrap_or_default(),
                        card.index,
                        self.wide,
                    );
                    let before = self.wide;
                    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                        dice::show(ui, &mut self.wide, value, progress)
                    });
                    if self.wide != before
                        && let Some(path) = &self.settings
                        && let Err(e) = self.appearance().store(path)
                    {
                        self.notice = e.to_string();
                    }
                }
                let done = self.preview.sheet.is_some() && !self.collection && self.draft.is_none();
                let wide = if done { 860. } else { 670. };
                ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
                    scroll.show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.set_max_width(ui.available_width().min(wide));
                            ui.vertical(|ui| {
                                if self.collection {
                                    self.saved(ui, &mut action);
                                } else {
                                    self.discover(ui, &mut action);
                                }
                            });
                        });
                    });
                });
                if let (Some(shiny), Some(rect)) = (writer, dock) {
                    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                        // Whoever pitched the idea stands next to it.
                        let sheet = self.preview.sheet.as_ref();
                        let pitcher = sheet.and_then(|s| Some(s.who(s.pitcher()?)[0].clone()));
                        let own = self.cast.selected.clone();
                        // They may have moved out since.
                        if let Some(id) = pitcher.filter(|id| self.cast.knows(id)) {
                            self.cast.selected = id;
                        }
                        self.cast.show(ui, shiny, self.reduced_motion);
                        self.cast.selected = own;
                    });
                }
            });
        if self.palette.crt(ui.visuals().dark_mode) {
            crt_finish(ui);
        }
        if let Some(action) = action {
            self.act(action);
            ui.ctx().request_repaint();
        }
    }
}

impl eframe::App for Desktop {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_review_preserves_deck_and_never_reuses_previews() {
        let path = std::env::temp_dir().join(format!(
            "ideate-desktop-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&path).unwrap();
        ideate::batch(&path, 71, Filter::default(), 4, 2).unwrap();
        let args = [OsString::from("--batch"), path.clone().into_os_string()];
        let mut app = Desktop::new(Session::new(5, Filter::default()).unwrap());
        let original = app.session.current.clone();
        app.batch = Batch::from_args(args.clone().into_iter()).unwrap();
        let first = ideate::batch_card(&path, 0).unwrap();
        let previews = path.join("previews");
        std::fs::create_dir(&previews).unwrap();
        std::fs::write(
            previews.join(format!("{}.png", first.id)),
            include_bytes!("../../assets/mark.png"),
        )
        .unwrap();
        std::fs::write(
            previews.join(format!("{}.json", first.id)),
            br#"{"text":"Try it."}"#,
        )
        .unwrap();
        app.preview.directory = Some(previews);
        let ctx = egui::Context::default();
        let render = |app: &mut Desktop| {
            ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui))
                .textures_delta
                .clear()
        };
        render(&mut app);
        assert!(app.preview.image.is_some());
        assert_eq!(app.preview.text.as_deref(), Some("Try it."));
        app.act(Action::Keep);
        assert_eq!(app.session.saved[0], first);
        render(&mut app);
        assert!(app.preview.image.is_none() && app.preview.text.is_none());
        app.act(Action::Previous);
        app.act(Action::Keep);
        assert!(app.notice.contains("Already"));
        app.act(Action::Delete);
        app.act(Action::Remove(0));
        app.act(Action::Undo);
        assert_eq!(app.session.saved[0], first);
        assert_eq!(app.batch.as_ref().unwrap().index, 1);
        app.act(Action::Undo);
        assert_eq!(app.batch.as_ref().unwrap().index, 0);
        assert!(app.session.saved.is_empty());
        app.batch =
            Batch::from_args(args.into_iter().chain([OsString::from("--finalists")])).unwrap();
        for _ in 0..app.batch.as_ref().unwrap().count {
            app.act(Action::Delete);
        }
        assert!(matches!(app.batch.as_ref().unwrap().current, Ok(None)));
        render(&mut app);
        assert_eq!(app.session.current, original);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn reject_bad_batch_arguments_and_preview_data() {
        assert!(Batch::from_args(std::iter::empty()).unwrap().is_none());
        for arg in ["--finalists", "--batch", "--unknown"] {
            assert!(Batch::from_args([OsString::from(arg)].into_iter()).is_err());
        }
        assert!(critique(br#"{"text":"wrong","parent":"other"}"#, "id").is_none());
        assert!(decode_preview(b"invalid").is_none());
        let mut header = include_bytes!("../../assets/mark.png")[..24].to_vec();
        header[16..20].copy_from_slice(&2049u32.to_be_bytes());
        assert!(decode_preview(&header).is_none());
        assert!(read_bounded(Path::new("assets/mark.png"), 1).is_err());
    }

    #[test]
    fn roll_preferences_survive_filters_and_repeated_reviews() {
        let mut app = Desktop::new(Session::new(43, Filter::default()).unwrap());
        app.wide = true;
        let preference = app.cast.preference();
        assert!(!preference.is_empty());
        app.draft = Some(Filter::default());
        for action in [Action::Apply, Action::Keep, Action::Delete] {
            app.act(action);
            let filter = &app.session.current.filter;
            assert_eq!(filter.prefer, preference);
            assert_eq!(filter.die, "d20");
        }
        app.influence = false;
        app.wide = false;
        assert_eq!(app.session.current.filter.prefer, preference);
        app.act(Action::Delete);
        assert!(app.session.current.filter.prefer.is_empty());
        assert_eq!(app.session.current.filter.die, "d6");
    }

    #[test]
    fn independent_writer_mixes_survive_restart() {
        let mut app = Desktop::new(Session::new(42, Filter::default()).unwrap());
        let change = |app: &mut Desktop, writer: &str| {
            let previous = std::mem::replace(&mut app.cast.selected, writer.to_owned());
            app.switch_mix(previous);
        };
        let original = app.session.current.clone();
        let mixes = [
            ("glitch", "device", "service"),
            ("morse", "grid", "arcade"),
            ("riff", "sketch", "audio"),
            ("sterling", "utility", "spatial"),
        ];
        for (i, (writer, favorite, excluded)) in mixes.iter().enumerate() {
            change(&mut app, writer);
            assert!(app.favorites.is_empty() && app.exclude.is_empty());
            app.favorites = favorite.to_string();
            app.exclude = excluded.to_string();
            app.wide = i % 2 == 0;
        }
        let dir = std::env::temp_dir().join(format!("ideate-mixes-{}", std::process::id()));
        let path = dir.join("appearance.json");
        app.appearance().store(&path).unwrap();
        let mut reopened = Desktop::new(app.session);
        reopened.settings = Some(path);
        reopened
            .restore_appearance(&egui::Context::default())
            .unwrap();
        for (i, (writer, favorite, excluded)) in mixes.iter().enumerate() {
            change(&mut reopened, writer);
            assert_eq!(&reopened.favorites, favorite);
            assert_eq!(&reopened.exclude, excluded);
            assert_eq!(reopened.wide, i % 2 == 0);
        }
        assert_eq!(original, reopened.session.current);
        std::fs::remove_file(dir.join("appearance.json")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    fn prefs_folder() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ideate-prefs-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        dir
    }

    #[test]
    fn appearance_round_trip_never_uses_the_real_home() {
        let dir = prefs_folder();
        let path = dir.join("appearance.json");
        let ctx = egui::Context::default();
        let mut app = Desktop::new(Session::new(43, Filter::default()).unwrap());
        assert!(app.settings.is_none());
        app.settings = Some(path.clone());
        app.restore_appearance(&ctx).unwrap();
        assert!(!path.exists());
        #[cfg(feature = "local-ai")]
        {
            assert!(!app.local.wanted);
            std::fs::write(&path, "{}").unwrap();
            app.restore_appearance(&ctx).unwrap();
            assert!(!app.local.wanted);
            app.local.wanted = true;
            std::fs::write(&path, r#"{"ai_off":true}"#).unwrap();
            app.restore_appearance(&ctx).unwrap();
            assert!(!app.local.wanted);
            app.local.model = "llamacpp:my-local".into();
            app.local.wanted = true;
            app.appearance().store(&path).unwrap();
            app.local.model.clear();
            app.restore_appearance(&ctx).unwrap();
            assert_eq!(app.local.model, "llamacpp:my-local");
            assert!(app.local.wanted);
        }
        assert_eq!(app.appearance().mode, "System");
        assert_eq!(app.appearance().palette, "Neutral");
        app.favorites = "grid,narrative".into();
        app.exclude = "sketch".into();
        for dark in [false, true] {
            for color in app.palette.colors(dark) {
                assert_eq!(color.r(), color.g());
                assert_eq!(color.g(), color.b());
            }
        }
        for (mode, palette, reduce) in [
            (ThemePreference::Dark, Palette::Green, true),
            (ThemePreference::Light, Palette::Amber, false),
        ] {
            app.mode = mode;
            app.palette = palette;
            app.reduced_motion = reduce;
            app.hide_mascots = !reduce;
            app.agent_minutes = 2;
            app.appearance().store(&path).unwrap();
            let mut profile: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            assert!(profile.get("smoke").is_none());
            profile["smoke"] = reduce.into();
            std::fs::write(&path, profile.to_string()).unwrap();
            app.mode = ThemePreference::System;
            app.palette = Palette::Neutral;
            app.reduced_motion = !reduce;
            app.hide_mascots = reduce;
            app.agent_minutes = 5;
            app.favorites.clear();
            app.exclude.clear();
            app.restore_appearance(&ctx).unwrap();
            assert_eq!(app.favorites, "grid,narrative");
            assert_eq!(app.exclude, "sketch");
            assert_eq!(app.reduced_motion, reduce);
            assert_eq!(app.hide_mascots, !reduce);
            assert_eq!(app.agent_minutes, 2);
            assert!(app.palette == palette && app.mode == palette.effective_mode(mode));
        }
        std::fs::write(&path, b"invalid").unwrap();
        assert!(app.restore_appearance(&ctx).is_err());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn chosen_ingredients_apply_to_one_card_and_survive_undo() {
        let mut app = Desktop::new(Session::new(19, Filter::default()).unwrap());
        app.draft = Some(Filter {
            kind: "game".into(),
            platform: "nes".into(),
            pair: "running,gators".into(),
            ..Default::default()
        });
        app.act(Action::Apply);
        assert_eq!(app.session.current.idea, "running+gators");
        assert!(!app.kitchen.open);
        app.act(Action::Keep);
        assert!(app.session.current.filter.pair.is_empty());
        assert_eq!(app.session.current.platform, "nes");
        app.act(Action::Undo);
        assert_eq!(app.session.current.idea, "running+gators");
    }

    #[test]
    fn appearance_checks_include_contrast() {
        let valid=br##"{"light":["#f3f5f3","#ffffff","#1a2422","#186455"],"dark":["#141716","#1e2422","#f0f5f1","#96d8c2"]}"##;
        let palette = parse_palette(valid).unwrap();
        let dir = prefs_folder();
        let path = dir.join("appearance.json");
        let ctx = egui::Context::default();
        let mut app = Desktop::new(Session::new(19, Filter::default()).unwrap());
        app.custom = Some(palette);
        app.palette = palette;
        app.settings = Some(path.clone());
        for (mode, _) in MODES {
            app.mode = mode;
            app.appearance().store(&path).unwrap();
            app.custom = None;
            app.palette = Palette::Neutral;
            app.restore_appearance(&ctx).unwrap();
            assert!(app.palette == palette && app.mode == mode);
        }
        std::fs::remove_dir_all(dir).unwrap();
        assert!(parse_palette(&[0; 4097]).is_err());
        let plain = std::str::from_utf8(valid).unwrap();
        for bad in ["#ffffff", "#11z222", "not a color", "#+aaaaa"] {
            assert!(parse_palette(plain.replace("#1a2422", bad).as_bytes()).is_err());
        }
    }

    #[test]
    fn every_theme_can_be_read_and_follows_the_device() {
        for (palette, name) in PALETTES {
            for dark in [false, true] {
                let ctx = egui::Context::default();
                ctx.set_theme(if dark {
                    ThemePreference::Dark
                } else {
                    ThemePreference::Light
                });
                let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                    // Fixed themes have one mode. Look at both, because a test costs nothing.
                    let [canvas, surface, ink, accent] = palette.colors(dark);
                    for back in [canvas, surface] {
                        for front in [ink, accent, ink.lerp_to_gamma(surface, 0.30)] {
                            let found = contrast(front, back);
                            assert!(found >= 4.5, "{name}, dark {dark}: text at {found:.2}");
                        }
                    }
                    palette.apply(ui);
                    let v = ui.visuals();
                    let ink = palette.colors(v.dark_mode)[2];
                    // Text on every kind of button, and the ring that shows where the keyboard is.
                    for w in [&v.widgets.inactive, &v.widgets.hovered, &v.widgets.active] {
                        let found = contrast(ink, w.weak_bg_fill);
                        assert!(found >= 4.5, "{name}, dark {dark}: button at {found:.2}");
                    }
                    let ring = contrast(v.selection.stroke.color, v.panel_fill);
                    assert!(ring >= 3., "{name}, dark {dark}: ring at {ring:.2}");
                });
                output.textures_delta.clear();
            }
        }
        // The device changes its mind while the app is open.
        let ctx = egui::Context::default();
        let mut app = Desktop::new(Session::new(3, Filter::default()).unwrap());
        ctx.set_theme(app.mode);
        for (theme, dark) in [
            (egui::Theme::Dark, true),
            (egui::Theme::Light, false),
            (egui::Theme::Dark, true),
        ] {
            let input = egui::RawInput {
                system_theme: Some(theme),
                ..Default::default()
            };
            let mut seen = None;
            let mut output = ctx.run_ui(input, |ui| {
                app.draw(ui);
                seen = Some(ui.visuals().panel_fill);
            });
            output.textures_delta.clear();
            assert_eq!(seen, Some(Palette::Neutral.colors(dark)[0]));
        }
        // Somebody who chose a theme keeps it.
        app.palette = Palette::Paper;
        ctx.set_theme(Palette::Paper.effective_mode(ThemePreference::System));
        let input = egui::RawInput {
            system_theme: Some(egui::Theme::Dark),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            app.draw(ui);
            assert_eq!(ui.visuals().panel_fill, Palette::Paper.colors(false)[0]);
        });
        output.textures_delta.clear();
    }

    /// What a screen reader is told about one screen: role, name and whether it can be used.
    fn spoken(
        ctx: &egui::Context,
        mut draw: impl FnMut(&mut Ui),
    ) -> Vec<(String, String, bool, bool)> {
        let mut last = None;
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(1120., 2400.),
                )),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| draw(ui));
            output.textures_delta.clear();
            last = output.platform_output.accesskit_update.or(last);
        }
        let nodes = last.expect("an accessibility tree").nodes;
        let name = |node: &egui::accesskit::Node| {
            let own = node.label().or(node.value()).unwrap_or_default().to_owned();
            node.labelled_by().iter().fold(own, |mut all, id| {
                let by = nodes.iter().find(|(n, _)| n == id).map(|(_, n)| n);
                all.push_str(by.and_then(|n| n.value().or(n.label())).unwrap_or_default());
                all
            })
        };
        nodes
            .iter()
            .map(|(_, node)| {
                (
                    format!("{:?}", node.role()),
                    name(node),
                    node.supports_action(egui::accesskit::Action::Click) && !node.is_disabled(),
                    node.live().is_some(),
                )
            })
            .collect()
    }

    #[test]
    fn everything_you_can_press_has_a_name() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut app = Desktop::new(Session::new(73, Filter::default()).unwrap());
        app.session.decide(true).unwrap();
        // A scroll bar is announced as one without a name.
        let nameless = |(role, name, usable, _): &(String, String, bool, bool)| {
            *usable && name.trim().is_empty() && role != "ScrollBar"
        };
        type Step = (&'static str, fn(&mut Desktop));
        let steps: [Step; 7] = [
            ("Workshop", |app| app.kitchen.open = true),
            ("Discover", |app| app.kitchen.open = false),
            ("Filters", |app| app.act(Action::Filters)),
            ("Collection", |app| {
                app.draft = None;
                app.collection = true;
            }),
            ("Backups", |app| app.transfer = true),
            ("First run", |app| {
                app.transfer = false;
                app.collection = false;
                app.welcome = true;
            }),
            ("Shiny", |app| {
                app.welcome = false;
                app.session.current.shiny = true;
            }),
        ];
        for (screen, step) in steps {
            step(&mut app);
            let nodes = spoken(&ctx, |ui| app.draw(ui));
            let mute: Vec<_> = nodes.iter().filter(|n| nameless(n)).collect();
            assert!(mute.is_empty(), "{screen}: {mute:?}");
            let usable = nodes.iter().filter(|(_, _, usable, _)| *usable).count();
            assert!(usable > 3, "{screen}: {usable}");
            if screen == "Shiny" {
                assert!(
                    nodes
                        .iter()
                        .any(|(_, name, _, live)| *live && name == "SHINY")
                );
            }
        }
        for page in [
            SettingsPage::Look,
            SettingsPage::Writer,
            SettingsPage::Rolls,
        ] {
            app.settings_page = page;
            let nodes = spoken(&ctx, |ui| app.appearance_controls(ui));
            let mute = nodes.iter().filter(|n| nameless(n));
            assert_eq!(mute.collect::<Vec<_>>(), Vec::<&_>::new());
        }
        #[cfg(feature = "local-ai")]
        {
            let nodes = spoken(&ctx, |ui| app.local.controls(ui, None));
            let mute = nodes.iter().filter(|n| nameless(n));
            assert_eq!(mute.collect::<Vec<_>>(), Vec::<&_>::new());
        }
        // What just happened is said out loud.
        app.act(Action::Keep);
        let nodes = spoken(&ctx, |ui| app.draw(ui));
        assert!(
            nodes
                .iter()
                .any(|(_, name, _, live)| *live && name == "Saved to Collection")
        );
    }

    #[test]
    fn collection_asks_again_later_and_finds_likes_from_another_computer() {
        let home = idea_card::tests::folder("later");
        std::fs::create_dir_all(&home).unwrap();
        let mut session = Session::load(&home).unwrap();
        session.decide(true).unwrap();
        let store = home.join("collection.json");
        let mut elsewhere = Session::load(&home).unwrap();
        elsewhere.decide(true).unwrap();
        std::fs::rename(&store, home.join("collection-LAPTOP.json")).unwrap();
        std::fs::rename(home.join("collection.backup.json"), &store).unwrap();
        let mut app = Desktop::new(Session::load(&home).unwrap());
        app.later = Later::open(&home);
        app.collection = true;
        let ctx = egui::Context::default();
        let frame = |app: &mut Desktop, events| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(900., 900.),
                )),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| app.draw(ui));
            output.textures_delta.clear();
            output.shapes
        };
        let find = |app: &mut Desktop, words: &str| {
            frame(app, vec![]);
            frame(app, vec![]).iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text().contains(words) => {
                    Some(t.pos + t.galley.size() / 2.)
                }
                _ => None,
            })
        };
        let click = |app: &mut Desktop, words: &str| {
            let pos = find(app, words).unwrap_or_else(|| panic!("no {words}"));
            for pressed in [true, false] {
                let button = egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                };
                frame(app, vec![egui::Event::PointerMoved(pos), button]);
            }
        };
        app.look_back();
        assert!(find(&mut app, "still want to build it").is_none());
        click(&mut app, "Bring them in");
        assert_eq!(app.session.saved.len(), 2);
        assert!(find(&mut app, "Another copy").is_none());
        click(&mut app, "How did it go?");
        click(&mut app, "Made me laugh");
        click(&mut app, "Working prototype");
        let report = Later::open(&home).report(&app.session.saved);
        assert_eq!(
            report.values().map(|c| c.worked + c.laughed).sum::<usize>(),
            2
        );
        click(&mut app, "All outcomes");
        click(&mut app, "Still want to try");
        assert!(find(&mut app, "No matching ideas").is_some());
        click(&mut app, "Clear");
        assert!(app.outcome == later::Outcome::All);
        // Two days go by.
        let file = home.join("later.json");
        let mut log: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        for like in log.as_object_mut().unwrap().values_mut() {
            like["since"] = (later::now() - later::WAIT).into();
        }
        std::fs::write(&file, log.to_string()).unwrap();
        app.later = Later::open(&home);
        click(&mut app, "Still want it");
        assert!(app.notice.starts_with("Noted. 1 of 1 raw cards"));
        click(&mut app, "Not any more");
        assert!(app.notice.starts_with("Noted. 1 of 2 raw cards"));
        assert!(find(&mut app, "still want to build it").is_none());
        assert_eq!(app.session.saved.len(), 2);
        assert_eq!(app.later.faded().len(), 1);
        let chosen = app
            .session
            .saved
            .iter()
            .find(|c| app.later.matches(&c.id, later::Outcome::Interested))
            .unwrap();
        let id = chosen.id.clone();
        app.later
            .record(
                &id,
                later::Feedback {
                    funny: None,
                    prototype: Some(later::Prototype::Untried),
                },
            )
            .unwrap();
        app.later = Later::open(&home);
        click(&mut app, "All outcomes");
        click(&mut app, "Still want to try");
        assert!(app.outcome == later::Outcome::ToTry);
        assert!(find(&mut app, "No matching ideas").is_none());
        assert!(find(&mut app, "How did it go?").is_some());
        click(&mut app, "Clear");
        assert_eq!(app.session.saved.len(), 2);
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn filters_deduplicate_and_remove_exact_values() {
        let mut field = "macos,linux,macos".to_string();
        toggle_csv(&mut field, "windows");
        assert_eq!(field, "linux,macos,windows");
        toggle_csv(&mut field, "linux");
        assert_eq!(field, "macos,windows");
        assert_eq!(shortcut(Key::D, false), None);
        assert_eq!(shortcut(Key::K, true), Some(Action::Keep));
        assert_eq!(shortcut(Key::D, true), Some(Action::Delete));
        assert_eq!(shortcut(Key::M, true), Some(Action::More));
        assert_eq!(shortcut(Key::F, true), Some(Action::Filters));
        assert_eq!(shortcut(Key::U, false), Some(Action::Undo));
    }

    #[cfg(feature = "local-ai")]
    #[test]
    fn settings_keyboard_does_not_vote_on_the_card_behind_it() {
        let dir = idea_card::tests::folder("keyboard");
        let ctx = egui::Context::default();
        let mut app = Desktop::new(Session::new(613, Filter::default()).unwrap());
        app.local.wanted = false;
        app.local.set_directory(Some(dir.clone()));
        app.kitchen.open = true;
        app.kitchen.sorting = true;
        app.next_raw();
        let first = app.kitchen.raw.clone().unwrap();
        let frame = |app: &mut Desktop, key: Key, repeat: bool| {
            let mut input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(480., 420.),
                )),
                events: [true, false]
                    .map(|pressed| egui::Event::Key {
                        key,
                        physical_key: None,
                        pressed,
                        repeat: repeat && pressed,
                        modifiers: egui::Modifiers::NONE,
                    })
                    .into(),
                ..Default::default()
            };
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .native_pixels_per_point = Some(2.);
            // Hold D across the dismissal so egui marks the next press as a repeat.
            if key == Key::D && !repeat {
                input.events.truncate(1);
            }
            let mut output = ctx.run_ui(input, |ui| app.draw(ui));
            output.textures_delta.clear();
            output.shapes
        };
        let focused = || ctx.memory(|m| m.focused());
        let gear = (0..40).find_map(|_| {
            let shapes = frame(&mut app,Key::Tab,false);
            let id = focused()?;
            let rect = ctx.read_response(id)?.rect;
            shapes.iter().any(|s| matches!(&s.shape,egui::Shape::Circle(c) if c.radius == 3. && rect.contains(c.center))).then_some(id)
        }).expect("Tab reaches Settings");
        frame(&mut app, Key::Enter, false);
        assert!(egui::Popup::is_any_open(&ctx));
        frame(&mut app, Key::Tab, false);
        frame(&mut app, Key::D, false);
        frame(&mut app, Key::K, false);
        assert_eq!(
            app.kitchen.raw.as_ref().unwrap().id,
            first.id,
            "popup leaked a vote"
        );
        assert!(app.local.pantry.as_ref().unwrap().wanted().is_empty());
        frame(&mut app, Key::Escape, false);
        assert!(!egui::Popup::is_any_open(&ctx));
        assert_eq!(focused(), Some(gear), "Escape returns to Settings");
        frame(&mut app, Key::D, true);
        assert_eq!(app.kitchen.raw.as_ref().unwrap().id, first.id);
        frame(&mut app, Key::K, false);
        assert_eq!(app.local.pantry.as_ref().unwrap().wanted(), [first]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn keyboard_review_survives_resize_and_theme_changes() {
        let ctx = egui::Context::default();
        let mut app = Desktop::new(Session::new(57, Filter::default()).unwrap());
        let mark =
            eframe::icon_data::from_png_bytes(include_bytes!("../../assets/mark.png")).unwrap();
        app.logo = Some(ctx.load_texture(
            "Ideate",
            egui::ColorImage::from_rgba_unmultiplied(
                [mark.width as usize, mark.height as usize],
                &mark.rgba,
            ),
            egui::TextureOptions::LINEAR,
        ));
        let key = |app: &mut Desktop, key: Key, repeat: bool| {
            let event = egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat,
                modifiers: egui::Modifiers::NONE,
            };
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(420., 420.),
                )),
                events: vec![event],
                ..Default::default()
            };
            ctx.run_ui(input, |ui| app.draw(ui)).textures_delta.clear();
        };
        let first = app.session.current.id.clone();
        key(&mut app, Key::K, false);
        assert_eq!(app.session.saved.len(), 1);
        key(&mut app, Key::K, true);
        assert_eq!(app.session.saved.len(), 1);
        key(&mut app, Key::U, false);
        assert!(app.session.saved.is_empty());
        assert_eq!(app.session.current.id, first);
        key(&mut app, Key::F, false);
        assert!(app.draft.is_some());
        key(&mut app, Key::D, false);
        assert_eq!(app.session.current.id, first);
        key(&mut app, Key::Escape, false);
        assert!(app.draft.is_none());
        for mode in [ThemePreference::Light, ThemePreference::Dark] {
            ctx.set_theme(mode);
            for (palette, _) in PALETTES {
                ctx.run_ui(egui::RawInput::default(), |ui| {
                    palette.apply(ui);
                    let v = ui.visuals();
                    for bg in [v.panel_fill, v.window_fill] {
                        assert!(contrast(v.hyperlink_color, bg) >= 4.5);
                        assert!(contrast(v.weak_text_color(), bg) >= 4.5);
                    }
                    details(ui, &app.session.current, None);
                })
                .textures_delta
                .clear();
            }
        }
    }

    #[test]
    fn phosphor_is_opt_in_and_only_in_dark_mode() {
        let ctx = egui::Context::default();
        ctx.set_theme(ThemePreference::Dark);
        for (palette, _) in PALETTES {
            assert!(!palette.crt(false));
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                palette.apply(ui);
                ui.label("Sample");
                if palette.crt(true) {
                    crt_finish(ui);
                }
            });
            output.textures_delta.clear();
            let halo = output.shapes.iter().any(|entry| {
                matches!(&entry.shape, egui::Shape::Vec(layers) if layers.len() > 1 && layers.iter().all(|layer| matches!(layer, egui::Shape::Text(_))))
            });
            assert_eq!(halo, matches!(palette, Palette::Green | Palette::Amber));
        }
    }

    #[test]
    fn writer_is_inside_its_clip_even_in_short_windows() {
        let ctx = egui::Context::default();
        let mut app = Desktop::new(Session::new(42, Filter::default()).unwrap());
        for (width, height) in [
            (420., 380.),
            (620., 380.),
            (940., 380.),
            (940., 720.),
            (1280., 900.),
        ] {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(width, height));
            app.wide = width > 600.;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| app.draw(ui),
            );
            output.textures_delta.clear();
            let (rect, clip) = ctx
                .tessellate(output.shapes, output.pixels_per_point)
                .iter()
                .find_map(|item| {
                    if let egui::epaint::Primitive::Mesh(mesh) = &item.primitive
                        && mesh.texture_id != egui::TextureId::default()
                    {
                        Some((mesh.calc_bounds(), item.clip_rect))
                    } else {
                        None
                    }
                })
                .expect("writer mesh");
            assert!(
                clip.expand(1.).contains_rect(rect) && screen.contains_rect(rect),
                "{rect:?} {clip:?}"
            );
            assert!(rect.center().x > screen.center().x && rect.center().y > screen.center().y);
            assert!((rect.width() / rect.height() - 96. / 76.).abs() < 0.03);
        }
    }

    #[test]
    fn retro_picker_covers_machine_routes() {
        let targets: BTreeSet<_> = RETRO_GROUPS
            .iter()
            .flat_map(|(_, targets)| targets.iter().copied())
            .filter(|s| !s.is_empty())
            .collect();
        let machines: BTreeSet<_> = routes()
            .iter()
            .filter(|r| r.legacy() && r.id != "fixed-form-fortran")
            .map(|r| r.targets[0].as_str())
            .collect();
        assert_eq!(targets, machines);
    }

    #[test]
    fn compact_toolbar_stays_visible() {
        let ctx = egui::Context::default();
        let mut app = Desktop::new(Session::new(73, Filter::default()).unwrap());
        ctx.set_theme(ThemePreference::Dark);
        for (width, palette) in [420., 640., 700., 800., 940.]
            .into_iter()
            .flat_map(|width| [Palette::Neutral, Palette::Amber].map(|palette| (width, palette)))
        {
            app.palette = palette;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 380.));
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| app.draw(ui),
            );
            output.textures_delta.clear();
            for label in [
                "Discover",
                "Collection  0",
                "AI off",
                "Undo",
                "Advanced",
                "Native apps",
                "Retro games",
                "Cloud services",
            ] {
                let bounds = output
                    .shapes
                    .iter()
                    .find_map(|item| {
                        let shape = match &item.shape {
                            egui::Shape::Vec(layers) => layers.last()?,
                            shape => shape,
                        };
                        if let egui::Shape::Text(t) = shape
                            && t.galley.text() == label
                        {
                            Some(t.visual_bounding_rect())
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| panic!("Missing {label} at {width}"));
                assert!(
                    screen.contains_rect(bounds),
                    "{label} at {width}: {bounds:?}"
                );
            }
        }
    }

    #[test]
    fn pointer_review_and_appearance_menu() {
        let ctx = egui::Context::default();
        let mut app = Desktop::new(Session::new(73, Filter::default()).unwrap());
        let render = |app: &mut Desktop, events| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(940., 720.),
                )),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| app.draw(ui));
            output.textures_delta.clear();
            output.shapes
        };
        // Resolve targets from rendered labels so font and layout changes are harmless.
        let click = |app: &mut Desktop, label: &str| {
            render(app, vec![]);
            let pos = render(app, vec![])
                .iter()
                .find_map(|item| match &item.shape {
                    egui::Shape::Path(p)
                        if label == "Save"
                            && p.points.len() == 13
                            && p.points[3].y < p.points[10].y =>
                    {
                        Some(p.points[0] + vec2(5., 2.))
                    }
                    egui::Shape::Circle(c) if label == "Settings" && c.radius == 3. => {
                        Some(c.center)
                    }
                    egui::Shape::Text(t) if t.galley.text() == label => {
                        Some(t.pos + t.galley.size() * 0.5)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing control {label}"));
            for pressed in [true, false] {
                render(
                    app,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
        };
        // Native clipboard checks are opt-in so a normal test run never overwrites user data.
        if std::env::var("IDEATE_TEST_NATIVE_CLIPBOARD").as_deref() != Ok("1") {
            app.clipboard.capture = Some(String::new());
        }
        let copied = |clipboard: &mut BriefClipboard| {
            if let Some(text) = &clipboard.capture {
                text.clone()
            } else {
                clipboard
                    .native
                    .as_mut()
                    .unwrap()
                    .get_text()
                    .unwrap()
                    .replace("\r\n", "\n")
            }
        };
        app.welcome = true;
        let receipt = app.session.current.clone();
        click(&mut app, "Adventurous");
        click(&mut app, "Morse");
        click(&mut app, "Make my own mix");
        click(&mut app, "Favorite");
        assert_eq!(app.favorites, "utility");
        click(&mut app, "Exclude");
        assert_eq!(app.exclude, "utility");
        assert!(app.favorites.is_empty());
        click(&mut app, "Exclude");
        assert!(app.exclude.is_empty());
        click(&mut app, "Hide categories");
        click(&mut app, "Done");
        assert!(!app.welcome && app.wide);
        assert_eq!(app.cast.selected, "morse");
        assert_eq!(app.session.current, receipt);
        app.wide = false;
        click(&mut app, "Another angle");
        click(&mut app, "Copy brief");
        assert!(copied(&mut app.clipboard).contains(&receipt.angle(1)));
        click(&mut app, "Copy handoff");
        assert!(copied(&mut app.clipboard).contains(&receipt.angle(1)));
        assert_eq!(app.session.current, receipt);
        click(&mut app, "Save");
        assert_eq!(app.session.saved.len(), 1);
        click(&mut app, "Collection  1");
        assert!(app.collection);
        click(&mut app, "Copy brief");
        assert!(app.notice.starts_with("Copied"), "{}", app.notice);
        assert_eq!(copied(&mut app.clipboard), app.session.saved[0].markdown());
        click(&mut app, "Copy handoff");
        assert_eq!(
            copied(&mut app.clipboard),
            ideate::handoff::handoff(&app.session.saved[0], None, false)
        );
        click(&mut app, "Delete");
        assert!(app.session.saved.is_empty());
        click(&mut app, "Undo");
        assert_eq!(app.session.saved.len(), 1);
        click(&mut app, "Discover");
        for (label, _, mut filter) in quick_filters().into_iter().skip(1) {
            click(&mut app, label);
            filter.prefer = app.cast.preference();
            filter.die = "d6".into();
            assert_eq!(app.session.filter, filter);
            assert!(filter.matches(&app.session.current.route));
            assert_eq!(app.session.current.kind, filter.kind);
            app.session.current.validate().unwrap();
        }
        click(&mut app, "All ideas");
        assert_eq!(
            app.session.filter,
            Filter {
                die: "d6".into(),
                prefer: app.cast.preference(),
                ..Default::default()
            }
        );
        click(&mut app, "Advanced");
        click(&mut app, "Reset");
        click(&mut app, "Any");
        click(&mut app, "service");
        click(&mut app, "Any");
        click(&mut app, "community");
        click(&mut app, "Apply filters");
        assert!(app.draft.is_none());
        assert_eq!(app.session.filter.kind, "service");
        assert_eq!(app.session.filter.topic, "community");
        click(&mut app, "Copy brief");
        assert!(app.notice.starts_with("Copied"), "{}", app.notice);
        assert_eq!(copied(&mut app.clipboard), app.session.current.markdown());
        click(&mut app, "Settings");
        #[cfg(feature = "local-ai")]
        {
            click(&mut app, "Agent");
            let lead = app.cast.team[0].clone();
            click(&mut app, &lead.name);
            assert_eq!(app.dream_writer(), Some(&lead));
            assert_eq!(app.dream_minutes, 5);
            click(&mut app, "Whole team");
            assert!(app.dream_writer().is_none());
        }
        click(&mut app, "Lead");
        assert_eq!(app.settings_page, SettingsPage::Writer);
        click(&mut app, "Rolls");
        assert_eq!(app.settings_page, SettingsPage::Rolls);
        click(&mut app, "Appearance");
        let dir = prefs_folder();
        app.settings = Some(dir.join("appearance.json"));
        app.session = Session::load(&dir).unwrap();
        app.session.keep_card(receipt.clone()).unwrap();
        let original = std::fs::read(dir.join("collection.json")).unwrap();
        click(&mut app, "Amber");
        assert!(app.palette == Palette::Amber);
        assert!(app.mode == ThemePreference::Dark);
        click(&mut app, "Reduce motion");
        assert!(app.reduced_motion);
        for (label, mode) in [
            ("Light", ThemePreference::Light),
            ("Dark", ThemePreference::Dark),
            ("System", ThemePreference::System),
        ] {
            click(&mut app, label);
            let fresh = egui::Context::default();
            let mut reopened = Desktop::new(Session::load(&dir).unwrap());
            reopened.settings = app.settings.clone();
            reopened.restore_appearance(&fresh).unwrap();
            assert!(reopened.mode == mode && reopened.palette == Palette::Neutral);
            assert!(reopened.reduced_motion);
            assert_eq!(reopened.session.saved, std::slice::from_ref(&receipt));
            for theme in [egui::Theme::Light, egui::Theme::Dark] {
                let input = egui::RawInput {
                    system_theme: Some(theme),
                    ..Default::default()
                };
                fresh
                    .run_ui(input, |ui| {
                        reopened.draw(ui);
                        let dark = mode == ThemePreference::Dark
                            || (mode == ThemePreference::System && theme == egui::Theme::Dark);
                        assert_eq!(ui.visuals().panel_fill, Palette::Neutral.colors(dark)[0]);
                    })
                    .textures_delta
                    .clear();
            }
            assert_eq!(
                std::fs::read(dir.join("collection.json")).unwrap(),
                original
            );
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(feature = "local-ai")]
    #[test]
    fn finished_ideas_follow_each_other_and_copy_whole() {
        let dir = idea_card::tests::folder("flow");
        let ctx = egui::Context::default();
        let mut app = Desktop::new(Session::new(42, Filter::default()).unwrap());
        app.clipboard.capture = Some(String::new());
        app.preview.directory = Some(dir.clone());
        app.local.set_directory(Some(dir.clone()));
        let deck = ideate::Deck::new(app.personalized(Filter::default()), 9).unwrap();
        let cards = [deck.at(0), deck.at(1)];
        for (card, name) in cards.iter().zip(["Late Start", "Good Boy"]) {
            let result = idea_card::tests::finished(card, name);
            app.local
                .pantry
                .as_mut()
                .unwrap()
                .put(card, &result)
                .unwrap();
        }
        // Somebody's own idea has another platform. Afterwards everything goes back to normal.
        let phones = Filter {
            platform: "ios,android".into(),
            ..Default::default()
        };
        let own = ideate::Deck::new(phones.clone(), 5).unwrap().at(0);
        let mut result = idea_card::tests::finished(&own, "Ghost Light");
        result["asked"] = serde_json::json!("A lighthouse for ghosts");
        app.local
            .pantry
            .as_mut()
            .unwrap()
            .put(&own, &result)
            .unwrap();
        let render = |app: &mut Desktop, width: f32| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(width, 3000.),
                )),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| app.draw(ui));
            output.textures_delta.clear();
            let mut words = vec![];
            for item in &output.shapes {
                if let egui::Shape::Text(t) = &item.shape {
                    words.push(t.galley.text().to_owned());
                }
            }
            words
        };
        app.kitchen.open = true;
        app.kitchen.peek = true;
        assert!(
            render(&mut app, 940.)
                .iter()
                .any(|w| w == "Read 3 finished ideas")
        );
        app.read_on();
        app.reduced_motion = true;
        assert_eq!(app.session.current, own);
        for width in [420., 1300.] {
            let words = render(&mut app, width);
            assert!(words.iter().any(|w| w == "Ghost Light"));
            assert!(!words.iter().any(|w| w == "ALSO PITCHED"));
            let key = idea_card::page_key(&own, app.preview.sheet.as_ref().unwrap());
            for (page, expected) in [
                (Page::Team, "ALSO PITCHED"),
                (Page::Team, "Pitch 1"),
                (Page::Details, "Lamp"),
                (Page::Questions, "BIGGEST RISK"),
                (Page::Refine, "TALK TO MORSE"),
                (Page::Share, "Copy handoff"),
                (Page::Pitch, "Copy pitch"),
            ] {
                ctx.data_mut(|d| d.insert_temp(key, page));
                assert!(
                    render(&mut app, width).iter().any(|w| w == expected),
                    "{expected} at {width}"
                );
            }
        }
        assert_eq!(app.target(), Filter::default());
        app.act(Action::Delete);
        assert_eq!(app.session.current, cards[0]);
        assert_eq!(ideate::pantry::goal(&app.target()), Filter::default());
        app.act(Action::Keep);
        assert_eq!(app.session.current, cards[1]);
        app.act(Action::Undo);
        assert_eq!(app.session.current, cards[0]);
        assert_eq!(app.local.pantry.as_ref().unwrap().stocked(), 2);
        app.act(Action::Keep);
        app.act(Action::Delete);
        assert!(
            app.local
                .pantry
                .as_ref()
                .unwrap()
                .read(&app.session.current.id)
                .is_none()
        );
        app.collection = true;
        render(&mut app, 940.);
        let words = render(&mut app, 940.);
        assert!(words.iter().any(|w| w == "Late Start"), "{words:?}");
        app.query = "nine places".into();
        assert!(
            render(&mut app, 940.)
                .iter()
                .any(|w| w == "Late Start" || w == "No matching ideas")
        );
        // Sorting raw ones puts the good ones in front.
        app.collection = false;
        app.kitchen.open = true;
        app.kitchen.sorting = true;
        app.next_raw();
        let first = app.kitchen.raw.clone().unwrap();
        app.pick_raw(true);
        let second = app.kitchen.raw.clone().unwrap();
        app.pick_raw(false);
        assert!(
            app.kitchen
                .raw
                .as_ref()
                .is_some_and(|c| *c != first && *c != second)
        );
        assert_eq!(app.local.pantry.as_ref().unwrap().wanted(), [first]);
        render(&mut app, 420.);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_project_folder_is_offered_and_never_overwritten() {
        let card = Session::new(4, Filter::default()).unwrap().current;
        let mut slot = None;
        Starting::toggle(&mut slot, &card, "Good Boy");
        assert!(slot.as_ref().unwrap().path.ends_with("good-boy"));
        let ctx = egui::Context::default();
        ctx.run_ui(egui::RawInput::default(), |ui| {
            let mut board = BriefClipboard::default();
            let preview = Preview::default();
            assert!(Starting::show(&mut slot, ui, &card, &preview, &mut board).is_none());
        })
        .textures_delta
        .clear();
        Starting::toggle(&mut slot, &card, "Good Boy");
        assert!(slot.is_none());
        let here = std::env::temp_dir();
        assert!(ideate::projects::start(&here, &card, None, None).is_err());
    }

    #[test]
    fn lab_renders_the_shared_directions_on_desktop() {
        let card = ideate::Deck::new(
            Filter {
                kind: "game".into(),
                family: "grid".into(),
                platform: "c64".into(),
                ..Default::default()
            },
            12281,
        )
        .unwrap()
        .at(0);
        let ctx = egui::Context::default();
        for (index, selection) in ["auto", "peanut-butter,ants", "surfing,vampires"]
            .iter()
            .enumerate()
        {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(840., 2300.),
                    )),
                    ..Default::default()
                },
                |ui| {
                    let key = ui.make_persistent_id(("lab-study", &card.id));
                    ui.data_mut(|d| d.insert_temp(key, index));
                    concept_lab(ui, &card);
                },
            );
            output.textures_delta.clear();
            for d in card.lab(selection).unwrap().directions {
                assert!(output.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().contains(&d.name))),"{}",d.name);
            }
        }
    }

    #[test]
    fn incompatible_saved_route_does_not_explain_the_original_stack() {
        let card = ideate::Deck::new(
            Filter {
                kind: "game".into(),
                family: "spatial".into(),
                platform: "windows".into(),
                ..Default::default()
            },
            8061,
        )
        .unwrap()
        .at(0);
        let notes = serde_json::json!({"parent":card.id,"build":{"route":"renpy","why":"Rejected rationale"}});
        let mut output = egui::Context::default().run_ui(egui::RawInput::default(), |ui| {
            details(ui, &card, Some(&notes));
        });
        output.textures_delta.clear();
        let visible = |term: &str| {
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text().contains(term)))
        };
        assert!(visible("Saved route renpy") && visible("original raylib"));
        assert!(!visible("Rejected rationale"));
    }

    #[test]
    fn blood_desktop_shows_the_terminal_scope_and_qualification_limit() {
        let ctx = egui::Context::default();
        for (kind, family) in [("tool", "data"), ("game", "grid")] {
            let mut app = Desktop::new(Session::new(137, Filter::default()).unwrap());
            app.act(Action::Filters);
            app.draft = Some(Filter {
                kind: kind.into(),
                family: family.into(),
                language: "blood".into(),
                platform: "linux".into(),
                ..Default::default()
            });
            app.act(Action::Apply);
            assert!(app.draft.is_none(), "{}", app.notice);
            let card = &app.session.current;
            assert_eq!(card.route.id, "blood-cli");
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(900., 2400.),
                    )),
                    ..Default::default()
                },
                |ui| {
                    pitch(ui, card, false);
                    details(ui, card, None);
                },
            );
            output.textures_delta.clear();
            for term in ["Blood", "terminal", "pre-alpha", "has not built"] {
                assert!(output.shapes.iter().any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().contains(term))),"{term}");
            }
        }
    }

    #[test]
    fn discover_collection_and_filters_render_headlessly() {
        let session = Session::new(42, Filter::default()).unwrap();
        let mut app = Desktop::new(session);
        let ctx = egui::Context::default();
        let draw = |app: &mut Desktop| {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui));
            output.textures_delta.clear();
            assert!(!output.shapes.is_empty());
        };
        draw(&mut app);
        let original = app.session.current.id.clone();
        app.act(Action::Keep);
        assert_eq!(app.session.saved[0].id, original);
        assert!(app.celebrate);
        app.collection = true;
        app.session.saved[0].shiny = true;
        app.shiny_only = true;
        draw(&mut app);
        app.query = "no such card 12345".into();
        draw(&mut app);
        app.act(Action::Remove(0));
        assert!(app.session.saved.is_empty());
        draw(&mut app);
        app.act(Action::Undo);
        assert_eq!(app.session.saved.len(), 1);
        app.collection = false;
        app.act(Action::Filters);
        draw(&mut app);
        app.draft.as_mut().unwrap().language = "unknown-language".to_string();
        app.act(Action::Apply);
        assert!(app.draft.is_some());
        app.act(Action::Filters);
        app.reduced_motion = true;
        app.reveal = None;
        app.act(Action::Delete);
        assert!(app.reveal.is_none());
        draw(&mut app);
    }
}
