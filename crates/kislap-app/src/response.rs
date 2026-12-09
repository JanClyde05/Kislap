//! The frequency response of a circuit: how much of a sine from its generator each probe
//! shows, and how far behind it, frequency by frequency. A Bode plot.
//!
//! It is measured, not worked out. For every frequency the circuit is run with its
//! generator set to a sine of that frequency until what the probes show repeats, and a
//! whole number of periods of each probe is then weighed against a sine and a cosine of
//! that frequency: what a network analyser does. So it holds for every circuit the
//! simulator runs, with whatever its transistors do at the level the generator is set to,
//! and a circuit that clips is shown as it clips.
//!
//! Every run begins where the circuit rests with its generator standing still at its
//! middle: the capacitors of an amplifier are filled before the first sine arrives, as
//! they are on a real bench where the circuit has been on for a while.

use crate::app::App;
use crate::doc::{Doc, PartId, PartKind};
use crate::live::Trial;
use crate::netlist::Netlist;
use crate::sound::Sound;
use crate::theme;
use egui::{Align2, Color32, Frame, Margin, Pos2, Rect, RichText, Sense, Shape, Stroke};
use kislap_sim::{format_si, DeviceKind, Waveform};
use std::f64::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;

/// How many frequencies to a decade, and how many decades below and above where the
/// generator is set.
const TO_A_DECADE: i32 = 10;
const DECADES_EACH_WAY: i32 = 2;
/// How many times in a period the probes are looked at, and how many periods are weighed
/// at a time.
const LOOKS: usize = 64;
const PERIODS: usize = 4;
/// The most times so many periods are weighed before what was last found is taken: a
/// circuit that rings for long, or does not repeat at all.
const MOST_WEIGHINGS: usize = 50;

/// What the probes show of one frequency.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Point {
    pub hertz: f64,
    /// For each probe, in the order of the channels: how many times the amplitude of the
    /// generator it shows, and how many degrees it is ahead of it (behind it: below nought).
    pub seen: Vec<(f64, f64)>,
}

/// What is swept, and where it is watched.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Plan {
    /// The generator: its name, and what it is set to.
    pub source: String,
    pub amplitude: f64,
    pub set_to: f64,
    /// The channel of each probe.
    pub channels: Vec<usize>,
    pub hertz: Vec<f64>,
    device: usize,
    offset: f64,
    ohms: f64,
    nodes: Vec<usize>,
}

/// The frequencies of a sweep about `centre`: so many to a decade, two decades each way.
pub(crate) fn frequencies(centre: f64) -> Vec<f64> {
    let each_way = TO_A_DECADE * DECADES_EACH_WAY;
    (-each_way..=each_way).map(|step| centre * 10f64.powf(f64::from(step) / f64::from(TO_A_DECADE))).collect()
}

/// A gain as decibels: twenty for every ten times.
pub(crate) fn decibels(times: f64) -> f64 {
    20.0 * times.max(1e-12).log10()
}

/// Decibels as they are written, to a tenth: nought has no sign.
fn db(decibels: f64) -> String {
    let tenths = (10.0 * decibels).round() / 10.0;
    format!("{:.1} dB", if tenths == 0.0 { 0.0 } else { tenths })
}

/// The generator of a circuit that a sweep takes, if it has one: the first there is.
fn generator(doc: &Doc) -> Option<(PartId, String, f64, f64, f64, f64)> {
    doc.parts.iter().find_map(|part| match part.kind {
        PartKind::FunctionGen { amplitude, offset, freq, ohms, .. } if !part.burnt => Some((part.id, part.name.clone(), amplitude, offset, freq, ohms)),
        _ => None,
    })
}

/// What a sweep of this circuit would do, or why there is nothing to sweep.
pub(crate) fn plan(doc: &Doc, netlist: &Netlist) -> Result<Plan, &'static str> {
    let Some((part, source, amplitude, offset, set_to, ohms)) = generator(doc) else {
        return Err("There is no generator in this circuit. Put one in (Sources, Generator): the sweep changes its frequency, and the probes show what comes of it.");
    };
    let Some(&device) = netlist.part_device.get(&part) else {
        return Err("The generator is joined to nothing.");
    };
    let mut probes: Vec<_> = doc.probes.iter().collect();
    probes.sort_by_key(|probe| probe.channel);
    let (mut nodes, mut channels) = (Vec::new(), Vec::new());
    for probe in probes {
        if let Some(net) = netlist.net_at(probe.at) {
            nodes.push(netlist.net_node[net]);
            channels.push(probe.channel);
        }
    }
    if nodes.is_empty() {
        return Err("There is no probe on this circuit. Press P, then click the wire whose voltage is to be followed.");
    }
    if !(amplitude.abs() > 0.0 && set_to > 0.0) {
        return Err("The generator is set to nothing: give it an amplitude and a frequency.");
    }
    Ok(Plan {
        source,
        amplitude: amplitude.abs(),
        set_to,
        channels,
        hertz: frequencies(set_to),
        device,
        offset,
        ohms,
        nodes,
    })
}

/// The circuit with its generator set to this.
fn with_wave(netlist: &Netlist, plan: &Plan, wave: Waveform) -> kislap_sim::Circuit {
    let mut circuit = netlist.circuit.clone();
    if let Some(entry) = circuit.devices.get_mut(plan.device) {
        entry.kind = DeviceKind::VoltageSource { wave, series_ohms: plan.ohms };
    }
    circuit
}

/// Where the circuit rests with its generator standing still at its middle: what its
/// capacitors and coils hold then. It is run for longer and longer until that no longer
/// changes, or for two and a half seconds of its own time: a circuit that never rests is
/// taken as it is then.
fn rest(trial: &mut Trial, netlist: &Netlist, plan: &Plan, stop: &AtomicBool) -> Vec<(usize, f64)> {
    let devices = netlist.circuit.devices.len();
    trial.load(netlist, with_wave(netlist, plan, Waveform::Dc(plan.offset)), 2e-3, Vec::new());
    let mut before: Vec<(usize, f64)> = Vec::new();
    let mut until = 0.01;
    for _ in 0..9 {
        if stop.load(Ordering::Relaxed) || !trial.run_to(until) {
            break;
        }
        let now = trial.states(devices);
        let still = !before.is_empty() && before.iter().zip(&now).all(|(was, is)| (was.1 - is.1).abs() <= 1e-3 * is.1.abs().max(1e-3));
        before = now;
        if still {
            break;
        }
        until *= 2.0;
    }
    before
}

/// What the probes show of a sine of this frequency: for each, how many volts and how
/// many degrees ahead of the generator. Nothing when the solver gives up or the sweep is
/// called off.
fn weigh(trial: &mut Trial, netlist: &Netlist, plan: &Plan, hertz: f64, rest: &[(usize, f64)], stop: &AtomicBool) -> Option<Vec<(f64, f64)>> {
    let wave = Waveform::Sine {
        offset: plan.offset,
        amplitude: plan.amplitude,
        freq: hertz,
        phase_deg: 0.0,
    };
    let look = 1.0 / (hertz * LOOKS as f64);
    // Four steps of the solver to a look, at the least: with one, what is measured at a
    // corner is half a per cent short, and the corner a hundredth too low.
    trial.load(netlist, with_wave(netlist, plan, wave), 0.25 * look, rest.to_vec());
    // The moments of the looks are counted, not added up: the thousandth is where it
    // should be.
    let mut looks: u64 = 0;
    let go = |trial: &mut Trial, looks: &mut u64| {
        *looks += 1;
        trial.run_to(*looks as f64 * look)
    };
    // A first few periods for what the switching on itself does.
    for _ in 0..PERIODS * LOOKS {
        if !go(trial, &mut looks) {
            return None;
        }
    }
    let mut last: Option<Vec<(f64, f64)>> = None;
    for _ in 0..MOST_WEIGHINGS {
        let mut sums = vec![(0.0f64, 0.0f64); plan.nodes.len()];
        for _ in 0..PERIODS * LOOKS {
            if !go(trial, &mut looks) {
                return None;
            }
            // Against the sine as it is at the moment the circuit has really got to.
            let (sine, cosine) = (TAU * hertz * trial.time()).sin_cos();
            for (sum, &node) in sums.iter_mut().zip(&plan.nodes) {
                let volts = trial.volts(node);
                sum.0 += volts * sine;
                sum.1 += volts * cosine;
            }
        }
        if stop.load(Ordering::Relaxed) {
            return None;
        }
        // A sine of amplitude A that is φ ahead is A cos φ of the sine and A sin φ of the
        // cosine.
        let share = 2.0 / (PERIODS * LOOKS) as f64;
        let now: Vec<(f64, f64)> = sums.iter().map(|(sine, cosine)| ((share * sine).hypot(share * cosine), (share * cosine).atan2(share * sine).to_degrees())).collect();
        let same = last.as_ref().is_some_and(|last| {
            last.iter().zip(&now).all(|(was, is)| {
                let small = is.0 < 1e-6 * plan.amplitude;
                let turned = (was.1 - is.1 + 540.0).rem_euclid(360.0) - 180.0;
                (was.0 - is.0).abs() <= 3e-3 * is.0.max(1e-9) && (small || turned.abs() <= 0.3)
            })
        });
        last = Some(now);
        if same {
            break;
        }
    }
    last
}

/// Sweeps a circuit: `each` is given every frequency as it is done. Returns false when it
/// was called off or the solver gave up on the way.
pub(crate) fn sweep(netlist: &Netlist, plan: &Plan, stop: &AtomicBool, mut each: impl FnMut(Point)) -> bool {
    let mut trial = Trial::new();
    let rest = rest(&mut trial, netlist, plan, stop);
    for &hertz in &plan.hertz {
        let Some(seen) = weigh(&mut trial, netlist, plan, hertz, &rest, stop) else {
            return false;
        };
        each(Point {
            hertz,
            seen: seen.into_iter().map(|(volts, degrees)| (volts / plan.amplitude, degrees)).collect(),
        });
    }
    true
}

/// Where a probe is three decibels below the most it shows anywhere in the sweep: the
/// frequencies at which it passes that mark, each found between the two points on either
/// side of it. One for a filter that lets the low or the high through, two for one that
/// lets a band through, none for a probe that shows the same everywhere.
pub(crate) fn corners(points: &[Point], probe: usize) -> Vec<f64> {
    let level = |point: &Point| point.seen.get(probe).map_or(f64::NEG_INFINITY, |seen| decibels(seen.0));
    let most = points.iter().map(level).fold(f64::NEG_INFINITY, f64::max);
    if !most.is_finite() {
        return Vec::new();
    }
    let mark = most - 3.0103;
    (0..points.len().saturating_sub(1))
        .filter_map(|index| {
            let (first, second) = (level(&points[index]) - mark, level(&points[index + 1]) - mark);
            if first * second >= 0.0 {
                return None;
            }
            // It passes the mark between these two. On a scale of decades the curve is
            // nearly a straight line there, and a bent one through a third point beside
            // them is nearer still: a tenth of a decade apart, a straight line is half a
            // per cent off at a corner.
            let x = |at: usize| points[at].hertz.log10();
            let straight = x(index) + (x(index + 1) - x(index)) * first / (first - second);
            let third = if index > 0 { index - 1 } else { index + 2 };
            let bent = points.get(third).and_then(|point| {
                let (x0, x1, x2) = (x(index), x(index + 1), x(third));
                let (y0, y1, y2) = (first, second, level(point) - mark);
                // The curve through the three, as y = a (x - x0)² + b (x - x0) + y0.
                let (h1, h2) = (x1 - x0, x2 - x0);
                let a = ((y1 - y0) / h1 - (y2 - y0) / h2) / (h1 - h2);
                let b = (y1 - y0) / h1 - a * h1;
                let under = b * b - 4.0 * a * y0;
                if a.abs() < 1e-12 || under < 0.0 {
                    return None;
                }
                // Of its two crossings, the one between the two points.
                [1.0, -1.0].into_iter().map(|sign| x0 + (-b + sign * under.sqrt()) / (2.0 * a)).find(|at| *at >= x0.min(x1) && *at <= x0.max(x1))
            });
            Some(10f64.powf(bent.unwrap_or(straight)))
        })
        .collect()
}

/// What is said under the plot of what was found, a sentence for each probe.
pub(crate) fn findings(plan: &Plan, points: &[Point]) -> Vec<String> {
    let hz = |hertz: f64| format_si(hertz, "Hz");
    plan.channels
        .iter()
        .enumerate()
        .map(|(probe, channel)| {
            let levels: Vec<f64> = points.iter().filter_map(|point| point.seen.get(probe)).map(|seen| decibels(seen.0)).collect();
            let most = levels.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let least = levels.iter().copied().fold(f64::INFINITY, f64::min);
            let at_most = points.iter().zip(&levels).find(|(_, level)| **level >= most - 1e-9).map_or(0.0, |(point, _)| point.hertz);
            let name = format!("CH{}", channel + 1);
            match corners(points, probe).as_slice() {
                _ if most - least < 1.0 => format!("{name} shows the same at every frequency, to within a decibel: {}.", db(most)),
                [one] if levels.first() > levels.last() => format!("{name} lets the low frequencies through and is 3 dB down at {}.", hz(*one)),
                [one] => format!("{name} lets the high frequencies through and is 3 dB down at {}.", hz(*one)),
                [low, high] => format!("{name} is at its most at {}, {}, and 3 dB below that at {} and at {}.", hz(at_most), db(most), hz(*low), hz(*high)),
                _ => format!("{name} is at its most at {}: {}.", hz(at_most), db(most)),
            }
        })
        .collect()
}

/// The window of the frequency response, and the sweep it shows.
#[derive(Default)]
pub(crate) struct Response {
    pub open: bool,
    /// What was swept, and what has been found so far.
    pub plan: Option<Plan>,
    pub points: Vec<Point>,
    /// Why there is nothing to sweep, when there is not.
    pub why_not: Option<&'static str>,
    /// The sweep that is under way: what it sends, and the word that calls it off.
    job: Option<(Receiver<Option<Point>>, Arc<AtomicBool>)>,
    /// The circuit as it was when it was swept: when it is another, the plot is of the
    /// one before.
    swept: u64,
    pub gave_up: bool,
}

impl Response {
    pub(crate) fn busy(&self) -> bool {
        self.job.is_some()
    }

    fn call_off(&mut self) {
        if let Some((_, stop)) = self.job.take() {
            stop.store(true, Ordering::Relaxed);
        }
    }
}

/// A sweep that nobody waits for any more is called off. Left to itself it goes on to its
/// last frequency on a thread of its own, which for a circuit that asks much of the solver
/// is a minute of a processor: the test that presses everything there is to press began a
/// sweep in every place with an oscilloscope, went on, and took five times as long.
impl Drop for Response {
    fn drop(&mut self) {
        self.call_off();
    }
}

impl App {
    /// Opens the window of the frequency response and sweeps the circuit as it stands.
    pub(crate) fn open_response(&mut self) {
        self.response.open = true;
        self.sound(Sound::Open);
        self.sweep_response();
    }

    /// Puts the window away, and calls off a sweep that is under way: another circuit is
    /// opened, or a lesson begins, and the plot of the circuit before would lie over it.
    pub(crate) fn close_response(&mut self) {
        self.response.open = false;
        self.response.call_off();
    }

    /// Sweeps the circuit as it stands, on a thread of its own: the points arrive one by
    /// one and are drawn as they come.
    pub(crate) fn sweep_response(&mut self) {
        self.response.call_off();
        self.response.points.clear();
        self.response.gave_up = false;
        self.response.swept = self.scene_rev;
        match plan(&self.doc, &self.netlist) {
            Ok(plan) => {
                self.response.why_not = None;
                let (sender, receiver) = std::sync::mpsc::channel();
                let stop = Arc::new(AtomicBool::new(false));
                let (netlist, job, told) = (self.netlist.clone(), plan.clone(), stop.clone());
                std::thread::spawn(move || {
                    let whole = sweep(&netlist, &job, &told, |point| {
                        let _ = sender.send(Some(point));
                    });
                    if !whole && !told.load(Ordering::Relaxed) {
                        let _ = sender.send(None);
                    }
                });
                self.response.plan = Some(plan);
                self.response.job = Some((receiver, stop));
            }
            Err(why) => {
                self.response.plan = None;
                self.response.why_not = Some(why);
            }
        }
    }

    /// Takes what the sweep has found since the last frame.
    fn response_arrivals(&mut self, ctx: &egui::Context) {
        let Some((receiver, _)) = &self.response.job else {
            return;
        };
        loop {
            match receiver.try_recv() {
                Ok(Some(point)) => self.response.points.push(point),
                Ok(None) => {
                    self.response.gave_up = true;
                    self.response.job = None;
                    break;
                }
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(30));
                    break;
                }
                Err(TryRecvError::Disconnected) => {
                    self.response.job = None;
                    break;
                }
            }
        }
    }

    pub(crate) fn response_ui(&mut self, ctx: &egui::Context) {
        if !self.response.open {
            self.response.call_off();
            return;
        }
        self.response_arrivals(ctx);
        let frame = Frame::new()
            .fill(theme::PANEL)
            .corner_radius(12.0)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .inner_margin(Margin::symmetric(14, 12))
            .shadow(egui::epaint::Shadow {
                offset: [0, 10],
                blur: 30,
                spread: 0,
                color: Color32::from_black_alpha(150),
            });
        let screen = ctx.screen_rect();
        let size = egui::vec2((screen.width() - 520.0).clamp(440.0, 620.0), (screen.height() - 150.0).clamp(380.0, 470.0));
        let (mut open, mut again) = (true, false);
        egui::Window::new("Frequency response")
            .id(egui::Id::new("frequency response window"))
            .title_bar(false)
            .frame(frame)
            .collapsible(false)
            .resizable(false)
            .fixed_size(size)
            .pivot(Align2::LEFT_TOP)
            .default_pos(Pos2::new(screen.left() + 232.0, screen.top() + 64.0))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Frequency response").font(theme::heading(15.0)).color(Color32::WHITE));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let close = ui.add(egui::Button::new(RichText::new("Close").font(theme::medium(12.0))).min_size(egui::vec2(0.0, 22.0)));
                        self.spot("response-close", close.rect);
                        open = !close.clicked();
                        crate::icons::keycap(ui, "Esc");
                        let sweep = ui
                            .add(egui::Button::new(RichText::new("Sweep again").font(theme::medium(12.0))).min_size(egui::vec2(0.0, 22.0)))
                            .on_hover_text("Measures the circuit as it stands now.");
                        self.spot("response-again", sweep.rect);
                        again = sweep.clicked();
                    });
                });
                let Some(plan) = self.response.plan.clone() else {
                    crate::inspector::faint(ui, self.response.why_not.unwrap_or("Nothing was swept."));
                    return;
                };
                let points = &self.response.points;
                let state = if self.response.busy() {
                    format!("measuring, {} of {} frequencies", points.len(), plan.hertz.len())
                } else if self.response.gave_up {
                    "the simulation stopped on the way".to_owned()
                } else {
                    format!("{} frequencies", points.len())
                };
                crate::inspector::faint(
                    ui,
                    format!(
                        "{} sends a sine of {} at every frequency from {} to {}, and each probe is weighed against it: how much of it is there, and how far behind. ({state})",
                        plan.source,
                        format_si(plan.amplitude, "V"),
                        format_si(plan.hertz[0], "Hz"),
                        format_si(*plan.hertz.last().unwrap_or(&plan.set_to), "Hz"),
                    ),
                );
                let said = findings(&plan, points);
                let stale = self.response.swept != self.scene_rev;
                // Room at the foot for what was found: a line for each probe, and one more
                // when the circuit has changed since.
                let foot = 19.0 * (said.len() + usize::from(stale)) as f32 + 22.0;
                let area = ui.available_rect_before_wrap();
                let plot = Rect::from_min_max(area.min, Pos2::new(area.right(), area.bottom() - foot));
                let (_, response) = ui.allocate_exact_size(plot.size(), Sense::hover());
                let pointed = response.hover_pos();
                let read = draw(ui.painter(), plot, &plan, points, pointed);
                ui.label(RichText::new(read.unwrap_or_else(|| "Point at the plot to read a frequency off it.".to_owned())).font(theme::mono(11.0)).color(theme::TEXT_DIM));
                if !self.response.busy() {
                    for line in said {
                        ui.label(RichText::new(line).font(theme::body(12.0)).color(theme::TEXT));
                    }
                }
                if stale {
                    ui.label(RichText::new("The circuit has changed since this was measured: sweep again.").font(theme::body(12.0)).color(theme::GOLD));
                }
            });
        if !open {
            self.close_response();
            self.sound(Sound::Tick);
        } else if again {
            self.sweep_response();
        }
    }

    /// Escape puts the window of the frequency response away, as it does every other
    /// window, and is the bench's again only when the window is gone: the wire that is
    /// being drawn and what is selected stay as they are. Not while something is typed.
    pub(crate) fn response_keys(&mut self, ctx: &egui::Context) {
        if !self.response.open || ctx.wants_keyboard_input() {
            return;
        }
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.close_response();
            self.sound(Sound::Tick);
        }
    }
}

/// The round marks of a scale that holds `low` to `high`, `step` apart.
fn marks(low: f64, high: f64, step: f64) -> (f64, f64) {
    ((low / step).floor() * step, (high / step).ceil() * step)
}

/// Draws the two plots, one above the other: the level in decibels and the phase in
/// degrees, both over the frequency on a scale of decades. Returns what stands under the
/// pointer, as a line.
fn draw(painter: &egui::Painter, area: Rect, plan: &Plan, points: &[Point], pointed: Option<Pos2>) -> Option<String> {
    let painter = painter.with_clip_rect(area);
    let left = area.left() + 46.0;
    let gap = 10.0;
    let scale = 16.0;
    let tall = (area.height() - scale - gap) * 0.58;
    let level = Rect::from_min_max(Pos2::new(left, area.top() + 4.0), Pos2::new(area.right() - 6.0, area.top() + tall));
    let phase = Rect::from_min_max(Pos2::new(left, level.bottom() + gap), Pos2::new(area.right() - 6.0, area.bottom() - scale));
    let (first, last) = (plan.hertz[0], *plan.hertz.last().unwrap_or(&plan.hertz[0]));
    let decades = (last / first).log10().max(1e-9);
    let x_of = |hertz: f64| level.left() + ((hertz / first).log10() / decades) as f32 * level.width();
    // The scales: what was found decides them, in steps of ten and twenty decibels and of
    // forty-five degrees.
    let levels: Vec<f64> = points.iter().flat_map(|point| point.seen.iter().map(|seen| decibels(seen.0))).filter(|level| level.is_finite()).collect();
    let degrees: Vec<f64> = points.iter().flat_map(|point| point.seen.iter().map(|seen| seen.1)).collect();
    let fold = |values: &[f64], low: f64, high: f64| values.iter().fold((low, high), |(low, high), value| (low.min(*value), high.max(*value)));
    let (low, high) = fold(&levels, -3.0, 3.0);
    let step = if high - low > 80.0 { 20.0 } else { 10.0 };
    let (db_low, db_high) = marks(low.max(-140.0), high, step);
    let (deg_low, deg_high) = fold(&degrees, -45.0, 45.0);
    let (deg_low, deg_high) = marks(deg_low, deg_high, 45.0);
    let y_level = |at: f64| level.bottom() - ((at.max(db_low) - db_low) / (db_high - db_low)) as f32 * level.height();
    let y_phase = |deg: f64| phase.bottom() - ((deg - deg_low) / (deg_high - deg_low)) as f32 * phase.height();
    let faint = Stroke::new(1.0, Color32::from_rgb(30, 30, 34));
    let axis = Stroke::new(1.0, Color32::from_rgb(52, 52, 58));
    for plot in [level, phase] {
        painter.rect_filled(plot, 4.0, Color32::from_rgb(5, 5, 6));
    }
    // Frequencies: a line at every decade, with its name under the lower plot.
    let mut decade = 10f64.powf(first.log10().ceil());
    while decade <= last * 1.0001 {
        let x = x_of(decade);
        for plot in [level, phase] {
            painter.line_segment([Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())], faint);
        }
        // The name of the last one ends where the plot ends, and that of the first begins
        // where it begins: under the middle of its line it would be half outside.
        let align = if x > phase.right() - 24.0 {
            Align2::RIGHT_TOP
        } else if x < phase.left() + 24.0 {
            Align2::LEFT_TOP
        } else {
            Align2::CENTER_TOP
        };
        painter.text(Pos2::new(x, phase.bottom() + 3.0), align, format_si(decade, "Hz"), theme::mono(9.5), theme::TEXT_FAINT);
        decade *= 10.0;
    }
    let mut mark = db_low;
    while mark <= db_high + 1e-9 {
        let y = y_level(mark);
        painter.line_segment([Pos2::new(level.left(), y), Pos2::new(level.right(), y)], if mark.abs() < 1e-9 { axis } else { faint });
        painter.text(Pos2::new(level.left() - 5.0, y), Align2::RIGHT_CENTER, format!("{mark:.0} dB"), theme::mono(9.5), theme::TEXT_FAINT);
        mark += step;
    }
    let mut deg = deg_low;
    while deg <= deg_high + 1e-9 {
        let y = y_phase(deg);
        painter.line_segment([Pos2::new(phase.left(), y), Pos2::new(phase.right(), y)], if deg.abs() < 1e-9 { axis } else { faint });
        painter.text(Pos2::new(phase.left() - 5.0, y), Align2::RIGHT_CENTER, format!("{deg:.0}°"), theme::mono(9.5), theme::TEXT_FAINT);
        deg += 45.0;
    }
    // Where the generator is set.
    let set = x_of(plan.set_to);
    for plot in [level, phase] {
        painter.add(Shape::dashed_line(&[Pos2::new(set, plot.top()), Pos2::new(set, plot.bottom())], Stroke::new(1.0, Color32::from_rgb(92, 92, 102)), 4.0, 4.0));
        painter.rect_stroke(plot, 4.0, axis, egui::StrokeKind::Inside);
    }
    // The curves, each in the colour of its channel.
    for (probe, channel) in plan.channels.iter().enumerate() {
        let color = theme::CHANNELS[channel % theme::CHANNELS.len()];
        let line = |y_of: &dyn Fn(&(f64, f64)) -> f32, plot: Rect| {
            let path: Vec<Pos2> = points.iter().filter_map(|point| point.seen.get(probe).map(|seen| Pos2::new(x_of(point.hertz), y_of(seen)))).collect();
            if path.len() >= 2 {
                painter.with_clip_rect(plot).add(Shape::line(path, Stroke::new(1.7, color)));
            } else if let Some(only) = path.first() {
                painter.circle_filled(*only, 2.0, color);
            }
        };
        line(&|seen| y_level(decibels(seen.0)), level);
        // Next to nothing has no phase worth drawing: it is whatever the last digit says.
        line(&|seen| y_phase(seen.1), phase);
    }
    // What stands under the pointer: the frequency that was measured nearest to it.
    let pointed = pointed.filter(|at| at.x >= level.left() && at.x <= level.right())?;
    let nearest = points.iter().min_by(|a, b| (x_of(a.hertz) - pointed.x).abs().total_cmp(&(x_of(b.hertz) - pointed.x).abs()))?;
    let x = x_of(nearest.hertz);
    for plot in [level, phase] {
        painter.line_segment([Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())], Stroke::new(1.0, theme::with_alpha(theme::TEXT, 0.6)));
    }
    let mut line = format!("{:>9}", kislap_sim::format_reading(nearest.hertz, "Hz").trim_start());
    for (seen, channel) in nearest.seen.iter().zip(&plan.channels) {
        line.push_str(&format!("   CH{} {:>8} {:>5.0}°", channel + 1, db(decibels(seen.0)), seen.1));
    }
    Some(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sweeps a circuit that comes with Kislap, here and now.
    fn swept(example: &str) -> (Plan, Vec<Point>) {
        let doc = (crate::examples::find_any(example).expect("the circuit").build)();
        let netlist = Netlist::build(&doc);
        let plan = plan(&doc, &netlist).expect("a circuit with a generator and a probe");
        let mut points = Vec::new();
        assert!(sweep(&netlist, &plan, &AtomicBool::new(false), |point| points.push(point)), "the sweep of {example} was not finished");
        (plan, points)
    }

    #[test]
    fn a_sweep_is_ten_frequencies_to_a_decade_two_decades_each_way() {
        let hertz = frequencies(1000.0);
        assert_eq!(hertz.len(), 41);
        assert!((hertz[0] - 10.0).abs() < 1e-9 && (hertz[20] - 1000.0).abs() < 1e-9 && (hertz[40] - 100_000.0).abs() < 1e-6);
        assert!((hertz[21] / hertz[20] - 10f64.powf(0.1)).abs() < 1e-12);
        assert!((decibels(10.0) - 20.0).abs() < 1e-12 && (decibels(0.5) + 6.0206).abs() < 1e-4);
    }

    #[test]
    fn a_resistor_and_a_capacitor_are_three_decibels_down_where_the_formula_says() {
        // The circuit "rc" as it comes: R1 and C1, the first probe before them and the
        // second on the capacitor.
        let doc = (crate::examples::find_any("rc").expect("the circuit").build)();
        let (ohms, farads) = doc.parts.iter().fold((0.0, 0.0), |(ohms, farads), part| match part.kind {
            PartKind::Resistor { ohms, .. } => (ohms, farads),
            PartKind::Capacitor { farads, .. } => (ohms, farads),
            _ => (ohms, farads),
        });
        let corner = 1.0 / (TAU * ohms * farads);
        let (plan, points) = swept("rc");
        assert_eq!((plan.channels.as_slice(), points.len()), ([0, 1].as_slice(), 41));
        // On the capacitor: 1 / sqrt(1 + (f / fc)²) of what the generator makes, and
        // atan(f / fc) behind it, at every frequency. The generator has 50 Ω of its own,
        // which are in the way as R1 is.
        let whole = ohms + plan.ohms;
        let turn = 1.0 / (TAU * whole * farads);
        for point in &points {
            let (times, degrees) = point.seen[1];
            let ratio = point.hertz / turn;
            assert!((times * (1.0 + ratio * ratio).sqrt() - 1.0).abs() < 0.01, "at {} Hz the capacitor shows {times} of it", point.hertz);
            // To a degree: the capacitor has a little resistance of its own (`netlist.rs`),
            // which at a hundred times the corner is most of a degree.
            assert!((degrees + ratio.atan().to_degrees()).abs() < 1.0, "at {} Hz the capacitor is {degrees}° ahead", point.hertz);
        }
        // Where it is 3 dB down is found between the points, to within three thousandths.
        let found = corners(&points, 1);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!((found[0] / turn - 1.0).abs() < 0.003 && (turn / corner - 1.0).abs() < 0.1, "3 dB down at {} Hz, and {turn} Hz by the formula", found[0]);
        let said = findings(&plan, &points);
        assert!(said[1].starts_with("CH2 lets the low frequencies through and is 3 dB down at "), "{said:?}");
    }

    #[test]
    fn an_amplifier_is_swept_at_the_level_its_generator_is_set_to() {
        // The inverting amplifier that comes with Kislap: its gain in the middle of the
        // sweep is the ratio of its two resistors, half a turn round.
        let (plan, points) = swept("opamp");
        let middle = &points[20];
        let out = plan.channels.len() - 1;
        let (times, degrees) = middle.seen[out];
        assert!(times > 1.5, "the amplifier gives {times} times what goes in");
        assert!((degrees.abs() - 180.0).abs() < 8.0, "and is {degrees}° ahead");
        // A real amplifier has less to give the higher the frequency: at the top of the
        // sweep it is clearly below what it gives in the middle.
        assert!(points[40].seen[out].0 < 0.9 * times, "at {} Hz it still gives {}", points[40].hertz, points[40].seen[out].0);
    }

    #[test]
    fn a_circuit_without_a_generator_or_a_probe_says_what_is_missing() {
        let doc = (crate::examples::find_any("led").expect("the circuit").build)();
        assert!(plan(&doc, &Netlist::build(&doc)).is_err_and(|why| why.starts_with("There is no generator")));
        let mut doc = (crate::examples::find_any("rc").expect("the circuit").build)();
        doc.probes.clear();
        assert!(plan(&doc, &Netlist::build(&doc)).is_err_and(|why| why.starts_with("There is no probe")));
    }

    #[test]
    fn a_band_has_two_corners_and_a_flat_line_none() {
        let point = |hertz: f64, times: f64| Point { hertz, seen: vec![(times, 0.0)] };
        // A hump about 1 kHz: 3 dB down on either side of it.
        let hump: Vec<Point> = frequencies(1000.0).into_iter().map(|hertz| point(hertz, 1.0 / (1.0 + ((hertz / 1000.0).ln() * 2.0).powi(2)).sqrt())).collect();
        let found = corners(&hump, 0);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0] < 1000.0 && found[1] > 1000.0 && (found[0] * found[1] / 1e6 - 1.0).abs() < 0.02, "{found:?}");
        let flat: Vec<Point> = frequencies(1000.0).into_iter().map(|hertz| point(hertz, 0.5)).collect();
        assert!(corners(&flat, 0).is_empty());
        let plan = Plan {
            source: "VG1".to_owned(),
            amplitude: 1.0,
            set_to: 1000.0,
            channels: vec![0],
            hertz: frequencies(1000.0),
            device: 0,
            offset: 0.0,
            ohms: 50.0,
            nodes: vec![1],
        };
        assert_eq!(findings(&plan, &flat), ["CH1 shows the same at every frequency, to within a decibel: -6.0 dB."]);
        assert!(findings(&plan, &hump)[0].starts_with("CH1 is at its most at 1 kHz, 0.0 dB, and 3 dB below that at "), "{:?}", findings(&plan, &hump));
    }
}
