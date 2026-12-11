//! The panel on the right: the values of the selected part, what it is doing right now, and the
//! formulas that explain it with the circuit's own numbers filled in.

use crate::app::App;
use crate::bands::{band_meanings, band_value, bands, e12_at_least, BAND_COLORS};
use crate::doc::{PartId, PartKind, Thermal, WaveShape, AMBIENT_C};
use crate::library;
use crate::icons::{self, Icon};
use crate::mathfmt::{self, frac, sqrt, sub, sup, t, M};
use crate::netlist::Issue;
use crate::symbols::{self, PartLive, PartStyle};
use crate::theme;
use egui::{Color32, DragValue, Frame, Margin, RichText, Sense, Stroke, Ui};
use kislap_sim::{format_percent, format_reading, format_si, parse_si, VT};
use std::f64::consts::TAU;

/// The heading of a part of the panel, with the icon that goes with it.
fn section(ui: &mut Ui, title: &str) {
    let icon = match title {
        "Values" => Some(Icon::Sliders),
        "Right now" => Some(Icon::Pulse),
        "Formulas" => Some(Icon::Formula),
        "To check" => Some(Icon::Hint),
        _ => None,
    };
    section_with(ui, icon, title);
}

/// The names a lesson calls the parts of the panel by. Each is a heading and what stands
/// under it, down to the next heading.
pub(crate) const PANEL_PARTS: [&str; 13] = [
    "now", "values", "which", "formulas", "its-program", "its-sketch", "it-says", "its-legs", "uploading", "holds", "software", "how", "to-check",
];

/// The name of a part of the panel, from its heading.
fn part_name(title: &str) -> Option<&'static str> {
    Some(match title {
        "Right now" => "now",
        "Values" => "values",
        "Which one" => "which",
        "Formulas" => "formulas",
        "Its program" => "its-program",
        "Its sketch" => "its-sketch",
        "What it says" => "it-says",
        "Its legs" => "its-legs",
        "Upload" => "uploading",
        "What is in it" => "holds",
        "MPLAB IPE" | "mikroProg Suite for PIC" => "software",
        "How it works" => "how",
        "To check" => "to-check",
        _ => return None,
    })
}

/// A part of the panel that has begun and not ended yet: its name, its corner, its width,
/// whether it is in sight, and the frame it was drawn in.
type Open = (&'static str, egui::Pos2, f32, bool, u64);

fn open_id() -> egui::Id {
    egui::Id::new("part of the panel open")
}

/// Ends the part of the panel that is open, at `foot`, and notes where it was.
fn close_part(ctx: &egui::Context, foot: f32) {
    let open: Option<Open> = ctx.data(|data| data.get_temp(open_id()));
    let Some((name, corner, wide, in_sight, frame)) = open else {
        return;
    };
    ctx.data_mut(|data| data.remove::<Open>(open_id()));
    if frame != ctx.cumulative_pass_nr() {
        return;
    }
    // A long part is lit at its head: a light as tall as the panel says nothing.
    let high = (foot - corner.y).clamp(44.0, 250.0);
    let place = egui::Rect::from_min_size(corner, egui::vec2(wide, high));
    ctx.data_mut(|data| data.insert_temp(egui::Id::new(("part of the panel", name)), (place, in_sight, frame)));
}

/// Notes where a part of the panel begins, by the name a lesson calls it: its readings, its
/// values, its formulas, the program of a board. A lesson puts its light there when its
/// words are about that part, and when the part is scrolled out of sight and wanted, it is
/// brought into sight, its heading at the top. Every heading ends the part before it.
fn note_part(ui: &Ui, title: &str, heading: egui::Pos2) {
    close_part(ui.ctx(), heading.y - 10.0);
    let Some(name) = part_name(title) else {
        return;
    };
    // What scrolls is drawn a little past what can be seen, so that nothing is cut at the
    // very edge: what can be seen begins that much inside.
    let margin = ui.visuals().clip_rect_margin;
    let clip = ui.clip_rect();
    let corner = heading - egui::vec2(6.0, 4.0);
    let wide = ui.available_width() + 8.0;
    // In sight: its heading is, with room under it for the first of what it holds. This is
    // the one rule there is. A second one, a little stricter, once stood where the bench
    // reads these notes: a heading that lay between the two was neither brought into sight
    // nor counted as seen, and the light of a lesson stayed on the whole panel.
    let in_sight = corner.y >= clip.top() + margin - 2.0 && corner.y + 70.0 <= clip.bottom() - margin;
    let wanted: Option<String> = ui.ctx().data(|data| data.get_temp(egui::Id::new("part of the panel wanted")));
    if wanted.as_deref() == Some(name) && !in_sight {
        ui.scroll_to_rect(
            egui::Rect::from_min_size(corner - egui::vec2(0.0, 8.0), egui::vec2(wide, 210.0)),
            Some(egui::Align::TOP),
        );
    }
    let open: Open = (name, corner, wide, in_sight, ui.ctx().cumulative_pass_nr());
    ui.ctx().data_mut(|data| data.insert_temp(open_id(), open));
}

/// The parts of the panel that were drawn in this frame: what each is called, where it is,
/// and whether it can be seen. Asked for when the panel is done: it ends the last part.
pub(crate) fn parts_noted(ctx: &egui::Context) -> Vec<(&'static str, egui::Rect, bool)> {
    close_part(ctx, f32::INFINITY);
    let frame = ctx.cumulative_pass_nr();
    PANEL_PARTS
        .into_iter()
        .filter_map(|name| {
            let noted: Option<(egui::Rect, bool, u64)> =
                ctx.data(|data| data.get_temp(egui::Id::new(("part of the panel", name))));
            noted.filter(|(_, _, when)| *when == frame).map(|(place, in_sight, _)| (name, place, in_sight))
        })
        .collect()
}

/// A heading with the icon it is given.
pub(crate) fn section_with(ui: &mut Ui, icon: Option<Icon>, title: &str) {
    ui.add_space(12.0);
    let heading = ui.cursor().min;
    note_part(ui, title, heading);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if let Some(icon) = icon {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), Sense::hover());
            icons::paint(ui.painter(), rect, icon, theme::TEXT_DIM);
        }
        ui.label(
            RichText::new(title)
                .font(theme::medium(12.5))
                .color(theme::TEXT_DIM),
        );
    });
    ui.add_space(2.0);
}

/// Running text. The lines are set a little apart, so that a paragraph reads as one.
fn paragraph(ui: &mut Ui, text: impl Into<String>, color: Color32) {
    ui.label(
        RichText::new(text.into())
            .font(theme::body(12.5))
            .line_height(Some(18.0))
            .color(color),
    );
}

pub(crate) fn note(ui: &mut Ui, text: impl Into<String>) {
    paragraph(ui, text, theme::TEXT);
}

pub(crate) fn faint(ui: &mut Ui, text: impl Into<String>) {
    ui.label(
        RichText::new(text.into())
            .font(theme::body(12.0))
            .line_height(Some(17.0))
            .color(theme::TEXT_DIM),
    );
}

/// A space as wide as a point: what a number of three whole digits is given in front of
/// it, in a sentence about the circuit as it runs. See [`evened`].
const ROOM_OF_A_POINT: char = '\u{2008}';

/// A sentence in which every reading takes the same room whatever it reads. A reading
/// has three digits, and all figures are of one width, so "9.99", "10.0" and "99.9" are
/// as wide as one another; "100" is not, for it has no point. Here it is given the room
/// of one, in front of it, so that a reading on its way past a hundred does not shake
/// what is written after it, nor send the last word of its line to the next and back.
/// Three digits that belong to a name, as in "R100", are left as they are.
pub(crate) fn evened(text: &str) -> String {
    let letters: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 8);
    let mut at = 0;
    while at < letters.len() {
        let digits = letters[at..].iter().take_while(|letter| letter.is_ascii_digit()).count();
        if digits == 0 {
            out.push(letters[at]);
            at += 1;
            continue;
        }
        let before = at.checked_sub(1).map(|index| letters[index]);
        let after = letters.get(at + digits).copied();
        // A number by itself: nothing but a space or a sign in front of it, and no
        // point or further digit after it.
        let alone = before.is_none_or(|letter| matches!(letter, ' ' | '(' | '-' | '\u{2212}' | ROOM_OF_A_SIGN))
            && !after.is_some_and(|letter| letter == '.' || (letter == ',' && letters.get(at + digits + 1).is_some_and(char::is_ascii_digit)));
        let in_number = before.is_some_and(|letter| letter == '.' || letter == '\u{a0}');
        if digits == 3 && alone && !in_number {
            // In front of its sign, or of the room of one, when it has that.
            match out.pop() {
                Some(sign @ ('-' | '\u{2212}' | ROOM_OF_A_SIGN)) => {
                    out.push(ROOM_OF_A_POINT);
                    out.push(sign);
                }
                Some(other) => {
                    out.push(other);
                    out.push(ROOM_OF_A_POINT);
                }
                None => out.push(ROOM_OF_A_POINT),
            }
        }
        out.extend(&letters[at..at + digits]);
        at += digits;
    }
    out
}

/// A space as wide as a figure, and so as a minus sign to within a hair: what a reading
/// that was below nought a moment ago is given in front of it while it is not. See
/// [`settled`].
const ROOM_OF_A_SIGN: char = '\u{2007}';

/// The units a reading is written in. Before one of them may stand a letter that means so
/// many of it.
const UNITS: [&str; 12] = ["Vpp", "Hz", "V", "A", "W", "Ω", "F", "H", "C", "J", "s", "%"];
const MANY: [(char, f64); 8] = [('p', 1e-12), ('n', 1e-9), ('µ', 1e-6), ('m', 1e-3), ('k', 1e3), ('M', 1e6), ('G', 1e9), ('T', 1e12)];

/// For how long a reading keeps the letter in front of its unit after it has become too
/// small for it, and the room of its sign after it was last below nought, in seconds.
const LETTER_KEPT: f64 = 3.0;

/// What is remembered of one reading of a sentence from one writing to the next.
#[derive(Clone, Copy, Default)]
struct Kept {
    /// How many of its unit the letter in front of the unit stands for; and when the
    /// reading last had that letter by itself.
    many: Option<f64>,
    own: f64,
    /// When it was last below nought.
    below: Option<f64>,
    /// What it read the last time, and whether it has ever read anything else: a value
    /// that is part of the sentence, as the rating of a resistor is, never has.
    read: Option<f64>,
    moves: bool,
    /// Of a share in whole per cent, as "87 %" is: how many figures it lately had, and
    /// when it last had so many.
    figures: usize,
    wide: f64,
}

/// What a unit as it is written is made of: how many of the unit its first letter means,
/// that letter, and the unit. Nothing for letters that are no unit of a reading.
fn unit_of(written: &str) -> Option<(f64, Option<char>, &'static str)> {
    if let Some(unit) = UNITS.iter().find(|unit| **unit == written) {
        return Some((1.0, None, unit));
    }
    let letter = written.chars().next()?;
    let (_, many) = MANY.iter().find(|(known, _)| *known == letter)?;
    let unit = UNITS.iter().find(|unit| **unit == &written[letter.len_utf8()..])?;
    Some((*many, Some(letter), unit))
}

/// A sentence whose readings take the same room whatever they read. In a circuit that
/// swings, a current is 1.20 mA at one moment, 850 µA at the next and nothing at all
/// after that: written so, the sentence is another width every time, and what is written
/// after the reading shakes. Here a reading that has become smaller keeps its unit for a
/// while, "0.85 mA" and "0.00 mA", and takes the smaller one only when it has stayed
/// small; one that has grown past its unit takes the larger at once, for it could not be
/// written in as little room. A reading of three whole digits is given the room of the
/// point it lacks, one that was below nought a moment ago keeps the room of its sign, and
/// a share in whole per cent the room of the figures it had a moment ago.
/// What a sentence says once and for all, the value of a part, is left as it is. What is
/// remembered of each reading, in the order they stand in the sentence, is in `kept`.
fn settled(text: &str, kept: &mut Vec<Kept>, clock: f64) -> String {
    let letters: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 8);
    let mut at = 0;
    let mut reading = 0;
    while at < letters.len() {
        let before = at.checked_sub(1).map(|index| letters[index]);
        let begins = letters[at].is_ascii_digit()
            && !before.is_some_and(|letter| letter.is_alphanumeric() || matches!(letter, '.' | ',' | '\u{a0}'));
        if !begins {
            out.push(letters[at]);
            at += 1;
            continue;
        }
        // The number: digits, and digits after a point.
        let digits = |from: usize| letters[from..].iter().take_while(|letter| letter.is_ascii_digit()).count();
        let mut end = at + digits(at);
        if letters.get(end) == Some(&'.') && letters.get(end + 1).is_some_and(char::is_ascii_digit) {
            end += 1 + digits(end + 1);
        }
        let mut number: String = letters[at..end].iter().collect();
        // Its unit, after one space: letters, or the sign for per cent.
        let from = (end + 1).min(letters.len());
        let to = match letters.get(from) {
            Some('%') => from + 1,
            _ => from + letters[from..].iter().take_while(|letter| letter.is_alphabetic()).count(),
        };
        let unit: String = letters[from..to].iter().collect();
        let known = (letters.get(end) == Some(&' ')).then(|| unit_of(&unit)).flatten();
        let (Some((many, _, unit)), Ok(size)) = (known, number.parse::<f64>()) else {
            out.push_str(&number);
            at = end;
            continue;
        };
        if kept.len() <= reading {
            kept.resize(reading + 1, Kept::default());
        }
        let slot = &mut kept[reading];
        reading += 1;
        let value = size * many;
        if slot.read.is_some_and(|was| was != value) {
            slot.moves = true;
        }
        slot.read = Some(value);
        // The letter it is written with: its own, or the one it has been keeping.
        let mut with = many;
        match slot.many {
            Some(_) if clock - slot.own > LETTER_KEPT || clock < slot.own => {
                // Small, or nothing, for long enough: as it is written from now on.
                slot.many = (value != 0.0).then_some(many);
                slot.own = clock;
            }
            Some(was) if value == 0.0 || many < was * (1.0 - 1e-9) => {
                with = was;
                let part = value / was;
                number = match part {
                    most if most >= 99.95 => format!("{part:.0}"),
                    some if some >= 9.995 => format!("{part:.1}"),
                    _ => format!("{part:.2}"),
                };
            }
            // Its own letter, or grown past the one it had: that one from now on.
            _ if value != 0.0 => {
                slot.many = Some(many);
                slot.own = clock;
            }
            _ => {}
        }
        // Below nought it has its sign; not long after, the room of one. And in front of
        // that, where it has three whole digits and no point, the room of a point.
        let sign = match out.chars().last() {
            Some(sign @ ('-' | '\u{2212}')) => {
                out.pop();
                slot.below = Some(clock);
                Some(sign)
            }
            _ => slot.below.is_some_and(|when| clock - when <= LETTER_KEPT && clock >= when).then_some(ROOM_OF_A_SIGN),
        };
        // A share in whole per cent keeps the room of the figures it lately had: "99 %"
        // stands where "100 %" stood, and "9 %" where "10 %" did, for as long as a letter
        // is kept. One that hovers about a hundred would otherwise send the last word of
        // its line to the next and back. (Every other reading has three figures whatever
        // it reads, and the value of a part is no reading.)
        let mut lacks = 0;
        if unit != "%" || number.contains('.') {
            slot.figures = 0;
        } else if number.len() >= slot.figures || clock - slot.wide > LETTER_KEPT || clock < slot.wide {
            slot.figures = number.len();
            slot.wide = clock;
        } else {
            lacks = slot.figures - number.len();
        }
        if slot.moves && number.len() + lacks == 3 && !number.contains('.') {
            out.push(ROOM_OF_A_POINT);
        }
        out.extend(std::iter::repeat_n(ROOM_OF_A_SIGN, lacks));
        out.extend(sign);
        out.push_str(&number);
        out.push(' ');
        out.push_str(&unit_text(with, unit));
        at = to;
    }
    out
}

/// A unit with the letter that means so many of it in front.
fn unit_text(many: f64, unit: &str) -> String {
    match MANY.iter().find(|(_, known)| (known / many - 1.0).abs() < 1e-9) {
        Some((letter, _)) => format!("{letter}{unit}"),
        None => unit.to_owned(),
    }
}

/// How often a sentence that changes all the time is written anew, in seconds.
const WRITTEN_EVERY: f64 = 0.25;

/// A sentence about the circuit as it runs: as it was last written and when, what it
/// would have said a frame ago, when that was, and how restless it has lately been.
#[derive(Clone, Default)]
struct Written {
    text: String,
    at: f64,
    /// What the sentence was a frame ago, as a number that is another for other words.
    last: u64,
    seen: f64,
    /// About how many times it changed in the last sixth of a second.
    restless: f32,
    /// What is remembered of each of its readings, and which sentence they are the
    /// readings of: another sentence begins with nothing remembered.
    kept: Vec<Kept>,
    kind: u64,
}

/// A sentence whose figures are those of the circuit as it runs. Where they change now
/// and then, as in a circuit that blinks, it says what is so at every moment. Where they
/// change all the time it cannot be read if it is written anew sixty times a second, and
/// in a circuit that swings, where a transistor is cut off in one frame and saturated in
/// the next, it would say something else every time: there it is written anew four times
/// a second, which a reader can follow. And because other figures can need a line more or
/// less, it keeps the height of its longest for a while ([`kept_height`]), so that what
/// stands under it stays where it is.
pub(crate) fn live_text(ui: &mut Ui, text: String, font: egui::FontId, line_height: Option<f32>, color: Color32) {
    let id = ui.auto_id_with("a sentence of the moment");
    let clock = ui.input(|input| input.time);
    let shown = ui.data_mut(|data| {
        let written = data.get_temp_mut_or_default::<Written>(id);
        // Each reading in the unit it has been in, and in as much room as before.
        let kind = egui::util::hash(crate::doing::kind_of(&text));
        if kind != written.kind {
            written.kind = kind;
            written.kept.clear();
        }
        let text = settled(&text, &mut written.kept, clock);
        let now = egui::util::hash(&text);
        let passed = (clock - written.seen).clamp(0.0, 1.0) as f32;
        written.restless *= (-passed / 0.15).exp();
        if now != written.last {
            written.restless += 1.0;
        }
        written.last = now;
        written.seen = clock;
        let waits = written.restless > 2.5 && clock - written.at < WRITTEN_EVERY && clock >= written.at;
        if written.text.is_empty() || !waits {
            written.text = text;
            written.at = clock;
        }
        written.text.clone()
    });
    let least = kept_height(ui, id, None, clock);
    let mut tall = 0.0;
    // The room it keeps is its own, as if its words filled it: space added under it
    // would be a thing of its own, with the gap that goes between two things.
    ui.vertical(|ui| {
        ui.set_min_height(least);
        tall = ui
            .label(RichText::new(shown).font(font).line_height(line_height).color(color))
            .rect
            .height();
    });
    kept_height(ui, id, Some(tall), clock);
}

/// [`note`] for a sentence with figures of the circuit as it runs: see [`live_text`].
pub(crate) fn live_note(ui: &mut Ui, text: impl Into<String>) {
    live_text(ui, text.into(), theme::body(12.5), Some(18.0), theme::TEXT);
}

/// [`faint`] for such a sentence.
pub(crate) fn live_faint(ui: &mut Ui, text: impl Into<String>) {
    live_text(ui, text.into(), theme::body(12.0), Some(17.0), theme::TEXT_DIM);
}

/// One step of getting started: a picture of the tool, what to do and how.
fn step(ui: &mut Ui, icon: Icon, title: &str, words: &str) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(32.0, 32.0), Sense::hover());
        ui.painter().rect_filled(rect, 9.0, theme::PANEL_RAISED);
        icons::paint(ui.painter(), rect.shrink(9.0), icon, theme::TEXT);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(
                RichText::new(title)
                    .font(theme::medium(13.0))
                    .color(Color32::WHITE),
            );
            faint(ui, words);
        });
    });
    ui.add_space(10.0);
}

/// The keys worth knowing, drawn as keys.
fn keys(ui: &mut Ui) {
    section(ui, "Keys");
    for (key, action) in [
        ("Space", "run or pause"),
        ("W", "draw wires"),
        ("P", "scope probe"),
        ("R X", "rotate, mirror"),
        ("Del", "delete"),
        ("F", "show everything"),
        ("1 2 3", "schematic, 3D, thermal"),
        ("Ctrl+Z", "undo"),
    ] {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for piece in key.split(' ') {
                icons::keycap(ui, piece);
            }
            ui.add_space(4.0);
            faint(ui, action);
        });
    }
}

/// Figures side by side, each under the word for what it is.
fn figures(ui: &mut Ui, items: &[(&str, String, &str, Color32)]) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), Sense::hover());
    let width = rect.width() / items.len().max(3) as f32;
    for (index, (label, value, tip, color)) in items.iter().enumerate() {
        let cell = egui::Rect::from_min_size(
            egui::pos2(rect.left() + width * index as f32, rect.top()),
            egui::vec2(width, rect.height()),
        );
        let painter = ui.painter();
        painter.text(
            cell.left_top() + egui::vec2(0.0, 1.0),
            egui::Align2::LEFT_TOP,
            *label,
            theme::body(11.5),
            theme::TEXT_DIM,
        );
        // A minus sign hangs to the left of its figure: a reading that goes from one side
        // of nought to the other, as every one does in alternating current, then keeps
        // its digits where they are.
        let negative = value.trim_start().starts_with('-');
        let figure = value.replacen('-', "", 1);
        let at = cell.left_top() + egui::vec2(0.0, 18.0);
        painter.text(at, egui::Align2::LEFT_TOP, figure, theme::mono_medium(14.5), *color);
        if negative {
            painter.text(at - egui::vec2(1.0, 0.0), egui::Align2::RIGHT_TOP, "\u{2212}", theme::mono_medium(14.5), *color);
        }
        ui.interact(cell, ui.id().with(("figure", index)), Sense::hover())
            .on_hover_text(*tip);
    }
}

/// The kinds a part comes in, to choose from: the one it is, with what sets it apart, and
/// under it, when it is opened, all of them. Gives back the place of a kind that was chosen.
fn kinds_picker(ui: &mut Ui, open: &mut bool, title: &str, kinds: &[crate::variety::Kind], chosen: usize) -> Option<usize> {
    let mut picked = None;
    section_with(ui, Some(Icon::Sliders), "Which one");
    let now = &kinds[chosen.min(kinds.len() - 1)];
    let wide = ui.available_width();
    let inner = wide - 24.0;
    let name = ui.painter().layout_no_wrap(now.name.clone(), theme::heading_bold(15.0), Color32::WHITE);
    let about = ui.painter().layout(now.about.clone(), theme::body(12.0), theme::TEXT_DIM, inner);
    let count = ui.painter().layout_no_wrap(
        format!("{title}  ·  {} to choose from", kinds.len()),
        theme::medium(11.0),
        theme::GOLD,
    );
    let high = 12.0 + count.size().y + 5.0 + name.size().y + if now.about.is_empty() { 0.0 } else { 4.0 + about.size().y } + 12.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(wide, high), Sense::click());
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        ui.painter().rect_filled(rect, 10.0, theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover));
        ui.painter().rect_stroke(
            rect,
            10.0,
            egui::Stroke::new(1.0, theme::with_alpha(theme::GOLD, if *open { 0.55 } else { 0.22 })),
            egui::StrokeKind::Inside,
        );
        let mut at = rect.left_top() + egui::vec2(12.0, 12.0);
        ui.painter().galley(at, count.clone(), theme::GOLD);
        // A chevron: down while shut, up while open.
        let tip = egui::Pos2::new(rect.right() - 18.0, at.y + 0.5 * count.size().y);
        let lift = if *open { -2.5 } else { 2.5 };
        ui.painter().line_segment([tip + egui::vec2(-4.5, -lift), tip + egui::vec2(0.0, lift)], egui::Stroke::new(1.6, theme::TEXT_DIM));
        ui.painter().line_segment([tip + egui::vec2(4.5, -lift), tip + egui::vec2(0.0, lift)], egui::Stroke::new(1.6, theme::TEXT_DIM));
        at.y += count.size().y + 5.0;
        ui.painter().galley(at, name.clone(), Color32::WHITE);
        at.y += name.size().y + 4.0;
        if !now.about.is_empty() {
            ui.painter().galley(at, about, theme::TEXT_DIM);
        }
    }
    if response.on_hover_text("Choose another kind of this part").clicked() {
        *open = !*open;
    }
    if *open {
        ui.add_space(4.0);
        // The list has a height of its own inside the panel, which scrolls too: without
        // being told so it is given the least a list may have, one row.
        egui::ScrollArea::vertical()
            .id_salt("kinds of the part")
            .max_height(264.0)
            .min_scrolled_height(264.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                crate::scroll::inside(ui);
                ui.spacing_mut().item_spacing.y = 2.0;
                for (place, kind) in kinds.iter().enumerate() {
                    let wide = ui.available_width() - 6.0;
                    let name = ui.painter().layout_no_wrap(kind.name.clone(), theme::medium(12.5), Color32::WHITE);
                    let about = ui.painter().layout(kind.about.clone(), theme::body(11.5), theme::TEXT_DIM, wide - 34.0);
                    let high = 7.0 + name.size().y + if kind.about.is_empty() { 0.0 } else { 2.0 + about.size().y } + 7.0;
                    let (row, response) = ui.allocate_exact_size(egui::vec2(wide, high), Sense::click());
                    if ui.is_rect_visible(row) {
                        let is = place == chosen;
                        let hover = ui.ctx().animate_bool(response.id, response.hovered());
                        if is || hover > 0.0 {
                            ui.painter().rect_filled(row, 8.0, theme::mix(theme::PANEL, theme::PANEL_RAISED, if is { 1.0 } else { hover }));
                        }
                        let dot = egui::Pos2::new(row.left() + 13.0, row.top() + 7.0 + 0.5 * name.size().y);
                        ui.painter().circle_stroke(dot, 4.5, egui::Stroke::new(1.2, if is { theme::GOLD } else { theme::TEXT_FAINT }));
                        if is {
                            ui.painter().circle_filled(dot, 2.4, theme::GOLD);
                        }
                        let at = row.left_top() + egui::vec2(26.0, 7.0);
                        ui.painter().galley(at, name.clone(), Color32::WHITE);
                        if !kind.about.is_empty() {
                            ui.painter().galley(at + egui::vec2(0.0, name.size().y + 2.0), about, theme::TEXT_DIM);
                        }
                    }
                    if response.clicked() && place != chosen {
                        picked = Some(place);
                    }
                }
            });
    }
    ui.add_space(4.0);
    picked
}

/// What a part of the library is for and what it withstands, under its values.
fn part_facts(ui: &mut Ui, kind: &PartKind) {
    let (about, limits, case) = match kind {
        PartKind::Diode { part } => {
            let spec = library::diode(part);
            (
                spec.about,
                format!(
                    "Carries {}, blocks {} in reverse.",
                    format_si(spec.amps, "A"),
                    format_si(spec.volts, "V")
                ),
                spec.case,
            )
        }
        PartKind::Npn { part } | PartKind::Pnp { part } => {
            let spec = library::transistor(part, matches!(kind, PartKind::Npn { .. }));
            (
                spec.about,
                format!(
                    "Gain about {:.0}. Up to {} and {}.",
                    spec.gain,
                    format_si(spec.amps, "A"),
                    format_si(spec.volts, "V")
                ),
                spec.case,
            )
        }
        PartKind::Nmos { part } | PartKind::Pmos { part } => {
            let spec = library::mosfet(part, matches!(kind, PartKind::Nmos { .. }));
            (
                spec.about,
                format!(
                    "Starts to turn on above {} at its gate, and is fully on, {}, with {} \
                     there. Up to {} and {}.",
                    format_si(spec.threshold, "V"),
                    format_si(spec.on_ohms, "Ω"),
                    format_si(spec.on_gate, "V"),
                    format_si(spec.amps, "A"),
                    format_si(spec.volts, "V")
                ),
                spec.case,
            )
        }
        PartKind::OpAmp { model } => {
            let values = model.model();
            ui.add_space(4.0);
            faint(ui, model.about());
            faint(
                ui,
                format!(
                    "Amplifies up to {} at a gain of 1; its output moves {} a microsecond at most.",
                    format_si(values.gbw, "Hz"),
                    format_si(values.slew * 1e-6, "V")
                ),
            );
            return;
        }
        _ => return,
    };
    ui.add_space(4.0);
    faint(ui, about);
    faint(ui, format!("{limits} Case: {}.", case.name()));
}

/// A resistor drawn with its bands, with what each band says written under it.
fn band_picture(ui: &mut Ui, ohms: f64) {
    let code = bands(ohms);
    let says = band_meanings(code);
    ui.add_space(4.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 50.0), Sense::hover());
    let painter = ui.painter();
    let body = egui::Rect::from_center_size(
        egui::pos2(rect.center().x, rect.top() + 14.0),
        egui::vec2((rect.width() - 44.0).min(210.0), 26.0),
    );
    // The two legs, then the body over them: the tan of a carbon-film resistor.
    painter.line_segment(
        [
            egui::pos2(rect.left(), body.center().y),
            egui::pos2(rect.right(), body.center().y),
        ],
        Stroke::new(2.0, Color32::from_rgb(161, 161, 170)),
    );
    painter.rect_filled(body, 11.0, Color32::from_rgb(216, 192, 152));
    // The bands are read from the end they crowd towards; the last stands apart.
    for ((&band, place), say) in code.iter().zip([0.16, 0.32, 0.48, 0.84]).zip(&says) {
        let x = (body.left() + body.width() * place).round();
        let strip = egui::Rect::from_min_max(
            egui::pos2(x - 5.0, body.top()),
            egui::pos2(x + 5.0, body.bottom()),
        );
        let [r, g, b] = BAND_COLORS[band].1;
        painter.rect_filled(strip, 0.0, Color32::from_rgb(r, g, b));
        painter.text(
            egui::pos2(x, body.bottom() + 7.0),
            egui::Align2::CENTER_TOP,
            say,
            theme::mono_medium(11.0),
            theme::TEXT,
        );
    }
    let names: Vec<&str> = code.iter().map(|&band| BAND_COLORS[band].0).collect();
    let mut first = names[0].to_owned();
    first[..1].make_ascii_uppercase();
    let value = band_value(code);
    let exact = (value / ohms - 1.0).abs() < 0.005;
    faint(
        ui,
        format!(
            "{first} {}, {} {}, {} {}: {}{}. The {} band says how far off it may be.",
            says[0],
            names[1],
            says[1],
            names[2],
            says[2],
            format_si(value, "Ω"),
            if exact { "" } else { ", the nearest that two digits can come" },
            names[3],
        ),
    );
}

/// What a part is doing: its voltage, current and heat; for a part with more than two legs,
/// the voltage at each leg and the current into it.
fn readings(ui: &mut Ui, kind: &PartKind, live: &PartLive) {
    use crate::reading::How;
    // What a meter on the part shows: as it is in this instant where that can be
    // followed, and its mean or its RMS where the circuit is somewhere else in every frame.
    let read = &live.read;
    let heat = kind.thermal().map(|_| {
        (
            "Heat",
            format_reading(read.watts as f64, "W"),
            "The power this part turns into heat.",
            if live.stressed {
                theme::ORANGE
            } else {
                Color32::WHITE
            },
        )
    });
    let pins = kind.pins();
    if pins.len() == 2 {
        let mut items = vec![
            (
                match read.volts_how {
                    How::Now => "Voltage",
                    How::Mean => "Voltage, mean",
                    How::Rms => "Voltage, RMS",
                },
                format_reading(read.volts as f64, "V"),
                match read.volts_how {
                    How::Now => "Across the part: how far apart its two ends are.",
                    How::Mean => "Across the part, on average. The circuit changes faster than a figure can follow: this is the mean of the last moments, which is what a meter on it shows.",
                    How::Rms => "Across the part, as RMS: the steady voltage that would heat a resistor as much. It swings both ways faster than a figure can follow, and this is what a meter set to AC shows.",
                },
                Color32::WHITE,
            ),
            (
                match read.amps_how {
                    How::Now => "Current",
                    How::Mean => "Current, mean",
                    How::Rms => "Current, RMS",
                },
                format_reading(read.amps as f64, "A"),
                match read.amps_how {
                    How::Now => "Through the part.",
                    How::Mean => "Through the part, on average. The circuit changes faster than a figure can follow: this is the mean of the last moments, which is what a meter in line with it shows.",
                    How::Rms => "Through the part, as RMS: the steady current that would heat a resistor as much. It goes both ways faster than a figure can follow, and this is what a meter set to AC shows.",
                },
                Color32::WHITE,
            ),
        ];
        items.extend(heat);
        figures(ui, &items);
        return;
    }
    egui::Grid::new("legs")
        .num_columns(3)
        .min_col_width(72.0)
        .spacing([10.0, 4.0])
        .show(ui, |ui| {
            // Where the circuit is somewhere else in every frame, what a meter at each
            // leg shows: the mean of the last moments.
            let headings = if read.averaged {
                ["Leg", "Mean voltage", "Mean current"]
            } else {
                ["Leg", "Voltage", "Current in"]
            };
            for heading in headings {
                ui.label(
                    RichText::new(heading)
                        .font(theme::body(11.5))
                        .color(theme::TEXT_DIM),
                )
                .on_hover_text(if read.averaged {
                    "The circuit changes faster than a figure can follow: these are the means of the last moments, which is what a meter shows. Current is counted into the leg."
                } else {
                    "As it is in this instant. Current is counted into the leg."
                });
            }
            ui.end_row();
            for (index, pin) in pins.iter().enumerate().take(crate::symbols::LEGS) {
                ui.label(RichText::new(pin.name).font(theme::medium(12.5)).color(theme::TEXT));
                for value in [
                    format_reading(read.leg_volts[index] as f64, "V"),
                    format_reading(read.leg_amps[index] as f64, "A"),
                ] {
                    // Room for a minus sign is kept in front of every figure, so that
                    // its digits stay where they are when the sign comes and goes.
                    ui.label(theme::signed(&value, theme::mono_medium(12.5), Color32::WHITE));
                }
                ui.end_row();
            }
        });
    if let Some(heat) = heat {
        ui.add_space(4.0);
        figures(ui, &[heat]);
    }
}

/// For how long a box keeps the height of its longest text after the text has become
/// shorter, in seconds.
const HEIGHT_KEPT: f64 = 3.0;

/// The height to give something whose words change by themselves, so that what stands
/// under it is not pushed up and down as often as they do: as tall as its words are now,
/// and for a few seconds after they were longer, as tall as they were then. `tall` is
/// what the words needed in the frame before; the answer is the least it should be given
/// in this one. Kept under `id`.
pub(crate) fn kept_height(ui: &Ui, id: egui::Id, tall: Option<f32>, clock: f64) -> f32 {
    let (kept, since): (f32, f64) = ui.data(|data| data.get_temp(id)).unwrap_or((0.0, clock));
    let Some(tall) = tall else {
        return kept;
    };
    let now = if tall >= kept - 0.5 || clock - since > HEIGHT_KEPT || clock < since {
        (tall, clock)
    } else {
        (kept, since)
    };
    ui.data_mut(|data| data.insert_temp(id, now));
    now.0
}

/// What a part is doing, in words, with the sign of how it stands with it: a tick when it
/// works, a lamp when it rests, a warning, which beats slowly, when something should be
/// changed. `place` tells one such box of a panel from another.
fn verdict(ui: &mut Ui, doing: &crate::doing::Doing, clock: f64, place: &str) {
    use crate::doing::Mood;
    let (icon, ink) = match doing.mood {
        Mood::Works => (Icon::Check, theme::GREEN),
        Mood::Rests => (Icon::Hint, theme::TEXT_DIM),
        Mood::Wrong => (Icon::Warning, theme::ORANGE),
    };
    // Figures in a sentence change its length, and a line more or less would move
    // everything below: the box keeps the height of its longest text for a while.
    let id = ui.id().with(("what it is doing", place));
    let least = kept_height(ui, id, None, clock);
    let mut tall = 0.0;
    Frame::new()
        .fill(theme::mix(theme::PANEL_RAISED, ink, if doing.mood == Mood::Rests { 0.0 } else { 0.10 }))
        .corner_radius(9.0)
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(least);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (sign, _) = ui.allocate_exact_size(egui::vec2(15.0, 18.0), Sense::hover());
                let beat = if doing.mood == Mood::Wrong {
                    0.7 + 0.3 * (0.5 + 0.5 * (clock * 3.4).sin() as f32)
                } else {
                    1.0
                };
                icons::paint(ui.painter(), sign.shrink2(egui::vec2(0.5, 2.0)), icon, theme::with_alpha(ink, beat));
                tall = ui
                    .vertical(|ui| {
                        ui.set_width(ui.available_width());
                        paragraph(ui, evened(&doing.says), theme::TEXT);
                    })
                    .response
                    .rect
                    .height();
            });
        });
    kept_height(ui, id, Some(tall), clock);
}

/// A card with a title, a formula and the same formula with numbers. The numbers are
/// those of the circuit as it runs, and a sentence with other numbers may need a line
/// more or less: the card keeps the height of its longest for a while, so that the cards
/// under it stay where they are while the circuit goes up and down.
pub(crate) fn card(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    let id = ui.id().with(("card", title));
    let clock = ui.input(|input| input.time);
    let least = kept_height(ui, id, None, clock);
    let mut tall = 0.0;
    Frame::new()
        .fill(theme::PANEL_RAISED)
        .corner_radius(10.0)
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(least);
            tall = ui
                .vertical(|ui| {
                    ui.label(
                        RichText::new(title)
                            .font(theme::heading(15.0))
                            .color(Color32::WHITE),
                    );
                    body(ui);
                })
                .response
                .rect
                .height();
        });
    kept_height(ui, id, Some(tall), clock);
    ui.add_space(4.0);
}

pub(crate) fn formula(ui: &mut Ui, items: Vec<M>) {
    ui.add_space(2.0);
    mathfmt::show(ui, &items, 15.0, Color32::WHITE);
    ui.add_space(2.0);
}

/// Tracks what the value widgets did this frame.
#[derive(Default)]
struct Edit {
    /// An edit started: the circuit must be remembered for undo before it changes.
    begin: bool,
    changed: bool,
}

fn si_field(
    ui: &mut Ui,
    edit: &mut Edit,
    label: &str,
    value: &mut f64,
    unit: &'static str,
    range: std::ops::RangeInclusive<f64>,
) {
    ui.label(RichText::new(label).color(theme::TEXT_DIM));
    // Dragging changes the value by about 1 % a step, so it works from picofarads to megohms.
    let speed = (value.abs() * 0.012).max(range.end().abs() * 1e-6);
    let response = ui.add(
        DragValue::new(value)
            .speed(speed)
            .range(range)
            .custom_formatter(move |number, _| format_si(number, unit))
            .custom_parser(parse_si),
    );
    if response.drag_started() || response.gained_focus() {
        edit.begin = true;
    }
    if response.changed() {
        edit.changed = true;
    }
    ui.end_row();
}

/// A share of one, set with a slider that shows it in per cent. The slider is as long as
/// the row has room for beside the figure: at its usual length the figure would stand
/// past the edge of the panel.
fn percent_slider(ui: &mut Ui, edit: &mut Edit, label: &str, share: &mut f64, range: std::ops::RangeInclusive<f64>) {
    ui.label(RichText::new(label).color(theme::TEXT_DIM));
    let mut percent = *share * 100.0;
    let response = ui
        .scope(|ui| {
            // The figure, "100 %", and the gap before it take about sixty points.
            ui.spacing_mut().slider_width = (ui.available_width() - 60.0).clamp(48.0, 128.0);
            ui.add(egui::Slider::new(&mut percent, range).suffix(" %").fixed_decimals(0))
        })
        .inner;
    if response.drag_started() {
        edit.begin = true;
    }
    if response.changed() {
        *share = percent / 100.0;
        edit.changed = true;
    }
    ui.end_row();
}

/// A row of the values that only says something.
fn fact_row(ui: &mut Ui, label: &str, value: &str) {
    ui.label(RichText::new(label).color(theme::TEXT_DIM));
    ui.label(RichText::new(value).font(theme::body(12.5)).color(theme::TEXT));
    ui.end_row();
}

/// How many times one reading is another, written as a reading is, with three digits: as
/// wide at 6.00 as at 17.4, so that what is written after it stays where it is.
pub(crate) fn times(ratio: f64) -> String {
    match ratio.abs() {
        size if !size.is_finite() => "--".to_owned(),
        size if size >= 99.95 => format!("{ratio:.0}"),
        size if size >= 9.995 => format!("{ratio:.1}"),
        _ => format!("{ratio:.2}"),
    }
}

/// A power as it is written on a bag of resistors.
fn power_name(watts: f64) -> String {
    match watts {
        w if (w - 0.125).abs() < 1e-9 => "1/8 W".to_owned(),
        w if (w - 0.25).abs() < 1e-9 => "1/4 W".to_owned(),
        w if (w - 0.5).abs() < 1e-9 => "1/2 W".to_owned(),
        w => format!("{w} W"),
    }
}

fn choice<T: PartialEq + Copy>(
    ui: &mut Ui,
    edit: &mut Edit,
    label: &str,
    value: &mut T,
    options: &[(T, &str)],
) {
    ui.label(RichText::new(label).color(theme::TEXT_DIM));
    let current = options
        .iter()
        .find(|(option, _)| *option == *value)
        .map(|(_, name)| *name)
        .unwrap_or("");
    egui::ComboBox::from_id_salt(label)
        .selected_text(current)
        .width(132.0)
        .show_ui(ui, |ui| {
            for (option, name) in options {
                if ui.selectable_label(*option == *value, *name).clicked() && *option != *value {
                    *value = *option;
                    edit.begin = true;
                    edit.changed = true;
                }
            }
        });
    ui.end_row();
}

fn temperature_bar(ui: &mut Ui, live: &PartLive, thermal: Thermal) {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), Sense::hover());
    let bar = egui::Rect::from_min_max(
        rect.left_top() + egui::vec2(0.0, 3.0),
        egui::pos2(rect.right(), rect.top() + 9.0),
    );
    let top = if thermal.fail_c.is_finite() {
        thermal.fail_c
    } else {
        thermal.rated_c * 1.6
    };
    let share = |celsius: f64| (((celsius - AMBIENT_C) / (top - AMBIENT_C)) as f32).clamp(0.0, 1.0);
    let painter = ui.painter();
    painter.rect_filled(bar, 3.0, theme::CANVAS);
    let filled = share(live.temp as f64);
    if filled > 0.0 {
        // The bar is coloured like the thermal view.
        let inside = painter.with_clip_rect(egui::Rect::from_min_max(
            bar.min,
            egui::pos2(bar.left() + bar.width() * filled, bar.bottom()),
        ));
        let steps = 32;
        for step in 0..steps {
            let from = step as f32 / steps as f32;
            if from >= filled {
                break;
            }
            let piece = egui::Rect::from_min_max(
                egui::pos2(bar.left() + bar.width() * from, bar.top()),
                egui::pos2(bar.left() + bar.width() * (step + 1) as f32 / steps as f32 + 0.5, bar.bottom()),
            );
            inside.rect_filled(piece, 0.0, theme::thermal_color(0.25 + 0.7 * from));
        }
    }
    // Where its rating is: past this mark it is being overworked.
    let rated_x = (bar.left() + bar.width() * share(thermal.rated_c)).round();
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(rated_x - 1.0, bar.top() - 3.0),
            egui::pos2(rated_x + 1.0, bar.bottom() + 3.0),
        ),
        1.0,
        theme::TEXT,
    );
    painter.text(
        egui::pos2(rect.left(), rect.bottom()),
        egui::Align2::LEFT_BOTTOM,
        format!("About {:.0} °C", live.temp),
        theme::body(12.0),
        if live.stressed {
            theme::ORANGE
        } else {
            theme::TEXT
        },
    );
    painter.text(
        egui::pos2(rect.right(), rect.bottom()),
        egui::Align2::RIGHT_BOTTOM,
        format!("rated to {:.0} °C", thermal.rated_c),
        theme::body(12.0),
        theme::TEXT_DIM,
    );
    response.on_hover_text(
        "An estimate of the temperature this part settles at with the heat it makes now. \
         The mark is the most it is made for.",
    );
}

impl App {
    pub(crate) fn inspector_ui(&mut self, ui: &mut Ui) {
        // When the panel turns to something else, the new contents fade in: a change that is
        // seen to happen is easier to follow than one that is simply there.
        if self.panel_shows != self.editor.sel_parts {
            self.panel_shows = self.editor.sel_parts.clone();
            self.panel_changed = self.clock;
        }
        let shown = theme::ease_out(((self.clock - self.panel_changed) / 0.16) as f32);
        // Each part keeps its own place in its panel: a panel that was read to its end does
        // not leave the next one opened at its end too. Nor does the part of one circuit
        // leave its place to the part with the same number in the circuit opened after it.
        egui::ScrollArea::vertical()
            .id_salt(("panel", self.circuits_opened, self.editor.sel_parts.first().copied()))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                crate::scroll::inside(ui);
                // The ten points on the right are the gutter of the scroll bar.
                ui.set_max_width(ui.available_width() - 10.0);
                if shown < 1.0 {
                    ui.set_opacity(0.25 + 0.75 * shown);
                }
                ui.spacing_mut().item_spacing.y = 4.0;
                // What a panel remembers from one frame to the next (how wide the columns
                // of a table are, how tall a card has been) it remembers for the part it
                // is the panel of, and not for whichever part is looked at after it.
                let of = (self.circuits_opened, self.editor.sel_parts.first().copied());
                ui.push_id(("the panel of", of), |ui| self.panel_contents(ui));
            });
    }

    /// What the panel on the right holds: a practice problem, the part about to be put
    /// down, the part that is selected, or the circuit as a whole.
    fn panel_contents(&mut self, ui: &mut Ui) {
        // A practice problem comes first; until it is answered it is all there is.
        if !self.practice_panel(ui) {
            return;
        }
        if self.practice.is_some() {
            ui.add_space(6.0);
            if self.editor.sel_parts.is_empty() {
                return;
            }
        }
        let selected = self.editor.sel_parts.clone();
        // A part that is about to be put down is introduced first.
        if let (crate::app::Tool::Place(kind), true) = (self.editor.tool.clone(), selected.is_empty()) {
            ui.label(
                RichText::new(kind.title())
                    .font(theme::heading(20.0))
                    .color(Color32::WHITE),
            );
            paragraph(ui, kind.plain(), theme::TEXT_DIM);
            faint(ui, "Click on the canvas to put it down. R turns it first, Esc puts it back.");
            ui.add_space(6.0);
            // The kind it is to be can be chosen before it is put down.
            if let Some((title, kinds)) = crate::variety::kinds_of(&kind) {
                let chosen = crate::variety::chosen(&kind, &kinds);
                let mut open = self.kinds_open;
                if let Some(place) = kinds_picker(ui, &mut open, title, &kinds, chosen) {
                    self.editor.tool = crate::app::Tool::Place(kinds[place].part.clone());
                    self.sound(crate::sound::Sound::Tick);
                    open = false;
                }
                self.kinds_open = open;
            }
            self.lesson_list(ui, &crate::tour::lessons_for_part(kind.title()), "New to this part? Watch");
            return;
        }
        match selected.as_slice() {
            [id] => self.part_panel(ui, *id),
            [] => self.overview_panel(ui),
            many => {
                ui.label(
                    RichText::new(format!("{} parts selected", many.len()))
                        .font(theme::heading(19.0))
                        .color(Color32::WHITE),
                );
                faint(ui, "Drag to move them together. R rotates, X mirrors, Del deletes.");
            }
        }
    }

    /// What is shown while nothing is selected: the circuit as a whole.
    fn overview_panel(&mut self, ui: &mut Ui) {
        if self.doc.parts.is_empty() && self.doc.wires.is_empty() {
            ui.label(
                RichText::new("New circuit")
                    .font(theme::heading(20.0))
                    .color(Color32::WHITE),
            );
            paragraph(ui, "Three steps to a circuit that works.", theme::TEXT_DIM);
            ui.add_space(10.0);
            step(
                ui,
                Icon::Schematic,
                "Put down parts",
                "Click a part on the left, then click on the canvas. A battery, a resistor \
                 and an LED make a good first circuit.",
            );
            step(
                ui,
                Icon::Wire,
                "Wire them together",
                "Press W and click from pin to pin until the loop is closed. Add a ground: \
                 every circuit needs one.",
            );
            step(
                ui,
                Icon::Play,
                "Watch it run",
                "It is live the moment it is complete. Click a part to see its voltage, \
                 its current and the formulas behind them.",
            );
            keys(ui);
            return;
        }
        ui.label(
            RichText::new(&self.doc.title)
                .font(theme::heading(20.0))
                .color(Color32::WHITE),
        );
        // What should be changed is said without anybody asking, and before everything
        // else: a part that says of itself that something is wrong is named here, the
        // first two of them, so that it is seen with no part selected. It stood under the
        // description of the circuit and the list of its lessons, and under those it was
        // out of sight in every window that is not tall: a regulator fed the wrong way
        // round said so for half a second where nobody was looking, and burnt.
        if self.is_live() {
            let wrong: Vec<crate::doing::Doing> = self
                .doc
                .parts
                .iter()
                .filter(|part| !part.burnt)
                .filter_map(|part| {
                    let says = self.said.get(&part.id)?.says()?;
                    (says.mood == crate::doing::Mood::Wrong).then(|| crate::doing::Doing {
                        mood: says.mood,
                        says: format!("{}: {}", part.name, says.says),
                    })
                })
                .take(2)
                .collect();
            for (place, doing) in wrong.iter().enumerate() {
                ui.add_space(4.0);
                verdict(ui, doing, self.clock, if place == 0 { "the first that is wrong" } else { "the second that is wrong" });
            }
        }
        if !self.doc.about.is_empty() {
            note(ui, self.doc.about.clone());
        }
        // An example comes with the lessons that explain it.
        if let Some(example) = crate::examples::named(&self.doc.title) {
            ui.add_space(6.0);
            self.lesson_list(ui, &crate::tour::lessons_for_example(example), "Lessons about this circuit");
        }

        let issues: Vec<String> = self.netlist.issues.iter().map(Issue::text).collect();
        if !issues.is_empty() {
            section(ui, "To check");
            for issue in issues {
                ui.horizontal_wrapped(|ui| {
                    let (dot, _) = ui.allocate_exact_size(egui::vec2(10.0, 14.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 3.0, theme::ORANGE);
                    ui.label(RichText::new(issue).font(theme::body(12.0)).color(theme::TEXT));
                });
            }
        }

        if self.is_live() {
            section(ui, "Right now");
            // Power that the sources deliver, and where the heat is. With a source that
            // alternates, its voltage at this moment times its current says nothing: what
            // it delivers is what all the parts turn into heat, over the last moments.
            let alternating = self.doc.parts.iter().any(|part| matches!(part.kind, PartKind::FunctionGen { .. }));
            let mut delivered = 0.0f64;
            let mut warm: Vec<(PartId, f32)> = Vec::new();
            for part in &self.doc.parts {
                let Some(state) = self.states.get(&part.id) else {
                    continue;
                };
                let live = &state.live;
                let source = matches!(part.kind, PartKind::Battery { .. } | PartKind::FunctionGen { .. });
                if alternating {
                    if !source {
                        delivered += f64::from(live.watts.max(0.0));
                    }
                } else if source {
                    delivered -= ((live.volts[0] - live.volts[1]) * live.amps[0]) as f64;
                }
                if part.kind.thermal().is_some() {
                    warm.push((part.id, state.warmest));
                }
            }
            // A board is a source too, while its cable is in: what goes out of its pins
            // and what it takes itself come in at its USB plug. So is one of the ESP32
            // family.
            let node = |node: usize| self.snap.nodes.get(node).copied().unwrap_or(0.0);
            let amps = |device: usize| self.snap.pin_current.get(device).map_or(0.0, |pins| pins[0]);
            let feeds = self.netlist.boards.iter().map(|link| link.feed).chain(self.netlist.esps.iter().map(|link| link.feed));
            for feed in feeds {
                if let Some((device, at)) = feed.plug {
                    delivered -= (node(at) - node(feed.ground)) * amps(device);
                }
            }
            live_note(
                ui,
                format!("The sources deliver {}.", format_reading(delivered.max(0.0), "W")),
            );
            // The warmest part, by the warmest each has been in the last few seconds: a
            // part that warms and cools by turns is not named and dropped by turns.
            let named = crate::app::name_warmest(self.warmest, &warm, self.doc.room() as f32);
            self.warmest = named.map(|(id, _)| id);
            if let Some((name, warmth)) = named.and_then(|(id, warmth)| Some((self.doc.part(id)?.name.clone(), warmth))) {
                note(ui, format!("Warmest part: {name}, about {warmth:.0} °C."));
            }
            let burnt: Vec<PartId> = self
                .doc
                .parts
                .iter()
                .filter(|part| part.burnt)
                .map(|part| part.id)
                .collect();
            if !burnt.is_empty() {
                ui.add_space(4.0);
                if ui
                    .button(format!("Replace {} burnt part(s)", burnt.len()))
                    .clicked()
                {
                    self.repair(&burnt);
                }
            }
        }

        // Every part exactly what is marked on it, or as a drawer of real parts has them;
        // and what its sheet states however warm it gets, or what it is as warm as it is.
        if self.doc.parts.iter().any(|part| part.kind.drifts()) {
            section_with(ui, Some(Icon::Sliders), "The parts");
            let bought = self.doc.as_bought;
            if crate::radio::switch(
                ui,
                bought,
                "Parts as they are bought",
                "Off: every part is exactly what is marked on it, as lessons and problems reckon. On: each is off by \
                 something within its tolerance, the same piece always by the same amount, as on a bench.",
            ) {
                self.checkpoint();
                self.doc.as_bought = !bought;
                self.dirty = true;
                self.rebuild(true);
                self.sound(crate::sound::Sound::Tick);
            }
            faint(
                ui,
                if bought {
                    "Each resistor and capacitor is off by something within its tolerance: 5 % for carbon film, 1 % for metal film, 20 % for an electrolytic."
                } else {
                    "Every part is exactly what is marked on it."
                },
            );
            let heat = self.doc.heat;
            if crate::radio::switch(
                ui,
                heat,
                "Parts drift as they warm",
                "Off: a part is what its sheet states at 25 °C however warm it gets, as lessons and problems reckon. On: it is \
                 what it is at the temperature it has. A resistor moves by so many millionths for every kelvin, a junction drops \
                 2 mV less, a transistor gains more, a MOSFET lets less through, a zener moves by what its voltage makes it, and \
                 a ceramic capacitor by its class.",
            ) {
                self.checkpoint();
                self.doc.heat = !heat;
                self.dirty = true;
                self.rebuild(true);
                self.sound(crate::sound::Sound::Tick);
            }
            if self.doc.heat {
                let means = "How warm it is round the circuit. Every part starts from there, and warms further by what it turns to heat.";
                ui.horizontal(|ui| {
                    ui.label(RichText::new("The room is at").color(theme::TEXT_DIM)).on_hover_text(means);
                    let mut room = self.doc.room();
                    let response = ui
                        .add(DragValue::new(&mut room).speed(0.2).range(crate::doc::ROOM_COLDEST..=crate::doc::ROOM_WARMEST).max_decimals(0).suffix(" °C"))
                        .on_hover_text(means);
                    if response.drag_started() || response.gained_focus() {
                        self.checkpoint();
                    }
                    if response.changed() {
                        self.doc.room = room;
                        self.dirty = true;
                    }
                });
            }
            faint(
                ui,
                if self.doc.heat {
                    "Each part is what it is at its own temperature: what its sheet states at 25 °C, moved as its kind moves."
                } else {
                    "Every part is what its sheet states at 25 °C, however warm it gets."
                },
            );
        }

        section(ui, "Reading the picture");
        ui.horizontal(|ui| {
            for (volts, label) in [(-1.0, "below 0 V"), (0.0, "0 V"), (1.0, "highest")] {
                let (chip, _) = ui.allocate_exact_size(egui::vec2(22.0, 5.0), Sense::hover());
                ui.painter()
                    .rect_filled(chip, 2.0, theme::voltage_color(volts, 1.0));
                faint(ui, label);
            }
        });
        faint(
            ui,
            "Wire colour is voltage. The moving dots are current: faster means more, and they \
             move the way conventional current flows, from plus to minus. Wires are joined \
             where there is a dot; two that only cross are not.",
        );

        keys(ui);
    }

    pub(crate) fn repair(&mut self, ids: &[PartId]) {
        self.checkpoint();
        for &id in ids {
            if let Some(part) = self.doc.part_mut(id) {
                part.burnt = false;
            }
            self.states.remove(&id);
        }
        self.rebuild(true);
    }

    fn part_panel(&mut self, ui: &mut Ui, id: PartId) {
        let Some(part) = self.doc.part(id).cloned() else {
            return;
        };
        let live = self
            .states
            .get(&id)
            .map(|state| state.live)
            .filter(|_| self.is_live());

        let tile = egui::vec2(72.0, 48.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width() - tile.x - 8.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(
                    RichText::new(&part.name)
                        .font(theme::heading_bold(27.0))
                        .color(Color32::WHITE),
                );
                let mut what = part.kind.title().to_owned();
                if let Some(number) = part.kind.part_number() {
                    what.push_str("  ·  ");
                    what.push_str(number);
                }
                // A passive part is told by what it is made of.
                match &part.kind {
                    PartKind::Resistor { make, .. } => what = format!("Resistor  ·  {}", make.name()),
                    PartKind::Capacitor { make, .. } if *make != crate::doc::CapKind::Plain => what = format!("Capacitor  ·  {}", make.name()),
                    PartKind::Inductor { make, .. } if *make != crate::doc::CoilKind::Plain => what = format!("Inductor  ·  {}", make.name()),
                    _ => {}
                }
                ui.label(
                    RichText::new(what)
                        .font(theme::medium(12.5))
                        .color(theme::TEXT_DIM),
                );
            });
            let (rect, _) = ui.allocate_exact_size(tile, Sense::hover());
            ui.painter().rect_filled(rect, 10.0, theme::PANEL_RAISED);
            let style = PartStyle {
                hovered: true,
                ..PartStyle::default()
            };
            symbols::thumbnail(
                &ui.painter().with_clip_rect(rect),
                rect.shrink2(egui::vec2(9.0, 8.0)),
                &part.kind,
                style,
            );
        });
        ui.add_space(6.0);
        paragraph(ui, part.kind.plain(), theme::TEXT_DIM);
        ui.add_space(4.0);
        // What it is doing, in words: kept steady while it does one thing and another by
        // turns, so that the line can be read and pushes nothing about. When it does
        // nothing and something should be changed, it is said here at the head of the
        // panel, where it is seen at once.
        let doing = live
            .as_ref()
            .filter(|_| !part.burnt)
            .and_then(|_| self.said.get(&id))
            .and_then(|said| said.says().cloned());
        if let Some(doing) = doing.as_ref().filter(|doing| doing.mood == crate::doing::Mood::Wrong) {
            verdict(ui, doing, self.clock, "at the head");
            ui.add_space(4.0);
        }
        self.lesson_list(ui, &crate::tour::lessons_for_part(part.kind.title()), "Lessons about this part");

        if part.burnt {
            card(ui, "Burnt out", |ui| {
                note(
                    ui,
                    "This part was destroyed and is now an open circuit. Find out why before \
                     you replace it, or the new one goes the same way.",
                );
                if ui.button("Replace with a new one").clicked() {
                    self.repair(&[id]);
                }
            });
        }

        // A board and a display are more than a value and a formula: each has its own side
        // of the panel.
        match &part.kind {
            PartKind::Board { firmware, usb } => {
                self.board_panel(ui, id, firmware, *usb);
                self.part_buttons(ui);
                return;
            }
            PartKind::Esp { board, firmware, usb } => {
                self.esp_panel(ui, id, board, firmware, *usb);
                self.part_buttons(ui);
                return;
            }
            PartKind::Oled => {
                self.oled_panel(ui, id);
                self.part_buttons(ui);
                return;
            }
            PartKind::Tiny { sketch, fuses, .. } => {
                self.tiny_panel(ui, id, sketch, *fuses);
                self.part_buttons(ui);
                return;
            }
            PartKind::Pic { model, flash, .. } => {
                self.pic_panel(ui, id, *model, flash.as_deref());
                self.part_buttons(ui);
                return;
            }
            PartKind::Programmer { model, program, tool, power } => {
                self.programmer_panel(ui, id, *model, program, *tool, *power);
                self.part_buttons(ui);
                return;
            }
            PartKind::Seat { chip, row, j1, straps } => {
                self.seat_panel(ui, id, *chip, *row, *j1, *straps);
                self.part_buttons(ui);
                return;
            }
            _ => {}
        }

        // Values.
        let mut kind = part.kind.clone();
        let mut edit = Edit::default();
        let has_values = !matches!(
            kind,
            PartKind::Ground | PartKind::PushButton { .. } | PartKind::Voltmeter | PartKind::Ammeter
        );
        let mut picked = false;
        if let Some((title, kinds)) = crate::variety::kinds_of(&kind) {
            let chosen = crate::variety::chosen(&kind, &kinds);
            let mut open = self.kinds_open;
            if let Some(place) = kinds_picker(ui, &mut open, title, &kinds, chosen) {
                picked = kinds[place].part != kind;
                kind = kinds[place].part.clone();
                edit.begin = true;
                edit.changed = true;
                open = false;
                self.sound(crate::sound::Sound::Tick);
            }
            self.kinds_open = open;
        }
        // Whether there is anything to set under "Values". A part that is only chosen by its
        // kind (a transistor, an op-amp) has nothing there: its heading then stands over what
        // its datasheet says, with no empty row between them.
        let has_rows = match &kind {
            PartKind::Battery { .. }
            | PartKind::FunctionGen { .. }
            | PartKind::Resistor { .. }
            | PartKind::Capacitor { .. }
            | PartKind::Inductor { .. }
            | PartKind::VarCap { .. }
            | PartKind::Sensor { .. }
            | PartKind::Crystal { .. }
            | PartKind::Buzzer { .. }
            | PartKind::IrPair { .. }
            | PartKind::Zener { .. }
            | PartKind::Switch { .. }
            | PartKind::Label { .. }
            | PartKind::Potentiometer { .. } => true,
            PartKind::Unit { number, .. } => {
                let def = crate::units::def(number);
                !def.facts().is_empty() || matches!(def.model, crate::units::Model::Motion { .. })
            }
            _ => false,
        };
        if has_values {
            section(ui, "Values");
            if has_rows {
                egui::Grid::new("values")
                    .num_columns(2)
                    .spacing([10.0, 5.0])
                    .show(ui, |ui| match &mut kind {
                        PartKind::Label { name } => {
                            ui.label(RichText::new("Name").color(theme::TEXT_DIM));
                            let response = ui.add(egui::TextEdit::singleline(name).char_limit(20).desired_width(130.0).font(theme::mono(13.0)));
                            if response.gained_focus() {
                                edit.begin = true;
                            }
                            if response.changed() {
                                // A name is one word, as in a program.
                                name.retain(|letter| !letter.is_whitespace() && !letter.is_control());
                                edit.changed = true;
                            }
                            ui.end_row();
                        }
                        PartKind::Battery { volts, ohms } => {
                            si_field(ui, &mut edit, "Voltage", volts, "V", 0.0..=1000.0);
                            si_field(ui, &mut edit, "Inside resistance", ohms, "Ω", 0.0..=1000.0);
                        }
                        PartKind::FunctionGen {
                            shape,
                            amplitude,
                            offset,
                            freq,
                            duty,
                            ohms,
                            tone,
                            depth,
                        } => {
                            let shapes: Vec<(WaveShape, &str)> =
                                WaveShape::ALL.iter().map(|s| (*s, s.name())).collect();
                            choice(ui, &mut edit, "Shape", shape, &shapes);
                            if *shape == WaveShape::Am {
                                si_field(ui, &mut edit, "Carrier", freq, "Hz", 1000.0..=100e6);
                                si_field(ui, &mut edit, "Tone it carries", tone, "Hz", 1.0..=20e3);
                                percent_slider(ui, &mut edit, "Depth", depth, 0.0..=100.0);
                            } else {
                                si_field(ui, &mut edit, "Frequency", freq, "Hz", 0.01..=10e6);
                            }
                            si_field(ui, &mut edit, "Amplitude (peak)", amplitude, "V", 0.0..=1000.0);
                            if *shape != WaveShape::Am {
                                si_field(ui, &mut edit, "Offset", offset, "V", -1000.0..=1000.0);
                            }
                            if *shape == WaveShape::Square {
                                percent_slider(ui, &mut edit, "Duty", duty, 1.0..=99.0);
                            }
                            si_field(ui, &mut edit, "Output resistance", ohms, "Ω", 0.0..=10_000.0);
                        }
                        PartKind::Resistor { ohms, .. } if part.chip.is_some() => {
                            // A chip resistor's size is its power rating.
                            si_field(ui, &mut edit, "Resistance", ohms, "Ω", 0.01..=1e9);
                            ui.label(RichText::new("Power rating").color(theme::TEXT_DIM));
                            ui.label(part.chip.map_or("", crate::doc::Chip::rating));
                            ui.end_row();
                        }
                        PartKind::Resistor { ohms, watts, make } => {
                            si_field(ui, &mut edit, "Resistance", ohms, "Ω", 0.001..=1e9);
                            let powers: Vec<(f64, String)> = make.watts().iter().map(|watts| (*watts, power_name(*watts))).collect();
                            let powers: Vec<(f64, &str)> = powers.iter().map(|(watts, name)| (*watts, name.as_str())).collect();
                            choice(ui, &mut edit, "Power rating", watts, &powers);
                            fact_row(ui, "Within", &format!("±{:.0} % of that", 100.0 * make.tolerance()));
                            fact_row(ui, "As it warms", &format!("{:+.0} millionths a kelvin", make.ppm_per_kelvin()));
                        }
                        PartKind::Capacitor {
                            farads,
                            polarized,
                            volts,
                            make,
                        } => {
                            let (least, most) = make.range();
                            si_field(ui, &mut edit, "Capacitance", farads, "F", 1e-13..=100.0);
                            if *make == crate::doc::CapKind::Plain {
                                choice(
                                    ui,
                                    &mut edit,
                                    "Has a plus",
                                    polarized,
                                    &[(false, "No: either way round"), (true, "Yes: polarised")],
                                );
                                si_field(ui, &mut edit, "Voltage rating", volts, "V", 1.0..=1000.0);
                            } else {
                                let rated: Vec<(f64, String)> = make.volts().iter().map(|volts| (*volts, format_si(*volts, "V"))).collect();
                                let rated: Vec<(f64, &str)> = rated.iter().map(|(volts, name)| (*volts, name.as_str())).collect();
                                choice(ui, &mut edit, "Voltage rating", volts, &rated);
                                fact_row(ui, "Within", &format!("±{:.0} % of that", 100.0 * make.tolerance()));
                                fact_row(ui, "In series with it", &format_si(make.series_ohms(*farads), "Ω"));
                                if let Some(leak) = make.leak_ohms(*farads) {
                                    fact_row(ui, "Leaks as would", &format_si(leak, "Ω"));
                                }
                                if *farads < 0.999 * least || *farads > 1.001 * most {
                                    fact_row(
                                        ui,
                                        "Not sold",
                                        &format!("this kind is made from {} to {}", format_si(least, "F"), format_si(most, "F")),
                                    );
                                }
                            }
                        }
                        PartKind::Inductor { henries, ohms, make } if *make == crate::doc::CoilKind::Bead => {
                            // A bead is told by what it is to a signal of 100 MHz.
                            let mut at_100 = crate::variety::BEADS
                                .iter()
                                .copied()
                                .min_by(|a, b| (a - crate::doc::CoilKind::bead_ohms(*henries)).abs().total_cmp(&(b - crate::doc::CoilKind::bead_ohms(*henries)).abs()))
                                .unwrap_or(80.0);
                            let before = at_100;
                            let sold: Vec<(f64, String)> = crate::variety::BEADS.iter().map(|ohms| (*ohms, format!("{} at 100 MHz", format_si(*ohms, "Ω")))).collect();
                            let sold: Vec<(f64, &str)> = sold.iter().map(|(ohms, name)| (*ohms, name.as_str())).collect();
                            choice(ui, &mut edit, "It is", &mut at_100, &sold);
                            if at_100 != before {
                                *henries = crate::doc::CoilKind::bead_henries(at_100);
                            }
                            si_field(ui, &mut edit, "At DC", ohms, "Ω", 0.0..=10.0);
                        }
                        PartKind::Inductor { henries, ohms, make } => {
                            si_field(ui, &mut edit, "Inductance", henries, "H", 1e-10..=100.0);
                            si_field(ui, &mut edit, "Winding resistance", ohms, "Ω", 0.0..=10_000.0);
                            if let Some(amps) = make.saturates_at(*henries) {
                                fact_row(ui, "Saturates above", &format_si(amps, "A"));
                            }
                        }
                        PartKind::Diode { .. } => {}
                        PartKind::VarCap { farads, turn } => {
                            si_field(ui, &mut edit, "Largest value", farads, "F", 1e-12..=1e-6);
                            percent_slider(ui, &mut edit, "Turned to", turn, 0.0..=100.0);
                        }
                        PartKind::Sensor { sense, level } => {
                            let (low, high) = sense.range();
                            let (label, slider) = match sense {
                                crate::doc::Sense::Light => (
                                    "Light on it",
                                    egui::Slider::new(level, low..=high)
                                        .logarithmic(true)
                                        .suffix(" lux")
                                        .max_decimals(1),
                                ),
                                crate::doc::Sense::Heat => (
                                    "Its temperature",
                                    egui::Slider::new(level, low..=high).suffix(" °C").fixed_decimals(0),
                                ),
                            };
                            ui.label(RichText::new(label).color(theme::TEXT_DIM));
                            ui.spacing_mut().slider_width = 84.0;
                            let response = ui.add(slider);
                            if response.drag_started() {
                                edit.begin = true;
                            }
                            if response.changed() {
                                edit.changed = true;
                            }
                            ui.end_row();
                            ui.label(RichText::new("Resistance now").color(theme::TEXT_DIM));
                            ui.label(format_si(sense.ohms(*level), "Ω"));
                            ui.end_row();
                        }
                        PartKind::Crystal { hertz } => {
                            choice(
                                ui,
                                &mut edit,
                                "Frequency",
                                hertz,
                                &[
                                    (32_768.0, "32.768 kHz"),
                                    (4e6, "4 MHz"),
                                    (8e6, "8 MHz"),
                                    (12e6, "12 MHz"),
                                    (11.0592e6, "11.0592 MHz"),
                                    (16e6, "16 MHz"),
                                    (20e6, "20 MHz"),
                                    (24e6, "24 MHz"),
                                    (25e6, "25 MHz"),
                                    (26e6, "26 MHz"),
                                    (27e6, "27 MHz"),
                                    (40e6, "40 MHz"),
                                    (48e6, "48 MHz"),
                                ],
                            );
                        }
                        PartKind::Buzzer { active, smd } => {
                            choice(ui, &mut edit, "Kind", active, &[(true, "Active: its own tone"), (false, "Passive: a speaker")]);
                            choice(ui, &mut edit, "Made as", smd, &[(false, "With legs, 12 mm"), (true, "Surface-mount, 8.5 mm")]);
                        }
                        PartKind::IrPair { near } => {
                            percent_slider(ui, &mut edit, "A thing in front", near, 0.0..=100.0);
                            ui.label(RichText::new("Which is").color(theme::TEXT_DIM));
                            // The longest of these is wider than what is left of the row: it
                            // goes on to a second line inside the panel.
                            ui.add(
                                egui::Label::new(match *near * 100.0 {
                                    p if p < 1.0 => "nothing there",
                                    p if p < 35.0 => "something far off, or dark",
                                    p if p < 75.0 => "a hand a few centimetres away",
                                    _ => "a white card, close",
                                })
                                .wrap(),
                            );
                            ui.end_row();
                        }
                        PartKind::Zener { volts } => {
                            si_field(ui, &mut edit, "Zener voltage", volts, "V", 1.0..=200.0);
                        }
                        PartKind::Unit { number, set } => {
                            // A sensor is held and moved by hand: the sliders are the hand.
                            if let crate::units::Model::Motion { .. } = crate::units::def(number).model {
                                set.resize(4, 0.0);
                                if set[3] <= 0.0 {
                                    set[3] = 10.0;
                                }
                                ui.spacing_mut().slider_width = 84.0;
                                let rows: [(&str, &str, std::ops::RangeInclusive<f64>, &str, usize); 4] = [
                                    ("Turned about X", "Tipped towards you or away: gravity moves from Z onto Y.", -180.0..=180.0, " °", 0),
                                    ("Turned about Y", "Tipped to the left or the right: gravity moves from Z onto X.", -90.0..=90.0, " °", 0),
                                    ("Shaken by", "How hard it is shaken up and down, along its Z axis.", 0.0..=2.0, " g", 2),
                                    ("Shaken at", "How many times a second it is shaken.", 0.5..=500.0, " Hz", 1),
                                ];
                                for (index, (label, means, range, unit, decimals)) in rows.into_iter().enumerate() {
                                    ui.label(RichText::new(label).color(theme::TEXT_DIM)).on_hover_text(means);
                                    let slider = egui::Slider::new(&mut set[index], range).suffix(unit).fixed_decimals(decimals).logarithmic(index == 3);
                                    let response = ui.add(slider).on_hover_text(means);
                                    if response.drag_started() {
                                        edit.begin = true;
                                    }
                                    if response.changed() {
                                        edit.changed = true;
                                    }
                                    ui.end_row();
                                }
                            }
                            // A microphone hears what is around it: how loud, at what
                            // pitch, and a clap of the hands.
                            if let crate::units::Model::Microphone { .. } = crate::units::def(number).model {
                                let (sound, tone, claps) = crate::units::mic_set(set);
                                *set = vec![sound, tone, claps];
                                ui.spacing_mut().slider_width = 84.0;
                                let means = "How loud the sound at the microphone is. A quiet room is about 40 dB, speech at arm's length 60 to 70, a shout 90. Nought is silence.";
                                ui.label(RichText::new("Sound at it").color(theme::TEXT_DIM)).on_hover_text(means);
                                let slider = egui::Slider::new(&mut set[crate::units::MIC_SET_SOUND], 0.0..=crate::units::MIC_LOUDEST).suffix(" dB").fixed_decimals(0);
                                let response = ui.add(slider).on_hover_text(means);
                                if response.drag_started() {
                                    edit.begin = true;
                                }
                                if response.changed() {
                                    edit.changed = true;
                                }
                                ui.end_row();
                                si_field(ui, &mut edit, "Its pitch", &mut set[crate::units::MIC_SET_TONE], "Hz", 20.0..=20_000.0);
                                ui.label(RichText::new("Hands").color(theme::TEXT_DIM));
                                if ui.button("Clap").on_hover_text("One clap of the hands beside it: short, high and loud.").clicked() {
                                    set[crate::units::MIC_SET_CLAPS] += 1.0;
                                    edit.begin = true;
                                    edit.changed = true;
                                }
                                ui.end_row();
                            }
                            // A cell is as full as it is put in, and runs down as fast as it
                            // is told to.
                            if let crate::units::Model::Cell { .. } = crate::units::def(number).model {
                                let (left, pace, fresh) = crate::units::cell_set(set);
                                *set = vec![left, pace, fresh];
                                ui.spacing_mut().slider_width = 84.0;
                                let means = "How full it is put in. Move it to put in a fresher one, or an older one. What is left of it now is said under Right now.";
                                ui.label(RichText::new("Starts at").color(theme::TEXT_DIM)).on_hover_text(means);
                                let mut percent = 100.0 * set[crate::units::CELL_SET_LEFT];
                                let slider = egui::Slider::new(&mut percent, 0.0..=100.0).suffix(" %").fixed_decimals(0);
                                let response = ui.add(slider).on_hover_text(means);
                                if response.drag_started() {
                                    edit.begin = true;
                                }
                                if response.changed() {
                                    set[crate::units::CELL_SET_LEFT] = percent / 100.0;
                                    edit.changed = true;
                                }
                                ui.end_row();
                                choice(ui, &mut edit, "Runs down", &mut set[crate::units::CELL_SET_PACE], &crate::units::CELL_PACES);
                                ui.label(RichText::new("Spent?").color(theme::TEXT_DIM));
                                if ui.button("Put another in").on_hover_text("Takes this one out and puts another in its place, as full as is set above.").clicked() {
                                    set[crate::units::CELL_SET_FRESH] += 1.0;
                                    edit.begin = true;
                                    edit.changed = true;
                                }
                                ui.end_row();
                            }
                            // A motor has something on its shaft, or a hand; and so has
                            // the horn of a servo.
                            let turns = match crate::units::def(number).model {
                                crate::units::Model::Motor { .. } => Some(("Load on its shaft", "Its shaft")),
                                crate::units::Model::Servo { .. } => Some(("Load on its horn", "Its horn")),
                                crate::units::Model::Stepper { .. } => Some(("Load on its shaft", "Its shaft")),
                                _ => None,
                            };
                            if let Some((load_name, shaft_name)) = turns {
                                set.resize(2, 0.0);
                                let (load, held) = set.split_at_mut(crate::units::MOTOR_SET_HELD);
                                percent_slider(ui, &mut edit, load_name, &mut load[crate::units::MOTOR_SET_LOAD], 0.0..=100.0);
                                let mut holds = held[0] > 0.5;
                                choice(ui, &mut edit, shaft_name, &mut holds, &[(false, "Free to turn"), (true, "Held still")]);
                                held[0] = f64::from(u8::from(holds));
                            }
                            // A brushless motor has a propeller on its shaft, or none.
                            if let crate::units::Model::Brushless { .. } = crate::units::def(number).model {
                                let mut which = crate::units::def(number).propeller(set);
                                let options: Vec<(usize, &str)> = crate::units::PROPELLERS.iter().enumerate().map(|(index, propeller)| (index, propeller.name)).collect();
                                choice(ui, &mut edit, "Propeller", &mut which, &options);
                                *set = vec![which as f64];
                            }
                            // A radio stands somewhere on the ground: so far along a line
                            // and so far to the side of it, its antenna so high, and in
                            // what kind of place.
                            if let crate::units::Model::Radio { .. } = crate::units::def(number).model {
                                use crate::units::{RADIO_FARTHEST, RADIO_SET_ACROSS, RADIO_SET_HIGH, RADIO_SET_METRES};
                                use kislap_esp::radios::{HIGHEST, LOWEST};
                                let stands = crate::units::radio_set(set);
                                *set = stands.set();
                                let rows = [
                                    (
                                        "Stands at",
                                        RADIO_SET_METRES,
                                        0.0..=RADIO_FARTHEST,
                                        "How many metres along a line over the ground. Two radios are as far apart as the straight way between their places, and never nearer than a metre.",
                                    ),
                                    (
                                        "To the side",
                                        RADIO_SET_ACROSS,
                                        -RADIO_FARTHEST..=RADIO_FARTHEST,
                                        "How many metres to the side of that line. With it a radio stands anywhere on the ground, and three of them need not stand in one row.",
                                    ),
                                    (
                                        "Antenna up",
                                        RADIO_SET_HIGH,
                                        LOWEST..=HIGHEST,
                                        "How high its antenna is above the ground. Two antennas see each other over the curve of the earth for about 4.1 km times the sum of the square roots of their heights in metres: 26 km with both at 10 m, 12 km with both at 2 m. Behind that the earth is in the way, and a signal falls fast.",
                                    ),
                                ];
                                for (label, index, range, means) in rows {
                                    ui.label(RichText::new(label).color(theme::TEXT_DIM)).on_hover_text(means);
                                    let speed = (set[index].abs() * 0.02).max(0.2);
                                    let response = ui
                                        .add(DragValue::new(&mut set[index]).speed(speed).range(range).custom_formatter(|number, _| format_si(number, "m")).custom_parser(parse_si))
                                        .on_hover_text(means);
                                    if response.drag_started() || response.gained_focus() {
                                        edit.begin = true;
                                    }
                                    if response.changed() {
                                        edit.changed = true;
                                    }
                                    ui.end_row();
                                }
                                let mut which = stands.place;
                                let options: Vec<(usize, &str)> = crate::units::RADIO_PLACES.iter().enumerate().map(|(index, (name, _))| (index, *name)).collect();
                                choice(ui, &mut edit, "Where", &mut which, &options);
                                set[crate::units::RADIO_SET_PLACE] = which as f64;
                            }
                            // What its datasheet says. Each line says more when it is pointed at.
                            for (name, value, means) in crate::units::def(number).facts() {
                                ui.label(RichText::new(name).color(theme::TEXT_DIM)).on_hover_text(means);
                                ui.label(RichText::new(value).font(theme::body(12.5)).color(theme::TEXT)).on_hover_text(means);
                                ui.end_row();
                            }
                        }
                        PartKind::Switch { closed } => choice(
                            ui,
                            &mut edit,
                            "Position",
                            closed,
                            &[(false, "Open"), (true, "Closed")],
                        ),
                        PartKind::Potentiometer { ohms, wiper } => {
                            si_field(ui, &mut edit, "Resistance", ohms, "Ω", 1.0..=1e8);
                            percent_slider(ui, &mut edit, "Position", wiper, 0.0..=100.0);
                        }
                        _ => {}
                    });
            }
        }
        // With leads through the board, or soldered flat on it.
        let mut remade = None;
        if kind.takes_chip() {
            let mut made = Edit::default();
            let mut chip = part.chip;
            egui::Grid::new("made as")
                .num_columns(2)
                .spacing([10.0, 5.0])
                .show(ui, |ui| {
                    let mut options: Vec<(Option<crate::doc::Chip>, &str)> = vec![(None, "With leads")];
                    options.extend(crate::doc::Chip::ALL.iter().map(|chip| (Some(*chip), chip.name())));
                    choice(ui, &mut made, "Made as", &mut chip, &options);
                });
            if made.changed {
                remade = Some(chip);
            }
            if let Some(chip) = part.chip {
                let (long, wide) = chip.mm();
                let more = match &kind {
                    PartKind::Resistor { ohms, .. } => format!(
                        " As a resistor it is good for {}, and is marked {}.",
                        chip.rating(),
                        crate::doc::chip_code(*ohms)
                    ),
                    PartKind::Capacitor { .. } => " Chip capacitors carry no marking: keep them in their tape.".to_owned(),
                    _ => String::new(),
                };
                faint(
                    ui,
                    format!(
                        "Surface-mount, size {}: {long} × {wide} mm, soldered flat on the board.{more}",
                        chip.name()
                    ),
                );
            }
        }
        part_facts(ui, &kind);
        if edit.begin {
            self.checkpoint();
        }
        if edit.changed {
            // Another kind of a part is another part: one that had burnt out goes with the
            // old one, and the new one is whole.
            let renewed = picked && self.doc.part(id).is_some_and(|part| part.burnt);
            if let Some(target) = self.doc.part_mut(id) {
                target.kind = kind.clone();
                target.burnt = target.burnt && !renewed;
            }
            if renewed {
                self.states.remove(&id);
                self.rebuild(true);
            } else {
                self.update_part(id);
            }
        }
        if let Some(chip) = remade {
            self.checkpoint();
            if self.doc.set_chip(id, chip) {
                self.update_part(id);
                self.sound(crate::sound::Sound::Tick);
            }
        }

        // What it is doing.
        if let Some(live) = &live {
            if !part.burnt {
                section(ui, "Right now");
                readings(ui, &kind, live);
                if let Some(doing) = &doing {
                    ui.add_space(4.0);
                    verdict(ui, doing, self.clock, "right now");
                }
                if let Some(thermal) = kind.thermal() {
                    temperature_bar(ui, live, thermal);
                }
            }
        }

        section(ui, "Formulas");
        self.formula_cards(ui, &part.name, &kind, live.as_ref());
        self.part_buttons(ui);
    }

    /// What can be done to the part in hand, at the foot of its panel.
    fn part_buttons(&mut self, ui: &mut Ui) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if icons::button(ui, Icon::Rotate, "Rotate (R)", false).clicked() {
                self.rotate_selection();
            }
            if icons::button(ui, Icon::Mirror, "Mirror (X)", false).clicked() {
                self.mirror_selection();
            }
            if icons::button(ui, Icon::Delete, "Delete (Del)", false).clicked() {
                self.delete_selection();
            }
        });
    }

    /// The highest DC source voltage in the circuit, as the "supply" of the formulas.
    fn supply_volts(&self) -> Option<f64> {
        self.doc
            .parts
            .iter()
            .filter_map(|part| match part.kind {
                PartKind::Battery { volts, .. } => Some(volts),
                _ => None,
            })
            .reduce(f64::max)
    }

    /// The frequency of the first function generator, as the frequency of the formulas.
    fn source_frequency(&self) -> Option<f64> {
        self.doc.parts.iter().find_map(|part| match part.kind {
            PartKind::FunctionGen { freq, .. } => Some(freq),
            _ => None,
        })
    }

    /// A resistor that shares a connection with the named part: the R of its RC or RL pair.
    fn partner_resistor(&self, name: &str) -> Option<(String, f64)> {
        let part = self.doc.parts.iter().find(|part| part.name == name)?;
        let nets: Vec<usize> = part
            .pin_positions()
            .iter()
            .filter_map(|pin| self.netlist.point_net.get(pin).copied())
            .collect();
        self.doc.parts.iter().find_map(|other| {
            let PartKind::Resistor { ohms, .. } = other.kind else {
                return None;
            };
            let touches = other
                .pin_positions()
                .iter()
                .filter_map(|pin| self.netlist.point_net.get(pin))
                .any(|net| nets.contains(net));
            touches.then(|| (other.name.clone(), ohms))
        })
    }

    /// A coil that shares a connection with the named part: the L of its tuned circuit.
    fn partner_inductor(&self, name: &str) -> Option<(String, f64)> {
        let part = self.doc.parts.iter().find(|part| part.name == name)?;
        let nets: Vec<usize> = part
            .pin_positions()
            .iter()
            .filter_map(|pin| self.netlist.point_net.get(pin).copied())
            .collect();
        self.doc.parts.iter().find_map(|other| {
            let PartKind::Inductor { henries, .. } = other.kind else {
                return None;
            };
            let touches = other
                .pin_positions()
                .iter()
                .filter_map(|pin| self.netlist.point_net.get(pin))
                .any(|net| nets.contains(net));
            touches.then(|| (other.name.clone(), henries))
        })
    }

    fn formula_cards(&self, ui: &mut Ui, name: &str, kind: &PartKind, live: Option<&PartLive>) {
        // What the cards say, they say with the figures of the circuit as it runs: here
        // every sentence is one that keeps its place while those change.
        use self::{live_faint as faint, live_note as note};
        // And those figures are the ones that stand above the cards: where the circuit
        // is somewhere else in every frame, what a meter reads off the part, its means
        // (`reading.rs`). A sum that is right for the one is right for the other.
        let seen = live.map(PartLive::as_read);
        let live = seen.as_ref();
        let averaged = live.is_some_and(|live| live.read.averaged);
        let across = live.map(|live| f64::from(live.read.volts));
        let through = live.map(|live| f64::from(live.read.amps));
        // What is read off the circuit as it runs is written with all three of its
        // digits whatever it is: the leakage of a diode comes to exactly 4 µA for a moment
        // and is "4.00 µA" then, or the line it stands in would be shorter in one look
        // and longer in the next. What a part is marked with is written as on the part,
        // with `format_si`.
        let volts = |value: f64| format_reading(value, "V");
        let amps = |value: f64| format_reading(value, "A");

        match *kind {
            PartKind::Unit { ref number, .. } => self.unit_cards(ui, name, crate::units::def(number), live),
            PartKind::Ground => {
                card(ui, "The reference", |ui| {
                    note(
                        ui,
                        "Ground is 0 V by definition. Every voltage on the schematic and on the \
                         scope is measured from here.",
                    );
                });
            }
            PartKind::Label { name: ref called } => {
                let called = called.trim();
                let same = self.doc.parts.iter().filter(|other| matches!(&other.kind, PartKind::Label { name: theirs } if theirs.trim() == called)).count();
                card(ui, "One wire, drawn in pieces", |ui| {
                    note(
                        ui,
                        "Every label of one name is on the same wire, as if a line were drawn from each to the others. It is for a wire that would have to cross half the drawing: a supply, a clock, the wires of a bus.",
                    );
                    note(
                        ui,
                        match same {
                            0 | 1 => format!("No other label is called {called} yet: this one joins its wire to nothing."),
                            count => format!("{count} labels are called {called}. Their wires are one."),
                        },
                    );
                    faint(ui, "Capital letters count: SCK and sck are two names.");
                });
            }
            PartKind::Sensor { sense, level } => {
                let ohms = sense.ohms(level);
                match sense {
                    crate::doc::Sense::Light => {
                        card(ui, "Light to resistance", |ui| {
                            formula(
                                ui,
                                vec![
                                    t("R = 10 kΩ × ("),
                                    frac(vec![t("lux")], vec![t("10")]),
                                    sup(")", "−0.7"),
                                ],
                            );
                            note(
                                ui,
                                format!(
                                    "At {} lux it is {}. Moonlight is about 0.2 lux, a lit room 300, an overcast day 1000. Ten times the light makes it a fifth of what it was.",
                                    format_si(level, "").trim(),
                                    format_si(ohms, "Ω")
                                ),
                            );
                        });
                        card(ui, "Making a voltage of it", |ui| {
                            formula(
                                ui,
                                vec![
                                    sub("V", "out"),
                                    t("="),
                                    sub("V", "in"),
                                    t("×"),
                                    frac(vec![sub("R", "LDR")], vec![t("R +"), sub("R", "LDR")]),
                                ],
                            );
                            note(
                                ui,
                                "A sensor that is a resistance is read with a divider: a fixed resistor above it, and the voltage taken between the two. Choose the fixed one equal to the sensor at the light you care about.",
                            );
                        });
                    }
                    crate::doc::Sense::Heat => {
                        card(ui, "Heat to resistance", |ui| {
                            formula(
                                ui,
                                vec![
                                    t("R ="),
                                    sub("R", "25"),
                                    t("×"),
                                    sup("e", "B (1/T − 1/298)"),
                                ],
                            );
                            note(
                                ui,
                                format!(
                                    "R₂₅ is 10 kΩ, B is 3950 K and T is in kelvin: °C + 273. At {} °C it is {}. Near room temperature it loses about 4 % for every degree.",
                                    format_si(level, "").trim(),
                                    format_si(ohms, "Ω")
                                ),
                            );
                        });
                    }
                }
                if let (Some(across), Some(through)) = (across, through) {
                    card(ui, "Right now", |ui| {
                        note(
                            ui,
                            format!(
                                "{} across it and {} through it: {} ÷ {} = {}.",
                                volts(across.abs()),
                                amps(through.abs()),
                                volts(across.abs()),
                                amps(through.abs()),
                                format_si(ohms, "Ω")
                            ),
                        );
                    });
                }
            }
            PartKind::Resistor { ohms, watts, .. } => {
                card(ui, "Ohm's law", |ui| {
                    formula(ui, vec![t("V = I × R")]);
                    if let (Some(v), Some(i)) = (across, through) {
                        note(
                            ui,
                            format!(
                                "{} = {} × {}",
                                volts(v.abs()),
                                amps(i.abs()),
                                format_si(ohms, "Ω")
                            ),
                        );
                    }
                });
                card(ui, "Power turned into heat", |ui| {
                    formula(
                        ui,
                        vec![
                            t("P ="),
                            sup("I", "2"),
                            t("R ="),
                            frac(vec![sup("V", "2")], vec![t("R")]),
                        ],
                    );
                    if let (Some(v), Some(live)) = (across, live) {
                        // On pulses its heat is not the square of its mean voltage over
                        // its resistance: it is what the solver summed.
                        let power = if averaged { f64::from(live.read.watts) } else { v * v / ohms };
                        note(
                            ui,
                            format!(
                                "{}, which is {} of its {} rating.",
                                format_reading(power, "W"),
                                format_percent(power / watts),
                                format_si(watts, "W")
                            ),
                        );
                    }
                });
                card(ui, "Colour bands", |ui| band_picture(ui, ohms));
            }
            PartKind::VarCap { farads, turn } => {
                let now = PartKind::var_cap_farads(farads, turn);
                card(ui, "Tuning", |ui| {
                    formula(
                        ui,
                        vec![
                            sub("f", "0"),
                            t("="),
                            frac(vec![t("1")], vec![t("2π"), sqrt(vec![t("L C")])]),
                        ],
                    );
                    match self.partner_inductor(name) {
                        Some((coil, henries)) => note(
                            ui,
                            format!(
                                "With {coil} ({}), {} tunes to {}. Turn it and the frequency moves.",
                                format_si(henries, "H"),
                                format_si(now, "F"),
                                format_si(1.0 / (TAU * (henries * now).sqrt()), "Hz")
                            ),
                        ),
                        None => note(
                            ui,
                            "Put a coil across it. Together they pick out one frequency: the \
                             one where the coil and the capacitor resist equally.",
                        ),
                    }
                    faint(
                        ui,
                        format!(
                            "It goes from {} to {}. Scroll the wheel over it to turn it.",
                            format_si(PartKind::var_cap_farads(farads, 0.0), "F"),
                            format_si(farads, "F")
                        ),
                    );
                });
            }
            PartKind::Capacitor { farads, .. } => {
                card(ui, "Charge and energy", |ui| {
                    formula(
                        ui,
                        vec![
                            t("Q = C V        E ="),
                            frac(vec![t("1")], vec![t("2")]),
                            t("C"),
                            sup("V", "2"),
                        ],
                    );
                    if let Some(v) = across {
                        note(
                            ui,
                            format!(
                                "{} holds {} and {} at {}.",
                                name,
                                format_reading(farads * v.abs(), "C"),
                                format_reading(0.5 * farads * v * v, "J"),
                                volts(v)
                            ),
                        );
                    }
                });
                if let Some((resistor, ohms)) = self.partner_resistor(name) {
                    card(ui, &format!("With {resistor}: time constant and corner"), |ui| {
                        formula(
                            ui,
                            vec![
                                t("τ = R C        "),
                                sub("f", "c"),
                                t("="),
                                frac(vec![t("1")], vec![t("2π R C")]),
                            ],
                        );
                        note(
                            ui,
                            format!(
                                "τ = {}: charged to 63 % after one τ, settled after five. \
                                 Corner frequency {}.",
                                format_si(ohms * farads, "s"),
                                format_si(1.0 / (TAU * ohms * farads), "Hz")
                            ),
                        );
                    });
                }
                if let Some(frequency) = self.source_frequency() {
                    card(ui, "Reactance", |ui| {
                        formula(
                            ui,
                            vec![
                                sub("X", "C"),
                                t("="),
                                frac(vec![t("1")], vec![t("2π f C")]),
                            ],
                        );
                        note(
                            ui,
                            format!(
                                "{} at {}. A capacitor opposes slow signals and passes fast ones.",
                                format_si(1.0 / (TAU * frequency * farads), "Ω"),
                                format_si(frequency, "Hz")
                            ),
                        );
                    });
                }
            }
            PartKind::Inductor { henries, .. } => {
                card(ui, "Energy in the field", |ui| {
                    formula(
                        ui,
                        vec![
                            t("V = L"),
                            frac(vec![t("dI")], vec![t("dt")]),
                            t("       E ="),
                            frac(vec![t("1")], vec![t("2")]),
                            t("L"),
                            sup("I", "2"),
                        ],
                    );
                    if let Some(i) = through {
                        note(
                            ui,
                            format!(
                                "{} stored at {}. Interrupt that current and the voltage jumps.",
                                format_reading(0.5 * henries * i * i, "J"),
                                amps(i)
                            ),
                        );
                    }
                });
                if let Some(frequency) = self.source_frequency() {
                    card(ui, "Reactance", |ui| {
                        formula(ui, vec![sub("X", "L"), t("= 2π f L")]);
                        note(
                            ui,
                            format!(
                                "{} at {}.",
                                format_si(TAU * frequency * henries, "Ω"),
                                format_si(frequency, "Hz")
                            ),
                        );
                    });
                }
                card(ui, "Resonance with a capacitor", |ui| {
                    formula(
                        ui,
                        vec![
                            sub("f", "0"),
                            t("="),
                            frac(vec![t("1")], vec![t("2π"), sqrt(vec![t("L C")])]),
                        ],
                    );
                });
            }
            PartKind::Battery { volts: emf, ohms } => {
                card(ui, "A real source sags under load", |ui| {
                    formula(ui, vec![t("V = E − I × r")]);
                    if let (Some(v), Some(i)) = (across, through) {
                        // Two readings and two values. With nothing drawn from it, what
                        // is at its terminals is exactly what it is marked with, and is
                        // written with all its digits all the same: where it feeds
                        // something in pulses it is that in every other look.
                        note(
                            ui,
                            format!(
                                "{} at its terminals while delivering {} (E = {}, r = {}).",
                                volts(v),
                                amps(i.abs()),
                                format_si(emf, "V"),
                                format_si(ohms, "Ω")
                            ),
                        );
                    }
                    faint(
                        ui,
                        format!(
                            "Shorted, it would push {} and heat up inside.",
                            format_si(emf / ohms.max(1e-6), "A")
                        ),
                    );
                });
            }
            PartKind::FunctionGen {
                shape,
                amplitude,
                freq,
                ohms,
                ..
            } => {
                card(ui, "Period and frequency", |ui| {
                    formula(
                        ui,
                        vec![t("T ="), frac(vec![t("1")], vec![t("f")]), t("       ω = 2π f")],
                    );
                    note(
                        ui,
                        format!(
                            "One cycle takes {}; {} peak to peak.",
                            format_si(1.0 / freq.max(1e-12), "s"),
                            format_si(2.0 * amplitude, "V")
                        ),
                    );
                });
                if shape == WaveShape::Sine {
                    card(ui, "RMS of a sine", |ui| {
                        formula(
                            ui,
                            vec![
                                sub("V", "rms"),
                                t("="),
                                frac(vec![sub("V", "peak")], vec![sqrt(vec![t("2")])]),
                            ],
                        );
                        note(
                            ui,
                            format!(
                                "{} RMS: the DC voltage that would heat a resistor as much.",
                                format_si(amplitude / 2f64.sqrt(), "V")
                            ),
                        );
                    });
                }
                card(ui, "Output resistance", |ui| {
                    note(
                        ui,
                        format!(
                            "The generator has {} inside. A load of the same value gets half \
                             the voltage that the dial says.",
                            format_si(ohms, "Ω")
                        ),
                    );
                });
            }
            PartKind::Diode { .. } | PartKind::Zener { .. } => {
                card(ui, "One-way valve", |ui| {
                    formula(
                        ui,
                        vec![
                            t("I ="),
                            sub("I", "S"),
                            t("("),
                            sup("e", "V / nVT"),
                            t("− 1)"),
                        ],
                    );
                    note(
                        ui,
                        format!(
                            "Current rises ten times for every 60 to 120 mV, so a conducting \
                             silicon diode sits near 0.6 to 0.7 V. VT = {:.1} mV at room \
                             temperature.",
                            VT * 1000.0
                        ),
                    );
                    if let (Some(v), Some(i)) = (across, through) {
                        note(ui, format!("Now: {} across, {} through.", volts(v), amps(i)));
                    }
                });
                if let PartKind::Zener { volts: zener } = *kind {
                    card(ui, "Used backwards", |ui| {
                        formula(
                            ui,
                            vec![
                                t("R ="),
                                frac(
                                    vec![sub("V", "S"), t("−"), sub("V", "Z")],
                                    vec![sub("I", "Z")],
                                ),
                            ],
                        );
                        note(
                            ui,
                            format!(
                                "In reverse it holds about {} across itself. The series \
                                 resistor takes up the rest.",
                                format_si(zener, "V")
                            ),
                        );
                    });
                }
            }
            PartKind::Led { color } => {
                let forward = color.forward_volts();
                card(ui, "The series resistor", |ui| {
                    formula(
                        ui,
                        vec![
                            t("R ="),
                            frac(
                                vec![sub("V", "S"), t("−"), sub("V", "F")],
                                vec![sub("I", "F")],
                            ),
                        ],
                    );
                    match self.supply_volts() {
                        Some(supply) if supply > forward => {
                            let exact = (supply - forward) / 0.015;
                            note(
                                ui,
                                format!(
                                    "({} − {}) / 15 mA = {}. Use {} or more.",
                                    format_si(supply, "V"),
                                    format_si(forward, "V"),
                                    format_si(exact, "Ω"),
                                    format_si(e12_at_least(exact), "Ω")
                                ),
                            );
                        }
                        Some(supply) => note(
                            ui,
                            format!(
                                "The {} supply is below the {} this colour needs: it will not \
                                 light.",
                                format_si(supply, "V"),
                                format_si(forward, "V")
                            ),
                        ),
                        None => {}
                    }
                    faint(
                        ui,
                        format!(
                            "A {} LED drops about {}. 10 to 20 mA is bright; above 30 mA it \
                             is being damaged.",
                            color.name().to_lowercase(),
                            format_si(forward, "V")
                        ),
                    );
                });
                if let Some(i) = through {
                    card(ui, "Now", |ui| {
                        let verdict = if i < 1e-4 {
                            "off"
                        } else if i < 0.005 {
                            "dim"
                        } else if i <= 0.03 {
                            "in its working range"
                        } else {
                            "overdriven"
                        };
                        note(ui, format!("{} through it: {verdict}.", amps(i)));
                    });
                }
            }
            PartKind::Switch { .. } | PartKind::PushButton { .. } => {
                card(ui, "Open or closed", |ui| {
                    note(
                        ui,
                        "Closed, it is a few milliohms and drops almost nothing. Open, no \
                         current flows and the whole voltage stands across it.",
                    );
                    if let (Some(v), Some(i)) = (across, through) {
                        note(ui, format!("Now: {} across, {} through.", volts(v), amps(i)));
                    }
                });
            }
            PartKind::Potentiometer { ohms, wiper } => {
                card(ui, "Voltage divider", |ui| {
                    formula(
                        ui,
                        vec![
                            sub("V", "out"),
                            t("="),
                            sub("V", "in"),
                            t("×"),
                            frac(
                                vec![sub("R", "2")],
                                vec![sub("R", "1"), t("+"), sub("R", "2")],
                            ),
                        ],
                    );
                    note(
                        ui,
                        format!(
                            "The wiper splits the track into {} and {}.",
                            format_si(ohms * wiper, "Ω"),
                            format_si(ohms * (1.0 - wiper), "Ω")
                        ),
                    );
                    if let Some(live) = live {
                        note(
                            ui,
                            format!(
                                "Ends at {} and {}, wiper at {}.",
                                volts(live.volts[0] as f64),
                                volts(live.volts[1] as f64),
                                volts(live.volts[2] as f64)
                            ),
                        );
                    }
                    faint(ui, "Anything connected to the wiper loads it and pulls the result down.");
                });
            }
            PartKind::Npn { .. } | PartKind::Pnp { .. } => {
                let sign = if matches!(kind, PartKind::Npn { .. }) { 1.0 } else { -1.0 };
                card(ui, "Current amplifier", |ui| {
                    formula(
                        ui,
                        vec![
                            sub("I", "C"),
                            t("= β"),
                            sub("I", "B"),
                            t("       "),
                            sub("I", "E"),
                            t("="),
                            sub("I", "C"),
                            t("+"),
                            sub("I", "B"),
                        ],
                    );
                    if let Some(live) = live {
                        let vbe = sign * (live.volts[1] - live.volts[2]) as f64;
                        let vce = sign * (live.volts[0] - live.volts[2]) as f64;
                        let ic = sign * live.amps[0] as f64;
                        let ib = sign * live.amps[1] as f64;
                        // Somewhere else in every frame, it has no one state to be named
                        // by. What its means still say is how many times the base
                        // current the collector current is: on for part of the time
                        // only, both are less by as much.
                        let region = if averaged && ib >= 1e-7 {
                            format!(
                                "It changes faster than a figure can follow. On average IC / IB = {}; the figures under this are means too.",
                                times(ic / ib)
                            )
                        } else if averaged {
                            "It changes faster than a figure can follow: the figures under this are its means.".to_owned()
                        } else if ib < 1e-7 {
                            "Cut off: no base current, so no collector current. An open switch."
                                .to_owned()
                        } else if vce < 0.3 {
                            format!(
                                "Saturated: IC / IB is only {}, far below β (about 200). A \
                                 closed switch with {} left across it.",
                                times(ic / ib),
                                volts(vce)
                            )
                        } else {
                            format!(
                                "Active: IC / IB = {}. The collector current follows the \
                                 base current.",
                                times(ic / ib)
                            )
                        };
                        note(ui, region);
                        faint(
                            ui,
                            format!(
                                "VBE = {}, VCE = {}, IB = {}, IC = {}.",
                                volts(vbe),
                                volts(vce),
                                amps(ib),
                                amps(ic)
                            ),
                        );
                    }
                });
                card(ui, "Heat", |ui| {
                    formula(ui, vec![t("P ="), sub("V", "CE"), t("×"), sub("I", "C")]);
                    faint(
                        ui,
                        "Small as a switch, where either the voltage or the current is near \
                         zero. Largest half way.",
                    );
                });
            }
            PartKind::Nmos { .. } | PartKind::Pmos { .. } => {
                let n_channel = matches!(kind, PartKind::Nmos { .. });
                let sign = if n_channel { 1.0 } else { -1.0 };
                let spec = library::mosfet(kind.part_number().unwrap_or(""), n_channel);
                let (threshold, k) = (spec.threshold, spec.k);
                card(ui, "Voltage-controlled switch", |ui| {
                    formula(
                        ui,
                        vec![
                            sub("I", "D"),
                            t("="),
                            frac(vec![t("k")], vec![t("2")]),
                            t("("),
                            sub("V", "GS"),
                            t("−"),
                            sub("V", "th"),
                            sup(")", "2"),
                        ],
                    );
                    if let Some(live) = live {
                        let vgs = sign * (live.volts[1] - live.volts[2]) as f64;
                        let vds = sign * (live.volts[0] - live.volts[2]) as f64;
                        let id = sign * live.amps[0] as f64;
                        let region = if averaged {
                            "It changes faster than a figure can follow: the figures under this are its means.".to_owned()
                        } else if vgs < threshold {
                            format!(
                                "Off: the gate is at {} and the threshold is {}.",
                                volts(vgs),
                                format_si(threshold, "V")
                            )
                        } else if vds < vgs - threshold {
                            format!(
                                "Fully on: it behaves like {} between drain and source.",
                                format_reading(1.0 / (k * (vgs - threshold)), "Ω")
                            )
                        } else {
                            "Partly on (saturation): the gate voltage sets the current.".to_owned()
                        };
                        note(ui, region);
                        faint(
                            ui,
                            format!("VGS = {}, VDS = {}, ID = {}.", volts(vgs), volts(vds), amps(id)),
                        );
                    }
                    faint(ui, "The gate takes no steady current: it is a tiny capacitor.");
                });
            }
            PartKind::OpAmp { model } => {
                card(ui, "The two rules", |ui| {
                    note(
                        ui,
                        "1. No current flows into the inputs.  2. With feedback to the minus \
                         input, the output goes wherever it must to make both inputs equal.",
                    );
                    if let Some(live) = live {
                        let difference = (live.volts[0] - live.volts[1]) as f64;
                        note(
                            ui,
                            format!(
                                "+ input {}, − input {}, {} apart. Output {}.",
                                volts(live.volts[0] as f64),
                                volts(live.volts[1] as f64),
                                volts(difference.abs()),
                                volts(live.volts[2] as f64)
                            ),
                        );
                        let spec = model.model();
                        let top = live.volts[3] as f64 - spec.drop_high;
                        let bottom = live.volts[4] as f64 + spec.drop_low;
                        let output = live.volts[2] as f64;
                        if (live.volts[3] - live.volts[4]) < 3.0 {
                            ui.label(
                                RichText::new("No supply: connect V+ and V−.").color(theme::ORANGE),
                            );
                        } else if !averaged && (output > top - 0.15 || output < bottom + 0.15) {
                            ui.label(
                                RichText::new(
                                    "The output is against a supply rail: it is clipping, and \
                                     rule 2 no longer holds.",
                                )
                                .color(theme::ORANGE),
                            );
                        }
                    }
                });
                card(ui, "Gain set by two resistors", |ui| {
                    formula(
                        ui,
                        vec![
                            t("inverting:  −"),
                            frac(vec![sub("R", "f")], vec![sub("R", "in")]),
                        ],
                    );
                    formula(
                        ui,
                        vec![
                            t("non-inverting:  1 +"),
                            frac(vec![sub("R", "f")], vec![sub("R", "g")]),
                        ],
                    );
                    let spec = model.model();
                    faint(
                        ui,
                        format!(
                            "{}: gain × bandwidth {}, slew rate {:.1} V/µs.",
                            model.name(),
                            format_si(spec.gbw, "Hz"),
                            spec.slew / 1e6
                        ),
                    );
                });
            }
            PartKind::Voltmeter => {
                card(ui, "A real voltmeter", |ui| {
                    note(
                        ui,
                        "It has 10 MΩ between its probes. Across a few kilohms that changes \
                         nothing; across megohms the reading drops, because the meter has \
                         become part of the circuit.",
                    );
                    faint(ui, "The reading is the average, as a multimeter on DC shows it.");
                });
            }
            PartKind::Ammeter => {
                card(ui, "A real ammeter", |ui| {
                    note(
                        ui,
                        "It goes in series, in the path of the current, and has 0.1 Ω. Never \
                         connect one across a source: it is almost a short circuit.",
                    );
                });
            }
            PartKind::IrPair { near } => {
                let led = live.map(|live| live.amps[0] as f64);
                let back = live.map(|live| live.amps[2] as f64);
                card(ui, "The light it sends", |ui| {
                    formula(
                        ui,
                        vec![
                            sub("I", "LED"),
                            t("="),
                            frac(vec![sub("V", "supply"), t("− 1.2 V")], vec![t("R")]),
                        ],
                    );
                    note(
                        ui,
                        "The infrared LED drops about 1.2 V, less than a red one, and its light cannot be \
                         seen: a phone camera shows it. 20 mA is plenty; with 5 V that is 220 Ω.",
                    );
                    if let Some(led) = led {
                        faint(ui, format!("Now: {} through the LED.", amps(led.abs())));
                    }
                });
                card(ui, "What comes back", |ui| {
                    formula(
                        ui,
                        vec![
                            sub("I", "C"),
                            t("≈"),
                            sub("I", "LED"),
                            t("× 10 % × how near"),
                        ],
                    );
                    note(
                        ui,
                        format!(
                            "The transistor lets through a current set by the light that falls on it, and by \
                             nothing else: it has no base lead. At its best, a white card 2.5 mm away, a tenth \
                             of the LED's current comes back. Here the card is at {:.0} %.",
                            near * 100.0
                        ),
                    );
                    if let Some(back) = back {
                        faint(ui, format!("Now: {} through the transistor.", amps(back.abs())));
                    }
                });
                card(ui, "Making a voltage of it", |ui| {
                    formula(
                        ui,
                        vec![
                            sub("V", "out"),
                            t("="),
                            sub("V", "supply"),
                            t("−"),
                            sub("I", "C"),
                            t("×"),
                            sub("R", "C"),
                        ],
                    );
                    note(
                        ui,
                        "A resistor from the supply to the collector turns the current into a voltage: high \
                         with nothing in front, falling as something comes near. 10 kΩ makes it fall all the \
                         way with half a milliamp. Black swallows infrared, white sends it back: that is how \
                         a robot follows a line.",
                    );
                });
            }
            // These have panels of their own.
            PartKind::Board { .. }
            | PartKind::Esp { .. }
            | PartKind::Oled
            | PartKind::Tiny { .. }
            | PartKind::Pic { .. }
            | PartKind::Programmer { .. }
            | PartKind::Seat { .. } => {}
            PartKind::Crystal { hertz } => {
                card(ui, "A clock that keeps time", |ui| {
                    formula(ui, vec![sub("t", "beat"), t("="), frac(vec![t("1")], vec![t("f")])]);
                    note(
                        ui,
                        format!(
                            "A slice of quartz rings at one frequency and no other: this one at {}, a beat every {}. A chip counts those beats, and that is all the time it knows. It is right to a few parts in a hundred thousand, where a resistor and a capacitor are right to a few in a hundred.",
                            format_si(hertz, "Hz"),
                            format_si(1.0 / hertz, "s")
                        ),
                    );
                });
                card(ui, "The two small capacitors", |ui| {
                    formula(
                        ui,
                        vec![sub("C", "1"), t("="), sub("C", "2"), t("= 2 × ("), sub("C", "L"), t("−"), sub("C", "stray"), t(")")],
                    );
                    note(
                        ui,
                        "A crystal is made to ring with a certain capacitance across it, its load, often 18 pF. A capacitor from each leg to ground makes it: twice the load less the 5 pF or so of the board, which is where the usual 22 pF comes from.",
                    );
                });
            }
            PartKind::Buzzer { active, smd } => {
                let rated = crate::doc::buzzer_hertz(smd);
                if active {
                    card(ui, "It makes its own tone", |ui| {
                        note(
                            ui,
                            format!(
                                "An active buzzer has a small oscillator inside. Give it its voltage the right way round and it sounds at {}; take it away and it stops. On, off: it needs nothing else, and can do nothing else.",
                                format_si(rated, "Hz")
                            ),
                        );
                    });
                    card(ui, "What it draws", |ui| {
                        formula(ui, vec![t("I ≈"), frac(vec![t("5 V")], vec![t("200 Ω")]), t("= 25 mA")]);
                        note(
                            ui,
                            "That is more than a pin of a chip should give for long. Switch it with a transistor: the pin through 1 kΩ to the base, the buzzer between the supply and the collector.",
                        );
                    });
                } else {
                    card(ui, "It sounds as it is driven", |ui| {
                        formula(ui, vec![t("f ="), frac(vec![t("1")], vec![t("T")])]);
                        note(
                            ui,
                            format!(
                                "A passive buzzer is a small speaker. A steady voltage only makes it click once. Switch the voltage on and off, and it sounds at the frequency of the switching: 1000 times a second is a note of 1 kHz. It is loudest near {}, the frequency it is built for.",
                                format_si(rated, "Hz")
                            ),
                        );
                    });
                    card(ui, "Driving it", |ui| {
                        note(
                            ui,
                            "From a chip, tone(pin, 1000) makes the square wave. Without a chip, two transistors that take turns do it: the multivibrator. Its coil is only a few tens of ohms, so it too wants a transistor or a resistor in series.",
                        );
                    });
                }
                if let Some(live) = live {
                    if live.loud > 0.02 {
                        card(ui, "Right now", |ui| {
                            note(ui, format!("Sounding at {}.", format_si(live.pitch as f64, "Hz")));
                        });
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reading_of_three_whole_digits_is_given_the_room_of_a_point() {
        let room = ROOM_OF_A_POINT;
        assert_eq!(evened("127 µW, which is 0.05 % of its 250 mW rating."), format!("{room}127 µW, which is 0.05 % of its {room}250 mW rating."));
        // One with a point has it already, whatever comes after the point.
        assert_eq!(evened("97.4 µW at 0.127 V, or 12.5 mA"), "97.4 µW at 0.127 V, or 12.5 mA");
        // The room goes in front of its sign.
        assert_eq!(evened("Ends at -225 V and 5.84 V."), format!("Ends at {room}-225 V and 5.84 V."));
        // Names, and numbers of other lengths, are left alone.
        assert_eq!(evened("R100 and LED123 carry 20 mA of 1\u{a0}000 or 2024."), "R100 and LED123 carry 20 mA of 1\u{a0}000 or 2024.");
        assert_eq!(evened("(100 Ω)"), format!("({room}100 Ω)"));
    }

    #[test]
    fn a_reading_keeps_its_unit_while_it_swings() {
        let mut kept = Vec::new();
        let says = |kept: &mut Vec<Kept>, text: &str, clock: f64| settled(text, kept, clock);
        assert_eq!(says(&mut kept, "Charging: 1.20 mA flows, and it holds 3.40 V now.", 0.0), "Charging: 1.20 mA flows, and it holds 3.40 V now.");
        // Smaller for a moment: still in milliamperes, and as wide as before.
        assert_eq!(says(&mut kept, "Charging: 850 µA flows, and it holds 3.41 V now.", 0.1), "Charging: 0.85 mA flows, and it holds 3.41 V now.");
        assert_eq!(says(&mut kept, "Charging: 12.5 µA flows, and it holds 3.42 V now.", 0.2), "Charging: 0.01 mA flows, and it holds 3.42 V now.");
        assert_eq!(says(&mut kept, "Charging: 0 A flows, and it holds 0 V now.", 0.3), "Charging: 0.00 mA flows, and it holds 0.00 V now.");
        // Back in its own unit: nothing to do.
        assert_eq!(says(&mut kept, "Charging: 2.05 mA flows, and it holds 3.43 V now.", 0.4), "Charging: 2.05 mA flows, and it holds 3.43 V now.");
        // Small for good: after three seconds it is written in the smaller unit.
        assert_eq!(says(&mut kept, "Charging: 850 µA flows, and it holds 3.44 V now.", 2.0), "Charging: 0.85 mA flows, and it holds 3.44 V now.");
        let room = ROOM_OF_A_POINT;
        assert_eq!(says(&mut kept, "Charging: 850 µA flows, and it holds 3.44 V now.", 3.6), format!("Charging: {room}850 µA flows, and it holds 3.44 V now."));
        // Grown past its unit: the larger one at once.
        assert_eq!(says(&mut kept, "Charging: 1.20 mA flows, and it holds 3.45 V now.", 3.7), "Charging: 1.20 mA flows, and it holds 3.45 V now.");
    }

    #[test]
    fn nothing_is_remembered_of_a_reading_that_begins_at_nought() {
        // A resistor of a circuit that blinks, looked at first while nothing flows.
        let mut kept = Vec::new();
        assert_eq!(settled("0 V = 0 A × 220 Ω", &mut kept, 0.0), "0 V = 0 A × 220 Ω");
        assert_eq!(settled("1.34 V = 6.09 mA × 220 Ω", &mut kept, 0.5), "1.34 V = 6.09 mA × 220 Ω");
        // From then on nought is as wide as what flows; and the value of the part, which
        // never changes, gets no room it does not need.
        assert_eq!(settled("0 V = 0 A × 220 Ω", &mut kept, 1.0), "0.00 V = 0.00 mA × 220 Ω");
        assert_eq!(settled("1.34 V = 6.09 mA × 220 Ω", &mut kept, 1.5), "1.34 V = 6.09 mA × 220 Ω");
        // Nought for good is written plainly again.
        assert_eq!(settled("0 V = 0 A × 220 Ω", &mut kept, 6.0), "0 V = 0 A × 220 Ω");
    }

    #[test]
    fn a_reading_keeps_the_room_of_its_sign_and_values_are_left_alone() {
        let mut kept = Vec::new();
        let (sign, room) = (ROOM_OF_A_SIGN, ROOM_OF_A_POINT);
        assert_eq!(settled("Ends at -2.25 V and 5.84 V.", &mut kept, 0.0), "Ends at -2.25 V and 5.84 V.");
        assert_eq!(settled("Ends at 2.25 V and 5.84 V.", &mut kept, 0.1), format!("Ends at {sign}2.25 V and 5.84 V."));
        // Three whole digits, below nought: the room of a point, then the sign.
        assert_eq!(settled("Ends at -225 V and 5.84 V.", &mut kept, 0.2), format!("Ends at {room}-225 V and 5.84 V."));
        // Long after it was last below nought, it has no more room than it needs.
        assert_eq!(settled("Ends at 2.25 V and 5.84 V.", &mut kept, 4.0), "Ends at 2.25 V and 5.84 V.");
        // What a part is marked with, a name, a time in minutes: as they are.
        let mut kept = Vec::new();
        let plain = "R1 is 4.7 kΩ, 220 Ω or 1 MΩ, of its 250 mW rating, for 1 min or 3 km.";
        assert_eq!(settled(plain, &mut kept, 0.0), plain);
        assert_eq!(settled(plain, &mut kept, 9.0), plain);
        // A share in per cent is a reading too.
        let mut kept = Vec::new();
        assert_eq!(settled("which is 96.1 % of it", &mut kept, 0.0), "which is 96.1 % of it");
        assert_eq!(settled("which is 100 % of it", &mut kept, 0.1), format!("which is {room}100 % of it"));
    }

    #[test]
    fn a_share_in_whole_per_cent_keeps_the_room_of_the_figures_it_had() {
        // The light of a lamp, which is said in whole per cent, on its way past a hundred.
        let mut kept = Vec::new();
        let (figure, point) = (ROOM_OF_A_SIGN, ROOM_OF_A_POINT);
        assert_eq!(settled("Glowing with 99 % of its light.", &mut kept, 0.0), "Glowing with 99 % of its light.");
        // Wider at once, for it could not be written in as little room.
        assert_eq!(settled("Glowing with 100 % of its light.", &mut kept, 0.1), format!("Glowing with {point}100 % of its light."));
        // And back: as wide as it was, so that nothing after it moves.
        assert_eq!(settled("Glowing with 99 % of its light.", &mut kept, 0.2), format!("Glowing with {point}{figure}99 % of its light."));
        assert_eq!(settled("Glowing with 7 % of its light.", &mut kept, 0.3), format!("Glowing with {point}{figure}{figure}7 % of its light."));
        assert_eq!(settled("Glowing with 7 % of its light.", &mut kept, 2.9), format!("Glowing with {point}{figure}{figure}7 % of its light."));
        // Small for long enough, it has no more room than it needs; and then the room of
        // the two figures it has now and then.
        assert_eq!(settled("Glowing with 7 % of its light.", &mut kept, 4.0), "Glowing with 7 % of its light.");
        assert_eq!(settled("Glowing with 12 % of its light.", &mut kept, 4.1), "Glowing with 12 % of its light.");
        assert_eq!(settled("Glowing with 7 % of its light.", &mut kept, 4.2), format!("Glowing with {figure}7 % of its light."));
        // The value of a part is no reading, and one that was changed gets no room for
        // the figures it had: its point, as every reading that moves.
        let mut kept = Vec::new();
        assert_eq!(settled("5 V across 100 Ω", &mut kept, 0.0), "5 V across 100 Ω");
        assert_eq!(settled("5 V across 47 Ω", &mut kept, 0.1), "5 V across 47 Ω");
        assert_eq!(settled("5 V across 100 Ω", &mut kept, 0.2), format!("5 V across {point}100 Ω"));
    }
}
