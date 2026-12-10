//! The frame around the work: the File menu, saving and opening, what happens to unsaved
//! changes, and the window's own buttons.
//!
//! The application fills the screen, so it has no title bar from the operating system. It
//! brings its own way out: a button to leave, one to step down into a window, one to put it
//! away. Nothing that replaces or closes a circuit throws unsaved work away without asking.

use crate::app::App;
use crate::doc::Doc;
use crate::icons::{self, Icon};
use crate::sound::Sound;
use crate::theme;
use egui::{Color32, Frame, Margin, RichText, Sense, Ui, ViewportCommand};
use std::path::{Path, PathBuf};

/// Something that replaces the circuit on the canvas or closes the application, and so has
/// to wait while unsaved changes are dealt with.
#[derive(Clone, Debug, PartialEq)]
pub enum Leaving {
    New,
    /// Open a file the user picks.
    Open,
    /// Open this file.
    File(PathBuf),
    Example(usize),
    Practice(usize),
    /// Watch this lesson.
    Tour(usize),
    Exit,
}

impl App {
    pub(crate) fn sound(&self, sound: Sound) {
        self.audio.play(sound);
        // Kisla hears it too: most of what happens in the application makes a sound.
        self.lab.heard.borrow_mut().push(sound);
    }

    /// Does `action`, after asking about unsaved changes if there are any.
    pub(crate) fn request(&mut self, action: Leaving) {
        // A lesson of the Arcade Club, and nobody is signed in: nothing is asked about what
        // is unsaved, for nothing is going to be replaced. The page where a member signs in
        // opens, and says why.
        if let Leaving::Tour(index) = action {
            if let Some(tour) = crate::tour::TOURS.get(index).filter(|tour| !crate::edition::has_lesson(tour)) {
                self.club_only(&format!("The lesson \"{}\"", tour.title));
                return;
            }
        }
        if self.dirty && self.asks {
            self.pending = Some(action);
            self.pending_since = self.clock;
        } else {
            self.perform(action);
        }
    }

    fn perform(&mut self, action: Leaving) {
        match action {
            Leaving::New => {
                self.path = None;
                self.practice = None;
                self.load_doc(Doc::default());
            }
            Leaving::Open => self.open_dialog(),
            Leaving::File(path) => self.open_path(path),
            Leaving::Example(index) => self.load_example(index),
            Leaving::Practice(index) => self.load_practice(index),
            Leaving::Tour(index) => self.start_tour(index),
            Leaving::Exit => {
                self.keep_bench();
                self.dirty = false;
                self.leave();
            }
        }
    }

    /// The name of the circuit as the user knows it: its file, or its title.
    pub(crate) fn circuit_name(&self) -> String {
        self.path
            .as_deref()
            .and_then(Path::file_stem)
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.doc.title.clone())
    }

    fn open_dialog(&mut self) {
        let folder = self.settings.folder();
        let mut dialog = rfd::FileDialog::new().add_filter("Kislap circuit", &["kislap"]);
        if folder.is_dir() {
            dialog = dialog.set_directory(&folder);
        }
        if let Some(path) = crate::outside::pick_file(dialog) {
            self.open_path(path);
        }
    }

    pub(crate) fn open_path(&mut self, path: PathBuf) {
        match std::fs::read_to_string(&path)
            .map_err(|error| error.to_string())
            .and_then(|text| Doc::from_json(&text))
        {
            // A circuit with parts of the Arcade Club, and nobody is signed in: it is not
            // opened, and the page where a member signs in says why.
            Ok(doc) if crate::edition::refuses(&doc).is_some() => {
                self.sound(Sound::Error);
                self.open_club(crate::edition::refuses(&doc));
            }
            Ok(doc) => {
                self.settings.remember(&path);
                self.path = Some(path);
                self.practice = None;
                self.load_doc(doc);
            }
            Err(error) => {
                self.settings.forget(&path);
                self.sound(Sound::Error);
                self.toast(
                    &format!("Could not open {}: {error}", path.display()),
                    theme::RED,
                );
            }
        }
    }

    /// Saves the circuit: to its own file, or, with `ask` or when it has none yet, to a file
    /// the user picks, starting in the folder where circuits are kept. Returns whether it
    /// was saved.
    pub(crate) fn save(&mut self, ask: bool) -> bool {
        let path = match (&self.path, ask) {
            (Some(path), false) => Some(path.clone()),
            _ => {
                let folder = self.settings.folder();
                // The folder is made when the user first saves, not before.
                let _ = std::fs::create_dir_all(&folder);
                let mut dialog = rfd::FileDialog::new()
                    .add_filter("Kislap circuit", &["kislap"])
                    .set_file_name(format!("{}.kislap", self.circuit_name()));
                if folder.is_dir() {
                    dialog = dialog.set_directory(&folder);
                }
                crate::outside::save_file(dialog)
            }
        };
        let Some(path) = path else {
            return false;
        };
        self.save_to(path)
    }

    pub(crate) fn save_to(&mut self, path: PathBuf) -> bool {
        match std::fs::write(&path, self.doc.to_json()) {
            Ok(()) => {
                self.toast(&format!("Saved to {}", path.display()), theme::GREEN);
                self.sound(Sound::Saved);
                self.settings.remember(&path);
                self.path = Some(path);
                self.dirty = false;
                true
            }
            Err(error) => {
                self.sound(Sound::Error);
                self.toast(&format!("Could not save: {error}"), theme::RED);
                false
            }
        }
    }

    /// Lets the user choose the folder that Save and Open start in.
    fn choose_folder(&mut self) {
        let current = self.settings.folder();
        let mut dialog = rfd::FileDialog::new().set_title("Where do you keep your circuits?");
        if current.is_dir() {
            dialog = dialog.set_directory(&current);
        }
        if let Some(folder) = crate::outside::pick_folder(dialog) {
            self.toast(
                &format!("Your circuits are now kept in {}", folder.display()),
                theme::GREEN,
            );
            self.settings.folder = Some(folder);
            self.settings.save();
        }
    }

    /// The File menu.
    pub(crate) fn file_menu(&mut self, ui: &mut Ui) {
        let response = ui
            .menu_button(RichText::new("File").font(theme::medium(12.5)), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                // With files opened lately it is taller than a small screen: it scrolls
                // then, as the menu of examples does.
                let tall = (ui.ctx().screen_rect().height() - 104.0).clamp(220.0, 900.0);
                ui.set_max_height(tall);
                crate::scroll::plain_bar(ui);
                ui.set_width(306.0);
                let out = egui::ScrollArea::vertical().max_height(tall).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.set_min_width(292.0);
                    // What is open, and whether it is safe.
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.label(
                                RichText::new(self.circuit_name())
                                    .font(theme::medium(13.0))
                                    .color(Color32::WHITE),
                            );
                            let state = match (&self.path, self.dirty) {
                                (_, true) => ("Has changes that are not saved", theme::ORANGE),
                                (Some(_), false) => ("Saved", theme::GREEN),
                                (None, false) => ("Not saved to a file yet", theme::TEXT_DIM),
                            };
                            ui.label(RichText::new(state.0).font(theme::body(11.5)).color(state.1));
                        });
                    });
                    ui.add_space(6.0);

                    if icons::menu_row(ui, Icon::New, "New circuit", "Ctrl+N") {
                        ui.close_menu();
                        self.request(Leaving::New);
                    }
                    if icons::menu_row(ui, Icon::Open, "Open...", "Ctrl+O") {
                        ui.close_menu();
                        self.request(Leaving::Open);
                    }
                    if icons::menu_row(ui, Icon::Save, "Save", "Ctrl+S") {
                        ui.close_menu();
                        self.save(false);
                    }
                    if icons::menu_row(ui, Icon::Save, "Save as...", "Ctrl+Shift+S") {
                        ui.close_menu();
                        self.save(true);
                    }

                    let recent: Vec<PathBuf> = self.settings.recent.iter().take(5).cloned().collect();
                    if !recent.is_empty() {
                        menu_heading(ui, "Opened lately");
                        for path in recent {
                            let name = path
                                .file_stem()
                                .map(|stem| stem.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            if icons::menu_row(ui, Icon::Clock, &name, "") {
                                ui.close_menu();
                                self.request(Leaving::File(path));
                            }
                        }
                    }

                    menu_heading(ui, "Where your circuits are kept");
                    let folder = self.settings.folder();
                    ui.horizontal(|ui| {
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(shorten(&folder.display().to_string(), 44))
                                .font(theme::mono(10.5))
                                .color(theme::TEXT_DIM),
                        )
                        .on_hover_text(folder.display().to_string());
                    });
                    if icons::menu_row(ui, Icon::Folder, "Choose another folder...", "") {
                        ui.close_menu();
                        self.choose_folder();
                    }

                    menu_heading(ui, "Choices");
                    let mut sound = self.settings.sound;
                    if icons::menu_toggle(ui, "Sound and voice", &mut sound) {
                        self.settings.sound = sound;
                        self.audio.set_on(sound);
                        self.settings.save();
                        self.sound(Sound::Connect);
                    }
                    if self.settings.sound {
                        let (said, whole) = plays_through(self.audio.device().as_deref());
                        ui.horizontal(|ui| {
                            ui.add_space(34.0);
                            ui.label(RichText::new(said).font(theme::body(11.0)).color(theme::TEXT_FAINT)).on_hover_text(whole);
                        });
                        if icons::menu_row(ui, Icon::Speaker, "Play a sound, to try it", "") {
                            self.sound(Sound::Solved);
                        }
                    }
                    if icons::menu_toggle(ui, "The opening and the closing", &mut self.settings.opening) {
                        self.settings.save();
                    }
                    if icons::menu_toggle(ui, "Start filling the screen", &mut self.settings.full_screen) {
                        self.settings.save();
                    }
                    // Only where Kislap has set the card aside itself, after a start with
                    // it that died: the way back to it.
                    if self.card_aside && icons::menu_row(ui, Icon::Chip, "Try the graphics card again", "") {
                        ui.close_menu();
                        self.try_card_again();
                    }

                    // The Arcade Club: the page where a member signs in, or signs out.
                    let (sign, club) = match self.club_member() {
                        Some(_) => (Icon::People, "Arcade Club: signed in"),
                        None => (Icon::Lock, "Arcade Club: sign in..."),
                    };
                    ui.add_space(4.0);
                    if icons::menu_row(ui, sign, club, "") {
                        ui.close_menu();
                        self.open_club(None);
                    }

                    // Kislap asks the network for one thing only, the club's list when a member
                    // signs in (`club.rs`). Whether there is a newer Kislap is looked up where
                    // it is given out, in the browser.
                    menu_heading(ui, &format!("This is version {}", crate::edition::version()));
                    if icons::menu_row(ui, Icon::Link, "Look for a newer version", "") {
                        ui.close_menu();
                        ui.ctx().open_url(egui::OpenUrl::new_tab(format!(
                            "https://{}/?have={}#download",
                            crate::about::SITE,
                            crate::edition::version()
                        )));
                    }

                    ui.add_space(4.0);
                    if icons::menu_row(ui, Icon::Exit, "Leave Kislap", "Alt+F4") {
                        ui.close_menu();
                        self.request(Leaving::Exit);
                    }
                    ui.add_space(2.0);
                });
                crate::scroll::more(ui, &out, theme::PANEL_RAISED, self.clock);
            })
            .response;
        self.spot("file", response.rect);
        response.on_hover_text("New, open, save, and where your circuits are kept");
        if self.dirty {
            ui.label(
                RichText::new("not saved")
                    .font(theme::body(11.5))
                    .color(theme::TEXT_FAINT),
            )
            .on_hover_text("This circuit has changes that are not saved yet. Ctrl+S saves them.");
        }
    }

    /// Sound on or off, and the buttons a title bar would have: put away, window or whole
    /// screen, leave. Laid out from the right.
    pub(crate) fn window_buttons(&mut self, ui: &mut Ui) {
        let full = ui
            .ctx()
            .input(|input| input.viewport().fullscreen.unwrap_or(false));
        ui.spacing_mut().item_spacing.x = 2.0;
        if full {
            if window_button(ui, Icon::Close, "Leave Kislap (Alt+F4)", true).clicked() {
                self.request(Leaving::Exit);
            }
            if window_button(ui, Icon::Windowed, "Step down into a window (F11)", false).clicked() {
                ui.ctx().send_viewport_cmd(ViewportCommand::Fullscreen(false));
            }
            if window_button(ui, Icon::Minimise, "Put Kislap away for a moment", false).clicked() {
                ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
            }
        } else if window_button(ui, Icon::FullScreen, "Fill the whole screen (F11)", false).clicked() {
            ui.ctx().send_viewport_cmd(ViewportCommand::Fullscreen(true));
        }
        ui.add_space(4.0);
        let (icon, tip) = if self.settings.sound {
            // Where it plays: sound that goes to headphones nobody is wearing is not heard.
            let through = match self.audio.device() {
                Some(device) => format!("Sound and voice are on, and play through:\n{device}\n\nClick to switch them off"),
                None => "Sound is on, but Windows has nothing to play it through right now".to_owned(),
            };
            (Icon::Speaker, through)
        } else {
            (Icon::SpeakerOff, "Sound and voice are off. Click to switch them on".to_owned())
        };
        if icons::button(ui, icon, &tip, false).clicked() {
            self.settings.sound = !self.settings.sound;
            self.audio.set_on(self.settings.sound);
            self.settings.save();
            self.sound(Sound::Connect);
        }
    }

    /// Asks what to do with unsaved changes before something replaces them.
    pub(crate) fn pending_ui(&mut self, ctx: &egui::Context) {
        let Some(action) = self.pending.clone() else {
            return;
        };
        let shown = theme::ease_out(((self.clock - self.pending_since) / 0.16) as f32);
        let frame = Frame::new()
            .fill(theme::with_alpha(theme::PANEL, shown))
            .corner_radius(14.0)
            .inner_margin(Margin::symmetric(26, 22));
        let modal = egui::Modal::new(egui::Id::new("unsaved"))
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha((150.0 * shown) as u8));
        let mut choice = None;
        let response = modal.show(ctx, |ui| {
            ui.set_width(388.0);
            if shown < 1.0 {
                ui.set_opacity(shown);
            }
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                let (rect, _) = ui.allocate_exact_size(egui::vec2(36.0, 36.0), Sense::hover());
                ui.painter().rect_filled(rect, 10.0, theme::PANEL_RAISED);
                icons::paint(ui.painter(), rect.shrink(9.0), Icon::Save, theme::TEXT);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.label(
                        RichText::new("Keep your changes?")
                            .font(theme::heading(19.0))
                            .color(Color32::WHITE),
                    );
                    let what = match action {
                        Leaving::Exit => "leave",
                        _ => "open something else",
                    };
                    ui.label(
                        RichText::new(format!(
                            "\"{}\" has changes that are not saved. If you {what} without \
                             saving, they are gone.",
                            self.circuit_name()
                        ))
                        .font(theme::body(12.5))
                        .line_height(Some(18.0))
                        .color(theme::TEXT_DIM),
                    );
                });
            });
            ui.add_space(16.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                // The safe answer is the one that stands out.
                let save = egui::Button::new(
                    RichText::new("Save")
                        .font(theme::medium(12.5))
                        .color(theme::CANVAS),
                )
                .fill(theme::TEXT)
                .min_size(egui::vec2(92.0, 30.0));
                if ui.add(save).clicked() {
                    choice = Some(Some(true));
                }
                let discard = egui::Button::new(RichText::new("Don't save").font(theme::medium(12.5)))
                    .min_size(egui::vec2(104.0, 30.0));
                if ui.add(discard).clicked() {
                    choice = Some(Some(false));
                }
                let cancel = egui::Button::new(RichText::new("Cancel").font(theme::medium(12.5)))
                    .fill(Color32::TRANSPARENT)
                    .min_size(egui::vec2(80.0, 30.0));
                if ui.add(cancel).clicked() {
                    choice = Some(None);
                }
            });
        });
        if response.should_close() {
            choice = Some(None);
        }
        match choice {
            // Cancel: stay where we are.
            Some(None) => self.pending = None,
            Some(Some(true)) => {
                // If saving did not happen, the question stands.
                if self.save(false) {
                    self.pending = None;
                    self.perform(action);
                }
            }
            Some(Some(false)) => {
                self.pending = None;
                self.dirty = false;
                self.perform(action);
            }
            None => {}
        }
    }

    /// Keys that belong to the frame, and a close asked for from outside (Alt+F4, the
    /// taskbar): with unsaved changes it becomes a question first.
    pub(crate) fn frame_events(&mut self, ctx: &egui::Context) {
        if ctx.input(|input| input.key_pressed(egui::Key::F11)) {
            let full = ctx.input(|input| input.viewport().fullscreen.unwrap_or(false));
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(!full));
        }
        if ctx.input(|input| input.viewport().close_requested()) && !self.quit_requested {
            // Not at once: unsaved changes are asked about first, and then there is the
            // closing. Asked a second time, while the closing plays, it is at once.
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if self.dirty && self.asks {
                if self.pending.is_none() {
                    self.pending = Some(Leaving::Exit);
                    self.pending_since = self.clock;
                }
            } else {
                self.request(Leaving::Exit);
            }
        }
    }
}

fn menu_heading(ui: &mut Ui, text: &str) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label(
            RichText::new(text)
                .font(theme::body(11.5))
                .color(theme::TEXT_FAINT),
        );
    });
    ui.add_space(2.0);
}

/// How many letters of the name of what the sound plays through fit in the menu.
const DEVICE_FITS: usize = 38;

/// What the File menu says the sound plays through, in the room it has, and the whole of
/// it for whoever points at the line. The name of a device keeps its beginning, which
/// says what it is ("Headphones (", "Speakers ("): cut as a path is, by its front, a
/// computer without speakers read "plays through ...ng: Windows has no speakers to give".
fn plays_through(device: Option<&str>) -> (String, String) {
    match device {
        Some(name) => {
            let count = name.chars().count();
            let fits = if count <= DEVICE_FITS {
                name.to_owned()
            } else {
                let head: String = name.chars().take(DEVICE_FITS - 3).collect();
                format!("{}...", head.trim_end())
            };
            (format!("plays through {fits}"), name.to_owned())
        }
        None => (
            "plays through nothing: Windows has no speakers".to_owned(),
            "Windows has no speakers to give to Kislap: none is plugged in, or sound is switched off there.".to_owned(),
        ),
    }
}

/// A path cut down to `limit` characters, keeping its end, which says the most.
fn shorten(text: &str, limit: usize) -> String {
    let count = text.chars().count();
    if count <= limit {
        return text.to_owned();
    }
    let tail: String = text.chars().skip(count - (limit - 3)).collect();
    format!("...{tail}")
}

/// One of the window's own buttons. The one that leaves turns red under the pointer, as
/// users of Windows expect.
fn window_button(ui: &mut Ui, icon: Icon, tip: &str, leaves: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(34.0, 28.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let fill = if leaves {
            theme::with_alpha(Color32::from_rgb(220, 38, 38), hover)
        } else {
            theme::with_alpha(theme::PANEL_RAISED, hover)
        };
        ui.painter().rect_filled(rect, 7.0, fill);
        icons::paint(
            ui.painter(),
            egui::Rect::from_center_size(rect.center(), egui::vec2(12.0, 12.0)),
            icon,
            theme::mix(theme::TEXT_DIM, Color32::WHITE, hover),
        );
    }
    response.on_hover_text(tip)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_path_keeps_its_end() {
        assert_eq!(shorten("C:/a/b", 20), "C:/a/b");
        let short = shorten("C:/Users/Someone/Documents/Kislap/circuits", 20);
        assert_eq!(short.chars().count(), 20);
        assert!(short.starts_with("...") && short.ends_with("Kislap/circuits"));
    }

    #[test]
    fn what_the_sound_plays_through_keeps_its_beginning_and_fits_its_line() {
        let room = "plays through ".chars().count() + DEVICE_FITS;
        let (said, whole) = plays_through(Some("Speakers (Realtek Audio)"));
        assert_eq!(said, "plays through Speakers (Realtek Audio)");
        assert_eq!(whole, "Speakers (Realtek Audio)");
        // A long name is cut at its end: what it is stands at its beginning.
        let long = "Headphones (WH-1000XM4 Hands-Free AG Audio)";
        let (said, whole) = plays_through(Some(long));
        assert!(said.starts_with("plays through Headphones (WH-1000XM4") && said.ends_with("..."), "{said}");
        assert!(said.chars().count() <= room, "{said}");
        assert_eq!(whole, long);
        // Without speakers the sentence is whole, and in the same room.
        let (said, whole) = plays_through(None);
        assert_eq!(said, "plays through nothing: Windows has no speakers");
        assert!(said.chars().count() <= room && !said.contains("..."), "{said}");
        assert!(whole.starts_with("Windows has no speakers"));
    }
}
