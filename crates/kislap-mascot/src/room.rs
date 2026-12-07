//! Kisla's room, and how it is painted.
//!
//! It is a small workshop seen from the front: a wall with a window, a board to write on,
//! a clock and shelves; a floor of boards with a woven mat on it; a desk with a computer
//! on the left, and on the right a bench with an oscilloscope, a soldering iron and a
//! lamp. It is flat, and is made to look deep the way flat pictures are: what is further
//! back moves less when whoever looks moves, the boards of the floor grow wider towards
//! the front, what is nearer covers what is behind it, and things throw shadows.
//!
//! The room shows the application. Out of the window it is the hour it is in the
//! Philippines, and in December a parol hangs there. The oscilloscope on the bench draws
//! what the oscilloscope of the application draws, the lamp beside it is lit while a
//! circuit runs, and the shelves fill with books and prizes as lessons are watched and
//! problems solved.

use crate::mind::Kisla;
use crate::{ink, Pose, Sprite, HIGH, MIDDLE};

/// The room in its own pixels.
pub const ROOM_WIDE: usize = 136;
pub const ROOM_HIGH: usize = 80;

/// Where the wall ends and the floor begins.
const SKIRTING: i32 = 48;

/// A picture: red, green, blue and how much of it is there, for every pixel.
pub struct Picture {
    pub wide: usize,
    pub high: usize,
    pub pixels: Vec<[u8; 4]>,
}

/// What is written on the board on the wall.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Board {
    #[default]
    Blank,
    Formula,
    Wave,
    Check,
    Question,
    Loop,
    Code,
    Chart,
}

/// What the room shows of the application, and of the day.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// The hour of the day, from 0 to 24.
    pub hour: f32,
    pub december: bool,
    /// A circuit is running; and something is wrong with it.
    pub running: bool,
    pub trouble: bool,
    /// What the oscilloscope shows, left to right, each from -1 to 1.
    pub trace: [f32; 10],
    pub board: Board,
    /// A program is being written.
    pub coding: bool,
    /// How many problems have been solved, and how many lessons watched.
    pub prizes: u32,
    pub books: u32,
    /// Where whoever looks is: from -1, far to the left, to 1.
    pub pan: f32,
    /// Seconds, for what moves by itself.
    pub time: f64,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            hour: 10.0,
            december: false,
            running: true,
            trouble: false,
            trace: [0.0; 10],
            board: Board::Blank,
            coding: false,
            prizes: 0,
            books: 0,
            pan: 0.0,
            time: 0.0,
        }
    }
}

type Rgb = [u8; 3];

fn blend(under: Rgb, over: Rgb, amount: f32) -> Rgb {
    let amount = amount.clamp(0.0, 1.0);
    let channel = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * amount).round() as u8;
    [channel(under[0], over[0]), channel(under[1], over[1]), channel(under[2], over[2])]
}

/// What paints: it knows how far what it paints is moved aside, and where it may paint.
struct Brush<'a> {
    picture: &'a mut Picture,
    aside: i32,
    within: [i32; 4],
    /// How much of the light of the day is left: at night everything is darker and bluer,
    /// but for what gives light itself.
    dim: f32,
}

impl Brush<'_> {
    fn dot(&mut self, x: i32, y: i32, color: Rgb) {
        let x = x + self.aside;
        let [left, top, right, bottom] = self.within;
        if x < left || y < top || x >= right || y >= bottom {
            return;
        }
        let lit = if self.dim < 1.0 {
            let fall = |value: u8, by: f32| (f32::from(value) * by) as u8;
            [fall(color[0], self.dim * 0.92), fall(color[1], self.dim * 0.96), fall(color[2], (self.dim * 1.12).min(1.0))]
        } else {
            color
        };
        self.picture.pixels[y as usize * self.picture.wide + x as usize] = [lit[0], lit[1], lit[2], 255];
    }

    /// Lays a colour over what is there, as much of it as `amount` says.
    fn wash(&mut self, x: i32, y: i32, color: Rgb, amount: f32) {
        let x = x + self.aside;
        let [left, top, right, bottom] = self.within;
        if x < left || y < top || x >= right || y >= bottom {
            return;
        }
        let pixel = &mut self.picture.pixels[y as usize * self.picture.wide + x as usize];
        let mixed = blend([pixel[0], pixel[1], pixel[2]], color, amount);
        *pixel = [mixed[0], mixed[1], mixed[2], 255];
    }

    fn fill(&mut self, x: i32, y: i32, wide: i32, high: i32, color: Rgb) {
        for down in 0..high {
            for across in 0..wide {
                self.dot(x + across, y + down, color);
            }
        }
    }

    /// A sprite in the keys of her palette.
    fn rows(&mut self, x: i32, y: i32, rows: &[&str]) {
        for (down, row) in rows.iter().enumerate() {
            for (across, key) in row.bytes().enumerate() {
                if let Some(color) = ink(key) {
                    self.dot(x + across as i32, y + down as i32, color);
                }
            }
        }
    }
}

/// How dark it is, from 0 in the day to 1 at night, and how red the sky is, which it is
/// for an hour round six in the morning and six in the evening.
fn light(hour: f32) -> (f32, f32) {
    let night = if hour < 5.0 || hour >= 19.0 {
        1.0
    } else if hour < 7.0 {
        1.0 - (hour - 5.0) / 2.0
    } else if hour >= 17.0 {
        (hour - 17.0) / 2.0
    } else {
        0.0
    };
    let glow = (1.0 - (hour - 6.0).abs()).max(1.0 - (hour - 18.0).abs()).max(0.0);
    (night, glow)
}

/// Numbers that look thrown but are the same every time.
fn thrown(seed: u32) -> u32 {
    let mixed = seed.wrapping_mul(2_654_435_761).rotate_left(13) ^ 0x9e37_79b9;
    mixed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223) >> 8
}

/// Paints the room with Kisla in it.
pub fn paint(look: &Look, kisla: &Kisla, pose: &Pose) -> Picture {
    let mut picture = Picture {
        wide: ROOM_WIDE,
        high: ROOM_HIGH,
        pixels: vec![[0, 0, 0, 255]; ROOM_WIDE * ROOM_HIGH],
    };
    let (night, glow) = light(look.hour);
    let pan = look.pan.clamp(-1.0, 1.0);
    let moved = |by: f32| (pan * by).round() as i32;
    let whole = [0, 0, ROOM_WIDE as i32, ROOM_HIGH as i32];
    let dim = 1.0 - 0.42 * night;
    let time = look.time as f32;
    let tick = (look.time * 2.0) as u32;

    // ------------------------------------------------------------ out of the window
    // The window is in the wall and moves with it; what is outside is far away and
    // hardly moves at all.
    let wall = moved(2.0);
    let window = [14 + wall, 8, 46 + wall, 32];
    {
        let mut out = Brush {
            picture: &mut picture,
            aside: moved(0.6),
            within: window,
            dim: 1.0,
        };
        let (top, low) = (
            blend([92, 168, 238], [10, 14, 36], night),
            blend(blend([182, 220, 246], [34, 40, 82], night), [250, 150, 84], 0.8 * glow),
        );
        for y in 8..32 {
            let color = blend(top, low, (y - 8) as f32 / 23.0);
            out.fill(8, y, 44, 1, color);
        }
        if night > 0.5 {
            // Stars, which twinkle, and the moon.
            for star in 0..14u32 {
                let (x, y) = (12 + (thrown(star) % 34) as i32, 9 + (thrown(star + 40) % 14) as i32);
                if (thrown(star + 90) + tick / 3) % 5 != 0 {
                    out.dot(x, y, [236, 240, 255]);
                }
            }
            out.fill(37, 11, 3, 4, [250, 246, 214]);
            out.fill(36, 12, 1, 2, [250, 246, 214]);
            out.fill(38, 11, 2, 2, blend(top, low, 0.2));
        } else {
            // The sun, and clouds that pass.
            out.fill(38, 10, 4, 4, blend([255, 244, 190], [255, 170, 90], glow));
            for cloud in 0..2 {
                let x = 6 + ((time * 0.9 + cloud as f32 * 23.0) % 46.0) as i32;
                let y = 11 + cloud * 5;
                out.fill(x, y, 7, 2, [246, 250, 255]);
                out.fill(x + 2, y - 1, 3, 1, [246, 250, 255]);
            }
        }
        // The hills, a nipa hut with a palm beside it, and a radio mast with its light.
        let land = blend([58, 124, 96], [14, 28, 40], night);
        for x in 6..52 {
            let rise = (2.2 * (x as f32 * 0.33).sin() + 1.6 * (x as f32 * 0.12 + 1.0).sin()).round() as i32;
            out.fill(x, 27 - rise, 1, 6 + rise, land);
        }
        let dark = blend([40, 84, 66], [8, 16, 26], night);
        out.fill(21, 20, 1, 7, dark);
        for (dx, dy) in [(-2, 0), (-1, -1), (0, -1), (1, -1), (2, 0), (-3, 1), (3, 1)] {
            out.dot(21 + dx, 20 + dy, dark);
        }
        let hut = blend([150, 112, 70], [30, 26, 30], night);
        out.fill(25, 24, 5, 3, hut);
        out.fill(26, 23, 3, 1, blend([96, 70, 46], [20, 16, 20], night));
        out.fill(27, 22, 1, 1, blend([96, 70, 46], [20, 16, 20], night));
        if night > 0.5 {
            out.dot(27, 25, [255, 214, 120]);
        }
        let steel = blend([120, 132, 150], [36, 44, 64], night);
        out.fill(39, 16, 1, 12, steel);
        out.fill(38, 20, 3, 1, steel);
        out.fill(38, 24, 3, 1, steel);
        if tick % 4 < 2 {
            out.dot(39, 15, [255, 70, 70]);
        }
    }

    // ------------------------------------------------------------ the wall
    {
        let mut at = Brush {
            picture: &mut picture,
            aside: wall,
            within: whole,
            dim,
        };
        for y in 0..SKIRTING {
            let color = match y {
                0..=1 => [26, 29, 46],
                2..=33 => blend([40, 45, 70], [36, 40, 62], y as f32 / 33.0),
                34 => [58, 64, 96],
                35..=45 => [31, 35, 55],
                _ => [20, 22, 36],
            };
            for x in -8..ROOM_WIDE as i32 + 8 {
                // Not where the window is.
                if (14..46).contains(&x) && (8..32).contains(&y) {
                    continue;
                }
                at.dot(x, y, color);
            }
        }
        // The window: its frame, the bars across it and its sill.
        let frame = [198, 206, 222];
        at.fill(13, 7, 34, 1, frame);
        at.fill(13, 32, 34, 1, frame);
        at.fill(13, 7, 1, 26, frame);
        at.fill(46, 7, 1, 26, frame);
        at.fill(29, 8, 1, 24, frame);
        at.fill(14, 19, 32, 1, frame);
        at.fill(11, 33, 38, 2, [226, 230, 240]);
        at.fill(11, 35, 38, 1, [22, 24, 38]);
        // The board to write on, and its tray.
        at.fill(54, 8, 32, 21, [176, 182, 198]);
        at.fill(55, 9, 30, 19, [238, 240, 246]);
        at.fill(56, 29, 28, 1, [140, 146, 164]);
        at.fill(60, 28, 3, 1, [222, 52, 60]);
        at.fill(65, 28, 3, 1, [40, 86, 200]);
        let (ink_blue, ink_dark) = ([40, 86, 200], [44, 48, 66]);
        match look.board {
            Board::Blank => {}
            Board::Formula => {
                // V = I R, the way it is written everywhere.
                for (x, column) in ["KKKK.", "....K", "KKKK.", ".....", ".K.K.", ".K.K.", ".....", "KKKKK", ".....", "KKKKK", "K.K..", ".K.KK"].iter().enumerate() {
                    for (y, mark) in column.bytes().enumerate() {
                        if mark == b'K' {
                            at.dot(61 + x as i32 + (x as i32) / 4, 15 + y as i32, ink_dark);
                        }
                    }
                }
            }
            Board::Wave => {
                at.fill(58, 18, 24, 1, [200, 204, 216]);
                for x in 0..24 {
                    let y = 18.0 - 5.0 * ((x as f32) * 0.55).sin();
                    at.dot(58 + x, y.round() as i32, ink_blue);
                }
            }
            Board::Check => {
                for (x, y) in [(64, 19), (65, 20), (66, 21), (67, 20), (68, 19), (69, 18), (70, 17), (71, 16), (72, 15), (73, 14)] {
                    at.fill(x, y, 1, 2, [22, 150, 104]);
                }
            }
            Board::Question => {
                for (x, y) in [(67, 13), (68, 12), (69, 12), (70, 12), (71, 13), (71, 14), (70, 15), (69, 16), (69, 17), (69, 18), (69, 21), (69, 22)] {
                    at.fill(x, y, 2, 1, [222, 52, 60]);
                }
            }
            Board::Loop => {
                at.fill(60, 13, 20, 1, ink_dark);
                at.fill(60, 23, 20, 1, ink_dark);
                at.fill(60, 13, 1, 11, ink_dark);
                at.fill(79, 13, 1, 11, ink_dark);
                at.fill(59, 17, 3, 1, ink_dark);
                at.fill(60, 19, 1, 1, ink_dark);
                for x in 0..6 {
                    at.dot(67 + x, 13 - (x % 2) + i32::from(x % 2 == 0), [222, 52, 60]);
                }
                at.fill(78, 17, 3, 3, [222, 52, 60]);
            }
            Board::Code => {
                for (line, long) in [12, 18, 9, 15, 7].into_iter().enumerate() {
                    at.fill(58 + if line % 4 > 0 { 3 } else { 0 }, 12 + 3 * line as i32, long, 1, if line % 2 == 0 { ink_blue } else { ink_dark });
                }
            }
            Board::Chart => {
                for step in 0..28 {
                    let angle = step as f32 / 28.0 * std::f32::consts::TAU;
                    at.dot(70 + (8.0 * angle.cos()).round() as i32, 18 + (8.0 * angle.sin()).round() as i32, ink_dark);
                    at.dot(74 + (4.0 * angle.cos()).round() as i32, 18 + (4.0 * angle.sin()).round() as i32, ink_blue);
                }
                at.fill(62, 18, 17, 1, ink_dark);
                at.fill(70, 18, 2, 1, [222, 52, 60]);
            }
        }
        // The clock, at the hour it is.
        at.fill(91, 6, 5, 7, [240, 242, 248]);
        at.fill(90, 7, 7, 5, [240, 242, 248]);
        let hands = |turn: f32, long: f32| {
            let angle = turn * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            ((long * angle.cos()).round() as i32, (long * angle.sin()).round() as i32)
        };
        let (hx, hy) = hands(look.hour / 12.0, 1.4);
        let (mx, my) = hands(look.hour.fract(), 2.4);
        at.dot(93, 9, [30, 32, 44]);
        at.dot(93 + hx, 9 + hy, [30, 32, 44]);
        at.dot(93 + mx, 9 + my, [222, 52, 60]);
        // Two shelves. On the upper one books, a new one for every few lessons watched;
        // on the lower one boxes of parts, a little flag, and a prize for every few
        // problems solved.
        let wood = [128, 90, 60];
        at.fill(100, 18, 32, 1, wood);
        at.fill(100, 19, 32, 1, [84, 58, 40]);
        at.fill(100, 31, 32, 1, wood);
        at.fill(100, 32, 32, 1, [84, 58, 40]);
        let spines: [Rgb; 6] = [[222, 52, 60], [40, 86, 200], [255, 196, 60], [40, 180, 130], [167, 139, 250], [240, 240, 244]];
        for book in 0..(3 + look.books / 3).min(11) {
            let high = 5 + (thrown(book + 7) % 3) as i32;
            at.fill(101 + book as i32 * 2, 18 - high, 2, high, spines[book as usize % 6]);
            at.fill(101 + book as i32 * 2, 18 - high, 1, 1, [250, 250, 252]);
        }
        at.fill(126, 14, 4, 4, [176, 98, 60]);
        for (dx, dy) in [(0, -1), (1, -2), (2, -1), (3, -3), (1, -4), (2, -3)] {
            at.dot(126 + dx, 14 + dy, [40, 170, 110]);
        }
        for (bin, color) in [[222, 52, 60], [255, 196, 60], [40, 86, 200]].into_iter().enumerate() {
            at.fill(101 + bin as i32 * 5, 27, 4, 4, color);
            at.fill(102 + bin as i32 * 5, 28, 2, 1, [250, 250, 252]);
        }
        at.fill(117, 24, 1, 7, [150, 96, 60]);
        at.rows(118, 24, &["WBBBB", "YWBBB", "WRRRR"]);
        for prize in 0..(look.prizes / 2).min(3) {
            at.rows(124 + prize as i32 * 3, 28 - 2 * i32::from(prize == 1), &["YY", "YY", "Y."]);
        }
        // Little flags on a string across the top, as at a fiesta.
        let colours: [Rgb; 5] = [[222, 52, 60], [255, 196, 60], [40, 86, 200], [246, 246, 248], [40, 180, 130]];
        for x in -8..ROOM_WIDE as i32 + 8 {
            let sag = (1.6 * ((x as f32 + 8.0) * 0.26).sin().abs()).round() as i32;
            at.dot(x, 1 + sag, [210, 214, 226]);
            let along = (x + 8).rem_euclid(7);
            if along < 5 {
                let colour = colours[((x + 8) / 7).rem_euclid(5) as usize];
                let deep = [3, 2, 1, 2, 3][along as usize];
                for down in 0..(4 - deep) {
                    at.dot(x, 2 + sag + down, colour);
                }
            }
        }
        // In December a parol hangs in the window, and its lights go round.
        if look.december {
            let lights: [Rgb; 3] = [[255, 214, 90], [240, 70, 80], [60, 200, 140]];
            let first = lights[(tick / 2) as usize % 3];
            let second = lights[(tick / 2 + 1) as usize % 3];
            at.dim = 1.0;
            for (dx, dy, color) in [
                (0, -3, first), (0, -2, first), (-1, -1, second), (0, -1, [255, 250, 220]), (1, -1, second),
                (-3, 0, first), (-2, 0, first), (-1, 0, [255, 250, 220]), (0, 0, [255, 250, 220]), (1, 0, [255, 250, 220]),
                (2, 0, first), (3, 0, first), (-1, 1, second), (0, 1, [255, 250, 220]), (1, 1, second),
                (-2, 2, first), (2, 2, first), (-2, 3, second), (2, 3, second),
            ] {
                at.dot(37 + dx, 13 + dy, color);
            }
            at.dot(37, 8, [210, 214, 226]);
            at.dot(37, 9, [210, 214, 226]);
        }
    }

    // ------------------------------------------------------------ the floor
    // Boards that grow wider towards the front; each row of them is moved aside a little
    // more than the one behind it, which is what makes the floor lie down.
    let rows = [48, 51, 55, 60, 66, 73, ROOM_HIGH as i32];
    for (row, pair) in rows.windows(2).enumerate() {
        let near = (pair[0] - SKIRTING) as f32 / 32.0;
        let mut at = Brush {
            picture: &mut picture,
            aside: moved(2.0 + 3.2 * near),
            within: whole,
            dim,
        };
        let board = if row % 2 == 0 { [92, 66, 50] } else { [84, 60, 46] };
        at.fill(-10, pair[0], ROOM_WIDE as i32 + 20, pair[1] - pair[0], board);
        at.fill(-10, pair[0], ROOM_WIDE as i32 + 20, 1, [58, 42, 34]);
        let long = 26 + row as i32 * 9;
        let mut joint = -10 + (row as i32 * 17) % long;
        while joint < ROOM_WIDE as i32 + 10 {
            at.fill(joint, pair[0], 1, pair[1] - pair[0], [58, 42, 34]);
            joint += long;
        }
        // The mat: woven in bands of colour, wider towards the front.
        let bands: [Rgb; 4] = [[196, 62, 64], [236, 196, 96], [52, 104, 176], [240, 234, 214]];
        for y in pair[0].max(62)..pair[1].min(75) {
            let spread = y - 62;
            for x in 46 - spread..92 + spread {
                let weave = (x + 2 * y).rem_euclid(12) / 3;
                let edge = y == 62 || y == 74 || x == 46 - spread || x == 91 + spread;
                at.dot(x, y, if edge { [240, 234, 214] } else { bands[weave as usize] });
            }
        }
    }
    {
        // The light of the day lies on the floor under the window.
        let mut at = Brush {
            picture: &mut picture,
            aside: moved(3.0),
            within: whole,
            dim: 1.0,
        };
        if night < 0.5 {
            for y in SKIRTING..70 {
                let lean = (y - SKIRTING) / 2;
                for x in 16 + lean..50 + lean {
                    at.wash(x, y, [255, 240, 200], 0.1 * (1.0 - 2.0 * night));
                }
            }
        }
    }

    // ------------------------------------------------------------ what stands in the room
    // Each thing with the row its foot is on: what stands further back is painted first.
    let (feet_x, feet_y) = (kisla.x.round() as i32, kisla.y.round() as i32);
    let depth = |y: i32| moved(2.0 + 3.2 * (y - SKIRTING) as f32 / 32.0);
    let mut order: Vec<(i32, u8)> = vec![(66, 0), (66, 1), (68, 2), (77, 3), (feet_y, 4)];
    order.sort();
    for (foot, what) in order {
        let mut at = Brush {
            picture: &mut picture,
            aside: depth(foot),
            within: whole,
            dim,
        };
        match what {
            0 => {
                // The desk, with the computer on it, a cup and some paper.
                at.fill(4, 53, 36, 3, [150, 108, 72]);
                at.fill(4, 56, 36, 7, [112, 78, 52]);
                at.fill(6, 63, 2, 3, [84, 58, 40]);
                at.fill(36, 63, 2, 3, [84, 58, 40]);
                at.fill(24, 57, 14, 5, [96, 66, 44]);
                at.fill(30, 59, 3, 1, [196, 160, 100]);
                at.fill(13, 51, 14, 2, [150, 158, 176]);
                at.fill(14, 42, 12, 9, [112, 120, 142]);
                at.fill(31, 49, 3, 4, [240, 240, 244]);
                at.fill(34, 50, 1, 2, [240, 240, 244]);
                at.fill(6, 51, 5, 2, [236, 238, 244]);
            }
            1 => {
                // The bench: an oscilloscope, a soldering iron in its stand, a breadboard,
                // a lamp that is lit while a circuit runs, and a lamp to see by.
                at.fill(86, 52, 48, 3, [150, 108, 72]);
                at.fill(86, 55, 48, 8, [112, 78, 52]);
                at.fill(88, 63, 2, 3, [84, 58, 40]);
                at.fill(130, 63, 2, 3, [84, 58, 40]);
                at.fill(92, 57, 16, 4, [96, 66, 44]);
                at.fill(99, 58, 2, 1, [196, 160, 100]);
                at.fill(89, 39, 17, 13, [58, 64, 84]);
                at.fill(90, 40, 15, 1, [112, 120, 142]);
                at.fill(103, 44, 2, 2, [190, 198, 214]);
                at.fill(103, 48, 2, 2, [246, 142, 52]);
                at.fill(108, 49, 3, 3, [112, 120, 142]);
                at.fill(109, 44, 1, 5, [246, 142, 52]);
                at.fill(109, 42, 1, 2, [190, 198, 214]);
                at.fill(112, 50, 11, 2, [240, 240, 244]);
                for (hole, color) in [[222, 52, 60], [40, 180, 130], [255, 196, 60], [40, 86, 200]].into_iter().enumerate() {
                    at.fill(113 + hole as i32 * 2, 48, 1, 2, color);
                }
                at.fill(129, 51, 4, 1, [58, 64, 84]);
                at.fill(131, 41, 1, 10, [112, 120, 142]);
                at.fill(126, 40, 6, 1, [112, 120, 142]);
                at.fill(124, 41, 5, 2, [58, 64, 84]);
            }
            2 => {
                // A stool, beside the desk.
                at.fill(43, 61, 8, 2, [150, 108, 72]);
                at.fill(44, 63, 1, 5, [84, 58, 40]);
                at.fill(49, 63, 1, 5, [84, 58, 40]);
                at.fill(44, 65, 6, 1, [84, 58, 40]);
            }
            3 => {
                // A box of parts on the floor.
                at.fill(120, 70, 12, 7, [176, 132, 84]);
                at.fill(120, 70, 12, 1, [206, 164, 112]);
                at.fill(123, 67, 1, 3, [190, 198, 214]);
                at.fill(126, 66, 2, 4, [222, 52, 60]);
                at.fill(129, 68, 1, 2, [255, 196, 60]);
            }
            _ => {
                // Kisla, and the shadow under her feet.
                for dx in -6i32..7 {
                    for dy in 0..2 {
                        if dx.abs() + dy * 2 < 7 {
                            at.wash(feet_x + dx, feet_y + dy, [10, 8, 14], 0.4);
                        }
                    }
                }
                let sprite = Sprite::of(pose);
                for (row, cells) in sprite.cells.iter().enumerate() {
                    for (column, key) in cells.iter().enumerate() {
                        if let Some(color) = ink(*key) {
                            at.dot(
                                feet_x - MIDDLE + column as i32,
                                feet_y - (HIGH as i32 - 1) + row as i32,
                                color,
                            );
                        }
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------ what is nearest
    {
        // A plant in the corner, large because it is close, and a lamp that hangs from
        // the ceiling and swings a little.
        let mut at = Brush {
            picture: &mut picture,
            aside: moved(7.0),
            within: whole,
            dim,
        };
        at.fill(-2, 72, 12, 8, [176, 98, 60]);
        at.fill(-3, 71, 14, 2, [206, 122, 78]);
        for (leaf, (dx, dy, long)) in [(0, -12, 13), (3, -18, 18), (7, -13, 14), (-3, -8, 9), (10, -8, 9), (5, -22, 6)].into_iter().enumerate() {
            let green = if leaf % 2 == 0 { [38, 150, 96] } else { [24, 110, 74] };
            for step in 0..long {
                let lean = ((step as f32) * 0.22 * if leaf % 2 == 0 { 1.0 } else { -1.0 }).round() as i32;
                let wide = if step < 2 || step > long - 3 { 1 } else { 3 };
                at.fill(3 + dx + lean, 71 + dy + step, wide, 1, green);
            }
        }
        let swing = (1.2 * (time * 1.1).sin()).round() as i32;
        at.fill(110, 0, 1, 5, [58, 64, 84]);
        at.fill(106 + swing, 5, 9, 2, [58, 64, 84]);
        at.fill(105 + swing, 7, 11, 1, [84, 92, 116]);
    }

    // ------------------------------------------------------------ what gives light
    {
        let mut at = Brush {
            picture: &mut picture,
            aside: depth(66),
            within: whole,
            dim: 1.0,
        };
        // The screen of the computer: a program, when one is being written.
        at.fill(15, 43, 10, 7, [24, 30, 50]);
        if look.coding {
            for (line, long) in [6, 4, 7, 3, 5].into_iter().enumerate() {
                let typed = if line == 4 { (tick % 6) as i32 } else { long };
                at.fill(16 + i32::from(line % 3 > 0), 44 + line as i32, typed.min(long), 1, if line % 2 == 0 { [120, 214, 255] } else { [40, 214, 150] });
            }
        } else {
            at.fill(15, 43, 10, 7, [70, 124, 204]);
            at.fill(18, 45, 4, 1, [246, 246, 248]);
            at.fill(19, 47, 2, 1, [255, 196, 60]);
        }
        // The oscilloscope: what the one in the application shows.
        at.fill(91, 42, 11, 8, [8, 22, 18]);
        for (step, value) in look.trace.iter().enumerate() {
            let y = 46.0 - 3.0 * value.clamp(-1.0, 1.0);
            at.dot(91 + step as i32, y.round() as i32, [60, 236, 160]);
        }
        at.dot(101, (46.0 - 3.0 * look.trace[9].clamp(-1.0, 1.0)).round() as i32, [60, 236, 160]);
        // The lamp that tells how the circuit is: green while it runs, red when
        // something is wrong, dark when it is held.
        let lamp = if look.trouble {
            Some([255, 70, 70])
        } else if look.running {
            Some([60, 236, 160])
        } else {
            None
        };
        at.fill(125, 49, 2, 2, lamp.unwrap_or([52, 58, 76]));
        if let Some(color) = lamp {
            for (dx, dy) in [(-1, 0), (2, 0), (0, -1), (1, -1), (-1, 1), (2, 1)] {
                at.wash(125 + dx, 49 + dy, color, 0.35);
            }
        }
        // The tip of the soldering iron glows.
        at.dot(109, 41, [255, 150, 70]);
        // At night the lamps are on: the one on the bench, and the one that hangs.
        if night > 0.3 {
            at.fill(125, 43, 3, 1, [255, 240, 190]);
            for y in 44..53 {
                let spread = (y - 43) / 2;
                for x in 124 - spread..129 + spread {
                    at.wash(x, y, [255, 226, 150], 0.16 * night);
                }
            }
            at.aside = moved(7.0);
            let swing = (1.2 * (time * 1.1).sin()).round() as i32;
            at.fill(107 + swing, 8, 7, 1, [255, 240, 190]);
            at.aside = moved(3.0);
            for y in 9..76 {
                let spread = 3 + (y - 9) / 3;
                for x in 110 - spread..111 + spread {
                    at.wash(x + swing, y, [255, 226, 150], 0.075 * night * (1.0 - (y - 9) as f32 / 90.0));
                }
            }
        }
    }

    // The corners are a little darker, as the corners of rooms are.
    for y in 0..ROOM_HIGH {
        for x in 0..ROOM_WIDE {
            let across = (x as f32 / (ROOM_WIDE - 1) as f32 - 0.5).abs() * 2.0;
            let down = (y as f32 / (ROOM_HIGH - 1) as f32 - 0.5).abs() * 2.0;
            let far = (across.powi(3) + down.powi(3)) * 0.5;
            if far > 0.25 {
                let pixel = &mut picture.pixels[y * ROOM_WIDE + x];
                let dark = blend([pixel[0], pixel[1], pixel[2]], [6, 6, 12], (far - 0.25) * 0.7);
                *pixel = [dark[0], dark[1], dark[2], 255];
            }
        }
    }
    picture
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mind::Event;

    #[test]
    fn the_room_is_painted_whole_at_every_hour_and_from_either_side() {
        let mut kisla = Kisla::new();
        kisla.notice(Event::Hello);
        for step in 0..120 {
            kisla.tick(0.1);
            let look = Look {
                hour: step as f32 / 5.0,
                december: step % 2 == 0,
                pan: (step as f32 / 60.0) - 1.0,
                time: step as f64 * 0.1,
                board: [Board::Formula, Board::Wave, Board::Check, Board::Question, Board::Loop, Board::Code, Board::Chart, Board::Blank][step % 8],
                coding: step % 3 == 0,
                prizes: step as u32 % 9,
                books: step as u32,
                ..Look::default()
            };
            let picture = paint(&look, &kisla, &kisla.pose(None));
            assert_eq!(picture.pixels.len(), ROOM_WIDE * ROOM_HIGH);
            // Nothing is left black: the wall and the floor reach the edges however far
            // they are moved aside.
            assert!(picture.pixels.iter().all(|pixel| pixel[0] as u32 + pixel[1] as u32 + pixel[2] as u32 > 0));
        }
    }

    #[test]
    fn it_is_darker_at_night_and_she_is_in_it() {
        let kisla = {
            let mut kisla = Kisla::new();
            for _ in 0..200 {
                kisla.tick(0.05);
            }
            kisla
        };
        let sum = |hour: f32| -> u64 {
            let look = Look { hour, ..Look::default() };
            paint(&look, &kisla, &kisla.pose(None))
                .pixels
                .iter()
                .map(|pixel| u64::from(pixel[0]) + u64::from(pixel[1]) + u64::from(pixel[2]))
                .sum()
        };
        assert!(sum(23.0) < sum(12.0));
        // The white of her blouse is somewhere in the picture.
        let look = Look::default();
        let picture = paint(&look, &kisla, &kisla.pose(None));
        assert!(picture.pixels.iter().any(|pixel| pixel[..3] == [246, 246, 248]));
    }
}
