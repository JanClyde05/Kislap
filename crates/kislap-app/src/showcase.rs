//! The film that shows the whole of Kislap, with Kisla as the guide.
//!
//! It is a lesson like the others (`showcase`, in `lessons.rs`), and in the application it
//! plays as one. Filmed (`kislap --film FOLDER --tour showcase --ffmpeg FFMPEG`) it becomes
//! a presentation: the opening of the application comes first; Kisla stands large in front
//! of the work and says the words, which are written beside her as she says them; a camera
//! goes in close on what she speaks of and glides from one place to the next; a ring closes
//! and opens between one part and the next; and at the end the application closes as it
//! does when it is left. The steps of the lesson ask for all of that with `camera`, `kisla`,
//! `title` and `wipe`, which do nothing when the lesson is only watched.

use crate::app::App;
use crate::icons;
use crate::mascot::{self, Act};
use crate::theme;
use egui::{Align2, Color32, Id, LayerId, Order, Pos2, Rect, Stroke};

/// Where Kisla stands in the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    /// In the middle, large, with the work dimmed behind her: to greet, and to say goodbye.
    Middle,
}

/// What the camera looks at.
#[derive(Clone, Debug, PartialEq)]
enum Aim {
    /// The whole window, as it is.
    Whole,
    /// A named place of the interface, or a part of the circuit (`part:R1`).
    Place(String),
}

/// How long a ring takes to close, how long the picture stays dark, and to open again.
/// It stays dark long enough for a circuit to be opened and a part of it chosen unseen.
const WIPE: [f64; 3] = [0.34, 0.85, 0.45];
/// How long the name of a part of the film stays.
const TITLE: f64 = 2.6;
/// How high the strip along the lower edge is that her words stand in: while the camera
/// is near, what it looks at is kept above that.
const STRIP: f32 = 104.0;
/// How long she takes to go when the presentation is over.
const GOING: f64 = 0.55;

pub struct Show {
    /// The presentation is being filmed: the camera moves and Kisla presents.
    pub on: bool,
    /// The camera: how near it was and where it looked when it last set out, how near it
    /// is to be and at what, when it set out and how long it takes.
    from: (f32, Pos2),
    zoom: f32,
    aim: Aim,
    set_out: f64,
    seconds: f64,
    /// Where it is now, kept from frame to frame: how near, and the point in the middle.
    now: (f32, Pos2),
    /// What Kisla does, since when, and where she stands.
    act: Act,
    since: f64,
    side: Side,
    stood: f64,
    /// The name of a part of the film, and when it came.
    title: Option<(String, f64)>,
    /// When the ring began to close.
    wipe: Option<f64>,
    /// What the camera does to the picture just now: where a point of the application is
    /// seen in the window.
    lens: egui::emath::TSTransform,
    /// What she said last, and when she was last seen saying it: when the presentation
    /// is over she is there a moment longer, and goes.
    last: Option<(String, f64)>,
    /// How much of her is there, from 1 to 0 as she goes.
    there: f32,
}

impl Default for Show {
    fn default() -> Self {
        Self {
            on: false,
            from: (1.0, Pos2::ZERO),
            zoom: 1.0,
            aim: Aim::Whole,
            set_out: 0.0,
            seconds: 1.0,
            now: (1.0, Pos2::ZERO),
            act: Act::Idle,
            since: 0.0,
            side: Side::Left,
            stood: 0.0,
            title: None,
            wipe: None,
            lens: egui::emath::TSTransform::IDENTITY,
            last: None,
            there: 1.0,
        }
    }
}

impl Show {
    /// With `on`, the presentation is shown as it is filmed.
    pub fn new(on: bool) -> Self {
        Self { on, ..Self::default() }
    }
}

fn in_out(amount: f32) -> f32 {
    let amount = amount.clamp(0.0, 1.0);
    amount * amount * (3.0 - 2.0 * amount)
}

/// What a `kisla` command asks for: one of her films by its name, and where she stands.
pub fn kisla_asked(value: &str) -> Option<(Act, Option<Side>)> {
    let (name, side) = match value.rsplit_once(' ') {
        Some((name, "left")) => (name, Some(Side::Left)),
        Some((name, "right")) => (name, Some(Side::Right)),
        Some((name, "middle")) => (name, Some(Side::Middle)),
        _ => (value, None),
    };
    Act::named(name.trim()).map(|act| (act, side))
}

/// Whether a `camera` command is one the camera understands, and the place it names:
/// the test of the lessons asks.
#[cfg(test)]
pub fn camera_place(value: &str) -> Option<Option<String>> {
    camera_asked(value).map(|(_, aim, _)| match aim {
        Aim::Whole => None,
        Aim::Place(name) => Some(name),
    })
}

/// What a `camera` command asks for: how near, at what, and in how many seconds.
fn camera_asked(value: &str) -> Option<(f32, Aim, f64)> {
    let words: Vec<&str> = value.split_whitespace().collect();
    if words.first() == Some(&"off") {
        let seconds = words.get(1).and_then(|word| word.parse().ok()).unwrap_or(1.0);
        return Some((1.0, Aim::Whole, seconds));
    }
    let zoom: f32 = words.first()?.parse().ok()?;
    let place = words.get(1)?.trim_start_matches('@');
    let seconds = words.get(2).and_then(|word| word.parse().ok()).unwrap_or(1.0);
    Some((zoom.clamp(1.0, 3.0), Aim::Place(place.to_owned()), seconds))
}

impl App {
    /// Does what a step of the presentation asks for: `camera`, `kisla`, `title`, `wipe`.
    /// Only a film of it shows any of that; watched as a lesson, nothing happens.
    pub(crate) fn show_ask(&mut self, key: &str, value: &str) {
        let clock = self.clock;
        match key {
            "camera" => match camera_asked(value) {
                Some((zoom, aim, seconds)) => {
                    self.show.from = self.show.now;
                    self.show.zoom = zoom;
                    self.show.aim = aim;
                    self.show.set_out = clock;
                    self.show.seconds = seconds.max(0.05);
                }
                None => eprintln!("script: the camera cannot go to `{value}`"),
            },
            "kisla" => match kisla_asked(value) {
                Some((act, side)) => {
                    self.show.act = act;
                    self.show.since = clock;
                    if let Some(side) = side {
                        if side != self.show.side {
                            self.show.side = side;
                            self.show.stood = clock;
                        }
                    }
                }
                None => eprintln!("script: Kisla has no film called `{value}`"),
            },
            "title" => self.show.title = Some((value.to_owned(), clock)),
            // Watched as a lesson there is no ring, and nothing waits for one.
            "wipe" if self.show.on => self.show.wipe = Some(clock),
            "wipe" => {}
            other => eprintln!("script: the presentation knows no `{other}`"),
        }
    }

    /// Where a point of the application is seen in the window while the camera is near:
    /// a script presses where a thing is, and the press has to land where it is seen.
    pub(crate) fn show_seen_at(&self, at: Pos2) -> Pos2 {
        if self.show.on {
            self.show.lens * at
        } else {
            at
        }
    }

    /// Whether the ring of the presentation is still closing: what changes the scene
    /// waits until it has closed, and is done in the dark.
    pub(crate) fn show_closing_ring(&self) -> bool {
        self.show.wipe.is_some_and(|began| self.clock - began < WIPE[0] + 0.1)
    }

    /// Moves the camera: everything of the application is drawn nearer, round the place
    /// the camera looks at. Kisla and her words are not: they stand in front of the camera.
    /// Called when everything else has been drawn.
    pub(crate) fn show_camera(&mut self, ctx: &egui::Context) {
        if !self.show.on {
            return;
        }
        let screen = ctx.screen_rect();
        let looked_at = match &self.show.aim {
            Aim::Whole => screen.center(),
            Aim::Place(name) => self
                .tour_place(name)
                .map_or(self.show.now.1, |rect| rect.center()),
        };
        let share = if self.quick_tours {
            1.0
        } else {
            in_out(((self.clock - self.show.set_out) / self.show.seconds) as f32)
        };
        let (zoom_from, at_from) = self.show.from;
        let at_from = if at_from == Pos2::ZERO { screen.center() } else { at_from };
        let zoom = zoom_from + (self.show.zoom - zoom_from) * share;
        let at = at_from + (looked_at - at_from) * share;
        // Once it is there it does not stand still: it goes on in, very slowly, as a
        // camera on a rail does. A run in a hurry takes its pictures without that.
        let rested = if self.quick_tours { 0.0 } else { self.clock - self.show.set_out - self.show.seconds };
        let creep = if zoom > 1.001 { 1.0 + 0.045 * in_out((rested / 9.0) as f32) } else { 1.0 };
        let zoom = zoom * creep;
        // Where it is now is where it sets out from when it is next sent somewhere.
        self.show.now = (zoom, at);
        let transform = if (zoom - 1.0).abs() < 1e-3 {
            // What egui is told of a layer stays until it is told otherwise: the plain
            // picture has to be asked for as well.
            egui::emath::TSTransform::IDENTITY
        } else {
            // The place looked at comes to the middle of what is above her words, as far
            // as the edges of the application allow. Its lower edge may rise as far as
            // her words reach, and no farther: nothing else outside it is ever seen.
            let near = ((zoom - 1.0) / 0.2).clamp(0.0, 1.0);
            let strip = STRIP * near;
            let middle = Pos2::new(screen.center().x, screen.center().y - 0.5 * strip);
            let mut shift = middle.to_vec2() - at.to_vec2() * zoom;
            shift.x = shift.x.clamp(screen.right() - screen.right() * zoom, screen.left() - screen.left() * zoom);
            shift.y = shift.y.clamp(screen.bottom() - strip - screen.bottom() * zoom, screen.top() - screen.top() * zoom);
            egui::emath::TSTransform::new(shift, zoom)
        };
        self.show.lens = transform;
        let kept = [
            LayerId::new(Order::Debug, Id::new("presenter")),
            LayerId::new(Order::Debug, Id::new("film card")),
        ];
        let mut layers: Vec<LayerId> = ctx.memory(|memory| memory.layer_ids().collect());
        layers.push(LayerId::background());
        for over_window in [false, true] {
            layers.push(LayerId::new(if over_window { Order::Tooltip } else { Order::Middle }, Id::new(("lesson light", over_window))));
            layers.push(LayerId::new(if over_window { Order::Debug } else { Order::Tooltip }, Id::new(("lesson pointer", over_window))));
        }
        for layer in layers {
            if !kept.contains(&layer) {
                ctx.set_transform_layer(layer, transform);
            }
        }
    }

    /// Kisla in front of the work, with what she says beside her; the name of a part of
    /// the film; and the ring between two parts. `said` is how much of the words of the
    /// step have been said, from 0 to 1.
    pub(crate) fn show_presenter(&mut self, ctx: &egui::Context, words: &str, speaking: bool, said: f32) {
        self.show.last = Some((words.to_owned(), self.clock));
        self.show.there = 1.0;
        self.show_her(ctx, words, speaking, said);
    }

    /// When the presentation is over she does not vanish: she is there a moment longer,
    /// and goes, before the application closes. Called every frame.
    pub(crate) fn show_afterwards(&mut self, ctx: &egui::Context) {
        if !self.show.on || self.tour.is_some() {
            return;
        }
        let Some((words, seen)) = self.show.last.clone() else {
            return;
        };
        let gone = ((self.clock - seen) / GOING) as f32;
        if gone >= 1.0 {
            self.show.last = None;
            return;
        }
        self.show.there = 1.0 - in_out(gone);
        self.show_her(ctx, &words, false, 1.0);
        // `show_her` is what `last` is kept by: it stays as it was.
        self.show.last = Some((words, seen));
    }

    fn show_her(&mut self, ctx: &egui::Context, words: &str, speaking: bool, said: f32) {
        let clock = self.clock;
        let screen = ctx.screen_rect();
        let painter = ctx.layer_painter(LayerId::new(Order::Debug, Id::new("presenter")));
        let side = self.show.side;
        // She crosses from one side to the other in a moment, and is not there while she does.
        let arrived = in_out(((clock - self.show.stood) / 0.45) as f32) * self.show.there;
        let middle = side == Side::Middle;

        // In the middle the work steps back behind her.
        let veil = ctx.animate_bool_with_time(Id::new("presenter veil"), middle, 0.4) * self.show.there;
        if veil > 0.0 {
            painter.rect_filled(screen, 0.0, Color32::from_black_alpha((178.0 * veil) as u8));
        }
        // While the camera is near, the lower edge of the application may have risen: the
        // strip her words stand in is dark from there down, so that no edge is seen.
        let (zoom, _) = self.show.now;
        let near = ((zoom - 1.0) / 0.2).clamp(0.0, 1.0) * self.show.there;
        if near > 0.0 && !middle {
            let strip = Rect::from_min_max(Pos2::new(screen.left(), screen.bottom() - STRIP - 46.0), screen.max);
            let mut mesh = egui::Mesh::default();
            let dark = theme::with_alpha(Color32::from_rgb(8, 8, 11), 0.96 * near);
            let clear = theme::with_alpha(Color32::from_rgb(8, 8, 11), 0.0);
            let turn = strip.top() + 46.0;
            for (corner, color) in [
                (strip.left_top(), clear),
                (strip.right_top(), clear),
                (Pos2::new(strip.left(), turn), dark),
                (Pos2::new(strip.right(), turn), dark),
                (strip.left_bottom(), dark),
                (strip.right_bottom(), dark),
            ] {
                mesh.colored_vertex(corner, color);
            }
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(1, 2, 3);
            mesh.add_triangle(2, 3, 4);
            mesh.add_triangle(3, 4, 5);
            painter.add(egui::Shape::mesh(mesh));
        }

        // Her pixels are whole points: larger in the middle, where she is the picture.
        let pixel = if middle { (screen.height() / 62.0).round().max(4.0) } else { (screen.height() / 92.0).round().max(3.0) };
        let feet = match side {
            Side::Left => Pos2::new(screen.left() + 21.0 * pixel, screen.bottom() - 22.0),
            Side::Right => Pos2::new(screen.right() - 21.0 * pixel, screen.bottom() - 22.0),
            Side::Middle => Pos2::new(screen.center().x, screen.center().y + 12.0 * pixel),
        };
        let feet = feet + egui::vec2(0.0, (1.0 - arrived) * 30.0);
        // A pool of light under her.
        theme::glow(&painter, feet - egui::vec2(0.0, 6.0 * pixel), 18.0 * pixel, theme::GOLD, 0.10 * arrived);
        painter.add(egui::Shape::ellipse_filled(
            feet + egui::vec2(0.0, 2.0),
            egui::vec2(9.0 * pixel, 1.6 * pixel),
            Color32::from_black_alpha((120.0 * arrived) as u8),
        ));
        let mut pose = self.show.act.pose(clock - self.show.since);
        if speaking {
            // Whatever she does, her mouth says the words.
            pose.mouth = Act::Talk.pose(clock).mouth;
        }
        mascot::draw(&painter, feet, pixel, &pose, arrived);

        // Her words, written as she says them: what has been said is white, what is to
        // come waits in grey.
        let wide = if middle { (screen.width() - 200.0).min(760.0) } else { (screen.width() - 23.0 * pixel - 150.0).min(700.0) };
        let reached = (said.clamp(0.0, 1.0) * words.chars().count() as f32) as usize;
        let cut = words
            .char_indices()
            .skip(reached)
            .find(|(_, letter)| letter.is_whitespace())
            .map_or(words.len(), |(at, _)| at);
        let cut = if said >= 1.0 { words.len() } else { cut };
        let size = if middle { 21.0 } else { 18.0 };
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = wide;
        if middle {
            job.halign = egui::Align::Center;
        }
        let format = |color: Color32| egui::TextFormat {
            font_id: theme::medium(size),
            color,
            line_height: Some(size * 1.42),
            ..Default::default()
        };
        job.append(&words[..cut], 0.0, format(theme::with_alpha(Color32::WHITE, arrived)));
        job.append(&words[cut..], 0.0, format(theme::with_alpha(Color32::from_rgb(120, 120, 130), arrived)));
        let galley = painter.layout_job(job);
        let text_size = galley.size();
        let box_size = egui::vec2(wide + 36.0, text_size.y + 26.0);
        let plate = match side {
            Side::Left => Rect::from_min_size(Pos2::new(feet.x + 12.0 * pixel, screen.bottom() - 30.0 - box_size.y), box_size),
            Side::Right => Rect::from_min_size(Pos2::new(feet.x - 12.0 * pixel - box_size.x, screen.bottom() - 30.0 - box_size.y), box_size),
            Side::Middle => Rect::from_center_size(Pos2::new(screen.center().x, feet.y + 20.0 + 0.5 * box_size.y), box_size),
        };
        painter.rect_filled(plate, 16.0, theme::with_alpha(Color32::from_rgb(12, 12, 16), 0.93 * arrived));
        painter.rect_stroke(plate, 16.0, Stroke::new(1.2, theme::with_alpha(theme::GOLD, 0.55 * arrived)), egui::StrokeKind::Inside);
        // A point towards her, on the side she stands on.
        if !middle {
            let (tip, from) = if side == Side::Left {
                (plate.left_bottom() + egui::vec2(-9.0, -22.0), plate.left_bottom() + egui::vec2(1.0, -34.0))
            } else {
                (plate.right_bottom() + egui::vec2(9.0, -22.0), plate.right_bottom() + egui::vec2(-1.0, -34.0))
            };
            painter.add(egui::Shape::convex_polygon(
                vec![from, tip, from + egui::vec2(0.0, 16.0)],
                theme::with_alpha(Color32::from_rgb(12, 12, 16), 0.93 * arrived),
                Stroke::NONE,
            ));
        }
        let text_at = if middle {
            Pos2::new(plate.center().x, plate.top() + 13.0)
        } else {
            plate.min + egui::vec2(18.0, 13.0)
        };
        painter.galley(text_at, galley, Color32::WHITE);
        // Her name, on the rim of what she says.
        let tag = Rect::from_min_size(
            Pos2::new(if middle { plate.center().x - 31.0 } else { plate.left() + 16.0 }, plate.top() - 11.0),
            egui::vec2(62.0, 21.0),
        );
        painter.rect_filled(tag, 10.5, theme::with_alpha(theme::GOLD, arrived));
        painter.text(tag.center(), Align2::CENTER_CENTER, mascot::NAME, theme::heading_bold(12.5), theme::with_alpha(theme::CANVAS, arrived));

        // The name of a part of the film: large, over a band across the picture, with a
        // line under it that draws itself.
        if let Some((title, came)) = self.show.title.clone() {
            let age = (clock - came) as f32;
            if age > TITLE as f32 {
                self.show.title = None;
            } else {
                let there = in_out(age / 0.35) * in_out((TITLE as f32 - age) / 0.4);
                let band = Rect::from_center_size(Pos2::new(screen.center().x, screen.top() + 0.3 * screen.height()), egui::vec2(screen.width(), 124.0));
                painter.rect_filled(band, 0.0, Color32::from_black_alpha((205.0 * there) as u8));
                let words = painter.layout_no_wrap(title, theme::heading_bold(46.0), Color32::WHITE);
                let at = Pos2::new(band.center().x - 0.5 * words.size().x, band.center().y - 0.5 * words.size().y - 6.0 + 10.0 * (1.0 - there));
                let line = words.size().x * in_out((age - 0.15) / 0.6);
                painter.galley_with_override_text_color(at, words.clone(), theme::with_alpha(Color32::WHITE, there));
                painter.line_segment(
                    [Pos2::new(band.center().x - 0.5 * line, band.bottom() - 26.0), Pos2::new(band.center().x + 0.5 * line, band.bottom() - 26.0)],
                    Stroke::new(3.0, theme::with_alpha(theme::GOLD, there)),
                );
                icons::logo(
                    &painter,
                    Pos2::new(band.center().x, band.top() + 17.0),
                    54.0,
                    theme::with_alpha(theme::TEXT, there),
                    theme::with_alpha(theme::GOLD, there),
                    1.0,
                );
            }
        }

        // The ring between two parts of the film: it closes on the middle, the picture is
        // dark for a moment, and it opens again on what has come.
        if let Some(began) = self.show.wipe {
            let age = clock - began;
            let whole: f64 = WIPE.iter().sum();
            if age > whole {
                self.show.wipe = None;
            } else {
                let far = 0.62 * (screen.width().powi(2) + screen.height().powi(2)).sqrt();
                let open = if age < WIPE[0] {
                    1.0 - in_out((age / WIPE[0]) as f32)
                } else if age < WIPE[0] + WIPE[1] {
                    0.0
                } else {
                    in_out(((age - WIPE[0] - WIPE[1]) / WIPE[2]) as f32)
                };
                let hole = far * open;
                if open > 0.0 {
                    painter.circle_filled(screen.center(), 2.0, theme::CANVAS);
                    painter.circle_stroke(screen.center(), hole, Stroke::new(2.4 * far, theme::CANVAS));
                } else {
                    // Shut: a circle of no size is not drawn at all, so the dark is.
                    painter.rect_filled(screen, 0.0, theme::CANVAS);
                }
                if open > 0.0 {
                    painter.circle_stroke(screen.center(), hole, Stroke::new(22.0, theme::with_alpha(theme::GOLD, 0.10)));
                    painter.circle_stroke(screen.center(), hole, Stroke::new(2.0, theme::with_alpha(Color32::from_rgb(255, 232, 160), 0.9)));
                    // Sparks fly off its rim: each at its own place on it, each for its
                    // own short while.
                    for spark in 0..26 {
                        let seed = spark as f32 * 12.9898;
                        let turn = (seed.sin() * 43_758.547).fract().abs() * std::f32::consts::TAU;
                        let life = ((age as f32 * 2.6 + (seed * 1.7).cos().abs()) % 1.0).clamp(0.0, 1.0);
                        let out = hole + 34.0 * life * (0.4 + (seed * 3.1).sin().abs());
                        let at = screen.center() + out * egui::vec2(turn.cos(), turn.sin());
                        if !screen.contains(at) {
                            continue;
                        }
                        let bright = (1.0 - life) * open.min(1.0);
                        let long = 2.0 + 5.0 * (1.0 - life);
                        let ink = theme::with_alpha(Color32::from_rgb(255, 226, 150), bright);
                        painter.line_segment([at - egui::vec2(long, 0.0), at + egui::vec2(long, 0.0)], Stroke::new(1.4, ink));
                        painter.line_segment([at - egui::vec2(0.0, long), at + egui::vec2(0.0, long)], Stroke::new(1.4, ink));
                    }
                } else {
                    // In the dark, the mark.
                    icons::logo(&painter, screen.center(), 120.0, theme::TEXT, theme::GOLD, 1.0);
                }
            }
        }
        ctx.request_repaint();
    }
}

impl App {
    /// The card the film ends with, when the application has closed: its name, where to
    /// get it, and who made it. `since` is how long it has been there, in seconds.
    pub(crate) fn show_end_card(&self, ctx: &egui::Context, since: f64) {
        if since <= 0.0 {
            return;
        }
        let clock = self.clock;
        let screen = ctx.screen_rect();
        let painter = ctx.layer_painter(LayerId::new(Order::Debug, Id::new("film card")));
        let shown = in_out((since / 0.6) as f32);
        painter.rect_filled(screen, 0.0, theme::with_alpha(theme::CANVAS, shown));
        let middle = screen.center();
        // Each line comes a little after the one above it.
        let line = |number: f32| in_out(((since as f32) - 0.25 - 0.16 * number) / 0.5);
        let mark = Pos2::new(middle.x, middle.y - 150.0);
        theme::glow(&painter, mark, 80.0, theme::GOLD, 0.32 * shown);
        icons::logo(
            &painter,
            mark,
            180.0,
            theme::with_alpha(theme::TEXT, shown),
            theme::with_alpha(theme::GOLD, shown),
            ((since - 0.1) / 0.66) as f32,
        );
        let rise = |number: f32| 12.0 * (1.0 - line(number));
        painter.text(
            Pos2::new(middle.x, middle.y - 72.0 + rise(0.0)),
            Align2::CENTER_CENTER,
            "Kislap",
            theme::heading_bold(64.0),
            theme::with_alpha(Color32::WHITE, line(0.0)),
        );
        painter.text(
            Pos2::new(middle.x, middle.y - 16.0 + rise(1.0)),
            Align2::CENTER_CENTER,
            "A live circuit lab. Free, for students.",
            theme::body(20.0),
            theme::with_alpha(theme::TEXT_DIM, line(1.0)),
        );
        // Where to get it: the line that matters most, in a plate of its own.
        let address = painter.layout_no_wrap(crate::about::SITE.to_owned(), theme::heading_bold(25.0), theme::CANVAS);
        let plate = Rect::from_center_size(
            Pos2::new(middle.x, middle.y + 58.0 + rise(2.0)),
            egui::vec2(address.size().x + 150.0, 58.0),
        );
        painter.rect_filled(plate, 29.0, theme::with_alpha(theme::GOLD, line(2.0)));
        let label = painter.layout_no_wrap("Get it at".to_owned(), theme::medium(15.0), theme::CANVAS);
        let whole = label.size().x + 14.0 + address.size().x;
        let left = plate.center().x - 0.5 * whole;
        painter.galley_with_override_text_color(
            Pos2::new(left, plate.center().y - 0.5 * label.size().y + 2.0),
            label.clone(),
            theme::with_alpha(theme::CANVAS, 0.75 * line(2.0)),
        );
        painter.galley_with_override_text_color(
            Pos2::new(left + label.size().x + 14.0, plate.center().y - 0.5 * address.size().y),
            address,
            theme::with_alpha(theme::CANVAS, line(2.0)),
        );
        painter.text(
            Pos2::new(middle.x, middle.y + 128.0 + rise(3.0)),
            Align2::CENTER_CENTER,
            format!("Created by {}", crate::about::CREATOR),
            theme::medium(18.0),
            theme::with_alpha(Color32::WHITE, line(3.0)),
        );
        painter.text(
            Pos2::new(middle.x, middle.y + 156.0 + rise(3.0)),
            Align2::CENTER_CENTER,
            "for the students of JIECEP - CSU",
            theme::body(15.0),
            theme::with_alpha(theme::TEXT_DIM, line(3.0)),
        );
        // And Kisla, who waves from beside it.
        let pixel = (screen.height() / 120.0).round().max(3.0);
        let feet = Pos2::new(plate.right() + 26.0 * pixel, middle.y + 170.0);
        let there = line(4.0);
        theme::glow(&painter, feet - egui::vec2(0.0, 6.0 * pixel), 16.0 * pixel, theme::GOLD, 0.10 * there);
        mascot::draw(&painter, feet + egui::vec2(0.0, 14.0 * (1.0 - there)), pixel, &Act::Wave.pose(clock), there);
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_presentation_is_asked_is_understood() {
        assert_eq!(kisla_asked("point left"), Some((Act::Point, Some(Side::Left))));
        assert_eq!(kisla_asked("wave with both arms middle"), Some((Act::BigWave, Some(Side::Middle))));
        assert_eq!(kisla_asked("cheer"), Some((Act::Cheer, None)));
        assert_eq!(kisla_asked("fly away"), None);
        assert_eq!(camera_asked("off"), Some((1.0, Aim::Whole, 1.0)));
        assert_eq!(camera_asked("1.5 @scope 2"), Some((1.5, Aim::Place("scope".to_owned()), 2.0)));
        assert_eq!(camera_asked("1.4 part:R1"), Some((1.4, Aim::Place("part:R1".to_owned()), 1.0)));
        assert_eq!(camera_asked("near the scope"), None);
    }
}
