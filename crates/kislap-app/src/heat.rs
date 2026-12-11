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
}
