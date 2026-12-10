//! The 3D view: the same circuit as real parts on a board, lit, working and, in thermal mode,
//! seen through a thermal camera.

mod antenna;
mod mesh;
mod parts;
mod render;
mod silk;
mod units;

use crate::app::{App, ViewMode, DOT_SPACING};
use crate::doc::{PartId, PartKind, AMBIENT_C};
use crate::symbols;
use crate::theme;
use eframe::egui_wgpu::wgpu;
use egui::{Align2, Color32, Painter, Pos2, Rect, Response, Stroke, StrokeKind, Ui};
use glam::{Mat4, Vec3, Vec4};
use mesh::{Material, MeshBuilder, Vertex, MAX_PARTS, PART_WIRE};
use parts::PartSlot;
use render::{Globals, Renderer};

/// Vertical field of view.
const FOV: f32 = 0.56;

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub target: Vec3,
    /// Angle around the board; 0 looks from the front, where the bottom of the schematic is.
    pub yaw: f32,
    /// Angle above the board; a quarter turn looks straight down.
    pub pitch: f32,
    pub distance: f32,
}

impl Camera {
    fn eye(&self) -> Vec3 {
        self.target
            + self.distance
                * Vec3::new(
                    self.pitch.cos() * self.yaw.sin(),
                    self.pitch.sin(),
                    self.pitch.cos() * self.yaw.cos(),
                )
    }

    fn right(&self) -> Vec3 {
        Vec3::new(self.yaw.cos(), 0.0, -self.yaw.sin())
    }

    /// The direction "into the picture" along the board.
    fn ahead(&self) -> Vec3 {
        Vec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos())
    }

    fn view_proj(&self, aspect: f32) -> Mat4 {
        let eye = self.eye();
        let forward = (self.target - eye).normalize();
        // Derived from the side vector, so that looking straight down has a defined "up".
        let up = self.right().cross(forward).normalize();
        let near = (self.distance * 0.02).clamp(0.3, 4.0);
        Mat4::perspective_rh(FOV, aspect, near, 2000.0) * Mat4::look_to_rh(eye, forward, up)
    }

    fn mix(&self, other: &Camera, amount: f32) -> Camera {
        let blend = |a: f32, b: f32| a + (b - a) * amount;
        Camera {
            target: self.target.lerp(other.target, amount),
            yaw: blend(self.yaw, other.yaw),
            pitch: blend(self.pitch, other.pitch),
            distance: blend(self.distance, other.distance),
        }
    }
}

pub struct View3d {
    renderer: Option<Renderer>,
    /// The revision of the circuit that the board geometry was built from.
    built: Option<u64>,
    slots: Vec<PartSlot>,
    board: [f32; 4],
    /// The view as the user has turned it.
    camera: Camera,
    framed: bool,
    /// Of the last frame, for placing labels and for picking.
    view_proj: Mat4,
    viewport: Rect,
    hover: Option<PartId>,
    traces: MeshBuilder,
    /// The thermal camera was the last 3D view shown; kept while fading back to the schematic.
    thermal: bool,
    /// Top of the thermal colour scale, °C.
    scale_top: f32,
    /// Why the 3D view cannot be shown with this graphics driver, if it cannot.
    failure: Option<String>,
    /// The radio bench in space, which is shown through the same renderer.
    space: antenna::Space,
}

impl Default for View3d {
    fn default() -> Self {
        Self {
            renderer: None,
            built: None,
            slots: Vec::new(),
            board: [-6.0, -4.0, 6.0, 4.0],
            camera: Camera {
                target: Vec3::ZERO,
                yaw: -0.5,
                pitch: 0.8,
                distance: 40.0,
            },
            framed: false,
            view_proj: Mat4::IDENTITY,
            viewport: Rect::NOTHING,
            hover: None,
            traces: MeshBuilder::new(),
            thermal: false,
            scale_top: 60.0,
            failure: None,
            space: antenna::Space::default(),
        }
    }
}

fn smooth(amount: f32) -> f32 {
    let amount = amount.clamp(0.0, 1.0);
    amount * amount * (3.0 - 2.0 * amount)
}

fn linear(color: Color32) -> [f32; 3] {
    let channel = |value: u8| (value as f32 / 255.0).powf(2.2);
    [channel(color.r()), channel(color.g()), channel(color.b())]
}

impl View3d {
    /// Where a point of the scene is on screen. `y` is the height above the board.
    pub fn project(&self, x: f32, y: f32, z: f32) -> Option<Pos2> {
        let clip = self.view_proj * Vec4::new(x, y, z, 1.0);
        if clip.w <= 1e-4 {
            return None;
        }
        let (nx, ny) = (clip.x / clip.w, clip.y / clip.w);
        Some(Pos2::new(
            self.viewport.left() + (nx * 0.5 + 0.5) * self.viewport.width(),
            self.viewport.top() + (0.5 - ny * 0.5) * self.viewport.height(),
        ))
    }

    pub fn is_animating(&self) -> bool {
        false
    }

    /// Sets up the renderer, if that has not been done. It is watched for errors: an old
    /// driver that lacks something gets a message instead of a crash, and the schematic keeps
    /// working.
    pub fn prepare(&mut self, state: &eframe::egui_wgpu::RenderState) {
        if self.renderer.is_none() && self.failure.is_none() {
            state.device.push_error_scope(wgpu::ErrorFilter::Validation);
            let renderer = Renderer::new(&state.device);
            match pollster::block_on(state.device.pop_error_scope()) {
                None => self.renderer = Some(renderer),
                Some(error) => self.failure = Some(error.to_string()),
            }
        }
    }

    /// A different circuit is on the board: look at the whole of it again.
    pub fn reframe(&mut self) {
        self.framed = false;
    }

    /// Turns the camera to show the whole board from in front and above, from as near as
    /// keeps all of it in a picture of the given shape.
    fn frame(&mut self, aspect: f32) {
        let [x0, z0, x1, z1] = self.board;
        let tallest = self.slots.iter().map(|slot| slot.top).fold(1.0, f32::max);
        let mut camera = Camera {
            target: Vec3::new(0.5 * (x0 + x1), 0.3, 0.5 * (z0 + z1)),
            yaw: -0.4,
            pitch: 0.72,
            distance: 1.0,
        };
        let corners: Vec<Vec3> = [x0, x1]
            .into_iter()
            .flat_map(|x| [z0, z1].into_iter().map(move |z| (x, z)))
            .flat_map(|(x, z)| {
                [-parts::BOARD_THICKNESS, tallest]
                    .into_iter()
                    .map(move |y| Vec3::new(x, y, z))
            })
            .collect();
        // Room is left around the board: more above, where the labels of the parts go.
        let fits = |camera: &Camera| {
            let view_proj = camera.view_proj(aspect);
            corners.iter().all(|corner| {
                let clip = view_proj * corner.extend(1.0);
                clip.w > 1e-3
                    && (clip.x / clip.w).abs() < 0.9
                    && clip.y / clip.w < 0.8
                    && clip.y / clip.w > -0.88
            })
        };
        let (mut near, mut far) = (2.0f32, 640.0f32);
        for _ in 0..24 {
            camera.distance = 0.5 * (near + far);
            if fits(&camera) {
                far = camera.distance;
            } else {
                near = camera.distance;
            }
        }
        camera.distance = far.clamp(5.0, 320.0);
        self.camera = camera;
        self.framed = true;
    }

    /// The ray into the scene that a point of the screen is the end of: where it begins,
    /// and which way it goes.
    fn ray(&self, pointer: Pos2) -> Option<(Vec3, Vec3)> {
        if self.viewport.width() < 1.0 {
            return None;
        }
        let nx = (pointer.x - self.viewport.left()) / self.viewport.width() * 2.0 - 1.0;
        let ny = 1.0 - (pointer.y - self.viewport.top()) / self.viewport.height() * 2.0;
        let inverse = self.view_proj.inverse();
        let near = inverse.project_point3(Vec3::new(nx, ny, 0.0));
        let far = inverse.project_point3(Vec3::new(nx, ny, 1.0));
        Some((near, (far - near).normalize()))
    }

    /// The part under a point of the screen, found by casting a ray into the scene.
    fn pick(&self, pointer: Pos2) -> Option<PartId> {
        let (near, direction) = self.ray(pointer)?;
        let mut best: Option<(f32, PartId)> = None;
        for slot in &self.slots {
            if let Some([x0, z0, x1, z1]) = slot.slab {
                // Where the ray passes through the box the module fills.
                let (low, high) = (Vec3::new(x0, 0.0, z0), Vec3::new(x1, slot.top.min(1.6), z1));
                let (mut enter, mut leave) = (0.0f32, f32::INFINITY);
                for axis in 0..3 {
                    let (from, way) = (near[axis], direction[axis]);
                    if way.abs() < 1e-6 {
                        if from < low[axis] || from > high[axis] {
                            enter = f32::INFINITY;
                        }
                        continue;
                    }
                    let (a, b) = ((low[axis] - from) / way, (high[axis] - from) / way);
                    enter = enter.max(a.min(b));
                    leave = leave.min(a.max(b));
                }
                // A part standing on the module is nearer, and wins.
                if enter <= leave && best.is_none_or(|(nearest, _)| enter < nearest) {
                    best = Some((enter, slot.id));
                }
                continue;
            }
            let radius = slot.radius.max(0.5 * slot.top);
            let center = slot.base + Vec3::Y * (0.5 * slot.top);
            let offset = center - near;
            let along = offset.dot(direction);
            let miss = (offset - direction * along).length();
            if along > 0.0 && miss < radius && best.is_none_or(|(nearest, _)| along < nearest) {
                best = Some((along, slot.id));
            }
        }
        best.map(|(_, id)| id)
    }
}

impl App {
    /// The button of a board of the ESP32 family that is under a point of the screen in 3D:
    /// where the ray through that point meets the height of the caps of the buttons.
    fn bench_button_at(&self, pointer: Pos2) -> Option<(PartId, crate::esp::Button)> {
        use crate::esp::Button;
        let (near, direction) = self.view3d.ray(pointer)?;
        if direction.y.abs() < 1e-4 {
            return None;
        }
        self.doc.parts.iter().rev().find_map(|part| {
            let PartKind::Esp { board, .. } = &part.kind else {
                return None;
            };
            let board = crate::esp::board(board);
            let placement = parts::placement(part);
            [Button::Boot, Button::Reset].into_iter().find_map(|button| {
                let (x, z) = board.button_at(button);
                let cap = placement.transform_point3(Vec3::new(x, parts::ESP_BUTTON_HEIGHT, z));
                let along = (cap.y - near.y) / direction.y;
                let met = near + direction * along;
                (along > 0.0 && (met - cap).length() < 0.6).then_some((part.id, button))
            })
        })
    }

    /// Where a button of a board of the ESP32 family is on the screen in 3D: for a script
    /// that presses it.
    pub(crate) fn bench_button_place(&self, part: &crate::doc::Part, button: crate::esp::Button) -> Option<Pos2> {
        let PartKind::Esp { board, .. } = &part.kind else {
            return None;
        };
        let (x, z) = crate::esp::board(board).button_at(button);
        let cap = parts::placement(part).transform_point3(Vec3::new(x, parts::ESP_BUTTON_HEIGHT, z));
        self.view3d.project(cap.x, cap.y, cap.z)
    }

    pub(crate) fn bench_ui(&mut self, ui: &mut Ui, response: &Response, painter: &Painter) {
        let rect = response.rect;
        let Some(state) = self.render_state.clone() else {
            painter.rect_filled(rect, 0.0, theme::CANVAS);
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "The 3D view needs a graphics driver with Vulkan, DirectX 12 or OpenGL ES 3.",
                theme::body(14.0),
                theme::TEXT_DIM,
            );
            return;
        };
        if self.view_mode != ViewMode::Schematic {
            self.view3d.thermal = self.view_mode == ViewMode::Thermal;
        }
        let thermal = self.view3d.thermal;
        let live = self.is_live();

        self.view3d.prepare(&state);
        let pixels = ui.ctx().pixels_per_point();
        let size = [
            ((rect.width() * pixels).round() as u32).clamp(16, 2560),
            ((rect.height() * pixels).round() as u32).clamp(16, 1600),
        ];
        if let Some(renderer) = &mut self.view3d.renderer {
            if renderer.needs_resize(size) {
                state.device.push_error_scope(wgpu::ErrorFilter::Validation);
                renderer.resize(&state, size);
                if let Some(error) = pollster::block_on(state.device.pop_error_scope()) {
                    self.view3d.failure = Some(error.to_string());
                    self.view3d.renderer = None;
                }
            }
        }
        if let Some(failure) = &self.view3d.failure {
            painter.rect_filled(rect, 0.0, theme::CANVAS);
            painter.text(
                rect.center() - egui::vec2(0.0, 14.0),
                Align2::CENTER_CENTER,
                "This graphics driver cannot show the 3D view. The schematic works as before.",
                theme::body(14.0),
                theme::TEXT,
            );
            let detail: String = failure.chars().take(160).collect();
            painter.text(
                rect.center() + egui::vec2(0.0, 12.0),
                Align2::CENTER_CENTER,
                detail,
                theme::mono(10.5),
                theme::TEXT_FAINT,
            );
            return;
        }

        let aspect = rect.width().max(1.0) / rect.height().max(1.0);
        // The board and the parts, rebuilt only when the circuit has changed.
        if self.view3d.built != Some(self.scene_rev) {
            let scene = parts::build(&self.doc);
            if let Some(renderer) = &mut self.view3d.renderer {
                renderer.set_board(
                    &state.device,
                    &scene.mesh.vertices,
                    &scene.mesh.opaque,
                    &scene.mesh.transparent,
                );
            }
            self.view3d.slots = scene.slots;
            self.view3d.board = scene.board;
            self.view3d.built = Some(self.scene_rev);
            self.view3d.space.forget();
            if !self.view3d.framed {
                self.view3d.frame(aspect);
            }
        }

        // Turning, panning and zooming, once the view has arrived in 3D.
        let settled = self.view_blend >= 0.999;
        // A button of a board is held down while the mouse button is, as on the schematic,
        // and the view is not turned by it.
        if settled && self.editor.pressed_board.is_none() && response.is_pointer_button_down_on() {
            let (down, origin, shift) = ui.ctx().input(|input| (input.pointer.primary_down(), input.pointer.press_origin(), input.modifiers.shift));
            if let Some((id, button)) = origin.filter(|_| down).and_then(|origin| self.bench_button_at(origin)) {
                self.board_button_down(id, button, shift);
            }
        }
        let pressing = self.editor.pressed_board.is_some();
        if settled {
            let camera = &mut self.view3d.camera;
            if response.dragged_by(egui::PointerButton::Primary) && !pressing {
                let delta = response.drag_delta();
                camera.yaw -= delta.x * 0.0075;
                camera.pitch = (camera.pitch + delta.y * 0.0075).clamp(0.12, 1.55);
            }
            if response.dragged_by(egui::PointerButton::Secondary)
                || response.dragged_by(egui::PointerButton::Middle)
            {
                let delta = response.drag_delta();
                let scale = camera.distance * 2.0 * (0.5 * FOV).tan() / rect.height().max(1.0);
                camera.target += (camera.ahead() * delta.y - camera.right() * delta.x) * scale;
            }
            if response.hovered() {
                let scroll = ui.ctx().input(|input| input.smooth_scroll_delta.y);
                let pinch = ui.ctx().input(|input| input.zoom_delta());
                camera.distance =
                    (camera.distance * (-scroll * 0.0018).exp() / pinch).clamp(5.0, 320.0);
            }
            if response.double_clicked() {
                self.view3d.frame(aspect);
            }
        }

        // The camera glides from a top view that lines up with the schematic to the user's view.
        let view = self.editor.view;
        let (center_x, center_y) = view.to_world(rect.center());
        let aligned = Camera {
            target: Vec3::new(center_x, 0.0, center_y),
            yaw: 0.0,
            pitch: std::f32::consts::FRAC_PI_2,
            distance: rect.height() / view.zoom / (2.0 * (0.5 * FOV).tan()),
        };
        let travel = smooth((self.view_blend - 0.12) / 0.88);
        let camera = aligned.mix(&self.view3d.camera, travel);
        let view_proj = camera.view_proj(aspect);
        let eye = camera.eye();
        self.view3d.view_proj = view_proj;
        self.view3d.viewport = rect;

        // Pointing at parts.
        let pointer = response.hover_pos();
        self.view3d.hover = pointer
            .filter(|_| settled && !response.dragged())
            .and_then(|pointer| self.view3d.pick(pointer));
        if settled && response.clicked() {
            match self.view3d.hover {
                Some(id) => {
                    self.editor.sel_parts = vec![id];
                    self.editor.sel_wires.clear();
                    if let Some(PartKind::Switch { closed }) =
                        self.doc.part_mut(id).map(|part| &mut part.kind)
                    {
                        *closed = !*closed;
                        self.update_part(id);
                        self.sound(crate::sound::Sound::Switch);
                    }
                }
                None => self.editor.clear_selection(),
            }
        }

        // What changes from frame to frame.
        let mut globals: Globals = bytemuck::Zeroable::zeroed();
        globals.view_proj = view_proj.to_cols_array();
        globals.camera_pos = [eye.x, eye.y, eye.z, 1.0];
        let to_light = Vec3::new(-0.42, 0.86, 0.3).normalize();
        let [x0, z0, x1, z1] = self.view3d.board;
        let middle = Vec3::new(0.5 * (x0 + x1), 0.0, 0.5 * (z0 + z1));
        let reach = 0.5 * ((x1 - x0).powi(2) + (z1 - z0).powi(2)).sqrt() + 8.0;
        let light_view = Mat4::look_at_rh(middle + to_light * reach * 2.0, middle, Vec3::Y);
        let light_proj = Mat4::orthographic_rh(-reach, reach, -reach, reach, 0.1, reach * 4.0);
        globals.light_view_proj = (light_proj * light_view).to_cols_array();
        globals.light_dir = [to_light.x, to_light.y, to_light.z, 0.86];
        globals.light_color = [3.3, 3.15, 2.95, 1.0];

        // Parts rise out of the board as the view opens, from left to right, each landing
        // with a little overshoot: the one staged moment of the application.
        let opening = ((self.view_blend - 0.3) / 0.7).clamp(0.0, 1.0);
        let span = (x1 - x0).max(1.0);
        let mut spots = 0usize;

        let mut hottest = AMBIENT_C as f32;
        let mut hot: Vec<[f32; 4]> = Vec::new();
        let mut lights = 0usize;
        for (index, slot) in self.view3d.slots.iter().enumerate() {
            let wave = 0.45 * (slot.base.x - x0) / span;
            let risen = theme::ease_out_back((opening * 1.45 - wave).clamp(0.0, 1.0));
            if index < MAX_PARTS {
                globals.rise[index + 1] = [risen, 0.0, 0.0, 0.0];
            }
            if slot.footprint > 0.0 && spots < 64 {
                globals.spots[spots] = [slot.base.x, slot.base.z, slot.footprint, 0.42 * risen.min(1.0)];
                spots += 1;
            }
            let state = self.states.get(&slot.id).filter(|_| live);
            let part = self.doc.part(slot.id);
            let burnt = part.is_some_and(|part| part.burnt);
            let temp = state.map_or(AMBIENT_C as f32, |state| state.live.temp);
            let glow = state.map_or(0.0, |state| state.live.glow);
            hottest = hottest.max(temp);
            if temp > AMBIENT_C as f32 + 1.5 {
                hot.push([slot.base.x, 0.0, slot.base.z, temp - AMBIENT_C as f32]);
            }
            let highlight = if self.editor.sel_parts.contains(&slot.id) {
                1.0
            } else if self.view3d.hover == Some(slot.id) {
                0.4
            } else {
                0.0
            };
            if index < MAX_PARTS {
                // An LED's own glow follows its current; everything else that gives off light,
                // such as a meter's display, is simply on. The light of a board that says
                // it has power is dark while the board has too little to run on.
                let board = part.is_some_and(|part| matches!(part.kind, PartKind::Board { .. } | PartKind::Esp { .. }));
                let low = board && state.is_some_and(|state| state.live.unit[symbols::BOARD_LOW] > 0.5);
                let emission = if slot.light.is_some() {
                    glow
                } else if low {
                    0.0
                } else {
                    1.0
                };
                globals.parts[index + 1] =
                    [emission, temp, if burnt { 1.0 } else { 0.0 }, highlight];
            }
            if let Some((position, rgb)) = slot.light {
                if glow > 0.02 && !burnt && lights < 16 {
                    globals.lights_pos[lights] = [position.x, position.y, position.z, 16.0];
                    let power = 2.6 * glow;
                    globals.lights_col[lights] = [rgb[0] * power, rgb[1] * power, rgb[2] * power, 0.0];
                    lights += 1;
                }
            }
            // The light of a board of the ESP32 family throws a little of its own too.
            if let (Some(part), true) = (part, glow > 0.02) {
                if let (PartKind::Esp { board, .. }, true) = (&part.kind, lights < 16) {
                    let (x, z) = crate::esp::board(board).light();
                    let position = parts::placement(part).transform_point3(Vec3::new(x, parts::ESP_LIGHT_HEIGHT + 0.5, z));
                    let colour = self.states.get(&part.id).map_or([0.25, 0.5, 1.0], |state| [state.live.unit[0], state.live.unit[1], state.live.unit[2]]);
                    globals.lights_pos[lights] = [position.x, position.y, position.z, 9.0];
                    let power = 0.9 * glow.min(1.2);
                    globals.lights_col[lights] = [colour[0] * power, colour[1] * power, colour[2] * power, 0.0];
                    lights += 1;
                }
            }
            // The light a board has on pin 13 throws a little of its own on the board.
            if let (Some(part), true) = (part.filter(|part| matches!(part.kind, PartKind::Board { .. })), glow > 0.02) {
                if lights < 16 {
                    let (x, y, z) = parts::NANO_LIGHT;
                    let position = parts::placement(part).transform_point3(Vec3::new(x, y + 0.5, z));
                    globals.lights_pos[lights] = [position.x, position.y, position.z, 9.0];
                    let power = 0.9 * glow;
                    globals.lights_col[lights] = [1.0 * power, 0.72 * power, 0.2 * power, 0.0];
                    lights += 1;
                }
            }
        }
        globals.parts[0] = [1.0, AMBIENT_C as f32, 0.0, 0.0];
        globals.parts[PART_WIRE] = [1.0, AMBIENT_C as f32, 0.0, 0.0];
        globals.parts[mesh::PART_DESK] = [0.0, AMBIENT_C as f32, 0.0, 0.0];
        hot.sort_by(|a, b| b[3].total_cmp(&a[3]));
        hot.truncate(32);
        for (slot, spot) in globals.hot.iter_mut().zip(&hot) {
            *slot = *spot;
        }
        globals.counts = [lights as u32, hot.len() as u32, spots as u32, 0];

        // The thermal scale reaches the hottest part, in steps that do not jitter.
        let wanted = ((hottest * 1.08 / 20.0).ceil() * 20.0).max(60.0);
        if wanted > self.view3d.scale_top || wanted < self.view3d.scale_top * 0.6 {
            self.view3d.scale_top = wanted;
        }
        let scale_top = self.view3d.scale_top;
        globals.params = [
            if thermal { 1.0 } else { 0.0 },
            AMBIENT_C as f32,
            scale_top,
            self.clock as f32,
        ];
        let background = if thermal {
            linear(theme::thermal_color(0.0))
        } else {
            linear(theme::CANVAS)
        };
        globals.fog = [background[0], background[1], background[2], 1.0 / 240.0];

        self.build_traces(live, thermal);
        if live && !thermal {
            self.build_lights();
        }

        let post = if thermal {
            [0.0, 1.0, 1.0, 0.25]
        } else {
            [0.8, 1.0, 0.0, 0.4]
        };
        let mut texture = None;
        if let Some(renderer) = &mut self.view3d.renderer {
            renderer.set_traces(
                &state.device,
                &state.queue,
                &self.view3d.traces.vertices,
                &self.view3d.traces.opaque,
            );
            // What is seen through, of what changes with every picture: the disc a
            // propeller sweeps when it turns too fast to be followed.
            if self.view3d.traces.transparent.is_empty() {
                renderer.set_waves(&state.device, &state.queue, &[], &[]);
            } else {
                renderer.set_waves(&state.device, &state.queue, &self.view3d.traces.vertices, &self.view3d.traces.transparent);
            }
            renderer.render(
                &state.device,
                &state.queue,
                &globals,
                post,
                [
                    background[0] as f64,
                    background[1] as f64,
                    background[2] as f64,
                ],
            );
            texture = renderer.texture_id;
        }
        if let Some(texture) = texture {
            painter.image(
                texture,
                rect,
                Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            painter.rect_filled(rect, 0.0, theme::CANVAS);
        }

        let presence = smooth((self.view_blend - 0.6) / 0.4);
        if presence > 0.01 {
            self.bench_overlay(painter, rect, thermal, live, scale_top, presence);
        }
    }

    /// The copper traces, with pulses of light running along them where current flows.
    fn build_traces(&mut self, live: bool, thermal: bool) {
        let traces = &mut self.view3d.traces;
        traces.vertices.clear();
        traces.opaque.clear();
        traces.transparent.clear();
        let copper = linear(Color32::from_rgb(224, 178, 84));
        let height = parts::COPPER + 0.004;
        let half_width = 0.15;
        let vertex = |traces: &mut MeshBuilder, x: f32, z: f32, emission: f32| -> u32 {
            traces.vertices.push(Vertex {
                pos: [x, height, z],
                normal: [0.0, 1.0, 0.0],
                color: [copper[0], copper[1], copper[2], 1.0],
                mat: [1.0, 0.34, emission, PART_WIRE as f32],
            });
            (traces.vertices.len() - 1) as u32
        };
        for (index, segment) in self.netlist.segments.iter().enumerate() {
            let (ax, az) = (segment.a.x as f32, segment.a.y as f32);
            let (dx, dz) = (segment.b.x as f32 - ax, segment.b.y as f32 - az);
            let length = (dx * dx + dz * dz).sqrt();
            if length < 1e-3 {
                continue;
            }
            let (ux, uz) = (dx / length, dz / length);
            let (sx, sz) = (-uz * half_width, ux * half_width);
            let amps = self.seg_current.get(index).copied().unwrap_or(0.0).abs();
            let strength = if live && !thermal && amps > 2e-7 {
                ((amps.log10() + 6.7) / 2.2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let along = ax * ux + az * uz;
            let phase = self.seg_phase.get(index).copied().unwrap_or(0.0);
            // The pulses sit where the schematic has its moving dots.
            let pulse = |t: f32| -> f32 {
                if strength <= 0.0 {
                    return 0.0;
                }
                let offset = (along + t - phase + 0.5 * DOT_SPACING).rem_euclid(DOT_SPACING)
                    - 0.5 * DOT_SPACING;
                4.2 * strength * (-(offset / 0.2).powi(2)).exp()
            };
            let steps = ((length / 0.14).ceil() as usize).max(1);
            let mut previous: Option<(u32, u32)> = None;
            for step in 0..=steps {
                // The ends reach a little past the corner, so that two traces join cleanly.
                let t = (step as f32 / steps as f32) * (length + 2.0 * half_width) - half_width;
                let (x, z) = (ax + ux * t, az + uz * t);
                let glow = pulse(t.clamp(0.0, length));
                let pair = (
                    vertex(traces, x - sx, z - sz, glow),
                    vertex(traces, x + sx, z + sz, glow),
                );
                if let Some(last) = previous {
                    traces
                        .opaque
                        .extend_from_slice(&[last.0, last.1, pair.1, last.0, pair.1, pair.0]);
                }
                previous = Some(pair);
            }
        }
    }

    /// What a program lights from moment to moment: the light on pin 13 of a board, and
    /// every lit point of a display. They are added to the mesh of the traces, which is made
    /// anew for every picture anyway, as part of the module they belong to, so that they
    /// rise with it and are hidden behind what stands in front.
    fn build_lights(&mut self) {
        let mut lit: Vec<(usize, Mat4, Vec<[f32; 4]>, f32, Material)> = Vec::new();
        // What stands on the shaft of each motor: where the shaft is, which way it
        // points, whether it is a wheel, how far round it is, and its turns a second.
        let mut turning: Vec<(usize, Mat4, Vec3, Vec3, units::Turns, f32, f32, f32)> = Vec::new();
        for (index, slot) in self.view3d.slots.iter().enumerate() {
            if index >= MAX_PARTS {
                break;
            }
            let Some(part) = self.doc.part(slot.id) else {
                continue;
            };
            match part.kind {
                PartKind::Board { .. } => {
                    let glow = self.states.get(&slot.id).map_or(0.0, |state| state.live.glow);
                    if glow > 0.02 {
                        let (x, y, z) = parts::NANO_LIGHT;
                        let material = Material::linear([1.0, 0.62, 0.12], 0.3).emissive(5.5 * glow);
                        lit.push((index, parts::placement(part), vec![[x - 0.28, z - 0.17, x + 0.28, z + 0.17]], y, material));
                    }
                }
                PartKind::Esp { ref board, .. } => {
                    // Its own light: in its own colour, or in the one a sketch has given it.
                    let Some(state) = self.states.get(&slot.id) else {
                        continue;
                    };
                    // A button that is held down shows it on its cap.
                    for (button, (x, z)) in crate::esp::board(board).buttons().into_iter().enumerate() {
                        if state.live.unit[3 + button] > 0.5 {
                            let (wide, deep) = parts::ESP_BUTTON_HALF;
                            let material = Material::linear([1.0, 0.72, 0.2], 0.3).emissive(3.0);
                            lit.push((index, parts::placement(part), vec![[x - wide, z - deep, x + wide, z + deep]], parts::ESP_BUTTON_HEIGHT, material));
                        }
                    }
                    let glow = state.live.glow;
                    if glow > 0.02 {
                        let (x, z) = crate::esp::board(board).light();
                        let y = parts::ESP_LIGHT_HEIGHT;
                        let colour = [state.live.unit[0], state.live.unit[1], state.live.unit[2]];
                        let material = Material::linear(colour, 0.3).emissive(5.5 * glow.min(1.2));
                        lit.push((index, parts::placement(part), vec![[x - 0.28, z - 0.2, x + 0.28, z + 0.2]], y, material));
                    }
                }
                PartKind::Programmer { tool, .. } => {
                    // Its light is on while it reads or writes: the blue one in the middle
                    // of a PICkit's three, the orange one of a mikroProg.
                    let glow = self.states.get(&slot.id).map_or(0.0, |state| state.live.glow);
                    if glow > 0.02 {
                        let (place, rgb) = if tool == crate::doc::ProgTool::Pickit3 {
                            (parts::PROGRAMMER_LIGHT, [0.25, 0.5, 1.0])
                        } else {
                            ((-2.6, 1.72, -2.4), [1.0, 0.35, 0.1])
                        };
                        let (x, y, z) = place;
                        let material = Material::linear(rgb, 0.3).emissive(5.5 * glow);
                        lit.push((index, parts::placement(part), vec![[x - 0.26, z - 0.26, x + 0.26, z + 0.26]], y, material));
                    }
                }
                PartKind::Oled => {
                    let Some(picture) = self.display_picture(slot.id).filter(|picture| picture.len() >= 1024) else {
                        continue;
                    };
                    let [left, top, right, bottom] = symbols::SCREEN;
                    let (step_x, step_z) = ((right - left) / 128.0, (bottom - top) / 64.0);
                    let mut runs = Vec::new();
                    for row in 0..64usize {
                        let bits = &picture[row * 16..row * 16 + 16];
                        let on = |x: usize| bits[x / 8] & (0x80 >> (x % 8)) != 0;
                        let mut x = 0;
                        while x < 128 {
                            if !on(x) {
                                x += 1;
                                continue;
                            }
                            let start = x;
                            while x < 128 && on(x) {
                                x += 1;
                            }
                            runs.push([
                                left + start as f32 * step_x,
                                top + row as f32 * step_z,
                                left + x as f32 * step_x,
                                top + (row + 1) as f32 * step_z,
                            ]);
                        }
                    }
                    let [r, g, b, _] = egui::Rgba::from(symbols::SCREEN_LIT).to_array();
                    let material = Material::linear([r, g, b], 0.3).emissive(2.6);
                    lit.push((index, parts::placement(part), runs, parts::OLED_FACE, material));
                }
                PartKind::Unit { ref number, .. } => {
                    let def = crate::units::def(number);
                    let Some((at, axis, what)) = units::shaft(def) else {
                        continue;
                    };
                    let shown = self.states.get(&slot.id).filter(|_| !part.burnt).map(|state| state.live.unit);
                    // Where the shaft is, in radians, and how many times a second it turns.
                    let (angle, turns) = match (def.model, shown) {
                        (crate::units::Model::Motor { rpm, .. }, Some(shown)) => {
                            (shown[crate::units::MOTOR_ANGLE], shown[crate::units::MOTOR_NOW].abs() * rpm as f32 / 60.0)
                        }
                        // The horn of a servo points away from the front at 90 degrees, as
                        // the arm of its symbol points up; one that is not run stands there.
                        (crate::units::Model::Servo { .. }, shown) => (-shown.map_or(90.0, |shown| shown[crate::units::SERVO_ANGLE]).to_radians(), 0.0),
                        // A stepper is never too fast to be seen turning.
                        (crate::units::Model::Stepper { .. }, Some(shown)) => (shown[crate::units::STEPPER_ANGLE], 0.0),
                        (crate::units::Model::Brushless { .. }, Some(shown)) => (shown[crate::units::BRUSHLESS_ANGLE], shown[crate::units::BRUSHLESS_NOW].abs() / 60.0),
                        _ => (0.0, 0.0),
                    };
                    // Which propeller is on a brushless motor: as it is set on the part.
                    let reach = match (&part.kind, def.model) {
                        (PartKind::Unit { set, .. }, crate::units::Model::Brushless { .. }) => units::propeller_reach(def.propeller(set)),
                        _ => 0.0,
                    };
                    turning.push((index, parts::placement(part), at, axis, what, angle, turns, reach));
                }
                _ => {}
            }
        }
        let traces = &mut self.view3d.traces;
        for (index, placement, at, axis, what, angle, turns, reach) in turning {
            traces.set_part(index + 1);
            // Its own coordinates: the shaft is its Z, and it turns clockwise for whoever
            // looks at the end of the shaft.
            let own = Mat4::from_translation(at) * Mat4::from_quat(glam::Quat::from_rotation_arc(Vec3::Z, axis)) * Mat4::from_rotation_z(-angle);
            traces.set_transform(placement * own);
            let white = Material::new([234, 236, 238], 0.5);
            let red = Material::new([226, 62, 52], 0.5);
            let seen = turns < crate::unitsym::TOO_FAST_TO_SEE;
            if what == units::Turns::Horn {
                // An arm of white plastic with a row of holes, on a round hub.
                traces.cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 0.18), 0.4, 16, &white, true, true);
                traces.cuboid(Vec3::new(0.85, 0.0, 0.13), Vec3::new(0.9, 0.17, 0.05), &white);
                for hole in 0..4 {
                    traces.cylinder(
                        Vec3::new(0.6 + 0.32 * hole as f32, 0.0, 0.181),
                        Vec3::new(0.6 + 0.32 * hole as f32, 0.0, 0.186),
                        0.06,
                        8,
                        &Material::new([60, 62, 68], 0.6),
                        false,
                        true,
                    );
                }
            } else if what == units::Turns::Propeller {
                // Two blades of black plastic with orange tips; faster than can be
                // followed, the disc they sweep, which one sees through.
                let black = Material::new([30, 31, 35], 0.55);
                let orange = Material::new([236, 132, 40], 0.5);
                if reach > 0.0 && seen {
                    for side in [-1.0f32, 1.0] {
                        traces.cuboid(Vec3::new(0.3 * reach * side, 0.0, 0.1), Vec3::new(0.24 * reach, 0.2, 0.03), &black);
                        traces.cuboid(Vec3::new(0.7 * reach * side, 0.0, 0.1), Vec3::new(0.18 * reach, 0.27, 0.03), &black);
                        traces.cuboid(Vec3::new(0.93 * reach * side, 0.0, 0.1), Vec3::new(0.07 * reach, 0.2, 0.032), &orange);
                    }
                } else if reach > 0.0 {
                    // A grey blur, and the orange of its tips as a ring around it.
                    traces.cylinder(Vec3::new(0.0, 0.0, 0.09), Vec3::new(0.0, 0.0, 0.11), reach, 44, &Material::new([150, 152, 160], 0.7).alpha(0.1), true, true);
                    let ring: Vec<Vec3> = (0..=44)
                        .map(|step| {
                            let turn = std::f32::consts::TAU * step as f32 / 44.0;
                            Vec3::new(0.95 * reach * turn.cos(), 0.95 * reach * turn.sin(), 0.1)
                        })
                        .collect();
                    traces.tube(&ring, 0.035, &orange.alpha(0.5));
                }
                if reach > 0.0 {
                    traces.cylinder(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.22), 0.26, 14, &black, true, true);
                }
            } else if what == units::Turns::Wheel {
                // A wheel with a tyre, and one spoke painted so that its turning shows.
                traces.cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 0.34), 0.62, 22, &Material::new([32, 33, 37], 0.8), true, true);
                traces.cylinder(Vec3::new(0.0, 0.0, 0.34), Vec3::new(0.0, 0.0, 0.36), 0.42, 18, &Material::new([236, 190, 40], 0.5), false, true);
                if seen {
                    traces.cuboid(Vec3::new(0.21, 0.0, 0.37), Vec3::new(0.19, 0.055, 0.012), &white);
                }
            } else if seen {
                // Two blades, one with a red tip.
                traces.cuboid(Vec3::ZERO, Vec3::new(0.56, 0.075, 0.03), &white);
                traces.cuboid(Vec3::new(0.46, 0.0, 0.0), Vec3::new(0.1, 0.077, 0.032), &red);
                traces.cylinder(Vec3::new(0.0, 0.0, -0.05), Vec3::new(0.0, 0.0, 0.06), 0.12, 10, &white, true, true);
            } else {
                // Too fast to see: what blades look like then.
                traces.cylinder(Vec3::new(0.0, 0.0, -0.01), Vec3::new(0.0, 0.0, 0.01), 0.56, 22, &Material::new([150, 152, 158], 0.7), true, true);
                traces.cylinder(Vec3::new(0.0, 0.0, -0.05), Vec3::new(0.0, 0.0, 0.06), 0.12, 10, &white, true, true);
            }
        }
        for (index, placement, areas, height, material) in lit {
            traces.set_part(index + 1);
            traces.set_transform(placement);
            for [x0, z0, x1, z1] in areas {
                traces.quad(
                    [
                        Vec3::new(x0, height, z0),
                        Vec3::new(x0, height, z1),
                        Vec3::new(x1, height, z1),
                        Vec3::new(x1, height, z0),
                    ],
                    Vec3::Y,
                    &material,
                );
            }
        }
        traces.set_transform(Mat4::IDENTITY);
        traces.set_part(PART_WIRE);
    }

    /// Labels, readings and the thermal scale, drawn over the picture.
    fn bench_overlay(
        &self,
        painter: &Painter,
        rect: Rect,
        thermal: bool,
        live: bool,
        scale_top: f32,
        presence: f32,
    ) {
        let painter = &painter.with_clip_rect(rect);
        if self.show_labels {
            // Labels of the selected and the pointed-at part go first, so they are never the
            // ones left out when two would overlap.
            let mut order: Vec<&PartSlot> = self.view3d.slots.iter().collect();
            order.sort_by_key(|slot| {
                !(self.editor.sel_parts.contains(&slot.id) || self.view3d.hover == Some(slot.id))
            });
            let mut taken: Vec<Rect> = Vec::new();
            for slot in order {
                let Some(part) = self.doc.part(slot.id) else {
                    continue;
                };
                if matches!(part.kind, PartKind::Ground | PartKind::Label { .. }) {
                    continue;
                }
                let Some(anchor) =
                    self.view3d
                        .project(slot.base.x, slot.top + 0.55, slot.base.z)
                else {
                    continue;
                };
                if !rect.contains(anchor) {
                    continue;
                }
                let state = self.states.get(&slot.id).filter(|_| live);
                let selected = self.editor.sel_parts.contains(&slot.id);
                let hovered = self.view3d.hover == Some(slot.id);
                // The names are printed on the board. A label floats over a part only when
                // it has more to say: the part is pointed at or selected, it is a meter with
                // a reading, or it is hot or burnt.
                // Pointed at while the circuit runs, it has its readings beside the pointer
                // instead.
                let mut wanted = selected || (hovered && !live);
                let mut text = part.name.clone();
                let mut color = if selected { theme::GOLD } else { theme::TEXT };
                if let Some(reading) = state.and_then(|state| symbols::meter_reading(part, &state.live))
                {
                    text = format!("{}  {reading}", part.name);
                    color = theme::GREEN;
                    wanted = true;
                } else if hovered || selected {
                    let value = part.kind.value_text();
                    if !value.is_empty() {
                        text = format!("{}  {value}", part.name);
                    }
                }
                if part.burnt {
                    text = format!("{}  burnt", part.name);
                    color = theme::RED;
                    wanted = true;
                } else if let Some(state) = state {
                    // By the warmest it has been in the last few seconds, not by what it
                    // is at this moment: a part that warms and cools about the mark, as
                    // one that is switched on and off does, would have its label come and
                    // go, and the labels beside it make room and close up again.
                    if thermal && state.warmest > AMBIENT_C as f32 + 4.0 {
                        text = format!("{}  {:.0} °C", part.name, state.warmest);
                        color = if state.live.stressed {
                            theme::ORANGE
                        } else {
                            Color32::WHITE
                        };
                        wanted = true;
                    } else if state.live.stressed {
                        text = format!("{}  {:.0} °C", part.name, state.warmest);
                        color = theme::ORANGE;
                        wanted = true;
                    }
                }
                if !wanted || (hovered && live && !selected) {
                    continue;
                }
                let galley = painter.layout_no_wrap(
                    text,
                    theme::medium(11.5),
                    theme::with_alpha(color, presence),
                );
                let size = galley.size() + egui::vec2(12.0, 6.0);
                let mut pill = Rect::from_center_size(anchor - egui::vec2(0.0, 0.5 * size.y), size);
                // Make room: one step up, and if that is taken too, this label waits.
                if taken.iter().any(|other| other.intersects(pill)) {
                    pill = pill.translate(egui::vec2(0.0, -size.y - 2.0));
                    if taken.iter().any(|other| other.intersects(pill)) {
                        continue;
                    }
                }
                taken.push(pill.expand(1.5));
                // A thin line ties the label to its part.
                painter.line_segment(
                    [pill.center_bottom(), anchor + egui::vec2(0.0, 7.0)],
                    Stroke::new(1.0, theme::with_alpha(Color32::WHITE, 0.28 * presence)),
                );
                painter.rect_filled(
                    pill,
                    6.0,
                    theme::with_alpha(theme::CANVAS, 0.86 * presence),
                );
                if selected {
                    painter.circle_filled(
                        pill.left_center() + egui::vec2(-5.0, 0.0),
                        2.5,
                        theme::with_alpha(theme::GOLD, presence),
                    );
                }
                painter.galley(pill.min + egui::vec2(6.0, 3.0), galley, color);
            }
        }

        if thermal {
            // The colour scale of the thermal camera.
            let bar = Rect::from_min_max(
                Pos2::new(rect.right() - 34.0, rect.top() + 34.0),
                Pos2::new(rect.right() - 18.0, rect.bottom() - 40.0),
            );
            let steps = 48;
            for step in 0..steps {
                let from = step as f32 / steps as f32;
                let to = (step + 1) as f32 / steps as f32;
                let piece = Rect::from_min_max(
                    Pos2::new(bar.left(), bar.bottom() - bar.height() * to),
                    Pos2::new(bar.right(), bar.bottom() - bar.height() * from + 0.5),
                );
                painter.rect_filled(
                    piece,
                    0.0,
                    theme::with_alpha(theme::thermal_color(0.5 * (from + to)), presence),
                );
            }
            painter.rect_stroke(
                bar,
                2.0,
                Stroke::new(1.0, theme::with_alpha(Color32::WHITE, 0.5 * presence)),
                StrokeKind::Outside,
            );
            let label = |y: f32, text: String| {
                painter.text(
                    Pos2::new(bar.left() - 6.0, y),
                    Align2::RIGHT_CENTER,
                    text,
                    theme::mono(11.0),
                    theme::with_alpha(Color32::WHITE, presence),
                );
            };
            label(bar.top(), format!("{scale_top:.0} °C"));
            label(bar.center().y, format!("{:.0}", 0.5 * (scale_top + AMBIENT_C as f32)));
            label(bar.bottom(), format!("{AMBIENT_C:.0} °C"));
            // A mark on the scale for every part that is warm: where it stands among the
            // colours.
            if live {
                for slot in &self.view3d.slots {
                    let Some(state) = self.states.get(&slot.id) else {
                        continue;
                    };
                    // Where it has lately been at its warmest: its mark stays, as its
                    // label does.
                    let above = state.warmest - AMBIENT_C as f32;
                    if above < 4.0 {
                        continue;
                    }
                    let share = (above / (scale_top - AMBIENT_C as f32).max(1.0)).clamp(0.0, 1.0);
                    let y = (bar.bottom() - bar.height() * share).round();
                    let mark = Rect::from_min_max(
                        Pos2::new(bar.left() - 3.0, y - 1.0),
                        Pos2::new(bar.right() + 3.0, y + 1.0),
                    );
                    painter.rect_filled(
                        mark.expand(1.0),
                        1.0,
                        theme::with_alpha(theme::CANVAS, 0.8 * presence),
                    );
                    painter.rect_filled(mark, 1.0, theme::with_alpha(Color32::WHITE, presence));
                }
            }
            // What the picture is, said once, where it does not cover the board.
            let title = painter.layout_no_wrap(
                "Thermal estimate".to_owned(),
                theme::heading(16.0),
                theme::with_alpha(Color32::WHITE, presence),
            );
            let words = painter.layout(
                "The temperature each part settles at with the power it is turning into heat \
                 now. Worked out from typical values, not measured."
                    .to_owned(),
                theme::body(12.0),
                theme::with_alpha(theme::TEXT_DIM, presence),
                300.0,
            );
            let card = Rect::from_min_size(
                Pos2::new(rect.left() + 14.0, rect.top() + 14.0),
                egui::vec2(324.0, title.size().y + words.size().y + 26.0),
            );
            painter.rect_filled(card, 10.0, theme::with_alpha(theme::CANVAS, 0.78 * presence));
            let below = title.size().y + 4.0;
            painter.galley(card.min + egui::vec2(12.0, 10.0), title, Color32::WHITE);
            painter.galley(card.min + egui::vec2(12.0, 10.0 + below), words, theme::TEXT_DIM);
        }

        // What the pointer is on.
        if let Some(id) = self.view3d.hover {
            if let (Some(lines), Some(pointer)) = (
                self.part_readout(id).filter(|_| live),
                painter.ctx().pointer_hover_pos(),
            ) {
                crate::editor::tooltip(painter, rect, pointer + egui::vec2(16.0, 14.0), &lines);
            }
        }
    }
}
