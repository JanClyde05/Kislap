//! Resistor colour code and preferred values.

/// Name and sRGB colour of each band colour, in the order of the digits 0 to 9, then gold and
/// silver.
pub const BAND_COLORS: [(&str, [u8; 3]); 12] = [
    ("black", [22, 22, 22]),
    ("brown", [121, 68, 38]),
    ("red", [204, 34, 34]),
    ("orange", [240, 122, 22]),
    ("yellow", [246, 214, 30]),
    ("green", [42, 150, 62]),
    ("blue", [36, 90, 200]),
    ("violet", [134, 60, 170]),
    ("grey", [136, 136, 136]),
    ("white", [240, 240, 240]),
    ("gold", [200, 160, 60]),
    ("silver", [190, 192, 198]),
];

pub const GOLD: usize = 10;
pub const SILVER: usize = 11;

/// The four bands of a 5 % resistor: two digits, the multiplier and the tolerance, as indices
/// into [`BAND_COLORS`].
pub fn bands(ohms: f64) -> [usize; 4] {
    if !(ohms > 0.0) || !ohms.is_finite() {
        return [0, 0, 0, GOLD];
    }
    let mut exponent = ohms.log10().floor() as i32 - 1;
    let mut digits = (ohms / 10f64.powi(exponent)).round() as i64;
    if digits >= 100 {
        digits /= 10;
        exponent += 1;
    }
    let digits = digits.clamp(10, 99) as usize;
    let multiplier = match exponent {
        -2 => SILVER,
        -1 => GOLD,
        0..=9 => exponent as usize,
        _ if exponent < -2 => SILVER,
        _ => 9,
    };
    [digits / 10, digits % 10, multiplier, GOLD]
}

/// What each band says, in the order they are read: a digit, a digit, what to multiply by
/// and how far off the value may be.
pub fn band_meanings(code: [usize; 4]) -> [String; 4] {
    const TIMES: [&str; 10] = [
        "×1", "×10", "×100", "×1k", "×10k", "×100k", "×1M", "×10M", "×100M", "×1G",
    ];
    let times = match code[2] {
        GOLD => "×0.1",
        SILVER => "×0.01",
        power => TIMES[power.min(9)],
    };
    let within = match code[3] {
        SILVER => "±10 %",
        _ => "±5 %",
    };
    [
        code[0].to_string(),
        code[1].to_string(),
        times.to_owned(),
        within.to_owned(),
    ]
}

/// The resistance that four bands stand for, Ω.
pub fn band_value(code: [usize; 4]) -> f64 {
    let digits = (code[0] * 10 + code[1]) as f64;
    let power = match code[2] {
        GOLD => -1,
        SILVER => -2,
        power => power as i32,
    };
    digits * 10f64.powi(power)
}

const E12: [f64; 12] = [1.0, 1.2, 1.5, 1.8, 2.2, 2.7, 3.3, 3.9, 4.7, 5.6, 6.8, 8.2];

/// The smallest standard (E12) value that is not below `value`.
pub fn e12_at_least(value: f64) -> f64 {
    if !(value > 0.0) {
        return E12[0];
    }
    let decade = 10f64.powf(value.log10().floor());
    for step in E12 {
        if step * decade >= value * (1.0 - 1e-9) {
            return step * decade;
        }
    }
    10.0 * decade
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(ohms: f64) -> Vec<&'static str> {
        bands(ohms).iter().map(|&band| BAND_COLORS[band].0).collect()
    }

    #[test]
    fn colour_codes_match_the_chart() {
        assert_eq!(names(470.0), ["yellow", "violet", "brown", "gold"]);
        assert_eq!(names(1000.0), ["brown", "black", "red", "gold"]);
        assert_eq!(names(47_000.0), ["yellow", "violet", "orange", "gold"]);
        assert_eq!(names(4.7), ["yellow", "violet", "gold", "gold"]);
        assert_eq!(names(150.0), ["brown", "green", "brown", "gold"]);
        assert_eq!(names(1e6), ["brown", "black", "green", "gold"]);
        assert_eq!(names(0.47), ["yellow", "violet", "silver", "gold"]);
    }

    #[test]
    fn bands_read_back_to_the_value() {
        for ohms in [0.47, 4.7, 150.0, 470.0, 1000.0, 47_000.0, 1e6, 8.2e6] {
            let value = band_value(bands(ohms));
            assert!((value / ohms - 1.0).abs() < 1e-9, "{ohms} read back as {value}");
        }
        assert_eq!(band_meanings(bands(470.0)), ["4", "7", "×10", "±5 %"]);
        assert_eq!(band_meanings(bands(4.7)), ["4", "7", "×0.1", "±5 %"]);
        assert_eq!(band_meanings(bands(47_000.0)), ["4", "7", "×1k", "±5 %"]);
    }

    #[test]
    fn preferred_values_round_up() {
        let close = |value: f64, expected: f64| (value - expected).abs() < 1e-9 * expected;
        assert!(close(e12_at_least(355.0), 390.0));
        assert!(close(e12_at_least(470.0), 470.0));
        assert!(close(e12_at_least(9000.0), 10_000.0));
    }
}
