//! What the mutation audit of 0.1.17 found unchecked, checked.
//!
//! `cargo mutants` changed this crate in 200 places, one at a time (a minus for a plus, a
//! result replaced by a fixed number), and ran the tests of the crate after each change. A
//! change the tests do not notice is a line no test holds. 44 of the 200 were not noticed.
//! The tests below hold those of them that change what the engine says, as against how
//! fast it gets there: the model of the MOSFET and its heat, what an amplifier takes from
//! its supply, an amplifier on too little supply, the waveforms, the reading of a trace,
//! the limiting of a junction, and two calls that did nothing when emptied.
//!
//! In 0.1.20 two more sixteenths of the crate were gone through the same way: 422 changes,
//! of which 309 were noticed, 28 were not, 83 ran out of time and 2 did not build. The
//! last section holds what those 28 showed to be unheld and changes an answer.
//!
//! Then 732 changes were aimed at what the last passes wrote or leaned on. 629 were noticed
//! at the first run and 70 were not, which are 68 different ones. 45 of them are held by
//! tests now, each beside the code it is about (`signal.rs`, `sim/inside.rs`, `tests.rs`,
//! `device.rs`, `units.rs`, and `tests/options.rs` for what only another crate can see).
//! Three were the three changes of one rule that was wrong and is replaced, eleven are
//! equal cases, and nine stand on a border that only a figure made up bit by bit can
//! stand on. `docs/RESEARCH.md`, 22.3, has the count and how each kind was told.
//!
//! What is left unheld is written down in `docs/TESTS.md`, with the reason for each.

use crate::device::{limit_junction, BjtModel, DiodeModel, MosModel, OpAmpModel, RegModel, Waveform, GMIN, VT};
use crate::signal::{analyze, describe, SignalKind};
use crate::units::parse_si;
use crate::{Circuit, DeviceKind, Ledger, SimOptions, SimStats, Simulator, GND};

fn close(actual: f64, expected: f64, relative: f64, what: &str) {
    let scale = expected.abs().max(1e-12);
    assert!((actual - expected).abs() <= relative * scale, "{what}: {actual} is not {expected}");
}

fn source(volts: f64) -> DeviceKind {
    DeviceKind::VoltageSource {
        wave: Waveform::Dc(volts),
        series_ohms: 0.0,
    }
}

fn options(dt_max: f64) -> SimOptions {
    SimOptions {
        dt_max,
        ..SimOptions::default()
    }
}

/// Samples of a wave, `dt` apart.
fn sampled(count: usize, dt: f64, wave: impl Fn(f64) -> f64) -> Vec<f32> {
    (0..count).map(|index| wave(index as f64 * dt) as f32).collect()
}

#[test]
fn a_negative_number_with_a_fraction_keeps_its_sign() {
    assert_eq!(parse_si("-1.5k"), Some(-1500.0));
    assert_eq!(parse_si("-0.25"), Some(-0.25));
    close(parse_si("-2.5m").unwrap(), -0.0025, 1e-12, "-2.5m");
    assert_eq!(parse_si("1.5k"), Some(1500.0));
    // With the prefix in the place of the point, as it is printed on a part.
    assert_eq!(parse_si("4k7"), Some(4700.0));
    assert_eq!(parse_si("-4k7"), Some(-4700.0));
    close(parse_si("-2R2").unwrap(), -2.2, 1e-12, "-2R2");
    // Minus nothing is still minus.
    assert_eq!(parse_si("-0k5"), Some(-500.0));
}

#[test]
fn every_waveform_is_where_its_formula_puts_it() {
    let sine = Waveform::Sine {
        offset: 1.0,
        amplitude: 2.0,
        freq: 50.0,
        phase_deg: 0.0,
    };
    close(sine.value(0.005), 3.0, 1e-9, "a sine at a quarter of its period");
    close(sine.value(0.015), -1.0, 1e-9, "a sine at three quarters");
    close(sine.value(0.01), 1.0, 1e-9, "a sine at half its period");

    let square = Waveform::Square {
        offset: 0.5,
        amplitude: 1.0,
        freq: 1000.0,
        duty: 0.25,
    };
    close(square.value(0.125e-3), 1.5, 1e-9, "a square wave in the middle of its pulse");
    close(square.value(0.625e-3), -0.5, 1e-9, "a square wave in the middle of its pause");

    let triangle = Waveform::Triangle {
        offset: 0.0,
        amplitude: 3.0,
        freq: 1000.0,
    };
    close(triangle.value(0.25e-3), 3.0, 1e-9, "a triangle at its top");
    close(triangle.value(0.75e-3), -3.0, 1e-9, "a triangle at its bottom");
    assert!(triangle.value(0.5e-3).abs() < 1e-9, "a triangle half way down");

    // A sawtooth starts at its bottom, is half way up half way through its rise, and gets
    // to its top before it falls back.
    let sawtooth = Waveform::Sawtooth {
        offset: 1.0,
        amplitude: 2.0,
        freq: 100.0,
    };
    close(sawtooth.value(0.0), -1.0, 1e-9, "a sawtooth at its start");
    let top = (0..10_000).map(|index| sawtooth.value(index as f64 * 1e-6)).fold(f64::NEG_INFINITY, f64::max);
    assert!(top > 1.0 + 2.0 * 0.999, "a sawtooth reaches its top: {top}");
    let quarter = sawtooth.value(0.25e-2);
    assert!(quarter > 1.0 + 2.0 * -0.4995 && quarter < 1.0 + 2.0 * -0.4985, "a sawtooth a quarter through: {quarter}");
}

#[test]
fn only_a_sine_that_moves_asks_for_small_steps() {
    let sine = |freq: f64| Waveform::Sine {
        offset: 0.0,
        amplitude: 1.0,
        freq,
        phase_deg: 0.0,
    };
    close(sine(50.0).max_step().unwrap(), 1.0 / (64.0 * 50.0), 1e-12, "a sine of 50 Hz");
    assert_eq!(sine(0.0).max_step(), None, "a sine that stands still asks for nothing");
    assert_eq!(Waveform::Dc(5.0).max_step(), None);
}

#[test]
fn a_junction_is_held_back_as_spice_holds_it() {
    // A small move is left alone, and so is anything under the critical voltage.
    assert_eq!(limit_junction(0.61, 0.60, 0.7), 0.61);
    assert_eq!(limit_junction(0.9, 0.89, 0.7), 0.9);
    // From nothing, far up: the logarithm of the step.
    close(limit_junction(5.0, 0.0, 0.7), VT * (5.0 / VT).ln(), 1e-9, "from nothing");
    // From somewhere, far up: the logarithm of how much further.
    close(limit_junction(5.0, 0.65, 0.7), 0.65 + VT * (1.0 + (5.0 - 0.65) / VT).ln(), 1e-9, "from 0.65 V");
    // Far down from high up, and still above the critical voltage: to the critical voltage.
    assert_eq!(limit_junction(0.8, 2.0, 0.7), 0.7);
}

#[test]
fn the_critical_voltage_of_a_junction_is_its_formula() {
    let model = BjtModel::npn_small_signal();
    close(model.critical_voltage(), VT * (VT / (std::f64::consts::SQRT_2 * model.is)).ln(), 1e-12, "the critical voltage");
    assert!((0.5..0.9).contains(&model.critical_voltage()), "it lies where a junction conducts");
}

#[test]
fn the_mosfet_is_its_formula_and_its_slopes_are_its_slopes() {
    let model = MosModel {
        n_channel: true,
        vth: 2.0,
        kp: 0.5,
        lambda: 0.02,
        cgs: 0.0,
        cgd: 0.0,
    };
    // Shut: nothing but the leak every node has, the right way round.
    let (id, gm, gds) = model.eval(1.0, 5.0);
    close(id, GMIN * 5.0, 1e-9, "the leak of one that is shut");
    assert_eq!(gm, 0.0);
    close(gds, GMIN, 1e-9, "the slope of that leak");
    // Saturated: half kp times the overdrive squared, and a little more for each volt.
    let (id, gm, gds) = model.eval(4.0, 6.0);
    close(id, 0.5 * 0.5 * 4.0 * 1.12 + GMIN * 6.0, 1e-9, "saturated");
    close(gm, 0.5 * 2.0 * 1.12, 1e-9, "its gain when saturated");
    close(gds, 1.0 * 0.02 + GMIN, 1e-9, "its output slope when saturated");
    // As a resistor: kp times (overdrive times volts less half the volts squared).
    let (id, gm, gds) = model.eval(4.0, 1.0);
    close(id, 0.5 * 1.5 * 1.02 + GMIN, 1e-9, "as a resistor");
    close(gm, 0.5 * 1.0 * 1.02, 1e-9, "its gain as a resistor");
    close(gds, 0.5 * 1.0 * 1.02 + 0.5 * 1.5 * 0.02 + GMIN, 1e-9, "its slope as a resistor");
    // And everywhere, the other way round too: the slopes it gives are the slopes it has.
    let step = 1e-6;
    for (vgs, vds) in [(4.0, 6.0), (4.0, 1.0), (3.0, 0.4), (5.0, -1.0), (2.5, -3.0), (6.0, 3.5)] {
        let (_, gm, gds) = model.eval(vgs, vds);
        let by_gate = (model.eval(vgs + step, vds).0 - model.eval(vgs - step, vds).0) / (2.0 * step);
        let by_drain = (model.eval(vgs, vds + step).0 - model.eval(vgs, vds - step).0) / (2.0 * step);
        assert!((gm - by_gate).abs() < 1e-6, "the gain at {vgs} V, {vds} V: {gm} and {by_gate}");
        assert!((gds - by_drain).abs() < 1e-6, "the output slope at {vgs} V, {vds} V: {gds} and {by_drain}");
    }
}

#[test]
fn a_mosfet_turns_into_heat_what_it_carries_times_what_it_drops() {
    let mut circuit = Circuit::new();
    let supply = circuit.node();
    let gate = circuit.node();
    let drain = circuit.node();
    circuit.add(source(12.0), &[supply, GND]);
    circuit.add(source(3.0), &[gate, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 100.0 }, &[supply, drain]);
    let mosfet = circuit.add(DeviceKind::Mosfet(MosModel::n_small_signal()), &[drain, gate, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    sim.run_until(2e-3, 100_000).unwrap();
    let volts = sim.node_voltage(drain);
    let amps = sim.pin_current(mosfet, 0).abs();
    assert!(volts > 0.05 && amps > 1e-3, "it carries {amps} A and drops {volts} V");
    close(sim.heat_power(mosfet), amps * volts, 1e-6, "its heat");
    close(amps, (12.0 - volts) / 100.0, 1e-6, "what the resistor passes is what it carries");
}

/// An amplifier with its output tied to its minus input, and a voltage on its plus input:
/// how it stands on two supplies, with nothing on its output.
fn follower(model: OpAmpModel, plus: f64, minus: f64, input: f64) -> (Simulator, usize, usize) {
    let mut circuit = Circuit::new();
    let vcc = circuit.node();
    let vee = circuit.node();
    let out = circuit.node();
    let asked = circuit.node();
    circuit.add(source(plus), &[vcc, GND]);
    circuit.add(source(minus), &[vee, GND]);
    circuit.add(source(input), &[asked, GND]);
    let amplifier = circuit.add(DeviceKind::OpAmp(model), &[asked, out, out, vcc, vee]);
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    sim.run_until(5e-3, 100_000).unwrap();
    (sim, amplifier, out)
}

#[test]
fn an_amplifier_takes_its_quiescent_current_and_less_on_a_low_supply() {
    let model = OpAmpModel::lm741();
    let (sim, amplifier, _) = follower(model, 15.0, -15.0, 0.0);
    close(sim.pin_current(amplifier, 3).abs(), model.i_quiescent, 0.01, "on 30 V");
    close(sim.pin_current(amplifier, 4).abs(), model.i_quiescent, 0.01, "and out of its other supply leg");
    // On one volt it is not yet awake: it takes what the hyperbolic tangent of half a volt lets it.
    let (sim, amplifier, _) = follower(model, 0.5, -0.5, 0.0);
    close(sim.pin_current(amplifier, 3).abs(), model.i_quiescent * 0.5f64.tanh(), 0.02, "on 1 V");
}

#[test]
fn an_amplifier_on_too_little_supply_stands_between_its_two_stops() {
    let model = OpAmpModel::lm741();
    assert!(model.drop_high + model.drop_low > 1.0, "this amplifier needs more than a volt");
    // The stop below its upper rail lies under the stop above its lower rail: it is held
    // half way between the two. It is asked for that very voltage, so that its input has
    // nothing to push with.
    let expected = 0.5 * ((1.0 - model.drop_high) + model.drop_low);
    let (sim, _, out) = follower(model, 1.0, 0.0, expected);
    assert!((sim.node_voltage(out) - expected).abs() < 5e-3, "it stands at {} V, and {expected} V was to be", sim.node_voltage(out));
}

#[test]
fn a_trace_is_read_as_what_it_is() {
    let dt = 1e-4;
    // A sine of 50 Hz, 2 V either way, on a level of 1 V: ten periods of it.
    let sine = sampled(2000, dt, |t| 1.0 + 2.0 * (std::f64::consts::TAU * 50.0 * t).sin());
    let stats = analyze(&sine, dt);
    assert_eq!(stats.kind, SignalKind::Sine);
    close(stats.frequency.unwrap(), 50.0, 1e-3, "its frequency");
    close(stats.peak_to_peak, 4.0, 1e-3, "from peak to peak");
    close(stats.mean, 1.0, 1e-2, "its level");
    close(stats.rms, 3f64.sqrt(), 1e-2, "its RMS, the level with it");
    close(stats.ac_rms, 2f64.sqrt(), 1e-2, "its RMS without the level");
    close(stats.duty.unwrap(), 0.5, 2e-2, "the share of the time it is above its middle");
    let said = describe(&stats, "V");
    assert!(said.contains("sine wave") && said.contains("50") && said.contains("Hz") && said.contains("V"), "{said}");

    // A sine of half a volt on a level of one volt is a sine, and no ripple.
    let small = sampled(2000, dt, |t| 1.0 + 0.25 * (std::f64::consts::TAU * 50.0 * t).sin());
    assert_eq!(analyze(&small, dt).kind, SignalKind::Sine);
    // On a level of five volts, a tenth of a volt is ripple.
    let ripple = sampled(2000, dt, |t| 5.0 + 0.05 * (std::f64::consts::TAU * 50.0 * t).sin());
    assert_eq!(analyze(&ripple, dt).kind, SignalKind::Ripple);

    // Square, and a pulse that is on for a quarter of the time.
    let square = sampled(2000, dt, |t| if (t * 100.0).fract() < 0.5 { 1.0 } else { -1.0 });
    let stats = analyze(&square, dt);
    assert_eq!(stats.kind, SignalKind::Square);
    close(stats.frequency.unwrap(), 100.0, 1e-2, "the frequency of the square");
    close(stats.rms, 1.0, 1e-2, "the RMS of the square");
    let pulse = sampled(2000, dt, |t| if (t * 100.0).fract() < 0.25 { 1.0 } else { -1.0 });
    let stats = analyze(&pulse, dt);
    assert_eq!(stats.kind, SignalKind::Pulse);
    close(stats.duty.unwrap(), 0.25, 5e-2, "the share of the time the pulse is on");
    close(stats.mean, -0.5, 5e-2, "the level of the pulse");

    // A triangle and a sawtooth, each 3 V either way: their RMS is a third's root of that.
    let triangle = sampled(2000, dt, |t| {
        let position = (t * 50.0).fract();
        3.0 * if position < 0.5 { 4.0 * position - 1.0 } else { 3.0 - 4.0 * position }
    });
    let stats = analyze(&triangle, dt);
    assert_eq!(stats.kind, SignalKind::Triangle);
    close(stats.ac_rms, 3.0 / 3f64.sqrt(), 2e-2, "the RMS of the triangle");
    let sawtooth = sampled(2000, dt, |t| 3.0 * (2.0 * (t * 50.0).fract() - 1.0));
    assert_eq!(analyze(&sawtooth, dt).kind, SignalKind::Sawtooth);
}

#[test]
fn a_trace_that_does_not_repeat_is_still_measured() {
    let dt = 1e-4;
    // A level.
    let level = sampled(100, dt, |_| 3.0);
    let stats = analyze(&level, dt);
    assert_eq!(stats.kind, SignalKind::Steady);
    close(stats.mean, 3.0, 1e-6, "the level");
    assert!(stats.ac_rms < 1e-3, "a level has nothing on it: {}", stats.ac_rms);
    assert!(describe(&stats, "V").contains("Steady"), "{}", describe(&stats, "V"));
    // A ramp from nothing to a volt: its mean is a half, and its RMS about that is 1/√12.
    let ramp = sampled(1001, dt, |t| t / 0.1);
    let stats = analyze(&ramp, dt);
    assert_eq!(stats.kind, SignalKind::Changing);
    close(stats.mean, 0.5, 1e-3, "the mean of a ramp");
    close(stats.ac_rms, 1.0 / 12f64.sqrt(), 1e-2, "the RMS of a ramp about its mean");
    close(stats.rms, 1.0 / 3f64.sqrt(), 1e-2, "the RMS of a ramp");
    // Seven samples are too few to say anything, and eight are enough.
    assert_eq!(analyze(&level[..7], dt).kind, SignalKind::Unknown);
    assert_eq!(analyze(&level[..8], dt).kind, SignalKind::Steady);
    assert_eq!(analyze(&level, 0.0).kind, SignalKind::Unknown);
}

#[test]
fn a_capacitor_that_fills_and_is_emptied_at_once_is_no_ramp() {
    // A capacitor fills through a resistor for five time constants and is emptied at once:
    // its steps are large at first and next to nothing at the end. A sawtooth takes the
    // same step every time.
    let dt = 1e-4;
    let wave = sampled(2000, dt, |t| {
        let position = (t * 50.0).fract();
        1.0 - (-5.0 * position).exp()
    });
    let stats = analyze(&wave, dt);
    assert_eq!(stats.kind, SignalKind::Periodic, "it is called {:?}", stats.kind);
    close(stats.frequency.unwrap(), 50.0, 1e-2, "its frequency");
}

#[test]
fn the_longest_step_can_be_made_shorter_while_it_runs() {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let middle = circuit.node();
    circuit.add(source(5.0), &[top, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[top, middle]);
    let capacitor = circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[middle, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-3)).unwrap();
    sim.run_until(20e-3, 100_000).unwrap();
    // Long settled, it steps as far as it may.
    sim.step().unwrap();
    assert!(sim.last_step() > 1e-4, "settled, it steps {} s", sim.last_step());
    sim.set_dt_max(1e-6);
    for _ in 0..5 {
        sim.step().unwrap();
        assert!(sim.last_step() <= 1e-6 * (1.0 + 1e-9), "told to step 1 µs at the most, it steps {} s", sim.last_step());
    }
    // What a capacitor holds is its voltage, and it is told when asked.
    close(sim.state(capacitor).expect("a capacitor has a state"), sim.node_voltage(middle), 1e-9, "the state of the capacitor");
    assert_eq!(sim.state(0), None, "a source holds nothing");
}

#[test]
fn a_capacitor_is_filled_in_a_handful_of_steps_and_rightly() {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let middle = circuit.node();
    circuit.add(source(5.0), &[top, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[top, middle]);
    circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[middle, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-3)).unwrap();
    // It runs until it is past a time, not to it: what it should be at is asked of the
    // time it says it has.
    let filled = |seconds: f64| 5.0 * (1.0 - (-seconds / 1e-3).exp());
    sim.run_until(1e-3, 100_000).unwrap();
    close(sim.node_voltage(middle), filled(sim.time()), 2e-3, "after one time constant");
    sim.run_until(5e-3, 100_000).unwrap();
    close(sim.node_voltage(middle), filled(sim.time()), 2e-3, "after five");
    let stats = sim.stats();
    // What it asks of a step is a thousandth, and a curve like this takes some tens of
    // steps at that: hundreds would mean that it asks for far more than it was told to.
    assert!((20..400).contains(&stats.steps), "it took {} steps", stats.steps);
    assert!(stats.rejected <= stats.steps, "{} steps taken back of {}", stats.rejected, stats.steps);
    assert_eq!(stats.nonconverged, 0);
}

/// A sine into a diode, a resistor and a capacitor, stepped at one length that cannot be
/// cut, with so many tries for each solving: what the solver counted, and its books.
fn starved(tries: u32) -> (SimStats, Ledger) {
    let mut sim = starving(tries);
    sim.keep_books();
    sim.run_until(2e-3, 10_000).unwrap();
    (sim.stats(), sim.ledger().unwrap())
}

/// That circuit and that solver, before a step is taken.
fn starving(tries: u32) -> Simulator {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let out = circuit.node();
    circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Sine {
                offset: 0.0,
                amplitude: 5.0,
                freq: 1000.0,
                phase_deg: 0.0,
            },
            series_ohms: 0.0,
        },
        &[top, GND],
    );
    circuit.add(DeviceKind::Diode(DiodeModel::signal()), &[top, out]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[out, GND]);
    circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[out, GND]);
    let options = SimOptions {
        dt_max: 20e-6,
        dt_min: 20e-6,
        max_newton: tries,
        ..SimOptions::default()
    };
    Simulator::new(&circuit, options).unwrap()
}

/// A test that crawls is stopped.
///
/// A change that breaks a model does not make a test of this crate fail: its circuit no
/// longer settles, the solver goes on step by step and counts, and a test that waits for
/// the end of a run waits for hours. So every simulator of a test has a patience
/// (`TEST_STEPS`, `TEST_SOLVINGS` and `TEST_UNSETTLED` in `sim.rs`), many times what any
/// test here asks for. This is the starved solver from above, left to run for a second
/// of its circuit, which is fifty thousand steps of which half do not settle: it is
/// stopped at the thousand and first of those, and says what it was asked for.
#[test]
#[should_panic(expected = "a simulator of a test crawls")]
fn a_simulator_of_a_test_that_crawls_is_stopped() {
    let mut sim = starving(1);
    let _ = sim.run_until(1.0, 10_000_000);
}

/// And one that does what a test asks for is not: the same solver for the two
/// thousandths of a second of the test above goes through, with its 49 steps unsettled
/// far below the patience.
#[test]
fn a_simulator_of_a_test_that_does_its_work_is_let_be() {
    let mut sim = starving(1);
    sim.run_until(2e-3, 10_000).unwrap();
    let stats = sim.stats();
    assert_eq!(stats.nonconverged, 49);
    assert!(stats.nonconverged * 20 < crate::sim::TEST_UNSETTLED);
    assert!(stats.steps * 15 < crate::sim::TEST_STEPS && stats.factorizations * 15 < crate::sim::TEST_SOLVINGS);
}

/// A solving that runs out of tries where the step cannot be cut is taken as it stands,
/// counted, and held to no law. The report of every circuit ends with how many such
/// steps there were, and "none" is only worth something if the count is kept. So the
/// solver is starved here: given one try for each solving, then two, then more, it has to
/// own up to the steps it did not settle, the books have to count the same steps, and
/// the steps it did settle have to obey the laws all the same.
///
/// The counts are what this circuit gives, written down. They move if the way a solving
/// is judged moves: that is what they are for.
#[test]
fn a_solver_that_is_given_too_few_tries_says_how_often_it_did_not_settle() {
    for (tries, unsettled) in [(1, 49), (2, 9), (3, 4), (4, 1), (5, 0), (60, 0)] {
        let (stats, ledger) = starved(tries);
        assert_eq!(stats.nonconverged, unsettled, "with {tries} tries for each solving");
        assert_eq!(ledger.unsettled, stats.nonconverged, "the books and the solver count alike");
        assert_eq!(ledger.steps, stats.steps);
        assert!(
            ledger.node_share < 1e-6 && ledger.device_amps < 1e-9 && ledger.power_share < 1e-6,
            "with {tries} tries, what was settled does not obey the laws: {ledger:?}"
        );
    }
}

/// A capacitor filled through a resistor, as above, for five time constants.
fn filled() -> SimStats {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let middle = circuit.node();
    circuit.add(source(5.0), &[top, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[top, middle]);
    circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[middle, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-3)).unwrap();
    sim.run_until(5e-3, 100_000).unwrap();
    sim.stats()
}

/// A follower that is given a square wave of a volt either way at a thousand hertz,
/// for two periods and three quarters: what the solver counted, and where its output is.
fn follower_on_a_square(model: OpAmpModel) -> (SimStats, f64) {
    let mut circuit = Circuit::new();
    let plus = circuit.node();
    let minus = circuit.node();
    let input = circuit.node();
    let out = circuit.node();
    circuit.add(source(12.0), &[plus, GND]);
    circuit.add(source(-12.0), &[minus, GND]);
    circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Square {
                offset: 0.0,
                amplitude: 1.0,
                freq: 1000.0,
                duty: 0.5,
            },
            series_ohms: 0.0,
        },
        &[input, GND],
    );
    circuit.add(DeviceKind::OpAmp(model), &[input, out, out, plus, minus]);
    circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[out, GND]);
    let mut sim = Simulator::new(&circuit, SimOptions::default()).unwrap();
    sim.run_until(2.75e-3, 100_000).unwrap();
    (sim.stats(), sim.node_voltage(out))
}

/// How fast the step grows is a rule with figures in it: two calm steps before it may
/// double, one where the error is an eighth of a tenth of what is allowed. A figure that
/// is changed there leaves every reading where it was, and only the count of steps says
/// that it happened. This is that count for one circuit with nothing in it that bends,
/// where every sum is the same on every machine. It is a tripwire: whoever changes the
/// rule on purpose writes the new count here, and whoever did not mean to finds out.
#[test]
fn the_step_grows_by_its_rule_and_the_count_of_steps_says_so() {
    let stats = filled();
    assert_eq!((stats.steps, stats.rejected), (24, 0), "the rule by which the step grows has changed");
}

/// The order of the pivots of a matrix is looked for once and used again for as long as
/// the matrix keeps its shape: looking for it costs more than the solving. The count of
/// those lookings is how a test says that it stays so.
#[test]
fn the_order_of_the_pivots_is_looked_for_once_and_counted() {
    // Nothing that bends: a matrix for each length of step that is kept, each ordered
    // when it is first factored and never again.
    let stats = filled();
    assert!(stats.factorizations > 0);
    assert!((1..=stats.factorizations).contains(&stats.orderings), "{stats:?}");
    // An amplifier: hundreds of solvings of one matrix whose numbers change and whose
    // shape does not. One order serves them all.
    let (stats, _) = follower_on_a_square(OpAmpModel::lm741());
    assert!(stats.newton_iterations > 100, "{stats:?}");
    assert_eq!(stats.orderings, 1, "{stats:?}");
}

/// What is stored inside an amplifier is judged like everything that stores, by a
/// thousandth of its size: after an edge the step is cut, some steps are taken back, and
/// both are counted. Held to a millionth of that, it would take a hundred times the steps.
#[test]
fn a_follower_given_an_edge_takes_some_hundreds_of_steps_and_counts_those_it_takes_back() {
    for model in [OpAmpModel::lm741(), OpAmpModel::tl072()] {
        let (stats, out) = follower_on_a_square(model);
        assert!((100..600).contains(&stats.steps), "{stats:?}");
        assert!(stats.rejected > 0 && stats.rejected < stats.steps, "{stats:?}");
        assert_eq!(stats.nonconverged, 0);
        close(out, -1.0, 1e-3, "the output, three quarters of the way through a period");
    }
}

/// A regulator with an enable leg is on or off by what stands between that leg and its
/// reference leg, wherever the reference stands: here two volts up, as on an adjustable
/// one. What it says of its legs has to be what the circuit does.
#[test]
fn a_regulator_is_switched_by_what_stands_between_its_enable_leg_and_its_reference() {
    let run = |enable_volts: f64| {
        let mut circuit = Circuit::new();
        let input = circuit.node();
        let out = circuit.node();
        let reference = circuit.node();
        let enable = circuit.node();
        circuit.add(source(9.0), &[input, GND]);
        circuit.add(source(2.0), &[reference, GND]);
        circuit.add(source(enable_volts), &[enable, GND]);
        let regulator = circuit.add(
            DeviceKind::Regulator(RegModel {
                enable: 1.2,
                ..RegModel::fixed(3.3)
            }),
            &[input, out, reference, enable],
        );
        circuit.add(DeviceKind::Resistor { ohms: 330.0 }, &[out, reference]);
        let mut sim = Simulator::new(&circuit, SimOptions::default()).unwrap();
        sim.keep_books();
        sim.run_until(2e-3, 100_000).unwrap();
        let ledger = sim.ledger().unwrap();
        assert!(ledger.node_share < 1e-6 && ledger.power_share < 1e-6 && ledger.unsettled == 0, "{ledger:?}");
        let amps: Vec<f64> = (0..4).map(|leg| sim.pin_current(regulator, leg)).collect();
        (sim.node_voltage(out), amps)
    };
    // Half a volt above its reference is below the 1.2 V that turns it on: it passes
    // what leaks, and says so at every leg.
    let (out, amps) = run(2.5);
    assert!((out - 2.0).abs() < 2e-3, "shut, its output stands at {out} V");
    assert!(amps.iter().all(|leg| leg.abs() < 1e-5), "shut, its legs carry {amps:?}");
    // Three volts above it: 3.3 V above the reference, 10 mA into 330 ohms, and 5 mA
    // for itself, which leave by the reference leg.
    let (out, amps) = run(5.0);
    close(out, 5.3, 1e-3, "on, its output");
    close(amps[0], 0.015, 1e-2, "into IN");
    close(amps[1], -0.010, 1e-2, "out of OUT");
    close(amps[2], -0.005, 1e-2, "out of REF");
    assert_eq!(amps[3], 0.0);
}

/// A step that turns out to have been too long for what a capacitor did in it is taken
/// back, made shorter, and counted. Nothing bends in this circuit, so no solving can
/// fail in it: every step that is taken back is one that was too long. A square wave
/// into a resistor and a capacitor, for three periods.
#[test]
fn a_step_that_was_too_long_is_taken_back_and_counted() {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let middle = circuit.node();
    circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Square {
                offset: 0.0,
                amplitude: 5.0,
                freq: 100.0,
                duty: 0.5,
            },
            series_ohms: 0.0,
        },
        &[top, GND],
    );
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[top, middle]);
    circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[middle, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-3)).unwrap();
    sim.run_until(30e-3, 100_000).unwrap();
    let stats = sim.stats();
    assert!(stats.rejected >= 1 && stats.rejected * 4 < stats.steps, "{stats:?}");
    assert_eq!((stats.nonconverged, stats.newton_iterations), (0, 0), "{stats:?}");
}

/// An amplifier that is asked for more than it can give stands at the end of its swing
/// for a part of every wave. It does nothing there, and the solver has nothing to follow:
/// it should take about as many steps as for a wave that fits. It took up to three hundred
/// times as many, at fifteen nanoseconds each, because a try that went round the corner
/// where the swing ends was taken for the answer (see `CLAMP_VOLTS` in `sim.rs`). Every
/// reading was right, and so was every law of the books as they then were: only the count
/// of steps said that something was wrong, and nobody was counting. This counts them, for
/// the amplifier of the intercom: 821 times, into 42 ohms, on two batteries of 4.5 V with
/// an ohm and a half inside each. The batteries matter: on a supply that does not move
/// the end of the swing does not move either, the guess a solving sets out from is on
/// the right side of the corner, and the fault never showed. That is how it stood
/// through every test with an amplifier in it.
#[test]
fn an_amplifier_that_clips_is_followed_at_the_pace_of_its_signal() {
    let model = OpAmpModel {
        gain: 1e5,
        gbw: 10e6,
        slew: 9e6,
        rin: 300e3,
        rout: 50.0,
        drop_high: 2.0,
        drop_low: 2.0,
        i_limit: 0.038,
        i_quiescent: 4e-3,
        offset: 0.0,
    };
    // A sine of so many millivolts at a thousand hertz, for twenty periods: what the
    // solver counted, what the books say, and the highest the output went.
    let run = |millivolts: f64| {
        let mut circuit = Circuit::new();
        let plus = circuit.node();
        let minus = circuit.node();
        let input = circuit.node();
        let feedback = circuit.node();
        let out = circuit.node();
        for (volts, node) in [(4.5, plus), (-4.5, minus)] {
            circuit.add(
                DeviceKind::VoltageSource {
                    wave: Waveform::Dc(volts),
                    series_ohms: 1.5,
                },
                &[node, GND],
            );
        }
        circuit.add(
            DeviceKind::VoltageSource {
                wave: Waveform::Sine {
                    offset: 0.0,
                    amplitude: 1e-3 * millivolts,
                    freq: 1000.0,
                    phase_deg: 0.0,
                },
                series_ohms: 0.0,
            },
            &[input, GND],
        );
        circuit.add(DeviceKind::OpAmp(model), &[input, feedback, out, plus, minus]);
        circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[feedback, GND]);
        circuit.add(DeviceKind::Resistor { ohms: 820_000.0 }, &[out, feedback]);
        circuit.add(DeviceKind::Resistor { ohms: 42.0 }, &[out, GND]);
        let mut sim = Simulator::new(&circuit, options(40e-6)).unwrap();
        sim.keep_books();
        let mut highest = 0.0f64;
        while sim.time() < 20e-3 {
            sim.step().unwrap();
            highest = highest.max(sim.node_voltage(out));
        }
        (sim.stats(), sim.ledger().unwrap(), highest)
    };

    // 0.4 mV, somebody talking: a third of a volt, which fits. It is not quite 821
    // times. The output stage stands inside the loop, and its 50 ohms into the 42 of
    // the speaker leave 42 of 92 parts of the gain: a hundred thousand becomes 56
    // times the 821 that are asked for, which gives 806 of them, and those up to
    // 5.7 kHz, so that a thousand hertz lose a hundredth and a half more.
    let (fits, books, highest) = run(0.4);
    let through = 42.0 / (model.rout + 42.0);
    let around = model.gain * through / 821.0;
    let steady = 821.0 * around / (1.0 + around);
    let corner = (1.0 + around) * model.gbw / model.gain;
    close(steady, 806.5, 1e-3, "its gain for a slow wave");
    close(corner, 5666.0, 1e-3, "the frequency its gain holds up to");
    close(highest, 0.4e-3 * steady / (1.0 + (1000.0 / corner).powi(2)).sqrt(), 0.005, "the top of a wave that fits");
    assert!(books.inner_share == 0.0 && books.node_share < 1e-6 && books.unsettled == 0, "{books:?}");

    // 3.6 mV, a raised voice, would be three volts. The output stops where what it can
    // push through 42 ohms meets what is left of its swing: the battery, less what its
    // own resistance takes for that current and the 4 mA of the amplifier, less the
    // two volts the output keeps from its rail. i = 38 mA tanh((swing - 42 i) / 1.9 V).
    let (clips, books, highest) = run(3.6);
    let mut amps = 0.02f64;
    for _ in 0..60 {
        let swing = 4.5 - 1.5 * (amps + model.i_quiescent) - model.drop_high;
        amps = model.i_limit * ((swing - 42.0 * amps) / (model.rout * model.i_limit)).tanh();
    }
    close(amps, 0.0243, 0.01, "what it pushes through the speaker");
    close(highest, 42.0 * amps, 0.005, "the top of a wave that is cut off");
    assert!(books.inner_share == 0.0 && books.node_share < 1e-6 && books.unsettled == 0, "{books:?}");

    // And it is followed at the pace of the signal. The corners of the cut wave cost
    // some steps, taken back and made shorter; not a hundred times as many.
    assert!((800..2500).contains(&fits.steps), "a wave that fits took {} steps", fits.steps);
    assert!(clips.steps < 3 * fits.steps, "a wave that is cut off took {} steps, and one that fits {}", clips.steps, fits.steps);
    assert_eq!((fits.nonconverged, clips.nonconverged), (0, 0));
}

// What the two eighths of 0.1.20 found unchecked.

#[test]
fn a_mosfet_the_other_way_round_is_the_same_part() {
    let model = MosModel {
        n_channel: true,
        vth: 2.0,
        kp: 0.5,
        lambda: 0.02,
        cgs: 0.0,
        cgd: 0.0,
    };
    // The drain a volt below the source, and the gate five above the source: the drain is
    // the source now, the gate stands six above it, and the channel is a resistor.
    let (id, gm, gds) = model.eval(5.0, -1.0);
    close(id, -(0.5 * 3.5 * 1.02) - GMIN, 1e-12, "turned round, as a resistor");
    close(gm, -(0.5 * 1.0 * 1.02), 1e-12, "its gain turned round");
    close(gds, 0.5 * 1.0 * 1.02 + (0.5 * 3.0 * 1.02 + 0.5 * 3.5 * 0.02) + GMIN, 1e-12, "its slope turned round");
    // And saturated the other way: the gate three above the drain that is the source now.
    let (id, _, _) = model.eval(-1.0, -4.0);
    close(id, -(0.5 * 0.5 * 1.0 * 1.08) - GMIN * 4.0, 1e-12, "turned round, saturated");
    // Whatever stands on it, turned round it carries the same the other way.
    for (vgs, vds) in [(5.0, 1.0), (3.0, 0.4), (2.5, 3.0), (6.0, 3.5), (1.0, 2.0)] {
        let right = model.eval(vgs, vds).0;
        let round = model.eval(vgs - vds, -vds).0;
        close(round, -right, 1e-12, "the same part the other way");
        assert!(right > 0.0 && round < 0.0, "at {vgs} V and {vds} V it carries {right} A, and turned round {round} A");
    }
}

#[test]
fn a_mosfet_put_in_backwards_still_switches() {
    // A channel has no way round. With its drain and its source changed over, a gate that
    // stands high above the lower of the two opens it all the same.
    let carried = |backwards: bool| {
        let mut circuit = Circuit::new();
        let supply = circuit.node();
        let gate = circuit.node();
        let top = circuit.node();
        circuit.add(source(5.0), &[supply, GND]);
        circuit.add(source(5.0), &[gate, GND]);
        circuit.add(DeviceKind::Resistor { ohms: 100.0 }, &[supply, top]);
        let pins = if backwards { [GND, gate, top] } else { [top, gate, GND] };
        circuit.add(DeviceKind::Mosfet(MosModel::n_small_signal()), &pins);
        let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
        sim.run_until(2e-3, 100_000).unwrap();
        (5.0 - sim.node_voltage(top)) / 100.0
    };
    let (right, round) = (carried(false), carried(true));
    assert!(right > 0.04, "the right way round it carries {right} A");
    close(round, right, 1e-6, "backwards");
}

/// Five volts, a kilohm and a microfarad, run for twenty milliseconds at steps of a
/// millisecond at the most: long settled.
fn settled() -> Simulator {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let middle = circuit.node();
    circuit.add(source(5.0), &[top, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[top, middle]);
    circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[middle, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-3)).unwrap();
    sim.run_until(20e-3, 100_000).unwrap();
    sim
}

#[test]
fn a_longest_step_of_nothing_or_less_is_not_taken_for_one() {
    let mut sim = settled();
    for nonsense in [0.0, -1e-6, f64::NAN] {
        sim.set_dt_max(nonsense);
        sim.step().unwrap();
        assert!(sim.last_step() > 1e-4, "told to step {nonsense} s at the most, it steps {} s", sim.last_step());
    }
}

/// How many wires a circuit has is what a bundle for a second opinion names them by, and
/// what the look of a circuit is laid out from: the ground and every wire that was made.
#[test]
fn a_simulator_counts_the_wires_of_its_circuit() {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let middle = circuit.node();
    let far = circuit.node();
    circuit.add(source(5.0), &[top, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[top, middle]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[middle, far]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[far, GND]);
    let sim = Simulator::new(&circuit, options(1e-3)).unwrap();
    assert_eq!(sim.node_count(), far + 1, "the ground and three wires");
    assert_eq!(settled().node_count(), 3, "the ground and two wires");
}

/// What stands between the inputs of an amplifier that rests shows at its output as if it
/// had been put on its plus input: a follower gives it once, and an amplifier that makes
/// a hundred of its input the other way round gives it a hundred and one times.
#[test]
fn what_an_amplifier_has_between_its_inputs_shows_at_its_output() {
    let rests = |offset: f64, round_it: Option<(f64, f64)>| {
        let mut circuit = Circuit::new();
        let up = circuit.node();
        let down = circuit.node();
        let out = circuit.node();
        circuit.add(source(12.0), &[up, GND]);
        circuit.add(source(-12.0), &[down, GND]);
        let model = OpAmpModel { offset, ..OpAmpModel::lm741() };
        match round_it {
            // A follower with its plus input on the ground.
            None => {
                circuit.add(DeviceKind::OpAmp(model), &[GND, out, out, up, down]);
            }
            // An inverting amplifier whose input is on the ground too.
            Some((from, back)) => {
                let minus = circuit.node();
                circuit.add(DeviceKind::Resistor { ohms: from }, &[GND, minus]);
                circuit.add(DeviceKind::Resistor { ohms: back }, &[minus, out]);
                circuit.add(DeviceKind::OpAmp(model), &[GND, minus, out, up, down]);
            }
        }
        let mut sim = Simulator::new(&circuit, options(1e-5)).unwrap();
        sim.run_until(5e-3, 100_000).unwrap();
        sim.node_voltage(out)
    };
    // Nothing between the inputs: nothing at the output.
    assert!(rests(0.0, None).abs() < 1e-6);
    // A follower gives it once, less what a gain of two hundred thousand leaves.
    close(rests(2e-3, None), 2e-3, 2e-3, "a follower with 2 mV between its inputs");
    close(rests(-2e-3, None), -2e-3, 2e-3, "and with 2 mV the other way");
    // 1 kΩ and 100 kΩ round it: a hundred and one times a millivolt.
    close(rests(1e-3, Some((1000.0, 100_000.0))), 0.101, 2e-3, "a hundred and one times a millivolt");
    close(rests(-1e-3, Some((1000.0, 100_000.0))), -0.101, 2e-3, "and the other way");
}

#[test]
fn a_run_to_a_moment_that_is_reached_takes_no_step() {
    let mut sim = settled();
    let reached = sim.time();
    assert!(reached >= 20e-3);
    assert_eq!(sim.run_until(reached, 100_000).unwrap(), 0, "to where it stands");
    assert_eq!(sim.run_until(0.5 * reached, 100_000).unwrap(), 0, "to where it has been");
    // And where no step is allowed it takes none, however far it is asked to go.
    assert_eq!(sim.run_until(1.0, 0).unwrap(), 0, "with no step allowed");
    assert_eq!(sim.time(), reached);
    // One step further is one step.
    assert_eq!(sim.run_until(reached + 1e-9, 100_000).unwrap(), 1);
}

#[test]
fn a_coil_takes_its_current_in_a_handful_of_steps_and_rightly() {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let middle = circuit.node();
    circuit.add(source(5.0), &[top, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 10.0 }, &[top, middle]);
    circuit.add(
        DeviceKind::Inductor {
            henries: 0.01,
            series_ohms: 0.0,
        },
        &[middle, GND],
    );
    let mut sim = Simulator::new(&circuit, options(1e-3)).unwrap();
    let carried = |sim: &Simulator| (5.0 - sim.node_voltage(middle)) / 10.0;
    // Ten millihenries on ten ohms: a millisecond, as the capacitor above has.
    let risen = |seconds: f64| 0.5 * (1.0 - (-seconds / 1e-3).exp());
    sim.run_until(1e-3, 100_000).unwrap();
    close(carried(&sim), risen(sim.time()), 2e-3, "after one time constant");
    sim.run_until(5e-3, 100_000).unwrap();
    close(carried(&sim), risen(sim.time()), 2e-3, "after five");
    let stats = sim.stats();
    // A current is held to a thousandth as a voltage is: some tens of steps, not three.
    assert!((20..400).contains(&stats.steps), "it took {} steps", stats.steps);
    assert_eq!(stats.nonconverged, 0);
}

#[test]
fn a_number_that_ends_where_its_exponent_would_begin_is_still_read() {
    // Somebody is half way through typing 1e3. What stands there is a one, and nothing
    // that stops the program.
    assert_eq!(parse_si("1e"), Some(1.0));
    assert_eq!(parse_si("2e-"), Some(2.0));
    assert_eq!(parse_si("3E+"), Some(3.0));
    assert_eq!(parse_si("4.5e"), Some(4.5));
    // With its exponent it is read with it.
    assert_eq!(parse_si("1e3"), Some(1000.0));
    assert_eq!(parse_si("2e-3"), Some(0.002));
    assert_eq!(parse_si("5E+2"), Some(500.0));
}
