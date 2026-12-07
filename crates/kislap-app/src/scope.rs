//! The oscilloscope: triggered sweeps, automatic vertical scale, measurements and a reading of
//! what each signal is.

use crate::app::App;
use crate::icons::{self, Icon};
use crate::live::{ScopeData, BINS_PER_DIV};
use crate::theme;
use egui::{Align2, Color32, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui};
use kislap_sim::{analyze, describe, format_si, WaveStats};

/// Seconds per division, in the 1-2-5 steps of a real instrument.
pub const TIMEBASES: [f64; 19] = [
    1e-6, 2e-6, 5e-6, 10e-6, 20e-6, 50e-6, 100e-6, 200e-6, 500e-6, 1e-3, 2e-3, 5e-3, 10e-3, 20e-3,
    50e-3, 0.1, 0.2, 0.5, 1.0,
];

const DIVISIONS_X: f32 = 10.0;
const DIVISIONS_Y: f32 = 8.0;

pub struct ScopeUi {
    /// Scope channel number of every recorded trace.
    pub channels: Vec<usize>,
    /// Sample number where the sweep on screen starts.
    sweep: Option<f64>,
    /// Start of the sweep before it, still glowing where the new one has not reached.
    previous: Option<f64>,
    volts_per_div: f32,
    center: f32,
    ranged: bool,
    /// The trace whose signal is described in words.
    pub selected: usize,
}

impl Default for ScopeUi {
    fn default() -> Self {
        Self {
            channels: Vec::new(),
            sweep: None,
            previous: None,
            volts_per_div: 1.0,
            center: 0.0,
            ranged: false,
            selected: 0,
        }
    }
}

impl ScopeUi {
    pub fn reset(&mut self) {
        self.sweep = None;
        self.previous = None;
        self.ranged = false;
    }
}

/// The next value of the 1-2-5 series at or above `value`.
fn nice_step(value: f32) -> f32 {
    let value = value.max(1e-9);
    let decade = 10f32.powf(value.log10().floor());
    let scaled = value / decade;
    let step = if scaled <= 1.0 {
        1.0
    } else if scaled <= 2.0 {
        2.0
    } else if scaled <= 5.0 {
        5.0
    } else {
        10.0
    };
    step * decade
}

fn middle(data: &ScopeData, trace: usize, sample: i64) -> Option<f32> {
    let index = sample - data.first;
    if index < 0 {
        return None;
    }
    data.channels
        .get(trace)?
        .get(index as usize)
        .map(|&(low, high)| 0.5 * (low + high))
}

/// The first place at or after `from` where the trace rises through `level`, having been
/// clearly below it first.
fn find_trigger(data: &ScopeData, from: f64, level: f32, band: f32) -> Option<f64> {
    let start = (from.ceil() as i64).max(data.first + 1);
    let mut armed = false;
    for sample in start..data.end() {
        let value = middle(data, 0, sample)?;
        if value < level - band {
            armed = true;
        } else if armed && value >= level {
            let before = middle(data, 0, sample - 1)?;
            let span = value - before;
            let part = if span.abs() > 1e-12 {
                ((level - before) / span).clamp(0.0, 1.0)
            } else {
                0.0
            };
            return Some((sample - 1) as f64 + part as f64);
        }
    }
    None
}

/// The sweep that should be on screen now, and the one before it. `sweep` is where the one
/// on screen begins and `end` the newest sample, both counted in samples; `window` is how
/// many a screen holds, and `patience` for how many a finished sweep is held while its
/// trigger is waited for.
fn next_sweep(mut sweep: f64, mut previous: Option<f64>, end: f64, window: f64, patience: f64, trigger: impl Fn(f64) -> Option<f64>) -> (f64, Option<f64>) {
    for _ in 0..16 {
        if end < sweep + window {
            break;
        }
        // Far behind: skip to the newest part instead of replaying every sweep.
        let from = if end - (sweep + window) > 3.0 * window {
            end - 2.2 * window
        } else {
            sweep + window
        };
        match trigger(from) {
            Some(next) => {
                previous = Some(sweep);
                sweep = next;
            }
            // Nothing to trigger on for as long as it is worth waiting: run free.
            None if end >= from + patience => {
                previous = Some(sweep);
                sweep = from;
            }
            None => break,
        }
    }
    (sweep, previous)
}

impl App {
    pub(crate) fn scope_ui(&mut self, ui: &mut Ui) {
        let data = self.sim.scope();
        let traces = data.channels.len().min(self.scope.channels.len());
        let window = (DIVISIONS_X as f64) * BINS_PER_DIV;
        let end = data.end() as f64;
        let first = data.first as f64;
        let live = self.is_live() && traces > 0 && data.len() > 2;
        // The oscilloscope on Kisla's bench shows the same signal, very small: the newest
        // of the first trace, about its middle.
        self.lab.trace = [0.0; 10];
        if live {
            let channel = &data.channels[0];
            let newest: Vec<f32> = channel
                .iter()
                .skip(channel.len().saturating_sub(120))
                .map(|&(low, high)| 0.5 * (low + high))
                .collect();
            let (low, high) = newest
                .iter()
                .fold((f32::MAX, f32::MIN), |(low, high), value| (low.min(*value), high.max(*value)));
            let swing = high - low;
            if swing > 1e-6 && newest.len() >= 10 {
                for (step, value) in self.lab.trace.iter_mut().enumerate() {
                    let at = step * (newest.len() - 1) / 9;
                    *value = ((newest[at] - 0.5 * (low + high)) / (0.5 * swing)).clamp(-1.0, 1.0);
                }
            }
        }

        // Measurements over the newest two screens of every trace.
        let recent = (2.0 * window) as usize;
        let stats: Vec<WaveStats> = (0..traces)
            .map(|trace| {
                let channel = &data.channels[trace];
                let samples: Vec<f32> = channel
                    .iter()
                    .skip(channel.len().saturating_sub(recent))
                    .map(|&(low, high)| 0.5 * (low + high))
                    .collect();
                analyze(&samples, data.bin)
            })
            .collect();

        // A carrier too fast for this sweep fills every column of the screen from its lowest
        // to its highest point. Its middle says nothing; its envelope says everything: how
        // large it is, and whether something slower is riding on it.
        let dense: Vec<Option<(f64, WaveStats)>> = (0..traces)
            .map(|trace| {
                let channel = &data.channels[trace];
                let bins: Vec<(f32, f32)> = channel
                    .iter()
                    .skip(channel.len().saturating_sub(recent))
                    .copied()
                    .collect();
                if bins.len() < 16 {
                    return None;
                }
                let span = bins.iter().map(|(low, high)| (high - low) as f64).sum::<f64>()
                    / bins.len() as f64;
                if span <= 2.5 * stats[trace].peak_to_peak.max(1e-4) {
                    return None;
                }
                let low = bins.iter().map(|bin| bin.0).fold(f32::INFINITY, f32::min) as f64;
                let high = bins.iter().map(|bin| bin.1).fold(f32::NEG_INFINITY, f32::max) as f64;
                let envelope: Vec<f32> = bins.iter().map(|(low, high)| 0.5 * (high - low)).collect();
                Some((high - low, analyze(&envelope, data.bin)))
            })
            .collect();
        // The tone on a modulated carrier, if its envelope moves in a rhythm.
        let riding = |envelope: &WaveStats| -> Option<f64> {
            envelope
                .frequency
                .filter(|_| envelope.peak_to_peak > 0.15 * envelope.mean.abs())
        };

        // Triggering on the first trace, at the middle of its swing.
        if live {
            let (level, band) = stats
                .first()
                .map(|stats| {
                    (
                        0.5 * (stats.min + stats.max) as f32,
                        0.08 * stats.peak_to_peak as f32,
                    )
                })
                .unwrap_or((0.0, 0.0));
            let can_trigger = band > 1e-4;
            let trigger = |from: f64| -> Option<f64> {
                if can_trigger {
                    find_trigger(&data, from, level, band)
                } else {
                    None
                }
            };
            // How long a finished sweep is held while its trigger is waited for. A signal
            // that repeats is worth the wait, at most a whole screen: its next sweep then
            // begins where the last one did, and the picture stands still. One that does
            // not repeat has no such place, and a slow sweep is drawn as it happens: its
            // next sweep begins where the last one ended, so that what the signal does
            // next is seen at once, and not a screen later.
            let sweep_seconds = window * data.bin / self.doc.speed.max(1e-12);
            let repeats = stats.first().is_some_and(|stats| stats.frequency.is_some());
            let patience = if sweep_seconds > 0.35 && !repeats { 0.0 } else { window };
            let valid = self
                .scope
                .sweep
                .is_some_and(|start| start >= first && start <= end);
            if !valid {
                self.scope.sweep = Some(trigger(first).unwrap_or((end - window).max(first)));
                self.scope.previous = None;
            }
            if let Some(start) = self.scope.sweep {
                let (sweep, previous) = next_sweep(start, self.scope.previous, end, window, patience, trigger);
                self.scope.sweep = Some(sweep);
                self.scope.previous = previous;
            }
        }

        let panel = ui.available_size();
        let layout = egui::Layout::left_to_right(egui::Align::Min);
        ui.allocate_ui_with_layout(panel, layout, |ui| {
            let side = 262.0;
            let screen_size = egui::vec2((panel.x - side - 8.0).max(120.0), panel.y);
            let (screen, _) = ui.allocate_exact_size(screen_size, Sense::hover());
            self.draw_scope_screen(ui, screen, &data, traces, live);

            ui.vertical(|ui| {
                ui.set_width(side);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Oscilloscope")
                            .font(theme::heading(15.5))
                            .color(Color32::WHITE),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let index = TIMEBASES
                            .iter()
                            .position(|&base| base >= self.doc.timebase * 0.999)
                            .unwrap_or(TIMEBASES.len() - 1);
                        ui.spacing_mut().item_spacing.x = 4.0;
                        if icons::step(
                            ui,
                            Icon::Right,
                            "Slower sweep: more time on screen",
                            index + 1 < TIMEBASES.len(),
                        )
                        .clicked()
                        {
                            self.set_timebase(TIMEBASES[index + 1]);
                        }
                        ui.label(
                            RichText::new(format!("{}/div", format_si(self.doc.timebase, "s")))
                                .font(theme::mono_medium(12.0))
                                .color(theme::TEXT),
                        );
                        if icons::step(
                            ui,
                            Icon::Left,
                            "Faster sweep: less time on screen",
                            index > 0,
                        )
                        .clicked()
                        {
                            self.set_timebase(TIMEBASES[index - 1]);
                        }
                    });
                });

                if traces == 0 {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(
                            "No probes yet. Press P, then click a wire to see its voltage \
                             here. Up to four channels.",
                        )
                        .color(theme::TEXT_DIM),
                    );
                    return;
                }
                self.scope.selected = self.scope.selected.min(traces - 1);
                for trace in 0..traces {
                    let channel = self.scope.channels[trace];
                    let color = theme::CHANNELS[channel % theme::CHANNELS.len()];
                    let stats = &stats[trace];
                    let selected = self.scope.selected == trace;
                    let (row, response) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 19.0),
                        Sense::click(),
                    );
                    if selected {
                        ui.painter().rect_filled(row, 5.0, theme::PANEL_RAISED);
                    }
                    let chip = Rect::from_min_size(
                        row.left_top() + egui::vec2(2.0, 2.0),
                        egui::vec2(34.0, 15.0),
                    );
                    ui.painter().rect_filled(chip, 3.0, color);
                    ui.painter().text(
                        chip.center(),
                        Align2::CENTER_CENTER,
                        format!("CH{}", channel + 1),
                        theme::heading_bold(12.5),
                        theme::CANVAS,
                    );
                    let mean = if stats.mean.abs() < 0.004 * stats.peak_to_peak {
                        0.0
                    } else {
                        stats.mean
                    };
                    // Each figure in a place of one width, with room for a minus sign
                    // before the first: when one of them gains a letter or loses its
                    // sign, the others stay where they are.
                    let mean = kislap_sim::format_reading(mean, "V");
                    let (sign, mean) = match mean.trim_start().strip_prefix('-') {
                        Some(figure) => ("-", figure),
                        None => ("", mean.trim_start()),
                    };
                    let mut text = format!("{sign}{mean:<7}  {:<9}", kislap_sim::format_reading(stats.peak_to_peak, "Vpp").trim_start());
                    if let Some(frequency) = stats.frequency {
                        text.push_str(&format!("  {}", kislap_sim::format_reading(frequency, "Hz").trim_start()));
                    }
                    if let Some((swing, envelope)) = &dense[trace] {
                        let swing = kislap_sim::format_reading(*swing, "Vpp");
                        text = match riding(envelope) {
                            Some(tone) => format!("{:<9}  AM {}", swing.trim_start(), kislap_sim::format_reading(tone, "Hz").trim_start()),
                            None => format!("{:<9}  fast", swing.trim_start()),
                        };
                    }
                    let figures = ui.painter().layout_job(theme::signed(&text, theme::mono(11.5), theme::TEXT));
                    ui.painter().galley(
                        row.left_center() + egui::vec2(42.0, -0.5 * figures.size().y),
                        figures,
                        theme::TEXT,
                    );
                    if response
                        .on_hover_text("Mean, peak to peak and frequency. Click to describe this channel.")
                        .clicked()
                    {
                        self.scope.selected = trace;
                    }
                }
                ui.add_space(3.0);
                let trace = self.scope.selected;
                let channel = self.scope.channels[trace];
                ui.label(
                    RichText::new(format!("What channel {} shows", channel + 1))
                        .font(theme::medium(12.0))
                        .color(theme::TEXT_DIM),
                );
                let reading = match (&dense[trace], live) {
                    (_, false) => "Waiting for the circuit to run.".to_owned(),
                    (Some((swing, envelope)), _) => match riding(envelope) {
                        Some(tone) => format!(
                            "A radio signal: a carrier too fast to see at this sweep, whose \
                             strength rises and falls {} times a second. That rhythm is what \
                             it carries. It swings {} from top to bottom.",
                            if tone < 10_000.0 {
                                format!("{tone:.0}")
                            } else {
                                format_si(tone, "").trim().to_owned()
                            },
                            format_si(*swing, "V")
                        ),
                        None => format!(
                            "A signal too fast to follow at this sweep: {} from top to bottom. \
                             Press < for a faster sweep to see its shape.",
                            format_si(*swing, "V")
                        ),
                    },
                    (None, _) => describe(&stats[trace], "V"),
                };
                // What is measured changes all the time: the sentence is written anew a
                // few times a second, and keeps its height while it does.
                crate::inspector::live_text(ui, reading, theme::body(12.0), None, theme::TEXT);
            });
        });
    }

    fn draw_scope_screen(&mut self, ui: &mut Ui, screen: Rect, data: &ScopeData, traces: usize, live: bool) {
        let painter = ui.painter().with_clip_rect(screen);
        painter.rect_filled(screen, 10.0, Color32::from_rgb(5, 5, 6));
        let window = (DIVISIONS_X as f64) * BINS_PER_DIV;
        let plot = Rect::from_min_max(
            screen.min + egui::vec2(44.0, 8.0),
            screen.max - egui::vec2(8.0, 18.0),
        );
        let end = data.end() as f64;

        // What part of the record is on screen.
        // A slow sweep is drawn as it happens, with the previous one still showing ahead of it;
        // a fast one is shown whole, so that the picture stands still.
        let sweep_seconds = window * data.bin / self.doc.speed.max(1e-12);
        let slow = sweep_seconds > 0.35;
        let mut bright: Option<(f64, f64)> = None;
        let mut dim: Option<(f64, f64)> = None;
        if let (true, Some(start)) = (live, self.scope.sweep) {
            let reached = end.min(start + window);
            if slow {
                bright = Some((start, reached));
                dim = self
                    .scope
                    .previous
                    .map(|previous| (previous + (reached - start), previous + window));
            } else if end >= start + window {
                bright = Some((start, start + window));
            } else if let Some(previous) = self.scope.previous {
                bright = Some((previous, previous + window));
            } else {
                bright = Some((start, reached));
            }
        }

        // Vertical scale: fits what is on screen, and changes only when it has to.
        let mut low = f32::INFINITY;
        let mut high = f32::NEG_INFINITY;
        for range in [bright, dim].into_iter().flatten() {
            for trace in 0..traces {
                let from = (range.0.floor() as i64 - data.first).max(0) as usize;
                let to = ((range.1.ceil() as i64 - data.first).max(0) as usize)
                    .min(data.channels[trace].len());
                for &(bin_low, bin_high) in data.channels[trace].range(from.min(to)..to) {
                    low = low.min(bin_low);
                    high = high.max(bin_high);
                }
            }
        }
        if low.is_finite() && high.is_finite() {
            // A steady level is not magnified until only rounding noise is left to see.
            let floor = (0.05 * high.abs().max(low.abs())).max(1e-3);
            let needed = nice_step((high - low).max(floor) / 6.0);
            let top = self.scope.center + 4.0 * self.scope.volts_per_div;
            let bottom = self.scope.center - 4.0 * self.scope.volts_per_div;
            let overflow = high > top || low < bottom;
            let wasteful = needed < self.scope.volts_per_div / 2.2;
            if !self.scope.ranged || overflow || wasteful {
                self.scope.volts_per_div = needed;
                self.scope.center = ((0.5 * (high + low)) / needed).round() * needed;
                self.scope.ranged = true;
            }
        }
        let volts_per_div = self.scope.volts_per_div;
        let center = self.scope.center;
        let y_of = |volts: f32| -> f32 {
            plot.center().y - (volts - center) / volts_per_div * plot.height() / DIVISIONS_Y
        };

        // Graticule.
        let line = Stroke::new(1.0, Color32::from_rgb(30, 30, 34));
        let axis = Stroke::new(1.0, Color32::from_rgb(52, 52, 58));
        for division in 0..=(DIVISIONS_X as i32) {
            let x = plot.left() + plot.width() * division as f32 / DIVISIONS_X;
            let stroke = if division == 5 { axis } else { line };
            painter.line_segment([Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())], stroke);
        }
        for division in 0..=(DIVISIONS_Y as i32) {
            let y = plot.top() + plot.height() * division as f32 / DIVISIONS_Y;
            let stroke = if division == 4 { axis } else { line };
            painter.line_segment([Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)], stroke);
            if division % 2 == 0 {
                let volts = center + (4.0 - division as f32) * volts_per_div;
                painter.text(
                    Pos2::new(plot.left() - 5.0, y),
                    Align2::RIGHT_CENTER,
                    format_si(volts as f64, "V"),
                    theme::mono(9.5),
                    theme::TEXT_FAINT,
                );
            }
        }
        // Zero volts.
        let zero = y_of(0.0);
        if zero > plot.top() && zero < plot.bottom() {
            painter.add(Shape::dashed_line(
                &[Pos2::new(plot.left(), zero), Pos2::new(plot.right(), zero)],
                Stroke::new(1.0, Color32::from_rgb(92, 92, 102)),
                4.0,
                4.0,
            ));
        }
        painter.rect_stroke(plot, 0.0, axis, StrokeKind::Inside);

        // Traces.
        let trace_painter = painter.with_clip_rect(plot);
        for (range, strength) in [(dim, 0.28f32), (bright, 1.0)] {
            let Some((from, to)) = range else {
                continue;
            };
            // The dim remainder of the previous sweep lines up with where it was drawn.
            let origin = if strength < 1.0 {
                self.scope.previous.unwrap_or(from)
            } else {
                from
            };
            for trace in 0..traces {
                let channel = self.scope.channels[trace];
                let color = theme::CHANNELS[channel % theme::CHANNELS.len()];
                let mut points: Vec<Pos2> = Vec::new();
                let mut last_y = f32::NAN;
                // Samples that fall into the same column of pixels are drawn as one point, or
                // as one vertical stroke from their lowest to their highest value. A thousand
                // samples then make a few hundred points, and no part of the line is drawn
                // over itself.
                let mut emit = |x: f32, top: f32, bottom: f32| {
                    if bottom - top < 1.0 {
                        last_y = 0.5 * (top + bottom);
                        points.push(Pos2::new(x, last_y));
                    } else if (last_y - top).abs() < (last_y - bottom).abs() {
                        points.push(Pos2::new(x, top));
                        points.push(Pos2::new(x, bottom));
                        last_y = bottom;
                    } else {
                        points.push(Pos2::new(x, bottom));
                        points.push(Pos2::new(x, top));
                        last_y = top;
                    }
                };
                let mut column: Option<(i32, f32, f32, f32)> = None;
                let start = (from.floor() as i64).max(data.first);
                let stop = (to.ceil() as i64).min(data.end());
                for sample in start..stop {
                    let Some(&(bin_low, bin_high)) = data.channels[trace].get((sample - data.first) as usize)
                    else {
                        break;
                    };
                    let x = plot.left()
                        + ((sample as f64 + 0.5 - origin) / window) as f32 * plot.width();
                    let (y_a, y_b) = (y_of(bin_low), y_of(bin_high));
                    let (top, bottom) = (y_a.min(y_b), y_a.max(y_b));
                    let index = ((x - plot.left()) / 1.25).floor() as i32;
                    match &mut column {
                        Some((current, _, column_top, column_bottom)) if *current == index => {
                            *column_top = column_top.min(top);
                            *column_bottom = column_bottom.max(bottom);
                        }
                        _ => {
                            if let Some((_, at, column_top, column_bottom)) = column.take() {
                                emit(at, column_top, column_bottom);
                            }
                            column = Some((index, x, top, bottom));
                        }
                    }
                }
                if let Some((_, at, column_top, column_bottom)) = column {
                    emit(at, column_top, column_bottom);
                }
                if points.len() < 2 {
                    continue;
                }
                let head = points[points.len() - 1];
                trace_painter.add(Shape::line(
                    points.clone(),
                    Stroke::new(4.6, theme::with_alpha(color, 0.13 * strength)),
                ));
                trace_painter.add(Shape::line(
                    points,
                    Stroke::new(1.6, theme::with_alpha(color, strength)),
                ));
                if slow && strength >= 1.0 && self.running {
                    // The beam itself.
                    theme::glow(&trace_painter, head, 9.0, color, 0.8);
                }
            }
        }

        // Scale readouts.
        painter.text(
            Pos2::new(plot.left() + 2.0, screen.bottom() - 9.0),
            Align2::LEFT_CENTER,
            format!(
                "{}/div    {}/div",
                format_si(self.doc.timebase, "s"),
                format_si(volts_per_div as f64, "V")
            ),
            theme::mono(10.0),
            theme::TEXT_DIM,
        );
        let status = if !live {
            "no signal"
        } else if !self.running {
            "stopped"
        } else if slow {
            "sweeping"
        } else {
            "triggered"
        };
        painter.text(
            Pos2::new(plot.right() - 2.0, screen.bottom() - 9.0),
            Align2::RIGHT_CENTER,
            status,
            theme::mono(10.0),
            if live && self.running {
                theme::GREEN
            } else {
                theme::TEXT_FAINT
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[test]
    fn the_scale_steps_are_one_two_five() {
        assert_eq!(nice_step(0.8), 1.0);
        assert_eq!(nice_step(1.3), 2.0);
        assert_eq!(nice_step(3.0), 5.0);
        assert_eq!(nice_step(7.0), 10.0);
        assert!((nice_step(0.03) - 0.05).abs() < 1e-6);
    }

    #[test]
    fn the_trigger_finds_rising_crossings_only() {
        // A sine of period 100 samples: it rises through zero at 0, 100, 200.
        let samples: VecDeque<(f32, f32)> = (0..300)
            .map(|index| {
                let value = (index as f32 / 100.0 * std::f32::consts::TAU).sin();
                (value, value)
            })
            .collect();
        let data = ScopeData {
            bin: 1e-5,
            first: 0,
            channels: vec![samples],
        };
        let first = find_trigger(&data, 10.0, 0.0, 0.1).unwrap();
        assert!((first - 100.0).abs() < 0.6, "first trigger at {first}");
        let second = find_trigger(&data, first + 60.0, 0.0, 0.1).unwrap();
        assert!((second - 200.0).abs() < 0.6, "second trigger at {second}");
    }

    #[test]
    fn a_finished_sweep_is_held_for_its_trigger_no_longer_than_it_is_worth() {
        let window = 1000.0;
        let never = |_: f64| None;
        // A signal that repeats: the sweep that is over is held for its trigger, and
        // after a whole screen without one the next begins where it ended.
        assert_eq!(next_sweep(0.0, None, 999.0, window, window, never), (0.0, None), "it is not over yet");
        assert_eq!(next_sweep(0.0, None, 1500.0, window, window, never), (0.0, None), "held");
        assert_eq!(next_sweep(0.0, None, 2000.0, window, window, never), (1000.0, Some(0.0)), "free");
        // The trigger comes while it is held: the next sweep begins there.
        let at = |place: f64| move |from: f64| (place >= from).then_some(place);
        assert_eq!(next_sweep(0.0, None, 1400.0, window, window, at(1300.0)), (1300.0, Some(0.0)));
        // A slow sweep of a signal that does not repeat is not held at all: what the
        // signal does next is drawn as it happens.
        assert_eq!(next_sweep(0.0, None, 1000.0, window, 0.0, never), (1000.0, Some(0.0)));
        assert_eq!(next_sweep(0.0, None, 1001.0, window, 0.0, never), (1000.0, Some(0.0)));
        assert_eq!(next_sweep(1000.0, Some(0.0), 1500.0, window, 0.0, never), (1000.0, Some(0.0)));
        // Far behind, as after the window was hidden: straight to the newest part.
        let (sweep, previous) = next_sweep(0.0, None, 9000.0, window, 0.0, never);
        assert!((8000.0..=9000.0).contains(&sweep) && previous.is_some(), "{sweep}");
    }
}
