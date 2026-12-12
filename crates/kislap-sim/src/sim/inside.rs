//! Tests that stand inside the solver, where its private parts can be reached.
//!
//! The tests of this crate look at a circuit from outside: what it reads, what it turns
//! into heat. A change to a line that only says how the solver gets to its answer, or to
//! one that says whether its own alarm rings, leaves all of that as it was. The audit of
//! 0.1.17 made such changes one at a time ([`crate::audit`]) and these tests are for the
//! ones that no test from outside could notice.
//!
//! Three kinds of thing are held here. The slopes: every part that bends writes a current
//! and its slopes into the equations, and a slope that is wrong still ends at the right
//! answer, only later or never; each is held against the difference of the current it
//! was written with. The alarms: the books of a circuit are fed a figure that was cooked,
//! and have to ring. And the small rules a solving goes by, each as its own sentence.

use super::*;
use crate::device::{BjtModel, DiodeModel, MosModel, OpAmpModel, OptoModel, RegModel, Waveform};
use crate::{Circuit, GND};

fn close(actual: f64, expected: f64, relative: f64, what: &str) {
    let scale = expected.abs().max(1e-12);
    assert!((actual - expected).abs() <= relative * scale, "{what}: {actual} is not {expected}");
}

fn dc(volts: f64) -> DeviceKind {
    DeviceKind::VoltageSource {
        wave: Waveform::Dc(volts),
        series_ohms: 0.0,
    }
}

/// What the solver keeps for a part whose legs stand at the unknowns 1, 2, 3 and so on,
/// with `extra` for the one more that an amplifier has inside.
fn legs(pins: usize, extra: usize) -> DevRt {
    let mut n = [0usize; MAX_PINS];
    for (pin, at) in n.iter_mut().enumerate().take(pins) {
        *at = pin + 1;
    }
    DevRt {
        n,
        extra,
        st: [StateElem::default(); 2],
        vlim: [0.0; 2],
        memo: [0.0; 2],
        reach: [f64::NEG_INFINITY, f64::INFINITY],
        seeks: false,
        pin_i: [0.0; MAX_PINS],
        heat: 0.0,
        charge: [0.0; MAX_PINS],
        heat_energy: 0.0,
    }
}

/// What a part writes into the equations at the voltages `x`, as the first try of a
/// solving that sets out from there: the slopes, what flows at each unknown by them
/// (the matrix times `x`, less the right-hand side), and how large the terms of that
/// sum are, which is what its rounding goes by.
fn written(kind: &DeviceKind, x: &[f64]) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let n = x.len();
    let mut rt = legs(kind.pin_count(), n - 1);
    rt.vlim = limit_reference(kind, &rt, x);
    let mut matrix = vec![0.0; n * n];
    let mut rhs = vec![0.0; n];
    let held_back = stamp_nonlinear(kind, &mut rt, x, &mut matrix, &mut rhs, n);
    assert!(!held_back, "a try that sets out from where it stands was held back");
    let mut flows = vec![0.0; n];
    let mut sizes = vec![0.0; n];
    for row in 0..n {
        let mut sum = -rhs[row];
        let mut size = rhs[row].abs();
        for column in 0..n {
            let term = matrix[row * n + column] * x[column];
            sum += term;
            size = size.max(term.abs());
        }
        flows[row] = sum;
        sizes[row] = size;
    }
    (matrix, flows, sizes)
}

/// The unknowns of a case: the ground, the legs of the part, and one more.
fn unknowns(kind: &DeviceKind, volts: &[f64]) -> Vec<f64> {
    let mut x = vec![0.0];
    x.extend_from_slice(volts);
    while x.len() < kind.pin_count() + 2 {
        x.push(0.0);
    }
    x
}

/// Of the slopes in `matrix`, the one furthest from the difference of what it is the
/// slope of, as a share of what it may be out by: that share, its row and column, the
/// slope as written, and as measured.
fn worst_slope(kind: &DeviceKind, x: &[f64], matrix: &[f64]) -> (f64, usize, usize, f64, f64) {
    let n = x.len();
    let (_, _, sizes) = written(kind, x);
    let step = 1e-6;
    let mut worst = (0.0f64, 0usize, 0usize, 0.0f64, 0.0f64);
    for column in 1..n {
        let (mut up, mut down) = (x.to_vec(), x.to_vec());
        up[column] += step;
        down[column] -= step;
        let (_, above, _) = written(kind, &up);
        let (_, below, _) = written(kind, &down);
        for row in 1..n {
            let measured = (above[row] - below[row]) / (2.0 * step);
            let said = matrix[row * n + column];
            // A hundred-thousandth of the slope, and what the rounding of the sum leaves
            // of a difference taken over two microvolts.
            let allowed = 1e-5 * said.abs().max(measured.abs()) + 1e-8 * sizes[row] + 1e-12;
            let share = (said - measured).abs() / allowed;
            if share > worst.0 {
                worst = (share, row, column, said, measured);
            }
        }
    }
    worst
}

fn slope_cases() -> Vec<(&'static str, DeviceKind, Vec<f64>)> {
    let npn = DeviceKind::Bjt(BjtModel::npn_small_signal());
    let pnp = DeviceKind::Bjt(BjtModel::pnp_small_signal());
    let n_channel = DeviceKind::Mosfet(MosModel::n_small_signal());
    let p_channel = DeviceKind::Mosfet(MosModel::p_small_signal());
    let opto = DeviceKind::Opto(OptoModel {
        led: DiodeModel::led(1.2),
        transfer: 0.5,
    });
    let five_volts = DeviceKind::Regulator(RegModel::fixed(5.0));
    let with_enable = DeviceKind::Regulator(RegModel {
        enable: 1.2,
        ..RegModel::fixed(3.3)
    });
    let negative = DeviceKind::Regulator(RegModel {
        negative: true,
        ..RegModel::fixed(5.0)
    });
    let lm741 = DeviceKind::OpAmp(OpAmpModel::lm741());
    let lm358 = DeviceKind::OpAmp(OpAmpModel::lm358());
    vec![
        // Anode, cathode.
        ("a diode that conducts", DeviceKind::Diode(DiodeModel::signal()), vec![0.65, 0.0]),
        ("a diode at its knee", DeviceKind::Diode(DiodeModel::signal()), vec![0.3, 0.0]),
        ("a diode the wrong way round", DeviceKind::Diode(DiodeModel::signal()), vec![0.0, 4.0]),
        ("a rectifier under load", DeviceKind::Diode(DiodeModel::rectifier()), vec![0.8, 0.0]),
        ("a zener that holds", DeviceKind::Diode(DiodeModel::zener(5.1)), vec![0.0, 5.15]),
        ("a red LED", DeviceKind::Diode(DiodeModel::led(1.9)), vec![1.85, 0.0]),
        // Collector, base, emitter.
        ("an NPN that amplifies", npn, vec![5.0, 0.66, 0.0]),
        ("an NPN that is saturated", npn, vec![0.12, 0.72, 0.0]),
        ("an NPN that is shut", npn, vec![5.0, 0.1, 0.0]),
        ("an NPN the wrong way round", npn, vec![0.0, 0.66, 5.0]),
        ("a PNP that amplifies", pnp, vec![0.0, 4.34, 5.0]),
        ("a PNP that is saturated", pnp, vec![4.9, 4.28, 5.0]),
        // Drain, gate, source.
        ("an N-channel MOSFET that is shut", n_channel, vec![5.0, 0.5, 0.0]),
        ("an N-channel MOSFET in saturation", n_channel, vec![5.0, 2.5, 0.0]),
        ("an N-channel MOSFET as a switch", n_channel, vec![0.2, 4.0, 0.0]),
        ("an N-channel MOSFET the wrong way round", n_channel, vec![-0.3, 3.0, 0.0]),
        ("a P-channel MOSFET that conducts", p_channel, vec![0.5, 0.0, 5.0]),
        // Anode, cathode, collector, emitter.
        ("an optocoupler that is lit, above its knee", opto, vec![1.15, 0.0, 3.0, 0.0]),
        ("an optocoupler that is lit, on its knee", opto, vec![1.15, 0.0, 0.1, 0.0]),
        ("an optocoupler in the dark", opto, vec![0.2, 0.0, 3.0, 0.0]),
        // IN, OUT, REF, EN.
        ("a regulator that regulates", five_volts, vec![9.0, 4.995, 0.0, 9.0]),
        ("a regulator in dropout", five_volts, vec![6.0, 3.99, 0.0, 6.0]),
        ("a regulator at its limit", five_volts, vec![9.0, 3.0, 0.0, 9.0]),
        ("a regulator that is shut", five_volts, vec![9.0, 5.5, 0.0, 9.0]),
        ("a regulator on a reference that is lifted", five_volts, vec![11.0, 6.995, 2.0, 11.0]),
        ("a regulator whose enable leg is half way", with_enable, vec![5.0, 3.29, 0.0, 1.21]),
        ("a negative regulator", negative, vec![-9.0, -4.995, 0.0, -9.0]),
        // IN+, IN-, OUT, V+, V-, and the node inside.
        ("an amplifier that pushes", lm741, vec![0.001, 0.0, 2.0, 12.0, -12.0, 2.5]),
        ("an amplifier that pulls", lm741, vec![0.0, 0.0005, 1.0, 12.0, -12.0, 0.4]),
        ("an amplifier above its swing", lm741, vec![1.0, 0.0, 10.0, 12.0, -12.0, 10.8]),
        ("an amplifier below its swing", lm741, vec![0.0, 1.0, -10.0, 12.0, -12.0, -10.9]),
        ("an amplifier on too little supply", lm741, vec![0.3, 0.2, 0.5, 1.0, 0.0, 0.6]),
        ("an amplifier on half a volt", lm358, vec![0.2, 0.2, 0.2, 0.5, 0.0, 0.3]),
    ]
}

/// Newton's method solves a circuit with parts that bend by writing, for each of them, the
/// current it carries where the last try stood and how that current changes with every
/// voltage it hangs on. If a slope is wrong the answer is still the answer, where one is
/// reached: it takes more tries, or goes round for ever. No reading shows that. So every
/// slope a part writes is held against what it is the slope of: the current the same
/// lines write, a microvolt to either side.
#[test]
fn every_slope_a_part_writes_is_the_slope_of_what_it_writes() {
    for (name, kind, volts) in slope_cases() {
        let x = unknowns(&kind, &volts);
        let (matrix, _, _) = written(&kind, &x);
        let (share, row, column, said, measured) = worst_slope(&kind, &x, &matrix);
        assert!(
            share <= 1.0,
            "{name}: at row {row}, column {column} the slope is written as {said} S, and what flows there changes by {measured} S"
        );
    }
}

/// And the check above is checked: handed a slope that is a hundredth out, it says so.
#[test]
fn a_slope_that_is_a_hundredth_out_is_found() {
    let named = ["a diode that conducts", "an NPN that amplifies", "an N-channel MOSFET in saturation", "an optocoupler that is lit, on its knee", "a regulator that regulates", "an amplifier that pushes", "an amplifier on half a volt"];
    let mut looked_at = 0;
    for (name, kind, volts) in slope_cases() {
        if !named.contains(&name) {
            continue;
        }
        looked_at += 1;
        let x = unknowns(&kind, &volts);
        let n = x.len();
        let (mut matrix, _, _) = written(&kind, &x);
        // The largest slope the part wrote.
        let largest = (0..n * n).max_by(|&a, &b| matrix[a].abs().total_cmp(&matrix[b].abs())).unwrap();
        matrix[largest] *= 1.01;
        let (share, row, column, _, _) = worst_slope(&kind, &x, &matrix);
        assert!(share > 1.0, "{name}: a slope a hundredth out went by");
        assert_eq!((row, column), (largest / n, largest % n), "{name}: the wrong slope was named");
    }
    assert_eq!(looked_at, named.len());
}

/// One more line in the books, of the circuit as it stands.
fn entered(sim: &mut Simulator, forced: bool) -> Ledger {
    let mut books = sim.books.take().unwrap();
    books.enter(&sim.kinds, &sim.rt, &sim.x, 1e-4, sim.time, forced);
    sim.books = Some(books);
    sim.ledger().unwrap()
}

/// The books of a circuit are an alarm, and an alarm that never rang proves nothing by
/// its silence. Here it is rung: a resistor is made to say that it gives off half the
/// heat it does, then that a milliampere more goes in at one leg than comes out at the
/// other, and the books have to name the device and the amount each time.
#[test]
fn the_books_ring_when_a_figure_is_cooked() {
    // Ten volts across a thousand ohms: ten milliamperes, a tenth of a watt.
    let mut circuit = Circuit::new();
    let top = circuit.node();
    circuit.add(dc(10.0), &[top, GND]);
    let load = circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[top, GND]);
    let mut sim = Simulator::new(&circuit, SimOptions::default()).unwrap();
    sim.keep_books();
    for _ in 0..5 {
        sim.step().unwrap();
    }
    let honest = sim.ledger().unwrap();
    assert_eq!((honest.steps, honest.unsettled), (5, 0));
    assert!(honest.node_share < 1e-9 && honest.power_share < 1e-9 && honest.device_amps < 1e-12, "{honest:?}");

    // Half the heat. What goes in is 0.1 W, what it says it gives off 0.05 W: the 0.05 W
    // between them is a third of the two together.
    let heat = sim.rt[load].heat;
    close(heat, 0.1, 1e-9, "the heat of the resistor");
    sim.rt[load].heat = 0.5 * heat;
    let cooked = entered(&mut sim, false);
    close(cooked.power_share, 1.0 / 3.0, 1e-6, "the share of the power that is not accounted for");
    assert_eq!(cooked.power_device, load);
    close(cooked.power_watts[0], 0.1, 1e-9, "the power into its legs");
    close(cooked.power_watts[1], 0.05, 1e-9, "the heat it owns up to");
    assert_eq!(cooked.power_watts[2], 0.0);
    sim.rt[load].heat = heat;

    // A milliampere that goes in and does not come out. Through the node flow the 10 mA
    // of the source and the 11 mA the resistor now says: the one that stays is that much
    // of the 21, less the tenth of a microampere that is never held against a node.
    sim.rt[load].pin_i[0] += 1e-3;
    let cooked = entered(&mut sim, false);
    close(cooked.device_amps, 1e-3, 1e-9, "what stays in the resistor");
    assert_eq!(cooked.device, load);
    close(cooked.node_amps, 1e-3, 1e-6, "what stays at the node");
    close(cooked.node_share, (1e-3 - NODE_FLOOR) / (0.021 + BOOKS_FLOOR), 1e-6, "its share of what flows through");
    assert_eq!(cooked.node, top);
    assert!(cooked.node_legs.iter().any(|&(device, leg, amps)| device == load && leg == 0 && (amps - 0.011).abs() < 1e-9), "{:?}", cooked.node_legs);

    // A step the solver could not settle is counted, and held to no law: not even to
    // an ampere that goes nowhere.
    sim.keep_books();
    sim.rt[load].pin_i[0] += 1.0;
    let forced = entered(&mut sim, true);
    assert_eq!((forced.steps, forced.unsettled), (1, 1));
    assert_eq!((forced.node_share, forced.device_amps, forced.power_share), (0.0, 0.0, 0.0));
    // The same step, settled, is held to all of them.
    let settled = entered(&mut sim, false);
    assert_eq!((settled.steps, settled.unsettled), (2, 1));
    assert!(settled.device_amps > 0.9 && settled.node_share > 0.9, "{settled:?}");
}

/// What a part holds is half its capacitance times the square of the voltage on it, or
/// half its inductance times the square of its current, for each thing in it that
/// stores; and it grows as fast as that voltage times the current into it.
#[test]
fn what_a_part_holds_is_the_sum_of_what_each_thing_in_it_stores() {
    let mut rt = legs(3, 4);
    (rt.st[0].x, rt.st[0].dx) = (3.0, 5.0);
    (rt.st[1].x, rt.st[1].dx) = (-2.0, 7.0);
    let mos = MosModel::n_small_signal();
    let bjt = BjtModel::npn_small_signal();
    let cases = [
        (DeviceKind::Capacitor { farads: 2e-6 }, 0.5 * 2e-6 * 9.0, 2e-6 * 15.0),
        (
            DeviceKind::Inductor {
                henries: 4e-3,
                series_ohms: 1.0,
            },
            0.5 * 4e-3 * 9.0,
            4e-3 * 15.0,
        ),
        (DeviceKind::Mosfet(mos), 0.5 * mos.cgs * 9.0 + 0.5 * mos.cgd * 4.0, mos.cgs * 15.0 - mos.cgd * 14.0),
        (DeviceKind::Bjt(bjt), 0.5 * bjt.cbe * 9.0 + 0.5 * bjt.cbc * 4.0, bjt.cbe * 15.0 - bjt.cbc * 14.0),
    ];
    for (kind, joules, watts) in cases {
        close(held(&kind, &rt), joules, 1e-12, "what it holds");
        close(held_rate(&kind, &rt), watts, 1e-12, "how fast that grows");
    }
    let resistor = DeviceKind::Resistor { ohms: 100.0 };
    assert_eq!((held(&resistor, &rt), held_rate(&resistor, &rt)), (0.0, 0.0));
}

/// A try is held back against where the try before it stood, and the first try of a
/// solving against where the solving sets out. For a transistor that is what stands
/// across its two junctions, turned round for a PNP; for a MOSFET what opens it and what
/// stands across it; for the transistor of an optocoupler what stands across that; for a
/// regulator how far its output is short of what it aims for.
#[test]
fn a_try_is_held_against_what_stands_across_the_part() {
    // Collector (or drain) at 5 V, base (or gate) at 0.7 V, emitter (or source) at 0.1 V.
    let x = [0.0, 5.0, 0.7, 0.1, 9.0];
    let rt = legs(4, 5);
    let npn = DeviceKind::Bjt(BjtModel::npn_small_signal());
    let pnp = DeviceKind::Bjt(BjtModel::pnp_small_signal());
    assert_eq!(limit_reference(&npn, &rt, &x), [0.7 - 0.1, 0.7 - 5.0]);
    assert_eq!(limit_reference(&pnp, &rt, &x), [-(0.7 - 0.1), -(0.7 - 5.0)]);
    let n_channel = DeviceKind::Mosfet(MosModel::n_small_signal());
    let p_channel = DeviceKind::Mosfet(MosModel::p_small_signal());
    assert_eq!(limit_reference(&n_channel, &rt, &x), [0.7 - 0.1, 5.0 - 0.1]);
    assert_eq!(limit_reference(&p_channel, &rt, &x), [-(0.7 - 0.1), -(5.0 - 0.1)]);
    // Anode, cathode, collector, emitter: 0.1 V to 9 V across its transistor.
    let opto = DeviceKind::Opto(OptoModel {
        led: DiodeModel::led(1.2),
        transfer: 0.5,
    });
    assert_eq!(limit_reference(&opto, &rt, &x), [0.1 - 9.0, 0.0]);
    // IN at 7.5 V, OUT at 4 V, REF at 1 V: with 6.5 V between IN and REF a regulator for
    // 5 V that needs 2 V of headroom can hold 4.5 V, and its output stands at 3 V.
    let x = [0.0, 7.5, 4.0, 1.0, 7.5];
    let model = RegModel::fixed(5.0);
    let short = model.aim(6.5).0 - 3.0;
    close(short, 1.5, 1e-2, "how far it is short");
    assert_eq!(limit_reference(&DeviceKind::Regulator(model), &rt, &x), [short, 0.0]);
    // The same, turned round, for a negative one.
    let x = [0.0, -7.5, -4.0, -1.0, -7.5];
    let negative = RegModel { negative: true, ..model };
    assert_eq!(limit_reference(&DeviceKind::Regulator(negative), &rt, &x), [short, 0.0]);
    // A part that does not bend is held against nothing.
    assert_eq!(limit_reference(&DeviceKind::Resistor { ohms: 1.0 }, &rt, &x), [0.0, 0.0]);
}

/// The rule a regulator's input goes by ([`between_tries`]), try by try.
#[test]
fn a_try_that_leaps_past_the_answer_is_set_down_half_way() {
    let mut rt = legs(4, 5);
    // The first try of a solving is taken as it is.
    assert_eq!(between_tries(&mut rt, 12.0), 12.0);
    assert!(!rt.seeks);
    // It leaps down to nothing: where it set out from is the upper end of where the
    // answer lies, and nothing, which lies below that, is taken.
    assert_eq!(between_tries(&mut rt, 0.0), 0.0);
    assert_eq!(rt.reach, [f64::NEG_INFINITY, 12.0]);
    assert!(!rt.seeks);
    // And back up, past the upper end: nothing is the lower end, and the try is set down
    // half way between the two.
    assert_eq!(between_tries(&mut rt, 12.5), 6.0);
    assert_eq!(rt.reach, [0.0, 12.0]);
    assert!(rt.seeks);
    // A try that lands between the ends is taken as it is, and moves an end.
    assert_eq!(between_tries(&mut rt, 7.0), 7.0);
    assert_eq!(rt.reach, [6.0, 12.0]);
    assert!(!rt.seeks);
    // A small move is no leap, and moves no end.
    assert_eq!(between_tries(&mut rt, 7.1), 7.1);
    assert_eq!(rt.reach, [6.0, 12.0]);
}

/// A regulator that is tried a little above what it aims for, from the corner where it
/// just begins to pass, is stopped at the corner: from there the next try is right if it
/// regulates after all. One that falls well below the corner is taken at its word.
#[test]
fn a_regulator_that_falls_a_little_from_its_corner_is_stopped_there() {
    let model = RegModel::fixed(5.0);
    let kind = DeviceKind::Regulator(model);
    let corner = 0.01 * model.span();
    let aim = model.aim(9.0).0;
    let tried = |above: f64, stops: f64| {
        // IN and EN at 9 V, REF at nothing, OUT so far above what it aims for.
        let x = [0.0, 9.0, aim + above, 0.0, 9.0, 0.0];
        let n = x.len();
        let mut rt = legs(4, 5);
        rt.vlim = [0.5 * corner, stops];
        let (mut matrix, mut rhs) = (vec![0.0; n * n], vec![0.0; n]);
        let held_back = stamp_nonlinear(&kind, &mut rt, &x, &mut matrix, &mut rhs, n);
        (held_back, rt.vlim, aim - (aim + above))
    };
    // A hundredth of a volt above: stopped at the corner, and that is counted.
    let (held_back, at, _) = tried(0.01, 0.0);
    assert!(held_back);
    assert_eq!(at, [corner, 1.0]);
    // After four such stops it is taken at its word.
    let (held_back, at, short) = tried(0.01, 4.0);
    assert!(!held_back);
    assert_eq!(at, [short, 0.0]);
    // A twentieth of a volt above is well below the corner: at its word at once.
    let (held_back, at, short) = tried(0.05, 0.0);
    assert!(!held_back);
    assert_eq!(at, [short, 0.0]);
}

/// The transistor of an optocoupler is set down on its knee when a try leaps from well
/// above the knee to the wrong way round, or back. A solving that sets out from nothing
/// has not come from the wrong way round: its first leap is taken as it is.
#[test]
fn an_optocoupler_that_sets_out_from_nothing_has_not_leapt() {
    let kind = DeviceKind::Opto(OptoModel {
        led: DiodeModel::led(1.2),
        transfer: 0.5,
    });
    let tried = |before: f64, across: f64| {
        // Anode, cathode, collector, emitter.
        let x = [0.0, 1.1, 0.0, across, 0.0, 0.0];
        let n = x.len();
        let mut rt = legs(4, 5);
        rt.vlim = [before, 0.0];
        let (mut matrix, mut rhs) = (vec![0.0; n * n], vec![0.0; n]);
        let held_back = stamp_nonlinear(&kind, &mut rt, &x, &mut matrix, &mut rhs, n);
        (held_back, rt.vlim[0])
    };
    assert_eq!(tried(0.0, 3.0), (false, 3.0));
    assert_eq!(tried(-0.2, 3.0), (true, crate::device::OPTO_KNEE));
    assert_eq!(tried(3.0, -0.2), (true, crate::device::OPTO_KNEE));
    assert_eq!(tried(3.0, 0.2), (false, 0.2));
}

/// Whether a solving has settled is asked of every part that bends: how far the voltages
/// its current hangs on moved between two tries. A part that said nothing here would be
/// taken as settled whatever it did, which is how a circuit comes to obey every equation
/// but its own. Each leg of each such part, moved by a millivolt, has to show.
#[test]
fn every_part_that_bends_says_how_far_its_voltages_moved() {
    let kinds = [
        (DeviceKind::Diode(DiodeModel::signal()), JUNCTION_VOLTS),
        (DeviceKind::Bjt(BjtModel::npn_small_signal()), JUNCTION_VOLTS),
        (DeviceKind::Mosfet(MosModel::n_small_signal()), CHANNEL_VOLTS),
        (
            DeviceKind::Opto(OptoModel {
                led: DiodeModel::led(1.2),
                transfer: 0.5,
            }),
            JUNCTION_VOLTS,
        ),
        (DeviceKind::Regulator(RegModel::fixed(5.0)), JUNCTION_VOLTS),
    ];
    for (kind, unit) in kinds {
        assert!(kind.is_nonlinear());
        let rt = legs(kind.pin_count(), 5);
        let old = [0.0; 7];
        assert_eq!(junction_move(&kind, &rt, &old, &old), 0.0);
        for pin in 0..kind.pin_count() {
            let mut new = old;
            new[rt.n[pin]] += 1e-3;
            close(junction_move(&kind, &rt, &old, &new), 1e-3 / unit, 1e-12, "a leg that moved by a millivolt");
        }
    }
}

/// Where a solving sets out from ([`Simulator::foresee`]): the curve through the last
/// three moments, carried on; where the step is much longer than the one before, the
/// line through the two that are furthest apart; and where even that would be carried
/// more than twice its own length, where the circuit stands.
#[test]
fn a_solving_sets_out_from_where_the_circuit_was_heading() {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let middle = circuit.node();
    circuit.add(dc(5.0), &[top, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[top, middle]);
    circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[middle, GND]);
    let mut sim = Simulator::new(&circuit, SimOptions::default()).unwrap();
    let n = sim.n;
    // The last step was a microsecond long. Every unknown stood at 1 before it, at 1.5
    // in the middle of it, and stands at 2 now; the first stage of this step found 4.
    let last = 1e-6;
    sim.restart = false;
    sim.after_restart = false;
    sim.time = 1.0;
    sim.step_before = last;
    sim.before = vec![1.0; n];
    sim.mid = vec![1.5; n];
    sim.x = vec![2.0; n];
    sim.xg = vec![4.0; n];
    let set_out = |sim: &mut Simulator, ahead: f64, second_stage: bool| {
        sim.foresee(1.0 + ahead, second_stage);
        assert!(sim.iter[2..].iter().all(|guess| *guess == sim.iter[1]));
        sim.iter[1]
    };

    // A step as long as the last: the parabola through the three moments, worked out
    // here by divided differences, which is another way to the same curve.
    let moments = [-last, -(1.0 - GAMMA) * last, 0.0];
    let first = (1.5 - 1.0) / (moments[1] - moments[0]);
    let second = ((2.0 - 1.5) / (moments[2] - moments[1]) - first) / (moments[2] - moments[0]);
    let parabola = 1.0 + first * (last - moments[0]) + second * (last - moments[0]) * (last - moments[1]);
    close(set_out(&mut sim, last, false), parabola, 1e-6, "the curve carried on");
    assert_eq!(sim.iter[0], 0.0);

    // One and a half times as long: the curve would be carried too far, the line through
    // the first and the last moment is not. 2 + (2 - 1) * 1.5.
    close(set_out(&mut sim, 1.5 * last, false), 3.5, 1e-6, "the line carried on");
    // A thousand times as long: nothing is carried, and it sets out from where it stands.
    assert_eq!(set_out(&mut sim, 1000.0 * last, false), 2.0);

    // The second stage of a step a thousand times as long: the line through now and the
    // first stage, which lies GAMMA of the way along. 4 + (4 - 2) * (1 - GAMMA) / GAMMA.
    close(set_out(&mut sim, 1000.0 * last, true), 4.0 + 2.0 * (1.0 - GAMMA) / GAMMA, 1e-6, "the line through the first stage");
    assert_eq!(sim.iter[0], 0.0);
}

/// The laws of the books are held at the legs of every part. An op-amp has a node of its
/// own inside, where its gain is made, and what goes on there shows at no leg: its output
/// follows that node wherever it stands. A solving that left the node where nothing held
/// it kept every one of those laws, and the books said nothing while the solver crawled
/// (see `CLAMP_VOLTS`). So what flows into that node is summed too. Here that alarm is
/// rung: an amplifier is driven to the end of its swing, where it is held, and its node
/// is then set a third of a millivolt further out than anything holds it.
#[test]
fn the_books_ring_when_the_node_inside_an_amplifier_is_out() {
    let model = OpAmpModel::lm741();
    // A volt at IN+, IN- at ground and nothing fed back: all the input stage can give.
    let amplifier = |supply: f64| {
        let mut circuit = Circuit::new();
        let plus = circuit.node();
        let minus = circuit.node();
        let input = circuit.node();
        let out = circuit.node();
        circuit.add(dc(supply), &[plus, GND]);
        circuit.add(dc(-supply), &[minus, GND]);
        circuit.add(dc(1.0), &[input, GND]);
        let amp = circuit.add(DeviceKind::OpAmp(model), &[input, GND, out, plus, minus]);
        circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[out, GND]);
        let mut sim = Simulator::new(&circuit, SimOptions::default()).unwrap();
        sim.keep_books();
        sim.run_until(2e-3, 100_000).unwrap();
        (sim, amp)
    };

    // On 12 V either way its swing ends at 10.5 V. The node stands a millivolt past
    // that, less what leaks: there the hold takes all that the input stage gives.
    let (mut sim, amp) = amplifier(12.0);
    let honest = sim.ledger().unwrap();
    assert!(honest.steps > 10 && honest.unsettled == 0, "{honest:?}");
    assert_eq!(honest.inner_share, 0.0, "{honest:?}");
    let node = sim.rt[amp].extra;
    let hold = OPAMP_CLAMP.max(model.i_max() / OPAMP_OVER);
    let leaked = sim.x[node] / model.r_gain();
    close(sim.x[node] - 10.5, (model.i_max() - leaked) / hold, 1e-6, "how far past its swing the node is held");

    // A third of a millivolt further out: what holds it takes that much more, and
    // nothing gives it. The solver is allowed two microvolts of the hold and a
    // nanoampere, and what flowed there is counted as a microampere more than it was.
    sim.x[node] += 0.3e-3;
    let cooked = entered(&mut sim, false);
    let missing = hold * 0.3e-3;
    let allowed = 2.0 * hold * CLAMP_VOLTS + 1e-9;
    let flowed = model.i_max() + leaked + (model.i_max() - leaked + missing);
    close(cooked.inner_amps, -missing, 2e-3, "what is missing at the node");
    close(cooked.inner_share, (missing - allowed) / (flowed + BOOKS_FLOOR), 2e-3, "its share of what flowed there");
    assert_eq!(cooked.inner_device, amp);
    close(cooked.inner_time, sim.time, 1e-12, "the moment");

    // A step the solver could not settle is held to no law, and not to this one.
    sim.keep_books();
    let forced = entered(&mut sim, true);
    assert_eq!((forced.unsettled, forced.inner_share), (1, 0.0));
    let settled = entered(&mut sim, false);
    assert!(settled.inner_share > 0.1, "{settled:?}");

    // On a volt either way it has no swing at all, and the node is held where it rests
    // between its rails by what holds it at the end of a swing: a millivolt up, for the
    // 15 microamperes of the input stage.
    let (sim, amp) = amplifier(1.0);
    let starved = sim.ledger().unwrap();
    assert!(starved.steps > 10 && starved.unsettled == 0, "{starved:?}");
    assert_eq!(starved.inner_share, 0.0, "{starved:?}");
    close(sim.x[sim.rt[amp].extra], model.i_max() / hold, 1e-3, "where the node of a starved amplifier stands");
}

/// Whether a solving has settled is asked of the gain node of an op-amp too: how far it
/// stands past the end of its swing in one try and in the next. Inside its swing it says
/// nothing, however far the node moves: what bends there is asked of the nodes. A try
/// that set out inside and came down a third of a millivolt past the corner shows as
/// three hundred times what is allowed, and so does one that moves by as much while the
/// node is held, at either end. A supply that moves, and the node with it, moves nothing
/// against the corner.
#[test]
fn an_op_amp_says_how_far_its_gain_node_went_past_its_swing() {
    let model = OpAmpModel::lm741();
    let kind = DeviceKind::OpAmp(model);
    assert!(kind.is_nonlinear());
    // IN+, IN-, OUT, V+ and V- at the unknowns 1 to 5, the gain node at 6. On 12 V
    // either way the swing ends 1.5 V inside each rail.
    let rt = legs(5, 6);
    let with_node = |node: f64| [0.0, 0.0, 0.0, 0.0, 12.0, -12.0, node];
    assert_eq!(opamp_over(&model, &rt, &with_node(3.0)), 0.0);
    assert_eq!(opamp_over(&model, &rt, &with_node(10.5)), 0.0);
    assert_eq!(opamp_over(&model, &rt, &with_node(-10.5)), 0.0);
    close(opamp_over(&model, &rt, &with_node(10.5003)), 0.3e-3, 1e-9, "past the upper end");
    close(opamp_over(&model, &rt, &with_node(-10.5003)), -0.3e-3, 1e-9, "past the lower end");

    assert_eq!(junction_move(&kind, &rt, &with_node(-5.0), &with_node(8.0)), 0.0);
    let turns = 0.3e-3 / CLAMP_VOLTS;
    close(junction_move(&kind, &rt, &with_node(10.4), &with_node(10.5003)), turns, 1e-9, "from inside to past the corner");
    close(junction_move(&kind, &rt, &with_node(10.5003), &with_node(10.4)), turns, 1e-9, "from past the corner to inside");
    close(junction_move(&kind, &rt, &with_node(10.5001), &with_node(10.5004)), turns, 1e-6, "held at the upper end, and moved");
    close(junction_move(&kind, &rt, &with_node(-10.5001), &with_node(-10.5004)), turns, 1e-6, "held at the lower end, and moved");
    close(junction_move(&kind, &rt, &with_node(-10.5003), &with_node(10.5003)), 2.0 * turns, 1e-6, "from one end to the other");

    // The supply a millivolt higher, and the node with it.
    let mut lifted = with_node(10.5013);
    lifted[4] += 1e-3;
    assert!(junction_move(&kind, &rt, &with_node(10.5003), &lifted) < 1e-6);
    // The lower end goes by the lower rail and what the output keeps from it.
    let low_reach = OpAmpModel { drop_low: 0.02, ..model };
    close(opamp_over(&low_reach, &rt, &with_node(-11.9803)), -0.3e-3, 1e-9, "past the lower end of one that reaches its rail");
    assert_eq!(opamp_over(&low_reach, &rt, &with_node(-11.5)), 0.0);

    // With too little supply for any swing it is how far the node stands from where it
    // rests: half way between the rails for a part that loses as much at either, and a
    // millivolt inside the lower rail for one that reaches it and would rest beyond it.
    let starved = [0.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.4];
    close(opamp_over(&model, &rt, &starved), 0.4, 1e-12, "from where a starved one rests");
    let on_one_volt = [0.0, 0.0, 0.0, 0.0, 0.5, -0.5, 0.4];
    close(opamp_over(&low_reach, &rt, &on_one_volt), 0.4 + 0.499, 1e-12, "from just inside its lower rail");
    // On exactly what it loses at its rails, both ends of its swing and where it rests are
    // one place: a hair more supply or a hair less, and the node is as far from it.
    let just = |supply: f64| [0.0, 0.0, 0.0, 0.0, supply, -supply, 0.3];
    close(opamp_over(&model, &rt, &just(1.5 + 1e-12)), 0.3, 1e-9, "a hair above no swing");
    close(opamp_over(&model, &rt, &just(1.5 - 1e-12)), 0.3, 1e-9, "a hair below no swing");
}

/// What the input stage of an op-amp gives runs out as a tanh does, and a try that took it
/// for a straight line across that bend is not the answer: the node inside the part would
/// be left out by what lies between the line and the bend. Deep inside what it can give,
/// and far out where it gives all it has, it is straight, and says nothing. What counts is
/// the voltage between its two inputs, wherever the two stand: here they stand at five
/// volts and more, and it is the same from either side.
#[test]
fn an_op_amp_says_when_its_input_stage_went_round_its_bend() {
    let model = OpAmpModel::lm358();
    let kind = DeviceKind::OpAmp(model);
    // IN+, IN-, OUT, V+ and V- at the unknowns 1 to 5, the gain node at 6: on 12 V, with
    // the node in the middle of its swing.
    let rt = legs(5, 6);
    let with_inputs = |plus: f64, minus: f64| [0.0, plus, minus, 0.0, 12.0, 0.0, 6.0];
    assert!(junction_move(&kind, &rt, &with_inputs(5.000_001, 5.0), &with_inputs(5.000_003, 5.0)) < 1e-3);
    assert!(junction_move(&kind, &rt, &with_inputs(7.0, 5.0), &with_inputs(8.0, 5.0)) < 1e-3);
    assert!(junction_move(&kind, &rt, &with_inputs(5.0, 7.0), &with_inputs(5.0, 8.0)) < 1e-3);
    // Both inputs moved together move nothing between them.
    assert!(junction_move(&kind, &rt, &with_inputs(5.01, 5.0), &with_inputs(8.01, 8.0)) < 1e-3);

    // From a volt across its inputs, where it gives all it has and no more for a volt
    // more, to where it gives half of that: the line from the first says it still gives
    // all, so half of all it has is unaccounted for. The hold takes a thousandth of all it
    // has over the microvolt it may move by, so that is five hundred times what is allowed.
    let (gm, most) = (model.gm(), model.i_max());
    let half_way = (most / gm) * 0.5f64.atanh();
    let allowed = OPAMP_CLAMP.max(most / OPAMP_OVER) * CLAMP_VOLTS;
    close(junction_move(&kind, &rt, &with_inputs(6.0, 5.0), &with_inputs(5.0 + half_way, 5.0)), 0.5 * most / allowed, 1e-6, "from all it gives to half of it");
    close(0.5 * most / allowed, 500.0, 1e-9, "which is five hundred times what is allowed");
    close(junction_move(&kind, &rt, &with_inputs(5.0, 6.0), &with_inputs(5.0, 5.0 + half_way)), 500.0, 1e-6, "and the same the other way");
    // Out of the straight part and a quarter of the way round: what it gives there, less
    // what the line from the start says it gives.
    let (from, to) = (0.2 * most / gm, 1.2 * most / gm);
    let line = most * 0.2f64.tanh() + gm * (1.0 - 0.2f64.tanh().powi(2)) * (to - from);
    let off = (most * 1.2f64.tanh() - line).abs();
    close(junction_move(&kind, &rt, &with_inputs(5.0 + from, 5.0), &with_inputs(5.0 + to, 5.0)), off / allowed, 1e-6, "from its straight part into the bend");
}

/// The currents into the node inside an op-amp, term by term: what its input stage gives,
/// what leaks away through the resistance at the node, what the capacitor there takes as
/// its voltage moves, and what holds the node at the end of its swing. The books add the
/// four up and compare the sum with all that flowed. Here each of the four is made a
/// different size, so that one taken the wrong way round, or left out, shows in both.
#[test]
fn the_node_inside_an_op_amp_adds_up_term_by_term() {
    // An amplifier that leaks: a gain of a thousand makes the resistance at its node small
    // enough for the leak to count beside the rest.
    let model = OpAmpModel { gain: 1000.0, ..OpAmpModel::lm741() };
    let kind = DeviceKind::OpAmp(model);
    let mut rt = legs(5, 6);
    // The node rises by a tenth of a volt in a microsecond: 30 pF take 3 microamperes.
    rt.st[0].dx = 1e5;
    let (gm, most) = (model.gm(), model.i_max());
    let hold = OPAMP_CLAMP.max(most / OPAMP_OVER);

    // 20 mV between its inputs, and the node half a millivolt past the upper end of its swing.
    let x = [0.0, 3.02, 3.0, 0.0, 12.0, -12.0, 10.5005];
    let given = most * (gm * 0.02 / most).tanh();
    let leaked = 10.5005 * gm / 1000.0;
    let stored = 30e-12 * 1e5;
    let held = hold * 0.5e-3;
    for (name, term) in [("given", given), ("leaked", leaked), ("stored", stored), ("held", held)] {
        assert!((1e-6..1e-5).contains(&term), "{name} is {term} A: all four are to count");
    }
    let (sum, flowed, allowed) = inner_balance(&kind, &rt, &x).expect("an op-amp has a node inside it");
    close(sum, given - leaked - stored - held, 1e-9, "what the four add up to");
    close(flowed, given + leaked + stored + held, 1e-9, "all that flowed there");
    close(allowed, 2.0 * hold * CLAMP_VOLTS + 1e-9, 1e-12, "what the solver is allowed");
    assert!(allowed > 2.0 * hold * CLAMP_VOLTS, "a nanoampere more than the hold over two microvolts, not less");

    // The other way round at every term: the inputs reversed, the node falling, and held
    // from below at the lower end of its swing.
    rt.st[0].dx = -1e5;
    let x = [0.0, 3.0, 3.02, 0.0, 12.0, -12.0, -10.5005];
    let (sum, flowed, _) = inner_balance(&kind, &rt, &x).unwrap();
    close(sum, -(given - leaked - stored - held), 1e-9, "the same four, each the other way");
    close(flowed, given + leaked + stored + held, 1e-9, "and as much flowed");

    // With too little supply for any swing the hold is how far the node stands from where
    // it rests: half way between rails of 1 V and -0.5 V, a quarter of a volt up.
    rt.st[0].dx = 0.0;
    let x = [0.0, 0.0, 0.0, 0.0, 1.0, -0.5, 0.2505];
    let (sum, flowed, _) = inner_balance(&kind, &rt, &x).unwrap();
    let (leaked, held) = (0.2505 * gm / 1000.0, hold * 0.5e-3);
    close(sum, -leaked - held, 1e-9, "a starved one, held where it rests");
    close(flowed, leaked + held, 1e-9, "and what flowed there");

    // Nothing else has such a node.
    assert!(inner_balance(&DeviceKind::Resistor { ohms: 1000.0 }, &rt, &x).is_none());
}

/// Where an op-amp without room to work rests, asked on every supply from nothing up to
/// what the part loses at its two rails together, a quarter of a millivolt at a time: of
/// the three on the shelf, of one that reaches its upper rail in place of its lower, and
/// of one that loses unlike amounts at both. Five things hold for every one of them. It
/// rests inside its supply. Where the supply has room for it, it rests no nearer to a rail
/// than all its input stage can push it, so that a push leaves it inside. It moves no
/// faster than the rail that moves. The part turned upside down rests as far from the
/// middle on the other side. And with both rails lifted it is lifted as much. At the ends:
/// on no supply at all it rests on the one rail there is, and on exactly what it loses it
/// rests where its swing begins and ends, so that the part with room to work and the part
/// without it meet there.
#[test]
fn an_op_amp_without_room_to_work_rests_inside_whatever_feeds_it() {
    let reaches_up = OpAmpModel { drop_high: 0.02, drop_low: 1.5, ..OpAmpModel::lm358() };
    let lopsided = OpAmpModel { drop_high: 0.4, drop_low: 1.1, ..OpAmpModel::lm741() };
    let models = [
        ("an LM741", OpAmpModel::lm741()),
        ("an LM358", OpAmpModel::lm358()),
        ("a TL072", OpAmpModel::tl072()),
        ("an LM358 upside down", reaches_up),
        ("one that loses 0.4 V above and 1.1 V below", lopsided),
    ];
    let rests = |model: &OpAmpModel, upper: f64, lower: f64| {
        let (of_upper, of_lower, added) = opamp_rest(model, upper, lower);
        of_upper * upper + of_lower * lower + added
    };
    // The lower rail stands a third of a volt below ground, so that neither rail is nothing.
    let lower = -0.3;
    let hair = 1e-12;
    for (name, model) in models {
        let mirror = OpAmpModel { drop_high: model.drop_low, drop_low: model.drop_high, ..model };
        let push = OPAMP_OVER.min(model.drop_low).min(model.drop_high);
        let loses = model.drop_high + model.drop_low;
        let steps = (loses / 0.25e-3).round() as usize;
        let step = loses / steps as f64;
        let mut before = lower;
        for count in 0..=steps {
            let supply = step * count as f64;
            let upper = lower + supply;
            let at = rests(&model, upper, lower);
            let what = format!("{name} on {supply} V rests at {at} V, between {lower} V and {upper} V");
            assert!((lower - hair..=upper + hair).contains(&at), "{what}: outside its supply");
            if supply >= 2.0 * push {
                assert!((lower + push - hair..=upper - push + hair).contains(&at), "{what}: a push would take it outside");
            }
            assert!((at - before).abs() <= step + hair, "{what}: it stood at {before} V a step before");
            let turned = rests(&mirror, upper, lower);
            assert!((turned + at - upper - lower).abs() <= hair, "{what}: upside down it rests at {turned} V");
            let lifted = rests(&model, upper + 7.0, lower + 7.0);
            assert!((lifted - at - 7.0).abs() <= 1e-11, "{what}: lifted by 7 V it rests at {lifted} V");
            before = at;
        }
        close(rests(&model, lower, lower), lower, 1e-12, "on no supply at all");
        let upper = lower + loses;
        close(rests(&model, upper, lower), upper - model.drop_high, 1e-9, "on exactly what it loses, by its upper stop");
        close(rests(&model, upper, lower), lower + model.drop_low, 1e-9, "and by its lower stop");
    }
}

/// Says of one stage of every step that its equations have no one answer, so many times,
/// and stops saying so when it is let go, whatever became of the test that asked.
struct Unsolvable;

impl Unsolvable {
    fn stage(second: bool, times: u32) -> Self {
        UNSOLVABLE.set(Some((second, times)));
        Unsolvable
    }
}

impl Drop for Unsolvable {
    fn drop(&mut self) {
        UNSOLVABLE.set(None);
    }
}

/// A resistor that fills a capacitor: a circuit whose every step is solved at once.
fn filling() -> Simulator {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let middle = circuit.node();
    circuit.add(dc(5.0), &[top, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[top, middle]);
    circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[middle, GND]);
    Simulator::new(&circuit, SimOptions::default()).unwrap()
}

/// Equations that cannot be solved at one length of step are often an accident of that
/// length, and a shorter step gets past them: the step is thrown away, tried again
/// shorter, and taken. Held for each of the two stages of a step, with a solver that is
/// told once that it cannot solve.
#[test]
fn a_step_that_cannot_be_solved_is_tried_again_shorter() {
    for second in [false, true] {
        let mut sim = filling();
        sim.step().unwrap();
        let (level, rejected) = (sim.level, sim.stats.rejected);
        assert!(level < sim.max_level, "the circuit does not step at its shortest step");
        let told = Unsolvable::stage(second, 1);
        let taken = sim.step();
        drop(told);
        let taken = taken.unwrap_or_else(|error| panic!("the second stage: {second}: a shorter step gets past it, not {error:?}"));
        assert!(taken > 0.0, "the second stage: {second}: no step was taken");
        assert!(sim.level > level, "the second stage: {second}: the step was not made shorter");
        assert!(sim.stats.rejected > rejected, "the second stage: {second}: no try was thrown away");
    }
}

/// At the shortest step there is none shorter to try, and equations that cannot be solved
/// there are the fault of the circuit: the step ends with the error, and the circuit
/// stays at the moment it was at. Held for each stage, with a solver that is told every
/// time that it cannot solve that stage.
#[test]
fn at_the_shortest_step_equations_that_cannot_be_solved_are_an_error() {
    for second in [false, true] {
        let mut sim = filling();
        sim.step().unwrap();
        let before = sim.time;
        let told = Unsolvable::stage(second, u32::MAX);
        let ended = sim.step();
        drop(told);
        assert!(matches!(ended, Err(SimError::Singular { .. })), "the second stage: {second}: {ended:?}");
        assert_eq!(sim.level, sim.max_level, "the second stage: {second}: it was not tried down to the shortest step");
        assert_eq!(sim.time, before, "the second stage: {second}: a step was taken");
        // And when the equations can be solved again, the circuit goes on.
        assert!(sim.step().unwrap() > 0.0);
    }
}

/// A moment to stop at that is not ahead of the circuit does not hold it. One that is
/// the present moment is behind it as much as one that has passed, and the circuit
/// steps on.
#[test]
fn a_moment_to_stop_at_that_is_now_does_not_hold_the_circuit() {
    let mut sim = filling();
    for _ in 0..3 {
        sim.step().unwrap();
    }
    let now = sim.time;
    sim.set_stop(Some(now));
    let taken = sim.step().unwrap();
    assert!(taken > 0.0 && sim.time > now, "it stood still: a step of {taken} s from {now} s");
}

/// A step that was made longer and has been taken lets go of half of what held the
/// growing back, and no more than half: from sixteen calm steps asked for to eight, from
/// eight to four, and never below two.
#[test]
fn a_longer_step_that_was_taken_lets_go_of_half_the_hold() {
    let mut sim = filling();
    for _ in 0..3 {
        sim.step().unwrap();
    }
    for (held, left) in [(16u32, 8u32), (8, 4), (3, 2), (2, 2)] {
        sim.hold = held;
        sim.grew = true;
        sim.calm = 0;
        sim.step().unwrap();
        assert_eq!(sim.hold, left, "from {held} calm steps asked for");
    }
}

/// How many calm steps are waited for before the step is made longer: as many as were
/// asked for, or half of them where the error is so small that a step twice as long would
/// be calm too. With eight asked for and nothing moving in the circuit, the step grows
/// after the fourth calm step and not before.
#[test]
fn a_step_grows_after_half_the_calm_steps_asked_for_when_nothing_moves() {
    let mut sim = filling();
    // Fifty time constants on, the capacitor is full and nothing moves.
    sim.run_until(0.05, 100_000).unwrap();
    sim.level = 5;
    sim.calm = 0;
    sim.hold = 8;
    sim.grew = false;
    let mut levels = Vec::new();
    for _ in 0..4 {
        sim.step().unwrap();
        levels.push(sim.level);
    }
    assert_eq!(levels, [5, 5, 5, 4]);
}

/// A step that is taken at its own length says something of the length the circuit can
/// bear. With an error that is small it is a calm step and is counted; with an error that
/// is not, the count of calm steps ends, so that the step is not made longer on the
/// strength of steps that were calm before the circuit began to move. Held with a
/// capacitor that fills faster and slower against one length of step: the error is too
/// large with some, small with others, and between the two with the rest.
#[test]
fn a_step_whose_error_is_not_small_ends_the_count_of_calm_steps() {
    let (mut thrown, mut between, mut small) = (0, 0, 0);
    for quarter in 0..=24 {
        // From a time constant of one longest step to one of sixty-four of them.
        let farads = 1e-7 * 2f64.powf(f64::from(quarter) / 4.0);
        let mut circuit = Circuit::new();
        let top = circuit.node();
        let middle = circuit.node();
        circuit.add(dc(5.0), &[top, GND]);
        circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[top, middle]);
        circuit.add(DeviceKind::Capacitor { farads }, &[middle, GND]);
        let mut sim = Simulator::new(&circuit, SimOptions::default()).unwrap();
        // Two steps on, the start is behind the circuit and a step is judged by its error.
        sim.step().unwrap();
        sim.step().unwrap();
        sim.level = 0;
        sim.calm = 1;
        sim.hold = 16;
        sim.grew = false;
        let rejected = sim.stats.rejected;
        sim.step().unwrap();
        if sim.stats.rejected > rejected {
            thrown += 1;
        } else if sim.calm == 2 {
            small += 1;
        } else {
            assert_eq!(sim.calm, 0, "{farads} F: a step that was not calm left the count of calm steps standing");
            between += 1;
        }
    }
    assert!(thrown > 0 && between > 0 && small > 0, "too large: {thrown}, between: {between}, small: {small}");
}

/// A step that is cut short to end at a moment to stop at says nothing of the length the
/// circuit can bear: it is not counted as a calm step, and it does not end the count
/// either. Something outside the circuit asks for such moments, and it may ask for many.
/// The step after it is taken at its whole length and is counted.
#[test]
fn a_step_cut_short_at_a_moment_to_stop_at_leaves_the_count_of_calm_steps_as_it_was() {
    let mut sim = filling();
    // Fifty time constants on, the capacitor is full and nothing moves.
    sim.run_until(0.05, 100_000).unwrap();
    sim.level = 5;
    sim.calm = 1;
    sim.hold = 8;
    sim.grew = false;
    let whole = sim.dt_max_eff / 32.0;
    sim.set_stop(Some(sim.time + whole / 4.0));
    let taken = sim.step().unwrap();
    close(taken, whole / 4.0, 1e-9, "the step that was cut short");
    assert_eq!((sim.calm, sim.level), (1, 5), "the count of calm steps, and the level, after a step that was cut short");
    sim.set_stop(None);
    let taken = sim.step().unwrap();
    close(taken, whole, 1e-9, "the step after it");
    assert_eq!((sim.calm, sim.level), (2, 5), "the count of calm steps, and the level, after a whole step");
}
