//! Ears for whoever cannot hear: records what this computer is playing through its
//! speakers, for a number of seconds, into a sound file, and says how loud it was.
//!
//! ```text
//! cargo run --release -p kislap-app --example listen -- FILE.wav SECONDS
//! ```
//!
//! It listens to the default output itself (what Windows calls loopback), not to a
//! microphone, so it hears exactly what the application sent there and nothing of the room.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};

fn main() -> Result<(), String> {
    let mut words = std::env::args().skip(1);
    let file = words.next().ok_or("give a file to write to")?;
    let seconds: f32 = words.next().and_then(|text| text.parse().ok()).unwrap_or(5.0);

    let device = cpal::default_host()
        .default_output_device()
        .ok_or("this computer has nothing to play sound on")?;
    let supported = device.default_output_config().map_err(|error| error.to_string())?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let channels = config.channels as usize;
    let rate = config.sample_rate.0;
    println!(
        "listening to: {} ({} Hz, {} channels, {:?})",
        device.name().unwrap_or_default(),
        rate,
        channels,
        format
    );

    let heard: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));
    let failed = |error: cpal::StreamError| eprintln!("listening failed: {error}");
    // Asking an output for input is how its own sound is listened to.
    let stream = match format {
        cpal::SampleFormat::F32 => {
            let heard = heard.clone();
            device.build_input_stream(
                &config,
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    if let Ok(mut heard) = heard.lock() {
                        heard.extend(data.chunks(channels.max(1)).map(|frame| frame.iter().sum::<f32>() / channels as f32));
                    }
                },
                failed,
                None,
            )
        }
        cpal::SampleFormat::I16 => {
            let heard = heard.clone();
            device.build_input_stream(
                &config,
                move |data: &[i16], _: &cpal::InputCallbackInfo| {
                    if let Ok(mut heard) = heard.lock() {
                        heard.extend(data.chunks(channels.max(1)).map(|frame| {
                            frame.iter().map(|sample| f32::from(*sample) / 32768.0).sum::<f32>() / channels as f32
                        }));
                    }
                },
                failed,
                None,
            )
        }
        other => return Err(format!("the sound card gives samples as {other:?}")),
    }
    .map_err(|error| error.to_string())?;
    stream.play().map_err(|error| error.to_string())?;
    std::thread::sleep(std::time::Duration::from_secs_f32(seconds));
    drop(stream);

    let heard = heard.lock().map_err(|_| "what was heard was lost")?;
    // Sixteen-bit, one channel.
    let mut bytes = Vec::with_capacity(44 + 2 * heard.len());
    let data = (2 * heard.len()) as u32;
    bytes.extend(b"RIFF");
    bytes.extend((36 + data).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(rate.to_le_bytes());
    bytes.extend((2 * rate).to_le_bytes());
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(data.to_le_bytes());
    for sample in heard.iter() {
        bytes.extend(((sample.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    std::fs::write(&file, bytes).map_err(|error| error.to_string())?;

    let loudest = heard.iter().fold(0.0f32, |most, sample| most.max(sample.abs()));
    let power = heard.iter().map(|sample| sample * sample).sum::<f32>() / heard.len().max(1) as f32;
    println!(
        "heard {:.1} s: loudest {:.4}, on average {:.5}",
        heard.len() as f32 / rate as f32,
        loudest,
        power.sqrt()
    );
    Ok(())
}
