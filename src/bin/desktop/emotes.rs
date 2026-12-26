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
    Groove,
    Runway,
    Rally,
    Hype,
    Fine,
    Drop,
}
use Beat::*;
pub(super) const EXTRA: [(Beat, &str); 15] = [
    (Blink, "Double take"),
    (Math, "Doing the math"),
    (Notes, "Taking notes"),
    (Love, "Love it"),
    (Encore, "Encore"),
    (Wake, "Who woke me?"),
    (Blocked, "Path blocked"),
    (Buffer, "Buffering"),
    (Crash, "Out of tokens"),
    (Groove, "Bass bounce"),
    (Runway, "Strike a pose"),
    (Rally, "Speak up"),
    (Hype, "Going vertical"),
    (Fine, "Totally fine"),
    (Drop, "Mic drop"),
];
pub(super) fn likes(id: &str, interests: &str, text: &str) -> bool {
    let words = match id {
        _ if !interests.is_empty() => interests,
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
const LENGTH: u64 = 2000;

impl Beat {
    // Each entry gives the cut time, pose, first column and milliseconds per column.
    // Start the next gesture on its own clock. In particular, let a hand reach the
    // forehead and let the cup reach the lips before holding those poses.
    fn steps(self) -> &'static [(u64, Pose, usize, u64)] {
        match self {
            Blink => &[
                (150, Idle, 0, 150),
                (250, Idle, 9, 100),
                (400, SideEye, 3, 100),
                (500, Idle, 9, 100),
                (1350, SideEye, 3, 100),
                (LENGTH, Shrug, 3, 100),
            ],
            Math => &[
                (1050, Thinking, 0, 100),
                (1250, Idle, 9, 200),
                (LENGTH, Eureka, 0, 75),
            ],
            Notes => &[
                (350, Thinking, 0, 100),
                (1700, Focus, 0, 75),
                (LENGTH, Proud, 0, 100),
            ],
            Love => &[
                (500, Hopeful, 0, 150),
                (1500, Keep, 0, 100),
                (LENGTH, Proud, 0, 100),
            ],
            Encore => &[
                (400, Wave, 0, 50),
                (1400, Dance, 0, 50),
                (LENGTH, Keep, 0, 60),
            ],
            Wake => &[
                (450, Nap, 6, 150),
                (950, Oops, 0, 100),
                (1100, Idle, 9, 150),
                (LENGTH, Wave, 0, 100),
            ],
            Blocked => &[
                (450, Pitch, 0, 100),
                (1100, Shrug, 0, 75),
                (LENGTH, Facepalm, 1, 100),
            ],
            Buffer => &[
                (650, Idle, 0, 650),
                (1500, Bored, 0, 100),
                (LENGTH, Eureka, 0, 50),
            ],
            Crash => &[
                (600, Focus, 0, 75),
                (1100, Nervous, 0, 100),
                (LENGTH, Facepalm, 2, 75),
            ],
            // Alternate arms on the quarter notes, cut the sound, hit the last beat.
            Groove => &[
                (1000, Dance, 0, 50),
                (1500, Hopeful, 0, 100),
                (LENGTH, Dance, 0, 50),
            ],
            Runway => &[
                (500, Wave, 0, 75),
                (950, SideEye, 3, 150),
                (LENGTH, Proud, 0, 100),
            ],
            Rally => &[
                (400, Thinking, 0, 100),
                (1250, Pitch, 0, 100),
                (LENGTH, Wave, 0, 100),
            ],
            Hype => &[
                (500, Hopeful, 0, 100),
                (1250, Eureka, 0, 75),
                (LENGTH, Shiny, 0, 75),
            ],
            Fine => &[(450, Nervous, 0, 75), (LENGTH, Coffee, 0, 80)],
            Drop => &[
                (500, Pitch, 0, 100),
                (800, Wave, 1, 100),
                (1200, SideEye, 3, 100),
                (LENGTH, Proud, 0, 100),
            ],
        }
    }

    fn frame(self, t: u64) -> (usize, usize, u64) {
        let mut start = 0;
        for &(end, pose, col, speed) in self.steps() {
            if t < end {
                let local = t - start;
                let wait = (50 - t % 50).min(speed - local % speed).min(end - t);
                return (pose as usize, col + (local / speed) as usize, wait);
            }
            start = end;
        }
        (Idle as usize, 0, 0)
    }

    pub(super) fn paint(
        self,
        ui: &Ui,
        rect: egui::Rect,
        time: u64,
        reduced: bool,
    ) -> (usize, usize, u64) {
        // A still should show the payoff, including the prop, without a repaint loop.
        let t = if reduced {
            match self {
                Blink => 850,
                Wake => 650,
                Fine => 1250,
                _ => 1650,
            }
        } else {
            time % LENGTH
        };
        self.accent(t, |x, y, w, h, color| {
            let at = |x, y| rect.left_top() + rect.size() * vec2(x as f32 / 96., y as f32 / 76.);
            ui.painter().rect_filled(
                egui::Rect::from_min_max(at(x, y), at(x + w, y + h)),
                0,
                rgb(color),
            );
        });
        let (row, col, wait) = self.frame(t);
        (row, col, if reduced { 0 } else { wait })
    }

    // Draw on the 96 x 76 sprite grid. Leave the middle for the writer and
    // keep clear of the cues already drawn in the upper right of the sheets.
    fn accent(self, t: u64, block: impl Fn(i32, i32, i32, i32, u32)) {
        let ink = 0x252237;
        let white = 0xfff9e9;
        let gold = 0xffbd42;
        let red = 0xe34f46;
        let teal = 0x36cdb4;
        let pink = 0xf55289;
        let tick = (t / 50) as i32;
        let flash = |x, y, r| {
            block(x - r, y, 2 * r + 1, 1, gold);
            block(x, y - r, 1, 2 * r + 1, gold);
            block(x - 1, y - 1, 3, 3, white);
        };
        match self {
            Blink | Wake => {
                let start = if self == Wake { 9 } else { 5 };
                if tick < start {
                    return;
                }
                let up = [0, 3, 5, 4, 3][(tick - start).min(4) as usize];
                for x in [8, 15] {
                    block(x, 13 - up, 5, 9, ink);
                    block(x + 1, 14 - up, 3, 7, gold);
                    block(x + 1, 14 - up, 1, 3, white);
                    block(x, 23 - up, 5, 4, ink);
                    block(x + 1, 24 - up, 3, 2, gold);
                }
            }
            Math => {
                // Two dice add up to a third. Stop rolling just before the leap.
                let die = |x, y, value| {
                    block(x, y, 9, 9, ink);
                    block(x + 1, y + 1, 7, 7, white);
                    for (dx, dy, least) in [(2, 2, 2), (6, 6, 2), (6, 2, 4), (2, 6, 4)] {
                        if value >= least {
                            block(x + dx, y + dy, 1, 1, ink);
                        }
                    }
                    if value % 2 == 1 {
                        block(x + 4, y + 4, 1, 1, ink);
                    }
                };
                let roll = tick.min(18) / 2;
                let bob = [0, 1, 2, 1][(tick / 3 % 4) as usize];
                die(5, 5 + bob, 2 + roll % 3);
                block(7, 18, 5, 1, teal);
                block(9, 16, 1, 5, teal);
                die(5, 23 - bob, 1 + (roll + 2) % 3);
                if tick >= 25 {
                    for y in [33, 36] {
                        block(6, y, 7, 1, teal);
                    }
                    die(5, 39, 5);
                }
            }
            Notes => {
                block(4, 9, 15, 18, ink);
                block(5, 10, 13, 16, 0xffeda9);
                block(5, 24, 13, 2, gold);
                for x in [7, 11, 15] {
                    block(x, 8, 2, 4, ink);
                }
                for line in 0..3 {
                    let progress = (tick - 7 - 9 * line).clamp(0, 9);
                    let y = 14 + line * 4;
                    if progress > 0 {
                        block(7, y, progress, 1, ink);
                    }
                    if (1..9).contains(&progress) {
                        for i in 0..6 {
                            block(7 + progress + i, y - i - 1, 2, 2, gold);
                        }
                        block(7 + progress, y, 2, 1, ink);
                        block(13 + progress, y - 7, 3, 3, pink);
                    }
                }
                if tick >= 34 {
                    flash(18, 23, 3);
                }
            }
            Love => {
                let y = 26
                    - tick / 2
                    - if matches!(tick, 10..=13 | 19..=22) {
                        3
                    } else {
                        0
                    };
                for x in [6, 13] {
                    block(x, y, 5, 3, ink);
                    block(x + 1, y + 1, 3, 2, pink);
                }
                for n in 0..7 {
                    block(5 + n, y + 2 + n, 14 - 2 * n, 2, ink);
                    if n < 6 {
                        block(6 + n, y + 2 + n, 12 - 2 * n, 1, pink);
                    }
                }
                block(7, y + 2, 3, 1, white);
                if tick >= 30 {
                    flash(19, y, 3);
                }
            }
            Encore => {
                for n in 0..14 {
                    let age = (tick + 7 * n) % 24;
                    let x = (if n % 2 == 0 { 3 } else { 76 }) + (n * 5 + age / 3) % 15;
                    let width = if age % 6 < 3 { 1 } else { 3 };
                    block(x, 2 + age * 3, width, 3, [gold, teal, pink][n as usize % 3]);
                }
            }
            Buffer => {
                if tick < 30 {
                    for n in 0..3 {
                        let up = [0, 3, 5, 3, 0, 0, 0, 0, 0][((tick + 9 - 3 * n) % 9) as usize];
                        block(4 + n * 6, 15 - up, 5, 5, ink);
                        block(5 + n * 6, 16 - up, 3, 3, 0xad85fa);
                    }
                } else {
                    for i in 0_i32..11 {
                        block(6 + i, 19 - (i - 3).abs(), 2, 3, teal);
                    }
                }
            }
            Crash => {
                block(4, 10, 15, 9, ink);
                block(19, 12, 2, 5, ink);
                block(5, 11, 13, 7, white);
                for n in 0..3 {
                    if tick < 22 - 7 * n {
                        block(6 + 4 * n, 12, 3, 5, if tick < 15 { teal } else { red });
                    }
                }
                if tick >= 22 {
                    for n in 0..7 {
                        block(8 + n, 11 + n, 2, 1, red);
                        block(8 + n, 17 - n, 2, 1, red);
                    }
                }
            }
            Blocked => {
                let y = 6 + [0, 1, 3, 6, 10, 8, 9, 10][tick.min(7) as usize];
                for x in [6, 17] {
                    block(x, y, 3, 14, ink);
                    block(x + 1, y, 1, 12, 0x8994a7);
                }
                block(4, y + 2, 18, 7, ink);
                for i in 0..5 {
                    block(5, y + 3 + i, 16, 1, white);
                    for x in [9, 17] {
                        block(x - i, y + 3 + i, 4, 1, red);
                    }
                }
            }

            Groove => {
                // The meters fall silent for a count, then peak with the dancer.
                let hit = [5, 4, 3, 2, 1][(tick % 5) as usize];
                for side in [0, 1] {
                    for band in 0..4 {
                        let x = 3 + band * 4;
                        let x = if side == 0 { x } else { 93 - x };
                        let bars = if (20..30).contains(&tick) {
                            1
                        } else {
                            (hit + [0, 2, 1, -1][band as usize]).max(1)
                        };
                        for n in 0..bars {
                            let color = match n {
                                0..4 => teal,
                                4 => gold,
                                _ => pink,
                            };
                            block(x, 59 - 3 * n, 3, 2, color);
                        }
                    }
                }
            }
            Runway => {
                // The photographers take turns, leaving space to hold the pose.
                for (i, (x, y)) in [(7, 15), (80, 34), (6, 45)].into_iter().enumerate() {
                    let age = tick - [3, 14, 27][i];
                    if (0..10).contains(&age) {
                        block(x, y, 10, 7, ink);
                        block(x + 2, y - 2, 5, 2, ink);
                        block(x + 3, y + 1, 5, 5, 0x8994a7);
                        block(x + 4, y + 2, 3, 3, ink);
                        if (3..8).contains(&age) {
                            flash(x + 4, y - 3, [2, 5, 4, 2, 1][(age - 3) as usize]);
                        }
                    }
                }
            }
            Rally => {
                block(73, 22, 7, 7, ink);
                block(75, 29, 3, 5, ink);
                for n in 0..5 {
                    block(78 + n, 22 - n, 1, 7 + 2 * n, teal);
                }
                block(83, 18, 2, 15, ink);
                if tick >= 8 {
                    let r = (tick - 8) % 7;
                    for dir in -1..=1 {
                        block(86 + r, 24 + dir * (4 + r), 3, 2, gold);
                    }
                }
            }
            Hype => {
                block(4, 10, 1, 22, ink);
                block(4, 32, 18, 1, ink);
                for i in 0..4 {
                    let h = (tick - i * 4).clamp(0, 4 + i * 4);
                    if h > 0 {
                        block(6 + i * 4, 32 - h, 3, h, teal);
                        block(6 + i * 4, 32 - h, 3, 1, white);
                    }
                }
                if tick >= 25 {
                    let y = 9 - ((tick - 25) / 2).min(5);
                    block(18, y, 3, 7, gold);
                    for n in 0..4 {
                        block(19 - n, y + n, 1 + 2 * n, 1, gold);
                    }
                }
            }
            Fine => {
                // The flames spread while the writer quietly takes a sip.
                for x in [4, 74] {
                    for n in 0..6 {
                        let h = (tick - 2 * n).clamp(0, 8 + (tick / 2 + 7 * n) % 9);
                        if h > 0 {
                            block(x + 3 * n, 66 - h, 3, h, red);
                            block(x + 3 * n, 66 - (h + 1) / 2, 3, (h + 1) / 2, gold);
                            block(x + 3 * n + 1, 64 - h, 1, 3, red);
                        }
                    }
                    let rise = tick % 11;
                    block(x + rise, 48 - rise, 2, 2, gold);
                }
            }
            Drop => {
                let (x, y) = microphone(tick);
                // Raise it to the hand, let go, turn sideways at impact.
                if tick < 24 {
                    block(x - 1, y + 2, 4, 10, ink);
                    block(x, y + 4, 1, 6, 0x758098);
                    block(x - 1, y + 6, 4, 1, red);
                } else {
                    block(x - 12, y - 1, 10, 4, ink);
                    block(x - 10, y, 6, 1, 0x758098);
                    block(x - 7, y - 1, 1, 4, red);
                    if tick < 29 {
                        let distance = tick - 24;
                        for side in [-1, 1] {
                            block(x + side * (5 + distance), 58 - distance, 2, 2, gold);
                        }
                    }
                }
                block(x - 3, y - 2, 7, 6, ink);
                block(x - 2, y - 3, 5, 8, ink);
                block(x - 2, y - 2, 5, 6, 0x9eaec5);
                block(x - 2, y, 5, 1, ink);
                block(x - 1, y - 2, 3, 1, white);
            }
        }
    }
}

// Position of the grille at 50 ms intervals. Keep the handle in the palm
// through the windup, accelerate down, then bounce twice before settling.
fn microphone(tick: i32) -> (i32, i32) {
    match tick {
        0..10 => (74, 37 - tick / 2),
        10..16 => (74, 27 - (tick - 10) / 2),
        16..24 => {
            let fall = tick - 16;
            (74 + fall, 25 + fall * fall / 2)
        }
        _ => {
            let age = (tick - 24).min(10);
            let bounce = [0, 4, 6, 7, 6, 4, 0, 2, 2, 1, 0][age as usize];
            (82 + age / 3, 61 - bounce)
        }
    }
}

// Keep a personal first reaction. Subsequent clicks visit every other one
// exactly once before returning to the first.
fn click(id: &str, count: usize) -> Beat {
    let first = match id {
        "echo" => Groove,
        "hem" => Runway,
        "slop" => Hype,
        "hush" => Rally,
        "riff" => Encore,
        "foil" => Blink,
        "sterling" | "morse" => Math,
        "flint" => Blocked,
        _ => Love,
    };
    let offset = EXTRA.iter().position(|&(beat, _)| beat == first).unwrap();
    EXTRA[(offset + count) % EXTRA.len()].0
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
    rect: egui::Rect,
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
            let beat = click(id, state.count);
            state.count = (state.count + 1) % EXTRA.len();
            beat
        });
    }
    if start.is_some() {
        state.playing = start;
        state.start = now;
    }
    ui.data_mut(|d| d.insert_temp(key, state));
    let t = ((now - state.start) * 1000.) as u64;
    if let Some(beat) = state.playing.filter(|_| t < LENGTH) {
        if reduced {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(LENGTH - t));
        }
        return beat.paint(ui, rect, t, reduced);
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
            assert_ne!(
                play(
                    &response,
                    response.rect,
                    "glitch",
                    Some(cue),
                    idle,
                    false,
                    ui
                ),
                idle
            );
            assert_eq!(
                play(
                    &response,
                    response.rect,
                    "glitch",
                    Some(cue),
                    idle,
                    true,
                    ui
                )
                .2,
                0
            );
        }
    });
    out.textures_delta.clear();
    assert!(likes("custom", "astronomy stargazing", "Stargazing!"));
    assert!(likes("echo", "", "An EDM rave!"));
    assert!(!likes("echo", "", "traverse"));
    assert!(likes("bea", "", "working together"));
    assert!(!likes("bea", "", "steam"));
}

#[test]
fn every_beat_has_exact_cuts_and_bounded_sprites() {
    for (beat, _) in EXTRA {
        let mut start = 0;
        for &(end, pose, col, _) in beat.steps() {
            assert!(start < end);
            assert_eq!(beat.frame(start).0, pose as usize);
            assert_eq!(beat.frame(start).1, col);
            for t in start..end {
                let (r, c, wait) = beat.frame(t);
                assert!(r < 21 && c < 20 && wait > 0, "{beat:?} at {t}");
                assert!(t + wait <= end, "{beat:?} skipped a cut at {end}");
            }
            start = end;
        }
        assert_eq!(start, LENGTH);
        assert_eq!(beat.frame(LENGTH), (Idle as usize, 0, 0));
        for t in (0..LENGTH).step_by(50) {
            beat.accent(t, |x, y, w, h, _| {
                assert!(x >= 0 && w > 0 && x + w <= 96, "{beat:?} at {t}");
                assert!(y >= 0 && h > 0 && y + h <= 76, "{beat:?} at {t}");
            });
        }
    }
}

#[test]
fn click_tour_starts_in_character_and_visits_each_reaction_once() {
    assert_eq!(click("echo", 0), Groove);
    assert_eq!(click("riff", 0), Encore);
    for id in [
        "echo", "hem", "slop", "hush", "riff", "foil", "sterling", "morse", "flint", "custom",
    ] {
        let tour: Vec<_> = (0..EXTRA.len()).map(|n| click(id, n)).collect();
        for (beat, _) in EXTRA {
            assert!(tour.contains(&beat));
        }
        assert_eq!(click(id, EXTRA.len()), tour[0]);
    }
}

#[test]
fn the_mic_hits_the_floor_on_the_winners_nod_and_settles() {
    assert_eq!(Drop.frame(1199).0, SideEye as usize);
    assert_eq!(Drop.frame(1200).0, Proud as usize);
    let floor = microphone(24).1;
    assert!(microphone(23).1 < floor);
    assert!(microphone(27).1 < microphone(31).1);
    assert_eq!(microphone(30).1, floor);
    assert_eq!(microphone(34), microphone(39));
}
