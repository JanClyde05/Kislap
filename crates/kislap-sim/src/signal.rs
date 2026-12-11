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
/// a repeating signal by turns for as long as anybody watched. So a sine is kept a sine
/// until it is clearly something else: the border it has to cross to lose the name lies
/// beyond the one it crossed to get it, and a signal between the two keeps the name it
/// came with.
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
    let straight = step > 0.0 && spread / step < 0.35;
    // And whether it goes up or down a ramp: most of its steps are of a size, whatever its
    // one return is. A wave that stands at one level, jumps to another and stands there is
    // no ramp, however seldom it rises: most of its steps are nothing at all.
    let mut by_size = steps.clone();
    by_size.sort_by(f64::total_cmp);
    let usual = by_size.get(by_size.len() / 2).copied().unwrap_or(0.0);
    let alike = steps.iter().filter(|each| (usual / 3.0..=usual * 3.0).contains(*each)).count();
    let ramps = usual > 1e-3 * peak_to_peak / period_samples.max(1.0) && alike as f64 >= 0.7 * steps.len() as f64;

    stats.mean = span_mean;
    stats.rms = span_squares.sqrt();
    stats.ac_rms = span_ac;
    stats.frequency = Some(frequency);
    stats.duty = Some(duty);
    stats.periods = periods;
    stats.kind = if peak_to_peak < 0.1 * span_mean.abs() {
        SignalKind::Ripple
    } else if level_share > 0.85 {
        if (0.45..=0.55).contains(&duty) {
            SignalKind::Square
        } else {
            SignalKind::Pulse
        }
    } else if distortion < if was == SignalKind::Sine { SINE_KEPT } else { SINE } {
        SignalKind::Sine
    } else if (0.07..0.2).contains(&distortion) && (0.35..0.65).contains(&rising_share) && (straight || period_samples < 16.0) {
        // With fewer than sixteen samples to a period the corners take too large a share
        // of the steps for them to be even: there the two measures above decide alone.
        SignalKind::Triangle
    } else if distortion > 0.5 && !(0.15..0.85).contains(&rising_share) && ramps {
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
}
