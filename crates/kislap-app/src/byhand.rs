//! The sums of the textbook, held against the bench.
//!
//! `sums.rs` works every sum that is written anywhere again, and `practice.rs` builds every
//! practice problem and holds its answer by hand against what its circuit does. Both are
//! about steady circuits and about figures somebody typed. What a student reckons by hand
//! goes further: how fast a capacitor charges, what a filter leaves of a tone, where a coil
//! and a capacitor ring, what a rectifier gives and how much it ripples, how fast a 555
//! blinks, and what an op-amp makes of its two resistors. If Kislap disagreed with one of
//! those sums, a student who trusts the sum would be told by the screen that the sum is
//! wrong, and one who trusts the screen would learn a wrong sum.
//!
//! So each of them is tried here. The circuit is built from the parts of the application
//! as they come off the list (a 1N4148, an LM741, an NE555), wired pin to pin, and run as
//! the application runs it. What is measured is measured as the application measures: a
//! voltage between two points, the current into a leg, and of what moves the readings of
//! the oscilloscope itself (`kislap_sim::analyze`), or the part of a trace that is a sine
//! of the frequency that was fed in, with its phase. The sum is worked out beside it, from
//! the values of the parts, in the way the book has it. The two have to agree to within
//! what is said with each: a thousandth where the sum is exact, a few hundredths where the
//! book rounds (a diode drops 0.7 V), and that room is written down with it.
//!
//! Every sum that was held prints a line that begins with `held:`. `tools\check.ps1` counts
//! them in its step `byhand`, and `tools\byhand_ledger.py` writes them into
//! `docs/CALCULATIONS.md`, where they can be read: the circuit, the sum, what it comes to
//! by hand, what the bench gave, and how far apart the two were.

use crate::doc::{CapKind, Doc, LedColor, OpAmpType, PartId, PartKind, ResKind, WaveShape, Wire, P};
use crate::library;
use crate::live::Bench;
use crate::netlist::{Issue, Netlist};
use kislap_sim::{analyze, format_reading, DeviceKind, WaveStats};
use std::f64::consts::{PI, SQRT_2, TAU};

/// The sums of one kind, as they are held: each a line, and those that were not.
struct Ledger {
    about: &'static str,
    held: usize,
    wrong: Vec<String>,
}

/// What stands for a figure in a line of the ledger.
fn written(value: f64, unit: &str) -> String {
    match unit {
        "°" => format!("{value:.2}°"),
        "×" => format!("{value:.4} times"),
        "%" => format!("{:.2} %", 100.0 * value),
        // Hours are counted in hours, however many there are.
        "h" if value.abs() >= 100.0 => format!("{value:.0} h"),
        "h" => format!("{value:.2} h"),
        _ => format_reading(value, unit).trim().to_owned(),
    }
}

/// An angle as the smallest turn that gives it: between half a turn back and half a turn on.
fn turn(degrees: f64) -> f64 {
    let within = degrees.rem_euclid(360.0);
    if within > 180.0 {
        within - 360.0
    } else {
        within
    }
}

impl Ledger {
    fn new(about: &'static str) -> Self {
        Self {
            about,
            held: 0,
            wrong: Vec::new(),
        }
    }

    fn note(&mut self, well: bool, circuit: &str, sum: &str, by_hand: String, measured: String, apart: String) {
        let line = format!("{} | {circuit} | {sum} | {by_hand} | {measured} | {apart}", self.about);
        if well {
            println!("held: {line}");
            self.held += 1;
        } else {
            println!("NOT held: {line}");
            self.wrong.push(line);
        }
    }

    /// Holds what the bench gave to what the sum gives, to within `room` as a share of it.
    fn hold(&mut self, circuit: &str, sum: &str, by_hand: f64, measured: f64, unit: &str, room: f64) {
        let apart = (measured - by_hand).abs() / by_hand.abs().max(1e-30);
        self.note(
            apart <= room,
            circuit,
            sum,
            written(by_hand, unit),
            written(measured, unit),
            format!("{:.2} % apart, {} % allowed", 100.0 * apart, 100.0 * room),
        );
    }

    /// The same where a share says nothing, an angle or a thing that should be nought: to
    /// within `room` of the unit itself.
    fn hold_near(&mut self, circuit: &str, sum: &str, by_hand: f64, measured: f64, unit: &str, room: f64) {
        // An angle is the same a whole turn on: it is shown as the one nearest the sum.
        let measured = if unit == "°" { by_hand + turn(measured - by_hand) } else { measured };
        let apart = (measured - by_hand).abs();
        self.note(
            apart <= room,
            circuit,
            sum,
            written(by_hand, unit),
            written(measured, unit),
            format!("{} apart, {} allowed", written(apart, unit), written(room, unit)),
        );
    }

    /// Holds what the bench gave to a bound: it may be anything below it.
    fn hold_below(&mut self, circuit: &str, sum: &str, bound: f64, measured: f64, unit: &str) {
        self.note(
            measured.abs() <= bound,
            circuit,
            sum,
            format!("at most {}", written(bound, unit)),
            written(measured, unit),
            "below it".to_owned(),
        );
    }

    /// Holds what the bench gave between the least and the most the sum can come to.
    fn hold_between(&mut self, circuit: &str, sum: &str, least: f64, most: f64, measured: f64, unit: &str) {
        let (least, most) = (least.min(most), least.max(most));
        // Where in its band it lies: nothing at the one end, one at the other.
        let place = (measured - least) / (most - least).max(1e-30);
        self.note(
            (0.0..=1.0).contains(&place),
            circuit,
            sum,
            format!("from {} to {}", written(least, unit), written(most, unit)),
            written(measured, unit),
            format!("{:.0} % of the way up apart, anywhere between the two allowed", 100.0 * place),
        );
    }

    fn close(self) {
        assert!(
            self.wrong.is_empty(),
            "{} of the {} sums of {} are not what the bench does:\n{}",
            self.wrong.len(),
            self.wrong.len() + self.held,
            self.about,
            self.wrong.join("\n")
        );
        assert!(self.held > 0, "nothing was held of {}", self.about);
    }
}

/// A circuit of parts tied pin to pin by wires that run straight between them, the parts
/// far enough apart, and on a curve, so that no wire passes over a pin by chance.
struct Rig {
    doc: Doc,
}

impl Rig {
    /// `shortest` is the shortest thing the circuit does, s: the time of one turn of what
    /// feeds it, or the time a capacitor takes. No step of the solver is longer than a
    /// two-hundredth of it.
    fn new(shortest: f64) -> Self {
        let doc = Doc { timebase: shortest / 8.0, ..Doc::default() };
        Self { doc }
    }

    /// Puts a part down and returns it with where its pins are.
    fn put(&mut self, kind: PartKind) -> (PartId, Vec<P>) {
        let count = self.doc.parts.len() as i32;
        let at = P::new(53 * count * count + 7 * count, 40 * count);
        let id = self.doc.add_part(kind, at, 0, false);
        (id, self.doc.part(id).unwrap().pin_positions())
    }

    /// Joins every one of these points to the first of them.
    fn tie(&mut self, points: &[P]) {
        for point in &points[1..] {
            self.doc.wires.push(Wire { a: points[0], b: *point });
        }
    }

    /// A part with two legs between two points: its first leg at the first of them.
    fn between(&mut self, kind: PartKind, first: P, second: P) -> PartId {
        let (id, pins) = self.put(kind);
        self.tie(&[first, pins[0]]);
        self.tie(&[second, pins[1]]);
        id
    }

    /// A part with two legs with its first leg at a point: itself, and where its other leg is.
    fn from(&mut self, kind: PartKind, first: P) -> (PartId, P) {
        let (id, pins) = self.put(kind);
        self.tie(&[first, pins[0]]);
        (id, pins[1])
    }

    /// The ground symbol at a point.
    fn ground(&mut self, at: P) {
        let (_, ground) = self.put(PartKind::Ground);
        self.tie(&[at, ground[0]]);
    }

    /// A source with its minus on ground: itself, where its plus is, and where ground is.
    fn source(&mut self, kind: PartKind) -> (PartId, P, P) {
        let (id, pins) = self.put(kind);
        self.ground(pins[1]);
        (id, pins[0], pins[1])
    }

    /// Two batteries either side of ground: where the upper rail, ground and the lower rail are.
    fn rails(&mut self, volts: f64, ohms: f64) -> (P, P, P) {
        let (_, up, ground) = self.source(battery(volts, ohms));
        let (_, lower) = self.put(battery(volts, ohms));
        self.tie(&[ground, lower[0]]);
        (up, ground, lower[1])
    }

    /// The circuit as the application starts it. It is wired as meant, or that is said.
    fn start(&self) -> Bench {
        let netlist = Netlist::build(&self.doc);
        let open: Vec<&Issue> = netlist.issues.iter().filter(|issue| matches!(issue, Issue::OpenPin { .. } | Issue::NoGround { .. })).collect();
        assert!(open.is_empty(), "the rig is not wired as meant: {open:?}");
        Bench::new(&self.doc)
    }

    /// The circuit after so many seconds of its own time, with every step of the solver settled.
    fn settled(&self, seconds: f64) -> Bench {
        let mut bench = self.start();
        bench.run(seconds);
        assert_eq!(bench.unsettled(), 0, "the solver did not settle");
        bench
    }
}

fn battery(volts: f64, ohms: f64) -> PartKind {
    PartKind::Battery { volts, ohms }
}

fn resistor(ohms: f64) -> PartKind {
    PartKind::Resistor {
        ohms,
        watts: 0.25,
        make: Default::default(),
    }
}

/// A capacitor as a book draws it: exact, and it loses nothing.
fn capacitor(farads: f64) -> PartKind {
    PartKind::Capacitor {
        farads,
        polarized: false,
        volts: 50.0,
        make: Default::default(),
    }
}

fn coil(henries: f64, ohms: f64) -> PartKind {
    PartKind::Inductor {
        henries,
        ohms,
        make: Default::default(),
    }
}

/// A function generator: so many volts either side of `offset`, with `ohms` of its own.
fn generator(shape: WaveShape, amplitude: f64, offset: f64, hertz: f64, ohms: f64) -> PartKind {
    PartKind::FunctionGen {
        shape,
        amplitude,
        offset,
        freq: hertz,
        duty: 0.5,
        ohms,
        tone: 1000.0,
        depth: 0.6,
    }
}

fn diode(number: &str) -> PartKind {
    assert_eq!(library::diode(number).number, number, "there is no {number} on the list");
    PartKind::Diode { part: number.to_owned() }
}

/// The heat a part of one device gives off, W.
fn heat(bench: &Bench, part: PartId) -> f64 {
    bench.sim().heat_power(bench.netlist.part_device[&part])
}

/// What is read off a running circuit, `count` times, `every` seconds apart, from now on:
/// each thing that is read as a trace of its own.
fn readings<const N: usize>(bench: &mut Bench, every: f64, count: usize, mut read: impl FnMut(&Bench) -> [f64; N]) -> [Vec<f32>; N] {
    let begins = bench.time();
    let mut taken: [Vec<f32>; N] = std::array::from_fn(|_| Vec::with_capacity(count));
    for index in 1..=count {
        bench.run_to(begins + every * index as f64);
        for (trace, value) in taken.iter_mut().zip(read(bench)) {
            trace.push(value as f32);
        }
    }
    taken
}

/// How many readings are taken of each turn of a tone.
const EACH_TURN: usize = 100;

/// The part of each thing read that is a sine of `hertz`, over so many whole turns of it
/// from now on: how large it is, and how many degrees it is ahead of the sine that began
/// with the circuit.
fn sines<const N: usize>(bench: &mut Bench, hertz: f64, turns: usize, read: impl FnMut(&Bench) -> [f64; N]) -> [(f64, f64); N] {
    let begins = bench.time();
    let every = 1.0 / (hertz * EACH_TURN as f64);
    let taken = readings(bench, every, EACH_TURN * turns, read);
    taken.map(|trace| {
        let (mut with_sine, mut with_cosine) = (0.0, 0.0);
        for (index, &reading) in trace.iter().enumerate() {
            let angle = TAU * hertz * (begins + every * (index + 1) as f64);
            with_sine += f64::from(reading) * angle.sin();
            with_cosine += f64::from(reading) * angle.cos();
        }
        let count = trace.len() as f64;
        let (along, across) = (2.0 * with_sine / count, 2.0 * with_cosine / count);
        (along.hypot(across), across.atan2(along).to_degrees())
    })
}

/// What the oscilloscope reads of a voltage, over so many turns of what the circuit does.
fn scope(bench: &mut Bench, period: f64, turns: usize, mut read: impl FnMut(&Bench) -> f64) -> WaveStats {
    let every = period / 400.0;
    let [taken] = readings(bench, every, 400 * turns, |bench| [read(bench)]);
    analyze(&taken, every)
}

#[test]
fn steady_currents_are_what_ohm_and_kirchhoff_say() {
    let mut ledger = Ledger::new("steady currents");

    // One resistor across a supply.
    let mut rig = Rig::new(1e-3);
    let (_, plus, ground) = rig.source(battery(9.0, 0.0));
    let load = rig.between(resistor(1000.0), plus, ground);
    let bench = rig.settled(5e-3);
    ledger.hold("9 V across 1 kΩ", "I = V / R", 9.0 / 1000.0, bench.amps(load, 0), "A", 0.001);
    ledger.hold("9 V across 1 kΩ", "P = V × I = V² / R", 81.0 / 1000.0, heat(&bench, load), "W", 0.001);

    // Three in a row: the same current through each, and the voltage shared out by their sizes.
    let ohms = [1000.0, 2200.0, 3300.0];
    let mut rig = Rig::new(1e-3);
    let (_, plus, ground) = rig.source(battery(12.0, 0.0));
    let (first, a) = rig.from(resistor(ohms[0]), plus);
    let (_, b) = rig.from(resistor(ohms[1]), a);
    rig.between(resistor(ohms[2]), b, ground);
    let bench = rig.settled(5e-3);
    let current = 12.0 / ohms.iter().sum::<f64>();
    let row = "12 V over 1 kΩ, 2.2 kΩ and 3.3 kΩ in a row";
    ledger.hold(row, "I = V / (R1 + R2 + R3)", current, bench.amps(first, 0), "A", 0.001);
    ledger.hold(row, "V1 = I × R1", current * ohms[0], bench.volts(plus) - bench.volts(a), "V", 0.001);
    ledger.hold(row, "V2 = I × R2", current * ohms[1], bench.volts(a) - bench.volts(b), "V", 0.001);
    ledger.hold(row, "V3 = I × R3", current * ohms[2], bench.volts(b) - bench.volts(ground), "V", 0.001);

    // Three side by side: the same voltage across each, and the currents add.
    let ohms = [1000.0, 2200.0, 4700.0];
    let mut rig = Rig::new(1e-3);
    let (source, plus, ground) = rig.source(battery(12.0, 0.0));
    let branches: Vec<PartId> = ohms.iter().map(|&each| rig.between(resistor(each), plus, ground)).collect();
    let bench = rig.settled(5e-3);
    let together = 1.0 / ohms.iter().map(|each| 1.0 / each).sum::<f64>();
    let side = "12 V over 1 kΩ, 2.2 kΩ and 4.7 kΩ side by side";
    ledger.hold(side, "I = V / R with 1 / R = 1 / R1 + 1 / R2 + 1 / R3", 12.0 / together, -bench.amps(source, 0), "A", 0.001);
    let taken: f64 = branches.iter().map(|&branch| bench.amps(branch, 0)).sum();
    ledger.hold(side, "what leaves the source is what the three take together", taken, -bench.amps(source, 0), "A", 0.001);

    // A divider, with nothing on it and with a load.
    let divider = |load: Option<f64>| {
        let mut rig = Rig::new(1e-3);
        let (_, plus, ground) = rig.source(battery(10.0, 0.0));
        let (_, middle) = rig.from(resistor(3300.0), plus);
        rig.between(resistor(4700.0), middle, ground);
        if let Some(load) = load {
            rig.between(resistor(load), middle, ground);
        }
        rig.settled(5e-3).volts(middle)
    };
    ledger.hold("10 V over 3.3 kΩ and 4.7 kΩ", "Vout = V × R2 / (R1 + R2)", 10.0 * 4700.0 / 8000.0, divider(None), "V", 0.001);
    let lower = 1.0 / (1.0 / 4700.0 + 1.0 / 10_000.0);
    ledger.hold(
        "the same with 10 kΩ on its output",
        "Vout = V × Rp / (R1 + Rp), Rp = R2 and RL side by side",
        10.0 * lower / (3300.0 + lower),
        divider(Some(10_000.0)),
        "V",
        0.001,
    );

    // Thévenin: 12 V behind 6 kΩ and 3 kΩ is 4 V behind 2 kΩ, whatever is put on it.
    let behind = |load: f64| {
        let mut rig = Rig::new(1e-3);
        let (_, plus, ground) = rig.source(battery(12.0, 0.0));
        let (_, middle) = rig.from(resistor(6000.0), plus);
        rig.between(resistor(3000.0), middle, ground);
        rig.between(resistor(load), middle, ground);
        rig.settled(5e-3).volts(middle)
    };
    for load in [2000.0, 1000.0, 470.0] {
        ledger.hold(
            &format!("12 V over 6 kΩ and 3 kΩ, with {} on it", written(load, "Ω")),
            "V = Vth × RL / (Rth + RL), Vth = 4 V, Rth = 2 kΩ",
            4.0 * load / (2000.0 + load),
            behind(load),
            "V",
            0.001,
        );
    }

    // Two sources on one point, each through its own resistor.
    let mut rig = Rig::new(1e-3);
    let (_, first, ground) = rig.source(battery(9.0, 0.0));
    let (_, second, _) = rig.source(battery(5.0, 0.0));
    let (_, joint) = rig.from(resistor(1000.0), first);
    rig.between(resistor(2200.0), second, joint);
    rig.between(resistor(3300.0), joint, ground);
    let bench = rig.settled(5e-3);
    ledger.hold(
        "9 V through 1 kΩ and 5 V through 2.2 kΩ on one point, with 3.3 kΩ to ground",
        "V = (V1 / R1 + V2 / R2) / (1 / R1 + 1 / R2 + 1 / R3)",
        (9.0 / 1000.0 + 5.0 / 2200.0) / (1.0 / 1000.0 + 1.0 / 2200.0 + 1.0 / 3300.0),
        bench.volts(joint),
        "V",
        0.001,
    );

    // A bridge, in balance and out of it.
    let bridge = |last: f64| {
        let mut rig = Rig::new(1e-3);
        let (_, plus, ground) = rig.source(battery(10.0, 0.0));
        let (_, left) = rig.from(resistor(1000.0), plus);
        rig.between(resistor(2000.0), left, ground);
        let (_, right) = rig.from(resistor(1500.0), plus);
        rig.between(resistor(last), right, ground);
        let bench = rig.settled(5e-3);
        bench.volts(left) - bench.volts(right)
    };
    ledger.hold_near("a bridge on 10 V: 1 kΩ over 2 kΩ, and 1.5 kΩ over 3 kΩ", "R1 / R2 = R3 / R4: nothing across it", 0.0, bridge(3000.0), "V", 1e-6);
    ledger.hold(
        "the same with 3.3 kΩ for the 3 kΩ",
        "Vab = V × (R2 / (R1 + R2) - R4 / (R3 + R4))",
        10.0 * (2000.0 / 3000.0 - 3300.0 / 4800.0),
        bridge(3300.0),
        "V",
        0.001,
    );

    // A battery has a resistance of its own.
    let cell = |load: f64| {
        let mut rig = Rig::new(1e-3);
        let (_, plus, ground) = rig.source(battery(9.0, 1.5));
        let part = rig.between(resistor(load), plus, ground);
        let bench = rig.settled(5e-3);
        (bench.volts(plus), heat(&bench, part))
    };
    ledger.hold("a 9 V battery with 1.5 Ω of its own, feeding 10 Ω", "V = E × R / (R + r)", 9.0 * 10.0 / 11.5, cell(10.0).0, "V", 0.001);
    ledger.hold("the same feeding 1.5 Ω, as much as it has itself", "P = E² / (4 r): the most it can give", 81.0 / 6.0, cell(1.5).1, "W", 0.001);

    // A knob as a divider.
    let mut rig = Rig::new(1e-3);
    let (_, plus, ground) = rig.source(battery(5.0, 0.0));
    let (_, knob) = rig.put(PartKind::Potentiometer { ohms: 10_000.0, wiper: 0.3 });
    rig.tie(&[plus, knob[0]]);
    rig.tie(&[ground, knob[1]]);
    rig.between(PartKind::Voltmeter, knob[2], ground);
    let bench = rig.settled(5e-3);
    ledger.hold("a 10 kΩ knob across 5 V, three tenths of the way down from its top", "V = 5 V × (1 - 0.3)", 3.5, bench.volts(knob[2]), "V", 0.001);

    // What a meter does to what it measures.
    let mut rig = Rig::new(1e-3);
    let (_, plus, ground) = rig.source(battery(10.0, 0.0));
    let (_, middle) = rig.from(resistor(1e6), plus);
    rig.between(resistor(1e6), middle, ground);
    rig.between(PartKind::Voltmeter, middle, ground);
    let bench = rig.settled(5e-3);
    let lower = 1.0 / (1.0 / 1e6 + 1.0 / 10e6);
    ledger.hold(
        "a voltmeter of 10 MΩ across the lower of two 1 MΩ on 10 V",
        "it reads V × Rp / (R + Rp), Rp = 1 MΩ and 10 MΩ side by side: not 5 V",
        10.0 * lower / (1e6 + lower),
        bench.volts(middle),
        "V",
        0.001,
    );
    let mut rig = Rig::new(1e-3);
    let (_, plus, ground) = rig.source(battery(5.0, 0.0));
    let (meter, after) = rig.from(PartKind::Ammeter, plus);
    rig.between(resistor(100.0), after, ground);
    let bench = rig.settled(5e-3);
    ledger.hold("an ammeter in a row with 100 Ω on 5 V", "I = V / (R + 0.1 Ω of the meter)", 5.0 / 100.1, bench.amps(meter, 0), "A", 0.001);

    ledger.close();
}

/// A cell of the catalogue with so much of what it holds left in it, which runs down so
/// many times faster than a watch goes: not at all, where a sum is about one moment.
fn cell(number: &str, left: f64, pace: f64) -> PartKind {
    PartKind::Unit {
        number: number.to_owned(),
        set: vec![left, pace],
    }
}

/// A cell is a voltage with a resistance inside it, and both are in its panel: so what a
/// load gets from one, from two in a row and from two side by side is a sum for a divider.
/// How long one lasts is what it holds over what is drawn, and there the book rounds: it
/// takes the voltage printed on the cell all the way, where the cell begins above it and
/// ends below. The figures here are those of `docs/RESEARCH.md`, 15: an alkaline cell has
/// 1.62 V fresh and 1.275 V half empty, an AA cell 0.15 Ω inside it, a 9 V block six cells
/// and 1.7 Ω, which are 1.7 Ω × (1 + 13 × 0.5²) when half of what it holds is taken. The
/// cells here are told not to run down, so nothing in them is on its way: what a cell
/// gives while it is drawn on, and how it comes back, is held to its handbook in `units.rs`.
#[test]
fn cells_give_what_is_reckoned_and_last_about_as_long() {
    use crate::units::CELL_LEFT;
    let mut ledger = Ledger::new("cells");

    // One block on a load, fresh and half empty.
    for (left, own, inside, name) in [
        (1.0, 9.72, 1.7, "A fresh 9 V block, 9.72 V with 1.7 Ω inside it, on 330 Ω"),
        (0.5, 7.65, 7.225, "The same block half empty, 7.65 V with 7.225 Ω inside it, on 330 Ω"),
    ] {
        let mut rig = Rig::new(1e-3);
        let (_, plus, ground) = rig.source(cell("6LR61", left, 0.0));
        let load = rig.between(resistor(330.0), plus, ground);
        let bench = rig.settled(5e-3);
        ledger.hold(name, "V = E × R / (R + r)", own * 330.0 / (330.0 + inside), bench.volts(plus) - bench.volts(ground), "V", 0.001);
        ledger.hold(name, "I = E / (R + r)", own / (330.0 + inside), bench.amps(load, 0), "A", 0.001);
    }

    // Two AA cells in a row: their voltages add, and so does what is inside them.
    let mut rig = Rig::new(1e-3);
    let (_, plus, between) = {
        let (id, pins) = rig.put(cell("LR6", 1.0, 0.0));
        (id, pins[0], pins[1])
    };
    let (_, lower) = rig.put(cell("LR6", 1.0, 0.0));
    rig.tie(&[between, lower[0]]);
    rig.ground(lower[1]);
    rig.between(resistor(10.0), plus, lower[1]);
    let bench = rig.settled(5e-3);
    ledger.hold("Two fresh AA cells in a row on 10 Ω", "V = 2 E × R / (R + 2 r)", 3.24 * 10.0 / 10.3, bench.volts(plus) - bench.volts(lower[1]), "V", 0.001);

    // Two side by side: the voltage of one, half of what is inside one, and each gives half.
    let mut rig = Rig::new(1e-3);
    let (first, plus, ground) = rig.source(cell("LR6", 1.0, 0.0));
    let (_, second) = rig.put(cell("LR6", 1.0, 0.0));
    rig.tie(&[plus, second[0]]);
    rig.tie(&[ground, second[1]]);
    let load = rig.between(resistor(1.0), plus, ground);
    let bench = rig.settled(5e-3);
    let side = "Two fresh AA cells side by side on 1 Ω";
    ledger.hold(side, "V = E × R / (R + r / 2)", 1.62 / 1.075, bench.volts(plus) - bench.volts(ground), "V", 0.001);
    ledger.hold(side, "each cell gives half of what the load takes", 0.5 * bench.amps(load, 0), -bench.amps(first, 0), "A", 0.001);

    // A holder of four: the springs and the wires are in what is inside it, 0.7 Ω in all.
    let mut rig = Rig::new(1e-3);
    let (_, plus, ground) = rig.source(cell("4xLR6", 1.0, 0.0));
    rig.between(resistor(10.0), plus, ground);
    let bench = rig.settled(5e-3);
    ledger.hold("A holder of four fresh AA cells on 10 Ω", "V = 4 E × R / (R + r)", 6.48 * 10.0 / 10.7, bench.volts(plus) - bench.volts(ground), "V", 0.001);

    // How long one lasts, run down an hour in a second: the hours until nothing is left.
    let lasts = |number: &str, ohms: f64, step: f64| {
        let mut rig = Rig::new(200.0 * step);
        let (unit, plus, ground) = rig.source(cell(number, 1.0, 3600.0));
        rig.between(resistor(ohms), plus, ground);
        let mut bench = rig.start();
        let mut hours = 0.0;
        while bench.shown(unit)[CELL_LEFT] > 0.0 && hours < 1e5 * step {
            bench.run(step);
            hours += step;
        }
        hours
    };
    // A coin cell of 0.235 Ah on the 15 kΩ its sheet measures it with: 0.2 mA at the 3 V
    // printed on it. It has 3.2 V at first and 2 V at the end, 2.87 V on average.
    ledger.hold(
        "A coin cell, 0.235 Ah, on 15 kΩ until nothing is left",
        "t = Q / I, with I = V / R at the 3 V printed on it",
        0.235 / (3.0 / 15_000.0),
        lasts("CR2032", 15_000.0, 1.0),
        "h",
        0.06,
    );
    // A lithium-ion cell of 2.5 Ah on 1.44 Ω: 2.5 A at the 3.6 V printed on it, an hour.
    // It has 4.2 V at first and 3 V at the end, 3.82 V on average.
    ledger.hold(
        "A lithium-ion cell, 2.5 Ah, on 1.44 Ω until nothing is left",
        "t = Q / I, with I = V / R at the 3.6 V printed on it",
        2.5 / (3.6 / 1.44),
        lasts("INR18650-25R", 1.44, 0.002),
        "h",
        0.06,
    );
    ledger.close();
}

#[test]
fn diodes_drop_what_the_book_says_and_rectifiers_give_what_is_reckoned() {
    let mut ledger = Ledger::new("diodes");

    // A diode and a resistor on a supply: by the rule of thumb, and by the curve of the diode.
    for (number, thumb, volts, ohms, room) in [("1N4148", 0.7, 5.0, 1000.0, 0.03), ("1N4007", 0.7, 12.0, 100.0, 0.03), ("1N5819", 0.3, 5.0, 100.0, 0.05)] {
        let kind = diode(number);
        let Some(DeviceKind::Diode(curve)) = kind.device(1, false, false) else {
            panic!("{number} is a diode");
        };
        let mut rig = Rig::new(1e-3);
        let (_, plus, ground) = rig.source(battery(volts, 0.0));
        let (_, anode) = rig.from(resistor(ohms), plus);
        let part = rig.between(kind, anode, ground);
        let bench = rig.settled(5e-3);
        let circuit = format!("a {number} and {} on {}", written(ohms, "Ω"), written(volts, "V"));
        ledger.hold(&circuit, &format!("I = (V - {thumb} V) / R"), (volts - thumb) / ohms, bench.amps(part, 0), "A", room);
        // The current at which the diode and the resistor take the whole supply between them.
        let (mut low, mut high) = (0.0, volts / ohms);
        for _ in 0..80 {
            let middle = 0.5 * (low + high);
            if curve.volts_at(middle) + middle * ohms > volts {
                high = middle;
            } else {
                low = middle;
            }
        }
        ledger.hold(&circuit, "the same by the curve of the diode itself", 0.5 * (low + high), bench.amps(part, 0), "A", 0.002);
    }

    // An LED of every colour, with the resistor reckoned for 20 mA, and on 9 V with 470 Ω.
    for color in LedColor::ALL {
        let forward = color.forward_volts();
        for (volts, ohms, room) in [(5.0, (5.0 - forward) / 0.02, 0.01), (9.0, 470.0, 0.02)] {
            let mut rig = Rig::new(1e-3);
            let (_, plus, ground) = rig.source(battery(volts, 0.0));
            let (_, anode) = rig.from(resistor(ohms), plus);
            let part = rig.between(PartKind::Led { color }, anode, ground);
            let bench = rig.settled(5e-3);
            ledger.hold(
                &format!("an LED, {}, with {} on {}", color.name().to_lowercase(), written(ohms, "Ω"), written(volts, "V")),
                &format!("I = (V - {forward} V) / R"),
                (volts - forward) / ohms,
                bench.amps(part, 0),
                "A",
                room,
            );
        }
    }

    // A zener behind a resistor, by itself and with a load.
    for volts in [3.3, 5.1, 9.1, 12.0] {
        let supply = volts + 7.0;
        let across = |load: Option<f64>| {
            let mut rig = Rig::new(1e-3);
            let (_, plus, ground) = rig.source(battery(supply, 0.0));
            let (_, top) = rig.from(resistor(1400.0), plus);
            let (_, zener) = rig.put(PartKind::Zener { volts });
            rig.tie(&[top, zener[1]]);
            rig.tie(&[ground, zener[0]]);
            if let Some(load) = load {
                rig.between(resistor(load), top, ground);
            }
            rig.settled(5e-3).volts(top)
        };
        let circuit = format!("a {volts} V zener behind 1.4 kΩ on {supply} V");
        ledger.hold(&circuit, "Vout = Vz, with (V - Vz) / R = 5 mA through it", volts, across(None), "V", 0.01);
        ledger.hold(&format!("{circuit}, with a load that takes 2 mA"), "Vout = Vz still: 3 mA are left to the zener", volts, across(Some(volts / 2e-3)), "V", 0.01);
    }

    // Half a wave: a diode between 20 V of alternating voltage, 50 Hz, and 1 kΩ.
    let mains = || generator(WaveShape::Sine, 20.0, 0.0, 50.0, 0.0);
    let half = |farads: Option<f64>| {
        let mut rig = Rig::new(0.02);
        let (_, fed, ground) = rig.source(mains());
        let (_, top) = rig.from(diode("1N4007"), fed);
        rig.between(resistor(1000.0), top, ground);
        if let Some(farads) = farads {
            rig.between(capacitor(farads), top, ground);
        }
        let mut bench = rig.start();
        bench.run(0.1);
        let read = scope(&mut bench, 0.02, 4, |bench| bench.volts(top));
        assert_eq!(bench.unsettled(), 0);
        read
    };
    let plain = half(None);
    let circuit = "20 V of alternating voltage, 50 Hz, through a 1N4007 into 1 kΩ";
    ledger.hold(circuit, "the peak: Vp - 0.7 V", 19.3, plain.max, "V", 0.02);
    ledger.hold(circuit, "its mean: (Vp - 0.7 V) / π", 19.3 / PI, plain.mean, "V", 0.03);
    ledger.hold(circuit, "it comes once in every turn: 50 Hz", 50.0, plain.frequency.unwrap_or(0.0), "Hz", 0.005);
    let smoothed = half(Some(470e-6));
    let circuit = "the same with 470 µF across the 1 kΩ";
    // The sum lets the capacitor empty for the whole of the time between two peaks, and at
    // the current it has at the peak: it gives a little too much, as the books say it does.
    ledger.hold(circuit, "the ripple: I / (f C), I = (Vp - 0.7 V) / R", 19.3e-3 / (50.0 * 470e-6), smoothed.peak_to_peak, "V", 0.15);
    ledger.hold(circuit, "its mean: the peak less half the ripple", 19.3 - 0.5 * 19.3e-3 / (50.0 * 470e-6), smoothed.mean, "V", 0.01);

    // The whole wave: four diodes, or a bridge in one piece.
    let full = |unit: Option<&str>, farads: Option<f64>| {
        let mut rig = Rig::new(0.02);
        let (_, source) = rig.put(mains());
        let (_, load) = rig.put(resistor(1000.0));
        let (plus, minus) = (load[0], load[1]);
        rig.ground(minus);
        match unit {
            Some(number) => {
                let (_, pins) = rig.put(PartKind::unit(number));
                rig.tie(&[source[0], pins[0]]);
                rig.tie(&[source[1], pins[1]]);
                rig.tie(&[plus, pins[2]]);
                rig.tie(&[minus, pins[3]]);
            }
            None => {
                rig.between(diode("1N4007"), source[0], plus);
                rig.between(diode("1N4007"), source[1], plus);
                rig.between(diode("1N4007"), minus, source[0]);
                rig.between(diode("1N4007"), minus, source[1]);
            }
        }
        if let Some(farads) = farads {
            rig.between(capacitor(farads), plus, minus);
        }
        let mut bench = rig.start();
        bench.run(0.1);
        let read = scope(&mut bench, 0.02, 4, |bench| bench.volts(plus));
        assert_eq!(bench.unsettled(), 0);
        read
    };
    let plain = full(None, None);
    let circuit = "the same 20 V through four 1N4007 as a bridge into 1 kΩ";
    ledger.hold(circuit, "the peak: Vp - 2 × 0.7 V", 18.6, plain.max, "V", 0.02);
    ledger.hold(circuit, "its mean: 2 (Vp - 1.4 V) / π", 2.0 * 18.6 / PI, plain.mean, "V", 0.05);
    ledger.hold(circuit, "it comes twice in every turn: 100 Hz", 100.0, plain.frequency.unwrap_or(0.0), "Hz", 0.005);
    let smoothed = full(None, Some(470e-6));
    ledger.hold("the bridge with 470 µF across the 1 kΩ", "the ripple: I / (2 f C), I = (Vp - 1.4 V) / R", 18.6e-3 / (100.0 * 470e-6), smoothed.peak_to_peak, "V", 0.15);
    let piece = full(Some("W10M"), None);
    ledger.hold("the same 20 V through a W10M bridge into 1 kΩ", "the peak: Vp - 2 × 0.7 V", 18.6, piece.max, "V", 0.02);

    ledger.close();
}

#[test]
fn transistors_switch_and_are_biased_as_reckoned() {
    let mut ledger = Ledger::new("transistors");
    let npn = |number: &str| {
        assert_eq!(library::transistor(number, true).number, number, "there is no {number} on the list");
        PartKind::Npn { part: number.to_owned() }
    };

    // A switch: the base is given far more than the load needs.
    let mut rig = Rig::new(1e-3);
    let (_, plus, ground) = rig.source(battery(5.0, 0.0));
    let (load, collector) = rig.from(resistor(220.0), plus);
    let (feed, base) = rig.from(resistor(1000.0), plus);
    let (_, pins) = rig.put(npn("2N2222A"));
    rig.tie(&[collector, pins[0]]);
    rig.tie(&[base, pins[1]]);
    rig.tie(&[ground, pins[2]]);
    let bench = rig.settled(5e-3);
    let circuit = "a 2N2222A switching 220 Ω on 5 V, its base fed through 1 kΩ";
    ledger.hold(circuit, "IC = (VCC - 0.2 V) / RC", 4.8 / 220.0, bench.amps(load, 0), "A", 0.05);
    ledger.hold(circuit, "IB = (VCC - 0.7 V) / RB", 4.3 / 1000.0, bench.amps(feed, 0), "A", 0.03);
    ledger.hold_below(circuit, "it is all the way on: VCE under 0.3 V", 0.3, bench.volts(collector), "V");

    // The same from above: a PNP between the supply and the load.
    assert_eq!(library::transistor("2N3906", false).number, "2N3906");
    let mut rig = Rig::new(1e-3);
    let (_, plus, ground) = rig.source(battery(5.0, 0.0));
    let (_, pins) = rig.put(PartKind::Pnp { part: "2N3906".to_owned() });
    rig.tie(&[plus, pins[2]]);
    let load = rig.between(resistor(220.0), pins[0], ground);
    rig.between(resistor(1000.0), pins[1], ground);
    let bench = rig.settled(5e-3);
    ledger.hold("a 2N3906 above 220 Ω on 5 V, its base pulled down through 1 kΩ", "IC = (VCC - 0.2 V) / RC", 4.8 / 220.0, bench.amps(load, 0), "A", 0.05);

    // One resistor to the base: the gain of the transistor sets everything.
    let gain = library::transistor("2N3904", true).gain;
    let mut rig = Rig::new(1e-3);
    let (_, plus, ground) = rig.source(battery(12.0, 0.0));
    let (load, collector) = rig.from(resistor(2200.0), plus);
    let (feed, base) = rig.from(resistor(1e6), plus);
    let (_, pins) = rig.put(npn("2N3904"));
    rig.tie(&[collector, pins[0]]);
    rig.tie(&[base, pins[1]]);
    rig.tie(&[ground, pins[2]]);
    let bench = rig.settled(5e-3);
    let circuit = "a 2N3904 on 12 V with 1 MΩ to its base and 2.2 kΩ to its collector";
    let into_base = 11.3 / 1e6;
    ledger.hold(circuit, "IB = (VCC - 0.7 V) / RB", into_base, bench.amps(feed, 0), "A", 0.01);
    ledger.hold(circuit, &format!("IC = β × IB, β = {gain}"), gain * into_base, bench.amps(load, 0), "A", 0.02);
    ledger.hold(circuit, "VC = VCC - IC × RC", 12.0 - gain * into_base * 2200.0, bench.volts(collector), "V", 0.02);

    // A divider at the base and a resistor at the emitter: the gain hardly matters.
    let stage = |rig: &mut Rig| {
        let (_, plus, ground) = rig.source(battery(12.0, 0.0));
        let (_, base) = rig.from(resistor(10_000.0), plus);
        rig.between(resistor(2200.0), base, ground);
        let (_, collector) = rig.from(resistor(3300.0), plus);
        let (_, pins) = rig.put(PartKind::Npn { part: "2N3904".to_owned() });
        rig.tie(&[collector, pins[0]]);
        rig.tie(&[base, pins[1]]);
        let below = rig.between(resistor(1000.0), pins[2], ground);
        (base, collector, pins[2], below, ground)
    };
    let at_base = 12.0 * 2200.0 / 12_200.0;
    let at_emitter = at_base - 0.7;
    let through = at_emitter / 1000.0;
    let mut rig = Rig::new(1e-3);
    let (base, collector, emitter, below, _) = stage(&mut rig);
    let bench = rig.settled(5e-3);
    let circuit = "a 2N3904 on 12 V: 10 kΩ over 2.2 kΩ to its base, 3.3 kΩ above it, 1 kΩ below";
    ledger.hold(circuit, "VB = VCC × R2 / (R1 + R2)", at_base, bench.volts(base), "V", 0.02);
    ledger.hold(circuit, "VE = VB - 0.7 V", at_emitter, bench.volts(emitter), "V", 0.03);
    ledger.hold(circuit, "IC = IE = VE / RE", through, bench.amps(below, 0), "A", 0.03);
    ledger.hold(circuit, "VC = VCC - IC × RC", 12.0 - through * 3300.0, bench.volts(collector), "V", 0.02);

    // The same as an amplifier of a small tone, with and without a capacitor round the emitter resistor.
    let within = 0.026 / through;
    for (bypass, amplitude, by_hand, sum, room, turned, degrees) in [
        (None, 0.01, 3300.0 / (1000.0 + within), "Av = -RC / (RE + re), re = 26 mV / IE", 0.02, "and turned over: half a turn", 3.0),
        (
            Some(100e-6),
            0.001,
            3300.0 / within,
            "Av = -RC / re, re = 26 mV / IE, with 100 µF round RE",
            0.03,
            "and turned over: half a turn, less the few degrees the 100 µF takes at 1 kHz",
            8.0,
        ),
    ] {
        let hertz = 1000.0;
        let mut rig = Rig::new(1.0 / hertz);
        let (base, collector, emitter, _, ground) = stage(&mut rig);
        let (_, fed, _) = rig.source(generator(WaveShape::Sine, amplitude, 0.0, hertz, 0.0));
        rig.between(capacitor(10e-6), fed, base);
        if let Some(farads) = bypass {
            rig.between(capacitor(farads), emitter, ground);
        }
        let mut bench = rig.start();
        bench.run(0.3);
        let [given, taken] = sines(&mut bench, hertz, 8, |bench| [bench.volts(fed), bench.volts(collector)]);
        assert_eq!(bench.unsettled(), 0);
        let circuit = format!("the same amplifying {} at 1 kHz", written(amplitude, "V"));
        ledger.hold(&circuit, sum, by_hand, taken.0 / given.0, "×", room);
        ledger.hold_near(&circuit, turned, 180.0, taken.1 - given.1, "°", degrees);
    }

    // A follower: what is at the base, less a diode, is at the emitter.
    let mut rig = Rig::new(1e-3);
    let (_, plus, ground) = rig.source(battery(12.0, 0.0));
    let (_, drive, _) = rig.source(battery(5.0, 0.0));
    let (_, pins) = rig.put(npn("2N3904"));
    rig.tie(&[plus, pins[0]]);
    rig.tie(&[drive, pins[1]]);
    rig.between(resistor(1000.0), pins[2], ground);
    let bench = rig.settled(5e-3);
    ledger.hold("a 2N3904 as a follower: 5 V at its base, 1 kΩ below its emitter", "VE = VB - 0.7 V", 4.3, bench.volts(pins[2]), "V", 0.02);

    // A MOSFET as a switch: it is a small resistor when it is on, and nothing below its threshold.
    for (number, volts, ohms) in [("2N7000", 12.0, 100.0), ("IRLZ44N", 12.0, 6.0), ("IRF520", 12.0, 12.0)] {
        let sheet = library::mosfet(number, true);
        assert_eq!(sheet.number, number, "there is no {number} on the list");
        let through = |gate: f64| {
            let mut rig = Rig::new(1e-3);
            let (_, plus, ground) = rig.source(battery(volts, 0.0));
            let (_, drive, _) = rig.source(battery(gate, 0.0));
            let (load, drain) = rig.from(resistor(ohms), plus);
            let (_, pins) = rig.put(PartKind::Nmos { part: number.to_owned() });
            rig.tie(&[drain, pins[0]]);
            rig.tie(&[drive, pins[1]]);
            rig.tie(&[ground, pins[2]]);
            rig.settled(5e-3).amps(load, 0)
        };
        let gate = 10.0;
        let on = 1.0 / (sheet.k * (gate - sheet.threshold));
        let circuit = format!("{number} switching {} on {}, 10 V at its gate", written(ohms, "Ω"), written(volts, "V"));
        ledger.hold(&circuit, "I = V / (R + RDS), RDS = 1 / (k (VGS - Vth))", volts / (ohms + on), through(gate), "A", 0.005);
        ledger.hold(&circuit, "by the rule of thumb, a switch that is shut: I = V / R", volts / ohms, through(gate), "A", 0.05);
        ledger.hold_below(&format!("{number} with half its threshold at its gate"), "it is off: nothing passes", 1e-6, through(0.5 * sheet.threshold), "A");
    }

    // A MOSFET that is only partly on: the square law.
    let sheet = library::mosfet("2N7000", true);
    let (gate, supply, ohms, lambda) = (2.0, 5.0, 270.0, 0.02);
    let mut rig = Rig::new(1e-3);
    let (_, plus, ground) = rig.source(battery(supply, 0.0));
    let (_, drive, _) = rig.source(battery(gate, 0.0));
    let (load, drain) = rig.from(resistor(ohms), plus);
    let (_, pins) = rig.put(PartKind::Nmos { part: "2N7000".to_owned() });
    rig.tie(&[drain, pins[0]]);
    rig.tie(&[drive, pins[1]]);
    rig.tie(&[ground, pins[2]]);
    let bench = rig.settled(5e-3);
    let square = 0.5 * sheet.k * (gate - sheet.threshold).powi(2);
    let circuit = "a 2N7000 with 2 V at its gate and 270 Ω to 5 V";
    ledger.hold(circuit, "ID = k / 2 × (VGS - Vth)²", square, bench.amps(load, 0), "A", 0.03);
    ledger.hold(
        circuit,
        "the same with what the drain voltage adds: × (1 + λ VDS), λ = 0.02 / V",
        square * (1.0 + lambda * supply) / (1.0 + square * lambda * ohms),
        bench.amps(load, 0),
        "A",
        0.005,
    );

    // A JFET: all it passes with its gate on its source, and what is left of that when a
    // resistor at its source pushes its gate below it. Shockley's equation.
    let Some(crate::units::Model::Jfet { idss, pinch, .. }) = crate::units::UNITS.iter().find(|unit| unit.number == "2N5457").map(|unit| unit.model) else {
        panic!("there is no 2N5457 on the list");
    };
    let slope = 0.01;
    let mut rig = Rig::new(1e-3);
    let (_, plus, ground) = rig.source(battery(5.0, 0.0));
    let (load, drain) = rig.from(resistor(1000.0), plus);
    let (_, pins) = rig.put(PartKind::unit("2N5457"));
    rig.tie(&[drain, pins[0]]);
    rig.tie(&[ground, pins[1], pins[2]]);
    let bench = rig.settled(5e-3);
    let circuit = "a 2N5457 with its gate on its source, and 1 kΩ to 5 V";
    ledger.hold(circuit, "ID = IDSS", idss, bench.amps(load, 0), "A", 0.03);
    ledger.hold(
        circuit,
        "the same with what the drain voltage adds: × (1 + λ VDS), λ = 0.01 / V",
        idss * (1.0 + slope * 5.0) / (1.0 + idss * slope * 1000.0),
        bench.amps(load, 0),
        "A",
        0.005,
    );
    let (supply, above, below) = (12.0, 2200.0, 470.0);
    let mut rig = Rig::new(1e-3);
    let (_, plus, ground) = rig.source(battery(supply, 0.0));
    let (load, drain) = rig.from(resistor(above), plus);
    let (_, pins) = rig.put(PartKind::unit("2N5457"));
    rig.tie(&[drain, pins[0]]);
    rig.between(resistor(1e6), pins[1], ground);
    rig.between(resistor(below), pins[2], ground);
    let bench = rig.settled(5e-3);
    // The current that Shockley's equation and the resistor at the source agree on, by halving.
    let agreed = |with_drain: bool| {
        let (mut low, mut high) = (0.0, pinch / below);
        for _ in 0..80 {
            let middle = 0.5 * (low + high);
            let drain_adds = if with_drain { 1.0 + slope * (supply - middle * (above + below)) } else { 1.0 };
            if idss * (1.0 - middle * below / pinch).powi(2) * drain_adds > middle {
                low = middle;
            } else {
                high = middle;
            }
        }
        0.5 * (low + high)
    };
    let circuit = "a 2N5457 on 12 V with 2.2 kΩ above it and 470 Ω below, its gate to ground";
    ledger.hold(circuit, "ID = IDSS (1 - VGS / VP)², with VGS = -ID × RS", agreed(false), bench.amps(load, 0), "A", 0.06);
    ledger.hold(circuit, "VGS = -ID × RS", -agreed(false) * below, bench.volts(pins[1]) - bench.volts(pins[2]), "V", 0.06);
    ledger.hold(circuit, "the same with what the drain voltage adds: × (1 + λ VDS), λ = 0.01 / V", agreed(true), bench.amps(load, 0), "A", 0.005);

    ledger.close();
}

#[test]
fn capacitors_and_coils_take_the_time_the_sum_gives() {
    let mut ledger = Ledger::new("charging");

    // A capacitor charges through a resistor.
    let (ohms, farads, volts) = (10_000.0, 100e-9, 5.0);
    let tau = ohms * farads;
    let mut rig = Rig::new(tau);
    let (_, plus, ground) = rig.source(battery(volts, 0.0));
    let (_, top) = rig.from(resistor(ohms), plus);
    rig.between(capacitor(farads), top, ground);
    let mut bench = rig.start();
    for taus in [1.0_f64, 2.0, 3.0, 5.0] {
        bench.run_to(taus * tau);
        ledger.hold(
            "5 V into 100 nF through 10 kΩ",
            &format!("after {taus} τ: V (1 - e^-{taus}), τ = R C = 1 ms"),
            volts * (1.0 - (-taus).exp()),
            bench.volts(top),
            "V",
            0.003,
        );
    }
    assert_eq!(bench.unsettled(), 0);

    // And empties through one: a switch takes the supply away.
    let mut rig = Rig::new(tau);
    let (_, plus, ground) = rig.source(battery(volts, 0.0));
    let (switch, top) = rig.from(PartKind::Switch { closed: true }, plus);
    rig.between(capacitor(farads), top, ground);
    rig.between(resistor(ohms), top, ground);
    let mut bench = rig.start();
    bench.run(5.0 * tau);
    bench.change(switch, &PartKind::Switch { closed: false });
    let opened = bench.time();
    for taus in [1.0_f64, 2.0, 3.0] {
        bench.run_to(opened + taus * tau);
        ledger.hold(
            "100 nF at 5 V, left to 10 kΩ",
            &format!("after {taus} τ: V e^-{taus}"),
            volts * (-taus).exp(),
            bench.volts(top),
            "V",
            0.005,
        );
    }
    assert_eq!(bench.unsettled(), 0);

    // Two capacitors side by side are their sum; in a row they are less than either.
    for (side_by_side, together, sum) in [(true, 2.0 * farads, "C = C1 + C2: after one τ = R C, 63.2 % of V"), (false, 0.5 * farads, "C = C1 C2 / (C1 + C2): after one τ = R C, 63.2 % of V")] {
        let tau = ohms * together;
        let mut rig = Rig::new(tau);
        let (_, plus, ground) = rig.source(battery(volts, 0.0));
        let (_, top) = rig.from(resistor(ohms), plus);
        if side_by_side {
            rig.between(capacitor(farads), top, ground);
            rig.between(capacitor(farads), top, ground);
        } else {
            let (_, middle) = rig.from(capacitor(farads), top);
            rig.between(capacitor(farads), middle, ground);
        }
        let mut bench = rig.start();
        bench.run_to(tau);
        let circuit = if side_by_side { "two 100 nF side by side, charged through 10 kΩ" } else { "two 100 nF in a row, charged through 10 kΩ" };
        ledger.hold(circuit, sum, volts * (1.0 - (-1.0_f64).exp()), bench.volts(top), "V", 0.003);
    }

    // A coil lets its current come up as slowly.
    for (own, circuit) in [(0.0, "5 V into 10 mH through 100 Ω"), (20.0, "the same with a coil that has 20 Ω of its own")] {
        let (ohms, henries) = (100.0, 10e-3);
        let tau = henries / (ohms + own);
        let mut rig = Rig::new(tau);
        let (_, plus, ground) = rig.source(battery(volts, 0.0));
        let (_, joint) = rig.from(resistor(ohms), plus);
        let part = rig.between(coil(henries, own), joint, ground);
        let mut bench = rig.start();
        for taus in [1.0_f64, 3.0] {
            bench.run_to(taus * tau);
            ledger.hold(
                circuit,
                &format!("after {taus} τ: V / R × (1 - e^-{taus}), τ = L / R"),
                volts / (ohms + own) * (1.0 - (-taus).exp()),
                bench.amps(part, 0),
                "A",
                0.003,
            );
        }
        assert_eq!(bench.unsettled(), 0);
    }

    // A coil and a capacitor ring when they are struck.
    let (ohms, henries, farads): (f64, f64, f64) = (10.0, 10e-3, 100e-9);
    let fall = ohms / (2.0 * henries);
    let free = 1.0 / (henries * farads).sqrt();
    let rings = (free * free - fall * fall).sqrt();
    let period = TAU / rings;
    let mut rig = Rig::new(period);
    let (_, plus, ground) = rig.source(battery(volts, 0.0));
    let (_, a) = rig.from(resistor(ohms), plus);
    let (_, b) = rig.from(coil(henries, 0.0), a);
    rig.between(capacitor(farads), b, ground);
    let mut bench = rig.start();
    let read = scope(&mut bench, period, 10, |bench| bench.volts(b));
    assert_eq!(bench.unsettled(), 0);
    let circuit = "5 V into 10 mH and 100 nF in a row, through 10 Ω";
    ledger.hold(circuit, "it rings at f = 1 / (2 π) × √(1 / (L C) - (R / 2 L)²)", rings / TAU, read.frequency.unwrap_or(0.0), "Hz", 0.01);
    ledger.hold(circuit, "and first swings to V (1 + e^(-π R / (2 L ω)))", volts * (1.0 + (-fall * PI / rings).exp()), read.max, "V", 0.01);

    ledger.close();
}

#[test]
fn a_tone_comes_through_as_large_and_as_late_as_reckoned() {
    let mut ledger = Ledger::new("tones");
    let tone = |hertz: f64| generator(WaveShape::Sine, 1.0, 0.0, hertz, 0.0);

    // What a capacitor and a coil let through of a tone, each by itself.
    let hertz = 1000.0;
    for (part, by_hand, ahead, circuit, sum, turned) in [
        (capacitor(100e-9), TAU * hertz * 100e-9, 90.0, "100 nF across 1 V at 1 kHz", "I = V / Xc, Xc = 1 / (2 π f C)", "the current is a quarter turn ahead of the voltage"),
        (coil(10e-3, 0.0), 1.0 / (TAU * hertz * 10e-3), -90.0, "10 mH across 1 V at 1 kHz", "I = V / XL, XL = 2 π f L", "the current is a quarter turn behind the voltage"),
    ] {
        let mut rig = Rig::new(1.0 / hertz);
        let (_, fed, ground) = rig.source(tone(hertz));
        let part = rig.between(part, fed, ground);
        let mut bench = rig.start();
        bench.run(2.0 / hertz);
        let [(amps, angle)] = sines(&mut bench, hertz, 8, |bench| [bench.amps(part, 0)]);
        assert_eq!(bench.unsettled(), 0);
        ledger.hold(circuit, sum, by_hand, amps, "A", 0.005);
        ledger.hold_near(circuit, turned, ahead, angle, "°", 1.0);
    }

    // A resistor and a capacitor as a filter, either way round, below, at and above its corner.
    let (ohms, farads) = (1000.0, 100e-9);
    let corner = 1.0 / (TAU * ohms * farads);
    for low_pass in [true, false] {
        for share in [0.1, 1.0, 10.0] {
            let hertz = share * corner;
            let mut rig = Rig::new(1.0 / hertz);
            let (_, fed, ground) = rig.source(tone(hertz));
            let (first, second) = if low_pass { (resistor(ohms), capacitor(farads)) } else { (capacitor(farads), resistor(ohms)) };
            let (_, out) = rig.from(first, fed);
            rig.between(second, out, ground);
            let mut bench = rig.start();
            bench.run(10.0 * ohms * farads + 2.0 / hertz);
            let [(size, angle)] = sines(&mut bench, hertz, 8, |bench| [bench.volts(out)]);
            assert_eq!(bench.unsettled(), 0);
            let (by_hand, turned, sum) = if low_pass {
                (1.0 / (1.0 + share * share).sqrt(), -share.atan().to_degrees(), "Vout / Vin = 1 / √(1 + (f / fc)²), fc = 1 / (2 π R C)")
            } else {
                (share / (1.0 + share * share).sqrt(), 90.0 - share.atan().to_degrees(), "Vout / Vin = (f / fc) / √(1 + (f / fc)²), fc = 1 / (2 π R C)")
            };
            let circuit = format!(
                "1 kΩ and 100 nF as a {} filter, at {} its corner of {}",
                if low_pass { "low-pass" } else { "high-pass" },
                if share < 1.0 { "a tenth of" } else if share > 1.0 { "ten times" } else { "just" },
                written(corner, "Hz")
            );
            ledger.hold(&circuit, sum, by_hand, size, "×", 0.005);
            ledger.hold_near(&circuit, if low_pass { "and late by atan(f / fc)" } else { "and early by 90° - atan(f / fc)" }, turned, angle, "°", 1.0);
        }
    }

    // A resistor and a coil do the same: fc = R / (2 π L).
    let (ohms, henries) = (100.0, 10e-3);
    let corner = ohms / (TAU * henries);
    let mut rig = Rig::new(1.0 / corner);
    let (_, fed, ground) = rig.source(tone(corner));
    let (_, out) = rig.from(coil(henries, 0.0), fed);
    rig.between(resistor(ohms), out, ground);
    let mut bench = rig.start();
    bench.run(10.0 * henries / ohms + 2.0 / corner);
    let [(size, angle)] = sines(&mut bench, corner, 8, |bench| [bench.volts(out)]);
    let circuit = "10 mH and 100 Ω as a low-pass filter, at its corner";
    ledger.hold(circuit, "Vout / Vin = 1 / √2 at fc = R / (2 π L)", 1.0 / SQRT_2, size, "×", 0.005);
    ledger.hold_near(circuit, "and late by an eighth of a turn", -45.0, angle, "°", 1.0);

    // A coil, a capacitor and a resistor in a row: where they resonate, and either side of it.
    let (ohms, henries, farads): (f64, f64, f64) = (100.0, 10e-3, 100e-9);
    let resonance = 1.0 / (TAU * (henries * farads).sqrt());
    let quality = (henries / farads).sqrt() / ohms;
    let half_power = resonance * ((1.0 + 1.0 / (4.0 * quality * quality)).sqrt() - 1.0 / (2.0 * quality));
    for (hertz, at) in [(resonance, "at its resonance"), (0.5 * resonance, "at half its resonance"), (2.0 * resonance, "at twice its resonance"), (half_power, "at the lower edge of its band")] {
        let mut rig = Rig::new(1.0 / hertz);
        let (_, fed, ground) = rig.source(tone(hertz));
        let (_, a) = rig.from(coil(henries, 0.0), fed);
        let (_, b) = rig.from(capacitor(farads), a);
        rig.between(resistor(ohms), b, ground);
        let mut bench = rig.start();
        bench.run(5e-3 + 2.0 / hertz);
        let [(across_resistor, angle), (across_capacitor, _)] = sines(&mut bench, hertz, 8, |bench| [bench.volts(b), bench.volts(a) - bench.volts(b)]);
        assert_eq!(bench.unsettled(), 0);
        let reactance = TAU * hertz * henries - 1.0 / (TAU * hertz * farads);
        let circuit = format!("10 mH, 100 nF and 100 Ω in a row, {at}: {}", written(hertz, "Hz"));
        ledger.hold(&circuit, "VR / Vin = R / √(R² + (XL - Xc)²)", ohms / ohms.hypot(reactance), across_resistor, "×", 0.005);
        if hertz == resonance {
            ledger.hold_near(&circuit, "f0 = 1 / (2 π √(L C)): the current is in step with the voltage", 0.0, angle, "°", 1.0);
            ledger.hold(&circuit, "and the capacitor has Q times what is fed in, Q = √(L / C) / R", quality, across_capacitor, "×", 0.01);
        }
    }

    // What a meter reads of a wave: its root mean square.
    for (shape, by_hand, sum) in [
        (WaveShape::Sine, 10.0 / SQRT_2, "Vrms = Vp / √2"),
        (WaveShape::Square, 10.0, "Vrms = Vp"),
        (WaveShape::Triangle, 10.0 / 3.0_f64.sqrt(), "Vrms = Vp / √3"),
    ] {
        let mut rig = Rig::new(1e-3);
        let (_, fed, ground) = rig.source(generator(shape, 10.0, 0.0, 1000.0, 0.0));
        let load = rig.between(resistor(1000.0), fed, ground);
        let mut bench = rig.start();
        bench.run(2e-3);
        let [volts, watts] = readings(&mut bench, 1e-3 / 400.0, 2000, |bench| [bench.volts(fed), heat(bench, load)]);
        let read = analyze(&volts, 1e-3 / 400.0);
        let circuit = format!("a {} of 10 V at 1 kHz across 1 kΩ", shape.name().to_lowercase());
        ledger.hold(&circuit, sum, by_hand, read.rms, "V", 0.005);
        let mean = watts.iter().map(|&each| f64::from(each)).sum::<f64>() / watts.len() as f64;
        ledger.hold(&circuit, "P = Vrms² / R", by_hand * by_hand / 1000.0, mean, "W", 0.01);
    }

    // A transformer: the mains of 220 V down to 12 V.
    for (load, by_hand, circuit, sum) in [
        (12.0, 12.0, "220 V of mains into a transformer of 220 V to 12 V, 1 A, with 12 Ω on it", "Vs = Vp × Ns / Np = 12 V, at the 1 A it is made for"),
        (100_000.0, 13.8, "the same with nothing on it", "fifteen hundredths more than it is named for, as its sheet says of one of 12 VA"),
    ] {
        let mut rig = Rig::new(1.0 / 60.0);
        let (_, live, ground) = rig.source(generator(WaveShape::Sine, 311.0, 0.0, 60.0, 0.5));
        let (_, pins) = rig.put(PartKind::unit("220/12V 1A"));
        rig.tie(&[live, pins[0]]);
        rig.tie(&[ground, pins[1], pins[3]]);
        rig.between(resistor(load), pins[2], pins[3]);
        let mut bench = rig.start();
        bench.run(0.5);
        let read = scope(&mut bench, 1.0 / 60.0, 6, |bench| bench.volts(pins[2]));
        assert_eq!(bench.unsettled(), 0);
        ledger.hold(circuit, sum, by_hand, read.ac_rms, "V", 0.01);
    }

    ledger.close();
}

#[test]
fn a_555_and_a_regulator_do_what_their_formulas_say() {
    use crate::units::{REG_IN, REG_OUT, REG_REF, TIMER_CTRL, TIMER_DISCH, TIMER_GND, TIMER_OUT, TIMER_RESET, TIMER_THRES, TIMER_TRIG, TIMER_VCC};
    let mut ledger = Ledger::new("timers and regulators");

    // A 555 that runs by itself: two resistors and a capacitor set how fast.
    for (number, upper, lower, farads) in [("NE555", 1000.0, 10_000.0, 100e-9), ("NE555", 10_000.0, 100_000.0, 10e-6), ("TLC555", 4700.0, 47_000.0, 10e-9)] {
        let by_hand = 1.44 / ((upper + 2.0 * lower) * farads);
        let period = 1.0 / by_hand;
        let mut rig = Rig::new(period);
        let (_, plus, ground) = rig.source(battery(9.0, 0.0));
        let (_, pins) = rig.put(PartKind::unit(number));
        rig.tie(&[plus, pins[TIMER_VCC], pins[TIMER_RESET]]);
        rig.tie(&[ground, pins[TIMER_GND]]);
        let (_, discharge) = rig.from(resistor(upper), plus);
        rig.tie(&[discharge, pins[TIMER_DISCH]]);
        let (_, timing) = rig.from(resistor(lower), discharge);
        rig.tie(&[timing, pins[TIMER_THRES], pins[TIMER_TRIG]]);
        rig.between(capacitor(farads), timing, ground);
        rig.between(capacitor(10e-9), pins[TIMER_CTRL], ground);
        rig.between(resistor(10_000.0), pins[TIMER_OUT], ground);
        let mut bench = rig.start();
        bench.run(3.0 * period);
        let read = scope(&mut bench, period, 12, |bench| bench.volts(pins[TIMER_OUT]));
        assert_eq!(bench.unsettled(), 0);
        let circuit = format!("{number} on 9 V: {} to the supply, {} below it, and {}", written(upper, "Ω"), written(lower, "Ω"), written(farads, "F"));
        ledger.hold(&circuit, "f = 1.44 / ((RA + 2 RB) C)", by_hand, read.frequency.unwrap_or(0.0), "Hz", 0.03);
        // The leg that empties the capacitor is a switch of 12 Ω, and the upper resistor
        // feeds it all the while: it keeps a little voltage, and the capacitor empties
        // towards that and not towards nothing. With a small upper resistor that shows.
        let keeps = 9.0 * 12.0 / (upper + 12.0);
        let up = (upper + lower) * farads * 2.0_f64.ln();
        let down = (lower + 1.0 / (1.0 / upper + 1.0 / 12.0)) * farads * ((6.0 - keeps) / (3.0 - keeps)).ln();
        ledger.hold(&circuit, "the same with what its discharge leg keeps while it empties the capacitor", 1.0 / (up + down), read.frequency.unwrap_or(0.0), "Hz", 0.005);
        ledger.hold(&circuit, "it is high for (RA + RB) / (RA + 2 RB) of the time", (upper + lower) / (upper + 2.0 * lower), read.duty.unwrap_or(0.0), "%", 0.03);
    }

    // A 555 that gives one pulse when it is pushed.
    let (ohms, farads) = (100_000.0, 1e-6);
    let mut rig = Rig::new(0.02);
    let (_, plus, ground) = rig.source(battery(9.0, 0.0));
    let (_, pins) = rig.put(PartKind::unit("NE555"));
    rig.tie(&[plus, pins[TIMER_VCC], pins[TIMER_RESET]]);
    rig.tie(&[ground, pins[TIMER_GND]]);
    let (_, timing) = rig.from(resistor(ohms), plus);
    rig.tie(&[timing, pins[TIMER_THRES], pins[TIMER_DISCH]]);
    rig.between(capacitor(farads), timing, ground);
    let (_, trigger) = rig.from(resistor(10_000.0), plus);
    rig.tie(&[trigger, pins[TIMER_TRIG]]);
    let button = rig.between(PartKind::PushButton { pressed: false }, trigger, ground);
    rig.between(capacitor(10e-9), pins[TIMER_CTRL], ground);
    rig.between(resistor(10_000.0), pins[TIMER_OUT], ground);
    let mut bench = rig.start();
    bench.run(0.02);
    bench.press(button, true);
    let pushed = bench.time();
    bench.run(2e-3);
    bench.press(button, false);
    let every = 2e-4;
    let [out] = readings(&mut bench, every, 1000, |bench| [bench.volts(pins[TIMER_OUT])]);
    assert_eq!(bench.unsettled(), 0);
    assert!(out[0] > 4.5, "it did not start: {} V at its output", out[0]);
    let fell = out.iter().position(|&volts| volts < 4.5).expect("its pulse ends");
    let lasted = bench.time() - every * (out.len() - fell) as f64 - pushed;
    ledger.hold("an NE555 with 100 kΩ and 1 µF, pushed once", "its pulse lasts 1.1 × R × C", 1.1 * ohms * farads, lasted, "s", 0.01);

    // A regulator holds its voltage, falls out without headroom, and turns the rest into heat.
    let regulated = |number: &str, input: f64, load: f64| {
        let mut rig = Rig::new(1e-3);
        let (_, plus, ground) = rig.source(battery(input, 0.0));
        let (part, pins) = rig.put(PartKind::unit(number));
        rig.tie(&[plus, pins[REG_IN]]);
        rig.tie(&[ground, pins[REG_REF]]);
        rig.between(resistor(load), pins[REG_OUT], ground);
        let bench = rig.settled(0.02);
        (bench.volts(pins[REG_OUT]), bench.heat(part))
    };
    for input in [9.0, 12.0, 24.0] {
        ledger.hold(&format!("a 7805 fed {input} V, with 100 Ω on it"), "Vout = 5 V, whatever it is fed above 7 V", 5.0, regulated("7805", input, 100.0).0, "V", 0.01);
    }
    ledger.hold("a 7805 fed 6 V, with 100 Ω on it", "it needs 2 V for itself: Vout = Vin - 2 V", 4.0, regulated("7805", 6.0, 100.0).0, "V", 0.01);
    ledger.hold("a 7805 fed 12 V, with 10 Ω on it", "the heat: P = (Vin - Vout) × I", 7.0 * 0.5, regulated("7805", 12.0, 10.0).1, "W", 0.03);
    ledger.hold("an AMS1117-3.3 fed 5 V, with 33 Ω on it", "Vout = 3.3 V", 3.3, regulated("AMS1117-3.3", 5.0, 33.0).0, "V", 0.01);

    // One that is set by two resistors.
    for second in [720.0, 1500.0] {
        let first = 240.0;
        let mut rig = Rig::new(1e-3);
        let (_, plus, ground) = rig.source(battery(15.0, 0.0));
        let (_, pins) = rig.put(PartKind::unit("LM317T"));
        rig.tie(&[plus, pins[REG_IN]]);
        rig.between(resistor(first), pins[REG_OUT], pins[REG_REF]);
        rig.between(resistor(second), pins[REG_REF], ground);
        rig.between(resistor(1000.0), pins[REG_OUT], ground);
        let bench = rig.settled(0.02);
        let simple = 1.25 * (1.0 + second / first);
        let circuit = format!("an LM317T with 240 Ω and {} on 15 V", written(second, "Ω"));
        ledger.hold(&circuit, "Vout = 1.25 V × (1 + R2 / R1)", simple, bench.volts(pins[REG_OUT]), "V", 0.015);
        ledger.hold(&circuit, "the same with the 50 µA of its third leg: + 50 µA × R2", simple + 50e-6 * second, bench.volts(pins[REG_OUT]), "V", 0.005);
    }

    // And one for the rail below ground.
    let mut rig = Rig::new(1e-3);
    let (_, cell) = rig.put(battery(9.0, 0.0));
    rig.ground(cell[0]);
    let (_, pins) = rig.put(PartKind::unit("7905"));
    rig.tie(&[cell[1], pins[REG_IN]]);
    rig.ground(pins[REG_REF]);
    let (_, ground) = rig.put(PartKind::Ground);
    rig.between(resistor(100.0), pins[REG_OUT], ground[0]);
    let bench = rig.settled(0.02);
    ledger.hold("a 7905 fed -9 V, with 100 Ω on it", "Vout = -5 V", -5.0, bench.volts(pins[REG_OUT]), "V", 0.01);

    // A whole supply: the mains through a transformer, a bridge and a capacitor into a 7805.
    let mut rig = Rig::new(1.0 / 60.0);
    let (_, live, ground) = rig.source(generator(WaveShape::Sine, 311.0, 0.0, 60.0, 0.5));
    let (_, windings) = rig.put(PartKind::unit("220/12V 1A"));
    rig.tie(&[live, windings[0]]);
    rig.tie(&[ground, windings[1]]);
    let (_, bridge) = rig.put(PartKind::unit("W10M"));
    rig.tie(&[windings[2], bridge[0]]);
    rig.tie(&[windings[3], bridge[1]]);
    rig.ground(bridge[3]);
    rig.between(capacitor(1000e-6), bridge[2], bridge[3]);
    let (_, pins) = rig.put(PartKind::unit("7805"));
    rig.tie(&[bridge[2], pins[REG_IN]]);
    rig.tie(&[bridge[3], pins[REG_REF]]);
    rig.between(resistor(100.0), pins[REG_OUT], bridge[3]);
    let mut bench = rig.start();
    bench.run(0.5);
    let read = scope(&mut bench, 1.0 / 60.0, 6, |bench| bench.volts(bridge[2]));
    assert_eq!(bench.unsettled(), 0);
    let circuit = "220 V of mains, a transformer to 12 V, a W10M bridge and 1000 µF, feeding a 7805 with 100 Ω on it";
    ledger.hold(
        circuit,
        "at the capacitor: Vs × √2 - 2 × 0.7 V, Vs = 13.8 V with next to nothing taken",
        13.8 * SQRT_2 - 1.4,
        read.max,
        "V",
        // The capacitor is filled in short pulses of several times what the regulator takes,
        // and in those the winding and the diodes drop more than they do at rest.
        0.06,
    );
    ledger.hold(circuit, "and 5 V behind the regulator", 5.0, bench.volts(pins[REG_OUT]), "V", 0.01);

    ledger.close();
}

/// The supplies an op-amp is tried on, either side of ground: what its sheet lets it have.
fn rails_for(model: OpAmpType) -> f64 {
    match model {
        OpAmpType::Mcp6001 | OpAmpType::Mcp6002 | OpAmpType::Mcp6004 | OpAmpType::Lmv358 => 2.5,
        OpAmpType::Tlc272 | OpAmpType::Lmc6482 => 5.0,
        _ => 12.0,
    }
}

/// An op-amp between its two supplies: where its legs are.
struct Amp {
    plus: P,
    minus: P,
    out: P,
    ground: P,
}

fn amp(rig: &mut Rig, model: OpAmpType, rails: f64) -> Amp {
    let (up, ground, down) = rig.rails(rails, 0.0);
    let (_, pins) = rig.put(PartKind::OpAmp { model });
    rig.tie(&[up, pins[3]]);
    rig.tie(&[down, pins[4]]);
    Amp {
        plus: pins[0],
        minus: pins[1],
        out: pins[2],
        ground,
    }
}

/// How an op-amp is wired with its two resistors.
#[derive(Clone, Copy, PartialEq)]
enum Wired {
    /// The signal through the first resistor to the inverting input.
    Inverting,
    /// The signal at the other input, the first resistor to ground.
    NonInverting,
    /// The output straight back: no resistors.
    Follower,
}

/// An amplifier of a tone, with a light load: where the tone goes in and where it comes out.
fn amplifier(model: OpAmpType, wired: Wired, hertz: f64, amplitude: f64, first: f64, second: f64) -> (Rig, P, P) {
    let mut rig = Rig::new(1.0 / hertz);
    let (_, fed, _) = rig.source(generator(WaveShape::Sine, amplitude, 0.0, hertz, 0.0));
    let amp = amp(&mut rig, model, rails_for(model));
    match wired {
        Wired::Inverting => {
            rig.between(resistor(first), fed, amp.minus);
            rig.between(resistor(second), amp.minus, amp.out);
            rig.tie(&[amp.ground, amp.plus]);
        }
        Wired::NonInverting => {
            rig.tie(&[fed, amp.plus]);
            rig.between(resistor(first), amp.minus, amp.ground);
            rig.between(resistor(second), amp.out, amp.minus);
        }
        Wired::Follower => {
            rig.tie(&[fed, amp.plus]);
            rig.tie(&[amp.out, amp.minus]);
        }
    }
    rig.between(resistor(100_000.0), amp.out, amp.ground);
    (rig, fed, amp.out)
}

/// What an amplifier makes of its tone: how many times larger it comes out, and how many
/// degrees ahead of what went in.
fn gain_of(rig: &Rig, hertz: f64, input: P, output: P) -> (f64, f64) {
    let mut bench = rig.start();
    bench.run(20.0 / hertz);
    let [fed, given] = sines(&mut bench, hertz, 8, |bench| [bench.volts(input), bench.volts(output)]);
    assert_eq!(bench.unsettled(), 0, "the solver did not settle");
    (given.0 / fed.0, turn(given.1 - fed.1))
}

#[test]
fn every_op_amp_amplifies_by_its_two_resistors() {
    let mut ledger = Ledger::new("op-amps");
    for model in OpAmpType::ALL {
        let rails = rails_for(model);
        let amplitude = if rails < 3.0 { 0.5 } else { 1.0 };
        let name = model.name();
        let (rig, fed, out) = amplifier(model, Wired::Inverting, 1000.0, amplitude, 10_000.0, 20_000.0);
        let (gain, angle) = gain_of(&rig, 1000.0, fed, out);
        let circuit = format!("{name} on ±{rails} V, 10 kΩ and 20 kΩ, inverting, {} at 1 kHz", written(amplitude, "V"));
        ledger.hold(&circuit, "Vout / Vin = -R2 / R1", 2.0, gain, "×", 0.005);
        ledger.hold_near(&circuit, "and turned over: half a turn", 180.0, angle, "°", 1.0);

        let (rig, fed, out) = amplifier(model, Wired::NonInverting, 1000.0, amplitude, 10_000.0, 20_000.0);
        let (gain, angle) = gain_of(&rig, 1000.0, fed, out);
        let circuit = format!("{name} on ±{rails} V, 10 kΩ and 20 kΩ, not inverting");
        ledger.hold(&circuit, "Vout / Vin = 1 + R2 / R1", 3.0, gain, "×", 0.005);
        ledger.hold_near(&circuit, "and in step", 0.0, angle, "°", 1.0);

        let (rig, fed, out) = amplifier(model, Wired::Follower, 1000.0, amplitude, 0.0, 0.0);
        let (gain, _) = gain_of(&rig, 1000.0, fed, out);
        ledger.hold(&format!("{name} on ±{rails} V as a follower"), "Vout = Vin", 1.0, gain, "×", 0.005);
    }
    ledger.close();
}

#[test]
fn every_op_amp_is_as_fast_and_swings_as_far_as_its_sheet_says() {
    let mut ledger = Ledger::new("op-amps, their limits");
    for model in OpAmpType::ALL {
        let (sheet, rails, name) = (model.model(), rails_for(model), model.name());

        // As far as its output goes, either way, with next to nothing on it.
        for up in [true, false] {
            let mut rig = Rig::new(1e-4);
            let (_, drive, _) = rig.source(battery(0.5, 0.0));
            let amp = amp(&mut rig, model, rails);
            let (driven, held) = if up { (amp.plus, amp.minus) } else { (amp.minus, amp.plus) };
            rig.tie(&[drive, driven]);
            rig.tie(&[amp.ground, held]);
            rig.between(resistor(1e6), amp.out, amp.ground);
            let bench = rig.settled(2e-3);
            let (by_hand, sum) = if up {
                (rails - sheet.drop_high, format!("as high as it goes: {} short of its upper rail", written(sheet.drop_high, "V")))
            } else {
                (sheet.drop_low - rails, format!("as low as it goes: {} short of its lower rail", written(sheet.drop_low, "V")))
            };
            ledger.hold_near(&format!("{name} on ±{rails} V, driven all the way"), &sum, by_hand, bench.volts(amp.out), "V", 0.005);
        }

        // How much it amplifies at a tenth of its gain-bandwidth, set for ten times.
        let hertz = sheet.gbw / 10.0;
        let (rig, fed, out) = amplifier(model, Wired::NonInverting, hertz, 0.01, 1000.0, 9000.0);
        let (gain, angle) = gain_of(&rig, hertz, fed, out);
        let circuit = format!("{name} set for ten times, at {}", written(hertz, "Hz"));
        ledger.hold(&circuit, &format!("at GBW / 10 the gain is down to 10 / √2, GBW = {}", written(sheet.gbw, "Hz")), 10.0 / SQRT_2, gain, "×", 0.02);
        ledger.hold_near(&circuit, "and an eighth of a turn late", -45.0, angle, "°", 2.5);

        // How fast its output moves when its input leaps.
        let step = if rails < 3.0 {
            2.0
        } else if rails < 6.0 {
            4.0
        } else {
            10.0
        };
        let ramp = step / sheet.slew;
        let period = 40.0 * ramp;
        let mut rig = Rig::new(ramp);
        let (_, fed, _) = rig.source(generator(WaveShape::Square, 0.5 * step, 0.0, 1.0 / period, 0.0));
        let amp = amp(&mut rig, model, rails);
        rig.tie(&[fed, amp.plus]);
        rig.tie(&[amp.out, amp.minus]);
        rig.between(resistor(100_000.0), amp.out, amp.ground);
        let mut bench = rig.start();
        // The second leap, downwards: the first sets out from nothing, and is half a leap.
        bench.run_to(0.5 * period - 0.2 * ramp);
        let began = bench.time();
        let every = ramp / 200.0;
        let [out] = readings(&mut bench, every, 600, |bench| [bench.volts(amp.out)]);
        assert_eq!(bench.unsettled(), 0);
        let passes = |level: f64| {
            let index = out.iter().position(|&volts| f64::from(volts) <= level).unwrap_or_else(|| panic!("{name} never came down to {level} V"));
            let (before, after) = (f64::from(out[index.saturating_sub(1)]), f64::from(out[index]));
            let part = if (before - after).abs() > 1e-12 { (before - level) / (before - after) } else { 1.0 };
            began + every * (index as f64 + part)
        };
        let (first, second) = (passes(0.5 * step - 0.2 * step), passes(0.5 * step - 0.6 * step));
        ledger.hold(
            &format!("{name} as a follower, its input leaping by {step} V"),
            &format!("its output moves at its slew rate: {} a microsecond", written(sheet.slew * 1e-6, "V")),
            sheet.slew,
            0.4 * step / (second - first),
            "V/s",
            0.02,
        );
    }
    ledger.close();
}

#[test]
fn an_op_amp_adds_subtracts_integrates_and_clips_as_reckoned() {
    let mut ledger = Ledger::new("op-amps, what they are built into");
    for model in [OpAmpType::Lm741, OpAmpType::Lm358, OpAmpType::Tl072] {
        let (sheet, name) = (model.model(), model.name());

        // Two voltages added, each by its own resistor.
        let mut rig = Rig::new(1e-3);
        let (_, first, _) = rig.source(battery(1.0, 0.0));
        let (_, second, _) = rig.source(battery(0.5, 0.0));
        let amp_ = amp(&mut rig, model, 12.0);
        rig.between(resistor(10_000.0), first, amp_.minus);
        rig.between(resistor(20_000.0), second, amp_.minus);
        rig.between(resistor(20_000.0), amp_.minus, amp_.out);
        rig.tie(&[amp_.ground, amp_.plus]);
        rig.between(resistor(100_000.0), amp_.out, amp_.ground);
        let bench = rig.settled(5e-3);
        ledger.hold(
            &format!("{name} adding 1 V through 10 kΩ and 0.5 V through 20 kΩ, with 20 kΩ back"),
            "Vout = -(Rf / R1 × V1 + Rf / R2 × V2)",
            -(2.0 * 1.0 + 1.0 * 0.5),
            bench.volts(amp_.out),
            "V",
            0.005,
        );

        // The difference of two voltages.
        let mut rig = Rig::new(1e-3);
        let (_, lower, _) = rig.source(battery(1.0, 0.0));
        let (_, upper, _) = rig.source(battery(1.5, 0.0));
        let amp_ = amp(&mut rig, model, 12.0);
        rig.between(resistor(10_000.0), lower, amp_.minus);
        rig.between(resistor(20_000.0), amp_.minus, amp_.out);
        rig.between(resistor(10_000.0), upper, amp_.plus);
        rig.between(resistor(20_000.0), amp_.plus, amp_.ground);
        rig.between(resistor(100_000.0), amp_.out, amp_.ground);
        let bench = rig.settled(5e-3);
        ledger.hold(
            &format!("{name} taking 1 V from 1.5 V, 10 kΩ and 20 kΩ on either side"),
            "Vout = R2 / R1 × (V2 - V1)",
            2.0 * 0.5,
            bench.volts(amp_.out),
            "V",
            0.005,
        );

        // A square wave made into a triangle.
        let (ohms, farads, hertz) = (10_000.0, 100e-9, 1000.0);
        let mut rig = Rig::new(1.0 / hertz);
        let (_, fed, _) = rig.source(generator(WaveShape::Square, 1.0, 0.0, hertz, 0.0));
        let amp_ = amp(&mut rig, model, 12.0);
        rig.between(resistor(ohms), fed, amp_.minus);
        rig.between(capacitor(farads), amp_.minus, amp_.out);
        rig.tie(&[amp_.ground, amp_.plus]);
        rig.between(resistor(100_000.0), amp_.out, amp_.ground);
        let mut bench = rig.start();
        bench.run(2.0 / hertz);
        let read = scope(&mut bench, 1.0 / hertz, 5, |bench| bench.volts(amp_.out));
        assert_eq!(bench.unsettled(), 0);
        ledger.hold(
            &format!("{name} integrating a square wave of 1 V at 1 kHz, 10 kΩ and 100 nF"),
            "the triangle is Vp × (T / 2) / (R C) from foot to top",
            1.0 * (0.5 / hertz) / (ohms * farads),
            read.peak_to_peak,
            "V",
            0.02,
        );

        // Asked for more than its supply has, it stops short of the rails.
        let (rig, _, out) = amplifier(model, Wired::Inverting, 1000.0, 2.0, 10_000.0, 100_000.0);
        let mut bench = rig.start();
        bench.run(2e-3);
        let read = scope(&mut bench, 1e-3, 5, |bench| bench.volts(out));
        assert_eq!(bench.unsettled(), 0);
        let circuit = format!("{name} on ±12 V set for ten times, fed 2 V");
        ledger.hold(&circuit, &format!("it clips {} short of its upper rail", written(sheet.drop_high, "V")), 12.0 - sheet.drop_high, read.max, "V", 0.01);
        ledger.hold(&circuit, &format!("and {} short of its lower rail", written(sheet.drop_low, "V")), sheet.drop_low - 12.0, read.min, "V", 0.01);
    }
    ledger.close();
}

#[test]
fn a_comparator_and_a_trigger_switch_where_reckoned() {
    let mut ledger = Ledger::new("comparators");
    // Where a trace that falls through a level on its way down, or rises through it, does
    // so, and what the other trace is at that moment.
    let at_crossing = |trace: &[f32], other: &[f32], level: f64, rising: bool| {
        let index = (1..trace.len())
            .find(|&index| {
                let (before, after) = (f64::from(trace[index - 1]), f64::from(trace[index]));
                if rising {
                    before < level && after >= level
                } else {
                    before > level && after <= level
                }
            })
            .expect("it switches");
        let (before, after) = (f64::from(trace[index - 1]), f64::from(trace[index]));
        let part = (level - before) / (after - before);
        f64::from(other[index - 1]) + part * f64::from(other[index] - other[index - 1])
    };

    // A comparator with an open collector: a divider says where, a resistor pulls its output up.
    let mut rig = Rig::new(2e-3);
    let (_, plus, ground) = rig.source(battery(5.0, 0.0));
    let (_, level) = rig.from(resistor(10_000.0), plus);
    rig.between(resistor(15_000.0), level, ground);
    let (_, fed, _) = rig.source(generator(WaveShape::Triangle, 2.5, 2.5, 10.0, 0.0));
    let (_, pins) = rig.put(PartKind::unit("LM393"));
    rig.tie(&[fed, pins[0]]);
    rig.tie(&[level, pins[1]]);
    rig.tie(&[plus, pins[3]]);
    rig.tie(&[ground, pins[4]]);
    rig.between(resistor(10_000.0), plus, pins[2]);
    let mut bench = rig.start();
    let [input, out] = readings(&mut bench, 2e-5, 5000, |bench| [bench.volts(fed), bench.volts(pins[2])]);
    assert_eq!(bench.unsettled(), 0);
    let by_hand = 5.0 * 15_000.0 / 25_000.0;
    let circuit = "an LM393 on 5 V, 10 kΩ over 15 kΩ at one input, a slow triangle at the other, 10 kΩ pulling its output up";
    ledger.hold(circuit, "it lets go where the triangle passes V × R2 / (R1 + R2) on its way up", by_hand, at_crossing(&out, &input, 2.5, true), "V", 0.005);
    ledger.hold(circuit, "and pulls down again where it passes it on its way down", by_hand, at_crossing(&out, &input, 2.5, false), "V", 0.005);
    let highest = out.iter().copied().fold(f32::MIN, f32::max);
    let lowest = out.iter().copied().fold(f32::MAX, f32::min);
    ledger.hold(circuit, "let go, its output is at the supply", 5.0, f64::from(highest), "V", 0.005);
    ledger.hold_below(circuit, "pulling down, it is under 0.4 V", 0.4, f64::from(lowest), "V");

    // An op-amp that feeds a part of its output back to its other input: two levels, one
    // for each way.
    let (first, second, rails) = (10_000.0, 100_000.0, 12.0);
    let sheet = OpAmpType::Lm741.model();
    let mut rig = Rig::new(2e-3);
    let (_, fed, _) = rig.source(generator(WaveShape::Triangle, 2.0, 0.0, 10.0, 0.0));
    let amp = amp(&mut rig, OpAmpType::Lm741, rails);
    rig.tie(&[fed, amp.minus]);
    rig.between(resistor(first), amp.plus, amp.ground);
    rig.between(resistor(second), amp.out, amp.plus);
    let mut bench = rig.start();
    bench.run(0.1);
    let [input, out] = readings(&mut bench, 2e-5, 5000, |bench| [bench.volts(fed), bench.volts(amp.out)]);
    assert_eq!(bench.unsettled(), 0);
    let share = first / (first + second);
    let circuit = "an LM741 on ±12 V, a slow triangle at its inverting input, 10 kΩ and 100 kΩ from its output to the other";
    ledger.hold(
        circuit,
        "it goes low where the triangle passes +Vsat × R1 / (R1 + R2), Vsat = 10.5 V",
        (rails - sheet.drop_high) * share,
        at_crossing(&out, &input, 0.0, false),
        "V",
        0.01,
    );
    ledger.hold(
        circuit,
        "and high again where it passes -Vsat × R1 / (R1 + R2)",
        -(rails - sheet.drop_low) * share,
        at_crossing(&out, &input, 0.0, true),
        "V",
        0.01,
    );

    ledger.close();
}

/// The amplifier a student built in Kislap and in another program, and found unlike: an
/// LM741 with 10 kΩ and 20 kΩ, fed 2 V from peak to peak at 1 kHz, which should give 4 V.
/// The other program gave 3.99 V. Kislap gave 28 mV, and that was the wiring: the symbol
/// of the other program had been turned over, which puts the leg for its negative supply
/// at the top, and the picture was copied as it looked. In Kislap the upper leg is V+,
/// and it had been given the negative battery.
///
/// Built here from the parts as they come off the list (a generator with 50 Ω of its own,
/// batteries with 1.5 Ω), wired right it gives what the sum gives and what the other
/// program gives; wired as in the picture it does not amplify here either. It gave the
/// 28 mV again until 0.1.19. Since then an op-amp without room to work is held where it
/// rests as firmly as at the ends of its swing, and what is left is the 3 mV that come
/// through its two resistors into its output (`tools/sums-moved.txt` has the move and its
/// reason). What Kislap owed was to say why: `doing.rs` says it now, and the amplifier
/// ends as a real one does.
#[test]
fn the_amplifier_of_the_comparison_gives_what_the_other_program_gives() {
    let mut ledger = Ledger::new("the amplifier of the comparison");
    let swing = |rails: f64, own: f64, turned: bool| {
        let mut rig = Rig::new(1e-3);
        let (_, fed, ground) = rig.source(generator(WaveShape::Sine, 1.0, 0.0, 1000.0, own));
        let (up, _, down) = rig.rails(rails, 1.5);
        let (_, pins) = rig.put(PartKind::OpAmp { model: OpAmpType::Lm741 });
        let (above, below) = if turned { (down, up) } else { (up, down) };
        rig.tie(&[above, pins[3]]);
        rig.tie(&[below, pins[4]]);
        rig.tie(&[ground, pins[0]]);
        rig.between(resistor(10_000.0), fed, pins[1]);
        rig.between(resistor(20_000.0), pins[1], pins[2]);
        let mut bench = rig.start();
        bench.run(3e-3);
        let read = scope(&mut bench, 1e-3, 5, |bench| bench.volts(pins[2]));
        assert_eq!(bench.unsettled(), 0);
        read.peak_to_peak
    };
    let circuit = "an LM741 with 10 kΩ and 20 kΩ, fed 2 V from peak to peak at 1 kHz, on two batteries of 15 V";
    ledger.hold(circuit, "Vout = Vin × R2 / R1 = 4 V from peak to peak", 4.0, swing(15.0, 50.0, false), "V", 0.01);
    ledger.hold(circuit, "with the 50 Ω of the generator beside R1: Vin × R2 / (R1 + 50 Ω)", 2.0 * 20_000.0 / 10_050.0, swing(15.0, 50.0, false), "V", 0.002);
    ledger.hold("the same on ±12 V, as the other program had it", "what the other program shows: 3.99 V", 3.99, swing(12.0, 50.0, false), "V", 0.005);
    ledger.hold("the same on ±12 V with a generator that has no resistance, as the other program's has", "what the other program shows: 3.99 V", 3.99, swing(12.0, 0.0, false), "V", 0.005);
    ledger.hold_below(
        "the same with its two supplies changed over, as it was copied from the picture",
        "it does not amplify: a few thousandths of a volt come through its two resistors",
        0.01,
        swing(15.0, 50.0, true),
        "V",
    );
    ledger.close();
}

/// A resistor of a kind that is sold: carbon film is within 5 % of its mark, metal film within 1 %.
fn resistor_of(ohms: f64, make: ResKind) -> PartKind {
    PartKind::Resistor { ohms, watts: 0.25, make }
}

/// A capacitor of a kind that is sold, with the tolerance that kind has.
fn capacitor_of(farads: f64, make: CapKind) -> PartKind {
    PartKind::Capacitor {
        farads,
        polarized: false,
        volts: 50.0,
        make,
    }
}

/// What a resistor or a capacitor of a circuit really is, as the solver is given it: the
/// ohms of the one, the farads of the other. With parts as they are bought that is not
/// what is marked on it.
fn real(rig: &Rig, part: PartId) -> f64 {
    let netlist = Netlist::build(&rig.doc);
    match netlist.circuit.devices[netlist.part_device[&part]].kind {
        DeviceKind::Resistor { ohms } => ohms,
        DeviceKind::Capacitor { farads } => farads,
        ref other => panic!("{other:?} has no one value"),
    }
}

/// The sums of the book with parts as they are bought. Every other sum here is held with
/// each part at the value marked on it. A real resistor is within five per cent of its
/// mark, or within one, and a ceramic capacitor within ten; switched to "Parts as they are
/// bought", Kislap gives each piece its own share of that, the same every time. Then no
/// sum of the book comes out to the last figure, and what a student can hold the circuit
/// to is two things. It lies between the worst cases, which are reckoned by hand from the
/// tolerances alone. And with the pieces as they came, measured one by one, the sum is as
/// exact as it ever was. Both are held here, for six draws of pieces of three circuits.
#[test]
fn parts_as_they_are_bought_stay_between_their_worst_cases() {
    let mut ledger = Ledger::new("parts as they are bought");
    // How far each piece was from its mark, as a share of what its kind allows.
    let mut leans: Vec<f64> = Vec::new();
    for draw in 0..6 {
        // A piece is known by its place among the parts of a circuit: so many more
        // grounds stand before these, and they are other pieces at each draw.
        let others = |rig: &mut Rig, ground: P| (0..draw).for_each(|_| rig.ground(ground));
        let drawn = format!("draw {}", draw + 1);

        // A divider: the one kind of resistor above, the other below.
        let mut rig = Rig::new(1e-3);
        rig.doc.as_bought = true;
        let (_, plus, ground) = rig.source(battery(9.0, 0.0));
        others(&mut rig, ground);
        let (upper, middle) = rig.from(resistor_of(10_000.0, ResKind::CarbonFilm), plus);
        let lower = rig.between(resistor_of(4700.0, ResKind::MetalFilm), middle, ground);
        let (r1, r2) = (real(&rig, upper), real(&rig, lower));
        leans.extend([(r1 / 10_000.0 - 1.0) / 0.05, (r2 / 4700.0 - 1.0) / 0.01]);
        let out = rig.settled(5e-3).volts(middle);
        let circuit = format!("{drawn}: 9 V over 10 kΩ of carbon film (5 %) and 4.7 kΩ of metal film (1 %)");
        let share = |upper: f64, lower: f64| 9.0 * lower / (upper + lower);
        ledger.hold_between(&circuit, "Vout = V × R2 / (R1 + R2), R1 at its most with R2 at its least, and the other way", share(10_500.0, 4653.0), share(9500.0, 4747.0), out, "V");
        ledger.hold(&circuit, "the same sum with the two as they came", share(r1, r2), out, "V", 0.001);

        // A filter, fed a tone at the corner its marks give.
        let (ohms, farads) = (10_000.0, 10e-9);
        let corner = 1.0 / (TAU * ohms * farads);
        let mut rig = Rig::new(1.0 / corner);
        rig.doc.as_bought = true;
        let (_, fed, ground) = rig.source(generator(WaveShape::Sine, 1.0, 0.0, corner, 0.0));
        others(&mut rig, ground);
        let (series, out) = rig.from(resistor_of(ohms, ResKind::MetalFilm), fed);
        let across = rig.between(capacitor_of(farads, CapKind::CeramicX7r), out, ground);
        let (r, c) = (real(&rig, series), real(&rig, across));
        leans.extend([(r / ohms - 1.0) / 0.01, (c / farads - 1.0) / 0.10]);
        let mut bench = rig.start();
        bench.run(10.0 * ohms * farads + 2.0 / corner);
        let [(size, _)] = sines(&mut bench, corner, 8, |bench| [bench.volts(out)]);
        assert_eq!(bench.unsettled(), 0);
        let circuit = format!("{drawn}: 10 kΩ of metal film (1 %) and 10 nF of X7R ceramic (10 %), at the 1.59 kHz their marks give");
        // How much comes through when R × C is so many times what is marked.
        let through = |times: f64| 1.0 / (1.0 + times * times).sqrt();
        ledger.hold_between(&circuit, "Vout / Vin = 1 / √(1 + (2 π f R C)²), both at their most, and both at their least", through(1.01 * 1.10), through(0.99 * 0.90), size, "×");
        ledger.hold(&circuit, "the same sum with the two as they came", through(r * c / (ohms * farads)), size, "×", 0.005);

        // An amplifier: its gain is the ratio of two resistors of two kinds.
        let hertz = 100.0;
        let mut rig = Rig::new(1.0 / hertz);
        rig.doc.as_bought = true;
        let (_, fed, _) = rig.source(generator(WaveShape::Sine, 0.1, 0.0, hertz, 0.0));
        let amp = amp(&mut rig, OpAmpType::Tl081, 12.0);
        others(&mut rig, amp.ground);
        rig.tie(&[fed, amp.plus]);
        let down = rig.between(resistor_of(1000.0, ResKind::MetalFilm), amp.minus, amp.ground);
        let back = rig.between(resistor_of(9100.0, ResKind::CarbonFilm), amp.out, amp.minus);
        rig.between(resistor(100_000.0), amp.out, amp.ground);
        let (r1, r2) = (real(&rig, down), real(&rig, back));
        leans.extend([(r1 / 1000.0 - 1.0) / 0.01, (r2 / 9100.0 - 1.0) / 0.05]);
        let (gain, _) = gain_of(&rig, hertz, fed, amp.out);
        let circuit = format!("{drawn}: a TL081 with 9.1 kΩ of carbon film (5 %) back and 1 kΩ of metal film (1 %) to ground");
        ledger.hold_between(&circuit, "gain = 1 + R2 / R1, R2 at its least with R1 at its most, and the other way", 1.0 + 8645.0 / 1010.0, 1.0 + 9555.0 / 990.0, gain, "×");
        ledger.hold(&circuit, "the same sum with the two as they came", 1.0 + r2 / r1, gain, "×", 0.005);
    }
    ledger.close();
    // And they are pieces. Not one is what is marked on it, none is outside what its kind
    // allows, and they lean both ways: a draw that left every part exact, or pushed all
    // of them the same way, would pass every line above and show nothing.
    assert_eq!(leans.len(), 36);
    assert!(leans.iter().all(|lean| lean.abs() <= 1.0 + 1e-9), "a piece is outside its tolerance: {leans:?}");
    assert!(leans.iter().all(|lean| lean.abs() > 1e-6), "a piece is exactly what is marked on it: {leans:?}");
    let (above, below) = (leans.iter().filter(|lean| **lean > 0.25).count(), leans.iter().filter(|lean| **lean < -0.25).count());
    assert!(above >= 6 && below >= 6, "{above} of the 36 pieces are well above their mark and {below} well below: {leans:?}");
}

/// A rig in a room this warm, °C, where parts drift as they warm.
fn warm_rig(shortest: f64, room: f64) -> Rig {
    let mut rig = Rig::new(shortest);
    rig.doc.heat = true;
    rig.doc.room = room;
    rig
}

#[test]
fn parts_drift_as_they_warm_by_what_their_sheets_say() {
    let mut ledger = Ledger::new("parts as they warm");

    // A divider of two kinds of resistor.
    let divider = |room: Option<f64>| {
        let mut rig = room.map_or_else(|| Rig::new(1e-3), |room| warm_rig(1e-3, room));
        let (_, plus, ground) = rig.source(battery(9.0, 0.0));
        let (_, middle) = rig.from(resistor_of(10_000.0, ResKind::CarbonFilm), plus);
        rig.between(resistor_of(4700.0, ResKind::MetalFilm), middle, ground);
        rig.settled(5e-3).volts(middle)
    };
    let share = |upper: f64, lower: f64| 9.0 * lower / (upper + lower);
    let circuit = "9 V over 10 kΩ of carbon film (400 millionths less a kelvin) and 4.7 kΩ of metal film (50 more)";
    ledger.hold(&format!("{circuit}, where parts do not drift"), "Vout = V × R2 / (R1 + R2)", share(10_000.0, 4700.0), divider(None), "V", 0.001);
    ledger.hold(&format!("{circuit}, in a room at 25 °C"), "the same: a sheet states a part at 25 °C", share(10_000.0, 4700.0), divider(Some(25.0)), "V", 0.001);
    ledger.hold(
        &format!("{circuit}, in a room at 85 °C"),
        "the same with each 60 K warmer: 9.76 kΩ and 4.714 kΩ",
        share(10_000.0 * (1.0 - 400e-6 * 60.0), 4700.0 * (1.0 + 50e-6 * 60.0)),
        divider(Some(85.0)),
        "V",
        0.001,
    );
    ledger.hold(
        &format!("{circuit}, in a room at -40 °C"),
        "the same with each 65 K colder: 10.26 kΩ and 4.685 kΩ",
        share(10_000.0 * (1.0 + 400e-6 * 65.0), 4700.0 * (1.0 - 50e-6 * 65.0)),
        divider(Some(-40.0)),
        "V",
        0.001,
    );

    // A junction, forward, with about a milliampere through it.
    let drop = |part: &PartKind, room: f64| {
        let mut rig = warm_rig(1e-3, room);
        let (_, plus, ground) = rig.source(battery(9.0, 0.0));
        let (_, anode) = rig.from(resistor_of(8200.0, ResKind::MetalFilm), plus);
        rig.between(part.clone(), anode, ground);
        rig.settled(5e-3).volts(anode)
    };
    for (name, part) in [("a 1N4148", diode("1N4148")), ("a red LED", PartKind::Led { color: LedColor::Red })] {
        let stated = drop(&part, 25.0);
        ledger.hold(
            &format!("{name} behind 8.2 kΩ on 9 V, in a room at 85 °C"),
            "it drops 2 mV less for every kelvin: 120 mV less than at 25 °C",
            stated - 0.120,
            drop(&part, 85.0),
            "V",
            0.005,
        );
        ledger.hold(
            &format!("{name} behind 8.2 kΩ on 9 V, in a room at -40 °C"),
            "and 2 mV more for every kelvin it is colder: 130 mV more than at 25 °C",
            stated + 0.130,
            drop(&part, -40.0),
            "V",
            0.005,
        );
    }

    // A zener behind a resistor that lets 5 mA through it: by what its sheet allows a
    // diode of its voltage, the middle of it.
    for (volts, room, by_hand, sum) in [
        (3.3, 85.0, 3.3 * (1.0 - 0.00065 * 60.0), "Vz × (1 - 0.065 % × 60 K): under 5 V a zener holds less as it warms"),
        (5.1, 85.0, 5.1, "Vz: at 5.1 V it stays where it is"),
        (12.0, 85.0, 12.0 * (1.0 + 0.0007 * 60.0), "Vz × (1 + 0.07 % × 60 K): over 6 V it holds more as it warms"),
        (12.0, -40.0, 12.0 * (1.0 - 0.0007 * 65.0), "Vz × (1 - 0.07 % × 65 K): and less in the cold"),
    ] {
        let mut rig = warm_rig(1e-3, room);
        let (_, plus, ground) = rig.source(battery(volts + 7.0, 0.0));
        let (_, top) = rig.from(resistor_of(1400.0, ResKind::MetalFilm), plus);
        let (_, zener) = rig.put(PartKind::Zener { volts });
        rig.tie(&[top, zener[1]]);
        rig.tie(&[ground, zener[0]]);
        let across = rig.settled(5e-3).volts(top);
        ledger.hold(&format!("a {volts} V zener behind 1.4 kΩ on {} V, in a room at {room} °C", volts + 7.0), sum, by_hand, across, "V", 0.005);
    }

    // A transistor with a base current that is all but fixed: what it gains, and what
    // lies between its base and its emitter.
    let stage = |room: f64| {
        let mut rig = warm_rig(1e-3, room);
        let (_, plus, ground) = rig.source(battery(12.0, 0.0));
        let (feeds, base) = rig.from(resistor_of(1_000_000.0, ResKind::MetalFilm), plus);
        let (load, collector) = rig.from(resistor_of(1000.0, ResKind::MetalFilm), plus);
        let (_, pins) = rig.put(PartKind::Npn { part: "2N3904".to_owned() });
        rig.tie(&[collector, pins[0]]);
        rig.tie(&[base, pins[1]]);
        rig.tie(&[ground, pins[2]]);
        let bench = rig.settled(5e-3);
        assert!(bench.volts(collector) > 1.0, "the transistor is not in its active region: {} V at its collector", bench.volts(collector));
        (bench.amps(feeds, 0), bench.amps(load, 0), bench.volts(base))
    };
    let (base_stated, collector_stated, between_stated) = stage(25.0);
    for (room, kelvin) in [(85.0, 60.0), (-40.0, -65.0)] {
        let (base, collector, between) = stage(room);
        let circuit = format!("a 2N3904 on 12 V with 1 MΩ to its base and 1 kΩ above it, in a room at {room} °C");
        ledger.hold(
            &circuit,
            "its gain IC / IB is half a hundredth more for every kelvin than at 25 °C",
            collector_stated / base_stated * (1.0 + 0.005 * kelvin),
            collector / base,
            "×",
            0.005,
        );
        ledger.hold(
            &circuit,
            "VBE = what it is at 25 °C, less 2 mV for every kelvin, and VT ln(IC / IC at 25 °C) for the current that is another",
            between_stated - 0.002 * kelvin + kislap_sim::VT * f64::ln(collector / collector_stated),
            between,
            "V",
            0.002,
        );
    }

    // A MOSFET switched on hard: what is left between its drain and its source.
    let sheet = library::mosfet("2N7000", true);
    let on = |room: f64| {
        let mut rig = warm_rig(1e-3, room);
        let (_, plus, ground) = rig.source(battery(5.0, 0.0));
        let (_, drive, _) = rig.source(battery(10.0, 0.0));
        let (load, drain) = rig.from(resistor_of(470.0, ResKind::MetalFilm), plus);
        let (_, pins) = rig.put(PartKind::Nmos { part: "2N7000".to_owned() });
        rig.tie(&[drain, pins[0]]);
        rig.tie(&[drive, pins[1]]);
        rig.tie(&[ground, pins[2]]);
        let bench = rig.settled(5e-3);
        bench.volts(drain) / bench.amps(load, 0)
    };
    let stated = on(25.0);
    for (room, kelvin) in [(85.0, 60.0), (-40.0, -65.0)] {
        let over = 10.0 - sheet.threshold;
        ledger.hold(
            &format!("a 2N7000 with 10 V at its gate and 470 Ω to 5 V, in a room at {room} °C"),
            "RDS(on) = what it is at 25 °C × (T / 298.15 K)² × (VGS - Vth) / (VGS - Vth + 3 mV for every kelvin)",
            stated * ((room + 273.15) / 298.15_f64).powi(2) * over / (over + 0.003 * kelvin),
            on(room),
            "Ω",
            0.005,
        );
    }

    // A filter with a ceramic capacitor of each class, fed a tone at the corner its marks give.
    let (ohms, farads) = (10_000.0, 10e-9);
    let corner = 1.0 / (TAU * ohms * farads);
    let comes_through = |make: CapKind, room: f64| {
        let mut rig = warm_rig(1.0 / corner, room);
        let (_, fed, ground) = rig.source(generator(WaveShape::Sine, 1.0, 0.0, corner, 0.0));
        let (_, out) = rig.from(resistor_of(ohms, ResKind::MetalFilm), fed);
        rig.between(capacitor_of(farads, make), out, ground);
        let mut bench = rig.start();
        bench.run(10.0 * ohms * farads + 2.0 / corner);
        let [(size, _)] = sines(&mut bench, corner, 8, |bench| [bench.volts(out)]);
        assert_eq!(bench.unsettled(), 0);
        size
    };
    // How much comes through when R × C is so many times what is marked.
    let through = |times: f64| 1.0 / (1.0 + times * times).sqrt();
    for (make, holds, sum) in [
        (CapKind::CeramicC0g, 1.0, "a C0G holds what it holds: Vout / Vin = 1 / √(1 + (2 π f R C)²), with R 0.3 % more"),
        (CapKind::CeramicX7r, 1.0 - 0.15 * 0.36, "an X7R at the edge of its class holds 1 - 0.15 × (60 K / 100 K)² of its 10 nF: 9.46 nF"),
        (CapKind::CeramicY5v, f64::exp(-(60.0_f64 / 46.0).powi(2)), "a Y5V holds e^-(60 K / 46 K)² of its 10 nF: 1.82 nF, and the tone comes through nearly whole"),
    ] {
        ledger.hold(
            &format!("10 kΩ of metal film and 10 nF of {}, at the 1.59 kHz their marks give, in a room at 85 °C", make.name()),
            sum,
            through(1.003 * holds),
            comes_through(make, 85.0),
            "×",
            0.005,
        );
    }

    // A winding of copper: 100 mH with 100 Ω of wire at 25 °C.
    for (room, sum) in [(85.0, "I = V / R, R = 100 Ω × (1 + 0.00393 × 65 K) / (1 + 0.00393 × 5 K): copper is counted from 20 °C"), (-40.0, "the same 60 K under 20 °C: 74.95 Ω")] {
        let mut rig = warm_rig(1e-3, room);
        let (_, plus, ground) = rig.source(battery(12.0, 0.0));
        let wound = rig.between(coil(0.1, 100.0), plus, ground);
        let through = rig.settled(20e-3).amps(wound, 0);
        let ohms = 100.0 * (1.0 + 0.00393 * (room - 20.0)) / (1.0 + 0.00393 * 5.0);
        ledger.hold(&format!("a coil of 100 mH with 100 Ω of copper on 12 V, in a room at {room} °C"), sum, 12.0 / ohms, through, "A", 0.002);
    }
    // A regulator whose sheet states how its output moves, with a kilohm on it.
    use crate::units::{REG_IN, REG_OUT, REG_REF, TIMER_CTRL, TIMER_DISCH, TIMER_GND, TIMER_OUT, TIMER_RESET, TIMER_THRES, TIMER_TRIG, TIMER_VCC};
    let regulated = |number: &str, feed: f64, room: f64| {
        let mut rig = warm_rig(1e-3, room);
        let (_, plus, ground) = rig.source(battery(feed, 0.0));
        let (_, pins) = rig.put(PartKind::unit(number));
        rig.tie(&[plus, pins[REG_IN]]);
        rig.tie(&[ground, pins[REG_REF]]);
        rig.between(resistor_of(1000.0, ResKind::MetalFilm), pins[REG_OUT], ground);
        rig.settled(5e-3).volts(pins[REG_OUT])
    };
    let stated = regulated("7805", 9.0, 25.0);
    ledger.hold("a 7805 on 9 V with 1 kΩ on it, in a room at 85 °C", "its sheet has 1.1 mV less for every kelvin: 66 mV less than at 25 °C", 0.066, stated - regulated("7805", 9.0, 85.0), "V", 0.01);
    ledger.hold("a 7805 on 9 V with 1 kΩ on it, in a room at -40 °C", "and 1.1 mV more for every kelvin it is colder: 71.5 mV more", 0.0715, regulated("7805", 9.0, -40.0) - stated, "V", 0.01);
    let stated = regulated("AMS1117-3.3", 5.0, 25.0);
    let bow = |celsius: f64| 1.0 - 0.005 * ((celsius - 42.5) / 82.5_f64).powi(2);
    ledger.hold(
        "an AMS1117-3.3 on 5 V with 1 kΩ on it, in a room at 85 °C",
        "half a percent between the top of a bow at 42.5 °C and its ends at -40 and 125 °C: 3.6 mV less than at 25 °C",
        3.3 * (1.0 - bow(85.0) / bow(25.0)),
        stated - regulated("AMS1117-3.3", 5.0, 85.0),
        "V",
        0.02,
    );

    // A 555 that runs by itself: two resistors of metal film, and a capacitor that does not move.
    let runs = |room: f64| {
        let (upper, lower, farads) = (10_000.0, 10_000.0, 100e-9);
        let period = (upper + 2.0 * lower) * farads / 1.44;
        let mut rig = warm_rig(period, room);
        let (_, plus, ground) = rig.source(battery(9.0, 0.0));
        let (_, pins) = rig.put(PartKind::unit("NE555"));
        rig.tie(&[plus, pins[TIMER_VCC], pins[TIMER_RESET]]);
        rig.tie(&[ground, pins[TIMER_GND]]);
        let (_, discharge) = rig.from(resistor_of(upper, ResKind::MetalFilm), plus);
        rig.tie(&[discharge, pins[TIMER_DISCH]]);
        let (_, timing) = rig.from(resistor_of(lower, ResKind::MetalFilm), discharge);
        rig.tie(&[timing, pins[TIMER_THRES], pins[TIMER_TRIG]]);
        rig.between(capacitor(farads), timing, ground);
        rig.between(capacitor(10e-9), pins[TIMER_CTRL], ground);
        rig.between(resistor_of(10_000.0, ResKind::MetalFilm), pins[TIMER_OUT], ground);
        let mut bench = rig.start();
        bench.run(3.0 * period);
        let read = scope(&mut bench, period, 40, |bench| bench.volts(pins[TIMER_OUT]));
        assert_eq!(bench.unsettled(), 0);
        read.frequency.unwrap_or(0.0)
    };
    let stated = runs(25.0);
    let timer = "an NE555 that runs by itself on 9 V, 10 kΩ and 10 kΩ of metal film and 100 nF";
    ledger.hold(
        &format!("{timer}, in a room at 85 °C"),
        "its sheet has 150 millionths slower for every kelvin, and its resistors are 50 millionths more: f / (1.009 × 1.003)",
        stated / (1.009 * 1.003),
        runs(85.0),
        "Hz",
        0.001,
    );
    ledger.hold(
        &format!("{timer}, in a room at -35 °C"),
        "and as much faster 60 K colder: f / (0.991 × 0.997)",
        stated / (0.991 * 0.997),
        runs(-35.0),
        "Hz",
        0.001,
    );

    // An amplifier that makes a hundred and one of what stands between its inputs.
    let rests = |room: f64| {
        let mut rig = warm_rig(1e-3, room);
        let part = amp(&mut rig, OpAmpType::Lm358, 9.0);
        rig.tie(&[part.plus, part.ground]);
        let (_, minus) = rig.from(resistor_of(1000.0, ResKind::MetalFilm), part.ground);
        rig.tie(&[minus, part.minus]);
        rig.between(resistor_of(100_000.0, ResKind::MetalFilm), part.minus, part.out);
        rig.settled(20e-3).volts(part.out)
    };
    let stated = rests(25.0);
    ledger.hold(
        "an LM358 on 9 V either side with its inputs on the ground, 1 kΩ and 100 kΩ round it, in a room at 85 °C",
        "its sheet has 7 µV more between its inputs for every kelvin, and it makes 101 of that: 42.4 mV more than at 25 °C",
        101.0 * 7e-6 * 60.0,
        rests(85.0) - stated,
        "V",
        0.01,
    );
    ledger.close();
}

/// A PIC has no part inside it that makes a two-wire bus in this model: its program makes the
/// bus pin by pin, as many a program for it does, and the sensor on those pins takes it for
/// the bus it is.
#[test]
fn a_pic_asks_a_sensor_who_it_is_over_a_bus_it_makes_pin_by_pin() {
    use crate::doc::PicModel;
    use crate::units::{MOTION_GND, MOTION_SCL, MOTION_SDA, MOTION_VCC};
    let mut ledger = Ledger::new("a bus by hand on a PIC");
    // What port B shows after the program has run: with the sensor on its two wires, and
    // with nothing on them.
    let shows = |sensor_there: bool| {
        // The shortest thing it does is the 5 µs between two edges of its bus.
        let mut rig = Rig::new(100e-6);
        let (_, plus, ground) = rig.source(battery(5.0, 0.0));
        let program = crate::firmware::pic_program("TwoWire").expect("the program").hex.to_owned();
        let (_, legs) = rig.put(PartKind::Pic {
            model: PicModel::P16F877A,
            flash: Some(program),
            away: false,
        });
        // Its legs as they are numbered: 1 is the reset, 11 and 32 the supply, 12 and 31 the
        // ground, 13 and 14 the crystal, 18 is RC3 and 23 is RC4, 33 to 40 are port B.
        let leg = |number: usize| legs[number - 1];
        rig.tie(&[plus, leg(11), leg(32)]);
        rig.tie(&[ground, leg(12), leg(31)]);
        rig.between(resistor(10_000.0), plus, leg(1));
        rig.between(PartKind::Crystal { hertz: 20e6 }, leg(13), leg(14));
        rig.between(resistor(4700.0), plus, leg(18));
        rig.between(resistor(4700.0), plus, leg(23));
        // A pin with nothing on it is not in the circuit at all: each pin of port B has
        // 10 kΩ down to ground, and is read across it.
        for bit in 0..8 {
            rig.between(resistor(10_000.0), leg(33 + bit), ground);
        }
        if sensor_there {
            let (_, pins) = rig.put(PartKind::unit("GY-521"));
            rig.tie(&[plus, pins[MOTION_VCC]]);
            rig.tie(&[ground, pins[MOTION_GND], pins[6]]);
            rig.tie(&[leg(18), pins[MOTION_SCL]]);
            rig.tie(&[leg(23), pins[MOTION_SDA]]);
        }
        let mut bench = rig.start();
        bench.run(0.05);
        assert_eq!(bench.unsettled(), 0);
        (0..8).fold(0u32, |value, bit| value | u32::from(bench.volts(leg(33 + bit)) > 2.5) << bit)
    };
    let circuit = "a PIC16F877A with 20 MHz, its program TwoWire, RC3 and RC4 each with 4.7 kΩ up to 5 V, port B read across 10 kΩ a pin";
    ledger.hold(
        &format!("{circuit}, and a GY-521 on those two"),
        "register 0x75 of an MPU-6050 says who it is: 0x68, which is 104",
        104.0,
        f64::from(shows(true)),
        "",
        0.0,
    );
    ledger.hold(
        &format!("{circuit}, and nothing on those two"),
        "nobody holds the data wire low: eight ones, which is 255",
        255.0,
        f64::from(shows(false)),
        "",
        0.0,
    );
    ledger.close();
}

/// Nor has it a part inside it that makes a four-wire bus: its program moves the select
/// wire, the clock and the data out one at a time and reads the data back, and the radio
/// on those wires takes them for the bus they are.
#[test]
fn a_pic_sets_the_channel_of_a_radio_and_asks_it_back_over_a_bus_it_makes_pin_by_pin() {
    use crate::doc::PicModel;
    use crate::units::{RADIO_GND, RADIO_MEGAHERTZ, RADIO_MISO, RADIO_MOSI, RADIO_SCK, RADIO_SELECT, RADIO_VCC, RADIO_WIRE};
    let mut ledger = Ledger::new("a four-wire bus by hand on a PIC");
    // What port D shows after the program has run, and the channel the radio is then on
    // by its own word, MHz: with the radio on the wires, and with nothing on them.
    let shows = |radio_there: bool| {
        // The shortest thing it does is the 5 µs between two edges of its bus.
        let mut rig = Rig::new(100e-6);
        let (_, plus, ground) = rig.source(battery(5.0, 0.0));
        // The radio is for 3.3 V: a supply of its own, with its minus on the same ground.
        let (_, cell) = rig.put(battery(3.3, 0.0));
        rig.tie(&[ground, cell[1]]);
        let three = cell[0];
        let program = crate::firmware::pic_program("FourWire").expect("the program").hex.to_owned();
        let (_, legs) = rig.put(PartKind::Pic {
            model: PicModel::P16F877A,
            flash: Some(program),
            away: false,
        });
        // Its legs as they are numbered: 17 is RC2, 18 is RC3, 24 is RC5 and 33 is RB0;
        // port D is on 19 to 22 and 27 to 30.
        let leg = |number: usize| legs[number - 1];
        rig.tie(&[plus, leg(11), leg(32)]);
        rig.tie(&[ground, leg(12), leg(31)]);
        rig.between(resistor(10_000.0), plus, leg(1));
        rig.between(PartKind::Crystal { hertz: 20e6 }, leg(13), leg(14));
        // The wire back has 10 kΩ up to the 3.3 V: with nobody on it, it is high.
        rig.between(resistor(10_000.0), three, leg(33));
        let port_d = [19, 20, 21, 22, 27, 28, 29, 30];
        for number in port_d {
            rig.between(resistor(10_000.0), leg(number), ground);
        }
        let radio = radio_there.then(|| {
            let (id, pins) = rig.put(PartKind::unit("nRF24L01+"));
            rig.tie(&[three, pins[RADIO_VCC]]);
            // The wire that sets it sending or listening stays low: it only holds registers.
            rig.tie(&[ground, pins[RADIO_GND], pins[RADIO_WIRE]]);
            rig.tie(&[leg(17), pins[RADIO_SELECT]]);
            rig.tie(&[leg(18), pins[RADIO_SCK]]);
            rig.tie(&[leg(24), pins[RADIO_MOSI]]);
            rig.tie(&[leg(33), pins[RADIO_MISO]]);
            id
        });
        let mut bench = rig.start();
        bench.run(0.13);
        assert_eq!(bench.unsettled(), 0);
        let shown = port_d.iter().enumerate().fold(0u32, |value, (bit, number)| value | u32::from(bench.volts(leg(*number)) > 2.5) << bit);
        (shown, radio.map(|id| f64::from(bench.shown(id)[RADIO_MEGAHERTZ])))
    };
    let circuit = "a PIC16F877A with 20 MHz, its program FourWire, RB0 with 10 kΩ up to 3.3 V, port D read across 10 kΩ a pin";
    let (answer, megahertz) = shows(true);
    ledger.hold(
        &format!("{circuit}, and an nRF24L01+ on RC2, RC3, RC5 and RB0"),
        "it writes 76 into the register of the channel and reads that register: 76",
        76.0,
        f64::from(answer),
        "",
        0.0,
    );
    ledger.hold(
        "the channel that radio is then on, by its own word",
        "channel 76 of an nRF24L01+ is 2400 MHz + 76 MHz",
        2476.0,
        megahertz.expect("the radio is there"),
        "MHz",
        0.0,
    );
    ledger.hold(
        &format!("{circuit}, and nothing on those wires"),
        "the wire back stays up: eight ones, which is 255",
        255.0,
        f64::from(shows(false).0),
        "",
        0.0,
    );
    ledger.close();
}
