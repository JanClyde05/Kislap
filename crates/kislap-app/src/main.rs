//! Kislap: a live circuit lab. Created by Jan Clyde Talosig for the students of JIECEP - CSU.
//!
//! Run without arguments for the application. The options below drive it without a person, to
//! check a change or to take pictures:
//!
//! ```text
//! kislap [FILE.kislap] [--example ID] [--view schematic|3d|thermal] [--select NAME]
//!        [--set NAME=VALUE]... [--screenshot FILE.png] [--after SECONDS] [--windowed]
//!        [--practice ID]      open a practice problem
//!        [--radio LESSON]     open the radio bench with one of its lessons
//!        [--tour LESSON]      play one of the lessons to watch
//!        [--tour-texts FILE]  write down what the lessons say, for the voice to be made
//!        [--film FOLDER --tour LESSON --ffmpeg FFMPEG]   make a film of a lesson: `film.rs`
//!        [--film-scale 2]     that film with twice the dots, packed as 1920 by 1080
//!        [--audit FOLDER]     play the lessons and keep a picture of every step: `audit.rs`
//!        [--showcase]         the lesson `showcase` as the presentation it is when filmed
//!        [--home]             open on the home page, as a run without a script does
//!        [--version]          say the version, and end
//!        [--script FILE]      commands that operate it as a user would; see `script.rs`
//!        [--intro] [--sound] [--fullscreen]   the opening, the sounds and the whole screen
//!                             in such a run too
//!        [--slow]             lessons at the pace a person watches them at in such a run
//! ```

// No console window behind the application on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about;
mod app;
mod apply;
mod audit;
mod bands;
mod brokerwin;
mod chips;
mod clip;
mod club;
mod clubpage;
mod doc;
mod doing;
mod edition;
mod editor;
mod esp;
mod esplive;
mod esppanel;
mod examples;
mod figures;
mod film;
mod firmware;
mod home;
mod icons;
mod inspector;
mod intro;
mod kinds;
mod lessons;
mod library;
mod live;
#[cfg(test)]
mod looks;
mod mascot;
mod mathfmt;
mod netlist;
mod outside;
mod outro;
mod pcbant;
mod pickit;
mod practice;
mod radio;
mod reading;
mod response;
mod rf;
mod scope;
mod scroll;
mod script;
mod settings;
mod shell;
mod showcase;
mod sketch;
mod sound;
#[cfg(test)]
mod sums;
mod symbols;
mod theme;
mod tour;
mod unitlive;
mod unitpanel;
mod units;
mod unitsym;
mod variety;
mod view3d;
mod voice;

use app::{App, Args};
use eframe::egui_wgpu::{self, wgpu};
use std::path::PathBuf;
use std::sync::Arc;

/// Picks the graphics card and the interface to it. A real card before a software one; then
/// Direct3D 12 (or Metal), which the operating system itself relies on, before Vulkan, whose
/// drivers on older laptops are less dependable, before OpenGL; then the discrete card, unless
/// the user asks for low power with `WGPU_POWER_PREF=low`.
fn choose_adapter(
    adapters: &[wgpu::Adapter],
    surface: Option<&wgpu::Surface<'_>>,
) -> Result<wgpu::Adapter, String> {
    let power =
        wgpu::PowerPreference::from_env().unwrap_or(wgpu::PowerPreference::HighPerformance);
    let rank = |adapter: &wgpu::Adapter| {
        let info = adapter.get_info();
        let software = info.device_type == wgpu::DeviceType::Cpu;
        let interface = match info.backend {
            wgpu::Backend::Dx12 | wgpu::Backend::Metal => 0,
            wgpu::Backend::Vulkan => 1,
            _ => 2,
        };
        let card = match (info.device_type, power) {
            (wgpu::DeviceType::DiscreteGpu, wgpu::PowerPreference::LowPower) => 1,
            (wgpu::DeviceType::DiscreteGpu, _) => 0,
            (wgpu::DeviceType::IntegratedGpu, wgpu::PowerPreference::LowPower) => 0,
            (wgpu::DeviceType::IntegratedGpu, _) => 1,
            _ => 2,
        };
        (software, interface, card)
    };
    adapters
        .iter()
        .filter(|adapter| surface.is_none_or(|surface| adapter.is_surface_supported(surface)))
        .min_by_key(|adapter| rank(adapter))
        .cloned()
        .ok_or_else(|| "no graphics adapter can draw to the window".to_owned())
}

fn graphics_options() -> egui_wgpu::WgpuConfiguration {
    let mut setup = egui_wgpu::WgpuSetupCreateNew::default();
    // `WGPU_BACKEND` still overrides the choice, for a machine where it turns out wrong.
    if wgpu::Backends::from_env().is_none() {
        setup.native_adapter_selector = Some(Arc::new(choose_adapter));
    }
    egui_wgpu::WgpuConfiguration {
        wgpu_setup: egui_wgpu::WgpuSetup::CreateNew(setup),
        ..Default::default()
    }
}

fn parse_args() -> Args {
    let mut args = Args {
        after: 2.0,
        ..Args::default()
    };
    let mut words = std::env::args().skip(1);
    while let Some(word) = words.next() {
        match word.as_str() {
            "--example" => args.example = words.next(),
            "--practice" => args.practice = words.next(),
            "--radio" => args.radio = Some(words.next().unwrap_or_default()),
            "--tour" => args.tour = words.next(),
            "--detail" => args.detail = true,
            "--tour-texts" => args.tour_texts = words.next().map(PathBuf::from),
            "--film" => args.film = words.next().map(PathBuf::from),
            "--audit" => args.audit = words.next().map(PathBuf::from),
            "--showcase" => args.showcase = true,
            // Says its version, and ends: for the scripts that pack it. One that was built
            // for the tests says so, and those scripts will not pack it.
            "--version" => {
                let built = if cfg!(feature = "club-test") { " (built for the tests, not to be handed out)" } else { "" };
                println!("{}{built}", edition::version());
                std::process::exit(0);
            }
            // For the tests that work the application from outside: a run that is signed
            // in to the Arcade Club without the list being asked. Not in what is handed out.
            #[cfg(feature = "club-test")]
            "--member" => args.member = true,
            // The home page, in a run that a script works: a person's run opens on it.
            "--home" => args.home = true,
            "--ffmpeg" => args.ffmpeg = words.next().map(PathBuf::from),
            "--film-voice" => args.film_voice = words.next().map(PathBuf::from),
            "--film-scale" => {
                if let Some(scale) = words.next().and_then(|text| text.parse::<f32>().ok()) {
                    args.film_scale = scale.clamp(1.0, 3.0);
                }
            }
            "--view" => args.view = words.next(),
            "--select" => args.select = words.next(),
            "--screenshot" => args.screenshot = words.next().map(PathBuf::from),
            "--script" => args.script = words.next().map(PathBuf::from),
            "--after" => {
                if let Some(seconds) = words.next().and_then(|text| text.parse().ok()) {
                    args.after = seconds;
                }
            }
            "--set" => {
                if let Some((name, value)) = words
                    .next()
                    .as_deref()
                    .and_then(|pair| pair.split_once('='))
                {
                    args.sets.push((name.to_owned(), value.to_owned()));
                }
            }
            "--windowed" => args.windowed = true,
            "--intro" => args.intro = true,
            "--ask" => args.ask = true,
            "--fullscreen" => args.full_screen = true,
            "--sound" => args.sound = true,
            "--slow" => args.slow = true,
            other if !other.starts_with("--") => args.file = Some(PathBuf::from(other)),
            _ => {}
        }
    }
    args
}

fn main() -> eframe::Result {
    let args = parse_args();
    // What the lessons say, written to a file for `tools/make_voice.py`: no window is opened.
    if let Some(path) = &args.tour_texts {
        let texts: Vec<serde_json::Value> = tour::TOURS
            .iter()
            .flat_map(|tour| {
                tour.steps.iter().enumerate().map(|(step, entry)| {
                    serde_json::json!({
                        "lesson": tour.id,
                        "step": step,
                        "say": entry.say,
                        "title": tour.title,
                        "gist": tour.gist,
                        "shelf": tour.course.name(),
                        // Where it happens: at the board, beside a sheet of working, or
                        // in the application itself.
                        "at": match entry.show {
                            Some((figures::Figure::Sheet(_), _)) => "sheet",
                            Some(_) => "board",
                            None => "live",
                        },
                        "does": entry.act,
                    })
                })
            })
            .collect();
        let text = serde_json::to_string_pretty(&texts).unwrap_or_default();
        if let Err(error) = std::fs::write(path, text) {
            eprintln!("could not write {}: {error}", path.display());
            std::process::exit(2);
        }
        return Ok(());
    }
    const ICON: usize = 64;
    let icon = eframe::egui::IconData {
        rgba: icons::logo_image(ICON),
        width: ICON as u32,
        height: ICON as u32,
    };
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Kislap")
        .with_inner_size([1280.0, 700.0])
        .with_min_inner_size([1240.0, 660.0])
        .with_icon(Arc::new(icon));
    // It fills the screen, as the user left it set; `--windowed` and every run driven by a
    // script get a plain window instead.
    let unattended = args.script.is_some() || args.screenshot.is_some() || args.film.is_some();
    // A film is 1280 by 720, with no frame around it. One that is to stay sharp where its
    // camera goes near (`--film-scale 2`) is drawn with that many dots to the point, in a
    // window that many times as large: larger than the screen, which it is not on anyway.
    if args.film.is_some() {
        let scale = args.film_scale.max(1.0);
        viewport = viewport
            .with_inner_size([1280.0 * scale, 720.0 * scale])
            .with_min_inner_size([1280.0 * scale, 720.0 * scale])
            .with_clamp_size_to_monitor_size(false)
            .with_decorations(false)
            .with_resizable(false)
            // Off the edge of the screen, where it is in nobody's way while it is made.
            .with_position([-1280.0 * scale - 30.0, 24.0])
            .with_active(false)
            .with_taskbar(false);
    }
    let full_screen = if unattended {
        args.full_screen
    } else {
        !args.windowed && settings::Settings::load().full_screen
    };
    // The window is made at its ordinary size and told to fill the screen on its first
    // frame: asked for at creation, the window says it fills the screen and does not.
    let mut args = args;
    args.full_screen = full_screen;
    if !full_screen && !args.windowed && args.film.is_none() {
        viewport = viewport.with_maximized(true);
    }
    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: graphics_options(),
        ..Default::default()
    };
    eframe::run_native(
        "Kislap",
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, args)))),
    )
}
