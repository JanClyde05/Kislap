//! The home page: what Kislap opens on.
//!
//! Somebody who starts Kislap for the first time used to be put straight in front of the
//! bench, with a circuit already running on it: a screen full of things, and no word of
//! where to begin. The home page is said first instead. It says what this is and who made
//! it, and it holds every way in: a new circuit, a circuit of one's own, the lesson that
//! shows how, the circuits that already work, practice, the applications, the radio bench
//! and the Arcade Club.
//!
//! It lies over the bench, under the bar at the top, and the bench is there behind it as it
//! was left. The house in the bar brings it back at any time; Escape, its cross, or
//! anything that is chosen on it or in the bar puts it away.

use crate::app::{door_card, example_card, App};
use crate::icons::{self, Icon};
use crate::shell::Leaving;
use crate::theme;
use egui::{Align, Color32, Id, Layout, Order, Pos2, Rect, RichText, Sense, Ui, UiBuilder};
use std::path::PathBuf;

/// The circuits that are set out on the page: a first look at what there is. Somebody who
/// is signed in to the club is shown some of what that opened.
const FOR_EVERYBODY: [&str; 6] = ["led", "divider", "bell", "blink", "blinker", "night"];
const FOR_MEMBERS: [&str; 6] = ["led", "divider", "blink", "esp-blink", "esp-web", "timer"];

/// How wide what is on the page is at most, and the room between two cards.
const WIDEST: f32 = 1040.0;
const GAP: f32 = 10.0;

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

impl App {
    /// Puts the home page over the bench.
    pub(crate) fn open_home(&mut self) {
        if !self.home_open {
            self.home_opened = self.clock;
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
        let member = crate::edition::club();
        // Somebody who has done nothing here yet is shown how first.
        let new_here = self.settings.watched.is_empty() && self.settings.recent.is_empty() && self.settings.solved.is_empty();
        let tall_id = Id::new("home page tall");
        let tall: f32 = ctx.data(|data| data.get_temp(tall_id)).unwrap_or(560.0);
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
                self.home_head(ui, &mut doing);
                ui.add_space(18.0);
                self.home_ways(ui, new_here, &mut doing);
                self.home_lately(ui, &mut doing);
                ui.add_space(22.0);
                self.home_doors(ui, wide, &mut doing);
                ui.add_space(20.0);
                self.home_circuits(ui, wide, member, &mut doing);
                ui.add_space(16.0);
                self.home_club(ui, wide, member, &mut doing);
                ui.add_space(14.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(format!("Version {}  ·  Kislap is free and may not be sold.", crate::edition::version()))
                            .font(theme::body(11.5))
                            .color(theme::TEXT_FAINT),
                    );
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

    /// The head of the page: the mark, the name, what it is, and who made it.
    fn home_head(&mut self, ui: &mut Ui, doing: &mut Option<Doing>) {
        let wide = ui.available_width();
        let (mark, _) = ui.allocate_exact_size(egui::vec2(wide, 24.0), Sense::hover());
        let beat = 0.5 + 0.5 * ((self.clock * 2.4).sin() as f32);
        // The mark is keyed in when the page opens, as it is in the bar when Kislap does.
        let sent = (((self.clock - self.home_opened) - 0.15) / 0.66) as f32;
        icons::logo(ui.painter(), mark.center(), 96.0, theme::TEXT, theme::with_alpha(theme::GOLD, 0.6 + 0.4 * beat), sent);
        ui.add_space(10.0);
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(RichText::new("Kislap").font(theme::heading_bold(42.0)).color(Color32::WHITE));
            ui.label(RichText::new("A live circuit lab").font(theme::body(14.5)).color(theme::TEXT_DIM));
        });
        ui.add_space(8.0);
        // Who made it, where everybody who opens Kislap reads it. It is the way to the
        // window that says more.
        let line = ui.scope(crate::about::credit_line).response.rect;
        let credit = ui.interact(Rect::from_center_size(line.center(), egui::vec2(430.0, line.height() + 6.0)), ui.id().with("credit"), Sense::click());
        self.spot("home-credit", credit.rect);
        if credit.on_hover_text("About Kislap, and who made it").clicked() {
            *doing = Some(Doing::About);
        }
    }

    /// The ways to begin, in a row: a new circuit, one of one's own, and the two lessons
    /// that show how. For somebody who is new here the lesson is the first of them.
    fn home_ways(&mut self, ui: &mut Ui, new_here: bool, doing: &mut Option<Doing>) {
        let lesson = |id: &str, lead: &str| {
            let index = crate::tour::lesson(id)?;
            Some((index, format!("{lead}  ·  {}", crate::tour::minutes(&crate::tour::TOURS[index]))))
        };
        let first = lesson("first", "Watch it being done");
        let screen = lesson("screen", "A tour of the screen");
        let mut ways: Vec<(&str, Icon, String, Doing)> = Vec::new();
        if let (true, Some((index, label))) = (new_here, &first) {
            ways.push(("home-first", Icon::Play, label.clone(), Doing::Lesson(*index)));
        }
        ways.push(("home-new", Icon::New, "Start a circuit".to_owned(), Doing::New));
        ways.push(("home-open", Icon::Open, "Open a circuit...".to_owned(), Doing::Open));
        if let (false, Some((index, label))) = (new_here, &first) {
            ways.push(("home-first", Icon::Play, label.clone(), Doing::Lesson(*index)));
        }
        if let Some((index, label)) = &screen {
            ways.push(("home-screen", Icon::Play, label.clone(), Doing::Lesson(*index)));
        }
        let widths: Vec<f32> = ways.iter().map(|(_, _, label, _)| way_width(ui, label)).collect();
        let total = widths.iter().sum::<f32>() + GAP * (ways.len() as f32 - 1.0);
        let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 38.0), Sense::hover());
        let mut left = (row.center().x - 0.5 * total).round();
        for (place, ((spot, icon, label, does), width)) in ways.into_iter().zip(widths).enumerate() {
            let rect = Rect::from_min_size(Pos2::new(left, row.top()), egui::vec2(width, 38.0));
            left += width + GAP;
            let response = way(ui, rect, icon, &label, place == 0);
            self.spot(spot, rect);
            if response.clicked() {
                *doing = Some(does);
            }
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

    /// The other rooms of Kislap, four abreast.
    fn home_doors(&mut self, ui: &mut Ui, wide: f32, doing: &mut Option<Doing>) {
        let card = ((wide - 3.0 * GAP) / 4.0).floor();
        let watched = crate::tour::TOURS.iter().filter(|tour| self.settings.watched.iter().any(|id| id == tour.id)).count();
        // Two short lines under each name, broken where the sense breaks.
        let lessons = format!("Kisla shows you how.\n{watched} of {} watched.", crate::tour::TOURS.len());
        let practice = format!("Solve by hand, then check.\n{} of {} done.", self.settings.solved.len(), crate::practice::PROBLEMS.len());
        let doors = [
            ("home-watch", Icon::Play, "Lessons to watch", lessons.as_str(), 0),
            ("home-practice", Icon::Target, "Practice", practice.as_str(), 1),
            ("home-apply", Icon::Book, "Apply it", "Real things to design,\na stage at a time.", 2),
            ("home-radio", Icon::Antenna, "Radio bench", "Antennas, matching,\nthe Smith chart.", 3),
        ];
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (spot, icon, name, gist, which) in doors {
                let door = door_card(ui, icon, name, gist, card);
                self.spot(spot, door.rect);
                if door.clicked() {
                    *doing = Some(match which {
                        0 => Doing::Watch,
                        1 => Doing::Practice,
                        2 => Doing::Apply,
                        _ => Doing::Radio,
                    });
                }
            }
        });
    }

    /// Six circuits that already work, three abreast.
    fn home_circuits(&mut self, ui: &mut Ui, wide: f32, member: bool, doing: &mut Option<Doing>) {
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
                    self.spot(&format!("home-example:{id}"), shown.rect);
                    if shown.clicked() {
                        *doing = Some(Doing::Example(index));
                    }
                }
            });
            ui.add_space(8.0);
        }
    }

    /// The Arcade Club: what it opens, and the way to sign in; or who is signed in.
    fn home_club(&mut self, ui: &mut Ui, wide: f32, member: bool, doing: &mut Option<Doing>) {
        let (rect, response) = ui.allocate_exact_size(egui::vec2(wide, 66.0), Sense::click());
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 10.0, theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover));
        let tile = Rect::from_min_size(rect.min + egui::vec2(17.0, 15.0), egui::vec2(36.0, 36.0));
        painter.rect_filled(tile, 9.0, theme::mix(theme::PANEL, theme::PANEL_RAISED, hover));
        icons::paint(&painter, tile.shrink(9.0), if member { Icon::People } else { Icon::Lock }, if member { theme::GOLD } else { theme::TEXT });
        let left = rect.left() + 70.0;
        // The word on the button at its right end, and the room that leaves for the rest.
        let word = if member { "The club" } else { "Sign in" };
        let label = painter.layout_no_wrap(word.to_owned(), theme::medium(12.5), theme::CANVAS);
        let button = Rect::from_min_size(Pos2::new(rect.right() - 16.0 - (label.size().x + 30.0), rect.center().y - 16.0), egui::vec2(label.size().x + 30.0, 32.0));
        let name = format!("The Arcade Club of {}", crate::about::CHAPTER);
        painter.text(Pos2::new(left, rect.top() + 12.0), egui::Align2::LEFT_TOP, name, theme::medium(12.5), Color32::WHITE);
        let gist = match self.club_member() {
            Some(who) => format!("Signed in as {who}. Everything in Kislap is open on this computer."),
            None => format!("For its members: {}", lower_first(crate::edition::FOR_MEMBERS)),
        };
        let gist = painter.layout(gist, theme::body(11.5), theme::TEXT_DIM, button.left() - 16.0 - left);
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

/// A way to begin: a sign and a few words. The first of the row is the white one.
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
    icons::paint(ui.painter(), Rect::from_center_size(Pos2::new(shown.left() + 22.0, shown.center().y), egui::vec2(13.0, 13.0)), icon, ink);
    let words = ui.painter().layout_no_wrap(label.to_owned(), theme::medium(13.0), ink);
    ui.painter().galley(Pos2::new(shown.left() + 38.0, (shown.center().y - 0.5 * words.size().y).round()), words, ink);
    response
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
}
