//! Service previews show a proposed event, never fabricated measurements.
use crate::{Card, fidelity::Notes};
use skrifa::{FontRef, MetadataProvider};
use std::{fs::OpenOptions, io::Write, sync::Arc};
use vello_cpu::{
    Glyph, Pixmap, RenderContext, Resources,
    color::AlphaColor,
    kurbo::Rect,
    peniko::{Blob, FontData},
};

const FONT: &[u8] = epaint_default_fonts::HACK_REGULAR;
const W: u16 = 1080;
const H: u16 = 720;
const PAPER: u32 = 0x101820;
const WHITE: u32 = 0xf2f6f8;
const MUTED: u32 = 0xa4b5c1;
const RULE: u32 = 0x31434f;

fn face() -> FontRef<'static> {
    FontRef::new(FONT).expect("bundled Hack font")
}

fn entries(n: &Notes) -> Vec<&str> {
    let rows: Vec<_> = n.scene.split('|').map(str::trim).collect();
    if rows.len() == 3 && rows.iter().all(|s| !s.is_empty()) {
        return rows;
    }
    // Earlier drafts have only a prose scene. Show the worked example as written.
    let example = if n.example.trim().is_empty() {
        &n.moment
    } else {
        &n.example
    };
    vec![example.trim()]
}

pub(super) fn supported(n: &Notes) -> bool {
    let map = face().charmap();
    entries(n)
        .into_iter()
        .chain([n.name.as_str()])
        .all(|s| s.chars().all(|c| c.is_whitespace() || map.map(c).is_some()))
}

struct Screen {
    ctx: RenderContext,
    resources: Resources,
    font: FontData,
}

impl Screen {
    fn ink(&mut self, color: u32) {
        let [_, r, g, b] = color.to_be_bytes();
        self.ctx.set_paint(AlphaColor::from_rgb8(r, g, b));
    }
    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, color: u32) {
        self.ink(color);
        self.ctx.fill_rect(&Rect::new(x, y, x + w, y + h));
    }
    fn write(&mut self, x: f32, y: f32, size: f32, color: u32, text: &str) -> Result<(), String> {
        let map = face().charmap();
        let glyphs = text.chars().enumerate().map(|(i, c)| Glyph {
            id: map.map(c).unwrap_or_default().to_u32(),
            x: x + i as f32 * size * 0.603,
            y,
        });
        self.ink(color);
        self.ctx
            .glyph_run(&mut self.resources, &self.font)
            .font_size(size)
            .fill_glyphs(glyphs)
            .map_err(|e| format!("Drawing type failed: {e:?}"))
    }
}

fn wrap(text: &str, columns: usize, limit: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut row = String::new();
    for word in text.split_whitespace() {
        if !row.is_empty() && row.chars().count() + 1 + word.chars().count() > columns {
            lines.push(std::mem::take(&mut row));
        }
        if !row.is_empty() {
            row.push(' ')
        }
        for ch in word.chars() {
            if row.chars().count() == columns {
                lines.push(std::mem::take(&mut row))
            }
            if lines.len() >= limit {
                let last = lines.last_mut().unwrap();
                if last.chars().count() == columns {
                    last.pop();
                }
                last.push('…');
                return lines;
            }
            row.push(ch)
        }
    }
    if !row.is_empty() {
        lines.push(row)
    }
    lines
}

pub(super) fn save(card: &Card, n: &Notes, path: &str) -> Result<(), String> {
    let mut s = Screen {
        ctx: RenderContext::new(W, H),
        resources: Resources::new(),
        font: FontData::new(Blob::new(Arc::new(FONT)), 0),
    };
    let hosted = crate::label(card) == "online service";
    let accent = if hosted { 0x8ecaff } else { 0x66e5c0 };
    let label = if hosted {
        "HOSTED SERVICE"
    } else {
        "SELF-HOSTED SERVICE"
    };
    s.rect(0., 0., W.into(), H.into(), PAPER);
    s.rect(0., 0., W.into(), 7., accent);
    s.write(48., 58., 22., accent, &format!(">_  {label}"))?;
    s.write(842., 58., 20., MUTED, "SAMPLE EVENT")?;
    let title = if n.name.trim().is_empty() {
        &card.title
    } else {
        &n.name
    };
    s.write(
        48.,
        132.,
        46.,
        WHITE,
        &wrap(title, 35, 1).pop().unwrap_or_default(),
    )?;
    s.rect(48., 170., 984., 2., RULE);
    let rows = entries(n);
    if rows.len() == 3 {
        for (i, row) in rows.iter().enumerate() {
            let y = 196. + i as f32 * 143.;
            if i == 2 {
                s.rect(34., y as f64, 1012., 133., 0x1b303a);
            }
            let tag = ["INCOMING", "DECISION", "RESULT"][i];
            s.write(54., y + 46., 20., accent, &format!("0{}  {tag}", i + 1))?;
            s.rect(
                248.,
                (y + 25.).into(),
                3.,
                86.,
                if i == 2 { accent } else { RULE },
            );
            for (j, line) in wrap(row, 54, 3).iter().enumerate() {
                s.write(280., y + 46. + j as f32 * 32., 23., WHITE, line)?;
            }
        }
    } else {
        s.write(48., 224., 20., accent, "WORKED EXAMPLE")?;
        for (i, line) in wrap(rows[0], 71, 11).iter().enumerate() {
            s.write(48., 273. + i as f32 * 32., 23., WHITE, line)?;
        }
    }
    s.rect(48., 641., 984., 2., RULE);
    let platform = format!(
        "{}   /   {}",
        crate::display_name(&card.platform),
        crate::display_name(&card.language)
    );
    s.write(48., 688., 21., MUTED, &wrap(&platform, 75, 1)[0])?;
    let mut target = Pixmap::new(W, H);
    s.ctx.flush();
    s.ctx.render(&mut target, &mut s.resources);
    let mut data = Vec::new();
    let mut encoder = png::Encoder::new(&mut data, W.into(), H.into());
    encoder.set_color(png::ColorType::Rgba);
    let mut writer = encoder.write_header().map_err(super::err)?;
    writer
        .write_image_data(target.data_as_u8_slice())
        .map_err(super::err)?;
    writer.finish().map_err(super::err)?;
    OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .and_then(|mut f| f.write_all(&data))
        .map_err(super::err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Deck, Filter};

    #[test]
    fn service_log_stays_inside_its_columns_and_preserves_the_case() {
        let mut n = Notes {
            scene: "Event 91 | first valid bid | reservation sent".into(),
            example: "A renter receives confirmation.".into(),
            ..Notes::default()
        };
        assert_eq!(
            entries(&n),
            ["Event 91", "first valid bid", "reservation sent"]
        );
        assert!(supported(&n));
        assert_eq!(wrap("First\n  second third", 6, 2), ["First", "secon…"]);
        assert_eq!(wrap("ááááááá", 4, 2), ["áááá", "ááá"]);
        n.scene = "a |   | c".into();
        assert_eq!(entries(&n), [n.example.as_str()]);
        n.name = "車".into();
        assert!(!supported(&n));
    }

    #[test]
    fn service_previews_use_no_server_and_cannot_overwrite_a_file() {
        let deck = Deck::new(
            Filter {
                kind: "service".into(),
                ..Default::default()
            },
            9103,
        )
        .unwrap();
        let n = Notes {
            name: "Dispatch".into(),
            moment: "A renter gets confirmation.".into(),
            scene: "Slot requested | one spot left | slot reserved".into(),
            ..Default::default()
        };
        let tmp = std::env::temp_dir().join(format!("ideate-receipt-{}", std::process::id()));
        std::fs::create_dir(&tmp).unwrap();
        let path = |file: &str| tmp.join(file).to_string_lossy().to_string();
        for i in [1, 5] {
            let card = deck.at(i);
            let mut saved = n.clone();
            if i == 1 {
                saved.scene.clear();
            }
            std::fs::write(path("card.json"), serde_json::to_vec(&card).unwrap()).unwrap();
            let run = || {
                crate::cli::dispatch(
                    &[
                        "preview",
                        "--idea",
                        &path("card.json"),
                        "--notes",
                        &path("result.json"),
                        "--output",
                        &path("case.png"),
                        "--port",
                        "0",
                    ]
                    .map(str::to_string),
                )
            };
            for parent in ["wrong", &card.id] {
                let data = serde_json::json!({"parent":parent,"notes":saved});
                std::fs::write(path("result.json"), data.to_string()).unwrap();
                if parent == "wrong" {
                    assert!(run().is_err());
                }
            }
            run().unwrap();
            let bytes = std::fs::read(path("case.png")).unwrap();
            let mut reader = png::Decoder::new(std::io::Cursor::new(&bytes))
                .read_info()
                .unwrap();
            assert_eq!(reader.info().size(), (W.into(), H.into()));
            let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
            reader.next_frame(&mut pixels).unwrap();
            assert!(pixels.as_chunks::<4>().0.contains(&[242, 246, 248, 255]));
            assert!(run().is_err());
            assert_eq!(std::fs::read(path("case.png")).unwrap(), bytes);
            std::fs::remove_file(path("case.png")).unwrap();
        }
        std::fs::remove_file(path("card.json")).unwrap();
        std::fs::remove_file(path("result.json")).unwrap();
        std::fs::remove_dir(tmp).unwrap();
    }
}
