//! Short pieces of acting built from the same sheet as every writer.
use super::{Pose, Ui, egui, rgb, vec2};
use Pose::*;
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Beat {
    Blink,
    Math,
    Notes,
    Love,
    Encore,
    Wake,
    Blocked,
    Buffer,
    Crash,
}
use Beat::*;
pub(super) const EXTRA: [(Beat, &str); 9] = [
    (Blink, "Double take"),
    (Math, "Doing the math"),
    (Notes, "Taking notes"),
    (Love, "Love it"),
    (Encore, "Encore"),
    (Wake, "Who woke me?"),
    (Blocked, "Path blocked"),
    (Buffer, "Buffering"),
    (Crash, "Out of tokens"),
];
pub(super) fn likes(id: &str, text: &str) -> bool {
    let words = match id {
        "glitch" => "robot robots code gadget hack bug bugs hardware firmware tech",
        "sterling" => "market shop sales service business customers money startup",
        "morse" => "archive retro files puzzle strategy library history books",
        "riff" => "art sketch design paint color drawing theater",
        "bea" => "hive bees team teamwork together cooperative community shared volunteers",
        "combo" => "speed racing arcade speedrun timing combo",
        "amina" => "delivery logistics travel schedule shifts transit",
        "fathom" => "maps map patterns navigation explore ocean",
        "moxie" => "magic trick mystery illusion surprise",
        "scraps" => "reuse repair recycle waste recycling leftovers",
        "echo" => "music edm rave raves audio techno beat bass dj rhythm dance drums",
        "quill" => "dam river build engineering construction flood",
        "flint" => "stone tools fire instinct simple caveman",
        "slop" => "ai chatbot viral automation slop blockchain",
        "foil" => "aliens surveillance conspiracy secret theories ufo",
        "hush" => "privacy private offline security encryption local anonymous",
        "hem" => "fashion clothes shoes runway outfit style couture fabric",
        _ => return false,
    };
    text.split(|c: char| !c.is_alphanumeric()).any(|word| {
        words
            .split_whitespace()
            .any(|key| word.eq_ignore_ascii_case(key))
    }) || (id == "bea" && text.to_ascii_lowercase().contains("co-op"))
}
impl Beat {
    fn frame(self, t: u64) -> (usize, usize, u64) {
        let pose = match self {
            Blink if t < 600 => {
                return (
                    Idle as usize,
                    if matches!(t,100..=210|390..=510) {
                        9
                    } else {
                        0
                    },
                    45,
                );
            }
            Blink => SideEye,
            Math => {
                if t < 1400 {
                    Thinking
                } else {
                    Eureka
                }
            }
            Notes => {
                if t < 400 {
                    Thinking
                } else {
                    Focus
                }
            }
            Love => {
                if t < 400 {
                    Hopeful
                } else {
                    Keep
                }
            }
            Encore => {
                if t < 330 {
                    Wave
                } else {
                    Dance
                }
            }
            Wake => match t {
                0..350 => Nap,
                350..950 => Oops,
                _ => Wave,
            },
            Blocked => match t {
                0..500 => Pitch,
                500..1150 => Shrug,
                _ => Facepalm,
            },
            Buffer => {
                if t < 1400 {
                    Idle
                } else {
                    Eureka
                }
            }
            Crash => {
                if t < 800 {
                    Nervous
                } else {
                    Facepalm
                }
            }
        };
        (pose as usize, (t / 90 % 20) as usize, 60)
    }
    fn accent(self, ui: &Ui, rect: egui::Rect, t: u64) {
        let pixel = rect.width() / 96.;
        let point = rect.left_top() + vec2(70., 13. - (t as f32 / 300.).floor()) * pixel;
        let block = |x: i32, y: i32, w: i32, h: i32, c| {
            ui.painter().rect_filled(
                egui::Rect::from_min_size(
                    point + vec2(x as f32, y as f32) * pixel,
                    vec2(w as f32, h as f32) * pixel,
                ),
                0,
                rgb(c),
            );
        };
        let phase = (t / 150) as i32;
        let ink = 0x25263d;
        match self {
            Love => {
                for (y, (x, w)) in [
                    (1, 3),
                    (0, 5),
                    (0, 9),
                    (0, 9),
                    (1, 7),
                    (2, 5),
                    (3, 3),
                    (4, 1),
                ]
                .into_iter()
                .enumerate()
                {
                    block(x, y as i32, w, 1, 0xea3768);
                    if y < 2 {
                        block(5, y as i32, 4 - x, 1, 0xea3768);
                    }
                }
            }
            Math => {
                for n in 0..3 {
                    let y = (phase + n) % 3 + n * 4;
                    block(n * 6, y, 5, 1, 0x15aa90);
                    if n == 0 {
                        block(2, y - 2, 1, 5, 0x15aa90);
                    }
                    if n == 2 {
                        block(12, y + 2, 5, 1, 0x15aa90);
                    }
                }
            }
            Notes => {
                block(0, 0, 11, 13, ink);
                block(1, 1, 9, 11, 0xffeda9);
                for n in 0..3 {
                    block(2, 3 + n * 3, if n == 2 { phase % 7 + 1 } else { 7 }, 1, ink);
                }
            }
            Buffer => {
                for n in 0..3 {
                    block(n * 5, if n == phase % 3 { 0 } else { 3 }, 3, 3, 0x9e79ed);
                }
            }
            Blocked | Crash => {
                block(0, 0, 11, 11, 0xd83b43);
                for n in 2..9 {
                    block(n, n, 1, 1, 0xffffff);
                    block(10 - n, n, 1, 1, 0xffffff);
                }
            }
            Encore => {
                for n in 0..9 {
                    block(
                        (n * 19) % 31 - 17,
                        (n * 7 + phase * 2) % 22 - 7,
                        2,
                        3,
                        [0xfeab39, 0x39ced5, 0xf55289][n as usize % 3],
                    );
                }
            }
            Wake | Blink => {
                block(1, 0, 3, 7, 0xe49720);
                block(1, 9, 3, 2, 0xe49720);
            }
        }
    }
}
#[derive(Clone, Copy, Default)]
struct Acting {
    cue: Option<Beat>,
    playing: Option<Beat>,
    start: f64,
    count: usize,
}
pub(super) fn play(
    response: &egui::Response,
    id: &str,
    cue: Option<Beat>,
    base: (usize, usize, u64),
    reduced: bool,
    ui: &Ui,
) -> (usize, usize, u64) {
    let key = response.id.with(id);
    let now = ui.input(|i| i.time);
    let mut state = ui
        .data_mut(|d| d.get_temp::<Acting>(key))
        .unwrap_or_default();
    let mut start = cue.filter(|_| cue != state.cue);
    state.cue = cue;
    if response.clicked() {
        start = Some(if base.0 == Nap as usize {
            Wake
        } else {
            let first = match id {
                "echo" | "riff" | "hem" => Encore,
                "slop" => Buffer,
                "hush" | "foil" => Blink,
                "sterling" | "morse" => Math,
                "flint" => Blocked,
                _ => Love,
            };
            [first, Wake, Encore, Crash][state.count % 4]
        });
        state.count += 1;
    }
    if start.is_some() {
        state.playing = start;
        state.start = now;
    }
    ui.data_mut(|d| d.insert_temp(key, state));
    let t = ((now - state.start) * 1000.) as u64;
    if let Some(beat) = state.playing.filter(|_| t < 2000) {
        if reduced {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(2000 - t));
            let (r, c, _) = beat.frame(1100);
            return (r, c, 0);
        }
        beat.accent(ui, response.rect, t);
        return beat.frame(t);
    }
    base
}
#[test]
fn interests_match_whole_words_and_all_frames_fit() {
    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(Default::default(), |ui| {
        for (cue, _) in EXTRA {
            let (_, response) = ui.allocate_exact_size(vec2(96., 76.), egui::Sense::click());
            let idle = (0, 0, 800);
            assert_ne!(play(&response, "glitch", Some(cue), idle, false, ui), idle);
            assert_eq!(play(&response, "glitch", Some(cue), idle, true, ui).2, 0);
        }
    });
    out.textures_delta.clear();
    assert!(likes("echo", "An EDM rave!"));
    assert!(!likes("echo", "traverse"));
    assert!(likes("bea", "working together"));
    assert!(!likes("bea", "steam"));
    for (beat, _) in EXTRA {
        for t in (0..2000).step_by(32) {
            let (r, c, w) = beat.frame(t);
            assert!(r < 21 && c < 20 && w > 0);
        }
    }
}
