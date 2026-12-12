//! Real firmware, compiled by the Arduino IDE's own compiler from the sketches in
//! `assets/firmware`, run on the chip and judged by what its pins do.

use kislap_avr::{Avr, Drive, Ssd1306, CLOCK};

fn flashed(name: &str) -> Avr {
    let path = format!("{}/../../assets/firmware/{name}/{name}.hex", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let mut chip = Avr::new();
    chip.load_hex(&text).unwrap();
    chip
}

/// Runs for a time, whatever the pins do meanwhile.
fn run(chip: &mut Avr, seconds: f64) {
    let end = chip.cycles() + (seconds * CLOCK as f64) as u64;
    while chip.cycles() < end {
        chip.run(end - chip.cycles());
        assert_eq!(chip.fault(), None);
    }
}

/// The moments at which a pin begins to do something else, with what it then does.
fn watch(chip: &mut Avr, pin: u8, seconds: f64) -> Vec<(f64, Drive)> {
    let end = chip.cycles() + (seconds * CLOCK as f64) as u64;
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
fn blink_blinks_once_a_second() {
    let mut chip = flashed("blink");
    assert_eq!(chip.drive(13), Drive::Float, "every pin listens until the program says otherwise");
    let seen = watch(&mut chip, 13, 3.2);
    let kinds: Vec<Drive> = seen.iter().map(|(_, drive)| *drive).collect();
    // An output, low for an instant, then high; low after a second; high after two; low after three.
    assert_eq!(kinds, [Drive::Low, Drive::High, Drive::Low, Drive::High, Drive::Low], "{seen:?}");
    assert!(seen[1].0 < 0.01, "{seen:?}");
    for (index, expected) in [(2, 1.0), (3, 2.0), (4, 3.0)] {
        let late = seen[index].0 - seen[1].0 - expected;
        assert!(late.abs() < 0.003, "the change at {expected} s came {late} s off: {seen:?}");
    }
}

#[test]
fn a_button_on_a_pulled_up_pin_switches_the_light_over() {
    let mut chip = flashed("button");
    chip.set_level(2, true);
    run(&mut chip, 0.1);
    assert_eq!(chip.drive(2), Drive::PullUp);
    assert_eq!(chip.drive(13), Drive::Low);
    for expected in [Drive::High, Drive::Low, Drive::High] {
        chip.set_level(2, false);
        run(&mut chip, 0.05);
        assert_eq!(chip.drive(13), expected);
        chip.set_level(2, true);
        run(&mut chip, 0.05);
        assert_eq!(chip.drive(13), expected, "letting go changes nothing");
    }
}

#[test]
fn a_voltage_is_read_written_out_and_made_into_a_pulse_width() {
    let mut chip = flashed("fade");
    chip.set_volts(0, 2.5, 5.0);
    run(&mut chip, 0.35);
    let text = String::from_utf8(chip.take_serial()).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.len() >= 3, "{text:?}");
    assert!(lines.iter().all(|line| *line == "512" || *line == "511"), "{text:?}");

    // Pin 9 now carries pulses: about 490 a second, high half of the time.
    let start = chip.cycles();
    let seen = watch(&mut chip, 9, 0.0999);
    let rises = seen.iter().filter(|(_, drive)| *drive == Drive::High).count();
    assert!((47..=51).contains(&rises), "{rises} pulses in a tenth of a second");
    let mut high = 0.0;
    let mut since = start as f64 / CLOCK as f64;
    let mut level = Drive::Low;
    for (time, drive) in &seen {
        if level == Drive::High {
            high += time - since;
        }
        since = *time;
        level = *drive;
    }
    let share = high / 0.0999;
    assert!((share - 0.5).abs() < 0.03, "high {share} of the time");

    // A quarter of the supply: a quarter of the number, and a narrower pulse.
    chip.set_volts(0, 1.25, 5.0);
    run(&mut chip, 0.25);
    let text = String::from_utf8(chip.take_serial()).unwrap();
    assert!(text.lines().last().is_some_and(|line| line == "256" || line == "255"), "{text:?}");
}

#[test]
fn a_library_draws_on_the_display_over_the_two_wire_bus() {
    let mut chip = flashed("oled");
    chip.displays.push(Ssd1306::new(0x3C));
    run(&mut chip, 0.7);
    let display = &chip.displays[0];
    assert!(display.on, "the library switches the display on");
    // "Kislap" at twice the size: the upright of the K is two points wide and fourteen tall.
    assert!(display.lit(0, 0) && display.lit(1, 13), "the upright of the K");
    assert!(!display.lit(0, 14) && !display.lit(0, 15));
    assert!(!display.lit(2, 0), "beside the upright the K is open at the top");
    // The line of small text is there: something is lit in its rows, nothing between the lines.
    let row_lit = |y: usize| (0..128).any(|x| display.lit(x, y));
    assert!(row_lit(24) && !row_lit(18) && !row_lit(31));
    // The wave: one point in every column, between its crest and its trough.
    for x in 0..128 {
        let lit: Vec<usize> = (33..64).filter(|y| display.lit(x, *y)).collect();
        assert_eq!(lit.len(), 1, "column {x} of the wave has {lit:?}");
        assert!((35..=61).contains(&lit[0]));
    }

    // The voltmeter: half the supply on A0 is half a bar, and the frame is whole.
    let mut meter = flashed("voltmeter");
    meter.displays.push(Ssd1306::new(0x3C));
    meter.set_volts(0, 2.5, 5.0);
    run(&mut meter, 0.7);
    let display = &meter.displays[0];
    assert!(display.lit(0, 50) && display.lit(127, 50) && display.lit(0, 61) && display.lit(127, 61));
    assert!(display.lit(2, 52) && display.lit(60, 55));
    assert!(!display.lit(66, 55) && !display.lit(120, 55));

    // Without a display on the bus the program still runs: the library is told nobody answered.
    let mut alone = flashed("oled");
    run(&mut alone, 0.3);
}

/// How long a stretch of the chip's own time costs this computer, however busy the
/// computer is, and how long it took by the clock on the wall. The stretch is cut into
/// slices of a hundredth of a second of the chip and run so three times over, and each
/// slice counts at the quickest it ever was. A thread that a busy computer pushes aside
/// loses whole slices to whoever pushed it; the slices in between it has to itself. So the
/// sum of the quickest is what the chip costs, and one long run by the clock on the wall
/// is what the computer was doing meanwhile.
fn least_seconds(name: &str, chip_seconds: f64) -> (f64, f64) {
    const SLICE: f64 = 0.01;
    let slices = (chip_seconds / SLICE).round() as usize;
    let mut least = vec![f64::INFINITY; slices];
    let mut whole = f64::INFINITY;
    for _ in 0..3 {
        let mut chip = flashed(name);
        chip.displays.push(Ssd1306::new(0x3C));
        let began = std::time::Instant::now();
        for slot in least.iter_mut() {
            let started = std::time::Instant::now();
            run(&mut chip, SLICE);
            *slot = slot.min(started.elapsed().as_secs_f64());
        }
        whole = whole.min(began.elapsed().as_secs_f64());
    }
    (least.iter().sum(), whole)
}

/// The chip must run several times faster than a real one, or a circuit with a board in it
/// could not be shown at the speed of the world.
///
/// It was a test like the others, held by the clock on the wall at the best of three runs,
/// and that measured the computer as much as the chip: run over and over on a computer
/// made busy on purpose, it failed in ten rounds of twenty-three and said "0.3 times real
/// time" of a chip that had not changed. How fast the chip is on a computer that is given
/// to other things is no fault of the chip. So it is asked by itself, while nothing else of
/// the check runs (the step `speed` of `tools/check.ps1`), and the other tests are no
/// longer failed by it.
#[test]
#[ignore = "a measure of the computer as much as of the chip: the step `speed` of the check runs it by itself"]
fn the_chip_runs_faster_than_a_real_one() {
    for name in ["blink", "fade", "oled"] {
        let (least, whole) = least_seconds(name, 2.0);
        let times = 2.0 / least;
        println!("{name}: 2 s of the chip cost {least:.3} s, {times:.1} times real time; by the clock on the wall it took {whole:.3} s");
        if !cfg!(debug_assertions) {
            assert!(times > 1.3, "{name} runs at only {times:.1} times real time");
        }
    }
    // A loop that touches nothing but registers: how fast the processor itself is.
    let words: [u16; 4] = [0xE000, 0x950A, 0xF7F1, 0xCFFD];
    let mut bytes = vec![0x08u8, 0x00, 0x00, 0x00];
    for word in words {
        bytes.push(word as u8);
        bytes.push((word >> 8) as u8);
    }
    let sum = bytes.iter().fold(0u8, |sum, byte| sum.wrapping_add(*byte));
    bytes.push(sum.wrapping_neg());
    let line: String = bytes.iter().map(|byte| format!("{byte:02X}")).collect();
    let mut chip = Avr::new();
    chip.load_hex(&format!(":{line}\n:00000001FF\n")).unwrap();
    let started = std::time::Instant::now();
    run(&mut chip, 4.0);
    let took = started.elapsed().as_secs_f64();
    println!("bare loop: 4 s of the chip in {took:.3} s, {:.1} times real time", 4.0 / took);
}

/// The timers are told of the time when something in them is due, and before anything
/// looks at them. They were told of every microsecond: 1.4 million times a second, and
/// each of those is the three timers, the converter and the two buses asked in turn. What
/// is left are the two looks `delay` takes at timer 0 each time it goes round, and the
/// interrupt a thousand times a second that `millis` counts by.
#[test]
fn the_timers_are_told_when_something_is_due_and_not_every_microsecond() {
    let mut chip = flashed("blink");
    run(&mut chip, 1.0);
    assert!(chip.tellings() < 800_000, "told {} times in a second", chip.tellings());
    // And `millis` counts the seconds all the same: the light changes when two are over.
    let seen = watch(&mut chip, 13, 1.1);
    let last = seen.last().expect("the light did not change in the second after").0;
    assert!((last - 2.0).abs() < 0.003, "{seen:?}");
}
