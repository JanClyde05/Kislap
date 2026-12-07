//! Who made Kislap, and the window that says so.
//!
//! Its creator asked to be named in the application, as something to leave to the students
//! who use it after him. His name is written once, as the `authors` of the package in the
//! workspace's `Cargo.toml`, and everything that shows it takes it from there: this window,
//! the opening, the line on an empty canvas and the properties of the executable.
//!
//! In this window his name arrives the way the mark does: as Morse code, on a tape, decoded
//! letter by letter.

use crate::app::App;
use crate::icons::{self, Icon};
use crate::mascot;
use crate::sound::Sound;
use crate::theme;
use egui::text::LayoutJob;
use egui::{Color32, FontId, Frame, Margin, Pos2, Rect, RichText, Sense, TextFormat, Ui};

/// The creator of the application.
pub const CREATOR: &str = env!("CARGO_PKG_AUTHORS");
/// Those it was made for.
pub const CHAPTER: &str = "JIECEP - CSU";
/// The year it was first made.
pub const YEAR: &str = "2026";
/// Where the creator can be reached: his profile on Facebook.
pub const CONTACT: &str = "https://www.facebook.com/profile.php?id=61586341401672";
/// Where the application is to be had: said at the end of the film that shows it.
pub const SITE: &str = "kislap-circuit-lab.netlify.app";
/// Where its source is kept, for whoever wants to read it or to mend it.
pub const SOURCE: &str = "https://github.com/JanClyde05/Kislap";
/// What it keeps and what it sends, written out.
pub const PRIVACY: &str = "https://github.com/JanClyde05/Kislap/blob/main/docs/PRIVACY.md";

/// A letter in Morse code, as dots and dashes.
fn morse(letter: char) -> &'static str {
    match letter.to_ascii_uppercase() {
        'A' => ".-",
        'B' => "-...",
        'C' => "-.-.",
        'D' => "-..",
        'E' => ".",
        'F' => "..-.",
        'G' => "--.",
        'H' => "....",
        'I' => "..",
        'J' => ".---",
        'K' => "-.-",
        'L' => ".-..",
        'M' => "--",
        'N' => "-.",
        'O' => "---",
        'P' => ".--.",
        'Q' => "--.-",
        'R' => ".-.",
        'S' => "...",
        'T' => "-",
        'U' => "..-",
        'V' => "...-",
        'W' => ".--",
        'X' => "-..-",
        'Y' => "-.--",
        'Z' => "--..",
        _ => "",
    }
}

/// A text as a Morse tape: for every letter, where its code starts (in units of one dot),
/// and the length of the whole tape. A dash is three units, the gap inside a letter one,
/// between letters three and between words seven.
fn tape(text: &str) -> (Vec<(char, f32)>, f32) {
    let mut letters = Vec::new();
    let mut at = 0.0f32;
    let mut pending = 0.0f32;
    for letter in text.chars() {
        let code = morse(letter);
        if code.is_empty() {
            pending = 7.0;
            continue;
        }
        at += pending;
        letters.push((letter, at));
        let marks: f32 = code.chars().map(|mark| if mark == '-' { 3.0 } else { 1.0 }).sum();
        at += marks + (code.len() - 1) as f32;
        pending = 3.0;
    }
    (letters, at)
}

/// Text in one or more styles, each line of it centred in the width there is.
fn centred(ui: &mut Ui, pieces: &[(&str, FontId, Color32)], line_height: f32) {
    let width = ui.available_width();
    let mut job = LayoutJob::default();
    for (text, font, color) in pieces {
        job.append(
            text,
            0.0,
            TextFormat {
                font_id: font.clone(),
                color: *color,
                line_height: Some(line_height),
                ..TextFormat::default()
            },
        );
    }
    job.wrap.max_width = width;
    job.halign = egui::Align::Center;
    let galley = ui.fonts(|fonts| fonts.layout_job(job));
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, galley.size().y), Sense::hover());
    // A centred galley is laid out around x = 0.
    ui.painter()
        .galley(Pos2::new(rect.center().x, rect.top()), galley, Color32::WHITE);
}

fn words(ui: &mut Ui, text: &str, size: f32, color: Color32) {
    ui.label(
        RichText::new(text)
            .font(theme::body(size))
            .line_height(Some((size * 1.42).round()))
            .color(color),
    );
}

/// A few words that open a page in the browser when they are pressed.
pub(crate) fn link(ui: &mut Ui, label: &str, address: &str) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(label.to_owned(), theme::body(12.0), theme::TEXT_DIM);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(galley.size().x + 17.0, 20.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let ink = theme::mix(theme::TEXT_DIM, Color32::WHITE, hover);
        let top = (rect.center().y - 0.5 * galley.size().y).round();
        let wide = galley.size().x;
        ui.painter().galley_with_override_text_color(Pos2::new(rect.left(), top), galley, ink);
        icons::paint(
            ui.painter(),
            Rect::from_center_size(Pos2::new(rect.left() + wide + 10.0, rect.center().y), egui::vec2(9.0, 9.0)),
            Icon::Link,
            ink,
        );
    }
    if response.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(address));
    }
    response.on_hover_text(address)
}

/// "Created by ... for the students of ...", on one line, for the foot of an empty canvas.
pub fn credit_line(ui: &mut Ui) {
    centred(
        ui,
        &[
            ("Created by ", theme::body(12.0), theme::TEXT_FAINT),
            (CREATOR, theme::medium(12.0), theme::TEXT_DIM),
            (
                &format!(" for the students of {CHAPTER}"),
                theme::body(12.0),
                theme::TEXT_FAINT,
            ),
        ],
        16.0,
    );
}

/// The creator's name, arriving as Morse code. A tape of dots and dashes is printed from
/// the left; each letter of the name appears above it as its code is complete. `age` is the
/// time since the window opened. Returns how many letters have been decoded.
fn signed_name(ui: &mut Ui, age: f32) -> usize {
    const START: f32 = 0.35;
    /// Units of tape printed in a second.
    const SPEED: f32 = 95.0;
    let font = theme::heading(29.0);
    let whole = ui
        .painter()
        .layout_no_wrap(CREATOR.to_owned(), font.clone(), Color32::WHITE);
    let (letters, length) = tape(CREATOR);
    let width = ui.available_width();
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(width, whole.size().y + 20.0), Sense::hover());
    let painter = ui.painter();
    let head = ((age - START) * SPEED).clamp(0.0, length);
    let finished = head >= length;

    // The tape, under the name, as wide as there is room for.
    let unit = (width / length).min(2.6);
    let tape_left = rect.left();
    let tape_y = rect.top() + whole.size().y + 9.0;
    let settled = theme::ease_out((age - START - length / SPEED) / 0.5);
    let ink = theme::with_alpha(theme::GOLD, 0.95 - 0.4 * settled);
    for (letter, start) in &letters {
        let mut at = *start;
        for mark in morse(*letter).chars() {
            let long = if mark == '-' { 3.0 } else { 1.0 };
            if head >= at + long {
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(tape_left + at * unit, tape_y),
                        Pos2::new(tape_left + (at + long) * unit, tape_y + (unit * 1.05).max(2.0)),
                    ),
                    1.0,
                    ink,
                );
            }
            at += long + 1.0;
        }
    }
    // The point where the tape is being printed.
    if !finished && age > START {
        painter.circle_filled(
            Pos2::new(tape_left + head * unit, tape_y + 1.2),
            2.6,
            Color32::WHITE,
        );
    }

    // The name: a letter is there once the tape has passed the end of its code.
    let mut decoded = 0;
    let mut letter_index = 0;
    for glyph in &whole.rows[0].glyphs {
        if glyph.chr.is_whitespace() {
            continue;
        }
        let Some((letter, start)) = letters.get(letter_index) else {
            break;
        };
        letter_index += 1;
        let code = morse(*letter);
        let marks: f32 = code.chars().map(|mark| if mark == '-' { 3.0 } else { 1.0 }).sum();
        let end = start + marks + (code.len() - 1) as f32;
        let since = age - START - end / SPEED;
        if since <= 0.0 {
            continue;
        }
        decoded += 1;
        let shown = theme::ease_out(since / 0.22);
        painter.text(
            Pos2::new(rect.left() + glyph.pos.x, rect.top() + 5.0 * (1.0 - shown)),
            egui::Align2::LEFT_TOP,
            glyph.chr,
            font.clone(),
            theme::with_alpha(Color32::WHITE, shown),
        );
    }
    decoded
}

/// One line about the creator, with its picture.
fn fact(ui: &mut Ui, icon: Icon, text: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), Sense::hover());
        ui.painter().rect_filled(rect, 7.0, theme::PANEL_RAISED);
        icons::paint(ui.painter(), rect.shrink(6.0), icon, theme::TEXT);
        ui.label(
            RichText::new(text)
                .font(theme::body(12.5))
                .color(theme::TEXT),
        );
    });
}

/// Who Kisla is: herself, doing everything she does one thing after another, and a few
/// words. `chosen` is the film that was asked for with the arrows, if one was; what is
/// returned is the film to show from now on, when an arrow is pressed.
fn guide_card(ui: &mut Ui, age: f64, chosen: Option<usize>) -> Option<usize> {
    let films = mascot::Act::ALL;
    // Left alone she goes through all of them, three seconds each.
    let showing = chosen.unwrap_or((age / 3.0).floor() as usize) % films.len();
    let mut wanted = None;
    Frame::new()
        .fill(theme::PANEL_RAISED)
        .corner_radius(12.0)
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (stage, _) = ui.allocate_exact_size(egui::vec2(92.0, 112.0), Sense::hover());
                // A little light behind her, so that her dark hair is seen.
                theme::glow(ui.painter(), stage.center(), 62.0, theme::GOLD, 0.16);
                mascot::draw(
                    &ui.painter().with_clip_rect(stage.expand2(egui::vec2(4.0, 6.0))),
                    Pos2::new(stage.center().x, stage.bottom()),
                    3.0,
                    &films[showing].pose(age),
                    1.0,
                );
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.label(
                        RichText::new(mascot::NAME)
                            .font(theme::medium(14.5))
                            .color(Color32::WHITE),
                    );
                    words(
                        ui,
                        "She gives the lessons, and watches from her room what you build. Her \
                         name is Kislap with its last letter left off.",
                        11.5,
                        theme::TEXT_DIM,
                    );
                    ui.add_space(2.0);
                    // Everything she does, to go through with the arrows.
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        if icons::step(ui, Icon::Left, "What she does before this", true).clicked() {
                            wanted = Some((showing + films.len() - 1) % films.len());
                        }
                        if icons::step(ui, Icon::Right, "What she does after this", true).clicked() {
                            wanted = Some((showing + 1) % films.len());
                        }
                    });
                    words(
                        ui,
                        &format!("{}  ·  {} of {}", films[showing].name(), showing + 1, films.len()),
                        11.0,
                        theme::TEXT_FAINT,
                    );
                });
            });
        });
    wanted
}

/// The square code that takes a phone to the creator's profile: dark on a white tile, as a
/// camera expects it.
fn contact_code(ui: &mut Ui, side: f32) {
    let (tile, _) = ui.allocate_exact_size(egui::vec2(side, side), Sense::hover());
    ui.painter().rect_filled(tile, 9.0, Color32::WHITE);
    let Ok(code) = qrcodegen::QrCode::encode_text(CONTACT, qrcodegen::QrCodeEcc::Medium) else {
        return;
    };
    let count = code.size();
    // Whole pixels for every module, and the quiet border a reader needs.
    let module = ((side - 18.0) / count as f32).floor().max(1.0);
    let origin = Pos2::new(
        (tile.center().x - 0.5 * module * count as f32).round(),
        (tile.center().y - 0.5 * module * count as f32).round(),
    );
    let mut mesh = egui::Mesh::default();
    for y in 0..count {
        for x in 0..count {
            if code.get_module(x, y) {
                mesh.add_colored_rect(
                    Rect::from_min_size(
                        origin + egui::vec2(x as f32 * module, y as f32 * module),
                        egui::vec2(module, module),
                    ),
                    Color32::from_rgb(9, 9, 11),
                );
            }
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}

impl App {
    pub(crate) fn open_about(&mut self) {
        self.about_open = true;
        self.about_opened = self.clock;
        self.about_decoded = 0;
        self.about_film = None;
    }

    /// The About window: what this is on the left, who made it on the right. It closes on its
    /// button, on Escape and on a click outside it.
    pub(crate) fn about_ui(&mut self, ctx: &egui::Context) {
        let age = self.clock - self.about_opened;
        let shown = theme::ease_out((age / 0.16) as f32);
        let frame = Frame::new()
            .fill(theme::with_alpha(theme::PANEL, shown))
            .corner_radius(16.0)
            .inner_margin(Margin::symmetric(34, 30));
        let modal = egui::Modal::new(egui::Id::new("about"))
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha((150.0 * shown) as u8));
        let mut close = false;
        let mut decoded = 0;
        let mut about_film = self.about_film;
        let response = modal.show(ctx, |ui| {
            if shown < 1.0 {
                ui.set_opacity(shown);
            }
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 44.0;

                // The application.
                ui.vertical(|ui| {
                    ui.set_width(268.0);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    // The mark, keyed in as Morse each time the window opens.
                    let (mark, _) = ui.allocate_exact_size(egui::vec2(108.0, 26.0), Sense::hover());
                    icons::logo(
                        ui.painter(),
                        mark.center(),
                        108.0,
                        theme::TEXT,
                        theme::GOLD,
                        ((age - 0.12) / 0.66) as f32,
                    );
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new("Kislap")
                            .font(theme::heading_bold(42.0))
                            .color(Color32::WHITE),
                    );
                    words(ui, "A live circuit lab", 13.5, theme::TEXT_DIM);
                    ui.add_space(20.0);
                    words(
                        ui,
                        "Kislap is Filipino for a spark. The mark is K in Morse code, a spark \
                         between two contacts and a junction on a wire.",
                        12.5,
                        theme::TEXT_DIM,
                    );
                    ui.add_space(14.0);
                    words(
                        ui,
                        &format!(
                            "Version {}, {}. Built in Rust with egui and wgpu. Set in Plus \
                             Jakarta Sans and JetBrains Mono, under the SIL Open Font License.",
                            crate::edition::version(),
                            crate::edition::name()
                        ),
                        11.5,
                        theme::TEXT_FAINT,
                    );
                    ui.add_space(8.0);
                    // His rule, where whoever was made to pay for a copy will read it.
                    words(
                        ui,
                        "Kislap is free and may not be sold. If you paid for it, ask for your \
                         money back.",
                        11.5,
                        theme::TEXT_DIM,
                    );
                    // Where nobody is signed in: that there is more, and for whom.
                    if !crate::edition::club() {
                        ui.add_space(8.0);
                        words(
                            ui,
                            &format!("There is more for the members of the Arcade Club of {CHAPTER}. They sign in under File."),
                            11.5,
                            theme::TEXT_DIM,
                        );
                    }
                    ui.add_space(16.0);
                    if let Some(film) = guide_card(ui, age, about_film) {
                        about_film = Some(film);
                    }
                });

                // Its creator.
                ui.vertical(|ui| {
                    ui.set_width(388.0);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    words(ui, "Created by", 12.5, theme::TEXT_DIM);
                    ui.add_space(2.0);
                    decoded = signed_name(ui, age as f32);
                    ui.add_space(4.0);
                    words(
                        ui,
                        &format!("for the students of {CHAPTER}, {YEAR}"),
                        12.5,
                        theme::TEXT_DIM,
                    );
                    ui.add_space(16.0);
                    ui.spacing_mut().item_spacing.y = 6.0;
                    fact(ui, Icon::Cap, "Electronics engineering, Cagayan State University");
                    fact(ui, Icon::People, "A member of JIECEP - CSU, the chapter it is for");
                    fact(ui, Icon::Spark, "Made so that a first circuit costs nothing to try");
                    ui.add_space(10.0);

                    // Where to reach him.
                    Frame::new()
                        .fill(theme::PANEL_RAISED)
                        .corner_radius(12.0)
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 14.0;
                                contact_code(ui, 122.0);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 4.0;
                                    ui.label(
                                        RichText::new("Say hello")
                                            .font(theme::medium(13.5))
                                            .color(Color32::WHITE),
                                    );
                                    words(
                                        ui,
                                        "A question, an idea, something that went wrong: \
                                         message him on Facebook. Point a phone at the square, \
                                         or press the button.",
                                        12.0,
                                        theme::TEXT_DIM,
                                    );
                                    ui.add_space(2.0);
                                    if facebook_button(ui).clicked() {
                                        ctx.open_url(egui::OpenUrl::new_tab(CONTACT));
                                    }
                                });
                            });
                        });
                    // It is open source: where its source is, and what it does with what
                    // is typed into it.
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 18.0;
                        link(ui, "Its source, on GitHub", SOURCE);
                        link(ui, "Kislap and your privacy", PRIVACY);
                    });
                });
            });
            ui.add_space(18.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = RichText::new("Close").font(theme::medium(12.5));
                if ui
                    .add(egui::Button::new(label).min_size(egui::vec2(104.0, 30.0)))
                    .clicked()
                {
                    close = true;
                }
                ui.add_space(6.0);
                icons::keycap(ui, "Esc");
            });
        });
        // A quiet tick for every letter that comes off the tape.
        if decoded > self.about_decoded {
            self.audio.play_in(Sound::Tick, 0.0, 0.5);
        }
        self.about_decoded = decoded;
        self.about_film = about_film;
        self.spot("about", response.response.rect);
        if close || response.should_close() {
            self.about_open = false;
        }
    }
}

/// The button that opens the creator's profile on Facebook.
fn facebook_button(ui: &mut Ui) -> egui::Response {
    let label = "Open his Facebook profile";
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::medium(12.5), Color32::WHITE);
    let size = egui::vec2(galley.size().x + 68.0, 32.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let press = ui.ctx().animate_bool_with_time(
            response.id.with("press"),
            response.is_pointer_button_down_on(),
            0.08,
        );
        let rect = rect.shrink(press);
        ui.painter().rect_filled(
            rect,
            8.0,
            theme::mix(theme::PANEL_HOVER, Color32::from_rgb(52, 52, 58), hover),
        );
        icons::facebook(ui.painter(), rect.left_center() + egui::vec2(18.0, 0.0), 9.0);
        ui.painter().galley(
            Pos2::new(rect.left() + 34.0, rect.center().y - 0.5 * galley.size().y),
            galley,
            Color32::WHITE,
        );
        icons::paint(
            ui.painter(),
            Rect::from_center_size(rect.right_center() - egui::vec2(16.0, 0.0), egui::vec2(12.0, 12.0)),
            Icon::Link,
            theme::mix(theme::TEXT_DIM, Color32::WHITE, hover),
        );
    }
    response.on_hover_text(CONTACT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_creator_is_named_in_the_package() {
        // The name comes from `authors` in the workspace's Cargo.toml. If that entry is
        // removed, the About window, the opening, the empty canvas and the executable lose
        // his name.
        assert_eq!(CREATOR, "Jan Clyde Talosig");
        assert!(!crate::edition::version().is_empty());
        assert!(CONTACT.starts_with("https://www.facebook.com/"));
        // The page about privacy and the file that says where the club keeps its list
        // are in the project the source is in.
        let project = SOURCE.strip_prefix("https://github.com/").expect("the source is on GitHub");
        assert!(PRIVACY.starts_with(&format!("{SOURCE}/blob/main/")), "{PRIVACY}");
        assert_eq!(crate::club::WHERE, format!("https://raw.githubusercontent.com/{project}/main/club.json"));
    }

    #[test]
    fn a_name_becomes_a_morse_tape() {
        // K is dash dot dash: nine units, as the mark is.
        let (letters, length) = tape("K");
        assert_eq!(letters, vec![('K', 0.0)]);
        assert_eq!(length, 9.0);
        // "E T": one unit, a gap of seven between the words, three units.
        let (letters, length) = tape("E T");
        assert_eq!(letters, vec![('E', 0.0), ('T', 8.0)]);
        assert_eq!(length, 11.0);
        // Every letter of the creator's name has a code, and the tape is as long as worked
        // out by hand: 29 + 7 + 53 + 7 + 63 units.
        let (letters, length) = tape(CREATOR);
        assert_eq!(letters.len(), CREATOR.chars().filter(|c| c.is_alphabetic()).count());
        assert_eq!(length, 159.0);
        // The profile fits a square code a phone can read.
        assert!(qrcodegen::QrCode::encode_text(CONTACT, qrcodegen::QrCodeEcc::Medium).is_ok());
    }
}
