//! Circuit elements and the physics of each one.

use std::f64::consts::TAU;

/// Thermal voltage kT/q at 27 °C.
pub const VT: f64 = 0.025_852;
/// A tiny conductance that keeps floating nodes and reverse-biased junctions solvable.
pub const GMIN: f64 = 1e-12;
/// The reference node.
pub const GND: usize = 0;

/// Share of a period that a square or sawtooth edge takes. Real generators have finite edges,
/// and a continuous waveform keeps the integration well behaved.
pub(crate) const EDGE: f64 = 0.002;

/// A source waveform. For voltage sources the values are volts, for current sources amperes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Waveform {
    Dc(f64),
    Sine {
        offset: f64,
        amplitude: f64,
        freq: f64,
        phase_deg: f64,
    },
    /// Swings between `offset - amplitude` and `offset + amplitude`; `duty` is the high share.
    Square {
        offset: f64,
        amplitude: f64,
        freq: f64,
        duty: f64,
    },
    Triangle {
        offset: f64,
        amplitude: f64,
        freq: f64,
    },
    Sawtooth {
        offset: f64,
        amplitude: f64,
        freq: f64,
    },
    /// An amplitude-modulated carrier, as a broadcast station sends it: a sine at `freq`
    /// whose amplitude follows a second, slower sine at `tone`. `depth` is how far the
    /// amplitude swings, from 0 (none) to 1 (down to nothing and up to double).
    Am {
        amplitude: f64,
        freq: f64,
        tone: f64,
        depth: f64,
    },
}

fn phase(t: f64, freq: f64) -> f64 {
    let cycles = t * freq;
    cycles - cycles.floor()
}

pub(crate) fn square_duty(duty: f64) -> f64 {
    duty.clamp(2.0 * EDGE, 1.0 - 2.0 * EDGE)
}

impl Waveform {
    pub fn value(&self, t: f64) -> f64 {
        match *self {
            Waveform::Dc(level) => level,
            Waveform::Sine {
                offset,
                amplitude,
                freq,
                phase_deg,
            } => offset + amplitude * (TAU * freq * t + phase_deg.to_radians()).sin(),
            Waveform::Square {
                offset,
                amplitude,
                freq,
                duty,
            } => {
                if freq <= 0.0 {
                    return offset + amplitude;
                }
                let position = phase(t, freq);
                let duty = square_duty(duty);
                let level = if position < EDGE {
                    position / EDGE
                } else if position < duty {
                    1.0
                } else if position < duty + EDGE {
                    1.0 - (position - duty) / EDGE
                } else {
                    0.0
                };
                offset + amplitude * (2.0 * level - 1.0)
            }
            Waveform::Triangle {
                offset,
                amplitude,
                freq,
            } => {
                if freq <= 0.0 {
                    return offset;
                }
                let position = phase(t, freq);
                let level = if position < 0.25 {
                    4.0 * position
                } else if position < 0.75 {
                    2.0 - 4.0 * position
                } else {
                    4.0 * position - 4.0
                };
                offset + amplitude * level
            }
            Waveform::Sawtooth {
                offset,
                amplitude,
                freq,
            } => {
                if freq <= 0.0 {
                    return offset;
                }
                let position = phase(t, freq);
                let rise = 1.0 - EDGE;
                let level = if position < rise {
                    2.0 * position / rise - 1.0
                } else {
                    1.0 - 2.0 * (position - rise) / EDGE
                };
                offset + amplitude * level
            }
            Waveform::Am {
                amplitude,
                freq,
                tone,
                depth,
            } => {
                let envelope = 1.0 + depth.clamp(0.0, 1.0) * (TAU * tone * t).sin();
                amplitude * envelope * (TAU * freq * t).sin()
            }
        }
    }

    pub fn frequency(&self) -> Option<f64> {
        match *self {
            Waveform::Dc(_) => None,
            Waveform::Sine { freq, .. }
            | Waveform::Square { freq, .. }
            | Waveform::Triangle { freq, .. }
            | Waveform::Sawtooth { freq, .. }
            | Waveform::Am { freq, .. } => (freq > 0.0).then_some(freq),
        }
    }

    /// The mean level over a period.
    pub fn mean(&self) -> f64 {
        match *self {
            Waveform::Dc(level) => level,
            Waveform::Sine { offset, .. }
            | Waveform::Triangle { offset, .. }
            | Waveform::Sawtooth { offset, .. } => offset,
            Waveform::Am { .. } => 0.0,
            Waveform::Square {
                offset,
                amplitude,
                duty,
                ..
            } => offset + amplitude * (2.0 * square_duty(duty) - 1.0),
        }
    }

    /// The largest magnitude the waveform reaches.
    pub fn peak(&self) -> f64 {
        match *self {
            Waveform::Dc(level) => level.abs(),
            Waveform::Sine {
                offset, amplitude, ..
            }
            | Waveform::Square {
                offset, amplitude, ..
            }
            | Waveform::Triangle {
                offset, amplitude, ..
            }
            | Waveform::Sawtooth {
                offset, amplitude, ..
            } => offset.abs() + amplitude.abs(),
            Waveform::Am {
                amplitude, depth, ..
            } => amplitude.abs() * (1.0 + depth.clamp(0.0, 1.0)),
        }
    }

    /// The next corner of a piecewise-linear waveform after `t`. The solver lands a step exactly
    /// on it so that edges stay sharp.
    pub fn next_breakpoint(&self, t: f64) -> Option<f64> {
        let (freq, corners, count): (f64, [f64; 4], usize) = match *self {
            Waveform::Dc(_) | Waveform::Sine { .. } | Waveform::Am { .. } => return None,
            Waveform::Square { freq, duty, .. } => {
                let duty = square_duty(duty);
                (freq, [0.0, EDGE, duty, duty + EDGE], 4)
            }
            Waveform::Triangle { freq, .. } => (freq, [0.25, 0.75, 0.0, 0.0], 2),
            Waveform::Sawtooth { freq, .. } => (freq, [0.0, 1.0 - EDGE, 0.0, 0.0], 2),
        };
        if freq <= 0.0 {
            return None;
        }
        let period = 1.0 / freq;
        let cycle = (t * freq).floor();
        for cycle in [cycle, cycle + 1.0] {
            for corner in &corners[..count] {
                let time = (cycle + corner) * period;
                if time > t + 1e-9 * period {
                    return Some(time);
                }
            }
        }
        None
    }

    /// An upper bound on the time step so that the waveform itself is sampled finely enough.
    pub fn max_step(&self) -> Option<f64> {
        match *self {
            Waveform::Sine { freq, .. } | Waveform::Am { freq, .. } if freq > 0.0 => {
                Some(1.0 / (64.0 * freq))
            }
            _ => None,
        }
    }
}

/// A junction diode with series resistance and optional reverse breakdown. LEDs use the same
/// model with their own parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiodeModel {
    /// Saturation current, A.
    pub is: f64,
    /// Emission coefficient.
    pub n: f64,
    /// Series resistance, Ω.
    pub rs: f64,
    /// Reverse breakdown voltage, V. Infinite for none.
    pub bv: f64,
}

impl DiodeModel {
    /// 1N4148 small-signal diode.
    pub fn signal() -> Self {
        Self {
            is: 2.52e-9,
            n: 1.752,
            rs: 0.568,
            bv: 100.0,
        }
    }

    /// 1N4007 rectifier.
    pub fn rectifier() -> Self {
        Self {
            is: 7.03e-9,
            n: 1.808,
            rs: 0.034,
            bv: 1000.0,
        }
    }

    /// A zener diode that holds about `volts` across itself at 5 mA of reverse current.
    pub fn zener(volts: f64) -> Self {
        let (is, n, rs) = (1e-12, 1.2, 2.0);
        // The breakdown branch is an exponential of its own; this is its voltage at 5 mA.
        let knee = n * VT * (5e-3_f64 / is).ln() + 5e-3 * rs;
        Self {
            is,
            n,
            rs,
            bv: (volts - knee).max(0.3),
        }
    }

    /// A 5 mm LED with roughly this forward voltage at 20 mA (1.9 V red ... 3.1 V blue).
    pub fn led(forward_volts: f64) -> Self {
        let (n, rs) = if forward_volts >= 2.6 {
            (2.5, 7.5)
        } else {
            (1.5, 5.5)
        };
        let junction_volts = forward_volts - 0.02 * rs;
        let is = 0.02 / (junction_volts / (n * VT)).exp();
        Self {
            is,
            n,
            rs,
            bv: f64::INFINITY,
        }
    }

    /// Junction current plus `is`, and its slope, for a terminal voltage `v` across the junction
    /// and the series resistance together. Solved in closed form with the Wright omega function,
    /// so it never overflows and Newton's method sees a smooth, asymptotically linear curve.
    fn forward(&self, v: f64) -> (f64, f64) {
        let nvt = self.n * VT;
        let rs = self.rs.max(1e-3);
        let argument = (self.is * rs / nvt).ln() + (v + self.is * rs) / nvt;
        let w = wright_omega(argument);
        let current = w * nvt / rs;
        let slope = w / (rs * (1.0 + w));
        (current, slope)
    }

    /// The terminal voltage at which it passes `amps` forwards: [`DiodeModel::eval`] turned
    /// round, for a current above nought.
    pub fn volts_at(&self, amps: f64) -> f64 {
        let nvt = self.n * VT;
        let rs = self.rs.max(1e-3);
        nvt * (amps / self.is).ln_1p() + rs * amps
    }

    /// Where it is to be looked at for the next try of Newton's method, when the try before
    /// looked at it at `old` and found the current and the slope of `memo` there, and the
    /// equations now put `raw` across it. That is `raw`, but for a diode that conducts and
    /// is asked for less: see [`settle_junction`]. It holds on the way through its
    /// breakdown as it does forwards.
    pub fn settle(&self, raw: f64, old: f64, memo: [f64; 2]) -> f64 {
        let breaks = |volts: f64| self.bv.is_finite() && volts < -0.5 * self.bv;
        if breaks(raw) != breaks(old) {
            return raw;
        }
        // How far along the branch it is on each stands, and what it passes there.
        let (was, now, passes) = if breaks(old) {
            (-old - self.bv, -raw - self.bv, -memo[0] - 2.0 * self.is)
        } else {
            (old, raw, memo[0])
        };
        if now < was && was > 0.0 {
            let amps = passes - memo[1] * (was - now);
            if amps > 0.0 {
                let there = self.volts_at(amps);
                if now - there > 1e-4 {
                    return if breaks(old) { -there - self.bv } else { there };
                }
            }
        }
        raw
    }

    /// Terminal current and small-signal conductance at terminal voltage `v`.
    pub fn eval(&self, v: f64) -> (f64, f64) {
        let (current, slope) = if self.bv.is_finite() && v < -0.5 * self.bv {
            let (reverse, slope) = self.forward(-v - self.bv);
            (-self.is - reverse, slope)
        } else {
            let (forward, slope) = self.forward(v);
            (forward - self.is, slope)
        };
        (current + GMIN * v, slope + GMIN)
    }
}

/// Solves `w + ln(w) = argument` for `w > 0`.
///
/// A diode is looked at with this at every try of every solving, sixteen times over for a
/// driver of two motors, so it is found in two steps and not in a loop: a first value that
/// is right to a few parts in ten thousand, and one step of the iteration of Fritsch,
/// Shafer and Crowley, which takes the fourth power of what is still amiss. The first
/// value is the series of the answer in `exp(argument)` where that is small, a polynomial
/// fitted to the answer between -2 and 6, and the answer's own expansion for a large
/// argument above that. It is right to a few parts in a thousand million million
/// everywhere, which a test holds it to against the slow way.
fn wright_omega(argument: f64) -> f64 {
    if argument < -700.0 {
        return 0.0;
    }
    let first = if argument < -2.0 {
        // w = W(z) for z = exp(argument), and W(z) = z - z² + 3/2 z³ - 8/3 z⁴ + ...
        let z = argument.exp();
        if argument < -20.0 {
            return z * (1.0 - z);
        }
        z * (1.0 - z * (1.0 - z * (1.5 - z * (8.0 / 3.0 - z * (125.0 / 24.0 - z * 10.8)))))
    } else if argument < 6.0 {
        const FITTED: [f64; 9] = [
            1.557152769407189,
            2.436443064237936,
            0.7445396670878963,
            -0.33076308446198577,
            0.07662388612151673,
            0.08403946624914567,
            -0.09307094865308876,
            -0.0013420999946630614,
            0.023101042343094954,
        ];
        let t = (argument - 2.0) * 0.25;
        FITTED.iter().rev().fold(0.0, |sum, coefficient| sum * t + coefficient)
    } else {
        let log = argument.ln();
        argument - log + log / argument + log * (log - 2.0) / (2.0 * argument * argument)
    };
    let amiss = argument - first - first.ln();
    let above = first + 1.0;
    let twice = 2.0 * above * (above + amiss * (2.0 / 3.0));
    first * (1.0 + amiss / above * (twice - amiss) / (twice - 2.0 * amiss))
}

/// Bipolar transistor, Ebers-Moll transport model with fixed junction capacitances.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BjtModel {
    pub npn: bool,
    /// Saturation current, A.
    pub is: f64,
    /// Forward current gain.
    pub bf: f64,
    /// Reverse current gain.
    pub br: f64,
    /// Base-emitter capacitance, F.
    pub cbe: f64,
    /// Base-collector capacitance, F.
    pub cbc: f64,
}

impl BjtModel {
    /// 2N3904.
    pub fn npn_small_signal() -> Self {
        Self {
            npn: true,
            is: 6.7e-15,
            bf: 200.0,
            br: 1.0,
            cbe: 25e-12,
            cbc: 5e-12,
        }
    }

    /// 2N3906.
    pub fn pnp_small_signal() -> Self {
        Self {
            npn: false,
            is: 1.4e-15,
            bf: 180.0,
            br: 4.0,
            cbe: 25e-12,
            cbc: 6e-12,
        }
    }

    pub fn critical_voltage(&self) -> f64 {
        VT * (VT / (std::f64::consts::SQRT_2 * self.is)).ln()
    }

    /// Collector and base current for junction voltages given in the NPN sense, with the
    /// derivatives `[dIc/dVbe, dIc/dVbc, dIb/dVbe, dIb/dVbc]`.
    pub fn eval(&self, vbe: f64, vbc: f64) -> (f64, f64, [f64; 4]) {
        let (exp_f, slope_f) = bounded_exp(vbe / VT);
        let (exp_r, slope_r) = bounded_exp(vbc / VT);
        let forward = self.is * (exp_f - 1.0);
        let reverse = self.is * (exp_r - 1.0);
        let g_forward = self.is * slope_f / VT;
        let g_reverse = self.is * slope_r / VT;
        let reverse_factor = 1.0 + 1.0 / self.br;
        let collector = forward - reverse * reverse_factor + GMIN * (vbe - vbc);
        let base = forward / self.bf + reverse / self.br + GMIN * (vbe + vbc);
        (
            collector,
            base,
            [
                g_forward + GMIN,
                -g_reverse * reverse_factor - GMIN,
                g_forward / self.bf + GMIN,
                g_reverse / self.br + GMIN,
            ],
        )
    }
}

/// `exp(x)` continued as a straight line above x = 100, with its slope.
fn bounded_exp(x: f64) -> (f64, f64) {
    const LIMIT: f64 = 100.0;
    if x > LIMIT {
        let top = LIMIT.exp();
        (top * (1.0 + x - LIMIT), top)
    } else {
        let value = x.exp();
        (value, value)
    }
}

/// SPICE's junction voltage limiting: stops Newton's method from stepping far up an exponential.
pub fn limit_junction(new: f64, old: f64, critical: f64) -> f64 {
    if new > critical && (new - old).abs() > 2.0 * VT {
        if old > 0.0 {
            let argument = 1.0 + (new - old) / VT;
            if argument > 0.0 {
                old + VT * argument.ln()
            } else {
                critical
            }
        } else {
            VT * (new / VT).ln()
        }
    } else {
        new
    }
}

/// The same on the way down. A junction that conducts far more than the circuit can give it
/// is brought down a thermal voltage at each try, which is twelve tries for a third of a
/// volt: the tangent of an exponential says by how much the voltage should fall, and the
/// current falls by a factor of e for each of those. What the tangent does say truly is
/// the current. So the next try stands where the junction passes that current, which is
/// what `limit_junction` does for a voltage that rises. A voltage that falls by more than
/// the tangent has current for is the junction letting go, and is taken as it is.
pub fn settle_junction(new: f64, old: f64) -> f64 {
    if new < old && old > 0.0 {
        let argument = 1.0 + (new - old) / VT;
        if argument > 0.0 {
            let there = old + VT * argument.ln();
            if new - there > 1e-4 {
                return there;
            }
        }
    }
    new
}

/// MOSFET, square-law (level 1) model with the body tied to the source.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MosModel {
    pub n_channel: bool,
    /// Threshold voltage magnitude, V.
    pub vth: f64,
    /// Transconductance parameter, A/V².
    pub kp: f64,
    /// Channel-length modulation, 1/V.
    pub lambda: f64,
    pub cgs: f64,
    pub cgd: f64,
}

impl MosModel {
    /// 2N7000.
    pub fn n_small_signal() -> Self {
        Self {
            n_channel: true,
            vth: 1.6,
            kp: 0.19,
            lambda: 0.02,
            cgs: 40e-12,
            cgd: 8e-12,
        }
    }

    /// BS250.
    pub fn p_small_signal() -> Self {
        Self {
            n_channel: false,
            vth: 2.0,
            kp: 0.1,
            lambda: 0.02,
            cgs: 45e-12,
            cgd: 10e-12,
        }
    }

    /// Drain current with `[dId/dVgs, dId/dVds]`, voltages in the N-channel sense.
    pub fn eval(&self, vgs: f64, vds: f64) -> (f64, f64, f64) {
        if vds >= 0.0 {
            let (id, gm, gds) = self.forward(vgs, vds);
            (id + GMIN * vds, gm, gds + GMIN)
        } else {
            // The device is symmetric: with the drain below the source they swap roles.
            let (id, gm, gds) = self.forward(vgs - vds, -vds);
            (-id + GMIN * vds, -gm, gm + gds + GMIN)
        }
    }

    fn forward(&self, vgs: f64, vds: f64) -> (f64, f64, f64) {
        let overdrive = vgs - self.vth;
        if overdrive <= 0.0 {
            return (0.0, 0.0, 0.0);
        }
        let modulation = 1.0 + self.lambda * vds;
        if vds < overdrive {
            let core = overdrive * vds - 0.5 * vds * vds;
            (
                self.kp * core * modulation,
                self.kp * vds * modulation,
                self.kp * (overdrive - vds) * modulation + self.kp * core * self.lambda,
            )
        } else {
            let core = 0.5 * self.kp * overdrive * overdrive;
            (
                core * modulation,
                self.kp * overdrive * modulation,
                core * self.lambda,
            )
        }
    }
}

/// Operational amplifier macromodel: finite gain, one pole, slew rate, output swing limits,
/// output current limit and supply current. Pins: IN+, IN-, OUT, V+, V-.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpAmpModel {
    /// Open-loop DC gain, V/V.
    pub gain: f64,
    /// Gain-bandwidth product, Hz.
    pub gbw: f64,
    /// Slew rate, V/s.
    pub slew: f64,
    /// Differential input resistance, Ω.
    pub rin: f64,
    /// Output resistance, Ω.
    pub rout: f64,
    /// How close the output gets to the positive rail, V.
    pub drop_high: f64,
    /// How close the output gets to the negative rail, V.
    pub drop_low: f64,
    /// Output short-circuit current, A.
    pub i_limit: f64,
    /// Supply current with no load, A.
    pub i_quiescent: f64,
    /// What stands between its inputs while its output rests, V: it answers as if so
    /// much were added at its plus input. Nothing for the part as its sheet states it
    /// at 25 °C; whoever lets parts drift as they warm sets it.
    pub offset: f64,
}

/// The compensation capacitor of the macromodel, F.
pub(crate) const OPAMP_CAP: f64 = 30e-12;
/// Conductance that holds the internal node at a rail when the output saturates, S: the
/// least there is.
pub(crate) const OPAMP_CLAMP: f64 = 1e-3;
/// How far past its swing the internal node may be pushed by all the input stage gives, V.
pub(crate) const OPAMP_OVER: f64 = 1e-3;

impl OpAmpModel {
    pub fn lm741() -> Self {
        Self {
            gain: 2e5,
            gbw: 1e6,
            slew: 0.5e6,
            rin: 2e6,
            rout: 75.0,
            drop_high: 1.5,
            drop_low: 1.5,
            i_limit: 0.025,
            i_quiescent: 1.7e-3,
            offset: 0.0,
        }
    }

    /// Single-supply amplifier whose output reaches the negative rail.
    pub fn lm358() -> Self {
        Self {
            gain: 1e5,
            gbw: 1e6,
            slew: 0.3e6,
            rin: 10e6,
            rout: 100.0,
            drop_high: 1.5,
            drop_low: 0.02,
            i_limit: 0.03,
            i_quiescent: 0.7e-3,
            offset: 0.0,
        }
    }

    pub fn tl072() -> Self {
        Self {
            gain: 2e5,
            gbw: 3e6,
            slew: 13e6,
            rin: 1e12,
            rout: 100.0,
            drop_high: 1.5,
            drop_low: 1.5,
            i_limit: 0.03,
            i_quiescent: 1.4e-3,
            offset: 0.0,
        }
    }

    /// Transconductance of the input stage, S.
    pub(crate) fn gm(&self) -> f64 {
        TAU * self.gbw * OPAMP_CAP
    }

    /// Largest current the input stage delivers; it sets the slew rate.
    pub(crate) fn i_max(&self) -> f64 {
        self.slew * OPAMP_CAP
    }

    /// Resistance at the internal gain node, Ω.
    pub(crate) fn r_gain(&self) -> f64 {
        self.gain / self.gm()
    }
}

/// A light and something that sees it, in one case: an infrared LED and a phototransistor
/// side by side, looking the same way (a reflective sensor), or facing each other (an
/// optocoupler). The transistor passes current in proportion to the current through the LED.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OptoModel {
    pub led: DiodeModel,
    /// Amperes through the transistor for each ampere through the LED. For a reflective
    /// sensor this is what comes back from whatever stands in front of it: nothing there,
    /// nothing.
    pub transfer: f64,
}

/// What a phototransistor lets through in the dark, as a conductance, S.
pub(crate) const OPTO_DARK: f64 = 1e-9;

/// How much of its light current a phototransistor passes at a voltage across it, and the
/// slope of that: all of it above a few tenths of a volt, less and less below.
pub(crate) fn opto_knee(volts: f64) -> (f64, f64) {
    let passed = (volts / OPTO_KNEE).tanh();
    (passed, (1.0 - passed * passed) / OPTO_KNEE)
}

/// The voltage across a phototransistor at which it passes three quarters of its light
/// current, V.
pub(crate) const OPTO_KNEE: f64 = 0.15;

/// A voltage regulator with three legs, as a 7805 or an LM317 is, and an enable leg, as the
/// small ones for 3.3 V have. From IN to OUT it lets through whatever current it takes to
/// hold OUT at `volts` above its reference leg (ground, or the adjust leg), as far as the
/// voltage at IN and its own limit allow. Pins: IN, OUT, REF, EN.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegModel {
    /// What it holds between OUT and REF, V. Positive for a negative regulator too:
    /// `negative` turns every voltage and current round.
    pub volts: f64,
    /// How far IN has to be above OUT for it to regulate, V.
    pub dropout: f64,
    /// The most it lets through, A.
    pub limit: f64,
    /// What it draws for itself, and passes out of its reference leg, A.
    pub quiescent: f64,
    /// Its output resistance while it regulates, Ω.
    pub ohms: f64,
    /// How much of a change at IN shows at OUT, V/V: 0.001 is 60 dB of ripple rejection.
    pub line: f64,
    /// The voltage between EN and REF above which it is on, V. One without an enable leg
    /// has minus infinity here: it is always on, whatever its fourth pin is joined to.
    pub enable: f64,
    /// A 7905 or an LM337: IN is below REF, and so is OUT.
    pub negative: bool,
}

/// How round the corner is where a regulator falls out of regulation, V.
const REG_CORNER: f64 = 0.04;
/// The current a regulator that passes nothing still lets through, A.
const REG_LEAK: f64 = 2e-6;
/// How wide the step of its enable leg is, V.
const REG_ENABLE_STEP: f64 = 0.05;

impl RegModel {
    /// A positive regulator of the 78xx kind for so many volts.
    pub fn fixed(volts: f64) -> Self {
        Self {
            volts,
            dropout: 2.0,
            limit: 1.5,
            quiescent: 5e-3,
            ohms: 0.02,
            line: 5e-4,
            enable: f64::NEG_INFINITY,
            negative: false,
        }
    }

    /// What it aims to hold at its output with `vi` at its input, and how that changes
    /// with `vi`: its voltage, or what the input leaves of it, whichever is less.
    pub fn aim(&self, vi: f64) -> (f64, f64) {
        let wanted = self.volts + self.line * (vi - self.volts - self.dropout);
        let allowed = vi - self.dropout;
        let gap = wanted - allowed;
        let root = (gap * gap + REG_CORNER * REG_CORNER).sqrt();
        // By vi, `wanted` moves by `line` and `allowed` by one.
        (
            0.5 * (wanted + allowed - root),
            0.5 * (self.line + 1.0 - (gap / root) * (self.line - 1.0)),
        )
    }

    /// How far the output may fall below what it aims for before it passes all it can, V:
    /// between nothing and this it regulates; outside, it is shut or at its limit.
    pub fn span(&self) -> f64 {
        self.limit.max(1e-6) * self.ohms.max(1e-4)
    }

    /// The current it passes from IN to OUT and the current it draws for itself, both in
    /// the positive sense, for `vi` = IN - REF, `vo` = OUT - REF and `ve` = EN - REF (all
    /// turned round for a negative one). With them the slopes: of the pass current by
    /// `vi`, `vo` and `ve`, and of its own current by `vi` and `ve`.
    pub fn eval(&self, vi: f64, vo: f64, ve: f64) -> RegPoint {
        // Whether it is on: a smooth step at the voltage of its enable leg.
        let step = ((ve - self.enable) / REG_ENABLE_STEP).clamp(-40.0, 40.0);
        let on = 1.0 / (1.0 + (-step).exp());
        let d_on = on * (1.0 - on) / REG_ENABLE_STEP;

        let (target, d_target) = self.aim(vi);

        // It can only push: below nothing it passes nothing. And never more than its limit.
        let g = 1.0 / self.ohms.max(1e-4);
        let asked = g * (target - vo);
        let root = (asked * asked + REG_LEAK * REG_LEAK).sqrt();
        // Half of what is asked and its root. Where it is shut the two all but cancel,
        // and their sum is lost in the rounding of twenty-five amperes: there it is
        // written as the leak squared over their difference, which is the same thing.
        let pushed = if asked >= 0.0 {
            0.5 * (asked + root)
        } else {
            0.5 * REG_LEAK * REG_LEAK / (root - asked)
        };
        let d_pushed = pushed / root;
        let limit = self.limit.max(1e-6);
        let tanh = (pushed / limit).tanh();
        let pass = limit * tanh;
        let d_pass = (1.0 - tanh * tanh) * d_pushed;

        // What it draws for itself rises with the input over the first volt.
        // At nothing exactly it has the slope it has just above: a circuit that sets out
        // from nothing then knows which way to go.
        let fed = vi.max(0.0).tanh();
        let d_fed = if vi >= 0.0 { 1.0 - fed * fed } else { 0.0 };
        RegPoint {
            pass: on * pass,
            own: on * self.quiescent * fed,
            pass_by: [on * d_pass * g * d_target, -on * d_pass * g, d_on * pass],
            own_by: [on * self.quiescent * d_fed, d_on * self.quiescent * fed],
        }
    }
}

/// What a regulator does at one set of voltages: see [`RegModel::eval`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegPoint {
    pub pass: f64,
    pub own: f64,
    pub pass_by: [f64; 3],
    pub own_by: [f64; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DeviceKind {
    /// Pins: A, B.
    Resistor { ohms: f64 },
    /// Pins: +, -.
    Capacitor { farads: f64 },
    /// Pins: A, B.
    Inductor { henries: f64, series_ohms: f64 },
    /// Pins: +, -. `series_ohms` is the internal resistance.
    VoltageSource { wave: Waveform, series_ohms: f64 },
    /// Pins: from, to. The current flows through the source from the first pin to the second.
    CurrentSource { wave: Waveform },
    /// Pins: anode, cathode.
    Diode(DiodeModel),
    /// Pins: A, B.
    Switch {
        closed: bool,
        on_ohms: f64,
        off_ohms: f64,
    },
    /// Pins: A, B, wiper. `wiper` runs from 0 (at A) to 1 (at B).
    Potentiometer { ohms: f64, wiper: f64 },
    /// Pins: collector, base, emitter.
    Bjt(BjtModel),
    /// Pins: drain, gate, source.
    Mosfet(MosModel),
    /// Pins: IN+, IN-, OUT, V+, V-.
    OpAmp(OpAmpModel),
    /// Pins: anode, cathode, collector, emitter.
    Opto(OptoModel),
    /// Pins: IN, OUT, REF (ground or adjust), EN.
    Regulator(RegModel),
    /// The two windings of a transformer with nothing lost between them: the voltage
    /// across the first is `ratio` times that across the second, and the current out of
    /// the second `ratio` times that into the first. What a real one adds (the current that
    /// magnetises its core, the resistance of its wire) is put around it as parts of their
    /// own. Pins: first winding start and end, second winding start and end.
    Coupling { ratio: f64 },
}

/// What a device adds to the unknowns besides its pin voltages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Extra {
    None,
    /// A branch current.
    Current,
    /// An internal node voltage.
    Node,
}

impl DeviceKind {
    pub fn pin_count(&self) -> usize {
        match self {
            DeviceKind::Resistor { .. }
            | DeviceKind::Capacitor { .. }
            | DeviceKind::Inductor { .. }
            | DeviceKind::VoltageSource { .. }
            | DeviceKind::CurrentSource { .. }
            | DeviceKind::Diode(_)
            | DeviceKind::Switch { .. } => 2,
            DeviceKind::Potentiometer { .. } | DeviceKind::Bjt(_) | DeviceKind::Mosfet(_) => 3,
            DeviceKind::Opto(_) | DeviceKind::Regulator(_) | DeviceKind::Coupling { .. } => 4,
            DeviceKind::OpAmp(_) => 5,
        }
    }

    pub(crate) fn extra(&self) -> Extra {
        match self {
            DeviceKind::Inductor { .. } | DeviceKind::VoltageSource { .. } | DeviceKind::Coupling { .. } => Extra::Current,
            DeviceKind::OpAmp(_) => Extra::Node,
            _ => Extra::None,
        }
    }

    pub(crate) fn is_nonlinear(&self) -> bool {
        matches!(
            self,
            DeviceKind::Diode(_)
                | DeviceKind::Bjt(_)
                | DeviceKind::Mosfet(_)
                | DeviceKind::OpAmp(_)
                | DeviceKind::Opto(_)
                | DeviceKind::Regulator(_)
        )
    }

    /// Number of energy-storing elements inside the device.
    pub(crate) fn state_count(&self) -> usize {
        match self {
            DeviceKind::Capacitor { .. } | DeviceKind::Inductor { .. } | DeviceKind::OpAmp(_) => 1,
            DeviceKind::Bjt(_) | DeviceKind::Mosfet(_) => 2,
            _ => 0,
        }
    }

    pub(crate) fn same_shape(&self, other: &DeviceKind) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }

    pub(crate) fn waveform(&self) -> Option<&Waveform> {
        match self {
            DeviceKind::VoltageSource { wave, .. } | DeviceKind::CurrentSource { wave } => {
                Some(wave)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Device {
    pub kind: DeviceKind,
    pub nodes: Vec<usize>,
    /// Whether it is there for the solver and not for the circuit: a stray capacitance
    /// that only says where a node stands when nothing holds it, such as the ends of a
    /// winding inside a driver whose switches are all open. It is solved for with the
    /// rest. What it does in a step is not what the step is judged by: the hundred
    /// picofarads on an output swing through volts in a few nanoseconds when the diodes
    /// let go, and a solver that follows them there follows nothing anybody looks at.
    pub stray: bool,
}

/// A circuit as the solver sees it: numbered nodes, node 0 being ground, and devices between
/// them.
#[derive(Clone, Debug)]
pub struct Circuit {
    pub node_count: usize,
    pub devices: Vec<Device>,
}

impl Default for Circuit {
    fn default() -> Self {
        Self::new()
    }
}

impl Circuit {
    pub fn new() -> Self {
        Self {
            node_count: 1,
            devices: Vec::new(),
        }
    }

    /// Adds a node and returns its number.
    pub fn node(&mut self) -> usize {
        self.node_count += 1;
        self.node_count - 1
    }

    /// Adds a device and returns its index.
    pub fn add(&mut self, kind: DeviceKind, nodes: &[usize]) -> usize {
        self.devices.push(Device {
            kind,
            nodes: nodes.to_vec(),
            stray: false,
        });
        self.devices.len() - 1
    }

    /// Adds a stray capacitance (see [`Device::stray`]) and returns its index.
    pub fn add_stray(&mut self, farads: f64, nodes: &[usize]) -> usize {
        let index = self.add(DeviceKind::Capacitor { farads }, nodes);
        self.devices[index].stray = true;
        index
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diode_matches_the_shockley_equation_with_series_resistance() {
        let model = DiodeModel::signal();
        for &volts in &[-5.0, -0.2, 0.0, 0.3, 0.6, 0.8, 1.5, 5.0] {
            let (current, slope) = model.eval(volts);
            // Check the implicit equation: the junction sees v - i * rs.
            let junction = volts - (current - GMIN * volts) * model.rs;
            let shockley = model.is * ((junction / (model.n * VT)).exp() - 1.0);
            let error = (current - GMIN * volts - shockley).abs();
            assert!(
                error <= 1e-9 * shockley.abs().max(1e-9),
                "at {volts} V: {current} A against {shockley} A"
            );
            // The slope must match a finite difference.
            let step = 1e-6;
            let numeric = (model.eval(volts + step).0 - model.eval(volts - step).0) / (2.0 * step);
            assert!(
                (slope - numeric).abs() <= 1e-4 * numeric.abs().max(1e-9),
                "slope at {volts} V: {slope} against {numeric}"
            );
        }
    }

    #[test]
    fn the_slopes_of_a_regulator_are_those_of_its_currents() {
        let model = RegModel {
            enable: 1.2,
            ..RegModel::fixed(5.0)
        };
        // In regulation, in dropout, at its limit, off, and at each corner between them.
        for &(vi, vo, ve) in &[
            (9.0, 4.99, 9.0),
            (9.0, 4.0, 9.0),
            (6.0, 3.98, 6.0),
            (7.0, 4.999, 7.0),
            (7.02, 5.0, 7.02),
            (9.0, 5.2, 9.0),
            (9.0, 5.0, 1.21),
            (9.0, 4.99, 1.1),
            (0.4, 0.0, 0.4),
        ] {
            let at = model.eval(vi, vo, ve);
            let step = 1e-7;
            let numeric = |which: usize| {
                let moved = |by: f64| {
                    let mut point = [vi, vo, ve];
                    point[which] += by;
                    model.eval(point[0], point[1], point[2])
                };
                let (up, down) = (moved(step), moved(-step));
                ((up.pass - down.pass) / (2.0 * step), (up.own - down.own) / (2.0 * step))
            };
            for which in 0..3 {
                let (pass, own) = numeric(which);
                assert!(
                    (at.pass_by[which] - pass).abs() <= 1e-4 * pass.abs() + 1e-8,
                    "pass by {which} at {vi}, {vo}, {ve}: {} against {pass}",
                    at.pass_by[which]
                );
                let said = match which {
                    0 => at.own_by[0],
                    2 => at.own_by[1],
                    _ => 0.0,
                };
                assert!((said - own).abs() <= 1e-4 * own.abs() + 1e-8, "own by {which}: {said} against {own}");
            }
            assert!(at.pass >= 0.0 && at.pass <= model.limit && at.own >= 0.0);
        }
    }

    /// The slow way: Newton's method on `w + ln(w) = argument` until nothing changes.
    fn wright_omega_by_tries(argument: f64) -> f64 {
        if argument < 1.0 {
            let mut u = argument;
            for _ in 0..80 {
                let exp_u = u.exp();
                let step = (u + exp_u - argument) / (1.0 + exp_u);
                u -= step;
                if step.abs() <= 1e-15 * u.abs().max(1.0) {
                    break;
                }
            }
            u.exp()
        } else {
            let mut w = argument - argument.ln();
            for _ in 0..80 {
                let step = (w + w.ln() - argument) / (1.0 + 1.0 / w);
                w -= step;
                if step.abs() <= 1e-15 * w {
                    break;
                }
            }
            w
        }
    }

    #[test]
    fn the_quick_way_to_a_diode_is_the_slow_way_to_thirteen_figures() {
        // From a diode that is far off to one that carries a thousand amperes, in steps
        // fine enough to stand on both sides of every place where the way changes.
        let mut worst: (f64, f64) = (0.0, 0.0);
        let mut argument = -690.0;
        while argument < 1e6 {
            let quick = wright_omega(argument);
            let slow = wright_omega_by_tries(argument);
            let off = ((quick - slow) / slow).abs();
            if off > worst.0 {
                worst = (off, argument);
            }
            assert!(quick > 0.0 && quick.is_finite(), "at {argument}: {quick}");
            argument += if argument.abs() < 30.0 { 0.00173 } else { 0.0931 * argument.abs().max(1.0) / 30.0 };
        }
        for edge in [-20.0, -2.0, 6.0] {
            for side in [-1e-9, 0.0, 1e-9] {
                let quick = wright_omega(edge + side);
                let slow = wright_omega_by_tries(edge + side);
                worst.0 = worst.0.max(((quick - slow) / slow).abs());
            }
        }
        assert!(worst.0 < 1e-13, "{:e} off at {}", worst.0, worst.1);
        // And what solves it does: w + ln(w) is the argument again.
        for argument in [-15.0, -3.0, -1.0, 0.0, 1.0, 2.5, 5.9, 6.1, 40.0, 3000.0] {
            let w = wright_omega(argument);
            assert!((w + w.ln() - argument).abs() < 1e-12 * argument.abs().max(1.0), "at {argument}: {w}");
        }
    }

    #[test]
    fn led_forward_voltage_is_as_asked() {
        for &target in &[1.9, 2.1, 3.1] {
            let model = DiodeModel::led(target);
            // Find the voltage that gives 20 mA by bisection.
            let (mut low, mut high) = (0.0, 5.0);
            for _ in 0..60 {
                let middle = 0.5 * (low + high);
                if model.eval(middle).0 < 0.02 {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            assert!((low - target).abs() < 0.01, "LED {target} V gives {low} V");
        }
    }

    #[test]
    fn zener_conducts_in_reverse_near_its_voltage() {
        let model = DiodeModel::zener(5.1);
        let (leak, _) = model.eval(-3.0);
        assert!(leak.abs() < 1e-6);
        let (current, _) = model.eval(-6.0);
        assert!(current < -0.01, "current at -6 V is {current}");
        let (current, _) = model.eval(-5.1);
        assert!(
            (current + 5e-3).abs() < 0.5e-3,
            "current at the zener voltage is {current}"
        );
    }

    #[test]
    fn an_am_signal_swings_between_its_envelopes() {
        let wave = Waveform::Am {
            amplitude: 2.0,
            freq: 100_000.0,
            tone: 1000.0,
            depth: 0.5,
        };
        // The carrier's peaks follow 2 V x (1 + 0.5 sin): up to 3 V, down to 1 V.
        let peak_near = |centre: f64| {
            (0..400)
                .map(|step| wave.value(centre + (step as f64 - 200.0) * 5e-8).abs())
                .fold(0.0, f64::max)
        };
        assert!((peak_near(0.25e-3) - 3.0).abs() < 0.01);
        assert!((peak_near(0.75e-3) - 1.0).abs() < 0.01);
        // Half way between, the envelope is passing through 2 V at its steepest.
        assert!((peak_near(0.5e-3) - 2.0).abs() < 0.08);
        assert_eq!(wave.frequency(), Some(100_000.0));
        assert_eq!(wave.mean(), 0.0);
        assert!((wave.peak() - 3.0).abs() < 1e-12);
        assert!(wave.max_step().unwrap() < 1.0 / (40.0 * 100_000.0));
    }

    #[test]
    fn square_wave_corners_are_found() {
        let wave = Waveform::Square {
            offset: 2.5,
            amplitude: 2.5,
            freq: 1000.0,
            duty: 0.25,
        };
        assert!((wave.value(0.1e-3) - 5.0).abs() < 1e-9);
        assert!((wave.value(0.6e-3) - 0.0).abs() < 1e-9);
        let corner = wave.next_breakpoint(0.1e-3).unwrap();
        assert!((corner - 0.25e-3).abs() < 1e-12);
        let corner = wave.next_breakpoint(0.9e-3).unwrap();
        assert!((corner - 1.0e-3).abs() < 1e-12);
    }
    /// The mean of a wave is the mean of what it gives over a period, whatever its shape and
    /// however long a square stays up: it is what a meter set to DC shows of it. The sum is
    /// done here the long way, over two hundred thousand moments of one period.
    #[test]
    fn the_mean_of_a_wave_is_the_mean_of_what_it_gives() {
        let mut waves = vec![
            (Waveform::Dc(-3.3), 1.0),
            (Waveform::Sine { offset: 1.5, amplitude: 2.0, freq: 50.0, phase_deg: 37.0 }, 1.0 / 50.0),
            (Waveform::Triangle { offset: -0.7, amplitude: 3.0, freq: 440.0 }, 1.0 / 440.0),
            (Waveform::Sawtooth { offset: 2.2, amplitude: 1.5, freq: 1000.0 }, 1e-3),
            // The carrier goes round a whole number of times while its tone goes round once.
            (Waveform::Am { amplitude: 2.0, freq: 10_000.0, tone: 500.0, depth: 0.6 }, 1.0 / 500.0),
        ];
        for duty in [0.0, 0.1, 0.25, 0.5, 0.8, 1.0] {
            waves.push((Waveform::Square { offset: 1.0, amplitude: 2.5, freq: 200.0, duty }, 1.0 / 200.0));
        }
        const MOMENTS: usize = 200_000;
        for (wave, period) in waves {
            let sum: f64 = (0..MOMENTS).map(|index| wave.value((index as f64 + 0.5) * period / MOMENTS as f64)).sum();
            let mean = sum / MOMENTS as f64;
            assert!((mean - wave.mean()).abs() <= 1e-6 * wave.peak().max(1.0), "{wave:?}: its mean is given as {}, and what it gives adds up to {mean}", wave.mean());
        }
        // A square from 0 to 5 V that is up for a quarter of its time shows 1.25 V.
        let quarter = Waveform::Square { offset: 2.5, amplitude: 2.5, freq: 1000.0, duty: 0.25 };
        assert!((quarter.mean() - 1.25).abs() < 1e-12, "{}", quarter.mean());
    }

    /// Far to the left the answer is nothing at all, and not a number too small to be worked
    /// with: a junction that is shut by seven hundred times its own voltage lets nothing
    /// through, and what the solver adds up stays a number it can add.
    #[test]
    fn far_to_the_left_wright_omega_is_nothing_at_all() {
        for argument in [-701.0, -720.0, -745.0, -1e4, -1e9, f64::NEG_INFINITY] {
            assert_eq!(wright_omega(argument), 0.0, "at {argument}");
        }
        // Just short of there it is still exp(argument), which is the first term of it.
        let near = wright_omega(-690.0);
        assert!(near > 0.0 && (near / (-690.0f64).exp() - 1.0).abs() < 1e-12, "{near}");
    }

    /// A transistor that is off passes only the leak that every pair of nodes is given,
    /// whichever way round it stands, and says that this leak is all its current changes
    /// by: what it says of its slope is what its current does.
    #[test]
    fn a_transistor_that_is_off_passes_only_its_leak_either_way_round() {
        let model = MosModel::n_small_signal();
        for vds in [-2.0, -0.5, 0.5, 2.0] {
            // A volt and a half below its threshold. Turned round, its drain below its
            // source, the gate is counted from the drain.
            let vgs = model.vth - 1.5 + f64::min(vds, 0.0);
            let (current, by_gate, by_drain) = model.eval(vgs, vds);
            assert_eq!(current, GMIN * vds, "with {vds} V across it");
            assert_eq!(by_gate, 0.0, "with {vds} V across it");
            assert_eq!(by_drain, GMIN, "with {vds} V across it");
        }
    }

    /// The two laws of a transistor meet where one hands over to the other. With as much
    /// across it as its gate has above the threshold, the law for less and the law for more
    /// give the same current and the same two slopes: which of them is asked at that very
    /// point does not matter, and a solver that crosses it finds no step there.
    #[test]
    fn the_two_laws_of_a_transistor_meet_where_one_hands_over_to_the_other() {
        let model = MosModel::n_small_signal();
        for overdrive in [0.2, 1.0, 3.5] {
            let vgs = model.vth + overdrive;
            let at = model.eval(vgs, overdrive);
            let below = model.eval(vgs, overdrive * (1.0 - 1e-9));
            let above = model.eval(vgs, overdrive * (1.0 + 1e-9));
            assert!(at.0 > 0.0 && at.1 > 0.0);
            for side in [below, above] {
                assert!((side.0 / at.0 - 1.0).abs() < 1e-8, "the current {overdrive} V above the threshold: {} beside {}", side.0, at.0);
                assert!((side.1 / at.1 - 1.0).abs() < 1e-8, "its slope by the gate: {} beside {}", side.1, at.1);
                // Its slope by what is across it comes down to what is left at the meeting
                // point, measured against the slope by the gate, which is the larger there.
                assert!((side.2 - at.2).abs() < 1e-8 * at.1, "its slope by the drain: {} beside {}", side.2, at.2);
            }
        }
    }
}
