//! The opening: a circuit is made, and it switches the lab on.
//!
//! The mark is there in the dark, unlit, in a pool of light with dust drifting in it. A tray
//! of parts comes up, and a pointer makes a circuit round the mark, as a student does on the
//! bench: it takes a battery out of the tray, and on the way to its place the thing itself
//! turns into the sign that stands for it in a drawing of a circuit; it draws a wire from the
//! battery to one end of the mark, fetches a key, draws a wire from the other end of the mark
//! to it, and closes the loop along the foot. Then it presses the key: dash, dot, dash, the
//! letter K in Morse code, and is heard. While the key is down current runs round the loop,
//! the mark lights stroke by stroke, and inside the loop what the key sends is drawn as an
//! oscilloscope draws it. The last time the key stays down, and the spark jumps: a wave goes
//! out through the grid of the bench, and from the two top corners of the loop a circuit
//! draws itself across the whole screen. Traces run out to the edges, turn their corners, and
//! end in pads, in chips, in lights, and in parts as they look: capacitors, coils, displays,
//! an antenna that begins to send. Behind it a second, fainter circuit draws itself, further
//! away, and the whole of it comes slowly nearer, the near circuit faster than the far one,
//! as things do that have depth. The K that was keyed is the first letter of the name, and
//! the rest of the name follows it inside the loop with a glint passing over it; then who
//! made it, and a line that fills while the simulator starts.
//! (The 3D bench is made ready before any of this, in the dark: that work stops everything
//! for a second, and a second lost out of the middle of the opening would be seen.)
//! Then the words go, a ring of light widens from the mark and wipes the circuit away, the
//! application is behind it, and the mark travels up to its place in the top bar. A click or
//! a key cuts it short.

use crate::about::CREATOR;
use crate::app::App;
use crate::figures::{self, Glyph};
use crate::icons::{self, Icon};
use crate::mascot;
use crate::sound::{Sound, MORSE_UNIT};
use crate::theme;
use egui::{Align2, Color32, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind};

/// When the tray of parts comes up, in seconds from the first frame.
const TRAY: f64 = 0.15;
/// When the pointer takes the battery out of the tray, and when it puts it down in its place.
const BATTERY: (f64, f64) = (0.72, 1.08);
/// The same for the key.
const SWITCH: (f64, f64) = (1.88, 2.24);
/// The three wires of the loop: when the pointer starts each, and when it has drawn it. The
/// first goes from the battery to the mark, the second from the mark to the key, and the
/// third from the key back to the battery.
const WIRES: [(f64, f64); 3] = [(1.20, 1.52), (2.36, 2.66), (2.74, 3.22)];
/// When the pointer starts to key the mark in: the loop is whole by then.
const KEY: f64 = 3.58;
/// When the mark has been sent: nine units later. The key stays down, and the spark jumps.
const SENT: f64 = KEY + 9.0 * MORSE_UNIT;
/// When the rest of the name follows its first letter, which comes with the spark.
const NAME: f64 = SENT + 0.30;
const TAGLINE: f64 = SENT + 0.95;
/// When Kisla comes to say hello: the name is there by then.
const GUIDE: f64 = NAME + 0.85;
const CREDIT: f64 = SENT + 1.3;
/// The earliest the opening ends by itself.
const READY: f64 = SENT + 2.6;
/// How long the way out takes: the words go, the ring widens, the mark travels to the top
/// bar.
const LEAVE: f64 = 1.05;
/// How fast a trace draws itself, in points a second.
const SPEED: f32 = 1150.0;

/// The loop the pointer makes, measured in units of the mark, which is nine of them wide: how
/// far its sides stand from the ends of the mark, how far below the mark its foot runs, and
/// how far below the mark the battery and the key stand in its sides. The name has its place
/// inside.
const SIDE: f32 = 3.4;
const FOOT: f32 = 8.4;
const PARTS: f32 = 4.2;
/// How far the outer plates of the battery are from its middle, and the contacts of the key
/// from its middle, in the same units.
const PLATES: f32 = 0.72;
const CONTACTS: f32 = 1.05;

/// The tray the pointer takes its parts from: what is in it, from left to right. The battery
/// is the first and the key the last.
const TRAY_PARTS: [Glyph; 7] = [
    Glyph::CellAa,
    Glyph::ResistorAxial,
    Glyph::CapCeramic,
    Glyph::Led,
    Glyph::CoilAxial,
    Glyph::NanoBoard,
    Glyph::ToggleSwitch,
];
/// The tray in the units of the mark: how large a place of it is, how far the places are
/// apart, how high a part in it is drawn, and how far below the foot of the loop it stands.
const TILE: f32 = 2.7;
const TILE_GAP: f32 = 0.36;
const GLYPH: f32 = 1.34;
const TRAY_BELOW: f32 = 3.5;

/// Parts that stand on their legs: a trace that ends going up ends in one of these.
const STANDING: [Glyph; 8] = [
    Glyph::CapElectrolytic,
    Glyph::Whip,
    Glyph::CapCeramic,
    Glyph::Led,
    Glyph::Trimmer,
    Glyph::CapFilm,
    Glyph::CrystalCan,
    Glyph::Relay,
];
/// Parts with a lead at either end: for a trace that ends going sideways.
const LYING: [Glyph; 4] = [
    Glyph::ResistorAxial,
    Glyph::CoilAxial,
    Glyph::DiodeGlass,
    Glyph::LiIon,
];
/// Boards, and what has no legs to stand on: for a trace that ends going down.
const HANGING: [Glyph; 5] = [
    Glyph::OledModule,
    Glyph::SevenSegment,
    Glyph::NanoBoard,
    Glyph::Lcd,
    Glyph::CoinCell,
];

/// The colour of the light that current gives: of a spark, of a pulse on a trace.
const WARM: Color32 = Color32::from_rgb(255, 224, 140);

/// What a trace ends in.
#[derive(Clone, Copy, PartialEq)]
enum End {
    /// A round pad.
    Pad,
    /// A small chip with its legs.
    Chip,
    /// An LED, which lights when the trace reaches it.
    Led,
    /// A part as it looks.
    Part(Glyph),
}

/// A trace of the circuit that draws itself: its corners, how long it is, when it starts to
/// draw and what it ends in.
struct Trace {
    points: Vec<Pos2>,
    length: f32,
    start: f32,
    end: End,
}

#[derive(Default)]
pub struct Intro {
    /// Whether the opening is played in this run at all.
    pub wanted: bool,
    started: Option<f64>,
    leaving: Option<f64>,
    pub finished: bool,
    /// The circuit, and the size of the screen it was laid out for: when the window grows
    /// to fill the screen, a moment after it opens, the circuit is laid out again.
    traces: Vec<Trace>,
    /// A second circuit behind the first, fainter: it gives the first one depth.
    far: Vec<Trace>,
    laid_for: egui::Vec2,
    /// The sparks that fly when the mark has been sent: direction, speed and length of life.
    sparks: Vec<(f32, f32, f32)>,
    /// The dust in the light: where each speck is, across and down the screen as shares of
    /// it, how near it is, and what sets it apart from the others.
    dust: Vec<[f32; 4]>,
    /// A moment the opening is held at, in seconds from its start, for a picture of it to be
    /// taken: a script asks for that.
    pub held: Option<f64>,
    /// The 3D bench has been made ready, in the dark before the opening begins; and how
    /// many frames of that dark there have been.
    prepared: bool,
    frames: u32,
}

impl Intro {
    pub fn new(wanted: bool) -> Self {
        Self {
            wanted,
            finished: !wanted,
            ..Self::default()
        }
    }

    /// Whether the opening is still on the screen.
    pub fn showing(&self) -> bool {
        self.wanted && !self.finished
    }
}

fn fade(now: f64, from: f64, seconds: f64) -> f32 {
    theme::ease_out(((now - from) / seconds) as f32)
}

fn in_out(amount: f32) -> f32 {
    let amount = amount.clamp(0.0, 1.0);
    amount * amount * (3.0 - 2.0 * amount)
}

/// Numbers that look thrown but are the same every time, so that the opening is.
struct Dice(u32);

impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / 16_777_216.0
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.roll()
    }

    fn one_of(&mut self, things: &[Glyph]) -> Glyph {
        things[((self.roll() * things.len() as f32) as usize).min(things.len() - 1)]
    }
}

fn length_of(points: &[Pos2]) -> f32 {
    points.windows(2).map(|pair| (pair[1] - pair[0]).length()).sum()
}

/// Where a circuit is laid out.
struct Ground {
    /// From this far to either side of `home` a trunk runs to the edge of the screen.
    home: Pos2,
    reach: f32,
    /// How far a branch may go up, and down.
    room: [f32; 2],
    /// The first branch leaves a trunk at least this far along it.
    clear: f32,
    /// Where no branch may end: the loop the pointer made, with the name inside it.
    kept: Rect,
    /// Whether a branch that goes up may end in a part, and one that goes down: where there
    /// is little room a branch ends in something small.
    parts: [bool; 2],
    /// What makes one circuit differ from another.
    seed: u32,
}

/// A circuit: a trunk runs from either side of the middle to the edge of the screen, and
/// branches leave it up and down, each with a bend or two, as traces on a board have.
fn lay_out(screen: Rect, ground: &Ground) -> Vec<Trace> {
    let Ground {
        home,
        reach,
        room,
        clear,
        kept,
        parts,
        seed,
    } = *ground;
    let mut dice = Dice(seed);
    let mut traces = Vec::new();
    for side in [-1.0f32, 1.0] {
        let from = Pos2::new(home.x + side * reach, home.y);
        let edge = if side < 0.0 { screen.left() - 4.0 } else { screen.right() + 4.0 };
        let trunk = vec![from, Pos2::new(edge, home.y)];
        traces.push(Trace {
            length: length_of(&trunk),
            points: trunk,
            start: 0.0,
            end: End::Pad,
        });
        let mut along = clear + dice.between(26.0, 60.0);
        let mut up = dice.roll() < 0.5;
        // Where only one side has room for parts, more of the branches go to that side.
        let lean = match parts {
            [true, false] => Some(true),
            [false, true] => Some(false),
            _ => None,
        };
        while along < (edge - from.x).abs() - 30.0 {
            let x = from.x + side * along;
            let vertical = if up { -1.0 } else { 1.0 };
            let room = if up { room[0] } else { room[1] };
            let slant = dice.between(14.0, 34.0);
            let rise = dice.between(0.22, 0.95) * (room - slant).max(30.0);
            let mut points = vec![
                Pos2::new(x, home.y),
                Pos2::new(x + side * slant, home.y + vertical * slant),
                Pos2::new(x + side * slant, home.y + vertical * (slant + rise)),
            ];
            // Half of them turn once more and run on sideways.
            if dice.roll() < 0.55 {
                let turn = if dice.roll() < 0.5 { side } else { -side };
                let jog = dice.between(12.0, 26.0);
                let run = dice.between(24.0, 120.0);
                let last = points[2];
                let turned = [
                    Pos2::new(last.x + turn * jog, last.y + vertical * jog),
                    Pos2::new(last.x + turn * (jog + run), last.y + vertical * jog),
                ];
                // But not into the room that is kept.
                if !turned.iter().any(|point| kept.contains(*point)) {
                    points.extend(turned);
                }
            }
            // What it ends in. A part that stands on legs goes on a trace that comes up to
            // it, one with a lead at either end on a trace that runs sideways, and a board
            // hangs from a trace that comes down.
            let thrown = dice.roll();
            let roomy = parts[usize::from(!up)];
            let end = if thrown < 0.1 || (!roomy && thrown < 0.5) {
                End::Led
            } else if thrown < 0.2 && roomy {
                End::Chip
            } else if thrown < 0.86 && roomy {
                End::Part(if points.len() > 3 {
                    dice.one_of(&LYING)
                } else if up {
                    dice.one_of(&STANDING)
                } else {
                    dice.one_of(&HANGING)
                })
            } else {
                End::Pad
            };
            traces.push(Trace {
                length: length_of(&points),
                points,
                // It leaves the trunk when the trunk has got that far.
                start: along / SPEED,
                end,
            });
            along += dice.between(44.0, 104.0);
            up = match lean {
                Some(side) if dice.roll() < 0.3 => side,
                _ if dice.roll() < 0.75 => !up,
                _ => up,
            };
        }
    }
    traces
}

/// The first `shown` points of the length of a line: its corners as far as that, and which
/// way it is heading where it stops.
fn part_of(points: &[Pos2], shown: f32) -> Option<(Vec<Pos2>, egui::Vec2)> {
    if shown <= 0.0 || points.len() < 2 {
        return None;
    }
    let mut left = shown;
    let mut drawn = vec![points[0]];
    let mut heading = egui::vec2(1.0, 0.0);
    for pair in points.windows(2) {
        let piece = pair[1] - pair[0];
        let length = piece.length();
        if length <= 0.0 {
            continue;
        }
        heading = piece / length;
        if left >= length {
            drawn.push(pair[1]);
            left -= length;
        } else {
            drawn.push(pair[0] + heading * left);
            break;
        }
    }
    Some((drawn, heading))
}

/// The stretch of a line between two distances along it.
fn stretch_of(points: &[Pos2], from: f32, to: f32) -> Vec<Pos2> {
    let mut stretch = Vec::new();
    let mut start = 0.0f32;
    for pair in points.windows(2) {
        let piece = pair[1] - pair[0];
        let length = piece.length();
        let end = start + length;
        if length > 0.0 && end >= from && start <= to {
            if stretch.is_empty() {
                stretch.push(pair[0] + piece * ((from - start) / length).clamp(0.0, 1.0));
            }
            stretch.push(pair[0] + piece * ((to - start) / length).clamp(0.0, 1.0));
        }
        start = end;
    }
    stretch
}

/// Draws the first `shown` points of a trace's length. Returns where it has got to, and
/// which way it was heading there.
fn draw_part(painter: &Painter, points: &[Pos2], shown: f32, stroke: Stroke) -> Option<(Pos2, egui::Vec2)> {
    let (drawn, heading) = part_of(points, shown)?;
    let head = *drawn.last()?;
    painter.add(Shape::line(drawn, stroke));
    Some((head, heading))
}

/// The point a given way along a line.
fn point_at(points: &[Pos2], along: f32) -> Pos2 {
    let mut left = along.max(0.0);
    for pair in points.windows(2) {
        let piece = pair[1] - pair[0];
        let length = piece.length();
        if length > 0.0 && left <= length {
            return pair[0] + piece * (left / length);
        }
        left -= length;
    }
    points[points.len() - 1]
}

/// Where something is that goes from stop to stop, each with its time: it sets off gently
/// and arrives gently.
fn travel(stops: &[(f64, Pos2)], now: f64) -> Pos2 {
    let mut at = stops[0].1;
    for pair in stops.windows(2) {
        let ((from, start), (to, end)) = (pair[0], pair[1]);
        if now >= from {
            at = start + (end - start) * in_out(((now - from) / (to - from).max(1e-6)) as f32);
        }
    }
    at
}

/// The stretches of a line that lie outside a circle: what the widening ring has not wiped
/// away yet.
fn outside(points: &[Pos2], center: Pos2, radius: f32) -> Vec<Vec<Pos2>> {
    if radius <= 0.0 {
        return vec![points.to_vec()];
    }
    let mut runs = Vec::new();
    let mut run: Vec<Pos2> = Vec::new();
    for pair in points.windows(2) {
        let pieces = ((pair[1] - pair[0]).length() / 9.0).ceil().max(1.0) as usize;
        for piece in 0..=pieces {
            let at = pair[0] + (pair[1] - pair[0]) * (piece as f32 / pieces as f32);
            if (at - center).length() >= radius {
                run.push(at);
            } else if run.len() > 1 {
                runs.push(std::mem::take(&mut run));
            } else {
                run.clear();
            }
        }
    }
    if run.len() > 1 {
        runs.push(run);
    }
    runs
}

/// A piece of a circle, from one angle to another.
fn arc(painter: &Painter, center: Pos2, radius: f32, from: f32, to: f32, stroke: Stroke) {
    let points: Vec<Pos2> = (0..=12)
        .map(|step| from + (to - from) * step as f32 / 12.0)
        .map(|angle| center + radius * egui::vec2(angle.cos(), angle.sin()))
        .collect();
    painter.add(Shape::line(points, stroke));
}

/// How a layer of the circuit is drawn.
struct Layer {
    /// Everything is this much larger, about the mark: the circuit comes nearer.
    scale: f32,
    /// Seconds since the spark jumped.
    since: f32,
    /// How much of it is still there: it fades at the very end.
    there: f32,
    /// What the widening ring has wiped away already: everything nearer the mark than this.
    wiped: f32,
    /// The layer behind: fainter, thinner, and with small ends.
    behind: bool,
    /// A ninth of the width of the mark: parts are drawn to that measure.
    unit: f32,
}

/// Draws a layer of the circuit, as far as it has drawn itself by now.
fn circuit(painter: &Painter, traces: &[Trace], home: Pos2, layer: &Layer) {
    let Layer {
        scale,
        since,
        there,
        wiped,
        behind,
        unit,
    } = *layer;
    let copper = if behind {
        Color32::from_rgb(50, 50, 58)
    } else {
        Color32::from_rgb(92, 92, 102)
    };
    let width = if behind { 1.0 } else { 1.3 };
    let gone = |at: Pos2| (at - home).length() < wiped;
    for trace in traces {
        let points: Vec<Pos2> = trace.points.iter().map(|point| home + (*point - home) * scale).collect();
        let length = trace.length * scale;
        let shown = (since - trace.start) * SPEED;
        if shown <= 0.0 {
            continue;
        }
        let whole = shown >= length;
        let stroke = Stroke::new(width, theme::with_alpha(copper, 0.9 * there));
        let (head, heading) = if wiped <= 0.0 {
            match draw_part(painter, &points, shown, stroke) {
                Some(end) => end,
                None => continue,
            }
        } else {
            // On the way out every trace is whole, and the ring is wiping it away.
            for run in outside(&points, home, wiped) {
                painter.add(Shape::line(run, stroke));
            }
            let last = points[points.len() - 1];
            let before = points[points.len() - 2];
            (last, (last - before).normalized())
        };
        if !whole {
            // The head of a trace that is still drawing: a point of light.
            theme::glow(painter, head, if behind { 6.0 } else { 11.0 }, theme::GOLD, if behind { 0.3 } else { 0.7 } * there);
            painter.circle_filled(
                head,
                if behind { 1.2 } else { 1.9 },
                theme::with_alpha(Color32::from_rgb(255, 236, 170), if behind { 0.5 } else { 1.0 } * there),
            );
            continue;
        }
        let settled = ((shown - length) / SPEED / 0.25).min(1.0);
        let pop = theme::ease_out_back(settled);
        if gone(head) {
            continue;
        }
        if behind {
            // Far away, an end is a dot, and a light a dim one.
            let lit = trace.end == End::Led;
            painter.circle_filled(
                head,
                2.2 * pop,
                theme::with_alpha(if lit { Color32::from_rgb(150, 105, 22) } else { copper }, there),
            );
        } else {
            match trace.end {
                End::Pad => {
                    painter.circle_filled(head, 3.6 * pop, theme::with_alpha(theme::CANVAS, there));
                    painter.circle_stroke(head, 3.6 * pop, Stroke::new(1.3, theme::with_alpha(copper, there)));
                }
                End::Chip => {
                    let across = egui::vec2(-heading.y, heading.x);
                    let middle = head + heading * 9.0 * pop;
                    let corners = [
                        middle - heading * 9.0 * pop - across * 12.0 * pop,
                        middle + heading * 9.0 * pop - across * 12.0 * pop,
                        middle + heading * 9.0 * pop + across * 12.0 * pop,
                        middle - heading * 9.0 * pop + across * 12.0 * pop,
                    ];
                    painter.add(Shape::convex_polygon(
                        corners.to_vec(),
                        theme::with_alpha(Color32::from_rgb(30, 30, 37), there),
                        Stroke::new(1.3, theme::with_alpha(copper, there)),
                    ));
                    // The dot that says which of its legs is the first.
                    painter.circle_filled(
                        middle - heading * 5.0 * pop - across * 8.0 * pop,
                        1.5 * pop,
                        theme::with_alpha(copper, there),
                    );
                    for leg in [-7.0f32, 0.0, 7.0] {
                        for far in [-1.0f32, 1.0] {
                            let root = middle + across * leg * pop + heading * 9.0 * pop * far;
                            if far < 0.0 && leg == 0.0 {
                                continue;
                            }
                            painter.line_segment(
                                [root, root + heading * 5.0 * far * pop],
                                Stroke::new(1.3, theme::with_alpha(copper, there)),
                            );
                        }
                    }
                }
                End::Led => {
                    // It lights, and stays lit, flickering a little as a spark does.
                    let lit = settled * (0.82 + 0.18 * ((since * 9.0 + trace.start * 40.0).sin()));
                    theme::glow(painter, head, 22.0, theme::GOLD, 0.55 * lit * there);
                    painter.circle_filled(head, 4.2 * pop, theme::with_alpha(theme::GOLD, there));
                    painter.circle_filled(
                        head - egui::vec2(1.2, 1.2),
                        1.4 * pop,
                        theme::with_alpha(Color32::from_rgb(255, 244, 200), lit * there),
                    );
                }
                End::Part(kind) => {
                    let size = 1.8 * unit * scale * pop;
                    // It has just come: a ring of light widens round it and is gone.
                    let age = (shown - length) / SPEED / 0.4;
                    if age < 1.0 {
                        painter.circle_stroke(
                            head + heading * 0.5 * size,
                            size * (0.45 + 0.6 * theme::ease_out(age)),
                            Stroke::new(1.4, theme::with_alpha(theme::GOLD, 0.7 * (1.0 - age) * there)),
                        );
                    }
                    // Where the middle of the part is: one with legs stands on the end of
                    // its trace, one with a lead at either end lies along it, and a board
                    // hangs from it.
                    let reach = if heading.y.abs() > 0.5 { 0.5 } else { 0.9 };
                    let middle = head + heading * reach * size;
                    painter.line_segment([head, middle], stroke);
                    painter.circle_filled(head, 2.4 * pop, theme::with_alpha(copper, there));
                    figures::glyph_at(painter, kind, middle, size, settled * there);
                    if kind == Glyph::Whip {
                        // An antenna sends: rings go out from its top.
                        let top = middle - egui::vec2(0.0, 0.5 * size);
                        for ring in 0..3 {
                            let out = (since * 0.75 + ring as f32 / 3.0 + trace.start).fract();
                            let stroke = Stroke::new(
                                1.4,
                                theme::with_alpha(theme::GOLD, 0.6 * (1.0 - out) * settled * there),
                            );
                            let radius = size * (0.2 + 0.85 * out);
                            arc(painter, top, radius, -0.75, 0.75, stroke);
                            arc(painter, top, radius, std::f32::consts::PI - 0.75, std::f32::consts::PI + 0.75, stroke);
                        }
                    }
                }
            }
        }
        // Current: a pulse of light runs out along every finished trace, again and again.
        let lap = length + 260.0;
        let run = ((since - trace.start) * 330.0 + trace.start * 900.0).rem_euclid(lap);
        if run < length {
            let at = point_at(&points, run);
            if !gone(at) {
                let bright = if behind { 0.4 } else { 1.0 } * there;
                painter.circle_filled(at, if behind { 2.2 } else { 3.2 }, theme::with_alpha(theme::GOLD, 0.2 * bright));
                painter.circle_filled(
                    at,
                    if behind { 1.0 } else { 1.5 },
                    theme::with_alpha(Color32::from_rgb(255, 232, 150), 0.95 * bright),
                );
            }
        }
    }
}

/// How far down the key is at a moment, from 0 to 1. The pointer presses it for the dash, the
/// dot and the dash of the letter K, and the last time it stays down: the circuit is on.
fn pressed(now: f64) -> f32 {
    let at = now - KEY;
    let mut down = 0.0f64;
    for (from, to) in [(0.0, 3.0), (4.0, 5.0), (6.0, f64::INFINITY)] {
        let closing = ((at - from * MORSE_UNIT) / 0.03).clamp(0.0, 1.0);
        let opening = ((at - to * MORSE_UNIT) / 0.045).clamp(0.0, 1.0);
        down = down.max(closing * (1.0 - opening));
    }
    down as f32
}

/// The circuit the pointer makes round the mark: a battery, a key, and the three wires that
/// join them and the mark into one loop; and the tray the parts come out of.
struct Made {
    /// A ninth of the width of the mark: everything here is measured in it.
    unit: f32,
    battery: Pos2,
    key: Pos2,
    wires: [Vec<Pos2>; 3],
    /// How far to either side of the mark the top corners of the loop are: the rest of the
    /// circuit sets out from them.
    reach: f32,
    /// The room the loop takes, with the name inside it.
    room: Rect,
    /// The middle of the tray.
    tray: Pos2,
}

impl Made {
    fn new(home: Pos2, width: f32) -> Self {
        let unit = width / 9.0;
        let half = 0.5 * width;
        let side = half + SIDE * unit;
        // A corner of the loop is cut off, as the corner of a trace is.
        let bend = 0.5 * unit;
        let (left, right) = (home.x - side, home.x + side);
        let foot = home.y + FOOT * unit;
        let battery = Pos2::new(left, home.y + PARTS * unit);
        let key = Pos2::new(right, home.y + PARTS * unit);
        Self {
            unit,
            battery,
            key,
            wires: [
                // From the positive end of the battery up, and across into the left end of
                // the mark.
                vec![
                    battery - egui::vec2(0.0, PLATES * unit),
                    Pos2::new(left, home.y + bend),
                    Pos2::new(left + bend, home.y),
                    Pos2::new(home.x - half + 0.5 * unit, home.y),
                ],
                // Out of the right end of the mark, across, and down to the key.
                vec![
                    Pos2::new(home.x + half - 0.5 * unit, home.y),
                    Pos2::new(right - bend, home.y),
                    Pos2::new(right, home.y + bend),
                    key - egui::vec2(0.0, CONTACTS * unit),
                ],
                // From the key down, back along the foot, and up to the negative end of the
                // battery.
                vec![
                    key + egui::vec2(0.0, CONTACTS * unit),
                    Pos2::new(right, foot - bend),
                    Pos2::new(right - bend, foot),
                    Pos2::new(left + bend, foot),
                    Pos2::new(left, foot - bend),
                    battery + egui::vec2(0.0, PLATES * unit),
                ],
            ],
            reach: side - bend,
            room: Rect::from_min_max(Pos2::new(left, home.y), Pos2::new(right, foot)).expand(1.5 * unit),
            tray: Pos2::new(home.x, foot + TRAY_BELOW * unit),
        }
    }

    /// A place of the tray, counted from the left.
    fn tile(&self, index: usize) -> Rect {
        let pitch = (TILE + TILE_GAP) * self.unit;
        let first = self.tray.x - 0.5 * (TRAY_PARTS.len() - 1) as f32 * pitch;
        Rect::from_center_size(
            Pos2::new(first + index as f32 * pitch, self.tray.y),
            egui::Vec2::splat(TILE * self.unit),
        )
    }

    /// Where the tip of the pointer is at a moment. It goes from one thing it does to the
    /// next, and while it draws a wire it is at the end of that wire.
    fn tip(&self, now: f64) -> Pos2 {
        let [_, _, press] = arm(self.key, self.unit, pressed(now));
        if now >= KEY - 0.08 {
            // It is on the key, and goes down with it; when the key stays down it leaves.
            return press + egui::vec2(1.5, 1.3) * self.unit * in_out(((now - SENT - 0.12) / 0.5) as f32);
        }
        for (wire, (from, to)) in self.wires.iter().zip(WIRES) {
            if (from..=to).contains(&now) {
                let drawn = in_out(((now - from) / (to - from)) as f32);
                return point_at(wire, drawn * length_of(wire));
            }
        }
        let ends = |wire: usize| (self.wires[wire][0], self.wires[wire][self.wires[wire].len() - 1]);
        let first = self.tile(0).center();
        let last = self.tile(TRAY_PARTS.len() - 1).center();
        travel(
            &[
                (0.26, first + egui::vec2(-3.6, 3.0) * self.unit),
                (BATTERY.0 - 0.1, first),
                (BATTERY.0, first),
                (BATTERY.1, self.battery),
                (BATTERY.1 + 0.03, self.battery),
                (WIRES[0].0, ends(0).0),
                (WIRES[0].1, ends(0).1),
                (WIRES[0].1 + 0.03, ends(0).1),
                (SWITCH.0 - 0.09, last),
                (SWITCH.0, last),
                (SWITCH.1, self.key),
                (SWITCH.1 + 0.03, self.key),
                (WIRES[1].0, ends(1).0),
                (WIRES[1].1, ends(1).1),
                (WIRES[2].0, ends(2).0),
                (WIRES[2].1, ends(2).1),
                (WIRES[2].1 + 0.03, ends(2).1),
                (KEY - 0.08, press),
            ],
            now,
        )
    }
}

/// The arm of a key that is `down` so far, from 0 to 1: where it is hinged, where its end is,
/// and where the pointer presses it. Open, it stands thirty degrees off the wire, outwards.
fn arm(at: Pos2, unit: f32, down: f32) -> [Pos2; 3] {
    let hinge = at + egui::vec2(0.0, CONTACTS * unit);
    let angle = 0.52 * (1.0 - down);
    let along = egui::vec2(angle.sin(), -angle.cos());
    [
        hinge,
        hinge + along * 2.0 * CONTACTS * unit,
        hinge + along * 1.3 * CONTACTS * unit,
    ]
}

/// A key standing in a wire that runs up and down: two contacts, and an arm hinged on the
/// lower one that is pressed against the upper.
fn key(painter: &Painter, at: Pos2, unit: f32, down: f32, ink: Color32) {
    let [hinge, end, _] = arm(at, unit, down);
    painter.line_segment([hinge, end], Stroke::new((0.1 * unit).max(1.8), ink));
    for contact in [hinge, at - egui::vec2(0.0, CONTACTS * unit)] {
        painter.circle_filled(contact, 0.2 * unit, theme::with_alpha(theme::CANVAS, f32::from(ink.a()) / 255.0));
        painter.circle_stroke(contact, 0.2 * unit, Stroke::new((0.075 * unit).max(1.4), ink));
    }
}

/// A battery of two cells standing in a wire that runs up and down. The long thin plate of a
/// cell is its positive side, and the upper one here: current leaves the battery upwards.
fn battery(painter: &Painter, at: Pos2, unit: f32, ink: Color32) {
    for (index, offset) in [-PLATES, -PLATES / 3.0, PLATES / 3.0, PLATES].into_iter().enumerate() {
        let positive = index % 2 == 0;
        let half = if positive { 0.95 } else { 0.5 } * unit;
        let thick = if positive { 0.085 } else { 0.2 } * unit;
        let y = at.y + offset * unit;
        painter.line_segment(
            [Pos2::new(at.x - half, y), Pos2::new(at.x + half, y)],
            Stroke::new(thick.max(1.4), ink),
        );
    }
    // The plus sign beside the positive end.
    let plus = Pos2::new(at.x - 1.5 * unit, at.y - (PLATES + 0.1) * unit);
    let reach = 0.24 * unit;
    let stroke = Stroke::new((0.07 * unit).max(1.2), ink);
    painter.line_segment([plus - egui::vec2(reach, 0.0), plus + egui::vec2(reach, 0.0)], stroke);
    painter.line_segment([plus - egui::vec2(0.0, reach), plus + egui::vec2(0.0, reach)], stroke);
}

/// A part has just been put down: a ring of light widens round it, a few sparks fly, and
/// it is gone.
fn put_down(painter: &Painter, at: Pos2, unit: f32, age: f32) {
    let age = age / 0.4;
    if !(0.0..1.0).contains(&age) {
        return;
    }
    theme::glow(painter, at, unit * (1.2 + 1.2 * age), theme::GOLD, 0.45 * (1.0 - age));
    painter.circle_stroke(
        at,
        unit * (0.9 + 1.5 * theme::ease_out(age)),
        Stroke::new(
            (0.1 * unit * (1.0 - age)).max(0.6),
            theme::with_alpha(theme::GOLD, 0.9 * (1.0 - age)),
        ),
    );
    for spark in 0..8 {
        let angle = 0.5 + spark as f32 * std::f32::consts::TAU / 8.0;
        let way = egui::vec2(angle.cos(), angle.sin());
        let from = at + way * unit * (1.0 + 1.5 * theme::ease_out(age));
        painter.line_segment(
            [from, from + way * 0.38 * unit * (1.0 - age)],
            Stroke::new((0.07 * unit).max(1.0), theme::with_alpha(WARM, 1.0 - age)),
        );
    }
}

/// And for a moment it is a little larger than life.
fn settled(age: f32) -> f32 {
    1.0 + 0.2 * (1.0 - theme::ease_out(age / 0.16))
}

/// How near the opening is looked at at a moment, and what is in the middle of the picture
/// then. It begins close on the unlit mark and draws back to the bench the circuit is made
/// on, following the pointer a little; it goes in on the loop while the mark is keyed; with
/// the spark it jumps in on the mark, and then draws all the way back, to the whole of the
/// circuit that grows out of it.
fn camera(now: f64, screen: Rect, home: Pos2, made: &Made, tip: Pos2) -> (f32, Pos2) {
    let unit = made.unit;
    let between = |from: Pos2, to: Pos2, share: f32| from + (to - from) * share;
    // The middle of the loop, and the middle of the loop and the tray together.
    let ring = Pos2::new(home.x, home.y + 0.5 * FOOT * unit);
    let bench = Pos2::new(home.x, 0.5 * (home.y - unit + made.tray.y + 1.6 * unit));
    let since = (now - SENT) as f32;
    if since >= 0.07 {
        let back = theme::ease_out((since - 0.07) / 1.0);
        return (2.2 + (1.0 - 2.2) * back, between(home, screen.center(), back));
    }
    if since >= 0.0 {
        let jump = since / 0.07;
        return (1.8 + 0.4 * jump, between(ring, home, jump));
    }
    let arrived = in_out(((now - 0.12) / 0.9) as f32);
    let follows = between(bench, tip, 0.2);
    let scale = 2.5 + (1.2 - 2.5) * arrived;
    let middle = between(home, follows, arrived);
    let keyed = in_out(((now - (KEY - 0.5)) / 0.55) as f32);
    (scale + (1.8 - scale) * keyed, between(middle, ring, keyed))
}

/// Draws the circuit the pointer makes, as far as it is made by now. A part the pointer is
/// still carrying is drawn where the pointer is: `carried` is that place, and how much of the
/// pointer is there.
fn made_circuit(painter: &Painter, made: &Made, home: Pos2, now: f64, carried: (Pos2, f32), layer: &Layer) {
    let Layer {
        scale, there, wiped, ..
    } = *layer;
    let near = |point: Pos2| home + (point - home) * scale;
    let gone = |at: Pos2| wiped > 0.0 && (at - home).length() < wiped;
    let unit = made.unit * scale;
    // Current flows while the key is down, and what carries it is warm with it.
    let down = pressed(now);
    let copper = theme::mix(Color32::from_rgb(122, 122, 134), WARM, 0.42 * down);
    let wide = (0.085 * unit).max(1.6);
    let stroke = Stroke::new(wide, theme::with_alpha(copper, there));

    // The wires, each as far as the pointer has drawn it.
    for (wire, (from, to)) in made.wires.iter().zip(WIRES) {
        let drawn = in_out(((now - from) / (to - from)) as f32);
        let points: Vec<Pos2> = wire.iter().map(|point| near(*point)).collect();
        let shown = drawn * length_of(&points);
        let Some((line, _)) = part_of(&points, shown) else {
            continue;
        };
        let head = line[line.len() - 1];
        if wiped > 0.0 {
            for run in outside(&line, home, wiped) {
                painter.add(Shape::line(run, stroke));
            }
            continue;
        }
        painter.add(Shape::line(line, stroke));
        if drawn < 1.0 {
            // What has just been drawn is still warm, and the end the pointer holds is a
            // point of light.
            for step in 1..=4 {
                let tail = 0.9 * unit * step as f32;
                painter.add(Shape::line(
                    stretch_of(&points, shown - tail, shown),
                    Stroke::new(1.25 * wide, theme::with_alpha(WARM, 0.2)),
                ));
            }
            theme::glow(painter, head, 0.7 * unit, theme::GOLD, 0.8);
            painter.circle_filled(head, 0.1 * unit, WARM);
            continue;
        }
        // It has just joined what it was drawn to: a small flash there.
        let age = (now - to) as f32 / 0.38;
        if age < 1.0 {
            theme::glow(painter, head, unit * (0.9 + 1.0 * age), theme::GOLD, 0.85 * (1.0 - age));
            painter.circle_stroke(
                head,
                unit * (0.2 + 0.9 * theme::ease_out(age)),
                Stroke::new(
                    (0.09 * unit * (1.0 - age)).max(0.6),
                    theme::with_alpha(WARM, 1.0 - age),
                ),
            );
        }
    }

    // The whole way round: the wires, and between them the mark, the key and the battery.
    let mut round: Vec<Pos2> = made.wires.iter().flatten().map(|point| near(*point)).collect();
    round.push(round[0]);
    let total = length_of(&round);

    // The loop has just been closed: light runs round it once.
    let lap = ((now - WIRES[2].1) / 0.6) as f32;
    if (0.0..1.0).contains(&lap) && wiped <= 0.0 {
        let head = total * in_out(lap);
        for step in 1..=5 {
            let tail = 0.8 * unit * step as f32;
            painter.add(Shape::line(
                stretch_of(&round, head - tail, head),
                Stroke::new(1.5 * wide, theme::with_alpha(WARM, 0.22 * (1.0 - lap))),
            ));
        }
        theme::glow(painter, point_at(&round, head), 0.9 * unit, theme::GOLD, 0.8 * (1.0 - lap));
    }

    // Current: points of light that go round the loop, out of the positive end of the
    // battery, through the mark and the key and back, for as long as the key is down.
    if down > 0.0 {
        let count = (total / (2.4 * unit)).round().max(1.0);
        let gap = total / count;
        let lead = (now as f32 * 14.0 * unit).rem_euclid(gap);
        for index in 0..count as usize {
            let at = point_at(&round, lead + index as f32 * gap);
            if gone(at) {
                continue;
            }
            painter.circle_filled(at, 0.17 * unit, theme::with_alpha(theme::GOLD, 0.24 * down * there));
            painter.circle_filled(at, 0.075 * unit, theme::with_alpha(WARM, 0.95 * down * there));
        }
    }

    // The battery. It is taken out of the tray as the thing itself, and on the way to its
    // place it turns into the sign that stands for it in a drawing of a circuit.
    let ink = theme::mix(Color32::from_rgb(176, 176, 188), WARM, 0.5 * down);
    let (carried, held) = carried;
    let way = |(from, to): (f64, f64)| ((now - from) / (to - from)) as f32;
    let turned = |way: f32| in_out((way - 0.3) / 0.4);
    // Their names stand beside them, as a drawing of a circuit has them, until the spark.
    let named = |since: f64| fade(now, since + 0.08, 0.3) * (1.0 - in_out(((now - SENT) / 0.25) as f32)) * there;
    let small = theme::mono_medium((0.5 * unit).max(10.0));
    let share = way(BATTERY);
    if (0.0..1.0).contains(&share) {
        figures::glyph_at(
            painter,
            TRAY_PARTS[0],
            carried,
            GLYPH * unit * (1.0 + 0.3 * share),
            held * (1.0 - turned(share)),
        );
        battery(painter, carried, unit, theme::with_alpha(ink, held * turned(share)));
    } else if share >= 1.0 && !gone(near(made.battery)) {
        let age = (now - BATTERY.1) as f32;
        put_down(painter, near(made.battery), unit, age);
        battery(painter, near(made.battery), unit * settled(age), theme::with_alpha(ink, there));
        painter.text(
            near(made.battery) + egui::vec2(-1.25 * unit, 0.62 * unit),
            Align2::RIGHT_CENTER,
            "3 V",
            small.clone(),
            theme::with_alpha(theme::TEXT_DIM, named(BATTERY.1)),
        );
    }
    // The key, the same way.
    let share = way(SWITCH);
    if (0.0..1.0).contains(&share) {
        figures::glyph_at(
            painter,
            TRAY_PARTS[TRAY_PARTS.len() - 1],
            carried,
            GLYPH * unit * (1.0 + 0.3 * share),
            held * (1.0 - turned(share)),
        );
        key(painter, carried, unit, 0.0, theme::with_alpha(ink, held * turned(share)));
    } else if share >= 1.0 && !gone(near(made.key)) {
        let age = (now - SWITCH.1) as f32;
        put_down(painter, near(made.key), unit, age);
        key(painter, near(made.key), unit * settled(age), down, theme::with_alpha(ink, there));
        painter.text(
            near(made.key) + egui::vec2(1.45 * unit, 0.72 * unit),
            Align2::LEFT_CENTER,
            "KEY",
            small,
            theme::with_alpha(theme::TEXT_DIM, named(SWITCH.1)),
        );
    }

    // Where the rest of the circuit leaves the loop, once it does: a junction.
    let since = (now - SENT) as f32;
    if since > 0.0 {
        for (side, down) in [(-1.0f32, 0.0f32), (1.0, 0.0), (-1.0, FOOT), (1.0, FOOT)] {
            let at = near(Pos2::new(home.x + side * made.reach, home.y + down * made.unit));
            if !gone(at) {
                painter.circle_filled(
                    at,
                    0.14 * unit * theme::ease_out_back(since / 0.25),
                    theme::with_alpha(copper, there),
                );
            }
        }
    }
}

/// The tray of parts, as it is at a moment: it comes up, the pointer takes the battery and
/// the key out of it, and when the loop is whole it goes.
fn tray(painter: &Painter, made: &Made, now: f64, tip: Pos2, there: f32) {
    let unit = made.unit;
    let up = fade(now, TRAY, 0.45);
    let going = in_out(((now - WIRES[2].1 - 0.02) / 0.3) as f32);
    let shown = up * (1.0 - going) * there;
    if shown <= 0.0 {
        return;
    }
    let sunk = egui::vec2(0.0, ((1.0 - up) * 1.6 + going * 1.3) * unit);
    let count = TRAY_PARTS.len();
    let frame = Rect::from_min_max(made.tile(0).min, made.tile(count - 1).max)
        .expand(0.42 * unit)
        .translate(sunk);
    // It stands a little above the bench, and throws a shadow on it.
    for (spread, dark) in [(0.5f32, 34.0f32), (0.25, 46.0)] {
        painter.rect_filled(
            frame.expand(spread * unit).translate(egui::vec2(0.0, 0.3 * unit)),
            (0.85 + spread) * unit,
            Color32::from_black_alpha((dark * shown) as u8),
        );
    }
    painter.rect_filled(frame, 0.85 * unit, theme::with_alpha(Color32::from_rgb(16, 16, 20), shown));
    painter.rect_stroke(
        frame,
        0.85 * unit,
        Stroke::new(1.0, theme::with_alpha(Color32::from_rgb(48, 48, 56), shown)),
        StrokeKind::Inside,
    );
    for (index, kind) in TRAY_PARTS.iter().enumerate() {
        // Each place comes up a moment after the one before it, and goes the same way.
        let late = 0.045 * index as f64;
        let here = shown * fade(now, TRAY + 0.1 + late, 0.25);
        let tile = made.tile(index).translate(sunk);
        // The pointer is over it, and what it takes it presses first.
        let over = going <= 0.0 && tile.contains(tip);
        let taken = match index {
            0 => Some(BATTERY.0),
            index if index == count - 1 => Some(SWITCH.0),
            _ => None,
        };
        let press = taken.map_or(0.0, |taken| {
            let before = ((taken - now) / 0.09) as f32;
            if (0.0..1.0).contains(&before) { 1.0 - before } else { 0.0 }
        });
        let tile = tile.shrink(0.07 * unit * press);
        painter.rect_filled(
            tile,
            0.55 * unit,
            theme::with_alpha(
                if over { Color32::from_rgb(40, 40, 48) } else { Color32::from_rgb(25, 25, 30) },
                here,
            ),
        );
        if over {
            painter.rect_stroke(
                tile,
                0.55 * unit,
                Stroke::new(1.5, theme::with_alpha(theme::GOLD, 0.9 * here)),
                StrokeKind::Inside,
            );
        }
        // What has been taken out has left its shadow behind.
        let left = taken.is_some_and(|taken| now >= taken);
        let pop = theme::ease_out_back(((now - TRAY - 0.16 - late) / 0.32) as f32);
        figures::glyph_at(
            painter,
            *kind,
            tile.center(),
            GLYPH * unit * pop * if over && !left { 1.1 } else { 1.0 },
            here * if left { 0.13 } else { 1.0 },
        );
    }
}

/// What the key sends, drawn as an oscilloscope draws it, inside the loop while the mark is
/// keyed in: low while the key is up and high while it is down, so that the dash, the dot and
/// the dash are seen as they are heard.
fn signal(painter: &Painter, made: &Made, home: Pos2, now: f64, there: f32) {
    let unit = made.unit;
    let shown = fade(now, KEY - 0.3, 0.22) * (1.0 - in_out(((now - SENT + 0.03) / 0.16) as f32)) * there;
    if shown <= 0.0 {
        return;
    }
    let half = 6.0 * unit;
    let (left, right) = (home.x - half, home.x + half);
    let middle = home.y + (PARTS + 0.35) * unit;
    let (low, high) = (middle + 0.85 * unit, middle - 0.85 * unit);
    // From a unit and a half before the key goes down to as long after the mark is sent.
    let (from, to) = (KEY - 1.5 * MORSE_UNIT, SENT + 1.5 * MORSE_UNIT);
    let x_at = |moment: f64| left + (right - left) * ((moment - from) / (to - from)) as f32;
    // The lines of the screen: where low and high are, and a tick for every unit of time.
    for (y, faint) in [(low, 0.9f32), (high, 0.5)] {
        painter.extend(Shape::dashed_line(
            &[Pos2::new(left, y), Pos2::new(right, y)],
            Stroke::new(1.0, theme::with_alpha(Color32::from_rgb(60, 60, 70), faint * shown)),
            0.14 * unit,
            0.2 * unit,
        ));
    }
    for tick in 0..=9 {
        let x = x_at(KEY + f64::from(tick) * MORSE_UNIT);
        painter.line_segment(
            [Pos2::new(x, low + 0.18 * unit), Pos2::new(x, low + 0.42 * unit)],
            Stroke::new(1.0, theme::with_alpha(Color32::from_rgb(78, 78, 90), shown)),
        );
    }
    // The trace, as far as now.
    let until = now.clamp(from, to);
    let steps = 200;
    let trace: Vec<Pos2> = (0..=steps)
        .map(|step| from + (until - from) * f64::from(step) / f64::from(steps))
        .map(|moment| Pos2::new(x_at(moment), low + (high - low) * pressed(moment)))
        .collect();
    let head = trace[trace.len() - 1];
    painter.add(Shape::line(
        trace.clone(),
        Stroke::new(0.3 * unit, theme::with_alpha(theme::GOLD, 0.1 * shown)),
    ));
    painter.add(Shape::line(
        trace,
        Stroke::new((0.09 * unit).max(1.6), theme::with_alpha(WARM, shown)),
    ));
    if now < to {
        theme::glow(painter, head, 0.7 * unit, theme::GOLD, 0.8 * shown);
        painter.circle_filled(head, 0.12 * unit, theme::with_alpha(Color32::WHITE, shown));
    }
}

/// Dust in the light: specks that drift slowly up, the near ones larger and faster than
/// the far ones.
fn dust(painter: &Painter, screen: Rect, specks: &[[f32; 4]], now: f64, home: Pos2, wiped: f32, there: f32) {
    let time = now as f32;
    let come = fade(now, 0.0, 1.2) * there;
    for &[across, down, depth, own] in specks {
        let x = screen.left() + across * screen.width() + 9.0 * depth * (0.31 * time + own * 9.0).sin();
        let y = screen.top() + (down - time * 0.011 * (0.35 + depth)).rem_euclid(1.0) * screen.height();
        let at = Pos2::new(x, y);
        if (at - home).length() < wiped {
            continue;
        }
        let twinkle = 0.62 + 0.38 * (1.7 * time + own * 40.0).sin();
        let bright = (0.05 + 0.13 * depth) * twinkle * come;
        let color = theme::mix(Color32::from_rgb(214, 222, 255), WARM, own);
        painter.circle_filled(at, 2.4 + 3.2 * depth, theme::with_alpha(color, 0.22 * bright));
        painter.circle_filled(at, 0.7 + 1.1 * depth, theme::with_alpha(color, bright));
    }
}

impl App {
    /// Draws the opening over everything else. Does nothing once it has finished.
    pub(crate) fn intro_ui(&mut self, ctx: &egui::Context) {
        if !self.intro.showing() {
            return;
        }
        // Before anything moves, the 3D bench is made ready, so that the first switch to it
        // does not stutter. That takes a second in which nothing can be drawn, and a second
        // lost out of the middle of the opening would be seen: so it is done first, in the
        // dark, and the opening begins when it is over.
        if !self.intro.prepared {
            let screen = ctx.screen_rect();
            egui::Area::new(egui::Id::new("opening"))
                .order(egui::Order::Tooltip)
                .fixed_pos(screen.min)
                .show(ctx, |ui| {
                    ui.allocate_rect(screen, Sense::click_and_drag());
                    ui.painter().rect_filled(screen, 0.0, theme::CANVAS);
                });
            self.intro.frames += 1;
            // The dark has to be on the screen before the work begins.
            if self.intro.frames == 3 {
                if let Some(state) = self.render_state.clone() {
                    self.view3d.prepare(&state);
                }
            }
            // The opening is heard as much as seen, so it also waits for the speakers to be
            // open: wireless earphones take a second, and the mark would be keyed in silence.
            // It does not wait long for speakers that do not come.
            let heard = !self.audio.on || self.audio.device().is_some() || self.clock > 3.0;
            if self.intro.frames > 2 && heard {
                self.intro.prepared = true;
            }
            ctx.request_repaint();
            return;
        }
        let first = self.intro.started.is_none();
        let started = *self.intro.started.get_or_insert(self.clock);
        // A script may hold the opening at a moment, to take a picture of it.
        let held = self.intro.held;
        let now = held.unwrap_or(self.clock - started);
        let screen = ctx.screen_rect();
        let width = (screen.height() * 0.31).clamp(190.0, 360.0);
        let unit = width / 9.0;
        // The mark is the top of the loop the pointer makes, and the loop is in the middle
        // of the screen, a little above it: the tray has its place below.
        let home = Pos2::new(
            screen.center().x,
            (screen.center().y - 0.62 * FOOT * unit).round() + 0.5,
        );
        let made = Made::new(home, width);
        if self.intro.laid_for != screen.size() {
            self.intro.laid_for = screen.size();
            // In front, the circuit sets out from the four corners of the loop: a trunk from
            // each of the top two, and one from each end of its foot. Their branches stop
            // well short of the edge and of the words at the foot of the screen, keep out
            // of the loop, and between the two pairs of trunks, where there is little room,
            // end in something small.
            let foot = Pos2::new(home.x, home.y + FOOT * unit);
            let between = 0.4 * FOOT * unit;
            let mut traces = lay_out(
                screen,
                &Ground {
                    home,
                    reach: made.reach,
                    room: [home.y - screen.top() - 86.0, between],
                    clear: 2.4 * unit,
                    kept: made.room,
                    parts: [true, false],
                    seed: 0x4b_49_53,
                },
            );
            traces.extend(lay_out(
                screen,
                &Ground {
                    home: foot,
                    reach: made.reach,
                    room: [between, screen.bottom() - foot.y - 170.0],
                    clear: 2.4 * unit,
                    kept: made.room,
                    parts: [false, true],
                    seed: 0x4c_41_50,
                },
            ));
            self.intro.traces = traces;
            // Behind, two more trunks cross the screen, above and below, and keep to
            // their own halves. They set out a moment later.
            let above = Pos2::new(home.x, screen.center().y - 0.33 * screen.height());
            let below = Pos2::new(home.x, screen.center().y + 0.27 * screen.height());
            let mut far = lay_out(
                screen,
                &Ground {
                    home: above,
                    reach: 0.0,
                    room: [above.y - screen.top() - 16.0, 0.17 * screen.height()],
                    clear: 0.0,
                    kept: Rect::NOTHING,
                    parts: [false, false],
                    seed: 0x46_41_52,
                },
            );
            far.extend(lay_out(
                screen,
                &Ground {
                    home: below,
                    reach: 0.0,
                    room: [0.13 * screen.height(), screen.bottom() - below.y - 16.0],
                    clear: 0.0,
                    kept: Rect::NOTHING,
                    parts: [false, false],
                    seed: 0x44_45_45,
                },
            ));
            for trace in &mut far {
                trace.start += 0.22;
            }
            self.intro.far = far;
        }
        if first {
            // The circuit being made is heard: a part taken up and put down, a wire begun,
            // a wire joined.
            for (taken, put) in [BATTERY, SWITCH] {
                self.audio.play_in(Sound::Tick, taken, 0.6);
                self.audio.play_in(Sound::Place, put, 0.9);
            }
            for (from, to) in WIRES {
                self.audio.play_in(Sound::Tick, from, 0.45);
                self.audio.play_in(Sound::Connect, to, 0.9);
            }
            // The loop is whole.
            self.audio.play_in(Sound::Link, WIRES[2].1 + 0.07, 0.75);
            // K in Morse code, as the pointer keys it; then the spark, and the circuit.
            self.audio.play_in(Sound::Dah, KEY, 1.0);
            self.audio.play_in(Sound::Dit, KEY + 4.0 * MORSE_UNIT, 1.0);
            self.audio.play_in(Sound::Dah, KEY + 6.0 * MORSE_UNIT, 1.0);
            // The spark jumps, and the circuit takes power while it draws itself.
            self.audio.play_in(Sound::Spark, SENT, 1.0);
            self.audio.play_in(Sound::Energise, SENT + 0.05, 1.0);
            let mut dice = Dice(0x53_50_4b);
            self.intro.sparks = (0..40)
                .map(|_| {
                    (
                        dice.between(0.0, std::f32::consts::TAU),
                        dice.between(0.35, 1.0),
                        dice.between(0.35, 0.85),
                    )
                })
                .collect();
            self.intro.dust = (0..56)
                .map(|_| [dice.roll(), dice.roll(), dice.roll(), dice.roll()])
                .collect();
            // The circuit is heard joining itself up: every trace sounds a note as it reaches
            // its end, each a step higher than the one before, so that the run climbs as the
            // circuit grows. A chip or a part adds its bright click and an LED its tick.
            let mut ends: Vec<(f64, End)> = self
                .intro
                .traces
                .iter()
                .map(|trace| (SENT + f64::from(trace.start + trace.length / SPEED), trace.end))
                .collect();
            ends.sort_by(|a, b| a.0.total_cmp(&b.0));
            let last = ends.len().saturating_sub(1).max(1);
            // With many traces every other one sounds its note: the run stays a run.
            let every = if ends.len() > 22 { 2 } else { 1 };
            for (index, (arrives, end)) in ends.iter().enumerate() {
                let step = (index * usize::from(crate::sound::NOTES - 1) / last) as u8;
                if index % every == 0 || index == last {
                    self.audio.play_in(Sound::Note(step), *arrives, 0.8);
                }
                match end {
                    End::Led => self.audio.play_in(Sound::Tick, *arrives, 0.5),
                    End::Chip => self.audio.play_in(Sound::Link, *arrives, 0.6),
                    End::Part(_) => self.audio.play_in(Sound::Link, *arrives, 0.4),
                    End::Pad => {}
                }
            }
            // The circuit behind answers a moment later, lower and softer: it is further off.
            let mut far: Vec<f64> = self
                .intro
                .far
                .iter()
                .filter(|trace| trace.end != End::Pad)
                .map(|trace| SENT + f64::from(trace.start + trace.length / SPEED))
                .collect();
            far.sort_by(f64::total_cmp);
            for (index, arrives) in far.iter().take(10).enumerate() {
                self.audio.play_in(Sound::Note((index % 5) as u8), *arrives, 0.3);
            }
            // The light that passes over the name, and Kisla landing beside it.
            self.audio.play_in(Sound::Glint, NAME + 0.5, 1.0);
            self.audio.play_in(Sound::Place, GUIDE, 0.55);
            self.audio.play_in(Sound::Link, GUIDE + 0.05, 0.6);
        }

        // The line at the foot fills in its own time, and waits for the simulator: it does
        // not say "ready" before the circuit has begun to run.
        let running = self.snap.time > 0.0 || self.doc.parts.is_empty();
        let done = if running { 1.0 } else { 0.4 };

        let skip = held.is_none()
            && now > 0.25
            && ctx.input(|input| {
                input.pointer.any_pressed()
                    || input
                        .events
                        .iter()
                        .any(|event| matches!(event, egui::Event::Key { pressed: true, .. }))
            });
        if self.intro.leaving.is_none() && held.is_none() && (skip || (now >= READY && done >= 1.0)) {
            self.intro.leaving = Some(self.clock);
            if skip {
                // What was still to be heard of the opening is not heard after it.
                self.audio.forget();
            }
            // The circuit is whole: the application is there.
            self.audio.play_in(Sound::Ready, 0.12, 1.0);
        }
        // The way out, from 0 to 1. First the words go; then the ring widens from the mark
        // and the mark sets out for the top bar.
        let out = match held {
            Some(moment) => (((moment - READY) / LEAVE) as f32).clamp(0.0, 0.999),
            None => self
                .intro
                .leaving
                .map_or(0.0, |since| ((self.clock - since) / LEAVE) as f32),
        };
        if out >= 1.0 {
            self.intro.finished = true;
            ctx.request_repaint();
            return;
        }
        let leave = in_out((out - 0.14) / 0.86);

        // The pointer: where its tip is, how far down it presses what it is on, and how much
        // of it is there.
        let down = pressed(now);
        let tip = made.tip(now);
        let grip = [BATTERY.0, SWITCH.0]
            .iter()
            .map(|taken| ((taken - now) / 0.09) as f32)
            .filter(|before| (0.0..1.0).contains(before))
            .map(|before| 1.0 - before)
            .fold(down, f32::max);
        let pointer = fade(now, 0.26, 0.2)
            * (1.0 - in_out(((now - SENT - 0.2) / 0.42) as f32))
            * (1.0 - in_out(out / 0.12));
        // The spark is felt: for a moment everything shakes.
        let since = (now - SENT) as f32;
        let shake = if (0.0..0.4).contains(&since) && out <= 0.0 {
            0.14 * unit * (-since / 0.09).exp() * egui::vec2((since * 97.0).sin(), (since * 71.0).cos())
        } else {
            egui::Vec2::ZERO
        };

        let top_bar = self.mark_place;
        let traces = std::mem::take(&mut self.intro.traces);
        let far = std::mem::take(&mut self.intro.far);
        let sparks = std::mem::take(&mut self.intro.sparks);
        let specks = std::mem::take(&mut self.intro.dust);
        egui::Area::new(egui::Id::new("opening"))
            .order(egui::Order::Tooltip)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                // The opening takes every click and key until it is over.
                ui.allocate_rect(screen, Sense::click_and_drag());
                // Everything is seen through one camera: nearer and further, and shaken.
                let (near, middle) = camera(now, screen, home, &made, tip);
                let near = 1.0 + (near - 1.0) * (1.0 - in_out(out / 0.15));
                ui.ctx().set_transform_layer(
                    ui.layer_id(),
                    egui::emath::TSTransform::new(middle.to_vec2() * (1.0 - near) + shake, near),
                );
                let painter = ui.painter();
                let stay = 1.0 - leave;
                // The words go first, and with them the glow they stand in.
                let words = 1.0 - in_out(out / 0.2);
                // How far the ring has widened: everything inside it is the application.
                let far_corner = [
                    screen.left_top(),
                    screen.right_top(),
                    screen.left_bottom(),
                    screen.right_bottom(),
                ]
                .iter()
                .map(|corner| (*corner - home).length())
                .fold(0.0, f32::max);
                let ring = 1.04 * far_corner * leave;
                if leave <= 0.0 {
                    // A little more than the screen, for the moment it shakes.
                    painter.rect_filled(screen.expand(16.0), 0.0, theme::CANVAS);
                } else {
                    // The dark, with a round hole in it: a very thick line round the ring. (The
                    // line of a circle is drawn outwards from it.)
                    painter.circle_stroke(home, ring, Stroke::new(2.0 * far_corner, theme::CANVAS));
                    // The rim of the ring is light, and dims as it reaches the corners.
                    let rim = ((1.0 - leave) / 0.35).min(1.0);
                    painter.circle_stroke(home, ring, Stroke::new(30.0, theme::with_alpha(theme::GOLD, 0.05 * rim)));
                    painter.circle_stroke(home, ring, Stroke::new(11.0, theme::with_alpha(theme::GOLD, 0.14 * rim)));
                    painter.circle_stroke(
                        home,
                        ring,
                        Stroke::new(1.8, theme::with_alpha(Color32::from_rgb(255, 232, 160), 0.95 * rim)),
                    );
                }

                // Light in the dark: a cool pool of it on the bench where the work is done,
                // what the mark gives while the key is down, and a wide warm glow once the
                // spark has jumped.
                let pool = Pos2::new(home.x, home.y + 0.5 * FOOT * unit);
                theme::glow(
                    painter,
                    pool,
                    0.78 * screen.height(),
                    Color32::from_rgb(92, 104, 150),
                    0.17 * fade(now, 0.0, 0.9) * words * (1.0 - 0.55 * fade(now, SENT, 0.8)),
                );
                if since < 0.0 {
                    theme::glow(painter, home, 0.8 * width, theme::GOLD, 0.3 * down * stay);
                } else {
                    let breath = 0.8 + 0.2 * (since * 2.1).sin();
                    theme::glow(
                        painter,
                        home,
                        0.62 * screen.height(),
                        Color32::from_rgb(255, 170, 40),
                        0.085 * breath * words * fade(now, SENT, 0.6),
                    );
                }

                // What is left of the circuit as the ring widens, and at the very end.
                let there = 1.0 - in_out((leave - 0.7) / 0.3);
                // The whole of it comes slowly nearer, what is in front faster than what is
                // behind.
                let nearer = in_out(since / 4.5);

                // The bench comes out of the dark: its grid of dots, at first only where
                // the pointer works, and from the spark on over the whole screen. A wave of
                // light goes out through it when the bench wakes, and a stronger one when
                // the spark jumps.
                let worked = fade(now, 0.0, 0.6) * 1.35 * (made.room.right_bottom() - home).length();
                let spread = worked.max(fade(now, SENT, 1.4) * 0.75 * screen.width());
                let step = 32.0 * (1.0 + 0.02 * nearer);
                let columns = (screen.width() / step) as i32 + 2;
                let rows = (screen.height() / step) as i32 + 2;
                let dim = Color32::from_rgb(52, 52, 58);
                for row in -rows..=rows {
                    for column in -columns / 2..=columns / 2 {
                        let dot = home + egui::vec2(column as f32 * step, row as f32 * step);
                        let away = (dot - home).length();
                        if away < ring || !screen.contains(dot) {
                            continue;
                        }
                        let mut lift = 0.0f32;
                        for (begun, speed, strength) in [(0.05f64, 950.0f32, 0.5f32), (SENT, 1500.0, 1.0)] {
                            let age = (now - begun) as f32;
                            if age > 0.0 && age < 1.3 {
                                let front = (1.0 - (away - age * speed).abs() / 60.0).max(0.0);
                                lift += strength * front * (1.0 - age / 1.3);
                            }
                        }
                        let lift = lift.min(1.0);
                        let near = if away < spread {
                            (1.0 - away / spread).min(0.25) * 4.0
                        } else {
                            0.0
                        };
                        let bright = (near + lift).min(1.0) * there;
                        if bright > 0.01 {
                            painter.circle_filled(
                                dot,
                                1.0 + 1.2 * lift,
                                theme::with_alpha(theme::mix(dim, WARM, 0.85 * lift), bright),
                            );
                        }
                    }
                }
                dust(painter, screen, &specks, now, home, ring, there * words.max(0.25));

                // The circuit draws itself outwards from the top corners of the loop, and a
                // fainter one behind it.
                circuit(
                    painter,
                    &far,
                    home,
                    &Layer {
                        scale: 1.0 + 0.014 * nearer,
                        since,
                        there,
                        wiped: ring,
                        behind: true,
                        unit,
                    },
                );
                let front = Layer {
                    scale: 1.0 + 0.04 * nearer,
                    since,
                    there,
                    wiped: ring,
                    behind: false,
                    unit,
                };
                circuit(painter, &traces, home, &front);
                // The tray the parts come out of, the loop the pointer makes of them, which
                // the rest hangs on, and inside the loop what the key sends.
                tray(painter, &made, now, tip, stay);
                made_circuit(painter, &made, home, now, (tip, pointer), &front);
                signal(painter, &made, home, now, stay);

                // The spark itself: a flash, two rings that widen, and sparks that fly.
                if since > 0.0 && leave <= 0.0 {
                    let flash = (1.0 - since / 0.22).max(0.0);
                    if flash > 0.0 {
                        theme::glow(painter, home, unit * 10.0, Color32::from_rgb(255, 240, 200), 0.9 * flash);
                    }
                    for (delay, size) in [(0.0f32, 4.6f32), (0.12, 7.4), (0.2, 11.0)] {
                        let ring = theme::ease_out((since - delay) / 0.75);
                        if since > delay && ring < 1.0 {
                            painter.circle_stroke(
                                home,
                                unit * (0.8 + size * ring),
                                Stroke::new(
                                    (0.2 * unit * (1.0 - ring)).max(0.5),
                                    theme::with_alpha(theme::GOLD, 0.85 * (1.0 - ring)),
                                ),
                            );
                        }
                    }
                    for &(angle, speed, life) in &sparks {
                        let age = since / life;
                        if age >= 1.0 {
                            continue;
                        }
                        // Fast at first, then slowing, and falling a little.
                        let travelled = unit * 7.5 * speed * theme::ease_out(age);
                        let direction = egui::vec2(angle.cos(), angle.sin());
                        let at = home + direction * (unit * 0.9 + travelled) + egui::vec2(0.0, unit * 1.6 * age * age);
                        let tail = direction * unit * 0.9 * (1.0 - age) * speed;
                        painter.line_segment(
                            [at - tail, at],
                            Stroke::new(
                                (0.11 * unit * (1.0 - age)).max(0.8),
                                theme::with_alpha(Color32::from_rgb(255, 214, 110), 1.0 - age),
                            ),
                        );
                    }
                }

                // The mark. As the opening ends it travels to its place in the top bar, on a
                // gentle curve, and leaves a little of its light behind on the way.
                let path = |share: f32| {
                    let straight = home + (top_bar - home) * share;
                    straight + egui::vec2(0.0, -0.22 * (home.y - top_bar.y).abs() * (share * (1.0 - share)) * 2.0)
                };
                if leave > 0.0 {
                    // The spark draws a tail of light behind it, as a comet does.
                    for ghost in 1..=14 {
                        let behind = leave - 0.014 * ghost as f32;
                        if behind <= 0.0 {
                            break;
                        }
                        let size = width + (27.0 - width) * behind;
                        let faint = (1.0 - ghost as f32 / 15.0) * (1.0 - leave).min(0.5) * 2.0;
                        painter.circle_filled(
                            path(behind),
                            size / 9.0 * 0.58 * (1.0 - ghost as f32 / 22.0),
                            theme::with_alpha(theme::GOLD, 0.22 * faint),
                        );
                    }
                }
                let center = path(leave);
                let size = width + (27.0 - width) * leave;
                if since > 0.0 {
                    let breath = 0.75 + 0.25 * (since * 2.4).sin();
                    theme::glow(painter, center, 0.3 * size, theme::GOLD, 0.42 * breath * (0.35 + 0.65 * stay));
                }
                // How much of the mark has been keyed in. An opening that is cut short does
                // not leave with half a mark.
                let sent = if out > 0.0 {
                    1.0
                } else {
                    ((now - KEY) / (9.0 * MORSE_UNIT)) as f32
                };
                if sent < 1.0 {
                    // Unlit, the mark is only just there in the dark.
                    let dim = fade(now, 0.0, 0.45);
                    icons::logo(
                        painter,
                        center,
                        size,
                        theme::with_alpha(Color32::from_rgb(44, 44, 52), dim),
                        theme::with_alpha(Color32::from_rgb(84, 61, 19), dim),
                        1.0,
                    );
                }
                icons::logo(painter, center, size, theme::TEXT, theme::GOLD, sent);
                // As it comes on, a light passes over it.
                let sweep = ((now - SENT + 0.03) / 0.55) as f32;
                if (0.0..1.0).contains(&sweep) && leave <= 0.0 {
                    let x = center.x - 0.62 * size + 1.24 * size * in_out(sweep);
                    for (wide, bright) in [(0.13f32, 0.4f32), (0.06, 0.8)] {
                        let band = Rect::from_x_y_ranges(
                            (x - wide * size)..=(x + wide * size),
                            (center.y - unit)..=(center.y + unit),
                        );
                        icons::logo(
                            &painter.with_clip_rect(band),
                            center,
                            size,
                            theme::with_alpha(theme::GOLD, bright),
                            theme::with_alpha(Color32::WHITE, bright),
                            1.0,
                        );
                    }
                }

                // The name. Its first letter is the K that has just been keyed: it comes
                // with the spark, still warm, and the rest follows a letter at a time. Then
                // a glint passes over all of it once.
                let name_size = (width * 0.34).round();
                let font = theme::heading_bold(name_size / 0.86);
                let whole = painter.layout_no_wrap("Kislap".to_owned(), font.clone(), Color32::WHITE);
                let mut x = home.x - 0.5 * whole.size().x;
                let name_top = home.y + 1.7 * unit;
                let glint = ((now - NAME - 0.55) / 0.7) as f32;
                for (index, letter) in "Kislap".chars().enumerate() {
                    let keyed = index == 0;
                    let shown = if keyed {
                        fade(now, SENT + 0.07, 0.3)
                    } else {
                        fade(now, NAME + 0.06 * index as f64, 0.4)
                    } * words;
                    let galley = painter.layout_no_wrap(letter.to_string(), font.clone(), Color32::WHITE);
                    let advance = galley.size().x;
                    // How near the glint is to this letter, as it crosses from left to right.
                    let place = (x + 0.5 * advance - (home.x - 0.5 * whole.size().x)) / whole.size().x;
                    let near = (1.0 - ((glint * 1.6 - 0.3) - place).abs() * 3.2).clamp(0.0, 1.0);
                    let mut color = theme::mix(Color32::WHITE, theme::GOLD, 0.85 * near);
                    let mut light = 0.22 * near;
                    if keyed {
                        let cooled = fade(now, SENT + 0.3, 0.8);
                        color = theme::mix(theme::GOLD, color, cooled);
                        light = light.max(0.4 * (1.0 - cooled));
                    }
                    if light > 0.0 {
                        theme::glow(
                            painter,
                            Pos2::new(x + 0.5 * advance, name_top + 0.55 * whole.size().y),
                            0.9 * name_size,
                            theme::GOLD,
                            light * shown,
                        );
                    }
                    painter.galley_with_override_text_color(
                        Pos2::new(x, name_top + 0.6 * unit * (1.0 - shown)),
                        galley,
                        theme::with_alpha(color, shown),
                    );
                    x += advance;
                }
                painter.text(
                    Pos2::new(home.x, name_top + whole.size().y + 0.3 * unit),
                    Align2::CENTER_TOP,
                    "A live circuit lab",
                    theme::body((width * 0.075).clamp(13.0, 20.0)),
                    theme::with_alpha(theme::TEXT_DIM, fade(now, TAGLINE, 0.5) * words),
                );

                // Kisla comes to say hello: she lands on the loop beside the mark, with a
                // spark, and waves.
                let arrived = (now - GUIDE) as f32;
                if arrived > 0.0 {
                    let pixel = (unit / 8.5).round().max(2.0);
                    let stand = Pos2::new(home.x + 6.25 * unit, home.y - 0.06 * unit);
                    let feet = home + (stand - home) * front.scale;
                    put_down(painter, feet - egui::vec2(0.0, 1.3 * unit), unit, arrived);
                    let mut pose = if arrived < 2.2 {
                        mascot::Act::Wave.pose(f64::from(arrived))
                    } else {
                        mascot::Act::Idle.pose(f64::from(arrived))
                    };
                    pose.hop += ((1.0 - arrived / 0.22).max(0.0) * 3.0).round() as i32;
                    mascot::draw(painter, feet, pixel, &pose, theme::ease_out(arrived / 0.16) * words);
                }

                // Who made it, and what is being made ready.
                let credit = fade(now, CREDIT, 0.5) * words;
                let foot = screen.bottom() - (screen.height() * 0.13).max(70.0);
                let created = painter.layout_no_wrap(
                    "Created by ".to_owned(),
                    theme::body(13.5),
                    theme::with_alpha(theme::TEXT_DIM, credit),
                );
                let who = painter.layout_no_wrap(
                    CREATOR.to_owned(),
                    theme::medium(13.5),
                    theme::with_alpha(Color32::WHITE, credit),
                );
                let left = home.x - 0.5 * (created.size().x + who.size().x);
                let advance = created.size().x;
                painter.galley(Pos2::new(left, foot), created, Color32::WHITE);
                painter.galley(Pos2::new(left + advance, foot), who, Color32::WHITE);

                let line = Rect::from_center_size(Pos2::new(home.x, foot + 38.0), egui::vec2(220.0, 3.0));
                painter.rect_filled(line, 1.5, theme::with_alpha(theme::PANEL_HOVER, credit));
                let timed = (((now - CREDIT) / (READY - CREDIT)) as f32).clamp(0.0, 1.0);
                let progress = timed.min(done);
                let filled = Rect::from_min_max(
                    line.min,
                    Pos2::new(line.left() + line.width() * progress, line.bottom()),
                );
                painter.rect_filled(filled, 1.5, theme::with_alpha(theme::GOLD, credit));
                theme::glow(painter, filled.right_center(), 9.0, theme::GOLD, 0.6 * credit * (1.0 - progress).min(0.25) * 4.0);
                // What is being done, with its sign beside it.
                let (sign, doing, ink) = if progress < 0.4 {
                    (Icon::Chip, "Starting the simulator", theme::TEXT_FAINT)
                } else if progress < 1.0 {
                    (Icon::Bench, "Setting out the bench", theme::TEXT_FAINT)
                } else {
                    (Icon::Check, "Ready", theme::GREEN)
                };
                let said = painter.layout_no_wrap(
                    doing.to_owned(),
                    theme::body(11.5),
                    theme::with_alpha(theme::TEXT_FAINT, credit),
                );
                let left = home.x - 0.5 * (said.size().x + 19.0);
                icons::paint(
                    painter,
                    Rect::from_min_size(Pos2::new(left, line.bottom() + 8.5), egui::vec2(14.0, 14.0)),
                    sign,
                    theme::with_alpha(ink, credit),
                );
                painter.galley(Pos2::new(left + 19.0, line.bottom() + 9.0), said, Color32::WHITE);

                // The pointer that made it all is in front of everything. Each time it
                // presses the key that is seen as well as heard: a ring widens from its tip.
                if pointer > 0.0 {
                    for start in [0.0, 4.0, 6.0] {
                        let age = ((now - KEY - start * MORSE_UNIT) / 0.3) as f32;
                        if (0.0..1.0).contains(&age) {
                            painter.circle_stroke(
                                tip,
                                unit * (0.25 + 0.95 * theme::ease_out(age)),
                                Stroke::new(
                                    (0.08 * unit * (1.0 - age)).max(0.6),
                                    theme::with_alpha(WARM, 0.9 * (1.0 - age) * pointer),
                                ),
                            );
                        }
                    }
                    let size = (1.5 * unit / 23.0).clamp(1.3, 2.1) * (1.0 - 0.09 * grip);
                    // Where it has just been is still seen, as a streak that thins out: it
                    // moves fast.
                    let mut after = tip;
                    for step in 1..=10 {
                        let before = made.tip(now - 0.006 * f64::from(step));
                        let share = 1.0 - step as f32 / 11.0;
                        if (before - after).length() > 0.3 {
                            painter.line_segment(
                                [after, before],
                                Stroke::new(
                                    0.24 * unit * share,
                                    theme::with_alpha(Color32::WHITE, 0.22 * share * pointer),
                                ),
                            );
                        }
                        after = before;
                    }
                    crate::tour::pointer_sized(painter, tip, size, pointer);
                }
            });
        self.intro.traces = traces;
        self.intro.far = far;
        self.intro.sparks = sparks;
        self.intro.dust = specks;
        ctx.request_repaint();
    }
}
