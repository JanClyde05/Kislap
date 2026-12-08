//! The home page: what Kislap opens on.
//!
//! Somebody who starts Kislap for the first time used to be put straight in front of the
//! bench, with a circuit already running on it: a screen full of things, and no word of
//! where to begin. The home page is said first instead. It says what this is and who made
//! it, and it holds every way in: a new circuit, a circuit of one's own, the lesson that
//! shows how, the circuits that already work, practice, the applications, the radio bench
//! and the Arcade Club.
//!
//! It is also the first thing anybody sees of Kislap, so it is alive, as the bench is. At
//! its head a small circuit runs, with its current going round and its LED lit, and Kisla
//! stands beside it. She arrives when the page opens, has a word for whoever it is, does
//! something of her own while nothing is done, and when the pointer is on one of the ways
//! in she says what is behind it, with the thing in her hands. The ways in have small
//! drawings that move. Nothing that is written moves: only what is drawn does.
//!
//! It lies over the bench, under the bar at the top, and the bench is there behind it as it
//! was left. The house in the bar brings it back at any time; Escape, its cross, or
//! anything that is chosen on it or in the bar puts it away.

use crate::app::{example_card, App};
use crate::icons::{self, Icon};
use crate::mascot::{self, Act};
use crate::shell::Leaving;
use crate::theme;
use egui::{Align, Align2, Color32, Id, Layout, Order, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder};
use std::path::PathBuf;

/// The circuits that are set out on the page: a first look at what there is. Somebody who
/// is signed in to the club is shown some of what that opened.
const FOR_EVERYBODY: [&str; 6] = ["led", "divider", "bell", "blink", "blinker", "night"];
const FOR_MEMBERS: [&str; 6] = ["led", "divider", "blink", "esp-blink", "esp-web", "timer"];

/// How wide what is on the page is at most, and the room between two cards.
const WIDEST: f32 = 1040.0;
const GAP: f32 = 10.0;
/// How tall the picture at the head of the page is, and a way in under it.
const HEAD_HIGH: f32 = 204.0;
const DOOR_HIGH: f32 = 72.0;
/// How many points of the screen a pixel of Kisla is, at the head of the page.
const HER_PIXEL: f32 = 5.0;
/// How long she takes to arrive when the page opens, s.
const ARRIVES: f64 = 1.5;

/// What was chosen on the page.
enum Doing {
    New,
    Open,
    File(PathBuf),
    Example(usize),
    Lesson(usize),
    Watch,
    Practice,
    Apply,
    Radio,
    Club,
    About,
    Close,
}

/// A thing on the page that Kisla has a word about, when the pointer is on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Topic {
    New,
    Open,
    First,
    Screen,
    Watch,
    Practice,
    Apply,
    Radio,
    /// One of the circuits that already work, by its place among all of them.
    Circuit(usize),
    Club,
    /// She herself.
    Kisla,
}

/// What Kisla does of her own accord while nothing is done on the page, one thing after
/// another and then round again: the name of each film of hers, and for how long, s.
const IDLES: [(&str, f64); 15] = [
    ("welcome", 2.0),
    ("idle", 3.5),
    ("look around", 4.0),
    ("sway", 3.2),
    ("hum a tune", 4.8),
    ("idle", 3.0),
    ("stretch", 2.4),
    ("check the time", 3.0),
    ("watch you work", 3.0),
    ("milk tea", 4.0),
    ("her hair glints", 2.7),
    ("write notes", 3.3),
    ("idle", 3.0),
    ("twirl", 2.3),
    ("daydream", 3.0),
];

/// What she does when she is pressed, one after another.
const HELLOS: [&str; 5] = ["wave", "mano po", "peace", "send a heart", "thumbs up"];

impl Topic {
    /// The film of hers that goes with it.
    fn film(self, member: bool) -> &'static str {
        match self {
            Topic::New => "draw a wire",
            Topic::Open => "open a file",
            Topic::First => "light an LED",
            Topic::Screen => "point",
            Topic::Watch => "teach from the book",
            Topic::Practice => "calculate",
            Topic::Apply => "read a plan",
            Topic::Radio => "hold up an antenna",
            Topic::Circuit(index) => match crate::examples::EXAMPLES.get(index).map_or("", |example| example.id) {
                "led" => "light an LED",
                "divider" => "measure with the meter",
                "bell" => "a buzzer sounds",
                "blink" => "write a program",
                "blinker" => "hold a transistor",
                "night" => "the light comes on",
                "esp-blink" => "upload a program",
                "esp-web" => "a little screen says hello",
                "timer" => "a crystal ticks",
                _ => "it works",
            },
            Topic::Club if member => "queen of the lab",
            Topic::Club => "welcome",
            Topic::Kisla => "wave",
        }
    }

    /// What she says of it.
    fn word(self, member: bool) -> &'static str {
        match self {
            Topic::New => "An empty bench, and every part within reach.",
            Topic::Open => "Bring a circuit of your own back to the bench.",
            Topic::First => "Two minutes: I build a first circuit, and you watch.",
            Topic::Screen => "I walk you round the screen, a part at a time.",
            Topic::Watch => "My lessons. I draw the idea first, then build it in front of you.",
            Topic::Practice => "Work it out on paper. Then the circuit says whether you were right.",
            Topic::Apply => "Real things to design, a stage at a time.",
            Topic::Radio => "Antennas, matching and the Smith chart. My favourite room.",
            Topic::Circuit(_) => "This one already runs. Open it, and change something.",
            Topic::Club if member => "You are in the club: everything is open.",
            Topic::Club => "For the members of the Arcade Club. Sign in once, and it all opens.",
            Topic::Kisla => "Mabuhay! I am Kisla. I give the lessons here.",
        }
    }
}

/// What goes on in the picture at the head of the page.
#[derive(Default)]
pub(crate) struct Scene {
    /// What the pointer is on, of the things Kisla has a word about, and since when.
    about: Option<(Topic, f64)>,
    /// When she was last pressed, and how often she has been.
    poked: Option<f64>,
    pokes: usize,
}

/// A film of Kisla's by its name. One that is not there is her standing still: a test
/// sees to it that every name used here is one.
fn film(name: &str) -> Act {
    Act::named(name).unwrap_or_default()
}

/// What Kisla does `age` seconds after the page opened, with nothing pointed at: she
/// arrives, and then does one thing after another of her own. With how far into it she is.
fn idling(age: f64) -> (Act, f64) {
    if age < ARRIVES {
        return (film("arrive"), (age - 0.12).max(0.0));
    }
    let round: f64 = IDLES.iter().map(|(_, seconds)| seconds).sum();
    let mut into = (age - ARRIVES).rem_euclid(round);
    for (name, seconds) in IDLES {
        if into < seconds {
            return (film(name), into);
        }
        into -= seconds;
    }
    (Act::default(), 0.0)
}

/// What she says to whoever opens the page: by the hour, and by name when she knows it.
fn greeting(hour: f32, name: Option<&str>, new_here: bool) -> String {
    if new_here {
        return "Hello! I am Kisla. New here? Press \"Watch it being done\", and I show you how.".to_owned();
    }
    let hello = if hour < 12.0 {
        "Good morning"
    } else if hour < 18.0 {
        "Good afternoon"
    } else {
        "Good evening"
    };
    match name {
        Some(name) => format!("{hello}, {name}. What shall we build today?"),
        None => format!("{hello}. What shall we build today?"),
    }
}

/// How much of something has come in, `age` seconds after the page opened, when it
/// begins to come `after` seconds in: from 0 to 1.
fn come(age: f32, after: f32) -> f32 {
    theme::ease_out(((age - after) / 0.32).clamp(0.0, 1.0))
}

/// A beat that comes round every `every` seconds: up fast, down slowly, and still between.
fn beat(clock: f64, every: f64) -> f32 {
    let at = (clock.rem_euclid(every) / every) as f32;
    if at < 0.08 {
        at / 0.08
    } else if at < 0.4 {
        1.0 - (at - 0.08) / 0.32
    } else {
        0.0
    }
}

impl App {
    /// Puts the home page over the bench.
    pub(crate) fn open_home(&mut self) {
        if !self.home_open {
            self.home_opened = self.clock;
            self.home_scene = Scene::default();
        }
        self.home_open = true;
        self.watch_open = false;
        self.apply_open = false;
    }

    /// The house in the top bar.
    pub(crate) fn home_button(&mut self, ui: &mut Ui) {
        let button = icons::button(ui, Icon::Home, "Home: every way into Kislap", self.home_open);
        self.spot("home-button", button.rect);
        if button.clicked() {
            if self.workspace == crate::radio::Workspace::Radio {
                self.keep_bench();
            }
            self.open_home();
        }
    }

    /// The home page.
    pub(crate) fn home_page(&mut self, ctx: &egui::Context) {
        // A page of lessons or of applications that was opened from here lies over it.
        if !self.home_open || self.watch_open || self.apply_open {
            return;
        }
        let screen = ctx.screen_rect();
        let page = Rect::from_min_max(Pos2::new(screen.left(), screen.top() + 48.0), screen.max);
        // Under the opening it has not been seen yet: it opens when that is over.
        if self.intro.showing() {
            self.home_opened = self.clock;
        }
        // Escape puts it away, unless the key is for something that lies over it.
        let over = self.about_open || self.club.open || self.pending.is_some() || self.intro.showing() || self.outro.showing();
        let escape = !over && !ctx.memory(|memory| memory.any_popup_open()) && ctx.input(|input| input.key_pressed(egui::Key::Escape));
        let mut doing: Option<Doing> = escape.then_some(Doing::Close);
        // What the pointer is on, of the things Kisla has a word about.
        let mut pointed: Option<Topic> = None;
        let member = crate::edition::club();
        // Somebody who has done nothing here yet is shown how first.
        let new_here = self.settings.watched.is_empty() && self.settings.recent.is_empty() && self.settings.solved.is_empty();
        let age = (self.clock - self.home_opened) as f32;
        let tall_id = Id::new("home page tall");
        let tall: f32 = ctx.data(|data| data.get_temp(tall_id)).unwrap_or(600.0);
        egui::Area::new(Id::new("home page")).order(Order::Middle).fixed_pos(page.min).show(ctx, |ui| {
            ui.allocate_rect(page, Sense::click());
            ui.painter().rect_filled(page, 0.0, theme::CANVAS);
            let wide = (page.width() - 96.0).min(WIDEST);
            let inner = Rect::from_min_max(Pos2::new(page.center().x - 0.5 * wide, page.top()), Pos2::new(page.center().x + 0.5 * wide + 8.0, page.bottom()));
            let mut inside = ui.new_child(UiBuilder::new().max_rect(inner).layout(Layout::top_down(Align::Min)));
            crate::scroll::plain_bar(&mut inside);
            let out = egui::ScrollArea::vertical().auto_shrink([false, false]).show(&mut inside, |ui| {
                ui.set_width(wide);
                ui.spacing_mut().item_spacing.y = 0.0;
                // What is on the page stands a little above the middle of a tall window.
                let room = ui.available_height();
                ui.add_space((0.42 * (room - tall)).max(14.0));
                let top = ui.cursor().top();
                // Each part of the page comes in a moment after the one above it. What
                // is written is where it will stay from the first frame: it only clears.
                ui.scope(|ui| {
                    ui.set_opacity(come(age, 0.0));
                    self.home_head(ui, wide, new_here, member, &mut pointed, &mut doing);
                    self.home_lately(ui, &mut doing);
                });
                ui.add_space(16.0);
                ui.scope(|ui| {
                    ui.set_opacity(come(age, 0.14));
                    self.home_doors(ui, wide, &mut pointed, &mut doing);
                });
                ui.add_space(18.0);
                ui.scope(|ui| {
                    ui.set_opacity(come(age, 0.26));
                    self.home_circuits(ui, wide, member, &mut pointed, &mut doing);
                });
                ui.add_space(6.0);
                ui.scope(|ui| {
                    ui.set_opacity(come(age, 0.38));
                    self.home_club(ui, wide, member, &mut pointed, &mut doing);
                    ui.add_space(12.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(format!("Version {}  ·  Kislap is free and may not be sold.", crate::edition::version()))
                                .font(theme::body(11.5))
                                .color(theme::TEXT_FAINT),
                        );
                    });
                });
                let foot = ui.cursor().top();
                ui.add_space(14.0);
                foot - top
            });
            ui.ctx().data_mut(|data| data.insert_temp(tall_id, out.inner));
            crate::scroll::more(&mut inside, &out, theme::CANVAS, self.clock);
            // The way back to the bench, in the corner.
            let corner = Rect::from_min_size(Pos2::new(page.right() - 46.0, page.top() + 12.0), egui::vec2(30.0, 28.0));
            let mut cross = ui.new_child(UiBuilder::new().max_rect(corner));
            let back = icons::button(&mut cross, Icon::Close, "To the bench (Esc)", false);
            self.spot("home-close", back.rect);
            if back.clicked() {
                doing = Some(Doing::Close);
            }
        });
        self.spot("home", page);
        // What Kisla has a word about is what the pointer is on now: she begins anew when
        // it goes to something else, and goes back to her own things when it leaves.
        self.home_scene.about = match (pointed, self.home_scene.about) {
            (Some(topic), Some((was, since))) if topic == was => Some((was, since)),
            (Some(topic), _) => Some((topic, self.clock)),
            (None, _) => None,
        };
        match doing {
            Some(Doing::New) => self.request(Leaving::New),
            Some(Doing::Open) => self.request(Leaving::Open),
            Some(Doing::File(path)) => self.request(Leaving::File(path)),
            Some(Doing::Example(index)) => self.request(Leaving::Example(index)),
            Some(Doing::Lesson(index)) => self.request(Leaving::Tour(index)),
            Some(Doing::Watch) => self.watch_open = true,
            Some(Doing::Apply) => self.apply_open = true,
            Some(Doing::Practice) => {
                // The first problem that is not solved yet.
                let next = crate::practice::PROBLEMS
                    .iter()
                    .position(|problem| !self.settings.solved.iter().any(|id| id == problem.id))
                    .unwrap_or(0);
                self.request(Leaving::Practice(next));
            }
            Some(Doing::Radio) => {
                self.home_open = false;
                self.open_radio(None);
            }
            Some(Doing::Club) => self.open_club(None),
            Some(Doing::About) => self.open_about(),
            Some(Doing::Close) => {
                self.home_open = false;
                self.sound(crate::sound::Sound::Tick);
            }
            None => {}
        }
    }

    /// The head of the page. On the left the mark, the name, what it is and who made it,
    /// and the four ways to begin. On the right a circuit that runs, and Kisla beside it.
    fn home_head(&mut self, ui: &mut Ui, wide: f32, new_here: bool, member: bool, pointed: &mut Option<Topic>, doing: &mut Option<Doing>) {
        let clock = self.clock;
        let age = clock - self.home_opened;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(wide, HEAD_HIGH), Sense::hover());
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 16.0, theme::PANEL);
        painter.rect_stroke(rect, 16.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
        let left = rect.left() + 28.0;
        let top = rect.top();

        // The four ways to begin, two by two. Their width says where the picture begins.
        let lesson = |id: &str, lead: &str| {
            let index = crate::tour::lesson(id)?;
            Some((index, format!("{lead}  ·  {}", crate::tour::minutes(&crate::tour::TOURS[index]))))
        };
        let first = lesson("first", "Watch it being done");
        let screen = lesson("screen", "A tour of the screen");
        let mut ways: Vec<(&str, Icon, String, Doing, Topic)> = Vec::new();
        // For somebody who is new here the lesson is the first of them.
        if let (true, Some((index, label))) = (new_here, &first) {
            ways.push(("home-first", Icon::Play, label.clone(), Doing::Lesson(*index), Topic::First));
        }
        ways.push(("home-new", Icon::New, "Start a circuit".to_owned(), Doing::New, Topic::New));
        ways.push(("home-open", Icon::Open, "Open a circuit...".to_owned(), Doing::Open, Topic::Open));
        if let (false, Some((index, label))) = (new_here, &first) {
            ways.push(("home-first", Icon::Play, label.clone(), Doing::Lesson(*index), Topic::First));
        }
        if let Some((index, label)) = &screen {
            ways.push(("home-screen", Icon::Play, label.clone(), Doing::Lesson(*index), Topic::Screen));
        }
        let column = ways.iter().map(|(_, _, label, _, _)| way_width(ui, label)).fold(0.0, f32::max).ceil();
        let grid_top = rect.bottom() - 16.0 - 2.0 * 34.0 - 8.0;

        // The picture, behind everything else of the head.
        let scene = Rect::from_min_max(Pos2::new(left + 2.0 * column + GAP + 18.0, rect.top()), rect.max);
        if scene.width() >= 300.0 {
            self.home_picture(ui, &painter, scene, new_here, member, pointed);
        }

        // The mark is keyed in when the page opens, as it is in the bar when Kislap does.
        let pulse = 0.5 + 0.5 * ((clock * 2.4).sin() as f32);
        let sent = ((age - 0.15) / 0.66) as f32;
        icons::logo(&painter, Pos2::new(left + 29.0, top + 40.0), 58.0, theme::TEXT, theme::with_alpha(theme::GOLD, 0.6 + 0.4 * pulse), sent);
        painter.text(Pos2::new(left + 72.0, top + 15.0), Align2::LEFT_TOP, "Kislap", theme::heading_bold(38.0), Color32::WHITE);
        painter.text(Pos2::new(left, top + 67.0), Align2::LEFT_TOP, "A live circuit lab", theme::body(14.5), theme::TEXT_DIM);
        // Who made it, where everybody who opens Kislap reads it. It is the way to the
        // window that says more.
        let mut credit = egui::text::LayoutJob::default();
        for (words, font, color) in [
            ("Created by ", theme::body(12.0), theme::TEXT_FAINT),
            (crate::about::CREATOR, theme::medium(12.0), theme::TEXT_DIM),
            (" for the students of ", theme::body(12.0), theme::TEXT_FAINT),
            (crate::about::CHAPTER, theme::body(12.0), theme::TEXT_FAINT),
        ] {
            credit.append(
                words,
                0.0,
                egui::TextFormat {
                    font_id: font,
                    color,
                    ..Default::default()
                },
            );
        }
        let credit = painter.layout_job(credit);
        let line = Rect::from_min_size(Pos2::new(left, top + 90.0), credit.size());
        let response = ui.interact(line.expand2(egui::vec2(4.0, 3.0)), ui.id().with("credit"), Sense::click());
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        painter.galley(line.min, credit, theme::TEXT_DIM);
        if hover > 0.0 {
            painter.line_segment(
                [line.left_bottom() + egui::vec2(0.0, 1.0), line.right_bottom() + egui::vec2(0.0, 1.0)],
                Stroke::new(1.0, theme::with_alpha(theme::TEXT_DIM, hover)),
            );
        }
        self.spot("home-credit", response.rect);
        if response.on_hover_text("About Kislap, and who made it").clicked() {
            *doing = Some(Doing::About);
        }

        for (place, (spot, icon, label, does, topic)) in ways.into_iter().enumerate() {
            let at = Pos2::new(left + (place % 2) as f32 * (column + GAP), grid_top + (place / 2) as f32 * 42.0);
            let button = Rect::from_min_size(at, egui::vec2(column, 34.0));
            let response = way(ui, button, icon, &label, place == 0);
            self.spot(spot, button);
            if response.hovered() {
                *pointed = Some(topic);
            }
            if response.clicked() {
                *doing = Some(does);
            }
        }
    }

    /// The picture at the head of the page: the dots of a bench, a circuit that runs,
    /// glints, and Kisla with what she has to say.
    fn home_picture(&mut self, ui: &mut Ui, painter: &egui::Painter, scene: Rect, new_here: bool, member: bool, pointed: &mut Option<Topic>) {
        let clock = self.clock;
        let age = clock - self.home_opened;
        let there = come(age as f32, 0.1);
        // The dots of the bench, clearing towards the words on the left.
        let mut y = scene.top() + 14.0;
        while y < scene.bottom() - 6.0 {
            let mut x = scene.left() + 10.0;
            while x < scene.right() - 6.0 {
                let clear = ((x - scene.left()) / 150.0).clamp(0.0, 1.0);
                painter.circle_filled(Pos2::new(x, y), 1.0, theme::with_alpha(theme::GRID_DOT_MAJOR, clear * there));
                x += 20.0;
            }
            y += 20.0;
        }
        glints(painter, scene, clock, there);

        // Where she stands, and what she does: what she was pressed for, what goes with
        // the thing the pointer is on, or something of her own. She is drawn over the edge
        // of the picture where what she holds up reaches past it.
        let feet = Pos2::new(scene.right() - 96.0, scene.bottom() - 11.0);
        let her = Rect::from_min_max(Pos2::new(feet.x - 34.0, feet.y - 28.0 * HER_PIXEL), Pos2::new(feet.x + 34.0, feet.y));
        let pressed = self.home_scene.poked.filter(|when| clock - when < 2.4);
        let (act, into) = match (pressed, self.home_scene.about) {
            (Some(when), _) => (film(HELLOS[self.home_scene.pokes % HELLOS.len()]), clock - when),
            (None, Some((topic, since))) if age >= ARRIVES => (film(topic.film(member)), clock - since),
            _ => idling(age),
        };

        // The circuit, under what she says and beside her.
        let circuit = Rect::from_min_max(Pos2::new(scene.left() + 16.0, scene.bottom() - 84.0), Pos2::new(her.left() - 14.0, scene.bottom() - 26.0));
        if circuit.width() >= 180.0 {
            live_circuit(painter, circuit, clock, come(age as f32, 0.3));
        }

        painter.add(egui::epaint::EllipseShape::filled(feet + egui::vec2(0.0, 1.0), egui::vec2(46.0, 6.0), Color32::from_black_alpha((90.0 * there) as u8)));
        mascot::draw(ui.painter(), feet, HER_PIXEL, &act.pose(into), there);
        let response = ui.interact(her, ui.id().with("kisla"), Sense::click());
        self.spot("home-kisla", response.rect);
        if response.hovered() {
            *pointed = Some(Topic::Kisla);
        }
        if response
            .on_hover_text(format!("{}. She gives the lessons, and watches what you do. Press her to say hello.", mascot::NAME))
            .clicked()
        {
            self.home_scene.poked = Some(clock);
            self.home_scene.pokes += 1;
            self.sound(crate::sound::Sound::Tick);
        }

        // What she says: a word about what the pointer is on, or her greeting. It comes
        // when she has arrived.
        let says = match self.home_scene.about {
            Some((topic, _)) => topic.word(member).to_owned(),
            None => greeting(mascot::hour_and_december().0, self.club_greeted().as_deref(), new_here),
        };
        let spoken = come(age as f32, ARRIVES as f32 - 0.5);
        let right = her.left() - 6.0;
        let room = (right - scene.left() - 12.0).min(252.0);
        if spoken > 0.0 && room >= 150.0 {
            let words = painter.layout(says, theme::body(12.5), theme::TEXT, room - 26.0);
            let size = egui::vec2(words.size().x + 26.0, words.size().y + 18.0);
            let bubble = Rect::from_min_size(Pos2::new(right - size.x, scene.top() + 16.0 + 4.0 * (1.0 - spoken)), size);
            let fill = theme::with_alpha(theme::PANEL_RAISED, spoken);
            // Its tail, at its lower corner, towards her head.
            let from = (bubble.bottom() - 30.0).max(bubble.top() + 8.0);
            painter.add(Shape::convex_polygon(
                vec![Pos2::new(bubble.right() - 1.0, from), Pos2::new(bubble.right() + 10.0, from + 15.0), Pos2::new(bubble.right() - 1.0, from + 16.0)],
                fill,
                Stroke::NONE,
            ));
            painter.rect_filled(bubble, 11.0, fill);
            painter.rect_stroke(bubble, 11.0, Stroke::new(1.0, theme::with_alpha(theme::BORDER, spoken)), StrokeKind::Inside);
            painter.galley_with_override_text_color(bubble.min + egui::vec2(13.0, 9.0), words, theme::with_alpha(theme::TEXT, spoken));
        }
    }

    /// The circuits that were opened lately, each a press away.
    fn home_lately(&mut self, ui: &mut Ui, doing: &mut Option<Doing>) {
        let lately: Vec<PathBuf> = self.settings.recent.iter().take(4).cloned().collect();
        if lately.is_empty() {
            return;
        }
        ui.add_space(12.0);
        let names: Vec<String> = lately
            .iter()
            .map(|path| {
                let name = path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();
                short(&name, 28)
            })
            .collect();
        let lead = ui.painter().layout_no_wrap("Opened lately".to_owned(), theme::body(12.0), theme::TEXT_FAINT);
        let widths: Vec<f32> = names
            .iter()
            .map(|name| ui.painter().layout_no_wrap(name.clone(), theme::medium(12.0), Color32::WHITE).size().x + 40.0)
            .collect();
        let total = lead.size().x + 12.0 + widths.iter().sum::<f32>() + 6.0 * (names.len() as f32 - 1.0);
        let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), Sense::hover());
        let mut left = (row.center().x - 0.5 * total).round();
        ui.painter().galley(Pos2::new(left, (row.center().y - 0.5 * lead.size().y).round()), lead.clone(), theme::TEXT_FAINT);
        left += lead.size().x + 12.0;
        for ((path, name), width) in lately.into_iter().zip(names).zip(widths) {
            let rect = Rect::from_min_size(Pos2::new(left, row.top()), egui::vec2(width, 28.0));
            left += width + 6.0;
            let response = ui.interact(rect, ui.id().with(("lately", &path)), Sense::click());
            let hover = ui.ctx().animate_bool(response.id, response.hovered());
            ui.painter().rect_filled(rect, 14.0, theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover));
            icons::paint(
                ui.painter(),
                Rect::from_center_size(Pos2::new(rect.left() + 17.0, rect.center().y), egui::vec2(12.0, 12.0)),
                Icon::Clock,
                theme::mix(theme::TEXT_DIM, Color32::WHITE, hover),
            );
            let words = ui.painter().layout_no_wrap(name, theme::medium(12.0), Color32::WHITE);
            ui.painter().galley(Pos2::new(rect.left() + 30.0, (rect.center().y - 0.5 * words.size().y).round()), words, Color32::WHITE);
            if response.on_hover_text(path.display().to_string()).clicked() {
                *doing = Some(Doing::File(path));
            }
        }
    }

    /// The other rooms of Kislap, four abreast: each with a small drawing that moves, and
    /// the two that can be worked through with how much of them is done.
    fn home_doors(&mut self, ui: &mut Ui, wide: f32, pointed: &mut Option<Topic>, doing: &mut Option<Doing>) {
        let card = ((wide - 3.0 * GAP) / 4.0).floor();
        let lessons = crate::tour::TOURS.len();
        let watched = crate::tour::TOURS.iter().filter(|tour| self.settings.watched.iter().any(|id| id == tour.id)).count();
        let problems = crate::practice::PROBLEMS.len();
        let solved = self.settings.solved.len().min(problems);
        // Two short lines under each name, broken where the sense breaks.
        let doors = [
            ("home-watch", Art::Lessons, "Lessons to watch", format!("Kisla shows you how.\n{watched} of {lessons} watched."), Some(watched as f32 / lessons.max(1) as f32), Topic::Watch),
            ("home-practice", Art::Practice, "Practice", format!("Solve by hand, then check.\n{solved} of {problems} done."), Some(solved as f32 / problems.max(1) as f32), Topic::Practice),
            ("home-apply", Art::Apply, "Apply it", "Real things to design,\na stage at a time.".to_owned(), None, Topic::Apply),
            ("home-radio", Art::Radio, "Radio bench", "Antennas, matching,\nthe Smith chart.".to_owned(), None, Topic::Radio),
        ];
        let (clock, age) = (self.clock, (self.clock - self.home_opened) as f32);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (spot, art, name, gist, share, topic) in doors {
                let response = door(ui, art, name, &gist, share, card, clock, age);
                self.spot(spot, response.rect);
                if response.hovered() {
                    *pointed = Some(topic);
                }
                if response.clicked() {
                    *doing = Some(match topic {
                        Topic::Watch => Doing::Watch,
                        Topic::Practice => Doing::Practice,
                        Topic::Apply => Doing::Apply,
                        _ => Doing::Radio,
                    });
                }
            }
        });
    }

    /// Six circuits that already work, three abreast, each with the sign that it runs.
    fn home_circuits(&mut self, ui: &mut Ui, wide: f32, member: bool, pointed: &mut Option<Topic>, doing: &mut Option<Doing>) {
        let all = crate::examples::EXAMPLES.len();
        ui.horizontal(|ui| {
            ui.label(RichText::new("Circuits that already work").font(theme::medium(13.0)).color(Color32::WHITE));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(format!("All {all} are under Examples, in the bar above")).font(theme::body(11.5)).color(theme::TEXT_FAINT));
            });
        });
        ui.add_space(8.0);
        let card = ((wide - 2.0 * GAP) / 3.0).floor();
        let ids = if member { FOR_MEMBERS } else { FOR_EVERYBODY };
        for row in ids.chunks(3) {
            let of_row = row.iter().filter_map(|id| crate::examples::EXAMPLES.iter().find(|example| example.id == *id));
            let high = crate::app::example_cards_high(ui, of_row, card);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                for id in row {
                    let Some(index) = crate::examples::EXAMPLES.iter().position(|example| example.id == *id) else {
                        continue;
                    };
                    let shown = example_card(ui, &crate::examples::EXAMPLES[index], card, high, false);
                    running(ui.painter(), shown.rect, self.clock, index);
                    self.spot(&format!("home-example:{id}"), shown.rect);
                    if shown.hovered() {
                        *pointed = Some(Topic::Circuit(index));
                    }
                    if shown.clicked() {
                        *doing = Some(Doing::Example(index));
                    }
                }
            });
            ui.add_space(8.0);
        }
    }

    /// The Arcade Club: what it opens, and the way to sign in; or who is signed in.
    fn home_club(&mut self, ui: &mut Ui, wide: f32, member: bool, pointed: &mut Option<Topic>, doing: &mut Option<Doing>) {
        let clock = self.clock;
        let name = format!("The Arcade Club of {}", crate::about::CHAPTER);
        let gist = match self.club_member() {
            Some(who) => format!("Signed in as {who}. Everything in Kislap is open on this computer."),
            None => format!("For its members: {}", lower_first(crate::edition::FOR_MEMBERS)),
        };
        // The word on the button at its right end, and the room that leaves for the rest:
        // the card is as tall as what is said on it, which with a long name is three lines.
        let word = if member { "The club" } else { "Sign in" };
        let label = ui.painter().layout_no_wrap(word.to_owned(), theme::medium(12.5), theme::CANVAS);
        let button_wide = label.size().x + 30.0;
        let room = wide - 70.0 - 16.0 - button_wide - 16.0;
        let gist = ui.painter().layout(gist, theme::body(11.5), theme::TEXT_DIM, room);
        let high = (29.0 + gist.size().y + 12.0).max(66.0);
        let (rect, response) = ui.allocate_exact_size(egui::vec2(wide, high), Sense::click());
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 12.0, theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover));
        painter.rect_stroke(rect, 12.0, Stroke::new(1.0, theme::with_alpha(theme::GOLD, 0.55 * hover)), StrokeKind::Inside);
        if member {
            // A light that passes over the card of somebody who is in, now and then.
            let pass = (clock.rem_euclid(6.0) / 1.1) as f32;
            if pass < 1.0 {
                let at = rect.left() - 80.0 + (rect.width() + 160.0) * pass;
                let mut band = egui::Mesh::default();
                let lit = theme::with_alpha(theme::GOLD, 0.07);
                for (x, color) in [(at - 46.0, Color32::TRANSPARENT), (at, lit), (at + 46.0, Color32::TRANSPARENT)] {
                    band.colored_vertex(Pos2::new(x + 18.0, rect.top()), color);
                    band.colored_vertex(Pos2::new(x - 18.0, rect.bottom()), color);
                }
                band.add_triangle(0, 1, 2);
                band.add_triangle(1, 2, 3);
                band.add_triangle(2, 3, 4);
                band.add_triangle(3, 4, 5);
                painter.add(Shape::mesh(band));
            }
        }
        let tile = Rect::from_min_size(Pos2::new(rect.left() + 17.0, rect.center().y - 18.0), egui::vec2(36.0, 36.0));
        painter.rect_filled(tile, 9.0, theme::mix(theme::PANEL, theme::PANEL_RAISED, hover));
        if !member {
            // The lock breathes: it is waiting to be opened.
            let breath = 0.5 + 0.5 * ((clock * 1.6).sin() as f32);
            painter.rect_stroke(tile.expand(1.5 + 1.5 * breath), 10.5, Stroke::new(1.0, theme::with_alpha(theme::GOLD, 0.12 + 0.3 * breath)), StrokeKind::Outside);
        }
        icons::paint(&painter, tile.shrink(9.0), if member { Icon::People } else { Icon::Lock }, if member { theme::GOLD } else { theme::TEXT });
        let left = rect.left() + 70.0;
        let button = Rect::from_min_size(Pos2::new(rect.right() - 16.0 - button_wide, rect.center().y - 16.0), egui::vec2(button_wide, 32.0));
        painter.text(Pos2::new(left, rect.top() + 12.0), Align2::LEFT_TOP, name, theme::medium(12.5), Color32::WHITE);
        painter.galley(Pos2::new(left, rect.top() + 29.0), gist, theme::TEXT_DIM);
        let (fill, ink) = if member {
            (theme::mix(theme::PANEL, theme::PANEL_RAISED, hover), theme::TEXT)
        } else {
            (theme::mix(theme::TEXT, Color32::WHITE, hover), theme::CANVAS)
        };
        painter.rect_filled(button, 8.0, fill);
        let label = painter.layout_no_wrap(word.to_owned(), theme::medium(12.5), ink);
        painter.galley(Pos2::new((button.center().x - 0.5 * label.size().x).round(), (button.center().y - 0.5 * label.size().y).round()), label, ink);
        self.spot("home-club", button);
        if response.hovered() {
            *pointed = Some(Topic::Club);
        }
        if response.clicked() {
            *doing = Some(Doing::Club);
        }
    }
}

/// A sentence with its first letter made small, to go on after a colon.
fn lower_first(text: &str) -> String {
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_lowercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// A name cut to so many letters, with three dots where it was cut.
fn short(name: &str, most: usize) -> String {
    if name.chars().count() <= most {
        return name.to_owned();
    }
    let kept: String = name.chars().take(most.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}

/// How wide a way to begin is drawn: its sign, its words, and room around them.
fn way_width(ui: &Ui, label: &str) -> f32 {
    ui.painter().layout_no_wrap(label.to_owned(), theme::medium(13.0), Color32::WHITE).size().x + 52.0
}

/// A way to begin: a sign and a few words. The first of them is the white one.
fn way(ui: &mut Ui, rect: Rect, icon: Icon, label: &str, chief: bool) -> egui::Response {
    let response = ui.interact(rect, ui.id().with(("way", label)), Sense::click());
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let press = ui.ctx().animate_bool_with_time(response.id.with("press"), response.is_pointer_button_down_on(), 0.08);
    let shown = rect.shrink(press);
    let (fill, ink) = if chief {
        (theme::mix(theme::TEXT, Color32::WHITE, hover), theme::CANVAS)
    } else {
        (theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover), Color32::WHITE)
    };
    ui.painter().rect_filled(shown, 10.0, fill);
    if !chief {
        ui.painter().rect_stroke(shown, 10.0, Stroke::new(1.0, theme::with_alpha(theme::GOLD, 0.5 * hover)), StrokeKind::Inside);
    }
    // The sign leans forward a little under the pointer.
    icons::paint(ui.painter(), Rect::from_center_size(Pos2::new(shown.left() + 22.0 + 1.5 * hover, shown.center().y), egui::vec2(13.0, 13.0)), icon, ink);
    let words = ui.painter().layout_no_wrap(label.to_owned(), theme::medium(13.0), ink);
    ui.painter().galley(Pos2::new(shown.left() + 38.0, (shown.center().y - 0.5 * words.size().y).round()), words, ink);
    response
}

/// The drawing of a way into another room of Kislap.
#[derive(Clone, Copy)]
enum Art {
    /// A screen with the sign to play.
    Lessons,
    /// A target, and a ring going out from its middle.
    Practice,
    /// Three stages, done one after another.
    Apply,
    /// An antenna that sends.
    Radio,
}

/// A way into another room: its drawing, which moves, its name, what is there, and for
/// what can be worked through a line that says how much of it is done.
#[allow(clippy::too_many_arguments)]
fn door(ui: &mut Ui, art: Art, name: &str, gist: &str, share: Option<f32>, width: f32, clock: f64, age: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, DOOR_HIGH), Sense::click());
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let press = ui.ctx().animate_bool_with_time(response.id.with("press"), response.is_pointer_button_down_on(), 0.08);
        let rect = rect.shrink(1.2 * press);
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 12.0, theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover));
        painter.rect_stroke(rect, 12.0, Stroke::new(1.0, theme::with_alpha(theme::GOLD, 0.55 * hover)), StrokeKind::Inside);
        let tile = Rect::from_min_size(rect.min + egui::vec2(14.0, 14.0), egui::vec2(44.0, 44.0));
        painter.rect_filled(tile, 11.0, theme::mix(theme::PANEL, theme::CANVAS, hover));
        draw(&painter, tile, art, clock, hover);
        let left = tile.right() + 12.0;
        painter.text(Pos2::new(left, rect.top() + 11.0), Align2::LEFT_TOP, name, theme::medium(13.0), Color32::WHITE);
        let room = rect.right() - 12.0 - left;
        let words = painter.layout(gist.to_owned(), theme::body(11.5), theme::TEXT_DIM, room);
        painter.galley(Pos2::new(left, rect.top() + 29.0), words, theme::TEXT_DIM);
        if let Some(share) = share {
            // How much of it is done: a line that fills when the page opens.
            let line = Rect::from_min_size(Pos2::new(left, rect.bottom() - 9.0), egui::vec2(room, 3.0));
            painter.rect_filled(line, 1.5, theme::mix(theme::PANEL_HOVER, theme::TEXT_FAINT, 0.25));
            let filled = share.clamp(0.0, 1.0) * come(age, 0.45);
            if filled > 0.0 {
                painter.rect_filled(Rect::from_min_size(line.min, egui::vec2((room * filled).max(3.0), 3.0)), 1.5, theme::GOLD);
            }
        }
    }
    response
}

/// The drawing of a way in, in its tile. Each does one small thing over and over, and a
/// little more of it under the pointer.
fn draw(painter: &egui::Painter, tile: Rect, art: Art, clock: f64, hover: f32) {
    let ink = theme::mix(theme::TEXT, Color32::WHITE, hover);
    let line = Stroke::new(1.6, ink);
    let middle = tile.center();
    match art {
        Art::Lessons => {
            // The sign to play beats, as a thing that wants to be pressed.
            let screen = Rect::from_center_size(middle - egui::vec2(0.0, 2.0), egui::vec2(28.0, 19.0));
            painter.rect_stroke(screen, 4.0, line, StrokeKind::Inside);
            painter.line_segment([middle + egui::vec2(-7.0, 12.5), middle + egui::vec2(7.0, 12.5)], line);
            let lit = beat(clock, 2.6).max(hover);
            let size = 4.4 * (1.0 + 0.2 * lit);
            let at = screen.center() + egui::vec2(0.6, 0.0);
            painter.add(Shape::convex_polygon(
                vec![at + egui::vec2(-0.8 * size, -size), at + egui::vec2(1.1 * size, 0.0), at + egui::vec2(-0.8 * size, size)],
                theme::mix(ink, theme::GOLD, lit),
                Stroke::NONE,
            ));
        }
        Art::Practice => {
            // A ring goes out from the middle of the target: an answer that lands.
            painter.circle_stroke(middle, 13.0, line);
            painter.circle_stroke(middle, 7.5, Stroke::new(1.4, theme::with_alpha(ink, 0.6)));
            let out = (clock * (0.45 + 0.5 * f64::from(hover))).fract() as f32;
            painter.circle_stroke(middle, 3.0 + 10.0 * out, Stroke::new(1.3, theme::with_alpha(theme::GOLD, 0.85 * (1.0 - out))));
            painter.circle_filled(middle, 2.8, theme::GOLD);
        }
        Art::Apply => {
            // Three stages on a line, done one after another; then all three stand a moment.
            let step = ((clock / 0.65) as i64).rem_euclid(5);
            painter.line_segment([middle + egui::vec2(-13.0, 0.0), middle + egui::vec2(13.0, 0.0)], Stroke::new(1.4, theme::with_alpha(ink, 0.45)));
            for stage in 0..3i64 {
                let at = middle + egui::vec2((stage as f32 - 1.0) * 13.0, 0.0);
                let done = stage < step;
                let mark = Rect::from_center_size(at, egui::vec2(8.0, 8.0));
                painter.rect_filled(mark, 2.5, if done { theme::GOLD } else { theme::mix(theme::PANEL, theme::CANVAS, hover) });
                painter.rect_stroke(mark, 2.5, Stroke::new(1.4, if done { theme::GOLD } else { ink }), StrokeKind::Inside);
            }
        }
        Art::Radio => {
            // The antenna sends: arcs leave its tip to both sides and fade.
            let tip = middle + egui::vec2(0.0, -6.0);
            painter.line_segment([tip, middle + egui::vec2(0.0, 13.0)], line);
            painter.line_segment([middle + egui::vec2(-6.0, 13.0), middle + egui::vec2(6.0, 13.0)], line);
            painter.circle_filled(tip, 2.4, theme::mix(ink, theme::GOLD, 0.5 + 0.5 * hover));
            for wave in 0..2 {
                let out = (clock * 0.75 + f64::from(wave) * 0.5).fract() as f32;
                let radius = 5.0 + 11.0 * out;
                let sent = Stroke::new(1.4, theme::with_alpha(theme::GOLD, 0.9 * (1.0 - out)));
                for side in [-1.0f32, 1.0] {
                    let arc: Vec<Pos2> = (0..=8)
                        .map(|step| {
                            let angle = (-50.0 + 100.0 * step as f32 / 8.0).to_radians();
                            tip + egui::vec2(side * radius * angle.cos(), radius * angle.sin())
                        })
                        .collect();
                    painter.add(Shape::line(arc, sent));
                }
            }
        }
    }
}

/// The sign that a circuit runs: three dots under its drawing, lit one after another, as
/// current goes along a wire.
fn running(painter: &egui::Painter, card: Rect, clock: f64, nth: usize) {
    let middle = Pos2::new(card.left() + 35.0, card.top() + 51.5);
    let phase = clock * 1.4 + nth as f64 * 0.37;
    for dot in 0..3 {
        let since = (phase - f64::from(dot) * 0.2).rem_euclid(1.0) as f32;
        let lit = (1.0 - 2.4 * since).max(0.0);
        painter.circle_filled(middle + egui::vec2((dot as f32 - 1.0) * 7.0, 0.0), 1.7, theme::mix(theme::PANEL_HOVER, theme::GOLD, lit));
    }
}

/// A small circuit that runs, drawn as the bench draws one: a battery, a resistor and an
/// LED in a loop, the current going round as dots, and the LED lit. `there` is how much of
/// it has come in.
fn live_circuit(painter: &egui::Painter, area: Rect, clock: f64, there: f32) {
    if there <= 0.0 {
        return;
    }
    let ink = theme::with_alpha(theme::SYMBOL, 0.6 * there);
    let wire = Stroke::new(1.5, ink);
    let (left, right, top, foot) = (area.left(), area.right(), area.top(), area.bottom());
    let middle = 0.5 * (top + foot);
    let resistor = left + 0.36 * (right - left);
    let led = left + 0.72 * (right - left);
    let at = |x: f32, y: f32| Pos2::new(x, y);
    for (from, to) in [
        (at(left, middle - 5.0), at(left, top)),
        (at(left, top), at(resistor - 18.0, top)),
        (at(resistor + 18.0, top), at(led - 8.0, top)),
        (at(led + 7.0, top), at(right, top)),
        (at(right, top), at(right, foot)),
        (at(right, foot), at(left, foot)),
        (at(left, foot), at(left, middle + 5.0)),
    ] {
        painter.line_segment([from, to], wire);
    }
    // The battery: its long plate is the positive one.
    painter.line_segment([at(left - 9.0, middle - 5.0), at(left + 9.0, middle - 5.0)], Stroke::new(1.8, ink));
    painter.line_segment([at(left - 5.0, middle + 5.0), at(left + 5.0, middle + 5.0)], Stroke::new(2.8, ink));
    painter.line_segment([at(left + 13.0, middle - 13.0), at(left + 19.0, middle - 13.0)], Stroke::new(1.2, ink));
    painter.line_segment([at(left + 16.0, middle - 16.0), at(left + 16.0, middle - 10.0)], Stroke::new(1.2, ink));
    // The resistor.
    let teeth: Vec<Pos2> = [(-18.0, 0.0), (-15.0, -5.0), (-9.0, 5.0), (-3.0, -5.0), (3.0, 5.0), (9.0, -5.0), (15.0, 5.0), (18.0, 0.0)]
        .iter()
        .map(|(x, y)| at(resistor + x, top + y))
        .collect();
    painter.add(Shape::line(teeth, wire));
    // The LED, and the light it gives: it breathes a little, as a thing that is on.
    let glowing = 0.78 + 0.22 * ((clock * 1.7).sin() as f32);
    theme::glow(painter, at(led, top), 30.0, theme::RED, 0.6 * glowing * there);
    painter.add(Shape::convex_polygon(
        vec![at(led - 8.0, top - 7.0), at(led + 6.0, top), at(led - 8.0, top + 7.0)],
        theme::with_alpha(theme::RED, 0.9 * there),
        Stroke::NONE,
    ));
    painter.line_segment([at(led + 6.5, top - 7.0), at(led + 6.5, top + 7.0)], Stroke::new(1.8, ink));
    for ray in 0..2 {
        let from = at(led + 2.0 + 6.0 * ray as f32, top - 12.0);
        painter.line_segment([from, from + egui::vec2(5.0, -5.0)], Stroke::new(1.2, theme::with_alpha(theme::RED, 0.8 * glowing * there)));
    }
    // The current: dots that go round, out of the long plate of the battery and back.
    let corners = [at(left, middle - 5.0), at(left, top), at(right, top), at(right, foot), at(left, foot), at(left, middle + 5.0)];
    let lengths: Vec<f32> = corners.windows(2).map(|pair| (pair[1] - pair[0]).length()).collect();
    let whole: f32 = lengths.iter().sum();
    let apart = 24.0;
    let mut along = ((clock * 36.0) as f32).rem_euclid(apart);
    while along < whole {
        let mut rest = along;
        for (pair, length) in corners.windows(2).zip(&lengths) {
            if rest <= *length {
                let dot = pair[0] + (pair[1] - pair[0]) * (rest / length.max(1.0));
                painter.circle_filled(dot, 2.1, theme::with_alpha(theme::GOLD, there));
                break;
            }
            rest -= length;
        }
        along += apart;
    }
}

/// Glints in the picture: a spark here and there that comes and goes. Kislap is the word
/// for one.
fn glints(painter: &egui::Painter, scene: Rect, clock: f64, there: f32) {
    const WHERE: [(f32, f32); 7] = [(0.10, 0.24), (0.31, 0.13), (0.50, 0.50), (0.20, 0.58), (0.62, 0.20), (0.93, 0.12), (0.44, 0.84)];
    for (nth, (across, down)) in WHERE.iter().enumerate() {
        let lit = (((clock * 0.8 + nth as f64 * 1.9).sin() as f32).max(0.0)).powi(4) * there;
        if lit <= 0.02 {
            continue;
        }
        let at = Pos2::new(scene.left() + across * scene.width(), scene.top() + down * scene.height());
        let long = 2.0 + 3.5 * lit;
        let thin = 0.9;
        let colour = theme::with_alpha(theme::GOLD, 0.85 * lit);
        for (wide, high) in [(long, thin), (thin, long)] {
            painter.add(Shape::convex_polygon(
                vec![at + egui::vec2(-wide, 0.0), at + egui::vec2(0.0, -high), at + egui::vec2(wide, 0.0), at + egui::vec2(0.0, high)],
                colour,
                Stroke::NONE,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_circuits_on_the_home_page_are_circuits_there_are() {
        for id in FOR_EVERYBODY {
            assert!(crate::edition::PUBLIC_EXAMPLES.contains(&id), "{id} is not open to everybody");
        }
        for id in FOR_EVERYBODY.iter().chain(&FOR_MEMBERS) {
            assert!(crate::examples::find_any(id).is_some(), "no circuit called {id}");
        }
        assert_eq!(lower_first("The ESP32 family."), "the ESP32 family.");
        assert_eq!(short("a circuit with a very long name indeed", 12), "a circuit w…");
        assert_eq!(short("short", 12), "short");
    }

    /// Everything Kisla does on the page is a film of hers there is: a name that is
    /// written wrongly would leave her standing still, and nobody would know why.
    #[test]
    fn everything_kisla_does_on_the_home_page_is_a_film_of_hers() {
        let mut names: Vec<&str> = vec!["arrive"];
        names.extend(IDLES.iter().map(|(name, _)| *name));
        names.extend(HELLOS);
        let mut topics = vec![Topic::New, Topic::Open, Topic::First, Topic::Screen, Topic::Watch, Topic::Practice, Topic::Apply, Topic::Radio, Topic::Club, Topic::Kisla];
        topics.extend((0..crate::examples::EXAMPLES.len()).map(Topic::Circuit));
        for topic in &topics {
            names.push(topic.film(false));
            names.push(topic.film(true));
            // And what she says of it is a sentence, short enough for where it is said.
            for word in [topic.word(false), topic.word(true)] {
                assert!(word.ends_with('.') && (20..=80).contains(&word.chars().count()), "{word}");
            }
        }
        for name in names {
            assert!(Act::named(name).is_some(), "Kisla has no film called \"{name}\"");
        }
        // Every circuit that is set out on the page has a film of its own.
        for id in FOR_EVERYBODY.iter().chain(&FOR_MEMBERS) {
            let index = crate::examples::EXAMPLES.iter().position(|example| example.id == *id).unwrap();
            assert_ne!(Topic::Circuit(index).film(false), "it works", "{id} has no film of its own");
        }
    }

    #[test]
    fn she_arrives_and_then_does_things_of_her_own() {
        assert_eq!(idling(0.3).0, film("arrive"));
        // After she has arrived she welcomes, and each thing she does begins at its beginning.
        let (act, into) = idling(ARRIVES + 0.1);
        assert_eq!(act, film("welcome"));
        assert!((into - 0.1).abs() < 1e-9);
        // Round and round: after the last of them the first again.
        let round: f64 = IDLES.iter().map(|(_, seconds)| seconds).sum();
        assert_eq!(idling(ARRIVES + round + 0.1).0, film("welcome"));
        assert_eq!(idling(ARRIVES + 2.5).0, film("idle"));
    }

    #[test]
    fn she_greets_by_the_hour_and_by_name() {
        assert_eq!(greeting(8.0, None, false), "Good morning. What shall we build today?");
        assert_eq!(greeting(13.5, Some("Juan Miguel"), false), "Good afternoon, Juan Miguel. What shall we build today?");
        assert_eq!(greeting(21.0, Some("Maria"), false), "Good evening, Maria. What shall we build today?");
        assert!(greeting(8.0, Some("Maria"), true).starts_with("Hello! I am Kisla."));
        // What comes in comes in once, and stays.
        assert_eq!(come(0.0, 0.2), 0.0);
        assert_eq!(come(5.0, 0.2), 1.0);
        assert_eq!(beat(0.9, 2.0), 0.0);
        assert!(beat(0.16, 2.0) > 0.9);
    }
}
