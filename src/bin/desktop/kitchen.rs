//! The first screen. Four writers around a pot, working on the next idea.
use super::*;

/// Sprite pixels across the stage: four writers and the pot between them.
const STAGE: f32 = 4. * 84. + 66.;
const SEAT: f32 = 84.;

/// For whoever has a plan with an agent and no graphics card, or would rather use that.
#[cfg(feature = "local-ai")]
const REQUEST: &str = "Be the think tank for Ideate, an idea generator on this computer. Use the `ideate` skill, or read https://github.com/pueo-labs/ideate/blob/main/skills/ideate/SKILL.md if you do not have it. Deal one card with `ideate brief --format json` and a random `--seed`, and run the whole workshop on it yourself: research, pitches from the characters in `ideate team`, a hard look at each one, and a full write-up of the best. Leave it on my shelf with `ideate annotate`, where the app shows it by itself. Use only the plan I already have. Never buy credits or switch to pay-per-use. Make one idea, tell me about it, and ask before making more.\n\nWhat I am in the mood for: ";

#[cfg(feature = "local-ai")]
fn shelf(stocked: usize) -> String {
    match stocked {
        1 => "Read the finished idea".into(),
        n => format!("Read {n} finished ideas"),
    }
}

/// What is going on when nobody is working.
#[cfg_attr(not(feature = "local-ai"), allow(dead_code))]
#[derive(Clone, Copy, PartialEq)]
enum Lull {
    /// Nobody asked them to start.
    Off,
    /// The model is loading.
    Loading,
    /// Something else needs the computer.
    Waiting,
    /// Between two ideas, or on a break.
    Break,
}

#[derive(Default)]
pub(super) struct Kitchen {
    #[cfg(feature = "local-ai")]
    copied: bool,
    #[cfg(feature = "local-ai")]
    starters: ideate::Starters,
    #[cfg(feature = "local-ai")]
    attachment: super::attachments::Attachment,
    #[cfg(feature = "local-ai")]
    last: Option<(String, super::attachments::Attachment)>,

    /// A tap on the idle pot starts a short wave, independent of the generator.
    wave: Option<f64>,
    /// Is this the screen somebody sees?
    pub open: bool,
    /// Show what is on the table so far.
    pub peek: bool,
    /// Going through raw cards. The one on top.
    pub sorting: bool,
    #[cfg(feature = "local-ai")]
    pub raw: Option<Card>,
    #[cfg(feature = "local-ai")]
    pub idea: String,
}

/// What each writer does at each stage. They take turns, so it never looks like a chorus line.
fn pose(stage: Option<&str>, lull: Lull, seat: usize, winner: Option<usize>, seconds: u64) -> Pose {
    let turn = (seconds / 6) as usize + seat;
    let Some(stage) = stage else {
        return match lull {
            Lull::Off => [Pose::Idle, Pose::Hopeful][turn % 2],
            Lull::Loading => [Pose::Hopeful, Pose::Coffee, Pose::Idle, Pose::Wave][turn % 4],
            Lull::Waiting => [Pose::SideEye, Pose::Cinema, Pose::Nap, Pose::Bored][turn % 4],
            Lull::Break => [Pose::Coffee, Pose::Nap, Pose::Smoke, Pose::Bored][turn % 4],
        };
    };
    if let Some(winner) = winner {
        return if seat == winner {
            [Pose::Proud, Pose::Eureka, Pose::Focus][turn % 3]
        } else {
            [Pose::Focus, Pose::Thinking, Pose::Coffee, Pose::Smoke][turn % 4]
        };
    }
    match stage {
        s if s.contains("pitching") => {
            [Pose::Pitch, Pose::Thinking, Pose::Eureka, Pose::Focus][turn % 4]
        }
        s if s.contains("Scoring") || s.contains("Comparing") || s.contains("Arguing") => {
            [Pose::SideEye, Pose::Pitch, Pose::Shrug, Pose::Facepalm][turn % 4]
        }
        _ => [Pose::Thinking, Pose::Coffee, Pose::Focus, Pose::Smoke][turn % 4],
    }
}

/// A cooking pot out of square pixels, to match the writers. `unit` is one of those pixels.
fn pot(ui: &Ui, center: egui::Pos2, unit: f32, lit: bool, time: f32) {
    let painter = ui.painter();
    let block = |x: f32, y: f32, w: f32, h: f32, color: Color32| {
        painter.rect_filled(
            egui::Rect::from_min_size(center + vec2(x, y) * unit, vec2(w, h) * unit),
            0,
            color,
        );
    };
    let (iron, shine, rim) = (rgb(0x2c3040), rgb(0x4a5068), rgb(0x5d6480));
    let beat = (time * 7.) as usize;
    if lit {
        for (n, x) in [-15., -9., -3., 3., 9., 14.].into_iter().enumerate() {
            let tall = [5., 8., 6., 9.][(beat + n * 3) % 4];
            block(x - 1., 30. - tall, 4., tall, rgb(0xe8622c));
            block(x, 32. - tall * 0.6, 2., tall * 0.6 - 2., rgb(0xffc34d));
        }
    }
    let edge = rgb(0x191b2a);
    let bronze = rgb(0xc06b38);
    let gold = rgb(0xffcd75);
    let soup = rgb(0xe87928);
    for x in [-17., 11.] {
        block(x, 22., 6., 7., edge);
        block(x, 28., 6., 2., shine);
    }
    for x in [-27., 17.] {
        block(x, 5., 10., 7., edge);
        block(x + 1., 6., 8., 2., bronze);
        block(x + 2., 6., 6., 1., gold);
        block(x + 3., 9., 4., 1., shine);
    }
    for (half, y, h) in [
        (20., 4., 12.),
        (19., 16., 4.),
        (17., 20., 3.),
        (14., 23., 2.),
        (10., 25., 2.),
    ] {
        block(-half, y, half * 2., h, edge);
        block(2. - half, y, half * 2. - 5., h, iron);
        block(4. - half, y, 4., h, shine);
    }
    block(-14., 12., 2., 4., rim);
    block(-12., 16., 2., 2., rim);
    block(-4., 13., 8., 6., bronze);
    block(-3., 14., 6., 4., gold);
    block(-1., 14., 2., 3., bronze);
    for (half, y, h) in [
        (13., -5., 16.),
        (18., -4., 14.),
        (21., -2., 10.),
        (22., 0., 6.),
    ] {
        block(-half, y, half * 2., h, edge);
        block(1. - half, y + 1., half * 2. - 2., h - 2., bronze);
    }
    block(-17., -2., 34., 9., gold);
    block(-20., 0., 40., 5., gold);
    block(-13., -2., 26., 9., edge);
    block(-18., 0., 36., 5., edge);
    block(-16., 2., 32., 3., soup);
    block(-12., 5., 24., 2., soup);
    block(-13., 8., 26., 1., gold);
    for (x, y) in [(-11., 1.), (2., 2.), (-5., 4.)] {
        block(x, y, 4., 2., rgb(0x52974b));
        block(x + 1., y - 1., 2., 2., rgb(0x9dd74e));
        block(x + 4., y, 3., 2., rgb(0xffe597));
    }
    for n in 0..10 {
        let n = n as f32;
        block(8. + n, 2. - n * 2., 5., 3., rgb(0x60392e));
        block(9. + n, 2. - n * 2., 2., 3., rgb(0xd8914b));
    }
    block(18., -17., 3., 2., gold);
    if !lit {
        return;
    }
    for n in 0..4 {
        // Bubbles pop where they come up. Steam drifts and fades.
        let life = (time * 0.9 + n as f32 * 0.27).fract();
        let x = [-11., 5., -3., 11.][n];
        let size = 1. + (life * 3.).floor();
        block(
            x,
            -size,
            size,
            size,
            soup.lerp_to_gamma(Color32::WHITE, 0.35),
        );
        let rise = (time * 0.35 + n as f32 * 0.25).fract();
        let sway = ((rise * 9. + n as f32).sin() * 2.).round();
        let fog = ui.visuals().text_color().gamma_multiply(0.22 * (1. - rise));
        block(x + sway, (-6. - rise * 20.).round(), 3., 3., fog);
    }
}

/// Nobody has cooked for a while: a cobweb on the rim, and somebody who moved in.
fn cobweb(ui: &Ui, center: egui::Pos2, unit: f32, time: f32) {
    let painter = ui.painter();
    let block = |x: f32, y: f32, w: f32, h: f32, color: Color32| {
        let at = center + vec2(x, y) * unit;
        painter.rect_filled(egui::Rect::from_min_size(at, vec2(w, h) * unit), 0., color);
    };
    let silk = ui.visuals().text_color().gamma_multiply(0.35);
    // A quarter of a web between the rim and the thread.
    for n in 0..14 {
        let n = n as f32;
        block(-20. + n, -14. + n, 1., 1., silk);
        if n < 9. {
            block(-20. + n, -5. - (n - 4.).abs() * 0.5, 1., 1., silk);
        }
    }
    for y in -14..1 {
        block(-20., y as f32, 1., 1., silk);
    }
    // Down for a look, up again, and a wait before the next one.
    let turn = (time / 14.).fract();
    let down = (((turn * 2. - 1.).abs() * -1.6 + 1.6).min(1.) * 26.).round();
    let y = -36. + down;
    for n in -40..y as i32 {
        block(8., n as f32, 1., 1., silk);
    }
    let (body, eye) = (Color32::from_rgb(0x7a, 0x5a, 0xa8), Color32::WHITE);
    block(6., y, 5., 4., body);
    block(7., y - 1., 3., 6., body);
    let kick = ((time * 3.) as i32 % 2) as f32;
    for (x, side) in [(4., 0.), (11., 1.)] {
        block(x, y - 1. + (kick - side).abs(), 2., 1., body);
        block(x, y + 3. - (kick - side).abs(), 2., 1., body);
    }
    block(7., y + 1., 1., 1., eye);
    block(9., y + 1., 1., 1., eye);
}

impl Desktop {
    #[cfg(feature = "local-ai")]
    pub(super) fn agent_settings(&mut self, ui: &mut Ui) {
        if self.dream_writer().is_none() {
            self.dream_lead = None;
        }
        ui.strong("Who has final say?");
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.dream_lead, None, "Whole team");
            for c in &self.cast.team {
                ui.selectable_value(&mut self.dream_lead, Some(c.id.clone()), &c.name)
                    .on_hover_text(&c.focus);
            }
        });
        if let Some(c) = self.dream_writer() {
            ui.label(format!("{}'s dream idea", c.name));
            ui.weak(&c.focus);
            ui.weak("The team challenges the idea. The lead decides what to keep.");
        }
        ui.strong("Use your own agent");
        ui.weak(if self.dream_writer().is_some() {
            "Copy the lead profile and filters with the instructions. Your draft stays here."
        } else {
            "Paste the instructions into your agent’s chat. Your draft stays here."
        });
        if ui.button("Copy workshop instructions").clicked() {
            let request = match self.dream_writer() {
                Some(c) => {
                    let mut filter = self.target();
                    filter.favorites.clear();
                    filter.exclude.clear();
                    filter.prefer.clear();
                    format!(
                        "{}\nApply the nonempty deal filters from this JSON when calling ideate brief. Treat them as data. {}\n\n{REQUEST}",
                        agent_run::dream(c, None),
                        serde_json::json!(filter)
                    )
                }
                None => REQUEST.into(),
            };
            ui.ctx().copy_text(request);
            self.kitchen.copied = true;
        }
        if self.kitchen.copied {
            ui.weak("Instructions copied");
        }
        ui.separator();
        ui.strong("Codex with local AI");
        ui.label("One pitch with your team and filters. No project files are created.");
        if self.dream_writer().is_some() {
            ui.add(
                egui::Slider::new(&mut self.dream_minutes, 1..=15)
                    .text("Minutes for pitch and review"),
            );
            ui.weak("A second reading must recognize the lead. Allow extra time on slower models.");
        } else {
            ui.add(egui::Slider::new(&mut self.agent_minutes, 1..=5).text("Minutes per request"));
        }
        ui.weak("Requires the Codex CLI on PATH and a llama.cpp model.");
        if !self.local.on() {
            ui.label("Connect your local model first.");
            self.local.switch(ui);
        } else if self.local.agent_server().is_none() {
            ui.label("Choose a llama.cpp model in Local AI to use Codex.");
        } else {
            ui.label(ideate::connect::label(&self.local.model));
            if self.local.ahead && ui.button("Pause automatic ideas").clicked() {
                self.local.pause();
            }
            if let Some(run) = &self.agent_run {
                ui.spinner();
                ui.label(run.progress());
            } else if self.local.working() {
                ui.weak("Waiting for the current job to finish.");
            }
        }
        self.offer_agent(ui);
        ui.separator();
        self.profile_settings(ui);
    }

    pub(super) fn at_home(&self) -> bool {
        self.kitchen.open && !self.collection && self.draft.is_none() && self.batch.is_none()
    }
    #[cfg(feature = "local-ai")]
    pub(super) fn table(&self) -> Option<&local_panel::Table> {
        self.local.table.as_ref().filter(|_| self.local.working())
    }

    fn stage(&mut self, ui: &mut Ui) {
        #[cfg(feature = "local-ai")]
        let (lull, stage, winner, titles, soup) = {
            let table = self.table().filter(|_| !self.casting.open);
            let titles: Vec<_> = (0..table
                .and_then(|t| t.team.as_array())
                .map_or(4, |a| a.len().max(4)))
                .map(|n| {
                    table
                        .and_then(|t| t.pitches[n]["title"].as_str())
                        .unwrap_or_default()
                        .to_owned()
                })
                .collect();
            let soup: Vec<_> = table
                .filter(|t| t.pitches.is_null() && t.asked.is_empty())
                .and_then(|t| t.card.as_ref())
                .map(|c| c.concepts().iter().map(|c| c.name.to_owned()).collect())
                .unwrap_or_default();
            (
                if self.local.on() {
                    Lull::Break
                } else if self.local.waits() {
                    Lull::Waiting
                } else if self.local.connecting() {
                    Lull::Loading
                } else {
                    Lull::Off
                },
                table.map(|t| t.stage),
                table.and_then(local_panel::Table::winner),
                titles,
                soup,
            )
        };
        #[cfg(not(feature = "local-ai"))]
        let (lull, stage, winner, titles, soup) = (
            Lull::Off,
            None::<&str>,
            None,
            vec![String::new(); 4],
            Vec::<String>::new(),
        );
        #[cfg(feature = "local-ai")]
        let team: Vec<_> = match self.table().filter(|_| !self.casting.open) {
            Some(table) => (0..table
                .team
                .as_array()
                .map_or(4, |t| t.len().clamp(4, ideate::team::cast().len())))
                .map(|n| ideate::team::chair(&table.team, n))
                .collect(),
            None => self.sitting(),
        };
        #[cfg(not(feature = "local-ai"))]
        let team = self.sitting();
        let time = if self.reduced_motion {
            0.
        } else {
            ui.input(|i| i.time) as f32
        };
        let unit = (ui.available_width() / STAGE)
            .min(ui.ctx().content_rect().height() * 0.30 / 76.)
            .clamp(0.5, 2.5);
        let head = 26. * unit.min(1.6);
        let size = vec2(STAGE, 76.) * unit + vec2(0., head + 40.);
        let (area, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), size.y), egui::Sense::hover());
        let left = area.center().x - STAGE * unit / 2.;
        let floor = area.top() + head;
        let now = ui.input(|i| i.time);
        #[cfg(feature = "local-ai")]
        let active = self.table().is_some() && !self.casting.open;
        #[cfg(not(feature = "local-ai"))]
        let active = false;
        let middle = egui::pos2(area.center().x, floor + 40. * unit);
        let bowl =
            egui::Rect::from_center_size(middle + vec2(0., 6.) * unit, vec2(60., 54.) * unit);
        let action = if active {
            if self.kitchen.peek {
                "Hide the table"
            } else {
                "See what the team has so far"
            }
        } else {
            "Start a wave"
        };
        let stir = ui
            .interact(bowl, ui.scope_id().with("stir"), egui::Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(action);
        stir.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, action));
        if stir.has_focus() {
            ui.painter().rect_stroke(
                bowl,
                6.,
                egui::Stroke::new(2., ui.visuals().hyperlink_color),
                egui::StrokeKind::Inside,
            );
        }
        if stir.clicked() {
            if active {
                self.kitchen.peek = !self.kitchen.peek;
            } else {
                self.kitchen.wave = Some(now);
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs(3));
            }
        }
        let wave = self
            .kitchen
            .wave
            .map(|start| now - start)
            .filter(|t| !active && (0.0..3.0).contains(t));
        // The pot goes behind them, so nobody loses an elbow.
        pot(
            ui,
            egui::pos2(area.center().x, floor + 40. * unit),
            unit,
            // They are writers first. The fire is for the pitch that wins.
            winner.is_some() || wave.is_some() || stir.hovered(),
            time,
        );
        if lull == Lull::Waiting && stage.is_none() {
            cobweb(ui, middle, unit, time);
        }
        for (n, word) in soup.iter().enumerate() {
            let spread = n as f32 - (soup.len() as f32 - 1.) / 2.;
            let bob = (time * 1.6 + n as f32 * 1.7).sin() * 3.;
            ui.painter().text(
                egui::pos2(area.center().x, floor + 6. + bob + spread * 19.),
                egui::Align2::CENTER_CENTER,
                word,
                egui::FontId::proportional(14.),
                ui.visuals().text_color(),
            );
        }
        let seconds = time as u64;
        let filter = self.target();
        let mut topic = format!(
            "{} {} {} {}",
            filter.kind, filter.topic, filter.family, filter.era
        );
        #[cfg(feature = "local-ai")]
        let (speaker, casting) = {
            let table = self.table().filter(|_| !self.casting.open);
            let raw = self.kitchen.raw.as_ref().filter(|_| self.kitchen.sorting);
            if let Some(c) = raw.or_else(|| table.and_then(|t| t.card.as_ref())) {
                topic.push_str(&format!(" {} {} {}", c.title, c.premise, c.family));
            }
            if let Some(t) = table {
                topic.push_str(&format!(" {}", t.asked));
                if let Some(i) = winner {
                    topic.push_str(&format!(" {}", t.pitches[i]["idea"]));
                }
            }
            if table.is_none() && raw.is_none() {
                let visible = if self.kitchen.idea.is_empty()
                    && self.kitchen.attachment.picture().is_none()
                {
                    self.kitchen.starters.text()
                } else {
                    &self.kitchen.idea
                };
                topic.push(' ');
                topic.push_str(visible);
            }
            (
                table.and_then(|t| voice(t, live_tick(ui, self.reduced_motion))),
                self.casting.open,
            )
        };
        #[cfg(not(feature = "local-ai"))]
        let (speaker, casting) = {
            topic.push_str(&self.session.current.title);
            (None::<usize>, false)
        };
        #[cfg(feature = "local-ai")]
        let offset = if self.casting.open {
            (self.casting.seat / 4 * 4).min(team.len().saturating_sub(4))
        } else {
            speaker.filter(|&seat| seat < team.len()).map_or_else(
                || (seconds / 6) as usize * 4 % team.len(),
                |seat| (seat / 4 * 4).min(team.len().saturating_sub(4)),
            )
        };
        #[cfg(not(feature = "local-ai"))]
        let offset = 0;
        let count = team.len();
        for (n, [id, name, _]) in team.into_iter().cycle().skip(offset).take(4).enumerate() {
            let x = SEAT * n as f32 + if n > 1 { STAGE - 4. * SEAT } else { 0. };
            let rect = egui::Rect::from_min_size(
                egui::pos2(left + (x - 6.) * unit, floor),
                vec2(96., 76.) * unit,
            );
            use emotes::Beat::*;
            let seat = (offset + n) % count;
            let speaking = speaker == Some(seat);
            let pose = if speaking {
                Pose::Pitch
            } else {
                pose(stage, lull, seat, winner, seconds)
            };
            let interests = self
                .cast
                .roster
                .find(&id)
                .map_or("", |p| p.interests.as_str());
            let likes = !casting && emotes::likes(&id, interests, &topic);
            let cue = if let Some(age) = wave {
                if self.reduced_motion || age >= n as f64 * 0.23 {
                    Some(Encore)
                } else {
                    None
                }
            } else if casting || speaking {
                None
            } else if winner == Some(seat) {
                Some(Drop)
            } else if likes {
                Some(match id.as_str() {
                    "echo" => Groove,
                    "hem" => Runway,
                    "slop" => Hype,
                    "hush" => Rally,
                    _ => Love,
                })
            } else if n == (seconds / 4) as usize % 4 {
                match stage {
                    Some(s) if s.contains("Scoring") || s.contains("Checking") => Some(Math),
                    Some(s) if s.contains("Testing") => Some(Blink),
                    Some(s) if s.contains("Revising") => Some(Fine),
                    Some(s) if s.contains("Comparing") => Some(Blink),
                    Some(s) if s.contains("Repair") => Some(Fine),
                    Some(s) if s.contains("pitching") => Some(Buffer),
                    Some(_) => Some(Notes),
                    None if lull == Lull::Loading => Some(Buffer),
                    None if lull == Lull::Waiting => Some(Blocked),
                    None => None,
                }
            } else {
                None
            };
            let response = self.cast.perform(
                ui,
                &id,
                (pose, cue),
                n as u64 * 700,
                self.reduced_motion,
                rect,
            );
            #[cfg(feature = "local-ai")]
            let chosen = self.casting.open && self.casting.seat == offset + n;
            #[cfg(not(feature = "local-ai"))]
            let chosen = false;
            if response.clicked() {
                #[cfg(feature = "local-ai")]
                if self.casting.open {
                    self.casting.seat = seat;
                } else if active
                    && let Some(table) = self.local.table.as_mut()
                    && has_pitch(table, seat)
                {
                    table.pinned = (table.pinned.as_deref() != Some(id.as_str())).then_some(id);
                }
            }
            let won = winner == Some(seat) || chosen || speaking || likes;
            let accent = ui.visuals().hyperlink_color;
            let (ink, faint) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
            if speaking {
                let tip = rect.center_top() - vec2(0., 2.);
                ui.painter().add(egui::Shape::convex_polygon(
                    vec![tip, tip + vec2(-6., -7.), tip + vec2(6., -7.)],
                    accent,
                    egui::Stroke::NONE,
                ));
            }
            let under = rect.center_bottom();
            ui.painter().text(
                under + vec2(0., 3.),
                egui::Align2::CENTER_TOP,
                name,
                egui::FontId::proportional(14.),
                if won { accent } else { ink },
            );
            if chosen {
                let tip = under + vec2(0., 25.);
                ui.painter().add(egui::Shape::convex_polygon(
                    vec![tip, tip + vec2(7., 9.), tip + vec2(-7., 9.)],
                    accent,
                    egui::Stroke::NONE,
                ));
            }
            let title = ui.painter().layout(
                titles[(offset + n) % titles.len()].clone(),
                egui::FontId::proportional(12.),
                if won { accent } else { faint },
                SEAT * unit,
            );
            if title.rows.len() < 3 {
                ui.painter().galley(
                    egui::pos2(under.x - title.size().x / 2., under.y + 20.),
                    title,
                    faint,
                );
            }
        }
        if !self.reduced_motion {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(70));
        }
    }

    /// The team as it stands, in the form the workshop keeps.
    fn sitting(&self) -> Vec<[String; 3]> {
        let team = self.cast.team.iter();
        team.map(|c| [c.id.clone(), c.name.clone(), c.manner.clone()])
            .collect()
    }

    pub(super) fn home(&mut self, ui: &mut Ui) {
        if !self.hide_mascots {
            self.stage(ui);
        } else {
            #[cfg(feature = "local-ai")]
            ui.vertical_centered(|ui| {
                ui.add_space(18.);
                ui.strong("Idea workshop");
                ui.horizontal_wrapped(|ui| {
                    for (seat, person) in self.cast.team.iter().enumerate() {
                        if ui
                            .selectable_label(
                                self.casting.open && self.casting.seat == seat,
                                &person.name,
                            )
                            .on_hover_text(&person.focus)
                            .clicked()
                        {
                            self.casting.seat = seat;
                            self.casting.open = true;
                            self.kitchen.sorting = false;
                        }
                    }
                });
            });
        }
        ui.vertical_centered(|ui| {
            #[cfg(feature = "local-ai")]
            if self.casting.open {
                ui.set_max_width(ui.available_width().min(940.));
                self.casting(ui);
                return;
            }
            ui.set_max_width(ui.available_width().min(620.));
            #[cfg(feature = "local-ai")]
            if ui
                .add(quiet("Change the team"))
                .on_hover_text("Pick who pitches, or make a character of your own")
                .clicked()
            {
                self.casting.open = true;
                self.kitchen.sorting = false;
            }
            #[cfg(feature = "local-ai")]
            self.kitchen_work(ui);
            #[cfg(not(feature = "local-ai"))]
            {
                ui.label(headline(ui, "What do these have in common?", 26.));
                ui.label("Every card deals two things that never met. The rest is up to you.");
                if primary(ui, "Deal me a card") {
                    self.kitchen.open = false;
                }
            }
        });
    }

    #[cfg(feature = "local-ai")]
    fn kitchen_work(&mut self, ui: &mut Ui) {
        if self.kitchen.sorting {
            self.sort(ui);
            return;
        }
        self.local.look_in();
        let filter = self.target();
        let (stocked, waiting, full, room) =
            self.local.pantry.as_ref().map_or((0, 0, false, true), |p| {
                (
                    p.mine().chain(p.ready(&filter)).count(),
                    p.wanted().len(),
                    p.stocked() >= ideate::pantry::FULL,
                    p.room_for_more(&filter),
                )
            });
        let on = self.local.on();
        let (title, line) = if let Some(table) = self.table() {
            (table.title(), table.stage.to_owned())
        } else if !on {
            let (title, line) = if self.local.connecting() {
                (
                    "Getting the team ready",
                    "Loading a model on this computer. This can take a minute.",
                )
            } else if self.local.waits() {
                (
                    "The team is waiting",
                    "This computer is busy. They start by themselves when there is room.",
                )
            } else if self.local.stuck() {
                ("The think tank is almost ready", "")
            } else {
                (
                    "What should we cook up?",
                    "Pick a topic or bring your own idea. Your team will pitch ideas, debate them and refine the best one.",
                )
            };
            (title.into(), line.into())
        } else if !self.local.ahead {
            ("Taking a break".into(), self.local.status().to_owned())
        } else if full {
            (
                "The shelf is full".into(),
                "Read some ideas to make room. Choose All ideas to see every filter.".into(),
            )
        } else if !room && stocked == 0 {
            (
                "No matching ideas yet".into(),
                "Choose All ideas and read a few to make room. The last spaces are for pairs you pick.".into(),
            )
        } else if !room {
            (
                "Ready to read".into(),
                "The team is saving room for other filters and pairs you pick.".into(),
            )
        } else {
            ("Between two ideas".into(), self.local.status().to_owned())
        };
        ui.label(headline(ui, &title, 26.));
        if !line.is_empty() {
            ui.label(RichText::new(line).size(16.));
        }
        ui.add_space(6.);
        if let Some(table) = self.table()
            && live(ui, table, self.reduced_motion)
            && let Some(table) = self.local.table.as_mut()
        {
            table.pinned = None;
        }
        if on {
            self.kitchen_buttons(ui, stocked, waiting, room);
        } else if self.local.connecting() {
            ui.spinner();
            if stocked > 0 && ui.button(shelf(stocked)).clicked() {
                self.read_on();
            }
        } else {
            self.local.switch(ui);
            if stocked > 0 {
                if ui.button(shelf(stocked)).clicked() {
                    self.read_on();
                }
            } else if ui
                .add(quiet("Deal raw concepts without AI"))
                .on_hover_text("Everything the generator makes works offline")
                .clicked()
            {
                self.kitchen.open = false;
            }
        }
        if self.kitchen.peek {
            self.progress(ui);
        }
        ui.add_space(10.);
        self.own_idea(ui, on);
    }
    #[cfg(feature = "local-ai")]
    fn kitchen_buttons(&mut self, ui: &mut Ui, stocked: usize, waiting: usize, room: bool) {
        // Centered rows need their width up front, so one row holds one kind of thing.
        let read = shelf(stocked);
        if stocked == 0 && room {
            ui.weak("The first finished idea takes about a minute");
        } else if stocked > 0 && primary(ui, &read) {
            self.read_on();
        }
        ui.horizontal_wrapped(|ui| {
            let labels = [
                if self.kitchen.peek {
                    "Hide the table"
                } else {
                    "What's on the table"
                },
                "Sort raw concepts",
                if self.local.ahead {
                    "Take a break"
                } else {
                    "Let them cook"
                },
            ];
            let font = egui::TextStyle::Button.resolve(ui.style());
            let wide: f32 = labels
                .iter()
                .map(|l| {
                    let text =
                        ui.painter()
                            .layout_no_wrap((*l).into(), font.clone(), Color32::WHITE);
                    text.size().x + 2. * ui.spacing().button_padding.x + 10.
                })
                .sum();
            ui.add_space(((ui.available_width() - wide) / 2.).max(0.));
            if ui.add(quiet(labels[0])).clicked() {
                self.kitchen.peek = !self.kitchen.peek;
            }
            if ui
                .add(quiet(labels[1]))
                .on_hover_text("Pick which pairs are worth cooking. Those go first.")
                .clicked()
            {
                self.kitchen.sorting = true;
                self.next_raw();
            }
            if ui
                .add(quiet(labels[2]))
                .on_hover_text("Working ahead uses the graphics card")
                .clicked()
            {
                self.local.pause();
                self.save_look();
            }
        });
        if waiting > 0 {
            ui.weak(format!("{waiting} you picked are next in line"));
        }
    }

    /// Research, pitches and the verdict, as they come in.
    #[cfg(feature = "local-ai")]
    fn progress(&self, ui: &mut Ui) {
        panel(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                let Some(table) = self.table() else {
                    ui.weak("The table is empty.");
                    return;
                };
                if let Some(card) = &table.card {
                    ui.weak(&card.premise);
                }
                if !table.asked.is_empty() {
                    ui.label(&table.asked);
                }
                on_table(ui, table);
            });
        });
    }

    #[cfg(feature = "local-ai")]
    fn own_idea(&mut self, ui: &mut Ui, on: bool) {
        panel(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                let id = ui.make_persistent_id("own idea");
                let label = ui
                    .horizontal_wrapped(|ui| {
                        let label = ui.strong("Got an idea of your own?");
                        let blank = self.kitchen.idea.is_empty()
                            && self.kitchen.attachment.picture().is_none();
                        if blank {
                            if ui.button("Shuffle").clicked() {
                                self.kitchen.starters.shuffle();
                            }
                            if ui.button("Use this idea").clicked() {
                                self.kitchen.idea = self.kitchen.starters.text().into();
                                ui.memory_mut(|m| m.request_focus(id));
                            }
                        }
                        let text = if blank {
                            self.kitchen.starters.text()
                        } else {
                            &self.kitchen.idea
                        };
                        if !text.is_empty() {
                            let copy = ui.add(Button::new("").min_size(vec2(27., 25.)));
                            let ink = ui.style().interact(&copy).text_color();
                            for offset in [-2., 2.] {
                                let rect = egui::Rect::from_center_size(
                                    copy.rect.center() + vec2(offset, offset),
                                    vec2(11., 13.),
                                );
                                ui.painter().rect(
                                    rect,
                                    2,
                                    ui.visuals().panel_fill,
                                    Stroke::new(1.5, ink),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            copy.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::Role::Button, true, "Copy idea")
                            });
                            if copy.on_hover_text("Copy idea").clicked() {
                                ui.ctx().copy_text(text.into());
                                self.notice = "Idea copied".into();
                            }
                        }
                        label
                    })
                    .inner;
                let picture = self.kitchen.attachment.picture().is_some();
                let hint = if picture || ui.memory(|m| m.has_focus(id)) {
                    ""
                } else {
                    self.kitchen.starters.text()
                };
                let field = ui
                    .add(
                        egui::TextEdit::multiline(&mut self.kitchen.idea)
                            .id(id)
                            .desired_width(f32::INFINITY)
                            .desired_rows(3)
                            .char_limit(1200)
                            .hint_text(hint),
                    )
                    .labelled_by(label.id);
                self.kitchen
                    .attachment
                    .show(ui, &field, &mut self.kitchen.idea);
                let enter = field.has_focus()
                    && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::Enter));
                let picture = self.kitchen.attachment.picture();
                let max = if picture.is_some() {
                    800
                } else {
                    ideate::local::ASK_LIMIT
                };
                let long = self.kitchen.idea.len() > max;
                let ready = !self.kitchen.attachment.busy()
                    && (!self.kitchen.idea.trim().is_empty() || picture.is_some())
                    && !long;
                ui.horizontal_wrapped(|ui| {
                    #[cfg(windows)]
                    self.speech_button(ui, None);
                    let send = ui
                        .add_enabled(ready, Button::new("Put it on the table"))
                        .on_hover_text("Ctrl+Enter")
                        .clicked();
                    if ready && (send || enter) {
                        self.local.ask(
                            &self.kitchen.idea,
                            ideate::pantry::goal(&self.target()),
                            picture,
                        );
                        self.kitchen.last = Some((
                            std::mem::take(&mut self.kitchen.idea),
                            std::mem::take(&mut self.kitchen.attachment),
                        ));
                        self.kitchen.starters.shuffle();
                        if !on {
                            self.local.connect(ui.ctx());
                            self.save_look();
                        }
                    }
                    let waiting = self.local.waiting();
                    if long {
                        ui.label(format!("Shorten to {max} bytes."));
                    } else if waiting > 0 {
                        ui.weak(format!("{waiting} waiting"));
                    } else {
                        ui.weak("Drop text, Word, Excel, PDF, PNG or JPEG here.");
                    }
                });
                if let Some((_, error)) = &self.local.failure {
                    ui.label(error);
                    if self.kitchen.last.is_some()
                        && self.kitchen.idea.is_empty()
                        && self.kitchen.attachment.picture().is_none()
                        && !self.kitchen.attachment.busy()
                        && ui.button("Restore last draft").clicked()
                    {
                        (self.kitchen.idea, self.kitchen.attachment) =
                            self.kitchen.last.take().unwrap();
                    }
                }
            });
        });
    }

    #[cfg(feature = "local-ai")]
    pub(super) fn next_raw(&mut self) {
        let filter = self.personalized(self.target());
        self.kitchen.raw = self.local.pantry.as_ref().and_then(|pantry| {
            let busy = self.table().and_then(|t| t.card.as_ref()).map(|c| &c.id);
            self.session.upcoming(&filter, |c| {
                pantry.open_seat(c)
                    && busy != Some(&c.id)
                    && !pantry.wanted().iter().any(|w| w.id == c.id)
            })
        });
    }
    /// Yes puts a raw card in front of the line. No throws it out.
    #[cfg(feature = "local-ai")]
    pub(super) fn pick_raw(&mut self, yes: bool) {
        let (Some(card), Some(pantry)) = (self.kitchen.raw.take(), &mut self.local.pantry) else {
            return;
        };
        let result = if yes {
            pantry.want(card)
        } else {
            let liked = self.session.saved.iter().map(|c| c.id.as_str()).collect();
            pantry.pass(&card.id, &liked)
        };
        self.notice = result.err().unwrap_or_default();
        self.next_raw();
    }
    #[cfg(feature = "local-ai")]
    fn sort(&mut self, ui: &mut Ui) {
        let Some(card) = &self.kitchen.raw else {
            ui.label("No raw cards left with these filters.");
            if ui.button("Done").clicked() {
                self.kitchen.sorting = false;
            }
            return;
        };
        ui.weak("Worth cooking?");
        ui.label(headline(ui, &card.title, 32.));
        ui.label(RichText::new(&card.premise).size(16.));
        ui.label(card.spark());
        ui.add_space(8.);
        let mut answer = None;
        ui.horizontal(|ui| {
            ui.add_space(((ui.available_width() - 106.) / 2.).max(0.));
            if vote(ui, true) {
                answer = Some(true);
            }
            if vote(ui, false) {
                answer = Some(false);
            }
        });
        let count = self.local.pantry.as_ref().map_or(0, |p| p.wanted().len());
        ui.weak(format!("K cooks it next, D drops it. {count} in line."));
        if ui.button("Done").clicked() {
            self.kitchen.sorting = false;
        }
        if let Some(yes) = answer {
            self.pick_raw(yes);
        }
    }
}

#[cfg(feature = "local-ai")]
fn live_tick(ui: &Ui, still: bool) -> usize {
    if still || ui.ctx().options(|o| o.screen_reader) {
        0
    } else {
        ui.input(|i| i.time as usize) / 6
    }
}

#[cfg(feature = "local-ai")]
fn has_pitch(table: &local_panel::Table, seat: usize) -> bool {
    table.pitches[seat]["idea"]
        .as_str()
        .is_some_and(|s| !s.trim().is_empty())
}

#[cfg(feature = "local-ai")]
fn pinned(table: &local_panel::Table) -> Option<usize> {
    let id = table.pinned.as_deref()?;
    (0..table.pitches.as_array()?.len())
        .find(|&n| has_pitch(table, n) && ideate::team::chair(&table.team, n)[0] == id)
}

/// Both the stage and the live transcript follow the same person.
#[cfg(feature = "local-ai")]
fn voice(table: &local_panel::Table, tick: usize) -> Option<usize> {
    if let Some(n) = pinned(table) {
        return Some(n);
    }
    if let Some(turn) = table.verdict["discussion"]
        .as_array()
        .and_then(|v| v.last())
    {
        return turn["seat"].as_u64().map(|n| n as usize);
    }
    if table.verdict["why"].is_string() {
        return None;
    }
    let pitches = table.pitches.as_array()?;
    let speakers: Vec<_> = (0..pitches.len())
        .filter(|&n| has_pitch(table, n))
        .collect();
    (!speakers.is_empty()).then(|| speakers[tick % speakers.len()])
}

/// Show an actual result as soon as the worker reports one. True resumes live updates.
#[cfg(feature = "local-ai")]
fn live(ui: &mut Ui, table: &local_panel::Table, still: bool) -> bool {
    let lines = table.verdict["discussion"].as_array();
    let pin = pinned(table);
    let pitch = |ui: &mut Ui, n: usize| {
        let entry = &table.pitches[n];
        ui.strong(format!(
            "{} · {}",
            ideate::team::chair(&table.team, n)[1],
            entry["title"].as_str().unwrap_or_default()
        ));
        ui.label(entry["idea"].as_str().unwrap_or_default());
    };
    if let Some(n) = pin {
        pitch(ui, n);
        if let Some(turn) = lines.and_then(|v| {
            v.iter()
                .rev()
                .find(|line| line["seat"].as_u64() == Some(n as u64))
        }) {
            let comment = turn["comment"].as_str().unwrap_or_default();
            if turn["topic"].as_str().is_some_and(|s| !s.trim().is_empty()) {
                ui.weak(format!("{}   {comment}", idea_card::speaker(turn)));
            } else {
                ui.weak(comment);
            }
        }
        return ui.button("Resume live").clicked();
    } else if let Some(turn) = lines.and_then(|v| v.last()) {
        idea_card::discussion_line(ui, turn);
    } else if let Some(reason) = table.verdict["why"].as_str() {
        ui.label(reason);
    } else if let Some(n) = voice(table, live_tick(ui, still)) {
        pitch(ui, n);
    } else if let Some(facts) = table.study.as_array().filter(|v| !v.is_empty()) {
        let n = if still || ui.ctx().options(|o| o.screen_reader) {
            0
        } else {
            ui.input(|i| i.time as usize) / 8 % facts.len()
        };
        let fact = &facts[n];
        ui.strong(fact["concept"].as_str().unwrap_or_default());
        ui.label(fact["surprises"].as_str().unwrap_or_default());
    } else if !table.asked.is_empty() {
        ui.label(&table.asked);
    }
    false
}

/// The same view under a raw card while it is being worked on.
#[cfg(feature = "local-ai")]
pub(super) fn on_table(ui: &mut Ui, table: &local_panel::Table) {
    let winner = table.winner();
    for turn in table.verdict["discussion"].as_array().into_iter().flatten() {
        idea_card::discussion_line(ui, turn);
    }
    for row in table.study.as_array().into_iter().flatten() {
        let text = |key: &str| row[key].as_str().unwrap_or_default();
        ui.strong(text("concept"));
        ui.label(text("surprises"));
    }
    for (n, pitch) in table.pitches.as_array().into_iter().flatten().enumerate() {
        let text = |key: &str| pitch[key].as_str().unwrap_or_default();
        if text("idea").is_empty() {
            continue;
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.strong(text("title"));
            ui.weak(&ideate::team::chair(&table.team, n)[1]);
            if winner == Some(n) {
                tag(ui, "Picked");
            }
        });
        ui.label(text("idea"));
        if let Some(doubt) = table.verdict["doubts"][n]["doubt"].as_str() {
            ui.weak(format!("Doubt: {doubt}"));
        }
    }
    if let Some(why) = table.verdict["why"].as_str() {
        ui.separator();
        ui.label(why);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "local-ai")]
    #[test]
    fn speaker_follows_the_pitch_and_a_pin_follows_the_writer() {
        use serde_json::json;
        let mut t = local_panel::Table::default();
        assert_eq!(voice(&t, 0), None);
        t.team = json!([{"id":"a"},{"id":"b"},{"id":"c"},{"id":"d"},{"id":"e"}]);
        t.pitches = json!([{"idea":"First"},null,null,null,{"idea":"Last"}]);
        assert_eq!(voice(&t, 0), Some(0));
        assert_eq!(voice(&t, 1), Some(4));
        t.verdict = json!({"why":"works","discussion":[{"seat":0,"comment":"One doubt"}]});
        assert_eq!(voice(&t, 1), Some(0));
        t.pinned = Some("e".into());
        assert_eq!(voice(&t, 0), Some(4));
        t.team = json!([{"id":"a"},{"id":"e"},{"id":"b"},{"id":"c"}]);
        t.pitches = json!([null,{"idea":"Last"},null,null]);
        assert_eq!(voice(&t, 0), Some(1));
        t.pitches = serde_json::Value::Null;
        assert_eq!(voice(&t, 0), Some(0));
        t.verdict = json!({"why":"works"});
        assert_eq!(voice(&t, 0), None);
    }

    #[test]
    fn everybody_has_something_to_do_at_every_stage() {
        for (stage, lull) in [
            (None, Lull::Break),
            (None, Lull::Loading),
            (None, Lull::Waiting),
            (Some("Reading up on each concept"), Lull::Break),
            (Some("Four people are pitching"), Lull::Break),
            (Some("Arguing over which one to keep"), Lull::Break),
        ] {
            for seconds in (0..60).step_by(6) {
                let seats: Vec<_> = (0..4)
                    .map(|n| pose(stage, lull, n, None, seconds))
                    .collect();
                assert!((1..4).all(|n| seats[n] != seats[0]), "{seats:?}");
            }
        }
        let proud = pose(Some("Writing up the winner"), Lull::Break, 2, Some(2), 24);
        assert_eq!(proud, Pose::Proud);
        assert_eq!(pose(None, Lull::Off, 0, None, 0), Pose::Idle);
    }
}
