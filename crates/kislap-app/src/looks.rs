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
    /// It is a sentence with a hole in it: see [`gap`].
    pub gap: bool,
}

/// Whether a sentence has a hole in the middle of it: a run of spaces, or a new line that
/// begins further in and goes on with what the line before had not finished. That is
/// what is left of words that were written over several lines of the source and lost the
/// mark that joins a line to the next. Figures that are set in columns and the terms of
/// a formula stand apart on purpose, and are no sentence.
pub(crate) fn gap(text: &str) -> bool {
    let words = text
        .split_whitespace()
        .filter(|word| word.chars().count() >= 2 && word.chars().all(char::is_alphabetic))
        .count();
    if words < 8 {
        return false;
    }
    // A run of spaces between two words. Two things that are said on one line with a
    // mark between them, "36 Ω to the radio   ·   gain up to 5 dBi", stand apart on purpose.
    let hole = |line: &str| {
        let letters: Vec<char> = line.trim().chars().collect();
        let mut at = 0;
        while at < letters.len() {
            if letters[at] != ' ' {
                at += 1;
                continue;
            }
            let from = at;
            while at < letters.len() && letters[at] == ' ' {
                at += 1;
            }
            // (Trimmed, the line neither begins nor ends with a space.)
            if at - from >= 3 && from > 0 && at < letters.len() {
                let (left, right) = (letters[from - 1], letters[at]);
                if (left.is_alphanumeric() || ",.;:!?)".contains(left)) && (right.is_alphanumeric() || right == '(') {
                    return true;
                }
            }
        }
        false
    };
    let mut before: Option<&str> = None;
    for line in text.lines() {
        if hole(line) {
            return true;
        }
        if let Some(before) = before {
            let goes_on = line.starts_with("   ") && line.trim_start().chars().next().is_some_and(char::is_lowercase);
            let unfinished = before.trim_end().chars().last().is_some_and(|last| last.is_alphanumeric() || last == ',');
            if goes_on && unfinished {
                return true;
            }
        }
        before = Some(line);
    }
    false
}

/// The ordinary string literals of a Rust source, each with the line it begins on, as the
/// compiler reads them: a backslash at the end of a line takes the line break and the
/// indentation of the next line with it. Raw strings are left out: they hold listings,
/// which are laid out as they are meant to be.
#[cfg(test)]
fn literals(source: &str) -> Vec<(usize, String)> {
    let chars: Vec<char> = source.chars().collect();
    let at = |index: usize| chars.get(index).copied().unwrap_or('\0');
    let names = |index: usize| at(index).is_alphanumeric() || at(index) == '_';
    let mut found = Vec::new();
    let mut index = 0;
    let mut line = 1;
    while index < chars.len() {
        let (this, next) = (chars[index], at(index + 1));
        match this {
            '\n' => {
                line += 1;
                index += 1;
            }
            '/' if next == '/' => {
                while index < chars.len() && chars[index] != '\n' {
                    index += 1;
                }
            }
            '/' if next == '*' => {
                let mut depth = 1;
                index += 2;
                while index < chars.len() && depth > 0 {
                    if chars[index] == '/' && at(index + 1) == '*' {
                        depth += 1;
                        index += 2;
                    } else if chars[index] == '*' && at(index + 1) == '/' {
                        depth -= 1;
                        index += 2;
                    } else {
                        if chars[index] == '\n' {
                            line += 1;
                        }
                        index += 1;
                    }
                }
            }
            // A raw string, r"..." or r#"..."#, with a b before it or without: not part
            // of a name, as the r of `for` is.
            'r' if (next == '"' || next == '#') && (index == 0 || !names(index - 1) || (chars[index - 1] == 'b' && (index == 1 || !names(index - 2)))) => {
                let mut cursor = index + 1;
                let mut hashes = 0;
                while at(cursor) == '#' {
                    hashes += 1;
                    cursor += 1;
                }
                if at(cursor) != '"' {
                    index += 1;
                    continue;
                }
                cursor += 1;
                // To the quote that as many hashes follow.
                while cursor < chars.len() {
                    if chars[cursor] == '"' && (1..=hashes).all(|nth| at(cursor + nth) == '#') {
                        cursor += 1 + hashes;
                        break;
                    }
                    if chars[cursor] == '\n' {
                        line += 1;
                    }
                    cursor += 1;
                }
                index = cursor;
            }
            '"' => {
                let began = line;
                let mut text = String::new();
                index += 1;
                while index < chars.len() && chars[index] != '"' {
                    if chars[index] == '\\' {
                        match at(index + 1) {
                            '\n' => {
                                line += 1;
                                index += 2;
                                while index < chars.len() && chars[index].is_whitespace() {
                                    if chars[index] == '\n' {
                                        line += 1;
                                    }
                                    index += 1;
                                }
                            }
                            'n' => {
                                text.push('\n');
                                index += 2;
                            }
                            other => {
                                text.push(if other == '"' || other == '\\' { other } else { 'x' });
                                index += 2;
                            }
                        }
                        continue;
                    }
                    if chars[index] == '\n' {
                        line += 1;
                    }
                    text.push(chars[index]);
                    index += 1;
                }
                index += 1;
                found.push((began, text));
            }
            // A letter in quotes, or the name of a lifetime, which has no second quote.
            '\'' => {
                if next == '\\' {
                    index += 3;
                    while index < chars.len() && chars[index] != '\'' {
                        index += 1;
                    }
                    index += 1;
                } else if at(index + 2) == '\'' {
                    index += 3;
                } else {
                    index += 1;
                }
            }
            _ => index += 1,
        }
    }
    found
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
    /// The places that scroll up and down, where a line is cut off at the upper or the
    /// lower edge on purpose.
    pub upright: Vec<Rect>,
    /// The lowest that anything drawn reaches in each part of the window: a card, a
    /// button, a line of text.
    pub ends: Vec<(Place, f32)>,
    /// The grounds that were laid over the work, in the order they were painted in.
    pub covers: Vec<Rect>,
    /// The words that a small patch was laid over, and hid: a patch that names something
    /// may not lie on what is written.
    pub buried: Vec<Words>,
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
    /// The window is put away, as one that is minimised is.
    put_away: bool,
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
            put_away: false,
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
        let window = raw.viewports.entry(egui::ViewportId::ROOT).or_default();
        window.native_pixels_per_point = Some(self.scale);
        window.minimized = Some(self.put_away);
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
            buried: Vec::new(),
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
            buried: reader.buried,
            sideways: crate::scroll::sideways_noted(&self.ctx),
            upright: crate::scroll::upright_noted(&self.ctx),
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

    /// Whether a circuit is being run: it is asked to, it is not broken, and there is one.
    fn runs(&self) -> bool {
        self.app.running && self.app.snap.error.is_none() && !self.app.doc.parts.is_empty()
    }

    /// Lets the circuit run until it has got through so many seconds of its own time, at
    /// the pace it is asked to keep, and keeps every frame. On a computer with nothing
    /// else to do that is as long by the clock on the wall, and [`Stage::watch`] would
    /// do. The tests run many at a time, beside whatever else the computer is doing,
    /// and a circuit then gets through a fifth of its time, or less. A lamp was still
    /// warming up and a motor still gathering speed when the seconds allowed for it had
    /// passed on the wall, and what was read off them next was held against three tests,
    /// a different one each time the whole of them was run. So what a circuit is given
    /// to settle in is counted on its own clock. One that does not run is watched for
    /// that long by the wall, and none for more than [`LONGEST`] times that.
    pub(crate) fn settle(&mut self, seconds: f64) -> Vec<Seen> {
        let began = Instant::now();
        let mut through = Through::from(self);
        let mut frames = Vec::new();
        loop {
            let frame = Instant::now();
            frames.push(self.draw());
            if through.enough(self, began, seconds) {
                return frames;
            }
            if let Some(rest) = Duration::from_millis(16).checked_sub(frame.elapsed()) {
                std::thread::sleep(rest);
            }
        }
    }
}

/// How many times the seconds it was given a circuit is waited for at the most, by the
/// clock on the wall, before it is taken as it is.
#[cfg(test)]
const LONGEST: f64 = 8.0;

/// How much of its own time a circuit has got through since it was first asked: in
/// seconds of a screen, which is its time over the pace it is asked to keep. A circuit
/// slowed a thousand times gets through a second of a screen in a millisecond of its own.
#[cfg(test)]
struct Through {
    last: f64,
    seconds: f64,
}

#[cfg(test)]
impl Through {
    fn from(stage: &Stage) -> Self {
        Self {
            last: stage.app.snap.time,
            seconds: 0.0,
        }
    }

    /// Whether the circuit has had its seconds: those of the wall, and nine tenths of
    /// them on its own clock as well, unless it does not run or the wait is the longest.
    fn enough(&mut self, stage: &Stage, began: Instant, seconds: f64) -> bool {
        let now = stage.app.snap.time;
        // A circuit that is built anew begins its clock again: that is no time lost.
        if now > self.last {
            self.seconds += (now - self.last) / stage.app.doc.speed.max(1e-12);
        }
        self.last = now;
        let waited = began.elapsed().as_secs_f64();
        waited >= seconds && (!stage.runs() || self.seconds >= 0.9 * seconds || waited >= LONGEST * seconds)
    }
}

/// The graphics card the stages draw their 3D views with: one for all of them, made when
/// it is first asked for and kept to the end. Nothing where there is none.
fn graphics() -> Option<eframe::egui_wgpu::RenderState> {
    static CARD: std::sync::OnceLock<Option<eframe::egui_wgpu::RenderState>> = std::sync::OnceLock::new();
    CARD.get_or_init(|| {
        let options = crate::graphics_options(false);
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
    /// The words a small patch was laid over.
    buried: Vec<Words>,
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
                    // A patch no taller than a line of text is no page and no window:
                    // what it hides is kept, to be held against it.
                    if seen.height() <= 30.0 {
                        self.buried.extend(self.words.iter().filter(|words| seen.expand(1.0).contains_rect(words.seen())).cloned());
                    }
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
                // Words that are written with no ink are not there to be read: what fades
                // in is drawn from its first moment, where it will be or on its way there,
                // in a colour that cannot be seen yet.
                let ink = match text.override_text_color {
                    Some(colour) => colour.a(),
                    None => galley.job.sections.iter().map(|section| section.format.color.a()).max().unwrap_or(255),
                };
                if f32::from(ink) * text.opacity_factor < 8.0 {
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
                // What is set in the font of figures is set in columns: a listing, a table.
                let columns = galley.job.sections.iter().all(|section| match &section.format.font_id.family {
                    FontFamily::Monospace => true,
                    FontFamily::Name(name) => name.starts_with("mono"),
                    FontFamily::Proportional => false,
                });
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
                    gap: !columns && gap(&galley.job.text),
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

/// The words of a frame that are cut off at the top or at the foot of what they are in,
/// with which of the two it is. What scrolls up and down cuts a line at its own edge, and
/// says that it scrolls (`scroll::upright`): that is as it should be. Anything else that
/// cuts words there is a card, a button or a box that is too short for them.
pub(crate) fn cut_short(seen: &Seen) -> Vec<(&Words, &'static str)> {
    // What scrolls is drawn a little past its edge (three points), and what is in it is
    // cut to that: an edge is the edge of something that scrolls when it is this near.
    const NEAR: f32 = 4.5;
    // Sideways it only has to be the same place: what does not scroll sideways is cut,
    // to the left and the right, to whatever it lies in, which may be wider than it.
    let scrolls = |clip: Rect, edge: f32, of: fn(&Rect) -> f32| {
        seen.upright
            .iter()
            .any(|view| (of(view) - edge).abs() <= NEAR && view.left() < clip.right() && view.right() > clip.left())
    };
    let mut found = Vec::new();
    for words in seen.words.iter().filter(|words| !matches!(words.place, Place::Canvas | Place::Scope) && words.in_sight()) {
        if words.ink.bottom() > words.clip.bottom() + 1.5 && !scrolls(words.clip, words.clip.bottom(), |view| view.bottom()) {
            found.push((words, "at the foot"));
        } else if words.ink.top() < words.clip.top() - 1.5 && !scrolls(words.clip, words.clip.top(), |view| view.top()) {
            found.push((words, "at the top"));
        }
    }
    found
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
const TALL: Vec2 = Vec2::new(1280.0, 4800.0);

/// A window as tall as the longest page: the page of lessons with every card of it in
/// sight. What is not drawn cannot be read, and a page that is only looked at as it
/// opens is looked at down to the edge of the window and no further: the page of lessons
/// was, and a title that ran out of its card on the fourth screen was not seen until a
/// lesson scrolled there.
#[cfg(test)]
fn long() -> Vec2 {
    // A card of the page of lessons is a third of a row, and a row is some 260 points.
    Vec2::new(1280.0, 4000.0 + 100.0 * crate::tour::TOURS.len() as f32)
}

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
        for (words, edge) in cut_short(last) {
            self.faults.push(format!(
                "{at}: cut off {edge} in {:?}: \"{}\" runs from {:.0} down to {:.0}, and is seen from {:.0} to {:.0}",
                words.place,
                short(&words.text),
                words.ink.top(),
                words.ink.bottom(),
                words.clip.top(),
                words.clip.bottom()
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
            if words.gap {
                let hole = words.text.find("   ").unwrap_or(0);
                let from = words.text[..hole].char_indices().rev().nth(24).map_or(0, |(index, _)| index);
                self.faults.push(format!(
                    "{at}: a hole in the middle of a sentence in {:?}: \"{}\"",
                    words.place,
                    short(&words.text[from..])
                ));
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
    stage.settle(1.0);
    let mut views: Vec<(String, Vec<crate::doc::PartId>, Vec<Seen>)> = vec![(format!("{id}, nothing selected"), Vec::new(), Vec::new())];
    for part in &stage.app.doc.parts {
        views.push((format!("{id}, {} selected", part.name), vec![part.id], Vec::new()));
    }
    // It settles by its own clock ([`Stage::settle`]), and is then looked at for so many
    // seconds of the wall.
    let began = Instant::now();
    let mut through = Through::from(&stage);
    let mut kept_from: Option<Instant> = None;
    while kept_from.is_none_or(|from| from.elapsed().as_secs_f64() < seconds) {
        for (_, selection, frames) in &mut views {
            stage.app.editor.sel_parts = selection.clone();
            // The first frame after a change is still on its way: the second is kept.
            stage.draw();
            let seen = stage.draw();
            if kept_from.is_some() {
                frames.push(seen);
            }
            std::thread::sleep(Duration::from_millis(3));
        }
        if kept_from.is_none() && through.enough(&stage, began, SETTLES_IN) {
            kept_from = Some(Instant::now());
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
        // And so is the list of parts on the left, which grows with every part added.
        let parts_end = frames
            .last()
            .map(|seen| lines(seen, Place::Palette))
            .and_then(|lines| lines.get(THE_END).map(|end| end.top()));
        if parts_end.is_some_and(|end| end > TALL.y - 40.0) {
            found.faults.push(format!("{view}: the list of parts is longer than the window it is looked at in"));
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
    stage.settle(0.8);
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
    let mut stage = Stage::new(Args::default(), WINDOW);
    stage.watch(0.2);
    look_at_lesson_on(&mut stage, index)
}

/// The same on a stage that is already set: the lesson begins where whatever was played
/// before it has left the application, as it does for somebody who watches one lesson
/// after another.
#[cfg(test)]
fn look_at_lesson_on(stage: &mut Stage, index: usize) -> Found {
    let tour = &crate::tour::TOURS[index];
    stage.app.looked_at = true;
    // Each begins as a run that takes pictures begins it (`audit.rs`): the pages and the
    // windows of the one before are put away, and nothing else is.
    stage.app.watch_open = false;
    stage.app.apply_open = false;
    stage.app.antenna = None;
    stage.app.leave_radio();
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
                // The light goes to its place, and the panel scrolls to what is meant, over
                // a few frames. A run that takes pictures waits half a second for that
                // (`audit.rs`); this one waits as long while something is still wrong, and
                // holds against the step only what is wrong when it has stood still.
                let (mut seen, mut facts) = (seen, facts);
                let settling = Instant::now();
                // What is wrong with a frame as it stands: with the step, with the name of
                // what is lit, or with the look of it. A page that a step opens comes in
                // over a fifth of a second, and while it does its ground is not solid yet:
                // what is written under it shows through, and is read as words under words.
                // With eight lessons played at once on a busy computer the step was once
                // read in that moment.
                let unsettled = |stage: &Stage, seen: &Seen, facts: &serde_json::Value| {
                    let mut trial = Found::default();
                    trial.look("", std::slice::from_ref(seen));
                    facts["wrong"].as_array().is_some_and(|wrong| !wrong.is_empty()) || !under_the_tag(stage, seen).is_empty() || !trial.faults().is_empty()
                };
                while unsettled(stage, &seen, &facts) && settling.elapsed() < Duration::from_millis(700) {
                    std::thread::sleep(Duration::from_millis(8));
                    seen = stage.draw();
                    match stage.app.tour_waits_for_picture() {
                        Some((_, same, true, again)) if same == step => facts = again,
                        _ => break,
                    }
                }
                if std::env::var("KISLAP_LOOKS_SHOW").is_ok_and(|view| view == at) {
                    eprintln!("---- {at}: from the left, from the top, to the right, to the foot");
                    for words in seen.words.iter().filter(|words| words.place == Place::Over) {
                        let ink = words.seen();
                        eprintln!("{:7.1} {:7.1} {:7.1} {:7.1}  {}", ink.left(), ink.top(), ink.right(), ink.bottom(), short(&words.text));
                    }
                }
                found.look(&at, std::slice::from_ref(&seen));
                // The name of what is lit covers nothing that is written or to be pressed.
                for fault in under_the_tag(stage, &seen) {
                    found.faults.push(format!("{at}: {fault}"));
                }
                // What a step meant to light and did not, what it had to press and never
                // found, a circuit that cannot be worked out: each is a fault of the lesson.
                for wrong in facts["wrong"].as_array().into_iter().flatten().filter_map(|wrong| wrong.as_str()) {
                    found.faults.push(format!("{at}: {wrong}"));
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
        // And what there is to go by, for whoever has to find out why.
        let stands = match stage.app.tour.as_ref() {
            None => "the lesson has been put away".to_owned(),
            Some(player) => format!(
                "the lesson \"{}\" stands at step {}{}",
                crate::tour::TOURS[player.tour].id,
                player.step + 1,
                if player.ended.is_some() { ", and is over" } else { "" }
            ),
        };
        let said: Vec<&str> = stage.app.toasts.iter().map(|toast| toast.text.as_str()).collect();
        found.faults.push(format!(
            "the lesson {}: {steps} of its {} steps were seen; {stands}, {:.1} s after it began; the application said {said:?}",
            tour.id,
            tour.steps.len(),
            began.elapsed().as_secs_f64()
        ));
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
    /// The window of the frequency response, over a filter that has been swept.
    Response,
    /// The oscilloscope with its two cursors on, and what is read off them.
    Cursors,
    /// The home page, which Kislap opens on.
    Home,
    /// The page where a member of the Arcade Club signs in.
    Club,
    /// The home page and the page of the club for a member the list has a name for: the
    /// longest name that is kept, which has to have room wherever it is said.
    HomeOf,
    ClubOf,
    /// The menu of the circuits that come with Kislap, open.
    Examples,
    /// The File menu, open.
    File,
    /// The menu of practice problems and the menu of the radio bench, open.
    PracticeMenu,
    RadioMenu,
    /// One stage of one application, open.
    Stage(usize, usize),
    /// The three books of the applications, with one of them showing.
    Books(usize),
    /// A practice problem with its hint showing.
    Hinted(usize),
    /// A practice problem that was answered: rightly, or not.
    Answered(usize, bool),
    /// The opening, held at so many tenths of a second into it.
    Opening(u32),
    /// The closing, held at so many tenths of a second into it.
    Closing(u32),
    /// The question that is asked before work that was not saved is left.
    Unsaved,
    /// Things said at the foot of the window: the longest that are said there.
    Toasts,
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
        pages.extend([Page::Watch, Page::Apply, Page::About, Page::Sketch("blink"), Page::Sketch("esp-blink"), Page::Antenna, Page::Broker, Page::Response, Page::Cursors]);
        pages.extend([Page::Home, Page::Club, Page::HomeOf, Page::ClubOf, Page::Examples, Page::File, Page::PracticeMenu, Page::RadioMenu]);
        for (index, application) in crate::apply::APPLICATIONS.iter().enumerate() {
            pages.extend((0..application.stages.len()).map(|stage| Page::Stage(index, stage)));
        }
        pages.extend((0..crate::apply::Book::ALL.len()).map(Page::Books));
        for index in 0..crate::practice::PROBLEMS.len() {
            pages.extend([Page::Hinted(index), Page::Answered(index, true), Page::Answered(index, false)]);
        }
        // The opening from its first moment to its last, and the closing.
        pages.extend([2, 8, 15, 22, 30, 36, 42, 48, 54, 60, 66, 72, 78].map(Page::Opening));
        pages.extend([2, 5, 8, 11, 14].map(Page::Closing));
        pages.extend([Page::Unsaved, Page::Toasts]);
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
            Page::Response => "the window of the frequency response".to_owned(),
            Page::Cursors => "the oscilloscope with its cursors".to_owned(),
            Page::Home => "the home page".to_owned(),
            Page::Club => "the page of the Arcade Club".to_owned(),
            Page::HomeOf => "the home page of a member with a long name".to_owned(),
            Page::ClubOf => "the page of the Arcade Club of a member with a long name".to_owned(),
            Page::Examples => "the menu of examples".to_owned(),
            Page::File => "the File menu".to_owned(),
            Page::PracticeMenu => "the menu of practice problems".to_owned(),
            Page::RadioMenu => "the menu of the radio bench".to_owned(),
            Page::Stage(index, stage) => format!("the application {}, stage {}", crate::apply::APPLICATIONS[*index].id, stage + 1),
            Page::Books(book) => format!("the books of the applications, {}", crate::apply::Book::ALL[*book].name()),
            Page::Hinted(index) => format!("the practice problem {} with its hint", crate::practice::PROBLEMS[*index].id),
            Page::Answered(index, right) => format!(
                "the practice problem {} answered {}",
                crate::practice::PROBLEMS[*index].id,
                if *right { "rightly" } else { "wrongly" }
            ),
            Page::Opening(tenths) => format!("the opening at {:.1} s", *tenths as f32 / 10.0),
            Page::Closing(tenths) => format!("the closing at {:.1} s", *tenths as f32 / 10.0),
            Page::Unsaved => "the question about work that was not saved".to_owned(),
            Page::Toasts => "what is said at the foot of the window".to_owned(),
        }
    }

    /// The application with this page showing, in a window of this size on a screen of
    /// this scale.
    fn open(&self, size: Vec2, scale: f32) -> Stage {
        let example = match self {
            Page::Sketch(example) => *example,
            Page::Broker => "esp-mqtt",
            Page::Response | Page::Cursors => "rc",
            _ => "led",
        };
        let mut stage = Stage::new(
            Args {
                example: Some(example.to_owned()),
                // The opening is played where it is what is looked at, and the question
                // about unsaved work is asked where that is.
                intro: matches!(self, Page::Opening(_)),
                ask: matches!(self, Page::Unsaved),
                ..Args::default()
            },
            size,
        )
        .scaled(scale);
        if let Page::Opening(tenths) = self {
            stage.app.intro.held = Some(f64::from(*tenths) / 10.0);
        }
        stage.watch(0.2);
        let app = &mut stage.app;
        match self {
            Page::Opening(_) => {}
            Page::Closing(tenths) => app.outro.held = Some(f64::from(*tenths) / 10.0),
            Page::Stage(index, step) => {
                app.apply_open = true;
                app.apply_showing = crate::apply::Showing::One(*index, *step);
            }
            Page::Books(book) => {
                app.apply_open = true;
                app.apply_showing = crate::apply::Showing::Books(*book);
            }
            Page::Hinted(index) => {
                app.load_practice(*index);
                if let Some(session) = &mut app.practice {
                    session.hint = true;
                }
            }
            Page::Answered(index, right) => {
                app.load_practice(*index);
                // The longest a reading gets: three figures, a point and a unit with a prefix.
                let truth = 0.012_345;
                if let Some(session) = &mut app.practice {
                    session.answer = if *right { "12.3 m" } else { "123.4 m" }.to_owned();
                    session.hint = !*right;
                    session.stage = crate::practice::Stage::Done {
                        guess: if *right { truth } else { 10.0 * truth },
                        truth,
                        right: *right,
                    };
                }
                app.dark = false;
            }
            Page::Unsaved => {
                app.dirty = true;
                app.request(crate::shell::Leaving::Example(0));
            }
            Page::Toasts => {
                app.toast("Saved to C:\\Users\\Somebody With A Long Name\\Documents\\Kislap\\a circuit with a long name, second try.kislap", crate::theme::GREEN);
                app.toast("Could not open C:\\Users\\Somebody With A Long Name\\Documents\\Kislap\\old circuit.kislap: this file is not a circuit of Kislap", crate::theme::RED);
            }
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
            Page::Response => app.open_response(),
            Page::Cursors => app.scope.cursors = true,
            Page::Home => {
                app.settings.recent = (1..=5).map(|number| std::path::PathBuf::from(format!("C:/circuits/my circuit number {number}.kislap"))).collect();
                app.open_home();
            }
            Page::Club => app.open_club(Some("The part \"555 timer\" is for the members of the club.".to_owned())),
            Page::HomeOf | Page::ClubOf => {
                // Sixty letters, which is the most that is kept of a name, in words as
                // long as names have them; and given names that are four of those.
                let name = "Maximiliano Sebastian Bartholomew Montgomery-Villanueva Jr X".to_owned();
                assert_eq!(name.chars().count(), crate::club::NAME_LONGEST);
                let called = crate::club::Called {
                    name: Some(name),
                    first: Some("Maximiliano Sebastian Bartholomew".to_owned()),
                };
                app.settings.club = Some(crate::club::Pass::new("someone@example.com", crate::club::now()).called(&called));
                if matches!(self, Page::HomeOf) {
                    app.open_home();
                } else {
                    app.open_club(None);
                }
            }
            // A menu opens when its name in the bar is pressed. The File menu is at its
            // tallest with five circuits that were opened lately.
            Page::Examples | Page::File | Page::PracticeMenu | Page::RadioMenu => {
                let name = match self {
                    Page::Examples => "examples",
                    Page::File => "file",
                    Page::PracticeMenu => "practice-menu",
                    _ => "radio-menu",
                };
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
    let Some(mut last) = frames.last().cloned() else {
        return found;
    };
    read_page(&mut found, &at, &last, page, size);
    // What a page holds below what shows of it is read too. The sign that there is more
    // below is pressed, as somebody who reads the page presses it, until there is no more:
    // what is not drawn cannot be read, and a page that is looked at only as it opens is
    // looked at down to the edge of the window and no further.
    const SCREENS: usize = 400;
    let mut screens = 1;
    while let Some(sign) = last.words.iter().find(|words| words.text == "More below" && words.in_sight()).map(|words| words.seen().center()) {
        if screens == SCREENS {
            found.faults.push(format!("{at}: after {SCREENS} screens there is still more below"));
            break;
        }
        screens += 1;
        // With `KISLAP_LOOKS_SHOW` set to the name of the view, every press is said.
        if std::env::var("KISLAP_LOOKS_SHOW").is_ok_and(|view| view == at) {
            let signs = last.words.iter().filter(|words| words.text == "More below").count();
            eprintln!("---- {at}: screen {screens}, {signs} sign(s), pressed at {:.0}, {:.0}; what scrolls: {:?}", sign.x, sign.y, last.upright);
            for words in last.words.iter().filter(|words| (words.clip.center().x - sign.x).abs() < 0.5 * words.clip.width() && words.place == Place::Over) {
                eprintln!("     {:6.1} {:6.1} to {:6.1} {:6.1}, cut to {:?}: {}", words.ink.left(), words.ink.top(), words.ink.right(), words.ink.bottom(), words.clip, short(&words.text));
            }
        }
        stage.press(sign);
        let Some(next) = stage.watch(0.45).last().cloned() else {
            break;
        };
        last = next;
        read_page(&mut found, &format!("{at}, screen {screens}"), &last, page, size);
    }
    // What scrolls without such a sign is turned with the wheel of the mouse, most of a
    // screen at a time, until it stands still, and read at every stop. The panel on the
    // right is such a place: of a problem that was answered, what is under the answer
    // was below the edge of the window and was never read, and a row of three buttons
    // there ran out of the panel. The list of parts on the left is the same on every
    // page, and is read to its foot with every circuit ([`look_at_circuit`]).
    let parts = stage.app.spot_rect("palette");
    let views: Vec<Rect> = last
        .upright
        .iter()
        .copied()
        .filter(|view| view.height() > 60.0 && !parts.is_some_and(|parts| parts.expand(2.0).contains_rect(*view)))
        .collect();
    let mut turns = 0;
    for view in views {
        for _ in 0..SCREENS {
            let before = tops_in(&last, view);
            stage.wheel(view.center(), 0.8 * view.height());
            stage.watch(0.25);
            let next = stage.point_away();
            let scrolled = went_up(&before, &tops_in(&next, view));
            last = next;
            if !scrolled {
                break;
            }
            turns += 1;
            read_page(&mut found, &format!("{at}, after {turns} turn(s) of the wheel"), &last, page, size);
        }
    }
    found.note(format!("{screens} screen(s) of it read, and {turns} more by the wheel"), &at);
    found
}

/// Where each line stands that is written in what scrolls in `view`: the line without
/// its numbers, and its top.
#[cfg(test)]
fn tops_in(seen: &Seen, view: Rect) -> Vec<(String, f32)> {
    seen.words
        .iter()
        .filter(|words| view.expand(2.0).contains_rect(words.clip) && words.in_sight())
        .map(|words| (plain(&words.text), words.laid.top()))
        .collect()
}

/// Whether what is written went up between two looks: whether what it is written in was
/// scrolled down. The lines that are in both are asked, and most of them have to agree: a
/// reading that changes, or a line that is added, is not a scroll.
#[cfg(test)]
fn went_up(before: &[(String, f32)], after: &[(String, f32)]) -> bool {
    let mut up = 0;
    let mut same = 0;
    for (text, top) in before {
        // The nearest line with the same words: a page may say the same thing twice.
        let Some(now) = after.iter().filter(|(other, _)| other == text).map(|(_, now)| *now).min_by(|a, b| (a - top).abs().total_cmp(&(b - top).abs())) else {
            continue;
        };
        if now < top - 4.0 {
            up += 1;
        } else if (now - top).abs() <= 4.0 {
            same += 1;
        }
    }
    // Everything went out of sight at once: a screenful of other lines came.
    let all_new = !before.is_empty() && !after.is_empty() && before.iter().all(|(text, _)| !after.iter().any(|(other, _)| other == text));
    up > same || all_new
}

/// What is wrong with one frame of a page.
#[cfg(test)]
fn read_page(found: &mut Found, at: &str, last: &Seen, page: &Page, size: Vec2) {
    // With `KISLAP_LOOKS_WORDS` set to some words, where those are written is said for
    // every frame that is read: to see why something is held against a page.
    if let Ok(wanted) = std::env::var("KISLAP_LOOKS_WORDS") {
        for words in last.words.iter().filter(|words| words.text.contains(&wanted)) {
            eprintln!(
                "---- {at}: \"{}\" in {:?}: ink from {:.1}, {:.1} to {:.1}, {:.1}; cut to {:.1}, {:.1} to {:.1}, {:.1}",
                short(&words.text),
                words.place,
                words.ink.left(),
                words.ink.top(),
                words.ink.right(),
                words.ink.bottom(),
                words.clip.left(),
                words.clip.top(),
                words.clip.right(),
                words.clip.bottom()
            );
        }
    }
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
    for (words, edge) in cut_short(last) {
        found.faults.push(format!(
            "{at}: cut off {edge} in {:?}: \"{}\" runs from {:.0} down to {:.0}, and is seen from {:.0} to {:.0}",
            words.place,
            short(&words.text),
            words.ink.top(),
            words.ink.bottom(),
            words.clip.top(),
            words.clip.bottom()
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
            found.note(format!("cut short with an ellipsis in {:?}: \"{}\"", words.place, short(&words.text)), at);
        }
    }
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

/// Something in the window that takes a press.
#[cfg(test)]
#[derive(Clone, Debug)]
struct Pressable {
    id: egui::Id,
    /// Where it takes a press: as much of that as is in the window.
    at: Rect,
    /// The layer it is in: the bench, a page, a window, a menu.
    layer: egui::LayerId,
}

#[cfg(test)]
impl Stage {
    /// Everything of the frame just drawn that takes a press and that the Tab key goes
    /// to: buttons, cards, fields, the names of menus, from the top of the window down. A
    /// line of text takes presses too, since it can be selected with the mouse, and is
    /// not one of them.
    fn pressables(&self) -> Vec<Pressable> {
        let screen = Rect::from_min_size(Pos2::ZERO, self.size);
        let mut found = self.ctx.viewport(|viewport| {
            let mut found = Vec::new();
            for (layer, widgets) in viewport.prev_pass.widgets.layers() {
                for widget in widgets {
                    let at = widget.interact_rect.intersect(screen);
                    if widget.enabled && widget.sense.senses_click() && widget.sense.is_focusable() && at.width() >= 4.0 && at.height() >= 4.0 {
                        found.push(Pressable { id: widget.id, at, layer: *layer });
                    }
                }
            }
            found
        });
        found.sort_by(|a, b| (a.at.top(), a.at.left(), a.id.value()).partial_cmp(&(b.at.top(), b.at.left(), b.id.value())).unwrap());
        found
    }

    /// Whether something to press is on top where it is: not under a page, a window or a
    /// menu that has been laid over it.
    fn on_top(&self, target: &Pressable) -> bool {
        self.ctx.layer_id_at(target.at.center()).is_none_or(|top| top == target.layer)
    }

    /// Everything at a point that the mouse can do something to, from the back to the
    /// front, for a report: what it takes, where it is, and whether the pointer is on it
    /// as egui has it.
    fn under(&self, at: Pos2) -> Vec<String> {
        let hovered = self.hovered();
        self.ctx.viewport(|viewport| {
            let mut found = Vec::new();
            for (layer, widgets) in viewport.prev_pass.widgets.layers() {
                for (order, widget) in widgets.iter().enumerate() {
                    if !widget.interact_rect.contains(at) || !(widget.sense.senses_click() || widget.sense.senses_drag()) {
                        continue;
                    }
                    let rect = widget.interact_rect;
                    found.push(format!(
                        "{} {order}: {}{}{}{} from {:.0}, {:.0} to {:.0}, {:.0}{}",
                        layer.short_debug_format(),
                        if widget.sense.senses_click() { "press " } else { "" },
                        if widget.sense.senses_drag() { "drag " } else { "" },
                        if widget.sense.is_focusable() { "keys " } else { "" },
                        if widget.enabled { "" } else { "(off) " },
                        rect.left(),
                        rect.top(),
                        rect.right(),
                        rect.bottom(),
                        if hovered.contains(&widget.id) { ", pointed at" } else { "" }
                    ));
                }
            }
            found
        })
    }

    /// Moves the pointer to a point, without pressing, and draws a frame.
    fn point_at(&mut self, at: Pos2) -> Seen {
        self.events = vec![egui::Event::PointerMoved(at)];
        self.draw()
    }

    /// Turns the wheel of the mouse with the pointer at a point: what scrolls there goes
    /// down by so many points, over the next few frames.
    fn wheel(&mut self, at: Pos2, down: f32) {
        self.events = vec![
            egui::Event::PointerMoved(at),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -down),
                modifiers: egui::Modifiers::default(),
            },
        ];
        self.draw();
    }

    /// Takes the pointer out of the window.
    fn point_away(&mut self) -> Seen {
        self.events = vec![egui::Event::PointerGone];
        self.draw()
    }

    /// What the pointer is on, as egui has it: the things that would take a press or a
    /// drag where it is now.
    fn hovered(&self) -> Vec<egui::Id> {
        self.ctx.interaction_snapshot(|snapshot| snapshot.hovered.iter().copied().collect())
    }

    /// A line of text that lies behind something to press and takes its press at one
    /// point of it (so much of its width and of its height from its upper left corner):
    /// that point, and where the line is. Of two things under the pointer egui gives the
    /// press to the one behind when that is thin, and less than half as thick as the one
    /// in front (it finds the handle at the edge of a window that way). A line of text
    /// can be selected with the mouse, so it takes presses, and it is thin.
    ///
    /// What is on the screen moves while this is asked: a card arrives when a board has
    /// asked for the internet, a line is added when a part warms up. So the thing is
    /// looked for where it is now, and asked about again if it moved while the pointer
    /// was on its way.
    fn taken_by_a_line_behind(&mut self, target: &Pressable, share: (f32, f32)) -> Option<(Pos2, Rect)> {
        let now = |stage: &Stage| stage.pressables().into_iter().find(|other| other.id == target.id);
        for _ in 0..3 {
            let here = now(self)?;
            let at = here.at.min + egui::vec2(share.0 * here.at.width(), share.1 * here.at.height());
            self.point_at(at);
            let hovered = self.hovered();
            let stood = now(self).is_some_and(|after| (after.at.min - here.at.min).length() < 0.5 && (after.at.max - here.at.max).length() < 0.5);
            if !stood {
                continue;
            }
            if hovered.contains(&target.id) {
                return None;
            }
            if std::env::var("KISLAP_LOOKS_SHOW").is_ok() {
                eprintln!("---- at {:.0}, {:.0} the pointer is not on what is there to press; under it, from the back:", at.x, at.y);
                for line in self.under(at) {
                    eprintln!("     {line}");
                }
            }
            return self.ctx.viewport(|viewport| {
                let widgets = &viewport.prev_pass.widgets;
                let (layer, order) = widgets.order(target.id)?;
                hovered.iter().find_map(|id| {
                    let (other_layer, other_order) = widgets.order(*id)?;
                    let other = widgets.get(*id)?;
                    (other_layer == layer && other_order < order && other.sense.senses_click() && !other.sense.is_focusable()).then_some((at, other.interact_rect))
                })
            });
        }
        None
    }

    /// What something to press is called, for a report: the name a script knows it by, or
    /// what is written on it, or where it is.
    fn called(&self, seen: &Seen, target: &Pressable) -> String {
        let spot = self
            .app
            .spots_now()
            .into_iter()
            .filter(|(_, rect)| rect.expand(3.0).contains_rect(target.at) && rect.area() <= 4.0 * target.at.area().max(1.0))
            .min_by(|a, b| a.1.area().total_cmp(&b.1.area()))
            .map(|(name, _)| name);
        let written: Vec<String> = seen
            .words
            .iter()
            .filter(|words| words.in_sight() && target.at.contains(words.seen().center()))
            .map(|words| short(&plain(&words.text)))
            .take(2)
            .collect();
        match (spot, written.is_empty()) {
            (Some(spot), true) => format!("`{spot}`"),
            (Some(spot), false) => format!("`{spot}` (\"{}\")", written.join(" / ")),
            (None, false) => format!("\"{}\"", written.join(" / ")),
            (None, true) => {
                // Neither a name nor words of its own: what is written nearest to it.
                let middle = target.at.center();
                let near = seen
                    .words
                    .iter()
                    .filter(|words| words.in_sight() && words.seen().distance_to_pos(middle) <= 90.0)
                    .min_by(|a, b| a.seen().distance_to_pos(middle).total_cmp(&b.seen().distance_to_pos(middle)));
                match near {
                    Some(words) => format!("what is at {:.0}, {:.0}, by \"{}\"", middle.x, middle.y, short(&plain(&words.text))),
                    None => format!("what is at {:.0}, {:.0}", middle.x, middle.y),
                }
            }
        }
    }
}

/// What the tag that names what a lesson has its light on lies on: words, or something
/// to press. It is there to say what is lit, and may hide none of it; nor may it lie on
/// what is written beside the light, half covered.
#[cfg(test)]
fn under_the_tag(stage: &Stage, seen: &Seen) -> Vec<String> {
    let Some((tag, says)) = stage.app.tour_tag() else {
        return Vec::new();
    };
    let on = |other: Rect| {
        let both = tag.intersect(other);
        both.width() > 1.5 && both.height() > 1.5
    };
    let mut found = Vec::new();
    for words in seen.words.iter().chain(&seen.buried) {
        if words.text != says && words.in_sight() && on(words.seen()) {
            found.push(format!("the name of what is lit, \"{says}\", lies on \"{}\"", short(&words.text)));
        }
    }
    // A button, a tile, a box to write in: not the tall things that take a press anywhere
    // on them, as the canvas does. A sliver of its edge under the tag is no harm.
    for target in stage.pressables() {
        if target.at.height() <= 80.0 && target.at.width() > 12.0 && target.at.height() > 12.0 && on(target.at.shrink(5.0)) && stage.on_top(&target) {
            found.push(format!("the name of what is lit, \"{says}\", lies on {}, which is there to press", stage.called(seen, &target)));
        }
    }
    found.sort();
    found.dedup();
    found
}

/// A place the application can be in, to press everything there.
#[cfg(test)]
#[derive(Clone, Debug)]
enum Scene {
    /// A circuit on the bench with nothing selected: the bars, the parts, the scope.
    Bench(&'static str),
    /// A part of a circuit, selected: what its panel on the right has to press.
    Part(&'static str, String),
    /// A page, a window or a menu.
    Page(Page),
}

#[cfg(test)]
impl Scene {
    /// Every place there is: the bench, the panel of one part of every kind there is in
    /// the circuits that come with Kislap, and every page.
    fn all() -> Vec<Scene> {
        let mut scenes = vec![Scene::Bench("led"), Scene::Bench("blinker"), Scene::Bench("esp-blink")];
        let mut kinds: Vec<String> = Vec::new();
        for example in crate::examples::EXAMPLES {
            let doc = (example.build)();
            for part in &doc.parts {
                // A unit is a kind by its number; everything else by what it is.
                let kind = match &part.kind {
                    crate::doc::PartKind::Unit { number, .. } => format!("unit {number}"),
                    other => other.title().to_owned(),
                };
                if !kinds.contains(&kind) {
                    kinds.push(kind);
                    scenes.push(Scene::Part(example.id, part.name.clone()));
                }
            }
        }
        // Every page; of the pages there are a great many of, those that differ in what
        // they have to press: the first stage of every application and every stage of the
        // first, one problem with its hint and one that was answered each way, and the
        // opening at one moment of it.
        let worth = |page: &Page| match page {
            Page::Stage(index, stage) => *stage == 0 || *index == 0,
            Page::Hinted(index) | Page::Answered(index, _) => *index == 0,
            Page::Opening(tenths) => *tenths == 30,
            Page::Closing(_) | Page::Toasts => false,
            _ => true,
        };
        scenes.extend(Page::all().into_iter().filter(worth).map(Scene::Page));
        scenes
    }

    fn name(&self) -> String {
        match self {
            Scene::Bench(id) => format!("the bench with {id}"),
            Scene::Part(id, part) => format!("the panel of {part} in {id}"),
            Scene::Page(page) => page.name(),
        }
    }

    /// The window it is opened in: tall enough for everything on it to be in sight, since
    /// what is scrolled out of sight is not drawn and cannot be pressed.
    fn size(&self) -> Vec2 {
        match self {
            Scene::Page(Page::Watch) => long(),
            Scene::Page(Page::Examples | Page::File | Page::PracticeMenu | Page::RadioMenu) => Vec2::new(1280.0, 1100.0),
            _ => TALL,
        }
    }

    fn open(&self) -> Stage {
        let example = |id: &str| {
            Stage::new(
                Args {
                    example: Some(id.to_owned()),
                    ..Args::default()
                },
                self.size(),
            )
        };
        let mut stage = match self {
            Scene::Bench(id) => example(id),
            Scene::Part(id, name) => {
                let mut stage = example(id);
                stage.watch(0.1);
                let part = stage.app.doc.parts.iter().find(|part| &part.name == name).map(|part| part.id).expect("the part is in its circuit");
                stage.app.editor.sel_parts = vec![part];
                stage
            }
            Scene::Page(page) => page.open(self.size(), 1.0),
        };
        // What moves in when it opens has arrived.
        stage.watch(if matches!(self, Scene::Page(Page::Broker)) { 4.0 } else { 0.5 });
        stage
    }

    /// The part of the window whose things are pressed: for the panel of a part, the panel.
    fn within(&self, stage: &Stage) -> Option<Rect> {
        match self {
            Scene::Part(..) => stage.app.spot_rect("inspector"),
            _ => None,
        }
    }
}

/// What a place looks like, to tell whether a press changed anything: what there is to
/// press, and what is written, without its numbers and without what Kisla says in her
/// room, which changes by itself.
#[cfg(test)]
fn face(stage: &Stage, seen: &Seen) -> (Vec<u64>, Vec<String>) {
    let mut ids: Vec<u64> = stage.pressables().iter().map(|target| target.id.value()).collect();
    ids.sort_unstable();
    // A figure alone is a reading: the time of the circuit goes on whatever is pressed,
    // and is "# ms" in one look and "# s" in the next.
    let mut words: Vec<String> = seen
        .words
        .iter()
        .filter(|words| !matches!(words.place, Place::Lab | Place::Canvas | Place::Scope))
        .map(|words| plain(&words.text))
        .filter(|line| !only_a_figure(line))
        .collect();
    words.sort();
    (ids, words)
}

/// What the last panic said, when a press broke the application.
#[cfg(test)]
static BROKE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Everything there is to press in one place, pressed: one thing after another, each in
/// the place as it opens. Three things are held against it. A press that breaks the
/// application. Something that cannot be pressed where it is drawn, because a line of
/// text behind it takes the press. And what a press brings up, looked at as every page
/// is: nothing cut off, nothing over anything else.
#[cfg(test)]
fn press_everything(scene: &Scene) -> Found {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let name = scene.name();
    let size = scene.size();
    let mut found = Found::default();
    let mut stage = scene.open();
    let mut seen = stage.point_away();
    let region = scene.within(&stage);
    let targets: Vec<Pressable> = stage.pressables().into_iter().filter(|target| region.is_none_or(|region| region.contains(target.at.center()))).collect();
    let labels: Vec<String> = targets.iter().map(|target| stage.called(&seen, target)).collect();
    // First, with nothing pressed: can each be reached where it is drawn?
    for (target, label) in targets.iter().zip(&labels) {
        let small = target.at.width().min(target.at.height()) < 12.0;
        let points: &[(f32, f32)] = if small { &[(0.5, 0.5)] } else { &[(0.5, 0.5), (0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] };
        for share in points {
            if let Some((at, line)) = stage.taken_by_a_line_behind(target, *share) {
                found.faults.push(format!(
                    "{name}: {label} cannot be pressed at {:.0}, {:.0}: the line of text behind it, from {:.0}, {:.0} to {:.0}, {:.0}, takes the press",
                    at.x,
                    at.y,
                    line.left(),
                    line.top(),
                    line.right(),
                    line.bottom()
                ));
                break;
            }
        }
    }
    seen = stage.point_away();
    let untouched = face(&stage, &seen);
    let mut pressed = 0;
    let mut changed = 0;
    let mut began = 0;
    for (target, label) in targets.iter().zip(&labels) {
        // Where it is now: it may have moved a little since the place was opened.
        let Some(here) = stage.pressables().into_iter().find(|other| other.id == target.id) else {
            found.note(format!("{name}: {label} was gone when its turn came"), &name);
            continue;
        };
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            stage.press(here.at.center());
            stage.draw();
            stage.point_away()
        }));
        pressed += 1;
        let after = match outcome {
            Ok(after) => after,
            Err(_) => {
                let said = BROKE.lock().unwrap().take().unwrap_or_else(|| "it did not say why".to_owned());
                found.faults.push(format!("{name}: a press on {label} breaks the application: {said}"));
                stage = scene.open();
                stage.point_away();
                continue;
            }
        };
        let now = face(&stage, &after);
        if now == untouched {
            continue;
        }
        // With `KISLAP_LOOKS_SHOW` set to the name of the place, what a press changed is said.
        if std::env::var("KISLAP_LOOKS_SHOW").is_ok_and(|view| view == name) {
            let came: Vec<&String> = now.1.iter().filter(|words| !untouched.1.contains(words)).take(6).collect();
            let went: Vec<&String> = untouched.1.iter().filter(|words| !now.1.contains(words)).take(6).collect();
            eprintln!("---- {name}: after {label}: {} things to press where there were {}; came {came:?}; went {went:?}", now.0.len(), untouched.0.len());
        }
        changed += 1;
        // A press that begins a lesson: the lesson is not looked at here, in the middle of
        // what it is writing. Every lesson is played to its end and read step by step by
        // the looks of the lessons; here it is enough that it began and broke nothing.
        if stage.app.tour.is_some() || stage.app.tour_wanted.is_some() {
            began += 1;
            stage = scene.open();
            stage.point_away();
            continue;
        }
        // Something came of it: it is given a moment to arrive, and looked at.
        let looked = catch_unwind(AssertUnwindSafe(|| stage.watch(0.35).last().cloned()));
        match looked {
            Ok(Some(last)) => {
                let mut here = Found::default();
                read_page(&mut here, &format!("{name}, after a press on {label}"), &last, &Page::About, size);
                found.add(here);
            }
            Ok(None) => {}
            Err(_) => {
                let said = BROKE.lock().unwrap().take().unwrap_or_else(|| "it did not say why".to_owned());
                found.faults.push(format!("{name}: a press on {label} breaks the application a moment later: {said}"));
            }
        }
        // The next is pressed in the place as it opens, not in what this press made of it.
        stage = scene.open();
        stage.point_away();
    }
    found.note(format!("{pressed} things pressed, {changed} of them changed what is on the screen, {began} of those began a lesson"), &name);
    found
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
            upright: Vec::new(),
            ends: Vec::new(),
            covers: Vec::new(),
            buried: Vec::new(),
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
                        gap: false,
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

    /// What the oscilloscope says of a signal is what the signal is, also in the moment
    /// after something else in the circuit was changed. The generator of the rectifier
    /// gives a sine before the switch is closed and after it, and two things are held.
    ///
    /// A changed value makes the circuit anew, and the scope begins again with it: it may
    /// not call the sine a triangle for a moment, as it did when what it measured held a
    /// little of the circuit as it was and a little of it as it is.
    ///
    /// Closing the switch does not make the circuit anew. The capacitor fills in the
    /// first rise that reaches it, through the two ohms inside the generator, and that
    /// one period of the generator is not a sine: while it is among the periods the
    /// scope measures, "a repeating signal" is what it is, and when it has gone by the
    /// scope says a sine again. Whether that period is among them depends on the moment
    /// the switch closes in. This test once asked for nothing but a sine and waited by
    /// the clock on the wall: it passed on a computer with nothing else to do, and
    /// failed on a busy one (LEARNED 158). It waits by the clock of the circuit now, and
    /// says what may be heard in each stretch.
    #[test]
    fn the_scope_keeps_calling_a_sine_a_sine() {
        let mut stage = Stage::new(
            Args {
                example: Some("rectifier".to_owned()),
                ..Args::default()
            },
            WINDOW,
        );
        // What it says a signal is: one of the sentences that name a kind of signal.
        let kinds = [
            "A sine wave",
            "A square wave",
            "A pulse train",
            "A triangle wave",
            "A sawtooth",
            "A repeating signal",
            "Steady DC",
            "DC with ripple",
            "A signal too fast",
            "A radio signal",
        ];
        // The kinds it named in a row of frames, each once for as long as it was said.
        // While it waits for enough of the signal it names none, and that is no fault.
        let named = |frames: &[Seen]| {
            let mut heard: Vec<&str> = Vec::new();
            for seen in frames {
                let said = seen
                    .words
                    .iter()
                    .filter(|words| words.place == Place::Scope)
                    .find_map(|words| kinds.iter().copied().find(|kind| words.text.starts_with(kind)));
                if let Some(kind) = said {
                    if heard.last() != Some(&kind) {
                        heard.push(kind);
                    }
                }
            }
            heard
        };
        let set = |name: &str, value: &str| crate::script::Command::Set(name.to_owned(), value.to_owned());
        // Before anything is done it has found the sine.
        let before = named(&stage.settle(3.0));
        // Two values are changed, as the lesson that designs a supply changes them: the
        // circuit is made anew, and its switch is still open.
        stage.app.script.push([set("R1", "470"), set("C1", "470u")]);
        let changed = named(&stage.settle(2.0));
        // And the switch is closed while the circuit runs.
        stage.app.script.push([set("SW1", "1")]);
        let closed = named(&stage.settle(3.0));
        println!("the scope said: before {before:?}, with two values changed {changed:?}, with the switch closed {closed:?}");
        assert_eq!(before.last(), Some(&"A sine wave"), "before anything is changed the scope says: {before:?}");
        assert_eq!(changed, ["A sine wave"], "after two values were changed the scope said, of the same sine: {changed:?}");
        let strange: Vec<&str> = closed.iter().copied().filter(|kind| !["A sine wave", "A repeating signal"].contains(kind)).collect();
        assert!(strange.is_empty(), "after the switch was closed the scope said {strange:?}; all it said: {closed:?}");
        // And it says so once: the name does not go to and fro. With its tops pressed down
        // by the capacitor as it fills again in every period, the generator sits on the
        // border between a sine and a repeating signal, and the scope called it the one
        // and the other by turns, three times a second, until a signal on a border was
        // made to keep the name it came with (`analyze_after`).
        assert!(closed.len() <= 3, "after the switch was closed the scope changed its mind {} times: {closed:?}", closed.len() - 1);
    }

    /// No signal is called now one thing and now another while its circuit only runs.
    /// The generator of a rectifier was, once its capacitor was switched in: a sine and
    /// a repeating signal by turns (LEARNED 158). Every circuit that comes with a probe
    /// on it is run and watched, and what its signal is called may change, as a circuit
    /// settles, but not to and fro between two names of a signal that repeats.
    #[test]
    fn no_signal_is_called_one_thing_and_another_by_turns() {
        let repeating = ["A sine wave", "A square wave", "A pulse train", "A triangle wave", "A sawtooth", "A repeating signal", "DC with ripple"];
        // Four hands watch a quarter of the circuits each: a circuit is watched for three
        // and a half seconds of its own time, and there are more than sixty.
        const HANDS: usize = 4;
        let seen: Vec<(usize, Vec<String>)> = std::thread::scope(|scope| {
            let hands: Vec<_> = (0..HANDS)
                .map(|hand| {
                    scope.spawn(move || {
                        let mut watched = 0;
                        let mut by_turns = Vec::new();
                        for example in crate::examples::EXAMPLES.iter().skip(hand).step_by(HANDS) {
                            let mut stage = Stage::new(
                                Args {
                                    example: Some(example.id.to_owned()),
                                    ..Args::default()
                                },
                                WINDOW,
                            );
                            stage.settle(1.0);
                            if stage.app.scope.channels.is_empty() {
                                continue;
                            }
                            watched += 1;
                            let mut heard: Vec<&str> = Vec::new();
                            for seen in stage.settle(2.5) {
                                let said = seen
                                    .words
                                    .iter()
                                    .filter(|words| words.place == Place::Scope)
                                    .find_map(|words| repeating.iter().copied().find(|kind| words.text.starts_with(kind)));
                                if let Some(kind) = said {
                                    if heard.last() != Some(&kind) {
                                        heard.push(kind);
                                    }
                                }
                            }
                            if heard.len() > 1 {
                                println!("{}: {heard:?}", example.id);
                            }
                            if heard.len() > 3 {
                                by_turns.push(format!("{}: {heard:?}", example.id));
                            }
                        }
                        (watched, by_turns)
                    })
                })
                .collect();
            hands.into_iter().map(|hand| hand.join().expect("a hand that watched")).collect()
        });
        let watched: usize = seen.iter().map(|(watched, _)| watched).sum();
        let by_turns: Vec<&String> = seen.iter().flat_map(|(_, by_turns)| by_turns).collect();
        assert!(watched >= 10, "only {watched} circuits come with a probe on them");
        assert!(by_turns.is_empty(), "called one thing and another by turns: {by_turns:#?}");
    }

    /// A circuit is built where the script clicks, whatever the window does meanwhile.
    /// A click is aimed at a place and lands some frames later: the pointer goes there,
    /// stands there for a frame, and only then does the button go down and come up.
    /// Once a window was made larger between the aim and the press: the view was fitted
    /// to its new size, the press came down one step of the grid beside where it was
    /// aimed, and the circuit had a ninth wire (LEARNED 159). Here the window changes
    /// size at each of those frames in turn, at every click on the sheet, and what is
    /// built is every time the four parts and the eight wires that were asked for.
    #[test]
    fn a_circuit_is_built_where_it_is_clicked_while_the_window_changes_size() {
        use crate::script::Command;
        // The script that builds an LED circuit in the real window, up to where it first
        // writes down what it has built. Its waits are for a window, and are left out.
        let commands: Vec<Command> = crate::script::parse(include_str!("../../../tests/e2e/build_led.script"))
            .expect("the script that builds an LED circuit")
            .into_iter()
            .take_while(|command| !matches!(command, Command::Dump(_)))
            .filter(|command| !matches!(command, Command::Wait(_)))
            .collect();
        let asked = [
            [-6, -2, -6, -4],
            [-6, -4, -2, -4],
            [2, -4, 6, -4],
            [6, -4, 6, -2],
            [6, 2, 6, 4],
            [6, 4, 0, 4],
            [-6, 2, -6, 4],
            [-6, 4, 0, 4],
        ];
        let other = Vec2::new(1366.0, 705.0);
        // How many frames after a click was begun the window changes: the two frames the
        // pointer is sent there, the frame the button goes down, the frame it comes up,
        // and the two after.
        for late in 0..6 {
            let mut stage = Stage::new(Args::default(), WINDOW);
            stage.draw();
            for command in &commands {
                let aimed = matches!(command, Command::Click(crate::script::Place::Grid(..), ..));
                stage.app.script.push([command.clone()]);
                let mut frames = 0;
                while stage.app.script.is_active() {
                    if aimed && frames == late {
                        stage.size = if stage.size == WINDOW { other } else { WINDOW };
                    }
                    stage.draw();
                    frames += 1;
                    assert!(frames < 4000, "the script does not come to the end of {command:?}");
                }
            }
            let wires: Vec<[i32; 4]> = stage.app.doc.wires.iter().map(|wire| [wire.a.x, wire.a.y, wire.b.x, wire.b.y]).collect();
            assert_eq!(stage.app.doc.parts.len(), 4, "the window changed size {late} frame(s) into every click");
            assert_eq!(wires, asked, "the window changed size {late} frame(s) into every click");
        }
    }

    /// What scrolls is told from what only changes: lines that all went up were scrolled,
    /// a reading that changed or a line that was added was not.
    #[test]
    fn a_scroll_is_told_from_a_change() {
        let line = |text: &str, top: f32| (text.to_owned(), top);
        let before = vec![line("The parts", 100.0), line("It is warm.", 120.0), line("About # °C", 140.0)];
        // Everything went up by a screen: scrolled.
        let scrolled = vec![line("It is warm.", 20.0), line("About # °C", 40.0), line("Rated to # °C", 60.0)];
        assert!(went_up(&before, &scrolled));
        // Nothing moved, a line was added under the others: not scrolled.
        let grown = vec![line("The parts", 100.0), line("It is warm.", 120.0), line("About # °C", 140.0), line("Rated to # °C", 160.0)];
        assert!(!went_up(&before, &grown));
        // Nothing left of what was there: a whole screen further down.
        let further = vec![line("Its legs", 100.0), line("Anode", 120.0)];
        assert!(went_up(&before, &further));
        // Nothing there before and nothing after: nothing to turn.
        assert!(!went_up(&[], &[]));
        assert!(!went_up(&before, &before));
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
                    upright: Vec::new(),
                    ends: Vec::new(),
                    covers: Vec::new(),
                    buried: Vec::new(),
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

    /// The motor's circuit was written over six lines of the source, and five of them
    /// had lost the mark that joins a line to the next: its words stood in the panel with
    /// five holes in them, and every test was green.
    #[test]
    fn a_hole_in_a_sentence_is_told_from_figures_set_in_columns() {
        // The holes are put in here, so that this file has none of its own.
        let hole = " ".repeat(10);
        assert!(gap(&format!("VG1 switches Q1 on and off, and Q1 switches M1, which takes{hole}far more than a pin of a board gives.")));
        assert!(!gap("VG1 switches Q1 on and off, and Q1 switches M1, which takes far more than a pin of a board gives."));
        // The same slip where the line break stayed in: the sentence goes on, further in.
        assert!(gap(&format!("VG1 switches Q1 on and off, and Q1 switches M1, which takes\n{hole}far more than a pin of a board gives.")));
        // The readings beside the screen of the scope, and the terms of a formula.
        assert!(!gap("CH1 A 1.50 V   B -500 mV  Δ -2.00 V"));
        assert!(!gap("Q = C V        E ="));
        // Two spaces after a full stop are a way of writing.
        assert!(!gap("1. No current flows into the inputs.  2. With feedback to the minus input, the output goes wherever it must."));
        // And so are two things on a line with a mark between them.
        assert!(!gap("A quarter of a wave over a ground: it looks like 36 Ω to the radio   ·   gain up to 5 dBi"));
        // A list whose lines begin further in is laid out so on purpose.
        assert!(!gap(&format!("What a first circuit needs, and what each of them is for:\n{hole}A battery, which pushes.\n{hole}A resistor, which holds back.")));
    }

    #[test]
    fn the_strings_of_a_source_are_read_as_the_compiler_reads_them() {
        let source = "let a = \"one \\\n        two\"; // \"not this\"\nlet b = r#\"nor \"this\"\"#; let c = '\"'; let d: &'static str = \"three\\n four \\\"five\\\"\";\n/* \"nor this\" */ let e = b\"six\";";
        let found = literals(source);
        let texts: Vec<&str> = found.iter().map(|(_, text)| text.as_str()).collect();
        assert_eq!(texts, ["one two", "three\n four \"five\"", "six"]);
        assert_eq!(found.iter().map(|(line, _)| *line).collect::<Vec<_>>(), [1, 3, 4]);
    }

    /// What the pages show is looked at for holes when it is drawn ([`gap`]). What is only
    /// said in a state that no test brings about (a part that burnt, a number nobody chose)
    /// is read here, in the source itself: every sentence of every file.
    #[test]
    fn no_sentence_in_the_source_has_a_hole_in_it() {
        // Listings, which are set in columns: a script, a sketch, what avrdude prints, the
        // registers of a chip that crashed.
        const LISTINGS: [&str; 4] = ["script.rs", "sketch.rs", "stk500.rs", "machine.rs"];
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("the folder of the crates");
        let mut files = Vec::new();
        let mut folders = vec![crates.to_path_buf()];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder).expect("a folder of the source").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if path.file_name().is_some_and(|name| name != "target") {
                        folders.push(path);
                    }
                } else if path.extension().is_some_and(|kind| kind == "rs") {
                    files.push(path);
                }
            }
        }
        assert!(files.len() > 80, "only {} files of source were found", files.len());
        let mut holes = Vec::new();
        let mut read = 0;
        for file in &files {
            let name = file.file_name().and_then(|name| name.to_str()).unwrap_or_default();
            if LISTINGS.contains(&name) {
                continue;
            }
            let source = std::fs::read_to_string(file).expect("a file of the source").replace("\r\n", "\n");
            for (line, literal) in literals(&source) {
                read += 1;
                if gap(&literal) {
                    holes.push(format!("{}:{line}: {}", file.display(), short(&literal)));
                }
            }
        }
        assert!(read > 15_000, "only {read} strings were read");
        assert!(holes.is_empty(), "{} sentences with a hole in them:\n{}", holes.len(), holes.join("\n"));
    }

    /// A motor on pulses is at 6 V in one frame, at nothing in the next and at 4 V in the
    /// third: taken as it is at the end of each frame, the figure in its panel was another
    /// sixty times a second, and none of them what a meter on the motor shows. Until 0.1.8
    /// that is how every part of a circuit that switches fast was read.
    #[test]
    fn what_switches_too_fast_to_follow_is_read_as_a_meter_reads_it() {
        use crate::reading::How;
        let mut stage = Stage::new(
            Args {
                example: Some("motor".to_owned()),
                ..Args::default()
            },
            TALL,
        );
        let part = |stage: &Stage, name: &str| stage.app.doc.parts.iter().find(|part| part.name == name).expect("a part of the circuit").id;
        let (motor, gate, switch) = (part(&stage, "M1"), part(&stage, "R2"), part(&stage, "Q1"));
        stage.app.editor.sel_parts = vec![motor];
        // It gets up to speed, and is known for what it is: until what is read off it,
        // its voltage and its current, is the same a quarter of a second later by the
        // clock of the circuit. Until 0.1.18 that was half a second by the clock on the
        // wall, and the voltage alone. On a computer that runs many tests at a time the
        // circuit gets through a fifth of its time, or less: half a second on the wall
        // was a tenth of a second of the motor's, over which its voltage hardly moves
        // while it is still gathering speed and its current still falls. The current
        // then fell by a tenth while it was measured, and that was held against the mean.
        let settles = |stage: &mut Stage, what: &str| {
            let mut before: Option<(f64, crate::reading::Read)> = None;
            for _ in 0..240 {
                stage.watch(0.25);
                // Nothing is known of it before the circuit has answered once, and on a
                // computer that runs many tests at a time that can be later than this.
                let Some(state) = stage.app.states.get(&motor) else {
                    continue;
                };
                let (now, read) = (stage.app.snap.time, state.live.read);
                let Some((then, was)) = before else {
                    before = Some((now, read));
                    continue;
                };
                // A circuit that was built anew begins its clock again.
                if now < then {
                    before = Some((now, read));
                    continue;
                }
                if now - then < 0.25 {
                    continue;
                }
                let same = |now: f32, then: f32, within: f32| (now - then).abs() < within * now.abs();
                if read.averaged && read.volts > 4.0 && same(read.volts, was.volts, 0.005) && same(read.amps, was.amps, 0.01) {
                    return;
                }
                before = Some((now, read));
            }
            panic!("{what}: the motor does not come to rest, {before:?}");
        };
        settles(&mut stage, "at first");
        // Two seconds at the pace of a screen: what is read off it in every frame, and
        // what it is at the end of that frame.
        //
        // A mean is taken over the pulses that fit into four tenths of a second by the
        // clock on the wall. On a computer so busy that the circuit gets through fewer
        // than five pulses in that time there is no mean to speak of, and nothing to
        // hold: the two seconds are then watched again, eight times at the most, before
        // the test says that the computer was too busy for it (`docs/LEARNED.md`, 186).
        let mut tries = 0;
        let (shown, instants, last, pulses) = loop {
            let mut shown = Vec::new();
            let mut instants = Vec::new();
            let mut last = None;
            let from = stage.app.snap.time;
            let until = Instant::now() + Duration::from_secs(2);
            while Instant::now() < until {
                let began = Instant::now();
                let seen = stage.draw();
                let live = stage.app.states[&motor].live;
                shown.push(live.read);
                instants.push(live.volts[0] - live.volts[1]);
                last = Some(seen);
                if let Some(rest) = Duration::from_millis(16).checked_sub(began.elapsed()) {
                    std::thread::sleep(rest);
                }
            }
            let pulses = 500.0 * (stage.app.snap.time - from) * 0.4 / 2.0;
            tries += 1;
            if pulses > 4.0 || tries == 8 {
                break (shown, instants, last, pulses);
            }
        };
        assert!(shown.len() > 8, "only {} frames in two seconds", shown.len());
        assert!(shown.iter().all(|read| read.averaged && read.volts_how == How::Mean && read.amps_how == How::Mean), "the motor is not read by its means");
        let span = |figure: &dyn Fn(&crate::reading::Read) -> f32| {
            shown.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), read| (low.min(figure(read)), high.max(figure(read))))
        };
        // On for six tenths of the time at 6 V, and running on in the rest: between 4 and
        // 5.5 V on average, and the same to a few hundredths for as long as it is watched.
        // A mean is taken over the pulses that fit into four tenths of a second by the
        // clock. On a computer that has nothing else to do those are two hundred, and the
        // mean is the same to a thousandth. The tests run many at a time: the circuit then
        // gets through fewer pulses in those moments, and a mean over so many pulses and a
        // part of one is off by as much as that part is of them all. So how far the figure
        // may move is held against how many pulses there were: three over their number,
        // and no less than a twentieth.
        assert!(pulses > 4.0, "the circuit got through {pulses} pulses in four tenths of a second, eight times running: too few to take a mean over");
        let leeway = |least: f32| least.max(3.0 / pulses as f32);
        let (low, high) = span(&|read| read.volts);
        assert!(low > 4.0 && high < 5.5 && high - low < leeway(0.05) * high, "across the motor: {low} to {high} V, over {pulses:.0} pulses");
        let (low, high) = span(&|read| read.amps);
        assert!(low > 0.08 && high < 0.3 && high - low < leeway(0.06) * high, "through the motor: {low} to {high} A, over {pulses:.0} pulses");
        let (low, high) = span(&|read| read.watts);
        assert!(low > 0.05 && high - low < leeway(0.06) * high, "its heat: {low} to {high} W, over {pulses:.0} pulses");
        // What it is at the end of a frame is never that: it has nearly all of the
        // battery while the transistor is on, what it generates while it runs on, and a
        // third of a volt the wrong way while the current of its winding goes round
        // through the diode.
        let mean = shown.last().expect("a frame").volts;
        assert!(instants.iter().any(|volts| (volts - mean).abs() > 0.5), "at the end of every frame the motor is at its mean of {mean} V");
        // The figure is written anew a few times a second, not sixty.
        let changes = shown.windows(2).filter(|pair| pair[0].volts != pair[1].volts).count();
        assert!(changes <= 12, "the figure changed {changes} times in two seconds");
        // And the panel says what kind of figure it is.
        let words: Vec<String> = last.expect("a frame").words.iter().filter(|words| words.place == Place::Panel).map(|words| words.text.clone()).collect();
        for word in ["Voltage, mean", "Current, mean"] {
            assert!(words.iter().any(|text| text == word), "the panel does not say \"{word}\": {words:?}");
        }
        // The resistor at the gate and the transistor are read the same way.
        let pull = stage.app.states[&gate].live.read;
        assert!(pull.averaged && (pull.volts.abs() - 2.9).abs() < 0.3, "the resistor at the gate: {} V", pull.volts);
        let transistor = stage.app.states[&switch].live.read;
        assert!(transistor.averaged && transistor.leg_amps[0] > 0.08, "the transistor: {} A into its drain", transistor.leg_amps[0]);

        // A voltmeter put across the motor shows that mean too. It showed a third of a
        // volt the wrong way, which is where the end of a frame finds the motor.
        let ends = stage.app.doc.part(motor).expect("the motor").pin_positions();
        let gcd = |mut a: i32, mut b: i32| {
            while b != 0 {
                (a, b) = (b, a % b);
            }
            a.abs()
        };
        // Its wires run straight to the motor from where no pin and no end of a wire
        // lies on their way.
        let meter = (30..60)
            .find_map(|x| {
                let mut doc = stage.app.doc.clone();
                let meter = doc.add_part(crate::doc::PartKind::Voltmeter, crate::doc::P::new(x, 23), 0, false);
                let probes = doc.part(meter)?.pin_positions();
                let clear = (0..2).all(|pin| gcd(probes[pin].x - ends[pin].x, probes[pin].y - ends[pin].y) == 1);
                clear.then(|| {
                    for pin in 0..2 {
                        doc.wires.push(crate::doc::Wire { a: probes[pin], b: ends[pin] });
                    }
                    stage.app.doc = doc;
                    meter
                })
            })
            .expect("a place for the voltmeter");
        stage.app.rebuild(false);
        settles(&mut stage, "with a voltmeter across it");
        stage.settle(1.0);
        let (shows, mean) = (stage.app.states[&meter].live.meter, stage.app.states[&motor].live.read.volts);
        assert!((shows - mean).abs() < 0.05 * mean && mean > 4.0, "the voltmeter shows {shows} V across a motor that has {mean} V on average");

        // A circuit that can be followed is shown as it is: the filter, slowed a thousand times.
        let mut stage = Stage::new(
            Args {
                example: Some("rc".to_owned()),
                ..Args::default()
            },
            TALL,
        );
        let resistor = part(&stage, "R1");
        stage.settle(1.5);
        let live = stage.app.states[&resistor].live;
        assert!(!live.read.averaged && live.read.volts_how == How::Now, "the filter is read by its means");
        assert!((live.read.volts - (live.volts[0] - live.volts[1])).abs() < 1e-4, "{} V is read off it, and it is at {} V", live.read.volts, live.volts[0] - live.volts[1]);
    }

    /// The names and the values of the parts, in every circuit that comes with Kislap: no
    /// wire runs through one. Where two names touch on a crowded drawing is for whoever
    /// draws the circuit to see to, and these are the circuits Kislap draws itself: the
    /// value of the generator in the motor's circuit, "square 500 Hz 5 Vpp", stood across
    /// the wire that comes down from the battery.
    #[test]
    fn no_wire_runs_through_a_name_in_any_circuit() {
        // Whether a line from one point to another passes through a box.
        fn crosses(from: Pos2, to: Pos2, within: Rect) -> bool {
            let (mut enters, mut leaves) = (0.0f32, 1.0f32);
            let step = to - from;
            for (start, by, low, high) in [(from.x, step.x, within.left(), within.right()), (from.y, step.y, within.top(), within.bottom())] {
                if by.abs() < 1e-6 {
                    if start < low || start > high {
                        return false;
                    }
                    continue;
                }
                let (first, second) = ((low - start) / by, (high - start) / by);
                enters = enters.max(first.min(second));
                leaves = leaves.min(first.max(second));
            }
            enters < leaves
        }
        // The circuits to open, and the circuits of the practice problems.
        let mut circuits: Vec<(String, Args)> = crate::examples::EXAMPLES
            .iter()
            .map(|example| {
                let args = Args {
                    example: Some(example.id.to_owned()),
                    ..Args::default()
                };
                (example.id.to_owned(), args)
            })
            .collect();
        circuits.extend(crate::practice::PROBLEMS.iter().map(|problem| {
            let args = Args {
                practice: Some(problem.id.to_owned()),
                ..Args::default()
            };
            (format!("the problem {}", problem.id), args)
        }));
        let mut faults = Vec::new();
        let mut read = 0;
        for (circuit, args) in circuits {
            let mut stage = Stage::new(args, WINDOW);
            stage.draw();
            let seen = stage.draw();
            let view = stage.app.editor.view;
            // What is written beside a part: its name, and what it is. (The number of a
            // probe sits on the end of its lead, which is no wire.)
            let named: Vec<String> = stage.app.doc.parts.iter().flat_map(|part| [part.name.clone(), part.kind.value_text()]).filter(|text| !text.is_empty()).collect();
            for words in seen.words.iter().filter(|words| words.place == Place::Canvas && words.in_sight() && named.iter().any(|name| words.text.starts_with(name.as_str()))) {
                read += 1;
                let ink = words.ink.shrink(1.0);
                for wire in &stage.app.doc.wires {
                    let from = view.to_screen(wire.a.x as f32, wire.a.y as f32);
                    let to = view.to_screen(wire.b.x as f32, wire.b.y as f32);
                    if ink.is_positive() && crosses(from, to, ink) {
                        faults.push(format!(
                            "{circuit}: the wire from ({}, {}) to ({}, {}) runs through \"{}\"",
                            wire.a.x, wire.a.y, wire.b.x, wire.b.y, words.text
                        ));
                    }
                }
            }
        }
        assert!(read > 500, "only {read} names were read");
        assert!(faults.is_empty(), "{} names with a wire through them:\n{}", faults.len(), faults.join("\n"));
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

    /// A part that goes on and off faster than can be followed: the TRIAC and the DIAC of
    /// the lamp dimmer, whose filament flickers with the mains, and a 555 made to run at a
    /// hundred hertz, as its circuit proposes. What the panel says of each is how it
    /// divides its time, and that stays as it is from one look to the next. Until 0.1.7
    /// it was made of what each look happened to find the part doing: "Conducting 68 % of
    /// the time", then 27, then 66, four times a second, and "Off" in between.
    #[test]
    fn what_is_said_of_a_part_too_quick_to_follow_stays_as_it_is() {
        let views = [
            ("dimmer", "Q1", "Conducting ", false),
            ("dimmer", "D1", "Breaking over: ", false),
            ("dimmer", "LA1", "Glowing with ", false),
            ("dimmer", "LA1", "Now its filament is ", false),
            ("timer", "U1", "Switching: its output is high ", true),
        ];
        let found = look_at_each(&views, |(id, name, begins, quicker)| {
            let mut stage = Stage::new(
                Args {
                    example: Some((*id).to_owned()),
                    ..Args::default()
                },
                TALL,
            );
            if *quicker {
                // "Make C1 100 nF and it is a tone of a hundred hertz."
                for part in &mut stage.app.doc.parts {
                    if let crate::doc::PartKind::Capacitor { farads, polarized: true, .. } = &mut part.kind {
                        *farads = 100e-9;
                    }
                }
                stage.app.rebuild(false);
            }
            let part = stage.app.doc.parts.iter().find(|part| part.name == *name).map(|part| part.id);
            stage.app.editor.sel_parts = part.into_iter().collect();
            // The circuit starts, the filament warms up, the first rounds are measured.
            stage.settle(SETTLES_IN);
            let mut said: Vec<String> = stage
                .watch(2.0)
                .iter()
                .map(|seen| {
                    let mut panel = seen.words.iter().filter(|words| words.place == Place::Panel);
                    panel.find(|words| words.text.starts_with(begins)).map_or_else(|| "(nothing that begins so)".to_owned(), |words| words.text.clone())
                })
                .collect();
            let looks = said.len();
            said.dedup();
            let mut found = Found::default();
            // It may settle on the figure next to it while it is looked at, once.
            if said.len() > 2 || said.iter().any(|text| !text.starts_with(begins)) {
                found.faults.push(format!("{id}, {name} selected: what begins with \"{begins}\" was {} things in {looks} looks: {said:?}", said.len()));
            }
            found
        });
        let faults = found.faults();
        assert!(faults.is_empty(), "{} faults of the look:\n{}", faults.len(), faults.join("\n"));
    }

    /// The cursors of the oscilloscope, over a sine of 1 kHz at 200 µs a division: half
    /// a screen apart is one period, and what is read off them says so. A hand takes the
    /// nearer one and moves it.
    #[test]
    fn the_cursors_of_the_oscilloscope_read_what_lies_between_them() {
        let mut stage = Stage::new(
            Args {
                example: Some("rc".to_owned()),
                ..Args::default()
            },
            WINDOW,
        );
        stage.app.scope.cursors = true;
        stage.app.scope.cursor_at = [0.2, 0.7];
        // The circuit is slowed a thousand times: its sweep takes two seconds to cross
        // the screen, and longer on a computer that has other things to do. What is
        // read is read when the sweep has passed both cursors.
        let said = |stage: &mut Stage| -> Vec<String> {
            let mut read = Vec::new();
            for _ in 0..20 {
                let frames = stage.watch(0.8);
                let last = frames.last().expect("a frame was drawn");
                read = last.words.iter().filter(|words| words.place == Place::Scope).map(|words| words.text.clone()).collect();
                let whole = |line: &String| line.starts_with("CH1 A ") && !line.contains(" - ") && !line.ends_with('-');
                if read.iter().any(whole) {
                    break;
                }
            }
            read
        };
        let read = said(&mut stage);
        assert!(read.iter().any(|line| line == "A 400 µs    B 1.40 ms"), "{read:?}");
        assert!(read.iter().any(|line| line == "Δt 1.00 ms  1/Δt 1.00 kHz"), "{read:?}");
        // Both cursors are on the trace of the first channel, a period apart: the same
        // voltage under each, to within what the sweep is drawn with.
        let under = read.iter().find(|line| line.starts_with("CH1 A ")).unwrap_or_else(|| panic!("nothing is read off channel 1: {read:?}"));
        assert!(!under.contains(" - ") && !under.ends_with('-'), "a cursor reads nothing: {under}");
        // A hand on the screen: the cursor nearer to it goes where the hand goes.
        let plot = stage.app.spot_rect("scope-plot").expect("the oscilloscope is on the screen");
        let at = |share: f32| Pos2::new(plot.left() + share * plot.width(), plot.center().y);
        let hold = |pressed: bool, pos: Pos2| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        for event in [egui::Event::PointerMoved(at(0.72)), hold(true, at(0.72)), egui::Event::PointerMoved(at(0.8)), egui::Event::PointerMoved(at(0.9)), hold(false, at(0.9))] {
            stage.events = vec![event];
            stage.draw();
        }
        let moved = stage.app.scope.cursor_at;
        assert!((moved[0] - 0.2).abs() < 1e-6 && (moved[1] - 0.9).abs() < 0.01, "the cursors are at {moved:?}");
        let read = said(&mut stage);
        assert!(read.iter().any(|line| line == "Δt 1.40 ms  1/Δt 714 Hz"), "{read:?}");
    }

    /// The frequency response of the filter that comes with Kislap, as its window shows
    /// it: swept on a thread of its own, and what is found is said under the plot.
    #[test]
    fn the_frequency_response_is_swept_and_said() {
        let mut stage = Stage::new(
            Args {
                example: Some("rc".to_owned()),
                ..Args::default()
            },
            WINDOW,
        );
        stage.watch(0.3);
        stage.app.open_response();
        let began = Instant::now();
        while stage.app.response.busy() && began.elapsed().as_secs_f64() < 20.0 {
            stage.watch(0.1);
        }
        assert!(!stage.app.response.busy() && stage.app.response.points.len() == 41, "{} of 41 frequencies after {:.1} s", stage.app.response.points.len(), began.elapsed().as_secs_f64());
        let frames = stage.watch(0.3);
        let read: Vec<&str> = frames.last().expect("a frame was drawn").words.iter().map(|words| words.text.as_str()).collect();
        // 1 / (2π × 1550 Ω × 100 nF): R1 and the 50 Ω of the generator itself.
        assert!(read.contains(&"CH2 lets the low frequencies through and is 3 dB down at 1.03 kHz."), "{read:?}");
        assert!(read.iter().any(|line| line.starts_with("VG1 sends a sine of 2 V at every frequency from 10 Hz to 100 kHz")), "{read:?}");
        // A circuit that is changed after it was swept is said to be another one.
        stage.app.scene_rev += 1;
        let frames = stage.watch(0.2);
        assert!(frames.last().expect("a frame").words.iter().any(|words| words.text.starts_with("The circuit has changed since this was measured")));
        // And one with no generator says what is missing, and sweeps nothing.
        let mut stage = Stage::new(
            Args {
                example: Some("led".to_owned()),
                ..Args::default()
            },
            WINDOW,
        );
        stage.app.open_response();
        let frames = stage.watch(0.3);
        assert!(!stage.app.response.busy());
        assert!(frames.last().expect("a frame").words.iter().any(|words| words.text.starts_with("There is no generator in this circuit.")));
    }

    /// A folder of a test's own, empty, for what Kislap leaves beside its settings.
    fn beside(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("kislap-beside-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder of the test's own");
        folder
    }

    /// A circuit with changes that are not saved is kept beside the settings, as the file
    /// it would be saved as, and the copy is taken away when the circuit is saved: a fault
    /// that closes Kislap at once then costs a quarter of a minute of work, not all of it.
    #[test]
    fn a_circuit_that_is_not_saved_is_kept_against_a_fault_and_no_longer_once_it_is_saved() {
        crate::outside::keep_hands_off();
        let folder = beside("kept");
        let copy = folder.join(format!("kept-{}.kislap", std::process::id()));
        let mut stage = Stage::new(Args { example: Some("led".to_owned()), keep_in: Some(folder.clone()), ..Args::default() }, WINDOW);
        stage.draw();
        assert!(!copy.exists(), "a circuit as it was opened has nothing to lose");

        // Something is changed. The copy is not written at every frame, but when its turn comes.
        stage.app.checkpoint();
        stage.app.apply_set("R1", "47");
        stage.draw();
        assert!(!copy.exists(), "its turn comes a few times a minute, not at once");
        stage.app.kept_at = f64::NEG_INFINITY;
        stage.draw();
        let kept = std::fs::read_to_string(&copy).expect("the copy is written when its turn comes");
        assert_eq!(kept, stage.app.doc.to_json(), "and it is the circuit as it stands");
        let read = crate::doc::Doc::from_json(&kept).expect("it is a file Kislap opens");
        assert_eq!(read.parts.len(), stage.app.doc.parts.len());

        // Saved: nothing is left beside the settings.
        stage.app.dirty = false;
        stage.app.kept_at = f64::NEG_INFINITY;
        stage.draw();
        assert!(!copy.exists(), "a circuit that is saved is not kept a second time");
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// Another kind of a part is another part. One that has burnt out goes with the old
    /// one: whoever puts the module that suits the load where the wrong one burnt has a
    /// whole part there, not a burnt one under another name. The same kind again does not
    /// mend it: for that there is "Replace with a new one".
    #[test]
    fn another_kind_of_a_burnt_part_is_a_whole_one() {
        crate::outside::keep_hands_off();
        let mut stage = Stage::new(Args { example: Some("fet-board".to_owned()), ..Args::default() }, WINDOW);
        stage.draw();
        let burnt = |stage: &Stage| stage.app.doc.parts.iter().find(|part| part.name == "Q1").expect("the module").burnt;
        stage.app.doc.parts.iter_mut().find(|part| part.name == "Q1").expect("the module").burnt = true;
        stage.app.apply_set("Q1", "IRF520 module");
        assert!(burnt(&stage), "the same kind again is the same part");
        stage.app.apply_set("Q1", "D4184 module");
        assert!(!burnt(&stage), "another kind is another part");
        stage.draw();
    }

    /// Where a circuit reckons with heat, a part that warms is another part to the solver
    /// while it runs. In the first circuit of all the resistor lets more through as it
    /// warms and the LED drops less, each by what its kind does at the temperature it
    /// shows; in a warmer room they move further; and with the switch off again they are
    /// what their sheets state.
    #[test]
    fn parts_that_warm_drift_while_the_circuit_runs() {
        use crate::doc::PartKind;
        crate::outside::keep_hands_off();
        let mut stage = Stage::new(Args { example: Some("led".to_owned()), ..Args::default() }, WINDOW);
        stage.draw();
        let (resistor, ohms, for_a_kelvin) = stage
            .app
            .doc
            .parts
            .iter()
            .find_map(|part| match part.kind {
                PartKind::Resistor { ohms, make, .. } => Some((part.id, ohms, make.ppm_per_kelvin() * 1e-6)),
                _ => None,
            })
            .expect("the resistor");
        let led = stage.app.doc.parts.iter().find(|part| matches!(part.kind, PartKind::Led { .. })).expect("the LED").id;
        // What is read of the two: how warm each is, the current through both, what is
        // across the resistor, and what the LED drops.
        let read = |stage: &Stage| {
            let (first, second) = (&stage.app.states[&resistor].live, &stage.app.states[&led].live);
            let across = |live: &crate::symbols::PartLive| f64::from((live.volts[0] - live.volts[1]).abs());
            (f64::from(first.temp), f64::from(second.temp), f64::from(first.amps[0].abs()), across(first), across(second))
        };
        stage.settle(3.0);
        let (_, _, stated, over, drop) = read(&stage);
        assert!((stated - 0.015).abs() < 0.001 && (over / stated / ohms - 1.0).abs() < 0.002, "{stated} A through {} ohms", over / stated);

        // Each holds its own law at the temperature it shows: R = R25 (1 + a (T - 25)), and
        // 2 mV less across the LED for every kelvin, with what the greater current adds.
        let holds = |stage: &Stage, room: f64| {
            let (warm, glows, amps, over, drops) = read(stage);
            assert!(warm > room + 20.0 && glows > room + 8.0, "the resistor is at {warm} °C and the LED at {glows} °C in a room at {room} °C");
            let by_hand = ohms * (1.0 + for_a_kelvin * (warm - 25.0));
            assert!((over / amps / by_hand - 1.0).abs() < 0.002, "the resistor is {} ohms at {warm} °C, and {by_hand} by hand", over / amps);
            let by_hand = drop - 0.002 * (glows - 25.0) + 1.5 * kislap_sim::VT * f64::ln(amps / stated) + 5.5 * (amps - stated);
            assert!((drops - by_hand).abs() < 0.004, "the LED drops {drops} V at {glows} °C, and {by_hand} by hand");
            amps
        };
        stage.app.doc.heat = true;
        stage.app.rebuild(true);
        stage.settle(4.0);
        let warmed = holds(&stage, 25.0);
        assert!(warmed > 1.012 * stated, "{warmed} A warm, {stated} A as the sheets state");
        // The room is made warm while it runs: nothing is built again for that.
        stage.app.doc.room = 60.0;
        stage.settle(4.0);
        let warmer = holds(&stage, 60.0);
        assert!(warmer > 1.012 * warmed, "{warmer} A in a room at 60 °C, {warmed} A at 25 °C");
        // And with the switch off again every part is what its sheet states.
        stage.app.doc.heat = false;
        stage.app.rebuild(true);
        stage.settle(1.0);
        let (_, _, again, ..) = read(&stage);
        assert!((again / stated - 1.0).abs() < 0.0005, "{again} A, and {stated} A before");
    }

    /// An op-amp fed the wrong way round says so, and then ends as a real one does. The
    /// amplifier of the examples with its two supplies turned is the circuit a student
    /// copied from a program in which the symbol had been turned over: it gave 28 mV where
    /// 4 V were due, and nothing was said of why.
    #[test]
    fn an_op_amp_fed_the_wrong_way_round_says_so_and_burns() {
        crate::outside::keep_hands_off();
        let mut stage = Stage::new(Args { example: Some("opamp".to_owned()), ..Args::default() }, WINDOW);
        stage.draw();
        for part in &mut stage.app.doc.parts {
            if let crate::doc::PartKind::Battery { volts, .. } = &mut part.kind {
                *volts = -*volts;
            }
        }
        stage.app.rebuild(false);
        let frames = stage.settle(2.0);
        let amplifier = stage.app.doc.parts.iter().find(|part| matches!(part.kind, crate::doc::PartKind::OpAmp { .. })).expect("the amplifier");
        assert!(amplifier.burnt, "it is fed the wrong way round, and is whole");
        let said: Vec<&str> = stage.app.toasts.iter().map(|toast| toast.text.as_str()).collect();
        assert!(said.iter().any(|text| text.contains("burnt out: Its supply was the wrong way round")), "{said:?}");
        // And before it ended, the overview said what was wrong, with no part selected.
        let warned = frames.iter().any(|frame| frame.words.iter().any(|words| words.text.contains("Its supply is the wrong way round")));
        assert!(warned, "nothing was said before it burnt");
    }

    /// What a part stands is counted on the clock of the circuit. An op-amp fed the wrong
    /// way round stays whole for as long as the circuit is paused, however long the window
    /// is watched, and ends once the circuit has lived its half second. Until 0.1.19 the
    /// frames of the window were counted: an amplifier ended half a second after its
    /// circuit was paused, in a circuit that had not run a tenth of a second.
    #[test]
    fn a_part_stands_nothing_while_its_circuit_stands_still() {
        crate::outside::keep_hands_off();
        let mut stage = Stage::new(Args { example: Some("opamp".to_owned()), ..Args::default() }, WINDOW);
        stage.draw();
        for part in &mut stage.app.doc.parts {
            if let crate::doc::PartKind::Battery { volts, .. } = &mut part.kind {
                *volts = -*volts;
            }
        }
        stage.app.rebuild(false);
        let whole = |stage: &Stage| !stage.app.doc.parts.iter().find(|part| matches!(part.kind, crate::doc::PartKind::OpAmp { .. })).expect("the amplifier").burnt;
        // A tenth of a second of its own time: it is seen to be fed wrongly, and stands it.
        let frames = stage.settle(0.1);
        assert!(frames.iter().any(|frame| frame.words.iter().any(|words| words.text.contains("Its supply is the wrong way round"))), "nothing was said of how it is fed");
        assert!(whole(&stage), "it ended in a tenth of a second");
        // Paused, and watched for three times as long as it takes to end.
        stage.app.set_running(false);
        stage.draw();
        let stood = stage.app.snap.time;
        stage.watch(1.5);
        assert!(stage.app.snap.time - stood < 0.02, "the circuit went on while it was paused: {} s", stage.app.snap.time - stood);
        assert!(whole(&stage), "it ended while its circuit stood still");
        // It runs again, and now it ends.
        stage.app.set_running(true);
        stage.settle(1.5);
        assert!(!whole(&stage), "it was fed the wrong way round for a second and a half of its own time, and is whole");
    }

    /// A regulator, a 555 and a comparator fed the wrong way round say so, each in its own
    /// words, and then end as real ones do. Until this was held only the op-amp said it:
    /// a regulator with its battery turned said "Nothing at its input" and stayed whole,
    /// and a comparator said it had no supply.
    #[test]
    fn a_regulator_a_timer_and_a_comparator_fed_the_wrong_way_round_say_so_and_burn() {
        crate::outside::keep_hands_off();
        for (example, number, warns, ends) in [
            ("regulator", "7805", "Its input is the wrong way round", "Its input was connected the wrong way round"),
            ("timer", "NE555", "Its supply is the wrong way round", "Its supply was connected the wrong way round"),
            ("threshold", "LM393", "Its supply is the wrong way round", "Its supply was connected the wrong way round"),
        ] {
            let mut stage = Stage::new(Args { example: Some(example.to_owned()), ..Args::default() }, WINDOW);
            stage.draw();
            let mut turned = 0;
            for part in &mut stage.app.doc.parts {
                if let crate::doc::PartKind::Battery { volts, .. } = &mut part.kind {
                    *volts = -*volts;
                    turned += 1;
                }
            }
            assert!(turned > 0, "{example}: there is no battery to turn");
            stage.app.rebuild(false);
            let frames = stage.settle(2.0);
            let chip = stage
                .app
                .doc
                .parts
                .iter()
                .find(|part| matches!(&part.kind, crate::doc::PartKind::Unit { number: its, .. } if its == number))
                .unwrap_or_else(|| panic!("{example}: no {number}"));
            let legs = stage.app.states.get(&chip.id).map(|state| state.live.volts[..8].to_vec());
            assert!(chip.burnt, "{example}: the {number} is fed the wrong way round, and is whole: its legs are at {legs:?}");
            let said: Vec<&str> = stage.app.toasts.iter().map(|toast| toast.text.as_str()).collect();
            assert!(said.iter().any(|text| text.contains(ends)), "{example}: {said:?}");
            let warned = frames.iter().any(|frame| frame.words.iter().any(|words| words.text.contains(warns)));
            let mut heard: Vec<&str> = frames.iter().flat_map(|frame| frame.words.iter().map(|words| words.text.as_str())).filter(|text| text.contains("wrong") || text.contains("input") || text.contains("supply")).collect();
            heard.sort_unstable();
            heard.dedup();
            assert!(warned, "{example}: nothing was said before it burnt: {heard:?}");
        }
    }

    /// And a chip fed more than it is made for ends too, and it is said what it stood.
    /// Neither happened for as long as the seconds a chip stood too much were counted in
    /// the seconds it was too hot: those were taken off again in the same frame.
    #[test]
    fn a_timer_fed_three_times_its_supply_burns() {
        crate::outside::keep_hands_off();
        let mut stage = Stage::new(Args { example: Some("timer".to_owned()), ..Args::default() }, WINDOW);
        stage.draw();
        for part in &mut stage.app.doc.parts {
            if let crate::doc::PartKind::Battery { volts, .. } = &mut part.kind {
                *volts *= 3.0;
            }
        }
        stage.app.rebuild(false);
        stage.settle(2.0);
        let chip = stage.app.doc.parts.iter().find(|part| matches!(&part.kind, crate::doc::PartKind::Unit { number, .. } if number == "NE555")).expect("the 555");
        let said: Vec<&str> = stage.app.toasts.iter().map(|toast| toast.text.as_str()).collect();
        assert!(chip.burnt, "the 555 stands three times its supply: {said:?}");
        assert!(said.iter().any(|text| text.contains("on a chip made for")), "{said:?}");
    }

    /// The circuit that was kept by a Kislap which is gone is opened again at the next
    /// start, as a circuit that is not saved, and it is said. Not where something else
    /// was asked for, and not the copy of a Kislap that still runs beside this one.
    #[test]
    fn a_circuit_that_was_kept_is_brought_back_at_the_next_start_and_it_is_said() {
        crate::outside::keep_hands_off();
        let folder = beside("back");
        let lost = (crate::examples::find("rc").expect("there is such a circuit").build)();
        // A number no program has: the Kislap that kept this is gone.
        let copy = folder.join("kept-4294967280.kislap");
        std::fs::write(&copy, lost.to_json()).unwrap();

        // Asked for another circuit: that one is opened, and the copy waits.
        let stage = Stage::new(Args { example: Some("led".to_owned()), keep_in: Some(folder.clone()), ..Args::default() }, WINDOW);
        assert_ne!(stage.app.doc.title, lost.title);
        assert!(copy.exists() && !stage.app.brought_back);
        drop(stage);

        // Asked for nothing: the circuit is back, not saved, on the bench, and it is said.
        let mut stage = Stage::new(Args { keep_in: Some(folder.clone()), ..Args::default() }, WINDOW);
        assert_eq!(stage.app.doc.title, lost.title);
        assert_eq!(stage.app.doc.parts.len(), lost.parts.len());
        assert!(stage.app.dirty && stage.app.path.is_none() && !stage.app.home_open);
        assert!(!copy.exists(), "the copy that was left behind is taken");
        stage.draw();
        stage.draw();
        assert!(stage.app.toasts.iter().any(|toast| toast.text.starts_with("Kislap closed without warning last time")), "it is said that the circuit was brought back");
        let own = folder.join(format!("kept-{}.kislap", std::process::id()));
        assert!(own.exists(), "and it is kept again at once, by the Kislap that has it now");

        // The copy of a Kislap that runs is its own: a second one beside it leaves it.
        let second = Stage::new(Args { keep_in: Some(folder.clone()), ..Args::default() }, WINDOW);
        assert!(!second.app.brought_back && own.exists());
        assert_ne!(second.app.doc.title, lost.title);

        // What is no circuit is not opened, and not offered a second time.
        let broken = folder.join("kept-4294967281.kislap");
        std::fs::write(&broken, "this is no circuit").unwrap();
        let third = Stage::new(Args { keep_in: Some(folder.clone()), ..Args::default() }, WINDOW);
        assert!(!third.app.brought_back && !broken.exists());
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// Where a start with the graphics card died, Kislap leaves the card alone from then
    /// on, and the File menu has the way back to it: it is there only then, and takes the
    /// note away, so that the next start tries the card.
    #[test]
    fn a_card_that_was_set_aside_can_be_asked_for_again_in_the_file_menu() {
        crate::outside::keep_hands_off();
        let folder = beside("card");
        let words = |seen: &Seen| seen.words.iter().map(|words| words.text.clone()).collect::<Vec<_>>();
        let file_menu = |stage: &mut Stage| {
            stage.draw();
            let at = stage.app.spot_rect("file").expect("the bar has a File menu").center();
            stage.press(at);
            let seen = stage.watch(0.2);
            words(seen.last().expect("a frame"))
        };
        // The card is in use: the menu says nothing of it.
        let mut stage = Stage::new(Args { example: Some("led".to_owned()), keep_in: Some(folder.clone()), ..Args::default() }, WINDOW);
        assert!(!stage.app.card_aside);
        assert!(!file_menu(&mut stage).iter().any(|text| text == "Try the graphics card again"));
        drop(stage);

        // A start died, and the card was set aside.
        crate::kept::set_card_aside(&folder, crate::kept::now());
        let mut stage = Stage::new(Args { example: Some("led".to_owned()), keep_in: Some(folder.clone()), ..Args::default() }, WINDOW);
        assert!(stage.app.card_aside);
        assert!(file_menu(&mut stage).iter().any(|text| text == "Try the graphics card again"), "the File menu has the way back");
        stage.app.try_card_again();
        assert!(!stage.app.card_aside && !crate::kept::card_is_aside(&folder));
        assert!(stage.app.toasts.iter().any(|toast| toast.text.contains("the next time it is started")));
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// The window of the frequency response is put away by Escape, as every other window
    /// is, and that press is the window's alone: what is selected on the bench under it
    /// stays selected, and goes with the next press. And when another circuit is opened,
    /// the plot of the one before does not stay lying over it.
    #[test]
    fn the_frequency_response_is_put_away_by_escape_and_by_another_circuit() {
        crate::outside::keep_hands_off();
        let escape = || egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let mut stage = Stage::new(Args { example: Some("rc".to_owned()), ..Args::default() }, WINDOW);
        stage.watch(0.2);
        let part = stage.app.doc.parts[0].id;
        stage.app.editor.sel_parts = vec![part];
        stage.app.open_response();
        let frames = stage.watch(0.2);
        let words = |seen: &Seen| seen.words.iter().map(|words| words.text.clone()).collect::<Vec<_>>();
        assert!(words(frames.last().expect("a frame")).iter().any(|text| text == "Esc"), "the window says which key puts it away");

        stage.events = vec![escape()];
        stage.draw();
        assert!(!stage.app.response.open && !stage.app.response.busy(), "Escape puts the window away, and calls the sweep off");
        assert_eq!(stage.app.editor.sel_parts, vec![part], "and leaves the bench as it was");
        stage.events = vec![escape()];
        stage.draw();
        assert!(stage.app.editor.sel_parts.is_empty(), "the next press is the bench's");

        stage.app.open_response();
        stage.watch(0.1);
        assert!(stage.app.response.open);
        let other = crate::examples::EXAMPLES.iter().position(|example| example.id == "led").expect("there is such a circuit");
        stage.app.load_example(other);
        let frames = stage.watch(0.2);
        assert!(!stage.app.response.open && !stage.app.response.busy(), "another circuit is opened: the plot of the one before is put away");
        assert!(!words(frames.last().expect("a frame")).iter().any(|text| text == "Frequency response"));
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
        for id in ["heat", "blink", "blinker", "esp-blink", "regulator", "dimmer", "motor"] {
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

    /// Every circuit that comes with Kislap, as a file in which one thing has been made
    /// into nonsense, a few times each: a number that is nought, or less, or beyond all
    /// measure, a name that names nothing, a switch the other way. Such a file is what a
    /// circuit from somebody else may be. The reader refuses it, or it is opened, drawn
    /// with the panels of its first parts, and let run for a moment: either way nothing
    /// breaks, neither the application nor the thread the circuit runs on. The same files
    /// every time: which thing is changed, and into what, is counted out, not drawn by lot.
    #[test]
    fn a_circuit_file_with_nonsense_in_it_is_refused_or_opened_and_breaks_nothing() {
        use crate::doc::Doc;
        use serde_json::Value;
        crate::outside::keep_hands_off();
        /// Every number, name and switch of a file, with the way to it.
        fn places(value: &Value, path: &mut Vec<String>, found: &mut Vec<(Vec<String>, Value)>) {
            match value {
                Value::Object(map) => {
                    for (key, inner) in map {
                        path.push(key.clone());
                        places(inner, path, found);
                        path.pop();
                    }
                }
                Value::Array(list) => {
                    for (index, inner) in list.iter().enumerate() {
                        path.push(index.to_string());
                        places(inner, path, found);
                        path.pop();
                    }
                }
                Value::Number(_) | Value::String(_) | Value::Bool(_) => found.push((path.clone(), value.clone())),
                Value::Null => {}
            }
        }
        fn set(value: &mut Value, path: &[String], new: Value) {
            let mut at = value;
            for step in path {
                at = match at {
                    Value::Object(map) => map.get_mut(step).expect("the way was found in this file"),
                    Value::Array(list) => &mut list[step.parse::<usize>().expect("a place in a list")],
                    _ => return,
                };
            }
            *at = new;
        }
        // How many files are made of each circuit: four when the tests are run, which is
        // 188 files; as many as `KISLAP_NONSENSE` says when the regular check looks at more.
        let of_each: usize = std::env::var("KISLAP_NONSENSE").ok().and_then(|said| said.parse().ok()).unwrap_or(4);
        let mut seed = 0x2545_F491_4F6C_DD1D_u64;
        let mut count_out = |among: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as usize % among.max(1)
        };
        let mut stage = Stage::new(Args::default(), Vec2::new(1280.0, 800.0));
        let (mut opened, mut refused) = (0, 0);
        for example in &crate::examples::EXAMPLES {
            let whole: Value = serde_json::from_str(&(example.build)().to_json()).expect("what Kislap writes is JSON");
            let mut found = Vec::new();
            places(&whole, &mut Vec::new(), &mut found);
            for _ in 0..of_each {
                let (path, was) = &found[count_out(found.len())];
                let new = match was {
                    Value::Number(number) if number.is_i64() || number.is_u64() => {
                        let choices = [0_i64, -1, 1, 7, 255, 4000, 65_535, i64::from(i32::MAX), i64::from(i32::MIN), 3_000_000_000];
                        serde_json::json!(choices[count_out(choices.len())])
                    }
                    Value::Number(_) => {
                        let choices = [0.0, -1.0, 1e-30, 1e-9, 1e9, 1e30, -1e30, 1e300, -0.0];
                        serde_json::json!(choices[count_out(choices.len())])
                    }
                    Value::String(_) => {
                        let choices = ["", "?", "nothing of the kind", "L298N module", "blink"];
                        serde_json::json!(choices[count_out(choices.len())])
                    }
                    Value::Bool(flag) => serde_json::json!(!flag),
                    _ => continue,
                };
                let mut changed = whole.clone();
                set(&mut changed, path, new.clone());
                let file = format!("{}, with {} made {new} (it was {was})", example.id, path.join("."));
                let Ok(doc) = Doc::from_json(&changed.to_string()) else {
                    refused += 1;
                    continue;
                };
                opened += 1;
                stage.app.load_doc(doc);
                stage.draw();
                stage.draw();
                let first: Vec<_> = stage.app.doc.parts.iter().map(|part| part.id).take(3).collect();
                for id in first {
                    stage.app.editor.sel_parts = vec![id];
                    stage.draw();
                }
                let until = Instant::now() + Duration::from_millis(12);
                while Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(4));
                    stage.draw();
                }
                assert!(stage.app.sim_fell.is_none() && stage.app.sim.alive(), "the thread the circuit runs on broke down on {file}");
            }
        }
        // Most of what is changed is a number, and a number is taken as it is: the files
        // that are opened are the many, and the test is of them.
        assert!(opened > 2 * refused && opened > 100, "{opened} files were opened and {refused} refused");
        eprintln!("{opened} files with nonsense in them were opened and run, {refused} were refused by the reader: nothing broke");
    }

    /// Something in a circuit breaks the thread that runs it: a fault of Kislap's, which
    /// used to leave the circuit standing still for good, with nothing said. Another
    /// thread takes its place and has the circuit again, and it is said. A circuit that
    /// breaks that one too, at once, is not given a third time: it is left stopped, that
    /// is said as well, and starting it by hand gives it the circuit once more.
    #[test]
    fn a_circuit_that_breaks_the_thread_it_runs_on_is_started_again_and_it_is_said() {
        crate::outside::keep_hands_off();
        let mut stage = Stage::new(Args { example: Some("led".to_owned()), ..Args::default() }, WINDOW);
        /// Draws until something has come true, for five seconds at the most.
        fn until(stage: &mut Stage, come_true: impl Fn(&Stage) -> bool) -> bool {
            let end = Instant::now() + Duration::from_secs(5);
            while Instant::now() < end {
                stage.draw();
                if come_true(stage) {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(4));
            }
            false
        }
        let said = |stage: &Stage, words: &str| stage.app.toasts.iter().any(|toast| toast.text.contains(words));
        assert!(until(&mut stage, |stage| stage.app.sim_live()), "the circuit runs to begin with");

        stage.app.sim.send(crate::live::Command::Break);
        assert!(until(&mut stage, |stage| stage.app.sim_fell.is_some()), "that the thread is gone is noticed");
        assert!(until(&mut stage, |stage| stage.app.sim_live()), "another thread has the circuit, and it runs");
        assert!(stage.app.running && !stage.app.sim_left_empty);
        assert!(said(&stage, "started again"), "it is said that it was started again");

        // And once more at once: it is left stopped, and frames go by without a third.
        stage.app.sim.send(crate::live::Command::Break);
        assert!(until(&mut stage, |stage| stage.app.sim_left_empty), "the second time it is left without the circuit");
        assert!(said(&stage, "broke down again"), "and that is said too");
        for _ in 0..20 {
            stage.draw();
        }
        assert!(stage.app.sim_left_empty && !stage.app.running && !stage.app.sim_live());
        assert!(stage.app.sim.alive(), "the thread that waits is there");

        // Started by hand, it has the circuit again.
        stage.app.set_running(true);
        assert!(until(&mut stage, |stage| stage.app.sim_live()), "started by hand, it runs again");
        assert!(stage.app.running && !stage.app.sim_left_empty);
    }

    /// A window that is put away is seen by nobody: it is worked ten times a second, not
    /// sixty. Not while a buzzer is heard, which is given to the speakers frame by frame,
    /// and not while a lesson plays, which counts on its frames.
    #[test]
    fn a_window_that_is_put_away_is_worked_ten_times_a_second_unless_something_is_heard_or_counted() {
        crate::outside::keep_hands_off();
        let mut stage = Stage::new(Args { example: Some("tone".to_owned()), ..Args::default() }, WINDOW);
        stage.watch(0.3);
        assert!(stage.app.may_rest(), "nothing is heard without the sound, and nothing is counted");
        // Five frames of a window that is put away take four rests of a tenth of a
        // second, whatever the computer is busy with: a rest is never shorter than asked.
        stage.put_away = true;
        stage.draw();
        let began = Instant::now();
        for _ in 0..4 {
            stage.draw();
        }
        let took = began.elapsed();
        assert!(took >= Duration::from_millis(390), "four frames of a window that is put away took {took:?}");
        stage.put_away = false;

        // With the sound on, a buzzer that sounds is heard: no rest.
        let until = Instant::now() + Duration::from_secs(5);
        while Instant::now() < until && !stage.app.snap.tones.iter().any(|tone| tone.level > 0.0) {
            stage.draw();
            std::thread::sleep(Duration::from_millis(4));
        }
        assert!(stage.app.snap.tones.iter().any(|tone| tone.level > 0.0), "the buzzer of this circuit sounds");
        assert!(stage.app.may_rest(), "but nobody hears it while the sound is off");
        stage.app.audio.on = true;
        assert!(!stage.app.may_rest(), "with the sound on it is heard");
        stage.app.set_running(false);
        assert!(stage.app.may_rest(), "and a circuit that is held is silent");
        stage.app.audio.on = false;

        // A lesson that plays counts on its frames.
        let mut lesson = Stage::new(Args { tour: Some("first".to_owned()), ..Args::default() }, WINDOW);
        lesson.draw();
        assert!(!lesson.app.may_rest(), "a lesson is playing, or about to");
    }

    /// A measure for the bench, and not a test: what this build of Kislap does with a
    /// second of the processor, in the three kinds of work it has. The solver, on the
    /// three circuits that ask most of it; a chip, on programs that keep it busy; and a
    /// frame, laid out and cut into triangles, on the pages that are open longest. Each
    /// is the same work every time, so two builds can be compared by it: the circuits by
    /// the time of the processor that the thread itself took, which a busy computer does
    /// not change much, the frames by the clock. A laptop that is warm is slower than
    /// one that is cool, by a tenth or more, and no two runs are alike to better than a
    /// twentieth: run each build several times, turn about, and take the middle.
    #[test]
    #[ignore = "a measure for the bench: it holds nothing against anything"]
    fn what_this_build_does_with_a_second() {
        crate::outside::keep_hands_off();
        /// The time of the processor this thread has used: its own, and not the wall's.
        #[cfg(windows)]
        fn used() -> f64 {
            #[repr(C)]
            #[derive(Default)]
            struct Time {
                low: u32,
                high: u32,
            }
            extern "system" {
                fn GetCurrentThread() -> *mut std::ffi::c_void;
                fn GetThreadTimes(thread: *mut std::ffi::c_void, made: *mut Time, ended: *mut Time, kernel: *mut Time, user: *mut Time) -> i32;
            }
            let (mut made, mut ended, mut kernel, mut user) = (Time::default(), Time::default(), Time::default(), Time::default());
            // SAFETY: the four places are this function's own, and the handle is the
            // thread's own, which needs no closing.
            unsafe {
                GetThreadTimes(GetCurrentThread(), &mut made, &mut ended, &mut kernel, &mut user);
            }
            let seconds = |time: &Time| ((u64::from(time.high) << 32) | u64::from(time.low)) as f64 * 1e-7;
            seconds(&kernel) + seconds(&user)
        }
        #[cfg(not(windows))]
        fn used() -> f64 {
            static BEGAN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
            BEGAN.get_or_init(Instant::now).elapsed().as_secs_f64()
        }

        // The solver, and the chips: so many seconds of a circuit's own time, enough of
        // them for the processor to have worked a second or so, since its time is counted
        // in sixty-fourths of a second.
        for (id, seconds) in [("robot", 2.0), ("tone", 1.5), ("motor", 3.0), ("blink", 4.0), ("display", 5.0), ("counter", 4.0)] {
            let doc = (crate::examples::find(id).expect("there is such a circuit").build)();
            let mut bench = crate::live::Bench::new(&doc);
            bench.run(0.05);
            let before = used();
            bench.run(seconds);
            let took = used() - before;
            println!("measure circuit {id:10} {seconds} s of its own time in {took:.3} s of the processor: {:.2} times as fast as a watch", seconds / took);
        }

        // A frame: laid out, and cut into triangles, one after another as fast as they
        // come, by the clock on the wall (a frame is too short for the other clock). And
        // what a frame is made of: its shapes, its triangles, and what of its pictures
        // has to be sent to the graphics card again.
        let scenes: Vec<(&str, Args)> = vec![
            ("home", Args { home: true, ..Args::default() }),
            ("led", Args { example: Some("led".to_owned()), ..Args::default() }),
            ("robot", Args { example: Some("robot".to_owned()), ..Args::default() }),
            ("radio", Args { radio: Some(String::new()), ..Args::default() }),
        ];
        for (name, args) in scenes {
            let mut stage = Stage::new(args, Vec2::new(1366.0, 768.0));
            stage.watch(0.6);
            let frames = 300_u32;
            let (mut laid, mut cut) = (Duration::ZERO, Duration::ZERO);
            let (mut shapes, mut triangles, mut corners, mut sent) = (0_usize, 0_usize, 0_usize, 0_usize);
            for _ in 0..frames {
                let at = stage.began.elapsed().as_secs_f64();
                let mut raw = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, stage.size)),
                    time: Some(at),
                    predicted_dt: 1.0 / 60.0,
                    focused: true,
                    ..Default::default()
                };
                raw.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(1.0);
                eframe::App::raw_input_hook(&mut stage.app, &stage.ctx, &mut raw);
                let (app, frame) = (&mut stage.app, &mut stage.frame);
                let before = Instant::now();
                let out = stage.ctx.run(raw, |ctx| eframe::App::update(app, ctx, frame));
                let between = Instant::now();
                shapes += out.shapes.len();
                let meshes = stage.ctx.tessellate(out.shapes, out.pixels_per_point);
                cut += between.elapsed();
                laid += between - before;
                for mesh in &meshes {
                    if let egui::epaint::Primitive::Mesh(mesh) = &mesh.primitive {
                        triangles += mesh.indices.len() / 3;
                        corners += mesh.vertices.len();
                    }
                }
                sent += out.textures_delta.set.iter().map(|(_, delta)| delta.image.width() * delta.image.height() * 4).sum::<usize>();
            }
            let each = frames as usize;
            println!(
                "measure frame {name:6} laid out in {:.3} ms and cut up in {:.3} ms: {} shapes, {} triangles, {} corners, {} bytes of pictures sent again",
                1e3 * laid.as_secs_f64() / f64::from(frames),
                1e3 * cut.as_secs_f64() / f64::from(frames),
                shapes / each,
                triangles / each,
                corners / each,
                sent / each
            );
        }
    }

    /// Everything there is to press, pressed: on the bench, in the panel of every kind of
    /// part, on every page, in every window and menu. See [`press_everything`] for what is
    /// held against it. It keeps the whole run to itself (nothing outside the application
    /// is started or asked while it runs), so it is asked for by name, as
    /// `tools/check.ps1` does. With `KISLAP_LOOKS=WORDS` it is the places with those
    /// words in their names only.
    #[test]
    #[ignore = "presses everything there is to press: some minutes, and the run is its own"]
    fn nothing_breaks_when_anything_is_pressed() {
        crate::outside::keep_hands_off();
        // What a panic says is kept, to be said with the press that caused it.
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            *BROKE.lock().unwrap() = Some(info.to_string().replace('\n', " "));
            before(info);
        }));
        let only = std::env::var("KISLAP_LOOKS").ok().filter(|only| only != "all");
        let scenes: Vec<Scene> = Scene::all().into_iter().filter(|scene| only.as_deref().is_none_or(|only| scene.name().contains(only))).collect();
        let began = Instant::now();
        let found = look_at_each(&scenes, press_everything);
        eprintln!(
            "{} places, everything in them pressed, in {:.0} s; {} times something outside the application was asked for, and refused",
            scenes.len(),
            began.elapsed().as_secs_f64(),
            crate::outside::refused()
        );
        for note in found.notes() {
            eprintln!("worth a look: {note}");
        }
        // Among what was pressed is "Sign out", and who is signed in is one thing known to
        // the whole program: it is put back as a run of the tests finds it. Left as it
        // was, every lesson of the club was locked for whatever test ran after this one
        // in the same run, and each of them was reported as put away before it began.
        crate::edition::set_member(std::env::var_os("KISLAP_GUEST").is_none());
        let faults = found.faults();
        assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
    }

    /// The lessons once more, one after another in the same application, as somebody
    /// watches them who presses "the next lesson" each time, and as a run that takes
    /// pictures plays them (`kislap --audit`): what one lesson leaves behind (a panel that
    /// is scrolled, a part in hand, a window) may not spoil the next. With
    /// `KISLAP_LOOKS=FIRST,SECOND` it is those lessons, in that order.
    #[test]
    #[ignore = "plays every lesson in a row: some minutes"]
    fn no_lesson_is_spoilt_by_the_one_before_it() {
        let only = std::env::var("KISLAP_LOOKS").ok().filter(|only| only != "all");
        let lessons: Vec<usize> = match &only {
            Some(names) => names.split(',').filter_map(|name| crate::tour::lesson(name.trim())).collect(),
            None => (0..crate::tour::TOURS.len()).collect(),
        };
        let began = Instant::now();
        // One application for all of them, so it can have the graphics card to itself:
        // here the 3D view and the thermal view of a lesson are drawn and read, where the
        // lessons that are played side by side show a sentence in their place.
        let mut stage = Stage::new(Args::default(), WINDOW);
        let with_card = graphics().is_some();
        if with_card {
            stage.app.render_state = graphics();
        }
        eprintln!("the 3D views of the lessons are {}", if with_card { "drawn" } else { "not drawn: there is no graphics card here" });
        stage.watch(0.2);
        let mut faults = Vec::new();
        for index in &lessons {
            let found = look_at_lesson_on(&mut stage, *index);
            faults.extend(found.faults());
            // The lesson is over: it is put away, as the cross on its bar does.
            stage.app.stop_tour(false);
            stage.draw();
        }
        eprintln!("{} lessons played in a row in {:.0} s", lessons.len(), began.elapsed().as_secs_f64());
        assert!(faults.is_empty(), "{} faults of the look:\n{}", faults.len(), faults.join("\n"));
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
        // With `KISLAP_LOOKS_PAGE` it is the pages with that in their names only.
        let only = std::env::var("KISLAP_LOOKS_PAGE").ok();
        let mut views = Vec::new();
        for page in Page::all() {
            if only.as_deref().is_some_and(|only| !page.name().contains(only)) {
                continue;
            }
            // There are a great many of some pages (a stage of an application, a problem
            // that was answered): those are looked at in the window a run opens, in the
            // smallest, and on a screen set to 150 per cent.
            let many = matches!(page, Page::Stage(..) | Page::Hinted(_) | Page::Answered(..) | Page::Opening(_) | Page::Closing(_));
            let sizes: &[(Vec2, f32)] = if matches!(page, Page::Hinted(_) | Page::Answered(..)) {
                // And once in a window so tall that all of the panel shows at once.
                &[(WINDOW, 1.0), (SMALLEST, 1.0), (Vec2::new(1280.0, 720.0), 1.5), (TALL, 1.0)]
            } else if many {
                &[(WINDOW, 1.0), (SMALLEST, 1.0), (Vec2::new(1280.0, 720.0), 1.5)]
            } else {
                &[(WINDOW, 1.0), (SMALLEST, 1.0), (Vec2::new(1536.0, 864.0), 1.25), (Vec2::new(1280.0, 720.0), 1.5)]
            };
            for (size, scale) in sizes {
                views.push((page.clone(), *size, *scale));
            }
            if many {
                continue;
            }
            // And in a window as tall as the longest page, so that all of every page is
            // drawn and read, and not only what shows of it as it opens.
            for (wide, scale) in [(1280.0, 1.0), (1536.0, 1.25), (1280.0, 1.5)] {
                views.push((page.clone(), Vec2::new(wide, long().y), scale));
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
            for (size, scale) in [(WINDOW, 1.0), (SMALLEST, 1.0), (Vec2::new(1536.0, 864.0), 1.25), (Vec2::new(1280.0, 720.0), 1.5), (long(), 1.0)] {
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
