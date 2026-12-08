//! What scrolls says so. A bar that is always there and wide enough to take hold of, a
//! shade at an edge that hides something, and at the foot a sign that goes down a
//! screenful when it is pressed.

use egui::scroll_area::ScrollAreaOutput;
use egui::{Color32, Id, Pos2, Rect, Sense, Shape, Stroke, Ui};

use crate::theme;

/// Says that what is in `view` scrolls sideways: a line longer than `view` is wide is
/// cut off at its edge on purpose, and is scrolled to. A check of the look (`looks.rs`)
/// reads this, and holds only against other places that their words are cut off.
pub(crate) fn sideways(ctx: &egui::Context, view: Rect) {
    let frame = ctx.cumulative_pass_nr();
    ctx.data_mut(|data| {
        let noted = data.get_temp_mut_or_default::<(u64, Vec<Rect>)>(Id::new("what scrolls sideways"));
        if noted.0 != frame {
            *noted = (frame, Vec::new());
        }
        noted.1.push(view);
    });
}

/// The places that said so in the frame that has just been drawn.
#[cfg(test)]
pub(crate) fn sideways_noted(ctx: &egui::Context) -> Vec<Rect> {
    // Frames are counted when they are done: the one just drawn was one less.
    let frame = ctx.cumulative_pass_nr();
    ctx.data(|data| data.get_temp::<(u64, Vec<Rect>)>(Id::new("what scrolls sideways")))
        .filter(|noted| noted.0 + 1 == frame)
        .map(|noted| noted.1)
        .unwrap_or_default()
}

/// Says that what is in `view` scrolls up and down: a line at its upper or its lower edge
/// is cut there on purpose, and is scrolled to. The check of the look reads this too, and
/// holds against every other place that its words are cut off at the top or at the foot: a
/// card that is too short for what is written on it is such a place.
pub(crate) fn upright(ctx: &egui::Context, view: Rect) {
    let frame = ctx.cumulative_pass_nr();
    ctx.data_mut(|data| {
        let noted = data.get_temp_mut_or_default::<(u64, Vec<Rect>)>(Id::new("what scrolls up and down"));
        if noted.0 != frame {
            *noted = (frame, Vec::new());
        }
        noted.1.push(view);
    });
}

/// The same, said from inside what scrolls, as the first thing there: what is drawn in
/// `ui` is cut to what shows of it.
pub(crate) fn inside(ui: &Ui) {
    upright(ui.ctx(), ui.clip_rect());
}

/// The places that said so in the frame that has just been drawn.
#[cfg(test)]
pub(crate) fn upright_noted(ctx: &egui::Context) -> Vec<Rect> {
    let frame = ctx.cumulative_pass_nr();
    ctx.data(|data| data.get_temp::<(u64, Vec<Rect>)>(Id::new("what scrolls up and down")))
        .filter(|noted| noted.0 + 1 == frame)
        .map(|noted| noted.1)
        .unwrap_or_default()
}

/// The scroll bar of everything drawn in `ui` from here on: there all the time, in a track
/// of its own, beside what it scrolls and never over it.
pub(crate) fn plain_bar(ui: &mut Ui) {
    ui.style_mut().spacing.scroll = egui::style::ScrollStyle {
        floating: true,
        bar_width: 9.0,
        floating_width: 6.0,
        floating_allocated_width: 14.0,
        handle_min_length: 40.0,
        bar_inner_margin: 4.0,
        bar_outer_margin: 0.0,
        foreground_color: true,
        dormant_background_opacity: 1.0,
        active_background_opacity: 1.0,
        interact_background_opacity: 1.0,
        dormant_handle_opacity: 0.36,
        active_handle_opacity: 0.58,
        interact_handle_opacity: 0.92,
    };
    // The track the handle runs in takes the colour egui keeps for the deepest surface.
    ui.visuals_mut().extreme_bg_color = theme::PANEL_HOVER;
}

/// A colour running into another from the top of `rect` to its foot.
fn shade(painter: &egui::Painter, rect: Rect, top: Color32, foot: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), foot);
    mesh.colored_vertex(rect.left_bottom(), foot);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

/// The signs that a scroll area holds more than it shows, drawn over it when it is done:
/// a shade at the top once something has gone up out of sight, and while there is more
/// below a shade at the foot with "More below", which goes down most of a screen when it
/// is pressed. `fill` is the colour of what the area lies on.
pub(crate) fn more<R>(ui: &mut Ui, out: &ScrollAreaOutput<R>, fill: Color32, clock: f64) {
    let view = out.inner_rect;
    upright(ui.ctx(), view);
    let above = out.state.offset.y;
    let below = out.content_size.y - view.height() - above;
    let goal_id = out.id.with("where it is going");
    let painter = ui.painter().with_clip_rect(view);

    // On its way down after a press: a little further every frame, unless whoever is
    // watching has taken the wheel.
    let goal: Option<f32> = ui.ctx().data(|data| data.get_temp(goal_id));
    if let Some(goal) = goal {
        let meddled = ui.input(|input| {
            input.raw_scroll_delta.y != 0.0 || input.smooth_scroll_delta.y != 0.0
        });
        let most = (out.content_size.y - view.height()).max(0.0);
        let goal = goal.min(most);
        let left = goal - above;
        if meddled || left.abs() < 0.6 {
            ui.ctx().data_mut(|data| data.remove::<f32>(goal_id));
        } else {
            let step = ui.input(|input| input.stable_dt).min(0.05);
            let mut state = out.state;
            state.offset.y = above + left * (1.0 - (-14.0 * step).exp());
            state.store(ui.ctx(), out.id);
            ui.ctx().request_repaint();
        }
    }

    if above > 1.0 {
        let strip = Rect::from_min_max(view.min, Pos2::new(view.right(), view.top() + 14.0));
        shade(&painter, strip, fill, Color32::TRANSPARENT);
    }
    if below <= 1.0 {
        return;
    }
    let strip = Rect::from_min_max(Pos2::new(view.left(), view.bottom() - 46.0), view.max);
    shade(&painter, strip, Color32::TRANSPARENT, fill);

    let words = painter.layout_no_wrap("More below".to_owned(), theme::medium(11.5), Color32::WHITE);
    let wide = words.size().x + 40.0;
    let bob = 1.6 * ((clock * 3.2).sin() as f32);
    let pill = Rect::from_center_size(
        Pos2::new(view.center().x, view.bottom() - 17.0),
        egui::vec2(wide, 24.0),
    );
    // Where it is pressed is a little less tall than the sign itself, and never taller.
    // A line of text can be selected with the mouse, so it takes presses too; and of two
    // things under the pointer egui gives the press to the one behind when that one is
    // thin and less than half as thick as the one in front (a handle at the edge of a
    // window is found that way). A line of text is fifteen points: under a sign of thirty
    // it took every press on the upper half of the sign, and the sign did nothing there.
    let response = ui.interact(pill.shrink2(egui::vec2(0.0, 2.0)), Id::new(("more below", out.id)), Sense::click());
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let painter = ui.painter();
    painter.rect_filled(pill, 12.0, theme::mix(theme::PANEL_HOVER, theme::TEXT_FAINT, 0.35 * hover));
    painter.rect_stroke(
        pill,
        12.0,
        Stroke::new(1.0, theme::mix(theme::BORDER, theme::TEXT_DIM, hover)),
        egui::StrokeKind::Inside,
    );
    // The arrow nods downwards: it is the part of the sign that moves.
    let tip = Pos2::new(pill.left() + 16.0, pill.center().y + 2.5 + bob);
    let ink = Stroke::new(1.7, theme::mix(theme::GOLD, Color32::WHITE, hover));
    painter.line_segment([tip + egui::vec2(-4.5, -4.5), tip], ink);
    painter.line_segment([tip + egui::vec2(4.5, -4.5), tip], ink);
    painter.galley(
        Pos2::new(pill.left() + 28.0, (pill.center().y - 0.5 * words.size().y).round()),
        words,
        Color32::WHITE,
    );
    if response
        .on_hover_text("There is more below: press, or turn the wheel of the mouse")
        .clicked()
    {
        let goal = above + 0.8 * view.height();
        ui.ctx().data_mut(|data| data.insert_temp(goal_id, goal));
    }
    ui.ctx().request_repaint();
}
