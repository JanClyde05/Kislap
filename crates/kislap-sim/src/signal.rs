//! Reading a waveform: what it measures and what kind of signal it is.

use crate::units::format_si;
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignalKind {
    /// No samples to look at.
    Unknown,
    /// A steady level.
    Steady,
    /// A steady level with a small periodic ripple on it.
    Ripple,
    Sine,
    Square,
    /// A rectangular wave whose high and low times differ.
    Pulse,
    Triangle,
    Sawtooth,
    /// Periodic, but none of the standard shapes.
    Periodic,
    /// Changing without repeating inside the window.
    Changing,
}

#[derive(Clone, Copy, Debug)]
pub struct WaveStats {
    pub kind: SignalKind,
    pub min: f64,
    pub max: f64,
    pub mean: f64,
    /// Root mean square, including the mean.
    pub rms: f64,
    /// Root mean square of what is left after removing the mean.
    pub ac_rms: f64,
    pub peak_to_peak: f64,
    pub frequency: Option<f64>,
    /// Share of the period spent above the midpoint.
    pub duty: Option<f64>,
    /// Number of whole periods the measurements were taken over.
    pub periods: usize,
}

impl Default for WaveStats {
    fn default() -> Self {
        Self {
            kind: SignalKind::Unknown,
            min: 0.0,
            max: 0.0,
            mean: 0.0,
            rms: 0.0,
            ac_rms: 0.0,
            peak_to_peak: 0.0,
            frequency: None,
            duty: None,
            periods: 0,
        }
    }
}

/// How far from a pure sine a signal may be, as what is left of it over its fundamental,
/// and be called a sine.
const SINE: f64 = 0.06;
/// How far one that was called a sine a moment ago may be, and keep the name.
const SINE_KEPT: f64 = 0.07;
/// Every other border has two sides in the same way: what a signal has to pass to be
/// given a name lies short of what it has to pass to lose it again.
///
/// How large a ripple may be beside the level it rides on.
const RIPPLE: f64 = 0.10;
const RIPPLE_KEPT: f64 = 0.12;
/// The share of its time a signal has to spend at its top and at its bottom to be a
/// square wave or a train of pulses.
const LEVELS: f64 = 0.85;
const LEVELS_KEPT: f64 = 0.80;
/// The duty of a square wave, from and to.
const SQUARE: (f64, f64) = (0.45, 0.55);
const SQUARE_KEPT: (f64, f64) = (0.43, 0.57);
/// A triangle: what is left of it over its fundamental, from and to; the share of its
/// time it spends rising, from and to; and how uneven its steps may be.
const TRIANGLE: ((f64, f64), (f64, f64), f64) = ((0.07, 0.2), (0.35, 0.65), 0.35);
const TRIANGLE_KEPT: ((f64, f64), (f64, f64), f64) = ((0.06, 0.235), (0.32, 0.68), 0.42);
/// A sawtooth: what is left of it over its fundamental at the least; the share of its
/// time it does not spend rising, from and to; and the share of its steps that are of a
/// size, at the least.
const SAWTOOTH: (f64, (f64, f64), f64) = (0.5, (0.15, 0.85), 0.7);
const SAWTOOTH_KEPT: (f64, (f64, f64), f64) = (0.45, (0.18, 0.82), 0.65);

/// Measures evenly spaced samples, `dt` seconds apart.
pub fn analyze(samples: &[f32], dt: f64) -> WaveStats {
    analyze_after(samples, dt, SignalKind::Unknown)
}

/// Measures as [`analyze`] does, knowing what the same signal was called a moment ago.
///
/// What is measured moves a hair from one look to the next, as the stretch that is
/// looked at moves along the signal. A signal on the border between two kinds was called
/// now the one and now the other, a few times a second: the generator of a rectifier,
/// whose tops the charging of the capacitor presses down by a sixteenth, was a sine and
/// a repeating signal by turns for as long as anybody watched. So a name is kept until the
/// signal is clearly something else: the border it has to cross to lose the name lies
/// beyond the one it crossed to get it, and a signal between the two keeps the name it
/// came with. That holds for a sine, and for a ripple, a square wave, a train of pulses, a
/// triangle and a sawtooth as well.
pub fn analyze_after(samples: &[f32], dt: f64, was: SignalKind) -> WaveStats {
    let count = samples.len();
    if count < 8 || !(dt > 0.0) {
        return WaveStats::default();
    }
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    let mut sum = 0.0;
    let mut sum_squares = 0.0;
    for &sample in samples {
        let value = sample as f64;
        min = min.min(value);
        max = max.max(value);
        sum += value;
        sum_squares += value * value;
    }
    let mean = sum / count as f64;
    let rms = (sum_squares / count as f64).sqrt();
    let ac_rms = (sum_squares / count as f64 - mean * mean).max(0.0).sqrt();
    let peak_to_peak = max - min;
    let mut stats = WaveStats {
        kind: SignalKind::Steady,
        min,
        max,
        mean,
        rms,
        ac_rms,
        peak_to_peak,
        frequency: None,
        duty: None,
        periods: 0,
    };

    if peak_to_peak < 1e-3_f64.max(1e-3 * mean.abs()) {
        return stats;
    }

    // Crossings of the midpoint, with hysteresis so that noise is not counted.
    let middle = 0.5 * (max + min);
    let band = 0.1 * peak_to_peak;
    let crossing = |index: usize| -> f64 {
        // The exact place between sample `index - 1` and `index` where the midpoint is crossed.
        let before = samples[index - 1] as f64;
        let after = samples[index] as f64;
        let span = after - before;
        let part = if span.abs() > 1e-30 {
            ((middle - before) / span).clamp(0.0, 1.0)
        } else {
            0.5
        };
        (index - 1) as f64 + part
    };
    let mut rising: Vec<f64> = Vec::new();
    let mut falling: Vec<f64> = Vec::new();
    let mut high: Option<bool> = None;
    let mut last_side_change = 0usize;
    let mut was_above = samples[0] as f64 >= middle;
    for index in 1..count {
        let value = samples[index] as f64;
        let above = value >= middle;
        if above != was_above {
            last_side_change = index;
            was_above = above;
        }
        let now = if value > middle + band {
            Some(true)
        } else if value < middle - band {
            Some(false)
        } else {
            None
        };
        if let Some(now) = now {
            if let Some(previous) = high {
                if now != previous && last_side_change > 0 {
                    if now {
                        rising.push(crossing(last_side_change));
                    } else {
                        falling.push(crossing(last_side_change));
                    }
                }
            }
            high = Some(now);
        }
    }

    if rising.len() < 2 {
        stats.kind = SignalKind::Changing;
        return stats;
    }

    // Everything below is measured over whole periods only.
    let first = rising[0];
    let last = rising[rising.len() - 1];
    let periods = rising.len() - 1;
    let period_samples = (last - first) / periods as f64;
    let frequency = 1.0 / (period_samples * dt);
    let start = first.ceil() as usize;
    let end = (last.floor() as usize).min(count - 1);
    if end <= start + 4 {
        stats.kind = SignalKind::Changing;
        return stats;
    }
    let span = &samples[start..=end];
    let span_count = span.len() as f64;

    let mut high_time = 0.0;
    for &rise in &rising[..periods] {
        if let Some(&fall) = falling.iter().find(|&&fall| fall > rise) {
            high_time += (fall.min(last) - rise).max(0.0);
        }
    }
    let duty = (high_time / (last - first)).clamp(0.0, 1.0);

    let span_mean = span.iter().map(|&value| value as f64).sum::<f64>() / span_count;
    let span_squares = span
        .iter()
        .map(|&value| (value as f64) * (value as f64))
        .sum::<f64>()
        / span_count;
    let span_ac = (span_squares - span_mean * span_mean).max(0.0).sqrt();

    // Amplitude of the fundamental, and how much of the signal is not the fundamental. The
    // fundamental is the sine of the frequency measured that fits best: so much cosine, so
    // much sine, and a level. What is left when it is taken away is everything else.
    // Summing the samples against a sine and a cosine, as if they were whole periods, is
    // not good enough: the samples from the first crossing to the last are a little less
    // than whole periods, and with ten samples to a period a pure sine came out a tenth
    // impure, and was called a triangle.
    let omega = TAU / period_samples;
    let angle_of = |offset: usize| omega * (start + offset) as f64;
    let mut sums = [[0.0f64; 3]; 3];
    let mut against = [0.0f64; 3];
    for (offset, &value) in span.iter().enumerate() {
        let (sine, cosine) = angle_of(offset).sin_cos();
        let basis = [cosine, sine, 1.0];
        for row in 0..3 {
            for column in 0..3 {
                sums[row][column] += basis[row] * basis[column];
            }
            against[row] += basis[row] * value as f64;
        }
    }
    let distortion = match solve_three(sums, against) {
        Some([cosine_part, sine_part, level]) => {
            let mut left_over = 0.0;
            for (offset, &value) in span.iter().enumerate() {
                let (sine, cosine) = angle_of(offset).sin_cos();
                let rest = value as f64 - (cosine_part * cosine + sine_part * sine + level);
                left_over += rest * rest;
            }
            let fundamental_rms = (cosine_part * cosine_part + sine_part * sine_part).sqrt() / std::f64::consts::SQRT_2;
            if fundamental_rms > 1e-12 {
                (left_over / span_count).sqrt() / fundamental_rms
            } else {
                f64::INFINITY
            }
        }
        None => f64::INFINITY,
    };

    // Share of the time spent near the top or the bottom, and share spent rising.
    let near = 0.12 * peak_to_peak;
    let mut at_levels = 0usize;
    let mut going_up = 0usize;
    for (offset, &value) in span.iter().enumerate() {
        let value = value as f64;
        if value > max - near || value < min + near {
            at_levels += 1;
        }
        if offset > 0 && value > span[offset - 1] as f64 {
            going_up += 1;
        }
    }
    let level_share = at_levels as f64 / span_count;
    let rising_share = going_up as f64 / (span_count - 1.0);
    // How even the steps from one sample to the next are: their spread over their size. A
    // ramp is straight, so a triangle takes the same step every time, but for the two
    // samples at each corner. A sine does not, and neither does a sine whose tops are
    // pressed down by what it feeds, which is as far from a pure sine as a triangle is.
    let steps: Vec<f64> = span.windows(2).map(|pair| (pair[1] as f64 - pair[0] as f64).abs()).collect();
    let step = steps.iter().sum::<f64>() / steps.len().max(1) as f64;
    let spread = (steps.iter().map(|each| (each - step) * (each - step)).sum::<f64>() / steps.len().max(1) as f64).sqrt();
    let uneven = if step > 0.0 { spread / step } else { f64::INFINITY };
    // And whether it goes up or down a ramp: most of its steps are of a size, whatever its
    // one return is, and those steps are what takes it from one end of its swing to the
    // other. A wave that stands at one level, jumps to another and stands there is no ramp,
    // however seldom it rises: most of its steps are nothing at all. Neither is a wave whose
    // levels creep. Its usual steps are of a size, but all of them together take it a small
    // part of the way and the jumps do the rest: the three levels of a motor on pulses,
    // each sinking by a thousandth of the swing, were called a sawtooth.
    let mut by_size = steps.clone();
    by_size.sort_by(f64::total_cmp);
    let usual = by_size.get(by_size.len() / 2).copied().unwrap_or(0.0);
    let of_the_usual_size = |each: &&f64| (usual / 3.0..=usual * 3.0).contains(*each);
    let alike = steps.iter().filter(of_the_usual_size).count();
    let carried: f64 = steps.iter().filter(of_the_usual_size).sum();
    let carries = carried >= 0.5 * peak_to_peak * periods as f64;

    // What it takes to be given each name, or to keep the one it had.
    let ripple = if was == SignalKind::Ripple { RIPPLE_KEPT } else { RIPPLE };
    let levels = if matches!(was, SignalKind::Square | SignalKind::Pulse) { LEVELS_KEPT } else { LEVELS };
    let square = if was == SignalKind::Square { SQUARE_KEPT } else { SQUARE };
    let (left, rising, straight) = if was == SignalKind::Triangle { TRIANGLE_KEPT } else { TRIANGLE };
    let (much_left, between, of_a_size) = if was == SignalKind::Sawtooth { SAWTOOTH_KEPT } else { SAWTOOTH };
    let ramps = carries && alike as f64 >= of_a_size * steps.len() as f64;

    stats.mean = span_mean;
    stats.rms = span_squares.sqrt();
    stats.ac_rms = span_ac;
    stats.frequency = Some(frequency);
    stats.duty = Some(duty);
    stats.periods = periods;
    stats.kind = if peak_to_peak < ripple * span_mean.abs() {
        SignalKind::Ripple
    } else if level_share > levels {
        if (square.0..=square.1).contains(&duty) {
            SignalKind::Square
        } else {
            SignalKind::Pulse
        }
    } else if distortion < if was == SignalKind::Sine { SINE_KEPT } else { SINE } {
        SignalKind::Sine
    } else if (left.0..left.1).contains(&distortion) && (rising.0..rising.1).contains(&rising_share) && (uneven < straight || period_samples < 16.0) {
        // With fewer than sixteen samples to a period the corners take too large a share
        // of the steps for them to be even: there the two measures above decide alone.
        SignalKind::Triangle
    } else if distortion > much_left && !(between.0..between.1).contains(&rising_share) && ramps {
        SignalKind::Sawtooth
    } else {
        SignalKind::Periodic
    };
    stats
}

/// Solves three equations in three unknowns, by elimination with the largest pivot first.
/// Nothing where they do not have one answer.
fn solve_three(mut rows: [[f64; 3]; 3], mut right: [f64; 3]) -> Option<[f64; 3]> {
    for column in 0..3 {
        let pivot = (column..3).max_by(|a, b| rows[*a][column].abs().total_cmp(&rows[*b][column].abs()))?;
        if rows[pivot][column].abs() < 1e-12 {
            return None;
        }
        rows.swap(column, pivot);
        right.swap(column, pivot);
        for row in column + 1..3 {
            let factor = rows[row][column] / rows[column][column];
            for at in column..3 {
                rows[row][at] -= factor * rows[column][at];
            }
            right[row] -= factor * right[column];
        }
    }
    let mut answer = [0.0f64; 3];
    for row in (0..3).rev() {
        let mut rest = right[row];
        for at in row + 1..3 {
            rest -= rows[row][at] * answer[at];
        }
        answer[row] = rest / rows[row][row];
    }
    Some(answer)
}

/// Says in plain words what the waveform is. `unit` is `"V"` or `"A"`.
pub fn describe(stats: &WaveStats, unit: &str) -> String {
    // A level that is a tiny fraction of the swing is rounding noise: it reads as zero.
    let value = |amount: f64| {
        if amount.abs() < 0.004 * stats.peak_to_peak {
            format_si(0.0, unit)
        } else {
            format_si(amount, unit)
        }
    };
    let frequency = stats
        .frequency
        .map(|hertz| format_si(hertz, "Hz"))
        .unwrap_or_default();
    match stats.kind {
        SignalKind::Unknown => "Not enough signal on screen yet.".to_owned(),
        SignalKind::Steady => format!("Steady DC at {}. Nothing is changing.", value(stats.mean)),
        SignalKind::Ripple => format!(
            "DC with ripple: {} on average, with {} peak to peak riding on it at {}.",
            value(stats.mean),
            value(stats.peak_to_peak),
            frequency
        ),
        SignalKind::Sine => format!(
            "A sine wave at {}: {} peak to peak ({} RMS), centred on {}.",
            frequency,
            value(stats.peak_to_peak),
            value(stats.ac_rms),
            value(stats.mean)
        ),
        SignalKind::Square => format!(
            "A square wave at {}, switching between {} and {} with equal high and low times.",
            frequency,
            value(stats.min),
            value(stats.max)
        ),
        SignalKind::Pulse => format!(
            "A pulse train (PWM) at {}: high {:.0} % of the time, between {} and {}. Its average is {}.",
            frequency,
            100.0 * stats.duty.unwrap_or(0.0),
            value(stats.min),
            value(stats.max),
            value(stats.mean)
        ),
        SignalKind::Triangle => format!(
            "A triangle wave at {}: straight ramps up and down, {} peak to peak.",
            frequency,
            value(stats.peak_to_peak)
        ),
        SignalKind::Sawtooth => format!(
            "A sawtooth at {}: a slow ramp one way and a fast return, {} peak to peak.",
            frequency,
            value(stats.peak_to_peak)
        ),
        SignalKind::Periodic => format!(
            "A repeating signal at {}, {} peak to peak around {}. It is not a pure sine, square or triangle: look for clipping, charging curves or mixed frequencies.",
            frequency,
            value(stats.peak_to_peak),
            value(stats.mean)
        ),
        SignalKind::Changing => format!(
            "Changing between {} and {} without a full cycle on screen. Slow the timebase to see whether it repeats.",
            value(stats.min),
            value(stats.max)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::Waveform;

    fn sample(wave: Waveform, seconds: f64, count: usize) -> (Vec<f32>, f64) {
        let dt = seconds / count as f64;
        let samples = (0..count)
            .map(|index| wave.value(index as f64 * dt) as f32)
            .collect();
        (samples, dt)
    }

    #[test]
    fn recognises_the_standard_shapes() {
        let cases = [
            (
                Waveform::Sine {
                    offset: 1.0,
                    amplitude: 2.0,
                    freq: 1000.0,
                    phase_deg: 30.0,
                },
                SignalKind::Sine,
            ),
            (
                Waveform::Square {
                    offset: 2.5,
                    amplitude: 2.5,
                    freq: 1000.0,
                    duty: 0.5,
                },
                SignalKind::Square,
            ),
            (
                Waveform::Square {
                    offset: 2.5,
                    amplitude: 2.5,
                    freq: 1000.0,
                    duty: 0.25,
                },
                SignalKind::Pulse,
            ),
            (
                Waveform::Triangle {
                    offset: 0.0,
                    amplitude: 1.0,
                    freq: 1000.0,
                },
                SignalKind::Triangle,
            ),
            (
                Waveform::Sawtooth {
                    offset: 0.0,
                    amplitude: 1.0,
                    freq: 1000.0,
                },
                SignalKind::Sawtooth,
            ),
        ];
        for (wave, expected) in cases {
            let (samples, dt) = sample(wave, 5.3e-3, 1000);
            let stats = analyze(&samples, dt);
            assert_eq!(stats.kind, expected, "{wave:?}");
            let frequency = stats.frequency.unwrap();
            assert!(
                (frequency - 1000.0).abs() < 10.0,
                "{wave:?}: measured {frequency} Hz"
            );
        }
    }

    /// A sine out of a generator with some resistance of its own, feeding a rectifier:
    /// its upper halves are pressed down while the capacitor fills. That is as far from a
    /// pure sine as a triangle is, and it has no straight ramps: it is not called one.
    #[test]
    fn a_loaded_sine_is_not_a_triangle() {
        let wave = Waveform::Sine {
            offset: 0.0,
            amplitude: 10.0,
            freq: 60.0,
            phase_deg: 0.0,
        };
        let (samples, dt) = sample(wave, 0.12, 1200);
        let loaded: Vec<f32> = samples.iter().map(|&value| if value > 0.0 { 0.7 * value } else { value }).collect();
        let stats = analyze(&loaded, dt);
        assert_eq!(stats.kind, SignalKind::Periodic, "{stats:?}");
        // And a triangle that is sampled only ten times a period still is one.
        let triangle = Waveform::Triangle {
            offset: 0.0,
            amplitude: 1.0,
            freq: 1000.0,
        };
        let (samples, dt) = sample(triangle, 12.3e-3, 123);
        assert_eq!(analyze(&samples, dt).kind, SignalKind::Triangle);
    }

    /// The lower end of a motor on pulses stands at ground while its transistor is on, a
    /// little above the supply while the current of its winding goes round through the
    /// diode, and at what the motor leaves of the supply for the rest. It seldom rises,
    /// and was called a sawtooth, "a slow ramp one way and a fast return": it has no ramp.
    #[test]
    fn three_levels_are_not_a_sawtooth() {
        let dt = 5e-6;
        let samples: Vec<f32> = (0..1000)
            .map(|index| match index % 200 {
                0..=119 => 0.004,
                120..=139 => 6.35,
                _ => 2.1,
            })
            .collect();
        let stats = analyze(&samples, dt);
        assert_eq!(stats.kind, SignalKind::Periodic, "{stats:?}");
        assert!((stats.frequency.unwrap() - 1000.0).abs() < 10.0);
        // A ramp that is a little bent, as a capacitor fills, is one still.
        let bent: Vec<f32> = (0..1000).map(|index| 5.0 * (1.0 - (-f64::from(index % 200) / 150.0).exp()) as f32).collect();
        assert_eq!(analyze(&bent, dt).kind, SignalKind::Sawtooth);
    }

    /// A sine with few samples to a period is still a sine. From the first crossing to
    /// the last there are not quite whole periods of samples, and summed as if there
    /// were, a pure sine came out a tenth impure and was called a triangle.
    #[test]
    fn a_sine_with_few_samples_to_a_period_is_a_sine() {
        for per_period in [6.0, 8.0, 10.0, 12.5, 16.0, 20.0, 33.3] {
            let count = (per_period * 12.3) as usize;
            let wave = Waveform::Sine {
                offset: 0.5,
                amplitude: 2.0,
                freq: 1000.0,
                phase_deg: 25.0,
            };
            let (samples, dt) = sample(wave, count as f64 * 1e-3 / per_period, count);
            let stats = analyze(&samples, dt);
            assert_eq!(stats.kind, SignalKind::Sine, "{per_period} samples to a period: {stats:?}");
        }
    }

    #[test]
    fn measures_a_sine() {
        let wave = Waveform::Sine {
            offset: 1.0,
            amplitude: 2.0,
            freq: 50.0,
            phase_deg: 0.0,
        };
        let (samples, dt) = sample(wave, 0.1, 2000);
        let stats = analyze(&samples, dt);
        assert!((stats.mean - 1.0).abs() < 0.01);
        assert!((stats.ac_rms - 2.0 / 2f64.sqrt()).abs() < 0.01);
        assert!((stats.peak_to_peak - 4.0).abs() < 0.01);
    }

    #[test]
    fn measures_duty() {
        let wave = Waveform::Square {
            offset: 2.5,
            amplitude: 2.5,
            freq: 500.0,
            duty: 0.25,
        };
        let (samples, dt) = sample(wave, 0.02, 4000);
        let stats = analyze(&samples, dt);
        assert!((stats.duty.unwrap() - 0.25).abs() < 0.01);
        assert!((stats.mean - 1.25).abs() < 0.03);
    }

    #[test]
    fn steady_and_ripple() {
        let steady = vec![5.0f32; 200];
        assert_eq!(analyze(&steady, 1e-3).kind, SignalKind::Steady);
        let ripple: Vec<f32> = (0..2000)
            .map(|index| 9.0 + 0.1 * (index as f32 * 0.05).sin())
            .collect();
        assert_eq!(analyze(&ripple, 1e-4).kind, SignalKind::Ripple);
    }
    /// A ramp that rests a moment at its top before it falls back is still a ramp: most of
    /// its steps are of one size, and the few that are nothing do not make it a wave that
    /// stands at two levels. Held for an even and for an odd count of steps, since the usual
    /// step is the one in the middle of them all when they are laid out by size.
    #[test]
    fn a_ramp_that_rests_at_its_top_is_still_a_ramp() {
        for rise in [45usize, 46] {
            let mut samples = Vec::new();
            for _ in 0..6 {
                for index in 0..rise {
                    samples.push(-1.0 + 2.0 * index as f32 / (rise - 1) as f32);
                }
                // Two moments more at the top: two steps of nothing.
                samples.push(1.0);
                samples.push(1.0);
            }
            let stats = analyze(&samples, 1e-5);
            assert_eq!(stats.kind, SignalKind::Sawtooth, "with {rise} samples on the way up: {stats:?}");
        }
    }

    /// A signal on the border between two kinds keeps the name it came with. A sine with a
    /// little of its third harmonic on it is as far from a pure sine as there is of the
    /// harmonic: at 6.5 % it is further than a signal may be to be called a sine, and not as
    /// far as one may be to stay one.
    #[test]
    fn a_sine_on_the_border_keeps_the_name_it_had() {
        let kind = |third: f64, was: SignalKind| {
            let wave: Vec<f32> = (0..2000)
                .map(|index| {
                    let angle = TAU * index as f64 / 200.0;
                    (angle.sin() + third * (3.0 * angle).sin()) as f32
                })
                .collect();
            analyze_after(&wave, 1e-4, was).kind
        };
        for was in [SignalKind::Unknown, SignalKind::Sine, SignalKind::Periodic, SignalKind::Triangle] {
            // Clearly a sine, and clearly not one, whatever it was called before.
            assert_eq!(kind(0.050, was), SignalKind::Sine, "{was:?}");
            assert_eq!(kind(0.080, was), SignalKind::Periodic, "{was:?}");
        }
        // Between the two it keeps what it had, and what was nothing yet is not a sine.
        assert_eq!(kind(0.065, SignalKind::Sine), SignalKind::Sine);
        assert_eq!(kind(0.065, SignalKind::Periodic), SignalKind::Periodic);
        assert_eq!(kind(0.065, SignalKind::Unknown), SignalKind::Periodic);
        // The two borders are where they are said to be.
        assert_eq!(kind(0.056, SignalKind::Periodic), SignalKind::Sine);
        assert_eq!(kind(0.064, SignalKind::Periodic), SignalKind::Periodic);
        assert_eq!(kind(0.066, SignalKind::Sine), SignalKind::Sine);
        assert_eq!(kind(0.074, SignalKind::Sine), SignalKind::Periodic);
        // What is measured moves a hair to either side of a border from one look to the
        // next: the name changes once at the most, whatever it was to begin with.
        for began in [SignalKind::Unknown, SignalKind::Sine, SignalKind::Periodic] {
            for (one, other) in [(0.059, 0.061), (0.061, 0.059), (0.069, 0.071), (0.071, 0.069)] {
                let mut was = began;
                let mut changes = 0;
                for look in 0..40 {
                    let now = kind(if look % 2 == 0 { one } else { other }, was);
                    if look > 0 && now != was {
                        changes += 1;
                    }
                    was = now;
                }
                assert!(changes <= 1, "{began:?}, and then a hair to either side of {one}: the name changed {changes} times");
            }
        }
    }

    /// A level with a sine on it: how large the sine is beside the level.
    fn rippling(share: f64) -> Vec<f32> {
        (0..2000).map(|index| (1.0 + 0.5 * share * (TAU * index as f64 / 200.0).sin()) as f32).collect()
    }

    /// Up for so many samples of every two hundred, and down for the rest.
    fn up_and_down(up: f64) -> Vec<f32> {
        (0..2000).map(|index| if ((index % 200) as f64) < up { 1.0 } else { 0.0 }).collect()
    }

    /// A square wave of four hundred samples whose edges take so many samples each.
    fn sloped(edge: f64) -> Vec<f32> {
        let flat = 200.0 - edge;
        (0..4000)
            .map(|index| {
                let place = (index % 400) as f64;
                let level = if place < edge {
                    -1.0 + 2.0 * place / edge
                } else if place < edge + flat {
                    1.0
                } else if place < 2.0 * edge + flat {
                    1.0 - 2.0 * (place - edge - flat) / edge
                } else {
                    -1.0
                };
                level as f32
            })
            .collect()
    }

    /// A triangle of four hundred samples that rises for so many fewer than half of them.
    fn leaning(short: f64) -> Vec<f32> {
        let up = 200.0 - short;
        (0..4000)
            .map(|index| {
                let place = (index % 400) as f64;
                let level = if place < up { -1.0 + 2.0 * place / up } else { 1.0 - 2.0 * (place - up) / (400.0 - up) };
                level as f32
            })
            .collect()
    }

    /// A ramp of four hundred samples that rises for so many of them and falls back in
    /// the rest.
    fn ramping(up: f64) -> Vec<f32> {
        leaning(200.0 - up)
    }

    /// What the sine has, every name has: a border to cross to get it, and one further
    /// out to cross to lose it. Each kind of wave here is made more and more unlike its
    /// name by one figure: far inside and far outside it is called the same whatever it
    /// was called before, between the two borders it keeps what it had, and a hair to
    /// either side of a border the name changes once at the most.
    #[test]
    fn a_signal_on_any_border_keeps_the_name_it_had() {
        struct Border {
            wave: fn(f64) -> Vec<f32>,
            inside: SignalKind,
            outside: SignalKind,
            /// Clearly the name, clearly not, and between the two borders.
            clear: [f64; 3],
            /// A hair to either side of the border that gives the name, the inner first.
            gets: [f64; 2],
            /// And of the one that takes it away.
            loses: [f64; 2],
        }
        let borders = [
            // A ripple is a tenth of its level to be called one, and an eighth to stay one.
            Border { wave: rippling, inside: SignalKind::Ripple, outside: SignalKind::Sine, clear: [0.08, 0.14, 0.11], gets: [0.099, 0.101], loses: [0.119, 0.121] },
            // A square wave is up for 45 to 55 parts in a hundred, and stays one to 57.
            Border { wave: up_and_down, inside: SignalKind::Square, outside: SignalKind::Pulse, clear: [100.0, 120.0, 112.0], gets: [109.0, 111.0], loses: [113.0, 115.0] },
            // It spends 85 parts in a hundred at its two levels, and stays one down to 80.
            Border { wave: sloped, inside: SignalKind::Square, outside: SignalKind::Periodic, clear: [20.0, 70.0, 46.0], gets: [38.0, 40.0], loses: [52.0, 54.0] },
            // A triangle that leans has more and more left over its fundamental: a fifth
            // is the most it may have to be called one, and 0.235 to stay one.
            Border { wave: leaning, inside: SignalKind::Triangle, outside: SignalKind::Periodic, clear: [0.0, 80.0, 52.0], gets: [44.0, 48.0], loses: [56.0, 60.0] },
            // A sawtooth rises for 85 parts in a hundred to be called one, and for 82 to
            // stay one: of four hundred samples that is 340 and 328.
            Border { wave: ramping, inside: SignalKind::Sawtooth, outside: SignalKind::Periodic, clear: [360.0, 312.0, 334.0], gets: [343.0, 337.0], loses: [331.0, 325.0] },
        ];
        for border in &borders {
            let (inside, outside) = (border.inside, border.outside);
            let kind = |figure: f64, was: SignalKind| analyze_after(&(border.wave)(figure), 1e-4, was).kind;
            for was in [SignalKind::Unknown, inside, outside] {
                assert_eq!(kind(border.clear[0], was), inside, "clearly {inside:?}, after {was:?}");
                assert_eq!(kind(border.clear[1], was), outside, "clearly no {inside:?}, after {was:?}");
            }
            // Between the two it keeps what it had, and what was nothing yet is not given the name.
            assert_eq!(kind(border.clear[2], inside), inside, "between the borders of {inside:?}");
            assert_eq!(kind(border.clear[2], outside), outside, "between the borders of {inside:?}");
            assert_eq!(kind(border.clear[2], SignalKind::Unknown), outside, "between the borders of {inside:?}");
            // The two borders are where they are said to be.
            assert_eq!(kind(border.gets[0], outside), inside, "inside the first border of {inside:?}");
            assert_eq!(kind(border.gets[1], outside), outside, "outside the first border of {inside:?}");
            assert_eq!(kind(border.loses[0], inside), inside, "inside the second border of {inside:?}");
            assert_eq!(kind(border.loses[1], inside), outside, "outside the second border of {inside:?}");
            // A hair to either side from one look to the next: the name changes once at the most.
            for began in [SignalKind::Unknown, inside, outside] {
                for (one, other) in [(border.gets[0], border.gets[1]), (border.gets[1], border.gets[0]), (border.loses[0], border.loses[1]), (border.loses[1], border.loses[0])] {
                    let mut was = began;
                    let mut changes = 0;
                    for look in 0..40 {
                        let now = kind(if look % 2 == 0 { one } else { other }, was);
                        if look > 0 && now != was {
                            changes += 1;
                        }
                        was = now;
                    }
                    assert!(changes <= 1, "{inside:?} after {began:?}, a hair to either side of {one}: the name changed {changes} times");
                }
            }
        }
    }

    #[test]
    fn three_equations_are_solved_with_whatever_stands_beside_the_diagonal() {
        let near = |answer: [f64; 3], expected: [f64; 3]| {
            for (found, wanted) in answer.iter().zip(expected) {
                assert!((found - wanted).abs() < 1e-12, "{answer:?} is not {expected:?}");
            }
        };
        // 2x + y + z = 7, x + 3y + 2z = 13 and x - y + 4z = 11: one, two and three.
        near(solve_three([[2.0, 1.0, 1.0], [1.0, 3.0, 2.0], [1.0, -1.0, 4.0]], [7.0, 13.0, 11.0]).unwrap(), [1.0, 2.0, 3.0]);
        // With nothing on the diagonal the rows are taken in another order.
        near(solve_three([[0.0, 2.0, 1.0], [1.0, 0.0, 3.0], [4.0, 1.0, 0.0]], [7.0, 10.0, 6.0]).unwrap(), [1.0, 2.0, 3.0]);
        // Two rows that say the same thing have no one answer.
        assert_eq!(solve_three([[1.0, 2.0, 3.0], [2.0, 4.0, 6.0], [1.0, 0.0, 1.0]], [1.0, 2.0, 3.0]), None);
    }

    /// A swing of exactly a thousandth of the level is a signal, and one that is less is a
    /// level that stands still. The border is held from both sides, with figures that sit
    /// on it to the last bit: a thousand, and a half above it and a half below.
    #[test]
    fn a_swing_of_a_thousandth_of_the_level_is_a_signal_and_less_is_none() {
        let on_the_border: Vec<f32> = (0..64).map(|index| if index % 2 == 0 { 999.5 } else { 1000.5 }).collect();
        let stats = analyze(&on_the_border, 1e-3);
        assert_eq!(stats.peak_to_peak, 1.0);
        assert_ne!(stats.kind, SignalKind::Steady, "a swing of a thousandth is one");
        assert_eq!(stats.periods, 30);
        assert!((stats.frequency.unwrap() - 500.0).abs() < 1e-6, "{:?}", stats.frequency);
        let below_it: Vec<f32> = (0..64).map(|index| if index % 2 == 0 { 999.5 } else { 1000.4375 }).collect();
        let stats = analyze(&below_it, 1e-3);
        assert_eq!(stats.kind, SignalKind::Steady, "less than a thousandth is none");
        assert_eq!(stats.frequency, None);
    }

    /// Where a signal crosses its middle is found between the two samples on either side
    /// of it, on the line through them. Held with a signal made by hand, whose edges are
    /// sloped so that its two rises cross at different places between their samples: from
    /// 1 to 4 the middle, 3, is two thirds of the way, and from 2 to 5 it is one third.
    #[test]
    fn a_crossing_is_placed_on_the_line_between_its_two_samples() {
        let samples = [1.0f32, 1.0, 1.0, 4.0, 5.0, 5.0, 1.0, 1.0, 1.0, 1.0, 2.0, 5.0, 5.0, 1.0, 1.0, 1.0];
        let stats = analyze(&samples, 1e-3);
        // The rises are at 2 2/3 and at 10 1/3: 7 2/3 samples apart.
        assert_eq!(stats.periods, 1);
        let period = 23.0 / 3.0 * 1e-3;
        assert!((stats.frequency.unwrap() * period - 1.0).abs() < 1e-9, "{:?}", stats.frequency);
        // The fall between them is at 5 1/2: high for 2 5/6 samples of the 7 2/3.
        assert!((stats.duty.unwrap() - 17.0 / 46.0).abs() < 1e-9, "{:?}", stats.duty);
        // And what is measured over whole periods is measured from the first sample after
        // the first rise to the last one before the last rise: 4, 5, 5, 1, 1, 1, 1 and 2.
        assert_eq!(stats.mean, 2.5);
    }

    /// A bump that only touches the edge of the band about the middle is not a crossing:
    /// it has to go beyond it. With levels of 0 and 10 the band reaches from 4 to 6, and a
    /// bump up to 6, or a dip down to 4, leaves the count of periods alone. Half a volt
    /// further and it is counted.
    #[test]
    fn a_bump_that_only_touches_the_band_is_not_counted() {
        let wave = |bump_at: usize, bump: f32| -> Vec<f32> {
            (0..28)
                .map(|index| {
                    if index == bump_at {
                        bump
                    } else if index % 8 < 4 {
                        0.0
                    } else {
                        10.0
                    }
                })
                .collect()
        };
        for (at, value) in [(9usize, 6.0f32), (13, 4.0)] {
            let stats = analyze(&wave(at, value), 1e-3);
            assert_eq!(stats.periods, 2, "a touch of {value} at sample {at}");
            assert!((stats.frequency.unwrap() - 125.0).abs() < 1e-9, "{:?}", stats.frequency);
        }
        for (at, value) in [(9usize, 6.5f32), (13, 3.5)] {
            assert_eq!(analyze(&wave(at, value), 1e-3).periods, 3, "a bump to {value} at sample {at}");
        }
    }

    /// Two rises are one period, and one period is enough to measure.
    #[test]
    fn one_period_between_two_rises_is_measured() {
        let samples: Vec<f32> = (0..32).map(|index| if index % 16 < 8 { 0.0 } else { 5.0 }).collect();
        let stats = analyze(&samples, 1e-3);
        assert_eq!(stats.periods, 1);
        assert!((stats.frequency.unwrap() - 62.5).abs() < 1e-9, "{:?}", stats.frequency);
        assert!((stats.duty.unwrap() - 0.5).abs() < 1e-12, "{:?}", stats.duty);
        assert_eq!(stats.mean, 2.5);
        assert_eq!(stats.kind, SignalKind::Square);
    }

    /// What does not come round again is changing, and has no frequency: a signal that
    /// falls once, one that rises once, and one that climbs all the way.
    #[test]
    fn what_does_not_come_round_again_is_changing() {
        let falls: Vec<f32> = (0..20).map(|index| if index < 10 { 5.0 } else { 0.0 }).collect();
        let rises: Vec<f32> = (0..20).map(|index| if index < 10 { 0.0 } else { 5.0 }).collect();
        let climbs: Vec<f32> = (0..20).map(|index| index as f32).collect();
        for samples in [falls, rises, climbs] {
            let stats = analyze(&samples, 1e-3);
            assert_eq!(stats.kind, SignalKind::Changing, "{samples:?}");
            assert_eq!(stats.frequency, None);
            assert_eq!(stats.duty, None);
            assert_eq!(stats.periods, 0);
        }
    }

    /// Two rises that lie five samples apart or less leave too little between them to
    /// measure, and the signal is called changing. Six apart are enough.
    #[test]
    fn rises_too_close_together_leave_nothing_to_measure() {
        // Low for five samples, high for two, low again for the gap, and high to the end.
        let with_gap = |gap: usize| -> Vec<f32> {
            (0..20)
                .map(|index| if index < 5 || (7..7 + gap).contains(&index) { 0.0 } else { 5.0 })
                .collect()
        };
        for gap in [2usize, 3] {
            let stats = analyze(&with_gap(gap), 1e-3);
            assert_eq!(stats.kind, SignalKind::Changing, "rises {} samples apart", gap + 2);
            assert_eq!(stats.frequency, None);
        }
        let stats = analyze(&with_gap(4), 1e-3);
        assert_eq!(stats.periods, 1);
        assert!((stats.frequency.unwrap() * 6e-3 - 1.0).abs() < 1e-9, "{:?}", stats.frequency);
    }

    /// A signal that begins after a long rest is measured all the same: what counts is
    /// how far its first rise and its last are apart, not how late the first one comes.
    #[test]
    fn a_signal_that_begins_after_a_long_rest_is_measured_all_the_same() {
        let samples: Vec<f32> = (0..72)
            .map(|index| if index >= 40 && index % 8 < 4 { 5.0 } else { 0.0 })
            .collect();
        let stats = analyze(&samples, 1e-3);
        assert_eq!(stats.periods, 3);
        assert!((stats.frequency.unwrap() - 125.0).abs() < 1e-9, "{:?}", stats.frequency);
        assert!((stats.duty.unwrap() - 0.5).abs() < 1e-12, "{:?}", stats.duty);
    }

    /// A sample that stands exactly on the edge of the band under the top is not at the top,
    /// and one on the edge of the band over the bottom is not at the bottom: it has to be
    /// inside. A wave between 0 and 100 that spends a fifth of its time on a shoulder at 88,
    /// which is the edge to the last bit, stands at its two levels for four fifths of the
    /// time, and that is too little for a wave of two levels. One more, 89, and the shoulder
    /// is at the top. The same holds upside down, with shoulders at 12 and at 11.
    #[test]
    fn a_shoulder_on_the_edge_of_a_level_is_not_at_the_level() {
        let wave = |shoulder: f32, upside_down: bool| -> Vec<f32> {
            (0..120)
                .map(|index| {
                    let value = match index % 20 {
                        0..=7 => 0.0,
                        10..=17 => 100.0,
                        _ => shoulder,
                    };
                    if upside_down {
                        100.0 - value
                    } else {
                        value
                    }
                })
                .collect()
        };
        for upside_down in [false, true] {
            let on_the_edge = analyze(&wave(88.0, upside_down), 1e-3);
            assert_eq!(on_the_edge.kind, SignalKind::Periodic, "upside down: {upside_down}");
            let inside = analyze(&wave(89.0, upside_down), 1e-3);
            assert_eq!(inside.kind, SignalKind::Pulse, "upside down: {upside_down}");
        }
    }

    /// A ramp that falls, and rests for a fifth of its time at the bottom before it jumps
    /// back, is still a ramp. Hardly a step of it goes up, and that is what makes it one: a
    /// step that stands still goes neither up nor down, and is counted for neither.
    #[test]
    fn a_ramp_that_falls_and_rests_at_its_bottom_is_still_a_ramp() {
        let mut samples = Vec::new();
        for _ in 0..6 {
            for index in 0..32 {
                samples.push(1.0 - 2.0 * index as f32 / 31.0);
            }
            // Eight moments more at the bottom: eight steps of nothing.
            for _ in 0..8 {
                samples.push(-1.0);
            }
        }
        let stats = analyze(&samples, 1e-5);
        assert_eq!(stats.kind, SignalKind::Sawtooth, "{stats:?}");
        assert_eq!(stats.periods, 4);
    }

    /// A ramp with only eight samples to its period is a ramp. Between two of its rises
    /// there are eight samples and seven steps, and six of the seven go up: the share that
    /// rises is counted against the steps there are, not against the samples.
    #[test]
    fn a_ramp_of_eight_samples_to_a_period_is_a_ramp() {
        let mut samples: Vec<f32> = (0..16).map(|index| (index % 8) as f32).collect();
        samples.extend([7.0; 4]);
        let stats = analyze(&samples, 1e-3);
        assert_eq!(stats.periods, 1);
        assert_eq!(stats.kind, SignalKind::Sawtooth, "{stats:?}");
    }

    /// A swing of exactly a tenth of the level it rides on is a wave of its own, and one
    /// that is less is a ripple on the level. Held with a wave of two levels about 10: from
    /// 9.5 to 10.5 it is a square wave, and from 9.53125 to 10.46875 a ripple.
    #[test]
    fn a_swing_of_a_tenth_of_its_level_is_a_wave_and_less_is_a_ripple() {
        let about_ten = |half: f32| -> Vec<f32> {
            (0..96).map(|index| if index % 16 < 8 { 10.0 - half } else { 10.0 + half }).collect()
        };
        let on_the_border = analyze(&about_ten(0.5), 1e-3);
        assert_eq!((on_the_border.mean, on_the_border.peak_to_peak), (10.0, 1.0));
        assert_eq!(on_the_border.kind, SignalKind::Square, "{on_the_border:?}");
        let below_it = analyze(&about_ten(0.46875), 1e-3);
        assert_eq!(below_it.kind, SignalKind::Ripple, "{below_it:?}");
    }

    /// A wave is one of two levels when it stands at them for more than 85 samples of a
    /// hundred. With seventeen of every twenty at the top or at the bottom it is on that
    /// border, and is not yet one; with eighteen it is.
    #[test]
    fn seventeen_samples_of_twenty_at_two_levels_are_not_yet_a_wave_of_two_levels() {
        // Low for eight samples, one on the way up, high, and the rest on the way down.
        let wave = |high: usize| -> Vec<f32> {
            (0..100)
                .map(|index| match index % 20 {
                    0..=7 => 0.0,
                    8 => 30.0,
                    place if place < 9 + high => 100.0,
                    _ => 70.0,
                })
                .collect()
        };
        let seventeen = analyze(&wave(9), 1e-3);
        assert_eq!(seventeen.kind, SignalKind::Periodic, "{seventeen:?}");
        let eighteen = analyze(&wave(10), 1e-3);
        assert!(matches!(eighteen.kind, SignalKind::Square | SignalKind::Pulse), "{eighteen:?}");
    }

    /// Levels that creep are not a ramp. The three levels of a motor on pulses, each of them
    /// sinking a little while it lasts, have steps of one size nearly everywhere and hardly
    /// ever rise, and that was enough to be called a sawtooth, with levels that sank by a
    /// thousandth of the swing. What makes a ramp is that its usual steps, taken together,
    /// carry it across its swing, and these carry it a small part of the way.
    #[test]
    fn levels_that_creep_are_not_a_ramp() {
        for droop in [0.001f64, 0.01, 0.05] {
            let samples: Vec<f32> = (0..1000)
                .map(|index| {
                    let place = index % 200;
                    let (level, into) = match place {
                        0..=119 => (0.2, place as f64 / 120.0),
                        120..=139 => (6.35, (place - 120) as f64 / 20.0),
                        _ => (2.1, (place - 140) as f64 / 60.0),
                    };
                    (level - droop * 6.35 * into) as f32
                })
                .collect();
            let stats = analyze(&samples, 5e-6);
            assert_eq!(stats.kind, SignalKind::Periodic, "levels that sink by {droop} of the swing: {stats:?}");
        }
    }

    /// A ramp is one however many samples it takes: two thousand to a period as well as
    /// eight.
    #[test]
    fn a_slow_ramp_is_a_ramp() {
        let samples: Vec<f32> = (0..9000).map(|index| (index % 2000) as f32 / 2000.0).collect();
        let stats = analyze(&samples, 1e-6);
        assert_eq!(stats.kind, SignalKind::Sawtooth, "{stats:?}");
        assert_eq!(stats.periods, 3);
    }

    /// The steps of a ramp carry it across half its swing at the least. A wave that climbs
    /// half the way in eight even steps and jumps the other half is on that border, and is
    /// a ramp still; one that climbs seven such steps and jumps the rest is none.
    #[test]
    fn a_ramp_carries_half_its_swing() {
        let wave = |steps: usize| -> Vec<f32> {
            let period = steps + 2;
            (0..6 * period)
                .map(|index| {
                    let place = index % period;
                    if place <= steps {
                        0.5 * place as f32
                    } else {
                        8.0
                    }
                })
                .collect()
        };
        let half = analyze(&wave(8), 1e-3);
        assert_eq!(half.kind, SignalKind::Sawtooth, "{half:?}");
        let less = analyze(&wave(7), 1e-3);
        assert_eq!(less.kind, SignalKind::Periodic, "{less:?}");
    }

    /// A ramp is straight: seven in ten of its steps are of a size. A wave that climbs by
    /// two slopes, a steep one and then one a fifth as steep, and falls back at once, hardly
    /// ever falls, and its steep steps carry it nearly all the way. Where four in ten of its
    /// steps are the shallow ones it is bent, and is no ramp; where two in ten are, it is one.
    #[test]
    fn seven_in_ten_steps_of_a_ramp_are_of_a_size() {
        let wave = |steep: usize| -> Vec<f32> {
            let mut samples = Vec::new();
            for _ in 0..5 {
                let mut level = 0.0f32;
                for place in 0..100 {
                    samples.push(level);
                    level += if place < steep { 1.0 } else { 0.2 };
                }
            }
            samples
        };
        let straight = analyze(&wave(80), 1e-4);
        assert_eq!(straight.kind, SignalKind::Sawtooth, "{straight:?}");
        let bent = analyze(&wave(60), 1e-4);
        assert_eq!(bent.kind, SignalKind::Periodic, "{bent:?}");
    }

    /// A signal nobody worked out: one of seven makes (a sine, a wave of two levels, a wave
    /// of two slopes, a ripple on a level, a walk, jumps between five levels, a level that
    /// stands still), of a size, a level, a length and a period that the generator picks.
    fn made_up(next: &mut impl FnMut() -> u64) -> Vec<f32> {
        let mut pick = |from: &[f64]| from[(next() % from.len() as u64) as usize];
        let size = pick(&[0.01, 0.5, 1.0, 3.3, 5.0, 12.0, 230.0]);
        let level = pick(&[0.0, 0.0, 1.0, -3.0, 2.5, 50.0, 1000.0]);
        let count = 32 + (next() % 369) as usize;
        let period = 4.0 + (next() % 5600) as f64 / 100.0;
        let phase = (next() % 1000) as f64 / 1000.0;
        let share = 0.02 + (next() % 97) as f64 / 100.0;
        let make = next() % 7;
        let mut walk = 0.0f64;
        (0..count)
            .map(|index| {
                let turn = (index as f64 / period + phase).fract();
                let shape = match make {
                    0 => (TAU * turn).sin(),
                    1 => {
                        if turn < share {
                            1.0
                        } else {
                            -1.0
                        }
                    }
                    2 => {
                        if turn < share {
                            2.0 * turn / share - 1.0
                        } else {
                            1.0 - 2.0 * (turn - share) / (1.0 - share)
                        }
                    }
                    3 => 0.03 * (TAU * turn).sin(),
                    4 => {
                        walk += (next() % 201) as f64 / 100.0 - 1.0;
                        0.1 * walk
                    }
                    5 => (next() % 5) as f64 / 2.0 - 1.0,
                    _ => 0.0,
                };
                (level + size * shape) as f32
            })
            .collect()
    }

    /// Two thousand signals made up by a generator. Nobody knows what each of them should
    /// be called, and that is the point: whatever a signal is, measuring it must not fail,
    /// and what comes back must be figures that can be.
    ///
    /// - The mean lies between the least and the most, the swing is their difference, the
    ///   effective value is no less than the mean, and what alternates is no more than half
    ///   the swing.
    /// - A signal that is steady or only changing has no frequency, no duty and no periods.
    ///   Any other has all three: a frequency no higher than one period to a sample, a duty
    ///   between nothing and all, and whole periods that fit into the samples there are.
    /// - The same signal twice as large has the same name, the same frequency, the same duty
    ///   and as many periods, and every figure of it is twice as large, to the last bit:
    ///   nothing in the measuring knows a volt from a millivolt, but for the one floor under
    ///   which a signal is called steady, and the signals that lie on that floor are left out.
    /// - The same samples taken twice as fast are twice the frequency, and nothing else.
    /// - What the signal was called a moment ago changes its name at the most, never a
    ///   figure, and a name it was given it keeps when it is asked again with that name.
    ///
    /// And every name there is was given at least once, so that no name is held by nothing.
    #[test]
    fn whatever_the_signal_the_measure_holds_together() {
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let names = [
            SignalKind::Steady,
            SignalKind::Ripple,
            SignalKind::Sine,
            SignalKind::Square,
            SignalKind::Pulse,
            SignalKind::Triangle,
            SignalKind::Sawtooth,
            SignalKind::Periodic,
            SignalKind::Changing,
        ];
        let mut given = [0usize; 9];
        let dt = 1e-3;
        for round in 0..2000 {
            let samples = made_up(&mut next);
            let was = names[(next() % 9) as usize];
            let fresh = analyze(&samples, dt);
            let stats = analyze_after(&samples, dt, was);
            let told = |what: &str| format!("signal {round}, {what}: {stats:?} of {samples:?}");
            given[names.iter().position(|name| *name == fresh.kind).expect("a name of the nine")] += 1;

            // Figures that can be.
            let slack = 1e-6 * stats.min.abs().max(stats.max.abs()) + 1e-12;
            assert!(stats.min <= stats.max, "{}", told("least and most"));
            assert_eq!(stats.peak_to_peak, stats.max - stats.min, "{}", told("the swing"));
            assert!(stats.mean >= stats.min - slack && stats.mean <= stats.max + slack, "{}", told("the mean"));
            assert!(stats.rms + slack >= stats.mean.abs(), "{}", told("the effective value"));
            assert!(stats.ac_rms >= 0.0 && stats.ac_rms <= 0.5 * stats.peak_to_peak + slack, "{}", told("what alternates"));
            if matches!(stats.kind, SignalKind::Steady | SignalKind::Changing) {
                assert_eq!((stats.frequency, stats.duty, stats.periods), (None, None, 0), "{}", told("no period"));
            } else {
                let frequency = stats.frequency.expect("a frequency");
                let duty = stats.duty.expect("a duty");
                assert!(frequency.is_finite() && frequency > 0.0 && frequency * dt <= 1.0 + 1e-9, "{}", told("the frequency"));
                assert!((0.0..=1.0).contains(&duty), "{}", told("the duty"));
                assert!(stats.periods >= 1, "{}", told("the periods"));
                let taken = stats.periods as f64 / (frequency * dt);
                assert!(taken <= (samples.len() - 1) as f64 + 1e-6, "{}", told("whole periods in the samples"));
            }

            // Twice as large.
            if !(0.5e-3..1e-3).contains(&stats.peak_to_peak) {
                let doubled: Vec<f32> = samples.iter().map(|value| 2.0 * value).collect();
                let twice = analyze_after(&doubled, dt, was);
                assert_eq!(
                    (twice.kind, twice.frequency, twice.duty, twice.periods),
                    (stats.kind, stats.frequency, stats.duty, stats.periods),
                    "{}",
                    told("twice as large")
                );
                assert_eq!(
                    [twice.min, twice.max, twice.mean, twice.rms, twice.ac_rms, twice.peak_to_peak],
                    [stats.min, stats.max, stats.mean, stats.rms, stats.ac_rms, stats.peak_to_peak].map(|figure| 2.0 * figure),
                    "{}",
                    told("the figures of twice as large")
                );
            }

            // Twice as fast.
            let quick = analyze_after(&samples, 0.5 * dt, was);
            assert_eq!(quick.frequency, stats.frequency.map(|frequency| 2.0 * frequency), "{}", told("twice as fast"));
            assert_eq!((quick.kind, quick.duty, quick.periods), (stats.kind, stats.duty, stats.periods), "{}", told("twice as fast"));
            assert_eq!([quick.mean, quick.rms, quick.ac_rms], [stats.mean, stats.rms, stats.ac_rms], "{}", told("twice as fast"));

            // The name it had, and the name it is given.
            assert_eq!(
                [fresh.min, fresh.max, fresh.mean, fresh.rms, fresh.ac_rms, fresh.peak_to_peak],
                [stats.min, stats.max, stats.mean, stats.rms, stats.ac_rms, stats.peak_to_peak],
                "{}",
                told("the name it had changed a figure")
            );
            assert_eq!((fresh.frequency, fresh.duty, fresh.periods), (stats.frequency, stats.duty, stats.periods), "{}", told("the name it had"));
            assert_eq!(analyze_after(&samples, dt, stats.kind).kind, stats.kind, "{}", told("a name given is kept"));
        }
        for (name, times) in names.iter().zip(given) {
            assert!(times > 0, "no made-up signal was called {name:?}: {given:?}");
        }
        println!("given: {:?}", names.iter().zip(given).collect::<Vec<_>>());
    }

    /// With fewer than sixteen samples to a period the corners of a triangle take too large
    /// a share of its steps for them to be even, and it is named by its other two measures
    /// alone. With sixteen the evenness is asked: a wave of sixteen samples that goes up and
    /// down by steps of two sizes is as far from a sine as a triangle is, and rises as often,
    /// and is no triangle. With steps of one size it is one.
    #[test]
    fn with_sixteen_samples_to_a_period_the_steps_of_a_triangle_have_to_be_even() {
        let of = |one_period: [f32; 16]| -> WaveStats {
            let samples: Vec<f32> = (0..96).map(|index| one_period[index % 16]).collect();
            analyze(&samples, 1e-3)
        };
        let uneven = of([1.0, 2.0, 5.0, 6.0, 6.0, 5.0, 2.0, 1.0, -1.0, -2.0, -5.0, -6.0, -6.0, -5.0, -2.0, -1.0]);
        assert!((uneven.frequency.unwrap() - 62.5).abs() < 1e-9, "{uneven:?}");
        assert_eq!(uneven.kind, SignalKind::Periodic, "{uneven:?}");
        let even = of([0.0, 2.0, 4.0, 6.0, 8.0, 6.0, 4.0, 2.0, 0.0, -2.0, -4.0, -6.0, -8.0, -6.0, -4.0, -2.0]);
        assert!((even.frequency.unwrap() - 62.5).abs() < 1e-9, "{even:?}");
        assert_eq!(even.kind, SignalKind::Triangle, "{even:?}");
    }
}
