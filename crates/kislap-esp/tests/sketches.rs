//! The sketches that come with Kislap, and one of the tests' own, run on the chip as they
//! were compiled.

mod common;

use common::{Bench, Tied};
use kislap_esp::parts::Motion;
use kislap_esp::{BusError, Chip, Drive, I2cRequest, Image, Machine, State, World, TICKS_PER_SECOND};

const THREE: &[u8] = include_bytes!("sketches/motion-three/motion-three.esp32s3.elf");
const BLINK_S3: &[u8] = include_bytes!("../../../assets/esp/sketches/esp-blink/esp-blink.esp32s3.elf");
const BLINK_C3: &[u8] = include_bytes!("../../../assets/esp/sketches/esp-blink/esp-blink.esp32c3.elf");
const BLINK_32: &[u8] = include_bytes!("../../../assets/esp/sketches/esp-blink/esp-blink.esp32.elf");

/// Three motion sensors on the two buses of the chip, wired as the sketch `motion-three`
/// says: A and C on one bus, C at the other address by the pin that is held high, B on a
/// bus to itself, and the interrupt lines of B and C on pins of their own.
fn three_sensors() -> Bench {
    let mut bench = Bench::new(Chip::Esp32S3, THREE);
    bench.sensor(7, 6, None, Tied::Low, 11);
    bench.sensor(11, 10, Some(8), Tied::Pin(9), 22);
    bench.sensor(7, 6, Some(4), Tied::Pin(5), 33);
    bench
}

/// The number that follows a word in a line.
fn after(line: &str, word: &str) -> f64 {
    let rest = &line[line.find(word).unwrap_or_else(|| panic!("no {word} in {line}")) + word.len()..];
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+')).unwrap_or(rest.len());
    rest[..end].parse().unwrap_or_else(|_| panic!("no number after {word} in {line}"))
}

#[test]
fn three_sensors_on_two_buses_are_found_and_their_rates_measured() {
    let mut bench = three_sensors();
    bench.run(5.2);
    let said = bench.take();
    assert!(said.contains("sensor A on bus 0 at 0x68: answers, says 0x68"), "{said}");
    assert!(said.contains("sensor B on bus 1 at 0x68: answers, says 0x68"), "{said}");
    assert!(said.contains("sensor C on bus 0 at 0x69: answers, says 0x68"), "{said}");
    // The last table: every sensor flat, Z up, 200 samples a second by its own clock,
    // which is within a hundredth of the chip's.
    let table: Vec<&str> = said.rsplit("---").next().unwrap().lines().filter(|line| line.contains("rate by buffer")).collect();
    assert_eq!(table.len(), 3, "{said}");
    for line in &table {
        assert!(line.contains("up +Z"), "{line}");
        let by_buffer = after(line, "rate by buffer ");
        assert!((197.0..=203.0).contains(&by_buffer), "{line}");
    }
    assert!(!table[0].contains("by pin"), "sensor A has no interrupt line: {}", table[0]);
    // What is counted on the pin is what gathered in the buffer.
    for line in &table[1..] {
        let by_buffer = after(line, "rate by buffer ");
        let by_pin = after(line, "by pin ");
        assert!((by_buffer - by_pin).abs() < 2.5, "{line}");
    }
    // Each sensor has a clock of its own: no two count exactly alike.
    let rates: Vec<f64> = table.iter().map(|line| after(line, "rate by buffer ")).collect();
    assert!((rates[0] - rates[1]).abs() > 0.05 || (rates[1] - rates[2]).abs() > 0.05, "{rates:?}");
    assert_eq!(bench.machine.crashes, 0);
}

#[test]
fn a_sensor_that_is_turned_says_so_and_all_three_stream_when_asked() {
    let mut bench = three_sensors();
    bench.run(2.0);
    // The third sensor stood on its tail: its Y is up.
    bench.motion(2, Motion { roll: 90.0, ..Motion::default() });
    bench.run(2.2);
    let said = bench.take();
    let line = said.lines().rev().find(|line| line.starts_with("C  ")).unwrap_or_else(|| panic!("{said}"));
    assert!(line.contains("up +Y"), "{line}");
    // The stream: a hundred lines a second, each with nine values in thousandths of a g.
    bench.keys("s");
    bench.run(1.0);
    bench.keys("q");
    bench.run(0.3);
    let said = bench.take();
    assert!(said.contains("#STREAM rate=100 unit=mg"), "{said}");
    let lines: Vec<&str> = said.lines().filter(|line| line.starts_with("D,")).collect();
    assert!((98..=101).contains(&lines.len()), "{} lines", lines.len());
    let fields: Vec<&str> = lines[50].split(',').collect();
    assert_eq!(fields.len(), 12, "{}", lines[50]);
    let z_of_a: f64 = fields[5].parse().unwrap();
    assert!((900.0..=1100.0).contains(&z_of_a), "sensor A lies flat: {}", lines[50]);
    let y_of_c: f64 = fields[10].parse().unwrap();
    assert!((900.0..=1100.0).contains(&y_of_c), "sensor C stands on its tail: {}", lines[50]);
    // The samples are 10 000 µs apart by the chip's clock.
    let stamp = |line: &str| line.split(',').nth(2).unwrap().parse::<i64>().unwrap();
    let apart = stamp(lines[60]) - stamp(lines[50]);
    assert!((99_900..=100_100).contains(&apart), "{apart}");
    let end = said.lines().find(|line| line.starts_with("#STREAM END")).unwrap_or_else(|| panic!("{said}"));
    assert!(end.contains("late=0 errors=0"), "{end}");
    // After the stream the counting goes on as before.
    bench.run(2.2);
    let said = bench.take();
    let line = said.lines().rev().find(|line| line.starts_with("B  ")).unwrap_or_else(|| panic!("{said}"));
    assert!((197.0..=203.0).contains(&after(line, "rate by buffer ")), "{line}");
}

#[test]
fn a_sensor_that_is_not_there_is_said_to_be_missing() {
    let mut bench = Bench::new(Chip::Esp32S3, THREE);
    bench.sensor(7, 6, None, Tied::Low, 11);
    bench.run(3.5);
    let said = bench.take();
    assert!(said.contains("sensor A on bus 0 at 0x68: answers"), "{said}");
    assert!(said.contains("sensor B on bus 1 at 0x68: NO ANSWER"), "{said}");
    assert!(said.contains("sensor C on bus 0 at 0x69: NO ANSWER"), "{said}");
    let table: Vec<&str> = said.rsplit("---").next().unwrap().lines().filter(|line| line.contains("rate by buffer")).collect();
    assert_eq!(table.len(), 1, "{said}");
}

#[test]
fn blink_blinks_the_light_of_each_board() {
    // The ESP32 DevKit and the ESP32-C3 have a plain light on a pin.
    for (chip, elf, pin) in [(Chip::Esp32, BLINK_32, 2u8), (Chip::Esp32C3, BLINK_C3, 8)] {
        let mut bench = Bench::new(chip, elf);
        bench.run(0.25);
        assert_eq!(bench.machine.drive(pin), Drive::High, "{chip:?}");
        bench.run(0.5);
        assert_eq!(bench.machine.drive(pin), Drive::Low, "{chip:?}");
        bench.run(0.5);
        assert_eq!(bench.machine.drive(pin), Drive::High, "{chip:?}");
        let said = bench.take();
        assert!(said.contains(&format!("Blink on an {}", chip.model())), "{said}");
        assert!(said.contains("on  0\r\noff 0\r\non  1") || said.contains("on  0\noff 0\non  1"), "{said}");
        assert_eq!(bench.machine.state, State::Running);
    }
    // The ESP32-S3 has one that takes a colour, on GPIO 48: on is white.
    let mut bench = Bench::new(Chip::Esp32S3, BLINK_S3);
    bench.run(0.25);
    assert_eq!(bench.machine.pixel, Some((48, [64, 64, 64])));
    bench.run(0.5);
    assert_eq!(bench.machine.pixel, Some((48, [0, 0, 0])));
}

/// What is on a wire of the chip and is told of it as it moves: it counts what it is told.
#[derive(Default)]
struct Told {
    wrote: Vec<(u8, Option<bool>)>,
}

impl World for Told {
    fn i2c(&mut self, _request: &I2cRequest) -> Result<Vec<u8>, BusError> {
        Err(BusError::NoAnswer)
    }

    fn pin_wrote(&mut self, gpio: u8, level: Option<bool>, _micros: u64) {
        self.wrote.push((gpio, level));
    }
}

/// A pin with nothing on it but a wire of something that is told of it as it moves: the
/// sketch that blinks writes its light on GPIO 8 twice a second. Each write stops the chip
/// for the circuit to look. Named as such a pin, it stops nothing, and what hangs on it
/// is told as before.
#[test]
fn a_pin_that_only_a_peer_hangs_on_is_told_of_and_stops_nothing() {
    let run = |quiet: u64| {
        let mut machine = Machine::new(Chip::Esp32C3, std::sync::Arc::new(Image::parse(BLINK_C3).expect("a program")));
        machine.quiet = quiet;
        let mut world = Told::default();
        let end = 3 * TICKS_PER_SECOND;
        let mut stops = 0usize;
        while machine.ticks() < end {
            stops += usize::from(machine.run(end, &mut world));
        }
        let writes = world.wrote.iter().filter(|(gpio, level)| *gpio == 8 && level.is_some()).count();
        (stops, writes, machine.drive(8))
    };
    let (loud, told, ends_loud) = run(0);
    let (hushed, told_too, ends_hushed) = run(1 << 8);
    // Its light is made an output once, and written six times in three seconds.
    assert!((6..=8).contains(&told), "the light was written {told} times");
    assert_eq!((told, ends_loud), (told_too, ends_hushed));
    assert!(loud >= told, "{loud} stops for {told} writes");
    // What is left are the stops for making the pin an output.
    assert!(hushed <= loud - (told - 1) && hushed <= 2, "{hushed} stops with the pin named, {loud} without");
}
