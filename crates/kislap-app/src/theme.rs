//! The look of the application: colours, type and widget style.
//!
//! It follows the owner's other applications (RAMS, VIBE): neutral zinc surfaces, white type,
//! and one accent, used only for what is selected or alive. Colour is otherwise kept for what
//! it means in a circuit: the voltage of a wire, a scope channel, a temperature. Nothing has a
//! border unless the border separates two things, nothing glows unless it gives off light, and
//! labels are written as sentences are, not in capitals.
//!
//! Type is Plus Jakarta Sans for words and JetBrains Mono for numbers, which must line up.

use egui::epaint::Mesh;
use egui::{Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Stroke, TextStyle};
use std::sync::Arc;

/// The drawing area: the darkest surface, so that the circuit is what stands out.
pub const CANVAS: Color32 = Color32::from_rgb(9, 9, 11);
/// Panels around it.
pub const PANEL: Color32 = Color32::from_rgb(17, 17, 19);
/// Things that sit on a panel: tiles, cards, fields.
pub const PANEL_RAISED: Color32 = Color32::from_rgb(28, 28, 31);
pub const PANEL_HOVER: Color32 = Color32::from_rgb(39, 39, 42);
/// A hairline between two surfaces.
pub const BORDER: Color32 = Color32::from_rgb(36, 36, 40);
pub const TEXT: Color32 = Color32::from_rgb(237, 237, 239);
pub const TEXT_DIM: Color32 = Color32::from_rgb(161, 161, 170);
pub const TEXT_FAINT: Color32 = Color32::from_rgb(99, 99, 107);
/// The one accent: the spark. Selection, and the dot of the mark.
pub const GOLD: Color32 = Color32::from_rgb(255, 178, 36);
/// What a tool is about to do: a wire being drawn, a part about to be placed.
pub const BLUE: Color32 = Color32::from_rgb(96, 165, 250);
pub const RED: Color32 = Color32::from_rgb(239, 68, 68);
/// Running and well.
pub const GREEN: Color32 = Color32::from_rgb(16, 185, 129);
pub const ORANGE: Color32 = Color32::from_rgb(249, 115, 22);
/// Lines of schematic symbols.
pub const SYMBOL: Color32 = Color32::from_rgb(212, 212, 216);
pub const GRID_DOT: Color32 = Color32::from_rgb(30, 30, 34);
pub const GRID_DOT_MAJOR: Color32 = Color32::from_rgb(48, 48, 54);
/// Scope channel colours, as on a bench oscilloscope.
pub const CHANNELS: [Color32; 4] = [
    Color32::from_rgb(250, 204, 21),
    Color32::from_rgb(56, 189, 248),
    Color32::from_rgb(244, 114, 182),
    Color32::from_rgb(74, 222, 128),
];

const MEDIUM: &str = "jakarta-medium";
const SEMIBOLD: &str = "jakarta-semibold";
const BOLD: &str = "jakarta-bold";
const MONO_MEDIUM: &str = "mono-medium";

/// Running text.
pub fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

/// Labels and buttons.
pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MEDIUM.into()))
}

/// Headings and names. Sizes given for the condensed face used before are brought down to
/// the width of this one.
pub fn heading(size: f32) -> FontId {
    FontId::new(size * 0.86, FontFamily::Name(SEMIBOLD.into()))
}

pub fn heading_bold(size: f32) -> FontId {
    FontId::new(size * 0.86, FontFamily::Name(BOLD.into()))
}

/// Numbers: every digit is as wide as every other, so readings do not jump about.
pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn mono_medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MONO_MEDIUM.into()))
}

/// A figure with the room of a minus sign in front of it, whether it has one or not:
/// "-1.56 V" and " 1.56 V" then begin at the same place with the same digit, and what
/// follows them stays where it is when the sign comes and goes. A space would not do: a
/// line that begins with one is set as if it did not. So the sign is always written, and
/// is the colour of nothing when the figure has none.
pub fn signed(figure: &str, font: FontId, color: Color32) -> egui::text::LayoutJob {
    let figure = figure.trim_start();
    let (ink, rest) = match figure.strip_prefix('-') {
        Some(rest) => (color, rest),
        None => (Color32::TRANSPARENT, figure),
    };
    let mut job = egui::text::LayoutJob::default();
    job.append("\u{2212}", 0.0, egui::TextFormat::simple(font.clone(), ink));
    job.append(rest, 0.0, egui::TextFormat::simple(font, color));
    job
}

/// The width of the space between words, in ems.
///
/// Plus Jakarta Sans is drawn with a space of 0.17 em. That suits headlines; at the size of a
/// label, with every letter placed on a whole pixel, it comes out as two pixels and the words
/// run together. This is the proportion that text faces use.
const WORD_SPACE: f32 = 0.28;

/// A copy of a font with its word space set to `em`. Only the copy in memory is changed; the
/// file stays as its authors published it.
fn with_word_space(font: &[u8], em: f32) -> Vec<u8> {
    let mut copy = font.to_vec();
    let Ok(face) = ttf_parser::Face::parse(font, 0) else {
        return copy;
    };
    let Some(widths) = face
        .raw_face()
        .table(ttf_parser::Tag::from_bytes(b"hmtx"))
    else {
        return copy;
    };
    // Where the table of widths starts in the file: four bytes for each glyph, width first.
    let start = widths.as_ptr() as usize - font.as_ptr() as usize;
    let own_widths = face.tables().hhea.number_of_metrics;
    let width = (em * f32::from(face.units_per_em())).round() as u16;
    for space in [' ', '\u{a0}'] {
        let Some(glyph) = face.glyph_index(space) else {
            continue;
        };
        // Glyphs past this share the width of the last one, and are left alone.
        if glyph.0 >= own_widths {
            continue;
        }
        let at = start + usize::from(glyph.0) * 4;
        if let Some(bytes) = copy.get_mut(at..at + 2) {
            bytes.copy_from_slice(&width.to_be_bytes());
        }
    }
    copy
}

/// A copy of a font whose figures are all of one width.
///
/// Plus Jakarta Sans draws each figure as wide as it is: a 1 half as wide as a 0. That
/// suits a date in a headline and not a reading that changes, for whenever one of its
/// digits changes, everything written after it moves. The face has a second set of
/// figures for tables, all of one width, which a program asks for with a switch (`tnum`)
/// that egui does not have. Here the ten figures are pointed at that second set, in the
/// copy in memory: the table that says which drawing goes with which character has a
/// range of its own for 0 to 9, and in this face the drawings of the second set follow
/// those of the first, ten further on. A font in which that is not so is left as it is.
fn with_even_figures(font: &[u8]) -> Vec<u8> {
    let mut copy = font.to_vec();
    let Ok(face) = ttf_parser::Face::parse(font, 0) else {
        return copy;
    };
    // The ten that are drawn now, one after the other, and the ten that are named after
    // them as their kind for tables.
    let Some(first) = face.glyph_index('0').map(|glyph| glyph.0) else {
        return copy;
    };
    const FURTHER: u16 = 10;
    let follows = ('0'..='9').zip(first..).all(|(figure, glyph)| {
        let even = ttf_parser::GlyphId(glyph + FURTHER);
        face.glyph_index(figure).is_some_and(|plain| {
            plain.0 == glyph
                && face
                    .glyph_name(plain)
                    .zip(face.glyph_name(even))
                    .is_some_and(|(plain, even)| even.strip_suffix(".tf") == Some(plain))
        })
    });
    if !follows {
        return copy;
    }
    let Some(cmap) = face.raw_face().table(ttf_parser::Tag::from_bytes(b"cmap")) else {
        return copy;
    };
    let base = cmap.as_ptr() as usize - font.as_ptr() as usize;
    let word = |at: usize| font.get(at..at + 2).map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]]));
    let long = |at: usize| font.get(at..at + 4).map(|bytes| u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
    // Every table of the kind that lists ranges of characters (format 4), once each:
    // two records may point at the same one.
    let mut changed: Vec<usize> = Vec::new();
    for record in 0..usize::from(word(base + 2).unwrap_or(0)) {
        let Some(table) = long(base + 4 + 8 * record + 4).map(|offset| base + offset as usize) else {
            continue;
        };
        if word(table) != Some(4) {
            continue;
        }
        let ranges = usize::from(word(table + 6).unwrap_or(0)) / 2;
        let (ends, starts) = (table + 14, table + 16 + 2 * ranges);
        let (shifts, lists) = (starts + 2 * ranges, starts + 4 * ranges);
        for range in 0..ranges {
            let own = word(starts + 2 * range) == Some(u16::from(b'0'))
                && word(ends + 2 * range) == Some(u16::from(b'9'))
                && word(lists + 2 * range) == Some(0);
            let at = shifts + 2 * range;
            if !own || changed.contains(&at) {
                continue;
            }
            // The drawing of a character in such a range is its number plus this shift.
            if let (Some(shift), Some(bytes)) = (word(at), copy.get_mut(at..at + 2)) {
                bytes.copy_from_slice(&shift.wrapping_add(FURTHER).to_be_bytes());
                changed.push(at);
            }
        }
    }
    copy
}

pub fn apply(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let files: [(&str, &'static [u8]); 6] = [
        (
            "jakarta",
            include_bytes!("../../../assets/fonts/PlusJakartaSans-Regular.ttf"),
        ),
        (
            MEDIUM,
            include_bytes!("../../../assets/fonts/PlusJakartaSans-Medium.ttf"),
        ),
        (
            SEMIBOLD,
            include_bytes!("../../../assets/fonts/PlusJakartaSans-SemiBold.ttf"),
        ),
        (
            BOLD,
            include_bytes!("../../../assets/fonts/PlusJakartaSans-Bold.ttf"),
        ),
        (
            "mono",
            include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf"),
        ),
        (
            MONO_MEDIUM,
            include_bytes!("../../../assets/fonts/JetBrainsMono-Medium.ttf"),
        ),
    ];
    for (name, bytes) in files {
        let data = if name.starts_with("jakarta") {
            egui::FontData::from_owned(with_even_figures(&with_word_space(bytes, WORD_SPACE)))
        } else {
            egui::FontData::from_static(bytes)
        };
        fonts.font_data.insert(name.to_owned(), Arc::new(data));
    }
    // Letters a face lacks (Plus Jakarta Sans has no τ or β) come from the mono face, then
    // from the built-in fonts.
    let builtin = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let chain = |first: &str, second: &str| -> Vec<String> {
        let mut chain = vec![first.to_owned(), second.to_owned()];
        chain.extend(builtin.iter().cloned());
        chain
    };
    fonts
        .families
        .insert(FontFamily::Proportional, chain("jakarta", "mono"));
    fonts
        .families
        .insert(FontFamily::Monospace, chain("mono", "jakarta"));
    for name in [MEDIUM, SEMIBOLD, BOLD] {
        fonts
            .families
            .insert(FontFamily::Name(name.into()), chain(name, MONO_MEDIUM));
    }
    fonts.families.insert(
        FontFamily::Name(MONO_MEDIUM.into()),
        chain(MONO_MEDIUM, MEDIUM),
    );
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (TextStyle::Heading, heading(21.0)),
        (TextStyle::Body, body(13.0)),
        (TextStyle::Button, medium(12.5)),
        (TextStyle::Small, body(11.5)),
        (TextStyle::Monospace, mono(12.0)),
    ]
    .into();
    // Everything sits on a four-point grid.
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.interact_size.y = 26.0;
    style.spacing.slider_width = 128.0;
    style.spacing.menu_margin = egui::Margin::same(6);
    // A scroll bar is a slim handle in the gutter beside what it scrolls, shown while the
    // pointer is there; it has no track and covers nothing.
    style.spacing.scroll = egui::style::ScrollStyle {
        bar_width: 6.0,
        floating_width: 3.0,
        bar_inner_margin: 2.0,
        bar_outer_margin: 0.0,
        foreground_color: false,
        dormant_background_opacity: 0.0,
        active_background_opacity: 0.0,
        interact_background_opacity: 0.0,
        dormant_handle_opacity: 0.0,
        active_handle_opacity: 0.7,
        interact_handle_opacity: 1.0,
        ..egui::style::ScrollStyle::floating()
    };
    // Feedback is quick: an interface that eases for a third of a second feels slow.
    style.animation_time = 0.14;

    let visuals = &mut style.visuals;
    *visuals = egui::Visuals::dark();
    visuals.panel_fill = PANEL;
    visuals.window_fill = PANEL_RAISED;
    visuals.extreme_bg_color = CANVAS;
    visuals.faint_bg_color = PANEL_RAISED;
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.menu_corner_radius = CornerRadius::same(10);
    visuals.override_text_color = Some(TEXT);
    visuals.hyperlink_color = TEXT;
    visuals.selection.bg_fill = Color32::from_rgb(63, 63, 70);
    visuals.selection.stroke = Stroke::new(1.0, TEXT);
    visuals.slider_trailing_fill = true;
    visuals.popup_shadow = egui::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };
    visuals.window_shadow = visuals.popup_shadow;

    // Controls are told apart by their surface, not by an outline.
    let radius = CornerRadius::same(7);
    let none = Stroke::NONE;
    visuals.widgets.noninteractive.bg_fill = PANEL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_DIM);
    visuals.widgets.noninteractive.corner_radius = radius;
    visuals.widgets.inactive.bg_fill = PANEL_RAISED;
    visuals.widgets.inactive.weak_bg_fill = PANEL_RAISED;
    visuals.widgets.inactive.bg_stroke = none;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.inactive.corner_radius = radius;
    visuals.widgets.hovered.bg_fill = PANEL_HOVER;
    visuals.widgets.hovered.weak_bg_fill = PANEL_HOVER;
    visuals.widgets.hovered.bg_stroke = none;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.hovered.corner_radius = radius;
    visuals.widgets.hovered.expansion = 0.0;
    visuals.widgets.active.bg_fill = Color32::from_rgb(52, 52, 58);
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(52, 52, 58);
    visuals.widgets.active.bg_stroke = none;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.corner_radius = radius;
    visuals.widgets.active.expansion = 0.0;
    visuals.widgets.open.bg_fill = PANEL_HOVER;
    visuals.widgets.open.weak_bg_fill = PANEL_HOVER;
    visuals.widgets.open.bg_stroke = none;
    visuals.widgets.open.corner_radius = radius;

    ctx.set_style(style);
}

/// A colour let through by `alpha`.
///
/// It is mixed the way a style sheet mixes it, on the values as they are stored, so that ten
/// per cent looks like ten per cent. `Color32::from_rgba_unmultiplied` of this version of egui
/// mixes as light adds up instead, and a faint tint of a light colour then comes out three or
/// four times as strong as the number says.
pub fn with_alpha(color: Color32, alpha: f32) -> Color32 {
    let alpha = alpha.clamp(0.0, 1.0);
    // A `Color32` holds its channels already multiplied by its alpha.
    let scale = |channel: u8| (f32::from(channel) * alpha).round() as u8;
    Color32::from_rgba_premultiplied(
        scale(color.r()),
        scale(color.g()),
        scale(color.b()),
        scale(color.a()),
    )
}

pub fn mix(a: Color32, b: Color32, amount: f32) -> Color32 {
    let amount = amount.clamp(0.0, 1.0);
    let channel =
        |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * amount).round() as u8;
    Color32::from_rgba_premultiplied(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
        channel(a.a(), b.a()),
    )
}

/// Starts fast and settles: the curve for anything that answers the user.
pub fn ease_out(amount: f32) -> f32 {
    let amount = amount.clamp(0.0, 1.0);
    1.0 - (1.0 - amount).powi(3)
}

/// Like [`ease_out`], but goes a little past the end and comes back, as a thing with weight.
pub fn ease_out_back(amount: f32) -> f32 {
    let amount = amount.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.2 * amount * amount * amount + 1.2 * amount * amount
}

/// The light that something gives off: bright at the middle, fading to nothing at the rim.
/// For LEDs and the scope's beam, which really do shine; not for decoration.
pub fn glow(painter: &Painter, center: Pos2, radius: f32, color: Color32, strength: f32) {
    if radius <= 0.5 || strength <= 0.01 {
        return;
    }
    const SPOKES: u32 = 28;
    let mut mesh = Mesh::default();
    let strength = strength.clamp(0.0, 1.0);
    let shade = |alpha: f32| with_alpha(color, alpha * strength);
    mesh.colored_vertex(center, shade(1.0));
    for (ring_radius, ring_color) in [(radius * 0.38, shade(0.35)), (radius, Color32::TRANSPARENT)]
    {
        for spoke in 0..SPOKES {
            let angle = spoke as f32 / SPOKES as f32 * std::f32::consts::TAU;
            mesh.colored_vertex(
                center + egui::vec2(angle.cos(), angle.sin()) * ring_radius,
                ring_color,
            );
        }
    }
    for spoke in 0..SPOKES {
        let next = (spoke + 1) % SPOKES;
        let (inner, inner_next) = (1 + spoke, 1 + next);
        let (outer, outer_next) = (1 + SPOKES + spoke, 1 + SPOKES + next);
        mesh.add_triangle(0, inner, inner_next);
        mesh.add_triangle(inner, outer, outer_next);
        mesh.add_triangle(inner, outer_next, inner_next);
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// The false colours of a thermal camera, from cold (0) to hot (1).
pub fn thermal_color(amount: f32) -> Color32 {
    const STOPS: [(f32, [f32; 3]); 7] = [
        (0.0, [8.0, 6.0, 40.0]),
        (0.18, [70.0, 10.0, 130.0]),
        (0.38, [170.0, 20.0, 120.0]),
        (0.58, [235.0, 70.0, 40.0]),
        (0.76, [255.0, 160.0, 20.0]),
        (0.9, [255.0, 235.0, 90.0]),
        (1.0, [255.0, 255.0, 245.0]),
    ];
    let amount = amount.clamp(0.0, 1.0);
    for pair in STOPS.windows(2) {
        let (start, low) = pair[0];
        let (end, high) = pair[1];
        if amount <= end {
            let part = (amount - start) / (end - start);
            let channel = |index: usize| (low[index] + (high[index] - low[index]) * part) as u8;
            return Color32::from_rgb(channel(0), channel(1), channel(2));
        }
    }
    Color32::WHITE
}

/// Colour of a wire by its voltage: grey at 0 V, amber to red above, sky to blue below.
pub fn voltage_color(volts: f32, scale: f32) -> Color32 {
    let neutral = Color32::from_rgb(113, 113, 122);
    let amount = (volts / scale.max(1e-6)).clamp(-1.0, 1.0);
    if amount >= 0.0 {
        let warm = mix(GOLD, RED, (amount - 0.5).max(0.0) * 2.0);
        mix(neutral, warm, (amount * 2.0).min(1.0))
    } else {
        let cold = mix(
            Color32::from_rgb(56, 189, 248),
            Color32::from_rgb(99, 102, 241),
            (-amount - 0.5).max(0.0) * 2.0,
        );
        mix(neutral, cold, (-amount * 2.0).min(1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_space_is_widened_and_nothing_else() {
        let font: &[u8] = include_bytes!("../../../assets/fonts/PlusJakartaSans-Regular.ttf");
        let before = ttf_parser::Face::parse(font, 0).unwrap();
        let space = before.glyph_index(' ').unwrap();
        let letter = before.glyph_index('n').unwrap();
        assert_eq!(before.glyph_hor_advance(space), Some(170));

        let copy = with_word_space(font, WORD_SPACE);
        let after = ttf_parser::Face::parse(&copy, 0).unwrap();
        assert_eq!(after.glyph_hor_advance(space), Some(280));
        assert_eq!(
            after.glyph_hor_advance(letter),
            before.glyph_hor_advance(letter)
        );
        let changed = font.iter().zip(&copy).filter(|(a, b)| a != b).count();
        assert!(changed <= 4, "{changed} bytes changed");
    }

    #[test]
    fn the_figures_of_the_interface_are_all_of_one_width() {
        let faces: [&[u8]; 4] = [
            include_bytes!("../../../assets/fonts/PlusJakartaSans-Regular.ttf"),
            include_bytes!("../../../assets/fonts/PlusJakartaSans-Medium.ttf"),
            include_bytes!("../../../assets/fonts/PlusJakartaSans-SemiBold.ttf"),
            include_bytes!("../../../assets/fonts/PlusJakartaSans-Bold.ttf"),
        ];
        let widths = |font: &[u8]| -> Vec<u16> {
            let face = ttf_parser::Face::parse(font, 0).unwrap();
            ('0'..='9')
                .map(|figure| face.glyph_hor_advance(face.glyph_index(figure).unwrap()).unwrap())
                .collect()
        };
        for font in faces {
            // As its authors published it, a 1 is about half as wide as a 0.
            let before = widths(font);
            assert!(before[1] * 3 < before[0] * 2, "{before:?}");
            let copy = with_even_figures(font);
            let after = widths(&copy);
            assert!(after.iter().all(|width| *width == after[0]), "{after:?}");
            // Nothing else is touched: the one number that says where the figures are.
            let changed = font.iter().zip(&copy).filter(|(a, b)| a != b).count();
            assert!((1..=2).contains(&changed), "{changed} bytes changed");
            let letter = |font: &[u8]| {
                let face = ttf_parser::Face::parse(font, 0).unwrap();
                face.glyph_hor_advance(face.glyph_index('n').unwrap())
            };
            assert_eq!(letter(font), letter(&copy));
        }
        // A face that has no second set of figures is left as it is.
        let mono: &[u8] = include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf");
        assert_eq!(with_even_figures(mono), mono);
    }
}
