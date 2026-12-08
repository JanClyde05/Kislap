//! The page where a member of the Arcade Club signs in, and what the application does with
//! the answer of the club's list.
//!
//! `club.rs` asks the list; this is what is seen of it. The page is a window over the
//! work, like the one that says who made Kislap. It opens from the File menu, from the home
//! page, and by itself when something that is the club's is pressed by somebody who is not
//! signed in: a tile of the palette with a lock on it, a circuit with one.
//!
//! The list is asked on a thread of its own, so that a slow network does not hold the
//! window still. Nothing is asked until "Sign in" is pressed; and when the program starts
//! with a pass that is a month old, the list is asked again without a word, to see that the
//! member is still on it.

use crate::app::App;
use crate::club::{self, Answer, Pass};
use crate::edition;
use crate::icons::{self, Icon};
use crate::sound::Sound;
use crate::theme;
use egui::{Color32, Frame, Margin, Pos2, Rect, RichText, Sense, Ui};
use std::sync::mpsc::{Receiver, TryRecvError};

/// How a line of the page is meant, which is the colour it is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    /// Why the page opened by itself.
    Lead,
    Good,
    Wrong,
}

impl Tone {
    fn colour(self) -> Color32 {
        match self {
            Tone::Lead => theme::GOLD,
            Tone::Good => theme::GREEN,
            Tone::Wrong => theme::ORANGE,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Tone::Lead => "lead",
            Tone::Good => "good",
            Tone::Wrong => "wrong",
        }
    }
}

/// What the list is being asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Asked {
    /// Somebody pressed "Sign in" with this typed.
    SignIn(String),
    /// A pass that is a month old is looked at again.
    Again(Pass),
}

/// The page, and what it waits for.
pub(crate) struct Club {
    pub open: bool,
    pub opened: f64,
    /// What is typed into its field.
    pub typed: String,
    /// The field takes the keyboard when the page opens.
    focus: bool,
    /// What the page says under its field, and how it is meant.
    pub said: Option<(String, Tone)>,
    /// The answer of the list that is waited for, and what was asked.
    waiting: Option<(Receiver<(Answer, String)>, Asked)>,
    /// The page where one joins the club, once the club has said where it is.
    pub join: String,
}

impl Default for Club {
    fn default() -> Self {
        Self {
            open: false,
            opened: 0.0,
            typed: String::new(),
            focus: false,
            said: None,
            waiting: None,
            join: String::new(),
        }
    }
}

impl Club {
    /// Whether the list is being asked just now.
    pub(crate) fn asking(&self) -> bool {
        self.waiting.is_some()
    }
}

/// What a pass that was kept is worth when the program starts: whether it opens what is
/// the club's, and whether the list is to be asked again. A pass that holds opens it, and
/// is looked at again after a month. One that is older than it holds for does not, but the
/// list is asked, and it is good again if the member is still on it. One that was written
/// by hand is nothing.
pub(crate) fn standing(pass: Option<&Pass>, now: u64) -> (bool, bool) {
    match pass {
        None => (false, false),
        Some(pass) if !pass.sealed() => (false, false),
        Some(pass) if pass.holds(now) => (true, pass.stale(now)),
        Some(_) => (false, true),
    }
}

/// What is said when the list has answered somebody who pressed "Sign in".
fn said_of(answer: &Answer) -> (String, Tone) {
    match answer {
        Answer::Member(called) => {
            let greeting = match called.first.as_deref().or_else(|| called.name.as_deref().and_then(|name| name.split_whitespace().next())) {
                Some(first) => format!("Welcome to the Arcade Club, {first}. Everything is open on this computer now."),
                None => "Welcome to the Arcade Club. Everything is open on this computer now.".to_owned(),
            };
            (greeting, Tone::Good)
        }
        Answer::Stranger => (
            "That is not on the club's list. Write it as you did when you registered. If you have only just joined, the list may not have you yet.".to_owned(),
            Tone::Wrong,
        ),
        Answer::Closed => ("The club has not opened its list to Kislap yet, so nobody can be looked up. Try again another day.".to_owned(), Tone::Wrong),
        Answer::Silent(why) => (why.clone(), Tone::Wrong),
    }
}

impl App {
    /// What is known of the club when the program starts: a run that is told it is a
    /// member's is one; a run with a person has the pass that was kept, if there is one;
    /// any other run is nobody's.
    pub(crate) fn club_begin(&mut self, told: bool, unattended: bool, ctx: &egui::Context) {
        if told {
            edition::set_member(true);
            return;
        }
        if unattended {
            // The tests of the program itself try everything there is: `edition.rs`.
            if !cfg!(test) {
                edition::set_member(false);
            }
            return;
        }
        let now = club::now();
        let (member, again) = standing(self.settings.club.as_ref(), now);
        edition::set_member(member);
        match self.settings.club.clone() {
            Some(pass) if again => {
                self.club.typed = pass.who.clone();
                self.club_ask(Asked::Again(pass), ctx);
            }
            // Not as Kislap wrote it: it is thrown away.
            Some(_) if !member => {
                self.settings.club = None;
                self.settings.save();
            }
            _ => {}
        }
    }

    /// Opens the page. `why` is said at its head when it opens because something that is
    /// the club's was pressed.
    pub(crate) fn open_club(&mut self, why: Option<String>) {
        if !self.club.open {
            self.club.opened = self.clock;
        }
        self.club.open = true;
        self.club.focus = !edition::club();
        if !self.club.asking() {
            self.club.said = why.map(|why| (why, Tone::Lead));
        }
        self.sound(Sound::Tick);
    }

    /// Something that is the club's was pressed by somebody who is not signed in: the
    /// page opens and says so.
    pub(crate) fn club_only(&mut self, what: &str) {
        self.open_club(Some(format!("{what} is for the members of the club.")));
    }

    fn club_ask(&mut self, asked: Asked, ctx: &egui::Context) {
        let who = match &asked {
            Asked::SignIn(who) => who.clone(),
            Asked::Again(pass) => pass.who.clone(),
        };
        let (sender, receiver) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(club::ask(&who));
            // The window is asleep while nothing moves: it is woken for the answer.
            ctx.request_repaint();
        });
        self.club.waiting = Some((receiver, asked));
    }

    /// "Sign in" was pressed: what is typed is made ready, and the list is asked.
    fn club_sign_in(&mut self, ctx: &egui::Context) {
        if self.club.asking() {
            return;
        }
        match club::tidy(&self.club.typed) {
            Ok(who) => {
                self.club.said = None;
                self.club_ask(Asked::SignIn(who), ctx);
            }
            Err(why) => {
                self.club.said = Some((why.to_owned(), Tone::Wrong));
                self.club.focus = true;
                self.sound(Sound::Error);
            }
        }
    }

    /// The pass is given back: what is the club's is closed on this computer again. The
    /// circuit that is open stays as it is.
    fn club_sign_out(&mut self) {
        self.settings.club = None;
        self.settings.save();
        edition::set_member(false);
        self.club.waiting = None;
        self.club.typed.clear();
        self.club.focus = true;
        self.club.said = Some(("Signed out. What is for members is closed on this computer again.".to_owned(), Tone::Lead));
        self.sound(Sound::Tick);
    }

    /// Takes the answer of the list, when it has come.
    pub(crate) fn club_tick(&mut self) {
        let Some((receiver, _)) = &self.club.waiting else {
            return;
        };
        let (answer, join) = match receiver.try_recv() {
            Ok(answered) => answered,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => (Answer::Silent("The club's list could not be asked.".to_owned()), String::new()),
        };
        let Some((_, asked)) = self.club.waiting.take() else {
            return;
        };
        if !join.is_empty() {
            self.club.join = join;
        }
        let now = club::now();
        match asked {
            Asked::SignIn(who) => {
                self.club.said = Some(said_of(&answer));
                if let Answer::Member(called) = &answer {
                    self.settings.club = Some(Pass::new(&who, now).called(called));
                    self.settings.save();
                    edition::set_member(true);
                    self.club.typed.clear();
                    self.sound(Sound::Solved);
                } else {
                    self.club.focus = true;
                    self.sound(Sound::Error);
                }
            }
            Asked::Again(pass) => match answer {
                Answer::Member(called) => {
                    let back = !edition::club();
                    self.settings.club = Some(pass.renewed(now).called(&called));
                    self.settings.save();
                    edition::set_member(true);
                    self.club.typed.clear();
                    if back {
                        self.toast("Signed in to the Arcade Club again.", theme::GREEN);
                    }
                }
                Answer::Stranger => {
                    self.settings.club = None;
                    self.settings.save();
                    edition::set_member(false);
                    self.toast(
                        &format!("{} is no longer on the list of the Arcade Club: this computer is signed out.", pass.shown()),
                        theme::ORANGE,
                    );
                }
                // The list could not be reached, or is not open: the pass holds as long as
                // it does, and the list is asked again the next time.
                Answer::Closed | Answer::Silent(_) => {}
            },
        }
    }

    /// Who is signed in, for a line of a page: the name the list has for them, or, where
    /// it gave none, the address or the number with most of it left out.
    pub(crate) fn club_member(&self) -> Option<String> {
        if !edition::club() {
            return None;
        }
        Some(match &self.settings.club {
            Some(pass) => pass.shown(),
            None => "a test".to_owned(),
        })
    }

    /// What to greet whoever is signed in by: their given names, when the list told them.
    pub(crate) fn club_greeted(&self) -> Option<String> {
        if !edition::club() {
            return None;
        }
        self.settings.club.as_ref().and_then(Pass::greeted)
    }

    /// The page. It closes on its button, on Escape and on a click outside it.
    pub(crate) fn club_ui(&mut self, ctx: &egui::Context) {
        if !self.club.open {
            return;
        }
        let age = self.clock - self.club.opened;
        let shown = theme::ease_out((age / 0.16) as f32);
        let frame = Frame::new()
            .fill(theme::with_alpha(theme::PANEL, shown))
            .corner_radius(16.0)
            .inner_margin(Margin::symmetric(30, 26));
        let modal = egui::Modal::new(egui::Id::new("club"))
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha((150.0 * shown) as u8));
        let member = edition::club();
        let asking = self.club.asking();
        let said = self.club.said.clone();
        let join = self.club.join.clone();
        let pass = self.settings.club.clone();
        let mut typed = std::mem::take(&mut self.club.typed);
        let mut focus = self.club.focus;
        let (mut close, mut sign_in, mut sign_out) = (false, false, false);
        let mut spots: Vec<(&'static str, Rect)> = Vec::new();
        let response = modal.show(ctx, |ui| {
            if shown < 1.0 {
                ui.set_opacity(shown);
            }
            ui.set_width(452.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                let (tile, _) = ui.allocate_exact_size(egui::vec2(46.0, 46.0), Sense::hover());
                ui.painter().rect_filled(tile, 12.0, theme::PANEL_RAISED);
                icons::paint(ui.painter(), tile.shrink(12.0), if member { Icon::People } else { Icon::Lock }, if member { theme::GOLD } else { theme::TEXT });
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(RichText::new("The Arcade Club").font(theme::heading_bold(25.0)).color(Color32::WHITE));
                    ui.label(RichText::new(format!("of {}", crate::about::CHAPTER)).font(theme::body(12.5)).color(theme::TEXT_DIM));
                });
            });
            ui.add_space(16.0);
            if member {
                let who = match &pass {
                    Some(pass) => format!("Signed in as {} since {}.", pass.shown(), club::day_of(pass.since)),
                    None => "Signed in for a test: no list was asked.".to_owned(),
                };
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (mark, _) = ui.allocate_exact_size(egui::vec2(16.0, 18.0), Sense::hover());
                    icons::paint(ui.painter(), mark.shrink2(egui::vec2(1.0, 2.0)), Icon::Check, theme::GREEN);
                    // Told to wrap: a label in a row is one line however long, and a long
                    // name would run out of the page.
                    ui.add(egui::Label::new(RichText::new(who).font(theme::medium(13.0)).color(Color32::WHITE)).wrap());
                });
                ui.add_space(8.0);
                words(ui, "Everything in Kislap is open on this computer.", 12.5, theme::TEXT);
                ui.add_space(6.0);
                words(
                    ui,
                    "The club's list is asked again once a month, to see that you are still on it. Away from the internet your pass holds for ninety days.",
                    12.0,
                    theme::TEXT_DIM,
                );
            } else {
                words(
                    ui,
                    &format!("What was made after the first Kislap is for the members of the club. {}", edition::FOR_MEMBERS),
                    12.5,
                    theme::TEXT,
                );
                ui.add_space(6.0);
                words(ui, "Everything else is open to everybody, and stays so.", 12.5, theme::TEXT_DIM);
                ui.add_space(16.0);
                words(ui, "A member signs in once on this computer, with the e-mail address or the ID number that is on the club's list.", 12.5, theme::TEXT);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let field = ui.add_enabled(
                        !asking,
                        egui::TextEdit::singleline(&mut typed)
                            .hint_text("e-mail address or ID number")
                            .font(theme::body(13.0))
                            .desired_width(328.0)
                            .margin(Margin {
                                left: 10,
                                right: 10,
                                top: 7,
                                bottom: 7,
                            }),
                    );
                    spots.push(("club-field", field.rect));
                    if focus && !asking {
                        field.request_focus();
                        focus = false;
                    }
                    if field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                        sign_in = true;
                    }
                    let button = solid(ui, "Sign in", true, !asking, 96.0);
                    spots.push(("club-sign-in", button.rect));
                    if button.clicked() {
                        sign_in = true;
                    }
                });
            }
            // What the list answered, or that it is being asked.
            if asking && !member {
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.add(egui::Spinner::new().size(14.0).color(theme::GOLD));
                    ui.label(RichText::new("Asking the club's list. This takes a few seconds.").font(theme::body(12.5)).color(theme::TEXT_DIM));
                });
            } else if let Some((line, tone)) = &said {
                ui.add_space(10.0);
                words(ui, line, 12.5, tone.colour());
            }
            ui.add_space(14.0);
            if !member {
                words(
                    ui,
                    "What you type is sent to the club's list to be looked up, and nothing else is. It is kept on this computer, so that you sign in only once. To join the club, ask one of its officers.",
                    11.5,
                    theme::TEXT_FAINT,
                );
                ui.add_space(14.0);
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if member && pass.is_some() {
                    let button = solid(ui, "Sign out", false, true, 96.0);
                    spots.push(("club-sign-out", button.rect));
                    if button.clicked() {
                        sign_out = true;
                    }
                }
                if !member && !join.is_empty() {
                    let button = solid(ui, "How to join", false, true, 112.0);
                    if button.on_hover_text(&join).clicked() {
                        ctx.open_url(egui::OpenUrl::new_tab(&join));
                    }
                }
                crate::about::link(ui, "Your privacy", crate::about::PRIVACY);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let button = solid(ui, "Close", false, true, 96.0);
                    spots.push(("club-close", button.rect));
                    if button.clicked() {
                        close = true;
                    }
                    ui.add_space(6.0);
                    icons::keycap(ui, "Esc");
                });
            });
        });
        self.club.typed = typed;
        self.club.focus = focus;
        for (name, rect) in spots {
            self.spot(name, rect);
        }
        self.spot("club", response.response.rect);
        if sign_in {
            self.club_sign_in(ctx);
        }
        if sign_out {
            self.club_sign_out();
        }
        if close || response.should_close() {
            self.club.open = false;
        }
    }
}

/// A paragraph of the page.
fn words(ui: &mut Ui, text: &str, size: f32, colour: Color32) {
    ui.label(RichText::new(text).font(theme::body(size)).line_height(Some((size * 1.42).round())).color(colour));
}

/// A button with a word on it: the one that is the thing to do is white, the others are
/// of the panel. One that cannot be pressed just now is faint.
pub(crate) fn solid(ui: &mut Ui, label: &str, chief: bool, enabled: bool, least: f32) -> egui::Response {
    let ink = if chief { theme::CANVAS } else { theme::TEXT };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), theme::medium(12.5), ink);
    let size = egui::vec2((galley.size().x + 28.0).max(least), 32.0);
    let (rect, response) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    if ui.is_rect_visible(rect) {
        let hover = if enabled { ui.ctx().animate_bool(response.id, response.hovered()) } else { 0.0 };
        let press = ui.ctx().animate_bool_with_time(response.id.with("press"), response.is_pointer_button_down_on(), 0.08);
        let rect = rect.shrink(press);
        let fill = if chief {
            theme::mix(theme::TEXT, Color32::WHITE, hover)
        } else {
            theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover)
        };
        let dim = if enabled { 1.0 } else { 0.45 };
        ui.painter().rect_filled(rect, 8.0, theme::with_alpha(fill, dim));
        ui.painter().galley(
            Pos2::new((rect.center().x - 0.5 * galley.size().x).round(), (rect.center().y - 0.5 * galley.size().y).round()),
            galley,
            theme::with_alpha(ink, dim),
        );
    }
    response
}

/// What a run says of the club when it is asked what it shows.
pub(crate) fn told(app: &App) -> serde_json::Value {
    serde_json::json!({
        "open": app.club.open,
        "asking": app.club.asking(),
        "says": app.club.said.as_ref().map(|(line, _)| line.clone()),
        "tone": app.club.said.as_ref().map(|(_, tone)| tone.name()),
        "member": app.club_member(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pass_that_was_kept_is_worth_what_its_age_says() {
        let day = 86_400;
        let now = 1_800_000_000;
        // Nobody signed in here.
        assert_eq!(standing(None, now), (false, false));
        // Signed in last week: open, and the list is left alone.
        let fresh = Pass::new("someone@example.com", now - 7 * day);
        assert_eq!(standing(Some(&fresh), now), (true, false));
        // Five weeks ago: open, and the list is asked again.
        let month_old = Pass::new("someone@example.com", now - 35 * day);
        assert_eq!(standing(Some(&month_old), now), (true, true));
        // Four months without the list: closed until the list says yes again.
        let old = Pass::new("someone@example.com", now - 120 * day);
        assert_eq!(standing(Some(&old), now), (false, true));
        // Written into the settings by hand: nothing, and nothing is asked.
        let mut forged = fresh.clone();
        forged.who = "another@example.com".to_owned();
        assert_eq!(standing(Some(&forged), now), (false, false));
    }

    #[test]
    fn every_answer_of_the_list_is_said_in_words() {
        let called = club::Called {
            name: Some("Maria Clara Santos".to_owned()),
            first: None,
        };
        for answer in [
            Answer::Member(club::Called::default()),
            Answer::Member(called.clone()),
            Answer::Stranger,
            Answer::Closed,
            Answer::Silent("The club's list did not answer.".to_owned()),
        ] {
            let (line, tone) = said_of(&answer);
            assert!(line.ends_with('.') && line.len() > 20, "{line}");
            assert_eq!(tone == Tone::Good, matches!(answer, Answer::Member(_)));
        }
        // A member the list has a name for is welcomed by it; one without is welcomed all the same.
        assert!(said_of(&Answer::Member(called)).0.starts_with("Welcome to the Arcade Club, Maria."));
        assert!(said_of(&Answer::Member(club::Called::default())).0.starts_with("Welcome to the Arcade Club. "));
    }
}
