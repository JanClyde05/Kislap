//! The radio bench: a radio, an antenna and what is between them, on a Smith chart.
//!
//! On the other bench a circuit works at any frequency. Here one frequency is everything.
//! The user picks a radio and an antenna, sees how much of the power comes back, and puts in
//! inductors, capacitors and cable until none does. Every part draws its own path on the
//! chart, so the chart is learnt by using it. The arithmetic is in `rf.rs`; this is the bench
//! itself and the pictures on it.

use crate::app::{App, Hint};
use crate::icons::{self, Icon};
use crate::inspector::{card, faint, formula, section_with};
use crate::mathfmt::{frac, sub, t};
use crate::rf::{self, Cx, Element, Limit, Shape as Kind, ANTENNAS, CABLES, RADIOS};
use crate::sound::Sound;
use crate::theme;
use egui::{
    Align, Align2, Color32, Frame, Layout, Margin, Painter, Pos2, Rect, RichText, Sense, Shape,
    Stroke, Ui,
};
use kislap_sim::{format_si, format_si_digits, parse_si};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

/// Which of the two benches is on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Workspace {
    Circuit,
    Radio,
}

/// A radio, an antenna and what is between them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Setup {
    pub radio: usize,
    pub mode: usize,
    pub hertz: f64,
    pub antenna: usize,
    /// From the radio to the antenna.
    pub elements: Vec<Element>,
    /// How high the antennas of both stations stand above the ground, m.
    pub height: f64,
    /// Decibels kept in hand for what the formulas do not know: walls, trees, other radios.
    pub margin: f64,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            radio: 0,
            mode: 0,
            hertz: RADIOS[0].hertz,
            antenna: 0,
            elements: Vec::new(),
            height: 1.5,
            margin: 20.0,
        }
    }
}

/// What the bench reads off a set-up.
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    /// The antenna at this frequency, Ω.
    pub load: Cx,
    /// What the radio wants to see, Ω.
    pub wanted: f64,
    pub seen: rf::Seen,
    pub swr: f64,
    /// How far down what comes back is, dB.
    pub return_loss: f64,
    /// Decibels lost between the radio and the antenna: what comes back and what the cable
    /// keeps.
    pub lost: f64,
    /// Decibels that may be lost in the air between two such stations.
    pub budget: f64,
    pub reach: rf::Reach,
}

impl Setup {
    /// The same set-up with everything inside what the tables hold: a set-up that was saved
    /// by another version may point past their ends.
    pub fn sane(mut self) -> Self {
        self.radio = self.radio.min(RADIOS.len() - 1);
        self.antenna = self.antenna.min(ANTENNAS.len() - 1);
        self.mode = self.mode.min(self.radio().modes.len() - 1);
        let (low, high) = self.radio().band;
        if !(self.hertz >= low && self.hertz <= high) {
            self.hertz = self.radio().hertz;
        }
        self.elements.retain(|element| element.size().is_finite() && element.size() >= 0.0);
        self.elements.truncate(MOST_PARTS);
        for element in &mut self.elements {
            if let Element::Line { cable, .. } = element {
                *cable = (*cable).min(CABLES.len() - 1);
            }
        }
        self.height = if self.height.is_finite() { self.height.clamp(0.1, 500.0) } else { 1.5 };
        self.margin = if self.margin.is_finite() { self.margin.clamp(0.0, 60.0) } else { 20.0 };
        self
    }

    pub fn radio(&self) -> &'static rf::Radio {
        &RADIOS[self.radio.min(RADIOS.len() - 1)]
    }

    pub fn antenna(&self) -> &'static rf::Antenna {
        &ANTENNAS[self.antenna.min(ANTENNAS.len() - 1)]
    }

    pub fn mode(&self) -> &'static rf::Mode {
        let modes = self.radio().modes;
        &modes[self.mode.min(modes.len() - 1)]
    }

    /// The antenna at a frequency. One that is cut to length is cut for the frequency in use.
    pub fn load_at(&self, hertz: f64) -> Cx {
        self.antenna().impedance(hertz, self.hertz)
    }

    pub fn reading(&self) -> Reading {
        let radio = self.radio();
        let load = self.load_at(self.hertz);
        let seen = rf::seen(&self.elements, load, self.hertz, radio.wants);
        let reflected = seen.gamma.abs();
        let lost = -10.0 * seen.delivered().max(1e-12).log10();
        // The station at the other end is the same: what this one loses on the way out, that
        // one loses on the way in.
        let budget = radio.power - 2.0 * lost + 2.0 * self.antenna().gain
            - self.mode().sensitivity
            - self.margin;
        Reading {
            load,
            wanted: radio.wants,
            seen,
            swr: rf::vswr(reflected),
            return_loss: rf::return_loss_db(reflected),
            lost,
            budget,
            reach: rf::ground_reach(budget, self.hertz, self.height, self.height),
        }
    }
}

/// No chain is longer than this: there is room for no more, and no use.
const MOST_PARTS: usize = 6;

// Where things are in the tables of `rf.rs`. A test checks that they still are.
const ESP32: usize = 0;
const NRF24: usize = 1;
const LORA_433: usize = 2;
const LORA_915: usize = 3;
const CHIP: usize = 0;
const WHIP: usize = 2;
const DIPOLE: usize = 3;
const FOLDED: usize = 4;
const YAGI_5: usize = 6;
const SPRING: usize = 8;
const MICRO_COAX: usize = 0;
const RG174: usize = 2;
const RG58: usize = 4;

/// One thing a lesson asks the user to do, and how the bench tells that it has been done.
pub struct Goal {
    pub say: &'static str,
    met: fn(&Setup) -> bool,
}

/// Something to see and something to do on the bench.
pub struct Lesson {
    pub id: &'static str,
    pub title: &'static str,
    pub task: &'static str,
    radio: usize,
    mode: usize,
    antenna: usize,
    elements: &'static [Element],
    pub goals: &'static [Goal],
}

fn matched_well(setup: &Setup) -> bool {
    setup.elements.iter().any(|element| !element.is_cable()) && setup.reading().swr <= 1.06
}

/// Every inductor and capacitor is a size that is sold, and there is at least one.
fn real_parts(setup: &Setup) -> bool {
    let mut lumped = setup.elements.iter().filter(|element| !element.is_cable()).peekable();
    lumped.peek().is_some() && lumped.all(|element| element.rounded() == *element)
}

fn cable_of(setup: &Setup) -> Option<(usize, f64)> {
    setup.elements.iter().find_map(|element| match *element {
        Element::Line { cable, metres } => Some((cable, metres)),
        _ => None,
    })
}

const MATCH_IT: Goal = Goal {
    say: "Press Match it for me",
    met: matched_well,
};
const ROUND_IT: Goal = Goal {
    say: "Press Round to real parts",
    met: |setup| real_parts(setup) && setup.reading().swr <= GOOD_SWR,
};

pub const LESSONS: &[Lesson] = &[
    Lesson {
        id: "chip",
        title: "Match a chip antenna to an ESP32-S3",
        task: "The chip wants 35 Ω at its radio pin. This antenna, on this board, is \
               28 − j22 Ω: the white dot, below the middle. Press Match it for me and watch \
               two parts walk it to the middle. Then round them to sizes that are sold.",
        radio: ESP32,
        mode: 0,
        antenna: CHIP,
        elements: &[],
        goals: &[MATCH_IT, ROUND_IT],
    },
    Lesson {
        id: "drawer",
        title: "Only the parts in the drawer",
        task: "Suppose all you have are 2.0 nH and 2.4 nH inductors. One in series already \
               brings the dot close. Change it from 2.4 nH to 2.0 nH and compare what comes \
               back: good enough is often one part.",
        radio: ESP32,
        mode: 0,
        antenna: CHIP,
        elements: &[Element::SeriesL(2.4e-9)],
        goals: &[Goal {
            say: "Change the inductor from 2.4 nH to 2 nH",
            met: |setup| matches!(setup.elements.first(), Some(Element::SeriesL(henries)) if (henries / 2.0e-9 - 1.0).abs() < 0.02),
        }],
    },
    Lesson {
        id: "lora",
        title: "LoRa and its little coil antenna",
        task: "The spring sold with 433 MHz LoRa modules is not 50 Ω. Match it and watch \
               the reach grow. Then set the radio from SF7 to SF12: it sends more slowly and \
               hears signals twenty times weaker.",
        radio: LORA_433,
        mode: 0,
        antenna: SPRING,
        elements: &[],
        goals: &[
            MATCH_IT,
            Goal {
                say: "Set the radio to SF12, the farthest",
                met: |setup| setup.mode == 2,
            },
        ],
    },
    Lesson {
        id: "cable",
        title: "A dipole at the end of a cable",
        task: "Drag the cable's dot round the chart, or change its length. What comes back \
               hardly changes: the dot only runs round the middle. But every metre takes its \
               share of the power.",
        radio: LORA_433,
        mode: 0,
        antenna: DIPOLE,
        elements: &[Element::Line {
            cable: RG58,
            metres: 2.0,
        }],
        goals: &[
            Goal {
                say: "Drag the cable's dot, or change its length",
                met: |setup| cable_of(setup).is_some_and(|(_, metres)| (metres - 2.0).abs() > 0.03),
            },
            Goal {
                say: "Make the cable 10 m long and see what is left",
                met: |setup| cable_of(setup).is_some_and(|(_, metres)| metres >= 9.5),
            },
        ],
    },
    Lesson {
        id: "swr",
        title: "When a good SWR lies",
        task: "A Yagi on ten metres of thin cable. The SWR is close to 1, and yet a tenth \
               of the power reaches the antenna: the cable swallows the wave and its echo. \
               Change the cable to LMR-400 and look again.",
        radio: LORA_915,
        mode: 0,
        antenna: YAGI_5,
        elements: &[Element::Line {
            cable: RG174,
            metres: 10.0,
        }],
        goals: &[
            Goal {
                say: "Change the cable to LMR-400",
                met: |setup| cable_of(setup).is_some_and(|(cable, _)| CABLES[cable].name == "LMR-400"),
            },
            MATCH_IT,
        ],
    },
    Lesson {
        id: "nrf",
        title: "One milliwatt: the nRF24L01+",
        task: "A quarter-wave wire on a radio that wants 50 Ω: not matched, and good enough. \
               Find how far a thousandth of a watt goes, and why the slowest setting goes \
               furthest.",
        radio: NRF24,
        mode: 2,
        antenna: WHIP,
        elements: &[],
        goals: &[
            Goal {
                say: "Set the radio to 250 kbit/s, the slowest",
                met: |setup| setup.mode == 0,
            },
            Goal {
                say: "Give it a Yagi-Uda antenna instead",
                met: |setup| matches!(setup.antenna().shape, Kind::Yagi(_)),
            },
        ],
    },
    Lesson {
        id: "folded",
        title: "A folded dipole: six times too much",
        task: "A folded dipole is about 290 Ω, six times what this radio wants, and half the \
               power comes back. Match it, and look at the curve at the bottom: the further \
               from its frequency, the more comes back. A match is made for one frequency.",
        radio: LORA_433,
        mode: 0,
        antenna: FOLDED,
        elements: &[],
        goals: &[MATCH_IT, ROUND_IT],
    },
];

/// The bench and what it remembers between frames.
pub struct Bench {
    pub setup: Setup,
    pub lesson: Option<usize>,
    undo: Vec<Setup>,
    redo: Vec<Setup>,
    /// How often a match was asked for in a row: the second time gives the other answer.
    asked: usize,
    /// When the path on the chart last began to be drawn, by the application's clock.
    drawn: f64,
    /// When the bench came on to the screen: it fades in.
    opened: f64,
    /// The dots of the chart on the screen, from the radio's end to the antenna itself: for
    /// a script to find them.
    pub dots: Vec<Pos2>,
    /// Sounds to make, once the frame is drawn, and things to say.
    heard: Vec<Sound>,
    told: Vec<String>,
    /// Places of the bench that a lesson or a script may point at, and where they are.
    spots: Vec<(&'static str, Rect)>,
    /// Whether the bench shows everything it has, or only what a first look needs.
    pub detail: bool,
    /// How many of the lesson's goals were met a frame ago: one more is heard.
    met: usize,
    /// A lesson to watch that was asked for on the bench, by its name.
    wants: Option<&'static str>,
    /// Whether the match was a good one a frame ago: getting there is heard, once.
    was_good: bool,
    /// Matching by hand: the parts to add stand ready as buttons, and the chart shows which
    /// way each would move the dot and where to walk it.
    pub hand: bool,
    /// Only sizes that are sold: every part snaps to the nearest one.
    pub real: bool,
    /// What is in the middle: the chart, or the board and its antenna in space.
    pub view: BenchView,
    /// When the middle last changed from the one to the other.
    pub opened_view: f64,
    /// In space: whether the waves leaving the antenna are drawn, and the cloud round it.
    pub waves: bool,
    pub cloud: bool,
    /// What is to be done is folded away, to leave the room to the chain.
    pub task_folded: bool,
    /// The key beside the chart is folded away.
    pub key_folded: bool,
    /// When the match last became a good one, by the application's clock: the chart
    /// celebrates it for a moment, and Kisla is told.
    pub matched_at: Option<f64>,
    /// Parts have just been put in: the panel on the left is to scroll to them, and when
    /// that was, for them to be lit for a moment.
    show_parts: bool,
    parts_put: f64,
}

/// What the middle of the bench shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchView {
    /// The Smith chart.
    Chart,
    /// The board, its parts and its antenna as things, with where the antenna sends.
    Space,
}

impl Default for Bench {
    fn default() -> Self {
        let mut bench = Self {
            setup: Setup::default(),
            lesson: None,
            undo: Vec::new(),
            redo: Vec::new(),
            asked: 0,
            drawn: 0.0,
            opened: 0.0,
            dots: Vec::new(),
            heard: Vec::new(),
            told: Vec::new(),
            spots: Vec::new(),
            detail: false,
            met: 0,
            wants: None,
            was_good: false,
            hand: false,
            real: false,
            view: BenchView::Chart,
            opened_view: 0.0,
            waves: true,
            cloud: true,
            task_folded: false,
            key_folded: false,
            matched_at: None,
            show_parts: false,
            parts_put: -10.0,
        };
        bench.load(0, 0.0);
        bench
    }
}

impl Bench {
    /// Sets the bench up for a lesson.
    pub fn load(&mut self, index: usize, clock: f64) {
        let index = index.min(LESSONS.len() - 1);
        let lesson = &LESSONS[index];
        self.setup = Setup {
            radio: lesson.radio,
            mode: lesson.mode,
            hertz: RADIOS[lesson.radio].hertz,
            antenna: lesson.antenna,
            elements: lesson.elements.to_vec(),
            ..Setup::default()
        };
        self.lesson = Some(index);
        self.undo.clear();
        self.redo.clear();
        self.asked = 0;
        self.drawn = clock;
        self.was_good = self.setup.reading().swr <= GOOD_SWR;
        self.met = lesson.goals.iter().filter(|goal| (goal.met)(&self.setup)).count();
    }

    /// Puts back a set-up from an earlier day.
    pub fn restore(&mut self, setup: Setup, clock: f64) {
        self.setup = setup.sane();
        self.lesson = None;
        self.undo.clear();
        self.redo.clear();
        self.asked = 0;
        self.drawn = clock;
        self.was_good = self.setup.reading().swr <= GOOD_SWR;
    }

    /// Draws the path on the chart once more, part by part.
    pub fn replay(&mut self, clock: f64) {
        self.drawn = clock;
    }

    /// Does what a script or a lesson asks of the bench: `mode 2`, `add coil`.
    pub fn ask(&mut self, key: &str, value: &str, clock: f64) {
        match key {
            "mode" => {
                if let Ok(mode) = value.parse::<usize>() {
                    self.remember();
                    self.setup.mode = mode.min(self.setup.radio().modes.len() - 1);
                }
            }
            "add" => {
                let kind = match value {
                    "coil" => Element::SeriesL(0.0),
                    "capacitor" => Element::SeriesC(0.0),
                    "coil-to-ground" => Element::ShuntL(0.0),
                    "capacitor-to-ground" => Element::ShuntC(0.0),
                    _ => Element::Line { cable: 0, metres: 0.0 },
                };
                if self.add(kind, clock) {
                    self.heard.push(Sound::Place);
                }
            }
            "hand" => self.hand = value != "off",
            "real" => self.real = value != "off",
            "view" => {
                self.view = if value == "3d" { BenchView::Space } else { BenchView::Chart };
                self.opened_view = clock;
            }
            "antenna" => {
                if let Ok(antenna) = value.parse::<usize>() {
                    self.remember();
                    self.setup.antenna = antenna.min(ANTENNAS.len() - 1);
                    self.drawn = clock;
                }
            }
            "size" => {
                let size = value.split_once('=').and_then(|(index, size)| {
                    Some((index.trim().parse::<usize>().ok()?, parse_si(size.trim())?))
                });
                match size {
                    Some((index, size)) if index < self.setup.elements.len() && size > 0.0 => {
                        self.remember();
                        self.setup.elements[index] = self.setup.elements[index].with_size(size);
                        self.asked = 0;
                    }
                    _ => eprintln!("the bench cannot make a part `{value}`"),
                }
            }
            "waves" => self.waves = value != "off",
            "cloud" => self.cloud = value != "off",
            "lesson" => match LESSONS.iter().position(|lesson| lesson.id == value) {
                Some(index) => self.load(index, clock),
                None => eprintln!("the bench has no exercise called `{value}`"),
            },
            other => eprintln!("the bench does not know `{other}`"),
        }
    }

    /// With only sizes that are sold, every part is the nearest such size.
    pub fn snap(&mut self) {
        if self.real {
            for element in &mut self.setup.elements {
                *element = element.rounded();
            }
        }
    }

    /// Remembers the set-up as it is, so that the next change can be undone.
    fn remember(&mut self) {
        if self.undo.last() != Some(&self.setup) {
            self.undo.push(self.setup.clone());
            if self.undo.len() > 100 {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
    }

    pub fn undo(&mut self) -> bool {
        // A change that was remembered and then came to nothing is skipped.
        while self.undo.last() == Some(&self.setup) {
            self.undo.pop();
        }
        let Some(previous) = self.undo.pop() else {
            return false;
        };
        self.redo.push(std::mem::replace(&mut self.setup, previous));
        self.asked = 0;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo.push(std::mem::replace(&mut self.setup, next));
        self.asked = 0;
        true
    }

    /// Puts in the parts that match the antenna to the radio, in place of whatever parts
    /// there are. Asked again, it gives the other answer. Returns whether anything changed.
    pub fn match_it(&mut self, clock: f64) -> bool {
        let setup = &self.setup;
        let Some(chain) = rf::matched(
            &setup.elements,
            setup.load_at(setup.hertz),
            setup.radio().wants,
            setup.hertz,
            self.asked,
        ) else {
            return false;
        };
        self.remember();
        self.setup.elements = chain;
        self.asked += 1;
        self.drawn = clock;
        self.show_parts = true;
        self.parts_put = clock;
        true
    }

    /// Rounds every part to a size that is sold.
    pub fn round(&mut self) -> bool {
        let rounded: Vec<Element> = self.setup.elements.iter().map(Element::rounded).collect();
        if rounded == self.setup.elements {
            return false;
        }
        self.remember();
        self.setup.elements = rounded;
        self.asked = 0;
        true
    }

    /// Takes every part out that is not a cable.
    pub fn clear(&mut self, clock: f64) -> bool {
        if !self.setup.elements.iter().any(|element| !element.is_cable()) {
            return false;
        }
        self.remember();
        self.setup.elements.retain(Element::is_cable);
        self.asked = 0;
        self.drawn = clock;
        true
    }

    /// Puts a new part in next to the radio, of a size that does something at this
    /// frequency.
    pub fn add(&mut self, kind: Element, clock: f64) -> bool {
        if self.setup.elements.len() >= MOST_PARTS {
            return false;
        }
        let hertz = self.setup.hertz;
        let omega = std::f64::consts::TAU * hertz;
        // As much reactance as the radio wants resistance: a part that moves the dot a good
        // way without throwing it to the edge.
        let ohms = self.setup.radio().wants;
        let element = match kind {
            Element::SeriesL(_) => Element::SeriesL(ohms / omega).rounded(),
            Element::ShuntL(_) => Element::ShuntL(ohms / omega).rounded(),
            Element::SeriesC(_) => Element::SeriesC(1.0 / (omega * ohms)).rounded(),
            Element::ShuntC(_) => Element::ShuntC(1.0 / (omega * ohms)).rounded(),
            // The hair-thin cable of a small board, or a couple of metres up to an antenna.
            Element::Line { .. } if hertz > 1.5e9 => Element::Line {
                cable: MICRO_COAX,
                metres: 0.1,
            },
            Element::Line { .. } => Element::Line {
                cable: RG58,
                metres: 2.0,
            },
        };
        self.remember();
        self.setup.elements.insert(0, element);
        self.asked = 0;
        self.drawn = clock;
        self.show_parts = true;
        self.parts_put = clock;
        true
    }
}

/// A standing-wave ratio of two or less is good enough for most uses: 89 % or more goes in.
const GOOD_SWR: f64 = 2.0;

/// The colours of the paths the parts draw. A part keeps its colour while others are added
/// at the radio's end: they are counted from the antenna.
const PATHS: [Color32; 5] = [
    Color32::from_rgb(56, 189, 248),
    Color32::from_rgb(244, 114, 182),
    Color32::from_rgb(74, 222, 128),
    Color32::from_rgb(167, 139, 250),
    Color32::from_rgb(251, 146, 60),
];

fn path_color(index: usize, count: usize) -> Color32 {
    PATHS[(count - 1 - index.min(count - 1)) % PATHS.len()]
}

/// A number with three figures that count: 7.12, 35.0, 292.
fn figures(value: f64) -> String {
    let size = value.abs();
    if size >= 9999.5 {
        format_si(value, "").trim().to_owned()
    } else if size >= 99.95 {
        format!("{value:.0}")
    } else if size >= 9.995 {
        format!("{value:.1}")
    } else {
        format!("{value:.2}")
    }
}

/// An impedance as it is written: 28.0 − j22.0 Ω.
pub fn ohms(z: Cx) -> String {
    if !z.is_finite() {
        return "-- Ω".to_owned();
    }
    if z.im.abs() < 0.05 {
        return format!("{} Ω", figures(z.re));
    }
    let sign = if z.im < 0.0 { '−' } else { '+' };
    format!("{} {sign} j{} Ω", figures(z.re), figures(z.im.abs()))
}

/// A share as a percentage, with a decimal only where it says something.
fn percent(share: f64) -> String {
    let value = 100.0 * share.clamp(0.0, 1.0);
    if value >= 99.95 {
        "100 %".to_owned()
    } else if value >= 9.95 {
        format!("{value:.0} %")
    } else if value >= 0.095 {
        format!("{value:.1} %")
    } else if value >= 0.0095 {
        format!("{value:.2} %")
    } else {
        "0 %".to_owned()
    }
}

/// A distance, as roughly as it is known: two figures.
fn distance(metres: f64) -> String {
    if !metres.is_finite() || metres < 0.5 {
        return "less than a metre".to_owned();
    }
    let step = 10f64.powf(metres.log10().floor() - 1.0);
    let rounded = (metres / step).round() * step;
    if rounded >= 1000.0 {
        format!("{} km", figures_short(rounded / 1000.0))
    } else {
        format!("{} m", figures_short(rounded))
    }
}

/// A number without decimals it does not need: 2.8, 12, 500.
fn figures_short(value: f64) -> String {
    if value >= 10.0 {
        format!("{value:.0}")
    } else {
        let text = format!("{value:.1}");
        text.strip_suffix(".0").map(str::to_owned).unwrap_or(text)
    }
}

/// A length of cable, as people say it: 31 mm, 2 m.
fn format_metres(metres: f64) -> String {
    if metres.abs() < 0.9995 {
        format!("{} mm", figures_short((metres * 1000.0).round()))
    } else {
        let text = format!("{metres:.2}");
        let text = text.trim_end_matches('0').trim_end_matches('.');
        format!("{text} m")
    }
}

/// How big a part is, as it is written beside it: 2.4 nH, 1.5 pF, 31 mm of cable.
pub(crate) fn size_text(element: &Element) -> String {
    match element {
        Element::Line { metres, .. } => format_metres(*metres),
        other => format_si(other.size(), other.unit()),
    }
}

/// A length of cable, for a label elsewhere.
pub(crate) fn length_text(metres: f64) -> String {
    format_metres(metres)
}

/// Reads a length of cable: `2`, `2 m`, `31 mm`, `30 cm`. A bare number is metres.
fn parse_metres(text: &str) -> Option<f64> {
    let text = text.trim().to_lowercase();
    let (number, scale) = if let Some(number) = text.strip_suffix("mm") {
        (number, 1e-3)
    } else if let Some(number) = text.strip_suffix("cm") {
        (number, 1e-2)
    } else if let Some(number) = text.strip_suffix("km") {
        (number, 1e3)
    } else if let Some(number) = text.strip_suffix('m') {
        (number, 1.0)
    } else {
        (text.as_str(), 1.0)
    };
    number.trim().replace(',', ".").parse::<f64>().ok().map(|value| value * scale)
}

/// Power in watts for a level in dBm.
fn watts(dbm: f64) -> f64 {
    1e-3 * 10f64.powf(dbm / 10.0)
}

/// A part as a schematic draws it: in the path of the signal, or from the path to ground.
fn element_glyph(painter: &Painter, rect: Rect, element: &Element, color: Color32) {
    let center = rect.center();
    let scale = rect.height() / 30.0;
    let at = |x: f32, y: f32| Pos2::new(center.x + x * scale, center.y + y * scale);
    let stroke = Stroke::new(1.4, color);
    let line = |points: &[(f32, f32)]| {
        painter.add(Shape::line(
            points.iter().map(|&(x, y)| at(x, y)).collect(),
            stroke,
        ));
    };
    let arc = |cx: f32, cy: f32, radius: f32, start: f32, end: f32| {
        let points: Vec<Pos2> = (0..=10)
            .map(|step| {
                let angle = (start + (end - start) * step as f32 / 10.0).to_radians();
                at(cx + radius * angle.cos(), cy + radius * angle.sin())
            })
            .collect();
        painter.add(Shape::line(points, stroke));
    };
    let ground = |y: f32| {
        line(&[(-5.4, y), (5.4, y)]);
        line(&[(-3.2, y + 2.8), (3.2, y + 2.8)]);
        line(&[(-1.1, y + 5.6), (1.1, y + 5.6)]);
    };
    match element {
        Element::SeriesL(_) => {
            line(&[(-18.0, 2.0), (-10.5, 2.0)]);
            for bump in 0..3 {
                arc(-7.0 + 7.0 * bump as f32, 2.0, 3.5, 180.0, 360.0);
            }
            line(&[(10.5, 2.0), (18.0, 2.0)]);
        }
        Element::SeriesC(_) => {
            line(&[(-18.0, 0.0), (-2.6, 0.0)]);
            line(&[(-2.6, -7.5), (-2.6, 7.5)]);
            line(&[(2.6, -7.5), (2.6, 7.5)]);
            line(&[(2.6, 0.0), (18.0, 0.0)]);
        }
        Element::ShuntC(_) => {
            line(&[(-18.0, -13.0), (18.0, -13.0)]);
            line(&[(0.0, -13.0), (0.0, -7.2)]);
            line(&[(-8.0, -7.2), (8.0, -7.2)]);
            line(&[(-8.0, -2.4), (8.0, -2.4)]);
            line(&[(0.0, -2.4), (0.0, 6.4)]);
            ground(6.4);
        }
        Element::ShuntL(_) => {
            line(&[(-18.0, -13.0), (18.0, -13.0)]);
            line(&[(0.0, -13.0), (0.0, -10.2)]);
            for bump in 0..3 {
                arc(0.0, -8.0 + 4.4 * bump as f32, 2.2, -90.0, 90.0);
            }
            line(&[(0.0, 3.0), (0.0, 6.4)]);
            ground(6.4);
        }
        Element::Line { .. } => {
            // The jacket of a cable, and the wire that comes out of both its ends.
            line(&[(-18.0, 0.0), (-11.0, 0.0)]);
            line(&[(11.0, 0.0), (18.0, 0.0)]);
            painter.rect_stroke(
                Rect::from_min_max(at(-11.0, -4.6), at(11.0, 4.6)),
                4.6 * scale,
                stroke,
                egui::StrokeKind::Middle,
            );
            for slash in [-5.0, 0.0, 5.0] {
                line(&[(slash - 1.6, 2.4), (slash + 1.6, -2.4)]);
            }
        }
    }
}

/// An antenna, drawn so that its kind is known at a glance.
fn antenna_picture(painter: &Painter, rect: Rect, kind: Kind, color: Color32) {
    let center = rect.center();
    let unit = rect.width().min(rect.height()) / 20.0;
    let at = |x: f32, y: f32| Pos2::new(center.x + x * unit, center.y + y * unit);
    let stroke = Stroke::new((1.5 * unit).clamp(1.2, 1.8), color);
    let line = |points: &[(f32, f32)]| {
        painter.add(Shape::line(
            points.iter().map(|&(x, y)| at(x, y)).collect(),
            stroke,
        ));
    };
    match kind {
        Kind::Chip => {
            // A corner of a board, the chip at its edge and the trace that feeds it.
            line(&[(-9.0, 9.0), (-9.0, -1.0), (9.0, -1.0), (9.0, 9.0)]);
            painter.rect_filled(Rect::from_min_max(at(-4.2, -7.4), at(4.2, -4.0)), 1.0, color);
            line(&[(0.0, -4.0), (0.0, 3.0), (-5.0, 3.0), (-5.0, 9.0)]);
        }
        Kind::Whip => {
            line(&[(0.0, -9.0), (0.0, 5.5)]);
            line(&[(-8.5, 5.5), (8.5, 5.5)]);
            for hatch in [-6.0, -2.0, 2.0, 6.0] {
                line(&[(hatch, 5.5), (hatch - 2.0, 8.5)]);
            }
        }
        Kind::Dipole => {
            line(&[(-9.0, -4.0), (-1.2, -4.0), (-1.2, 8.0)]);
            line(&[(9.0, -4.0), (1.2, -4.0), (1.2, 8.0)]);
        }
        Kind::Folded => {
            line(&[
                (-1.2, 8.0),
                (-1.2, -2.0),
                (-7.0, -2.0),
                (-9.0, -4.0),
                (-9.0, -5.0),
                (-7.0, -7.0),
                (7.0, -7.0),
                (9.0, -5.0),
                (9.0, -4.0),
                (7.0, -2.0),
                (1.2, -2.0),
                (1.2, 8.0),
            ]);
        }
        Kind::Yagi(count) => {
            // The boom, and across it the reflector, the fed element and the directors, each
            // shorter than the one behind it.
            line(&[(-9.0, 0.0), (9.0, 0.0)]);
            let count = count.clamp(3, 6);
            for element in 0..count {
                let x = -8.0 + 16.0 * element as f32 / (count - 1) as f32;
                let half = if element == 0 { 8.5 } else { 7.6 - 0.9 * element as f32 };
                line(&[(x, -half), (x, half)]);
                if element == 1 {
                    painter.circle_filled(at(x, 0.0), 1.9 * unit, color);
                }
            }
        }
        Kind::Trace => {
            // An inverted F: the arm, the leg to ground and the leg that feeds it.
            line(&[(-9.0, 7.0), (9.0, 7.0)]);
            line(&[(-6.0, 7.0), (-6.0, -5.0), (8.5, -5.0)]);
            line(&[(-0.5, -5.0), (-0.5, 3.6)]);
            painter.circle_stroke(at(-0.5, 5.2), 1.5 * unit, stroke);
        }
        Kind::Coil => {
            let mut points = vec![(0.0, 9.0), (0.0, 6.0)];
            for turn in 0..7 {
                let y = 6.0 - 2.0 * (turn as f32 + 0.5);
                points.push((if turn % 2 == 0 { 4.0 } else { -4.0 }, y));
            }
            points.push((0.0, -9.0));
            line(&points);
        }
        Kind::Load => {
            line(&[(-9.5, 0.0), (-6.0, 0.0)]);
            line(&[
                (-6.0, 0.0),
                (-4.5, -4.0),
                (-1.5, 4.0),
                (1.5, -4.0),
                (4.5, 4.0),
                (6.0, 0.0),
            ]);
            line(&[(6.0, 0.0), (9.5, 0.0), (9.5, 6.0)]);
            line(&[(6.5, 6.0), (12.0, 6.0)]);
        }
    }
}

/// The heading of one of the numbered parts of the bench: its number on a disc of gold,
/// its sign and its name. They are numbered in the order they are used: what to do, the
/// chain from the radio to the antenna, the match. `extra` is drawn at its right end.
fn numbered(ui: &mut Ui, number: u8, icon: Icon, title: &str, extra: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 7.0;
        let (disc, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::hover());
        ui.painter().circle_filled(disc.center(), 9.0, theme::GOLD);
        ui.painter().text(
            disc.center(),
            Align2::CENTER_CENTER,
            number.to_string(),
            theme::mono_medium(11.0),
            theme::CANVAS,
        );
        let (sign, _) = ui.allocate_exact_size(egui::vec2(14.0, 18.0), Sense::hover());
        icons::paint(ui.painter(), sign.shrink2(egui::vec2(0.0, 2.0)), icon, theme::TEXT_DIM);
        ui.label(RichText::new(title).font(theme::medium(13.0)).color(Color32::WHITE));
        ui.with_layout(Layout::right_to_left(Align::Center), extra);
    });
    ui.add_space(3.0);
}

/// What joins two cards of the chain: a short line down, with a light that runs along it
/// from the radio towards the antenna, as the power does.
fn joint(ui: &mut Ui, clock: f64) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 12.0), Sense::hover());
    let x = rect.left() + 30.0;
    ui.painter().line_segment(
        [Pos2::new(x, rect.top() - 3.0), Pos2::new(x, rect.bottom() + 3.0)],
        Stroke::new(1.5, theme::BORDER),
    );
    let run = (clock * 0.9).fract() as f32;
    ui.painter().circle_filled(
        Pos2::new(x, rect.top() - 3.0 + run * (rect.height() + 6.0)),
        2.2,
        theme::with_alpha(theme::GOLD, (run * std::f32::consts::PI).sin()),
    );
}

/// A surface for a group of controls.
fn block(ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(theme::PANEL_RAISED)
        .corner_radius(10.0)
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            body(ui);
        });
}

/// A small dark square with a picture in it.
fn tile(ui: &mut Ui, size: f32, draw: impl FnOnce(&Painter, Rect)) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    ui.painter().rect_filled(rect, 9.0, theme::PANEL);
    draw(ui.painter(), rect);
}

pub(crate) fn small(text: impl Into<String>) -> RichText {
    RichText::new(text.into())
        .font(theme::body(11.5))
        .color(theme::TEXT_DIM)
}

/// A button that opens the lessons to watch about something on the bench.
fn lessons_button(ui: &mut Ui, bench: &mut Bench, label: &str, lessons: &[usize]) {
    if lessons.is_empty() {
        return;
    }
    let words = ui.painter().layout_no_wrap(
        format!("{label}  ·  {}", lessons.len()),
        theme::medium(11.0),
        Color32::WHITE,
    );
    let size = egui::vec2(words.size().x + 32.0, 24.0);
    let button = egui::Button::new("").min_size(size).fill(theme::PANEL_RAISED).corner_radius(12.0);
    let mut chosen = None;
    let place = egui::menu::menu_custom_button(ui, button, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(small("Kislap shows you, with drawings and a voice"));
        for index in lessons {
            let Some(tour) = crate::tour::TOURS.get(*index) else {
                continue;
            };
            let (rect, response) = ui.allocate_exact_size(egui::vec2(360.0, 44.0), Sense::click());
            let hover = ui.ctx().animate_bool(response.id, response.hovered());
            ui.painter().rect_filled(rect, 8.0, theme::with_alpha(theme::PANEL_HOVER, hover));
            let disc = rect.left_center() + egui::vec2(21.0, 0.0);
            ui.painter().circle_filled(disc, 11.0, theme::mix(Color32::WHITE, theme::GOLD, hover));
            icons::paint(
                ui.painter(),
                Rect::from_center_size(disc + egui::vec2(0.7, 0.0), egui::vec2(8.5, 8.5)),
                Icon::Play,
                theme::CANVAS,
            );
            ui.painter().text(
                rect.min + egui::vec2(42.0, 6.0),
                Align2::LEFT_TOP,
                tour.title,
                theme::medium(12.5),
                Color32::WHITE,
            );
            ui.painter().text(
                rect.min + egui::vec2(42.0, 24.0),
                Align2::LEFT_TOP,
                format!("{}  ·  {}", crate::tour::minutes(tour), tour.course.name()),
                theme::body(10.5),
                theme::TEXT_DIM,
            );
            if response.clicked() {
                chosen = Some(tour.id);
                ui.close_menu();
            }
        }
    })
    .response
    .rect;
    // The sign for playing and the words, over the button.
    let disc = Pos2::new(place.left() + 12.0, place.center().y);
    ui.painter().circle_filled(disc, 6.5, Color32::WHITE);
    icons::paint(
        ui.painter(),
        Rect::from_center_size(disc + egui::vec2(0.5, 0.0), egui::vec2(5.6, 5.6)),
        Icon::Play,
        theme::CANVAS,
    );
    ui.painter().galley(
        Pos2::new(place.left() + 23.0, (place.center().y - 0.5 * words.size().y).round()),
        words,
        Color32::WHITE,
    );
    if chosen.is_some() {
        bench.wants = chosen;
    }
}

/// A small round button with a question mark: the lesson that explains what it stands
/// beside.
pub(crate) fn ask(ui: &mut Ui, bench: &mut Bench, lesson: &'static str) {
    let Some(tour) = crate::tour::lesson(lesson).and_then(|index| crate::tour::TOURS.get(index)) else {
        return;
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), Sense::click());
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    ui.painter().circle_filled(
        rect.center(),
        7.5,
        theme::mix(theme::PANEL_RAISED, theme::GOLD, hover),
    );
    ui.painter().text(
        rect.center() + egui::vec2(0.0, 0.5),
        Align2::CENTER_CENTER,
        "?",
        theme::medium(10.5),
        theme::mix(theme::TEXT_DIM, theme::CANVAS, hover),
    );
    if response
        .on_hover_text(format!("Watch: {} ({})", tour.title, crate::tour::minutes(tour)))
        .clicked()
    {
        bench.wants = Some(tour.id);
    }
}

/// Small buttons, each opening the lesson about a word the bench uses.
fn learn_row(ui: &mut Ui, bench: &mut Bench, lessons: &[(&str, &'static str)]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
        for (label, id) in lessons {
            let Some(tour) = crate::tour::lesson(id).and_then(|index| crate::tour::TOURS.get(index)) else {
                continue;
            };
            let words = ui.painter().layout_no_wrap((*label).to_owned(), theme::medium(11.0), Color32::WHITE);
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(words.size().x + 31.0, 22.0), Sense::click());
            let hover = ui.ctx().animate_bool(response.id, response.hovered());
            ui.painter().rect_filled(
                rect,
                11.0,
                theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover),
            );
            let disc = Pos2::new(rect.left() + 11.5, rect.center().y);
            ui.painter().circle_filled(disc, 6.0, theme::mix(theme::TEXT_DIM, theme::GOLD, hover));
            icons::paint(
                ui.painter(),
                Rect::from_center_size(disc + egui::vec2(0.5, 0.0), egui::vec2(5.2, 5.2)),
                Icon::Play,
                theme::CANVAS,
            );
            ui.painter().galley(
                Pos2::new(rect.left() + 22.0, (rect.center().y - 0.5 * words.size().y).round()),
                words,
                theme::mix(theme::TEXT_DIM, Color32::WHITE, hover),
            );
            if response
                .on_hover_text(format!("Watch: {} ({})", tour.title, crate::tour::minutes(tour)))
                .clicked()
            {
                bench.wants = Some(tour.id);
            }
        }
    });
}

/// A switch with words beside it. Returns whether it was thrown.
pub(crate) fn switch(ui: &mut Ui, on: bool, label: &str, tip: &str) -> bool {
    let words = ui.painter().layout_no_wrap(label.to_owned(), theme::medium(12.0), Color32::WHITE);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), Sense::click());
    let slide = ui.ctx().animate_bool(response.id, on);
    let hover = ui.ctx().animate_bool(response.id.with("hover"), response.hovered());
    ui.painter().rect_filled(rect, 7.0, theme::with_alpha(theme::PANEL_RAISED, hover));
    let track = Rect::from_center_size(Pos2::new(rect.left() + 20.0, rect.center().y), egui::vec2(26.0, 14.0));
    ui.painter().rect_filled(track, 7.0, theme::mix(Color32::from_rgb(52, 52, 58), theme::GREEN, slide));
    ui.painter().circle_filled(
        Pos2::new(track.left() + 7.0 + 12.0 * slide, track.center().y),
        5.0,
        Color32::WHITE,
    );
    ui.painter().galley(
        Pos2::new(rect.left() + 42.0, (rect.center().y - 0.5 * words.size().y).round()),
        words,
        theme::mix(theme::TEXT_DIM, Color32::WHITE, slide.max(hover)),
    );
    response.on_hover_text(tip).clicked()
}

/// The name and the task of the lesson, and the way to the next one.
fn lesson_head(ui: &mut Ui, bench: &mut Bench, clock: f64) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), Sense::hover());
        icons::paint(ui.painter(), rect, Icon::Antenna, theme::TEXT_DIM);
        let place = match bench.lesson {
            Some(index) => format!("Radio bench  ·  exercise {} of {}", index + 1, LESSONS.len()),
            None => "Radio bench  ·  your own".to_owned(),
        };
        ui.label(small(place));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let next = bench.lesson.map_or(0, |index| index + 1);
            if icons::step(ui, Icon::Right, "The next exercise", next < LESSONS.len()).clicked() {
                bench.load(next, clock);
                bench.heard.push(Sound::Open);
            }
            let before = bench.lesson.and_then(|index| index.checked_sub(1));
            if icons::step(ui, Icon::Left, "The exercise before", before.is_some()).clicked() {
                if let Some(index) = before {
                    bench.load(index, clock);
                    bench.heard.push(Sound::Open);
                }
            }
        });
    });
    ui.add_space(6.0);
    let (title, task) = match bench.lesson {
        Some(index) => (LESSONS[index].title, LESSONS[index].task),
        None => (
            "Your own set-up",
            "Choose a radio and an antenna in part 2. The white dot on the chart is that \
             antenna. Then match it in part 3: by itself, or by your own hand. Everything \
             on the right says how good the match is.",
        ),
    };
    // What is to be done folds away, to leave the room to the chain below it.
    let folded = bench.task_folded;
    let mut fold = false;
    numbered(ui, 1, Icon::Target, "What to do", |ui| {
        let (icon, tip) = if folded {
            (Icon::Left, "Show what is to be done")
        } else {
            (Icon::Right, "Fold this away, to leave more room for the parts")
        };
        fold = icons::step(ui, icon, tip, true).clicked();
    });
    if fold {
        bench.task_folded = !folded;
        bench.heard.push(Sound::Tick);
    }
    ui.label(
        RichText::new(title)
            .font(theme::heading(if folded { 14.5 } else { 19.0 }))
            .color(Color32::WHITE),
    );
    if !folded {
        ui.add_space(2.0);
        ui.label(
            RichText::new(task)
                .font(theme::body(12.5))
                .line_height(Some(18.0))
                .color(theme::TEXT),
        );
    }
    // The lessons to watch that go with this exercise, and the two that explain the bench.
    let lessons_row = |ui: &mut Ui, bench: &mut Bench| {
        let mut lessons: Vec<usize> = ["bench", "chart"].iter().filter_map(|id| crate::tour::lesson(id)).collect();
        let exercise = bench.lesson.map_or("", |index| LESSONS[index].id);
        for lesson in crate::tour::lessons_for_exercise(exercise) {
            if !lessons.contains(&lesson) {
                lessons.push(lesson);
            }
        }
        ui.add_space(4.0);
        lessons_button(ui, bench, "Lessons for this", &lessons);
    };
    // What to do, one thing after the other; each is ticked when the bench shows it done.
    let Some(index) = bench.lesson else {
        if !folded {
            lessons_row(ui, bench);
        }
        return;
    };
    let goals = LESSONS[index].goals;
    let met: Vec<bool> = goals.iter().map(|goal| (goal.met)(&bench.setup)).collect();
    let count = met.iter().filter(|done| **done).count();
    if count > bench.met {
        bench.heard.push(Sound::Solved);
    }
    bench.met = count;
    if folded {
        // Folded away, it still says how far along it is.
        if !goals.is_empty() {
            ui.label(small(format!("{count} of {} done", goals.len())));
        }
        return;
    }
    ui.add_space(4.0);
    let next = met.iter().position(|done| !*done);
    for (number, (goal, done)) in goals.iter().zip(&met).enumerate() {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let (disc, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::hover());
            let tick = ui.ctx().animate_bool(ui.id().with(("goal", index, number)), *done);
            ui.painter().circle_filled(
                disc.center(),
                8.0,
                theme::mix(theme::PANEL_RAISED, theme::GREEN, tick),
            );
            if *done {
                icons::paint(ui.painter(), disc.shrink(4.5), Icon::Check, theme::CANVAS);
            } else {
                ui.painter().text(
                    disc.center(),
                    Align2::CENTER_CENTER,
                    (number + 1).to_string(),
                    theme::mono_medium(10.0),
                    if next == Some(number) { Color32::WHITE } else { theme::TEXT_FAINT },
                );
            }
            // In a column of its own, so that a long one goes on to a second line and does
            // not push the panel wider.
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(goal.say)
                        .font(theme::medium(12.5))
                        .line_height(Some(18.0))
                        .color(if *done {
                            theme::TEXT_DIM
                        } else if next == Some(number) {
                            Color32::WHITE
                        } else {
                            theme::TEXT_FAINT
                        }),
                );
            });
        });
    }
    if next.is_none() && !goals.is_empty() && index + 1 < LESSONS.len() {
        ui.add_space(2.0);
        let onward = egui::Button::new(
            RichText::new("Done. On to the next exercise")
                .font(theme::medium(12.0))
                .color(theme::CANVAS),
        )
        .fill(theme::GREEN)
        .min_size(egui::vec2(ui.available_width(), 28.0));
        if ui.add(onward).clicked() {
            bench.load(index + 1, clock);
            bench.heard.push(Sound::Open);
        }
    }
    lessons_row(ui, bench);
}

/// What the bench does for the user, at the foot of the panel where it is always in reach:
/// the match, the parts to match with by hand, and what can be done to the parts that are in.
fn actions(ui: &mut Ui, bench: &mut Bench, clock: f64) {
    ui.spacing_mut().item_spacing.y = 5.0;
    let width = ui.available_width();
    let good = bench.setup.reading().swr <= GOOD_SWR;
    let swr = bench.setup.reading().swr;
    numbered(ui, 3, Icon::Target, "Match it", |ui| {
        // How it stands, in a word.
        let (words, ink) = if swr <= 1.1 {
            ("matched", theme::GREEN)
        } else if good {
            ("good enough", theme::GREEN)
        } else {
            ("not matched yet", theme::ORANGE)
        };
        ui.label(RichText::new(words).font(theme::medium(11.5)).color(ink));
    });
    let label = if bench.asked > 0 {
        "Match it another way"
    } else {
        "Match it for me"
    };
    // The button that does it: its name, and under it what it does.
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 44.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let press = ui.ctx().animate_bool_with_time(response.id.with("press"), response.is_pointer_button_down_on(), 0.08);
        let shown = rect.shrink(press);
        ui.painter().rect_filled(shown, 9.0, theme::mix(theme::TEXT, Color32::WHITE, hover));
        let sign = Rect::from_center_size(Pos2::new(shown.left() + 22.0, shown.center().y), egui::vec2(18.0, 18.0));
        // The sign turns a little while the bench waits to be asked.
        let beat = if good { 0.0 } else { 0.5 + 0.5 * (clock * 2.2).sin() as f32 };
        theme::glow(ui.painter(), sign.center(), 13.0, theme::GOLD, 0.35 * beat);
        icons::paint(ui.painter(), sign, Icon::Spark, theme::CANVAS);
        ui.painter().text(
            Pos2::new(shown.left() + 42.0, shown.top() + 7.0),
            Align2::LEFT_TOP,
            label,
            theme::medium(13.0),
            theme::CANVAS,
        );
        ui.painter().text(
            Pos2::new(shown.left() + 42.0, shown.top() + 25.0),
            Align2::LEFT_TOP,
            "Kislap works the parts out and puts them in",
            theme::body(10.5),
            Color32::from_rgb(82, 82, 91),
        );
    }
    let tip = "Works out the parts that turn this antenna into what the radio wants to see, \
               and puts them in. There are usually two pairs that do it: ask again for the \
               other.";
    let response = response.on_hover_text(tip);
    bench.spots.push(("match", response.rect));
    if response.clicked() {
        if bench.match_it(clock) {
            bench.heard.push(Sound::Place);
        } else {
            bench.told.push("It is matched already: there is nothing to add.".to_owned());
        }
    }

    // By hand: the four moves and the cable stand ready, and the chart shows the way.
    let above = ui.cursor().top();
    let thrown = switch(
        ui,
        bench.hand,
        "Match it yourself",
        "Brings out the parts to match with, and shows on the chart which way each one moves \
         the dot and where to walk it. Add a part, then drag its dot.",
    );
    bench.spots.push((
        "hand",
        Rect::from_min_max(
            Pos2::new(ui.min_rect().left(), above),
            Pos2::new(ui.min_rect().right(), ui.min_rect().bottom()),
        ),
    ));
    if thrown {
        bench.hand = !bench.hand;
        bench.heard.push(Sound::Switch);
    }
    if bench.hand {
        let full = bench.setup.elements.len() >= MOST_PARTS;
        let kinds = [
            (Element::SeriesL(0.0), "A coil in series: the dot climbs, round its circle of resistance."),
            (Element::SeriesC(0.0), "A capacitor in series: the dot sinks, round its circle of resistance."),
            (Element::ShuntL(0.0), "A coil to ground: the dot climbs, round the mirror-image circle."),
            (Element::ShuntC(0.0), "A capacitor to ground: the dot sinks, round the mirror-image circle."),
            (
                Element::Line {
                    cable: 0,
                    metres: 0.0,
                },
                "A length of cable: the dot turns round the cable's 50 Ω, and some power is lost.",
            ),
        ];
        let gap = 4.0;
        let each = (width - gap * 4.0) / 5.0;
        let mut chosen = None;
        let row = ui
            .horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (kind, does) in kinds {
                    let (rect, response) = ui.allocate_exact_size(egui::vec2(each, 40.0), Sense::click());
                    let hover = ui.ctx().animate_bool(response.id, response.hovered() && !full);
                    ui.painter().rect_filled(rect, 8.0, theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover));
                    // In the colour of the arrow that shows its move on the chart.
                    let own = match kind {
                        Element::SeriesL(_) | Element::SeriesC(_) => SERIES,
                        Element::ShuntL(_) | Element::ShuntC(_) => SHUNT,
                        Element::Line { .. } => theme::SYMBOL,
                    };
                    element_glyph(
                        ui.painter(),
                        rect.shrink2(egui::vec2(7.0, 6.0)),
                        &kind,
                        if full { theme::TEXT_FAINT } else { theme::mix(own, Color32::WHITE, 0.5 * hover) },
                    );
                    if response.on_hover_text(does).clicked() && !full {
                        chosen = Some(kind);
                    }
                }
            })
            .response
            .rect;
        bench.spots.push(("parts", row));
        if let Some(kind) = chosen {
            if bench.add(kind, clock) {
                bench.heard.push(Sound::Place);
            }
        }
        if switch(
            ui,
            bench.real,
            "Only sizes that are sold",
            "Every part snaps to the nearest size that is made: 2.2 nH, 2.4 nH, 2.7 nH. The \
             match is then as good as parts you can buy allow, as on a real board.",
        ) {
            bench.real = !bench.real;
            bench.heard.push(Sound::Tick);
        }
    }

    // These two act on inductors and capacitors, and wait until there are some.
    let lumped = bench.setup.elements.iter().any(|element| !element.is_cable());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let half = (width - 6.0) / 2.0;
        let round = egui::Button::new(RichText::new("Round to real parts").font(theme::medium(12.0)))
            .min_size(egui::vec2(half, 28.0));
        let tip = "Parts are sold in steps: 2.2 nH, 2.4 nH, 2.7 nH. This changes every part to \
                   the nearest size that is made, and the chart shows what that costs.";
        let response = ui
            .add_enabled(lumped && !bench.real, round)
            .on_hover_text(tip)
            .on_disabled_hover_text(if bench.real {
                "Every part is a size that is sold already: the switch above sees to it."
            } else {
                "There are no parts to round yet."
            });
        bench.spots.push(("round", response.rect));
        if response.clicked() {
            if bench.round() {
                bench.heard.push(Sound::Tick);
            } else {
                bench.told.push("Every part is a size that is sold already.".to_owned());
            }
        }
        let clear = egui::Button::new(RichText::new("Take the parts out").font(theme::medium(12.0)))
            .min_size(egui::vec2(half, 28.0));
        let response = ui
            .add_enabled(lumped, clear)
            .on_hover_text("Takes the inductors and capacitors out and leaves the cable.")
            .on_disabled_hover_text("There are no parts to take out.");
        if response.clicked() && bench.clear(clock) {
            bench.heard.push(Sound::Delete);
        }
    });
}

/// The radio: which one, how it is set and at what frequency.
fn radio_card(ui: &mut Ui, bench: &mut Bench, clock: f64) {
    let detail = bench.detail;
    let before = bench.setup.clone();
    let mut setup = before.clone();
    let mut began = false;
    block(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            tile(ui, 36.0, |painter, rect| {
                icons::paint(painter, rect.shrink(9.0), Icon::Chip, theme::TEXT);
            });
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(small("The radio"));
                egui::ComboBox::from_id_salt("bench radio")
                    .selected_text(RichText::new(setup.radio().name).font(theme::medium(12.5)))
                    .width(ui.available_width())
                    .truncate()
                    .show_ui(ui, |ui| {
                        for (index, radio) in RADIOS.iter().enumerate() {
                            ui.selectable_value(&mut setup.radio, index, radio.name)
                                .on_hover_text(radio.about);
                        }
                    });
            });
        });
        ui.add_space(4.0);
        egui::Grid::new("bench radio values")
            .num_columns(2)
            .spacing([10.0, 5.0])
            .show(ui, |ui| {
                ui.label(RichText::new("Set to").color(theme::TEXT_DIM));
                let modes = setup.radio().modes;
                let mut mode = setup.mode.min(modes.len() - 1);
                // As wide as the row has room for: "SF7, 125 kHz: fastest" is then
                // written out.
                egui::ComboBox::from_id_salt("bench mode")
                    .selected_text(modes[mode].name)
                    .width(ui.available_width().clamp(168.0, 196.0))
                    .truncate()
                    .show_ui(ui, |ui| {
                        for (index, entry) in modes.iter().enumerate() {
                            ui.selectable_value(&mut mode, index, entry.name).on_hover_text(format!(
                                "Hears signals down to {} dBm.",
                                figures_short_signed(entry.sensitivity)
                            ));
                        }
                    });
                setup.mode = mode;
                ui.end_row();

                if detail {
                    ui.label(RichText::new("Frequency").color(theme::TEXT_DIM));
                    let (low, high) = setup.radio().band;
                    let response = ui.add(
                        egui::DragValue::new(&mut setup.hertz)
                            .speed((high - low) / 400.0)
                            .range(low..=high)
                            .custom_formatter(|number, _| format_si_digits(number, "Hz", 4))
                            .custom_parser(parse_si),
                    );
                    began |= response.drag_started() || response.gained_focus();
                    ui.end_row();
                }
            });
        ui.add_space(2.0);
        let radio = setup.radio();
        faint(
            ui,
            if detail {
                format!(
                    "Wants to see {} Ω. Sends {} dBm, which is {}.",
                    figures_short(radio.wants),
                    figures_short_signed(radio.power),
                    format_si(watts(radio.power), "W")
                )
            } else {
                format!(
                    "Wants to see {} Ω at {}. Sends {}.",
                    figures_short(radio.wants),
                    format_si_digits(setup.hertz, "Hz", 3),
                    format_si(watts(radio.power), "W")
                )
            },
        );
    });
    if setup.radio != before.radio {
        // Another radio has its own settings and its own band.
        setup.mode = 0;
        setup.hertz = setup.radio().hertz;
    }
    if setup != before {
        if began || setup.radio != before.radio || setup.mode != before.mode {
            bench.remember();
        }
        if setup.radio != before.radio {
            bench.drawn = clock;
            bench.asked = 0;
        }
        bench.setup = setup;
    } else if began {
        bench.remember();
    }
}

/// A sign and a number without decimals it does not need: +1.5, −98.
fn figures_short_signed(value: f64) -> String {
    if value < 0.0 {
        format!("−{}", figures_short(-value))
    } else {
        figures_short(value)
    }
}

/// The button that adds a part, and the list of what can be added.
fn add_part(ui: &mut Ui, bench: &mut Bench, clock: f64) {
    let full = bench.setup.elements.len() >= MOST_PARTS;
    let width = ui.available_width();
    let button = egui::Button::new(
        RichText::new("+   Add a part here")
            .font(theme::medium(12.0))
            .color(if full { theme::TEXT_FAINT } else { theme::TEXT_DIM }),
    )
    .min_size(egui::vec2(width, 28.0));
    if full {
        ui.add_enabled(false, button)
            .on_disabled_hover_text("Six parts are as many as the bench takes.");
        return;
    }
    let kinds = [
        (
            Element::SeriesL(0.0),
            "Moves the dot up, round its circle of resistance.",
        ),
        (
            Element::SeriesC(0.0),
            "Moves the dot down, round its circle of resistance.",
        ),
        (
            Element::ShuntL(0.0),
            "Moves the dot up, round a circle through the left end.",
        ),
        (
            Element::ShuntC(0.0),
            "Moves the dot down, round a circle through the left end.",
        ),
        (
            Element::Line {
                cable: 0,
                metres: 0.0,
            },
            "Turns the dot round the cable's 50 Ω, and takes its loss.",
        ),
    ];
    let mut chosen = None;
    let place = egui::menu::menu_custom_button(ui, button, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (kind, does) in kinds {
            let (rect, response) = ui.allocate_exact_size(egui::vec2(348.0, 46.0), Sense::click());
            let hover = ui.ctx().animate_bool(response.id, response.hovered());
            ui.painter()
                .rect_filled(rect, 7.0, theme::with_alpha(theme::PANEL_HOVER, hover));
            element_glyph(
                ui.painter(),
                Rect::from_min_size(rect.min + egui::vec2(10.0, 8.0), egui::vec2(38.0, 30.0)),
                &kind,
                theme::mix(theme::SYMBOL, Color32::WHITE, hover),
            );
            ui.painter().text(
                rect.min + egui::vec2(60.0, 7.0),
                Align2::LEFT_TOP,
                kind.name(),
                theme::medium(12.5),
                Color32::WHITE,
            );
            ui.painter().text(
                rect.min + egui::vec2(60.0, 25.0),
                Align2::LEFT_TOP,
                does,
                theme::body(11.0),
                theme::TEXT_DIM,
            );
            if response.clicked() {
                chosen = Some(kind);
                ui.close_menu();
            }
        }
    })
    .response
    .on_hover_text("A new part goes in next to the radio: its path starts where the last one ended.")
    .rect;
    bench.spots.push(("add", place));
    if let Some(kind) = chosen {
        if bench.add(kind, clock) {
            bench.heard.push(Sound::Place);
        }
    }
}

/// One part of the chain: what it is, how big, and what that does at this frequency.
/// Returns whether it is to be taken out.
fn element_card(ui: &mut Ui, bench: &mut Bench, index: usize, clock: f64) -> bool {
    let count = bench.setup.elements.len();
    let hertz = bench.setup.hertz;
    let detail = bench.detail;
    let before = bench.setup.elements[index];
    let mut element = before;
    let color = path_color(index, count);
    let mut remove = false;
    let mut began = false;
    let frame = Frame::new()
        .fill(theme::PANEL_RAISED)
        .corner_radius(10.0)
        .inner_margin(Margin {
            left: 12,
            right: 8,
            top: 8,
            bottom: 8,
        });
    let shown = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (glyph, _) = ui.allocate_exact_size(egui::vec2(38.0, 30.0), Sense::hover());
            element_glyph(ui.painter(), glyph, &element, theme::SYMBOL);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(element.name())
                            .font(theme::medium(12.5))
                            .color(Color32::WHITE),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icons::step(ui, Icon::Close, "Take this part out", true).clicked() {
                            remove = true;
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let mut size = element.size();
                    // A step of about one per cent, whatever the size.
                    let step = size * 0.012;
                    let response = if let Element::Line { cable, .. } = &mut element {
                        let response = ui.add(
                            egui::DragValue::new(&mut size)
                                .speed(step.max(0.0005))
                                .range(0.0..=200.0)
                                .custom_formatter(|number, _| format_metres(number))
                                .custom_parser(parse_metres),
                        );
                        egui::ComboBox::from_id_salt(("bench cable", index))
                            .selected_text(CABLES[*cable].name)
                            .width(118.0)
                            .truncate()
                            .show_ui(ui, |ui| {
                                for (number, entry) in CABLES.iter().enumerate() {
                                    ui.selectable_value(cable, number, entry.name)
                                        .on_hover_text(format!(
                                            "{}\n{} mm thick. Loses {} dB in every metre at this frequency.",
                                            entry.about,
                                            figures_short(entry.diameter),
                                            figures(entry.loss_db(1.0, hertz))
                                        ));
                                }
                            });
                        response
                    } else {
                        let unit = element.unit();
                        let response = ui.add(
                            egui::DragValue::new(&mut size)
                                .speed(step)
                                .range(1e-15..=1e-3)
                                .custom_formatter(move |number, _| format_si(number, unit))
                                .custom_parser(parse_si),
                        );
                        if let Some(reactance) = element.with_size(size).reactance(hertz).filter(|_| detail) {
                            let sign = if reactance < 0.0 { '−' } else { '+' };
                            ui.label(small(format!("{sign}j{} Ω here", figures(reactance.abs()))))
                                .on_hover_text(
                                    "Its reactance at this frequency: how hard it pushes back \
                                     against the signal. An inductor's grows with the frequency, \
                                     a capacitor's shrinks.",
                                );
                        }
                        response
                    };
                    began |= response.drag_started() || response.gained_focus();
                    element = element.with_size(size);
                });
                if let Element::Line { cable, metres } = element {
                    let entry = &CABLES[cable];
                    ui.label(small(format!(
                        "{} of a wave long. Loses {} dB.",
                        figures(metres / entry.wavelength(hertz)),
                        figures(entry.loss_db(metres, hertz))
                    )));
                }
                // What it does to the dot on the chart, in the colour of its arrow there.
                let (does, own) = match element {
                    Element::SeriesL(_) => ("in series: lifts the dot, round its r circle", SERIES),
                    Element::SeriesC(_) => ("in series: lowers the dot, round its r circle", SERIES),
                    Element::ShuntL(_) => ("to ground: lifts the dot, round its g circle", SHUNT),
                    Element::ShuntC(_) => ("to ground: lowers the dot, round its g circle", SHUNT),
                    Element::Line { .. } => ("turns the dot round the middle of the chart", theme::SYMBOL),
                };
                ui.label(RichText::new(does).font(theme::body(11.0)).color(theme::mix(own, theme::TEXT_DIM, 0.45)));
            });
        });
    });
    // The colour of its path on the chart, down its left edge.
    let edge = shown.response.rect;
    // A part that has just been put in is lit for a moment: this is what was added.
    let fresh = (1.0 - (clock - bench.parts_put) as f32 / 1.4).clamp(0.0, 1.0);
    if fresh > 0.0 {
        ui.painter().rect_stroke(
            edge,
            10.0,
            Stroke::new(1.6, theme::with_alpha(theme::GOLD, fresh)),
            egui::StrokeKind::Inside,
        );
        ui.ctx().request_repaint();
    }
    ui.painter().rect_filled(
        Rect::from_min_max(
            edge.left_top() + egui::vec2(0.0, 9.0),
            edge.left_bottom() + egui::vec2(3.0, -9.0),
        ),
        1.5,
        color,
    );
    if element != before {
        let another_cable = matches!(
            (before, element),
            (Element::Line { cable: old, .. }, Element::Line { cable: new, .. }) if old != new
        );
        if began || another_cable {
            bench.remember();
        }
        bench.setup.elements[index] = element;
        bench.asked = 0;
    } else if began {
        bench.remember();
    }
    remove
}

/// The antenna: which one, and what it is at this frequency.
fn antenna_card(ui: &mut Ui, bench: &mut Bench, clock: f64) {
    let mut chosen = bench.setup.antenna;
    let load = bench.setup.load_at(bench.setup.hertz);
    block(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let kind = bench.setup.antenna().shape;
            tile(ui, 44.0, |painter, rect| {
                antenna_picture(painter, rect.shrink(9.0), kind, theme::TEXT);
            });
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(small("The antenna"));
                egui::ComboBox::from_id_salt("bench antenna")
                    .selected_text(RichText::new(bench.setup.antenna().name).font(theme::medium(12.5)))
                    .width(ui.available_width())
                    .height(360.0)
                    .truncate()
                    .show_ui(ui, |ui| {
                        for (index, antenna) in ANTENNAS.iter().enumerate() {
                            ui.selectable_value(&mut chosen, index, antenna.name);
                        }
                    });
            });
        });
        ui.add_space(4.0);
        let antenna = bench.setup.antenna();
        let gain = if antenna.gain < -50.0 {
            "radiates nothing".to_owned()
        } else {
            format!("{} dBi", figures_short_signed(antenna.gain))
        };
        ui.label(
            RichText::new(format!("{}  ·  {gain}", ohms(load)))
                .font(theme::mono_medium(12.0))
                .color(Color32::WHITE),
        )
        .on_hover_text(
            "What it looks like to the radio at this frequency: a resistance, and a reactance \
             (the part with the j) that is like a small coil or capacitor in series with it. \
             And its gain: how much stronger it is in its best direction than an antenna \
             that sends the same everywhere.",
        );
        faint(ui, antenna.about);
        ui.add_space(2.0);
        let lessons = crate::tour::lessons_for_antenna(antenna.name);
        lessons_button(ui, bench, "About this antenna", &lessons);
    });
    if chosen != bench.setup.antenna {
        bench.remember();
        bench.setup.antenna = chosen;
        bench.asked = 0;
        bench.drawn = clock;
        bench.heard.push(Sound::Tick);
    }
}

/// The panel on the left: the lesson and the chain from the radio to the antenna, and under
/// them what the bench does for the user.
fn chain_panel(ui: &mut Ui, bench: &mut Bench, clock: f64) {
    egui::TopBottomPanel::bottom("bench actions")
        .show_separator_line(false)
        .frame(Frame::new().inner_margin(Margin {
            left: 0,
            right: 10,
            top: 8,
            bottom: 2,
        }))
        .show_inside(ui, |ui| {
            // A hairline between what scrolls and what stays.
            let top = ui.max_rect().top() - 8.0;
            ui.painter().hline(
                ui.max_rect().left()..=ui.max_rect().right(),
                top,
                Stroke::new(1.0, theme::BORDER),
            );
            actions(ui, bench, clock);
        });
    // What does not fit says so: a bar that is always there, and a sign at the foot.
    crate::scroll::plain_bar(ui);
    let out = egui::ScrollArea::vertical()
        .id_salt("bench chain")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_max_width(ui.available_width() - 4.0);
            ui.spacing_mut().item_spacing.y = 4.0;
            lesson_head(ui, bench, clock);
            ui.add_space(12.0);
            let parts = bench.setup.elements.len();
            numbered(ui, 2, Icon::Link, "From the radio to the antenna", |ui| {
                if parts > 0 {
                    ui.label(small(format!("{parts}")))
                        .on_hover_text("How many parts are between the radio and the antenna");
                }
            });
            radio_card(ui, bench, clock);
            joint(ui, clock);
            add_part(ui, bench, clock);
            let mut remove = None;
            let mut cards: Option<Rect> = None;
            for index in 0..bench.setup.elements.len() {
                joint(ui, clock);
                let above = ui.cursor().top();
                if element_card(ui, bench, index, clock) {
                    remove = Some(index);
                }
                let card = Rect::from_min_max(Pos2::new(ui.min_rect().left(), above), Pos2::new(ui.min_rect().right(), ui.cursor().top()));
                cards = Some(cards.map_or(card, |all| all.union(card)));
            }
            // Parts that have just been put in are brought into sight.
            if std::mem::take(&mut bench.show_parts) {
                if let Some(cards) = cards {
                    ui.scroll_to_rect(cards.expand(46.0), Some(Align::Center));
                }
            }
            joint(ui, clock);
            if let Some(index) = remove {
                bench.remember();
                bench.setup.elements.remove(index);
                bench.asked = 0;
                bench.heard.push(Sound::Delete);
            }
            antenna_card(ui, bench, clock);
            ui.add_space(8.0);
        });
    crate::scroll::more(ui, &out, theme::PANEL, clock);
}

/// Where the chart is on the screen. A reflection is a place on it: nothing reflected is
/// the middle, everything reflected is the rim.
#[derive(Clone, Copy)]
struct Place {
    center: Pos2,
    radius: f32,
}

impl Place {
    fn at(&self, gamma: Cx) -> Pos2 {
        Pos2::new(
            self.center.x + self.radius * gamma.re as f32,
            self.center.y - self.radius * gamma.im as f32,
        )
    }

    fn gamma(&self, pos: Pos2) -> Cx {
        rf::cx(
            f64::from((pos.x - self.center.x) / self.radius),
            f64::from((self.center.y - pos.y) / self.radius),
        )
    }
}

/// The resistances and reactances the chart draws its lines for, as shares of what the radio
/// wants.
const LINES: [f64; 5] = [0.2, 0.5, 1.0, 2.0, 5.0];

/// The circle of every impedance with the resistance `r`, a share of what the radio wants.
fn resistance_circle(painter: &Painter, place: Place, r: f64, stroke: Stroke) {
    let center = Pos2::new(
        place.center.x + place.radius * (r / (1.0 + r)) as f32,
        place.center.y,
    );
    painter.circle_stroke(center, place.radius / (1.0 + r as f32), stroke);
}

/// The arc of every impedance with the reactance `x`.
fn reactance_arc(painter: &Painter, place: Place, x: f64, stroke: Stroke) {
    const POINTS: usize = 56;
    let points: Vec<Pos2> = (0..=POINTS)
        .map(|step| {
            if step == POINTS {
                return place.at(rf::cx(1.0, 0.0));
            }
            // Resistances from nothing to very much, closer together where the arc bends.
            let share = step as f64 / POINTS as f64;
            let r = share * share / (1.0 - share);
            place.at(rf::reflection(rf::cx(r, x), 1.0))
        })
        .collect();
    painter.add(Shape::line(points, stroke));
}

/// A number for a label on the chart: 7, 17.5, 175.
pub(crate) fn tidy(value: f64) -> String {
    let text = format!("{value:.1}");
    text.strip_suffix(".0").map(str::to_owned).unwrap_or(text)
}

/// A closed dashed circle.
fn dashed_circle(painter: &Painter, center: Pos2, radius: f32, stroke: Stroke) {
    let points: Vec<Pos2> = (0..=96)
        .map(|step| {
            let angle = step as f32 / 96.0 * TAU;
            center + radius * egui::vec2(angle.cos(), angle.sin())
        })
        .collect();
    painter.extend(Shape::dashed_line(&points, stroke, 4.0, 4.0));
}

fn arrow_head(painter: &Painter, tip: Pos2, direction: egui::Vec2, size: f32, color: Color32) {
    if direction.length_sq() < 1e-6 {
        return;
    }
    let direction = direction.normalized();
    let across = egui::vec2(-direction.y, direction.x);
    painter.add(Shape::convex_polygon(
        vec![
            tip + direction * (0.55 * size),
            tip - direction * (0.45 * size) + across * (0.5 * size),
            tip - direction * (0.45 * size) - across * (0.5 * size),
        ],
        color,
        Stroke::NONE,
    ));
}

/// The colours of the two kinds of move when matching by hand. A part in series rides a
/// circle of resistance; a part to ground rides a circle of conductance.
const SERIES: Color32 = Color32::from_rgb(103, 232, 249);
const SHUNT: Color32 = Color32::from_rgb(216, 180, 254);

/// The circle of every admittance with the conductance `g`: a circle of resistance, seen in a
/// mirror.
fn conductance_circle(painter: &Painter, place: Place, g: f64, stroke: Stroke) {
    let center = Pos2::new(
        place.center.x - place.radius * (g / (1.0 + g)) as f32,
        place.center.y,
    );
    painter.circle_stroke(center, place.radius / (1.0 + g as f32), stroke);
}

/// A number without a unit, as it is read off the chart: 0.56 − j0.44.
fn unitless(value: Cx) -> String {
    if !value.is_finite() {
        return "--".to_owned();
    }
    let sign = if value.im < 0.0 { '−' } else { '+' };
    format!("{:.2} {sign} j{:.2}", value.re, value.im.abs())
}

/// How near a circle counts as on it, when matching by hand.
const ON_THE_CIRCLE: f64 = 0.05;

/// What to do next when matching by hand, worked out the way it is on paper. `seen` is what
/// the radio's end sees, Ω.
fn coach(seen: Cx, wanted: f64, hertz: f64) -> (&'static str, String) {
    let z = rf::cx(seen.re / wanted, seen.im / wanted);
    let y = z.recip();
    let omega = std::f64::consts::TAU * hertz;
    if !z.is_finite() || !y.is_finite() {
        return ("Nothing to match", "The radio's end sees an open or a short.".to_owned());
    }
    if rf::reflection(z, 1.0).abs() < 0.025 {
        return (
            "Matched",
            "The dot is in the middle: the radio sees what it wants.".to_owned(),
        );
    }
    if (z.re - 1.0).abs() < ON_THE_CIRCLE {
        // Only reactance is left, and a part in series takes it away.
        let ohms = z.im.abs() * wanted;
        let (sign, part, size, how) = if z.im > 0.0 {
            ('+', "capacitor", format_si(1.0 / (omega * ohms), "F"), "C = 1 / (2π f X)")
        } else {
            ('−', "coil", format_si(ohms / omega, "H"), "L = X / (2π f)")
        };
        return (
            "On the r = 1 circle",
            format!(
                "What is left is {sign}j{} Ω. A {part} in series with as many ohms takes it \
                 away: {how} = {size}.",
                figures(ohms)
            ),
        );
    }
    if (y.re - 1.0).abs() < ON_THE_CIRCLE {
        // Only susceptance is left, and a part to ground takes it away.
        let ohms = wanted / y.im.abs();
        let (sign, part, size, how) = if y.im > 0.0 {
            ('+', "coil", format_si(ohms / omega, "H"), "L = X / (2π f)")
        } else {
            ('−', "capacitor", format_si(1.0 / (omega * ohms), "F"), "C = 1 / (2π f X)")
        };
        return (
            "On the g = 1 circle",
            format!(
                "What is left is {sign}j{:.2} of y. A {part} to ground of {} Ω ÷ {:.2} = {} Ω \
                 takes it away: {how} = {size}.",
                y.im.abs(),
                tidy(wanted),
                y.im.abs(),
                figures(ohms)
            ),
        );
    }
    if z.re > 1.0 {
        return (
            "Inside the r = 1 circle",
            "Begin with a part to ground. It rides the g circle out to the dashed r = 1 \
             circle; a part in series finishes from there."
                .to_owned(),
        );
    }
    if y.re > 1.0 {
        return (
            "Inside the g = 1 circle",
            "Begin with a part in series. It rides the r circle out to the dashed g = 1 \
             circle; a part to ground finishes from there."
                .to_owned(),
        );
    }
    (
        "Two ways from here",
        "A part to ground rides to the r = 1 circle, or a part in series rides to the g = 1 \
         circle. The other kind then finishes."
            .to_owned(),
    )
}

/// Matching by hand: the two circles to land on, the two circles the dot can ride from where
/// it is, and which way each kind of part takes it.
fn hand_guides(painter: &Painter, place: Place, here: Cx, clock: f64) {
    let radius = place.radius;
    let z = rf::impedance_of(here, 1.0);
    let y = z.recip();
    if !z.is_finite() || !y.is_finite() {
        return;
    }
    // The circles to land on: from r = 1 a part in series reaches the middle, from g = 1 a
    // part to ground does.
    for (side, color, name) in [(1.0f32, SERIES, "r = 1"), (-1.0, SHUNT, "g = 1")] {
        let center = place.center + egui::vec2(side * 0.5 * radius, 0.0);
        dashed_circle(
            painter,
            center,
            0.5 * radius,
            Stroke::new(1.5, theme::with_alpha(color, 0.85)),
        );
        tag(
            painter,
            center - egui::vec2(0.0, 0.5 * radius + 3.0),
            Align2::CENTER_BOTTOM,
            name,
            color,
        );
    }
    if here.abs() < 0.025 {
        return;
    }
    // The two circles through the dot: the only ways a single part can take it.
    let quiet = |color: Color32| Stroke::new(1.0, theme::with_alpha(color, 0.5));
    resistance_circle(painter, place, z.re.max(0.0), quiet(SERIES));
    conductance_circle(painter, place, y.re.max(0.0), quiet(SHUNT));

    let run = (clock * 0.7).fract() as f32;
    let moves = [
        (Element::SeriesL(0.0), true, -1.0f64),
        (Element::SeriesC(0.0), true, 1.0),
        (Element::ShuntL(0.0), false, 1.0),
        (Element::ShuntC(0.0), false, -1.0),
    ];
    for (kind, series, sense) in moves {
        // The circle the part rides, by its middle and its size on a chart one across.
        let (middle, size, color) = if series {
            (z.re / (1.0 + z.re), 1.0 / (1.0 + z.re), SERIES)
        } else {
            (-y.re / (1.0 + y.re), 1.0 / (1.0 + y.re), SHUNT)
        };
        // Angles round the circle's own middle. A circle of resistance ends at the open end
        // of the chart and a circle of conductance at the short: no part goes past those.
        let angle = here.im.atan2(here.re - middle);
        let (start, limit) = if series {
            let start = angle.rem_euclid(std::f64::consts::TAU);
            (start, if sense < 0.0 { 0.0 } else { std::f64::consts::TAU })
        } else {
            (angle, sense * std::f64::consts::PI)
        };
        let pixels = size * f64::from(radius);
        let length = ((limit - start).abs() * pixels - 8.0).min(58.0);
        if length < 18.0 {
            continue;
        }
        const STEPS: usize = 16;
        let points: Vec<Pos2> = (0..=STEPS)
            .map(|step| {
                let turned = start + sense * length / pixels * step as f64 / STEPS as f64;
                place.at(rf::cx(middle + size * turned.cos(), size * turned.sin()))
            })
            .collect();
        let tip = points[STEPS];
        let direction = (tip - points[STEPS - 1]).normalized();
        painter.add(Shape::line(points.clone(), Stroke::new(2.4, color)));
        arrow_head(painter, tip, direction, 10.0, color);
        // A light runs out along it: this way.
        let along = run * STEPS as f32;
        let index = (along.floor() as usize).min(STEPS - 1);
        let light = points[index] + (points[index + 1] - points[index]) * along.fract();
        painter.circle_filled(light, 2.8, theme::with_alpha(Color32::WHITE, 0.95 * (1.0 - run)));
        // What makes this move, drawn as its button is.
        let inward = (place.at(rf::cx(middle, 0.0)) - tip).normalized();
        let tile = Rect::from_center_size(tip + direction * 17.0 + inward * 8.0, egui::vec2(30.0, 22.0));
        painter.rect_filled(tile, 6.0, theme::with_alpha(theme::CANVAS, 0.92));
        painter.rect_stroke(
            tile,
            6.0,
            Stroke::new(1.0, theme::with_alpha(color, 0.7)),
            egui::StrokeKind::Inside,
        );
        element_glyph(painter, tile.shrink2(egui::vec2(4.0, 2.5)), &kind, color);
        // And in words, on the side of its sign that is away from the dot.
        let words = match kind {
            Element::SeriesL(_) => "coil in series",
            Element::SeriesC(_) => "capacitor in series",
            Element::ShuntL(_) => "coil to ground",
            _ => "capacitor to ground",
        };
        let dot = place.at(here);
        if tile.center().x >= dot.x {
            tag(painter, tile.right_center() + egui::vec2(4.0, 0.0), Align2::LEFT_CENTER, words, color);
        } else {
            tag(painter, tile.left_center() - egui::vec2(4.0, 0.0), Align2::RIGHT_CENTER, words, color);
        }
    }
}

/// A few words on the chart, on a patch that keeps the lines behind them out of the way.
fn tag(painter: &Painter, at: Pos2, anchor: Align2, text: &str, color: Color32) {
    let galley = painter.layout_no_wrap(text.to_owned(), theme::medium(11.0), color);
    let rect = anchor.anchor_size(at, galley.size()).expand2(egui::vec2(5.0, 2.0));
    // Kept on the chart: words that would run past its edge, as those beside a point at
    // its rim would, are moved in from it.
    let room = painter.clip_rect().shrink(4.0);
    let rect = rect.translate(egui::vec2(
        (room.right() - rect.right()).min(0.0) + (room.left() - rect.left()).max(0.0),
        (room.bottom() - rect.bottom()).min(0.0) + (room.top() - rect.top()).max(0.0),
    ));
    painter.rect_filled(rect, 5.0, theme::with_alpha(theme::CANVAS, 0.86));
    painter.galley(rect.min + egui::vec2(5.0, 2.0), galley, color);
}

/// One row of the key beside the chart: a sample of what is meant, and what it means.
pub(crate) fn key_row(ui: &mut Ui, draw: impl FnOnce(&Painter, Rect), text: &str) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(20.0, 16.0), Sense::hover());
        draw(ui.painter(), rect);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(text)
                    .font(theme::body(11.5))
                    .line_height(Some(15.5))
                    .color(theme::TEXT_DIM),
            );
        });
    });
}

/// The key beside the chart when matching by hand: what the two colours are, where the dot
/// is as the chart counts it, and what to do next.
fn hand_key(ui: &mut Ui, bench: &mut Bench, seen: Cx) {
    let wanted = bench.setup.radio().wants;
    let hertz = bench.setup.hertz;
    let sample = |color: Color32| {
        move |painter: &Painter, rect: Rect| {
            let (from, to) = (rect.left_center(), rect.right_center() - egui::vec2(4.0, 0.0));
            painter.line_segment([from, to], Stroke::new(2.4, color));
            arrow_head(painter, to, to - from, 8.0, color);
        }
    };
    key_row(ui, sample(SERIES), "A part in series rides a circle of resistance, r");
    key_row(ui, sample(SHUNT), "A part to ground rides a circle of conductance, g");
    key_row(
        ui,
        |painter, rect| {
            dashed_circle(painter, rect.center(), 6.5, Stroke::new(1.2, theme::TEXT));
        },
        "Land on a dashed circle: it leads to the middle",
    );

    ui.add_space(4.0);
    ui.label(small("Where the radio's end is"));
    let z = rf::cx(seen.re / wanted, seen.im / wanted);
    for (name, value, color) in [("z", z, SERIES), ("y", z.recip(), SHUNT)] {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.label(RichText::new(name).font(theme::mono_medium(12.5)).color(color));
            ui.label(
                RichText::new(format!("= {}", unitless(value)))
                    .font(theme::mono_medium(12.5))
                    .color(Color32::WHITE),
            );
        })
        .response
        .on_hover_text(if name == "z" {
            "The impedance, counted in the radio's own ohms: Z ÷ Z₀. A part in series changes \
             only the j of it."
        } else {
            "The admittance: 1 ÷ z. A part to ground changes only the j of it."
        });
    }

    ui.add_space(4.0);
    let (state, advice) = coach(seen, wanted, hertz);
    let matched = state == "Matched";
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let (disc, _) = ui.allocate_exact_size(egui::vec2(14.0, 16.0), Sense::hover());
        if matched {
            ui.painter().circle_filled(disc.center(), 7.0, theme::GREEN);
            icons::paint(ui.painter(), disc.shrink2(egui::vec2(3.0, 4.0)), Icon::Check, theme::CANVAS);
        } else {
            icons::paint(ui.painter(), disc, Icon::Hint, theme::GOLD);
        }
        ui.label(
            RichText::new(state)
                .font(theme::medium(12.5))
                .color(if matched { theme::GREEN } else { theme::GOLD }),
        );
    });
    ui.label(
        RichText::new(advice)
            .font(theme::body(11.5))
            .line_height(Some(15.5))
            .color(theme::TEXT),
    );
}

/// The Smith chart: the antenna, the path every part draws from it, and where the radio
/// ends up.
fn chart(ui: &mut Ui, bench: &mut Bench, clock: f64) {
    let rect = ui.available_rect_before_wrap();
    ui.allocate_rect(rect, Sense::hover());
    let painter = ui.painter_at(rect);

    // The key stands in a column on the left; the chart takes the rest, with room round
    // its rim for the labels.
    let column = 168.0;
    let rim = 52.0;
    let left = rect.left() + 18.0 + column;
    let radius = (0.5 * (rect.right() - left) - rim)
        .min(0.5 * rect.height() - 26.0)
        .max(60.0);
    let place = Place {
        center: Pos2::new((0.5 * (left + rect.right())).round(), rect.center().y.round()),
        radius,
    };

    let detail = bench.detail;
    let hertz = bench.setup.hertz;
    let wanted = bench.setup.radio().wants;
    let load = bench.setup.load_at(hertz);
    let count = bench.setup.elements.len();
    let end = |elements: &[Element], index: usize| {
        rf::reflection(rf::seen_from(elements, index, load, hertz), wanted)
    };

    // The dots can be taken hold of. The one nearest the radio is asked last, so that it is
    // the one on top where two lie together.
    let mut held = None;
    let mut dragging = false;
    for index in (0..count).rev() {
        let dot = place.at(end(&bench.setup.elements, index));
        let response = ui.interact(
            Rect::from_center_size(dot, egui::vec2(20.0, 20.0)),
            ui.id().with(("bench dot", index)),
            Sense::drag(),
        );
        if response.drag_started() {
            bench.remember();
        }
        if response.dragged() {
            if let Some(pointer) = response.interact_pointer_pos() {
                let mut target = place.gamma(pointer);
                let size = target.abs();
                if size > 0.995 {
                    target = rf::cx(target.re * 0.995 / size, target.im * 0.995 / size);
                }
                let fitted = rf::fitted(&bench.setup.elements, index, load, hertz, wanted, target);
                bench.setup.elements[index] = bench.setup.elements[index].with_size(fitted);
                bench.asked = 0;
            }
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            held = Some(index);
            dragging = true;
        } else if response.hovered() && !dragging {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            held = Some(index);
        }
    }
    let elements = bench.setup.elements.clone();
    // Where every part ends, from the radio's end to the antenna itself.
    let ends: Vec<Cx> = (0..=count).map(|index| end(&elements, index)).collect();
    bench.dots = ends.iter().map(|&gamma| place.at(gamma)).collect();

    // The chart itself.
    let faint_line = Stroke::new(1.0, Color32::from_rgb(38, 38, 43));
    let strong_line = Stroke::new(1.0, Color32::from_rgb(58, 58, 65));
    painter.circle_filled(place.center, radius, theme::PANEL);
    painter.circle_filled(
        place.center,
        radius / 3.0,
        theme::with_alpha(theme::GREEN, 0.07),
    );
    for share in LINES {
        let stroke = if share == 1.0 { strong_line } else { faint_line };
        resistance_circle(&painter, place, share, stroke);
        reactance_arc(&painter, place, share, faint_line);
        reactance_arc(&painter, place, -share, faint_line);
    }
    painter.line_segment(
        [
            place.center - egui::vec2(radius, 0.0),
            place.center + egui::vec2(radius, 0.0),
        ],
        strong_line,
    );
    painter.circle_stroke(place.center, radius, Stroke::new(1.2, Color32::from_rgb(82, 82, 91)));
    dashed_circle(
        &painter,
        place.center,
        radius / 3.0,
        Stroke::new(1.0, theme::with_alpha(theme::GREEN, 0.55)),
    );

    // Its labels: resistance along the middle line, reactance round the rim.
    let label_font = theme::mono(9.5);
    for share in LINES {
        let crossing = place.at(rf::cx((share - 1.0) / (share + 1.0), 0.0));
        painter.text(
            crossing + egui::vec2(3.0, 2.0),
            Align2::LEFT_TOP,
            tidy(share * wanted),
            label_font.clone(),
            if share == 1.0 { theme::TEXT_DIM } else { theme::TEXT_FAINT },
        );
        for sign in [1.0f64, -1.0].into_iter().filter(|_| detail) {
            let angle = (std::f64::consts::PI - 2.0 * share.atan()) as f32;
            let out = egui::vec2(angle.cos(), -(sign as f32) * angle.sin());
            painter.text(
                place.center + out * (radius + 15.0),
                Align2::CENTER_CENTER,
                format!("{}j{}", if sign > 0.0 { '+' } else { '−' }, tidy(share * wanted)),
                label_font.clone(),
                theme::TEXT_FAINT,
            );
        }
    }
    let at_ends = if detail { theme::TEXT_FAINT } else { Color32::TRANSPARENT };
    painter.text(
        place.center - egui::vec2(radius + 8.0, 0.0),
        Align2::RIGHT_CENTER,
        "short",
        theme::body(10.5),
        at_ends,
    );
    painter.text(
        place.center + egui::vec2(radius + 8.0, 0.0),
        Align2::LEFT_CENTER,
        "open",
        theme::body(10.5),
        at_ends,
    );

    // The lines through the place under the pointer: its resistance and its reactance.
    let pointer = ui
        .ctx()
        .pointer_hover_pos()
        .filter(|pos| detail && held.is_none() && rect.contains(*pos))
        .map(|pos| place.gamma(pos))
        .filter(|gamma| gamma.abs() < 0.985);
    if let Some(gamma) = pointer {
        let z = rf::impedance_of(gamma, 1.0);
        let stroke = Stroke::new(1.0, Color32::from_rgb(113, 113, 122));
        resistance_circle(&painter, place, z.re.max(0.0), stroke);
        reactance_arc(&painter, place, z.im, stroke);
    }

    // What the radio sees a little below and a little above its frequency. A long cable
    // turns the dot many times over that stretch, and is followed as closely as it turns.
    const NEARBY: f64 = 0.025;
    let (low, high) = (hertz * (1.0 - NEARBY), hertz * (1.0 + NEARBY));
    let turns: f64 = elements
        .iter()
        .map(|element| match *element {
            Element::Line { cable, metres } => {
                2.0 * metres * (high - low) / (CABLES[cable].velocity * 299_792_458.0)
            }
            _ => 0.0,
        })
        .sum();
    let samples = (64.0 + 72.0 * turns).min(4000.0) as usize;
    let sweep: Vec<Pos2> = (0..=samples)
        .map(|step| {
            let at = low + (high - low) * step as f64 / samples as f64;
            let seen = rf::seen(&elements, bench.setup.load_at(at), at, wanted);
            place.at(seen.gamma)
        })
        .collect();
    if detail {
        painter.add(Shape::line(
            sweep.clone(),
            Stroke::new(1.4, theme::with_alpha(Color32::WHITE, 0.42)),
        ));
    }
    if detail && turns < 1.5 {
        for (dot, at) in [(sweep[0], low), (sweep[samples], high)] {
            painter.circle_filled(dot, 2.0, theme::with_alpha(Color32::WHITE, 0.6));
            let away = (dot - place.center).normalized();
            let away = if away.length_sq() > 0.5 { away } else { egui::vec2(0.0, -1.0) };
            if (dot - sweep[samples / 2]).length() > 26.0 {
                painter.text(
                    dot + away * 12.0,
                    Align2::CENTER_CENTER,
                    format_si_digits(at, "Hz", 3),
                    label_font.clone(),
                    theme::TEXT_DIM,
                );
            }
        }
    }

    // Matching by hand: where to walk the dot, and which part walks it which way.
    let hand = bench.hand;
    if hand {
        hand_guides(&painter, place, ends[0], clock);
    }

    // The path: each part's, from the antenna towards the radio, drawn one after the other
    // when the chain has just changed.
    let age = (clock - bench.drawn).max(0.0);
    let progress = if count == 0 {
        0.0
    } else {
        ((age / (0.3 + 0.3 * count as f64)).min(1.0) * count as f64) as f32
    };
    let mut tip = place.at(ends[count]);
    for order in 0..count {
        let index = count - 1 - order;
        let shown = theme::ease_out((progress - order as f32).clamp(0.0, 1.0));
        if shown <= 0.0 {
            break;
        }
        let element = elements[index];
        let beyond = rf::seen_from(&elements, index + 1, load, hertz);
        let turns = match element {
            Element::Line { cable, metres } => 2.0 * metres / CABLES[cable].wavelength(hertz),
            _ => 0.5,
        };
        let steps = ((turns * 72.0).ceil() as usize).clamp(48, 3000);
        let points: Vec<Pos2> = (0..=steps)
            .map(|step| {
                let share = f64::from(shown) * step as f64 / steps as f64;
                let z = rf::seen_from(&[element.grown(share)], 0, beyond, hertz);
                place.at(rf::reflection(z, wanted))
            })
            .collect();
        let color = path_color(index, count);
        // A long cable goes round many times: drawn lightly, it is a band and not a tangle.
        let stroke = if turns > 3.0 {
            Stroke::new(1.1, theme::with_alpha(color, 0.5))
        } else {
            Stroke::new(2.2, color)
        };
        let length: f32 = points.windows(2).map(|pair| (pair[1] - pair[0]).length()).sum();
        let middle = steps / 2;
        if turns <= 3.0 && length > 30.0 && middle > 0 {
            arrow_head(
                &painter,
                points[middle],
                points[middle + 1] - points[middle - 1],
                9.0,
                color,
            );
        }
        tip = points[steps];
        painter.add(Shape::line(points, stroke));
        if shown >= 1.0 {
            painter.circle_filled(tip, 4.6, theme::CANVAS);
            painter.circle_filled(tip, 3.4, color);
        }
    }

    // The antenna, and what the radio sees: the middle is where it should be.
    let antenna = place.at(ends[count]);
    painter.circle_filled(antenna, 5.6, theme::CANVAS);
    painter.circle_filled(antenna, 4.2, Color32::WHITE);
    let beat = ((clock * 0.9).fract()) as f32;
    painter.circle_stroke(
        tip,
        8.0 + 9.0 * beat,
        Stroke::new(1.4, theme::with_alpha(theme::GOLD, 0.55 * (1.0 - beat))),
    );
    painter.circle_stroke(tip, 8.0, Stroke::new(2.0, theme::GOLD));

    // A match just found is celebrated: rings widen from the middle, where the dot now is,
    // and sparks fly from it.
    if let Some(since) = bench.matched_at.map(|at| (clock - at) as f32).filter(|since| (0.0..1.8).contains(since)) {
        for ring in 0..3 {
            let out = ((since - 0.18 * ring as f32) / 1.1).clamp(0.0, 1.0);
            if out > 0.0 && out < 1.0 {
                painter.circle_stroke(
                    place.center,
                    8.0 + 0.55 * radius * theme::ease_out(out),
                    Stroke::new(2.4 * (1.0 - out), theme::with_alpha(theme::GREEN, 0.8 * (1.0 - out))),
                );
            }
        }
        let fly = theme::ease_out(since / 0.9);
        for spark in 0..14 {
            let angle = TAU * (spark as f32 + 0.3) / 14.0;
            let way = egui::vec2(angle.cos(), angle.sin());
            let far = (26.0 + 9.0 * (spark % 3) as f32) * fly;
            painter.line_segment(
                [place.center + way * (far + 6.0), place.center + way * (far + 12.0)],
                Stroke::new(1.6, theme::with_alpha(theme::GOLD, (1.0 - since / 0.9).clamp(0.0, 1.0))),
            );
        }
        let there = (since / 0.2).min(1.0) * ((1.8 - since) / 0.4).clamp(0.0, 1.0);
        let galley = painter.layout_no_wrap("Matched!".to_owned(), theme::heading_bold(17.0), theme::GREEN);
        let plate = Rect::from_center_size(place.center - egui::vec2(0.0, 44.0), galley.size() + egui::vec2(18.0, 8.0));
        painter.rect_filled(plate, 9.0, theme::with_alpha(theme::CANVAS, 0.9 * there));
        painter.galley_with_override_text_color(plate.min + egui::vec2(9.0, 4.0), galley, theme::with_alpha(theme::GREEN, there));
        ui.ctx().request_repaint();
    }

    // What the two are, in words.
    let settled = progress >= count as f32;
    if let Some(index) = held {
        let element = elements[index];
        let size = match element {
            Element::Line { metres, .. } => format_metres(metres),
            other => format_si(other.size(), other.unit()),
        };
        let dot = place.at(ends[index]);
        tag(
            &painter,
            dot + egui::vec2(0.0, -16.0),
            Align2::CENTER_BOTTOM,
            &format!("{}  ·  {size}", element.name()),
            Color32::WHITE,
        );
    } else if settled {
        let radio = place.at(ends[0]);
        let apart = (radio - antenna).length();
        if apart < 4.0 {
            tag(
                &painter,
                antenna + egui::vec2(14.0, -12.0),
                Align2::LEFT_BOTTOM,
                "the antenna: all the radio sees",
                theme::TEXT,
            );
        } else {
            // Each on the side away from the other.
            let away = (antenna - radio) / apart;
            let side = |direction: egui::Vec2| {
                if direction.x >= 0.0 {
                    Align2::LEFT_CENTER
                } else {
                    Align2::RIGHT_CENTER
                }
            };
            tag(
                &painter,
                antenna + away * 6.0 + egui::vec2(12.0 * away.x.signum(), 12.0 * away.y),
                side(away),
                "the antenna",
                theme::TEXT,
            );
            if !hand {
                tag(
                    &painter,
                    radio - away * 6.0 - egui::vec2(15.0 * away.x.signum(), 15.0 * away.y),
                    side(-away),
                    "what the radio sees",
                    theme::GOLD,
                );
            }
        }
    }

    // The key, and what is under the pointer.
    let key = Rect::from_min_max(
        Pos2::new(rect.left() + 18.0, rect.top() + 14.0),
        Pos2::new(rect.left() + 18.0 + column, rect.bottom() - 10.0),
    );
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(key), |ui| {
        ui.spacing_mut().item_spacing.y = 7.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.label(
                RichText::new("Smith chart")
                    .font(theme::heading(20.0))
                    .color(Color32::WHITE),
            );
            ask(ui, bench, if hand { "smithhand" } else { "chart" });
            // What the signs on the chart mean folds away, once it is known.
            let (icon, tip) = if bench.key_folded {
                (Icon::Hint, "Show what the signs on the chart mean")
            } else {
                (Icon::Close, "Fold away what the signs mean")
            };
            if icons::step(ui, icon, tip, true).clicked() {
                bench.key_folded = !bench.key_folded;
                bench.heard.push(Sound::Tick);
            }
        });
        if bench.key_folded {
            return;
        }
        if hand {
            hand_key(ui, bench, rf::impedance_of(ends[0], wanted));
            return;
        }
        ui.label(
            RichText::new(format!(
                "Every place on it is an impedance. The middle is {} Ω: what this radio wants \
                 to see.",
                tidy(wanted)
            ))
            .font(theme::body(11.5))
            .line_height(Some(15.5))
            .color(theme::TEXT_DIM),
        );
        ui.add_space(4.0);
        key_row(
            ui,
            |painter, rect| {
                painter.circle_filled(rect.center(), 4.2, Color32::WHITE);
            },
            "The antenna on its own",
        );
        key_row(
            ui,
            |painter, rect| {
                painter.circle_stroke(rect.center(), 5.4, Stroke::new(2.0, theme::GOLD));
            },
            "What the radio sees",
        );
        key_row(
            ui,
            |painter, rect| {
                let (from, to) = (rect.left_center(), rect.right_center() - egui::vec2(4.0, 0.0));
                painter.line_segment([from, to], Stroke::new(2.2, PATHS[0]));
                arrow_head(painter, to, to - from, 8.0, PATHS[0]);
            },
            "What a part does. Drag the dot at its end to change the part",
        );
        if detail {
            key_row(
                ui,
                |painter, rect| {
                    painter.line_segment(
                        [rect.left_center(), rect.right_center()],
                        Stroke::new(1.4, theme::with_alpha(Color32::WHITE, 0.5)),
                    );
                },
                "The same at nearby frequencies",
            );
        }
        key_row(
            ui,
            |painter, rect| {
                painter.circle_filled(rect.center(), 6.5, theme::with_alpha(theme::GREEN, 0.12));
                dashed_circle(
                    painter,
                    rect.center(),
                    6.5,
                    Stroke::new(1.0, theme::with_alpha(theme::GREEN, 0.7)),
                );
            },
            "Good enough: inside it, nine tenths or more goes in",
        );
        if detail {
            key_row(
                ui,
                |painter, rect| {
                    element_glyph(painter, rect.expand2(egui::vec2(0.0, 1.0)), &Element::SeriesL(0.0), theme::TEXT_DIM);
                },
                "Upper half: it acts like a coil",
            );
            key_row(
                ui,
                |painter, rect| {
                    element_glyph(painter, rect.expand2(egui::vec2(0.0, 1.0)), &Element::SeriesC(0.0), theme::TEXT_DIM);
                },
                "Lower half: like a capacitor",
            );
        }

        if let Some(gamma) = pointer {
            let z = rf::impedance_of(gamma, wanted);
            let reflected = gamma.abs();
            ui.add_space(6.0);
            ui.label(small("Under the pointer"));
            ui.label(
                RichText::new(ohms(z))
                    .font(theme::mono_medium(12.5))
                    .color(Color32::WHITE),
            );
            ui.label(
                RichText::new(format!(
                    "SWR {}  ·  {} goes in",
                    figures(rf::vswr(reflected)),
                    percent(1.0 - reflected * reflected)
                ))
                .font(theme::mono(10.5))
                .color(theme::TEXT_DIM),
            );
        }
    });
}

/// The radio, the antenna and the power going between them: gold on its way out, red for
/// what comes back.
fn flow_picture(ui: &mut Ui, setup: &Setup, reading: &Reading, clock: f64) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 74.0), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter_at(rect);
    let radio = Rect::from_center_size(
        Pos2::new(rect.left() + 22.0, rect.center().y),
        egui::vec2(40.0, 40.0),
    );
    let antenna = Rect::from_center_size(
        Pos2::new(rect.right() - 46.0, rect.center().y),
        egui::vec2(40.0, 40.0),
    );
    painter.rect_filled(radio, 10.0, theme::PANEL_RAISED);
    icons::paint(&painter, radio.shrink(10.0), Icon::Chip, theme::TEXT);
    antenna_picture(&painter, antenna.shrink(6.0), setup.antenna().shape, theme::TEXT);

    let (from, to) = (radio.right() + 8.0, antenna.left() - 6.0);
    let y = rect.center().y;
    painter.line_segment(
        [Pos2::new(from, y), Pos2::new(to, y)],
        Stroke::new(1.0, theme::BORDER),
    );
    // The parts of the chain, as beads on the line, each in the colour of its path.
    let count = setup.elements.len();
    for index in 0..count {
        let x = from + (to - from) * (index as f32 + 1.0) / (count as f32 + 1.0);
        let bead = Rect::from_center_size(Pos2::new(x, y), egui::vec2(9.0, 9.0));
        painter.rect_filled(bead, 2.5, theme::PANEL);
        painter.rect_filled(bead.shrink(1.5), 1.5, path_color(index, count));
    }

    let reflected = reading.seen.gamma.abs().powi(2);
    let through = reading.seen.through;
    let span = to - from;
    let spacing = 17.0;
    let travel = (clock * 64.0) as f32;
    // On the way out, along the upper side. What the cable keeps fades away on the way.
    let mut x = travel % spacing;
    while x < span {
        let share = x / span;
        let alpha = 1.0 - (1.0 - through as f32) * share;
        painter.circle_filled(
            Pos2::new(from + x, y - 6.0),
            2.1,
            theme::with_alpha(theme::GOLD, 0.25 + 0.75 * alpha),
        );
        x += spacing;
    }
    // On the way back, along the lower side: as many of them as come back.
    if reflected > 0.004 {
        let spacing = (spacing / reflected as f32).min(span * 1.6);
        let mut x = travel % spacing;
        while x < span {
            painter.circle_filled(Pos2::new(to - x, y + 6.0), 2.1, theme::RED);
            x += spacing;
        }
    }
    // And what leaves the antenna.
    let radiates = setup.antenna().gain > -50.0;
    if radiates {
        let delivered = reading.seen.delivered() as f32;
        for wave in 0..3 {
            let phase = ((clock * 0.7 + f64::from(wave) / 3.0).fract()) as f32;
            let radius = 16.0 + 14.0 * phase;
            let points: Vec<Pos2> = (0..=12)
                .map(|step| {
                    let angle = (-38.0 + 76.0 * step as f32 / 12.0).to_radians();
                    antenna.center() + radius * egui::vec2(angle.cos(), angle.sin())
                })
                .collect();
            painter.add(Shape::line(
                points,
                Stroke::new(
                    1.5,
                    theme::with_alpha(theme::GOLD, (0.15 + 0.85 * delivered) * (1.0 - phase)),
                ),
            ));
        }
    }
}

/// Where the radio's power ends up, as one bar in three pieces.
fn power_bar(ui: &mut Ui, reading: &Reading, radiates: bool) {
    let accepted = reading.seen.accepted;
    let delivered = reading.seen.delivered();
    let kept = (accepted - delivered).max(0.0);
    let back = (1.0 - accepted).max(0.0);
    let pieces = [
        (
            delivered,
            Color32::WHITE,
            if radiates { "reaches the antenna" } else { "reaches the load" },
        ),
        (kept, Color32::from_rgb(113, 113, 122), "stays in the cable, as heat"),
        (back, theme::RED, "comes back to the radio"),
    ];
    let (bar, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 8.0), Sense::hover());
    let mut left = bar.left();
    for (share, color, _) in pieces {
        let width = bar.width() * share as f32;
        if width >= 0.5 {
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(left, bar.top()), egui::vec2(width, bar.height())),
                0.0,
                color,
            );
        }
        left += width;
    }
    ui.add_space(4.0);
    for (share, color, what) in pieces {
        if share < 0.0005 && what.starts_with("stays") {
            continue;
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let (dot, _) = ui.allocate_exact_size(egui::vec2(8.0, 14.0), Sense::hover());
            ui.painter().rect_filled(
                Rect::from_center_size(dot.center(), egui::vec2(8.0, 8.0)),
                2.0,
                color,
            );
            ui.label(
                RichText::new(format!("{:>6}", percent(share)))
                    .font(theme::mono_medium(11.5))
                    .color(Color32::WHITE),
            );
            ui.label(small(what));
        });
    }
}

/// Figures side by side, each under the word for what it is. The first is given twice the
/// room: an impedance is a long number.
fn figure_row(ui: &mut Ui, items: &[(&str, String, &str)]) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), Sense::hover());
    let unit = rect.width() / (items.len() as f32 + 1.0);
    let mut left = rect.left();
    for (index, (label, value, tip)) in items.iter().enumerate() {
        let width = if index == 0 { 2.0 * unit } else { unit };
        let cell = Rect::from_min_size(Pos2::new(left, rect.top()), egui::vec2(width, rect.height()));
        left += width;
        ui.painter().text(
            cell.left_top() + egui::vec2(0.0, 1.0),
            Align2::LEFT_TOP,
            *label,
            theme::body(11.5),
            theme::TEXT_DIM,
        );
        ui.painter().text(
            cell.left_top() + egui::vec2(0.0, 18.0),
            Align2::LEFT_TOP,
            value,
            theme::mono_medium(13.5),
            Color32::WHITE,
        );
        ui.interact(cell, ui.id().with(("bench figure", index)), Sense::hover())
            .on_hover_text(*tip);
    }
}

/// What the match is worth, in a sentence.
fn verdict(reading: &Reading) -> (Color32, String) {
    let back = percent(1.0 - reading.seen.accepted);
    let (color, mut text) = if reading.swr <= 1.2 {
        (theme::GREEN, "A very good match: almost nothing comes back.".to_owned())
    } else if reading.swr <= GOOD_SWR {
        (theme::GREEN, format!("A good match. {back} comes back, which most uses can live with."))
    } else if reading.swr <= 3.0 {
        (theme::ORANGE, format!("Usable, but {back} of the power comes back to the radio."))
    } else {
        (theme::RED, format!("A poor match: {back} of the power comes back to the radio."))
    };
    let kept = reading.seen.accepted - reading.seen.delivered();
    if kept > 0.1 {
        text.push_str(&format!(
            " The cable keeps {} of the radio's power for itself.",
            percent(kept)
        ));
    }
    (color, text)
}

/// One line of the count of decibels: what it is, and how much.
fn ledger_row(ui: &mut Ui, what: &str, amount: String, strong: bool) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 18.0), Sense::hover());
    let color = if strong { Color32::WHITE } else { theme::TEXT_DIM };
    ui.painter().text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        what,
        if strong { theme::medium(11.5) } else { theme::body(11.5) },
        color,
    );
    ui.painter().text(
        rect.right_center(),
        Align2::RIGHT_CENTER,
        amount,
        theme::mono_medium(11.5),
        if strong { Color32::WHITE } else { theme::TEXT },
    );
}

/// A number of decibels with its sign, as a count of gains and losses has them.
fn decibels(value: f64, unit: &str) -> String {
    let rounded = (value * 10.0).round() / 10.0;
    let sign = if rounded < 0.0 {
        "−"
    } else if rounded > 0.0 {
        "+"
    } else {
        ""
    };
    format!("{sign}{} {unit}", tidy(rounded.abs()))
}

/// The panel on the right: how good the match is and how far the link reaches.
fn readings_panel(ui: &mut Ui, bench: &mut Bench, clock: f64) {
    let reading = bench.setup.reading();
    let radiates = bench.setup.antenna().gain > -50.0;
    egui::ScrollArea::vertical()
        .id_salt("bench readings")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            crate::scroll::inside(ui);
            ui.set_max_width(ui.available_width() - 10.0);
            ui.spacing_mut().item_spacing.y = 4.0;
            // What the left side set up is answered here, under its own heading.
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (sign, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), Sense::hover());
                icons::paint(ui.painter(), sign, Icon::Pulse, theme::TEXT_DIM);
                ui.label(RichText::new("How good the match is").font(theme::medium(12.5)).color(theme::TEXT_DIM));
            });
            flow_picture(ui, &bench.setup, &reading, clock);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let share = percent(reading.seen.delivered());
                let number = share.trim_end_matches(" %").to_owned();
                let number = ui.painter().layout_no_wrap(number, theme::mono_medium(30.0), Color32::WHITE);
                let sign = ui.painter().layout_no_wrap("%".to_owned(), theme::medium(15.0), theme::TEXT_DIM);
                let size = egui::vec2(number.size().x + 4.0 + sign.size().x, number.size().y);
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                let sign_at = Pos2::new(
                    rect.left() + number.size().x + 4.0,
                    rect.bottom() - sign.size().y - 6.0,
                );
                ui.painter().galley(rect.min, number, Color32::WHITE);
                ui.painter().galley(sign_at, sign, theme::TEXT_DIM);
                ui.label(
                    RichText::new(if radiates {
                        "of the radio's power\nreaches the antenna"
                    } else {
                        "of the radio's power\nreaches the load"
                    })
                    .font(theme::body(12.0))
                    .line_height(Some(16.0))
                    .color(theme::TEXT_DIM),
                );
            });
            ui.add_space(4.0);
            power_bar(ui, &reading, radiates);
            ui.add_space(6.0);
            let (color, text) = verdict(&reading);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (dot, _) = ui.allocate_exact_size(egui::vec2(8.0, 18.0), Sense::hover());
                ui.painter().circle_filled(dot.center(), 3.5, color);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(text)
                            .font(theme::body(12.5))
                            .line_height(Some(18.0))
                            .color(theme::TEXT),
                    );
                });
            });

            ui.add_space(4.0);
            learn_row(
                ui,
                bench,
                &[("What comes back", "gamma"), ("SWR", "swr"), ("Return loss", "returnloss")],
            );

            if bench.detail {
                section_with(ui, Some(Icon::Pulse), "What the radio sees");
            }
            if bench.detail {
            figure_row(
                ui,
                &[
                    (
                        "Impedance",
                        ohms(reading.seen.z),
                        "The resistance and the reactance at the radio's pin, at this \
                         frequency. The radio wants the resistance it was made for and no \
                         reactance at all.",
                    ),
                    (
                        "SWR",
                        figures(reading.swr),
                        "The standing-wave ratio: 1 is a perfect match, 2 is good enough for \
                         most uses, and with nothing connected it is endless.",
                    ),
                    (
                        "Return loss",
                        if reading.return_loss > 60.0 {
                            "> 60 dB".to_owned()
                        } else {
                            format!("{} dB", tidy((reading.return_loss * 10.0).round() / 10.0))
                        },
                        "How far down what comes back is. 10 dB means a tenth of the power \
                         comes back, 20 dB a hundredth. More is better.",
                    ),
                ],
            );
            }

            section_with(ui, Some(Icon::Antenna), "How far it reaches");
            let mode = bench.setup.mode();
            let radio = bench.setup.radio();
            if radiates {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui.label(
                        RichText::new(format!("about {}", distance(reading.reach.metres)))
                            .font(theme::heading_bold(25.0))
                            .color(Color32::WHITE),
                    );
                });
                faint(
                    ui,
                    "between two stations like this one, in the open, each in sight of the other.",
                );
            } else {
                faint(ui, "A test load turns the power into heat. Nothing leaves it.");
            }
            ui.add_space(4.0);
            learn_row(
                ui,
                bench,
                &[("Decibels", "db"), ("Link budget", "linkbudget"), ("How waves travel", "propagation")],
            );
            if !bench.detail {
                ui.add_space(10.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (sign, _) = ui.allocate_exact_size(egui::vec2(14.0, 16.0), Sense::hover());
                    icons::paint(ui.painter(), sign, Icon::Hint, theme::TEXT_DIM);
                    ui.vertical(|ui| {
                        faint(
                            ui,
                            "This is the short of it. Everything at the top right shows the \
                             figures, the count of decibels, the curve across the band and the \
                             formulas.",
                        );
                    });
                });
                ui.add_space(8.0);
                return;
            }
            ui.add_space(4.0);
            ledger_row(ui, "The radio sends", decibels(radio.power, "dBm"), false);
            ledger_row(
                ui,
                "Lost on the way to the antenna",
                decibels(-reading.lost, "dB"),
                false,
            );
            if radiates {
                ledger_row(
                    ui,
                    "The antenna's gain",
                    decibels(bench.setup.antenna().gain, "dB"),
                    false,
                );
                ledger_row(
                    ui,
                    "The other station, the same again",
                    decibels(bench.setup.antenna().gain - reading.lost, "dB"),
                    false,
                );
            }
            ledger_row(ui, "Kept in hand", decibels(-bench.setup.margin, "dB"), false);
            ledger_row(
                ui,
                "Weakest signal it still hears",
                decibels(mode.sensitivity, "dBm"),
                false,
            );
            let (line, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 5.0), Sense::hover());
            ui.painter().line_segment(
                [line.left_center(), line.right_center()],
                Stroke::new(1.0, theme::BORDER),
            );
            if radiates {
                ledger_row(
                    ui,
                    "May be lost in the air",
                    format!("{} dB", tidy((reading.budget * 10.0).round() / 10.0)),
                    true,
                );
            }
            ui.add_space(6.0);
            let before = (bench.setup.height, bench.setup.margin);
            let mut began = false;
            egui::Grid::new("bench reach")
                .num_columns(2)
                .spacing([10.0, 5.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("Antennas above the ground").color(theme::TEXT_DIM));
                    let response = ui.add(
                        egui::DragValue::new(&mut bench.setup.height)
                            .speed(0.05)
                            .range(0.1..=500.0)
                            .custom_formatter(|number, _| format!("{} m", tidy(number)))
                            .custom_parser(parse_metres),
                    );
                    began |= response.drag_started() || response.gained_focus();
                    ui.end_row();
                    ui.label(RichText::new("Kept in hand").color(theme::TEXT_DIM))
                        .on_hover_text(
                            "Decibels held back for what the formulas do not know: walls, \
                             trees, rain, other radios on the same channel. 10 to 30 dB is \
                             usual.",
                        );
                    let response = ui.add(
                        egui::DragValue::new(&mut bench.setup.margin)
                            .speed(0.2)
                            .range(0.0..=60.0)
                            .custom_formatter(|number, _| format!("{} dB", tidy(number)))
                            .custom_parser(|text| {
                                text.trim().trim_end_matches("dB").trim().parse().ok()
                            }),
                    );
                    began |= response.drag_started() || response.gained_focus();
                    ui.end_row();
                });
            if began {
                let (height, margin) = (bench.setup.height, bench.setup.margin);
                bench.setup.height = before.0;
                bench.setup.margin = before.1;
                bench.remember();
                bench.setup.height = height;
                bench.setup.margin = margin;
            }
            ui.add_space(2.0);
            if radiates {
                faint(
                    ui,
                    match reading.reach.limit {
                        Limit::Space => {
                            "This near, the wave only spreads out: twice as far costs 6 dB."
                        }
                        Limit::Ground => {
                            "This far out, the echo off the ground cancels part of the wave: \
                             twice as far costs 12 dB, and higher antennas help most."
                        }
                        Limit::Horizon => {
                            "It reaches the horizon: the Earth is in the way of anything \
                             further. Only higher antennas see further."
                        }
                    },
                );
                ui.add_space(2.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (sign, _) = ui.allocate_exact_size(egui::vec2(14.0, 16.0), Sense::hover());
                    icons::paint(ui.painter(), sign.shrink2(egui::vec2(0.0, 1.0)), Icon::Warning, theme::ORANGE);
                    ui.vertical(|ui| {
                        faint(
                            ui,
                            "An estimate from the textbook formulas for flat, open ground. \
                             Indoors, through walls and trees, expect a tenth of it or less.",
                        );
                    });
                });
            }

            section_with(ui, Some(Icon::Formula), "Formulas");
            let gamma = reading.seen.gamma.abs();
            card(ui, "How much comes back", |ui| {
                formula(
                    ui,
                    vec![
                        t("Γ ="),
                        frac(
                            vec![t("Z −"), sub("Z", "0")],
                            vec![t("Z +"), sub("Z", "0")],
                        ),
                    ],
                );
                faint(
                    ui,
                    format!(
                        "Z is {} and Z₀ is {} Ω, so Γ is {} in size. Its square, {}, is the \
                         share of the power that comes back.",
                        ohms(reading.seen.z),
                        tidy(reading.wanted),
                        figures(gamma),
                        percent(gamma * gamma)
                    ),
                );
            });
            card(ui, "Standing-wave ratio", |ui| {
                formula(
                    ui,
                    vec![
                        t("SWR ="),
                        frac(vec![t("1 + |Γ|")], vec![t("1 − |Γ|")]),
                    ],
                );
                faint(
                    ui,
                    format!(
                        "With |Γ| at {}, the SWR is {}.",
                        figures(gamma),
                        figures(reading.swr)
                    ),
                );
            });
            card(ui, "Lost in the air", |ui| {
                formula(
                    ui,
                    vec![
                        t("L = 20 log"),
                        frac(vec![t("4π d")], vec![t("λ")]),
                    ],
                );
                let wave = 299_792_458.0 / bench.setup.hertz;
                faint(
                    ui,
                    format!(
                        "At {} a wave is {} long. A hundred metres of open air cost {} dB.",
                        format_si_digits(bench.setup.hertz, "Hz", 4),
                        format_si(wave, "m"),
                        tidy((rf::path_loss_db(100.0, bench.setup.hertz) * 10.0).round() / 10.0)
                    ),
                );
            });
            ui.add_space(8.0);
        });
}

/// What comes back, frequency by frequency: the dip is where the match is.
fn sweep_plot(ui: &mut Ui, bench: &mut Bench) {
    let rect = ui.available_rect_before_wrap();
    let response = ui.allocate_rect(rect, Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    let setup = bench.setup.clone();
    let radio = setup.radio();
    let (low, high) = radio.band;
    let wide = high - low;
    let (first, last) = (low - 0.6 * wide, high + 0.6 * wide);

    painter.text(
        rect.left_top() + egui::vec2(10.0, 2.0),
        Align2::LEFT_TOP,
        "What comes back, frequency by frequency",
        theme::medium(12.0),
        theme::TEXT_DIM,
    );
    painter.text(
        rect.right_top() + egui::vec2(-10.0, 3.0),
        Align2::RIGHT_TOP,
        "lower is better",
        theme::body(11.0),
        theme::TEXT_FAINT,
    );

    let plot = Rect::from_min_max(
        rect.left_top() + egui::vec2(48.0, 24.0),
        rect.right_bottom() - egui::vec2(44.0, 18.0),
    );
    painter.rect_filled(plot, 6.0, theme::CANVAS);
    const DEEPEST: f64 = 30.0;
    let x_of = |hertz: f64| plot.left() + plot.width() * ((hertz - first) / (last - first)) as f32;
    // A perfect match is endlessly deep: past the bottom of the plot the curve runs out of
    // sight.
    let y_of = |down: f64| plot.top() + plot.height() * (down.clamp(0.0, 2.0 * DEEPEST) / DEEPEST) as f32;

    // The band the radio is used in. Where it is too narrow to hold its own name, the name
    // stands beside it.
    let band = Rect::from_min_max(
        Pos2::new(x_of(radio.used.0), plot.top()),
        Pos2::new(x_of(radio.used.1).max(x_of(radio.used.0) + 2.0), plot.bottom()),
    );
    painter.rect_filled(band, 0.0, theme::PANEL_RAISED);
    let name = painter.layout_no_wrap(
        "the band in use".to_owned(),
        theme::body(10.5),
        theme::TEXT_FAINT,
    );
    let name_at = if band.width() > name.size().x + 14.0 {
        band.left_top() + egui::vec2(7.0, 3.0)
    } else {
        band.right_top() + egui::vec2(7.0, 3.0)
    };
    painter.galley(name_at, name, theme::TEXT_FAINT);
    // The shares of the power, down the left; the same in decibels, down the right.
    for (down, share) in [(0.0, "100 %"), (10.0, "10 %"), (20.0, "1 %"), (30.0, "0.1 %")] {
        let y = y_of(down);
        if down > 0.0 && down < DEEPEST {
            painter.line_segment(
                [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
                Stroke::new(1.0, Color32::from_rgb(30, 30, 34)),
            );
        }
        painter.text(
            Pos2::new(plot.left() - 6.0, y),
            Align2::RIGHT_CENTER,
            share,
            theme::mono(9.5),
            theme::TEXT_FAINT,
        );
        painter.text(
            Pos2::new(plot.right() + 6.0, y),
            Align2::LEFT_CENTER,
            format!("{down:.0} dB"),
            theme::mono(9.5),
            theme::TEXT_FAINT,
        );
    }
    // Good enough: a tenth comes back.
    painter.extend(Shape::dashed_line(
        &[
            Pos2::new(plot.left(), y_of(9.54)),
            Pos2::new(plot.right(), y_of(9.54)),
        ],
        Stroke::new(1.0, theme::with_alpha(theme::GREEN, 0.5)),
        4.0,
        4.0,
    ));

    const POINTS: usize = 160;
    let curve: Vec<Pos2> = (0..=POINTS)
        .map(|step| {
            let hertz = first + (last - first) * step as f64 / POINTS as f64;
            let seen = rf::seen(&setup.elements, setup.load_at(hertz), hertz, radio.wants);
            Pos2::new(x_of(hertz), y_of(rf::return_loss_db(seen.gamma.abs())))
        })
        .collect();
    painter
        .with_clip_rect(plot)
        .add(Shape::line(curve, Stroke::new(1.6, theme::TEXT)));

    // The frequency in use: it can be taken hold of and moved along the band.
    let reading = setup.reading();
    let x = x_of(setup.hertz);
    painter.line_segment(
        [Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())],
        Stroke::new(1.0, theme::with_alpha(theme::GOLD, 0.7)),
    );
    painter
        .with_clip_rect(plot.expand(5.0))
        .circle_filled(Pos2::new(x, y_of(reading.return_loss.min(DEEPEST))), 4.0, theme::GOLD);
    for (hertz, align) in [(first, Align2::LEFT_TOP), (last, Align2::RIGHT_TOP)] {
        painter.text(
            Pos2::new(x_of(hertz), plot.bottom() + 3.0),
            align,
            format_si_digits(hertz, "Hz", 3),
            theme::mono(9.5),
            theme::TEXT_FAINT,
        );
    }
    painter.text(
        Pos2::new(x.clamp(plot.left() + 70.0, plot.right() - 70.0), plot.bottom() + 3.0),
        Align2::CENTER_TOP,
        format_si_digits(setup.hertz, "Hz", 4),
        theme::mono_medium(9.5),
        theme::GOLD,
    );

    if response.drag_started() {
        bench.remember();
    }
    if response.dragged() || response.clicked() {
        if let Some(pointer) = response.interact_pointer_pos() {
            let share = f64::from(((pointer.x - plot.left()) / plot.width()).clamp(0.0, 1.0));
            let hertz = (first + (last - first) * share).clamp(low, high);
            if response.clicked() && !response.dragged() {
                bench.remember();
            }
            bench.setup.hertz = hertz;
        }
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    response.on_hover_text(
        "A dip is where the match is: there, little comes back. Drag to move the radio's \
         frequency along its band.",
    );
}

impl App {
    /// Puts the radio bench on the screen: with a lesson, or as it was left.
    pub(crate) fn open_radio(&mut self, lesson: Option<usize>) {
        self.home_open = false;
        match lesson {
            Some(index) => self.bench.load(index, self.clock),
            None => {
                self.bench.drawn = self.clock;
            }
        }
        if self.workspace != Workspace::Radio {
            self.bench.opened = self.clock;
            self.sound(Sound::Whoosh);
        } else {
            self.sound(Sound::Open);
        }
        self.workspace = Workspace::Radio;
    }

    /// Goes back to the circuit. The bench stays as it is, and is remembered for another
    /// day.
    pub(crate) fn leave_radio(&mut self) {
        if self.workspace == Workspace::Radio {
            self.workspace = Workspace::Circuit;
            self.keep_bench();
            self.sound(Sound::Whoosh);
        }
    }

    /// Writes the bench down with the other things that are remembered between runs.
    pub(crate) fn keep_bench(&mut self) {
        let setup = Some(self.bench.setup.clone());
        if self.settings.radio != setup {
            self.settings.radio = setup;
            self.settings.save();
        }
    }

    pub(crate) fn bench_undo(&mut self) {
        if self.bench.undo() {
            self.sound(Sound::Tick);
        }
    }

    pub(crate) fn bench_redo(&mut self) {
        if self.bench.redo() {
            self.sound(Sound::Tick);
        }
    }

    /// The Radio menu in the top bar: the bench, and the lessons to start on it.
    pub(crate) fn radio_menu(&mut self, ui: &mut Ui) {
        let mut open = None;
        let name = ui.menu_button(RichText::new("Radio").font(theme::medium(12.5)), |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.set_min_width(318.0);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(
                        RichText::new("The radio bench")
                            .font(theme::medium(13.0))
                            .color(Color32::WHITE),
                    );
                    ui.label(small("Antennas, matching and the Smith chart"));
                });
            });
            ui.add_space(6.0);
            let label = if self.workspace == Workspace::Radio {
                "The bench as it is now"
            } else {
                "The bench as you left it"
            };
            if icons::menu_row(ui, Icon::Antenna, label, "") {
                ui.close_menu();
                open = Some(None);
            }
            if icons::menu_row(ui, Icon::Chip, "Design an antenna for a board", "") {
                ui.close_menu();
                self.antenna = Some(crate::pcbant::Ask::default());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                ui.label(
                    RichText::new("Exercises to do")
                        .font(theme::body(11.5))
                        .color(theme::TEXT_FAINT),
                );
            });
            ui.add_space(2.0);
            for (index, lesson) in LESSONS.iter().enumerate() {
                if icons::menu_row(ui, Icon::Book, lesson.title, "") {
                    ui.close_menu();
                    open = Some(Some(index));
                }
            }
            ui.add_space(2.0);
        })
        .response
        .on_hover_text("The radio bench: antennas, matching, the Smith chart and how far a link reaches");
        self.spot("radio-menu", name.rect);
        if let Some(lesson) = open {
            self.open_radio(lesson);
        }
    }

    /// The two things the middle of the bench can show. The lighter patch slides to the one
    /// that is showing.
    pub(crate) fn bench_views(&mut self, ui: &mut Ui) {
        let items = [
            (BenchView::Chart, Icon::Chart, "Chart", "The Smith chart: the match, drawn"),
            (
                BenchView::Space,
                Icon::Bench,
                "3D",
                "The board, the parts and the antenna as things, and where the antenna sends",
            ),
        ];
        let widths: Vec<f32> = items
            .iter()
            .map(|(_, _, label, _)| icons::labelled_width(ui.painter(), label))
            .collect();
        let total: f32 = widths.iter().sum::<f32>() + 6.0;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(total, 32.0), Sense::hover());
        ui.painter().rect_filled(rect, 9.0, theme::CANVAS);
        self.spot("views", rect);
        // Laid out from the right, as the bar is.
        let mut left = rect.left() + 3.0;
        let mut segments = Vec::new();
        for width in &widths {
            segments.push(Rect::from_min_size(Pos2::new(left, rect.top() + 3.0), egui::vec2(*width, 26.0)));
            left += width;
        }
        let chosen = items
            .iter()
            .position(|(view, ..)| *view == self.bench.view)
            .unwrap_or(0);
        let id = ui.id().with("bench views");
        let x = ui.ctx().animate_value_with_time(id.with("x"), segments[chosen].left(), 0.16);
        let width = ui.ctx().animate_value_with_time(id.with("w"), segments[chosen].width(), 0.16);
        ui.painter().rect_filled(
            Rect::from_min_size(Pos2::new(x, rect.top() + 3.0), egui::vec2(width, 26.0)),
            7.0,
            theme::PANEL_HOVER,
        );
        for (index, ((view, icon, label, tip), segment)) in items.iter().zip(&segments).enumerate() {
            let response = ui
                .interact(*segment, id.with(index), Sense::click())
                .on_hover_text(*tip);
            let lit = ui
                .ctx()
                .animate_bool(id.with(("lit", index)), index == chosen || response.hovered());
            icons::labelled(
                ui.painter(),
                *segment,
                *icon,
                label,
                theme::mix(theme::TEXT_DIM, Color32::WHITE, lit),
            );
            if response.clicked() && self.bench.view != *view {
                self.bench.view = *view;
                self.bench.opened_view = self.clock;
                self.sound(Sound::Whoosh);
            }
        }
    }

    /// What to do next on the bench, for the bar at the bottom.
    pub(crate) fn radio_hint(&self) -> Vec<Hint> {
        if self.bench.view == BenchView::Space {
            return vec![
                Hint::Say("Drag to turn the view, scroll to come closer. The cloud is where the antenna sends."),
                Hint::Key("Chart"),
                Hint::Say("at the top goes back."),
            ];
        }
        if self.bench.hand {
            return vec![
                Hint::Say("Add a part with the five buttons, then drag its dot to a dashed circle. The next part walks it to the middle."),
                Hint::Key("Ctrl+Z"),
                Hint::Say("undoes."),
            ];
        }
        vec![
            Hint::Say("Drag a dot on the chart to change that part. The middle is a perfect match."),
            Hint::Key("Ctrl+Z"),
            Hint::Say("undoes."),
        ]
    }

    /// The bench: the chain on the left, the chart in the middle, the readings on the right.
    pub(crate) fn radio_ui(&mut self, ctx: &egui::Context) {
        let clock = self.clock;
        self.bench.snap();
        let shown = theme::ease_out(((clock - self.bench.opened) / 0.2) as f32);
        let side = |left: i8, right: i8| {
            Frame::new().fill(theme::PANEL).inner_margin(Margin {
                left,
                right,
                top: 6,
                bottom: 6,
            })
        };
        let chain = egui::SidePanel::left("bench chain")
            .exact_width(292.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(side(12, 2))
            .show(ctx, |ui| {
                if shown < 1.0 {
                    ui.set_opacity(0.25 + 0.75 * shown);
                }
                chain_panel(ui, &mut self.bench, clock);
            });
        let readings = egui::SidePanel::right("bench readings")
            .exact_width(292.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(side(14, 4))
            .show(ctx, |ui| {
                if shown < 1.0 {
                    ui.set_opacity(0.25 + 0.75 * shown);
                }
                // Kisla's room is at the head of this panel too.
                self.lab_ui(ui);
                let under = ui.available_rect_before_wrap();
                readings_panel(ui, &mut self.bench, clock);
                crate::mascot::shade_under(ui, under);
            });
        let sweep = self.bench.detail.then(|| {
            egui::TopBottomPanel::bottom("bench sweep")
                .exact_height(138.0)
                .show_separator_line(false)
                .frame(
                    Frame::new()
                        .fill(theme::PANEL)
                        .inner_margin(Margin::symmetric(8, 6)),
                )
                .show(ctx, |ui| sweep_plot(ui, &mut self.bench))
                .response
                .rect
        });
        let chart = egui::CentralPanel::default()
            .frame(Frame::new().fill(theme::CANVAS))
            .show(ctx, |ui| {
                if shown < 1.0 {
                    ui.set_opacity(shown);
                }
                match self.bench.view {
                    BenchView::Chart => chart(ui, &mut self.bench, clock),
                    BenchView::Space => self.space_ui(ui),
                }
            });
        // Where the parts of the bench are, for a lesson to put its light on.
        for (name, rect) in [
            ("chain", chain.response.rect),
            ("readings", readings.response.rect),
            ("chart", chart.response.rect),
        ] {
            self.spot(name, rect);
        }
        if let Some(rect) = sweep {
            self.spot("sweep", rect);
        }
        for (name, rect) in std::mem::take(&mut self.bench.spots) {
            self.spot(name, rect);
        }

        // A lesson to watch was asked for.
        if let Some(id) = self.bench.wants.take() {
            if let Some(index) = crate::tour::TOURS.iter().position(|tour| tour.id == id) {
                self.request(crate::shell::Leaving::Tour(index));
            }
        }
        // What happened on the bench this frame is heard and said.
        for sound in std::mem::take(&mut self.bench.heard) {
            self.sound(sound);
        }
        for text in std::mem::take(&mut self.bench.told) {
            self.toast(&text, theme::TEXT_DIM);
        }
        let good = self.bench.setup.reading().swr <= GOOD_SWR;
        if good && !self.bench.was_good {
            self.sound(Sound::Solved);
            // Parts that were put in did it: that is a match found, and worth a cheer.
            if self.bench.setup.elements.iter().any(|element| !element.is_cable()) {
                self.bench.matched_at = Some(clock);
                self.lab.notice(crate::mascot::Event::Matched);
            }
        }
        self.bench.was_good = good;
    }

    /// The state of the bench, for a script to save and a test to read.
    pub(crate) fn radio_dump(&self) -> serde_json::Value {
        let setup = &self.bench.setup;
        let reading = setup.reading();
        let elements: Vec<serde_json::Value> = setup
            .elements
            .iter()
            .map(|element| {
                let cable = match element {
                    Element::Line { cable, .. } => Some(CABLES[*cable].name),
                    _ => None,
                };
                serde_json::json!({
                    "kind": element.name(),
                    "size": element.size(),
                    "cable": cable,
                })
            })
            .collect();
        serde_json::json!({
            "lesson": self.bench.lesson.map(|index| LESSONS[index].id),
            "radio": setup.radio().name,
            "mode": setup.mode().name,
            "antenna": setup.antenna().name,
            "hertz": setup.hertz,
            "elements": elements,
            "wanted": reading.wanted,
            "load": [reading.load.re, reading.load.im],
            "z": [reading.seen.z.re, reading.seen.z.im],
            "swr": reading.swr,
            "return_loss": reading.return_loss,
            "accepted": reading.seen.accepted,
            "delivered": reading.seen.delivered(),
            "budget": reading.budget,
            "reach": reading.reach.metres,
            "limit": format!("{:?}", reading.reach.limit),
            "dots": self.bench.dots.iter().map(|dot| [dot.x, dot.y]).collect::<Vec<_>>(),
            "detail": self.bench.detail,
            "hand": self.bench.hand,
            "real": self.bench.real,
            "view": if self.bench.view == BenchView::Space { "3d" } else { "chart" },
            "coach": coach(reading.seen.z, reading.wanted, setup.hertz).0,
            "goals": self.bench.lesson.map(|index| {
                LESSONS[index].goals.iter().map(|goal| (goal.met)(setup)).collect::<Vec<_>>()
            }),
            "undo": self.bench.undo.len(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lessons_point_at_the_parts_they_name() {
        assert!(RADIOS[ESP32].name.starts_with("ESP32-S3"));
        assert!(RADIOS[NRF24].name.starts_with("nRF24"));
        assert!(RADIOS[LORA_433].name.contains("433"));
        assert!(RADIOS[LORA_915].name.contains("915"));
        assert_eq!(ANTENNAS[CHIP].shape, Kind::Chip);
        assert_eq!(ANTENNAS[WHIP].shape, Kind::Whip);
        assert_eq!(ANTENNAS[DIPOLE].shape, Kind::Dipole);
        assert_eq!(ANTENNAS[FOLDED].shape, Kind::Folded);
        assert_eq!(ANTENNAS[YAGI_5].shape, Kind::Yagi(5));
        assert_eq!(ANTENNAS[SPRING].shape, Kind::Coil);
        assert!(CABLES[MICRO_COAX].name.contains("micro"));
        assert_eq!(CABLES[RG174].name, "RG-174");
        assert_eq!(CABLES[RG58].name, "RG-58");
        // Every lesson has its own name, and is set up within what the tables hold.
        for (index, lesson) in LESSONS.iter().enumerate() {
            assert!(LESSONS[..index].iter().all(|other| other.id != lesson.id));
            let mut bench = Bench::default();
            bench.load(index, 0.0);
            assert_eq!(bench.setup.clone().sane(), bench.setup, "{}", lesson.id);
            assert!(lesson.task.len() > 80 && lesson.task.len() < 420, "{}", lesson.id);
        }
    }

    #[test]
    fn every_lesson_says_what_is_true_of_it() {
        let reading = |id: &str| {
            let index = LESSONS.iter().position(|lesson| lesson.id == id).unwrap();
            let mut bench = Bench::default();
            bench.load(index, 0.0);
            (bench.setup.reading(), bench)
        };
        // The chip antenna as its lesson gives it: 28 − j22 Ω, below the middle.
        let (chip, mut bench) = reading("chip");
        assert_eq!(ohms(chip.load), "28.0 − j22.0 Ω");
        assert!(chip.seen.gamma.im < 0.0);
        assert!(chip.swr > 2.0 && chip.swr < 2.2);
        // Matched, it is in the middle; rounded to parts that are sold, it stays good.
        assert!(bench.match_it(1.0));
        assert_eq!(bench.setup.elements.len(), 2);
        assert!(bench.setup.reading().swr < 1.001);
        assert!(bench.round());
        assert!(bench.setup.reading().swr < 1.1, "{}", bench.setup.reading().swr);
        // One of the inductors in the drawer does nearly as well, the smaller one better.
        let (drawer, mut bench) = reading("drawer");
        bench.setup.elements[0] = Element::SeriesL(2.0e-9);
        assert!(drawer.swr < chip.swr);
        assert!(bench.setup.reading().swr < drawer.swr);
        // The spring is not 50 Ω; matching it reaches further, and SF12 further still.
        let (lora, mut bench) = reading("lora");
        assert!(lora.swr > 2.0);
        assert!(bench.match_it(1.0));
        let matched = bench.setup.reading();
        assert!(matched.reach.metres > lora.reach.metres);
        bench.setup.mode = 2;
        assert!((bench.setup.reading().budget - matched.budget - 13.0).abs() < 1e-9);
        assert!(bench.setup.reading().reach.metres > matched.reach.metres);
        // A cable of the right kind turns the dot and hardly changes what comes back.
        let (cable, mut bench) = reading("cable");
        bench.setup.elements[0] = bench.setup.elements[0].with_size(2.11);
        let longer = bench.setup.reading();
        assert!((longer.swr - cable.swr).abs() < 0.02);
        assert!((longer.seen.z.im - cable.seen.z.im).abs() > 20.0);
        // A good SWR on a long thin cable, and a tenth of the power at the antenna.
        let (lies, mut bench) = reading("swr");
        assert!(lies.swr < 1.15, "{}", lies.swr);
        assert!(lies.seen.delivered() < 0.11 && lies.seen.delivered() > 0.08);
        bench.setup.elements[0] = Element::Line { cable: 7, metres: 10.0 };
        assert_eq!(CABLES[7].name, "LMR-400");
        assert!(bench.setup.reading().seen.delivered() > 0.6);
        // The whip on a 50 Ω radio: not matched, and good enough.
        let (nrf, _) = reading("nrf");
        assert!(nrf.swr > 1.3 && nrf.swr <= GOOD_SWR);
        // The folded dipole is about six times too much, and half the power comes back.
        let (folded, mut bench) = reading("folded");
        assert!(folded.swr > 5.5 && folded.swr < 6.0);
        assert!((folded.seen.accepted - 0.5).abs() < 0.01);
        // Matched at one frequency, it is not matched 5 % further up.
        assert!(bench.match_it(1.0));
        let setup = &bench.setup;
        let above = 1.05 * setup.hertz;
        let there = rf::seen(&setup.elements, setup.load_at(above), above, setup.radio().wants);
        assert!(rf::vswr(there.gamma.abs()) > 1.4);
    }

    #[test]
    fn the_bench_undoes_and_redoes() {
        let mut bench = Bench::default();
        let start = bench.setup.clone();
        assert!(!bench.undo());
        assert!(bench.add(Element::SeriesL(0.0), 0.0));
        assert_eq!(bench.setup.elements.len(), 1);
        // The new part does something at this frequency, and is a size that is sold.
        let added = bench.setup.elements[0];
        let reactance = added.reactance(bench.setup.hertz).unwrap();
        assert!(reactance > 20.0 && reactance < 50.0, "{reactance}");
        assert_eq!(added.rounded(), added);
        assert!(bench.match_it(0.0));
        assert!(bench.clear(0.0));
        assert!(bench.setup.elements.is_empty());
        assert!(!bench.clear(0.0));
        assert!(bench.undo());
        assert_eq!(bench.setup.elements.len(), 2);
        assert!(bench.undo());
        assert_eq!(bench.setup.elements, vec![added]);
        assert!(bench.undo());
        assert_eq!(bench.setup, start);
        assert!(!bench.undo());
        assert!(bench.redo() && bench.redo() && bench.redo());
        assert!(bench.setup.elements.is_empty());
        assert!(!bench.redo());
        // Asked twice, a match is made the other way.
        bench.load(0, 0.0);
        assert!(bench.match_it(0.0));
        let first = bench.setup.elements.clone();
        assert!(bench.match_it(0.0));
        assert_ne!(bench.setup.elements, first);
        assert!(bench.setup.reading().swr < 1.001);
        // The bench takes six parts and no more.
        bench.load(0, 0.0);
        for _ in 0..MOST_PARTS {
            assert!(bench.add(Element::ShuntC(0.0), 0.0));
        }
        assert!(!bench.add(Element::ShuntC(0.0), 0.0));
    }

    #[test]
    fn a_saved_bench_comes_back_and_a_broken_one_is_mended() {
        let mut bench = Bench::default();
        bench.load(4, 0.0);
        bench.setup.margin = 12.0;
        let text = serde_json::to_string(&bench.setup).unwrap();
        let back: Setup = serde_json::from_str(&text).unwrap();
        assert_eq!(back, bench.setup);
        // A set-up from a file that points past the tables is brought back inside them.
        let odd: Setup = serde_json::from_str(
            r#"{"radio": 99, "mode": 7, "hertz": 5.0, "antenna": 40,
                "elements": [{"Line": {"cable": 50, "metres": 1.0}}, {"SeriesL": -1.0}],
                "height": -3.0, "margin": 900.0}"#,
        )
        .unwrap();
        let mended = odd.sane();
        assert_eq!(mended.radio, RADIOS.len() - 1);
        assert_eq!(mended.antenna, ANTENNAS.len() - 1);
        assert!(mended.mode < mended.radio().modes.len());
        assert_eq!(mended.hertz, mended.radio().hertz);
        assert_eq!(mended.elements, vec![Element::Line { cable: CABLES.len() - 1, metres: 1.0 }]);
        assert_eq!((mended.height, mended.margin), (0.1, 60.0));
        assert!(mended.reading().swr.is_finite());
        // Nothing at all in the file gives the first lesson's bench.
        let empty: Setup = serde_json::from_str("{}").unwrap();
        assert_eq!(empty, Setup::default());
    }

    #[test]
    fn matching_by_hand_is_coached_as_it_is_done_on_paper() {
        let hertz = 2.45e9;
        // The chip antenna of the first exercise, on a radio that wants 35 Ω: outside both
        // circles, so either kind of part may come first.
        assert_eq!(coach(rf::cx(28.0, -22.0), 35.0, hertz).0, "Two ways from here");
        // More resistance than the radio wants: inside the r = 1 circle.
        assert_eq!(coach(rf::cx(292.0, 0.0), 50.0, hertz).0, "Inside the r = 1 circle");
        // Less: inside the g = 1 circle.
        assert_eq!(coach(rf::cx(12.0, 0.0), 50.0, hertz).0, "Inside the g = 1 circle");
        // On the r = 1 circle with 36 Ω of coil left: a capacitor of as many ohms in series.
        let (state, advice) = coach(rf::cx(35.0, 36.0), 35.0, hertz);
        assert_eq!(state, "On the r = 1 circle");
        assert!(advice.contains("capacitor in series") && advice.contains("1.8"), "{advice}");
        // On the g = 1 circle: y = 1 − j0.5, so a capacitor to ground of 70 Ω.
        let on_g = rf::cx(1.0, -0.5).recip();
        let (state, advice) = coach(rf::cx(on_g.re * 35.0, on_g.im * 35.0), 35.0, hertz);
        assert_eq!(state, "On the g = 1 circle");
        assert!(advice.contains("capacitor to ground") && advice.contains("70.0 Ω"), "{advice}");
        assert_eq!(coach(rf::cx(35.2, 0.3), 35.0, hertz).0, "Matched");
        assert_eq!(unitless(rf::cx(0.8, -0.63)), "0.80 − j0.63");
    }

    #[test]
    fn the_bench_takes_parts_and_sizes_as_a_lesson_asks_for_them() {
        let mut bench = Bench::default();
        bench.load(0, 0.0);
        bench.ask("hand", "on", 0.0);
        bench.ask("add", "coil", 0.0);
        bench.ask("size", "0=2.4n", 0.0);
        bench.ask("add", "capacitor-to-ground", 0.0);
        bench.ask("size", "0=1p", 0.0);
        assert!(bench.hand);
        assert_eq!(bench.setup.elements, vec![Element::ShuntC(1e-12), Element::SeriesL(2.4e-9)]);
        // The two parts of the lesson match the antenna, and both are sizes that are sold.
        assert!(bench.setup.reading().swr < 1.1);
        bench.ask("real", "on", 0.0);
        bench.snap();
        assert_eq!(bench.setup.elements, vec![Element::ShuntC(1e-12), Element::SeriesL(2.4e-9)]);
        // With only sizes that are sold, a part of any size becomes the nearest one.
        bench.ask("size", "1=2.3n", 0.0);
        bench.snap();
        assert_eq!(bench.setup.elements[1], Element::SeriesL(2.3e-9).rounded());
        // A size for a part that is not there changes nothing.
        let before = bench.setup.clone();
        bench.ask("size", "7=1n", 0.0);
        assert_eq!(bench.setup, before);
        bench.ask("view", "3d", 1.0);
        assert_eq!(bench.view, BenchView::Space);
        bench.ask("antenna", "6", 1.0);
        assert_eq!(bench.setup.antenna().name, "Yagi-Uda, 5 elements");
    }

    #[test]
    fn numbers_are_written_as_people_read_them() {
        assert_eq!(ohms(rf::cx(34.98, 0.01)), "35.0 Ω");
        assert_eq!(ohms(rf::cx(292.0, 0.0)), "292 Ω");
        assert_eq!(ohms(rf::cx(7.5, 12.25)), "7.50 + j12.2 Ω");
        assert_eq!(percent(1.0), "100 %");
        assert_eq!(percent(0.8804), "88 %");
        assert_eq!(percent(0.0941), "9.4 %");
        assert_eq!(percent(0.0012), "0.1 %");
        assert_eq!(percent(0.0004), "0.04 %");
        assert_eq!(percent(0.00001), "0 %");
        assert_eq!(distance(502.3), "500 m");
        assert_eq!(distance(2810.0), "2.8 km");
        assert_eq!(distance(12_400.0), "12 km");
        assert_eq!(distance(86.0), "86 m");
        assert_eq!(distance(0.2), "less than a metre");
        assert_eq!(format_metres(2.0), "2 m");
        assert_eq!(format_metres(0.031), "31 mm");
        assert_eq!(format_metres(10.25), "10.25 m");
        assert_eq!(parse_metres("2 m"), Some(2.0));
        assert_eq!(parse_metres("31 mm"), Some(0.031));
        assert_eq!(parse_metres("30cm"), Some(0.3));
        assert_eq!(parse_metres("1,5"), Some(1.5));
        assert_eq!(parse_metres("long"), None);
        assert_eq!(decibels(-0.56, "dB"), "−0.6 dB");
        assert_eq!(decibels(20.0, "dBm"), "+20 dBm");
        assert_eq!(decibels(0.0, "dB"), "0 dB");
        assert_eq!(tidy(17.5), "17.5");
        assert_eq!(tidy(35.0), "35");
        assert!((watts(20.0) - 0.1).abs() < 1e-12);
    }
}
