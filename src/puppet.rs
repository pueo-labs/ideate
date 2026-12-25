//! Turns one small drawing into every reaction. Whoever draws a character draws it once, standing
//! still and without arms. Everything that moves is worked out here.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const WIDE: usize = 96;
pub const TALL: usize = 76;
/// Frames in a reaction.
pub const FRAMES: usize = 20;
/// The first row below the feet.
const GROUND: i32 = 65;
const MAX: [usize; 2] = [60, 62];
/// Letters with a job. Any other letter is only a color.
const EYES: [char; 3] = ['e', 'g', 'w'];

/// One picture as rows of letters, and what the letters mean.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Art {
    /// How many rows belong to the head.
    pub neck: usize,
    /// The columns where the arms start. Only needed when a tail or a cape is in the way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arms: Option<[usize; 2]>,
    /// Rows hold the left half only. The right half is its reflection.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mirror: bool,
    pub colors: BTreeMap<char, String>,
    pub rows: Vec<String>,
}

type Pixel = [u8; 4];
/// A picture, row by row, with transparency.
#[derive(Clone, PartialEq)]
pub struct Frame(pub Vec<Pixel>);

fn color(hex: &str) -> Option<Pixel> {
    let hex = hex.strip_prefix('#').filter(|h| h.len() == 6)?;
    let part = |n: usize| u8::from_str_radix(hex.get(n..n + 2)?, 16).ok();
    Some([part(0)?, part(2)?, part(4)?, 255])
}

impl Art {
    /// Everything that is wrong with a drawing, so it can be fixed in one go.
    pub fn problems(&self) -> Vec<String> {
        let mut bad = vec![];
        let wide = self.rows.iter().map(|r| r.chars().count()).max();
        let wide = wide.unwrap_or(0) * if self.mirror { 2 } else { 1 };
        if !(16..=MAX[0]).contains(&wide) || !(24..=MAX[1]).contains(&self.rows.len()) {
            bad.push(format!(
                "The drawing is {wide} by {}. Make it 16 to {} wide and 24 to {} tall.",
                self.rows.len(),
                MAX[0],
                MAX[1]
            ));
        }
        if self.neck < 8 || self.neck + 6 > self.rows.len() {
            bad.push(
                "neck counts the rows of the head. Leave at least 6 rows for the body.".into(),
            );
        }
        if self.arms.is_some_and(|[a, b]| a >= b || b >= wide) {
            bad.push("arms needs the left and the right column inside the drawing.".into());
        }
        if self.colors.len() > 60 {
            bad.push("Use at most 60 colors.".into());
        }
        for (letter, hex) in &self.colors {
            if *letter == '.' || !letter.is_ascii_graphic() || color(hex).is_none() {
                bad.push(format!(
                    "Color {letter:?} needs a value such as \"#e3b34c\"."
                ));
            }
        }
        let mut unknown: Vec<char> = self.rows.iter().flat_map(|r| r.chars()).collect();
        unknown.sort_unstable();
        unknown.dedup();
        unknown.retain(|c| *c != '.' && !self.colors.contains_key(c));
        if !unknown.is_empty() {
            let list: String = unknown.iter().collect();
            bad.push(format!("These letters have no color: {list}"));
        }
        for (letter, what) in [('o', "outline"), ('l', "closed eyelids")] {
            if !self.colors.contains_key(&letter) {
                bad.push(format!("Add a color for {letter}, the {what}."));
            }
        }
        for (letter, what) in [('e', "pupils"), ('m', "mouth")] {
            if !self.rows.iter().take(self.neck).any(|r| r.contains(letter)) {
                bad.push(format!(
                    "Draw the {what} in the head with the letter {letter}."
                ));
            }
        }
        if !self.rows.last().is_some_and(|r| r.contains(|c| c != '.')) {
            bad.push("The last row is empty. The feet belong there.".into());
        }
        bad
    }
}

/// The face, taken apart once.
pub struct Puppet {
    cells: Vec<Vec<char>>,
    colors: BTreeMap<char, Pixel>,
    neck: i32,
    left: i32,
    top: i32,
    /// Left, top, right and bottom of each eye, all included.
    eyes: Vec<[i32; 4]>,
    /// The middle of the mouth and how far it reaches.
    mouth: [i32; 4],
    shoulders: [i32; 2],
}

#[derive(Clone, Copy, PartialEq)]
enum Lids {
    Open,
    Half,
    Shut,
    Happy,
}
#[derive(Clone, Copy, PartialEq)]
enum Mouth {
    Rest,
    Open,
    Flat,
}
/// Where a hand is. Straight down, or a spot measured from the middle of the face or the shoulder.
#[derive(Clone, Copy)]
enum Hand {
    Rest,
    Face(i32, i32),
    Out(i32, i32),
}

// Hand shapes face right. The arm on the left uses their reflection.
const FIST: &[&str] = &[
    "..ooooo..",
    ".ohhhsso.",
    "ohhhsssso",
    "ossssssso",
    "osssssddo",
    ".odddddo.",
    "..ooooo..",
];
const PALM: &[&str] = &[
    ".....oo....",
    "..o.ohho.o.",
    ".ohoohsohso",
    ".ohsohsohso",
    "..ohshshsdo",
    "o.ohssssddo",
    "ohohsssssdo",
    ".ohsssssddo",
    "..osssssdo.",
    "...oddddo..",
    "....oooo...",
];
const PRESENT: &[&str] = &[
    "..oo.......",
    ".ohso......",
    ".ohsoooooo.",
    "ohhhhhhhhso",
    "osssssssso.",
    "osddddddo..",
    ".ooooooo...",
];
const POINT: &[&str] = &[
    "...oo....",
    "..ohso...",
    "..ohso...",
    "..ohso...",
    "..ohsooo.",
    ".ohhhssso",
    "ohsssssso",
    "osssssddo",
    ".odddddo.",
    "..ooooo..",
];

struct Scene {
    body: [i32; 2],
    head: [i32; 2],
    look: [i32; 2],
    lids: Lids,
    mouth: Mouth,
    hands: [Hand; 2],
}

const PROPS: [(char, Pixel); 14] = [
    ('k', [32, 28, 44, 255]),
    ('w', [255, 255, 255, 255]),
    ('y', [255, 211, 92, 255]),
    ('Y', [224, 150, 44, 255]),
    ('r', [226, 72, 72, 255]),
    ('b', [122, 199, 245, 255]),
    ('g', [150, 154, 170, 255]),
    ('G', [98, 102, 120, 255]),
    ('s', [190, 194, 206, 190]),
    ('t', [190, 194, 206, 110]),
    ('c', [120, 78, 52, 255]),
    ('p', [246, 156, 196, 255]),
    ('B', [122, 199, 245, 130]),
    ('d', [58, 62, 84, 255]),
];
const SPARK: &[&str] = &["..y..", "..y..", "yywyy", "..y..", "..y.."];
const GLINT: &[&str] = &[".b.", "bwb", ".b."];
const HEART: &[&str] = &["rr.rr", "rrrrr", ".rrr.", "..r.."];
const BULB: &[&str] = &[".yyy.", "ywwyy", "ywyyy", ".yyy.", ".ggg.", ".GGG."];
const SWEAT: &[&str] = &[".b.", ".b.", "bwb", ".b."];
const ZED: &[&str] = &["ggggg", "...g.", "..g..", ".g...", "ggggg"];
const SMALL_ZED: &[&str] = &["ggg", ".g.", "ggg"];
const CUP: &[&str] = &[
    ".kkkkkkkkkk...",
    "kwccccccccwk..",
    "kwwwwwwwwwgkkk",
    "kwwwwwwwwwgwgk",
    "kwwrrwrrwwgk.k",
    "kwwrrrrrwwgk.k",
    "kwwwrrrwwwgwgk",
    "kwwwwrwwwwgkkk",
    ".kwwwwwwwgk...",
    "..kkkkkkkk....",
];
const SMOKE: &[&str] = &["wwwwYr"];
const PUFF: &[&str] = &[".ss.", "ssss", ".ss."];
const THIN_PUFF: &[&str] = &[".tt.", "tttt", "tttt", ".tt."];
const BUBBLE: &[&str] = &[".BBB.", "BwB.B", "B...B", "B...B", ".BBB."];
const WAND: &[&str] = &["pp....", "p.pppp", "pp...."];
const LAPTOP: &[&str] = &[
    "GGGGGGGGGGGGGGGGGG",
    "GggggggggggggggggG",
    "GgggggggwwgggggggG",
    "GgggggggwwgggggggG",
    "GggggggggggggggggG",
    "GGGGGGGGGGGGGGGGGG",
];
const NOTE: &[&str] = &["..yy", "..y.", "..y.", "yyy.", "yyy."];
const POPCORN: &[&str] = &[
    ".ywywyw.", "ywywywyw", "krwrwrwk", "krwrwrwk", ".krwrwk.", ".krwrwk.", ".kkkkkk.",
];
const HUH: &[&str] = &[".yyy.", "y...y", "...y.", "..y..", ".....", "..y.."];

impl Puppet {
    pub fn new(art: &Art) -> Result<Self, String> {
        let bad = art.problems();
        if !bad.is_empty() {
            return Err(bad.join(" "));
        }
        let wide = art.rows.iter().map(|r| r.chars().count()).max();
        let wide = wide.unwrap_or(0);
        let cells: Vec<Vec<char>> = art
            .rows
            .iter()
            .map(|row| {
                let mut row: Vec<char> = row
                    .chars()
                    .chain(std::iter::repeat('.'))
                    .take(wide)
                    .collect();
                if art.mirror {
                    row.extend(row.clone().iter().rev());
                }
                row
            })
            .collect();
        let find = |wanted: &dyn Fn(char) -> bool| -> Vec<[i32; 2]> {
            cells[..art.neck]
                .iter()
                .enumerate()
                .flat_map(|(y, row)| row.iter().enumerate().map(move |(x, c)| (x, y, *c)))
                .filter(|(_, _, c)| wanted(*c))
                .map(|(x, y, _)| [x as i32, y as i32])
                .collect()
        };
        // Pupils decide how many eyes there are. White that touches one belongs to it.
        let mut eyes: Vec<[i32; 4]> = vec![];
        let mut open = find(&|c| EYES.contains(&c));
        while let Some(first) = open.pop() {
            let (mut eye, mut edge) = (vec![first], vec![first]);
            while let Some(at) = edge.pop() {
                open.retain(|c| {
                    let near = (c[0] - at[0]).abs() <= 1 && (c[1] - at[1]).abs() <= 1;
                    if near {
                        eye.push(*c);
                        edge.push(*c);
                    }
                    !near
                });
            }
            if eye
                .iter()
                .any(|c| cells[c[1] as usize][c[0] as usize] == 'e')
            {
                eyes.push(bounds(&eye));
            }
        }
        let mouth = bounds(&find(&|c| c == 'm'));
        let row = &cells[(art.neck + 3).min(cells.len() - 1)];
        let filled = |c: &char| *c != '.';
        let shoulders = art.arms.map(|a| a.map(|x| x as i32)).unwrap_or([
            row.iter().position(filled).unwrap_or(0) as i32 + 2,
            row.iter().rposition(filled).unwrap_or(0) as i32 - 2,
        ]);
        Ok(Self {
            left: (WIDE as i32 - cells[0].len() as i32) / 2,
            top: GROUND - cells.len() as i32,
            neck: art.neck as i32,
            colors: art
                .colors
                .iter()
                .filter_map(|(c, hex)| Some((*c, color(hex)?)))
                .collect(),
            cells,
            eyes,
            mouth,
            shoulders,
        })
    }

    /// One frame of one reaction, in the order of the sprite sheets.
    pub fn frame(&self, row: usize, col: usize, smokes: bool) -> Frame {
        use Hand::*;
        let t = (col % FRAMES) as i32;
        let beat = |every: i32| t / every % 2;
        let mut s = Scene {
            body: [0, 0],
            head: [0, 0],
            look: [0, 0],
            lids: Lids::Open,
            mouth: Mouth::Rest,
            hands: [Rest, Rest],
        };
        // Up and down again within ten frames.
        let hop = |high: i32| -(high.min(self.top) * (t % 10) * (10 - t % 10) / 25);
        match row {
            0 if t == 9 => s.lids = Lids::Shut,
            1 => {
                s.hands[1] = Out(13, 3 + hop(3));
                s.head = [0, beat(5)];
                s.mouth = [Mouth::Open, Mouth::Rest][beat(3) as usize];
            }
            2 => {
                s.look = [0, -1];
                let clasp = (self.shoulders[1] - self.shoulders[0]) / 2 - 4;
                s.hands = [Out(clasp, 4 + beat(5)), Out(-clasp, 4 + beat(5))];
            }
            3 => {
                s.body = [0, hop(4)];
                s.lids = Lids::Happy;
                s.mouth = Mouth::Open;
                s.hands = [Out(-10, -6 + hop(4)), Out(10, -6 + hop(4))];
            }
            4 => {
                s.body = [0, hop(5)];
                s.mouth = Mouth::Open;
                s.hands = [Out(-7, -11 + beat(2)), Out(7, -10 - beat(2))];
            }
            5 => {
                s.lids = Lids::Happy;
                s.head = [0, beat(10)];
                s.hands = [Out(2, 7), Out(-2, 7)];
            }
            6 => {
                s.look = [1, -1];
                s.head = [0, beat(10)];
                s.hands[1] = Face(5, 6);
            }
            7 => {
                s.body = [0, if t < 10 { hop(6) } else { 0 }];
                s.mouth = Mouth::Open;
                s.hands[1] = Out(6, -13);
            }
            8 => {
                s.head = [beat(1), 1];
                s.look = [1 - 2 * beat(5), 0];
                s.mouth = Mouth::Flat;
                s.hands = [Out(8, 5), Out(-8, 5)];
            }
            9 => {
                s.look = [-1, 0];
                s.head = [0, 1 + beat(10)];
                s.mouth = Mouth::Flat;
                s.hands[1] = Out(5, -8);
            }
            10 => {
                s.lids = Lids::Half;
                s.head = [1, 2 + beat(10)];
                s.mouth = Mouth::Flat;
                s.hands[1] = Face(9, 4);
            }
            11 => {
                s.lids = Lids::Shut;
                s.head = [0, 2 + beat(10)];
            }
            12 => {
                let puffing = t < 6;
                s.lids = if puffing { Lids::Half } else { Lids::Open };
                s.hands[1] = if puffing { Face(9, 1) } else { Out(9, 3) };
            }
            13 => {
                let sip = (6..14).contains(&t);
                s.lids = if sip { Lids::Shut } else { Lids::Open };
                s.hands[1] = if sip { Face(4, 6) } else { Out(7, 4) };
            }
            14 => {
                s.look = [if t < 3 { 0 } else { 2 }, 0];
                s.head = [0, 1];
                s.mouth = Mouth::Flat;
            }
            15 => {
                let wave = [0, 2, 4, 5, 4, 2, 0, -1][col % 8];
                s.hands[1] = Out(9 + wave, -11 + wave / 2);
                s.lids = if (2..5).contains(&t) {
                    Lids::Happy
                } else {
                    Lids::Open
                };
                s.mouth = Mouth::Open;
            }
            16 => {
                s.look = [0, 1];
                s.head = [0, 1];
                s.hands = [Out(5, 9 - beat(1)), Out(-5, 8 + beat(1))];
            }
            17 => {
                let side = 1 - 2 * beat(5);
                s.body = [2 * side, -2 * beat(2)];
                s.lids = Lids::Happy;
                s.mouth = Mouth::Open;
                s.hands = if side > 0 {
                    [Out(-5, -8), Out(5, 4)]
                } else {
                    [Out(-5, 4), Out(5, -8)]
                };
            }
            18 => {
                let up = i32::from((3..16).contains(&t));
                s.head = [0, up];
                s.look = [0, -up];
                s.mouth = Mouth::Flat;
                s.hands = [Out(-8, 6 - 6 * up), Out(8, 6 - 6 * up)];
            }
            19 => {
                let chew = beat(4);
                s.mouth = [Mouth::Open, Mouth::Rest][chew as usize];
                s.hands = [Out(8, 6), if chew == 0 { Face(4, 3) } else { Out(-5, 5) }];
            }
            20 if t >= 4 => {
                s.lids = Lids::Shut;
                s.mouth = Mouth::Flat;
                s.head = [i32::from((10..14).contains(&t) && beat(1) == 1), 2];
                s.hands[1] = Face(0, -5);
            }
            _ => {}
        }
        let mut out = Frame(vec![[0; 4]; WIDE * TALL]);
        let face = [
            self.left + (self.mouth[0] + self.mouth[2]) / 2 + s.body[0] + s.head[0],
            self.top + (self.mouth[1] + self.mouth[3]) / 2 + s.body[1] + s.head[1],
        ];
        for (y, half) in [(65, 16), (66, 21), (67, 22), (68, 21), (69, 16)] {
            for x in 48 - half..=48 + half {
                out.dot(x, y, [52, 33, 67, 84]);
            }
        }
        self.stand(&mut out, &s);
        // A laptop goes in front of the body and behind the hands.
        if row == 16 {
            let y = self.top + self.neck + 10;
            out.prop(LAPTOP, WIDE as i32 / 2 - 9, y);
        }
        let hands = self.arms(&mut out, &s, face, row);
        let head = self.top + s.body[1];
        let (left, right) = (self.left - 4, self.left + self.cells[0].len() as i32);
        // Whatever is in a hand goes over it.
        let hand = hands[1];
        match row {
            1 => {
                out.prop(SPARK, hand[0] + 4, hand[1] - 8 - beat(5));
                out.prop(GLINT, hand[0] + 8, hand[1] - 13 + beat(4));
            }
            3 => out.prop(HEART, right - 2, head + 6 - t / 3),
            4 => {
                let mut stars = [
                    (left - 5, 4),
                    (right + 1, 2),
                    (left - 7, 28),
                    (right + 3, 26),
                ];
                stars.rotate_left((t / 3 % 4) as usize);
                for (n, (x, y)) in stars.into_iter().enumerate() {
                    out.prop([SPARK, GLINT][n % 2], x, head + y);
                }
            }
            5 => out.prop(GLINT, right - 2 + beat(5), head + 4),
            6 => {
                for n in 0..=(t / 5) {
                    out.prop(&["gg", "gg"], right - 1 + 4 * n, head + 8 - 2 * n);
                }
            }
            7 => out.prop(BULB, right - 1, (head - 2 + beat(5)).max(0)),
            8 | 9 => out.prop(SWEAT, right - 3, head + 6 + t % 10 / 2),
            11 => {
                let up = t / 2;
                out.prop(SMALL_ZED, right - 4, head + 16 - up);
                out.prop(ZED, right + 1, (head + 10 - up).max(0));
            }
            12 => {
                let rise = t % 10;
                if smokes {
                    let mouth = t < 6;
                    let x = if mouth { face[0] + 2 } else { hand[0] + 2 };
                    let y = if mouth { face[1] } else { hand[1] - 3 };
                    out.prop(SMOKE, x, y);
                    out.prop(PUFF, x + 5 + rise / 4, y - 5 - rise);
                    out.prop(THIN_PUFF, x + 7 - rise / 5, y - 14 - rise);
                } else {
                    out.prop(WAND, hand[0] - 3, hand[1] - 4);
                    out.prop(BUBBLE, hand[0] + 4 + rise / 2, hand[1] - 9 - rise);
                    if t >= 6 {
                        out.prop(BUBBLE, hand[0] + 9 - rise / 3, hand[1] - 18 - rise);
                    }
                }
            }
            13 => {
                out.prop(CUP, hand[0] - 7, hand[1] - 6);
                if !(6..14).contains(&t) {
                    out.prop(
                        &["s..t", ".s..t", ".t..s", "t..s", "s..t"],
                        hand[0] - 4 + beat(3),
                        hand[1] - 13 - beat(4),
                    );
                }
            }
            17 => {
                out.prop(NOTE, left - 6 + beat(5), head + 10 - t % 10);
                out.prop(NOTE, right + 2 - beat(5), head + 4 + t % 10);
            }
            18 if t >= 3 => out.prop(HUH, right - 1, head),
            19 => out.prop(POPCORN, WIDE as i32 / 2 - 4, self.top + self.neck + 7),
            _ => {}
        }
        out
    }

    fn stand(&self, out: &mut Frame, s: &Scene) {
        // The body first, then the head over it, so a nod hides the collar.
        for body in [true, false] {
            for (y, row) in self.cells.iter().enumerate() {
                let y = y as i32;
                if (y >= self.neck) != body {
                    continue;
                }
                let move_by = if body { [0, 0] } else { s.head };
                for x in 0..row.len() as i32 {
                    let at = [
                        self.left + x + s.body[0] + move_by[0],
                        self.top + y + s.body[1] + move_by[1],
                    ];
                    if let Some(ink) = self.ink(x, y, s) {
                        out.dot(at[0], at[1], ink);
                    }
                }
            }
        }
        if s.mouth == Mouth::Open {
            let x = (self.mouth[0] + self.mouth[2]) / 2 + self.left + s.body[0] + s.head[0];
            let y = self.mouth[3] + self.top + s.body[1] + s.head[1];
            let half = ((self.mouth[2] - self.mouth[0]) / 2 - 1).clamp(1, 3);
            for dy in 0..3 {
                for dx in -half + dy / 2..=half + 1 - dy / 2 {
                    let ink = if dy == 2 {
                        [214, 86, 92, 255]
                    } else {
                        self.colors[&'o']
                    };
                    out.dot(x + dx, y + dy, ink);
                }
            }
        }
    }

    /// The color of one cell with the face it has right now.
    fn ink(&self, x: i32, y: i32, s: &Scene) -> Option<Pixel> {
        let at = |x: i32, y: i32| -> char {
            let row = usize::try_from(y).ok().and_then(|y| self.cells.get(y));
            row.and_then(|r| r.get(usize::try_from(x).ok()?))
                .copied()
                .unwrap_or('.')
        };
        let mut c = at(x, y);
        let inside = |b: &&[i32; 4]| x >= b[0] && y >= b[1] && x <= b[2] && y <= b[3];
        if let Some(eye) = self.eyes.iter().find(inside).filter(|_| EYES.contains(&c)) {
            let middle = (eye[1] + eye[3] + 1) / 2;
            let edge = (x - eye[0]).min(eye[2] - x);
            let curve = (2 - edge).clamp(0, (eye[2] - eye[0]) / 4);
            c = match s.lids {
                Lids::Shut if (0..2).contains(&(y - middle + curve.min(1))) => 'o',
                Lids::Happy if (0..2).contains(&(y - middle + 1 - curve)) => 'o',
                Lids::Shut | Lids::Happy => 'l',
                Lids::Half if y < middle => 'l',
                Lids::Half if y == middle => 'o',
                _ => {
                    // The pupil slides behind the edge of the eye and leaves white behind it.
                    let from = at(x - s.look[0], y - s.look[1]);
                    match from {
                        'e' | 'g' => from,
                        _ if self.colors.contains_key(&'w') => 'w',
                        _ if s.look == [0, 0] => c,
                        _ => 'l',
                    }
                }
            };
        } else if c == 'm' && s.mouth != Mouth::Rest {
            let flat = s.mouth == Mouth::Flat && y == self.mouth[3];
            if !flat {
                // What is next to the mouth is what is behind it.
                c = (1..12)
                    .flat_map(|d| [at(x, y - d), at(x, y + d)])
                    .find(|c| !matches!(c, 'm' | 'o' | '.'))
                    .unwrap_or('l');
            }
        }
        self.colors.get(&c).copied()
    }

    /// Arms are only drawn for somebody who has a color for hands.
    fn arms(&self, out: &mut Frame, s: &Scene, face: [i32; 2], row: usize) -> [[i32; 2]; 2] {
        let mut ends = [[0; 2]; 2];
        for (n, hand) in s.hands.into_iter().enumerate() {
            let side = if n == 0 { -1 } else { 1 };
            let from = [
                self.left + self.shoulders[n] + s.body[0],
                self.top + self.neck + 4 + s.body[1],
            ];
            let to = match hand {
                Hand::Rest => [from[0] + 3 * side, from[1] + 10],
                Hand::Face(x, y) => [face[0] + x, face[1] + y],
                Hand::Out(x, y) => [from[0] + x, from[1] + y],
            };
            ends[n] = to;
            let Some(skin) = self.colors.get(&'h') else {
                continue;
            };
            let sleeve = self.colors.get(&'s').unwrap_or(skin);
            let line = self.colors[&'o'];
            // Arc the elbow outward when a hand reaches across the body.
            let dx = to[0] - from[0];
            let dy = to[1] - from[1];
            let bend = if dx * side < 0 { 4 } else { 1 };
            let steps = dx.abs().max(dy.abs()).max(8);
            let shadow = mix(*sleeve, line);
            let light = mix(*sleeve, [255; 4]);
            for (r, offset, ink) in [
                (4, 0, line),
                (3, 0, shadow),
                (2, -1, light),
                (2, 0, *sleeve),
            ] {
                for k in 0..steps {
                    let elbow = 4 * bend * k * (steps - k) / (steps * steps);
                    let x = from[0] + dx * k / steps + side * elbow;
                    let y = from[1] + dy * k / steps + elbow / 2;
                    out.blob(x + offset, y + offset, r, ink);
                }
            }
            let shape = match (row, n, hand) {
                (1, 1, _) | (18, _, _) => PRESENT,
                (7, 1, _) => POINT,
                (3 | 4, _, _) | (15, 1, _) | (20, _, Hand::Face(..)) => PALM,
                _ => FIST,
            };
            let highlight = mix(*skin, [255; 4]);
            let shade = mix(*skin, line);
            for (j, strip) in shape.iter().enumerate() {
                for (i, c) in strip.bytes().enumerate() {
                    let ink = match c {
                        b'o' => line,
                        b's' => *skin,
                        b'h' => highlight,
                        b'd' => shade,
                        _ => continue,
                    };
                    let x = to[0] + side * (i as i32 - strip.len() as i32 / 2);
                    let y = to[1] + j as i32 - shape.len() as i32 / 2;
                    out.dot(x, y, ink);
                }
            }
        }
        ends
    }
}

/// Tint a surface with one quarter of the light or shadow color.
fn mix(surface: Pixel, tint: Pixel) -> Pixel {
    std::array::from_fn(|i| ((3 * u16::from(surface[i]) + u16::from(tint[i])) / 4) as u8)
}

fn bounds(cells: &[[i32; 2]]) -> [i32; 4] {
    cells.iter().fold([i32::MAX, i32::MAX, 0, 0], |b, c| {
        [
            b[0].min(c[0]),
            b[1].min(c[1]),
            b[2].max(c[0]),
            b[3].max(c[1]),
        ]
    })
}

impl Frame {
    fn dot(&mut self, x: i32, y: i32, ink: Pixel) {
        if (0..WIDE as i32).contains(&x) && (0..TALL as i32).contains(&y) {
            self.0[y as usize * WIDE + x as usize] = ink;
        }
    }
    fn blob(&mut self, x: i32, y: i32, radius: i32, ink: Pixel) {
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx * dx + dy * dy <= radius * (radius + 1) {
                    self.dot(x + dx, y + dy, ink);
                }
            }
        }
    }
    fn prop(&mut self, rows: &[&str], x: i32, y: i32) {
        for (dy, row) in rows.iter().enumerate() {
            for (dx, c) in row.chars().enumerate() {
                if let Some((_, ink)) = PROPS.iter().find(|(p, _)| *p == c) {
                    self.dot(x + dx as i32, y + dy as i32, *ink);
                }
            }
        }
    }
}

/// A sheet with a few reactions side by side, enlarged, on a dark and a light half.
pub fn contact_sheet(puppet: &Puppet, smokes: bool) -> Vec<u8> {
    const SHOWN: [(usize, usize); 12] = [
        (0, 0),
        (1, 1),
        (4, 3),
        (6, 12),
        (7, 4),
        (10, 0),
        (11, 5),
        (12, 8),
        (13, 8),
        (15, 4),
        (17, 6),
        (20, 8),
    ];
    const ZOOM: usize = 3;
    const ACROSS: usize = 4;
    let (wide, tall) = (
        WIDE * ZOOM * ACROSS,
        TALL * ZOOM * SHOWN.len().div_ceil(ACROSS),
    );
    let mut rgb = vec![0; wide * tall * 3];
    for (n, (row, col)) in SHOWN.into_iter().enumerate() {
        let frame = puppet.frame(row, col, smokes);
        for y in 0..TALL * ZOOM {
            for x in 0..WIDE * ZOOM {
                let [r, g, b, a] = frame.0[y / ZOOM * WIDE + x / ZOOM];
                let back = if n % ACROSS < ACROSS / 2 { 36u16 } else { 244 };
                let at = (n / ACROSS * TALL * ZOOM + y) * wide + n % ACROSS * WIDE * ZOOM + x;
                for (k, c) in [r, g, b].into_iter().enumerate() {
                    let a = u16::from(a);
                    rgb[at * 3 + k] = ((u16::from(c) * a + back * (255 - a)) / 255) as u8;
                }
            }
        }
    }
    png(wide as u32, tall as u32, &rgb)
}

/// A PNG without compression. It is bigger and needs nothing else to be installed.
fn png(wide: u32, tall: u32, rgb: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(rgb.len() + tall as usize);
    for row in rgb.chunks(wide as usize * 3) {
        raw.push(0);
        raw.extend(row);
    }
    let mut data = vec![0x78, 1];
    let blocks = raw.chunks(65535).count();
    for (n, block) in raw.chunks(65535).enumerate() {
        let size = block.len() as u16;
        data.push(u8::from(n + 1 == blocks));
        data.extend(size.to_le_bytes());
        data.extend((!size).to_le_bytes());
        data.extend(block);
    }
    let (a, b) = raw.iter().fold((1u32, 0u32), |(a, b), v| {
        let a = (a + u32::from(*v)) % 65521;
        (a, (b + a) % 65521)
    });
    data.extend((b << 16 | a).to_be_bytes());
    let mut header = vec![];
    header.extend(wide.to_be_bytes());
    header.extend(tall.to_be_bytes());
    header.extend([8, 2, 0, 0, 0]);
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    for (name, body) in [(b"IHDR", &header[..]), (b"IDAT", &data), (b"IEND", &[])] {
        out.extend((body.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend(name);
        out.extend(body);
        let crc = out[start..].iter().fold(u32::MAX, |crc, v| {
            (0..8).fold(crc ^ u32::from(*v), |c, _| {
                c >> 1 ^ if c & 1 == 1 { 0xEDB8_8320 } else { 0 }
            })
        });
        out.extend((!crc).to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn() -> impl Iterator<Item = (&'static str, bool, Puppet)> {
        crate::team::cast().iter().filter_map(|c| {
            let smokes = c.pause == crate::team::Pause::Smoke;
            Some((c.id.as_str(), smokes, Puppet::new(c.art.as_ref()?).unwrap()))
        })
    }

    #[test]
    fn one_drawing_becomes_every_reaction() {
        for (id, smokes, puppet) in drawn() {
            assert_eq!(puppet.eyes.len(), 2, "{id}");
            let still = puppet.frame(0, 0, smokes);
            for row in 0..21 {
                let frames: Vec<_> = (0..FRAMES).map(|c| puppet.frame(row, c, smokes)).collect();
                for frame in &frames {
                    assert_eq!(frame.0.len(), WIDE * TALL);
                }
                assert!(frames.iter().any(|f| *f != still), "{id} {row}");
                assert!(frames.iter().any(|f| *f != frames[0]), "{id} {row}");
            }
        }
    }

    #[test]
    fn palette_limit_includes_animation_colors() {
        let mut art = crate::team::cast()
            .iter()
            .find_map(|c| c.art.clone())
            .unwrap();
        let mut unused: Vec<_> = ('!'..='~')
            .filter(|c| *c != '.' && !art.colors.contains_key(c))
            .collect();
        while art.colors.len() < 60 {
            let c = unused.pop().unwrap();
            art.colors.insert(c, "#ff8800".into());
        }
        assert!(art.problems().is_empty());
        art.colors.insert(unused.pop().unwrap(), "#ff8800".into());
        assert_eq!(art.problems(), ["Use at most 60 colors."]);
    }

    #[test]
    fn half_a_drawing_is_enough() {
        let mut rows = vec!["ooooooooooooo".to_owned(); 30];
        rows[8] = "oaaaaaaaaeeoo".into();
        rows[12] = "oaaaaaaaaaamm".into();
        let art = Art {
            neck: 18,
            arms: None,
            mirror: true,
            colors: ["o#000000", "a#ff8800", "e#112233", "m#aa0000", "l#ff8800"]
                .map(|c| (c.chars().next().unwrap(), c[1..].to_owned()))
                .into(),
            rows,
        };
        let puppet = Puppet::new(&art).unwrap();
        assert_eq!(puppet.cells[0].len(), 26);
        assert_eq!(puppet.eyes.len(), 2);
        let sheet = contact_sheet(&puppet, true);
        assert!(sheet.starts_with(b"\x89PNG"));
        #[cfg(feature = "local-ai")]
        {
            let mut reader = ::png::Decoder::new(std::io::Cursor::new(&sheet))
                .read_info()
                .unwrap();
            let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
            reader.next_frame(&mut pixels).unwrap();
            assert!(pixels.iter().any(|p| *p != pixels[0]));
        }
    }
}
