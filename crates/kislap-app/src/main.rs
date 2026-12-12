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
//!        [--aside]            its window off the edge of the screen, and not the one in
//!                             front: for a run nobody watches while somebody works here
//!        [--slow]             lessons at the pace a person watches them at in such a run
//!        [--safe-graphics]    draw without the graphics card, for a computer whose card will
//!                             not start: Kislap takes this by itself when its window fails
//! ```

// No console window behind the application on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about;
mod app;
mod apply;
mod audit;
mod bands;
mod brokerwin;
#[cfg(test)]
mod byhand;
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
mod feedpanel;
mod figures;
mod film;
mod firmware;
#[cfg(test)]
mod gives;
mod heat;
mod home;
mod icons;
mod inspector;
mod intro;
mod kept;
mod kinds;
#[cfg(test)]
mod laws;
mod lessons;
mod library;
mod live;
#[cfg(test)]
mod looks;
mod mascot;
mod mathfmt;
mod mishap;
mod netlist;
mod outside;
mod outro;
mod pcbant;
mod pickit;
mod pinbus;
mod practice;
mod radio;
mod radiolive;
mod reading;
mod response;
mod rf;
mod scope;
mod scroll;
mod script;
#[cfg(test)]
mod second;
mod settings;
mod shell;
mod showcase;
mod sketch;
mod sound;
#[cfg(test)]
mod sums;
mod supply;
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

/// Where an adapter stands when one is chosen; the lowest is taken. A real card before a
/// software one; then Direct3D 12 (or Metal), which the operating system itself relies on,
/// before Vulkan, whose drivers on older laptops are less dependable, before OpenGL; then
/// the discrete card, unless the user asks for low power with `WGPU_POWER_PREF=low`. A run
/// that is to draw without the card (`safe`) turns the first of these round.
fn standing(
    kind: wgpu::DeviceType,
    backend: wgpu::Backend,
    power: wgpu::PowerPreference,
    safe: bool,
) -> (bool, u8, u8) {
    let software = kind == wgpu::DeviceType::Cpu;
    let interface = match backend {
        wgpu::Backend::Dx12 | wgpu::Backend::Metal => 0,
        wgpu::Backend::Vulkan => 1,
        _ => 2,
    };
    let card = match (kind, power) {
        (wgpu::DeviceType::DiscreteGpu, wgpu::PowerPreference::LowPower) => 1,
        (wgpu::DeviceType::DiscreteGpu, _) => 0,
        (wgpu::DeviceType::IntegratedGpu, wgpu::PowerPreference::LowPower) => 0,
        (wgpu::DeviceType::IntegratedGpu, _) => 1,
        _ => 2,
    };
    (software != safe, interface, card)
}

/// Picks the graphics card and the interface to it: the one that stands lowest.
fn choose_adapter(
    adapters: &[wgpu::Adapter],
    surface: Option<&wgpu::Surface<'_>>,
    safe: bool,
) -> Result<wgpu::Adapter, String> {
    let power =
        wgpu::PowerPreference::from_env().unwrap_or(wgpu::PowerPreference::HighPerformance);
    adapters
        .iter()
        .filter(|adapter| surface.is_none_or(|surface| adapter.is_surface_supported(surface)))
        .min_by_key(|adapter| {
            let info = adapter.get_info();
            standing(info.device_type, info.backend, power, safe)
        })
        .cloned()
        .ok_or_else(|| "no graphics adapter can draw to the window".to_owned())
}

/// Whether Direct3D 12 is the only interface a run asks for. It is the one that is taken
/// whenever a real card has it, and the one that draws without a card. Asking for Vulkan
/// and OpenGL beside it changed nothing about which was taken, but it loaded their drivers
/// into Kislap, with five threads that nothing used; one of them, of Intel's OpenGL, was
/// once seen to keep a tenth of a processor busy while nothing moved (`docs/LEARNED.md`,
/// 62). A machine whose card has no Direct3D 12 keeps all three, as before.
fn direct_alone(safe: bool, a_card_has_it: impl FnOnce() -> bool) -> bool {
    cfg!(windows) && (safe || a_card_has_it())
}

/// Whether a real graphics card of this computer has Direct3D 12: asked of Direct3D
/// itself, before the window is made.
#[cfg(windows)]
fn a_card_has_direct() -> bool {
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::DX12,
        flags: wgpu::InstanceFlags::empty(),
        backend_options: wgpu::BackendOptions::from_env_or_default(),
    });
    instance
        .enumerate_adapters(wgpu::Backends::DX12)
        .iter()
        .any(|adapter| adapter.get_info().device_type != wgpu::DeviceType::Cpu)
}

#[cfg(not(windows))]
fn a_card_has_direct() -> bool {
    false
}

fn graphics_options(safe: bool) -> egui_wgpu::WgpuConfiguration {
    let mut setup = egui_wgpu::WgpuSetupCreateNew::default();
    // `WGPU_BACKEND` still overrides the choice, for a machine where it turns out wrong.
    if wgpu::Backends::from_env().is_none() {
        setup.native_adapter_selector = Some(Arc::new(
            move |adapters: &[wgpu::Adapter], surface: Option<&wgpu::Surface<'_>>| {
                choose_adapter(adapters, surface, safe)
            },
        ));
        if direct_alone(safe, a_card_has_direct) {
            setup.instance_descriptor.backends = wgpu::Backends::DX12;
        }
    }
    // Memory on the graphics card is asked for a little at a time, as it is needed. Left
    // to itself wgpu asks for it 256 MB at a time, which is right for a game and held
    // three quarters of a gigabyte for a drawing of a circuit.
    let usual = setup.device_descriptor.clone();
    setup.device_descriptor = Arc::new(move |adapter| wgpu::DeviceDescriptor {
        memory_hints: wgpu::MemoryHints::MemoryUsage,
        ..usual(adapter)
    });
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
            "--aside" => args.aside = true,
            "--intro" => args.intro = true,
            "--ask" => args.ask = true,
            "--fullscreen" => args.full_screen = true,
            "--sound" => args.sound = true,
            "--slow" => args.slow = true,
            "--safe-graphics" => args.safe_graphics = true,
            // The mark of a start and the copy of a circuit that is not saved are kept
            // in this folder, and not beside the settings (`kept.rs`): so that a run a
            // script works leaves them too, for the tests that stop a Kislap half-way.
            "--keep-in" => args.keep_in = words.next().map(PathBuf::from),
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
    // A run that nobody watches is made off the edge of the screen and is not the window
    // in front, as a film is. It is in nobody's way, and whoever works at the computer
    // meanwhile cannot press, type or drag in it: one who did made a window larger in
    // the middle of a wire a script was drawing (LEARNED 159).
    if args.aside && args.film.is_none() {
        viewport = viewport.with_position([-1280.0 - 120.0, 24.0]).with_active(false);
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
    // Whether somebody sits in front of this run. A fault is told to a person in a window
    // of the system; a run that a script works must not wait for a click that never comes.
    let person = !unattended && args.audit.is_none();
    mishap::watch(person);
    // What the start before this one left beside the settings (`kept.rs`). A mark that
    // is still there, of a Kislap that is gone, is a start that died before its window:
    // the graphics card is set aside from then on, and this start draws without it.
    let beside = args.keep_in.clone().or_else(|| if person { settings::data_folder() } else { None });
    let own = std::process::id();
    let mut safe = args.safe_graphics;
    if let Some(folder) = &beside {
        if kept::mark_start(folder, kept::now(), own, kept::runs) > 0 {
            kept::set_card_aside(folder, kept::now());
        }
        safe = safe || kept::card_is_aside(folder);
    }
    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: graphics_options(safe),
        ..Default::default()
    };
    // Whether the graphics started: from then on the application itself is being made.
    let started = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let begun = Arc::clone(&started);
    let result = eframe::run_native(
        "Kislap",
        options,
        Box::new(move |cc| {
            begun.store(true, std::sync::atomic::Ordering::Relaxed);
            Ok(Box::new(App::new(cc, args)))
        }),
    );
    if let Err(error) = &result {
        // What went wrong is told from here on: this start did not die without a word.
        if let Some(folder) = &beside {
            kept::start_is_over(folder, own);
        }
        if person && !started.load(std::sync::atomic::Ordering::Relaxed) {
            // The window could not be opened: the graphics did not start. Once more,
            // without the card, if that was not this run already; and if nothing helps,
            // it is at least said, where there was only silence before.
            let chosen_here = wgpu::Backends::from_env().is_none();
            let tried = if safe {
                mishap::Tried::Both
            } else if !chosen_here {
                mishap::Tried::Named
            } else if outside::start_again("--safe-graphics") {
                return Ok(());
            } else {
                mishap::Tried::CardOnly
            };
            mishap::tell(&mishap::no_window(&error.to_string(), tried));
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::{Backend, DeviceType, PowerPreference};

    /// Which of the adapters that were found is taken.
    fn taken(found: &[(DeviceType, Backend)], power: PowerPreference, safe: bool) -> (DeviceType, Backend) {
        *found
            .iter()
            .min_by_key(|(kind, backend)| standing(*kind, *backend, power, safe))
            .expect("there is one")
    }

    #[test]
    fn a_real_card_is_taken_before_the_processor_and_direct3d_before_the_other_interfaces() {
        let high = PowerPreference::HighPerformance;
        let laptop = [
            (DeviceType::Cpu, Backend::Dx12),
            (DeviceType::IntegratedGpu, Backend::Gl),
            (DeviceType::IntegratedGpu, Backend::Vulkan),
            (DeviceType::IntegratedGpu, Backend::Dx12),
            (DeviceType::DiscreteGpu, Backend::Vulkan),
            (DeviceType::DiscreteGpu, Backend::Dx12),
        ];
        assert_eq!(taken(&laptop, high, false), (DeviceType::DiscreteGpu, Backend::Dx12));
        assert_eq!(taken(&laptop, PowerPreference::LowPower, false), (DeviceType::IntegratedGpu, Backend::Dx12));
        // A run that is to draw without the card takes the processor, whatever else is there.
        assert_eq!(taken(&laptop, high, true), (DeviceType::Cpu, Backend::Dx12));
        // A card too old for Direct3D 12 is still taken before the processor.
        let old = [(DeviceType::Cpu, Backend::Dx12), (DeviceType::IntegratedGpu, Backend::Gl)];
        assert_eq!(taken(&old, high, false), (DeviceType::IntegratedGpu, Backend::Gl));
        // And where there is nothing but the processor, that is what draws.
        assert_eq!(taken(&old[..1], high, false), (DeviceType::Cpu, Backend::Dx12));
    }

    #[test]
    fn direct3d_is_asked_for_alone_where_a_real_card_has_it_and_the_others_stay_where_none_has() {
        assert_eq!(direct_alone(false, || true), cfg!(windows));
        assert!(!direct_alone(false, || false));
        // A run without the card does not ask the cards at all.
        assert_eq!(direct_alone(true, || unreachable!("the cards are not asked")), cfg!(windows));
    }
}
