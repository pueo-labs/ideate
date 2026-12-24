#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[path = "desktop/dice.rs"]
mod dice;
#[path = "desktop/writers.rs"]
mod writers;
use writers::Pose;

use eframe::egui::{
    self, Button, Color32, Frame, Key, RichText, Stroke, ThemePreference, Ui, vec2,
};
use ideate::{Card, Filter, Session, display_name, routes};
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
        let ranked = finalists.then(|| ideate::finalists(&dir)).transpose()?;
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
    (!text.is_empty() && text.len() <= 16 * 1024).then(|| text.to_owned())
}

type Stamp = Option<(u64, std::time::SystemTime)>;

#[derive(Default)]
struct Preview {
    directory: Option<PathBuf>,
    key: Option<(String, Stamp, Stamp)>,
    image: Option<egui::TextureHandle>,
    text: Option<String>,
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
            self.text = key
                .2
                .and_then(|_| read_bounded(&json, 65536).ok())
                .and_then(|bytes| critique(&bytes, id));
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
            ui.weak("Saved · Unverified");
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
            .with_inner_size([940., 720.])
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
            if let Some(path) = std::env::var_os("IDEATE_WRITER")
                && let Err(error) = app.cast.add(Path::new(&path))
            {
                app.notice = format!("Could not load writer. {error}");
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
            if app.local.wanted {
                let card = app.session.current.id.clone();
                app.local.connect(&cc.egui_ctx, Some(card));
            }
            Ok(Box::new(app))
        }),
    );
    #[cfg(feature = "local-ai")]
    ideate::connect::stop();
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
    // Read old profiles without keeping the retired switch.
    #[serde(default, skip_serializing, rename = "smoke")]
    legacy_smoke: bool,
    #[serde(default = "writers::default_id")]
    writer: String,
    mode: String,
    palette: String,
    reduced_motion: bool,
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
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut data = Vec::new();
    file.take(4097)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    parse_palette(&data)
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
            Self::Neutral => preference,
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

fn tag(ui: &mut Ui, label: &str) {
    ui.label(
        RichText::new(label.to_uppercase())
            .size(12.)
            .monospace()
            .color(ui.visuals().hyperlink_color),
    );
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
    tag(ui, "Shiny");
}

fn details(ui: &mut Ui, card: &Card) {
    let short = card.is_seed();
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

fn pitch(ui: &mut Ui, card: &Card, compact: bool) {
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
    let large = !compact && ui.available_width() > 480.;
    ui.label(headline(ui, &card.title, if large { 40. } else { 24. }));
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
            details(ui, card);
        }
        return;
    }
    if !card.concepts().is_empty() {
        let mut what = ideate::label(card).to_owned();
        what[..1].make_ascii_uppercase();
        ui.label(RichText::new(what).size(size));
        if !compact {
            ui.add_space(20.);
        } else if show_more(ui, ("build", &card.id), "Build details and sources") {
            details(ui, card);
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
        details(ui, card);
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
            ui.heading("Advanced filters");
            ui.label("Choose a starting point or leave it open for a surprise.");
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
            picker(
                ui,
                "Languages (any)",
                &mut draft.language,
                catalog
                    .iter()
                    .flat_map(|r| &r.languages)
                    .map(String::as_str),
                true,
            );
            picker(
                ui,
                "Stacks (any)",
                &mut draft.stack,
                catalog.iter().map(|r| r.id.as_str()),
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
            ui.weak(format!(
                "{candidates} matching stacks before pitch and tone checks"
            ));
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

#[cfg(feature = "local-ai")]
mod local_panel {
    use super::*;
    use std::sync::mpsc::{self, Receiver, TryRecvError};

    use ideate::connect::{Link, STARTER, STARTER_SIZE, Trouble};

    enum Reply {
        Connected(Result<Link, Trouble>),
        Downloaded(Result<(), String>),
        Models(Vec<String>, Vec<String>),
        Suggestion(String, String, Result<String, String>),
        Mockup(String, Result<PathBuf, String>),
    }

    enum Mockup {
        Working,
        Saved(PathBuf),
        Failed(String),
    }

    fn image_path(directory: &Path, id: &str) -> Result<PathBuf, String> {
        if id.is_empty()
            || id.len() > 128
            || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err("Invalid card ID".into());
        }
        if directory.is_symlink() {
            return Err("Choose a real preview folder instead of a symbolic link.".into());
        }
        let path = directory.join(format!("{id}.png"));
        match path.symlink_metadata() {
            Ok(_) => Err("A mockup already exists for this card. It will be preserved.".into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(path),
            Err(e) => Err(e.to_string()),
        }
    }

    fn render_mockup(
        card: &Card,
        directory: &Path,
        port: u16,
        scene: &str,
    ) -> Result<PathBuf, String> {
        let path = image_path(directory, &card.id)?;
        std::fs::create_dir_all(directory).map_err(|e| e.to_string())?;
        let file = path.to_str().ok_or("Expected a UTF-8 preview path")?;
        // The adapter uses create_new, including if another process writes after our preflight.
        ideate::local::preview_scene(card, file, port, scene)?;
        Ok(path)
    }

    pub(super) struct Panel {
        /// The person asked for AI. It stays set while a connection is being repaired.
        pub(super) wanted: bool,
        connector: fn(&str) -> Result<Link, Trouble>,
        trouble: Option<Trouble>,
        /// A dropped connection gets one more try before anyone hears about it.
        retried: bool,
        /// Notes arrive under the card, so the card stays on screen while they are written.
        inline: bool,
        fetching: Option<Receiver<String>>,
        copied: bool,
        automatic: bool,
        queued: Option<String>,
        port: u16,
        read_docs: bool,
        pub(super) writer: String,
        image_port: u16,
        scene: (String, String),
        suggested_scene: Option<(String, String)>,
        directory: Option<PathBuf>,
        mockup: Option<(String, Mockup)>,
        model: String,
        locale: String,
        models: Vec<String>,
        pending: Option<Receiver<Reply>>,
        focus: Option<(String, &'static str, Option<Receiver<&'static str>>)>,
        status: String,
        suggestion: Option<(String, String, Result<String, String>)>,
    }
    impl Default for Panel {
        fn default() -> Self {
            Self {
                wanted: false,
                connector: ideate::connect::connect,
                trouble: None,
                retried: false,
                inline: false,
                fetching: None,
                copied: false,
                automatic: false,
                queued: None,
                port: ideate::local::text_port(),
                read_docs: false,
                writer: String::new(),
                image_port: 7860,
                scene: Default::default(),
                suggested_scene: None,
                directory: None,
                mockup: None,
                model: String::new(),
                locale: "en".into(),
                models: Vec::new(),
                pending: None,
                focus: None,
                status: String::new(),
                suggestion: None,
            }
        }
    }
    impl Panel {
        pub(super) fn set_directory(&mut self, directory: Option<PathBuf>) {
            self.directory = directory;
        }

        fn image_notice(&self, id: &str) -> Option<&Mockup> {
            self.mockup
                .as_ref()
                .filter(|(parent, _)| parent == id)
                .map(|(_, result)| result)
        }

        fn worker_error(&mut self, message: String) {
            self.turn_off();
            if let Some((_, state @ Mockup::Working)) = &mut self.mockup {
                *state = Mockup::Failed(message);
            } else {
                self.status = message;
            }
        }

        fn start(&mut self, ctx: &egui::Context, job: impl FnOnce() -> Reply + Send + 'static) {
            if self.pending.is_some() {
                return;
            }
            let (tx, rx) = mpsc::channel();
            let ctx = ctx.clone();
            match std::thread::Builder::new()
                .name("ideate-local".into())
                .spawn(move || {
                    let _ = tx.send(job());
                    ctx.request_repaint();
                }) {
                Ok(_) => self.pending = Some(rx),
                Err(error) => self.worker_error(error.to_string()),
            }
        }
        /// Find a server, start one if it is only installed, pick a model and switch AI on.
        pub(super) fn connect(&mut self, ctx: &egui::Context, card: Option<String>) {
            self.wanted = true;
            self.trouble = None;
            self.queued = card;
            self.status = "Looking for a local model...".into();
            let (connector, model) = (self.connector, self.model.trim().to_owned());
            self.start(ctx, move || Reply::Connected(connector(&model)));
        }
        fn fetch(&mut self, ctx: &egui::Context, port: u16) {
            let (tx, rx) = mpsc::channel();
            self.fetching = Some(rx);
            self.status = "Downloading · Getting ready".into();
            let wake = ctx.clone();
            self.start(ctx, move || {
                Reply::Downloaded(ideate::connect::download(port, STARTER, |line| {
                    let _ = tx.send(line);
                    wake.request_repaint();
                }))
            });
        }
        pub(super) fn poll(&mut self, ctx: &egui::Context) {
            if let Some(lines) = &self.fetching
                && let Some(line) = lines.try_iter().last()
            {
                self.status = line;
            }
            let mut reconnect = false;
            if let Some((_, label, Some(progress))) = &mut self.focus {
                while let Ok(next) = progress.try_recv() {
                    *label = next;
                }
            }
            let Some(rx) = &self.pending else {
                self.focus = None;
                return;
            };
            match rx.try_recv() {
                Ok(Reply::Models(models, runtimes)) => {
                    let mut tags = models;
                    tags.sort();
                    tags.dedup();
                    self.status = if tags.is_empty() {
                        "No local models found. Check the Ollama or llama.cpp port.".to_string()
                    } else {
                        format!("{} local models", tags.len())
                    };
                    if !runtimes.is_empty() {
                        let summary = runtimes.join(", ");
                        self.status.push_str(" · ");
                        self.status.extend(summary.chars().take(160));
                    }
                    self.models = tags;
                }
                Ok(Reply::Connected(Ok(link))) => {
                    self.port = link.port;
                    self.models = link.models;
                    self.status = format!("Connected to {}", link.model);
                    self.model = link.model;
                    self.automatic = self.wanted;
                }
                Ok(Reply::Connected(Err(trouble))) => {
                    self.turn_off();
                    self.status.clear();
                    self.trouble = Some(trouble);
                }
                Ok(Reply::Downloaded(result)) => {
                    self.fetching = None;
                    match result {
                        Ok(()) => reconnect = true,
                        Err(error) => self.status = error,
                    }
                }
                Ok(Reply::Suggestion(id, model, result)) => {
                    let result = result.and_then(|response| {
                        let text = critique(response.as_bytes(), &id)
                            .ok_or_else(|| "Invalid or mismatched model response".to_string())?;
                        self.suggested_scene = serde_json::from_str::<serde_json::Value>(&response)
                            .ok()
                            .and_then(|v| v["scene"].as_str().map(|s| (id.clone(), s.to_string())));
                        Ok(text)
                    });
                    self.status.clear();
                    // One poor set of notes is no reason to switch off. A lost server is.
                    if self.automatic
                        && let Err(message) = &result
                        && (message.starts_with("Local adapter") || message.contains("unavailable"))
                    {
                        if self.retried {
                            self.turn_off();
                            self.status = format!("AI turned off. {message}");
                        } else {
                            self.retried = true;
                            self.queued.get_or_insert_with(|| id.clone());
                            reconnect = true;
                        }
                    } else if result.is_ok() {
                        self.retried = false;
                    }
                    self.suggestion = Some((id, model, result));
                }
                Ok(Reply::Mockup(id, result)) => {
                    self.mockup = Some((
                        id,
                        match result {
                            Ok(path) => Mockup::Saved(path),
                            Err(error) => Mockup::Failed(error),
                        },
                    ));
                    // Preview::load checks this card's PNG stamp on the next paint.
                    ctx.request_repaint();
                }
                Err(TryRecvError::Disconnected) => self.worker_error("Local worker stopped".into()),
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(250));
                    return;
                }
            }
            self.pending = None;
            self.focus = None;
            if reconnect && self.wanted {
                let card = self.queued.take();
                self.connect(ctx, card);
            }
        }
        /// Only a mockup takes over the screen.
        pub(super) fn focused(&self, id: &str) -> Option<&'static str> {
            (!self.inline).then(|| self.stage(id)).flatten()
        }
        fn stage(&self, id: &str) -> Option<&'static str> {
            self.focus
                .as_ref()
                .filter(|(parent, _, _)| parent == id && self.working())
                .map(|(_, label, _)| *label)
        }
        pub(super) fn minimize(&mut self) {
            self.focus = None;
        }
        pub(super) fn working(&self) -> bool {
            self.pending.is_some()
        }
        pub(super) fn label(&self, id: Option<&str>, critique: bool) -> &'static str {
            if self.pending.is_some()
                && !matches!(&self.mockup, Some((parent, Mockup::Working)) if id != Some(parent.as_str()))
            {
                if self.wanted && !self.automatic {
                    "AI connecting..."
                } else if self.automatic {
                    "AI on · working"
                } else {
                    "AI working..."
                }
            } else if self.automatic {
                "AI on"
            } else if critique
                || id.is_some_and(|id| {
                    matches!(self.matching(id), Some((_, Ok(_))))
                        || matches!(self.image_notice(id), Some(Mockup::Saved(_)))
                })
            {
                "AI assisted"
            } else {
                "AI off"
            }
        }

        pub(super) fn controls(&mut self, ui: &mut Ui, card: Option<&Card>) {
            ui.set_width((ui.ctx().content_rect().width() - 52.).clamp(200., 338.));
            ui.strong("Local AI");
            if self.automatic {
                ui.label(format!("{} · {}", self.model, self.locale));
                ui.weak(if self.read_docs {
                    "Online source checks on each roll."
                } else {
                    "Local refinement only. Online checks are off."
                });
                if ui.button("Turn AI off").clicked() {
                    self.wanted = false;
                    self.turn_off();
                    self.minimize();
                    ideate::connect::stop();
                }
                if self.working() {
                    ui.weak("The current request will finish.");
                }
            } else {
                ui.weak("Takes each idea further. What it could become, how it plays or works, the biggest risk and what to build first. It runs on this computer and your card never changes.");
                self.switch(ui, card);
            }
            if !self.writer.is_empty() {
                ui.weak(format!(
                    "Design perspective · {}",
                    ideate::display_name(&self.writer)
                ));
            }
            ui.add_enabled_ui(self.pending.is_none(), |ui| self.inputs(ui, card));
        }
        /// One button. Everything it needs, it finds, and when it can't it says what to do.
        fn switch(&mut self, ui: &mut Ui, card: Option<&Card>) {
            if ui
                .add_enabled(self.pending.is_none(), Button::new("Turn AI on"))
                .clicked()
            {
                self.connect(ui.ctx(), card.map(|c| c.id.clone()));
            }
            if !self.status.is_empty() {
                ui.weak(&self.status);
            }
            let Some(trouble) = self.trouble.clone() else {
                return;
            };
            ui.label(trouble.next_step());
            if let Trouble::NoModels { port } = trouble
                && ui
                    .add_enabled(
                        self.pending.is_none(),
                        Button::new(format!("Download {STARTER}, {STARTER_SIZE}")),
                    )
                    .clicked()
            {
                self.wanted = true;
                self.queued = card.map(|c| c.id.clone());
                self.fetch(ui.ctx(), port);
            }
            if ui
                .add(quiet(if self.copied {
                    "Copied. Paste it into your assistant"
                } else {
                    "Copy a request for an AI assistant"
                }))
                .on_hover_text("Claude, Codex or another assistant that can run commands can set this up for you")
                .clicked()
            {
                ui.ctx().copy_text(trouble.help_prompt());
                self.copied = true;
            }
        }
        fn turn_off(&mut self) {
            self.automatic = false;
            self.queued = None;
        }

        pub(super) fn roll(&mut self, id: &str) {
            if self.automatic {
                self.queued = Some(id.to_owned());
            }
        }

        // Never send skipped cards later. Only the latest visible Discover roll is eligible.
        pub(super) fn advance(&mut self, ctx: &egui::Context, card: &Card) {
            if !self.automatic || self.working() {
                return;
            }
            if self.queued.take().as_deref() == Some(&card.id) {
                self.refine(ctx, card.clone());
            }
        }

        fn refine(&mut self, ctx: &egui::Context, card: Card) {
            let model = self.model.trim().to_owned();
            let locale = self.locale.trim().to_owned();
            let port = self.port;
            let read_docs = self.read_docs;
            let writer = self.writer.clone();
            self.status = "Waiting for local model...".into();
            self.suggestion = None;
            self.suggested_scene = None;
            let (tx, rx) = mpsc::channel();
            self.inline = true;
            self.focus = Some((card.id.clone(), "Reading the idea", Some(rx)));
            self.start(ctx, move || {
                let result = ideate::local::refine(
                    &card,
                    ideate::local::Refinement {
                        model: &model,
                        port,
                        locale: &locale,
                        read_docs,
                        writer: &writer,
                    },
                    |stage| {
                        let _ = tx.send(stage);
                    },
                );
                Reply::Suggestion(card.id, model, result)
            });
        }

        fn inputs(&mut self, ui: &mut Ui, card: Option<&Card>) {
            if !self.automatic && show_more(ui, "ai-settings", "AI settings") {
                ui.horizontal(|ui| {
                    ui.label("Text server port");
                    if ui
                        .add(egui::DragValue::new(&mut self.port).range(1..=65535))
                        .changed()
                    {
                        self.models.clear();
                        self.status.clear();
                    }
                });
                if ui.button("Discover installed models").clicked() {
                    let port = self.port;
                    self.status = "Checking local tools...".into();
                    self.start(ui.ctx(), move || {
                        Reply::Models(
                            ideate::local::detect(port),
                            ideate::local::installed_runtimes(),
                        )
                    });
                }
                if !self.models.is_empty() {
                    egui::ScrollArea::vertical()
                        .max_height(114.)
                        .id_salt("models")
                        .show(ui, |ui| {
                            for model in &self.models {
                                if ui.selectable_label(self.model == *model, model).clicked() {
                                    self.model.clone_from(model);
                                }
                            }
                        });
                }
                let label = ui.label("Local model");
                ui.add(
                    egui::TextEdit::singleline(&mut self.model)
                        .hint_text("name:tag or llamacpp:alias")
                        .char_limit(180),
                )
                .labelled_by(label.id);
                let locale = ui.label("Response language");
                ui.add(
                    egui::TextEdit::singleline(&mut self.locale)
                        .hint_text("en")
                        .char_limit(32),
                )
                .labelled_by(locale.id);
                ui.checkbox(&mut self.read_docs, "Check docs and a reference online");
                if self.read_docs {
                    ui.weak("Fetch up to two stack pages, a comparison and an available platform version table. Sites receive no pitch or model data.");
                    if let Some(card) = card {
                        for url in card
                            .route
                            .sources
                            .iter()
                            .take(2)
                            .map(String::as_str)
                            .chain(ideate::local::reference(&card.family))
                            .chain(ideate::local::platform_source(card))
                        {
                            ui.weak(url);
                        }
                    }
                }
                let ready = card.is_some()
                    && !self.model.trim().is_empty()
                    && !self.locale.trim().is_empty();
                ui.weak("AI stays on for new ideas, and next time you open Ideate, until you turn it off. Images stay manual.");
                if self.read_docs {
                    ui.weak("Online checks will run for each refinement.");
                }
                if ui
                    .add_enabled(ready, quiet("Refine just this idea"))
                    .clicked()
                    && let Some(card) = card.cloned()
                {
                    self.refine(ui.ctx(), card);
                    ui.close();
                }
            }
            if self.directory.is_none() || !show_more(ui, "mockup", "Concept mockup") {
                return;
            }
            ui.strong("Concept mockup");
            ui.weak(
                "Send this idea to a local image server on 127.0.0.1 and save a PNG with the card.",
            );
            ui.horizontal(|ui| {
                ui.label("Image server port");
                ui.add(egui::DragValue::new(&mut self.image_port).range(1..=65535));
            });
            let Some(directory) = self.directory.as_ref() else {
                ui.weak("Set IDEATE_PREVIEWS to a writable folder to save mockups.");
                return;
            };
            if let Some(card) = card {
                if self.scene.0 != card.id {
                    self.scene = (card.id.clone(), String::new());
                }
                if let Some((id, scene)) = &self.suggested_scene
                    && id == &card.id
                    && ui.button("Use scene from refined idea").clicked()
                {
                    self.scene.1.clone_from(scene);
                }
                ui.add(
                    egui::TextEdit::multiline(&mut self.scene.1)
                        .hint_text("Optional scene direction")
                        .desired_rows(2)
                        .char_limit(600),
                );
            }
            let target = card.map(|c| image_path(directory, &c.id));
            if let Some(Err(message)) = &target {
                ui.weak(message);
            }
            if ui
                .add_enabled(
                    matches!(target, Some(Ok(_))) && self.pending.is_none(),
                    Button::new("Create and save mockup"),
                )
                .clicked()
                && let Some(card) = card.cloned()
            {
                let directory = directory.clone();
                let port = self.image_port;
                let scene = self.scene.1.clone();
                self.inline = false;
                self.focus = Some((
                    card.id.clone(),
                    "Drawing a concept with the local image server",
                    None,
                ));
                self.mockup = Some((card.id.clone(), Mockup::Working));
                self.status.clear();
                self.start(ui.ctx(), move || {
                    let result = render_mockup(&card, &directory, port, &scene);
                    Reply::Mockup(card.id, result)
                });
                ui.close();
            }
        }
        fn matching(&self, id: &str) -> Option<(&str, &Result<String, String>)> {
            self.suggestion
                .as_ref()
                .filter(|(parent, _, _)| parent == id)
                .map(|(_, model, text)| (model.as_str(), text))
        }
        pub(super) fn proposal(&self, id: &str) -> Option<&str> {
            self.matching(id)?.1.as_ref().ok().map(String::as_str)
        }

        /// Keep the notes on screen with a liked card. Notes already saved for it are left alone.
        pub(super) fn keep(&self, id: &str) -> Result<(), String> {
            let (Some((model, Ok(text))), Some(dir)) = (self.matching(id), &self.directory) else {
                return Ok(());
            };
            ideate::fidelity::save(dir, id, model, text).map(|_| ())
        }

        pub(super) fn show(&self, ui: &mut Ui, id: &str) {
            match self.image_notice(id) {
                Some(Mockup::Working) => {
                    ui.weak("Creating this card's mockup locally...");
                }
                Some(Mockup::Saved(path)) => {
                    ui.weak("Mockup saved")
                        .on_hover_text(path.display().to_string());
                }
                Some(Mockup::Failed(error)) => {
                    ui.strong("Could not create mockup");
                    ui.label(error);
                }
                None => {}
            }
            if self.inline
                && let Some(stage) = self.stage(id)
            {
                ui.separator();
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.strong("The workshop is on it");
                });
                ui.weak(stage);
            }
            if let Some((model, result)) = self.matching(id) {
                ui.separator();
                match result {
                    Ok(text) if !text.contains("Original acceptance test · ") => {
                        ui.strong("From the workshop");
                        ui.weak(format!("{model} · Unverified"));
                        ui.add_space(6.);
                        written(ui, text);
                    }
                    Ok(text) => {
                        ui.strong(format!("AI notes · {model} · Unverified"));
                        if let Some((idea, contract)) =
                            text.rsplit_once("\n\nOriginal acceptance test · ")
                        {
                            let (test, evidence) =
                                contract.split_once('\n').unwrap_or((contract, ""));
                            ui.strong("Keep this original test");
                            ui.label(test);
                            ui.add_space(6.);
                            ui.label(idea);
                            if !evidence.is_empty()
                                && show_more(ui, ("evidence", id), "Research notes")
                            {
                                ui.label(evidence.trim());
                            }
                        } else {
                            ui.label(text);
                        }
                    }
                    Err(error) => {
                        ui.strong("Refinement did not complete");
                        ui.label(error);
                    }
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn liked_cards_keep_their_notes_and_never_replace_them() {
            let root = std::env::temp_dir().join(format!("ideate-keep-{}", std::process::id()));
            let mut panel = Panel::default();
            panel.set_directory(Some(root.clone()));
            panel.keep("card-1").unwrap();
            assert!(!root.exists());
            panel.suggestion = Some(("card-1".into(), "small".into(), Ok("Try a jar.".into())));
            panel.keep("card-2").unwrap();
            assert!(!root.exists());
            panel.keep("card-1").unwrap();
            let file = root.join("card-1.json");
            let saved = std::fs::read(&file).unwrap();
            assert_eq!(critique(&saved, "card-1").as_deref(), Some("Try a jar."));
            panel.suggestion = Some(("card-1".into(), "small".into(), Ok("Another.".into())));
            panel.keep("card-1").unwrap();
            assert_eq!(std::fs::read(&file).unwrap(), saved);
            panel.suggestion = Some(("../up".into(), "small".into(), Ok("No.".into())));
            assert!(panel.keep("../up").is_err());
            std::fs::remove_dir_all(root).unwrap();
        }

        #[test]
        fn mockup_follows_the_requesting_card_and_preserves_files() {
            let ctx = egui::Context::default();
            let first = Session::new(1234, Filter::default()).unwrap().current;
            let second = Session::new(2345, Filter::default()).unwrap().current;
            let root = std::env::temp_dir().join(format!(
                "ideate-mockup-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            let mut panel = Panel::default();
            panel.set_directory(Some(root.clone()));
            let mut preview = Preview {
                directory: Some(root.clone()),
                ..Default::default()
            };
            assert!(image_path(&root, "../escape").is_err());
            let path = image_path(&root, &first.id).unwrap();
            ctx.run_ui(egui::RawInput::default(), |ui| {
                panel.controls(ui, Some(&first));
                preview.load(ui, &first.id);
            })
            .textures_delta
            .clear();
            assert!(panel.pending.is_none());
            assert!(!root.exists());
            assert!(preview.image.is_none());

            // Simulate completion after the user navigates away. No server or GPU.
            std::fs::create_dir(&root).unwrap();
            let bytes = include_bytes!("../../assets/mark.png");
            std::fs::write(&path, bytes).unwrap();
            assert!(image_path(&root, &first.id).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
            let (tx, rx) = mpsc::channel();
            panel.pending = Some(rx);
            panel.mockup = Some((first.id.clone(), Mockup::Working));
            assert_eq!(panel.label(Some(&first.id), false), "AI working...");
            assert_eq!(panel.label(Some(&second.id), false), "AI off");
            tx.send(Reply::Mockup(first.id.clone(), Ok(path.clone())))
                .unwrap();
            panel.poll(&ctx);
            assert!(
                matches!(panel.image_notice(&first.id), Some(Mockup::Saved(saved)) if saved == &path)
            );
            assert!(panel.image_notice(&second.id).is_none());
            assert_eq!(panel.label(Some(&first.id), false), "AI assisted");
            ctx.run_ui(egui::RawInput::default(), |ui| {
                preview.load(ui, &first.id);
                assert!(preview.image.is_some());
                panel.show(ui, &first.id);
                preview.load(ui, &second.id);
                assert!(preview.image.is_none());
            })
            .textures_delta
            .clear();
            std::fs::remove_file(&path).unwrap();
            std::fs::remove_dir(&root).unwrap();
        }

        #[test]
        fn mockup_errors_are_card_specific() {
            let ctx = egui::Context::default();
            let mut panel = Panel::default();
            for disconnected in [true, false] {
                let (tx, rx) = mpsc::channel();
                panel.pending = Some(rx);
                panel.mockup = Some(("first".into(), Mockup::Working));
                if !disconnected {
                    tx.send(Reply::Mockup("first".into(), Err("No image server".into())))
                        .unwrap();
                }
                drop(tx);
                panel.poll(&ctx);
                assert!(panel.pending.is_none());
                assert!(matches!(
                    panel.image_notice("first"),
                    Some(Mockup::Failed(_))
                ));
                assert!(panel.image_notice("second").is_none());
                ctx.run_ui(egui::RawInput::default(), |ui| panel.show(ui, "first"))
                    .textures_delta
                    .clear();
            }
        }

        #[test]
        fn progress_is_card_specific_and_backgrounding_keeps_worker() {
            let ctx = egui::Context::default();
            let mut panel = Panel::default();
            let (_finish, rx) = mpsc::channel();
            panel.pending = Some(rx);
            let (tx, status) = mpsc::channel();
            panel.focus = Some(("a".into(), "Starting", Some(status)));
            tx.send("Checking").unwrap();
            panel.poll(&ctx);
            assert_eq!(panel.focused("a"), Some("Checking"));
            assert_eq!(panel.focused("b"), None);
            panel.minimize();
            assert!(panel.working() && panel.focused("a").is_none());
        }

        #[test]
        fn idle_and_completed_jobs_are_card_specific() {
            let ctx = egui::Context::default();
            let mut panel = Panel::default();
            // Opening the UI should never enqueue a request.
            ctx.run_ui(egui::RawInput::default(), |ui| panel.controls(ui, None))
                .textures_delta
                .clear();
            assert!(panel.pending.is_none());
            let deliver = |p: &mut Panel, reply| {
                let (tx, rx) = mpsc::channel();
                p.pending = Some(rx);
                tx.send(reply).unwrap();
                p.poll(&ctx);
                assert!(p.pending.is_none());
            };
            deliver(
                &mut panel,
                Reply::Models(vec!["a".into(), "a".into()], vec!["ollama".into()]),
            );
            assert_eq!(panel.models, ["a"]);
            assert!(panel.model.is_empty());
            let session = Session::new(72, Filter::default()).unwrap();
            panel.model = "a".into();
            ctx.run_ui(egui::RawInput::default(), |ui| {
                panel.controls(ui, Some(&session.current));
            })
            .textures_delta
            .clear();
            assert!(panel.pending.is_none());
            let response = Ok(r#"{"parent":"first","text":"Give the vase a vote."}"#.to_owned());
            deliver(
                &mut panel,
                Reply::Suggestion("first".into(), "a".into(), response.clone()),
            );
            assert_eq!(panel.label(Some("first"), false), "AI assisted");
            assert_eq!(panel.label(Some("second"), false), "AI off");
            assert_eq!(panel.label(Some("second"), true), "AI assisted");
            assert!(panel.matching("second").is_none());
            assert_eq!(
                panel.matching("first").unwrap().1.as_deref().unwrap(),
                "Give the vase a vote."
            );
            deliver(
                &mut panel,
                Reply::Suggestion("second".into(), "a".into(), response),
            );
            assert!(panel.matching("second").unwrap().1.is_err());
            assert!(panel.matching("first").is_none());
        }

        #[test]
        fn automation_only_follows_the_latest_roll_and_stops_on_failure() {
            let ctx = egui::Context::default();
            let card = Session::new(1234, Filter::default()).unwrap().current;
            let mut panel = Panel::default();
            panel.roll(&card.id);
            assert!(panel.queued.is_none());
            panel.automatic = true;
            assert_eq!(panel.label(Some(&card.id), false), "AI on");
            let (tx, rx) = mpsc::channel();
            panel.pending = Some(rx);
            panel.roll("skipped");
            panel.roll(&card.id);
            panel.advance(&ctx, &card);
            assert_eq!(panel.queued.as_deref(), Some(card.id.as_str()));
            tx.send(Reply::Suggestion(
                "skipped".into(),
                "local".into(),
                Err("Local adapter: offline".into()),
            ))
            .unwrap();
            panel.retried = true;
            panel.poll(&ctx);
            assert!(!panel.automatic && panel.queued.is_none());
            assert!(panel.status.contains("offline"));
            assert!(panel.matching(&card.id).is_none());
            panel.automatic = true;
            panel.roll("skipped");
            panel.advance(&ctx, &card);
            assert!(!panel.working());
            panel.roll(&card.id);
            panel.turn_off();
            panel.advance(&ctx, &card);
            assert!(!panel.working());
        }

        fn settle(panel: &mut Panel, ctx: &egui::Context) {
            let until = std::time::Instant::now() + std::time::Duration::from_secs(3);
            while panel.pending.is_some() && std::time::Instant::now() < until {
                panel.poll(ctx);
                std::thread::yield_now();
            }
            assert!(panel.pending.is_none());
        }

        #[test]
        fn one_switch_connects_repairs_itself_and_explains_trouble() {
            let ctx = egui::Context::default();
            let mut panel = Panel {
                connector: |kept| {
                    Ok(Link {
                        port: 18426,
                        models: vec!["gemma4:26b".into()],
                        model: if kept.is_empty() { "gemma4:26b" } else { kept }.into(),
                        started: false,
                    })
                },
                ..Default::default()
            };
            panel.connect(&ctx, Some("card".into()));
            assert_eq!(panel.label(None, false), "AI connecting...");
            settle(&mut panel, &ctx);
            assert!(panel.automatic && panel.port == 18426);
            assert_eq!(panel.queued.as_deref(), Some("card"));
            assert_eq!(panel.model, "gemma4:26b");

            // A bad answer is not a lost connection.
            let fail = |panel: &mut Panel, why: &str| {
                let (tx, rx) = mpsc::channel();
                panel.pending = Some(rx);
                tx.send(Reply::Suggestion(
                    "card".into(),
                    "m".into(),
                    Err(why.into()),
                ))
                .unwrap();
                panel.poll(&ctx);
            };
            fail(&mut panel, "The model kept getting the idea wrong");
            assert!(panel.automatic && panel.pending.is_none());
            // A lost one is found again once, quietly.
            fail(&mut panel, "Local adapter: refused");
            assert!(panel.retried && panel.wanted);
            settle(&mut panel, &ctx);
            assert!(panel.automatic);
            assert_eq!(panel.queued.as_deref(), Some("card"));

            panel.connector = |_| Err(Trouble::NoModels { port: 9 });
            fail(&mut panel, "Exact local model tag unavailable.");
            assert!(!panel.automatic && panel.status.contains("AI turned off"));
            panel.connect(&ctx, None);
            settle(&mut panel, &ctx);
            assert_eq!(panel.trouble, Some(Trouble::NoModels { port: 9 }));
            ctx.run_ui(egui::RawInput::default(), |ui| panel.controls(ui, None))
                .textures_delta
                .clear();
            assert!(panel.pending.is_none(), "nothing downloads by itself");
        }

        #[test]
        fn opt_in_two_live_desktop_rolls() {
            let Ok(model) = std::env::var("IDEATE_TEST_LOCAL_MODEL") else {
                return;
            };
            let port = std::env::var("IDEATE_TEST_LOCAL_PORT")
                .unwrap()
                .parse()
                .unwrap();
            assert!(ideate::local::detect(port).contains(&model));
            let mut app = Desktop::new(
                Session::new(
                    14,
                    Filter {
                        platform: "macos".into(),
                        stack: "mac-appkit".into(),
                        ..Default::default()
                    },
                )
                .unwrap(),
            );
            let ctx = egui::Context::default();
            app.local.port = port;
            app.local.model = model;
            app.local.automatic = true;
            app.local.writer = "glitch".into();
            app.local.refine(&ctx, app.session.current.clone());
            for n in 0..2 {
                if n == 1 {
                    app.act(Action::Delete);
                    ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui))
                        .textures_delta
                        .clear();
                }
                let card = app.session.current.clone();
                assert!(app.local.working());
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(600);
                while app.local.working() && std::time::Instant::now() < deadline {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                    app.local.poll(&ctx);
                }
                let text = app.local.matching(&card.id).unwrap().1.as_ref().unwrap();
                println!("{}\n{text}", card.title);
                assert!(text.contains("The idea") || text.contains("Biggest risk"));
                assert_eq!(app.local.suggested_scene.as_ref().unwrap().0, card.id);
                assert_eq!(app.session.current, card);
            }
            app.local.turn_off();
            app.act(Action::Delete);
            ctx.run_ui(egui::RawInput::default(), |ui| app.draw(ui))
                .textures_delta
                .clear();
            assert!(!app.local.working());
        }

        #[test]
        fn worker_accepts_only_one_job_at_a_time() {
            let ctx = egui::Context::default();
            let mut panel = Panel::default();
            panel.start(&ctx, || Reply::Models(vec!["first".into()], vec![]));
            panel.start(&ctx, || Reply::Models(vec!["second".into()], vec![]));
            let until = std::time::Instant::now() + std::time::Duration::from_secs(3);
            while panel.pending.is_some() && std::time::Instant::now() < until {
                panel.poll(&ctx);
                std::thread::yield_now();
            }
            assert_eq!(panel.models, ["first"]);
        }
    }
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

    fn copy(&mut self, card: &Card) -> String {
        self.copy_text(card.markdown())
    }

    fn copy_text(&mut self, text: String) -> String {
        match self.write(text) {
            Ok(()) => "Brief copied as Markdown".into(),
            Err(error) => {
                self.native = None;
                format!("Could not copy brief. {error}")
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum SettingsPage {
    Look,
    Writer,
    Rolls,
}

struct Desktop {
    other_writers: BTreeMap<String, WriterMix>,
    welcome: bool,
    customize: bool,
    category_error: bool,
    favorites: String,
    exclude: String,
    settings_page: SettingsPage,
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
    palette: Palette,
    mode: ThemePreference,
    collection: bool,
    draft: Option<Filter>,
    query: String,
    shiny_only: bool,
    notice: String,
    custom: Option<Palette>,
    logo: Option<egui::TextureHandle>,
    reduced_motion: bool,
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
            palette: Palette::Neutral,
            mode: ThemePreference::System,
            collection: false,
            draft: None,
            query: String::new(),
            shiny_only: false,
            notice: String::new(),
            custom: None,
            logo: None,
            reduced_motion: false,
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
            writer: self.cast.selected.clone(),
            legacy_smoke: false,
            mode: MODES
                .iter()
                .find(|(mode, _)| *mode == self.mode)
                .map_or("System", |(_, name)| *name)
                .into(),
            palette: PALETTES
                .iter()
                .find(|(palette, _)| *palette == self.palette)
                .map_or("Local palette", |(_, name)| *name)
                .into(),
            reduced_motion: self.reduced_motion,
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
        self.cast.selected = state.writer;
        self.wide = state.wide;
        self.influence = state.influence;
        #[cfg(feature = "local-ai")]
        {
            self.local.wanted = state.ai;
        }
        self.mode = self.palette.effective_mode(self.mode);
        ctx.set_theme(self.mode);
        Ok(())
    }

    // The active mix keeps the original flat settings fields for migration.
    // Only built-in writers and Off get slots. External packs share one slot.
    fn switch_mix(&mut self, previous: String) {
        fn slot(id: &str) -> &str {
            match id {
                "glitch" | "sterling" | "morse" | "riff" | "" => id,
                _ => "external",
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
        let filter = self.personalized(self.session.filter.clone());
        #[cfg(feature = "local-ai")]
        let shown = self.session.current.id.clone();
        #[cfg(feature = "local-ai")]
        self.local.minimize();
        let (result, success) = if let Some(batch) = &mut self.batch {
            match batch.act(&mut self.session, action) {
                Ok(message) => (Ok(()), message),
                Err(e) => (Err(e), ""),
            }
        } else {
            match action {
                Action::Previous => return,
                Action::Keep => (
                    self.session.decide_filtered(true, filter),
                    "Saved to Collection",
                ),
                Action::Delete => (self.session.decide_filtered(false, filter), "Passed"),
                Action::More => {
                    let before = self.session.current.clone();
                    let result = self.session.more_filtered(filter);
                    (result, ideate::relation(&before, &self.session.current))
                }
                Action::Remove(index) => (self.session.remove(index), "Removed from Collection"),
                Action::Undo => (self.session.undo(), "Decision undone"),
                Action::Filters => {
                    self.draft = if self.draft.is_some() {
                        None
                    } else {
                        Some(self.session.filter.clone())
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
                    }
                    (result, "Filters applied")
                }
            }
        };
        #[cfg(feature = "local-ai")]
        let unsaved = (self.batch.is_none() && result.is_ok() && action == Action::Keep)
            .then(|| self.local.keep(&shown).err())
            .flatten();
        #[cfg(feature = "local-ai")]
        if self.batch.is_none()
            && result.is_ok()
            && matches!(
                action,
                Action::Keep | Action::Delete | Action::More | Action::Apply
            )
        {
            self.local.roll(&self.session.current.id);
        }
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
        #[cfg(feature = "local-ai")]
        if let Some(error) = unsaved {
            self.notice = format!("Saved the card, but not its AI notes. {error}");
        }
    }

    fn appearance_controls(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.settings_page, SettingsPage::Look, "Appearance");
            ui.selectable_value(&mut self.settings_page, SettingsPage::Writer, "Writer");
            ui.selectable_value(&mut self.settings_page, SettingsPage::Rolls, "Rolls");
        });
        ui.separator();
        egui::ScrollArea::vertical()
            .id_salt(("preferences", self.settings_page))
            .max_height((ui.ctx().content_rect().height() - 144.).clamp(110., 580.))
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .show(ui, |ui| match self.settings_page {
                SettingsPage::Look => self.look(ui),
                SettingsPage::Writer => {
                    let old = self.cast.selected.clone();
                    self.cast
                        .controls(ui, &mut self.influence, self.reduced_motion);
                    self.switch_mix(old);
                    ui.weak("Each writer remembers their own die and categories under Rolls.");
                }
                SettingsPage::Rolls => {
                    self.roll_style(ui);
                    ui.weak("Constraint-first rolls always add a twist.");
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
                "A third concept 2 in 5"
            } else {
                "A third concept 1 in 6"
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
        ui.strong("Fixed themes");
        for (palette, name) in PALETTES
            .into_iter()
            .skip(1)
            .chain(self.custom.map(|p| (p, "Local palette")))
        {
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
        ui.weak("Keep the writer, dice and celebrations still.");
    }

    fn toolbar(&mut self, ui: &mut Ui, action: &mut Option<Action>) {
        let gear = settings_button(ui);
        let before = self.appearance();
        let card = active_card(
            &self.session,
            self.batch.as_ref(),
            self.collection || self.draft.is_some(),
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
                && matches!(
                    self.cast.selected.as_str(),
                    "glitch" | "morse" | "riff" | "sterling"
                ) {
                self.cast.selected.clone()
            } else {
                String::new()
            };
            if self.batch.is_none()
                && let Some(card) = card
            {
                self.local.advance(ui.ctx(), card);
            }
            let label = self.local.label(
                card.map(|c| c.id.as_str()),
                card.is_some() && (self.preview.text.is_some() || self.preview.image.is_some()),
            );
            let ai = ui.add(Button::new(label).corner_radius(18)).on_hover_text(
                "Local AI · Proposals are optional. The original idea is generated offline.",
            );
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
        egui::Popup::from_toggle_button_response(&gear)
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
            ..self.session.filter.clone()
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
            let switched = ui
                .selectable_value(&mut self.collection, false, "Discover")
                .changed();
            if ui
                .selectable_value(
                    &mut self.collection,
                    true,
                    format!("Collection  {}", self.session.saved.len()),
                )
                .changed()
                || switched
            {
                self.draft = None;
                self.projects = None;
                self.notice.clear();
            }
            if narrow {
                ui.end_row();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.toolbar(ui, action);
            });
        });
        ui.add_space(12.);
        if !self.notice.is_empty() {
            ui.weak(&self.notice);
        }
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
            self.first_run(ui);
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
            let crowded = self.local.wanted;
            #[cfg(not(feature = "local-ai"))]
            let crowded = false;
            ui.add_space(if self.welcome || crowded {
                12.
            } else {
                ((ui.available_height() - 320.) * 0.42).clamp(8., 180.)
            });
            &self.session.current
        };
        ui.vertical(|ui| {
            ui.set_min_width(ui.available_width());
            pitch(ui, card, false);
            if card.route.id == "unity-console" {
                ui.weak(
                    "Console export requires platform approval and a qualifying Unity license.",
                );
            }
            ui.horizontal_wrapped(|ui| {
                if vote(ui, true) {
                    *action = Some(Action::Keep);
                }
                if vote(ui, false) {
                    *action = Some(Action::Delete);
                }
                if self.batch.is_none()
                    && ui
                        .add(quiet("More like this"))
                        .on_hover_text("More like this (M)")
                        .clicked()
                {
                    *action = Some(Action::More);
                }
                let copy = ui.add(quiet("Copy brief")).clicked().then(|| card.markdown());
                #[cfg(feature = "local-ai")]
                let mut copy = copy;
                #[cfg(feature = "local-ai")]
                if let Some(proposal) = self.local.proposal(&card.id)
                    && ui.add(quiet("Copy with AI notes")).clicked()
                {
                    copy = Some(format!("{}\n\n## Unverified local proposal\n\nKeep the original requirements above. Review these suggestions before use.\n\n{proposal}",card.markdown()));
                }
                if let Some(text) = copy {
                    self.notice = self.clipboard.copy_text(text);
                    self.cast
                        .react(Some(if self.notice.starts_with("Brief copied") {
                            Pose::Proud
                        } else {
                            Pose::Facepalm
                        }));
                    ui.ctx().request_repaint();
                }
            });
            // Below the buttons, so they stay put when notes arrive.
            self.preview.show(ui);
            #[cfg(feature = "local-ai")]
            self.local.show(ui, &card.id);
            ui.add_space(14.);
            if show_more(ui, ("build", &card.id), "Build details and sources") {
                details(ui, card);
            }
        });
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
                    self.query.clear();
                    format!(
                        "Added {count}. Your collection now has {} likes.",
                        self.session.saved.len()
                    )
                }
                Err(e) => format!("Nothing imported. {e}"),
            };
        }
        ui.label(&self.transfer_result);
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
            ui.weak("Projects started locally with ideate init. A repository is a first step toward shipping.");
            if !self.cast.selected.is_empty() {
                ui.allocate_ui(vec2(192., 152.), |ui| {
                    self.cast.show(ui, false, self.reduced_motion)
                });
            }
            if projects.is_empty() {
                ui.label("No projects started yet.");
            }
            for card in projects {
                ui.push_id(&card.id, |ui| {
                    panel(ui).show(ui, |ui| pitch(ui, card, true));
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
            if ui.button("Clear").clicked() {
                self.query.clear();
                self.shiny_only = false;
            }
        });
        let query = self.query.trim().to_lowercase();
        let mut found = false;
        for (index, card) in self.session.saved.iter().enumerate() {
            if !matches_search(card, &query, self.shiny_only) {
                continue;
            }
            found = true;
            ui.push_id(&card.id, |ui| {
                panel(ui).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    pitch(ui, card, true);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Copy brief").clicked() {
                            self.notice = self.clipboard.copy(card);
                            ui.ctx().request_repaint();
                        }
                        if ui.button("Delete").clicked() {
                            *action = Some(Action::Remove(index));
                        }
                    });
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
        #[cfg(feature = "local-ai")]
        let focused = active_card(
            &self.session,
            self.batch.as_ref(),
            self.collection || self.draft.is_some(),
        )
        .is_some_and(|c| self.local.focused(&c.id).is_some());
        #[cfg(not(feature = "local-ai"))]
        let focused = false;
        if !focused && !ui.ctx().text_edit_focused() && !egui::Popup::is_any_open(ui.ctx()) {
            action = ui.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Key {
                        key,
                        modifiers,
                        pressed: true,
                        repeat: false,
                        ..
                    } if modifiers.is_none() => {
                        if self.draft.is_some() {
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
        }
        egui::CentralPanel::default()
            .frame(Frame::new().fill(ui.visuals().panel_fill).inner_margin(18))
            .show(ui, |ui| {
                self.shortcuts_bar(ui, &mut action);
                self.header(ui, &mut action);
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
                #[cfg(feature = "local-ai")]
                if let Some(card) = active_card(
                    &self.session,
                    self.batch.as_ref(),
                    self.collection || self.draft.is_some(),
                ) && let Some(stage) = self.local.focused(&card.id)
                {
                    ui.vertical_centered(|ui| {
                        let scale = ((area.height() - 102.) / 76.)
                            .min(area.width() / 96.)
                            .clamp(0., 4.);
                        let h = 76. * scale;
                        ui.add_space(((area.height() - h - 102.) * 0.45).max(0.));
                        if !self.cast.selected.is_empty() && scale > 0. {
                            let rect = egui::Rect::from_min_size(
                                egui::pos2(area.center().x - 48. * scale, ui.cursor().top()),
                                vec2(96. * scale, h),
                            );
                            ui.scope_builder(
                                egui::UiBuilder::new()
                                    .max_rect(rect)
                                    .layout(egui::Layout::top_down(egui::Align::Min)),
                                |ui| {
                                    self.cast.focus(ui, self.reduced_motion);
                                },
                            );
                        }
                        ui.strong(stage);
                        if ui
                            .button("Return to pitch")
                            .on_hover_text("Continue working in the background")
                            .clicked()
                        {
                            self.local.minimize();
                        }
                    });
                    return;
                }
                let writer = active_card(
                    &self.session,
                    self.batch.as_ref(),
                    self.collection || self.draft.is_some() || self.cast.selected.is_empty(),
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
                ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
                    scroll.show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.set_max_width(ui.available_width().min(670.));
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
                        self.cast.show(ui, shiny, self.reduced_motion);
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

    #[test]
    fn appearance_round_trip_never_uses_the_real_home() {
        let dir = std::env::temp_dir().join(format!(
            "ideate-prefs-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("appearance.json");
        let ctx = egui::Context::default();
        let mut app = Desktop::new(Session::new(43, Filter::default()).unwrap());
        assert!(app.settings.is_none());
        app.settings = Some(path.clone());
        app.restore_appearance(&ctx).unwrap();
        assert!(!path.exists());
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
            app.appearance().store(&path).unwrap();
            let mut profile: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            assert!(profile.get("smoke").is_none());
            profile["smoke"] = reduce.into();
            std::fs::write(&path, profile.to_string()).unwrap();
            app.mode = ThemePreference::System;
            app.palette = Palette::Neutral;
            app.reduced_motion = !reduce;
            app.favorites.clear();
            app.exclude.clear();
            app.restore_appearance(&ctx).unwrap();
            assert_eq!(app.favorites, "grid,narrative");
            assert_eq!(app.exclude, "sketch");
            assert_eq!(app.reduced_motion, reduce);
            assert!(app.palette == palette && app.mode == palette.effective_mode(mode));
        }
        std::fs::write(&path, b"invalid").unwrap();
        assert!(app.restore_appearance(&ctx).is_err());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn appearance_checks_include_contrast() {
        let valid=br##"{"light":["#f3f5f3","#ffffff","#1a2422","#186455"],"dark":["#141716","#1e2422","#f0f5f1","#96d8c2"]}"##;
        assert!(parse_palette(valid).is_ok());
        assert!(parse_palette(&[0; 4097]).is_err());
        let plain = std::str::from_utf8(valid).unwrap();
        for bad in ["#ffffff", "#11z222", "not a color", "#+aaaaa"] {
            assert!(parse_palette(plain.replace("#1a2422", bad).as_bytes()).is_err());
        }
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
                    details(ui, &app.session.current);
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
        click(&mut app, "Save");
        assert_eq!(app.session.saved.len(), 1);
        click(&mut app, "Collection  1");
        assert!(app.collection);
        click(&mut app, "Copy brief");
        assert!(app.notice.contains("copied"), "{}", app.notice);
        assert_eq!(copied(&mut app.clipboard), app.session.saved[0].markdown());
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
        assert!(app.notice.contains("copied"), "{}", app.notice);
        assert_eq!(copied(&mut app.clipboard), app.session.current.markdown());
        click(&mut app, "Settings");
        click(&mut app, "Writer");
        assert_eq!(app.settings_page, SettingsPage::Writer);
        click(&mut app, "Rolls");
        assert_eq!(app.settings_page, SettingsPage::Rolls);
        click(&mut app, "Appearance");
        click(&mut app, "Amber");
        assert!(app.palette == Palette::Amber);
        assert!(app.mode == ThemePreference::Dark);
        click(&mut app, "System");
        assert!(app.mode == ThemePreference::System && app.palette == Palette::Neutral);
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
