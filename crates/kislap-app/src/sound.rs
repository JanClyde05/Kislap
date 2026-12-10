//! Sound effects. Every sound is made here from sines and noise when the application starts;
//! there are no sound files.
//!
//! The sounds are short and quiet: a click when a part goes down, two notes when a wire
//! connects, the letter K in Morse code when the application opens. They can be switched off.
//!
//! The speakers are opened on a thread of their own, so that a slow or missing sound card
//! neither delays the first frame nor stops the application.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// The short and the long signal of Morse code.
    Dit,
    Dah,
    /// A part put down.
    Place,
    /// A wire that connected.
    Connect,
    /// A switch thrown.
    Switch,
    Delete,
    /// A scope probe put on.
    Probe,
    /// Something that could not be done.
    Error,
    /// A part burning out.
    Burn,
    /// A circuit opened.
    Open,
    Saved,
    /// A practice problem solved.
    Solved,
    /// The smallest click: one step of something.
    Tick,
    /// One view giving way to another.
    Whoosh,
    /// The spark of the opening: the mark is complete, and current jumps across it.
    Spark,
    /// A circuit taking power: a hum that rises while the traces of the opening draw.
    Energise,
    /// One more thing joined to the circuit: a small bright note.
    Link,
    /// The circuit is whole and the application is there: two notes, the second higher.
    Ready,
    /// The light that passes over the name: a soft shimmer.
    Glint,
    /// Leaving: the two notes of [`Sound::Ready`] the other way about, the second lower.
    Farewell,
    /// A circuit letting go of its power: the hum of the opening, falling and dying away.
    PowerDown,
    /// A trace of the opening reaching its end: one note of a scale that climbs, so that the
    /// circuit is heard joining itself up, end after end. The number is the step of the scale.
    Note(u8),
    /// A speed controller that has just been given its battery: three notes that climb,
    /// which it sounds through the windings of its motor.
    EscWakes,
    /// One of the short beeps it counts the cells of its battery with.
    EscBeep,
    /// The long beep that says it is armed.
    EscArmed,
}

/// The scale the notes of the opening climb: five notes to the octave, which sound well in
/// any order and all at once.
const SCALE: [f32; 11] = [
    523.3, 587.3, 659.3, 784.0, 880.0, 1046.5, 1174.7, 1318.5, 1568.0, 1760.0, 2093.0,
];

/// How many notes the scale of the opening has.
pub const NOTES: u8 = SCALE.len() as u8;

const ALL: [Sound; 35] = [
    Sound::Dit,
    Sound::Dah,
    Sound::Place,
    Sound::Connect,
    Sound::Switch,
    Sound::Delete,
    Sound::Probe,
    Sound::Error,
    Sound::Burn,
    Sound::Open,
    Sound::Saved,
    Sound::Solved,
    Sound::Tick,
    Sound::Whoosh,
    Sound::Spark,
    Sound::Energise,
    Sound::Link,
    Sound::Ready,
    Sound::Glint,
    Sound::Farewell,
    Sound::PowerDown,
    Sound::Note(0),
    Sound::Note(1),
    Sound::Note(2),
    Sound::Note(3),
    Sound::Note(4),
    Sound::Note(5),
    Sound::Note(6),
    Sound::Note(7),
    Sound::Note(8),
    Sound::Note(9),
    Sound::Note(10),
    Sound::EscWakes,
    Sound::EscBeep,
    Sound::EscArmed,
];

/// The length of a Morse dot, in seconds: the opening keys the mark in at this speed.
pub const MORSE_UNIT: f64 = 0.073;

/// Numbers that look random, the same every time.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / 8_388_608.0 - 1.0
    }
}

/// A note that starts and ends gently. `attack` and `release` are in seconds.
fn tone(rate: f32, freq: f32, seconds: f32, attack: f32, release: f32, level: f32) -> Vec<f32> {
    let count = (rate * seconds) as usize;
    (0..count)
        .map(|index| {
            let t = index as f32 / rate;
            let rise = (t / attack).min(1.0);
            let fall = ((seconds - t) / release).clamp(0.0, 1.0);
            let wave = (TAU * freq * t).sin() + 0.18 * (TAU * 2.0 * freq * t).sin();
            level * rise * fall * wave
        })
        .collect()
}

/// A note that dies away by itself, like something struck.
fn pluck(rate: f32, freq: f32, seconds: f32, level: f32) -> Vec<f32> {
    let count = (rate * seconds) as usize;
    (0..count)
        .map(|index| {
            let t = index as f32 / rate;
            let rise = (t / 0.002).min(1.0);
            level * rise * (-5.0 * t / seconds).exp() * (TAU * freq * t).sin()
        })
        .collect()
}

/// A note sliding from one pitch to another while it dies away.
fn slide(rate: f32, from: f32, to: f32, seconds: f32, level: f32) -> Vec<f32> {
    let count = (rate * seconds) as usize;
    let mut phase = 0.0f32;
    (0..count)
        .map(|index| {
            let part = index as f32 / count as f32;
            let freq = from * (to / from).powf(part);
            phase += TAU * freq / rate;
            let rise = (part / 0.05).min(1.0);
            level * rise * (1.0 - part).powf(1.5) * phase.sin()
        })
        .collect()
}

/// A burst of noise that dies away: `dull` near 1 makes it a thud, near 0 a tick.
fn burst(rate: f32, seconds: f32, dull: f32, level: f32, seed: u32) -> Vec<f32> {
    let count = (rate * seconds) as usize;
    let mut noise = Noise(seed);
    let mut held = 0.0f32;
    (0..count)
        .map(|index| {
            let t = index as f32 / rate;
            held += (1.0 - dull) * (noise.next() - held);
            level * (-6.0 * t / seconds).exp() * held
        })
        .collect()
}

/// One sound laid over another, the second starting `delay` seconds in.
fn over(rate: f32, mut first: Vec<f32>, second: &[f32], delay: f32) -> Vec<f32> {
    let offset = (rate * delay) as usize;
    if first.len() < offset + second.len() {
        first.resize(offset + second.len(), 0.0);
    }
    for (index, sample) in second.iter().enumerate() {
        first[offset + index] += sample;
    }
    first
}

/// The samples of a sound at the given sample rate.
fn make(sound: Sound, rate: f32) -> Vec<f32> {
    let unit = MORSE_UNIT as f32;
    match sound {
        Sound::Dit => tone(rate, 660.0, unit, 0.004, 0.012, 0.30),
        Sound::Dah => tone(rate, 660.0, 3.0 * unit, 0.004, 0.012, 0.30),
        Sound::Place => over(
            rate,
            burst(rate, 0.012, 0.75, 0.5, 7),
            &pluck(rate, 520.0, 0.07, 0.22),
            0.0,
        ),
        Sound::Connect => over(
            rate,
            pluck(rate, 784.0, 0.06, 0.20),
            &pluck(rate, 1046.5, 0.09, 0.20),
            0.045,
        ),
        Sound::Switch => over(
            rate,
            burst(rate, 0.008, 0.2, 0.55, 3),
            &pluck(rate, 190.0, 0.04, 0.30),
            0.0,
        ),
        Sound::Delete => slide(rate, 420.0, 170.0, 0.11, 0.24),
        Sound::Probe => pluck(rate, 1174.7, 0.08, 0.18),
        Sound::Error => over(
            rate,
            tone(rate, 196.0, 0.09, 0.005, 0.03, 0.26),
            &tone(rate, 185.0, 0.12, 0.005, 0.05, 0.26),
            0.13,
        ),
        Sound::Burn => {
            // A crackle that dies away, with a pop at the start.
            let mut noise = Noise(11);
            let seconds = 0.5;
            let count = (rate * seconds) as usize;
            let mut held = 0.0f32;
            let mut crackle = 0.0f32;
            let hiss: Vec<f32> = (0..count)
                .map(|index| {
                    let t = index as f32 / rate;
                    if noise.next() > 0.985 {
                        crackle = 1.0;
                    }
                    crackle *= 0.995;
                    held += 0.5 * (noise.next() - held);
                    0.28 * (-4.5 * t / seconds).exp() * held * (0.35 + 0.65 * crackle)
                })
                .collect();
            over(rate, hiss, &pluck(rate, 110.0, 0.09, 0.4), 0.0)
        }
        Sound::Open => slide(rate, 330.0, 660.0, 0.12, 0.16),
        Sound::Saved => over(
            rate,
            pluck(rate, 659.3, 0.08, 0.18),
            &pluck(rate, 880.0, 0.14, 0.18),
            0.07,
        ),
        Sound::Solved => {
            let mut all = Vec::new();
            for (step, freq) in [523.3f32, 659.3, 784.0, 1046.5].into_iter().enumerate() {
                all = over(rate, all, &pluck(rate, freq, 0.22, 0.2), 0.085 * step as f32);
            }
            all
        }
        Sound::Tick => burst(rate, 0.006, 0.35, 0.3, 5),
        Sound::Whoosh => {
            let seconds = 0.22;
            let count = (rate * seconds) as usize;
            let mut noise = Noise(19);
            let mut held = 0.0f32;
            (0..count)
                .map(|index| {
                    let part = index as f32 / count as f32;
                    // The noise opens up and closes again.
                    held += (0.02 + 0.25 * part) * (noise.next() - held);
                    0.5 * (part * std::f32::consts::PI).sin().powi(2) * held
                })
                .collect()
        }
        Sound::Spark => {
            // A crackle, a bright note over it and a low one under it.
            let crackle = burst(rate, 0.05, 0.12, 0.42, 23);
            let high = over(rate, crackle, &pluck(rate, 1568.0, 0.14, 0.15), 0.004);
            over(rate, high, &pluck(rate, 98.0, 0.12, 0.3), 0.0)
        }
        Sound::Energise => {
            // A hum that climbs an octave, with the overtones a transformer has, swelling
            // and then letting go.
            let seconds = 0.66;
            let count = (rate * seconds) as usize;
            let mut phase = 0.0f32;
            (0..count)
                .map(|index| {
                    let part = index as f32 / count as f32;
                    let freq = 82.4 * 2.0f32.powf(part);
                    phase += TAU * freq / rate;
                    let swell = (part * std::f32::consts::PI).sin().powf(1.4);
                    let tremble = 0.88 + 0.12 * (TAU * 11.0 * part * seconds).sin();
                    let wave = phase.sin() + 0.38 * (2.0 * phase).sin() + 0.2 * (3.0 * phase).sin();
                    0.17 * swell * tremble * wave
                })
                .collect()
        }
        Sound::Link => pluck(rate, 1318.5, 0.07, 0.12),
        Sound::Glint => {
            // Two high notes a fifth apart that swell and fade, drifting up a little.
            let seconds = 0.62;
            let count = (rate * seconds) as usize;
            let (mut low, mut high) = (0.0f32, 0.0f32);
            (0..count)
                .map(|index| {
                    let part = index as f32 / count as f32;
                    let lift = 1.0 + 0.06 * part;
                    low += TAU * 2093.0 * lift / rate;
                    high += TAU * 3136.0 * lift / rate;
                    let swell = (part * std::f32::consts::PI).sin().powi(2);
                    0.055 * swell * (low.sin() + 0.6 * high.sin())
                })
                .collect()
        }
        Sound::Note(step) => {
            // Struck, with a little of its octave for brightness.
            let freq = SCALE[usize::from(step).min(SCALE.len() - 1)];
            over(
                rate,
                pluck(rate, freq, 0.13, 0.15),
                &pluck(rate, 2.0 * freq, 0.06, 0.035),
                0.0,
            )
        }
        Sound::Farewell => {
            let low = pluck(rate, 164.8, 0.34, 0.13);
            let first = over(rate, low, &pluck(rate, 987.8, 0.3, 0.17), 0.0);
            over(rate, first, &pluck(rate, 659.3, 0.55, 0.19), 0.13)
        }
        Sound::PowerDown => {
            // The hum of the opening the other way: it falls an octave and a half and
            // lets go, slower at the end, as a fan does that has lost its power.
            let seconds = 0.62;
            let count = (rate * seconds) as usize;
            let mut phase = 0.0f32;
            (0..count)
                .map(|index| {
                    let part = index as f32 / count as f32;
                    let freq = 164.8 * 2.0f32.powf(-1.5 * part.powf(0.8));
                    phase += TAU * freq / rate;
                    let rise = (part / 0.06).min(1.0);
                    let fall = (1.0 - part).powf(1.3);
                    let tremble = 0.9 + 0.1 * (TAU * 9.0 * part * seconds).sin();
                    let wave = phase.sin() + 0.34 * (2.0 * phase).sin() + 0.16 * (3.0 * phase).sin();
                    0.16 * rise * fall * tremble * wave
                })
                .collect()
        }
        Sound::Ready => {
            let low = pluck(rate, 164.8, 0.3, 0.16);
            let first = over(rate, low, &pluck(rate, 659.3, 0.32, 0.2), 0.0);
            over(rate, first, &pluck(rate, 987.8, 0.5, 0.2), 0.11)
        }
        // The windings of a motor as a loudspeaker: thin, plain notes.
        Sound::EscWakes => {
            let mut all = Vec::new();
            for (step, freq) in [1046.5f32, 1318.5, 1568.0].into_iter().enumerate() {
                all = over(rate, all, &tone(rate, freq, 0.11, 0.004, 0.02, 0.13), 0.14 * step as f32);
            }
            all
        }
        Sound::EscBeep => tone(rate, 1568.0, 0.09, 0.004, 0.02, 0.13),
        Sound::EscArmed => tone(rate, 1568.0, 0.42, 0.004, 0.04, 0.13),
    }
}

struct Voice {
    samples: Arc<[f32]>,
    /// Frames still to wait before it starts.
    wait: usize,
    at: usize,
    level: f32,
}

/// Something spoken: a recording at its own rate, played once.
struct Speech {
    samples: Arc<[f32]>,
    /// Samples a second in the recording.
    rate: f32,
    /// Where it has got to, in samples of the recording.
    at: f64,
    paused: bool,
}

/// A buzzer in the circuit that is sounding: the pitch and the loudness it is asked to
/// have, the ones it has, which follow those without a click, and where its wave is.
#[derive(Clone, Copy, Default)]
struct Hum {
    hertz: f32,
    level: f32,
    now_hertz: f32,
    now_level: f32,
    phase: f32,
}

#[derive(Default)]
struct Shared {
    /// The buzzers of the circuit.
    hums: Vec<Hum>,
    /// Sounds asked for, with when each is to start and how loud.
    asked: Vec<(Sound, Instant, f32)>,
    voices: Vec<Voice>,
    bank: Vec<Arc<[f32]>>,
    rate: f32,
    speech: Option<Speech>,
    /// What the sound is playing through, by the name Windows has for it.
    device: Option<String>,
}

impl Shared {
    /// Adds what is playing into `out`, which holds `channels` samples for every frame.
    fn mix(&mut self, out: &mut [f32], channels: usize) {
        // Speakers that are still being opened get silence, and what was asked for waits
        // until they are open: nothing is thrown away, and nothing spoken runs ahead.
        if self.rate <= 0.0 {
            out.fill(0.0);
            return;
        }
        let now = Instant::now();
        for (sound, when, level) in std::mem::take(&mut self.asked) {
            // A sound that is long overdue would only confuse: it is left out.
            if now.saturating_duration_since(when) > Duration::from_millis(250) {
                continue;
            }
            let Some(index) = ALL.iter().position(|other| *other == sound) else {
                continue;
            };
            let Some(samples) = self.bank.get(index) else {
                continue;
            };
            let wait = when.saturating_duration_since(now).as_secs_f32() * self.rate;
            self.voices.push(Voice {
                samples: samples.clone(),
                wait: wait as usize,
                at: 0,
                level,
            });
        }
        out.fill(0.0);
        // A recording has its own rate: it is read at that rate, between its samples.
        let step = self
            .speech
            .as_ref()
            .map_or(0.0, |speech| f64::from(speech.rate) / f64::from(self.rate.max(1.0)));
        for frame in out.chunks_mut(channels.max(1)) {
            let mut sum = 0.0f32;
            for voice in &mut self.voices {
                if voice.wait > 0 {
                    voice.wait -= 1;
                } else if let Some(sample) = voice.samples.get(voice.at) {
                    sum += sample * voice.level;
                    voice.at += 1;
                }
            }
            for hum in &mut self.hums {
                // Loudness comes and goes over a few thousandths of a second, so that a
                // buzzer switched on and off is a beep and not a click.
                hum.now_level += (hum.level - hum.now_level) * 0.004;
                if hum.level > 0.0 {
                    hum.now_hertz = if hum.now_level < 0.002 { hum.hertz } else { hum.now_hertz + (hum.hertz - hum.now_hertz) * 0.02 };
                }
                if hum.now_level < 1e-4 {
                    continue;
                }
                hum.phase = (hum.phase + hum.now_hertz / self.rate).fract();
                // The hard-edged sound of a small buzzer: the note, and the odd notes above
                // it as far as the speakers can go.
                let turn = hum.phase * std::f32::consts::TAU;
                let mut wave = turn.sin();
                for (multiple, share) in [(3.0f32, 0.33f32), (5.0, 0.2), (7.0, 0.14)] {
                    if hum.now_hertz * multiple < 0.42 * self.rate {
                        wave += share * (turn * multiple).sin();
                    }
                }
                sum += 0.11 * hum.now_level * wave;
            }
            if let Some(speech) = self.speech.as_mut().filter(|speech| !speech.paused) {
                let index = speech.at as usize;
                if let (Some(first), Some(second)) =
                    (speech.samples.get(index), speech.samples.get(index + 1))
                {
                    let part = (speech.at - index as f64) as f32;
                    sum += first + (second - first) * part;
                }
                speech.at += step;
            }
            frame.fill(sum.clamp(-1.0, 1.0));
        }
        self.voices.retain(|voice| voice.at < voice.samples.len());
        self.hums.retain(|hum| hum.level > 0.0 || hum.now_level >= 1e-4);
        if self
            .speech
            .as_ref()
            .is_some_and(|speech| speech.at as usize + 1 >= speech.samples.len())
        {
            self.speech = None;
        }
    }
}

/// The way to the speakers. Asking it for a sound never waits and never fails.
pub struct Audio {
    shared: Arc<Mutex<Shared>>,
    pub on: bool,
    /// The thread that keeps the speakers open has been started.
    started: bool,
    /// The sound goes into a film instead of to speakers: it is asked for frame by frame.
    filming: bool,
}

impl Audio {
    /// Opens the speakers in the background. With `on` false nothing is opened at all.
    pub fn new(on: bool) -> Self {
        let shared = Arc::new(Mutex::new(Shared::default()));
        if on {
            Self::start(shared.clone());
        }
        Self {
            shared,
            on,
            started: on,
            filming: false,
        }
    }

    /// Sound for a film: nothing is opened, and what would be heard is handed out with
    /// [`Audio::render`], as many samples at a time as a picture of the film lasts.
    pub fn film(rate: f32) -> Self {
        let shared = Shared {
            bank: ALL.iter().map(|sound| make(*sound, rate).into()).collect(),
            rate,
            device: Some("the film".to_owned()),
            ..Shared::default()
        };
        Self {
            shared: Arc::new(Mutex::new(shared)),
            on: true,
            started: true,
            filming: true,
        }
    }

    /// The next `frames` samples of what would be heard. For a film.
    pub fn render(&self, frames: usize) -> Vec<f32> {
        let mut out = vec![0.0; frames];
        if let Ok(mut shared) = self.shared.lock() {
            shared.mix(&mut out, 1);
        }
        out
    }

    fn start(shared: Arc<Mutex<Shared>>) {
        let _ = std::thread::Builder::new()
            .name("sound".to_owned())
            .spawn(move || run(shared));
    }

    /// Switches the sounds on or off. The speakers are opened the first time they are needed.
    pub fn set_on(&mut self, on: bool) {
        if on && !self.started {
            Self::start(self.shared.clone());
            self.started = true;
        }
        self.on = on;
    }

    pub fn play(&self, sound: Sound) {
        self.play_in(sound, 0.0, 1.0);
    }

    /// The buzzers of the circuit as they sound now: the pitch of each, in hertz, and how
    /// loud it is, 0 to 1. One that is no longer named fades out.
    pub fn hum(&self, tones: &[(f32, f32)]) {
        let Ok(mut shared) = self.shared.lock() else {
            return;
        };
        if tones.is_empty() && shared.hums.is_empty() {
            return;
        }
        let on = self.on;
        if shared.hums.len() < tones.len() {
            shared.hums.resize(tones.len(), Hum::default());
        }
        for (index, hum) in shared.hums.iter_mut().enumerate() {
            match tones.get(index) {
                Some((hertz, level)) if on && *level > 0.0 && *hertz > 20.0 => {
                    hum.hertz = hertz.min(18_000.0);
                    hum.level = level.clamp(0.0, 1.0);
                }
                _ => hum.level = 0.0,
            }
        }
    }

    /// Speaks a recording, in place of whatever was being spoken. Returns whether there are
    /// speakers to speak it through.
    pub fn say(&self, samples: Arc<[f32]>, rate: f32) -> bool {
        if !self.on {
            return false;
        }
        let Ok(mut shared) = self.shared.lock() else {
            return false;
        };
        // No rate yet means the speakers were not opened, or could not be.
        if shared.rate == 0.0 {
            return false;
        }
        shared.speech = Some(Speech {
            samples,
            rate,
            at: 0.0,
            paused: false,
        });
        true
    }

    /// What the sound plays through, as Windows names it: "Speakers (Realtek Audio)",
    /// "Headphones (...)". Nothing while no speakers are open.
    pub fn device(&self) -> Option<String> {
        self.shared.lock().ok().and_then(|shared| shared.device.clone())
    }

    /// Whether something is still being spoken.
    pub fn speaking(&self) -> bool {
        self.shared.lock().map(|shared| shared.speech.is_some()).unwrap_or(false)
    }

    /// Holds what is being spoken, or lets it go on.
    pub fn hold_speech(&self, paused: bool) {
        if let Ok(mut shared) = self.shared.lock() {
            if let Some(speech) = shared.speech.as_mut() {
                speech.paused = paused;
            }
        }
    }

    /// Stops what is being spoken.
    pub fn hush(&self) {
        if let Ok(mut shared) = self.shared.lock() {
            shared.speech = None;
        }
    }

    /// Forgets the sounds that were asked for and have not begun: what was still to come of
    /// something that has been cut short. A sound that is being heard is heard to its end.
    pub fn forget(&self) {
        if let Ok(mut shared) = self.shared.lock() {
            shared.asked.clear();
            shared.voices.retain(|voice| voice.wait == 0 && voice.at > 0);
        }
    }

    /// Plays a sound `seconds` from now, at `level` times its usual loudness.
    pub fn play_in(&self, sound: Sound, seconds: f64, level: f32) {
        if !self.on {
            return;
        }
        if self.filming {
            // A film counts its own time, in samples.
            if let Ok(mut shared) = self.shared.lock() {
                let Some(index) = ALL.iter().position(|other| *other == sound) else {
                    return;
                };
                let wait = (seconds.max(0.0) * f64::from(shared.rate)) as usize;
                if let Some(samples) = shared.bank.get(index).cloned() {
                    shared.voices.push(Voice {
                        samples,
                        wait,
                        at: 0,
                        level,
                    });
                }
            }
            return;
        }
        if let Ok(mut shared) = self.shared.lock() {
            if shared.asked.len() < 160 {
                let when = Instant::now() + Duration::from_secs_f64(seconds.max(0.0));
                shared.asked.push((sound, when, level));
            }
        }
    }
}

/// Keeps the speakers open for as long as the application runs, and keeps to the ones
/// Windows plays through: when headphones are plugged in, taken out or switched off, the
/// sound follows, as it does in every other program. Speakers that cannot be opened are
/// tried again every few seconds.
fn run(shared: Arc<Mutex<Shared>>) {
    loop {
        let failed = Arc::new(std::sync::atomic::AtomicBool::new(false));
        match open(&shared, failed.clone()) {
            Ok((stream, name)) => {
                // Until these speakers fail or others become the ones to play through. Windows
                // is asked every 0.7 s, and believed the second time it says so: while
                // headphones connect it may name nothing, or another device, for a moment,
                // and leaving the speakers for that would cut what is being said.
                let mut elsewhere = 0;
                loop {
                    std::thread::sleep(Duration::from_millis(700));
                    if failed.load(std::sync::atomic::Ordering::Relaxed) {
                        break;
                    }
                    let now = cpal::default_host()
                        .default_output_device()
                        .and_then(|device| device.name().ok());
                    match now {
                        Some(other) if other != name => elsewhere += 2,
                        // Nothing to play through at all: believed after two seconds.
                        None => elsewhere += 1,
                        Some(_) => elsewhere = 0,
                    }
                    if elsewhere >= 3 {
                        break;
                    }
                }
                drop(stream);
            }
            Err(reason) => {
                eprintln!("sound: {reason}");
                std::thread::sleep(Duration::from_secs(3));
            }
        }
        if let Ok(mut state) = shared.lock() {
            state.rate = 0.0;
            state.device = None;
            state.voices.clear();
        }
    }
}

/// Opens the speakers Windows plays through now. Returns the stream, which plays for as long
/// as it is kept, and the name of the speakers.
fn open(
    shared: &Arc<Mutex<Shared>>,
    failed: Arc<std::sync::atomic::AtomicBool>,
) -> Result<(cpal::Stream, String), String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("this computer has nothing to play sound on")?;
    let name = device.name().unwrap_or_else(|_| "the speakers".to_owned());
    let supported = device
        .default_output_config()
        .map_err(|error| error.to_string())?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let channels = config.channels as usize;
    let rate = config.sample_rate.0 as f32;
    let broke = move |error: cpal::StreamError| {
        eprintln!("sound: {error}");
        failed.store(true, std::sync::atomic::Ordering::Relaxed);
    };
    // The sounds are made before the speakers ask for their first samples, which they do
    // the moment they are started. Until the rate is set, further down, they get silence.
    let bank: Vec<Arc<[f32]>> = ALL.iter().map(|sound| make(*sound, rate).into()).collect();
    shared.lock().map_err(|_| "the sound state was lost")?.bank = bank;
    let built = match format {
        cpal::SampleFormat::F32 => {
            let shared = shared.clone();
            let mut feed = Feed::default();
            device.build_output_stream(
                &config,
                move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    feed.begin();
                    if let Ok(mut state) = shared.lock() {
                        state.mix(out, channels);
                    }
                    for sample in out.iter_mut() {
                        *sample += feed.breath();
                    }
                },
                broke,
                None,
            )
        }
        cpal::SampleFormat::I16 => {
            let shared = shared.clone();
            let mut mixed: Vec<f32> = Vec::new();
            let mut feed = Feed::default();
            device.build_output_stream(
                &config,
                move |out: &mut [i16], _: &cpal::OutputCallbackInfo| {
                    feed.begin();
                    mixed.resize(out.len(), 0.0);
                    if let Ok(mut state) = shared.lock() {
                        state.mix(&mut mixed, channels);
                    }
                    for (target, sample) in out.iter_mut().zip(&mixed) {
                        *target = ((sample + feed.breath()) * 32767.0) as i16;
                    }
                },
                broke,
                None,
            )
        }
        other => Err(cpal::BuildStreamError::BackendSpecific {
            err: cpal::BackendSpecificError {
                description: format!("the sound card wants samples as {other:?}"),
            },
        }),
    };
    let started = built
        .map_err(|error| error.to_string())
        .and_then(|stream| stream.play().map(|()| stream).map_err(|error| error.to_string()));
    let stream = started?;
    // Only now is there somewhere for a sound to go: from here on, what is asked for is
    // played, and whoever asks is told so.
    let mut state = shared.lock().map_err(|_| "the sound state was lost")?;
    state.rate = rate;
    state.device = Some(name.clone());
    drop(state);
    Ok((stream, name))
}

/// What the thread that feeds the speakers keeps for itself.
#[derive(Default)]
struct Feed {
    /// The thread has been told that it is in a hurry.
    hurried: bool,
    noise: u32,
}

impl Feed {
    /// Before the first samples: the thread that feeds the speakers is given the highest
    /// priority a program may give. It works for a few millionths of a second every hundredth,
    /// and when another program keeps the processor busy and it has to wait its turn, what is
    /// heard is a stutter. (The sound library means to do this itself and, in this version,
    /// asks for it with the wrong handle.)
    fn begin(&mut self) {
        if !self.hurried {
            self.hurried = true;
            hurry();
        }
    }

    /// A breath of noise far too quiet to hear, a sixty-thousandth of full loudness. Wireless
    /// earphones go to sleep on perfect silence, and then swallow the beginning of the next
    /// sound while they wake: a click of a twentieth of a second can be gone entirely.
    fn breath(&mut self) -> f32 {
        self.noise = self.noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.noise >> 8) as f32 / 8_388_608.0 - 1.0) * 6.0e-5
    }
}

/// Gives the thread that calls it the highest priority a program may give its threads.
#[cfg(windows)]
fn hurry() {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThread() -> *mut std::ffi::c_void;
        fn SetThreadPriority(thread: *mut std::ffi::c_void, priority: i32) -> i32;
    }
    /// `THREAD_PRIORITY_TIME_CRITICAL`.
    const TIME_CRITICAL: i32 = 15;
    // Safe to call: both functions take no pointers of ours, and the handle that the first
    // returns stands for the calling thread and needs no closing.
    unsafe {
        SetThreadPriority(GetCurrentThread(), TIME_CRITICAL);
    }
}

#[cfg(not(windows))]
fn hurry() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speech_is_read_at_its_own_rate_and_then_forgotten() {
        // A ramp recorded at half the rate of the speakers: every sample is heard twice
        // over, the second time half way to the next.
        let mut shared = Shared {
            rate: 44_100.0,
            ..Shared::default()
        };
        shared.speech = Some(Speech {
            samples: vec![0.0, 0.2, 0.4, 0.6].into(),
            rate: 22_050.0,
            at: 0.0,
            paused: false,
        });
        let mut out = vec![0.0f32; 8];
        shared.mix(&mut out, 1);
        for (heard, expected) in out.iter().zip([0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.0, 0.0]) {
            assert!((heard - expected).abs() < 1e-6, "{out:?}");
        }
        assert!(shared.speech.is_none());
        // Held, it says nothing and stays where it is.
        shared.speech = Some(Speech {
            samples: vec![0.5; 100].into(),
            rate: 44_100.0,
            at: 0.0,
            paused: true,
        });
        shared.mix(&mut out, 1);
        assert!(out.iter().all(|sample| *sample == 0.0));
        assert_eq!(shared.speech.as_ref().map(|speech| speech.at), Some(0.0));
    }

    #[test]
    fn every_sound_is_short_quiet_and_ends_in_silence() {
        let rate = 48_000.0;
        for sound in ALL {
            let samples = make(sound, rate);
            let seconds = samples.len() as f32 / rate;
            assert!(seconds > 0.004 && seconds < 0.7, "{sound:?} lasts {seconds} s");
            let peak = samples.iter().fold(0.0f32, |peak, sample| peak.max(sample.abs()));
            assert!(peak > 0.03 && peak <= 0.9, "{sound:?} peaks at {peak}");
            assert!(samples.iter().all(|sample| sample.is_finite()));
            // No click at the end: the last samples are near zero.
            let tail = samples[samples.len() - 8..].iter().fold(0.0f32, |peak, sample| peak.max(sample.abs()));
            assert!(tail < 0.05, "{sound:?} ends at {tail}");
        }
        // A dash is three dots long.
        let (dit, dah) = (make(Sound::Dit, rate).len(), make(Sound::Dah, rate).len());
        assert!((dah as f32 / dit as f32 - 3.0).abs() < 0.01);
    }

    #[test]
    fn what_is_asked_for_before_the_speakers_are_open_waits_for_them() {
        // The speakers are being opened: the sounds are made, the rate is not yet known.
        let mut shared = Shared {
            bank: ALL.iter().map(|_| vec![0.5f32; 10].into()).collect(),
            ..Shared::default()
        };
        let now = Instant::now();
        shared.asked.push((Sound::Dah, now + Duration::from_millis(20), 1.0));
        shared.speech = Some(Speech {
            samples: vec![0.25f32; 400].into(),
            rate: 1000.0,
            at: 0.0,
            paused: false,
        });
        let mut out = vec![0.7f32; 2 * 50];
        shared.mix(&mut out, 2);
        // Silence, and nothing lost: the sound still waits and the words have not begun.
        assert!(out.iter().all(|sample| *sample == 0.0));
        assert_eq!(shared.asked.len(), 1);
        assert_eq!(shared.speech.as_ref().map(|speech| speech.at), Some(0.0));
        // They are open: both are heard.
        shared.rate = 1000.0;
        shared.mix(&mut out, 2);
        assert!(shared.asked.is_empty());
        assert!((out[0] - 0.25).abs() < 1e-6, "the words begin at their beginning");
        assert!(out.iter().any(|sample| (*sample - 0.75).abs() < 1e-6), "the sound is laid over them");
    }

    #[test]
    fn the_notes_of_the_opening_climb_and_the_breath_is_not_heard() {
        assert!(SCALE.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(usize::from(NOTES), SCALE.len());
        for step in 0..NOTES {
            assert!(ALL.contains(&Sound::Note(step)), "note {step} is not made");
        }
        // The noise that keeps wireless earphones awake: never silence, never as loud as a
        // ten-thousandth of full loudness.
        let mut feed = Feed::default();
        let breaths: Vec<f32> = (0..2000).map(|_| feed.breath()).collect();
        assert!(breaths.iter().all(|sample| sample.abs() <= 6.0e-5));
        assert!(breaths.iter().filter(|sample| **sample != 0.0).count() > 1990);
    }

    #[test]
    fn sounds_are_mixed_in_time_and_then_forgotten() {
        let mut shared = Shared {
            rate: 1000.0,
            bank: ALL.iter().map(|_| vec![0.5f32; 10].into()).collect(),
            ..Shared::default()
        };
        let now = Instant::now();
        shared.asked.push((Sound::Tick, now, 1.0));
        shared.asked.push((Sound::Tick, now + Duration::from_millis(50), 0.5));
        // Asked for long ago: left out.
        shared.asked.push((Sound::Tick, now - Duration::from_secs(2), 1.0));
        let mut out = vec![0.0f32; 2 * 100];
        shared.mix(&mut out, 2);
        // The first ten frames carry the first sound on both channels.
        assert!(out[..20].iter().all(|sample| (*sample - 0.5).abs() < 1e-6));
        assert!(out[20..40].iter().all(|sample| *sample == 0.0));
        // The second starts about fifty frames in, at half the loudness.
        let second: Vec<usize> = (0..100).filter(|frame| (out[2 * frame] - 0.25).abs() < 1e-6).collect();
        assert_eq!(second.len(), 10);
        assert!(second[0] >= 45 && second[0] <= 52, "{}", second[0]);
        assert!(shared.voices.is_empty());
    }
}
