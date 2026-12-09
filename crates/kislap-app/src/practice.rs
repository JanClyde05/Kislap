//! Practice problems: a circuit, a question, and the simulator as the answer key.
//!
//! There are two kinds. In a *predict* problem the circuit stays dark: no colours, no
//! readings. The student works the answer out on paper, types it in, and only then is the
//! circuit switched on, so that what was predicted can be set against what happens. In a
//! *design* problem the circuit is live and the student changes it until a quantity is where
//! the problem wants it.
//!
//! The problems follow the order of topics of an electronics course as Boylestad and
//! Nashelsky's "Electronic Devices and Circuit Theory" teaches it: diodes, their
//! applications, transistor biasing, field-effect transistors, op-amps. They were written
//! for Kislap. None is taken from that book or any other: a textbook's problems are its
//! publisher's, and may not be copied into an application.
//!
//! An answer counts as right when it is within the problem's tolerance of what the
//! simulation gives. The tolerance is wide enough for the usual hand method (a silicon
//! diode drops 0.7 V) to land inside it.

use crate::app::App;
use crate::doc::{Doc, LedColor, OpAmpType, PartKind};
use crate::examples::{resistor, Builder};
use crate::icons::{self, Icon};
use crate::mascot;
use crate::scroll;
use crate::shell::Leaving;
use crate::sound::Sound;
use crate::theme;
use egui::{Color32, Frame, Margin, RichText, Sense, Ui};
use kislap_sim::{format_si, parse_si};

/// What a problem asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    /// The current through a part with two legs, as a size.
    Current(&'static str),
    /// The voltage across a part with two legs, as a size.
    Across(&'static str),
    /// The voltage at a leg of a part, measured from ground, with its sign.
    Leg(&'static str, usize),
    /// The current into a leg of a part, as a size.
    Into(&'static str, usize),
    /// The power a part with two legs turns into heat.
    Power(&'static str),
}

impl Ask {
    pub fn unit(self) -> &'static str {
        match self {
            Ask::Current(_) | Ask::Into(..) => "A",
            Ask::Across(_) | Ask::Leg(..) => "V",
            Ask::Power(_) => "W",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// Work it out first; the circuit is switched on when the answer is given.
    Predict,
    /// Change the circuit until the quantity is at this value.
    Design(f64),
}

pub struct Problem {
    /// A name that never changes: solved problems are remembered by it.
    pub id: &'static str,
    pub topic: &'static str,
    pub title: &'static str,
    pub task: &'static str,
    pub ask: Ask,
    pub kind: Kind,
    /// How far off an answer may be, as a share of the true value.
    pub tolerance: f64,
    pub hint: &'static str,
    /// The way to the answer, a step to a line.
    pub solution: &'static [&'static str],
    pub build: fn() -> Doc,
}

/// Why the circuit does not give quite what the sums on paper give, said for the circuit
/// that is on the bench: by the parts it has. A rule of thumb is named only where the
/// circuit has the part the rule is about.
fn why_it_differs(doc: &Doc) -> &'static str {
    let has = |wanted: fn(&PartKind) -> bool| doc.parts.iter().any(|part| wanted(&part.kind));
    if has(|kind| matches!(kind, PartKind::Npn { .. } | PartKind::Pnp { .. })) {
        "The circuit differs a little from the hand method: a real transistor does not drop \
         exactly 0.7 V from base to emitter. Click any part to see its real numbers."
    } else if has(|kind| matches!(kind, PartKind::Diode { .. } | PartKind::Zener { .. } | PartKind::Led { .. })) {
        "The circuit differs a little from the hand method: a real diode does not drop \
         exactly 0.7 V. Click any part to see its real numbers."
    } else if has(|kind| matches!(kind, PartKind::Nmos { .. } | PartKind::Pmos { .. })) {
        "The circuit differs a little from the hand method: a real MOSFET that is on still \
         has a little resistance. Click any part to see its real numbers."
    } else if has(|kind| matches!(kind, PartKind::OpAmp { .. })) {
        "The circuit differs a little from the hand method: the gain of a real op-amp is \
         very large, and not endless. Click any part to see its real numbers."
    } else {
        "The circuit is worked out without rounding, so its last figure may differ from the \
         one on paper. Click any part to see its real numbers."
    }
}

/// A bench supply: a steady voltage with no resistance of its own, so that the numbers of a
/// problem come out clean.
fn supply(volts: f64) -> PartKind {
    PartKind::Battery { volts, ohms: 0.0 }
}

fn sheet(title: &str) -> Builder {
    Builder::new(title, "", 1e-3, 1.0)
}

/// A supply on the left, something along the top, something down the right side.
fn loop_of(title: &str, volts: f64, top: PartKind, top_rot: u8, side: PartKind, side_rot: u8) -> Doc {
    let mut b = sheet(title);
    b.part(supply(volts), 0, 0, 1);
    b.part(top, 6, -4, top_rot);
    b.part(side, 10, 0, side_rot);
    b.wire(&[(0, -2), (0, -4), (4, -4)]);
    b.wire(&[(8, -4), (10, -4), (10, -2)]);
    b.wire(&[(10, 2), (10, 4), (0, 4), (0, 2)]);
    b.ground(5, 4);
    b.doc
}

fn one_resistor(title: &str, volts: f64, ohms: f64) -> Doc {
    let mut b = sheet(title);
    b.part(supply(volts), 0, 0, 1);
    b.part(resistor(ohms), 6, -4, 0);
    b.wire(&[(0, -2), (0, -4), (4, -4)]);
    b.wire(&[(8, -4), (10, -4), (10, 4), (0, 4), (0, 2)]);
    b.ground(5, 4);
    b.doc
}

fn two_diodes() -> Doc {
    let mut b = sheet("Two diodes in a row");
    b.part(supply(9.0), 0, 0, 1);
    b.part(PartKind::diode("1N4148"), 4, -4, 0);
    b.part(PartKind::diode("1N4148"), 10, -4, 0);
    b.part(resistor(680.0), 14, 0, 1);
    b.wire(&[(0, -2), (0, -4), (2, -4)]);
    b.wire(&[(6, -4), (8, -4)]);
    b.wire(&[(12, -4), (14, -4), (14, -2)]);
    b.wire(&[(14, 2), (14, 4), (0, 4), (0, 2)]);
    b.ground(7, 4);
    b.doc
}

fn zener_regulator() -> Doc {
    let mut b = sheet("A zener regulator");
    b.part(supply(12.0), 0, 0, 1);
    b.part(resistor(470.0), 6, -4, 0);
    // The zener stands with its cathode up: it works backwards.
    b.part(PartKind::Zener { volts: 5.1 }, 10, 0, 3);
    b.part(resistor(1000.0), 16, 0, 1);
    b.wire(&[(0, -2), (0, -4), (4, -4)]);
    b.wire(&[(8, -4), (10, -4), (10, -2)]);
    b.wire(&[(10, -4), (16, -4), (16, -2)]);
    b.wire(&[(10, 2), (10, 4)]);
    b.wire(&[(16, 2), (16, 4), (0, 4), (0, 2)]);
    b.ground(5, 4);
    b.doc
}

fn fixed_bias() -> Doc {
    fixed_bias_of("Fixed bias", 470_000.0)
}

/// The same with another resistor to the base.
fn fixed_bias_of(title: &str, base: f64) -> Doc {
    let mut b = sheet(title);
    b.part(supply(12.0), 0, 0, 1);
    b.part(resistor(base), 6, 0, 1);
    b.part(resistor(1000.0), 12, -2, 1);
    b.part(PartKind::npn("2N3904"), 11, 2, 0);
    b.wire(&[(0, -2), (0, -4), (12, -4)]);
    b.wire(&[(6, -4), (6, -2)]);
    b.wire(&[(6, 2), (9, 2)]);
    b.wire(&[(0, 2), (0, 6), (12, 6), (12, 4)]);
    b.ground(4, 6);
    b.doc
}

fn divider_bias() -> Doc {
    let mut b = sheet("Voltage-divider bias");
    b.part(supply(12.0), 0, 0, 1);
    b.part(resistor(47_000.0), 6, -2, 1);
    b.part(resistor(10_000.0), 6, 2, 1);
    b.part(resistor(2200.0), 12, -4, 1);
    b.part(PartKind::npn("2N3904"), 11, 0, 0);
    b.part(resistor(1000.0), 12, 4, 1);
    b.wire(&[(0, -2), (0, -6), (12, -6)]);
    b.wire(&[(6, -6), (6, -4)]);
    b.wire(&[(6, 0), (9, 0)]);
    b.wire(&[(6, 4), (6, 6)]);
    b.wire(&[(0, 2), (0, 6), (12, 6)]);
    b.ground(3, 6);
    b.doc
}

/// A transistor switched from a second, 5 V supply: the load hangs from 12 V.
fn switch_with(title: &str, transistor: PartKind, base: Option<f64>, load: PartKind) -> Doc {
    let mut b = sheet(title);
    b.part(supply(12.0), 0, 0, 1);
    b.part(supply(5.0), 4, 2, 1);
    b.part(load, 12, -4, 1);
    b.part(transistor, 11, 0, 0);
    match base {
        Some(ohms) => {
            b.part(resistor(ohms), 7, 0, 0);
            b.wire(&[(4, 0), (5, 0)]);
        }
        None => b.wire(&[(4, 0), (9, 0)]),
    }
    b.wire(&[(0, -2), (0, -6), (12, -6)]);
    b.wire(&[(0, 2), (0, 4), (12, 4), (12, 2)]);
    b.ground(8, 4);
    b.doc
}

/// An op-amp on a supply of +12 V and -12 V, with a 10 kΩ load on its output.
fn amplifier(title: &str, inverting: bool, input: f64, first: f64, feedback: f64) -> Doc {
    let mut b = sheet(title);
    b.part(resistor(first), 4, -1, 0);
    b.part(resistor(feedback), 10, -5, 0);
    b.part(
        PartKind::OpAmp {
            model: OpAmpType::Tl081,
        },
        10,
        0,
        0,
    );
    b.part(resistor(10_000.0), 18, 2, 1);
    b.part(supply(12.0), 20, -1, 1);
    b.part(supply(12.0), 20, 3, 1);
    if inverting {
        // The input goes in through the first resistor; the other input is grounded.
        b.part(supply(input), 0, 2, 1);
        b.wire(&[(0, 0), (0, -1), (2, -1)]);
        b.ground(0, 4);
        b.wire(&[(7, 1), (7, 3)]);
        b.ground(7, 3);
    } else {
        // The input goes straight to the + input; the first resistor goes to ground.
        b.part(supply(input), 0, 4, 1);
        b.wire(&[(0, 2), (0, 1), (7, 1)]);
        b.ground(0, 6);
        b.ground(2, -1);
    }
    b.wire(&[(6, -1), (7, -1)]);
    b.wire(&[(6, -1), (6, -5), (8, -5)]);
    b.wire(&[(12, -5), (14, -5), (14, 0)]);
    b.wire(&[(13, 0), (18, 0)]);
    b.ground(18, 4);
    b.wire(&[(10, -2), (10, -3), (20, -3)]);
    b.wire(&[(10, 2), (10, 7), (20, 7), (20, 5)]);
    b.wire(&[(20, 1), (22, 1)]);
    b.ground(22, 1);
    b.doc
}

/// A supply and three resistors in one loop: two along the top, one down the right side.
fn three_in_a_row(title: &str, volts: f64, ohms: [f64; 3]) -> Doc {
    let mut b = sheet(title);
    b.part(supply(volts), 0, 0, 1);
    b.part(resistor(ohms[0]), 4, -4, 0);
    b.part(resistor(ohms[1]), 10, -4, 0);
    b.part(resistor(ohms[2]), 14, 0, 1);
    b.wire(&[(0, -2), (0, -4), (2, -4)]);
    b.wire(&[(6, -4), (8, -4)]);
    b.wire(&[(12, -4), (14, -4), (14, -2)]);
    b.wire(&[(14, 2), (14, 4), (0, 4), (0, 2)]);
    b.ground(7, 4);
    b.doc
}

/// A supply with two resistors across it, side by side.
fn side_by_side(title: &str, volts: f64, first: f64, second: f64) -> Doc {
    let mut b = sheet(title);
    b.part(supply(volts), 0, 0, 1);
    b.part(resistor(first), 6, 0, 1);
    b.part(resistor(second), 12, 0, 1);
    b.wire(&[(0, -2), (0, -4), (12, -4), (12, -2)]);
    b.wire(&[(6, -4), (6, -2)]);
    b.wire(&[(0, 2), (0, 4), (12, 4), (12, 2)]);
    b.wire(&[(6, 2), (6, 4)]);
    b.ground(3, 4);
    b.doc
}

/// A supply, something along the top, and after it two things side by side.
fn one_then_two(title: &str, volts: f64, top: PartKind, first: PartKind, first_rot: u8, second: PartKind) -> Doc {
    let mut b = sheet(title);
    b.part(supply(volts), 0, 0, 1);
    b.part(top, 6, -4, 0);
    b.part(first, 10, 0, first_rot);
    b.part(second, 16, 0, 1);
    b.wire(&[(0, -2), (0, -4), (4, -4)]);
    b.wire(&[(8, -4), (10, -4), (10, -2)]);
    b.wire(&[(10, -4), (16, -4), (16, -2)]);
    b.wire(&[(10, 2), (10, 4)]);
    b.wire(&[(16, 2), (16, 4), (0, 4), (0, 2)]);
    b.ground(5, 4);
    b.doc
}

/// A battery with some resistance inside it, and a load that takes a good deal from it.
fn worn_battery() -> Doc {
    let mut b = sheet("A battery is not perfect");
    b.part(PartKind::Battery { volts: 9.0, ohms: 1.0 }, 0, 0, 1);
    b.part(
        PartKind::Resistor {
            ohms: 47.0,
            watts: 5.0,
            make: crate::doc::ResKind::Wirewound,
        },
        6,
        -4,
        0,
    );
    b.wire(&[(0, -2), (0, -4), (4, -4)]);
    b.wire(&[(8, -4), (10, -4), (10, 4), (0, 4), (0, 2)]);
    b.ground(5, 4);
    b.doc
}

/// Two supplies in one loop, plus to plus, with a resistor along the top and one along
/// the foot.
fn two_supplies_one_loop() -> Doc {
    let mut b = sheet("Two supplies, one loop");
    b.part(supply(12.0), 0, 0, 1);
    b.part(supply(5.0), 12, 0, 1);
    b.part(resistor(1000.0), 6, -4, 0);
    b.part(resistor(2200.0), 6, 4, 0);
    b.wire(&[(0, -2), (0, -4), (4, -4)]);
    b.wire(&[(8, -4), (12, -4), (12, -2)]);
    b.wire(&[(12, 2), (12, 4), (8, 4)]);
    b.wire(&[(4, 4), (0, 4), (0, 2)]);
    b.ground(2, 4);
    b.doc
}

/// Two supplies, each through a resistor of its own, to one point, and a third resistor
/// from that point to ground.
fn two_supplies_one_point() -> Doc {
    let mut b = sheet("Two supplies, one meeting point");
    b.part(supply(12.0), 0, 0, 1);
    b.part(supply(6.0), 16, 0, 1);
    b.part(resistor(1000.0), 4, -4, 0);
    b.part(resistor(2000.0), 12, -4, 0);
    b.part(resistor(3000.0), 8, 0, 1);
    b.wire(&[(0, -2), (0, -4), (2, -4)]);
    b.wire(&[(6, -4), (10, -4)]);
    b.wire(&[(8, -4), (8, -2)]);
    b.wire(&[(14, -4), (16, -4), (16, -2)]);
    b.wire(&[(0, 2), (0, 4), (16, 4), (16, 2)]);
    b.wire(&[(8, 2), (8, 4)]);
    b.ground(4, 4);
    b.doc
}

/// Two dividers side by side on one supply, and a meter of 1 MΩ between their middles.
fn bridge() -> Doc {
    let mut b = sheet("A bridge out of balance");
    b.part(supply(10.0), 0, 0, 1);
    b.part(resistor(1000.0), 6, -2, 1);
    b.part(resistor(2000.0), 6, 2, 1);
    b.part(resistor(1000.0), 14, -2, 1);
    b.part(resistor(1000.0), 14, 2, 1);
    b.part(resistor(1_000_000.0), 10, 0, 0);
    b.wire(&[(0, -2), (0, -4), (14, -4)]);
    b.wire(&[(0, 2), (0, 4), (14, 4)]);
    b.wire(&[(6, 0), (8, 0)]);
    b.wire(&[(12, 0), (14, 0)]);
    b.ground(3, 4);
    b.doc
}

/// A small capacitor that has no plus and no minus.
fn small_capacitor() -> PartKind {
    PartKind::Capacitor {
        farads: 100e-9,
        polarized: false,
        volts: 50.0,
        make: crate::doc::CapKind::CeramicX7r,
    }
}

/// Two supplies, each with a diode of its own, to one load.
fn two_supplies_two_diodes() -> Doc {
    let mut b = sheet("Whichever is higher");
    b.part(supply(9.0), 0, 0, 1);
    b.part(supply(6.0), -6, 0, 1);
    b.part(PartKind::diode("1N4007"), 6, -4, 0);
    b.part(PartKind::diode("1N4007"), 6, -8, 0);
    b.part(resistor(1000.0), 12, 0, 1);
    b.wire(&[(0, -2), (0, -4), (4, -4)]);
    b.wire(&[(-6, -2), (-6, -8), (4, -8)]);
    b.wire(&[(8, -4), (12, -4), (12, -2)]);
    b.wire(&[(8, -8), (12, -8), (12, -4)]);
    b.wire(&[(12, 2), (12, 4), (-6, 4), (-6, 2)]);
    b.wire(&[(0, 2), (0, 4)]);
    b.ground(6, 4);
    b.doc
}

fn two_leds() -> Doc {
    let mut b = sheet("Two LEDs in a row");
    b.part(supply(9.0), 0, 0, 1);
    b.part(PartKind::Led { color: LedColor::Red }, 4, -4, 0);
    b.part(PartKind::Led { color: LedColor::Red }, 10, -4, 0);
    b.part(resistor(220.0), 14, 0, 1);
    b.wire(&[(0, -2), (0, -4), (2, -4)]);
    b.wire(&[(6, -4), (8, -4)]);
    b.wire(&[(12, -4), (14, -4), (14, -2)]);
    b.wire(&[(14, 2), (14, 4), (0, 4), (0, 2)]);
    b.ground(7, 4);
    b.doc
}

/// Fixed bias with a resistor under the emitter as well.
fn emitter_bias() -> Doc {
    let mut b = sheet("A resistor under the emitter");
    b.part(supply(12.0), 0, 0, 1);
    b.part(resistor(470_000.0), 6, -2, 1);
    b.part(resistor(2200.0), 12, -4, 1);
    b.part(PartKind::npn("2N3904"), 11, 0, 0);
    b.part(resistor(1000.0), 12, 4, 1);
    b.wire(&[(0, -2), (0, -6), (12, -6)]);
    b.wire(&[(6, -6), (6, -4)]);
    b.wire(&[(6, 0), (9, 0)]);
    b.wire(&[(0, 2), (0, 6), (12, 6)]);
    b.ground(3, 6);
    b.doc
}

/// The base resistor comes from the collector and not from the supply.
fn collector_feedback() -> Doc {
    let mut b = sheet("Bias from the collector");
    b.part(supply(12.0), 0, 0, 1);
    b.part(resistor(2200.0), 12, -4, 1);
    b.part(resistor(220_000.0), 8, -2, 0);
    b.part(PartKind::npn("2N3904"), 11, 0, 0);
    b.wire(&[(0, -2), (0, -6), (12, -6)]);
    b.wire(&[(10, -2), (12, -2)]);
    b.wire(&[(6, -2), (6, 0), (9, 0)]);
    b.wire(&[(0, 2), (0, 4), (12, 4), (12, 2)]);
    b.ground(4, 4);
    b.doc
}

/// A base held at 5 V, a resistor under the emitter, and in the collector either nothing
/// but the supply or something that hangs from it.
fn held_base(title: &str, emitter: f64, collector: Option<PartKind>) -> Doc {
    let mut b = sheet(title);
    b.part(supply(12.0), 0, 0, 1);
    b.part(supply(5.0), 4, 2, 1);
    let top = match collector {
        Some(load) => {
            b.part(load, 12, -4, 1);
            -6
        }
        None => -2,
    };
    b.part(PartKind::npn("2N3904"), 11, 0, 0);
    b.part(resistor(emitter), 12, 4, 1);
    b.wire(&[(4, 0), (9, 0)]);
    b.wire(&[(0, -2), (0, -8), (12, -8), (12, top)]);
    b.wire(&[(0, 2), (0, 6), (12, 6)]);
    b.wire(&[(4, 4), (4, 6)]);
    b.ground(8, 6);
    b.doc
}

/// A transistor switched hard on from 5 V, with an LED and its resistor in the collector.
fn led_on_a_switch() -> Doc {
    let mut b = sheet("A lamp on a switch");
    b.part(supply(12.0), 0, 0, 1);
    b.part(supply(5.0), 4, 2, 1);
    b.part(resistor(470.0), 12, -8, 1);
    b.part(PartKind::Led { color: LedColor::Red }, 12, -4, 1);
    b.part(PartKind::npn("2N3904"), 11, 0, 0);
    b.part(resistor(10_000.0), 7, 0, 0);
    b.wire(&[(4, 0), (5, 0)]);
    b.wire(&[(0, -2), (0, -10), (12, -10)]);
    b.wire(&[(0, 2), (0, 4), (12, 4), (12, 2)]);
    b.ground(8, 4);
    b.doc
}

/// A MOSFET whose gate nothing drives: a resistor holds it at ground.
fn mosfet_held_off() -> Doc {
    let mut b = sheet("A MOSFET that is off");
    b.part(supply(12.0), 0, 0, 1);
    b.part(resistor(100.0), 12, -4, 1);
    b.part(PartKind::nmos("IRLZ44N"), 11, 0, 0);
    b.part(resistor(10_000.0), 8, 2, 1);
    b.wire(&[(0, -2), (0, -6), (12, -6)]);
    b.wire(&[(8, 0), (9, 0)]);
    b.wire(&[(0, 2), (0, 4), (12, 4), (12, 2)]);
    b.ground(4, 4);
    b.doc
}

/// The op-amp itself, at the place `amplifier` has it, with a 10 kΩ load on its output and
/// its two supplies of 12 V. Its − input is at (7, −1), its + input at (7, 1), its output
/// at (13, 0).
fn opamp_and_supplies(b: &mut Builder) {
    b.part(
        PartKind::OpAmp {
            model: OpAmpType::Tl081,
        },
        10,
        0,
        0,
    );
    b.part(resistor(10_000.0), 18, 2, 1);
    b.part(supply(12.0), 20, -1, 1);
    b.part(supply(12.0), 20, 3, 1);
    b.wire(&[(13, 0), (18, 0)]);
    b.ground(18, 4);
    b.wire(&[(10, -2), (10, -3), (20, -3)]);
    b.wire(&[(10, 2), (10, 7), (20, 7), (20, 5)]);
    b.wire(&[(20, 1), (22, 1)]);
    b.ground(22, 1);
}

/// A divider on the + input, and the output joined straight back to the − input.
fn buffer() -> Doc {
    let mut b = sheet("A buffer");
    b.part(resistor(22_000.0), 2, 1, 0);
    b.part(resistor(10_000.0), 4, 3, 1);
    opamp_and_supplies(&mut b);
    b.part(supply(9.0), -2, 3, 1);
    b.wire(&[(-2, 1), (0, 1)]);
    b.wire(&[(4, 1), (7, 1)]);
    b.ground(4, 5);
    b.ground(-2, 5);
    b.wire(&[(7, -1), (6, -1), (6, -5), (14, -5), (14, 0)]);
    b.doc
}

/// Two voltages, each through a resistor of its own, to the − input.
fn summing() -> Doc {
    let mut b = sheet("Adding two voltages");
    b.part(resistor(10_000.0), 4, -1, 0);
    b.part(resistor(4700.0), 4, -3, 0);
    b.part(resistor(10_000.0), 10, -5, 0);
    opamp_and_supplies(&mut b);
    b.part(supply(1.0), 0, 2, 1);
    b.part(supply(0.5), -4, 0, 1);
    b.wire(&[(0, 0), (0, -1), (2, -1)]);
    b.wire(&[(-4, -2), (-4, -3), (2, -3)]);
    b.wire(&[(6, -1), (7, -1)]);
    b.wire(&[(6, -1), (6, -5), (8, -5)]);
    b.wire(&[(12, -5), (14, -5), (14, 0)]);
    b.wire(&[(7, 1), (7, 3)]);
    b.ground(7, 3);
    b.ground(0, 4);
    b.ground(-4, 2);
    b.doc
}

/// One voltage to each input, each through a resistor, with a second resistor from the −
/// input to the output and from the + input to ground.
fn difference() -> Doc {
    let mut b = sheet("The difference of two voltages");
    b.part(resistor(10_000.0), 4, -1, 0);
    b.part(resistor(22_000.0), 10, -5, 0);
    b.part(resistor(10_000.0), 4, 1, 0);
    b.part(resistor(22_000.0), 6, 3, 1);
    opamp_and_supplies(&mut b);
    b.part(supply(1.0), -2, 1, 1);
    b.part(supply(1.5), 0, 5, 1);
    b.wire(&[(-2, -1), (2, -1)]);
    b.wire(&[(0, 3), (2, 3), (2, 1)]);
    b.wire(&[(6, -1), (7, -1)]);
    b.wire(&[(6, -1), (6, -5), (8, -5)]);
    b.wire(&[(12, -5), (14, -5), (14, 0)]);
    b.wire(&[(6, 1), (7, 1)]);
    b.ground(6, 5);
    b.ground(-2, 3);
    b.ground(0, 7);
    b.doc
}

pub const PROBLEMS: &[Problem] = &[
    Problem {
        id: "ohm-current",
        topic: "Start here: Ohm's law",
        title: "One resistor",
        task: "A 12 V supply is connected across a 2.2 kΩ resistor. How much current flows \
               through R1?",
        ask: Ask::Current("R1"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "Current is voltage divided by resistance. Mind the k: 2.2 kΩ is 2200 Ω.",
        solution: &["I = V / R", "I = 12 V / 2200 Ω", "I = 5.45 mA"],
        build: || one_resistor("One resistor", 12.0, 2200.0),
    },
    Problem {
        id: "ohm-divider",
        topic: "Start here: Ohm's law",
        title: "A voltage divider",
        task: "R1 (10 kΩ) and R2 (4.7 kΩ) are in series across 12 V. What is the voltage \
               across R2?",
        ask: Ask::Across("R2"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "The same current flows through both. Each resistor takes a share of the 12 V \
               in proportion to its resistance.",
        solution: &[
            "V2 = V × R2 / (R1 + R2)",
            "V2 = 12 V × 4.7 kΩ / 14.7 kΩ",
            "V2 = 3.84 V",
        ],
        build: || loop_of("A voltage divider", 12.0, resistor(10_000.0), 0, resistor(4700.0), 1),
    },
    Problem {
        id: "ohm-power",
        topic: "Start here: Ohm's law",
        title: "Will it survive?",
        task: "R1 is a 330 Ω resistor across a 9 V supply. How much power does it turn into \
               heat? It is rated for a quarter of a watt.",
        ask: Ask::Power("R1"),
        kind: Kind::Predict,
        tolerance: 0.04,
        hint: "Power is voltage squared, divided by resistance.",
        solution: &[
            "P = V² / R",
            "P = (9 V)² / 330 Ω",
            "P = 245 mW: just inside its 250 mW rating, and hot",
        ],
        build: || one_resistor("Will it survive?", 9.0, 330.0),
    },
    Problem {
        id: "series-three",
        topic: "Several resistors",
        title: "Three in a row",
        task: "R1 (1 kΩ), R2 (2.2 kΩ) and R3 (3.3 kΩ) are in series across 12 V. What is the \
               voltage across R2?",
        ask: Ask::Across("R2"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "In series the resistances add, and the same current flows through all three. \
               Find that current first.",
        solution: &[
            "R = 1 kΩ + 2.2 kΩ + 3.3 kΩ = 6.5 kΩ",
            "I = 12 V / 6.5 kΩ = 1.846 mA",
            "V2 = 1.846 mA × 2.2 kΩ = 4.06 V",
        ],
        build: || three_in_a_row("Three in a row", 12.0, [1000.0, 2200.0, 3300.0]),
    },
    Problem {
        id: "parallel-total",
        topic: "Several resistors",
        title: "Two side by side",
        task: "R1 (1 kΩ) and R2 (2.2 kΩ) are side by side across 9 V. How much current does \
               the supply BT1 give?",
        ask: Ask::Current("BT1"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "Each resistor has the whole 9 V across it and takes its own current. The \
               supply gives both.",
        solution: &["I1 = 9 V / 1 kΩ = 9 mA", "I2 = 9 V / 2.2 kΩ = 4.09 mA", "I = 9 mA + 4.09 mA = 13.1 mA"],
        build: || side_by_side("Two side by side", 9.0, 1000.0, 2200.0),
    },
    Problem {
        id: "series-parallel",
        topic: "Several resistors",
        title: "One, then two side by side",
        task: "R1 (1 kΩ) feeds R2 (2.2 kΩ) and R3 (3.3 kΩ), which are side by side, from 12 V. \
               What is the voltage across R2?",
        ask: Ask::Across("R2"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "Turn the two that are side by side into one resistor first. What is left is a \
               voltage divider.",
        solution: &[
            "R2 ∥ R3 = 2.2 kΩ × 3.3 kΩ / 5.5 kΩ = 1.32 kΩ",
            "V = 12 V × 1.32 kΩ / (1 kΩ + 1.32 kΩ)",
            "V = 6.83 V",
        ],
        build: || one_then_two("One, then two side by side", 12.0, resistor(1000.0), resistor(2200.0), 1, resistor(3300.0)),
    },
    Problem {
        id: "current-divider",
        topic: "Several resistors",
        title: "Which way the current goes",
        task: "R1 (470 Ω) feeds R2 (1 kΩ) and R3 (1.5 kΩ), which are side by side, from 9 V. \
               How much current flows through R3?",
        ask: Ask::Current("R3"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "Find the voltage across the pair as in a divider. That voltage across R3 alone \
               gives its current. The smaller resistor takes the larger share.",
        solution: &[
            "R2 ∥ R3 = 1 kΩ × 1.5 kΩ / 2.5 kΩ = 600 Ω",
            "V = 9 V × 600 Ω / (470 Ω + 600 Ω) = 5.05 V",
            "I3 = 5.05 V / 1.5 kΩ = 3.36 mA",
        ],
        build: || one_then_two("Which way the current goes", 9.0, resistor(470.0), resistor(1000.0), 1, resistor(1500.0)),
    },
    Problem {
        id: "divider-loaded",
        topic: "Several resistors",
        title: "A divider with something on it",
        task: "R1 and R2, both 10 kΩ, divide 12 V in half. Now a load R3, also 10 kΩ, is \
               connected across R2. What is the voltage across R3?",
        ask: Ask::Across("R3"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "The load is side by side with R2: together they are less than R2 alone, so \
               they get less than half.",
        solution: &[
            "R2 ∥ R3 = 10 kΩ × 10 kΩ / 20 kΩ = 5 kΩ",
            "V = 12 V × 5 kΩ / (10 kΩ + 5 kΩ)",
            "V = 4 V: the load has pulled 6 V down to 4 V",
        ],
        build: || one_then_two("A divider with something on it", 12.0, resistor(10_000.0), resistor(10_000.0), 1, resistor(10_000.0)),
    },
    Problem {
        id: "divider-design",
        topic: "Several resistors",
        title: "Make 3.3 V out of 5 V",
        task: "A sensor wants 3.3 V and there is only 5 V. R1 is 10 kΩ. Select R2 and change \
               its value until the voltage across it is 3.3 V.",
        ask: Ask::Across("R2"),
        kind: Kind::Design(3.3),
        tolerance: 0.03,
        hint: "R2 gets its share of the 5 V: R2 over both together. Turn that round for R2, \
               then take the nearest value that is sold: 18, 20, 22 kΩ.",
        solution: &[
            "R2 = R1 × 3.3 V / (5 V − 3.3 V)",
            "R2 = 10 kΩ × 3.3 V / 1.7 V = 19.4 kΩ",
            "The nearest that is sold, 20 kΩ, gives 3.33 V",
        ],
        build: || loop_of("Make 3.3 V out of 5 V", 5.0, resistor(10_000.0), 0, resistor(4700.0), 1),
    },
    Problem {
        id: "battery-inside",
        topic: "Several resistors",
        title: "A battery is not perfect",
        task: "This 9 V battery has 1 Ω inside it, as every real one has a little. It feeds a \
               47 Ω load, R1. What is the voltage across R1?",
        ask: Ask::Across("R1"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "The resistance inside the battery is in series with the load: the two form a \
               divider.",
        solution: &[
            "I = 9 V / (1 Ω + 47 Ω) = 187.5 mA",
            "V = 187.5 mA × 47 Ω",
            "V = 8.81 V: the other 0.19 V is lost inside the battery",
        ],
        build: worn_battery,
    },
    Problem {
        id: "two-sources",
        topic: "Several resistors",
        title: "Two supplies, one loop",
        task: "BT1 (12 V) and BT2 (5 V) push against each other round one loop, through R1 \
               (1 kΩ) and R2 (2.2 kΩ). How much current flows through R1?",
        ask: Ask::Current("R1"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "Go once round the loop and add the voltages up: the two supplies oppose, so \
               only their difference drives the current.",
        solution: &["V = 12 V − 5 V = 7 V", "R = 1 kΩ + 2.2 kΩ = 3.2 kΩ", "I = 7 V / 3.2 kΩ = 2.19 mA"],
        build: two_supplies_one_loop,
    },
    Problem {
        id: "node-voltage",
        topic: "Several resistors",
        title: "Two supplies, one meeting point",
        task: "BT1 (12 V) through R1 (1 kΩ) and BT2 (6 V) through R2 (2 kΩ) meet at one point, \
               and R3 (3 kΩ) goes from there to ground. What is the voltage across R3?",
        ask: Ask::Across("R3"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "What flows into the meeting point flows out of it. Write each current with the \
               unknown voltage V in it, and solve for V.",
        solution: &[
            "(12 V − V) / 1 kΩ + (6 V − V) / 2 kΩ = V / 3 kΩ",
            "V = (12 V / 1 kΩ + 6 V / 2 kΩ) / (1 / 1 kΩ + 1 / 2 kΩ + 1 / 3 kΩ)",
            "V = 15 mA / 1.833 mS = 8.18 V",
        ],
        build: two_supplies_one_point,
    },
    Problem {
        id: "bridge",
        topic: "Several resistors",
        title: "A bridge out of balance",
        task: "Two dividers stand side by side on 10 V: R1 (1 kΩ) over R2 (2 kΩ), and R3 (1 kΩ) \
               over R4 (1 kΩ). A meter of 1 MΩ, R5, joins their middles. What is the voltage \
               across R5?",
        ask: Ask::Across("R5"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "Work out the middle of each divider by itself. The meter reads the difference, \
               and takes next to nothing.",
        solution: &[
            "Left: 10 V × 2 kΩ / 3 kΩ = 6.67 V",
            "Right: 10 V × 1 kΩ / 2 kΩ = 5 V",
            "V = 6.67 V − 5 V = 1.67 V",
        ],
        build: bridge,
    },
    Problem {
        id: "cap-blocks",
        topic: "Capacitors and coils",
        title: "A capacitor in the way",
        task: "A 100 nF capacitor, C1, is in series with R1 (10 kΩ) across 9 V. The supply has \
               been on for a long time. What is the voltage across C1?",
        ask: Ask::Across("C1"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "A capacitor fills until it has taken all the voltage there is. After that, no \
               current flows through it.",
        solution: &[
            "Once C1 is full, no current flows: I = 0",
            "With no current, R1 drops nothing: 0 A × 10 kΩ = 0 V",
            "So all of the supply stands across the capacitor: V = 9 V",
        ],
        build: || loop_of("A capacitor in the way", 9.0, resistor(10_000.0), 0, small_capacitor(), 1),
    },
    Problem {
        id: "cap-divider",
        topic: "Capacitors and coils",
        title: "A capacitor on a divider",
        task: "R1 (10 kΩ) and R2 (22 kΩ) divide 12 V, and a 100 nF capacitor, C1, is across \
               R2. Long after switching on, what is the voltage across C1?",
        ask: Ask::Across("C1"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "Full, the capacitor takes no current: it is as if it were not there. What is \
               left is the divider.",
        solution: &[
            "A full capacitor takes no current: only the divider is left",
            "V = 12 V × 22 kΩ / (10 kΩ + 22 kΩ)",
            "V = 8.25 V",
        ],
        build: || one_then_two("A capacitor on a divider", 12.0, resistor(10_000.0), resistor(22_000.0), 1, small_capacitor()),
    },
    Problem {
        id: "coil-steady",
        topic: "Capacitors and coils",
        title: "A coil on DC",
        task: "A coil of 10 mH, L1, whose wire has 5 Ω, is in series with R1 (1 kΩ) across \
               12 V. Long after switching on, how much current flows through L1?",
        ask: Ask::Current("L1"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "A coil only resists a current that is changing. To a steady current it is its \
               wire and nothing more.",
        solution: &["Steady, the coil is only the 5 Ω of its wire", "I = 12 V / (1 kΩ + 5 Ω)", "I = 11.9 mA"],
        build: || {
            loop_of(
                "A coil on DC",
                12.0,
                resistor(1000.0),
                0,
                PartKind::Inductor {
                    henries: 10e-3,
                    ohms: 5.0,
                    make: crate::doc::CoilKind::Drum,
                },
                1,
            )
        },
    },
    Problem {
        id: "diode-series",
        topic: "Diodes",
        title: "A diode in the way",
        task: "A 1N4007 diode and a 2.2 kΩ resistor are in series across 12 V, the diode \
               pointing the way the current wants to go. How much current flows through R1?",
        ask: Ask::Current("R1"),
        kind: Kind::Predict,
        tolerance: 0.05,
        hint: "A silicon diode that conducts keeps about 0.7 V for itself. The resistor gets \
               the rest.",
        solution: &[
            "The diode conducts, so it drops about 0.7 V",
            "I = (12 V − 0.7 V) / 2200 Ω",
            "I = 5.14 mA",
        ],
        build: || {
            loop_of(
                "A diode in the way",
                12.0,
                PartKind::diode("1N4007"),
                0,
                resistor(2200.0),
                1,
            )
        },
    },
    Problem {
        id: "diode-reverse",
        topic: "Diodes",
        title: "The diode turned round",
        task: "The same circuit, with the diode put in backwards. What is the voltage across \
               the diode D1 now?",
        ask: Ask::Across("D1"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "A diode put in backwards lets no current through. With no current, how much \
               voltage is left across the resistor?",
        solution: &[
            "Reverse biased, the diode is an open circuit: I = 0",
            "No current means no voltage across R1: I × R is nothing",
            "So the whole supply stands across the diode: V = 12 V",
        ],
        build: || {
            loop_of(
                "The diode turned round",
                12.0,
                PartKind::diode("1N4007"),
                2,
                resistor(2200.0),
                1,
            )
        },
    },
    Problem {
        id: "diode-two",
        topic: "Diodes",
        title: "Two diodes in a row",
        task: "Two 1N4148 diodes and a 680 Ω resistor are in series across 9 V. How much \
               current flows through R1?",
        ask: Ask::Current("R1"),
        kind: Kind::Predict,
        tolerance: 0.05,
        hint: "Each diode takes its 0.7 V.",
        solution: &[
            "Two conducting diodes drop 2 × 0.7 V = 1.4 V",
            "I = (9 V − 1.4 V) / 680 Ω",
            "I = 11.2 mA",
        ],
        build: two_diodes,
    },
    Problem {
        id: "diode-led",
        topic: "Diodes",
        title: "A resistor for an LED",
        task: "The red LED should carry 10 mA from the 5 V supply. It drops about 1.85 V \
               when lit. Select R1 and change its value until the LED current is 10 mA.",
        ask: Ask::Current("LED1"),
        kind: Kind::Design(0.010),
        tolerance: 0.08,
        hint: "The resistor has to take up what the LED leaves of the 5 V, at 10 mA. Then \
               pick the nearest value that is sold: 270, 330, 390 Ω.",
        solution: &[
            "R = (Vs − Vled) / I",
            "R = (5 V − 1.85 V) / 10 mA = 315 Ω",
            "The nearest standard value, 330 Ω, gives 9.5 mA",
        ],
        build: || {
            loop_of(
                "A resistor for an LED",
                5.0,
                resistor(1000.0),
                0,
                PartKind::Led {
                    color: LedColor::Red,
                },
                1,
            )
        },
    },
    Problem {
        id: "diode-zener",
        topic: "Diodes",
        title: "A zener regulator",
        task: "A 5.1 V zener diode holds the voltage across the 1 kΩ load R2. The supply is \
               12 V and the series resistor R1 is 470 Ω. How much current flows through the \
               zener D1?",
        ask: Ask::Current("D1"),
        kind: Kind::Predict,
        tolerance: 0.06,
        hint: "Find the current through R1 first: it has 12 V on one side and 5.1 V on the \
               other. Part of it goes to the load; the zener takes the rest.",
        solution: &[
            "Through R1: (12 V − 5.1 V) / 470 Ω = 14.7 mA",
            "Through the load: 5.1 V / 1 kΩ = 5.1 mA",
            "Through the zener: 14.7 mA − 5.1 mA = 9.6 mA",
        ],
        build: zener_regulator,
    },
    Problem {
        id: "diode-or",
        topic: "Diodes",
        title: "Whichever is higher",
        task: "Two supplies, BT1 (9 V) and BT2 (6 V), each feed the load R1 (1 kΩ) through a \
               diode of its own. What is the voltage across R1?",
        ask: Ask::Across("R1"),
        kind: Kind::Predict,
        tolerance: 0.04,
        hint: "A diode conducts only when its anode is higher than its cathode. Which supply \
               can lift the load higher? The other diode then has its cathode above its anode.",
        solution: &[
            "The higher supply wins: its diode conducts and drops 0.7 V",
            "The other diode has 6 V in front and more behind: it is shut",
            "V = 9 V − 0.7 V = 8.3 V",
        ],
        build: two_supplies_two_diodes,
    },
    Problem {
        id: "diode-clamp",
        topic: "Diodes",
        title: "A diode across the load",
        task: "R1 (1 kΩ) feeds a 1N4148 diode, D1, from 9 V. The load R2 (1 kΩ) is across the \
               diode. How much current flows through D1?",
        ask: Ask::Current("D1"),
        kind: Kind::Predict,
        tolerance: 0.06,
        hint: "The diode holds 0.7 V, and the load across it has the same 0.7 V. Find what \
               comes through R1, and take off what the load takes.",
        solution: &[
            "Through R1: (9 V − 0.7 V) / 1 kΩ = 8.3 mA",
            "Through the load: 0.7 V / 1 kΩ = 0.7 mA",
            "Through the diode: 8.3 mA − 0.7 mA = 7.6 mA",
        ],
        build: || one_then_two("A diode across the load", 9.0, resistor(1000.0), PartKind::diode("1N4148"), 1, resistor(1000.0)),
    },
    Problem {
        id: "zener-heat",
        topic: "Diodes",
        title: "A zener with nothing to feed",
        task: "A 5.1 V zener diode, D1, is fed from 12 V through R1 (470 Ω). Nothing is \
               connected across it. How much power does the zener turn into heat?",
        ask: Ask::Power("D1"),
        kind: Kind::Predict,
        tolerance: 0.06,
        hint: "With no load, everything that comes through R1 goes through the zener. Power \
               is its voltage times that current.",
        solution: &[
            "I = (12 V − 5.1 V) / 470 Ω = 14.7 mA",
            "P = 5.1 V × 14.7 mA",
            "P = 75 mW: with no load, the zener takes it all",
        ],
        build: || loop_of("A zener with nothing to feed", 12.0, resistor(470.0), 0, PartKind::Zener { volts: 5.1 }, 3),
    },
    Problem {
        id: "led-two",
        topic: "Diodes",
        title: "Two LEDs in a row",
        task: "Two red LEDs and R1 (220 Ω) are in series across 9 V. Each LED drops about \
               1.85 V when lit. How much current flows through R1?",
        ask: Ask::Current("R1"),
        kind: Kind::Predict,
        tolerance: 0.08,
        hint: "Each LED takes its 1.85 V. The resistor has what is left.",
        solution: &["The two LEDs drop 2 × 1.85 V = 3.7 V", "I = (9 V − 3.7 V) / 220 Ω", "I = 24.1 mA"],
        build: two_leds,
    },
    Problem {
        id: "bjt-fixed",
        topic: "Transistor biasing",
        title: "Fixed bias",
        task: "The base of the 2N3904 is fed from 12 V through R1 (470 kΩ); its collector \
               hangs from 12 V on R2 (1 kΩ). Take a gain β of 200 and 0.7 V from base to \
               emitter. How much current flows into the collector?",
        ask: Ask::Into("Q1", 0),
        kind: Kind::Predict,
        tolerance: 0.06,
        hint: "Find the base current first: R1 has 12 V on one end and 0.7 V on the other. \
               The collector current is β times that.",
        solution: &[
            "IB = (12 V − 0.7 V) / 470 kΩ = 24.0 µA",
            "IC = β × IB = 200 × 24.0 µA",
            "IC = 4.81 mA",
        ],
        build: fixed_bias,
    },
    Problem {
        id: "bjt-divider",
        topic: "Transistor biasing",
        title: "Voltage-divider bias",
        task: "R1 (47 kΩ) and R2 (10 kΩ) set the base voltage of the 2N3904. R3 (2.2 kΩ) is \
               in the collector and R4 (1 kΩ) in the emitter, on a 12 V supply. What is the \
               voltage at the collector, measured from ground?",
        ask: Ask::Leg("Q1", 0),
        kind: Kind::Predict,
        tolerance: 0.05,
        hint: "The divider gives the base voltage. The emitter sits 0.7 V below it, which \
               fixes the current in R4, and nearly the same current flows in R3.",
        solution: &[
            "VB = 12 V × 10 kΩ / 57 kΩ = 2.11 V",
            "VE = VB − 0.7 V = 1.41 V, so IE = 1.41 V / 1 kΩ = 1.41 mA",
            "VC = 12 V − 1.41 mA × 2.2 kΩ = 8.9 V",
        ],
        build: divider_bias,
    },
    Problem {
        id: "bjt-switch",
        topic: "Transistor biasing",
        title: "Switched hard on",
        task: "5 V drives the base of the 2N3904 through R2 (10 kΩ). Its collector hangs \
               from 12 V on R1 (1 kΩ). β is 200. How much current flows into the collector?",
        ask: Ask::Into("Q1", 0),
        kind: Kind::Predict,
        tolerance: 0.05,
        hint: "Work out β times the base current, then ask whether R1 can let that much \
               through. If not, the transistor is saturated: it is a closed switch, with about \
               0.2 V left across it.",
        solution: &[
            "IB = (5 V − 0.7 V) / 10 kΩ = 430 µA, and β × IB would be 86 mA",
            "R1 lets at most 12 V / 1 kΩ = 12 mA through: the transistor is saturated",
            "IC = (12 V − 0.2 V) / 1 kΩ = 11.8 mA",
        ],
        build: || {
            switch_with(
                "Switched hard on",
                PartKind::npn("2N3904"),
                Some(10_000.0),
                resistor(1000.0),
            )
        },
    },
    Problem {
        id: "bjt-fixed-vce",
        topic: "Transistor biasing",
        title: "Where the collector sits",
        task: "The base of the 2N3904 is fed from 12 V through R1 (560 kΩ), and its collector \
               hangs from 12 V on R2 (1 kΩ). Take β as 200 and 0.7 V from base to emitter. \
               What is the voltage at the collector, measured from ground?",
        ask: Ask::Leg("Q1", 0),
        kind: Kind::Predict,
        tolerance: 0.05,
        hint: "Base current, then β times that for the collector current. R2 drops that \
               current times its resistance; the collector has the rest.",
        solution: &[
            "IB = (12 V − 0.7 V) / 560 kΩ = 20.2 µA",
            "IC = 200 × 20.2 µA = 4.04 mA",
            "VC = 12 V − 4.04 mA × 1 kΩ = 7.96 V",
        ],
        build: || fixed_bias_of("Where the collector sits", 560_000.0),
    },
    Problem {
        id: "bjt-emitter-bias",
        topic: "Transistor biasing",
        title: "A resistor under the emitter",
        task: "R1 (470 kΩ) feeds the base from 12 V. R2 (2.2 kΩ) is in the collector and R3 \
               (1 kΩ) under the emitter. β is 200. How much current flows into the collector?",
        ask: Ask::Into("Q1", 0),
        kind: Kind::Predict,
        tolerance: 0.06,
        hint: "The base current also has to lift the emitter: seen from the base, R3 looks \
               β + 1 times as large. So IB is (12 V − 0.7 V) over R1 plus 201 times R3.",
        solution: &[
            "IB = (12 V − 0.7 V) / (470 kΩ + 201 × 1 kΩ) = 16.8 µA",
            "IC = 200 × 16.8 µA",
            "IC = 3.37 mA",
        ],
        build: emitter_bias,
    },
    Problem {
        id: "bjt-feedback",
        topic: "Transistor biasing",
        title: "Bias from the collector",
        task: "The base resistor R2 (220 kΩ) is fed from the collector, not from the supply. \
               R1 (2.2 kΩ) is in the collector, on 12 V. β is 200. What is the voltage at the \
               collector?",
        ask: Ask::Leg("Q1", 0),
        kind: Kind::Predict,
        tolerance: 0.06,
        hint: "R1 carries the collector current and the base current together: β + 1 times \
               the base current. So IB is (12 V − 0.7 V) over R2 plus 201 times R1.",
        solution: &[
            "IB = (12 V − 0.7 V) / (220 kΩ + 201 × 2.2 kΩ) = 17.1 µA",
            "Through R1: 201 × 17.1 µA = 3.44 mA",
            "VC = 12 V − 3.44 mA × 2.2 kΩ = 4.43 V",
        ],
        build: collector_feedback,
    },
    Problem {
        id: "bjt-follower",
        topic: "Transistor biasing",
        title: "An emitter follower",
        task: "5 V goes straight to the base of the 2N3904. Its collector is on 12 V, and R1 \
               (1 kΩ) goes from its emitter to ground. What is the voltage at the emitter?",
        ask: Ask::Leg("Q1", 2),
        kind: Kind::Predict,
        tolerance: 0.04,
        hint: "The emitter follows the base, 0.7 V below it, whatever the load is.",
        solution: &["The transistor conducts, so base to emitter is 0.7 V", "VE = 5 V − 0.7 V", "VE = 4.3 V"],
        build: || held_base("An emitter follower", 1000.0, None),
    },
    Problem {
        id: "bjt-source",
        topic: "Transistor biasing",
        title: "A current that stays the same",
        task: "5 V holds the base of the 2N3904. R1 (220 Ω) is under its emitter, and a red \
               LED hangs from 12 V in its collector. How much current flows through the LED?",
        ask: Ask::Current("LED1"),
        kind: Kind::Predict,
        tolerance: 0.05,
        hint: "The emitter sits 0.7 V under the base, and that voltage across R1 fixes the \
               emitter current. Nearly all of it comes down through the collector, whatever \
               hangs there.",
        solution: &[
            "VE = 5 V − 0.7 V = 4.3 V",
            "IE = 4.3 V / 220 Ω = 19.5 mA",
            "The LED carries the same, less the small base current: I = 19.5 mA",
        ],
        build: || held_base("A current that stays the same", 220.0, Some(PartKind::Led { color: LedColor::Red })),
    },
    Problem {
        id: "bjt-led",
        topic: "Transistor biasing",
        title: "A lamp on a switch",
        task: "5 V drives the base through R2 (10 kΩ). In the collector, a red LED and R1 \
               (470 Ω) hang from 12 V. The LED drops about 1.85 V. How much current flows \
               through the LED?",
        ask: Ask::Current("LED1"),
        kind: Kind::Predict,
        tolerance: 0.06,
        hint: "The base gets far more current than this load needs, so the transistor is a \
               closed switch with 0.2 V across it. The resistor has what the LED and the \
               switch leave.",
        solution: &[
            "The transistor is saturated: 0.2 V across it",
            "I = (12 V − 1.85 V − 0.2 V) / 470 Ω",
            "I = 21.2 mA",
        ],
        build: led_on_a_switch,
    },
    Problem {
        id: "mos-switch",
        topic: "MOSFETs",
        title: "A MOSFET as a switch",
        task: "5 V on the gate of the IRLZ44N switches a 100 Ω load (R1) on a 12 V supply. \
               Fully on, the MOSFET is 0.025 Ω. How much current flows through R1?",
        ask: Ask::Current("R1"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "The MOSFET's 0.025 Ω is in series with the load's 100 Ω. Does it matter?",
        solution: &[
            "The MOSFET is in series with the load: I = 12 V / (100 Ω + 0.025 Ω)",
            "It is as good as a piece of wire, and wastes only I² × 0.025 Ω, a third of a milliwatt",
            "I = 120 mA",
        ],
        build: || {
            switch_with(
                "A MOSFET as a switch",
                PartKind::nmos("IRLZ44N"),
                None,
                PartKind::Resistor {
                    ohms: 100.0,
                    watts: 5.0,
                    make: crate::doc::ResKind::Wirewound,
                },
            )
        },
    },
    Problem {
        id: "mos-heat",
        topic: "MOSFETs",
        title: "How hot is the load?",
        task: "5 V on the gate of the IRLZ44N switches a 24 Ω heater, R1, on a 12 V supply. \
               Fully on, the MOSFET is 0.025 Ω. How much power does R1 turn into heat?",
        ask: Ask::Power("R1"),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "The MOSFET is as good as a wire: nearly all 12 V stand across the heater. \
               Power is the current squared, times the resistance.",
        solution: &[
            "I = 12 V / (24 Ω + 0.025 Ω) = 0.4995 A",
            "The MOSFET itself wastes (0.4995 A)² × 0.025 Ω = 6 mW",
            "P = (0.4995 A)² × 24 Ω = 5.99 W",
        ],
        build: || {
            switch_with(
                "How hot is the load?",
                PartKind::nmos("IRLZ44N"),
                None,
                PartKind::Resistor {
                    ohms: 24.0,
                    watts: 10.0,
                    make: crate::doc::ResKind::Wirewound,
                },
            )
        },
    },
    Problem {
        id: "mos-off",
        topic: "MOSFETs",
        title: "A MOSFET that is off",
        task: "The gate of the IRLZ44N is held at ground by R2 (10 kΩ), and nothing drives \
               it. A 100 Ω load, R1, hangs from 12 V in its drain. What is the voltage at the \
               drain, measured from ground?",
        ask: Ask::Leg("Q1", 0),
        kind: Kind::Predict,
        tolerance: 0.03,
        hint: "With its gate at 0 V the MOSFET is an open switch: no current flows. How much \
               voltage does the load drop with no current through it?",
        solution: &[
            "Gate at 0 V: the MOSFET is off, and I = 0",
            "The load drops 0 A × 100 Ω = 0 V",
            "So the drain is at the full supply: V = 12 V",
        ],
        build: mosfet_held_off,
    },
    Problem {
        id: "opamp-inverting",
        topic: "Op-amps",
        title: "An inverting amplifier",
        task: "0.5 V goes into the amplifier through R1 (1 kΩ). The feedback resistor R2 is \
               10 kΩ. What is the voltage at the output of U1? Mind its sign.",
        ask: Ask::Leg("U1", 2),
        kind: Kind::Predict,
        tolerance: 0.04,
        hint: "The gain of an inverting amplifier is −R2 / R1.",
        solution: &[
            "Gain = −R2 / R1 = −10 kΩ / 1 kΩ = −10",
            "Vout = −10 × 0.5 V",
            "Vout = −5 V",
        ],
        build: || amplifier("An inverting amplifier", true, 0.5, 1000.0, 10_000.0),
    },
    Problem {
        id: "opamp-noninverting",
        topic: "Op-amps",
        title: "A non-inverting amplifier",
        task: "0.4 V goes straight to the + input of U1. R1 (1 kΩ) goes from the − input to \
               ground and R2 (4.7 kΩ) from the output back to the − input. What is the \
               voltage at the output?",
        ask: Ask::Leg("U1", 2),
        kind: Kind::Predict,
        tolerance: 0.04,
        hint: "The gain of a non-inverting amplifier is 1 + R2 / R1.",
        solution: &[
            "Gain = 1 + R2 / R1 = 1 + 4.7 kΩ / 1 kΩ = 5.7",
            "Vout = 5.7 × 0.4 V",
            "Vout = 2.28 V",
        ],
        build: || amplifier("A non-inverting amplifier", false, 0.4, 1000.0, 4700.0),
    },
    Problem {
        id: "opamp-follower",
        topic: "Op-amps",
        title: "A buffer",
        task: "R1 (22 kΩ) and R2 (10 kΩ) divide 9 V. Their middle goes to the + input of U1, \
               whose output is joined straight back to its − input. What is the voltage at \
               the output?",
        ask: Ask::Leg("U1", 2),
        kind: Kind::Predict,
        tolerance: 0.04,
        hint: "No current flows into the input of an op-amp, so the divider is not loaded. \
               And an output joined to the − input copies the + input.",
        solution: &[
            "The input takes no current: V+ = 9 V × 10 kΩ / 32 kΩ = 2.81 V",
            "The output is joined to the − input, so the gain is 1",
            "Vout = 2.81 V",
        ],
        build: buffer,
    },
    Problem {
        id: "opamp-summing",
        topic: "Op-amps",
        title: "Adding two voltages",
        task: "1 V comes in through R1 (10 kΩ) and 0.5 V through R2 (4.7 kΩ), both to the − \
               input of U1. The feedback resistor R3 is 10 kΩ. What is the voltage at the \
               output? Mind its sign.",
        ask: Ask::Leg("U1", 2),
        kind: Kind::Predict,
        tolerance: 0.04,
        hint: "Each input is amplified by the feedback resistor over its own resistor, and \
               the results add up, upside down.",
        solution: &[
            "Vout = −(1 V × 10 kΩ / 10 kΩ + 0.5 V × 10 kΩ / 4.7 kΩ)",
            "Vout = −(1 V + 1.06 V)",
            "Vout = −2.06 V",
        ],
        build: summing,
    },
    Problem {
        id: "opamp-difference",
        topic: "Op-amps",
        title: "The difference of two voltages",
        task: "1 V goes to the − input of U1 through R1 (10 kΩ), with R2 (22 kΩ) as feedback. \
               1.5 V goes to the + input through R3 (10 kΩ), with R4 (22 kΩ) from there to \
               ground. What is the voltage at the output?",
        ask: Ask::Leg("U1", 2),
        kind: Kind::Predict,
        tolerance: 0.04,
        hint: "With the two pairs of resistors the same, the output is the difference of the \
               two inputs, times R2 over R1.",
        solution: &["Vout = (V2 − V1) × R2 / R1", "Vout = (1.5 V − 1 V) × 22 kΩ / 10 kΩ", "Vout = 1.1 V"],
        build: difference,
    },
    Problem {
        id: "opamp-design",
        topic: "Op-amps",
        title: "Set the gain",
        task: "0.5 V goes into the inverting amplifier through R1 (1 kΩ). Select the feedback \
               resistor R2 and change its value until the output of U1 is −3.3 V.",
        ask: Ask::Leg("U1", 2),
        kind: Kind::Design(-3.3),
        tolerance: 0.04,
        hint: "The gain wanted is −3.3 V over 0.5 V. The feedback resistor is that many times \
               R1. Then take the nearest value that is sold: 6.2, 6.8, 7.5 kΩ.",
        solution: &[
            "Gain = −3.3 V / 0.5 V = −6.6",
            "R2 = 6.6 × 1 kΩ = 6.6 kΩ",
            "The nearest that is sold, 6.8 kΩ, gives −3.4 V",
        ],
        build: || amplifier("Set the gain", true, 0.5, 1000.0, 2200.0),
    },
];

/// Where a problem being worked on stands.
#[derive(Clone, Debug, PartialEq)]
pub enum Stage {
    /// Waiting for an answer.
    Asking,
    /// An answer was given; the circuit runs and settles before it is read.
    Checking { guess: f64, since: f64 },
    Done { guess: f64, truth: f64, right: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub problem: usize,
    /// What is typed into the answer box.
    pub answer: String,
    pub stage: Stage,
    pub hint: bool,
    /// What went wrong with the last answer, if it could not be read or was not there yet.
    pub remark: String,
    /// The answer box takes the keyboard when the problem opens.
    focus: bool,
}

/// What a typed answer says: a number, with or without its unit ("5.1 mA", "5.1m", "-5 V").
pub fn parse_answer(text: &str, unit: &str) -> Option<f64> {
    let cleaned = text.trim().replace('−', "-").replace(',', ".");
    let cleaned = cleaned.trim();
    let lower = cleaned.to_lowercase();
    let names: &[&str] = match unit {
        "A" => &["amperes", "ampere", "amps", "amp", "a"],
        "V" => &["volts", "volt", "v"],
        "W" => &["watts", "watt", "w"],
        _ => &[],
    };
    let mut number = cleaned;
    for name in names {
        if lower.ends_with(name) {
            number = cleaned[..cleaned.len() - name.len()].trim_end();
            break;
        }
    }
    if number.is_empty() {
        return None;
    }
    parse_si(number)
}

/// Kisla's face on a small tile with a rim of the given colour: she is beside what a
/// practice problem says.
fn guide(ui: &mut Ui, pose: &mascot::Pose, rim: Color32) {
    let (tile, _) = ui.allocate_exact_size(egui::vec2(38.0, 36.0), Sense::hover());
    ui.painter().rect_filled(tile, 9.0, theme::mix(Color32::from_rgb(38, 40, 52), rim, 0.2));
    mascot::portrait(
        &ui.painter().with_clip_rect(tile),
        tile.translate(egui::vec2(0.0, 2.0)),
        pose,
        1.0,
    );
    ui.painter()
        .rect_stroke(tile, 9.0, egui::Stroke::new(1.2, rim), egui::StrokeKind::Inside);
}

impl App {
    /// Whether the circuit is hidden: a prediction is still to be made.
    pub(crate) fn covered(&self) -> bool {
        self.dark
            || self.practice.as_ref().is_some_and(|session| {
                PROBLEMS[session.problem].kind == Kind::Predict && session.stage == Stage::Asking
            })
    }

    pub(crate) fn load_practice(&mut self, index: usize) {
        let Some(problem) = PROBLEMS.get(index) else {
            return;
        };
        self.path = None;
        self.load_doc((problem.build)());
        self.practice = Some(Session {
            problem: index,
            answer: String::new(),
            stage: Stage::Asking,
            hint: false,
            remark: String::new(),
            focus: true,
        });
    }

    /// What the simulation says about the quantity a problem asks for.
    fn measured(&self, ask: Ask) -> Option<f64> {
        let state_of = |name: &str| {
            let part = self.doc.parts.iter().find(|part| part.name == name)?;
            self.states.get(&part.id).map(|state| state.live)
        };
        Some(match ask {
            Ask::Current(name) => (state_of(name)?.amps[0] as f64).abs(),
            Ask::Across(name) => {
                let live = state_of(name)?;
                ((live.volts[0] - live.volts[1]) as f64).abs()
            }
            Ask::Leg(name, leg) => state_of(name)?.volts[leg] as f64,
            Ask::Into(name, leg) => (state_of(name)?.amps[leg] as f64).abs(),
            Ask::Power(name) => {
                let live = state_of(name)?;
                ((live.volts[0] - live.volts[1]) * live.amps[0]).abs() as f64
            }
        })
    }

    /// Reads the answer when the circuit has had time to settle.
    pub(crate) fn practice_tick(&mut self) {
        let Some(session) = &self.practice else {
            return;
        };
        let Stage::Checking { guess, since } = session.stage else {
            return;
        };
        if self.clock - since < 0.9 || !self.sim_live() {
            return;
        }
        let problem = &PROBLEMS[session.problem];
        let Some(truth) = self.measured(problem.ask) else {
            return;
        };
        let right = within(guess, truth, problem.tolerance);
        if right && !self.settings.solved.iter().any(|id| id == problem.id) {
            self.settings.solved.push(problem.id.to_owned());
            self.settings.save();
        }
        self.sound(if right { Sound::Solved } else { Sound::Error });
        if let Some(session) = &mut self.practice {
            session.stage = Stage::Done { guess, truth, right };
        }
    }

    /// Takes the answer that is typed in.
    fn practice_answer(&mut self) {
        let Some(session) = &self.practice else {
            return;
        };
        let problem = &PROBLEMS[session.problem];
        let unit = problem.ask.unit();
        match problem.kind {
            Kind::Predict => match parse_answer(&session.answer, unit) {
                Some(guess) => {
                    let since = self.clock;
                    if let Some(session) = &mut self.practice {
                        session.remark.clear();
                        session.stage = Stage::Checking { guess, since };
                    }
                }
                None => {
                    self.sound(Sound::Error);
                    if let Some(session) = &mut self.practice {
                        session.remark =
                            format!("Type a number, such as 5.1 m{unit} or 0.0051.");
                    }
                }
            },
            Kind::Design(target) => {
                let Some(truth) = self.measured(problem.ask) else {
                    return;
                };
                let right = within(truth, target, problem.tolerance);
                if right {
                    if !self.settings.solved.iter().any(|id| id == problem.id) {
                        self.settings.solved.push(problem.id.to_owned());
                        self.settings.save();
                    }
                    self.sound(Sound::Solved);
                } else {
                    self.sound(Sound::Error);
                }
                if let Some(session) = &mut self.practice {
                    if right {
                        session.remark.clear();
                        session.stage = Stage::Done {
                            guess: truth,
                            truth,
                            right,
                        };
                    } else {
                        session.remark = format!(
                            "Not there yet: it is {} now, and should be {}.",
                            format_si(truth, unit),
                            format_si(target, unit)
                        );
                    }
                }
            }
        }
    }

    /// The Practice menu in the top bar: the problems by topic, the solved ones ticked.
    pub(crate) fn practice_menu(&mut self, ui: &mut Ui) {
        let solved = PROBLEMS
            .iter()
            .filter(|problem| self.settings.solved.iter().any(|id| id == problem.id))
            .count();
        let name = ui.menu_button(RichText::new("Practice").font(theme::medium(12.5)), |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.set_min_width(300.0);
            let tall = (ui.ctx().screen_rect().height() - 150.0).clamp(200.0, 620.0);
            // A menu is given four hundred points of height unless it asks for more. It is
            // asked for before anything is put into the menu: asked for afterwards, egui
            // begins again at the top, and the list was drawn over the line above it.
            ui.set_max_height(tall + 32.0);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                ui.label(
                    RichText::new(format!("{solved} of {} solved", PROBLEMS.len()))
                        .font(theme::body(11.5))
                        .color(theme::TEXT_DIM),
                );
            });
            scroll::plain_bar(ui);
            let out = egui::ScrollArea::vertical().max_height(tall).show(ui, |ui| {
                let mut topic = "";
                for (index, problem) in PROBLEMS.iter().enumerate() {
                    if problem.topic != topic {
                        topic = problem.topic;
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(topic)
                                    .font(theme::body(11.5))
                                    .color(theme::TEXT_FAINT),
                            );
                        });
                        ui.add_space(2.0);
                    }
                    let done = self.settings.solved.iter().any(|id| id == problem.id);
                    let icon = if done { Icon::Check } else { Icon::Target };
                    if icons::menu_row(ui, icon, problem.title, "") {
                        ui.close_menu();
                        self.request(Leaving::Practice(index));
                    }
                }
                ui.add_space(4.0);
            });
            scroll::more(ui, &out, theme::PANEL_RAISED, self.clock);
            ui.add_space(2.0);
        })
        .response
        .on_hover_text("Problems to work out by hand, then check against the circuit");
        self.spot("practice-menu", name.rect);
    }

    /// The problem being worked on, at the top of the panel on the right. Returns whether
    /// the part under it may be shown as well: not while a prediction is still to be made.
    pub(crate) fn practice_panel(&mut self, ui: &mut Ui) -> bool {
        let Some(session) = self.practice.clone() else {
            return true;
        };
        let problem = &PROBLEMS[session.problem];
        let unit = problem.ask.unit();
        let clock = self.clock;
        let mut answer = session.answer.clone();
        let mut submit = false;
        let mut retry = false;
        let mut next = false;
        let mut leave = false;
        let mut hint = session.hint;
        let mut focus = session.focus;
        // Where the box for the answer is: a lesson points at it, and a script clicks it.
        let mut answer_place = None;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), Sense::hover());
            icons::paint(ui.painter(), rect, Icon::Target, theme::TEXT_DIM);
            // Told to wrap: in a row a label is one line however long, and a topic with a
            // long name would run out of the panel and widen everything under it.
            ui.add(
                egui::Label::new(
                    RichText::new(format!(
                        "Practice  ·  {}  ·  {} of {}",
                        problem.topic,
                        session.problem + 1,
                        PROBLEMS.len()
                    ))
                    .font(theme::body(11.5))
                    .color(theme::TEXT_DIM),
                )
                .wrap(),
            );
        });
        ui.add_space(2.0);
        ui.label(
            RichText::new(problem.title)
                .font(theme::heading(20.0))
                .color(Color32::WHITE),
        );
        ui.add_space(2.0);
        ui.label(
            RichText::new(problem.task)
                .font(theme::body(12.5))
                .line_height(Some(18.0))
                .color(theme::TEXT),
        );
        // Two lessons for whoever is stuck: one works a problem like this out, with other
        // numbers, and the other explains the idea it rests on.
        if let Some(lesson) = crate::tour::lesson_for_problem(problem.id) {
            ui.add_space(6.0);
            self.lesson_link(ui, lesson, "Show me one like it, solved");
        }
        if let Some(lesson) = crate::tour::lesson_for_topic(problem.topic) {
            ui.add_space(4.0);
            self.lesson_link(ui, lesson, "The idea behind it");
        }
        ui.add_space(8.0);

        match &session.stage {
            Stage::Asking => {
                if problem.kind == Kind::Predict {
                    ui.label(
                        RichText::new(
                            "The circuit is switched off until you answer. Work it out, then \
                             see whether the circuit agrees.",
                        )
                        .font(theme::body(12.0))
                        .line_height(Some(17.0))
                        .color(theme::TEXT_DIM),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let field = ui.add(
                            egui::TextEdit::singleline(&mut answer)
                                .hint_text(format!("Your answer, in {unit}"))
                                .font(theme::mono_medium(13.0))
                                .desired_width(150.0)
                                .margin(egui::Margin::symmetric(10, 7)),
                        );
                        answer_place = Some(field.rect);
                        if focus {
                            field.request_focus();
                            focus = false;
                        }
                        if field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                            submit = true;
                        }
                        if primary(ui, "Check").clicked() {
                            submit = true;
                        }
                    });
                } else {
                    ui.label(
                        RichText::new(
                            "Click a part to change it. When you think it is right, check.",
                        )
                        .font(theme::body(12.0))
                        .color(theme::TEXT_DIM),
                    );
                    ui.add_space(6.0);
                    if primary(ui, "Check my circuit").clicked() {
                        submit = true;
                    }
                }
                if !session.remark.is_empty() {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(&session.remark)
                            .font(theme::body(12.0))
                            .color(theme::ORANGE),
                    );
                }
                ui.add_space(6.0);
                if hint {
                    Frame::new()
                        .fill(theme::PANEL_RAISED)
                        .corner_radius(10.0)
                        .inner_margin(Margin::symmetric(12, 9))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal_top(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                let (rect, _) =
                                    ui.allocate_exact_size(egui::vec2(14.0, 16.0), Sense::hover());
                                icons::paint(ui.painter(), rect, Icon::Hint, theme::TEXT_DIM);
                                // Told to wrap: beside something else in a row, a label
                                // is one line however long it is, and the hint ran out of
                                // the panel after its first forty letters.
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(problem.hint)
                                            .font(theme::body(12.0))
                                            .line_height(Some(17.0))
                                            .color(theme::TEXT),
                                    )
                                    .wrap(),
                                );
                            });
                        });
                } else if ui
                    .add(egui::Button::new(RichText::new("Give me a hint").font(theme::medium(12.0))))
                    .clicked()
                {
                    hint = true;
                }
            }
            Stage::Checking { guess, .. } => {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    // Kisla watches the circuit come on, as curious as whoever answered.
                    guide(ui, &mascot::Act::Wow.pose(clock), theme::GOLD);
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "You said {}. Switching the circuit on...",
                                format_si(*guess, unit)
                            ))
                            .font(theme::body(12.5))
                            .color(theme::TEXT),
                        )
                        .wrap(),
                    );
                });
            }
            Stage::Done { guess, truth, right } => {
                let (icon, color, verdict) = if *right {
                    (Icon::Check, theme::GREEN, "Right.")
                } else {
                    (Icon::Close, theme::ORANGE, "Not quite.")
                };
                Frame::new()
                    .fill(theme::PANEL_RAISED)
                    .corner_radius(10.0)
                    .inner_margin(Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            let (rect, _) =
                                ui.allocate_exact_size(egui::vec2(22.0, 22.0), Sense::hover());
                            ui.painter().circle_filled(rect.center(), 11.0, color);
                            icons::paint(ui.painter(), rect.shrink(6.0), icon, theme::CANVAS);
                            ui.label(
                                RichText::new(verdict)
                                    .font(theme::heading(17.0))
                                    .color(Color32::WHITE),
                            );
                            // Kisla cheers a right answer, and thinks a wrong one over.
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let act = if *right { mascot::Act::Cheer } else { mascot::Act::Think };
                                guide(ui, &act.pose(clock), color);
                            });
                        });
                        ui.add_space(4.0);
                        let line = if problem.kind == Kind::Predict {
                            format!(
                                "You said {}. The circuit gives {}.",
                                format_si(*guess, unit),
                                format_si(*truth, unit)
                            )
                        } else {
                            format!("The circuit is at {}.", format_si(*truth, unit))
                        };
                        ui.label(RichText::new(line).font(theme::mono(12.0)).color(theme::TEXT));
                    });
                ui.add_space(8.0);
                ui.label(
                    RichText::new("How to get there")
                        .font(theme::medium(12.5))
                        .color(theme::TEXT_DIM),
                );
                for (number, step) in problem.solution.iter().enumerate() {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.label(
                            RichText::new(format!("{}", number + 1))
                                .font(theme::mono(11.5))
                                .color(theme::TEXT_FAINT),
                        );
                        // In a column of its own, so that a long step wraps.
                        ui.vertical(|ui| {
                            ui.set_max_width(ui.available_width() - 4.0);
                            ui.label(
                                RichText::new(*step)
                                    .font(theme::body(12.5))
                                    .line_height(Some(18.0))
                                    .color(theme::TEXT),
                            );
                        });
                    });
                }
                ui.add_space(4.0);
                ui.label(
                    RichText::new(why_it_differs(&self.doc))
                        .font(theme::body(11.5))
                        .line_height(Some(16.0))
                        .color(theme::TEXT_FAINT),
                );
                ui.add_space(8.0);
                // Three buttons after a wrong answer, and the panel has room for two and
                // a half: the row goes on in a second one.
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                    if session.problem + 1 < PROBLEMS.len() && primary(ui, "Next problem").clicked() {
                        next = true;
                    }
                    if !*right
                        && ui
                            .add(egui::Button::new(RichText::new("Try again").font(theme::medium(12.5))).min_size(egui::vec2(0.0, 30.0)))
                            .clicked()
                    {
                        retry = true;
                    }
                    if ui
                        .add(egui::Button::new(RichText::new("Leave practice").font(theme::medium(12.5))).fill(Color32::TRANSPARENT).min_size(egui::vec2(0.0, 30.0)))
                        .clicked()
                    {
                        leave = true;
                    }
                });
            }
        }
        ui.add_space(6.0);

        if let Some(session) = &mut self.practice {
            session.answer = answer;
            session.hint = hint;
            session.focus = focus;
        }
        if let Some(place) = answer_place {
            // The whole box, and room round it: what a lesson lights is the place to type
            // in, not the words in it.
            self.spot("answer", place.expand2(egui::vec2(14.0, 12.0)));
        }
        if submit {
            self.practice_answer();
        }
        if retry {
            self.load_practice(session.problem);
        }
        if next {
            self.load_practice(session.problem + 1);
        }
        if leave {
            self.practice = None;
        }
        // While a prediction is open there is nothing else to show: the circuit is dark.
        !self.covered()
    }
}

/// Whether `value` is within `tolerance` of `target`, as a share of it. Near zero, where a
/// share means nothing, a small absolute room is given instead.
fn within(value: f64, target: f64, tolerance: f64) -> bool {
    (value - target).abs() <= tolerance * target.abs() + 1e-9
}

/// The button that stands out: the next thing to do.
fn primary(ui: &mut Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .font(theme::medium(12.5))
                .color(theme::CANVAS),
        )
        .fill(theme::TEXT)
        .min_size(egui::vec2(0.0, 30.0)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::netlist::{Issue, Netlist};
    use kislap_sim::{SimOptions, Simulator};

    /// The value the simulation settles at for what a problem asks.
    fn simulated(problem: &Problem) -> f64 {
        simulated_in(problem, &(problem.build)())
    }

    /// The same, in a circuit of the problem's kind: its own, or its twin with other values.
    fn simulated_in(problem: &Problem, doc: &Doc) -> f64 {
        let netlist = Netlist::build(doc);
        let open: Vec<&Issue> = netlist
            .issues
            .iter()
            .filter(|issue| matches!(issue, Issue::OpenPin { .. } | Issue::NoGround { .. }))
            .collect();
        assert!(open.is_empty(), "{}: {open:?}", problem.id);
        let mut sim = Simulator::new(&netlist.circuit, SimOptions::checked()).unwrap();
        sim.run_until(0.05, 2_000_000)
            .unwrap_or_else(|error| panic!("{}: {error}", problem.id));
        let part = |name: &str| {
            doc.parts
                .iter()
                .find(|part| part.name == name)
                .unwrap_or_else(|| panic!("{}: no part called {name}", problem.id))
        };
        let device = |name: &str| netlist.part_device[&part(name).id];
        let leg_volts = |name: &str, leg: usize| {
            let at = part(name).pin_pos(leg);
            sim.node_voltage(netlist.node_at(at).unwrap())
        };
        match problem.ask {
            Ask::Current(name) => sim.pin_current(device(name), 0).abs(),
            Ask::Into(name, leg) => sim.pin_current(device(name), leg).abs(),
            Ask::Across(name) => (leg_volts(name, 0) - leg_volts(name, 1)).abs(),
            Ask::Leg(name, leg) => leg_volts(name, leg),
            Ask::Power(name) => {
                ((leg_volts(name, 0) - leg_volts(name, 1)) * sim.pin_current(device(name), 0)).abs()
            }
        }
    }

    /// The last number written in a worked solution, with its unit: the answer by hand.
    fn by_hand(problem: &Problem) -> f64 {
        let unit = problem.ask.unit();
        let last = problem.solution.last().unwrap();
        // The answer follows the last "=" or stands at the start of the line.
        let tail = last.rsplit('=').next().unwrap().trim();
        let mut words = tail.split_whitespace();
        let number = words.next().unwrap();
        let scale = words.next().unwrap_or("");
        let scale = scale.trim_end_matches([':', ',', '.']);
        let text = format!("{number}{}", scale.strip_suffix(unit).unwrap_or(scale));
        parse_answer(&text, unit).unwrap_or_else(|| panic!("{}: cannot read {tail:?}", problem.id))
    }

    #[test]
    fn every_problem_is_answered_by_its_circuit_as_by_hand() {
        let mut ids = std::collections::HashSet::new();
        // Every one is tried, and all that are wrong are said together.
        let mut wrong = Vec::new();
        for problem in PROBLEMS {
            assert!(ids.insert(problem.id), "{} is used twice", problem.id);
            let truth = simulated(problem);
            match problem.kind {
                // The hand method lands inside the tolerance of what the circuit does.
                Kind::Predict => {
                    let hand = by_hand(problem);
                    println!("{}: by hand {hand:.5}, the circuit gives {truth:.5}: {:+.1} %", problem.id, 100.0 * (hand - truth) / truth.abs().max(1e-12));
                    if !within(hand, truth, problem.tolerance) {
                        wrong.push(format!("{}: by hand {hand}, the circuit gives {truth}", problem.id));
                    }
                }
                // A design problem does not start out solved.
                Kind::Design(target) => {
                    println!("{}: to be brought to {target}, and it starts at {truth:.5}", problem.id);
                    if within(truth, target, problem.tolerance) {
                        wrong.push(format!("{} is solved before it starts: {truth}", problem.id));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{} problems:\n{}", wrong.len(), wrong.join("\n"));
    }

    /// A number with its unit at the end of a line of working: "... = 25.1 mA".
    fn at_the_end(line: &str, unit: &str) -> Option<f64> {
        let tail = line.rsplit('=').next()?.trim();
        let mut words = tail.split_whitespace();
        let number = words.next()?;
        let scale = words.next()?.trim_end_matches([':', ',', '.']);
        let scale = scale.strip_suffix(unit)?;
        parse_answer(&format!("{number}{scale}"), unit)
    }

    #[test]
    fn every_worked_lesson_arrives_at_what_its_circuit_does() {
        use crate::figures::Figure;
        use crate::tour::{Start, TOURS};
        let mut worked = 0;
        // Every lesson is tried, and all that are wrong are said together.
        let mut wrong = Vec::new();
        for tour in TOURS {
            let Start::Like(id, values) = tour.start else {
                continue;
            };
            worked += 1;
            let problem = PROBLEMS
                .iter()
                .find(|problem| problem.id == id)
                .unwrap_or_else(|| panic!("{}: no problem called {id}", tour.id));
            // The values the lesson starts from, and those it sets on its way.
            let mut values: Vec<(String, String)> = values
                .split(';')
                .filter_map(|pair| pair.split_once('='))
                .map(|(name, value)| (name.trim().to_owned(), value.trim().to_owned()))
                .collect();
            for step in tour.steps {
                for command in crate::script::parse(step.act).unwrap() {
                    if let crate::script::Command::Set(name, value) = command {
                        values.push((name, value));
                    }
                }
            }
            let mut doc = (problem.build)();
            for (name, value) in &values {
                let part = doc
                    .parts
                    .iter_mut()
                    .find(|part| &part.name == name)
                    .unwrap_or_else(|| panic!("{}: no part called {name}", tour.id));
                let number = parse_si(value).unwrap_or_else(|| panic!("{}: {value}", tour.id));
                match &mut part.kind {
                    PartKind::Resistor { ohms, .. } => *ohms = number,
                    PartKind::Battery { volts, .. } => *volts = number,
                    other => panic!("{}: {name} is a {other:?}", tour.id),
                }
            }
            // It is not the problem itself: the answer is not given away.
            assert!(!values.is_empty(), "{} has the numbers of its problem", tour.id);
            let truth = simulated_in(problem, &doc);
            let lines = tour
                .steps
                .iter()
                .find_map(|step| match step.show {
                    Some((Figure::Sheet(lines), _)) => Some(lines),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{} has no working", tour.id));
            let hand = lines
                .iter()
                .rev()
                .find_map(|line| at_the_end(line, problem.ask.unit()))
                .unwrap_or_else(|| panic!("{}: no answer in {lines:?}", tour.id));
            if !within(hand, truth, problem.tolerance) {
                wrong.push(format!("{}: by hand {hand}, the circuit gives {truth}", tour.id));
            }
            println!("{}: by hand {hand}, the circuit gives {truth}", tour.id);
            // Every line of the working is written by one step, in order, and the lesson ends
            // by opening the problem.
            let written: Vec<u8> = tour
                .steps
                .iter()
                .filter_map(|step| step.show.map(|(_, written)| written))
                .collect();
            assert_eq!(written.len(), tour.steps.len(), "{}", tour.id);
            assert!(written.windows(2).all(|pair| pair[1] == pair[0] || pair[1] == pair[0] + 1), "{}", tour.id);
            assert_eq!(written[0], 0, "{}", tour.id);
            assert_eq!(usize::from(*written.last().unwrap()), lines.len(), "{}", tour.id);
            assert_eq!(tour.steps.last().unwrap().act, format!("practice {id}"), "{}", tour.id);
        }
        assert!(wrong.is_empty(), "{} worked lessons do not arrive at what their circuits do:\n{}", wrong.len(), wrong.join("\n"));
        // There is one for every problem.
        assert_eq!(worked, PROBLEMS.len());
        for problem in PROBLEMS {
            assert!(crate::tour::lesson_for_problem(problem.id).is_some(), "{}", problem.id);
        }
    }

    /// A problem in which the circuit is changed until something is where it should be is
    /// solved by the resistor its solution names. Every such problem is in this list.
    #[test]
    fn every_design_problem_is_solved_by_the_resistor_its_solution_names() {
        let named = [("diode-led", "R1", 330.0), ("divider-design", "R2", 20_000.0), ("opamp-design", "R2", 6800.0)];
        for problem in PROBLEMS {
            let Kind::Design(target) = problem.kind else {
                assert!(!named.iter().any(|(id, ..)| *id == problem.id), "{} is not a design problem", problem.id);
                continue;
            };
            let (_, name, ohms) = named.iter().find(|(id, ..)| *id == problem.id).unwrap_or_else(|| panic!("{}: which resistor solves it?", problem.id));
            // The solution names it, in ohms or in kilohms.
            let said = problem.solution.join(" ");
            assert!(said.contains(&format_si(*ohms, "Ω")) || said.contains(&format!("{} kΩ", ohms / 1000.0)), "{}: its solution does not name {ohms} Ω: {said}", problem.id);
            let mut doc = (problem.build)();
            let part = doc.parts.iter_mut().find(|part| part.name == *name).unwrap_or_else(|| panic!("{}: no part called {name}", problem.id));
            let PartKind::Resistor { ohms: value, .. } = &mut part.kind else {
                panic!("{}: {name} is no resistor", problem.id);
            };
            *value = *ohms;
            let truth = simulated_in(problem, &doc);
            assert!(within(truth, target, problem.tolerance), "{}: with {ohms} Ω it is {truth}, and {target} is wanted", problem.id);
            println!("{}: with {name} at {ohms} Ω it is {truth:.4}, and {target} is wanted", problem.id);
        }
    }

    #[test]
    fn answers_are_read_with_and_without_their_units() {
        let close = |text: &str, unit: &str, expected: f64| {
            let value = parse_answer(text, unit).unwrap_or_else(|| panic!("cannot read {text:?}"));
            assert!((value - expected).abs() < 1e-9 * expected.abs().max(1.0), "{text}: {value}");
        };
        close("5.45 mA", "A", 5.45e-3);
        close("5.45m", "A", 5.45e-3);
        close("0.00545", "A", 5.45e-3);
        close("5,45 mA", "A", 5.45e-3);
        close("3.84 V", "V", 3.84);
        close("-5 V", "V", -5.0);
        close("−5", "V", -5.0);
        close("245 mW", "W", 0.245);
        close("2.28 volts", "V", 2.28);
        assert!(parse_answer("", "V").is_none());
        assert!(parse_answer("V", "V").is_none());
        assert!(parse_answer("about five", "V").is_none());
        assert!(within(5.14e-3, 5.2e-3, 0.05));
        assert!(!within(4.0e-3, 5.2e-3, 0.05));
    }
}
