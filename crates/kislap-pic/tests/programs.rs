//! The programs for the PICs that come with Kislap (`assets/pic`, small ones written for it),
//! as mikroC PRO for PIC compiled them, run on the chips they are for; and the chips
//! programmed as in life, a bit at a time.

use kislap_pic::icsp::{Lines, Master, Slave, Task, Trouble, Voice};
use kislap_pic::{Drive, Image, Kind, Pic};

fn hex(name: &str) -> String {
    let path = format!("{}/../../assets/pic/{name}.hex", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// What port B drives, as a number: a pin that is not an output counts as nought.
fn port_b(chip: &Pic) -> u8 {
    (0..8).fold(0, |value, bit| value | u8::from(chip.drive(1, bit) == Drive::High) << bit)
}

/// Runs for a time at a crystal's speed, and returns the moments port B changed, with what
/// it then showed.
fn watch(chip: &mut Pic, megahertz: f64, seconds: f64) -> Vec<(f64, u8)> {
    let rate = megahertz * 1e6 / 4.0;
    let end = chip.cycles() + (seconds * rate) as u64;
    let mut seen = Vec::new();
    let mut last = port_b(chip);
    while chip.cycles() < end {
        chip.run(end - chip.cycles());
        assert_eq!(chip.fault(), None);
        let now = port_b(chip);
        if now != last {
            seen.push((chip.cycles() as f64 / rate, now));
            last = now;
        }
    }
    seen
}

#[test]
fn blink_switches_all_of_port_b_on_and_off_each_second() {
    let mut chip = Pic::new(Kind::P16F877A);
    assert_eq!(chip.load_hex(&hex("Blink")).unwrap(), 36);
    assert_eq!(chip.config(), 0x2F4A);
    // Its project was told of a crystal of 20 MHz: with that one, its second is a second.
    let seen = watch(&mut chip, 20.0, 3.3);
    let shown: Vec<u8> = seen.iter().map(|(_, value)| *value).collect();
    assert_eq!(shown, [0xFF, 0x00, 0xFF, 0x00], "{seen:?}");
    assert!((seen[1].0 - seen[0].0 - 1.0).abs() < 0.01, "{seen:?}");
    assert!((seen[2].0 - seen[1].0 - 1.0).abs() < 0.01, "{seen:?}");
}

#[test]
fn a_program_built_for_another_crystal_runs_fast_or_slow_by_as_much() {
    // Blink8 is Blink in a project that was told 8 MHz. With that crystal: once a second.
    let mut chip = Pic::new(Kind::P16F877A);
    chip.load_hex(&hex("Blink8")).unwrap();
    let seen = watch(&mut chip, 8.0, 2.3);
    assert!((seen[1].0 - seen[0].0 - 1.0).abs() < 0.01, "{seen:?}");
    // With a crystal of 20 MHz it knows no better: 8 / 20 of a second.
    let mut chip = Pic::new(Kind::P16F877A);
    chip.load_hex(&hex("Blink8")).unwrap();
    let seen = watch(&mut chip, 20.0, 1.3);
    assert!((seen[1].0 - seen[0].0 - 0.4).abs() < 0.005, "{seen:?}");
}

#[test]
fn the_counter_counts_and_the_button_stops_it() {
    // Button: a count on port B every half second, which a button on RA0 stops and
    // starts. The pin is held up, and the button pulls it down.
    let mut chip = Pic::new(Kind::P16F877A);
    chip.load_hex(&hex("Button")).unwrap();
    chip.set_level(0, 0, true);
    let seen = watch(&mut chip, 20.0, 2.3);
    let shown: Vec<u8> = seen.iter().map(|(_, value)| *value).collect();
    assert_eq!(shown, [1, 2, 3, 4], "{seen:?}");
    assert!((seen[1].0 - seen[0].0 - 0.5).abs() < 0.02, "{seen:?}");
    // The button is pressed and let go: the count stands still.
    chip.set_level(0, 0, false);
    watch(&mut chip, 20.0, 0.2);
    chip.set_level(0, 0, true);
    let seen = watch(&mut chip, 20.0, 1.6);
    assert!(seen.is_empty(), "{seen:?}");
    // Held down, it is still one press: nothing starts again until it is let go and
    // pressed once more.
    chip.set_level(0, 0, false);
    let seen = watch(&mut chip, 20.0, 1.2);
    assert!(seen.len() >= 2 && seen[1].1 == seen[0].1 + 1, "it carries on from where it was: {seen:?}");
    let before = seen.len();
    let seen = watch(&mut chip, 20.0, 1.1);
    assert!(seen.len() >= 2, "and goes on while the button is held: {before} then {seen:?}");
}

#[test]
fn the_count_shows_each_number_and_then_goes_dark() {
    // Count on the large chip and Count84A on the small one: each number for a quarter
    // of a second, then dark for a tenth.
    for (kind, name, config) in [(Kind::P16F877A, "Count", 0x2F4A), (Kind::P16F84A, "Count84A", 0x3FF2)] {
        let mut chip = Pic::new(kind);
        chip.load_hex(&hex(name)).unwrap();
        assert_eq!(chip.config(), config);
        let seen = watch(&mut chip, 20.0, 1.5);
        let shown: Vec<u8> = seen.iter().map(|(_, value)| *value).collect();
        assert_eq!(&shown[..5], [1, 0, 2, 0, 3], "{name}: {seen:?}");
        assert!((seen[1].0 - seen[0].0 - 0.25).abs() < 0.01, "{name}: {seen:?}");
        assert!((seen[2].0 - seen[0].0 - 0.35).abs() < 0.01, "{name}: {seen:?}");
    }
}

#[test]
fn a_program_for_the_large_chip_does_not_fit_the_small_one() {
    let mut big = Pic::new(Kind::P16F877A);
    big.load_hex(&hex("Count84A")).unwrap();
    let mut text = big.image();
    // A word far beyond the 1024 of the small chip.
    text = text.replace(":00000001FF", ":02100000FF3FB0\n:00000001FF");
    assert!(Pic::new(Kind::P16F84A).load_hex(&text).unwrap_err().contains("larger than the 1024 words"));
    // What a chip holds can be written out and loaded again, word for word.
    let mut again = Pic::new(Kind::P16F877A);
    again.load_hex(&big.image()).unwrap();
    assert_eq!(again.image(), big.image());
}

/// A programmer and a chip, with the three wires between them. The chip sees the wires as
/// the programmer left them a step before, as it does across a circuit that is worked out
/// in steps. Returns what the programmer printed.
fn program(chip: &mut Pic, mut master: Master, wired: bool) -> Master {
    let mut slave = Slave::new();
    let mut wires = Lines::IDLE;
    let mut answer: Option<bool> = None;
    let mut now = 0.0f64;
    let mut was_high = false;
    for _ in 0..40_000_000u64 {
        // What the programmer sees on the data wire: its own level, or the chip's.
        let seen = wires.data.or(answer).unwrap_or(false);
        let (lines, next) = master.step(now, seen);
        // The chip, with the wires as they were.
        if wired {
            if wires.high_voltage && !was_high {
                chip.hold(true);
                slave.begin();
            }
            if wires.high_voltage {
                answer = slave.clock(chip, wires.clock, wires.data.unwrap_or(false));
            } else {
                answer = None;
                if was_high {
                    chip.hold(false);
                }
            }
            was_high = wires.high_voltage;
        }
        wires = lines;
        if master.done.is_some() && !next.is_finite() {
            return master;
        }
        now = if next.is_finite() { next } else { now + 1e-4 };
    }
    panic!("the programmer never finished:\n{}", master.log);
}

#[test]
fn the_programmer_writes_a_program_and_reads_it_back() {
    for (kind, name, id) in [(Kind::P16F877A, "Blink", 0x0E20), (Kind::P16F84A, "Count84A", 0x0560)] {
        let mut chip = Pic::new(kind);
        assert!(chip.is_blank());
        let found = program(&mut chip, Master::new(kind, Task::Detect), true);
        assert_eq!(found.done, Some(true), "{}", found.log);
        assert_eq!(found.device_id, Some(id));
        assert!(found.log.contains(&format!("MCU detected: {}", kind.name())), "{}", found.log);

        let image = Image::parse(&hex(name), kind).unwrap();
        let written = program(&mut chip, Master::new(kind, Task::Write(image.clone())), true);
        assert_eq!(written.done, Some(true), "{}", written.log);
        assert!(written.log.contains("Verify: OK"), "{}", written.log);
        assert_eq!(Some(chip.config()), image.config);

        // What is in the chip now is the program: it can be read out again, the same.
        let read = program(&mut chip, Master::new(kind, Task::Read), true);
        assert_eq!(read.read.program, image.program, "{name}");
        assert_eq!(read.read.config, image.config);

        // And it runs.
        let seen = watch(&mut chip, 20.0, 0.5);
        assert!(!seen.is_empty(), "{name} does nothing");

        // Erased, it is blank again.
        let erased = program(&mut chip, Master::new(kind, Task::Erase), true);
        assert_eq!(erased.done, Some(true));
        assert!(chip.is_blank());
    }
}

#[test]
fn a_chip_that_is_not_wired_is_not_found_and_does_not_verify() {
    let mut chip = Pic::new(Kind::P16F877A);
    let found = program(&mut chip, Master::new(Kind::P16F877A, Task::Detect), false);
    assert_eq!(found.done, Some(false));
    assert!(found.log.contains("No MCU detected"), "{}", found.log);
    let image = Image::parse(&hex("Blink"), Kind::P16F877A).unwrap();
    let written = program(&mut chip, Master::new(Kind::P16F877A, Task::Write(image)), false);
    assert_eq!(written.done, Some(false));
    assert!(written.log.contains("Verify failed"), "{}", written.log);
    assert!(chip.is_blank());
}

#[test]
fn a_pickit_speaks_as_mplab_ipe_does_and_asks_first_what_the_chip_is() {
    let kind = Kind::P16F877A;
    let image = Image::parse(&hex("Blink"), kind).unwrap();
    let mut chip = Pic::new(kind);

    // A blank chip is blank, and after programming it is not.
    let blank = program(&mut chip, Master::with_voice(kind, Task::BlankCheck, Voice::Ipe), true);
    assert_eq!(blank.done, Some(true), "{}", blank.log);
    assert!(blank.log.contains("Blank check complete, device is blank."), "{}", blank.log);

    let written = program(&mut chip, Master::with_voice(kind, Task::Write(image.clone()), Voice::Ipe), true);
    assert_eq!(written.done, Some(true), "{}", written.log);
    for said in [
        "Target device PIC16F877A found.",
        "The following memory area(s) will be programmed:",
        "program memory: start address = 0x0, end address = 0x25",
        "configuration memory",
        "Programming/Verify complete",
    ] {
        assert!(written.log.contains(said), "{said} is not in:\n{}", written.log);
    }
    assert_eq!(Some(chip.config()), image.config);

    let filled = program(&mut chip, Master::with_voice(kind, Task::BlankCheck, Voice::Ipe), true);
    assert!(filled.log.contains("device is not blank"), "{}", filled.log);
    let verified = program(&mut chip, Master::with_voice(kind, Task::Verify(image.clone()), Voice::Ipe), true);
    assert_eq!(verified.done, Some(true), "{}", verified.log);
    assert!(verified.log.contains("Verification successful."), "{}", verified.log);

    // Told to expect the other chip, it stops before it writes anything.
    let other = Image::parse(&hex("Count84A"), Kind::P16F84A).unwrap();
    let refused = program(&mut chip, Master::with_voice(Kind::P16F84A, Task::Write(other), Voice::Ipe), true);
    assert_eq!(refused.done, Some(false));
    assert_eq!(refused.trouble, Some(Trouble::OtherChip(Kind::P16F877A)));
    assert!(refused.log.contains("Target Device ID (0xe20) does not match expected Device ID (0x560)."), "{}", refused.log);
    assert_eq!(Some(chip.config()), image.config, "the chip was written to all the same");

    // With no chip on its wires it says what MPLAB IPE says.
    let mut absent = Pic::new(kind);
    let lost = program(&mut absent, Master::with_voice(kind, Task::Write(image), Voice::Ipe), false);
    assert_eq!(lost.done, Some(false));
    assert_eq!(lost.trouble, Some(Trouble::NoAnswer));
    assert!(lost.log.contains("Target Device ID (0x0) is an Invalid Device ID."), "{}", lost.log);
}
