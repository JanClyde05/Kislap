//! Engineering notation: `4700` <-> `"4.7 k"`.

const PREFIXES: [(f64, &str); 9] = [
    (1e12, "T"),
    (1e9, "G"),
    (1e6, "M"),
    (1e3, "k"),
    (1.0, ""),
    (1e-3, "m"),
    (1e-6, "µ"),
    (1e-9, "n"),
    (1e-12, "p"),
];

/// Formats a value with an SI prefix and three significant digits: `format_si(4700.0, "Ω")`
/// gives `"4.7 kΩ"`.
///
/// A value that is exactly what it is written as is written the short way: 4700 is
/// "4.7 k" and 5 is "5", as on a part and in a book. A value that is not, which is every
/// reading of a circuit that runs, keeps all three digits: 4698.7 is "4.70 k". Written
/// the short way too, a reading would lose a digit every time it passed 4.70 on its way
/// from 4.69 to 4.71, and whatever is written after it would jump back and forth.
pub fn format_si(value: f64, unit: &str) -> String {
    format_si_digits(value, unit, 3)
}

/// How far a value may be from what its digits say and still be that exactly: a part in
/// a million, which is more than a number kept in 32 bits is off by and far less than a
/// reading ever comes to rest within.
const EXACTLY: f64 = 1e-6;

/// Formats a value with an SI prefix and the given number of significant digits. See
/// [`format_si`] for when the zeros at its end are left out.
pub fn format_si_digits(value: f64, unit: &str, digits: usize) -> String {
    written(value, unit, digits, false)
}

/// Formats what is known to be a reading: three digits always, whatever its value. A
/// reading can be exactly 9 V for a moment, as the voltage of a battery is whenever
/// nothing is drawn from it, and is "9.00 V" then: it is told from a value by who asks,
/// here, and not by its digits as in [`format_si`].
///
/// What is read off a leg that nothing is joined to is whatever the solver leaves of
/// nothing: a few picovolts, one way in this look and the other in the next. Less than a
/// nanovolt, and less than a picoampere, is read as a meter shows nothing: "0.00 V",
/// "0.00 mA". That is as wide as the readings it stands among ("4.98 V", "9.50 mA"), so
/// that a current which comes and goes leaves the line it is written in as long as it was.
pub fn format_reading(value: f64, unit: &str) -> String {
    match unit {
        "V" if value != 0.0 && value.abs() < 1e-9 => "0.00 V".to_owned(),
        "A" if value != 0.0 && value.abs() < 1e-12 => "0.00 mA".to_owned(),
        _ => written(value, unit, 3, true),
    }
}

/// A share of one as a reading in per cent, with three digits as [`format_reading`]
/// has: "3.60 %", "36.0 %", "120 %".
pub fn format_percent(share: f64) -> String {
    let percent = 100.0 * share;
    if !percent.is_finite() {
        return "-- %".to_owned();
    }
    match percent.abs() {
        most if most >= 99.95 => format!("{percent:.0} %"),
        some if some >= 9.995 => format!("{percent:.1} %"),
        _ => format!("{percent:.2} %"),
    }
}

fn written(value: f64, unit: &str, digits: usize, reading: bool) -> String {
    if !value.is_finite() {
        return format!("-- {unit}");
    }
    let magnitude = value.abs();
    if magnitude < 1e-15 {
        return format!("0 {unit}");
    }
    let (scale, prefix) = PREFIXES
        .iter()
        .find(|(scale, _)| magnitude >= *scale * 0.9995)
        .copied()
        .unwrap_or((1e-12, "p"));
    let scaled = value / scale;
    let integer_digits = if scaled.abs() >= 99.95 {
        3
    } else if scaled.abs() >= 9.995 {
        2
    } else {
        1
    };
    let decimals = digits.saturating_sub(integer_digits);
    let mut text = format!("{scaled:.decimals$}");
    let said: f64 = text.parse().unwrap_or(scaled);
    let exactly = !reading && (said - scaled).abs() <= EXACTLY * scaled.abs();
    if exactly && text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    // Nothing but zeros after a minus sign: it is nought, and nought has no sign.
    if text.starts_with('-') && !text.contains(|digit: char| ('1'..='9').contains(&digit)) {
        text.remove(0);
    }
    format!("{text} {prefix}{unit}")
}

/// Parses engineering notation as people type it: `4.7k`, `10u`, `100 nF`, `2.2meg`, `4k7`,
/// `1e-6`, `47 kΩ`. A trailing unit is ignored. `m` is milli and `M` is mega.
pub fn parse_si(text: &str) -> Option<f64> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();

    // The longest leading run that is a plain number, with an optional exponent.
    let mut end = 0;
    let mut seen_digit = false;
    let mut seen_dot = false;
    while end < chars.len() {
        let c = chars[end];
        if c.is_ascii_digit() {
            seen_digit = true;
        } else if c == '.' && !seen_dot {
            seen_dot = true;
        } else if (c == '-' || c == '+') && end == 0 {
            // A leading sign.
        } else {
            break;
        }
        end += 1;
    }
    if !seen_digit {
        return None;
    }
    if end < chars.len() && (chars[end] == 'e' || chars[end] == 'E') {
        let mut probe = end + 1;
        if probe < chars.len() && (chars[probe] == '-' || chars[probe] == '+') {
            probe += 1;
        }
        if probe < chars.len() && chars[probe].is_ascii_digit() {
            while probe < chars.len() && chars[probe].is_ascii_digit() {
                probe += 1;
            }
            end = probe;
        }
    }
    let number: String = chars[..end].iter().collect();
    let mantissa: f64 = number.parse().ok()?;

    let rest: String = chars[end..].iter().collect();
    let rest = rest.trim_start();
    if rest.is_empty() {
        return Some(mantissa);
    }
    let lower = rest.to_lowercase();
    let (scale, prefix_len) = if lower.starts_with("meg") {
        (1e6, 3)
    } else {
        match rest.chars().next()? {
            'T' => (1e12, 1),
            'G' => (1e9, 1),
            'M' => (1e6, 1),
            'k' | 'K' => (1e3, 1),
            'm' => (1e-3, 1),
            'u' | 'µ' | 'μ' => (1e-6, 1),
            'n' => (1e-9, 1),
            'p' => (1e-12, 1),
            'R' | 'r' => (1.0, 1),
            _ => (1.0, 0),
        }
    };
    let after: String = rest.chars().skip(prefix_len).collect();

    // "4k7" means 4.7 k: digits after the prefix are the fractional part.
    let fraction_digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
    if prefix_len > 0 && !fraction_digits.is_empty() && !seen_dot {
        let fraction: f64 = fraction_digits.parse().ok()?;
        let fraction = fraction / 10f64.powi(fraction_digits.len() as i32);
        // By its sign and not by its size: "-0k5" is minus nothing and a half.
        let sign = if mantissa.is_sign_negative() { -1.0 } else { 1.0 };
        return Some((mantissa + sign * fraction) * scale);
    }
    Some(mantissa * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_common_values() {
        assert_eq!(format_si(4700.0, "Ω"), "4.7 kΩ");
        assert_eq!(format_si(10_000.0, "Ω"), "10 kΩ");
        assert_eq!(format_si(1e-6, "F"), "1 µF");
        assert_eq!(format_si(0.0, "V"), "0 V");
        assert_eq!(format_si(-0.0123, "A"), "-12.3 mA");
        assert_eq!(format_si(3.3, "V"), "3.3 V");
        // What a part is marked with, kept in 32 bits on its way: still that exactly.
        assert_eq!(format_si(f64::from(3.3f32), "V"), "3.3 V");
        assert_eq!(format_si(1000.0 * 1e-6, "s"), "1 ms");
    }

    #[test]
    fn a_reading_keeps_its_three_digits() {
        // On its way from 6.09 to 6.11 it is as wide at 6.10 as before and after.
        for (amps, written) in [(6.094e-3, "6.09 mA"), (6.1003e-3, "6.10 mA"), (6.106e-3, "6.11 mA")] {
            assert_eq!(format_si(amps, "A"), written);
        }
        assert_eq!(format_si(4.99987, "V"), "5.00 V");
        assert_eq!(format_si(999.96, "Hz"), "1.00 kHz");
        assert_eq!(format_si(10.02, "V"), "10.0 V");
        assert_eq!(format_si(100.2, "V"), "100 V");
        // Next to nothing, on either side of nought, has no sign.
        assert_eq!(format_si(-2e-15, "A"), "0.00 pA");
        // What is asked for as a reading is written as one even when it is exact.
        assert_eq!(format_reading(9.0, "V"), "9.00 V");
        assert_eq!(format_reading(0.0, "V"), "0 V");
        assert_eq!(format_reading(250.0, "Ω"), "250 Ω");
        // What the solver leaves of nothing is nothing, written as wide as a reading;
        // a nanovolt is a reading.
        assert_eq!(format_reading(-20.7e-12, "V"), "0.00 V");
        assert_eq!(format_reading(0.4e-12, "A"), "0.00 mA");
        assert_eq!(format_reading(2.5e-9, "V"), "2.50 nV");
        assert_eq!(format_reading(-3.0e-12, "A"), "-3.00 pA");
        assert_eq!(format_percent(0.036), "3.60 %");
        assert_eq!(format_percent(0.36), "36.0 %");
        assert_eq!(format_percent(1.2), "120 %");
    }

    /// A nanovolt and a picoampere are the least that is read as something: a hair under
    /// them a meter shows nothing, and at them it shows them.
    #[test]
    fn a_reading_at_the_edge_of_nothing_is_still_a_reading() {
        assert_eq!(format_reading(1e-9, "V"), "1.00 nV");
        assert_eq!(format_reading(-1e-9, "V"), "-1.00 nV");
        assert_eq!(format_reading(0.999e-9, "V"), "0.00 V");
        assert_eq!(format_reading(1e-12, "A"), "1.00 pA");
        assert_eq!(format_reading(-1e-12, "A"), "-1.00 pA");
        assert_eq!(format_reading(0.999e-12, "A"), "0.00 mA");
    }

    #[test]
    fn parses_what_people_type() {
        let close = |text: &str, expected: f64| {
            let value = parse_si(text).unwrap_or(f64::NAN);
            assert!(
                (value - expected).abs() <= expected.abs() * 1e-12,
                "{text} parsed as {value}, expected {expected}"
            );
        };
        close("4.7k", 4700.0);
        close("10u", 10e-6);
        close("100 nF", 100e-9);
        close("2.2meg", 2.2e6);
        close("4k7", 4700.0);
        close("1e-6", 1e-6);
        close("47 kΩ", 47_000.0);
        close("5 V", 5.0);
        close("1 kHz", 1000.0);
        close("3M", 3e6);
        close("3m", 3e-3);
        close("4R7", 4.7);
        // The large and the small ends of the ladder: a radio at 2.4 GHz, a capacitor of 22 pF.
        close("22p", 22e-12);
        close("22 pF", 22e-12);
        close("2G", 2e9);
        close("2.4 GHz", 2.4e9);
        close("1T", 1e12);
        // Figures after a gap are no part of the value: ten ohms of two watts are ten ohms.
        close("10 2W", 10.0);
        assert_eq!(parse_si("abc"), None);
        assert_eq!(parse_si(""), None);
    }

    /// A sign belongs to a figure at its head and nowhere else. A plus there is read, and
    /// changes nothing. What follows a figure is taken for its unit and ignored, and that
    /// holds for a sign as it does for a letter: "10-20" is read as 10, as "10 V" is.
    #[test]
    fn a_sign_is_part_of_a_figure_only_at_its_head() {
        assert_eq!(parse_si("+3.3"), Some(3.3));
        assert_eq!(parse_si("+4k7"), Some(4700.0));
        assert_eq!(parse_si("-3.3"), Some(-3.3));
        assert_eq!(parse_si("5-"), Some(5.0));
        assert_eq!(parse_si("5+"), Some(5.0));
        assert_eq!(parse_si("10-20"), Some(10.0));
        assert_eq!(parse_si("+"), None);
        assert_eq!(parse_si("-"), None);
    }
}
