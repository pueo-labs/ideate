//! Roll controls share the receipt's deterministic die, never the animation clock.
use super::{Stroke, Ui, egui, vec2};

pub(super) fn show(ui: &mut Ui, wide: &mut bool, value: usize, progress: f32) {
    let size = ui.available_size();
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let name = if *wide { "d20" } else { "d6" };
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Button,
            true,
            format!("{name}. Change die for the next idea"),
        )
    });
    let hover = response.hovered();
    if response.clicked() {
        *wide = !*wide;
    }
    response.on_hover_text("Change the next roll. D6 adds fewer twists. D20 takes bigger swings.");
    let edge = ui.visuals().text_color();
    let paper = ui.visuals().panel_fill;
    let paint = ui.painter();
    let active = progress < 1.;
    let bounce = (progress * std::f32::consts::TAU).sin().abs() * (1. - progress);
    let center = rect.center() - vec2(0., 7. + bounce * 10.);
    let spin = egui::emath::Rot2::from_angle(if active {
        progress * std::f32::consts::TAU
    } else {
        0.
    });
    let p = |x, y| center + spin * vec2(x, y);
    let roll = if active {
        1 + ((progress * 16.) as usize + value) % if name == "d6" { 6 } else { 20 }
    } else {
        value
    };
    let fill = if hover {
        edge.lerp_to_gamma(paper, 0.2)
    } else {
        edge
    };
    if name == "d6" {
        let corners = [
            (-14., -17.),
            (14., -17.),
            (17., -14.),
            (17., 14.),
            (14., 17.),
            (-14., 17.),
            (-17., 14.),
            (-17., -14.),
        ];
        paint.add(egui::Shape::convex_polygon(
            corners.map(|(x, y)| p(x, y)).to_vec(),
            fill,
            Stroke::NONE,
        ));
        for sign in [-9., 9.] {
            if roll > 1 {
                paint.circle_filled(p(sign, sign), 2.6, paper);
            }
            if roll > 3 {
                paint.circle_filled(p(sign, -sign), 2.6, paper);
            }
            if roll == 6 {
                paint.circle_filled(p(sign, 0.), 2.6, paper);
            }
        }
        if roll % 2 == 1 {
            paint.circle_filled(center, 2.6, paper);
        }
    } else {
        let corners = [
            (0., -20.),
            (18., -10.),
            (18., 10.),
            (0., 20.),
            (-18., 10.),
            (-18., -10.),
        ];
        paint.add(egui::Shape::convex_polygon(
            corners.map(|(x, y)| p(x, y)).to_vec(),
            fill,
            Stroke::NONE,
        ));
        let line = Stroke::new(1., paper.gamma_multiply(0.65));
        paint.add(egui::Shape::closed_line(
            vec![p(-15., -9.), p(15., -9.), p(0., 17.)],
            line,
        ));
        paint.text(
            center,
            egui::Align2::CENTER_CENTER,
            roll,
            egui::FontId::monospace(12.),
            paper,
        );
    }
    paint.text(
        rect.center_bottom() - vec2(0., 7.),
        egui::Align2::CENTER_CENTER,
        name,
        egui::FontId::monospace(12.),
        edge,
    );
}
