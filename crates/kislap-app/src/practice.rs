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
    let mut b = sheet("Fixed bias");
    b.part(supply(12.0), 0, 0, 1);
    b.part(resistor(470_000.0), 6, 0, 1);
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
        ui.menu_button(RichText::new("Practice").font(theme::medium(12.5)), |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.set_min_width(300.0);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                ui.label(
                    RichText::new(format!("{solved} of {} solved", PROBLEMS.len()))
                        .font(theme::body(11.5))
                        .color(theme::TEXT_DIM),
                );
            });
            let tall = (ui.ctx().screen_rect().height() - 150.0).clamp(200.0, 620.0);
            // A menu is given four hundred points of height unless it asks for more.
            ui.set_max_height(tall + 8.0);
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
            ui.label(
                RichText::new(format!(
                    "Practice  ·  {}  ·  {} of {}",
                    problem.topic,
                    session.problem + 1,
                    PROBLEMS.len()
                ))
                .font(theme::body(11.5))
                .color(theme::TEXT_DIM),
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
                                ui.label(
                                    RichText::new(problem.hint)
                                        .font(theme::body(12.0))
                                        .line_height(Some(17.0))
                                        .color(theme::TEXT),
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
                    RichText::new(
                        "The circuit differs a little from the hand method: a real diode does \
                         not drop exactly 0.7 V. Click any part to see its real numbers.",
                    )
                    .font(theme::body(11.5))
                    .line_height(Some(16.0))
                    .color(theme::TEXT_FAINT),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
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
        let mut sim = Simulator::new(&netlist.circuit, SimOptions::default()).unwrap();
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
        for problem in PROBLEMS {
            assert!(ids.insert(problem.id), "{} is used twice", problem.id);
            let truth = simulated(problem);
            match problem.kind {
                // The hand method lands inside the tolerance of what the circuit does.
                Kind::Predict => {
                    let hand = by_hand(problem);
                    assert!(
                        within(hand, truth, problem.tolerance),
                        "{}: by hand {hand}, the circuit gives {truth}",
                        problem.id
                    );
                }
                // A design problem does not start out solved.
                Kind::Design(target) => assert!(
                    !within(truth, target, problem.tolerance),
                    "{} is solved before it starts: {truth}",
                    problem.id
                ),
            }
        }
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
            assert!(
                within(hand, truth, problem.tolerance),
                "{}: by hand {hand}, the circuit gives {truth}",
                tour.id
            );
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
        // There is one for every problem.
        assert_eq!(worked, PROBLEMS.len());
        for problem in PROBLEMS {
            assert!(crate::tour::lesson_for_problem(problem.id).is_some(), "{}", problem.id);
        }
    }

    #[test]
    fn the_led_problem_is_solved_by_the_resistor_its_solution_names() {
        let problem = PROBLEMS.iter().find(|problem| problem.id == "diode-led").unwrap();
        let Kind::Design(target) = problem.kind else {
            panic!("not a design problem");
        };
        let mut doc = (problem.build)();
        for part in &mut doc.parts {
            if let PartKind::Resistor { ohms, .. } = &mut part.kind {
                *ohms = 330.0;
            }
        }
        let netlist = Netlist::build(&doc);
        let mut sim = Simulator::new(&netlist.circuit, SimOptions::default()).unwrap();
        sim.run_until(0.05, 2_000_000).unwrap();
        let led = doc.parts.iter().find(|part| part.name == "LED1").unwrap();
        let amps = sim.pin_current(netlist.part_device[&led.id], 0).abs();
        assert!(within(amps, target, problem.tolerance), "330 Ω gives {amps} A");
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
