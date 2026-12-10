//! What is read off a part, as a meter reads it.
//!
//! A circuit that switches a thousand times a second is somewhere else in every frame: the
//! voltage across a motor on pulses, taken at the end of each frame, is 6 V in one, nothing
//! in the next and 4 V in the third, sixty times a second. No figure can be read that way,
//! and none of them is what a meter on that motor shows. A meter shows the mean; and on
//! alternating current, where the mean is nothing, the steady value that would heat a
//! resistor as much (RMS).
//!
//! So every part is listened to, frame by frame ([`Meter::hears`]). The solver keeps, for
//! every node and for the gauges that are clipped to the part (`kislap_sim::Gauge`), what
//! was read summed over time, and its square summed over time. From those two it is known
//! how far the part was spread *within* each frame, which no look at the end of a frame
//! can tell. That is weighed against how far the ends of the frames lie apart. A part that
//! can be followed, however fast it goes, does next to all of what it does from one frame
//! to the next; one that does as much within the frames as between them is somewhere
//! else every time it is looked at. Its figures are then the mean, or the RMS, of the last
//! moments, written anew five times a second. A part that can be followed is shown as it
//! is in this instant.

use crate::doc::{Doc, PartId, PartKind};
use crate::netlist::Netlist;
use crate::symbols::LEGS;
use kislap_sim::Gauge;
use std::collections::{HashMap, VecDeque};

/// How a figure was arrived at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum How {
    /// As it is in this instant.
    #[default]
    Now,
    /// The mean of the last moments: the circuit changes faster than can be followed.
    Mean,
    /// The root of the mean of its square: it swings both ways about nothing.
    Rms,
}

/// What the panel shows of a part.
#[derive(Clone, Copy, Debug)]
pub struct Read {
    /// Across it, V: from its first leg to its second, or from the collector to the
    /// emitter and from the drain to the source.
    pub volts: f32,
    pub volts_how: How,
    /// Into its first leg, A.
    pub amps: f32,
    pub amps_how: How,
    /// The heat, W.
    pub watts: f32,
    /// At each leg, V, and into each leg, A: means where `averaged`.
    pub leg_volts: [f32; LEGS],
    pub leg_amps: [f32; LEGS],
    pub averaged: bool,
}

impl Default for Read {
    fn default() -> Self {
        Self {
            volts: 0.0,
            volts_how: How::Now,
            amps: 0.0,
            amps_how: How::Now,
            watts: 0.0,
            leg_volts: [0.0; LEGS],
            leg_amps: [0.0; LEGS],
            averaged: false,
        }
    }
}

impl Read {
    /// A part that no meter listens to, as it is in this instant: across its first two
    /// legs, into its first.
    pub fn as_it_is(volts: &[f32; LEGS], amps: &[f32; LEGS], watts: f32) -> Self {
        Self {
            volts: volts[0] - volts[1],
            amps: amps[0],
            watts,
            leg_volts: *volts,
            leg_amps: *amps,
            ..Self::default()
        }
    }
}

/// Where a part is clipped to the solver: its two gauges, the first of which is across it
/// and the second into its first leg; for each leg its node and the pins of devices whose
/// currents go into it together; the two legs it is read across; and its devices, whose
/// heat is its heat.
#[derive(Clone, Debug)]
pub struct Clips {
    pub first: usize,
    pub legs: Vec<(usize, Vec<(usize, usize)>)>,
    pub across: (usize, usize),
    pub devices: Vec<usize>,
}

/// The gauges of a circuit, to give to the solver, and where each part's are: two for
/// every part that is one device of the solver or a unit of several. Boards and chips
/// have none: their pins say of themselves what they do.
pub fn gauges(doc: &Doc, netlist: &Netlist) -> (Vec<Gauge>, HashMap<PartId, Clips>) {
    let mut gauges = Vec::new();
    let mut clips = HashMap::new();
    for part in &doc.parts {
        let (legs, devices): (Vec<(usize, Vec<(usize, usize)>)>, Vec<usize>) = if let Some(&device) = netlist.part_device.get(&part.id) {
            let Some(found) = netlist.circuit.devices.get(device) else {
                continue;
            };
            (found.nodes.iter().enumerate().map(|(pin, &node)| (node, vec![(device, pin)])).collect(), vec![device])
        } else if let Some(link) = netlist.units.iter().find(|link| link.part == part.id) {
            let legs = link
                .nodes
                .iter()
                .enumerate()
                .map(|(pin, &node)| (node, link.attached.get(pin).cloned().unwrap_or_default()))
                .collect();
            // What the air is to a propeller is a device too, and no heat of the motor.
            let unheated = link.def.unheated();
            let devices = link.devices.iter().enumerate().filter(|(place, _)| !unheated.contains(place)).map(|(_, device)| *device).collect();
            (legs, devices)
        } else {
            continue;
        };
        // A transistor is read from its collector to its emitter, from its drain to its
        // source; everything else across its first two legs.
        let across = match part.kind {
            PartKind::Npn { .. } | PartKind::Pnp { .. } | PartKind::Nmos { .. } | PartKind::Pmos { .. } => (0, 2),
            _ => (0, 1),
        };
        if across.1 >= legs.len() {
            continue;
        }
        let first = gauges.len();
        gauges.push(Gauge::Between(legs[across.0].0, legs[across.1].0));
        gauges.push(Gauge::Into(legs[0].1.clone()));
        clips.insert(part.id, Clips { first, legs, across, devices });
    }
    (gauges, clips)
}

/// A leg of a part at the end of a frame: what is at it and what goes into it in that
/// instant, and what the solver has summed over time since the circuit began: its voltage,
/// the square of its voltage, and the current into it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Leg {
    pub volts: f64,
    pub amps: f64,
    pub flux: [f64; 2],
    pub charge: f64,
}

/// A part at the end of a frame.
#[derive(Clone, Copy, Debug)]
pub struct Frame<'a> {
    /// Seconds by the clock on the wall, and seconds of the circuit's own time.
    pub clock: f64,
    pub time: f64,
    /// Whether the circuit is running: one that is paused stands still, and is what it is.
    pub running: bool,
    /// Across it and into its first leg in this instant, and its heat as the panel has it.
    pub across: f64,
    pub through: f64,
    pub watts: f64,
    /// Summed over time since the circuit began: what is across it and the square of
    /// that, what goes into its first leg and the square of that, and its heat.
    pub sums: [f64; 5],
    pub legs: &'a [Leg],
}

/// The end of a frame, as it is kept to be compared with a later one.
#[derive(Clone, Debug)]
struct Mark {
    clock: f64,
    time: f64,
    sums: [f64; 5],
    /// For each leg: its voltage, the square of it, and the current into it, summed.
    legs: Vec<[f64; 3]>,
    /// What it was in that instant.
    ends: Ends,
}

/// What a part was at the end of a frame, in that instant.
#[derive(Clone, Copy, Debug)]
struct Ends {
    across: f64,
    through: f64,
    legs: [f64; LEGS],
}

/// The moments that the mean and the RMS are taken over, in seconds by the clock; and how
/// many frames there have to be in them before anything is made of them.
const WINDOW: f64 = 0.4;
const FRAMES: usize = 8;
/// The most frames that are kept, however fast the screen is.
const KEPT: usize = 160;
/// A figure that is a mean is written anew this often, in seconds.
const WRITTEN_EVERY: f64 = 0.2;
/// A part is too fast to follow when what it does within the frames comes to this share of
/// what it does from one frame to the next, and can be followed again below the second.
/// Pulses, ripple and the mains come to more than 0.7 of it or many times it; a wave of
/// ten hertz, a light that blinks five times a second and a capacitor that fills to less
/// than 0.25. Between the two it stays what it was.
const FAST_FROM: f64 = 0.55;
const SLOW_BELOW: f64 = 0.35;
/// The smallest spread that counts: a microvolt, a nanoampere; and three parts in ten
/// thousand of what is read, which no figure of three digits shows.
const LEAST_VOLTS: f64 = 1e-6;
const LEAST_AMPS: f64 = 1e-9;
const LEAST_SHARE: f64 = 3e-4;

/// What listens to one part.
#[derive(Clone, Debug, Default)]
pub struct Meter {
    marks: VecDeque<Mark>,
    fast: bool,
    /// What was last written of it as a mean, and when.
    shown: Option<(Read, f64)>,
    /// Whether the voltage and the current are shown as RMS: each stays as it is until
    /// its mean is clearly something, or clearly nothing.
    rms: [bool; 2],
}

impl Meter {
    /// Whether the part changes faster than can be followed.
    #[cfg(test)]
    pub fn fast(&self) -> bool {
        self.fast
    }

    /// The part as it is in this instant.
    fn now(frame: &Frame) -> Read {
        let mut read = Read {
            volts: frame.across as f32,
            amps: frame.through as f32,
            watts: frame.watts as f32,
            ..Read::default()
        };
        for (index, leg) in frame.legs.iter().enumerate().take(LEGS) {
            read.leg_volts[index] = leg.volts as f32;
            read.leg_amps[index] = leg.amps as f32;
        }
        read
    }

    fn mark(frame: &Frame) -> Mark {
        let mut legs = [0.0; LEGS];
        for (index, leg) in frame.legs.iter().enumerate().take(LEGS) {
            legs[index] = leg.volts;
        }
        Mark {
            clock: frame.clock,
            time: frame.time,
            sums: frame.sums,
            legs: frame.legs.iter().take(LEGS).map(|leg| [leg.flux[0], leg.flux[1], leg.charge]).collect(),
            ends: Ends {
                across: frame.across,
                through: frame.through,
                legs,
            },
        }
    }

    /// Takes in the end of a frame, and says what is to be shown of the part.
    pub fn hears(&mut self, frame: &Frame) -> Read {
        // Another circuit, or this one begun again: nothing that was heard holds.
        if self.marks.back().is_some_and(|last| frame.time < last.time || frame.clock < last.clock) {
            *self = Self::default();
        }
        let Some(last) = self.marks.back() else {
            self.marks.push_back(Self::mark(frame));
            return Self::now(frame);
        };
        if frame.time <= last.time {
            // The time of the circuit has not moved. Paused, it stands still, and is what
            // it is. Running, the solver has not got round to telling yet: that happens
            // between two frames on a computer that is slow or busy, and what was shown
            // stays, or a mean would be another figure for the length of one frame.
            return match self.shown {
                Some((read, _)) if frame.running && self.fast => read,
                _ => Self::now(frame),
            };
        }
        // The last moments, and one frame more than fits in them; on a screen that is
        // slow, as many frames as it takes to judge by, however long ago the first was.
        self.marks.push_back(Self::mark(frame));
        while self.marks.len() > FRAMES + 2 && (self.marks.len() > KEPT || self.marks.get(1).is_some_and(|second| frame.clock - second.clock >= WINDOW)) {
            self.marks.pop_front();
        }
        self.judge();
        if !self.fast {
            self.shown = None;
            return Self::now(frame);
        }
        if let Some((read, at)) = self.shown {
            if frame.clock - at < WRITTEN_EVERY {
                return read;
            }
        }
        let read = self.over_the_window(frame);
        self.shown = Some((read, frame.clock));
        read
    }

    /// Whether the part can be followed, from the moments that are kept: see the head of
    /// this file, and `FAST_FROM`.
    fn judge(&mut self) {
        let (Some(first), Some(last)) = (self.marks.front(), self.marks.back()) else {
            return;
        };
        let total = last.time - first.time;
        if self.marks.len() <= FRAMES || total <= 0.0 {
            return;
        }
        let frames = self.marks.len() as f64;
        // For one thing that is read: its sum and the sum of its square at a mark, and
        // what it was at that mark. Gives the share, or nothing where it stands still.
        let share = |sums: &dyn Fn(&Mark) -> [f64; 2], end: &dyn Fn(&Mark) -> f64, least: f64| -> Option<f64> {
            let mut within = 0.0;
            for (before, after) in self.marks.iter().zip(self.marks.iter().skip(1)) {
                let passed = after.time - before.time;
                if passed > 0.0 {
                    let (from, to) = (sums(before), sums(after));
                    within += ((to[1] - from[1]) - (to[0] - from[0]).powi(2) / passed).max(0.0);
                }
            }
            within /= total;
            let mean_square = ((sums(last)[1] - sums(first)[1]) / total).max(0.0);
            let floor = LEAST_SHARE * LEAST_SHARE * mean_square + least * least;
            if within <= floor {
                return None;
            }
            let mean = self.marks.iter().map(end).sum::<f64>() / frames;
            let between = self.marks.iter().map(|mark| (end(mark) - mean).powi(2)).sum::<f64>() / frames;
            Some(within / (between + floor))
        };
        let mut shares = vec![
            share(&|mark| [mark.sums[0], mark.sums[1]], &|mark| mark.ends.across, LEAST_VOLTS),
            share(&|mark| [mark.sums[2], mark.sums[3]], &|mark| mark.ends.through, LEAST_AMPS),
        ];
        for leg in 0..first.legs.len().min(last.legs.len()) {
            shares.push(share(
                &|mark| mark.legs.get(leg).map_or([0.0; 2], |sums| [sums[0], sums[1]]),
                &|mark| mark.ends.legs[leg],
                LEAST_VOLTS,
            ));
        }
        let most = shares.into_iter().flatten().fold(0.0, f64::max);
        if most >= FAST_FROM {
            self.fast = true;
        } else if most < SLOW_BELOW {
            self.fast = false;
        }
    }

    /// The means of the moments that are kept.
    fn over_the_window(&mut self, frame: &Frame) -> Read {
        let (Some(first), Some(last)) = (self.marks.front(), self.marks.back()) else {
            return Self::now(frame);
        };
        let passed = last.time - first.time;
        if passed <= 0.0 {
            return Self::now(frame);
        }
        let over = |index: usize| (last.sums[index] - first.sums[index]) / passed;
        let mut read = Read {
            watts: over(4) as f32,
            averaged: true,
            ..Read::default()
        };
        for index in 0..first.legs.len().min(last.legs.len()).min(LEGS) {
            read.leg_volts[index] = ((last.legs[index][0] - first.legs[index][0]) / passed) as f32;
            read.leg_amps[index] = ((last.legs[index][2] - first.legs[index][2]) / passed) as f32;
        }
        // The mean; or, where the mean is nothing beside what it swings by, the RMS. It
        // is the one until it is clearly the other.
        let figures = [(over(0), over(1), LEAST_VOLTS), (over(2), over(3), LEAST_AMPS)];
        let mut told = [(0.0, How::Mean); 2];
        for (which, (mean, mean_square, least)) in figures.into_iter().enumerate() {
            let rms = mean_square.max(0.0).sqrt();
            if rms <= least {
                self.rms[which] = false;
            } else if mean.abs() < 0.08 * rms {
                self.rms[which] = true;
            } else if mean.abs() > 0.12 * rms {
                self.rms[which] = false;
            }
            told[which] = if self.rms[which] { (rms, How::Rms) } else { (mean, How::Mean) };
        }
        read.volts = told[0].0 as f32;
        read.volts_how = told[0].1;
        read.amps = told[1].0 as f32;
        read.amps_how = told[1].1;
        read
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A part with one voltage across it and a resistor's current through it, watched at
    /// sixty frames a second while its circuit runs `speed` times as fast as the clock.
    struct Watched {
        meter: Meter,
        signal: fn(f64) -> f64,
        speed: f64,
        /// How many frames the screen shows in a second.
        pace: f64,
        frame: usize,
        /// Seconds by the clock, and seconds of the circuit.
        clock: f64,
        time: f64,
        sums: [f64; 5],
        /// What was shown at the end of every frame.
        reads: Vec<Read>,
    }

    const OHMS: f64 = 100.0;

    impl Watched {
        fn new(signal: fn(f64) -> f64, speed: f64) -> Self {
            Self {
                meter: Meter::default(),
                signal,
                speed,
                pace: 60.0,
                frame: 0,
                clock: 0.0,
                time: 0.0,
                sums: [0.0; 5],
                reads: Vec::new(),
            }
        }

        /// The same on a screen of another pace.
        fn at(mut self, pace: f64) -> Self {
            self.pace = pace;
            self
        }

        /// So many seconds by the clock.
        fn run(&mut self, seconds: f64) {
            let frames = (seconds * self.pace).round() as usize;
            for _ in 0..frames {
                // The frames are not all as long as each other: no screen is that even.
                let wobble = 1.0 + 0.07 * ((self.frame * 37 % 11) as f64 / 10.0 - 0.5);
                self.frame += 1;
                let from = self.time;
                let to = from + self.speed * wobble / self.pace;
                self.clock += wobble / self.pace;
                self.time = to;
                // What the solver does: sum over small steps.
                let steps = 4000;
                let step = (to - from) / f64::from(steps);
                let mut before = (self.signal)(from);
                for index in 1..=steps {
                    let now = (self.signal)(from + step * f64::from(index));
                    let (a, b) = (before, now);
                    let squares = (a * a + a * b + b * b) * step / 3.0;
                    self.sums[0] += 0.5 * (a + b) * step;
                    self.sums[1] += squares;
                    self.sums[2] += 0.5 * (a + b) / OHMS * step;
                    self.sums[3] += squares / (OHMS * OHMS);
                    self.sums[4] += squares / OHMS;
                    before = now;
                }
                let volts = (self.signal)(to);
                let legs = [
                    Leg {
                        volts,
                        amps: volts / OHMS,
                        flux: [self.sums[0], self.sums[1]],
                        charge: self.sums[2],
                    },
                    Leg {
                        volts: 0.0,
                        amps: -volts / OHMS,
                        flux: [0.0; 2],
                        charge: -self.sums[2],
                    },
                ];
                let read = self.meter.hears(&Frame {
                    clock: self.clock,
                    time: self.time,
                    running: true,
                    across: volts,
                    through: volts / OHMS,
                    watts: volts * volts / OHMS,
                    sums: self.sums,
                    legs: &legs,
                });
                self.reads.push(read);
            }
        }
    }

    fn pulses(time: f64) -> f64 {
        // A thousand a second, on for six tenths of each: 6 V and nothing.
        if (time * 1000.0).fract() < 0.6 {
            6.0
        } else {
            0.0
        }
    }

    fn mains(time: f64) -> f64 {
        311.0 * (std::f64::consts::TAU * 60.0 * time).sin()
    }

    fn slow_wave(time: f64) -> f64 {
        2.0 * (std::f64::consts::TAU * 1000.0 * time).sin()
    }

    fn slow_blink(time: f64) -> f64 {
        if (time * 2.0).fract() < 0.5 {
            5.0
        } else {
            0.0
        }
    }

    fn ripple(time: f64) -> f64 {
        5.0 + 0.02 * (std::f64::consts::TAU * 1000.0 * time).sin()
    }

    fn steady(_: f64) -> f64 {
        9.0
    }

    fn fast_blink(time: f64) -> f64 {
        if (time * 5.0).fract() < 0.5 {
            5.0
        } else {
            0.0
        }
    }

    fn slow_pulses(time: f64) -> f64 {
        // A 555 at a hundred hertz, high for two thirds of each round.
        if (time * 100.0).fract() < 0.66 {
            8.0
        } else {
            0.1
        }
    }

    fn filling(time: f64) -> f64 {
        // A capacitor through a resistor, a fifth of a second to two thirds.
        5.0 * (1.0 - (-time / 0.2).exp())
    }

    /// The figures that were shown from `from` seconds on: the least and the most.
    fn span(reads: &[Read], from: f64, figure: impl Fn(&Read) -> f32) -> (f32, f32) {
        let shown = &reads[(from * 60.0) as usize..];
        shown.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), read| (low.min(figure(read)), high.max(figure(read))))
    }

    #[test]
    fn pulses_are_read_as_their_mean_and_the_figure_stands_still() {
        let mut part = Watched::new(pulses, 1.0);
        part.run(3.0);
        assert!(part.meter.fast());
        // Known for what it is within a third of a second.
        assert!(part.reads[20].averaged, "after a third of a second it is still shown as it is in each instant");
        let (low, high) = span(&part.reads, 1.0, |read| read.volts);
        assert!((low - 3.6).abs() < 0.03 && (high - 3.6).abs() < 0.03, "6 V for six tenths of the time is 3.6 V: {low} to {high}");
        let last = part.reads.last().unwrap();
        assert_eq!((last.volts_how, last.amps_how), (How::Mean, How::Mean));
        assert!((last.amps - 0.036).abs() < 3e-4, "{} A", last.amps);
        // The heat is the mean of the square, not the square of the mean: 0.6 × 36 / 100.
        assert!((last.watts - 0.216).abs() < 2e-3, "{} W", last.watts);
        assert!((last.leg_volts[0] - 3.6).abs() < 0.03 && (last.leg_amps[1] + 0.036).abs() < 3e-4);
        // Written anew five times a second at the most: in two seconds, ten times.
        let changes = part.reads[60..].windows(2).filter(|pair| pair[0].volts != pair[1].volts).count();
        assert!(changes <= 11, "the figure changed {changes} times in two seconds");
        // As it was in each instant it would have been 6 V in one frame and nothing in another.
        let instants: Vec<f64> = (0..180).map(|frame| pulses(f64::from(frame) * 1.003 / 60.0)).collect();
        assert!(instants.contains(&6.0) && instants.contains(&0.0));
    }

    #[test]
    fn the_mains_are_read_as_their_rms() {
        let mut part = Watched::new(mains, 1.0);
        part.run(3.0);
        assert!(part.meter.fast());
        let last = part.reads.last().unwrap();
        assert_eq!((last.volts_how, last.amps_how), (How::Rms, How::Rms));
        let (low, high) = span(&part.reads, 1.0, |read| read.volts);
        assert!((low - 219.9).abs() < 1.5 && (high - 219.9).abs() < 1.5, "311 V at its crests is 220 V RMS: {low} to {high}");
        assert!((last.amps - 2.199).abs() < 0.015, "{} A", last.amps);
        assert!((last.watts - 483.6).abs() < 5.0, "{} W", last.watts);
        // The legs are means: nothing, on the mains.
        assert!(last.leg_volts[0].abs() < 12.0, "{} V", last.leg_volts[0]);
    }

    #[test]
    fn what_can_be_followed_is_shown_as_it_is() {
        // A wave of a thousand hertz slowed a thousand times, a light that blinks twice a
        // second, a capacitor that fills, and a battery.
        for (name, signal, speed) in [
            ("a slow wave", slow_wave as fn(f64) -> f64, 1e-3),
            ("a wave of three hertz", slow_wave, 3e-3),
            ("a blink", slow_blink, 1.0),
            ("a capacitor that fills", filling, 1.0),
            ("a battery", steady, 1.0),
        ] {
            let mut part = Watched::new(signal, speed);
            part.run(4.0);
            assert!(!part.meter.fast(), "{name} was taken for something too fast to follow");
            assert!(part.reads.iter().all(|read| !read.averaged && read.volts_how == How::Now), "{name}");
            let last = part.reads.last().unwrap();
            assert_eq!(last.volts, signal(part.time) as f32, "{name}");
        }
    }

    #[test]
    fn a_ripple_too_small_to_move_the_figure_much_is_still_averaged() {
        // Twenty millivolts on five volts, a thousand times a second: the last digit of
        // "5.00 V" would be another in every frame.
        let mut part = Watched::new(ripple, 1.0);
        part.run(3.0);
        assert!(part.meter.fast());
        let (low, high) = span(&part.reads, 1.0, |read| read.volts);
        assert!((low - 5.0).abs() < 2e-3 && (high - 5.0).abs() < 2e-3, "{low} to {high}");
        assert_eq!(part.reads.last().unwrap().volts_how, How::Mean);
    }

    #[test]
    fn a_circuit_that_stands_still_or_begins_again_is_shown_as_it_is() {
        let mut part = Watched::new(pulses, 1.0);
        part.run(1.0);
        assert!(part.meter.fast());
        // Paused: the time of the circuit does not move, the clock does.
        let legs = [Leg::default(); 2];
        let paused = Frame {
            clock: part.clock + 0.5,
            time: part.time,
            running: false,
            across: 6.0,
            through: 0.06,
            watts: 0.36,
            sums: part.sums,
            legs: &legs,
        };
        let read = part.meter.hears(&paused);
        assert_eq!((read.volts, read.volts_how, read.averaged), (6.0, How::Now, false));
        // Running, with nothing new from the solver since the last frame, as on a
        // computer that is busy: what was shown stays, and is no other figure for a frame.
        let waiting = Frame { running: true, ..paused };
        let read = part.meter.hears(&waiting);
        assert!(read.averaged && (read.volts - 3.6).abs() < 0.03, "{} V while the solver has nothing new to tell", read.volts);
        // Begun again: its time is nought, and nothing that was heard before holds.
        let again = Frame {
            clock: part.clock + 1.0,
            time: 0.0,
            running: true,
            sums: [0.0; 5],
            ..paused
        };
        let read = part.meter.hears(&again);
        assert!(!part.meter.fast());
        assert_eq!((read.volts, read.volts_how), (6.0, How::Now));
    }

    #[test]
    fn a_screen_that_is_slow_judges_by_as_many_frames() {
        // Twelve frames a second, as on a computer that has more to do than it can do:
        // fewer frames fall into the moments that are kept than it takes to judge by.
        // The moments are then as long as it takes, and the means the same.
        let mut part = Watched::new(pulses, 1.0).at(12.0);
        part.run(4.0);
        assert!(part.meter.fast(), "at twelve frames a second the pulses are not known for what they are");
        let last = part.reads.last().unwrap();
        assert!((last.volts - 3.6).abs() < 0.03 && last.volts_how == How::Mean, "{} V", last.volts);
        // And what can be followed at that pace still is: the wave slowed a thousand times.
        let mut part = Watched::new(slow_wave, 1e-3).at(12.0);
        part.run(6.0);
        assert!(!part.meter.fast() && part.reads.iter().all(|read| !read.averaged));
    }

    #[test]
    fn between_what_can_be_followed_and_what_cannot_a_part_stays_what_it_was() {
        // Thirty times a second is past following: the figure would be another in every
        // frame. Ten times a second can still be seen to come and go.
        for (name, signal, speed, fast) in [
            ("a wave of ten hertz", slow_wave as fn(f64) -> f64, 1e-2, false),
            ("a wave of thirty hertz", slow_wave, 3e-2, true),
            ("a blink of five hertz", fast_blink, 1.0, false),
            ("a hundred pulses a second", slow_pulses, 1.0, true),
        ] {
            let mut part = Watched::new(signal, speed);
            part.run(4.0);
            assert_eq!(part.meter.fast(), fast, "{name}");
            // And it did not go from the one to the other and back while it was watched.
            let turns = part.reads[30..].windows(2).filter(|pair| pair[0].averaged != pair[1].averaged).count();
            assert_eq!(turns, 0, "{name} was taken for the one and for the other by turns");
        }
    }
}
