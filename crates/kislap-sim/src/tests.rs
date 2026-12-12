//! The solver checked against circuits whose answers are known in closed form.

use crate::device::{BjtModel, Circuit, DeviceKind, DiodeModel, MosModel, OpAmpModel, RegModel, Waveform, GND, VT};
use crate::sim::{Gauge, SimOptions, Simulator};
use std::f64::consts::TAU;

fn dc_source(volts: f64) -> DeviceKind {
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

fn assert_close(actual: f64, expected: f64, relative: f64, what: &str) {
    let error = (actual - expected).abs();
    assert!(
        error <= relative * expected.abs().max(1e-12),
        "{what}: got {actual}, expected {expected} (off by {:.3} %)",
        100.0 * error / expected.abs().max(1e-12)
    );
}

#[test]
fn voltage_divider() {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let middle = circuit.node();
    let source = circuit.add(dc_source(10.0), &[top, GND]);
    let upper = circuit.add(DeviceKind::Resistor { ohms: 3000.0 }, &[top, middle]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[middle, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-3)).unwrap();
    sim.run_until(5e-3, 1000).unwrap();
    assert_close(sim.node_voltage(middle), 2.5, 1e-9, "divider voltage");
    assert_close(sim.pin_current(upper, 0), 2.5e-3, 1e-9, "divider current");
    // The source delivers: current flows out of its positive pin. It also feeds the tiny
    // leakage (GMIN) that every node has to ground, about 10 pA here.
    assert_close(sim.pin_current(source, 0), -2.5e-3, 1e-7, "source current");
    assert_close(sim.heat_power(upper), 2.5e-3 * 7.5, 1e-9, "resistor heat");
}

#[test]
fn rc_charging_follows_the_exponential() {
    // 5 V into 1 kΩ and 1 µF: time constant 1 ms.
    let mut circuit = Circuit::new();
    let input = circuit.node();
    let output = circuit.node();
    circuit.add(dc_source(5.0), &[input, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[input, output]);
    let capacitor = circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[output, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();

    let mut worst: f64 = 0.0;
    while sim.time() < 5e-3 {
        sim.step().unwrap();
        let exact = 5.0 * (1.0 - (-sim.time() / 1e-3).exp());
        worst = worst.max((sim.node_voltage(output) - exact).abs());
    }
    assert!(worst < 5e-3, "worst error {worst} V");
    let exact_current = 5.0 / 1000.0 * (-sim.time() / 1e-3).exp();
    assert_close(sim.pin_current(capacitor, 0), exact_current, 0.02, "capacitor current");
    // Charge that went into the capacitor equals C * V.
    assert_close(
        sim.pin_charge(capacitor, 0),
        1e-6 * sim.node_voltage(output),
        0.01,
        "capacitor charge",
    );
}

#[test]
fn rl_current_rises_exponentially() {
    // 10 V into 100 Ω and 10 mH: time constant 100 µs.
    let mut circuit = Circuit::new();
    let input = circuit.node();
    let middle = circuit.node();
    circuit.add(dc_source(10.0), &[input, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 100.0 }, &[input, middle]);
    let inductor = circuit.add(
        DeviceKind::Inductor {
            henries: 10e-3,
            series_ohms: 0.0,
        },
        &[middle, GND],
    );
    let mut sim = Simulator::new(&circuit, options(1e-5)).unwrap();
    sim.run_until(150e-6, 100_000).unwrap();
    let exact = 0.1 * (1.0 - (-sim.time() / 100e-6).exp());
    assert_close(sim.pin_current(inductor, 0), exact, 2e-3, "inductor current");
}

#[test]
fn rc_low_pass_at_its_corner_frequency() {
    // 1 kΩ and 159.155 nF: corner at 1 kHz, where the output is 1/sqrt(2) of the input.
    let mut circuit = Circuit::new();
    let input = circuit.node();
    let output = circuit.node();
    circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Sine {
                offset: 0.0,
                amplitude: 1.0,
                freq: 1000.0,
                phase_deg: 0.0,
            },
            series_ohms: 0.0,
        },
        &[input, GND],
    );
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[input, output]);
    circuit.add(
        DeviceKind::Capacitor {
            farads: 1.0 / (TAU * 1000.0 * 1000.0),
        },
        &[output, GND],
    );
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    sim.run_until(10e-3, 1_000_000).unwrap();
    let mut peak: f64 = 0.0;
    while sim.time() < 12e-3 {
        sim.step().unwrap();
        peak = peak.max(sim.node_voltage(output).abs());
    }
    assert_close(peak, 1.0 / 2f64.sqrt(), 5e-3, "amplitude at the corner");
    // A linear circuit at a settled step size is factored only a handful of times.
    let stats = sim.stats();
    assert!(
        stats.factorizations < 40,
        "{} factorisations for {} steps",
        stats.factorizations,
        stats.steps
    );
}

#[test]
fn series_rlc_rings_at_its_natural_frequency() {
    // 10 mH, 100 nF, 20 Ω: damped ringing near 5.03 kHz.
    let (l, c, r) = (10e-3, 100e-9, 20.0);
    let mut circuit = Circuit::new();
    let input = circuit.node();
    let a = circuit.node();
    let output = circuit.node();
    circuit.add(dc_source(1.0), &[input, GND]);
    circuit.add(DeviceKind::Resistor { ohms: r }, &[input, a]);
    circuit.add(
        DeviceKind::Inductor {
            henries: l,
            series_ohms: 0.0,
        },
        &[a, output],
    );
    circuit.add(DeviceKind::Capacitor { farads: c }, &[output, GND]);
    let mut sim = Simulator::new(&circuit, options(2e-6)).unwrap();

    let damping = r / (2.0 * l);
    let omega = (1.0 / (l * c) - damping * damping).sqrt();
    let mut worst: f64 = 0.0;
    while sim.time() < 1e-3 {
        sim.step().unwrap();
        let t = sim.time();
        let exact = 1.0
            - (-damping * t).exp() * ((omega * t).cos() + damping / omega * (omega * t).sin());
        worst = worst.max((sim.node_voltage(output) - exact).abs());
    }
    assert!(worst < 0.01, "worst error {worst} V");
}

#[test]
fn square_wave_into_rc_matches_the_analytic_curve() {
    // A 0 to 5 V square wave at 100 Hz into 1 kΩ and 1 µF, looked at in its settled state.
    let mut circuit = Circuit::new();
    let input = circuit.node();
    let output = circuit.node();
    circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Square {
                offset: 2.5,
                amplitude: 2.5,
                freq: 100.0,
                duty: 0.5,
            },
            series_ohms: 0.0,
        },
        &[input, GND],
    );
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[input, output]);
    circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[output, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    // Half a period is five time constants, so each half settles almost completely.
    sim.run_until(0.0425, 1_000_000).unwrap();
    // 2.5 ms into a high half-period that started at 40 ms from about 5 * exp(-5) volts.
    let start = 5.0 * (-5.0f64).exp() / (1.0 + (-5.0f64).exp());
    let elapsed = sim.time() - 0.04;
    let exact = 5.0 + (start - 5.0) * (-elapsed / 1e-3).exp();
    assert_close(sim.node_voltage(output), exact, 0.01, "output during the high half");
}

#[test]
fn diode_and_resistor_operating_point() {
    let model = DiodeModel::signal();
    let mut circuit = Circuit::new();
    let supply = circuit.node();
    let anode = circuit.node();
    circuit.add(dc_source(5.0), &[supply, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[supply, anode]);
    let diode = circuit.add(DeviceKind::Diode(model), &[anode, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-3)).unwrap();
    sim.run_until(3e-3, 1000).unwrap();

    // The same operating point by bisection on the load line.
    let (mut low, mut high) = (0.0, 5.0);
    for _ in 0..80 {
        let middle = 0.5 * (low + high);
        if model.eval(middle).0 < (5.0 - middle) / 1000.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    assert_close(sim.node_voltage(anode), low, 1e-5, "diode voltage");
    assert!((0.55..0.75).contains(&low), "a silicon diode drops {low} V");
    assert_close(sim.pin_current(diode, 0), (5.0 - low) / 1000.0, 1e-5, "diode current");
}

#[test]
fn led_with_series_resistor() {
    let mut circuit = Circuit::new();
    let supply = circuit.node();
    let anode = circuit.node();
    circuit.add(dc_source(5.0), &[supply, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 330.0 }, &[supply, anode]);
    let led = circuit.add(DeviceKind::Diode(DiodeModel::led(1.9)), &[anode, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-3)).unwrap();
    sim.run_until(3e-3, 1000).unwrap();
    let current = sim.pin_current(led, 0);
    // (5 V - about 1.85 V) / 330 Ω.
    assert!((0.0090..0.0100).contains(&current), "LED current {current} A");
}

#[test]
fn half_wave_rectifier_charges_to_the_peak() {
    let mut circuit = Circuit::new();
    let input = circuit.node();
    let output = circuit.node();
    circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Sine {
                offset: 0.0,
                amplitude: 10.0,
                freq: 60.0,
                phase_deg: 0.0,
            },
            series_ohms: 1.0,
        },
        &[input, GND],
    );
    circuit.add(DeviceKind::Diode(DiodeModel::rectifier()), &[input, output]);
    circuit.add(DeviceKind::Capacitor { farads: 470e-6 }, &[output, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[output, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    sim.run_until(0.1, 1_000_000).unwrap();
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    while sim.time() < 0.1 + 1.0 / 60.0 {
        sim.step().unwrap();
        low = low.min(sim.node_voltage(output));
        high = high.max(sim.node_voltage(output));
    }
    assert!((8.9..9.6).contains(&high), "peak output {high} V");
    // Ripple of about I / (f C) = 9.2 mA / (60 Hz * 470 µF) = 0.33 V, less the charging time.
    let ripple = high - low;
    assert!((0.2..0.36).contains(&ripple), "ripple {ripple} V");
    assert_eq!(sim.stats().nonconverged, 0);
}

#[test]
fn npn_switch_saturates() {
    let mut circuit = Circuit::new();
    let supply = circuit.node();
    let base = circuit.node();
    let collector = circuit.node();
    circuit.add(dc_source(5.0), &[supply, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[supply, base]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[supply, collector]);
    let transistor = circuit.add(
        DeviceKind::Bjt(BjtModel::npn_small_signal()),
        &[collector, base, GND],
    );
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    sim.run_until(2e-3, 100_000).unwrap();
    let vce = sim.node_voltage(collector);
    let vbe = sim.node_voltage(base);
    assert!((0.0..0.25).contains(&vce), "saturation voltage {vce} V");
    assert!((0.6..0.8).contains(&vbe), "base-emitter voltage {vbe} V");
    assert_close(sim.pin_current(transistor, 0), (5.0 - vce) / 1000.0, 1e-3, "collector current");
    // Kirchhoff's current law for the transistor itself.
    let sum: f64 = (0..3).map(|pin| sim.pin_current(transistor, pin)).sum();
    assert!(sum.abs() < 1e-9, "pin currents sum to {sum} A");
}

#[test]
fn pnp_mirrors_the_npn() {
    let mut circuit = Circuit::new();
    let supply = circuit.node();
    let base = circuit.node();
    let collector = circuit.node();
    circuit.add(dc_source(5.0), &[supply, GND]);
    // Emitter on the supply, base pulled down, load from collector to ground.
    circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[base, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[collector, GND]);
    circuit.add(
        DeviceKind::Bjt(BjtModel::pnp_small_signal()),
        &[collector, base, supply],
    );
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    sim.run_until(2e-3, 100_000).unwrap();
    let load = sim.node_voltage(collector);
    assert!((4.75..5.0).contains(&load), "load voltage {load} V");
}

#[test]
fn astable_multivibrator_oscillates_at_the_textbook_period() {
    let (vcc, rb, c) = (9.0, 47_000.0, 10e-9);
    let mut circuit = Circuit::new();
    let supply = circuit.node();
    let c1 = circuit.node();
    let b1 = circuit.node();
    let c2 = circuit.node();
    let b2 = circuit.node();
    circuit.add(dc_source(vcc), &[supply, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[supply, c1]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[supply, c2]);
    circuit.add(DeviceKind::Resistor { ohms: rb }, &[supply, b1]);
    circuit.add(DeviceKind::Resistor { ohms: rb }, &[supply, b2]);
    circuit.add(DeviceKind::Capacitor { farads: c }, &[c1, b2]);
    circuit.add(DeviceKind::Capacitor { farads: c }, &[c2, b1]);
    let model = BjtModel::npn_small_signal();
    // No two real transistors are alike; the difference is what starts the oscillation.
    let other = BjtModel {
        is: model.is * 1.05,
        ..model
    };
    circuit.add(DeviceKind::Bjt(model), &[c1, b1, GND]);
    circuit.add(DeviceKind::Bjt(other), &[c2, b2, GND]);

    let mut sim = Simulator::new(&circuit, options(2e-5)).unwrap();
    let mut rises: Vec<f64> = Vec::new();
    let mut was_high = false;
    while sim.time() < 8e-3 {
        sim.step().unwrap();
        let high = sim.node_voltage(c1) > 0.5 * vcc;
        if high && !was_high {
            rises.push(sim.time());
        }
        was_high = high;
    }
    assert!(rises.len() >= 6, "only {} cycles in 8 ms", rises.len());
    let period = (rises[rises.len() - 1] - rises[2]) / (rises.len() - 3) as f64;
    // Each half: the base rises from (0.7 - Vcc) towards Vcc and switches at about 0.7 V.
    let vbe = 0.68;
    let half = rb * c * ((2.0 * vcc - vbe - 0.1) / (vcc - vbe)).ln();
    assert_close(period, 2.0 * half, 0.05, "oscillation period");
    assert_eq!(sim.stats().nonconverged, 0, "{:?}", sim.stats());
}

#[test]
fn mosfet_switch_turns_on_and_off() {
    let build = |gate_volts: f64| {
        let mut circuit = Circuit::new();
        let supply = circuit.node();
        let gate = circuit.node();
        let drain = circuit.node();
        circuit.add(dc_source(12.0), &[supply, GND]);
        circuit.add(dc_source(gate_volts), &[gate, GND]);
        circuit.add(DeviceKind::Resistor { ohms: 100.0 }, &[supply, drain]);
        circuit.add(
            DeviceKind::Mosfet(MosModel::n_small_signal()),
            &[drain, gate, GND],
        );
        let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
        sim.run_until(1e-3, 100_000).unwrap();
        sim.node_voltage(drain)
    };
    let off = build(0.0);
    let on = build(5.0);
    assert!(off > 11.99, "drain when off: {off} V");
    // On resistance 1 / (kp * (5 - 1.6)) = 1.55 Ω against a 100 Ω load.
    assert!((0.1..0.3).contains(&on), "drain when on: {on} V");
}

fn inverting_amplifier(input_volts: f64) -> (Simulator, usize) {
    let mut circuit = Circuit::new();
    let plus = circuit.node();
    let minus = circuit.node();
    let input = circuit.node();
    let summing = circuit.node();
    let output = circuit.node();
    circuit.add(dc_source(15.0), &[plus, GND]);
    circuit.add(dc_source(-15.0), &[minus, GND]);
    circuit.add(dc_source(input_volts), &[input, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[input, summing]);
    circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[summing, output]);
    circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[output, GND]);
    circuit.add(
        DeviceKind::OpAmp(OpAmpModel::lm741()),
        &[GND, summing, output, plus, minus],
    );
    let sim = Simulator::new(&circuit, options(1e-5)).unwrap();
    (sim, output)
}

#[test]
fn inverting_amplifier_has_gain_of_minus_ten() {
    let (mut sim, output) = inverting_amplifier(0.1);
    sim.run_until(2e-3, 1_000_000).unwrap();
    assert_close(sim.node_voltage(output), -1.0, 2e-3, "amplifier output");
    assert_eq!(sim.stats().nonconverged, 0, "{:?}", sim.stats());
}

#[test]
fn amplifier_output_stops_short_of_the_rail() {
    let (mut sim, output) = inverting_amplifier(2.0);
    sim.run_until(2e-3, 1_000_000).unwrap();
    // A 741 gets within about 1.5 V of its 15 V supply.
    assert_close(sim.node_voltage(output), -13.5, 0.02, "saturated output");
}

/// An op-amp that is driven all the way stops where its sheet says, however fast it is. The
/// one conductance that held every op-amp at its swing gave way by 30 mV for each volt a
/// microsecond of slew rate: an LM318 went 1.2 V further than the 2 V short of the rail it
/// is good for, and one that reaches its rails went past its own supply.
#[test]
fn a_fast_amplifier_stops_where_a_slow_one_does() {
    for (slew, short) in [(0.5e6, 1.5), (13e6, 1.5), (70e6, 2.0), (3e6, 0.03)] {
        let model = OpAmpModel {
            slew,
            drop_high: short,
            drop_low: short,
            ..OpAmpModel::lm741()
        };
        for way in [1.0, -1.0] {
            let mut circuit = Circuit::new();
            let plus = circuit.node();
            let minus = circuit.node();
            let input = circuit.node();
            let output = circuit.node();
            circuit.add(dc_source(12.0), &[plus, GND]);
            circuit.add(dc_source(-12.0), &[minus, GND]);
            circuit.add(dc_source(0.5 * way), &[input, GND]);
            circuit.add(DeviceKind::Resistor { ohms: 1e6 }, &[output, GND]);
            circuit.add(DeviceKind::OpAmp(model), &[input, GND, output, plus, minus]);
            let mut sim = Simulator::new(&circuit, options(1e-6)).unwrap();
            sim.run_until(2e-3, 1_000_000).unwrap();
            let out = sim.node_voltage(output);
            assert!((out - way * (12.0 - short)).abs() < 5e-3, "{slew} V/s, {short} V short of the rail: it stops at {out} V");
            assert!(out.abs() <= 12.0, "it is at {out} V on a supply of 12 V");
            assert_eq!(sim.stats().nonconverged, 0, "{:?}", sim.stats());
        }
    }
}

#[test]
fn amplifier_slews_at_its_rated_speed() {
    // A follower given a 5 V step moves at 0.5 V/µs, however large the step.
    let mut circuit = Circuit::new();
    let plus = circuit.node();
    let minus = circuit.node();
    let input = circuit.node();
    let output = circuit.node();
    circuit.add(dc_source(15.0), &[plus, GND]);
    circuit.add(dc_source(-15.0), &[minus, GND]);
    circuit.add(dc_source(5.0), &[input, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[output, GND]);
    circuit.add(
        DeviceKind::OpAmp(OpAmpModel::lm741()),
        &[input, output, output, plus, minus],
    );
    let mut sim = Simulator::new(&circuit, options(1e-7)).unwrap();
    sim.run_until(2e-6, 1_000_000).unwrap();
    let (t1, v1) = (sim.time(), sim.node_voltage(output));
    sim.run_until(6e-6, 1_000_000).unwrap();
    let (t2, v2) = (sim.time(), sim.node_voltage(output));
    assert_close((v2 - v1) / (t2 - t1), 0.5e6, 0.05, "slew rate");
    sim.run_until(40e-6, 1_000_000).unwrap();
    assert_close(sim.node_voltage(output), 5.0, 2e-3, "settled follower output");
}

/// How closely a step is judged at a voltage that is stored where no capacitor of the
/// circuit stands (the node inside an amplifier) goes by its share: a thousandth of what
/// stands there. So an amplifier whose output rises a hundred times as high is followed in
/// about as many steps. With the share turned upside down, a thousandth divided by what
/// stands there, the high rise took 59 steps where it takes 26, and the low one 12 where it
/// takes 22. No test said so: both came to rest at the right place.
#[test]
fn a_rise_a_hundred_times_as_high_is_followed_in_about_as_many_steps() {
    // An amplifier that makes a thousand and one of what it is given. A 741 has 1 MHz to
    // share out, so its output follows in 0.16 ms, and never as fast as it can slew.
    let steps_of_a_rise = |volts_in: f64| {
        let mut circuit = Circuit::new();
        let plus = circuit.node();
        let minus = circuit.node();
        let input = circuit.node();
        let feedback = circuit.node();
        let output = circuit.node();
        circuit.add(dc_source(15.0), &[plus, GND]);
        circuit.add(dc_source(-15.0), &[minus, GND]);
        circuit.add(dc_source(volts_in), &[input, GND]);
        circuit.add(DeviceKind::Resistor { ohms: 100.0 }, &[feedback, GND]);
        circuit.add(DeviceKind::Resistor { ohms: 100_000.0 }, &[output, feedback]);
        circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[output, GND]);
        circuit.add(
            DeviceKind::OpAmp(OpAmpModel::lm741()),
            &[input, feedback, output, plus, minus],
        );
        let mut sim = Simulator::new(&circuit, options(1e-3)).unwrap();
        sim.run_until(3e-3, 10_000).unwrap();
        assert_eq!(sim.stats().nonconverged, 0, "{:?}", sim.stats());
        // With a gain of 200 000 to spend it makes 1001 / (1 + 1001 / 200 000) of its input.
        assert_close(sim.node_voltage(output) / volts_in, 996.0, 1e-3, "what the amplifier makes of its input");
        sim.stats().steps
    };
    let (low, high) = (steps_of_a_rise(1e-4), steps_of_a_rise(1e-2));
    assert!(low >= 10 && high >= 10, "a rise in {low} and in {high} steps is not followed at all");
    assert!(
        high <= 2 * low && low <= 2 * high,
        "a rise to 0.1 V took {low} steps and one to 10 V took {high}"
    );
}

#[test]
fn parameters_can_change_while_running() {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let middle = circuit.node();
    circuit.add(dc_source(10.0), &[top, GND]);
    let switch = circuit.add(
        DeviceKind::Switch {
            closed: false,
            on_ohms: 0.01,
            off_ohms: 1e9,
        },
        &[top, middle],
    );
    let load = circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[middle, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    sim.run_until(1e-3, 1000).unwrap();
    assert!(sim.node_voltage(middle) < 1e-4);

    sim.update_device(
        switch,
        DeviceKind::Switch {
            closed: true,
            on_ohms: 0.01,
            off_ohms: 1e9,
        },
    )
    .unwrap();
    sim.run_until(2e-3, 1000).unwrap();
    assert_close(sim.node_voltage(middle), 10.0, 1e-4, "voltage with the switch closed");

    sim.update_device(load, DeviceKind::Resistor { ohms: 500.0 }).unwrap();
    sim.run_until(3e-3, 1000).unwrap();
    assert_close(sim.pin_current(load, 0), 0.02, 1e-4, "current after halving the load");
    assert!(sim.update_device(load, DeviceKind::Capacitor { farads: 1e-6 }).is_err());
}

#[test]
fn a_shorted_battery_delivers_its_short_circuit_current() {
    // A 9 V battery with 1.5 Ω inside, shorted by a wire: both pins on one node.
    let mut circuit = Circuit::new();
    let battery = circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Dc(9.0),
            series_ohms: 1.5,
        },
        &[GND, GND],
    );
    let mut sim = Simulator::new(&circuit, options(1e-3)).unwrap();
    sim.run_until(2e-3, 100).unwrap();
    assert_close(sim.pin_current(battery, 0).abs(), 6.0, 1e-9, "short-circuit current");
    assert_close(sim.heat_power(battery), 54.0, 1e-9, "heat inside the battery");
}

#[test]
fn contradicting_ideal_sources_are_reported() {
    let mut circuit = Circuit::new();
    let node = circuit.node();
    circuit.add(dc_source(5.0), &[node, GND]);
    circuit.add(dc_source(3.0), &[node, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-3)).unwrap();
    assert!(sim.step().is_err());
}

#[test]
fn thermal_voltage_is_room_temperature() {
    assert!((VT - 0.025852).abs() < 1e-6);
}

#[test]
fn a_reflective_sensor_passes_current_as_light_comes_back() {
    use crate::device::OptoModel;
    // 5 V; the LED through 220 Ω; the transistor from 5 V through 10 kΩ to ground.
    let build = |transfer: f64| {
        let mut circuit = Circuit::new();
        let supply = circuit.node();
        let anode = circuit.node();
        let collector = circuit.node();
        circuit.add(
            DeviceKind::VoltageSource {
                wave: Waveform::Dc(5.0),
                series_ohms: 0.0,
            },
            &[supply, GND],
        );
        circuit.add(DeviceKind::Resistor { ohms: 220.0 }, &[supply, anode]);
        circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[supply, collector]);
        let sensor = circuit.add(
            DeviceKind::Opto(OptoModel {
                led: DiodeModel::led(1.2),
                transfer,
            }),
            &[anode, GND, collector, GND],
        );
        let mut simulator = Simulator::new(&circuit, SimOptions::default()).unwrap();
        simulator.run_until(1e-3, 100_000).unwrap();
        (
            simulator.pin_current(sensor, 0),
            simulator.pin_current(sensor, 2),
            simulator.node_voltage(collector),
        )
    };
    // Nothing in front: the LED is lit, nothing comes back, the collector stays at the supply.
    let (led, light, collector) = build(0.0);
    assert!((led - 0.0173).abs() < 0.0015, "{led}");
    assert!(light.abs() < 1e-7 && (collector - 5.0).abs() < 1e-3, "{light} {collector}");
    // A little comes back: 0.1 mA through 10 kΩ takes a volt off.
    let (led, light, collector) = build(0.1e-3 / led);
    assert!((light - 0.1e-3).abs() < 2e-6 && (collector - 4.0).abs() < 0.03, "{led} {light} {collector}");
    // A white card close by: more would flow than the resistor allows, and the transistor
    // is switched hard on.
    let (_, light, collector) = build(0.1);
    assert!(collector < 0.2 && (light - 0.49e-3).abs() < 0.02e-3, "{light} {collector}");
}

#[test]
fn a_step_is_cut_to_end_where_it_is_told_to_stop() {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let source = circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Dc(1.0),
            series_ohms: 100.0,
        },
        &[top, GND],
    );
    circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[top, GND]);
    let mut simulator = Simulator::new(&circuit, SimOptions::default()).unwrap();
    for stop in [0.37e-3, 1.0e-3, 1.000_001e-3] {
        simulator.set_stop(Some(stop));
        while simulator.time() < stop {
            simulator.step().unwrap();
            assert!(simulator.time() <= stop * (1.0 + 1e-12), "{} past {stop}", simulator.time());
        }
        assert!((simulator.time() - stop).abs() < 1e-12);
        // What drives the circuit changes exactly there, as a pin of a microcontroller does.
        let volts = if simulator.node_voltage(top) > 0.5 { 0.0 } else { 1.0 };
        simulator
            .update_device(
                source,
                DeviceKind::VoltageSource {
                    wave: Waveform::Dc(volts),
                    series_ohms: 100.0,
                },
            )
            .unwrap();
    }
}

/// A regulator between a source and a load: what is at its output, what it takes in, and
/// the heat it gives off.
fn regulated(model: RegModel, source_volts: f64, load_ohms: f64) -> (f64, f64, f64) {
    let mut circuit = Circuit::new();
    let input = circuit.node();
    let output = circuit.node();
    let source = circuit.add(dc_source(source_volts), &[input, GND]);
    let regulator = circuit.add(DeviceKind::Regulator(model), &[input, output, GND, input]);
    circuit.add(DeviceKind::Resistor { ohms: load_ohms }, &[output, GND]);
    circuit.add(DeviceKind::Capacitor { farads: 10e-6 }, &[output, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    sim.run_until(20e-3, 1_000_000).unwrap();
    assert_eq!(sim.stats().nonconverged, 0);
    (sim.node_voltage(output), -sim.pin_current(source, 0), sim.heat_power(regulator))
}

#[test]
fn a_regulator_holds_its_voltage_whatever_it_is_given_above_it() {
    let model = RegModel::fixed(5.0);
    for source in [7.5, 9.0, 12.0, 24.0] {
        let (out, drawn, heat) = regulated(model, source, 100.0);
        assert!((out - 5.0).abs() < 0.02, "{source} V in gives {out} V out");
        // What the load takes, and the 5 mA it needs for itself.
        assert_close(drawn, 0.05 + 5e-3, 0.02, "current drawn");
        // The volts it takes away, times the current, are heat.
        assert_close(heat, (source - out) * 0.05 + source * 5e-3, 0.03, "heat");
    }
    // The load changes from next to nothing to an ampere: the output moves by the ampere
    // times its 20 milliohms.
    let (light, ..) = regulated(model, 9.0, 5000.0);
    let (heavy, ..) = regulated(model, 9.0, 5.0);
    assert!(light > heavy && light - heavy < 0.04, "{light} V and {heavy} V");
}

#[test]
fn a_regulator_without_headroom_drops_out_and_one_overloaded_limits() {
    let model = RegModel::fixed(5.0);
    // 6 V in: it needs two volts for itself, and four are left.
    let (out, ..) = regulated(model, 6.0, 100.0);
    assert!((out - 4.0).abs() < 0.08, "{out} V");
    // Nothing in, nothing out; and less than nothing in, nothing out either.
    let (out, drawn, _) = regulated(model, 0.0, 100.0);
    assert!(out.abs() < 1e-3 && drawn.abs() < 1e-4, "{out} V, {drawn} A");
    let (out, drawn, _) = regulated(model, -9.0, 100.0);
    assert!(out.abs() < 1e-3 && drawn.abs() < 1e-4, "{out} V, {drawn} A");
    // One ohm asks for five amperes: it gives its ampere and a half, and the voltage falls.
    let (out, drawn, _) = regulated(model, 9.0, 1.0);
    assert!((out - 1.5).abs() < 0.03 && (drawn - 1.505).abs() < 0.03, "{out} V, {drawn} A");
}

/// A regulator that is fed through next to nothing: a switch that stands open before it, a
/// battery that was taken out with only the leak of something else left. Nothing comes
/// out, and the solver finds that at once. What the regulator takes for itself begins at
/// nothing and is all there a volt above it, and below nothing it takes nothing at all:
/// two stretches on which its current does not change with the voltage, with a corner
/// between them. A guess on the lower one leapt hundreds of volts up, to the upper one,
/// and from there millions of volts down again.
#[test]
fn a_regulator_fed_through_next_to_nothing_gives_nothing_and_is_solved() {
    for ohms in [1e5, 1e7, 1e8, 4e10] {
        for volts in [12.0, -12.0] {
            let mut circuit = Circuit::new();
            let fed = circuit.node();
            let input = circuit.node();
            let output = circuit.node();
            circuit.add(dc_source(volts), &[fed, GND]);
            circuit.add(DeviceKind::Resistor { ohms }, &[fed, input]);
            circuit.add(DeviceKind::Regulator(RegModel::fixed(5.0)), &[input, output, GND, input]);
            circuit.add(DeviceKind::Resistor { ohms: 100.0 }, &[output, GND]);
            circuit.add(DeviceKind::Capacitor { farads: 10e-6 }, &[output, GND]);
            let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
            sim.run_until(20e-3, 1_000_000).unwrap();
            let (at_input, at_output) = (sim.node_voltage(input), sim.node_voltage(output));
            assert_eq!(sim.stats().nonconverged, 0, "{volts} V through {ohms} Ω: {at_input} V at its input");
            // What gets through is what the resistor lets through: far less than it needs.
            assert!(at_input.abs() <= volts.abs() && at_output.abs() < 1e-3, "{volts} V through {ohms} Ω: {at_input} V in, {at_output} V out");
            if volts > 0.0 {
                assert!(at_input < 0.1, "{volts} V through {ohms} Ω leaves {at_input} V at its input");
            }
        }
    }
}

/// The same with a source that moves, up through nothing and down through it again, and
/// with resistors from one a regulator does not notice to one that lets nothing through.
/// There is nothing in the circuit that stores, so at every moment the answer is the one
/// the equations of the regulator give by themselves, found here by halving alone.
#[test]
fn a_regulator_fed_through_a_resistor_follows_a_source_that_moves() {
    let model = RegModel::fixed(5.0);
    let load = 100.0;
    // What is at its output for what is at its input, and from that what is at its input
    // for what the source stands at: both by halving, with nothing of Newton's in it.
    let out_for = |vi: f64| {
        let (mut low, mut high) = (-1.0, model.volts + 1.0);
        for _ in 0..100 {
            let middle = 0.5 * (low + high);
            if model.eval(vi, middle, vi).pass - middle / load > 0.0 {
                low = middle;
            } else {
                high = middle;
            }
        }
        0.5 * (low + high)
    };
    let by_halving = |source: f64, ohms: f64| {
        let (mut low, mut high) = (source.min(0.0) - 1.0, source.max(0.0) + 1.0);
        for _ in 0..100 {
            let middle = 0.5 * (low + high);
            let at = model.eval(middle, out_for(middle), middle);
            if at.pass + at.own - (source - middle) / ohms > 0.0 {
                high = middle;
            } else {
                low = middle;
            }
        }
        let vi = 0.5 * (low + high);
        (vi, out_for(vi))
    };
    let waves = [
        Waveform::Sine {
            offset: 0.0,
            amplitude: 12.0,
            freq: 50.0,
            phase_deg: 0.0,
        },
        Waveform::Triangle {
            offset: 3.0,
            amplitude: 9.0,
            freq: 50.0,
        },
        Waveform::Sine {
            offset: 0.5,
            amplitude: 1.0,
            freq: 200.0,
            phase_deg: 90.0,
        },
    ];
    for ohms in [0.5, 47.0, 470.0, 1e3, 1e4, 1e6, 1e9] {
        for wave in waves {
            let mut circuit = Circuit::new();
            let fed = circuit.node();
            let input = circuit.node();
            let output = circuit.node();
            circuit.add(DeviceKind::VoltageSource { wave, series_ohms: 0.0 }, &[fed, GND]);
            circuit.add(DeviceKind::Resistor { ohms }, &[fed, input]);
            circuit.add(DeviceKind::Regulator(model), &[input, output, GND, input]);
            circuit.add(DeviceKind::Resistor { ohms: load }, &[output, GND]);
            let mut sim = Simulator::new(&circuit, options(2e-4)).unwrap();
            let mut worst: f64 = 0.0;
            while sim.time() < 45e-3 {
                sim.step().unwrap();
                let source = wave.value(sim.time());
                let (vi, vo) = by_halving(source, ohms);
                let (found_in, found_out) = (sim.node_voltage(input), sim.node_voltage(output));
                let off = (found_in - vi).abs().max((found_out - vo).abs());
                assert!(
                    off < 2e-3 + 2e-3 * vi.abs(),
                    "{ohms} Ω, source at {source} V: {found_in} V in and {found_out} V out, for {vi} V and {vo} V"
                );
                worst = worst.max(off);
            }
            assert_eq!(sim.stats().nonconverged, 0, "{ohms} Ω, {wave:?}: off by {worst} V at most");
            // And it did not get there by steps of next to nothing.
            assert!(sim.stats().steps < 40_000, "{ohms} Ω, {wave:?}: {:?}", sim.stats());
        }
    }
}

#[test]
fn an_adjustable_regulator_is_set_by_two_resistors() {
    // An LM317 with 240 Ω from its output to its adjust leg and 720 Ω from there to ground:
    // 1.25 V x (1 + 720 / 240), and the 50 µA of the adjust leg through the 720 Ω.
    let model = RegModel {
        volts: 1.25,
        quiescent: 50e-6,
        ..RegModel::fixed(1.25)
    };
    let mut circuit = Circuit::new();
    let input = circuit.node();
    let output = circuit.node();
    let adjust = circuit.node();
    circuit.add(dc_source(12.0), &[input, GND]);
    circuit.add(DeviceKind::Regulator(model), &[input, output, adjust, input]);
    circuit.add(DeviceKind::Resistor { ohms: 240.0 }, &[output, adjust]);
    circuit.add(DeviceKind::Resistor { ohms: 720.0 }, &[adjust, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    sim.run_until(5e-3, 100_000).unwrap();
    assert_close(sim.node_voltage(output), 1.25 * 4.0 + 50e-6 * 720.0, 2e-3, "output of an LM317");
    assert_close(sim.node_voltage(output) - sim.node_voltage(adjust), 1.25, 2e-3, "its reference");
}

#[test]
fn a_negative_regulator_is_the_same_turned_round() {
    let model = RegModel {
        negative: true,
        ..RegModel::fixed(5.0)
    };
    let mut circuit = Circuit::new();
    let input = circuit.node();
    let output = circuit.node();
    let source = circuit.add(dc_source(-9.0), &[input, GND]);
    let regulator = circuit.add(DeviceKind::Regulator(model), &[input, output, GND, input]);
    circuit.add(DeviceKind::Resistor { ohms: 100.0 }, &[output, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    sim.run_until(5e-3, 100_000).unwrap();
    assert!((sim.node_voltage(output) + 5.0).abs() < 0.02, "{} V", sim.node_voltage(output));
    // The current goes the other way: out of the load, through the regulator, into the source.
    assert_close(sim.pin_current(source, 0), 0.055, 0.02, "current into the source");
    assert_close(sim.pin_current(regulator, 1), 0.05, 0.02, "current into its output leg");
    assert!(sim.heat_power(regulator) > 0.19);
}

#[test]
fn a_regulator_is_switched_by_its_enable_leg() {
    let model = RegModel {
        volts: 3.3,
        dropout: 0.25,
        limit: 0.6,
        quiescent: 55e-6,
        enable: 1.2,
        ..RegModel::fixed(3.3)
    };
    for (enable_volts, on) in [(0.0, false), (0.4, false), (3.3, true), (5.0, true)] {
        let mut circuit = Circuit::new();
        let input = circuit.node();
        let output = circuit.node();
        let enable = circuit.node();
        circuit.add(dc_source(5.0), &[input, GND]);
        circuit.add(dc_source(enable_volts), &[enable, GND]);
        circuit.add(DeviceKind::Regulator(model), &[input, output, GND, enable]);
        circuit.add(DeviceKind::Resistor { ohms: 33.0 }, &[output, GND]);
        let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
        sim.run_until(5e-3, 100_000).unwrap();
        let out = sim.node_voltage(output);
        if on {
            assert!((out - 3.3).abs() < 0.02, "enable at {enable_volts} V: {out} V");
        } else {
            assert!(out.abs() < 1e-3, "enable at {enable_volts} V: {out} V");
        }
    }
}

#[test]
fn a_coupling_steps_the_voltage_down_and_the_current_up() {
    // Ten turns to one, 100 V peak at 60 Hz on the first winding, 10 Ω on the second.
    let mut circuit = Circuit::new();
    let first = circuit.node();
    let second = circuit.node();
    let source = circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Sine {
                offset: 0.0,
                amplitude: 100.0,
                freq: 60.0,
                phase_deg: 0.0,
            },
            series_ohms: 0.0,
        },
        &[first, GND],
    );
    let coupling = circuit.add(DeviceKind::Coupling { ratio: 10.0 }, &[first, GND, second, GND]);
    let load = circuit.add(DeviceKind::Resistor { ohms: 10.0 }, &[second, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    let (mut peak_volts, mut peak_first, mut peak_second) = (0.0f64, 0.0f64, 0.0f64);
    while sim.time() < 1.0 / 60.0 {
        sim.step().unwrap();
        peak_volts = peak_volts.max(sim.node_voltage(second));
        peak_first = peak_first.max(-sim.pin_current(source, 0));
        peak_second = peak_second.max(sim.pin_current(load, 0));
        // At every moment the two windings agree, and what goes in comes out.
        assert!((sim.node_voltage(first) - 10.0 * sim.node_voltage(second)).abs() < 1e-6);
        assert!((sim.pin_current(coupling, 2) + 10.0 * sim.pin_current(coupling, 0)).abs() < 1e-9);
    }
    assert_close(peak_volts, 10.0, 2e-3, "voltage of the second winding");
    assert_close(peak_second, 1.0, 2e-3, "current of the second winding");
    assert_close(peak_first, 0.1, 2e-3, "current of the first winding");
    assert_eq!(sim.heat_power(coupling), 0.0);
}

#[test]
fn a_transformer_with_its_core_passes_no_steady_current_across() {
    // The coupling, with what magnetises its core across the first winding and the wire of
    // that winding before it: a battery on the first winding shows on the second for a
    // moment only.
    let mut circuit = Circuit::new();
    let input = circuit.node();
    let inner = circuit.node();
    let second = circuit.node();
    circuit.add(dc_source(9.0), &[input, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 100.0 }, &[input, inner]);
    circuit.add(
        DeviceKind::Inductor {
            henries: 1.0,
            series_ohms: 0.0,
        },
        &[inner, GND],
    );
    circuit.add(DeviceKind::Coupling { ratio: 10.0 }, &[inner, GND, second, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[second, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    sim.run_until(0.2e-3, 100_000).unwrap();
    assert!(sim.node_voltage(second) > 0.5, "{} V at first", sim.node_voltage(second));
    // The core's time is 1 H over the 100 Ω: after ten of them nothing is left.
    sim.run_until(0.1, 1_000_000).unwrap();
    assert!(sim.node_voltage(second).abs() < 1e-3, "{} V at the end", sim.node_voltage(second));
}

#[test]
fn a_phototransistor_given_more_light_than_its_resistor_lets_through_settles() {
    // 11.5 mA of light current against a resistor that lets 1.2 mA through: the transistor
    // is saturated, a few hundredths of a volt across it. The solver once leapt between
    // "all of it" and "all of it backwards" and never landed between them.
    let mut circuit = Circuit::new();
    let (anode, collector, supply) = (circuit.node(), circuit.node(), circuit.node());
    circuit.add(dc_source(5.0), &[anode, GND]);
    circuit.add(dc_source(12.0), &[supply, GND]);
    let led = circuit.node();
    circuit.add(DeviceKind::Resistor { ohms: 330.0 }, &[anode, led]);
    circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[supply, collector]);
    let opto = circuit.add(
        DeviceKind::Opto(crate::device::OptoModel {
            led: DiodeModel::led(1.2),
            transfer: 1.0,
        }),
        &[led, GND, collector, GND],
    );
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    sim.run_until(2e-3, 10_000).unwrap();
    assert_eq!(sim.stats().nonconverged, 0);
    assert!(sim.node_voltage(collector) > 0.0 && sim.node_voltage(collector) < 0.1, "{} V", sim.node_voltage(collector));
    assert_close(sim.pin_current(opto, 2), (12.0 - sim.node_voltage(collector)) / 10_000.0, 1e-3, "collector current");
}

#[test]
fn an_adjustable_regulator_settles_with_headroom_and_without() {
    let model = RegModel {
        volts: 1.25,
        quiescent: 50e-6,
        ..RegModel::fixed(1.25)
    };
    for source in [8.5, 4.6, 12.0, 3.0, 40.0] {
        let mut circuit = Circuit::new();
        let (input, output, adjust) = (circuit.node(), circuit.node(), circuit.node());
        circuit.add(
            DeviceKind::VoltageSource {
                wave: Waveform::Dc(source),
                series_ohms: 0.1,
            },
            &[input, GND],
        );
        circuit.add(DeviceKind::Regulator(model), &[input, output, adjust, input]);
        circuit.add(DeviceKind::Resistor { ohms: 240.0 }, &[output, adjust]);
        circuit.add(DeviceKind::Resistor { ohms: 720.0 }, &[adjust, GND]);
        circuit.add(DeviceKind::Resistor { ohms: 16.7 }, &[output, GND]);
        let mut sim = Simulator::new(&circuit, options(4e-5)).unwrap();
        sim.run_until(5e-3, 100_000).unwrap();
        let out = sim.node_voltage(output);
        let wanted = (5.036f64).min(source - 2.0 - 0.1 * out / 16.7);
        assert!((out - wanted).abs() < 0.08, "{source} V in: {out} V out for {wanted} V");
        assert_eq!(sim.stats().nonconverged, 0, "{source} V in: steps that did not settle");
    }
}

#[test]
fn a_small_regulator_that_is_short_of_headroom_settles_too() {
    // A hundred milliamperes at the most, and thirty millivolts between passing nothing
    // and passing all of it: the narrowest place there is to land in.
    for (limit, ohms) in [(0.1, 0.3), (0.1, 0.02), (0.02, 0.02), (5.0, 0.006)] {
        let model = RegModel {
            volts: 1.25,
            quiescent: 50e-6,
            limit,
            ohms,
            ..RegModel::fixed(1.25)
        };
        for source in [8.5, 4.6, 3.3, 2.2, 1.0] {
            let mut circuit = Circuit::new();
            let (input, output, adjust) = (circuit.node(), circuit.node(), circuit.node());
            circuit.add(
                DeviceKind::VoltageSource {
                    wave: Waveform::Dc(source),
                    series_ohms: 0.1,
                },
                &[input, GND],
            );
            circuit.add(DeviceKind::Regulator(model), &[input, output, adjust, input]);
            circuit.add(DeviceKind::Resistor { ohms: 240.0 }, &[output, adjust]);
            circuit.add(DeviceKind::Resistor { ohms: 720.0 }, &[adjust, GND]);
            circuit.add(DeviceKind::Resistor { ohms: 5.0 / (0.2 * limit) }, &[output, GND]);
            let mut sim = Simulator::new(&circuit, options(4e-5)).unwrap();
            sim.run_until(2e-3, 100_000).unwrap();
            assert_eq!(sim.stats().nonconverged, 0, "limit {limit} A, {ohms} Ω, {source} V in");
            let out = sim.node_voltage(output);
            assert!(out > -0.01 && out < 5.1 && out <= source, "limit {limit} A, {source} V in: {out} V out");
        }
    }
}

/// A gauge reads as a meter does: the mean of what it is clipped to, and the steady value
/// that would heat a resistor as much.
#[test]
fn a_gauge_reads_the_mean_and_the_root_of_the_mean_square() {
    // Pulses of 5 V, a quarter of the time, into 1 kΩ: 1.25 V on average, and 2.5 V RMS.
    let mut circuit = Circuit::new();
    let top = circuit.node();
    circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Square {
                offset: 2.5,
                amplitude: 2.5,
                freq: 1000.0,
                duty: 0.25,
            },
            series_ohms: 0.0,
        },
        &[top, GND],
    );
    let load = circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[top, GND]);
    let mut sim = Simulator::new(&circuit, options(2e-5)).unwrap();
    let volts = sim.add_gauge(Gauge::Between(top, GND));
    let amps = sim.add_gauge(Gauge::Into(vec![(load, 0)]));
    // Twenty whole pulses, from a moment that is not the beginning of one.
    sim.set_stop(Some(3.3e-3));
    sim.run_until(3.3e-3, 1_000_000).unwrap();
    let (began, volts_began, amps_began, node_began) = (sim.time(), sim.gauge(volts), sim.gauge(amps), sim.node_flux(top));
    sim.set_stop(Some(23.3e-3));
    sim.run_until(23.3e-3, 1_000_000).unwrap();
    let passed = sim.time() - began;
    assert_close(passed, 20e-3, 1e-9, "the time between the two readings");
    let mean = |now: (f64, f64), before: (f64, f64)| (now.0 - before.0) / passed;
    let rms = |now: (f64, f64), before: (f64, f64)| ((now.1 - before.1) / passed).sqrt();
    assert_close(mean(sim.gauge(volts), volts_began), 1.25, 2e-3, "the mean of the pulses");
    assert_close(rms(sim.gauge(volts), volts_began), 2.5, 2e-3, "their RMS");
    assert_close(mean(sim.gauge(amps), amps_began), 1.25e-3, 2e-3, "the mean current");
    assert_close(rms(sim.gauge(amps), amps_began), 2.5e-3, 2e-3, "the RMS current");
    // A node is read as a gauge between it and ground is.
    assert_close(mean(sim.node_flux(top), node_began), 1.25, 2e-3, "the mean of the node");
    assert_close(rms(sim.node_flux(top), node_began), 2.5, 2e-3, "the RMS of the node");

    // A sine of 2 V about nought: nothing on average, and 2 / √2 RMS.
    let mut circuit = Circuit::new();
    let top = circuit.node();
    circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Sine {
                offset: 0.0,
                amplitude: 2.0,
                freq: 60.0,
                phase_deg: 0.0,
            },
            series_ohms: 0.0,
        },
        &[top, GND],
    );
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[top, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    let volts = sim.add_gauge(Gauge::Between(top, GND));
    sim.set_stop(Some(0.1));
    sim.run_until(0.1, 1_000_000).unwrap();
    let (sum, squares) = sim.gauge(volts);
    assert!((sum / sim.time()).abs() < 2e-3, "the mean of a sine: {}", sum / sim.time());
    assert_close((squares / sim.time()).sqrt(), 2.0 / 2f64.sqrt(), 1e-3, "the RMS of a sine");
    // A gauge that was never clipped on reads nothing.
    assert_eq!(sim.gauge(7), (0.0, 0.0));
}

/// A source with one end on a node that nothing else is joined to is not solved for with
/// the rest: a board has one for every pin, and most of its pins are left open. Its free
/// end stands where the source holds it, it passes nothing, and what is changed on it is
/// felt by nothing else in the circuit.
#[test]
fn a_source_that_hangs_is_left_out_of_the_equations() {
    // A battery and a divider; and three sources that hang: one from ground, as the open
    // pin of a board does, one from the middle of the divider by its minus, and a wave.
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let middle = circuit.node();
    let (open, below, waving) = (circuit.node(), circuit.node(), circuit.node());
    let battery = circuit.add(dc_source(9.0), &[top, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 2000.0 }, &[top, middle]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[middle, GND]);
    let pin = circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Dc(5.0),
            series_ohms: 25.0,
        },
        &[open, GND],
    );
    let hung = circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Dc(1.5),
            series_ohms: 1.0,
        },
        &[middle, below],
    );
    let wave = Waveform::Sine {
        offset: 1.0,
        amplitude: 2.0,
        freq: 50.0,
        phase_deg: 0.0,
    };
    circuit.add(DeviceKind::VoltageSource { wave, series_ohms: 50.0 }, &[waving, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    // Ten unknowns: ground, five nodes and the currents of four sources. Six of them are
    // the three that hang.
    assert_eq!(sim.unknowns(), (10, 4));
    sim.run_until(5e-3, 10_000).unwrap();
    assert_close(sim.node_voltage(middle), 3.0, 1e-8, "the divider");
    assert_close(sim.pin_current(battery, 0), -3e-3, 1e-6, "what the battery gives");
    assert_eq!(sim.node_voltage(open), 5.0);
    assert_close(sim.node_voltage(below), 1.5, 1e-8, "the end that hangs below the middle");
    assert_close(sim.node_voltage(waving), wave.value(sim.time()), 1e-12, "the wave that hangs");
    assert_eq!((sim.pin_current(pin, 0), sim.pin_current(hung, 0), sim.heat_power(pin)), (0.0, 0.0, 0.0));

    // What a board does to an open pin: its end is there at once, and the solver is not
    // sent back to short steps for it.
    assert_close(sim.last_step(), 1e-4, 1e-9, "the step before");
    let (steps, rejected) = (sim.stats().steps, sim.stats().rejected);
    sim.update_device(
        pin,
        DeviceKind::VoltageSource {
            wave: Waveform::Dc(0.0),
            series_ohms: 25.0,
        },
    )
    .unwrap();
    assert_eq!(sim.node_voltage(open), 0.0);
    sim.step().unwrap();
    assert_close(sim.last_step(), 1e-4, 1e-9, "the step after an open pin has changed");
    assert_eq!((sim.stats().steps, sim.stats().rejected), (steps + 1, rejected));
    // A source that something is joined to is felt, and the step after is a short one.
    sim.update_device(battery, dc_source(6.0)).unwrap();
    sim.step().unwrap();
    assert!(sim.last_step() < 2e-6, "a step of {} s after the battery has changed", sim.last_step());
    sim.run_until(sim.time() + 2e-3, 10_000).unwrap();
    assert_close(sim.node_voltage(middle), 2.0, 1e-8, "the divider on 6 V");
    assert_close(sim.node_voltage(below), 0.5, 1e-8, "and the end that hangs from it");

    // With something on its pin a source does not hang: a source and a diode, which makes
    // the circuit one that is solved by trying, and beside them a pin left open.
    let mut circuit = Circuit::new();
    let (anode, open) = (circuit.node(), circuit.node());
    circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Dc(5.0),
            series_ohms: 220.0,
        },
        &[anode, GND],
    );
    circuit.add(DeviceKind::Diode(DiodeModel::signal()), &[anode, GND]);
    circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Dc(3.3),
            series_ohms: 25.0,
        },
        &[open, GND],
    );
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    assert_eq!(sim.unknowns(), (5, 3));
    sim.run_until(2e-3, 10_000).unwrap();
    assert!(sim.node_voltage(anode) > 0.55 && sim.node_voltage(anode) < 0.8, "the diode has {} V", sim.node_voltage(anode));
    assert_eq!(sim.node_voltage(open), 3.3);
}

/// The step after the first step that follows a sudden change is not judged by an
/// estimate of its error: it sets out from the mean slope across the jump, which says
/// nothing of what comes after. A small capacitor behind a switch, which has settled long
/// before that step is over, does not send the solver down to nanoseconds.
#[test]
fn a_small_capacitor_behind_a_switch_does_not_send_the_solver_down_to_nanoseconds() {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let out = circuit.node();
    circuit.add(dc_source(7.4), &[top, GND]);
    let switch = circuit.add(
        DeviceKind::Switch {
            closed: false,
            on_ohms: 0.6,
            off_ohms: 1e7,
        },
        &[top, out],
    );
    circuit.add(DeviceKind::Capacitor { farads: 100e-12 }, &[out, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 40.0 }, &[out, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    sim.run_until(2e-3, 10_000).unwrap();
    let before = sim.stats();
    sim.update_device(
        switch,
        DeviceKind::Switch {
            closed: true,
            on_ohms: 0.6,
            off_ohms: 1e7,
        },
    )
    .unwrap();
    sim.run_until(sim.time() + 2e-3, 10_000).unwrap();
    let after = sim.stats();
    assert_close(sim.node_voltage(out), 7.4 * 40.0 / 40.6, 1e-6, "what the load gets");
    // Down to a 128th of the largest step and back up, two steps to a level, and the rest
    // of two thousandths of a second. Judged, that second step was thrown away twice and
    // the solver went down eight levels more, to follow what had settled: 52 steps.
    assert!(after.steps - before.steps < 45, "{} steps after the switch closed", after.steps - before.steps);
    assert_eq!(after.rejected, before.rejected);
}

// What keeps the solver quick. Each of these counts what a circuit asks of it. Each count
// was also taken with the thing the test is about left out, and that number stands beside
// the bound: the day it comes back, the test says what was lost.

/// A sine through a diode into a capacitor and a load: the half-wave rectifier again.
fn rectifier() -> Simulator {
    let mut circuit = Circuit::new();
    let input = circuit.node();
    let output = circuit.node();
    circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Sine {
                offset: 0.0,
                amplitude: 10.0,
                freq: 50.0,
                phase_deg: 0.0,
            },
            series_ohms: 0.0,
        },
        &[input, GND],
    );
    circuit.add(DeviceKind::Diode(DiodeModel::rectifier()), &[input, output]);
    circuit.add(DeviceKind::Capacitor { farads: 10e-6 }, &[output, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[output, GND]);
    Simulator::new(&circuit, options(1e-4)).unwrap()
}

/// Newton's method sets out from where the unknowns were heading, and along the smooth
/// stretch of a waveform one try confirms what was foreseen: little more than one solving
/// for each of the two stages of a step. Setting out from where the unknowns stood, it
/// took 4.33 solvings a step here; it takes 2.29.
#[test]
fn a_solving_sets_out_from_where_the_circuit_was_heading() {
    let mut sim = rectifier();
    sim.run_until(0.1, 1_000_000).unwrap();
    let stats = sim.stats();
    let each = stats.newton_iterations as f64 / stats.steps as f64;
    assert!(each < 3.0, "{each:.2} solvings a step: {stats:?}");
    assert_eq!(stats.nonconverged, 0, "{stats:?}");
}

/// The order of the pivots is the wiring of the circuit and what conducts in it. A
/// rectifier is solved two thousand times in five of its periods, its diode on and off in
/// each of them, and the order is looked for once.
#[test]
fn an_order_of_the_pivots_is_found_once_for_a_circuit_that_stays_as_it_is() {
    let mut sim = rectifier();
    sim.run_until(0.1, 1_000_000).unwrap();
    let stats = sim.stats();
    assert!(stats.factorizations > 2000, "{stats:?}");
    assert!(stats.orderings <= 3, "{stats:?}");
}

/// A current through something that conducts, which then falls to a thousandth: how many
/// tries the first step after that takes.
fn tries_when_asked_for_less(part: DeviceKind, pins: [usize; 3]) -> u64 {
    let mut circuit = Circuit::new();
    let node = circuit.node();
    let amps = |value: f64| DeviceKind::CurrentSource { wave: Waveform::Dc(value) };
    // The source drives its current from ground into the node.
    let source = circuit.add(amps(0.5), &[GND, node]);
    circuit.add(DeviceKind::Resistor { ohms: 1e6 }, &[node, GND]);
    let nodes: Vec<usize> = pins.iter().take(part.pin_count()).map(|&pin| if pin == 1 { node } else { GND }).collect();
    circuit.add(part, &nodes);
    let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
    sim.run_until(2e-3, 10_000).unwrap();
    let before = sim.stats();
    let high = sim.node_voltage(node);
    sim.update_device(source, amps(0.5e-3)).unwrap();
    sim.step().unwrap();
    let after = sim.stats();
    assert_eq!(after.rejected, before.rejected, "the step after the change was thrown away");
    assert_eq!(after.nonconverged, 0);
    let fell = high - sim.node_voltage(node);
    assert!(fell.abs() > 0.1, "the voltage across it fell by {fell} V only");
    after.newton_iterations - before.newton_iterations
}

/// A junction that conducts far more than the circuit now gives it is brought to where it
/// passes what it is given, and not down a thermal voltage at each try. Forwards through
/// a diode, backwards through a zener diode past its breakdown, and through a transistor
/// with its collector on its base: the two stages of the step took 10, 8 and 12 tries
/// between them; they take 4, 4 and 5.
#[test]
fn a_junction_asked_for_far_less_comes_down_in_a_few_tries() {
    let diode = tries_when_asked_for_less(DeviceKind::Diode(DiodeModel::signal()), [1, 0, 0]);
    let zener = tries_when_asked_for_less(DeviceKind::Diode(DiodeModel::zener(5.1)), [0, 1, 0]);
    let transistor = tries_when_asked_for_less(DeviceKind::Bjt(BjtModel::npn_small_signal()), [1, 1, 0]);
    assert!(diode <= 6 && zener <= 6 && transistor <= 7, "diode {diode}, zener {zener}, transistor {transistor}");
}

/// Two transistors that change places: the multivibrator of the test further up.
fn multivibrator(dt_max: f64) -> (Simulator, usize) {
    let (vcc, rb, c) = (9.0, 47_000.0, 10e-9);
    let mut circuit = Circuit::new();
    let supply = circuit.node();
    let c1 = circuit.node();
    let b1 = circuit.node();
    let c2 = circuit.node();
    let b2 = circuit.node();
    circuit.add(dc_source(vcc), &[supply, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[supply, c1]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[supply, c2]);
    circuit.add(DeviceKind::Resistor { ohms: rb }, &[supply, b1]);
    circuit.add(DeviceKind::Resistor { ohms: rb }, &[supply, b2]);
    circuit.add(DeviceKind::Capacitor { farads: c }, &[c1, b2]);
    circuit.add(DeviceKind::Capacitor { farads: c }, &[c2, b1]);
    let model = BjtModel::npn_small_signal();
    let other = BjtModel {
        is: model.is * 1.05,
        ..model
    };
    circuit.add(DeviceKind::Bjt(model), &[c1, b1, GND]);
    circuit.add(DeviceKind::Bjt(other), &[c2, b2, GND]);
    (Simulator::new(&circuit, options(dt_max)).unwrap(), c1)
}

/// Each time the two change places the circuit runs away with itself, in less than a
/// nanosecond, and no step longer than that can be solved. What that costs is the
/// solvings that are thrown away on the way down to such a step and the steps on the way
/// back up. With a solving that stands still given up at once, the step held down while
/// solvings fail, the unknowns foreseen and the step grown a level at each calm step, a
/// change takes 306 solvings in 77 steps. It took 1035 in 113; with only the solving that
/// stands still left to run its sixty tries, 703.
#[test]
fn two_transistors_that_change_places_are_not_a_thousand_solvings_each_time() {
    let (mut sim, c1) = multivibrator(2e-5);
    sim.run_until(4e-3, 10_000_000).unwrap();
    let before = sim.stats();
    let mut changes = 0;
    let mut was_high = sim.node_voltage(c1) > 4.5;
    while sim.time() < 24e-3 {
        sim.step().unwrap();
        let high = sim.node_voltage(c1) > 4.5;
        if high != was_high {
            changes += 1;
        }
        was_high = high;
    }
    let after = sim.stats();
    assert!(changes >= 50, "{changes} changes in 20 ms");
    let each = (after.newton_iterations - before.newton_iterations) as f64 / f64::from(changes);
    assert!(each < 400.0, "{each:.0} solvings each time the two change places: {after:?}");
    assert_eq!(after.nonconverged, 0, "{after:?}");
}

/// A winding that is switched off, with a diode for its current, and what its end has to
/// ground: a hundred picofarads, as a stray or as a capacitor of the circuit. Returns the
/// steps from the moment the switch opens, and where the end of the winding stands.
fn steps_after_a_winding_lets_go(stray: bool, options: SimOptions) -> (u64, f64) {
    let mut circuit = Circuit::new();
    let supply = circuit.node();
    let end = circuit.node();
    circuit.add(dc_source(7.4), &[supply, GND]);
    circuit.add(
        DeviceKind::Inductor {
            henries: 1.6e-3,
            series_ohms: 4.0,
        },
        &[supply, end],
    );
    let switch = |closed: bool| DeviceKind::Switch {
        closed,
        on_ohms: 0.5,
        off_ohms: 1e7,
    };
    let low = circuit.add(switch(true), &[end, GND]);
    // The diode that takes the current of the winding back to the supply.
    circuit.add(DeviceKind::Diode(DiodeModel::rectifier()), &[end, supply]);
    if stray {
        circuit.add_stray(100e-12, &[end, GND]);
    } else {
        circuit.add(DeviceKind::Capacitor { farads: 100e-12 }, &[end, GND]);
    }
    let mut sim = Simulator::new(&circuit, options).unwrap();
    sim.run_until(4e-3, 100_000).unwrap();
    let before = sim.stats();
    sim.update_device(low, switch(false)).unwrap();
    sim.run_until(8e-3, 1_000_000).unwrap();
    let after = sim.stats();
    assert_eq!(after.nonconverged, 0, "{after:?}");
    (after.steps - before.steps, sim.node_voltage(end))
}

/// The current of a winding that is switched off goes round through its diode until it
/// is used up, and then the diode lets go: the end of the winding swings from the supply
/// to wherever a hundred picofarads and ten megohms leave it, and the last of the current
/// rings with them. None of it is anything to look at, and a solver that follows it is at
/// steps of a tenth of a microsecond for a thousand of them.
///
/// Three things keep it from that, and each has its count here. The current of a coil is
/// judged against the largest it has carried: against what is left of it, the 59 steps
/// are 1186. A capacitance that is there for the solver is not what a step is judged by:
/// as a capacitor of the circuit the same hundred picofarads make them 93. And a small
/// capacitance is judged by its charge: held to a tenth of a millivolt, they are 813.
#[test]
fn what_a_winding_leaves_behind_when_it_lets_go_is_not_followed() {
    let usual = options(8e-5);
    let (stray, stray_volts) = steps_after_a_winding_lets_go(true, usual);
    let (plain, plain_volts) = steps_after_a_winding_lets_go(false, usual);
    let to_the_millivolt = SimOptions { lte_abs_q: 0.0, ..usual };
    let (held, held_volts) = steps_after_a_winding_lets_go(false, to_the_millivolt);
    assert!(stray < 80, "{stray} steps with a stray capacitance");
    // Back up one level at each calm step: two at each made these 143.
    assert!(plain > stray && plain < 125, "{plain} steps with a capacitor, {stray} with a stray");
    assert!(held > 400, "{held} steps with the capacitor held to a tenth of a millivolt");
    // Where it ends is the same, however it was followed there.
    for volts in [stray_volts, plain_volts, held_volts] {
        assert_close(volts, 7.4, 1e-6, "the end of the winding when all is still");
    }
}

/// A square wave through a resistor into a capacitor: how many steps ten of its periods
/// take, and what the capacitor has just before an edge.
fn steps_of_a_square_wave(ohms: f64, farads: f64, options: SimOptions) -> (u64, f64) {
    let mut circuit = Circuit::new();
    let input = circuit.node();
    let output = circuit.node();
    circuit.add(
        DeviceKind::VoltageSource {
            wave: Waveform::Square {
                offset: 2.5,
                amplitude: 2.5,
                freq: 10_000.0,
                duty: 0.5,
            },
            series_ohms: 0.0,
        },
        &[input, GND],
    );
    circuit.add(DeviceKind::Resistor { ohms }, &[input, output]);
    circuit.add(DeviceKind::Capacitor { farads }, &[output, GND]);
    let mut sim = Simulator::new(&circuit, options).unwrap();
    sim.run_until(1.049e-3, 1_000_000).unwrap();
    (sim.stats().steps, sim.node_voltage(output))
}

/// Ten picocoulombs are a volt on ten picofarads and a tenth of a millivolt on a hundred
/// nanofarads. Both of these have a time constant of a microsecond. The small one is
/// followed with half the steps, and ends where it should all the same; the large one is
/// followed as it always was.
#[test]
fn a_small_capacitance_is_judged_by_its_charge() {
    let usual = options(2e-6);
    let to_the_millivolt = SimOptions { lte_abs_q: 0.0, ..usual };
    let small = steps_of_a_square_wave(100e3, 10e-12, usual);
    let small_held = steps_of_a_square_wave(100e3, 10e-12, to_the_millivolt);
    let large = steps_of_a_square_wave(10.0, 100e-9, usual);
    let large_held = steps_of_a_square_wave(10.0, 100e-9, to_the_millivolt);
    assert!(small.0 * 10 < small_held.0 * 7, "{} steps for ten picofarads, {} held to a tenth of a millivolt", small.0, small_held.0);
    assert_eq!(large.0, large_held.0, "a hundred nanofarads are followed as they were");
    assert_close(small.1, 5.0, 1e-6, "ten picofarads after half a period");
    assert_close(large.1, 5.0, 1e-6, "a hundred nanofarads after half a period");
}

/// The gate of a transistor is a small capacitance too: forty picofarads to the source
/// and eight to the drain, here behind a hundred kilohms. Ten picocoulombs are a quarter
/// of a volt on the one and more than a volt on the other, and a gate is followed by
/// that: with fewer than six tenths of the steps it takes when it is held to a tenth of a
/// millivolt, and to the same end.
#[test]
fn the_gate_of_a_transistor_is_judged_by_its_charge() {
    let steps = |options: SimOptions| -> (u64, f64) {
        let mut circuit = Circuit::new();
        let (input, gate, rail, drain) = (circuit.node(), circuit.node(), circuit.node(), circuit.node());
        circuit.add(
            DeviceKind::VoltageSource {
                wave: Waveform::Square {
                    offset: 2.5,
                    amplitude: 2.5,
                    freq: 10_000.0,
                    duty: 0.5,
                },
                series_ohms: 0.0,
            },
            &[input, GND],
        );
        circuit.add(
            DeviceKind::VoltageSource {
                wave: Waveform::Dc(5.0),
                series_ohms: 0.0,
            },
            &[rail, GND],
        );
        circuit.add(DeviceKind::Resistor { ohms: 100e3 }, &[input, gate]);
        circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[rail, drain]);
        circuit.add(DeviceKind::Mosfet(MosModel::n_small_signal()), &[drain, gate, GND]);
        let mut sim = Simulator::new(&circuit, options).unwrap();
        sim.run_until(1.049e-3, 1_000_000).unwrap();
        (sim.stats().steps, sim.node_voltage(drain))
    };
    let usual = options(2e-6);
    let followed = steps(usual);
    let held = steps(SimOptions { lte_abs_q: 0.0, ..usual });
    assert!(followed.0 * 10 < held.0 * 6, "{} steps for the gate, {} held to a tenth of a millivolt", followed.0, held.0);
    assert_close(followed.1, held.1, 1e-4, "the drain, however the gate was followed");
    assert!(followed.1 < 0.01, "the transistor is on: {} V at its drain", followed.1);
}

/// A tenth of a milliampere going round between a microhenry and a hundred microfarads,
/// sixteen thousand times a second: left alone, it goes round for ever. What it leaves on
/// the capacitor is ten microvolts, which no step is judged by, so the current of the coil
/// is all that says how long a step may be, and steps of a third of a period are allowed.
/// It is judged by a thousandth of the most the coil has carried and a microampere more,
/// and after ten periods it still reaches nine tenths of what it began with. Judged by a
/// microampere less in place of more, a current this small is not judged at all, and has
/// sunk to a third by then.
#[test]
fn a_small_current_in_a_coil_is_followed() {
    let (henries, farads, amperes) = (1e-6f64, 1e-4f64, 1e-4);
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let coil = circuit.add(
        DeviceKind::Inductor {
            henries,
            series_ohms: 0.0,
        },
        &[top, GND],
    );
    circuit.add(DeviceKind::Capacitor { farads }, &[top, GND]);
    let period = std::f64::consts::TAU * (henries * farads).sqrt();
    let mut sim = Simulator::new(&circuit, options(2e-5)).unwrap();
    sim.set_state(coil, amperes);
    sim.run_until(9.0 * period, 100_000).unwrap();
    let mut most = 0.0f64;
    while sim.time() < 10.0 * period {
        sim.step().unwrap();
        most = most.max(sim.pin_current(coil, 0).abs());
    }
    assert!(most > 0.9 * amperes && most < 1.01 * amperes, "the most in the tenth period is {most:e} A of {amperes:e} A");
}

/// An amplifier that follows a square wave answers each edge in a fraction of a
/// microsecond, and the solver follows it there by what the amplifier holds inside. A
/// wave of ten millivolts is followed as a wave of a volt is, with a third of its steps at
/// the least: the amplifier is judged by a thousandth of what it holds and a tenth of a
/// millivolt more. Judged by a tenth of a millivolt less in place of more, an answer of
/// ten millivolts is not judged at all, and is passed in a fifth of the steps.
#[test]
fn a_small_answer_of_an_amplifier_is_followed() {
    let steps_through_an_edge = |volts: f64| -> u64 {
        let mut circuit = Circuit::new();
        let (input, out, rail, minus) = (circuit.node(), circuit.node(), circuit.node(), circuit.node());
        circuit.add(
            DeviceKind::VoltageSource {
                wave: Waveform::Square {
                    offset: 0.5 * volts,
                    amplitude: 0.5 * volts,
                    freq: 1000.0,
                    duty: 0.5,
                },
                series_ohms: 0.0,
            },
            &[input, GND],
        );
        for (node, volts) in [(rail, 12.0), (minus, -12.0)] {
            circuit.add(
                DeviceKind::VoltageSource {
                    wave: Waveform::Dc(volts),
                    series_ohms: 0.0,
                },
                &[node, GND],
            );
        }
        circuit.add(DeviceKind::OpAmp(OpAmpModel::lm741()), &[input, out, out, rail, minus]);
        circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[out, GND]);
        let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap();
        // Half a period, to the edge; and the other half, through it.
        sim.run_until(0.5e-3, 100_000).unwrap();
        let before = sim.stats().steps;
        sim.run_until(1.0e-3, 100_000).unwrap();
        sim.stats().steps - before
    };
    let (small, large) = (steps_through_an_edge(0.01), steps_through_an_edge(1.0));
    assert!(small * 3 >= large, "{small} steps through an edge of ten millivolts, {large} through one of a volt");
}


/// What the books of a circuit are held to (`Ledger`), at the end of every step: nothing
/// collects at a node or in a device, and the power that goes into a device through its
/// legs is its heat and the rate at which what it holds grows.
fn assert_books(sim: &Simulator, circuit: &Circuit, what: &str) {
    let ledger = sim.ledger().expect("the books are kept");
    assert!(ledger.steps > 0, "{what}: no step was entered");
    assert!(
        ledger.node_share <= 1e-3,
        "{what}: node {} was out by {:.3e} A, {:.2e} of what flowed through it, at {:.3e} s",
        ledger.node,
        ledger.node_amps,
        ledger.node_share,
        ledger.node_time
    );
    assert!(ledger.device_amps <= 1e-12, "{what}: the legs of device {} add up to {:.3e} A", ledger.device, ledger.device_amps);
    assert!(
        ledger.inner_share <= 1e-3,
        "{what}: the node inside device {} was out by {:.3e} A, {:.2e} of what flowed there, at {:.3e} s",
        ledger.inner_device,
        ledger.inner_amps,
        ledger.inner_share,
        ledger.inner_time
    );
    let [into, heat, rate] = ledger.power_watts;
    assert!(
        ledger.power_share <= 1e-6,
        "{what}: device {} ({:?}) took {into:.6e} W through its legs, gave off {heat:.6e} W and what it holds grew by {rate:.6e} W at {:.3e} s",
        ledger.power_device,
        circuit.devices[ledger.power_device].kind,
        ledger.power_time
    );
}

/// A capacitor charged through a resistor: the source gives C V², half of it stays in
/// the capacitor and the other half is the heat of the resistor, whatever the resistor
/// is. It is the sum every textbook does once, and here it is read off the books.
#[test]
fn half_of_what_charges_a_capacitor_is_lost_whatever_the_resistor() {
    for ohms in [100.0, 1000.0, 22_000.0] {
        let mut circuit = Circuit::new();
        let input = circuit.node();
        let output = circuit.node();
        let source = circuit.add(dc_source(5.0), &[input, GND]);
        let resistor = circuit.add(DeviceKind::Resistor { ohms }, &[input, output]);
        let capacitor = circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[output, GND]);
        let tau = ohms * 1e-6;
        let mut sim = Simulator::new(&circuit, options(tau / 50.0)).unwrap();
        sim.keep_books();
        sim.run_until(12.0 * tau, 1_000_000).unwrap();
        assert_books(&sim, &circuit, "a capacitor that charges");
        let ledger = sim.ledger().unwrap();
        let kept = 0.5 * 1e-6 * 25.0;
        assert_close(ledger.energy[capacitor][2], kept, 1e-3, "what the capacitor holds");
        assert_close(ledger.energy[resistor][1], kept, 2e-3, "what the resistor lost");
        assert_close(-ledger.energy[source][0], 2.0 * kept, 2e-3, "what the source gave");
    }
}

/// A coil that carries a current and is left to a resistor: all it held becomes heat, in
/// the resistor and in its own wire, in the shares of their resistances.
#[test]
fn what_a_coil_held_is_the_heat_of_what_it_is_left_to() {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let coil = circuit.add(DeviceKind::Inductor { henries: 10e-3, series_ohms: 5.0 }, &[top, GND]);
    let resistor = circuit.add(DeviceKind::Resistor { ohms: 45.0 }, &[top, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-6)).unwrap();
    sim.set_state(coil, 0.1);
    sim.keep_books();
    // Fifty ohms and ten millihenries: a fifth of a millisecond. Thirty of those.
    sim.run_until(6e-3, 1_000_000).unwrap();
    assert_books(&sim, &circuit, "a coil that is let go");
    let ledger = sim.ledger().unwrap();
    let held = 0.5 * 10e-3 * 0.01;
    assert_close(-ledger.energy[coil][2], held, 1e-3, "what the coil gave up");
    assert_close(ledger.energy[resistor][1], 0.9 * held, 5e-3, "the heat of the resistor");
    assert_close(ledger.energy[coil][1], 0.1 * held, 5e-3, "the heat of its own wire");
}

/// Every kind of device in one circuit that swings, with its books kept: a diode, the
/// two transistors, an op-amp on its supplies, a regulator, an opto-coupler, a
/// transformer, a knob and a switch. What each reports of its legs and of its heat is
/// written in one place and what the equations hold of it in another.
#[test]
fn every_kind_of_device_keeps_its_books() {
    let mut circuit = Circuit::new();
    let (mains, rail, minus) = (circuit.node(), circuit.node(), circuit.node());
    circuit.add(
        DeviceKind::VoltageSource { wave: Waveform::Sine { offset: 0.0, amplitude: 3.0, freq: 1000.0, phase_deg: 0.0 }, series_ohms: 50.0 },
        &[mains, GND],
    );
    circuit.add(DeviceKind::VoltageSource { wave: Waveform::Dc(12.0), series_ohms: 0.5 }, &[rail, GND]);
    circuit.add(DeviceKind::VoltageSource { wave: Waveform::Dc(-12.0), series_ohms: 0.5 }, &[minus, GND]);
    // A rectifier into a capacitor and a load.
    let peak = circuit.node();
    circuit.add(DeviceKind::Diode(DiodeModel::signal()), &[mains, peak]);
    circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[peak, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[peak, GND]);
    // A transistor that amplifies, biased by a divider.
    let (base, collector, emitter) = (circuit.node(), circuit.node(), circuit.node());
    circuit.add(DeviceKind::Resistor { ohms: 47_000.0 }, &[rail, base]);
    circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[base, GND]);
    circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[mains, base]);
    circuit.add(DeviceKind::Resistor { ohms: 4700.0 }, &[rail, collector]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[emitter, GND]);
    circuit.add(DeviceKind::Bjt(BjtModel::npn_small_signal()), &[collector, base, emitter]);
    // A MOSFET that switches a load when the sine is up.
    let drain = circuit.node();
    circuit.add(DeviceKind::Resistor { ohms: 220.0 }, &[rail, drain]);
    circuit.add(DeviceKind::Mosfet(MosModel::n_small_signal()), &[drain, mains, GND]);
    // An inverting amplifier, on both supplies.
    let (inverting, out) = (circuit.node(), circuit.node());
    circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[mains, inverting]);
    circuit.add(DeviceKind::Resistor { ohms: 20_000.0 }, &[inverting, out]);
    circuit.add(DeviceKind::OpAmp(OpAmpModel::lm741()), &[GND, inverting, out, rail, minus]);
    circuit.add(DeviceKind::Resistor { ohms: 2000.0 }, &[out, GND]);
    // A regulator from the rail, with its load.
    let five = circuit.node();
    circuit.add(DeviceKind::Regulator(RegModel::fixed(5.0)), &[rail, five, GND, rail]);
    circuit.add(DeviceKind::Resistor { ohms: 100.0 }, &[five, GND]);
    circuit.add(DeviceKind::Capacitor { farads: 1e-7 }, &[five, GND]);
    // A transformer with a load, a coil in series with it.
    let (first, second) = (circuit.node(), circuit.node());
    circuit.add(DeviceKind::Inductor { henries: 1e-3, series_ohms: 1.0 }, &[mains, first]);
    circuit.add(DeviceKind::Coupling { ratio: 2.0 }, &[first, GND, second, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 470.0 }, &[second, GND]);
    // A knob and a switch.
    let wiper = circuit.node();
    circuit.add(DeviceKind::Potentiometer { ohms: 10_000.0, wiper: 0.3 }, &[rail, GND, wiper]);
    circuit.add(DeviceKind::Switch { closed: true, on_ohms: 0.05, off_ohms: 1e9 }, &[wiper, peak]);
    let mut sim = Simulator::new(&circuit, options(1e-5)).unwrap();
    sim.run_until(5e-3, 10_000_000).unwrap();
    sim.keep_books();
    sim.run_until(15e-3, 10_000_000).unwrap();
    assert_eq!(sim.stats().nonconverged, 0);
    assert_books(&sim, &circuit, "one of each");
}


/// Two clocks that mean the same moment do not say it alike, and the solver is told to
/// stop at both: the second is a hair after the first. No step is taken across the hair.
/// One was: it was a millionth of a billionth of a second long, the current of a capacitor
/// (how fast its voltage changes) came out of it as nothing or as anything, and the node
/// it hangs on no longer added up. The books of every circuit that the tests of the
/// application run found it, in a motor that coasts.
#[test]
fn a_moment_to_stop_at_that_is_a_hair_away_is_reached_without_a_step() {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let capacitor = circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[top, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[top, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-5)).unwrap();
    sim.set_state(capacitor, 5.0);
    sim.keep_books();
    let first = 0.24e-3;
    sim.set_stop(Some(first));
    sim.run_until(first, 1_000_000).unwrap();
    assert_eq!(sim.time(), first);
    let steps = sim.stats().steps;
    let hair = first * (1.0 + 40.0 * f64::EPSILON);
    assert!(hair > first);
    sim.set_stop(Some(hair));
    sim.run_until(hair, 10).unwrap();
    assert_eq!(sim.time(), hair, "the moment is reached");
    assert_eq!(sim.stats().steps, steps, "and no step was taken to reach it");
    let volts = sim.node_voltage(top);
    assert_close(sim.pin_current(capacitor, 0), -volts / 1000.0, 1e-3, "the current of the capacitor at the hair");
    sim.set_stop(None);
    sim.run_until(1e-3, 1_000_000).unwrap();
    assert_close(sim.node_voltage(top), 5.0 * (-1.0f64).exp(), 1e-3, "what is left after one time constant");
    assert_books(&sim, &circuit, "a capacitor that runs down across a hair");
}

/// And a moment that is a real time away, however short, is reached by stepping there.
/// A tenth of a billionth of a second after 0.24 ms is a hundred thousand times further
/// off than two clocks differ about that moment: the rule above does not swallow it.
#[test]
fn a_moment_to_stop_at_that_is_a_real_time_away_is_reached_by_a_step() {
    let mut circuit = Circuit::new();
    let top = circuit.node();
    let capacitor = circuit.add(DeviceKind::Capacitor { farads: 1e-6 }, &[top, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[top, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-5)).unwrap();
    sim.set_state(capacitor, 5.0);
    let first = 0.24e-3;
    sim.set_stop(Some(first));
    sim.run_until(first, 1_000_000).unwrap();
    assert_eq!(sim.time(), first);
    let steps = sim.stats().steps;
    let next = first + 1e-10;
    sim.set_stop(Some(next));
    sim.run_until(next, 1000).unwrap();
    assert_eq!(sim.time(), next, "the moment is reached");
    assert!(sim.stats().steps > steps, "and it is reached by stepping there");
    assert_eq!(sim.stats().nonconverged, 0);
}


/// Numbers that look thrown and are the same at every run (xorshift): a circuit that
/// fails can be made again from its number.
struct Dice(u64);

impl Dice {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    /// A number from nothing up to one.
    fn roll(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    /// One of so many, counted from nothing.
    fn pick(&mut self, of: usize) -> usize {
        ((self.roll() * of as f64) as usize).min(of - 1)
    }

    /// A value between two, as likely in each decade between them.
    fn decades(&mut self, low: f64, high: f64) -> f64 {
        low * (high / low).powf(self.roll())
    }
}

/// A number with two parts, for the sums of alternating current: no more of it than the
/// four sums need.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Phasor(f64, f64);

impl Phasor {
    const ZERO: Phasor = Phasor(0.0, 0.0);

    fn plus(self, other: Phasor) -> Phasor {
        Phasor(self.0 + other.0, self.1 + other.1)
    }

    fn minus(self, other: Phasor) -> Phasor {
        Phasor(self.0 - other.0, self.1 - other.1)
    }

    fn times(self, other: Phasor) -> Phasor {
        Phasor(self.0 * other.0 - self.1 * other.1, self.0 * other.1 + self.1 * other.0)
    }

    fn over(self, other: Phasor) -> Phasor {
        let size = other.0 * other.0 + other.1 * other.1;
        Phasor((self.0 * other.0 + self.1 * other.1) / size, (self.1 * other.0 - self.0 * other.1) / size)
    }

    fn size(self) -> f64 {
        self.0.hypot(self.1)
    }
}

/// The node equations of a circuit, written and solved here and not by the solver: the
/// admittance between each two nodes, and the current pushed into each. Nodes are counted
/// from one; nothing is ground. It is the method of a first course in circuits, done by
/// elimination with the largest pivot, and it shares no line with what it checks.
struct NodeEquations {
    nodes: usize,
    admittance: Vec<Phasor>,
    pushed: Vec<Phasor>,
}

impl NodeEquations {
    fn new(nodes: usize) -> Self {
        Self { nodes, admittance: vec![Phasor::ZERO; nodes * nodes], pushed: vec![Phasor::ZERO; nodes] }
    }

    fn between(&mut self, a: usize, b: usize, admittance: Phasor) {
        for (row, column, sign) in [(a, a, 1.0), (b, b, 1.0), (a, b, -1.0), (b, a, -1.0)] {
            if row > 0 && column > 0 {
                let at = (row - 1) * self.nodes + column - 1;
                self.admittance[at] = self.admittance[at].plus(Phasor(sign * admittance.0, sign * admittance.1));
            }
        }
    }

    /// A current pushed out of the first node and into the second.
    fn push(&mut self, from: usize, to: usize, amps: Phasor) {
        if from > 0 {
            self.pushed[from - 1] = self.pushed[from - 1].minus(amps);
        }
        if to > 0 {
            self.pushed[to - 1] = self.pushed[to - 1].plus(amps);
        }
    }

    /// The voltage of every node, ground first.
    fn solve(mut self) -> Vec<Phasor> {
        let n = self.nodes;
        for column in 0..n {
            let pivot = (column..n).max_by(|&a, &b| self.admittance[a * n + column].size().total_cmp(&self.admittance[b * n + column].size())).unwrap();
            assert!(self.admittance[pivot * n + column].size() > 0.0, "a node of the made-up circuit hangs");
            if pivot != column {
                for at in 0..n {
                    self.admittance.swap(pivot * n + at, column * n + at);
                }
                self.pushed.swap(pivot, column);
            }
            for row in column + 1..n {
                let factor = self.admittance[row * n + column].over(self.admittance[column * n + column]);
                for at in column..n {
                    self.admittance[row * n + at] = self.admittance[row * n + at].minus(factor.times(self.admittance[column * n + at]));
                }
                self.pushed[row] = self.pushed[row].minus(factor.times(self.pushed[column]));
            }
        }
        let mut volts = vec![Phasor::ZERO; n + 1];
        for row in (0..n).rev() {
            let mut left = self.pushed[row];
            for at in row + 1..n {
                left = left.minus(self.admittance[row * n + at].times(volts[at + 1]));
            }
            volts[row + 1] = left.over(self.admittance[row * n + row]);
        }
        volts
    }
}

/// Four hundred circuits of resistors and steady sources that nobody drew: each is a
/// tree of resistors that reaches every node, a few more across it, and sources of
/// voltage (each with something in series) and of current put where the dice say. The
/// solver's voltages and currents are held to those of the node equations solved above,
/// and the books of every one are read.
#[test]
fn circuits_that_nobody_drew_stand_where_the_node_equations_put_them() {
    for number in 1..=400u64 {
        let mut dice = Dice::new(number);
        let nodes = 2 + dice.pick(6);
        let mut circuit = Circuit::new();
        let at: Vec<usize> = std::iter::once(GND).chain((0..nodes).map(|_| circuit.node())).collect();
        let mut equations = NodeEquations::new(nodes);
        let mut resistors = Vec::new();
        let mut resistor = |circuit: &mut Circuit, equations: &mut NodeEquations, a: usize, b: usize, dice: &mut Dice| {
            let ohms = dice.decades(10.0, 1e6);
            resistors.push((circuit.add(DeviceKind::Resistor { ohms }, &[at[a], at[b]]), a, b, ohms));
            equations.between(a, b, Phasor(1.0 / ohms, 0.0));
        };
        // A tree: every node hangs on one that is already there.
        for node in 1..=nodes {
            let onto = dice.pick(node);
            resistor(&mut circuit, &mut equations, node, onto, &mut dice);
        }
        for _ in 0..dice.pick(nodes + 1) {
            let (a, b) = (dice.pick(nodes + 1), dice.pick(nodes + 1));
            if a != b {
                resistor(&mut circuit, &mut equations, a, b, &mut dice);
            }
        }
        for _ in 0..1 + dice.pick(3) {
            let (plus, minus) = (1 + dice.pick(nodes), dice.pick(nodes + 1));
            if plus == minus {
                continue;
            }
            let (volts, series) = (dice.roll() * 30.0 - 15.0, dice.decades(0.01, 1000.0));
            circuit.add(DeviceKind::VoltageSource { wave: Waveform::Dc(volts), series_ohms: series }, &[at[plus], at[minus]]);
            // The same source as one of current beside its resistance.
            equations.between(plus, minus, Phasor(1.0 / series, 0.0));
            equations.push(minus, plus, Phasor(volts / series, 0.0));
        }
        for _ in 0..dice.pick(3) {
            let (from, to) = (dice.pick(nodes + 1), dice.pick(nodes + 1));
            if from == to {
                continue;
            }
            let amps = dice.decades(1e-6, 0.1);
            circuit.add(DeviceKind::CurrentSource { wave: Waveform::Dc(amps) }, &[at[from], at[to]]);
            equations.push(from, to, Phasor(amps, 0.0));
        }
        // The solver lets every node leak to ground through a million megohms, so that
        // none hangs: a megohm in the circuit feels it by a millionth. It is part of what
        // is solved, and so it is written here too.
        for node in 1..=nodes {
            equations.between(node, 0, Phasor(crate::GMIN, 0.0));
        }
        let expected = equations.solve();
        let mut sim = Simulator::new(&circuit, options(1e-4)).unwrap_or_else(|error| panic!("circuit {number}: {error}"));
        sim.keep_books();
        sim.run_until(1e-3, 10_000).unwrap_or_else(|error| panic!("circuit {number}: {error}"));
        let scale = expected.iter().map(|volts| volts.0.abs()).fold(1e-3, f64::max);
        for node in 1..=nodes {
            let (got, wanted) = (sim.node_voltage(at[node]), expected[node].0);
            assert!((got - wanted).abs() <= 1e-8 * scale + 1e-10, "circuit {number}: node {node} is at {got} V, and the node equations put it at {wanted} V");
        }
        for &(device, a, b, ohms) in &resistors {
            let (got, wanted) = (sim.pin_current(device, 0), (expected[a].0 - expected[b].0) / ohms);
            assert!((got - wanted).abs() <= 1e-8 * scale / ohms + 1e-12, "circuit {number}: {got} A through a resistor of {ohms} ohms, and the node equations say {wanted} A");
        }
        assert_books(&sim, &circuit, &format!("circuit {number}"));
    }
}

/// A hundred and twenty circuits of resistors, capacitors and coils that nobody drew, fed
/// by one source of alternating voltage: every node is held, in how large its voltage is
/// and how late, to the node equations in phasors. What the solver gives is read as a
/// meter with two references reads it: the tone taken against the sine and against the
/// cosine of the source over four whole turns, after sixty for whatever the start left.
#[test]
fn circuits_of_coils_and_capacitors_that_nobody_drew_swing_as_their_phasors_say() {
    use std::f64::consts::TAU;
    for number in 1..=120u64 {
        let mut dice = Dice::new(1000 + number);
        let nodes = 2 + dice.pick(4);
        let hertz = dice.decades(50.0, 20_000.0);
        let (omega, turn) = (TAU * hertz, 1.0 / hertz);
        let mut circuit = Circuit::new();
        let at: Vec<usize> = std::iter::once(GND).chain((0..nodes).map(|_| circuit.node())).collect();
        let mut equations = NodeEquations::new(nodes);
        // A tree of resistors, so that every node has a way to ground for what is steady.
        let mut resistors = Vec::new();
        for node in 1..=nodes {
            let (onto, ohms) = (dice.pick(node), dice.decades(100.0, 10_000.0));
            circuit.add(DeviceKind::Resistor { ohms }, &[at[node], at[onto]]);
            equations.between(node, onto, Phasor(1.0 / ohms, 0.0));
            resistors.push(ohms);
        }
        // Capacitors and coils across it, each sized against the resistors it meets so
        // that what it does is neither nothing nor everything at this frequency, and
        // nothing rings for longer than a few turns.
        for _ in 0..2 + dice.pick(nodes + 1) {
            let (a, b) = (dice.pick(nodes + 1), dice.pick(nodes + 1));
            if a == b {
                continue;
            }
            let ohms = resistors[dice.pick(resistors.len())];
            if dice.roll() < 0.6 {
                let farads = dice.decades(0.05, 3.0) / (omega * ohms);
                circuit.add(DeviceKind::Capacitor { farads }, &[at[a], at[b]]);
                equations.between(a, b, Phasor(0.0, omega * farads));
            } else {
                let henries = dice.decades(0.05, 3.0) * ohms / omega;
                let series = dice.decades(0.2, 2.0) * omega * henries;
                circuit.add(DeviceKind::Inductor { henries, series_ohms: series }, &[at[a], at[b]]);
                equations.between(a, b, Phasor(1.0, 0.0).over(Phasor(series, omega * henries)));
            }
        }
        let (plus, series, amplitude) = (1 + dice.pick(nodes), dice.decades(1.0, 1000.0), dice.decades(0.1, 20.0));
        circuit.add(
            DeviceKind::VoltageSource { wave: Waveform::Sine { offset: 0.0, amplitude, freq: hertz, phase_deg: 0.0 }, series_ohms: series },
            &[at[plus], GND],
        );
        equations.between(plus, 0, Phasor(1.0 / series, 0.0));
        equations.push(0, plus, Phasor(amplitude / series, 0.0));
        let expected = equations.solve();

        let mut sim = Simulator::new(&circuit, options(turn / 400.0)).unwrap_or_else(|error| panic!("circuit {number}: {error}"));
        let (from, until) = (60.0 * turn, 64.0 * turn);
        sim.set_stop(Some(from));
        sim.run_until(from, 10_000_000).unwrap();
        sim.keep_books();
        sim.set_stop(Some(until));
        // Against the sine and against the cosine, summed over each step by its two ends.
        let mut sums = vec![[0.0f64; 2]; nodes + 1];
        let read = |sim: &Simulator| -> Vec<[f64; 2]> {
            let angle = omega * sim.time();
            (0..=nodes).map(|node| [sim.node_voltage(at[node]) * angle.sin(), sim.node_voltage(at[node]) * angle.cos()]).collect()
        };
        let mut before = read(&sim);
        while sim.time() < until {
            let step = sim.step().unwrap();
            let now = read(&sim);
            for ((sum, before), now) in sums.iter_mut().zip(&before).zip(&now) {
                sum[0] += 0.5 * (before[0] + now[0]) * step;
                sum[1] += 0.5 * (before[1] + now[1]) * step;
            }
            before = now;
        }
        let scale = expected.iter().map(|volts| volts.size()).fold(1e-6, f64::max);
        for node in 1..=nodes {
            let got = Phasor(sums[node][0] * 2.0 / (until - from), sums[node][1] * 2.0 / (until - from));
            let off = got.minus(expected[node]).size();
            assert!(
                off <= 3e-3 * scale,
                "circuit {number} at {hertz:.0} Hz: node {node} swings as {got:?} V, and its phasor is {:?} V: {:.2} % of the largest out",
                expected[node],
                100.0 * off / scale
            );
        }
        assert_books(&sim, &circuit, &format!("circuit {number} of coils and capacitors"));
    }
}

// ---------------------------------------------------------------------------------------
// Relations. Nothing below knows the right answer: one run is held against another run of
// a circuit that was changed in a way whose effect is known beforehand. A solver can be
// wrong in a way that no worked example happens to show, and still has to keep these.
// (T. Y. Chen, S. C. Cheung and S. M. Yiu, "Metamorphic Testing: A New Approach for
// Generating Next Test Cases", 1998; `docs/RESEARCH.md`, 21.)
// ---------------------------------------------------------------------------------------

/// A part of a drawing that the dice threw, between two of its nodes. Node 0 is ground.
#[derive(Clone, Copy, Debug)]
enum Thrown {
    Resistor { a: usize, b: usize, ohms: f64 },
    Source { plus: usize, minus: usize, volts: f64, series: f64 },
    Push { from: usize, to: usize, amps: f64 },
    Diode { anode: usize, cathode: usize },
}

/// A drawing that nobody drew, and how many nodes it has beside ground: a tree of
/// resistors that reaches every node, a few more across it, sources of voltage (each with
/// something in series) and of current, and diodes where they are asked for.
fn throw_a_drawing(dice: &mut Dice, diodes: bool) -> (usize, Vec<Thrown>) {
    let nodes = 2 + dice.pick(6);
    let mut parts = Vec::new();
    for node in 1..=nodes {
        parts.push(Thrown::Resistor { a: node, b: dice.pick(node), ohms: dice.decades(10.0, 1e5) });
    }
    for _ in 0..dice.pick(nodes + 1) {
        let (a, b) = (dice.pick(nodes + 1), dice.pick(nodes + 1));
        if a != b {
            parts.push(Thrown::Resistor { a, b, ohms: dice.decades(10.0, 1e5) });
        }
    }
    let mut sources = 0;
    while sources == 0 {
        for _ in 0..1 + dice.pick(3) {
            let (plus, minus) = (1 + dice.pick(nodes), dice.pick(nodes + 1));
            if plus != minus {
                parts.push(Thrown::Source { plus, minus, volts: dice.roll() * 30.0 - 15.0, series: dice.decades(0.1, 1000.0) });
                sources += 1;
            }
        }
    }
    for _ in 0..dice.pick(3) {
        let (from, to) = (dice.pick(nodes + 1), dice.pick(nodes + 1));
        if from != to {
            parts.push(Thrown::Push { from, to, amps: dice.decades(1e-5, 0.05) });
        }
    }
    if diodes {
        for _ in 0..1 + dice.pick(3) {
            let (anode, cathode) = (dice.pick(nodes + 1), dice.pick(nodes + 1));
            if anode != cathode {
                parts.push(Thrown::Diode { anode, cathode });
            }
        }
    }
    (nodes, parts)
}

/// The numbers from nothing up to `count`, in an order the dice choose.
fn shuffled(dice: &mut Dice, count: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..count).collect();
    for last in (1..count).rev() {
        order.swap(last, dice.pick(last + 1));
    }
    order
}

/// Options under which a circuit that does not move is solved as far as the arithmetic
/// goes, so that two ways of drawing it can be held to each other closely.
fn closely() -> SimOptions {
    SimOptions { dt_max: 1e-4, reltol: 1e-10, vntol: 1e-12, abstol: 1e-15, ..SimOptions::default() }
}

/// Where every node of a drawing stands once it is built and has settled. Its parts are
/// put into the circuit in `order`, and node n of the drawing is the `named[n - 1]`-th
/// node the circuit makes.
fn settled(nodes: usize, parts: &[Thrown], order: &[usize], named: &[usize]) -> Vec<f64> {
    let mut circuit = Circuit::new();
    let made: Vec<usize> = (0..nodes).map(|_| circuit.node()).collect();
    let at = |node: usize| if node == 0 { GND } else { made[named[node - 1]] };
    for &index in order {
        match parts[index] {
            Thrown::Resistor { a, b, ohms } => circuit.add(DeviceKind::Resistor { ohms }, &[at(a), at(b)]),
            Thrown::Source { plus, minus, volts, series } => circuit.add(DeviceKind::VoltageSource { wave: Waveform::Dc(volts), series_ohms: series }, &[at(plus), at(minus)]),
            Thrown::Push { from, to, amps } => circuit.add(DeviceKind::CurrentSource { wave: Waveform::Dc(amps) }, &[at(from), at(to)]),
            Thrown::Diode { anode, cathode } => circuit.add(DeviceKind::Diode(DiodeModel::signal()), &[at(anode), at(cathode)]),
        };
    }
    let mut sim = Simulator::new(&circuit, closely()).unwrap_or_else(|error| panic!("{parts:?}: {error}"));
    sim.run_until(1e-3, 100_000).unwrap_or_else(|error| panic!("{parts:?}: {error}"));
    let as_thrown = |places: &[usize]| places.iter().enumerate().all(|(place, &index)| place == index);
    if as_thrown(order) && as_thrown(named) {
        written_for_a_second_opinion(&circuit, &sim);
    }
    std::iter::once(0.0).chain((1..=nodes).map(|node| sim.node_voltage(at(node)))).collect()
}

/// Where `KISLAP_SECOND` names a folder, a drawing that has settled is written into it
/// as it was thrown, and `tools/second_opinion.py` has ngspice solve it too: a drawing
/// that nobody drew and nobody worked out, held against another program. It has nothing
/// in it that takes time, so wherever it stands it is at rest.
fn written_for_a_second_opinion(circuit: &Circuit, sim: &Simulator) {
    let Some(folder) = std::env::var_os("KISLAP_SECOND") else {
        return;
    };
    let volts: Vec<f64> = (0..circuit.node_count).map(|node| sim.node_voltage(node)).collect();
    let amps = vec![0.0; circuit.devices.len()];
    let test = std::thread::current().name().unwrap_or("unnamed").to_owned();
    let stand = crate::spice::Stand {
        time: sim.time(),
        volts: &volts,
        amps: &amps,
    };
    let told = crate::spice::Told {
        test: &test,
        rest: true,
        touched: false,
        changed: false,
        alone: true,
    };
    let text = crate::spice::written_down(&circuit.devices, &stand, &told);
    crate::spice::kept(std::path::Path::new(&folder), &test, &text).expect("the folder for a second opinion can be written to");
}

/// A drawing as it was thrown: its parts in the order they were thrown, its nodes as numbered.
fn as_thrown(nodes: usize, parts: &[Thrown]) -> Vec<f64> {
    let (order, named): (Vec<usize>, Vec<usize>) = ((0..parts.len()).collect(), (0..nodes).collect());
    settled(nodes, parts, &order, &named)
}

/// The largest voltage among these, and never less than a millivolt.
fn largest(volts: &[f64]) -> f64 {
    volts.iter().fold(1e-3, |most, volts| most.max(volts.abs()))
}

/// The order in which a circuit is drawn, and the numbers its nodes happen to get, are
/// not the circuit. Three hundred drawings, half of them with diodes, are each built a
/// second time with their parts in another order and their nodes numbered otherwise:
/// every node stands where it stood. A solver whose answer leans on the order of its
/// rows, or on what a part left behind for the next, fails here.
#[test]
fn a_circuit_drawn_in_another_order_stands_where_it_stood() {
    for number in 1..=300u64 {
        let mut dice = Dice::new(7000 + number);
        let diodes = number % 2 == 0;
        let (nodes, parts) = throw_a_drawing(&mut dice, diodes);
        let first = as_thrown(nodes, &parts);
        let (order, named) = (shuffled(&mut dice, parts.len()), shuffled(&mut dice, nodes));
        let second = settled(nodes, &parts, &order, &named);
        let allowed = if diodes { 1e-7 * largest(&first) + 1e-8 } else { 1e-9 * largest(&first) + 1e-11 };
        for node in 1..=nodes {
            assert!((first[node] - second[node]).abs() <= allowed, "drawing {number}: node {node} stood at {} V, and at {} V drawn in another order\n{parts:?}", first[node], second[node]);
        }
    }
}

/// A circuit of resistors and sources keeps its proportions. With every source two and
/// a half times as large and the other way round, every voltage is that. With every
/// resistance a tenth and every source of current ten times as large, every voltage is
/// what it was. And what all the sources do together is the sum of what each does alone,
/// the others at nothing: two hundred drawings, each held to itself three ways.
#[test]
fn a_circuit_of_resistors_keeps_its_proportions() {
    for number in 1..=200u64 {
        let mut dice = Dice::new(8000 + number);
        let (nodes, parts) = throw_a_drawing(&mut dice, false);
        let base = as_thrown(nodes, &parts);
        let scale = largest(&base);

        let times = -2.5;
        let louder: Vec<Thrown> = parts
            .iter()
            .map(|part| match *part {
                Thrown::Source { plus, minus, volts, series } => Thrown::Source { plus, minus, volts: times * volts, series },
                Thrown::Push { from, to, amps } => Thrown::Push { from, to, amps: times * amps },
                other => other,
            })
            .collect();
        let got = as_thrown(nodes, &louder);
        for node in 1..=nodes {
            assert!((got[node] - times * base[node]).abs() <= 1e-9 * scale * times.abs() + 1e-11, "drawing {number}: node {node} at {} V with every source {times} times as large, and {} V before", got[node], base[node]);
        }

        // The leak of every node to ground is the solver's and is not made larger with
        // the rest: it is a millionth of a millionth of a siemens, and felt by that much.
        let lower: Vec<Thrown> = parts
            .iter()
            .map(|part| match *part {
                Thrown::Resistor { a, b, ohms } => Thrown::Resistor { a, b, ohms: 0.1 * ohms },
                Thrown::Source { plus, minus, volts, series } => Thrown::Source { plus, minus, volts, series: 0.1 * series },
                Thrown::Push { from, to, amps } => Thrown::Push { from, to, amps: 10.0 * amps },
                other => other,
            })
            .collect();
        let got = as_thrown(nodes, &lower);
        for node in 1..=nodes {
            assert!((got[node] - base[node]).abs() <= 2e-6 * scale + 1e-9, "drawing {number}: node {node} at {} V with every resistance a tenth, and {} V before", got[node], base[node]);
        }

        let mut sum = vec![0.0; nodes + 1];
        let mut most = scale;
        for (index, part) in parts.iter().enumerate() {
            if !matches!(part, Thrown::Source { .. } | Thrown::Push { .. }) {
                continue;
            }
            let alone: Vec<Thrown> = parts
                .iter()
                .enumerate()
                .map(|(other, part)| match *part {
                    Thrown::Source { plus, minus, series, .. } if other != index => Thrown::Source { plus, minus, volts: 0.0, series },
                    Thrown::Push { from, to, .. } if other != index => Thrown::Push { from, to, amps: 0.0 },
                    kept => kept,
                })
                .collect();
            let does = as_thrown(nodes, &alone);
            most = most.max(largest(&does));
            for node in 1..=nodes {
                sum[node] += does[node];
            }
        }
        for node in 1..=nodes {
            assert!((sum[node] - base[node]).abs() <= 1e-9 * most + 1e-11, "drawing {number}: node {node} at {} V, and its sources one at a time add up to {} V", base[node], sum[node]);
        }
    }
}

/// A network of resistors is the same from either end: a milliampere pushed into one
/// node raises another by as much as the same milliampere pushed into that one raises
/// the first (reciprocity). Two hundred networks, two nodes of each.
#[test]
fn a_network_of_resistors_is_the_same_from_either_end() {
    for number in 1..=200u64 {
        let mut dice = Dice::new(9000 + number);
        let (nodes, parts) = throw_a_drawing(&mut dice, false);
        let resistors: Vec<Thrown> = parts.into_iter().filter(|part| matches!(part, Thrown::Resistor { .. })).collect();
        let (here, there) = (1 + dice.pick(nodes), 1 + dice.pick(nodes));
        if here == there {
            continue;
        }
        let raised = |into: usize, read: usize| {
            let mut with = resistors.clone();
            with.push(Thrown::Push { from: 0, to: into, amps: 1e-3 });
            as_thrown(nodes, &with)[read]
        };
        let (one, other) = (raised(here, there), raised(there, here));
        assert!((one - other).abs() <= 1e-9 * one.abs().max(other.abs()) + 1e-13, "network {number}: {one} V at node {there} for a milliampere into node {here}, and {other} V the other way round");
    }
}

/// A circuit turned over stands turned over. With every source the other way round and
/// every diode turned, every voltage is as large and the other way: a hundred and fifty
/// drawings with diodes. And the same for a stage with a transistor, built once with an
/// NPN and once with a PNP that is its like, and for one with a MOSFET of either kind.
/// A model that is right one way round and wrong the other fails here.
#[test]
fn a_circuit_turned_over_stands_turned_over() {
    for number in 1..=150u64 {
        let mut dice = Dice::new(10_000 + number);
        let (nodes, parts) = throw_a_drawing(&mut dice, true);
        let base = as_thrown(nodes, &parts);
        let turned: Vec<Thrown> = parts
            .iter()
            .map(|part| match *part {
                Thrown::Source { plus, minus, volts, series } => Thrown::Source { plus, minus, volts: -volts, series },
                Thrown::Push { from, to, amps } => Thrown::Push { from, to, amps: -amps },
                Thrown::Diode { anode, cathode } => Thrown::Diode { anode: cathode, cathode: anode },
                other => other,
            })
            .collect();
        let got = as_thrown(nodes, &turned);
        for node in 1..=nodes {
            assert!((got[node] + base[node]).abs() <= 1e-7 * largest(&base) + 1e-8, "drawing {number}: node {node} at {} V, and at {} V turned over\n{parts:?}", base[node], got[node]);
        }
    }

    // A stage with its base on a divider, a resistor above its collector and one below
    // its emitter: where its three legs stand.
    let stage = |npn: bool| {
        let way = if npn { 1.0 } else { -1.0 };
        let mut circuit = Circuit::new();
        let (supply, base, collector, emitter) = (circuit.node(), circuit.node(), circuit.node(), circuit.node());
        circuit.add(dc_source(way * 9.0), &[supply, GND]);
        circuit.add(DeviceKind::Resistor { ohms: 47_000.0 }, &[supply, base]);
        circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[base, GND]);
        circuit.add(DeviceKind::Resistor { ohms: 2200.0 }, &[supply, collector]);
        circuit.add(DeviceKind::Resistor { ohms: 470.0 }, &[emitter, GND]);
        circuit.add(DeviceKind::Bjt(BjtModel { npn, ..BjtModel::npn_small_signal() }), &[collector, base, emitter]);
        let mut sim = Simulator::new(&circuit, closely()).unwrap();
        sim.run_until(2e-3, 100_000).unwrap();
        [sim.node_voltage(base), sim.node_voltage(collector), sim.node_voltage(emitter)]
    };
    let (one, other) = (stage(true), stage(false));
    assert!((1.0..2.0).contains(&one[0]) && (3.0..8.5).contains(&one[1]) && (0.4..1.4).contains(&one[2]), "the stage does not amplify: {one:?}");
    for leg in 0..3 {
        assert!((one[leg] + other[leg]).abs() < 1e-7, "leg {leg}: {} V with an NPN and {} V with a PNP", one[leg], other[leg]);
    }

    // A MOSFET with its gate on a divider and a resistor above its drain, small enough
    // that it neither shuts nor opens wide.
    let switch = |n_channel: bool| {
        let way = if n_channel { 1.0 } else { -1.0 };
        let mut circuit = Circuit::new();
        let (supply, gate, drain) = (circuit.node(), circuit.node(), circuit.node());
        circuit.add(dc_source(way * 12.0), &[supply, GND]);
        circuit.add(DeviceKind::Resistor { ohms: 100_000.0 }, &[supply, gate]);
        circuit.add(DeviceKind::Resistor { ohms: 33_000.0 }, &[gate, GND]);
        circuit.add(DeviceKind::Resistor { ohms: 100.0 }, &[supply, drain]);
        circuit.add(DeviceKind::Mosfet(MosModel { n_channel, ..MosModel::n_small_signal() }), &[drain, gate, GND]);
        let mut sim = Simulator::new(&circuit, closely()).unwrap();
        sim.run_until(2e-3, 100_000).unwrap();
        [sim.node_voltage(gate), sim.node_voltage(drain)]
    };
    let (one, other) = (switch(true), switch(false));
    assert!((2.9..3.1).contains(&one[0]) && (0.1..11.9).contains(&one[1]), "the MOSFET is neither on nor off: {one:?}");
    for leg in 0..2 {
        assert!((one[leg] + other[leg]).abs() < 1e-7, "leg {leg}: {} V with an N-channel and {} V with a P-channel", one[leg], other[leg]);
    }
}

/// Options with which the solver takes the steps it is allowed and no shorter ones: what
/// it would cut a step for is set out of reach.
fn in_even_steps(dt: f64) -> SimOptions {
    SimOptions { dt_max: dt, lte_rel: 1e12, lte_abs_v: 1e12, lte_abs_i: 1e12, lte_abs_q: 1e12, ..SimOptions::default() }
}

/// Everything that takes time made slower by the same factor: every capacitor and every
/// coil that many times as large, the source that many times as slow, the steps that many
/// times as long, the longest of them and the shortest. What stands anywhere after that
/// many times the time is what stood there before. A filter of two capacitors and a coil, as it is, ten times as slow and ten
/// times as fast.
#[test]
fn a_circuit_made_slower_does_the_same_more_slowly() {
    let run = |slower: f64| {
        let mut circuit = Circuit::new();
        let (input, first, second) = (circuit.node(), circuit.node(), circuit.node());
        circuit.add(DeviceKind::VoltageSource { wave: Waveform::Sine { offset: 0.0, amplitude: 5.0, freq: 1000.0 / slower, phase_deg: 0.0 }, series_ohms: 0.0 }, &[input, GND]);
        circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[input, first]);
        circuit.add(DeviceKind::Capacitor { farads: 100e-9 * slower }, &[first, GND]);
        circuit.add(DeviceKind::Inductor { henries: 10e-3 * slower, series_ohms: 5.0 }, &[first, second]);
        circuit.add(DeviceKind::Resistor { ohms: 470.0 }, &[second, GND]);
        circuit.add(DeviceKind::Capacitor { farads: 47e-9 * slower }, &[second, GND]);
        // The shortest step the solver may take is a time as well, and it begins from it.
        let options = SimOptions { dt_min: 1e-13 * slower, ..in_even_steps(2e-6 * slower) };
        let mut sim = Simulator::new(&circuit, options).unwrap();
        let mut seen = Vec::new();
        // The solver runs until it is past a moment, by a part of a step. The moments
        // asked for here lie in the middle of a step, so that the same number of steps
        // is past each of them however the last figure of the clock happens to fall.
        for sample in 1..=8 {
            sim.run_until(f64::from(sample) * 0.2931e-3 * slower, 10_000_000).unwrap();
            seen.push((sim.time() / slower, sim.node_voltage(first), sim.node_voltage(second)));
        }
        seen
    };
    let (as_it_is, slow, fast) = (run(1.0), run(10.0), run(0.1));
    assert!(as_it_is.iter().any(|(_, first, second)| first.abs() > 1.0 && second.abs() > 0.3), "nothing moves in it: {as_it_is:?}");
    for (sample, &(when, first, second)) in as_it_is.iter().enumerate() {
        for (name, other) in [("ten times as slow", &slow), ("ten times as fast", &fast)] {
            let (then, one, two) = other[sample];
            assert!((then - when).abs() < 1e-12 * when, "sample {sample}: read at {when} s as it is, and at {then} s of its own time {name}");
            assert!((one - first).abs() < 1e-9 && (two - second).abs() < 1e-9, "sample {sample}: {first} V and {second} V as it is, {one} V and {two} V {name}");
        }
    }
}

/// Half the step is a quarter of the error: the method is of the second order, and what
/// it gets wrong has to fall as that says. A capacitor of 1 µF charged through 1 kΩ by a
/// sine of 100 Hz from rest stands at (sin ωt - ωτ cos ωt + ωτ e^(-t/τ)) / (1 + (ωτ)²)
/// volts for each volt of the sine. The solver is run in even steps of 100, 50 and 25 µs,
/// and the largest it is off by at fourteen moments is taken each time. A slip in one
/// coefficient of the method can leave every answer within its tolerance and still shows
/// here, as an order that is no longer two.
/// (P. J. Roache, "Verification and Validation in Computational Science and Engineering",
/// 1998, on the observed order of accuracy.)
#[test]
fn half_the_step_is_a_quarter_of_the_error() {
    let (ohms, farads, hertz) = (1000.0, 1e-6, 100.0);
    let (tau, omega) = (ohms * farads, 2.0 * std::f64::consts::PI * hertz);
    let exact = |t: f64| ((omega * t).sin() - omega * tau * (omega * t).cos() + omega * tau * (-t / tau).exp()) / (1.0 + (omega * tau).powi(2));
    let off_by = |dt: f64| {
        let mut circuit = Circuit::new();
        let (input, output) = (circuit.node(), circuit.node());
        circuit.add(DeviceKind::VoltageSource { wave: Waveform::Sine { offset: 0.0, amplitude: 1.0, freq: hertz, phase_deg: 0.0 }, series_ohms: 0.0 }, &[input, GND]);
        circuit.add(DeviceKind::Resistor { ohms }, &[input, output]);
        circuit.add(DeviceKind::Capacitor { farads }, &[output, GND]);
        let mut sim = Simulator::new(&circuit, in_even_steps(dt)).unwrap();
        let mut worst: f64 = 0.0;
        for sample in 1..=14 {
            let t = f64::from(sample) * 0.5e-3;
            sim.run_until(t, 1_000_000).unwrap();
            worst = worst.max((sim.node_voltage(output) - exact(sim.time())).abs());
        }
        worst
    };
    let errors = [off_by(100e-6), off_by(50e-6), off_by(25e-6)];
    assert!(errors[0] < 2e-3 && errors[2] > 1e-9, "the errors are not ones of the method: {errors:?}");
    for pair in errors.windows(2) {
        let order = (pair[0] / pair[1]).log2();
        assert!((1.7..2.4).contains(&order), "half the step took the error from {} V to {} V: an order of {order}, where the method has two", pair[0], pair[1]);
    }
}


/// A potentiometer is its track cut in two by its wiper: the share of the track between its
/// first leg and the wiper is where the wiper stands. Only the books of a circuit with one
/// in it were kept; nothing held what it divides to a figure. One of the changes that were
/// made to the solver on purpose, to see whether a test would notice, cut the track
/// somewhere else, and none did.
#[test]
fn a_potentiometer_divides_by_where_its_wiper_stands() {
    let build = |wiper: f64, load: Option<f64>| {
        let mut circuit = Circuit::new();
        let (top, tap) = (circuit.node(), circuit.node());
        circuit.add(dc_source(10.0), &[top, GND]);
        let knob = circuit.add(DeviceKind::Potentiometer { ohms: 10_000.0, wiper }, &[top, GND, tap]);
        if let Some(ohms) = load {
            circuit.add(DeviceKind::Resistor { ohms }, &[tap, GND]);
        }
        let mut sim = Simulator::new(&circuit, options(1e-3)).unwrap();
        sim.keep_books();
        sim.run_until(5e-3, 1000).unwrap();
        assert_books(&sim, &circuit, "a potentiometer");
        (sim.node_voltage(tap), [sim.pin_current(knob, 0), sim.pin_current(knob, 1), sim.pin_current(knob, 2)], sim.heat_power(knob))
    };
    // Ten volts across ten kilohms and nothing on the wiper: it shows what lies below it.
    // At either end half an ohm of the track is left, as there is on a real one.
    for (wiper, volts) in [(0.0, 10.0 * 10_000.0 / 10_000.5), (0.25, 7.5), (0.5, 5.0), (0.9, 1.0), (1.0, 10.0 * 0.5 / 10_000.5)] {
        let (tap, _, _) = build(wiper, None);
        assert_close(tap, volts, 1e-6, &format!("the wiper at {wiper}"));
    }
    // Half way, with ten kilohms from the wiper to ground: 5 kΩ above, and 5 kΩ beside
    // 10 kΩ below, which is 3333.3 Ω. Four volts, 1.2 mA in at the top, 0.8 mA out at the
    // bottom and 0.4 mA out at the wiper; 7.2 mW in the upper half and 3.2 mW in the lower.
    let (tap, legs, heat) = build(0.5, Some(10_000.0));
    assert_close(tap, 4.0, 1e-6, "the wiper under a load");
    assert_close(legs[0], 1.2e-3, 1e-6, "into the top of the track");
    assert_close(legs[1], -0.8e-3, 1e-6, "out of the bottom of the track");
    assert_close(legs[2], -0.4e-3, 1e-6, "out of the wiper");
    assert_close(heat, 10.4e-3, 1e-6, "the heat of the track");
    // A quarter of the way, loaded the same: 2.5 kΩ above, 7.5 kΩ beside 10 kΩ below.
    let below = 7500.0 * 10_000.0 / 17_500.0;
    let (tap, _, _) = build(0.25, Some(10_000.0));
    assert_close(tap, 10.0 * below / (2500.0 + below), 1e-6, "a quarter of the way under a load");
}

/// A reflective sensor or an optocoupler whose transistor does not stand on ground: its
/// emitter rides on the resistor it feeds, and its LED sits between two resistors. Every
/// test of one had both at ground, where the voltage across the transistor is the voltage
/// at its collector, and its heat could be reckoned from the wrong legs without a test
/// saying so. Here the currents at its four legs and its heat are held to what the
/// resistors around it say, with the transistor passing all of its light and with it all
/// but shut across, and its books are kept.
#[test]
fn an_opto_that_rides_on_what_it_feeds_passes_what_its_light_says() {
    use crate::device::OptoModel;
    for (transfer, collector_ohms, all_of_it) in [(0.1, 10.0, true), (0.5, 10_000.0, false)] {
        let mut circuit = Circuit::new();
        let (supply, anode, cathode, collector, emitter) = (circuit.node(), circuit.node(), circuit.node(), circuit.node(), circuit.node());
        circuit.add(dc_source(5.0), &[supply, GND]);
        circuit.add(DeviceKind::Resistor { ohms: 220.0 }, &[supply, anode]);
        circuit.add(DeviceKind::Resistor { ohms: 100.0 }, &[cathode, GND]);
        circuit.add(DeviceKind::Resistor { ohms: collector_ohms }, &[supply, collector]);
        circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[emitter, GND]);
        let sensor = circuit.add(DeviceKind::Opto(OptoModel { led: DiodeModel::led(1.2), transfer }), &[anode, cathode, collector, emitter]);
        let mut sim = Simulator::new(&circuit, options(1e-5)).unwrap();
        sim.keep_books();
        sim.run_until(2e-3, 100_000).unwrap();
        assert_eq!(sim.stats().nonconverged, 0);
        assert_books(&sim, &circuit, "an opto that rides on what it feeds");
        let volts = |node| sim.node_voltage(node);
        // What the resistors say goes through the LED and through the transistor.
        let lit = (5.0 - volts(anode)) / 220.0;
        let passed = volts(emitter) / 1000.0;
        assert!(lit > 8e-3 && lit < 13e-3, "{lit}");
        assert_close(volts(cathode) / 100.0, lit, 1e-6, "what leaves the LED is what entered it");
        assert_close((5.0 - volts(collector)) / collector_ohms, passed, 1e-5, "what leaves the transistor is what entered it");
        assert_close(sim.pin_current(sensor, 0), lit, 1e-6, "into the anode");
        assert_close(sim.pin_current(sensor, 1), -lit, 1e-6, "out of the cathode");
        assert_close(sim.pin_current(sensor, 2), passed, 1e-5, "into the collector");
        assert_close(sim.pin_current(sensor, 3), -passed, 1e-5, "out of the emitter");
        let across = volts(collector) - volts(emitter);
        if all_of_it {
            // With volts across it, it passes its share of the light.
            assert!(across > 3.0, "{across}");
            assert_close(passed, transfer * lit, 1e-5, "all of its light");
        } else {
            // The resistors let through less than a tenth of what the light asks for, so the
            // transistor is all but shut across: 5 V over 11 kΩ, and what is left across it
            // is what its knee says passes that much.
            assert!(across > 0.0 && across < 0.05, "{across}");
            assert_close(passed, (5.0 - across) / 11_000.0, 1e-5, "what the two resistors let through");
            assert_close(passed, transfer * lit * (across / 0.15).tanh() + 1e-9 * across, 1e-4, "what its knee passes");
        }
        let heat = (volts(anode) - volts(cathode)) * lit + across * passed;
        assert_close(sim.heat_power(sensor), heat, 1e-5, "its heat");
    }
}

/// An op-amp on one supply with ten kilohms from its output to ground: following the
/// voltage at its first input, or comparing it with half the supply. The circuit, run until
/// it stands, and the node of its output.
fn op_amp_on(model: OpAmpModel, supply: f64, input: f64, follows: bool) -> (Simulator, Circuit, usize) {
    let mut circuit = Circuit::new();
    let (rail, plus, out) = (circuit.node(), circuit.node(), circuit.node());
    circuit.add(dc_source(supply), &[rail, GND]);
    circuit.add(dc_source(input), &[plus, GND]);
    let minus = if follows {
        out
    } else {
        let half = circuit.node();
        circuit.add(dc_source(0.5 * supply), &[half, GND]);
        half
    };
    circuit.add(DeviceKind::OpAmp(model), &[plus, minus, out, rail, GND]);
    circuit.add(DeviceKind::Resistor { ohms: 10_000.0 }, &[out, GND]);
    let mut sim = Simulator::new(&circuit, options(1e-5)).unwrap();
    sim.keep_books();
    sim.run_until(20e-3, 1_000_000).unwrap();
    (sim, circuit, out)
}

/// The output of an op-amp never leaves its own supply, whatever the supply is and whatever
/// stands at its inputs: not with volts to spare, and not with less supply than the part
/// loses at its two rails together, where it cannot work at all. Where it can work, a
/// follower gives its input back as far as the sheet lets its output go, and a comparator
/// stops where the sheet says: short of each rail by what the part loses there, less what
/// its own output resistance loses into ten kilohms.
#[test]
fn the_output_of_an_op_amp_stays_inside_its_supply() {
    let models = [("LM741", OpAmpModel::lm741()), ("LM358", OpAmpModel::lm358()), ("TL072", OpAmpModel::tl072())];
    for (name, model) in models {
        for supply in [0.6, 1.2, 1.5, 2.0, 3.0, 3.5, 5.0, 12.0, 30.0] {
            for share in [0.0, 0.3, 0.5, 0.7, 1.0] {
                for follows in [true, false] {
                    let input = share * supply;
                    let (sim, circuit, out) = op_amp_on(model, supply, input, follows);
                    let stands = sim.node_voltage(out);
                    let what = format!("{name} on {supply} V with {input} V at its input, {}", if follows { "following" } else { "comparing" });
                    assert_eq!(sim.stats().nonconverged, 0, "{what}");
                    assert_books(&sim, &circuit, &what);
                    assert!((-1e-9..=supply + 1e-9).contains(&stands), "{what}: its output stands at {stands} V");
                    let (high, low) = (supply - model.drop_high, model.drop_low);
                    if high < low {
                        continue;
                    }
                    let loaded = 10_000.0 / (10_000.0 + model.rout);
                    let expected = if follows {
                        input.clamp(low * loaded, high * loaded)
                    } else if share > 0.5 {
                        high * loaded
                    } else if share < 0.5 {
                        low * loaded
                    } else {
                        continue;
                    };
                    assert!((stands - expected).abs() < 2e-3, "{what}: its output stands at {stands} V, and the sheet says {expected} V");
                }
            }
        }
    }
}

/// An op-amp with less supply than it loses at its two rails together cannot work. A 741
/// stops 1.5 V short of either rail, so on 2 V there is nowhere for its output to go: it
/// rests half way, and all its input stage can do moves it a millivolt. An LM358 stops
/// 1.5 V short of the upper rail and reaches the lower one, so half way between its two
/// stops lies below ground on one cell of 1.2 V: it rests a millivolt inside its lower
/// rail, and not beyond it. It did rest beyond it, 0.43 V below ground on 0.6 V, until
/// every op-amp was tried on every supply. The node inside the part, where its gain is
/// made, adds up in every case.
#[test]
fn an_op_amp_with_too_little_supply_rests_inside_it() {
    let upside_down = OpAmpModel { drop_high: 0.02, drop_low: 1.5, ..OpAmpModel::lm358() };
    let cases = [
        ("a 741 on two volts", OpAmpModel::lm741(), 2.0, 1.0),
        // Half way between where it stops short of 1.5 V and where it stops above ground.
        ("an LM358 on one and a half volts", OpAmpModel::lm358(), 1.5, 0.01),
        ("an LM358 on one cell of 1.2 V", OpAmpModel::lm358(), 1.2, 0.001),
        ("an LM358 on 0.6 V", OpAmpModel::lm358(), 0.6, 0.001),
        // One that reaches its upper rail and not its lower rests just inside the upper.
        ("its mirror on 1.2 V", upside_down, 1.2, 1.199),
    ];
    for (what, model, supply, rests) in cases {
        // What its own output resistance loses into ten kilohms.
        let expected = rests * 10_000.0 / (10_000.0 + model.rout);
        for (share, follows) in [(0.0, true), (0.5, true), (1.0, true), (0.0, false), (0.5, false), (1.0, false)] {
            let (sim, circuit, out) = op_amp_on(model, supply, share * supply, follows);
            assert_eq!(sim.stats().nonconverged, 0, "{what}");
            assert_books(&sim, &circuit, what);
            let stands = sim.node_voltage(out);
            // With the same voltage at both inputs nothing pushes it from where it rests.
            // With anything else there, all the input stage gives moves it a millivolt.
            let reach = if share == 0.5 && !follows { 1e-6 } else { 1.1e-3 };
            assert!((stands - expected).abs() <= reach, "{what}, with {share} of it at its input: its output stands at {stands} V and rests at {expected} V");
            assert!((-1e-9..=supply + 1e-9).contains(&stands), "{what}: its output stands at {stands} V");
        }
    }
}
