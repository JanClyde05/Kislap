//! Runs a compiled sketch with nothing on its pins, and prints what it says:
//! `cargo run --release -p kislap-esp --example run -- sketch.elf [seconds] [keys]`.

use kislap_esp::{Chip, Image, Machine, Nothing, TICKS_PER_SECOND};
use std::sync::Arc;
use std::time::Instant;

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let path = arguments.get(1).expect("the path of a compiled sketch");
    let seconds: f64 = arguments.get(2).and_then(|text| text.parse().ok()).unwrap_or(2.0);
    let bytes = std::fs::read(path).expect("the file");
    let image = Image::parse(&bytes).expect("a program");
    let mut machine = Machine::new(Chip::Esp32S3, Arc::new(image));
    if let Some(keys) = arguments.get(3) {
        machine.send(0, keys.replace("\\n", "\n").as_bytes());
    }
    let began = Instant::now();
    let until = (seconds * TICKS_PER_SECOND as f64) as u64;
    let mut world = Nothing;
    let mut changes = 0u64;
    while machine.ticks() < until {
        if machine.run(until, &mut world) {
            changes += 1;
        }
        let said = machine.take_serial(0);
        if !said.is_empty() {
            print!("{}", String::from_utf8_lossy(&said));
        }
    }
    let wall = began.elapsed().as_secs_f64();
    eprintln!(
        "\n[{seconds} s of the chip in {wall:.3} s: {:.0} million instructions a second, {changes} pin changes, {} crashes]",
        machine.cpu.count as f64 / wall / 1e6,
        machine.crashes
    );
}
