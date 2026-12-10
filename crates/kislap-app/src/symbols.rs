//! Schematic symbols, drawn as vectors so that they stay sharp at any zoom.

use crate::doc::{LedColor, Part, PartKind, WaveShape, P};
use crate::library::{self, DiodeFamily};
use crate::theme;
use egui::{Align2, Color32, Painter, Pos2, Rect, Shape, Stroke};
use kislap_sim::format_reading;

/// The mapping between grid coordinates and the screen.
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// Screen position of grid point (0, 0).
    pub origin: Pos2,
    /// Screen points per grid step.
    pub zoom: f32,
}

impl View {
    pub fn to_screen(&self, x: f32, y: f32) -> Pos2 {
        Pos2::new(self.origin.x + x * self.zoom, self.origin.y + y * self.zoom)
    }

    pub fn to_world(&self, p: Pos2) -> (f32, f32) {
        (
            (p.x - self.origin.x) / self.zoom,
            (p.y - self.origin.y) / self.zoom,
        )
    }

    pub fn line_width(&self) -> f32 {
        (self.zoom / 13.0).clamp(1.0, 2.6)
    }
}

/// How many legs of a part the simulation's figures are kept for.
pub const LEGS: usize = 16;

/// What the simulation says about a part right now.
#[derive(Clone, Copy, Debug)]
pub struct PartLive {
    /// Voltage at each pin, V.
    pub volts: [f32; LEGS],
    /// Current into each pin, A.
    pub amps: [f32; LEGS],
    /// Heat, W, averaged over the last moments.
    pub watts: f32,
    /// Estimated temperature, °C.
    pub temp: f32,
    /// How bright an LED shines, 0 to about 1.5.
    pub glow: f32,
    /// Position of a switch lever or button, eased between 0 (open) and 1 (closed).
    pub lever: f32,
    /// Above its rated temperature.
    pub stressed: bool,
    /// What a meter shows: its reading, settled as a real display settles.
    pub meter: f32,
    /// What each pin does: 0 listens, 1 listens with its pull-up on, 2 drives low, 3 drives
    /// high. For a board they are in the order an Arduino numbers its pins; for a chip, in
    /// the order of its legs.
    pub pins: [u8; 40],
    /// How loud a buzzer is, 0 to 1, and the pitch it sounds at, in hertz.
    pub loud: f32,
    pub pitch: f32,
    /// For a part of `units.rs`: what it shows of itself (see `unitlive::Shown`).
    pub unit: [f32; 8],
    /// What its panel shows of it, as a meter reads it: as it is in this instant where
    /// that can be followed, its mean or its RMS where it cannot (see `reading.rs`).
    pub read: crate::reading::Read,
}

impl PartLive {
    /// The part as its panel reads it: where it changes faster than can be followed, with
    /// the means at its legs in the place of what is there in this instant.
    pub fn as_read(&self) -> Self {
        let mut read = *self;
        if self.read.averaged {
            read.volts = self.read.leg_volts;
            read.amps = self.read.leg_amps;
        }
        read
    }
}

impl Default for PartLive {
    fn default() -> Self {
        Self {
            volts: [0.0; LEGS],
            amps: [0.0; LEGS],
            watts: 0.0,
            temp: 0.0,
            glow: 0.0,
            lever: 0.0,
            stressed: false,
            meter: 0.0,
            pins: [0; 40],
            loud: 0.0,
            pitch: 0.0,
            unit: [0.0; 8],
            read: crate::reading::Read::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PartStyle {
    pub selected: bool,
    pub hovered: bool,
    /// A preview of a part that is not placed yet.
    pub ghost: bool,
    pub show_labels: bool,
    /// Where its name and value are written; where they usually go, if not given.
    pub label: Option<LabelPlace>,
}

pub(crate) struct Sym<'a> {
    pub(crate) painter: &'a Painter,
    pub(crate) view: View,
    pub(crate) part: &'a Part,
    pub(crate) stroke: Stroke,
}

impl Sym<'_> {
    pub(crate) fn p(&self, x: f32, y: f32) -> Pos2 {
        let (wx, wy) = self.part.place(x, y);
        self.view.to_screen(wx, wy)
    }

    pub(crate) fn line(&self, points: &[(f32, f32)]) {
        self.line_with(points, self.stroke);
    }

    pub(crate) fn line_with(&self, points: &[(f32, f32)], stroke: Stroke) {
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.painter.add(Shape::line(points, stroke));
    }

    pub(crate) fn polygon(&self, points: &[(f32, f32)], fill: Color32) {
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.painter
            .add(Shape::convex_polygon(points, fill, self.stroke));
    }

    pub(crate) fn circle(&self, x: f32, y: f32, radius: f32, fill: Color32) {
        self.painter
            .circle(self.p(x, y), radius * self.view.zoom, fill, self.stroke);
    }

    /// An arc from `start` to `end` degrees, measured clockwise on screen from the +x axis in
    /// the symbol's own coordinates.
    pub(crate) fn arc(&self, cx: f32, cy: f32, radius: f32, start: f32, end: f32) {
        let steps = 14;
        let points: Vec<(f32, f32)> = (0..=steps)
            .map(|step| {
                let angle = (start + (end - start) * step as f32 / steps as f32).to_radians();
                (cx + radius * angle.cos(), cy + radius * angle.sin())
            })
            .collect();
        self.line(&points);
    }

    /// A filled arrowhead with its tip at `tip`, pointing along `(dx, dy)`.
    pub(crate) fn arrow_head(&self, tip: (f32, f32), direction: (f32, f32), size: f32) {
        self.arrow_head_in(tip, direction, size, self.stroke.color);
    }

    pub(crate) fn arrow_head_in(&self, tip: (f32, f32), direction: (f32, f32), size: f32, color: Color32) {
        let length = (direction.0.powi(2) + direction.1.powi(2)).sqrt().max(1e-6);
        let (ux, uy) = (direction.0 / length, direction.1 / length);
        let (nx, ny) = (-uy, ux);
        let back = (tip.0 - ux * size, tip.1 - uy * size);
        let points = [
            self.p(tip.0, tip.1),
            self.p(back.0 + nx * size * 0.45, back.1 + ny * size * 0.45),
            self.p(back.0 - nx * size * 0.45, back.1 - ny * size * 0.45),
        ];
        self.painter
            .add(Shape::convex_polygon(points.to_vec(), color, Stroke::NONE));
    }

    pub(crate) fn text(&self, x: f32, y: f32, text: &str, size: f32, color: Color32) {
        self.painter.text(
            self.p(x, y),
            Align2::CENTER_CENTER,
            text,
            theme::heading_bold(size * self.view.zoom),
            color,
        );
    }

    /// Lettering that is not centred on its point, in any of the faces.
    pub(crate) fn label(&self, x: f32, y: f32, align: Align2, text: &str, font: egui::FontId, color: Color32) {
        self.painter.text(self.p(x, y), align, text, font, color);
    }

    /// A rectangle with rounded corners, whichever way the part is turned.
    pub(crate) fn panel(&self, x0: f32, y0: f32, x1: f32, y1: f32, rounding: f32, fill: Color32, stroke: Stroke) {
        let (a, b) = (self.p(x0, y0), self.p(x1, y1));
        self.painter.rect(
            Rect::from_two_pos(a, b),
            rounding * self.view.zoom,
            fill,
            stroke,
            egui::StrokeKind::Middle,
        );
    }

    pub(crate) fn plus(&self, x: f32, y: f32) {
        let size = 0.22;
        let thin = Stroke::new(self.stroke.width * 0.8, self.stroke.color);
        self.line_with(&[(x - size, y), (x + size, y)], thin);
        self.line_with(&[(x, y - size), (x, y + size)], thin);
    }
}

const ZIGZAG: [(f32, f32); 10] = [
    (-2.0, 0.0),
    (-1.2, 0.0),
    (-1.0, -0.45),
    (-0.6, 0.45),
    (-0.2, -0.45),
    (0.2, 0.45),
    (0.6, -0.45),
    (1.0, 0.45),
    (1.2, 0.0),
    (2.0, 0.0),
];

/// Where a board keeps, among what a part shows of itself, whether its supply is too low
/// for its chip: 1 when it is.
pub const BOARD_LOW: usize = 7;

/// The USB cable of a board while it is in: the grip of its plug, and a little of its cord.
/// `edge` is where the socket ends, along the board, and `out` the way the cable leaves it:
/// -1 past the first pins, 1 past the last. A picture of a kind of part, which is no part
/// of a circuit, is drawn without it.
fn cable(sym: &Sym, edge: f32, out: f32, width: f32) {
    let grip = Color32::from_rgb(52, 54, 62);
    let far = edge + out * 1.15;
    sym.panel(-0.85, edge.min(far), 0.85, edge.max(far), 0.12, grip, Stroke::new(width * 0.6, theme::with_alpha(theme::SYMBOL, 0.4)));
    sym.line_with(&[(0.0, far), (0.0, far + out * 0.8)], Stroke::new(width * 2.6, grip));
}

fn led_color(color: LedColor) -> Color32 {
    let [r, g, b] = color.rgb();
    let channel = |value: f32| (value.powf(1.0 / 2.2) * 255.0) as u8;
    Color32::from_rgb(channel(r), channel(g), channel(b))
}

/// A small picture of a kind of part, fitted into `area`: for the palette and the panel.
pub fn thumbnail(painter: &Painter, area: Rect, kind: &PartKind, style: PartStyle) {
    let [left, top, right, bottom] = kind.body_rect();
    let (left, top, right, bottom) =
        kind.pins()
            .iter()
            .fold((left, top, right, bottom), |(a, b, c, d), pin| {
                (
                    a.min(pin.x as f32),
                    b.min(pin.y as f32),
                    c.max(pin.x as f32),
                    d.max(pin.y as f32),
                )
            });
    let zoom = (area.width() / (right - left))
        .min(area.height() / (bottom - top))
        .min(13.0);
    let view = View {
        origin: Pos2::new(
            area.center().x - 0.5 * (left + right) * zoom,
            area.center().y - 0.5 * (top + bottom) * zoom,
        ),
        zoom,
    };
    let part = Part {
        id: 0,
        kind: kind.clone(),
        pos: P::new(0, 0),
        rot: 0,
        flip: false,
        name: String::new(),
        burnt: false,
        chip: None,
    };
    draw_part(painter, view, &part, style, None);
}

/// Draws one part. `live` is `None` while nothing is simulated.
pub fn draw_part(
    painter: &Painter,
    view: View,
    part: &Part,
    style: PartStyle,
    live: Option<&PartLive>,
) {
    let mut color = theme::SYMBOL;
    if part.burnt {
        color = Color32::from_rgb(132, 92, 84);
    }
    if style.hovered {
        color = Color32::WHITE;
    }
    if style.selected {
        color = theme::GOLD;
    }
    if style.ghost {
        color = theme::with_alpha(theme::BLUE, 0.75);
    }
    let width = view.line_width();
    let sym = Sym {
        painter,
        view,
        part,
        stroke: Stroke::new(width, color),
    };
    let thin = Stroke::new(width * 0.6, theme::with_alpha(color, 0.55));
    let thick = Stroke::new(width * 1.9, color);
    let lever = live.map_or_else(
        || match part.kind {
            PartKind::Switch { closed } => closed as u8 as f32,
            PartKind::PushButton { pressed } => pressed as u8 as f32,
            _ => 0.0,
        },
        |live| live.lever,
    );

    match &part.kind {
        PartKind::Unit { number, .. } => {
            crate::unitsym::draw(&sym, crate::units::def(number), style, live, part.burnt);
        }
        PartKind::Ground => {
            sym.line(&[(0.0, 0.0), (0.0, 0.6)]);
            sym.line(&[(-0.7, 0.6), (0.7, 0.6)]);
            sym.line(&[(-0.45, 0.88), (0.45, 0.88)]);
            sym.line(&[(-0.2, 1.16), (0.2, 1.16)]);
        }
        PartKind::Label { name } => {
            // A flag whose point is the wire it names.
            let name = name.trim();
            let (neck, length) = (crate::doc::LABEL_NECK, crate::doc::label_length(name));
            sym.polygon(&[(0.0, 0.0), (neck, -0.43), (length, -0.43), (length, 0.43), (neck, 0.43)], theme::with_alpha(theme::PANEL, 0.92));
            let centre = sym.p((neck + 0.1 + length) / 2.0, 0.0);
            let ink = if style.selected || style.ghost { color } else { theme::TEXT };
            let shown = if name.is_empty() { "?".to_owned() } else { name.to_owned() };
            let galley = painter.layout_no_wrap(shown, theme::mono_medium(crate::doc::LABEL_LETTERS * view.zoom), ink);
            let (wide, high) = (galley.size().x, galley.size().y);
            if part.rot % 2 == 0 {
                painter.galley(Pos2::new(centre.x - wide / 2.0, centre.y - high / 2.0), galley, ink);
            } else {
                // Where the flag stands, its name is read from below, as on a drawing.
                let corner = Pos2::new(centre.x - high / 2.0, centre.y + wide / 2.0);
                painter.add(egui::epaint::TextShape::new(corner, galley, ink).with_angle(-std::f32::consts::FRAC_PI_2));
            }
        }
        PartKind::Battery { .. } => {
            sym.line(&[(-2.0, 0.0), (-0.25, 0.0)]);
            sym.line(&[(0.25, 0.0), (2.0, 0.0)]);
            sym.line(&[(-0.25, -0.85), (-0.25, 0.85)]);
            sym.line_with(&[(0.25, -0.45), (0.25, 0.45)], thick);
            sym.plus(-0.85, -0.6);
        }
        PartKind::FunctionGen { shape, .. } => {
            sym.line(&[(-2.0, 0.0), (-0.95, 0.0)]);
            sym.line(&[(0.95, 0.0), (2.0, 0.0)]);
            sym.circle(0.0, 0.0, 0.95, theme::with_alpha(theme::PANEL, 0.9));
            sym.plus(-1.45, -0.5);
            // The waveform is drawn upright whatever the rotation: it is a picture, not a pin.
            let center = sym.p(0.0, 0.0);
            let scale = view.zoom;
            let glyph: Vec<(f32, f32)> = match shape {
                WaveShape::Am => (0..=48)
                    .map(|step| {
                        let part = step as f32 / 48.0;
                        let swell = 0.55 + 0.45 * (part * std::f32::consts::TAU).sin();
                        (
                            -0.62 + 1.24 * part,
                            -0.4 * swell * (part * 6.0 * std::f32::consts::TAU).sin(),
                        )
                    })
                    .collect(),
                WaveShape::Sine => (0..=16)
                    .map(|step| {
                        let part = step as f32 / 16.0;
                        (
                            -0.6 + 1.2 * part,
                            -0.38 * (part * std::f32::consts::TAU).sin(),
                        )
                    })
                    .collect(),
                WaveShape::Square => vec![
                    (-0.6, 0.35),
                    (-0.6, -0.35),
                    (0.0, -0.35),
                    (0.0, 0.35),
                    (0.6, 0.35),
                    (0.6, -0.35),
                ],
                WaveShape::Triangle => vec![(-0.6, 0.0), (-0.3, -0.38), (0.3, 0.38), (0.6, 0.0)],
                WaveShape::Sawtooth => vec![
                    (-0.6, 0.35),
                    (0.0, -0.35),
                    (0.0, 0.35),
                    (0.6, -0.35),
                    (0.6, 0.35),
                ],
            };
            let points: Vec<Pos2> = glyph
                .into_iter()
                .map(|(x, y)| center + egui::vec2(x, y) * scale)
                .collect();
            painter.add(Shape::line(points, sym.stroke));
        }
        PartKind::Resistor { .. } => sym.line(&ZIGZAG),
        PartKind::Sensor { sense, .. } => {
            sym.line(&ZIGZAG);
            match sense {
                crate::doc::Sense::Light => {
                    // Two rays of light falling on it.
                    for shift in [0.0f32, 0.62] {
                        sym.line_with(&[(-1.3 + shift, -1.5), (-0.72 + shift, -0.86)], thin);
                        sym.arrow_head_in((-0.62 + shift, -0.75), (0.6, 0.66), 0.32, thin.color);
                    }
                }
                crate::doc::Sense::Heat => {
                    // The line across a part that changes by itself, with its foot, and the
                    // sign for temperature.
                    sym.line_with(&[(-1.25, 0.85), (-0.8, 0.85), (0.85, -0.85)], thin);
                    sym.text(1.15, -0.95, "t°", 0.55, thin.color);
                }
            }
        }
        PartKind::Capacitor { polarized, .. } => {
            sym.line(&[(-2.0, 0.0), (-0.22, 0.0)]);
            sym.line(&[(0.22, 0.0), (2.0, 0.0)]);
            sym.line(&[(-0.22, -0.75), (-0.22, 0.75)]);
            if *polarized {
                sym.arc(1.42, 0.0, 1.2, 142.0, 218.0);
                sym.plus(-0.8, -0.55);
            } else {
                sym.line(&[(0.22, -0.75), (0.22, 0.75)]);
            }
        }
        PartKind::VarCap { .. } => {
            sym.line(&[(-2.0, 0.0), (-0.22, 0.0)]);
            sym.line(&[(0.22, 0.0), (2.0, 0.0)]);
            sym.line(&[(-0.22, -0.75), (-0.22, 0.75)]);
            sym.line(&[(0.22, -0.75), (0.22, 0.75)]);
            // The arrow through it says it can be turned.
            sym.line_with(&[(-0.85, 0.8), (0.8, -0.78)], thin);
            sym.arrow_head_in((0.95, -0.92), (1.0, -1.0), 0.34, thin.color);
        }
        PartKind::Inductor { .. } => {
            sym.line(&[(-2.0, 0.0), (-1.2, 0.0)]);
            sym.line(&[(1.2, 0.0), (2.0, 0.0)]);
            for bump in 0..4 {
                sym.arc(-0.9 + 0.6 * bump as f32, 0.0, 0.3, 180.0, 360.0);
            }
        }
        PartKind::Diode { .. } | PartKind::Zener { .. } | PartKind::Led { .. } => {
            sym.line(&[(-2.0, 0.0), (-0.5, 0.0)]);
            sym.line(&[(0.5, 0.0), (2.0, 0.0)]);
            let mut fill = theme::with_alpha(color, 0.12);
            if let PartKind::Led { color: led } = &part.kind {
                let glow = live.map_or(0.0, |live| live.glow);
                let lit = led_color(*led);
                if glow > 0.01 && !part.burnt && !style.ghost {
                    theme::glow(
                        painter,
                        sym.p(0.0, 0.0),
                        view.zoom * (1.2 + 2.6 * glow.min(1.3)),
                        lit,
                        (0.25 + 0.6 * glow).min(0.9),
                    );
                    fill = theme::mix(theme::with_alpha(lit, 0.25), lit, glow.min(1.0));
                } else {
                    fill = theme::with_alpha(lit, 0.22);
                }
            }
            sym.polygon(&[(-0.5, -0.6), (-0.5, 0.6), (0.5, 0.0)], fill);
            match &part.kind {
                PartKind::Zener { .. } => {
                    sym.line(&[(0.28, -0.78), (0.5, -0.6), (0.5, 0.6), (0.72, 0.78)])
                }
                // The bar of a Schottky diode is bent into an S.
                PartKind::Diode { part: number }
                    if library::diode(number).family == DiodeFamily::Schottky =>
                {
                    sym.line(&[
                        (0.24, -0.42),
                        (0.24, -0.6),
                        (0.5, -0.6),
                        (0.5, 0.6),
                        (0.76, 0.6),
                        (0.76, 0.42),
                    ])
                }
                _ => sym.line(&[(0.5, -0.6), (0.5, 0.6)]),
            }
            if matches!(part.kind, PartKind::Led { .. }) {
                for shift in [0.0, 0.42] {
                    let start = (-0.1 + shift, -0.85 + shift * 0.3);
                    let end = (start.0 + 0.45, start.1 - 0.5);
                    sym.line_with(&[start, end], thin);
                    sym.arrow_head_in(end, (0.45, -0.5), 0.2, thin.color);
                }
            }
        }
        PartKind::Switch { .. } => {
            sym.line(&[(-2.0, 0.0), (-0.8, 0.0)]);
            sym.line(&[(0.8, 0.0), (2.0, 0.0)]);
            let angle = ((1.0 - lever) * 30.0_f32).to_radians();
            sym.line_with(
                &[
                    (-0.8, 0.0),
                    (-0.8 + 1.62 * angle.cos(), -1.62 * angle.sin()),
                ],
                thick,
            );
            sym.circle(-0.8, 0.0, 0.13, theme::CANVAS);
            sym.circle(0.8, 0.0, 0.13, theme::CANVAS);
        }
        PartKind::PushButton { .. } => {
            sym.line(&[(-2.0, 0.0), (-0.8, 0.0)]);
            sym.line(&[(0.8, 0.0), (2.0, 0.0)]);
            let bar = -0.5 + 0.36 * lever;
            sym.line_with(&[(-1.0, bar), (1.0, bar)], thick);
            sym.line(&[(0.0, bar), (0.0, bar - 0.55)]);
            sym.line(&[(-0.35, bar - 0.55), (0.35, bar - 0.55)]);
            sym.circle(-0.8, 0.0, 0.13, theme::CANVAS);
            sym.circle(0.8, 0.0, 0.13, theme::CANVAS);
        }
        PartKind::Potentiometer { wiper, .. } => {
            sym.line(&ZIGZAG);
            let tap = -1.0 + 2.0 * (*wiper as f32).clamp(0.0, 1.0);
            sym.line(&[(0.0, -2.0), (0.0, -1.3), (tap, -1.3), (tap, -0.75)]);
            sym.arrow_head((tap, -0.5), (0.0, 1.0), 0.32);
        }
        PartKind::Npn { .. } | PartKind::Pnp { .. } => {
            let npn = matches!(part.kind, PartKind::Npn { .. });
            sym.painter.circle_stroke(sym.p(0.3, 0.0), 1.45 * view.zoom, thin);
            sym.line(&[(-2.0, 0.0), (-0.4, 0.0)]);
            sym.line_with(&[(-0.4, -0.8), (-0.4, 0.8)], thick);
            sym.line(&[(-0.4, -0.35), (1.0, -1.15), (1.0, -2.0)]);
            sym.line(&[(-0.4, 0.35), (1.0, 1.15), (1.0, 2.0)]);
            if npn {
                // The arrow points out of the emitter, which is at the bottom.
                sym.arrow_head((0.78, 1.02), (1.4, 0.8), 0.42);
            } else {
                // The arrow points into the base from the emitter, which is at the top.
                sym.arrow_head((-0.1, -0.52), (-1.4, 0.8), 0.42);
            }
        }
        PartKind::Nmos { .. } | PartKind::Pmos { .. } => {
            let n_channel = matches!(part.kind, PartKind::Nmos { .. });
            sym.painter.circle_stroke(sym.p(0.3, 0.0), 1.45 * view.zoom, thin);
            sym.line(&[(-2.0, 0.0), (-0.6, 0.0)]);
            sym.line(&[(-0.6, -0.7), (-0.6, 0.7)]);
            for (from, to) in [(-0.9, -0.42), (-0.22, 0.22), (0.42, 0.9)] {
                sym.line_with(&[(-0.28, from), (-0.28, to)], thick);
            }
            sym.line(&[(-0.28, -0.65), (1.0, -0.65), (1.0, -2.0)]);
            sym.line(&[(-0.28, 0.65), (1.0, 0.65), (1.0, 2.0)]);
            // The body joins the source: at the bottom for N-channel, at the top for P-channel.
            let source = if n_channel { 0.65 } else { -0.65 };
            sym.line(&[(-0.28, 0.0), (1.0, 0.0), (1.0, source)]);
            if n_channel {
                sym.arrow_head((-0.2, 0.0), (-1.0, 0.0), 0.4);
            } else {
                sym.arrow_head((0.5, 0.0), (1.0, 0.0), 0.4);
            }
        }
        PartKind::OpAmp { .. } => {
            sym.polygon(
                &[(-2.0, -1.8), (-2.0, 1.8), (2.0, 0.0)],
                theme::with_alpha(theme::PANEL, 0.9),
            );
            sym.line(&[(-3.0, -1.0), (-2.0, -1.0)]);
            sym.line(&[(-3.0, 1.0), (-2.0, 1.0)]);
            sym.line(&[(2.0, 0.0), (3.0, 0.0)]);
            sym.line(&[(0.0, -2.0), (0.0, -0.9)]);
            sym.line(&[(0.0, 2.0), (0.0, 0.9)]);
            let thin_solid = Stroke::new(width * 0.8, color);
            sym.line_with(&[(-1.7, -1.0), (-1.26, -1.0)], thin_solid);
            sym.plus(-1.48, 1.0);
            // Which supply pin is which: a small plus beside the one, a small minus beside
            // the other. Turned or mirrored, the marks go with their pins.
            let mark = 0.17;
            sym.line_with(&[(0.5 - mark, -1.55), (0.5 + mark, -1.55)], thin_solid);
            sym.line_with(&[(0.5, -1.55 - mark), (0.5, -1.55 + mark)], thin_solid);
            sym.line_with(&[(0.5 - mark, 1.55), (0.5 + mark, 1.55)], thin_solid);
        }
        PartKind::IrPair { near } => {
            // The case, with the two parts in it: the LED on the left, the transistor that
            // light switches on to the right.
            sym.panel(-1.3, -1.7, 1.3, 1.7, 0.18, theme::with_alpha(theme::PANEL, 0.9), thin);
            sym.line(&[(-2.0, -1.0), (-0.62, -1.0), (-0.62, -0.38)]);
            sym.line(&[(-0.62, 0.34), (-0.62, 1.0), (-2.0, 1.0)]);
            sym.polygon(
                &[(-1.0, -0.38), (-0.24, -0.38), (-0.62, 0.34)],
                theme::with_alpha(Color32::from_rgb(214, 96, 160), 0.3),
            );
            sym.line(&[(-1.0, 0.34), (-0.24, 0.34)]);
            sym.line(&[(2.0, -1.0), (0.82, -1.0), (0.82, -0.68), (0.36, -0.26)]);
            sym.line(&[(0.36, 0.26), (0.82, 0.68), (0.82, 1.0), (2.0, 1.0)]);
            sym.line_with(&[(0.36, -0.62), (0.36, 0.62)], thick);
            sym.arrow_head((0.8, 0.66), (0.46, 0.42), 0.3);
            // What is in front of it: a card that comes nearer, and the light that goes out
            // to it and comes back. Nothing in front, no card.
            let near = (*near as f32).clamp(0.0, 1.0);
            let lit = live.is_some_and(|live| live.amps[0] > 1e-4);
            let ray = if lit {
                Stroke::new(width * 0.7, theme::with_alpha(Color32::from_rgb(240, 110, 170), 0.35 + 0.6 * near))
            } else {
                thin
            };
            if near > 0.01 {
                let card = -2.0 - 1.5 * (1.0 - near);
                sym.line_with(&[(-1.1, card), (1.1, card)], Stroke::new(width * 2.2, color));
                sym.line_with(&[(-0.62, -1.75), (-0.05, card + 0.14)], ray);
                sym.line_with(&[(0.05, card + 0.14), (0.5, -1.82)], ray);
                sym.arrow_head_in((0.52, -1.72), (0.45, 1.0), 0.26, ray.color);
            } else {
                sym.line_with(&[(-0.62, -1.75), (-0.2, -2.6)], ray);
                sym.arrow_head_in((-0.16, -2.7), (0.42, -0.9), 0.26, ray.color);
            }
        }
        PartKind::Board { usb, .. } => {
            let fill = if style.ghost {
                theme::with_alpha(theme::PANEL, 0.5)
            } else {
                Color32::from_rgb(12, 34, 58)
            };
            sym.panel(-3.5, -8.6, 3.5, 6.6, 0.3, fill, sym.stroke);
            // Its cable, while that is in: the grip of the plug and a little of the cord.
            if *usb && part.id != 0 {
                cable(&sym, -9.3, -1.0, width);
            }
            // The plug at the top, the chip in the middle, the reset button.
            sym.panel(-1.2, -9.3, 1.2, -7.4, 0.1, Color32::from_rgb(150, 153, 160), thin);
            let chip = [(0.0, -1.8), (1.8, 0.0), (0.0, 1.8), (-1.8, 0.0)];
            sym.polygon(&chip.map(|(x, y)| (x, y + 1.6)), Color32::from_rgb(20, 20, 23));
            sym.painter.circle_filled(sym.p(0.0, 0.45), 0.11 * view.zoom, theme::TEXT_FAINT);
            sym.panel(-0.6, -3.3, 0.6, -2.1, 0.08, Color32::from_rgb(176, 178, 184), thin);
            sym.painter.circle_filled(sym.p(0.0, -2.7), 0.3 * view.zoom, Color32::from_rgb(40, 40, 44));
            // The light every board has on pin 13, and the one that says it has power.
            let glow = live.map_or(0.0, |live| live.glow);
            let led = sym.p(-0.8, -5.3);
            if glow > 0.02 && !style.ghost {
                theme::glow(painter, led, view.zoom * (0.7 + 1.2 * glow), theme::GOLD, 0.3 + 0.5 * glow);
            }
            sym.painter.circle_filled(
                led,
                0.26 * view.zoom,
                theme::mix(Color32::from_rgb(70, 56, 20), Color32::from_rgb(255, 214, 110), glow.min(1.0)),
            );
            // Lit while the board has something to run on.
            let power = if live.is_some_and(|live| live.unit[BOARD_LOW] < 0.5) { theme::GREEN } else { Color32::from_rgb(20, 70, 52) };
            sym.painter.circle_filled(sym.p(0.8, -5.3), 0.26 * view.zoom, power);
            let upright = part.rot % 2 == 0;
            let small = theme::medium(0.6 * view.zoom);
            if view.zoom >= 9.0 {
                let tiny = theme::medium(0.5 * view.zoom);
                sym.label(-0.8, -4.5, Align2::CENTER_CENTER, "L", tiny.clone(), theme::TEXT_DIM);
                sym.label(0.8, -4.5, Align2::CENTER_CENTER, "ON", tiny, theme::TEXT_DIM);
            }
            for (index, pin) in part.kind.pins().iter().enumerate() {
                let (x, y) = (pin.x as f32, pin.y as f32);
                // The supply comes in at the top and ground at the bottom; every other pin
                // is on a side. `inward` points from the pin into the board.
                let inward = if x.abs() < 4.0 { (0.0, -y.signum()) } else { (-x.signum(), 0.0) };
                let reach = if inward.0 == 0.0 { 1.4 } else { 1.5 };
                sym.line(&[(x, y), (x + reach * inward.0, y + reach * inward.1)]);
                // What the program does with the pin: a full dot drives it high, a dark one
                // low; a ring listens, with a point in it when its pull-up is on.
                let dot = sym.p(x + (reach + 0.45) * inward.0, y + (reach + 0.45) * inward.1);
                let radius = 0.2 * view.zoom;
                let number = crate::doc::BOARD_PINS[index];
                let drive = match (number, live) {
                    (Some(number), Some(live)) => live.pins[number as usize],
                    _ => 0,
                };
                match (number, drive) {
                    (None, _) => {
                        sym.painter.circle_filled(dot, radius, theme::with_alpha(color, 0.6));
                    }
                    (_, 3) => {
                        theme::glow(painter, dot, radius * 2.6, theme::GOLD, 0.5);
                        sym.painter.circle_filled(dot, radius, theme::GOLD);
                    }
                    (_, 2) => {
                        sym.painter.circle_filled(dot, radius, Color32::from_rgb(64, 84, 120));
                    }
                    (_, held) => {
                        sym.painter.circle_stroke(dot, radius, Stroke::new(width * 0.6, theme::with_alpha(color, 0.6)));
                        if held == 1 {
                            sym.painter.circle_filled(dot, radius * 0.4, theme::BLUE);
                        }
                    }
                }
                if view.zoom >= 9.0 {
                    // The name, inside the board next to its pin. Lettering stays upright
                    // whichever way the board is turned, so it is set by where the pin has
                    // come to be on the screen.
                    let at = sym.p(x + (reach + 0.9) * inward.0, y + (reach + 0.9) * inward.1);
                    let from = sym.p(x, y);
                    let align = if (at.x - from.x).abs() > (at.y - from.y).abs() {
                        if at.x > from.x { Align2::LEFT_CENTER } else { Align2::RIGHT_CENTER }
                    } else if at.y > from.y {
                        Align2::CENTER_TOP
                    } else {
                        Align2::CENTER_BOTTOM
                    };
                    // Turned on its side, the names of the pins along one edge stand a grid
                    // step apart: they are set smaller, so that each keeps to its own pin.
                    let size = if upright { small.clone() } else { theme::medium(0.42 * view.zoom) };
                    sym.painter.text(at, align, pin.name, size, theme::with_alpha(theme::TEXT, 0.92));
                }
            }
        }
        PartKind::Esp { board, usb, .. } => {
            let board = crate::esp::board(board);
            let [x0, y0, x1, y1] = board.body;
            let fill = if style.ghost {
                theme::with_alpha(theme::PANEL, 0.5)
            } else {
                Color32::from_rgb(15, 17, 23)
            };
            sym.panel(x0, y0, x1, y1, 0.3, fill, sym.stroke);
            // Its cable, while that is in, at whichever end its plug is.
            if *usb && part.id != 0 {
                if board.plug_low {
                    cable(&sym, y1 + 0.5, 1.0, width);
                } else {
                    cable(&sym, y0 - 0.5, -1.0, width);
                }
            }
            // The USB plug at its end, and the chip: bare on the small boards, under its
            // metal can with the aerial beyond it on the large one.
            let steel = Color32::from_rgb(150, 153, 160);
            if board.plug_low {
                sym.panel(-1.4, y1 - 1.5, 1.4, y1 + 0.5, 0.12, steel, thin);
                sym.panel(-3.3, y0 + 2.5, 3.3, y0 + 9.4, 0.12, Color32::from_rgb(176, 178, 184), thin);
                // The aerial: a track that doubles back on itself.
                let trace = Stroke::new(width * 0.7, theme::with_alpha(theme::GOLD, 0.7));
                let top = y0 + 0.5;
                sym.line_with(&[(-2.8, top + 1.5), (-2.8, top), (-1.6, top), (-1.6, top + 1.2), (-0.4, top + 1.2), (-0.4, top), (0.8, top), (0.8, top + 1.2), (2.0, top + 1.2), (2.0, top), (2.9, top)], trace);
            } else {
                sym.panel(-1.5, y0 - 0.5, 1.5, y0 + 1.5, 0.12, steel, thin);
                sym.panel(-1.25, -0.9, 1.25, 1.6, 0.08, Color32::from_rgb(26, 26, 30), thin);
                // The small ceramic aerial at the far end.
                sym.panel(-1.0, y1 - 0.75, 1.0, y1 - 0.3, 0.05, Color32::from_rgb(196, 120, 110), thin);
            }
            if view.zoom >= 9.0 {
                let (mark_x, mark_y) = if board.plug_low { (0.0, y0 + 6.0) } else { (0.0, 0.35) };
                sym.label(mark_x, mark_y, Align2::CENTER_CENTER, board.mark, theme::mono(0.52 * view.zoom), theme::TEXT_FAINT);
            }
            // Its light: a plain one glows in its own colour, one that takes a colour in
            // whatever the sketch has given it.
            let glow = live.map_or(0.0, |live| live.glow);
            let hue = live.filter(|_| board.pixel.is_some()).map_or(board.light_colour(), |live| [live.unit[0], live.unit[1], live.unit[2]]);
            let lit = Color32::from_rgb((40.0 + 215.0 * hue[0]) as u8, (40.0 + 215.0 * hue[1]) as u8, (40.0 + 215.0 * hue[2]) as u8);
            let (light_x, light_y) = board.light();
            let led = sym.p(light_x, light_y);
            if glow > 0.02 && !style.ghost {
                theme::glow(painter, led, view.zoom * (0.7 + 1.2 * glow), lit, 0.3 + 0.5 * glow);
            }
            sym.painter.circle_filled(led, 0.26 * view.zoom, theme::mix(Color32::from_rgb(40, 44, 54), lit, glow.min(1.0)));
            // Its two buttons, where the board has them: BOOT, and the one that resets it.
            // One that is held down is lit.
            for (which, button) in [crate::esp::Button::Boot, crate::esp::Button::Reset].into_iter().enumerate() {
                let (button_x, button_y) = board.button_at(button);
                let down = !style.ghost && live.is_some_and(|live| live.unit[3 + which] > 0.5);
                sym.panel(button_x - 0.42, button_y - 0.34, button_x + 0.42, button_y + 0.34, 0.08, steel, thin);
                let cap = sym.p(button_x, button_y);
                if down {
                    theme::glow(painter, cap, 0.7 * view.zoom, theme::GOLD, 0.5);
                }
                sym.painter.circle_filled(cap, 0.2 * view.zoom, if down { theme::GOLD } else { Color32::from_rgb(36, 36, 40) });
                if view.zoom >= 13.0 {
                    sym.label(button_x, button_y - 0.62, Align2::CENTER_CENTER, board.button_name(button), theme::mono(0.34 * view.zoom), theme::TEXT_FAINT);
                }
            }
            let upright = part.rot % 2 == 0;
            let small = theme::medium(0.56 * view.zoom);
            for (index, pin) in board.pins.iter().enumerate() {
                let (x, y) = (pin.x as f32, pin.y as f32);
                let inward = -x.signum();
                // A pin outside the board is joined to it by a short line; one that is on
                // the board is a pad there.
                let edge = if x < x0 { x0 } else if x > x1 { x1 } else { x };
                if edge != x {
                    sym.line(&[(x, y), (edge, y)]);
                }
                let dot = sym.p(edge + 0.45 * inward, y);
                let radius = 0.2 * view.zoom;
                let gpio = board.gpio[index];
                let drive = live.map_or(0, |live| live.pins[index.min(39)]);
                match (gpio, drive) {
                    (crate::esp::P5V | crate::esp::P3V3, _) => {
                        sym.painter.circle_filled(dot, radius, theme::with_alpha(theme::GREEN, if live.is_some() { 0.9 } else { 0.4 }));
                    }
                    (number, _) if number < 0 => {
                        sym.painter.circle_filled(dot, radius, theme::with_alpha(color, 0.6));
                    }
                    (_, 3) => {
                        theme::glow(painter, dot, radius * 2.6, theme::GOLD, 0.5);
                        sym.painter.circle_filled(dot, radius, theme::GOLD);
                    }
                    (_, 2) => {
                        sym.painter.circle_filled(dot, radius, Color32::from_rgb(64, 84, 120));
                    }
                    (_, 5) => {
                        // Pulsed: half a dot.
                        sym.painter.circle_filled(dot, radius, Color32::from_rgb(64, 84, 120));
                        sym.painter.circle_filled(dot, radius * 0.55, theme::GOLD);
                    }
                    (_, held) => {
                        sym.painter.circle_stroke(dot, radius, Stroke::new(width * 0.6, theme::with_alpha(color, 0.6)));
                        if held == 1 || held == 4 {
                            sym.painter.circle_filled(dot, radius * 0.4, theme::BLUE);
                        }
                    }
                }
                if view.zoom >= 9.0 {
                    let at = sym.p(edge + 0.95 * inward, y);
                    let from = sym.p(x, y);
                    let align = if (at.x - from.x).abs() > (at.y - from.y).abs() {
                        if at.x > from.x { Align2::LEFT_CENTER } else { Align2::RIGHT_CENTER }
                    } else if at.y > from.y {
                        Align2::CENTER_TOP
                    } else {
                        Align2::CENTER_BOTTOM
                    };
                    let size = if upright { small.clone() } else { theme::medium(0.4 * view.zoom) };
                    sym.painter.text(at, align, pin.name, size, theme::with_alpha(theme::TEXT, 0.92));
                }
            }
        }
        PartKind::Oled => {
            let fill = if style.ghost {
                theme::with_alpha(theme::PANEL, 0.5)
            } else {
                Color32::from_rgb(14, 38, 76)
            };
            sym.panel(-6.6, -3.2, 6.6, 5.0, 0.3, fill, sym.stroke);
            let small = theme::medium(0.6 * view.zoom);
            for pin in part.kind.pins() {
                let (x, y) = (pin.x as f32, pin.y as f32);
                sym.line(&[(x, y), (x, y + 0.8)]);
                sym.painter.circle_filled(sym.p(x, y + 1.2), 0.22 * view.zoom, theme::with_alpha(color, 0.7));
                if view.zoom >= 9.0 {
                    sym.label(x, y + 2.0, Align2::CENTER_CENTER, pin.name, small.clone(), theme::with_alpha(theme::TEXT, 0.9));
                }
            }
            // The glass. What is on it is drawn by `draw_screen`.
            sym.panel(-6.15, -1.55, 6.15, 4.75, 0.1, Color32::from_rgb(3, 4, 6), thin);
        }
        PartKind::Tiny { .. } | PartKind::Pic { .. } => {
            // A chip as it looks from above: its legs down both sides, numbered from the dot
            // round, the name of each inside and its number outside.
            let [x0, y0, x1, y1] = part.kind.body_rect();
            let away = matches!(part.kind, PartKind::Pic { away: true, .. }) && !style.ghost;
            if away {
                // Its place, kept for it: a broken outline, and the legs' ends on the wires.
                let faint = Stroke::new(width * 0.8, theme::with_alpha(color, 0.5));
                let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)];
                for pair in corners.windows(2) {
                    sym.painter.extend(Shape::dashed_line(
                        &[sym.p(pair[0].0, pair[0].1), sym.p(pair[1].0, pair[1].1)],
                        faint,
                        0.5 * view.zoom,
                        0.35 * view.zoom,
                    ));
                }
                for pin in part.kind.pins() {
                    let (x, y) = (pin.x as f32, pin.y as f32);
                    let edge = if x < 0.0 { x0 } else { x1 };
                    sym.line_with(&[(x, y), (edge, y)], faint);
                }
                if view.zoom >= 9.0 {
                    sym.label(0.0, 0.0, Align2::CENTER_CENTER, "in the\nsocket", theme::medium(0.6 * view.zoom), theme::with_alpha(theme::BLUE, 0.9));
                }
            }
            let fill = if style.ghost {
                theme::with_alpha(theme::PANEL, 0.5)
            } else {
                Color32::from_rgb(24, 24, 28)
            };
            if !away {
                sym.panel(x0, y0, x1, y1, 0.2, fill, sym.stroke);
                sym.arc(0.0, y0, 0.55, 0.0, 180.0);
            }
            let pins = if away { &[][..] } else { part.kind.pins() };
            let upright = part.rot % 2 == 0;
            let wide = pins.len() > 8;
            let name_font = theme::medium((if upright { 0.56 } else { 0.42 }) * view.zoom);
            let number_font = theme::mono(0.4 * view.zoom);
            for (index, pin) in pins.iter().enumerate() {
                let (x, y) = (pin.x as f32, pin.y as f32);
                let inward = -x.signum();
                let edge = if x < 0.0 { x0 } else { x1 };
                sym.line(&[(x, y), (edge, y)]);
                let drive = live.map_or(0, |live| live.pins[index.min(39)]);
                let supply = matches!(pin.name, "VCC" | "VDD" | "GND" | "VSS");
                let dot = sym.p(edge + 0.42 * inward, y);
                let radius = 0.17 * view.zoom;
                match drive {
                    _ if supply => {
                        sym.painter.circle_filled(dot, radius, theme::with_alpha(color, 0.6));
                    }
                    3 => {
                        theme::glow(painter, dot, radius * 2.6, theme::GOLD, 0.5);
                        sym.painter.circle_filled(dot, radius, theme::GOLD);
                    }
                    2 => {
                        sym.painter.circle_filled(dot, radius, Color32::from_rgb(64, 84, 120));
                    }
                    held => {
                        sym.painter.circle_stroke(dot, radius, Stroke::new(width * 0.55, theme::with_alpha(color, 0.55)));
                        if held == 1 {
                            sym.painter.circle_filled(dot, radius * 0.4, theme::BLUE);
                        }
                    }
                }
                if view.zoom >= 9.0 {
                    let at = sym.p(edge + 0.82 * inward, y);
                    let from = sym.p(x, y);
                    let align = if (at.x - from.x).abs() > (at.y - from.y).abs() {
                        if at.x > from.x { Align2::LEFT_CENTER } else { Align2::RIGHT_CENTER }
                    } else if at.y > from.y {
                        Align2::CENTER_TOP
                    } else {
                        Align2::CENTER_BOTTOM
                    };
                    sym.painter.text(at, align, pin.name, name_font.clone(), theme::with_alpha(theme::TEXT, 0.92));
                    // The number of the leg, outside the case, over its line.
                    if view.zoom >= 13.0 || !wide {
                        let outside = sym.p(x + 0.25 * inward, y - 0.32);
                        sym.painter.text(
                            outside,
                            Align2::CENTER_CENTER,
                            format!("{}", index + 1),
                            number_font.clone(),
                            theme::TEXT_FAINT,
                        );
                    }
                }
            }
            // The dot that marks leg 1.
            if !away {
                sym.painter.circle_filled(sym.p(x0 + 0.45, y0 + 0.45), 0.1 * view.zoom, theme::TEXT_FAINT);
            }
        }
        PartKind::Programmer { tool, .. } => {
            let pickit = *tool == crate::doc::ProgTool::Pickit3;
            let fill = if style.ghost {
                theme::with_alpha(theme::PANEL, 0.5)
            } else if pickit {
                // The red, half-clear case of a PICkit 3.
                Color32::from_rgb(178, 30, 38)
            } else {
                Color32::from_rgb(214, 216, 222)
            };
            let [x0, y0, x1, y1] = part.kind.body_rect();
            sym.panel(x0, y0, x1, y1, 0.5, fill, sym.stroke);
            // Its cable to the computer.
            sym.panel(x0 - 0.8, 0.0, x0, 1.2, 0.1, Color32::from_rgb(150, 153, 160), thin);
            let busy = live.map_or(0.0, |live| live.glow);
            let ink = if pickit { Color32::WHITE } else { Color32::from_rgb(40, 44, 52) };
            if pickit {
                // The black label with its three lights: power, active, status.
                if !style.ghost {
                    sym.panel(-3.7, -3.1, 1.5, 4.1, 0.3, Color32::from_rgb(22, 22, 26), Stroke::NONE);
                }
                let on = live.is_some() && !style.ghost;
                let lights = [
                    ("POWER", if on { theme::GREEN } else { Color32::from_rgb(40, 70, 56) }, 0.0),
                    ("ACTIVE", theme::mix(Color32::from_rgb(40, 54, 90), theme::BLUE, busy.min(1.0)), busy),
                    ("STATUS", if on { theme::GREEN } else { Color32::from_rgb(40, 70, 56) }, 0.0),
                ];
                for (row, (name, lamp_color, glow)) in lights.into_iter().enumerate() {
                    let y = 0.7 + 1.1 * row as f32;
                    let lamp = sym.p(-3.0, y);
                    if glow > 0.02 && !style.ghost {
                        theme::glow(painter, lamp, view.zoom * (0.5 + glow), theme::BLUE, 0.3 + 0.5 * glow);
                    }
                    sym.painter.circle_filled(lamp, 0.22 * view.zoom, lamp_color);
                    if view.zoom >= 9.0 {
                        sym.label(-2.5, y, Align2::LEFT_CENTER, name, theme::medium(0.44 * view.zoom), theme::with_alpha(Color32::WHITE, 0.8));
                    }
                }
                if view.zoom >= 9.0 {
                    sym.label(-1.1, -1.6, Align2::CENTER_CENTER, "PICkit 3", theme::heading_bold(0.85 * view.zoom), Color32::WHITE);
                }
                // The arrow on the case, at pin 1.
                sym.arrow_head_in((3.0, -2.75), (1.0, 0.0), 0.55, Color32::WHITE);
            } else {
                let lamp = sym.p(-2.6, -2.4);
                if busy > 0.02 && !style.ghost {
                    theme::glow(painter, lamp, view.zoom * (0.6 + busy), theme::ORANGE, 0.3 + 0.5 * busy);
                }
                sym.painter.circle_filled(
                    lamp,
                    0.3 * view.zoom,
                    theme::mix(Color32::from_rgb(90, 60, 40), theme::ORANGE, busy.min(1.0)),
                );
                if view.zoom >= 9.0 {
                    sym.label(-1.0, 0.2, Align2::CENTER_CENTER, "mikroProg", theme::heading_bold(0.8 * view.zoom), ink);
                    sym.label(-1.0, 1.3, Align2::CENTER_CENTER, "for PIC", theme::medium(0.5 * view.zoom), ink);
                }
            }
            let small = theme::medium(0.5 * view.zoom);
            for pin in part.kind.pins() {
                let (x, y) = (pin.x as f32, pin.y as f32);
                sym.line(&[(x, y), (x1, y)]);
                if view.zoom >= 9.0 {
                    let at = sym.p(x1 - 0.3, y);
                    let from = sym.p(x, y);
                    let align = if (at.x - from.x).abs() > (at.y - from.y).abs() {
                        if at.x > from.x { Align2::LEFT_CENTER } else { Align2::RIGHT_CENTER }
                    } else if at.y > from.y {
                        Align2::CENTER_TOP
                    } else {
                        Align2::CENTER_BOTTOM
                    };
                    sym.painter.text(at, align, pin.name, small.clone(), ink);
                }
            }
        }
        PartKind::Seat { chip, row, j1, straps } => {
            // The board, as red as the one that is sold with the PICkit.
            let [x0, y0, x1, y1] = part.kind.body_rect();
            let board = if style.ghost { theme::with_alpha(theme::PANEL, 0.5) } else { Color32::from_rgb(150, 34, 40) };
            sym.panel(x0, y0, x1, y1, 0.3, board, sym.stroke);
            let print = theme::with_alpha(Color32::WHITE, 0.82);
            let gold = Color32::from_rgb(226, 190, 96);
            let cap = Color32::from_rgb(20, 20, 24);
            let lettered = view.zoom >= 9.0;
            let tiny = theme::medium(0.42 * view.zoom);
            // The header the PICkit plugs into.
            for pin in part.kind.pins() {
                let (x, y) = (pin.x as f32, pin.y as f32);
                sym.line(&[(x, y), (x0 + 0.4, y)]);
                sym.painter.circle_filled(sym.p(x0 + 0.5, y), 0.16 * view.zoom, gold);
                if lettered {
                    sym.label(x0 + 0.9, y, Align2::LEFT_CENTER, pin.name, tiny.clone(), print);
                }
            }
            // The lever socket: twenty rows of two contacts, and the lever at its head.
            let green = if style.ghost { theme::with_alpha(theme::PANEL, 0.3) } else { Color32::from_rgb(0, 138, 116) };
            sym.panel(1.9, -6.3, 7.0, 5.9, 0.25, green, thin);
            let row_y = |row: f32| -5.72 + 0.585 * (row - 1.0);
            let slot = Color32::from_rgb(8, 60, 52);
            for socket_row in 1..=20 {
                let y = row_y(socket_row as f32);
                sym.panel(2.5, y - 0.17, 3.7, y + 0.17, 0.02, slot, Stroke::NONE);
                sym.panel(5.2, y - 0.17, 6.4, y + 0.17, 0.02, slot, Stroke::NONE);
            }
            sym.line_with(&[(6.5, -6.3), (7.25, -7.0)], Stroke::new(width * 1.4, Color32::from_rgb(170, 172, 178)));
            sym.painter.circle_filled(sym.p(7.25, -7.0), 0.32 * view.zoom, green);
            // The two marks: where leg 1 of a chip goes, by how many legs it has.
            for (mark_row, words) in [(crate::doc::SEAT_ROW_LARGE, "28/40P"), (crate::doc::SEAT_ROW_SMALL, "8/14/18/20P")] {
                let y = row_y(f32::from(mark_row));
                sym.arrow_head_in((1.8, y), (1.0, 0.0), 0.42, print);
                if lettered {
                    sym.label(1.25, y, Align2::RIGHT_CENTER, words, tiny.clone(), print);
                }
            }
            // The chip in the socket, its notch towards the lever.
            if let Some((_, model)) = chip {
                let legs = model.kind().legs().len();
                let (top, bottom) = (row_y(f32::from(*row)) - 0.3, row_y(f32::from(*row) + (legs / 2) as f32 - 1.0) + 0.3);
                for leg_row in 0..legs / 2 {
                    let y = row_y(f32::from(*row) + leg_row as f32);
                    sym.panel(2.9, y - 0.09, 6.0, y + 0.09, 0.0, Color32::from_rgb(190, 192, 198), Stroke::NONE);
                }
                sym.panel(3.25, top, 5.65, bottom, 0.08, Color32::from_rgb(26, 26, 30), thin);
                sym.painter.circle_filled(sym.p(3.6, top + 0.35), 0.1 * view.zoom, Color32::from_rgb(120, 120, 128));
                if lettered {
                    let short = model.name().trim_start_matches("PIC");
                    sym.label(4.45, 0.5 * (top + bottom), Align2::CENTER_CENTER, short, theme::mono(0.36 * view.zoom), theme::with_alpha(Color32::WHITE, 0.75));
                }
            }
            // J1: three places for its cap, one under the other.
            for place in 1..=3u8 {
                let y = -6.3 + 0.62 * f32::from(place);
                for x in [-3.3f32, -2.7] {
                    sym.painter.circle_filled(sym.p(x, y), 0.13 * view.zoom, gold);
                }
                if place == *j1 {
                    sym.panel(-3.6, y - 0.26, -2.4, y + 0.26, 0.08, cap, Stroke::NONE);
                }
                if lettered {
                    sym.label(-3.9, y, Align2::RIGHT_CENTER, &format!("{place}"), theme::mono(0.36 * view.zoom), print);
                }
            }
            if lettered {
                sym.label(-2.0, -5.06, Align2::LEFT_CENTER, "J1", tiny.clone(), print);
            }
            // J2 to J7: three pins each, the cap on two of them.
            for jumper in 0..6u8 {
                let y = -3.3 + 0.9 * f32::from(jumper);
                for x in [-4.2f32, -3.6, -3.0] {
                    sym.painter.circle_filled(sym.p(x, y), 0.13 * view.zoom, gold);
                }
                let moved = straps & (1 << jumper) != 0;
                let (left, right) = if moved { (-4.5, -3.3) } else { (-3.9, -2.7) };
                sym.panel(left, y - 0.26, right, y + 0.26, 0.08, cap, Stroke::NONE);
                if lettered {
                    sym.label(-2.4, y, Align2::LEFT_CENTER, &format!("J{}", jumper + 2), tiny.clone(), print);
                }
            }
            if lettered {
                for (x, number) in [(-4.2f32, "1"), (-3.6, "2"), (-3.0, "3")] {
                    sym.label(x, 1.9, Align2::CENTER_CENTER, number, theme::mono(0.36 * view.zoom), print);
                }
                sym.label(-6.6, 5.6, Align2::LEFT_CENTER, "ICD2 / KIT2 / KIT3", tiny.clone(), theme::with_alpha(Color32::WHITE, 0.5));
            }
        }
        PartKind::Crystal { .. } => {
            sym.line(&[(-2.0, 0.0), (-0.62, 0.0)]);
            sym.line(&[(0.62, 0.0), (2.0, 0.0)]);
            sym.line(&[(-0.62, -0.7), (-0.62, 0.7)]);
            sym.line(&[(0.62, -0.7), (0.62, 0.7)]);
            sym.panel(-0.3, -0.85, 0.3, 0.85, 0.0, theme::with_alpha(color, 0.14), sym.stroke);
        }
        PartKind::Buzzer { active, .. } => {
            sym.line(&[(-2.0, 0.0), (-1.1, 0.0)]);
            sym.line(&[(1.1, 0.0), (2.0, 0.0)]);
            sym.circle(0.0, 0.0, 1.1, theme::with_alpha(theme::PANEL, 0.9));
            sym.circle(0.0, 0.0, 0.3, theme::with_alpha(color, 0.25));
            sym.plus(-1.5, -0.55);
            // An active one has its own oscillator inside: a small wave says so.
            if *active {
                let wave: Vec<(f32, f32)> = (0..=12)
                    .map(|step| {
                        let along = step as f32 / 12.0;
                        (-0.55 + 1.1 * along, 0.68 - 0.16 * (along * 2.0 * std::f32::consts::TAU).sin())
                    })
                    .collect();
                sym.line_with(&wave, thin);
            }
            // The sound it makes, as rings: the louder, the plainer.
            let loud = live.map_or(0.0, |live| live.loud);
            if loud > 0.02 && !style.ghost {
                let center = sym.p(0.0, 0.0);
                for ring in 1..=3 {
                    let radius = (1.1 + 0.48 * ring as f32) * view.zoom;
                    let alpha = (loud * (1.0 - 0.25 * ring as f32)).clamp(0.0, 1.0) * 0.8;
                    painter.circle_stroke(center, radius, Stroke::new(width * 0.8, theme::with_alpha(theme::GOLD, alpha)));
                }
            }
        }
        PartKind::Voltmeter | PartKind::Ammeter => {
            sym.line(&[(-2.0, 0.0), (-0.95, 0.0)]);
            sym.line(&[(0.95, 0.0), (2.0, 0.0)]);
            sym.circle(0.0, 0.0, 0.95, theme::with_alpha(theme::PANEL, 0.9));
            let letter = if part.kind == PartKind::Voltmeter {
                "V"
            } else {
                "A"
            };
            sym.text(0.0, 0.02, letter, 1.05, color);
            sym.plus(-1.45, -0.5);
        }
    }

    if part.burnt && !style.ghost {
        // A scorch mark: the part is destroyed.
        let center = sym.p(0.0, 0.0);
        let size = 0.42 * view.zoom;
        let mark = Stroke::new(width * 1.3, theme::RED);
        painter.line_segment(
            [center + egui::vec2(-size, -size), center + egui::vec2(size, size)],
            mark,
        );
        painter.line_segment(
            [center + egui::vec2(-size, size), center + egui::vec2(size, -size)],
            mark,
        );
    }

    if style.show_labels && !style.ghost {
        draw_labels(painter, view, part, live, style.selected, style.label);
    }
}

/// Where the picture of a display is on its part: left, top, right, bottom, in the part's
/// own grid steps. It is 128 points wide and 64 high.
pub const SCREEN: [f32; 4] = [-6.0, -1.4, 6.0, 4.6];

/// What a display shows: every lit point of its 128 by 64, as the board has drawn them.
/// `picture` has 16 bytes to a row, the leftmost point in the highest bit.
pub fn draw_screen(painter: &Painter, view: View, part: &Part, picture: &[u8], color: Color32) {
    if picture.len() < 1024 {
        return;
    }
    let [left, top, right, bottom] = SCREEN;
    let (step_x, step_y) = ((right - left) / 128.0, (bottom - top) / 64.0);
    let corner = |x: f32, y: f32| {
        let (wx, wy) = part.place(left + x * step_x, top + y * step_y);
        view.to_screen(wx, wy)
    };
    let mut mesh = egui::Mesh::default();
    for row in 0..64usize {
        let bits = &picture[row * 16..row * 16 + 16];
        let lit = |x: usize| bits[x / 8] & (0x80 >> (x % 8)) != 0;
        let mut x = 0;
        while x < 128 {
            if !lit(x) {
                x += 1;
                continue;
            }
            // A run of lit points along the row is one rectangle.
            let start = x;
            while x < 128 && lit(x) {
                x += 1;
            }
            let base = mesh.vertices.len() as u32;
            for (px, py) in [(start, row), (x, row), (x, row + 1), (start, row + 1)] {
                mesh.colored_vertex(corner(px as f32, py as f32), color);
            }
            mesh.add_triangle(base, base + 1, base + 2);
            mesh.add_triangle(base, base + 2, base + 3);
        }
    }
    if !mesh.vertices.is_empty() {
        painter.add(Shape::mesh(mesh));
    }
}

/// The colour of the points of a display: the white with some blue in it of the usual module.
pub const SCREEN_LIT: Color32 = Color32::from_rgb(186, 226, 255);

/// The reading a meter shows, taken from the live values.
pub fn meter_reading(part: &Part, live: &PartLive) -> Option<String> {
    match part.kind {
        // A meter shows all its digits whatever it reads: 9.00 V on a battery that
        // nothing is drawn from, as the one on the bench does.
        PartKind::Voltmeter => Some(format_reading(live.meter as f64, "V")),
        PartKind::Ammeter => Some(format_reading(live.meter as f64, "A")),
        _ => None,
    }
}

/// Where the name and the value of a part are written, in grid coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LabelPlace {
    pub name: (f32, f32),
    pub name_align: Align2,
    pub value: (f32, f32),
    pub value_align: Align2,
}

/// The size of the lettering next to a symbol, in points.
pub fn label_size(view: View) -> f32 {
    (view.zoom * 0.62).clamp(9.5, 15.0)
}

pub fn name_font(view: View) -> egui::FontId {
    theme::heading(label_size(view) * 1.08)
}

pub fn value_font(view: View) -> egui::FontId {
    theme::body(label_size(view) * 0.88)
}

/// The places the labels of a part may go, the best first: that is where they are written
/// when nothing is in the way. `line` is the height of a line of lettering in grid steps.
pub fn label_places(part: &Part, line: f32) -> Vec<LabelPlace> {
    // The outline of the symbol on the grid, after rotation.
    let [x0, y0, x1, y1] = part.kind.body_rect();
    let corners = [
        part.place(x0, y0),
        part.place(x1, y0),
        part.place(x0, y1),
        part.place(x1, y1),
    ];
    let min_x = corners.iter().map(|c| c.0).fold(f32::INFINITY, f32::min);
    let max_x = corners.iter().map(|c| c.0).fold(f32::NEG_INFINITY, f32::max);
    let min_y = corners.iter().map(|c| c.1).fold(f32::INFINITY, f32::min);
    let max_y = corners.iter().map(|c| c.1).fold(f32::NEG_INFINITY, f32::max);
    let (cx, cy) = (0.5 * (min_x + max_x), 0.5 * (min_y + max_y));
    let place = |name: (f32, f32), name_align, value: (f32, f32), value_align| LabelPlace {
        name,
        name_align,
        value,
        value_align,
    };
    // A leg that leaves the part upwards or downwards near its middle is in the way of
    // what is written over or under it, and so is the wire that goes on from it: the
    // lettering then begins beside that leg, and not across it.
    let beside = |down: bool| {
        part.pin_positions()
            .iter()
            .map(|pin| (pin.x as f32, pin.y as f32))
            .filter(|(x, y)| (if down { *y > max_y } else { *y < min_y }) && (x - cx).abs() < 2.0)
            .map(|(x, _)| x + 0.35)
            .fold(None, |most: Option<f32>, x| Some(most.map_or(x, |most| most.max(x))))
    };
    let above = match beside(false) {
        Some(x) => place((x, min_y - 0.12 - line), Align2::LEFT_BOTTOM, (x, min_y - 0.12), Align2::LEFT_BOTTOM),
        None => place(
            (cx, min_y - 0.12 - line),
            Align2::CENTER_BOTTOM,
            (cx, min_y - 0.12),
            Align2::CENTER_BOTTOM,
        ),
    };
    let below = match beside(true) {
        Some(x) => place((x, max_y + 0.15), Align2::LEFT_TOP, (x, max_y + 0.15 + line), Align2::LEFT_TOP),
        None => place(
            (cx, max_y + 0.15),
            Align2::CENTER_TOP,
            (cx, max_y + 0.15 + line),
            Align2::CENTER_TOP,
        ),
    };

    let two_pin = part.kind.pins().len() == 2;
    // A part with two pins lies the way its pins lie, whatever its body: a round one, a
    // lamp or a motor, is as wide as it is tall, and its names would otherwise be written
    // above it when it stands upright, across the wire that comes down to it.
    let wide = match part.pin_positions().as_slice() {
        [first, second] => (second.x - first.x).abs() >= (second.y - first.y).abs(),
        _ => (max_x - min_x) >= (max_y - min_y),
    };
    if matches!(part.kind, PartKind::Potentiometer { .. }) && wide {
        vec![below, above]
    } else if two_pin && wide {
        vec![
            place(
                (cx, min_y - 0.12),
                Align2::CENTER_BOTTOM,
                (cx, max_y + 0.12),
                Align2::CENTER_TOP,
            ),
            above,
            below,
        ]
    } else if two_pin {
        vec![
            place(
                (max_x + 0.25, cy - 0.38),
                Align2::LEFT_CENTER,
                (max_x + 0.25, cy + 0.38),
                Align2::LEFT_CENTER,
            ),
            place(
                (min_x - 0.25, cy - 0.38),
                Align2::RIGHT_CENTER,
                (min_x - 0.25, cy + 0.38),
                Align2::RIGHT_CENTER,
            ),
        ]
    } else {
        // A part with legs on both sides often has a wire leaving each of them, and
        // then neither side is clear: under it or over it, between its legs, there is
        // room. (Under it first: what a sensor or a display shows of itself is drawn
        // over it.)
        vec![
            place(
                (max_x + 0.1, min_y + 0.35),
                Align2::LEFT_CENTER,
                (max_x + 0.1, max_y - 0.35),
                Align2::LEFT_CENTER,
            ),
            place(
                (min_x - 0.1, min_y + 0.35),
                Align2::RIGHT_CENTER,
                (min_x - 0.1, max_y - 0.35),
                Align2::RIGHT_CENTER,
            ),
            below,
            above,
        ]
    }
}

/// The rectangle that lettering of the given size takes up when it is anchored at `at`:
/// min x, min y, max x, max y.
pub fn label_area(at: (f32, f32), align: Align2, size: (f32, f32)) -> [f32; 4] {
    let left = match align.x() {
        egui::Align::Min => at.0,
        egui::Align::Center => at.0 - 0.5 * size.0,
        egui::Align::Max => at.0 - size.0,
    };
    let top = match align.y() {
        egui::Align::Min => at.1,
        egui::Align::Center => at.1 - 0.5 * size.1,
        egui::Align::Max => at.1 - size.1,
    };
    [left, top, left + size.0, top + size.1]
}

fn draw_labels(
    painter: &Painter,
    view: View,
    part: &Part,
    live: Option<&PartLive>,
    selected: bool,
    place: Option<LabelPlace>,
) {
    if matches!(part.kind, PartKind::Ground | PartKind::Label { .. }) || view.zoom < 9.0 {
        return;
    }
    let name_color = if selected {
        theme::GOLD
    } else {
        theme::TEXT
    };
    let mut value = part.kind.value_text();
    if let Some(chip) = part.chip.filter(|_| part.kind.takes_chip()) {
        value = format!("{value}  {}", chip.name());
    }
    let mut value_color = theme::TEXT_DIM;
    if let Some(reading) = live.and_then(|live| meter_reading(part, live)) {
        value = reading;
        value_color = theme::GREEN;
    }
    if part.burnt {
        value = "burnt out".to_owned();
        value_color = theme::RED;
    }
    let place = place.unwrap_or_else(|| {
        let line = label_size(view) * 1.1 / view.zoom;
        label_places(part, line)[0]
    });
    painter.text(
        view.to_screen(place.name.0, place.name.1),
        place.name_align,
        &part.name,
        name_font(view),
        name_color,
    );
    if !value.is_empty() {
        painter.text(
            view.to_screen(place.value.0, place.value.1),
            place.value_align,
            value,
            value_font(view),
            value_color,
        );
    }
}
