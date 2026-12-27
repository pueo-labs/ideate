//! The finished idea, always laid out the same way: a name, a picture, how it works, what is in
//! it, what could go wrong and where to start.
use super::*;
use ideate::fidelity::Notes;
use serde_json::Value;

/// What the workshop saved for a card.
#[derive(Clone)]
pub(super) struct Sheet {
    pub notes: Notes,
    pub saved: Value,
}
impl Sheet {
    pub fn new(saved: Value) -> Option<Self> {
        let notes: Notes = serde_json::from_value(saved["notes"].clone()).ok()?;
        // Older notes explain a card. They do not replace it.
        (!notes.name.trim().is_empty() && !notes.moment.is_empty()).then_some(Self { notes, saved })
    }
    /// Which of the four pitched it. Notes from somewhere else have no pitcher.
    pub fn pitcher(&self) -> Option<usize> {
        let there = self.saved["workshop"]["pitches"].is_array();
        there.then(|| ideate::team::winner(&self.saved))
    }
    /// The id, name and manner of whoever had this seat.
    pub fn who(&self, seat: usize) -> [String; 3] {
        ideate::team::pitcher(&self.saved, seat)
    }
    pub fn name(&self) -> &str {
        self.notes.name.trim()
    }
    fn rows(&self, key: &str) -> impl Iterator<Item = &Value> {
        self.saved["workshop"][key].as_array().into_iter().flatten()
    }
    fn rounds(&self) -> std::collections::BTreeMap<u64, Vec<&Value>> {
        let mut rounds = std::collections::BTreeMap::<_, Vec<_>>::new();
        let Some(rows) = self.saved["workshop"]["verdict"]["rounds"].as_array() else {
            return rounds;
        };
        for row in rows {
            if let Some(round @ 1..=6) = row["round"].as_u64()
                && row["name"].as_str().is_some_and(|s| !s.trim().is_empty())
                && row["after"].as_str().is_some_and(|s| !s.trim().is_empty())
            {
                rounds.entry(round).or_default().push(row);
            }
        }
        rounds
    }
    // A review can paraphrase the idea. Only present excerpts that still occur verbatim.
    fn contributions(&self, card: &Card) -> Vec<(&'static str, &str)> {
        let parts = card.concepts();
        let Some(evidence) = self.saved["review"]["evidence"].as_array() else {
            return vec![];
        };
        if !self.asked().is_empty() || parts.len() != evidence.len() {
            return vec![];
        }
        let notes =
            [&self.notes.moment, &self.notes.example, &self.notes.full].map(|s| s.to_lowercase());
        let mut seen = std::collections::BTreeSet::new();
        parts
            .iter()
            .zip(evidence)
            .map(|(part, v)| {
                let excerpt = v.as_str()?.trim();
                let lower = excerpt.to_lowercase();
                (!lower.is_empty()
                    && notes.iter().any(|s| s.contains(&lower))
                    && seen.insert(lower))
                .then_some((part.name, excerpt))
            })
            .collect::<Option<Vec<_>>>()
            .unwrap_or_default()
    }
    fn origin(&self, card: &Card) -> String {
        if self.asked().is_empty() {
            format!("Grew out of {}", card.title.to_lowercase())
        } else {
            format!("You asked for: {}", self.asked())
        }
    }
    pub fn recap(&self, card: &Card) -> String {
        ideate::pitch::Pitch::new(card, Some(&self.saved), 0)
            .map(|p| p.render(true))
            .unwrap_or_else(|_| self.notes.moment.clone())
    }
    pub fn asked(&self) -> &str {
        self.saved["asked"].as_str().unwrap_or_default()
    }
}

/// Something somebody asked for on the card.
#[derive(Debug, PartialEq)]
pub(super) enum Wish {
    Say(String),
    CopyFeedback(String),
    #[cfg(all(windows, feature = "local-ai"))]
    Dictate,
    Back,
    Instead(usize),
    Redraw,
}

/// What the workshop is doing with this card right now.
#[derive(Default)]
pub(super) struct Bench<'a> {
    pub page: Page,
    pub stage: Option<&'a str>,
    /// Why there is no picture yet, when one is coming.
    pub art: Option<&'a str>,
    /// Somebody is there to answer.
    pub open: bool,
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(super) enum Page {
    #[default]
    All,
    Pitch,
    Details,
    Team,
    Questions,
    Refine,
    Share,
}

fn heading(ui: &mut Ui, card: &Card, sheet: &Sheet) {
    ui.strong(sheet.origin(card));
    ui.horizontal_wrapped(|ui| {
        tag(ui, &display_name(&card.kind));
        ui.weak(format!(
            "{}   /   {}",
            display_name(&card.platform),
            display_name(&card.built(Some(&sheet.saved)).language)
        ));
        if card.shiny {
            shiny(ui);
        }
    });
}

pub(super) fn top(ui: &mut Ui, card: &Card, sheet: &Sheet, large: bool) {
    heading(ui, card, sheet);
    ui.label(headline(ui, sheet.name(), if large { 36. } else { 24. }));
    ui.label(RichText::new(&sheet.notes.moment).size(if large { 18. } else { 15. }));
}

pub(super) fn page_key(card: &Card, sheet: &Sheet) -> egui::Id {
    egui::Id::unique(("pitch-page", &card.id, &sheet.notes.moment))
}

pub(super) fn overview(
    ui: &mut Ui,
    card: &Card,
    sheet: &Sheet,
    image: Option<&egui::TextureHandle>,
) -> Page {
    use Page::*;
    let key = page_key(card, sheet);
    let mut page = ui.data(|d| d.get_temp::<Page>(key)).unwrap_or(Pitch);
    heading(ui, card, sheet);
    let compact = ui.ctx().content_rect().height() < 800. || ui.available_width() < 640.;
    ui.label(headline(ui, sheet.name(), if compact { 28. } else { 38. }));
    ui.horizontal_wrapped(|ui| {
        for (tab, label) in [
            (Pitch, "Pitch"),
            (Details, "Details"),
            (Team, "Team notes"),
            (Questions, "Open questions"),
            (Refine, "Refine"),
            (Share, "Share"),
        ] {
            if (tab == Refine || tab == Team) && sheet.pitcher().is_none() {
                continue;
            }
            ui.selectable_value(&mut page, tab, label);
        }
    });
    ui.data_mut(|d| d.insert_temp(key, page));
    ui.separator();
    if page == Pitch {
        let summary = |ui: &mut Ui| {
            ui.label(RichText::new(&sheet.notes.moment).size(if compact { 16. } else { 19. }));
            for (title, body) in [
                ("Who it's for", &sheet.notes.who),
                ("Why it lasts", &sheet.notes.hook),
            ] {
                if !body.trim().is_empty() {
                    ui.add_space(if compact { 1. } else { 6. });
                    ui.label(
                        RichText::new(title)
                            .strong()
                            .color(ui.visuals().hyperlink_color),
                    );
                    ui.label(body);
                }
            }
        };
        let width = ui.available_width();
        if let Some(image) = image.filter(|_| width >= 620.) {
            let side = (width * 0.33).min(290.);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(width - side - 18.);
                    summary(ui);
                });
                if ui
                    .add(
                        egui::Image::new(image)
                            .max_size(vec2(side, if compact { 215. } else { 305. }))
                            .corner_radius(12)
                            .sense(egui::Sense::click())
                            .alt_text("View concept art in Details"),
                    )
                    .on_hover_text("View in Details")
                    .clicked()
                {
                    ui.data_mut(|d| d.insert_temp(key, Details));
                }
            });
        } else {
            summary(ui);
        }
        ui.add_space(5.);
    }
    page
}

fn section(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    let accent = ui.visuals().hyperlink_color;
    Frame::new()
        .fill(ui.visuals().window_fill)
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .corner_radius(12)
        .inner_margin(16)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 6.;
            ui.label(
                RichText::new(title.to_uppercase())
                    .size(12.)
                    .monospace()
                    .color(accent),
            );
            body(ui);
        });
}
fn note(ui: &mut Ui, title: &str, text: &str) {
    if !text.is_empty() {
        section(ui, title, |ui| {
            ui.label(text);
        });
    }
}
/// Two notes next to each other when there is room, and below each other when there is not.
fn pair(ui: &mut Ui, left: (&str, &str), right: (&str, &str)) {
    let both = !left.1.is_empty() && !right.1.is_empty();
    if both && ui.available_width() > 560. {
        ui.columns(2, |sides| {
            // Columns stretch every line to the edge, which is hard to read.
            for (side, (title, text)) in sides.iter_mut().zip([left, right]) {
                side.vertical(|ui| note(ui, title, text));
            }
        });
    } else {
        note(ui, left.0, left.1);
        note(ui, right.0, right.1);
    }
}

fn picture(ui: &mut Ui, image: Option<&egui::TextureHandle>, bench: &Bench) -> Option<Wish> {
    let wide = ui.available_width();
    let Some(image) = image else {
        if let Some(why) = bench.art {
            let size = vec2(wide, (wide / 3.).min(150.));
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            ui.painter()
                .rect_filled(rect, 12, ui.visuals().widgets.inactive.weak_bg_fill);
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                why,
                egui::FontId::proportional(14.),
                ui.visuals().weak_text_color(),
            );
        }
        return None;
    };
    ui.add(
        egui::Image::new(image)
            .max_size(vec2(wide, 480.))
            .corner_radius(14)
            .alt_text("Concept art"),
    );
    ui.horizontal(|ui| {
        ui.weak("What it could look like");
        (bench.open && ui.add(quiet("Draw it again")).clicked()).then_some(Wish::Redraw)
    })
    .inner
}

/// Everything below the buttons.
pub(super) fn body(
    ui: &mut Ui,
    card: &Card,
    sheet: &Sheet,
    image: Option<&egui::TextureHandle>,
    bench: &Bench,
    say: &mut String,
) -> Option<Wish> {
    let notes = &sheet.notes;
    ui.spacing_mut().item_spacing.y = 10.;
    let page = bench.page;
    if page == Page::Pitch {
        if let Some(stage) = bench.stage.or(bench.art) {
            ui.weak(stage);
        }
        return None;
    }
    let all = page == Page::All;
    let mut wish = None;
    if all || page == Page::Details {
        wish = picture(ui, image, bench);
        if all {
            pair(
                ui,
                ("Who it's for", &notes.who),
                ("Why it lasts", &notes.hook),
            );
        }
        let (plays, full) = match card.kind.as_str() {
            "game" => ("How it plays", "The full game"),
            "app" => ("How it works", "The full app"),
            "service" => ("How it works", "The full service"),
            _ => ("How it works", "The full version"),
        };
        note(ui, plays, &notes.example);
        if let Some(connection) = sheet.saved["review"]["connection"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            && show_more(ui, ("connection", &card.id), "How the pieces fit")
        {
            ui.label(connection);
            for (ingredient, quote) in sheet.contributions(card) {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(ingredient);
                    ui.label(format!("\u{201c}{quote}\u{201d}"));
                });
            }
        }
        if !notes.parts.is_empty() {
            section(ui, "What's in it", |ui| {
                for part in notes.parts.lines() {
                    let (name, does) = part.split_once(": ").unwrap_or(("", part));
                    ui.horizontal_top(|ui| {
                        ui.allocate_ui_with_layout(
                            vec2(130., 18.),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                ui.set_width(130.);
                                ui.strong(name);
                            },
                        );
                        ui.add(egui::Label::new(does).wrap());
                    });
                }
            });
        }
        note(ui, full, &notes.full);
        note(ui, "Look and sound", &notes.look);
        pair(
            ui,
            ("What's out there", &notes.rivals),
            ("Where it came from", &notes.roots),
        );
    }
    if all || page == Page::Questions {
        pair(
            ui,
            ("Biggest risk", &notes.risk),
            ("First experiment", &notes.next),
        );
        for (label, text) in ideate::pitch::tradeoffs(&sheet.saved) {
            note(ui, label, text);
        }
        if let Some(doubt) = sheet.saved["review"]["breaks"].as_str() {
            note(ui, "What a fresh reader worried about", doubt);
        }
    }
    if let Some(pitcher) = sheet.pitcher() {
        if all || page == Page::Refine {
            wish = talk(ui, sheet, pitcher, bench, say).or(wish);
        }
        if all || page == Page::Team {
            if let Some(why) = sheet.saved["workshop"]["verdict"]["why"].as_str() {
                note(ui, "Why this pitch", why);
            }
            history(ui, card, sheet);
            wish = others(ui, sheet, pitcher, bench).or(wish);
            research(ui, card, sheet);
        }
    }
    if page == Page::Share {
        ui.weak("Copy pitch for a short recap, Copy brief for the full idea, or Copy handoff to continue outside Ideate.");
    }
    let author = sheet.saved["model"].as_str().unwrap_or("A local model");
    // A model that came as a file goes by its name alone.
    let author = author.strip_prefix("llamacpp:").unwrap_or(author);
    ui.weak(format!("Written by {author}. Nobody has checked it yet."));
    wish
}

fn talk(
    ui: &mut Ui,
    sheet: &Sheet,
    pitcher: usize,
    bench: &Bench,
    say: &mut String,
) -> Option<Wish> {
    let [_, name, _] = sheet.who(pitcher);
    let mut wish = None;
    section(ui, &format!("Talk to {name}"), |ui| {
        let chat = sheet.saved["chat"].as_array();
        if chat.is_none_or(Vec::is_empty) {
            ui.weak(format!(
                "{name} pitched this one. Ask a question, or say what you would change."
            ));
        }
        for line in chat.into_iter().flatten() {
            let said = |key: &str| line[key].as_str().unwrap_or_default();
            ui.horizontal_wrapped(|ui| {
                ui.weak("You");
                ui.label(said("you"));
            });
            if !said("reply").is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(said("name"));
                    ui.label(said("reply"));
                });
            }
        }
        if let Some(stage) = bench.stage {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.weak(stage);
            });
        }
        let label = format!("What do you want to tell {name}?");
        let field = ui.add(
            egui::TextEdit::multiline(say)
                .desired_width(f32::INFINITY)
                .desired_rows(2)
                .char_limit(600)
                .hint_text("Keep the tension, but make it cooperative. What would change?"),
        );
        field.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, &label));
        let enter = field.has_focus()
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::Enter));
        ui.horizontal_wrapped(|ui| {
            #[cfg(all(windows, feature = "local-ai"))]
            if ui
                .button("Dictate feedback")
                .on_hover_text("Offline Windows speech. Review the text before sending.")
                .clicked()
            {
                wish = Some(Wish::Dictate);
            }
            if ui
                .add_enabled(!say.trim().is_empty(), quiet("Copy for agent"))
                .on_hover_text("Copy this pitch and your feedback to continue in another chat")
                .clicked()
            {
                wish = Some(Wish::CopyFeedback(say.trim().into()));
            }
            let ready = bench.open && bench.stage.is_none() && !say.trim().is_empty();
            let send = ui
                .add_enabled(ready, Button::new(format!("Tell {name}")))
                .on_hover_text("Ctrl+Enter")
                .on_disabled_hover_text(if bench.open {
                    "Say something first"
                } else {
                    "The team has to be at work first"
                })
                .clicked();
            if ready && (send || enter) {
                wish = Some(Wish::Say(std::mem::take(say)));
            }
            if sheet.saved["before"].is_object()
                && ui
                    .add_enabled(bench.stage.is_none(), quiet("Undo the last change"))
                    .clicked()
            {
                wish = Some(Wish::Back);
            }
        });
    });
    wish
}

pub(super) fn speaker(line: &Value) -> String {
    let name = line["name"].as_str().unwrap_or_default();
    match line["topic"].as_str().map(str::trim) {
        None | Some("") => name.to_owned(),
        Some(topic) if name.is_empty() => topic.to_owned(),
        Some(topic) => format!("{name} · {topic}"),
    }
}

pub(super) fn discussion_line(ui: &mut Ui, line: &Value) {
    ui.strong(speaker(line));
    ui.label(line["comment"].as_str().unwrap_or_default());
}

// A revision can change its title. Follow the writer across rounds instead.
fn history(ui: &mut Ui, card: &Card, sheet: &Sheet) {
    let rounds = sheet.rounds();
    let Some(&first) = rounds.keys().next() else {
        return;
    };
    let key = page_key(card, sheet).with("pitch-history");
    if !show_more(ui, key, "Pitch history") {
        return;
    }
    section(ui, "Pitch history", |ui| {
        let (mut round, writer) = ui
            .data(|d| d.get_temp::<(u64, String)>(key))
            .filter(|(n, _)| rounds.contains_key(n))
            .unwrap_or_else(|| (first, String::new()));
        ui.horizontal_wrapped(|ui| {
            for &n in rounds.keys() {
                ui.selectable_value(&mut round, n, format!("Round {n}"));
            }
        });
        let entries = &rounds[&round];
        let mut pick = entries
            .iter()
            .position(|p| p["name"] == writer.as_str())
            .unwrap_or(0);
        ui.horizontal_wrapped(|ui| {
            for (i, entry) in entries.iter().enumerate() {
                ui.selectable_value(&mut pick, i, entry["name"].as_str().unwrap_or_default());
            }
        });
        let entry = entries[pick];
        let text = |key: &str| entry[key].as_str().unwrap_or_default();
        ui.data_mut(|d| d.insert_temp(key, (round, text("name").to_owned())));
        ui.horizontal_wrapped(|ui| {
            ui.strong(text("title"));
            if let Some(score) = entry["score"].as_i64() {
                ui.weak(format!("Score {score}"));
            }
            if let Some(eligible) = entry["eligible"].as_bool() {
                tag(ui, if eligible { "Eligible" } else { "Ineligible" });
            }
        });
        if !text("before").is_empty() {
            tag(ui, "Before");
            ui.label(text("before"));
        }
        for line in entry["lines"].as_array().into_iter().flatten() {
            ui.horizontal_wrapped(|ui| {
                ui.strong(line["name"].as_str().unwrap_or_default());
                ui.label(line["comment"].as_str().unwrap_or_default());
            });
        }
        tag(ui, "Revised pitch");
        ui.label(text("after"));
    });
}

/// The ones that lost are often somebody else's favorite.
fn others(ui: &mut Ui, sheet: &Sheet, pitcher: usize, bench: &Bench) -> Option<Wish> {
    let mut wish = None;
    if let Some(lines) = sheet.saved["workshop"]["verdict"]["discussion"].as_array() {
        section(ui, "Team discussion", |ui| {
            for line in lines {
                discussion_line(ui, line);
            }
        });
    }
    section(ui, "Also pitched", |ui| {
        for (n, pitch) in sheet.rows("pitches").enumerate().take(4) {
            let (Some(title), Some(idea)) = (pitch["title"].as_str(), pitch["idea"].as_str())
            else {
                continue;
            };
            if n == pitcher || idea.is_empty() {
                continue;
            }
            ui.horizontal_wrapped(|ui| {
                ui.strong(title);
                ui.weak(&sheet.who(n)[1]);
            });
            ui.label(idea);
            if ui
                .add_enabled(
                    bench.open && bench.stage.is_none(),
                    quiet("Make this one instead"),
                )
                .clicked()
            {
                wish = Some(Wish::Instead(n));
            }
        }
    });
    wish
}

fn research(ui: &mut Ui, card: &Card, sheet: &Sheet) {
    if !show_more(ui, ("study", &card.id), "What they found out") {
        return;
    }
    section(ui, "What they found out", |ui| {
        ui.weak("From the model's memory. Check anything you plan to build on.");
        for row in sheet.rows("study") {
            let text = |key: &str| row[key].as_str().unwrap_or_default();
            ui.strong(text("concept"));
            for key in ["how_it_works", "surprises", "wants"] {
                ui.label(text(key));
            }
        }
        for url in sheet.saved["sources"].as_array().into_iter().flatten() {
            ui.weak(url["url"].as_str().unwrap_or_default());
        }
    });
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use serde_json::json;

    /// A folder no other test uses.
    pub fn folder(name: &str) -> PathBuf {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        std::env::temp_dir().join(format!("ideate-{name}-{}", now.unwrap().as_nanos()))
    }
    pub fn finished(card: &Card, name: &str) -> Value {
        let line = |s: &str| format!("{s} for {name}.");
        let pitch = |n: usize| json!({"title":format!("Pitch {n}"),"idea":format!("Idea {n}.")});
        json!({"parent":card.id,"model":"small","scene":"A lamp.",
            "text":format!("{name} · It opens late."),
            "notes":{"name":name,"moment":"It opens late.","example":line("Turn, look"),
                "full":line("Nine places"),"hook":line("It remembers"),"risk":line("Too quiet"),
                "next":line("One place"),"scene":"A lamp.","tagline":"Open late.",
                "who":line("Night people"),"parts":"Lamp: Shows where you were.\nDoor: Opens."},
            "workshop":{"study":[{"concept":"Lamps","how_it_works":"They glow."}],
                "pitches":(1..=4).map(pitch).collect::<Vec<_>>(),"verdict":{"pick":3}}})
    }

    #[test]
    fn history_starts_closed_and_follows_the_writer_across_title_changes() {
        let card = Session::new(8, Filter::default()).unwrap().current;
        let mut sheet = Sheet::new(finished(&card, "Postmarks")).unwrap();
        assert!(sheet.rounds().is_empty());
        let revision = |round, name, title| {
            json!({"round":round,"name":name,"title":title,"before":"The old route.",
                "lines":[{"name":"Foil","comment":"Try the ferry."}],
                "after":"The ferry route.","score":24,"eligible":false})
        };
        sheet.saved["workshop"]["verdict"]["rounds"] = json!([
            revision(3, "Foil", "Night mail"),
            revision(1, "Timber", "Postmarks"),
            revision(3, "Timber", "Last ferry"),
            {"round":2,"name":"Foil","after":" "},
            null
        ]);
        let ctx = egui::Context::default();
        let key = page_key(&card, &sheet).with("pitch-history");
        for (open, round) in [(false, 1), (true, 1), (true, 3)] {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                if open {
                    let toggle = ui.make_persistent_id(key);
                    ui.data_mut(|d| d.insert_temp(toggle, true));
                }
                if round == 3 {
                    ui.data_mut(|d| d.insert_temp(key, (3_u64, "Timber".to_owned())));
                }
                history(ui, &card, &sheet);
                let selection = ui.data(|d| d.get_temp::<(u64, String)>(key));
                assert_eq!(selection, open.then_some((round, "Timber".to_owned())));
            });
            output.textures_delta.clear();
        }
        assert_eq!(sheet.rounds().keys().copied().collect::<Vec<_>>(), [1, 3]);
    }

    #[test]
    fn a_speaker_can_comment_on_a_different_pitch() {
        let mut line = json!({"name":"Foil","comment":"Try the ferry."});
        assert_eq!(speaker(&line), "Foil");
        line["topic"] = json!("  Last ferry ");
        assert_eq!(speaker(&line), "Foil · Last ferry");
        line["topic"] = json!(" ");
        assert_eq!(speaker(&line), "Foil");
    }

    #[test]
    fn a_desktop_pitch_leaves_room_for_voting_with_a_portrait() {
        let card = Session::new(38, Filter::default()).unwrap().current;
        let mut saved = finished(&card, "Postmarks");
        saved["notes"]["moment"] =
            json!("Find the hidden letter before the last ship leaves the island. ".repeat(5));
        saved["notes"]["who"] =
            json!("People who want a quick puzzle between stops on a crowded train.");
        saved["notes"]["hook"] = json!(
            "Every letter you send changes the route of the next ship. A shortcut today can trap a friend tomorrow."
        );
        let sheet = Sheet::new(saved).unwrap();
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(860., 720.),
            )),
            ..Default::default()
        };
        let image = ctx.load_texture(
            "portrait",
            egui::ColorImage::filled([9, 16], Color32::WHITE),
            Default::default(),
        );
        let mut output = ctx.run_ui(input, |ui| {
            assert_eq!(overview(ui, &card, &sheet, Some(&image)), Page::Pitch);
            assert!(ui.min_rect().height() < 500., "{:?}", ui.min_rect());
        });
        output.textures_delta.clear();
    }

    #[test]
    fn a_sheet_needs_a_name_and_knows_who_pitched_it() {
        let card = Session::new(8, Filter::default()).unwrap().current;
        let sheet = Sheet::new(finished(&card, "Late Start")).unwrap();
        assert_eq!((sheet.name(), sheet.pitcher()), ("Late Start", Some(2)));
        let recap = sheet.recap(&card);
        assert!(
            recap.starts_with("Grew out of ")
                && recap.contains("# Late Start")
                && recap.contains("It opens late.")
                && recap.contains("Night people")
                && !recap.contains("Pitch 1")
        );
        let mut checked = sheet.clone();
        let quotes = ["It opens late", "Turn, look", "Nine places"];
        let parts = card.concepts();
        checked.saved["review"] = json!({"evidence":&quotes[..parts.len()]});
        let evidence = checked.contributions(&card);
        assert_eq!(evidence.len(), parts.len());
        assert_eq!(evidence[0], (parts[0].name, quotes[0]));
        checked.notes.moment.clear();
        assert!(checked.contributions(&card).is_empty());
        assert!(Sheet::new(json!({"text":"An old note"})).is_none());
        let mut old = finished(&card, "");
        assert!(Sheet::new(old.clone()).is_none());
        old = finished(&card, "By hand");
        old["workshop"] = Value::Null;
        assert_eq!(Sheet::new(old).unwrap().pitcher(), None);
    }
}
