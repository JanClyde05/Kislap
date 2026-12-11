//! Drawings that move: what a lesson shows on its board while it explains.
//!
//! A circuit on the screen says what happens; these say why. Each is one idea drawn as
//! plainly as it can be: water in a pipe for current, a flap for a diode, a tap for a
//! transistor, a wave that bounces for a mismatch, the Smith chart built up from a line. A
//! drawing has stages; a lesson shows one stage for each thing it says, and what is new in a
//! stage comes in while it is being said. Everything is drawn in a space a hundred units
//! wide and fifty high, so it is the same on any screen.

use crate::icons::{self, Icon};
use crate::mathfmt;
use crate::theme;
use egui::{Align2, Color32, Painter, Pos2, Rect, Shape, Stroke};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Figure {
    /// Voltage, current and resistance as water pushed round a pipe.
    Water,
    /// Ohm's law, with numbers.
    Ohm,
    /// How 9 V are shared between an LED and its resistor.
    Drop,
    /// Two resistors sharing a voltage.
    Divider,
    /// A capacitor filling like a tank through a narrow pipe.
    Charge,
    /// A diode as a flap that opens one way.
    Valve,
    /// A transistor as a tap that a small flow opens.
    Tap,
    /// An op-amp with two resistors as a lever.
    Lever,
    /// A radio wave: its length, its frequency, the antenna that fits it.
    Wave,
    /// A wave going down a line into an antenna, and what comes back.
    Bounce,
    /// The Smith chart, built from a line of resistances.
    Smith,
    /// How a signal fades with distance, and where it can no longer be heard.
    Reach,
    /// The parts of the screen, as a map.
    Screen,
    /// The parts of the radio bench, as a map.
    Bench,
    /// A circuit that runs: what its colours and its dots say.
    Live,
    /// A signal on an oscilloscope: its amplitude, its period, its frequency.
    Signal,
    /// An inductor as a heavy wheel in the pipe.
    Wheel,
    /// The working of a problem: lines of formulas, written one after the other. On a card
    /// it is drawn small; in a lesson it is the sheet beside the circuit, `sheet` below.
    Sheet(&'static [&'static str]),
    /// The same on the board, large: a sum worked out where there is no circuit to stand
    /// beside.
    Working(&'static [&'static str]),
    /// A formula shown large, its terms pointed at one after the other, then with numbers.
    Formula(&'static Formula),
    /// The kinds of a thing side by side, each lit in its turn.
    Kinds(&'static [Kind]),
    /// A table, its rows lit one after the other.
    Table(&'static Table),
    /// Two resistances in one pipe and in two pipes side by side: series and parallel.
    Combine,
    /// A wave on a line, the part of it that comes back, and the standing wave they make.
    Standing,
    /// What a resistor, a coil and a capacitor each do as the frequency rises.
    Reactance,
    /// Powers a thousand times apart on one scale: decibels.
    Decibel,
    /// The radio spectrum, band by band, and what lives in each.
    Spectrum,
    /// How a radio wave gets there: along the ground, off the sky, in a straight line.
    Propagation,
    /// A link added up in decibels: what is sent, what is lost on the way, what arrives.
    Budget,
    /// An antenna matched by hand on the Smith chart, a move at a time.
    SmithHand,
    /// An antenna: its size, the current on it, where it sends, and its numbers.
    Aerial(Aerial),
    /// A message put on a carrier: the message, the carrier, the result, its spectrum.
    Modulated(Scheme),
    /// Reading an oscilloscope: squares up and across, the trigger, two channels, RMS.
    ScopeRead,
    /// AC made into DC: one diode, four diodes, and a capacitor after them.
    Rectify,
    /// A sketch at work: what is done once, and what is done again and again.
    Program,
    /// A pin as an output and as an input: what is inside the chip behind it.
    Pins,
    /// A pin switched on and off quickly: how long it is on is how bright the light is.
    Pwm,
    /// A voltage measured as a number from 0 to 1023.
    Adc,
    /// Two wires that many chips share: the clock, the data, and an address for each.
    Bus,
    /// Infrared light sent out, sent back by what is in front, and measured.
    Reflect,
    /// An ATtiny85 and the six wires from the Arduino that programs it.
    Isp,
    /// A PICkit 3, its seat, and where a chip sits in the socket by how many legs it has.
    Seat,
    /// The five wires of a PIC programmer, and the legs they go to on two chips.
    Icsp,
    /// From what is written to what runs: code, compiler, HEX file, programmer, chip.
    Toolchain,
    /// A buzzer: what moves in it, what makes it sound, and the two kinds there are.
    Buzz,
    /// Two transistors that switch each other off in turn: a tone from nothing.
    Astable,
    /// A ship's radar: how far it sees, its thin beam, the bar that makes it, its pulse.
    Radar,
}

/// A formula for the board, in pieces that can be pointed at.
#[derive(Debug, PartialEq, Eq)]
pub struct Formula {
    /// What it is called.
    pub name: &'static str,
    /// The formula from left to right, in the markup of `mathfmt::parse`.
    pub pieces: &'static [&'static str],
    /// The pieces that are pointed at, one in each stage after the first, with what is
    /// written under each.
    pub points: &'static [(u8, &'static str)],
    /// The formula with numbers in it: a line for each stage after those.
    pub with: &'static [&'static str],
}

/// One of the kinds of a thing: its picture, its name and a few short lines about it.
#[derive(Debug, PartialEq, Eq)]
pub struct Kind {
    pub glyph: Glyph,
    pub name: &'static str,
    pub says: &'static str,
}

/// A table for the board.
#[derive(Debug, PartialEq, Eq)]
pub struct Table {
    pub title: &'static str,
    pub heads: &'static [&'static str],
    pub rows: &'static [&'static [&'static str]],
}

/// The antennas there are drawings of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aerial {
    Dipole,
    Whip,
    Yagi,
    Pcb,
}

/// The ways of putting a message on a carrier there are drawings of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    Am,
    Fm,
    Ask,
    Fsk,
    Psk,
    Chirp,
}

/// Small pictures of things: parts as they look, and what parts are used for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    ResistorAxial,
    ResistorPower,
    ResistorChip,
    Trimmer,
    CapCeramic,
    CapElectrolytic,
    CapFilm,
    CapChip,
    CoilAxial,
    CoilToroid,
    CoilChip,
    DiodeGlass,
    DiodeBlack,
    DiodeSchottky,
    DiodeZener,
    Led,
    To92,
    To220,
    Sot23,
    Dipole,
    Whip,
    PcbTrace,
    /// A trace standing straight up from the ground of a board, and one folded to and fro.
    PcbStraight,
    PcbMeander,
    ChipAntenna,
    Spring,
    Coax,
    /// What a part is for, as a little circuit.
    Limit,
    PullUp,
    Divide,
    Sense,
    Smooth,
    Decouple,
    Timing,
    Block,
    Flyback,
    Guard,
    Clamp,
    Follower,
    NonInverting,
    Inverting,
    Comparator,
    Summer,
    /// Things that make a sound.
    BuzzerTht,
    BuzzerSmd,
    Piezo,
    Speaker,
    /// Switches.
    Tactile,
    SlideSwitch,
    ToggleSwitch,
    DipSwitch,
    Relay,
    /// Where the power comes from.
    CoinCell,
    CellAa,
    Block9V,
    LiIon,
    UsbPlug,
    /// Resistors that are turned or slid.
    PotPanel,
    PotSlide,
    /// Clocks.
    CrystalCan,
    CrystalSmd,
    Resonator,
    OscillatorCan,
    /// What shows something.
    OledModule,
    Lcd,
    SevenSegment,
    /// Chips and boards that run a program.
    NanoBoard,
    Dip8,
    Dip40,
    RadioModule,
    /// Infrared.
    IrLed,
    IrEye,
    IrReceiver,
    /// A few letters, large: for what has no picture.
    Text(&'static str),
}

const INK: Color32 = Color32::from_rgb(212, 212, 216);
const DIM: Color32 = Color32::from_rgb(161, 161, 170);
const FAINT: Color32 = Color32::from_rgb(82, 82, 91);
const PIPE: Color32 = Color32::from_rgb(46, 46, 52);
const LIGHT: Color32 = Color32::from_rgb(255, 232, 150);

/// What a drawing draws with: the board, the stage, and two clocks.
struct Pen<'a> {
    painter: &'a Painter,
    rect: Rect,
    unit: f32,
    stage: u8,
    /// Seconds since this stage came up.
    since: f32,
    /// Seconds that never stop, for whatever keeps moving.
    clock: f32,
    /// Drawn small, for a card: the fine print is left out.
    small: bool,
}

impl Pen<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        Pos2::new(self.rect.left() + x * self.unit, self.rect.top() + y * self.unit)
    }

    /// How much of something that belongs to stage `from` is there: nothing before that
    /// stage, coming in during it, all of it after.
    fn shown(&self, from: u8) -> f32 {
        if self.stage > from {
            1.0
        } else if self.stage == from {
            theme::ease_out(self.since / 0.7)
        } else {
            0.0
        }
    }

    /// The same, for something that waits `delay` seconds into its stage before coming in.
    fn later(&self, from: u8, delay: f32) -> f32 {
        if self.stage > from {
            1.0
        } else if self.stage == from {
            theme::ease_out((self.since - delay) / 0.7)
        } else {
            0.0
        }
    }

    fn text(&self, x: f32, y: f32, align: Align2, words: &str, size: f32, color: Color32, shown: f32) {
        if shown <= 0.0 || self.small {
            return;
        }
        self.painter.text(
            self.at(x, y + 0.6 * (1.0 - shown)),
            align,
            words,
            theme::body(size * self.unit),
            theme::with_alpha(color, shown),
        );
    }

    fn bold(&self, x: f32, y: f32, align: Align2, words: &str, size: f32, color: Color32, shown: f32) {
        if shown <= 0.0 {
            return;
        }
        self.painter.text(
            self.at(x, y + 0.6 * (1.0 - shown)),
            align,
            words,
            theme::heading_bold(size * self.unit / 0.86),
            theme::with_alpha(color, shown),
        );
    }

    fn line(&self, points: &[(f32, f32)], width: f32, color: Color32) {
        self.painter.add(Shape::line(
            points.iter().map(|&(x, y)| self.at(x, y)).collect(),
            Stroke::new(width * self.unit, color),
        ));
    }

    fn disc(&self, x: f32, y: f32, radius: f32, color: Color32) {
        self.painter.circle_filled(self.at(x, y), radius * self.unit, color);
    }

    fn ring(&self, x: f32, y: f32, radius: f32, width: f32, color: Color32) {
        self.painter
            .circle_stroke(self.at(x, y), radius * self.unit, Stroke::new(width * self.unit, color));
    }

    fn block(&self, x: f32, y: f32, wide: f32, high: f32, round: f32, color: Color32) {
        self.painter.rect_filled(
            Rect::from_min_size(self.at(x, y), egui::vec2(wide * self.unit, high * self.unit)),
            round * self.unit,
            color,
        );
    }

    fn glow(&self, x: f32, y: f32, radius: f32, color: Color32, strength: f32) {
        theme::glow(self.painter, self.at(x, y), radius * self.unit, color, strength);
    }

    fn arrow(&self, from: (f32, f32), to: (f32, f32), width: f32, color: Color32) {
        let (a, b) = (self.at(from.0, from.1), self.at(to.0, to.1));
        let along = (b - a).normalized();
        let across = egui::vec2(-along.y, along.x);
        let head = 1.6 * self.unit;
        self.painter
            .line_segment([a, b - along * head * 0.8], Stroke::new(width * self.unit, color));
        self.painter.add(Shape::convex_polygon(
            vec![b, b - along * head + across * head * 0.55, b - along * head - across * head * 0.55],
            color,
            Stroke::NONE,
        ));
    }

    /// Dots that travel along a path, `apart` units from one to the next, `speed` units a
    /// second. A closed path is gone round and round.
    fn flow(&self, points: &[(f32, f32)], apart: f32, speed: f32, radius: f32, color: Color32) {
        self.flow_at(points, apart, self.clock * speed, radius, color);
    }

    /// The same, for dots that have gone `gone` units along the path: for a flow that speeds
    /// up, slows down or turns back.
    fn flow_at(&self, points: &[(f32, f32)], apart: f32, gone: f32, radius: f32, color: Color32) {
        let lengths: Vec<f32> = points
            .windows(2)
            .map(|pair| ((pair[1].0 - pair[0].0).powi(2) + (pair[1].1 - pair[0].1).powi(2)).sqrt())
            .collect();
        let whole: f32 = lengths.iter().sum();
        if whole <= 0.0 || apart <= 0.0 {
            return;
        }
        let mut along = gone.rem_euclid(apart);
        while along < whole {
            let mut left = along;
            for (pair, length) in points.windows(2).zip(&lengths) {
                if left <= *length {
                    let share = left / length.max(1e-4);
                    let x = pair[0].0 + (pair[1].0 - pair[0].0) * share;
                    let y = pair[0].1 + (pair[1].1 - pair[0].1) * share;
                    self.disc(x, y, radius * 1.9, theme::with_alpha(color, 0.18));
                    self.disc(x, y, radius, color);
                    break;
                }
                left -= length;
            }
            along += apart;
        }
    }

    fn dashes(&self, from: (f32, f32), to: (f32, f32), width: f32, color: Color32) {
        self.painter.extend(Shape::dashed_line(
            &[self.at(from.0, from.1), self.at(to.0, to.1)],
            Stroke::new(width * self.unit, color),
            0.9 * self.unit,
            0.9 * self.unit,
        ));
    }

    /// A part of a map: a patch that lights up when it is named.
    fn patch(&self, x: f32, y: f32, wide: f32, high: f32, named: f32) {
        let rect = Rect::from_min_size(self.at(x, y), egui::vec2(wide * self.unit, high * self.unit));
        self.painter.rect_filled(
            rect,
            0.7 * self.unit,
            theme::mix(Color32::from_rgb(20, 20, 23), Color32::from_rgb(40, 40, 45), named),
        );
        // It flashes as it is named, and keeps a thin edge afterwards.
        let flash = (4.0 * named * (1.0 - named)).max(0.3 * named);
        self.painter.rect_stroke(
            rect,
            0.7 * self.unit,
            Stroke::new(0.22 * self.unit, theme::with_alpha(theme::GOLD, flash)),
            egui::StrokeKind::Inside,
        );
    }

    /// A sine wave from `x0` to `x1` about the height `y`, `long` units from crest to crest,
    /// moving to the right at `speed` units a second.
    fn wave(&self, x0: f32, x1: f32, y: f32, high: f32, long: f32, speed: f32, width: f32, color: Color32) {
        let steps = ((x1 - x0).abs() * 3.0) as usize + 2;
        let points: Vec<Pos2> = (0..=steps)
            .map(|step| {
                let x = x0 + (x1 - x0) * step as f32 / steps as f32;
                let turn = TAU * (x - self.clock * speed) / long;
                self.at(x, y - high * turn.sin())
            })
            .collect();
        self.painter
            .add(Shape::line(points, Stroke::new(width * self.unit, color)));
    }
}

/// Draws a stage of a drawing on the board.
pub fn draw(painter: &Painter, rect: Rect, figure: Figure, stage: u8, since: f32, clock: f64) {
    draw_at(painter, rect, figure, stage, since, clock, false);
}

/// Draws a drawing small, as the picture of a lesson: all of its stage there, and without
/// its fine print, which nobody could read at that size.
pub fn draw_small(painter: &Painter, rect: Rect, figure: Figure, stage: u8, clock: f64) {
    draw_at(painter, rect, figure, stage, 99.0, clock, true);
}

fn draw_at(painter: &Painter, rect: Rect, figure: Figure, stage: u8, since: f32, clock: f64, small: bool) {
    // A hundred units wide and fifty high, in the middle of what room there is.
    let unit = (rect.width() / 100.0).min(rect.height() / 50.0);
    let board = Rect::from_center_size(rect.center(), egui::vec2(100.0 * unit, 50.0 * unit));
    let pen = Pen {
        painter,
        rect: board,
        unit,
        stage,
        since,
        clock: clock as f32,
        small,
    };
    match figure {
        Figure::Water => water(&pen),
        Figure::Ohm => ohm(&pen),
        Figure::Drop => drop_of(&pen),
        Figure::Divider => divider(&pen),
        Figure::Charge => charge(&pen),
        Figure::Valve => valve(&pen),
        Figure::Tap => tap(&pen),
        Figure::Lever => lever(&pen),
        Figure::Wave => wave(&pen),
        Figure::Bounce => bounce(&pen),
        Figure::Smith => smith(&pen),
        Figure::Reach => reach(&pen),
        Figure::Screen => screen(&pen),
        Figure::Bench => bench(&pen),
        Figure::Live => live(&pen),
        Figure::Signal => signal(&pen),
        Figure::Wheel => wheel(&pen),
        Figure::Sheet(lines) => sheet_small(&pen, lines),
        Figure::Working(lines) => working(&pen, lines),
        Figure::Formula(formula) => formula_shown(&pen, formula),
        Figure::Kinds(kinds) => kinds_shown(&pen, kinds),
        Figure::Table(table) => table_shown(&pen, table),
        Figure::Combine => combine(&pen),
        Figure::Standing => standing(&pen),
        Figure::Reactance => reactance(&pen),
        Figure::Decibel => decibel(&pen),
        Figure::Spectrum => spectrum(&pen),
        Figure::Propagation => propagation(&pen),
        Figure::Budget => budget(&pen),
        Figure::SmithHand => smith_hand(&pen),
        Figure::Aerial(aerial) => aerial_shown(&pen, aerial),
        Figure::Modulated(scheme) => modulated(&pen, scheme),
        Figure::ScopeRead => scope_read(&pen),
        Figure::Rectify => rectify(&pen),
        Figure::Program => program(&pen),
        Figure::Pins => pins(&pen),
        Figure::Pwm => pwm(&pen),
        Figure::Adc => adc(&pen),
        Figure::Bus => bus(&pen),
        Figure::Reflect => reflect(&pen),
        Figure::Isp => isp(&pen),
        Figure::Seat => seat(&pen),
        Figure::Icsp => icsp(&pen),
        Figure::Toolchain => toolchain(&pen),
        Figure::Buzz => buzz(&pen),
        Figure::Astable => astable(&pen),
        Figure::Radar => radar(&pen),
    }
}

/// How many stages a drawing has: a lesson may not ask for one past the last.
#[cfg(test)]
pub fn stages(figure: Figure) -> u8 {
    match figure {
        Figure::Water => 5,
        Figure::Ohm => 4,
        Figure::Drop => 4,
        Figure::Divider => 4,
        Figure::Charge => 4,
        Figure::Valve => 4,
        Figure::Tap => 5,
        Figure::Lever => 4,
        Figure::Wave => 4,
        Figure::Bounce => 5,
        Figure::Smith => 8,
        Figure::Reach => 4,
        Figure::Screen => 2,
        Figure::Bench => 2,
        Figure::Live => 1,
        Figure::Signal => 5,
        Figure::Wheel => 4,
        // Nothing written yet, and then a stage for every line.
        Figure::Sheet(lines) | Figure::Working(lines) => lines.len() as u8 + 1,
        // The formula, then a stage for every piece pointed at and every line of numbers.
        Figure::Formula(formula) => (1 + formula.points.len() + formula.with.len()) as u8,
        Figure::Kinds(kinds) => kinds.len() as u8,
        Figure::Table(table) => table.rows.len() as u8,
        Figure::Combine => 4,
        Figure::Standing => 5,
        Figure::Reactance => 4,
        Figure::Decibel => 5,
        Figure::Spectrum => 6,
        Figure::Propagation => 4,
        Figure::Budget => 5,
        Figure::SmithHand => 6,
        Figure::Aerial(_) => 4,
        Figure::Modulated(_) => 4,
        Figure::ScopeRead => 5,
        Figure::Rectify => 4,
        Figure::Program => 5,
        Figure::Pins => 4,
        Figure::Pwm => 4,
        Figure::Adc => 4,
        Figure::Bus => 5,
        Figure::Reflect => 4,
        Figure::Isp => 5,
        Figure::Seat => 5,
        Figure::Icsp => 4,
        Figure::Toolchain => 4,
        Figure::Buzz => 5,
        Figure::Astable => 5,
        Figure::Radar => 7,
    }
}

/// A pump pushes water round a pipe; a narrow place holds it back.
fn water(pen: &Pen) {
    // The pipe: a ring with round corners. The pump is on the left, the narrow place on
    // the right.
    let path = [
        (36.0, 12.0), (64.0, 12.0), (68.0, 16.0), (68.0, 34.0), (64.0, 38.0), (36.0, 38.0),
        (32.0, 34.0), (32.0, 16.0), (36.0, 12.0),
    ];
    pen.line(&path, 3.4, PIPE);
    // How hard the pump pushes and how narrow the narrow place is change in the last stages.
    let push = 1.0 + pen.shown(3) - 0.0;
    let narrow = 1.0 + 1.2 * pen.shown(4);
    let speed = 9.0 * push / narrow;
    if pen.stage >= 1 {
        pen.flow(&path, 4.2, speed, 0.55, theme::GOLD);
    }
    // The narrow place: the pipe pinched from both sides.
    let pinch = 0.9 + 0.5 * (narrow - 1.0);
    for side in [-1.0f32, 1.0] {
        pen.painter.add(Shape::convex_polygon(
            vec![
                pen.at(68.0 + side * 1.9, 19.0),
                pen.at(68.0 + side * 1.9, 31.0),
                pen.at(68.0 + side * (1.9 - pinch), 27.0),
                pen.at(68.0 + side * (1.9 - pinch), 23.0),
            ],
            theme::mix(theme::PANEL, theme::GOLD, 0.25 * pen.shown(2)),
            Stroke::NONE,
        ));
    }
    // The pump.
    let lively = 0.5 + 0.5 * (pen.clock * 3.0 * push).sin();
    pen.glow(32.0, 25.0, 7.0 + 2.0 * pen.shown(3), theme::GOLD, 0.16 + 0.2 * pen.shown(3) * lively);
    pen.disc(32.0, 25.0, 4.2, theme::PANEL_RAISED);
    pen.ring(32.0, 25.0, 4.2, 0.35, INK);
    pen.painter.add(Shape::convex_polygon(
        vec![pen.at(30.4, 26.8), pen.at(33.6, 26.8), pen.at(32.0, 22.8)],
        theme::GOLD,
        Stroke::NONE,
    ));

    pen.bold(5.0, 20.5, Align2::LEFT_CENTER, "Voltage", 2.4, Color32::WHITE, pen.shown(0));
    pen.text(5.0, 24.0, Align2::LEFT_CENTER, "the push", 1.9, DIM, pen.shown(0));
    pen.text(5.0, 30.5, Align2::LEFT_CENTER, "a battery\nis the pump", 1.6, DIM, pen.shown(0));
    pen.bold(50.0, 5.5, Align2::CENTER_CENTER, "Current", 2.4, Color32::WHITE, pen.shown(1));
    pen.text(50.0, 8.6, Align2::CENTER_CENTER, "the flow", 1.9, DIM, pen.shown(1));
    if pen.shown(1) > 0.0 {
        pen.arrow((43.0, 16.5), (57.0, 16.5), 0.3, theme::with_alpha(theme::GOLD, pen.shown(1)));
    }
    pen.bold(75.0, 20.5, Align2::LEFT_CENTER, "Resistance", 2.4, Color32::WHITE, pen.shown(2));
    pen.text(75.0, 24.0, Align2::LEFT_CENTER, "the narrow place", 1.9, DIM, pen.shown(2));
    pen.text(75.0, 30.5, Align2::LEFT_CENTER, "a resistor holds\nthe flow back", 1.6, DIM, pen.shown(2));
    pen.bold(50.0, 44.5, Align2::CENTER_CENTER, "Twice the push: twice the flow", 2.1, theme::GOLD, pen.shown(3) * (1.0 - pen.shown(4)));
    pen.bold(50.0, 44.5, Align2::CENTER_CENTER, "Twice as narrow: half the flow", 2.1, theme::GOLD, pen.shown(4));
}

/// A formula set large: what is on top, what is below, and what it comes to.
fn fraction(pen: &Pen, x: f32, y: f32, left: &str, top: &str, bottom: &str, right: &str, size: f32, shown: f32) {
    pen.bold(x - 1.5, y, Align2::RIGHT_CENTER, left, size, Color32::WHITE, shown);
    pen.bold(x + 8.0, y - 2.4, Align2::CENTER_CENTER, top, size * 0.9, Color32::WHITE, shown);
    pen.bold(x + 8.0, y + 2.6, Align2::CENTER_CENTER, bottom, size * 0.9, Color32::WHITE, shown);
    if shown > 0.0 {
        pen.line(&[(x + 0.5, y), (x + 15.5, y)], 0.28, theme::with_alpha(Color32::WHITE, shown));
    }
    pen.bold(x + 17.5, y, Align2::LEFT_CENTER, right, size, theme::GOLD, shown);
}

/// Ohm's law: the flow is the push divided by what holds it back.
fn ohm(pen: &Pen) {
    let numbers = pen.shown(1);
    pen.bold(50.0, 6.0, Align2::CENTER_CENTER, "Ohm's law", 2.2, DIM, pen.shown(0));
    // The letters, and under each what it stands for.
    fraction(pen, 34.0, 19.0, "I  =", "V", "R", "", 4.4, pen.shown(0) * (1.0 - numbers));
    fraction(pen, 34.0, 19.0, "I  =", "9 V", "470 Ω", "", 4.0, numbers);
    pen.bold(56.0, 19.0, Align2::LEFT_CENTER, "=  19 mA", 4.0, theme::GOLD, pen.shown(2));
    for (x, letter, means) in [
        (20.0, "I", "current: the flow,\nin amperes"),
        (50.0, "V", "voltage: the push,\nin volts"),
        (80.0, "R", "resistance: what holds\nit back, in ohms"),
    ] {
        pen.bold(x, 33.0, Align2::CENTER_CENTER, letter, 2.6, theme::GOLD, pen.shown(0));
        pen.text(x, 38.5, Align2::CENTER_CENTER, means, 1.6, DIM, pen.shown(0));
    }
    pen.text(
        50.0,
        46.5,
        Align2::CENTER_CENTER,
        "The same law turned round:   V = I × R      R = V / I",
        1.8,
        INK,
        pen.shown(3),
    );
}

/// The battery's 9 V, shared between the LED and its resistor.
fn drop_of(pen: &Pen) {
    let split = pen.shown(1);
    // One bar for the whole voltage; then the part the LED keeps is told from the rest.
    pen.block(14.0, 8.0, 9.0, 34.0, 0.8, theme::mix(INK, Color32::from_rgb(120, 120, 130), split));
    let led = 34.0 * 2.0 / 9.0;
    pen.block(14.0, 42.0 - led * split, 9.0, led * split, 0.8, theme::RED);
    pen.bold(18.5, 4.5, Align2::CENTER_CENTER, "9 V", 2.4, Color32::WHITE, pen.shown(0));
    pen.text(18.5, 45.5, Align2::CENTER_CENTER, "from the battery", 1.5, DIM, pen.shown(0));
    pen.bold(26.0, 42.0 - 0.5 * led, Align2::LEFT_CENTER, "2 V", 2.2, theme::RED, split);
    pen.text(33.0, 42.0 - 0.5 * led, Align2::LEFT_CENTER, "the LED keeps these", 1.6, DIM, split);
    pen.bold(26.0, 21.0, Align2::LEFT_CENTER, "7 V", 2.2, Color32::WHITE, split);
    pen.text(33.0, 21.0, Align2::LEFT_CENTER, "are left for the resistor", 1.6, DIM, split);
    // What that makes through 470 Ω, and the rule for any LED.
    fraction(pen, 64.0, 15.0, "I  =", "7 V", "470 Ω", "=  15 mA", 2.6, pen.shown(2));
    pen.text(63.0, 30.0, Align2::LEFT_CENTER, "For any LED and any supply:", 1.6, DIM, pen.shown(3));
    fraction(pen, 64.0, 38.0, "R  =", "supply − LED", "current", "", 2.0, pen.shown(3));
}

/// Two resistors in a row share the voltage in proportion to their sizes.
fn divider(pen: &Pen) {
    let equal = pen.shown(3);
    // The top resistor is 1 kΩ; the bottom one 2 kΩ, and at the end 1 kΩ like the top.
    let lower = 2.0 - equal;
    let meet = 8.0 + 34.0 / (1.0 + lower);
    pen.line(&[(30.0, 8.0), (30.0, 42.0)], 0.3, FAINT);
    pen.block(27.0, 8.0, 6.0, meet - 8.0, 0.8, Color32::from_rgb(120, 120, 130));
    pen.block(27.0, meet, 6.0, 42.0 - meet, 0.8, theme::GOLD);
    pen.bold(18.0, 8.0, Align2::RIGHT_CENTER, "9 V", 2.2, Color32::WHITE, pen.shown(0));
    pen.bold(18.0, 42.0, Align2::RIGHT_CENTER, "0 V", 2.2, DIM, pen.shown(0));
    pen.text(36.0, 0.5 * (8.0 + meet), Align2::LEFT_CENTER, "1 kΩ", 1.8, INK, pen.shown(0));
    let size = if equal > 0.5 { "1 kΩ" } else { "2 kΩ" };
    pen.text(36.0, 0.5 * (meet + 42.0), Align2::LEFT_CENTER, size, 1.8, INK, pen.shown(0));
    // The point between them, and what it is at.
    if pen.shown(1) > 0.0 {
        pen.line(&[(33.0, meet), (48.0, meet)], 0.3, theme::with_alpha(theme::GOLD, pen.shown(1)));
        pen.disc(48.0, meet, 0.9, theme::with_alpha(theme::GOLD, pen.shown(1)));
    }
    let volts = 9.0 * lower / (1.0 + lower);
    pen.bold(50.5, meet, Align2::LEFT_CENTER, &format!("{volts:.1} V"), 2.6, theme::GOLD, pen.shown(1));
    pen.text(50.5, meet + 4.0, Align2::LEFT_CENTER, "between the two", 1.5, DIM, pen.shown(1));
    fraction(pen, 72.0, 14.0, "Vout  =  V ×", "R2", "R1 + R2", "", 2.0, pen.shown(2));
    pen.text(
        66.0,
        24.5,
        Align2::LEFT_CENTER,
        "the larger resistor\nkeeps the larger share",
        1.6,
        DIM,
        pen.shown(2),
    );
    pen.bold(66.0, 36.0, Align2::LEFT_CENTER, "Two alike: exactly half", 1.9, theme::GOLD, equal);
}

/// A capacitor fills like a tank through a narrow pipe: fast at first, then ever slower.
fn charge(pen: &Pen) {
    let slow = 1.0 + pen.shown(3);
    // The level rises over a few seconds, and starts again.
    let time = (pen.clock.rem_euclid(5.0 * slow)) / slow;
    let level = 1.0 - (-time / 1.0).exp();
    // The tank, the pipe into it and the reservoir that feeds it.
    pen.block(8.0, 10.0, 12.0, 6.0, 0.6, theme::mix(theme::PANEL_RAISED, theme::GOLD, 0.5));
    pen.text(14.0, 6.5, Align2::CENTER_CENTER, "battery", 1.5, DIM, pen.shown(0));
    pen.line(&[(20.0, 13.0), (27.0, 13.0), (27.0, 20.0)], 0.9, PIPE);
    pen.text(31.5, 13.0, Align2::LEFT_CENTER, "resistor:\na narrow pipe", 1.4, DIM, pen.shown(0));
    pen.line(&[(20.0, 20.0), (20.0, 42.0), (36.0, 42.0), (36.0, 20.0)], 0.5, INK);
    pen.block(20.3, 42.0 - 21.0 * level, 15.4, 21.0 * level, 0.0, theme::with_alpha(theme::GOLD, 0.75));
    if level < 0.97 {
        pen.flow(&[(27.0, 14.0), (27.0, 42.0 - 21.0 * level)], 2.2, 9.0 * (1.0 - level) + 1.0, 0.4, LIGHT);
    }
    pen.text(28.0, 46.0, Align2::CENTER_CENTER, "capacitor: a tank", 1.5, DIM, pen.shown(0));
    // Its voltage against time.
    let (x0, y0, wide, high) = (52.0, 40.0, 40.0, 26.0);
    if pen.shown(1) > 0.0 {
        let line = theme::with_alpha(FAINT, pen.shown(1));
        pen.line(&[(x0, y0 - high - 2.0), (x0, y0), (x0 + wide, y0)], 0.25, line);
        pen.line(&[(x0, y0 - high), (x0 + wide, y0 - high)], 0.15, line);
        let curve: Vec<(f32, f32)> = (0..=60)
            .map(|step| {
                let seconds = 5.0 * step as f32 / 60.0;
                (x0 + wide * seconds / 5.0, y0 - high * (1.0 - (-seconds / slow).exp()))
            })
            .collect();
        pen.line(&curve, 0.4, theme::with_alpha(INK, pen.shown(1)));
        let now = (time * slow).min(5.0);
        pen.disc(x0 + wide * now / 5.0, y0 - high * (1.0 - (-now / slow).exp()), 0.9, theme::GOLD);
        pen.text(x0 - 1.5, y0 - high, Align2::RIGHT_CENTER, "full", 1.4, DIM, pen.shown(1));
        pen.text(x0 + wide, y0 + 2.5, Align2::RIGHT_CENTER, "time", 1.4, DIM, pen.shown(1));
    }
    if pen.shown(2) > 0.0 {
        let tau = x0 + wide * slow / 5.0;
        let mark = theme::with_alpha(theme::GOLD, pen.shown(2));
        pen.line(&[(tau, y0), (tau, y0 - 0.632 * high), (x0, y0 - 0.632 * high)], 0.2, mark);
        pen.bold(tau, y0 + 2.6, Align2::CENTER_CENTER, "R × C", 1.7, theme::GOLD, pen.shown(2));
        pen.text(x0 - 1.5, y0 - 0.632 * high, Align2::RIGHT_CENTER, "63 %", 1.4, theme::GOLD, pen.shown(2));
    }
    pen.bold(72.0, 6.0, Align2::CENTER_CENTER, "Bigger R or C: slower", 1.9, theme::GOLD, pen.shown(3));
}

/// A diode is a flap in the pipe: the flow opens it one way and shuts it the other.
fn valve(pen: &Pen) {
    let back = pen.stage == 1;
    pen.line(&[(10.0, 20.0), (90.0, 20.0)], 6.0, PIPE);
    // The flap hangs from the top of the pipe, in the middle.
    let open = if back { 0.0 } else { 0.5 + 0.08 * (pen.clock * 5.0).sin() };
    let swing = open * 1.1;
    let tip = (50.0 + 5.6 * swing.sin(), 17.2 + 5.6 * swing.cos());
    pen.line(&[(50.0, 17.2), tip], 0.8, if back { theme::RED } else { INK });
    pen.disc(50.0, 17.2, 0.8, INK);
    if back {
        // Pushed from the other side, the flap is pressed shut and nothing passes.
        pen.flow(&[(90.0, 20.0), (52.5, 20.0)], 5.0, 0.0, 0.6, theme::with_alpha(theme::GOLD, 0.5));
        pen.bold(72.0, 30.0, Align2::CENTER_CENTER, "Blocked", 2.4, theme::RED, pen.shown(1));
        pen.arrow((84.0, 12.0), (62.0, 12.0), 0.3, theme::with_alpha(theme::RED, pen.shown(1)));
    } else {
        pen.flow(&[(10.0, 20.0), (90.0, 20.0)], 5.0, 11.0, 0.6, theme::GOLD);
        pen.arrow((16.0, 12.0), (38.0, 12.0), 0.3, theme::GOLD);
        pen.bold(28.0, 30.0, Align2::CENTER_CENTER, "This way: it opens", 2.2, Color32::WHITE, pen.shown(0));
    }
    pen.text(
        50.0,
        36.5,
        Align2::CENTER_CENTER,
        "It takes about 0.7 V of push to open it",
        1.8,
        theme::GOLD,
        pen.shown(2),
    );
    // What that does to a current that goes to and fro: only the halves one way get through.
    if pen.shown(3) > 0.0 {
        let shown = pen.shown(3);
        pen.text(22.0, 42.0, Align2::CENTER_CENTER, "to and fro in", 1.4, DIM, shown);
        pen.text(78.0, 42.0, Align2::CENTER_CENTER, "one way out", 1.4, DIM, shown);
        let wave = |x0: f32, clip: bool| -> Vec<(f32, f32)> {
            (0..=48)
                .map(|step| {
                    let x = step as f32 / 48.0;
                    let y = (TAU * 2.0 * x).sin();
                    (x0 + 22.0 * x, 46.5 - 2.6 * if clip { y.max(0.0) } else { y })
                })
                .collect()
        };
        pen.line(&wave(11.0, false), 0.3, theme::with_alpha(INK, shown));
        pen.line(&wave(67.0, true), 0.3, theme::with_alpha(theme::GOLD, shown));
    }
}

/// A transistor is a tap in a wide pipe that a small flow from the side opens.
fn tap(pen: &Pen) {
    let open = pen.shown(1);
    let by_pressure = pen.shown(4);
    // The wide pipe from top to bottom, and the thin one that comes in from the left.
    pen.line(&[(50.0, 5.0), (50.0, 45.0)], 6.0, PIPE);
    pen.line(&[(18.0, 25.0), (46.4, 25.0)], 2.0, PIPE);
    if open > 0.0 {
        pen.flow(&[(50.0, 5.0), (50.0, 45.0)], 4.0, 13.0 * open, 0.75, theme::GOLD);
    }
    if open > 0.0 && by_pressure < 0.5 {
        pen.flow(&[(18.0, 25.0), (46.0, 25.0)], 3.0, 5.0, 0.32, LIGHT);
    }
    // The slide that shuts the wide pipe: it is drawn back as the tap opens.
    pen.block(47.0 - 5.6 * open, 23.6, 6.0, 2.8, 0.5, INK);
    pen.text(52.0 + 5.0, 8.0, Align2::LEFT_CENTER, "collector", 1.5, DIM, pen.shown(0));
    pen.text(52.0 + 5.0, 42.0, Align2::LEFT_CENTER, "emitter", 1.5, DIM, pen.shown(0));
    let side = if by_pressure > 0.5 { "gate" } else { "base" };
    pen.text(18.0, 21.0, Align2::LEFT_CENTER, side, 1.5, DIM, pen.shown(0));
    pen.bold(78.0, 18.0, Align2::CENTER_CENTER, "Shut", 2.4, DIM, pen.shown(0) * (1.0 - open));
    pen.text(78.0, 23.0, Align2::CENTER_CENTER, "nothing comes in\nfrom the side", 1.6, FAINT, pen.shown(0) * (1.0 - open));
    pen.bold(78.0, 18.0, Align2::CENTER_CENTER, "Open", 2.4, theme::GOLD, open * (1.0 - by_pressure));
    pen.text(78.0, 23.5, Align2::CENTER_CENTER, "a small flow opens it\nfor a large one", 1.6, DIM, open * (1.0 - pen.shown(2)));
    pen.text(78.0, 23.5, Align2::CENTER_CENTER, "0.1 mA in at the side:\n10 mA through, a hundred times", 1.6, INK, pen.shown(2) * (1.0 - pen.shown(3)));
    // As a switch: what hangs on the wide pipe is on or off.
    if pen.shown(3) > 0.0 && by_pressure < 0.5 {
        pen.glow(50.0, 4.0, 8.0, theme::RED, 0.6 * pen.shown(3));
        pen.disc(50.0, 4.0, 1.6, theme::with_alpha(theme::RED, pen.shown(3)));
        pen.text(78.0, 23.5, Align2::CENTER_CENTER, "so a weak signal can switch\nan LED, a motor, a relay", 1.6, INK, pen.shown(3));
    }
    pen.bold(78.0, 18.0, Align2::CENTER_CENTER, "MOSFET", 2.4, theme::GOLD, by_pressure);
    pen.text(78.0, 23.5, Align2::CENTER_CENTER, "its tap is turned by voltage alone:\nnothing flows into the gate", 1.6, INK, by_pressure);
}

/// An op-amp with two resistors is a lever: the output moves the other way, further.
fn lever(pen: &Pen) {
    let tilt = 0.16 * (pen.clock * 1.4).sin() * pen.shown(1);
    // Past the supply it cannot go: the far end stops there.
    let tilt = if pen.stage >= 3 { (tilt * 2.4).clamp(-0.2, 0.2) } else { tilt };
    let (pivot_x, pivot_y) = (36.0, 27.0);
    let end = |arm: f32| (pivot_x + arm * tilt.cos(), pivot_y + arm * tilt.sin());
    let (near, far) = (end(-10.0), end(30.0));
    pen.line(&[near, far], 0.7, INK);
    pen.painter.add(Shape::convex_polygon(
        vec![pen.at(pivot_x, pivot_y + 0.4), pen.at(pivot_x - 2.6, pivot_y + 6.0), pen.at(pivot_x + 2.6, pivot_y + 6.0)],
        theme::PANEL_HOVER,
        Stroke::NONE,
    ));
    pen.disc(near.0, near.1, 1.0, LIGHT);
    pen.disc(far.0, far.1, 1.0, theme::GOLD);
    pen.text(pivot_x, pivot_y + 8.5, Align2::CENTER_CENTER, "held at 0 V", 1.4, DIM, pen.shown(0));
    pen.text(pivot_x - 5.0, pivot_y - 5.0, Align2::CENTER_CENTER, "1 kΩ", 1.6, INK, pen.shown(0));
    pen.text(pivot_x + 15.0, pivot_y - 5.0, Align2::CENTER_CENTER, "3 kΩ", 1.6, INK, pen.shown(0));
    pen.text(near.0, 12.0, Align2::CENTER_CENTER, "input", 1.6, LIGHT, pen.shown(0));
    pen.text(far.0, 12.0, Align2::CENTER_CENTER, "output", 1.6, theme::GOLD, pen.shown(0));
    pen.bold(84.0, 8.0, Align2::CENTER_CENTER, "the other way,\nthree times as far", 1.7, Color32::WHITE, pen.shown(1) * (1.0 - pen.shown(2)));
    fraction(pen, 30.0, 43.0, "gain  = −", "Rf", "Rin", "= −3", 2.0, pen.shown(2));
    if pen.shown(3) > 0.0 {
        let rail = theme::with_alpha(theme::RED, pen.shown(3));
        for y in [pivot_y - 6.2, pivot_y + 6.2] {
            pen.painter.extend(Shape::dashed_line(
                &[pen.at(58.0, y), pen.at(72.0, y)],
                Stroke::new(0.25 * pen.unit, rail),
                0.8 * pen.unit,
                0.8 * pen.unit,
            ));
        }
        pen.text(74.0, pivot_y, Align2::LEFT_CENTER, "the supply: the output\ncannot go past it", 1.6, theme::RED, pen.shown(3));
    }
}

/// A radio wave: how long it is, how fast it goes to and fro, and the antenna that fits it.
fn wave(pen: &Pen) {
    let two = pen.shown(2);
    let antennas = pen.shown(3);
    if two < 1.0 {
        pen.line(&[(10.0, 14.0), (10.0, 30.0)], 0.5, theme::with_alpha(INK, 1.0 - two));
        pen.wave(13.0, 92.0, 22.0, 6.0, 20.0, 9.0, 0.45, theme::with_alpha(theme::GOLD, 1.0 - two));
        pen.text(50.0, 38.0, Align2::CENTER_CENTER, "electricity and magnetism, travelling at the speed of light", 1.7, DIM, pen.shown(0) * (1.0 - pen.shown(1)));
    }
    // One wave, from crest to crest.
    let length = pen.shown(1) * (1.0 - two);
    if length > 0.0 {
        let mark = theme::with_alpha(INK, length);
        pen.line(&[(40.0, 10.0), (40.0, 12.5), (60.0, 12.5), (60.0, 10.0)], 0.25, mark);
        pen.bold(50.0, 8.0, Align2::CENTER_CENTER, "one wave: its wavelength", 1.8, Color32::WHITE, length);
        pen.text(50.0, 38.0, Align2::CENTER_CENTER, "how many pass in a second is its frequency", 1.7, DIM, length);
    }
    // Two radios: the faster the wave goes to and fro, the shorter it is.
    if two > 0.0 {
        for (y, long, name, facts) in [
            (14.0, 27.0, "433 MHz", "LoRa: each wave 69 cm long"),
            (34.0, 5.0, "2.4 GHz", "Wi-Fi, Bluetooth: each wave 12.5 cm"),
        ] {
            pen.wave(30.0, 92.0, y, 3.4, long, 7.0, 0.4, theme::with_alpha(theme::GOLD, two));
            pen.bold(7.0, y - 1.5, Align2::LEFT_CENTER, name, 2.0, Color32::WHITE, two);
            pen.text(7.0, y + 2.0, Align2::LEFT_CENTER, facts, 1.35, DIM, two * (1.0 - antennas));
        }
        pen.text(50.0, 24.5, Align2::CENTER_CENTER, "faster to and fro, shorter wave", 1.6, FAINT, two * (1.0 - antennas));
    }
    if antennas > 0.0 {
        for (y, high, says) in [(14.0, 6.6, "quarter wave: 17 cm"), (34.0, 1.3, "quarter wave: 3 cm")] {
            pen.line(&[(24.0, y + 3.4), (24.0, y + 3.4 - high * antennas)], 0.6, LIGHT);
            pen.line(&[(21.0, y + 3.4), (27.0, y + 3.4)], 0.3, INK);
            pen.text(7.0, y + 2.0, Align2::LEFT_CENTER, says, 1.35, LIGHT, antennas);
        }
        pen.bold(50.0, 46.0, Align2::CENTER_CENTER, "A good antenna is about a quarter of its wave", 1.9, theme::GOLD, antennas);
    }
}

/// A burst of wave on a line: where it is, and how tall.
fn burst(pen: &Pen, middle: f32, y: f32, high: f32, color: Color32) {
    let points: Vec<Pos2> = (0..=60)
        .map(|step| {
            let x = middle - 9.0 + 18.0 * step as f32 / 60.0;
            let away = (x - middle) / 4.2;
            pen.at(x.clamp(20.0, 84.0), y - high * (-away * away).exp() * (TAU * (x - middle) / 3.6).sin())
        })
        .collect();
    pen.painter
        .add(Shape::line(points, Stroke::new(0.4 * pen.unit, color)));
}

/// The radio sends a wave down the line. What the antenna does not take comes back.
fn bounce(pen: &Pen) {
    let (line, from, to) = (22.0, 20.0, 84.0);
    pen.block(8.0, line - 6.0, 12.0, 12.0, 1.6, theme::PANEL_RAISED);
    pen.text(14.0, line, Align2::CENTER_CENTER, "radio", 1.6, INK, 1.0);
    pen.line(&[(from, line), (to, line)], 0.3, FAINT);
    pen.line(&[(to + 3.0, line + 7.0), (to + 3.0, line - 7.0)], 0.5, INK);
    pen.line(&[(to, line), (to + 3.0, line)], 0.3, INK);
    pen.text(to + 3.0, line + 10.0, Align2::CENTER_CENTER, "antenna", 1.6, INK, 1.0);
    pen.text(52.0, line + 5.0, Align2::CENTER_CENTER, "the line between them", 1.4, FAINT, pen.shown(0) * (1.0 - pen.shown(1)));
    if pen.stage >= 1 {
        // Out for the first half of every round, back for the second.
        let back = if pen.stage >= 2 { 0.35 } else { 0.0 };
        let round = (pen.clock / 3.4).fract();
        if round < 0.5 {
            burst(pen, from + (to - from) * round * 2.0, line, 4.6, theme::GOLD);
        } else {
            let share = (round - 0.5) * 2.0;
            if back > 0.0 {
                burst(pen, to - (to - from) * share, line, 4.6 * back, theme::RED);
            }
            // What the antenna took leaves it as radio.
            for arc in 0..3 {
                let radius = 3.0 + 9.0 * ((share + arc as f32 / 3.0).fract());
                let fade = 1.0 - (share + arc as f32 / 3.0).fract();
                let points: Vec<Pos2> = (0..=10)
                    .map(|step| {
                        let angle = (-50.0 + 100.0 * step as f32 / 10.0).to_radians();
                        pen.at(to + 4.0 + radius * angle.cos(), line + radius * angle.sin())
                    })
                    .collect();
                pen.painter.add(Shape::line(
                    points,
                    Stroke::new(0.3 * pen.unit, theme::with_alpha(theme::GOLD, fade * (1.0 - back))),
                ));
            }
        }
    }
    pen.bold(50.0, 6.0, Align2::CENTER_CENTER, "Matched: all of it goes out", 2.2, theme::GREEN, pen.shown(1) * (1.0 - pen.shown(2)));
    pen.bold(50.0, 6.0, Align2::CENTER_CENTER, "Not matched: part of it bounces back", 2.2, theme::RED, pen.shown(2));
    // How much, as two bars.
    if pen.shown(3) > 0.0 {
        let shown = pen.shown(3);
        pen.block(22.0, 37.0, 56.0 * 0.88 * shown, 2.6, 0.5, INK);
        pen.block(22.0 + 56.0 * 0.88, 37.0, 56.0 * 0.12 * shown, 2.6, 0.5, theme::RED);
        pen.text(22.0, 42.5, Align2::LEFT_CENTER, "88 % goes out", 1.6, INK, shown);
        pen.text(78.0, 42.5, Align2::RIGHT_CENTER, "12 % comes back", 1.6, theme::RED, shown);
    }
    pen.text(
        50.0,
        47.0,
        Align2::CENTER_CENTER,
        "SWR is the name for how much: 1 is perfect, 2 is good enough, more wastes power",
        1.5,
        theme::GOLD,
        pen.shown(4),
    );
}

/// The Smith chart, from a line of resistances to a dot walked to the middle.
fn smith(pen: &Pen) {
    use crate::rf::{self, cx, Element};
    let (mid_x, mid_y, radius) = (50.0, 24.0, 19.0);
    let place = |gamma: rf::Cx| (mid_x + radius * gamma.re as f32, mid_y - radius * gamma.im as f32);
    let plane = pen.shown(1);
    let grid = pen.shown(2);
    // The two halves, the rim and the lines of the map.
    if plane > 0.0 {
        pen.disc(mid_x, mid_y, radius, theme::with_alpha(theme::PANEL, plane));
        pen.ring(mid_x, mid_y, radius, 0.22, theme::with_alpha(FAINT, plane));
        pen.text(mid_x, mid_y - radius - 2.0, Align2::CENTER_CENTER, "acts like a coil", 1.5, DIM, plane * (1.0 - pen.shown(4)));
        pen.text(mid_x, mid_y + radius + 2.0, Align2::CENTER_CENTER, "acts like a capacitor", 1.5, DIM, plane * (1.0 - pen.shown(4)));
    }
    if grid > 0.0 {
        let faint = theme::with_alpha(Color32::from_rgb(52, 52, 58), grid);
        for r in [0.2f32, 0.5, 1.0, 2.0, 5.0] {
            pen.ring(mid_x + radius * r / (1.0 + r), mid_y, radius / (1.0 + r), 0.14, faint);
        }
        for x in [0.5f64, 1.0, 2.0, -0.5, -1.0, -2.0] {
            let arc: Vec<(f32, f32)> = (0..=40)
                .map(|step| {
                    let share = step as f64 / 40.0;
                    place(rf::reflection(cx(share * share / (1.0 - share + 1e-9), x), 1.0))
                })
                .collect();
            pen.line(&arc, 0.14, faint);
        }
    }
    // The line of resistances: nothing at one end, endless at the other, and in the middle
    // what the radio wants.
    pen.line(&[(mid_x - radius, mid_y), (mid_x + radius, mid_y)], 0.3, INK);
    let labels = 1.0 - pen.shown(4);
    for (ohms, name) in [(0.0f32, "0 Ω"), (17.5, "17.5"), (35.0, "35 Ω"), (70.0, "70"), (175.0, "175")] {
        let x = mid_x + radius * (ohms - 35.0) / (ohms + 35.0);
        let wanted = ohms == 35.0;
        pen.line(&[(x, mid_y - 0.8), (x, mid_y + 0.8)], 0.22, if wanted { theme::GOLD } else { INK });
        pen.text(x, mid_y + 2.6, Align2::CENTER_CENTER, name, 1.3, if wanted { theme::GOLD } else { DIM }, pen.shown(0) * labels);
    }
    pen.text(mid_x + radius + 1.5, mid_y, Align2::LEFT_CENTER, "endless:\nnothing connected", 1.3, DIM, pen.shown(0) * labels);
    pen.text(mid_x - radius - 1.5, mid_y, Align2::RIGHT_CENTER, "none:\na short circuit", 1.3, DIM, pen.shown(0) * labels);
    pen.text(mid_x, mid_y - 5.0, Align2::CENTER_CENTER, "what the radio wants", 1.4, theme::GOLD, pen.shown(0) * (1.0 - plane));
    // The middle and the rim.
    let ends = pen.shown(3) * (1.0 - pen.shown(4));
    if pen.shown(3) > 0.0 {
        let beat = (pen.clock * 0.9).fract();
        pen.ring(mid_x, mid_y, 1.2 + 2.6 * beat, 0.2, theme::with_alpha(theme::GOLD, (1.0 - beat) * pen.shown(3)));
        pen.ring(mid_x, mid_y, 1.2, 0.3, theme::with_alpha(theme::GOLD, pen.shown(3)));
    }
    pen.bold(14.0, 8.0, Align2::LEFT_CENTER, "The middle", 1.9, theme::GOLD, ends);
    pen.text(14.0, 12.0, Align2::LEFT_CENTER, "a perfect match:\nnothing comes back", 1.4, DIM, ends);
    pen.bold(86.0, 8.0, Align2::RIGHT_CENTER, "The rim", 1.9, theme::RED, ends);
    pen.text(86.0, 12.0, Align2::RIGHT_CENTER, "everything\ncomes back", 1.4, DIM, ends);
    if ends > 0.0 {
        pen.ring(mid_x, mid_y, radius, 0.3, theme::with_alpha(theme::RED, 0.7 * ends));
    }
    // Our antenna, and the two parts that walk it to the middle.
    let hertz = 2.45e9;
    let antenna = cx(28.0, -22.0);
    let coil = Element::SeriesL(2.339e-9);
    let capacitor = Element::ShuntC(0.928e-12);
    let after_coil = rf::seen_from(&[coil], 0, antenna, hertz);
    let walk = |element: Element, beyond: rf::Cx, share: f32| -> Vec<(f32, f32)> {
        (0..=32)
            .map(|step| {
                let grown = element.grown(f64::from(share) * step as f64 / 32.0);
                place(rf::reflection(rf::seen_from(&[grown], 0, beyond, hertz), 35.0))
            })
            .collect()
    };
    let mut dot = place(rf::reflection(antenna, 35.0));
    let start = dot;
    if pen.stage >= 5 {
        let path = walk(coil, antenna, pen.later(5, 0.5));
        dot = *path.last().unwrap_or(&dot);
        pen.line(&path, 0.4, Color32::from_rgb(56, 189, 248));
    }
    if pen.stage >= 6 {
        let path = walk(capacitor, after_coil, pen.later(6, 0.5));
        dot = *path.last().unwrap_or(&dot);
        pen.line(&path, 0.4, Color32::from_rgb(244, 114, 182));
    }
    if pen.shown(4) > 0.0 {
        pen.disc(start.0, start.1, 0.9, theme::with_alpha(Color32::WHITE, pen.shown(4)));
        pen.ring(dot.0, dot.1, 1.5, 0.35, theme::with_alpha(theme::GOLD, pen.shown(4)));
    }
    let says = |stage: u8, title: &str, words: &str, color: Color32| {
        let shown = if pen.stage == stage { pen.shown(stage) } else { 0.0 };
        pen.bold(4.0, 8.0, Align2::LEFT_CENTER, title, 1.9, color, shown);
        pen.text(4.0, 13.5, Align2::LEFT_CENTER, words, 1.4, DIM, shown);
    };
    says(4, "Our antenna", "the white dot: 28 Ω, and\na little like a capacitor,\nso it sits below the middle", Color32::WHITE);
    says(5, "A coil in series", "lifts the dot,\nround its circle", Color32::from_rgb(56, 189, 248));
    says(6, "A capacitor to ground", "swings it down\ninto the middle", Color32::from_rgb(244, 114, 182));
    says(7, "Matched", "two parts, and all of\nthe power gets through", theme::GREEN);
    if pen.stage >= 7 {
        pen.glow(mid_x, mid_y, 6.0, theme::GOLD, 0.5 * pen.shown(7));
    }
}

/// A signal fades as it spreads; where it sinks under what the receiver can hear, the link
/// ends.
fn reach(pen: &Pen) {
    let ground = 41.0;
    pen.line(&[(6.0, ground), (94.0, ground)], 0.25, FAINT);
    for x in [12.0, 88.0] {
        pen.line(&[(x, ground), (x, ground - 9.0)], 0.5, INK);
        pen.line(&[(x - 2.0, ground - 11.5), (x, ground - 9.0), (x + 2.0, ground - 11.5)], 0.35, INK);
    }
    // The wave spreads out from the first station.
    for arc in 0..4 {
        let phase = (pen.clock * 0.35 + arc as f32 / 4.0).fract();
        let radius = 4.0 + 30.0 * phase;
        let points: Vec<Pos2> = (0..=12)
            .map(|step| {
                let angle = (-34.0 + 68.0 * step as f32 / 12.0).to_radians();
                pen.at(12.0 + radius * angle.cos(), ground - 10.0 + radius * angle.sin())
            })
            .collect();
        pen.painter.add(Shape::line(
            points,
            Stroke::new(0.25 * pen.unit, theme::with_alpha(theme::GOLD, 0.7 * (1.0 - phase))),
        ));
    }
    pen.text(50.0, 46.0, Align2::CENTER_CENTER, "a signal spreads out as it travels, and thins", 1.6, DIM, pen.shown(0) * (1.0 - pen.shown(1)));
    // How strong it still is, against how far it has gone.
    let strength = |x: f32| 6.0 + 22.0 * (1.0 - 1.0 / (1.0 + (x - 12.0) / 9.0));
    if pen.shown(1) > 0.0 {
        let curve: Vec<(f32, f32)> = (0..=60).map(|step| 14.0 + 74.0 * step as f32 / 60.0).map(|x| (x, strength(x))).collect();
        pen.line(&curve, 0.4, theme::with_alpha(INK, pen.shown(1)));
        pen.text(16.0, 5.0, Align2::LEFT_CENTER, "strong", 1.4, DIM, pen.shown(1));
        pen.text(50.0, 46.0, Align2::CENTER_CENTER, "twice as far: a quarter of the strength", 1.6, INK, pen.shown(1) * (1.0 - pen.shown(2)));
    }
    // The weakest it can be and still be heard. A slower setting lowers that.
    if pen.shown(2) > 0.0 {
        let floor = 23.0 + 3.6 * pen.shown(3);
        let line = theme::with_alpha(theme::GREEN, pen.shown(2));
        pen.painter.extend(Shape::dashed_line(
            &[pen.at(14.0, floor), pen.at(92.0, floor)],
            Stroke::new(0.25 * pen.unit, line),
            0.9 * pen.unit,
            0.9 * pen.unit,
        ));
        pen.text(92.0, floor - 2.6, Align2::RIGHT_CENTER, "the weakest it still hears", 1.4, theme::GREEN, pen.shown(2));
        // Where the curve sinks under it.
        let end = 12.0 + 9.0 * ((floor - 6.0) / 22.0) / (1.0 - (floor - 6.0) / 22.0);
        pen.line(&[(end, floor), (end, ground)], 0.3, theme::with_alpha(theme::GOLD, pen.shown(2)));
        pen.bold(end, ground + 3.0, Align2::CENTER_CENTER, "it reaches this far", 1.6, theme::GOLD, pen.shown(2));
    }
    pen.text(
        50.0,
        47.5,
        Align2::CENTER_CENTER,
        "to reach further: raise the antennas, use a better one, or a slower setting that hears weaker signals",
        1.35,
        INK,
        pen.shown(3),
    );
}

/// A ship's radar, for the lesson that designs its antenna. The sea and how far a radar
/// sees over its curve; the beam seen from above, thin, going round; the bar that makes
/// it, and why that bar is as long as it is; the same beam from the side, tall; the slots
/// in the bar; and the pulse that goes out and comes back.
fn radar(pen: &Pen) {
    match pen.stage {
        0 | 1 => radar_sea(pen),
        2 | 3 => radar_beam(pen),
        4 | 5 => radar_bar(pen),
        _ => radar_pulse(pen),
    }
}

const SEA: Color32 = Color32::from_rgb(64, 124, 170);

/// A ferry with its scanner on a mast, drawn with its waterline at `water`.
fn ferry(pen: &Pen, x: f32, water: f32) -> (f32, f32) {
    pen.painter.add(Shape::convex_polygon(
        vec![pen.at(x - 7.5, water - 2.6), pen.at(x + 8.5, water - 2.6), pen.at(x + 6.5, water), pen.at(x - 6.0, water)],
        Color32::from_rgb(120, 120, 130),
        Stroke::NONE,
    ));
    pen.block(x - 4.5, water - 5.4, 7.0, 2.8, 0.3, DIM);
    pen.line(&[(x, water - 5.4), (x, water - 9.0)], 0.4, INK);
    pen.block(x - 2.2, water - 9.7, 4.4, 0.8, 0.3, theme::GOLD);
    (x, water - 9.3)
}

fn radar_sea(pen: &Pen) {
    // The sea curves away from the ferry: on a drawing this small, a great deal.
    let sea = |x: f32| 33.0 + 0.0055 * (x - 50.0) * (x - 50.0);
    let surface: Vec<(f32, f32)> = (0..=46).map(|step| 4.0 + 2.0 * step as f32).map(|x| (x, sea(x))).collect();
    pen.line(&surface, 0.5, SEA);
    let scanner = ferry(pen, 16.0, sea(16.0));
    // A boat, far off: its hull, and a short mast.
    let (boat, water) = (84.0, sea(84.0));
    pen.painter.add(Shape::convex_polygon(
        vec![pen.at(boat - 3.2, water - 1.3), pen.at(boat + 3.2, water - 1.3), pen.at(boat + 2.2, water), pen.at(boat - 2.2, water)],
        Color32::from_rgb(120, 120, 130),
        Stroke::NONE,
    ));
    pen.line(&[(boat, water - 1.3), (boat, water - 3.6)], 0.3, INK);
    let top = (boat, water - 3.6);
    pen.bold(50.0, 6.0, Align2::CENTER_CENTER, "A radar for a ferry", 2.6, Color32::WHITE, pen.shown(0));
    pen.text(50.0, 11.0, Align2::CENTER_CENTER, "to see every boat and every rock: at night, in rain, 20 km out", 1.6, DIM, pen.shown(0) * (1.0 - pen.shown(1)));
    // Its waves go out from the scanner, in rings.
    for arc in 0..3 {
        let phase = (pen.clock * 0.3 + arc as f32 / 3.0).fract();
        let radius = 3.0 + 26.0 * phase;
        let points: Vec<Pos2> = (0..=10)
            .map(|step| (-16.0 + 34.0 * step as f32 / 10.0).to_radians())
            .map(|angle: f32| pen.at(scanner.0 + radius * angle.cos(), scanner.1 + radius * angle.sin()))
            .collect();
        pen.painter.add(Shape::line(points, Stroke::new(0.22 * pen.unit, theme::with_alpha(theme::GOLD, 0.6 * (1.0 - phase)))));
    }
    // How far it sees: the straight line from the scanner that just clears the sea.
    let seen = pen.shown(1);
    if seen > 0.0 {
        pen.dashes(scanner, top, 0.25, theme::with_alpha(theme::GOLD, seen));
        pen.text(50.0, 11.0, Align2::CENTER_CENTER, "radio goes straight, and the sea curves away", 1.6, DIM, seen);
        pen.text(scanner.0 + 3.6, scanner.1 + 4.4, Align2::LEFT_CENTER, "9 m up", 1.5, INK, seen);
        pen.text(top.0 - 2.4, top.1 - 2.2, Align2::RIGHT_CENTER, "4 m high", 1.5, INK, seen);
        pen.bold(50.0, 45.5, Align2::CENTER_CENTER, "they see each other up to 4.12 × (√9 + √4) = 20.6 km", 1.7, theme::GOLD, seen);
    }
}

fn radar_beam(pen: &Pen) {
    // The screen of the radar is the sea from above, with the ferry in its middle.
    let (cx, cy) = (27.0, 25.0);
    for radius in [7.0, 13.5, 20.0] {
        pen.ring(cx, cy, radius, 0.12, FAINT);
    }
    pen.disc(cx, cy, 0.9, INK);
    // The beam goes round once in six seconds here. Drawn as wide as it is, 1.9°, it
    // would be a hair: it is drawn three times as wide.
    let turn = pen.clock * TAU / 6.0;
    let half = 2.9f32.to_radians();
    let tip = |angle: f32, far: f32| pen.at(cx + far * angle.cos(), cy + far * angle.sin());
    pen.painter.add(Shape::convex_polygon(
        vec![pen.at(cx, cy), tip(turn - half, 20.0), tip(turn + half, 20.0)],
        theme::with_alpha(theme::GOLD, 0.55),
        Stroke::NONE,
    ));
    // Two boats close together, and a rock: each lit as the beam passes over it.
    for (bearing, far) in [(-28.0f32, 16.5f32), (-21.0, 16.5), (118.0, 11.0)] {
        let angle = bearing.to_radians();
        let off = (turn - angle).rem_euclid(TAU);
        let lit = (1.0 - off / 4.0).clamp(0.25, 1.0);
        pen.disc(cx + far * angle.cos(), cy + far * angle.sin(), 0.75, theme::with_alpha(theme::GREEN, lit));
    }
    pen.bold(54.0, 8.0, Align2::LEFT_CENTER, "Thin, seen from above", 2.3, Color32::WHITE, pen.shown(2));
    pen.text(54.0, 13.0, Align2::LEFT_CENTER, "1.9° wide: two boats 2° apart", 1.6, INK, pen.shown(2));
    pen.text(54.0, 16.0, Align2::LEFT_CENTER, "stay two dots on the screen", 1.6, INK, pen.shown(2));
    // The bar that makes the beam, and what its length does.
    let bar = pen.shown(3);
    if bar > 0.0 {
        pen.block(54.0, 27.0, 38.0 * bar, 2.0, 0.5, theme::with_alpha(theme::GOLD, bar));
        pen.arrow((73.0, 32.0), (54.3, 32.0), 0.25, theme::with_alpha(INK, bar));
        pen.arrow((73.0, 32.0), (91.7, 32.0), 0.25, theme::with_alpha(INK, bar));
        pen.text(73.0, 34.6, Align2::CENTER_CENTER, "D = 1.2 m: 38 wavelengths", 1.6, INK, bar);
        pen.bold(73.0, 40.5, Align2::CENTER_CENTER, "θ ≈ 70 × λ ÷ D", 2.2, theme::GOLD, bar);
        pen.text(73.0, 44.6, Align2::CENTER_CENTER, "70 × 3.19 cm ÷ 120 cm = 1.86°", 1.6, INK, bar);
    }
}

fn radar_bar(pen: &Pen) {
    // From the side: the bar end on, at the top of its mast, and the sea below.
    let water = 41.0;
    pen.line(&[(6.0, water), (62.0, water)], 0.5, SEA);
    pen.line(&[(14.0, water), (14.0, 25.5)], 0.4, INK);
    pen.block(12.9, 23.4, 2.2, 2.2, 0.3, theme::GOLD);
    // The beam is tall: 22°. The ferry rolls, and the beam rolls with it.
    let roll = 7.0 * (pen.clock * 0.9).sin();
    let from = (15.2, 24.5);
    let edge = |degrees: f32| {
        let angle = degrees.to_radians();
        (from.0 + 44.0 * angle.cos(), from.1 + 44.0 * angle.sin())
    };
    pen.painter.add(Shape::convex_polygon(
        vec![pen.at(from.0, from.1), pen.at(edge(roll - 11.0).0, edge(roll - 11.0).1), pen.at(edge(roll + 11.0).0, edge(roll + 11.0).1)],
        theme::with_alpha(theme::GOLD, 0.22 * pen.shown(4)),
        Stroke::NONE,
    ));
    pen.dashes(from, edge(0.0), 0.2, theme::with_alpha(FAINT, pen.shown(4)));
    pen.bold(8.0, 7.0, Align2::LEFT_CENTER, "Tall, seen from the side", 2.3, Color32::WHITE, pen.shown(4));
    pen.text(8.0, 12.0, Align2::LEFT_CENTER, "22° up and down: the ferry rolls,", 1.6, INK, pen.shown(4));
    pen.text(8.0, 15.0, Align2::LEFT_CENTER, "and the beam still reaches the sea", 1.6, INK, pen.shown(4));
    pen.text(40.0, 46.0, Align2::CENTER_CENTER, "the bar is 1.2 m long and only 10 cm high", 1.6, DIM, pen.shown(4) * (1.0 - pen.shown(5)));
    // The bar itself, from the front: a pipe with slots in it, each letting a little out.
    let slots = pen.shown(5);
    if slots > 0.0 {
        pen.block(66.0, 20.0, 30.0, 3.4, 0.5, theme::with_alpha(Color32::from_rgb(150, 150, 160), slots));
        for slot in 0..27 {
            let x = 67.1 + 1.07 * slot as f32;
            let lean = if slot % 2 == 0 { 0.35 } else { -0.35 };
            pen.line(&[(x - lean, 20.8), (x + lean, 22.6)], 0.28, theme::with_alpha(theme::CANVAS, slots));
            // What leaves each slot, in step with its neighbours.
            let phase = (pen.clock * 0.8).fract();
            pen.disc(x, 19.0 - 5.0 * phase, 0.22, theme::with_alpha(theme::GOLD, slots * (1.0 - phase)));
        }
        pen.bold(81.0, 28.5, Align2::CENTER_CENTER, "a pipe with 54 slots", 1.9, theme::GOLD, slots);
        pen.text(81.0, 32.4, Align2::CENTER_CENTER, "22 mm apart: half a wave", 1.5, INK, slots);
        pen.text(81.0, 35.2, Align2::CENTER_CENTER, "inside the pipe, so that", 1.5, INK, slots);
        pen.text(81.0, 38.0, Align2::CENTER_CENTER, "all of them send in step", 1.5, INK, slots);
    }
}

fn radar_pulse(pen: &Pen) {
    // A pulse goes out to the boat and its echo comes back: there and back in four seconds
    // here, in 133 millionths of a second on the sea.
    let (near, far, level) = (14.0, 86.0, 15.0);
    pen.block(near - 3.0, level - 1.0, 4.4, 0.8, 0.3, theme::GOLD);
    pen.line(&[(near - 0.8, level - 0.2), (near - 0.8, level + 4.0)], 0.4, INK);
    pen.painter.add(Shape::convex_polygon(
        vec![pen.at(far - 2.6, level + 2.4), pen.at(far + 2.6, level + 2.4), pen.at(far + 1.8, level + 4.0), pen.at(far - 1.8, level + 4.0)],
        Color32::from_rgb(120, 120, 130),
        Stroke::NONE,
    ));
    pen.line(&[(6.0, level + 4.0), (94.0, level + 4.0)], 0.4, SEA);
    let phase = (pen.clock / 4.0).fract();
    let (x, back) = if phase < 0.5 { (near + 2.0 + (far - near - 5.0) * 2.0 * phase, false) } else { (far - 3.0 - (far - near - 5.0) * 2.0 * (phase - 0.5), true) };
    let colour = if back { theme::GREEN } else { theme::GOLD };
    pen.line(&[(x - 1.4, level), (x + 1.4, level)], if back { 0.35 } else { 0.7 }, colour);
    pen.bold(50.0, 6.0, Align2::CENTER_CENTER, "A pulse out, and its echo back", 2.3, Color32::WHITE, pen.shown(6));
    // What the receiver hears, against time: the pulse it sent, and the echo, later and weak.
    let axis = 36.0;
    pen.line(&[(12.0, axis), (90.0, axis)], 0.25, FAINT);
    pen.block(13.0, axis - 7.0, 1.0, 7.0, 0.0, theme::GOLD);
    pen.text(13.5, axis + 2.2, Align2::CENTER_CENTER, "sent", 1.4, DIM, pen.shown(6));
    pen.block(62.0, axis - 2.2, 1.0, 2.2, 0.0, theme::GREEN);
    pen.text(62.5, axis + 2.2, Align2::CENTER_CENTER, "echo", 1.4, DIM, pen.shown(6));
    pen.arrow((38.0, axis - 4.6), (14.6, axis - 4.6), 0.2, INK);
    pen.arrow((38.0, axis - 4.6), (61.6, axis - 4.6), 0.2, INK);
    pen.text(38.0, axis - 6.8, Align2::CENTER_CENTER, "t = 133 µs", 1.5, INK, pen.shown(6));
    pen.bold(50.0, 45.0, Align2::CENTER_CENTER, "range = c × t ÷ 2 = 20 km", 2.0, theme::GOLD, pen.shown(6));
}

/// The window of an application, empty: the frame the maps are drawn in.
fn window(pen: &Pen) {
    pen.block(23.6, 6.6, 52.8, 36.8, 1.5, Color32::from_rgb(30, 30, 34));
    pen.block(24.0, 7.0, 52.0, 36.0, 1.2, theme::CANVAS);
}

/// The screen as a map: its parts are named one after the other, as the voice names them.
fn screen(pen: &Pen) {
    // When each is named, in seconds into what is said.
    let canvas = pen.later(0, 2.1);
    let parts = pen.later(0, 3.4);
    let panel = pen.later(0, 5.1);
    let scope = pen.later(0, 7.5);
    let bar = pen.later(0, 9.1);
    window(pen);
    pen.patch(24.5, 7.5, 51.0, 3.5, bar);
    pen.patch(24.5, 11.5, 8.5, 27.5, parts);
    pen.patch(33.5, 11.5, 30.5, 18.0, canvas);
    pen.patch(33.5, 30.0, 30.5, 9.0, scope);
    pen.patch(64.5, 11.5, 11.0, 27.5, panel);
    pen.patch(24.5, 39.5, 51.0, 3.0, bar);

    // The bar: the mark, the menus, the views.
    for (x, wide) in [(25.8, 1.6), (28.0, 0.5), (29.1, 1.6)] {
        pen.block(x, 9.0, wide, 0.5, 0.2, if wide < 1.0 { theme::GOLD } else { INK });
    }
    for index in 0..5 {
        pen.block(33.0 + 4.2 * index as f32, 8.6, 3.4, 1.3, 0.5, FAINT);
    }
    pen.block(66.0, 8.6, 8.5, 1.3, 0.5, FAINT);
    // The parts: tiles, two abreast.
    for row in 0..6 {
        for column in 0..2 {
            pen.block(25.5 + 3.5 * column as f32, 13.0 + 4.1 * row as f32, 3.0, 3.3, 0.5, Color32::from_rgb(52, 52, 58));
        }
    }
    // The canvas: a circuit that runs.
    let circuit = [(37.0, 15.0), (46.5, 15.0), (46.5, 26.0), (37.0, 26.0), (37.0, 15.0)];
    pen.line(&circuit, 0.3, DIM);
    pen.flow(&circuit, 2.6, 5.0, 0.32, theme::GOLD);
    pen.glow(46.5, 20.5, 3.4, theme::RED, 0.5);
    pen.disc(46.5, 20.5, 0.9, theme::RED);
    pen.block(36.1, 19.3, 1.8, 0.4, 0.1, INK);
    pen.block(36.5, 21.0, 1.0, 0.4, 0.1, INK);
    // The scope: a trace.
    pen.wave(35.0, 44.5, 34.5, 2.0, 4.6, 3.0, 0.3, theme::CHANNELS[0]);
    // The panel: a name, numbers, a formula.
    pen.block(66.0, 13.2, 5.0, 0.9, 0.3, INK);
    for (y, wide) in [(15.8, 8.0), (17.4, 6.5), (19.0, 7.4), (22.6, 8.0), (24.2, 5.2)] {
        pen.block(66.0, y, wide, 0.5, 0.2, FAINT);
    }
    pen.block(66.0, 27.5, 8.0, 5.5, 0.6, Color32::from_rgb(52, 52, 58));
    // The line at the bottom.
    pen.block(26.0, 40.8, 22.0, 0.5, 0.2, FAINT);

    pen.bold(49.5, 18.6, Align2::LEFT_CENTER, "The canvas", 1.9, Color32::WHITE, canvas);
    pen.text(49.5, 22.4, Align2::LEFT_CENTER, "your circuit,\nlive", 1.4, DIM, canvas);
    pen.bold(21.6, 19.0, Align2::RIGHT_CENTER, "The parts", 1.9, Color32::WHITE, parts);
    pen.text(21.6, 24.6, Align2::RIGHT_CENTER, "click one,\nthen click on\nthe canvas", 1.4, DIM, parts);
    pen.bold(78.4, 17.4, Align2::LEFT_CENTER, "The panel", 1.9, Color32::WHITE, panel);
    pen.bold(78.4, 20.3, Align2::LEFT_CENTER, "that explains", 1.9, Color32::WHITE, panel);
    pen.text(78.4, 26.0, Align2::LEFT_CENTER, "click a part:\nits numbers and\nits formulas", 1.4, DIM, panel);
    pen.bold(46.4, 33.4, Align2::LEFT_CENTER, "The oscilloscope", 1.9, Color32::WHITE, scope);
    pen.text(46.4, 36.2, Align2::LEFT_CENTER, "a voltage, in time", 1.4, DIM, scope);
    pen.bold(50.0, 3.4, Align2::CENTER_CENTER, "The bar: menus, lessons and the three views", 1.7, Color32::WHITE, bar);
    pen.text(50.0, 46.4, Align2::CENTER_CENTER, "and the line at the bottom: what you can do next", 1.4, DIM, bar);
}

/// The radio bench as a map: the chain, the chart, the answer.
fn bench(pen: &Pen) {
    let chain = pen.later(0, 1.8);
    let chart = pen.later(0, 5.2);
    let answer = pen.later(0, 7.3);
    window(pen);
    pen.patch(24.5, 7.5, 51.0, 3.5, 0.0);
    pen.patch(24.5, 11.5, 13.0, 31.0, chain);
    pen.patch(38.0, 11.5, 24.0, 31.0, chart);
    pen.patch(62.5, 11.5, 13.0, 31.0, answer);
    for (x, wide) in [(25.8, 1.6), (28.0, 0.5), (29.1, 1.6)] {
        pen.block(x, 9.0, wide, 0.5, 0.2, if wide < 1.0 { theme::GOLD } else { INK });
    }
    // The chain: the radio on top, the antenna below, parts between.
    pen.line(&[(31.0, 16.0), (31.0, 38.0)], 0.25, FAINT);
    for (y, color) in [(14.0, INK), (21.5, Color32::from_rgb(56, 189, 248)), (28.0, Color32::from_rgb(244, 114, 182)), (35.0, INK)] {
        pen.block(28.4, y, 5.2, 4.4, 0.8, Color32::from_rgb(52, 52, 58));
        pen.block(29.6, y + 1.9, 2.8, 0.6, 0.2, color);
    }
    pen.text(34.6, 16.2, Align2::LEFT_CENTER, "radio", 1.1, DIM, 1.0);
    pen.text(34.6, 37.2, Align2::LEFT_CENTER, "antenna", 1.1, DIM, 1.0);
    // The chart: the ring, the line of resistances, and a dot walked to the middle.
    let (mid_x, mid_y, radius) = (50.0, 25.5, 10.0);
    pen.ring(mid_x, mid_y, radius, 0.22, DIM);
    pen.line(&[(mid_x - radius, mid_y), (mid_x + radius, mid_y)], 0.16, FAINT);
    pen.ring(mid_x + 0.5 * radius, mid_y, 0.5 * radius, 0.14, FAINT);
    pen.ring(mid_x, mid_y, 3.2, 0.2, theme::with_alpha(theme::GREEN, 0.8));
    let bend = |from: (f32, f32), by: (f32, f32), to: (f32, f32)| -> Vec<(f32, f32)> {
        (0..=14)
            .map(|step| {
                let share = step as f32 / 14.0;
                let rest = 1.0 - share;
                (
                    mid_x + rest * rest * from.0 + 2.0 * rest * share * by.0 + share * share * to.0,
                    mid_y + rest * rest * from.1 + 2.0 * rest * share * by.1 + share * share * to.1,
                )
            })
            .collect()
    };
    let lift = bend((-2.6, 5.4), (-5.6, 1.4), (-2.0, -2.2));
    pen.line(&lift, 0.35, Color32::from_rgb(56, 189, 248));
    pen.line(&bend((-2.0, -2.2), (0.4, -3.4), (0.0, 0.0)), 0.35, Color32::from_rgb(244, 114, 182));
    pen.disc(lift[0].0, lift[0].1, 0.7, Color32::WHITE);
    pen.ring(mid_x, mid_y, 1.1, 0.3, theme::GOLD);
    // The answer: how much gets through, and how far it reaches.
    pen.bold(64.0, 15.6, Align2::LEFT_CENTER, "88 %", 2.2, Color32::WHITE, 1.0);
    pen.block(64.0, 18.4, 8.6, 0.7, 0.2, Color32::WHITE);
    pen.block(72.6, 18.4, 1.4, 0.7, 0.2, theme::RED);
    for (y, wide) in [(21.4, 8.5), (23.0, 6.0)] {
        pen.block(64.0, y, wide, 0.5, 0.2, FAINT);
    }
    pen.bold(64.0, 28.4, Align2::LEFT_CENTER, "470 m", 2.0, Color32::WHITE, 1.0);
    for (y, wide) in [(31.2, 9.0), (32.8, 7.0)] {
        pen.block(64.0, y, wide, 0.5, 0.2, FAINT);
    }

    pen.bold(21.6, 18.0, Align2::RIGHT_CENTER, "The chain", 1.9, Color32::WHITE, chain);
    pen.text(21.6, 25.0, Align2::RIGHT_CENTER, "the radio on top,\nthe antenna below,\nand between them\nthe parts you add", 1.4, DIM, chain);
    pen.bold(50.0, 39.6, Align2::CENTER_CENTER, "The Smith chart", 1.9, Color32::WHITE, chart);
    pen.bold(78.4, 18.0, Align2::LEFT_CENTER, "The answer", 1.9, Color32::WHITE, answer);
    pen.text(78.4, 25.0, Align2::LEFT_CENTER, "how much power\ngets through,\nand how far\nit reaches", 1.4, DIM, answer);
}

/// A circuit that runs, and how it is read: the colour of a wire, the dots on it.
fn live(pen: &Pen) {
    let high = theme::voltage_color(9.0, 9.0);
    let low = theme::voltage_color(0.0, 9.0);
    pen.line(&[(30.0, 22.0), (30.0, 13.0), (70.0, 13.0), (70.0, 21.0)], 0.5, high);
    pen.line(&[(70.0, 29.0), (70.0, 37.0), (30.0, 37.0), (30.0, 28.0)], 0.5, low);
    pen.flow(
        &[(30.0, 22.0), (30.0, 13.0), (70.0, 13.0), (70.0, 37.0), (30.0, 37.0), (30.0, 28.0)],
        4.6,
        8.0,
        0.5,
        theme::GOLD,
    );
    // The battery: a long plate and a short one.
    pen.line(&[(26.5, 23.6), (33.5, 23.6)], 0.5, INK);
    pen.line(&[(28.2, 26.4), (31.8, 26.4)], 0.9, INK);
    pen.text(24.0, 23.0, Align2::RIGHT_CENTER, "+", 2.2, INK, 1.0);
    // The LED: it glows because current goes through it.
    pen.glow(70.0, 25.0, 9.0, theme::RED, 0.55);
    pen.painter.add(Shape::convex_polygon(
        vec![pen.at(67.2, 22.6), pen.at(72.8, 22.6), pen.at(70.0, 27.0)],
        theme::RED,
        Stroke::NONE,
    ));
    pen.line(&[(67.2, 27.2), (72.8, 27.2)], 0.45, theme::RED);
    pen.bold(50.0, 8.4, Align2::CENTER_CENTER, "red: the highest voltage", 1.9, high, pen.shown(0));
    pen.bold(50.0, 41.8, Align2::CENTER_CENTER, "grey: 0 V, the ground", 1.9, DIM, pen.shown(0));
    pen.bold(50.0, 23.4, Align2::CENTER_CENTER, "the dots: current", 1.9, theme::GOLD, pen.shown(0));
    pen.text(50.0, 27.0, Align2::CENTER_CENTER, "faster means more", 1.5, DIM, pen.shown(0));
}

/// A signal as a scope shows it: how high it goes, how long a wave takes, how many a second.
fn signal(pen: &Pen) {
    let (left, right, top, bottom, mid) = (14.0, 86.0, 6.0, 34.0, 20.0);
    let trace = theme::CHANNELS[0];
    let blue = theme::CHANNELS[1];
    pen.block(left, top, right - left, bottom - top, 0.8, Color32::from_rgb(13, 13, 15));
    for column in 0..=8 {
        let x = left + 9.0 * column as f32;
        pen.line(&[(x, top), (x, bottom)], 0.08, FAINT);
    }
    for row in 0..=4 {
        let y = top + 7.0 * row as f32;
        pen.line(&[(left, y), (right, y)], if row == 2 { 0.16 } else { 0.08 }, FAINT);
    }
    // One wave is 18 units long and goes 8 up and 8 down. In the last stage it squares.
    let square = pen.shown(4);
    let height = |x: f32| {
        let smooth = (TAU * (x - left) / 18.0).sin();
        let squared = (smooth * 40.0).clamp(-1.0, 1.0);
        mid - 8.0 * (smooth + (squared - smooth) * square)
    };
    // It is drawn from left to right, as a scope draws it.
    let drawn = if pen.stage == 0 { (pen.since / 1.8).clamp(0.0, 1.0) } else { 1.0 };
    let end = left + (right - left) * drawn;
    let points: Vec<(f32, f32)> = (0..=288)
        .map(|step| left + 0.25 * step as f32)
        .take_while(|x| *x <= end)
        .map(|x| (x, height(x)))
        .collect();
    if points.len() > 1 {
        pen.line(&points, 0.42, trace);
        let beam = if drawn < 1.0 { end } else { left + (pen.clock * 12.0).rem_euclid(right - left) };
        pen.glow(beam, height(beam), 2.6, trace, 0.5);
        pen.disc(beam, height(beam), 0.6, Color32::WHITE);
    }
    pen.text(left, top - 2.3, Align2::LEFT_CENTER, "voltage, up and down", 1.4, DIM, pen.shown(0));
    pen.text(right, bottom + 2.0, Align2::RIGHT_CENTER, "time, left to right", 1.4, DIM, pen.shown(0) * (1.0 - pen.shown(2)));

    // How high: from the middle to the top of a wave.
    let amplitude = pen.shown(1);
    if amplitude > 0.0 {
        let crest = left + 22.5;
        pen.dashes((left, mid - 8.0), (right, mid - 8.0), 0.14, theme::with_alpha(theme::GOLD, 0.6 * amplitude));
        pen.arrow((crest, mid), (crest, mid - 8.0 * amplitude), 0.3, theme::with_alpha(theme::GOLD, amplitude));
        pen.bold(crest, top - 2.3, Align2::CENTER_CENTER, "amplitude: 2 V", 1.9, theme::GOLD, amplitude * (1.0 - square));
    }
    // How long: from the top of one wave to the top of the next.
    let period = pen.shown(2);
    if period > 0.0 {
        let (from, to) = (left + 22.5, left + 40.5);
        let color = theme::with_alpha(blue, period);
        for x in [from, to] {
            pen.dashes((x, mid - 8.0), (x, bottom + 2.2), 0.14, theme::with_alpha(blue, 0.6 * period));
        }
        pen.line(&[(from, bottom + 2.2), (from + (to - from) * period, bottom + 2.2)], 0.3, color);
        pen.bold(0.5 * (from + to), bottom + 4.6, Align2::CENTER_CENTER, "period: 1 ms", 1.9, blue, period);
    }
    // How many in a second.
    fraction(pen, 46.0, 44.6, "frequency  =", "1", "period", "=  1 kHz", 2.3, pen.shown(3));
    pen.bold(right, top - 2.3, Align2::RIGHT_CENTER, "a square wave: on, off", 1.9, Color32::WHITE, square);
}

/// A coil as a heavy wheel in the pipe: slow to start, slow to stop, and with a capacitor
/// it swings.
fn wheel(pen: &Pen) {
    // The pipe stands in the middle until there is a curve to draw beside it.
    let aside = 24.0 * (1.0 - pen.shown(1));
    let path: Vec<(f32, f32)> = [
        (14.0, 12.0), (38.0, 12.0), (42.0, 16.0), (42.0, 34.0), (38.0, 38.0), (14.0, 38.0),
        (10.0, 34.0), (10.0, 16.0), (14.0, 12.0),
    ]
    .iter()
    .map(|&(x, y)| (x + aside, y))
    .collect();
    let (pump, hub) = (10.0 + aside, 42.0 + aside);
    pen.line(&path, 3.4, PIPE);
    // How far the water has gone round, and how hard the pump pushes, stage by stage.
    let slow = 1.7f32;
    let fast = 9.0f32;
    let since = pen.since.max(0.0);
    let swing = (pen.clock * 3.2).sin();
    let (gone, push) = match pen.stage {
        0 => (pen.clock * fast, 1.0),
        1 => (fast * (since - slow * (1.0 - (-since / slow).exp())), 1.0),
        2 => (fast * slow * (1.0 - (-since / slow).exp()), 0.0),
        _ => (3.4 * swing, 0.0),
    };
    pen.flow_at(&path, 4.2, gone, 0.55, theme::GOLD);
    // The pump.
    pen.glow(pump, 25.0, 7.0, theme::GOLD, 0.26 * push);
    pen.disc(pump, 25.0, 4.2, theme::PANEL_RAISED);
    pen.ring(pump, 25.0, 4.2, 0.35, INK);
    pen.painter.add(Shape::convex_polygon(
        vec![pen.at(pump - 1.6, 26.8), pen.at(pump + 1.6, 26.8), pen.at(pump, 22.8)],
        theme::mix(FAINT, theme::GOLD, push),
        Stroke::NONE,
    ));
    // The wheel: the water turns it, so it has turned as far as the water has gone.
    let turned = gone / 5.4;
    pen.disc(hub, 25.0, 6.0, theme::PANEL_RAISED);
    pen.ring(hub, 25.0, 6.0, 0.9, Color32::from_rgb(120, 120, 130));
    for spoke in 0..6 {
        let angle = turned + TAU * spoke as f32 / 6.0;
        pen.line(
            &[(hub, 25.0), (hub + 5.4 * angle.cos(), 25.0 + 5.4 * angle.sin())],
            0.45,
            INK,
        );
    }
    pen.disc(hub, 25.0, 1.1, theme::GOLD);
    let says = |stage: u8, words: &str| {
        let shown = if pen.stage == stage { pen.shown(stage) } else { 0.0 };
        pen.bold(26.0 + aside, 45.0, Align2::CENTER_CENTER, words, 1.9, Color32::WHITE, shown);
    };
    says(0, "a coil: a heavy wheel in the pipe");
    says(1, "slow to start");
    says(2, "slow to stop");
    says(3, "with a capacitor: to and fro");

    // What happens in time, drawn as a scope would.
    if pen.stage == 0 {
        return;
    }
    let (left, right, top, bottom) = (56.0, 94.0, 9.0, 33.0);
    let came = pen.shown(pen.stage);
    pen.line(&[(left, top), (left, bottom), (right, bottom)], 0.2, theme::with_alpha(FAINT, came));
    pen.text(right, bottom + 2.0, Align2::RIGHT_CENTER, "time", 1.3, DIM, came);
    let start = left + 4.0;
    let high = top + 4.0;
    // How much of the curve has been drawn: it is drawn while it happens.
    let reach = start + (right - start) * (since / 5.5).clamp(0.0, 1.0);
    let curve = |value: &dyn Fn(f32) -> f32| -> Vec<(f32, f32)> {
        (0..=140)
            .map(|step| left + (right - left) * step as f32 / 140.0)
            .take_while(|x| *x <= reach)
            .map(|x| (x, value(x)))
            .collect()
    };
    match pen.stage {
        1 => {
            pen.line(&[(left, bottom), (start, bottom), (start, high), (right, high)], 0.22, theme::with_alpha(DIM, came));
            pen.text(right, high - 1.8, Align2::RIGHT_CENTER, "the push", 1.3, DIM, came);
            let rise = curve(&|x| if x < start { bottom } else { bottom - (bottom - high) * (1.0 - (-(x - start) / 7.0).exp()) });
            if rise.len() > 1 {
                pen.line(&rise, 0.45, theme::GOLD);
            }
            pen.bold(right, bottom - 5.0, Align2::RIGHT_CENTER, "the current", 1.5, theme::GOLD, came);
        }
        2 => {
            pen.line(&[(left, high), (start, high), (start, bottom), (right, bottom)], 0.22, theme::with_alpha(DIM, came));
            pen.text(left + 1.0, high - 1.8, Align2::LEFT_CENTER, "the push", 1.3, DIM, came);
            let fall = curve(&|x| if x < start { high } else { bottom - (bottom - high) * (-(x - start) / 7.0).exp() });
            if fall.len() > 1 {
                pen.line(&fall, 0.45, theme::GOLD);
            }
            pen.bold(start + 9.0, bottom - 9.0, Align2::LEFT_CENTER, "the current keeps going", 1.5, theme::GOLD, came);
        }
        _ => {
            let middle = 0.5 * (top + bottom);
            pen.line(&[(left, middle), (right, middle)], 0.1, theme::with_alpha(FAINT, came));
            let ring = curve(&|x| {
                if x < start {
                    middle
                } else {
                    middle - 9.5 * (-(x - start) / 13.0).exp() * (TAU * (x - start) / 6.5).sin()
                }
            });
            if ring.len() > 1 {
                pen.line(&ring, 0.45, theme::CHANNELS[1]);
            }
            pen.bold(right, top - 0.5, Align2::RIGHT_CENTER, "ringing", 1.6, theme::CHANNELS[1], came);
            // The frequency they ring at.
            let size = 2.3 * pen.unit;
            let formula = vec![
                mathfmt::t("f  =  "),
                mathfmt::frac(
                    vec![mathfmt::t("1")],
                    vec![mathfmt::t("2π"), mathfmt::sqrt(vec![mathfmt::t("L C")])],
                ),
            ];
            let [wide, ..] = mathfmt::room(pen.painter, &formula, size);
            let at = pen.at(75.0, 42.5);
            mathfmt::paint(pen.painter, &formula, at.x - 0.5 * wide, at.y, size, theme::with_alpha(Color32::WHITE, came));
        }
    }
}

/// The working of a problem, small: for the card of its lesson.
fn sheet_small(pen: &Pen, lines: &[&str]) {
    let written = usize::from(pen.stage).min(lines.len());
    let pitch = (44.0 / lines.len().max(1) as f32).min(11.5);
    let first = 25.0 - 0.5 * pitch * (lines.len() as f32 - 1.0);
    for (index, line) in lines.iter().take(written).enumerate() {
        let formula = mathfmt::parse(line);
        let mut size = 2.9 * pen.unit;
        let [wide, ..] = mathfmt::room(pen.painter, &formula, size);
        let room = 86.0 * pen.unit;
        if wide > room {
            size *= room / wide;
        }
        let [wide, ..] = mathfmt::room(pen.painter, &formula, size);
        let last = index + 1 == lines.len();
        let shown = if index + 1 == written { pen.shown(pen.stage) } else { 1.0 };
        let at = pen.at(50.0, first + pitch * index as f32);
        mathfmt::paint(
            pen.painter,
            &formula,
            at.x - 0.5 * wide,
            at.y,
            size,
            theme::with_alpha(if last { theme::GOLD } else { INK }, shown),
        );
    }
}

/// How high the sheet of a problem's working is, for so many lines.
pub fn sheet_height(lines: usize) -> f32 {
    56.0 + SHEET_ROW * lines as f32 + 10.0
}

const SHEET_ROW: f32 = 54.0;

/// The largest a line of a sheet is written, and the smallest: a line that is still too
/// wide at the smallest is cut off at the edge of the sheet.
const SHEET_LARGEST: f32 = 15.5;
const SHEET_SMALLEST: f32 = 10.0;

/// How wide a line may be on a sheet that is so wide: what a row has beside its number.
pub fn sheet_room(wide: f32) -> f32 {
    wide - 20.0 - 36.0 - 10.0
}

/// How wide a line of a sheet is at the smallest it is written.
#[cfg(test)]
pub fn sheet_line_wide(painter: &Painter, line: &str) -> f32 {
    mathfmt::room(painter, &mathfmt::parse(line), SHEET_SMALLEST)[0]
}

/// The sheet beside the circuit while a problem is worked out: what has been written so
/// far, the newest line coming in from the left as it is said, and room for what is to come.
/// `shown` is how far the sheet itself has come in.
pub fn sheet(painter: &Painter, rect: Rect, lines: &[&str], written: u8, since: f32, shown: f32) {
    let written = usize::from(written).min(lines.len());
    let rect = rect.translate(egui::vec2(-18.0 * (1.0 - shown), 0.0));
    for (grow, alpha) in [(10.0, 0.10), (5.0, 0.14), (2.0, 0.2)] {
        painter.rect_filled(
            rect.expand(grow).translate(egui::vec2(0.0, 5.0)),
            14.0 + grow,
            Color32::from_black_alpha((255.0 * alpha * shown) as u8),
        );
    }
    painter.rect_filled(rect, 14.0, theme::with_alpha(theme::PANEL_RAISED, shown));
    painter.rect_stroke(
        rect,
        14.0,
        Stroke::new(1.0, theme::with_alpha(theme::BORDER, shown)),
        egui::StrokeKind::Inside,
    );
    if shown < 0.5 {
        return;
    }
    let painter = painter.with_clip_rect(rect);
    let tile = Rect::from_min_size(rect.min + egui::vec2(16.0, 14.0), egui::vec2(30.0, 30.0));
    painter.rect_filled(tile, 9.0, theme::PANEL);
    icons::paint(&painter, tile.shrink(8.0), Icon::Formula, theme::GOLD);
    painter.text(
        tile.right_top() + egui::vec2(10.0, -1.0),
        Align2::LEFT_TOP,
        "Working it out",
        theme::heading(15.0),
        Color32::WHITE,
    );
    painter.text(
        tile.right_top() + egui::vec2(10.0, 18.0),
        Align2::LEFT_TOP,
        if written == 0 {
            "one line at a time".to_owned()
        } else {
            format!("line {written} of {}", lines.len())
        },
        theme::body(11.0),
        theme::TEXT_DIM,
    );
    for (index, line) in lines.iter().enumerate() {
        let row = Rect::from_min_size(
            Pos2::new(rect.left() + 10.0, rect.top() + 56.0 + SHEET_ROW * index as f32),
            egui::vec2(rect.width() - 20.0, SHEET_ROW - 4.0),
        );
        let number = Pos2::new(row.left() + 17.0, row.center().y);
        if index >= written {
            // Still to come: its number, and a line where it will stand.
            painter.circle_stroke(number, 9.0, Stroke::new(1.0, Color32::from_rgb(52, 52, 58)));
            painter.text(
                number,
                Align2::CENTER_CENTER,
                (index + 1).to_string(),
                theme::mono(10.0),
                theme::TEXT_FAINT,
            );
            painter.line_segment(
                [
                    Pos2::new(row.left() + 36.0, row.center().y),
                    Pos2::new(row.left() + 36.0 + 0.45 * row.width(), row.center().y),
                ],
                Stroke::new(1.0, Color32::from_rgb(40, 40, 45)),
            );
            continue;
        }
        let newest = index + 1 == written;
        let last = index + 1 == lines.len();
        let come = if newest { theme::ease_out(since / 0.7) } else { 1.0 };
        if newest {
            painter.rect_filled(row, 10.0, theme::with_alpha(theme::PANEL_HOVER, come));
        }
        let ink = if last {
            theme::GOLD
        } else if newest {
            Color32::WHITE
        } else {
            theme::TEXT_DIM
        };
        painter.circle_filled(number, 9.0, if newest { theme::GOLD } else { Color32::from_rgb(52, 52, 58) });
        painter.text(
            number,
            Align2::CENTER_CENTER,
            (index + 1).to_string(),
            theme::mono_medium(10.0),
            if newest { theme::CANVAS } else { theme::TEXT_DIM },
        );
        // The line itself, as large as there is room for, written in from the left.
        let formula = mathfmt::parse(line);
        let room = sheet_room(rect.width());
        let mut size = SHEET_LARGEST;
        let [wide, ..] = mathfmt::room(&painter, &formula, size);
        if wide > room {
            size = (size * room / wide).max(SHEET_SMALLEST);
        }
        let [wide, ..] = mathfmt::room(&painter, &formula, size);
        let left = row.left() + 36.0;
        let writing = painter.with_clip_rect(Rect::from_min_max(
            Pos2::new(left - 2.0, row.top() - 2.0),
            Pos2::new(left + (wide + 6.0) * come, row.bottom() + 2.0),
        ));
        mathfmt::paint(&writing, &formula, left, row.center().y, size, ink);
        // The pen: a small light where the writing has got to.
        if newest && come < 1.0 {
            theme::glow(&painter, Pos2::new(left + wide * come, row.center().y), 12.0, theme::GOLD, 0.6);
        }
    }
}

/// A box of light round the thing being pointed at: a steady edge, a glow outside it, and
/// two brighter lights that run round and round it.
pub fn point_at(painter: &Painter, rect: Rect, round: f32, color: Color32, strength: f32, clock: f64) {
    if strength <= 0.0 {
        return;
    }
    for (grow, alpha) in [(7.0, 0.05), (4.0, 0.09), (2.0, 0.16)] {
        painter.rect_stroke(
            rect.expand(grow),
            round + grow,
            Stroke::new(2.4, theme::with_alpha(color, alpha * strength)),
            egui::StrokeKind::Middle,
        );
    }
    painter.rect_stroke(
        rect,
        round,
        Stroke::new(1.5, theme::with_alpha(color, 0.9 * strength)),
        egui::StrokeKind::Middle,
    );
    let (wide, high) = (rect.width(), rect.height());
    let around = 2.0 * (wide + high);
    let place = |along: f32| -> Pos2 {
        let along = along.rem_euclid(around);
        if along < wide {
            Pos2::new(rect.left() + along, rect.top())
        } else if along < wide + high {
            Pos2::new(rect.right(), rect.top() + along - wide)
        } else if along < 2.0 * wide + high {
            Pos2::new(rect.right() - (along - wide - high), rect.bottom())
        } else {
            Pos2::new(rect.left(), rect.bottom() - (along - 2.0 * wide - high))
        }
    };
    // A lap takes about as long whatever the size of the box.
    let lap = (around / 240.0).clamp(1.8, 4.5);
    let head = (clock as f32 / lap).fract() * around;
    let bright = theme::mix(color, Color32::WHITE, 0.6);
    for runner in [0.0, 0.5 * around] {
        for tail in 0..12 {
            let fade = 1.0 - tail as f32 / 12.0;
            painter.circle_filled(
                place(head + runner - tail as f32 * 3.5),
                0.6 + 1.7 * fade,
                theme::with_alpha(bright, fade * fade * strength),
            );
        }
        theme::glow(painter, place(head + runner), 9.0, color, 0.6 * strength);
    }
}

impl Pen<'_> {
    /// Points at a part of the board: a box of light round it.
    fn point(&self, x: f32, y: f32, wide: f32, high: f32, strength: f32) {
        if self.small {
            return;
        }
        point_at(
            self.painter,
            Rect::from_min_size(self.at(x, y), egui::vec2(wide * self.unit, high * self.unit)),
            1.1 * self.unit,
            theme::GOLD,
            strength,
            f64::from(self.clock),
        );
    }

    /// A formula written with its left edge at `x` and its middle at `y`, `size` units
    /// high, as much of it as `written` says (from the left). Returns how wide it is.
    fn formula(&self, text: &str, x: f32, y: f32, size: f32, color: Color32, written: f32) -> f32 {
        let formula = mathfmt::parse(text);
        let px = size * self.unit;
        let [wide, above, below] = mathfmt::room(self.painter, &formula, px);
        if written > 0.0 {
            let at = self.at(x, y);
            let clip = Rect::from_min_max(
                Pos2::new(at.x - 2.0, at.y - above - 3.0),
                Pos2::new(at.x + (wide + 4.0) * written.min(1.0), at.y + below + 3.0),
            );
            mathfmt::paint(&self.painter.with_clip_rect(clip.intersect(self.painter.clip_rect())), &formula, at.x, at.y, px, color);
        }
        wide / self.unit
    }

    /// How wide a formula is at a size, in units, without drawing it.
    fn formula_wide(&self, text: &str, size: f32) -> f32 {
        mathfmt::room(self.painter, &mathfmt::parse(text), size * self.unit)[0] / self.unit
    }

    /// The room a formula takes at a size, in units, without drawing it: how wide it is,
    /// and how far it reaches above and below the line it is written on. A fraction
    /// reaches further both ways than the letters beside it.
    fn formula_room(&self, text: &str, size: f32) -> [f32; 3] {
        mathfmt::room(self.painter, &mathfmt::parse(text), size * self.unit).map(|points| points / self.unit)
    }
}

/// Lines of formulas one under another, each given the room it takes: where each is
/// written, and how far it reaches above and below that. They begin at `top`, are kept at
/// least `least` apart and at most `most`, and end by `foot` when they are spread as far as
/// they may be. Returns the lines, and by how much everything has to be made smaller for
/// them to fit: 1 when they fit as they are.
fn stack(rooms: &[[f32; 3]], top: f32, foot: f32, least: f32, most: f32) -> (Vec<(f32, f32, f32)>, f32) {
    let count = rooms.len();
    if count == 0 {
        return (Vec::new(), 1.0);
    }
    let high: f32 = rooms.iter().map(|room| room[1] + room[2]).sum();
    let between = (count - 1) as f32;
    let needed = high + least * between;
    let shrink = ((foot - top) / needed).min(1.0);
    let high = high * shrink;
    let gap = if count > 1 {
        ((foot - top - high) / between).clamp(least * shrink, most)
    } else {
        0.0
    };
    let mut cursor = top;
    let lines = rooms
        .iter()
        .map(|room| {
            let (above, below) = (room[1] * shrink, room[2] * shrink);
            let line = (cursor + above, above, below);
            cursor += above + below + gap;
            line
        })
        .collect();
    (lines, shrink)
}

/// Working on the board: lines of formulas, the newest written in from the left and
/// pointed at, the last of all in amber. Each line is given the room it takes: a line with
/// a fraction in it is taller than one without, and the box of light round the newest line
/// is as tall as that line is.
fn working(pen: &Pen, lines: &[&str]) {
    let written = usize::from(pen.stage).min(lines.len());
    // All lines at one size: the size at which the longest fits across, and all of them
    // fit one under another.
    let mut size = 3.5f32;
    let longest = lines.iter().map(|line| pen.formula_wide(line, size)).fold(1.0, f32::max);
    if longest > 76.0 {
        size *= 76.0 / longest;
    }
    let rooms = |size: f32| -> Vec<[f32; 3]> { lines.iter().map(|line| pen.formula_room(line, size)).collect() };
    let mut measured = rooms(size);
    let high: f32 = measured.iter().map(|room| room[1] + room[2]).sum();
    let between = lines.len().saturating_sub(1) as f32;
    // Spread over the board when there are few, close together when there are many.
    let spread = (high + 5.6 * between).min(41.0).max(high + 1.6 * between);
    let (mut placed, shrink) = stack(&measured, 25.5 - 0.5 * spread.min(42.0), 25.5 + 0.5 * spread.min(42.0), 1.6, 5.6);
    if shrink < 1.0 {
        size *= shrink;
        measured = rooms(size);
        placed = stack(&measured, 4.5, 46.5, 1.6 * shrink, 5.6).0;
    }
    let longest = measured.iter().map(|room| room[0]).fold(1.0, f32::max);
    let left = (50.0 - 0.5 * longest.min(76.0)).max(13.0);
    for (index, line) in lines.iter().enumerate() {
        let (y, above, below) = placed[index];
        let number = (index + 1).to_string();
        if index >= written {
            if !pen.small {
                pen.ring(left - 5.0, y, 1.5, 0.12, FAINT);
                pen.text(left - 5.0, y, Align2::CENTER_CENTER, &number, 1.3, FAINT, 1.0);
                pen.line(&[(left, y), (left + 22.0, y)], 0.1, Color32::from_rgb(40, 40, 45));
            }
            continue;
        }
        let newest = index + 1 == written;
        let last = index + 1 == lines.len();
        let come = if newest { theme::ease_out(pen.since / 0.9) } else { 1.0 };
        let ink = if last {
            theme::GOLD
        } else if newest {
            Color32::WHITE
        } else {
            DIM
        };
        let wide = pen.formula(line, left, y, size, ink, come);
        if !pen.small {
            pen.disc(left - 5.0, y, 1.5, if newest { theme::GOLD } else { Color32::from_rgb(52, 52, 58) });
            pen.text(left - 5.0, y, Align2::CENTER_CENTER, &number, 1.3, if newest { theme::CANVAS } else { DIM }, 1.0);
        }
        if newest {
            pen.point(left - 1.6, y - above - 0.6, wide + 3.2, above + below + 1.2, come);
        }
    }
}

/// A formula shown large. Its pieces are pointed at one after the other, each with a few
/// words under it; then it is written again with numbers in it, a line for each stage. The
/// box of light round a piece or a line is as tall as what it is round, and the lines keep
/// clear of the formula above them and of one another, however tall their fractions are.
fn formula_shown(pen: &Pen, formula: &Formula) {
    let points = formula.points.len() as u8;
    let pointed = (pen.stage >= 1 && pen.stage <= points).then(|| formula.points[usize::from(pen.stage - 1)]);
    let numbers = usize::from(pen.stage.saturating_sub(points)).min(formula.with.len());
    pen.text(50.0, 5.0, Align2::CENTER_CENTER, formula.name, 1.7, DIM, pen.shown(0));
    // The pieces side by side, as large as fits.
    let mut size = 5.4f32;
    let whole: f32 = formula.pieces.iter().map(|piece| pen.formula_wide(piece, size)).sum();
    if whole > 80.0 {
        size *= 80.0 / whole;
    }
    let whole = whole.min(80.0);
    let rooms: Vec<[f32; 3]> = formula.pieces.iter().map(|piece| pen.formula_room(piece, size)).collect();
    let above = rooms.iter().map(|room| room[1]).fold(0.0, f32::max);
    let below = rooms.iter().map(|room| room[2]).fold(0.0, f32::max);
    let alone = formula.with.is_empty() && formula.points.is_empty();
    // Under its name, and no higher than that leaves room for.
    let y = if alone { 24.0 } else { (7.6 + above).max(16.0) };
    let came = pen.shown(0);
    let mut x = 50.0 - 0.5 * whole;
    for (index, piece) in formula.pieces.iter().enumerate() {
        let here = pointed.is_some_and(|(at, _)| usize::from(at) == index);
        let ink = match pointed {
            Some(_) if here => theme::GOLD,
            Some(_) => theme::with_alpha(Color32::WHITE, 0.45),
            None => Color32::WHITE,
        };
        let wide = pen.formula(piece, x, y + 1.0 * (1.0 - came), size, theme::with_alpha(ink, came), 1.0);
        if here {
            let lit = pen.shown(pen.stage);
            // As tall as the piece, and never less than a letter of it with room round it.
            let up = rooms[index][1].max(0.62 * size) + 0.7;
            let down = rooms[index][2].max(0.62 * size) + 0.7;
            pen.point(x - 0.9, y - up, wide + 1.8, up + down, lit);
            // What is said of it, under the whole formula, with a line from the box.
            let words = pointed.map_or("", |(_, words)| words);
            let middle = (x + 0.5 * wide).clamp(26.0, 74.0);
            let under = y + below.max(down) + 0.9;
            pen.line(
                &[(x + 0.5 * wide, y + down + 0.6), (x + 0.5 * wide, under + 0.9), (middle, under + 2.1)],
                0.14,
                theme::with_alpha(theme::GOLD, 0.7 * lit),
            );
            pen.bold(middle, under + 4.4, Align2::CENTER_CENTER, words, 1.75, Color32::WHITE, lit);
        }
        x += wide;
    }
    // With numbers in it: a line for each stage after the pieces. Their places are worked
    // out for all of them at once, so that a line does not move when the next one comes.
    let top = y + below + if formula.points.is_empty() { 2.6 } else { 8.0 };
    let sized: Vec<(f32, [f32; 3])> = formula
        .with
        .iter()
        .map(|line| {
            let mut small = 3.3f32;
            let wide = pen.formula_wide(line, small);
            if wide > 70.0 {
                small *= 70.0 / wide;
            }
            (small, pen.formula_room(line, small))
        })
        .collect();
    let measured: Vec<[f32; 3]> = sized.iter().map(|(_, room)| *room).collect();
    let (placed, shrink) = stack(&measured, top, 47.4, 1.7, 3.4);
    for (index, line) in formula.with.iter().take(numbers).enumerate() {
        let newest = index + 1 == numbers;
        let last = index + 1 == formula.with.len();
        let come = if newest && pen.stage > points { theme::ease_out(pen.since / 0.9) } else { 1.0 };
        let small = sized[index].0 * shrink;
        let wide = sized[index].1[0] * shrink;
        let (line_y, above, below) = placed[index];
        let ink = if last {
            theme::GOLD
        } else if newest {
            Color32::WHITE
        } else {
            DIM
        };
        pen.formula(line, 50.0 - 0.5 * wide, line_y, small, ink, come);
        if newest {
            pen.point(50.0 - 0.5 * wide - 1.6, line_y - above - 0.6, wide + 3.2, above + below + 1.2, come);
        }
    }
}

/// The kinds of a thing side by side: each comes in at its stage and is pointed at then.
fn kinds_shown(pen: &Pen, kinds: &[Kind]) {
    let count = kinds.len() as f32;
    let gap = 1.8;
    let wide = ((97.0 - gap * (count - 1.0)) / count).min(29.0);
    let left = 50.0 - 0.5 * (wide * count + gap * (count - 1.0));
    for (index, kind) in kinds.iter().enumerate() {
        let shown = pen.shown(index as u8);
        let x = left + index as f32 * (wide + gap);
        if shown <= 0.0 {
            // Still to come: its place is kept.
            if !pen.small {
                pen.painter.rect_stroke(
                    Rect::from_min_size(pen.at(x, 6.5), egui::vec2(wide * pen.unit, 37.0 * pen.unit)),
                    1.4 * pen.unit,
                    Stroke::new(1.0, Color32::from_rgb(34, 34, 38)),
                    egui::StrokeKind::Inside,
                );
            }
            continue;
        }
        let rise = 1.6 * (1.0 - shown);
        pen.block(x, 6.5 + rise, wide, 37.0, 1.4, theme::with_alpha(Color32::from_rgb(26, 26, 29), shown));
        glyph(pen, kind.glyph, x + 0.5 * wide, 15.5 + rise, (0.46 * wide).min(11.0), shown);
        let mut size = 1.95f32;
        let room = wide - 2.0;
        let name_wide = 0.6 * size * kind.name.chars().count() as f32;
        if name_wide > room {
            size *= room / name_wide;
        }
        pen.bold(x + 0.5 * wide, 26.6 + rise, Align2::CENTER_CENTER, kind.name, size, Color32::WHITE, shown);
        let longest = kind.says.lines().map(|line| line.chars().count()).max().unwrap_or(1) as f32;
        let words = (room / (0.56 * longest)).min(1.5);
        let lines: Vec<&str> = kind.says.lines().collect();
        for (row, line) in lines.iter().enumerate() {
            let line_y = 35.0 + rise + 2.3 * (row as f32 - 0.5 * (lines.len() as f32 - 1.0));
            pen.text(x + 0.5 * wide, line_y, Align2::CENTER_CENTER, line, words, DIM, shown);
        }
        if usize::from(pen.stage) == index {
            pen.point(x, 6.5, wide, 37.0, shown);
        }
    }
}

/// A table: each row comes in at its stage and is pointed at then.
fn table_shown(pen: &Pen, table: &Table) {
    pen.text(50.0, 4.6, Align2::CENTER_CENTER, table.title, 1.7, DIM, pen.shown(0));
    let columns = table.heads.len().max(1);
    // Each column as wide as its longest words ask for.
    let widths: Vec<f32> = (0..columns)
        .map(|column| {
            table
                .rows
                .iter()
                .filter_map(|row| row.get(column))
                .chain(table.heads.get(column))
                .map(|cell| cell.chars().count())
                .max()
                .unwrap_or(1)
                .max(5) as f32
        })
        .collect();
    let all: f32 = widths.iter().sum();
    let headed = table.heads.iter().any(|head| !head.is_empty());
    let whole = 88.0f32;
    let size = (whole / (0.62 * all + 2.0 * columns as f32)).min(1.9);
    let pitch = (36.0 / (table.rows.len() as f32 + if headed { 0.8 } else { 0.0 })).min(6.4);
    let top = 25.5 - 0.5 * pitch * (table.rows.len() as f32 - 1.0) + if headed { 0.45 * pitch } else { 0.0 };
    let place = |column: usize| 6.0 + whole * widths[..column].iter().sum::<f32>() / all;
    if headed {
        for (column, head) in table.heads.iter().enumerate() {
            pen.text(place(column) + 1.4, top - 0.95 * pitch, Align2::LEFT_CENTER, head, 0.8 * size, FAINT, pen.shown(0));
        }
        pen.line(&[(6.0, top - 0.55 * pitch), (94.0, top - 0.55 * pitch)], 0.1, Color32::from_rgb(52, 52, 58));
    }
    for (index, row) in table.rows.iter().enumerate() {
        let shown = pen.shown(index as u8);
        if shown <= 0.0 {
            continue;
        }
        let y = top + pitch * index as f32;
        let here = usize::from(pen.stage) == index;
        if here && !pen.small {
            pen.block(6.0, y - 0.42 * pitch, whole, 0.84 * pitch, 0.9, theme::with_alpha(Color32::from_rgb(40, 40, 45), shown));
        }
        for (column, cell) in row.iter().enumerate() {
            let ink = if here {
                Color32::WHITE
            } else if column == 0 {
                INK
            } else {
                DIM
            };
            pen.bold(place(column) + 1.4, y + 0.8 * (1.0 - shown), Align2::LEFT_CENTER, cell, size, ink, shown);
        }
        if here {
            pen.point(6.0, y - 0.42 * pitch, whole, 0.84 * pitch, shown);
        }
    }
}

/// A small picture of a thing, `size` units high about (x, y): parts as they look, and what
/// parts are used for as little circuits. Drawn on a grid twenty wide and ten high.
fn glyph(pen: &Pen, glyph: Glyph, x: f32, y: f32, size: f32, shown: f32) {
    let s = size / 10.0;
    let at = |gx: f32, gy: f32| (x + gx * s, y + gy * s);
    let tint = |color: Color32| theme::with_alpha(color, shown);
    let line = |points: &[(f32, f32)], width: f32, color: Color32| {
        let placed: Vec<(f32, f32)> = points.iter().map(|&(gx, gy)| at(gx, gy)).collect();
        pen.line(&placed, width * s, tint(color));
    };
    let block = |x0: f32, y0: f32, x1: f32, y1: f32, round: f32, color: Color32| {
        let (left, top) = at(x0, y0);
        pen.block(left, top, (x1 - x0) * s, (y1 - y0) * s, round * s, tint(color));
    };
    let disc = |gx: f32, gy: f32, radius: f32, color: Color32| {
        let (cx, cy) = at(gx, gy);
        pen.disc(cx, cy, radius * s, tint(color));
    };
    let ring = |gx: f32, gy: f32, radius: f32, width: f32, color: Color32| {
        let (cx, cy) = at(gx, gy);
        pen.ring(cx, cy, radius * s, width * s, tint(color));
    };
    // A resistor as it is drawn in a circuit: a zigzag from one point to another.
    let zig = |from: (f32, f32), to: (f32, f32), color: Color32| {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let long = (dx * dx + dy * dy).sqrt().max(0.01);
        let (ux, uy) = (dx / long, dy / long);
        let mut points = vec![from];
        for step in 0..6 {
            let along = (step as f32 + 0.5) / 6.0 * long;
            let side = if step % 2 == 0 { 0.9 } else { -0.9 };
            points.push((from.0 + ux * along - uy * side, from.1 + uy * along + ux * side));
        }
        points.push(to);
        line(&points, 0.3, color);
    };
    // A diode in a circuit: a triangle and a bar, pointing from one point to another.
    let diode = |from: (f32, f32), to: (f32, f32), color: Color32| {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let long = (dx * dx + dy * dy).sqrt().max(0.01);
        let (ux, uy) = (dx / long, dy / long);
        let mid = (0.5 * (from.0 + to.0), 0.5 * (from.1 + to.1));
        line(&[from, to], 0.25, INK);
        let back = (mid.0 - ux * 1.1, mid.1 - uy * 1.1);
        let tip = (mid.0 + ux * 1.1, mid.1 + uy * 1.1);
        let corners = [(back.0 - uy * 1.2, back.1 + ux * 1.2), (back.0 + uy * 1.2, back.1 - ux * 1.2), tip];
        pen.painter.add(Shape::convex_polygon(
            corners.iter().map(|&(gx, gy)| { let (px, py) = at(gx, gy); pen.at(px, py) }).collect(),
            tint(color),
            Stroke::NONE,
        ));
        line(&[(tip.0 - uy * 1.2, tip.1 + ux * 1.2), (tip.0 + uy * 1.2, tip.1 - ux * 1.2)], 0.3, color);
    };
    // An op-amp in a circuit: the triangle, with its inputs on the left.
    let opamp = || {
        line(&[(-2.5, -3.2), (-2.5, 3.2), (3.5, 0.0), (-2.5, -3.2)], 0.3, INK);
        line(&[(-2.0, -1.6), (-1.2, -1.6)], 0.2, DIM);
        line(&[(-2.0, 1.6), (-1.2, 1.6)], 0.2, DIM);
        line(&[(-1.6, 1.2), (-1.6, 2.0)], 0.2, DIM);
        line(&[(3.5, 0.0), (7.0, 0.0)], 0.25, INK);
    };
    let silver = Color32::from_rgb(190, 190, 198);
    let black = Color32::from_rgb(38, 38, 42);
    let copper = Color32::from_rgb(214, 148, 72);
    match glyph {
        Glyph::ResistorAxial => {
            line(&[(-9.0, 0.0), (9.0, 0.0)], 0.3, silver);
            block(-4.8, -1.9, 4.8, 1.9, 1.2, Color32::from_rgb(214, 186, 140));
            for (gx, color) in [(-3.2, Color32::from_rgb(250, 204, 21)), (-1.6, Color32::from_rgb(139, 92, 246)), (0.0, theme::RED), (2.9, Color32::from_rgb(202, 162, 60))] {
                block(gx - 0.4, -1.9, gx + 0.4, 1.9, 0.0, color);
            }
        }
        Glyph::ResistorPower => {
            line(&[(-9.5, 0.0), (9.5, 0.0)], 0.4, silver);
            block(-6.5, -2.7, 6.5, 2.7, 0.5, Color32::from_rgb(226, 226, 220));
            for gx in [-4.0f32, -2.0, 0.0, 2.0, 4.0] {
                line(&[(gx, -2.7), (gx, 2.7)], 0.12, Color32::from_rgb(170, 170, 164));
            }
        }
        Glyph::ResistorChip | Glyph::CapChip | Glyph::CoilChip => {
            let body = match glyph {
                Glyph::ResistorChip => black,
                Glyph::CapChip => Color32::from_rgb(196, 164, 120),
                _ => Color32::from_rgb(92, 104, 128),
            };
            block(-4.6, -2.3, 4.6, 2.3, 0.3, silver);
            block(-3.0, -2.3, 3.0, 2.3, 0.0, body);
            if glyph == Glyph::ResistorChip {
                let (cx, cy) = at(0.0, 0.0);
                pen.bold(cx, cy, Align2::CENTER_CENTER, "472", 0.26 * size, Color32::WHITE, shown);
            }
            if glyph == Glyph::CoilChip {
                for turn in 0..4 {
                    ring(-1.8 + 1.2 * turn as f32, 0.0, 0.9, 0.2, silver);
                }
            }
        }
        Glyph::Trimmer => {
            for gx in [-2.2f32, 0.0, 2.2] {
                line(&[(gx, 2.5), (gx, 5.0)], 0.3, silver);
            }
            block(-3.6, -4.2, 3.6, 3.0, 0.6, Color32::from_rgb(59, 130, 246));
            disc(0.0, -0.6, 2.3, Color32::from_rgb(226, 226, 220));
            line(&[(-1.5, -1.8), (1.5, 0.6)], 0.5, black);
        }
        Glyph::CapCeramic => {
            line(&[(-1.3, 0.5), (-1.3, 5.0)], 0.3, silver);
            line(&[(1.3, 0.5), (1.3, 5.0)], 0.3, silver);
            disc(0.0, -1.2, 3.4, Color32::from_rgb(217, 138, 54));
            let (cx, cy) = at(0.0, -1.2);
            pen.bold(cx, cy, Align2::CENTER_CENTER, "104", 0.22 * size, black, shown);
        }
        Glyph::CapElectrolytic => {
            line(&[(-1.2, 3.0), (-1.2, 5.0)], 0.3, silver);
            line(&[(1.2, 3.0), (1.2, 5.0)], 0.3, silver);
            block(-2.9, -4.8, 2.9, 3.2, 0.7, Color32::from_rgb(30, 41, 82));
            block(1.3, -4.8, 2.9, 3.2, 0.7, Color32::from_rgb(203, 213, 225));
            line(&[(1.7, -1.0), (2.5, -1.0)], 0.25, black);
            block(-2.9, -4.8, 2.9, -4.0, 0.4, silver);
        }
        Glyph::CapFilm => {
            line(&[(-2.2, 2.0), (-2.2, 5.0)], 0.3, silver);
            line(&[(2.2, 2.0), (2.2, 5.0)], 0.3, silver);
            block(-4.0, -3.6, 4.0, 2.4, 0.7, Color32::from_rgb(190, 48, 48));
            line(&[(-2.6, -1.8), (2.6, -1.8)], 0.2, Color32::from_rgb(240, 200, 200));
            line(&[(-2.6, -0.4), (1.2, -0.4)], 0.2, Color32::from_rgb(240, 200, 200));
        }
        Glyph::CoilAxial => {
            line(&[(-9.0, 0.0), (-5.0, 0.0)], 0.3, silver);
            line(&[(5.0, 0.0), (9.0, 0.0)], 0.3, silver);
            block(-5.0, -1.7, 5.0, 1.7, 1.5, Color32::from_rgb(66, 122, 84));
            for turn in 0..7 {
                let gx = -3.9 + 1.3 * turn as f32;
                line(&[(gx, -1.7), (gx + 0.5, 1.7)], 0.3, copper);
            }
        }
        Glyph::CoilToroid => {
            ring(0.0, 0.0, 3.4, 1.9, Color32::from_rgb(58, 58, 64));
            for turn in 0..14 {
                let angle = TAU * turn as f32 / 14.0;
                line(&[(2.3 * angle.cos(), 2.3 * angle.sin()), (4.5 * angle.cos(), 4.5 * angle.sin())], 0.45, copper);
            }
            line(&[(-2.0, 4.2), (-2.0, 5.0)], 0.3, silver);
            line(&[(2.0, 4.2), (2.0, 5.0)], 0.3, silver);
        }
        Glyph::DiodeGlass | Glyph::DiodeZener => {
            line(&[(-9.0, 0.0), (9.0, 0.0)], 0.3, silver);
            block(-4.0, -1.5, 4.0, 1.5, 1.2, Color32::from_rgb(214, 96, 54));
            let band = if glyph == Glyph::DiodeZener { Color32::from_rgb(59, 130, 246) } else { black };
            block(2.2, -1.5, 3.1, 1.5, 0.0, band);
        }
        Glyph::DiodeBlack => {
            line(&[(-9.0, 0.0), (9.0, 0.0)], 0.4, silver);
            block(-4.6, -2.1, 4.6, 2.1, 0.5, black);
            block(2.6, -2.1, 3.6, 2.1, 0.0, silver);
        }
        Glyph::DiodeSchottky => {
            block(-6.5, -0.8, 6.5, 0.8, 0.2, silver);
            block(-4.2, -2.4, 4.2, 2.4, 0.4, black);
            block(2.4, -2.4, 3.3, 2.4, 0.0, Color32::from_rgb(226, 226, 220));
        }
        Glyph::Led => {
            line(&[(-1.2, 2.0), (-1.2, 5.0)], 0.3, silver);
            line(&[(1.2, 2.0), (1.2, 5.0)], 0.3, silver);
            let (cx, cy) = at(0.0, -1.6);
            pen.glow(cx, cy, 7.0 * s, theme::RED, 0.5 * shown);
            disc(0.0, -1.8, 2.8, theme::RED);
            block(-2.8, -1.8, 2.8, 1.6, 0.0, theme::RED);
            block(-3.2, 1.2, 3.2, 2.2, 0.3, Color32::from_rgb(190, 40, 40));
        }
        Glyph::To92 => {
            for gx in [-1.6f32, 0.0, 1.6] {
                line(&[(gx, 1.0), (gx, 5.0)], 0.3, silver);
            }
            disc(0.0, -1.6, 3.0, black);
            block(-3.0, -1.6, 3.0, 1.4, 0.2, black);
        }
        Glyph::To220 => {
            for gx in [-2.0f32, 0.0, 2.0] {
                line(&[(gx, 2.0), (gx, 5.0)], 0.35, silver);
            }
            block(-3.6, -5.0, 3.6, -0.6, 0.3, silver);
            disc(0.0, -3.0, 1.0, theme::PANEL);
            block(-3.6, -1.2, 3.6, 2.4, 0.3, black);
        }
        Glyph::Sot23 => {
            block(-3.4, 1.0, -2.0, 3.6, 0.1, silver);
            block(2.0, 1.0, 3.4, 3.6, 0.1, silver);
            block(-0.7, -3.6, 0.7, -1.0, 0.1, silver);
            block(-4.2, -1.8, 4.2, 1.8, 0.3, black);
        }
        Glyph::Dipole => {
            line(&[(-9.0, -2.0), (-0.7, -2.0)], 0.5, INK);
            line(&[(0.7, -2.0), (9.0, -2.0)], 0.5, INK);
            line(&[(-0.7, -2.0), (-0.7, 4.0)], 0.25, DIM);
            line(&[(0.7, -2.0), (0.7, 4.0)], 0.25, DIM);
        }
        Glyph::Whip => {
            line(&[(0.0, -5.0), (0.0, 3.0)], 0.5, INK);
            line(&[(-7.0, 3.0), (7.0, 3.0)], 0.35, DIM);
            for gx in [-5.0f32, -2.5, 2.5, 5.0] {
                line(&[(gx, 3.0), (gx - 0.8, 4.4)], 0.2, FAINT);
            }
        }
        Glyph::PcbTrace => {
            block(-8.0, -4.6, 8.0, 4.6, 0.5, Color32::from_rgb(22, 78, 58));
            block(-8.0, 0.8, 8.0, 4.6, 0.5, Color32::from_rgb(170, 118, 52));
            line(&[(-4.0, 0.8), (-4.0, -2.6), (5.5, -2.6)], 0.7, copper);
            line(&[(-1.6, 0.8), (-1.6, -2.6)], 0.7, copper);
        }
        Glyph::PcbStraight => {
            block(-8.0, -4.6, 8.0, 4.6, 0.5, Color32::from_rgb(22, 78, 58));
            block(-8.0, 2.6, 8.0, 4.6, 0.5, Color32::from_rgb(170, 118, 52));
            line(&[(0.0, 2.6), (0.0, -3.9)], 0.7, copper);
        }
        Glyph::PcbMeander => {
            block(-8.0, -4.6, 8.0, 4.6, 0.5, Color32::from_rgb(22, 78, 58));
            block(-8.0, 2.6, 8.0, 4.6, 0.5, Color32::from_rgb(170, 118, 52));
            line(
                &[(-4.5, 2.6), (-4.5, 1.0), (4.5, 1.0), (4.5, -0.8), (-4.5, -0.8), (-4.5, -2.6), (4.5, -2.6)],
                0.6,
                copper,
            );
        }
        Glyph::ChipAntenna => {
            block(-8.0, -4.6, 8.0, 4.6, 0.5, Color32::from_rgb(22, 78, 58));
            block(-8.0, 0.8, 8.0, 4.6, 0.5, Color32::from_rgb(170, 118, 52));
            block(-3.2, -3.0, 3.2, -1.2, 0.2, Color32::from_rgb(232, 232, 226));
            block(-3.2, -3.0, -2.2, -1.2, 0.0, silver);
            block(2.2, -3.0, 3.2, -1.2, 0.0, silver);
            line(&[(-2.7, -1.2), (-2.7, 0.8)], 0.5, copper);
        }
        Glyph::Spring => {
            let points: Vec<(f32, f32)> = (0..=48)
                .map(|step| {
                    let part = step as f32 / 48.0;
                    (1.8 * (TAU * 6.0 * part).sin(), 3.0 - 7.6 * part)
                })
                .collect();
            line(&points, 0.4, copper);
            block(-4.0, 3.0, 4.0, 4.6, 0.3, Color32::from_rgb(22, 78, 58));
        }
        Glyph::Coax => {
            block(-9.0, -2.4, 0.0, 2.4, 0.6, black);
            block(0.0, -1.9, 3.0, 1.9, 0.0, silver);
            block(3.0, -1.3, 6.0, 1.3, 0.0, Color32::from_rgb(232, 232, 226));
            block(6.0, -0.4, 9.5, 0.4, 0.2, copper);
        }
        Glyph::Limit => {
            line(&[(-9.0, 0.0), (-6.0, 0.0)], 0.25, INK);
            zig((-6.0, 0.0), (-0.5, 0.0), theme::GOLD);
            diode((-0.5, 0.0), (6.0, 0.0), theme::RED);
            line(&[(6.0, 0.0), (9.0, 0.0)], 0.25, INK);
        }
        Glyph::PullUp => {
            line(&[(-3.0, -5.0), (3.0, -5.0)], 0.3, theme::RED);
            zig((0.0, -5.0), (0.0, 0.0), theme::GOLD);
            line(&[(0.0, 0.0), (6.0, 0.0)], 0.25, INK);
            block(6.0, -1.6, 9.0, 1.6, 0.3, Color32::from_rgb(52, 52, 58));
            line(&[(0.0, 0.0), (0.0, 2.0), (-2.2, 3.4)], 0.25, INK);
            line(&[(0.0, 4.0), (0.0, 5.0)], 0.25, INK);
            line(&[(-2.0, 5.0), (2.0, 5.0)], 0.3, DIM);
        }
        Glyph::Divide => {
            line(&[(-3.0, -5.0), (3.0, -5.0)], 0.3, theme::RED);
            zig((0.0, -5.0), (0.0, -0.4), INK);
            zig((0.0, 0.4), (0.0, 5.0), theme::GOLD);
            line(&[(-2.0, 5.0), (2.0, 5.0)], 0.3, DIM);
            let (from, to) = (at(0.0, 0.0), at(7.0, 0.0));
            pen.arrow(from, to, 0.28 * s, tint(theme::GOLD));
        }
        Glyph::Sense => {
            line(&[(-9.0, 2.0), (-3.0, 2.0)], 0.25, INK);
            zig((-3.0, 2.0), (3.0, 2.0), theme::GOLD);
            line(&[(3.0, 2.0), (9.0, 2.0)], 0.25, INK);
            line(&[(-3.0, 2.0), (-3.0, -2.5), (-1.8, -2.5)], 0.2, DIM);
            line(&[(3.0, 2.0), (3.0, -2.5), (1.8, -2.5)], 0.2, DIM);
            ring(0.0, -2.5, 1.8, 0.25, INK);
            let (cx, cy) = at(0.0, -2.5);
            pen.bold(cx, cy, Align2::CENTER_CENTER, "V", 0.2 * size, INK, shown);
        }
        Glyph::Smooth => {
            let bumps: Vec<(f32, f32)> = (0..=40).map(|step| step as f32 / 40.0).map(|part| (-9.0 + 7.0 * part, 2.0 - 4.5 * (TAU * 1.5 * part).sin().abs())).collect();
            line(&bumps, 0.3, DIM);
            let (from, to) = (at(-1.2, 0.0), at(1.4, 0.0));
            pen.arrow(from, to, 0.25 * s, tint(theme::GOLD));
            let flat: Vec<(f32, f32)> = (0..=40).map(|step| step as f32 / 40.0).map(|part| (2.2 + 7.0 * part, -2.2 + 0.5 * ((3.0 * part).fract()))).collect();
            line(&flat, 0.35, theme::GOLD);
        }
        Glyph::Decouple => {
            block(-1.0, -3.6, 7.0, 3.6, 0.4, black);
            for gy in [-2.2f32, 0.0, 2.2] {
                line(&[(-2.6, gy), (-1.0, gy)], 0.3, silver);
                line(&[(7.0, gy), (8.6, gy)], 0.3, silver);
            }
            line(&[(-2.6, -2.2), (-6.0, -2.2), (-6.0, -0.6)], 0.25, theme::RED);
            line(&[(-7.6, -0.6), (-4.4, -0.6)], 0.35, theme::GOLD);
            line(&[(-7.6, 0.6), (-4.4, 0.6)], 0.35, theme::GOLD);
            line(&[(-6.0, 0.6), (-6.0, 3.0)], 0.25, DIM);
            line(&[(-7.4, 3.0), (-4.6, 3.0)], 0.3, DIM);
        }
        Glyph::Timing => {
            line(&[(-7.0, -4.5), (-7.0, 4.0), (8.0, 4.0)], 0.2, FAINT);
            let curve: Vec<(f32, f32)> = (0..=30).map(|step| step as f32 / 30.0).map(|part| (-7.0 + 14.0 * part, 4.0 - 7.5 * (1.0 - (-4.0 * part).exp()))).collect();
            line(&curve, 0.35, theme::GOLD);
            line(&[(-3.5, 4.0), (-3.5, -0.7)], 0.15, DIM);
        }
        Glyph::Block => {
            let before: Vec<(f32, f32)> = (0..=30).map(|step| step as f32 / 30.0).map(|part| (-9.0 + 6.5 * part, -2.4 - 1.4 * (TAU * 2.0 * part).sin())).collect();
            line(&before, 0.3, DIM);
            line(&[(-9.0, 2.6), (-2.5, 2.6)], 0.12, FAINT);
            line(&[(-1.0, -3.0), (-1.0, 3.0)], 0.45, theme::GOLD);
            line(&[(1.0, -3.0), (1.0, 3.0)], 0.45, theme::GOLD);
            let after: Vec<(f32, f32)> = (0..=30).map(|step| step as f32 / 30.0).map(|part| (2.5 + 6.5 * part, 0.6 - 1.4 * (TAU * 2.0 * part).sin())).collect();
            line(&after, 0.3, theme::GOLD);
            line(&[(2.5, 0.6), (9.0, 0.6)], 0.12, FAINT);
        }
        Glyph::Flyback => {
            line(&[(-4.0, -5.0), (-4.0, -3.0)], 0.25, INK);
            let coil: Vec<(f32, f32)> = (0..=36).map(|step| step as f32 / 36.0).map(|part| (-4.0 - 1.3 * (TAU * 2.0 * part).sin().abs(), -3.0 + 6.0 * part)).collect();
            line(&coil, 0.3, theme::GOLD);
            line(&[(-4.0, 3.0), (-4.0, 5.0)], 0.25, INK);
            line(&[(-4.0, -4.0), (3.0, -4.0)], 0.25, INK);
            line(&[(-4.0, 4.0), (3.0, 4.0)], 0.25, INK);
            diode((3.0, 4.0), (3.0, -4.0), theme::GOLD);
        }
        Glyph::Guard => {
            line(&[(-8.0, -1.8), (-8.0, 1.8)], 0.3, INK);
            line(&[(-7.0, -0.9), (-7.0, 0.9)], 0.55, INK);
            diode((-7.0, 0.0), (1.5, 0.0), theme::GOLD);
            block(3.0, -2.6, 8.5, 2.6, 0.5, Color32::from_rgb(52, 52, 58));
            line(&[(1.5, 0.0), (3.0, 0.0)], 0.25, INK);
        }
        Glyph::Clamp => {
            line(&[(-4.0, -5.0), (6.0, -5.0)], 0.3, theme::RED);
            line(&[(-4.0, 5.0), (6.0, 5.0)], 0.3, DIM);
            line(&[(-9.0, 0.0), (8.0, 0.0)], 0.25, INK);
            diode((1.0, 0.0), (1.0, -5.0), theme::GOLD);
            diode((1.0, 5.0), (1.0, 0.0), theme::GOLD);
        }
        Glyph::Follower => {
            opamp();
            line(&[(-7.0, 1.6), (-2.5, 1.6)], 0.25, INK);
            line(&[(5.5, 0.0), (5.5, -4.6), (-4.5, -4.6), (-4.5, -1.6), (-2.5, -1.6)], 0.25, theme::GOLD);
        }
        Glyph::NonInverting => {
            opamp();
            line(&[(-7.0, 1.6), (-2.5, 1.6)], 0.25, INK);
            line(&[(5.5, 0.0), (5.5, -4.6), (2.5, -4.6)], 0.25, INK);
            zig((2.5, -4.6), (-3.0, -4.6), theme::GOLD);
            line(&[(-3.0, -4.6), (-4.5, -4.6), (-4.5, -1.6), (-2.5, -1.6)], 0.25, INK);
            zig((-4.5, -1.6), (-9.0, -1.6), theme::GOLD);
        }
        Glyph::Inverting | Glyph::Summer => {
            opamp();
            line(&[(-2.5, 1.6), (-4.0, 1.6), (-4.0, 3.6)], 0.25, INK);
            line(&[(-5.0, 3.6), (-3.0, 3.6)], 0.3, DIM);
            line(&[(5.5, 0.0), (5.5, -4.6), (2.5, -4.6)], 0.25, INK);
            zig((2.5, -4.6), (-3.0, -4.6), theme::GOLD);
            line(&[(-3.0, -4.6), (-4.5, -4.6), (-4.5, -1.6), (-2.5, -1.6)], 0.25, INK);
            zig((-4.5, -1.6), (-9.0, -1.6), theme::GOLD);
            if glyph == Glyph::Summer {
                zig((-4.5, -1.6), (-9.0, 1.2), theme::GOLD);
            }
        }
        Glyph::Comparator => {
            opamp();
            line(&[(-7.0, -1.6), (-2.5, -1.6)], 0.25, INK);
            line(&[(-7.0, 1.6), (-2.5, 1.6)], 0.25, INK);
            line(&[(4.6, -2.4), (5.6, -2.4), (5.6, -4.6), (7.0, -4.6), (7.0, -2.4), (8.0, -2.4)], 0.25, theme::GOLD);
        }
        Glyph::BuzzerTht => {
            line(&[(-1.6, 2.6), (-1.6, 5.0)], 0.3, silver);
            line(&[(1.6, 2.6), (1.6, 5.0)], 0.3, silver);
            block(-4.2, -3.6, 4.2, 2.8, 0.8, black);
            block(-4.2, -4.4, 4.2, -3.2, 0.6, Color32::from_rgb(52, 52, 58));
            disc(0.0, -3.8, 0.7, Color32::from_rgb(10, 10, 12));
            line(&[(-3.2, -1.4), (-2.2, -1.4)], 0.25, silver);
            line(&[(-2.7, -1.9), (-2.7, -0.9)], 0.25, silver);
        }
        Glyph::BuzzerSmd => {
            block(-5.2, 1.6, -3.6, 3.2, 0.1, silver);
            block(3.6, 1.6, 5.2, 3.2, 0.1, silver);
            block(-4.0, -2.8, 4.0, 3.0, 0.4, black);
            block(-4.0, -3.4, 4.0, -2.4, 0.3, Color32::from_rgb(52, 52, 58));
            disc(3.2, 0.2, 0.55, Color32::from_rgb(10, 10, 12));
        }
        Glyph::Piezo => {
            disc(0.0, -0.4, 4.4, Color32::from_rgb(206, 164, 70));
            disc(0.0, -0.4, 2.9, Color32::from_rgb(232, 232, 226));
            line(&[(-1.0, 1.6), (-3.0, 5.0)], 0.3, theme::RED);
            line(&[(3.4, 2.4), (4.4, 5.0)], 0.3, black);
        }
        Glyph::Speaker => {
            ring(0.0, 0.0, 4.4, 0.5, Color32::from_rgb(70, 70, 76));
            disc(0.0, 0.0, 3.9, Color32::from_rgb(40, 40, 44));
            ring(0.0, 0.0, 2.4, 0.25, Color32::from_rgb(70, 70, 76));
            disc(0.0, 0.0, 1.3, Color32::from_rgb(86, 86, 92));
        }
        Glyph::Tactile => {
            for (gx, gy) in [(-3.4f32, -2.0f32), (3.4, -2.0), (-3.4, 2.0), (3.4, 2.0)] {
                line(&[(gx, gy), (gx + 1.6 * gx.signum(), gy)], 0.3, silver);
            }
            block(-3.4, -3.4, 3.4, 3.4, 0.4, Color32::from_rgb(58, 58, 64));
            disc(0.0, 0.0, 2.0, black);
        }
        Glyph::SlideSwitch => {
            for gx in [-2.2f32, 0.0, 2.2] {
                line(&[(gx, 1.6), (gx, 5.0)], 0.3, silver);
            }
            block(-4.6, -2.2, 4.6, 1.8, 0.3, Color32::from_rgb(170, 172, 178));
            block(-3.0, -1.2, 3.0, 0.8, 0.2, black);
            block(-2.6, -3.6, -0.4, 0.4, 0.2, Color32::from_rgb(58, 58, 64));
        }
        Glyph::ToggleSwitch => {
            for gx in [-2.0f32, 0.0, 2.0] {
                line(&[(gx, 2.6), (gx, 5.0)], 0.3, silver);
            }
            block(-3.6, -0.6, 3.6, 2.8, 0.3, Color32::from_rgb(40, 70, 120));
            block(-1.3, -1.8, 1.3, -0.4, 0.2, silver);
            line(&[(0.0, -1.6), (2.4, -4.8)], 0.9, silver);
        }
        Glyph::DipSwitch => {
            block(-5.4, -2.8, 5.4, 2.8, 0.3, Color32::from_rgb(190, 40, 40));
            for (index, up) in [true, false, true, true].into_iter().enumerate() {
                let gx = -3.9 + 2.6 * index as f32;
                block(gx - 0.8, -1.9, gx + 0.8, 1.9, 0.1, Color32::from_rgb(120, 24, 24));
                let (top, bottom) = if up { (-1.9, -0.2) } else { (0.2, 1.9) };
                block(gx - 0.7, top, gx + 0.7, bottom, 0.1, Color32::from_rgb(236, 236, 230));
            }
        }
        Glyph::Relay => {
            for gx in [-3.0f32, -1.0, 1.0, 3.0] {
                line(&[(gx, 2.6), (gx, 5.0)], 0.3, silver);
            }
            block(-4.6, -4.0, 4.6, 2.8, 0.4, Color32::from_rgb(40, 96, 170));
            let (cx, cy) = at(0.0, -0.8);
            pen.bold(cx, cy, Align2::CENTER_CENTER, "5V", 0.24 * size, Color32::WHITE, shown);
        }
        Glyph::CoinCell => {
            disc(0.0, 0.0, 4.5, silver);
            ring(0.0, 0.0, 3.9, 0.15, Color32::from_rgb(140, 140, 148));
            let (cx, cy) = at(0.0, 0.2);
            pen.bold(cx, cy, Align2::CENTER_CENTER, "+ 3V", 0.2 * size, black, shown);
        }
        Glyph::CellAa => {
            block(-6.6, -2.0, 6.0, 2.0, 0.5, Color32::from_rgb(210, 150, 50));
            block(-6.6, -2.0, -3.4, 2.0, 0.5, black);
            block(6.0, -0.9, 7.0, 0.9, 0.2, silver);
            let (cx, cy) = at(1.2, 0.0);
            pen.bold(cx, cy, Align2::CENTER_CENTER, "1.5V", 0.2 * size, black, shown);
        }
        Glyph::Block9V => {
            block(-3.4, -3.0, 3.4, 4.6, 0.4, black);
            block(-3.4, 1.4, 3.4, 4.6, 0.4, Color32::from_rgb(210, 150, 50));
            disc(-1.5, -3.6, 0.9, silver);
            ring(1.5, -3.6, 1.0, 0.35, silver);
            let (cx, cy) = at(0.0, -0.6);
            pen.bold(cx, cy, Align2::CENTER_CENTER, "9V", 0.24 * size, Color32::WHITE, shown);
        }
        Glyph::LiIon => {
            block(-6.6, -2.2, 6.2, 2.2, 0.6, Color32::from_rgb(40, 130, 200));
            block(6.2, -1.0, 7.0, 1.0, 0.2, silver);
            let (cx, cy) = at(-0.4, 0.0);
            pen.bold(cx, cy, Align2::CENTER_CENTER, "3.7V", 0.2 * size, Color32::WHITE, shown);
        }
        Glyph::UsbPlug => {
            block(-6.0, -2.4, 0.0, 2.4, 0.5, black);
            block(0.0, -1.8, 5.4, 1.8, 0.2, silver);
            block(1.0, -0.9, 2.2, -0.2, 0.0, black);
            block(3.2, -0.9, 4.4, -0.2, 0.0, black);
            line(&[(-9.5, 0.0), (-6.0, 0.0)], 0.9, black);
        }
        Glyph::PotPanel => {
            for gx in [-2.2f32, 0.0, 2.2] {
                line(&[(gx, 2.4), (gx, 5.0)], 0.3, silver);
            }
            disc(0.0, -0.6, 4.0, Color32::from_rgb(110, 112, 120));
            disc(0.0, -0.6, 2.2, silver);
            line(&[(0.0, -0.6), (1.4, -2.2)], 0.4, black);
        }
        Glyph::PotSlide => {
            block(-7.0, -1.6, 7.0, 1.6, 0.3, Color32::from_rgb(110, 112, 120));
            block(-6.0, -0.3, 6.0, 0.3, 0.1, black);
            block(0.6, -3.0, 2.6, 3.0, 0.3, Color32::from_rgb(236, 236, 230));
        }
        Glyph::CrystalCan => {
            line(&[(-1.8, 2.0), (-1.8, 5.0)], 0.3, silver);
            line(&[(1.8, 2.0), (1.8, 5.0)], 0.3, silver);
            block(-4.2, -3.0, 4.2, 2.2, 1.6, silver);
            let (cx, cy) = at(0.0, -0.4);
            pen.bold(cx, cy, Align2::CENTER_CENTER, "20.000", 0.17 * size, black, shown);
        }
        Glyph::CrystalSmd => {
            block(-4.4, -2.4, 4.4, 2.4, 0.3, Color32::from_rgb(214, 190, 120));
            block(-3.6, -1.7, 3.6, 1.7, 0.2, silver);
            for (gx, gy) in [(-3.8f32, -1.9f32), (3.8, -1.9), (-3.8, 1.9), (3.8, 1.9)] {
                disc(gx, gy, 0.6, Color32::from_rgb(214, 148, 72));
            }
        }
        Glyph::Resonator => {
            for gx in [-2.2f32, 0.0, 2.2] {
                line(&[(gx, 1.6), (gx, 5.0)], 0.3, silver);
            }
            block(-3.8, -3.2, 3.8, 1.8, 1.2, Color32::from_rgb(40, 96, 190));
        }
        Glyph::OscillatorCan => {
            for (gx, gy) in [(-3.0f32, 2.6f32), (3.0, 2.6)] {
                line(&[(gx, gy), (gx, 5.0)], 0.3, silver);
            }
            block(-4.6, -3.6, 4.6, 2.8, 0.5, silver);
            disc(-3.4, -2.4, 0.5, black);
            let (cx, cy) = at(0.4, -0.2);
            pen.bold(cx, cy, Align2::CENTER_CENTER, "OSC", 0.2 * size, black, shown);
        }
        Glyph::OledModule => {
            block(-6.0, -4.4, 6.0, 4.4, 0.4, Color32::from_rgb(14, 38, 76));
            block(-5.2, -2.4, 5.2, 3.6, 0.2, Color32::from_rgb(3, 4, 6));
            for gx in [-2.4f32, -0.8, 0.8, 2.4] {
                disc(gx, -3.5, 0.4, Color32::from_rgb(226, 190, 96));
            }
            line(&[(-4.0, -0.6), (1.0, -0.6)], 0.4, Color32::from_rgb(186, 226, 255));
            line(&[(-4.0, 1.2), (3.4, 1.2)], 0.4, Color32::from_rgb(186, 226, 255));
        }
        Glyph::Lcd => {
            block(-8.0, -4.0, 8.0, 4.0, 0.3, Color32::from_rgb(22, 78, 58));
            block(-6.8, -2.4, 6.8, 2.4, 0.2, Color32::from_rgb(96, 150, 60));
            for row in [-1.1f32, 1.1] {
                for column in 0..8 {
                    block(-6.0 + 1.5 * column as f32, row - 0.7, -5.0 + 1.5 * column as f32, row + 0.7, 0.0, Color32::from_rgb(40, 70, 30));
                }
            }
        }
        Glyph::SevenSegment => {
            block(-3.6, -4.8, 3.6, 4.8, 0.3, black);
            let lit = theme::RED;
            line(&[(-1.6, -3.4), (1.6, -3.4)], 0.6, lit);
            line(&[(-1.6, 0.0), (1.6, 0.0)], 0.6, lit);
            line(&[(-1.6, 3.4), (1.6, 3.4)], 0.6, lit);
            line(&[(2.0, -3.0), (2.0, -0.4)], 0.6, lit);
            line(&[(2.0, 0.4), (2.0, 3.0)], 0.6, lit);
            line(&[(-2.0, -3.0), (-2.0, -0.4)], 0.6, lit);
            line(&[(-2.0, 0.4), (-2.0, 3.0)], 0.6, Color32::from_rgb(70, 24, 24));
        }
        Glyph::NanoBoard => {
            block(-8.0, -3.0, 8.0, 3.0, 0.4, Color32::from_rgb(22, 60, 108));
            block(-8.6, -1.3, -6.2, 1.3, 0.2, silver);
            block(-1.6, -1.6, 1.6, 1.6, 0.2, black);
            for column in 0..12 {
                let gx = -5.2 + 1.1 * column as f32;
                disc(gx, -2.5, 0.3, Color32::from_rgb(226, 190, 96));
                disc(gx, 2.5, 0.3, Color32::from_rgb(226, 190, 96));
            }
        }
        Glyph::Dip8 | Glyph::Dip40 => {
            let (half, legs) = if glyph == Glyph::Dip8 { (2.6f32, 4) } else { (8.4, 14) };
            for leg in 0..legs {
                let gx = -half + 0.5 + (2.0 * half - 1.0) * leg as f32 / (legs - 1) as f32;
                line(&[(gx, -3.4), (gx, 3.4)], 0.3, silver);
            }
            block(-half, -2.2, half, 2.2, 0.3, black);
            disc(-half + 0.9, 1.2, 0.4, Color32::from_rgb(110, 110, 118));
        }
        Glyph::RadioModule => {
            block(-6.0, -4.0, 6.0, 4.0, 0.3, black);
            block(-5.2, -1.2, 5.2, 3.4, 0.2, silver);
            line(&[(-5.0, -2.4), (-2.6, -2.4), (-2.6, -3.4), (-0.2, -3.4), (-0.2, -2.4), (2.2, -2.4), (2.2, -3.4), (4.6, -3.4)], 0.3, Color32::from_rgb(214, 148, 72));
        }
        Glyph::IrLed | Glyph::IrEye => {
            line(&[(-1.2, 2.0), (-1.2, 5.0)], 0.3, silver);
            line(&[(1.2, 2.0), (1.2, 5.0)], 0.3, silver);
            let body = if glyph == Glyph::IrLed { Color32::from_rgb(170, 200, 232) } else { Color32::from_rgb(52, 52, 60) };
            disc(0.0, -1.8, 2.8, body);
            block(-2.8, -1.8, 2.8, 1.6, 0.0, body);
            block(-3.2, 1.2, 3.2, 2.2, 0.3, body);
            if glyph == Glyph::IrEye {
                disc(0.0, -1.6, 1.9, Color32::from_rgb(18, 18, 22));
            }
            if glyph == Glyph::IrLed {
                for gy in [-3.2f32, -1.6, 0.0] {
                    let (from, to) = (at(4.0, gy), at(7.4, gy - 1.2));
                    pen.arrow(from, to, 0.22 * s, tint(Color32::from_rgb(214, 96, 150)));
                }
            }
        }
        Glyph::IrReceiver => {
            for gx in [-2.0f32, 0.0, 2.0] {
                line(&[(gx, 2.0), (gx, 5.0)], 0.3, silver);
            }
            block(-3.4, -3.6, 3.4, 2.2, 0.5, black);
            disc(0.0, -1.0, 1.9, Color32::from_rgb(44, 44, 50));
        }
        Glyph::Text(words) => {
            let fits = (1.6 / words.chars().count().max(1) as f32).min(0.62);
            pen.bold(x, y, Align2::CENTER_CENTER, words, fits * size, theme::GOLD, shown);
        }
    }
}
/// A small picture of a thing, for a place that is not a drawing of a lesson: the opening has
/// parts in it, and the tray it takes them from. `size` is its height in points, and `shown`
/// how much of it is there.
pub(crate) fn glyph_at(painter: &Painter, kind: Glyph, center: Pos2, size: f32, shown: f32) {
    if shown <= 0.0 || size <= 0.5 {
        return;
    }
    // A board that begins at the corner of the screen and counts in points: the places of
    // the drawing are then places of the screen.
    let pen = Pen {
        painter,
        rect: Rect::from_min_size(Pos2::ZERO, egui::Vec2::ZERO),
        unit: 1.0,
        stage: 0,
        since: 10.0,
        clock: 0.0,
        small: false,
    };
    glyph(&pen, kind, center.x, center.y, size, shown.min(1.0));
}

/// How much of something that belongs to one stage alone is there.
fn only(pen: &Pen, stage: u8) -> f32 {
    if pen.stage == stage {
        pen.shown(stage)
    } else {
        0.0
    }
}

/// Resistances as narrow places in pipes: one after the other, and side by side.
fn combine(pen: &Pen) {
    let pinch = |x: f32, y: f32, lit: f32| {
        for side in [-1.0f32, 1.0] {
            pen.painter.add(Shape::convex_polygon(
                vec![
                    pen.at(x - 2.6, y + side * 1.7),
                    pen.at(x + 2.6, y + side * 1.7),
                    pen.at(x + 1.2, y + side * 0.55),
                    pen.at(x - 1.2, y + side * 0.55),
                ],
                theme::mix(theme::PANEL, theme::GOLD, 0.35 * lit),
                Stroke::NONE,
            ));
        }
    };
    // In series: one pipe, two narrow places.
    let series = pen.shown(0);
    pen.line(&[(10.0, 14.0), (58.0, 14.0)], 3.4, PIPE);
    pen.flow(&[(10.0, 14.0), (58.0, 14.0)], 4.4, 4.0, 0.5, theme::GOLD);
    pinch(26.0, 14.0, series);
    pinch(42.0, 14.0, series);
    pen.bold(26.0, 9.0, Align2::CENTER_CENTER, "R1", 1.8, Color32::WHITE, series);
    pen.bold(42.0, 9.0, Align2::CENTER_CENTER, "R2", 1.8, Color32::WHITE, series);
    pen.bold(62.0, 12.0, Align2::LEFT_CENTER, "in series: one after the other", 1.9, Color32::WHITE, series);
    pen.formula("R = R1 + R2", 62.0, 16.6, 2.4, theme::with_alpha(theme::GOLD, series), 1.0);
    // In parallel: two pipes side by side.
    let parallel = pen.shown(1);
    if parallel > 0.0 {
        let upper = [(10.0, 35.0), (17.0, 35.0), (22.0, 30.0), (46.0, 30.0), (51.0, 35.0), (58.0, 35.0)];
        let lower = [(10.0, 35.0), (17.0, 35.0), (22.0, 40.0), (46.0, 40.0), (51.0, 35.0), (58.0, 35.0)];
        pen.line(&upper, 3.4, theme::with_alpha(PIPE, parallel));
        pen.line(&lower, 3.4, theme::with_alpha(PIPE, parallel));
        pen.flow(&upper, 4.4, 7.5, 0.5, theme::GOLD);
        pen.flow(&lower, 6.6, 7.5, 0.5, theme::GOLD);
        pinch(34.0, 30.0, parallel);
        pinch(34.0, 40.0, parallel);
        pen.bold(34.0, 25.6, Align2::CENTER_CENTER, "R1", 1.8, Color32::WHITE, parallel);
        pen.bold(34.0, 44.6, Align2::CENTER_CENTER, "R2", 1.8, Color32::WHITE, parallel);
        pen.bold(62.0, 32.0, Align2::LEFT_CENTER, "in parallel: side by side", 1.9, Color32::WHITE, parallel);
        pen.formula("{1|R} = {1|R1} + {1|R2}", 62.0, 38.0, 2.2, theme::with_alpha(theme::GOLD, parallel), 1.0);
    }
    // With numbers, and the two checks.
    let numbers = only(pen, 2);
    pen.bold(62.0, 21.6, Align2::LEFT_CENTER, "100 Ω + 220 Ω = 320 Ω", 1.8, INK, numbers);
    pen.bold(62.0, 43.6, Align2::LEFT_CENTER, "100 Ω beside 220 Ω = 68.8 Ω", 1.8, INK, numbers);
    let checks = only(pen, 3);
    pen.bold(62.0, 21.6, Align2::LEFT_CENTER, "always larger than the largest", 1.8, theme::GREEN, checks);
    pen.bold(62.0, 43.6, Align2::LEFT_CENTER, "always smaller than the smallest", 1.8, theme::GREEN, checks);
}

/// A wave going down a line, the part that comes back, and what the two add up to.
fn standing(pen: &Pen) {
    let (left, right, mid, high, long) = (16.0f32, 84.0f32, 20.0f32, 5.2f32, 17.0f32);
    // How much comes back: nothing, a third, and in the last stage all of it.
    let back = if pen.stage == 0 { 0.0 } else { 0.333 + 0.667 * pen.shown(4) };
    let turn = |x: f32, way: f32| TAU * (x - way * pen.clock * 7.0) / long;
    pen.block(6.0, mid - 4.0, 9.0, 8.0, 1.0, theme::PANEL_RAISED);
    pen.text(10.5, mid, Align2::CENTER_CENTER, "radio", 1.4, DIM, 1.0);
    pen.line(&[(right + 2.0, mid + 5.0), (right + 2.0, mid - 6.0)], 0.5, INK);
    pen.line(&[(right, mid - 8.0), (right + 2.0, mid - 6.0), (right + 4.0, mid - 8.0)], 0.35, INK);
    pen.line(&[(left, mid), (right, mid)], 0.12, FAINT);
    let xs: Vec<f32> = (0..=272).map(|step| left + 0.25 * step as f32).collect();
    let summed = pen.stage >= 2;
    let dimmed = if summed { 0.35 } else { 1.0 };
    let forward: Vec<(f32, f32)> = xs.iter().map(|&x| (x, mid - high * turn(x, 1.0).sin())).collect();
    pen.line(&forward, 0.3, theme::with_alpha(theme::GOLD, dimmed));
    if back > 0.0 {
        let returning: Vec<(f32, f32)> = xs.iter().map(|&x| (x, mid - back * high * turn(x, -1.0).sin())).collect();
        pen.line(&returning, 0.3, theme::with_alpha(theme::RED, dimmed * pen.shown(1)));
    }
    if summed {
        // The two added up, and the outline the sum never leaves.
        let sum: Vec<(f32, f32)> = xs
            .iter()
            .map(|&x| (x, mid - high * (turn(x, 1.0).sin() + back * turn(x, -1.0).sin())))
            .collect();
        pen.line(&sum, 0.5, Color32::WHITE);
        let outline = |x: f32| high * (1.0 + back * back + 2.0 * back * (2.0 * TAU * x / long).cos()).max(0.0).sqrt();
        for side in [-1.0f32, 1.0] {
            let edge: Vec<(f32, f32)> = xs.iter().map(|&x| (x, mid + side * outline(x))).collect();
            pen.line(&edge, 0.14, theme::with_alpha(theme::CHANNELS[1], 0.8 * pen.shown(2)));
        }
        // Where it is highest and where lowest. The outline is highest where x is a whole
        // number of half waves.
        let crest = long * 2.0;
        let dip = long * 2.25;
        let marks = pen.shown(2) * (1.0 - pen.shown(4));
        pen.bold(crest, mid - outline(crest) - 2.2, Align2::CENTER_CENTER, "highest", 1.5, theme::CHANNELS[1], marks);
        pen.bold(dip, mid + outline(dip) + 2.4, Align2::CENTER_CENTER, "lowest", 1.5, theme::CHANNELS[1], marks);
    }
    let says = |stage: u8, words: &str, color: Color32| {
        pen.bold(50.0, 34.5, Align2::CENTER_CENTER, words, 1.9, color, only(pen, stage));
    };
    says(0, "matched: the wave only goes forward", theme::GOLD);
    says(1, "not matched: a second wave comes back", theme::RED);
    says(2, "the two add up to a pattern that stands still", Color32::WHITE);
    says(4, "no antenna: all of it comes back, and the lowest is nothing", theme::RED);
    let ratio = only(pen, 3);
    if ratio > 0.0 {
        let text = "SWR = {highest|lowest} = {1 + 0.33|1 − 0.33} = 2";
        let wide = pen.formula_wide(text, 2.8);
        pen.formula(text, 50.0 - 0.5 * wide, 39.0, 2.8, theme::with_alpha(Color32::WHITE, ratio), 1.0);
    }
}

/// What a resistor, a coil and a capacitor each do as the frequency rises.
fn reactance(pen: &Pen) {
    let (left, right, top, bottom) = (16.0f32, 78.0f32, 8.0f32, 40.0f32);
    pen.line(&[(left, top), (left, bottom), (right, bottom)], 0.2, FAINT);
    pen.text(right, bottom + 2.2, Align2::RIGHT_CENTER, "frequency, rising", 1.4, DIM, 1.0);
    pen.text(left, top - 2.2, Align2::LEFT_CENTER, "ohms", 1.4, DIM, 1.0);
    let resistor = pen.shown(0);
    pen.line(&[(left, 26.0), (left + (right - left) * resistor, 26.0)], 0.4, INK);
    pen.bold(right + 1.5, 26.0, Align2::LEFT_CENTER, "a resistor", 1.7, INK, resistor);
    pen.text(right + 1.5, 28.8, Align2::LEFT_CENTER, "the same everywhere", 1.3, DIM, resistor);
    let blue = theme::CHANNELS[1];
    let pink = theme::CHANNELS[2];
    let coil = |x: f32| bottom - (x - left) * 0.47;
    let capacitor = |x: f32| bottom - 250.0 / (x - left + 7.0);
    let drawn = |shown: f32, curve: &dyn Fn(f32) -> f32| -> Vec<(f32, f32)> {
        (0..=124)
            .map(|step| left + 0.5 * step as f32)
            .take_while(|x| *x <= left + (right - left) * shown)
            .map(|x| (x, curve(x).max(top - 1.0)))
            .collect()
    };
    let rising = drawn(pen.shown(1), &coil);
    if rising.len() > 1 {
        pen.line(&rising, 0.45, blue);
        pen.bold(right + 1.5, 11.5, Align2::LEFT_CENTER, "a coil", 1.7, blue, pen.shown(1));
        pen.text(right + 1.5, 14.3, Align2::LEFT_CENTER, "more and more", 1.3, DIM, pen.shown(1));
    }
    let falling = drawn(pen.shown(2), &capacitor);
    if falling.len() > 1 {
        pen.line(&falling, 0.45, pink);
        pen.bold(right + 1.5, 36.4, Align2::LEFT_CENTER, "a capacitor", 1.7, pink, pen.shown(2));
        pen.text(right + 1.5, 39.2, Align2::LEFT_CENTER, "less and less", 1.3, DIM, pen.shown(2));
    }
    // Where the two are equal they cancel.
    let cancel = pen.shown(3);
    if cancel > 0.0 {
        let x = (0..=124).map(|step| left + 0.5 * step as f32).min_by(|a, b| (coil(*a) - capacitor(*a)).abs().total_cmp(&(coil(*b) - capacitor(*b)).abs())).unwrap_or(left);
        let beat = (pen.clock * 0.9).fract();
        pen.ring(x, coil(x), 1.2 + 2.6 * beat, 0.2, theme::with_alpha(theme::GOLD, (1.0 - beat) * cancel));
        pen.disc(x, coil(x), 1.0, theme::with_alpha(theme::GOLD, cancel));
        pen.dashes((x, coil(x)), (x, bottom), 0.14, theme::with_alpha(theme::GOLD, 0.7 * cancel));
        pen.bold(x + 2.4, coil(x) + 4.6, Align2::LEFT_CENTER, "here they cancel", 1.8, theme::GOLD, cancel);
    }
}

/// Powers a thousand times apart on one scale.
fn decibel(pen: &Pen) {
    let base = 39.0;
    let bars = [
        (0u8, "1 mW", "0 dBm", 5.0f32),
        (1, "2 mW", "3 dBm", 7.4),
        (2, "10 mW", "10 dBm", 13.0),
        (3, "100 mW", "20 dBm", 21.0),
        (4, "1 W", "30 dBm", 29.0),
    ];
    pen.line(&[(10.0, base), (90.0, base)], 0.15, FAINT);
    for (index, (stage, power, level, high)) in bars.iter().enumerate() {
        let shown = pen.shown(*stage);
        if shown <= 0.0 {
            continue;
        }
        let x = 16.0 + 15.5 * index as f32;
        pen.block(x, base - high * shown, 8.0, high * shown, 0.6, if pen.stage == *stage { theme::GOLD } else { Color32::from_rgb(120, 96, 40) });
        pen.bold(x + 4.0, base - high - 2.2, Align2::CENTER_CENTER, power, 1.7, Color32::WHITE, shown);
        pen.bold(x + 4.0, base + 2.6, Align2::CENTER_CENTER, level, 1.5, theme::CHANNELS[1], pen.shown(4));
    }
    let step = |stage: u8, index: f32, words: &str| {
        let shown = only(pen, stage);
        if shown > 0.0 {
            let x = 16.0 + 15.5 * index;
            pen.arrow((x - 6.0, base - 2.0), (x + 1.5, base - 2.0), 0.25, theme::with_alpha(Color32::WHITE, shown));
            pen.bold(50.0, 45.6, Align2::CENTER_CENTER, words, 2.0, Color32::WHITE, shown);
        }
    };
    pen.bold(50.0, 45.6, Align2::CENTER_CENTER, "one small scale for powers a million million times apart", 1.8, Color32::WHITE, only(pen, 0));
    step(1, 1.0, "twice the power: + 3 dB");
    step(2, 2.0, "ten times the power: + 10 dB");
    step(3, 3.0, "a hundred times: 10 dB + 10 dB = 20 dB");
    pen.bold(50.0, 45.6, Align2::CENTER_CENTER, "dBm: decibels above one milliwatt", 2.0, theme::CHANNELS[1], only(pen, 4));
}

/// The radio spectrum, band by band.
fn spectrum(pen: &Pen) {
    let bands = [
        ("VLF", "3 kHz", "", ""),
        ("LF", "30 kHz", "", ""),
        ("MF", "300 kHz", "Medium: 300 kHz to 3 MHz", "AM radio  ·  follows the ground for hundreds of km"),
        ("HF", "3 MHz", "High: 3 to 30 MHz", "shortwave  ·  bounces off the sky, across oceans"),
        ("VHF", "30 MHz", "Very high: 30 to 300 MHz", "FM radio, television  ·  straight lines from here up"),
        ("UHF", "300 MHz", "Ultra high: 300 MHz to 3 GHz", "LoRa 433 and 915  ·  phones  ·  Wi-Fi, Bluetooth 2.4 GHz"),
        ("SHF", "3 GHz", "Super high: 3 to 30 GHz", "5 GHz Wi-Fi  ·  satellites  ·  radar"),
        ("EHF", "30 GHz", "", ""),
    ];
    let wide = 11.0;
    let came = pen.shown(0);
    for (index, (name, from, title, lives)) in bands.iter().enumerate() {
        let x = 6.0 + wide * index as f32;
        let here = pen.stage >= 1 && usize::from(pen.stage) + 1 == index;
        // Warm colours for long waves, cold for short ones.
        let color = theme::mix(Color32::from_rgb(180, 70, 40), Color32::from_rgb(70, 120, 210), index as f32 / 7.0);
        pen.block(x + 0.2, 15.0, wide - 0.4, 8.0, 0.6, theme::with_alpha(color, came * if here || pen.stage == 0 { 1.0 } else { 0.4 }));
        pen.bold(x + 0.5 * wide, 19.0, Align2::CENTER_CENTER, name, 1.7, Color32::WHITE, came);
        pen.text(x, 25.4, Align2::CENTER_CENTER, from, 1.15, DIM, came);
        if here {
            let lit = pen.shown(pen.stage);
            pen.point(x + 0.2, 15.0, wide - 0.4, 8.0, lit);
            pen.bold(50.0, 33.5, Align2::CENTER_CENTER, title, 2.2, Color32::WHITE, lit);
            pen.bold(50.0, 38.6, Align2::CENTER_CENTER, lives, 1.7, theme::GOLD, lit);
            pen.line(&[(x + 0.5 * wide, 23.6), (x + 0.5 * wide, 28.0), (50.0, 30.6)], 0.14, theme::with_alpha(theme::GOLD, 0.6 * lit));
        }
    }
    pen.text(94.0, 25.4, Align2::CENTER_CENTER, "300 GHz", 1.15, DIM, came);
    pen.text(6.0, 11.6, Align2::LEFT_CENTER, "long waves: 100 km", 1.3, DIM, came);
    pen.text(94.0, 11.6, Align2::RIGHT_CENTER, "short waves: 1 mm", 1.3, DIM, came);
    pen.arrow((30.0, 11.6), (66.0, 11.6), 0.14, theme::with_alpha(FAINT, came));
    pen.bold(50.0, 36.0, Align2::CENTER_CENTER, "one spectrum, divided into bands that each behave differently", 1.8, Color32::WHITE, only(pen, 0));
}

/// The three ways a radio wave gets there.
fn propagation(pen: &Pen) {
    // The Earth is a circle far larger than the board; the upper air another round it.
    let (cx, cy, earth) = (50.0f32, 150.0f32, 112.0f32);
    let on = |x: f32, radius: f32| cy - (radius * radius - (x - cx) * (x - cx)).max(0.0).sqrt();
    let arc = |radius: f32, from: f32, to: f32| -> Vec<(f32, f32)> {
        (0..=60).map(|step| from + (to - from) * step as f32 / 60.0).map(|x| (x, on(x, radius))).collect()
    };
    pen.line(&arc(earth, 2.0, 98.0), 0.5, Color32::from_rgb(70, 110, 82));
    let sky = earth + 27.0;
    let tower = |x: f32, high: f32, color: Color32| {
        let foot = on(x, earth);
        pen.line(&[(x, foot), (x, foot - high)], 0.45, color);
        pen.line(&[(x - 1.4, foot - high - 1.6), (x, foot - high), (x + 1.4, foot - high - 1.6)], 0.3, color);
        foot - high
    };
    let sender = tower(16.0, 5.0, INK);
    let ground = only(pen, 0);
    if ground > 0.0 {
        let path = arc(earth + 1.2, 16.0, 16.0 + 76.0 * ground);
        pen.line(&path, 0.35, theme::GOLD);
        pen.flow(&arc(earth + 1.2, 16.0, 92.0), 5.0, 9.0, 0.45, theme::GOLD);
        pen.bold(50.0, 12.0, Align2::CENTER_CENTER, "ground wave", 2.2, theme::GOLD, ground);
        pen.text(50.0, 16.0, Align2::CENTER_CENTER, "low frequencies follow the curve of the Earth", 1.5, DIM, ground);
    }
    let bounced = only(pen, 1);
    if bounced > 0.0 {
        pen.line(&arc(sky, 2.0, 98.0), 0.9, theme::with_alpha(theme::CHANNELS[1], 0.28 * bounced));
        pen.text(96.0, on(96.0, sky) - 2.4, Align2::RIGHT_CENTER, "the ionosphere", 1.3, theme::CHANNELS[1], bounced);
        let hop = [(16.0, sender), (46.0, on(46.0, sky) + 0.8), (78.0, on(78.0, earth))];
        pen.line(&hop, 0.35, theme::with_alpha(theme::GOLD, bounced));
        pen.flow(&hop, 6.0, 12.0, 0.45, theme::GOLD);
        tower(78.0, 3.0, INK);
        pen.bold(47.0, 30.0, Align2::CENTER_CENTER, "sky wave", 2.2, theme::GOLD, bounced);
        pen.text(47.0, 34.0, Align2::CENTER_CENTER, "shortwave is bent back down, far away", 1.5, DIM, bounced);
    }
    let straight = pen.shown(2);
    if pen.stage >= 2 {
        let near = tower(52.0, 5.0, INK);
        let far_foot = on(90.0, earth);
        tower(90.0, 2.0, FAINT);
        pen.line(&[(16.0, sender), (52.0, near)], 0.35, theme::with_alpha(theme::GOLD, straight));
        pen.flow(&[(16.0, sender), (52.0, near)], 5.0, 11.0, 0.45, theme::GOLD);
        // Carried on, the straight line passes over the head of the station beyond.
        let beyond = (90.0, sender + (near - sender) * (90.0 - 16.0) / (52.0 - 16.0));
        pen.dashes((52.0, near), beyond, 0.18, theme::with_alpha(theme::GOLD, 0.6 * straight));
        pen.text(90.0, far_foot + 3.0, Align2::CENTER_CENTER, "hidden by the curve", 1.3, theme::RED, straight);
        pen.bold(50.0, 10.0, Align2::CENTER_CENTER, "line of sight", 2.2, theme::GOLD, only(pen, 2));
        pen.text(50.0, 14.0, Align2::CENTER_CENTER, "above 30 MHz the two antennas have to see each other", 1.5, DIM, only(pen, 2));
    }
    let horizon = only(pen, 3);
    if horizon > 0.0 {
        pen.text(13.0, sender + 2.0, Align2::RIGHT_CENTER, "h1", 1.4, theme::GOLD, horizon);
        pen.text(55.0, on(52.0, earth) - 3.0, Align2::LEFT_CENTER, "h2", 1.4, theme::GOLD, horizon);
        let text = "d = 4.12 × (√(h_1) + √(h_2)) km";
        let wide = pen.formula_wide(text, 3.0);
        pen.formula(text, 50.0 - 0.5 * wide, 12.0, 3.0, theme::with_alpha(Color32::WHITE, horizon), 1.0);
        pen.text(50.0, 17.4, Align2::CENTER_CENTER, "the heights in metres: how far two antennas can see each other", 1.4, DIM, horizon);
    }
}

/// A link added up in decibels, as a path of levels.
fn budget(pen: &Pen) {
    // The height of a level on the board, from 30 dBm at the top to -145 at the bottom.
    let level = |dbm: f32| 7.0 + (30.0 - dbm) * 0.206;
    pen.line(&[(13.0, 5.0), (13.0, 44.0)], 0.15, FAINT);
    for mark in [0.0f32, -50.0, -100.0] {
        pen.line(&[(12.0, level(mark)), (14.0, level(mark))], 0.15, FAINT);
        pen.text(11.0, level(mark), Align2::RIGHT_CENTER, &format!("{mark:.0} dBm"), 1.2, DIM, 1.0);
    }
    let points = [(20.0f32, 17.0f32), (34.0, 19.0), (62.0, -66.0), (76.0, -64.0)];
    let reached = usize::from(pen.stage).min(3);
    for index in 0..=reached {
        let (x, dbm) = points[index];
        if index > 0 {
            let (before_x, before) = points[index - 1];
            let share = if index == usize::from(pen.stage) { pen.shown(pen.stage) } else { 1.0 };
            let color = if dbm < before { theme::RED } else { theme::GREEN };
            pen.line(
                &[(before_x, level(before)), (before_x + (x - before_x) * share, level(before + (dbm - before) * share))],
                0.4,
                color,
            );
        }
        pen.disc(x, level(dbm), 0.9, Color32::WHITE);
    }
    let label = |stage: u8, x: f32, dbm: f32, title: &str, words: &str, color: Color32| {
        let shown = pen.shown(stage);
        pen.bold(x, level(dbm) - 4.6, Align2::LEFT_CENTER, title, 1.7, color, shown);
        pen.text(x, level(dbm) - 2.2, Align2::LEFT_CENTER, words, 1.3, DIM, shown);
    };
    label(0, 16.0, 17.0, "17 dBm", "what is sent", Color32::WHITE);
    label(1, 30.0, 31.0, "+ 2 dBi", "its antenna", theme::GREEN);
    pen.bold(50.0, level(-22.0), Align2::LEFT_CENTER, "− 85 dB", 1.9, theme::RED, pen.shown(2));
    pen.text(50.0, level(-22.0) + 2.6, Align2::LEFT_CENTER, "1 km of air", 1.3, DIM, pen.shown(2));
    label(3, 78.0, -52.0, "− 64 dBm", "what arrives", Color32::WHITE);
    let floor = pen.shown(4);
    if floor > 0.0 {
        pen.dashes((16.0, level(-136.0)), (92.0, level(-136.0)), 0.2, theme::with_alpha(theme::GREEN, floor));
        pen.text(16.0, level(-136.0) + 2.2, Align2::LEFT_CENTER, "the weakest the receiver still hears: − 136 dBm", 1.4, theme::GREEN, floor);
        pen.arrow((84.0, level(-66.0)), (84.0, level(-134.0)), 0.25, theme::with_alpha(theme::GOLD, floor));
        pen.arrow((84.0, level(-134.0)), (84.0, level(-66.0)), 0.25, theme::with_alpha(theme::GOLD, floor));
        pen.bold(86.0, level(-100.0), Align2::LEFT_CENTER, "72 dB", 1.9, theme::GOLD, floor);
        pen.text(86.0, level(-100.0) + 2.6, Align2::LEFT_CENTER, "to spare", 1.3, DIM, floor);
    }
}

/// An antenna matched by hand on the Smith chart: normalise, plot, climb the circle of its
/// resistance to the circle through the middle, swing along that into the middle, and read
/// the two parts off.
fn smith_hand(pen: &Pen) {
    use crate::rf::{self, cx};
    let (mid_x, mid_y, radius) = (68.0, 25.0, 20.5);
    let place = |z: rf::Cx| {
        let gamma = rf::reflection(z, 1.0);
        (mid_x + radius * gamma.re as f32, mid_y - radius * gamma.im as f32)
    };
    let blue = theme::CHANNELS[1];
    let pink = theme::CHANNELS[2];
    pen.disc(mid_x, mid_y, radius, theme::PANEL);
    pen.ring(mid_x, mid_y, radius, 0.22, FAINT);
    pen.line(&[(mid_x - radius, mid_y), (mid_x + radius, mid_y)], 0.16, FAINT);
    let grid = Color32::from_rgb(44, 44, 50);
    for r in [0.3f32, 2.0] {
        pen.ring(mid_x + radius * r / (1.0 + r), mid_y, radius / (1.0 + r), 0.1, grid);
    }
    for x in [1.0f64, -1.0] {
        let arc: Vec<(f32, f32)> = (0..=40).map(|step| step as f64 / 40.0).map(|part| place(cx(part * part / (1.0 - part + 1e-9), x))).collect();
        pen.line(&arc, 0.1, grid);
    }
    pen.disc(mid_x, mid_y, 0.5, theme::GOLD);
    // The circle of the antenna's resistance, 0.8.
    let circle = pen.shown(1);
    if circle > 0.0 {
        pen.ring(mid_x + radius * 0.8 / 1.8, mid_y, radius / 1.8, 0.22, theme::with_alpha(blue, 0.75 * circle));
        let (x, y) = place(cx(0.8, 4.0));
        pen.text(x + 1.0, y - 1.6, Align2::LEFT_CENTER, "the circle 0.8", 1.3, blue, circle * (1.0 - pen.shown(4)));
    }
    // The circle through the middle: where a part to ground can take over.
    let through = pen.shown(2);
    if through > 0.0 {
        pen.ring(mid_x - 0.5 * radius, mid_y, 0.5 * radius, 0.22, theme::with_alpha(pink, 0.75 * through));
        pen.text(mid_x - radius + 1.0, mid_y - 0.62 * radius, Align2::LEFT_CENTER, "the circle through\nthe middle", 1.3, pink, through * (1.0 - pen.shown(4)));
    }
    // The climb along the first circle, and the swing along the second.
    let climbed = pen.shown(2);
    let swung = pen.shown(4);
    let climb: Vec<(f32, f32)> = (0..=30).map(|step| step as f64 / 30.0).map(|part| place(cx(0.8, -0.63 + 1.03 * part * f64::from(climbed)))).collect();
    let swing: Vec<(f32, f32)> = (0..=30)
        .map(|step| step as f64 / 30.0)
        .map(|part| place(cx(1.0, -0.5 + 0.5 * part * f64::from(swung)).recip()))
        .collect();
    let mut dot = place(cx(0.8, -0.63));
    if climbed > 0.0 {
        pen.line(&climb, 0.5, blue);
        dot = climb[climb.len() - 1];
    }
    if swung > 0.0 {
        pen.line(&swing, 0.5, pink);
        dot = swing[swing.len() - 1];
    }
    if pen.stage >= 1 {
        let start = place(cx(0.8, -0.63));
        pen.disc(start.0, start.1, 0.9, theme::with_alpha(Color32::WHITE, circle));
        pen.ring(dot.0, dot.1, 1.5, 0.35, theme::with_alpha(theme::GOLD, circle));
        pen.text(start.0 + 2.2, start.1 + 1.6, Align2::LEFT_CENTER, "0.8 − j0.63", 1.3, Color32::WHITE, only(pen, 1));
    }
    if pen.stage >= 5 {
        pen.glow(mid_x, mid_y, 6.0, theme::GOLD, 0.5 * pen.shown(5));
    }
    // The sums, on the left, a stage at a time.
    let says = |stage: u8, title: &str, lines: [&str; 3]| {
        let shown = only(pen, stage);
        if shown <= 0.0 {
            return;
        }
        pen.bold(4.0, 8.0, Align2::LEFT_CENTER, title, 1.9, Color32::WHITE, shown);
        for (row, line) in lines.iter().enumerate() {
            if line.is_empty() {
                continue;
            }
            let come = theme::ease_out((pen.since - 0.9 * row as f32 - 0.4) / 0.8);
            let last = row == 2 || lines[row + 1].is_empty();
            pen.formula(line, 4.0, 16.0 + 8.0 * row as f32, 2.5, if last { theme::GOLD } else { INK }, come);
        }
    };
    says(0, "1. Normalise", ["z = {28 − j22 Ω|35 Ω}", "z = 0.8 − j0.63", ""]);
    says(1, "2. Plot it", ["on the circle 0.8", "down at −0.63", ""]);
    says(2, "3. A coil in series", ["stays on its circle", "and climbs", ""]);
    says(3, "4. Read the coil off", ["0.4 − (−0.63) = 1.03", "1.03 × 35 Ω = 36 Ω", "L = {36|2π f} = 2.34 nH"]);
    says(4, "5. A capacitor to ground", ["follows the second circle", "into the middle", ""]);
    says(5, "6. Read the capacitor off", ["0.5 along the circle", "{0.5|35 Ω} = 14.3 mS", "C = {14.3 mS|2π f} = 0.93 pF"]);
}

/// An antenna: what it is made of and how large, the current on it, where it sends, and
/// the numbers a designer needs.
fn aerial_shown(pen: &Pen, aerial: Aerial) {
    let wire = INK;
    let current = pen.shown(1);
    let beat = 0.6 + 0.4 * (pen.clock * 5.0).sin();
    // Where it sends: how strong in each direction, from 0 to 1, for an angle in the
    // picture. The pattern is drawn on the right, and waves leave it in that shape.
    let (px, py, reach) = (74.0f32, 24.0f32, 13.5f32);
    let strength = |angle: f32| -> f32 {
        match aerial {
            // A dipole lying across the picture sends up and down the picture.
            Aerial::Dipole => angle.sin().abs(),
            // A whip standing up sends along the ground, and nothing upward or downward.
            Aerial::Whip => {
                if angle.sin() < 0.0 {
                    0.0
                } else {
                    angle.cos().abs().powf(0.8)
                }
            }
            // A Yagi sends one way.
            Aerial::Yagi => (0.5 * (1.0 + angle.cos())).powf(2.2).max(0.16 * angle.cos().abs()),
            // A small antenna on a board sends nearly all round, less along the board.
            Aerial::Pcb => 0.72 + 0.28 * angle.sin().abs(),
        }
    };
    let outline = |scale: f32| -> Vec<(f32, f32)> {
        (0..=96)
            .map(|step| TAU * step as f32 / 96.0)
            .map(|angle| (px + scale * reach * strength(angle) * angle.cos(), py - scale * reach * strength(angle) * angle.sin()))
            .collect()
    };
    match aerial {
        Aerial::Dipole => {
            pen.line(&[(10.0, 22.0), (27.2, 22.0)], 0.55, wire);
            pen.line(&[(28.8, 22.0), (46.0, 22.0)], 0.55, wire);
            pen.line(&[(27.2, 22.0), (27.2, 38.0)], 0.25, DIM);
            pen.line(&[(28.8, 22.0), (28.8, 38.0)], 0.25, DIM);
            pen.text(28.0, 40.2, Align2::CENTER_CENTER, "to the radio", 1.3, DIM, pen.shown(0));
            pen.line(&[(10.0, 14.0), (46.0, 14.0)], 0.14, FAINT);
            pen.line(&[(10.0, 13.0), (10.0, 15.0)], 0.14, FAINT);
            pen.line(&[(46.0, 13.0), (46.0, 15.0)], 0.14, FAINT);
            pen.bold(28.0, 11.4, Align2::CENTER_CENTER, "half a wavelength", 1.7, Color32::WHITE, pen.shown(0));
            if current > 0.0 {
                // Most current in the middle, none at the ends.
                let hump: Vec<(f32, f32)> = (0..=36).map(|step| step as f32 / 36.0).map(|part| (10.0 + 36.0 * part, 22.0 - 5.5 * beat * (std::f32::consts::PI * part).sin())).collect();
                pen.line(&hump, 0.35, theme::with_alpha(theme::GOLD, current));
                pen.text(28.0, 27.0, Align2::CENTER_CENTER, "the current: most in the middle", 1.3, theme::GOLD, only(pen, 1));
            }
        }
        Aerial::Whip => {
            pen.line(&[(28.0, 31.0), (28.0, 11.0)], 0.55, wire);
            pen.line(&[(12.0, 31.0), (44.0, 31.0)], 0.5, theme::mix(DIM, theme::GOLD, current));
            pen.dashes((28.0, 31.0), (28.0, 44.0), 0.2, FAINT);
            pen.text(30.0, 41.0, Align2::LEFT_CENTER, "its mirror image", 1.3, FAINT, pen.shown(0));
            pen.line(&[(24.0, 11.0), (24.0, 31.0)], 0.14, FAINT);
            pen.bold(22.5, 21.0, Align2::RIGHT_CENTER, "a quarter\nwave", 1.6, Color32::WHITE, pen.shown(0));
            pen.bold(28.0, 34.4, Align2::CENTER_CENTER, "the ground plane: half of the antenna", 1.5, theme::GOLD, only(pen, 1));
            if current > 0.0 {
                let hump: Vec<(f32, f32)> = (0..=24).map(|step| step as f32 / 24.0).map(|part| (28.0 + 4.5 * beat * (0.5 * std::f32::consts::PI * part).cos(), 31.0 - 20.0 * part)).collect();
                pen.line(&hump, 0.35, theme::with_alpha(theme::GOLD, current));
            }
        }
        Aerial::Yagi => {
            pen.line(&[(13.0, 24.0), (43.0, 24.0)], 0.3, FAINT);
            for (x, half, name, role) in [(16.0f32, 9.6f32, "reflector", "throws forward"), (27.0, 9.0, "driven", "has the cable"), (38.0, 8.3, "director", "pulls onward")] {
                pen.line(&[(x, 24.0 - half), (x, 24.0 + half)], 0.55, if name == "driven" { theme::GOLD } else { wire });
                pen.bold(x, 37.2, Align2::CENTER_CENTER, name, 1.4, Color32::WHITE, pen.shown(0));
                pen.text(x, 39.8, Align2::CENTER_CENTER, role, 1.2, DIM, pen.shown(1));
            }
            pen.disc(27.0, 24.0, 0.9, theme::GOLD);
            pen.arrow((41.0, 11.0), (48.0, 11.0), 0.3, theme::with_alpha(theme::GOLD, pen.shown(0)));
            pen.text(40.0, 11.0, Align2::RIGHT_CENTER, "it sends this way", 1.3, theme::GOLD, pen.shown(0));
        }
        Aerial::Pcb => {
            pen.block(9.0, 10.0, 38.0, 30.0, 1.0, Color32::from_rgb(22, 78, 58));
            pen.block(9.0, 19.0, 38.0, 21.0, 1.0, Color32::from_rgb(150, 104, 46));
            pen.line(&[(30.0, 19.0), (30.0, 13.0), (44.0, 13.0)], 0.8, Color32::from_rgb(214, 148, 72));
            pen.line(&[(33.5, 19.0), (33.5, 13.0)], 0.8, Color32::from_rgb(214, 148, 72));
            pen.block(14.0, 25.0, 8.0, 8.0, 0.5, Color32::from_rgb(38, 38, 42));
            pen.text(18.0, 29.0, Align2::CENTER_CENTER, "radio", 1.2, DIM, 1.0);
            pen.line(&[(22.0, 27.0), (33.5, 27.0), (33.5, 19.0)], 0.3, Color32::from_rgb(214, 148, 72));
            for x in [25.0f32, 28.0, 31.0] {
                pen.block(x - 0.9, 26.2, 1.8, 1.6, 0.2, Color32::from_rgb(190, 190, 198));
            }
            pen.text(28.0, 23.6, Align2::CENTER_CENTER, "three pads", 1.2, Color32::WHITE, pen.shown(0));
            pen.text(37.0, 11.0, Align2::CENTER_CENTER, "the antenna", 1.2, Color32::WHITE, pen.shown(0));
            pen.text(28.0, 36.5, Align2::CENTER_CENTER, "ground copper: the other half", 1.3, Color32::from_rgb(255, 232, 150), pen.shown(1));
            if current > 0.0 {
                pen.painter.extend(Shape::dashed_line(
                    &[pen.at(24.0, 10.6), pen.at(46.4, 10.6), pen.at(46.4, 18.4), pen.at(24.0, 18.4), pen.at(24.0, 10.6)],
                    Stroke::new(0.18 * pen.unit, theme::with_alpha(theme::RED, current)),
                    0.8 * pen.unit,
                    0.8 * pen.unit,
                ));
            }
        }
    }
    // Where it sends, and waves leaving in that shape.
    let pattern = pen.shown(2);
    if pattern > 0.0 {
        pen.ring(px, py, reach, 0.1, theme::with_alpha(FAINT, pattern));
        pen.line(&[(px - reach, py), (px + reach, py)], 0.08, theme::with_alpha(FAINT, pattern));
        pen.line(&[(px, py - reach), (px, py + reach)], 0.08, theme::with_alpha(FAINT, pattern));
        for wave in 0..3 {
            let part = (pen.clock * 0.33 + wave as f32 / 3.0).fract();
            pen.line(&outline(0.25 + 1.2 * part), 0.2, theme::with_alpha(theme::GOLD, 0.7 * (1.0 - part) * pattern));
        }
        pen.line(&outline(1.0), 0.4, theme::with_alpha(theme::CHANNELS[1], pattern));
        pen.disc(px, py, 0.7, Color32::WHITE);
        let words = match aerial {
            Aerial::Dipole => "seen from above: sideways, not off its ends",
            Aerial::Whip => "seen from the side: all round the horizon",
            Aerial::Yagi => "seen from above: one way",
            Aerial::Pcb => "nearly all round, weakly",
        };
        pen.text(px, py + reach + 2.6, Align2::CENTER_CENTER, words, 1.3, theme::CHANNELS[1], pattern);
    }
    let numbers = only(pen, 3);
    let (ohms, gain) = match aerial {
        Aerial::Dipole => ("73 Ω", "2.15 dBi"),
        Aerial::Whip => ("36 Ω", "up to 5 dBi"),
        Aerial::Yagi => ("about 25 Ω", "about 7 dBi"),
        Aerial::Pcb => ("about 50 Ω", "about 2 dBi"),
    };
    pen.bold(50.0, 45.4, Align2::CENTER_CENTER, &format!("looks like {ohms} to the radio   ·   gain {gain}"), 1.9, theme::GOLD, numbers);
}

/// A message put on a carrier.
fn modulated(pen: &Pen, scheme: Scheme) {
    let (left, right) = (20.0f32, 92.0f32);
    let gold = theme::CHANNELS[0];
    let blue = theme::CHANNELS[1];
    if scheme == Scheme::Chirp {
        // Time across, frequency up: a chirp is a line that climbs, again and again.
        pen.line(&[(left, 8.0), (left, 38.0), (right, 38.0)], 0.2, FAINT);
        pen.text(right, 40.4, Align2::RIGHT_CENTER, "time", 1.3, DIM, 1.0);
        pen.text(left - 1.5, 8.0, Align2::RIGHT_CENTER, "top of\nthe band", 1.2, DIM, 1.0);
        pen.text(left - 1.5, 38.0, Align2::RIGHT_CENTER, "bottom", 1.2, DIM, 1.0);
        let slow = pen.shown(2);
        let long = 12.0 * (1.0 + slow);
        let count = ((right - left) / long) as usize;
        // Where each chirp starts is the number it stands for.
        let starts = [0.0f32, 0.62, 0.25, 0.8, 0.4, 0.1];
        let shifted = pen.shown(1);
        for index in 0..count {
            let x0 = left + long * index as f32;
            let start = starts[index % starts.len()] * shifted;
            let wrap = x0 + long * (1.0 - start);
            let color = if index % 2 == 0 { gold } else { blue };
            pen.line(&[(x0, 38.0 - 30.0 * start), (wrap, 8.0)], 0.4, color);
            if start > 0.0 {
                pen.line(&[(wrap, 38.0), (x0 + long, 38.0 - 30.0 * start)], 0.4, color);
                pen.disc(x0, 38.0 - 30.0 * start, 0.7, Color32::WHITE);
            }
            pen.line(&[(x0, 8.0), (x0, 38.0)], 0.08, FAINT);
        }
        // The beam that reads it.
        let beam = left + (pen.clock * 9.0).rem_euclid(right - left);
        pen.line(&[(beam, 8.0), (beam, 38.0)], 0.12, theme::with_alpha(Color32::WHITE, 0.5));
        let says = |stage: u8, words: &str| pen.bold(56.0, 45.0, Align2::CENTER_CENTER, words, 1.9, Color32::WHITE, only(pen, stage));
        says(0, "a chirp: a tone that sweeps from the bottom of the band to the top");
        says(1, "where a chirp starts is the number it carries");
        says(2, "longer chirps: slower, and heard when far weaker than the noise");
        says(3, "longer chirps: slower, and heard when far weaker than the noise");
        return;
    }
    let digital = matches!(scheme, Scheme::Ask | Scheme::Fsk | Scheme::Psk);
    let bits = [1.0f32, 0.0, 1.0, 1.0, 0.0, 1.0];
    let scroll = pen.clock * 5.0;
    // The message at a place along the picture: a slow wave, or ones and zeros.
    let message = |x: f32| -> f32 {
        if digital {
            let slot = ((x - left) / 12.0).floor() as usize;
            2.0 * bits[slot % bits.len()] - 1.0
        } else {
            (TAU * (x - left - scroll) / 30.0).sin()
        }
    };
    let trace = |y: f32, value: &dyn Fn(f32) -> f32, color: Color32| {
        let points: Vec<(f32, f32)> = (0..=576).map(|step| left + 0.125 * step as f32).map(|x| (x, y - value(x))).collect();
        pen.line(&points, 0.28, color);
    };
    let spectrum = pen.stage >= 3;
    let rows = if spectrum { [-20.0, -20.0, 13.0] } else { [10.0, 23.0, 37.0] };
    if !spectrum {
        let shown = pen.shown(0);
        trace(rows[0], &|x| 3.6 * message(x), theme::with_alpha(Color32::WHITE, shown));
        pen.bold(left - 2.0, rows[0], Align2::RIGHT_CENTER, "the message", 1.5, Color32::WHITE, shown);
        if digital {
            for (slot, bit) in bits.iter().enumerate() {
                pen.text(left + 12.0 * slot as f32 + 6.0, rows[0] - 5.6, Align2::CENTER_CENTER, if *bit > 0.5 { "1" } else { "0" }, 1.5, DIM, shown);
            }
        }
        let carrier = pen.shown(1);
        if carrier > 0.0 {
            trace(rows[1], &|x| 3.2 * (TAU * (x - left) / 2.6).sin(), theme::with_alpha(DIM, carrier));
            pen.bold(left - 2.0, rows[1], Align2::RIGHT_CENTER, "the carrier", 1.5, DIM, carrier);
        }
    }
    let result = pen.shown(2);
    if result > 0.0 {
        let y = rows[2];
        let color = theme::with_alpha(gold, result);
        let name = match scheme {
            Scheme::Am => "AM",
            Scheme::Fm => "FM",
            Scheme::Ask => "ASK",
            Scheme::Fsk => "FSK",
            Scheme::Psk => "PSK",
            Scheme::Chirp => "",
        };
        pen.bold(left - 2.0, y, Align2::RIGHT_CENTER, name, 1.9, gold, result);
        match scheme {
            Scheme::Am => {
                trace(y, &|x| 2.6 * (1.0 + 0.7 * message(x)) * (TAU * (x - left) / 2.6).sin(), color);
                // The outline is the message.
                trace(y, &|x| 2.6 * (1.0 + 0.7 * message(x)), theme::with_alpha(Color32::WHITE, 0.55 * result));
            }
            Scheme::Fm | Scheme::Fsk => {
                // The phase runs faster where the message is high.
                let mut phase = 0.0f32;
                let points: Vec<(f32, f32)> = (0..=576)
                    .map(|step| left + 0.125 * step as f32)
                    .map(|x| {
                        phase += 0.125 * TAU / 2.6 * (1.0 + 0.55 * message(x));
                        (x, y - 3.4 * phase.sin())
                    })
                    .collect();
                pen.line(&points, 0.28, color);
            }
            Scheme::Ask => trace(y, &|x| 3.4 * (0.5 + 0.5 * message(x)) * (TAU * (x - left) / 2.6).sin(), color),
            Scheme::Psk => trace(y, &|x| 3.4 * message(x) * (TAU * (x - left) / 2.6).sin(), color),
            Scheme::Chirp => {}
        }
    }
    if spectrum {
        // Seen by frequency: the carrier, and what the message puts beside it.
        let shown = pen.shown(3);
        let base = 41.0;
        pen.line(&[(26.0, base), (86.0, base)], 0.2, FAINT);
        pen.text(86.0, base + 2.2, Align2::RIGHT_CENTER, "frequency", 1.3, DIM, shown);
        let bars: &[(f32, f32)] = match scheme {
            Scheme::Am => &[(-9.0, 6.0), (0.0, 15.0), (9.0, 6.0)],
            _ => &[(-21.0, 3.0), (-14.0, 7.0), (-7.0, 11.0), (0.0, 8.0), (7.0, 11.0), (14.0, 7.0), (21.0, 3.0)],
        };
        for (offset, high) in bars {
            let color = if *offset == 0.0 { gold } else { blue };
            pen.block(56.0 + offset - 1.2, base - high * shown, 2.4, high * shown, 0.3, color);
        }
        let reach = bars[bars.len() - 1].0;
        pen.line(&[(56.0 - reach, base + 4.0), (56.0 + reach, base + 4.0)], 0.2, theme::with_alpha(Color32::WHITE, shown));
        pen.bold(56.0, base + 6.6, Align2::CENTER_CENTER, "the room it takes", 1.5, Color32::WHITE, shown);
        pen.text(56.0, base - 17.5, Align2::CENTER_CENTER, "the carrier", 1.3, gold, shown);
        pen.text(56.0 + reach + 2.0, base - 6.0, Align2::LEFT_CENTER, "sidebands", 1.3, blue, shown);
    }
}

/// Reading an oscilloscope, square by square.
fn scope_read(pen: &Pen) {
    // Eight squares across and six up, each nine units by five; a wave four squares tall
    // and five squares long.
    let (left, top, square_x, square_y) = (14.0f32, 5.0f32, 9.0f32, 5.0f32);
    let (right, bottom, mid) = (left + 8.0 * square_x, top + 6.0 * square_y, top + 3.0 * square_y);
    let yellow = theme::CHANNELS[0];
    let blue = theme::CHANNELS[1];
    pen.block(left, top, right - left, bottom - top, 0.8, Color32::from_rgb(13, 13, 15));
    for column in 0..=8 {
        let x = left + square_x * column as f32;
        pen.line(&[(x, top), (x, bottom)], 0.08, FAINT);
    }
    for row in 0..=6 {
        let y = top + square_y * row as f32;
        pen.line(&[(left, y), (right, y)], if row == 3 { 0.16 } else { 0.08 }, FAINT);
    }
    let wave = |x: f32, late: f32, size: f32| mid - size * 2.0 * square_y * (TAU * (x - left - late) / (5.0 * square_x)).sin();
    let trace = |late: f32, size: f32, color: Color32| {
        let points: Vec<(f32, f32)> = (0..=288).map(|step| left + 0.25 * step as f32).map(|x| (x, wave(x, late, size))).collect();
        pen.line(&points, 0.4, color);
    };
    trace(0.0, 1.0, yellow);
    pen.text(left, bottom + 2.0, Align2::LEFT_CENTER, "1 V a square", 1.3, DIM, 1.0);
    pen.text(right, bottom + 2.0, Align2::RIGHT_CENTER, "200 µs a square", 1.3, DIM, 1.0);
    let says = |stage: u8, words: &str| pen.bold(50.0, 44.4, Align2::CENTER_CENTER, words, 1.9, Color32::WHITE, only(pen, stage));
    // Up and down: four squares.
    let tall = only(pen, 0);
    if tall > 0.0 {
        let x = left + 1.25 * square_x;
        pen.line(&[(left - 2.5, mid - 2.0 * square_y), (left - 2.5, mid + 2.0 * square_y)], 0.3, theme::with_alpha(theme::GOLD, tall));
        for tick in 0..=4 {
            let y = mid - 2.0 * square_y + square_y * tick as f32;
            pen.line(&[(left - 3.4, y), (left - 1.6, y)], 0.25, theme::with_alpha(theme::GOLD, tall));
        }
        pen.dashes((left, mid - 2.0 * square_y), (x, mid - 2.0 * square_y), 0.12, theme::with_alpha(theme::GOLD, 0.6 * tall));
        pen.bold(left - 4.4, mid, Align2::RIGHT_CENTER, "4", 2.4, theme::GOLD, tall);
    }
    says(0, "up and down: 4 squares × 1 V = 4 V, from lowest to highest");
    // Across: five squares for one wave.
    let long = only(pen, 1);
    if long > 0.0 {
        let (from, to) = (left + 1.25 * square_x, left + 6.25 * square_x);
        for x in [from, to] {
            pen.dashes((x, mid - 2.0 * square_y), (x, bottom + 0.6), 0.12, theme::with_alpha(blue, 0.7 * long));
        }
        pen.line(&[(from, bottom - 1.2), (from + (to - from) * long, bottom - 1.2)], 0.3, theme::with_alpha(blue, long));
        pen.bold(0.5 * (from + to), bottom - 3.4, Align2::CENTER_CENTER, "5 squares", 1.7, blue, long);
    }
    says(1, "across: one wave is 5 squares × 200 µs = 1 ms");
    // The trigger: where every sweep begins.
    let trigger = only(pen, 2);
    if trigger > 0.0 {
        pen.dashes((left, mid), (right, mid), 0.14, theme::with_alpha(theme::GREEN, trigger));
        pen.painter.add(Shape::convex_polygon(
            vec![pen.at(left - 3.0, mid - 1.4), pen.at(left - 3.0, mid + 1.4), pen.at(left - 0.6, mid)],
            theme::with_alpha(theme::GREEN, trigger),
            Stroke::NONE,
        ));
        pen.text(left - 3.6, mid, Align2::RIGHT_CENTER, "trigger\nlevel", 1.3, theme::GREEN, trigger);
        let beat = (pen.clock * 1.1).fract();
        pen.ring(left, mid, 0.8 + 2.4 * beat, 0.2, theme::with_alpha(theme::GREEN, (1.0 - beat) * trigger));
        pen.disc(left, mid, 0.8, theme::with_alpha(theme::GREEN, trigger));
    }
    says(2, "the trigger: every sweep starts where the wave rises through this level");
    // A second channel, later than the first.
    let second = only(pen, 3);
    if second > 0.0 {
        let late = 5.0 * square_x / 8.0;
        trace(late, 0.707, theme::with_alpha(blue, second));
        let (first, then) = (left + 5.0 * square_x, left + 5.0 * square_x + late);
        for x in [first, then] {
            pen.line(&[(x, mid - 1.6), (x, mid + 1.6)], 0.25, Color32::WHITE);
        }
        pen.line(&[(first, mid + 3.0), (then, mid + 3.0)], 0.3, Color32::WHITE);
        pen.bold(0.5 * (first + then), mid + 5.4, Align2::CENTER_CENTER, "125 µs", 1.6, Color32::WHITE, second);
    }
    says(3, "two channels: the blue wave crosses the middle 125 µs later");
    // Peak, and the level that counts for power.
    let levels = only(pen, 4);
    if levels > 0.0 {
        for (volts, name, color) in [(2.0f32, "peak: 2 V", theme::GOLD), (1.414, "RMS: 1.41 V", theme::GREEN)] {
            let y = mid - volts * square_y;
            pen.dashes((left, y), (right, y), 0.14, theme::with_alpha(color, levels));
            pen.bold(right + 1.5, y, Align2::LEFT_CENTER, name, 1.5, color, levels);
        }
        pen.bold(right + 1.5, mid, Align2::LEFT_CENTER, "0 V", 1.5, DIM, levels);
    }
    says(4, "peak to peak 4 V   ·   peak 2 V   ·   RMS 0.707 × 2 V = 1.41 V");
}

/// AC made into DC: one diode, a bridge of four, and a capacitor after them.
fn rectify(pen: &Pen) {
    let (left, right, long) = (34.0f32, 92.0f32, 14.5f32);
    let xs: Vec<f32> = (0..=232).map(|step| left + 0.25 * step as f32).collect();
    let sine = |x: f32| (TAU * (x - left - pen.clock * 4.0) / long).sin();
    // What goes in.
    let input: Vec<(f32, f32)> = xs.iter().map(|&x| (x, 11.0 - 4.0 * sine(x))).collect();
    pen.line(&[(left, 11.0), (right, 11.0)], 0.1, FAINT);
    pen.line(&input, 0.3, DIM);
    pen.bold(left - 3.0, 11.0, Align2::RIGHT_CENTER, "AC in", 1.8, DIM, pen.shown(0));
    pen.text(left - 3.0, 14.0, Align2::RIGHT_CENTER, "up and down,\n60 times a second", 1.25, FAINT, pen.shown(0));
    if pen.stage == 0 {
        return;
    }
    // What comes out.
    let base = 34.0;
    let bridge = pen.shown(2);
    let out = |x: f32| {
        let value = sine(x);
        if value >= 0.0 {
            value
        } else {
            -value * bridge
        }
    };
    pen.line(&[(left, base), (right, base)], 0.1, FAINT);
    let smooth = pen.shown(3);
    let bumps: Vec<(f32, f32)> = xs.iter().map(|&x| (x, base - 9.0 * out(x))).collect();
    pen.line(&bumps, 0.35, theme::with_alpha(theme::GOLD, 1.0 - 0.6 * smooth));
    if smooth > 0.0 {
        // The capacitor holds the voltage up between two peaks, sagging a little.
        let phase = |x: f32| ((x - left - pen.clock * 4.0) / (0.5 * long) - 0.5).rem_euclid(1.0);
        let held: Vec<(f32, f32)> = xs.iter().map(|&x| (x, base - 9.0 * (1.0 - 0.16 * phase(x)).max(out(x)))).collect();
        pen.line(&held, 0.45, theme::with_alpha(Color32::WHITE, smooth));
        pen.bold(right, base - 12.4, Align2::RIGHT_CENTER, "the ripple that is left", 1.4, Color32::WHITE, smooth);
    }
    let (title, words) = match pen.stage {
        1 => ("one diode", "only the upper halves\nget through"),
        2 => ("a bridge of four", "the lower halves are\nturned over as well"),
        _ => ("and a capacitor", "it fills at each peak and\nholds on in between"),
    };
    let shown = pen.shown(pen.stage);
    pen.bold(left - 3.0, base - 6.0, Align2::RIGHT_CENTER, title, 1.8, theme::GOLD, shown);
    pen.text(left - 3.0, base - 1.4, Align2::RIGHT_CENTER, words, 1.25, DIM, shown);
    pen.bold(left - 3.0, base + 5.0, Align2::RIGHT_CENTER, "DC out", 1.8, theme::GOLD, 1.0);
}

// ---------------------------------------------------------------------------------------
// Boards and chips: programs, pins, and how a program gets into a chip
// ---------------------------------------------------------------------------------------

const BOARD_BLUE: Color32 = Color32::from_rgb(22, 60, 108);
const CHIP_BLACK: Color32 = Color32::from_rgb(30, 30, 34);
const LEG: Color32 = Color32::from_rgb(190, 190, 198);
const SEAT_RED: Color32 = Color32::from_rgb(150, 34, 40);
const SOCKET_GREEN: Color32 = Color32::from_rgb(0, 138, 116);

/// A line of a program, in the letters of a program. Drawn small, it is only a bar: nobody
/// could read it.
fn code(pen: &Pen, x: f32, y: f32, words: &str, size: f32, color: Color32, shown: f32) {
    if shown <= 0.0 || words.trim().is_empty() {
        return;
    }
    if pen.small {
        let indent = (words.len() - words.trim_start().len()) as f32;
        pen.block(x + 0.9 * indent, y - 0.45, 0.62 * words.trim().len() as f32, 0.9, 0.3, theme::with_alpha(color, 0.45 * shown));
        return;
    }
    pen.painter.text(
        pen.at(x, y),
        Align2::LEFT_CENTER,
        words,
        theme::mono(size * pen.unit),
        theme::with_alpha(color, shown),
    );
}

/// A resistor as a zigzag between two points on one level.
fn zigzag(pen: &Pen, from: f32, to: f32, y: f32, color: Color32) {
    let steps = 6;
    let mut points = vec![(from, y)];
    for step in 0..steps {
        let x = from + (to - from) * (step as f32 + 0.5) / steps as f32;
        points.push((x, y + if step % 2 == 0 { -1.1 } else { 1.1 }));
    }
    points.push((to, y));
    pen.line(&points, 0.3, color);
}

/// A square wave from `left` to `right` that moves to the left: high for `duty` of each
/// `period`, having gone `gone` units along.
fn square(pen: &Pen, left: f32, right: f32, high: f32, low: f32, period: f32, duty: f32, gone: f32, width: f32, color: Color32) {
    let steps = ((right - left) / 0.2).max(1.0) as usize;
    let mut points: Vec<(f32, f32)> = Vec::new();
    let mut level = low;
    for step in 0..=steps {
        let x = left + (right - left) * step as f32 / steps as f32;
        let now = if (x - left + gone).rem_euclid(period) < duty * period { high } else { low };
        if step == 0 {
            points.push((x, now));
        } else if now != level {
            points.push((x, level));
            points.push((x, now));
        }
        level = now;
    }
    points.push((right, level));
    pen.line(&points, width, color);
}

/// A light: dark, or lit and glowing.
fn lamp(pen: &Pen, x: f32, y: f32, radius: f32, color: Color32, lit: f32) {
    if lit > 0.02 {
        pen.glow(x, y, radius * 3.4, color, 0.75 * lit);
    }
    pen.disc(x, y, radius, theme::mix(theme::mix(theme::PANEL_RAISED, color, 0.25), color, lit.min(1.0)));
}

/// The three bars of a ground, hanging from a point.
fn earth(pen: &Pen, x: f32, y: f32, color: Color32) {
    for (drop, half) in [(0.0f32, 1.5f32), (0.8, 1.0), (1.6, 0.5)] {
        pen.line(&[(x - half, y + drop), (x + half, y + drop)], 0.3, color);
    }
}

/// A sketch at work: `setup` once, `loop` for ever, and the light that the loop blinks.
fn program(pen: &Pen) {
    const LINES: [&str; 10] = [
        "void setup() {",
        "  pinMode(13, OUTPUT);",
        "}",
        "",
        "void loop() {",
        "  digitalWrite(13, HIGH);",
        "  delay(1000);",
        "  digitalWrite(13, LOW);",
        "  delay(1000);",
        "}",
    ];
    pen.block(4.0, 4.0, 45.0, 42.0, 1.2, Color32::from_rgb(20, 20, 23));
    // Where the program is: on the one line of setup, or going round the four of the loop.
    let turn = pen.clock.rem_euclid(4.8) / 1.2;
    let at_line = match pen.stage {
        0 => None,
        1 => Some(1),
        _ => Some(5 + (turn as usize).min(3)),
    };
    let lit = pen.stage >= 2 && turn < 2.0;
    for (index, words) in LINES.iter().enumerate() {
        let y = 8.2 + 3.85 * index as f32;
        let here = at_line == Some(index);
        if here && !pen.small {
            pen.block(5.0, y - 1.75, 43.0, 3.5, 0.5, theme::with_alpha(theme::GOLD, 0.15));
            pen.block(5.0, y - 1.75, 0.5, 3.5, 0.2, theme::GOLD);
        }
        let ink = if here {
            Color32::WHITE
        } else if (index < 3) == (pen.stage <= 1) {
            INK
        } else {
            DIM
        };
        code(pen, 7.5, y, words, 1.6, ink, pen.shown(0));
    }
    pen.text(46.5, 12.0, Align2::RIGHT_CENTER, "once", 1.3, theme::GOLD, pen.shown(1));
    pen.text(46.5, 27.4, Align2::RIGHT_CENTER, "again and\nagain", 1.3, theme::GOLD, pen.shown(2));
    // The board, its pin 13, and the light on it.
    pen.block(56.0, 13.0, 15.0, 22.0, 1.0, BOARD_BLUE);
    pen.block(60.0, 20.0, 7.0, 7.0, 0.4, CHIP_BLACK);
    pen.text(63.5, 37.0, Align2::CENTER_CENTER, "the board", 1.3, DIM, pen.shown(0));
    pen.line(&[(71.0, 19.0), (76.0, 19.0)], 0.3, INK);
    zigzag(pen, 76.0, 83.0, 19.0, INK);
    pen.line(&[(83.0, 19.0), (89.0, 19.0), (89.0, 28.0)], 0.3, INK);
    lamp(pen, 89.0, 19.0, 2.0, theme::RED, if lit { 1.0 } else { 0.0 });
    earth(pen, 89.0, 28.0, DIM);
    pen.text(73.5, 16.6, Align2::CENTER_CENTER, "13", 1.3, theme::GOLD, pen.shown(1));
    if lit {
        pen.flow(&[(71.0, 19.0), (87.0, 19.0)], 3.2, 7.0, 0.38, LIGHT);
    }
    if pen.stage == 1 {
        pen.arrow((72.0, 23.5), (79.0, 23.5), 0.3, theme::with_alpha(theme::GOLD, pen.shown(1)));
        pen.text(80.0, 23.5, Align2::LEFT_CENTER, "an output", 1.35, theme::GOLD, pen.shown(1));
    }
    if pen.stage >= 2 {
        let words = match turn as usize {
            0 => "HIGH: 5 V on pin 13",
            2 => "LOW: 0 V on pin 13",
            _ => "wait a second",
        };
        pen.bold(77.0, 41.0, Align2::CENTER_CENTER, words, 1.8, if lit { Color32::WHITE } else { DIM }, 1.0);
        // How much of the second it is waiting has passed.
        if (turn as usize) % 2 == 1 {
            pen.block(62.0, 44.4, 30.0, 0.9, 0.4, theme::PANEL_RAISED);
            pen.block(62.0, 44.4, 30.0 * turn.fract(), 0.9, 0.4, theme::GOLD);
        }
    }
    let round = pen.shown(3);
    if round > 0.0 {
        let ink = theme::with_alpha(theme::GOLD, round);
        pen.line(&[(6.2, 43.0), (2.6, 43.0), (2.6, 23.6), (4.6, 23.6)], 0.3, ink);
        pen.arrow((2.6, 23.6), (5.6, 23.6), 0.3, ink);
    }
    pen.bold(77.0, 6.5, Align2::CENTER_CENTER, "1000 ms = 1 s", 1.9, theme::GOLD, only(pen, 4));
}

/// What is behind a pin: two switches when it is an output, nothing when it listens, and a
/// resistor to the supply when its pull-up is on.
fn pins(pen: &Pen) {
    let (out, high) = (pen.stage <= 1, pen.stage == 0);
    let pull = pen.stage == 3;
    // The chip, and inside it the supply above the pin and ground below.
    pen.block(8.0, 7.0, 32.0, 36.0, 1.2, CHIP_BLACK);
    pen.text(11.0, 10.0, Align2::LEFT_CENTER, "inside the chip", 1.25, FAINT, pen.shown(0));
    pen.line(&[(14.0, 14.0), (34.0, 14.0)], 0.3, theme::RED);
    pen.line(&[(14.0, 36.0), (34.0, 36.0)], 0.3, DIM);
    pen.text(13.0, 14.0, Align2::RIGHT_CENTER, "5 V", 1.2, theme::RED, 1.0);
    pen.text(13.0, 36.0, Align2::RIGHT_CENTER, "0 V", 1.2, DIM, 1.0);
    pen.line(&[(30.0, 25.0), (40.0, 25.0)], 0.3, INK);
    // The two switches of an output.
    let switch = |from: f32, closed: bool, color: Color32| {
        let toward = if from < 25.0 { 1.0 } else { -1.0 };
        pen.line(&[(30.0, from), (30.0, from + 3.0 * toward)], 0.3, color);
        pen.disc(30.0, from + 3.0 * toward, 0.5, color);
        pen.disc(30.0, 25.0 - 3.6 * toward, 0.5, color);
        let tip = if closed { (30.0, 25.0 - 3.6 * toward) } else { (26.6, 25.0 - 4.6 * toward) };
        pen.line(&[(30.0, from + 3.0 * toward), tip], 0.35, color);
        pen.line(&[(30.0, 25.0 - 3.6 * toward), (30.0, 25.0)], 0.3, color);
    };
    if out {
        switch(14.0, high, if high { theme::GOLD } else { FAINT });
        switch(36.0, !high, if high { FAINT } else { theme::GOLD });
    }
    if pull {
        // The resistor inside, from the supply down to the pin.
        let shown = pen.shown(3);
        let ink = theme::with_alpha(theme::GOLD, shown);
        let zig: Vec<(f32, f32)> = (0..=8)
            .map(|step| (30.0 + if step == 0 || step == 8 { 0.0 } else if step % 2 == 1 { 1.1 } else { -1.1 }, 14.0 + 11.0 * step as f32 / 8.0))
            .collect();
        pen.line(&zig, 0.3, ink);
        pen.text(32.2, 19.5, Align2::LEFT_CENTER, "35 kΩ", 1.2, theme::GOLD, shown);
    }
    pen.disc(40.0, 25.0, 0.8, INK);
    pen.text(40.0, 28.0, Align2::CENTER_CENTER, "the pin", 1.25, DIM, 1.0);
    if out {
        // Outside: a resistor, a light, and ground.
        pen.line(&[(40.0, 25.0), (52.0, 25.0)], 0.3, INK);
        zigzag(pen, 52.0, 62.0, 25.0, INK);
        pen.line(&[(62.0, 25.0), (72.0, 25.0), (72.0, 34.0)], 0.3, INK);
        lamp(pen, 72.0, 25.0, 2.2, theme::RED, if high { 1.0 } else { 0.0 });
        earth(pen, 72.0, 34.0, DIM);
        if high {
            pen.flow(&[(30.0, 14.6), (30.0, 25.0), (70.0, 25.0)], 3.4, 7.0, 0.4, LIGHT);
        }
        let (title, words) = if high {
            ("OUTPUT, HIGH", "joined to the supply inside:\n5 V on the pin, current flows out")
        } else {
            ("OUTPUT, LOW", "joined to ground inside:\n0 V on the pin, nothing flows")
        };
        pen.bold(66.0, 9.5, Align2::CENTER_CENTER, title, 2.1, Color32::WHITE, pen.shown(pen.stage));
        pen.text(66.0, 14.8, Align2::CENTER_CENTER, words, 1.35, DIM, pen.shown(pen.stage));
        code(pen, 52.0, 43.5, if high { "digitalWrite(13, HIGH);" } else { "digitalWrite(13, LOW);" }, 1.5, theme::GOLD, pen.shown(pen.stage));
    } else {
        // Outside: a button to ground. It is pressed now and then.
        let pressed = pull && pen.clock.rem_euclid(3.2) > 1.9;
        pen.line(&[(40.0, 25.0), (58.0, 25.0), (58.0, 28.0)], 0.3, INK);
        pen.line(&[(58.0, 33.0), (58.0, 38.0)], 0.3, INK);
        earth(pen, 58.0, 38.0, DIM);
        pen.disc(58.0, 28.0, 0.5, INK);
        pen.disc(58.0, 33.0, 0.5, INK);
        let bar = if pressed { 58.4 } else { 60.2 };
        pen.line(&[(bar, 27.4), (bar, 33.6)], 0.4, if pressed { theme::GOLD } else { INK });
        pen.line(&[(bar, 30.5), (bar + 2.6, 30.5)], 0.4, INK);
        pen.text(64.6, 30.5, Align2::LEFT_CENTER, if pressed { "pressed" } else { "a button" }, 1.3, DIM, 1.0);
        let reads = if !pull {
            // With nothing to hold it, what it reads wanders.
            if (pen.clock * 3.1).sin() + (pen.clock * 7.3).sin() > 0.2 { "HIGH ?" } else { "LOW ?" }
        } else if pressed {
            "LOW"
        } else {
            "HIGH"
        };
        let (title, words) = if pull {
            ("INPUT_PULLUP", "a resistor inside holds it at 5 V:\nit reads HIGH until the button\njoins it to ground")
        } else {
            ("INPUT", "it only listens. With nothing\nto hold it, it reads anything:\nit floats")
        };
        pen.bold(74.0, 9.0, Align2::CENTER_CENTER, title, 2.1, Color32::WHITE, pen.shown(pen.stage));
        pen.text(74.0, 15.4, Align2::CENTER_CENTER, words, 1.3, DIM, pen.shown(pen.stage));
        pen.block(66.0, 39.0, 26.0, 6.0, 0.8, theme::PANEL_RAISED);
        pen.text(68.0, 42.0, Align2::LEFT_CENTER, "it reads", 1.25, DIM, 1.0);
        pen.bold(90.0, 42.0, Align2::RIGHT_CENTER, reads, 1.9, if pull { theme::GOLD } else { theme::ORANGE }, 1.0);
        if !pull {
            let wander: Vec<(f32, f32)> = (0..=40)
                .map(|step| {
                    let x = 42.0 + 14.0 * step as f32 / 40.0;
                    (x, 20.4 - 1.2 * ((x * 0.9 + pen.clock * 5.0).sin() + 0.6 * (x * 2.3 - pen.clock * 3.0).sin()))
                })
                .collect();
            pen.line(&wander, 0.25, theme::with_alpha(theme::ORANGE, pen.shown(2)));
        }
    }
}

/// A pin switched on and off too fast to see: the share of the time it is on is how bright
/// the light is.
fn pwm(pen: &Pen) {
    let duty = match pen.stage {
        0 => 0.25,
        1 => 0.5,
        _ => 0.75,
    };
    let (left, right, top, bottom) = (12.0f32, 68.0f32, 13.0f32, 33.0f32);
    pen.line(&[(left, top - 3.0), (left, bottom), (right, bottom)], 0.2, FAINT);
    pen.text(left - 1.5, top, Align2::RIGHT_CENTER, "5 V", 1.25, DIM, 1.0);
    pen.text(left - 1.5, bottom, Align2::RIGHT_CENTER, "0 V", 1.25, DIM, 1.0);
    // The wave, moving to the left.
    square(pen, left, right, top, bottom, 14.0, duty, pen.clock * 5.0, 0.4, theme::GOLD);
    // Its average.
    let mean = bottom - duty * (bottom - top);
    pen.dashes((left, mean), (right, mean), 0.22, Color32::WHITE);
    pen.text(right + 1.0, mean, Align2::LEFT_CENTER, &format!("{:.2} V", 5.0 * duty), 1.4, Color32::WHITE, 1.0);
    pen.text(40.0, bottom + 3.0, Align2::CENTER_CENTER, "time", 1.2, FAINT, 1.0);
    let words = match pen.stage {
        0 => "on a quarter of the time",
        1 => "on half of the time",
        _ => "on three quarters of the time",
    };
    pen.bold(40.0, 6.0, Align2::CENTER_CENTER, words, 2.0, Color32::WHITE, pen.shown(pen.stage.min(2)));
    // The light it feeds.
    lamp(pen, 86.0, 22.0, 3.0, theme::RED, 0.15 + 0.85 * duty);
    pen.text(86.0, 29.5, Align2::CENTER_CENTER, &format!("{:.0} % bright", 100.0 * duty), 1.3, DIM, 1.0);
    let shown = pen.shown(3);
    if shown > 0.0 {
        pen.formula("average = {time on|whole time} × 5 V", 12.0, 41.0, 2.0, theme::with_alpha(theme::GOLD, shown), 1.0);
        code(pen, 56.0, 39.6, "analogWrite(9, 191);", 1.5, theme::with_alpha(Color32::WHITE, shown), shown);
        pen.text(56.0, 43.4, Align2::LEFT_CENTER, "191 of 255 is 75 %. It does this 490 times a second.", 1.2, DIM, shown);
    }
}

/// A voltage between 0 V and 5 V, measured as a number between 0 and 1023.
fn adc(pen: &Pen) {
    let (x, top, bottom) = (24.0f32, 7.0f32, 43.0f32);
    let volts = match pen.stage {
        2 => 2.5,
        3 => 3.3,
        // Before a number is fixed, the voltage goes slowly up and down.
        _ => 2.5 + 2.4 * (pen.clock * 0.7).sin(),
    };
    let reading = (volts / 5.0 * 1023.0).round();
    pen.line(&[(x, top), (x, bottom)], 0.5, INK);
    for step in 0..=5 {
        let y = bottom - (bottom - top) * step as f32 / 5.0;
        pen.line(&[(x - 1.6, y), (x + 1.6, y)], 0.3, INK);
        pen.text(x - 3.0, y, Align2::RIGHT_CENTER, &format!("{step} V"), 1.3, DIM, 1.0);
        pen.text(x + 3.0, y, Align2::LEFT_CENTER, &format!("{:.0}", step as f32 / 5.0 * 1023.0), 1.3, theme::GOLD, pen.shown(1));
    }
    for step in 0..=25 {
        let y = bottom - (bottom - top) * step as f32 / 25.0;
        pen.line(&[(x - 0.7, y), (x + 0.7, y)], 0.15, FAINT);
    }
    pen.text(x - 3.0, top - 3.0, Align2::RIGHT_CENTER, "what is there", 1.2, FAINT, pen.shown(0));
    pen.text(x + 3.0, top - 3.0, Align2::LEFT_CENTER, "what the chip says", 1.2, FAINT, pen.shown(1));
    let y = bottom - (bottom - top) * volts / 5.0;
    pen.line(&[(x - 7.5, y), (x + 9.0, y)], 0.25, Color32::WHITE);
    pen.disc(x, y, 0.9, Color32::WHITE);
    // What is read, large.
    pen.block(48.0, 9.0, 44.0, 14.0, 1.2, theme::PANEL_RAISED);
    code(pen, 51.0, 13.0, "analogRead(A0)", 1.6, DIM, pen.shown(0));
    pen.bold(89.0, 13.0, Align2::RIGHT_CENTER, &format!("{reading:.0}"), 2.6, theme::GOLD, pen.shown(1));
    pen.text(51.0, 19.2, Align2::LEFT_CENTER, "the voltage on the pin", 1.25, FAINT, pen.shown(0));
    pen.bold(89.0, 19.2, Align2::RIGHT_CENTER, &format!("{volts:.2} V"), 1.9, Color32::WHITE, pen.shown(0));
    pen.text(48.0, 27.5, Align2::LEFT_CENTER, "1024 steps from 0 V to 5 V: each is 4.9 mV", 1.3, DIM, pen.shown(1));
    let shown = pen.shown(3);
    if shown > 0.0 {
        pen.formula("reading = {V|5 V} × 1023", 48.0, 34.0, 2.0, theme::with_alpha(theme::GOLD, shown), 1.0);
        pen.formula("{3.3 V|5 V} × 1023 = 675", 48.0, 42.0, 1.8, theme::with_alpha(Color32::WHITE, shown), 1.0);
    } else {
        pen.bold(48.0, 34.0, Align2::LEFT_CENTER, "half of 5 V reads as half of 1023", 1.6, Color32::WHITE, only(pen, 2));
    }
}

/// Two wires that many chips share. One is a clock, the other the data, and every chip on
/// them has a number of its own.
fn bus(pen: &Pen) {
    let (sda, scl) = (22.0f32, 28.0f32);
    pen.block(5.0, 14.0, 13.0, 20.0, 1.0, BOARD_BLUE);
    pen.text(11.5, 37.0, Align2::CENTER_CENTER, "the board", 1.25, DIM, pen.shown(0));
    pen.line(&[(18.0, sda), (93.0, sda)], 0.4, theme::GOLD);
    pen.line(&[(18.0, scl), (93.0, scl)], 0.4, theme::BLUE);
    pen.bold(93.0, sda - 2.2, Align2::RIGHT_CENTER, "SDA: the data", 1.25, theme::GOLD, 1.0);
    pen.bold(93.0, scl + 2.4, Align2::RIGHT_CENTER, "SCL: the clock", 1.25, theme::BLUE, 1.0);
    // A resistor from each wire up to the supply: neither is ever left floating.
    pen.line(&[(26.0, 6.0), (36.0, 6.0)], 0.3, theme::RED);
    pen.text(37.0, 6.0, Align2::LEFT_CENTER, "5 V", 1.15, theme::RED, 1.0);
    for (x, wire) in [(28.0f32, sda), (34.0, scl)] {
        let zig: Vec<(f32, f32)> = (0..=6)
            .map(|step| (x + if step == 0 || step == 6 { 0.0 } else if step % 2 == 1 { 0.9 } else { -0.9 }, 6.0 + (wire - 12.0) * step as f32 / 6.0))
            .collect();
        pen.line(&zig, 0.25, DIM);
        pen.line(&[(x, wire - 6.0), (x, wire)], 0.25, DIM);
        pen.disc(x, wire, 0.45, DIM);
    }
    // The chips on the two wires.
    let calling = pen.stage == 2;
    let devices = [(46.0f32, "0x3C", "a display"), (64.0, "0x68", "a clock"), (82.0, "0x50", "a memory")];
    for (index, (x, address, what)) in devices.into_iter().enumerate() {
        let shown = pen.shown(1);
        if shown <= 0.0 {
            continue;
        }
        let answers = calling && index == 0;
        let ink = theme::with_alpha(if calling && !answers { FAINT } else { INK }, shown);
        pen.line(&[(x - 2.0, sda), (x - 2.0, 35.0)], 0.25, ink);
        pen.line(&[(x + 2.0, scl), (x + 2.0, 35.0)], 0.25, ink);
        pen.disc(x - 2.0, sda, 0.45, ink);
        pen.disc(x + 2.0, scl, 0.45, ink);
        pen.block(x - 7.0, 35.0, 14.0, 9.0, 0.8, theme::with_alpha(if answers { theme::mix(theme::PANEL_RAISED, theme::GOLD, 0.3) } else { theme::PANEL_RAISED }, shown));
        pen.bold(x, 38.2, Align2::CENTER_CENTER, address, 1.6, if answers { Color32::WHITE } else { theme::GOLD }, shown);
        pen.text(x, 41.6, Align2::CENTER_CENTER, what, 1.15, DIM, shown);
        if answers {
            pen.point(x - 7.0, 35.0, 14.0, 9.0, pen.shown(2));
            pen.bold(x, 47.0, Align2::CENTER_CENTER, "\"here\"", 1.4, theme::GOLD, pen.shown(2));
        }
    }
    if calling {
        pen.flow(&[(18.0, sda), (44.0, sda), (44.0, 34.0)], 3.0, 9.0, 0.4, LIGHT);
        pen.bold(11.5, 9.5, Align2::CENTER_CENTER, "\"0x3C ?\"", 1.5, theme::GOLD, pen.shown(2));
    }
    // A byte going out: the clock ticks, and at each tick the data is one bit of it.
    let shown = only(pen, 3);
    if shown > 0.0 {
        let bits = [0u8, 1, 1, 1, 1, 0, 0, 0];
        let (x0, wide) = (46.0f32, 5.4f32);
        let mut data = Vec::new();
        let mut clock = Vec::new();
        for (index, bit) in bits.iter().enumerate() {
            let x = x0 + wide * index as f32;
            let level = if *bit == 1 { 6.0 } else { 9.6 };
            data.push((x, level));
            data.push((x + wide, level));
            clock.extend([(x, 16.0), (x + 0.3 * wide, 16.0), (x + 0.3 * wide, 12.6), (x + 0.75 * wide, 12.6), (x + 0.75 * wide, 16.0), (x + wide, 16.0)]);
            pen.text(x + 0.5 * wide, 3.6, Align2::CENTER_CENTER, if *bit == 1 { "1" } else { "0" }, 1.2, Color32::WHITE, shown);
        }
        pen.line(&data, 0.3, theme::with_alpha(theme::GOLD, shown));
        pen.line(&clock, 0.3, theme::with_alpha(theme::BLUE, shown));
        pen.flow(&[(18.0, sda), (93.0, sda)], 4.0, 12.0, 0.38, LIGHT);
    }
    pen.bold(64.0, 9.0, Align2::CENTER_CENTER, "On a Nano: SDA is A4, SCL is A5", 1.8, theme::GOLD, only(pen, 4));
    pen.text(64.0, 13.4, Align2::CENTER_CENTER, "four wires to a display: VCC, GND, SCL, SDA", 1.3, DIM, only(pen, 4));
}

/// Infrared light sent out by an LED, sent back by whatever is in front, and caught by a
/// transistor beside the LED: the nearer the thing, the more comes back.
fn reflect(pen: &Pen) {
    let beam = Color32::from_rgb(214, 96, 150);
    pen.block(8.0, 12.0, 13.0, 26.0, 1.0, CHIP_BLACK);
    pen.disc(21.0, 18.0, 2.2, Color32::from_rgb(170, 200, 232));
    pen.disc(21.0, 32.0, 2.2, Color32::from_rgb(16, 16, 20));
    pen.ring(21.0, 32.0, 2.2, 0.2, FAINT);
    pen.text(7.0, 18.0, Align2::RIGHT_CENTER, "LED", 1.25, DIM, pen.shown(0));
    pen.text(7.0, 32.0, Align2::RIGHT_CENTER, "eye", 1.25, DIM, pen.shown(1));
    // What is in front of it: nothing, a card that stays, a card that comes and goes.
    let card = match pen.stage {
        0 => None,
        1 => Some(64.0f32),
        _ => Some(58.0 + 20.0 * (pen.clock * 0.8).sin()),
    };
    match card {
        None => {
            pen.flow(&[(23.5, 18.0), (92.0, 14.0)], 4.0, 16.0, 0.4, beam);
            pen.flow(&[(23.5, 18.0), (92.0, 22.0)], 4.0, 16.0, 0.4, beam);
            pen.text(60.0, 28.0, Align2::CENTER_CENTER, "nothing in front: nothing comes back", 1.4, DIM, pen.shown(0));
        }
        Some(x) => {
            pen.block(x, 8.0, 2.2, 34.0, 0.4, Color32::from_rgb(232, 232, 236));
            pen.flow(&[(23.5, 18.0), (x, 23.0), (23.5, 31.4)], 3.4, 16.0, 0.4, beam);
            pen.flow(&[(23.5, 18.4), (x, 27.0), (23.5, 32.4)], 3.4, 16.0, 0.4, beam);
        }
    }
    pen.bold(56.0, 4.6, Align2::CENTER_CENTER, "light you cannot see: 940 nm", 1.7, beam, pen.shown(0));
    // How much comes back, and the line it has to cross.
    let near = card.map_or(0.0, |x| ((82.0 - x) / 44.0).clamp(0.0, 1.0));
    let shown = pen.shown(2);
    if shown > 0.0 {
        pen.text(30.0, 45.0, Align2::RIGHT_CENTER, "comes back", 1.2, DIM, shown);
        pen.block(31.0, 44.0, 50.0, 2.0, 0.6, theme::PANEL_RAISED);
        pen.block(31.0, 44.0, 50.0 * near, 2.0, 0.6, theme::with_alpha(beam, shown));
        let limit = pen.shown(3);
        if limit > 0.0 {
            let on = near > 0.5;
            pen.line(&[(56.0, 42.4), (56.0, 47.6)], 0.3, theme::with_alpha(Color32::WHITE, limit));
            pen.text(56.0, 40.8, Align2::CENTER_CENTER, "the threshold", 1.15, Color32::WHITE, limit);
            lamp(pen, 90.0, 45.0, 1.7, theme::GREEN, if on { limit } else { 0.0 });
            pen.text(90.0, 40.8, Align2::CENTER_CENTER, if on { "seen" } else { "clear" }, 1.2, if on { theme::GREEN } else { DIM }, limit);
        }
    }
}

/// A chip seen from above: its body, its legs down both sides, and the notch at the end
/// where leg 1 is. `flipped` has the notch at the bottom. Returns where each leg ends, in
/// the order the legs are numbered.
fn chip_above(pen: &Pen, x: f32, y: f32, wide: f32, high: f32, legs: usize, flipped: bool, shown: f32) -> Vec<(f32, f32)> {
    let half = legs / 2;
    let pitch = high / half as f32;
    let mut ends = Vec::with_capacity(legs);
    for leg in 0..legs {
        // Down the left side, then up the right.
        let (side, row) = if leg < half { (-1.0f32, leg) } else { (1.0, legs - 1 - leg) };
        let leg_y = y + pitch * (row as f32 + 0.5);
        let (side, leg_y) = if flipped { (-side, 2.0 * y + high - leg_y) } else { (side, leg_y) };
        let edge = x + 0.5 * wide + side * 0.5 * wide;
        pen.line(&[(edge, leg_y), (edge + 1.6 * side, leg_y)], (0.5 * pitch).min(0.7), theme::with_alpha(LEG, shown));
        ends.push((edge + 1.6 * side, leg_y));
    }
    pen.block(x, y, wide, high, 0.5, theme::with_alpha(CHIP_BLACK, shown));
    let notch = if flipped { y + high } else { y };
    pen.disc(x + 0.5 * wide, notch, (0.14 * wide).min(1.0), theme::with_alpha(Color32::from_rgb(70, 70, 76), shown));
    ends
}

/// An ATtiny85, the Arduino that programs it, and the six wires between them: its supply
/// and ground, the clock and the two data wires, and its reset.
fn isp(pen: &Pen) {
    // The computer, the Arduino, and the cable between them.
    pen.block(2.0, 19.0, 8.0, 6.0, 0.5, theme::PANEL_RAISED);
    pen.line(&[(4.0, 26.4), (8.0, 26.4)], 0.4, DIM);
    pen.line(&[(10.0, 22.0), (15.0, 22.0)], 0.5, DIM);
    pen.block(15.0, 7.0, 17.0, 34.0, 1.0, BOARD_BLUE);
    pen.block(19.5, 20.0, 8.0, 8.0, 0.4, CHIP_BLACK);
    pen.text(23.5, 44.0, Align2::CENTER_CENTER, "an Arduino running ArduinoISP", 1.2, DIM, pen.shown(0));
    // Its pins on the side that faces the chip.
    let pin_at = |row: usize| (32.0f32, 11.0 + 5.2 * row as f32);
    let pins = ["GND", "11", "12", "13", "5V", "10"];
    for (row, name) in pins.iter().enumerate() {
        let (x, y) = pin_at(row);
        pen.disc(x, y, 0.6, LEG);
        pen.text(x - 1.4, y, Align2::RIGHT_CENTER, name, 1.2, Color32::WHITE, pen.shown(0));
    }
    // The chip, turned so that its data legs face the Arduino: its notch is at the bottom.
    let legs = chip_above(pen, 66.0, 13.0, 11.0, 21.0, 8, true, 1.0);
    pen.text(71.5, 23.5, Align2::CENTER_CENTER, "ATtiny\n85", 1.25, DIM, pen.shown(0));
    pen.text(71.5, 37.6, Align2::CENTER_CENTER, "its notch: leg 1 is here", 1.1, FAINT, pen.shown(0));
    let names = ["1 RESET", "2", "3", "4 GND", "5 MOSI", "6 MISO", "7 SCK", "8 VCC"];
    for (leg, (x, y)) in legs.iter().enumerate() {
        let (align, at) = if *x > 71.5 { (Align2::LEFT_CENTER, x + 0.8) } else { (Align2::RIGHT_CENTER, x - 0.8) };
        let ink = if matches!(leg, 1 | 2) { FAINT } else { Color32::WHITE };
        pen.text(at, *y - 1.5, align, names[leg], 1.05, ink, pen.shown(0));
    }
    // The wires, each when its turn comes. Legs 5 to 8 face the Arduino; 1 and 4 are round
    // the back.
    let wire = |from: usize, leg: usize, round: Option<f32>, color: Color32, shown: f32, flows: f32| {
        if shown <= 0.0 {
            return;
        }
        let (start, end) = (pin_at(from), legs[leg - 1]);
        let path: Vec<(f32, f32)> = match round {
            None => vec![start, (40.0 + 3.0 * from as f32, start.1), (40.0 + 3.0 * from as f32, end.1), end],
            Some(level) => vec![start, (38.0, start.1), (38.0, level), (88.0, level), (88.0, end.1), end],
        };
        pen.line(&path, 0.35, theme::with_alpha(color, shown));
        if flows != 0.0 {
            let dots: Vec<(f32, f32)> = if flows > 0.0 { path.clone() } else { path.iter().rev().copied().collect() };
            pen.flow(&dots, 3.2, 10.0, 0.34, LIGHT);
        }
    };
    wire(4, 8, None, theme::RED, pen.shown(1), 0.0);
    wire(0, 4, Some(4.5), DIM, pen.shown(1), 0.0);
    let talking = if pen.stage >= 2 { 1.0 } else { 0.0 };
    wire(3, 7, None, theme::BLUE, pen.shown(2), talking);
    wire(2, 6, None, theme::GREEN, pen.shown(2), -talking);
    wire(1, 5, None, theme::GOLD, pen.shown(2), talking);
    wire(5, 1, Some(45.5), theme::ORANGE, pen.shown(3), 0.0);
    let says = match pen.stage {
        0 => ("The Arduino is the programmer", "the sketch goes to it, and from it to the chip"),
        1 => ("Supply and ground", "5V to leg 8, GND to leg 4"),
        2 => ("A clock and two data wires", "13 to leg 7, 12 to leg 6, 11 to leg 5"),
        3 => ("Reset, held low", "pin 10 to leg 1: the chip stops and listens"),
        _ => ("And a capacitor on the Arduino", "10 µF from its RESET to GND: it is not reset itself"),
    };
    pen.bold(60.0, 48.2, Align2::CENTER_CENTER, says.0, 1.5, Color32::WHITE, pen.shown(pen.stage));
    if !pen.small {
        pen.text(96.0, 2.2, Align2::RIGHT_CENTER, says.1, 1.2, theme::GOLD, pen.shown(pen.stage));
    }
    // The capacitor that keeps the Arduino from being reset.
    let shown = pen.shown(4);
    if shown > 0.0 {
        let ink = theme::with_alpha(theme::GOLD, shown);
        pen.line(&[(19.0, 7.0), (19.0, 3.6), (12.4, 3.6)], 0.3, ink);
        pen.line(&[(12.4, 2.0), (12.4, 5.2)], 0.45, ink);
        pen.line(&[(11.2, 2.0), (11.2, 5.2)], 0.45, ink);
        pen.line(&[(11.2, 3.6), (6.0, 3.6), (6.0, 6.0)], 0.3, ink);
        earth(pen, 6.0, 6.0, theme::with_alpha(DIM, shown));
        pen.text(19.6, 5.2, Align2::LEFT_CENTER, "RESET", 1.0, theme::GOLD, shown);
        pen.text(11.8, 0.6, Align2::CENTER_CENTER, "10 µF", 1.05, theme::GOLD, shown);
    }
}

/// The seat of a PICkit 3: a lever socket of forty pins, into which a chip goes at the
/// mark for its number of legs, and the cap of J1 that is set to match.
fn seat(pen: &Pen) {
    let small_chip = pen.stage >= 2;
    // The PICkit, plugged into the seat.
    pen.block(3.0, 17.0, 17.0, 17.0, 1.6, Color32::from_rgb(178, 30, 38));
    pen.block(4.4, 18.6, 10.4, 13.8, 0.8, Color32::from_rgb(22, 22, 26));
    pen.bold(9.6, 22.4, Align2::CENTER_CENTER, "PICkit 3", 1.35, Color32::WHITE, 1.0);
    for (row, color) in [theme::GREEN, theme::BLUE, theme::GREEN].into_iter().enumerate() {
        pen.disc(6.6, 26.0 + 2.2 * row as f32, 0.5, color);
    }
    // The board, the six pins it is plugged in by, and the socket.
    pen.block(22.0, 5.0, 40.0, 41.0, 1.0, SEAT_RED);
    let header = |row: usize| 19.0 + 2.6 * row as f32;
    for row in 0..6 {
        pen.line(&[(20.0, header(row)), (24.0, header(row))], 0.5, Color32::from_rgb(226, 190, 96));
    }
    pen.block(45.0, 7.0, 14.0, 37.0, 0.8, SOCKET_GREEN);
    let row_y = |row: f32| 9.0 + 1.74 * (row - 1.0);
    for row in 1..=20 {
        for x in [46.4f32, 54.6] {
            pen.block(x, row_y(row as f32) - 0.42, 3.0, 0.84, 0.1, Color32::from_rgb(8, 60, 52));
        }
    }
    pen.line(&[(58.2, 7.0), (60.6, 4.2)], 0.45, LEG);
    pen.disc(60.6, 4.2, 0.9, SOCKET_GREEN);
    // The two marks.
    for (row, words, lit) in [(1.0f32, "28/40P", !small_chip), (11.0, "8/14/18/20P", small_chip)] {
        let ink = if lit { Color32::WHITE } else { theme::with_alpha(Color32::WHITE, 0.45) };
        pen.text(43.6, row_y(row), Align2::RIGHT_CENTER, words, 1.1, ink, 1.0);
        pen.arrow((43.8, row_y(row)), (45.4, row_y(row)), 0.2, ink);
    }
    // The chip in the socket: forty legs at the lever, or eighteen at the second mark.
    let (first, rows, name) = if small_chip { (11.0f32, 9.0f32, "18 legs") } else { (1.0, 20.0, "40 legs") };
    let drop = 1.0 - pen.shown(if small_chip { 2 } else { 0 });
    let top = row_y(first) - 0.7 - 5.0 * drop;
    pen.block(48.6, top, 6.8, 1.74 * rows - 0.3, 0.4, theme::with_alpha(CHIP_BLACK, 1.0 - 0.6 * drop));
    pen.disc(50.0, top + 1.0, 0.4, Color32::from_rgb(120, 120, 128));
    if !pen.small {
        pen.text(52.0, top + 0.87 * rows, Align2::CENTER_CENTER, name, 1.05, theme::with_alpha(Color32::WHITE, 0.7), 1.0);
    }
    // J1 and its cap: on 3 for the large chip, moving to 2 for the small one.
    let place = if small_chip { 3.0 - pen.shown(2) } else { 3.0 };
    for row in 1..=3 {
        let y = 7.6 + 2.2 * row as f32;
        for x in [31.0f32, 33.2] {
            pen.disc(x, y, 0.45, Color32::from_rgb(226, 190, 96));
        }
        pen.text(29.4, y, Align2::RIGHT_CENTER, &format!("{row}"), 1.05, Color32::WHITE, 1.0);
    }
    pen.block(30.0, 7.6 + 2.2 * place - 0.9, 4.2, 1.8, 0.4, Color32::from_rgb(16, 16, 20));
    pen.text(35.4, 12.0, Align2::LEFT_CENTER, "J1", 1.15, Color32::WHITE, 1.0);
    if pen.stage >= 2 {
        pen.point(28.0, 8.6, 9.6, 7.6, pen.shown(2));
    }
    // The wires inside the board, from the six pins to the pins of the socket.
    let wires = pen.shown(1);
    if wires > 0.0 {
        let vpp = if small_chip { 14.0 } else { 1.0 };
        let routes: [(usize, f32, f32, Color32); 5] = [
            (0, vpp, 46.0, theme::ORANGE),
            (1, if small_chip { 15.0 } else { 9.0 }, 58.6, theme::RED),
            (2, if small_chip { 15.0 } else { 12.0 }, 46.0, DIM),
            (3, if small_chip { 16.0 } else { 1.0 }, 58.6, theme::GOLD),
            (4, if small_chip { 17.0 } else { 2.0 }, 58.6, theme::BLUE),
        ];
        for (row, socket_row, x, color) in routes {
            let ink = theme::with_alpha(color, wires);
            let turn = 26.0 + 1.5 * row as f32;
            let y = row_y(socket_row);
            let path: Vec<(f32, f32)> = if row == 0 {
                // The 13 V goes by way of J1.
                let cap = 7.6 + 2.2 * place;
                vec![(24.0, header(row)), (turn, header(row)), (turn, cap), (30.0, cap), (44.8, cap), (44.8, y), (x, y)]
            } else if x < 50.0 {
                vec![(24.0, header(row)), (turn, header(row)), (turn, y), (x, y)]
            } else {
                vec![(24.0, header(row)), (turn, header(row)), (turn, 45.0 - 0.5 * row as f32), (61.0, 45.0 - 0.5 * row as f32), (61.0, y), (x, y)]
            };
            pen.line(&path, 0.25, ink);
            pen.disc(x, y, 0.55, ink);
        }
    }
    // What to remember, beside it.
    let (title, lines): (&str, &[&str]) = match pen.stage {
        0 => ("The chip goes into the socket", &["lift the lever", "its notch towards the lever", "press the lever down"]),
        1 => ("The seat is only wiring", &["13 V to MCLR, through J1", "the supply and ground", "the data, to RB7", "the clock, to RB6"]),
        2 => ("Fewer legs: another place", &["its leg 1 at the second mark", "its MCLR is now elsewhere:", "the cap of J1 moves to 2"]),
        3 => ("The table on the board", &["28 or 40 legs:  J1 on 3", "8, 14, 18, 20 legs:  J1 on 2", "J2 to J7 stay on 2-3"]),
        _ => ("Set wrong, nothing answers", &["\"Target Device ID (0x0) is", "an Invalid Device ID\"", "check the mark, then J1"]),
    };
    let shown = pen.shown(pen.stage);
    pen.bold(65.0, 12.0, Align2::LEFT_CENTER, title, 1.65, Color32::WHITE, shown);
    for (row, line) in lines.iter().enumerate() {
        let ink = if pen.stage == 4 && row < 2 { theme::ORANGE } else if pen.stage == 3 { theme::GOLD } else { DIM };
        pen.text(65.0, 18.0 + 3.6 * row as f32, Align2::LEFT_CENTER, line, 1.4, ink, shown);
    }
}

/// The five wires of a PIC programmer, and the legs they go to: the same names on every
/// chip, and other legs on a chip with another number of them.
fn icsp(pen: &Pen) {
    let wires: [(&str, &str, Color32, &[usize], &[usize]); 5] = [
        ("1  VPP", "13 V, to MCLR", theme::ORANGE, &[1], &[4]),
        ("2  VDD", "the supply", theme::RED, &[11, 32], &[14]),
        ("3  VSS", "ground", DIM, &[12, 31], &[5]),
        ("4  PGD", "the data, RB7", theme::GOLD, &[40], &[13]),
        ("5  PGC", "the clock, RB6", theme::BLUE, &[39], &[12]),
    ];
    pen.text(4.0, 5.0, Align2::LEFT_CENTER, "the PICkit's pins", 1.25, FAINT, pen.shown(0));
    for (row, (name, what, color, ..)) in wires.iter().enumerate() {
        let y = 10.0 + 6.4 * row as f32;
        pen.disc(5.0, y, 0.9, *color);
        pen.bold(7.4, y - 0.9, Align2::LEFT_CENTER, name, 1.5, Color32::WHITE, pen.shown(0));
        pen.text(7.4, y + 1.7, Align2::LEFT_CENTER, what, 1.15, DIM, pen.shown(0));
    }
    pen.text(4.0, 43.0, Align2::LEFT_CENTER, "pin 6 is left free", 1.15, FAINT, pen.shown(0));
    // The two chips, each with the five marked on it.
    let draw = |x: f32, y: f32, high: f32, legs: usize, which: usize, title: &str, shown: f32| {
        if shown <= 0.0 {
            return;
        }
        let ends = chip_above(pen, x, y, 10.0, high, legs, false, shown);
        pen.bold(x + 5.0, y - 2.6, Align2::CENTER_CENTER, title, 1.4, Color32::WHITE, shown);
        for (name, _, color, large, small) in wires.iter() {
            let marked = if which == 0 { *large } else { *small };
            for leg in marked {
                let (ex, ey) = ends[leg - 1];
                pen.disc(ex, ey, 0.75, theme::with_alpha(*color, shown));
                let (align, at) = if ex > x + 5.0 { (Align2::LEFT_CENTER, ex + 1.4) } else { (Align2::RIGHT_CENTER, ex - 1.4) };
                pen.text(at, ey, align, &format!("{leg} {}", &name[3..]), 1.05, *color, shown);
            }
        }
    };
    draw(41.0, 8.0, 38.0, 40, 0, "40 legs: PIC16F877A", pen.shown(1));
    draw(76.0, 13.0, 19.0, 18, 1, "18 legs: PIC16F84A", pen.shown(2));
    pen.bold(81.0, 40.0, Align2::CENTER_CENTER, "the same five names,", 1.4, theme::GOLD, pen.shown(3));
    pen.bold(81.0, 43.4, Align2::CENTER_CENTER, "on other legs", 1.4, theme::GOLD, pen.shown(3));
}

/// From what is written to what runs: the code, the compiler, the HEX file, the programmer
/// and the chip.
fn toolchain(pen: &Pen) {
    let boxes: [(&str, &str, u8); 5] = [
        ("Your code", "C, in mikroC\nor the Arduino IDE", 0),
        ("Compiler", "turns it into\nthe chip's own words", 1),
        ("HEX file", "those words,\nas a file", 1),
        ("Programmer", "PICkit 3,\nor an Arduino", 2),
        ("Chip", "it keeps them,\nand runs", 3),
    ];
    let (wide, gap) = (15.6f32, 4.2f32);
    for (index, (name, says, stage)) in boxes.iter().enumerate() {
        let x = 3.0 + (wide + gap) * index as f32;
        let shown = pen.shown(*stage);
        let here = pen.stage == *stage;
        pen.block(x, 16.0, wide, 18.0, 1.2, theme::mix(Color32::from_rgb(22, 22, 25), theme::PANEL_RAISED, shown));
        pen.bold(x + 0.5 * wide, 20.4, Align2::CENTER_CENTER, name, 1.55, if shown > 0.0 { Color32::WHITE } else { FAINT }, 1.0);
        pen.text(x + 0.5 * wide, 27.6, Align2::CENTER_CENTER, says, 1.1, DIM, shown);
        if here && shown > 0.0 {
            pen.point(x, 16.0, wide, 18.0, shown);
        }
        if index > 0 && shown > 0.0 {
            pen.arrow((x - gap + 0.4, 25.0), (x - 0.4, 25.0), 0.3, theme::with_alpha(theme::GOLD, shown));
            pen.flow(&[(x - gap, 25.0), (x, 25.0)], 2.0, 4.0, 0.3, LIGHT);
        }
    }
    // What each of them looks like.
    code(pen, 4.0, 8.0, "PORTB = 0xFF;", 1.25, INK, pen.shown(0));
    code(pen, 4.0, 11.4, "Delay_ms(1000);", 1.25, INK, pen.shown(0));
    code(pen, 42.6, 8.0, ":10000000032800...", 1.15, theme::GOLD, pen.shown(1));
    code(pen, 42.6, 11.4, ":02400E004A2F37", 1.15, theme::GOLD, pen.shown(1));
    pen.text(11.0, 38.6, Align2::CENTER_CENTER, "what you write", 1.2, FAINT, pen.shown(0));
    pen.text(50.4, 38.6, Align2::CENTER_CENTER, "the last line: how the chip is set", 1.2, FAINT, pen.shown(1));
    pen.text(70.2, 38.6, Align2::CENTER_CENTER, "writes it, then\nreads it back", 1.2, FAINT, pen.shown(2));
    let runs = pen.shown(3);
    if runs > 0.0 {
        lamp(pen, 90.0, 9.6, 1.8, theme::RED, if pen.clock.rem_euclid(1.6) < 0.8 { runs } else { 0.0 });
        pen.text(90.0, 38.6, Align2::CENTER_CENTER, "no computer\nneeded any more", 1.2, FAINT, runs);
    }
}

/// A buzzer: a thin plate that a coil or a crystal pulls to and fro. One push is a click;
/// a thousand a second is a tone. An active buzzer makes the pushes itself.
fn buzz(pen: &Pen) {
    if pen.stage == 4 {
        // Seen from below: the sealed one and the open one.
        for (x, active) in [(26.0f32, true), (70.0, false)] {
            pen.disc(x, 22.0, 10.0, Color32::from_rgb(24, 24, 28));
            if active {
                pen.disc(x, 22.0, 8.4, Color32::from_rgb(12, 12, 14));
            } else {
                pen.disc(x, 22.0, 8.4, Color32::from_rgb(22, 96, 70));
                pen.block(x - 3.0, 19.6, 6.0, 4.8, 0.4, Color32::from_rgb(16, 60, 46));
            }
            for side in [-1.0f32, 1.0] {
                pen.disc(x + 3.8 * side, 22.0, 0.9, LEG);
            }
            pen.bold(x, 36.6, Align2::CENTER_CENTER, if active { "Active" } else { "Passive" }, 2.0, Color32::WHITE, pen.shown(4));
            let says = if active {
                "sealed in black underneath\na label, a plus, one leg longer\non a battery: it sounds"
            } else {
                "a green board shows underneath\nboth legs alike\non a battery: one click"
            };
            pen.text(x, 43.2, Align2::CENTER_CENTER, says, 1.25, DIM, pen.shown(4));
        }
        pen.text(48.0, 5.0, Align2::CENTER_CENTER, "turned over, to tell them apart", 1.4, theme::GOLD, pen.shown(4));
        return;
    }
    let active = pen.stage == 3;
    // What drives it: a steady voltage, or one that goes on and off, slowly or quickly.
    let fast = pen.stage == 2 && pen.clock.rem_euclid(5.0) > 2.5;
    let beats = match pen.stage {
        0 | 3 => 0.0,
        2 if fast => 9.0,
        _ => 4.0,
    };
    let (x0, x1) = (6.0f32, 34.0f32);
    pen.text(x0, 5.0, Align2::LEFT_CENTER, "what it is given", 1.2, FAINT, pen.shown(0));
    let drive: Vec<(f32, f32)> = if beats == 0.0 {
        vec![(x0, 14.0), (x0 + 4.0, 14.0), (x0 + 4.0, 8.6), (x1, 8.6)]
    } else {
        let wide = (x1 - x0) / beats;
        (0..beats as usize)
            .flat_map(|beat| {
                let x = x0 + wide * beat as f32;
                [(x, 14.0), (x, 8.6), (x + 0.5 * wide, 8.6), (x + 0.5 * wide, 14.0), (x + wide, 14.0)]
            })
            .collect()
    };
    pen.line(&drive, 0.35, theme::GOLD);
    pen.text(x1 + 1.5, 11.3, Align2::LEFT_CENTER, if beats == 0.0 { "a steady voltage" } else { "on and off" }, 1.25, DIM, 1.0);
    // The buzzer, cut open: its case, and the plate that moves.
    pen.line(&[(12.0, 22.0), (12.0, 42.0), (34.0, 42.0), (34.0, 22.0)], 0.5, INK);
    pen.block(13.0, 36.0, 20.0, 5.4, 0.4, theme::PANEL_RAISED);
    pen.text(23.0, 38.7, Align2::CENTER_CENTER, if active { "coil + oscillator" } else { "coil" }, 1.1, DIM, 1.0);
    if active {
        pen.block(26.4, 30.6, 5.4, 3.6, 0.3, CHIP_BLACK);
        pen.point(25.6, 29.8, 7.0, 5.2, pen.shown(3));
    }
    // How far the plate is pulled: once, at each new start, or all the time.
    let sounding = beats > 0.0 || active;
    let rate = if fast { 34.0 } else { 15.0 };
    let pull = if sounding {
        (pen.clock * rate).sin()
    } else {
        let since = pen.clock.rem_euclid(2.6);
        (-since * 7.0).exp() * (since * 30.0).sin()
    };
    let plate: Vec<(f32, f32)> = (0..=20)
        .map(|step| {
            let part = step as f32 / 20.0;
            (12.0 + 22.0 * part, 24.0 - 2.2 * pull * (std::f32::consts::PI * part).sin())
        })
        .collect();
    pen.line(&plate, 0.45, Color32::WHITE);
    pen.text(23.0, 46.0, Align2::CENTER_CENTER, "the plate moves the air", 1.15, FAINT, pen.shown(0));
    // The sound it sends out.
    let rings = if !sounding {
        1
    } else if fast {
        7
    } else {
        4
    };
    let apart = if fast { 3.0 } else { 5.25 };
    for ring in 0..rings {
        let gone = if sounding { (pen.clock * 9.0 + apart * ring as f32).rem_euclid(apart * rings as f32) } else { pen.clock.rem_euclid(2.6) * 16.0 };
        let radius = 6.0 + gone;
        if radius > 27.0 {
            continue;
        }
        let fade = (1.0 - gone / 21.0).clamp(0.0, 1.0);
        let arc: Vec<(f32, f32)> = (0..=16)
            .map(|step| {
                let angle = -0.9 + 1.8 * step as f32 / 16.0;
                (38.0 + radius * angle.cos(), 28.0 + 0.5 * radius * angle.sin())
            })
            .collect();
        pen.line(&arc, 0.3, theme::with_alpha(theme::GOLD, 0.8 * fade));
    }
    let (title, words) = match pen.stage {
        0 => ("One push: one click", "a passive buzzer, given a steady voltage,\nmoves once and is silent"),
        1 => ("To and fro: a tone", "pushed and let go a thousand times\na second, it sings"),
        2 if fast => ("Faster: a higher note", "the pitch is the frequency\nit is driven with"),
        2 => ("Slower: a lower note", "the pitch is the frequency\nit is driven with"),
        _ => ("An active buzzer does it itself", "it has its own oscillator: a steady\nvoltage is all it needs, the right way round"),
    };
    pen.bold(80.0, 22.0, Align2::CENTER_CENTER, title, 1.8, Color32::WHITE, pen.shown(pen.stage));
    pen.text(80.0, 28.4, Align2::CENTER_CENTER, words, 1.25, DIM, pen.shown(pen.stage));
}

/// Two transistors that switch each other off in turn, and the two capacitors that say
/// how long each turn lasts.
fn astable(pen: &Pen) {
    // Which of the two is on: they change places every half period.
    let half = 1.6f32;
    let phase = pen.clock.rem_euclid(2.0 * half);
    let first_on = phase < half;
    let part = (phase.rem_euclid(half)) / half;
    for (x, name, on) in [(16.0f32, "Q1", first_on), (36.0, "Q2", !first_on)] {
        pen.ring(x, 17.0, 5.0, 0.4, if on { theme::GOLD } else { FAINT });
        lamp(pen, x, 17.0, 2.6, theme::GOLD, if on { 1.0 } else { 0.0 });
        pen.bold(x, 25.4, Align2::CENTER_CENTER, name, 1.6, if on { Color32::WHITE } else { DIM }, 1.0);
        pen.text(x, 28.6, Align2::CENTER_CENTER, if on { "on" } else { "off" }, 1.2, if on { theme::GOLD } else { FAINT }, 1.0);
    }
    // Each switches the other off through a capacitor.
    let (from, to) = if first_on { (21.5, 30.5) } else { (30.5, 21.5) };
    pen.arrow((from, 14.0), (to, 14.0), 0.3, theme::GOLD);
    pen.text(26.0, 10.6, Align2::CENTER_CENTER, "holds it off", 1.15, DIM, pen.shown(0));
    pen.text(26.0, 5.0, Align2::CENTER_CENTER, "each one, when it switches on, switches the other off", 1.2, FAINT, pen.shown(0));
    // What their collectors do, drawn against time.
    let shown = pen.shown(1);
    if shown > 0.0 {
        let (left, right) = (52.0f32, 94.0f32);
        let wide = 10.0f32;
        for (row, name, flip) in [(11.0f32, "Q1", false), (21.0, "Q2", true)] {
            let (high, low) = if flip { (row, row - 5.0) } else { (row - 5.0, row) };
            square(pen, left, right, high, low, 2.0 * wide, 0.5, pen.clock / half * wide, 0.35, theme::with_alpha(theme::GOLD, shown));
            pen.text(left - 1.5, row - 2.5, Align2::RIGHT_CENTER, name, 1.2, DIM, shown);
        }
        pen.text(73.0, 2.8, Align2::CENTER_CENTER, "one is on while the other is off", 1.2, FAINT, shown);
    }
    // The base of the one that is off: its capacitor fills through R until 0.7 V is reached.
    let shown = pen.shown(2);
    if shown > 0.0 {
        let (left, right, low, high) = (52.0f32, 94.0f32, 44.0f32, 30.0f32);
        pen.line(&[(left, high - 2.0), (left, low), (right, low)], 0.2, theme::with_alpha(FAINT, shown));
        pen.dashes((left, high), (right, high), 0.2, theme::with_alpha(Color32::WHITE, shown));
        pen.text(right + 1.0, high, Align2::LEFT_CENTER, "0.7 V", 1.2, Color32::WHITE, shown);
        let ramp: Vec<(f32, f32)> = (0..=30)
            .map(|step| {
                let along = step as f32 / 30.0;
                (left + (right - left) * along, low - (low - high) * (1.0 - (-2.2 * along).exp()) / (1.0 - (-2.2f32).exp()))
            })
            .collect();
        pen.line(&ramp, 0.35, theme::with_alpha(theme::BLUE, shown));
        let now_y = low - (low - high) * (1.0 - (-2.2 * part).exp()) / (1.0 - (-2.2f32).exp());
        pen.disc(left + (right - left) * part, now_y, 0.9, theme::BLUE);
        pen.text(left + 1.5, 26.6, Align2::LEFT_CENTER, "the base of the one that is off", 1.2, theme::BLUE, shown);
        pen.text(right, low + 2.6, Align2::RIGHT_CENTER, "it flips here: 0.69 × R × C", 1.2, DIM, shown);
    }
    let shown = pen.shown(3);
    if shown > 0.0 {
        pen.formula("T = 1.38 × R × C", 6.0, 36.5, 2.2, theme::with_alpha(theme::GOLD, shown), 1.0);
        pen.formula("f = {1|T}", 6.0, 44.0, 2.0, theme::with_alpha(theme::GOLD, shown), 1.0);
    }
    let shown = pen.shown(4);
    if shown > 0.0 {
        pen.text(24.0, 41.6, Align2::LEFT_CENTER, "10 kΩ and 68 nF:", 1.25, DIM, shown);
        pen.bold(24.0, 45.2, Align2::LEFT_CENTER, "0.94 ms, 1.07 kHz", 1.5, Color32::WHITE, shown);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_walk_on_the_chart_ends_in_the_middle() {
        // The two parts the drawing uses are the ones that match its antenna: what it shows
        // is true.
        use crate::rf::{self, cx, Element};
        let chain = [Element::ShuntC(0.928e-12), Element::SeriesL(2.339e-9)];
        let seen = rf::seen(&chain, cx(28.0, -22.0), 2.45e9, 35.0);
        assert!(seen.gamma.abs() < 0.002, "{:?}", seen.z);
        // And the numbers it writes are the ones the laws give.
        assert!((9.0f64 / 470.0 - 0.019).abs() < 0.0003);
        assert!((7.0f64 / 470.0 - 0.015).abs() < 0.0002);
        assert!((9.0f64 * 2.0 / 3.0 - 6.0).abs() < 1e-9);
        assert!((299_792_458.0f64 / 433.0e6 - 0.69).abs() < 0.005);
        assert!((299_792_458.0f64 / 2.4e9 - 0.125).abs() < 0.001);
    }
}
