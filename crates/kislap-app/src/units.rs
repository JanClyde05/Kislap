//! Parts that are more than one device of the solver, and parts that do something of their
//! own beside it: regulators, the 555, comparators, bridges, relays, transformers, JFETs,
//! thyristors, optocouplers, lamps and fuses.
//!
//! Each part number is a line of [`UNITS`]. What it is to the solver is put together by
//! [`build`] from the devices there are: a bridge is four diodes, a transformer a coupling
//! with the current that magnetises its core and the resistance of its wire, a JFET a
//! transistor with a gate that is a diode. What has a memory or a moving part (the latch of
//! a 555, the armature of a relay, a thyristor that stays on) is looked after beside the
//! solver, after every step of it: see `unitlive.rs`.
//!
//! The numbers are the typical ones of the datasheets, written from memory of them and not
//! copied from a file: where a datasheet gives a range, a part of the simulation is the
//! one in the middle of it.

use crate::doc::{pin, PinDef, Thermal};
use kislap_sim::{
    format_reading, format_si, BjtModel, Circuit, DeviceKind, DiodeModel, MosModel, OpAmpModel, OptoModel, RegModel, Waveform,
};

/// What sort of part a unit is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    Regulator,
    Timer,
    Comparator,
    Bridge,
    Relay,
    Transformer,
    Jfet,
    Darlington,
    Scr,
    Triac,
    Diac,
    Opto,
    Lamp,
    Fuse,
    /// A microphone: sound in, a small voltage out.
    Microphone,
    Cell,
    /// A small board with a sensor on it and what the sensor needs around it.
    Module,
    /// A small motor with brushes, with or without a gearbox.
    Motor,
    /// What stands between a board and a motor: two bridges of four switches each, which
    /// turn a motor either way with a current no pin gives.
    Driver,
    /// A motor with its gears, its driver and something that knows where its horn is, all
    /// in one case: it goes where the width of a pulse says, and stays there.
    Servo,
    /// A relay on a small board, with the transistor that switches its coil for a pin.
    RelayBoard,
    /// A MOSFET on a small board, which switches a load to ground for a pin.
    FetBoard,
    /// Seven switches to ground in one chip, each with its diode: the ULN2003A, and the
    /// small board that is sold with a stepper.
    Sinks,
    /// A motor that turns a step for every change of which of its coils carry current.
    Stepper,
    /// A motor without brushes: three windings that stand still around magnets that turn,
    /// and nothing that switches them but what is outside it.
    Brushless,
    /// What switches the three windings of a brushless motor in turn, as fast as it
    /// turns, with as much of the battery as a pulse asks for: a speed controller.
    Esc,
    /// A radio on a small board that a sketch speaks to over the four-wire bus.
    Radio,
}

/// What a cell is made of. It says how its voltage falls as it empties, how much more
/// stays inside it then, and whether it can be filled again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chem {
    /// Zinc and manganese dioxide in lye, the common cell: 1.5 V on its label, and a
    /// voltage that falls all the way as it empties.
    Alkaline,
    /// Lithium and manganese dioxide, the coin: 3 V, and nearly level until it is spent.
    LithiumCoin,
    /// Lithium-ion: 4.2 V full, 3.6 V on its label, and done at 3 V. It is charged again.
    LithiumIon,
    /// Nickel and metal hydride: 1.2 V and level. It is charged again.
    NickelHydride,
}

/// The shares of what a cell holds at which its voltage is given, from full to empty.
const CELL_SHARES: [f64; 8] = [1.0, 0.9, 0.8, 0.6, 0.4, 0.2, 0.1, 0.0];
/// How much more a cell holds than its sheet counts, as a share of that: what is still in
/// it where the sheet calls it empty. Over this its voltage falls away to nothing. No
/// sheet gives it: their curves end where they stop counting, and are steep there.
pub const CELL_BEYOND: f64 = 0.03;
/// In how many terms what is on its way through a cell is counted: ten, as in the paper
/// the sum is from (Rakhmatov and Vrudhula, 2001).
pub const CELL_TERMS: usize = 10;
/// How warm the sheets of the cells have them, °C.
pub const CELL_SHEET_CELSIUS: f64 = 21.0;

/// How many times faster something goes at `celsius` than at the temperature of the
/// sheets, where it goes with temperature as chemistry does, with an energy in kJ/mol.
pub fn quickens(kilojoules: f64, celsius: f64) -> f64 {
    const GAS: f64 = 8.314_462_618;
    (-kilojoules * 1000.0 / GAS * (1.0 / (celsius + 273.15) - 1.0 / (CELL_SHEET_CELSIUS + 273.15))).exp()
}

/// What a cell holds, and how much of that can be had just now. What is drawn is taken
/// where the plates of the cell meet what is between them, and what is deeper has to come
/// there first: a cell that is drawn on hard runs low at that place while most of what it
/// holds is still in it, and fills up there again when it rests. This is the diffusion of
/// Rakhmatov and Vrudhula in one dimension, written as their sum: each term a share that
/// builds with the drain and fades by itself, the n-th of them n² times as fast.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Charge {
    /// The share of what it holds that is left.
    pub left: f64,
    /// What is still on its way, term by term, each as a share.
    pub deep: [f64; CELL_TERMS],
}

impl Charge {
    /// A cell with so much left that has rested: all of it can be had.
    pub fn new(left: f64) -> Self {
        Self { left, deep: [0.0; CELL_TERMS] }
    }

    /// One with so much left of which `held` cannot be had yet, spread over the terms as
    /// a steady drain leaves them: each a share of it that falls with the square of its
    /// number.
    pub fn held_back(left: f64, held: f64) -> Self {
        let whole: f64 = (1..=CELL_TERMS).map(|n| 1.0 / (n * n) as f64).sum();
        let mut deep = [0.0; CELL_TERMS];
        for (index, term) in deep.iter_mut().enumerate() {
            let n = (index + 1) as f64;
            *term = 0.5 * held / (n * n * whole);
        }
        Self { left, deep }
    }

    /// The share that is in the cell and cannot be had yet.
    pub fn held(&self) -> f64 {
        2.0 * self.deep.iter().sum::<f64>()
    }

    /// How full the cell is where it is drawn from: its voltage goes with this.
    pub fn level(&self) -> f64 {
        self.left - self.held()
    }

    /// So many hours pass while `drain` shares of what it holds are drawn an hour: less
    /// than nothing fills it. `rate` is how fast what is deep comes up, an hour, and
    /// `None` where nothing is held back. `shelf` is what it loses by itself, shares an
    /// hour. Each term is taken to where it would be after that long, exactly, so a
    /// long step and many short ones end in the same place.
    pub fn pass(&mut self, drain: f64, hours: f64, rate: Option<f64>, shelf: f64) {
        if hours <= 0.0 {
            return;
        }
        if let Some(rate) = rate.filter(|rate| *rate > 0.0) {
            for (index, term) in self.deep.iter_mut().enumerate() {
                let fades = rate * ((index + 1) * (index + 1)) as f64;
                // The share of the way to where it settles that it goes in this time.
                let gone = -(-fades * hours).exp_m1();
                *term += (drain / fades - *term) * gone;
            }
        }
        // It goes on past where its sheet stops counting, by the little that is left then.
        self.left = (self.left - (drain + shelf) * hours).clamp(-CELL_BEYOND, 1.0);
    }
}

impl Chem {
    /// What one cell gives with nothing drawn from it, V, at each of `CELL_SHARES`.
    /// `docs/RESEARCH.md`, 15, has where each row is from.
    const fn volts(self) -> [f64; 8] {
        match self {
            Chem::Alkaline => [1.62, 1.46, 1.365, 1.28, 1.27, 1.185, 0.88, 0.86],
            Chem::LithiumCoin => [3.20, 3.05, 3.00, 2.95, 2.90, 2.80, 2.60, 2.00],
            Chem::LithiumIon => [4.20, 4.06, 3.98, 3.87, 3.79, 3.74, 3.68, 3.00],
            Chem::NickelHydride => [1.40, 1.32, 1.28, 1.26, 1.24, 1.21, 1.17, 1.00],
        }
    }

    /// How much more stays inside an empty cell than inside a full one, as so many times
    /// what is inside the full one: it grows with the square of what has been taken.
    const fn grows(self) -> f64 {
        match self {
            Chem::Alkaline => 13.0,
            Chem::LithiumCoin => 1.7,
            Chem::LithiumIon | Chem::NickelHydride => 1.0,
        }
    }

    /// Whether a current into it fills it again.
    pub const fn charges(self) -> bool {
        matches!(self, Chem::LithiumIon | Chem::NickelHydride)
    }

    /// How fast what is deep inside a cell comes to where it is drawn from, as a rate an
    /// hour at the temperature of its sheet. An alkaline cell gives less the harder it is
    /// drawn on, and comes back when it rests: what it gives has to find its way through
    /// it first. `None` for the kinds whose sheets show next to nothing of that.
    /// `docs/RESEARCH.md`, 20, has the handbook this figure is held against.
    pub const fn comes_up(self) -> Option<f64> {
        match self {
            Chem::Alkaline => Some(1.6),
            Chem::LithiumCoin | Chem::LithiumIon | Chem::NickelHydride => None,
        }
    }

    /// With how much energy that rate, and what is inside the cell, go with how warm the
    /// cell is, kJ/mol: in the cold the first falls and the second grows.
    pub const fn with_the_cold(self) -> (f64, f64) {
        match self {
            Chem::Alkaline => (46.0, 10.0),
            Chem::LithiumCoin | Chem::LithiumIon | Chem::NickelHydride => (0.0, 0.0),
        }
    }

    /// What it loses in a year on the shelf at 0 °C, at 20 °C and at 40 °C, as shares of
    /// what it holds. The alkaline figures are read off the chart of the handbook, the
    /// coin has the one figure of its sheet, the NiMH cell what its maker states for this
    /// kind (70 % left after ten years), and the sheet of the lithium-ion cell has none
    /// for a room.
    pub const fn on_the_shelf(self) -> [f64; 3] {
        match self {
            Chem::Alkaline => [0.0035, 0.02, 0.044],
            Chem::LithiumCoin => [0.01, 0.01, 0.01],
            Chem::NickelHydride => [0.035, 0.035, 0.035],
            Chem::LithiumIon => [0.0, 0.0, 0.0],
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Chem::Alkaline => "alkaline",
            Chem::LithiumCoin => "lithium and manganese dioxide",
            Chem::LithiumIon => "lithium-ion",
            Chem::NickelHydride => "nickel and metal hydride",
        }
    }

    /// What one cell gives with nothing drawn from it when so much of it is left, V.
    pub fn cell_volts(self, left: f64) -> f64 {
        let volts = self.volts();
        if left < 0.0 {
            // Past where its sheet stops counting: the little that is left goes with the
            // voltage, and then there is neither.
            return volts[CELL_SHARES.len() - 1] * (1.0 + left / CELL_BEYOND).max(0.0);
        }
        let left = left.min(1.0);
        for index in 1..CELL_SHARES.len() {
            if left >= CELL_SHARES[index] {
                let (high, low) = (CELL_SHARES[index - 1], CELL_SHARES[index]);
                return volts[index] + (left - low) / (high - low) * (volts[index - 1] - volts[index]);
            }
        }
        volts[CELL_SHARES.len() - 1]
    }
}

/// What a part number does, with its numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Model {
    /// It holds `volts` at its output. `dropout` is how far its input has to be above
    /// that, `limit` the most it passes, `own` what it draws for itself, `most` the input
    /// it stands. An adjustable one holds `volts` between its output and its adjust leg.
    Regulator {
        volts: f64,
        dropout: f64,
        limit: f64,
        own: f64,
        most: f64,
        negative: bool,
        adjustable: bool,
        enable: bool,
    },
    /// A 555. `cmos` is the kind that reaches both rails and draws next to nothing.
    Timer { cmos: bool, least: f64, most: f64 },
    /// `open` is an open collector, which only pulls down; `sink` the current it pulls
    /// with; `seconds` how long it takes to answer.
    Comparator {
        open: bool,
        sink: f64,
        seconds: f64,
        least: f64,
        most: f64,
    },
    /// Four diodes in one case, for so many amperes and volts.
    Bridge { amps: f64, volts: f64 },
    /// A coil for `volts` with `ohms` of wire, and a contact for `amps`.
    Relay { volts: f64, ohms: f64, amps: f64 },
    /// From `primary` volts to `secondary` volts at `amps`, both as a meter reads them
    /// (RMS) with the full load on. `tapped` has a middle leg on its second winding.
    Transformer {
        primary: f64,
        secondary: f64,
        amps: f64,
        tapped: bool,
    },
    /// `idss` is its current with the gate on the source, `pinch` the gate voltage that
    /// shuts it, as a magnitude.
    Jfet { n_channel: bool, idss: f64, pinch: f64 },
    /// Two transistors in one case, the first feeding the base of the second: `gain` is
    /// what the two make together.
    Darlington { npn: bool, gain: f64, amps: f64, volts: f64 },
    /// `gate` is the gate current that fires it, `hold` the current below which it lets go.
    Scr { amps: f64, volts: f64, gate: f64, hold: f64 },
    Triac { amps: f64, volts: f64, gate: f64, hold: f64 },
    /// It breaks over at `volts`, either way.
    Diac { volts: f64 },
    /// `transfer` is the current of its transistor for each ampere through its LED.
    Opto { transfer: f64 },
    /// A filament for `volts` that takes `watts` there.
    Lamp { volts: f64, watts: f64 },
    Fuse { amps: f64, slow: bool },
    /// An electret microphone: a capsule with a transistor in it. `sensitivity` is what
    /// it gives for a pascal of sound, V, across `load` ohms at its plus leg, and `amps`
    /// what it takes there.
    Microphone { sensitivity: f64, load: f64, amps: f64 },
    /// A cell, or a row of them in one case: `cells` of `chem`, one after the other. The
    /// row holds `amp_hours` when it is full, has `ohms` inside it when it is fresh, and
    /// is made to give `most` amperes.
    Cell { chem: Chem, cells: u8, amp_hours: f64, ohms: f64, most: f64 },
    /// An MPU-6050 on its board: it measures how it is held and how it is moved, and a
    /// sketch reads it over two wires. `small` is the board with six pads, without the
    /// two for a second sensor behind it.
    Motion { small: bool },
    /// A motor with brushes, by the figures it is sold with. On `volts`, with nothing on
    /// it, the shaft that comes out turns `rpm` times a minute and the motor takes `idle`
    /// amperes; held still it takes `stall` and pushes with `torque` newton metres.
    /// `ratio` is its gearbox: so many turns of the motor inside to one of the shaft, and 1
    /// where there is none.
    Motor {
        volts: f64,
        rpm: f64,
        idle: f64,
        stall: f64,
        torque: f64,
        ratio: f64,
    },
    /// Two bridges of four switches each, for two motors that are to turn either way.
    /// Which chip it is says everything else ([`Bridges::spec`]).
    Driver { chip: Bridges },
    /// A servo, by the figures it is sold with, all at `volts`: `sixty` seconds for sixty
    /// degrees with nothing on its horn, `idle` amperes while it does that, `stall` when
    /// it is held, `quiet` at rest, and `torque` newton metres held still. `band` is how
    /// far a pulse may be from where it stands before it moves, in all, s. `endless` has
    /// no stop: the pulse sets how fast it turns, and which way.
    Servo {
        volts: f64,
        sixty: f64,
        idle: f64,
        stall: f64,
        quiet: f64,
        torque: f64,
        band: f64,
        most: f64,
        endless: bool,
    },
    /// The blue relay of five volts on its small board: the transistor that switches its
    /// coil, the diode across the coil, and a light. `low` is the kind that is switched
    /// on by a low level, through an optocoupler; the other is switched on by a high one.
    RelayBoard { low: bool },
    /// A MOSFET on its small board, between a load and ground: which one says the rest
    /// ([`Fets::spec`]).
    FetBoard { fet: Fets },
    /// A ULN2003A: seven transistor pairs that each switch a load to ground, with a
    /// diode from each output to a pin they share. `board` is the small board that comes
    /// with a 28BYJ-48: four of the seven, a light for each, and the supply of the motor.
    Sinks { board: bool },
    /// A stepper with four coils that share one wire, by the figures it is sold with:
    /// each coil has `ohms` and is made for `volts`; the motor inside makes `steps` whole
    /// steps a turn, and its gears turn the shaft that comes out `ratio` times slower.
    /// `torque` is what that shaft holds against with two coils on their voltage, N·m.
    Stepper {
        volts: f64,
        ohms: f64,
        steps: f64,
        ratio: f64,
        torque: f64,
    },
    /// A brushless motor whose magnets turn around its windings, by the figures it is
    /// sold with: `kv` turns a minute for each volt with nothing on its shaft, `ohms`
    /// between two of its three wires, `idle` amperes at 10 V with nothing on it, and
    /// `amps` the most it stands for a minute. `pairs` is how many pairs of magnets pass
    /// a winding in one turn.
    Brushless {
        kv: f64,
        ohms: f64,
        idle: f64,
        amps: f64,
        pairs: f64,
    },
    /// A speed controller for a brushless motor: `amps` is what it carries for long,
    /// `cells` the most lithium cells in a row it is made for, and `bec` the amperes its
    /// regulator of 5 V gives to whatever tells it what to do.
    Esc { amps: f64, cells: f64, bec: f64 },
    /// A radio on its small board, spoken to over the four-wire bus: which one says the
    /// rest ([`Radios::spec`]).
    Radio { chip: Radios },
}

/// A radio that is sold on a small board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Radios {
    /// The nRF24L01+ of Nordic Semiconductor at 2.4 GHz, its antenna a track on the board.
    Nrf24,
    /// The same chip behind an amplifier each way, with an antenna that is screwed on.
    Nrf24Pa,
    /// Ai-Thinker's Ra-02: the SX1278 of Semtech, a LoRa modem for 433 MHz, with a spring
    /// for an antenna.
    Ra02,
}

/// A radio board by its figures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadioSpec {
    /// The least supply it works on, the most it is made for, and what ends it, V.
    pub least: f64,
    pub most: f64,
    pub ends: f64,
    /// What its antenna adds, dB.
    pub gain: f64,
    /// What stands between the chip and the antenna: so many dB more when it sends, and
    /// so many dB weaker a signal that is still read.
    pub boost: (f64, f64),
    /// What the board takes besides its chip while it sends at full power, and while it
    /// listens, A.
    pub sends_more: f64,
    pub listens_more: f64,
    /// Whether its pins stand the 5 V of an Arduino.
    pub stands_five: bool,
    /// Whether it is a LoRa modem.
    pub lora: bool,
}

impl Radios {
    pub fn spec(self) -> RadioSpec {
        match self {
            // Nordic's sheet: 1.9 to 3.6 V, and no more than 3.6 V ever. Its inputs stand
            // 5.25 V.
            Radios::Nrf24 => RadioSpec {
                least: 1.9,
                most: 3.6,
                ends: 4.0,
                gain: 0.0,
                boost: (0.0, 0.0),
                sends_more: 0.0,
                listens_more: 0.0,
                stands_five: true,
                lora: false,
            },
            // What its sellers give for the board with an RFX2401C: 20 dBm out, 115 mA
            // sending and 45 mA listening, read down to -104 dBm at 250 kbit/s, and an
            // antenna of 2 dB.
            Radios::Nrf24Pa => RadioSpec {
                least: 2.7,
                most: 3.6,
                ends: 4.0,
                gain: 2.0,
                boost: (20.0, 10.0),
                sends_more: 0.115 - 11.3e-3,
                listens_more: 0.045 - 13.5e-3,
                stands_five: true,
                lora: false,
            },
            // Semtech's sheet: 1.8 to 3.7 V, 3.9 V at the very most, and no pin above its
            // supply by more than 0.3 V.
            Radios::Ra02 => RadioSpec {
                least: 1.8,
                most: 3.7,
                ends: 4.3,
                gain: 0.0,
                boost: (0.0, 0.0),
                sends_more: 0.0,
                listens_more: 0.0,
                stands_five: false,
                lora: true,
            },
        }
    }
}

/// Where a radio can stand, by how fast a signal fades there with the distance: the name
/// of the place, and the exponent of the way.
pub static RADIO_PLACES: [(&str, f64); 4] = [("Open sky, in sight", 2.0), ("Near the ground", 2.7), ("Between houses", 3.5), ("Through walls", 4.5)];
/// Which of those a radio stands in until it is put somewhere else.
pub const RADIO_USUAL_PLACE: usize = 1;
/// The farthest a radio can be put along the line, and to either side of it, m.
pub const RADIO_FARTHEST: f64 = 100_000.0;

/// Where a radio stands, as it is set on the part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stands {
    /// How many metres along the line.
    pub metres: f64,
    /// Which of [`RADIO_PLACES`].
    pub place: usize,
    /// How many metres to the side of the line.
    pub across: f64,
    /// How high its antenna is above the ground, m.
    pub high: f64,
}

impl Stands {
    /// What is set on the part for it.
    pub fn set(&self) -> Vec<f64> {
        vec![self.metres, self.place as f64, self.across, self.high]
    }
}

/// Where a radio stands, from what is set on the part. What is not set is as it was before
/// it could be: on the line, and its antenna as high as a mast or a roof.
pub fn radio_set(set: &[f64]) -> Stands {
    use kislap_esp::radios::{HIGHEST, LOWEST, USUAL_HEIGHT};
    let at = |index: usize, usual: f64| set.get(index).copied().filter(|value| value.is_finite()).unwrap_or(usual);
    Stands {
        metres: at(RADIO_SET_METRES, 0.0).clamp(0.0, RADIO_FARTHEST),
        place: (at(RADIO_SET_PLACE, RADIO_USUAL_PLACE as f64).round().max(0.0) as usize).min(RADIO_PLACES.len() - 1),
        across: at(RADIO_SET_ACROSS, 0.0).clamp(-RADIO_FARTHEST, RADIO_FARTHEST),
        high: at(RADIO_SET_HIGH, USUAL_HEIGHT).clamp(LOWEST, HIGHEST),
    }
}

/// A MOSFET that is sold on a small board to switch a load.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fets {
    /// The IRF520 on its red board. It is made for ten volts at its gate, and a pin
    /// gives it five, or three.
    Irf520,
    /// Two AOD4184A side by side, on the small board sold as a switch for 15 A: fully
    /// on from three volts.
    D4184,
}

/// A MOSFET on its board in figures, from the datasheet of the transistor and from the
/// board as it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FetSpec {
    /// The gate voltage from which it begins to conduct, and its resistance when it is
    /// fully on, at the gate voltage its sheet gives that for.
    pub threshold: f64,
    pub on_ohms: f64,
    pub on_gate: f64,
    /// The most it stands across it, V, and the most it carries for long on this board, A.
    pub volts: f64,
    pub amps: f64,
    /// What holds its gate down while nothing drives it, Ω.
    pub pull: f64,
    /// Whether the board has a light on its input, through 1 kΩ.
    pub light: bool,
    /// How many kelvins it warms for each watt, on this board, with no heat sink.
    pub kelvin_per_watt: f64,
}

impl Fets {
    pub fn spec(self) -> FetSpec {
        match self {
            // Vishay's sheet: 2 to 4 V of threshold, 0.27 Ω at 10 V, 100 V, 9.2 A, and
            // 62 K/W from its junction to the air. The board holds its gate down with
            // 1 kΩ and has a light on the same pin.
            Fets::Irf520 => FetSpec {
                threshold: 3.0,
                on_ohms: 0.27,
                on_gate: 10.0,
                volts: 100.0,
                amps: 9.2,
                pull: 1000.0,
                light: true,
                kelvin_per_watt: 62.0,
            },
            // Alpha and Omega's sheet for the AOD4184A: about 2 V of threshold, 8.5 mΩ
            // at 4.5 V, 40 V. Two of them side by side are half that, and the board is
            // sold for 15 A without a heat sink.
            Fets::D4184 => FetSpec {
                threshold: 2.0,
                on_ohms: 0.004_25,
                on_gate: 4.5,
                volts: 40.0,
                amps: 15.0,
                pull: 10_000.0,
                light: false,
                kelvin_per_watt: 30.0,
            },
        }
    }

    /// What a gate at this voltage makes of it: its resistance while it is on, Ω. Below
    /// its threshold it is off.
    pub fn ohms_at(self, gate: f64) -> Option<f64> {
        let spec = self.spec();
        let over = gate - spec.threshold;
        (over > 0.0).then(|| spec.on_ohms * (spec.on_gate - spec.threshold) / over)
    }

    /// The most it passes with its gate at this voltage, however little stands in its
    /// way, A: beyond that it is no switch but a tap, and keeps the rest for itself.
    pub fn most_at(self, gate: f64) -> f64 {
        let spec = self.spec();
        let over = (gate - spec.threshold).max(0.0);
        0.5 * over * over / (spec.on_ohms * (spec.on_gate - spec.threshold))
    }
}

/// A stepper as it is reckoned with beside the solver ([`UnitDef::stepper`]). What its
/// sheet does not give (the inductance of a coil, the inertia of the motor inside, what
/// rubs) is chosen so that it does what its sheet says it does: see `docs/RESEARCH.md`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepperSpec {
    pub ohms: f64,
    pub henries: f64,
    /// How many times the pattern of its coils repeats in one turn of the motor inside.
    pub pairs: f64,
    /// Newton metres of the motor inside for each ampere in one coil.
    pub constant: f64,
    /// The inertia of the motor inside, kg·m², what slows it in proportion to its speed,
    /// N·m·s, and what rubs whichever way it turns, N·m.
    pub inertia: f64,
    pub drag: f64,
    pub rub: f64,
    /// Its gears: so many turns of the motor inside to one of the shaft, and how much of
    /// the torque gets through them.
    pub ratio: f64,
    pub passes: f64,
    /// What the shaft that comes out holds against with two coils on their voltage, N·m.
    pub holds: f64,
}

/// A propeller, by what it is to the air and to the shaft it is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Propeller {
    /// What it is called, by its diameter and its pitch in inches, and the four figures
    /// it is sold under.
    pub name: &'static str,
    pub sold: &'static str,
    /// Its diameter, m.
    pub metres: f64,
    /// How hard it pushes and how much power it takes for its size and its speed, while
    /// it stands still in the air: the two coefficients a wind tunnel gives for it.
    pub thrust: f64,
    pub power: f64,
    /// Its inertia, kg·m².
    pub inertia: f64,
}

/// The density of the air at sea level, kg/m³.
pub const AIR: f64 = 1.225;

/// The propellers there are to put on a brushless motor: none, and the three sizes those
/// motors are sold with. Their coefficients are the ones the wind tunnel of the University
/// of Illinois gives for slow propellers of that shape, standing still (`docs/RESEARCH.md`, 12).
pub static PROPELLERS: [Propeller; 4] = [
    Propeller {
        name: "None",
        sold: "",
        metres: 0.0,
        thrust: 0.0,
        power: 0.0,
        inertia: 0.0,
    },
    Propeller {
        name: "6 × 4",
        sold: "6040",
        metres: 0.1524,
        thrust: 0.100,
        power: 0.050,
        inertia: 3.5e-6,
    },
    Propeller {
        name: "8 × 4.5",
        sold: "8045",
        metres: 0.2032,
        thrust: 0.115,
        power: 0.048,
        inertia: 1.2e-5,
    },
    Propeller {
        name: "10 × 4.5",
        sold: "1045",
        metres: 0.254,
        thrust: 0.1278,
        power: 0.052,
        inertia: 3.2e-5,
    },
];

impl Propeller {
    /// What it pushes with at so many turns a second, N.
    pub fn pushes(&self, turns: f64) -> f64 {
        self.thrust * AIR * turns * turns * self.metres.powi(4)
    }

    /// The power it takes at so many turns a second, W.
    pub fn takes(&self, turns: f64) -> f64 {
        self.power * AIR * turns.abs().powi(3) * self.metres.powi(5)
    }

    /// The torque it takes, as newton metres for each radian a second, squared.
    pub fn torque(&self) -> f64 {
        self.power * AIR * self.metres.powi(5) / std::f64::consts::TAU.powi(3)
    }
}

/// A brushless motor as it is reckoned with ([`UnitDef::brushless`]): what a battery and
/// a controller see of it on average over a turn. That is a motor with brushes whose
/// resistance grows with its speed: its windings are coils, and the faster they are
/// switched, the less time the current has to rise in them. `docs/RESEARCH.md`, 12, has
/// where the figures come from and what they were held against.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrushlessSpec {
    /// Volts for each radian a second, which is also newton metres for each ampere.
    pub constant: f64,
    /// The resistance between two of its wires, and how much is added to it for each
    /// volt it generates.
    pub ohms: f64,
    pub rises: f64,
    /// What it generates on 10 V with nothing on its shaft, V, and what it takes there, A.
    pub free: f64,
    pub idle: f64,
    /// The inertia of the bell that turns, kg·m².
    pub inertia: f64,
    /// How many pairs of magnets pass a winding in one turn.
    pub pairs: f64,
}

/// How much is added to the resistance of an A2212 of 1000 kV for each volt it generates,
/// Ω: its sheet has it at 7650 turns a minute with 13 A on 11.1 V, where its wire alone
/// would let it turn at 9900. One wound for more turns a minute for each volt has fewer
/// turns of wire, and that much less of this.
pub const BRUSHLESS_RISES: f64 = 0.0216;
/// How much of what a brushless motor takes with nothing on it is taken at any speed:
/// its bearings. The rest grows with its speed: its iron.
pub const BRUSHLESS_RUBS: f64 = 0.3;

impl BrushlessSpec {
    /// Its resistance while it generates so many volts, Ω.
    pub fn ohms_at(&self, generated: f64) -> f64 {
        self.ohms + self.rises * generated.max(0.0)
    }

    /// What its bearings and its iron take while it generates so many volts, A.
    pub fn loses(&self, generated: f64) -> f64 {
        if generated <= 0.0 {
            return 0.0;
        }
        self.idle * (BRUSHLESS_RUBS + (1.0 - BRUSHLESS_RUBS) * generated / self.free)
    }

    /// What a propeller takes of it while it generates so many volts, A, as amperes for
    /// each volt, squared.
    pub fn air(&self, propeller: &Propeller) -> f64 {
        propeller.torque() / self.constant.powi(3)
    }

    /// How many turns a second it makes while it generates so many volts.
    pub fn turns(&self, generated: f64) -> f64 {
        generated / self.constant / std::f64::consts::TAU
    }

    /// Where it comes to rest with so many volts across it, behind so many ohms that
    /// are not its own, and this propeller on its shaft: what it generates, V, and what
    /// it takes, A.
    pub fn settles(&self, volts: f64, outside: f64, propeller: &Propeller) -> (f64, f64) {
        let air = self.air(propeller);
        let takes = |generated: f64| (volts - generated) / (self.ohms_at(generated) + outside);
        let (mut low, mut high) = (0.0, volts.max(0.0));
        for _ in 0..60 {
            let middle = 0.5 * (low + high);
            if takes(middle) > self.loses(middle) + air * middle * middle {
                low = middle;
            } else {
                high = middle;
            }
        }
        let generated = 0.5 * (low + high);
        (generated, takes(generated).max(0.0))
    }
}

/// A speed controller in figures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EscSpec {
    /// The resistance of the two switches the current of the motor passes, with its
    /// wires and its plugs, Ω.
    pub ohms: f64,
    /// The supply it works on, V: from two lithium cells that are nearly empty to as
    /// many as it is made for, full; and what ends it.
    pub least: f64,
    pub most: f64,
    pub ends: f64,
    /// What its regulator gives, V and A, and how far the battery has to be above that.
    pub bec_volts: f64,
    pub bec_amps: f64,
    pub bec_headroom: f64,
    /// What its own chip takes from that regulator, A.
    pub own: f64,
    /// How many kelvins it warms for each watt, in the wind of the propeller.
    pub kelvin_per_watt: f64,
}

/// A battery of three lithium cells as it is sold for a small drone: its voltage as it
/// is written on it, V, and what it has inside, Ω.
pub const LIPO_3S: (f64, f64) = (11.1, 0.03);

/// What a lithium cell has when it is full, V; below what a speed controller lets no
/// cell fall, and takes its power back; and what a cell is counted as when the
/// controller counts the cells of its battery, a little more than a full one.
pub const CELL_FULL: f64 = 4.2;
pub const CELL_LEAST: f64 = 3.15;
pub const CELL_COUNTS: f64 = 4.35;

/// How many lithium cells in a row a speed controller takes a battery of so many volts
/// for. It counts when it is switched on, and no more than this: a battery of three
/// cells that is quite empty is counted as two full ones, and is then run down further.
pub fn cells_of(volts: f64, most: f64) -> f64 {
    (volts / CELL_COUNTS).ceil().clamp(2.0, most)
}

/// The pulse a speed controller takes for no throttle and the one it takes for all of
/// it, s; how far above the first a pulse has to be before the motor is started; and how
/// far above it a pulse may be and still count as the throttle at zero.
pub const ESC_LEAST: f64 = 1000e-6;
pub const ESC_MOST: f64 = 2000e-6;
pub const ESC_STARTS_AT: f64 = 60e-6;
pub const ESC_ZERO: f64 = 100e-6;

/// How much of the battery a speed controller gives its motor for a pulse of this width:
/// nothing below where it starts, all of it from the pulse it takes for full throttle.
pub fn esc_throttle(seconds: f64) -> f64 {
    if seconds < ESC_LEAST + ESC_STARTS_AT {
        return 0.0;
    }
    ((seconds - ESC_LEAST) / (ESC_MOST - ESC_LEAST)).clamp(0.0, 1.0)
}

/// A motor as the solver has it, worked out from the figures it is sold with
/// ([`UnitDef::motor`]). The shaft of the motor inside is a capacitor: what is across it
/// is what the motor generates as it turns, and the charge in it is its momentum.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotorSpec {
    /// The resistance and the inductance of its winding.
    pub ohms: f64,
    pub henries: f64,
    /// What it generates on its voltage with nothing on its shaft, V: its voltage less
    /// what its idle current loses in the winding.
    pub free: f64,
    /// Volts for each radian a second of the motor inside, which is also newton metres
    /// for each ampere.
    pub constant: f64,
    /// Its inertia as a capacitor, and its smooth friction as a resistor across that.
    pub farads: f64,
    pub drag_ohms: f64,
    /// The current that does no more than overcome its dry friction, A.
    pub rub: f64,
    /// The current, beyond that, of the load that just stalls it on its voltage, A.
    pub most: f64,
    /// How much of the torque of the motor inside reaches the shaft that comes out.
    pub passes: f64,
    /// What a hand that holds the shaft is to the solver, Ω.
    pub held_ohms: f64,
}

/// A driver of motors: the chip, on the board it is sold on where it is sold on one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bridges {
    /// ST's L298N on the red board of every robot kit, with the regulator, the eight
    /// diodes and the heat sink that board has.
    L298N,
    /// The L293D, a chip of sixteen legs with its diodes inside.
    L293D,
    /// Toshiba's TB6612FNG on its small board.
    Tb6612,
    /// Texas Instruments' DRV8833 on its small board.
    Drv8833,
    /// The MX1508 on the small red board that is sold as a "mini L298N", which it is not.
    Mx1508,
}

/// How the inputs of a driver say what a bridge is to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asks {
    /// An input for each half of a bridge, and one that enables the two: L298N, L293D.
    Halves,
    /// Two inputs for the way and a third for the pulses: TB6612FNG.
    Pulses,
    /// Two inputs and no more. Both high brake, both low let go: DRV8833, MX1508.
    Pairs,
}

/// What an input is measured against: so many volts, or a share of the supply its logic
/// runs on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Level {
    Volts(f64),
    Share(f64),
}

impl Level {
    /// The level in volts, with the logic on this supply.
    pub fn at(self, supply: f64) -> f64 {
        match self {
            Level::Volts(volts) => volts,
            Level::Share(share) => share * supply,
        }
    }
}

/// Where the logic of a driver gets its supply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Logic {
    /// At a pin of its own.
    Pin,
    /// From a regulator on its board, which makes 5 V of the supply of the motors and
    /// gives it out at a pin as well.
    Board,
    /// From the supply of the motors.
    Motors,
}

/// A driver of motors in figures, from its datasheet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DriverSpec {
    pub asks: Asks,
    /// Bipolar transistors, which have a junction in the way of the current and more;
    /// or MOSFETs, which have only their resistance.
    pub bipolar: bool,
    /// The resistance of the switch to the supply and of the one to ground while they are
    /// on, for each of the two bridges, Ω.
    pub up: [f64; 2],
    pub down: [f64; 2],
    /// What a bipolar one drops beside that, towards the supply and towards ground: the
    /// diode that stands for the junctions of its transistors.
    pub junctions: [DiodeModel; 2],
    /// The diodes that take the current of a winding when a switch opens.
    pub catch: DiodeModel,
    /// The most each bridge carries for long, and for a moment, A.
    pub amps: [f64; 2],
    pub peak: [f64; 2],
    /// The supply of the motors it works with, and the one that ends it, V.
    pub least: f64,
    pub most: f64,
    pub ends: f64,
    pub logic: Logic,
    /// The least its logic works on, V.
    pub wakes: f64,
    /// An input is high above the first and low below the second. Between the two it is
    /// neither, and the chip keeps what it last understood.
    pub high: Level,
    pub low: Level,
    /// What holds an input that nothing drives: so many ohms up to the supply of the
    /// logic, or down to ground.
    pub pulls_up: bool,
    pub pull: f64,
    /// What it draws for itself from the supply of its logic and from that of the motors,
    /// A, on the voltages beside them.
    pub own: [f64; 2],
    pub own_at: [f64; 2],
    /// How many kelvins it warms for each watt it turns into heat.
    pub kelvin_per_watt: f64,
}

/// Which pin of a driver is which.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriverPins {
    /// The supply of the motors, the supply of the logic where it has a pin, and ground.
    pub motors: usize,
    pub logic: Option<usize>,
    pub ground: usize,
    /// The two ends of the first motor, then those of the second.
    pub out: [usize; 4],
    /// For each bridge, the pins that say what it is to do: the two inputs, and a third
    /// where there is one (what enables it, or what takes the pulses).
    pub ins: [[Option<usize>; 3]; 2],
    /// The pin that wakes the whole chip, where there is one.
    pub wake: Option<usize>,
}

impl DriverSpec {
    /// What one of its bridges keeps of the supply for itself while it drives a motor
    /// with this current, V: the two switches the current passes, one after the other.
    pub fn keeps(&self, bridge: usize, amps: f64) -> f64 {
        let amps = amps.abs().max(1e-9);
        let wire = (self.up[bridge] + self.down[bridge]) * amps;
        if !self.bipolar {
            return wire;
        }
        let across = |junction: &DiodeModel| junction.n * 0.025_85 * (amps / junction.is).ln().max(0.0);
        wire + across(&self.junctions[0]) + across(&self.junctions[1])
    }
}

impl Bridges {
    /// The chip by its figures. Each is from the datasheet of its maker, at 25 °C and
    /// the typical value where the datasheet gives a range (`docs/RESEARCH.md`, 9).
    pub fn spec(self) -> DriverSpec {
        // A junction that drops `volts` at one ampere, by itself.
        let junction = |volts: f64, n: f64| DiodeModel {
            is: (-volts / (n * 0.025_85)).exp(),
            n,
            rs: 0.0,
            bv: 100.0,
        };
        // A rectifier of an ampere: nine tenths of a volt at its current.
        let rectifier = DiodeModel {
            is: 7e-9,
            n: 1.8,
            rs: 0.04,
            bv: 100.0,
        };
        let none = junction(0.7, 1.0);
        match self {
            // Towards the supply it drops 1.35 V at 1 A and 2.0 V at 2 A; towards ground
            // 1.2 V and 1.7 V. Its inputs are high above 2.3 V and low below 1.5 V. Its
            // logic takes 24 mA and its bridges 13 mA with nothing to drive.
            Bridges::L298N => DriverSpec {
                asks: Asks::Halves,
                bipolar: true,
                up: [0.63; 2],
                down: [0.48; 2],
                junctions: [junction(0.72, 1.0), junction(0.72, 1.0)],
                catch: rectifier,
                amps: [2.0; 2],
                peak: [3.0; 2],
                least: 5.0,
                most: 35.0,
                ends: 46.0,
                logic: Logic::Board,
                wakes: 4.5,
                high: Level::Volts(2.3),
                low: Level::Volts(1.5),
                pulls_up: true,
                pull: 500e3,
                own: [0.027, 0.013],
                own_at: [5.0, 12.0],
                kelvin_per_watt: 18.0,
            },
            // Towards the supply 1.4 V at 0.6 A, towards ground 1.2 V; its diodes 1.3 V.
            Bridges::L293D => DriverSpec {
                asks: Asks::Halves,
                bipolar: true,
                up: [0.4; 2],
                down: [0.4; 2],
                junctions: [junction(1.19, 2.0), junction(0.99, 2.0)],
                catch: DiodeModel {
                    is: 2.4e-10,
                    n: 2.0,
                    rs: 0.3,
                    bv: 100.0,
                },
                amps: [0.6; 2],
                peak: [1.2; 2],
                least: 4.5,
                most: 36.0,
                ends: 40.0,
                logic: Logic::Pin,
                wakes: 4.5,
                high: Level::Volts(2.3),
                low: Level::Volts(1.5),
                pulls_up: true,
                pull: 1.5e6,
                own: [0.016, 0.008],
                own_at: [5.0, 12.0],
                kelvin_per_watt: 60.0,
            },
            // Half an ohm for the two switches together. Its inputs go by its own supply:
            // high above seven tenths of it, low below three.
            Bridges::Tb6612 => DriverSpec {
                asks: Asks::Pulses,
                bipolar: false,
                up: [0.3; 2],
                down: [0.2; 2],
                junctions: [none; 2],
                catch: rectifier,
                amps: [1.2; 2],
                peak: [3.2; 2],
                least: 2.5,
                most: 13.5,
                ends: 15.0,
                logic: Logic::Pin,
                wakes: 2.7,
                high: Level::Share(0.7),
                low: Level::Share(0.3),
                pulls_up: false,
                pull: 200e3,
                own: [1.1e-3, 1.5e-3],
                own_at: [3.3, 6.0],
                kelvin_per_watt: 90.0,
            },
            // 0.2 Ω to the supply and 0.16 Ω to ground. One supply for everything.
            Bridges::Drv8833 => DriverSpec {
                asks: Asks::Pairs,
                bipolar: false,
                up: [0.2; 2],
                down: [0.16; 2],
                junctions: [none; 2],
                catch: rectifier,
                amps: [1.5; 2],
                peak: [2.0; 2],
                least: 2.7,
                most: 10.8,
                ends: 11.8,
                logic: Logic::Motors,
                wakes: 2.7,
                high: Level::Volts(2.0),
                low: Level::Volts(0.7),
                pulls_up: false,
                pull: 150e3,
                own: [0.0, 1.7e-3],
                own_at: [5.0, 5.0],
                kelvin_per_watt: 50.0,
            },
            // The two bridges are not alike: 0.36 Ω and 1.5 A for the first, 0.47 Ω and
            // 0.8 A for the second. Its inputs are high above three fifths of its supply.
            Bridges::Mx1508 => DriverSpec {
                asks: Asks::Pairs,
                bipolar: false,
                up: [0.2, 0.26],
                down: [0.16, 0.21],
                junctions: [none; 2],
                catch: rectifier,
                amps: [1.5, 0.8],
                peak: [2.5, 1.5],
                least: 2.0,
                most: 9.6,
                ends: 10.0,
                logic: Logic::Motors,
                wakes: 2.0,
                high: Level::Share(0.6),
                low: Level::Volts(0.6),
                pulls_up: false,
                pull: 15e3,
                own: [0.0, 0.23e-3],
                own_at: [5.0, 5.0],
                kelvin_per_watt: 100.0,
            },
        }
    }

    pub fn pins(self) -> DriverPins {
        match self {
            Bridges::L298N | Bridges::L293D => DriverPins {
                motors: 10,
                logic: Some(11),
                ground: 12,
                out: [6, 7, 8, 9],
                ins: [[Some(1), Some(2), Some(0)], [Some(3), Some(4), Some(5)]],
                wake: None,
            },
            Bridges::Tb6612 => DriverPins {
                motors: 11,
                logic: Some(12),
                ground: 13,
                out: [7, 8, 9, 10],
                ins: [[Some(1), Some(2), Some(0)], [Some(4), Some(5), Some(6)]],
                wake: Some(3),
            },
            Bridges::Drv8833 => DriverPins {
                motors: 9,
                logic: None,
                ground: 10,
                out: [5, 6, 7, 8],
                ins: [[Some(0), Some(1), None], [Some(3), Some(4), None]],
                wake: Some(2),
            },
            Bridges::Mx1508 => DriverPins {
                motors: 8,
                logic: None,
                ground: 9,
                out: [4, 5, 6, 7],
                ins: [[Some(0), Some(1), None], [Some(2), Some(3), None]],
                wake: None,
            },
        }
    }
}

/// The case a unit comes in: what stands on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pack {
    To220,
    To92,
    To126,
    Sot223,
    Sot23,
    Dip8,
    Dip4,
    /// A round bridge with four legs.
    Round,
    /// A flat bridge, its four legs in a row.
    Flat,
    /// A square bridge with a hole through it, for a heat sink.
    Square,
    /// A small bridge that is soldered flat.
    Mini,
    /// The blue block of a relay.
    Block,
    /// A transformer: a core of iron sheets with its two windings.
    Core,
    Bulb,
    /// A round can of aluminium with felt over its opening and two legs under it: the
    /// capsule of an electret microphone.
    Capsule,
    /// A glass tube between two caps.
    Glass,
    /// The block of a 9 V battery, with its two snaps on top.
    Block9,
    /// A round cell that stands on end: an AA, an AAA, an 18650.
    RoundCell,
    /// A coin of 20 mm in its holder.
    Coin,
    /// A holder of plastic with round cells side by side in it.
    Holder,
    /// A small board that stands on a row of pins.
    Breakout,
    /// A motor by itself: a steel can with two tabs to solder to.
    Can,
    /// The yellow gearbox of robot cars, the motor at one end and a shaft out of both sides.
    Gearbox,
    /// A small motor with a gearbox of brass plates on its nose.
    MicroGear,
    /// A chip of sixteen legs in two rows.
    Dip16,
    /// The red board of the L298N: the chip upright against its heat sink, and screw
    /// terminals for the motors and the supply.
    Module,
    /// A servo of nine grams, in its case of blue plastic with two ears.
    Micro,
    /// A servo of the standard size, black, four times as heavy.
    Standard,
    /// A round can of 28 mm with its gears under a blue cap, the shaft out of the cap
    /// off its middle, and five wires: the 28BYJ-48.
    StepCan,
    /// A brushless motor whose bell turns around its windings, with a propeller on its
    /// shaft and three wires out of its foot.
    Outrunner,
    /// A speed controller: a narrow board in a sleeve of shrunk plastic, two thick wires
    /// to the battery at one end, three to the motor at the other, and a thin lead of
    /// three with the plug of a servo.
    Sleeve,
    /// A radio on a board of 15 by 29 mm, with eight pins in two rows at one end and its
    /// antenna as a track that winds across the other.
    RadioBoard,
    /// The longer board of the same radio with its amplifier under a can, and an
    /// antenna screwed on at its end.
    RadioAerial,
    /// A board of 17 mm square under a can of metal, with pads along two edges and a
    /// spring of wire for an antenna.
    RadioCan,
}

/// One part number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitDef {
    pub number: &'static str,
    pub model: Model,
    pub pack: Pack,
    pub about: &'static str,
}

const fn motor(volts: f64, rpm: f64, idle: f64, stall: f64, torque: f64, ratio: f64) -> Model {
    Model::Motor {
        volts,
        rpm,
        idle,
        stall,
        torque,
        ratio,
    }
}

const fn servo(volts: f64, sixty: f64, idle: f64, stall: f64, quiet: f64, torque: f64, band: f64, most: f64, endless: bool) -> Model {
    Model::Servo {
        volts,
        sixty,
        idle,
        stall,
        quiet,
        torque,
        band,
        most,
        endless,
    }
}

const fn fixed(volts: f64, dropout: f64, limit: f64, own: f64, most: f64) -> Model {
    Model::Regulator {
        volts,
        dropout,
        limit,
        own,
        most,
        negative: false,
        adjustable: false,
        enable: false,
    }
}

const fn negative(volts: f64, dropout: f64, limit: f64, own: f64, most: f64) -> Model {
    Model::Regulator {
        volts,
        dropout,
        limit,
        own,
        most,
        negative: true,
        adjustable: false,
        enable: false,
    }
}

const fn adjustable(limit: f64, own: f64, most: f64, negative: bool) -> Model {
    Model::Regulator {
        volts: 1.25,
        dropout: 2.0,
        limit,
        own,
        most,
        negative,
        adjustable: true,
        enable: false,
    }
}

const fn enabled(volts: f64, dropout: f64, limit: f64, own: f64, most: f64) -> Model {
    Model::Regulator {
        volts,
        dropout,
        limit,
        own,
        most,
        negative: false,
        adjustable: false,
        enable: true,
    }
}

const fn stepper(volts: f64, ohms: f64, steps: f64, ratio: f64, torque: f64) -> Model {
    Model::Stepper {
        volts,
        ohms,
        steps,
        ratio,
        torque,
    }
}

const fn brushless(kv: f64, ohms: f64, idle: f64, amps: f64) -> Model {
    Model::Brushless {
        kv,
        ohms,
        idle,
        amps,
        pairs: 7.0,
    }
}

const fn unit(number: &'static str, model: Model, pack: Pack, about: &'static str) -> UnitDef {
    UnitDef {
        number,
        model,
        pack,
        about,
    }
}

const fn transformer(secondary: f64, amps: f64, tapped: bool) -> Model {
    Model::Transformer {
        primary: 220.0,
        secondary,
        amps,
        tapped,
    }
}

const fn scr(amps: f64, volts: f64, gate: f64, hold: f64) -> Model {
    Model::Scr {
        amps,
        volts,
        gate,
        hold,
    }
}

const fn triac(amps: f64, volts: f64, gate: f64, hold: f64) -> Model {
    Model::Triac {
        amps,
        volts,
        gate,
        hold,
    }
}

const fn jfet(n_channel: bool, idss: f64, pinch: f64) -> Model {
    Model::Jfet {
        n_channel,
        idss,
        pinch,
    }
}

const fn compare(open: bool, sink: f64, seconds: f64, least: f64, most: f64) -> Model {
    Model::Comparator {
        open,
        sink,
        seconds,
        least,
        most,
    }
}

/// Every part number there is, a family after another, the one of every kit first.
pub static UNITS: &[UnitDef] = &[
    // ---- Regulators with three legs: IN, GND, OUT.
    unit("7805", fixed(5.0, 2.0, 1.5, 5e-3, 35.0), Pack::To220, "5 V at up to 1.5 A. It needs 7 V or more at its input, and what it takes away it turns into heat."),
    unit("7806", fixed(6.0, 2.0, 1.5, 5e-3, 35.0), Pack::To220, "6 V at up to 1.5 A, from 8 V or more."),
    unit("7808", fixed(8.0, 2.0, 1.5, 5e-3, 35.0), Pack::To220, "8 V at up to 1.5 A, from 10.5 V or more."),
    unit("7809", fixed(9.0, 2.0, 1.5, 5e-3, 35.0), Pack::To220, "9 V at up to 1.5 A, from 11.5 V or more."),
    unit("7812", fixed(12.0, 2.0, 1.5, 5e-3, 35.0), Pack::To220, "12 V at up to 1.5 A, from 14.5 V or more."),
    unit("7815", fixed(15.0, 2.0, 1.5, 5e-3, 35.0), Pack::To220, "15 V at up to 1.5 A, from 17.5 V or more."),
    unit("7824", fixed(24.0, 2.0, 1.5, 5e-3, 40.0), Pack::To220, "24 V at up to 1.5 A, from 27 V or more."),
    unit("78M05", fixed(5.0, 2.0, 0.5, 4.5e-3, 35.0), Pack::To220, "The 7805 for half an ampere."),
    unit("78L05", fixed(5.0, 1.7, 0.1, 3e-3, 30.0), Pack::To92, "5 V at 100 mA in the case of a small transistor: for a chip or two."),
    unit("78L12", fixed(12.0, 1.7, 0.1, 3e-3, 35.0), Pack::To92, "12 V at 100 mA in the case of a small transistor."),
    unit("LM2940-5.0", fixed(5.0, 0.5, 1.0, 10e-3, 26.0), Pack::To220, "5 V at 1 A from as little as 5.5 V: a 7805 that needs half a volt of headroom, not two."),
    unit("LM1084-5.0", fixed(5.0, 1.3, 5.0, 5e-3, 25.0), Pack::To220, "5 V at up to 5 A, from 6.5 V or more."),
    unit("LD1117V33", fixed(3.3, 1.1, 0.8, 5e-3, 15.0), Pack::To220, "3.3 V at 800 mA from 4.4 V or more: makes 3.3 V from 5 V."),
    unit("LF33CV", fixed(3.3, 0.45, 0.5, 0.5e-3, 16.0), Pack::To220, "3.3 V at 500 mA with less than half a volt of headroom."),
    unit("AMS1117-3.3", fixed(3.3, 1.1, 0.8, 5e-3, 15.0), Pack::Sot223, "The 3.3 V regulator of nearly every module: 800 mA, 1.1 V of headroom, 5 mA for itself."),
    unit("AMS1117-5.0", fixed(5.0, 1.1, 0.8, 5e-3, 15.0), Pack::Sot223, "5 V at 800 mA from 6.1 V or more, soldered flat."),
    unit("AMS1117-1.8", fixed(1.8, 1.1, 0.8, 5e-3, 15.0), Pack::Sot223, "1.8 V at 800 mA, for the core of a chip."),
    unit("HT7333", fixed(3.3, 0.1, 0.25, 4e-6, 12.0), Pack::To92, "3.3 V at 250 mA, and only 4 µA for itself: for what runs from a battery for months."),
    unit("HT7550", fixed(5.0, 0.1, 0.1, 2.5e-6, 24.0), Pack::To92, "5 V at 100 mA with 2.5 µA for itself, from up to 24 V."),
    unit("MCP1700-3302E", fixed(3.3, 0.18, 0.25, 1.6e-6, 6.0), Pack::To92, "3.3 V at 250 mA, 1.6 µA for itself, from 6 V at the most: one lithium cell."),
    unit("XC6206P332", fixed(3.3, 0.25, 0.2, 1e-6, 6.0), Pack::Sot23, "3.3 V at 200 mA in the smallest case, 1 µA for itself, from 6 V at the most."),
    unit("7905", negative(5.0, 1.1, 1.5, 3e-3, 35.0), Pack::To220, "-5 V from -7 V or lower: the 7805 for the negative rail. Its legs are in another order."),
    unit("7912", negative(12.0, 1.1, 1.5, 3e-3, 35.0), Pack::To220, "-12 V from -14.5 V or lower."),
    unit("LM317T", adjustable(1.5, 50e-6, 40.0, false), Pack::To220, "Adjustable from 1.25 V to 37 V: it holds 1.25 V between OUT and ADJ, and two resistors set the rest."),
    unit("LM317L", adjustable(0.1, 50e-6, 40.0, false), Pack::To92, "The LM317 for 100 mA, in the case of a small transistor."),
    unit("LM338T", adjustable(5.0, 45e-6, 40.0, false), Pack::To220, "The LM317 for 5 A."),
    unit("AMS1117-ADJ", Model::Regulator { volts: 1.25, dropout: 1.1, limit: 0.8, own: 55e-6, most: 15.0, negative: false, adjustable: true, enable: false }, Pack::Sot223, "Adjustable from 1.25 V, with 1.1 V of headroom, soldered flat."),
    unit("LM337T", adjustable(1.5, 65e-6, 40.0, true), Pack::To220, "The LM317 for the negative rail: -1.25 V to -37 V."),
    // ---- Regulators with an enable leg: IN, GND, OUT, EN.
    unit("AP2112K-3.3", enabled(3.3, 0.25, 0.6, 55e-6, 6.0), Pack::Sot23, "3.3 V at 600 mA with a quarter of a volt of headroom, and a leg that switches it. On the boards of the ESP32-S3."),
    unit("RT9013-33", enabled(3.3, 0.25, 0.5, 25e-6, 5.5), Pack::Sot23, "3.3 V at 500 mA, quiet enough for a radio, with an enable leg. From 5.5 V at the most."),
    unit("ME6211C33", enabled(3.3, 0.26, 0.5, 40e-6, 6.0), Pack::Sot23, "3.3 V at 500 mA: the regulator of the small ESP32 boards."),
    unit("LP2985-3.3", enabled(3.3, 0.28, 0.15, 65e-6, 16.0), Pack::Sot23, "3.3 V at 150 mA from up to 16 V, with an enable leg."),
    unit("MIC5219-3.3", enabled(3.3, 0.5, 0.5, 80e-6, 12.0), Pack::Sot23, "3.3 V at 500 mA from up to 12 V, with an enable leg."),
    unit("AP2112K-1.8", enabled(1.8, 0.4, 0.6, 55e-6, 6.0), Pack::Sot23, "1.8 V at 600 mA, with an enable leg."),
    // ---- The 555.
    unit("NE555", Model::Timer { cmos: false, least: 4.5, most: 16.0 }, Pack::Dip8, "The timer of all timers: 4.5 to 16 V, 200 mA at its output, 3 mA for itself."),
    unit("LM555", Model::Timer { cmos: false, least: 4.5, most: 16.0 }, Pack::Dip8, "The NE555 by another maker."),
    unit("TLC555", Model::Timer { cmos: true, least: 2.0, most: 15.0 }, Pack::Dip8, "A 555 in CMOS: from 2 V, 170 µA for itself, its output reaches both rails. It sources 10 mA only."),
    unit("LMC555", Model::Timer { cmos: true, least: 1.5, most: 15.0 }, Pack::Dip8, "A 555 in CMOS that works from 1.5 V: one cell."),
    unit("ICM7555", Model::Timer { cmos: true, least: 2.0, most: 18.0 }, Pack::Dip8, "A 555 in CMOS: 60 µA for itself, 2 to 18 V."),
    // ---- Comparators.
    unit("LM393", compare(true, 16e-3, 1.3e-6, 2.0, 36.0), Pack::Dip8, "Two in a case; this is one of them. Open collector: its output only pulls down, and needs a resistor up to the supply."),
    unit("LM339", compare(true, 16e-3, 1.3e-6, 2.0, 36.0), Pack::Dip8, "Four in a case; this is one of them. Open collector, as the LM393."),
    unit("LM2903", compare(true, 16e-3, 1.5e-6, 2.0, 36.0), Pack::Dip8, "The LM393 for cars: -40 to 125 °C."),
    unit("LMV393", compare(true, 10e-3, 0.6e-6, 2.7, 5.5), Pack::Dip8, "The LM393 for 3.3 V and 5 V only."),
    unit("LM311", compare(true, 50e-3, 0.2e-6, 5.0, 36.0), Pack::Dip8, "One comparator, fast: 200 ns. Open collector, 50 mA: it drives a relay or a lamp."),
    unit("TLV3501", compare(false, 20e-3, 4.5e-9, 2.7, 5.5), Pack::Sot23, "4.5 ns, and its output drives both ways from rail to rail: no resistor. 2.7 to 5.5 V."),
    unit("MCP6541", compare(false, 20e-3, 4e-6, 1.6, 5.5), Pack::Dip8, "Slow and frugal: 600 nA for itself. Its output drives both ways."),
    // ---- Bridge rectifiers.
    unit("W10M", Model::Bridge { amps: 1.5, volts: 1000.0 }, Pack::Round, "The round one: 1.5 A, 1000 V."),
    unit("2W10", Model::Bridge { amps: 2.0, volts: 1000.0 }, Pack::Round, "Round, 2 A, 1000 V."),
    unit("DB107", Model::Bridge { amps: 1.0, volts: 1000.0 }, Pack::Dip4, "1 A, 1000 V, with four legs like a small chip."),
    unit("MB6S", Model::Bridge { amps: 0.5, volts: 600.0 }, Pack::Mini, "Half an ampere, 600 V, soldered flat: in every phone charger."),
    unit("KBP307", Model::Bridge { amps: 3.0, volts: 1000.0 }, Pack::Flat, "3 A, 1000 V, flat with its legs in a row."),
    unit("KBL410", Model::Bridge { amps: 4.0, volts: 1000.0 }, Pack::Flat, "4 A, 1000 V."),
    unit("GBU808", Model::Bridge { amps: 8.0, volts: 800.0 }, Pack::Flat, "8 A, 800 V, with a hole for a heat sink."),
    unit("KBPC3510", Model::Bridge { amps: 35.0, volts: 1000.0 }, Pack::Square, "35 A, 1000 V: the square block of welders and battery chargers."),
    // ---- Relays: a coil, and a contact that changes over.
    unit("SRD-05VDC-SL-C", Model::Relay { volts: 5.0, ohms: 70.0, amps: 10.0 }, Pack::Block, "The blue relay of every module: a 5 V coil of 70 Ω that takes 71 mA, and a contact for 10 A."),
    unit("SRD-12VDC-SL-C", Model::Relay { volts: 12.0, ohms: 400.0, amps: 10.0 }, Pack::Block, "The same with a 12 V coil of 400 Ω: 30 mA."),
    unit("SRD-24VDC-SL-C", Model::Relay { volts: 24.0, ohms: 1600.0, amps: 10.0 }, Pack::Block, "The same with a 24 V coil of 1600 Ω: 15 mA."),
    unit("HK4100F-DC5V", Model::Relay { volts: 5.0, ohms: 125.0, amps: 3.0 }, Pack::Block, "A small one: a 5 V coil of 125 Ω that takes 40 mA, a contact for 3 A."),
    // ---- Mains transformers, 220 V to a low voltage.
    unit("220/6V 500mA", transformer(6.0, 0.5, false), Pack::Core, "220 V to 6 V, 3 VA."),
    unit("220/9V 1A", transformer(9.0, 1.0, false), Pack::Core, "220 V to 9 V, 9 VA."),
    unit("220/12V 1A", transformer(12.0, 1.0, false), Pack::Core, "220 V to 12 V at 1 A: rectified and smoothed it gives about 16 V, enough for a 7812."),
    unit("220/12V 3A", transformer(12.0, 3.0, false), Pack::Core, "220 V to 12 V, 36 VA."),
    unit("220/15V 1A", transformer(15.0, 1.0, false), Pack::Core, "220 V to 15 V, 15 VA."),
    unit("220/24V 1A", transformer(24.0, 1.0, false), Pack::Core, "220 V to 24 V, 24 VA."),
    unit("220/6-0-6V 500mA", transformer(12.0, 0.5, true), Pack::Core, "Two windings of 6 V with their joint brought out: 6 V either side of the middle leg."),
    unit("220/9-0-9V 1A", transformer(18.0, 1.0, true), Pack::Core, "9 V either side of the middle leg."),
    unit("220/12-0-12V 1A", transformer(24.0, 1.0, true), Pack::Core, "12 V either side of the middle leg: with two diodes it is a full-wave rectifier, with a bridge it gives plus and minus."),
    unit("220/12-0-12V 3A", transformer(24.0, 3.0, true), Pack::Core, "12 V either side of the middle leg, 72 VA."),
    unit("220/15-0-15V 1A", transformer(30.0, 1.0, true), Pack::Core, "15 V either side of the middle leg: for the two rails of op-amps."),
    // ---- JFETs.
    unit("2N5457", jfet(true, 3e-3, 1.5), Pack::To92, "N-channel, 3 mA with its gate on its source, shut at -1.5 V: for small signals."),
    unit("2N5458", jfet(true, 6e-3, 2.5), Pack::To92, "N-channel, 6 mA, shut at -2.5 V."),
    unit("2N5459", jfet(true, 9e-3, 4.5), Pack::To92, "N-channel, 9 mA, shut at -4.5 V."),
    unit("J201", jfet(true, 0.6e-3, 0.8), Pack::To92, "N-channel, 0.6 mA, shut at -0.8 V: the one of guitar pedals."),
    unit("2N3819", jfet(true, 10e-3, 3.0), Pack::To92, "N-channel, 10 mA, shut at -3 V: radio."),
    unit("MPF102", jfet(true, 10e-3, 3.0), Pack::To92, "N-channel, 10 mA, for radio up to 100 MHz."),
    unit("BF245B", jfet(true, 10e-3, 2.5), Pack::To92, "N-channel, 10 mA, shut at -2.5 V."),
    unit("J310", jfet(true, 40e-3, 3.0), Pack::To92, "N-channel, 40 mA: amplifiers for VHF."),
    unit("2N5460", jfet(false, 3e-3, 2.5), Pack::To92, "P-channel, 3 mA, shut at +2.5 V."),
    unit("J175", jfet(false, 30e-3, 4.5), Pack::To92, "P-channel, 30 mA: a switch for signals."),
    // ---- Darlingtons.
    unit("TIP120", Model::Darlington { npn: true, gain: 2500.0, amps: 5.0, volts: 60.0 }, Pack::To220, "NPN, 60 V and 5 A, with a gain in the thousands: a pin of a board switches a motor through it."),
    unit("TIP122", Model::Darlington { npn: true, gain: 2500.0, amps: 5.0, volts: 100.0 }, Pack::To220, "The TIP120 for 100 V."),
    unit("BD679", Model::Darlington { npn: true, gain: 1500.0, amps: 4.0, volts: 80.0 }, Pack::To126, "NPN, 80 V and 4 A."),
    unit("BC517", Model::Darlington { npn: true, gain: 30_000.0, amps: 1.0, volts: 30.0 }, Pack::To92, "A small one with a gain of thirty thousand: a touch of a finger switches it."),
    unit("MPSA13", Model::Darlington { npn: true, gain: 10_000.0, amps: 0.5, volts: 30.0 }, Pack::To92, "NPN, 30 V and half an ampere, a gain of ten thousand."),
    unit("TIP125", Model::Darlington { npn: false, gain: 2500.0, amps: 5.0, volts: 60.0 }, Pack::To220, "PNP, 60 V and 5 A: the other half of a pair with the TIP120."),
    unit("TIP127", Model::Darlington { npn: false, gain: 2500.0, amps: 5.0, volts: 100.0 }, Pack::To220, "The TIP125 for 100 V."),
    // ---- Thyristors.
    unit("2N5061", scr(0.8, 60.0, 100e-6, 2e-3), Pack::To92, "0.8 A, 60 V, fired by 0.1 mA at its gate: straight from a sensor or a pin."),
    unit("BT169D", scr(0.8, 400.0, 50e-6, 2e-3), Pack::To92, "0.8 A, 400 V, fired by 50 µA."),
    unit("C106D", scr(4.0, 400.0, 100e-6, 3e-3), Pack::To126, "4 A, 400 V, fired by 0.1 mA."),
    unit("BT151-500R", scr(12.0, 500.0, 2e-3, 7e-3), Pack::To220, "12 A, 500 V, fired by 2 mA."),
    unit("TYN612", scr(12.0, 600.0, 5e-3, 15e-3), Pack::To220, "12 A, 600 V, fired by 5 mA."),
    unit("MAC97A6", triac(0.6, 400.0, 3e-3, 3e-3), Pack::To92, "0.6 A, 400 V, fired by 3 mA either way."),
    unit("BT136-600E", triac(4.0, 600.0, 5e-3, 5e-3), Pack::To220, "4 A, 600 V, fired by 5 mA: lamps and small motors on the mains."),
    unit("BT138-600", triac(12.0, 600.0, 15e-3, 15e-3), Pack::To220, "12 A, 600 V, fired by 15 mA."),
    unit("BTA16-600B", triac(16.0, 600.0, 25e-3, 25e-3), Pack::To220, "16 A, 600 V, its tab insulated from its legs."),
    unit("DB3", Model::Diac { volts: 32.0 }, Pack::Glass, "Breaks over at 32 V, either way: it fires a TRIAC from a capacitor."),
    unit("DB4", Model::Diac { volts: 40.0 }, Pack::Glass, "Breaks over at 40 V."),
    // ---- Optocouplers.
    unit("PC817", Model::Opto { transfer: 1.0 }, Pack::Dip4, "An LED and a phototransistor facing each other in one case: as much current out as in, and 5000 V between the two sides."),
    unit("4N25", Model::Opto { transfer: 0.5 }, Pack::Dip4, "Half as much current out as in: the old standard, in a case of six legs."),
    unit("4N35", Model::Opto { transfer: 1.0 }, Pack::Dip4, "As the 4N25, with as much out as in."),
    unit("TLP281", Model::Opto { transfer: 1.5 }, Pack::Mini, "A PC817 soldered flat, one and a half times as much out as in."),
    // ---- Lamps.
    unit("6V 0.3A", Model::Lamp { volts: 6.0, watts: 1.8 }, Pack::Bulb, "A torch bulb for 6 V: 0.3 A when it is hot, ten times that for the first moment."),
    unit("2.5V 0.3A", Model::Lamp { volts: 2.5, watts: 0.75 }, Pack::Bulb, "A torch bulb for two cells."),
    unit("12V 0.1A", Model::Lamp { volts: 12.0, watts: 1.2 }, Pack::Bulb, "A pilot lamp for 12 V."),
    unit("12V 5W", Model::Lamp { volts: 12.0, watts: 5.0 }, Pack::Bulb, "The tail lamp of a car."),
    unit("12V 21W", Model::Lamp { volts: 12.0, watts: 21.0 }, Pack::Bulb, "The brake lamp of a car: 1.75 A hot, and a rush of 15 A cold."),
    unit("220V 25W", Model::Lamp { volts: 220.0, watts: 25.0 }, Pack::Bulb, "A small lamp for the mains."),
    unit("220V 40W", Model::Lamp { volts: 220.0, watts: 40.0 }, Pack::Bulb, "A lamp for the mains: 0.18 A when it is hot."),
    unit("220V 100W", Model::Lamp { volts: 220.0, watts: 100.0 }, Pack::Bulb, "A bright lamp for the mains: 0.45 A hot, 5 A for the first moment."),
    // ---- Microphones. The figures of the CMA-4544PF-W are those of its sheet: -44 dB
    // (0 dB is a volt for a pascal, at 1 kHz), on 3 V through 2.2 kΩ, half a milliampere
    // at most. What it takes is set in the middle of what such capsules take.
    unit(
        "CMA-4544PF-W",
        Model::Microphone {
            sensitivity: 6.3e-3,
            load: 2200.0,
            amps: 0.3e-3,
        },
        Pack::Capsule,
        "An electret capsule of 9.7 mm: 6.3 mV for a pascal of sound, on 3 V through 2.2 kΩ.",
    ),
    // ---- Cells and batteries, which run down. What each holds and what is inside it
    // are its maker's where the maker says it: `docs/RESEARCH.md`, 15, has which figure
    // is from where, and which is only usual.
    unit("6LR61", Model::Cell { chem: Chem::Alkaline, cells: 6, amp_hours: 0.62, ohms: 1.7, most: 0.5 }, Pack::Block9, "A 9 V block, alkaline: six small cells in a row. About 600 mAh at 10 mA, and three quarters of that at 50 mA."),
    unit("LR6", Model::Cell { chem: Chem::Alkaline, cells: 1, amp_hours: 2.9, ohms: 0.15, most: 2.0 }, Pack::RoundCell, "An AA cell, alkaline: 1.5 V, about 2850 mAh at 25 mA and 1900 mAh at 250 mA."),
    unit("LR03", Model::Cell { chem: Chem::Alkaline, cells: 1, amp_hours: 1.25, ohms: 0.25, most: 1.0 }, Pack::RoundCell, "An AAA cell, alkaline: 1.5 V, about 1200 mAh at a light load."),
    unit("4xLR6", Model::Cell { chem: Chem::Alkaline, cells: 4, amp_hours: 2.9, ohms: 0.7, most: 2.0 }, Pack::Holder, "Four AA cells in a holder: 6 V, for a small robot."),
    unit("CR2032", Model::Cell { chem: Chem::LithiumCoin, cells: 1, amp_hours: 0.235, ohms: 15.0, most: 0.015 }, Pack::Coin, "A coin of lithium: 3 V and 235 mAh, for years of a few microamperes. For long it gives 3 mA at most."),
    unit("INR18650-25R", Model::Cell { chem: Chem::LithiumIon, cells: 1, amp_hours: 2.5, ohms: 0.025, most: 20.0 }, Pack::RoundCell, "A lithium-ion cell of 18 by 65 mm: 3.6 V, 2500 mAh, and 20 A if it must."),
    unit("2xINR18650-25R", Model::Cell { chem: Chem::LithiumIon, cells: 2, amp_hours: 2.5, ohms: 0.06, most: 20.0 }, Pack::Holder, "Two lithium-ion cells in a holder: 7.2 V on the label, 8.4 V full."),
    unit("BK-3MCC", Model::Cell { chem: Chem::NickelHydride, cells: 1, amp_hours: 1.9, ohms: 0.03, most: 4.0 }, Pack::RoundCell, "An AA cell that is charged again, nickel and metal hydride: 1.2 V and 1900 mAh."),
    // ---- Fuses.
    unit("F100mA", Model::Fuse { amps: 0.1, slow: false }, Pack::Glass, "Fast, 100 mA."),
    unit("F250mA", Model::Fuse { amps: 0.25, slow: false }, Pack::Glass, "Fast, 250 mA."),
    unit("F500mA", Model::Fuse { amps: 0.5, slow: false }, Pack::Glass, "Fast, 500 mA."),
    unit("F1A", Model::Fuse { amps: 1.0, slow: false }, Pack::Glass, "Fast, 1 A: it goes within a second at twice that."),
    unit("F2A", Model::Fuse { amps: 2.0, slow: false }, Pack::Glass, "Fast, 2 A."),
    unit("F5A", Model::Fuse { amps: 5.0, slow: false }, Pack::Glass, "Fast, 5 A."),
    unit("F10A", Model::Fuse { amps: 10.0, slow: false }, Pack::Glass, "Fast, 10 A."),
    unit("T500mA", Model::Fuse { amps: 0.5, slow: true }, Pack::Glass, "Slow, 500 mA: it lets the rush of a transformer or a motor pass."),
    unit("T1A", Model::Fuse { amps: 1.0, slow: true }, Pack::Glass, "Slow, 1 A."),
    unit("T2A", Model::Fuse { amps: 2.0, slow: true }, Pack::Glass, "Slow, 2 A."),
    // ---- Modules: a sensor on a small board, read over two wires.
    unit(
        "GY-521",
        Model::Motion { small: false },
        Pack::Breakout,
        "The MPU-6050 on its usual blue board: three axes of acceleration and three of turning, at address 0x68, or 0x69 with AD0 high. It has its own 3.3 V regulator, so VCC takes 3.3 V or 5 V.",
    ),
    unit(
        "MPU-6050 mini",
        Model::Motion { small: true },
        Pack::Breakout,
        "The same sensor on a board of 15 by 12 mm with six pads: V, G, S (clock), D (data), I (interrupt) and A (address).",
    ),
    // ---- Motors with brushes. The figures are those of Mabuchi's FA-130RA-18100, of the
    // yellow TT motor as its makers list it, and of Pololu's micro metal gearmotor (6 V,
    // high power), whose motor is the N20.
    unit(
        "130",
        motor(3.0, 12_300.0, 0.15, 2.1, 3.53e-3, 1.0),
        Pack::Can,
        "The small motor of toys and fans, for 1.5 to 3 V: fast and weak, 12 300 turns a minute with nothing on its shaft.",
    ),
    unit(
        "TT 1:48",
        motor(6.0, 200.0, 0.16, 1.5, 0.078, 48.0),
        Pack::Gearbox,
        "The yellow gear motor of robot cars, its shaft out of both sides for a wheel: 200 turns a minute on 6 V, and it runs from 3 V.",
    ),
    unit(
        "TT 1:120",
        motor(6.0, 80.0, 0.16, 1.5, 0.18, 120.0),
        Pack::Gearbox,
        "The same motor with more gears: 80 turns a minute on 6 V, and more than twice the push.",
    ),
    unit(
        "N20 1:30",
        motor(6.0, 1000.0, 0.1, 1.6, 0.056, 30.0),
        Pack::MicroGear,
        "A motor the size of a finger joint with a gearbox of metal on its nose: 1000 turns a minute on 6 V.",
    ),
    unit(
        "N20 1:100",
        motor(6.0, 310.0, 0.1, 1.6, 0.167, 100.0),
        Pack::MicroGear,
        "The usual one for a small robot: 310 turns a minute on 6 V, and 1.7 kg at a centimetre from its shaft before it stalls.",
    ),
    unit(
        "N20 1:298",
        motor(6.0, 100.0, 0.1, 1.6, 0.4, 298.0),
        Pack::MicroGear,
        "Slow and strong: 100 turns a minute on 6 V. Its gears give way before its motor does: it is not to be stalled.",
    ),
    // ---- What drives motors both ways: two bridges in a chip. The figures are those of
    // the datasheets of ST (L298N, L293D), Toshiba, Texas Instruments and Mixic.
    unit(
        "L298N module",
        Model::Driver { chip: Bridges::L298N },
        Pack::Module,
        "The red board of every robot kit: two motors at up to 2 A each, on 7 to 35 V. Its transistors keep 1.5 V for themselves at a small motor and 2.6 V at 1 A, so a 6 V motor wants more than 6 V. ENA and ENB are high when nothing is joined to them, as with their jumpers on.",
    ),
    unit(
        "L293D",
        Model::Driver { chip: Bridges::L293D },
        Pack::Dip16,
        "Two motors at up to 0.6 A each, with the diodes for their windings inside. It keeps about 2.6 V for itself, and its logic wants 5 V at VCC1.",
    ),
    unit(
        "TB6612FNG",
        Model::Driver { chip: Bridges::Tb6612 },
        Pack::Breakout,
        "Two motors at up to 1.2 A each, on 2.5 to 13.5 V. Its MOSFETs are half an ohm together, so next to nothing is lost. STBY has to be high, or it sleeps.",
    ),
    unit(
        "DRV8833",
        Model::Driver { chip: Bridges::Drv8833 },
        Pack::Breakout,
        "Two motors at up to 1.5 A each, on 2.7 to 10.8 V, from one supply for everything. Two inputs for each motor: the pulses go on one of them.",
    ),
    unit(
        "MX1508",
        Model::Driver { chip: Bridges::Mx1508 },
        Pack::Breakout,
        "The small red board sold as a \"mini L298N\": MOSFETs, 2 to 9.6 V, 1.5 A for the first motor and 0.8 A for the second. An input is high only above three fifths of its supply.",
    ),
    // ---- Servos. The figures are those of Tower Pro's sheets for the SG90, the MG90S and
    // the MG996R, and of Feetech's for the FS90R, each at the lower of its two voltages.
    unit(
        "SG90",
        servo(4.8, 0.1, 0.1, 0.65, 8e-3, 0.176, 10e-6, 7.2, false),
        Pack::Micro,
        "The blue servo of nine grams in every kit: 180 degrees, 0.1 s for 60 of them, and 1.8 kg at a centimetre before it stalls. It takes 0.65 A when it is held, which is more than the 5 V pin of a board gives.",
    ),
    unit(
        "MG90S",
        servo(4.8, 0.1, 0.12, 0.7, 8e-3, 0.176, 5e-6, 7.2, false),
        Pack::Micro,
        "The same size with gears of metal: it stands being held better, and follows a pulse to within half a degree.",
    ),
    unit(
        "MG996R",
        servo(6.0, 0.14, 0.5, 2.5, 10e-3, 1.079, 5e-6, 8.64, false),
        Pack::Standard,
        "The standard size, for an arm or a steering: 11 kg at a centimetre on 6 V, and 2.5 A when it is held. It needs a supply of its own.",
    ),
    unit(
        "FS90R",
        servo(4.8, 0.0909, 0.1, 0.55, 5e-3, 0.127, 90e-6, 7.2, true),
        Pack::Micro,
        "A servo that turns without end, for a wheel: a pulse of 1500 µs stops it, a longer one turns it one way and a shorter one the other, up to 110 turns a minute.",
    ),
    // ---- Relays on their boards. The relay is Songle's SRD-05VDC-SL-C on both. The KY-019
    // is as it is drawn for the kit of 37 sensors; the other as the boards with an
    // optocoupler are drawn (`docs/RESEARCH.md`, 11.1).
    unit(
        "KY-019",
        Model::RelayBoard { low: false },
        Pack::Breakout,
        "The relay board of the kit of 37 sensors: S high switches it on. Its transistor takes 4 mA from the pin and gives the coil its 70; the diode across the coil and a light are on the board. It wants 5 V: on 3.3 V the coil does not pull in.",
    ),
    unit(
        "Relay module, active low",
        Model::RelayBoard { low: true },
        Pack::Breakout,
        "The blue board with an optocoupler: IN low switches it on, and IN high, or left open, lets it go. It takes 2 mA out of the pin that pulls it low. A pin of 3.3 V lets it go as well as one of 5 V does; its supply has to be 5 V all the same.",
    ),
    // ---- MOSFETs on their boards (`docs/RESEARCH.md`, 11.2).
    unit(
        "IRF520 module",
        Model::FetBoard { fet: Fets::Irf520 },
        Pack::Breakout,
        "The red board with an IRF520: SIG high joins V- to ground. The IRF520 is made for 10 V at its gate. With 5 V there it is a resistor of about an ohm and passes one ampere at the most; with 3.3 V it hardly opens. Enough for a strip of lights or a small pump on a 5 V board, and the wrong part for an ESP32.",
    ),
    unit(
        "D4184 module",
        Model::FetBoard { fet: Fets::D4184 },
        Pack::Breakout,
        "Two AOD4184A side by side: four thousandths of an ohm with 3.3 V or 5 V at its input, for loads of 5 to 36 V and up to 15 A. What the board with the IRF520 is taken for.",
    ),
    // ---- The ULN2003A, by Texas Instruments' sheet, and the board it is sold on with a
    // stepper (`docs/RESEARCH.md`, 11.3).
    unit(
        "ULN2003A",
        Model::Sinks { board: false },
        Pack::Dip16,
        "Seven switches to ground in one chip, each for half an ampere and 50 V, each driven straight from a pin: its 2.7 kΩ is inside. Each keeps about a volt for itself. COM goes to the supply of what is switched, and the diodes inside then take the kick of a coil.",
    ),
    unit(
        "ULN2003 board",
        Model::Sinks { board: true },
        Pack::Breakout,
        "The small board that comes with a 28BYJ-48: four of the seven switches of a ULN2003A, a light for each, and the supply of the motor on its red wire.",
    ),
    // ---- Steppers. Kiatronics' sheet for the 28BYJ-48 of 5 V (`docs/RESEARCH.md`, 11.4).
    unit(
        "28BYJ-48",
        stepper(5.0, 50.0, 32.0, 63.683_95, 0.060),
        Pack::StepCan,
        "The small stepper of every kit: four coils of 50 Ω for 5 V, 32 steps a turn inside and gears of 63.68 to one. That is 2038 steps for a turn of its shaft, not quite the 2048 it is sold with. It starts at up to 19 turns a minute, and stands still and buzzes when it is asked for more.",
    ),
    // ---- Brushless motors, by the sheet of the A2212 and what its sellers list for its
    // other windings, and the speed controller sold with them (`docs/RESEARCH.md`, 12).
    unit(
        "A2212 1000KV",
        brushless(1000.0, 0.090, 0.5, 12.0),
        Pack::Outrunner,
        "The brushless motor of a first drone or plane: 1000 turns a minute for each volt, for propellers of 8 to 10 inches on two or three lithium cells. With a 10 × 4.5 on three cells it lifts about 870 g and takes 15 A, which is more than the 12 A it stands for long.",
    ),
    unit(
        "A2212 1400KV",
        brushless(1400.0, 0.065, 0.7, 16.0),
        Pack::Outrunner,
        "The same motor with fewer turns of thicker wire: 1400 turns a minute for each volt, for propellers of 7 to 9 inches. A propeller of 10 inches asks 28 A of it, which it does not stand.",
    ),
    unit(
        "A2212 2200KV",
        brushless(2200.0, 0.045, 1.4, 28.0),
        Pack::Outrunner,
        "Wound for speed: 2200 turns a minute for each volt, for a propeller of 6 inches on a small plane. With a large propeller it is next to a short circuit.",
    ),
    unit(
        "30A ESC",
        Model::Esc { amps: 30.0, cells: 3.0, bec: 2.0 },
        Pack::Sleeve,
        "The speed controller sold with those motors: 30 A, two or three lithium cells, and a regulator that gives 5 V and up to 2 A to the board that tells it what to do. It does nothing until it has seen the throttle at zero.",
    ),
    // ---- Radios on their boards, spoken to over the four-wire bus: Nordic's sheet for the
    // nRF24L01+, Semtech's for the SX1278, and what their sellers give for the boards
    // (`docs/RESEARCH.md`, 13).
    unit(
        "nRF24L01+",
        Model::Radio { chip: Radios::Nrf24 },
        Pack::RadioBoard,
        "The 2.4 GHz radio of every kit: packets of up to 32 bytes on one of 126 channels, each answered by the other side, at 250 kbit/s, 1 or 2 Mbit/s and up to 0 dBm. Its supply is 3.3 V and no more; its pins stand 5 V.",
    ),
    unit(
        "nRF24L01+ PA LNA",
        Model::Radio { chip: Radios::Nrf24Pa },
        Pack::RadioAerial,
        "The same radio behind an amplifier each way, with an antenna that is screwed on: a hundred times the power and ten times as keen an ear, and ten times the current. It needs a supply of 3.3 V that gives 115 mA.",
    ),
    unit(
        "Ra-02",
        Model::Radio { chip: Radios::Ra02 },
        Pack::RadioCan,
        "A LoRa modem for 433 MHz, the SX1278: it sends slowly, as chirps, and is read kilometres away, below the noise. It is for 3.3 V altogether: neither its supply nor its pins stand 5 V.",
    ),
];

/// What stands for a number that this version does not know: a part of a later one.
static UNKNOWN: UnitDef = unit("?", Model::Fuse { amps: 1.0, slow: false }, Pack::Glass, "A part this version of Kislap does not know.");

/// The part of this number, whatever the case of its letters.
pub fn find(number: &str) -> Option<&'static UnitDef> {
    UNITS.iter().find(|def| def.number.eq_ignore_ascii_case(number))
}

/// The part of this number, or what stands for one that is not known.
pub fn def(number: &str) -> &'static UnitDef {
    find(number).unwrap_or(&UNKNOWN)
}

// ---- Where the pins of each family are on its symbol.

static PINS_REG: [PinDef; 3] = [pin(-3, 0, "IN"), pin(3, 0, "OUT"), pin(0, 2, "GND")];
static PINS_REG_ADJ: [PinDef; 3] = [pin(-3, 0, "IN"), pin(3, 0, "OUT"), pin(0, 2, "ADJ")];
static PINS_REG_EN: [PinDef; 4] = [pin(-3, 0, "IN"), pin(3, 0, "OUT"), pin(0, 2, "GND"), pin(-3, 1, "EN")];
/// The legs of a 555 in the order they are numbered, 1 to 8, each where a schematic has
/// it: what times it on the left, its supply above, ground below, its output on the right.
/// Wired so, its usual circuits are drawn without one wire crossing another. On the board it
/// is the chip it is, with its legs in two rows.
static PINS_TIMER: [PinDef; 8] = [
    pin(-1, 5, "GND"),
    pin(-4, 2, "TRIG"),
    pin(4, 0, "OUT"),
    pin(-1, -5, "RESET"),
    pin(1, 5, "CTRL"),
    pin(-4, 0, "THRES"),
    pin(-4, -2, "DISCH"),
    pin(1, -5, "VCC"),
];
static PINS_COMPARE: [PinDef; 5] = [pin(-3, 1, "IN+"), pin(-3, -1, "IN-"), pin(3, 0, "OUT"), pin(0, -2, "V+"), pin(0, 2, "V-")];
static PINS_BRIDGE: [PinDef; 4] = [pin(-3, 0, "~"), pin(3, 0, "~"), pin(0, -3, "+"), pin(0, 3, "-")];
static PINS_RELAY: [PinDef; 5] = [pin(-3, -1, "A1"), pin(-3, 1, "A2"), pin(0, 3, "COM"), pin(3, -1, "NO"), pin(3, 1, "NC")];
static PINS_TRAFO: [PinDef; 4] = [pin(-3, -2, "P1"), pin(-3, 2, "P2"), pin(3, -2, "S1"), pin(3, 2, "S2")];
static PINS_TRAFO_TAP: [PinDef; 5] = [pin(-3, -2, "P1"), pin(-3, 2, "P2"), pin(3, -2, "S1"), pin(3, 2, "S2"), pin(3, 0, "CT")];
static PINS_NJFET: [PinDef; 3] = [pin(1, -2, "drain"), pin(-2, 0, "gate"), pin(1, 2, "source")];
static PINS_PJFET: [PinDef; 3] = [pin(1, 2, "drain"), pin(-2, 0, "gate"), pin(1, -2, "source")];
static PINS_NPAIR: [PinDef; 3] = [pin(1, -2, "collector"), pin(-2, 0, "base"), pin(1, 2, "emitter")];
static PINS_PPAIR: [PinDef; 3] = [pin(1, 2, "collector"), pin(-2, 0, "base"), pin(1, -2, "emitter")];
static PINS_SCR: [PinDef; 3] = [pin(-2, 0, "anode"), pin(2, 0, "cathode"), pin(1, 2, "gate")];
static PINS_TRIAC: [PinDef; 3] = [pin(-2, 0, "MT2"), pin(2, 0, "MT1"), pin(1, 2, "gate")];
static PINS_TWO: [PinDef; 2] = [pin(-2, 0, "A"), pin(2, 0, "B")];
/// A motor turns forwards, clockwise as one looks at its shaft, with its plus above its minus.
static PINS_MOTOR: [PinDef; 2] = [pin(-2, 0, "+"), pin(2, 0, "-")];
static PINS_OPTO: [PinDef; 4] = [pin(-3, -1, "anode"), pin(-3, 1, "cathode"), pin(3, -1, "collector"), pin(3, 1, "emitter")];
/// The pins of a GY-521 in the order they stand on it, each where a schematic has it: the
/// supply above, ground below, the bus on the left, what it tells and is told on the right.
static PINS_MOTION: [PinDef; 8] = [
    pin(0, -4, "VCC"),
    pin(0, 4, "GND"),
    pin(-4, -1, "SCL"),
    pin(-4, 1, "SDA"),
    pin(4, 2, "XDA"),
    pin(4, 1, "XCL"),
    pin(4, -1, "AD0"),
    pin(4, -2, "INT"),
];
static PINS_MOTION_SMALL: [PinDef; 6] = [pin(0, -4, "VCC"), pin(0, 4, "GND"), pin(-4, -1, "SCL"), pin(-4, 1, "SDA"), pin(4, -1, "INT"), pin(4, 1, "AD0")];
// The pins of the drivers, each where a schematic has it: what a board tells it on the
// left, the motors on the right, the supplies above and ground below. Their order is what
// `Bridges::pins` goes by.
static PINS_L298N: [PinDef; 13] = [
    pin(-5, -3, "ENA"),
    pin(-5, -2, "IN1"),
    pin(-5, -1, "IN2"),
    pin(-5, 1, "IN3"),
    pin(-5, 2, "IN4"),
    pin(-5, 3, "ENB"),
    pin(5, -3, "OUT1"),
    pin(5, -1, "OUT2"),
    pin(5, 1, "OUT3"),
    pin(5, 3, "OUT4"),
    pin(-2, -5, "12V"),
    pin(2, -5, "5V"),
    pin(0, 5, "GND"),
];
static PINS_L293D: [PinDef; 13] = [
    pin(-5, -3, "EN1"),
    pin(-5, -2, "IN1"),
    pin(-5, -1, "IN2"),
    pin(-5, 1, "IN3"),
    pin(-5, 2, "IN4"),
    pin(-5, 3, "EN2"),
    pin(5, -3, "OUT1"),
    pin(5, -1, "OUT2"),
    pin(5, 1, "OUT3"),
    pin(5, 3, "OUT4"),
    pin(-2, -5, "VCC2"),
    pin(2, -5, "VCC1"),
    pin(0, 5, "GND"),
];
static PINS_TB6612: [PinDef; 14] = [
    pin(-5, -3, "PWMA"),
    pin(-5, -2, "AIN1"),
    pin(-5, -1, "AIN2"),
    pin(-5, 0, "STBY"),
    pin(-5, 1, "BIN1"),
    pin(-5, 2, "BIN2"),
    pin(-5, 3, "PWMB"),
    pin(5, -3, "AO1"),
    pin(5, -1, "AO2"),
    pin(5, 1, "BO1"),
    pin(5, 3, "BO2"),
    pin(-2, -5, "VM"),
    pin(2, -5, "VCC"),
    pin(0, 5, "GND"),
];
static PINS_DRV8833: [PinDef; 11] = [
    pin(-5, -2, "AIN1"),
    pin(-5, -1, "AIN2"),
    pin(-5, 0, "SLP"),
    pin(-5, 1, "BIN1"),
    pin(-5, 2, "BIN2"),
    pin(5, -3, "AO1"),
    pin(5, -1, "AO2"),
    pin(5, 1, "BO1"),
    pin(5, 3, "BO2"),
    pin(0, -5, "VM"),
    pin(0, 5, "GND"),
];
/// The three wires of a servo, in the order of its plug: the signal, the supply, ground.
static PINS_SERVO: [PinDef; 3] = [pin(-3, -1, "signal"), pin(-3, 0, "V+"), pin(-3, 1, "GND")];
static PINS_MX1508: [PinDef; 10] = [
    pin(-5, -2, "IN1"),
    pin(-5, -1, "IN2"),
    pin(-5, 1, "IN3"),
    pin(-5, 2, "IN4"),
    pin(5, -3, "A1"),
    pin(5, -1, "A2"),
    pin(5, 1, "B1"),
    pin(5, 3, "B2"),
    pin(0, -5, "+"),
    pin(0, 5, "-"),
];
/// A relay on its board: what a board tells it and its supply on the left, its contact on
/// the right. The two kinds have their pins in the same places, so that one takes the
/// place of the other without a wire being moved.
static PINS_RELAY_HIGH: [PinDef; 6] = [pin(-4, -1, "S"), pin(-4, 0, "+"), pin(-4, 1, "-"), pin(4, 0, "COM"), pin(4, -1, "NO"), pin(4, 1, "NC")];
static PINS_RELAY_LOW: [PinDef; 6] = [pin(-4, -1, "IN"), pin(-4, 0, "VCC"), pin(-4, 1, "GND"), pin(4, 0, "COM"), pin(4, -1, "NO"), pin(4, 1, "NC")];
/// A MOSFET on its board: what a board tells it on the left, the supply of the load above
/// and below, the load on the right. Both grounds are the same copper.
static PINS_FET_IRF: [PinDef; 6] = [pin(-4, -1, "SIG"), pin(-4, 1, "GND"), pin(0, -3, "VIN"), pin(0, 3, "GND"), pin(4, -1, "V+"), pin(4, 1, "V-")];
static PINS_FET_D4184: [PinDef; 6] = [pin(-4, -1, "PWM"), pin(-4, 1, "GND"), pin(0, -3, "DC+"), pin(0, 3, "DC-"), pin(4, -1, "OUT+"), pin(4, 1, "OUT-")];
/// The sixteen legs of a ULN2003A in the order they are numbered: its seven inputs down
/// the left, ground, the pin its diodes share, and its seven outputs up the right, each
/// opposite its input.
static PINS_SINKS: [PinDef; 16] = [
    pin(-4, -3, "1B"),
    pin(-4, -2, "2B"),
    pin(-4, -1, "3B"),
    pin(-4, 0, "4B"),
    pin(-4, 1, "5B"),
    pin(-4, 2, "6B"),
    pin(-4, 3, "7B"),
    pin(0, 5, "E"),
    pin(0, -5, "COM"),
    pin(4, 3, "7C"),
    pin(4, 2, "6C"),
    pin(4, 1, "5C"),
    pin(4, 0, "4C"),
    pin(4, -1, "3C"),
    pin(4, -2, "2C"),
    pin(4, -3, "1C"),
];
/// The board of a stepper: its four inputs on the left, the five wires of the motor on
/// the right in the order of its plug, its supply above and ground below.
static PINS_SINK_BOARD: [PinDef; 11] = [
    pin(-4, -2, "IN1"),
    pin(-4, -1, "IN2"),
    pin(-4, 0, "IN3"),
    pin(-4, 1, "IN4"),
    pin(4, -2, "A"),
    pin(4, -1, "B"),
    pin(4, 0, "C"),
    pin(4, 1, "D"),
    pin(4, 2, "RED"),
    pin(0, -4, "+"),
    pin(0, 4, "-"),
];
/// The five wires of a 28BYJ-48 in the order of its plug: blue, pink, yellow, orange,
/// and the red one that all four coils share. They face the pins of its board.
static PINS_STEPPER: [PinDef; 5] = [pin(-3, -2, "A"), pin(-3, -1, "B"), pin(-3, 0, "C"), pin(-3, 1, "D"), pin(-3, 2, "RED")];
/// The three wires of a brushless motor. They face those of its controller, so that
/// three straight wires join the two.
static PINS_BRUSHLESS: [PinDef; 3] = [pin(-3, -1, "A"), pin(-3, 0, "B"), pin(-3, 1, "C")];
/// The wires of a speed controller: its lead of three with the plug of a servo on the
/// left (the signal, the 5 V it gives, ground), the battery above and below, and the three
/// wires of the motor on the right.
static PINS_ESC: [PinDef; 8] = [
    pin(-4, -1, "S"),
    pin(-4, 0, "5V"),
    pin(-4, 1, "GND"),
    pin(0, -4, "BAT+"),
    pin(0, 4, "BAT-"),
    pin(4, -1, "A"),
    pin(4, 0, "B"),
    pin(4, 1, "C"),
];
/// The eight pins of an nRF24L01+ on its board: its supply above and ground below, on
/// the left what a board tells it (the wire that lets it send or listen, the four of the
/// bus), and on the right the pin with which it asks for attention.
static PINS_NRF: [PinDef; 8] = [
    pin(0, -4, "VCC"),
    pin(0, 4, "GND"),
    pin(-4, -2, "CE"),
    pin(-4, -1, "CSN"),
    pin(-4, 0, "SCK"),
    pin(-4, 1, "MOSI"),
    pin(-4, 2, "MISO"),
    pin(4, 0, "IRQ"),
];
/// The pads of a Ra-02 that a sketch uses, in the same places: its reset where the other
/// has its enable, and the first of its six pins that tell of what has happened.
static PINS_RA02: [PinDef; 8] = [
    pin(0, -4, "3V3"),
    pin(0, 4, "GND"),
    pin(-4, -2, "RST"),
    pin(-4, -1, "NSS"),
    pin(-4, 0, "SCK"),
    pin(-4, 1, "MOSI"),
    pin(-4, 2, "MISO"),
    pin(4, 0, "DIO0"),
];

// Which pin is which, by name, for what wires the parts and what reads them.
pub const REG_IN: usize = 0;
pub const REG_OUT: usize = 1;
pub const REG_REF: usize = 2;
pub const REG_EN: usize = 3;
pub const TIMER_GND: usize = 0;
pub const TIMER_TRIG: usize = 1;
pub const TIMER_OUT: usize = 2;
pub const TIMER_RESET: usize = 3;
pub const TIMER_CTRL: usize = 4;
pub const TIMER_THRES: usize = 5;
pub const TIMER_DISCH: usize = 6;
pub const TIMER_VCC: usize = 7;
pub const RELAY_COM: usize = 2;
pub const RELAY_NO: usize = 3;
pub const RELAY_NC: usize = 4;

// Which of its devices is which, in the order [`build`] makes them.
/// Of a 555: its output stage, and the transistor on its discharge leg.
pub const TIMER_STAGE: usize = 7;
pub const TIMER_DRAIN: usize = 8;
/// Of a relay: its coil, and its two contacts.
pub const RELAY_COIL: usize = 0;
pub const RELAY_MAKE: usize = 1;
pub const RELAY_BREAK: usize = 2;
/// Of a thyristor: what switches it, the junction its current passes, and its gate (a
/// TRIAC has two of each of those, one for each way).
// The pins of a motion sensor that both of its boards have in the same place, its devices
// in the order `build` makes them, and the point inside it: what its regulator makes.
pub const MOTION_VCC: usize = 0;
pub const MOTION_GND: usize = 1;
pub const MOTION_SCL: usize = 2;
pub const MOTION_SDA: usize = 3;
pub const MOTION_DRIVER: usize = 5;
pub const MOTION_RAIL: usize = 0;

/// Where the address pin and the interrupt pin of a motion sensor are on its board.
pub const fn motion_pins(small: bool) -> (usize, usize) {
    if small {
        (5, 4)
    } else {
        (6, 7)
    }
}

pub const LATCH_SWITCH: usize = 0;
pub const LATCH_PATH: usize = 1;
pub const SCR_GATE: usize = 2;
pub const TRIAC_GATE: usize = 3;

// Which figure is which of what a unit shows of itself (`unitlive::Shown`), after its first.
/// Of a 555 that goes round: how much of the time its output is high, and how long one
/// round takes, s. And whether that is too quick to follow, which is not the part's to
/// say: the application writes it there, for it knows how fast the circuit is watched.
pub const TIMER_SHARE: usize = 3;
pub const TIMER_ROUND: usize = 4;
pub const TIMER_QUICK: usize = 5;
/// Of a thyristor: the same three.
pub const LATCH_SHARE: usize = 1;
pub const LATCH_ROUND: usize = 2;
pub const LATCH_QUICK: usize = 3;
/// Of a lamp: its light, its power and its resistance as they are told, which is what
/// they are on average.
pub const LAMP_LIGHT: usize = 3;
pub const LAMP_POWER: usize = 4;
pub const LAMP_OHMS: usize = 5;
/// Of a motor: how fast its shaft turns, as a share of what it does on its voltage with
/// nothing on it, below nought when it turns backwards, as it is told (in whole per cent,
/// over a few turns); whether a hand holds it; whether it stands still; where its shaft
/// is, in radians; its speed in this moment; and how much of what stalls it is on its shaft.
pub const MOTOR_SPEED: usize = 0;
pub const MOTOR_HELD: usize = 1;
pub const MOTOR_STILL: usize = 2;
pub const MOTOR_ANGLE: usize = 3;
pub const MOTOR_NOW: usize = 4;
pub const MOTOR_LOAD: usize = 5;
/// The devices of a motor, in the order [`build`] makes them: its winding, its inertia,
/// its smooth friction, what its dry friction and its load take, the hand on its shaft,
/// and last the iron of its armature.
pub const MOTOR_WINDING: usize = 0;
pub const MOTOR_SPIN: usize = 1;
pub const MOTOR_TAKES: usize = 3;
pub const MOTOR_HOLD: usize = 4;
/// How many times the resistance of the wire the iron of a motor's armature is to what
/// changes too fast to pass through the winding as through a coil: the iron takes it up
/// as a resistance does. Without it the winding and the few picofarads of whatever
/// switches it ring three hundred thousand times a second for a hundred rounds after
/// every pulse, which no motor does: its iron stops that within a round. Four hundred
/// times is what stops it without a swing either way, for a winding of four ohms.
const IRON: f64 = 400.0;
/// The legs of a microphone, and which of its devices is what its diaphragm gives.
pub const MIC_PLUS: usize = 0;
pub const MIC_MINUS: usize = 1;
pub const MIC_SOURCE: usize = 0;
/// The gate voltage that shuts the transistor of a microphone, V, and how much its
/// current grows with each volt across it, as a share.
pub const MIC_PINCH: f64 = 0.6;
pub const MIC_LAMBDA: f64 = 0.01;
/// What is set on a microphone: how loud the sound at it is, dB; its pitch, Hz; and
/// how many times hands were clapped beside it.
pub const MIC_SET_SOUND: usize = 0;
pub const MIC_SET_TONE: usize = 1;
pub const MIC_SET_CLAPS: usize = 2;
/// Of a microphone: how loud what it hears in this moment is, dB, and its pitch, Hz.
pub const MIC_HEARS: usize = 0;
pub const MIC_PITCH: usize = 1;
/// The loudest sound that can be set on a microphone, dB, and the pitch of a sound
/// until another is set, Hz.
pub const MIC_LOUDEST: f64 = 130.0;
pub const MIC_USUAL_TONE: f64 = 1000.0;
/// A clap of the hands beside a microphone, as it is taken here: how loud, dB, at what
/// pitch, Hz, and for how long, s. No sheet gives these, and two papers measured them
/// (`docs/RESEARCH.md`, 24): a meter 60 cm from the hands read 76 to 85 dB on average
/// over eleven ways of holding them and 97 dB at most (Papadakis and Stavroulakis, 2020),
/// and neither paper says how fast its meter was. A meter with the usual fast needle
/// would read this burst as 102 dB: the loudest clap of theirs, heard from 35 cm.
pub const CLAP_DB: f64 = 110.0;
pub const CLAP_HERTZ: f64 = 2500.0;
pub const CLAP_SECONDS: f64 = 0.02;

/// The legs of a cell, and which of its devices is the cell.
pub const CELL_PLUS: usize = 0;
pub const CELL_MINUS: usize = 1;
pub const CELL_SOURCE: usize = 0;
/// What is set on a cell: how full it is as it is put in, as a share, and how many
/// times faster than a watch it runs down. Nought there is a cell that stays as it is.
pub const CELL_SET_LEFT: usize = 0;
pub const CELL_SET_PACE: usize = 1;
/// And how many times another one was put in its place, as full as is set.
pub const CELL_SET_FRESH: usize = 2;
/// Of a cell: how much of what it holds is left, as a share; how full it was put in;
/// what it gives with nothing drawn from it, V; what is inside it, Ω; and what is drawn
/// from it, A.
pub const CELL_LEFT: usize = 0;
pub const CELL_FROM: usize = 1;
pub const CELL_EMF: usize = 2;
pub const CELL_OHMS: usize = 3;
pub const CELL_AMPS: usize = 4;
/// And how many were put in its place before this one.
pub const CELL_FRESH: usize = 5;
/// The share of what it holds that is still deep inside it and cannot be had yet, and how
/// warm it is, °C.
pub const CELL_HELD: usize = 6;
pub const CELL_WARM: usize = 7;
/// The paces a cell can be set to run down at, with what each is called: not at all, as
/// a watch goes, an hour in a minute, and an hour in a second.
pub const CELL_PACES: [(f64, &str); 4] = [(0.0, "Not at all"), (1.0, "As on a bench"), (60.0, "An hour in a minute"), (3600.0, "An hour in a second")];

/// What is set on a cell, each within what it can be: the share it is put in with, its
/// pace, and how many were put in its place. A cell that nothing was set on is full, the
/// first, and runs down as a watch goes.
pub fn cell_set(set: &[f64]) -> (f64, f64, f64) {
    let at = |index: usize| set.get(index).copied().filter(|value| value.is_finite());
    (
        at(CELL_SET_LEFT).unwrap_or(1.0).clamp(0.0, 1.0),
        at(CELL_SET_PACE).unwrap_or(1.0).clamp(0.0, 3600.0),
        at(CELL_SET_FRESH).unwrap_or(0.0).max(0.0).round(),
    )
}

/// What is set on a microphone, each within what it can be: decibels, hertz, claps.
pub fn mic_set(set: &[f64]) -> (f64, f64, f64) {
    let at = |index: usize| set.get(index).copied().filter(|value| value.is_finite());
    (
        at(MIC_SET_SOUND).unwrap_or(0.0).clamp(0.0, MIC_LOUDEST),
        at(MIC_SET_TONE).filter(|hertz| *hertz > 0.0).unwrap_or(MIC_USUAL_TONE).clamp(20.0, 20_000.0),
        at(MIC_SET_CLAPS).unwrap_or(0.0).max(0.0),
    )
}

/// The pressure of a sound of so many decibels as a meter reads it, Pa: twenty
/// millionths of a pascal are nought decibels, and every twenty decibels are ten times.
pub fn pascals(decibels: f64) -> f64 {
    20e-6 * 10f64.powf(decibels / 20.0)
}

/// What is set on a motor: the load on its shaft as a share of what stalls it, and
/// whether a hand holds it (1) or not (0).
pub const MOTOR_SET_LOAD: usize = 0;
pub const MOTOR_SET_HELD: usize = 1;

/// Of a driver, what each of its two bridges does in this moment ([`DRIVER_OFF`] and
/// what follows it); whether its logic is awake; whether its own heat has shut it down;
/// and, for each bridge that is switched on and off again and again, how much of the time
/// it drives (below nought when it drives the other way) and how long a round takes, s.
pub const DRIVER_DOES: [usize; 2] = [0, 1];
pub const DRIVER_AWAKE: usize = 2;
pub const DRIVER_HOT: usize = 3;
pub const DRIVER_SHARE: [usize; 2] = [4, 6];
pub const DRIVER_ROUND: [usize; 2] = [5, 7];
/// What a bridge does: nothing, so that the motor runs out; drives it one way (its first
/// output to the supply, its second to ground) or the other; or brakes it, with both of
/// its ends on ground or both on the supply.
pub const DRIVER_OFF: f32 = 0.0;
pub const DRIVER_ONE_WAY: f32 = 1.0;
pub const DRIVER_OTHER_WAY: f32 = 2.0;
pub const DRIVER_BRAKES: f32 = 3.0;
pub const DRIVER_BRAKES_HIGH: f32 = 4.0;
/// What a switch of a driver that is off still lets through, Ω: about a microampere.
pub const DRIVER_OPEN: f64 = 1e7;
/// What each end of a motor has to ground inside a driver, F: the transistors that are
/// off there, and the diodes. It is small, and it is what says where an end is when
/// nothing drives it: without it, the moment the current of a winding is used up and its
/// two diodes let go at once has no answer the solver can find, and it steps a tenth of
/// a picosecond at a time for ever. It is there for the solver, which finds where the end
/// is and does not hold its steps to what a hundred picofarads do on the way.
pub const DRIVER_FARADS: f64 = 100e-12;
/// What the application sets on a driver: whether its heat has shut it down.
pub const DRIVER_SET_HOT: usize = 0;

/// The pins of a relay on its board.
pub const RELAY_BOARD_SIGNAL: usize = 0;
pub const RELAY_BOARD_PLUS: usize = 1;
pub const RELAY_BOARD_GROUND: usize = 2;
pub const RELAY_BOARD_COM: usize = 3;
pub const RELAY_BOARD_NO: usize = 4;
pub const RELAY_BOARD_NC: usize = 5;
/// What it shows beside what a relay shows: whether its light is on, and whether its
/// input asks for it.
pub const RELAY_BOARD_LIGHT: usize = 2;
pub const RELAY_BOARD_ASKED: usize = 3;
/// The relay on those boards: Songle's SRD-05VDC-SL-C.
pub const RELAY_BOARD_VOLTS: f64 = 5.0;
pub const RELAY_BOARD_OHMS: f64 = 70.0;
/// The pins of a MOSFET on its board.
pub const FET_SIGNAL: usize = 0;
pub const FET_GROUND: usize = 1;
pub const FET_SUPPLY: usize = 2;
pub const FET_SUPPLY_GROUND: usize = 3;
pub const FET_PLUS: usize = 4;
pub const FET_MINUS: usize = 5;
/// Which of its devices the MOSFET is, and what the board shows: whether it is on; how
/// much of the time it is on and how long a round takes, where it is given pulses; and
/// what it passed and what it kept for itself when it was last on, A and V.
pub const FET_SWITCH: usize = 2;
pub const FET_ON: usize = 0;
pub const FET_SHARE: usize = 1;
pub const FET_ROUND: usize = 2;
pub const FET_AMPS: usize = 3;
pub const FET_KEEPS: usize = 4;
/// The pins of a ULN2003A that are not an input or an output, and those of its board.
pub const SINKS_GROUND: usize = 7;
pub const SINKS_COM: usize = 8;
pub const SINK_BOARD_RED: usize = 8;
pub const SINK_BOARD_PLUS: usize = 9;
pub const SINK_BOARD_GROUND: usize = 10;
/// How many switches a ULN2003A has, and how many of them its board uses.
pub const SINKS: usize = 7;
pub const SINKS_ON_BOARD: usize = 4;

/// The input and the output of one switch of a ULN2003A, or of its board, by its
/// number from nought.
pub const fn sink_pins(board: bool, which: usize) -> (usize, usize) {
    if board {
        (which, SINKS_ON_BOARD + which)
    } else {
        (which, 15 - which)
    }
}

/// Which of the devices of a ULN2003A, or of its board, the switch of one of its outputs
/// is, by its number from nought: `build` makes so many devices for each.
pub const fn sink_switch(board: bool, which: usize) -> usize {
    which * if board { 9 } else { 7 }
}

/// From what voltage at its input a switch of a ULN2003A is on, and below what it is
/// off again, V. Its sheet promises 200 mA with 2.4 V there; it begins at about 1.4.
pub const SINK_ON: f64 = 1.75;
pub const SINK_OFF: f64 = 1.35;

/// The wire of a stepper that its coils share.
pub const STEPPER_COM: usize = 4;
/// What a stepper shows: where its shaft is, in radians; how fast it turns and how fast
/// its coils ask it to, in turns a minute; which coils carry current, a bit for each;
/// what it does (below); how many turns it has made since the circuit was started; the
/// load on its shaft; and whether a hand holds it.
pub const STEPPER_ANGLE: usize = 0;
pub const STEPPER_PACE: usize = 1;
pub const STEPPER_ASKED: usize = 2;
pub const STEPPER_COILS: usize = 3;
pub const STEPPER_DOES: usize = 4;
pub const STEPPER_TURNS: usize = 5;
pub const STEPPER_LOAD: usize = 6;
pub const STEPPER_HELD: usize = 7;
/// What a stepper does: nothing, because no coil carries current; it holds where it
/// is; it turns as it is asked; it is asked for more than it can follow.
pub const STEPPER_LIMP: f32 = 0.0;
pub const STEPPER_HOLDS: f32 = 1.0;
pub const STEPPER_FOLLOWS: f32 = 2.0;
pub const STEPPER_FALLS_BEHIND: f32 = 3.0;

/// The points inside a brushless motor: where its three windings meet, where the
/// current its controller gives it on average comes in, and its shaft, which is a
/// capacitor as the shaft of a motor with brushes is.
pub const BRUSHLESS_STAR: usize = 0;
pub const BRUSHLESS_INPUT: usize = 1;
pub const BRUSHLESS_SHAFT: usize = 2;
/// Its devices after the three halves of its windings, in the order [`build`] makes
/// them: its resistance as its controller sees it, its inertia, what its iron takes, what
/// its bearings take, and what the air is to its propeller. The last is no heat of the
/// motor: it is the work the propeller does.
pub const BRUSHLESS_WINDING: usize = 3;
pub const BRUSHLESS_SPIN: usize = 4;
pub const BRUSHLESS_TAKES: usize = 6;
pub const BRUSHLESS_AIR: usize = 7;
/// What a brushless motor shows: how fast it turns, in turns a minute, as it is told
/// (in tens), below nought the other way; where its shaft is, in radians; what drives it
/// (below); the current its controller gives it on average, A; what it generates, V;
/// which propeller is on it; and its speed in this moment.
pub const BRUSHLESS_SPEED: usize = 0;
pub const BRUSHLESS_ANGLE: usize = 1;
pub const BRUSHLESS_DRIVEN: usize = 2;
pub const BRUSHLESS_AMPS: usize = 3;
pub const BRUSHLESS_VOLTS: usize = 4;
pub const BRUSHLESS_PROPELLER: usize = 5;
pub const BRUSHLESS_NOW: usize = 6;
/// What drives a brushless motor: nothing that could; a speed controller on all three
/// of its wires; or one that reaches two of them only.
pub const BRUSHLESS_ALONE: f32 = 0.0;
pub const BRUSHLESS_WIRED: f32 = 1.0;
pub const BRUSHLESS_A_WIRE_SHORT: f32 = 2.0;
/// What is set on a brushless motor: which of [`PROPELLERS`] is on its shaft.
pub const BRUSHLESS_SET_PROPELLER: usize = 0;

/// The pins of a speed controller.
pub const ESC_SIGNAL: usize = 0;
pub const ESC_BEC: usize = 1;
pub const ESC_GND: usize = 2;
pub const ESC_PLUS: usize = 3;
pub const ESC_MINUS: usize = 4;
pub const ESC_OUT: [usize; 3] = [5, 6, 7];
/// Its devices, in the order [`build`] makes them: after its regulator and what its
/// chip and its signal wire take, what stands for each of its three outputs; and the two
/// the netlist adds when a motor is on all three of them, which are what passes the
/// power of the battery on to that motor and the switches the current of the motor
/// goes through.
pub const ESC_PHASES: usize = 4;
pub const ESC_LINK: usize = 7;
pub const ESC_GATE: usize = 8;
/// What a speed controller shows: what it does (below); how many cells it counted; the
/// width of the last pulse it took, in microseconds; how much of the battery it gives the
/// motor; how much of what is asked it still gives, once a battery that ran low made it
/// take its power back; the current it gives the motor on average, A; what is on its
/// three outputs, as a motor shows what drives it; and whether its heat has shut it down.
pub const ESC_DOES: usize = 0;
pub const ESC_CELLS: usize = 1;
pub const ESC_WIDTH: usize = 2;
pub const ESC_DRIVE: usize = 3;
pub const ESC_LIMIT: usize = 4;
pub const ESC_AMPS: usize = 5;
pub const ESC_MOTOR: usize = 6;
pub const ESC_HOT: usize = 7;
/// What a speed controller does: nothing, for want of a supply; it has just been
/// switched on and counts its cells; it waits for pulses; it has pulses, and they do
/// not say zero; it has seen zero and waits for more; it drives its motor; or it drove
/// it, lost its pulses, and stopped.
pub const ESC_OFF: f32 = 0.0;
pub const ESC_WAKES: f32 = 1.0;
pub const ESC_NO_PULSES: f32 = 2.0;
pub const ESC_NOT_ZERO: f32 = 3.0;
pub const ESC_ARMED: f32 = 4.0;
pub const ESC_DRIVES: f32 = 5.0;
pub const ESC_LOST: f32 = 6.0;
/// Or its battery has less than two lithium cells have, and it does not begin.
pub const ESC_WEAK: f32 = 7.0;
/// Or its pulses say zero, and have not said so for long enough yet.
pub const ESC_ARMS: f32 = 8.0;
/// What the application sets on a speed controller: whether its heat has shut it down.
pub const ESC_SET_HOT: usize = 0;

// A radio on its board. Its pins:
pub const RADIO_VCC: usize = 0;
pub const RADIO_GND: usize = 1;
/// The wire beside the bus that it listens to: the enable of an nRF24L01+, the reset of
/// an SX1278.
pub const RADIO_WIRE: usize = 2;
pub const RADIO_SELECT: usize = 3;
pub const RADIO_SCK: usize = 4;
pub const RADIO_MOSI: usize = 5;
pub const RADIO_MISO: usize = 6;
pub const RADIO_IRQ: usize = 7;
// Its devices: what it takes from its supply, and what stands for the pin it asks with.
pub const RADIO_TAKES: usize = 0;
pub const RADIO_ASKS: usize = 1;
// What it shows of itself: what it is doing ([`RADIO_OFF`] and so on), the frequency it
// is on in MHz, how many packets it has sent, sent again, given up and taken, how strong
// the last one that passed it was here, in dBm, and what became of that one
// ([`crate::radiolive::heard_code`]).
pub const RADIO_DOES: usize = 0;
pub const RADIO_MEGAHERTZ: usize = 1;
pub const RADIO_SENT: usize = 2;
pub const RADIO_AGAIN: usize = 3;
pub const RADIO_LOST: usize = 4;
pub const RADIO_TAKEN: usize = 5;
pub const RADIO_STRENGTH: usize = 6;
pub const RADIO_HEARD: usize = 7;
pub const RADIO_OFF: f32 = 0.0;
pub const RADIO_SLEEPS: f32 = 1.0;
pub const RADIO_STANDS_BY: f32 = 2.0;
pub const RADIO_LISTENS: f32 = 4.0;
pub const RADIO_SENDS: f32 = 5.0;
// What is set on it: how many metres along the line it stands, which of
// [`RADIO_PLACES`] it stands in, how many metres to the side of the line, and how high
// its antenna is above the ground.
pub const RADIO_SET_METRES: usize = 0;
pub const RADIO_SET_PLACE: usize = 1;
pub const RADIO_SET_ACROSS: usize = 2;
pub const RADIO_SET_HIGH: usize = 3;
/// What a radio that is switched off still lets through from its supply to ground, Ω, and
/// what its pins are to whatever drives them, Ω.
pub const RADIO_OFF_OHMS: f64 = 5e6;
pub const RADIO_PIN_OHMS: f64 = 1e7;

// The pins of a servo.
pub const SERVO_SIGNAL: usize = 0;
pub const SERVO_PLUS: usize = 1;
pub const SERVO_GND: usize = 2;
/// Of a servo: where its horn is, in degrees (of one that turns without end, how far it
/// has turned, in degrees of the turn it is in); where its pulses ask it to be; whether
/// pulses arrive; how long the last one was, in microseconds; which way that pulse asked
/// it to go (1, -1 or nowhere); whether it stands against one of its stops (-1 the lower,
/// 1 the upper); whether a hand holds its horn; and how fast the horn turned from the
/// pulse before that one to it, as a share of what it does on its voltage with nothing
/// on it, told in whole per cent.
pub const SERVO_ANGLE: usize = 0;
pub const SERVO_ASKED: usize = 1;
pub const SERVO_PULSES: usize = 2;
pub const SERVO_WIDTH: usize = 3;
pub const SERVO_DRIVEN: usize = 4;
pub const SERVO_STOP: usize = 5;
pub const SERVO_HELD: usize = 6;
pub const SERVO_NOW: usize = 7;
/// The devices of a servo after those of the motor inside it, which come first and in
/// the order a motor has them: the four switches that drive that motor (from the supply
/// to its first end, from there to ground, and the same for its second end).
pub const SERVO_SWITCHES: usize = 6;
/// The points inside a servo: the shaft of its motor, as a motor has it, the first end
/// of that motor, and its second, which is this one.
pub const SERVO_SECOND: usize = 2;
/// The pulse that puts the horn of a servo at 0 degrees and the one that puts it at 180,
/// s: the two the Servo library of the Arduino takes for them, which were chosen to suit
/// the servos there are. And how far beyond either the horn can go before it stands
/// against a stop, in degrees.
pub const SERVO_LEAST: f64 = 544e-6;
pub const SERVO_MOST: f64 = 2400e-6;
pub const SERVO_BEYOND: f64 = 5.0;
/// What a servo takes for a pulse at all, s: anything else is not meant for it.
pub const SERVO_PULSE: (f64, f64) = (300e-6, 2700e-6);
/// The pulse at which a servo that turns without end stands still, s.
pub const SERVO_MIDDLE: f64 = 1500e-6;

/// The pulse that asks a servo for this angle, s; and the angle a pulse asks for.
pub fn servo_pulse(degrees: f64) -> f64 {
    SERVO_LEAST + (SERVO_MOST - SERVO_LEAST) * degrees / 180.0
}

pub fn servo_degrees(seconds: f64) -> f64 {
    180.0 * (seconds - SERVO_LEAST) / (SERVO_MOST - SERVO_LEAST)
}

impl UnitDef {
    pub fn family(&self) -> Family {
        match self.model {
            Model::Regulator { .. } => Family::Regulator,
            Model::Timer { .. } => Family::Timer,
            Model::Comparator { .. } => Family::Comparator,
            Model::Bridge { .. } => Family::Bridge,
            Model::Relay { .. } => Family::Relay,
            Model::Transformer { .. } => Family::Transformer,
            Model::Jfet { .. } => Family::Jfet,
            Model::Darlington { .. } => Family::Darlington,
            Model::Scr { .. } => Family::Scr,
            Model::Triac { .. } => Family::Triac,
            Model::Diac { .. } => Family::Diac,
            Model::Opto { .. } => Family::Opto,
            Model::Lamp { .. } => Family::Lamp,
            Model::Fuse { .. } => Family::Fuse,
            Model::Microphone { .. } => Family::Microphone,
            Model::Cell { .. } => Family::Cell,
            Model::Motion { .. } => Family::Module,
            Model::Motor { .. } => Family::Motor,
            Model::Driver { .. } => Family::Driver,
            Model::Servo { .. } => Family::Servo,
            Model::RelayBoard { .. } => Family::RelayBoard,
            Model::FetBoard { .. } => Family::FetBoard,
            Model::Sinks { .. } => Family::Sinks,
            Model::Stepper { .. } => Family::Stepper,
            Model::Brushless { .. } => Family::Brushless,
            Model::Esc { .. } => Family::Esc,
            Model::Radio { .. } => Family::Radio,
        }
    }

    pub fn pins(&self) -> &'static [PinDef] {
        match self.model {
            Model::Regulator { enable: true, .. } => &PINS_REG_EN,
            Model::Regulator { adjustable: true, .. } => &PINS_REG_ADJ,
            Model::Regulator { .. } => &PINS_REG,
            Model::Timer { .. } => &PINS_TIMER,
            Model::Comparator { .. } => &PINS_COMPARE,
            Model::Bridge { .. } => &PINS_BRIDGE,
            Model::Relay { .. } => &PINS_RELAY,
            Model::Transformer { tapped: true, .. } => &PINS_TRAFO_TAP,
            Model::Transformer { .. } => &PINS_TRAFO,
            Model::Jfet { n_channel: true, .. } => &PINS_NJFET,
            Model::Jfet { .. } => &PINS_PJFET,
            Model::Darlington { npn: true, .. } => &PINS_NPAIR,
            Model::Darlington { .. } => &PINS_PPAIR,
            Model::Scr { .. } => &PINS_SCR,
            Model::Triac { .. } => &PINS_TRIAC,
            Model::Diac { .. } | Model::Lamp { .. } | Model::Fuse { .. } => &PINS_TWO,
            Model::Microphone { .. } | Model::Cell { .. } => &PINS_MOTOR,
            Model::Opto { .. } => &PINS_OPTO,
            Model::Motion { small: true } => &PINS_MOTION_SMALL,
            Model::Motion { .. } => &PINS_MOTION,
            Model::Motor { .. } => &PINS_MOTOR,
            Model::Driver { chip: Bridges::L298N } => &PINS_L298N,
            Model::Driver { chip: Bridges::L293D } => &PINS_L293D,
            Model::Driver { chip: Bridges::Tb6612 } => &PINS_TB6612,
            Model::Driver { chip: Bridges::Drv8833 } => &PINS_DRV8833,
            Model::Driver { chip: Bridges::Mx1508 } => &PINS_MX1508,
            Model::Servo { .. } => &PINS_SERVO,
            Model::RelayBoard { low: false } => &PINS_RELAY_HIGH,
            Model::RelayBoard { low: true } => &PINS_RELAY_LOW,
            Model::FetBoard { fet: Fets::Irf520 } => &PINS_FET_IRF,
            Model::FetBoard { fet: Fets::D4184 } => &PINS_FET_D4184,
            Model::Sinks { board: false } => &PINS_SINKS,
            Model::Sinks { board: true } => &PINS_SINK_BOARD,
            Model::Stepper { .. } => &PINS_STEPPER,
            Model::Brushless { .. } => &PINS_BRUSHLESS,
            Model::Esc { .. } => &PINS_ESC,
            Model::Radio { chip: Radios::Ra02 } => &PINS_RA02,
            Model::Radio { .. } => &PINS_NRF,
        }
    }

    /// What it is called, as the head of its panel.
    pub fn title(&self) -> &'static str {
        match self.model {
            Model::Regulator { adjustable: true, .. } => "Adjustable regulator",
            Model::Regulator { negative: true, .. } => "Negative regulator",
            Model::Regulator { enable: true, .. } => "Regulator with enable",
            Model::Regulator { .. } => "Voltage regulator",
            Model::Timer { .. } => "555 timer",
            Model::Comparator { .. } => "Comparator",
            Model::Bridge { .. } => "Bridge rectifier",
            Model::Relay { .. } => "Relay",
            Model::Transformer { .. } => "Transformer",
            Model::Jfet { n_channel: true, .. } => "N-channel JFET",
            Model::Jfet { .. } => "P-channel JFET",
            Model::Darlington { npn: true, .. } => "NPN Darlington transistor",
            Model::Darlington { .. } => "PNP Darlington transistor",
            Model::Scr { .. } => "Thyristor (SCR)",
            Model::Triac { .. } => "TRIAC",
            Model::Diac { .. } => "DIAC",
            Model::Opto { .. } => "Optocoupler",
            Model::Lamp { .. } => "Lamp",
            Model::Fuse { .. } => "Fuse",
            Model::Microphone { .. } => "Electret microphone",
            Model::Cell { cells: 1, .. } => "Cell",
            Model::Cell { .. } => "Battery of cells",
            Model::Motion { .. } => "Motion sensor",
            Model::Motor { ratio, .. } if ratio > 1.0 => "Gear motor",
            Model::Motor { .. } => "DC motor",
            Model::Driver { .. } => "Motor driver",
            Model::Servo { endless: true, .. } => "Servo that turns without end",
            Model::Servo { .. } => "Servo",
            Model::RelayBoard { .. } => "Relay module",
            Model::FetBoard { .. } => "MOSFET module",
            Model::Sinks { board: false } => "Darlington array",
            Model::Sinks { board: true } => "Stepper driver board",
            Model::Stepper { .. } => "Stepper motor",
            Model::Brushless { .. } => "Brushless motor",
            Model::Esc { .. } => "Speed controller (ESC)",
            Model::Radio { chip: Radios::Ra02 } => "LoRa radio",
            Model::Radio { .. } => "2.4 GHz radio",
        }
    }

    /// What it does, in words for someone who has never used one.
    pub fn plain(&self) -> &'static str {
        match self.model {
            Model::Regulator { adjustable: true, .. } => "Makes a steady voltage that two resistors choose, out of a higher one that is not steady.",
            Model::Regulator { negative: true, .. } => "Makes a steady negative voltage out of a lower one that is not steady.",
            Model::Regulator { enable: true, .. } => "Makes a steady voltage out of a higher one, and has a leg that switches it on and off.",
            Model::Regulator { .. } => "Makes a steady voltage out of a higher one that is not steady. What it takes away becomes heat.",
            Model::Timer { .. } => "A chip that times with a resistor and a capacitor: it blinks, beeps, waits, or stretches a pulse.",
            Model::Comparator { .. } => "Says which of two voltages is the higher: its output is up when IN+ is above IN-, and down when it is below.",
            Model::Bridge { .. } => "Four diodes in one case: whichever way the alternating voltage goes in, it comes out the same way round.",
            Model::Relay { .. } => "A switch that a coil throws: a small current through the coil switches a large one that never touches it.",
            Model::Transformer { .. } => "Two coils on one core: an alternating voltage on the first appears on the second, lower or higher by the ratio of their turns.",
            Model::Jfet { .. } => "A transistor that is on by itself: a voltage on its gate pinches the current off. Nothing flows into the gate.",
            Model::Darlington { .. } => "Two transistors in one case, one feeding the other: a current a thousand times smaller than the load's switches it. It needs 1.3 V at its base, and never goes quite to nothing.",
            Model::Scr { .. } => "A diode with a trigger: it blocks until its gate is given a little current, then conducts until the current through it stops.",
            Model::Triac { .. } => "A switch for alternating current: a pulse at its gate turns it on, either way, until the current next passes through nothing.",
            Model::Diac { .. } => "Blocks either way until the voltage across it reaches its own, then conducts suddenly: it fires a TRIAC.",
            Model::Opto { .. } => "A light and something that sees it in one case: a signal crosses from one circuit to another with no wire between them.",
            Model::Lamp { .. } => "A filament that glows. Cold, it has a tenth of the resistance it has hot.",
            Model::Fuse { .. } => "A thin wire that melts when too much current passes, before something dearer does.",
            Model::Microphone { .. } => "Turns sound into a small voltage. A transistor inside it does that, and needs a resistor to the supply: the sound rides on the voltage at its plus leg.",
            Model::Cell { .. } => "Gives a voltage until what it holds is spent. Its voltage falls as it empties, and the more is drawn from it at once, the more of that voltage stays inside it.",
            Model::Motion { .. } => "Feels which way is down and how it is shaken and turned: an accelerometer and a gyroscope in one chip, the MPU-6050. A board reads it over two wires.",
            Model::Motor { ratio, .. } if ratio > 1.0 => "A motor with gears on its nose: they trade speed for push. More voltage turns it faster, the voltage the other way round turns it backwards, and held still it takes many times what it takes running.",
            Model::Motor { .. } => "Turns when current passes through it: faster with more voltage, and backwards with the voltage the other way round. Held still it takes many times what it takes running.",
            Model::Driver { .. } => "Stands between a board and two motors. A pin of a board only says which way and how fast; the four switches of each bridge pass the current, from a supply of the motors' own, either way round.",
            Model::Servo { endless: true, .. } => "A servo with its stops taken out: it turns for as long as it is told to. The width of a pulse, fifty times a second, says how fast and which way; 1500 µs stops it.",
            Model::Servo { .. } => "A motor, its gears, its driver and something that knows where its horn is, in one case. The width of a pulse, fifty times a second, says where the horn is to be: it goes there, and pushes back when it is moved away.",
            Model::RelayBoard { low: false } => "A relay with what it needs to be switched by a pin: a transistor for the current of its coil, a diode for the kick of the coil, and a light. A high level on S pulls it in. What it switches never touches the board that tells it to.",
            Model::RelayBoard { low: true } => "A relay with what it needs to be switched by a pin, and an optocoupler between the pin and the rest. A low level on IN pulls it in. What it switches never touches the board that tells it to.",
            Model::FetBoard { .. } => "A MOSFET between a load and ground, on a board with screws for the wires. A pin says on or off, or pulses for how much; the current of the load, from a supply of its own, goes through the MOSFET and never through the pin.",
            Model::Sinks { board: false } => "Seven transistor switches in one chip. A high level on an input joins its output to ground: lamps, relays and the coils of a stepper are switched so, each from the plus of its own supply.",
            Model::Sinks { board: true } => "Stands between four pins of a board and the four coils of a stepper: a pin says which coil, a switch of the chip passes its current to ground, and a light shows it.",
            Model::Stepper { .. } => "A motor that does not run but steps. Four coils pull its rotor from one place to the next as they are switched in turn, so a program that counts its steps knows where the shaft is without measuring it. Switched too fast, it cannot follow and stands still.",
            Model::Brushless { .. } => "A motor with no brushes to wear out. Its magnets turn and its three windings stand still, and a speed controller outside it switches the windings in turn, as fast as it turns. On a battery alone it does not turn at all. Its kV is how many turns a minute it makes for each volt.",
            Model::Esc { .. } => "Stands between a battery and a brushless motor and switches the three windings of the motor in turn. A board tells it how much with the pulse a servo takes: 1000 µs is stop and 2000 µs is everything. It gives that board 5 V, and it does nothing until it has seen the throttle at zero.",
            Model::Radio { chip: Radios::Ra02 } => "Sends and hears packets of a few bytes over kilometres, slowly: each symbol is a chirp that sweeps across its band, and a chirp is found far below the noise. A sketch reads and writes its registers over four wires.",
            Model::Radio { .. } => "Sends and hears packets of up to 32 bytes at 2.4 GHz, and answers each one it hears so that the sender knows. A sketch reads and writes its registers over four wires.",
        }
    }

    /// The letters its name on the board begins with.
    pub fn prefix(&self) -> &'static str {
        match self.family() {
            Family::Regulator | Family::Timer | Family::Comparator | Family::Opto | Family::Module => "U",
            Family::Bridge => "BR",
            Family::Relay => "K",
            Family::Transformer => "T",
            Family::Jfet | Family::Darlington | Family::Scr | Family::Triac => "Q",
            Family::Diac => "D",
            Family::Lamp => "LA",
            Family::Microphone => "MK",
            Family::Cell => "BT",
            Family::Fuse => "F",
            Family::Motor => "M",
            Family::Driver => "U",
            Family::Servo => "SV",
            Family::RelayBoard => "K",
            Family::FetBoard => "Q",
            Family::Sinks => "U",
            Family::Stepper => "M",
            Family::Brushless => "M",
            Family::Esc => "U",
            Family::Radio => "RF",
        }
    }

    /// What is written beside its symbol.
    pub fn value(&self) -> String {
        match self.model {
            Model::Transformer { primary, secondary, tapped: false, .. } => {
                format!("{} : {}", format_si(primary, "V"), format_si(secondary, "V"))
            }
            Model::Transformer { primary, secondary, .. } => {
                let half = format_si(0.5 * secondary, "V");
                format!("{} : {}-0-{}", format_si(primary, "V"), half.trim_end_matches(" V"), half)
            }
            Model::Lamp { volts, watts } => format!("{} {}", format_si(volts, "V"), format_si(watts, "W")),
            Model::Fuse { amps, slow } => format!("{} {}", if slow { "slow" } else { "fast" }, format_si(amps, "A")),
            // What it is stands on its board.
            Model::Motion { .. } => String::new(),
            _ => self.number.to_owned(),
        }
    }

    /// The outline of its symbol in its own coordinates: min x, min y, max x, max y.
    pub fn body(&self) -> [f32; 4] {
        match self.family() {
            Family::Regulator => [-2.0, -1.1, 2.0, 1.4],
            Family::Timer => [-3.0, -4.0, 3.0, 4.0],
            Family::Comparator => [-2.1, -1.9, 2.1, 1.9],
            Family::Bridge => [-2.0, -2.0, 2.0, 2.0],
            Family::Relay => [-2.3, -2.0, 2.3, 2.2],
            Family::Transformer => [-2.0, -2.6, 2.0, 2.6],
            Family::Jfet | Family::Darlington => [-1.2, -1.6, 1.7, 1.6],
            Family::Scr | Family::Triac => [-1.2, -1.0, 1.2, 1.6],
            Family::Diac => [-1.0, -0.9, 1.0, 0.9],
            Family::Opto => [-2.0, -1.8, 2.0, 1.8],
            Family::Lamp => [-1.0, -1.0, 1.0, 1.0],
            Family::Microphone => [-1.0, -1.0, 1.0, 1.0],
            Family::Cell => [-0.9, -1.2, 0.9, 1.2],
            Family::Fuse => [-1.2, -0.5, 1.2, 0.5],
            Family::Module => [-3.0, -3.0, 3.0, 3.0],
            Family::Motor => [-1.1, -1.1, 1.1, 1.1],
            Family::Driver => [-4.0, -4.0, 4.0, 4.0],
            Family::Servo => [-2.0, -1.6, 2.2, 1.6],
            Family::RelayBoard => [-3.0, -2.0, 3.0, 2.0],
            Family::FetBoard => [-3.0, -2.0, 3.0, 2.0],
            Family::Sinks if matches!(self.model, Model::Sinks { board: true }) => [-3.0, -3.0, 3.0, 3.0],
            Family::Sinks => [-3.0, -4.0, 3.0, 4.0],
            Family::Stepper => [-2.0, -2.7, 3.4, 2.7],
            Family::Brushless => [-2.0, -2.0, 2.0, 2.0],
            Family::Esc => [-3.0, -3.0, 3.0, 3.0],
            Family::Radio => [-3.0, -3.0, 3.0, 3.0],
        }
    }

    /// How it heats up, for a part that can get too hot.
    pub fn thermal(&self) -> Option<Thermal> {
        let pack = match self.pack {
            Pack::To220 => 55.0,
            Pack::To126 => 100.0,
            Pack::To92 => 200.0,
            Pack::Sot223 => 90.0,
            Pack::Sot23 | Pack::Mini => 250.0,
            Pack::Dip8 | Pack::Dip4 => 100.0,
            Pack::Round | Pack::Flat => 40.0,
            Pack::Square => 12.0,
            // A block of 9 V in still air, a round cell, a coin, and a holder with its
            // cells side by side: taken as usual for their sizes, for no sheet says it.
            Pack::Block9 => 18.0,
            Pack::RoundCell => 30.0,
            Pack::Coin => 100.0,
            Pack::Holder => 12.0,
            Pack::Block => 60.0,
            Pack::Core | Pack::Bulb | Pack::Capsule | Pack::Glass | Pack::Breakout | Pack::RadioBoard | Pack::RadioCan => 100.0,
            // Its amplifier has the board and a can to give its heat to.
            Pack::RadioAerial => 60.0,
            // A can of steel the size of a thumb gives off about a watt for every thirty
            // kelvins; the small one about half of that.
            Pack::Can | Pack::Gearbox => 30.0,
            Pack::MicroGear => 55.0,
            Pack::Dip16 => 60.0,
            Pack::Module => 18.0,
            // A case of plastic the size of a thumb, and one four times that.
            Pack::Micro => 45.0,
            Pack::Standard => 22.0,
            // A can of steel of 28 mm: it is some thirty kelvins warmer than the air with
            // two of its coils on for good, which is what its sheet allows it.
            Pack::StepCan => 45.0,
            // A bell of 28 mm in the wind of its own propeller: it stands the 12 A it is
            // sold for, and no more for long.
            Pack::Outrunner => 1.6,
            // A board the size of two stamps with a strip of aluminium on it, in the
            // same wind.
            Pack::Sleeve => 9.0,
        };
        let spec = |kelvin_per_watt: f64, rated_c: f64, fail_c: f64| {
            Some(Thermal {
                kelvin_per_watt,
                rated_c,
                fail_c,
            })
        };
        match self.model {
            // It shuts itself down before it burns: see `Shut` in `unitlive.rs`.
            Model::Regulator { .. } => spec(pack, 125.0, f64::INFINITY),
            Model::Timer { .. } | Model::Comparator { .. } | Model::Opto { .. } => spec(pack, 100.0, 170.0),
            Model::Bridge { .. } => spec(pack, 125.0, 190.0),
            Model::Relay { .. } => spec(pack, 85.0, 155.0),
            // The larger it is, the more it can give off: about 40 degrees of rise at its
            // full load, whatever its size.
            Model::Transformer { .. } => spec(40.0 / self.copper_watts().max(0.05), 100.0, 150.0),
            Model::Jfet { .. } => spec(350.0, 125.0, 175.0),
            Model::Darlington { .. } => spec(pack, 125.0, 175.0),
            Model::Scr { .. } | Model::Triac { .. } => spec(pack, 110.0, 175.0),
            Model::Diac { .. } => spec(300.0, 110.0, 175.0),
            // A lamp is meant to be hot, and a fuse to melt: each ends in its own way.
            Model::Lamp { .. } | Model::Fuse { .. } => None,
            // Its sheet lets it work up to 70 degrees.
            Model::Microphone { .. } => spec(pack, 70.0, 125.0),
            // A cell is sold to work up to 60 degrees. Past a hundred an alkaline cell
            // vents; a lithium-ion cell goes on by itself from some 130.
            Model::Cell { chem: Chem::LithiumIon, .. } => spec(pack, 60.0, 130.0),
            Model::Cell { .. } => spec(pack, 60.0, 100.0),
            Model::Motion { .. } => spec(120.0, 85.0, 150.0),
            // The lacquer of its winding gives way: a motor that is held still for long.
            Model::Motor { .. } => spec(pack, 80.0, 150.0),
            // It shuts itself down before it burns, as a regulator does.
            Model::Driver { chip } => spec(chip.spec().kelvin_per_watt, 125.0, f64::INFINITY),
            // Held against a stop or a hand it burns, as its motor does.
            Model::Servo { .. } => spec(pack, 75.0, 140.0),
            // The coil of its relay is what warms: a third of a watt, for as long as it is on.
            Model::RelayBoard { .. } => spec(60.0, 85.0, 155.0),
            // Its MOSFET, with nothing to cool it but the air.
            Model::FetBoard { fet } => spec(fet.spec().kelvin_per_watt, 125.0, 190.0),
            Model::Sinks { .. } => spec(70.0, 85.0, 160.0),
            // It is made to stand still with its coils on: it gets warm, and no more.
            Model::Stepper { .. } => spec(pack, 80.0, 140.0),
            // Its magnets lose their pull and the lacquer of its windings gives way.
            Model::Brushless { .. } => spec(pack, 100.0, 160.0),
            // It takes its power back before it burns.
            Model::Esc { .. } => spec(pack, 100.0, f64::INFINITY),
            // A third of a watt at the most: what ends a radio is its supply, not its heat.
            Model::Radio { .. } => spec(pack, 85.0, 150.0),
        }
    }

    /// How long it takes to come to the temperature its heat brings it to, in seconds of
    /// watching. A chip is there within a second, which is what makes a mistake show while
    /// one still looks. A motor is a lump of iron and copper: the rush of every start is
    /// many times what it takes running, and lasts a few hundredths of a second, which
    /// warms it by nothing. Held still it is hot within a few seconds.
    pub fn warms_in(&self) -> f32 {
        match self.model {
            Model::Motor { .. } | Model::Servo { .. } | Model::Stepper { .. } | Model::Brushless { .. } | Model::Esc { .. } => 5.0,
            _ => 0.9,
        }
    }

    /// A brushless motor as it is reckoned with, from the figures it is sold with.
    pub fn brushless(&self) -> BrushlessSpec {
        let (kv, ohms, idle, pairs) = match self.model {
            Model::Brushless { kv, ohms, idle, pairs, .. } => (kv, ohms, idle, pairs),
            _ => (1000.0, 0.09, 0.5, 7.0),
        };
        BrushlessSpec {
            constant: 60.0 / (std::f64::consts::TAU * kv),
            ohms,
            rises: BRUSHLESS_RISES * 1000.0 / kv,
            free: 10.0 - idle * ohms,
            idle,
            // A bell of 25 g whose magnets are 12 mm from its middle.
            inertia: 3.6e-6,
            pairs,
        }
    }

    /// The propeller a brushless motor is sold for: the larger, the fewer turns a
    /// minute it makes for each volt.
    pub fn usual_propeller(&self) -> usize {
        match self.model {
            Model::Brushless { kv, .. } if kv >= 1800.0 => 1,
            Model::Brushless { kv, .. } if kv >= 1200.0 => 2,
            _ => 3,
        }
    }

    /// Which of [`PROPELLERS`] is on a brushless motor, from what is set on the part: the
    /// one it is sold for where nothing is set.
    pub fn propeller(&self, set: &[f64]) -> usize {
        match set.get(BRUSHLESS_SET_PROPELLER) {
            Some(index) if index.is_finite() && *index >= 0.0 => (index.round() as usize).min(PROPELLERS.len() - 1),
            _ => self.usual_propeller(),
        }
    }

    /// A speed controller in figures.
    pub fn esc(&self) -> EscSpec {
        let (amps, cells, bec) = match self.model {
            Model::Esc { amps, cells, bec } => (amps, cells, bec),
            _ => (30.0, 3.0, 2.0),
        };
        EscSpec {
            // Two MOSFETs of a few thousandths of an ohm, and wire: the more it is made
            // for, the less.
            ohms: 0.3 / amps,
            least: 6.0,
            most: cells * CELL_FULL,
            ends: 1.3 * cells * CELL_FULL,
            bec_volts: 5.0,
            bec_amps: bec,
            bec_headroom: 1.0,
            own: 0.025,
            kelvin_per_watt: 9.0,
        }
    }

    /// The devices of it whose heat is not its own: what the air is to the propeller of
    /// a brushless motor is to the solver a resistor, and what that resistor takes is the
    /// work the propeller does.
    pub fn unheated(&self) -> &'static [usize] {
        match self.model {
            Model::Brushless { .. } => &[BRUSHLESS_AIR],
            _ => &[],
        }
    }

    /// The heat of it that none of its devices has, W, from what it shows of itself:
    /// what the bearings of a brushless motor take is a current to the solver, which is
    /// no heat there, and it is heat in the motor.
    pub fn heat_beside(&self, shown: &[f32; 8]) -> f64 {
        match self.model {
            Model::Brushless { .. } if shown[BRUSHLESS_SPEED] != 0.0 || shown[BRUSHLESS_NOW] != 0.0 => BRUSHLESS_RUBS * self.brushless().idle * f64::from(shown[BRUSHLESS_VOLTS]),
            _ => 0.0,
        }
    }

    /// A stepper as it is reckoned with beside the solver, from the figures it is sold
    /// with. What its sheet does not give is chosen so that it does what the sheet says:
    /// `docs/RESEARCH.md`, 11.4, has how.
    pub fn stepper(&self) -> StepperSpec {
        let (volts, ohms, steps, ratio, torque) = match self.model {
            Model::Stepper { volts, ohms, steps, ratio, torque } => (volts, ohms, steps, ratio, torque),
            _ => (5.0, 50.0, 32.0, 63.683_95, 0.060),
        };
        // How much of the torque of the motor inside its gears pass on.
        let passes = 0.6;
        // Two coils at a right angle pull together as the square root of two of one.
        let constant = torque / (passes * ratio * std::f64::consts::SQRT_2 * volts / ohms);
        StepperSpec {
            ohms,
            // A coil comes up to its current in about a thousandth of a second.
            henries: 0.9e-3 * ohms,
            pairs: 0.25 * steps,
            constant,
            inertia: 1.7e-8,
            // What its own coils do to it as it turns: they generate, and what they
            // generate drives a current through their own resistance that holds it back.
            drag: constant * constant / ohms,
            rub: 1.6e-4,
            ratio,
            passes,
            holds: torque,
        }
    }

    /// A motor as the solver has it, from the figures it is sold with. The motor inside
    /// a servo is one too, with the horn as its shaft: sixty degrees in so many seconds
    /// are ten turns a minute in as many.
    pub fn motor(&self) -> MotorSpec {
        let (volts, rpm, idle, stall, torque, ratio) = match self.model {
            Model::Motor { volts, rpm, idle, stall, torque, ratio } => (volts, rpm, idle, stall, torque, ratio),
            Model::Servo { volts, sixty, idle, stall, torque, .. } => (volts, 10.0 / sixty, idle, stall, torque, 1.0),
            _ => {
                return MotorSpec {
                    ohms: 1.0,
                    henries: 1e-3,
                    free: 1.0,
                    constant: 1e-3,
                    farads: 1e-2,
                    drag_ohms: 10.0,
                    rub: 0.01,
                    most: 1.0,
                    passes: 1.0,
                    held_ohms: 0.01,
                }
            }
        };
        // Held still, only its winding is in the way of the current.
        let ohms = volts / stall;
        // With nothing on its shaft it generates all of its voltage but what its idle
        // current loses in the winding, at the speed the motor inside then has.
        let free = volts - idle * ohms;
        let constant = free / (rpm * ratio * std::f64::consts::TAU / 60.0);
        // What it takes with nothing on its shaft is friction: most of it the brushes
        // and the bearings, which rub as hard at any speed, and the rest what grows
        // with the speed.
        let rub = 0.6 * idle;
        let drag_ohms = free / (0.4 * idle);
        // From a standstill it is at two thirds of its speed within about two hundredths
        // of a second, three with gears to turn: that is its inertia. The small motor of
        // a servo, which is made to start and stop, is there in a third of that.
        let reaches = match self.model {
            Model::Servo { .. } => 0.007,
            _ if ratio > 1.0 => 0.03,
            _ => 0.02,
        };
        MotorSpec {
            ohms,
            // A winding takes about four ten-thousandths of a second to let a current in.
            henries: 4e-4 * ohms,
            free,
            constant,
            farads: reaches / ohms,
            drag_ohms,
            rub,
            most: stall - rub,
            passes: (torque / (constant * (stall - rub) * ratio)).min(1.0),
            held_ohms: 1e-3 * ohms,
        }
    }

    /// What a transformer is to the solver: turns of its first winding for each turn of
    /// its second, the ohms of the first and of the second winding, and the henries that
    /// take its magnetising current.
    pub fn windings(&self) -> (f64, f64, f64, f64) {
        let Model::Transformer { primary, secondary, amps, .. } = self.model else {
            return (1.0, 0.0, 0.0, 1.0);
        };
        let va = secondary * amps;
        // How far its voltage falls from no load to full load: a small one a fifth, a
        // large one a fourteenth.
        let sag = if va <= 5.0 {
            0.20
        } else if va <= 15.0 {
            0.15
        } else if va <= 40.0 {
            0.10
        } else {
            0.07
        };
        let open = secondary * (1.0 + sag);
        let ratio = primary / open;
        // The fall is the current through the wire of both windings, half of it in each.
        let second_ohms = 0.5 * sag * secondary / amps;
        let first_ohms = second_ohms * ratio * ratio;
        // What magnetises the core is about a third of the full current of the first winding.
        let magnetising = 0.3 * va / primary;
        let henries = primary / magnetising / (std::f64::consts::TAU * 60.0);
        (ratio, first_ohms, second_ohms, henries)
    }

    /// The heat in the wire of a transformer at its full load, W.
    fn copper_watts(&self) -> f64 {
        let Model::Transformer { amps, .. } = self.model else {
            return 1.0;
        };
        let (_, _, second_ohms, _) = self.windings();
        // As much again in the first winding.
        2.0 * amps * amps * second_ohms
    }

    /// The resistance of a lamp's filament hot and cold, Ω.
    pub fn filament(&self) -> (f64, f64) {
        let Model::Lamp { volts, watts } = self.model else {
            return (1.0, 1.0);
        };
        let hot = volts * volts / watts;
        (hot, hot / 12.0)
    }

    /// What a cell or a battery gives with nothing drawn from it when so much of what it
    /// holds is left, V.
    pub fn cell_emf(&self, left: f64) -> f64 {
        let Model::Cell { chem, cells, .. } = self.model else {
            return 0.0;
        };
        f64::from(cells) * chem.cell_volts(left)
    }

    /// What is inside it then, Ω. It grows as the cell empties, with the square of what
    /// has been taken: for every ampere, so many volts never leave the cell.
    pub fn cell_ohms(&self, left: f64) -> f64 {
        let Model::Cell { chem, ohms, .. } = self.model else {
            return 0.0;
        };
        let taken = 1.0 - left.clamp(0.0, 1.0);
        ohms * (1.0 + chem.grows() * taken * taken)
    }

    /// What is inside it when it is so warm, Ω: more in the cold, as its kind has it.
    pub fn cell_ohms_at(&self, left: f64, celsius: f64) -> f64 {
        let Model::Cell { chem, .. } = self.model else {
            return 0.0;
        };
        self.cell_ohms(left) / quickens(chem.with_the_cold().1, celsius)
    }

    /// How fast what is deep in it comes to where it is drawn from when it is so warm,
    /// an hour. `None` for a cell that holds nothing back.
    pub fn cell_comes_up(&self, celsius: f64) -> Option<f64> {
        let Model::Cell { chem, .. } = self.model else {
            return None;
        };
        chem.comes_up().map(|rate| rate * quickens(chem.with_the_cold().0, celsius))
    }

    /// What it loses by itself when it is so warm, as a share of what it holds an hour:
    /// a straight line through the logarithms of the two nearest figures of its kind,
    /// and on beyond them.
    pub fn cell_shelf(&self, celsius: f64) -> f64 {
        let Model::Cell { chem, .. } = self.model else {
            return 0.0;
        };
        let [cold, room, warm] = chem.on_the_shelf();
        if cold <= 0.0 || room <= 0.0 || warm <= 0.0 {
            return 0.0;
        }
        let yearly = if celsius < 20.0 { cold * (room / cold).powf(celsius / 20.0) } else { room * (warm / room).powf((celsius - 20.0) / 20.0) };
        yearly / (365.25 * 24.0)
    }

    /// How across and how tall a round cell is, mm.
    pub fn cell_size(&self) -> (f32, f32) {
        match self.number {
            "LR03" => (10.5, 44.5),
            "INR18650-25R" | "2xINR18650-25R" => (18.3, 65.0),
            _ => (14.5, 50.5),
        }
    }

    /// What the diaphragm of a microphone gives the gate of its transistor for a sound
    /// of so many decibels, as the peak of a sine, V. Below one decibel it is silent.
    ///
    /// The sensitivity of its sheet is what stands across its load. The transistor makes
    /// current of what its gate is given, and the load, beside what the transistor itself
    /// lets through, makes voltage of that current: so the sheet's figure is divided by
    /// the two.
    pub fn mic_gate_volts(&self, decibels: f64) -> f64 {
        let Model::Microphone { sensitivity, load, amps } = self.model else {
            return 0.0;
        };
        if decibels.is_nan() || decibels < 1.0 {
            return 0.0;
        }
        let per_volt = 2.0 * amps / MIC_PINCH;
        let across = 1.0 / (1.0 / load + MIC_LAMBDA * amps);
        std::f64::consts::SQRT_2 * pascals(decibels.min(MIC_LOUDEST)) * sensitivity / (per_volt * across)
    }

    /// The resistance of a fuse's wire, Ω.
    pub fn fuse_ohms(&self) -> f64 {
        let Model::Fuse { amps, .. } = self.model else {
            return 0.1;
        };
        0.1 / amps.powf(1.5)
    }

    /// The pins that are joined inside it by something that conducts, group by group: the
    /// two sides of a transformer, a relay or an optocoupler have nothing between them.
    pub fn sides(&self) -> &'static [&'static [usize]] {
        match self.model {
            Model::Transformer { tapped: true, .. } => &[&[0, 1], &[2, 3, 4]],
            Model::Transformer { .. } | Model::Opto { .. } => &[&[0, 1], &[2, 3]],
            Model::Relay { .. } => &[&[0, 1], &[2, 3, 4]],
            Model::Regulator { enable: true, .. } => &[&[0, 1, 2, 3]],
            Model::Timer { .. } => &[&[0, 1, 2, 3, 4, 5, 6, 7]],
            Model::Comparator { .. } => &[&[0, 1, 2, 3, 4]],
            Model::Bridge { .. } => &[&[0, 1, 2, 3]],
            Model::Regulator { .. } | Model::Jfet { .. } | Model::Darlington { .. } | Model::Scr { .. } | Model::Triac { .. } => &[&[0, 1, 2]],
            Model::Diac { .. } | Model::Lamp { .. } | Model::Fuse { .. } | Model::Motor { .. } | Model::Microphone { .. } | Model::Cell { .. } => &[&[0, 1]],
            Model::Motion { small: true } => &[&[0, 1, 2, 3, 4, 5]],
            Model::Motion { .. } => &[&[0, 1, 2, 3, 4, 5, 6, 7]],
            Model::Driver { chip: Bridges::L298N | Bridges::L293D } => &[&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]],
            Model::Driver { chip: Bridges::Tb6612 } => &[&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]],
            Model::Driver { chip: Bridges::Drv8833 } => &[&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]],
            Model::Driver { chip: Bridges::Mx1508 } => &[&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]],
            Model::Servo { .. } => &[&[0, 1, 2]],
            // What switches it, and what it switches: the two never touch.
            Model::RelayBoard { .. } => &[&[0, 1, 2], &[3, 4, 5]],
            Model::FetBoard { .. } => &[&[0, 1, 2, 3, 4, 5]],
            Model::Sinks { board: false } => &[&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]],
            Model::Sinks { board: true } => &[&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]],
            Model::Stepper { .. } => &[&[0, 1, 2, 3, 4]],
            Model::Brushless { .. } => &[&[0, 1, 2]],
            Model::Esc { .. } | Model::Radio { .. } => &[&[0, 1, 2, 3, 4, 5, 6, 7]],
        }
    }

    /// The pin that is its ground, if it has one: what its voltages are reckoned from
    /// when nothing else says.
    pub fn ground(&self) -> Option<usize> {
        match self.model {
            Model::Regulator { adjustable: false, .. } => Some(REG_REF),
            Model::Timer { .. } => Some(TIMER_GND),
            Model::Motion { .. } => Some(MOTION_GND),
            Model::Driver { chip } => Some(chip.pins().ground),
            Model::Servo { .. } => Some(SERVO_GND),
            Model::RelayBoard { .. } => Some(RELAY_BOARD_GROUND),
            Model::FetBoard { .. } => Some(FET_SUPPLY_GROUND),
            Model::Sinks { board: false } => Some(SINKS_GROUND),
            Model::Sinks { board: true } => Some(SINK_BOARD_GROUND),
            Model::Esc { .. } => Some(ESC_MINUS),
            Model::Radio { .. } => Some(RADIO_GND),
            _ => None,
        }
    }

    /// Whether a pin of it that is joined to nothing is something to be told about.
    pub fn open_matters(&self) -> bool {
        !matches!(
            self.model,
            Model::Timer { .. }
                | Model::Relay { .. }
                | Model::Transformer { tapped: true, .. }
                | Model::Motion { .. }
                | Model::Driver { .. }
                | Model::RelayBoard { .. }
                | Model::FetBoard { .. }
                | Model::Sinks { .. }
                | Model::Esc { .. }
                | Model::Radio { .. }
        )
    }

    /// What its datasheet says, as lines for its panel: a name, a value, and what it means.
    pub fn facts(&self) -> Vec<(&'static str, String, &'static str)> {
        let v = |value: f64| format_si(value, "V");
        let a = |value: f64| format_si(value, "A");
        match self.model {
            Model::Regulator { volts, dropout, limit, own, most, negative, adjustable, enable } => {
                let sign = if negative { -1.0 } else { 1.0 };
                let mut facts = vec![
                    if adjustable {
                        ("Reference", v(sign * volts), "What it holds between OUT and ADJ. Two resistors multiply it: Vout = 1.25 V × (1 + R2 / R1).")
                    } else {
                        ("Output", v(sign * volts), "The voltage it holds at OUT.")
                    },
                    ("Headroom", v(dropout), "How far IN has to be beyond OUT. With less it falls out of regulation, and OUT follows IN down."),
                    ("Most current", a(limit), "It lets no more through: past it the output voltage falls."),
                    ("For itself", a(own), if adjustable { "What flows out of its ADJ leg." } else { "What it draws with nothing connected: it flows out of its GND leg." }),
                    ("Most input", v(sign * most), "A higher voltage at IN destroys it."),
                ];
                if enable {
                    facts.push(("Enable", "above 1.5 V".to_owned(), "EN above 1.5 V switches it on, below 0.4 V off. Left open it is off: tie it to IN if it is not used."));
                }
                facts
            }
            Model::Timer { cmos, least, most } => vec![
                ("Supply", format!("{} to {}", v(least), v(most)), "The voltage between VCC and GND it works with."),
                (
                    "Thresholds",
                    "1/3 and 2/3".to_owned(),
                    "TRIG below a third of the supply sets the output high; THRES above two thirds sets it low again.",
                ),
                (
                    "Output",
                    if cmos { "10 mA up, 100 mA down" } else { "200 mA" }.to_owned(),
                    if cmos { "It reaches both rails with a light load." } else { "High, it is about 1.4 V below the supply." },
                ),
                (
                    "For itself",
                    if cmos { "0.17 mA" } else { "3 mA at 5 V" }.to_owned(),
                    "What it draws with nothing on its output.",
                ),
            ],
            Model::Comparator { open, sink, seconds, least, most } => vec![
                ("Supply", format!("{} to {}", v(least), v(most)), "Between V+ and V-."),
                (
                    "Output",
                    if open { format!("open collector, {}", a(sink)) } else { format!("both ways, {}", a(sink)) },
                    if open { "It only pulls down. A resistor from OUT up to a supply makes the high level." } else { "It drives high and low by itself." },
                ),
                ("Answers in", format_si(seconds, "s"), "How long its output takes to follow its inputs."),
            ],
            Model::Bridge { amps, volts } => vec![
                ("Current", a(amps), "The most it rectifies, averaged."),
                ("Blocks", v(volts), "The most each diode stands the wrong way round."),
                ("Drops", "about 2 V".to_owned(), "Two of its diodes are in the path at any moment: what comes out is two diode drops less than what goes in."),
            ],
            Model::Relay { volts, ohms, amps } => vec![
                ("Coil", format!("{}, {}", v(volts), format_si(ohms, "Ω")), "The voltage the coil is made for, and the resistance of its wire."),
                ("Coil current", a(volts / ohms), "More than a pin of a chip can give: it is switched with a transistor."),
                ("Pulls in at", v(0.75 * volts), "From three quarters of its voltage the contact changes over."),
                ("Lets go at", v(0.15 * volts), "It holds on down to a few tenths of its voltage."),
                ("Contact", a(amps), "The most the contact switches."),
            ],
            Model::Transformer { primary, secondary, amps, tapped } => {
                let (ratio, first_ohms, second_ohms, _) = self.windings();
                vec![
                    ("First winding", v(primary), "What it is made to be connected to, as a meter reads it."),
                    (
                        "Second winding",
                        if tapped { format!("{} + {}", v(0.5 * secondary), v(0.5 * secondary)) } else { v(secondary) },
                        "With the full load on, as a meter reads it. The peaks are 1.41 times higher.",
                    ),
                    ("Full load", a(amps), "The most it is made to give."),
                    ("Without load", v(primary / ratio), "With nothing connected the second winding gives more: its wire drops nothing yet."),
                    ("Turns", format!("{ratio:.1} to 1"), "Turns of the first winding for each turn of the second."),
                    ("Wire", format!("{} and {}", format_si(first_ohms, "Ω"), format_si(second_ohms, "Ω")), "The resistance of the first and of the second winding."),
                ]
            }
            Model::Jfet { idss, pinch, n_channel } => vec![
                ("IDSS", a(idss), "The current through it with the gate joined to the source: the most it passes."),
                (
                    "Pinch-off",
                    v(if n_channel { -pinch } else { pinch }),
                    "The voltage from gate to source that shuts it. Between nothing and this, ID = IDSS × (1 - VGS / VP)².",
                ),
            ],
            Model::Darlington { gain, amps, volts, .. } => vec![
                ("Gain", format!("about {gain:.0}"), "The current it switches for each ampere into its base: the gains of its two transistors multiplied."),
                ("Current", a(amps), "The most its collector carries."),
                ("Stands", v(volts), "The most between collector and emitter while it is off."),
                ("Base", "1.3 V".to_owned(), "Two junctions in a row: it needs twice the 0.65 V of one transistor before it conducts."),
                ("Fully on", "about 0.9 V".to_owned(), "It cannot go lower: its first transistor needs that much to keep working. At 2 A that is nearly 2 W of heat."),
            ],
            Model::Scr { amps, volts, gate, hold } | Model::Triac { amps, volts, gate, hold } => vec![
                ("Current", a(amps), "The most it carries."),
                ("Blocks", v(volts), "The most it stands while it is off."),
                ("Fires at", a(gate), "The gate current that turns it on."),
                ("Holds down to", a(hold), "Below this current through it, it lets go and is off again."),
            ],
            Model::Diac { volts } => vec![
                ("Breaks over at", v(volts), "Either way. Below it, it passes nothing."),
                ("Then", v(volts - 8.0), "Once it conducts, the voltage across it falls back to about this."),
            ],
            Model::Opto { transfer } => vec![
                ("Transfer", format!("{:.0} %", 100.0 * transfer), "The current of its transistor for the current through its LED."),
                ("LED", "1.2 V".to_owned(), "An infrared LED: it needs a resistor, as every LED does."),
                ("Between the sides", "5000 V".to_owned(), "What the gap between the LED and the transistor stands."),
            ],
            Model::Lamp { volts, watts } => {
                let (hot, cold) = self.filament();
                vec![
                    ("Made for", format!("{}, {}", v(volts), format_si(watts, "W")), "The voltage at which it gives its light and lasts."),
                    ("Hot", format!("{}, {}", format_si(hot, "Ω"), a(volts / hot)), "Its resistance and its current while it glows."),
                    ("Cold", format!("{}, {}", format_si(cold, "Ω"), a(volts / cold)), "For the first moment after it is switched on: the rush that welds contacts and trips supplies."),
                ]
            }
            Model::Microphone { sensitivity, load, amps } => vec![
                (
                    "Sensitivity",
                    format!("{:.0} dB, {} for a pascal", 20.0 * sensitivity.log10(), v(sensitivity)),
                    "What stands on its plus leg for a pascal of sound at 1 kHz, as a meter reads it. A pascal is 94 dB, which is loud: speech at arm's length is a twentieth of it.",
                ),
                ("Supply", "3 V, at most 10 V".to_owned(), "Through a resistor to its plus leg, never without one: what the sound moves is the voltage across that resistor."),
                ("Takes", a(amps), "The current of the transistor inside it. Its sheet says 0.5 mA at most."),
                ("Load", format_si(load, "Ω"), "The resistor its sensitivity is given with. A larger one gives more signal and leaves less voltage on the capsule."),
                ("Hears", "20 Hz to 20 kHz".to_owned(), "From every side alike."),
            ],
            Model::Cell { chem, cells, amp_hours, ohms, most } => vec![
                (
                    "Made of",
                    if cells == 1 { chem.name().to_owned() } else { format!("{cells} cells, {}", chem.name()) },
                    if chem.charges() {
                        "It is charged again when it is empty: a current into it fills it."
                    } else {
                        "It is used once. A current into it does not fill it."
                    },
                ),
                (
                    "Voltage",
                    format!("{} full, {} empty", v(self.cell_emf(1.0)), v(self.cell_emf(0.0))),
                    "With nothing drawn from it. What is printed on it stands between the two, and a circuit has to work over the whole of it.",
                ),
                ("Holds", format_si(amp_hours, "Ah"), "What can be taken from it at a small current: so many amperes for an hour, or a tenth of that for ten hours."),
                (
                    "Inside",
                    format!("{} fresh, {} empty", format_si(ohms, "Ω"), format_si(self.cell_ohms(0.0), "Ω")),
                    "For every ampere that is drawn, so many volts stay inside it. It grows as the cell empties: an old cell still shows its voltage on a meter, and loses it under a load.",
                ),
                ("Gives", format!("{} at most", a(most)), "What it is made to give for long. More warms it, and wastes what it holds."),
                (
                    "Rested",
                    if chem.comes_up().is_some() { "comes back".to_owned() } else { "stays as it is".to_owned() },
                    if chem.comes_up().is_some() {
                        "What is drawn is taken at one place in it, and what is deeper has to come there first. Drawn on hard it gives less than it holds, and rested it comes back: a torch that has gone dim is brighter the next evening. In the cold all of that is slower, and at 0 °C it gives half of what it gives in a room."
                    } else {
                        "Its sheet shows next to nothing of what an alkaline cell does when it is drawn on hard: it gives nearly all it holds at any current it is made for."
                    },
                ),
                (
                    "On the shelf",
                    match chem.on_the_shelf()[1] {
                        yearly if yearly > 0.0 => format!("{:.1} % a year", 100.0 * yearly),
                        _ => "not counted".to_owned(),
                    },
                    match chem {
                        Chem::Alkaline => "What it loses by itself at 20 °C. A sixth of that at 0 °C, and more than twice that at 40 °C.",
                        Chem::LithiumCoin => "What it loses by itself at 21 °C, by its sheet.",
                        Chem::NickelHydride => "As its maker states for this kind: 70 % is left after ten years. An ordinary cell of nickel and metal hydride loses as much in months.",
                        Chem::LithiumIon => "Its sheet gives a figure only for 60 °C. Here it loses nothing that is not drawn.",
                    },
                ),
            ],
            Model::Fuse { amps, slow } => vec![
                ("Rated", a(amps), "It carries this for ever."),
                (
                    "Melts",
                    if slow { "slowly".to_owned() } else { "fast".to_owned() },
                    if slow { "It stands several times its current for a moment: the rush of a motor or a transformer." } else { "At twice its current it is gone within a second." },
                ),
                ("Wire", format_si(self.fuse_ohms(), "Ω"), "Its own resistance: it drops a little even when whole."),
            ],
            Model::Motion { .. } => vec![
                ("Supply", "3.3 V or 5 V".to_owned(), "At VCC. A regulator on the board makes the 3.3 V the chip runs on, and the chip takes 3.9 mA of it."),
                ("Address", "0x68 or 0x69".to_owned(), "What it answers to on the bus: 0x68 with AD0 low, as a resistor on the board holds it, and 0x69 with AD0 high. Two of them can share one bus."),
                ("Bus", "I2C, to 400 kHz".to_owned(), "SCL is the clock and SDA the data. Each has a resistor of 4.7 kΩ up to 3.3 V on the board."),
                ("Acceleration", "±2, 4, 8 or 16 g".to_owned(), "A sketch chooses the range. At ±2 g one g is 16 384 counts. Lying flat it reads one g on Z: that is gravity."),
                ("Turning", "±250 to ±2000 °/s".to_owned(), "At ±250 degrees a second, one degree a second is 131 counts."),
                ("Samples", "4 to 8000 a second".to_owned(), "1000 a second with its filter on, divided by one more than its register 0x19 holds."),
                ("Buffer", "1024 bytes".to_owned(), "It keeps its samples until they are read. When it is full the oldest are lost."),
                ("INT", "a pulse of 50 µs".to_owned(), "It goes high for a moment each time a sample is ready, when a sketch asks for that."),
                ("Clock", "within 1 %".to_owned(), "Its own, not the board's: two of them never sample at quite the same rate."),
            ],
            Model::Motor { volts, rpm, idle, stall, torque, ratio } => {
                let spec = self.motor();
                // As its makers say it: grams or kilograms at a centimetre from the shaft.
                let weight = torque / 9.806_65e-2;
                let pushes = if weight < 0.1 {
                    format!("{} ({:.0} g·cm)", format_si(torque, "N·m"), 1000.0 * weight)
                } else {
                    format!("{} ({weight:.1} kg·cm)", format_si(torque, "N·m"))
                };
                let mut facts = vec![
                    ("Made for", v(volts), "The voltage its figures are given at. It turns on less, more slowly, and wears out sooner on more."),
                    ("Free", format!("{rpm:.0} rpm, {}", a(idle)), "How fast its shaft turns on that voltage with nothing to turn, and what it takes for that: only its own friction."),
                    ("Held still", a(stall), "What it takes when its shaft cannot turn: its voltage over the resistance of its winding, with nothing else in the way. All of it becomes heat."),
                    ("Pushes with", pushes, "Its torque when it is held still, which is the most it has: a force at a distance from the shaft. At half its free speed it has half of this."),
                    ("Winding", format_si(spec.ohms, "Ω"), "The resistance of its wire: its voltage over what it takes held still. A meter reads a little more, through the brushes."),
                ];
                if ratio > 1.0 {
                    facts.push((
                        "Gears",
                        format!("1 : {ratio:.0}"),
                        "So many turns of the motor inside for one of the shaft that comes out: that much slower, and that much stronger, less what the gears lose.",
                    ));
                }
                facts
            }
            Model::Driver { chip } => {
                let spec = chip.spec();
                let mut facts = vec![
                    (
                        "Motors' supply",
                        format!("{} to {}", v(spec.least), v(spec.most)),
                        "The voltage the motors run on, which is not the voltage of the board: it has a pin of its own. More than its most destroys the chip.",
                    ),
                    (
                        "Each motor",
                        if spec.amps[0] == spec.amps[1] {
                            format!("{}, {} briefly", a(spec.amps[0]), a(spec.peak[0]))
                        } else {
                            format!("{} and {}", a(spec.amps[0]), a(spec.amps[1]))
                        },
                        "The most a bridge carries for long, and for a moment. A motor takes several times its running current at the start and when it is held: it is that current which has to fit.",
                    ),
                    if spec.bipolar {
                        (
                            "Keeps for itself",
                            format!("{:.1} V at {}", spec.keeps(0, 0.5 * spec.amps[0]), a(0.5 * spec.amps[0])),
                            "Its transistors are bipolar: the current passes two of them, and each has a junction and more in the way. The motor gets the supply less this, and the chip turns it into heat.",
                        )
                    } else if spec.up[0] == spec.up[1] {
                        (
                            "Keeps for itself",
                            format!("{} at {}", v(spec.keeps(0, 1.0)), a(1.0)),
                            "Its transistors are MOSFETs: all that is in the way is their resistance, the two the current passes together. The motor gets nearly all of the supply.",
                        )
                    } else {
                        (
                            "In the way",
                            format!("{} and {}", format_si(spec.up[0] + spec.down[0], "Ω"), format_si(spec.up[1] + spec.down[1], "Ω")),
                            "Its transistors are MOSFETs: all that is in the way of the current is their resistance, the two it passes together. Its two bridges are not alike: the first is the stronger one.",
                        )
                    },
                    match spec.high {
                        Level::Volts(volts) => (
                            "High above",
                            v(volts),
                            "What a pin of a board has to reach to be taken for high. A board of 3.3 V reaches it as well as one of 5 V.",
                        ),
                        Level::Share(share) => (
                            "High above",
                            format!("{share} of its supply"),
                            "Its high level goes by its own supply: the higher that is, the higher a pin has to reach. On 5 V a pin of 3.3 V may not reach it.",
                        ),
                    },
                    match spec.low {
                        Level::Volts(volts) => ("Low below", v(volts), "Between this and the high level an input is neither, and the chip keeps what it last understood."),
                        Level::Share(share) => (
                            "Low below",
                            format!("{share} of its supply"),
                            "Between this and the high level an input is neither, and the chip keeps what it last understood.",
                        ),
                    },
                ];
                facts.push(match spec.logic {
                    Logic::Board => (
                        "Logic",
                        "5 V, from its board".to_owned(),
                        "A regulator on the board makes 5 V of the motors' supply, and gives it out at the pin 5V: up to half an ampere, enough for a board. It needs 7 V or more for that. With less, feed 5 V into that pin instead.",
                    ),
                    Logic::Pin => (
                        "Logic",
                        format!("{} at its own pin", v(spec.wakes)),
                        "The least the chip's own logic works on, at a pin apart from that of the motors: usually the 5 V or the 3.3 V of the board that tells it what to do.",
                    ),
                    Logic::Motors => (
                        "Logic",
                        "the motors' supply".to_owned(),
                        "It has one supply for everything. The grounds of the board and of the driver still have to be joined.",
                    ),
                });
                facts.push(match spec.asks {
                    Asks::Halves => (
                        "Told by",
                        "EN, and an input each".to_owned(),
                        "Each end of a motor follows its own input: high to the supply, low to ground. One high and one low turns it, the other way round turns it back, both alike brake it. EN switches the bridge on: low, the motor runs out. Pulses for the speed go on EN.",
                    ),
                    Asks::Pulses => (
                        "Told by",
                        "IN1, IN2 and PWM".to_owned(),
                        "IN1 and IN2 say which way: one high and one low. PWM takes the pulses for the speed: while it is low the motor is braked. Both inputs high brake it, both low let it run out. STBY low puts the whole chip to sleep.",
                    ),
                    Asks::Pairs => (
                        "Told by",
                        "two inputs each".to_owned(),
                        "One high and the other low turns the motor, the other way round turns it back. Both high brake it; both low let it run out. Pulses for the speed go on the input that is high, with the other held low.",
                    ),
                });
                facts.push((
                    "Left alone",
                    if spec.pulls_up { "an input reads high".to_owned() } else { "an input reads low".to_owned() },
                    if spec.pulls_up {
                        "An input that nothing is joined to drifts up. Two inputs of a bridge that both read high brake its motor: join every input you use to a pin, and the ones you do not use to ground."
                    } else {
                        "A resistor inside holds an input down that nothing is joined to, so a bridge with nothing on its inputs is off."
                    },
                ));
                facts.push((
                    "Too hot",
                    "it switches off".to_owned(),
                    "Past 150 °C inside, it lets its motors go until it has cooled. A motor that stops and starts by itself every few seconds is a driver that is too small for it.",
                ));
                facts
            }
            Model::Servo { sixty, idle, stall, quiet, torque, band, most, endless, .. } => {
                let weight = torque / 9.806_65e-2;
                let mut facts = vec![
                    (
                        "Supply",
                        format!("4.8 to {}", v(most / 1.2)),
                        "Between V+ and GND. Its figures here are for the lower end; on more it is faster and stronger. Much more than this ends it.",
                    ),
                    if endless {
                        (
                            "Turns at",
                            format!("{:.0} rpm", 10.0 / sixty),
                            "As fast as it goes, with nothing on its horn, on the lower of its voltages. How far the pulse is from 1500 µs says how much of that it does.",
                        )
                    } else {
                        (
                            "Turns",
                            format!("60° in {}", format_si(sixty, "s")),
                            "With nothing on its horn, on the lower of its voltages. From one end to the other, 180 degrees, takes three times as long.",
                        )
                    },
                    (
                        "Pushes with",
                        format!("{} ({weight:.1} kg·cm)", format_si(torque, "N·m")),
                        "Its torque when it is held still, which is the most it has: so many kilograms hung a centimetre from the middle of its horn. At two centimetres it lifts half of that.",
                    ),
                    (
                        "Held still",
                        a(stall),
                        "What it takes when its horn cannot get where the pulse says: against a stop, against a hand, or under too much load. It takes this for as long as that lasts, and all of it becomes heat.",
                    ),
                    ("Moving", a(idle), "What it takes while it turns with nothing on its horn. The first moment of every move takes as much as being held."),
                    ("At rest", a(quiet), "What its electronics take while the horn is where it should be."),
                ];
                if endless {
                    facts.push((
                        "Pulse",
                        "1500 µs stops it".to_owned(),
                        "Fifty pulses a second. Longer than 1500 µs turns it one way, shorter the other, and about 700 µs either side is all its speed. Servo.write(90) stops it, 180 and 0 are full speed either way.",
                    ));
                    facts.push((
                        "Stands still within",
                        format_si(band, "s"),
                        "Around 1500 µs: it does not creep while the pulse is that near. Where exactly its middle is differs from one to the next: find it with a few tries.",
                    ));
                } else {
                    facts.push((
                        "Pulse",
                        format!("{:.0} to {:.0} µs", 1e6 * SERVO_LEAST, 1e6 * SERVO_MOST),
                        "Fifty pulses a second, and the width of each says where the horn is to be: the shortest is 0°, the longest 180°, about 10 µs for each degree. These are the two the Servo library sends for write(0) and write(180).",
                    ));
                    facts.push((
                        "Follows to within",
                        format!("{}, {:.1}°", format_si(band, "s"), servo_degrees(SERVO_LEAST + band)),
                        "A pulse that asks for less of a move than this is not answered: otherwise it would never come to rest.",
                    ));
                    facts.push((
                        "Stops",
                        format!("{:.0}° past each end", SERVO_BEYOND),
                        "Its gears can turn no further. A pulse that asks for more holds it against its stop, where it takes what it takes held still, hums, and gets hot.",
                    ));
                }
                facts
            }
            Model::RelayBoard { low } => vec![
                (
                    "Supply",
                    v(RELAY_BOARD_VOLTS),
                    "Between its plus and its minus. The coil needs three quarters of that to pull in: on 3.3 V it stays where it is.",
                ),
                (
                    "Coil",
                    format!("{}, {}", format_si(RELAY_BOARD_OHMS, "Ω"), a(RELAY_BOARD_VOLTS / RELAY_BOARD_OHMS)),
                    "What the board takes from its supply while the relay is pulled in, and a few milliamperes more for its light. More than a pin gives, which is what the transistor on the board is for.",
                ),
                if low {
                    (
                        "Switched on by",
                        "IN low".to_owned(),
                        "IN below about 1.5 V. Some 2 mA then flow from the supply through the optocoupler and its light into the pin that holds IN low. IN high, or joined to nothing, lets the relay go.",
                    )
                } else {
                    (
                        "Switched on by",
                        "S high".to_owned(),
                        "S above about 1 V. The transistor takes 4 mA from a pin of 5 V and 2.6 mA from one of 3.3 V, through the 1 kΩ on the board. S low, or joined to nothing, lets the relay go.",
                    )
                },
                ("Contact", "10 A, 250 V AC".to_owned(), "The most the contact switches. COM rests on NC, and is on NO while the relay is pulled in."),
                ("Changes over in", "8 ms".to_owned(), "And lets go in 4. It clicks each time: a relay switches a lamp on and off, it does not dim it."),
            ],
            Model::FetBoard { fet } => {
                let spec = fet.spec();
                let at = |gate: f64| match fet.ohms_at(gate) {
                    Some(ohms) => format!("{}, up to {}", format_si(ohms, "Ω"), a(fet.most_at(gate))),
                    None => "off".to_owned(),
                };
                vec![
                    (
                        "Load",
                        format!("up to {}, {}", v(spec.volts), a(spec.amps)),
                        "The most it stands across it while it is off, and the most it carries for long while it is fully on.",
                    ),
                    (
                        "Fully on",
                        format!("{} at {}", format_si(spec.on_ohms, "Ω"), v(spec.on_gate)),
                        "Its resistance with the gate voltage its sheet gives it for. With less at its gate it is more, and it turns more into heat.",
                    ),
                    ("From 5 V", at(5.0), "What a pin of a 5 V board makes of it: its resistance, and the current beyond which it is no switch any more and keeps the rest of the voltage for itself."),
                    ("From 3.3 V", at(3.3), "What a pin of an ESP32 makes of it: its resistance, and the most it then passes."),
                    (
                        "Opens from",
                        format!("about {}", v(spec.threshold)),
                        "Its threshold: below it nothing passes. It differs from one piece to the next by a volt either way.",
                    ),
                    (
                        "Switches",
                        "the load's minus".to_owned(),
                        "The load goes between the two screws on the right. The upper one is joined to the plus of the supply; the lower one is what the MOSFET joins to ground.",
                    ),
                    (
                        "No diode",
                        "add one for a coil".to_owned(),
                        "There is none on the board for the kick of a motor, a relay or a valve. Put a diode across such a load, its bar towards the plus.",
                    ),
                ]
            }
            Model::Sinks { board } => {
                let mut facts = vec![
                    ("Each output", "500 mA, 50 V".to_owned(), "The most one of its switches carries, and the most it stands while it is off."),
                    (
                        "Keeps",
                        "about 1 V".to_owned(),
                        "Two transistors, one driving the other, never come nearer to ground than that: 0.9 V at 100 mA and 1.2 V at 350 mA. What it switches gets its supply less this.",
                    ),
                    (
                        "Input",
                        "2.7 kΩ inside".to_owned(),
                        "A pin drives it with no resistor between them: 0.9 mA at 3.85 V. It is on from about 2.4 V, so 3.3 V and 5 V both do.",
                    ),
                    (
                        "Diodes",
                        if board { "to the supply".to_owned() } else { "to COM".to_owned() },
                        "From each output to one shared pin. With that pin on the supply of what is switched, the current of a coil that is switched off runs out through its diode.",
                    ),
                ];
                if board {
                    facts.push(("Supply", "5 to 12 V".to_owned(), "Of the motor, between + and -. It goes on to the red wire of the motor."));
                    facts.push(("Lights", "A to D".to_owned(), "One for each coil, on while its switch passes current: the order they go round in is the way the motor turns."));
                }
                facts
            }
            Model::Stepper { volts, ohms, steps, ratio, .. } => vec![
                (
                    "Coils",
                    format!("4 × {}, for {}", format_si(ohms, "Ω"), v(volts)),
                    "Four coils, each from the red wire to one of the others. A coil is on when its wire is switched to ground while the red one is on the plus.",
                ),
                (
                    "Each coil takes",
                    a(volts / ohms),
                    "With its whole voltage across it. On its board the switch keeps about a volt, and it takes a fifth less. Two coils are on at a time, as it is usually driven.",
                ),
                (
                    "Steps",
                    format!("{:.0} a turn of its shaft", steps * ratio),
                    "32 whole steps a turn of the motor inside, times its gears. It is sold as 2048: after 2048 steps the shaft is nearly two degrees past a whole turn.",
                ),
                ("Gears", format!("{ratio:.2} to 1"), "So many turns of the motor inside for one of the shaft that comes out. They are what makes so small a motor pull."),
                (
                    "Pulls with",
                    "34 mN·m or more".to_owned(),
                    "What its sheet promises at a slow pace, on its voltage: 350 grams hung a centimetre from the middle of its shaft. The faster it steps, the less.",
                ),
                (
                    "Starts at up to",
                    "about 19 rpm".to_owned(),
                    "From rest, with nothing on its shaft: some 650 whole steps a second. This figure is typical, and not from its sheet, which says only that it starts at 300 or more. Asked for more at once, it does not start at all.",
                ),
            ],
            Model::Brushless { kv, ohms, idle, amps, pairs } => {
                let spec = self.brushless();
                let propeller = &PROPELLERS[self.usual_propeller()];
                // On three cells with all the throttle, behind its controller and what
                // the battery has inside.
                let (generated, takes) = spec.settles(LIPO_3S.0, 0.01 + LIPO_3S.1, propeller);
                let turns = spec.turns(generated);
                vec![
                    (
                        "kV",
                        format!("{kv:.0} rpm for each volt"),
                        "How many turns a minute it makes with nothing on its shaft, for each volt it is given. It says nothing of how strong it is. A low kV is for a large propeller and a high one for a small.",
                    ),
                    (
                        "Each ampere",
                        format_si(spec.constant, "N·m"),
                        "Its torque for each ampere, which is its kV seen from the other side: 60 / (2π × kV). The more turns a minute for each volt, the less it pushes for each ampere.",
                    ),
                    (
                        "Wires",
                        "three, and no plus".to_owned(),
                        "Three windings joined in a star. Its controller sends the current through two of them at a time, and changes which two as the magnets pass. Any two of its wires changed over turn it the other way.",
                    ),
                    (
                        "Magnets",
                        format!("{:.0}, in {pairs:.0} pairs", 2.0 * pairs),
                        "So many pairs pass a winding in one turn, and the current in a winding goes to and fro once for each: its wires carry alternating current, so many times a turn.",
                    ),
                    (
                        "Winding",
                        format_si(ohms, "Ω"),
                        "Between two of its wires. That is so little that a battery across two of them is a short circuit.",
                    ),
                    ("Idle", format!("{} at 10 V", a(idle)), "What it takes with nothing on its shaft: what its bearings and its iron take."),
                    (
                        "Stands",
                        format!("{} for a minute", a(amps)),
                        "With more than that for long it gets too hot: its magnets lose their pull, and the lacquer of its windings gives way.",
                    ),
                    (
                        "On three cells",
                        format!("{:.0} g at {}", propeller.pushes(turns) / 9.806_65 * 1000.0, a(takes)),
                        match self.usual_propeller() {
                            1 => "What it lifts and what it takes with all the throttle on three lithium cells at 11.1 V, with a propeller of 6 × 4, which is what it is sold for. A propeller takes eight times the power at twice the speed.",
                            2 => "What it lifts and what it takes with all the throttle on three lithium cells at 11.1 V, with a propeller of 8 × 4.5, which is what it is sold for. A propeller takes eight times the power at twice the speed.",
                            _ => "What it lifts and what it takes with all the throttle on three lithium cells at 11.1 V, with a propeller of 10 × 4.5, which is what it is sold for. A propeller takes eight times the power at twice the speed.",
                        },
                    ),
                ]
            }
            Model::Esc { amps, cells, bec } => {
                let spec = self.esc();
                vec![
                    (
                        "Battery",
                        format!("2 to {cells:.0} lithium cells"),
                        "Between BAT+ and BAT-: 6 V to 12.6 V for three cells. More than it is made for ends it, and so does a battery the wrong way round, at once: it has no diode against that.",
                    ),
                    (
                        "Carries",
                        a(amps),
                        "For as long as it is asked to, in the wind of the propeller. Its switches turn the current squared times their resistance into heat.",
                    ),
                    ("Switches", format_si(spec.ohms, "Ω"), "What the current of the motor passes on its way: two MOSFETs, wire and plugs."),
                    (
                        "Signal",
                        "1000 to 2000 µs".to_owned(),
                        "The pulse of a servo, fifty times a second. 1000 µs is no throttle and 2000 µs all of it; the motor starts from 1060 µs. A pin of 3.3 V tells it as well as one of 5 V.",
                    ),
                    (
                        "Arms on",
                        "zero throttle".to_owned(),
                        "Once it is switched on it wants pulses of 1100 µs or less for half a second before it drives anything: a propeller that starts by itself cuts. A throttle that is up when it is switched on keeps it waiting.",
                    ),
                    (
                        "Counts cells",
                        "once, at the start".to_owned(),
                        "It takes the voltage it wakes up on for so many cells of 4.35 V at the most, and lets no cell fall below 3.15 V after that: it takes its power back as the battery sags.",
                    ),
                    (
                        "5 V out",
                        a(bec),
                        "Its regulator, the BEC, feeds the board that tells it what to do, through the red wire of its lead. It is a linear one: what it takes away from the voltage of the battery it turns into heat, 6 W for an ampere on three cells.",
                    ),
                    ("Without pulses", "it stops".to_owned(), "A second without a pulse and it lets the motor go, and wants to see the throttle at zero again."),
                    (
                        "No brake",
                        "the propeller runs out".to_owned(),
                        "With less throttle it gives less and lets the propeller slow down by itself. It does not hold it back.",
                    ),
                ]
            }
            Model::Radio { chip: Radios::Ra02 } => vec![
                (
                    "Supply",
                    "1.8 to 3.7 V".to_owned(),
                    "At 3V3. And no pin of it may be above its supply by more than 0.3 V: a board of 5 V needs something between that brings its levels down, or it is the wrong board for it.",
                ),
                ("Takes", "up to 120 mA".to_owned(), "87 mA sending at 17 dBm and 120 mA at 20 dBm, 11.5 mA listening, 1.6 mA standing by, and a fifth of a microampere asleep."),
                ("Band", "410 to 525 MHz".to_owned(), "It is sold for 433 MHz. Its frequency is three bytes, each step 61 Hz. Both ends have to be on the same one to within a quarter of the bandwidth."),
                (
                    "Spreading factor",
                    "6 to 12".to_owned(),
                    "Each step up makes a symbol last twice as long, and is read 2.5 dB further below the noise: 7.5 dB below it at 7, 20 dB below it at 12. Both ends have to use the same.",
                ),
                ("Bandwidth", "7.8 to 500 kHz".to_owned(), "125 kHz is the usual one. Half of it is half the noise, which is 3 dB, and half the speed."),
                ("Power", "2 to 20 dBm".to_owned(), "Through its boosted output, the only one this board wires to its antenna. 17 dBm is 50 mW."),
                (
                    "Reads down to",
                    "-124 to -137 dBm".to_owned(),
                    "At 125 kHz, from a spreading factor of 7 to one of 12: the noise in that band, 6 dB for what its own receiver adds, and what the spreading factor reaches below it.",
                ),
                (
                    "A packet",
                    "up to 255 bytes".to_owned(),
                    "Eight chirps of preamble, the sync word, a header that says how long it is and how it is coded, what it carries, and a check. How long it is in the air follows from all of that.",
                ),
                ("Bus", "SPI, to 10 MHz".to_owned(), "NSS low begins a message. The first byte is the address of a register, with its top bit set to write; what follows is read or written there."),
                ("DIO0", "high when something is up".to_owned(), "A packet has come, or one is out: a sketch chooses which it shows. A sketch can do without it and ask."),
                ("RST", "low for a moment".to_owned(), "Low, it forgets everything. With nothing on it the chip holds it high by itself."),
                ("Antenna", "a spring of a quarter wave".to_owned(), "17 cm of wire, wound up. It is not to send without one: what cannot leave comes back into its amplifier."),
            ],
            Model::Radio { chip } => {
                let spec = chip.spec();
                let strong = spec.boost.0 > 0.0;
                vec![
                    (
                        "Supply",
                        format!("{} to 3.6 V", if strong { "2.7" } else { "1.9" }),
                        "Between VCC and GND. The 5 V of an Arduino ends it. Its other pins stand 5 V, so a board of 5 V speaks to it as it is.",
                    ),
                    (
                        "Takes",
                        if strong { "115 mA sending".to_owned() } else { "11.3 mA sending".to_owned() },
                        if strong {
                            "115 mA while it sends at full power and 45 mA while it listens: more than the 3.3 V pin of a small board gives. It wants a regulator of its own and a capacitor right at its pins."
                        } else {
                            "11.3 mA while it sends at 0 dBm, 13.5 mA while it listens, 26 µA standing by and under a microampere powered down."
                        },
                    ),
                    ("Band", "2400 to 2525 MHz".to_owned(), "126 channels, a megahertz apart: channel 76 is 2476 MHz. Both ends have to be on the same one. Wi-Fi and Bluetooth are in the same band."),
                    (
                        "Speed",
                        "250 kbit/s, 1 or 2 Mbit/s".to_owned(),
                        if strong {
                            "The slower it sends, the weaker a signal it still reads: with its amplifier, -104 dBm at 250 kbit/s, -95 dBm at 1 Mbit/s and -92 dBm at 2 Mbit/s."
                        } else {
                            "The slower it sends, the weaker a signal it still reads: -94 dBm at 250 kbit/s, -85 dBm at 1 Mbit/s and -82 dBm at 2 Mbit/s."
                        },
                    ),
                    (
                        "Power",
                        if strong { "2 to 20 dBm".to_owned() } else { "-18 to 0 dBm".to_owned() },
                        if strong {
                            "The four steps of the chip, each 6 dB, with 20 dB added by its amplifier: 20 dBm is 100 mW."
                        } else {
                            "Four steps of 6 dB: -18, -12, -6 and 0 dBm, which is 1 mW."
                        },
                    ),
                    (
                        "A packet",
                        "1 to 32 bytes".to_owned(),
                        "A byte of preamble, an address of three to five bytes, nine bits that number it and say how long it is, what it carries, and one or two bytes of check.",
                    ),
                    (
                        "Answers",
                        "by itself".to_owned(),
                        "A packet that arrives whole is answered at once, 130 µs later. The sender waits for that as long as it is set to, sends again up to fifteen times, and then gives up and says so.",
                    ),
                    ("Listens for", "six addresses".to_owned(), "Six pipes, each with an address of its own. Four of them share all but one byte with the second."),
                    ("Bus", "SPI, to 10 MHz".to_owned(), "CSN low begins a message. The first byte is a command, and the status comes back with it. CE lets it send, or listen."),
                    ("IRQ", "low when something is up".to_owned(), "A packet has come, one is out and answered, or it has given one up. A sketch can do without it and ask."),
                ]
            }
        }
    }
}

// ---- What a unit is to the solver.

/// Where a leg of a device of the solver goes: to a pin of the part, or to a point inside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    Pin(usize),
    Inner(usize),
}

/// What [`build`] has made of a part: its devices, in an order its family fixes, and the
/// points inside it.
#[derive(Clone, Debug, Default)]
pub struct Built {
    pub devices: Vec<usize>,
    /// The solver's nodes of the points inside it.
    pub inner: Vec<usize>,
    /// For each pin of the part, the devices that end there: (device, which of its pins).
    pub attached: Vec<Vec<(usize, usize)>>,
}

struct Recipe<'a> {
    circuit: &'a mut Circuit,
    nodes: &'a [usize],
    built: Built,
}

impl Recipe<'_> {
    fn inner(&mut self) -> At {
        self.built.inner.push(self.circuit.node());
        At::Inner(self.built.inner.len() - 1)
    }

    fn add(&mut self, kind: DeviceKind, at: &[At]) -> usize {
        let nodes: Vec<usize> = at
            .iter()
            .map(|place| match place {
                At::Pin(pin) => self.nodes[*pin],
                At::Inner(inner) => self.built.inner[*inner],
            })
            .collect();
        let device = self.circuit.add(kind, &nodes);
        for (leg, place) in at.iter().enumerate() {
            if let At::Pin(pin) = place {
                self.built.attached[*pin].push((device, leg));
            }
        }
        self.built.devices.push(device);
        device
    }

    fn resistor(&mut self, ohms: f64, a: At, b: At) -> usize {
        self.add(DeviceKind::Resistor { ohms }, &[a, b])
    }

    /// A capacitance that is there for the solver: see `kislap_sim::Device::stray`.
    fn stray(&mut self, farads: f64, a: At, b: At) -> usize {
        let device = self.add(DeviceKind::Capacitor { farads }, &[a, b]);
        self.circuit.devices[device].stray = true;
        device
    }
}

/// What the air is to a propeller that stands still, Ω: nothing.
pub const BRUSHLESS_STILL: f64 = 1e9;
/// What stands behind each output of a speed controller as the solver has it, Ω: a
/// meter reads the average of the output through it, and nothing can be driven from it.
pub const ESC_OUT_OHMS: f64 = 1000.0;
/// What the switches of a speed controller that are all open still let through, Ω.
pub const ESC_OPEN: f64 = 1e8;
/// How many times the voltage it gives its motor the voltage of the battery is while a
/// speed controller gives nothing: the ratio of what stands for it in the solver, which
/// is then switched away from the motor in any case. And the least it gives when it
/// gives anything, as a share of the battery.
pub const ESC_AT_REST: f64 = 20.0;
pub const ESC_LEAST_SHARE: f64 = 0.05;

/// What a thyristor that is off still lets through, Ω.
pub const LATCH_OPEN: f64 = 1e8;
/// The resistance of a thyristor that is on, beside the drop of its junction, Ω.
pub const LATCH_SHUT: f64 = 0.01;
/// What an open contact of a relay still lets through, and what a closed one has, Ω.
pub const CONTACT_OPEN: f64 = 1e10;
pub const CONTACT_SHUT: f64 = 0.03;

/// The diodes of a bridge for so many amperes: the larger, the more junction.
fn bridge_diode(amps: f64, volts: f64) -> DiodeModel {
    DiodeModel {
        is: 7e-9 * amps,
        n: 1.8,
        rs: 0.04 / amps,
        bv: volts,
    }
}

/// The junction of a thyristor that is on: about a volt and a quarter at its current.
fn latch_diode(amps: f64, volts: f64) -> DiodeModel {
    DiodeModel {
        is: 1e-10 * amps,
        n: 2.0,
        rs: 0.3 / amps,
        bv: volts,
    }
}

/// The gate of a thyristor: a junction with some resistance before it.
fn gate_diode() -> DiodeModel {
    DiodeModel {
        is: 1e-12,
        n: 1.5,
        rs: 30.0,
        bv: 10.0,
    }
}

/// The regulator of the solver for a part number.
pub fn regulator_model(model: &Model) -> Option<RegModel> {
    let Model::Regulator { volts, dropout, limit, own, negative, enable, .. } = *model else {
        return None;
    };
    Some(RegModel {
        volts,
        dropout,
        limit,
        quiescent: own,
        negative,
        // One without the leg is always on.
        enable: if enable { 1.2 } else { f64::NEG_INFINITY },
        // From no load to all it gives, its output falls by about thirty millivolts,
        // whatever its size.
        ohms: 0.03 / limit,
        ..RegModel::fixed(volts)
    })
}

/// What the output of a 555 is to the solver at a supply voltage: volts behind ohms.
pub fn timer_output(cmos: bool, high: bool, supply: f64) -> (f64, f64) {
    match (cmos, high) {
        // A bipolar one loses two junctions on the way up.
        (false, true) => ((supply - 1.4).max(0.0), 10.0),
        (false, false) => (0.05, 8.0),
        (true, true) => (supply, 60.0),
        (true, false) => (0.0, 12.0),
    }
}

/// Puts a part into the circuit. `nodes` are the solver's nodes of its pins. A burnt part
/// is left out: its pins are joined to nothing. `room` is how warm it is, °C, where parts
/// drift as they warm.
pub fn build(def: &UnitDef, nodes: &[usize], burnt: bool, room: Option<f64>, circuit: &mut Circuit) -> Built {
    use At::Pin;
    let mut r = Recipe {
        circuit,
        nodes,
        built: Built {
            attached: vec![Vec::new(); nodes.len()],
            ..Built::default()
        },
    };
    if burnt || nodes.len() != def.pins().len() {
        return r.built;
    }
    match def.model {
        Model::Regulator { enable, .. } => {
            let mut model = regulator_model(&def.model).unwrap_or_else(|| RegModel::fixed(5.0));
            // Where parts drift as they warm, it holds what its sheet states for that warmth.
            if let Some(celsius) = room {
                model.volts = crate::heat::regulator(def.number, model.volts, celsius);
            }
            let switch = if enable { Pin(REG_EN) } else { Pin(REG_IN) };
            r.add(DeviceKind::Regulator(model), &[Pin(REG_IN), Pin(REG_OUT), Pin(REG_REF), switch]);
        }
        Model::Timer { cmos, .. } => {
            let (gnd, vcc, ctrl) = (Pin(TIMER_GND), Pin(TIMER_VCC), Pin(TIMER_CTRL));
            // The three equal resistors it is named after: 5 kΩ each in the bipolar one.
            let each = if cmos { 100_000.0 } else { 5000.0 };
            let third = r.inner();
            r.resistor(each, vcc, ctrl);
            r.resistor(each, ctrl, third);
            r.resistor(each, third, gnd);
            // What the rest of it draws.
            r.resistor(if cmos { 33_000.0 } else { 1800.0 }, vcc, gnd);
            // What its inputs take: next to nothing, and it keeps them from floating.
            r.resistor(20e6, Pin(TIMER_THRES), gnd);
            r.resistor(10e6, Pin(TIMER_TRIG), vcc);
            r.resistor(100_000.0, Pin(TIMER_RESET), vcc);
            // Its output stage, low to begin with, and the transistor on its discharge leg.
            let (volts, ohms) = timer_output(cmos, false, 0.0);
            r.add(
                DeviceKind::VoltageSource {
                    wave: Waveform::Dc(volts),
                    series_ohms: ohms,
                },
                &[Pin(TIMER_OUT), gnd],
            );
            r.add(
                DeviceKind::Switch {
                    closed: false,
                    on_ohms: 12.0,
                    off_ohms: 1e9,
                },
                &[Pin(TIMER_DISCH), gnd],
            );
        }
        Model::Comparator { open, sink, seconds, .. } => {
            let (plus, minus, out, up, down) = (Pin(0), Pin(1), Pin(2), Pin(3), Pin(4));
            let slew = 5.0 / seconds.max(1e-9);
            let amplifier = |limit: f64, drop: f64| OpAmpModel {
                gain: 2e5,
                gbw: 50.0 / seconds.max(1e-9),
                slew,
                rin: 1e9,
                rout: if open { 1000.0 } else { 40.0 },
                drop_high: drop,
                drop_low: 0.02,
                i_limit: limit,
                i_quiescent: 0.25e-3,
                offset: 0.0,
            };
            if open {
                // An amplifier, turned round, that feeds the base of a transistor whose
                // collector is the output: IN- above IN+ switches the transistor on. The
                // amplifier gives the base only so much that the collector sinks its
                // current and no more.
                let base = r.inner();
                r.add(DeviceKind::OpAmp(amplifier(sink / 200.0, 1.5)), &[minus, plus, base, up, down]);
                r.add(
                    DeviceKind::Bjt(BjtModel {
                        npn: true,
                        is: 1e-14,
                        bf: 200.0,
                        br: 2.0,
                        cbe: 5e-12,
                        cbc: 2e-12,
                    }),
                    &[out, base, down],
                );
            } else {
                r.add(DeviceKind::OpAmp(amplifier(sink, 0.03)), &[plus, minus, out, up, down]);
            }
        }
        Model::Bridge { amps, volts } => {
            let diode = DeviceKind::Diode(bridge_diode(amps, volts));
            // From each alternating leg up to plus, and from minus up to each of them.
            r.add(diode, &[Pin(0), Pin(2)]);
            r.add(diode, &[Pin(1), Pin(2)]);
            r.add(diode, &[Pin(3), Pin(0)]);
            r.add(diode, &[Pin(3), Pin(1)]);
        }
        Model::Relay { ohms, .. } => {
            // The coil comes up to its current in about two thousandths of a second.
            r.add(
                DeviceKind::Inductor {
                    henries: ohms * 2e-3,
                    series_ohms: ohms,
                },
                &[Pin(0), Pin(1)],
            );
            let contact = |closed: bool| DeviceKind::Switch {
                closed,
                on_ohms: CONTACT_SHUT,
                off_ohms: CONTACT_OPEN,
            };
            r.add(contact(false), &[Pin(RELAY_COM), Pin(RELAY_NO)]);
            r.add(contact(true), &[Pin(RELAY_COM), Pin(RELAY_NC)]);
        }
        Model::Transformer { tapped, .. } => {
            let (ratio, first_ohms, second_ohms, henries) = def.windings();
            let core = r.inner();
            r.resistor(first_ohms.max(1e-3), Pin(0), core);
            r.add(
                DeviceKind::Inductor {
                    henries,
                    series_ohms: 0.0,
                },
                &[core, Pin(1)],
            );
            if tapped {
                // Two halves, each with half the turns, joined at the middle leg.
                for (start, end) in [(Pin(2), Pin(4)), (Pin(4), Pin(3))] {
                    let turn = r.inner();
                    r.add(DeviceKind::Coupling { ratio: 2.0 * ratio }, &[core, Pin(1), turn, end]);
                    r.resistor((0.5 * second_ohms).max(1e-3), turn, start);
                }
            } else {
                let turn = r.inner();
                r.add(DeviceKind::Coupling { ratio }, &[core, Pin(1), turn, Pin(3)]);
                r.resistor(second_ohms.max(1e-3), turn, Pin(2));
            }
        }
        Model::Jfet { n_channel, idss, pinch } => {
            let pinch = pinch.max(0.05);
            // The same square law as a MOSFET that is on with nothing at its gate.
            r.add(
                DeviceKind::Mosfet(MosModel {
                    n_channel,
                    vth: -pinch,
                    kp: 2.0 * idss / (pinch * pinch),
                    lambda: 0.01,
                    cgs: 4e-12,
                    cgd: 1.5e-12,
                }),
                &[Pin(0), Pin(1), Pin(2)],
            );
            // And a gate that is a junction: forwards, it conducts.
            let junction = DeviceKind::Diode(DiodeModel {
                is: 1e-14,
                n: 1.0,
                rs: 50.0,
                bv: 40.0,
            });
            for channel in [Pin(2), Pin(0)] {
                if n_channel {
                    r.add(junction, &[Pin(1), channel]);
                } else {
                    r.add(junction, &[channel, Pin(1)]);
                }
            }
        }
        Model::Darlington { npn, gain, amps, .. } => {
            // The emitter of the first is the base of the second; their collectors are one.
            let each = gain.sqrt();
            let between = r.inner();
            let transistor = |is: f64, cbe: f64, cbc: f64| {
                DeviceKind::Bjt(BjtModel {
                    npn,
                    is,
                    bf: each,
                    br: if npn { 1.0 } else { 4.0 },
                    cbe,
                    cbc,
                })
            };
            r.add(transistor(2e-14, 25e-12, 6e-12), &[Pin(0), Pin(1), between]);
            r.add(transistor(2e-14 * (10.0 * amps).max(1.0), 200e-12, 60e-12), &[Pin(0), between, Pin(2)]);
            // The two resistors of a power Darlington: they let it switch off cleanly.
            if amps >= 2.0 {
                r.resistor(8000.0, Pin(1), between);
                r.resistor(120.0, between, Pin(2));
            }
        }
        Model::Scr { amps, volts, .. } => {
            let middle = r.inner();
            r.add(
                DeviceKind::Switch {
                    closed: false,
                    on_ohms: LATCH_SHUT,
                    off_ohms: LATCH_OPEN,
                },
                &[Pin(0), middle],
            );
            r.add(DeviceKind::Diode(latch_diode(amps, volts)), &[middle, Pin(1)]);
            r.add(DeviceKind::Diode(gate_diode()), &[Pin(2), Pin(1)]);
        }
        Model::Triac { amps, .. } => {
            let middle = r.inner();
            r.add(
                DeviceKind::Switch {
                    closed: false,
                    on_ohms: LATCH_SHUT,
                    off_ohms: LATCH_OPEN,
                },
                &[Pin(0), middle],
            );
            let junction = DeviceKind::Diode(latch_diode(amps, f64::INFINITY));
            r.add(junction, &[middle, Pin(1)]);
            r.add(junction, &[Pin(1), middle]);
            let gate = DeviceKind::Diode(DiodeModel {
                bv: f64::INFINITY,
                ..gate_diode()
            });
            r.add(gate, &[Pin(2), Pin(1)]);
            r.add(gate, &[Pin(1), Pin(2)]);
        }
        Model::Diac { volts } => {
            let (middle, between) = (r.inner(), r.inner());
            r.add(
                DeviceKind::Switch {
                    closed: false,
                    on_ohms: 1.0,
                    off_ohms: LATCH_OPEN,
                },
                &[Pin(0), middle],
            );
            // Once it conducts it holds about eight volts less than it broke over at:
            // two Zener diodes back to back.
            let holds = DeviceKind::Diode(DiodeModel::zener((volts - 8.7).max(1.0)));
            r.add(holds, &[between, middle]);
            r.add(holds, &[between, Pin(1)]);
        }
        Model::Opto { transfer } => {
            r.add(
                DeviceKind::Opto(OptoModel {
                    led: DiodeModel::led(1.2),
                    transfer,
                }),
                &[Pin(0), Pin(1), Pin(2), Pin(3)],
            );
        }
        Model::Lamp { .. } => {
            let (_, cold) = def.filament();
            r.resistor(cold, Pin(0), Pin(1));
        }
        Model::Fuse { .. } => {
            r.resistor(def.fuse_ohms(), Pin(0), Pin(1));
        }
        Model::Cell { .. } => {
            // Full, until what is set on it has been looked at (`unitlive.rs`).
            r.add(
                DeviceKind::VoltageSource {
                    wave: Waveform::Dc(def.cell_emf(1.0)),
                    series_ohms: def.cell_ohms(1.0),
                },
                &[Pin(CELL_PLUS), Pin(CELL_MINUS)],
            );
        }
        Model::Microphone { amps, .. } => {
            // The transistor inside it is on by itself, as a JFET is, and what the
            // diaphragm gives stands between its gate and its source: nothing, until
            // something is heard (`unitlive.rs`).
            let gate = r.inner();
            r.add(
                DeviceKind::VoltageSource {
                    wave: Waveform::Dc(0.0),
                    series_ohms: 0.0,
                },
                &[gate, Pin(MIC_MINUS)],
            );
            r.add(
                DeviceKind::Mosfet(MosModel {
                    n_channel: true,
                    vth: -MIC_PINCH,
                    kp: 2.0 * amps / (MIC_PINCH * MIC_PINCH),
                    lambda: MIC_LAMBDA,
                    cgs: 0.0,
                    cgd: 0.0,
                }),
                &[Pin(MIC_PLUS), gate, Pin(MIC_MINUS)],
            );
        }
        Model::Motion { small } => {
            let (vcc, gnd) = (Pin(MOTION_VCC), Pin(MOTION_GND));
            let (address, interrupt) = motion_pins(small);
            // The regulator of the board: 3.3 V from whatever VCC is given, with a quarter
            // of a volt of headroom. On 3.3 V it passes a little less, which the chip stands.
            let rail = r.inner();
            let regulator = RegModel {
                volts: 3.3,
                dropout: 0.25,
                limit: 0.15,
                quiescent: 60e-6,
                ohms: 0.5,
                enable: f64::NEG_INFINITY,
                ..RegModel::fixed(3.3)
            };
            r.add(DeviceKind::Regulator(regulator), &[vcc, rail, gnd, vcc]);
            // What the chip takes while it measures: 3.9 mA.
            r.resistor(846.0, rail, gnd);
            // The resistors that hold the two wires of the bus up, and the address pin down.
            r.resistor(4700.0, Pin(MOTION_SDA), rail);
            r.resistor(4700.0, Pin(MOTION_SCL), rail);
            r.resistor(4700.0, Pin(address), gnd);
            // Its interrupt pin: low until it has something to tell.
            r.add(
                DeviceKind::VoltageSource {
                    wave: Waveform::Dc(0.0),
                    series_ohms: 100.0,
                },
                &[Pin(interrupt), gnd],
            );
            if !small {
                // The two pins for a second sensor behind it: nothing drives them here.
                r.resistor(10e6, Pin(4), rail);
                r.resistor(10e6, Pin(5), rail);
            }
        }
        Model::Motor { .. } => {
            // Its winding, and behind it the shaft of the motor inside, as a capacitor:
            // what is across that is what the motor generates as it turns, and the charge
            // in it is its momentum. A current into it is a torque that speeds it up; a
            // resistor across it is friction that grows with the speed. The source beside
            // them takes what dry friction and the load on the shaft take, and the switch
            // is whatever keeps the shaft from turning: its own friction while it rests,
            // or a hand. `unitlive.rs` sets the last two.
            let spec = def.motor();
            let shaft = r.inner();
            // The wire of the winding and the iron it is wound on, side by side, are its
            // resistance: see `IRON`.
            r.add(
                DeviceKind::Inductor {
                    henries: spec.henries,
                    series_ohms: spec.ohms * IRON / (IRON - 1.0),
                },
                &[Pin(0), shaft],
            );
            r.add(DeviceKind::Capacitor { farads: spec.farads }, &[shaft, Pin(1)]);
            r.resistor(spec.drag_ohms, shaft, Pin(1));
            r.add(DeviceKind::CurrentSource { wave: Waveform::Dc(0.0) }, &[shaft, Pin(1)]);
            r.add(
                DeviceKind::Switch {
                    closed: true,
                    on_ohms: spec.held_ohms,
                    off_ohms: 1e9,
                },
                &[shaft, Pin(1)],
            );
            r.resistor(spec.ohms * IRON, Pin(0), shaft);
        }
        Model::Driver { chip } => {
            let spec = chip.spec();
            let at = chip.pins();
            let (motors, ground) = (Pin(at.motors), Pin(at.ground));
            // Where its logic gets its supply.
            let rail = match (spec.logic, at.logic) {
                (Logic::Pin | Logic::Board, Some(pin)) => Pin(pin),
                _ => motors,
            };
            // First the eight switches, in the order `unitlive.rs` throws them: for each
            // end of a motor the one to the supply, then the one to ground. All are open.
            let switch = |ohms: f64| DeviceKind::Switch {
                closed: false,
                on_ohms: ohms,
                off_ohms: DRIVER_OPEN,
            };
            let mut ends = Vec::new();
            for out in 0..4 {
                let (bridge, pin) = (out / 2, Pin(at.out[out]));
                // Behind a bipolar switch comes the junction of its transistor.
                let (above, below) = if spec.bipolar { (r.inner(), r.inner()) } else { (pin, pin) };
                r.add(switch(spec.up[bridge]), &[motors, above]);
                r.add(switch(spec.down[bridge]), &[below, ground]);
                ends.push((pin, above, below));
            }
            if spec.bipolar {
                for &(pin, above, below) in &ends {
                    r.add(DeviceKind::Diode(spec.junctions[0]), &[above, pin]);
                    r.add(DeviceKind::Diode(spec.junctions[1]), &[pin, below]);
                }
            }
            // The diodes that take the current of a winding when its switch opens: from
            // ground up to each end of a motor, and from there up to the supply.
            for &(pin, ..) in &ends {
                r.add(DeviceKind::Diode(spec.catch), &[ground, pin]);
                r.add(DeviceKind::Diode(spec.catch), &[pin, motors]);
            }
            // And what each end has to ground beside them: see `DRIVER_FARADS`.
            for &(pin, ..) in &ends {
                r.stray(DRIVER_FARADS, pin, ground);
            }
            // The regulator of the board, which makes the 5 V of the logic.
            if spec.logic == Logic::Board {
                let regulator = RegModel {
                    volts: 5.0,
                    dropout: 2.0,
                    limit: 0.5,
                    quiescent: 3e-3,
                    ohms: 0.06,
                    enable: f64::NEG_INFINITY,
                    ..RegModel::fixed(5.0)
                };
                r.add(DeviceKind::Regulator(regulator), &[motors, rail, ground, motors]);
            }
            // What it draws for itself.
            if spec.logic != Logic::Motors && spec.own[0] > 0.0 {
                r.resistor(spec.own_at[0] / spec.own[0], rail, ground);
            }
            r.resistor(spec.own_at[1] / spec.own[1], motors, ground);
            // What holds an input that nothing drives. What enables a bridge of the red
            // board has a jumper to its 5 V: a resistor here, so that a pin can still take
            // it down. What wakes one of the small boards is held up on the board.
            let hold = if spec.pulls_up { rail } else { ground };
            for bridge in at.ins {
                for (place, pin) in bridge.into_iter().enumerate() {
                    let Some(pin) = pin else { continue };
                    let jumper = chip == Bridges::L298N && place == 2;
                    r.resistor(if jumper { 10e3 } else { spec.pull }, Pin(pin), hold);
                }
            }
            if let Some(wake) = at.wake {
                match chip {
                    Bridges::Drv8833 => r.resistor(10e3, Pin(wake), motors),
                    _ => r.resistor(spec.pull, Pin(wake), ground),
                };
            }
        }
        Model::Servo { volts, quiet, .. } => {
            // The motor inside it first, device for device as a motor is built: `unitlive.rs`
            // looks after its friction and its stops as it does a motor's. Then the four
            // switches that drive it either way from the supply, the diodes for its
            // winding, and what each of its ends has to ground (`DRIVER_FARADS`).
            let spec = def.motor();
            let (plus, ground) = (Pin(SERVO_PLUS), Pin(SERVO_GND));
            let shaft = r.inner();
            let (first, second) = (r.inner(), r.inner());
            r.add(
                DeviceKind::Inductor {
                    henries: spec.henries,
                    series_ohms: spec.ohms * IRON / (IRON - 1.0),
                },
                &[first, shaft],
            );
            r.add(DeviceKind::Capacitor { farads: spec.farads }, &[shaft, second]);
            r.resistor(spec.drag_ohms, shaft, second);
            r.add(DeviceKind::CurrentSource { wave: Waveform::Dc(0.0) }, &[shaft, second]);
            r.add(
                DeviceKind::Switch {
                    closed: true,
                    on_ohms: spec.held_ohms,
                    off_ohms: 1e9,
                },
                &[shaft, second],
            );
            r.resistor(spec.ohms * IRON, first, shaft);
            // What its figures are given with is what its own transistors leave of the
            // supply: they are part of the resistance its motor is reckoned to have.
            let switch = DeviceKind::Switch {
                closed: false,
                on_ohms: 0.01,
                off_ohms: DRIVER_OPEN,
            };
            for end in [first, second] {
                r.add(switch, &[plus, end]);
                r.add(switch, &[end, ground]);
            }
            let catch = DiodeModel {
                is: 7e-9,
                n: 1.8,
                rs: 0.04,
                bv: 100.0,
            };
            for end in [first, second] {
                r.add(DeviceKind::Diode(catch), &[ground, end]);
                r.add(DeviceKind::Diode(catch), &[end, plus]);
                r.stray(DRIVER_FARADS, end, ground);
            }
            // What its electronics take at rest, and what its signal wire takes: next to
            // nothing, so that a pin of 3.3 V or of 5 V drives it alike.
            r.resistor(volts / quiet, plus, ground);
            r.resistor(100e3, Pin(SERVO_SIGNAL), ground);
        }
        Model::Brushless { .. } => {
            // At its wires it is three windings joined in a star, each half of what a
            // meter reads between two wires. Nothing flows in them on average: what its
            // controller does to them it does many hundred times a second, to and fro.
            // What the battery and the controller see of that on average is a motor with
            // brushes behind them, and that motor is here too, between two points inside:
            // its resistance, its shaft as a capacitor, what its iron and its bearings
            // take, and what the air is to its propeller. The netlist joins a controller
            // that is on all three wires to those points, and `unitlive.rs` keeps the
            // resistance and the air as they are at the speed it turns at.
            let spec = def.brushless();
            let (star, input, shaft) = (r.inner(), r.inner(), r.inner());
            for wire in 0..3 {
                r.resistor(0.5 * spec.ohms, Pin(wire), star);
            }
            r.resistor(spec.ohms, input, shaft);
            r.add(
                DeviceKind::Capacitor {
                    farads: spec.inertia / (spec.constant * spec.constant),
                },
                &[shaft, star],
            );
            r.resistor(spec.free / ((1.0 - BRUSHLESS_RUBS) * spec.idle), shaft, star);
            r.add(DeviceKind::CurrentSource { wave: Waveform::Dc(0.0) }, &[shaft, star]);
            r.resistor(BRUSHLESS_STILL, shaft, star);
        }
        Model::Esc { .. } => {
            let spec = def.esc();
            let (signal, bec, ground, plus, minus) = (Pin(ESC_SIGNAL), Pin(ESC_BEC), Pin(ESC_GND), Pin(ESC_PLUS), Pin(ESC_MINUS));
            // The ground of its lead and the minus of the battery are the same copper.
            r.resistor(0.01, ground, minus);
            // Its regulator, from the battery to the red wire of its lead.
            r.add(
                DeviceKind::Regulator(RegModel {
                    volts: spec.bec_volts,
                    dropout: spec.bec_headroom,
                    limit: spec.bec_amps,
                    quiescent: 4e-3,
                    ohms: 0.03 / spec.bec_amps,
                    enable: f64::NEG_INFINITY,
                    ..RegModel::fixed(spec.bec_volts)
                }),
                &[plus, bec, minus, plus],
            );
            // What its own chip takes of that, and what holds its signal wire down.
            r.resistor(spec.bec_volts / spec.own, bec, ground);
            r.resistor(47e3, signal, ground);
            // Its three outputs, as they are on average: all at the same voltage, half
            // of what it gives the motor. `unitlive.rs` sets them. What passes the power
            // of the battery on to a motor the netlist adds, when there is a motor.
            for out in ESC_OUT {
                r.add(
                    DeviceKind::VoltageSource {
                        wave: Waveform::Dc(0.0),
                        series_ohms: ESC_OUT_OHMS,
                    },
                    &[Pin(out), minus],
                );
            }
        }
        Model::Radio { chip } => {
            let (vcc, gnd) = (Pin(RADIO_VCC), Pin(RADIO_GND));
            // What it takes from its supply: next to nothing, until what looks after it
            // says what it is doing.
            r.resistor(RADIO_OFF_OHMS, vcc, gnd);
            // The pin with which it asks for attention.
            r.add(
                DeviceKind::VoltageSource {
                    wave: Waveform::Dc(0.0),
                    series_ohms: 100.0,
                },
                &[Pin(RADIO_IRQ), gnd],
            );
            // Its other pins only listen. The reset of the modem is held up by the chip
            // itself: it needs no wire to work.
            for pin in [RADIO_SELECT, RADIO_SCK, RADIO_MOSI, RADIO_MISO] {
                r.resistor(RADIO_PIN_OHMS, Pin(pin), gnd);
            }
            if chip == Radios::Ra02 {
                r.resistor(100_000.0, Pin(RADIO_WIRE), vcc);
            } else {
                r.resistor(RADIO_PIN_OHMS, Pin(RADIO_WIRE), gnd);
            }
        }
        Model::RelayBoard { low } => {
            let (signal, plus, ground) = (Pin(RELAY_BOARD_SIGNAL), Pin(RELAY_BOARD_PLUS), Pin(RELAY_BOARD_GROUND));
            // The relay first, device for device as a relay is built, so that what looks
            // after its armature finds it: its coil between the supply and the collector
            // of the transistor, and its two contacts.
            let collector = r.inner();
            r.add(
                DeviceKind::Inductor {
                    henries: RELAY_BOARD_OHMS * 2e-3,
                    series_ohms: RELAY_BOARD_OHMS,
                },
                &[plus, collector],
            );
            let contact = |closed: bool| DeviceKind::Switch {
                closed,
                on_ohms: CONTACT_SHUT,
                off_ohms: CONTACT_OPEN,
            };
            r.add(contact(false), &[Pin(RELAY_BOARD_COM), Pin(RELAY_BOARD_NO)]);
            r.add(contact(true), &[Pin(RELAY_BOARD_COM), Pin(RELAY_BOARD_NC)]);
            // The diode across the coil, its bar towards the plus: a 1N4007.
            r.add(DeviceKind::Diode(bridge_diode(1.0, 1000.0)), &[collector, plus]);
            // The transistor that switches the coil, an S8050: its base through 1 kΩ.
            let base = r.inner();
            r.add(
                DeviceKind::Bjt(BjtModel {
                    npn: true,
                    is: 4e-14,
                    bf: 200.0,
                    br: 4.0,
                    cbe: 40e-12,
                    cbc: 9e-12,
                }),
                &[collector, base, ground],
            );
            if low {
                // From the supply through the light of the optocoupler, a light one can
                // see and 1 kΩ to IN: a low IN draws current through all three. The
                // transistor of the optocoupler then feeds the base, which a resistor
                // otherwise holds down.
                let (first, second, fed) = (r.inner(), r.inner(), r.inner());
                r.add(
                    DeviceKind::Opto(OptoModel {
                        led: DiodeModel::led(1.2),
                        transfer: 1.0,
                    }),
                    &[plus, first, plus, fed],
                );
                r.add(DeviceKind::Diode(DiodeModel::led(1.9)), &[first, second]);
                r.resistor(1000.0, second, signal);
                r.resistor(1000.0, fed, base);
                r.resistor(10_000.0, base, ground);
                // An IN that nothing drives is where its resistor leaves it: at the supply.
                r.resistor(1e6, signal, plus);
            } else {
                r.resistor(1000.0, signal, base);
                // What an S that nothing drives is held down by: next to nothing, and it
                // keeps the base from floating.
                r.resistor(1e6, signal, ground);
                // Its light, across the coil through 1 kΩ: on while the relay is.
                let lamp = r.inner();
                r.resistor(1000.0, plus, lamp);
                r.add(DeviceKind::Diode(DiodeModel::led(1.9)), &[lamp, collector]);
            }
        }
        Model::FetBoard { fet } => {
            let spec = fet.spec();
            let (signal, ground, supply, supply_ground, plus, minus) = (Pin(FET_SIGNAL), Pin(FET_GROUND), Pin(FET_SUPPLY), Pin(FET_SUPPLY_GROUND), Pin(FET_PLUS), Pin(FET_MINUS));
            // The same copper: the two grounds, and the plus of the supply and of the load.
            r.resistor(0.01, ground, supply_ground);
            r.resistor(0.01, supply, plus);
            // The MOSFET, from the minus of the load to ground.
            r.add(
                DeviceKind::Mosfet(MosModel {
                    n_channel: true,
                    vth: spec.threshold,
                    kp: 1.0 / (spec.on_ohms * (spec.on_gate - spec.threshold)),
                    lambda: 0.02,
                    cgs: 1200e-12,
                    cgd: 150e-12,
                }),
                &[minus, signal, supply_ground],
            );
            // The diode it has inside, which also stands for what it does when more is
            // put across it than it stands: it gives way at that voltage.
            r.add(
                DeviceKind::Diode(DiodeModel {
                    is: 1e-11,
                    n: 1.1,
                    rs: 0.02,
                    bv: spec.volts,
                }),
                &[supply_ground, minus],
            );
            // What holds its gate down while nothing drives it, and its light.
            r.resistor(spec.pull, signal, ground);
            if spec.light {
                let lamp = r.inner();
                r.resistor(1000.0, signal, lamp);
                r.add(DeviceKind::Diode(DiodeModel::led(1.9)), &[lamp, ground]);
            }
        }
        Model::Sinks { board } => {
            let (ground, shared) = if board { (Pin(SINK_BOARD_GROUND), Pin(SINK_BOARD_PLUS)) } else { (Pin(SINKS_GROUND), Pin(SINKS_COM)) };
            // Each of its switches is two transistors, the first feeding the second. To
            // the solver it is a switch that `unitlive.rs` closes when its input is up,
            // with the junction behind it that makes the pair keep its volt (0.9 V at
            // 100 mA and 1.2 V at 350 mA, by its sheet), the diode from its output up to
            // the pin they all share, and what its input takes: 2.7 kΩ to the two
            // junctions of the pair, and the 7.2 kΩ and 3 kΩ beside them.
            let keeps = DiodeModel {
                is: 2e-14,
                n: 1.0,
                rs: 0.0,
                bv: f64::INFINITY,
            };
            let takes = DiodeModel {
                is: 1e-14,
                n: 2.0,
                rs: 0.0,
                bv: f64::INFINITY,
            };
            let catch = DiodeModel {
                is: 1e-10,
                n: 1.9,
                rs: 1.6,
                bv: 50.0,
            };
            for which in 0..if board { SINKS_ON_BOARD } else { SINKS } {
                let (input, output) = sink_pins(board, which);
                let (input, output) = (Pin(input), Pin(output));
                let (foot, first) = (r.inner(), r.inner());
                // The switch first: `sink_switch` says which of the devices it is.
                r.add(
                    DeviceKind::Switch {
                        closed: false,
                        on_ohms: 1.0,
                        off_ohms: DRIVER_OPEN,
                    },
                    &[output, foot],
                );
                r.add(DeviceKind::Diode(keeps), &[foot, ground]);
                r.add(DeviceKind::Diode(catch), &[output, shared]);
                r.resistor(2700.0, input, first);
                r.add(DeviceKind::Diode(takes), &[first, ground]);
                r.resistor(10_200.0, first, ground);
                r.stray(DRIVER_FARADS, output, ground);
                // Its light on the board, from the supply through 1 kΩ: on while the
                // switch is.
                let lamp = if board { r.inner() } else { shared };
                if board {
                    r.resistor(1000.0, shared, lamp);
                    r.add(DeviceKind::Diode(DiodeModel::led(1.9)), &[lamp, output]);
                }
            }
            if board {
                // The red wire of the motor is the supply.
                r.resistor(0.01, shared, Pin(SINK_BOARD_RED));
            }
        }
        Model::Stepper { .. } => {
            // Its four coils, each from the wire they share. Which of them carry current
            // is all the solver knows of it: where its rotor is, `unitlive.rs` reckons.
            let spec = def.stepper();
            for coil in 0..4 {
                r.add(
                    DeviceKind::Inductor {
                        henries: spec.henries,
                        series_ohms: spec.ohms,
                    },
                    &[Pin(STEPPER_COM), Pin(coil)],
                );
            }
        }
    }
    r.built
}

// ---- What a unit is doing, in a line.

use crate::doing::{Doing, Mood};
use crate::symbols::PartLive;

fn works(says: impl Into<String>) -> Option<Doing> {
    Some(Doing {
        mood: Mood::Works,
        says: says.into(),
    })
}

fn rests(says: impl Into<String>) -> Option<Doing> {
    Some(Doing {
        mood: Mood::Rests,
        says: says.into(),
    })
}

fn wrong(says: impl Into<String>) -> Option<Doing> {
    Some(Doing {
        mood: Mood::Wrong,
        says: says.into(),
    })
}

/// What the part is doing right now; and when it does nothing, why, and what would make it.
pub fn doing(def: &UnitDef, live: &PartLive) -> Option<Doing> {
    const FLOWS: f64 = 1e-6;
    let volts = |pin: usize| f64::from(live.volts[pin]);
    let amps = |pin: usize| f64::from(live.amps[pin]);
    // What is read off the part is written as a reading, with all its digits whatever
    // they are; what it is made for, as it is written on the part.
    let v = |value: f64| format_reading(value, "V");
    let a = |value: f64| format_reading(value, "A");
    let made_v = |value: f64| format_si(value, "V");
    let made_a = |value: f64| format_si(value, "A");
    let made_ohms = |value: f64| format_si(value, "Ω");
    match def.model {
        Model::Regulator { volts: rated, dropout, limit, own, negative, adjustable, enable, .. } => {
            let sign = if negative { -1.0 } else { 1.0 };
            let input = sign * (volts(REG_IN) - volts(REG_REF));
            let output = sign * (volts(REG_OUT) - volts(REG_REF));
            let passes = sign * -amps(REG_OUT);
            if live.unit[7] > 0.5 {
                return wrong(
                    "Shut down by its own heat. It starts again when it has cooled, and shuts down again: it was turning more into heat than its case gives off. Lower the voltage at its input, draw less, or use a switching regulator.",
                );
            }
            if input < -0.6 {
                // Fed the wrong way round, as an op-amp says it of its supply: what is
                // inside conducts where it should block, and a real one ends.
                return wrong(format!(
                    "Its input is the wrong way round: IN is {} {} {}. Swap what feeds it. A real one does not survive that.",
                    v(-input),
                    if negative { "above" } else { "below" },
                    if adjustable { "ADJ" } else { "GND" }
                ));
            }
            if input < 0.5 {
                return rests("Nothing at its input: it gives nothing.");
            }
            if enable && volts(REG_EN) - volts(REG_REF) < 1.0 {
                return rests(format!(
                    "Switched off: its EN leg is at {}. Above 1.5 V it is on. Left open it is off: join EN to IN if you do not use it.",
                    v(volts(REG_EN) - volts(REG_REF))
                ));
            }
            // What it takes away from what it passes, and what it draws for itself.
            let heat = format_reading((input - output).max(0.0) * passes.max(0.0) + input.max(0.0) * own, "W");
            if (output - rated).abs() <= 0.03 * rated {
                let what = if adjustable {
                    format!("Holding {} between OUT and ADJ, as it should, and passing {}.", v(sign * output), a(passes))
                } else {
                    format!("Holding {} and passing {}. With the {} it takes away, it gives off {} of heat.", v(sign * output), a(passes), v(input - output), heat)
                };
                return if live.stressed {
                    wrong(format!("{what} It is getting too hot: lower its input voltage, or draw less."))
                } else {
                    works(what)
                };
            }
            if output > 1.03 * rated {
                return wrong(format!(
                    "Its output is at {}, beyond the {} it holds: something else is driving that point.",
                    v(sign * output),
                    made_v(sign * rated)
                ));
            }
            if passes >= 0.93 * limit {
                return wrong(format!(
                    "Overloaded: {} is all it gives, and its output has fallen to {}. Draw less, or use one made for more.",
                    a(passes),
                    v(sign * output)
                ));
            }
            if input - output < dropout + 0.2 {
                return wrong(format!(
                    "Out of regulation: {} at its input is too little. It needs {} more than it gives, so {} or more. Until then its output follows its input: {}.",
                    v(sign * input),
                    made_v(dropout),
                    made_v(sign * (rated + dropout)),
                    v(sign * output)
                ));
            }
            None
        }
        Model::Timer { least, .. } => {
            let supply = volts(TIMER_VCC) - volts(TIMER_GND);
            if live.unit[2] < 0.5 {
                return if supply < -0.3 {
                    wrong("Its supply is the wrong way round: VCC is below GND.")
                } else if supply < 0.3 {
                    rests("No supply: join VCC to the plus and GND to the minus.")
                } else {
                    wrong(format!("Only {} of supply: it needs {} or more.", v(supply), made_v(least)))
                };
            }
            if volts(TIMER_RESET) - volts(TIMER_GND) < 0.7 {
                return rests("Held in reset: its RESET leg is low, and its output stays low. Join RESET to VCC to let it run.");
            }
            // Too quick to follow, it is said how it divides its time, which is measured
            // from one going high to the next; otherwise what it is doing now.
            if live.unit[TIMER_QUICK] > 0.5 {
                let share = (100.0 * f64::from(live.unit[TIMER_SHARE])).clamp(1.0, 99.0);
                works(format!("Switching: its output is high {share:.0} % of the time."))
            } else if live.unit[0] > 0.5 {
                works(format!(
                    "Output high, at {}. It stays so until THRES passes two thirds of the supply ({}).",
                    v(volts(TIMER_OUT) - volts(TIMER_GND)),
                    v(volts(TIMER_CTRL) - volts(TIMER_GND))
                ))
            } else {
                rests(format!(
                    "Output low, and DISCH pulls down. It goes high when TRIG falls below a third of the supply ({}).",
                    v(0.5 * (volts(TIMER_CTRL) - volts(TIMER_GND)))
                ))
            }
        }
        Model::Comparator { open, least, .. } => {
            let supply = volts(3) - volts(4);
            if supply < -0.6 {
                return wrong(format!(
                    "Its supply is the wrong way round: V+ is {} below V-. Swap what feeds the two. A real one does not survive that.",
                    v(-supply)
                ));
            }
            if supply < 0.9 * least {
                return if supply < 0.3 {
                    rests("No supply: join V+ to the plus and V- to the minus or to ground.")
                } else {
                    wrong(format!("Only {} of supply: it needs {} or more.", v(supply), made_v(least)))
                };
            }
            let (plus, minus, out) = (volts(0), volts(1), volts(2) - volts(4));
            if plus > minus {
                if open && out < 0.5 * supply && amps(2).abs() < 2e-6 {
                    wrong(format!(
                        "IN+ ({}) is above IN- ({}), so it lets its output go, and nothing pulls it up. An open collector only pulls down: put a resistor, 4.7 kΩ will do, from OUT to the supply.",
                        v(plus),
                        v(minus)
                    ))
                } else {
                    works(format!("IN+ ({}) is above IN- ({}): its output is high, at {}.", v(plus), v(minus), v(volts(2))))
                }
            } else {
                works(format!(
                    "IN+ ({}) is below IN- ({}): its output is low, at {}{}.",
                    v(plus),
                    v(minus),
                    v(volts(2)),
                    if amps(2) > FLOWS { format!(", and takes in {}", a(amps(2))) } else { String::new() }
                ))
            }
        }
        Model::Bridge { .. } => {
            let (out, gives) = (volts(2) - volts(3), -amps(2));
            if gives > FLOWS {
                works(format!("Rectifying: {} leaves its plus, with {} between plus and minus.", a(gives), v(out)))
            } else if out.abs() > 0.3 {
                rests(format!("{} stands between its plus and its minus, and nothing draws from it.", v(out)))
            } else {
                rests("Nothing comes out: is there an alternating voltage on its two ~ legs?")
            }
        }
        Model::Relay { volts: rated, .. } => {
            let across = (volts(0) - volts(1)).abs();
            let coil = f64::from(live.unit[1]);
            let through = amps(RELAY_COM).abs();
            let passes = if through > FLOWS { format!(" {} passes its contact.", a(through)) } else { String::new() };
            if live.unit[0] > 0.9 {
                works(format!("Pulled in, with {} in its coil: COM is joined to NO.{passes}", a(coil)))
            } else if live.unit[0] > 0.1 {
                works("Changing over.")
            } else if across > 0.2 * rated {
                wrong(format!(
                    "Not pulled in: {} across its coil is too little. It pulls in from {}.",
                    v(across),
                    made_v(0.75 * rated)
                ))
            } else {
                rests(format!("At rest: no current in its coil, and COM is joined to NC.{passes}"))
            }
        }
        Model::Transformer { .. } => {
            if live.watts > 2e-4 {
                if live.stressed {
                    wrong(format!(
                        "Overloaded: {} is being lost in its wire, and it is getting hot. More is being drawn than it is made for.",
                        format_reading(f64::from(live.watts), "W")
                    ))
                } else {
                    works(format!("Working: {} is lost as heat in the wire of its windings.", format_reading(f64::from(live.watts), "W")))
                }
            } else {
                rests("Nothing drives its first winding. It passes alternating voltage only: a battery shows on the other side for a moment, and no longer.")
            }
        }
        Model::Jfet { n_channel, pinch, .. } => {
            let sign = if n_channel { 1.0 } else { -1.0 };
            let gate = sign * (volts(1) - volts(2));
            let span = sign * (volts(0) - volts(2));
            let drain = sign * amps(0);
            if gate > 0.5 {
                wrong(format!(
                    "Its gate is {} the wrong side of its source, and the gate conducts: a JFET is worked with its gate held back, between nothing and {}.",
                    v(gate),
                    made_v(-sign * pinch)
                ))
            } else if gate <= -pinch {
                rests(format!("Pinched off: with {} from gate to source it passes nothing. It shuts at {}.", v(sign * gate), made_v(-sign * pinch)))
            } else if drain > FLOWS {
                if span < gate + pinch {
                    works(format!("On, and behaving as a resistor: {} with only {} across it.", a(drain), v(span)))
                } else {
                    works(format!("Passing {}: its gate, at {} from its source, sets that current whatever the voltage across it.", a(drain), v(sign * gate)))
                }
            } else {
                rests("No current: nothing drives its drain.")
            }
        }
        Model::Darlington { npn, .. } => {
            // Collector, base, emitter; a PNP one is the same with every sign turned.
            let sign = if npn { 1.0 } else { -1.0 };
            let base = sign * (volts(1) - volts(2));
            let span = sign * (volts(0) - volts(2));
            let collector = sign * amps(0);
            if collector > FLOWS && span < 1.3 {
                works(format!("Fully on: {} passes, with {} left across it. A Darlington goes no lower than that.", a(collector), v(span)))
            } else if collector > FLOWS {
                works(format!("Partly on: {} passes, with {} across it.", a(collector), v(span)))
            } else if base < 1.0 {
                rests(format!("Off: {} at its base is not enough. Two junctions in a row begin to conduct at about 1.2 V.", v(base)))
            } else {
                rests("Its base is driven, but nothing can flow through its collector: that loop is open.")
            }
        }
        Model::Scr { gate, hold, .. } => {
            let (across, through) = (volts(0) - volts(1), amps(0));
            if live.unit[LATCH_QUICK] > 0.5 {
                let share = (100.0 * f64::from(live.unit[LATCH_SHARE])).max(1.0);
                works(format!("On {share:.0} % of the time: it is fired in every wave, and lets go when its current falls below {}.", made_a(hold)))
            } else if live.glow > 0.5 {
                works(format!("On: {} passes. It stays on, whatever its gate does, until that falls below {}.", a(through), made_a(hold)))
            } else if across < -0.5 {
                rests("Blocking: the voltage across it is the wrong way round for it.")
            } else if across > 0.8 {
                rests(format!("Off, and holding back {}: it waits for {} into its gate.", v(across), made_a(gate)))
            } else {
                rests("No voltage across it.")
            }
        }
        Model::Triac { gate, .. } => {
            // Fired in every half wave, it is said how much of the time it is on, which is
            // measured from one firing to the next. One that is held on is on all of it.
            let fired = live.unit[LATCH_ROUND] > 0.0;
            if fired || live.glow > 0.03 {
                let share = if fired { f64::from(live.unit[LATCH_SHARE]) } else { f64::from(live.glow).min(1.0) };
                works(format!("Conducting {:.0} % of the time: each half wave it is on from its trigger until the current is next nothing.", (100.0 * share).max(1.0)))
            } else if live.watts > 1e-5 || (volts(0) - volts(1)).abs() > 0.8 {
                rests(format!("Off: it waits for {} at its gate, either way round.", made_a(gate)))
            } else {
                rests("No voltage across it.")
            }
        }
        Model::Diac { volts: breaks } => {
            // It is on for a moment only: what says that it works is that it does so again
            // and again.
            if live.unit[LATCH_ROUND] > 0.0 || live.glow > 0.03 {
                works("Breaking over: each time the voltage across it reaches its own it conducts for a moment.")
            } else {
                rests(format!("Blocking {}: it breaks over at {}.", v((volts(0) - volts(1)).abs()), made_v(breaks)))
            }
        }
        Model::Opto { .. } => {
            let (lamp, passes) = (amps(0), amps(2));
            if lamp > 1e-4 {
                if passes > FLOWS {
                    works(format!("Its LED has {}, and its transistor passes {} on the other side.", a(lamp), a(passes)))
                } else {
                    wrong(format!(
                        "Its LED is lit with {}, but nothing flows on the other side: its transistor needs a voltage across it, collector above emitter, through a resistor.",
                        a(lamp)
                    ))
                }
            } else if volts(0) - volts(1) < -0.5 {
                wrong("Its LED is the wrong way round: current passes only from its anode to its cathode.")
            } else {
                rests("Its LED is dark, so its transistor is off: the two sides have nothing to do with each other.")
            }
        }
        Model::Lamp { volts: rated, .. } => {
            // As they are on average: on the mains a filament flickers faster than can be
            // followed.
            let (light, share) = (f64::from(live.unit[LAMP_LIGHT]), f64::from(live.unit[LAMP_POWER]));
            if share > 1.3 {
                wrong(format!("Too bright: it has {:.0} % of the power it is made for, at {}. It will not last.", 100.0 * share, made_v(rated)))
            } else if light > 0.02 {
                works(format!("Glowing with {:.0} % of its light.", 100.0 * light))
            } else if share > 0.01 {
                rests(format!("Warm, but too little to glow: it is made for {}.", made_v(rated)))
            } else {
                rests("Dark: no voltage across it. Is the loop closed?")
            }
        }
        Model::Cell { chem, most, .. } => {
            let across = volts(CELL_PLUS) - volts(CELL_MINUS);
            let (left, own, inside, gives) = (f64::from(live.unit[CELL_LEFT]), f64::from(live.unit[CELL_EMF]), f64::from(live.unit[CELL_OHMS]), f64::from(live.unit[CELL_AMPS]));
            let share = format!("{:.0} %", 100.0 * left.max(0.0));
            let held = f64::from(live.unit[CELL_HELD]);
            let then = if chem.charges() { "Charge it." } else { "Put a new one in." };
            if inside <= 0.0 {
                // Not looked at yet: nothing is known of it but what stands across it.
                rests(format!("It stands at {}.", v(across)))
            } else if gives < -FLOWS && !chem.charges() {
                wrong(format!("A current of {} is being pushed into it. A cell of this kind is not charged: it leaks, or bursts.", a(-gives)))
            } else if gives < -FLOWS && left >= 1.0 && chem == Chem::LithiumIon {
                wrong(format!("Full, and {} are still pushed into it. A lithium cell must not be held above 4.2 V: a charger stops here.", a(-gives)))
            } else if gives < -FLOWS {
                works(format!("Being charged with {}. It is {} full.", a(-gives), share))
            } else if left <= 0.0 && own < 0.05 * def.cell_emf(0.0) {
                rests(format!("Spent: nothing is left in it, and nothing comes out of it. {then}"))
            } else if left <= 0.0 {
                rests(format!(
                    "Empty. A meter still reads {} on it with nothing drawn, which falls away with whatever is drawn. It has {} inside. {then}",
                    v(own),
                    made_ohms(inside)
                ))
            } else if gives > most {
                wrong(format!("Giving {}, more than the {} it is made for: {} stay inside it, and it gets warm.", a(gives), made_a(most), v(gives * inside)))
            } else if gives > FLOWS {
                works(format!("Giving {} at {}. With nothing drawn it would have {}: {} stay inside it. {} of what it holds is left.", a(gives), v(across), v(own), v(own - across), share))
            } else if held > 0.01 {
                rests(format!(
                    "Nothing is drawn from it, and it is coming back: it stands at {} and rises. {} of what it holds is left, and {:.0} % of it is still deep inside.",
                    v(across),
                    share,
                    100.0 * held
                ))
            } else {
                rests(format!("Nothing is drawn from it. It stands at {}, with {} of what it holds left.", v(across), share))
            }
        }
        Model::Microphone { .. } => {
            let across = volts(MIC_PLUS) - volts(MIC_MINUS);
            let (hears, pitch) = (f64::from(live.unit[MIC_HEARS]), f64::from(live.unit[MIC_PITCH]));
            if across < -0.3 {
                wrong("It is the wrong way round: its plus leg goes to the resistor that feeds it, its minus leg to ground.")
            } else if across < 0.5 {
                rests("It has no voltage to work with: it needs a resistor from its plus leg to the supply, 2.2 kΩ to 10 kΩ.")
            } else if hears >= 1.0 {
                works(format!("Hearing {:.0} dB at {}. Its plus leg stands at {}, and the sound rides on that.", hears, format_si(pitch, "Hz"), v(across)))
            } else {
                rests(format!("Fed, with {} on its plus leg, and it is silent around it. Set a sound on it, or clap.", v(across)))
            }
        }
        Model::Fuse { amps: rated, .. } => {
            let through = (f64::from(live.watts).max(0.0) / def.fuse_ohms()).sqrt();
            if through > rated {
                wrong(format!("Carrying {}, more than the {} it is made for: it is about to melt.", a(through), made_a(rated)))
            } else if through > FLOWS {
                works(format!("Whole: {} passes, of the {} it carries.", a(through), made_a(rated)))
            } else {
                rests("Whole. Nothing flows through it.")
            }
        }
        Model::Motion { small } => {
            // What it shows of itself: whether it has power, whether a sketch has woken
            // it, what it measures, how often, and which address it answers to.
            let supply = volts(MOTION_VCC) - volts(MOTION_GND);
            let (address_pin, _) = motion_pins(small);
            let address = if volts(address_pin) - volts(MOTION_GND) > 2.0 { "0x69 (AD0 is high)" } else { "0x68 (AD0 is low)" };
            if supply > 6.5 {
                wrong(format!("{} at VCC: its regulator stands 6 V. It takes 3.3 V or 5 V.", v(supply)))
            } else if live.unit[0] < 0.5 {
                rests(format!("No supply: {} between VCC and GND. It needs 3.3 V or 5 V there.", v(supply)))
            } else if live.unit[1] < 0.5 {
                rests(format!(
                    "It has power and is asleep, as it always is when it gets power. It answers at {address}: a sketch wakes it by writing 1 to its register 0x6B."
                ))
            } else {
                works(format!(
                    "Awake at {address}, taking {:.0} samples a second: X {:+.2} g, Y {:+.2} g, Z {:+.2} g. Turn and shake it with the sliders.",
                    live.unit[5], live.unit[2], live.unit[3], live.unit[4]
                ))
            }
        }
        Model::Motor { volts: rated, rpm, .. } => {
            let spec = def.motor();
            let (across, through) = (volts(0) - volts(1), amps(0).abs());
            // As it is told: over a few turns, and in whole per cent of its free speed.
            let share = f64::from(live.unit[MOTOR_SPEED]);
            // What its friction and the load on its shaft take before it moves at all.
            let needs = spec.rub + f64::from(live.unit[MOTOR_LOAD]) * spec.most;
            if live.unit[MOTOR_HELD] > 0.5 {
                if through > 1e-3 {
                    wrong(format!("Held still: it takes {}, all that its winding lets through, and every bit of it becomes heat. Let it go before it burns.", a(through)))
                } else {
                    rests("Held still, with nothing driving it.")
                }
            } else if share.abs() >= 0.005 {
                let way = if share < 0.0 { " backwards" } else { "" };
                works(format!(
                    "Turning{way} at {:.0} rpm, which is {:.0} % of what it does on {} with nothing on its shaft. It takes {}.",
                    rpm * share.abs(),
                    100.0 * share.abs(),
                    made_v(rated),
                    a(through)
                ))
            } else if through > 0.1 * needs {
                wrong(format!("Not turning: {} is too little to move it. It takes about {} to break loose.", a(through), made_a(1.2 * needs)))
            } else if across.abs() > 0.05 {
                rests(format!("Still: {} across it, and next to no current. Is the loop closed?", v(across.abs())))
            } else {
                rests("Still: no voltage across it.")
            }
        }
        Model::Driver { chip } => {
            let spec = chip.spec();
            let at = chip.pins();
            let name = |pin: usize| def.pins()[pin].name;
            let ground = volts(at.ground);
            let motors = volts(at.motors) - ground;
            let own_pin = at.logic.filter(|_| spec.logic != Logic::Motors);
            let logic = own_pin.map_or(motors, |pin| volts(pin) - ground);
            if live.unit[DRIVER_HOT] > 0.5 {
                return wrong(
                    "Shut down by its own heat: it has let its motors go, and drives them again when it has cooled. They take more than it carries: use a stronger driver, lighter motors, or put less on their shafts.",
                );
            }
            if logic < spec.wakes {
                return match (spec.logic, own_pin) {
                    (Logic::Board, Some(pin)) if motors > 1.0 => wrong(format!(
                        "Its {} is at {}: the regulator of the board needs 7 V or more at {}, and gets {}. On a lower supply, feed 5 V into {} from the board that tells it what to do.",
                        name(pin),
                        v(logic),
                        name(at.motors),
                        v(motors),
                        name(pin)
                    )),
                    (Logic::Pin, Some(pin)) => rests(format!(
                        "Its logic has no supply: {} at {}. It needs {} or more there, from the board that tells it what to do.",
                        v(logic),
                        name(pin),
                        made_v(spec.wakes)
                    )),
                    _ => rests(format!(
                        "No supply: {} at {}. The supply of the motors goes there, {} or more, and its other end to {}.",
                        v(motors),
                        name(at.motors),
                        made_v(if spec.logic == Logic::Board { 7.0 } else { spec.least }),
                        name(at.ground)
                    )),
                };
            }
            if let Some(wake) = at.wake.filter(|_| live.unit[DRIVER_AWAKE] < 0.5) {
                return rests(format!(
                    "Asleep: {} is at {}. Held high it wakes, and does what its inputs say.",
                    name(wake),
                    v(volts(wake) - ground)
                ));
            }
            if motors < spec.least.min(2.0) {
                return rests(format!(
                    "Awake, with nothing to drive a motor with: {} at {}. The supply of the motors goes there.",
                    v(motors),
                    name(at.motors)
                ));
            }
            // An input that is neither high nor low, where its inputs stand still.
            let (high, low) = (spec.high.at(logic), spec.low.at(logic));
            if !live.read.averaged {
                let inputs = at.ins.into_iter().flatten().chain([at.wake]).flatten();
                for pin in inputs {
                    let reads = volts(pin) - ground;
                    if reads > low + 0.02 && reads < high - 0.02 {
                        return wrong(format!(
                            "{} is at {}, which is neither low (below {}) nor high (above {}) for it: it keeps what it last understood. {}",
                            name(pin),
                            v(reads),
                            made_v(low),
                            made_v(high),
                            if matches!(spec.high, Level::Share(_)) {
                                "Its levels go by its own supply: a pin of 3.3 V does not reach the high level of a driver on a higher one."
                            } else {
                                "A pin of a board gives one or the other."
                            }
                        ));
                    }
                }
            }
            // What each bridge does, and with how much.
            let letters = ["A", "B"];
            let mut says = Vec::new();
            let (mut driving, mut too_much) = (false, false);
            for bridge in 0..2 {
                let (first, second) = (at.out[2 * bridge], at.out[2 * bridge + 1]);
                let through = amps(first).abs().max(amps(second).abs());
                let does = live.unit[DRIVER_DOES[bridge]];
                let (share, round) = (f64::from(live.unit[DRIVER_SHARE[bridge]]), f64::from(live.unit[DRIVER_ROUND[bridge]]));
                let (up, down) = if share < 0.0 || (round <= 0.0 && does == DRIVER_OTHER_WAY) { (second, first) } else { (first, second) };
                let letter = letters[bridge];
                if round > 0.0 {
                    driving = true;
                    says.push(format!(
                        "{letter}: in pulses, {:.0} a second, {} to the supply and {} to ground for {:.0} % of the time: {} on average.",
                        1.0 / round,
                        name(up),
                        name(down),
                        100.0 * share.abs(),
                        a(through)
                    ));
                } else if does == DRIVER_ONE_WAY || does == DRIVER_OTHER_WAY {
                    driving = true;
                    says.push(if through > FLOWS {
                        format!(
                            "{letter}: {} to the supply and {} to ground. {} flows, and it keeps {} of the {} for itself.",
                            name(up),
                            name(down),
                            a(through),
                            v((motors - (volts(up) - volts(down))).max(0.0)),
                            v(motors)
                        )
                    } else {
                        format!("{letter}: {} to the supply and {} to ground, and nothing flows: is a motor between them?", name(up), name(down))
                    });
                } else if does == DRIVER_BRAKES || does == DRIVER_BRAKES_HIGH {
                    says.push(format!(
                        "{letter}: both ends of its motor on {}, which brakes it.",
                        if does == DRIVER_BRAKES { "ground" } else { "the supply" }
                    ));
                } else {
                    let [one, two, third] = at.ins[bridge];
                    let why = match (spec.asks, one, two, third) {
                        (Asks::Halves, _, _, Some(enable)) => format!("{} is low", name(enable)),
                        (_, Some(one), Some(two), _) => format!("{} and {} are both low", name(one), name(two)),
                        _ => "nothing asks it to".to_owned(),
                    };
                    says.push(format!("{letter}: off, for {why}."));
                }
                if through > 1.05 * spec.amps[bridge] {
                    too_much = true;
                    says.push(format!("That is more than the {} this bridge carries for long: it will get hot.", made_a(spec.amps[bridge])));
                }
            }
            let says = says.join(" ");
            if too_much {
                wrong(says)
            } else if driving {
                works(says)
            } else {
                rests(says)
            }
        }
        Model::Servo { most, endless, sixty, .. } => {
            let supply = volts(SERVO_PLUS) - volts(SERVO_GND);
            let takes = amps(SERVO_PLUS).abs();
            let (stands, asked) = (f64::from(live.unit[SERVO_ANGLE]), f64::from(live.unit[SERVO_ASKED]));
            let width = f64::from(live.unit[SERVO_WIDTH]);
            let turns = f64::from(live.unit[SERVO_NOW]);
            let rated = made_v(most / 1.2);
            if supply < 3.0 {
                return rests(format!(
                    "No supply: {} between V+ and GND. It wants 4.8 to {rated} there, from something that gives what it takes when it is held.",
                    v(supply)
                ));
            }
            if live.unit[SERVO_PULSES] < 0.5 {
                return rests(if endless {
                    "Limp: no pulses on its signal wire, so it does not turn. A board sends them, fifty a second, once a sketch has called attach.".to_owned()
                } else {
                    format!(
                        "Limp at {stands:.0}°: no pulses on its signal wire, so it holds nothing. A board sends them, fifty a second, once a sketch has called attach."
                    )
                });
            }
            if live.unit[SERVO_HELD] > 0.5 && takes > 0.05 {
                return wrong(format!(
                    "Held: it pushes against the hand with all it has and takes {}, every bit of it heat. Let it go before it burns.",
                    a(takes)
                ));
            }
            if endless {
                let rpm = 10.0 / sixty * turns.abs();
                return if rpm >= 0.5 {
                    works(format!(
                        "Turning at {rpm:.0} rpm, {}: its pulses are {width:.0} µs, and 1500 µs would stop it. It takes {}.",
                        if turns > 0.0 { "one way" } else { "the other way" },
                        a(takes)
                    ))
                } else {
                    rests(format!("Standing: its pulses are {width:.0} µs, which is its middle. Longer ones turn it one way, shorter ones the other."))
                };
            }
            if live.unit[SERVO_STOP] != 0.0 && live.unit[SERVO_DRIVEN] != 0.0 {
                return wrong(format!(
                    "Against its stop: pulses of {width:.0} µs ask for {asked:.0}°, and it turns no further than {stands:.0}°. It pushes with all it has and takes {}: it hums, and will burn. Keep the pulses between {:.0} and {:.0} µs.",
                    a(takes),
                    1e6 * SERVO_LEAST,
                    1e6 * SERVO_MOST
                ));
            }
            if turns.abs() > 0.02 {
                works(format!("Turning to {asked:.0}°: it is at {stands:.0}°, and takes {}.", a(takes)))
            } else if (asked - stands).abs() > 3.0 && live.unit[SERVO_DRIVEN] != 0.0 {
                wrong(format!(
                    "Asked for {asked:.0}° and standing at {stands:.0}°: what is on its horn is more than it moves. It takes {}, all of it heat.",
                    a(takes)
                ))
            } else {
                works(format!("Holding {stands:.0}°: its pulses are {width:.0} µs, fifty a second. It takes {}.", a(takes)))
            }
        }
        Model::RelayBoard { low } => {
            let supply = volts(RELAY_BOARD_PLUS) - volts(RELAY_BOARD_GROUND);
            let signal = volts(RELAY_BOARD_SIGNAL) - volts(RELAY_BOARD_GROUND);
            let through = amps(RELAY_BOARD_COM).abs();
            let passes = if through > FLOWS { format!(" {} passes its contact.", a(through)) } else { String::new() };
            let (input, wanted) = if low { ("IN", "low") } else { ("S", "high") };
            if supply < 1.0 {
                return rests(format!(
                    "No supply: {} between its plus and its minus. It wants {} there, and a pin on {input}.",
                    v(supply),
                    made_v(RELAY_BOARD_VOLTS)
                ));
            }
            if live.unit[0] > 0.9 {
                works(format!(
                    "Pulled in: {input} is {wanted}, at {}, and COM is joined to NO. Its coil takes {}.{passes}",
                    v(signal),
                    a(f64::from(live.unit[1]))
                ))
            } else if live.unit[0] > 0.1 {
                works("Changing over.")
            } else if live.unit[RELAY_BOARD_ASKED] > 0.5 {
                wrong(format!(
                    "{input} is {wanted} and asks for it, but it does not pull in: {} of supply is too little for its coil, which wants {}. The 3.3 V pin of a board will not do.",
                    v(supply),
                    made_v(RELAY_BOARD_VOLTS)
                ))
            } else if low && supply - signal > 1.0 {
                // Neither up at the supply nor low enough for the two lights in its way.
                rests(format!(
                    "At rest: IN is at {}, which is not low enough. It is switched on from about 1.5 V down. COM is joined to NC.{passes}",
                    v(signal)
                ))
            } else {
                rests(format!("At rest: {input} is at {}, and it is a {wanted} level there that switches it on. COM is joined to NC.{passes}", v(signal)))
            }
        }
        Model::FetBoard { fet } => {
            let spec = fet.spec();
            let gate = volts(FET_SIGNAL) - volts(FET_SUPPLY_GROUND);
            let supply = volts(FET_SUPPLY) - volts(FET_SUPPLY_GROUND);
            let (share, round) = (f64::from(live.unit[FET_SHARE]), f64::from(live.unit[FET_ROUND]));
            // What it passed and what it kept when it was last on: in pulses, what it
            // does in this moment is another thing sixty times a second.
            let (through, across) = (f64::from(live.unit[FET_AMPS]), f64::from(live.unit[FET_KEEPS]));
            let on = live.unit[FET_ON] > 0.5;
            let pulsed = round > 0.0;
            let better = match fet {
                Fets::Irf520 => " An IRF520 is made for 10 V at its gate: take a MOSFET for logic levels (an IRLZ44N), or the board with the D4184.",
                Fets::D4184 => "",
            };
            if !on && !pulsed {
                return if supply < 0.5 {
                    rests("Off, and there is no supply for the load: the plus of it goes to the screw at the top, its minus to the one at the bottom.")
                } else {
                    rests(format!("Off: {} at its input. It begins to open at about {}.", v(gate.max(0.0)), made_v(spec.threshold)))
                };
            }
            if through < 1e-3 {
                return rests(if supply < 0.5 {
                    "On, and nothing flows: there is no supply for the load at the screws at the top and the bottom.".to_owned()
                } else {
                    "On, and nothing flows: is there a load between the two screws on the right?".to_owned()
                });
            }
            let heat = format_reading(across * through * if pulsed { share } else { 1.0 }, "W");
            let pulses = if pulsed {
                format!(" In pulses: on {:.0} % of the time, {:.0} times a second.", 100.0 * share, 1.0 / round)
            } else {
                String::new()
            };
            // A switch keeps next to nothing for itself. One that keeps a good part of
            // the supply is half open, and warms.
            if across > 0.12 * supply.max(1.0) && across > 0.3 {
                wrong(format!(
                    "Half open: it passes {} and keeps {} of the {} for itself, {heat} of heat.{pulses} What is at its input is too little for it.{better}",
                    a(through),
                    v(across),
                    v(supply)
                ))
            } else {
                works(format!("On: {} through the load. The MOSFET keeps {} and turns {heat} into heat.{pulses}", a(through), v(across)))
            }
        }
        Model::Sinks { board } => {
            let ground = if board { SINK_BOARD_GROUND } else { SINKS_GROUND };
            let count = if board { SINKS_ON_BOARD } else { SINKS };
            // A switch is on when its input is up and its output is held near ground.
            let mut on = 0;
            let mut total = 0.0;
            for which in 0..count {
                let (input, output) = sink_pins(board, which);
                let sinks = amps(output);
                if volts(input) - volts(ground) > 1.8 && sinks > 1e-4 {
                    on += 1;
                    total += sinks;
                }
            }
            let asked = (0..count).filter(|which| volts(sink_pins(board, *which).0) - volts(ground) > 1.8).count();
            if board && volts(SINK_BOARD_PLUS) - volts(ground) < 1.0 {
                return rests("No supply: the plus of the motor's supply goes to +, its minus to -, and the minus of the board that drives it to - as well.");
            }
            match (on, asked) {
                (0, 0) => rests("All its inputs are low: none of its switches is on."),
                (0, _) => rests("An input is high, and nothing flows: what it switches wants its other end on the plus of a supply, and that supply's minus on the ground of this chip."),
                (1, _) => works(format!("One of its switches is on and passes {}. It keeps about a volt of the supply for itself.", a(total))),
                _ => works(format!("{on} of its switches are on and pass {} in all. Each keeps about a volt of the supply for itself.", a(total))),
            }
        }
        Model::Stepper { steps, ratio, .. } => {
            let does = live.unit[STEPPER_DOES];
            let (pace, asked) = (f64::from(live.unit[STEPPER_PACE]), f64::from(live.unit[STEPPER_ASKED]));
            let turns = f64::from(live.unit[STEPPER_TURNS]);
            let takes: f64 = (0..4).map(|coil| amps(coil).abs()).sum();
            let coils = live.unit[STEPPER_COILS] as u8;
            let on = coils.count_ones();
            // How many whole steps a second that pace is.
            let per_second = |rpm: f64| rpm.abs() / 60.0 * steps * ratio;
            if live.unit[STEPPER_HELD] > 0.5 && does != STEPPER_LIMP {
                return wrong(format!("Held: its coils pull, the hand holds, and it stays where it is. It takes {}, as it does whenever its coils are on.", a(takes)));
            }
            if does == STEPPER_FALLS_BEHIND {
                wrong(format!(
                    "It cannot follow: its coils are switched {:.0} times a second, which asks for {:.1} turns a minute, and it stands and buzzes. Step it more slowly, or take some of the load off its shaft: with nothing on it, it starts at up to about 650 steps a second.",
                    per_second(asked),
                    asked.abs()
                ))
            } else if does == STEPPER_FOLLOWS {
                works(format!(
                    "Stepping at {:.1} turns a minute, {:.0} steps a second, {}. It has made {:.2} turns, and takes {}.",
                    pace.abs(),
                    per_second(pace),
                    if pace > 0.0 { "one way" } else { "the other way" },
                    turns.abs(),
                    a(takes)
                ))
            } else if does == STEPPER_HOLDS {
                works(format!(
                    "Holding where it is with {} on: it takes {}, standing still as much as turning. It has made {:.2} turns.",
                    if on == 1 { "one coil".to_owned() } else { format!("{on} coils") },
                    a(takes),
                    turns.abs()
                ))
            } else {
                rests("No coil carries current: it holds nothing, and only its gears keep it where it is. Its red wire wants the plus of its supply, and each of the others is switched to ground in turn.")
            }
        }
        Model::Brushless { amps: most, pairs, .. } => {
            let spec = def.brushless();
            let driven = live.unit[BRUSHLESS_DRIVEN];
            let speed = f64::from(live.unit[BRUSHLESS_SPEED]);
            let takes = f64::from(live.unit[BRUSHLESS_AMPS]);
            let propeller = &PROPELLERS[(live.unit[BRUSHLESS_PROPELLER].max(0.0) as usize).min(PROPELLERS.len() - 1)];
            // A steady current in its wires is not what turns it.
            let through = (0..3).map(|wire| amps(wire).abs()).fold(0.0, f64::max);
            if through > 0.5 {
                return wrong(format!(
                    "{} through its windings, and it does not turn: a steady voltage across two of its wires is a short circuit through {}. It turns only when a speed controller switches its three wires in turn.",
                    a(through),
                    made_ohms(spec.ohms)
                ));
            }
            if driven == BRUSHLESS_A_WIRE_SHORT {
                return wrong("Only two of its three wires reach the speed controller. It shakes and does not start: join the third.");
            }
            if driven == BRUSHLESS_ALONE {
                return rests("Nothing drives it. Its three wires go to the three wires of a speed controller, in any order: two of them changed over turn it the other way.");
            }
            if speed.abs() < 5.0 {
                return rests("It stands still: its speed controller gives it nothing.");
            }
            if takes < 0.02 {
                return works(format!(
                    "Running out, at {:.0} turns a minute: its controller gives it nothing and does not brake it. The air and its own bearings slow it down.",
                    speed.abs()
                ));
            }
            let turns = speed.abs() / 60.0;
            let wires = format!(" Its wires carry that to and fro {:.0} times a second.", turns * pairs);
            let lifts = if propeller.metres <= 0.0 {
                " There is no propeller on it: it takes only what its bearings and its iron take.".to_owned()
            } else if speed < 0.0 {
                format!(" Its {} turns the wrong way round and blows backwards, weakly: change two of the three wires over.", propeller.name)
            } else {
                let newtons = propeller.pushes(turns);
                format!(" Its {} pushes with {:.0} g ({}).", propeller.name, newtons / 9.806_65 * 1000.0, format_reading(newtons, "N"))
            };
            let says = format!("Turning at {:.0} turns a minute, on {} on average.{lifts}{wires}", speed.abs(), a(takes));
            if takes > most {
                wrong(format!("{says} That is more than the {} it stands for long: it is getting hot. Less throttle, a smaller propeller, or a motor with a lower kV.", made_a(most)))
            } else {
                works(says)
            }
        }
        Model::Esc { amps: most, .. } => {
            let spec = def.esc();
            let battery = volts(ESC_PLUS) - volts(ESC_MINUS);
            let does = live.unit[ESC_DOES];
            let cells = f64::from(live.unit[ESC_CELLS]);
            let width = f64::from(live.unit[ESC_WIDTH]);
            let drive = f64::from(live.unit[ESC_DRIVE]);
            let limit = f64::from(live.unit[ESC_LIMIT]);
            let through = f64::from(live.unit[ESC_AMPS]);
            let motor = live.unit[ESC_MOTOR];
            let from_battery = amps(ESC_PLUS);
            let no_motor = if motor == BRUSHLESS_A_WIRE_SHORT {
                " Only two of its three wires reach the motor."
            } else if motor == BRUSHLESS_ALONE {
                " There is no motor on its three wires."
            } else {
                ""
            };
            if battery < -0.5 {
                return wrong("Its battery is the wrong way round.");
            }
            if live.unit[ESC_HOT] > 0.5 {
                return wrong("Too hot: it has let the motor go, and drives it again when it has cooled. It was asked for more than it carries, or its regulator feeds more than a board.");
            }
            if does == ESC_OFF {
                return if battery < 0.5 {
                    rests("No battery: BAT+ goes to the plus of two or three lithium cells, and BAT- to their minus.")
                } else {
                    wrong(format!("{} is too little for it to wake up on: it is made for {} to {}.", v(battery), made_v(spec.least), made_v(spec.most)))
                };
            }
            if does == ESC_WEAK {
                return wrong(format!(
                    "{} is less than two lithium cells have, and it does not begin: it is made for {} to {}.",
                    v(battery),
                    made_v(spec.least),
                    made_v(spec.most)
                ));
            }
            if does == ESC_WAKES {
                return works("Just switched on: it counts the cells of its battery, and beeps through the motor to say how many.");
            }
            let counted = format!("{cells:.0} cells counted");
            if does == ESC_NO_PULSES {
                return rests(format!(
                    "Waiting: {counted}, and no pulses on its signal wire. A board sends them as it does to a servo: writeMicroseconds(1000) is no throttle.{no_motor}"
                ));
            }
            if does == ESC_NOT_ZERO {
                return wrong(format!(
                    "It does not arm: its pulses are {width:.0} µs wide, and it wants to see the throttle at zero first, 1100 µs or less for half a second. A sketch begins with writeMicroseconds(1000) and waits."
                ));
            }
            if does == ESC_LOST {
                return wrong("Its pulses have stopped, and it has let the motor go. It drives again when they are back and have said zero once more.");
            }
            if does == ESC_ARMS {
                return works(format!("Its pulses say zero, {width:.0} µs: half a second of that and it is armed."));
            }
            if does == ESC_ARMED {
                return rests(format!("Armed and at rest: {counted}, pulses of {width:.0} µs. From 1060 µs it starts the motor.{no_motor}"));
            }
            if motor != BRUSHLESS_WIRED {
                return wrong(format!("Its pulses of {width:.0} µs ask for {:.0} %, and it has nothing to give it to.{no_motor}", 100.0 * drive));
            }
            let says = format!(
                "Driving: pulses of {width:.0} µs, {:.0} % of the battery to the motor. It takes {} from the battery and gives the motor {} on average.",
                100.0 * drive,
                a(from_battery),
                a(through)
            );
            if limit < 0.995 {
                wrong(format!(
                    "{says} The battery fell below {} under that load ({} for each of the {cells:.0} cells it counted), and it has taken its power back to {:.0} % of what is asked. It gives all of it again once the throttle has been at zero.",
                    made_v(cells * CELL_LEAST),
                    made_v(CELL_LEAST),
                    100.0 * limit
                ))
            } else if through > most {
                wrong(format!("{says} That is more than the {} it carries: it is getting hot.", made_a(most)))
            } else {
                works(says)
            }
        }
        Model::Radio { chip } => {
            let spec = chip.spec();
            let supply = volts(RADIO_VCC) - volts(RADIO_GND);
            let does = live.unit[RADIO_DOES];
            let megahertz = f64::from(live.unit[RADIO_MEGAHERTZ]);
            let count = |which: usize| f64::from(live.unit[which]);
            if supply < -0.5 {
                return wrong("Its supply is the wrong way round.");
            }
            if supply > spec.most + 0.05 {
                return wrong(format!(
                    "{} at its supply: it is made for {} at the most, and {} ends it. It takes 3.3 V, not the 5 V of the board.",
                    v(supply),
                    made_v(spec.most),
                    made_v(spec.ends)
                ));
            }
            if does == RADIO_OFF {
                return if supply < 0.5 {
                    rests("No supply: it wants 3.3 V between its supply pin and GND, and never 5 V.")
                } else if supply < spec.least {
                    wrong(format!("{} is too little for it: it works from {}. What feeds it sags under what it takes.", v(supply), made_v(spec.least)))
                } else {
                    rests("Held in reset: its RST pin is low.")
                };
            }
            // Pins that are driven from 5 V, on a modem that does not stand them.
            let highest = [RADIO_WIRE, RADIO_SELECT, RADIO_SCK, RADIO_MOSI].iter().map(|pin| volts(*pin) - volts(RADIO_GND)).fold(0.0, f64::max);
            let levels = if !spec.stands_five && highest > supply + 0.6 {
                format!(" A pin of it is driven to {}: it is made for 0.3 V above its supply and no more. It may work for a while like this. Bring the levels down, or use a board of 3.3 V.", v(highest))
            } else {
                String::new()
            };
            let heard = crate::radiolive::heard_says(live.unit[RADIO_HEARD], f64::from(live.unit[RADIO_STRENGTH]));
            let (sent, again, lost, taken) = (count(RADIO_SENT), count(RADIO_AGAIN), count(RADIO_LOST), count(RADIO_TAKEN));
            let mut counts = format!("{sent:.0} sent");
            if again > 0.0 {
                counts.push_str(&format!(", {again:.0} sent again"));
            }
            if lost > 0.0 {
                counts.push_str(&format!(", {lost:.0} given up"));
            }
            counts.push_str(&format!(", {taken:.0} taken"));
            let on = format!("{megahertz:.0} MHz");
            // What is wrong with how it is wired is said whatever it is doing.
            let unanswered = does == RADIO_SENDS && lost > 0.0 && sent == 0.0;
            let says = if does == RADIO_SLEEPS {
                "It has its supply and sleeps: it keeps what is written to it and does nothing else. A sketch has not set it up, or has put it to sleep.".to_owned()
            } else if does == RADIO_STANDS_BY {
                format!("Standing by on {on}: {counts}.{heard}")
            } else if does == RADIO_LISTENS {
                format!("Listening on {on}: {counts}.{heard}")
            } else if unanswered {
                format!("Sending on {on}, and nothing it sent was answered: {counts}. The other end is not listening there, at that speed and for that address, or it is too far.{heard}")
            } else {
                format!("Sending on {on}: {counts}.{heard}")
            };
            if !levels.is_empty() || unanswered {
                wrong(format!("{says}{levels}"))
            } else if does == RADIO_SLEEPS || does == RADIO_STANDS_BY {
                rests(says)
            } else {
                works(says)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Doc, PartId, PartKind, WaveShape, Wire, P};
    use crate::live::Bench;

    /// A circuit of parts tied pin to pin by wires that run straight between them, the
    /// parts far enough apart, and on a curve, so that no wire passes over a pin by chance.
    struct Rig {
        doc: Doc,
    }

    impl Rig {
        /// `timebase` is what the scope would be set to: the solver steps a twenty-fifth
        /// of it at the most.
        fn new(timebase: f64) -> Self {
            let mut doc = Doc::default();
            doc.timebase = timebase;
            Self { doc }
        }

        fn put(&mut self, kind: PartKind) -> (PartId, Vec<P>) {
            let count = self.doc.parts.len() as i32;
            let at = P::new(53 * count * count + 7 * count, 40 * count);
            let id = self.doc.add_part(kind, at, 0, false);
            (id, self.doc.part(id).unwrap().pin_positions())
        }

        fn unit(&mut self, number: &str) -> (PartId, Vec<P>) {
            assert!(find(number).is_some(), "{number} is not in the catalogue");
            self.put(PartKind::unit(number))
        }

        fn tie(&mut self, points: &[P]) {
            for point in &points[1..] {
                self.doc.wires.push(Wire { a: points[0], b: *point });
            }
        }

        /// A source of this voltage with its minus on a ground: its plus, and the ground.
        fn supply(&mut self, volts: f64) -> (P, P) {
            let (_, battery) = self.put(PartKind::Battery { volts, ohms: 0.1 });
            let (_, ground) = self.put(PartKind::Ground);
            self.tie(&[battery[1], ground[0]]);
            (battery[0], battery[1])
        }

        fn resistor(&mut self, ohms: f64) -> Vec<P> {
            self.put(PartKind::Resistor { ohms, watts: 0.25, make: Default::default() }).1
        }

        fn capacitor(&mut self, farads: f64) -> Vec<P> {
            self.put(PartKind::Capacitor { farads, polarized: false, volts: 400.0, make: Default::default() }).1
        }

        /// A sine of this many volts, as a meter reads it, at 60 Hz.
        fn mains(&mut self, rms: f64) -> Vec<P> {
            self.put(PartKind::FunctionGen {
                shape: WaveShape::Sine,
                amplitude: rms * std::f64::consts::SQRT_2,
                offset: 0.0,
                freq: 60.0,
                duty: 0.5,
                ohms: 0.5,
                tone: 1000.0,
                depth: 0.5,
            })
            .1
        }

        fn bench(&self) -> Bench {
            Bench::new(&self.doc)
        }
    }

    /// What the panel would be given for a unit, from a bench.
    fn live_of(bench: &Bench, part: PartId, pins: &[P]) -> PartLive {
        let mut live = PartLive::default();
        for (index, pin) in pins.iter().enumerate() {
            live.volts[index] = bench.volts(*pin) as f32;
            live.amps[index] = bench.amps(part, index) as f32;
        }
        live.unit = bench.shown(part);
        live.watts = bench.heat(part) as f32;
        live.glow = live.unit[0];
        live
    }

    fn mood(def: &UnitDef, live: &PartLive) -> Mood {
        doing(def, live).map_or(Mood::Rests, |doing| doing.mood)
    }

    /// The heat a unit gives off, averaged over `seconds`: what its panel is given.
    fn mean_heat(bench: &mut Bench, part: PartId, seconds: f64) -> f32 {
        let (mut sum, mut count) = (0.0, 0usize);
        bench.watch(seconds, 400, |bench| {
            sum += bench.heat(part);
            count += 1;
        });
        (sum / count as f64) as f32
    }

    /// The square root of the mean of the squares of what `read` gives, over `seconds`.
    fn rms(bench: &mut Bench, seconds: f64, read: impl Fn(&Bench) -> f64) -> f64 {
        let (mut sum, mut count) = (0.0, 0usize);
        bench.watch(seconds, 600, |bench| {
            let value = read(bench);
            sum += value * value;
            count += 1;
        });
        (sum / count as f64).sqrt()
    }

    #[test]
    fn the_catalogue_is_whole() {
        let mut seen = std::collections::HashSet::new();
        for def in UNITS {
            assert!(seen.insert(def.number.to_lowercase()), "{} is there twice", def.number);
            assert!(!def.about.is_empty() && !def.title().is_empty() && !def.plain().is_empty());
            assert!(!def.facts().is_empty(), "{}", def.number);
            assert_eq!(find(&def.number.to_lowercase()), Some(def));
            // Every pin is on one of its sides, and on one only.
            let mut on_a_side: Vec<usize> = def.sides().iter().flat_map(|side| side.iter().copied()).collect();
            on_a_side.sort_unstable();
            assert_eq!(on_a_side, (0..def.pins().len()).collect::<Vec<_>>(), "{}", def.number);
            // Its pins are inside or on the edge of nothing else's: no two in one place.
            let mut places: Vec<(i32, i32)> = def.pins().iter().map(|pin| (pin.x, pin.y)).collect();
            places.sort_unstable();
            places.dedup();
            assert_eq!(places.len(), def.pins().len(), "{}", def.number);
            // It comes in kinds, and is one of them.
            let part = PartKind::unit(def.number);
            let (_, kinds) = crate::variety::kinds_of(&part).expect("it has kinds");
            assert_eq!(kinds[crate::variety::chosen(&part, &kinds)].part, part, "{}", def.number);
            assert_eq!(part.pins().len(), def.pins().len());
            assert_eq!(part.title(), def.title());
        }
        // A number that is not known is a part all the same, and wires nothing.
        assert_eq!(def("no such part").number, "?");
        assert!(find("7805").is_some() && find("ne555").is_some());
    }

    #[test]
    fn every_unit_is_something_the_solver_takes() {
        // Each on its own, every pin through 10 kΩ to one end or the other of a supply.
        for def in UNITS {
            let mut rig = Rig::new(1e-3);
            let (plus, minus) = rig.supply(9.0);
            let (part, pins) = rig.unit(def.number);
            for (index, pin) in pins.iter().enumerate() {
                let resistor = rig.resistor(10_000.0);
                rig.tie(&[*pin, resistor[0]]);
                rig.tie(&[resistor[1], if index % 2 == 0 { plus } else { minus }]);
            }
            let mut bench = rig.bench();
            bench.run(5e-3);
            assert_eq!(bench.unsettled(), 0, "{}", def.number);
            // Whatever it is doing, the panel has something to say or nothing, and does not fall over.
            let _ = doing(def, &live_of(&bench, part, &pins));
            for pin in &pins {
                assert!(bench.volts(*pin).is_finite(), "{}", def.number);
            }
        }
    }

    #[test]
    fn every_regulator_holds_its_voltage_and_falls_out_without_headroom() {
        for def in UNITS {
            let Model::Regulator { volts, dropout, limit, negative, adjustable, enable, most, .. } = def.model else {
                continue;
            };
            let sign = if negative { -1.0 } else { 1.0 };
            // What it should hold: an adjustable one with 240 Ω and 720 Ω makes four
            // times its reference.
            let wanted = if adjustable { 4.0 * volts } else { volts };
            let run = |source: f64, switched_on: bool| {
                let mut rig = Rig::new(1e-3);
                let (plus, ground) = rig.supply(source);
                // A negative one has the plus of its source on ground.
                let (rail, zero) = if negative { (ground, plus) } else { (plus, ground) };
                let (part, pins) = rig.unit(def.number);
                let load = rig.resistor(wanted / (0.2 * limit));
                rig.tie(&[rail, pins[REG_IN]]);
                rig.tie(&[pins[REG_OUT], load[0]]);
                rig.tie(&[load[1], zero]);
                if adjustable {
                    let (first, second) = (rig.resistor(240.0), rig.resistor(720.0));
                    rig.tie(&[pins[REG_OUT], first[0]]);
                    rig.tie(&[first[1], pins[REG_REF], second[0]]);
                    rig.tie(&[second[1], zero]);
                } else {
                    rig.tie(&[pins[REG_REF], zero]);
                }
                if enable {
                    rig.tie(&[pins[REG_EN], if switched_on { rail } else { zero }]);
                }
                let mut bench = rig.bench();
                bench.run(5e-3);
                assert_eq!(bench.unsettled(), 0, "{}", def.number);
                let out = sign * (bench.volts(pins[REG_OUT]) - bench.volts(zero));
                (out, mood(def, &live_of(&bench, part, &pins)))
            };
            let enough = (wanted + dropout + 1.5).min(most);
            let (out, how) = run(enough, true);
            let allowed = if adjustable { 0.03 } else { 0.015 };
            assert!((out / wanted - 1.0).abs() < allowed, "{}: {out} V for {wanted} V", def.number);
            assert_eq!(how, Mood::Works, "{}", def.number);
            // Given less than it is to hold, it follows its input down, its headroom
            // below it, and says so.
            let short = wanted - 0.4;
            let (out, how) = run(short, true);
            assert!((out - (short - dropout)).abs() < 0.2, "{}: {out} V from {short} V", def.number);
            assert_eq!(how, Mood::Wrong, "{}", def.number);
            if enable {
                let (out, how) = run(enough, false);
                assert!(out.abs() < 0.01, "{}: {out} V while switched off", def.number);
                assert_eq!(how, Mood::Rests, "{}", def.number);
            }
        }
    }

    /// A 555 wired to run by itself: how often its output rises a second, and the share of
    /// the time it is high.
    fn astable(number: &str, supply: f64, first: f64, second: f64, farads: f64, timebase: Option<f64>) -> (f64, f64, f64, f64) {
        // The scope set to show two periods to a division, unless it is told otherwise.
        let mut rig = Rig::new(timebase.unwrap_or(2.0 * 0.693 * (first + 2.0 * second) * farads));
        let (plus, ground) = rig.supply(supply);
        let (part, pins) = rig.unit(number);
        let (ra, rb, c) = (rig.resistor(first), rig.resistor(second), rig.capacitor(farads));
        rig.tie(&[plus, pins[TIMER_VCC], pins[TIMER_RESET], ra[0]]);
        rig.tie(&[ra[1], pins[TIMER_DISCH], rb[0]]);
        rig.tie(&[rb[1], pins[TIMER_THRES], pins[TIMER_TRIG], c[0]]);
        rig.tie(&[c[1], pins[TIMER_GND], ground]);
        let mut bench = rig.bench();
        let period = 0.693 * (first + 2.0 * second) * farads;
        bench.run(3.0 * period);
        let (mut rises, mut high, mut samples, mut before) = (Vec::new(), 0usize, 0usize, false);
        let (mut top, mut bottom) = (f64::MIN, f64::MAX);
        let out = pins[TIMER_OUT];
        bench.watch(20.0 * period, 20_000, |bench| {
            let volts = bench.volts(out);
            let now = bench.shown(part)[0] > 0.5;
            if now && !before {
                rises.push(bench.time());
            }
            before = now;
            high += usize::from(now);
            samples += 1;
            top = top.max(volts);
            bottom = bottom.min(volts);
        });
        assert_eq!(bench.unsettled(), 0);
        assert!(rises.len() >= 15, "{number}: it rose {} times", rises.len());
        let hertz = (rises.len() - 1) as f64 / (rises[rises.len() - 1] - rises[0]);
        (hertz, high as f64 / samples as f64, top, bottom)
    }

    #[test]
    fn a_555_runs_at_the_frequency_of_its_formula() {
        // 1 kΩ, 10 kΩ and 100 nF: 1.44 / (21 kΩ x 100 nF) = 686 Hz, high 11/21 of the time.
        // The formula takes the discharge leg for a perfect switch; the chip's is not,
        // and its inputs take a little: a real one is a few hundredths off it, and so is
        // this.
        for (number, supply) in [("NE555", 9.0), ("NE555", 5.0), ("TLC555", 5.0), ("LMC555", 3.0)] {
            let (hertz, share, top, bottom) = astable(number, supply, 1000.0, 10_000.0, 100e-9, None);
            let wanted = 1.0 / (std::f64::consts::LN_2 * 21_000.0 * 100e-9);
            assert!((hertz / wanted - 1.0).abs() < 0.025, "{number} at {supply} V: {hertz} Hz for {wanted} Hz");
            assert!((share - 11.0 / 21.0).abs() < 0.015, "{number} at {supply} V: high {share} of the time");
            // The bipolar one stops 1.4 V short of its supply; the CMOS one reaches it.
            if def(number).model == (Model::Timer { cmos: false, least: 4.5, most: 16.0 }) {
                assert!((top - (supply - 1.4)).abs() < 0.1 && bottom < 0.15, "{number}: from {bottom} V to {top} V");
            } else {
                assert!(top > supply - 0.2 && bottom < 0.1, "{number}: from {bottom} V to {top} V");
            }
        }
        // Slow enough to see, and fast enough to hear: the formula holds over five decades.
        let (hertz, ..) = astable("NE555", 9.0, 10_000.0, 100_000.0, 1e-6, None);
        assert!((hertz / 6.871 - 1.0).abs() < 0.025, "{hertz} Hz");
        let (hertz, ..) = astable("NE555", 9.0, 1000.0, 1000.0, 10e-9, None);
        assert!((hertz / 48_090.0 - 1.0).abs() < 0.03, "{hertz} Hz");
        // With the scope set far too slow to show it, it still runs at its frequency.
        let (hertz, ..) = astable("NE555", 9.0, 1000.0, 10_000.0, 100e-9, Some(20e-3));
        assert!((hertz / 687.0 - 1.0).abs() < 0.03, "{hertz} Hz with the scope at 20 ms");
    }

    #[test]
    fn a_555_that_goes_round_tells_how_it_divides_its_time() {
        // 1 kΩ, 10 kΩ and 100 nF: 686 Hz, high 11/21 of the time. What it tells of that
        // is measured from one going high to the next, in the time of the circuit: it is
        // the same at every look, whether the look finds the output high or low.
        let mut rig = Rig::new(2e-3);
        let (plus, ground) = rig.supply(9.0);
        let (part, pins) = rig.unit("NE555");
        let (ra, rb, c) = (rig.resistor(1000.0), rig.resistor(10_000.0), rig.capacitor(100e-9));
        rig.tie(&[plus, pins[TIMER_VCC], pins[TIMER_RESET], ra[0]]);
        rig.tie(&[ra[1], pins[TIMER_DISCH], rb[0]]);
        rig.tie(&[rb[1], pins[TIMER_THRES], pins[TIMER_TRIG], c[0]]);
        rig.tie(&[c[1], pins[TIMER_GND], ground]);
        let mut bench = rig.bench();
        // Nothing is told before it has gone round once.
        assert_eq!(bench.shown(part)[TIMER_ROUND], 0.0);
        bench.run(10e-3);
        let mut looks = Vec::new();
        bench.watch(30e-3, 3000, |bench| looks.push(bench.shown(part)));
        let told = looks[0];
        let mut shares: Vec<f32> = looks.iter().map(|shown| shown[TIMER_SHARE]).collect();
        shares.dedup();
        assert_eq!(shares.len(), 1, "what it tells of its share changes from look to look: {shares:?}");
        assert!((f64::from(told[TIMER_SHARE]) - 11.0 / 21.0).abs() < 0.015, "high {} of the time", told[TIMER_SHARE]);
        assert!(looks.iter().all(|shown| (f64::from(shown[TIMER_ROUND]) * 686.0 - 1.0).abs() < 0.03), "a round takes {} s", told[TIMER_ROUND]);
        assert!(looks.iter().any(|shown| shown[0] > 0.5) && looks.iter().any(|shown| shown[0] < 0.5), "the looks found it high and low");
        // Too quick to follow, it says how it divides its time, whatever it is in the
        // moment; slow enough, what it is doing now.
        let mut live = live_of(&bench, part, &pins);
        let says = |live: &PartLive| doing(def("NE555"), live).expect("a 555 says what it does").says;
        live.unit[TIMER_QUICK] = 1.0;
        let switching = format!("Switching: its output is high {:.0} % of the time.", 100.0 * told[TIMER_SHARE]);
        for high in [0.0, 1.0] {
            live.unit[0] = high;
            assert_eq!(says(&live), switching);
        }
        live.unit[TIMER_QUICK] = 0.0;
        live.unit[0] = 1.0;
        assert!(says(&live).starts_with("Output high, at "), "{}", says(&live));
        live.unit[0] = 0.0;
        assert!(says(&live).starts_with("Output low, and DISCH pulls down."), "{}", says(&live));
    }

    #[test]
    fn a_555_gives_one_pulse_of_the_length_of_its_formula() {
        // 10 kΩ and 10 µF: 1.1 x R x C = 110 ms. Its trigger is held low for the first
        // moments by a small capacitor that a resistor then fills.
        let mut rig = Rig::new(2e-3);
        let (plus, ground) = rig.supply(9.0);
        let (part, pins) = rig.unit("NE555");
        let (r, c) = (rig.resistor(10_000.0), rig.capacitor(10e-6));
        let (pull, hold) = (rig.resistor(100_000.0), rig.capacitor(100e-9));
        rig.tie(&[plus, pins[TIMER_VCC], pins[TIMER_RESET], r[0], pull[0]]);
        rig.tie(&[r[1], pins[TIMER_THRES], pins[TIMER_DISCH], c[0]]);
        rig.tie(&[pull[1], pins[TIMER_TRIG], hold[0]]);
        rig.tie(&[c[1], hold[1], pins[TIMER_GND], ground]);
        let mut bench = rig.bench();
        let mut fell = None;
        bench.watch(0.25, 2500, |bench| {
            if fell.is_none() && bench.time() > 2e-3 && bench.shown(part)[0] < 0.5 {
                fell = Some(bench.time());
            }
        });
        let fell = fell.expect("the pulse ends");
        assert!((fell / 0.1099 - 1.0).abs() < 0.02, "the pulse lasted {fell} s");
        // One pulse is not going round: nothing is told of rounds.
        assert_eq!(bench.shown(part)[TIMER_ROUND], 0.0);
        // Afterwards it rests, its capacitor emptied, and says so.
        let live = live_of(&bench, part, &pins);
        assert!(bench.volts(pins[TIMER_THRES]) < 0.3 && bench.volts(pins[TIMER_OUT]) < 0.2);
        assert_eq!(mood(def("NE555"), &PartLive { glow: 0.0, ..live }), Mood::Rests);
    }

    #[test]
    fn a_comparator_says_which_is_higher_and_an_open_collector_needs_its_resistor() {
        let run = |number: &str, plus_volts: f64, pulled_up: bool| {
            let mut rig = Rig::new(1e-3);
            let (plus, ground) = rig.supply(5.0);
            let (part, pins) = rig.unit(number);
            // 2.5 V on IN-, from two equal resistors; what is asked for on IN+, from a
            // source of its own.
            let (upper, lower) = (rig.resistor(10_000.0), rig.resistor(10_000.0));
            let (_, input) = rig.put(PartKind::Battery { volts: plus_volts, ohms: 100.0 });
            rig.tie(&[plus, pins[3], upper[0]]);
            rig.tie(&[upper[1], pins[1], lower[0]]);
            rig.tie(&[input[0], pins[0]]);
            rig.tie(&[ground, pins[4], lower[1], input[1]]);
            if pulled_up {
                let pull = rig.resistor(4700.0);
                rig.tie(&[plus, pull[0]]);
                rig.tie(&[pull[1], pins[2]]);
            } else {
                let meter = rig.put(PartKind::Voltmeter).1;
                rig.tie(&[pins[2], meter[0]]);
                rig.tie(&[meter[1], ground]);
            }
            let mut bench = rig.bench();
            bench.run(3e-3);
            assert_eq!(bench.unsettled(), 0, "{number}");
            (bench.volts(pins[2]), mood(def(number), &live_of(&bench, part, &pins)))
        };
        for number in ["LM393", "LM339", "LM311", "LMV393"] {
            let (out, how) = run(number, 3.0, true);
            assert!(out > 4.9, "{number}: {out} V with IN+ above IN-");
            assert_eq!(how, Mood::Works);
            let (out, how) = run(number, 2.0, true);
            assert!(out < 0.4, "{number}: {out} V with IN+ below IN-");
            assert_eq!(how, Mood::Works);
            // Without the resistor its output cannot go up, and the panel says why.
            let (out, how) = run(number, 3.0, false);
            assert!(out < 1.0, "{number}: {out} V with nothing to pull it up");
            assert_eq!(how, Mood::Wrong, "{number}");
        }
        // One that drives both ways needs no resistor.
        for number in ["TLV3501", "MCP6541"] {
            let (out, _) = run(number, 3.0, false);
            assert!(out > 4.8, "{number}: {out} V");
            let (out, _) = run(number, 2.0, false);
            assert!(out < 0.2, "{number}: {out} V");
        }
    }

    #[test]
    fn a_transformer_a_bridge_and_a_capacitor_make_a_supply() {
        // 220 V into 12 V, rectified, with 1000 µF and 100 Ω: the peak of the winding
        // without much load (about 13.5 V x 1.414), less two diodes.
        let mut rig = Rig::new(2e-3);
        let mains = rig.mains(220.0);
        let (trafo, t) = rig.unit("220/12V 1A");
        let (bridge, b) = rig.unit("W10M");
        let (c, load) = (rig.capacitor(1000e-6), rig.resistor(100.0));
        let ground = rig.put(PartKind::Ground).1;
        rig.tie(&[mains[0], t[0]]);
        rig.tie(&[mains[1], t[1]]);
        rig.tie(&[t[2], b[0]]);
        rig.tie(&[t[3], b[1]]);
        rig.tie(&[b[2], c[0], load[0]]);
        rig.tie(&[b[3], c[1], load[1], ground[0]]);
        let mut bench = rig.bench();
        bench.run(0.25);
        let (mut least, mut most) = (f64::MAX, f64::MIN);
        bench.watch(1.0 / 60.0, 200, |bench| {
            least = least.min(bench.volts(b[2]));
            most = most.max(bench.volts(b[2]));
        });
        assert_eq!(bench.unsettled(), 0);
        assert!(most > 15.0 && most < 18.5, "it charges to {most} V");
        // 0.16 A out of 1000 µF for most of a 120th of a second.
        let ripple = most - least;
        assert!(ripple > 0.6 && ripple < 1.5, "ripple of {ripple} V");
        // The two sides of the transformer are not joined: the mains side floats on its own.
        let trafo_def = def("220/12V 1A");
        let watts = mean_heat(&mut bench, trafo, 1.0 / 60.0);
        let live = PartLive { watts, ..live_of(&bench, trafo, &t) };
        assert!(watts > 0.05 && watts < 1.0, "{watts} W in its wire");
        assert_eq!(mood(trafo_def, &live), Mood::Works);
        // What leaves the plus of the bridge comes in gulps at the peaks: over a whole
        // wave it is what the load takes.
        let (mut sum, mut count) = (0.0, 0usize);
        bench.watch(1.0 / 60.0, 400, |bench| {
            sum += bench.amps(bridge, 2);
            count += 1;
        });
        let mut live = live_of(&bench, bridge, &b);
        live.amps[2] = (sum / count as f64) as f32;
        assert!((f64::from(-live.amps[2]) - most / 100.0).abs() < 0.03, "{} A leaves its plus", -live.amps[2]);
        assert_eq!(mood(def("W10M"), &live), Mood::Works);
    }

    #[test]
    fn a_transformer_gives_its_voltage_at_its_full_load_and_more_without() {
        for (number, tapped) in [("220/12V 1A", false), ("220/24V 1A", false), ("220/6V 500mA", false), ("220/12-0-12V 1A", true)] {
            let Model::Transformer { secondary, amps, .. } = def(number).model else {
                unreachable!();
            };
            for loaded in [true, false] {
                let mut rig = Rig::new(2e-3);
                let mains = rig.mains(220.0);
                let (_, t) = rig.unit(number);
                let load = rig.resistor(if loaded { secondary / amps } else { 1e6 });
                rig.tie(&[mains[0], t[0]]);
                rig.tie(&[mains[1], t[1]]);
                rig.tie(&[t[2], load[0]]);
                rig.tie(&[t[3], load[1]]);
                let mut bench = rig.bench();
                bench.run(0.1);
                let across = rms(&mut bench, 1.0 / 60.0, |bench| bench.volts(t[2]) - bench.volts(t[3]));
                let (ratio, ..) = def(number).windings();
                let wanted = if loaded { secondary } else { 220.0 / ratio };
                assert!((across / wanted - 1.0).abs() < 0.04, "{number}, loaded {loaded}: {across} V for {wanted} V");
                if tapped {
                    // Its middle leg stands half way between the two ends.
                    let half = rms(&mut bench, 1.0 / 60.0, |bench| bench.volts(t[2]) - bench.volts(t[4]));
                    assert!((half / (0.5 * across) - 1.0).abs() < 0.03, "{number}: {half} V on one half");
                }
                assert_eq!(bench.unsettled(), 0);
            }
        }
    }

    #[test]
    fn a_relay_pulls_in_changes_over_and_lets_go() {
        // The coil across a source of its own; a second source, a resistor and the
        // contact in a loop of their own.
        let run = |coil_volts: f64| {
            let mut rig = Rig::new(2e-3);
            let (_, coil) = rig.put(PartKind::Battery { volts: coil_volts, ohms: 0.5 });
            let (part, k) = rig.unit("SRD-05VDC-SL-C");
            let (plus, ground) = rig.supply(9.0);
            let (made, broken) = (rig.resistor(900.0), rig.resistor(450.0));
            rig.tie(&[coil[0], k[0]]);
            rig.tie(&[coil[1], k[1]]);
            rig.tie(&[plus, k[RELAY_COM]]);
            rig.tie(&[k[RELAY_NO], made[0]]);
            rig.tie(&[k[RELAY_NC], broken[0]]);
            rig.tie(&[made[1], broken[1], ground]);
            let mut bench = rig.bench();
            // On its way: it has left the contact it rests on, and has not reached the other.
            bench.run(6e-3);
            let moving = (bench.volts(made[0]), bench.volts(broken[0]), bench.shown(part)[0]);
            bench.run(40e-3);
            let live = live_of(&bench, part, &k);
            (moving, bench.volts(made[0]), bench.volts(broken[0]), mood(def("SRD-05VDC-SL-C"), &live), live.unit[0])
        };
        let (moving, made, broken, how, armature) = run(5.0);
        assert!(moving.0 < 0.01 && moving.1 < 0.01 && moving.2 == 0.5, "on its way: {moving:?}");
        assert!(made > 8.9 && broken < 0.01 && armature == 1.0, "pulled in: {made} V and {broken} V");
        assert_eq!(how, Mood::Works);
        // Three volts are not enough for a coil of five: it stays where it is, and says why.
        let (_, made, broken, how, armature) = run(3.0);
        assert!(made < 0.01 && broken > 8.9 && armature == 0.0, "at rest: {made} V and {broken} V");
        assert_eq!(how, Mood::Wrong);
        let (.., how, _) = run(0.0);
        assert_eq!(how, Mood::Rests);
    }

    #[test]
    fn a_coil_that_is_switched_off_kicks_and_a_diode_tames_it() {
        // A transistor switches the coil of a relay from a square wave. When it opens,
        // the collector leaps far above the supply; with a diode across the coil it rises
        // one diode drop above it and no further.
        let run = |with_diode: bool| {
            let mut rig = Rig::new(2e-3);
            let (plus, ground) = rig.supply(5.0);
            let (part, k) = rig.unit("SRD-05VDC-SL-C");
            let (_, q) = rig.put(PartKind::npn("2N2222A"));
            let base = rig.resistor(1000.0);
            let (_, drive) = rig.put(PartKind::FunctionGen {
                shape: WaveShape::Square,
                amplitude: 2.5,
                offset: 2.5,
                freq: 10.0,
                duty: 0.5,
                ohms: 50.0,
                tone: 1000.0,
                depth: 0.5,
            });
            rig.tie(&[plus, k[0]]);
            rig.tie(&[k[1], q[0]]);
            rig.tie(&[q[2], ground, drive[1]]);
            rig.tie(&[drive[0], base[0]]);
            rig.tie(&[base[1], q[1]]);
            if with_diode {
                let (_, d) = rig.put(PartKind::diode("1N4007"));
                rig.tie(&[d[0], q[0]]);
                rig.tie(&[d[1], plus]);
            }
            let mut bench = rig.bench();
            // The first half of the square wave: the transistor is on, and the relay pulls in.
            bench.run(0.0499);
            let pulled = bench.shown(part)[0] == 1.0;
            // The moment it is switched off, looked at a twentieth of a millionth of a
            // second at a time: the kick is over in less than a thousandth.
            let mut peak = 0.0f64;
            bench.watch(0.0012, 24_000, |bench| peak = peak.max(bench.volts(q[0])));
            bench.run(0.04);
            let released = bench.shown(part)[0] == 0.0;
            assert!(pulled && released, "the relay follows the square wave");
            peak
        };
        let bare = run(false);
        assert!(bare > 40.0, "without a diode the collector reaches {bare} V");
        let tamed = run(true);
        assert!(tamed > 5.3 && tamed < 6.3, "with a diode it reaches {tamed} V");
    }

    #[test]
    fn a_jfet_follows_shockley() {
        // Gate on source: IDSS. With 500 Ω in the source of a 2N5457 (3 mA, -1.5 V) it
        // settles where ID = IDSS x (1 - ID x RS / VP) squared: 1.15 mA.
        let run = |number: &str, source_ohms: f64| {
            let n_channel = matches!(def(number).model, Model::Jfet { n_channel: true, .. });
            let mut rig = Rig::new(1e-3);
            let (plus, ground) = rig.supply(9.0);
            let (rail, zero) = if n_channel { (plus, ground) } else { (ground, plus) };
            let (part, q) = rig.unit(number);
            let (rs, rg) = (rig.resistor(source_ohms.max(0.01)), rig.resistor(1e6));
            rig.tie(&[rail, q[0]]);
            rig.tie(&[q[2], rs[0]]);
            rig.tie(&[rs[1], zero, rg[1]]);
            rig.tie(&[q[1], rg[0]]);
            let mut bench = rig.bench();
            bench.run(3e-3);
            assert_eq!(bench.unsettled(), 0);
            (bench.amps(part, 0).abs(), bench.amps(part, 1).abs(), mood(def(number), &live_of(&bench, part, &q)))
        };
        for def in UNITS {
            let Model::Jfet { idss, pinch, .. } = def.model else {
                continue;
            };
            let (drain, gate, how) = run(def.number, 0.0);
            // A little more than IDSS, as the voltage across it lengthens its channel.
            assert!(drain > idss && drain < 1.12 * idss, "{}: {drain} A for IDSS {idss} A", def.number);
            assert!(gate < 1e-6, "{}: {gate} A into its gate", def.number);
            assert_eq!(how, Mood::Works);
            // Biased by a resistor in its source that drops half its pinch-off voltage at
            // a quarter of IDSS: that is where it settles.
            let ohms = 0.5 * pinch / (0.25 * idss);
            let (drain, ..) = run(def.number, ohms);
            assert!((drain / (0.25 * idss) - 1.0).abs() < 0.08, "{}: {drain} A with {ohms} Ω in its source", def.number);
        }
    }

    #[test]
    fn a_microphone_gives_what_its_sheet_says_and_a_clap_ends_by_itself() {
        // As its sheet tests it: 3 V through 2.2 kΩ.
        let number = "CMA-4544PF-W";
        let mut rig = Rig::new(1e-3);
        let (plus, ground) = rig.supply(3.0);
        let (part, mic) = rig.unit(number);
        let load = rig.resistor(2200.0);
        rig.tie(&[plus, load[0]]);
        rig.tie(&[load[1], mic[0]]);
        rig.tie(&[mic[1], ground]);
        let mut bench = rig.bench();
        bench.run(5e-3);
        // It takes its 0.3 mA, and a little more for the voltage across it: 0.66 V
        // and a little more are lost in the resistor.
        let rest = bench.volts(mic[0]);
        assert!((rest - (3.0 - 0.3e-3 * 2200.0)).abs() < 0.03, "at rest its plus leg stands at {rest} V");
        assert_eq!(mood(def(number), &live_of(&bench, part, &mic)), Mood::Rests);

        // What rides on its plus leg, as a meter set to AC reads it.
        let heard = |bench: &mut Bench, seconds: f64| {
            let mut samples = Vec::new();
            bench.watch(seconds, 400, |bench| samples.push(bench.volts(mic[0])));
            let mean = samples.iter().sum::<f64>() / samples.len() as f64;
            (samples.iter().map(|volts| (volts - mean).powi(2)).sum::<f64>() / samples.len() as f64).sqrt()
        };
        // A pascal of sound at 1 kHz is 94 dB: its sheet says 6.3 mV for that.
        bench.set_unit(part, &[94.0, 1000.0, 0.0]);
        bench.run(2e-3);
        let signal = heard(&mut bench, 10e-3);
        assert!((signal / 6.3e-3 - 1.0).abs() < 0.05, "for a pascal it gives {signal} V");
        assert_eq!(mood(def(number), &live_of(&bench, part, &mic)), Mood::Works);
        assert_eq!(bench.shown(part)[MIC_HEARS], 94.0);
        // Twenty decibels less are a tenth of that.
        bench.set_unit(part, &[74.0, 1000.0, 0.0]);
        bench.run(2e-3);
        let quieter = heard(&mut bench, 10e-3);
        assert!((quieter / 0.63e-3 - 1.0).abs() < 0.05, "for a tenth of a pascal it gives {quieter} V");

        // Silence, then a clap: a burst that ends by itself, and silence again.
        bench.set_unit(part, &[0.0, 1000.0, 0.0]);
        bench.run(5e-3);
        let silent = heard(&mut bench, 5e-3);
        assert!(silent < 1e-6, "in silence it gives {silent} V");
        bench.set_unit(part, &[0.0, 1000.0, 1.0]);
        let clap = heard(&mut bench, 0.75 * CLAP_SECONDS);
        let loud = 6.3e-3 * pascals(CLAP_DB);
        assert!((clap / loud - 1.0).abs() < 0.1, "a clap gives {clap} V, and {loud} V were expected");
        bench.run(CLAP_SECONDS);
        let after = heard(&mut bench, 5e-3);
        assert!(after < 1e-6, "after the clap it still gives {after} V");
        assert_eq!(bench.shown(part)[MIC_HEARS], 0.0);
        assert_eq!(bench.unsettled(), 0);
    }

    #[test]
    fn a_darlington_switches_an_ampere_from_a_pin() {
        // A pin of a board gives 5 V through 1 kΩ: 3.7 mA into the base. The load is 12 Ω
        // on 12 V: an ampere, which a single small transistor would need 10 mA for.
        for def in UNITS {
            let Model::Darlington { npn, amps, gain, .. } = def.model else {
                continue;
            };
            let load_amps = (0.5 * amps).min(1.0);
            let run = |driven: bool| {
                let mut rig = Rig::new(1e-3);
                let (plus, ground) = rig.supply(12.0);
                let (rail, zero) = if npn { (plus, ground) } else { (ground, plus) };
                let (part, q) = rig.unit(def.number);
                let load = rig.resistor(12.0 / load_amps);
                let base = rig.resistor(1000.0);
                let (_, drive) = rig.put(PartKind::Battery { volts: if driven { 5.0 } else { 0.0 }, ohms: 25.0 });
                rig.tie(&[rail, load[0]]);
                rig.tie(&[load[1], q[0]]);
                rig.tie(&[q[2], zero]);
                rig.tie(&[q[1], base[0]]);
                // The source that drives it stands on the same rail as its emitter.
                let (near, far) = if npn { (drive[1], drive[0]) } else { (drive[0], drive[1]) };
                rig.tie(&[near, zero]);
                rig.tie(&[far, base[1]]);
                let mut bench = rig.bench();
                bench.run(3e-3);
                assert_eq!(bench.unsettled(), 0, "{}", def.number);
                let across = (bench.volts(q[0]) - bench.volts(q[2])).abs();
                (bench.amps(part, 0).abs(), bench.amps(part, 1).abs(), across, mood(def, &live_of(&bench, part, &q)))
            };
            let (collector, base, across, how) = run(true);
            assert!(collector > 0.85 * load_amps, "{}: {collector} A of {load_amps} A", def.number);
            assert!(across > 0.6 && across < 1.6, "{}: {across} V left across it", def.number);
            assert!(base > 2.5e-3 && base < 4.2e-3, "{}: {base} A into its base", def.number);
            // It is driven harder than it needs: its own gain is far above what is asked of it.
            assert!(gain > 3.0 * collector / base, "{}", def.number);
            assert_eq!(how, Mood::Works, "{}", def.number);
            let (collector, .., how) = run(false);
            assert!(collector < 1e-5, "{}: {collector} A while it is off", def.number);
            assert_eq!(how, Mood::Rests, "{}", def.number);
        }
    }

    #[test]
    fn a_thyristor_stays_on_after_its_gate_has_gone_if_enough_flows() {
        // The gate gets a pulse through a capacitor when the supply comes on, and then
        // nothing. With 19 mA through it a BT151 stays on; with 2 mA it lets go.
        let run = |load_ohms: f64| {
            let mut rig = Rig::new(1e-3);
            let (plus, ground) = rig.supply(9.0);
            let (part, q) = rig.unit("BT151-500R");
            let (load, gate, pulse) = (rig.resistor(load_ohms), rig.resistor(1000.0), rig.capacitor(1e-6));
            rig.tie(&[plus, load[0], pulse[0]]);
            rig.tie(&[load[1], q[0]]);
            rig.tie(&[pulse[1], gate[0]]);
            rig.tie(&[gate[1], q[2]]);
            rig.tie(&[q[1], ground]);
            let mut bench = rig.bench();
            bench.run(0.3e-3);
            let fired = bench.shown(part)[0] > 0.5;
            bench.run(60e-3);
            let live = live_of(&bench, part, &q);
            (fired, bench.amps(part, 0), bench.amps(part, 2).abs(), live.unit[0] > 0.5, mood(def("BT151-500R"), &live))
        };
        let (fired, through, gate, on, how) = run(470.0);
        assert!(fired && on, "it fires and stays on");
        assert!(gate < 1e-5, "its gate has nothing left: {gate} A");
        assert!((through - (9.0 - 1.0) / 470.0).abs() < 1.5e-3, "{through} A through it");
        assert_eq!(how, Mood::Works);
        let (fired, through, _, on, how) = run(4700.0);
        assert!(fired && !on && through.abs() < 1e-4, "it fires, and lets go: {through} A");
        assert_eq!(how, Mood::Rests);
    }

    #[test]
    fn a_triac_fired_through_a_diac_dims_a_lamp() {
        // The mains, a load, and a TRIAC; a resistor fills a capacitor, and when that
        // reaches the voltage of the DIAC it is dumped into the gate. The larger the
        // resistor, the later in each half wave, and the less the load gets.
        let run = |ohms: f64| {
            let mut rig = Rig::new(1e-3);
            let mains = rig.mains(220.0);
            let ground = rig.put(PartKind::Ground).1;
            let load = rig.resistor(1000.0);
            let (triac, q) = rig.unit("BT136-600E");
            let (diac, d) = rig.unit("DB3");
            let (r, c) = (rig.resistor(ohms), rig.capacitor(100e-9));
            rig.tie(&[mains[0], load[0]]);
            rig.tie(&[load[1], q[0], r[0]]);
            rig.tie(&[r[1], c[0], d[0]]);
            rig.tie(&[d[1], q[2]]);
            rig.tie(&[mains[1], q[1], c[1], ground[0]]);
            let mut bench = rig.bench();
            bench.run(2.0 / 60.0);
            let (mut sum, mut count, mut up, mut down) = (0.0, 0usize, false, false);
            let mut fired = false;
            bench.watch(3.0 / 60.0, 3000, |bench| {
                let across = bench.volts(load[0]) - bench.volts(load[1]);
                sum += across * across;
                count += 1;
                up |= across > 50.0;
                down |= across < -50.0;
                fired |= bench.shown(diac)[0] > 0.5 || bench.shown(triac)[0] > 0.5;
            });
            assert!(fired, "with {ohms} Ω nothing fires");
            assert!(up && down, "with {ohms} Ω it conducts one way only");
            (sum / count as f64).sqrt()
        };
        // Turned from one end to the other, the knob of a dimmer: each step leaves less.
        let across: Vec<f64> = [22_000.0, 47_000.0, 100_000.0, 150_000.0, 220_000.0].into_iter().map(run).collect();
        assert!(across.windows(2).all(|pair| pair[1] < pair[0] - 3.0), "{across:?}");
        assert!(across[0] > 205.0 && across[0] < 219.5, "nearly all of the 220 V with 22 kΩ: {} V", across[0]);
        assert!(across[4] > 60.0 && across[4] < 140.0, "less than half the power with 220 kΩ: {} V", across[4]);
    }

    #[test]
    fn a_dimmer_says_the_same_of_itself_at_every_look() {
        // The lamp dimmer that comes with Kislap, on the mains: its TRIAC is on for a part
        // of every half wave, its DIAC for a moment of each, and its filament is a little
        // hotter and a little cooler a hundred and twenty times a second. Looked at in
        // any moment each is something else; what they tell of themselves, and what is
        // said of them, is how they are over a wave, and stays as it is.
        let dimmer = |ohms: f64| {
            let mut rig = Rig::new(5e-3);
            let mains = rig.mains(220.0);
            let ground = rig.put(PartKind::Ground).1;
            let (lamp, la) = rig.unit("220V 40W");
            let (triac, q) = rig.unit("BT136-600E");
            let (diac, d) = rig.unit("DB3");
            let (r, c) = (rig.resistor(ohms), rig.capacitor(100e-9));
            rig.tie(&[mains[0], la[0]]);
            rig.tie(&[la[1], q[0], r[0]]);
            rig.tie(&[r[1], c[0], d[0]]);
            rig.tie(&[d[1], q[2]]);
            rig.tie(&[mains[1], q[1], c[1], ground[0]]);
            let mut bench = rig.bench();
            // The filament takes a while to be as warm as it is going to be.
            bench.run(1.5);
            // Looked at as the application looks: a frame at a time, no two frames quite
            // as long, and none of them a whole number of half waves.
            let mut looks = Vec::new();
            for look in 0..240 {
                bench.run(0.0151 + 0.0007 * f64::from(look % 5));
                let says = |part: PartId, pins: &[P], number: &str| doing(def(number), &live_of(&bench, part, pins)).expect("it says what it does").says;
                looks.push((
                    bench.shown(triac),
                    bench.shown(lamp),
                    bench.shown(diac),
                    [says(triac, &q, "BT136-600E"), says(lamp, &la, "220V 40W"), says(diac, &d, "DB3")],
                ));
            }
            looks
        };
        let looks = dimmer(100_000.0);
        // In the moment: on and off, brighter and less bright.
        assert!(looks.iter().any(|look| look.0[0] > 0.5) && looks.iter().any(|look| look.0[0] < 0.5), "the looks found the TRIAC on and off");
        let lights: Vec<f32> = looks.iter().map(|look| look.1[0]).collect();
        let (least, most) = lights.iter().fold((f32::MAX, f32::MIN), |(least, most), light| (least.min(*light), most.max(*light)));
        assert!(most - least > 0.02, "the filament does not flicker: its light is from {least} to {most}");
        // What is told: one figure each, from a firing every half wave of 60 Hz. One of
        // them may settle on its neighbour while it is looked at, once; none goes to and
        // fro, which is what a figure made of looks does: as many figures as looks.
        let told = looks.last().expect("it was looked at");
        for (what, figures) in [
            ("the share of the TRIAC", looks.iter().map(|look| look.0[LATCH_SHARE]).collect::<Vec<f32>>()),
            ("the light of the lamp", looks.iter().map(|look| look.1[LAMP_LIGHT]).collect()),
            ("the power of the lamp", looks.iter().map(|look| look.1[LAMP_POWER]).collect()),
            ("the resistance of the lamp", looks.iter().map(|look| look.1[LAMP_OHMS]).collect()),
        ] {
            let mut different = figures.clone();
            different.dedup();
            assert!(different.len() <= 2, "{what} changes from look to look: {different:?}");
        }
        assert!(looks.iter().all(|look| (f64::from(look.0[LATCH_ROUND]) * 120.0 - 1.0).abs() < 0.02), "a round of the TRIAC takes {} s", told.0[LATCH_ROUND]);
        assert!(looks.iter().all(|look| (f64::from(look.2[LATCH_ROUND]) * 120.0 - 1.0).abs() < 0.02), "a round of the DIAC takes {} s", told.2[LATCH_ROUND]);
        assert!(told.0[LATCH_SHARE] > 0.3 && told.0[LATCH_SHARE] < 0.9, "the TRIAC is on {} of the time", told.0[LATCH_SHARE]);
        // The mean of the light lies within what it is from moment to moment.
        assert!(told.1[LAMP_LIGHT] > least && told.1[LAMP_LIGHT] < most, "{} of its light, between {least} and {most}", told.1[LAMP_LIGHT]);
        // And what is said, which is those figures in words.
        let mut said: Vec<&[String; 3]> = looks.iter().map(|look| &look.3).collect();
        said.dedup();
        assert!(said.len() <= 2, "what is said changes from look to look: {said:?}");
        assert_eq!(
            told.3,
            [
                format!("Conducting {:.0} % of the time: each half wave it is on from its trigger until the current is next nothing.", 100.0 * told.0[LATCH_SHARE]),
                format!("Glowing with {:.0} % of its light.", 100.0 * told.1[LAMP_LIGHT]),
                "Breaking over: each time the voltage across it reaches its own it conducts for a moment.".to_owned(),
            ]
        );
        // Fired later, it is on for less of the time, and the lamp has less light.
        let later = dimmer(180_000.0);
        let later = later.last().expect("it was looked at");
        assert!(later.0[LATCH_SHARE] < told.0[LATCH_SHARE] - 0.05, "{} and {} of the time", later.0[LATCH_SHARE], told.0[LATCH_SHARE]);
        assert!(later.1[LAMP_LIGHT] < told.1[LAMP_LIGHT] - 0.05, "{} and {} of its light", later.1[LAMP_LIGHT], told.1[LAMP_LIGHT]);
        eprintln!(
            "the dimmer: on {} of the time and {} of its light, then {} and {}; the light of a moment from {least} to {most}",
            told.0[LATCH_SHARE], told.1[LAMP_LIGHT], later.0[LATCH_SHARE], later.1[LAMP_LIGHT]
        );
    }

    #[test]
    fn an_optocoupler_carries_a_signal_between_two_circuits_that_do_not_touch() {
        let run = |lit: bool| {
            let mut rig = Rig::new(1e-3);
            // One side with its own source and ground; the other with a source of its
            // own and nothing in common with the first.
            let (plus, ground) = rig.supply(if lit { 5.0 } else { 0.0 });
            let (part, u) = rig.unit("PC817");
            let lamp = rig.resistor(330.0);
            let (_, far) = rig.put(PartKind::Battery { volts: 12.0, ohms: 0.1 });
            let pull = rig.resistor(10_000.0);
            rig.tie(&[plus, lamp[0]]);
            rig.tie(&[lamp[1], u[0]]);
            rig.tie(&[u[1], ground]);
            rig.tie(&[far[0], pull[0]]);
            rig.tie(&[pull[1], u[2]]);
            rig.tie(&[u[3], far[1]]);
            let mut bench = rig.bench();
            bench.run(3e-3);
            assert_eq!(bench.unsettled(), 0);
            (bench.volts(u[2]) - bench.volts(u[3]), bench.amps(part, 0), mood(def("PC817"), &live_of(&bench, part, &u)))
        };
        let (across, lamp, how) = run(true);
        assert!((lamp - 0.0115).abs() < 0.001, "{lamp} A through its LED");
        assert!(across < 0.4, "its transistor is on: {across} V across it");
        assert_eq!(how, Mood::Works);
        let (across, _, how) = run(false);
        assert!(across > 11.9, "its transistor is off: {across} V across it");
        assert_eq!(how, Mood::Rests);
    }

    #[test]
    fn a_lamp_rushes_when_cold_and_settles_when_hot() {
        let run = |supply: f64| {
            let mut rig = Rig::new(2e-3);
            let (plus, ground) = rig.supply(supply);
            let (part, lamp) = rig.unit("6V 0.3A");
            rig.tie(&[plus, lamp[0]]);
            rig.tie(&[lamp[1], ground]);
            let mut bench = rig.bench();
            bench.run(0.2e-3);
            let first = bench.amps(part, 0);
            bench.run(0.6);
            let live = live_of(&bench, part, &lamp);
            (first, bench.amps(part, 0), live.unit[0], mood(def("6V 0.3A"), &live))
        };
        let (first, settled, light, how) = run(6.0);
        assert!(first > 2.0, "cold, it takes {first} A");
        assert!((settled / 0.3 - 1.0).abs() < 0.05, "hot, it takes {settled} A");
        assert!((light - 1.0).abs() < 0.12 && how == Mood::Works, "it gives {light} of its light");
        // At half its voltage it takes more than half its current, and gives little light.
        let (_, settled, light, _) = run(3.0);
        assert!(settled > 0.19 && settled < 0.22, "at 3 V it takes {settled} A");
        assert!(light > 0.03 && light < 0.2, "at 3 V it gives {light} of its light");
        // At twice its voltage it is told that it will not last.
        let (.., how) = run(12.0);
        assert_eq!(how, Mood::Wrong);
    }

    /// A motor on a battery of this voltage through a switch, with this on its shaft, after
    /// it has run for `seconds`: the bench, the motor, its pins and the switch.
    fn motor_rig(number: &str, supply: f64, set: &[f64], seconds: f64) -> (Bench, PartId, Vec<P>, PartId) {
        let mut rig = Rig::new(1e-3);
        // A battery that gives what the motor takes held still without sagging.
        let (_, battery) = rig.put(PartKind::Battery { volts: supply, ohms: 1e-4 });
        let ground = rig.put(PartKind::Ground).1;
        let (switch, s) = rig.put(PartKind::Switch { closed: true });
        let (part, m) = rig.unit(number);
        if let Some(PartKind::Unit { set: held, .. }) = rig.doc.part_mut(part).map(|part| &mut part.kind) {
            *held = set.to_vec();
        }
        rig.tie(&[battery[0], s[0]]);
        rig.tie(&[s[1], m[0]]);
        rig.tie(&[m[1], battery[1], ground[0]]);
        let mut bench = rig.bench();
        bench.run(seconds);
        (bench, part, m, switch)
    }

    #[test]
    fn a_motor_runs_at_the_figures_it_is_sold_with() {
        for number in ["130", "TT 1:48", "TT 1:120", "N20 1:30", "N20 1:100", "N20 1:298"] {
            let Model::Motor { volts, rpm, idle, stall, torque, ratio } = def(number).model else {
                panic!("{number} is not a motor");
            };
            let spec = def(number).motor();
            let says = |bench: &Bench, part: PartId, pins: &[P]| doing(def(number), &live_of(bench, part, pins)).expect("a motor says what it does");
            // With nothing on its shaft: its free speed, and what it takes for that.
            let (bench, part, pins, _) = motor_rig(number, volts, &[], 0.6);
            let shown = bench.shown(part);
            assert!((f64::from(shown[MOTOR_NOW]) - 1.0).abs() < 0.01, "{number} free: {} of its speed", shown[MOTOR_NOW]);
            assert!((bench.amps(part, 0) / idle - 1.0).abs() < 0.02, "{number} free: it takes {} A, and is sold with {idle} A", bench.amps(part, 0));
            assert_eq!((shown[MOTOR_SPEED], shown[MOTOR_HELD], shown[MOTOR_STILL]), (1.0, 0.0, 0.0), "{number}");
            let free = says(&bench, part, &pins);
            assert_eq!(free.mood, Mood::Works, "{number}");
            assert!(free.says.starts_with(&format!("Turning at {rpm:.0} rpm, which is 100 % of what it does on")), "{number}: {}", free.says);
            // Free, little of what it takes becomes heat; and its shaft has gone round.
            assert!(bench.heat(part) < volts * idle, "{number} free: {} W of heat", bench.heat(part));
            assert!((0.0..std::f32::consts::TAU).contains(&shown[MOTOR_ANGLE]), "{number}: its shaft is at {}", shown[MOTOR_ANGLE]);
            // Held still: its voltage over its winding, and all of it heat.
            let (bench, part, pins, _) = motor_rig(number, volts, &[0.0, 1.0], 0.3);
            // (The switch of the rig is a hundredth of an ohm, which a small winding feels.)
            assert!((bench.amps(part, 0) / stall - 1.0).abs() < 0.015, "{number} held: it takes {} A, and is sold with {stall} A", bench.amps(part, 0));
            assert!((bench.heat(part) / (volts * stall) - 1.0).abs() < 0.03, "{number} held: {} W of heat", bench.heat(part));
            assert_eq!((bench.shown(part)[MOTOR_NOW], bench.shown(part)[MOTOR_HELD]), (0.0, 1.0), "{number}");
            let held = says(&bench, part, &pins);
            assert!(held.mood == Mood::Wrong && held.says.starts_with("Held still: it takes "), "{number}: {}", held.says);
            // The first moment after it is switched on is the same thing: it does not turn yet.
            let (bench, part, ..) = motor_rig(number, volts, &[], 1.5e-3);
            assert!(bench.amps(part, 0) > 0.75 * stall, "{number}: {} A at the start", bench.amps(part, 0));
            // Half of what stalls it on its shaft: it slows down until the current makes that
            // torque, which a sum by hand gives too.
            let (bench, part, ..) = motor_rig(number, volts, &[0.5], 0.8);
            let takes = spec.rub + 0.5 * spec.most;
            let generated = (volts / spec.ohms - takes) / (1.0 / spec.ohms + 1.0 / spec.drag_ohms);
            let now = f64::from(bench.shown(part)[MOTOR_NOW]);
            assert!((now - generated / spec.free).abs() < 0.01, "{number} with half its load: {now} of its speed, and {} by hand", generated / spec.free);
            assert!(now > 0.4 && now < 0.6, "{number} with half its load: {now} of its speed");
            // All of it: it does not start, and says what it would take.
            let (bench, part, pins, _) = motor_rig(number, volts, &[1.0], 0.3);
            assert_eq!(bench.shown(part)[MOTOR_STILL], 1.0, "{number} with all its load");
            let stuck = says(&bench, part, &pins);
            assert!(stuck.mood == Mood::Wrong && stuck.says.starts_with("Not turning: "), "{number}: {}", stuck.says);
            // The other way round, it turns backwards as fast.
            let (bench, part, pins, _) = motor_rig(number, -volts, &[], 0.6);
            assert!((f64::from(bench.shown(part)[MOTOR_NOW]) + 1.0).abs() < 0.01, "{number} backwards: {}", bench.shown(part)[MOTOR_NOW]);
            assert!(says(&bench, part, &pins).says.starts_with("Turning backwards at "), "{number}");
            // On too little to overcome what rubs, it stands still and hums.
            let (bench, part, pins, _) = motor_rig(number, 0.9 * spec.rub * spec.ohms, &[], 0.3);
            assert_eq!(bench.shown(part)[MOTOR_STILL], 1.0, "{number} on too little");
            assert!(says(&bench, part, &pins).says.starts_with("Not turning: "), "{number}");
            // Switched off, it runs out and comes to rest, and stays there.
            let (mut bench, part, pins, switch) = motor_rig(number, volts, &[], 0.6);
            bench.change(switch, &PartKind::Switch { closed: false });
            bench.run(0.01);
            let running_out = f64::from(bench.shown(part)[MOTOR_NOW]);
            assert!(running_out > 0.05 && running_out < 0.99, "{number}: a hundredth of a second after it is switched off it turns at {running_out}");
            bench.run(1.5);
            assert_eq!((bench.shown(part)[MOTOR_NOW], bench.shown(part)[MOTOR_STILL]), (0.0, 1.0), "{number} switched off");
            assert_eq!(says(&bench, part, &pins).mood, Mood::Rests, "{number} switched off");
            // What its figures say of its push is what the solver's motor has, to the gears.
            let pushes = spec.passes * spec.constant * spec.most * ratio;
            assert!((pushes / torque - 1.0).abs() < 1e-9 && spec.passes > 0.15 && spec.passes <= 1.0, "{number}: {pushes} N·m, and {} of it passes", spec.passes);
        }
    }

    #[test]
    fn a_fuse_is_a_little_resistance_until_it_goes() {
        let mut rig = Rig::new(1e-3);
        let (plus, ground) = rig.supply(9.0);
        let (part, fuse) = rig.unit("F1A");
        let load = rig.resistor(18.0);
        rig.tie(&[plus, fuse[0]]);
        rig.tie(&[fuse[1], load[0]]);
        rig.tie(&[load[1], ground]);
        let mut bench = rig.bench();
        bench.run(2e-3);
        let live = live_of(&bench, part, &fuse);
        assert!((bench.amps(part, 0) - 9.0 / 18.2).abs() < 0.01);
        assert_eq!(mood(def("F1A"), &live), Mood::Works);
        // Blown, it is out of the circuit.
        rig.doc.parts.iter_mut().find(|other| other.id == part).unwrap().burnt = true;
        let mut bench = rig.bench();
        bench.run(2e-3);
        assert!(bench.volts(load[0]).abs() < 1e-3);
    }

    /// A driver with the supply of its motors, a board's 5 V for its logic and for what
    /// tells it, something between the two ends of its first motor, and a switch from
    /// 5 V to each of its inputs with a resistor that holds the input down while the
    /// switch is open. `closed` says which of those switches are closed, by the names of
    /// the pins. Gives back the bench, the part, its pins, what is between the ends of the
    /// motor, and the switch of each input by the name of its pin.
    struct Driven {
        bench: Bench,
        part: PartId,
        pins: Vec<P>,
        load: PartId,
        switches: Vec<(&'static str, PartId)>,
    }

    fn driven(number: &str, motors: f64, load: PartKind, closed: &[&str]) -> Driven {
        let Model::Driver { chip } = def(number).model else {
            panic!("{number} is not a driver");
        };
        let (spec, at) = (chip.spec(), chip.pins());
        let mut rig = Rig::new(1e-3);
        let (_, battery) = rig.put(PartKind::Battery { volts: motors, ohms: 1e-4 });
        let (_, board) = rig.put(PartKind::Battery { volts: 5.0, ohms: 1e-3 });
        let ground = rig.put(PartKind::Ground).1;
        let (part, pins) = rig.unit(number);
        rig.tie(&[battery[0], pins[at.motors]]);
        rig.tie(&[ground[0], battery[1], board[1], pins[at.ground]]);
        if let (Logic::Pin, Some(logic)) = (spec.logic, at.logic) {
            rig.tie(&[board[0], pins[logic]]);
        }
        let (load, ends) = rig.put(load);
        rig.tie(&[pins[at.out[0]], ends[0]]);
        rig.tie(&[pins[at.out[1]], ends[1]]);
        let mut switches = Vec::new();
        for input in at.ins.into_iter().flatten().chain([at.wake]).flatten() {
            let name = def(number).pins()[input].name;
            let (switch, s) = rig.put(PartKind::Switch { closed: closed.contains(&name) });
            let down = rig.resistor(1000.0);
            rig.tie(&[board[0], s[0]]);
            rig.tie(&[s[1], pins[input], down[0]]);
            rig.tie(&[down[1], ground[0]]);
            switches.push((name, switch));
        }
        Driven {
            bench: rig.bench(),
            part,
            pins,
            load,
            switches,
        }
    }

    impl Driven {
        fn throw(&mut self, name: &str, closed: bool) {
            let switch = self.switches.iter().find(|(pin, _)| *pin == name).unwrap_or_else(|| panic!("no input {name}")).1;
            self.bench.change(switch, &PartKind::Switch { closed });
        }

        fn says(&self, number: &str) -> Doing {
            doing(def(number), &live_of(&self.bench, self.part, &self.pins)).expect("a driver says what it does")
        }
    }

    /// The inputs that drive the first motor of a driver one way, and the other way.
    fn one_way(number: &str) -> (Vec<&'static str>, Vec<&'static str>) {
        match number {
            "L298N module" => (vec!["ENA", "IN1"], vec!["ENA", "IN2"]),
            "L293D" => (vec!["EN1", "IN1"], vec!["EN1", "IN2"]),
            "TB6612FNG" => (vec!["STBY", "PWMA", "AIN1"], vec!["STBY", "PWMA", "AIN2"]),
            "DRV8833" => (vec!["SLP", "AIN1"], vec!["SLP", "AIN2"]),
            _ => (vec!["IN1"], vec!["IN2"]),
        }
    }

    const DRIVERS: [&str; 5] = ["L298N module", "L293D", "TB6612FNG", "DRV8833", "MX1508"];

    /// What each driver keeps of the supply for itself is what its datasheet says: the
    /// figures here are the datasheets', not the catalogue's.
    #[test]
    fn a_driver_keeps_what_its_datasheet_says() {
        // The driver, the supply of its motors, the current, and the volts it keeps.
        let sheets = [
            ("L298N module", 12.0, 1.0, 1.35 + 1.2),
            ("L298N module", 12.0, 2.0, 2.0 + 1.7),
            ("L293D", 12.0, 0.6, 1.4 + 1.2),
            ("TB6612FNG", 6.0, 1.0, 0.5),
            ("DRV8833", 6.0, 1.0, 0.36),
            ("MX1508", 6.5, 1.5, 1.5 * 0.36),
        ];
        for (number, motors, amps, keeps) in sheets {
            let ohms = (motors - keeps) / amps;
            let load = PartKind::Resistor { ohms, watts: 50.0, make: Default::default() };
            let (forwards, backwards) = one_way(number);
            for (inputs, way) in [(&forwards, 1.0), (&backwards, -1.0)] {
                let mut rig = driven(number, motors, load.clone(), inputs);
                rig.bench.run(5e-3);
                let Model::Driver { chip } = def(number).model else { unreachable!() };
                let at = chip.pins();
                let across = rig.bench.volts(rig.pins[at.out[0]]) - rig.bench.volts(rig.pins[at.out[1]]);
                let through = rig.bench.amps(rig.load, 0);
                assert!((through * way / amps - 1.0).abs() < 0.01, "{number}: {through} A through its motor, for {amps} A");
                assert!((motors - across * way - keeps).abs() < 0.03, "{number} at {amps} A keeps {} V, and its datasheet says {keeps} V", motors - across * way);
                let does = rig.bench.shown(rig.part)[DRIVER_DOES[0]];
                assert_eq!(does, if way > 0.0 { DRIVER_ONE_WAY } else { DRIVER_OTHER_WAY }, "{number}");
                // And it says so, and that its second bridge is off.
                let says = rig.says(number);
                assert_eq!(says.mood, Mood::Works, "{number}: {}", says.says);
                assert!(says.says.contains(" to the supply and ") && says.says.contains("B: off, for "), "{number}: {}", says.says);
                // What it keeps, it turns into heat, with the little it draws for itself.
                let heat = rig.bench.heat(rig.part);
                assert!(heat > 0.98 * keeps * amps && heat < keeps * amps + 0.6, "{number}: {heat} W of heat, and it keeps {} W", keeps * amps);
            }
        }
        // The second bridge of the MX1508 is the weaker one.
        let Model::Driver { chip } = def("MX1508").model else { unreachable!() };
        assert!((chip.spec().keeps(1, 0.8) - 0.8 * 0.47).abs() < 1e-9 && (chip.spec().keeps(0, 1.5) - 1.5 * 0.36).abs() < 1e-9);
    }

    /// Every driver turns a motor one way and the other, brakes it, and lets it go; and a
    /// motor that is braked stands sooner than one that is let go.
    #[test]
    fn a_driver_turns_a_motor_both_ways_brakes_it_and_lets_it_go() {
        for number in DRIVERS {
            let (forwards, backwards) = one_way(number);
            let supply = if number.starts_with('L') { 9.0 } else { 6.0 };
            let mut rig = driven(number, supply, PartKind::unit("TT 1:48"), &forwards);
            rig.bench.run(0.5);
            let speed = |rig: &Driven| f64::from(rig.bench.shown(rig.load)[MOTOR_NOW]);
            let ran = speed(&rig);
            assert!(ran > 0.6, "{number}: its motor turns at {ran} of its speed");
            // The other way: the first input low, the second high.
            let (first, second) = (*forwards.last().unwrap(), *backwards.last().unwrap());
            rig.throw(first, false);
            rig.throw(second, true);
            rig.bench.run(0.6);
            assert!((speed(&rig) + ran).abs() < 0.03, "{number}: backwards it turns at {}, forwards at {ran}", speed(&rig));
            // Braked: both ends of the motor on the same rail.
            rig.throw(first, true);
            rig.bench.run(1e-3);
            let does = rig.bench.shown(rig.part)[DRIVER_DOES[0]];
            assert!(does == DRIVER_BRAKES || does == DRIVER_BRAKES_HIGH, "{number}: with both inputs high it does {does}");
            rig.bench.run(0.03);
            let braked = speed(&rig).abs();
            assert!(rig.says(number).says.contains("which brakes it"), "{number}: {}", rig.says(number).says);
            // Let go from the same speed: it runs on for longer.
            let mut rig = driven(number, supply, PartKind::unit("TT 1:48"), &backwards);
            rig.bench.run(0.6);
            let enable = match number {
                "L298N module" => Some("ENA"),
                "L293D" => Some("EN1"),
                _ => None,
            };
            match enable {
                Some(enable) => rig.throw(enable, false),
                None => rig.throw(second, false),
            }
            rig.bench.run(1e-3);
            assert_eq!(rig.bench.shown(rig.part)[DRIVER_DOES[0]], DRIVER_OFF, "{number}");
            rig.bench.run(0.03);
            let free = speed(&rig).abs();
            assert!(braked < 0.75 * free && free > 0.05, "{number}: braked it turns at {braked} after 30 ms, let go at {free}");
            assert_eq!(rig.says(number).mood, Mood::Rests, "{number}: {}", rig.says(number).says);
            rig.bench.run(1.5);
            assert_eq!(rig.bench.shown(rig.load)[MOTOR_STILL], 1.0, "{number}: its motor never comes to rest");
        }
    }

    /// What a driver needs before it does anything, and what it says while it lacks it:
    /// the red board 7 V for its regulator, a TB6612FNG its STBY high, and an MX1508 an
    /// input that reaches three fifths of its supply.
    #[test]
    fn a_driver_says_what_it_lacks() {
        let motor = || PartKind::unit("TT 1:48");
        let speed = |rig: &Driven| f64::from(rig.bench.shown(rig.load)[MOTOR_NOW]);
        // The red board on 6 V: its regulator gives too little for its logic.
        let mut rig = driven("L298N module", 6.0, motor(), &["ENA", "IN1"]);
        rig.bench.run(0.2);
        assert_eq!((speed(&rig), rig.bench.shown(rig.part)[DRIVER_AWAKE]), (0.0, 0.0));
        let says = rig.says("L298N module");
        assert!(says.mood == Mood::Wrong && says.says.starts_with("Its 5V is at ") && says.says.contains("needs 7 V or more at 12V"), "{}", says.says);
        // On 7.5 V it works, and gives 5 V out at its pin.
        let mut rig = driven("L298N module", 7.5, motor(), &["ENA", "IN1"]);
        rig.bench.run(0.3);
        assert!(speed(&rig) > 0.7 && (rig.bench.volts(rig.pins[11]) - 5.0).abs() < 0.05, "{} of its speed, {} V at 5V", speed(&rig), rig.bench.volts(rig.pins[11]));
        // With nothing at all it says where its supply goes.
        let mut rig = driven("L298N module", 0.0, motor(), &["ENA", "IN1"]);
        rig.bench.run(0.01);
        assert!(rig.says("L298N module").says.starts_with("No supply: "), "{}", rig.says("L298N module").says);

        // A TB6612FNG with STBY low sleeps, whatever its inputs say; high, it wakes.
        let mut rig = driven("TB6612FNG", 6.0, motor(), &["PWMA", "AIN1"]);
        rig.bench.run(0.2);
        assert_eq!(speed(&rig), 0.0);
        let says = rig.says("TB6612FNG");
        assert!(says.mood == Mood::Rests && says.says.starts_with("Asleep: STBY is at "), "{}", says.says);
        rig.throw("STBY", true);
        rig.bench.run(0.3);
        assert!(speed(&rig) > 0.9, "awake it turns at {}", speed(&rig));
        // Between its pulses it brakes: with PWMA low the motor is not let go.
        rig.throw("PWMA", false);
        rig.bench.run(1e-3);
        assert_eq!(rig.bench.shown(rig.part)[DRIVER_DOES[0]], DRIVER_BRAKES);
        // Without the supply of its logic it does nothing, and says which pin wants it.
        let mut rig = driven("L293D", 9.0, motor(), &["EN1", "IN1"]);
        rig.bench.run(0.2);
        assert!(speed(&rig) > 0.9);
        let says = rig.says("L293D");
        assert!(says.says.starts_with("A: OUT1 to the supply and OUT2 to ground. "), "{}", says.says);

        // An MX1508 on 9 V wants 5.4 V for a high level, and is given 5 V: it does not
        // understand it, and says so. On 6 V the same 5 V is high.
        let mut rig = driven("MX1508", 9.0, motor(), &["IN1"]);
        rig.bench.run(0.2);
        assert_eq!(speed(&rig), 0.0);
        let says = rig.says("MX1508");
        assert!(says.mood == Mood::Wrong && says.says.starts_with("IN1 is at 5.00 V, which is neither low (below 600 mV) nor high (above 5.4 V) for it"), "{}", says.says);
        let mut rig = driven("MX1508", 6.0, motor(), &["IN1"]);
        rig.bench.run(0.3);
        assert!(speed(&rig) > 0.9, "on 6 V it turns at {}", speed(&rig));
        // Its second bridge is on the other pair of inputs.
        assert_eq!(rig.bench.shown(rig.part)[DRIVER_DOES[1]], DRIVER_OFF);
    }

    /// A driver with pulses on one of its pins, as a pin of an Arduino gives them for
    /// analogWrite(pin, 153): 490 a second, each on for six tenths of its time. `high` are
    /// the pins held at 5 V. Gives back the bench, the driver with its pins, and the motor.
    fn pulsed(number: &str, supply: f64, pulses_on: &str, high: &[&str]) -> (Bench, PartId, Vec<P>, PartId) {
        let Model::Driver { chip } = def(number).model else {
            panic!("{number} is not a driver");
        };
        let at = chip.pins();
        let named = |name: &str| def(number).pins().iter().position(|pin| pin.name == name).unwrap_or_else(|| panic!("{number} has no pin {name}"));
        let mut rig = Rig::new(1e-3);
        let (_, battery) = rig.put(PartKind::Battery { volts: supply, ohms: 1e-4 });
        let (_, board) = rig.put(PartKind::Battery { volts: 5.0, ohms: 1e-3 });
        let ground = rig.put(PartKind::Ground).1;
        let (part, pins) = rig.unit(number);
        let (motor, ends) = rig.unit("TT 1:48");
        let (_, pulses) = rig.put(PartKind::FunctionGen {
            shape: WaveShape::Square,
            amplitude: 2.5,
            offset: 2.5,
            freq: 490.0,
            duty: 0.6,
            ohms: 25.0,
            tone: 1000.0,
            depth: 0.5,
        });
        rig.tie(&[battery[0], pins[at.motors]]);
        rig.tie(&[ground[0], battery[1], board[1], pins[at.ground], pulses[1]]);
        rig.tie(&[pulses[0], pins[named(pulses_on)]]);
        let mut fed = vec![board[0]];
        fed.extend(high.iter().map(|name| pins[named(name)]));
        if let (Logic::Pin, Some(logic)) = (chip.spec().logic, at.logic) {
            fed.push(pins[logic]);
        }
        rig.tie(&fed);
        // Every other input of its first bridge is held low.
        for input in at.ins[0].into_iter().flatten() {
            let name = def(number).pins()[input].name;
            if name != pulses_on && !high.contains(&name) {
                rig.tie(&[ground[0], pins[input]]);
            }
        }
        rig.tie(&[pins[at.out[0]], ends[0]]);
        rig.tie(&[pins[at.out[1]], ends[1]]);
        (rig.bench(), part, pins, motor)
    }

    /// Pulses set the speed of a motor: the driver tells how much of the time it drives.
    /// How fast the motor then turns depends on what the driver does between the pulses.
    /// One that brakes there (a TB6612FNG) gives it six tenths of its speed for six
    /// tenths of the time. One that lets go there (the red board, pulsed on what enables
    /// it) leaves a motor with nothing on its shaft most of its speed: between the
    /// pulses nothing slows it but its own friction.
    #[test]
    fn pulses_on_a_driver_set_the_speed() {
        let (mut bench, part, pins, motor) = pulsed("L298N module", 9.0, "ENA", &["IN1"]);
        bench.run(0.8);
        let shown = bench.shown(part);
        assert!((shown[DRIVER_SHARE[0]] - 0.6).abs() < 0.011, "it drives {} of the time", shown[DRIVER_SHARE[0]]);
        assert!((1.0 / f64::from(shown[DRIVER_ROUND[0]]) - 490.0).abs() < 1.0, "a round takes {} s", shown[DRIVER_ROUND[0]]);
        // Driven all of the time it turns at 1.26 of the speed it has on 6 V.
        let let_go = f64::from(bench.shown(motor)[MOTOR_SPEED]);
        assert!(let_go > 0.75 * 1.26 && let_go < 0.95 * 1.26, "let go between the pulses it turns at {let_go}");
        let mut live = live_of(&bench, part, &pins);
        live.read.averaged = true;
        let says = doing(def("L298N module"), &live).expect("it says what it does");
        assert!(says.says.starts_with("A: in pulses, 490 a second, OUT1 to the supply and OUT2 to ground for 60 % of the time: "), "{}", says.says);
        // What it costs the solver: a few hundred steps for each pulse, not thousands.
        let before = bench.sim().stats().steps;
        bench.run(0.1);
        let steps = bench.sim().stats().steps - before;
        assert!(steps < 25_000, "{steps} steps of the solver for forty-nine pulses");

        // The other way round the share is told below nought.
        let (mut bench, part, ..) = pulsed("L298N module", 9.0, "ENA", &["IN2"]);
        bench.run(0.3);
        assert!((bench.shown(part)[DRIVER_SHARE[0]] + 0.6).abs() < 0.011, "backwards it drives {} of the time", bench.shown(part)[DRIVER_SHARE[0]]);

        // A TB6612FNG brakes between its pulses: on 6 V the motor turns at 0.99 of its
        // speed driven all of the time, and at six tenths of that on these pulses.
        let (mut bench, part, _, motor) = pulsed("TB6612FNG", 6.0, "PWMA", &["STBY", "AIN1"]);
        bench.run(0.8);
        assert!((bench.shown(part)[DRIVER_SHARE[0]] - 0.6).abs() < 0.011);
        let braked = f64::from(bench.shown(motor)[MOTOR_SPEED]);
        assert!((braked / 0.99 - 0.6).abs() < 0.06, "braked between the pulses it turns at {braked}");
    }

    /// A driver that its own heat has shut down lets its motors go, and says so; told
    /// that it has cooled, it drives them again.
    #[test]
    fn a_driver_that_is_too_hot_lets_go() {
        let mut rig = driven("TB6612FNG", 6.0, PartKind::unit("TT 1:48"), &["STBY", "PWMA", "AIN1"]);
        rig.bench.run(0.3);
        assert!(f64::from(rig.bench.shown(rig.load)[MOTOR_NOW]) > 0.9);
        rig.bench.set_unit(rig.part, &[1.0]);
        rig.bench.run(1.2);
        let shown = rig.bench.shown(rig.part);
        assert_eq!((shown[DRIVER_DOES[0]], shown[DRIVER_HOT]), (DRIVER_OFF, 1.0));
        assert_eq!(rig.bench.shown(rig.load)[MOTOR_STILL], 1.0);
        let mut live = live_of(&rig.bench, rig.part, &rig.pins);
        live.unit[DRIVER_HOT] = 1.0;
        let says = doing(def("TB6612FNG"), &live).expect("it says what it does");
        assert!(says.mood == Mood::Wrong && says.says.starts_with("Shut down by its own heat"), "{}", says.says);
        rig.bench.set_unit(rig.part, &[0.0]);
        rig.bench.run(0.3);
        assert!(f64::from(rig.bench.shown(rig.load)[MOTOR_NOW]) > 0.9);
    }

    /// A servo on a supply, with pulses on its signal wire as a board sends them: fifty
    /// a second, each `micros` long. None at all where that is nought.
    struct Pulsed {
        bench: Bench,
        part: PartId,
        pins: Vec<P>,
        pulses: PartId,
    }

    fn pulses(micros: f64) -> PartKind {
        PartKind::FunctionGen {
            shape: WaveShape::Square,
            amplitude: 2.5,
            offset: 2.5,
            freq: 50.0,
            duty: micros * 1e-6 * 50.0,
            ohms: 25.0,
            tone: 1000.0,
            depth: 0.5,
        }
    }

    fn servo_rig(number: &str, supply: f64, micros: f64, set: &[f64]) -> Pulsed {
        let mut rig = Rig::new(1e-3);
        let (_, battery) = rig.put(PartKind::Battery { volts: supply, ohms: 1e-3 });
        let ground = rig.put(PartKind::Ground).1;
        let (part, pins) = rig.unit(number);
        if let Some(PartKind::Unit { set: held, .. }) = rig.doc.part_mut(part).map(|part| &mut part.kind) {
            *held = set.to_vec();
        }
        let source = if micros > 0.0 { pulses(micros) } else { PartKind::Battery { volts: 0.0, ohms: 25.0 } };
        let (pulses, wire) = rig.put(source);
        rig.tie(&[battery[0], pins[SERVO_PLUS]]);
        rig.tie(&[ground[0], battery[1], pins[SERVO_GND], wire[1]]);
        rig.tie(&[wire[0], pins[SERVO_SIGNAL]]);
        Pulsed {
            bench: rig.bench(),
            part,
            pins,
            pulses,
        }
    }

    impl Pulsed {
        fn send(&mut self, micros: f64) {
            self.bench.change(self.pulses, &pulses(micros));
        }

        fn stands(&self) -> f64 {
            f64::from(self.bench.shown(self.part)[SERVO_ANGLE])
        }

        fn takes(&self) -> f64 {
            self.bench.amps(self.part, SERVO_PLUS)
        }

        fn says(&self, number: &str) -> Doing {
            doing(def(number), &live_of(&self.bench, self.part, &self.pins)).expect("a servo says what it does")
        }
    }

    /// A servo goes where the width of its pulses says, as fast as it is sold to be, and
    /// stays there: the three that have stops, each on the voltage its figures are for.
    #[test]
    fn a_servo_goes_where_its_pulses_say() {
        for number in ["SG90", "MG90S", "MG996R"] {
            let Model::Servo { volts, sixty, idle, stall, quiet, band, .. } = def(number).model else {
                panic!("{number} is not a servo");
            };
            let within = servo_degrees(SERVO_LEAST + band).max(0.5) + 0.3;
            // It comes out of its bag in its middle, and pulses for 90 degrees leave it there.
            let mut rig = servo_rig(number, volts, servo_pulse(90.0) * 1e6, &[]);
            rig.bench.run(0.2);
            assert!((rig.stands() - 90.0).abs() < 0.01, "{number} stands at {}", rig.stands());
            assert!((rig.takes() / quiet - 1.0).abs() < 0.05, "{number} at rest takes {} A, and is sold with {quiet} A", rig.takes());
            assert!(rig.says(number).says.starts_with("Holding 90°: its pulses are 1472 µs"), "{number}: {}", rig.says(number).says);
            // To one end. The first moment it takes what it takes held still.
            rig.send(servo_pulse(0.0) * 1e6);
            let mut most = 0.0f64;
            rig.bench.watch(0.06, 300, |bench| most = most.max(bench.amps(rig.part, SERVO_PLUS)));
            assert!(most > 0.8 * stall && most < 1.05 * stall, "{number}: {most} A at the start of a move, and {stall} A held still");
            rig.bench.run(0.9);
            assert!(rig.stands().abs() < within, "{number} sent to 0° stands at {}", rig.stands());
            // From end to end: how long it takes over the sixty degrees in the middle,
            // and what it takes while it does.
            rig.send(servo_pulse(180.0) * 1e6);
            let (mut passed, mut left, mut during) = (None, None, 0.0f64);
            let began = rig.bench.time();
            rig.bench.watch(1.2, 2400, |bench| {
                let at = f64::from(bench.shown(rig.part)[SERVO_ANGLE]);
                if at >= 60.0 && passed.is_none() {
                    passed = Some(bench.time());
                }
                if at >= 120.0 && left.is_none() {
                    left = Some(bench.time());
                }
                if (85.0..95.0).contains(&at) {
                    during = bench.amps(rig.part, SERVO_PLUS);
                }
            });
            let took = left.expect("it never got to 120°") - passed.expect("it never got to 60°");
            assert!((took / sixty - 1.0).abs() < 0.06, "{number} takes {took} s for sixty degrees, and is sold with {sixty} s");
            assert!((during / (idle + quiet) - 1.0).abs() < 0.12, "{number} takes {during} A while it turns, and is sold with {idle} A");
            assert!((rig.stands() - 180.0).abs() < within, "{number} sent to 180° stands at {}", rig.stands());
            assert!(rig.bench.time() - began > 1.0);
            // Somewhere between, to within what it follows a pulse to; and it has come
            // to rest there, with its motor braked.
            for degrees in [45.0, 100.0, 135.5, 10.0] {
                rig.send(servo_pulse(degrees) * 1e6);
                rig.bench.run(0.8);
                assert!((rig.stands() - degrees).abs() < within, "{number} sent to {degrees}° stands at {}", rig.stands());
                let shown = rig.bench.shown(rig.part);
                assert_eq!((shown[SERVO_NOW], shown[SERVO_STOP], shown[SERVO_PULSES]), (0.0, 0.0, 1.0), "{number} at {degrees}°");
            }
        }
    }

    /// A speed controller on a battery, a brushless motor on its three wires, and pulses
    /// on its signal wire as a board sends them.
    struct Flying {
        bench: Bench,
        esc: PartId,
        esc_pins: Vec<P>,
        motor: PartId,
        motor_pins: Vec<P>,
        pulses: PartId,
        battery: Vec<P>,
    }

    /// `order` says which output of the controller each wire of the motor goes to, and
    /// to none where it is 9. `propeller` is which of [`PROPELLERS`] is on the motor.
    fn flying(motor: &str, volts: f64, ohms: f64, micros: f64, order: [usize; 3], propeller: usize) -> Flying {
        let mut rig = Rig::new(1e-3);
        let (_, battery) = rig.put(PartKind::Battery { volts, ohms });
        let ground = rig.put(PartKind::Ground).1;
        let (esc, esc_pins) = rig.unit("30A ESC");
        let (motor, motor_pins) = rig.unit(motor);
        if let Some(PartKind::Unit { set, .. }) = rig.doc.part_mut(motor).map(|part| &mut part.kind) {
            *set = vec![propeller as f64];
        }
        let source = if micros > 0.0 { pulses(micros) } else { PartKind::Battery { volts: 0.0, ohms: 25.0 } };
        let (pulses, wire) = rig.put(source);
        rig.tie(&[battery[0], esc_pins[ESC_PLUS]]);
        rig.tie(&[ground[0], battery[1], esc_pins[ESC_MINUS]]);
        rig.tie(&[esc_pins[ESC_GND], wire[1]]);
        rig.tie(&[wire[0], esc_pins[ESC_SIGNAL]]);
        for (wire, out) in order.into_iter().enumerate() {
            if out < 3 {
                rig.tie(&[motor_pins[wire], esc_pins[ESC_OUT[out]]]);
            }
        }
        Flying {
            bench: rig.bench(),
            esc,
            esc_pins,
            motor,
            motor_pins,
            pulses,
            battery,
        }
    }

    impl Flying {
        fn send(&mut self, micros: f64) {
            let source = if micros > 0.0 { pulses(micros) } else { PartKind::Battery { volts: 0.0, ohms: 25.0 } };
            self.bench.change(self.pulses, &source);
        }

        /// Armed, as a sketch arms it: the throttle at zero for two seconds.
        fn armed(motor: &str, volts: f64, ohms: f64, order: [usize; 3], propeller: usize) -> Self {
            let mut flying = flying(motor, volts, ohms, 1000.0, order, propeller);
            flying.bench.run(2.0);
            assert_eq!(flying.esc()[ESC_DOES], ESC_ARMED, "{}", flying.esc_says().says);
            flying
        }

        fn esc(&self) -> crate::unitlive::Shown {
            self.bench.shown(self.esc)
        }

        fn turns(&self) -> crate::unitlive::Shown {
            self.bench.shown(self.motor)
        }

        fn rpm(&self) -> f64 {
            f64::from(self.turns()[BRUSHLESS_NOW])
        }

        /// What the battery gives, A, and what it has at its plus, V.
        fn battery(&self) -> (f64, f64) {
            (self.bench.amps(self.esc, ESC_PLUS), self.bench.volts(self.battery[0]) - self.bench.volts(self.battery[1]))
        }

        fn esc_says(&self) -> Doing {
            doing(def("30A ESC"), &live_of(&self.bench, self.esc, &self.esc_pins)).expect("a controller says what it does")
        }

        fn motor_says(&self, number: &str) -> Doing {
            doing(def(number), &live_of(&self.bench, self.motor, &self.motor_pins)).expect("a motor says what it does")
        }
    }

    /// A brushless motor does what its sheet says it does: with nothing on its shaft, its
    /// kV and its idle current; with a propeller, what its sheet and its sellers measured.
    #[test]
    fn a_brushless_motor_does_what_it_is_sold_to_do() {
        // Nothing on its shaft, on a supply of 10 V that does not sag.
        let mut bare = Flying::armed("A2212 1000KV", 10.0, 1e-3, [0, 1, 2], 0);
        bare.send(2000.0);
        bare.bench.run(2.0);
        let (takes, _) = bare.battery();
        // Its 1000 turns a minute for each volt, less what half an ampere loses on its way.
        assert!((bare.rpm() / 9850.0 - 1.0).abs() < 0.005, "{} turns a minute on 10 V with nothing on it", bare.rpm());
        // What it takes, and the 29 mA of the controller and its regulator beside it.
        assert!((takes - 0.029 - 0.5).abs() < 0.03, "{takes} A with nothing on it, and it is sold with 0.5 A");
        // With its propeller on a battery of three cells: what the sellers of this motor
        // measured with one of 10 × 4.7 at 11.1 V is 15.6 A and 885 g.
        let mut loaded = Flying::armed("A2212 1000KV", LIPO_3S.0, LIPO_3S.1, [0, 1, 2], 3);
        loaded.send(2000.0);
        loaded.bench.run(2.5);
        let (takes, volts) = loaded.battery();
        let grams = PROPELLERS[3].pushes(loaded.rpm() / 60.0) / 9.806_65 * 1000.0;
        assert!((takes / 15.6 - 1.0).abs() < 0.05, "{takes} A with a 10 × 4.5 on three cells");
        assert!((grams / 885.0 - 1.0).abs() < 0.05, "{grams} g with a 10 × 4.5 on three cells");
        assert!((volts - (LIPO_3S.0 - LIPO_3S.1 * takes)).abs() < 0.01, "the battery has {volts} V");
        // And where it stands is where its figures say it comes to rest.
        let spec = def("A2212 1000KV").brushless();
        let (generated, amps) = spec.settles(volts, def("30A ESC").esc().ohms, &PROPELLERS[3]);
        assert!((loaded.rpm() / (60.0 * spec.turns(generated)) - 1.0).abs() < 0.005, "{} turns a minute, and {} by its figures", loaded.rpm(), 60.0 * spec.turns(generated));
        assert!((f64::from(loaded.esc()[ESC_AMPS]) / amps - 1.0).abs() < 0.01, "{} A, and {amps} by its figures", loaded.esc()[ESC_AMPS]);
        let says = loaded.motor_says("A2212 1000KV");
        assert_eq!(says.mood, Mood::Wrong, "{}", says.says);
        assert!(says.says.contains("more than the 12 A it stands for long"), "{}", says.says);
        // The sheet of the motor has it with a propeller of 10 × 5 at 7650 turns a minute
        // and 13 A on 11.1 V: a thin one, which the wind tunnel of the University of
        // Illinois has at 0.0977 and 0.0373. That is what this motor was fitted to.
        let thin = Propeller { thrust: 0.0977, power: 0.0373, ..PROPELLERS[3] };
        let (generated, amps) = spec.settles(11.1, 0.01, &thin);
        assert!((60.0 * spec.turns(generated) / 7650.0 - 1.0).abs() < 0.02 && (amps / 13.0 - 1.0).abs() < 0.04, "{} turns a minute and {amps} A", 60.0 * spec.turns(generated));
    }

    /// Power is neither made nor lost on the way: what the battery gives is what the
    /// controller and the motor turn into heat and what the propeller does to the air.
    /// And the controller takes from the battery its share of what the motor takes.
    #[test]
    fn a_speed_controller_passes_power_on_and_keeps_none() {
        for (micros, share) in [(1300.0, 0.3), (1500.0, 0.5), (1750.0, 0.75), (2000.0, 1.0)] {
            let mut flying = Flying::armed("A2212 1000KV", LIPO_3S.0, LIPO_3S.1, [0, 1, 2], 3);
            flying.send(micros);
            flying.bench.run(2.5);
            let (gives, volts) = flying.battery();
            let (esc, motor) = (flying.esc(), flying.turns());
            assert!((f64::from(esc[ESC_DRIVE]) - share).abs() < 0.006, "pulses of {micros} µs are {}", esc[ESC_DRIVE]);
            let through = f64::from(esc[ESC_AMPS]);
            assert!((gives - 0.029 - share * through).abs() < 0.02 * gives, "at {micros} µs: {gives} A from the battery, and {share} of {through} A in the motor");
            let air = PROPELLERS[3].takes(f64::from(motor[BRUSHLESS_NOW]) / 60.0);
            let heat = flying.bench.heat(flying.esc) + flying.bench.heat(flying.motor);
            assert!((volts * gives / (air + heat) - 1.0).abs() < 0.01, "at {micros} µs: {} W from the battery, {air} W into the air and {heat} W of heat", volts * gives);
            // It lifts the more for each watt, the less it is asked for.
            assert_eq!(flying.esc_says().mood, Mood::Works, "{}", flying.esc_says().says);
        }
    }

    /// A speed controller does nothing until it has seen the throttle at zero, drives as
    /// its pulses say, and lets the motor go when they stop. It does not brake: the
    /// propeller runs out, and gives nothing back to the battery while it does.
    #[test]
    fn a_speed_controller_waits_for_zero_and_stops_without_pulses() {
        // Switched on with the throttle half up: it waits, and says what for.
        let mut flying = flying("A2212 1000KV", LIPO_3S.0, LIPO_3S.1, 1500.0, [0, 1, 2], 3);
        flying.bench.run(0.5);
        assert_eq!(flying.esc()[ESC_DOES], ESC_WAKES);
        flying.bench.run(2.0);
        assert_eq!((flying.esc()[ESC_DOES], flying.esc()[ESC_CELLS]), (ESC_NOT_ZERO, 3.0));
        assert_eq!(flying.rpm(), 0.0);
        let says = flying.esc_says();
        assert!(says.mood == Mood::Wrong && says.says.starts_with("It does not arm: its pulses are 1500 µs wide"), "{}", says.says);
        // The throttle comes down: half a second of that, and it is armed.
        flying.send(1000.0);
        flying.bench.run(0.3);
        assert_eq!(flying.esc()[ESC_DOES], ESC_ARMS);
        flying.bench.run(0.5);
        assert_eq!(flying.esc()[ESC_DOES], ESC_ARMED);
        assert!(flying.esc_says().says.starts_with("Armed and at rest: 3 cells counted, pulses of 1000 µs."), "{}", flying.esc_says().says);
        assert_eq!(flying.motor_says("A2212 1000KV").says, "It stands still: its speed controller gives it nothing.");
        // A pulse just above zero is still zero; from 1060 µs the motor starts.
        flying.send(1050.0);
        flying.bench.run(0.5);
        assert_eq!((flying.esc()[ESC_DOES], flying.rpm()), (ESC_ARMED, 0.0));
        flying.send(1500.0);
        flying.bench.run(2.0);
        let ran = flying.rpm();
        assert!(flying.esc()[ESC_DOES] == ESC_DRIVES && ran > 3500.0, "{ran} turns a minute at half throttle");
        assert!(flying.motor_says("A2212 1000KV").says.starts_with(&format!("Turning at {:.0} turns a minute", flying.turns()[BRUSHLESS_SPEED])));
        // Its pulses stop: within a second it lets go, and the propeller runs out by
        // itself, a second or two more, with nothing going back into the battery.
        flying.send(0.0);
        flying.bench.run(1.3);
        let says = flying.motor_says("A2212 1000KV").says;
        assert!(says.starts_with("Running out, at ") && flying.rpm() < ran, "{says}");
        let (mut least, mut went_back) = (f64::INFINITY, 0.0f64);
        let mut stood_after = None;
        let began = flying.bench.time();
        flying.bench.watch(8.0, 4000, |bench| {
            let now = f64::from(bench.shown(flying.motor)[BRUSHLESS_NOW]);
            least = least.min(now);
            went_back = went_back.min(bench.amps(flying.esc, ESC_PLUS));
            if now == 0.0 && stood_after.is_none() {
                stood_after = Some(bench.time() - began);
            }
        });
        let stood_after = stood_after.expect("it never came to rest");
        assert_eq!(flying.esc()[ESC_DOES], ESC_LOST, "{}", flying.esc_says().says);
        assert_eq!(flying.motor_says("A2212 1000KV").says, "It stands still: its speed controller gives it nothing.");
        assert!((1.0..6.0).contains(&stood_after), "it ran out in {stood_after} s");
        assert!(least >= 0.0 && went_back > -1e-3, "it turned back to {least}, and {went_back} A went into the battery");
        // Pulses again, above zero: not yet. At zero: armed again.
        flying.send(1400.0);
        flying.bench.run(0.5);
        assert_eq!((flying.esc()[ESC_DOES], flying.rpm()), (ESC_NOT_ZERO, 0.0));
        flying.send(1000.0);
        flying.bench.run(1.0);
        assert_eq!(flying.esc()[ESC_DOES], ESC_ARMED);
    }

    /// Any two of the three wires changed over turn it the other way; all three moved on
    /// by one leave it as it was. With one wire short it does not turn at all.
    #[test]
    fn two_wires_of_a_brushless_motor_changed_over_turn_it_the_other_way() {
        for (order, way) in [([0, 1, 2], 1.0), ([1, 2, 0], 1.0), ([2, 0, 1], 1.0), ([1, 0, 2], -1.0), ([0, 2, 1], -1.0), ([2, 1, 0], -1.0)] {
            let mut flying = Flying::armed("A2212 1000KV", LIPO_3S.0, LIPO_3S.1, order, 3);
            flying.send(1400.0);
            flying.bench.run(1.5);
            assert!(flying.rpm() * way > 2500.0, "wired {order:?} it makes {} turns a minute", flying.rpm());
            let says = flying.motor_says("A2212 1000KV").says;
            assert_eq!(says.contains("turns the wrong way round"), way < 0.0, "{says}");
        }
        let mut short = Flying::armed("A2212 1000KV", LIPO_3S.0, LIPO_3S.1, [0, 1, 9], 3);
        short.send(1600.0);
        short.bench.run(1.0);
        assert_eq!((short.rpm(), short.turns()[BRUSHLESS_DRIVEN], short.esc()[ESC_MOTOR]), (0.0, BRUSHLESS_A_WIRE_SHORT, BRUSHLESS_A_WIRE_SHORT));
        assert!(short.motor_says("A2212 1000KV").says.starts_with("Only two of its three wires reach the speed controller."));
        assert!(short.esc_says().says.ends_with("Only two of its three wires reach the motor."), "{}", short.esc_says().says);
        let mut alone = Flying::armed("A2212 1000KV", LIPO_3S.0, LIPO_3S.1, [9, 9, 9], 3);
        alone.send(1600.0);
        alone.bench.run(1.0);
        assert_eq!((alone.rpm(), alone.turns()[BRUSHLESS_DRIVEN]), (0.0, BRUSHLESS_ALONE));
        assert!(alone.esc_says().says.ends_with("There is no motor on its three wires."), "{}", alone.esc_says().says);
    }

    /// A battery that sags below what its cells stand has its power taken back, and no
    /// more than that: the controller holds it where its cells are safe. One with too
    /// little for two cells is not begun on at all.
    #[test]
    fn a_speed_controller_keeps_the_cells_of_its_battery() {
        // Three cells with half an ohm inside: a tired battery, or a thin one.
        let mut tired = Flying::armed("A2212 1000KV", LIPO_3S.0, 0.5, [0, 1, 2], 3);
        tired.send(2000.0);
        tired.bench.run(3.0);
        let (gives, volts) = tired.battery();
        let esc = tired.esc();
        let least = 3.0 * CELL_LEAST;
        assert!(esc[ESC_LIMIT] < 0.9 && esc[ESC_LIMIT] > 0.3, "it gives {} of what is asked", esc[ESC_LIMIT]);
        assert!(volts > least - 0.25 && volts < least + 0.6, "the battery is held at {volts} V, and {least} V is its least");
        assert!(gives > 2.0 && gives < 4.0, "{gives} A from a battery that stands no more");
        let says = tired.esc_says();
        assert!(says.mood == Mood::Wrong && says.says.contains("it has taken its power back to"), "{}", says.says);
        // It does not give it again by itself; with the throttle at zero it does.
        let held = esc[ESC_LIMIT];
        tired.send(1300.0);
        tired.bench.run(1.0);
        assert_eq!(tired.esc()[ESC_LIMIT], held);
        tired.send(1000.0);
        tired.bench.run(0.5);
        assert_eq!((tired.esc()[ESC_DOES], tired.esc()[ESC_LIMIT]), (ESC_ARMED, 1.0));
        // Four AA cells are not a battery for it.
        let mut weak = flying("A2212 1000KV", 5.5, 0.6, 1000.0, [0, 1, 2], 3);
        weak.bench.run(2.0);
        assert_eq!(weak.esc()[ESC_DOES], ESC_WEAK);
        assert!(weak.esc_says().says.contains("is less than two lithium cells have"), "{}", weak.esc_says().says);
        // And without a battery it says where one goes.
        let mut none = flying("A2212 1000KV", 0.0, 0.6, 1000.0, [0, 1, 2], 3);
        none.bench.run(0.5);
        assert!(none.esc_says().says.starts_with("No battery:"), "{}", none.esc_says().says);
    }

    /// The same motor wound for more turns a minute takes more for the same propeller,
    /// and one wound for speed takes all a battery has: kV is for choosing a propeller.
    #[test]
    fn a_propeller_too_large_for_its_motor_asks_for_more_than_it_stands() {
        let takes = |number: &str, propeller: usize| {
            let mut flying = Flying::armed(number, LIPO_3S.0, LIPO_3S.1, [0, 1, 2], propeller);
            flying.send(2000.0);
            flying.bench.run(2.5);
            (flying.battery().0, flying.bench.heat(flying.motor), flying.motor_says(number).mood)
        };
        // Each with the propeller it is sold for: within what it stands, or a little over.
        for (number, propeller) in [("A2212 1400KV", 2), ("A2212 2200KV", 1)] {
            let Model::Brushless { amps, .. } = def(number).model else { unreachable!() };
            let (gives, _, _) = takes(number, propeller);
            assert!(gives > 0.6 * amps && gives < 1.05 * amps, "{number} with its propeller takes {gives} A, and stands {amps} A");
            assert_eq!(def(number).usual_propeller(), propeller);
        }
        // And with the largest: twice that and more.
        let (gives, heat, mood) = takes("A2212 2200KV", 3);
        assert!(gives > 45.0 && heat > 150.0 && mood == Mood::Wrong, "{gives} A and {heat} W of heat");
        let (gives, _, mood) = takes("A2212 1400KV", 3);
        assert!(gives > 24.0 && mood == Mood::Wrong, "{gives} A");
        // The one for 1000 turns with a small propeller idles: a propeller too small
        // wastes a motor, it does not hurt it.
        let (gives, _, mood) = takes("A2212 1000KV", 1);
        assert!(gives < 4.0 && mood == Mood::Works, "{gives} A");
    }

    /// A brushless motor on a battery alone is a short circuit, and says so. And the
    /// regulator of a speed controller feeds what is on its red wire, and burns the rest.
    #[test]
    fn a_brushless_motor_wants_its_controller_and_the_controller_feeds_a_board() {
        let mut rig = Rig::new(1e-3);
        let (plus, minus) = rig.supply(1.0);
        let (motor, pins) = rig.unit("A2212 1000KV");
        rig.tie(&[plus, pins[0]]);
        rig.tie(&[minus, pins[1]]);
        let mut bench = rig.bench();
        bench.run(0.1);
        let says = doing(def("A2212 1000KV"), &live_of(&bench, motor, &pins)).expect("it says something");
        assert!(says.mood == Mood::Wrong && says.says.contains("it does not turn: a steady voltage across two of its wires is a short circuit"), "{}", says.says);
        // 1 V behind 0.1 Ω and its 90 mΩ.
        assert!((bench.amps(motor, 0) / (1.0 / 0.19) - 1.0).abs() < 0.01, "{} A", bench.amps(motor, 0));
        assert_eq!(bench.shown(motor)[BRUSHLESS_NOW], 0.0);

        // Half an ampere from the red wire of the lead, on three cells.
        let mut rig = Rig::new(1e-3);
        let (_, battery) = rig.put(PartKind::Battery { volts: LIPO_3S.0, ohms: LIPO_3S.1 });
        let ground = rig.put(PartKind::Ground).1;
        let (esc, pins) = rig.unit("30A ESC");
        let load = rig.resistor(10.0);
        rig.tie(&[battery[0], pins[ESC_PLUS]]);
        rig.tie(&[ground[0], battery[1], pins[ESC_MINUS]]);
        rig.tie(&[pins[ESC_BEC], load[0]]);
        rig.tie(&[pins[ESC_GND], load[1]]);
        let mut bench = rig.bench();
        bench.run(1.5);
        let gives = bench.volts(pins[ESC_BEC]) - bench.volts(pins[ESC_GND]);
        assert!((gives - 5.0).abs() < 0.03, "{gives} V on its red wire");
        let heat = bench.heat(esc);
        // What it takes away from the battery's voltage, times what it passes, and
        // what its own chip takes of the 5 V.
        let burns = (LIPO_3S.0 - 5.0) * 0.529 + 5.0 * 0.025;
        assert!((heat / burns - 1.0).abs() < 0.04, "{heat} W of heat, and {burns} W by its figures");
        assert_eq!(bench.shown(esc)[ESC_DOES], ESC_NO_PULSES);
    }

    /// A pulse that asks for more than a servo can turn holds it against its stop, where
    /// it takes what it takes held still. Without pulses it is limp. And a hand on its
    /// horn is what a stop is.
    #[test]
    fn a_servo_against_its_stop_takes_all_it_can() {
        let Model::Servo { volts, stall, quiet, .. } = def("SG90").model else { unreachable!() };
        let mut rig = servo_rig("SG90", volts, 2650.0, &[]);
        rig.bench.run(0.6);
        let shown = rig.bench.shown(rig.part);
        assert_eq!((shown[SERVO_ANGLE], shown[SERVO_STOP]), (185.0, 1.0));
        assert!((rig.takes() / (stall + quiet) - 1.0).abs() < 0.03, "against its stop it takes {} A", rig.takes());
        let says = rig.says("SG90");
        assert!(says.mood == Mood::Wrong && says.says.starts_with("Against its stop: pulses of 2650 µs ask for 204°, and it turns no further than 185°."), "{}", says.says);
        // All of it is heat.
        assert!((rig.bench.heat(rig.part) / (volts * rig.takes()) - 1.0).abs() < 0.03, "{} W of heat", rig.bench.heat(rig.part));
        // Called back, it leaves its stop.
        rig.send(servo_pulse(90.0) * 1e6);
        rig.bench.run(0.6);
        assert!((rig.stands() - 90.0).abs() < 1.5 && rig.bench.shown(rig.part)[SERVO_STOP] == 0.0, "called back it stands at {}", rig.stands());
        // The other stop.
        rig.send(400.0);
        rig.bench.run(0.6);
        assert_eq!((rig.bench.shown(rig.part)[SERVO_ANGLE], rig.bench.shown(rig.part)[SERVO_STOP]), (-5.0, -1.0));
        // Its pulses stop: it lets go, and takes only what its electronics take.
        rig.bench.change(rig.pulses, &PartKind::Battery { volts: 0.0, ohms: 25.0 });
        rig.bench.run(0.3);
        assert_eq!(rig.bench.shown(rig.part)[SERVO_PULSES], 0.0);
        assert!((rig.takes() / quiet - 1.0).abs() < 0.05, "limp it takes {} A", rig.takes());
        assert!(rig.says("SG90").says.starts_with("Limp at -5°: no pulses on its signal wire"), "{}", rig.says("SG90").says);

        // A hand on its horn, and pulses that ask it to move: it takes what it takes held.
        let mut rig = servo_rig("SG90", volts, servo_pulse(150.0) * 1e6, &[0.0, 1.0]);
        rig.bench.run(0.4);
        assert!((rig.stands() - 90.0).abs() < 0.01 && (rig.takes() / (stall + quiet) - 1.0).abs() < 0.03, "held at {}° it takes {} A", rig.stands(), rig.takes());
        assert!(rig.says("SG90").says.starts_with("Held: it pushes against the hand"), "{}", rig.says("SG90").says);
        // Without its supply it says where that goes.
        let mut rig = servo_rig("SG90", 0.0, 1472.0, &[]);
        rig.bench.run(0.1);
        assert!(rig.says("SG90").says.starts_with("No supply: "), "{}", rig.says("SG90").says);
        // A pin of 3.3 V tells it as well as one of 5 V does.
        let mut rig = servo_rig("SG90", 6.0, servo_pulse(30.0) * 1e6, &[]);
        rig.bench.change(
            rig.pulses,
            &PartKind::FunctionGen {
                shape: WaveShape::Square,
                amplitude: 1.65,
                offset: 1.65,
                freq: 50.0,
                duty: servo_pulse(30.0) * 50.0,
                ohms: 25.0,
                tone: 1000.0,
                depth: 0.5,
            },
        );
        rig.bench.run(0.8);
        assert!((rig.stands() - 30.0).abs() < 1.5, "told with 3.3 V on 6 V it stands at {}", rig.stands());
    }

    /// A servo that turns without end stands at 1500 µs, turns one way for longer pulses
    /// and the other for shorter, and faster the further they are from its middle.
    #[test]
    fn a_servo_without_stops_turns_as_fast_as_its_pulses_are_far_from_the_middle() {
        let Model::Servo { volts, .. } = def("FS90R").model else { unreachable!() };
        let turns = |micros: f64| {
            let mut rig = servo_rig("FS90R", volts, micros, &[]);
            rig.bench.run(0.6);
            // What it tells of its speed is the same from one moment to the next.
            let told = rig.bench.shown(rig.part)[SERVO_NOW];
            rig.bench.watch(0.1, 37, |bench| assert_eq!(bench.shown(rig.part)[SERVO_NOW], told, "at {micros} µs"));
            (f64::from(told), rig.says("FS90R"))
        };
        let (stands, says) = turns(1500.0);
        assert!(stands == 0.0 && says.says.starts_with("Standing: its pulses are 1500 µs"), "{stands}: {}", says.says);
        // Within what it stands still for, it does not creep.
        assert_eq!(turns(1530.0).0, 0.0);
        let (fast, says) = turns(2300.0);
        assert!(fast > 0.97 && fast < 1.02 && says.says.starts_with("Turning at 1") && says.says.contains(" rpm, one way: its pulses are 2300 µs"), "{fast}: {}", says.says);
        let (back, _) = turns(700.0);
        assert!((back + fast).abs() < 0.02, "the other way it turns at {back}, and at {fast} this way");
        // Half as far from the middle, about half as fast.
        let (half, _) = turns(1850.0);
        assert!(half > 0.3 * fast && half < 0.7 * fast, "at 1850 µs it turns at {half}, and at {fast} at 2300 µs");
    }

    /// What the two lessons about these parts write on their sheets is what the parts do
    /// here. A figure in a lesson that says what a part of Kislap does is measured in
    /// Kislap, and held there: the first writing of the lesson about the H-bridge had the
    /// red board keep 1.6 V, and the circuit beside it showed 1.5 V (`docs/LEARNED.md`, 46).
    #[test]
    fn the_lessons_say_of_a_driver_and_a_servo_what_they_do() {
        // The last figure of a line of working, in volts, amperes or watts.
        fn figure(line: &str) -> f64 {
            let mut words = line.split_whitespace().rev();
            let unit = words.next().expect("a unit at the end of the line");
            let number: f64 = words.next().and_then(|word| word.parse().ok()).unwrap_or_else(|| panic!("no figure at the end of `{line}`"));
            if unit.starts_with('m') {
                number / 1000.0
            } else {
                number
            }
        }
        // The H-bridge: a battery, what the red board keeps of it with a small motor
        // that has nothing on its shaft, and what the motor gets.
        let [battery, keeps, gets] = [0, 1, 2].map(|line| figure(crate::lessons::W_BRIDGE[line]));
        let mut rig = driven("L298N module", battery, PartKind::unit("TT 1:48"), &["ENA", "IN1"]);
        rig.bench.run(1.0);
        let Model::Driver { chip } = def("L298N module").model else { unreachable!() };
        let at = chip.pins();
        let across = rig.bench.volts(rig.pins[at.out[0]]) - rig.bench.volts(rig.pins[at.out[1]]);
        assert!(
            (across - gets).abs() < 0.06 && (battery - across - keeps).abs() < 0.06,
            "the lesson says the motor gets {gets} V of {battery} V and the driver keeps {keeps} V: it gets {across} V"
        );
        // The servo: what a small one takes while it turns and while it is held, and the
        // heat that the second is.
        let Model::Servo { volts, idle, stall, .. } = def("SG90").model else { unreachable!() };
        let [turning, held, heat] = [0, 1, 2].map(|line| figure(crate::lessons::W_SERVO_HELD[line]));
        assert!((turning / idle - 1.0).abs() < 0.05 && (held / stall - 1.0).abs() < 0.05, "the lesson says {turning} A and {held} A, the SG90 is sold with {idle} A and {stall} A");
        assert!((heat / (volts * stall) - 1.0).abs() < 0.02, "the lesson says {heat} W, and {volts} V times {stall} A is {} W", volts * stall);
    }

    /// The winding of a motor and the few picofarads of the transistor that switches it
    /// would ring three hundred thousand times a second for a hundred rounds after every
    /// pulse, were it not for the iron of its armature (`IRON`): the scope showed a wave
    /// that no motor makes, and the solver took nine hundred steps for every pulse.
    #[test]
    fn a_motor_on_pulses_does_not_ring_after_each_of_them() {
        let doc = (crate::examples::find_any("motor").expect("the circuit of the motor").build)();
        let motor = doc.parts.iter().find(|part| part.name == "M1").expect("its motor");
        let drain = motor.pin_positions()[1];
        let mut bench = Bench::new(&doc);
        bench.run(0.3);
        // (While the winding rang it took nine hundred steps for every pulse; it takes
        // some two hundred and fifty now, most of them where the transistor switches.)
        let steps = bench.sim().stats().steps;
        assert!(steps < 60_000, "{steps} steps of the solver for a hundred and fifty pulses");
        // One round of the pulses, a microsecond at a time: on for 1200 of them, off for 800.
        let mut seen = Vec::new();
        for _ in 0..2000 {
            bench.run(1e-6);
            seen.push(bench.volts(drain));
        }
        let (on, off) = seen.split_at(1200);
        assert!(on[20..1180].iter().all(|volts| volts.abs() < 0.1), "switched on, its lower end is not at ground");
        // Switched off, the current of the winding goes round through the diode, a
        // little above the supply; when it is used up, what is left is the supply less
        // what the motor generates as it runs on.
        assert!(off[5..40].iter().all(|volts| (6.2..6.6).contains(volts)), "the diode does not take the current of the winding: {:?}", &off[5..10]);
        let ends = 40 + off[40..].iter().position(|volts| *volts < 6.0).expect("the current of the winding is never used up");
        let rest = &off[(ends + 20).min(off.len() - 1)..off.len() - 5];
        let (low, high) = rest.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), volts| (low.min(*volts), high.max(*volts)));
        assert!(rest.len() > 150 && high - low < 0.15, "after the pulse it goes on between {low} and {high} V for {} µs", rest.len());
        assert!(low > 1.0 && high < 4.0, "running on, it leaves {low} to {high} V at its lower end");
    }

    /// A pin of a board, as the solver has it: so many volts behind 25 Ω, against a ground.
    fn pin_at(rig: &mut Rig, volts: f64, ground: P) -> (PartId, P) {
        let (id, pin) = rig.put(PartKind::Battery { volts, ohms: 25.0 });
        rig.tie(&[pin[1], ground]);
        (id, pin[0])
    }

    /// A relay on its board, on `supply` volts, its input on a pin at `signal` volts or
    /// joined to nothing, and a lamp circuit of its own on its contact: what is at NO and
    /// at NC, what its input takes, what the board takes, what it says and its armature.
    fn relay_board(number: &str, supply: f64, signal: Option<f64>) -> (f64, f64, f64, f64, Mood, f32) {
        let mut rig = Rig::new(2e-3);
        let (plus, ground) = rig.supply(supply);
        let (part, k) = rig.unit(number);
        rig.tie(&[plus, k[RELAY_BOARD_PLUS]]);
        rig.tie(&[ground, k[RELAY_BOARD_GROUND]]);
        if let Some(volts) = signal {
            let (_, pin) = pin_at(&mut rig, volts, ground);
            rig.tie(&[pin, k[RELAY_BOARD_SIGNAL]]);
        }
        // What it switches has a supply of its own, which shares nothing with the board.
        let (_, lamp) = rig.put(PartKind::Battery { volts: 9.0, ohms: 0.5 });
        let (_, apart) = rig.put(PartKind::Ground);
        let (made, broken) = (rig.resistor(900.0), rig.resistor(450.0));
        rig.tie(&[lamp[1], apart[0], made[1], broken[1]]);
        rig.tie(&[lamp[0], k[RELAY_BOARD_COM]]);
        rig.tie(&[k[RELAY_BOARD_NO], made[0]]);
        rig.tie(&[k[RELAY_BOARD_NC], broken[0]]);
        let mut bench = rig.bench();
        bench.run(60e-3);
        assert_eq!(bench.unsettled(), 0, "{number}");
        let live = live_of(&bench, part, &k);
        (
            bench.volts(made[0]),
            bench.volts(broken[0]),
            bench.amps(part, RELAY_BOARD_SIGNAL),
            bench.amps(part, RELAY_BOARD_PLUS),
            mood(def(number), &live),
            live.unit[0],
        )
    }

    #[test]
    fn a_relay_on_its_board_is_switched_by_a_pin_and_each_kind_by_its_own_level() {
        // The KY-019: a high level pulls it in, from a pin of 5 V and from one of 3.3 V.
        for pin in [5.0, 3.3] {
            let (made, broken, takes, board, how, armature) = relay_board("KY-019", 5.0, Some(pin));
            assert!(made > 8.9 && broken < 0.01 && armature == 1.0, "S at {pin} V: {made} V at NO, {broken} V at NC");
            assert_eq!(how, Mood::Works);
            // The pin gives what 1 kΩ lets into a base, and the board takes the coil's
            // 70 mA and a little for its light.
            let wanted = (pin - 0.7) / 1000.0;
            assert!((takes / wanted - 1.0).abs() < 0.12, "S at {pin} V takes {takes} A, and {wanted} A were reckoned");
            assert!((0.066..0.078).contains(&board), "the board takes {board} A");
        }
        for pin in [Some(0.0), None] {
            let (made, broken, takes, board, how, armature) = relay_board("KY-019", 5.0, pin);
            assert!(made < 0.01 && broken > 8.9 && armature == 0.0, "S at {pin:?}: {made} V at NO, {broken} V at NC");
            assert_eq!(how, Mood::Rests);
            assert!(takes.abs() < 1e-5 && board < 1e-4, "at rest it takes {takes} A from the pin and {board} A in all");
        }
        // On 3.3 V its coil does not pull in, and it says why.
        let (made, _, _, _, how, armature) = relay_board("KY-019", 3.3, Some(3.3));
        assert!(made < 0.01 && armature == 0.0);
        assert_eq!(how, Mood::Wrong);

        // The one with an optocoupler: a low level pulls it in, and the pin takes in the
        // two milliamperes that come through its lights.
        let (made, broken, takes, board, how, armature) = relay_board("Relay module, active low", 5.0, Some(0.0));
        assert!(made > 8.9 && broken < 0.01 && armature == 1.0, "IN low: {made} V at NO, {broken} V at NC");
        assert_eq!(how, Mood::Works);
        assert!((-2.4e-3..-1.3e-3).contains(&takes), "IN low takes {takes} A");
        assert!((0.068..0.082).contains(&board), "the board takes {board} A");
        // High lets it go: at 5 V, at the 3.3 V of a smaller board, and joined to nothing.
        for pin in [Some(5.0), Some(3.3), None] {
            let (made, broken, takes, _, how, armature) = relay_board("Relay module, active low", 5.0, pin);
            assert!(made < 0.01 && broken > 8.9 && armature == 0.0, "IN at {pin:?}: {made} V at NO, {broken} V at NC");
            assert_eq!(how, Mood::Rests, "IN at {pin:?}");
            assert!(takes.abs() < 2e-5, "IN at {pin:?} takes {takes} A");
        }
    }

    /// A MOSFET on its board with `ohms` as its load on `supply` volts, its input on a
    /// pin at `gate` volts: the current of the load, what the MOSFET keeps, what it says.
    fn fet_board(number: &str, supply: f64, ohms: f64, gate: f64) -> (f64, f64, Mood, String) {
        let mut rig = Rig::new(1e-3);
        let (plus, ground) = rig.supply(supply);
        let (part, q) = rig.unit(number);
        let load = rig.resistor(ohms);
        let (_, pin) = pin_at(&mut rig, gate, ground);
        rig.tie(&[plus, q[FET_SUPPLY]]);
        rig.tie(&[ground, q[FET_SUPPLY_GROUND]]);
        rig.tie(&[q[FET_PLUS], load[0]]);
        rig.tie(&[load[1], q[FET_MINUS]]);
        rig.tie(&[pin, q[FET_SIGNAL]]);
        let mut bench = rig.bench();
        bench.run(20e-3);
        assert_eq!(bench.unsettled(), 0, "{number}");
        let live = live_of(&bench, part, &q);
        let said = doing(def(number), &live).expect("it says something");
        (bench.amps(part, FET_MINUS), bench.volts(q[FET_MINUS]) - bench.volts(ground), said.mood, said.says)
    }

    #[test]
    fn the_irf520_on_its_board_is_half_open_from_a_pin_and_the_d4184_is_a_switch() {
        // An ampere of load on 12 V. With the 10 V it is made for, the IRF520 is a switch.
        let (through, keeps, how, says) = fet_board("IRF520 module", 12.0, 12.0, 10.0);
        assert!((0.96..0.98).contains(&through) && (0.25..0.31).contains(&keeps), "{through} A, {keeps} V");
        assert_eq!(how, Mood::Works, "{says}");
        // With the 5 V of a pin it keeps more than a volt, and says that it is half open.
        let (through, keeps, how, says) = fet_board("IRF520 module", 12.0, 12.0, 5.0);
        assert!((0.80..0.93).contains(&through) && (1.0..2.2).contains(&keeps), "{through} A, {keeps} V");
        assert_eq!(how, Mood::Wrong, "{says}");
        assert!(says.contains("Half open") && says.contains("10 V"), "{says}");
        // A small load it switches well enough from 5 V.
        let (through, keeps, how, says) = fet_board("IRF520 module", 12.0, 120.0, 5.0);
        assert!((through - 0.1).abs() < 0.002 && keeps < 0.15, "{through} A, {keeps} V");
        assert_eq!(how, Mood::Works, "{says}");
        // With the 3.3 V of an ESP32 it hardly opens at all.
        let (through, _, how, says) = fet_board("IRF520 module", 12.0, 12.0, 3.3);
        assert!(through < 0.05, "{through} A with 3.3 V at its gate");
        assert_eq!(how, Mood::Wrong, "{says}");
        let (through, _, how, _) = fet_board("IRF520 module", 12.0, 12.0, 0.0);
        assert!(through.abs() < 1e-4);
        assert_eq!(how, Mood::Rests);
        // The D4184 is a switch from 3.3 V and from 5 V: a few thousandths of a volt.
        for gate in [3.3, 5.0] {
            let (through, keeps, how, says) = fet_board("D4184 module", 12.0, 12.0, gate);
            assert!((through - 1.0).abs() < 0.01 && keeps < 0.02, "{gate} V at its input: {through} A, {keeps} V");
            assert_eq!(how, Mood::Works, "{says}");
        }
        // What the panel reckons for a gate voltage is what the solver does with it.
        assert!((Fets::Irf520.ohms_at(5.0).unwrap() - 0.945).abs() < 0.001 && (Fets::Irf520.most_at(5.0) - 1.058).abs() < 0.001);
        assert!(Fets::Irf520.ohms_at(2.9).is_none());
    }

    #[test]
    fn a_mosfet_on_its_board_that_is_given_pulses_says_how_it_divides_its_time() {
        // A quarter of the time on, five hundred times a second.
        let mut rig = Rig::new(1e-3);
        let (plus, ground) = rig.supply(12.0);
        let (part, q) = rig.unit("D4184 module");
        let load = rig.resistor(24.0);
        let (_, pulses) = rig.put(PartKind::FunctionGen {
            shape: WaveShape::Square,
            amplitude: 2.5,
            offset: 2.5,
            freq: 500.0,
            duty: 0.25,
            ohms: 25.0,
            tone: 1000.0,
            depth: 0.5,
        });
        rig.tie(&[plus, q[FET_SUPPLY]]);
        rig.tie(&[ground, q[FET_SUPPLY_GROUND], pulses[1]]);
        rig.tie(&[q[FET_PLUS], load[0]]);
        rig.tie(&[load[1], q[FET_MINUS]]);
        rig.tie(&[pulses[0], q[FET_SIGNAL]]);
        let mut bench = rig.bench();
        bench.run(30e-3);
        assert_eq!(bench.unsettled(), 0);
        let shown = bench.shown(part);
        assert!((shown[FET_SHARE] - 0.25).abs() < 0.011 && (shown[FET_ROUND] - 2e-3).abs() < 2e-5, "{shown:?}");
        assert!((shown[FET_AMPS] - 0.5).abs() < 0.01, "while it is on it passes {} A", shown[FET_AMPS]);
        let said = doing(def("D4184 module"), &live_of(&bench, part, &q)).unwrap();
        assert_eq!(said.mood, Mood::Works);
        assert!(said.says.contains("on 25 % of the time, 500 times a second"), "{}", said.says);
    }

    #[test]
    fn a_uln2003_switches_to_ground_what_a_pin_asks_for_and_keeps_a_volt() {
        // One of its switches, with 50 Ω from a supply of 5 V at its output.
        let run = |pin: f64| {
            let mut rig = Rig::new(1e-3);
            let (plus, ground) = rig.supply(5.0);
            let (part, u) = rig.unit("ULN2003A");
            let load = rig.resistor(50.0);
            let (_, signal) = pin_at(&mut rig, pin, ground);
            let (input, output) = sink_pins(false, 2);
            rig.tie(&[ground, u[SINKS_GROUND]]);
            rig.tie(&[plus, u[SINKS_COM], load[0]]);
            rig.tie(&[load[1], u[output]]);
            rig.tie(&[signal, u[input]]);
            let mut bench = rig.bench();
            bench.run(10e-3);
            assert_eq!(bench.unsettled(), 0);
            let live = live_of(&bench, part, &u);
            (bench.volts(u[output]), bench.amps(part, output), bench.amps(part, input), mood(def("ULN2003A"), &live))
        };
        for pin in [5.0, 3.3] {
            let (keeps, sinks, takes, how) = run(pin);
            assert!((0.75..1.15).contains(&keeps), "a pin of {pin} V: it keeps {keeps} V");
            assert!((sinks - (5.0 - keeps) / 50.0).abs() < 1e-3, "it sinks {sinks} A");
            // Its sheet: 0.93 mA into an input at 3.85 V, through the 2.7 kΩ inside.
            let wanted = (pin - 1.4) / 2700.0;
            assert!((takes / wanted - 1.0).abs() < 0.15, "a pin of {pin} V gives {takes} A, and {wanted} A were reckoned");
            assert_eq!(how, Mood::Works);
        }
        let (keeps, sinks, _, how) = run(0.0);
        assert!(keeps > 4.99 && sinks.abs() < 1e-5, "off: {keeps} V and {sinks} A");
        assert_eq!(how, Mood::Rests);
    }

    #[test]
    fn the_diodes_of_a_uln2003_take_the_kick_of_a_coil() {
        // A coil of a stepper at one output, switched on and off: with COM on the supply
        // the output rises a diode above it and no further; with COM open it leaps.
        let run = |guarded: bool| {
            let mut rig = Rig::new(2e-3);
            let (plus, ground) = rig.supply(5.0);
            let (_, u) = rig.unit("ULN2003A");
            let (_, coil) = rig.put(PartKind::Inductor { henries: 45e-3, ohms: 50.0, make: Default::default() });
            let (_, drive) = rig.put(PartKind::FunctionGen {
                shape: WaveShape::Square,
                amplitude: 2.5,
                offset: 2.5,
                freq: 50.0,
                duty: 0.5,
                ohms: 25.0,
                tone: 1000.0,
                depth: 0.5,
            });
            let (input, output) = sink_pins(false, 0);
            rig.tie(&[ground, u[SINKS_GROUND], drive[1]]);
            rig.tie(&[plus, coil[0]]);
            rig.tie(&[coil[1], u[output]]);
            rig.tie(&[drive[0], u[input]]);
            if guarded {
                rig.tie(&[plus, u[SINKS_COM]]);
            }
            let mut bench = rig.bench();
            let mut highest = 0.0f64;
            bench.watch(60e-3, 3000, |bench| highest = highest.max(bench.volts(u[output])));
            highest
        };
        let guarded = run(true);
        assert!((5.3..7.5).contains(&guarded), "with COM on the supply the output goes up to {guarded} V");
        let open = run(false);
        assert!(open > 25.0, "with COM open it goes up to {open} V only");
    }

    /// A 28BYJ-48 on its board, on 5 V, with a pin of a board at each input.
    struct Stepping {
        bench: Bench,
        motor: PartId,
        wires: Vec<P>,
        pins: [PartId; 4],
        high: [bool; 4],
    }

    impl Stepping {
        fn new() -> Self {
            let mut rig = Rig::new(2e-3);
            let (plus, ground) = rig.supply(5.0);
            let (_, board) = rig.unit("ULN2003 board");
            let (motor, wires) = rig.unit("28BYJ-48");
            rig.tie(&[plus, board[SINK_BOARD_PLUS]]);
            rig.tie(&[ground, board[SINK_BOARD_GROUND]]);
            let mut pins = Vec::new();
            for coil in 0..4 {
                let (input, output) = sink_pins(true, coil);
                let (pin, at) = pin_at(&mut rig, 0.0, ground);
                rig.tie(&[at, board[input]]);
                rig.tie(&[board[output], wires[coil]]);
                pins.push(pin);
            }
            rig.tie(&[board[SINK_BOARD_RED], wires[STEPPER_COM]]);
            Self {
                bench: rig.bench(),
                motor,
                wires,
                pins: [pins[0], pins[1], pins[2], pins[3]],
                high: [false; 4],
            }
        }

        /// Sets the four inputs, and lets so much time pass.
        fn hold(&mut self, high: [bool; 4], seconds: f64) {
            for coil in 0..4 {
                if high[coil] != self.high[coil] {
                    self.bench.change(self.pins[coil], &PartKind::Battery { volts: if high[coil] { 5.0 } else { 0.0 }, ohms: 25.0 });
                }
            }
            self.high = high;
            self.bench.run(seconds);
        }

        /// So many steps at so many a second, two neighbouring coils on at a time, as the
        /// Stepper library steps it: forwards, or backwards for a negative count.
        fn step(&mut self, count: i32, rate: f64) {
            for step in 0..count.abs() {
                let at = (if count > 0 { step + 1 } else { -(step + 1) }).rem_euclid(4) as usize;
                let mut high = [false; 4];
                high[at] = true;
                high[(at + 1) % 4] = true;
                self.hold(high, 1.0 / rate);
            }
        }

        fn shown(&self) -> crate::unitlive::Shown {
            self.bench.shown(self.motor)
        }

        fn says(&self) -> Doing {
            doing(def("28BYJ-48"), &live_of(&self.bench, self.motor, &self.wires)).expect("it says something")
        }
    }

    #[test]
    fn a_stepper_makes_one_step_for_every_change_of_its_coils_and_2038_of_them_are_a_turn() {
        let per_turn = 32.0 * 63.683_95;
        let mut rig = Stepping::new();
        // No coil on: it holds nothing, and says so.
        rig.hold([false; 4], 20e-3);
        assert_eq!((rig.shown()[STEPPER_DOES], rig.says().mood), (STEPPER_LIMP, Mood::Rests));
        // Two coils on: it holds, and each takes what 50 Ω take of 5 V less the volt its
        // switch keeps.
        rig.hold([true, true, false, false], 0.1);
        let shown = rig.shown();
        assert_eq!((shown[STEPPER_DOES], shown[STEPPER_COILS]), (STEPPER_HOLDS, 3.0), "{shown:?}");
        for coil in 0..2 {
            let takes = rig.bench.amps(rig.motor, coil).abs();
            assert!((0.074..0.088).contains(&takes), "coil {coil} takes {takes} A");
        }
        assert_eq!(rig.says().mood, Mood::Works);
        let heat = rig.bench.heat(rig.motor);
        assert!((0.55..0.75).contains(&heat), "holding, it turns {heat} W into heat");
        // A hundred steps a second, 204 of them: a tenth of a turn, to within a step.
        let before = f64::from(rig.shown()[STEPPER_TURNS]);
        rig.step(204, 100.0);
        let made = (f64::from(rig.shown()[STEPPER_TURNS]) - before) * per_turn;
        assert!((made - 204.0).abs() < 1.0, "204 steps were asked for, and {made} were made");
        let shown = rig.shown();
        assert_eq!(shown[STEPPER_DOES], STEPPER_FOLLOWS, "{shown:?}");
        let pace = 100.0 * 60.0 / per_turn;
        assert!((f64::from(shown[STEPPER_PACE]) - pace).abs() < 0.2 && (f64::from(shown[STEPPER_ASKED]) - pace).abs() < 0.2, "{shown:?} for {pace} turns a minute");
        assert_eq!(rig.says().mood, Mood::Works);
        // And back again, to where it was.
        rig.step(-204, 100.0);
        let back = (f64::from(rig.shown()[STEPPER_TURNS]) - before) * per_turn;
        assert!(back.abs() < 1.0, "back where it began, less {back} steps");
        assert!(rig.shown()[STEPPER_PACE] < 0.0);
        assert_eq!(rig.bench.unsettled(), 0);
    }

    #[test]
    fn a_stepper_that_is_asked_for_more_than_it_can_follow_stands_still_and_says_so() {
        let per_turn = 32.0 * 63.683_95;
        // Fifteen turns a minute, which every sketch asks of it: 512 steps a second.
        let mut rig = Stepping::new();
        rig.hold([true, true, false, false], 0.1);
        rig.step(512, 512.0);
        let made = f64::from(rig.shown()[STEPPER_TURNS]) * per_turn;
        assert!((made - 512.0).abs() < 2.0, "at 512 steps a second it made {made} of 512");
        assert_eq!(rig.shown()[STEPPER_DOES], STEPPER_FOLLOWS);
        // Twice that, from rest: it does not start.
        let mut rig = Stepping::new();
        rig.hold([true, true, false, false], 0.1);
        rig.step(1024, 1024.0);
        let made = f64::from(rig.shown()[STEPPER_TURNS]) * per_turn;
        assert!(made.abs() < 60.0, "at 1024 steps a second it made {made} steps");
        assert_eq!(rig.shown()[STEPPER_DOES], STEPPER_FALLS_BEHIND, "{:?}", rig.shown());
        let said = rig.says();
        assert_eq!(said.mood, Mood::Wrong);
        assert!(said.says.contains("cannot follow"), "{}", said.says);
        // With a load on its shaft it follows a slow pace and not a quick one.
        let mut rig = Stepping::new();
        rig.bench.set_unit(rig.motor, &[0.4, 0.0]);
        rig.hold([true, true, false, false], 0.1);
        rig.step(100, 100.0);
        let slow = f64::from(rig.shown()[STEPPER_TURNS]) * per_turn;
        assert!((slow - 100.0).abs() < 2.0, "loaded, at 100 steps a second, it made {slow} of 100");
        rig.step(256, 512.0);
        let quick = f64::from(rig.shown()[STEPPER_TURNS]) * per_turn - slow;
        assert!(quick.abs() < 40.0, "loaded, at 512 steps a second, it made {quick} of 256");
        // A hand on its shaft: it stays where it is, whatever its coils do.
        let mut rig = Stepping::new();
        rig.bench.set_unit(rig.motor, &[0.0, 1.0]);
        rig.hold([true, true, false, false], 0.05);
        rig.step(50, 100.0);
        assert_eq!(rig.shown()[STEPPER_TURNS], 0.0);
        assert_eq!(rig.says().mood, Mood::Wrong);
    }

    #[test]
    fn a_stepper_whose_pins_are_in_the_wrong_order_goes_nowhere() {
        // Pins 8, 9, 10, 11 given to the library as they stand: it switches its first and
        // third together, and those are the two halves of one winding.
        let per_turn = 32.0 * 63.683_95;
        let mut rig = Stepping::new();
        let wrong = [[true, false, true, false], [false, true, true, false], [false, true, false, true], [true, false, false, true]];
        for step in 0..200 {
            rig.hold(wrong[step % 4], 1.0 / 100.0);
        }
        let made = f64::from(rig.shown()[STEPPER_TURNS]) * per_turn;
        assert!(made.abs() < 12.0, "of 200 steps in the wrong order it made {made}");
        // In the right order, the same pins and the same pace take it round.
        let mut rig = Stepping::new();
        rig.step(200, 100.0);
        let made = f64::from(rig.shown()[STEPPER_TURNS]) * per_turn;
        assert!((made - 200.0).abs() < 1.5, "of 200 steps in the right order it made {made}");
    }

    /// A cell on a load of so many ohms, with `set` set on it: the drawing, the cell and
    /// its legs. The solver may step a hundredth of a second: nothing here moves faster.
    fn cell_rig(number: &str, ohms: f64, set: &[f64]) -> (Rig, PartId, Vec<P>) {
        let mut rig = Rig::new(0.25);
        let (cell, pins) = rig.unit(number);
        if let Some(PartKind::Unit { set: held, .. }) = rig.doc.part_mut(cell).map(|part| &mut part.kind) {
            *held = set.to_vec();
        }
        let (_, load) = rig.put(PartKind::Resistor { ohms, watts: 50.0, make: Default::default() });
        let ground = rig.put(PartKind::Ground).1;
        rig.tie(&[pins[CELL_PLUS], load[0]]);
        rig.tie(&[pins[CELL_MINUS], load[1], ground[0]]);
        (rig, cell, pins)
    }

    /// What a cell gives and what is inside it are read off its table: full, half and
    /// empty by hand. And for every cell of the catalogue its voltage only falls and what
    /// is inside it only grows as it empties, with what is printed on it in between.
    #[test]
    fn a_cell_gives_less_and_keeps_more_inside_as_it_empties() {
        let block = def("6LR61");
        assert!((block.cell_emf(1.0) - 9.72).abs() < 1e-9 && (block.cell_emf(0.9) - 8.76).abs() < 1e-9);
        // Half way between 60 % and 40 %: six cells of 1.275 V. Empty: six of 0.86 V.
        assert!((block.cell_emf(0.5) - 7.65).abs() < 1e-9 && (block.cell_emf(0.0) - 5.16).abs() < 1e-9);
        // 1.7 Ω fresh. Half taken: 1.7 Ω × (1 + 13 × 0.25). Empty: fourteen times 1.7 Ω.
        assert!((block.cell_ohms(1.0) - 1.7).abs() < 1e-9 && (block.cell_ohms(0.5) - 1.7 * 4.25).abs() < 1e-9);
        assert!((block.cell_ohms(0.0) - 23.8).abs() < 1e-9);
        // And in the cold more of it stays inside: 1.7 Ω at 21 °C, where its sheet has it,
        // and e to the 10 kJ/mol over R times (1/253.15 K - 1/294.15 K) as much at -20 °C.
        let colder = (10_000.0 / 8.314_462_618 * (1.0 / 253.15 - 1.0 / 294.15f64)).exp();
        assert!((block.cell_ohms_at(1.0, 21.0) - 1.7).abs() < 1e-12 && (block.cell_ohms_at(1.0, -20.0) - 1.7 * colder).abs() < 1e-9 && (1.9..2.0).contains(&colder), "{colder}");
        let mut cells = 0;
        for unit in UNITS {
            let Model::Cell { chem, cells: row, amp_hours, ohms, most } = unit.model else {
                continue;
            };
            cells += 1;
            let printed = f64::from(row)
                * match chem {
                    Chem::Alkaline => 1.5,
                    Chem::LithiumCoin => 3.0,
                    Chem::LithiumIon => 3.6,
                    Chem::NickelHydride => 1.2,
                };
            assert!(unit.cell_emf(0.0) < printed && printed < unit.cell_emf(1.0), "{}: {printed} V is printed on it", unit.number);
            assert!(amp_hours > 0.0 && ohms > 0.0 && most > 0.0, "{}", unit.number);
            for step in 0..100 {
                let (more, less) = (f64::from(step + 1) / 100.0, f64::from(step) / 100.0);
                assert!(unit.cell_emf(more) >= unit.cell_emf(less) && unit.cell_ohms(more) <= unit.cell_ohms(less), "{} at {less}", unit.number);
            }
        }
        assert_eq!(cells, 8, "the cells of the catalogue");
    }

    /// A fresh block of 9 V on 360 Ω: 9.72 V behind 1.7 Ω, so by hand 9.72 V × 360 / 361.7
    /// across the load. Told not to run down, it stays as full as it was put in.
    #[test]
    fn a_fresh_cell_under_a_load_stands_where_the_sum_says() {
        let (rig, cell, pins) = cell_rig("6LR61", 360.0, &[1.0, 0.0]);
        let mut bench = rig.bench();
        bench.run(0.5);
        let by_hand = 9.72 * 360.0 / 361.7;
        let across = bench.volts(pins[CELL_PLUS]);
        assert!((across - by_hand).abs() < 1e-3 * by_hand, "{across} V, and by hand {by_hand} V");
        let shown = bench.shown(cell);
        assert_eq!(shown[CELL_LEFT], 1.0);
        assert!((f64::from(shown[CELL_AMPS]) - by_hand / 360.0).abs() < 1e-5, "{} A", shown[CELL_AMPS]);
        let says = doing(def("6LR61"), &live_of(&bench, cell, &pins)).expect("a cell says what it does");
        assert!(says.mood == Mood::Works && says.says.starts_with("Giving 26.") && says.says.contains("100 % of what it holds is left"), "{}", says.says);
        // On 5 Ω it is asked for three times what it is made to give.
        let (rig, cell, pins) = cell_rig("6LR61", 5.0, &[1.0, 0.0]);
        let mut bench = rig.bench();
        bench.run(0.2);
        let says = doing(def("6LR61"), &live_of(&bench, cell, &pins)).expect("a cell says what it does");
        assert!(says.mood == Mood::Wrong && says.says.contains("more than the 500 mA it is made for"), "{}", says.says);
    }

    /// The sheet of a 9 V block draws what it gives down to 4.8 V at three steady drains:
    /// 604 mAh at 10 mA, 565 at 25 and 445 at 50, the bars of its chart as they are drawn.
    /// The harder it is drawn on, the more of what it holds is still on its way when its
    /// voltage has become too little. Run down an hour in a second on three resistors
    /// that draw about those currents, a little less as the block empties.
    #[test]
    fn a_block_of_nine_volts_holds_less_the_harder_it_is_drawn_on() {
        let mut gave = Vec::new();
        // What each should give was worked out a second time, outside this program
        // (`tools/cells_second.py`), in steps a tenth as long: 608.0 mAh on 750 Ω, 588.8
        // on 300 Ω and 491.3 on 150 Ω. The two have to agree to a hundredth. On a resistor
        // the current falls with the voltage, so the block gives somewhat more than its
        // sheet draws for the current it began with: within an eighth of the chart.
        for (ohms, second, sheet) in [(750.0, 0.6080, 0.604), (300.0, 0.5888, 0.565), (150.0, 0.4913, 0.445)] {
            let (rig, cell, pins) = cell_rig("6LR61", ohms, &[1.0, 3600.0]);
            let mut bench = rig.bench();
            let mut left = 1.0;
            for _ in 0..40_000 {
                bench.run(0.002);
                if bench.volts(pins[CELL_PLUS]) < 4.8 {
                    break;
                }
                left = f64::from(bench.shown(cell)[CELL_LEFT]);
            }
            let amp_hours = (1.0 - left) * 0.62;
            assert!((amp_hours - second).abs() < 0.01 * second, "on {ohms} Ω it gave {amp_hours} Ah before it fell under 4.8 V, and worked a second time {second} Ah");
            assert!((amp_hours / sheet - 1.0).abs() < 0.125, "on {ohms} Ω it gave {amp_hours} Ah, and its sheet draws {sheet} Ah");
            gave.push(amp_hours);
        }
        assert!(gave[0] > gave[1] && gave[1] > gave[2], "{gave:?}");
    }

    /// An alkaline cell with no circuit round it, drawn on steadily or by turns (`turns`:
    /// so many seconds on, so many off) at a temperature: its charge, its table and what
    /// is inside it, a second of its own time at a go. What it gives before it stands
    /// under `cut` volts for each of its cells, Ah.
    fn drawn_on(number: &str, amps: f64, turns: Option<(f64, f64)>, celsius: f64, cut: f64) -> f64 {
        let unit = def(number);
        let Model::Cell { amp_hours, cells, .. } = unit.model else {
            panic!("{number} is no cell");
        };
        let cut = cut * f64::from(cells);
        let (rate, drain, second) = (unit.cell_comes_up(celsius), amps / amp_hours, 1.0 / 3600.0);
        let stands = |charge: &Charge| unit.cell_emf(charge.level()) - amps * unit.cell_ohms_at(charge.left, celsius);
        let mut charge = Charge::new(1.0);
        let (mut given, mut on_for) = (0.0, 0.0);
        loop {
            let before = stands(&charge);
            charge.pass(drain, second, rate, 0.0);
            let after = stands(&charge);
            if after < cut {
                return given + amps * second * ((before - cut) / (before - after)).clamp(0.0, 1.0);
            }
            given += amps * second;
            on_for += 1.0;
            if let Some((on, off)) = turns.filter(|(on, _)| on_for >= *on) {
                let _ = on;
                charge.pass(0.0, off / 3600.0, rate, 0.0);
                on_for = 0.0;
            }
            assert!(given < 2.0 * amp_hours, "{number} at {amps} A never stood under {cut} V");
        }
    }

    /// What Energizer's handbook of the alkaline cell draws for an AA cell, read off the
    /// drawings themselves (`docs/RESEARCH.md`, 20): what it gives down to 0.8 V at five
    /// steady drains, at three drains taken ten seconds in every hundred, and at 250 mA in
    /// the cold. Kislap is held to a second working of its own model to a half per cent
    /// (`tools/cells_second.py`), and that model to the handbook: within a ninth for a
    /// steady drain, a sixth by turns, and a twentieth in the cold. The 9 V block is held
    /// to the three bars of its own sheet, with the figures of the AA cell.
    #[test]
    fn an_alkaline_cell_gives_what_its_handbook_draws() {
        let agree = |what: &str, gave: f64, second: f64, sheet: f64, within: f64| {
            assert!((gave / second - 1.0).abs() < 0.005, "{what}: {gave} Ah, and worked a second time {second} Ah");
            assert!((gave / sheet - 1.0).abs() < within, "{what}: {gave} Ah, and its maker draws {sheet} Ah");
        };
        // Steadily. Where the handbook has two charts for a drain, the middle of the two.
        for (amps, second, sheet) in [(0.025, 2.852, 2.848), (0.1, 2.356, 2.469), (0.25, 1.955, 1.844), (0.5, 1.428, 1.3415), (1.0, 0.808, 0.903)] {
            agree(&format!("an AA cell at {amps} A"), drawn_on("LR6", amps, None, 21.0, 0.8), second, sheet, 0.11);
        }
        // By turns, ten seconds on and ninety off: more than steadily, because it comes
        // back in between.
        for (amps, second, sheet) in [(0.25, 2.302, 2.297), (0.5, 1.789, 1.854), (1.0, 1.183, 1.394)] {
            let gave = drawn_on("LR6", amps, Some((10.0, 90.0)), 21.0, 0.8);
            agree(&format!("an AA cell at {amps} A by turns"), gave, second, sheet, 0.16);
            assert!(gave > 1.15 * drawn_on("LR6", amps, None, 21.0, 0.8), "at {amps} A it gave no more by turns: {gave} Ah");
        }
        // In the cold, at 250 mA: less than half at 0 °C, an eighth at -20 °C.
        for (celsius, second, sheet) in [(0.0, 0.878, 0.875), (-20.0, 0.254, 0.245)] {
            agree(&format!("an AA cell at 250 mA and {celsius} °C"), drawn_on("LR6", 0.25, None, celsius, 0.8), second, sheet, 0.05);
        }
        // The block of 9 V, down to 4.8 V.
        for (amps, second, sheet) in [(0.010, 0.601, 0.6037), (0.025, 0.528, 0.565), (0.050, 0.454, 0.445)] {
            agree(&format!("a 9 V block at {amps} A"), drawn_on("6LR61", amps, None, 21.0, 0.8), second, sheet, 0.07);
        }
        // A cell of another kind holds nothing back: the same at any drain it is made for,
        // but for what stays inside it.
        let light = drawn_on("INR18650-25R", 0.5, None, 21.0, 3.0);
        let heavy = drawn_on("INR18650-25R", 10.0, None, 21.0, 3.0);
        assert!((light - 2.5).abs() < 0.02 && heavy > 0.9 * light, "{light} Ah at 0.5 A and {heavy} Ah at 10 A");
    }

    /// A cell that rests comes back. Two hours at 500 mA take 0.345 of what an AA cell
    /// holds, and leave another 0.325 of it deep inside, on its way: the sum of the ten
    /// terms, each as far as it gets in two hours. So it stands as a cell with 0.330
    /// left, at 1.240 V with nothing drawn. An hour of rest later only the slowest term is
    /// still there, a fifth of what it was (e to the minus 1.6): 0.042 is held back, it
    /// stands as a cell with 0.613 left, at 1.286 V, and nothing was drawn meanwhile.
    #[test]
    fn a_cell_that_rests_comes_back() {
        let unit = def("LR6");
        let rate = unit.cell_comes_up(21.0);
        assert_eq!(rate, Some(1.6));
        let mut charge = Charge::new(1.0);
        charge.pass(0.5 / 2.9, 2.0, rate, 0.0);
        assert!((charge.left - 0.65517).abs() < 1e-5 && (charge.held() - 0.32522).abs() < 1e-5, "{} left, {} held", charge.left, charge.held());
        let tired = unit.cell_emf(charge.level());
        assert!((tired - 1.2402).abs() < 1e-4, "{tired} V");
        // In many small steps it ends in the same place as in one.
        let mut stepped = Charge::new(1.0);
        for _ in 0..7_200 {
            stepped.pass(0.5 / 2.9, 1.0 / 3600.0, rate, 0.0);
        }
        assert!((stepped.left - charge.left).abs() < 1e-9 && (stepped.held() - charge.held()).abs() < 1e-9, "{stepped:?} and {charge:?}");
        charge.pass(0.0, 1.0, rate, 0.0);
        assert!((charge.left - 0.65517).abs() < 1e-5 && (charge.held() - 0.04183).abs() < 1e-5, "{} left, {} held", charge.left, charge.held());
        let rested = unit.cell_emf(charge.level());
        assert!((rested - 1.2857).abs() < 1e-4 && rested > tired + 0.03, "{rested} V after {tired} V");
        // What an edit to the circuit keeps of it: how much is left and how much is held
        // back, spread as a steady drain leaves it.
        let kept = Charge::held_back(charge.left, charge.held());
        assert!((kept.held() - charge.held()).abs() < 1e-12 && kept.left == charge.left);
        // A cell that holds nothing back is the same after any rest.
        let mut other = Charge::new(1.0);
        other.pass(0.2, 2.0, def("INR18650-25R").cell_comes_up(21.0), 0.0);
        assert!(other.held() == 0.0 && (other.left - 0.6).abs() < 1e-12, "{other:?}");
    }

    /// And in a circuit: an AA cell on 2.2 Ω for two hours, an hour in a second, then
    /// with its load taken off. What stands across it rises by itself, the share that is
    /// held back falls to a quarter and less, and it says that it is coming back.
    #[test]
    fn a_cell_in_a_circuit_comes_back_when_its_load_is_taken_off() {
        let (mut rig, cell, pins) = cell_rig("LR6", 2.2, &[1.0, 3600.0]);
        let mut bench = rig.bench();
        bench.run(2.0);
        let shown = bench.shown(cell);
        let (left, held) = (shown[CELL_LEFT], shown[CELL_HELD]);
        assert!((0.6..0.75).contains(&left) && (0.2..0.4).contains(&held), "{left} left, {held} held back");
        let says = doing(def("LR6"), &live_of(&bench, cell, &pins)).expect("a cell says what it does");
        assert!(says.mood == Mood::Works && says.says.starts_with("Giving "), "{}", says.says);
        for part in &mut rig.doc.parts {
            if let PartKind::Resistor { ohms, .. } = &mut part.kind {
                *ohms = 10e6;
            }
        }
        let mut after = bench.goes_on(&rig.doc);
        after.run(0.001);
        let at_once = after.volts(pins[CELL_PLUS]);
        // What was held back is still held back, but for what came up in those four
        // seconds of its own: the quickest terms fade in less than a minute.
        assert!((after.shown(cell)[CELL_LEFT] - left).abs() < 1e-3 && (held - 0.02..=held).contains(&after.shown(cell)[CELL_HELD]), "{:?}", after.shown(cell));
        let says = doing(def("LR6"), &live_of(&after, cell, &pins)).expect("a cell says what it does");
        assert!(says.mood == Mood::Rests && says.says.contains("it is coming back"), "{}", says.says);
        after.run(1.0);
        let rested = after.volts(pins[CELL_PLUS]);
        assert!(rested > at_once + 0.02, "{rested} V after an hour of rest, {at_once} V at once");
        assert!(after.shown(cell)[CELL_HELD] < 0.3 * held && (after.shown(cell)[CELL_LEFT] - left).abs() < 1e-3, "{:?}", after.shown(cell));
    }

    /// On the shelf a cell loses what its kind loses in a year: an alkaline cell 2 % at
    /// 20 °C, 0.35 % at 0 °C and 4.4 % at 40 °C (the three lines of the chart of the
    /// handbook), and between two of them what lies between them in the logarithm; a coin
    /// 1 %, by its sheet; a NiMH cell of the kind that keeps, 3.5 %; and a lithium-ion
    /// cell nothing, because its sheet says nothing of a room.
    #[test]
    fn a_cell_on_the_shelf_loses_what_its_kind_loses() {
        let year = 365.25 * 24.0;
        for (number, celsius, loses) in [
            ("LR6", 20.0, 0.02),
            ("LR6", 0.0, 0.0035),
            ("LR6", 40.0, 0.044),
            ("LR6", 30.0, (0.02f64 * 0.044).sqrt()),
            ("6LR61", 20.0, 0.02),
            ("CR2032", 21.0, 0.01),
            ("BK-3MCC", 21.0, 0.035),
            ("INR18650-25R", 21.0, 0.0),
        ] {
            let unit = def(number);
            let mut charge = Charge::new(1.0);
            charge.pass(0.0, year, unit.cell_comes_up(celsius), unit.cell_shelf(celsius));
            assert!((1.0 - charge.left - loses).abs() < 1e-9, "{number} at {celsius} °C lost {} in a year", 1.0 - charge.left);
            assert_eq!(charge.held(), 0.0, "{number}: nothing was drawn");
        }
    }

    /// A cell is as cold as the room where parts drift as they warm, and as its sheet has
    /// it (21 °C) where they do not. An AA cell on 4.7 Ω gives 2138 mAh down to 0.8 V in a
    /// room, 1109 at 0 °C and 366 at -20 °C: worked a second time outside this program
    /// (`tools/cells_second.py`), with the two activation energies that the curves of the
    /// handbook at 0 °C and at -20 °C were fitted with.
    #[test]
    fn a_cell_is_as_cold_as_the_room_where_parts_drift_as_they_warm() {
        let run_down = |heat: bool, room: f64| {
            let (mut rig, cell, pins) = cell_rig("LR6", 4.7, &[1.0, 3600.0]);
            rig.doc.heat = heat;
            rig.doc.room = room;
            let mut bench = rig.bench();
            let mut left = 1.0;
            for _ in 0..10_000 {
                bench.run(0.002);
                if bench.volts(pins[CELL_PLUS]) < 0.8 {
                    break;
                }
                left = f64::from(bench.shown(cell)[CELL_LEFT]);
            }
            ((1.0 - left) * 2.9, bench.shown(cell)[CELL_WARM])
        };
        for (heat, room, second, warm) in [(false, 25.0, 2.138, 21.0), (true, 0.0, 1.109, 0.0), (true, -20.0, 0.366, -20.0), (false, -20.0, 2.138, 21.0)] {
            let (gave, is) = run_down(heat, room);
            assert!((gave / second - 1.0).abs() < 0.015, "with the room at {room} °C it gave {gave} Ah, and worked a second time {second} Ah");
            assert_eq!(is, warm, "with the room at {room} °C");
        }
    }

    /// Where its sheet stops counting a cell has a little more in it, and its voltage goes
    /// with that. A coin cell of 0.235 Ah on 1 kΩ gives some 2.8 mA: run down an hour in
    /// a second it is at nothing left after about 84 hours. What it has then, 2 V, falls
    /// to a twentieth of that in another eleven hours or so (the last 3 % of what it
    /// holds, drawn through 1 kΩ, go as a capacitor empties: with a time of 3.7 hours).
    /// After that nothing comes out of it, however long it is left on its load.
    #[test]
    fn a_cell_that_is_spent_gives_nothing() {
        let (rig, cell, pins) = cell_rig("CR2032", 1000.0, &[1.0, 3600.0]);
        let mut bench = rig.bench();
        let (mut emptied, mut spent) = (None, None);
        for hour in 1..=200 {
            bench.run(1.0);
            let shown = bench.shown(cell);
            if emptied.is_none() && shown[CELL_LEFT] <= 0.0 {
                emptied = Some(hour);
            }
            if shown[CELL_EMF] < 0.1 {
                spent = Some(hour);
                break;
            }
        }
        let (emptied, spent) = (emptied.expect("it runs down"), spent.expect("and what it has goes"));
        assert!((76..=92).contains(&emptied), "empty after {emptied} hours");
        assert!((emptied + 8..=emptied + 15).contains(&spent), "empty after {emptied} hours, spent after {spent}");
        bench.run(30.0);
        let shown = bench.shown(cell);
        assert!(shown[CELL_LEFT] < 0.0 && f64::from(shown[CELL_LEFT]) >= -CELL_BEYOND - 1e-6, "{}", shown[CELL_LEFT]);
        assert!(bench.volts(pins[CELL_PLUS]).abs() < 1e-3 && shown[CELL_AMPS].abs() < 1e-6, "{} V, {} A", bench.volts(pins[CELL_PLUS]), shown[CELL_AMPS]);
        let says = doing(def("CR2032"), &live_of(&bench, cell, &pins)).expect("a cell says what it does");
        assert!(says.mood == Mood::Rests && says.says.starts_with("Spent: "), "{}", says.says);
        // And a change to the drawing does not fill a spent cell again.
        let mut after = bench.goes_on(&rig.doc);
        after.run(0.01);
        assert!(after.shown(cell)[CELL_LEFT] < 0.0, "{}", after.shown(cell)[CELL_LEFT]);
        // Another one put in its place does, as full as is set: here by half.
        after.set_unit(cell, &[0.5, 0.0, 1.0]);
        after.run(0.01);
        let shown = after.shown(cell);
        assert!((shown[CELL_LEFT] - 0.5).abs() < 1e-6 && shown[CELL_FRESH] == 1.0, "{} left, the {} after the first", shown[CELL_LEFT], shown[CELL_FRESH]);
        assert!((after.volts(pins[CELL_PLUS]) - 2.925 * 1000.0 / (1000.0 + 15.0 * (1.0 + 1.7 * 0.25))).abs() < 1e-3, "{} V", after.volts(pins[CELL_PLUS]));
    }

    /// A cell that is used once is not filled by a current into it, and says so. One that
    /// is charged again fills: a lithium-ion cell of 2.5 Ah, half full, on 5 V through
    /// 1 Ω takes 1.13 A at first and a little less as it fills, and half an hour of that
    /// is a fifth of what it holds.
    #[test]
    fn a_cell_fills_again_only_if_it_is_of_a_kind_that_is_charged() {
        let charger = |number: &str, volts: f64, ohms: f64| {
            let mut rig = Rig::new(0.25);
            let (cell, pins) = rig.unit(number);
            if let Some(PartKind::Unit { set: held, .. }) = rig.doc.part_mut(cell).map(|part| &mut part.kind) {
                *held = vec![0.5, 3600.0];
            }
            let (_, supply) = rig.put(PartKind::Battery { volts, ohms });
            let ground = rig.put(PartKind::Ground).1;
            rig.tie(&[pins[CELL_PLUS], supply[0]]);
            rig.tie(&[pins[CELL_MINUS], supply[1], ground[0]]);
            (rig.bench(), cell, pins)
        };
        let (mut bench, cell, pins) = charger("INR18650-25R", 5.0, 1.0);
        bench.run(0.01);
        let by_hand = (5.0 - 0.5 * (3.87 + 3.79)) / (1.0 + 0.025 * 1.25);
        assert!((bench.shown(cell)[CELL_AMPS] as f64 + by_hand).abs() < 0.01 * by_hand, "{} A, and by hand {by_hand} A into it", bench.shown(cell)[CELL_AMPS]);
        bench.run(0.5);
        let left = bench.shown(cell)[CELL_LEFT];
        assert!((0.69..0.74).contains(&left), "{left}");
        let says = doing(def("INR18650-25R"), &live_of(&bench, cell, &pins)).expect("a cell says what it does");
        assert!(says.mood == Mood::Works && says.says.starts_with("Being charged with "), "{}", says.says);

        let (mut bench, cell, pins) = charger("6LR61", 12.0, 100.0);
        bench.run(1.0);
        // It is not filled: it has what it had, less the 2 % a year that it loses by
        // itself, which are two millionths in this hour.
        let left = f64::from(bench.shown(cell)[CELL_LEFT]);
        assert!((0.5 - 5e-6..=0.5).contains(&left), "{left}");
        let says = doing(def("6LR61"), &live_of(&bench, cell, &pins)).expect("a cell says what it does");
        assert!(says.mood == Mood::Wrong && says.says.contains("is not charged"), "{}", says.says);
    }

    /// A change to the drawing while it runs does not put a full cell in: it goes on from
    /// what was left. Another share set on it is another cell.
    #[test]
    fn a_cell_goes_on_from_what_was_left_when_the_circuit_is_changed() {
        // An AA cell on 10 Ω gives about 0.14 A: three hours of that are 0.42 of its 2.9 Ah.
        let (mut rig, cell, _) = cell_rig("LR6", 10.0, &[1.0, 3600.0]);
        let mut bench = rig.bench();
        bench.run(3.0);
        let left = bench.shown(cell)[CELL_LEFT];
        assert!((0.8..0.9).contains(&left), "{left}");
        let _ = rig.resistor(1000.0);
        let mut after = bench.goes_on(&rig.doc);
        after.run(0.01);
        assert!((after.shown(cell)[CELL_LEFT] - left).abs() < 0.005, "{} after {left}", after.shown(cell)[CELL_LEFT]);
        after.set_unit(cell, &[0.5, 3600.0]);
        after.run(0.01);
        assert!((after.shown(cell)[CELL_LEFT] - 0.5).abs() < 0.005, "{}", after.shown(cell)[CELL_LEFT]);
    }
}
