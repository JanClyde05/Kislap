//! An ATtiny85 running what the Arduino IDE compiles for it, and being programmed as in life:
//! by an Arduino that runs the real ArduinoISP sketch, told what to do in the words `avrdude`
//! uses, over three wires and a reset line.

use kislap_avr::stk500::{self, Host, Job, TINY85};
use kislap_avr::{Avr, Drive, Isp, Tiny85};

fn hex(name: &str) -> String {
    let path = format!("{}/../../assets/firmware/{name}/{name}.hex", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The moments at which a pin begins to do something else, with what it then does.
fn watch(chip: &mut Tiny85, pin: u8, seconds: f64) -> Vec<(f64, Drive)> {
    let end = chip.cycles() + (seconds * chip.hertz() as f64) as u64;
    let mut seen = Vec::new();
    let mut last = chip.drive(pin);
    while chip.cycles() < end {
        chip.run(end - chip.cycles());
        assert_eq!(chip.fault(), None);
        let now = chip.drive(pin);
        if now != last {
            seen.push((chip.seconds(), now));
            last = now;
        }
    }
    seen
}

#[test]
fn a_new_chip_is_slow_until_its_fuses_are_set() {
    // Compiled for 8 MHz. A chip straight from the shop runs at 1 MHz: every second of the
    // sketch takes eight.
    let mut chip = Tiny85::new();
    chip.load_hex(&hex("tiny-blink")).unwrap();
    assert_eq!(chip.hertz(), 1_000_000);
    let seen = watch(&mut chip, 3, 17.0);
    let highs: Vec<f64> = seen.iter().filter(|(_, drive)| *drive == Drive::High).map(|(at, _)| *at).collect();
    assert_eq!(highs.len(), 2, "{seen:?}");
    assert!((highs[1] - highs[0] - 16.0).abs() < 0.2, "{highs:?}");

    // With the fuse for 8 MHz, as "Burn Bootloader" sets it, a second is a second.
    let mut chip = Tiny85::new();
    chip.fuses[0] = 0xE2;
    chip.load_hex(&hex("tiny-blink")).unwrap();
    assert_eq!(chip.hertz(), 8_000_000);
    let seen = watch(&mut chip, 3, 4.5);
    let highs: Vec<f64> = seen.iter().filter(|(_, drive)| *drive == Drive::High).map(|(at, _)| *at).collect();
    assert!(highs.len() >= 2 && (highs[1] - highs[0] - 2.0).abs() < 0.02, "{highs:?}");
}

#[test]
fn a_light_breathes_on_the_second_timer() {
    let mut chip = Tiny85::new();
    chip.fuses[0] = 0xE2;
    chip.load_hex(&hex("tiny-breathe")).unwrap();
    // Some way into the fade the pin is switched by the timer: it is high for a share of
    // each short time, and that share grows.
    let share_at = |chip: &mut Tiny85, from: f64| {
        let end = (from * 8e6) as u64;
        while chip.cycles() < end {
            chip.run(end - chip.cycles());
        }
        let (mut high, mut last, mut level) = (0u64, chip.cycles(), chip.drive(4) == Drive::High);
        let end = chip.cycles() + 160_000;
        while chip.cycles() < end {
            chip.run(end - chip.cycles());
            if level {
                high += chip.cycles() - last;
            }
            last = chip.cycles();
            level = chip.drive(4) == Drive::High;
        }
        high as f64 / 160_000.0
    };
    let early = share_at(&mut chip, 0.25);
    let later = share_at(&mut chip, 0.75);
    assert!(early > 0.1 && early < 0.4, "early {early}");
    assert!(later > early + 0.3, "early {early}, later {later}");
}

/// The four wires between the programmer and the chip.
#[derive(Clone, Copy)]
struct Wires {
    reset: bool,
    clock: bool,
    data_out: bool,
    data_in: bool,
}

/// An Arduino running ArduinoISP, an ATtiny85 on its pins 10 to 13, and `avrdude` on its
/// serial port. Runs the conversation to its end and returns what `avrdude` printed.
///
/// The two are joined as they are in the application, through a circuit that is worked out
/// in steps. Each sees the wires as the last step of the circuit left them. The board runs
/// to its next change; the chip answers at once to what it sees; the circuit is stepped;
/// and only then is the board's change put on the wires.
fn program(board: &mut Avr, chip: &mut Tiny85, host: Host, wired: bool) -> (String, bool) {
    program_in_slices(board, chip, host, wired, 0)
}

/// The same, with the circuit stepped at odd moments as well, as when something else in it
/// is changing too: `seed` picks the moments, and nought leaves them out.
fn program_in_slices(board: &mut Avr, chip: &mut Tiny85, mut host: Host, wired: bool, seed: u32) -> (String, bool) {
    let mut dice = seed;
    let mut isp = Isp::new();
    let idle = Wires {
        reset: true,
        clock: false,
        data_out: false,
        data_in: false,
    };
    // What each end puts on the wires, and what the circuit has made of it.
    let (mut put, mut seen) = (idle, idle);
    let mut to_board: std::collections::VecDeque<u8> = std::collections::VecDeque::new();
    let mut next_byte = 0.0f64;
    while host.done.is_none() {
        assert!(board.seconds() < 60.0, "it never ended:\n{}", host.log);
        board.set_level(12, seen.data_in);
        // The serial port, at 19 200 bits a second: ten bits to a byte.
        let now = board.seconds();
        let said = board.take_serial();
        to_board.extend(host.poll(now, &said));
        if now >= next_byte {
            if let Some(byte) = to_board.pop_front() {
                board.receive(byte);
                next_byte = now + 10.0 / 19_200.0;
            }
        }
        let most = if seed == 0 {
            8_000
        } else {
            dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            1 + u64::from(dice >> 24)
        };
        board.run(most);
        assert_eq!(board.fault(), None);
        if wired {
            if !seen.reset {
                if !chip.is_held() {
                    chip.hold(true);
                    isp.begin();
                }
                put.data_in = isp.clock(chip, seen.clock, seen.data_out);
            } else {
                chip.hold(false);
                put.data_in = false;
            }
        }
        // The circuit is stepped to where the board has got to, and then the board's own
        // change is put on the wires.
        seen = put;
        put.clock = board.drive(13) == Drive::High;
        put.data_out = board.drive(11) == Drive::High;
        put.reset = board.drive(10) != Drive::Low;
    }
    (host.log.clone(), host.done == Some(true))
}

#[test]
fn an_arduino_as_isp_programs_the_chip_over_its_wires() {
    let mut board = Avr::new();
    board.load_hex(&hex("isp")).unwrap();
    let mut chip = Tiny85::new();
    assert!(chip.is_blank());

    // First the fuses, as "Burn Bootloader" does it.
    let (log, well) = program(&mut board, &mut chip, Host::new(TINY85, Job::Fuses([0xE2, 0xDF, 0xFF])), true);
    assert!(well, "{log}");
    assert!(log.contains("Device signature = 0x1e930b (probably t85)"), "{log}");
    assert_eq!(chip.fuses, [0xE2, 0xDF, 0xFF]);

    // Then the sketch.
    let image = stk500::image_of(&hex("tiny-blink")).unwrap();
    let (log, well) = program(&mut board, &mut chip, Host::new(TINY85, Job::Program(image.clone())), true);
    assert!(well, "{log}");
    assert!(log.contains(&format!("{} bytes of flash verified", image.len())), "{log}");
    assert!(log.trim_end().ends_with("avrdude done.  Thank you."), "{log}");
    for (index, pair) in image.chunks(2).enumerate() {
        let word = u16::from(pair[0]) | u16::from(*pair.get(1).unwrap_or(&0xFF)) << 8;
        assert_eq!(chip.flash_word(index), word, "word {index}");
    }

    // Let go of its reset, it runs what it was given, at the speed its fuses now say.
    chip.hold(false);
    let seen = watch(&mut chip, 3, 2.6);
    let kinds: Vec<Drive> = seen.iter().map(|(_, drive)| *drive).collect();
    assert_eq!(kinds, [Drive::Low, Drive::High, Drive::Low, Drive::High], "{seen:?}");
    assert!((seen[2].0 - seen[1].0 - 1.0).abs() < 0.01, "{seen:?}");
}

#[test]
fn a_chip_that_is_not_wired_does_not_answer() {
    let mut board = Avr::new();
    board.load_hex(&hex("isp")).unwrap();
    let mut chip = Tiny85::new();
    let image = stk500::image_of(&hex("tiny-blink")).unwrap();
    let (log, well) = program(&mut board, &mut chip, Host::new(TINY85, Job::Program(image)), false);
    assert!(!well);
    assert!(log.contains("Device signature = 0x000000") && log.contains("Yikes!"), "{log}");
    assert!(chip.is_blank());
}

#[test]
fn a_board_with_another_sketch_is_no_programmer() {
    let mut board = Avr::new();
    board.load_hex(&hex("blink")).unwrap();
    let mut chip = Tiny85::new();
    let (log, well) = program(&mut board, &mut chip, Host::new(TINY85, Job::Fuses([0xE2, 0xDF, 0xFF])), true);
    assert!(!well);
    assert!(log.contains("not in sync"), "{log}");
}

#[test]
fn it_still_works_when_the_circuit_is_stepped_at_odd_moments() {
    for seed in [1u32, 7, 12345] {
        let mut board = Avr::new();
        board.load_hex(&hex("isp")).unwrap();
        let mut chip = Tiny85::new();
        let image = stk500::image_of(&hex("tiny-button")).unwrap();
        let (log, well) = program_in_slices(&mut board, &mut chip, Host::new(TINY85, Job::Program(image.clone())), true, seed);
        assert!(well, "seed {seed}:\n{log}");
    }
}
