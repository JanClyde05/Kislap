//! What parts do as they warm.
//!
//! A sheet states what a part is at 25 °C. This is by how much it moves from there, for the
//! kinds of part whose sheets say so. Nothing here is reckoned with until a circuit asks
//! for it ("Parts drift as they warm", in the panel of the circuit): then a part is what
//! it is at the temperature it has, and in a room that can be made warm or cold.
//!
//! What was read for it, and what is only taken: `docs/RESEARCH.md`, section 16. In short:
//! the zener diodes are the table of a sheet (Vishay, BZX55 series); the three classes of
//! ceramic are the limits their names stand for, taken at the edge of what the class
//! allows; a junction of silicon, the gain of a transistor, the threshold and the channel
//! of a MOSFET, copper, and the films and electrolytics are the figures every textbook and
//! maker's note gives, and are not held against one sheet each.
//!
//! Since 0.1.20 an amplifier, a regulator and a 555 move too, each by the figure the sheet
//! of its maker states and by nothing where that sheet states none: section 23 has the
//! sheets, and which line of each.

use crate::doc::AMBIENT_C;
use crate::kinds::{CapKind, ResKind};
use kislap_sim::VT;

/// No part is reckoned colder than this, °C, and none warmer than that: beyond them the
/// figures here say nothing.
pub const COLDEST: f64 = -55.0;
pub const WARMEST: f64 = 200.0;

/// By how much the resistance of copper grows for every kelvin, as a share of what it is at
/// 20 °C.
pub const COPPER_PER_KELVIN: f64 = 0.00393;
/// What a junction of silicon drops less, forward, for every kelvin it warms, V.
pub const JUNCTION_VOLTS_PER_KELVIN: f64 = 2.0e-3;
/// By how much the gain of a transistor grows for every kelvin, as a share.
pub const GAIN_PER_KELVIN: f64 = 0.005;
/// What the threshold of a MOSFET falls by for every kelvin, V.
pub const THRESHOLD_VOLTS_PER_KELVIN: f64 = 3.0e-3;

/// How many kelvin a part at so many °C is away from what its sheet states it at.
fn kelvin(celsius: f64) -> f64 {
    celsius.clamp(COLDEST, WARMEST) - AMBIENT_C
}

/// What a resistor of this make is at so many °C, as a share of what it is at 25 °C.
pub fn resistor(make: ResKind, celsius: f64) -> f64 {
    1.0 + make.ppm_per_kelvin() * 1e-6 * kelvin(celsius)
}

/// What a winding of copper is at so many °C, as a share of what it is at 25 °C.
pub fn copper(celsius: f64) -> f64 {
    (1.0 + COPPER_PER_KELVIN * (celsius.clamp(COLDEST, WARMEST) - 20.0)) / (1.0 + COPPER_PER_KELVIN * (AMBIENT_C - 20.0))
}

/// What a capacitor of this make holds at so many °C, as a share of what it holds at
/// 25 °C.
pub fn capacitor(make: CapKind, celsius: f64) -> f64 {
    let kelvin = kelvin(celsius);
    let share = match make {
        // C0G moves by 30 millionths a kelvin at most, either way: by nothing, here.
        CapKind::Plain | CapKind::CeramicC0g | CapKind::Supercap => 1.0,
        // X7R may be off by 15 % anywhere from −55 to 125 °C, and X5R from −55 to 85 °C:
        // each is taken to be at that edge when it is at the warm end of its range.
        CapKind::CeramicX7r => 1.0 - 0.15 * (kelvin / 100.0).powi(2),
        CapKind::CeramicX5r => 1.0 - 0.15 * (kelvin / if kelvin >= 0.0 { 60.0 } else { 100.0 }).powi(2),
        // Y5V may hold 82 % less at 85 °C: a bell about room temperature that does.
        CapKind::CeramicY5v => (-(kelvin / 46.0).powi(2)).exp(),
        CapKind::FilmPolyester => 1.0 + 400e-6 * kelvin,
        CapKind::FilmPolypropylene => 1.0 - 200e-6 * kelvin,
        CapKind::Mica => 1.0 + 50e-6 * kelvin,
        // An electrolytic holds a little more warm, and loses faster in the cold.
        CapKind::Electrolytic => {
            let for_a_kelvin = if kelvin >= 0.0 { 0.001 } else { 0.0025 };
            1.0 + for_a_kelvin * kelvin
        }
        CapKind::Tantalum | CapKind::Polymer => 1.0 + 0.001 * kelvin,
    };
    share.max(0.05)
}

/// The current that saturates a junction at so many °C, when it is `amps` at 25 °C and
/// the junction has this emission coefficient: so much more that the junction drops
/// [`JUNCTION_VOLTS_PER_KELVIN`] less at any current for every kelvin.
pub fn junction(amps: f64, emission: f64, celsius: f64) -> f64 {
    amps * (JUNCTION_VOLTS_PER_KELVIN * kelvin(celsius) / (emission * VT)).exp()
}

/// The gain of a transistor at so many °C, as a share of what it is at 25 °C.
pub fn gain(celsius: f64) -> f64 {
    (1.0 + GAIN_PER_KELVIN * kelvin(celsius)).max(0.3)
}

/// The threshold of a MOSFET at so many °C, V, when it is `volts` at 25 °C.
pub fn threshold(volts: f64, celsius: f64) -> f64 {
    (volts - THRESHOLD_VOLTS_PER_KELVIN * kelvin(celsius)).max(0.2 * volts)
}

/// What the channel of a MOSFET lets through at so many °C, as a share of what it lets
/// through at 25 °C: the carriers in it are slower by the square of the temperature
/// counted from absolute zero. Switched on hard, its resistance is 1.57 times as much at
/// 100 °C.
pub fn channel(celsius: f64) -> f64 {
    ((AMBIENT_C + 273.15) / (celsius.clamp(COLDEST, WARMEST) + 273.15)).powi(2)
}

/// By how much a zener diode moves for every kelvin, in hundredths of what it holds, by
/// the voltage it holds: the middle of what the sheet of the BZX55 series allows each of
/// its types (Vishay, document 85604, the column TKVZ). Under 5 V it holds less as it
/// warms, over 6 V more, and between the two it stays.
const ZENER_PER_KELVIN: [(f64, f64); 23] = [
    (2.4, -0.075),
    (2.7, -0.075),
    (3.0, -0.065),
    (3.3, -0.065),
    (3.6, -0.065),
    (3.9, -0.065),
    (4.3, -0.045),
    (4.7, -0.015),
    (5.1, 0.0),
    (5.6, 0.0),
    (6.2, 0.045),
    (6.8, 0.05),
    (7.5, 0.05),
    (8.2, 0.055),
    (9.1, 0.06),
    (10.0, 0.065),
    (11.0, 0.07),
    (12.0, 0.07),
    (15.0, 0.07),
    (20.0, 0.07),
    (22.0, 0.08),
    (36.0, 0.08),
    (75.0, 0.08),
];

/// By how much a zener diode that holds `volts` moves for every kelvin, as a share of what
/// it holds.
pub fn zener_per_kelvin(volts: f64) -> f64 {
    let table = &ZENER_PER_KELVIN;
    let (lowest, highest) = (table[0], table[table.len() - 1]);
    if volts <= lowest.0 {
        return lowest.1 / 100.0;
    }
    if volts >= highest.0 {
        return highest.1 / 100.0;
    }
    let above = table.iter().position(|&(at, _)| at >= volts).unwrap_or(table.len() - 1).max(1);
    let ((low, under), (high, over)) = (table[above - 1], table[above]);
    (under + (over - under) * (volts - low) / (high - low)) / 100.0
}

/// What a zener diode holds at so many °C, V, when it holds `volts` at 25 °C.
pub fn zener(volts: f64, celsius: f64) -> f64 {
    volts * (1.0 + zener_per_kelvin(volts) * kelvin(celsius))
}

/// How far what stands between the inputs of an amplifier moves for every kelvin, V: the
/// figure its sheet states as usual, and where it states one figure only, that one. `None`
/// where the sheet that was read states none. A sheet gives how much and not which way:
/// here it rises as the part warms.
pub fn offset_per_kelvin(kind: crate::doc::OpAmpType) -> Option<f64> {
    use crate::doc::OpAmpType::*;
    let microvolts = match kind {
        Lm741 => 15.0,
        Lm358 | Lm2904 | Lm324 => 7.0,
        Tl071 | Tl072 | Tl074 | Tl081 | Tl082 | Tl084 => 18.0,
        Lf353 => 10.0,
        Ca3140 => 8.0,
        Lmv358 | Lf356 => 5.0,
        Opa2134 | Lm833 => 2.0,
        Lmc6482 => 1.0,
        Tlc272 => 0.3,
        Ne5532 | Ne5534 | Mcp6001 | Mcp6002 | Mcp6004 | Op07 | Op27 | Ad822 | Lm318 | Jrc4558 | Ua741 => return None,
    };
    Some(microvolts * 1e-6)
}

/// What stands between the inputs of an amplifier when it is so warm, V: nothing at the
/// 25 °C of its sheet, where one figure stands for the kind.
pub fn offset(kind: crate::doc::OpAmpType, celsius: f64) -> f64 {
    offset_per_kelvin(kind).map_or(0.0, |per_kelvin| per_kelvin * kelvin(celsius))
}

/// How the output of a regulator moves with heat, as its sheet states it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wanders {
    /// By so many volts for every kelvin: more of what it holds where that is above
    /// nothing.
    Slope(f64),
    /// By this share of its output between the two ends of a range, °C, which is what a
    /// sheet calls temperature stability. It says how much and not which way. A reference
    /// of the kind these parts have is highest somewhere between and falls off to both
    /// sides: it is taken as a bow that is highest in the middle of the range.
    Bow(f64, f64, f64),
}

/// How a regulator moves, by its part number. `None` where the sheet that was read
/// states nothing, or states how much without a way and without a range.
pub fn regulator_wanders(number: &str) -> Option<Wanders> {
    Some(match number {
        "7805" => Wanders::Slope(-1.1e-3),
        "7806" | "7808" => Wanders::Slope(-0.8e-3),
        "7809" | "7812" | "7815" => Wanders::Slope(-1.0e-3),
        "7824" => Wanders::Slope(-1.5e-3),
        "78M05" => Wanders::Slope(-0.5e-3),
        // A negative one holds more as it warms: its sheet has -0.4 mV on -5 V.
        "7905" => Wanders::Slope(0.4e-3),
        "7912" => Wanders::Slope(0.8e-3),
        "LM317T" => Wanders::Bow(0.007, 0.0, 125.0),
        "LM338T" => Wanders::Bow(0.01, 0.0, 125.0),
        "LD1117V33" => Wanders::Bow(0.005, 0.0, 125.0),
        "LM1084-5.0" | "AMS1117-3.3" | "AMS1117-5.0" | "AMS1117-1.8" | "AMS1117-ADJ" => Wanders::Bow(0.005, -40.0, 125.0),
        _ => return None,
    })
}

/// What a regulator holds when it is so warm, V, from what it holds at 25 °C.
pub fn regulator(number: &str, volts: f64, celsius: f64) -> f64 {
    match regulator_wanders(number) {
        None => volts,
        Some(Wanders::Slope(per_kelvin)) => volts + per_kelvin * kelvin(celsius),
        Some(Wanders::Bow(share, from, to)) => {
            let (middle, half) = (0.5 * (from + to), 0.5 * (to - from));
            let bow = |celsius: f64| 1.0 - share * ((celsius - middle) / half).powi(2);
            // The share first: at 25 °C it is one to the last bit, and the part what its sheet states.
            volts * (bow(celsius.clamp(COLDEST, WARMEST)) / bow(AMBIENT_C))
        }
    }
}

/// By how much of themselves the two thresholds of a 555 move for every kelvin: the
/// upper one up, and the lower one down. A sheet states how much longer a pulse gets and
/// how much slower the part runs by itself; these are the two shifts that give both.
///
/// A pulse ends when the capacitor has filled from nothing to the upper threshold: it
/// lasts RC × ln(1 / (1 - 2/3)), and 2 / ln 3 times as much longer as that threshold is
/// higher. A part that runs by itself with two equal resistors fills through both from
/// the lower threshold to the upper and empties through one: its round is longer by
/// (5 × the upper shift + 2 × the lower) / (3 ln 2). `None` where the sheet that was read
/// states neither.
pub fn timer_per_kelvin(number: &str) -> Option<(f64, f64)> {
    match number {
        // 50 millionths a kelvin for a pulse, and 150 where it runs by itself.
        "NE555" | "LM555" => {
            let upper = 50e-6 * 3.0_f64.ln() / 2.0;
            let lower = (150e-6 * 3.0 * 2.0_f64.ln() - 5.0 * upper) / 2.0;
            Some((upper, lower))
        }
        // 75 millionths a kelvin where it runs by itself, and no figure for a pulse: both
        // thresholds by the same share.
        "LMC555" => {
            let both = 75e-6 * 3.0 * 2.0_f64.ln() / 7.0;
            Some((both, both))
        }
        _ => None,
    }
}

/// What the two thresholds of a 555 are multiplied by when it is so warm: the upper one,
/// where its capacitor stops filling, and the lower one, where it stops emptying.
pub fn timer(number: &str, celsius: f64) -> (f64, f64) {
    let Some((upper, lower)) = timer_per_kelvin(number) else {
        return (1.0, 1.0);
    };
    (1.0 + upper * kelvin(celsius), 1.0 - lower * kelvin(celsius))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_the_temperature_of_its_sheet_a_part_is_what_its_sheet_states() {
        // To the last bit: a circuit that does not reckon with heat is not moved by this.
        for make in [ResKind::CarbonFilm, ResKind::MetalFilm, ResKind::MetalOxide, ResKind::Wirewound, ResKind::Shunt] {
            assert_eq!(resistor(make, AMBIENT_C), 1.0);
        }
        for make in CapKind::ALL {
            assert_eq!(capacitor(make, AMBIENT_C), 1.0, "{}", make.name());
        }
        assert_eq!(copper(AMBIENT_C), 1.0);
        assert_eq!(junction(2.52e-9, 1.752, AMBIENT_C), 2.52e-9);
        assert_eq!(gain(AMBIENT_C), 1.0);
        assert_eq!(threshold(2.1, AMBIENT_C), 2.1);
        assert_eq!(channel(AMBIENT_C), 1.0);
        for volts in [2.4, 3.3, 5.1, 5.6, 6.2, 12.0, 24.0, 75.0, 200.0] {
            assert_eq!(zener(volts, AMBIENT_C), volts);
        }
    }

    #[test]
    fn resistors_and_copper_move_as_their_makes_do() {
        // A carbon film of 1 kΩ, a hundred kelvin warmer: 40 Ω less. A metal film: 5 Ω more.
        assert!((1000.0 * resistor(ResKind::CarbonFilm, 125.0) - 960.0).abs() < 1e-9);
        assert!((1000.0 * resistor(ResKind::MetalFilm, 125.0) - 1005.0).abs() < 1e-9);
        // A winding of 100 Ω at 25 °C is 98.07 Ω at 20 °C, and 98.07 Ω × (1 + 0.00393 × 65) at 85 °C.
        let at_twenty = 100.0 / (1.0 + 0.00393 * 5.0);
        assert!((100.0 * copper(85.0) - at_twenty * (1.0 + 0.00393 * 65.0)).abs() < 1e-9);
        assert!((100.0 * copper(85.0) - 123.13).abs() < 0.01, "{}", 100.0 * copper(85.0));
    }

    #[test]
    fn capacitors_stay_within_what_their_class_allows() {
        // X7R: within 15 % from −55 to 125 °C. X5R: within 15 % from −55 to 85 °C.
        let mut celsius = -55.0;
        while celsius <= 125.0 {
            let share = capacitor(CapKind::CeramicX7r, celsius);
            assert!((0.85 - 1e-9..=1.15).contains(&share), "X7R at {celsius} °C: {share}");
            if celsius <= 85.0 {
                let share = capacitor(CapKind::CeramicX5r, celsius);
                assert!((0.85 - 1e-9..=1.15).contains(&share), "X5R at {celsius} °C: {share}");
            }
            // Y5V: between 22 % more and 82 % less from −30 to 85 °C.
            if (-30.0..=85.0).contains(&celsius) {
                let share = capacitor(CapKind::CeramicY5v, celsius);
                assert!((0.18 - 0.005..=1.22).contains(&share), "Y5V at {celsius} °C: {share}");
            }
            celsius += 5.0;
        }
        // At the warm end of its range each is at the edge, and a Y5V holds a fifth.
        assert!((capacitor(CapKind::CeramicX7r, 125.0) - 0.85).abs() < 1e-9);
        assert!((capacitor(CapKind::CeramicX5r, 85.0) - 0.85).abs() < 1e-9);
        assert!((capacitor(CapKind::CeramicY5v, 85.0) - 0.18).abs() < 0.01, "{}", capacitor(CapKind::CeramicY5v, 85.0));
        // What does not move, and what moves a little.
        assert_eq!(capacitor(CapKind::CeramicC0g, 125.0), 1.0);
        assert!((capacitor(CapKind::FilmPolypropylene, 85.0) - 0.988).abs() < 1e-9);
        assert!((capacitor(CapKind::Electrolytic, 85.0) - 1.06).abs() < 1e-9 && (capacitor(CapKind::Electrolytic, -40.0) - 0.8375).abs() < 1e-9);
    }

    #[test]
    fn a_junction_drops_two_millivolts_less_for_every_kelvin() {
        // What a diode drops at a current: n VT ln(I / Is). With the current that
        // saturates it at 75 °C that is 100 mV less than at 25 °C, at any current.
        let (amps, emission) = (2.52e-9, 1.752);
        for through in [1e-6, 1e-3, 0.1] {
            let drop = |celsius: f64| emission * VT * f64::ln(through / junction(amps, emission, celsius));
            assert!((drop(25.0) - drop(75.0) - 0.100).abs() < 1e-9, "{through} A: {} V", drop(25.0) - drop(75.0));
            assert!((drop(0.0) - drop(25.0) - 0.050).abs() < 1e-9);
        }
        // And what leaks through it backwards doubles about every 16 K.
        assert!((junction(amps, emission, 25.0 + 15.7) / amps - 2.0).abs() < 0.01);
    }

    #[test]
    fn transistors_move_as_their_sheets_draw_them() {
        // The gain: half a hundredth more for every kelvin.
        assert!((gain(125.0) - 1.5).abs() < 1e-9 && (gain(-25.0) - 0.75).abs() < 1e-9);
        // The threshold of a 2N7000, 2.1 V at 25 °C: 0.3 V less at 125 °C.
        assert!((threshold(2.1, 125.0) - 1.8).abs() < 1e-9);
        // The channel: 1.57 times the resistance at 100 °C, 1.78 times at 125 °C, twice at 150 °C.
        assert!((1.0 / channel(100.0) - 1.566).abs() < 0.002, "{}", 1.0 / channel(100.0));
        assert!((1.0 / channel(125.0) - 1.783).abs() < 0.002, "{}", 1.0 / channel(125.0));
        assert!((1.0 / channel(150.0) - 2.014).abs() < 0.002, "{}", 1.0 / channel(150.0));
    }

    #[test]
    fn zener_diodes_move_as_the_sheet_of_the_bzx55_allows() {
        // The least and the most that sheet allows each type, in hundredths for every
        // kelvin (Vishay, BZX55 series, document 85604, the column TKVZ).
        let sheet = [
            (2.4, -0.09, -0.06),
            (3.3, -0.08, -0.05),
            (4.3, -0.06, -0.03),
            (4.7, -0.05, 0.02),
            (5.1, -0.02, 0.02),
            (5.6, -0.05, 0.05),
            (6.2, 0.03, 0.06),
            (6.8, 0.03, 0.07),
            (8.2, 0.03, 0.08),
            (9.1, 0.03, 0.09),
            (10.0, 0.03, 0.1),
            (12.0, 0.03, 0.11),
            (20.0, 0.03, 0.11),
            (24.0, 0.04, 0.12),
            (75.0, 0.04, 0.12),
        ];
        for (volts, least, most) in sheet {
            let here = 100.0 * zener_per_kelvin(volts);
            assert!(here >= least - 1e-9 && here <= most + 1e-9, "{volts} V: {here} hundredths a kelvin, and the sheet allows {least} to {most}");
        }
        // A 12 V zener, 75 K warmer: 0.07 % × 75 = 5.25 % more, 12.63 V. A 3.3 V one: 0.16 V less.
        assert!((zener(12.0, 100.0) - 12.63).abs() < 1e-9);
        assert!((zener(3.3, 100.0) - 3.3 * (1.0 - 0.00065 * 75.0)).abs() < 1e-9);
        // Between two types of the table it is between them, and beyond its ends it stays.
        assert!(zener_per_kelvin(5.9) > 0.0 && zener_per_kelvin(5.9) < zener_per_kelvin(6.2));
        assert_eq!(zener_per_kelvin(1.0), zener_per_kelvin(2.4));
        assert_eq!(zener_per_kelvin(200.0), zener_per_kelvin(75.0));
    }

    #[test]
    fn amplifiers_regulators_and_timers_are_what_their_sheets_state_at_25() {
        use crate::doc::OpAmpType;
        // To the last bit, as every other part: a circuit in a room at 25 °C is not moved.
        for kind in [OpAmpType::Lm741, OpAmpType::Lm358, OpAmpType::Tl072, OpAmpType::Ne5532, OpAmpType::Tlc272] {
            assert_eq!(offset(kind, AMBIENT_C), 0.0);
        }
        for (number, volts) in [("7805", 5.0), ("7912", 12.0), ("LM317T", 1.25), ("AMS1117-3.3", 3.3), ("LM338T", 1.25), ("HT7333", 3.3)] {
            assert_eq!(regulator(number, volts, AMBIENT_C), volts, "{number}");
        }
        for number in ["NE555", "LM555", "LMC555", "TLC555", "ICM7555"] {
            assert_eq!(timer(number, AMBIENT_C), (1.0, 1.0), "{number}");
        }
    }

    #[test]
    fn an_amplifier_moves_by_what_its_sheet_states_for_a_kelvin() {
        use crate::doc::OpAmpType;
        let near = |volts: f64, wanted: f64| (volts - wanted).abs() < 1e-12;
        // An LM358 has 7 µV a kelvin: 420 µV at 85 °C, and as much the other way at -35 °C.
        assert!(near(offset(OpAmpType::Lm358, 85.0), 420e-6));
        assert!(near(offset(OpAmpType::Lm358, -35.0), -420e-6));
        // A TL072 as it has always been sold has 18: 1.8 mV at 125 °C.
        assert!(near(offset(OpAmpType::Tl072, 125.0), 1.8e-3));
        assert!(near(offset(OpAmpType::Lm741, 26.0), 15e-6));
        // No part is reckoned warmer than the warmest there is a figure for.
        assert_eq!(offset(OpAmpType::Lm324, 1000.0), offset(OpAmpType::Lm324, WARMEST));
        // One whose sheet states nothing stays where it is.
        assert_eq!(offset(OpAmpType::Ne5532, 125.0), 0.0);
        assert_eq!(offset_per_kelvin(OpAmpType::Ua741), None);
    }

    #[test]
    fn a_regulator_moves_as_its_sheet_states() {
        let near = |volts: f64, wanted: f64| (volts - wanted).abs() < 1e-12;
        // A 7805 loses 1.1 mV for every kelvin: 66 mV at 85 °C, and gains 27.5 mV at 0 °C.
        assert!(near(regulator("7805", 5.0, 85.0), 4.934));
        assert!(near(regulator("7805", 5.0, 0.0), 5.0275));
        assert!(near(regulator("7812", 12.0, 125.0), 11.9));
        assert!(near(regulator("7824", 24.0, 125.0), 23.85));
        assert!(near(regulator("78M05", 5.0, 125.0), 4.95));
        // A negative one holds more: its sheet has -0.4 mV on -5 V for every kelvin.
        assert!(near(regulator("7905", 5.0, 125.0), 5.04));
        assert!(near(regulator("7912", 12.0, 125.0), 12.08));
        // Temperature stability is all the way from the top of the bow to either end of
        // the range the sheet gives it for.
        for (number, share, from, to) in [("AMS1117-3.3", 0.005, -40.0, 125.0), ("LM1084-5.0", 0.005, -40.0, 125.0), ("LD1117V33", 0.005, 0.0, 125.0), ("LM317T", 0.007, 0.0, 125.0), ("LM338T", 0.01, 0.0, 125.0)] {
            let top = regulator(number, 1.0, 0.5 * (from + to));
            for end in [from, to] {
                assert!(near((top - regulator(number, 1.0, end)) / top, share), "{number} at {end} °C");
            }
            assert!(regulator(number, 1.0, 0.5 * (from + to) + 10.0) < top, "{number} is highest in the middle");
        }
        // One whose sheet states nothing, or how much without a way, stays where it is.
        for number in ["LM2940-5.0", "AP2112K-3.3", "LM337T", "78L05"] {
            assert_eq!(regulator(number, 5.0, 125.0), 5.0, "{number}");
            assert_eq!(regulator_wanders(number), None);
        }
    }

    #[test]
    fn a_555_is_slower_warm_by_what_its_sheet_states_both_ways_of_using_it() {
        // The sums of the two ways of using it, with thresholds that have moved: how long
        // a pulse is, and how long a round with two equal resistors, both in RC.
        let pulse = |upper: f64| -(1.0 - 2.0 / 3.0 * upper).ln();
        let round = |upper: f64, lower: f64| 2.0 * ((1.0 - lower / 3.0) / (1.0 - 2.0 * upper / 3.0)).ln() + (2.0 * upper / lower).ln();
        assert!((pulse(1.0) - 3.0_f64.ln()).abs() < 1e-15 && (round(1.0, 1.0) - 3.0 * 2.0_f64.ln()).abs() < 1e-15);
        let slower = |longer: f64, as_stated: f64| (longer - 1.0 - as_stated).abs() < 2e-8;
        // One kelvin warmer: 50 millionths longer a pulse, 150 millionths longer a round.
        let (upper, lower) = timer("NE555", 26.0);
        assert!(slower(pulse(upper) / pulse(1.0), 50e-6));
        assert!(slower(round(upper, lower) / round(1.0, 1.0), 150e-6));
        assert_eq!(timer("LM555", 26.0), timer("NE555", 26.0));
        // And as much shorter one kelvin colder.
        let (upper, lower) = timer("NE555", 24.0);
        assert!(slower(pulse(upper) / pulse(1.0), -50e-6));
        assert!(slower(round(upper, lower) / round(1.0, 1.0), -150e-6));
        // The CMOS one of this maker has one figure: 75 millionths where it runs by itself.
        let (upper, lower) = timer("LMC555", 26.0);
        assert!(slower(round(upper, lower) / round(1.0, 1.0), 75e-6));
        // Sixty kelvin warmer is sixty times that, near enough.
        let (upper, lower) = timer("NE555", 85.0);
        assert!((round(upper, lower) / round(1.0, 1.0) - 1.009).abs() < 5e-5);
        // Two whose sheets state none.
        assert_eq!(timer("TLC555", 125.0), (1.0, 1.0));
        assert_eq!(timer_per_kelvin("ICM7555"), None);
    }
}
