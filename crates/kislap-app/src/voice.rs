//! The voice of the lessons to watch.
//!
//! The words are spoken ahead of time by a speech program (`tools/make_voice.py`) and kept
//! with the application as small recordings, one for every step of every lesson. Nothing is
//! sent anywhere and no speech program has to be on the user's computer. A step that has no
//! recording is shown as words only.
//!
//! A recording is kept at four bits a sample (the IMA way of writing down, sample by sample,
//! how far the sound has moved since the last one): a quarter of its size as plain numbers,
//! and to the ear the same voice.

use std::sync::Arc;

include!("voice_clips.rs");

/// Something spoken, ready for the speakers.
#[derive(Clone)]
pub struct Clip {
    pub samples: Arc<[f32]>,
    /// Samples a second.
    pub rate: f32,
}

impl Clip {
    pub fn seconds(&self) -> f64 {
        self.samples.len() as f64 / f64::from(self.rate.max(1.0))
    }
}

/// How much each of the 89 step sizes is.
const STEPS: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73,
    80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494,
    544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499,
    2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442,
    11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];
/// How the step size moves after each code: small moves shrink it, large ones grow it.
const MOVES: [i32; 8] = [-1, -1, -1, -1, 2, 4, 6, 8];

/// The sound after one more four-bit code.
fn advance(code: u8, sample: &mut i32, index: &mut i32) {
    let step = STEPS[*index as usize];
    let mut change = step >> 3;
    if code & 4 != 0 {
        change += step;
    }
    if code & 2 != 0 {
        change += step >> 1;
    }
    if code & 1 != 0 {
        change += step >> 2;
    }
    if code & 8 != 0 {
        *sample -= change;
    } else {
        *sample += change;
    }
    *sample = (*sample).clamp(-32768, 32767);
    *index = (*index + MOVES[(code & 7) as usize]).clamp(0, 88);
}

/// Reads a recording: `KVA1`, its rate, its number of samples, where it starts, then the
/// codes, two to a byte with the first in the low half.
pub fn decode(bytes: &[u8]) -> Option<Clip> {
    if bytes.len() < 16 || &bytes[..4] != b"KVA1" {
        return None;
    }
    let rate = u32::from_le_bytes(bytes[4..8].try_into().ok()?);
    let count = u32::from_le_bytes(bytes[8..12].try_into().ok()?) as usize;
    let mut sample = i32::from(i16::from_le_bytes(bytes[12..14].try_into().ok()?));
    let mut index = i32::from(bytes[14]).clamp(0, 88);
    let codes = &bytes[16..];
    if rate == 0 || count > 2 * codes.len() + 1 {
        return None;
    }
    let mut samples = Vec::with_capacity(count);
    samples.push(sample as f32 / 32768.0);
    for number in 0..count.saturating_sub(1) {
        let byte = codes[number / 2];
        let code = if number % 2 == 0 { byte & 15 } else { byte >> 4 };
        advance(code, &mut sample, &mut index);
        samples.push(sample as f32 / 32768.0);
    }
    Some(Clip {
        samples: samples.into(),
        rate: rate as f32,
    })
}

/// What the recordings say, by lesson and step: read once.
fn words() -> &'static [(String, usize, String)] {
    static WORDS_READ: std::sync::OnceLock<Vec<(String, usize, String)>> = std::sync::OnceLock::new();
    WORDS_READ.get_or_init(|| {
        let entries: Vec<serde_json::Value> = serde_json::from_str(WORDS).unwrap_or_default();
        entries
            .iter()
            .filter_map(|entry| {
                Some((
                    entry["lesson"].as_str()?.to_owned(),
                    entry["step"].as_u64()? as usize,
                    entry["say"].as_str()?.to_owned(),
                ))
            })
            .collect()
    })
}

/// The bytes of the recording of a step, if there is one and it says `say`. A recording made
/// for other words is not played: the step is then shown as words only, until the voice is
/// made again.
fn recording(lesson: &str, step: usize, say: &str) -> Option<&'static [u8]> {
    let current = words()
        .iter()
        .any(|(name, number, said)| name == lesson && *number == step && said == say);
    if !current {
        return None;
    }
    CLIPS
        .iter()
        .find(|(name, number, _)| *name == lesson && *number == step)
        .map(|(_, _, bytes)| *bytes)
}

/// The recording of a step of a lesson, ready to play.
pub fn clip(lesson: &str, step: usize, say: &str) -> Option<Clip> {
    recording(lesson, step, say).and_then(decode)
}

/// The recording of a step as plain sound, from the folder `tools/make_voice.py` leaves them
/// in: for a film, which has room for the voice at its best.
pub fn plain(folder: &std::path::Path, lesson: &str, step: usize) -> Option<Clip> {
    let bytes = std::fs::read(folder.join(format!("{lesson}-{step:02}.wav"))).ok()?;
    if bytes.len() < 44 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let rate = u32::from_le_bytes(bytes[24..28].try_into().ok()?);
    // The samples follow the word "data" and their length.
    let at = bytes.windows(4).position(|window| window == b"data")? + 8;
    let samples: Vec<f32> = bytes[at..]
        .chunks_exact(2)
        .map(|pair| f32::from(i16::from_le_bytes([pair[0], pair[1]])) / 32768.0)
        .collect();
    (rate > 0 && !samples.is_empty()).then(|| Clip {
        samples: samples.into(),
        rate: rate as f32,
    })
}

/// How long the recording of a step is, without unpacking it.
pub fn seconds(lesson: &str, step: usize, say: &str) -> Option<f64> {
    let bytes = recording(lesson, step, say)?;
    let rate = u32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?);
    let count = u32::from_le_bytes(bytes.get(8..12)?.try_into().ok()?);
    (rate > 0).then(|| f64::from(count) / f64::from(rate))
}

/// Whether there is a voice at all.
pub fn any() -> bool {
    !CLIPS.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes samples down the way `tools/make_voice.py` does.
    fn encode(samples: &[i16], rate: u32) -> Vec<u8> {
        let mut bytes = b"KVA1".to_vec();
        bytes.extend(rate.to_le_bytes());
        bytes.extend((samples.len() as u32).to_le_bytes());
        bytes.extend(samples[0].to_le_bytes());
        bytes.extend([0u8, 0u8]);
        let mut sample = i32::from(samples[0]);
        let mut index = 0i32;
        let mut codes = Vec::new();
        for &target in &samples[1..] {
            let step = STEPS[index as usize];
            let mut difference = i32::from(target) - sample;
            let mut code = 0u8;
            if difference < 0 {
                code = 8;
                difference = -difference;
            }
            let mut size = step;
            for bit in [4u8, 2, 1] {
                if difference >= size {
                    code |= bit;
                    difference -= size;
                }
                size >>= 1;
            }
            advance(code, &mut sample, &mut index);
            codes.push(code);
        }
        for pair in codes.chunks(2) {
            bytes.push(pair[0] | (pair.get(1).copied().unwrap_or(0) << 4));
        }
        bytes
    }

    #[test]
    fn a_recording_comes_back_as_it_went_in() {
        // A second of something like a voice: two tones that swell and fade.
        let rate = 22_050u32;
        let wave: Vec<i16> = (0..rate)
            .map(|number| {
                let time = number as f32 / rate as f32;
                let swell = (std::f32::consts::PI * time).sin();
                let tone = 0.6 * (std::f32::consts::TAU * 180.0 * time).sin()
                    + 0.3 * (std::f32::consts::TAU * 1400.0 * time).sin();
                (9000.0 * swell * tone) as i16
            })
            .collect();
        let bytes = encode(&wave, rate);
        // A quarter of the size of plain sixteen-bit samples, and a small heading.
        assert!(bytes.len() <= wave.len() / 2 + 17);
        let clip = decode(&bytes).unwrap();
        assert_eq!(clip.samples.len(), wave.len());
        assert_eq!(clip.rate, rate as f32);
        assert!((clip.seconds() - 1.0).abs() < 1e-9);
        // What comes back is the wave, with little noise beside it.
        let (mut signal, mut noise) = (0.0f64, 0.0f64);
        for (heard, meant) in clip.samples.iter().zip(&wave) {
            let meant = f64::from(*meant) / 32768.0;
            signal += meant * meant;
            noise += (f64::from(*heard) - meant).powi(2);
        }
        let ratio = 10.0 * (signal / noise).log10();
        assert!(ratio > 25.0, "only {ratio:.1} dB above the noise");
        // What is not a recording is not played.
        assert!(decode(b"RIFF").is_none());
        assert!(decode(&bytes[..15]).is_none());
        let mut short = bytes.clone();
        short.truncate(40);
        assert!(decode(&short).is_none());
    }

    #[test]
    fn every_recording_kept_with_the_application_can_be_played() {
        for (lesson, step, bytes) in CLIPS {
            let clip = decode(bytes).unwrap_or_else(|| panic!("{lesson} {step} cannot be read"));
            assert!(clip.seconds() > 0.8 && clip.seconds() < 30.0, "{lesson} {step}");
            // It says something, and is not so loud that it would distort.
            let loudest = clip.samples.iter().fold(0.0f32, |most, sample| most.max(sample.abs()));
            assert!(loudest > 0.1 && loudest <= 1.0, "{lesson} {step}: {loudest}");
            // And it belongs to a step that exists.
            let tour = crate::tour::TOURS
                .iter()
                .find(|tour| tour.id == *lesson)
                .unwrap_or_else(|| panic!("no lesson called {lesson}"));
            assert!(*step < tour.steps.len(), "{lesson} has no step {step}");
        }
    }

    #[test]
    fn every_step_of_every_lesson_is_spoken_in_its_own_words() {
        // After the words of a lesson are changed, `python tools/make_voice.py` speaks them
        // again. Until then the step is shown without a voice, and this says which.
        for tour in crate::tour::TOURS {
            for (number, step) in tour.steps.iter().enumerate() {
                let length = seconds(tour.id, number, step.say).unwrap_or_else(|| {
                    panic!("{} step {} has no recording of its words", tour.id, number + 1)
                });
                // A voice takes about a fifteenth of a second for a letter. A figure is said
                // as a word, and counts as five.
                let figures = step.say.chars().filter(char::is_ascii_digit).count() as f64;
                let letters = step.say.chars().count() as f64 + 4.0 * figures;
                assert!(
                    length > 0.035 * letters && length < 0.12 * letters,
                    "{} step {}: {length:.1} s for {letters} letters",
                    tour.id,
                    number + 1
                );
                assert!(clip(tour.id, number, step.say).is_some());
            }
        }
        // Other words than the ones recorded are not spoken with that recording.
        assert!(clip("first", 0, "Something else.").is_none());
        assert!(seconds("first", 99, "").is_none());
        assert!(any());
    }
}
