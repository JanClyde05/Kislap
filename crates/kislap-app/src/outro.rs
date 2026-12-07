//! The closing: what is seen between asking to leave and the window going.
//!
//! The opening ends with a ring of light widening from the mark while the mark goes to its
//! place in the top bar. The closing is that the other way about, and short. The dark comes
//! in from the corners and stops as a ring; the mark leaves the top bar for the middle of
//! it; Kisla comes, waves and says goodbye; then the ring closes on the dot of the mark,
//! which is the last light, and it goes out. A second and a half, and a key or a click
//! ends it at once. A run that nobody watches leaves without it.

use crate::app::App;
use crate::mascot;
use crate::sound::Sound;
use crate::theme;
use egui::{Align2, Color32, Pos2, Rect, Sense, Stroke};

/// How long the closing takes, in seconds.
const LENGTH: f64 = 1.62;
/// The dark has closed in to a ring, and the mark is in the middle of it.
const GATHERED: f64 = 0.50;
/// Kisla comes.
const GUIDE: f64 = 0.40;
/// The ring begins to close on the dot.
const CLOSE: f64 = 1.16;
/// Only the dot is left.
const DOT: f64 = 1.40;

const WARM: Color32 = Color32::from_rgb(255, 232, 160);

#[derive(Default)]
pub struct Outro {
    /// When leaving began, by the clock of the application.
    began: Option<f64>,
    /// A moment the closing is held at, in seconds from its start, for a picture of it to
    /// be taken: a script asks for that.
    pub held: Option<f64>,
}

impl Outro {
    /// Whether the closing is on the screen.
    pub fn showing(&self) -> bool {
        self.began.is_some() || self.held.is_some()
    }
}

fn in_out(amount: f32) -> f32 {
    let amount = amount.clamp(0.0, 1.0);
    amount * amount * (3.0 - 2.0 * amount)
}

/// How far between two moments `now` is, from 0 to 1.
fn between(now: f64, from: f64, to: f64) -> f32 {
    (((now - from) / (to - from)) as f32).clamp(0.0, 1.0)
}

impl App {
    /// Leaves the application: with the closing, when somebody is there to see it.
    pub(crate) fn leave(&mut self) {
        let unseen = self.script.is_active() || self.film.is_some() || !self.settings.opening;
        if unseen || self.outro.began.is_some() {
            self.quit_requested = true;
            return;
        }
        self.begin_closing();
    }

    /// Begins the closing; the window goes when it is over.
    pub(crate) fn begin_closing(&mut self) {
        self.outro.began = Some(self.clock);
        // A lesson that was playing is over: it would go on speaking under the closing.
        if self.tour.is_some() {
            self.stop_tour(false);
        }
        // Whatever was being said or was still to sound belongs to what is being left.
        self.audio.hush();
        self.audio.forget();
        self.audio.hum(&[]);
        self.audio.play_in(Sound::Whoosh, 0.0, 0.7);
        self.audio.play_in(Sound::Farewell, 0.36, 1.0);
        self.audio.play_in(Sound::PowerDown, CLOSE - 0.14, 1.0);
        self.audio.play_in(Sound::Tick, DOT + 0.1, 0.8);
    }

    /// Draws the closing over everything else, and closes the window when it is over.
    pub(crate) fn outro_ui(&mut self, ctx: &egui::Context) {
        if !self.outro.showing() {
            return;
        }
        let held = self.outro.held;
        let now = held.unwrap_or_else(|| self.clock - self.outro.began.unwrap_or(self.clock));
        // A key or a click: enough has been seen.
        let skip = held.is_none()
            && now > 0.2
            && ctx.input(|input| {
                input.pointer.any_pressed()
                    || input
                        .events
                        .iter()
                        .any(|event| matches!(event, egui::Event::Key { pressed: true, .. }))
            });
        let screen = ctx.screen_rect();
        let over = held.is_none() && (skip || now >= LENGTH);
        // A film of the application ends itself, a moment after the closing.
        if over && self.film.is_none() {
            self.quit_requested = true;
        }
        let from = self.mark_place;
        egui::Area::new(egui::Id::new("closing"))
            .order(egui::Order::Tooltip)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                // The closing takes every click and key until the window has gone.
                ui.allocate_rect(screen, Sense::click_and_drag());
                let painter = ui.painter();
                if over {
                    painter.rect_filled(screen, 0.0, theme::CANVAS);
                    return;
                }
                let middle = Pos2::new(screen.center().x, (screen.center().y - 0.02 * screen.height()).round());
                let ring = (0.27 * screen.height()).clamp(150.0, 330.0);
                let far = [
                    screen.left_top(),
                    screen.right_top(),
                    screen.left_bottom(),
                    screen.right_bottom(),
                ]
                .iter()
                .map(|corner| (*corner - middle).length())
                .fold(0.0, f32::max);

                // Where the mark is, and how large: on its way from the top bar, in the
                // middle, and then only its dot, in the very middle of the ring.
                let gather = in_out(between(now, 0.0, GATHERED));
                let close = in_out(between(now, CLOSE, DOT));
                let seat = middle + egui::vec2(0.0, -0.50 * ring);
                let mark_at = from + (seat - from) * gather;
                let mark_wide = 27.0 + (0.62 * ring - 27.0) * gather;
                // The ring closes on the dot of the mark, which keeps its place: so the
                // middle of the ring goes to it.
                let whole = middle;
                let middle = whole + (seat - whole) * close;
                let out = in_out(between(now, DOT + 0.04, LENGTH - 0.04));

                // The dark, with a round hole in it that closes: first to the ring, at the
                // end to nothing. (The line of a circle is drawn outwards from it.)
                let hole = (1.04 * far + (ring - 1.04 * far) * gather) * (1.0 - close) + 0.06 * ring * close;
                let hole = hole * (1.0 - out);
                // What is inside the ring goes dark as well, a little later: the bench is
                // left behind, and the ring holds only the mark and who says goodbye.
                let stage = in_out(between(now, 0.10, GATHERED));
                painter.circle_filled(middle, hole + 1.0, theme::with_alpha(theme::CANVAS, stage));
                painter.circle_stroke(middle, hole, Stroke::new(2.0 * far, theme::CANVAS));
                let lit = 1.0 - out;
                theme::glow(painter, middle, 1.5 * hole, Color32::from_rgb(92, 104, 150), 0.16 * stage * (1.0 - close));
                theme::glow(painter, mark_at, 0.9 * ring, theme::GOLD, 0.10 * stage * lit);
                let rim = (0.35 + 0.65 * gather) * lit;
                painter.circle_stroke(middle, hole, Stroke::new(30.0, theme::with_alpha(theme::GOLD, 0.05 * rim)));
                painter.circle_stroke(middle, hole, Stroke::new(11.0, theme::with_alpha(theme::GOLD, 0.14 * rim)));
                painter.circle_stroke(middle, hole, Stroke::new(1.8, theme::with_alpha(WARM, 0.95 * rim)));

                // The words under the mark: the name, and what is wished.
                let words = in_out(between(now, GATHERED - 0.12, GATHERED + 0.2)) * (1.0 - in_out(between(now, CLOSE - 0.1, CLOSE + 0.1)));
                if words > 0.0 {
                    painter.text(
                        whole + egui::vec2(0.0, -0.27 * ring),
                        Align2::CENTER_CENTER,
                        "Kislap",
                        theme::heading_bold((0.19 * ring).round()),
                        theme::with_alpha(Color32::WHITE, words),
                    );
                    painter.text(
                        whole + egui::vec2(0.0, -0.10 * ring),
                        Align2::CENTER_CENTER,
                        "See you at the bench.",
                        theme::body((0.068 * ring).round().max(12.0)),
                        theme::with_alpha(theme::TEXT_DIM, words),
                    );
                }

                // Kisla comes up into the ring, waves, and goes with the words.
                let here = theme::ease_out_back(between(now, GUIDE, GUIDE + 0.3));
                let there = in_out(between(now, GUIDE, GUIDE + 0.16)) * (1.0 - in_out(between(now, CLOSE - 0.12, CLOSE + 0.08)));
                if there > 0.0 {
                    // She is some sixteen of her pixels wide and twenty-five high.
                    let pixel = (ring / 38.0).round().max(2.0);
                    let feet = whole + egui::vec2(-0.30 * ring, 0.80 * ring + (1.0 - here) * 0.2 * ring);
                    let pose = mascot::Act::BigWave.pose((now - GUIDE).max(0.0));
                    mascot::draw(painter, feet, pixel, &pose, there);
                    // What she says, beside her head.
                    let said = in_out(between(now, GUIDE + 0.2, GUIDE + 0.38)) * there;
                    if said > 0.0 {
                        let text = painter.layout_no_wrap(
                            "Paalam, ingat!".to_owned(),
                            theme::medium((0.07 * ring).round().max(12.5)),
                            theme::CANVAS,
                        );
                        let size = text.size() + egui::vec2(22.0, 14.0);
                        let corner = feet + egui::vec2(10.0 * pixel + 4.0, -21.0 * pixel - 0.5 * size.y);
                        let bubble = Rect::from_min_size(corner, size).translate(egui::vec2(0.0, (1.0 - said) * 6.0));
                        let paper = theme::with_alpha(theme::TEXT, said);
                        painter.rect_filled(bubble, 0.5 * size.y.min(26.0), paper);
                        let tail = bubble.left_bottom() + egui::vec2(12.0, -3.0);
                        painter.add(egui::Shape::convex_polygon(
                            vec![tail, tail + egui::vec2(12.0, 0.0), tail + egui::vec2(-7.0, 10.0)],
                            paper,
                            Stroke::NONE,
                        ));
                        painter.galley_with_override_text_color(
                            bubble.min + egui::vec2(11.0, 7.0),
                            text,
                            theme::with_alpha(theme::CANVAS, said),
                        );
                    }
                }

                // The mark: whole until the ring closes, when its dashes draw in towards
                // the dot; and the dot, lit, which is the last thing seen.
                let dashes = 1.0 - in_out(between(now, CLOSE, DOT - 0.06));
                let ink = theme::with_alpha(theme::TEXT, dashes);
                let unit = mark_wide / 9.0;
                for side in [-1.0f32, 1.0] {
                    // A dash is three units long and begins a unit and a half from the dot.
                    let near = mark_at.x + side * 1.5 * unit;
                    let end = near + side * 3.0 * unit * dashes;
                    if dashes > 0.02 {
                        painter.rect_filled(
                            Rect::from_min_max(
                                Pos2::new(near.min(end), mark_at.y - 0.5 * unit),
                                Pos2::new(near.max(end), mark_at.y + 0.5 * unit),
                            ),
                            0.5 * unit,
                            ink,
                        );
                    }
                }
                // The dot swells a little as the ring closes on it, flares, and is gone.
                let flare = (between(now, DOT - 0.05, DOT + 0.07) * std::f32::consts::PI).sin().max(0.0);
                let dot = 0.56 * unit * (1.0 + 0.5 * close + 0.9 * flare) * (1.0 - out);
                if dot > 0.05 {
                    theme::glow(painter, mark_at, 9.0 * unit * (0.5 + flare), theme::GOLD, 0.5 * (0.4 + flare) * (1.0 - out));
                    painter.circle_filled(mark_at, dot, theme::mix(theme::GOLD, WARM, flare));
                    // The spark it goes out with: a few short rays.
                    if flare > 0.0 {
                        for ray in 0..8 {
                            let angle = std::f32::consts::TAU * (ray as f32 + 0.35) / 8.0;
                            let way = egui::vec2(angle.cos(), angle.sin());
                            painter.line_segment(
                                [mark_at + way * (dot + 2.0 * unit * flare), mark_at + way * (dot + 4.4 * unit * flare)],
                                Stroke::new(1.4, theme::with_alpha(WARM, flare)),
                            );
                        }
                    }
                }
            });
        ctx.request_repaint();
    }
}
