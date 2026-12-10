//! Lettering printed on the board, as on a real one: each letter is a few straight strokes of
//! white ink. The names of the parts are printed next to them, so that the 3D view can be read
//! without floating labels.

use super::mesh::{Material, MeshBuilder};

/// The strokes of a character on a grid four wide and six high. Each stroke is a run of
/// points, written as pairs of digits: column, then row counted up from the base line.
fn strokes(character: char) -> &'static [&'static str] {
    match character.to_ascii_uppercase() {
        'A' => &["0004264440", "0242"],
        'B' => &["00063645443303", "3342413000"],
        'C' => &["4536160501103041"],
        'D' => &["00063645413000"],
        'E' => &["46060040", "0333"],
        'F' => &["460600", "0333"],
        'G' => &["45361605011030414323"],
        'H' => &["0006", "4046", "0343"],
        'I' => &["2026", "1636", "1030"],
        'J' => &["0110304146"],
        'K' => &["0006", "460340"],
        'L' => &["060040"],
        'M' => &["0006234640"],
        'N' => &["00064046"],
        'O' | '0' => &["100105163645413010"],
        'P' => &["00063645443303"],
        'Q' => &["100105163645413010", "2240"],
        'R' => &["00063645443303", "2340"],
        'S' => &["453616050413334241301001"],
        'T' => &["0646", "2026"],
        'U' => &["060110304146"],
        'V' => &["062046"],
        'W' => &["0610233046"],
        'X' => &["0046", "0640"],
        'Y' => &["062346", "2320"],
        'Z' => &["06460040"],
        '1' => &["152620", "1030"],
        '2' => &["05163645440040"],
        '3' => &["05163645443313", "334241301001"],
        '4' => &["30360242"],
        '5' => &["460603334241301001"],
        '6' => &["4536160501103041423303"],
        '7' => &["064620"],
        '8' => &["13040516364544331302011030414233"],
        '9' => &["0110304145361605041343"],
        '+' => &["1333", "2224"],
        '-' => &["1333"],
        // What the name of a wire may have in it besides: `3V3_1`, `/RST`, `~CS`, `D+`.
        '_' => &["0040"],
        '.' => &["2021"],
        ':' => &["2122", "2425"],
        '/' => &["0046"],
        '~' => &["02133243"],
        '#' => &["1016", "3036", "0242", "0444"],
        '=' => &["0242", "0444"],
        _ => &[],
    }
}

/// How wide a line of lettering is, for letters of the given height.
pub fn width(text: &str, height: f32) -> f32 {
    let unit = height / 6.0;
    (text.chars().count() as f32 * 5.6 - 1.6).max(0.0) * unit
}

/// Prints `text` on the board, centred on `x`, with its base line at `z`, so that it reads
/// from the front of the board. `y` is the height of the ink above the board.
pub fn print(builder: &mut MeshBuilder, text: &str, x: f32, y: f32, z: f32, height: f32, ink: &Material) {
    let unit = height / 6.0;
    let mut left = x - 0.5 * width(text, height);
    for character in text.chars() {
        for stroke in strokes(character) {
            let points: Vec<(f32, f32)> = stroke
                .as_bytes()
                .chunks_exact(2)
                .map(|pair| {
                    let column = (pair[0] - b'0') as f32;
                    let row = (pair[1] - b'0') as f32;
                    (left + column * unit, z - row * unit)
                })
                .collect();
            for pair in points.windows(2) {
                builder.ribbon(pair[0], pair[1], 0.95 * unit, y, ink);
            }
            // Round the corners and the ends, as ink does.
            for point in &points {
                builder.disc(
                    glam::Vec3::new(point.0, y, point.1),
                    glam::Vec3::Y,
                    0.475 * unit,
                    8,
                    ink,
                );
            }
        }
        left += 5.6 * unit;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_and_digit_has_strokes_on_the_grid() {
        for character in ('A'..='Z').chain('0'..='9').chain(['+', '-', '_', '.', ':', '/', '~', '#', '=']) {
            let glyph = strokes(character);
            assert!(!glyph.is_empty(), "{character} has no strokes");
            for stroke in glyph {
                assert_eq!(stroke.len() % 2, 0, "{character}: {stroke}");
                assert!(stroke.len() >= 4, "{character}: a stroke needs two points");
                for pair in stroke.as_bytes().chunks_exact(2) {
                    assert!((b'0'..=b'4').contains(&pair[0]), "{character}: column {}", pair[0] as char);
                    assert!((b'0'..=b'6').contains(&pair[1]), "{character}: row {}", pair[1] as char);
                }
            }
        }
        assert!((width("R1", 0.6) - (2.0 * 5.6 - 1.6) * 0.1).abs() < 1e-5);
    }
}
