//! The application: its state, the link to the simulation thread and the window layout.

use crate::doc::{
    Doc, LedColor, OpAmpType, PartId, PartKind, WaveShape, AMBIENT_C,
};
use crate::editor::Editor;
use crate::examples;
use crate::icons::{self, Icon};
use crate::live::{Command, LiveSim, Snapshot, BINS_PER_DIV};
use crate::netlist::Netlist;
use crate::outro::Outro;
use crate::radio::{Bench, Workspace, LESSONS};
use crate::scope::ScopeUi;
use crate::scroll;
use crate::intro::Intro;
use crate::script::{self, Action, Place, Script};
use crate::settings::Settings;
use crate::shell::Leaving;
use crate::sound::{Audio, Sound};
use crate::symbols::{self, PartLive, PartStyle};
use crate::theme;
use crate::view3d::View3d;
use egui::{Align, Color32, Frame, Key, Layout, Margin, Pos2, RichText, Sense, Stroke};
use kislap_sim::{format_si, parse_si};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;

/// Command-line options. They exist so that the application can be driven without a person:
/// to check a change, or to take the pictures of a manual.
#[derive(Clone, Debug, Default)]
pub struct Args {
    pub example: Option<String>,
    pub file: Option<PathBuf>,
    /// `schematic`, `3d` or `thermal`.
    pub view: Option<String>,
    /// Save a picture of the window to this file, then close.
    pub screenshot: Option<PathBuf>,
    /// Seconds to run before the picture is taken.
    pub after: f32,
    /// Name of a part to select.
    pub select: Option<String>,
    /// `NAME=VALUE` changes applied after loading, such as `R1=47` or `SW2=on`.
    pub sets: Vec<(String, String)>,
    /// A file of commands that operate the application as a user would. See `script.rs`.
    pub script: Option<PathBuf>,
    pub windowed: bool,
    /// Make the window off the edge of the screen, and not the one in front: for a run
    /// nobody watches, while somebody works at the computer.
    pub aside: bool,
    /// Play the opening even in a run that is driven by a script.
    pub intro: bool,
    /// Fill the screen even in such a run.
    pub full_screen: bool,
    /// Ask about unsaved changes even in such a run, as a person would be asked.
    pub ask: bool,
    /// Open this practice problem, by its name.
    pub practice: Option<String>,
    /// Open the radio bench with this lesson, by its name; with the first if it has none.
    pub radio: Option<String>,
    /// Play this lesson to watch, by its name.
    pub tour: Option<String>,
    /// Open the radio bench showing everything it has.
    pub detail: bool,
    /// Write what the lessons say to this file, and do nothing else.
    pub tour_texts: Option<PathBuf>,
    /// Make a film of the lesson named by `tour` into this folder, with this ffmpeg, and
    /// with the plain recordings of the voice from this folder if it is given.
    pub film: Option<PathBuf>,
    pub ffmpeg: Option<PathBuf>,
    pub film_voice: Option<PathBuf>,
    /// How many dots of the film each point of the window is drawn with: 2 makes a film
    /// that stays sharp where its camera goes near. 0 and 1 are the plain film.
    pub film_scale: f32,
    /// Play every lesson, or the one named by `tour`, and keep a picture and a line of
    /// every step in this folder. See `audit.rs`.
    pub audit: Option<PathBuf>,
    /// Show the lesson `showcase` as the presentation it is when it is filmed: with Kisla
    /// in front of the work and the camera moving. A film of that lesson does so by itself.
    pub showcase: bool,
    /// Let a scripted run make its sounds.
    pub sound: bool,
    /// Let a scripted run play its lessons at the pace a person watches them at.
    pub slow: bool,
    /// Nobody is there and neither is a window: a test draws the frames itself and reads
    /// what is on them. See `looks.rs`.
    pub unattended: bool,
    /// The run is signed in to the Arcade Club without the list being asked: for the tests
    /// that work the application from outside. What is handed out does not take it.
    pub member: bool,
    /// Open on the home page, as a run with a person does, in a run without one.
    pub home: bool,
    /// Draw without the graphics card: for a computer whose card will not start.
    pub safe_graphics: bool,
    /// Keep the mark of the start and the copy of an unsaved circuit in this folder, in
    /// a run without a person too, which otherwise leaves nothing behind: for the tests
    /// of `kept.rs` (`--keep-in FOLDER`).
    pub keep_in: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Schematic,
    Bench,
    Thermal,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Tool {
    Select,
    Wire,
    Probe,
    Place(PartKind),
}

pub struct Toast {
    pub text: String,
    pub color: Color32,
    pub born: f64,
    /// It is about the circuit that is open: it goes when another circuit is opened.
    pub of_circuit: bool,
}

pub struct Smoke {
    /// Grid position it rises from.
    pub at: (f32, f32),
    pub born: f64,
    pub seed: f32,
}

/// What the application remembers about a part between frames.
#[derive(Clone, Copy, Debug)]
pub struct PartState {
    pub live: PartLive,
    /// Seconds spent beyond what the part survives.
    pub overheat: f32,
    /// Seconds it has stood at its supply what it does not survive: the wrong way round,
    /// or more volts than it is made for. Counted apart from the seconds it has been too
    /// hot (`overheat`), which come and go with its heat.
    pub wrong_way: f32,
    /// For a regulator: it has shut itself down because it is too hot, and waits to cool.
    pub shut: bool,
    /// The circuit (by its number) that has been told so.
    pub shut_told: u64,
    /// The warmest it has been in the last few seconds, °C, and when it was last that
    /// warm: what the overview of the circuit goes by. See [`PartState::follow_warmth`].
    pub warmest: f32,
    pub warmest_at: f64,
    /// How warm the solver was last told it is, °C, where parts drift as they warm. It is
    /// told again when the part has warmed or cooled by half a kelvin from this.
    pub told_at: f32,
}

impl Default for PartState {
    fn default() -> Self {
        Self::at(AMBIENT_C as f32)
    }
}

impl PartState {
    /// A part that has stood in a room this warm, °C.
    pub fn at(room: f32) -> Self {
        Self {
            live: PartLive {
                temp: room,
                ..PartLive::default()
            },
            overheat: 0.0,
            wrong_way: 0.0,
            shut: false,
            shut_told: 0,
            warmest: room,
            warmest_at: 0.0,
            told_at: room,
        }
    }
}

/// For how long the warmest a part has been is kept, in seconds, and how near to it the
/// part has to come again, in kelvins, for it to be kept longer.
const WARMEST_KEPT: f64 = 4.0;
const NEAR_WARMEST: f32 = 0.3;

/// A part that goes on and off within this, as whoever watches counts the time, cannot be
/// followed: s. What is said and shown of it is then how it divides its time, which stays
/// as it is, and not what it happens to be in each look.
const TOO_QUICK: f64 = 0.25;

impl PartState {
    /// Follows the temperature of the part for [`PartState::warmest`]. A part that is
    /// switched on and off warms and cools by turns: an LED that blinks goes up and down
    /// by a few kelvins every second. Whatever speaks of the circuit as a whole would
    /// change its mind as often if it went by the temperature of the moment, so it goes
    /// by this: the peak, kept while the part comes near it again every few seconds, and
    /// let go of, quickly, once it does not.
    pub(crate) fn follow_warmth(&mut self, clock: f64, dt: f32) {
        let now = self.live.temp;
        let towards = |seconds: f32| (now - self.warmest) * (1.0 - (-dt / seconds).exp());
        if now >= self.warmest {
            self.warmest = now;
            self.warmest_at = clock;
        } else if now >= self.warmest - NEAR_WARMEST {
            // Near it: kept, and brought the little that is left only slowly, so that a
            // part which has settled just under its peak is not said to be warmer for good.
            self.warmest += towards(3.0);
            self.warmest_at = clock;
        } else if clock - self.warmest_at > WARMEST_KEPT {
            self.warmest += towards(0.4);
        }
    }
}

/// How much warmer than the room a part has to have been lately for the overview to name
/// it, in kelvins; and how much of that it may lose again before it is named no more.
pub(crate) const WARM_ENOUGH: f32 = 3.0;
pub(crate) const STILL_WARM: f32 = 2.4;

/// Which part the overview names as the warmest, given the one it named a frame ago and
/// the warmest each part has lately been. A part stays the one that is named until
/// another has been warmer by half a kelvin: two alike do not take turns. Nothing is
/// named while nothing is warm enough to be worth a line.
pub(crate) fn name_warmest(named: Option<PartId>, parts: &[(PartId, f32)], room: f32) -> Option<(PartId, f32)> {
    let ambient = room;
    let hottest = parts.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1))?;
    let kept = named.and_then(|named| parts.iter().copied().find(|(id, _)| *id == named));
    match kept {
        Some((id, warmth)) if warmth >= hottest.1 - 0.5 && warmth > ambient + STILL_WARM => Some((id, warmth)),
        // The one that was named has cooled, but another is still warm: it takes over.
        Some(_) if hottest.1 > ambient + STILL_WARM => Some(hottest),
        _ if hottest.1 > ambient + WARM_ENOUGH => Some(hottest),
        _ => None,
    }
}

/// How a board is fed, as the state a script asks for has it.
fn supply_json(supply: &crate::supply::SupplyView) -> serde_json::Value {
    serde_json::json!({
        "rail": supply.rail,
        "powered": supply.powered,
        "stops": supply.stops,
        "falls": supply.falls,
        "lowest": supply.lowest,
        "plugged": supply.plugged,
        "plug": supply.plug,
        "held_back": supply.held_back,
        "too_high": supply.too_high,
        "restless": supply.restless,
        "own": supply.own,
        "regulator": supply.regulator.map(|regulator| serde_json::json!({
            "fed": regulator.fed,
            "passes": regulator.passes,
            "celsius": regulator.celsius,
            "heat": regulator.heat,
            "shut": regulator.shut,
        })),
    })
}

/// The temperatures at which a regulator shuts itself down, and at which it starts again, °C.
pub const SHUTS_AT: f32 = 150.0;
pub const STARTS_AGAIN_AT: f32 = 115.0;

pub const SPEEDS: [(f64, &str); 8] = [
    (10.0, "10× faster"),
    (1.0, "Real time"),
    (0.1, "10× slower"),
    (0.01, "100× slower"),
    (1e-3, "1 000× slower"),
    (1e-4, "10 000× slower"),
    (1e-5, "100 000× slower"),
    (1e-6, "1 000 000× slower"),
];

pub struct App {
    pub(crate) doc: Doc,
    undo: Vec<Doc>,
    redo: Vec<Doc>,
    pub(crate) path: Option<PathBuf>,
    pub(crate) dirty: bool,

    pub(crate) netlist: Netlist,
    /// Number of circuits sent to the simulation; snapshots carry the same count.
    generation: u64,
    pub(crate) sim: LiveSim,
    pub(crate) snap: Snapshot,
    prev_generation: u64,
    prev_time: f64,
    prev_charge: Vec<[f64; 5]>,
    prev_energy: Vec<f64>,
    prev_flux: Vec<[f64; 2]>,
    /// Capacitor voltages and inductor currents, kept across edits of the circuit.
    carry: HashMap<PartId, f64>,
    pub(crate) states: HashMap<PartId, PartState>,
    /// Where each part is clipped to the solver, to be read as a meter reads it, and what
    /// listens to each from frame to frame (`reading.rs`).
    clips: HashMap<PartId, crate::reading::Clips>,
    pub(crate) meters: HashMap<PartId, crate::reading::Meter>,
    /// What is being said of each part whose panel has been open, kept steady while the
    /// part does one thing and another by turns. See [`crate::doing::Steady`].
    pub(crate) said: HashMap<PartId, crate::doing::Steady>,
    /// The part the overview names as the warmest: it stays the one until another is
    /// clearly warmer.
    pub(crate) warmest: Option<PartId>,
    /// Current in every wire piece, averaged over the last frame, A.
    pub(crate) seg_current: Vec<f32>,
    /// How far the moving dots of every wire piece have travelled, in grid steps.
    pub(crate) seg_phase: Vec<f32>,
    /// The voltage that is drawn in the strongest colour.
    pub(crate) volt_scale: f32,
    pub(crate) running: bool,
    last_error: Option<String>,

    pub(crate) view_mode: ViewMode,
    /// 0 while the schematic shows, 1 while the 3D view shows, in between during the change.
    pub(crate) view_blend: f32,
    pub(crate) editor: Editor,
    pub(crate) scope: ScopeUi,
    pub(crate) view3d: View3d,
    pub(crate) render_state: Option<eframe::egui_wgpu::RenderState>,
    /// Counts every change that alters how the circuit looks in 3D.
    pub(crate) scene_rev: u64,
    pub(crate) show_labels: bool,
    /// What is typed into the search box of the parts.
    search: String,
    /// Which of the three tools was last in use: where the patch of the tool switch rests.
    last_tool_slot: usize,
    /// When the first frame was drawn, by the clock below.
    opened: f64,
    /// The window that says what this is and who made it, and when it was opened.
    pub(crate) about_open: bool,
    pub(crate) about_opened: f64,
    /// How many letters of the creator's name have come off the tape in that window.
    pub(crate) about_decoded: usize,
    /// The film of Kisla that was asked for there with the arrows, if one was.
    pub(crate) about_film: Option<usize>,
    /// What is remembered between runs.
    pub(crate) settings: Settings,
    pub(crate) audio: Audio,
    pub(crate) intro: Intro,
    /// The presentation of the whole application: its camera, and Kisla in front of it.
    pub(crate) show: crate::showcase::Show,
    /// The lessons are being checked, one after another: see `audit.rs`.
    pub(crate) audit: Option<crate::audit::Audit>,
    /// A lesson waits at the end of every step until the step has been looked at: a test
    /// reads the frame there. See `looks.rs`.
    pub(crate) looked_at: bool,
    /// The closing, once leaving has been asked for.
    pub(crate) outro: Outro,
    /// Where the mark sits in the top bar: the opening ends by moving its own mark there.
    pub(crate) mark_place: Pos2,
    /// What waits for an answer about unsaved changes, and since when.
    pub(crate) pending: Option<Leaving>,
    pub(crate) pending_since: f64,
    /// The practice problem being worked on, if any.
    pub(crate) practice: Option<crate::practice::Session>,
    /// Which bench is on the screen, and the radio bench itself.
    pub(crate) workspace: Workspace,
    pub(crate) bench: Bench,
    /// The lesson being watched, if any, and one that waits for the opening to end.
    pub(crate) tour: Option<crate::tour::Player>,
    pub(crate) tour_wanted: Option<usize>,
    /// Where the real mouse was last, whatever a lesson is doing with its own pointer.
    pub(crate) real_pointer: Option<Pos2>,
    /// The film being made of a lesson, if one is.
    pub(crate) film: Option<crate::film::Film>,
    /// The home page lies over the bench, and since when: Kislap opens on it.
    pub(crate) home_open: bool,
    pub(crate) home_opened: f64,
    /// What was copied last, and how often it has been put down since: each time a
    /// little further aside.
    pub(crate) clip: Option<crate::clip::Clip>,
    pub(crate) clip_pasted: i32,
    /// What goes on in the picture at the head of the home page.
    pub(crate) home_scene: crate::home::Scene,
    /// The page where a member of the Arcade Club signs in, and what it waits for.
    pub(crate) club: crate::clubpage::Club,
    /// The page of lessons to watch is open.
    pub(crate) watch_open: bool,
    /// The page of applications is open, and what it shows.
    pub(crate) apply_open: bool,
    /// The list of the kinds of the part in hand is open, in the panel on the right.
    pub(crate) kinds_open: bool,
    /// What is being typed into the serial monitor of a board, and whether the keyboard is
    /// there: the keys are then letters, not commands of the bench.
    pub(crate) esp_line: String,
    pub(crate) esp_typing: bool,
    /// A server of an ESP32 board that is being opened to this computer: the board, its
    /// port, and when it was asked. Its page is shown in the browser once it is open.
    pub(crate) esp_opening: Option<(usize, u16, f64)>,
    /// The window of the broker is open; the topic and the message that are being typed
    /// there, whether the message is to be retained, whether the keyboard is there, and
    /// whether the topic was one that cannot be published on.
    pub(crate) broker_open: bool,
    /// The window of the frequency response, and the sweep it shows.
    pub(crate) response: crate::response::Response,
    pub(crate) broker_topic: String,
    pub(crate) broker_message: String,
    pub(crate) broker_retain: bool,
    pub(crate) broker_typing: bool,
    pub(crate) broker_wrong: bool,
    pub(crate) apply_showing: crate::apply::Showing,
    /// A lesson keeps the circuit dark: it is working a problem out before switching it on.
    pub(crate) dark: bool,
    /// Lessons play without a voice and without waiting: for a run that only checks them.
    pub(crate) quick_tours: bool,
    /// Named places of the interface: where each was when it was last drawn, in which
    /// frame, and whether it could be seen and pressed there.
    spots: Vec<(String, egui::Rect, u64, bool)>,
    /// Since which frame each of them has stood where it is: one that is still being
    /// scrolled into sight is not pressed until it has come to rest.
    spots_still: Vec<(String, u64)>,
    /// A place that a script or a lesson wants to press and that is scrolled out of sight:
    /// the panel it is in brings it into view.
    spot_wanted: std::cell::RefCell<Option<String>>,
    /// Frames drawn so far.
    pub(crate) frame: u64,
    /// The view that was showing a frame ago: a change of view is heard.
    last_view: ViewMode,
    /// Whether unsaved changes are asked about: always with a person, in a scripted run only
    /// when it says so.
    pub(crate) asks: bool,
    /// The window is still to be told to fill the screen.
    fill_screen: bool,
    /// How many circuits have been opened. The panel of a part keeps the place it was
    /// read to, and a part of the next circuit that happens to carry the same number is
    /// not that part.
    pub(crate) circuits_opened: u64,
    /// What the panel on the right last showed, and when that changed: it fades in.
    pub(crate) panel_shows: Vec<PartId>,
    pub(crate) panel_changed: f64,
    pub(crate) toasts: Vec<Toast>,
    pub(crate) smoke: Vec<Smoke>,
    /// The window in which a board's program is being written, if it is open.
    pub(crate) ide: Option<crate::sketch::Ide>,
    /// Kisla's room, at the foot of the panel on the right.
    pub(crate) lab: crate::mascot::Lab,
    /// The antenna for a board that is being worked out, while its window is open.
    pub(crate) antenna: Option<crate::pcbant::Ask>,
    /// The antenna its window last drew, and when it became that one: its drawing begins
    /// again when it changes.
    pub(crate) antenna_seen: Option<(crate::pcbant::Ask, f64)>,
    /// The buzzers of the circuit, in the order the simulation knows them.
    buzzers: Vec<PartId>,
    /// What each unit showed of itself last: a relay that is pulled in stays pulled in
    /// when the circuit is worked out again.
    unit_was: HashMap<PartId, crate::unitlive::Shown>,
    /// What each chip was last seen to hold.
    chip_images: HashMap<PartId, std::sync::Arc<crate::live::ChipImage>>,
    /// Seconds since the application started.
    pub(crate) clock: f64,
    /// The graphics card and programming interface in use.
    graphics: String,
    /// Whether it is the processor that draws, and no graphics card.
    software: bool,
    /// Time from one frame to the next, averaged, in milliseconds.
    frame_ms: f32,
    /// How long the processor worked on a frame, averaged, in milliseconds: the laying
    /// out and the drawing, without the wait for the screen.
    work_ms: f32,
    /// When the frame before this one began: a window that is put away is worked less often.
    frame_began: Instant,
    /// When the thread that runs the circuit last broke down and was replaced, by the
    /// clock; and whether the one that took its place was left without the circuit.
    pub(crate) sim_fell: Option<f64>,
    pub(crate) sim_left_empty: bool,
    /// Where the mark of a start and the copy of an unsaved circuit are kept (`kept.rs`):
    /// beside the settings. Nowhere in a run that leaves no trace.
    pub(crate) beside: Option<PathBuf>,
    /// The graphics card is set aside, because a start with it died.
    pub(crate) card_aside: bool,
    /// When the copy of the circuit was last looked to, by the clock; what was written
    /// then, as a number that is another for another circuit, and nought for nothing.
    pub(crate) kept_at: f64,
    kept_as: u64,
    /// The circuit that is open is one that was kept when Kislap last went without a
    /// word: that is still to be said, when the opening is over.
    pub(crate) brought_back: bool,

    pub(crate) script: Script,
    /// Whether a script works this run from its start (`--script`): such a run has the
    /// keyboard to itself as well as the mouse.
    scripted: bool,
    pub(crate) quit_requested: bool,
    started: Instant,
}

/// Whether Kislap opens on its home page. A person who starts it without saying what to
/// open is shown that page and not the bench: it says what this is, and holds every way
/// in. Somebody who opens a circuit (a file that was double-clicked) gets the circuit. A
/// run that is worked by a script, or that nobody watches, opens on the bench unless it
/// asks for the page with `--home`.
pub(crate) fn opens_on_home(args: &Args, unattended: bool) -> bool {
    let asked_for = args.file.is_some() || args.example.is_some() || args.practice.is_some() || args.radio.is_some() || args.tour.is_some();
    args.home || (!unattended && !asked_for)
}

/// Distance between the moving dots that show current, in grid steps.
pub const DOT_SPACING: f32 = 1.4;

/// What the bar at the foot says while the processor draws, and what it means.
const NO_CARD: &str = "drawn without the graphics card";
const NO_CARD_WHY: &str = "Kislap is drawn by the processor here, and not by the graphics card: the card did not start, or it has no Direct3D 12.\nEverything works, but more slowly, the 3D view most of all.\nA newer driver for the graphics card may bring it back.";

/// What is added to that where the card was set aside by Kislap itself.
const CARD_ASIDE_WHY: &str = "The last time the card was tried, Kislap did not get as far as its window, so it has left the card alone since. \"Try the graphics card again\" in the File menu has it tried at the next start.";

/// How many frames have been shown when a start is taken to be over: the window is
/// there, and whatever was going to break in the graphics has had its chance.
const FRAMES_OF_A_START: u64 = 5;

/// How often the copy of a circuit that is not saved is looked to, in seconds.
pub(crate) const KEPT_EVERY: f64 = 15.0;

/// From one frame to the next while the window is put away: ten of them a second.
const PUT_AWAY_FRAME: std::time::Duration = std::time::Duration::from_millis(100);

/// The most a circuit is taken to have lived from one frame to the next, in seconds. What
/// a part stands is read once a frame, and a frame that comes late is not taken for the
/// whole of the time it comes after: the part ends a frame or two later instead.
const LIVED_AT_MOST: f32 = 0.25;

/// A circuit that breaks the thread it runs on twice within this many seconds is not
/// started a third time by itself.
const BREAKS_AGAIN: f64 = 10.0;

/// How wide the place of the circuit's time is in the bar at the top: "12.3 ms", the
/// longest it is written, in letters that are all of one width.
const TIME_WIDE: f32 = 54.0;
/// How wide a view is in the switch of the views when only its sign is drawn.
const SIGN_WIDE: f32 = 38.0;

fn dot_speed(amps: f32) -> f32 {
    // Square-root scale: microamps still creep, amps do not blur.
    amps.signum() * (1.6 * (amps.abs() / 1e-3).sqrt()).min(16.0)
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, args: Args) -> Self {
        theme::apply(&cc.egui_ctx);
        if args.film.is_some() && args.film_scale > 1.0 {
            // The window of such a film is that many times as large, and shows the same.
            cc.egui_ctx.set_zoom_factor(args.film_scale);
        }
        let adapter = cc.wgpu_render_state.as_ref().map(|state| state.adapter.get_info());
        // Drawn by the processor, without a graphics card: slower, and worth a word.
        let software = adapter.as_ref().is_some_and(|info| info.device_type == eframe::egui_wgpu::wgpu::DeviceType::Cpu);
        let graphics = adapter
            .map(|info| format!("{} ({:?})", info.name, info.backend))
            .unwrap_or_else(|| "no graphics adapter".to_owned());
        crate::mishap::graphics_are(&graphics);
        // Said once by a run with a window; the tests open the application some thousands
        // of times, without one.
        if !cfg!(test) {
            eprintln!("graphics: {graphics}");
        }
        // A run without a person leaves no trace and makes no noise: it neither reads nor
        // writes the user's settings, and stays silent unless told otherwise.
        let unattended = args.unattended || args.script.is_some() || args.screenshot.is_some() || args.film.is_some() || args.audit.is_some();
        let settings = if unattended {
            Settings::in_memory()
        } else {
            Settings::load()
        };
        let audio = if args.film.is_some() {
            Audio::film(48_000.0)
        } else {
            Audio::new(if unattended { args.sound } else { settings.sound })
        };
        let intro = Intro::new(if unattended { args.intro } else { settings.opening });
        let mut app = Self {
            doc: Doc::default(),
            undo: Vec::new(),
            redo: Vec::new(),
            path: None,
            dirty: false,
            netlist: Netlist::default(),
            generation: 0,
            sim: LiveSim::new(),
            snap: Snapshot::default(),
            prev_generation: 0,
            prev_time: 0.0,
            prev_charge: Vec::new(),
            prev_energy: Vec::new(),
            prev_flux: Vec::new(),
            carry: HashMap::new(),
            states: HashMap::new(),
            clips: HashMap::new(),
            meters: HashMap::new(),
            said: HashMap::new(),
            warmest: None,
            seg_current: Vec::new(),
            seg_phase: Vec::new(),
            volt_scale: 1.0,
            running: true,
            last_error: None,
            view_mode: ViewMode::Schematic,
            view_blend: 0.0,
            editor: Editor::default(),
            scope: ScopeUi::default(),
            view3d: View3d::default(),
            render_state: cc.wgpu_render_state.clone(),
            scene_rev: 0,
            show_labels: true,
            search: String::new(),
            last_tool_slot: 0,
            opened: f64::INFINITY,
            about_open: false,
            about_opened: 0.0,
            about_decoded: 0,
            about_film: None,
            settings,
            audio,
            intro,
            audit: args
                .audit
                .clone()
                .map(|folder| crate::audit::Audit::new(folder, args.tour.as_deref())),
            looked_at: false,
            outro: Outro::default(),
            show: crate::showcase::Show::new(args.showcase || (args.film.is_some() && args.tour.as_deref() == Some("showcase"))),
            mark_place: Pos2::new(27.5, 24.5),
            pending: None,
            pending_since: 0.0,
            practice: None,
            workspace: Workspace::Circuit,
            bench: Bench::default(),
            tour: None,
            tour_wanted: None,
            real_pointer: None,
            film: None,
            home_open: false,
            home_opened: 0.0,
            home_scene: crate::home::Scene::default(),
            clip: None,
            clip_pasted: 0,
            club: crate::clubpage::Club::default(),
            watch_open: false,
            apply_open: false,
            kinds_open: false,
            esp_line: String::new(),
            esp_typing: false,
            esp_opening: None,
            broker_open: false,
            response: crate::response::Response::default(),
            broker_topic: String::new(),
            broker_message: String::new(),
            broker_retain: false,
            broker_typing: false,
            broker_wrong: false,
            apply_showing: crate::apply::Showing::default(),
            dark: false,
            quick_tours: unattended && !args.sound && !args.slow && args.film.is_none(),
            spots: Vec::new(),
            spots_still: Vec::new(),
            spot_wanted: std::cell::RefCell::new(None),
            frame: 0,
            last_view: ViewMode::Schematic,
            asks: !unattended || args.ask,
            fill_screen: args.full_screen,
            circuits_opened: 0,
            panel_shows: Vec::new(),
            panel_changed: f64::NEG_INFINITY,
            toasts: Vec::new(),
            smoke: Vec::new(),
            ide: None,
            lab: crate::mascot::Lab::default(),
            antenna: None,
            antenna_seen: None,
            buzzers: Vec::new(),
            unit_was: HashMap::new(),
            chip_images: HashMap::new(),
            clock: 0.0,
            graphics,
            software,
            frame_ms: 16.7,
            work_ms: 0.0,
            frame_began: Instant::now(),
            sim_fell: None,
            sim_left_empty: false,
            beside: None,
            card_aside: false,
            kept_at: f64::NEG_INFINITY,
            kept_as: 0,
            brought_back: false,
            script: Script::default(),
            scripted: args.script.is_some(),
            quit_requested: false,
            started: Instant::now(),
        };

        if let Some(setup) = app.settings.radio.clone() {
            app.bench.restore(setup, 0.0);
        }
        // Whether a member of the Arcade Club sits here: by the pass that was kept.
        app.club_begin(args.member, unattended, &cc.egui_ctx);
        // What the sketches of ESP32 boards may reach outside Kislap is the user's to say,
        // and is remembered.
        app.sim.send(crate::live::Command::EspOutside(app.esp_outside()));

        // A script operates the application; `--screenshot` is the shortest script there is.
        let mut source = String::new();
        if let Some(path) = &args.script {
            match std::fs::read_to_string(path) {
                Ok(text) => source = text,
                Err(error) => {
                    // A run without a person must not sit there waiting for one.
                    eprintln!("could not read {}: {error}", path.display());
                    std::process::exit(2);
                }
            }
        }
        if let Some(path) = &args.screenshot {
            source.push_str(&format!("\nwait {}\nshot {}\nquit\n", args.after, path.display()));
        }
        match script::parse(&source) {
            Ok(commands) => app.script = Script::new(commands),
            Err(error) => {
                eprintln!("script: {error}");
                std::process::exit(2);
            }
        }

        // What a run leaves beside the settings, for the next start to know how it ended.
        app.beside = match &args.keep_in {
            Some(folder) => Some(folder.clone()),
            None if unattended => None,
            None => crate::settings::data_folder(),
        };
        app.card_aside = app.beside.as_deref().is_some_and(crate::kept::card_is_aside);

        let mut doc = None;
        if let Some(path) = &args.file {
            match std::fs::read_to_string(path)
                .map_err(|error| error.to_string())
                .and_then(|text| Doc::from_json(&text))
            {
                // A circuit with parts of the Arcade Club, and nobody is signed in: the
                // page where a member signs in says why it is not opened.
                Ok(loaded) if crate::edition::refuses(&loaded).is_some() => app.open_club(crate::edition::refuses(&loaded)),
                Ok(loaded) => {
                    doc = Some(loaded);
                    app.path = Some(path.clone());
                }
                Err(error) => app.toast(&format!("Could not open the file: {error}"), theme::RED),
            }
        }
        // A circuit that was open and not saved when Kislap last went without a word is
        // opened again, where nothing else was asked for. Its copy is taken away: from
        // here on this Kislap keeps its own. One that is the club's, where nobody is
        // signed in, waits beside the settings until somebody is.
        let asked_for = args.file.is_some() || args.example.is_some() || args.practice.is_some() || args.radio.is_some() || args.tour.is_some();
        if !asked_for {
            let left = app.beside.as_deref().and_then(|folder| crate::kept::left_behind(folder, std::process::id(), crate::kept::runs));
            if let Some((file, circuit)) = left {
                match Doc::from_json(&circuit) {
                    Ok(loaded) if crate::edition::refuses(&loaded).is_none() && !loaded.parts.is_empty() => {
                        doc = Some(loaded);
                        app.brought_back = true;
                        let _ = std::fs::remove_file(&file);
                    }
                    Ok(_) => {}
                    // What cannot be read is no circuit: it is not offered again.
                    Err(_) => {
                        let _ = std::fs::remove_file(&file);
                    }
                }
            }
        }
        let doc = doc.unwrap_or_else(|| {
            let example = args.example.as_deref().and_then(examples::find).unwrap_or_else(examples::first);
            (example.build)()
        });
        app.load_doc(doc);
        if let Some(id) = &args.practice {
            match crate::practice::PROBLEMS.iter().position(|problem| problem.id == id.as_str()) {
                Some(index) => app.load_practice(index),
                None => eprintln!("there is no practice problem called {id}"),
            }
        }
        app.bench.detail = args.detail;
        if let Some(id) = &args.radio {
            match LESSONS.iter().position(|lesson| lesson.id == id.as_str()) {
                Some(index) => app.open_radio(Some(index)),
                None if id.is_empty() => app.open_radio(Some(0)),
                None => eprintln!("there is no radio lesson called {id}"),
            }
        }
        if let Some(id) = &args.tour {
            match crate::tour::TOURS.iter().position(|tour| tour.id == id.as_str()) {
                // A film begins with a card; the lesson is started when that has been read.
                Some(index) => match (&args.film, &args.ffmpeg) {
                    (Some(folder), Some(ffmpeg)) => {
                        app.film = Some(crate::film::Film::new(
                            folder.clone(),
                            ffmpeg.clone(),
                            args.film_voice.clone(),
                            index,
                        ));
                    }
                    (Some(_), None) => {
                        eprintln!("a film needs --ffmpeg, the program that packs its pictures");
                        std::process::exit(2);
                    }
                    // A run that checks the lessons starts each of them itself.
                    _ if args.audit.is_some() => {}
                    _ => app.start_tour(index),
                },
                None => eprintln!("there is no lesson to watch called {id}"),
            }
        }
        for (name, value) in &args.sets {
            app.apply_set(name, value);
        }
        if let Some(name) = &args.select {
            if let Some(part) = app.doc.parts.iter().find(|part| &part.name == name) {
                app.editor.sel_parts = vec![part.id];
            }
        }
        match args.view.as_deref() {
            Some("3d") | Some("bench") => {
                app.view_mode = ViewMode::Bench;
                app.view_blend = 1.0;
            }
            Some("thermal") => {
                app.view_mode = ViewMode::Thermal;
                app.view_blend = 1.0;
            }
            _ => {}
        }
        app.home_open = opens_on_home(&args, unattended) && !app.brought_back;
        // The circuit that was brought back is not saved anywhere but in that copy.
        app.dirty = app.dirty || app.brought_back;
        app
    }

    /// Applies a `NAME=VALUE` option to the main value of a part.
    pub(crate) fn apply_set(&mut self, name: &str, value: &str) {
        let chip = crate::doc::Chip::named(value);
        if chip.is_some() || value == "leads" {
            if let Some(id) = self.doc.parts.iter().find(|part| part.name == name).map(|part| part.id) {
                if self.doc.set_chip(id, chip) {
                    self.rebuild(false);
                }
            }
            return;
        }
        // A part that comes in kinds is made the kind that is named: `C1=Tantalum`,
        // `R1=Metal film`, `Q1=BC547B`, `U1=LM358`.
        let made = self.doc.parts.iter().find(|part| part.name == name).and_then(|part| {
            let (_, kinds) = crate::variety::kinds_of(&part.kind)?;
            let kind = kinds.into_iter().find(|kind| kind.name.eq_ignore_ascii_case(value))?;
            Some((part.id, kind.part))
        });
        if let Some((id, kind)) = made {
            // Another kind of a part is another part: one that had burnt out goes with the
            // old one, and the new one is whole.
            let mut renewed = false;
            if let Some(part) = self.doc.part_mut(id) {
                renewed = part.burnt && part.kind != kind;
                part.burnt = part.burnt && !renewed;
                part.kind = kind;
            }
            if renewed {
                self.states.remove(&id);
            }
            self.rebuild(true);
            return;
        }
        // The circuit itself, where no part has that name: `parts=bought` and
        // `parts=marked`, `heat=on` and `heat=off`, and how warm the room is, as `room=40`.
        if !self.doc.parts.iter().any(|part| part.name == name) {
            match (name, value) {
                ("parts", "bought" | "marked") => {
                    self.doc.as_bought = value == "bought";
                    self.rebuild(true);
                    return;
                }
                ("heat", "on" | "off") => {
                    self.doc.heat = value == "on";
                    self.rebuild(true);
                    return;
                }
                ("room", degrees) => {
                    if let Ok(degrees) = degrees.parse::<f64>() {
                        self.doc.room = degrees.clamp(crate::doc::ROOM_COLDEST, crate::doc::ROOM_WARMEST);
                        return;
                    }
                }
                _ => {}
            }
        }
        // A label: the name it gives its wire, as `name:SCK`.
        if let Some(called) = value.strip_prefix("name:") {
            let label = self.doc.parts.iter_mut().find(|part| part.name == name).is_some_and(|part| match &mut part.kind {
                PartKind::Label { name } => {
                    *name = called.trim().to_owned();
                    true
                }
                _ => false,
            });
            if label {
                self.rebuild(true);
                return;
            }
        }
        // A board of the ESP32 family: what is typed into its monitor (`say:ON`), its reset
        // button, or another of the sketches that come with Kislap.
        let esp = self.doc.parts.iter().find(|part| part.name == name && matches!(part.kind, PartKind::Esp { .. })).map(|part| part.id);
        if let Some(id) = esp {
            if let Some(text) = value.strip_prefix("say:") {
                self.esp_say(id, text);
            } else if let Some((button, down)) = crate::esp::Button::of_words(value) {
                // `boot:down`, `rst:up`: one of its two buttons, held until it is let go.
                self.esp_press(id, button, down);
            } else if value == "open" {
                // Its servers are opened to this computer, as "Open its page" does, without
                // a browser being sent there.
                if let Some(index) = self.esp_index(id) {
                    let page = self.esp_view(id).and_then(|view| view.radio.servers.iter().map(|(port, _)| *port).min_by_key(|port| (*port != 80, *port)));
                    if let Some(port) = page {
                        self.sim.send(Command::EspExpose { board: index, port });
                    }
                }
            } else if value == "reset" {
                if let Some(index) = self.esp_index(id) {
                    self.sim.send(Command::ResetEsp(index));
                }
            } else if let Some(way) = value.strip_prefix("cable:") {
                // `cable:out`, `cable:in`: its USB cable is pulled, or put back.
                if let Some(PartKind::Esp { usb, .. }) = self.doc.part_mut(id).map(|part| &mut part.kind) {
                    *usb = way == "in";
                }
                self.rebuild(true);
            } else if crate::firmware::esp_sketch(value).is_some() {
                if let Some(PartKind::Esp { firmware, .. }) = self.doc.part_mut(id).map(|part| &mut part.kind) {
                    *firmware = crate::doc::Firmware::built_in(value);
                }
                self.rebuild(false);
            }
            return;
        }
        // A motion sensor: how it is held and shaken, as `roll:90`, `pitch:-30`, `shake:0.5`,
        // `hertz:25`.
        let turned = self.doc.parts.iter_mut().find(|part| part.name == name).and_then(|part| {
            let PartKind::Unit { number, set } = &mut part.kind else {
                return None;
            };
            let (what, amount) = value.split_once(':')?;
            match crate::units::def(number).model {
                crate::units::Model::Motion { .. } => {
                    let place = ["roll", "pitch", "shake", "hertz"].iter().position(|each| *each == what)?;
                    set.resize(4, 0.0);
                    set[place] = amount.parse().ok()?;
                }
                // A motor: what is on its shaft in per cent of what stalls it, and whether
                // a hand holds it, as `load:40` and `held:1`.
                crate::units::Model::Motor { .. } | crate::units::Model::Servo { .. } | crate::units::Model::Stepper { .. } => {
                    let amount: f64 = amount.parse().ok()?;
                    set.resize(2, 0.0);
                    match what {
                        "load" => set[crate::units::MOTOR_SET_LOAD] = (amount / 100.0).clamp(0.0, 1.0),
                        "held" => set[crate::units::MOTOR_SET_HELD] = f64::from(u8::from(amount > 0.5)),
                        _ => return None,
                    }
                }
                // A microphone: how loud the sound at it is, in decibels, its pitch, and
                // a clap of the hands beside it, as `sound:70`, `tone:440` and `clap:1`.
                crate::units::Model::Microphone { .. } => {
                    let amount: f64 = amount.parse().ok()?;
                    let (sound, tone, claps) = crate::units::mic_set(set);
                    *set = match what {
                        "sound" => vec![amount.clamp(0.0, crate::units::MIC_LOUDEST), tone, claps],
                        "tone" => vec![sound, amount.clamp(20.0, 20_000.0), claps],
                        "clap" => vec![sound, tone, claps + amount.round().max(1.0)],
                        _ => return None,
                    };
                }
                // A cell: how full it is put in, in per cent, how many times faster than
                // a watch it runs down, and another one put in its place, as `left:50`,
                // `pace:3600` and `fresh:1`.
                crate::units::Model::Cell { .. } => {
                    let amount: f64 = amount.parse().ok()?;
                    let (left, pace, fresh) = crate::units::cell_set(set);
                    *set = match what {
                        "left" => vec![(amount / 100.0).clamp(0.0, 1.0), pace, fresh],
                        "pace" => vec![left, amount.clamp(0.0, 3600.0), fresh],
                        "fresh" => vec![left, pace, fresh + amount.max(0.0).round()],
                        _ => return None,
                    };
                }
                // A brushless motor: which propeller is on it, as `propeller:2`.
                crate::units::Model::Brushless { .. } if what == "propeller" => {
                    let which: usize = amount.parse().ok()?;
                    *set = vec![which.min(crate::units::PROPELLERS.len() - 1) as f64];
                }
                // A radio: how many metres along the line it stands and how many to the
                // side of it, how high its antenna is, and in which of the places a signal
                // fades in, as `at:3000`, `across:400`, `high:30` and `place:2`.
                crate::units::Model::Radio { .. } => {
                    let amount: f64 = amount.parse().ok()?;
                    let mut now = set.clone();
                    now.resize(4, f64::NAN);
                    let index = match what {
                        "at" => crate::units::RADIO_SET_METRES,
                        "place" => crate::units::RADIO_SET_PLACE,
                        "across" => crate::units::RADIO_SET_ACROSS,
                        "high" => crate::units::RADIO_SET_HIGH,
                        _ => return None,
                    };
                    now[index] = amount;
                    // What is out of its range comes to the end of it, and what was never
                    // set is as it usually is.
                    *set = crate::units::radio_set(&now).set();
                }
                _ => return None,
            }
            Some(part.id)
        });
        if let Some(id) = turned {
            let dirty = self.dirty;
            self.update_part(id);
            self.dirty = dirty;
            return;
        }
        // A seat takes the chip that is named into its socket, or is emptied.
        let seat = self.doc.parts.iter().find(|part| part.name == name && matches!(part.kind, PartKind::Seat { .. })).map(|part| part.id);
        if let Some(seat) = seat {
            let chip = self.doc.parts.iter().find(|part| part.name == value && matches!(part.kind, PartKind::Pic { .. })).map(|part| part.id);
            if chip.is_some() || value == "empty" {
                if self.doc.seat_chip(seat, chip) {
                    self.rebuild(true);
                }
                return;
            }
        }
        let Some(part) = self.doc.parts.iter_mut().find(|part| part.name == name) else {
            return;
        };
        let on = matches!(value, "1" | "on" | "closed" | "true");
        let number = parse_si(value);
        match (&mut part.kind, number) {
            (PartKind::Switch { closed }, _) => *closed = on,
            (PartKind::PushButton { pressed }, _) => *pressed = on,
            (PartKind::Resistor { ohms, .. }, Some(number)) => *ohms = number,
            (PartKind::Capacitor { farads, .. }, Some(number)) => *farads = number,
            (PartKind::Inductor { henries, .. }, Some(number)) => *henries = number,
            (PartKind::Battery { volts, .. }, Some(number)) => *volts = number,
            (PartKind::Potentiometer { wiper, .. }, Some(number)) => *wiper = number,
            (PartKind::Sensor { sense, level }, Some(number)) => {
                let (low, high) = sense.range();
                *level = number.clamp(low, high);
            }
            (PartKind::IrPair { near }, Some(number)) => *near = number.clamp(0.0, 1.0),
            // A generator: how wide its pulses are, in per cent of the time, as `duty:25`.
            (PartKind::FunctionGen { duty, .. }, _) if value.starts_with("duty:") => {
                if let Ok(per_cent) = value["duty:".len()..].trim().parse::<f64>() {
                    *duty = (per_cent / 100.0).clamp(0.01, 0.99);
                }
            }
            (PartKind::FunctionGen { freq, .. }, Some(number)) => *freq = number,
            // A board is given another of the sketches that come with Kislap.
            (PartKind::Board { firmware, .. }, _) if crate::firmware::sketch(value).is_some() => {
                *firmware = crate::doc::Firmware::built_in(value);
            }
            // Or its USB cable is pulled, or put back: `cable:out`, `cable:in`.
            (PartKind::Board { usb, .. }, _) if value.starts_with("cable:") => *usb = value == "cable:in",
            // A programmer: whether it supplies the chip, the chip its software is set to,
            // or the program loaded into it.
            (PartKind::Programmer { power, model, program, .. }, _) => match value {
                "power" => *power = true,
                "nopower" => *power = false,
                _ => {
                    if let Some(chosen) = crate::doc::PicModel::ALL.into_iter().find(|each| each.name() == value) {
                        *model = chosen;
                    } else if crate::firmware::pic_program(value).is_some() {
                        *program = crate::doc::Firmware::built_in(value);
                    }
                }
            },
            // A seat: the place of J1's cap (`J1:2`), the mark its chip sits at (`mark:A`
            // at the lever, `mark:B`), or J2 to J7 (`straps:0`).
            (PartKind::Seat { row, j1, straps, .. }, _) => match value.split_once(':') {
                Some(("J1", place)) => *j1 = place.parse().unwrap_or(*j1),
                Some(("mark", "A")) => *row = crate::doc::SEAT_ROW_LARGE,
                Some(("mark", "B")) => *row = crate::doc::SEAT_ROW_SMALL,
                Some(("straps", bits)) => *straps = bits.parse().unwrap_or(*straps),
                _ => {}
            },
            _ => {}
        }
        // What a hand does to a sensor or a button does not start the circuit again.
        let gentle = matches!(
            part.kind,
            PartKind::Switch { .. } | PartKind::PushButton { .. } | PartKind::Sensor { .. } | PartKind::IrPair { .. } | PartKind::Potentiometer { .. }
        );
        let id = part.id;
        if gentle && self.sim_live() {
            // A value set by a lesson or a script is not a change the user has to save.
            let dirty = self.dirty;
            self.update_part(id);
            self.dirty = dirty;
            return;
        }
        self.rebuild(false);
    }

    pub(crate) fn toast(&mut self, text: &str, color: Color32) {
        self.toasts.push(Toast {
            text: text.to_owned(),
            color,
            born: self.clock,
            of_circuit: false,
        });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    /// Says what has gone wrong in the circuit that is open: a part burnt out, the sums
    /// that could not be done. It is taken back when another circuit is opened.
    fn trouble(&mut self, text: &str) {
        self.toast(text, theme::RED);
        if let Some(toast) = self.toasts.last_mut() {
            toast.of_circuit = true;
        }
    }

    /// Remembers the circuit as it is, so that the next change can be undone.
    pub(crate) fn checkpoint(&mut self) {
        self.undo.push(self.doc.clone());
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.dirty = true;
    }

    fn undo(&mut self) {
        if self.workspace == Workspace::Radio {
            self.bench_undo();
            return;
        }
        if let Some(previous) = self.undo.pop() {
            self.sound(Sound::Tick);
            self.lab.settle();
            self.lab.notice(crate::mascot::Event::Undone);
            self.redo.push(std::mem::replace(&mut self.doc, previous));
            self.editor.clear_selection();
            self.rebuild(true);
        }
    }

    fn redo(&mut self) {
        if self.workspace == Workspace::Radio {
            self.bench_redo();
            return;
        }
        if let Some(next) = self.redo.pop() {
            self.sound(Sound::Tick);
            self.lab.settle();
            self.lab.notice(crate::mascot::Event::Redone);
            self.undo.push(std::mem::replace(&mut self.doc, next));
            self.editor.clear_selection();
            self.rebuild(true);
        }
    }

    pub(crate) fn load_doc(&mut self, doc: Doc) {
        // A circuit that is opened is what the user wants to see.
        if self.workspace == Workspace::Radio {
            self.workspace = Workspace::Circuit;
            self.keep_bench();
        }
        self.home_open = false;
        // The frequency response that was measured is that of the circuit before.
        self.close_response();
        self.doc = doc;
        self.circuits_opened += 1;
        self.undo.clear();
        self.redo.clear();
        self.dirty = false;
        // What went wrong in the circuit that was open is no news about this one.
        self.toasts.retain(|toast| !toast.of_circuit);
        self.smoke.clear();
        self.states.clear();
        self.said.clear();
        self.warmest = None;
        self.carry.clear();
        self.editor = Editor::default();
        self.editor.opened = self.clock;
        if self.clock > 0.0 && !self.intro.showing() {
            self.sound(Sound::Open);
        }
        self.scope = ScopeUi::default();
        self.view3d.reframe();
        self.running = true;
        self.sim.send(Command::Speed(self.doc.speed));
        self.sim.send(Command::Run(true));
        self.rebuild(false);
    }

    pub(crate) fn load_example(&mut self, index: usize) {
        if let Some(example) = examples::EXAMPLES.get(index) {
            // A circuit of the Arcade Club, and nobody is signed in: the page where a
            // member signs in opens instead.
            if !crate::edition::has_example(example.id) {
                self.club_only(&format!("The circuit \"{}\"", example.name));
                return;
            }
            self.path = None;
            self.practice = None;
            self.load_doc((example.build)());
        }
    }

    /// The solver node of every scope probe, with the channel each belongs to.
    fn probe_nodes(&self) -> (Vec<usize>, Vec<usize>) {
        let mut probes: Vec<_> = self.doc.probes.iter().collect();
        probes.sort_by_key(|probe| probe.channel);
        let mut nodes = Vec::new();
        let mut channels = Vec::new();
        for probe in probes {
            if let Some(net) = self.netlist.net_at(probe.at) {
                nodes.push(self.netlist.net_node[net]);
                channels.push(probe.channel);
            }
        }
        (nodes, channels)
    }

    /// Works the netlist out again and restarts the simulation with it. Capacitors keep their
    /// charge and inductors their current when `keep_states` is set.
    pub(crate) fn rebuild(&mut self, keep_states: bool) {
        if !keep_states {
            self.carry.clear();
            self.unit_was.clear();
        }
        self.doc.tidy_seats();
        self.netlist = Netlist::build(&self.doc);
        // Where parts drift as they warm, each goes to the solver as warm as it is now,
        // and the solver is told of it again when it has warmed or cooled further.
        let room = self.doc.room() as f32;
        for part in &self.doc.parts {
            let Some(&device) = self.netlist.part_device.get(&part.id) else {
                continue;
            };
            let state = self.states.entry(part.id).or_insert_with(|| PartState::at(room));
            state.told_at = AMBIENT_C as f32;
            if !self.doc.heat || part.burnt || !part.kind.drifts() {
                continue;
            }
            let Some(kind) = part.kind.device_at(part.id, part.burnt, self.doc.as_bought, Some(f64::from(state.live.temp))) else {
                continue;
            };
            if let Some(entry) = self.netlist.circuit.devices.get_mut(device) {
                entry.kind = kind;
                state.told_at = state.live.temp;
            }
        }
        let states = self
            .carry
            .iter()
            .filter_map(|(id, value)| {
                self.netlist
                    .part_device
                    .get(id)
                    .map(|&device| (device, *value))
            })
            .collect();
        let (probes, channels) = self.probe_nodes();
        self.scope.channels = channels;
        self.scope.reset();
        self.generation += 1;
        self.sim_left_empty = false;
        let boards = self.board_setups();
        let chips = self.chip_setups();
        // The buzzers, in the order of the parts: the simulation listens to each.
        self.buzzers.clear();
        let mut buzzers = Vec::new();
        for part in &self.doc.parts {
            let (PartKind::Buzzer { active, smd }, Some(&device)) = (&part.kind, self.netlist.part_device.get(&part.id)) else {
                continue;
            };
            let nodes = &self.netlist.circuit.devices[device].nodes;
            buzzers.push(crate::live::BuzzerSetup {
                plus: nodes[0],
                minus: nodes[1],
                active: *active && !part.burnt,
                hertz: crate::doc::buzzer_hertz(*smd),
            });
            self.buzzers.push(part.id);
        }
        self.sim.send(Command::Load {
            circuit: self.netlist.circuit.clone(),
            probes,
            dt_max: self.doc.timebase / 25.0,
            bin: self.doc.timebase / BINS_PER_DIV,
            states,
            boards,
            chips,
            buzzers,
            units: crate::unitlive::unit_setups(&self.netlist, &self.unit_was),
            esps: crate::esplive::esp_setups(&self.doc, &self.netlist),
            displays: crate::esplive::display_setups(&self.netlist),
        });
        // And what every part is read by, as a meter reads it.
        let (gauges, clips) = crate::reading::gauges(&self.doc, &self.netlist);
        self.sim.send(Command::Gauges(gauges));
        self.clips = clips;
        let segments = self.netlist.segments.len();
        self.seg_current = vec![0.0; segments];
        self.seg_phase.resize(segments, 0.0);
        let doc = &self.doc;
        self.states.retain(|id, _| doc.part(*id).is_some());
        self.meters.retain(|id, _| doc.part(*id).is_some());
        self.said.retain(|id, _| doc.part(*id).is_some());
        self.editor
            .sel_wires
            .retain(|&index| index < doc.wires.len());
        self.scene_rev += 1;
    }

    /// Every board of the circuit as the simulation needs it.
    fn board_setups(&self) -> Vec<crate::live::BoardSetup> {
        crate::live::board_setups(&self.doc, &self.netlist)
    }

    /// Every chip that the circuit powers, and every programmer, as the simulation needs it.
    fn chip_setups(&self) -> Vec<crate::live::ChipSetup> {
        crate::live::chip_setups(&self.doc, &self.netlist)
    }

    /// Which chip of the simulation a part is: an ATtiny85, a PIC or a programmer.
    pub(crate) fn chip_index(&self, id: PartId) -> Option<usize> {
        self.netlist.chips.iter().position(|link| link.part == id)
    }

    /// What such a chip is doing right now.
    pub(crate) fn chip_view(&self, id: PartId) -> Option<&crate::live::ChipView> {
        if !self.sim_live() {
            return None;
        }
        self.snap.chips.get(self.chip_index(id)?)
    }

    /// Which board of the simulation a part is, when it is a board.
    pub(crate) fn board_index(&self, id: PartId) -> Option<usize> {
        self.netlist.boards.iter().position(|link| link.part == id)
    }

    /// What a board is doing right now.
    pub(crate) fn board_view(&self, id: PartId) -> Option<&crate::live::BoardView> {
        if !self.sim_live() {
            return None;
        }
        self.snap.boards.get(self.board_index(id)?)
    }

    /// The picture on a display: 16 bytes to a row and 64 rows, when a board has drawn on it
    /// and it is switched on.
    pub(crate) fn display_picture(&self, id: PartId) -> Option<&[u8]> {
        if !self.sim_live() {
            return None;
        }
        let display = self.netlist.displays.iter().find(|display| display.part == id)?;
        let (picture, on) = match display.board {
            // On the bus of an Arduino: that board keeps it.
            Some((board, slot)) => self.snap.boards.get(board)?.pictures.get(slot)?,
            // On no Arduino's bus: a board of the ESP32 family may have found it by its
            // wires. Those are kept by themselves, in the order the circuit has them.
            None => {
                let slot = self.netlist.displays.iter().filter(|each| each.board.is_none()).position(|each| each.part == id)?;
                self.snap.displays.get(slot)?
            }
        };
        on.then_some(picture.as_slice())
    }

    /// The board of the ESP32 family that has a display on two of its pins: its name, and
    /// the GPIO of the display's clock and of its data.
    pub(crate) fn display_esp(&self, id: PartId) -> Option<(String, u8, u8)> {
        let display = self.netlist.displays.iter().find(|display| display.part == id)?;
        for link in &self.netlist.esps {
            let gpio_at = |node: usize| link.nodes.iter().zip(link.board.gpio).find(|(at, gpio)| **at == node && **gpio >= 0).map(|(_, gpio)| *gpio as u8);
            if let (Some(clock), Some(data)) = (gpio_at(display.nodes[2]), gpio_at(display.nodes[3])) {
                let name = self.doc.part(link.part)?.name.clone();
                return Some((name, clock, data));
            }
        }
        None
    }

    /// Passes a changed value of a part on to the running simulation, without restarting it.
    pub(crate) fn update_part(&mut self, id: PartId) {
        // What listens to a buzzer, and the clock a crystal gives a chip, are set up with
        // the circuit: a change of either starts it again.
        // And a part of several devices that becomes another part number is made anew.
        // A sensor that is only held another way stays as it is, and so does the board
        // that reads it: the simulation is told how it is held now.
        if let Some(PartKind::Unit { number, set }) = self.doc.part(id).map(|part| &part.kind) {
            let place = self.netlist.units.iter().position(|link| link.part == id);
            let same = place.is_some_and(|place| self.netlist.units[place].def.number == crate::units::def(number).number);
            // And so does a motor whose shaft is loaded or held: it goes on turning. A
            // radio that is carried somewhere else goes on with what it was doing, and
            // a microphone hears another sound, or a clap, in the circuit as it runs.
            let hand = matches!(
                crate::units::def(number).model,
                crate::units::Model::Motion { .. }
                    | crate::units::Model::Motor { .. }
                    | crate::units::Model::Servo { .. }
                    | crate::units::Model::Stepper { .. }
                    | crate::units::Model::Brushless { .. }
                    | crate::units::Model::Radio { .. }
                    | crate::units::Model::Microphone { .. }
                    | crate::units::Model::Cell { .. }
            );
            if let (true, Some(place), true) = (same, place, hand) {
                self.sim.send(Command::UnitSet { unit: place, set: set.clone() });
                self.dirty = true;
                self.scene_rev += 1;
                return;
            }
        }
        if matches!(
            self.doc.part(id).map(|part| &part.kind),
            Some(PartKind::Buzzer { .. } | PartKind::Crystal { .. } | PartKind::Unit { .. } | PartKind::Esp { .. })
        ) {
            self.rebuild(true);
            self.dirty = true;
            return;
        }
        let device = self.netlist.part_device.get(&id).copied();
        if let (Some(part), Some(device)) = (self.doc.part(id), device) {
            // Where parts drift as they warm, it is as warm as it is just now.
            let warm = self.doc.heat.then(|| self.states.get(&id).map_or(self.doc.room(), |state| f64::from(state.live.temp)));
            if let Some(kind) = part.kind.device_at(part.id, part.burnt, self.doc.as_bought, warm) {
                if let Some(entry) = self.netlist.circuit.devices.get_mut(device) {
                    entry.kind = kind;
                }
                self.sim.send(Command::Update { device, kind });
            }
        }
        self.scene_rev += 1;
        self.dirty = true;
    }

    pub(crate) fn set_timebase(&mut self, seconds_per_div: f64) {
        self.doc.timebase = seconds_per_div;
        self.sim.send(Command::Timebase {
            dt_max: seconds_per_div / 25.0,
            bin: seconds_per_div / BINS_PER_DIV,
        });
        self.scope.reset();
    }

    pub(crate) fn set_running(&mut self, running: bool) {
        self.running = running;
        self.sim.send(Command::Run(running));
        // The thread that runs the circuit was left without it, after the circuit had
        // broken two of them: started by hand, it is given the circuit once more.
        if running && self.sim_left_empty {
            self.rebuild(false);
        }
    }

    fn restart(&mut self) {
        self.carry.clear();
        self.unit_was.clear();
        self.states.clear();
        self.said.clear();
        self.warmest = None;
        self.sim.send(Command::Restart);
        self.scope.reset();
        if !self.running {
            self.set_running(true);
        }
    }

    /// Whether there are simulation results for the circuit as it is drawn now.
    /// Whether the simulation has results for the circuit as it is now.
    pub(crate) fn sim_live(&self) -> bool {
        self.snap.generation == self.generation && !self.snap.nodes.is_empty()
    }

    /// Whether the circuit is shown working: the simulation has results, and they are not
    /// being kept back while a practice problem waits for a prediction.
    pub(crate) fn is_live(&self) -> bool {
        self.sim_live() && !self.covered()
    }

    pub(crate) fn net_voltage(&self, net: usize) -> f32 {
        self.netlist
            .net_node
            .get(net)
            .and_then(|&node| self.snap.nodes.get(node))
            .copied()
            .unwrap_or(0.0) as f32
    }

    /// Where a point of the circuit is on screen in the view that is showing. `height` is the
    /// height above the board in grid steps and only matters in the 3D view.
    pub(crate) fn world_to_screen(&self, x: f32, y: f32, height: f32) -> Option<Pos2> {
        if self.view_blend < 0.5 {
            Some(self.editor.view.to_screen(x, y))
        } else {
            self.view3d.project(x, height, y)
        }
    }

    /// A window that is put away is seen by nobody, and drawing it for nobody sixty times
    /// a second kept a fifth of a processor at work. It is worked ten times a second
    /// instead: often enough for what goes by the clock to go on, the circuit, the warmth
    /// of its parts, what a serial monitor collects. Not while something is to be heard,
    /// which is given to the speakers frame by frame; and not in a run that a script
    /// works, that is filmed or that plays a lesson, where the frames are counted.
    fn rest_while_put_away(&mut self, ctx: &egui::Context) {
        let put_away = ctx.input(|input| input.viewport().minimized == Some(true));
        if put_away && self.may_rest() {
            if let Some(rest) = PUT_AWAY_FRAME.checked_sub(self.frame_began.elapsed()) {
                std::thread::sleep(rest);
            }
        }
        self.frame_began = Instant::now();
    }

    /// Whether a window that is put away may be worked less often just now: nothing is
    /// heard, and nothing counts the frames.
    pub(crate) fn may_rest(&self) -> bool {
        let buzzing = self.running && self.snap.tones.iter().any(|tone| tone.level > 0.0);
        let heard = self.audio.on && (buzzing || self.audio.speaking());
        let counted = self.script.is_active()
            || self.quit_requested
            || self.film.is_some()
            || self.audit.is_some()
            || self.tour.is_some()
            || self.tour_wanted.is_some();
        !heard && !counted
    }

    /// What is left beside the settings for the next start (`kept.rs`). The mark of this
    /// start is taken away once a few frames have been shown: the window is there. And
    /// while the circuit has changes that are not saved, a copy of it is written a few
    /// times a minute, and taken away again when it has none: saved, or another opened.
    fn keep_tick(&mut self) {
        let Some(folder) = self.beside.clone() else {
            return;
        };
        let own = std::process::id();
        if self.frame == FRAMES_OF_A_START {
            crate::kept::start_is_over(&folder, own);
        }
        // The circuit that was brought back is said to be, once the opening is over.
        if self.brought_back && !self.intro.showing() {
            self.brought_back = false;
            self.toast(
                "Kislap closed without warning last time. This is your circuit as it was then: save it to keep it.",
                theme::GOLD,
            );
        }
        if self.clock - self.kept_at < KEPT_EVERY {
            return;
        }
        self.kept_at = self.clock;
        if self.dirty && !self.doc.parts.is_empty() {
            let circuit = self.doc.to_json();
            let as_number = egui::util::hash(&circuit).max(1);
            if as_number != self.kept_as && crate::kept::keep(&folder, own, &circuit) {
                self.kept_as = as_number;
            }
        } else if self.kept_as != 0 {
            crate::kept::forget(&folder, own);
            self.kept_as = 0;
        }
    }

    /// The graphics card is to be tried again at the next start: it was set aside when a
    /// start with it died (`kept.rs`).
    pub(crate) fn try_card_again(&mut self) {
        if let Some(folder) = &self.beside {
            crate::kept::try_card_again(folder);
        }
        self.card_aside = false;
        self.toast("Kislap tries the graphics card again the next time it is started.", theme::GOLD);
    }

    /// The thread that runs the circuit is gone: something in the circuit broke it, which
    /// is a fault of Kislap's and not of the circuit. Another takes its place and is given
    /// the circuit again. A circuit that breaks that one too, within a few seconds, is not
    /// given a third time: the thread is left without it until the circuit is changed, or
    /// started by hand. Either way it is said, where the circuit simply stood still before.
    fn mend_sim(&mut self) {
        let again = self.sim_fell.is_some_and(|fell| self.clock - fell < BREAKS_AGAIN);
        // A thread that could not even be started is not asked for sixty times a second.
        if again && self.sim_left_empty {
            return;
        }
        self.sim = LiveSim::after(self.generation);
        self.sim.send(Command::EspOutside(self.esp_outside()));
        self.sim.send(Command::Speed(self.doc.speed));
        self.sim_fell = Some(self.clock);
        self.last_error = None;
        if again {
            self.sim_left_empty = true;
            self.running = false;
            self.trouble("The simulation broke down again. It is left stopped: change the circuit, or press Space to try it once more.");
        } else {
            self.sim_left_empty = false;
            self.sim.send(Command::Run(self.running));
            self.trouble("The simulation broke down and was started again. That is a fault in Kislap, not in your circuit.");
            self.rebuild(false);
        }
    }

    /// Reads the newest results and turns them into what is drawn: pin voltages, moving dots,
    /// temperatures, and parts that did not survive.
    fn sync_sim(&mut self, dt: f32) {
        if !self.sim.alive() {
            self.mend_sim();
        }
        let snap = self.sim.snapshot();
        if snap.error != self.last_error {
            if let Some(error) = &snap.error {
                self.trouble(&format!("The simulation stopped: {error}."));
            }
            self.last_error = snap.error.clone();
        }
        let current = snap.generation == self.generation && !snap.nodes.is_empty();
        if !current {
            self.snap = snap;
            return;
        }

        let devices = snap.pin_charge.len();
        let continuous = self.prev_generation == snap.generation
            && self.prev_charge.len() == devices
            && snap.time >= self.prev_time;
        let dt_sim = if continuous {
            snap.time - self.prev_time
        } else {
            0.0
        };
        let advanced = dt_sim > 0.0;
        let prev_charge = &self.prev_charge;
        // Mean current into a pin since the last frame: what a moving-coil meter would show.
        let average = |device: usize, pin: usize| -> f64 {
            if advanced {
                (snap.pin_charge[device][pin] - prev_charge[device][pin]) / dt_sim
            } else {
                snap.pin_current[device][pin]
            }
        };

        // And the mean voltage of a node since the last frame, which is what a voltmeter
        // shows. As a node is at the end of a frame it may be anywhere, and not by chance:
        // the solver has most to do just after something switches, so that is where the
        // end of a frame most often finds a circuit that switches fast.
        let prev_flux = &self.prev_flux;
        let mean_volts = |node: usize| -> f64 {
            match (snap.node_flux.get(node), prev_flux.get(node)) {
                (Some(now), Some(before)) if advanced && prev_flux.len() == snap.node_flux.len() => (now[0] - before[0]) / dt_sim,
                _ => snap.nodes.get(node).copied().unwrap_or(0.0),
            }
        };

        let segments = self.netlist.segments.len();
        if advanced || self.seg_current.len() != segments {
            self.seg_current = self
                .netlist
                .segment_currents(&average)
                .into_iter()
                .map(|amps| amps as f32)
                .collect();
        }
        self.seg_phase.resize(segments, 0.0);
        if advanced {
            for (phase, &amps) in self.seg_phase.iter_mut().zip(&self.seg_current) {
                *phase = (*phase + dot_speed(amps) * dt).rem_euclid(1000.0 * DOT_SPACING);
            }
        }

        let peak = snap
            .nodes
            .iter()
            .fold(0.0f32, |peak, volts| peak.max(volts.abs() as f32))
            .max(1.0);
        let ease = |seconds: f32| 1.0 - (-dt / seconds).exp();
        // What a part has stood, and how warm it has got, is counted on the clock of the circuit
        // and not on that of the window: in seconds the circuit has got through, at the pace it
        // is watched at. A circuit that is paused, or that the computer cannot keep up with,
        // stands nothing meanwhile. Until 0.1.19 these counted the frames of the window, and a
        // part ended after half a second of a circuit that had not lived a tenth of one.
        let lived = if advanced { ((dt_sim / self.doc.speed.max(1e-12)) as f32).min(LIVED_AT_MOST) } else { 0.0 };
        let warm = |seconds: f32| 1.0 - (-lived / seconds).exp();
        self.volt_scale = if peak > self.volt_scale {
            peak
        } else {
            self.volt_scale + (peak - self.volt_scale) * ease(1.5)
        };

        // A board is not one device of the solver: what it shows comes from its chip.
        for (link, view) in self.netlist.boards.iter().zip(&snap.boards) {
            let live = &mut self.states.entry(link.part).or_default().live;
            live.pins[..20].copy_from_slice(&view.drives);
            let lit = if view.drives[13] == 3 { 1.0 } else { 0.0 };
            live.glow += (lit - live.glow) * ease(0.03);
            // The light that says it has power is dark when it has too little.
            live.unit[crate::symbols::BOARD_LOW] = f32::from(u8::from(!view.supply.powered));
        }
        // Nor is a board of the ESP32 family: what each pin does, and its light, in the
        // colour a sketch has given it when it takes one.
        for (link, view) in self.netlist.esps.iter().zip(&snap.esps) {
            let live = &mut self.states.entry(link.part).or_default().live;
            for (slot, drive) in live.pins.iter_mut().zip(&view.drives) {
                *slot = *drive;
            }
            live.glow += (view.lit.clamp(0.0, 1.5) - live.glow) * ease(0.03);
            let colour = if link.board.pixel.is_some() {
                let most = f32::from(view.colour.iter().copied().max().unwrap_or(0)).max(1.0);
                [f32::from(view.colour[0]) / most, f32::from(view.colour[1]) / most, f32::from(view.colour[2]) / most]
            } else {
                link.board.light_colour()
            };
            live.unit[..3].copy_from_slice(&colour);
            // Its two buttons, as they are held: BOOT, and the one that resets it.
            live.unit[3] = f32::from(u8::from(view.buttons[0]));
            live.unit[4] = f32::from(u8::from(view.buttons[1]));
            live.unit[crate::symbols::BOARD_LOW] = f32::from(u8::from(!view.supply.powered));
        }
        // Nor is a chip, or a programmer. What a programmer has written into a chip is kept
        // with the circuit, so that it is still there when the circuit is opened again.
        let mut written: Vec<(PartId, std::sync::Arc<crate::live::ChipImage>)> = Vec::new();
        for (link, view) in self.netlist.chips.iter().zip(&snap.chips) {
            let live = &mut self.states.entry(link.part).or_default().live;
            for (slot, drive) in live.pins.iter_mut().zip(&view.drives) {
                *slot = *drive;
            }
            let busy = view.job.as_ref().is_some_and(|job| job.done.is_none());
            live.glow += (f32::from(u8::from(busy)) - live.glow) * ease(0.05);
            if let Some(image) = &view.image {
                let seen = self.chip_images.get(&link.part);
                if !seen.is_some_and(|seen| std::sync::Arc::ptr_eq(seen, image)) {
                    written.push((link.part, image.clone()));
                }
            }
        }
        for (id, image) in written {
            if let Some(part) = self.doc.part_mut(id) {
                let changed = match &mut part.kind {
                    PartKind::Tiny { flash, fuses, .. } => {
                        let changed = *flash != image.hex || *fuses != image.fuses;
                        *flash = image.hex.clone();
                        *fuses = image.fuses;
                        changed
                    }
                    PartKind::Pic { flash, .. } => {
                        let changed = *flash != image.hex;
                        *flash = image.hex.clone();
                        changed
                    }
                    _ => false,
                };
                if changed {
                    self.dirty = true;
                }
            }
            self.chip_images.insert(id, image);
        }
        // The buzzers: what each sounds like goes to the speakers and to its picture.
        let mut tones: Vec<(f32, f32)> = Vec::new();
        // Leaving, the circuit falls silent with everything else.
        let sounding = self.running && !self.covered() && !self.outro.showing();
        for (id, tone) in self.buzzers.iter().zip(&snap.tones) {
            let live = &mut self.states.entry(*id).or_default().live;
            let level = if sounding { tone.level } else { 0.0 };
            live.loud += (level - live.loud) * ease(0.04);
            live.pitch = tone.hertz;
            tones.push((tone.hertz, level));
        }
        // What a speed controller says through its motor: each a sound, and when.
        let mut beeps: Vec<(Sound, f64)> = Vec::new();

        let mut burns: Vec<(PartId, String)> = Vec::new();
        // How warm it is round the parts, and the parts the solver is to be told of again
        // because they have warmed or cooled: each with its device and how warm it is.
        let room = self.doc.room();
        let mut warmed: Vec<(PartId, usize, f64)> = Vec::new();
        for part in &self.doc.parts {
            let Some(&device) = self.netlist.part_device.get(&part.id) else {
                continue;
            };
            if device >= devices {
                continue;
            }
            if let Some(Some(value)) = snap.states.get(device) {
                self.carry.insert(part.id, *value);
            }
            let nodes = &self.netlist.circuit.devices[device].nodes;
            let state = self.states.entry(part.id).or_default();
            let live = &mut state.live;
            for (pin, &node) in nodes.iter().enumerate() {
                live.volts[pin] = snap.nodes.get(node).copied().unwrap_or(0.0) as f32;
                live.amps[pin] = snap.pin_current[device][pin] as f32;
            }
            let heat = if advanced {
                (snap.heat_energy[device] - self.prev_energy[device]) / dt_sim
            } else {
                snap.heat_power[device]
            };
            live.watts += (heat as f32 - live.watts) * ease(0.25);

            let mut destroyed: Option<String> = None;
            if let Some(thermal) = part.kind.thermal() {
                // The temperature the part settles at with this power. It is eased in over
                // about a second of real time whatever the speed of the simulation, so that
                // the effect of a change shows at once.
                let target = room + live.watts as f64 * thermal.kelvin_per_watt;
                live.temp += (target as f32 - live.temp) * warm(0.9);
                // Overworked by the warmest it has lately been: a part that is switched
                // on and off about its rating is overworked all the while, and its
                // warning does not come and go with every turn.
                live.stressed = f64::from(live.temp.max(state.warmest)) > thermal.rated_c;
                if live.temp as f64 > thermal.fail_c && !part.burnt {
                    state.overheat += lived;
                    if state.overheat > 0.45 {
                        destroyed = Some(match part.kind {
                            PartKind::Led { .. } => format!(
                                "{} through an LED made for 20 mA. It needs a series resistor.",
                                format_si(average(device, 0).abs(), "A")
                            ),
                            PartKind::Resistor { watts, .. } => format!(
                                "{} in a {} resistor.",
                                format_si(live.watts as f64, "W"),
                                format_si(watts, "W")
                            ),
                            _ => format!(
                                "{} as heat, about {:.0} °C.",
                                format_si(live.watts as f64, "W"),
                                live.temp
                            ),
                        });
                    }
                } else {
                    state.overheat = (state.overheat - lived).max(0.0);
                }
            } else {
                live.temp = room as f32;
                live.stressed = false;
            }

            // A part that drifts as it warms: the solver is told of it again when it has
            // warmed or cooled by half a kelvin since it was last told.
            if self.doc.heat && !part.burnt && part.kind.drifts() && (live.temp - state.told_at).abs() >= 0.5 {
                state.told_at = live.temp;
                warmed.push((part.id, device, f64::from(live.temp)));
            }

            // A transistor ends at once when more is put across it than it stands: the
            // kick of a coil that is switched off without a diode does that.
            let stands = match &part.kind {
                PartKind::Npn { part: number } => Some((crate::library::transistor(number, true).volts, "collector and its emitter")),
                PartKind::Pnp { part: number } => Some((crate::library::transistor(number, false).volts, "collector and its emitter")),
                PartKind::Nmos { part: number } => Some((crate::library::mosfet(number, true).volts, "drain and its source")),
                PartKind::Pmos { part: number } => Some((crate::library::mosfet(number, false).volts, "drain and its source")),
                _ => None,
            };
            if let (Some((rated, legs)), false) = (stands, part.burnt) {
                let peak = f64::from(snap.spans.get(device).copied().unwrap_or(0.0));
                if peak > 1.2 * rated {
                    destroyed = Some(format!(
                        "{} between its {legs}, and it stands {}. If it switches a coil, a relay or a motor, that was the kick of the coil as it was switched off: a diode across the coil, its bar towards the plus, prevents it.",
                        format_si(peak, "V"),
                        format_si(rated, "V")
                    ));
                }
            }

            match part.kind {
                PartKind::Led { .. } => {
                    let amps = average(device, 0).max(0.0);
                    let target = if part.burnt {
                        0.0
                    } else {
                        ((amps / 0.02) as f32).powf(0.55).min(1.6)
                    };
                    live.glow += (target - live.glow) * ease(0.05);
                }
                PartKind::Switch { closed } => {
                    live.lever += (closed as u8 as f32 - live.lever) * ease(0.05);
                }
                PartKind::PushButton { pressed } => {
                    live.lever += (pressed as u8 as f32 - live.lever) * ease(0.03);
                }
                PartKind::Voltmeter => {
                    let between = (mean_volts(nodes[0]) - mean_volts(nodes[1])) as f32;
                    live.meter += (between - live.meter) * ease(0.2);
                }
                PartKind::Ammeter => {
                    live.meter += (average(device, 0) as f32 - live.meter) * ease(0.2);
                }
                PartKind::Capacitor {
                    polarized: true,
                    volts,
                    make,
                    ..
                } if !part.burnt => {
                    let across = (live.volts[0] - live.volts[1]) as f64;
                    // How much over its voltage, and how much the wrong way round, its
                    // kind stands: a tantalum next to nothing.
                    let (over, reversed) = make.limits();
                    if across < -reversed || across > over * volts {
                        state.overheat += lived;
                        if state.overheat > 0.8 {
                            let how = if make.end() == crate::doc::CapEnd::Short {
                                " It failed as a short, as a tantalum does: what feeds it now feeds the short."
                            } else {
                                ""
                            };
                            destroyed = Some(if across < 0.0 {
                                format!(
                                    "{} the wrong way round across a polarised capacitor.{how}",
                                    format_si(-across, "V")
                                )
                            } else {
                                format!(
                                    "{} across a capacitor rated for {}.{how}",
                                    format_si(across, "V"),
                                    format_si(volts, "V")
                                )
                            });
                        }
                    } else {
                        state.overheat = (state.overheat - lived).max(0.0);
                    }
                }
                // An op-amp whose supply is the wrong way round ends, as a real one does:
                // nothing in it stands that. Until this was said, an amplifier that was
                // drawn right and fed wrong gave a few millivolts and no word of why.
                PartKind::OpAmp { .. } if !part.burnt => {
                    let supply = f64::from(live.volts[3] - live.volts[4]);
                    if supply < -0.6 {
                        state.wrong_way += lived;
                        if state.wrong_way > 0.5 {
                            destroyed = Some(format!(
                                "Its supply was the wrong way round: the pin marked + stood {} below the pin marked -. Swap what feeds the two, then replace it.",
                                format_si(-supply, "V")
                            ));
                        }
                    } else {
                        state.wrong_way = (state.wrong_way - lived).max(0.0);
                    }
                }
                _ => {}
            }
            if let Some(reason) = destroyed {
                burns.push((part.id, reason));
            }
        }

        // A unit is several devices of the solver: the voltage at each of its legs, the
        // current into each (the sum of what its devices take there), its heat (the sum of
        // theirs), and what it shows of itself from beside the solver.
        let mut clicks = 0;
        let mut told: Vec<(usize, kislap_sim::DeviceKind)> = Vec::new();
        // What a unit is told of itself beside its devices: that its heat has shut it down.
        let mut sets: Vec<(usize, Vec<f64>)> = Vec::new();
        // A part that goes on and off in less of the watcher's time than can be followed:
        // a round of it takes so long in the time of the circuit, s, and nothing where it
        // does not go round.
        let speed = self.doc.speed;
        let quick = |round: f32| round > 0.0 && f64::from(round) < TOO_QUICK * speed;
        for (place, (link, shown)) in self.netlist.units.iter().zip(&snap.units).enumerate() {
            let Some(part) = self.doc.parts.iter().find(|part| part.id == link.part) else {
                continue;
            };
            if link.devices.iter().any(|device| *device >= devices) {
                continue;
            }
            self.unit_was.insert(link.part, *shown);
            let state = self.states.entry(link.part).or_default();
            let live = &mut state.live;
            for (pin, &node) in link.nodes.iter().enumerate().take(symbols::LEGS) {
                live.volts[pin] = snap.nodes.get(node).copied().unwrap_or(0.0) as f32;
                live.amps[pin] = link.attached[pin].iter().map(|&(device, leg)| average(device, leg)).sum::<f64>() as f32;
            }
            // What the air is to a propeller is a device too, and no heat of the motor.
            let unheated = link.def.unheated();
            let heat: f64 = link
                .devices
                .iter()
                .enumerate()
                .filter(|(place, _)| !unheated.contains(place))
                .map(|(_, &device)| {
                    if advanced {
                        (snap.heat_energy[device] - self.prev_energy[device]) / dt_sim
                    } else {
                        snap.heat_power[device]
                    }
                })
                .sum();
            let heat = heat + link.def.heat_beside(shown);
            live.watts += (heat as f32 - live.watts) * ease(0.25);
            let before = live.unit;
            live.unit = *shown;

            let mut destroyed: Option<String> = None;
            if let Some(thermal) = link.def.thermal() {
                let target = room + live.watts as f64 * thermal.kelvin_per_watt;
                live.temp += (target as f32 - live.temp) * warm(link.def.warms_in());
                live.stressed = f64::from(live.temp.max(state.warmest)) > thermal.rated_c;
                if live.temp as f64 > thermal.fail_c && !part.burnt {
                    state.overheat += lived;
                    if state.overheat > 0.45 {
                        destroyed = Some(format!("{} as heat, about {:.0} °C.", format_si(live.watts as f64, "W"), live.temp));
                    }
                } else if !matches!(link.def.model, crate::units::Model::Lamp { .. } | crate::units::Model::Fuse { .. }) {
                    // A lamp and a fuse count for themselves, below, what their wire stands.
                    // What a chip stands at its supply is counted apart (`wrong_way`):
                    // counted in this, it was taken off here as fast as it was put on, and
                    // a 555 fed the wrong way round stayed whole for ever.
                    state.overheat = (state.overheat - lived).max(0.0);
                }
            } else {
                live.temp = room as f32;
                live.stressed = false;
            }

            use crate::units::Model;
            match link.def.model {
                Model::Regulator { most, negative, .. } => {
                    // Too much at its input ends it. Too much heat does not: it shuts
                    // itself down, cools, and starts again, for as long as it is asked to.
                    let sign = if negative { -1.0 } else { 1.0 };
                    let input = sign * f64::from(live.volts[crate::units::REG_IN] - live.volts[crate::units::REG_REF]);
                    // And so does an input that is the wrong way round: what is inside it
                    // conducts where it should block. It said "Nothing at its input" to
                    // that, and stayed whole.
                    if (input > most || input < -0.6) && !part.burnt {
                        state.wrong_way += lived;
                        if state.wrong_way > 0.5 {
                            destroyed = Some(if input < 0.0 {
                                "Its input was connected the wrong way round.".to_owned()
                            } else {
                                format!("{} at the input of a regulator that stands {}.", format_si(sign * input, "V"), format_si(sign * most, "V"))
                            });
                        }
                    } else {
                        state.wrong_way = (state.wrong_way - lived).max(0.0);
                    }
                    let hot = live.temp > SHUTS_AT;
                    let cool = live.temp < STARTS_AGAIN_AT;
                    let change = (hot && !state.shut) || (cool && state.shut) || (state.shut && state.shut_told != self.generation);
                    if change {
                        if cool {
                            state.shut = false;
                        } else {
                            state.shut = true;
                            state.shut_told = self.generation;
                        }
                        if let (Some(&device), Some(model)) = (link.devices.first(), crate::units::regulator_model(&link.def.model)) {
                            let limit = if state.shut { 1e-4 } else { model.limit };
                            told.push((device, kislap_sim::DeviceKind::Regulator(kislap_sim::RegModel { limit, ..model })));
                        }
                    }
                    // Its panel and its picture say that it has shut down.
                    live.unit[7] = f32::from(u8::from(state.shut));
                }
                Model::Relay { .. } | Model::RelayBoard { .. } => {
                    live.lever += (shown[0] - live.lever) * ease(0.02);
                    // The click of its armature arriving, either way.
                    if (before[0] - shown[0]).abs() > 0.25 && shown[0] != 0.5 && advanced {
                        clicks += 1;
                    }
                }
                Model::Lamp { volts, .. } => {
                    // As bright as it is on average: on the mains its light of the moment,
                    // looked at sixty times a second, is a shimmer that no lamp has.
                    live.glow += (shown[crate::units::LAMP_LIGHT] - live.glow) * ease(0.05);
                    if shown[1] > 1.7 && !part.burnt {
                        state.overheat += lived;
                        if state.overheat > 0.6 {
                            let across = f64::from(live.volts[0] - live.volts[1]).abs();
                            destroyed = Some(format!(
                                "{} across a lamp made for {}: its filament has gone.",
                                format_si(across, "V"),
                                format_si(volts, "V")
                            ));
                        }
                    } else {
                        state.overheat = (state.overheat - lived).max(0.0);
                    }
                }
                Model::Fuse { amps, slow } => {
                    // What heats its wire is the current squared: from its heat, the
                    // current a meter for alternating current would read.
                    let through = (f64::from(live.watts).max(0.0) / link.def.fuse_ohms()).sqrt();
                    let ratio = through / amps;
                    if ratio > if slow { 1.5 } else { 1.25 } && !part.burnt {
                        state.overheat += lived * (ratio * ratio - 1.0) as f32;
                        if state.overheat > if slow { 2.5 } else { 0.5 } {
                            destroyed = Some(format!(
                                "{} through a fuse for {}. That is what it is there for: find what drew so much before you fit another.",
                                format_si(through, "A"),
                                format_si(amps, "A")
                            ));
                        }
                    } else {
                        state.overheat = (state.overheat - lived).max(0.0);
                    }
                }
                Model::Timer { most, .. } | Model::Comparator { most, .. } => {
                    let (up, down) = match link.def.model {
                        Model::Timer { .. } => (crate::units::TIMER_VCC, crate::units::TIMER_GND),
                        _ => (3, 4),
                    };
                    let supply = f64::from(live.volts[up] - live.volts[down]);
                    if (supply > most * 1.12 || supply < -0.6) && !part.burnt {
                        state.wrong_way += lived;
                        if state.wrong_way > 0.5 {
                            destroyed = Some(if supply < 0.0 {
                                "Its supply was connected the wrong way round.".to_owned()
                            } else {
                                format!("{} on a chip made for {} at the most.", format_si(supply, "V"), format_si(most, "V"))
                            });
                        }
                    } else {
                        state.wrong_way = (state.wrong_way - lived).max(0.0);
                    }
                    if let Model::Timer { .. } = link.def.model {
                        // Too quick to follow, it is as bright as it is high of the time.
                        let quick = quick(shown[crate::units::TIMER_ROUND]);
                        live.unit[crate::units::TIMER_QUICK] = f32::from(u8::from(quick));
                        let lit = if quick { shown[crate::units::TIMER_SHARE] } else { shown[0] };
                        live.glow += (lit - live.glow) * ease(0.03);
                    }
                }
                Model::Scr { .. } | Model::Triac { .. } | Model::Diac { .. } => {
                    // Fired again and again, faster than can be followed, it is as bright as
                    // it is on of the time; a DIAC, which is on for a moment only, is
                    // half lit while it goes on breaking over.
                    let quick = quick(shown[crate::units::LATCH_ROUND]);
                    live.unit[crate::units::LATCH_QUICK] = f32::from(u8::from(quick));
                    let lit = match (quick, &link.def.model) {
                        (true, Model::Diac { .. }) => 0.5,
                        (true, _) => shown[crate::units::LATCH_SHARE],
                        (false, _) => shown[0],
                    };
                    live.glow += (lit - live.glow) * ease(0.03);
                }
                Model::Motion { .. } => {
                    // The small light that says it has power; and more at VCC than the
                    // regulator of its board stands ends it.
                    live.glow += (shown[0] - live.glow) * ease(0.05);
                    let supply = f64::from(live.volts[crate::units::MOTION_VCC] - live.volts[crate::units::MOTION_GND]);
                    if supply > 6.5 && !part.burnt {
                        state.wrong_way += lived;
                        if state.wrong_way > 0.5 {
                            destroyed = Some(format!("{} at the VCC of a sensor whose regulator stands 6 V.", format_si(supply, "V")));
                        }
                    } else {
                        state.wrong_way = (state.wrong_way - lived).max(0.0);
                    }
                }
                Model::Driver { chip } => {
                    let (spec, at) = (chip.spec(), chip.pins());
                    // The small light of its board, on while its logic is awake.
                    live.glow += (shown[crate::units::DRIVER_AWAKE] - live.glow) * ease(0.05);
                    // More than it stands at the supply of its motors ends it, and so
                    // does that supply the wrong way round.
                    let supply = f64::from(live.volts[at.motors] - live.volts[at.ground]);
                    if (supply > spec.ends || supply < -0.6) && !part.burnt {
                        state.wrong_way += lived;
                        if state.wrong_way > 0.5 {
                            destroyed = Some(if supply < 0.0 {
                                "Its supply was connected the wrong way round.".to_owned()
                            } else {
                                format!("{} at a driver that stands {}.", format_si(supply, "V"), format_si(spec.ends, "V"))
                            });
                        }
                    } else {
                        state.wrong_way = (state.wrong_way - lived).max(0.0);
                    }
                    // Too much heat does not end it: it lets its motors go, cools, and
                    // drives them again, for as long as it is asked to.
                    let hot = live.temp > SHUTS_AT;
                    let cool = live.temp < STARTS_AGAIN_AT;
                    let change = (hot && !state.shut) || (cool && state.shut) || (state.shut && state.shut_told != self.generation);
                    if change {
                        if cool {
                            state.shut = false;
                        } else {
                            state.shut = true;
                            state.shut_told = self.generation;
                        }
                        sets.push((place, vec![f64::from(u8::from(state.shut))]));
                    }
                    live.unit[crate::units::DRIVER_HOT] = f32::from(u8::from(state.shut));
                }
                Model::Servo { most, .. } => {
                    // More than it stands between V+ and GND ends it, and so does its
                    // supply the wrong way round.
                    let supply = f64::from(live.volts[crate::units::SERVO_PLUS] - live.volts[crate::units::SERVO_GND]);
                    if (supply > most || supply < -0.6) && !part.burnt {
                        state.wrong_way += lived;
                        if state.wrong_way > 0.5 {
                            destroyed = Some(if supply < 0.0 {
                                "Its supply was connected the wrong way round.".to_owned()
                            } else {
                                format!("{} on a servo made for {} at the most.", format_si(supply, "V"), format_si(most / 1.2, "V"))
                            });
                        }
                    } else {
                        state.wrong_way = (state.wrong_way - lived).max(0.0);
                    }
                }
                Model::Esc { .. } => {
                    use crate::units::{BRUSHLESS_WIRED, ESC_ARMED, ESC_ARMS, ESC_CELLS, ESC_DOES, ESC_HOT, ESC_MINUS, ESC_MOTOR, ESC_NO_PULSES, ESC_OFF, ESC_PLUS, ESC_WAKES};
                    let spec = link.def.esc();
                    // Its small light, on while its chip runs.
                    live.glow += (f32::from(u8::from(shown[ESC_DOES] != ESC_OFF)) - live.glow) * ease(0.05);
                    // More than it stands at its battery wires ends it. A battery the
                    // wrong way round ends it at once: nothing in it stands against that.
                    let supply = f64::from(live.volts[ESC_PLUS] - live.volts[ESC_MINUS]);
                    if (supply > spec.ends || supply < -0.6) && !part.burnt {
                        state.wrong_way += lived * if supply < 0.0 { 4.0 } else { 1.0 };
                        if state.wrong_way > 0.5 {
                            destroyed = Some(if supply < 0.0 {
                                "Its battery was connected the wrong way round.".to_owned()
                            } else {
                                format!("{} at a speed controller that stands {}.", format_si(supply, "V"), format_si(spec.ends, "V"))
                            });
                        }
                    } else {
                        state.wrong_way = (state.wrong_way - lived).max(0.0);
                    }
                    // Too much heat does not end it: it lets its motor go, cools, and
                    // drives it again.
                    let hot = live.temp > SHUTS_AT;
                    let cool = live.temp < STARTS_AGAIN_AT;
                    let change = (hot && !state.shut) || (cool && state.shut) || (state.shut && state.shut_told != self.generation);
                    if change {
                        if cool {
                            state.shut = false;
                        } else {
                            state.shut = true;
                            state.shut_told = self.generation;
                        }
                        sets.push((place, vec![f64::from(u8::from(state.shut))]));
                    }
                    live.unit[ESC_HOT] = f32::from(u8::from(state.shut));
                    // What it says, it says through the windings of its motor: three
                    // notes when it wakes, a beep for each cell it counted, and a long
                    // one when it is armed.
                    if advanced && shown[ESC_MOTOR] == BRUSHLESS_WIRED && before[ESC_DOES] != shown[ESC_DOES] {
                        if shown[ESC_DOES] == ESC_WAKES && before[ESC_DOES] == ESC_OFF {
                            beeps.push((Sound::EscWakes, 0.0));
                        } else if shown[ESC_DOES] == ESC_NO_PULSES && before[ESC_DOES] == ESC_WAKES {
                            for cell in 0..shown[ESC_CELLS] as usize {
                                beeps.push((Sound::EscBeep, 0.22 * cell as f64));
                            }
                        } else if shown[ESC_DOES] == ESC_ARMED && before[ESC_DOES] == ESC_ARMS {
                            beeps.push((Sound::EscArmed, 0.0));
                        }
                    }
                }
                Model::Radio { chip } => {
                    use crate::units::{RADIO_GND, RADIO_VCC};
                    // More than its sheet allows at its supply ends it, and so does a
                    // supply the wrong way round.
                    let spec = chip.spec();
                    let supply = f64::from(live.volts[RADIO_VCC] - live.volts[RADIO_GND]);
                    if (supply > spec.ends || supply < -0.6) && !part.burnt {
                        state.wrong_way += dt * if supply < 0.0 { 4.0 } else { 1.0 };
                        if state.wrong_way > 0.5 {
                            destroyed = Some(if supply < 0.0 {
                                "Its supply was connected the wrong way round.".to_owned()
                            } else {
                                format!("{} at the supply of a radio that is made for {} at the most. It takes 3.3 V.", format_si(supply, "V"), format_si(spec.most, "V"))
                            });
                        }
                    } else {
                        state.wrong_way = (state.wrong_way - dt).max(0.0);
                    }
                }
                Model::Brushless { pairs, .. } => {
                    use crate::units::{BRUSHLESS_NOW, BRUSHLESS_PROPELLER};
                    // What it sounds like: its propeller beating the air twice a turn, or
                    // without one the whine of its windings being switched.
                    let turns = shown[BRUSHLESS_NOW].abs() / 60.0;
                    let bare = shown[BRUSHLESS_PROPELLER] < 0.5;
                    let hertz = if bare { turns * pairs as f32 } else { 2.0 * turns };
                    let level = if !sounding || part.burnt {
                        0.0
                    } else if bare {
                        0.18 * (turns / 150.0).min(1.0)
                    } else {
                        0.75 * (turns / 150.0).powf(1.5).min(1.0)
                    };
                    tones.push((hertz, level));
                }
                _ => {}
            }
            if let Some(reason) = destroyed {
                burns.push((part.id, reason));
            }
        }
        self.audio.hum(&tones);
        for (device, kind) in told {
            self.sim.send(Command::Update { device, kind });
        }
        // The parts that have warmed or cooled, as they are now.
        for (id, device, warm) in warmed {
            let Some(part) = self.doc.part(id) else {
                continue;
            };
            let Some(kind) = part.kind.device_at(id, part.burnt, self.doc.as_bought, Some(warm)) else {
                continue;
            };
            if let Some(entry) = self.netlist.circuit.devices.get_mut(device) {
                entry.kind = kind;
            }
            self.sim.send(Command::Update { device, kind });
        }
        for (unit, set) in sets {
            self.sim.send(Command::UnitSet { unit, set });
        }
        if clicks > 0 && self.running && !self.covered() {
            self.sound(Sound::Switch);
        }
        if sounding {
            for (sound, after) in beeps {
                self.audio.play_in(sound, after, 1.0);
            }
        }
        // The warmest each part has lately been, for what speaks of the circuit as a whole.
        let clock = self.clock;
        for state in self.states.values_mut() {
            state.follow_warmth(clock, dt);
        }
        // What is read off each part, as a meter reads it: as it is in this instant where
        // that can be followed, its mean or its RMS where the circuit is somewhere else
        // in every frame.
        let running = self.running && snap.running;
        for (id, state) in &mut self.states {
            let live = &mut state.live;
            let listened = self.clips.get(id).and_then(|clips| {
                let across = snap.gauges.get(clips.first)?;
                let through = snap.gauges.get(clips.first + 1)?;
                let mut legs = Vec::with_capacity(clips.legs.len());
                for (node, pins) in &clips.legs {
                    let into = |each: &dyn Fn(usize, usize) -> Option<f64>| pins.iter().filter_map(|&(device, pin)| each(device, pin)).sum::<f64>();
                    legs.push(crate::reading::Leg {
                        volts: *snap.nodes.get(*node)?,
                        amps: into(&|device, pin| snap.pin_current.get(device)?.get(pin).copied()),
                        flux: *snap.node_flux.get(*node)?,
                        charge: into(&|device, pin| snap.pin_charge.get(device)?.get(pin).copied()),
                    });
                }
                let heat: f64 = clips.devices.iter().filter_map(|&device| snap.heat_energy.get(device)).sum();
                let frame = crate::reading::Frame {
                    clock,
                    time: snap.time,
                    running,
                    across: legs[clips.across.0].volts - legs[clips.across.1].volts,
                    through: legs[0].amps,
                    watts: f64::from(live.watts),
                    sums: [across[0], across[1], through[0], through[1], heat],
                    legs: &legs,
                };
                Some(self.meters.entry(*id).or_default().hears(&frame))
            });
            live.read = listened.unwrap_or_else(|| crate::reading::Read::as_it_is(&live.volts, &live.amps, live.watts));
            // A meter that is a part of the circuit shows the same mean, and stands as
            // still: it is a meter for direct current, as its panel says.
            if live.read.averaged {
                match self.doc.part(*id).map(|part| &part.kind) {
                    Some(PartKind::Voltmeter) => live.meter = live.read.leg_volts[0] - live.read.leg_volts[1],
                    Some(PartKind::Ammeter) => live.meter = live.read.leg_amps[0],
                    _ => {}
                }
            }
        }
        // And what each part is doing, in words, whether or not its panel is open: what
        // it does by turns has to be seen turn by turn. See `doing::Steady`.
        for part in &self.doc.parts {
            match self.states.get(&part.id).filter(|_| !part.burnt) {
                Some(state) => {
                    let now = crate::doing::doing(&part.kind, &state.live, self.audio.on);
                    self.said.entry(part.id).or_default().say(now, clock);
                }
                None => {
                    self.said.remove(&part.id);
                }
            }
        }

        self.prev_generation = snap.generation;
        self.prev_time = snap.time;
        self.prev_charge.clone_from(&snap.pin_charge);
        self.prev_energy.clone_from(&snap.heat_energy);
        self.prev_flux.clone_from(&snap.node_flux);
        self.snap = snap;

        if !burns.is_empty() {
            for (id, reason) in burns {
                let Some(part) = self.doc.part_mut(id) else {
                    continue;
                };
                part.burnt = true;
                let name = part.name.clone();
                let at = (part.pos.x as f32, part.pos.y as f32);
                for puff in 0..12 {
                    self.smoke.push(Smoke {
                        at,
                        born: self.clock + puff as f64 * 0.05,
                        seed: ((puff * 37 + 11) % 17) as f32 / 17.0,
                    });
                }
                self.trouble(&format!("{name} burnt out: {reason}"));
                self.sound(Sound::Burn);
                self.carry.remove(&id);
            }
            self.rebuild(true);
        }
    }

    fn animate_view(&mut self, dt: f32) {
        let target = if self.view_mode == ViewMode::Schematic {
            0.0
        } else {
            1.0
        };
        let step = dt / 0.85;
        if self.view_blend < target {
            self.view_blend = (self.view_blend + step).min(target);
        } else if self.view_blend > target {
            self.view_blend = (self.view_blend - step).max(target);
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let (command, shift) = ctx.input(|input| (input.modifiers.command, input.modifiers.shift));
        let pressed = |key: Key| ctx.input(|input| input.key_pressed(key));
        if command && pressed(Key::Z) {
            if shift {
                self.redo();
            } else {
                self.undo();
            }
        }
        if command && pressed(Key::Y) {
            self.redo();
        }
        if command && pressed(Key::S) {
            self.save(shift);
        }
        if command && pressed(Key::O) {
            self.request(Leaving::Open);
        }
        if command && pressed(Key::N) {
            self.request(Leaving::New);
        }
        if self.workspace == Workspace::Radio {
            return;
        }
        if !ctx.wants_keyboard_input() && !command {
            if pressed(Key::Space) {
                self.set_running(!self.running);
            }
            if pressed(Key::Num1) {
                self.view_mode = ViewMode::Schematic;
            }
            if pressed(Key::Num2) {
                self.view_mode = ViewMode::Bench;
            }
            if pressed(Key::Num3) {
                self.view_mode = ViewMode::Thermal;
            }
        }
        self.canvas_keys(ctx);
    }

    fn top_bar(&mut self, ctx: &egui::Context) {
        let frame = Frame::new()
            .fill(theme::PANEL)
            .inner_margin(Margin::symmetric(12, 8));
        let screen = ctx.screen_rect();
        self.spot(
            "top",
            egui::Rect::from_min_max(screen.min, Pos2::new(screen.right(), screen.top() + 48.0)),
        );
        egui::TopBottomPanel::top("top")
            .exact_height(48.0)
            .show_separator_line(false)
            .frame(frame)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    // The mark and the name, set as the logo has them: the bars as thick as
                    // a fifth of the capital K is tall. The dot is lit while the circuit is
                    // live.
                    // Together they are a button: it opens the window that says what this
                    // is and who made it.
                    let name = ui.painter().layout_no_wrap(
                        "Kislap".to_owned(),
                        theme::heading_bold(23.4),
                        Color32::WHITE,
                    );
                    let (mark, about) = ui.allocate_exact_size(
                        egui::vec2(31.0 + 7.0 + name.size().x, 30.0),
                        Sense::click(),
                    );
                    let over = ui.ctx().animate_bool(about.id, about.hovered());
                    ui.painter().rect_filled(
                        mark.expand2(egui::vec2(7.0, 1.0)),
                        8.0,
                        theme::with_alpha(theme::PANEL_RAISED, over),
                    );
                    let live = self.running && self.snap.error.is_none();
                    let dot = if live {
                        let beat = 0.5 + 0.5 * ((self.clock * 2.4).sin() as f32);
                        theme::with_alpha(theme::GOLD, 0.6 + 0.4 * beat)
                    } else {
                        theme::TEXT_FAINT
                    };
                    // Three-pixel bars sit on whole pixels when their middle is on a half.
                    self.mark_place = Pos2::new(mark.left() + 15.5, mark.center().y.floor() + 0.5);
                    icons::logo(
                        ui.painter(),
                        self.mark_place,
                        27.0,
                        theme::TEXT,
                        dot,
                        self.mark_sent(),
                    );
                    ui.painter().galley(
                        Pos2::new(
                            mark.left() + 38.0,
                            (mark.center().y - 0.5 * name.size().y).round(),
                        ),
                        name,
                        Color32::WHITE,
                    );
                    if about
                        .on_hover_text("About Kislap, and who made it")
                        .clicked()
                    {
                        self.open_about();
                    }
                    ui.add_space(10.0);
                    self.home_button(ui);
                    ui.add_space(4.0);

                    self.file_menu(ui);
                    let examples = ui
                        .menu_button(RichText::new("Examples").font(theme::medium(12.5)), |ui| {
                            self.examples_list(ui);
                        })
                        .response
                        .on_hover_text("Circuits that already work, each with something to try");
                    self.spot("examples", examples.rect);
                    self.practice_menu(ui);
                    self.radio_menu(ui);
                    self.watch_menu(ui);
                    self.apply_menu(ui);
                    if self.home_open {
                        // What works the bench (undo, run, the speed, the views) has
                        // nothing to work while the home page lies over it.
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            self.window_buttons(ui);
                        });
                        return;
                    }
                    ui.add_space(10.0);
                    if icons::button(ui, Icon::Undo, "Undo (Ctrl+Z)", false).clicked() {
                        self.undo();
                    }
                    if icons::button(ui, Icon::Redo, "Redo (Ctrl+Y)", false).clicked() {
                        self.redo();
                    }
                    ui.add_space(10.0);

                    if self.workspace == Workspace::Radio {
                        // The bench has no clock to run: in place of those controls, the
                        // way back.
                        let back = self.back_button(ui);
                        self.spot("back", back.rect);
                        if back.clicked() {
                            self.leave_radio();
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            self.window_buttons(ui);
                            ui.add_space(8.0);
                            // How much the bench shows: the short of it, or everything.
                            ui.spacing_mut().item_spacing.x = 2.0;
                            for (detail, label, tip) in [
                                (true, "Everything", "The figures, the count of decibels, the curve across the band and the formulas as well"),
                                (false, "Simple", "Only what a first look needs: the chart, the parts and the answer"),
                            ] {
                                let chosen = self.bench.detail == detail;
                                let button = egui::Button::new(
                                    RichText::new(label)
                                        .font(theme::medium(12.5))
                                        .color(if chosen { Color32::WHITE } else { theme::TEXT_DIM }),
                                )
                                .fill(if chosen { theme::PANEL_HOVER } else { theme::PANEL });
                                if ui.add(button).on_hover_text(tip).clicked() {
                                    self.bench.detail = detail;
                                }
                            }
                            ui.add_space(10.0);
                            self.bench_views(ui);
                        });
                        return;
                    }
                    self.run_button(ui);
                    if icons::button(ui, Icon::Restart, "Start again from the beginning", false)
                        .clicked()
                    {
                        self.restart();
                    }
                    ui.add_space(4.0);
                    let label = SPEEDS
                        .iter()
                        .find(|(speed, _)| (speed / self.doc.speed - 1.0).abs() < 1e-6)
                        .map(|(_, label)| (*label).to_owned())
                        .unwrap_or_else(|| format!("{}/s", format_si(self.doc.speed, "s")));
                    let mut speed = self.doc.speed;
                    egui::ComboBox::from_id_salt("speed")
                        .width(132.0)
                        .height(320.0)
                        .selected_text(RichText::new(label).font(theme::medium(12.5)))
                        .show_ui(ui, |ui| {
                            for (value, label) in SPEEDS {
                                ui.selectable_value(&mut speed, value, label);
                            }
                        })
                        .response
                        .on_hover_text(
                            "How fast the circuit's time passes. Slow it down to watch a fast \
                             signal happen.",
                        );
                    if speed != self.doc.speed {
                        self.doc.speed = speed;
                        self.sim.send(Command::Speed(speed));
                        self.scope.reset();
                    }
                    ui.add_space(8.0);
                    // The time that has passed in the circuit has a place of its own, as
                    // wide as the longest it is written: what stands to its right may
                    // come up to that place and no further.
                    let (clock, told) = ui.allocate_exact_size(egui::vec2(TIME_WIDE, 28.0), Sense::hover());
                    ui.painter().text(
                        clock.left_center(),
                        egui::Align2::LEFT_CENTER,
                        kislap_sim::format_reading(self.snap.time, "s"),
                        theme::mono(12.0),
                        theme::TEXT_DIM,
                    );
                    told.on_hover_text("Time that has passed in the circuit");

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        self.window_buttons(ui);
                        ui.add_space(6.0);
                        self.view_switch(ui);
                    });
                });
            });
    }

    /// How much of the mark has been keyed in since the window opened, from 0 to 1. It is
    /// sent as Morse, at a speed a good operator keeps, and takes about two thirds of a
    /// second.
    pub(crate) fn mark_sent(&self) -> f32 {
        if self.intro.wanted {
            // The opening has its own, larger mark, which ends by landing here.
            return if self.intro.finished { 1.0 } else { 0.0 };
        }
        (((self.clock - self.opened) - 0.15) / 0.66) as f32
    }

    /// The way back from the radio bench to the circuit.
    fn back_button(&mut self, ui: &mut egui::Ui) -> egui::Response {
        let label = "Back to the circuit";
        let width = icons::labelled_width(ui.painter(), label);
        let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 28.0), Sense::click());
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let press = ui.ctx().animate_bool_with_time(
            response.id.with("press"),
            response.is_pointer_button_down_on(),
            0.08,
        );
        let rect = rect.shrink(press);
        ui.painter().rect_filled(
            rect,
            7.0,
            theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover),
        );
        icons::labelled(ui.painter(), rect, Icon::Left, label, Color32::WHITE);
        response.on_hover_text("Leave the radio bench as it is and go back to the circuit")
    }

    /// Run and pause. The green dot beats while the circuit is live.
    fn run_button(&mut self, ui: &mut egui::Ui) {
        let (rect, response) = ui.allocate_exact_size(egui::vec2(92.0, 28.0), Sense::click());
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let press = ui.ctx().animate_bool_with_time(
            response.id.with("press"),
            response.is_pointer_button_down_on(),
            0.08,
        );
        let rect = rect.shrink(press);
        let painter = ui.painter();
        painter.rect_filled(
            rect,
            7.0,
            theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover),
        );
        icons::paint(
            painter,
            egui::Rect::from_center_size(
                rect.left_center() + egui::vec2(17.0, 0.0),
                egui::vec2(13.0, 13.0),
            ),
            if self.running { Icon::Pause } else { Icon::Play },
            Color32::WHITE,
        );
        painter.text(
            rect.left_center() + egui::vec2(30.0, 0.0),
            egui::Align2::LEFT_CENTER,
            if self.running { "Live" } else { "Paused" },
            theme::medium(12.5),
            Color32::WHITE,
        );
        let dot = rect.right_center() - egui::vec2(12.0, 0.0);
        if self.running && self.snap.error.is_none() {
            let beat = 0.5 + 0.5 * ((self.clock * 2.4).sin() as f32);
            painter.circle_filled(dot, 3.0, theme::with_alpha(theme::GREEN, 0.45 + 0.55 * beat));
        } else {
            painter.circle_stroke(dot, 3.0, Stroke::new(1.2, theme::TEXT_FAINT));
        }
        if response
            .on_hover_text("Run or pause the circuit (Space)")
            .clicked()
        {
            self.set_running(!self.running);
        }
    }

    /// The three views. The lighter patch slides to the one that is showing. In a window
    /// too narrow for three names beside everything else in the bar, only the view that
    /// is showing keeps its name, and in one narrower still none does: the signs are told
    /// apart without, and each says what it is when the pointer rests on it.
    fn view_switch(&mut self, ui: &mut egui::Ui) {
        let items = [
            (ViewMode::Schematic, Icon::Schematic, "Schematic", "The circuit as a drawing (1)"),
            (ViewMode::Bench, Icon::Bench, "3D", "The circuit as real parts on a board (2)"),
            (ViewMode::Thermal, Icon::Thermal, "Thermal", "Where the heat is (3)"),
        ];
        let chosen = items
            .iter()
            .position(|(mode, ..)| *mode == self.view_mode)
            .unwrap_or(0);
        let named: Vec<f32> = items
            .iter()
            .map(|(_, _, label, _)| icons::labelled_width(ui.painter(), label))
            .collect();
        // What is left of the bar, in a layout that fills it from the right.
        let room = ui.available_width() - 6.0;
        let only_chosen: Vec<f32> = named
            .iter()
            .enumerate()
            .map(|(index, width)| if index == chosen { *width } else { SIGN_WIDE })
            .collect();
        let (widths, names) = if named.iter().sum::<f32>() <= room {
            (named, [true; 3])
        } else if only_chosen.iter().sum::<f32>() <= room {
            let mut names = [false; 3];
            names[chosen] = true;
            (only_chosen, names)
        } else {
            (vec![SIGN_WIDE; 3], [false; 3])
        };
        let total: f32 = widths.iter().sum::<f32>() + 6.0;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(total, 32.0), Sense::hover());
        ui.painter().rect_filled(rect, 9.0, theme::CANVAS);
        self.spot("views", rect);

        let mut left = rect.left() + 3.0;
        let mut segments = Vec::new();
        for width in &widths {
            segments.push(egui::Rect::from_min_size(
                Pos2::new(left, rect.top() + 3.0),
                egui::vec2(*width, 26.0),
            ));
            left += width;
        }
        let id = ui.id().with("view switch");
        let x = ui
            .ctx()
            .animate_value_with_time(id.with("x"), segments[chosen].left(), 0.16);
        let width = ui
            .ctx()
            .animate_value_with_time(id.with("w"), segments[chosen].width(), 0.16);
        ui.painter().rect_filled(
            egui::Rect::from_min_size(Pos2::new(x, rect.top() + 3.0), egui::vec2(width, 26.0)),
            7.0,
            theme::PANEL_HOVER,
        );
        for (index, ((mode, icon, label, tip), segment)) in items.iter().zip(&segments).enumerate() {
            let response = ui
                .interact(*segment, id.with(index), Sense::click())
                .on_hover_text(*tip);
            let lit = ui
                .ctx()
                .animate_bool(id.with(("lit", index)), index == chosen || response.hovered());
            let color = theme::mix(theme::TEXT_DIM, Color32::WHITE, lit);
            if names[index] {
                icons::labelled(ui.painter(), *segment, *icon, label, color);
            } else {
                icons::paint(
                    ui.painter(),
                    egui::Rect::from_center_size(segment.center(), egui::vec2(14.0, 14.0)),
                    *icon,
                    color,
                );
            }
            if response.clicked() {
                self.view_mode = *mode;
            }
        }
    }

    /// The three tools, side by side in one recess. The lighter patch slides to the one in
    /// use.
    fn tool_switch(&mut self, ui: &mut egui::Ui) {
        let items = [
            (Tool::Select, Icon::Select, "Select", "Select parts and move them (V)"),
            (Tool::Wire, Icon::Wire, "Wire", "Connect parts with wires (W)"),
            (Tool::Probe, Icon::Probe, "Probe", "Watch a wire's voltage on the scope (P)"),
        ];
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 34.0), Sense::hover());
        ui.painter().rect_filled(rect, 9.0, theme::CANVAS);
        let inner = rect.shrink(3.0);
        let width = inner.width() / items.len() as f32;
        let segment = |index: usize| {
            egui::Rect::from_min_size(
                Pos2::new(inner.left() + width * index as f32, inner.top()),
                egui::vec2(width, inner.height()),
            )
        };
        let id = ui.id().with("tool switch");
        let chosen = items.iter().position(|(tool, ..)| *tool == self.editor.tool);
        // While a part is being placed none of the three is in use, and the patch fades out.
        let shown = ui.ctx().animate_bool(id.with("shown"), chosen.is_some());
        let target = segment(chosen.unwrap_or(self.last_tool_slot)).left();
        if let Some(chosen) = chosen {
            self.last_tool_slot = chosen;
        }
        let x = ui.ctx().animate_value_with_time(id.with("x"), target, 0.16);
        ui.painter().rect_filled(
            egui::Rect::from_min_size(Pos2::new(x, inner.top()), egui::vec2(width, inner.height())),
            7.0,
            theme::with_alpha(theme::PANEL_HOVER, shown),
        );
        for (index, (tool, icon, label, tip)) in items.into_iter().enumerate() {
            let area = segment(index);
            let response = ui
                .interact(area, id.with(index), Sense::click())
                .on_hover_text(tip);
            let lit = ui.ctx().animate_bool(
                id.with(("lit", index)),
                chosen == Some(index) || response.hovered(),
            );
            let color = theme::mix(theme::TEXT_DIM, Color32::WHITE, lit);
            icons::labelled(ui.painter(), area, icon, label, color);
            if response.clicked() {
                self.editor.wire_from = None;
                self.editor.tool = tool;
            }
        }
    }

    fn palette(&mut self, ctx: &egui::Context) {
        let frame = Frame::new().fill(theme::PANEL).inner_margin(Margin {
            left: 8,
            right: 2,
            top: 4,
            bottom: 4,
        });
        let panel = egui::SidePanel::left("palette")
            .exact_width(216.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(frame)
            .show(ctx, |ui| {
                // Everything is 200 wide; the 6 to its right is the gutter of the scroll bar.
                let column = 200.0;
                ui.scope(|ui| {
                    ui.set_max_width(column);
                    self.palette_head(ui);
                });
                self.palette_parts(ui, column);
            });
        self.spot("palette", panel.response.rect);
    }

    /// The top of the parts panel: the tools, what they act on, and the search box.
    fn palette_head(&mut self, ui: &mut egui::Ui) {
        self.tool_switch(ui);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if icons::button(ui, Icon::Rotate, "Rotate what is selected (R)", false).clicked() {
                self.rotate_selection();
            }
            if icons::button(ui, Icon::Mirror, "Mirror what is selected (X)", false).clicked() {
                self.mirror_selection();
            }
            if icons::button(ui, Icon::Delete, "Delete what is selected (Del)", false).clicked() {
                self.delete_selection();
            }
            if icons::button(ui, Icon::Fit, "Show the whole circuit (F)", false).clicked() {
                self.editor.fitted = false;
            }
            if icons::button(ui, Icon::Labels, "Show or hide names and values", self.show_labels)
                .clicked()
            {
                self.show_labels = !self.show_labels;
            }
        });
        ui.add_space(4.0);
        let field = ui.add(
            egui::TextEdit::singleline(&mut self.search)
                .hint_text("Search parts")
                .desired_width(f32::INFINITY)
                .margin(egui::Margin {
                    left: 30,
                    right: 10,
                    top: 6,
                    bottom: 6,
                }),
        );
        // The rectangle reported is that of the text; the icon goes in the margin to its
        // left.
        icons::paint(
            ui.painter(),
            egui::Rect::from_center_size(
                field.rect.left_center() - egui::vec2(15.0, 0.0),
                egui::vec2(13.0, 13.0),
            ),
            Icon::Search,
            if field.has_focus() {
                theme::TEXT
            } else {
                theme::TEXT_FAINT
            },
        );
        ui.add_space(2.0);
    }

    /// The parts, by group, in a list that scrolls.
    fn palette_parts(&mut self, ui: &mut egui::Ui, column: f32) {
        let wanted = self.search.trim().to_lowercase();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                scroll::inside(ui);
                ui.set_max_width(column);
                let mut found = false;
                // Every tile there is, whoever sits here. Those that are the club's carry
                // a lock for somebody who is not signed in: a press on one leads to the
                // page where a member signs in.
                let mut groups: Vec<_> = catalog()
                    .into_iter()
                    .map(|(category, tiles)| {
                        let tiles: Vec<_> = tiles
                            .into_iter()
                            .map(|(kind, name)| {
                                let locked = !crate::edition::has_tile(&kind, name);
                                (kind, name, locked)
                            })
                            .collect();
                        (category, tiles)
                    })
                    .collect();
                let by_number: Vec<_> = library_matches(&wanted)
                    .into_iter()
                    .map(|(kind, name)| {
                        let locked = !crate::edition::has_part(&kind);
                        (kind, name, locked)
                    })
                    .collect();
                if !by_number.is_empty() {
                    groups.insert(0, ("By part number", by_number));
                }
                let mut club_only = None;
                for (category, kinds) in groups {
                    let kinds: Vec<_> = kinds
                        .into_iter()
                        .filter(|(kind, label, _)| {
                            wanted.is_empty()
                                || category == "By part number"
                                || label.to_lowercase().contains(&wanted)
                                || kind.title().to_lowercase().contains(&wanted)
                        })
                        .collect();
                    if kinds.is_empty() {
                        continue;
                    }
                    found = true;
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(category)
                            .font(theme::medium(12.0))
                            .color(theme::TEXT_DIM),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                        for (kind, label, locked) in kinds {
                            let selected = self.editor.tool == Tool::Place(kind.clone());
                            let tile = part_tile(ui, &kind, label, selected, locked);
                            self.spot(&format!("tile:{label}"), tile.rect);
                            if tile.clicked() && locked {
                                club_only = Some(label);
                            } else if tile.clicked() {
                                self.editor.place_rot = kind.default_rot();
                                self.editor.place_flip = false;
                                self.editor.wire_from = None;
                                // What was chosen is let go: the panel turns to the part
                                // that is about to be put down, and its lessons.
                                self.editor.sel_parts.clear();
                                self.editor.sel_wires.clear();
                                self.editor.tool = Tool::Place(kind);
                                if self.view_mode != ViewMode::Schematic {
                                    self.view_mode = ViewMode::Schematic;
                                }
                            }
                        }
                    });
                }
                if !found {
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new("No part by that name.")
                            .font(theme::body(12.5))
                            .color(theme::TEXT_DIM),
                    );
                }
                ui.add_space(8.0);
                if let Some(label) = club_only {
                    self.club_only(&format!("The part \"{label}\""));
                }
            });
    }

    /// What to do next, in a sentence, with the keys drawn as keys.
    fn hint(&self) -> Vec<Hint> {
        use Hint::{Key, Say};
        if self.workspace == Workspace::Radio {
            return self.radio_hint();
        }
        if self.view_mode != ViewMode::Schematic {
            return vec![Say(
                "Drag to turn the board, right-drag to move it, scroll to zoom. Click a switch to throw it.",
            )];
        }
        if self.dark {
            return vec![Say(
                "The circuit is switched off while the problem is worked out, as yours will be until you answer.",
            )];
        }
        if self.covered() {
            return vec![
                Say("Work the answer out on paper and type it in on the right."),
                Key("Enter"),
                Say("checks it against the circuit."),
            ];
        }
        if self.doc.parts.is_empty() && self.editor.tool == Tool::Select {
            return vec![Say("Pick a part on the left to begin, or open an example.")];
        }
        match &self.editor.tool {
            Tool::Select if !self.editor.sel_parts.is_empty() => vec![
                Say("Drag to move it."),
                Key("R"),
                Say("rotates,"),
                Key("X"),
                Say("mirrors,"),
                Key("Ctrl+D"),
                Say("makes another,"),
                Key("Del"),
                Say("removes it."),
            ],
            Tool::Select => vec![
                Say("Click a part to see what it is doing, or a pin to start a wire."),
                Key("Space"),
                Say("pauses."),
            ],
            Tool::Wire if self.editor.wire_from.is_some() => vec![
                Say("Click to turn a corner, click a pin or a wire to finish."),
                Key("Esc"),
                Say("stops."),
            ],
            Tool::Wire => vec![Say("Click a pin or a wire to start from.")],
            Tool::Probe => vec![Say(
                "Click a wire to watch its voltage on the scope. Click it again to take the probe away.",
            )],
            Tool::Place(_) => vec![
                Say("Click on the canvas to place it."),
                Key("R"),
                Say("rotates,"),
                Key("Esc"),
                Say("stops."),
            ],
        }
    }

    fn status_bar(&mut self, ctx: &egui::Context) {
        let frame = Frame::new()
            .fill(theme::PANEL)
            .inner_margin(Margin::symmetric(12, 5));
        let screen = ctx.screen_rect();
        self.spot(
            "status",
            egui::Rect::from_min_max(Pos2::new(screen.left(), screen.bottom() - 30.0), screen.max),
        );
        egui::TopBottomPanel::bottom("status")
            .exact_height(30.0)
            .show_separator_line(false)
            .frame(frame)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let (bulb, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), Sense::hover());
                    icons::paint(ui.painter(), bulb, Icon::Hint, theme::TEXT_DIM);
                    for piece in self.hint() {
                        match piece {
                            Hint::Say(words) => {
                                ui.label(
                                    RichText::new(words)
                                        .font(theme::body(12.5))
                                        .color(theme::TEXT_DIM),
                                );
                            }
                            Hint::Key(key) => icons::keycap(ui, key),
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // Nothing is being stepped through on the radio bench: it is
                        // worked out anew whenever something on it changes.
                        if self.workspace != Workspace::Radio {
                            let text = if let Some(error) = &self.snap.error {
                                RichText::new(error.clone()).color(theme::RED)
                            } else if self.running {
                                // As wide whatever it counts, "2.23 k" or "987": it is set
                                // against the right edge, and all of it would move otherwise.
                                RichText::new(format!(
                                    "{:>6} steps/s",
                                    kislap_sim::format_reading(self.snap.steps_per_second, "").trim()
                                ))
                                .color(theme::TEXT_FAINT)
                            } else {
                                RichText::new("paused").color(theme::TEXT_DIM)
                            };
                            ui.label(text.font(theme::mono(11.0))).on_hover_text(format!(
                                "How many steps the solver takes each second.\nIt reaches {:.0} % of the speed asked for.\nGraphics: {}",
                                100.0 * self.snap.achieved_speed / self.doc.speed.max(1e-12),
                                self.graphics
                            ));
                        }
                        // Drawn by the processor: it works, but whoever wonders why it is
                        // slow is told, and what may mend it.
                        if self.software {
                            let why = if self.card_aside { format!("{NO_CARD_WHY}\n{CARD_ASIDE_WHY}") } else { NO_CARD_WHY.to_owned() };
                            ui.label(RichText::new(NO_CARD).font(theme::body(11.5)).color(theme::GOLD)).on_hover_text(why);
                        }
                    });
                });
            });
    }
}

/// A piece of the hint at the bottom: words, or a key to press.
pub(crate) enum Hint {
    Say(&'static str),
    Key(&'static str),
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        theme::PANEL.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.rest_while_put_away(ctx);
        // A film counts its own time; everything else goes by the clock on the wall.
        self.clock = self
            .film_time()
            .unwrap_or_else(|| self.started.elapsed().as_secs_f64());
        self.film_tick();
        if self.opened > self.clock {
            self.opened = self.clock;
        }
        if self.fill_screen {
            self.fill_screen = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
        }
        let dt = ctx.input(|input| input.stable_dt).min(0.1);
        self.frame_ms += (ctx.input(|input| input.unstable_dt) * 1000.0 - self.frame_ms) * 0.05;
        if let Some(seconds) = frame.info().cpu_usage {
            self.work_ms += (seconds * 1000.0 - self.work_ms) * 0.05;
        }
        self.frame += 1;
        self.keep_tick();
        self.audit_tick(ctx);
        self.club_tick();
        self.tour_tick();
        self.lab_tick();
        self.sync_sim(dt);
        self.animate_view(dt);
        // While a window is up over the work, or the opening plays, the keys are its own:
        // Escape closes it and does nothing to the circuit behind.
        let covered = self.about_open
            || self.club.open
            || self.home_open
            || self.pending.is_some()
            || self.intro.showing()
            || self.outro.showing()
            || self.watch_open
            || self.apply_open
            || self.writing();
        if !covered {
            self.response_keys(ctx);
            self.shortcuts(ctx);
        }
        self.frame_events(ctx);
        self.practice_tick();
        if self.view_mode != self.last_view {
            self.last_view = self.view_mode;
            self.sound(Sound::Whoosh);
        }

        self.top_bar(ctx);
        self.status_bar(ctx);
        if self.workspace == Workspace::Radio {
            self.radio_ui(ctx);
        } else {
            self.circuit_ui(ctx);
        }
        // The windows of the bench are not drawn over the home page: they are there
        // again when it is put away.
        if self.workspace != Workspace::Radio && !self.home_open {
            self.ide_ui(ctx);
            self.broker_ui(ctx);
            self.response_ui(ctx);
        }
        self.home_page(ctx);
        if self.about_open {
            self.about_ui(ctx);
        }
        self.club_ui(ctx);
        if !self.home_open {
            self.antenna_ui(ctx);
        }
        self.watch_page(ctx);
        self.apply_page(ctx);
        self.tour_ui(ctx);
        self.pending_ui(ctx);
        self.intro_ui(ctx);
        self.outro_ui(ctx);
        self.film_cards(ctx);
        // The presentation: Kisla goes when it is over; and its camera, when everything
        // it looks at has been drawn.
        self.show_afterwards(ctx);
        self.show_camera(ctx);

        // Keep drawing while something moves; otherwise wait for input and save the battery.
        let moving = (self.running && self.snap.error.is_none() && !self.doc.parts.is_empty())
            || !self.smoke.is_empty()
            || !self.toasts.is_empty()
            || (self.view_blend > 0.0 && self.view_blend < 1.0)
            || self.view3d.is_animating()
            || self.editor.is_animating(self.clock)
            || self.clock - self.panel_changed < 0.2
            || self.clock - self.opened < 1.0
            || (self.about_open && self.clock - self.about_opened < 3.0)
            // The home page is alive for as long as it shows: its circuit runs, and
            // Kisla does not stand still.
            || (self.home_open && !self.watch_open && !self.apply_open)
            || (self.club.open && (self.clock - self.club.opened < 0.3 || self.club.asking()))
            || (self.pending.is_some() && self.clock - self.pending_since < 0.3)
            || self.intro.showing()
            // On the radio bench the power is always on its way.
            || self.workspace == Workspace::Radio
            || self.tour.is_some()
            || self.tour_wanted.is_some();
        if moving {
            ctx.request_repaint();
        }

        // Pictures that a script asked for arrive a frame or two later.
        let pictures: Vec<_> = ctx.input(|input| {
            input
                .events
                .iter()
                .filter_map(|event| match event {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
                .collect()
        });
        if self.film.is_some() {
            self.film_frame(ctx, &pictures);
        }
        for picture in pictures {
            if self.film.is_some() {
                break;
            }
            let Some(path) = self.script.shots.pop_front() else {
                continue;
            };
            let result = image::save_buffer(
                &path,
                picture.as_raw(),
                picture.width() as u32,
                picture.height() as u32,
                image::ColorType::Rgba8,
            );
            if let Err(error) = result {
                eprintln!("could not save {}: {error}", path.display());
            }
        }
        if self.script.is_active() || self.quit_requested {
            ctx.request_repaint();
        }
        if self.quit_requested && self.script.shots.is_empty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn on_exit(&mut self) {
        // The radio bench is kept as it was left, for the next time.
        if self.workspace == Workspace::Radio {
            self.keep_bench();
        }
        // Left in the ordinary way: the circuit was saved, or let go on purpose, and the
        // copy that was kept against a fault goes with it.
        if let Some(folder) = &self.beside {
            crate::kept::forget(folder, std::process::id());
            crate::kept::start_is_over(folder, std::process::id());
        }
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        // A film counts its own time, and has no use for the real mouse at all.
        if let Some(time) = self.film_time() {
            raw_input.time = Some(time);
            raw_input.predicted_dt = (1.0 / crate::film::FPS) as f32;
            raw_input.events.retain(|event| {
                !matches!(
                    event,
                    egui::Event::PointerMoved(_)
                        | egui::Event::MouseMoved(_)
                        | egui::Event::PointerButton { .. }
                        | egui::Event::PointerGone
                        | egui::Event::MouseWheel { .. }
                        | egui::Event::Touch { .. }
                        | egui::Event::Zoom(_)
                        | egui::Event::Key { .. }
                        | egui::Event::Text(_)
                )
            });
        }
        // A lesson that is playing has keys of its own, and keeps the real mouse off the work.
        self.tour_input(raw_input);
        let lesson = self
            .tour
            .as_ref()
            .is_some_and(|player| player.script.is_active());
        if !self.script.is_active() && !lesson {
            return;
        }
        // A script is its own mouse: where the real one happens to be must not change what
        // it finds, nor show up in a picture.
        raw_input.events.retain(|event| {
            !matches!(
                event,
                egui::Event::PointerMoved(_)
                    | egui::Event::MouseMoved(_)
                    | egui::Event::PointerButton { .. }
                    | egui::Event::PointerGone
                    | egui::Event::MouseWheel { .. }
                    | egui::Event::Touch { .. }
                    | egui::Event::Zoom(_)
            )
        });
        // A run that a script works from its start has the keyboard to itself as well.
        // Its window comes up while somebody works at the computer, and a key of
        // theirs that lands in it must change nothing: F fits the view anew, R turns
        // what is selected, Delete takes it away (LEARNED 159).
        if self.scripted && self.script.is_active() {
            raw_input.events.retain(|event| {
                !matches!(
                    event,
                    egui::Event::Key { .. }
                        | egui::Event::Text(_)
                        | egui::Event::Copy
                        | egui::Event::Cut
                        | egui::Event::Paste(_)
                        | egui::Event::Ime(_)
                )
            });
            raw_input.modifiers = egui::Modifiers::NONE;
        }
        let now = self
            .film_time()
            .unwrap_or_else(|| self.started.elapsed().as_secs_f64());
        // The hands of the lesson first, then those of the script.
        if let Some(mut script) = self
            .tour
            .as_mut()
            .map(|player| std::mem::take(&mut player.script))
        {
            let action = script.next(now, |place| self.place_on_screen(place));
            if let Some(player) = self.tour.as_mut() {
                player.script = script;
            }
            if let Some(action) = action {
                self.act(ctx, raw_input, action);
            }
        }
        let mut script = std::mem::take(&mut self.script);
        let action = script.next(now, |place| self.place_on_screen(place));
        self.script = script;
        if let Some(action) = action {
            self.act(ctx, raw_input, action);
        }
    }
}

impl App {
    /// Where a place named by a script is on the screen, once it is there.
    pub(crate) fn place_on_screen(&self, place: &Place) -> Option<Pos2> {
        match place {
            Place::Screen(x, y) => Some(Pos2::new(*x, *y)),
            Place::Grid(x, y) => self
                .editor
                .fitted
                .then(|| self.editor.view.to_screen(*x, *y)),
            Place::Part(name) => {
                if self.view_blend < 0.999 {
                    return None;
                }
                // `U1:boot`, `U1:rst`: one of the two buttons of a board of the ESP32 family.
                if let Some((name, button)) = name.split_once(':') {
                    let part = self.doc.parts.iter().find(|part| part.name == name)?;
                    let (button, _) = crate::esp::Button::of_words(&format!("{button}:down"))?;
                    return self.bench_button_place(part, button);
                }
                let part = self.doc.parts.iter().find(|part| &part.name == name)?;
                self.view3d
                    .project(part.pos.x as f32, 0.8, part.pos.y as f32)
            }
            Place::Spot(name) => {
                let (_, rect, _, in_sight) = self.spots.iter().find(|(other, _, seen, _)| other == name && seen + 1 >= self.frame)?;
                if *in_sight {
                    // What is still on its way into sight is pressed when it has come to
                    // rest: a press takes a few frames, and would land beside it.
                    let still = self.spots_still.iter().find(|(other, _)| other == name).is_none_or(|(_, since)| since + 2 <= self.frame);
                    still.then(|| rect.center())
                } else {
                    // It is there, and scrolled out of sight: its panel is asked to bring
                    // it into view, and it is pressed once it has.
                    *self.spot_wanted.borrow_mut() = Some(name.clone());
                    None
                }
            }
        }
    }

    /// Notes where a named place of the interface is in this frame, for a script or a
    /// lesson to find it.
    pub(crate) fn spot(&mut self, name: &str, rect: egui::Rect) {
        self.note_spot(name, rect, true);
    }

    /// The same for a place inside something that scrolls: it may be drawn and yet be out
    /// of sight. When a script or a lesson wants to press it, it is brought into view.
    pub(crate) fn spot_in(&mut self, ui: &egui::Ui, name: &str, rect: egui::Rect) {
        let in_sight = ui.clip_rect().contains_rect(rect);
        let wanted = self.spot_wanted.borrow().as_deref() == Some(name);
        if wanted {
            if in_sight {
                *self.spot_wanted.borrow_mut() = None;
            } else {
                ui.scroll_to_rect(rect.expand(40.0), Some(egui::Align::Center));
            }
        }
        self.note_spot(name, rect, in_sight);
    }

    fn note_spot(&mut self, name: &str, rect: egui::Rect, in_sight: bool) {
        let frame = self.frame;
        let moved = match self.spots.iter_mut().find(|(other, ..)| other == name) {
            Some(entry) => {
                let moved = entry.2 + 1 < frame || (entry.1.min - rect.min).length() > 0.5;
                entry.1 = rect;
                entry.2 = frame;
                entry.3 = in_sight;
                moved
            }
            None => {
                self.spots.push((name.to_owned(), rect, frame, in_sight));
                true
            }
        };
        if moved {
            match self.spots_still.iter_mut().find(|(other, _)| other == name) {
                Some(entry) => entry.1 = frame,
                None => self.spots_still.push((name.to_owned(), frame)),
            }
        }
    }

    /// Where a named place is for a light to be put on it: nowhere while it is scrolled
    /// out of sight, and then its panel is asked to bring it into view.
    pub(crate) fn spot_seen(&self, name: &str) -> Option<egui::Rect> {
        let (_, rect, _, in_sight) = self.spots.iter().find(|(other, _, seen, _)| other == name && seen + 1 >= self.frame)?;
        if !in_sight {
            *self.spot_wanted.borrow_mut() = Some(name.to_owned());
            return None;
        }
        Some(*rect)
    }

    /// Every named place that was on the screen in the last frame or this one.
    #[cfg(test)]
    pub(crate) fn spots_now(&self) -> Vec<(String, egui::Rect)> {
        self.spots.iter().filter(|(_, _, seen, _)| seen + 1 >= self.frame).map(|(name, rect, ..)| (name.clone(), *rect)).collect()
    }

    /// Where a named place is, if it was on the screen in the last frame or this one.
    pub(crate) fn spot_rect(&self, name: &str) -> Option<egui::Rect> {
        self.spots
            .iter()
            .find(|(other, _, seen, _)| other == name && seen + 1 >= self.frame)
            .map(|(_, rect, ..)| *rect)
    }

    /// Does what a script or a lesson asks for.
    fn act(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput, action: Action) {
        match action {
            Action::Events(events) => {
                // A real keyboard reports held modifier keys with every frame, not only with
                // the key event; the shortcuts look there.
                for event in &events {
                    if let egui::Event::Key {
                        modifiers,
                        pressed: true,
                        ..
                    } = event
                    {
                        raw_input.modifiers = *modifiers;
                    }
                }
                // Where it presses is where the thing is in the application: under the
                // camera of the presentation that is seen somewhere else in the window.
                let events = events.into_iter().map(|event| match event {
                    egui::Event::PointerMoved(at) => egui::Event::PointerMoved(self.show_seen_at(at)),
                    egui::Event::PointerButton { pos, button, pressed, modifiers } => egui::Event::PointerButton {
                        pos: self.show_seen_at(pos),
                        button,
                        pressed,
                        modifiers,
                    },
                    other => other,
                });
                raw_input.events.extend(events);
            }
            // The script makes events of these itself, in `Script::next`: none comes here.
            Action::Wait(_) | Action::Go(..) | Action::Press(..) | Action::Button(..) | Action::Sweep(..) => {}
            Action::Pick(title) => {
                let kind = catalog()
                    .into_iter()
                    .flat_map(|(_, kinds)| kinds)
                    .find(|(kind, label)| {
                        label.eq_ignore_ascii_case(&title) || kind.title().eq_ignore_ascii_case(&title)
                    })
                    .map(|(kind, _)| kind)
                    // Or by its number, as the search box finds it: `pick 7812`, `pick BC547B`.
                    .or_else(|| crate::units::find(&title).map(|def| PartKind::unit(def.number)))
                    .or_else(|| {
                        library_matches(&title.to_lowercase())
                            .into_iter()
                            .find(|(_, label)| label.eq_ignore_ascii_case(&title))
                            .map(|(kind, _)| kind)
                    });
                match kind {
                    Some(kind) => {
                        self.editor.place_rot = kind.default_rot();
                        self.editor.place_flip = false;
                        self.editor.wire_from = None;
                        self.editor.sel_parts.clear();
                        self.editor.sel_wires.clear();
                        self.editor.tool = Tool::Place(kind);
                    }
                    None => eprintln!("script: no part called `{title}`"),
                }
            }
            Action::View(name) if name == "radio" => {
                self.home_open = false;
                self.open_radio(None);
            }
            Action::View(name) if name == "about" => self.open_about(),
            Action::View(name) if name == "broker" => self.open_broker(),
            Action::View(name) if name == "response" => self.open_response(),
            Action::View(name) if name == "home" => self.open_home(),
            Action::View(name) if name == "club" => self.open_club(None),
            Action::View(name) => {
                self.leave_radio();
                self.home_open = false;
                self.view_mode = match name.as_str() {
                    "3d" | "bench" => ViewMode::Bench,
                    "thermal" => ViewMode::Thermal,
                    _ => ViewMode::Schematic,
                };
            }
            Action::Select(name) => {
                self.editor.sel_wires.clear();
                self.editor.sel_parts = self
                    .doc
                    .parts
                    .iter()
                    .filter(|part| part.name == name)
                    .map(|part| part.id)
                    .collect();
            }
            Action::Set(name, value) => self.apply_set(&name, &value),
            Action::Redraw => self.bench.replay(self.clock),
            Action::Detail(on) => self.bench.detail = on,
            Action::Bench(key, value) => self.bench.ask(&key, &value, self.clock),
            Action::Antenna(key, value) => self.antenna_ask(&key, &value),
            Action::Show(key, value) => self.show_ask(&key, &value),
            Action::Example(id) => match examples::EXAMPLES.iter().position(|example| example.id == id) {
                // A circuit of the club, asked for where nobody is signed in: as in the
                // menu, the page where a member signs in opens instead.
                Some(index) if !crate::edition::has_example(&id) => self.load_example(index),
                Some(index) => {
                    // The circuit is what is seen then: a page that lies over it is closed.
                    self.leave_radio();
                    self.apply_open = false;
                    self.about_open = false;
                    self.club.open = false;
                    self.watch_open = false;
                    self.ide = None;
                    self.load_example(index);
                }
                None => eprintln!("script: no example called `{id}`"),
            },
            Action::TourStep(step) => self.tour_step(step),
            Action::Opening(moment) => self.intro.held = moment,
            Action::Closing(moment) => self.outro.held = moment,
            Action::Cover(on) => {
                if self.dark && !on {
                    self.sound(Sound::Place);
                }
                self.dark = on;
            }
            Action::Practice(id) => {
                if let Some(index) = crate::practice::PROBLEMS.iter().position(|problem| problem.id == id) {
                    self.dark = false;
                    self.load_practice(index);
                }
            }
            Action::Shot(path) => {
                self.script.shots.push_back(path);
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
            Action::Dump(path) => {
                let state = serde_json::to_string_pretty(&self.dump()).unwrap_or_default();
                if let Err(error) = std::fs::write(&path, state) {
                    eprintln!("could not save {}: {error}", path.display());
                }
            }
            Action::Save(path) => {
                // As File > Save as does, without the dialog.
                let path = std::env::current_dir().map_or(path.clone(), |folder| folder.join(&path));
                // A footprint is what the window of the board antenna saves.
                if path.extension().is_some_and(|ending| ending == "kicad_mod") {
                    if self.antenna.is_none() {
                        self.antenna = Some(crate::pcbant::Ask::default());
                    }
                    self.save_footprint(&path);
                } else if !self.save_to(path.clone()) {
                    eprintln!("could not save {}", path.display());
                }
            }
            Action::Open(path) => {
                let path = std::env::current_dir().map_or(path.clone(), |folder| folder.join(&path));
                self.open_path(path);
            }
            Action::Leave => self.begin_closing(),
            Action::Quit => self.quit_requested = true,
        }
    }
}

impl App {
    /// The bench of circuits: the parts on the left, the part in hand on the right, the
    /// scope below and the canvas between them.
    fn circuit_ui(&mut self, ctx: &egui::Context) {
        self.palette(ctx);
        let side = Frame::new().fill(theme::PANEL).inner_margin(Margin {
            left: 14,
            right: 4,
            top: 6,
            bottom: 6,
        });
        let inspector = egui::SidePanel::right("inspector")
            .exact_width(300.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(side)
            .show(ctx, |ui| {
                // Kisla's room stays at the head of the panel; what the panel says is under
                // it, and goes under it when it is scrolled.
                self.lab_ui(ui);
                let under = ui.available_rect_before_wrap();
                // The part of the panel a lesson wants to light is brought into sight.
                let wanted = self.spot_wanted.borrow().clone();
                ui.ctx()
                    .data_mut(|data| data.insert_temp(egui::Id::new("part of the panel wanted"), wanted.unwrap_or_default()));
                self.inspector_ui(ui);
                for (name, place, in_sight) in crate::inspector::parts_noted(ui.ctx()) {
                    // Whether it is in sight is for the panel to say, by its one rule: a
                    // part that is wanted and not in sight is brought there by the panel,
                    // so nothing may be asked here that the panel does not ask.
                    let seen = in_sight && under.contains_rect(place.intersect(under));
                    if seen && self.spot_wanted.borrow().as_deref() == Some(name) {
                        *self.spot_wanted.borrow_mut() = None;
                    }
                    self.note_spot(name, place.intersect(under.expand2(egui::vec2(12.0, 0.0))), seen);
                }
                crate::mascot::shade_under(ui, under);
            });
        let scope = egui::TopBottomPanel::bottom("scope")
            .exact_height(214.0)
            .show_separator_line(false)
            .frame(
                Frame::new()
                    .fill(theme::PANEL)
                    .inner_margin(Margin::symmetric(8, 6)),
            )
            .show(ctx, |ui| self.scope_ui(ui));
        let canvas = egui::CentralPanel::default()
            .frame(Frame::new().fill(theme::CANVAS))
            .show(ctx, |ui| self.canvas_ui(ui));
        // Where the parts of the bench are, for a lesson to put its light on.
        for (name, rect) in [
            ("inspector", inspector.response.rect),
            ("scope", scope.response.rect),
            ("canvas", canvas.response.rect),
        ] {
            self.spot(name, rect);
        }
    }

    /// The state of the circuit and of the simulation, for a script to save and a test to read.
    fn dump(&self) -> serde_json::Value {
        // What the simulation holds, whether or not it is being shown.
        let live = self.sim_live();
        let parts: Vec<serde_json::Value> = self
            .doc
            .parts
            .iter()
            .map(|part| {
                let state = self.states.get(&part.id).filter(|_| live);
                let pins = part.kind.pins().len();
                serde_json::json!({
                    "name": part.name,
                    "kind": part.kind.title(),
                    "value": part.kind.value_text(),
                    "x": part.pos.x,
                    "y": part.pos.y,
                    "rot": part.rot,
                    "flip": part.flip,
                    "burnt": part.burnt,
                    "chip": part.chip.map(|chip| chip.name()),
                    "selected": self.editor.sel_parts.contains(&part.id),
                    "volts": state.map(|state| state.live.volts[..pins.min(symbols::LEGS)].to_vec()),
                    "amps": state.map(|state| state.live.amps[..pins.min(symbols::LEGS)].to_vec()),
                    "unit": state.filter(|_| part.kind.unit_def().is_some()).map(|state| state.live.unit.to_vec()),
                    "watts": state.map(|state| state.live.watts),
                    "temp": state.map(|state| state.live.temp),
                    "glow": state.map(|state| state.live.glow),
                    "meter": state.map(|state| state.live.meter),
                    // What its panel shows of it, as a meter reads it: across it, into
                    // it and its heat, and whether those are what it is in this instant
                    // ("now"), its mean or its RMS.
                    "read": state.map(|state| {
                        let read = &state.live.read;
                        let how = |how: crate::reading::How| match how {
                            crate::reading::How::Now => "now",
                            crate::reading::How::Mean => "mean",
                            crate::reading::How::Rms => "rms",
                        };
                        serde_json::json!({
                            "volts": read.volts,
                            "amps": read.amps,
                            "watts": read.watts,
                            "how": [how(read.volts_how), how(read.amps_how)],
                            "averaged": read.averaged,
                        })
                    }),
                    "loud": state.map(|state| state.live.loud),
                    "pitch": state.map(|state| state.live.pitch),
                })
            })
            .collect();
        let wires: Vec<[i32; 4]> = self
            .doc
            .wires
            .iter()
            .map(|wire| [wire.a.x, wire.a.y, wire.b.x, wire.b.y])
            .collect();
        // Every board: what its program has done, and how much of each display is lit.
        let boards: Vec<serde_json::Value> = self
            .netlist
            .boards
            .iter()
            .zip(&self.snap.boards)
            .filter(|_| live)
            .map(|(link, view)| {
                let ground = self.snap.nodes.get(link.nodes[crate::doc::BOARD_GND]).copied().unwrap_or(0.0);
                let volts: Vec<f64> = link
                    .nodes
                    .iter()
                    .map(|&node| self.snap.nodes.get(node).copied().unwrap_or(0.0) - ground)
                    .collect();
                serde_json::json!({
                    "name": self.doc.part(link.part).map(|part| part.name.clone()),
                    "sketch": self.doc.part(link.part).map(|part| part.kind.value_text()),
                    "seconds": view.seconds,
                    "fault": view.fault,
                    "drives": view.drives.to_vec(),
                    "volts": volts,
                    "serial": view.serial,
                    "held": view.held,
                    "supply": supply_json(&view.supply),
                    "upload": view.upload.as_ref().map(|job| serde_json::json!({
                        "log": job.log,
                        "phase": job.phase,
                        "progress": job.progress,
                        "done": job.done,
                    })),
                    "displays": view.pictures.iter().map(|(picture, on)| serde_json::json!({
                        "on": on,
                        "lit": picture.iter().map(|byte| byte.count_ones()).sum::<u32>(),
                    })).collect::<Vec<_>>(),
                })
            })
            .collect();
        // Every other chip and every programmer.
        let chips: Vec<serde_json::Value> = self
            .netlist
            .chips
            .iter()
            .zip(&self.snap.chips)
            .filter(|_| live)
            .map(|(link, view)| {
                serde_json::json!({
                    "name": self.doc.part(link.part).map(|part| part.name.clone()),
                    "kind": self.doc.part(link.part).map(|part| part.kind.title()),
                    "state": format!("{:?}", view.state),
                    "seconds": view.seconds,
                    "hertz": view.hertz,
                    "fault": view.fault,
                    "drives": view.drives,
                    "serial": view.serial,
                    "holds": view.image.as_ref().map(|image| serde_json::json!({
                        "bytes": image.hex.as_ref().map_or(0, String::len),
                        "fuses": image.fuses,
                    })),
                    "found": view.found.map(|(id, config)| serde_json::json!({ "id": id, "config": config })),
                    "job": view.job.as_ref().map(|job| serde_json::json!({
                        "log": job.log,
                        "phase": job.phase,
                        "progress": job.progress,
                        "done": job.done,
                    })),
                    "trouble": view.trouble.map(|trouble| format!("{trouble:?}")),
                })
            })
            .collect();
        let tones: Vec<serde_json::Value> = self
            .buzzers
            .iter()
            .zip(&self.snap.tones)
            .filter(|_| live)
            .map(|(id, tone)| {
                serde_json::json!({
                    "name": self.doc.part(*id).map(|part| part.name.clone()),
                    "hertz": tone.hertz,
                    "level": tone.level,
                })
            })
            .collect();
        let esps: Vec<serde_json::Value> = self
            .netlist
            .esps
            .iter()
            .zip(&self.snap.esps)
            .filter(|_| live)
            .map(|(link, view)| {
                let ground = link.board.special(crate::esp::PGND).and_then(|pin| self.snap.nodes.get(link.nodes[pin])).copied().unwrap_or(0.0);
                let volts: Vec<f64> = link.nodes.iter().map(|&node| self.snap.nodes.get(node).copied().unwrap_or(0.0) - ground).collect();
                serde_json::json!({
                    "name": self.doc.part(link.part).map(|part| part.name.clone()),
                    "board": link.board.id,
                    "sketch": self.doc.part(link.part).map(|part| part.kind.value_text()),
                    "state": format!("{:?}", view.state),
                    "seconds": view.seconds,
                    "crashes": view.crashes,
                    "last_crash": view.last_crash,
                    "drives": view.drives,
                    "volts": volts,
                    // Which net each of its pins is on: pins with one number are joined.
                    "nets": link.nets,
                    "serial": view.serial,
                    "lit": view.lit,
                    "colour": view.colour,
                    "turns": view.turns,
                    "buttons": view.buttons,
                    "supply": supply_json(&view.supply),
                    // Its servers: the port, and where on this computer it is opened.
                    "servers": view.radio.servers.iter().map(|(port, door)| serde_json::json!([port, door.map(|door| door.to_string())])).collect::<Vec<_>>(),
                })
            })
            .collect();
        let mut state = serde_json::json!({
            "title": self.doc.title,
            "boards": boards,
            "chips": chips,
            "tones": tones,
            "time": self.snap.time,
            "live": live,
            "running": self.running,
            "error": self.snap.error,
            "view": format!("{:?}", self.view_mode),
            "view_blend": self.view_blend,
            "tool": match &self.editor.tool {
                Tool::Select => "select".to_owned(),
                Tool::Wire => "wire".to_owned(),
                Tool::Probe => "probe".to_owned(),
                Tool::Place(kind) => format!("place {}", kind.title()),
            },
            "zoom": self.editor.view.zoom,
            "parts": parts,
            "wires": wires,
            "selected_wires": self.editor.sel_wires,
            "probes": self.doc.probes.iter().map(|probe| [probe.at.x, probe.at.y, probe.channel as i32]).collect::<Vec<_>>(),
            "nets": self.netlist.circuit.node_count,
            "issues": self.netlist.issues.iter().map(|issue| issue.text()).collect::<Vec<_>>(),
            "undo_steps": self.undo.len(),
            "graphics": self.graphics,
            "creator": crate::about::CREATOR,
            "about_open": self.about_open,
            "watch": self.watch_open,
            "apply": self.apply_open.then(|| format!("{:?}", self.apply_showing)),
            "dirty": self.dirty,
            "pending": self.pending.as_ref().map(|action| format!("{action:?}")),
            "path": self.path.as_ref().map(|path| path.display().to_string()),
            "intro": self.intro.showing(),
            "covered": self.covered(),
            "practice": self.practice.as_ref().map(|session| serde_json::json!({
                "problem": crate::practice::PROBLEMS[session.problem].id,
                "stage": match &session.stage {
                    crate::practice::Stage::Asking => "asking",
                    crate::practice::Stage::Checking { .. } => "checking",
                    crate::practice::Stage::Done { .. } => "done",
                },
                "right": match &session.stage {
                    crate::practice::Stage::Done { right, .. } => Some(*right),
                    _ => None,
                },
                "truth": match &session.stage {
                    crate::practice::Stage::Done { truth, .. } => Some(*truth),
                    _ => None,
                },
                "remark": session.remark,
            })),
            "solved": self.settings.solved,
            "workspace": match self.workspace {
                Workspace::Circuit => "circuit",
                Workspace::Radio => "radio",
            },
            "radio": self.radio_dump(),
            "tour": self.tour_dump(),
            "antenna": self.antenna.map(|ask| {
                let made = crate::pcbant::design(&ask);
                serde_json::json!({
                    "kind": ask.kind.title(),
                    "mhz": ask.mhz,
                    "copper_mm": made.copper_mm,
                    "name": made.name(),
                })
            }),
            "offer": self.lab_offer(),
            "closing": self.outro.showing(),
            "sound_through": self.audio.device(),
            "frame_ms": self.frame_ms,
            "steps_per_second": self.snap.steps_per_second,
            "nonconverged": self.snap.nonconverged,
        });
        // The boards of the ESP32 family are put in afterwards: the list above is as long as
        // it can be written at once.
        state["esps"] = serde_json::Value::Array(esps);
        // Which Kislap this is: the version it says, whether it is the club's, and the tiles
        // of its palette and the circuits it comes with, by their names.
        state["version"] = serde_json::json!(crate::edition::version());
        state["club"] = serde_json::json!(crate::edition::club());
        state["club_page"] = crate::clubpage::told(self);
        state["home"] = serde_json::json!(self.home_open);
        // What a frame costs the processor, and whether it is the processor that draws.
        state["work_ms"] = serde_json::json!(self.work_ms);
        state["software"] = serde_json::json!(self.software);
        state["card_aside"] = serde_json::json!(self.card_aside);
        state["tiles"] = serde_json::json!(catalog().into_iter().flat_map(|(_, tiles)| tiles).filter(|(kind, name)| crate::edition::has_tile(kind, name)).map(|(_, name)| name).collect::<Vec<_>>());
        state["examples"] = serde_json::json!(examples::shown().iter().map(|(_, example)| example.id).collect::<Vec<_>>());
        // What is being said at the foot of the window: why a part burnt, what went wrong.
        state["toasts"] = serde_json::json!(self.toasts.iter().map(|toast| toast.text.as_str()).collect::<Vec<_>>());
        // The broker the boards of the ESP32 family meet at, and its window.
        let broker = &self.snap.broker;
        state["broker_open"] = serde_json::Value::Bool(self.broker_open);
        // The frequency response: whether its window is open, how far the sweep has got,
        // and what it found, as it is said under the plot.
        state["response"] = serde_json::json!({
            "open": self.response.open,
            "busy": self.response.busy(),
            "points": self.response.points.len(),
            "says": self.response.plan.as_ref().filter(|_| !self.response.busy()).map(|plan| crate::response::findings(plan, &self.response.points)),
            "why_not": self.response.why_not,
        });
        state["scope"] = serde_json::json!({
            "cursors": self.scope.cursors,
            "cursor_at": self.scope.cursor_at,
        });
        state["broker"] = serde_json::json!({
            "clients": broker.clients.iter().map(|client| client.name.clone()).collect::<Vec<_>>(),
            "count": broker.count,
            "open_on": broker.open_on,
            "retained": broker.retained.iter().map(|(topic, payload)| [topic.clone(), String::from_utf8_lossy(payload).into_owned()]).collect::<Vec<_>>(),
            "last": broker.messages.last().map(|seen| serde_json::json!({
                "from": seen.from,
                "topic": seen.topic,
                "payload": String::from_utf8_lossy(&seen.payload),
                "heard_by": seen.heard_by,
            })),
        });
        // Every display: whether it is lit, and how many of its points are.
        let screens: Vec<serde_json::Value> = self
            .doc
            .parts
            .iter()
            .filter(|part| part.kind == PartKind::Oled)
            .map(|part| {
                let picture = self.display_picture(part.id);
                serde_json::json!({
                    "name": part.name,
                    "on": picture.is_some(),
                    "points": picture.map_or(0, |picture| picture.iter().map(|byte| byte.count_ones()).sum::<u32>()),
                })
            })
            .collect();
        state["screens"] = serde_json::Value::Array(screens);
        state
    }
}

/// The parts on offer, by group, each with the short name shown under its picture.
pub(crate) fn catalog() -> Vec<(&'static str, Vec<(PartKind, &'static str)>)> {
    let generator = |shape: WaveShape, freq: f64| PartKind::FunctionGen {
        shape,
        amplitude: 1.0,
        offset: 0.0,
        freq,
        duty: 0.5,
        ohms: 50.0,
        tone: 1000.0,
        depth: 0.6,
    };
    vec![
        (
            "Sources",
            vec![
                (
                    PartKind::Battery {
                        volts: 9.0,
                        ohms: 1.5,
                    },
                    "9 V battery",
                ),
                (
                    PartKind::Battery {
                        volts: 5.0,
                        ohms: 0.1,
                    },
                    "5 V supply",
                ),
                (
                    PartKind::Battery {
                        volts: 3.3,
                        ohms: 0.1,
                    },
                    "3.3 V supply",
                ),
                (generator(WaveShape::Sine, 1000.0), "Generator"),
                (generator(WaveShape::Am, 100_000.0), "Radio signal"),
                (PartKind::Ground, "Ground"),
                (PartKind::label(crate::doc::LABEL_NEW), "Net label"),
            ],
        ),
        (
            "Passive",
            vec![
                (
                    PartKind::Resistor {
                        ohms: 1000.0,
                        watts: 0.25,
                        make: crate::doc::ResKind::CarbonFilm,
                    },
                    "Resistor",
                ),
                (
                    PartKind::Potentiometer {
                        ohms: 10_000.0,
                        wiper: 0.5,
                    },
                    "Potentiometer",
                ),
                (
                    PartKind::Capacitor {
                        farads: 100e-9,
                        polarized: false,
                        volts: 50.0,
                        make: crate::doc::CapKind::CeramicX7r,
                    },
                    "Capacitor",
                ),
                (
                    PartKind::Capacitor {
                        farads: 100e-6,
                        polarized: true,
                        volts: 25.0,
                        make: crate::doc::CapKind::Electrolytic,
                    },
                    "Electrolytic",
                ),
                (
                    PartKind::Capacitor {
                        farads: 10e-6,
                        polarized: true,
                        volts: 16.0,
                        make: crate::doc::CapKind::Tantalum,
                    },
                    "Tantalum",
                ),
                (
                    PartKind::Capacitor {
                        farads: 100e-9,
                        polarized: false,
                        volts: 100.0,
                        make: crate::doc::CapKind::FilmPolyester,
                    },
                    "Film cap",
                ),
                (
                    PartKind::Capacitor {
                        farads: 1.0,
                        polarized: true,
                        volts: 5.5,
                        make: crate::doc::CapKind::Supercap,
                    },
                    "Supercap",
                ),
                (
                    PartKind::VarCap {
                        farads: 365e-12,
                        turn: 0.5,
                    },
                    "Variable cap",
                ),
                (
                    PartKind::Inductor {
                        henries: 10e-3,
                        ohms: 2.0,
                        make: crate::doc::CoilKind::Drum,
                    },
                    "Inductor",
                ),
                (
                    PartKind::Inductor {
                        henries: crate::doc::CoilKind::bead_henries(80.0),
                        ohms: 0.15,
                        make: crate::doc::CoilKind::Bead,
                    },
                    "Ferrite bead",
                ),
            ],
        ),
        (
            "Diodes",
            vec![
                (PartKind::diode("1N4148"), "Diode"),
                (PartKind::diode("1N4007"), "Rectifier"),
                (PartKind::diode("1N5819"), "Schottky"),
                (PartKind::diode("1N34A"), "Germanium"),
                (PartKind::Zener { volts: 5.1 }, "Zener"),
                (
                    PartKind::Led {
                        color: LedColor::Red,
                    },
                    "LED",
                ),
            ],
        ),
        (
            "Transistors",
            vec![
                (PartKind::npn("2N3904"), "NPN"),
                (PartKind::pnp("2N3906"), "PNP"),
                (PartKind::npn("TIP31C"), "Power NPN"),
                (PartKind::nmos("2N7000"), "N-MOSFET"),
                (PartKind::pmos("BS250"), "P-MOSFET"),
                (PartKind::nmos("IRLZ44N"), "Power MOSFET"),
                (PartKind::unit("TIP120"), "Darlington"),
                (PartKind::unit("2N5457"), "JFET"),
                (PartKind::unit("2N5460"), "P-JFET"),
                (PartKind::unit("BT151-500R"), "SCR"),
                (PartKind::unit("BT136-600E"), "TRIAC"),
                (PartKind::unit("DB3"), "DIAC"),
            ],
        ),
        (
            "Chips",
            vec![
                (
                    PartKind::OpAmp {
                        model: OpAmpType::Lm741,
                    },
                    "Op-amp",
                ),
                (PartKind::unit("LM393"), "Comparator"),
                (PartKind::unit("NE555"), "555 timer"),
                (PartKind::unit("PC817"), "Optocoupler"),
                (PartKind::unit("ULN2003A"), "ULN2003A"),
            ],
        ),
        (
            "Cells and batteries",
            vec![
                (PartKind::unit("6LR61"), "9 V block"),
                (PartKind::unit("LR6"), "AA cell"),
                (PartKind::unit("LR03"), "AAA cell"),
                (PartKind::unit("4xLR6"), "4 AA in a holder"),
                (PartKind::unit("CR2032"), "Coin cell"),
                (PartKind::unit("INR18650-25R"), "18650 cell"),
                (PartKind::unit("2xINR18650-25R"), "2 x 18650"),
                (PartKind::unit("BK-3MCC"), "AA, charged again"),
            ],
        ),
        (
            "Power",
            vec![
                (
                    // The wall socket of the Philippines: 220 V as a meter reads it, which
                    // swings to 311 V each way, sixty times a second.
                    PartKind::FunctionGen {
                        shape: WaveShape::Sine,
                        amplitude: 311.0,
                        offset: 0.0,
                        freq: 60.0,
                        duty: 0.5,
                        ohms: 0.5,
                        tone: 1000.0,
                        depth: 0.6,
                    },
                    "Mains 220 V",
                ),
                (PartKind::unit("7805"), "5 V regulator"),
                (PartKind::unit("AMS1117-3.3"), "3.3 V regulator"),
                (PartKind::unit("LM317T"), "Adjustable"),
                (PartKind::unit("AP2112K-3.3"), "With enable"),
                (PartKind::unit("7905"), "Negative"),
                (PartKind::unit("W10M"), "Bridge"),
                (PartKind::unit("220/12V 1A"), "Transformer"),
                (PartKind::unit("220/12-0-12V 1A"), "Centre tap"),
                (PartKind::unit("F1A"), "Fuse"),
            ],
        ),
        (
            "Sensors",
            vec![
                (
                    PartKind::Sensor {
                        sense: crate::doc::Sense::Light,
                        level: 300.0,
                    },
                    "Light sensor",
                ),
                (
                    PartKind::Sensor {
                        sense: crate::doc::Sense::Heat,
                        level: 25.0,
                    },
                    "Thermistor",
                ),
                (PartKind::unit("GY-521"), "Motion sensor"),
                (PartKind::unit("MPU-6050 mini"), "Motion, small"),
            ],
        ),
        (
            "Boards and modules",
            vec![
                (
                    PartKind::Board {
                        firmware: crate::doc::Firmware::built_in("blink"),
                        usb: true,
                    },
                    "Arduino Nano",
                ),
                (examples::esp("ESP32-S3-SuperMini", "esp-blink"), "ESP32-S3 SuperMini"),
                (examples::esp("ESP32-C3-SuperMini", "esp-blink"), "ESP32-C3 SuperMini"),
                (examples::esp("ESP32-DevKit-V1", "esp-blink"), "ESP32 DevKit V1"),
                (PartKind::Oled, "OLED display"),
                (PartKind::IrPair { near: 0.0 }, "Infrared sensor"),
                (examples::new_tiny(), "ATtiny85"),
                (examples::new_pic(crate::doc::PicModel::P16F877A), "PIC16F877A"),
                (examples::new_pic(crate::doc::PicModel::P16F84A), "PIC16F84A"),
                (examples::new_programmer(crate::doc::ProgTool::Pickit3, crate::doc::PicModel::P16F877A, "Blink"), "PICkit 3"),
                (examples::new_seat(), "Programming seat"),
                (examples::new_programmer(crate::doc::ProgTool::MikroProg, crate::doc::PicModel::P16F877A, "Blink"), "mikroProg"),
                (PartKind::Crystal { hertz: 20e6 }, "Crystal"),
            ],
        ),
        (
            "Sound",
            vec![
                (PartKind::Buzzer { active: true, smd: false }, "Active buzzer"),
                (PartKind::Buzzer { active: false, smd: false }, "Passive buzzer"),
                (PartKind::Buzzer { active: true, smd: true }, "SMD active"),
                (PartKind::Buzzer { active: false, smd: true }, "SMD passive"),
                (PartKind::unit("CMA-4544PF-W"), "Microphone"),
            ],
        ),
        (
            "Motors",
            vec![
                (PartKind::unit("130"), "DC motor"),
                (PartKind::unit("TT 1:48"), "TT gear motor"),
                (PartKind::unit("N20 1:100"), "N20 gear motor"),
                (PartKind::unit("L298N module"), "L298N driver"),
                (PartKind::unit("TB6612FNG"), "TB6612 driver"),
                (PartKind::unit("DRV8833"), "DRV8833 driver"),
                (PartKind::unit("MX1508"), "MX1508 driver"),
                (PartKind::unit("SG90"), "Servo"),
                (PartKind::unit("28BYJ-48"), "Stepper"),
                (PartKind::unit("ULN2003 board"), "Stepper driver"),
                (PartKind::unit("A2212 1000KV"), "Brushless motor"),
                (PartKind::unit("30A ESC"), "Speed controller"),
            ],
        ),
        (
            "Radios",
            vec![
                (PartKind::unit("nRF24L01+"), "nRF24L01+"),
                (PartKind::unit("nRF24L01+ PA LNA"), "nRF24 PA LNA"),
                (PartKind::unit("Ra-02"), "LoRa Ra-02"),
            ],
        ),
        (
            "Controls and meters",
            vec![
                (PartKind::Switch { closed: false }, "Switch"),
                (PartKind::PushButton { pressed: false }, "Push button"),
                (PartKind::unit("SRD-05VDC-SL-C"), "Relay"),
                (PartKind::unit("KY-019"), "Relay module"),
                (PartKind::unit("IRF520 module"), "MOSFET module"),
                (PartKind::unit("6V 0.3A"), "Lamp"),
                (PartKind::Voltmeter, "Voltmeter"),
                (PartKind::Ammeter, "Ammeter"),
            ],
        ),
    ]
}

/// The parts of the library whose number matches what is typed: each as a tile of its own,
/// so that a search for "BC547" or "IRF" finds the part itself.
fn library_matches(wanted: &str) -> Vec<(PartKind, &'static str)> {
    use crate::library::{BJTS, DIODES, MOSFETS, ZENERS};
    if wanted.len() < 2 {
        return Vec::new();
    }
    let matches = |number: &str| number.to_lowercase().contains(wanted);
    let mut found: Vec<(PartKind, &'static str)> = Vec::new();
    found.extend(
        DIODES
            .iter()
            .filter(|spec| matches(spec.number))
            .map(|spec| (PartKind::diode(spec.number), spec.number)),
    );
    found.extend(BJTS.iter().filter(|spec| matches(spec.number)).map(|spec| {
        let kind = if spec.npn {
            PartKind::npn(spec.number)
        } else {
            PartKind::pnp(spec.number)
        };
        (kind, spec.number)
    }));
    found.extend(MOSFETS.iter().filter(|spec| matches(spec.number)).map(|spec| {
        let kind = if spec.n_channel {
            PartKind::nmos(spec.number)
        } else {
            PartKind::pmos(spec.number)
        };
        (kind, spec.number)
    }));
    found.extend(
        ZENERS
            .iter()
            .filter(|(_, number)| matches(number))
            .map(|(volts, number)| (PartKind::Zener { volts: *volts }, *number)),
    );
    found.extend(
        OpAmpType::ALL
            .iter()
            .filter(|model| matches(model.name()))
            .map(|model| (PartKind::OpAmp { model: *model }, model.name())),
    );
    found.extend(
        crate::units::UNITS
            .iter()
            .filter(|def| matches(def.number))
            .map(|def| (PartKind::unit(def.number), def.number)),
    );
    // And the kinds of a part by their names.
    found.extend(crate::variety::matches(wanted));
    found.truncate(12);
    found
}

impl App {
    /// What the Examples menu holds: every circuit that comes with the application, shelf
    /// by shelf and two abreast. There are more than a screen is tall, so the list scrolls,
    /// with a bar that is always there and a sign at the foot while there is more below.
    fn examples_list(&mut self, ui: &mut egui::Ui) {
        const CARD: f32 = CARD_WIDE;
        const GAP: f32 = 6.0;
        let tall = (ui.ctx().screen_rect().height() - 104.0).clamp(220.0, 900.0);
        let mut chosen = None;
        // A menu is given four hundred points of height unless it asks for more.
        ui.set_max_height(tall);
        ui.scope(|ui| {
            scroll::plain_bar(ui);
            ui.set_width(2.0 * CARD + GAP + 14.0);
            let out = egui::ScrollArea::vertical()
                .max_height(tall)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(GAP, 4.0);
                    let mut first = true;
                    for (heading, icon, ids) in examples::SHELVES.iter() {
                        // Every circuit there is, whoever sits here: those that are the
                        // club's carry a lock for somebody who is not signed in.
                        ui.add_space(if first { 2.0 } else { 10.0 });
                        first = false;
                        ui.horizontal(|ui| {
                            ui.add_space(8.0);
                            let (sign, _) = ui.allocate_exact_size(egui::vec2(14.0, 16.0), Sense::hover());
                            icons::paint(ui.painter(), sign.shrink2(egui::vec2(0.0, 1.0)), *icon, theme::GOLD);
                            ui.label(
                                RichText::new(*heading)
                                    .font(theme::medium(12.0))
                                    .color(theme::TEXT),
                            );
                            ui.label(
                                RichText::new(format!("{}", ids.len()))
                                    .font(theme::body(11.5))
                                    .color(theme::TEXT_FAINT),
                            );
                        });
                        for pair in ids.chunks(2) {
                            let of_pair = pair.iter().filter_map(|id| examples::EXAMPLES.iter().find(|example| example.id == *id));
                            let high = example_cards_high(ui, of_pair, CARD);
                            ui.horizontal(|ui| {
                                for id in pair {
                                    let Some(index) = examples::EXAMPLES.iter().position(|example| example.id == *id) else {
                                        continue;
                                    };
                                    let locked = !crate::edition::has_example(id);
                                    let card = example_card(ui, &examples::EXAMPLES[index], CARD, high, locked);
                                    // A script or a lesson that wants one that is out of
                                    // sight has the list scrolled to it.
                                    self.spot_in(ui, &format!("example:{id}"), card.rect);
                                    if card.clicked() {
                                        chosen = Some(index);
                                    }
                                }
                            });
                        }
                    }
                    ui.add_space(6.0);
                });
            scroll::more(ui, &out, theme::PANEL_RAISED, self.clock);
        });
        if let Some(index) = chosen {
            ui.close_menu();
            let example = &examples::EXAMPLES[index];
            if crate::edition::has_example(example.id) {
                self.request(Leaving::Example(index));
            } else {
                self.club_only(&format!("The circuit \"{}\"", example.name));
            }
        }
    }
}

/// How wide the card of an example is at its narrowest, in the menu and on an empty
/// canvas; and how much of that its name cannot have: the picture to its left, the edge
/// to its right, and the lock when it has one.
pub(crate) const CARD_WIDE: f32 = 288.0;
pub(crate) const CARD_TAKEN: f32 = 80.0;
pub(crate) const CARD_LOCK: f32 = 18.0;

/// How tall the card of an example has to be, at this width, for what it says of the
/// circuit: fifty-eight points hold two lines, and a third line gets its own. Letters are
/// set on whole dots, so what is two lines on one screen is three on a screen set to 125
/// per cent: every card was once fifty-eight points, and the third line was cut off there.
pub(crate) fn example_card_high(ui: &egui::Ui, example: &examples::Example, width: f32) -> f32 {
    let gist = ui.painter().layout(example.gist.to_owned(), theme::body(11.5), theme::TEXT_DIM, width - CARD_TAKEN);
    let lines = gist.rows.len().max(1);
    if lines <= 2 {
        return 58.0;
    }
    (58.0 + (lines - 2) as f32 * gist.size().y / lines as f32).ceil()
}

/// The same for cards that stand side by side: all are as tall as the tallest.
pub(crate) fn example_cards_high<'a>(ui: &egui::Ui, examples: impl IntoIterator<Item = &'a examples::Example>, width: f32) -> f32 {
    examples.into_iter().map(|example| example_card_high(ui, example, width)).fold(58.0, f32::max)
}

/// An example to open: the symbol that stands for it, its name and what it shows. One that
/// is `locked` is a circuit of the Arcade Club shown to somebody who is not signed in.
/// `high` is how tall it is: see [`example_card_high`].
pub(crate) fn example_card(ui: &mut egui::Ui, example: &examples::Example, width: f32, high: f32, locked: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, high), Sense::click());
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let press = ui.ctx().animate_bool_with_time(
            response.id.with("press"),
            response.is_pointer_button_down_on(),
            0.08,
        );
        let rect = rect.shrink(1.2 * press);
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(
            rect,
            10.0,
            theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover),
        );
        let picture = egui::Rect::from_min_size(
            rect.min + egui::vec2(12.0, 13.0),
            egui::vec2(46.0, 32.0),
        );
        let style = PartStyle {
            hovered: response.hovered(),
            ..PartStyle::default()
        };
        symbols::thumbnail(&painter, picture, &(example.hero)(), style);
        let left = picture.right() + 12.0;
        let fill = theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover);
        if locked {
            painter.rect_filled(picture.expand(4.0), 0.0, theme::with_alpha(fill, 0.62));
            icons::paint(
                &painter,
                egui::Rect::from_min_size(Pos2::new(rect.right() - 21.0, rect.top() + 11.0), egui::vec2(10.0, 11.0)),
                Icon::Lock,
                theme::GOLD,
            );
        }
        // The name on one line: one that is too long for its card ends in three dots, and
        // a test sees to it that none is (`examples.rs`).
        let room = width - CARD_TAKEN - if locked { CARD_LOCK } else { 0.0 };
        let mut name = egui::text::LayoutJob::simple_singleline(
            example.name.to_owned(),
            theme::medium(12.5),
            if locked { theme::TEXT_DIM } else { Color32::WHITE },
        );
        name.wrap = egui::text::TextWrapping {
            max_width: room,
            max_rows: 1,
            break_anywhere: false,
            overflow_character: Some('…'),
        };
        let name = painter.layout_job(name);
        painter.galley(Pos2::new(left, rect.top() + 10.0), name, Color32::WHITE);
        // As wide as it was measured for the height of the card, whatever the card is
        // doing under a finger.
        let gist = painter.layout(
            example.gist.to_owned(),
            theme::body(11.5),
            if locked { theme::TEXT_FAINT } else { theme::TEXT_DIM },
            width - CARD_TAKEN,
        );
        painter.galley(Pos2::new(left, rect.top() + 27.0), gist, theme::TEXT_DIM);
    }
    if locked {
        return response.on_hover_text("For the members of the Arcade Club. Press it to sign in.");
    }
    response
}

/// A way into another part of the application: its icon, its name and what is there.
pub(crate) fn door_card(ui: &mut egui::Ui, icon: Icon, name: &str, gist: &str, width: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 58.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let press = ui.ctx().animate_bool_with_time(
            response.id.with("press"),
            response.is_pointer_button_down_on(),
            0.08,
        );
        let rect = rect.shrink(1.2 * press);
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(
            rect,
            10.0,
            theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover),
        );
        let tile = egui::Rect::from_min_size(rect.min + egui::vec2(17.0, 11.0), egui::vec2(36.0, 36.0));
        painter.rect_filled(tile, 9.0, theme::mix(theme::PANEL, theme::PANEL_RAISED, hover));
        icons::paint(
            &painter,
            tile.shrink(9.0),
            icon,
            theme::mix(theme::TEXT, Color32::WHITE, hover),
        );
        let left = rect.left() + 70.0;
        painter.text(
            Pos2::new(left, rect.top() + 10.0),
            egui::Align2::LEFT_TOP,
            name,
            theme::medium(12.5),
            Color32::WHITE,
        );
        let gist = painter.layout(
            gist.to_owned(),
            theme::body(11.5),
            theme::TEXT_DIM,
            rect.right() - 10.0 - left,
        );
        painter.galley(Pos2::new(left, rect.top() + 27.0), gist, theme::TEXT_DIM);
    }
    response
}

/// A palette button showing the part's own schematic symbol. One that is `locked` is a
/// part of the Arcade Club shown to somebody who is not signed in: it is faint, carries a
/// lock, and its press is the way to the page where a member signs in.
fn part_tile(ui: &mut egui::Ui, kind: &PartKind, label: &str, selected: bool, locked: bool) -> egui::Response {
    let size = egui::vec2(96.0, 64.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let press = ui.ctx().animate_bool_with_time(
            response.id.with("press"),
            response.is_pointer_button_down_on(),
            0.08,
        );
        let rect = rect.shrink(1.5 * press);
        let fill = if selected {
            theme::PANEL_HOVER
        } else {
            theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover)
        };
        ui.painter().rect_filled(rect, 9.0, fill);
        if selected {
            ui.painter()
                .circle_filled(rect.right_top() + egui::vec2(-9.0, 9.0), 2.5, theme::GOLD);
        }

        // The symbol, in the upper part of the tile.
        let picture = egui::Rect::from_center_size(
            Pos2::new(rect.center().x, rect.top() + 25.0),
            egui::vec2(72.0, 32.0),
        );
        let style = PartStyle {
            hovered: response.hovered() || selected,
            ..PartStyle::default()
        };
        symbols::thumbnail(&ui.painter().with_clip_rect(rect), picture, kind, style);
        if locked {
            // The symbol goes faint under a veil of the tile's own colour, and the lock
            // sits in the corner where a chosen tile has its dot.
            ui.painter().rect_filled(picture.expand2(egui::vec2(8.0, 4.0)), 0.0, theme::with_alpha(fill, 0.62));
            let corner = rect.right_top() + egui::vec2(-12.0, 12.0);
            ui.painter().circle_filled(corner, 8.0, theme::with_alpha(theme::CANVAS, 0.8));
            icons::paint(ui.painter(), egui::Rect::from_center_size(corner, egui::vec2(9.0, 9.0)), Icon::Lock, theme::GOLD);
        }
        let ink = if locked {
            theme::mix(theme::TEXT_FAINT, theme::TEXT_DIM, hover)
        } else {
            theme::mix(theme::TEXT_DIM, Color32::WHITE, if selected { 1.0 } else { hover })
        };
        ui.painter().text(
            Pos2::new(rect.center().x, rect.bottom() - 11.0),
            egui::Align2::CENTER_CENTER,
            label,
            theme::medium(11.0),
            ink,
        );
        // How many kinds it comes in: they are chosen in the panel on the right.
        let kinds = crate::variety::count(kind);
        if kinds > 1 {
            let words = ui.painter().layout_no_wrap(format!("{kinds}"), theme::mono_medium(9.5), theme::TEXT_DIM);
            let badge = egui::Rect::from_min_size(
                rect.left_top() + egui::vec2(5.0, 5.0),
                egui::vec2(words.size().x + 9.0, 14.0),
            );
            ui.painter().rect_filled(badge, 7.0, theme::with_alpha(theme::CANVAS, 0.75));
            ui.painter().galley(
                Pos2::new(badge.center().x - 0.5 * words.size().x, badge.center().y - 0.5 * words.size().y),
                words,
                theme::TEXT_DIM,
            );
        }
    }
    let kinds = crate::variety::count(kind);
    // A tile of one kind of a part says what that kind is.
    let (title, plain) = match kind {
        PartKind::Capacitor { make, .. } if *make != crate::doc::CapKind::Plain => (format!("Capacitor: {}", make.name()), make.about()),
        PartKind::Inductor { make, .. } if *make == crate::doc::CoilKind::Bead => (make.name().to_owned(), make.about()),
        _ => (kind.title().to_owned(), kind.plain()),
    };
    response.on_hover_ui(|ui| {
        ui.set_max_width(220.0);
        ui.label(RichText::new(title).font(theme::heading(15.0)).color(Color32::WHITE));
        ui.label(RichText::new(plain).font(theme::body(12.5)).color(theme::TEXT_DIM));
        if locked {
            ui.label(
                RichText::new("For the members of the Arcade Club. Press it to sign in.")
                    .font(theme::body(11.5))
                    .color(theme::GOLD),
            );
        } else if kinds > 1 {
            ui.label(
                RichText::new(format!("{kinds} kinds: put it down, then choose in the panel on the right."))
                    .font(theme::body(11.5))
                    .color(theme::GOLD),
            );
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_person_is_shown_the_home_page_and_a_script_the_bench() {
        let plain = Args::default();
        // Somebody starts Kislap: the home page. A script does: the bench.
        assert!(opens_on_home(&plain, false));
        assert!(!opens_on_home(&plain, true));
        // A script that asks for the page gets it.
        let asks = Args {
            home: true,
            ..Args::default()
        };
        assert!(opens_on_home(&asks, true));
        // Whoever says what to open gets that, and not the page: a file that was
        // double-clicked, a circuit, a problem, the radio bench, a lesson.
        let with_file = Args {
            file: Some(PathBuf::from("mine.kislap")),
            ..Args::default()
        };
        let with_example = Args {
            example: Some("led".to_owned()),
            ..Args::default()
        };
        let with_lesson = Args {
            tour: Some("first".to_owned()),
            ..Args::default()
        };
        for args in [with_file, with_example, with_lesson] {
            assert!(!opens_on_home(&args, false), "{args:?}");
        }
    }

    #[test]
    fn a_part_that_warms_and_cools_by_turns_keeps_its_warmest() {
        // An LED that blinks: up to 28.4 °C and down to 26.2 °C once a second.
        let mut state = PartState::default();
        let mut seen = Vec::new();
        for frame in 0..600 {
            let clock = f64::from(frame) / 60.0;
            state.live.temp = 27.3 + 1.1 * (clock * std::f64::consts::TAU).sin() as f32;
            state.follow_warmth(clock, 1.0 / 60.0);
            if frame > 60 {
                seen.push(state.warmest);
            }
        }
        // After its first second the warmest it has been stays what it is.
        let (least, most) = seen.iter().fold((f32::MAX, f32::MIN), |(least, most), &at| (least.min(at), most.max(at)));
        assert!((most - 28.4).abs() < 0.01 && most - least < 0.05, "{least} to {most}");

        // Switched off for good, it is let go of after a few seconds, and then quickly.
        for frame in 600..1200 {
            let clock = f64::from(frame) / 60.0;
            state.live.temp = 25.0;
            state.follow_warmth(clock, 1.0 / 60.0);
            if clock < 10.0 + WARMEST_KEPT - 1.0 {
                assert!(state.warmest > 28.0, "let go of after {} s", clock - 10.0);
            }
        }
        assert!(state.warmest < 25.1, "{}", state.warmest);
    }

    #[test]
    fn the_warmest_part_is_named_until_another_is_clearly_warmer() {
        let (first, second): (PartId, PartId) = (1, 2);
        let room = AMBIENT_C as f32;
        // Nothing is named until something is warm enough.
        assert_eq!(name_warmest(None, &[(first, room + 2.9), (second, room)], room), None);
        assert_eq!(name_warmest(None, &[(first, room + 3.1), (second, room)], room), Some((first, room + 3.1)));
        // Once named it stays named a little below that: at the mark itself it would
        // come and go with every wobble of its temperature.
        assert_eq!(name_warmest(Some(first), &[(first, room + 2.9), (second, room)], room), Some((first, room + 2.9)));
        assert_eq!(name_warmest(Some(first), &[(first, room + 2.0), (second, room)], room), None);
        // Two alike do not take turns: the other has to be warmer by half a kelvin.
        assert_eq!(name_warmest(Some(first), &[(first, room + 8.0), (second, room + 8.3)], room), Some((first, room + 8.0)));
        assert_eq!(name_warmest(Some(first), &[(first, room + 8.0), (second, room + 8.6)], room), Some((second, room + 8.6)));
        // A part that is no more leaves the name to the warmest of the others.
        assert_eq!(name_warmest(Some(9), &[(first, room + 8.0)], room), Some((first, room + 8.0)));
        // In a room that is warm, what is as warm as the room is not warm for that.
        assert_eq!(name_warmest(None, &[(first, 60.0), (second, 60.0)], 60.0), None);
        assert_eq!(name_warmest(None, &[(first, 64.0), (second, 60.0)], 60.0), Some((first, 64.0)));
    }
}
