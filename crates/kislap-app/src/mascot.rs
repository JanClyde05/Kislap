//! Kisla in the application: how her pixels get on the screen, and her room.
//!
//! Who she is, how she looks and everything she does is in the `kislap-mascot` crate. Here
//! her pixels are painted, sharp at any size; and here is her room at the foot of the panel
//! on the right, in which she watches what is done in the application and answers it. What
//! happens is told to her from one place, [`App::lab_tick`], which looks at the application
//! once a frame and sees what has changed.

use crate::app::{App, ViewMode};
use crate::doc::{PartId, PartKind};
use crate::radio::Workspace;
use crate::sound::Sound;
use crate::theme;
use egui::{Color32, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui};
pub use kislap_mascot::{Act, Event, Eyes, Mouth, Part, Pose, NAME};
use kislap_mascot::{ink, Board, Kisla, Look, Sprite, HIGH, ROOM_HIGH, ROOM_WIDE, WIDE};

/// Paints rows and columns of her picture, each pixel `pixel` points wide, with the corner
/// of the first of them at `origin`. Pixels of one colour that lie side by side are painted
/// as one piece, and all of it with hard edges, as pixels have.
fn paint(
    painter: &Painter,
    sprite: &Sprite,
    origin: Pos2,
    pixel: f32,
    there: f32,
    rows: std::ops::Range<usize>,
    columns: std::ops::Range<usize>,
) {
    if there <= 0.0 {
        return;
    }
    let mut mesh = egui::Mesh::default();
    for (down, y) in rows.enumerate() {
        let mut x = columns.start;
        while x < columns.end {
            let key = sprite.cells[y][x];
            let mut end = x + 1;
            while end < columns.end && sprite.cells[y][end] == key {
                end += 1;
            }
            if let Some([red, green, blue]) = ink(key) {
                mesh.add_colored_rect(
                    Rect::from_min_max(
                        origin + egui::vec2((x - columns.start) as f32 * pixel, down as f32 * pixel),
                        origin + egui::vec2((end - columns.start) as f32 * pixel, (down + 1) as f32 * pixel),
                    ),
                    theme::with_alpha(Color32::from_rgb(red, green, blue), there),
                );
            }
            x = end;
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Draws her standing with her feet at `feet`, each of her pixels `pixel` points wide. A
/// whole number of points keeps her pixels square.
pub fn draw(painter: &Painter, feet: Pos2, pixel: f32, pose: &Pose, there: f32) {
    let origin = Pos2::new(
        (feet.x - 0.5 * WIDE as f32 * pixel).round(),
        (feet.y - HIGH as f32 * pixel).round(),
    );
    paint(painter, &Sprite::of(pose), origin, pixel, there, 0..HIGH, 0..WIDE);
}

/// Draws her head and shoulders in the middle of `area`, as large as whole pixels allow:
/// for a small place, where the whole of her would be too small to see.
pub fn portrait(painter: &Painter, area: Rect, pose: &Pose, there: f32) {
    // A portrait keeps still: a hop does not move it, and what is beside her is left out.
    let still = Pose {
        hop: 0,
        across: 0,
        body: kislap_mascot::Body::Stand,
        things: Vec::new(),
        dots: Vec::new(),
        carries: None,
        left_holds: None,
        right_holds: None,
        ..pose.clone()
    };
    let (rows, columns) = Sprite::portrait();
    let pixel = (area.width() / columns.len() as f32)
        .min(area.height() / rows.len() as f32)
        .floor()
        .max(1.0);
    let origin = Pos2::new(
        (area.center().x - 0.5 * columns.len() as f32 * pixel).round(),
        (area.center().y - 0.5 * rows.len() as f32 * pixel).round(),
    );
    paint(painter, &Sprite::of(&still), origin, pixel, there, rows, columns);
}

/// What is scrolled goes under her room: the first few points below it fade into the
/// panel, so that words do not end at a hard edge.
pub fn shade_under(ui: &Ui, under: Rect) {
    let mut mesh = egui::Mesh::default();
    let (top, low) = (under.top(), under.top() + 10.0);
    let clear = theme::with_alpha(theme::PANEL, 0.0);
    let first = mesh.vertices.len() as u32;
    for (x, y, color) in [
        (under.left() - 14.0, top, theme::PANEL),
        (under.right() + 4.0, top, theme::PANEL),
        (under.right() + 4.0, low, clear),
        (under.left() - 14.0, low, clear),
    ] {
        mesh.colored_vertex(Pos2::new(x, y), color);
    }
    mesh.add_triangle(first, first + 1, first + 2);
    mesh.add_triangle(first, first + 2, first + 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// What kind of part something is, as far as she tells them apart.
fn part_of(kind: &PartKind) -> Part {
    match kind {
        PartKind::Resistor { .. } | PartKind::Potentiometer { .. } => Part::Resistor,
        PartKind::Capacitor { .. } | PartKind::VarCap { .. } => Part::Capacitor,
        PartKind::Inductor { .. } => Part::Coil,
        PartKind::Diode { .. } | PartKind::Zener { .. } => Part::Diode,
        PartKind::Led { .. } => Part::Led,
        PartKind::Npn { .. } | PartKind::Pnp { .. } | PartKind::Nmos { .. } | PartKind::Pmos { .. } => Part::Transistor,
        PartKind::OpAmp { .. } | PartKind::Tiny { .. } | PartKind::Pic { .. } => Part::Chip,
        PartKind::Board { .. } | PartKind::Esp { .. } | PartKind::Programmer { .. } | PartKind::Seat { .. } => Part::Board,
        PartKind::Battery { .. } | PartKind::FunctionGen { .. } => Part::Battery,
        PartKind::Switch { .. } | PartKind::PushButton { .. } => Part::Switch,
        PartKind::Buzzer { .. } => Part::Buzzer,
        PartKind::Voltmeter { .. } | PartKind::Ammeter { .. } => Part::Meter,
        PartKind::Oled { .. } => Part::Screen,
        PartKind::Sensor { .. } | PartKind::IrPair { .. } => Part::Sensor,
        PartKind::Crystal { .. } => Part::Crystal,
        PartKind::Ground | PartKind::Label { .. } => Part::Other,
        PartKind::Unit { number, .. } => {
            use crate::units::Family;
            match crate::units::def(number).family() {
                Family::Regulator | Family::Timer | Family::Comparator | Family::Opto => Part::Chip,
                Family::Bridge | Family::Diac => Part::Diode,
                Family::Relay => Part::Switch,
                Family::Transformer => Part::Coil,
                Family::Jfet | Family::Darlington | Family::Scr | Family::Triac => Part::Transistor,
                Family::Lamp => Part::Led,
                Family::Microphone => Part::Sensor,
                Family::Cell => Part::Battery,
                Family::Fuse => Part::Resistor,
                Family::Module => Part::Sensor,
                Family::Motor => Part::Coil,
                Family::Driver => Part::Chip,
                Family::Servo => Part::Coil,
                Family::RelayBoard => Part::Switch,
                Family::FetBoard => Part::Transistor,
                Family::Sinks => Part::Chip,
                Family::Stepper | Family::Brushless => Part::Coil,
                Family::Esc | Family::Radio => Part::Chip,
            }
        }
    }
}

/// What the one part that is chosen is called, by its kind.
fn kind_of_chosen(app: &App, chosen: Option<PartId>) -> Option<&'static str> {
    let id = chosen?;
    app.doc.parts.iter().find(|part| part.id == id).map(|part| part.kind.title())
}

/// How long a lesson she offers stays written in her room, in seconds.
const OFFER_SECONDS: f32 = 12.0;

/// What the application looked like when she last looked: what has changed since is what
/// has happened.
#[derive(Default)]
struct Seen {
    parts: Option<usize>,
    chosen: Option<PartId>,
    view: Option<ViewMode>,
    running: Option<bool>,
    radio: bool,
    /// The practice problem that is open, and how far it has got: 0 asked, 1 being
    /// checked, 2 answered.
    practice: Option<(usize, u8)>,
    /// A lesson is being watched; and it is over.
    lesson: Option<bool>,
    coding: bool,
    sound: Option<bool>,
    /// How every board and programmer has got on with what it was given to do.
    jobs: Vec<Option<bool>>,
    /// The part in hand, chosen or about to be put down, that a lesson was last offered for.
    in_hand: Option<(Option<PartId>, &'static str)>,
}

/// Kisla's room, at the foot of the panel on the right.
pub struct Lab {
    kisla: Kisla,
    seen: Seen,
    /// What the application has sounded since she last looked: most of what happens in it
    /// is heard.
    pub heard: std::cell::RefCell<Vec<Sound>>,
    /// What its oscilloscope shows, for the one on her bench.
    pub trace: [f32; 10],
    texture: Option<egui::TextureHandle>,
    /// When time last passed for her, and when her room was last painted.
    ticked: f64,
    painted: f64,
    /// Where whoever looks is looking from, followed gently.
    pan: f32,
    greeted: bool,
    /// Where her room was on the screen when it was last drawn.
    place: Rect,
    /// A lesson she offers, about the part in hand, and when she began to: it is written
    /// under what she says, and a click on it plays the lesson.
    offer: Option<(usize, f64)>,
}

impl Default for Lab {
    fn default() -> Self {
        Self {
            kisla: Kisla::new(),
            seen: Seen::default(),
            heard: std::cell::RefCell::new(Vec::new()),
            trace: [0.0; 10],
            texture: None,
            ticked: 0.0,
            painted: -1.0,
            pan: 0.0,
            greeted: false,
            place: Rect::NOTHING,
            offer: None,
        }
    }
}

impl Lab {
    /// Tells her of something that has happened.
    pub fn notice(&mut self, event: Event) {
        self.kisla.notice(event);
    }

    /// What has just been done changed how many parts there are, and is not a part put
    /// down: she is not to take it for one.
    pub fn settle(&mut self) {
        self.seen.parts = None;
    }
}

/// The hour of the day in the Philippines, which is eight hours ahead of Greenwich the
/// whole year, and whether it is December there.
pub(crate) fn hour_and_december() -> (f32, bool) {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
        + 8 * 3600;
    let hour = (seconds % 86_400) as f32 / 3600.0;
    // The month, from the days since 1970: the reckoning of the civil calendar.
    let days = (seconds / 86_400) as i64 + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let month = if shifted < 10 { shifted + 3 } else { shifted - 9 };
    let _ = era;
    (hour, month == 12)
}

impl App {
    /// Looks at the application as it is now and tells Kisla what has changed since the
    /// last look. Once a frame.
    pub(crate) fn lab_tick(&mut self) {
        let clock = self.clock;
        let passed = (clock - self.lab.ticked).clamp(0.0, 0.25);
        self.lab.ticked = clock;
        let heard: Vec<Sound> = std::mem::take(&mut *self.lab.heard.borrow_mut());
        if self.intro.showing() {
            return;
        }
        if !self.lab.greeted {
            self.lab.greeted = true;
            self.lab.notice(Event::Hello);
        }
        let mut events: Vec<Event> = Vec::new();

        // A lesson: while one plays she gives it, and what it does to the circuit is not
        // news to her.
        let lesson = self.tour.as_ref().map(|player| player.ended.is_some());
        if lesson != self.lab.seen.lesson {
            match (self.lab.seen.lesson, lesson) {
                (None, Some(false)) => events.push(Event::LessonStarted),
                (Some(false), Some(true)) => events.push(Event::LessonEnded),
                _ => {}
            }
            self.lab.seen.lesson = lesson;
            self.lab.settle();
        }
        let teaching = lesson == Some(false);
        self.lab.kisla.teaching(teaching.then(|| self.audio.speaking()));

        // What was heard: most of what is done in the application makes a sound.
        let mut opened = false;
        for sound in heard {
            let event = match sound {
                Sound::Connect => Event::Wired,
                Sound::Switch => Event::Switched,
                Sound::Delete => Event::Deleted,
                Sound::Probe => Event::Probed,
                Sound::Error => Event::Mistake,
                Sound::Burn => Event::Burnt,
                Sound::Saved => Event::Saved,
                Sound::Open => {
                    opened = true;
                    Event::Opened
                }
                _ => continue,
            };
            if !teaching && !events.contains(&event) {
                events.push(event);
            }
        }

        // A part more than there was: one has been put down.
        let parts = self.doc.parts.len();
        match self.lab.seen.parts {
            Some(before) if !opened && !teaching => {
                if parts == before + 1 {
                    if let Some(part) = self.doc.parts.last() {
                        events.push(Event::Placed(part_of(&part.kind)));
                    }
                } else if parts == 0 && before > 1 {
                    events.push(Event::Cleared);
                }
            }
            _ => {}
        }
        self.lab.seen.parts = Some(parts);

        // The one part that is chosen, when it is another than before.
        let chosen = match self.editor.sel_parts.as_slice() {
            [one] => Some(*one),
            _ => None,
        };
        if chosen != self.lab.seen.chosen {
            self.lab.seen.chosen = chosen;
            let kind = chosen.and_then(|id| self.doc.parts.iter().find(|part| part.id == id));
            if let (Some(part), false, true) = (kind, teaching, events.is_empty()) {
                events.push(Event::Chosen(part_of(&part.kind)));
            }
        }

        // The part in hand, chosen or about to be put down: every time it is another,
        // she offers the lesson that goes with it, the first that has not been watched.
        let in_hand = match (&self.editor.tool, kind_of_chosen(self, chosen)) {
            (_, Some(title)) => Some((chosen, title)),
            (crate::app::Tool::Place(kind), None) => Some((None, kind.title())),
            _ => None,
        };
        if in_hand != self.lab.seen.in_hand {
            self.lab.seen.in_hand = in_hand;
            self.lab.offer = None;
            if let (Some((_, title)), false, true) = (in_hand, teaching, self.practice.is_none()) {
                let lessons = crate::tour::lessons_for_part(title);
                let watched = |index: &usize| {
                    crate::tour::TOURS
                        .get(*index)
                        .is_some_and(|tour| self.settings.watched.iter().any(|id| id == tour.id))
                };
                let lesson = lessons.iter().find(|index| !watched(index)).or(lessons.first());
                self.lab.offer = lesson.map(|index| (*index, clock));
            }
        }
        if teaching {
            self.lab.offer = None;
        }

        // The view, whether the circuit runs, the radio bench, and the sound.
        let view = self.view_mode;
        if self.lab.seen.view.is_some_and(|before| before != view) && !teaching {
            events.push(match view {
                ViewMode::Schematic => Event::ViewSchematic,
                ViewMode::Bench => Event::View3d,
                ViewMode::Thermal => Event::ViewThermal,
            });
        }
        self.lab.seen.view = Some(view);
        let running = self.running;
        if self.lab.seen.running.is_some_and(|before| before != running) && !teaching && !opened {
            events.push(if running { Event::Resumed } else { Event::Paused });
        }
        self.lab.seen.running = Some(running);
        let radio = self.workspace == Workspace::Radio;
        if radio && !self.lab.seen.radio && !teaching {
            events.push(Event::Radio);
        }
        self.lab.seen.radio = radio;
        let sound = self.audio.on;
        if self.lab.seen.sound.is_some_and(|before| before != sound) {
            events.push(if sound { Event::SoundOn } else { Event::SoundOff });
        }
        self.lab.seen.sound = Some(sound);

        // A practice problem: opened, being checked, answered.
        let practice = self.practice.as_ref().map(|session| {
            let stage = match session.stage {
                crate::practice::Stage::Checking { .. } => 1,
                crate::practice::Stage::Done { right, .. } => 2 + u8::from(right),
                _ => 0,
            };
            (session.problem, stage)
        });
        if practice != self.lab.seen.practice && !teaching {
            match (self.lab.seen.practice, practice) {
                (before, Some((problem, 0))) if before.map(|(seen, _)| seen) != Some(problem) => {
                    events.retain(|event| !matches!(event, Event::Opened | Event::Cleared));
                    events.push(Event::PracticeOpened);
                }
                (_, Some((_, 1))) => events.push(Event::Checking),
                (_, Some((_, 2))) => events.push(Event::NotQuite),
                (_, Some((_, 3))) => events.push(Event::Solved),
                _ => {}
            }
        }
        self.lab.seen.practice = practice;

        // A program: the window it is written in, and what became of sending it to a chip.
        let coding = self.ide.is_some();
        if coding && !self.lab.seen.coding && !teaching {
            events.push(Event::Coding);
        }
        self.lab.seen.coding = coding;
        let jobs: Vec<Option<bool>> = self
            .snap
            .boards
            .iter()
            .map(|board| board.upload.as_ref())
            .chain(self.snap.chips.iter().map(|chip| chip.job.as_ref()))
            .map(|job| job.and_then(|job| job.done))
            .collect();
        if jobs.len() == self.lab.seen.jobs.len() && !teaching {
            for (before, now) in self.lab.seen.jobs.iter().zip(&jobs) {
                match (before, now) {
                    (None, Some(true)) => events.push(Event::Uploaded),
                    (None, Some(false)) => events.push(Event::UploadFailed),
                    _ => {}
                }
            }
        }
        self.lab.seen.jobs = jobs;

        for event in events {
            self.lab.notice(event);
        }
        self.lab.kisla.tick(passed);
    }

    /// What is on the board on her wall: something of what the application is doing.
    fn lab_board(&self) -> Board {
        if let Some(session) = &self.practice {
            return match session.stage {
                crate::practice::Stage::Done { right: true, .. } => Board::Check,
                _ => Board::Question,
            };
        }
        if self.tour.is_some() {
            Board::Formula
        } else if self.workspace == Workspace::Radio {
            Board::Chart
        } else if self.ide.is_some() {
            Board::Code
        } else if !self.doc.probes.is_empty() && self.is_live() {
            Board::Wave
        } else if self.doc.parts.is_empty() {
            Board::Blank
        } else {
            Board::Loop
        }
    }

    /// The lesson she offers just now, by its name: for a script to save and a test to read.
    pub(crate) fn lab_offer(&self) -> Option<&'static str> {
        let (lesson, _) = self.lab.offer?;
        crate::tour::TOURS.get(lesson).map(|tour| tour.id)
    }

    /// Her room, at the head of the panel on the right, where it stays: what the panel says
    /// is under it, and goes under it when it is scrolled. What she says is written in her
    /// room, over her head.
    pub(crate) fn lab_ui(&mut self, ui: &mut Ui) {
        let folded = self.settings.lab_folded;
        let (wide, high) = (2.0 * ROOM_WIDE as f32, 2.0 * ROOM_HIGH as f32);
        let panel = egui::TopBottomPanel::top("kisla lab")
            .exact_height(if folded { 34.0 } else { high + 14.0 })
            .show_separator_line(false)
            .frame(egui::Frame::NONE);
        let mut fold = false;
        let mut poked = false;
        let mut watch = None;
        panel.show_inside(ui, |ui| {
            let area = ui.available_rect_before_wrap();
            if folded {
                // Folded away: a line that brings her back.
                let line = Rect::from_min_size(Pos2::new(area.left(), area.top() + 4.0), egui::vec2(wide, 24.0));
                let response = ui.interact(line, ui.id().with("unfold"), Sense::click());
                let hover = ui.ctx().animate_bool(response.id, response.hovered());
                ui.painter().rect_filled(line, 8.0, theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover));
                portrait(
                    &ui.painter().with_clip_rect(line),
                    Rect::from_min_size(line.min + egui::vec2(4.0, 3.0), egui::vec2(22.0, 22.0)),
                    &Act::Idle.pose(self.clock),
                    1.0,
                );
                ui.painter().text(
                    line.left_center() + egui::vec2(32.0, 0.0),
                    egui::Align2::LEFT_CENTER,
                    format!("{NAME}'s lab"),
                    theme::medium(12.0),
                    theme::TEXT_DIM,
                );
                crate::icons::paint(
                    ui.painter(),
                    Rect::from_center_size(line.right_center() - egui::vec2(14.0, 0.0), egui::vec2(12.0, 12.0)),
                    crate::icons::Icon::Left,
                    theme::TEXT_FAINT,
                );
                fold = response.on_hover_text("Show her room again").clicked();
                return;
            }
            let room = Rect::from_min_size(Pos2::new(area.left(), area.top() + 2.0), egui::vec2(wide, high));
            self.lab.place = room;
            self.spot("lab", room);
            let response = ui.interact(room, ui.id().with("room"), Sense::click());

            // Where whoever uses the application is pointing: the room is seen a little
            // from that side, and while she watches her eyes follow.
            let pointer = self.real_pointer.or_else(|| ui.ctx().pointer_latest_pos());
            let wanted = pointer.map_or(0.0, |at| ((at.x - room.center().x) / 520.0).clamp(-1.0, 1.0));
            self.lab.pan += (wanted - self.lab.pan) * 0.12;
            let her = Pos2::new(room.left() + 2.0 * self.lab.kisla.x, room.top() + 2.0 * self.lab.kisla.y - 40.0);
            let gaze = pointer.map(|at| (((at.x - her.x) / 260.0).clamp(-1.0, 1.0), ((at.y - her.y) / 260.0).clamp(-1.0, 1.0)));

            // The room is painted again twelve times a second: often enough for everything
            // that moves in it.
            if self.clock - self.lab.painted >= 0.08 || self.lab.texture.is_none() {
                self.lab.painted = self.clock;
                let (hour, december) = hour_and_december();
                let live = self.is_live();
                let look = Look {
                    hour,
                    december,
                    running: live && self.running,
                    trouble: self.snap.error.is_some(),
                    trace: if live { self.lab.trace } else { [0.0; 10] },
                    board: self.lab_board(),
                    coding: self.ide.is_some(),
                    prizes: self.settings.solved.len() as u32,
                    books: self.settings.watched.len() as u32,
                    pan: self.lab.pan,
                    time: self.clock,
                };
                let picture = kislap_mascot::paint(&look, &self.lab.kisla, &self.lab.kisla.pose(gaze));
                let pixels: Vec<Color32> = picture
                    .pixels
                    .iter()
                    .map(|pixel| Color32::from_rgb(pixel[0], pixel[1], pixel[2]))
                    .collect();
                let image = egui::ColorImage {
                    size: [picture.wide, picture.high],
                    pixels,
                };
                match &mut self.lab.texture {
                    Some(texture) => texture.set(image, egui::TextureOptions::NEAREST),
                    None => {
                        self.lab.texture = Some(ui.ctx().load_texture("kisla lab", image, egui::TextureOptions::NEAREST));
                    }
                }
            }
            if let Some(texture) = &self.lab.texture {
                egui::Image::from_texture(egui::load::SizedTexture::new(texture.id(), room.size()))
                    .corner_radius(10.0)
                    .paint_at(ui, room);
            }
            // Its rim takes the colour of how things stand: gold while she speaks, red
            // when something is wrong.
            let saying = self.lab.kisla.saying();
            let rim = if self.snap.error.is_some() {
                theme::RED
            } else if let Some((_, there)) = saying {
                theme::with_alpha(theme::GOLD, 0.35 + 0.5 * there)
            } else {
                theme::BORDER
            };
            ui.painter().rect_stroke(room, 10.0, Stroke::new(1.5, rim), StrokeKind::Inside);

            // The corner that folds her room away.
            let corner = Rect::from_min_size(Pos2::new(room.right() - 24.0, room.top() + 5.0), egui::vec2(19.0, 19.0));
            let fold_response = ui.interact(corner, ui.id().with("fold"), Sense::click());
            let seen = ui.ctx().animate_bool(fold_response.id, response.hovered() || fold_response.hovered());
            if seen > 0.0 {
                ui.painter().rect_filled(corner, 6.0, Color32::from_black_alpha((150.0 * seen) as u8));
                crate::icons::paint(ui.painter(), corner.shrink(5.0), crate::icons::Icon::Right, theme::with_alpha(theme::TEXT, seen));
            }
            fold = fold_response.on_hover_text("Fold her room away").clicked();
            poked = response
                .on_hover_text(format!("{NAME}'s lab. She watches what you do, and it shows in her room. Click to say hello."))
                .clicked()
                && !fold;

            // What she says is written in her room, over her head, with a point down
            // towards her; and under it the lesson she offers about the part in hand,
            // which a click plays.
            let offer = self.lab.offer.and_then(|(lesson, since)| {
                let age = (self.clock - since) as f32;
                let there = (age / 0.25).clamp(0.0, 1.0) * ((OFFER_SECONDS - age) / 0.5).clamp(0.0, 1.0);
                let tour = crate::tour::TOURS.get(lesson)?;
                (there > 0.0).then_some((lesson, tour.title, there))
            });
            if saying.is_some() || offer.is_some() {
                let painter = ui.painter().with_clip_rect(room);
                let room_for_words = room.width() - 38.0;
                let said = saying.map(|(text, there)| {
                    let galley = painter.layout(text.to_owned(), theme::body(12.0), theme::TEXT, room_for_words);
                    (galley, there)
                });
                let offered = offer.map(|(lesson, title, there)| {
                    let mut job = egui::text::LayoutJob::simple_singleline(
                        format!("Watch: {title}"),
                        theme::medium(11.5),
                        theme::TEXT,
                    );
                    // A long name goes on to a second line: cut short, it would not say
                    // which lesson it is.
                    job.wrap = egui::text::TextWrapping {
                        max_width: room_for_words - 22.0,
                        max_rows: 2,
                        break_anywhere: false,
                        overflow_character: Some('…'),
                    };
                    (lesson, painter.layout_job(job), there)
                });
                let there = said
                    .as_ref()
                    .map_or(0.0, |(_, there)| *there)
                    .max(offered.as_ref().map_or(0.0, |(_, _, there)| *there));
                let text_size = said.as_ref().map_or(egui::Vec2::ZERO, |(galley, _)| galley.size());
                let offer_size = offered
                    .as_ref()
                    .map_or(egui::Vec2::ZERO, |(_, galley, _)| egui::vec2(galley.size().x + 22.0, (galley.size().y + 3.0).max(18.0)));
                let between = if said.is_some() && offered.is_some() { 7.0 } else { 0.0 };
                let size = egui::vec2(
                    text_size.x.max(offer_size.x) + 20.0,
                    text_size.y + between + offer_size.y + 12.0,
                );
                let tip = (room.left() + 2.0 * self.lab.kisla.x).clamp(room.left() + 24.0, room.right() - 24.0);
                let left = (tip - 0.5 * size.x).clamp(room.left() + 8.0, room.right() - 8.0 - size.x);
                let words = Rect::from_min_size(Pos2::new(left, room.top() + 8.0 - 4.0 * (1.0 - there)), size);
                let paper = theme::with_alpha(Color32::from_rgb(250, 250, 252), 0.96 * there);
                painter.rect_filled(words, 9.0, paper);
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        Pos2::new(tip - 5.0, words.bottom() - 0.5),
                        Pos2::new(tip, words.bottom() + 6.0),
                        Pos2::new(tip + 5.0, words.bottom() - 0.5),
                    ],
                    paper,
                    Stroke::NONE,
                ));
                let ink = Color32::from_rgb(20, 20, 26);
                if let Some((galley, there)) = said {
                    painter.galley_with_override_text_color(
                        words.min + egui::vec2(10.0, 6.0),
                        galley,
                        theme::with_alpha(ink, there),
                    );
                }
                if let Some((lesson, galley, there)) = offered {
                    let row = Rect::from_min_size(
                        Pos2::new(words.left() + 6.0, words.top() + 6.0 + text_size.y + between - 1.0),
                        egui::vec2(words.width() - 12.0, offer_size.y + 2.0),
                    );
                    let pressed = ui.interact(row.expand(2.0), ui.id().with("offer"), Sense::click());
                    let hover = ui.ctx().animate_bool(pressed.id, pressed.hovered());
                    if between > 0.0 {
                        painter.line_segment(
                            [
                                Pos2::new(words.left() + 10.0, row.top() - 3.0),
                                Pos2::new(words.right() - 10.0, row.top() - 3.0),
                            ],
                            Stroke::new(1.0, theme::with_alpha(Color32::from_rgb(200, 200, 208), there)),
                        );
                    }
                    painter.rect_filled(row, 7.0, theme::with_alpha(Color32::from_rgb(255, 224, 150), there * (0.35 + 0.65 * hover)));
                    // Level with the first line of the name, when it has two.
                    let disc = Pos2::new(row.left() + 10.0, row.top() + 10.0);
                    // The sign for playing beats, to be seen: it is what can be pressed.
                    let beat = 1.0 + 0.08 * ((self.clock * 4.0).sin() as f32);
                    painter.circle_filled(disc, 7.0 * beat, theme::with_alpha(Color32::from_rgb(214, 130, 0), there));
                    crate::icons::paint(
                        &painter,
                        Rect::from_center_size(disc + egui::vec2(0.6, 0.0), egui::vec2(6.4, 6.4)),
                        crate::icons::Icon::Play,
                        theme::with_alpha(Color32::WHITE, there),
                    );
                    painter.galley_with_override_text_color(
                        Pos2::new(row.left() + 21.0, (row.center().y - 0.5 * galley.size().y).round()),
                        galley,
                        theme::with_alpha(ink, there),
                    );
                    if pressed
                        .on_hover_text("Kisla explains this part, with drawings and her voice")
                        .clicked()
                    {
                        watch = Some(lesson);
                    }
                }
            }
        });
        if let Some(lesson) = watch {
            self.lab.offer = None;
            self.request(crate::shell::Leaving::Tour(lesson));
            return;
        }
        if fold {
            self.settings.lab_folded = !folded;
            self.settings.save();
        }
        if poked {
            self.lab.notice(Event::Poked);
            self.sound(Sound::Tick);
        }
        // She moves by herself: the screen is drawn again soon, whatever else happens.
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(80));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_she_has_nothing_to_say_about_is_still_a_part() {
        assert_eq!(part_of(&PartKind::Ground), Part::Other);
    }

    #[test]
    fn the_calendar_is_reckoned_rightly() {
        let (hour, _) = hour_and_december();
        assert!((0.0..24.0).contains(&hour));
    }
}
