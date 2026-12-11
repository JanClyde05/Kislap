//! The schematic canvas: drawing the circuit and editing it with the mouse.

use crate::app::{App, Tool, ViewMode};
use crate::doc::{PartId, PartKind, Probe, P, SCOPE_CHANNELS};
use crate::mascot;
use crate::sound::Sound;
use crate::symbols::{self, PartStyle, View};
use crate::theme;
use egui::{
    Align2, Color32, Key, Painter, PointerButton, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui,
};
use kislap_sim::format_reading;

#[derive(Clone, Debug, PartialEq)]
pub enum Drag {
    None,
    /// Moving the selection. `applied` is how far it has been moved so far.
    Move {
        origin: P,
        applied: (i32, i32),
        /// Ends of unselected wires that sit on pins of the moving parts and follow them.
        attached: Vec<(usize, bool)>,
        checkpointed: bool,
    },
    Marquee {
        start: (f32, f32),
    },
}

pub struct Editor {
    pub view: View,
    pub fitted: bool,
    pub rect: Rect,
    pub tool: Tool,
    pub place_rot: u8,
    pub place_flip: bool,
    pub sel_parts: Vec<PartId>,
    pub sel_wires: Vec<usize>,
    pub drag: Drag,
    pub wire_from: Option<P>,
    pub wire_horizontal_first: bool,
    pub pressed_button: Option<PartId>,
    /// When that push button went down, by the clock of the application.
    pub pressed_since: f64,
    /// A button of a board of the ESP32 family that is held down with the mouse, and
    /// whether its BOOT button is held with it (Shift).
    pub pressed_board: Option<(PartId, crate::esp::Button, bool)>,
    /// The user has moved or zoomed the view. Until then it follows the size of the window.
    pub moved: bool,
    /// When the circuit on the canvas was opened: it fades in.
    pub opened: f64,
    /// Parts just put down, and when: each settles into place.
    pub fresh_parts: Vec<(PartId, f64)>,
    /// Wires just drawn, and when: each lights up for a moment.
    pub fresh_wires: Vec<(P, P, f64)>,
}

/// How long a part takes to settle after it is put down, and a new wire to stop shining.
const SETTLE: f64 = 0.18;
const SHINE: f64 = 0.4;
/// The shortest a push button is down when it is clicked, s: the quickest tap of a finger.
const SHORTEST_TAP: f64 = 0.05;
/// How long a circuit takes to appear when it is opened.
const APPEAR: f64 = 0.22;

impl Default for Editor {
    fn default() -> Self {
        Self {
            view: View {
                origin: Pos2::new(400.0, 300.0),
                zoom: 20.0,
            },
            fitted: false,
            rect: Rect::NOTHING,
            tool: Tool::Select,
            place_rot: 0,
            place_flip: false,
            sel_parts: Vec::new(),
            sel_wires: Vec::new(),
            drag: Drag::None,
            wire_from: None,
            wire_horizontal_first: true,
            pressed_button: None,
            pressed_since: 0.0,
            pressed_board: None,
            moved: false,
            opened: f64::NEG_INFINITY,
            fresh_parts: Vec::new(),
            fresh_wires: Vec::new(),
        }
    }
}

impl Editor {
    pub fn clear_selection(&mut self) {
        self.sel_parts.clear();
        self.sel_wires.clear();
    }

    /// Whether something on the canvas is still moving into place.
    pub fn is_animating(&self, now: f64) -> bool {
        now - self.opened < APPEAR || !self.fresh_parts.is_empty() || !self.fresh_wires.is_empty()
    }

    pub fn snapped(&self, pointer: Pos2) -> P {
        let (x, y) = self.view.to_world(pointer);
        P::new(x.round() as i32, y.round() as i32)
    }

    /// The corner points of a wire drawn from one grid point to another.
    pub fn route(&self, from: P, to: P) -> Vec<P> {
        if from.x == to.x || from.y == to.y {
            vec![from, to]
        } else if self.wire_horizontal_first {
            vec![from, P::new(to.x, from.y), to]
        } else {
            vec![from, P::new(from.x, to.y), to]
        }
    }
}

/// What is under the pointer.
#[derive(Clone, Copy, Debug, Default)]
struct Hit {
    pin: Option<P>,
    part: Option<PartId>,
    wire: Option<usize>,
}

impl App {
    /// Scales and moves the view so that the whole circuit is visible.
    pub(crate) fn fit_view(&mut self, rect: Rect) {
        let bounds = self.doc.bounds().unwrap_or([-10.0, -6.0, 10.0, 6.0]);
        let width = (bounds[2] - bounds[0]).max(4.0) + 7.0;
        let height = (bounds[3] - bounds[1]).max(4.0) + 5.0;
        let zoom = (rect.width() / width)
            .min(rect.height() / height)
            .clamp(6.0, 34.0);
        let center = (0.5 * (bounds[0] + bounds[2]), 0.5 * (bounds[1] + bounds[3]));
        self.editor.view = View {
            origin: Pos2::new(
                rect.center().x - center.0 * zoom,
                rect.center().y - center.1 * zoom,
            ),
            zoom,
        };
        self.editor.fitted = true;
        self.editor.moved = false;
    }

    fn hit_test(&self, x: f32, y: f32) -> Hit {
        let mut hit = Hit::default();
        let mut nearest = 0.42f32;
        for part in &self.doc.parts {
            for pin in part.pin_positions() {
                let distance = ((pin.x as f32 - x).powi(2) + (pin.y as f32 - y).powi(2)).sqrt();
                if distance < nearest {
                    nearest = distance;
                    hit.pin = Some(pin);
                }
            }
        }
        hit.part = self
            .doc
            .parts
            .iter()
            .rev()
            .find(|part| part.contains(x, y, 0.15))
            .map(|part| part.id);
        hit.wire = self
            .doc
            .wires
            .iter()
            .position(|wire| wire.distance(x, y) < 0.32);
        hit
    }

    pub(crate) fn delete_selection(&mut self) {
        if self.editor.sel_parts.is_empty() && self.editor.sel_wires.is_empty() {
            return;
        }
        self.checkpoint();
        self.sound(Sound::Delete);
        for id in std::mem::take(&mut self.editor.sel_parts) {
            self.doc.remove_part(id);
        }
        let mut wires = std::mem::take(&mut self.editor.sel_wires);
        wires.sort_unstable();
        for index in wires.into_iter().rev() {
            if index < self.doc.wires.len() {
                self.doc.wires.remove(index);
            }
        }
        self.rebuild(true);
    }

    pub(crate) fn rotate_selection(&mut self) {
        if matches!(self.editor.tool, Tool::Place(_)) {
            self.editor.place_rot = (self.editor.place_rot + 1) % 4;
            return;
        }
        if self.editor.sel_parts.is_empty() {
            return;
        }
        self.checkpoint();
        for id in self.editor.sel_parts.clone() {
            if let Some(part) = self.doc.part_mut(id) {
                part.rot = (part.rot + 1) % 4;
            }
        }
        self.rebuild(true);
    }

    pub(crate) fn mirror_selection(&mut self) {
        if matches!(self.editor.tool, Tool::Place(_)) {
            self.editor.place_flip = !self.editor.place_flip;
            return;
        }
        if self.editor.sel_parts.is_empty() {
            return;
        }
        self.checkpoint();
        for id in self.editor.sel_parts.clone() {
            if let Some(part) = self.doc.part_mut(id) {
                part.flip = !part.flip;
            }
        }
        self.rebuild(true);
    }

    fn commit_wire(&mut self, from: P, to: P) {
        if from == to {
            return;
        }
        let route = self.editor.route(from, to);
        self.checkpoint();
        for pair in route.windows(2) {
            self.doc.add_wire(pair[0], pair[1]);
            self.editor.fresh_wires.push((pair[0], pair[1], self.clock));
        }
        self.sound(Sound::Connect);
        self.rebuild(true);
    }

    fn toggle_probe(&mut self, at: P) {
        let Some(net) = self.netlist.net_at(at) else {
            self.sound(Sound::Error);
            self.toast("Put the probe on a wire or a pin.", theme::ORANGE);
            return;
        };
        // A second click on a probed net takes the probe away.
        if let Some(index) = self
            .doc
            .probes
            .iter()
            .position(|probe| self.netlist.net_at(probe.at) == Some(net))
        {
            self.checkpoint();
            self.doc.probes.remove(index);
            self.rebuild(true);
            return;
        }
        let Some(channel) =
            (0..SCOPE_CHANNELS).find(|channel| !self.doc.probes.iter().any(|p| p.channel == *channel))
        else {
            self.toast("All four scope channels are in use.", theme::ORANGE);
            return;
        };
        self.checkpoint();
        self.doc.probes.push(Probe { at, channel });
        self.sound(Sound::Probe);
        self.rebuild(true);
    }

    fn start_move(&mut self, origin: P) {
        let moving: Vec<P> = self
            .doc
            .parts
            .iter()
            .filter(|part| self.editor.sel_parts.contains(&part.id))
            .flat_map(|part| part.pin_positions())
            .collect();
        let mut attached = Vec::new();
        for (index, wire) in self.doc.wires.iter().enumerate() {
            if self.editor.sel_wires.contains(&index) {
                continue;
            }
            if moving.contains(&wire.a) {
                attached.push((index, true));
            }
            if moving.contains(&wire.b) {
                attached.push((index, false));
            }
        }
        self.editor.drag = Drag::Move {
            origin,
            applied: (0, 0),
            attached,
            checkpointed: false,
        };
    }

    fn continue_move(&mut self, now: P) {
        let Drag::Move {
            origin,
            applied,
            attached,
            checkpointed,
        } = self.editor.drag.clone()
        else {
            return;
        };
        let wanted = (now.x - origin.x, now.y - origin.y);
        let step = (wanted.0 - applied.0, wanted.1 - applied.1);
        if step == (0, 0) {
            return;
        }
        if !checkpointed {
            self.checkpoint();
        }
        for part in &mut self.doc.parts {
            if self.editor.sel_parts.contains(&part.id) {
                part.pos = part.pos.offset(step.0, step.1);
            }
        }
        for &index in &self.editor.sel_wires {
            if let Some(wire) = self.doc.wires.get_mut(index) {
                wire.a = wire.a.offset(step.0, step.1);
                wire.b = wire.b.offset(step.0, step.1);
            }
        }
        for &(index, is_a) in &attached {
            if let Some(wire) = self.doc.wires.get_mut(index) {
                if is_a {
                    wire.a = wire.a.offset(step.0, step.1);
                } else {
                    wire.b = wire.b.offset(step.0, step.1);
                }
            }
        }
        self.editor.drag = Drag::Move {
            origin,
            applied: wanted,
            attached,
            checkpointed: true,
        };
        self.rebuild(true);
    }

    fn finish_marquee(&mut self, start: (f32, f32), end: (f32, f32)) {
        let (x0, x1) = (start.0.min(end.0), start.0.max(end.0));
        let (y0, y1) = (start.1.min(end.1), start.1.max(end.1));
        let within = |p: P| {
            let (x, y) = (p.x as f32, p.y as f32);
            x >= x0 && x <= x1 && y >= y0 && y <= y1
        };
        self.editor.sel_parts = self
            .doc
            .parts
            .iter()
            .filter(|part| within(part.pos))
            .map(|part| part.id)
            .collect();
        self.editor.sel_wires = self
            .doc
            .wires
            .iter()
            .enumerate()
            .filter(|(_, wire)| within(wire.a) && within(wire.b))
            .map(|(index, _)| index)
            .collect();
    }

    /// The whole canvas: input first, then drawing.
    pub(crate) fn canvas_ui(&mut self, ui: &mut Ui) {
        let (response, painter) =
            ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let rect = response.rect;
        // When the window changes size, a view the user has not touched is fitted again.
        if (rect.size() - self.editor.rect.size()).length() > 2.0 && !self.editor.moved {
            self.editor.fitted = false;
        }
        self.editor.rect = rect;
        // A button of a board that is held with the mouse, in whichever view or in the
        // panel, is let go when the mouse button is.
        self.board_button_let_go(ui.ctx().input(|input| input.pointer.primary_down()));
        // Nothing is moved under a button that is held on the sheet, nor in the frame it
        // goes down or comes up there: what is pressed is what the pointer was on when
        // the press was aimed (LEARNED 159). The view is fitted in the first frame after.
        let pressing = response.is_pointer_button_down_on()
            || (response.contains_pointer()
                && ui.ctx().input(|input| input.pointer.any_pressed() || input.pointer.any_released()));
        if !self.editor.fitted && rect.width() > 50.0 && pressing {
            ui.ctx().request_repaint();
        } else if !self.editor.fitted && rect.width() > 50.0 {
            // The sheet of a problem being worked out stands over the left of the canvas:
            // the circuit keeps clear of it.
            let mut clear = rect;
            if self.tour_has_sheet() {
                clear.min.x = clear.min.x.max(crate::tour::SHEET_WIDE + 24.0);
            }
            self.fit_view(clear);
        }
        if self.view_mode != ViewMode::Schematic || self.view_blend > 0.001 {
            self.bench_ui(ui, &response, &painter);
            if self.view_blend >= 0.999 {
                self.overlays(&painter, rect);
                return;
            }
        } else {
            painter.rect_filled(rect, 0.0, theme::CANVAS);
        }
        let interactive = self.view_mode == ViewMode::Schematic;
        let ctx = ui.ctx().clone();
        let pointer = response.hover_pos().or(response.interact_pointer_pos());
        let world = pointer.map(|pointer| self.editor.view.to_world(pointer));
        let snapped = pointer.map(|pointer| self.editor.snapped(pointer));
        let hit = match world {
            Some((x, y)) if interactive => self.hit_test(x, y),
            _ => Hit::default(),
        };

        if interactive {
            self.canvas_input(&ctx, &response, pointer, world, snapped, hit);
        }
        let fade = 1.0 - (self.view_blend * 2.0).clamp(0.0, 1.0);
        self.draw_schematic(&painter, rect, hit, world, snapped, fade);
        if interactive
            && self.doc.parts.is_empty()
            && self.doc.wires.is_empty()
            && self.editor.tool == Tool::Select
        {
            self.welcome(ui, rect);
        }
        self.overlays(&painter, rect);
    }

    /// An empty canvas: what this is, the one thing to do next, and circuits that already
    /// work, to open instead.
    fn welcome(&mut self, ui: &mut Ui, rect: Rect) {
        // The circuits that are open to whoever sits here, each with its place among all.
        let examples = crate::examples::shown();
        // As wide as the cards of the menu of examples: a name and two lines of what it
        // shows fit a card of that width, and a test sees to it (`examples.rs`).
        let (card, gap) = (crate::app::CARD_WIDE, 8.0);
        let columns = if rect.width() >= 2.0 * card + gap + 32.0 { 2 } else { 1 };
        // Every card is as tall as the one of them that has the most to say: two lines on
        // most screens, three where the letters fall wider.
        let slot = crate::app::example_cards_high(ui, examples.iter().map(|(_, example)| *example), card);
        // As many rows of examples as there is room for under the heading.
        let rows = (((rect.height() - 168.0) / (slot + gap)).floor() as usize)
            .clamp(1, examples.len().div_ceil(columns));
        let grid = egui::vec2(
            columns as f32 * card + (columns - 1) as f32 * gap,
            rows as f32 * (slot + gap) - gap,
        );
        // The heading, the way to be shown how, then the cards.
        const HEAD: f32 = 136.0;
        let area = Rect::from_center_size(rect.center(), egui::vec2(grid.x, HEAD + grid.y));
        let painter = ui.painter_at(rect);
        let beat = 0.5 + 0.5 * ((self.clock * 2.4).sin() as f32);
        crate::icons::logo(
            &painter,
            Pos2::new(area.center().x, area.top() + 12.0),
            84.0,
            theme::TEXT,
            theme::with_alpha(theme::GOLD, 0.6 + 0.4 * beat),
            self.mark_sent(),
        );
        painter.text(
            Pos2::new(area.center().x, area.top() + 54.0),
            Align2::CENTER_CENTER,
            "Start a circuit",
            theme::heading_bold(27.0),
            Color32::WHITE,
        );
        painter.text(
            Pos2::new(area.center().x, area.top() + 84.0),
            Align2::CENTER_CENTER,
            "Pick a part on the left and click here to put it down, or open one that already works.",
            theme::body(13.0),
            theme::TEXT_DIM,
        );
        // For those who would rather be shown: the lesson that builds a first circuit, and
        // the one that goes round the screen.
        let pills: Vec<(usize, String)> = [("first", "Watch it being done"), ("screen", "A tour of the screen")]
            .into_iter()
            .filter_map(|(id, lead)| {
                let index = crate::tour::lesson(id)?;
                Some((index, format!("{lead}  ·  {}", crate::tour::minutes(&crate::tour::TOURS[index]))))
            })
            .collect();
        let widths: Vec<f32> = pills
            .iter()
            .map(|(_, label)| {
                painter
                    .layout_no_wrap(label.clone(), theme::medium(12.0), Color32::WHITE)
                    .size()
                    .x
                    + 52.0
            })
            .collect();
        let mut left = area.center().x - 0.5 * (widths.iter().sum::<f32>() + 8.0 * (pills.len() as f32 - 1.0));
        let mut watch = None;
        for ((index, label), width) in pills.iter().zip(&widths) {
            let pill = Rect::from_min_size(Pos2::new(left, area.top() + 99.0), egui::vec2(*width, 26.0));
            left += width + 8.0;
            let words = painter.layout_no_wrap(label.clone(), theme::medium(12.0), Color32::WHITE);
            let response = ui.interact(pill, ui.id().with(("watch", index)), egui::Sense::click());
            let over = ui.ctx().animate_bool(response.id, response.hovered());
            painter.rect_filled(pill, 13.0, theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, over));
            let disc = Pos2::new(pill.left() + 15.0, pill.center().y);
            painter.circle_filled(disc, 8.5, Color32::WHITE);
            crate::icons::paint(
                &painter,
                Rect::from_center_size(disc + egui::vec2(0.6, 0.0), egui::vec2(7.5, 7.5)),
                crate::icons::Icon::Play,
                theme::CANVAS,
            );
            painter.galley(
                Pos2::new(pill.left() + 32.0, (pill.center().y - 0.5 * words.size().y).round()),
                words,
                Color32::WHITE,
            );
            if response
                .on_hover_text("Kislap does it by itself, and a voice says what it is doing")
                .clicked()
            {
                watch = Some(*index);
            }
        }

        let place_of = |row: usize, column: usize| {
            Rect::from_min_size(
                Pos2::new(
                    area.left() + column as f32 * (card + gap),
                    area.top() + HEAD + row as f32 * (slot + gap),
                ),
                egui::vec2(card, slot),
            )
        };
        // The last row is kept for the two other things there are to do here.
        let doors = rows >= 2 && columns == 2;
        let example_rows = if doors { rows - 1 } else { rows };
        let mut chosen = None;
        for (shelf, (index, example)) in examples.iter().enumerate().take(example_rows * columns) {
            let place = place_of(shelf / columns, shelf % columns);
            let clicked = ui
                .allocate_new_ui(egui::UiBuilder::new().max_rect(place), |ui| {
                    crate::app::example_card(ui, example, card, slot, false).clicked()
                })
                .inner;
            if clicked {
                chosen = Some(*index);
            }
        }
        let mut door = None;
        if doors {
            let solved = self.settings.solved.len();
            let practice = format!(
                "Solve it by hand, then let the circuit check you. {solved} of {} done.",
                crate::practice::PROBLEMS.len()
            );
            let entries = [
                (crate::icons::Icon::Target, "Practice", practice.as_str()),
                (
                    crate::icons::Icon::Antenna,
                    "Radio bench",
                    "Antennas, matching and the Smith chart: how far a link reaches.",
                ),
            ];
            for (column, (icon, name, gist)) in entries.into_iter().enumerate() {
                let place = place_of(example_rows, column);
                let clicked = ui
                    .allocate_new_ui(egui::UiBuilder::new().max_rect(place), |ui| {
                        crate::app::door_card(ui, icon, name, gist, card).clicked()
                    })
                    .inner;
                if clicked {
                    door = Some(column);
                }
            }
        }
        // Who made this, said quietly where everyone who starts a circuit passes.
        let foot = Rect::from_min_max(
            Pos2::new(rect.left(), rect.bottom() - 30.0),
            Pos2::new(rect.right(), rect.bottom() - 12.0),
        );
        if foot.top() > area.bottom() + 10.0 {
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(foot), crate::about::credit_line);
        }
        if let Some(index) = chosen {
            self.request(crate::shell::Leaving::Example(index));
        }
        if let Some(index) = watch {
            self.request(crate::shell::Leaving::Tour(index));
        }
        match door {
            // The first problem that is not solved yet.
            Some(0) => {
                let next = crate::practice::PROBLEMS
                    .iter()
                    .position(|problem| !self.settings.solved.iter().any(|id| id == problem.id))
                    .unwrap_or(0);
                self.request(crate::shell::Leaving::Practice(next));
            }
            Some(_) => self.open_radio(None),
            None => {}
        }
    }

    /// A button of a board goes down under the mouse. With Shift, its BOOT button is held
    /// as well while the other is pressed: the chip then waits for a program.
    pub(crate) fn board_button_down(&mut self, id: PartId, button: crate::esp::Button, with_boot: bool) {
        use crate::esp::Button;
        let with_boot = with_boot && button == Button::Reset;
        if with_boot {
            self.esp_press(id, Button::Boot, true);
        }
        self.esp_press(id, button, true);
        self.editor.pressed_board = Some((id, button, with_boot));
        self.editor.sel_parts = vec![id];
        self.editor.sel_wires.clear();
    }

    /// The button of a board that is held with the mouse is let go when the mouse button
    /// is.
    pub(crate) fn board_button_let_go(&mut self, primary_down: bool) {
        use crate::esp::Button;
        if primary_down {
            return;
        }
        if let Some((id, button, with_boot)) = self.editor.pressed_board.take() {
            self.esp_press(id, button, false);
            if with_boot {
                self.esp_press(id, Button::Boot, false);
            }
        }
    }

    fn canvas_input(
        &mut self,
        ctx: &egui::Context,
        response: &egui::Response,
        pointer: Option<Pos2>,
        world: Option<(f32, f32)>,
        snapped: Option<P>,
        hit: Hit,
    ) {
        // Zoom about the pointer, or turn a potentiometer the pointer is on.
        if response.hovered() {
            let (scroll, pinch) = ctx.input(|input| (input.smooth_scroll_delta.y, input.zoom_delta()));
            let hovered_pot = hit.part.filter(|id| {
                matches!(
                    self.doc.part(*id).map(|part| &part.kind),
                    Some(
                        PartKind::Potentiometer { .. }
                            | PartKind::VarCap { .. }
                            | PartKind::Sensor { .. }
                            | PartKind::IrPair { .. }
                    )
                )
            });
            if let (Some(id), true) = (hovered_pot, scroll != 0.0) {
                match self.doc.part_mut(id).map(|part| &mut part.kind) {
                    Some(PartKind::Potentiometer { wiper, .. }) => {
                        *wiper = (*wiper + scroll as f64 * 0.0012).clamp(0.0, 1.0);
                    }
                    Some(PartKind::VarCap { turn, .. }) => {
                        *turn = (*turn + scroll as f64 * 0.0012).clamp(0.0, 1.0);
                    }
                    Some(PartKind::Sensor { sense, level }) => {
                        let (low, high) = sense.range();
                        *level = match sense {
                            crate::doc::Sense::Light => *level * (scroll as f64 * 0.004).exp(),
                            crate::doc::Sense::Heat => *level + scroll as f64 * 0.05,
                        }
                        .clamp(low, high);
                    }
                    Some(PartKind::IrPair { near }) => {
                        *near = (*near + scroll as f64 * 0.0016).clamp(0.0, 1.0);
                    }
                    _ => {}
                }
                self.update_part(id);
            } else if let Some(pointer) = pointer {
                let factor = pinch * (scroll * 0.0022).exp();
                if (factor - 1.0).abs() > 1e-4 {
                    let view = &mut self.editor.view;
                    let zoom = (view.zoom * factor).clamp(5.0, 90.0);
                    let ratio = zoom / view.zoom;
                    view.origin = pointer - (pointer - view.origin) * ratio;
                    view.zoom = zoom;
                    self.editor.moved = true;
                }
            }
        }

        // Pan with the middle or the right button.
        if response.dragged_by(PointerButton::Middle) || response.dragged_by(PointerButton::Secondary)
        {
            self.editor.view.origin += response.drag_delta();
            self.editor.moved = true;
        }
        if response.clicked_by(PointerButton::Secondary) {
            if self.editor.wire_from.take().is_none() {
                self.editor.tool = Tool::Select;
            }
        }

        // A push button is held down only while the mouse button is: but no shorter than
        // the quickest tap of a finger. A click of the mouse can be over within one
        // picture of the screen, which is sooner than a program looks at its pin.
        let primary_down = ctx.input(|input| input.pointer.primary_down());
        if let Some(id) = self.editor.pressed_button {
            if !primary_down && self.clock - self.editor.pressed_since >= SHORTEST_TAP {
                if let Some(PartKind::PushButton { pressed }) =
                    self.doc.part_mut(id).map(|part| &mut part.kind)
                {
                    *pressed = false;
                }
                self.editor.pressed_button = None;
                self.update_part(id);
            } else if !primary_down {
                ctx.request_repaint();
            }
        }

        let press_origin = ctx
            .input(|input| input.pointer.press_origin())
            .filter(|origin| response.rect.contains(*origin));
        let press_world = press_origin.map(|origin| self.editor.view.to_world(origin));
        let press_snapped = press_origin.map(|origin| self.editor.snapped(origin));
        let shift = ctx.input(|input| input.modifiers.shift);

        match self.editor.tool.clone() {
            Tool::Select => {
                // A button of a board is held down while the mouse button is, and the
                // board is not picked up by it.
                if response.is_pointer_button_down_on() && primary_down && self.editor.pressed_board.is_none() && self.editor.pressed_button.is_none() {
                    if let Some((id, button)) = press_world.and_then(|(x, y)| self.esp_button_at(x, y)) {
                        self.board_button_down(id, button, shift);
                    }
                }
                if self.editor.pressed_board.is_some() {
                    return;
                }
                if response.is_pointer_button_down_on()
                    && primary_down
                    && self.editor.pressed_button.is_none()
                {
                    if let Some((x, y)) = press_world {
                        let pressed = self.hit_test(x, y).part.filter(|id| {
                            matches!(
                                self.doc.part(*id).map(|part| &part.kind),
                                Some(PartKind::PushButton { .. })
                            )
                        });
                        if let Some(id) = pressed {
                            if let Some(PartKind::PushButton { pressed }) =
                                self.doc.part_mut(id).map(|part| &mut part.kind)
                            {
                                *pressed = true;
                            }
                            self.editor.pressed_button = Some(id);
                            self.editor.pressed_since = self.clock;
                            self.editor.sel_parts = vec![id];
                            self.editor.sel_wires.clear();
                            self.update_part(id);
                        }
                    }
                }

                if response.drag_started_by(PointerButton::Primary) {
                    if let (Some((x, y)), Some(origin)) = (press_world, press_snapped) {
                        let at_press = self.hit_test(x, y);
                        if let Some(pin) = at_press.pin.filter(|_| at_press.part.is_none()) {
                            // Dragging from a pin draws a wire.
                            self.editor.wire_from = Some(pin);
                            self.editor.tool = Tool::Wire;
                        } else if let Some(id) = at_press.part {
                            if !self.editor.sel_parts.contains(&id) {
                                self.editor.sel_parts = vec![id];
                                self.editor.sel_wires.clear();
                            }
                            self.start_move(origin);
                        } else if let Some(index) = at_press.wire {
                            if !self.editor.sel_wires.contains(&index) {
                                self.editor.sel_wires = vec![index];
                                self.editor.sel_parts.clear();
                            }
                            self.start_move(origin);
                        } else {
                            self.editor.drag = Drag::Marquee { start: (x, y) };
                        }
                    }
                }
                if response.dragged_by(PointerButton::Primary) {
                    if let (Drag::Move { .. }, Some(now)) = (&self.editor.drag, snapped) {
                        self.continue_move(now);
                    }
                }
                if response.drag_stopped_by(PointerButton::Primary) {
                    if let (Drag::Marquee { start }, Some(end)) = (self.editor.drag.clone(), world)
                    {
                        self.finish_marquee(start, end);
                    }
                    self.editor.drag = Drag::None;
                }

                if response.clicked_by(PointerButton::Primary) {
                    if let Some(pin) = hit.pin.filter(|_| hit.part.is_none()) {
                        self.editor.wire_from = Some(pin);
                        self.editor.tool = Tool::Wire;
                    } else if let Some(id) = hit.part {
                        if shift {
                            if let Some(index) =
                                self.editor.sel_parts.iter().position(|other| *other == id)
                            {
                                self.editor.sel_parts.remove(index);
                            } else {
                                self.editor.sel_parts.push(id);
                            }
                        } else {
                            self.editor.sel_parts = vec![id];
                            self.editor.sel_wires.clear();
                        }
                        // A click throws a switch.
                        if let Some(PartKind::Switch { closed }) =
                            self.doc.part_mut(id).map(|part| &mut part.kind)
                        {
                            *closed = !*closed;
                            self.update_part(id);
                            self.sound(Sound::Switch);
                        }
                    } else if let Some(index) = hit.wire {
                        if !shift {
                            self.editor.clear_selection();
                        }
                        if !self.editor.sel_wires.contains(&index) {
                            self.editor.sel_wires.push(index);
                        }
                    } else {
                        self.editor.clear_selection();
                    }
                }
            }
            Tool::Wire => {
                if let (Some(from), Some(now)) = (self.editor.wire_from, snapped) {
                    // The first move away from the start decides which way the corner goes.
                    let (dx, dy) = ((now.x - from.x).abs(), (now.y - from.y).abs());
                    if dx + dy == 1 || (dx == 0) != (dy == 0) {
                        self.editor.wire_horizontal_first = dx >= dy;
                    }
                }
                let released =
                    response.drag_stopped_by(PointerButton::Primary) && self.editor.wire_from.is_some();
                if response.drag_started_by(PointerButton::Primary) && self.editor.wire_from.is_none()
                {
                    self.editor.wire_from = press_snapped;
                }
                if response.clicked_by(PointerButton::Primary) || released {
                    if let Some(now) = snapped {
                        match self.editor.wire_from {
                            None => self.editor.wire_from = Some(now),
                            Some(from) if from != now => {
                                let ends_here = self.doc.is_connection_point(now) || released;
                                self.commit_wire(from, now);
                                self.editor.wire_from = if ends_here { None } else { Some(now) };
                            }
                            Some(_) => self.editor.wire_from = None,
                        }
                    }
                }
            }
            Tool::Probe => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(at) = snapped {
                        self.toggle_probe(at);
                    }
                }
            }
            Tool::Place(kind) => {
                if response.clicked_by(PointerButton::Primary) {
                    if let Some(at) = snapped {
                        self.checkpoint();
                        let id = self.doc.add_part(
                            kind,
                            at,
                            self.editor.place_rot,
                            self.editor.place_flip,
                        );
                        self.editor.sel_parts = vec![id];
                        self.editor.sel_wires.clear();
                        self.editor.fresh_parts.push((id, self.clock));
                        self.sound(Sound::Place);
                        self.rebuild(true);
                    }
                }
            }
        }
    }

    /// Where the name and the value of every part are written, in the order of the parts:
    /// for each, the first of the places it may go that is clear of the other symbols, of
    /// the wires and of the lettering already placed; or, if none is clear, the one that
    /// covers least.
    fn place_labels(&self, painter: &Painter, view: View) -> Vec<Option<symbols::LabelPlace>> {
        let overlap = |a: &[f32; 4], b: &[f32; 4]| a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
        // What is in the way, each with how bad it is to write over it.
        let mut taken: Vec<([f32; 4], f32)> = Vec::new();
        for part in &self.doc.parts {
            let [x0, y0, x1, y1] = part.kind.body_rect();
            let (ax, ay) = part.place(x0, y0);
            let (bx, by) = part.place(x1, y1);
            taken.push(([ax.min(bx), ay.min(by), ax.max(bx), ay.max(by)], 3.0));
        }
        for wire in &self.doc.wires {
            let (ax, ay, bx, by) = (wire.a.x as f32, wire.a.y as f32, wire.b.x as f32, wire.b.y as f32);
            taken.push(([ax.min(bx) - 0.12, ay.min(by) - 0.12, ax.max(bx) + 0.12, ay.max(by) + 0.12], 2.0));
        }
        for probe in &self.doc.probes {
            let (x, y) = (probe.at.x as f32 + 0.55, probe.at.y as f32 - 0.75);
            taken.push(([x - 0.45, y - 0.45, x + 0.45, y + 0.45], 2.0));
        }

        let size = symbols::label_size(view);
        let line = size * 1.1 / view.zoom;
        let measure = |text: &str, font: egui::FontId| -> (f32, f32) {
            if text.is_empty() {
                return (0.0, 0.0);
            }
            let galley = painter.layout_no_wrap(text.to_owned(), font, Color32::WHITE);
            (galley.size().x / view.zoom, galley.size().y / view.zoom)
        };
        let mut places = Vec::with_capacity(self.doc.parts.len());
        for part in &self.doc.parts {
            if matches!(part.kind, PartKind::Ground | PartKind::Label { .. }) {
                places.push(None);
                continue;
            }
            let name = measure(&part.name, symbols::name_font(view));
            // A meter's reading changes all the time; its label is given room for the
            // longest one, so that it does not jump from side to side.
            let value_text = match part.kind {
                PartKind::Voltmeter | PartKind::Ammeter => "-888.8 mV".to_owned(),
                _ => part.kind.value_text(),
            };
            let value = measure(&value_text, symbols::value_font(view));
            let mut best: Option<(f32, symbols::LabelPlace, [[f32; 4]; 2])> = None;
            for (order, place) in symbols::label_places(part, line).into_iter().enumerate() {
                let areas = [
                    symbols::label_area(place.name, place.name_align, name),
                    symbols::label_area(place.value, place.value_align, value),
                ];
                // A place further down the list has to be clearly better to be taken.
                let mut cost = 0.4 * order as f32;
                for area in &areas {
                    if area[2] - area[0] <= 0.0 {
                        continue;
                    }
                    cost += taken
                        .iter()
                        .filter(|(other, _)| overlap(area, other))
                        .map(|(_, weight)| weight)
                        .sum::<f32>();
                }
                if best.as_ref().is_none_or(|(least, ..)| cost < *least) {
                    best = Some((cost, place, areas));
                }
            }
            if let Some((_, place, areas)) = best {
                taken.extend(areas.into_iter().map(|area| (area, 3.0)));
                places.push(Some(place));
            } else {
                places.push(None);
            }
        }
        places
    }

    fn draw_grid(&self, painter: &Painter, rect: Rect, fade: f32) {
        let view = self.editor.view;
        if view.zoom < 7.0 {
            return;
        }
        let (x0, y0) = view.to_world(rect.left_top());
        let (x1, y1) = view.to_world(rect.right_bottom());
        let mut mesh = egui::Mesh::default();
        let minor = theme::with_alpha(theme::GRID_DOT, fade);
        let major = theme::with_alpha(theme::GRID_DOT_MAJOR, fade);
        let size = (view.zoom * 0.045).clamp(0.7, 1.4);
        for gy in (y0.floor() as i32)..=(y1.ceil() as i32) {
            for gx in (x0.floor() as i32)..=(x1.ceil() as i32) {
                let on_major = gx.rem_euclid(5) == 0 && gy.rem_euclid(5) == 0;
                let center = view.to_screen(gx as f32, gy as f32);
                let half = if on_major { size * 1.5 } else { size };
                mesh.add_colored_rect(
                    Rect::from_center_size(center, egui::vec2(2.0 * half, 2.0 * half)),
                    if on_major { major } else { minor },
                );
            }
        }
        painter.add(Shape::mesh(mesh));
    }

    fn draw_schematic(
        &mut self,
        painter: &Painter,
        rect: Rect,
        hit: Hit,
        world: Option<(f32, f32)>,
        snapped: Option<P>,
        fade: f32,
    ) {
        let now = self.clock;
        self.editor.fresh_parts.retain(|(_, born)| now - born < SETTLE);
        self.editor.fresh_wires.retain(|(_, _, born)| now - born < SHINE);
        let mut painter = painter.with_clip_rect(rect);
        if fade < 1.0 {
            painter.set_opacity(fade);
        }
        let view = self.editor.view;
        self.draw_grid(&painter, rect, 1.0);
        // A circuit that has just been opened fades in over the grid.
        let appear = theme::ease_out(((now - self.editor.opened) / APPEAR) as f32);
        if appear < 1.0 {
            painter.set_opacity(fade * appear);
        }
        let painter = &painter;

        let live = self.is_live();
        let width = view.line_width() * 1.1;

        // Wires, coloured by voltage while the circuit is live.
        for segment in &self.netlist.segments {
            let a = view.to_screen(segment.a.x as f32, segment.a.y as f32);
            let b = view.to_screen(segment.b.x as f32, segment.b.y as f32);
            let selected = self.editor.sel_wires.contains(&segment.wire);
            let hovered = hit.wire == Some(segment.wire) && hit.part.is_none();
            let mut color = theme::with_alpha(theme::SYMBOL, 0.75);
            if live {
                let volts = self.net_voltage(segment.net);
                color = theme::voltage_color(volts, self.volt_scale);
            }
            if selected {
                painter.line_segment([a, b], Stroke::new(width + 4.0, theme::with_alpha(theme::GOLD, 0.35)));
                color = theme::GOLD;
            } else if hovered {
                color = theme::mix(color, Color32::WHITE, 0.45);
            }
            painter.line_segment([a, b], Stroke::new(width, color));
        }
        // A wire that has just been drawn shines for a moment: it took.
        for (from, to, born) in &self.editor.fresh_wires {
            let left = 1.0 - ((now - born) / SHINE) as f32;
            painter.line_segment(
                [
                    view.to_screen(from.x as f32, from.y as f32),
                    view.to_screen(to.x as f32, to.y as f32),
                ],
                Stroke::new(
                    width + 3.0 * left,
                    theme::with_alpha(Color32::WHITE, 0.85 * left * left),
                ),
            );
        }

        // Charge on the move.
        if live {
            let spacing = crate::app::DOT_SPACING;
            let radius = (view.zoom * 0.08).clamp(1.4, 2.8);
            for (index, segment) in self.netlist.segments.iter().enumerate() {
                let amps = self.seg_current.get(index).copied().unwrap_or(0.0).abs();
                if amps < 2e-7 {
                    continue;
                }
                let strength = ((amps.log10() + 6.7) / 2.2).clamp(0.0, 1.0);
                let (ax, ay) = (segment.a.x as f32, segment.a.y as f32);
                let (dx, dy) = (segment.b.x as f32 - ax, segment.b.y as f32 - ay);
                let length = (dx * dx + dy * dy).sqrt();
                if length < 1e-3 {
                    continue;
                }
                let (ux, uy) = (dx / length, dy / length);
                // Dots sit at fixed places along the line the wire lies on, so they pass from
                // one piece of wire to the next without a jump.
                let along = ax * ux + ay * uy;
                let phase = self.seg_phase.get(index).copied().unwrap_or(0.0);
                let mut t = (phase - along).rem_euclid(spacing);
                while t <= length {
                    let center = view.to_screen(ax + ux * t, ay + uy * t);
                    painter.circle_filled(
                        center,
                        radius * 2.2,
                        theme::with_alpha(theme::GOLD, 0.13 * strength),
                    );
                    painter.circle_filled(
                        center,
                        radius,
                        theme::with_alpha(Color32::from_rgb(255, 232, 150), 0.35 + 0.65 * strength),
                    );
                    t += spacing;
                }
            }
        }

        for junction in &self.netlist.junctions {
            let color = if live {
                self.netlist
                    .point_net
                    .get(junction)
                    .map(|&net| theme::voltage_color(self.net_voltage(net), self.volt_scale))
                    .unwrap_or(theme::SYMBOL)
            } else {
                theme::SYMBOL
            };
            painter.circle_filled(
                view.to_screen(junction.x as f32, junction.y as f32),
                (view.zoom * 0.17).max(2.5),
                color,
            );
        }

        // Parts.
        let labels = if self.show_labels && view.zoom >= 9.0 {
            self.place_labels(painter, view)
        } else {
            Vec::new()
        };
        for (index, part) in self.doc.parts.iter().enumerate() {
            let style = PartStyle {
                selected: self.editor.sel_parts.contains(&part.id),
                hovered: hit.part == Some(part.id) && self.editor.drag == Drag::None,
                ghost: false,
                show_labels: self.show_labels,
                label: labels.get(index).copied().flatten(),
            };
            let state = self.states.get(&part.id).map(|state| &state.live);
            // A part that has just been put down settles: it comes in a little large and
            // faint, and is its own size within a fifth of a second.
            let born = self
                .editor
                .fresh_parts
                .iter()
                .find(|(id, _)| *id == part.id)
                .map(|(_, born)| *born);
            if let Some(born) = born {
                let settled = theme::ease_out(((now - born) / SETTLE) as f32);
                let scale = 1.09 - 0.09 * settled;
                let center = view.to_screen(part.pos.x as f32, part.pos.y as f32);
                let grown = View {
                    origin: center + (view.origin - center) * scale,
                    zoom: view.zoom * scale,
                };
                let mut faint = painter.clone();
                faint.set_opacity(fade * appear * (0.35 + 0.65 * settled));
                symbols::draw_part(&faint, grown, part, style, state.filter(|_| live));
            } else {
                symbols::draw_part(painter, view, part, style, state.filter(|_| live));
                if part.kind == PartKind::Oled && live {
                    if let Some(picture) = self.display_picture(part.id) {
                        symbols::draw_screen(painter, view, part, picture, symbols::SCREEN_LIT);
                    }
                }
            }
        }

        // Pins that still need a wire.
        for pin in &self.netlist.open_pins {
            painter.circle_stroke(
                view.to_screen(pin.x as f32, pin.y as f32),
                (view.zoom * 0.16).max(2.5),
                Stroke::new(1.2, theme::ORANGE),
            );
        }

        // Temperature warnings.
        if live {
            for part in &self.doc.parts {
                let Some(state) = self.states.get(&part.id) else {
                    continue;
                };
                if !state.live.stressed || part.burnt {
                    continue;
                }
                let at = view.to_screen(part.pos.x as f32 - 1.0, part.pos.y as f32 - 1.25);
                let size = (view.zoom * 0.38).clamp(5.0, 9.0);
                painter.add(Shape::convex_polygon(
                    vec![
                        at + egui::vec2(0.0, -size),
                        at + egui::vec2(size, size * 0.8),
                        at + egui::vec2(-size, size * 0.8),
                    ],
                    theme::ORANGE,
                    Stroke::NONE,
                ));
                painter.text(
                    at + egui::vec2(0.0, size * 0.2),
                    Align2::CENTER_CENTER,
                    "!",
                    theme::heading_bold(size * 1.5),
                    theme::CANVAS,
                );
                // Written away from the part, where it does not run into a probe or a name.
                painter.text(
                    at - egui::vec2(size + 5.0, 0.0),
                    Align2::RIGHT_CENTER,
                    format!("{:.0} °C", state.warmest),
                    theme::mono_medium(11.5),
                    theme::ORANGE,
                );
            }
        }

        // Scope probes.
        for probe in &self.doc.probes {
            let at = view.to_screen(probe.at.x as f32, probe.at.y as f32);
            let color = theme::CHANNELS[probe.channel % theme::CHANNELS.len()];
            let tip = at + egui::vec2(0.55, -0.75) * view.zoom;
            painter.line_segment([at, tip], Stroke::new(1.6, color));
            painter.circle_filled(at, (view.zoom * 0.13).max(2.2), color);
            let radius = (view.zoom * 0.36).clamp(7.0, 11.0);
            painter.circle_filled(tip, radius, color);
            painter.text(
                tip,
                Align2::CENTER_CENTER,
                format!("{}", probe.channel + 1),
                theme::heading_bold(radius * 1.45),
                theme::CANVAS,
            );
        }

        // What the active tool is about to do.
        match (&self.editor.tool, snapped) {
            (Tool::Place(kind), Some(at)) if self.view_mode == ViewMode::Schematic => {
                let ghost = crate::doc::Part {
                    id: 0,
                    kind: kind.clone(),
                    pos: at,
                    rot: self.editor.place_rot,
                    flip: self.editor.place_flip,
                    name: String::new(),
                    burnt: false,
                    chip: None,
                };
                symbols::draw_part(
                    painter,
                    view,
                    &ghost,
                    PartStyle {
                        ghost: true,
                        ..PartStyle::default()
                    },
                    None,
                );
            }
            (Tool::Wire, Some(now)) => {
                let marker = view.to_screen(now.x as f32, now.y as f32);
                let on_point = self.doc.is_connection_point(now);
                painter.circle_stroke(
                    marker,
                    view.zoom * 0.3,
                    Stroke::new(1.5, if on_point { theme::GREEN } else { theme::BLUE }),
                );
                if let Some(from) = self.editor.wire_from {
                    let points: Vec<Pos2> = self
                        .editor
                        .route(from, now)
                        .into_iter()
                        .map(|p| view.to_screen(p.x as f32, p.y as f32))
                        .collect();
                    painter.add(Shape::line(points, Stroke::new(width, theme::BLUE)));
                }
            }
            (Tool::Probe, Some(now)) => {
                let marker = view.to_screen(now.x as f32, now.y as f32);
                let valid = self.netlist.net_at(now).is_some();
                painter.circle_stroke(
                    marker,
                    view.zoom * 0.3,
                    Stroke::new(1.5, if valid { theme::GREEN } else { theme::TEXT_FAINT }),
                );
            }
            _ => {}
        }
        if let (Tool::Select, Some(pin)) = (&self.editor.tool, hit.pin.filter(|_| hit.part.is_none()))
        {
            // A pin under the pointer: a click starts a wire here.
            painter.circle_stroke(
                view.to_screen(pin.x as f32, pin.y as f32),
                view.zoom * 0.3,
                Stroke::new(1.5, theme::BLUE),
            );
        }
        if let (Drag::Marquee { start }, Some(end)) = (&self.editor.drag, world) {
            let area = Rect::from_two_pos(
                view.to_screen(start.0, start.1),
                view.to_screen(end.0, end.1),
            );
            painter.rect_filled(area, 2.0, theme::with_alpha(theme::BLUE, 0.1));
            painter.rect_stroke(area, 2.0, Stroke::new(1.0, theme::BLUE), StrokeKind::Inside);
        }

        // Readings under the pointer.
        if live && self.editor.drag == Drag::None && self.editor.tool == Tool::Select {
            if let Some((x, y)) = world {
                let anchor = view.to_screen(x, y) + egui::vec2(16.0, 14.0);
                if let Some(id) = hit.part {
                    if let Some(lines) = self.part_readout(id) {
                        tooltip(painter, rect, anchor, &lines);
                    }
                } else if let Some(wire) = hit.wire {
                    if let Some(segment) = self.netlist.segments.iter().find(|s| s.wire == wire) {
                        let volts = self.net_voltage(segment.net);
                        let amps = self
                            .netlist
                            .segments
                            .iter()
                            .zip(&self.seg_current)
                            .filter(|(s, _)| s.wire == wire)
                            .map(|(_, current)| current.abs())
                            .fold(0.0f32, f32::max);
                        tooltip(
                            painter,
                            rect,
                            anchor,
                            &[
                                (format_reading(volts as f64, "V"), theme::TEXT),
                                (
                                    format!("carrying {}", format_reading(amps as f64, "A")),
                                    theme::TEXT_DIM,
                                ),
                            ],
                        );
                    }
                }
            }
        }
    }

    /// The lines of the readout shown when the pointer rests on a part.
    pub(crate) fn part_readout(&self, id: PartId) -> Option<Vec<(String, Color32)>> {
        let part = self.doc.part(id)?;
        let state = self.states.get(&id)?;
        let live = &state.live;
        let mut lines = vec![(
            format!("{}  {}", part.name, part.kind.value_text()),
            Color32::WHITE,
        )];
        if part.burnt {
            lines.push(("Burnt out: an open circuit now.".to_owned(), theme::RED));
            return Some(lines);
        }
        if matches!(part.kind, PartKind::Board { .. }) {
            if let Some(view) = self.board_view(id) {
                match &view.fault {
                    Some(fault) => lines.push((fault.clone(), theme::RED)),
                    None if view.supply.restless => lines.push(("It begins again and again: its supply keeps giving way".to_owned(), theme::RED)),
                    None if !view.supply.powered => lines.push((format!("Its chip has stopped: its 5 V is at {:.2} V", view.supply.rail.max(0.0)), theme::RED)),
                    None => lines.push((format!("Its program has run for {:.1} s", view.seconds), theme::TEXT)),
                }
                let driven = view.drives.iter().filter(|drive| **drive >= 2).count();
                lines.push((format!("{driven} {} driven, the rest listening", if driven == 1 { "pin" } else { "pins" }), theme::TEXT_DIM));
            }
            return Some(lines);
        }
        if matches!(part.kind, PartKind::Esp { .. }) {
            if let Some(view) = self.esp_view(id) {
                match &view.state {
                    crate::esplive::EspState::NoProgram(why) => lines.push((why.clone(), theme::RED)),
                    crate::esplive::EspState::Held => lines.push(("Held in reset".to_owned(), theme::TEXT_DIM)),
                    crate::esplive::EspState::Download => lines.push(("Started with BOOT held: it waits for a program".to_owned(), theme::GOLD)),
                    _ if view.supply.restless => lines.push(("It starts again and again: its supply keeps giving way".to_owned(), theme::RED)),
                    crate::esplive::EspState::Restarting => lines.push(("Its sketch crashed: it is starting again".to_owned(), theme::RED)),
                    crate::esplive::EspState::NoSupply => lines.push((format!("Its chip has stopped: its 3.3 V is at {:.2} V", view.supply.rail.max(0.0)), theme::RED)),
                    crate::esplive::EspState::Running => lines.push((format!("Its sketch has run for {:.1} s", view.seconds), theme::TEXT)),
                }
                let driven = view.drives.iter().filter(|drive| matches!(**drive, 2 | 3 | 5)).count();
                lines.push((format!("{driven} {} driven, the rest listening", if driven == 1 { "pin" } else { "pins" }), theme::TEXT_DIM));
                // The last thing it said.
                if let Some(said) = view.serial.lines().rev().find(|line| !line.trim().is_empty()) {
                    let short: String = said.chars().take(60).collect();
                    lines.push((short, theme::GREEN));
                }
            }
            return Some(lines);
        }
        // What a meter on it shows: its mean or its RMS where the circuit is somewhere
        // else in every frame (`reading.rs`), and then it is said which.
        let read = &live.read;
        let how = |how: crate::reading::How| match how {
            crate::reading::How::Now => "",
            crate::reading::How::Mean => " mean",
            crate::reading::How::Rms => " RMS",
        };
        if part.kind.pins().len() == 2 {
            lines.push((
                format!(
                    "{}{} across, {}{} through",
                    format_reading(f64::from(read.volts), "V"),
                    how(read.volts_how),
                    format_reading(f64::from(read.amps), "A"),
                    how(read.amps_how)
                ),
                theme::TEXT,
            ));
        } else {
            for (index, pin) in part.kind.pins().iter().enumerate().take(crate::symbols::LEGS) {
                lines.push((
                    format!(
                        "{}: {}, {}",
                        pin.name,
                        format_reading(f64::from(read.leg_volts[index]), "V"),
                        format_reading(f64::from(read.leg_amps[index]), "A")
                    ),
                    theme::TEXT,
                ));
            }
            if read.averaged {
                lines.push(("These are means: it changes faster than can be followed".to_owned(), theme::TEXT_DIM));
            }
        }
        if part.kind.thermal().is_some() {
            lines.push((
                format!(
                    "{} as heat, about {:.0} °C",
                    format_reading(f64::from(read.watts), "W"),
                    live.temp
                ),
                if live.stressed {
                    theme::ORANGE
                } else {
                    theme::TEXT_DIM
                },
            ));
        }
        Some(lines)
    }

    /// Smoke and messages, drawn over whichever view is showing.
    fn overlays(&mut self, painter: &Painter, rect: Rect) {
        let painter = &painter.with_clip_rect(rect);
        let now = self.clock;
        self.smoke.retain(|puff| now - puff.born < 2.2);
        for puff in &self.smoke {
            let age = (now - puff.born) as f32;
            if age < 0.0 {
                continue;
            }
            let Some(base) = self.world_to_screen(puff.at.0, puff.at.1, 0.6 + age * 2.2) else {
                continue;
            };
            let drift = (puff.seed * 9.0 + age * 2.4).sin() * 9.0 * age + puff.seed * 22.0 - 11.0;
            let rise = if self.view_blend < 0.5 {
                -age * 34.0 * (0.6 + puff.seed)
            } else {
                0.0
            };
            let alpha = (1.0 - age / 2.2).powi(2) * 0.5;
            let radius = 5.0 + age * 15.0 * (0.6 + puff.seed);
            painter.circle_filled(
                base + egui::vec2(drift, rise),
                radius,
                theme::with_alpha(Color32::from_rgb(150, 150, 156), alpha * 0.55),
            );
        }

        self.toasts.retain(|toast| now - toast.born < 6.0);
        let mut bottom = rect.bottom() - 14.0;
        for toast in self.toasts.iter().rev() {
            let age = (now - toast.born) as f32;
            let alpha = (age / 0.2).min(1.0) * ((6.0 - age) / 0.6).clamp(0.0, 1.0);
            let galley = painter.layout(
                toast.text.clone(),
                theme::body(13.0),
                theme::with_alpha(theme::TEXT, alpha),
                (rect.width() - 80.0).max(120.0),
            );
            // Kisla says it: pleased with good news, worried by bad.
            let size = egui::vec2(galley.size().x + 62.0, (galley.size().y + 16.0).max(42.0));
            let rise = 10.0 * (1.0 - theme::ease_out(age / 0.2));
            let area = Rect::from_min_size(
                Pos2::new(rect.center().x - 0.5 * size.x, bottom - size.y + rise),
                size,
            );
            painter.rect_filled(area, 10.0, theme::with_alpha(theme::PANEL_RAISED, 0.96 * alpha));
            let tile = Rect::from_center_size(area.left_center() + egui::vec2(23.0, 0.0), egui::vec2(36.0, 34.0));
            painter.rect_filled(tile, 9.0, theme::with_alpha(theme::mix(Color32::from_rgb(38, 40, 52), toast.color, 0.22), alpha));
            let mut pose = if toast.color == theme::RED {
                mascot::Act::Worry.pose(now)
            } else {
                mascot::Act::Idle.pose(now)
            };
            if toast.color == theme::GREEN {
                pose.mouth = mascot::Mouth::Grin;
                if pose.eyes != mascot::Eyes::Closed {
                    pose.eyes = mascot::Eyes::Happy;
                }
            }
            mascot::portrait(&painter.with_clip_rect(tile), tile.translate(egui::vec2(0.0, 2.0)), &pose, alpha);
            painter.rect_stroke(
                tile,
                9.0,
                Stroke::new(1.2, theme::with_alpha(toast.color, 0.9 * alpha)),
                StrokeKind::Inside,
            );
            painter.galley(
                Pos2::new(area.left() + 50.0, (area.center().y - 0.5 * galley.size().y).round()),
                galley,
                theme::TEXT,
            );
            bottom -= size.y + 6.0;
        }
    }

    /// Keys that act on the canvas.
    pub(crate) fn canvas_keys(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        let pressed = |key: Key| ctx.input(|input| input.key_pressed(key) && !input.modifiers.command);
        self.clip_keys(ctx);
        if pressed(Key::Delete) || pressed(Key::Backspace) {
            self.delete_selection();
        }
        if pressed(Key::R) {
            self.rotate_selection();
        }
        if pressed(Key::X) {
            self.mirror_selection();
        }
        if pressed(Key::W) {
            self.editor.tool = Tool::Wire;
            self.editor.wire_from = None;
        }
        if pressed(Key::P) {
            self.editor.tool = Tool::Probe;
        }
        if pressed(Key::V) {
            self.editor.tool = Tool::Select;
        }
        if pressed(Key::F) || pressed(Key::Home) {
            self.editor.fitted = false;
        }
        if pressed(Key::Escape) {
            if self.editor.wire_from.take().is_none() {
                if self.editor.tool == Tool::Select {
                    self.editor.clear_selection();
                }
                self.editor.tool = Tool::Select;
            }
        }
    }
}

/// A small box of text next to the pointer.
pub(crate) fn tooltip(painter: &Painter, bounds: Rect, anchor: Pos2, lines: &[(String, Color32)]) {
    let galleys: Vec<_> = lines
        .iter()
        .enumerate()
        .map(|(index, (text, color))| {
            let font = if index == 0 {
                theme::heading(14.5)
            } else {
                theme::body(12.0)
            };
            painter.layout_no_wrap(text.clone(), font, *color)
        })
        .collect();
    let width = galleys.iter().map(|g| g.size().x).fold(0.0, f32::max);
    let height: f32 = galleys.iter().map(|g| g.size().y + 2.0).sum();
    let mut area = Rect::from_min_size(anchor, egui::vec2(width + 18.0, height + 12.0));
    if area.right() > bounds.right() - 4.0 {
        area = area.translate(egui::vec2(bounds.right() - 4.0 - area.right(), 0.0));
    }
    if area.bottom() > bounds.bottom() - 4.0 {
        area = area.translate(egui::vec2(0.0, -area.height() - 28.0));
    }
    painter.rect_filled(
        area.translate(egui::vec2(0.0, 3.0)).expand(1.0),
        9.0,
        Color32::from_black_alpha(70),
    );
    painter.rect_filled(area, 8.0, theme::PANEL_HOVER);
    let mut y = area.top() + 6.0;
    for galley in galleys {
        let step = galley.size().y + 2.0;
        painter.galley(Pos2::new(area.left() + 9.0, y), galley, theme::TEXT);
        y += step;
    }
}
