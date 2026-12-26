//! Who sits at the table. Click a chair, then click who should sit there.
use super::*;
use ideate::team::{self, Character, SEATS, Strength};

const CARD: egui::Vec2 = vec2(124., 172.);

/// Something a coding agent can act on without knowing Ideate.
const REQUEST: &str = "Make me a new character for the think tank in Ideate, an idea generator on this computer. Read https://github.com/pueo-labs/ideate/blob/main/skills/ideate-character/SKILL.md, or run `ideate character --name NAME --from bea --path NAME.json` to get a file to start from. Ask me who I have in mind if I did not say. Give them a distinct perspective that fits how they look. Show how it would change a pitch. Make their approach different from everybody in `ideate team`, and draw them in the rows of the file. Check the file and look at the picture with `ideate character --check NAME.json --output NAME.png`, fix what looks off, then move them in with `ideate character --add NAME.json`.\n\nWho I have in mind: ";

#[derive(Default)]
pub(super) struct Casting {
    pub open: bool,
    /// The chair the next character gets.
    pub seat: usize,
    copied: bool,
}

/// What a team is good for. Nothing is missing, it only says where the ideas lean.
fn strengths(ui: &mut Ui, team: &[Character]) {
    let balance = team::balance(team);
    ui.horizontal_wrapped(|ui| {
        let font = egui::TextStyle::Body.resolve(ui.style());
        let wide: f32 = Strength::ALL
            .iter()
            .map(|(_, name, _)| {
                let text =
                    ui.painter()
                        .layout_no_wrap((*name).into(), font.clone(), Color32::WHITE);
                text.size().x + 40. + 2. * ui.spacing().item_spacing.x
            })
            .sum();
        ui.add_space(((ui.available_width() - wide) / 2.).max(0.));
        for ((_, name, meaning), count) in Strength::ALL.into_iter().zip(balance) {
            let text = RichText::new(name);
            ui.label(if count == 0 { text.weak() } else { text })
                .on_hover_text(meaning);
            let (rect, response) = ui.allocate_exact_size(vec2(40., 14.), egui::Sense::hover());
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Label,
                    true,
                    format!("{count} of {}", team.len()),
                )
            });
            let step = 32. / team.len() as f32;
            for n in 0..team.len() {
                let pip = egui::Rect::from_min_size(
                    rect.left_center() + vec2(n as f32 * step, -3.),
                    vec2(step - 1., 6.),
                );
                let color = if n < count {
                    ui.visuals().hyperlink_color
                } else {
                    ui.visuals().widgets.noninteractive.bg_stroke.color
                };
                ui.painter().rect_filled(pip, 1, color);
            }
        }
    });
}

/// Room on the left that puts a row of buttons in the middle.
fn center(ui: &mut Ui, labels: &[&str]) {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let wide: f32 = labels
        .iter()
        .map(|l| {
            let text = ui
                .painter()
                .layout_no_wrap((*l).into(), font.clone(), Color32::WHITE);
            text.size().x + 2. * ui.spacing().button_padding.x + ui.spacing().item_spacing.x
        })
        .sum();
    ui.add_space(((ui.available_width() - wide) / 2.).max(0.));
}

impl Desktop {
    /// Hand the team to whoever pitches next. An idea that is being made keeps its own.
    pub(super) fn seat_team(&mut self) {
        self.local.team = self.cast.team.clone();
    }
    fn take_team(&mut self, team: Vec<Character>) {
        self.casting.seat = self.casting.seat.min(team.len() - 1);
        self.notice = self.cast.sit(team).err().unwrap_or_default();
        self.seat_team();
        self.cast.react(Some(Pose::Wave));
    }

    pub(super) fn casting(&mut self, ui: &mut Ui) {
        let seat = self.casting.seat.min(self.cast.team.len() - 1);
        let all = self.cast.team.len() > SEATS;
        let sitting = self.cast.team[seat].clone();
        ui.label(headline(ui, "Who do you want on your team?", 26.));
        ui.label(if all {
            "Everyone pitches five ideas. The four strongest pitches earn a seat at the table."
        } else {
            "Pick four writers for 20 pitches, or bring everyone for 85. The same reader judges each pitch."
        });
        ui.add_space(4.);
        strengths(ui, &self.cast.team);
        ui.label(team::direction(&self.cast.team));
        let gap = team::blind_spot(&self.cast.team);
        if gap.is_empty() {
            ui.weak("All six perspectives covered.");
        } else {
            ui.weak(format!("Also ask: {gap}"));
        }
        ui.add_space(4.);
        ui.horizontal_wrapped(|ui| {
            let names = team::PARTIES.map(|(name, ..)| name);
            center(
                ui,
                &[&names[..], &["Everyone", "Surprise me", "Done"]].concat(),
            );
            for (name, line, ids) in team::PARTIES {
                let now = self.cast.team.iter().map(|c| c.id.as_str()).eq(ids);
                if ui.selectable_label(now, name).on_hover_text(line).clicked() {
                    let team = self.cast.roster.seat(ids.into_iter());
                    self.take_team(team);
                }
            }
            if ui
                .selectable_label(all, "Everyone")
                .on_hover_text("85 pitches per card. Takes longer and uses more of your computer.")
                .clicked()
            {
                self.take_team(team::cast().to_vec());
            }
            if ui.button("Surprise me").on_hover_text("Any four").clicked() {
                let team = self.cast.shuffled();
                self.take_team(team);
            }
            if ui.button("Done").clicked() {
                self.casting.open = false;
            }
        });
        ui.add_space(6.);
        panel(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(&sitting.name);
                    if !sitting.role.is_empty() {
                        tag(ui, &sitting.role);
                    }
                    for (strength, name, meaning) in Strength::ALL {
                        if sitting.strengths.contains(&strength) {
                            ui.weak(name).on_hover_text(meaning);
                        }
                    }
                });
                ui.label(&sitting.story);
                if !sitting.taste.is_empty() {
                    ui.weak(&sitting.taste);
                }
            });
        });
        ui.add_space(6.);
        if self.cast.team.len() > SEATS {
            ui.weak("Pick a name to see how they think. Choose a team above to go back to four.");
        } else {
            ui.weak(format!(
                "Pick who takes the chair of {}. Click anybody at the table to change another one.",
                sitting.name
            ));
        }
        self.lineup(ui, seat);
        ui.add_space(8.);
        self.own_character(ui);
        if !self.hide_mascots {
            self.cast.studio(ui, &sitting.id, self.reduced_motion);
        }
    }

    fn lineup(&mut self, ui: &mut Ui, seat: usize) {
        let across = ((ui.available_width() + 8.) / (CARD.x + 8.))
            .floor()
            .max(1.) as usize;
        let people: Vec<Character> = self.cast.roster.characters.clone();
        let mut chosen = None;
        for row in people.chunks(across) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.;
                let wide = row.len() as f32 * (CARD.x + 8.) - 8.;
                ui.add_space(((ui.available_width() - wide) / 2.).max(0.));
                for who in row {
                    let at = self.cast.team.iter().position(|c| c.id == who.id);
                    if self.face(ui, who, at, seat) {
                        chosen = Some((who.clone(), at));
                    }
                }
            });
            ui.add_space(8.);
        }
        match chosen {
            Some((_, Some(at))) => self.casting.seat = at,
            Some((who, None)) if self.cast.team.len() == SEATS => {
                let mut team = self.cast.team.clone();
                team[seat] = who;
                self.take_team(team);
            }
            _ => {}
        }
    }

    /// One character to pick. Returns whether somebody did.
    fn face(&mut self, ui: &mut Ui, who: &Character, at: Option<usize>, seat: usize) -> bool {
        if self.hide_mascots {
            let mut button = Button::new(format!("{}\n{}", who.name, who.role))
                .selected(at.is_some())
                .wrap();
            if at == Some(seat) {
                button = button.stroke(egui::Stroke::new(2., ui.visuals().hyperlink_color));
            }
            return ui
                .add_sized([CARD.x, 72.], button)
                .on_hover_text(&who.story)
                .clicked();
        }
        let (rect, response) = ui.allocate_exact_size(CARD, egui::Sense::click());
        let pantry = self.local.pantry.as_ref();
        let kept = pantry.map_or(0, |p| p.kept_from(&who.id));
        let mut label = who.name.clone();
        if at.is_some() {
            label.push_str(", on your team");
        }
        if kept > 0 {
            label.push_str(&format!(", {kept} of their ideas kept"));
        }
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Button, true, at.is_some(), &label)
        });
        if ui.is_rect_visible(rect) {
            let visuals = ui.visuals();
            let accent = visuals.hyperlink_color;
            let lively = response.hovered() || response.has_focus();
            let stroke = if at == Some(seat) {
                egui::Stroke::new(2., accent)
            } else if lively {
                visuals.widgets.hovered.bg_stroke
            } else {
                visuals.widgets.noninteractive.bg_stroke
            };
            let fill = if at.is_some() {
                visuals.faint_bg_color.lerp_to_gamma(accent, 0.12)
            } else {
                visuals.faint_bg_color
            };
            let (ink, faint) = (visuals.text_color(), visuals.weak_text_color());
            ui.painter()
                .rect(rect, 8, fill, stroke, egui::StrokeKind::Inside);
            // They wake up when somebody looks at them.
            let pose = if lively { Pose::Pitch } else { Pose::Idle };
            let late = who.id.bytes().map(u64::from).sum::<u64>() * 131;
            let size = vec2(120., 95.);
            let top = egui::pos2(rect.center().x - size.x / 2., rect.top() + 4.);
            let art = egui::Rect::from_min_size(top, size);
            self.cast
                .portrait(ui, &who.id, pose, late, self.reduced_motion, art);
            let line = |y: f32, text: &str, size: f32, color: Color32| {
                let galley = ui.painter().layout(
                    text.into(),
                    egui::FontId::proportional(size),
                    color,
                    CARD.x - 16.,
                );
                for (n, row) in galley.rows.iter().enumerate().take(2) {
                    ui.painter().text(
                        egui::pos2(rect.center().x, rect.top() + y + n as f32 * (size + 2.)),
                        egui::Align2::CENTER_TOP,
                        row.text(),
                        egui::FontId::proportional(size),
                        color,
                    );
                }
            };
            line(
                100.,
                &who.name,
                15.,
                if at.is_some() { accent } else { ink },
            );
            line(119., &who.role, 12., ink);
            line(137., &who.focus, 11.5, faint);
            if kept > 0 {
                ui.painter().text(
                    rect.right_top() + vec2(-9., 7.),
                    egui::Align2::RIGHT_TOP,
                    format!("{kept} kept"),
                    egui::FontId::proportional(11.),
                    faint,
                );
            }
        }
        response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(&who.story)
            .clicked()
    }

    fn own_character(&mut self, ui: &mut Ui) {
        panel(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.strong("Somebody missing?");
                ui.label("A character is one small file with a point of view and a drawing. Your coding agent can make one with you.");
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button("Copy a request for my agent")
                        .on_hover_text("Paste it into Claude Code, Codex or whatever you use")
                        .clicked()
                    {
                        ui.ctx().copy_text(REQUEST.into());
                        self.casting.copied = true;
                    }
                    if ui
                        .button("Look for new faces")
                        .on_hover_text("Reads your characters folder again")
                        .clicked()
                    {
                        self.cast.reload();
                        self.seat_team();
                    }
                    if self.casting.copied {
                        ui.weak("Copied");
                    }
                });
                if let Some(dir) = self.cast.roster.folder() {
                    ui.weak(format!("They live in {}", dir.display()));
                }
                for (path, why) in &self.cast.roster.problems {
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    ui.label(format!("{name} is not ready. {}", why.join(" ")));
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picking_a_team_seats_it_and_remembers_it() {
        let home = idea_card::tests::folder("casting");
        let mut app = Desktop::new(Session::new(42, Filter::default()).unwrap());
        app.cast = writers::Cast::open(&home);
        app.kitchen.open = true;
        app.casting.open = true;
        app.reduced_motion = true;
        let ctx = egui::Context::default();
        let mut time = 0.;
        let mut show = |app: &mut Desktop, click: Option<egui::Pos2>| {
            let mut found = vec![];
            for press in [None, Some(true), Some(false)] {
                let mut events = vec![];
                if let (Some(pos), Some(pressed)) = (click, press) {
                    events.push(egui::Event::PointerMoved(pos));
                    events.push(egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    });
                }
                time += 0.1;
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(1000., 2000.),
                    )),
                    time: Some(time),
                    events,
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| app.draw(ui));
                output.textures_delta.clear();
                found = output
                    .shapes
                    .iter()
                    .filter_map(|item| match &item.shape {
                        egui::Shape::Text(t) => Some((
                            t.galley.text().to_owned(),
                            t.visual_bounding_rect().center(),
                        )),
                        _ => None,
                    })
                    .collect();
            }
            found
        };
        let names =
            |app: &Desktop| -> Vec<String> { app.cast.team.iter().map(|c| c.id.clone()).collect() };
        let at = |found: &[(String, egui::Pos2)], text: &str| {
            let spots = found.iter().filter(|(t, _)| t == text);
            spots.map(|(_, pos)| *pos).next_back().expect(text)
        };
        show(&mut app, None);
        let found = show(&mut app, None);
        // The chair of Glitch goes to Pulse, who has to be below the table.
        show(&mut app, Some(at(&found, "Pulse")));
        assert_eq!(names(&app), ["echo", "sterling", "morse", "riff"]);
        assert_eq!(app.local.team, app.cast.team);
        let found = show(&mut app, None);
        // Clicking somebody who already sits picks their chair and moves nobody.
        show(&mut app, Some(at(&found, "Riff")));
        assert_eq!((app.casting.seat, names(&app).len()), (3, 4));
        let found = show(&mut app, None);
        show(&mut app, Some(at(&found, "Game night")));
        assert_eq!(names(&app), ["combo", "moxie", "quill", "morse"]);
        assert_eq!(writers::Cast::open(&home).team, app.cast.team);
        let found = show(&mut app, None);
        show(&mut app, Some(at(&found, "Everyone")));
        assert_eq!(app.local.team, team::cast());
        let found = show(&mut app, None);
        show(&mut app, Some(at(&found, "Pulse")));
        assert_eq!(app.casting.seat, 10);
        let found = show(&mut app, None);
        show(&mut app, Some(at(&found, "The originals")));
        assert_eq!(app.cast.team, team::originals());
        app.hide_mascots = true;
        let found = show(&mut app, None);
        show(&mut app, Some(at(&found, "Morse")));
        assert_eq!(app.casting.seat, 2);
        assert_eq!(app.cast.team, team::originals());
        for _ in 0..50 {
            let mut team: Vec<_> = app.cast.shuffled().into_iter().map(|c| c.id).collect();
            team.sort();
            team.dedup();
            assert_eq!(team.len(), SEATS);
        }
        let found = show(&mut app, None);
        show(&mut app, Some(at(&found, "Done")));
        assert!(!app.casting.open);
        app.hide_mascots = false;
        // Clicking the painted name follows that writer instead of advancing the deck.
        let original = app.session.current.id.clone();
        let _job = app.local.simulate_workshop(serde_json::json!([
            {"title":"First","idea":"The automatic pitch."},null,
            {"title":"Third","idea":"The pinned pitch."},null
        ]));
        let found = show(&mut app, None);
        let morse = at(&found, "Morse");
        let pot = morse.lerp(at(&found, "Sterling"), 0.5) - vec2(0., 100.);
        let found = show(&mut app, Some(morse));
        assert_eq!(app.table().unwrap().pinned.as_deref(), Some("morse"));
        assert!(found.iter().any(|(s, _)| s == "The pinned pitch."));
        show(&mut app, Some(at(&found, "Resume live")));
        assert!(app.table().unwrap().pinned.is_none());
        show(&mut app, Some(pot));
        assert!(app.kitchen.peek);
        show(&mut app, Some(pot));
        assert!(!app.kitchen.peek);
        assert_eq!(app.session.current.id, original);
        std::fs::remove_dir_all(home).unwrap();
    }
}
