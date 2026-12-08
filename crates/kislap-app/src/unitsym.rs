//! The symbols of the parts of `units.rs`, each in its own coordinates, with its pins where
//! the catalogue has them.

use crate::symbols::{PartLive, PartStyle, Sym};
use crate::theme;
use crate::units::{Family, Model, UnitDef};
use egui::{Align2, Color32, Stroke};

/// Draws one unit. `live` is `None` while nothing is simulated.
pub(crate) fn draw(sym: &Sym, def: &UnitDef, style: PartStyle, live: Option<&PartLive>, burnt: bool) {
    let color = sym.stroke.color;
    let width = sym.stroke.width;
    let zoom = sym.view.zoom;
    let thin = Stroke::new(width * 0.6, theme::with_alpha(color, 0.55));
    let thick = Stroke::new(width * 1.9, color);
    let fill = theme::with_alpha(theme::PANEL, 0.9);
    let lettered = zoom >= 9.0;
    let small = theme::medium(0.5 * zoom);
    let ink = theme::with_alpha(theme::TEXT, 0.9);
    let shown = live.filter(|_| !burnt && !style.ghost).map(|live| live.unit).unwrap_or_default();
    let glow = live.filter(|_| !burnt && !style.ghost).map_or(0.0, |live| live.glow);
    let label = |x: f32, y: f32, text: &str| {
        if lettered {
            sym.label(x, y, Align2::CENTER_CENTER, text, small.clone(), ink);
        }
    };
    match def.model {
        Model::Regulator { enable, adjustable, .. } => {
            let [x0, y0, x1, y1] = def.body();
            sym.panel(x0, y0, x1, y1, 0.16, fill, sym.stroke);
            sym.line(&[(-3.0, 0.0), (x0, 0.0)]);
            sym.line(&[(x1, 0.0), (3.0, 0.0)]);
            sym.line(&[(0.0, y1), (0.0, 2.0)]);
            label(-1.35, 0.0, "IN");
            label(1.2, 0.0, "OUT");
            label(0.0, 0.92, if adjustable { "ADJ" } else { "GND" });
            if enable {
                sym.line(&[(-3.0, 1.0), (x0, 1.0)]);
                label(-1.35, 0.95, "EN");
            }
            if lettered {
                // Its number on its case; in orange while it has shut itself down.
                let shut = shown[7] > 0.5;
                sym.label(
                    0.0,
                    -0.62,
                    Align2::CENTER_CENTER,
                    def.number,
                    theme::mono(0.46 * zoom),
                    if shut { theme::ORANGE } else { theme::TEXT_FAINT },
                );
            }
        }
        Model::Comparator { open, .. } => {
            sym.polygon(&[(-2.0, -1.8), (-2.0, 1.8), (2.0, 0.0)], fill);
            sym.line(&[(-3.0, -1.0), (-2.0, -1.0)]);
            sym.line(&[(-3.0, 1.0), (-2.0, 1.0)]);
            sym.line(&[(2.0, 0.0), (3.0, 0.0)]);
            sym.line(&[(0.0, -2.0), (0.0, -0.9)]);
            sym.line(&[(0.0, 2.0), (0.0, 0.9)]);
            let solid = Stroke::new(width * 0.8, color);
            sym.line_with(&[(-1.7, -1.0), (-1.26, -1.0)], solid);
            sym.plus(-1.48, 1.0);
            // The step that says it decides, and does not amplify.
            sym.line_with(&[(-0.75, 0.3), (-0.2, 0.3), (-0.2, -0.3), (0.35, -0.3)], solid);
            if open {
                // The mark of an open collector: a diamond with a bar under it.
                sym.line_with(&[(1.0, -0.95), (1.25, -1.2), (1.5, -0.95), (1.25, -0.7), (1.0, -0.95)], thin);
                sym.line_with(&[(1.0, -0.6), (1.5, -0.6)], thin);
            }
        }
        Model::Bridge { .. } => {
            // A square on its corner, a diode on each side, all four pointing towards plus.
            let corners = [(-2.0, 0.0), (0.0, -2.0), (2.0, 0.0), (0.0, 2.0)];
            sym.line(&[corners[0], corners[1], corners[2], corners[3], corners[0]]);
            sym.line(&[(-3.0, 0.0), (-2.0, 0.0)]);
            sym.line(&[(2.0, 0.0), (3.0, 0.0)]);
            sym.line(&[(0.0, -3.0), (0.0, -2.0)]);
            sym.line(&[(0.0, 2.0), (0.0, 3.0)]);
            // Each diode sits at the middle of a side, pointing from its start to its end.
            for (from, to) in [(corners[0], corners[1]), (corners[2], corners[1]), (corners[3], corners[0]), (corners[3], corners[2])] {
                let (mx, my) = (0.5 * (from.0 + to.0), 0.5 * (from.1 + to.1));
                let (dx, dy) = (to.0 - from.0, to.1 - from.1);
                let length = (dx * dx + dy * dy).sqrt();
                let (ux, uy) = (dx / length, dy / length);
                let (nx, ny) = (-uy, ux);
                let (back, tip, half) = (0.32, 0.32, 0.36);
                sym.polygon(
                    &[
                        (mx - ux * back + nx * half, my - uy * back + ny * half),
                        (mx - ux * back - nx * half, my - uy * back - ny * half),
                        (mx + ux * tip, my + uy * tip),
                    ],
                    theme::with_alpha(color, 0.14),
                );
                sym.line(&[
                    (mx + ux * tip + nx * half, my + uy * tip + ny * half),
                    (mx + ux * tip - nx * half, my + uy * tip - ny * half),
                ]);
            }
            sym.plus(0.55, -2.45);
            sym.line_with(&[(0.35, 2.5), (0.8, 2.5)], Stroke::new(width * 0.8, color));
            if lettered {
                sym.label(-2.45, -0.55, Align2::CENTER_CENTER, "~", theme::medium(0.62 * zoom), ink);
                sym.label(2.45, -0.55, Align2::CENTER_CENTER, "~", theme::medium(0.62 * zoom), ink);
            }
        }
        Model::Relay { .. } => {
            let [x0, y0, x1, y1] = def.body();
            sym.panel(x0, y0, x1, y1, 0.16, theme::with_alpha(theme::PANEL, 0.55), thin);
            // The coil: a box with a line across, between its two legs.
            sym.line(&[(-3.0, -1.0), (-1.5, -1.0), (-1.5, -0.55)]);
            sym.line(&[(-3.0, 1.0), (-1.5, 1.0), (-1.5, 0.55)]);
            sym.panel(-2.0, -0.55, -1.0, 0.55, 0.05, fill, sym.stroke);
            sym.line_with(&[(-2.0, 0.55), (-1.0, -0.55)], thin);
            // The contact: its arm turns about the end of COM, from NC up to NO.
            let pull = shown[0].clamp(0.0, 1.0);
            let lever = live.filter(|_| !burnt && !style.ghost).map_or(pull, |live| live.lever.clamp(0.0, 1.0));
            sym.line(&[(0.0, 3.0), (0.0, 0.0), (0.4, 0.0)]);
            sym.line(&[(3.0, -1.0), (1.95, -1.0)]);
            sym.line(&[(3.0, 1.0), (1.95, 1.0)]);
            for y in [-1.0f32, 1.0] {
                sym.circle(1.85, y, 0.13, color);
            }
            sym.circle(0.4, 0.0, 0.13, color);
            let tip_y = 0.82 - 1.64 * lever;
            sym.line_with(&[(0.4, 0.0), (1.8, tip_y)], thick);
            // What joins the coil to the arm: it is the coil that moves it.
            sym.painter.extend(egui::Shape::dashed_line(
                &[sym.p(-1.0, 0.0), sym.p(0.95, 0.4 - 0.8 * lever)],
                thin,
                0.22 * zoom,
                0.16 * zoom,
            ));
            if lettered {
                let tiny = theme::medium(0.42 * zoom);
                sym.label(1.3, -1.5, Align2::CENTER_CENTER, "NO", tiny.clone(), ink);
                sym.label(1.3, 1.55, Align2::CENTER_CENTER, "NC", tiny.clone(), ink);
                sym.label(-0.75, 1.7, Align2::CENTER_CENTER, "COM", tiny, ink);
            }
        }
        Model::Transformer { tapped, .. } => {
            // Two coils, upright, with the iron between them.
            let coil = |x: f32, toward: f32| {
                for bump in 0..4 {
                    let cy = -1.5 + bump as f32;
                    let (start, end) = if toward > 0.0 { (-90.0, 90.0) } else { (90.0, 270.0) };
                    sym.arc(x, cy, 0.5, start, end);
                }
            };
            sym.line(&[(-3.0, -2.0), (-1.0, -2.0)]);
            sym.line(&[(-3.0, 2.0), (-1.0, 2.0)]);
            sym.line(&[(3.0, -2.0), (1.0, -2.0)]);
            sym.line(&[(3.0, 2.0), (1.0, 2.0)]);
            coil(-1.0, 1.0);
            coil(1.0, -1.0);
            for x in [-0.14f32, 0.14] {
                sym.line_with(&[(x, -2.2), (x, 2.2)], Stroke::new(width * 0.8, color));
            }
            if tapped {
                sym.line(&[(3.0, 0.0), (1.0, 0.0)]);
            }
            // The dots that say which ends rise together.
            sym.circle(-1.75, -1.55, 0.09, color);
            sym.circle(1.75, -1.55, 0.09, color);
        }
        Model::Jfet { n_channel, .. } => {
            sym.painter.circle_stroke(sym.p(0.3, 0.0), 1.45 * zoom, thin);
            // The channel, a bar; the gate comes to its middle with an arrow that points
            // in for an N-channel one and out for a P-channel one.
            sym.line_with(&[(-0.28, -0.9), (-0.28, 0.9)], thick);
            sym.line(&[(-2.0, 0.0), (-0.28, 0.0)]);
            sym.line(&[(-0.28, -0.65), (1.0, -0.65), (1.0, -2.0)]);
            sym.line(&[(-0.28, 0.65), (1.0, 0.65), (1.0, 2.0)]);
            if n_channel {
                sym.arrow_head((-0.34, 0.0), (1.0, 0.0), 0.42);
            } else {
                sym.arrow_head((-1.1, 0.0), (-1.0, 0.0), 0.42);
            }
        }
        Model::Darlington { npn, .. } => {
            // A transistor, with a second bar for the one that feeds it.
            sym.painter.circle_stroke(sym.p(0.3, 0.0), 1.45 * zoom, thin);
            sym.line(&[(-2.0, 0.0), (-0.7, 0.0)]);
            sym.line_with(&[(-0.7, -0.5), (-0.7, 0.5)], thick);
            sym.line(&[(-0.7, 0.25), (-0.1, 0.5)]);
            sym.line_with(&[(-0.1, -0.85), (-0.1, 0.85)], thick);
            sym.line(&[(-0.1, -0.4), (1.0, -1.15), (1.0, -2.0)]);
            sym.line(&[(-0.1, 0.4), (1.0, 1.15), (1.0, 2.0)]);
            // Their collectors are one.
            sym.line(&[(-0.7, -0.25), (0.25, -0.65)]);
            if npn {
                sym.arrow_head((0.8, 1.02), (1.4, 0.8), 0.4);
            } else {
                sym.arrow_head((0.1, -0.52), (-1.4, 0.8), 0.4);
            }
        }
        Model::Scr { .. } | Model::Triac { .. } | Model::Diac { .. } => {
            sym.line(&[(-2.0, 0.0), (-0.5, 0.0)]);
            sym.line(&[(0.5, 0.0), (2.0, 0.0)]);
            let lit = theme::mix(theme::with_alpha(color, 0.12), theme::with_alpha(theme::GOLD, 0.75), glow.clamp(0.0, 1.0));
            match def.family() {
                Family::Scr => {
                    sym.polygon(&[(-0.5, -0.6), (-0.5, 0.6), (0.5, 0.0)], lit);
                    sym.line(&[(0.5, -0.6), (0.5, 0.6)]);
                    // The gate leaves the cathode side.
                    sym.line(&[(0.5, 0.3), (1.0, 0.9), (1.0, 2.0)]);
                }
                _ => {
                    // Two triangles, one each way, between two bars.
                    sym.polygon(&[(-0.5, -0.75), (-0.5, 0.05), (0.5, -0.35)], lit);
                    sym.polygon(&[(0.5, -0.05), (0.5, 0.75), (-0.5, 0.35)], lit);
                    sym.line(&[(-0.5, -0.8), (-0.5, 0.8)]);
                    sym.line(&[(0.5, -0.8), (0.5, 0.8)]);
                    if def.family() == Family::Triac {
                        sym.line(&[(0.5, 0.5), (1.0, 1.1), (1.0, 2.0)]);
                    }
                }
            }
        }
        Model::Opto { .. } => {
            let [x0, y0, x1, y1] = def.body();
            sym.panel(x0, y0, x1, y1, 0.18, fill, thin);
            // The LED on the left.
            sym.line(&[(-3.0, -1.0), (-1.1, -1.0), (-1.1, -0.38)]);
            sym.line(&[(-1.1, 0.34), (-1.1, 1.0), (-3.0, 1.0)]);
            let lit = live.filter(|_| !burnt && !style.ghost).is_some_and(|live| live.amps[0] > 1e-4);
            let pink = Color32::from_rgb(240, 110, 170);
            sym.polygon(&[(-1.5, -0.38), (-0.7, -0.38), (-1.1, 0.34)], theme::with_alpha(pink, if lit { 0.8 } else { 0.25 }));
            sym.line(&[(-1.5, 0.34), (-0.7, 0.34)]);
            // Its light crosses to the transistor on the right.
            let ray = if lit { Stroke::new(width * 0.8, theme::with_alpha(pink, 0.9)) } else { thin };
            for y in [-0.25f32, 0.2] {
                sym.line_with(&[(-0.45, y), (0.25, y + 0.12)], ray);
                sym.arrow_head_in((0.35, y + 0.14), (1.0, 0.17), 0.24, ray.color);
            }
            sym.line(&[(3.0, -1.0), (1.3, -1.0), (1.3, -0.68), (0.85, -0.26)]);
            sym.line(&[(0.85, 0.26), (1.3, 0.68), (1.3, 1.0), (3.0, 1.0)]);
            sym.line_with(&[(0.85, -0.62), (0.85, 0.62)], thick);
            sym.arrow_head((1.28, 0.66), (0.46, 0.42), 0.3);
        }
        Model::Lamp { .. } => {
            sym.line(&[(-2.0, 0.0), (-0.85, 0.0)]);
            sym.line(&[(0.85, 0.0), (2.0, 0.0)]);
            // As bright as it is on average, which is what the application follows.
            let light = glow.clamp(0.0, 1.5);
            let warm = Color32::from_rgb(255, 196, 110);
            if light > 0.01 {
                theme::glow(sym.painter, sym.p(0.0, 0.0), zoom * (1.2 + 2.4 * light.min(1.2)), warm, (0.25 + 0.6 * light).min(0.9));
            }
            sym.circle(0.0, 0.0, 0.85, theme::mix(fill, warm, light.min(1.0)));
            // The cross of a lamp.
            let reach = 0.6;
            sym.line(&[(-reach, -reach), (reach, reach)]);
            sym.line(&[(-reach, reach), (reach, -reach)]);
        }
        Model::Fuse { .. } => {
            sym.line(&[(-2.0, 0.0), (-1.1, 0.0)]);
            sym.line(&[(1.1, 0.0), (2.0, 0.0)]);
            sym.panel(-1.1, -0.38, 1.1, 0.38, 0.1, fill, sym.stroke);
            if burnt {
                // The wire, parted.
                sym.line_with(&[(-1.1, 0.0), (-0.3, 0.0)], thin);
                sym.line_with(&[(0.3, 0.0), (1.1, 0.0)], thin);
            } else {
                sym.line_with(&[(-1.1, 0.0), (1.1, 0.0)], thin);
            }
        }
        Model::Timer { .. } => {
            // A box, as schematics have it: what times it on the left, the supply above,
            // ground below, the output on the right. The name of each leg inside, and its
            // number, as it is on the chip, outside.
            let [x0, y0, x1, y1] = def.body();
            sym.panel(x0, y0, x1, y1, 0.2, fill, sym.stroke);
            let working = shown[2] > 0.5;
            for (index, pin) in def.pins().iter().enumerate() {
                let (x, y) = (pin.x as f32, pin.y as f32);
                // Where the leg meets the box, and which way is inwards from there.
                let (edge, inward) = if pin.x <= -4 {
                    ((x0, y), (1.0, 0.0))
                } else if pin.x >= 4 {
                    ((x1, y), (-1.0, 0.0))
                } else if pin.y < 0 {
                    ((x, y0), (0.0, 1.0))
                } else {
                    ((x, y1), (0.0, -1.0))
                };
                sym.line(&[(x, y), edge]);
                // Its output glows while it is high, and its discharge leg while it pulls
                // down. Where it switches faster than can be followed both do, each as much
                // as it is on of the time: what it happens to be in each frame is a flicker.
                let share = shown[crate::units::TIMER_SHARE].clamp(0.0, 1.0);
                let lit = match (working, shown[crate::units::TIMER_QUICK] > 0.5, index) {
                    (true, true, crate::units::TIMER_OUT) => share,
                    (true, true, crate::units::TIMER_DISCH) => 1.0 - share,
                    (true, false, crate::units::TIMER_OUT) => f32::from(u8::from(shown[0] > 0.5)),
                    (true, false, crate::units::TIMER_DISCH) => f32::from(u8::from(shown[1] > 0.5)),
                    _ => 0.0,
                };
                if lit > 0.02 {
                    let dot = sym.p(edge.0 + 0.3 * inward.0, edge.1 + 0.3 * inward.1);
                    let hue = if index == crate::units::TIMER_OUT { theme::GOLD } else { theme::BLUE };
                    theme::glow(sym.painter, dot, 0.45 * zoom, hue, 0.5 * lit);
                    sym.painter.circle_filled(dot, 0.15 * zoom, theme::with_alpha(hue, 0.3 + 0.7 * lit));
                }
                if lettered {
                    let sideways = inward.0 != 0.0;
                    let reach = if sideways { 1.25 } else { 0.62 };
                    let name = match pin.name {
                        "RESET" => "RST",
                        "THRES" => "THR",
                        "DISCH" => "DIS",
                        other => other,
                    };
                    sym.label(
                        edge.0 + reach * inward.0,
                        edge.1 + reach * inward.1,
                        Align2::CENTER_CENTER,
                        name,
                        theme::medium(0.48 * zoom),
                        ink,
                    );
                    let (nx, ny) = if sideways { (-0.45 * inward.0, -0.36) } else { (0.4, -0.5 * inward.1) };
                    sym.label(
                        edge.0 + nx,
                        edge.1 + ny,
                        Align2::CENTER_CENTER,
                        &format!("{}", index + 1),
                        theme::mono(0.4 * zoom),
                        theme::TEXT_FAINT,
                    );
                }
            }
            if lettered {
                sym.label(0.9, 1.6, Align2::CENTER_CENTER, def.number, theme::mono(0.46 * zoom), theme::TEXT_FAINT);
            }
        }
        Model::Motion { .. } => {
            // A box with the name of each pin inside, and in its middle the thing itself:
            // a small square that hangs the way gravity pulls it, and trembles when shaken.
            let [x0, y0, x1, y1] = def.body();
            let board = if style.ghost { theme::with_alpha(theme::PANEL, 0.5) } else { Color32::from_rgb(16, 44, 92) };
            sym.panel(x0, y0, x1, y1, 0.25, board, sym.stroke);
            let (powered, awake) = (shown[0] > 0.5, shown[1] > 0.5);
            for pin in def.pins() {
                let (x, y) = (pin.x as f32, pin.y as f32);
                let (edge, inward) = if pin.x <= -4 {
                    ((x0, y), (1.0, 0.0))
                } else if pin.x >= 4 {
                    ((x1, y), (-1.0, 0.0))
                } else if pin.y < 0 {
                    ((x, y0), (0.0, 1.0))
                } else {
                    ((x, y1), (0.0, -1.0))
                };
                sym.line(&[(x, y), edge]);
                if lettered {
                    let sideways = inward.0 != 0.0;
                    let reach = if sideways { 0.82 } else { 0.5 };
                    sym.label(edge.0 + reach * inward.0, edge.1 + reach * inward.1, Align2::CENTER_CENTER, pin.name, theme::medium(0.42 * zoom), ink);
                }
            }
            // The chip.
            sym.panel(-0.75, -0.75, 0.75, 0.75, 0.08, Color32::from_rgb(20, 20, 24), thin);
            // Which way is down: the acceleration it measures along X and Y, as an arrow
            // from its middle. Flat, it measures none along either, and there is only a dot.
            if awake {
                let (ax, ay) = (shown[2].clamp(-1.6, 1.6), shown[3].clamp(-1.6, 1.6));
                let length = (ax * ax + ay * ay).sqrt();
                let hue = theme::GOLD;
                if length > 0.06 {
                    // Gravity pulls opposite to the way the reading points.
                    let tip = (-ax * 1.5, ay * 1.5);
                    sym.line_with(&[(0.0, 0.0), tip], Stroke::new(width * 1.2, hue));
                    sym.arrow_head_in((tip.0, tip.1), (tip.0, tip.1), 0.34, hue);
                } else {
                    theme::glow(sym.painter, sym.p(0.0, 0.0), 0.5 * zoom, hue, 0.35);
                }
                sym.painter.circle_filled(sym.p(0.0, 0.0), 0.16 * zoom, hue);
            } else if powered {
                sym.painter.circle_stroke(sym.p(0.0, 0.0), 0.16 * zoom, Stroke::new(width * 0.7, theme::TEXT_FAINT));
            }
            // The light that says it has power.
            let lamp = sym.p(1.9, 2.3);
            if powered {
                theme::glow(sym.painter, lamp, 0.4 * zoom, theme::GREEN, 0.4);
            }
            sym.painter.circle_filled(lamp, 0.14 * zoom, if powered { theme::GREEN } else { Color32::from_rgb(20, 60, 46) });
            if lettered {
                sym.label(0.0, -1.55, Align2::CENTER_CENTER, "MPU-6050", theme::mono(0.4 * zoom), theme::TEXT_FAINT);
            }
        }
        Model::Motor { rpm, .. } => {
            // A circle with an M, as schematics have it, and its plus marked.
            sym.line(&[(-2.0, 0.0), (-1.0, 0.0)]);
            sym.line(&[(1.0, 0.0), (2.0, 0.0)]);
            sym.circle(0.0, 0.0, 1.0, fill);
            sym.text(0.0, 0.0, "M", 0.95, ink);
            sym.plus(-1.45, -0.45);
            // Its shaft: a mark that goes round as fast as the shaft does, clockwise with
            // the plus above the minus. Faster than can be followed it is a ring.
            let now = shown[crate::units::MOTOR_NOW];
            if now.abs() > 0.004 {
                let turns = now.abs() * rpm as f32 / 60.0;
                if turns < TOO_FAST_TO_SEE {
                    let angle = shown[crate::units::MOTOR_ANGLE];
                    let mark = sym.p(0.74 * angle.cos(), 0.74 * angle.sin());
                    theme::glow(sym.painter, mark, 0.3 * zoom, theme::GOLD, 0.4);
                    sym.painter.circle_filled(mark, 0.12 * zoom, theme::GOLD);
                } else {
                    sym.painter.circle_stroke(sym.p(0.0, 0.0), 0.74 * zoom, Stroke::new(0.16 * zoom, theme::with_alpha(theme::GOLD, 0.5)));
                }
            }
        }
    }
}

/// A shaft that turns more often than this in a second is not seen turning: turns a second.
pub(crate) const TOO_FAST_TO_SEE: f32 = 6.0;
