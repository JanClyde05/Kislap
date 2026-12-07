//! A very small formula typesetter: text, subscripts, superscripts, fractions and square roots,
//! enough for the formulas of the learn cards to look like the ones in a textbook.

use crate::theme;
use egui::{Align2, Color32, Painter, Pos2, Sense, Stroke, Ui};

#[derive(Clone, Debug)]
pub enum M {
    Text(String),
    /// Base with a subscript.
    Sub(String, String),
    /// Base with a superscript.
    Sup(String, String),
    Frac(Vec<M>, Vec<M>),
    Sqrt(Vec<M>),
}

pub fn t(text: impl Into<String>) -> M {
    M::Text(text.into())
}

pub fn sub(base: &str, index: &str) -> M {
    M::Sub(base.to_owned(), index.to_owned())
}

pub fn sup(base: &str, power: &str) -> M {
    M::Sup(base.to_owned(), power.to_owned())
}

pub fn frac(top: Vec<M>, bottom: Vec<M>) -> M {
    M::Frac(top, bottom)
}

pub fn sqrt(inner: Vec<M>) -> M {
    M::Sqrt(inner)
}

/// Width, height above the centre line and height below it.
#[derive(Clone, Copy)]
struct Extent {
    width: f32,
    above: f32,
    below: f32,
}

const SMALL: f32 = 0.72;
const GAP: f32 = 2.5;

fn text_size(painter: &Painter, text: &str, size: f32) -> egui::Vec2 {
    painter
        .layout_no_wrap(text.to_owned(), theme::body(size), Color32::WHITE)
        .size()
}

fn measure_row(painter: &Painter, row: &[M], size: f32) -> Extent {
    let mut extent = Extent {
        width: 0.0,
        above: 0.0,
        below: 0.0,
    };
    for (index, item) in row.iter().enumerate() {
        let item = measure(painter, item, size);
        if index > 0 {
            extent.width += GAP;
        }
        extent.width += item.width;
        extent.above = extent.above.max(item.above);
        extent.below = extent.below.max(item.below);
    }
    extent
}

fn measure(painter: &Painter, item: &M, size: f32) -> Extent {
    match item {
        M::Text(text) => {
            let dimensions = text_size(painter, text, size);
            Extent {
                width: dimensions.x,
                above: dimensions.y * 0.5,
                below: dimensions.y * 0.5,
            }
        }
        M::Sub(base, index) | M::Sup(base, index) => {
            let base = text_size(painter, base, size);
            let small = text_size(painter, index, size * SMALL);
            let shift = size * 0.3;
            let (above, below) = if matches!(item, M::Sub(..)) {
                (base.y * 0.5, (base.y * 0.5).max(shift + small.y * 0.5))
            } else {
                ((base.y * 0.5).max(shift + small.y * 0.5), base.y * 0.5)
            };
            Extent {
                width: base.x + small.x + 1.0,
                above,
                below,
            }
        }
        M::Frac(top, bottom) => {
            let top = measure_row(painter, top, size * 0.94);
            let bottom = measure_row(painter, bottom, size * 0.94);
            Extent {
                width: top.width.max(bottom.width) + 8.0,
                above: top.above + top.below + 3.0,
                below: bottom.above + bottom.below + 3.0,
            }
        }
        M::Sqrt(inner) => {
            let inner = measure_row(painter, inner, size);
            Extent {
                width: inner.width + size * 0.75 + 3.0,
                above: inner.above + 3.0,
                below: inner.below,
            }
        }
    }
}

fn draw_row(painter: &Painter, row: &[M], mut x: f32, y: f32, size: f32, color: Color32) {
    for (index, item) in row.iter().enumerate() {
        if index > 0 {
            x += GAP;
        }
        x += draw(painter, item, x, y, size, color);
    }
}

/// Draws an item with its left edge at `x` and its centre line at `y`. Returns its width.
fn draw(painter: &Painter, item: &M, x: f32, y: f32, size: f32, color: Color32) -> f32 {
    let extent = measure(painter, item, size);
    match item {
        M::Text(text) => {
            painter.text(
                Pos2::new(x, y),
                Align2::LEFT_CENTER,
                text,
                theme::body(size),
                color,
            );
        }
        M::Sub(base, index) | M::Sup(base, index) => {
            let base_width = text_size(painter, base, size).x;
            painter.text(
                Pos2::new(x, y),
                Align2::LEFT_CENTER,
                base,
                theme::body(size),
                color,
            );
            let shift = if matches!(item, M::Sub(..)) {
                size * 0.3
            } else {
                -size * 0.3
            };
            painter.text(
                Pos2::new(x + base_width + 1.0, y + shift),
                Align2::LEFT_CENTER,
                index,
                theme::body(size * SMALL),
                color,
            );
        }
        M::Frac(top, bottom) => {
            let small = size * 0.94;
            let top_extent = measure_row(painter, top, small);
            let bottom_extent = measure_row(painter, bottom, small);
            draw_row(
                painter,
                top,
                x + 0.5 * (extent.width - top_extent.width),
                y - 3.0 - top_extent.below,
                small,
                color,
            );
            draw_row(
                painter,
                bottom,
                x + 0.5 * (extent.width - bottom_extent.width),
                y + 3.0 + bottom_extent.above,
                small,
                color,
            );
            painter.line_segment(
                [Pos2::new(x + 1.0, y), Pos2::new(x + extent.width - 1.0, y)],
                Stroke::new(1.1, color),
            );
        }
        M::Sqrt(inner) => {
            let hook = size * 0.75;
            let top = y - extent.above + 1.0;
            let bottom = y + extent.below - 1.0;
            let points = vec![
                Pos2::new(x, y + size * 0.1),
                Pos2::new(x + hook * 0.28, y),
                Pos2::new(x + hook * 0.55, bottom),
                Pos2::new(x + hook * 0.92, top),
                Pos2::new(x + extent.width, top),
            ];
            painter.add(egui::Shape::line(points, Stroke::new(1.1, color)));
            draw_row(painter, inner, x + hook + 1.0, y, size, color);
        }
    }
    extent.width
}

/// Lays a formula out in the interface and paints it.
pub fn show(ui: &mut Ui, formula: &[M], size: f32, color: Color32) {
    let extent = measure_row(ui.painter(), formula, size);
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(extent.width, extent.above + extent.below + 2.0),
        Sense::hover(),
    );
    if ui.is_rect_visible(rect) {
        draw_row(
            ui.painter(),
            formula,
            rect.left(),
            rect.top() + extent.above + 1.0,
            size,
            color,
        );
    }
}

/// A formula from a line of text, for formulas that are written down as words are: the
/// working of a practice problem. `{above|below}` is a fraction, `V_R1` a letter with a
/// small one after it, `V^2` a power and `√(...)` a square root.
pub fn parse(text: &str) -> Vec<M> {
    let mut items = Vec::new();
    let mut plain = String::new();
    let mut letters = text.chars().peekable();
    while let Some(letter) = letters.next() {
        match letter {
            '{' => {
                let mut inner = String::new();
                let mut depth = 1;
                for next in letters.by_ref() {
                    match next {
                        '{' => depth += 1,
                        '}' => depth -= 1,
                        _ => {}
                    }
                    if depth == 0 {
                        break;
                    }
                    inner.push(next);
                }
                if !plain.is_empty() {
                    items.push(M::Text(std::mem::take(&mut plain)));
                }
                let (above, below) = inner.split_once('|').unwrap_or((inner.as_str(), ""));
                items.push(M::Frac(parse(above), parse(below)));
            }
            '√' if letters.peek() == Some(&'(') => {
                letters.next();
                let mut inner = String::new();
                let mut depth = 1;
                for next in letters.by_ref() {
                    match next {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        _ => {}
                    }
                    if depth == 0 {
                        break;
                    }
                    inner.push(next);
                }
                if !plain.is_empty() {
                    items.push(M::Text(std::mem::take(&mut plain)));
                }
                items.push(M::Sqrt(parse(&inner)));
            }
            '_' | '^' => {
                // What it hangs on is the word just before it; it runs to the next gap.
                let from = plain
                    .char_indices()
                    .rev()
                    .find(|(_, before)| !before.is_alphanumeric())
                    .map_or(0, |(at, before)| at + before.len_utf8());
                let base = plain.split_off(from);
                if !plain.is_empty() {
                    items.push(M::Text(std::mem::take(&mut plain)));
                }
                let mut small = String::new();
                while let Some(next) = letters.peek().copied().filter(|next| next.is_alphanumeric()) {
                    small.push(next);
                    letters.next();
                }
                items.push(if letter == '_' {
                    M::Sub(base, small)
                } else {
                    M::Sup(base, small)
                });
            }
            other => plain.push(other),
        }
    }
    if !plain.is_empty() {
        items.push(M::Text(plain));
    }
    items
}

/// How much room a formula takes: its width, and its height above and below its centre line.
pub fn room(painter: &Painter, formula: &[M], size: f32) -> [f32; 3] {
    let extent = measure_row(painter, formula, size);
    [extent.width, extent.above, extent.below]
}

/// Paints a formula with its left edge at `left` and its centre line at `y`.
pub fn paint(painter: &Painter, formula: &[M], left: f32, y: f32, size: f32, color: Color32) {
    draw_row(painter, formula, left, y, size, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_of_working_is_read_as_a_formula() {
        let formula = parse("I_C = {12 V − 0.2 V|470 Ω} = 25.1 mA");
        assert!(matches!(&formula[0], M::Sub(base, small) if base == "I" && small == "C"));
        assert!(matches!(&formula[1], M::Text(text) if text == " = "));
        assert!(matches!(&formula[2], M::Frac(above, below) if above.len() == 1 && below.len() == 1));
        assert!(matches!(&formula[3], M::Text(text) if text == " = 25.1 mA"));
        // A power hangs on what stands before it, a bracket included.
        let squared = parse("P = {(12 V)^2|R}");
        let M::Frac(above, _) = &squared[1] else {
            panic!("no fraction");
        };
        assert!(matches!(&above[0], M::Text(text) if text == "(12 V)"));
        assert!(matches!(&above[1], M::Sup(base, power) if base.is_empty() && power == "2"));
        // Plain words stay plain.
        assert!(matches!(parse("The diode conducts").as_slice(), [M::Text(text)] if text == "The diode conducts"));
    }
}
