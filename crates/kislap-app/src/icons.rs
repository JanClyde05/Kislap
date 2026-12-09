//! Toolbar icons and the application mark, drawn as vectors.

use crate::theme;
use egui::{Color32, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Play,
    Pause,
    Restart,
    Select,
    Wire,
    Probe,
    Undo,
    Redo,
    Fit,
    Rotate,
    Mirror,
    Delete,
    Schematic,
    Bench,
    Thermal,
    New,
    Open,
    Save,
    Labels,
    Hint,
    Sliders,
    Pulse,
    Formula,
    Search,
    Left,
    Right,
    Clock,
    Folder,
    Exit,
    Speaker,
    SpeakerOff,
    Minimise,
    Windowed,
    FullScreen,
    Close,
    Cap,
    People,
    Spark,
    Check,
    Link,
    Target,
    Antenna,
    Chip,
    Book,
    Warning,
    Chart,
    Home,
    Lock,
    Cursors,
    Sweep,
    Motor,
}

/// Draws an icon inside `rect`.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let center = rect.center();
    let unit = rect.width().min(rect.height()) / 20.0;
    let at = |x: f32, y: f32| Pos2::new(center.x + x * unit, center.y + y * unit);
    let stroke = Stroke::new((1.55 * unit).max(1.2), color);
    let line = |points: &[(f32, f32)]| {
        painter.add(Shape::line(
            points.iter().map(|&(x, y)| at(x, y)).collect(),
            stroke,
        ));
    };
    let fill = |points: &[(f32, f32)]| {
        painter.add(Shape::convex_polygon(
            points.iter().map(|&(x, y)| at(x, y)).collect(),
            color,
            Stroke::NONE,
        ));
    };
    let arc = |cx: f32, cy: f32, radius: f32, start: f32, end: f32| {
        let steps = 18;
        let points: Vec<Pos2> = (0..=steps)
            .map(|step| {
                let angle = (start + (end - start) * step as f32 / steps as f32).to_radians();
                at(cx + radius * angle.cos(), cy + radius * angle.sin())
            })
            .collect();
        painter.add(Shape::line(points, stroke));
    };

    match icon {
        Icon::Play => fill(&[(-4.5, -6.5), (-4.5, 6.5), (6.5, 0.0)]),
        Icon::Pause => {
            fill(&[(-5.5, -6.0), (-1.8, -6.0), (-1.8, 6.0), (-5.5, 6.0)]);
            fill(&[(1.8, -6.0), (5.5, -6.0), (5.5, 6.0), (1.8, 6.0)]);
        }
        Icon::Restart => {
            arc(0.0, 0.5, 6.0, -60.0, 230.0);
            fill(&[(2.2, -8.4), (7.2, -4.8), (1.4, -2.4)]);
        }
        Icon::Select => {
            fill(&[(-5.0, -7.5), (-5.0, 5.5), (-1.3, 2.4), (5.5, 2.2)]);
            line(&[(-0.6, 2.0), (2.6, 8.0)]);
        }
        Icon::Wire => {
            line(&[(-7.0, 5.0), (-1.0, 5.0), (-1.0, -5.0), (7.0, -5.0)]);
            painter.circle_filled(at(-7.0, 5.0), 2.1 * unit, color);
            painter.circle_filled(at(7.0, -5.0), 2.1 * unit, color);
        }
        Icon::Probe => {
            line(&[(-7.5, 7.5), (-1.5, 1.5)]);
            fill(&[(-2.6, 0.2), (-0.2, 2.6), (6.6, -4.2), (4.2, -6.6)]);
            painter.circle_filled(at(-7.5, 7.5), 1.5 * unit, color);
        }
        Icon::Undo => {
            arc(1.0, 1.5, 5.5, -170.0, 40.0);
            fill(&[(-8.2, -1.2), (-2.6, -3.6), (-3.4, 2.6)]);
        }
        Icon::Redo => {
            arc(-1.0, 1.5, 5.5, 140.0, 350.0);
            fill(&[(8.2, -1.2), (2.6, -3.6), (3.4, 2.6)]);
        }
        Icon::Fit => {
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                line(&[(7.0 * sx, 3.0 * sy), (7.0 * sx, 7.0 * sy), (3.0 * sx, 7.0 * sy)]);
            }
            painter.circle_filled(at(0.0, 0.0), 1.7 * unit, color);
        }
        Icon::Rotate => {
            arc(0.0, 0.0, 6.0, -150.0, 110.0);
            fill(&[(-8.6, -5.4), (-2.8, -5.8), (-5.6, -0.6)]);
        }
        Icon::Mirror => {
            line(&[(0.0, -8.0), (0.0, 8.0)]);
            fill(&[(-2.5, -5.0), (-2.5, 5.0), (-8.0, 0.0)]);
            line(&[(2.5, -5.0), (8.0, 0.0), (2.5, 5.0), (2.5, -5.0)]);
        }
        Icon::Delete => {
            line(&[(-6.5, -4.5), (6.5, -4.5)]);
            line(&[(-2.5, -4.5), (-2.5, -7.0), (2.5, -7.0), (2.5, -4.5)]);
            line(&[(-5.0, -4.5), (-4.0, 7.5), (4.0, 7.5), (5.0, -4.5)]);
            line(&[(-1.6, -1.2), (-1.6, 4.4)]);
            line(&[(1.6, -1.2), (1.6, 4.4)]);
        }
        Icon::Schematic => {
            line(&[
                (-8.5, 0.0),
                (-5.0, 0.0),
                (-3.8, -3.6),
                (-1.3, 3.6),
                (1.3, -3.6),
                (3.8, 3.6),
                (5.0, 0.0),
                (8.5, 0.0),
            ]);
        }
        Icon::Bench => {
            // A cube seen from a corner.
            line(&[
                (0.0, -8.0),
                (7.0, -4.0),
                (7.0, 4.0),
                (0.0, 8.0),
                (-7.0, 4.0),
                (-7.0, -4.0),
                (0.0, -8.0),
            ]);
            line(&[(-7.0, -4.0), (0.0, 0.0), (7.0, -4.0)]);
            line(&[(0.0, 0.0), (0.0, 8.0)]);
        }
        Icon::Thermal => {
            // A flame.
            line(&[
                (0.0, -8.5),
                (4.6, -2.0),
                (6.0, 2.6),
                (4.2, 6.6),
                (0.0, 8.2),
                (-4.2, 6.6),
                (-6.0, 2.6),
                (-3.4, -1.6),
                (-1.6, 0.8),
                (0.0, -8.5),
            ]);
            line(&[(0.0, 2.2), (2.0, 4.8), (0.0, 6.4), (-2.0, 4.8), (0.0, 2.2)]);
        }
        Icon::New => {
            line(&[
                (-5.0, -8.0),
                (2.0, -8.0),
                (6.0, -4.0),
                (6.0, 8.0),
                (-5.0, 8.0),
                (-5.0, -8.0),
            ]);
            line(&[(2.0, -8.0), (2.0, -4.0), (6.0, -4.0)]);
        }
        Icon::Open => {
            line(&[
                (-8.0, 6.5),
                (-8.0, -6.0),
                (-3.0, -6.0),
                (-1.0, -3.5),
                (6.5, -3.5),
                (6.5, -0.5),
            ]);
            line(&[(-8.0, 6.5), (-5.0, -0.5), (8.5, -0.5), (5.5, 6.5), (-8.0, 6.5)]);
        }
        Icon::Save => {
            line(&[
                (-7.5, -7.5),
                (4.5, -7.5),
                (7.5, -4.5),
                (7.5, 7.5),
                (-7.5, 7.5),
                (-7.5, -7.5),
            ]);
            line(&[(-4.0, -7.5), (-4.0, -2.5), (3.0, -2.5), (3.0, -7.5)]);
            line(&[(-4.0, 7.5), (-4.0, 1.5), (4.0, 1.5), (4.0, 7.5)]);
        }
        Icon::Labels => {
            line(&[(-7.0, -6.0), (7.0, -6.0)]);
            line(&[(0.0, -6.0), (0.0, 7.0)]);
            line(&[(-3.0, 7.0), (3.0, 7.0)]);
        }
        Icon::Hint => {
            // A light bulb.
            arc(0.0, -2.0, 5.6, 140.0, 400.0);
            line(&[(-3.6, 2.2), (-2.4, 5.0), (2.4, 5.0), (3.6, 2.2)]);
            line(&[(-2.0, 8.0), (2.0, 8.0)]);
        }
        Icon::Sliders => {
            line(&[(-8.0, -5.0), (8.0, -5.0)]);
            line(&[(-8.0, 5.0), (8.0, 5.0)]);
            painter.circle_filled(at(-2.5, -5.0), 2.6 * unit, color);
            painter.circle_filled(at(3.5, 5.0), 2.6 * unit, color);
        }
        Icon::Pulse => {
            line(&[
                (-8.5, 1.0),
                (-4.5, 1.0),
                (-2.5, -6.0),
                (1.0, 7.0),
                (3.2, 1.0),
                (8.5, 1.0),
            ]);
        }
        Icon::Formula => {
            // A fraction: something over something.
            line(&[(-7.0, 0.0), (7.0, 0.0)]);
            painter.circle_filled(at(0.0, -5.2), 2.2 * unit, color);
            painter.circle_filled(at(-3.0, 5.2), 2.2 * unit, color);
            painter.circle_filled(at(3.0, 5.2), 2.2 * unit, color);
        }
        Icon::Search => {
            arc(-1.5, -1.5, 5.4, 0.0, 360.0);
            line(&[(2.6, 2.6), (7.8, 7.8)]);
        }
        Icon::Left => line(&[(3.0, -6.5), (-3.5, 0.0), (3.0, 6.5)]),
        Icon::Right => line(&[(-3.0, -6.5), (3.5, 0.0), (-3.0, 6.5)]),
        Icon::Clock => {
            arc(0.0, 0.0, 7.6, 0.0, 360.0);
            line(&[(0.0, -4.4), (0.0, 0.0), (3.4, 2.0)]);
        }
        Icon::Folder => {
            line(&[
                (-8.0, 6.5),
                (-8.0, -6.0),
                (-3.0, -6.0),
                (-1.0, -3.5),
                (8.0, -3.5),
                (8.0, 6.5),
                (-8.0, 6.5),
            ]);
        }
        Icon::Exit => {
            // A door, and the way out of it.
            line(&[(1.0, -7.5), (-7.0, -7.5), (-7.0, 7.5), (1.0, 7.5)]);
            line(&[(-2.0, 0.0), (8.0, 0.0)]);
            line(&[(4.5, -3.5), (8.0, 0.0), (4.5, 3.5)]);
        }
        Icon::Speaker | Icon::SpeakerOff => {
            fill(&[(-8.0, -2.6), (-4.6, -2.6), (-4.6, 2.6), (-8.0, 2.6)]);
            fill(&[(-4.6, -2.6), (0.4, -7.0), (0.4, 7.0), (-4.6, 2.6)]);
            if icon == Icon::Speaker {
                arc(0.6, 0.0, 4.2, -48.0, 48.0);
                arc(0.6, 0.0, 7.8, -42.0, 42.0);
            } else {
                line(&[(3.4, -3.4), (8.4, 3.4)]);
                line(&[(8.4, -3.4), (3.4, 3.4)]);
            }
        }
        Icon::Minimise => line(&[(-6.5, 4.5), (6.5, 4.5)]),
        Icon::Windowed => {
            line(&[(-6.5, -3.0), (3.0, -3.0), (3.0, 6.5), (-6.5, 6.5), (-6.5, -3.0)]);
            line(&[(-3.0, -3.0), (-3.0, -6.5), (6.5, -6.5), (6.5, 3.0), (3.0, 3.0)]);
        }
        Icon::FullScreen => {
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                line(&[(7.0 * sx, 2.5 * sy), (7.0 * sx, 7.0 * sy), (2.5 * sx, 7.0 * sy)]);
            }
        }
        Icon::Close => {
            line(&[(-6.0, -6.0), (6.0, 6.0)]);
            line(&[(6.0, -6.0), (-6.0, 6.0)]);
        }
        Icon::Cap => {
            // A graduate's cap.
            line(&[(-9.0, -2.0), (0.0, -6.5), (9.0, -2.0), (0.0, 2.5), (-9.0, -2.0)]);
            line(&[(-5.0, 0.4), (-5.0, 4.6), (0.0, 7.0), (5.0, 4.6), (5.0, 0.4)]);
            line(&[(9.0, -2.0), (9.0, 4.0)]);
        }
        Icon::People => {
            arc(-3.2, -3.6, 3.0, 0.0, 360.0);
            arc(-3.2, 8.2, 6.0, 200.0, 340.0);
            arc(4.6, -2.6, 2.4, 0.0, 360.0);
            arc(4.6, 8.0, 4.8, 215.0, 335.0);
        }
        Icon::Spark => {
            // A four-pointed glint.
            fill(&[(0.0, -9.0), (2.0, -2.0), (0.0, 0.0), (-2.0, -2.0)]);
            fill(&[(0.0, 9.0), (2.0, 2.0), (0.0, 0.0), (-2.0, 2.0)]);
            fill(&[(-9.0, 0.0), (-2.0, -2.0), (0.0, 0.0), (-2.0, 2.0)]);
            fill(&[(9.0, 0.0), (2.0, -2.0), (0.0, 0.0), (2.0, 2.0)]);
        }
        Icon::Check => line(&[(-6.5, 0.5), (-2.0, 5.0), (7.0, -5.0)]),
        Icon::Cursors => {
            // Two lines across a screen, and the span between them.
            line(&[(-6.0, -8.0), (-6.0, 8.0)]);
            line(&[(6.0, -8.0), (6.0, 8.0)]);
            line(&[(-3.2, 0.0), (3.2, 0.0)]);
            line(&[(-1.4, -2.2), (-3.4, 0.0), (-1.4, 2.2)]);
            line(&[(1.4, -2.2), (3.4, 0.0), (1.4, 2.2)]);
        }
        Icon::Sweep => {
            // What a filter lets through, frequency by frequency: flat, then falling.
            line(&[(-8.5, -4.0), (-1.5, -4.0), (1.5, -2.6), (8.0, 7.0)]);
            line(&[(-8.5, 8.5), (8.5, 8.5)]);
        }
        Icon::Motor => {
            // A motor as schematics have it, a circle between its two wires, and the
            // arrow that says it turns.
            arc(0.0, 1.0, 5.6, 0.0, 360.0);
            line(&[(-9.5, 1.0), (-5.6, 1.0)]);
            line(&[(5.6, 1.0), (9.5, 1.0)]);
            arc(0.0, 1.0, 8.6, 215.0, 325.0);
            line(&[(4.2, -8.0), (7.3, -4.2), (2.6, -3.6)]);
        }
        Icon::Link => {
            // An arrow leaving a box: this opens somewhere else.
            line(&[(-1.0, -6.5), (-6.5, -6.5), (-6.5, 6.5), (6.5, 6.5), (6.5, 1.0)]);
            line(&[(0.0, 0.0), (7.5, -7.5)]);
            line(&[(2.0, -7.5), (7.5, -7.5), (7.5, -2.0)]);
        }
        Icon::Target => {
            arc(0.0, 0.0, 8.0, 0.0, 360.0);
            arc(0.0, 0.0, 4.2, 0.0, 360.0);
            painter.circle_filled(at(0.0, 0.0), 1.5 * unit, color);
        }
        Icon::Antenna => {
            line(&[(0.0, 8.5), (0.0, -1.5)]);
            line(&[(-6.0, -8.0), (0.0, -1.5), (6.0, -8.0)]);
            line(&[(0.0, -8.5), (0.0, -1.5)]);
            line(&[(-4.0, 8.5), (4.0, 8.5)]);
        }
        Icon::Chip => {
            line(&[(-5.0, -5.0), (5.0, -5.0), (5.0, 5.0), (-5.0, 5.0), (-5.0, -5.0)]);
            for offset in [-2.5, 2.5] {
                line(&[(offset, -5.0), (offset, -8.5)]);
                line(&[(offset, 5.0), (offset, 8.5)]);
                line(&[(-5.0, offset), (-8.5, offset)]);
                line(&[(5.0, offset), (8.5, offset)]);
            }
        }
        Icon::Book => {
            line(&[(0.0, -5.5), (-8.0, -7.0), (-8.0, 5.5), (0.0, 7.0), (8.0, 5.5), (8.0, -7.0), (0.0, -5.5)]);
            line(&[(0.0, -5.5), (0.0, 7.0)]);
        }
        Icon::Warning => {
            line(&[(0.0, -8.0), (8.5, 7.0), (-8.5, 7.0), (0.0, -8.0)]);
            line(&[(0.0, -2.5), (0.0, 2.2)]);
            painter.circle_filled(at(0.0, 4.6), 0.9 * unit, color);
        }
        Icon::Chart => {
            // A Smith chart: its rim, its middle line and the circle of one.
            arc(0.0, 0.0, 8.5, 0.0, 360.0);
            arc(4.25, 0.0, 4.25, 0.0, 360.0);
            line(&[(-8.5, 0.0), (8.5, 0.0)]);
        }
        Icon::Home => {
            // A house: its roof, its walls and its door.
            line(&[(-8.5, -0.5), (0.0, -8.0), (8.5, -0.5)]);
            line(&[(-6.0, -2.5), (-6.0, 7.5), (6.0, 7.5), (6.0, -2.5)]);
            line(&[(-1.8, 7.5), (-1.8, 2.5), (1.8, 2.5), (1.8, 7.5)]);
        }
        Icon::Lock => {
            // A padlock: its body, and the bow over it.
            fill(&[(-6.0, -0.5), (6.0, -0.5), (6.0, 8.0), (-6.0, 8.0)]);
            arc(0.0, -1.0, 3.9, 180.0, 360.0);
            line(&[(-3.9, -1.0), (-3.9, 0.0)]);
            line(&[(3.9, -1.0), (3.9, 0.0)]);
        }
    }
}

/// How far a button is pressed in, from 0 to 1, eased so that the press is felt and not seen.
fn press(ui: &Ui, response: &Response) -> f32 {
    ui.ctx().animate_bool_with_time(
        response.id.with("press"),
        response.is_pointer_button_down_on(),
        0.08,
    )
}

/// The surface of a button: nothing until the pointer is on it, a step lighter when chosen.
fn surface(ui: &Ui, response: &Response, rect: Rect, selected: bool, radius: f32) -> (Rect, f32) {
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let rect = rect.shrink(rect.height() * 0.035 * press(ui, response));
    let fill = if selected {
        theme::PANEL_HOVER
    } else {
        theme::with_alpha(theme::PANEL_RAISED, hover)
    };
    ui.painter().rect_filled(rect, radius, fill);
    (rect, hover)
}

/// A square button with an icon. What it does is in its tooltip.
pub fn button(ui: &mut Ui, icon: Icon, tip: &str, selected: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(30.0, 28.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let (rect, hover) = surface(ui, &response, rect, selected, 7.0);
        let color = if selected {
            Color32::WHITE
        } else {
            theme::mix(theme::TEXT_DIM, Color32::WHITE, hover)
        };
        paint(ui.painter(), rect.shrink(6.5), icon, color);
    }
    response.on_hover_text(tip)
}

/// The mark of Facebook, for a link to a profile there: the white f on its blue disc.
pub fn facebook(painter: &Painter, center: Pos2, radius: f32) {
    painter.circle_filled(center, radius, Color32::from_rgb(24, 119, 242));
    let unit = radius / 10.0;
    let at = |x: f32, y: f32| Pos2::new(center.x + x * unit, center.y + y * unit);
    let white = Color32::WHITE;
    // The stem, the bar across it, and the hook at the top.
    painter.rect_filled(Rect::from_min_max(at(-1.2, -2.6), at(1.6, 10.0)), 0.0, white);
    painter.rect_filled(Rect::from_min_max(at(-3.6, -0.6), at(4.4, 2.0)), 0.0, white);
    let hook: Vec<Pos2> = (0..=10)
        .map(|step| {
            let angle = (180.0 + 90.0 * step as f32 / 10.0).to_radians();
            at(3.6 + 3.4 * angle.cos(), -2.4 + 3.4 * angle.sin())
        })
        .chain([at(5.2, -5.8)])
        .collect();
    painter.add(Shape::line(hook, Stroke::new(2.8 * unit, white)));
}

/// A row of a menu: an icon, what it does, and its key. Returns whether it was chosen.
pub fn menu_row(ui: &mut Ui, icon: Icon, label: &str, key: &str) -> bool {
    let width = ui.available_width().max(248.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 30.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        ui.painter()
            .rect_filled(rect, 7.0, theme::with_alpha(theme::PANEL_HOVER, hover));
        let color = theme::mix(theme::TEXT, Color32::WHITE, hover);
        paint(
            ui.painter(),
            Rect::from_center_size(rect.left_center() + egui::vec2(17.0, 0.0), egui::vec2(14.0, 14.0)),
            icon,
            theme::mix(theme::TEXT_DIM, Color32::WHITE, hover),
        );
        ui.painter().text(
            rect.left_center() + egui::vec2(34.0, 0.0),
            egui::Align2::LEFT_CENTER,
            label,
            theme::medium(12.5),
            color,
        );
        if !key.is_empty() {
            ui.painter().text(
                rect.right_center() - egui::vec2(10.0, 0.0),
                egui::Align2::RIGHT_CENTER,
                key,
                theme::mono(10.5),
                theme::TEXT_FAINT,
            );
        }
    }
    response.clicked()
}

/// A row of a menu that is switched on or off.
pub fn menu_toggle(ui: &mut Ui, label: &str, on: &mut bool) -> bool {
    let width = ui.available_width().max(248.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 30.0), Sense::click());
    if response.clicked() {
        *on = !*on;
    }
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        ui.painter()
            .rect_filled(rect, 7.0, theme::with_alpha(theme::PANEL_HOVER, hover));
        ui.painter().text(
            rect.left_center() + egui::vec2(34.0, 0.0),
            egui::Align2::LEFT_CENTER,
            label,
            theme::medium(12.5),
            theme::TEXT,
        );
        // A small switch: the knob slides to the right and turns white when it is on.
        let slide = ui.ctx().animate_bool(response.id.with("on"), *on);
        let track = Rect::from_center_size(rect.left_center() + egui::vec2(17.0, 0.0), egui::vec2(22.0, 12.0));
        ui.painter().rect_filled(
            track,
            6.0,
            theme::mix(Color32::from_rgb(52, 52, 58), theme::GREEN, slide),
        );
        ui.painter().circle_filled(
            Pos2::new(track.left() + 6.0 + 10.0 * slide, track.center().y),
            4.0,
            Color32::WHITE,
        );
    }
    response.clicked()
}

/// A smaller square button, for stepping a value down and up. Greyed while it can go no
/// further.
pub fn step(ui: &mut Ui, icon: Icon, tip: &str, enabled: bool) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(24.0, 22.0), sense);
    if ui.is_rect_visible(rect) {
        let color = if enabled {
            let (_, hover) = surface(ui, &response, rect, false, 6.0);
            theme::mix(theme::TEXT_DIM, Color32::WHITE, hover)
        } else {
            theme::TEXT_FAINT
        };
        paint(ui.painter(), rect.shrink2(egui::vec2(6.5, 5.5)), icon, color);
    }
    response.on_hover_text(tip)
}

/// An icon and a word, set together in the middle of `area`: the face of a labelled button.
pub fn labelled(painter: &Painter, area: Rect, icon: Icon, label: &str, color: Color32) {
    let galley = painter.layout_no_wrap(label.to_owned(), theme::medium(12.5), color);
    let (icon_size, gap) = (14.0, 6.0);
    let left = (area.center().x - 0.5 * (icon_size + gap + galley.size().x)).round();
    paint(
        painter,
        Rect::from_min_size(
            Pos2::new(left, (area.center().y - 0.5 * icon_size).round()),
            egui::vec2(icon_size, icon_size),
        ),
        icon,
        color,
    );
    painter.galley(
        Pos2::new(
            left + icon_size + gap,
            (area.center().y - 0.5 * galley.size().y).round(),
        ),
        galley,
        color,
    );
}

/// How wide [`labelled`] needs its area to be, with room to breathe on both sides.
pub fn labelled_width(painter: &Painter, label: &str) -> f32 {
    painter
        .layout_no_wrap(label.to_owned(), theme::medium(12.5), Color32::WHITE)
        .size()
        .x
        + 14.0
        + 6.0
        + 24.0
}

/// A key of the keyboard, drawn as a key.
pub fn keycap(ui: &mut Ui, key: &str) {
    let galley = ui
        .painter()
        .layout_no_wrap(key.to_owned(), theme::mono_medium(10.5), theme::TEXT);
    let size = egui::vec2((galley.size().x + 10.0).max(20.0), 18.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    // A key has a face and, below it, the edge it is pressed down along.
    painter.rect_filled(rect, 4.0, Color32::from_rgb(52, 52, 58));
    painter.rect_filled(
        Rect::from_min_max(rect.min, rect.max - egui::vec2(0.0, 2.0)),
        4.0,
        theme::PANEL_HOVER,
    );
    painter.galley(
        Pos2::new(
            rect.center().x - 0.5 * galley.size().x,
            rect.center().y - 1.0 - 0.5 * galley.size().y,
        ),
        galley,
        theme::TEXT,
    );
}

/// The mark: a dash, a dot, a dash.
///
/// It is the letter K in Morse code. It is two contacts with a spark between them, which is
/// what "kislap" means. And it is a wire with a junction on it. The dot is the only coloured
/// thing in it, and in the application it is lit while the circuit is live.
///
/// A dash is three dots long and the gaps are one, as Morse has them, so the mark is nine
/// units wide and one high. The dot is drawn a little larger than its unit: a circle looks
/// smaller than a bar of the same height.
///
/// `sent` is how much of it has been keyed in, from 0 to 1: the first dash goes down over
/// three units of time, then the dot, then the second dash, with the silences between them
/// that Morse has. That is played once, when the application opens; after it, pass 1.
pub fn logo(painter: &Painter, center: Pos2, width: f32, ink: Color32, dot: Color32, sent: f32) {
    let unit = width / 9.0;
    let left = center.x - 0.5 * width;
    let time = sent.clamp(0.0, 1.0) * 9.0;
    for start in [0.0, 6.0] {
        // How much of this dash is down, in units.
        let length = (time - start).clamp(0.0, 3.0);
        if length <= 0.0 {
            continue;
        }
        let bar = Rect::from_min_max(
            Pos2::new(left + start * unit, center.y - 0.5 * unit),
            Pos2::new(left + (start + length.max(1.0)) * unit, center.y + 0.5 * unit),
        );
        painter.rect_filled(
            bar,
            0.5 * unit,
            theme::with_alpha(ink, length.min(1.0)),
        );
    }
    let lit = (time - 4.0).clamp(0.0, 1.0);
    if lit > 0.0 {
        painter.circle_filled(
            center,
            0.56 * unit * (0.7 + 0.3 * theme::ease_out_back(lit)),
            theme::with_alpha(dot, lit),
        );
    }
}

/// The icon of the window and the taskbar, as an RGBA picture: the mark on a dark rounded
/// square. It is the mark made heavier and its dashes a little shorter, so that it still
/// reads at sixteen pixels; `tools/make_logo.py` draws the same icon for the executable.
pub fn logo_image(size: usize) -> Vec<u8> {
    const SAMPLES: usize = 4;
    // In units of half the width of the square.
    let thick = 2.0 * 28.0 / 256.0f32;
    let dash = 2.25 * thick;
    let gap = 0.75 * thick;
    let left = -(dash + gap + 0.5 * thick);
    let corner = 0.44f32;
    let mut pixels = vec![0u8; size * size * 4];
    // Distance from a point to a horizontal bar with round ends, minus half its height.
    let bar = |x: f32, y: f32, from: f32, to: f32| -> f32 {
        let nearest = x.clamp(from + 0.5 * thick, to - 0.5 * thick);
        ((x - nearest).powi(2) + y * y).sqrt() - 0.5 * thick
    };
    for row in 0..size {
        for column in 0..size {
            let mut sum = [0.0f32; 4];
            for sub_row in 0..SAMPLES {
                for sub_column in 0..SAMPLES {
                    let x = ((column as f32 + (sub_column as f32 + 0.5) / SAMPLES as f32) / size as f32) * 2.0 - 1.0;
                    let y = ((row as f32 + (sub_row as f32 + 0.5) / SAMPLES as f32) / size as f32) * 2.0 - 1.0;
                    // The rounded square.
                    let (dx, dy) = ((x.abs() - (1.0 - corner)).max(0.0), (y.abs() - (1.0 - corner)).max(0.0));
                    let inside_square = (dx * dx + dy * dy).sqrt() <= corner;
                    let color = if !inside_square {
                        [0.0, 0.0, 0.0, 0.0]
                    } else if (x * x + y * y).sqrt() <= 0.56 * thick {
                        [255.0, 178.0, 36.0, 255.0]
                    } else if bar(x, y, left, left + dash) <= 0.0 || bar(x, y, -left - dash, -left) <= 0.0 {
                        [250.0, 250.0, 250.0, 255.0]
                    } else {
                        [9.0, 9.0, 11.0, 255.0]
                    };
                    for (total, channel) in sum.iter_mut().zip(color) {
                        *total += channel;
                    }
                }
            }
            let count = (SAMPLES * SAMPLES) as f32;
            let alpha = sum[3] / count;
            let offset = (row * size + column) * 4;
            // Straight (not premultiplied) alpha: the colour is that of the covered part only.
            for channel in 0..3 {
                pixels[offset + channel] = if alpha > 0.0 {
                    (sum[channel] / count * 255.0 / alpha).min(255.0) as u8
                } else {
                    0
                };
            }
            pixels[offset + 3] = alpha as u8;
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_is_a_dash_a_dot_and_a_dash() {
        let size = 64;
        let pixels = logo_image(size);
        let at = |x: usize, y: usize| -> [u8; 4] {
            let offset = (y * size + x) * 4;
            [pixels[offset], pixels[offset + 1], pixels[offset + 2], pixels[offset + 3]]
        };
        // Along the middle row: dark, white, dark, amber, dark, white, dark.
        let kinds: Vec<char> = (0..size)
            .map(|x| match at(x, size / 2) {
                [r, g, b, _] if r > 200 && g > 200 && b > 200 => 'w',
                [r, g, b, _] if r > 200 && g > 120 && b < 120 => 'a',
                _ => 'd',
            })
            .collect();
        let mut runs: Vec<char> = Vec::new();
        for kind in kinds {
            if runs.last() != Some(&kind) {
                runs.push(kind);
            }
        }
        assert_eq!(runs.iter().collect::<String>(), "dwdadwd");
        // The corners are clear, the middle of an edge is not.
        assert_eq!(at(0, 0)[3], 0);
        assert_eq!(at(size / 2, 1)[3], 255);
    }
}
