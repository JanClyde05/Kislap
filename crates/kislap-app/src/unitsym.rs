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
        Model::Cell { cells, .. } => {
            // A long thin plate for the plus and a short thick one for the minus: one pair
            // for a cell, two with dots between them for a row of cells.
            let pairs: &[f32] = if cells > 1 { &[-0.45, 0.45] } else { &[0.0] };
            let (first, last) = (pairs[0] - 0.14, pairs[pairs.len() - 1] + 0.14);
            sym.line(&[(-2.0, 0.0), (first, 0.0)]);
            sym.line(&[(last, 0.0), (2.0, 0.0)]);
            for at in pairs {
                sym.line(&[(at - 0.14, -0.85), (at - 0.14, 0.85)]);
                sym.line_with(&[(at + 0.14, -0.45), (at + 0.14, 0.45)], thick);
            }
            if cells > 1 {
                sym.line_with(&[(-0.2, 0.0), (0.2, 0.0)], thin);
            }
            label(-0.75 + first.min(0.0), -0.7, "+");
        }
        Model::Microphone { .. } => {
            sym.line(&[(-2.0, 0.0), (-0.75, 0.0)]);
            sym.line(&[(0.75, 0.0), (2.0, 0.0)]);
            sym.circle(0.0, 0.0, 0.75, fill);
            // The plate the sound falls on: a bar that touches the circle.
            sym.line_with(&[(-0.75, -0.75), (0.75, -0.75)], thick);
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
        Model::Driver { chip } => {
            use crate::units::{Bridges, DRIVER_AWAKE, DRIVER_BRAKES, DRIVER_BRAKES_HIGH, DRIVER_DOES, DRIVER_HOT, DRIVER_ONE_WAY, DRIVER_OTHER_WAY, DRIVER_ROUND, DRIVER_SHARE};
            // A board with the name of each pin inside it. Beside the two ends of each
            // motor, an arrow from the end that is on the supply to the one on ground.
            let [x0, y0, x1, y1] = def.body();
            let board = match chip {
                _ if style.ghost => theme::with_alpha(theme::PANEL, 0.5),
                Bridges::L298N | Bridges::Mx1508 => Color32::from_rgb(112, 24, 28),
                Bridges::L293D => Color32::from_rgb(26, 27, 32),
                Bridges::Tb6612 => Color32::from_rgb(16, 44, 92),
                Bridges::Drv8833 => Color32::from_rgb(62, 30, 96),
            };
            sym.panel(x0, y0, x1, y1, 0.25, board, sym.stroke);
            for pin in def.pins() {
                let (x, y) = (pin.x as f32, pin.y as f32);
                let (edge, inward) = if x < x0 {
                    ((x0, y), (1.0, 0.0))
                } else if x > x1 {
                    ((x1, y), (-1.0, 0.0))
                } else if y < y0 {
                    ((x, y0), (0.0, 1.0))
                } else {
                    ((x, y1), (0.0, -1.0))
                };
                sym.line(&[(x, y), edge]);
                if lettered {
                    let reach = if inward.0 != 0.0 { 0.86 } else { 0.5 };
                    sym.label(edge.0 + reach * inward.0, edge.1 + reach * inward.1, Align2::CENTER_CENTER, pin.name, theme::medium(0.42 * zoom), ink);
                }
            }
            let (awake, hot) = (shown[DRIVER_AWAKE] > 0.5, shown[DRIVER_HOT] > 0.5);
            for bridge in 0..2 {
                let middle = if bridge == 0 { -2.0 } else { 2.0 };
                let (top, bottom) = (middle - 0.62, middle + 0.62);
                let does = shown[DRIVER_DOES[bridge]];
                let (share, round) = (shown[DRIVER_SHARE[bridge]], shown[DRIVER_ROUND[bridge]]);
                // Driven in pulses it is as bright as it drives of the time, and points
                // the way it drives; otherwise it shows what it does in this moment.
                let (way, lit) = if round > 0.0 {
                    (share.signum(), share.abs().clamp(0.25, 1.0))
                } else if does == DRIVER_ONE_WAY {
                    (1.0, 1.0)
                } else if does == DRIVER_OTHER_WAY {
                    (-1.0, 1.0)
                } else {
                    (0.0, 0.0)
                };
                let x = 2.15;
                if way != 0.0 {
                    let hue = theme::with_alpha(theme::GOLD, lit);
                    let (from, to) = if way > 0.0 { (top, bottom) } else { (bottom, top) };
                    sym.line_with(&[(x, from), (x, to)], Stroke::new(width * 1.3, hue));
                    sym.arrow_head_in((x, to), (0.0, to - from), 0.36, hue);
                } else if does == DRIVER_BRAKES || does == DRIVER_BRAKES_HIGH {
                    // Braked: the two ends of the motor joined, a bar across each end of the line.
                    let hue = theme::with_alpha(theme::TEXT, 0.8);
                    sym.line_with(&[(x, top), (x, bottom)], Stroke::new(width * 1.3, hue));
                    for y in [top, bottom] {
                        sym.line_with(&[(x - 0.26, y), (x + 0.26, y)], Stroke::new(width * 1.3, hue));
                    }
                } else {
                    sym.line_with(&[(x, top), (x, bottom)], thin);
                }
            }
            // The small light of the board: on while its logic is awake.
            let lamp = sym.p(0.0, 2.9);
            if awake && !hot {
                theme::glow(sym.painter, lamp, 0.4 * zoom, theme::GREEN, 0.4);
            }
            sym.painter.circle_filled(lamp, 0.14 * zoom, if awake && !hot { theme::GREEN } else { Color32::from_rgb(20, 60, 46) });
            if lettered {
                let chip_name = def.number.split(' ').next().unwrap_or(def.number);
                sym.label(-0.3, 0.0, Align2::CENTER_CENTER, chip_name, theme::mono(0.44 * zoom), if hot { theme::ORANGE } else { theme::with_alpha(theme::TEXT, 0.6) });
            }
        }
        Model::Servo { endless, .. } => {
            use crate::units::{SERVO_ANGLE, SERVO_ASKED, SERVO_DRIVEN, SERVO_PULSES, SERVO_STOP};
            // Its case from above, with its three wires on the left, and on it the horn:
            // an arm that stands where the servo stands. At 90 degrees it points up.
            let [x0, y0, x1, y1] = def.body();
            let case = if style.ghost { theme::with_alpha(theme::PANEL, 0.5) } else { Color32::from_rgb(22, 58, 122) };
            sym.panel(x0, y0, x1, y1, 0.2, case, sym.stroke);
            for (pin, mark) in def.pins().iter().zip(["S", "+", "-"]) {
                let (x, y) = (pin.x as f32, pin.y as f32);
                sym.line(&[(x, y), (x0, y)]);
                if lettered {
                    sym.label(x0 + 0.42, y, Align2::CENTER_CENTER, mark, theme::medium(0.5 * zoom), ink);
                }
            }
            let hub = (0.75, 0.0);
            let reach = 1.15;
            // Where a pulse can send it: half a turn, from the right round over the top
            // to the left. One that turns without end has the whole round.
            let dial = Stroke::new(width * 0.6, theme::with_alpha(color, 0.3));
            if endless {
                sym.painter.circle_stroke(sym.p(hub.0, hub.1), reach * zoom, dial);
            } else {
                let arc: Vec<(f32, f32)> = (0..=24)
                    .map(|step| {
                        let angle = std::f32::consts::PI * step as f32 / 24.0;
                        (hub.0 + reach * angle.cos(), hub.1 - reach * angle.sin())
                    })
                    .collect();
                sym.line_with(&arc, dial);
            }
            let end = |degrees: f32, length: f32| {
                let angle = degrees.to_radians();
                (hub.0 + length * angle.cos(), hub.1 - length * angle.sin())
            };
            let live_now = live.is_some() && !burnt && !style.ghost;
            let stands = if live_now { shown[SERVO_ANGLE] } else { 90.0 };
            let pulses = live_now && shown[SERVO_PULSES] > 0.5;
            // Where its pulses ask it to be, as a faint mark on the dial.
            if pulses && !endless {
                let asked = shown[SERVO_ASKED].clamp(-5.0, 185.0);
                sym.line_with(&[end(asked, reach - 0.18), end(asked, reach + 0.18)], Stroke::new(width, theme::with_alpha(theme::GOLD, 0.7)));
            }
            let pushes = pulses && shown[SERVO_DRIVEN] != 0.0;
            let hue = if pushes && shown[SERVO_STOP] != 0.0 {
                theme::ORANGE
            } else if pulses {
                theme::GOLD
            } else {
                theme::with_alpha(theme::TEXT, 0.85)
            };
            sym.line_with(&[hub, end(stands, reach - 0.12)], Stroke::new(width * 2.6, hue));
            sym.circle(hub.0, hub.1, 0.3, fill);
            sym.painter.circle_filled(sym.p(hub.0, hub.1), 0.1 * zoom, hue);
            if pushes {
                let tip = end(stands, reach - 0.12);
                theme::glow(sym.painter, sym.p(tip.0, tip.1), 0.3 * zoom, hue, 0.4);
            }
        }
        Model::RelayBoard { low } => {
            use crate::units::{RELAY_BOARD_ASKED, RELAY_BOARD_LIGHT};
            // Its board, with the name of each pin inside; on it the relay as a relay is
            // drawn, small: its coil, and the arm that the coil throws from NC over to NO.
            let colour = if style.ghost { theme::with_alpha(theme::PANEL, 0.5) } else if low { Color32::from_rgb(18, 52, 110) } else { Color32::from_rgb(24, 26, 32) };
            pinned_board(sym, def, colour, lettered, ink);
            let lever = live.filter(|_| !burnt && !style.ghost).map_or(shown[0].clamp(0.0, 1.0), |live| live.lever.clamp(0.0, 1.0));
            sym.panel(-1.25, -0.5, -0.45, 0.5, 0.05, fill, sym.stroke);
            sym.line_with(&[(-1.25, 0.5), (-0.45, -0.5)], thin);
            let (pivot, reach) = ((0.35, 0.0), 0.95);
            let tip = (pivot.0 + reach, 0.62 - 1.24 * lever);
            for y in [-0.72f32, 0.72] {
                sym.circle(pivot.0 + reach + 0.08, y, 0.1, color);
            }
            sym.circle(pivot.0, pivot.1, 0.1, color);
            sym.line_with(&[pivot, tip], thick);
            sym.painter.extend(egui::Shape::dashed_line(&[sym.p(-0.45, 0.0), sym.p(0.8, 0.3 - 0.6 * lever)], thin, 0.2 * zoom, 0.14 * zoom));
            // Its light: on while the relay is, or while its input asks for it.
            let lit = shown[RELAY_BOARD_LIGHT] > 0.5 || (low && shown[RELAY_BOARD_ASKED] > 0.5);
            let lamp = sym.p(-0.85, -1.4);
            let hue = if low { theme::GREEN } else { theme::RED };
            if lit {
                theme::glow(sym.painter, lamp, 0.4 * zoom, hue, 0.4);
            }
            sym.painter.circle_filled(lamp, 0.13 * zoom, if lit { hue } else { theme::with_alpha(hue, 0.25) });
        }
        Model::FetBoard { fet } => {
            use crate::units::{Fets, FET_ON, FET_ROUND, FET_SHARE};
            // Its board, and on it a MOSFET as a switch between the lower screw on the
            // right and ground: closed, and gold, while it is on.
            let colour = if style.ghost {
                theme::with_alpha(theme::PANEL, 0.5)
            } else if fet == Fets::Irf520 {
                Color32::from_rgb(112, 24, 28)
            } else {
                Color32::from_rgb(16, 44, 92)
            };
            pinned_board(sym, def, colour, lettered, ink);
            let on = shown[FET_ON] > 0.5;
            // In pulses it is as bright as it is on of the time.
            let lit = if shown[FET_ROUND] > 0.0 { shown[FET_SHARE].clamp(0.2, 1.0) } else { f32::from(u8::from(on)) };
            let hue = if lit > 0.0 { theme::with_alpha(theme::GOLD, lit) } else { theme::with_alpha(color, 0.75) };
            // The transistor, small, in the middle of the board: its gate as a plate,
            // and beside it the channel, gold while it passes current.
            sym.line_with(&[(-1.0, 0.0), (-0.4, 0.0)], thin);
            sym.line_with(&[(-0.4, -0.5), (-0.4, 0.5)], Stroke::new(width * 1.5, theme::with_alpha(color, 0.75)));
            sym.line_with(&[(-0.12, -0.62), (-0.12, 0.62)], Stroke::new(width * 2.0, hue));
            sym.line_with(&[(-0.12, -0.4), (0.55, -0.4), (0.55, -0.85)], Stroke::new(width * 1.2, hue));
            sym.line_with(&[(-0.12, 0.4), (0.55, 0.4), (0.55, 0.85)], Stroke::new(width * 1.2, hue));
            if lit > 0.0 {
                theme::glow(sym.painter, sym.p(-0.12, 0.0), 0.5 * zoom, theme::GOLD, 0.25 * lit);
            }
            // The light of the board with the IRF520: on while its input is high.
            if fet == Fets::Irf520 {
                let lamp = sym.p(-1.45, -0.1);
                if on {
                    theme::glow(sym.painter, lamp, 0.36 * zoom, theme::RED, 0.4);
                }
                sym.painter.circle_filled(lamp, 0.11 * zoom, if on { theme::RED } else { theme::with_alpha(theme::RED, 0.25) });
            }
        }
        Model::Sinks { board } => {
            use crate::units::{sink_pins, SINKS, SINKS_ON_BOARD};
            let colour = if style.ghost {
                theme::with_alpha(theme::PANEL, 0.5)
            } else if board {
                Color32::from_rgb(16, 74, 52)
            } else {
                Color32::from_rgb(26, 27, 32)
            };
            pinned_board(sym, def, colour, lettered, ink);
            // Beside each output that passes current, a light: on its board there is one.
            let [_, _, x1, _] = def.body();
            for which in 0..if board { SINKS_ON_BOARD } else { SINKS } {
                let (_, output) = sink_pins(board, which);
                let passes = live.filter(|_| !burnt && !style.ghost).is_some_and(|live| live.amps[output] > 1e-3);
                let y = def.pins()[output].y as f32;
                let lamp = sym.p(x1 - 1.75, y);
                if passes {
                    theme::glow(sym.painter, lamp, 0.34 * zoom, theme::RED, 0.4);
                }
                if board || passes {
                    sym.painter.circle_filled(lamp, 0.11 * zoom, if passes { theme::RED } else { theme::with_alpha(theme::RED, 0.25) });
                }
            }
            if lettered {
                // On the board the name stands in a corner, clear of the two pins of its supply.
                let (name, x, y) = if board { ("ULN2003", -1.7, -2.5) } else { ("ULN2003A", -0.2, 0.0) };
                sym.label(x, y, Align2::CENTER_CENTER, name, theme::mono(0.4 * zoom), theme::with_alpha(theme::TEXT, 0.6));
            }
        }
        Model::Stepper { .. } => {
            use crate::units::{STEPPER_ANGLE, STEPPER_COILS, STEPPER_DOES, STEPPER_FALLS_BEHIND, STEPPER_LIMP};
            // Its can from the front, its five wires in the colours they have, and a hand
            // on its shaft that stands where the shaft stands.
            let centre = (1.3, 0.0);
            let wires = [Color32::from_rgb(64, 132, 236), Color32::from_rgb(240, 140, 190), Color32::from_rgb(236, 206, 64), Color32::from_rgb(240, 150, 60), Color32::from_rgb(224, 68, 60)];
            let coils = shown[STEPPER_COILS] as u8;
            for (wire, (pin, hue)) in def.pins().iter().zip(wires).enumerate() {
                let (x, y) = (pin.x as f32, pin.y as f32);
                let carries = wire < 4 && coils & (1 << wire) != 0;
                let hue = if style.ghost { theme::with_alpha(color, 0.5) } else { hue };
                sym.line_with(&[(x, y), (x + 1.0, y), (centre.0 - 1.55, 0.45 * y)], Stroke::new(width * if carries { 1.7 } else { 1.0 }, hue));
                if lettered {
                    sym.label(x + 0.55, y - 0.42, Align2::CENTER_CENTER, pin.name, theme::medium(0.38 * zoom), ink);
                }
            }
            sym.circle(centre.0, centre.1, 2.0, if style.ghost { fill } else { Color32::from_rgb(54, 58, 68) });
            sym.circle(centre.0, centre.1, 1.45, fill);
            // The four places its coils pull from, lit while they do.
            for coil in 0..4u8 {
                let angle = std::f32::consts::FRAC_PI_2 * f32::from(coil) - std::f32::consts::FRAC_PI_4;
                let at = sym.p(centre.0 + 1.72 * angle.cos(), centre.1 + 1.72 * angle.sin());
                let carries = coils & (1 << coil) != 0;
                if carries {
                    theme::glow(sym.painter, at, 0.3 * zoom, theme::GOLD, 0.35);
                }
                sym.painter.circle_filled(at, 0.11 * zoom, if carries { theme::GOLD } else { theme::with_alpha(theme::TEXT, 0.25) });
            }
            let live_now = live.is_some() && !burnt && !style.ghost;
            let angle = if live_now { shown[STEPPER_ANGLE] } else { 0.0 } - std::f32::consts::FRAC_PI_2;
            let does = shown[STEPPER_DOES];
            let hue = if !live_now || does == STEPPER_LIMP {
                theme::with_alpha(theme::TEXT, 0.85)
            } else if does == STEPPER_FALLS_BEHIND {
                theme::ORANGE
            } else {
                theme::GOLD
            };
            let tip = (centre.0 + 1.2 * angle.cos(), centre.1 + 1.2 * angle.sin());
            sym.line_with(&[centre, tip], Stroke::new(width * 2.4, hue));
            sym.painter.circle_filled(sym.p(centre.0, centre.1), 0.16 * zoom, hue);
        }
        Model::Brushless { .. } => {
            use crate::units::{BRUSHLESS_ANGLE, BRUSHLESS_NOW, BRUSHLESS_PROPELLER, PROPELLERS};
            // The circle of a motor with the sign for its three phases, its three wires on
            // the left, and across it its propeller, which stands where its shaft stands.
            let centre = (0.3, 0.0);
            for pin in def.pins() {
                let (x, y) = (pin.x as f32, pin.y as f32);
                sym.line(&[(x, y), (x + 1.0, y), (centre.0 - 1.42, 0.5 * y)]);
                if lettered {
                    sym.label(x + 0.5, y - 0.4, Align2::CENTER_CENTER, pin.name, theme::medium(0.38 * zoom), ink);
                }
            }
            let live_now = live.is_some() && !burnt && !style.ghost;
            // Which propeller is on it: as it turns, or as it is set while nothing runs.
            let set: &[f64] = match &sym.part.kind {
                crate::doc::PartKind::Unit { set, .. } => set,
                _ => &[],
            };
            let propeller = if live_now { (shown[BRUSHLESS_PROPELLER].max(0.0) as usize).min(PROPELLERS.len() - 1) } else { def.propeller(set) };
            // The disc its propeller sweeps, as large as the propeller is beside the others.
            let reach = 1.0 + 0.9 * (PROPELLERS[propeller].metres / PROPELLERS[PROPELLERS.len() - 1].metres) as f32;
            let now = if live_now { shown[BRUSHLESS_NOW] } else { 0.0 };
            let turns = now.abs() / 60.0;
            let fast = turns >= TOO_FAST_TO_SEE;
            if propeller > 0 && fast {
                // Faster than can be followed it is a disc, the brighter the faster.
                let bright = (0.08 + 0.1 * (turns / 120.0)).min(0.22);
                sym.painter.circle_filled(sym.p(centre.0, centre.1), reach * zoom, theme::with_alpha(theme::GOLD, bright));
                sym.painter.circle_stroke(sym.p(centre.0, centre.1), reach * zoom, Stroke::new(width * 0.7, theme::with_alpha(theme::GOLD, 0.55)));
            }
            sym.circle(centre.0, centre.1, 1.45, fill);
            sym.text(centre.0, centre.1 - 0.68, "M", 0.78, ink);
            if lettered {
                sym.label(centre.0, centre.1 + 0.72, Align2::CENTER_CENTER, "3~", theme::medium(0.52 * zoom), ink);
            }
            let angle = if live_now { shown[BRUSHLESS_ANGLE] } else { 0.6 };
            let hue = if turns > 0.05 { theme::GOLD } else { theme::with_alpha(theme::TEXT, 0.85) };
            if propeller > 0 && !fast {
                let (along, across) = (angle.cos(), angle.sin());
                sym.line_with(&[(centre.0 - reach * along, centre.1 - reach * across), (centre.0 + reach * along, centre.1 + reach * across)], Stroke::new(width * 2.6, hue));
            } else if propeller == 0 && turns > 0.05 {
                // No propeller: a mark on its bell, or a ring when it is too fast to follow.
                if fast {
                    sym.painter.circle_stroke(sym.p(centre.0, centre.1), 1.2 * zoom, Stroke::new(0.14 * zoom, theme::with_alpha(theme::GOLD, 0.5)));
                } else {
                    sym.painter.circle_filled(sym.p(centre.0 + 1.2 * angle.cos(), centre.1 + 1.2 * angle.sin()), 0.12 * zoom, theme::GOLD);
                }
            }
            sym.painter.circle_filled(sym.p(centre.0, centre.1), 0.13 * zoom, hue);
        }
        Model::Radio { chip } => {
            use crate::units::{Radios, RADIO_DOES, RADIO_LISTENS, RADIO_SENDS};
            // Its board with the name of each pin inside, and an antenna on it: waves
            // leave it in gold while it sends, and are about it in green while it listens.
            let lora = chip == Radios::Ra02;
            let colour = if style.ghost {
                theme::with_alpha(theme::PANEL, 0.5)
            } else if lora {
                Color32::from_rgb(16, 44, 92)
            } else {
                Color32::from_rgb(20, 22, 26)
            };
            pinned_board(sym, def, colour, lettered, ink);
            let (x, foot, tip) = (0.2, 0.75, -0.55);
            sym.line(&[(x, foot), (x, tip - 0.7)]);
            sym.line(&[(x - 0.6, tip - 0.7), (x, tip), (x + 0.6, tip - 0.7)]);
            let does = shown[RADIO_DOES];
            let alive = live.is_some() && !burnt && !style.ghost;
            if alive && (does == RADIO_SENDS || does == RADIO_LISTENS) {
                let hue = if does == RADIO_SENDS { theme::GOLD } else { theme::GREEN };
                let centre = (x, tip - 0.35);
                for (radius, alpha) in [(0.95f32, 0.95), (1.35, 0.5)] {
                    for side in [-1.0f32, 1.0] {
                        let points: Vec<(f32, f32)> = (0..=8)
                            .map(|step| {
                                let angle = (-32.0 + 8.0 * step as f32).to_radians();
                                (centre.0 + side * radius * angle.cos(), centre.1 + radius * angle.sin())
                            })
                            .collect();
                        sym.line_with(&points, Stroke::new(width, theme::with_alpha(hue, alpha)));
                    }
                }
            }
            if lettered {
                let name = if lora { "LoRa 433" } else if chip == Radios::Nrf24Pa { "nRF24 PA" } else { "nRF24" };
                sym.label(0.2, 1.45, Align2::CENTER_CENTER, name, theme::mono(0.38 * zoom), theme::with_alpha(theme::TEXT, 0.7));
            }
        }
        Model::Esc { .. } => {
            use crate::units::{ESC_ARMED, ESC_ARMS, ESC_DOES, ESC_DRIVE, ESC_DRIVES, ESC_HOT, ESC_LIMIT, ESC_NOT_ZERO, ESC_NO_PULSES, ESC_OFF, ESC_LOST, ESC_WEAK};
            // Its board in its yellow sleeve, with the name of each wire inside; on it a
            // bar that fills with the throttle, and a light that says what it waits for.
            let colour = if style.ghost { theme::with_alpha(theme::PANEL, 0.5) } else { Color32::from_rgb(120, 96, 18) };
            pinned_board(sym, def, colour, lettered, ink);
            let does = shown[ESC_DOES];
            let (drive, hot) = (shown[ESC_DRIVE].clamp(0.0, 1.0), shown[ESC_HOT] > 0.5);
            let low = does == ESC_DRIVES && shown[ESC_LIMIT] < 0.995;
            // The bar: from nothing at the bottom to all of the battery at the top.
            let (x, bottom, top) = (0.9, 1.5, -1.5);
            sym.line_with(&[(x, bottom), (x, top)], Stroke::new(width * 3.0, theme::with_alpha(theme::TEXT, 0.16)));
            if does == ESC_DRIVES && drive > 0.0 && !hot {
                let hue = if low { theme::ORANGE } else { theme::GOLD };
                sym.line_with(&[(x, bottom), (x, bottom + (top - bottom) * drive)], Stroke::new(width * 3.0, hue));
            }
            // Its light: green once it is armed, gold while it drives, orange for what
            // keeps it from either, dark without a battery.
            let lamp = sym.p(-0.9, -1.9);
            let hue = if hot || low || does == ESC_NOT_ZERO || does == ESC_LOST || does == ESC_WEAK {
                Some(theme::ORANGE)
            } else if does == ESC_DRIVES {
                Some(theme::GOLD)
            } else if does == ESC_ARMED {
                Some(theme::GREEN)
            } else if does == ESC_OFF {
                None
            } else if does == ESC_NO_PULSES || does == ESC_ARMS {
                Some(theme::with_alpha(theme::GREEN, 0.45))
            } else {
                Some(theme::with_alpha(theme::TEXT, 0.6))
            };
            if let Some(hue) = hue.filter(|_| live.is_some() && !burnt && !style.ghost) {
                theme::glow(sym.painter, lamp, 0.4 * zoom, hue, 0.4);
                sym.painter.circle_filled(lamp, 0.14 * zoom, hue);
            } else {
                sym.painter.circle_filled(lamp, 0.14 * zoom, Color32::from_rgb(46, 40, 16));
            }
            if lettered {
                sym.label(-0.55, 0.0, Align2::CENTER_CENTER, "ESC", theme::mono(0.46 * zoom), if hot { theme::ORANGE } else { theme::with_alpha(theme::TEXT, 0.75) });
                let amps = def.number.split(' ').next().unwrap_or(def.number);
                sym.label(-0.55, 0.7, Align2::CENTER_CENTER, amps, theme::mono(0.36 * zoom), theme::with_alpha(theme::TEXT, 0.55));
            }
        }
    }
}

/// A small board with what it is joined by: a line from each pin to the edge of the board,
/// and the name of the pin inside the edge.
fn pinned_board(sym: &Sym, def: &UnitDef, colour: Color32, lettered: bool, ink: Color32) {
    let [x0, y0, x1, y1] = def.body();
    sym.panel(x0, y0, x1, y1, 0.25, colour, sym.stroke);
    for pin in def.pins() {
        let (x, y) = (pin.x as f32, pin.y as f32);
        let (edge, inward) = if x < x0 {
            ((x0, y), (1.0, 0.0))
        } else if x > x1 {
            ((x1, y), (-1.0, 0.0))
        } else if y < y0 {
            ((x, y0), (0.0, 1.0))
        } else {
            ((x, y1), (0.0, -1.0))
        };
        sym.line(&[(x, y), edge]);
        if lettered {
            // A name stands inside the edge its pin is on, as far in as it is long.
            let reach = if inward.0 != 0.0 { 0.3 + 0.17 * pin.name.chars().count() as f32 } else { 0.5 };
            sym.label(
                edge.0 + reach * inward.0,
                edge.1 + reach * inward.1,
                Align2::CENTER_CENTER,
                pin.name,
                theme::medium(0.42 * sym.view.zoom),
                ink,
            );
        }
    }
}

/// A shaft that turns more often than this in a second is not seen turning: turns a second.
pub(crate) const TOO_FAST_TO_SEE: f32 = 6.0;
