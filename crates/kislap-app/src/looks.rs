//! Looking at what is drawn, without a window and without a person.
//!
//! Before a frame is a picture it is a list of shapes, and a list can be read. A [`Stage`]
//! is the application with no window: it draws frame after frame by the clock on the wall,
//! as a screen would have it do, and keeps of each frame what a person would have read on
//! it: every piece of text, where it stood, what it was cut to and whether the fonts had
//! its letters. The checks go over those frames for what a person would call a fault of
//! the look:
//!
//! - a line that jumps: with nobody touching anything it stands elsewhere, again and again;
//! - words that are cut off at the edge of what they are in;
//! - a letter that no font has, which is drawn as an empty box;
//! - words drawn over other words.
//!
//! The tests at the foot do so for every circuit that comes with Kislap, with nothing
//! selected and with each of its parts selected. They need no graphics card and open
//! nothing, so they run wherever the other tests run.

use crate::app::{App, Args};
use egui::{Context, FontFamily, Pos2, Rect, Shape, Vec2};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Which part of the window a piece of text is in. What it is cut to says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Place {
    /// The panel on the right, under Kisla's room: what the circuit or a part is doing.
    Panel,
    /// Kisla's room, at the head of that panel.
    Lab,
    /// The parts to choose from, on the left.
    Palette,
    Scope,
    Canvas,
    /// The bar at the top and the line at the foot.
    Bars,
    /// Whatever is over those: a window, a menu, a page, a lesson.
    Over,
}

/// A piece of text as it stood in one frame.
#[derive(Clone, Debug)]
pub(crate) struct Words {
    pub text: String,
    /// Where it was put: the box its lines were laid out in.
    pub laid: Rect,
    /// Where its ink is, and what it was cut to.
    pub ink: Rect,
    pub clip: Rect,
    /// Where the ink of each of its lines is. Words that begin part of the way along a
    /// line and go on to the next reach, as a whole, over what stands before them on the
    /// first: line by line they do not.
    pub rows: Vec<Rect>,
    pub place: Place,
    /// It was too long for its place and ends in an ellipsis.
    pub elided: bool,
    /// Letters of it that no font has.
    pub missing: Vec<char>,
    /// The size of its smallest letters, in points.
    pub size: f32,
    /// How many grounds had been laid over the work before it was written: a page, a
    /// window, the bar of a lesson. Words with a lower count may lie under one of them.
    pub laid_over: usize,
}

impl Words {
    /// The part of its ink that is seen.
    pub(crate) fn seen(&self) -> Rect {
        self.ink.intersect(self.clip)
    }

    /// Whether enough of it is seen to be read at all.
    pub(crate) fn in_sight(&self) -> bool {
        let seen = self.seen();
        seen.width() > 1.0 && seen.height() > 0.6 * self.ink.height()
    }
}

/// What one frame showed.
#[derive(Clone, Debug, Default)]
pub(crate) struct Seen {
    /// Seconds since the stage was set.
    pub at: f64,
    pub words: Vec<Words>,
    /// The places that scroll sideways, where a long line is cut off on purpose.
    pub sideways: Vec<Rect>,
    /// The lowest that anything drawn reaches in each part of the window: a card, a
    /// button, a line of text.
    pub ends: Vec<(Place, f32)>,
    /// The grounds that were laid over the work, in the order they were painted in.
    pub covers: Vec<Rect>,
}

/// The application without a window.
pub(crate) struct Stage {
    ctx: Context,
    pub app: App,
    frame: eframe::Frame,
    size: Vec2,
    /// How many dots of the screen a point is: 1.25 where Windows is set to 125 per cent.
    scale: f32,
    began: Instant,
    /// Whether the fonts have a letter, for every letter asked about so far.
    known: HashMap<(FontFamily, char), bool>,
    /// What the mouse does in the next frame, when a test presses something.
    events: Vec<egui::Event>,
}

impl Stage {
    /// The application as `args` start it, in a window that is not there, of this size.
    pub(crate) fn new(args: Args, size: Vec2) -> Self {
        let ctx = Context::default();
        let args = Args {
            unattended: true,
            ..args
        };
        let app = App::new(&eframe::CreationContext::_new_kittest(ctx.clone()), args);
        Self {
            ctx,
            app,
            frame: eframe::Frame::_new_kittest(),
            size,
            scale: 1.0,
            began: Instant::now(),
            known: HashMap::new(),
            events: Vec::new(),
        }
    }

    /// Presses the mouse at a point of the window as a hand does: it goes there, down
    /// and up, a frame for each.
    pub(crate) fn press(&mut self, at: Pos2) {
        let button = |pressed: bool| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        for event in [egui::Event::PointerMoved(at), button(true), button(false)] {
            self.events = vec![event];
            self.draw();
        }
    }

    /// The same on a screen where a point is this many dots. Letters are set on whole
    /// dots, so a line is not quite as wide at 125 per cent as at 100, and what fits at
    /// the one may not at the other.
    pub(crate) fn scaled(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// The same with a graphics card to draw with, as the window has: the 3D view and the
    /// thermal view need one, and show a sentence in their place without. No window is
    /// opened for it. Nothing where this computer has no card that will do.
    pub(crate) fn with_graphics(mut self) -> Option<Self> {
        self.app.render_state = Some(graphics()?);
        Some(self)
    }

    /// Draws one frame and reads it.
    pub(crate) fn draw(&mut self) -> Seen {
        let at = self.began.elapsed().as_secs_f64();
        let screen = Rect::from_min_size(Pos2::ZERO, self.size);
        let mut raw = egui::RawInput {
            screen_rect: Some(screen),
            time: Some(at),
            predicted_dt: 1.0 / 60.0,
            focused: true,
            events: std::mem::take(&mut self.events),
            ..Default::default()
        };
        raw.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(self.scale);
        eframe::App::raw_input_hook(&mut self.app, &self.ctx, &mut raw);
        let (app, frame) = (&mut self.app, &mut self.frame);
        let out = self.ctx.run(raw, |ctx| eframe::App::update(app, ctx, frame));
        // The parts of the window, by the names the circuit bench and the radio bench
        // give them: Kisla's room, the panel on the right, the panel on the left, what is
        // below the work, and the work itself.
        let part = |names: [&str; 2]| names.iter().find_map(|name| self.app.spot_rect(name));
        let parts = [
            part(["lab", "lab"]),
            part(["inspector", "readings"]),
            part(["palette", "chain"]),
            part(["scope", "sweep"]),
            part(["canvas", "chart"]),
        ];
        let mut reader = Reader {
            ctx: &self.ctx,
            known: &mut self.known,
            parts,
            screen,
            covers: Vec::new(),
            words: Vec::new(),
            ends: Vec::new(),
        };
        for clipped in &out.shapes {
            reader.read(&clipped.shape, clipped.clip_rect);
        }
        Seen {
            at,
            words: reader.words,
            ends: reader.ends,
            covers: reader.covers,
            sideways: crate::scroll::sideways_noted(&self.ctx),
        }
    }

    /// Lets it run for so many seconds at the pace of a screen, and keeps every frame.
    pub(crate) fn watch(&mut self, seconds: f64) -> Vec<Seen> {
        let until = Instant::now() + Duration::from_secs_f64(seconds);
        let mut frames = Vec::new();
        while Instant::now() < until {
            let began = Instant::now();
            frames.push(self.draw());
            if let Some(rest) = Duration::from_millis(16).checked_sub(began.elapsed()) {
                std::thread::sleep(rest);
            }
        }
        frames
    }
}

/// The graphics card the stages draw their 3D views with: one for all of them, made when
/// it is first asked for and kept to the end. Nothing where there is none.
fn graphics() -> Option<eframe::egui_wgpu::RenderState> {
    static CARD: std::sync::OnceLock<Option<eframe::egui_wgpu::RenderState>> = std::sync::OnceLock::new();
    CARD.get_or_init(|| {
        let options = crate::graphics_options();
        let instance = pollster::block_on(options.wgpu_setup.new_instance());
        pollster::block_on(eframe::egui_wgpu::RenderState::create(&options, &instance, None, None, 1, false)).ok()
    })
    .clone()
}

/// Which part of the window something that is cut to `clip` is in. `parts` are Kisla's
/// room, the panel on the right, the parts on the left, the scope and the canvas, where
/// each was in this frame.
fn place_of(clip: Rect, parts: &[Option<Rect>; 5], screen: Rect) -> Place {
    let within = |part: Option<Rect>| part.is_some_and(|part| part.expand(1.0).contains_rect(clip));
    let places = [Place::Lab, Place::Panel, Place::Palette, Place::Scope, Place::Canvas];
    for (part, place) in parts.iter().zip(places) {
        if within(*part) {
            return place;
        }
    }
    // The bars run from one side of the window to the other and are not tall.
    if clip.width() >= screen.width() - 1.0 && clip.height() < 80.0 {
        return Place::Bars;
    }
    Place::Over
}

/// Reads the shapes of a frame in the order they are painted in.
struct Reader<'a> {
    ctx: &'a Context,
    known: &'a mut HashMap<(FontFamily, char), bool>,
    parts: [Option<Rect>; 5],
    screen: Rect,
    /// What has been painted over what came before it, and hides it: the ground of a
    /// page, of a window, of a menu.
    covers: Vec<Rect>,
    words: Vec<Words>,
    ends: Vec<(Place, f32)>,
}

impl Reader<'_> {
    /// Which part of the window something that is cut to `clip` is in: what covers the
    /// work is over it, whatever it happens to lie on.
    fn place(&self, clip: Rect) -> Place {
        if self.covers.iter().any(|cover| cover.expand(2.0).contains_rect(clip)) {
            return Place::Over;
        }
        place_of(clip, &self.parts, self.screen)
    }

    /// Notes that something in `clip` reaches down to the foot of `bounds`. The ground a
    /// whole part of the window is painted on reaches its foot and says nothing.
    fn reaches(&mut self, clip: Rect, bounds: Rect) {
        if !bounds.is_finite() || bounds.height() <= 0.0 || bounds.height() >= 0.8 * clip.height() {
            return;
        }
        let place = self.place(clip);
        match self.ends.iter_mut().find(|(of, _)| *of == place) {
            Some((_, end)) => *end = end.max(bounds.bottom()),
            None => self.ends.push((place, bounds.bottom())),
        }
    }

    /// Takes the text out of a shape, and out of the shapes it is made of.
    fn read(&mut self, shape: &Shape, clip: Rect) {
        match shape {
            Shape::Noop => {}
            Shape::Vec(shapes) => {
                for shape in shapes {
                    self.read(shape, clip);
                }
            }
            Shape::Rect(rect) => {
                let seen = rect.rect.intersect(clip);
                // The ground of something laid over the work: solid or next to it, and
                // not cut to one part of the window as everything of that part is. A
                // page is one, a window, a menu, the bar a lesson speaks in, the patch
                // that names what a lesson has its light on. What it lies on is seen no
                // more.
                let large = seen.width() >= 40.0 && seen.height() >= 14.0;
                if large && rect.fill.a() >= 215 && place_of(clip, &self.parts, self.screen) == Place::Over {
                    self.words.retain(|words| !seen.expand(1.0).contains_rect(words.seen()));
                    self.covers.push(seen);
                }
                self.reaches(clip, seen);
            }
            Shape::Text(text) => {
                let galley = &text.galley;
                if galley.job.text.trim().is_empty() || text.opacity_factor <= 0.0 {
                    return;
                }
                let mut missing = Vec::new();
                let mut size = f32::INFINITY;
                for glyph in galley.rows.iter().flat_map(|row| &row.glyphs) {
                    if glyph.chr.is_whitespace() || glyph.chr.is_control() {
                        continue;
                    }
                    let Some(section) = galley.job.sections.get(glyph.section_index as usize) else {
                        continue;
                    };
                    let font = &section.format.font_id;
                    size = size.min(font.size);
                    let ctx = self.ctx;
                    let has = *self
                        .known
                        .entry((font.family.clone(), glyph.chr))
                        .or_insert_with(|| ctx.fonts(|fonts| fonts.has_glyph(font, glyph.chr)));
                    if !has && !missing.contains(&glyph.chr) {
                        missing.push(glyph.chr);
                    }
                }
                let by = text.pos.to_vec2();
                let laid = galley.rect.translate(by);
                self.reaches(clip, laid);
                let rows = galley
                    .rows
                    .iter()
                    .filter_map(|row| {
                        let mut ink = Rect::NOTHING;
                        for glyph in row.glyphs.iter().filter(|glyph| !glyph.uv_rect.is_nothing()) {
                            ink = ink.union(Rect::from_min_size(glyph.pos + glyph.uv_rect.offset, glyph.uv_rect.size));
                        }
                        ink.is_positive().then(|| ink.translate(by))
                    })
                    .collect();
                self.words.push(Words {
                    text: galley.job.text.clone(),
                    laid,
                    ink: galley.mesh_bounds.translate(by),
                    clip,
                    rows,
                    place: self.place(clip),
                    elided: galley.elided,
                    missing,
                    size,
                    laid_over: self.covers.len(),
                });
            }
            other => self.reaches(clip, other.visual_bounding_rect().intersect(clip)),
        }
    }
}

/// A line without its numbers: "about 28 °C" and "about 31 °C" are one line whose reading
/// has changed, not two lines.
pub(crate) fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut number = false;
    let mut letters = text.chars().peekable();
    while let Some(letter) = letters.next() {
        // A point, a comma or a narrow space between two digits belongs to the number.
        let inside = number
            && matches!(letter, '.' | ',' | '\u{a0}' | '\u{202f}')
            && letters.peek().is_some_and(char::is_ascii_digit);
        if letter.is_ascii_digit() || inside {
            if !number {
                out.push('#');
            }
            number = true;
        } else if matches!(letter, ' ' | '\u{2008}') && (out.is_empty() || out.ends_with(' ')) {
            // The room of a point that a reading of three whole digits is given in
            // front of it is part of the reading.
            number = false;
        } else {
            number = false;
            out.push(letter);
        }
    }
    out
}

/// Whether a line, with its numbers taken out, is nothing but a figure: a number with a
/// sign and a unit, such as "-# mA" or "# %".
fn only_a_figure(line: &str) -> bool {
    // A sign by itself, hung in front of a figure, is part of that figure.
    if !line.chars().any(|letter| letter.is_alphanumeric() || letter == '#') {
        return true;
    }
    let rest = line.trim().trim_start_matches(['-', '+', '\u{2212}']);
    rest.strip_prefix('#').is_some_and(|unit| unit.trim().chars().count() <= 3)
}

/// About how wide a digit is in running text, in points: the least by which a line has
/// to change its width, again and again, for that to be held against it.
#[cfg(test)]
const DIGIT_WIDE: f32 = 5.0;

/// The least a line has to move, in points, to count as having moved.
const LEAST: f32 = 0.75;

/// The name the end of everything in a place goes by among its lines.
const THE_END: &str = "(the end of it)";

/// The lines of a frame in one part of the window that can be told from all others there,
/// each with the box it was laid out in; and the end of the lowest of them.
fn lines(seen: &Seen, place: Place) -> HashMap<String, Rect> {
    let mut lines: HashMap<String, Option<Rect>> = HashMap::new();
    let mut end = f32::NEG_INFINITY;
    for words in seen.words.iter().filter(|words| words.place == place) {
        // What has been scrolled up past the top of what it is in, as the lines of a
        // serial monitor are, moves by its nature: when a line is added, all of it does.
        if words.laid.top() < words.clip.top() - 1.0 {
            continue;
        }
        end = end.max(words.laid.bottom());
        let line = plain(&words.text);
        // Nor is a figure alone a line that can be followed: "-# mA" is whichever
        // reading is negative at the moment, now of this leg and now of that.
        if only_a_figure(&line) {
            continue;
        }
        lines
            .entry(line)
            // A second line that reads the same: neither can be followed.
            .and_modify(|rect| *rect = None)
            .or_insert(Some(words.laid));
    }
    let mut lines: HashMap<String, Rect> = lines
        .into_iter()
        .filter_map(|(text, rect)| Some((text, rect?)))
        .collect();
    // The end of everything there: the foot of the lowest card or button, where the
    // frame says so, and not of the lowest words, which may grow and shrink inside a card
    // that stays as it is.
    if let Some((_, lowest)) = seen.ends.iter().find(|(of, _)| *of == place) {
        end = *lowest;
    }
    if end.is_finite() {
        lines.insert(THE_END.to_owned(), Rect::from_min_size(Pos2::new(0.0, end), Vec2::ZERO));
    }
    lines
}

/// Lines that stood in one frame and stand elsewhere in the next.
#[derive(Clone, Debug)]
pub(crate) struct Jump {
    /// When, in seconds since the stage was set.
    pub at: f64,
    /// The line that moved furthest, and by how much: to the right and down.
    pub text: String,
    pub by: Vec2,
    /// The lines that were not there the frame before, and those that are there no more:
    /// one of them is most likely what did the moving.
    pub came: Vec<String>,
    pub went: Vec<String>,
}

/// Every time lines in one part of the window moved from a frame to the next. A reading
/// that changes where it stands is no jump, nor is a line that takes the place of
/// another: a jump is what stays the same and is moved by something else.
pub(crate) fn jumps(frames: &[Seen], place: Place) -> Vec<Jump> {
    let mut found = Vec::new();
    let mut before: Option<HashMap<String, Rect>> = None;
    for seen in frames {
        let now = lines(seen, place);
        if now.is_empty() {
            continue;
        }
        if let Some(before) = &before {
            let mut worst: Option<(&String, Vec2)> = None;
            for (text, rect) in &now {
                let Some(was) = before.get(text) else {
                    continue;
                };
                let down = rect.top() - was.top();
                // Sideways it has moved when neither of its ends nor its middle stayed:
                // a number that grows away from the edge it is set against has not.
                let aside = [
                    rect.left() - was.left(),
                    rect.right() - was.right(),
                    rect.center().x - was.center().x,
                ];
                let by = Vec2::new(
                    if aside.iter().all(|by| by.abs() >= LEAST) { aside[2] } else { 0.0 },
                    if down.abs() >= LEAST { down } else { 0.0 },
                );
                if by == Vec2::ZERO {
                    continue;
                }
                // The line that moved furthest is the one named; of two that moved alike,
                // a line that can be read before the end of everything, and the first by
                // the alphabet, so that the same is named every time.
                let better = worst.is_none_or(|(other, most)| {
                    let (this, that) = (by.length(), most.length());
                    this > that + 0.01
                        || ((this - that).abs() <= 0.01 && (other == THE_END || (text != THE_END && text < other)))
                });
                if better {
                    worst = Some((text, by));
                }
            }
            if let Some((text, by)) = worst {
                let only = |these: &HashMap<String, Rect>, those: &HashMap<String, Rect>| {
                    let mut lines: Vec<String> = these.keys().filter(|line| !those.contains_key(*line)).cloned().collect();
                    lines.sort();
                    lines
                };
                found.push(Jump {
                    at: seen.at,
                    text: text.clone(),
                    by,
                    came: only(&now, before),
                    went: only(before, &now),
                });
            }
        }
        before = Some(now);
    }
    found
}

/// A line that keeps changing its width.
#[derive(Clone, Debug)]
pub(crate) struct Wobble {
    /// The line, without its numbers, and how often its width changed.
    pub text: String,
    pub times: usize,
    /// The narrowest and the widest it was, in points, and what it said then.
    pub from: f32,
    pub to: f32,
    pub narrow: String,
    pub wide: String,
}

/// The lines in one part of the window whose width changed from a frame to the next,
/// with how often it did. A line with a reading in it is as wide with one reading as
/// with another when its figures are all of one width and as many as before: one that is
/// not shakes whatever is written after the reading, and itself too where it is set
/// against its middle or its right end.
pub(crate) fn wobbles(frames: &[Seen], place: Place) -> Vec<Wobble> {
    let mut found: HashMap<String, Wobble> = HashMap::new();
    let mut before: Option<HashMap<String, Rect>> = None;
    for seen in frames {
        let now = lines(seen, place);
        if now.is_empty() {
            continue;
        }
        if let Some(before) = &before {
            for (text, rect) in &now {
                let Some(was) = before.get(text).filter(|_| text != THE_END) else {
                    continue;
                };
                // The same number of lines, and another width.
                let same_lines = (rect.height() - was.height()).abs() < 0.5;
                // Set against its left edge, what is written after its first number is
                // moved; set against its right, what is written before its last. A line
                // that only begins with a number and is set against its right, as the
                // count of steps in the bar at the foot is, moves nothing that is read.
                let left_stays = (rect.left() - was.left()).abs() < 0.5;
                let right_stays = (rect.right() - was.right()).abs() < 0.5;
                let one_number = text.matches('#').count() == 1;
                let ends_with_it = text.rsplit_once('#').is_some_and(|(_, unit)| unit.trim().chars().count() <= 3);
                let harmless = one_number && ((right_stays && text.starts_with('#')) || (left_stays && ends_with_it));
                if same_lines && !harmless && (rect.width() - was.width()).abs() >= 0.5 {
                    // What it says now, word for word.
                    let said = seen
                        .words
                        .iter()
                        .find(|words| words.place == place && plain(&words.text) == *text)
                        .map_or_else(String::new, |words| words.text.clone());
                    let wobble = found.entry(text.clone()).or_insert_with(|| Wobble {
                        text: text.clone(),
                        times: 0,
                        from: rect.width(),
                        to: rect.width(),
                        narrow: said.clone(),
                        wide: said.clone(),
                    });
                    wobble.times += 1;
                    if rect.width() <= wobble.from {
                        wobble.from = rect.width();
                        wobble.narrow.clone_from(&said);
                    }
                    if rect.width() >= wobble.to {
                        wobble.to = rect.width();
                        wobble.wide = said;
                    }
                    wobble.from = wobble.from.min(was.width());
                    wobble.to = wobble.to.max(was.width());
                }
            }
        }
        before = Some(now);
    }
    let mut found: Vec<Wobble> = found.into_values().collect();
    found.sort_by(|a, b| b.times.cmp(&a.times).then_with(|| a.text.cmp(&b.text)));
    found
}

/// The words of a frame that are cut off at the left or the right of what they are in.
/// On the canvas and on the scope that is as it should be: they show part of something
/// larger, and so does what says of itself that it scrolls sideways. Anywhere else it is
/// a line that did not fit.
pub(crate) fn cut(seen: &Seen) -> Vec<&Words> {
    seen.words
        .iter()
        .filter(|words| !matches!(words.place, Place::Canvas | Place::Scope))
        .filter(|words| !seen.sideways.iter().any(|view| view.expand(4.0).contains_rect(words.clip)))
        .filter(|words| words.in_sight())
        .filter(|words| words.ink.right() > words.clip.right() + 1.0 || words.ink.left() < words.clip.left() - 1.0)
        .collect()
}

/// Words that are drawn over other words on purpose: see `scroll::more`.
const MEANT_TO_LIE_OVER: [&str; 1] = ["More below"];

/// Pairs of pieces of text of a frame, in the same part of the window, of which one is
/// drawn over the other.
pub(crate) fn over(seen: &Seen) -> Vec<(&Words, &Words)> {
    let shown: Vec<(&Words, Rect)> = seen
        .words
        .iter()
        .filter(|words| words.in_sight())
        .map(|words| (words, words.seen()))
        .collect();
    let mut pairs = Vec::new();
    for (index, (first, first_rect)) in shown.iter().enumerate() {
        for (second, second_rect) in &shown[index + 1..] {
            if first.place != second.place {
                continue;
            }
            // The sign that there is more below lies over what it is the sign of.
            if MEANT_TO_LIE_OVER.contains(&first.text.as_str()) || MEANT_TO_LIE_OVER.contains(&second.text.as_str()) {
                continue;
            }
            // Words on a ground that was laid over the others after those were written,
            // as the bar of a lesson is laid over a page: the others are under it there,
            // and are not seen through it.
            let (under, upon) = if first.laid_over <= second.laid_over { (first, second) } else { (second, first) };
            let hidden = seen
                .covers
                .get(under.laid_over..upon.laid_over)
                .is_some_and(|between| between.iter().any(|cover| cover.expand(1.0).contains_rect(upon.seen())));
            if hidden {
                continue;
            }
            let both = first_rect.intersect(*second_rect);
            if both.width() <= 2.0 || both.height() <= 2.0 {
                continue;
            }
            // Line by line: where the lines of both are known, one of the one has to
            // lie on one of the other.
            let on_each_other = first.rows.is_empty()
                || second.rows.is_empty()
                || first.rows.iter().any(|row| {
                    second.rows.iter().any(|other| {
                        let both = row.intersect(*other).intersect(first.clip).intersect(second.clip);
                        both.width() > 2.0 && both.height() > 2.0
                    })
                });
            if on_each_other {
                pairs.push((*first, *second));
            }
        }
    }
    pairs
}

/// The size of the window a run with `--windowed` opens, and the smallest it can be made.
#[cfg(test)]
const WINDOW: Vec2 = Vec2::new(1280.0, 700.0);
#[cfg(test)]
const SMALLEST: Vec2 = Vec2::new(1240.0, 660.0);
/// A window so tall that a whole panel is in sight at once. What is scrolled out of
/// sight is not drawn, and what is not drawn cannot be read: in this window nothing is
/// out of sight, so that all of a panel is looked at and not only its head.
#[cfg(test)]
const TALL: Vec2 = Vec2::new(1280.0, 3600.0);

/// The first letters of a text, for a line of a report.
#[cfg(test)]
fn short(text: &str) -> String {
    let line: String = text.chars().take(60).map(|letter| if letter == '\n' { ' ' } else { letter }).collect();
    if text.chars().count() > 60 {
        format!("{line}…")
    } else {
        line
    }
}

/// What was found while looking: the faults, each with where it was seen, and what is
/// only worth a look, each once, with where it was first seen and how often.
#[cfg(test)]
#[derive(Default)]
struct Found {
    faults: Vec<String>,
    notes: std::collections::BTreeMap<String, (String, usize)>,
}

#[cfg(test)]
impl Found {
    fn note(&mut self, what: String, at: &str) {
        self.notes.entry(what).or_insert_with(|| (at.to_owned(), 0)).1 += 1;
    }

    fn add(&mut self, other: Found) {
        self.faults.extend(other.faults);
        for (what, (at, times)) in other.notes {
            self.notes.entry(what).or_insert_with(|| (at, 0)).1 += times;
        }
    }

    /// What one view showed, frame after frame: `at` says which view it is.
    fn look(&mut self, at: &str, frames: &[Seen]) {
        // With `KISLAP_LOOKS_SHOW` set to the name of a view, as a fault names it, the
        // panel is written out line by line as it stood before and after its first jump.
        if std::env::var("KISLAP_LOOKS_SHOW").is_ok_and(|view| view == at) {
            // Without a jump, as it stood at the end.
            let moved = jumps(frames, Place::Panel);
            let index = moved
                .first()
                .and_then(|jump| frames.iter().position(|seen| seen.at == jump.at))
                .unwrap_or(frames.len().saturating_sub(1));
            for seen in &frames[index.saturating_sub(1)..(index + 1).min(frames.len())] {
                eprintln!("---- {at} at {:.2} s: from the top, how tall, from the left, to the right", seen.at);
                let mut lines: Vec<&Words> = seen.words.iter().filter(|words| words.place == Place::Panel).collect();
                lines.sort_by(|a, b| a.laid.top().total_cmp(&b.laid.top()));
                for words in lines {
                    eprintln!(
                        "{:7.1} {:5.1} {:7.1} {:7.1}  {}",
                        words.laid.top(),
                        words.laid.height(),
                        words.ink.left(),
                        words.ink.right(),
                        short(&words.text)
                    );
                }
            }
        }
        // Nothing that is written where it can be read may jump, in the panel on the
        // right, beside the scope or in the bars; nor may a line anywhere keep changing
        // its width.
        for place in [Place::Panel, Place::Scope, Place::Bars] {
            let moved = jumps(frames, place);
            if moved.is_empty() {
                continue;
            }
            let mut lines: Vec<String> = Vec::new();
            for jump in &moved {
                let list = |lines: &[String]| lines.iter().map(|line| format!("\"{}\"", short(line))).collect::<Vec<_>>().join(", ");
                let mut line = format!("\"{}\" by {:+.0},{:+.0}", short(&jump.text), jump.by.x, jump.by.y);
                if !jump.came.is_empty() {
                    line.push_str(&format!(" as {} came", list(&jump.came)));
                }
                if !jump.went.is_empty() {
                    line.push_str(&format!(" as {} went", list(&jump.went)));
                }
                if !lines.contains(&line) {
                    lines.push(line);
                }
            }
            let line = format!(
                "{at}: {place:?} jumped {} times in {} looks: {}",
                moved.len(),
                frames.len(),
                lines.join("; ")
            );
            // Once or twice something may really have happened: a part burnt, a capacitor
            // filled. Again and again is a line that cannot make up its mind.
            if moved.len() >= 3 {
                self.faults.push(line);
            } else {
                self.note(line, at);
            }
        }
        for place in [Place::Panel, Place::Scope, Place::Bars, Place::Canvas, Place::Lab] {
            for wobble in wobbles(frames, place) {
                let line = format!(
                    "{at}: in {place:?} \"{}\" changed its width {} times in {} looks, between {:.0} and {:.0} points: \"{}\" and \"{}\"",
                    short(&wobble.text),
                    wobble.times,
                    frames.len(),
                    wobble.from,
                    wobble.to,
                    short(&wobble.narrow),
                    short(&wobble.wide)
                );
                // By less than a digit is wide, it is the point that a reading gains
                // and loses as it passes a hundred: three digits are "99.9" and "100".
                // That is left as it is, and said.
                if wobble.times >= 3 && wobble.to - wobble.from >= DIGIT_WIDE {
                    self.faults.push(line);
                } else {
                    self.note(line, at);
                }
            }
        }
        let Some(last) = frames.last() else {
            return;
        };
        for words in cut(last) {
            self.faults.push(format!(
                "{at}: cut off in {:?}: \"{}\" runs from {:.0} to {:.0}, and is seen from {:.0} to {:.0}",
                words.place,
                short(&words.text),
                words.ink.left(),
                words.ink.right(),
                words.clip.left(),
                words.clip.right()
            ));
        }
        for (first, second) in over(last) {
            let line = format!(
                "in {:?} \"{}\" is drawn over \"{}\"",
                first.place,
                short(&plain(&second.text)),
                short(&plain(&first.text))
            );
            // Names and values on a drawing may touch where the drawing is crowded: that
            // is for whoever draws the circuit to see to.
            if first.place == Place::Canvas {
                self.note(line, at);
            } else {
                self.faults.push(format!("{at}: {line}"));
            }
        }
        for words in &last.words {
            if !words.missing.is_empty() {
                self.faults.push(format!("{at}: no font has {:?} of \"{}\"", words.missing, short(&words.text)));
            }
            if !words.in_sight() || words.place == Place::Canvas {
                continue;
            }
            if words.elided {
                self.note(format!("cut short with an ellipsis in {:?}: \"{}\"", words.place, short(&words.text)), at);
            }
            // Letters on the picture of a part are part of the picture: what is small
            // there is small as the part is. Anywhere else it is meant to be read.
            let picture = words.place == Place::Palette || words.clip.height() < 60.0;
            if words.size < 9.0 && !picture {
                self.note(format!("{:.1} points small in {:?}: \"{}\"", words.size, words.place, short(&plain(&words.text))), at);
            }
        }
    }

    /// The faults, each once.
    fn faults(&self) -> Vec<String> {
        let mut faults = self.faults.clone();
        faults.sort();
        faults.dedup();
        faults
    }

    fn notes(&self) -> Vec<String> {
        self.notes
            .iter()
            .map(|(what, (at, times))| format!("{what}  ({at}, and {} more times)", times - 1))
            .collect()
    }
}

/// How long a panel is given, in seconds, before what it does is held against it: what
/// is said of a part that does one thing and another by turns is settled by then.
#[cfg(test)]
const SETTLES_IN: f64 = 2.5;

/// One of the circuits that come with Kislap, run for `seconds`: all the while the panel
/// on the right is shown for nothing selected and for each part in turn, as if as many
/// people were watching as it has parts.
#[cfg(test)]
fn look_at_circuit(id: &str, seconds: f64) -> Found {
    let mut stage = Stage::new(
        Args {
            example: Some(id.to_owned()),
            ..Args::default()
        },
        TALL,
    );
    // The opening second: the simulation starts, a board's program gets going.
    stage.watch(1.0);
    let mut views: Vec<(String, Vec<crate::doc::PartId>, Vec<Seen>)> = vec![(format!("{id}, nothing selected"), Vec::new(), Vec::new())];
    for part in &stage.app.doc.parts {
        views.push((format!("{id}, {} selected", part.name), vec![part.id], Vec::new()));
    }
    let began = Instant::now();
    while began.elapsed().as_secs_f64() < SETTLES_IN + seconds {
        for (_, selection, frames) in &mut views {
            stage.app.editor.sel_parts = selection.clone();
            // The first frame after a change is still on its way: the second is kept.
            stage.draw();
            let seen = stage.draw();
            if began.elapsed().as_secs_f64() >= SETTLES_IN {
                frames.push(seen);
            }
            std::thread::sleep(Duration::from_millis(3));
        }
    }
    let mut found = Found::default();
    for (view, _, frames) in &views {
        found.look(view, frames);
        // A panel longer than the window was not looked at to its end.
        let end = frames
            .last()
            .map(|seen| lines(seen, Place::Panel))
            .and_then(|lines| lines.get(THE_END).map(|end| end.top()));
        if end.is_some_and(|end| end > TALL.y - 40.0) {
            found.faults.push(format!("{view}: the panel is longer than the window it is looked at in"));
        }
    }
    found
}

/// One of the circuits, as it stands on a screen of another scale: every panel of it once,
/// for words that are cut off, lie over others or lack a letter there. What jumps and
/// what shakes does so at any scale, and is looked for at one ([`look_at_circuit`]).
#[cfg(test)]
fn look_at_circuit_once(id: &str, scale: f32) -> Found {
    let mut stage = Stage::new(
        Args {
            example: Some(id.to_owned()),
            ..Args::default()
        },
        TALL,
    )
    .scaled(scale);
    stage.watch(0.8);
    let mut selections = vec![(format!("{id} at {scale}, nothing selected"), Vec::new())];
    for part in &stage.app.doc.parts {
        selections.push((format!("{id} at {scale}, {} selected", part.name), vec![part.id]));
    }
    let mut found = Found::default();
    for (view, selection) in selections {
        stage.app.editor.sel_parts = selection;
        stage.draw();
        stage.draw();
        let seen = stage.draw();
        found.look(&view, std::slice::from_ref(&seen));
    }
    found
}

/// Circuits in the 3D view or the thermal view, watched while they run: the names over
/// the parts and what is written beside the board may not jump, keep changing their width
/// or come and go. They share one graphics card and are drawn in turn, a frame of each
/// after a frame of the one before, so that nothing is asked of the card from two sides
/// at once. Nothing where this computer has no graphics card to draw the views with.
#[cfg(test)]
fn look_at_boards(views: &[(&str, crate::app::ViewMode)], seconds: f64) -> Option<Found> {
    let mut stages = Vec::new();
    for (id, mode) in views {
        let mut stage = Stage::new(
            Args {
                example: Some((*id).to_owned()),
                ..Args::default()
            },
            WINDOW,
        )
        .with_graphics()?;
        stage.app.view_mode = *mode;
        stages.push((format!("{id} in {mode:?}"), stage, Vec::new()));
    }
    // The views turn to their boards, the cameras find them, the parts warm up; then
    // every frame is kept.
    let began = Instant::now();
    let settles = SETTLES_IN + 1.0;
    while began.elapsed().as_secs_f64() < settles + seconds {
        let round = Instant::now();
        for (_, stage, frames) in &mut stages {
            let seen = stage.draw();
            if began.elapsed().as_secs_f64() >= settles {
                frames.push(seen);
            }
        }
        if let Some(rest) = Duration::from_millis(16).checked_sub(round.elapsed()) {
            std::thread::sleep(rest);
        }
    }
    let mut found = Found::default();
    let mut drawn = false;
    for (at, _, frames) in &stages {
        let Some(last) = frames.last() else {
            continue;
        };
        // Without a card that will do, the view says so in a sentence.
        if last.words.iter().any(|words| words.text.starts_with("The 3D view needs") || words.text.starts_with("This graphics driver cannot")) {
            continue;
        }
        drawn = true;
        let moved = jumps(frames, Place::Canvas);
        if moved.len() >= 3 {
            let mut lines: Vec<String> = moved.iter().map(|jump| format!("\"{}\" by {:+.0},{:+.0}", short(&jump.text), jump.by.x, jump.by.y)).collect();
            lines.sort();
            lines.dedup();
            found.faults.push(format!("{at}: what is written on the board jumped {} times in {} frames: {}", moved.len(), frames.len(), lines.join("; ")));
        }
        for wobble in wobbles(frames, Place::Canvas) {
            if wobble.times >= 3 && wobble.to - wobble.from >= DIGIT_WIDE {
                found.faults.push(format!(
                    "{at}: \"{}\" changed its width {} times: \"{}\" and \"{}\"",
                    short(&wobble.text),
                    wobble.times,
                    short(&wobble.narrow),
                    short(&wobble.wide)
                ));
            }
        }
        // Names that come and go, whatever they push about: each is counted by how often
        // it was there in one frame and not in the next.
        let mut turns: HashMap<String, usize> = HashMap::new();
        for pair in frames.windows(2) {
            let names = |seen: &Seen| -> Vec<String> { seen.words.iter().filter(|words| words.place == Place::Canvas).map(|words| plain(&words.text)).collect() };
            let (before, now) = (names(&pair[0]), names(&pair[1]));
            for name in before.iter().filter(|name| !now.contains(name)).chain(now.iter().filter(|name| !before.contains(name))) {
                *turns.entry(name.clone()).or_default() += 1;
            }
        }
        let mut turns: Vec<(String, usize)> = turns.into_iter().filter(|(_, times)| *times >= 3).collect();
        turns.sort();
        for (name, times) in turns {
            found.faults.push(format!("{at}: \"{}\" came and went {times} times in {} frames", short(&name), frames.len()));
        }
        for words in last.words.iter().filter(|words| words.place == Place::Canvas) {
            if !words.missing.is_empty() {
                found.faults.push(format!("{at}: no font has {:?} of \"{}\"", words.missing, short(&words.text)));
            }
        }
        found.note(format!("{} pieces of text on the board", last.words.iter().filter(|words| words.place == Place::Canvas).count()), at);
    }
    drawn.then_some(found)
}

/// One of the lessons, played in a hurry and without its voice, and read at the end of
/// every step, when everything of the step is there: its words, its drawing, the light.
#[cfg(test)]
fn look_at_lesson(index: usize) -> Found {
    let tour = &crate::tour::TOURS[index];
    let mut stage = Stage::new(Args::default(), WINDOW);
    stage.watch(0.2);
    stage.app.looked_at = true;
    stage.app.start_tour(index);
    let began = Instant::now();
    let mut found = Found::default();
    let mut steps = 0;
    loop {
        let seen = stage.draw();
        match stage.app.tour_waits_for_picture() {
            None => break,
            Some(_) if stage.app.tour.as_ref().is_some_and(|player| player.ended.is_some()) => break,
            Some((_, step, true, facts)) => {
                let at = format!("the lesson {}, step {}", tour.id, step + 1);
                if std::env::var("KISLAP_LOOKS_SHOW").is_ok_and(|view| view == at) {
                    eprintln!("---- {at}: from the left, from the top, to the right, to the foot");
                    for words in seen.words.iter().filter(|words| words.place == Place::Over) {
                        let ink = words.seen();
                        eprintln!("{:7.1} {:7.1} {:7.1} {:7.1}  {}", ink.left(), ink.top(), ink.right(), ink.bottom(), short(&words.text));
                    }
                }
                found.look(&at, std::slice::from_ref(&seen));
                for wrong in facts["wrong"].as_array().into_iter().flatten().filter_map(|wrong| wrong.as_str()) {
                    found.note(format!("{at}: {wrong}"), &at);
                }
                steps += 1;
                stage.app.tour_pictured();
            }
            Some(_) => {}
        }
        if began.elapsed() > Duration::from_secs(240) {
            found.faults.push(format!("the lesson {}: not over after four minutes, at step {} of {}", tour.id, steps + 1, tour.steps.len()));
            break;
        }
        std::thread::sleep(Duration::from_millis(4));
    }
    if steps < tour.steps.len() && began.elapsed() <= Duration::from_secs(240) {
        found.faults.push(format!("the lesson {}: {steps} of its {} steps were seen", tour.id, tour.steps.len()));
    }
    found
}

/// Something other than a circuit that the window can show: a practice problem, a lesson
/// of the radio bench, a page, a window over the work.
#[cfg(test)]
#[derive(Clone, Debug)]
enum Page {
    Practice(usize),
    /// A lesson of the radio bench, showing everything it has or the short of it.
    Radio(usize, bool),
    Watch,
    Apply,
    About,
    /// The window a board's program is written in, for the board of this circuit.
    Sketch(&'static str),
    Antenna,
    /// The window of the broker, over the circuit of two boards that speak MQTT.
    Broker,
    /// The home page, which Kislap opens on.
    Home,
    /// The page where a member of the Arcade Club signs in.
    Club,
    /// The menu of the circuits that come with Kislap, open.
    Examples,
    /// The File menu, open.
    File,
}

#[cfg(test)]
impl Page {
    fn all() -> Vec<Page> {
        let mut pages = Vec::new();
        pages.extend((0..crate::practice::PROBLEMS.len()).map(Page::Practice));
        for lesson in 0..crate::radio::LESSONS.len() {
            pages.push(Page::Radio(lesson, false));
            pages.push(Page::Radio(lesson, true));
        }
        pages.extend([Page::Watch, Page::Apply, Page::About, Page::Sketch("blink"), Page::Sketch("esp-blink"), Page::Antenna, Page::Broker]);
        pages.extend([Page::Home, Page::Club, Page::Examples, Page::File]);
        pages
    }

    /// The pages that are not the same for somebody who is not signed in to the Arcade
    /// Club: those that say so, and those with a lock on what is the club's.
    fn of_a_guest() -> Vec<Page> {
        vec![Page::Home, Page::Club, Page::Examples, Page::File, Page::About, Page::Apply, Page::Watch]
    }

    fn name(&self) -> String {
        match self {
            Page::Practice(index) => format!("the practice problem {}", crate::practice::PROBLEMS[*index].id),
            Page::Radio(index, detail) => format!(
                "the radio bench with {}, {}",
                crate::radio::LESSONS[*index].id,
                if *detail { "everything shown" } else { "the short of it" }
            ),
            Page::Watch => "the page of lessons".to_owned(),
            Page::Apply => "the page of applications".to_owned(),
            Page::About => "the window about Kislap".to_owned(),
            Page::Sketch(example) => format!("the sketch window of {example}"),
            Page::Antenna => "the window of the board antenna".to_owned(),
            Page::Broker => "the window of the broker".to_owned(),
            Page::Home => "the home page".to_owned(),
            Page::Club => "the page of the Arcade Club".to_owned(),
            Page::Examples => "the menu of examples".to_owned(),
            Page::File => "the File menu".to_owned(),
        }
    }

    /// The application with this page showing, in a window of this size on a screen of
    /// this scale.
    fn open(&self, size: Vec2, scale: f32) -> Stage {
        let example = match self {
            Page::Sketch(example) => *example,
            Page::Broker => "esp-mqtt",
            _ => "led",
        };
        let mut stage = Stage::new(
            Args {
                example: Some(example.to_owned()),
                ..Args::default()
            },
            size,
        )
        .scaled(scale);
        stage.watch(0.2);
        let app = &mut stage.app;
        match self {
            Page::Practice(index) => app.load_practice(*index),
            Page::Radio(index, detail) => {
                app.bench.detail = *detail;
                app.open_radio(Some(*index));
            }
            Page::Watch => app.watch_open = true,
            Page::Apply => app.apply_open = true,
            Page::About => app.open_about(),
            Page::Sketch(_) => {
                let board = app
                    .doc
                    .parts
                    .iter()
                    .find(|part| matches!(part.kind, crate::doc::PartKind::Board { .. } | crate::doc::PartKind::Esp { .. }))
                    .map(|part| part.id)
                    .expect("the circuit has a board");
                app.open_ide(board);
            }
            Page::Antenna => app.antenna = Some(crate::pcbant::Ask::default()),
            Page::Broker => app.open_broker(),
            Page::Home => app.open_home(),
            Page::Club => app.open_club(Some("The part \"555 timer\" is for the members of the club.".to_owned())),
            // A menu opens when its name in the bar is pressed. The File menu is at its
            // tallest with five circuits that were opened lately.
            Page::Examples | Page::File => {
                let name = if matches!(self, Page::Examples) { "examples" } else { "file" };
                app.settings.recent = (1..=5).map(|number| std::path::PathBuf::from(format!("C:/circuits/my circuit number {number}.kislap"))).collect();
                let at = app.spot_rect(name).expect("the menu has its name in the bar").center();
                stage.press(at);
            }
        }
        stage
    }
}

/// What is wrong with the look of one page in a window of one size: it is opened, given
/// a moment for what moves in to arrive, and read.
#[cfg(test)]
fn look_at_page(page: &Page, size: Vec2, scale: f32) -> Found {
    let mut stage = page.open(size, scale);
    // The boards of the broker need a few seconds to join the Wi-Fi and to connect:
    // the window is read when its lists have something in them.
    let frames = stage.watch(if matches!(page, Page::Broker) { 4.5 } else { 0.9 });
    let at = format!("{}, {} by {} at {scale}", page.name(), size.x, size.y);
    let mut found = Found::default();
    let Some(last) = frames.last() else {
        return found;
    };
    for words in cut(last) {
        found.faults.push(format!(
            "{at}: cut off in {:?}: \"{}\" runs from {:.0} to {:.0}, and is seen from {:.0} to {:.0}",
            words.place,
            short(&words.text),
            words.ink.left(),
            words.ink.right(),
            words.clip.left(),
            words.clip.right()
        ));
    }
    // The chart of the radio bench is a drawing that is all in sight, not a sheet that is
    // moved about under the window: words on it are held to its edge as well.
    if matches!(page, Page::Radio(..)) {
        for words in last.words.iter().filter(|words| words.place == Place::Canvas && words.in_sight()) {
            if words.ink.right() > words.clip.right() + 1.0 || words.ink.left() < words.clip.left() - 1.0 {
                found.faults.push(format!("{at}: \"{}\" runs past the edge of the chart", short(&words.text)));
            }
        }
    }
    for (first, second) in over(last) {
        if first.place == Place::Canvas {
            continue;
        }
        found.faults.push(format!(
            "{at}: in {:?} \"{}\" is drawn over \"{}\"",
            first.place,
            short(&second.text),
            short(&first.text)
        ));
    }
    for words in &last.words {
        if !words.missing.is_empty() {
            found.faults.push(format!("{at}: no font has {:?} of \"{}\"", words.missing, short(&words.text)));
        }
        // Words that run past the foot or the side of the window itself: a window over
        // the work that is larger than the screen it is on.
        let screen = Rect::from_min_size(Pos2::ZERO, size);
        let outside = words.ink.right() > screen.right() + 1.0 || words.ink.bottom() > screen.bottom() + 1.0;
        if outside && words.place == Place::Over && words.clip.contains_rect(words.ink) {
            found.faults.push(format!("{at}: \"{}\" is drawn past the edge of the window", short(&words.text)));
        }
        if words.elided && words.in_sight() && words.place != Place::Canvas {
            found.note(format!("cut short with an ellipsis in {:?}: \"{}\"", words.place, short(&words.text)), &at);
        }
    }
    found
}

/// Runs `look` on each of `things`, several at a time, and gathers what was found.
#[cfg(test)]
fn look_at_each<T: Sync>(things: &[T], look: impl Fn(&T) -> Found + Sync) -> Found {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;
    let next = AtomicUsize::new(0);
    let all: Mutex<Found> = Mutex::new(Found::default());
    let workers = std::thread::available_parallelism().map_or(2, |cores| cores.get()).clamp(1, 8);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(thing) = things.get(index) else {
                    break;
                };
                let found = look(thing);
                all.lock().unwrap().add(found);
            });
        }
    });
    all.into_inner().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame with these lines in the panel, each at this height.
    fn frame(at: f64, lines: &[(&str, f32)]) -> Seen {
        let clip = Rect::from_min_size(Pos2::new(980.0, 225.0), Vec2::new(300.0, 442.0));
        Seen {
            at,
            sideways: Vec::new(),
            ends: Vec::new(),
            covers: Vec::new(),
            words: lines
                .iter()
                .map(|(text, top)| {
                    let laid = Rect::from_min_size(Pos2::new(994.0, *top), Vec2::new(7.0 * text.len() as f32, 16.0));
                    Words {
                        text: (*text).to_owned(),
                        laid,
                        ink: laid.shrink(1.0),
                        clip,
                        rows: Vec::new(),
                        place: Place::Panel,
                        elided: false,
                        missing: Vec::new(),
                        size: 12.5,
                        laid_over: 0,
                    }
                })
                .collect(),
        }
    }

    #[test]
    fn a_line_that_comes_and_goes_makes_the_lines_under_it_jump() {
        let with = [("The sources deliver 0 W.", 524.0), ("Warmest part: LED1, about 28 °C.", 546.0), ("The parts", 584.0)];
        let without = [("The sources deliver 0 W.", 524.0), ("The parts", 562.0)];
        let frames: Vec<Seen> = (0..6)
            .map(|index| frame(index as f64 * 0.1, if index % 2 == 0 { &with } else { &without }))
            .collect();
        let found = jumps(&frames, Place::Panel);
        assert_eq!(found.len(), 5);
        assert_eq!(found[0].text, "The parts");
        assert_eq!(found[0].by, Vec2::new(0.0, -22.0));
    }

    #[test]
    fn a_reading_that_changes_where_it_stands_is_no_jump() {
        let frames = [
            frame(0.0, &[("Warmest part: LED1, about 28 °C.", 546.0), ("The parts", 584.0)]),
            frame(0.1, &[("Warmest part: LED1, about 131 °C.", 546.0), ("The parts", 584.0)]),
            // Another line in its place, as tall as it was.
            frame(0.2, &[("Nothing is warm.", 546.0), ("The parts", 584.0)]),
        ];
        assert!(jumps(&frames, Place::Panel).is_empty());
        // Elsewhere in the window nothing is said about the panel.
        assert!(jumps(&frames, Place::Palette).is_empty());
    }

    #[test]
    fn the_last_line_coming_and_going_is_a_jump_of_the_end() {
        let frames = [
            frame(0.0, &[("The parts", 584.0), ("It is warm.", 606.0)]),
            frame(0.1, &[("The parts", 584.0)]),
            frame(0.2, &[("The parts", 584.0), ("It is warm.", 606.0)]),
        ];
        let found = jumps(&frames, Place::Panel);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].text, THE_END);
    }

    #[test]
    fn numbers_are_taken_out_of_a_line() {
        assert_eq!(plain("about 28 °C"), "about # °C");
        assert_eq!(plain("1\u{a0}000× slower, 4.7 kΩ"), "#× slower, # kΩ");
        assert_eq!(plain("R1, R2."), "R#, R#.");
        assert_eq!(plain("it holds \u{2008}104 mV now"), plain("it holds 99.9 mV now"));
        for figure in ["# V", "-# mA", "#", "# %", "\u{2212}# kHz", "\u{2212}"] {
            assert!(only_a_figure(figure), "{figure}");
        }
        for line in ["About # °C", "R#", "# V at OUT", "Heat"] {
            assert!(!only_a_figure(line), "{line}");
        }
    }

    #[test]
    fn a_line_that_loses_and_gains_a_digit_wobbles() {
        // "6.1 mA" between "6.09 mA" and "6.11 mA": a digit less, and the line is narrower.
        let mut frames = Vec::new();
        for (index, text) in ["Lit, with 6.09 mA through it.", "Lit, with 6.1 mA through it.", "Lit, with 6.11 mA through it.", "Lit, with 6.1 mA through it."]
            .iter()
            .enumerate()
        {
            frames.push(frame(index as f64 * 0.1, &[(text, 500.0), ("The parts", 584.0)]));
        }
        let found = wobbles(&frames, Place::Panel);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].text.as_str(), found[0].times), ("Lit, with # mA through it.", 3));
        // As wide every time, it does not.
        let steady: Vec<Seen> = (0..4).map(|index| frame(index as f64 * 0.1, &[("Lit, with 6.09 mA through it.", 500.0)])).collect();
        assert!(wobbles(&steady, Place::Panel).is_empty());
    }

    #[test]
    fn a_figure_that_changes_legs_is_no_jump() {
        // The current that is negative is the base's in one frame and the emitter's in
        // the next: nothing has moved.
        let frames = [
            frame(0.0, &[("7.44 mA", 840.0), ("-44.6 mA", 870.0), ("37.1 mA", 900.0), ("Heat", 931.0)]),
            frame(0.1, &[("16.5 mA", 840.0), ("32.7 mA", 870.0), ("-49.3 mA", 900.0), ("Heat", 931.0)]),
        ];
        assert!(jumps(&frames, Place::Panel).is_empty());
    }

    #[test]
    fn words_past_the_edge_are_cut_and_words_on_words_are_over() {
        let mut seen = frame(0.0, &[("A line that is much too long for the panel it is in", 300.0), ("Another", 300.0), ("Below", 400.0)]);
        seen.words[0].ink.max.x = 1300.0;
        let found = cut(&seen);
        assert_eq!(found.len(), 1);
        assert!(found[0].text.starts_with("A line"));
        let pairs = over(&seen);
        assert_eq!(pairs.len(), 1);
        assert_eq!(pairs[0].1.text, "Another");
        // Where it is said that the place scrolls sideways, the long line is as it should be.
        seen.sideways.push(seen.words[0].clip);
        assert!(cut(&seen).is_empty());
    }

    #[test]
    fn the_application_draws_without_a_window() {
        let mut stage = Stage::new(
            Args {
                example: Some("led".to_owned()),
                ..Args::default()
            },
            WINDOW,
        );
        let frames = stage.watch(0.5);
        let last = frames.last().unwrap();
        let places = |place: Place| last.words.iter().filter(|words| words.place == place).count();
        // Every part of the window says something, and the panel names the circuit.
        for place in [Place::Panel, Place::Lab, Place::Palette, Place::Scope, Place::Canvas, Place::Bars] {
            assert!(places(place) > 0, "nothing is written in {place:?}");
        }
        assert!(last.words.iter().any(|words| words.place == Place::Panel && words.text == "LED with a series resistor"));
    }

    /// The bar at the top and the line at the foot, in the narrowest window there is, in
    /// the one a scripted run opens and in a wider one, with each of the three views
    /// showing and on the radio bench: nothing in them may be cut off or lie over
    /// something else.
    #[test]
    fn the_bars_have_room_for_everything_in_them() {
        let mut faults = Vec::new();
        // The last two are a screen of 1920 by 1080 dots set to 125 and to 150 per cent.
        let screens = [
            (SMALLEST, 1.0),
            (WINDOW, 1.0),
            (Vec2::new(1366.0, 768.0), 1.0),
            (Vec2::new(1920.0, 1080.0), 1.0),
            (Vec2::new(1536.0, 864.0), 1.25),
            (Vec2::new(1280.0, 720.0), 1.5),
        ];
        for (size, scale) in screens {
            let mut stage = Stage::new(
                Args {
                    example: Some("led".to_owned()),
                    ..Args::default()
                },
                size,
            )
            .scaled(scale);
            let mut look = |stage: &mut Stage, what: &str| {
                let frames = stage.watch(0.5);
                let last = frames.last().unwrap();
                let bars = Seen {
                    at: last.at,
                    sideways: Vec::new(),
                    ends: Vec::new(),
                    covers: Vec::new(),
                    words: last.words.iter().filter(|words| words.place == Place::Bars).cloned().collect(),
                };
                assert!(!bars.words.is_empty(), "{what}: nothing is written in the bars");
                for words in cut(&bars) {
                    faults.push(format!("{} wide at {scale}, {what}: \"{}\" is cut off", size.x, short(&words.text)));
                }
                for (first, second) in over(&bars) {
                    faults.push(format!(
                        "{} wide at {scale}, {what}: \"{}\" is drawn over \"{}\"",
                        size.x,
                        short(&second.text),
                        short(&first.text)
                    ));
                }
                // The time of the circuit is one of the things that have to be there.
                if what != "the radio bench" && !bars.words.iter().any(|words| words.in_sight() && plain(&words.text).ends_with("s") && plain(&words.text).starts_with('#')) {
                    faults.push(format!("{} wide at {scale}, {what}: the time of the circuit is not in sight", size.x));
                }
            };
            for (mode, what) in [
                (crate::app::ViewMode::Schematic, "the schematic"),
                (crate::app::ViewMode::Bench, "the 3D view"),
                (crate::app::ViewMode::Thermal, "the thermal view"),
            ] {
                stage.app.view_mode = mode;
                look(&mut stage, what);
            }
            stage.app.view_mode = crate::app::ViewMode::Schematic;
            stage.app.open_radio(Some(0));
            look(&mut stage, "the radio bench");
        }
        assert!(faults.is_empty(), "{} faults of the look:\n{}", faults.len(), faults.join("\n"));
    }

    /// Every circuit that comes with Kislap, watched while it runs: nothing in the panel
    /// on the right may jump again and again, be cut off, lack a letter or lie over
    /// something else. With `KISLAP_LOOKS=NAME` it is that circuit only (`all` for every
    /// one), and what is only worth a look is listed too; `KISLAP_LOOKS_SECONDS` is how
    /// long each is watched.
    #[test]
    fn nothing_jumps_or_is_cut_off_in_any_circuit() {
        let only = std::env::var("KISLAP_LOOKS").ok();
        let ids: Vec<&str> = crate::examples::EXAMPLES
            .iter()
            .map(|example| example.id)
            .filter(|id| only.as_deref().is_none_or(|only| only == "all" || only == *id))
            .collect();
        let seconds = std::env::var("KISLAP_LOOKS_SECONDS").ok().and_then(|text| text.parse().ok()).unwrap_or(4.0);
        let began = Instant::now();
        let found = look_at_each(&ids, |id| look_at_circuit(id, seconds));
        if only.is_some() {
            eprintln!("{} circuits looked at in {:.0} s", ids.len(), began.elapsed().as_secs_f64());
            for note in found.notes() {
                eprintln!("worth a look: {note}");
            }
        }
        // The circuits run by the clock on the wall, and no two looks see the same
        // moments: where a fault was seen, the circuit is looked at once more and for
        // twice as long, and what is held against it is what is seen then. A fault that
        // is one comes back; a reading that happened to pass a hundred three times in
        // five seconds does not.
        let mut faults = found.faults();
        if !faults.is_empty() {
            let again: Vec<&str> = ids
                .iter()
                .copied()
                .filter(|id| faults.iter().any(|fault| fault.split(',').next() == Some(*id)))
                .collect();
            eprintln!("looked at again: {again:?}, for\n{}", faults.join("\n"));
            faults = look_at_each(&again, |id| look_at_circuit(id, 2.0 * seconds)).faults();
        }
        assert!(faults.is_empty(), "{} faults of the look:\n{}", faults.len(), faults.join("\n"));
    }

    /// Every circuit once more, on a screen set to 125 and to 150 per cent: letters are
    /// set on whole dots, so what fits at one scale may be cut off at another.
    #[test]
    fn nothing_is_cut_off_on_a_screen_of_another_scale() {
        let ids: Vec<&str> = crate::examples::EXAMPLES.iter().map(|example| example.id).collect();
        let mut views = Vec::new();
        for scale in [1.25, 1.5] {
            views.extend(ids.iter().map(|id| (*id, scale)));
        }
        let found = look_at_each(&views, |(id, scale)| look_at_circuit_once(id, *scale));
        let faults = found.faults();
        assert!(faults.is_empty(), "{} faults of the look:\n{}", faults.len(), faults.join("\n"));
    }

    /// The 3D view and the thermal view of circuits in which something warms and cools:
    /// the names over the parts stay where they are, and stay. It needs a graphics card,
    /// which a computer that only runs tests may not have: there it says so and passes.
    #[test]
    fn the_names_over_the_board_stay_where_they_are() {
        let mut views = Vec::new();
        for id in ["heat", "blink", "blinker", "esp-blink", "regulator", "dimmer"] {
            for mode in [crate::app::ViewMode::Bench, crate::app::ViewMode::Thermal] {
                views.push((id, mode));
            }
        }
        match look_at_boards(&views, 4.0) {
            Some(found) => {
                if std::env::var("KISLAP_LOOKS").is_ok() {
                    for note in found.notes() {
                        eprintln!("worth a look: {note}");
                    }
                }
                let faults = found.faults();
                assert!(faults.is_empty(), "{} faults of the look:\n{}", faults.len(), faults.join("\n"));
            }
            None => eprintln!("no graphics card to draw the 3D view with: it was not looked at"),
        }
    }

    /// Every lesson, played and read step by step. There are more than a hundred of them
    /// and it takes some minutes, so it is asked for by name:
    /// `cargo test --release -p kislap-app looks -- --ignored`. With `KISLAP_LOOKS=NAME`
    /// it is the lesson of that name only.
    #[test]
    #[ignore = "plays every lesson: some minutes"]
    fn nothing_is_cut_off_in_any_lesson() {
        let only = std::env::var("KISLAP_LOOKS").ok().filter(|only| only != "all");
        let lessons: Vec<usize> = (0..crate::tour::TOURS.len())
            .filter(|index| only.as_deref().is_none_or(|only| crate::tour::TOURS[*index].id == only))
            .collect();
        let began = Instant::now();
        let found = look_at_each(&lessons, |index| look_at_lesson(*index));
        eprintln!("{} lessons looked at in {:.0} s", lessons.len(), began.elapsed().as_secs_f64());
        for note in found.notes() {
            eprintln!("worth a look: {note}");
        }
        // A lesson works with its hands by the clock on the wall. With eight of them
        // played at once on a busy computer, one may be too late for something it waits
        // for and end early: such a lesson is played once more, by itself, and what is
        // held against it is what is seen then.
        let mut faults = found.faults();
        let cut_short = |fault: &String| fault.contains("steps were seen") || fault.contains("not over after");
        let again: Vec<usize> = lessons
            .iter()
            .copied()
            .filter(|index| faults.iter().any(|fault| cut_short(fault) && fault.starts_with(&format!("the lesson {}:", crate::tour::TOURS[*index].id))))
            .collect();
        if !again.is_empty() {
            let of = |fault: &String, index: &usize| {
                let id = crate::tour::TOURS[*index].id;
                fault.starts_with(&format!("the lesson {id}:")) || fault.starts_with(&format!("the lesson {id},"))
            };
            faults.retain(|fault| !again.iter().any(|index| of(fault, index)));
            for index in again {
                eprintln!("played again by itself: {}", crate::tour::TOURS[index].id);
                faults.extend(look_at_lesson(index).faults());
            }
        }
        assert!(faults.is_empty(), "{} faults of the look:\n{}", faults.len(), faults.join("\n"));
    }

    /// Everything else the window can show (every practice problem, every lesson of the
    /// radio bench, the pages, the windows over the work), in the window a scripted run
    /// opens and in the smallest there is: nothing may be cut off, lie over something
    /// else, lack a letter or reach past the edge of the window.
    #[test]
    fn nothing_is_cut_off_on_any_page() {
        // The window a scripted run opens, the smallest there is, and what a screen of
        // 1920 by 1080 dots holds when Windows is set to 125 and to 150 per cent.
        let mut views = Vec::new();
        for page in Page::all() {
            for (size, scale) in [(WINDOW, 1.0), (SMALLEST, 1.0), (Vec2::new(1536.0, 864.0), 1.25), (Vec2::new(1280.0, 720.0), 1.5)] {
                views.push((page.clone(), size, scale));
            }
        }
        let found = look_at_each(&views, |(page, size, scale)| look_at_page(page, *size, *scale));
        if std::env::var("KISLAP_LOOKS").is_ok() {
            for note in found.notes() {
                eprintln!("worth a look: {note}");
            }
        }
        let faults = found.faults();
        assert!(faults.is_empty(), "{} faults of the look:\n{}", faults.len(), faults.join("\n"));
    }

    /// What somebody sees who is not signed in to the Arcade Club: the home page, the
    /// page where a member signs in, the locks in the menu of examples and in the palette.
    /// Whether somebody is signed in is one thing known to the whole program, and in the
    /// tests everybody is: this one is run by itself with `KISLAP_GUEST=1`, as
    /// `tools/check.ps1` does, and has nothing to look at otherwise.
    #[test]
    fn nothing_is_cut_off_for_somebody_who_is_not_signed_in() {
        if crate::edition::club() {
            println!("everybody is signed in here: run it alone with KISLAP_GUEST=1");
            return;
        }
        let mut views = Vec::new();
        for page in Page::of_a_guest() {
            for (size, scale) in [(WINDOW, 1.0), (SMALLEST, 1.0), (Vec2::new(1536.0, 864.0), 1.25), (Vec2::new(1280.0, 720.0), 1.5)] {
                views.push((page.clone(), size, scale));
            }
        }
        let mut found = look_at_each(&views, |(page, size, scale)| look_at_page(page, *size, *scale));
        // The palette from its head to its foot, with a lock on every tile of the club.
        found.add(look_at_circuit_once("led", 1.0));
        found.add(look_at_circuit_once("led", 1.25));
        let faults = found.faults();
        assert!(faults.is_empty(), "{} faults of the look:\n{}", faults.len(), faults.join("\n"));
        println!("looked at as somebody who is not signed in: {} views", views.len() + 2);
    }
}
