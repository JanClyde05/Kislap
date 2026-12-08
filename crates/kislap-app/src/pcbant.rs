//! An antenna drawn in the copper of a board: worked out by hand, drawn to scale, and
//! written out as a footprint that KiCad opens.
//!
//! Three kinds: a straight trace a quarter of a wave long, the same trace folded to and
//! fro to take less room, and the inverted F, which lies down along the edge of the ground
//! and is tapped a little way from its grounded end. The sums are the ones done on paper:
//! the wavelength from the frequency, a quarter of it, and a factor for the board, because
//! a wave runs slower along copper that lies on a board than in air. That factor is not a
//! law of nature: it is what such boards have measured, and a made antenna is always
//! trimmed on an analyser. So the lengths here are where to start, a little long.

use crate::app::App;
use crate::chips::press;
use crate::icons::{self, Icon};
use crate::theme;
use egui::{Align2, Color32, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui};
use std::fmt::Write as _;

/// The speed of light, in millimetres times megahertz.
const LIGHT: f64 = 299_792.458;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A straight trace, a quarter of a wave long, standing on the edge of the ground.
    Trace,
    /// The same length folded to and fro.
    Meander,
    /// The inverted F.
    InvertedF,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Trace, Kind::Meander, Kind::InvertedF];

    pub fn title(self) -> &'static str {
        match self {
            Kind::Trace => "Quarter-wave trace",
            Kind::Meander => "Meander",
            Kind::InvertedF => "Inverted F",
        }
    }

    pub fn says(self) -> &'static str {
        match self {
            Kind::Trace => "The simplest: a straight trace a quarter of a wave long, standing away from the edge of the ground. It needs the most room.",
            Kind::Meander => "The same trace folded to and fro. It takes a third of the height, and pays for it with a narrower band and a little less range.",
            Kind::InvertedF => "It lies along the edge of the ground. One end is joined to ground, and it is fed a little way along: moving that point sets the match. What most small radio boards have.",
        }
    }
}

/// What is asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ask {
    pub kind: Kind,
    /// The frequency, in megahertz.
    pub mhz: f64,
    /// How thick the board is, and how wide the trace, in millimetres.
    pub board_mm: f64,
    pub width_mm: f64,
}

impl Default for Ask {
    fn default() -> Self {
        Self {
            kind: Kind::InvertedF,
            mhz: 2440.0,
            board_mm: 1.6,
            width_mm: 0.8,
        }
    }
}

/// An antenna worked out. Places are in millimetres from the point it is fed at, across
/// to the right and up away from the edge of the ground.
#[derive(Clone, Debug, PartialEq)]
pub struct Design {
    pub ask: Ask,
    /// The wavelength in air, the factor for the board, and a quarter of a wave on it.
    pub wave_mm: f64,
    pub factor: f64,
    pub quarter_mm: f64,
    /// How long the copper is, end to end.
    pub copper_mm: f64,
    /// The middle of the trace, corner by corner, from the feed.
    pub path: Vec<(f64, f64)>,
    /// The leg that joins an inverted F to ground: its top and its foot.
    pub short: Option<[(f64, f64); 2]>,
    /// The room the antenna takes, in which no other copper may be: left, bottom, right, top.
    pub room: [f64; 4],
    /// Its measures by name, for the drawing and the notes.
    pub measures: Vec<(&'static str, f64)>,
    /// The sums, a line each.
    pub steps: Vec<String>,
}

/// The factor by which a quarter wave is shorter on a board than in air. Glass-epoxy
/// boards of these thicknesses have measured about this; a thicker board slows the wave
/// more.
pub fn factor(board_mm: f64) -> f64 {
    (0.86 - 0.05 * board_mm).clamp(0.72, 0.84)
}

pub fn design(ask: &Ask) -> Design {
    let mhz = ask.mhz.clamp(100.0, 6000.0);
    let width = ask.width_mm.clamp(0.3, 3.0);
    let wave = LIGHT / mhz;
    let factor = factor(ask.board_mm);
    let quarter = factor * wave / 4.0;
    let mut steps = vec![
        format!("wavelength = 299 792 / {mhz:.0} MHz = {wave:.1} mm"),
        format!("a quarter of it = {:.1} mm", wave / 4.0),
        format!("on a {:.1} mm board: x {factor:.2} = {quarter:.1} mm", ask.board_mm),
    ];
    let (path, short, copper, measures): (Vec<(f64, f64)>, _, f64, Vec<(&'static str, f64)>) = match ask.kind {
        Kind::Trace => {
            steps.push(format!("the trace: {quarter:.1} mm, straight"));
            (vec![(0.0, 0.0), (0.0, quarter)], None, quarter, vec![("length", quarter)])
        }
        Kind::Meander => {
            // Folded, the pieces that run side by side work against one another: it has to
            // be about a quarter longer than straight.
            let wanted = 1.25 * quarter;
            let lead = 3.0 * width;
            let run = (quarter / 3.0).max(8.0 * width);
            let pitch = 3.0 * width;
            let folds = ((wanted - lead) / (run + pitch)).round().max(2.0) as usize;
            let mut path = vec![(0.0, 0.0), (0.0, lead)];
            let mut at = (0.0, lead);
            for fold in 0..folds {
                at.0 = if fold % 2 == 0 { run } else { 0.0 };
                path.push(at);
                if fold + 1 < folds {
                    at.1 += pitch;
                    path.push(at);
                }
            }
            let copper = lead + folds as f64 * run + (folds - 1) as f64 * pitch;
            steps.push(format!("folded, a quarter more: about {wanted:.1} mm of copper"));
            steps.push(format!("{folds} runs of {run:.1} mm, {pitch:.1} mm apart: {copper:.1} mm"));
            (path, None, copper, vec![("run", run), ("pitch", pitch), ("copper", copper)])
        }
        Kind::InvertedF => {
            // It stands this high above the ground, and is fed this far from its grounded
            // end: both a small part of a wave, and both to start from.
            let high = (0.045 * wave).max(4.0 * width);
            let tap = (0.03 * wave).max(3.0 * width);
            let arm = (quarter - high).max(2.0 * tap);
            let path = vec![(0.0, 0.0), (0.0, high), (arm - tap, high)];
            let short = Some([(-tap, high), (-tap, 0.0)]);
            steps.push(format!("height above the ground: {high:.1} mm"));
            steps.push(format!("arm = {quarter:.1} - {high:.1} = {arm:.1} mm"));
            steps.push(format!("fed {tap:.1} mm from the grounded end: move it to set the match"));
            (path, short, arm + high, vec![("arm", arm), ("height", high), ("feed to short", tap)])
        }
    };
    let (mut left, mut bottom, mut right, mut top) = (f64::MAX, 0.0f64, f64::MIN, f64::MIN);
    for (x, y) in path.iter().chain(short.iter().flatten()) {
        left = left.min(*x);
        right = right.max(*x);
        bottom = bottom.min(*y);
        top = top.max(*y);
    }
    // Clear of other copper by three widths of the trace all round, but not below the edge
    // of the ground.
    let clear = 3.0 * width;
    let room = [left - clear, bottom, right + clear, top + clear];
    Design {
        ask: Ask { mhz, width_mm: width, ..*ask },
        wave_mm: wave,
        factor,
        quarter_mm: quarter,
        copper_mm: copper,
        path,
        short,
        room,
        measures,
        steps,
    }
}

impl Design {
    /// What the footprint is called.
    pub fn name(&self) -> String {
        let kind = match self.ask.kind {
            Kind::Trace => "Trace",
            Kind::Meander => "Meander",
            Kind::InvertedF => "InvertedF",
        };
        format!("Kislap_Antenna_{kind}_{:.0}MHz", self.ask.mhz)
    }

    /// The antenna as a footprint of KiCad: all its copper is one pad, number 1, which is
    /// where it is fed; an inverted F has a second pad at the foot of its leg, for the
    /// ground; and the room it needs is an area that keeps other copper out. In a footprint
    /// up is a smaller number, so the antenna is turned over.
    pub fn footprint(&self) -> String {
        let width = self.ask.width_mm;
        let mut out = String::new();
        let name = self.name();
        let _ = writeln!(out, "(footprint \"{name}\"");
        let _ = writeln!(out, "  (version 20240108)");
        let _ = writeln!(out, "  (generator \"kislap\")");
        let _ = writeln!(out, "  (layer \"F.Cu\")");
        let _ = writeln!(
            out,
            "  (descr \"{} for {:.0} MHz on a {:.1} mm board, trace {:.2} mm: {:.1} mm of copper. Worked out in Kislap; trim it on an analyser.\")",
            self.ask.kind.title(),
            self.ask.mhz,
            self.ask.board_mm,
            width,
            self.copper_mm
        );
        let _ = writeln!(out, "  (tags \"antenna pcb kislap\")");
        let _ = writeln!(out, "  (attr exclude_from_pos_files exclude_from_bom)");
        if self.short.is_some() {
            let _ = writeln!(out, "  (net_tie_pad_groups \"1, 2\")");
        }
        let top = -self.room[3];
        let _ = writeln!(
            out,
            "  (fp_text reference \"AE**\" (at {:.3} {:.3}) (layer \"F.SilkS\") (effects (font (size 1 1) (thickness 0.15))))",
            0.5 * (self.room[0] + self.room[2]),
            top - 1.2
        );
        let _ = writeln!(
            out,
            "  (fp_text value \"{name}\" (at {:.3} 1.6) (layer \"F.Fab\") (effects (font (size 1 1) (thickness 0.15))))",
            0.5 * (self.room[0] + self.room[2])
        );
        // The copper: one pad whose shape is the whole trace.
        let _ = writeln!(
            out,
            "  (pad \"1\" smd custom (at 0 0) (size {width:.3} {width:.3}) (layers \"F.Cu\")"
        );
        let _ = writeln!(out, "    (options (clearance outline) (anchor rect))");
        let _ = writeln!(out, "    (primitives");
        let mut pieces: Vec<[(f64, f64); 2]> = self.path.windows(2).map(|pair| [pair[0], pair[1]]).collect();
        if let Some([top_of_leg, foot]) = self.short {
            pieces.push([(0.0, top_of_leg.1), top_of_leg]);
            pieces.push([top_of_leg, foot]);
        }
        for [from, to] in pieces {
            let _ = writeln!(
                out,
                "      (gr_line (start {:.3} {:.3}) (end {:.3} {:.3}) (width {width:.3}))",
                from.0, -from.1, to.0, -to.1
            );
        }
        let _ = writeln!(out, "    )");
        let _ = writeln!(out, "  )");
        if let Some([_, foot]) = self.short {
            let _ = writeln!(
                out,
                "  (pad \"2\" smd rect (at {:.3} {:.3}) (size {width:.3} {width:.3}) (layers \"F.Cu\"))",
                foot.0, -foot.1
            );
        }
        // The room it needs, which a board must leave empty on every layer.
        let [left, bottom, right, high] = self.room;
        let _ = writeln!(out, "  (zone (net 0) (net_name \"\") (layers \"*.Cu\") (name \"antenna: no copper here\") (hatch edge 0.5)");
        let _ = writeln!(out, "    (connect_pads (clearance 0))");
        let _ = writeln!(out, "    (min_thickness 0.25)");
        let _ = writeln!(out, "    (keepout (tracks allowed) (vias not_allowed) (pads allowed) (copperpour not_allowed) (footprints allowed))");
        let _ = writeln!(out, "    (fill (thermal_gap 0.5) (thermal_bridge_width 0.5))");
        let _ = writeln!(
            out,
            "    (polygon (pts (xy {left:.3} {:.3}) (xy {right:.3} {:.3}) (xy {right:.3} {:.3}) (xy {left:.3} {:.3})))",
            -bottom, -bottom, -high, -high
        );
        let _ = writeln!(out, "  )");
        let _ = writeln!(out, ")");
        out
    }
}

/// One of a row of choices: the one that is taken is lighter.
fn option(ui: &mut Ui, words: &str, taken: bool) -> egui::Response {
    let text = RichText::new(words).font(theme::medium(12.0));
    let button = if taken {
        egui::Button::new(text.color(theme::CANVAS)).fill(theme::GOLD)
    } else {
        egui::Button::new(text)
    };
    ui.add(button.min_size(egui::vec2(0.0, 26.0)))
}

/// The shape of a kind of antenna, small: the ground it stands on, and its copper.
fn shape(painter: &egui::Painter, area: Rect, kind: Kind, ink: Color32) {
    let ground = area.bottom() - 0.2 * area.height();
    painter.rect_filled(
        Rect::from_min_max(Pos2::new(area.left(), ground), area.max),
        2.0,
        Color32::from_rgb(120, 84, 38),
    );
    let (wide, high) = (area.width(), ground - area.top());
    let at = |x: f32, y: f32| Pos2::new(area.left() + x * wide, ground - y * high);
    let copper = Stroke::new(2.2, ink);
    let points: Vec<Pos2> = match kind {
        Kind::Trace => vec![at(0.5, 0.0), at(0.5, 0.92)],
        Kind::Meander => vec![
            at(0.2, 0.0),
            at(0.2, 0.24),
            at(0.82, 0.24),
            at(0.82, 0.48),
            at(0.2, 0.48),
            at(0.2, 0.72),
            at(0.82, 0.72),
        ],
        Kind::InvertedF => vec![at(0.42, 0.0), at(0.42, 0.52), at(0.9, 0.52)],
    };
    painter.add(egui::Shape::line(points, copper));
    if kind == Kind::InvertedF {
        painter.add(egui::Shape::line(vec![at(0.42, 0.52), at(0.16, 0.52), at(0.16, 0.0)], copper));
    }
    // Where it is fed.
    let feed = match kind {
        Kind::Trace => at(0.5, 0.0),
        Kind::Meander => at(0.2, 0.0),
        Kind::InvertedF => at(0.42, 0.0),
    };
    painter.circle_filled(feed, 2.6, Color32::WHITE);
}

/// A kind of antenna to choose: its shape, its name, and what is to be said for it in
/// three words. The one that is chosen has a rim of gold.
fn kind_card(ui: &mut Ui, kind: Kind, taken: bool, wide: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(wide, 60.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let chosen = ui.ctx().animate_bool(response.id.with("chosen"), taken);
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 10.0, theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover.max(chosen)));
        painter.rect_stroke(
            rect,
            10.0,
            Stroke::new(1.5, theme::with_alpha(theme::GOLD, chosen)),
            StrokeKind::Inside,
        );
        let picture = Rect::from_min_size(rect.min + egui::vec2(10.0, 9.0), egui::vec2(46.0, 42.0));
        painter.rect_filled(picture, 6.0, Color32::from_rgb(16, 46, 38));
        shape(&painter, picture.shrink(5.0), kind, theme::mix(theme::TEXT, theme::GOLD, chosen));
        let left = picture.right() + 10.0;
        painter.text(
            Pos2::new(left, rect.top() + 12.0),
            Align2::LEFT_TOP,
            kind.title(),
            theme::medium(12.5),
            Color32::WHITE,
        );
        painter.text(
            Pos2::new(left, rect.top() + 31.0),
            Align2::LEFT_TOP,
            match kind {
                Kind::Trace => "simplest, and tallest",
                Kind::Meander => "folded: low",
                Kind::InvertedF => "lies down, can be set",
            },
            theme::body(11.0),
            theme::TEXT_DIM,
        );
    }
    response.on_hover_text(kind.says())
}

/// A frequency to choose, with what lives there.
fn band_chip(ui: &mut Ui, mhz: f64, lives: &str, taken: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(118.0, 38.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let chosen = ui.ctx().animate_bool(response.id.with("chosen"), taken);
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(
            rect,
            9.0,
            theme::mix(theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover), theme::GOLD, chosen),
        );
        painter.text(
            rect.min + egui::vec2(10.0, 5.0),
            Align2::LEFT_TOP,
            format!("{mhz:.0} MHz"),
            theme::medium(12.0),
            theme::mix(Color32::WHITE, theme::CANVAS, chosen),
        );
        painter.text(
            rect.min + egui::vec2(10.0, 21.0),
            Align2::LEFT_TOP,
            lives,
            theme::body(10.5),
            theme::mix(theme::TEXT_DIM, Color32::from_rgb(70, 46, 0), chosen),
        );
    }
    response
}

/// The point a given way along a line of corners, and which way the line runs there.
fn along(points: &[Pos2], way: f32) -> (Pos2, egui::Vec2) {
    let mut left = way.max(0.0);
    for pair in points.windows(2) {
        let piece = pair[1] - pair[0];
        let long = piece.length();
        if left <= long || long == 0.0 {
            let heading = if long > 0.0 { piece / long } else { egui::Vec2::X };
            return (pair[0] + heading * left.min(long), heading);
        }
        left -= long;
    }
    (points.last().copied().unwrap_or(Pos2::ZERO), egui::Vec2::X)
}

fn length_of(points: &[Pos2]) -> f32 {
    points.windows(2).map(|pair| (pair[1] - pair[0]).length()).sum()
}

/// A measure on the drawing: a thin line between two points with an arrowhead at each
/// end, and its size written at its middle.
fn measure(painter: &egui::Painter, from: Pos2, to: Pos2, words: &str, there: f32) {
    if there <= 0.0 || (to - from).length() < 6.0 {
        return;
    }
    let ink = theme::with_alpha(Color32::WHITE, 0.85 * there);
    let line = Stroke::new(1.0, ink);
    painter.line_segment([from, to], line);
    let heading = (to - from).normalized();
    let across = egui::vec2(-heading.y, heading.x);
    for (tip, back) in [(from, heading), (to, -heading)] {
        painter.line_segment([tip, tip + back * 6.0 + across * 3.0], line);
        painter.line_segment([tip, tip + back * 6.0 - across * 3.0], line);
        painter.line_segment([tip - across * 5.0, tip + across * 5.0], Stroke::new(1.0, theme::with_alpha(Color32::WHITE, 0.4 * there)));
    }
    let galley = painter.layout_no_wrap(words.to_owned(), theme::mono_medium(10.5), Color32::WHITE);
    let middle = from + (to - from) * 0.5;
    let plate = Rect::from_center_size(middle, galley.size() + egui::vec2(10.0, 4.0));
    painter.rect_filled(plate, 4.0, theme::with_alpha(Color32::from_rgb(10, 30, 25), 0.94 * there));
    painter.galley_with_override_text_color(
        plate.min + egui::vec2(5.0, 2.0),
        galley,
        theme::with_alpha(Color32::WHITE, there),
    );
}

/// The antenna drawn to scale on the corner of a board: the ground below, the trace above
/// it, where it is fed, and its measures with arrows. It is alive: the trace draws itself
/// when the antenna changes; then dots of current run to and fro along it, most where it
/// is fed and not at all at its open end; the end glows with the voltage, which is
/// greatest there; and the wave it sends widens away from it. A small graph says the same
/// in two curves. `since` is how long ago the antenna last changed.
fn drawing(ui: &mut Ui, made: &Design, size: egui::Vec2, since: f32, clock: f64) -> Rect {
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter().with_clip_rect(area);
    let board = Color32::from_rgb(16, 46, 38);
    painter.rect_filled(area, 12.0, board);
    let [left, _, right, high] = made.room;
    // The ground takes the lower part of the picture; the scale fits the room above it.
    let ground = area.bottom() - 0.2 * area.height();
    let scale = (f64::from(area.width() - 150.0) / (right - left)).min(f64::from(ground - area.top() - 62.0) / high);
    let middle = area.center().x - 40.0 - (0.5 * (left + right) * scale) as f32;
    let at = |x: f64, y: f64| Pos2::new(middle + (x * scale) as f32, ground - (y * scale) as f32);
    let drawn = theme::ease_out(since / 0.9);
    let settled = ((since - 0.9) / 0.35).clamp(0.0, 1.0);
    let beat = clock as f32 * 2.6;

    // The wave it sends: rings that widen away from it over the ground.
    let heart = at(0.5 * (left + right), 0.5 * high);
    for ring in 0..3 {
        let out = (clock as f32 * 0.32 + ring as f32 / 3.0).fract();
        painter.circle_stroke(
            heart,
            18.0 + 0.62 * area.width() * out,
            Stroke::new(1.4, theme::with_alpha(theme::GOLD, 0.16 * (1.0 - out) * settled)),
        );
    }
    // The ground hides what is below it.
    painter.rect_filled(
        Rect::from_min_max(Pos2::new(area.left(), ground), area.max),
        0.0,
        Color32::from_rgb(150, 104, 44),
    );
    painter.text(
        Pos2::new(area.left() + 12.0, area.bottom() - 10.0),
        Align2::LEFT_BOTTOM,
        "the ground of the board",
        theme::body(11.0),
        Color32::from_rgb(40, 26, 10),
    );

    // The room that must stay empty.
    painter.rect_stroke(
        Rect::from_two_pos(at(left, 0.0), at(right, high)),
        4.0,
        Stroke::new(1.0, theme::with_alpha(Color32::WHITE, 0.25)),
        StrokeKind::Inside,
    );
    painter.text(
        at(left, high) + egui::vec2(2.0, -3.0),
        Align2::LEFT_BOTTOM,
        "no other copper in here",
        theme::body(10.0),
        theme::with_alpha(Color32::WHITE, 0.45),
    );

    // The copper, drawing itself from where it is fed.
    let wide = ((made.ask.width_mm * scale) as f32).max(2.4);
    let copper = Stroke::new(wide, theme::GOLD);
    let points: Vec<Pos2> = made.path.iter().map(|(x, y)| at(*x, *y)).collect();
    let whole = length_of(&points);
    let mut shown: Vec<Pos2> = Vec::new();
    let mut left_to_draw = whole * drawn;
    for pair in points.windows(2) {
        if shown.is_empty() {
            shown.push(pair[0]);
        }
        let long = (pair[1] - pair[0]).length();
        if left_to_draw >= long {
            shown.push(pair[1]);
            left_to_draw -= long;
        } else {
            shown.push(pair[0] + (pair[1] - pair[0]) * (left_to_draw / long.max(1e-3)));
            break;
        }
    }
    let head = shown.last().copied().unwrap_or(points[0]);
    painter.add(egui::Shape::line(shown, copper));
    if drawn < 1.0 {
        theme::glow(&painter, head, 16.0, Color32::WHITE, 0.7);
    }
    if let Some([top, foot]) = made.short {
        let leg = theme::ease_out((since - 0.55) / 0.45);
        if leg > 0.0 {
            let corner = at(top.0, top.1);
            let from = at(0.0, top.1);
            let down = at(foot.0, foot.1);
            let run = (corner - from).length() + (down - corner).length();
            let done = run * leg;
            let first = (corner - from).length();
            let mut piece = vec![from];
            if done <= first {
                piece.push(from + (corner - from) * (done / first.max(1e-3)));
            } else {
                piece.push(corner);
                piece.push(corner + (down - corner) * ((done - first) / (down - corner).length().max(1e-3)));
            }
            painter.add(egui::Shape::line(piece, copper));
        }
        painter.text(
            at(foot.0, 0.0) + egui::vec2(0.0, 5.0),
            Align2::CENTER_TOP,
            "to ground",
            theme::body(10.5),
            theme::with_alpha(Color32::from_rgb(40, 26, 10), settled),
        );
    }
    // Where it is fed: the line from the radio comes up through a gap in the ground.
    let feed = at(0.0, 0.0);
    painter.rect_filled(Rect::from_center_size(feed + egui::vec2(0.0, 9.0), egui::vec2(wide + 8.0, 18.0)), 0.0, board);
    painter.line_segment([feed, feed + egui::vec2(0.0, 18.0)], copper);
    painter.circle_filled(feed, 0.5 * wide + 2.5, Color32::WHITE);
    painter.text(feed + egui::vec2(9.0, 12.0), Align2::LEFT_CENTER, "feed", theme::medium(11.0), Color32::WHITE);

    // The current: dots that run to and fro along the copper, far where the current is
    // great and not at all at the open end, where there is none.
    if settled > 0.0 && whole > 1.0 {
        let count = ((whole / 13.0) as usize).clamp(5, 26);
        let swing = beat.sin();
        for dot in 0..count {
            let rest = (dot as f32 + 0.5) / count as f32;
            // A quarter of a wave: all of it at the feed, none at the end.
            let much = (std::f32::consts::FRAC_PI_2 * rest).cos();
            let (place, _) = along(&points, (rest + 0.42 / count as f32 * 1.9 * much * swing) * whole);
            painter.circle_filled(place, 1.2 + 1.5 * much, theme::with_alpha(Color32::from_rgb(40, 22, 0), 0.8 * settled));
            painter.circle_filled(place, 0.6 + 1.0 * much, theme::with_alpha(Color32::WHITE, 0.9 * settled * much));
        }
        // The voltage: greatest at the open end, and greatest when the current stands still.
        let end = points[points.len() - 1];
        let volts = beat.cos().abs();
        theme::glow(&painter, end, 10.0 + 16.0 * volts, Color32::from_rgb(120, 190, 255), 0.75 * volts * settled);
        painter.circle_filled(end, 2.0 + 1.6 * volts, theme::with_alpha(Color32::from_rgb(190, 225, 255), settled));
        // Beside the end and above it; but below it where the end is at the top of the
        // room, as that of a straight trace is: above it there, the words would lie over
        // those that say what the room is.
        let (off, anchor) = if end.y - at(left, high).y < 18.0 {
            (egui::vec2(9.0, 3.0), Align2::LEFT_TOP)
        } else {
            (egui::vec2(9.0, -9.0), Align2::LEFT_BOTTOM)
        };
        painter.text(
            end + off,
            anchor,
            "open end",
            theme::body(10.0),
            theme::with_alpha(Color32::from_rgb(190, 225, 255), settled),
        );
    }

    // Its measures, each where it is.
    let mm = |value: f64| format!("{value:.1} mm");
    match made.ask.kind {
        Kind::Trace => {
            let x = at(0.0, 0.0).x + 26.0;
            measure(&painter, Pos2::new(x, at(0.0, 0.0).y), Pos2::new(x, at(0.0, made.quarter_mm).y), &mm(made.quarter_mm), settled);
        }
        Kind::Meander => {
            let (run, pitch) = (made.measures[0].1, made.measures[1].1);
            let top = high - 3.0 * made.ask.width_mm;
            let above = at(0.0, top).y - 13.0;
            measure(&painter, Pos2::new(at(0.0, 0.0).x, above), Pos2::new(at(run, 0.0).x, above), &mm(run), settled);
            let beside = at(run, 0.0).x + 24.0;
            measure(&painter, Pos2::new(beside, at(0.0, 0.0).y), Pos2::new(beside, at(0.0, top).y), &mm(top), settled);
            let _ = pitch;
        }
        Kind::InvertedF => {
            let (arm, up, tap) = (made.measures[0].1, made.measures[1].1, made.measures[2].1);
            let above = at(0.0, up).y - 15.0;
            measure(&painter, Pos2::new(at(-tap, 0.0).x, above), Pos2::new(at(arm - tap, 0.0).x, above), &mm(arm), settled);
            let beside = at(arm - tap, 0.0).x + 22.0;
            measure(&painter, Pos2::new(beside, at(0.0, 0.0).y), Pos2::new(beside, at(0.0, up).y), &mm(up), settled);
            let between = at(0.0, 0.42 * up).y;
            measure(&painter, Pos2::new(at(-tap, 0.0).x, between), Pos2::new(at(0.0, 0.0).x, between), &mm(tap), settled);
        }
    }

    // The same in two curves: along the copper from the feed to the open end, how great
    // the current is and how great the voltage.
    let graph = Rect::from_min_size(Pos2::new(area.right() - 150.0, area.top() + 10.0), egui::vec2(140.0, 86.0));
    painter.rect_filled(graph, 8.0, theme::with_alpha(Color32::from_rgb(8, 24, 20), 0.92));
    let plot = Rect::from_min_max(graph.min + egui::vec2(10.0, 22.0), graph.max - egui::vec2(10.0, 20.0));
    painter.line_segment([plot.left_bottom(), plot.right_bottom()], Stroke::new(1.0, theme::with_alpha(Color32::WHITE, 0.25)));
    let curve = |wave: fn(f32) -> f32, now: f32| -> Vec<Pos2> {
        (0..=24)
            .map(|step| {
                let way = step as f32 / 24.0;
                Pos2::new(
                    plot.left() + way * plot.width(),
                    plot.bottom() - wave(std::f32::consts::FRAC_PI_2 * way) * now * plot.height(),
                )
            })
            .collect()
    };
    let blue = Color32::from_rgb(120, 190, 255);
    // What each can be at most, faint; and what each is now.
    painter.add(egui::Shape::line(curve(f32::cos, 1.0), Stroke::new(1.0, theme::with_alpha(theme::GOLD, 0.3))));
    painter.add(egui::Shape::line(curve(f32::sin, 1.0), Stroke::new(1.0, theme::with_alpha(blue, 0.3))));
    painter.add(egui::Shape::line(curve(f32::cos, beat.sin().abs()), Stroke::new(1.8, theme::GOLD)));
    painter.add(egui::Shape::line(curve(f32::sin, beat.cos().abs()), Stroke::new(1.8, blue)));
    painter.text(graph.left_bottom() + egui::vec2(8.0, -5.0), Align2::LEFT_BOTTOM, "feed", theme::body(9.5), theme::TEXT_DIM);
    painter.text(graph.right_bottom() + egui::vec2(-8.0, -5.0), Align2::RIGHT_BOTTOM, "open end", theme::body(9.5), theme::TEXT_DIM);
    painter.text(graph.min + egui::vec2(8.0, 5.0), Align2::LEFT_TOP, "current", theme::medium(9.5), theme::GOLD);
    painter.text(graph.right_top() + egui::vec2(-8.0, 5.0), Align2::RIGHT_TOP, "voltage", theme::medium(9.5), blue);
    area
}

impl App {
    /// Does what a script or a lesson asks of the window of the board antenna: `open`,
    /// `close`, `kind trace|meander|f`, `mhz N`, `board N` (its thickness in millimetres).
    pub(crate) fn antenna_ask(&mut self, key: &str, value: &str) {
        match key {
            "open" => {
                if self.antenna.is_none() {
                    self.antenna = Some(Ask::default());
                }
            }
            "close" => self.antenna = None,
            _ => {
                let ask = self.antenna.get_or_insert_with(Ask::default);
                match (key, value.parse::<f64>()) {
                    ("kind", _) => {
                        ask.kind = match value {
                            "trace" => Kind::Trace,
                            "meander" => Kind::Meander,
                            _ => Kind::InvertedF,
                        };
                    }
                    ("mhz", Ok(mhz)) => ask.mhz = mhz.clamp(100.0, 6000.0),
                    ("board", Ok(thick)) => ask.board_mm = thick.clamp(0.4, 3.2),
                    _ => eprintln!("script: the board antenna knows no `{key} {value}`"),
                }
            }
        }
    }

    /// The window in which an antenna for a board is worked out, drawn, and saved as a
    /// footprint. It closes on its button, on Escape and on a click outside it.
    pub(crate) fn antenna_ui(&mut self, ctx: &egui::Context) {
        let Some(mut ask) = self.antenna else {
            self.antenna_seen = None;
            return;
        };
        // When the antenna is another than it was, its drawing begins again.
        let clock = self.clock;
        if self.antenna_seen.is_none_or(|(seen, _)| seen != ask) {
            self.antenna_seen = Some((ask, clock));
        }
        let since = self.antenna_seen.map_or(9.0, |(_, when)| (clock - when) as f32);
        // In a run that nobody watches, everything is there at once.
        let since = if self.quick_tours { 9.0 } else { since };
        let frame = Frame::new().fill(theme::PANEL).corner_radius(16.0).inner_margin(Margin::symmetric(26, 20));
        let modal = egui::Modal::new(egui::Id::new("antenna")).frame(frame);
        let mut close = false;
        let mut save = false;
        let mut watch = false;
        let made = design(&ask);
        let lesson = crate::tour::lesson("board-antenna");
        let mut spots: Vec<(&'static str, Rect)> = Vec::new();
        let response = modal.show(ctx, |ui| {
            ui.set_width(820.0);
            ui.horizontal(|ui| {
                let (sign, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), Sense::hover());
                icons::paint(ui.painter(), sign, Icon::Antenna, theme::GOLD);
                ui.label(RichText::new("An antenna in the copper of a board").font(theme::heading(20.0)).color(Color32::WHITE));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if lesson.is_some() && self.tour.is_none() {
                        let words = ui.painter().layout_no_wrap("Watch how it is done".to_owned(), theme::medium(12.0), Color32::WHITE);
                        let (rect, pressed) = ui.allocate_exact_size(egui::vec2(words.size().x + 44.0, 28.0), Sense::click());
                        let hover = ui.ctx().animate_bool(pressed.id, pressed.hovered());
                        ui.painter().rect_filled(rect, 14.0, theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover));
                        let disc = Pos2::new(rect.left() + 16.0, rect.center().y);
                        ui.painter().circle_filled(disc, 9.0, theme::mix(Color32::WHITE, theme::GOLD, hover));
                        icons::paint(ui.painter(), Rect::from_center_size(disc + egui::vec2(0.7, 0.0), egui::vec2(7.5, 7.5)), Icon::Play, theme::CANVAS);
                        ui.painter().galley(
                            Pos2::new(rect.left() + 31.0, (rect.center().y - 0.5 * words.size().y).round()),
                            words,
                            Color32::WHITE,
                        );
                        if pressed.on_hover_text("Kisla works one out by hand, and then here").clicked() {
                            watch = true;
                        }
                    }
                });
            });
            ui.add_space(2.0);
            ui.label(RichText::new(ask.kind.says()).font(theme::body(12.5)).color(theme::TEXT_DIM));
            ui.add_space(8.0);
            let kinds = ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let wide = ((ui.available_width() - 16.0) / 3.0).floor();
                for kind in Kind::ALL {
                    if kind_card(ui, kind, ask.kind == kind, wide).clicked() {
                        ask.kind = kind;
                    }
                }
            });
            spots.push(("ant-kinds", kinds.response.rect));
            ui.add_space(6.0);
            let bands = ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for (mhz, lives) in [
                    (433.0, "remotes, LoRa"),
                    (868.0, "LoRa in Europe"),
                    (915.0, "LoRa here"),
                    (2440.0, "Wi-Fi, Bluetooth"),
                ] {
                    if band_chip(ui, mhz, lives, (ask.mhz - mhz).abs() < 0.5).clicked() {
                        ask.mhz = mhz;
                    }
                }
                ui.add_space(8.0);
                ui.label(RichText::new("or").font(theme::body(12.0)).color(theme::TEXT_DIM));
                ui.add(egui::DragValue::new(&mut ask.mhz).range(100.0..=6000.0).speed(1.0).suffix(" MHz"));
                ui.add_space(14.0);
                ui.label(RichText::new("board").font(theme::body(12.0)).color(theme::TEXT_DIM));
                for thick in [0.8, 1.0, 1.6] {
                    if option(ui, &format!("{thick:.1}"), (ask.board_mm - thick).abs() < 0.01)
                        .on_hover_text("How thick the board is, in millimetres: a thicker board slows the wave more")
                        .clicked()
                    {
                        ask.board_mm = thick;
                    }
                }
                ui.label(RichText::new("mm").font(theme::body(12.0)).color(theme::TEXT_DIM));
            });
            spots.push(("ant-bands", bands.response.rect));
            ui.add_space(10.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                let picture = drawing(ui, &made, egui::vec2(500.0, 292.0), since, clock);
                spots.push(("ant-drawing", picture));
                let sums = ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 5.0;
                    ui.horizontal(|ui| {
                        let (sign, _) = ui.allocate_exact_size(egui::vec2(14.0, 16.0), Sense::hover());
                        icons::paint(ui.painter(), sign.shrink2(egui::vec2(0.0, 1.0)), Icon::Formula, theme::GOLD);
                        ui.label(RichText::new("By hand").font(theme::medium(13.0)).color(Color32::WHITE));
                    });
                    for (number, step) in made.steps.iter().enumerate() {
                        // Each line comes a moment after the one before it.
                        let there = ((since - 0.25 - 0.16 * number as f32) / 0.3).clamp(0.0, 1.0);
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            let (disc, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::hover());
                            ui.painter().circle_filled(disc.center(), 8.5, theme::with_alpha(theme::PANEL_HOVER, there));
                            ui.painter().text(
                                disc.center(),
                                Align2::CENTER_CENTER,
                                format!("{}", number + 1),
                                theme::mono_medium(10.0),
                                theme::with_alpha(theme::GOLD, there),
                            );
                            ui.vertical(|ui| {
                                ui.set_max_width(262.0);
                                ui.label(RichText::new(step).font(theme::body(12.0)).color(theme::with_alpha(theme::TEXT, there)));
                            });
                        });
                    }
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("trace").font(theme::body(12.0)).color(theme::TEXT_DIM));
                        ui.add(egui::DragValue::new(&mut ask.width_mm).range(0.3..=3.0).speed(0.02).fixed_decimals(2).suffix(" mm wide"));
                    });
                    ui.add_space(4.0);
                    ui.set_max_width(296.0);
                    ui.label(
                        RichText::new(
                            "The factor for the board is what such boards have measured, not a law. \
                             Make the antenna as drawn, which is a little long, measure it, and trim \
                             the end until it rings at your frequency.",
                        )
                        .font(theme::body(11.5))
                        .color(theme::TEXT_FAINT),
                    );
                });
                spots.push(("ant-sums", sums.response.rect));
            });
            ui.add_space(12.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let closing = press(ui, "Close", false);
                spots.push(("ant-close", closing.rect));
                if closing.clicked() {
                    close = true;
                }
                let saving = press(ui, "Save as a KiCad footprint", true)
                    .on_hover_text("A .kicad_mod file: put it in a footprint library of KiCad and place it on your board.");
                spots.push(("ant-save", saving.rect));
                if saving.clicked() {
                    save = true;
                }
                ui.add_space(8.0);
                ui.label(RichText::new(format!("{}.kicad_mod", made.name())).font(theme::mono(11.0)).color(theme::TEXT_FAINT));
            });
        });
        self.spot("antenna", response.response.rect);
        for (name, rect) in spots {
            self.spot(name, rect);
        }
        self.antenna = Some(ask);
        // It moves all the time: the dots, the glow, the rings.
        ctx.request_repaint();
        if save {
            let folder = self.settings.folder();
            let chosen = crate::outside::save_file(
                rfd::FileDialog::new()
                    .set_directory(folder)
                    .set_file_name(format!("{}.kicad_mod", made.name()))
                    .add_filter("KiCad footprint", &["kicad_mod"]),
            );
            if let Some(path) = chosen {
                self.save_footprint(&path);
            }
        }
        // A lesson that shows the window keeps it open: only its own steps close it.
        if (close || response.should_close()) && self.tour.as_ref().is_none_or(|player| player.ended.is_some()) {
            self.antenna = None;
        }
        if watch {
            if let Some(lesson) = lesson {
                self.antenna = None;
                self.request(crate::shell::Leaving::Tour(lesson));
            }
        }
    }

    /// Writes the footprint of the antenna that is being worked out.
    pub(crate) fn save_footprint(&mut self, path: &std::path::Path) -> bool {
        let Some(ask) = self.antenna else {
            return false;
        };
        match std::fs::write(path, design(&ask).footprint()) {
            Ok(()) => {
                self.sound(crate::sound::Sound::Saved);
                self.toast(&format!("The footprint is in {}", path.display()), theme::GREEN);
                true
            }
            Err(error) => {
                self.toast(&format!("Could not save the footprint: {error}"), theme::RED);
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn long(points: &[(f64, f64)]) -> f64 {
        points.windows(2).map(|pair| ((pair[1].0 - pair[0].0).powi(2) + (pair[1].1 - pair[0].1).powi(2)).sqrt()).sum()
    }

    #[test]
    fn a_quarter_wave_at_2440_megahertz_is_what_such_boards_have() {
        let made = design(&Ask { kind: Kind::Trace, ..Ask::default() });
        // 122.9 mm in air, 30.7 mm a quarter, and on a 1.6 mm board about 24 mm.
        assert!((made.wave_mm - 122.87).abs() < 0.05);
        assert!((23.0..25.0).contains(&made.quarter_mm), "{}", made.quarter_mm);
        assert!((long(&made.path) - made.copper_mm).abs() < 1e-9);
    }

    #[test]
    fn the_copper_drawn_is_as_long_as_the_sums_say() {
        for kind in Kind::ALL {
            for mhz in [433.0, 868.0, 915.0, 2440.0] {
                let made = design(&Ask { kind, mhz, ..Ask::default() });
                // The arm of an inverted F runs on past the feed to its grounded end.
                let past = made.short.map_or(0.0, |[top, _]| top.0.abs());
                assert!((long(&made.path) + past - made.copper_mm).abs() < 1e-6, "{kind:?} at {mhz}");
                // Folding makes it lower than it is long; lying down makes it lowest.
                let high = made.room[3];
                match kind {
                    Kind::Trace => assert!(high > made.quarter_mm),
                    Kind::Meander => assert!(high < 0.8 * made.quarter_mm && made.copper_mm > 1.1 * made.quarter_mm),
                    Kind::InvertedF => {
                        assert!(high < 0.45 * made.quarter_mm);
                        assert!(made.short.is_some());
                        assert!((made.copper_mm - made.quarter_mm).abs() < 0.2 * made.quarter_mm);
                    }
                }
            }
        }
    }

    #[test]
    fn the_footprint_has_its_copper_its_pads_and_its_empty_room() {
        let made = design(&Ask::default());
        let footprint = made.footprint();
        assert!(footprint.starts_with("(footprint \"Kislap_Antenna_InvertedF_2440MHz\""));
        assert_eq!(footprint.matches("(pad ").count(), 2);
        assert_eq!(footprint.matches("(gr_line ").count(), 4);
        assert!(footprint.contains("(net_tie_pad_groups \"1, 2\")") && footprint.contains("copperpour not_allowed"));
        // Every bracket that is opened is closed.
        assert_eq!(footprint.matches('(').count(), footprint.matches(')').count());
        let plain = design(&Ask { kind: Kind::Meander, mhz: 868.0, ..Ask::default() }).footprint();
        assert_eq!(plain.matches("(pad ").count(), 1);
        assert!(!plain.contains("net_tie"));
    }
}
