//! What a unit does beside the solver: the latch of a 555, the armature of a relay, a
//! thyristor that stays on until its current stops, a filament that warms up.
//!
//! The solver knows resistors, sources, switches and junctions. A part with a memory is made
//! of those (`units.rs`) and of a few lines here that look at it after every step of the
//! solver and throw its switches. Where the moment matters (a 555 is a clock) it says when
//! it expects to have to act, and the solver is made to stop exactly there.

use crate::doc::PartId;
use crate::netlist::Netlist;
use crate::units::{self, Model, UnitDef};
use kislap_sim::{DeviceKind, Simulator, Waveform};
use std::collections::HashMap;

/// What a unit shows of itself: eight figures whose meaning its family fixes.
///
/// - 555: whether its output is high, whether its discharge leg conducts, whether it has
///   enough supply to work; and, while it goes round, how much of the time its output is
///   high and how long a round takes.
/// - Relay: where its armature is (0 at rest, 1 pulled in, between while it moves), and
///   the current in its coil.
/// - Thyristor: whether it is on; and, while it goes round, how much of the time it is on
///   and how long a round takes.
/// - Lamp: how bright it is (1 at its voltage), how much of its power it has, its
///   resistance now; and its light and its power as they are on average.
///
/// What is on in one moment and off in the next is told twice: as it is now, and how it
/// divides its time ([`Rounds`]). `units.rs` names the figures (`TIMER_SHARE` and so on).
pub type Shown = [f32; 8];

/// A share as it is told: in whole per cent, and another only when it has moved by most
/// of one. A figure that lies on the edge between two would otherwise be the one in this
/// moment and the other in the next.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Told(f64);

impl Told {
    /// As it was told before.
    fn of(share: f32) -> Self {
        let percent = (100.0 * f64::from(share)).round();
        Told(if percent.is_finite() { percent } else { 0.0 })
    }

    fn hears(&mut self, share: f64) {
        let percent = 100.0 * share;
        if (percent - self.0).abs() > 0.75 {
            self.0 = percent.round();
        }
    }

    fn share(self) -> f32 {
        (self.0 / 100.0) as f32
    }
}

/// How something that goes on and off divides its time: how much of it it is on, and how
/// long one round takes, from one coming on to the next. It is measured in the time of the
/// circuit, between the moments at which the part is switched, and so it is exact. What is
/// seen of a part sixty times a second says nothing of one that switches a hundred times
/// in that second: each look finds it on or off as it happens, and a figure made of such
/// looks is another one every time.
#[derive(Clone, Copy, Debug, Default)]
struct Rounds {
    /// When it last came on, and for how long it then stayed on, once it has gone off.
    rose: Option<f64>,
    stayed: Option<f64>,
    /// How much of each of the last rounds it was on, the newest last, and how many of
    /// them there are. A TRIAC is not on for quite as long one way round as the other:
    /// the mean of two rounds, or of four, is the same from one round to the next.
    shares: [f64; 4],
    count: usize,
    /// How long the last round took, s. Nothing while it does not go round.
    round: f64,
    told: Told,
}

impl Rounds {
    /// As it was told in the circuit before this one, which goes on from there.
    fn after(share: f32, round: f32) -> Self {
        let round = f64::from(round);
        if round.is_finite() && round > 0.0 {
            Self { round, told: Told::of(share), ..Self::default() }
        } else {
            Self::default()
        }
    }

    /// It has just come on, or gone off, at this moment.
    fn turned(&mut self, on: bool, now: f64) {
        if !on {
            if let Some(rose) = self.rose {
                self.stayed = Some(now - rose);
            }
            return;
        }
        if let (Some(rose), Some(stayed)) = (self.rose, self.stayed) {
            let round = now - rose;
            if round > 0.0 {
                if self.count == self.shares.len() {
                    self.shares.rotate_left(1);
                    self.count -= 1;
                }
                self.shares[self.count] = (stayed / round).clamp(0.0, 1.0);
                self.count += 1;
                self.round = round;
                // Over two rounds or over four, so that the two ways round count alike.
                let over = match self.count {
                    1 => 1,
                    2 | 3 => 2,
                    _ => 4,
                };
                let mean = self.shares[self.count - over..self.count].iter().sum::<f64>() / over as f64;
                self.told.hears(mean);
            }
        }
        self.rose = Some(now);
        self.stayed = None;
    }

    /// Nothing has switched it since `since`. After much longer than a round takes it does
    /// not go round any more, and nothing is told of rounds.
    fn waited(&mut self, since: f64, now: f64) {
        if self.round > 0.0 && now - since > 3.0 * self.round {
            *self = Self::default();
        }
    }

    /// How much of the time it is on, and how long a round takes: nothing where it does
    /// not go round.
    fn shown(&self) -> (f32, f32) {
        if self.round > 0.0 {
            (self.told.share(), self.round as f32)
        } else {
            (0.0, 0.0)
        }
    }
}

/// A unit as the simulation needs it.
#[derive(Clone, Debug)]
pub struct UnitSetup {
    pub def: &'static UnitDef,
    /// The solver's nodes of its pins, and of the points inside it.
    pub nodes: Vec<usize>,
    pub inner: Vec<usize>,
    /// Its devices, in the order `units::build` makes them. None for a burnt part.
    pub devices: Vec<usize>,
    /// What it showed in the circuit before this one: it goes on from there.
    pub was: Option<Shown>,
    /// What has been set on it: how a sensor is held and moved.
    pub set: Vec<f64>,
    /// A number of its own, from which the small errors of a sensor come: no two are alike.
    pub seed: u64,
    /// For a speed controller, the brushless motor on its outputs; for that motor, the
    /// controller.
    pub mate: Option<Mated>,
    /// For a radio, the Arduino whose bus it is on, and whether some board has the wire
    /// beside its bus on a pin and tells it of that wire.
    pub host: Option<crate::radiolive::Host>,
    pub wire_told: bool,
    /// How warm the room is, °C, where parts drift as they warm: a cell is as warm.
    pub celsius: Option<f64>,
}

/// A speed controller and the brushless motor on its outputs, as each needs the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mated {
    /// How many of the three wires join them, and which way the motor turns.
    pub wires: u8,
    pub way: f64,
    /// The solver's nodes of the shaft of the motor and of the point its windings meet in.
    pub shaft: usize,
    pub star: usize,
}

/// Every unit of a circuit as the simulation needs it. `was` is what each showed last.
pub fn unit_setups(netlist: &Netlist, was: &HashMap<PartId, Shown>) -> Vec<UnitSetup> {
    netlist
        .units
        .iter()
        .map(|link| UnitSetup {
            def: link.def,
            nodes: link.nodes.clone(),
            inner: link.inner.clone(),
            devices: link.devices.clone(),
            was: was.get(&link.part).copied(),
            set: link.set.clone(),
            seed: u64::from(link.part),
            mate: link.mate.and_then(|mate| {
                let other = netlist.units.get(mate.unit)?;
                let motor = if matches!(link.def.model, Model::Esc { .. }) { other } else { link };
                Some(Mated {
                    wires: mate.wires,
                    way: mate.way,
                    shaft: *motor.inner.get(units::BRUSHLESS_SHAFT)?,
                    star: *motor.inner.get(units::BRUSHLESS_STAR)?,
                })
            }),
            host: link.host.map(|host| crate::radiolive::Host {
                board: host.board,
                select: host.select.map(kislap_avr::Avr::place_of),
                wire: host.wire.map(kislap_avr::Avr::place_of),
                alone: host.alone,
                bus: host.bus.map(kislap_avr::Avr::place_of),
            }),
            wire_told: link.wire_told,
            celsius: netlist.room,
        })
        .collect()
}

/// How long the armature of a relay takes to pull in and to fall back, s.
const OPERATE: f64 = 8e-3;
const RELEASE: f64 = 4e-3;
/// How near to its mark a thyristor is fired, as a share of the mark: the moment it is
/// guessed to get there is met to within this.
const NEAR_ENOUGH: f64 = 1e-4;
/// How soon after a thyristor has switched the circuit is looked at again, s.
const AT_ONCE: f64 = 1e-6;
/// How much heat a filament holds, as the seconds its rated power would take to bring it
/// from nothing to its working temperature.
const FILAMENT: f64 = 0.15;
/// The temperature of a cold filament as a share of its working one, counted from absolute
/// zero: room temperature against 2500 K or so. Its resistance, which goes with the 1.2th
/// power of that, is then a twelfth of what it is hot.
const COLD: f64 = 0.126;
/// Over how long the light and the power of a lamp are taken on average, s of the circuit:
/// three waves of the mains.
const MEAN_OVER: f64 = 0.05;

/// How bright a filament is at this heat: 1 at its voltage. Its light goes with about the
/// eighth power of its temperature, and what it gives off as heat with the fourth: a
/// little less voltage is much less light. A third of the way up it does not glow yet.
fn light_of(heat: f64) -> f64 {
    let above = ((heat - COLD) / (1.0 - COLD)).max(0.0);
    if above < 0.3 {
        0.0
    } else {
        heat.powi(8).min(4.0)
    }
}

pub enum Unit {
    /// Nothing to look after: the solver does all of it.
    Still,
    Timer(Timer),
    Relay(Relay),
    Latch(Latch),
    Lamp(Lamp),
    Microphone(Microphone),
    Cell(Cell),
    Motion(Box<MotionUnit>),
    Motor(Motor),
    Driver(Box<Driver>),
    Servo(Box<Servo>),
    RelayBoard(RelayBoard),
    Fet(Fet),
    Stepper(Box<Stepper>),
    Sinks(Sinks),
    Brushless(Box<Brushless>),
    Esc(Box<Esc>),
    Radio(Box<crate::radiolive::RadioUnit>),
}

/// From what a brushless motor generates it counts as turning, V: a turn or two a second.
const BRUSHLESS_TURNS: f64 = 0.02;

/// A brushless motor. The solver has the motor a battery and a controller see of it on
/// average (`units::build`): its resistance, its shaft, what it loses, and what the air
/// is to its propeller. Two of those are not the same at every speed, and are kept here
/// as they are at the speed it turns at: its resistance, which grows with its speed, and
/// the air, which takes the square of it. Both are set anew when the speed has moved by
/// a twenty-fifth, and the air is set as it is there and as it changes from there, so
/// that between two settings nothing is off by more than a part in a thousand.
pub struct Brushless {
    def: &'static UnitDef,
    spec: units::BrushlessSpec,
    /// The solver's nodes of its shaft and of the point its windings meet in.
    shaft: usize,
    star: usize,
    /// Its resistance as its controller sees it, its inertia, what rubs, and the air.
    winding: usize,
    spin: usize,
    takes: usize,
    air: usize,
    /// Which propeller is on it, and whether that has just been changed; what drives
    /// it, and which way it then turns.
    propeller: usize,
    fresh: bool,
    driven: f32,
    way: f64,
    /// What it generated when its resistance and the air were last set, V. Nothing
    /// while it rests.
    set: Option<f64>,
    /// Where its shaft is, in radians, and when it was last looked at.
    angle: f64,
    last: f64,
    /// How fast it turns, in turns a minute: now, over a little while, and as it is told.
    now: f64,
    mean: f64,
    told: f64,
    /// What its controller gives it on average, A, and what it generates, V.
    amps: f64,
    volts: f64,
}

impl Brushless {
    /// Sets its resistance and the air as they are while it generates so much, or as
    /// they are while it rests.
    fn tune(&mut self, sim: &mut Simulator, at: Option<f64>) {
        let air = self.spec.air(&units::PROPELLERS[self.propeller]);
        let (ohms, slope, level) = match at {
            // The air takes the square of what it generates: that, as a line through
            // where it is. And its bearings take what they take at any speed.
            Some(generated) => (self.spec.ohms_at(generated), 2.0 * air * generated, units::BRUSHLESS_RUBS * self.spec.idle - air * generated * generated),
            None => (self.spec.ohms, 0.0, 0.0),
        };
        let _ = sim.update_device(self.winding, DeviceKind::Resistor { ohms });
        let _ = sim.update_device(
            self.air,
            DeviceKind::Resistor {
                ohms: if slope > 1.0 / units::BRUSHLESS_STILL { 1.0 / slope } else { units::BRUSHLESS_STILL },
            },
        );
        let _ = sim.update_device(self.takes, DeviceKind::CurrentSource { wave: Waveform::Dc(level) });
        self.set = at;
    }

    /// The inertia of its bell and of its propeller, as the capacitor its shaft is.
    fn weigh(&mut self, sim: &mut Simulator) {
        let inertia = self.spec.inertia + units::PROPELLERS[self.propeller].inertia;
        let _ = sim.update_device(
            self.spin,
            DeviceKind::Capacitor {
                farads: inertia / (self.spec.constant * self.spec.constant),
            },
        );
    }

    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        let now = sim.time();
        let passed = (now - self.last).max(0.0);
        self.last = now;
        let mut generated = sim.node_voltage(self.shaft) - sim.node_voltage(self.star);
        if self.fresh {
            self.fresh = false;
            self.weigh(sim);
            // Whatever the air was set for, it is another air now.
            self.set = self.set.map(|_| f64::INFINITY);
        }
        if generated <= 0.0 {
            // It has come to rest: nothing rubs any more, and nothing turns it back.
            if self.set.is_some() {
                sim.set_state(self.spin, 0.0);
                self.tune(sim, None);
            }
            generated = 0.0;
        } else if generated > BRUSHLESS_TURNS {
            let stale = self.set.is_none_or(|at| (generated - at).abs() > (0.04 * at).max(0.05));
            if stale {
                self.tune(sim, Some(generated));
            }
        } else if self.set.is_none() {
            // What leaks through the open switches of its controller turns nothing.
            generated = 0.0;
        }
        self.volts = generated;
        self.amps = sim.pin_current(self.winding, 0);
        let turns = self.spec.turns(generated);
        self.now = 60.0 * turns * self.way;
        self.angle = (self.angle + self.way * std::f64::consts::TAU * turns * passed).rem_euclid(std::f64::consts::TAU);
        // What is told of its speed is told in tens of turns a minute, and another only
        // when it has moved by most of ten.
        self.mean += (self.now - self.mean) * (1.0 - (-passed / MEAN_OVER).exp());
        if (self.mean - self.told).abs() > 7.5 {
            self.told = (0.1 * self.mean).round() * 10.0;
        }
        None
    }
}

/// From what its regulator gives the chip of a speed controller runs, and below what it
/// stops again, V.
const ESC_RUNS: f64 = 3.6;
const ESC_STOPS: f64 = 2.9;
/// How long it takes to count its cells and to say so once it is switched on, s.
const ESC_WAKES_IN: f64 = 1.0;
/// For how long its pulses have to say zero before it arms, s.
const ESC_ARMS_IN: f64 = 0.5;
/// How long after its last pulse it still drives, s.
const ESC_LISTENS: f64 = 1.0;
/// How fast it lets what it gives the motor grow, as a share of the battery a second:
/// from nothing to all of it in a third of a second. It takes it back at once.
const ESC_GROWS: f64 = 3.0;
/// How much of its power it takes back with each pulse for which the battery is below
/// what its cells stand.
const ESC_TAKES_BACK: f64 = 0.03;
/// What it takes for a pulse at all, s.
const ESC_PULSE: (f64, f64) = (800e-6, 2200e-6);
/// How far a pulse has to be from the one it goes by before it goes by the new one, s:
/// a pulse is never twice quite as long.
const ESC_HEARS: f64 = 3e-6;

/// A speed controller. The solver has its regulator, what stands for its three outputs,
/// and, where a motor is on all three of them, what passes the power of the battery on
/// to that motor and the switches the current goes through (`units::build`, and the
/// netlist). What is looked after here is the chip of the controller: it measures the
/// pulses on its signal wire, waits for the throttle at zero before it does anything,
/// gives the motor as much of the battery as the pulses ask for, and takes its power
/// back when the battery sags or its pulses stop.
pub struct Esc {
    spec: units::EscSpec,
    most_cells: f64,
    /// The solver's nodes of its signal wire, of what its regulator gives, of the ground
    /// of its lead, and of the two wires to its battery.
    signal: usize,
    rail: usize,
    ground: usize,
    plus: usize,
    minus: usize,
    /// What stands for its three outputs; what passes the power on, and its switches.
    phases: [usize; 3],
    link: Option<usize>,
    gate: Option<usize>,
    mate: Option<Mated>,
    /// Its signal wire, as a servo measures its own.
    level: f64,
    high: bool,
    top: f64,
    rose: Option<f64>,
    /// The width of the pulse it goes by, s, and when the last pulse ended.
    width: f64,
    heard: Option<f64>,
    /// What it does, since when, and since when its pulses say zero.
    does: f32,
    since: f64,
    zero_since: Option<f64>,
    cells: f64,
    /// How much of the battery it gives the motor, and how much of what is asked it
    /// still gives once the battery ran low.
    drive: f64,
    limit: f64,
    /// What its devices are set for: so much of the battery, with the battery at so
    /// many volts; and whether its switches are closed.
    set: (f64, f64),
    closed: bool,
    /// Its own heat has shut it down: the application says so, which keeps its temperature.
    hot: bool,
    amps: f64,
    told: Told,
}

impl Esc {
    fn come_to(&mut self, does: f32, now: f64) {
        if self.does != does {
            self.does = does;
            self.since = now;
        }
    }

    /// Sets what stands for it in the solver for so much of the battery.
    fn give(&mut self, sim: &mut Simulator, battery: f64) {
        let drive = if self.hot { 0.0 } else { self.drive };
        let mean = 0.5 * drive * battery.max(0.0);
        if (drive - self.set.0).abs() < 1e-9 && (mean - self.set.1).abs() < 0.1 {
            return;
        }
        if let Some(link) = self.link.filter(|_| drive > 0.0 && (drive - self.set.0).abs() >= 1e-9) {
            let _ = sim.update_device(link, DeviceKind::Coupling { ratio: 1.0 / drive.max(units::ESC_LEAST_SHARE) });
        }
        for phase in self.phases {
            let _ = sim.update_device(
                phase,
                DeviceKind::VoltageSource {
                    wave: Waveform::Dc(mean),
                    series_ohms: units::ESC_OUT_OHMS,
                },
            );
        }
        self.set = (drive, mean);
    }

    /// Closes or opens the switches the current of the motor goes through.
    fn switch(&mut self, sim: &mut Simulator, closed: bool) {
        let Some(gate) = self.gate else {
            return;
        };
        if closed != self.closed {
            self.closed = closed;
            let _ = sim.update_device(
                gate,
                DeviceKind::Switch {
                    closed,
                    on_ohms: self.spec.ohms,
                    off_ohms: units::ESC_OPEN,
                },
            );
        }
    }

    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        use units::{ESC_ARMED, ESC_ARMS, ESC_DRIVES, ESC_LOST, ESC_NOT_ZERO, ESC_NO_PULSES, ESC_OFF, ESC_WAKES, ESC_WEAK};
        let now = sim.time();
        let battery = sim.node_voltage(self.plus) - sim.node_voltage(self.minus);
        let ground = sim.node_voltage(self.ground);
        let rail = sim.node_voltage(self.rail) - ground;
        let level = sim.node_voltage(self.signal) - ground;
        // Its signal wire, measured as a servo measures its own: as far up the one edge
        // of a pulse as down the other.
        let (before, step) = (self.level, sim.last_step());
        let passed = |mark: f64| {
            let share = if (level - before).abs() > 1e-12 { ((mark - before) / (level - before)).clamp(0.0, 1.0) } else { 1.0 };
            now - step * (1.0 - share)
        };
        let mut pulse = None;
        if !self.high && level > SERVO_SWING {
            self.high = true;
            self.top = level;
            self.rose = Some(passed(SERVO_SWING));
        } else if self.high && level < self.top - SERVO_SWING {
            self.high = false;
            let fell = passed(self.top - SERVO_SWING);
            if let Some(rose) = self.rose.take() {
                let width = fell - rose;
                if width >= ESC_PULSE.0 && width <= ESC_PULSE.1 {
                    pulse = Some((width, fell));
                }
            }
        } else if self.high {
            self.top = self.top.max(level);
        }
        self.level = level;

        // Its chip runs on what its regulator gives.
        let runs = rail >= if self.does == ESC_OFF { ESC_RUNS } else { ESC_STOPS };
        if !runs {
            if self.does != ESC_OFF || self.drive != 0.0 {
                self.come_to(ESC_OFF, now);
                (self.drive, self.limit, self.heard, self.zero_since, self.amps) = (0.0, 1.0, None, None, 0.0);
                self.told = Told::of(0.0);
                self.switch(sim, false);
                self.give(sim, battery);
            }
            return None;
        }
        if self.does == ESC_OFF {
            self.come_to(ESC_WAKES, now);
            (self.drive, self.limit, self.heard, self.zero_since) = (0.0, 1.0, None, None);
        }
        // A pulse is gone by when it is another than the one before.
        let mut heard = false;
        if let Some((width, ended)) = pulse {
            if (width - self.width).abs() > ESC_HEARS {
                self.width = width;
            }
            // How long since the pulse before it: what it gives may have grown by so much.
            let since = self.heard.map_or(0.02, |before| (ended - before).clamp(0.0, 0.05));
            self.heard = Some(ended);
            heard = true;
            let zero = self.width <= units::ESC_LEAST + units::ESC_ZERO;
            match self.does {
                d if d == ESC_NO_PULSES || d == ESC_NOT_ZERO || d == ESC_LOST || d == ESC_ARMS => {
                    if zero {
                        let from = *self.zero_since.get_or_insert(ended);
                        self.come_to(if ended - from >= ESC_ARMS_IN { ESC_ARMED } else { ESC_ARMS }, now);
                    } else {
                        self.zero_since = None;
                        self.come_to(ESC_NOT_ZERO, now);
                    }
                }
                d if d == ESC_ARMED || d == ESC_DRIVES => {
                    let asked = units::esc_throttle(self.width);
                    if asked <= 0.0 {
                        // Back at zero: it rests, and gives all of it again when asked.
                        self.come_to(ESC_ARMED, now);
                        (self.drive, self.limit) = (0.0, 1.0);
                    } else {
                        self.come_to(ESC_DRIVES, now);
                        // A battery that sags below what its cells stand: it takes some
                        // of its power back, and does not give it again by itself.
                        if battery < self.cells * units::CELL_LEAST {
                            self.limit = (self.limit - ESC_TAKES_BACK).max(0.0);
                        }
                        let wanted = asked * self.limit;
                        let wanted = if wanted < units::ESC_LEAST_SHARE { 0.0 } else { wanted };
                        self.drive = wanted.min(self.drive.max(units::ESC_LEAST_SHARE) + ESC_GROWS * since.max(0.005));
                        if wanted <= 0.0 {
                            self.drive = 0.0;
                        }
                    }
                }
                _ => {}
            }
        }
        // What time alone does: it has counted its cells, or its pulses have stopped.
        let listens = self.heard.is_some_and(|heard| now - heard < ESC_LISTENS);
        match self.does {
            d if d == ESC_WAKES || d == ESC_WEAK => {
                if battery < self.spec.least {
                    if now - self.since >= ESC_WAKES_IN {
                        self.come_to(ESC_WEAK, now);
                    }
                } else if d == ESC_WEAK {
                    self.come_to(ESC_WAKES, now);
                } else if now - self.since >= ESC_WAKES_IN {
                    self.cells = units::cells_of(battery, self.most_cells);
                    self.zero_since = None;
                    self.come_to(ESC_NO_PULSES, now);
                }
            }
            d if (d == ESC_NOT_ZERO || d == ESC_ARMS || d == ESC_ARMED) && !listens => {
                self.zero_since = None;
                self.come_to(ESC_NO_PULSES, now);
            }
            d if d == ESC_DRIVES && !listens => {
                self.zero_since = None;
                self.drive = 0.0;
                self.come_to(ESC_LOST, now);
            }
            _ => {}
        }
        let _ = heard;
        self.give(sim, battery);
        // Its switches pass current to the motor and none back: with less throttle the
        // motor is let go, and runs out, until it generates less than it is given again.
        let driving = self.set.0 > 0.0 && self.mate.is_some_and(|mate| mate.wires == 3);
        if let (Some(gate), Some(mate)) = (self.gate, self.mate) {
            if !driving {
                self.switch(sim, false);
            } else if self.closed {
                if sim.pin_current(gate, 0) < -0.05 {
                    self.switch(sim, false);
                }
            } else {
                let generated = sim.node_voltage(mate.shaft) - sim.node_voltage(mate.star);
                if self.set.0 * battery - generated > 0.02 {
                    self.switch(sim, true);
                }
            }
            self.amps = if self.closed { sim.pin_current(gate, 0).max(0.0) } else { 0.0 };
        }
        self.told.hears(self.set.0);
        None
    }
}

/// A ULN2003A, or its board. The solver has a switch for each of its outputs, with what
/// is around it (`units::build`). What is looked after here is which of them are closed:
/// those whose input is up.
pub struct Sinks {
    /// For each of its switches: the solver's node of its input, and the switch.
    each: Vec<(usize, usize)>,
    ground: usize,
    on: Vec<bool>,
}

impl Sinks {
    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        let ground = sim.node_voltage(self.ground);
        for (index, &(input, switch)) in self.each.iter().enumerate() {
            let at = sim.node_voltage(input) - ground;
            // On from a little above where it begins to conduct, and off from a little
            // below: an input on its way from one to the other is what it was.
            let on = if at > units::SINK_ON {
                true
            } else if at < units::SINK_OFF {
                false
            } else {
                self.on[index]
            };
            if on != self.on[index] {
                self.on[index] = on;
                let _ = sim.update_device(
                    switch,
                    DeviceKind::Switch {
                        closed: on,
                        on_ohms: 1.0,
                        off_ohms: units::DRIVER_OPEN,
                    },
                );
            }
        }
        None
    }
}

/// A relay on its board. The solver has its coil, its contacts, the transistor that
/// switches the coil and what is around it (`units::build`). What is looked after here is
/// the armature, as for a relay by itself, and what the board shows: whether its input
/// asks for it, and its light.
pub struct RelayBoard {
    relay: Relay,
    low: bool,
    /// The solver's nodes of its input, of its supply and of its ground.
    signal: usize,
    plus: usize,
    ground: usize,
    asked: bool,
    light: bool,
}

impl RelayBoard {
    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        let ground = sim.node_voltage(self.ground);
        let (signal, supply) = (sim.node_voltage(self.signal) - ground, sim.node_voltage(self.plus) - ground);
        // What its input asks for. The kind that is switched by a low level has two lights
        // between its supply and IN, that of its optocoupler and one that is seen:
        // current flows from some 3.3 V across them and their resistor.
        self.asked = if self.low { supply - signal > 3.3 } else { signal > 1.0 && supply > 1.0 };
        let next = self.relay.watch(sim);
        // Its light: in the way to IN on the one, across the coil on the other.
        self.light = if self.low { self.asked } else { self.relay.amps > 0.3 * self.relay.pick };
        next
    }
}

/// A MOSFET on its board. The solver has the transistor and what is around it. What is
/// kept here is how it divides its time where it is given pulses, and what it passed and
/// kept when it was last on: a look at it sixty times a second finds it on or off as it
/// happens.
pub struct Fet {
    /// The solver's nodes of its input, of the ground of the load and of the minus of
    /// the load, and the transistor.
    signal: usize,
    ground: usize,
    minus: usize,
    switch: usize,
    threshold: f64,
    on: bool,
    since: f64,
    rounds: Rounds,
    amps: f64,
    keeps: f64,
    /// The most it passed since it last came on, and what it kept then.
    most: (f64, f64),
}

impl Fet {
    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        let ground = sim.node_voltage(self.ground);
        let gate = sim.node_voltage(self.signal) - ground;
        // On from a little above its threshold and off from a little below: a gate that
        // is on its way from one to the other is what it was.
        let on = if gate > self.threshold + 0.1 {
            true
        } else if gate < self.threshold - 0.1 {
            false
        } else {
            self.on
        };
        let now = sim.time();
        if on == self.on {
            self.rounds.waited(self.since, now);
        } else {
            self.rounds.turned(on, now);
            self.since = now;
            self.on = on;
            // What it passed while it was on is told when it goes off: the most of it,
            // which is where the current had got to, and not what was left of it in the
            // moment its gate was on the way down.
            if !on {
                (self.amps, self.keeps) = self.most;
            }
            self.most = (0.0, 0.0);
        }
        let pulsed = self.rounds.shown().1 > 0.0;
        if on {
            let passes = sim.pin_current(self.switch, 0);
            if passes > self.most.0 {
                self.most = (passes, sim.node_voltage(self.minus) - ground);
            }
            // Left on, it is told as it is.
            if !pulsed {
                (self.amps, self.keeps) = self.most;
                self.most.0 = 0.0;
            }
        } else if !pulsed {
            (self.amps, self.keeps) = (0.0, 0.0);
        }
        None
    }
}

/// Over how long the pace of a stepper is taken, s of the circuit.
const PACE_OVER: f64 = 0.15;
/// The longest the motor inside a stepper is reckoned on in one piece, s: a hundredth of
/// the time it takes to swing once about where its coils hold it.
const STEPPER_PIECE: f64 = 50e-6;
/// From what current in its coils a stepper is held at all, A.
const STEPPER_FEELS: f64 = 5e-3;

/// A stepper. The solver has its four coils. Where its rotor is, is reckoned here: the
/// coils that carry current pull it towards a place, the place moves on when the coils
/// are switched, and the rotor follows as fast as its weight, what rubs and what is on
/// its shaft let it. Asked to go faster than that, it falls out of step and stands.
pub struct Stepper {
    spec: units::StepperSpec,
    coils: [usize; 4],
    /// Where the motor inside is, rad, and how fast it turns, rad/s.
    place: f64,
    speed: f64,
    /// Where it was when the circuit was started, and when it was last looked at.
    began: f64,
    turned_before: f64,
    last: f64,
    /// Where its coils pull it to, as an angle of their pattern.
    field: Option<f64>,
    /// How fast its coils ask it to turn and how fast it does, as the shaft that comes
    /// out, in turns a minute, over a little while.
    asked: f64,
    made: f64,
    told: [f64; 2],
    /// The load on its shaft as a share of what it holds with, and whether a hand holds it.
    load: f64,
    held: bool,
    on: u8,
    does: f32,
}

impl Stepper {
    /// The torque of the motor inside that is the whole of what it holds with, N·m.
    fn holds(&self) -> f64 {
        self.spec.holds / (self.spec.passes * self.spec.ratio)
    }

    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        let now = sim.time();
        let passed = (now - self.last).max(0.0);
        self.last = now;
        // What flows in each coil, from the wire they share.
        let mut amps = [0.0; 4];
        self.on = 0;
        for (coil, slot) in amps.iter_mut().enumerate() {
            *slot = sim.pin_current(self.coils[coil], 0);
            if slot.abs() > 2.0 * STEPPER_FEELS {
                self.on |= 1 << coil;
            }
        }
        // The first and the third pull opposite ways, and so do the second and the fourth.
        let (across, along) = (amps[0] - amps[2], amps[1] - amps[3]);
        let strength = across.hypot(along);
        let mut moved = 0.0;
        if strength > STEPPER_FEELS {
            let angle = along.atan2(across);
            if let Some(before) = self.field {
                moved = (angle - before + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            }
            self.field = Some(angle);
        } else {
            self.field = None;
        }
        let before = self.place;
        if self.held {
            self.speed = 0.0;
        } else if passed > 0.0 {
            let pieces = ((passed / STEPPER_PIECE).ceil() as usize).clamp(1, 4000);
            let piece = passed / pieces as f64;
            let resists = self.spec.rub + self.load * self.holds();
            for _ in 0..pieces {
                let turn = self.spec.pairs * self.place;
                let pull = self.spec.constant * (along * turn.cos() - across * turn.sin()) - self.spec.drag * self.speed;
                if self.speed == 0.0 && pull.abs() <= resists {
                    continue;
                }
                // What rubs and what is on the shaft push against the way it turns, or
                // against the way it is pulled while it stands.
                let against = if self.speed == 0.0 { pull.signum() } else { self.speed.signum() };
                let speed = self.speed + piece * (pull - against * resists) / self.spec.inertia;
                // What only resists does not turn it back: it comes to rest.
                self.speed = if self.speed != 0.0 && speed * self.speed < 0.0 && pull.abs() <= resists { 0.0 } else { speed };
                self.place += piece * self.speed;
            }
        }
        // Its pace and the pace asked of it, as the shaft that comes out, over a while.
        if passed > 0.0 {
            let per_minute = 60.0 / std::f64::consts::TAU / self.spec.ratio;
            let weight = 1.0 - (-passed / PACE_OVER).exp();
            self.made += ((self.place - before) / passed * per_minute - self.made) * weight;
            self.asked += (moved / self.spec.pairs / passed * per_minute - self.asked) * weight;
        }
        // What is told is told in tenths of a turn a minute, and another only when it
        // has moved by most of one: a pace that lies between two is not both in turn.
        for (told, pace) in self.told.iter_mut().zip([self.made, self.asked]) {
            if (10.0 * pace - *told).abs() > 0.75 {
                *told = (10.0 * pace).round();
            }
        }
        let (made, asked) = (0.1 * self.told[0], 0.1 * self.told[1]);
        self.does = if strength <= STEPPER_FEELS {
            units::STEPPER_LIMP
        } else if asked.abs() < 0.25 {
            units::STEPPER_HOLDS
        } else if made.abs() >= 0.6 * asked.abs() && made * asked > 0.0 {
            units::STEPPER_FOLLOWS
        } else {
            units::STEPPER_FALLS_BEHIND
        };
        None
    }

    /// Where the shaft that comes out is, rad, and how many turns it has made.
    fn shaft(&self) -> (f64, f64) {
        let angle = self.place / self.spec.ratio;
        (angle.rem_euclid(std::f64::consts::TAU), self.turned_before + (self.place - self.began) / self.spec.ratio / std::f64::consts::TAU)
    }
}

/// A driver of motors. The solver has its eight switches, the junctions behind them and
/// its diodes (`units::build`). What is looked after here is which of the switches are
/// closed: what its inputs ask for, read as its datasheet reads them.
pub struct Driver {
    spec: units::DriverSpec,
    at: units::DriverPins,
    /// The solver's nodes of its pins.
    nodes: Vec<usize>,
    /// Its switches: for each end of a motor the one to the supply, then the one to ground.
    switches: [usize; 8],
    closed: [bool; 8],
    /// What each of its pins was last understood as: an input between its two levels
    /// keeps what it had.
    levels: [bool; crate::symbols::LEGS],
    awake: bool,
    /// Its own heat has shut it down: the application says so, which keeps its temperature.
    hot: bool,
    /// What each bridge does, and which way it last drove: 1, or -1 the other way.
    does: [f32; 2],
    way: [f32; 2],
    /// When each bridge last began or ceased to drive, and how it divides its time.
    since: [f64; 2],
    rounds: [Rounds; 2],
}

/// A servo. The solver has the motor inside it and the four switches that drive that
/// motor from the supply (`units::build`). What is looked after here is the rest of it:
/// what measures the pulses on its signal wire, what knows where the horn is, what decides
/// from the two which way to drive and for how long, and the stops the horn cannot pass.
pub struct Servo {
    motor: Motor,
    /// The solver's nodes of its three wires.
    signal: usize,
    plus: usize,
    ground: usize,
    /// The switches from the supply to the first end of its motor, from there to ground,
    /// and the same two for the second end; and which of them are closed.
    switches: [usize; 4],
    closed: [bool; 4],
    /// How far a pulse may be from where the horn stands before it moves, in all, s.
    band: f64,
    endless: bool,
    /// Whether a hand holds its horn, as its panel sets it.
    hand: bool,
    /// Its signal wire: what was on it when it was last looked at, whether that counts as
    /// high, the most there has been since it went high, and when it went high.
    level: f64,
    high: bool,
    top: f64,
    rose: Option<f64>,
    /// The width of the last pulse it took, s, and when that pulse ended.
    width: f64,
    heard: Option<f64>,
    /// Which way that pulse asked it to go (1, -1, or nowhere); which way it drives its
    /// motor in this moment; and until when.
    asks: f64,
    drive: f64,
    until: f64,
    /// Where its horn is, in degrees, and which of its stops it stands against (-1, 1).
    angle: f64,
    stop: f64,
    /// How far its horn has turned in all, in degrees, and where that stood at the end
    /// of the pulse before: from the one to the other is how fast it turns, told as a
    /// share of what it does with nothing on it.
    travel: f64,
    mark: Option<(f64, f64)>,
    pace: Told,
    powered: bool,
}

/// The least a servo starts on, V. Once it runs, what switches its motor goes on
/// switching until there is too little left to open its transistors with, which is
/// about a volt: on a supply that it pulls down itself, it pulls until then.
const SERVO_WAKES: f64 = 3.0;
const SERVO_SLEEPS: f64 = 1.0;
/// How far its signal wire has to come up from nothing to count as high, and as far down
/// from where it then stood to count as low again, V. A pin of 3.3 V tells it as well as
/// one of 5 V; and a pulse with edges that take their time is as wide for it as the same
/// pulse with sharp ones, for it is measured as far up the one edge as down the other.
const SERVO_SWING: f64 = 1.5;
/// For how long it drives its motor for each second its pulse is away from where its
/// horn stands: two tenths of a millisecond away, which is twenty degrees, and it drives
/// until the next pulse comes. One that turns without end does so at seven tenths.
const SERVO_STRETCH: f64 = 100.0;
const SERVO_STRETCH_ENDLESS: f64 = 28.6;
/// The longest it drives for one pulse, s: a little past when the next is due.
const SERVO_DRIVES: f64 = 0.022;
/// How long after its last pulse it still holds its horn, s. After that it is limp, and
/// its horn turns for whoever pushes it.
const SERVO_LISTENS: f64 = 0.06;

impl Servo {
    /// Closes the switches for driving one way (1), the other (-1), braking with both ends
    /// of the motor on ground (0), or none at all (limp).
    fn switch(&mut self, sim: &mut Simulator, drive: f64, limp: bool) {
        let wanted = if limp {
            [false; 4]
        } else if drive > 0.0 {
            [true, false, false, true]
        } else if drive < 0.0 {
            [false, true, true, false]
        } else {
            [false, true, false, true]
        };
        for (place, closed) in wanted.into_iter().enumerate() {
            if closed != self.closed[place] {
                self.closed[place] = closed;
                let _ = sim.update_device(
                    self.switches[place],
                    DeviceKind::Switch {
                        closed,
                        on_ohms: 0.01,
                        off_ohms: units::DRIVER_OPEN,
                    },
                );
            }
        }
        self.drive = if limp { 0.0 } else { drive };
    }

    /// A pulse of this width has just ended, at this moment: where it asks the horn to
    /// be is held against where the horn is, and the motor is driven for as long as the
    /// two are apart.
    fn hears(&mut self, sim: &mut Simulator, width: f64, ended: f64) {
        // How fast the horn went since the pulse before this one.
        if let Some((then, stood)) = self.mark {
            let free = self.motor.free_speed.to_degrees();
            if ended > then && free > 0.0 {
                self.pace.hears((self.travel - stood) / (ended - then) / free);
            }
        }
        self.mark = Some((ended, self.travel));
        self.width = width;
        self.heard = Some(ended);
        // One that turns without end takes its middle for where it stands.
        let stands = if self.endless { units::SERVO_MIDDLE } else { units::servo_pulse(self.angle) };
        let away = width - stands;
        if away.abs() > 0.5 * self.band {
            let stretch = if self.endless { SERVO_STRETCH_ENDLESS } else { SERVO_STRETCH };
            self.until = ended + (away.abs() * stretch).min(SERVO_DRIVES);
            self.asks = away.signum();
        } else {
            self.asks = 0.0;
        }
        self.switch(sim, self.asks, false);
    }

    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        let now = sim.time();
        let ground = sim.node_voltage(self.ground);
        let supply = sim.node_voltage(self.plus) - ground;
        let level = sim.node_voltage(self.signal) - ground;
        self.powered = supply >= if self.powered { SERVO_SLEEPS } else { SERVO_WAKES };
        // Where between the last look and this one the wire passed a mark: on a straight
        // line from what it was to what it is.
        let (before, step) = (self.level, sim.last_step());
        let passed = |mark: f64| {
            let share = if (level - before).abs() > 1e-12 { ((mark - before) / (level - before)).clamp(0.0, 1.0) } else { 1.0 };
            now - step * (1.0 - share)
        };
        if !self.high && level > SERVO_SWING {
            self.high = true;
            self.top = level;
            self.rose = Some(passed(SERVO_SWING));
        } else if self.high && level < self.top - SERVO_SWING {
            self.high = false;
            let fell = passed(self.top - SERVO_SWING);
            if let Some(rose) = self.rose.take() {
                let width = fell - rose;
                if self.powered && width >= units::SERVO_PULSE.0 && width <= units::SERVO_PULSE.1 {
                    self.hears(sim, width, fell);
                }
            }
        } else if self.high {
            self.top = self.top.max(level);
        }
        self.level = level;
        // The drive of this pulse is over; and without pulses, or without its supply, it
        // lets its horn go.
        let listens = self.powered && self.heard.is_some_and(|heard| now - heard < SERVO_LISTENS);
        if !listens {
            if self.closed != [false; 4] {
                self.switch(sim, 0.0, true);
            }
            (self.asks, self.mark, self.pace) = (0.0, None, Told::of(0.0));
        } else if self.drive != 0.0 && now >= self.until - 1e-12 {
            self.switch(sim, 0.0, false);
        }
        // The stops: the horn cannot pass them, and what pushes it against one is held
        // there. What pushes it away from one finds it free.
        let through = sim.pin_current(self.motor.winding, 0);
        let against = self.stop != 0.0 && (through * self.stop > 0.0 || self.motor.now * self.stop > 0.0);
        self.motor.held = self.hand || against;
        self.motor.watch(sim);
        let turned = self.motor.turned.to_degrees();
        self.travel += turned;
        self.angle += turned;
        if self.endless {
            self.angle = self.angle.rem_euclid(360.0);
        } else {
            let (least, most) = (-units::SERVO_BEYOND, 180.0 + units::SERVO_BEYOND);
            if self.angle <= least {
                (self.angle, self.stop) = (least, -1.0);
            } else if self.angle >= most {
                (self.angle, self.stop) = (most, 1.0);
            } else {
                self.stop = 0.0;
            }
        }
        (self.drive != 0.0).then_some(self.until)
    }
}

impl Driver {
    /// What a bridge does with its inputs as they are understood: `first` and `second`
    /// are its two inputs, `third` what enables it or takes its pulses.
    fn asked(asks: units::Asks, first: bool, second: bool, third: bool) -> f32 {
        use units::{Asks, DRIVER_BRAKES, DRIVER_BRAKES_HIGH, DRIVER_OFF, DRIVER_ONE_WAY, DRIVER_OTHER_WAY};
        match (asks, first, second) {
            // Each end follows its own input while the bridge is enabled.
            (Asks::Halves, ..) if !third => DRIVER_OFF,
            (Asks::Halves, true, true) => DRIVER_BRAKES_HIGH,
            (Asks::Halves, false, false) => DRIVER_BRAKES,
            // Both low let go, and both high brake.
            (Asks::Pulses | Asks::Pairs, false, false) => DRIVER_OFF,
            (Asks::Pulses | Asks::Pairs, true, true) => DRIVER_BRAKES,
            // Between its pulses a TB6612FNG brakes.
            (Asks::Pulses, ..) if !third => DRIVER_BRAKES,
            (_, true, false) => DRIVER_ONE_WAY,
            (_, false, true) => DRIVER_OTHER_WAY,
        }
    }

    /// Which of the four switches of a bridge are closed for what it does: at its first
    /// end the one to the supply and the one to ground, then the same at its second.
    fn closes(does: f32) -> [bool; 4] {
        if does == units::DRIVER_ONE_WAY {
            [true, false, false, true]
        } else if does == units::DRIVER_OTHER_WAY {
            [false, true, true, false]
        } else if does == units::DRIVER_BRAKES {
            [false, true, false, true]
        } else if does == units::DRIVER_BRAKES_HIGH {
            [true, false, true, false]
        } else {
            [false; 4]
        }
    }

    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        let ground = sim.node_voltage(self.nodes[self.at.ground]);
        let volts = |pin: usize| sim.node_voltage(self.nodes[pin]) - ground;
        let logic = match (self.spec.logic, self.at.logic) {
            (units::Logic::Pin | units::Logic::Board, Some(pin)) => volts(pin),
            _ => volts(self.at.motors),
        };
        // Each input, as the chip understands it.
        let (high, low) = (self.spec.high.at(logic), self.spec.low.at(logic));
        let inputs = self.at.ins.into_iter().flatten().chain([self.at.wake]).flatten();
        for pin in inputs {
            let at = volts(pin);
            if at > high {
                self.levels[pin] = true;
            } else if at < low {
                self.levels[pin] = false;
            }
        }
        let read = |pin: Option<usize>| pin.is_none_or(|pin| self.levels[pin]);
        self.awake = logic >= self.spec.wakes && read(self.at.wake);
        let now = sim.time();
        for bridge in 0..2 {
            let [first, second, third] = self.at.ins[bridge];
            let does = if self.awake && !self.hot {
                Self::asked(self.spec.asks, read(first), read(second), read(third))
            } else {
                units::DRIVER_OFF
            };
            let ohms = [self.spec.up[bridge], self.spec.down[bridge]];
            for (place, closed) in Self::closes(does).into_iter().enumerate() {
                let which = 4 * bridge + place;
                if closed != self.closed[which] {
                    self.closed[which] = closed;
                    let _ = sim.update_device(
                        self.switches[which],
                        DeviceKind::Switch {
                            closed,
                            on_ohms: ohms[place % 2],
                            off_ohms: units::DRIVER_OPEN,
                        },
                    );
                }
            }
            // How it divides its time between driving and not, where it is given pulses.
            let drives = |does: f32| does == units::DRIVER_ONE_WAY || does == units::DRIVER_OTHER_WAY;
            if drives(does) {
                self.way[bridge] = if does == units::DRIVER_ONE_WAY { 1.0 } else { -1.0 };
            }
            if drives(does) != drives(self.does[bridge]) {
                self.rounds[bridge].turned(drives(does), now);
                self.since[bridge] = now;
            } else {
                self.rounds[bridge].waited(self.since[bridge], now);
            }
            self.does[bridge] = does;
        }
        None
    }
}

/// A motor with brushes. The solver has its winding and its shaft (`units::build`); what
/// is looked after here is what the solver cannot know: that dry friction pushes against
/// whichever way the shaft turns and holds it when it rests, that a load does the same,
/// and that a hand can hold it.
pub struct Motor {
    /// The solver's nodes of its minus pin and of its shaft.
    minus: usize,
    shaft: usize,
    winding: usize,
    takes: usize,
    hold: usize,
    spec: units::MotorSpec,
    /// How many radians a second the shaft that comes out does with nothing on it.
    free_speed: f64,
    /// The load on its shaft as a share of what stalls it, and whether a hand holds it.
    load: f64,
    held: bool,
    /// Which way it turns, 1 or -1: nothing while it rests.
    way: Option<f64>,
    /// What the source of its friction and its load is set to, A.
    set: f64,
    /// Where the shaft that comes out is, in radians, and when it was last looked at.
    angle: f64,
    last: f64,
    /// Its speed as a share of its free speed: now, over a few turns, and as it is told.
    now: f64,
    mean: f64,
    told: Told,
    /// How far its shaft turned since it was last looked at, in radians.
    turned: f64,
}

impl Motor {
    /// It rests: friction, or a hand, holds its shaft.
    fn rest(&mut self, sim: &mut Simulator) {
        let _ = sim.update_device(
            self.hold,
            DeviceKind::Switch {
                closed: true,
                on_ohms: self.spec.held_ohms,
                off_ohms: 1e9,
            },
        );
        self.take(sim, 0.0);
        self.way = None;
    }

    /// It turns this way: the shaft is free, and what rubs and what is on it take theirs.
    fn turn(&mut self, sim: &mut Simulator, way: f64) {
        let _ = sim.update_device(
            self.hold,
            DeviceKind::Switch {
                closed: false,
                on_ohms: self.spec.held_ohms,
                off_ohms: 1e9,
            },
        );
        self.take(sim, way * self.needs());
        self.way = Some(way);
    }

    fn take(&mut self, sim: &mut Simulator, amps: f64) {
        if amps != self.set {
            let _ = sim.update_device(self.takes, DeviceKind::CurrentSource { wave: Waveform::Dc(amps) });
            self.set = amps;
        }
    }

    /// The current that does no more than hold against its dry friction and its load, A.
    fn needs(&self) -> f64 {
        self.spec.rub + self.load * self.spec.most
    }

    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        let now = sim.time();
        let passed = (now - self.last).max(0.0);
        self.last = now;
        let generated = sim.node_voltage(self.shaft) - sim.node_voltage(self.minus);
        let through = sim.pin_current(self.winding, 0);
        let needs = self.needs();
        match self.way {
            Some(_) if self.held => self.rest(sim),
            // It breaks loose when the torque is a fifth more than what holds it: what
            // rubs holds harder at rest than it drags in motion.
            None if !self.held && through.abs() > 1.2 * needs => self.turn(sim, through.signum()),
            Some(way) if generated * way <= 0.0 => {
                // It has come to rest. Pushed on the same way it goes on; pushed hard
                // enough the other way it turns round; otherwise it stays where it is.
                if through * way > needs {
                    self.take(sim, way * needs);
                } else if through * way < -1.2 * needs {
                    self.turn(sim, -way);
                } else {
                    self.rest(sim);
                }
            }
            // A hand on the slider: more or less on its shaft.
            Some(way) => self.take(sim, way * needs),
            None => {}
        }
        self.now = if self.way.is_some() { generated / self.spec.free } else { 0.0 };
        self.turned = self.now * self.free_speed * passed;
        self.angle = (self.angle + self.turned).rem_euclid(std::f64::consts::TAU);
        // What is told of its speed is what it is over a few turns: driven in pulses it
        // is a little faster and a little slower many times a second.
        self.mean += (self.now - self.mean) * (1.0 - (-passed / MEAN_OVER).exp());
        self.told.hears(self.mean);
        None
    }
}

/// A motion sensor on its board: the chip, as `kislap-esp` has it, and where it is in the
/// circuit.
pub struct MotionUnit {
    sensor: kislap_esp::parts::Mpu6050,
    /// The solver's nodes of what its regulator makes, of its ground, of the two wires of
    /// its bus and of its address pin.
    rail: usize,
    ground: usize,
    scl: usize,
    sda: usize,
    address: usize,
    /// The source that stands for its interrupt pin.
    driver: usize,
    powered: bool,
    /// The changes of its interrupt pin that are still to come, each with its time.
    edges: std::collections::VecDeque<(f64, bool)>,
    /// Its bus as a sketch makes it pin by pin.
    by_pins: crate::pinbus::TwoWireEnd,
}

/// What is on the shaft of a motor, from what is set on the part: the load as a share of
/// what stalls it, and whether a hand holds it.
pub fn motor_set(set: &[f64]) -> (f64, bool) {
    let at = |index: usize| set.get(index).copied().filter(|value| value.is_finite()).unwrap_or(0.0);
    (at(units::MOTOR_SET_LOAD).clamp(0.0, 1.0), at(units::MOTOR_SET_HELD) > 0.5)
}

/// How a motion sensor is held and moved, from what is set on the part: turned about X and
/// about Y in degrees, shaken along Z by so many g so many times a second.
pub fn motion_of(set: &[f64]) -> kislap_esp::parts::Motion {
    let at = |index: usize, usual: f64| set.get(index).copied().filter(|value| value.is_finite()).unwrap_or(usual);
    kislap_esp::parts::Motion {
        roll: at(0, 0.0),
        pitch: at(1, 0.0),
        shake: at(2, 0.0),
        hertz: at(3, 10.0).clamp(0.1, 2000.0),
        ..kislap_esp::parts::Motion::default()
    }
}

impl MotionUnit {
    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        use kislap_esp::parts::I2cDevice;
        let now = sim.time();
        let supply = sim.node_voltage(self.rail) - sim.node_voltage(self.ground);
        // The chip works from 2.4 V.
        let powered = supply > 2.3;
        if powered != self.powered {
            self.powered = powered;
            self.sensor.power_cycle(now);
            self.edges.clear();
            self.drive(sim, false, supply);
        }
        if !powered {
            return None;
        }
        self.sensor.advance(now);
        self.edges.extend(self.sensor.take_edges());
        // One change of the pin at a time, with a step of the solver between two: a pulse
        // whose end is already due when its beginning is made is still a pulse.
        if let Some(&(at, level)) = self.edges.front() {
            if at <= now + 1e-12 {
                self.edges.pop_front();
                self.drive(sim, level, supply);
                return Some(self.edges.front().map_or(now + 2e-6, |edge| edge.0.max(now + 2e-6))).filter(|_| !self.edges.is_empty()).or_else(|| self.sensor.next_edge());
            }
        }
        self.edges.front().map(|edge| edge.0).or_else(|| self.sensor.next_edge())
    }

    /// Sets its interrupt pin: up to what the chip runs on, or down.
    fn drive(&mut self, sim: &mut Simulator, high: bool, supply: f64) {
        let _ = sim.update_device(
            self.driver,
            DeviceKind::VoltageSource {
                wave: Waveform::Dc(if high { supply.max(0.0) } else { 0.0 }),
                series_ohms: 100.0,
            },
        );
    }

    /// A board has one of the two wires of its bus another way, pin by pin: the wire is
    /// high unless the board holds it low.
    pub fn pin_told(&mut self, sim: &Simulator, node: usize, high: bool, seconds: f64) {
        let (clock, data) = ((node == self.scl).then_some(high), (node == self.sda).then_some(high));
        if clock.is_none() && data.is_none() {
            return;
        }
        let mut end = std::mem::take(&mut self.by_pins);
        let (sda, scl) = (self.sda, self.scl);
        end.told(clock, data, seconds, &mut |address, write, read| self.transfer(sim, sda, scl, address, seconds, write, read));
        self.by_pins = end;
    }

    /// Whether it holds this wire low just now, as its answer on a bus made pin by pin.
    pub fn holds(&self, node: usize) -> bool {
        node == self.sda && self.by_pins.holds()
    }

    /// One transaction of a bus, if this sensor is on that bus, has power and answers to
    /// the address. `seconds` is the time of whoever speaks to it, which may be a little
    /// ahead of the circuit's.
    pub fn transfer(&mut self, sim: &Simulator, sda: usize, scl: usize, address: u8, seconds: f64, write: &[u8], read: usize) -> Option<Result<Vec<u8>, kislap_esp::BusError>> {
        use kislap_esp::parts::I2cDevice;
        if !self.powered || self.sda != sda || self.scl != scl {
            return None;
        }
        let ground = sim.node_voltage(self.ground);
        let supply = sim.node_voltage(self.rail) - ground;
        let pin_high = sim.node_voltage(self.address) - ground > 0.7 * supply;
        if !self.sensor.answers(address, pin_high) {
            return None;
        }
        Some(self.sensor.transfer(seconds.max(sim.time()), write, read))
    }
}

pub struct Timer {
    cmos: bool,
    nodes: [usize; 8],
    third: usize,
    stage: usize,
    drain: usize,
    high: bool,
    powered: bool,
    /// The voltage its output stage is set to.
    set: f64,
    /// When it last looked, and how far TRIG and THRES were from switching it then.
    last: Option<(f64, f64, f64)>,
    /// When its output last changed, and how it divides its time while it goes round.
    since: f64,
    rounds: Rounds,
    /// What its two thresholds are multiplied by as it is so warm: the upper one, where
    /// its capacitor stops filling, and the lower one, where it stops emptying.
    warm: (f64, f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Armature {
    Rest,
    /// On its way in: it arrives at this moment.
    Pulling(f64),
    Held,
    /// On its way back.
    Falling(f64),
}

pub struct Relay {
    coil: usize,
    make: usize,
    breaks: usize,
    /// The coil currents at which it pulls in and lets go, A.
    pick: f64,
    drop: f64,
    armature: Armature,
    amps: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum LatchKind {
    Scr,
    Triac,
    Diac,
}

pub struct Latch {
    kind: LatchKind,
    nodes: [usize; 2],
    switch: usize,
    /// The junctions its current passes, and those of its gate: one each for an SCR, one
    /// for each way round for a TRIAC.
    path: Vec<usize>,
    gate: Vec<usize>,
    /// The gate current that fires it, A; for a DIAC, the voltage it breaks over at.
    fires: f64,
    hold: f64,
    on: bool,
    since: f64,
    /// The current through it when it last looked, and when that was.
    last: Option<(f64, f64)>,
    /// How it divides its time, where it is fired again and again.
    rounds: Rounds,
}

/// A microphone. What its diaphragm gives is a source inside it, which is set to the
/// sound around the part whenever that changes. A clap is a burst that ends by itself:
/// the solver is made to stop where it ends.
pub struct Microphone {
    source: usize,
    def: &'static UnitDef,
    /// What is set on the part: how loud the sound around it is, dB, its pitch, Hz, and
    /// how many claps were asked for.
    sound: f64,
    tone: f64,
    claps: f64,
    /// How many of those have been made, and when the one that sounds now ends.
    clapped: f64,
    until: Option<f64>,
    /// What the source was last set to: decibels and hertz.
    given: Option<(f64, f64)>,
}

impl Microphone {
    /// What it hears in this moment: the clap while one sounds, else what is set.
    fn hears(&self) -> (f64, f64) {
        if self.until.is_some() {
            (units::CLAP_DB, units::CLAP_HERTZ)
        } else {
            (self.sound, self.tone)
        }
    }

    /// Sets the source inside it to that, where it is not already.
    fn give(&mut self, sim: &mut Simulator) {
        let hears = self.hears();
        if self.given == Some(hears) {
            return;
        }
        let volts = self.def.mic_gate_volts(hears.0);
        let wave = if volts > 0.0 {
            Waveform::Sine {
                offset: 0.0,
                amplitude: volts,
                freq: hears.1,
                phase_deg: 0.0,
            }
        } else {
            Waveform::Dc(0.0)
        };
        let _ = sim.update_device(self.source, DeviceKind::VoltageSource { wave, series_ohms: 0.0 });
        self.given = Some(hears);
    }

    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        let now = sim.time();
        if self.claps > self.clapped {
            // Hands that clap again before the first clap has ended are heard once.
            self.until = Some(now + units::CLAP_SECONDS);
        } else if self.until.is_some_and(|until| now >= until - 1e-9) {
            self.until = None;
        }
        self.clapped = self.claps;
        self.give(sim);
        self.until
    }
}

/// A cell, or a row of them. What it gives and what is inside it are those of a source in
/// the circuit, which is set anew as the cell empties: by what is drawn from it, and as
/// fast as it was set to run down.
pub struct Cell {
    source: usize,
    nodes: [usize; 2],
    def: &'static UnitDef,
    /// What it holds: the share that is left, and what of that is still on its way to
    /// where it is drawn from. And how full it was put in.
    charge: units::Charge,
    from: f64,
    /// How warm it is, °C: as warm as the room where parts drift as they warm, and else
    /// as its sheet has it.
    celsius: f64,
    /// How many times faster than a watch it runs down.
    pace: f64,
    /// How many were put in its place before this one.
    fresh: f64,
    /// When it was last looked at, and what was drawn from it then, A.
    last: f64,
    amps: f64,
    /// What the source was last set to: volts, and ohms inside.
    given: Option<(f64, f64)>,
}

/// How far what a cell gives may move before its source is set anew, as a share: a source
/// that is set at every step has the solver begin anew at every step.
const CELL_MOVES: f64 = 2e-4;

impl Cell {
    /// What it gives with nothing drawn from it, V, and what is inside it, Ω, as it is now:
    /// the first by how full it is where it is drawn from, the second by what is left in
    /// all and by how warm it is.
    fn gives(&self) -> (f64, f64) {
        (self.def.cell_emf(self.charge.level()), self.def.cell_ohms_at(self.charge.left, self.celsius))
    }

    /// Sets the source inside it to what is left, where that has moved.
    fn give(&mut self, sim: &mut Simulator) {
        let (volts, ohms) = self.gives();
        if let Some((had_volts, had_ohms)) = self.given {
            // Near nothing a share of what it gives is nothing too: there it is so many
            // millivolts that count.
            if (volts - had_volts).abs() <= CELL_MOVES * had_volts.abs().max(0.05) && (ohms - had_ohms).abs() <= 10.0 * CELL_MOVES * had_ohms {
                return;
            }
        }
        let _ = sim.update_device(
            self.source,
            DeviceKind::VoltageSource {
                wave: Waveform::Dc(volts),
                series_ohms: ohms,
            },
        );
        self.given = Some((volts, ohms));
    }

    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        let now = sim.time();
        let Model::Cell { chem, amp_hours, .. } = self.def.model else {
            return None;
        };
        let (volts, ohms) = self.given.unwrap_or(self.gives());
        let across = sim.node_voltage(self.nodes[0]) - sim.node_voltage(self.nodes[1]);
        // What leaves its plus leg is what its own voltage drives through what is inside it.
        self.amps = (volts - across) / ohms.max(1e-9);
        let passed = (now - self.last).max(0.0);
        self.last = now;
        // What is drawn, as shares of what it holds an hour, over the hours of its own that
        // have passed. A cell that is used once is not filled by a current into it.
        let mut drain = self.amps / amp_hours;
        if drain < 0.0 && !chem.charges() {
            drain = 0.0;
        }
        let hours = passed * self.pace / 3600.0;
        self.charge.pass(drain, hours, self.def.cell_comes_up(self.celsius), self.def.cell_shelf(self.celsius));
        self.give(sim);
        None
    }
}

pub struct Lamp {
    device: usize,
    nodes: [usize; 2],
    hot: f64,
    cold: f64,
    watts: f64,
    /// How hot its filament is, as a share of its working temperature: 1 at its voltage.
    heat: f64,
    ohms: f64,
    last: f64,
    /// Its light, its power and its resistance as they are on average, and as they are
    /// told: the first two in whole per cent, the third when it has moved by a three
    /// hundredth, which is less than its last figure.
    mean: [f64; 3],
    told: [Told; 2],
    told_ohms: f64,
}

fn contact(closed: bool) -> DeviceKind {
    DeviceKind::Switch {
        closed,
        on_ohms: units::CONTACT_SHUT,
        off_ohms: units::CONTACT_OPEN,
    }
}

impl Unit {
    /// The unit as it starts, or as it was: its switches are set to that.
    pub fn new(setup: &UnitSetup, sim: &mut Simulator) -> Self {
        let was = setup.was.unwrap_or_default();
        let device = |index: usize| setup.devices.get(index).copied();
        let node = |index: usize| setup.nodes.get(index).copied().unwrap_or(0);
        if setup.devices.is_empty() {
            return Unit::Still;
        }
        match setup.def.model {
            Model::Timer { cmos, .. } => {
                let (Some(stage), Some(drain), Some(&third)) = (device(units::TIMER_STAGE), device(units::TIMER_DRAIN), setup.inner.first()) else {
                    return Unit::Still;
                };
                let mut nodes = [0; 8];
                for (slot, &at) in nodes.iter_mut().zip(&setup.nodes) {
                    *slot = at;
                }
                Unit::Timer(Timer {
                    cmos,
                    nodes,
                    third,
                    stage,
                    drain,
                    // It goes on as it was; what its legs see is looked at before anything else.
                    high: was[0] > 0.5,
                    powered: false,
                    set: f64::NAN,
                    last: None,
                    since: sim.time(),
                    rounds: Rounds::after(was[units::TIMER_SHARE], was[units::TIMER_ROUND]),
                    warm: crate::heat::timer(setup.def.number, setup.celsius.unwrap_or(crate::doc::AMBIENT_C)),
                })
            }
            Model::Relay { volts, ohms, .. } => {
                let (Some(coil), Some(make), Some(breaks)) = (device(units::RELAY_COIL), device(units::RELAY_MAKE), device(units::RELAY_BREAK)) else {
                    return Unit::Still;
                };
                let held = was[0] > 0.9;
                if held {
                    let _ = sim.update_device(make, contact(true));
                    let _ = sim.update_device(breaks, contact(false));
                }
                Unit::Relay(Relay {
                    coil,
                    make,
                    breaks,
                    pick: 0.75 * volts / ohms,
                    drop: 0.15 * volts / ohms,
                    armature: if held { Armature::Held } else { Armature::Rest },
                    amps: 0.0,
                })
            }
            Model::Scr { gate, hold, .. } | Model::Triac { gate, hold, .. } => {
                let triac = matches!(setup.def.model, Model::Triac { .. });
                let Some(switch) = device(units::LATCH_SWITCH) else {
                    return Unit::Still;
                };
                let (path, gates): (Vec<usize>, Vec<usize>) = if triac {
                    (
                        [1, 2].iter().filter_map(|index| device(*index)).collect(),
                        [units::TRIAC_GATE, units::TRIAC_GATE + 1].iter().filter_map(|index| device(*index)).collect(),
                    )
                } else {
                    (device(units::LATCH_PATH).into_iter().collect(), device(units::SCR_GATE).into_iter().collect())
                };
                let mut latch = Latch {
                    kind: if triac { LatchKind::Triac } else { LatchKind::Scr },
                    nodes: [node(0), node(1)],
                    switch,
                    path,
                    gate: gates,
                    fires: gate,
                    hold,
                    on: false,
                    since: sim.time(),
                    last: None,
                    rounds: Rounds::after(was[units::LATCH_SHARE], was[units::LATCH_ROUND]),
                };
                if was[0] > 0.5 {
                    latch.turn(sim, true);
                }
                Unit::Latch(latch)
            }
            Model::Diac { volts } => {
                let Some(switch) = device(units::LATCH_SWITCH) else {
                    return Unit::Still;
                };
                let mut latch = Latch {
                    kind: LatchKind::Diac,
                    nodes: [node(0), node(1)],
                    switch,
                    path: vec![switch],
                    gate: Vec::new(),
                    fires: volts,
                    hold: 0.5e-3,
                    on: false,
                    since: sim.time(),
                    last: None,
                    rounds: Rounds::after(was[units::LATCH_SHARE], was[units::LATCH_ROUND]),
                };
                if was[0] > 0.5 {
                    latch.turn(sim, true);
                }
                Unit::Latch(latch)
            }
            Model::Lamp { watts, .. } => {
                let Some(device) = device(0) else {
                    return Unit::Still;
                };
                let (hot, cold) = setup.def.filament();
                // What it gives off goes with the fourth power of its temperature.
                let heat = f64::from(was[1]).clamp(0.0, 16.0).powf(0.25).max(COLD);
                // On average it is what it was told to be, where it was told.
                let mean = match setup.was.filter(|was| was[units::LAMP_OHMS] > 0.0) {
                    Some(was) => [f64::from(was[units::LAMP_LIGHT]), f64::from(was[units::LAMP_POWER]), f64::from(was[units::LAMP_OHMS])],
                    None => [light_of(heat), heat.powi(4), (hot * heat.powf(1.2)).max(cold)],
                };
                let mut lamp = Lamp {
                    device,
                    nodes: [node(0), node(1)],
                    hot,
                    cold,
                    watts,
                    heat,
                    ohms: cold,
                    last: sim.time(),
                    mean,
                    told: [Told::of(mean[0] as f32), Told::of(mean[1] as f32)],
                    told_ohms: mean[2],
                };
                lamp.warm(sim, true);
                Unit::Lamp(lamp)
            }
            Model::Microphone { .. } => {
                let Some(source) = device(units::MIC_SOURCE) else {
                    return Unit::Still;
                };
                let (sound, tone, claps) = units::mic_set(&setup.set);
                // Claps that were made in a circuit before this one are not made again.
                let mut microphone = Microphone {
                    source,
                    def: setup.def,
                    sound,
                    tone,
                    claps,
                    clapped: claps,
                    until: None,
                    given: None,
                };
                microphone.give(sim);
                Unit::Microphone(microphone)
            }
            Model::Cell { .. } => {
                let (Some(source), Some(&plus), Some(&minus)) = (device(units::CELL_SOURCE), setup.nodes.get(units::CELL_PLUS), setup.nodes.get(units::CELL_MINUS)) else {
                    return Unit::Still;
                };
                let (set_left, pace, fresh) = units::cell_set(&setup.set);
                // An edit to the circuit does not fill it again: it goes on from what was
                // left, unless another share has been set on it since, or another one
                // put in its place.
                let same = |was: &Shown| (f64::from(was[units::CELL_FROM]) - set_left).abs() < 1e-6 && (f64::from(was[units::CELL_FRESH]) - fresh).abs() < 0.5;
                let charge = match setup.was {
                    Some(was) if was[units::CELL_OHMS] > 0.0 && same(&was) => units::Charge::held_back(f64::from(was[units::CELL_LEFT]), f64::from(was[units::CELL_HELD])),
                    _ => units::Charge::new(set_left),
                };
                let mut cell = Cell {
                    source,
                    nodes: [plus, minus],
                    def: setup.def,
                    charge,
                    from: set_left,
                    celsius: setup.celsius.unwrap_or(units::CELL_SHEET_CELSIUS),
                    pace,
                    fresh,
                    last: sim.time(),
                    amps: 0.0,
                    given: None,
                };
                cell.give(sim);
                Unit::Cell(cell)
            }
            Model::Motion { small } => {
                let (Some(driver), Some(&rail)) = (device(units::MOTION_DRIVER), setup.inner.get(units::MOTION_RAIL)) else {
                    return Unit::Still;
                };
                let (address, _) = units::motion_pins(small);
                let mut sensor = kislap_esp::parts::Mpu6050::new(setup.seed.wrapping_mul(0x9E37_79B9).wrapping_add(17));
                sensor.set_motion(motion_of(&setup.set));
                Unit::Motion(Box::new(MotionUnit {
                    sensor,
                    rail,
                    ground: node(units::MOTION_GND),
                    scl: node(units::MOTION_SCL),
                    sda: node(units::MOTION_SDA),
                    address: node(address),
                    driver,
                    powered: false,
                    edges: std::collections::VecDeque::new(),
                    by_pins: crate::pinbus::TwoWireEnd::default(),
                }))
            }
            Model::Motor { rpm, .. } => {
                let (Some(winding), Some(spin), Some(takes), Some(hold), Some(&shaft)) = (
                    device(units::MOTOR_WINDING),
                    device(units::MOTOR_SPIN),
                    device(units::MOTOR_TAKES),
                    device(units::MOTOR_HOLD),
                    setup.inner.first(),
                ) else {
                    return Unit::Still;
                };
                let spec = setup.def.motor();
                let (load, held) = motor_set(&setup.set);
                let mut motor = Motor {
                    minus: node(1),
                    shaft,
                    winding,
                    takes,
                    hold,
                    spec,
                    free_speed: rpm * std::f64::consts::TAU / 60.0,
                    load,
                    held,
                    way: None,
                    set: 0.0,
                    angle: f64::from(was[units::MOTOR_ANGLE]).rem_euclid(std::f64::consts::TAU),
                    last: sim.time(),
                    now: 0.0,
                    mean: f64::from(was[units::MOTOR_SPEED]),
                    told: Told::of(was[units::MOTOR_SPEED]),
                    turned: 0.0,
                };
                // It goes on turning as it turned in the circuit before this one.
                let turned = f64::from(was[units::MOTOR_NOW]);
                if turned.is_finite() && turned.abs() > 1e-3 && !held {
                    sim.set_state(spin, turned * spec.free);
                    motor.now = turned;
                    motor.turn(sim, turned.signum());
                }
                Unit::Motor(motor)
            }
            Model::Driver { chip } => {
                let mut switches = [0; 8];
                for (index, slot) in switches.iter_mut().enumerate() {
                    let Some(switch) = device(index) else {
                        return Unit::Still;
                    };
                    *slot = switch;
                }
                let now = sim.time();
                let rounds = [0, 1].map(|bridge| Rounds::after(was[units::DRIVER_SHARE[bridge]].abs(), was[units::DRIVER_ROUND[bridge]]));
                Unit::Driver(Box::new(Driver {
                    spec: chip.spec(),
                    at: chip.pins(),
                    nodes: setup.nodes.clone(),
                    switches,
                    closed: [false; 8],
                    levels: [false; crate::symbols::LEGS],
                    awake: false,
                    hot: setup.set.get(units::DRIVER_SET_HOT).is_some_and(|hot| *hot > 0.5),
                    does: [units::DRIVER_OFF; 2],
                    way: [0, 1].map(|bridge| if was[units::DRIVER_SHARE[bridge]] < 0.0 { -1.0 } else { 1.0 }),
                    since: [now; 2],
                    rounds,
                }))
            }
            Model::Servo { sixty, band, endless, .. } => {
                let (Some(winding), Some(takes), Some(hold), Some(&shaft), Some(&second)) = (
                    device(units::MOTOR_WINDING),
                    device(units::MOTOR_TAKES),
                    device(units::MOTOR_HOLD),
                    setup.inner.first(),
                    setup.inner.get(units::SERVO_SECOND),
                ) else {
                    return Unit::Still;
                };
                let mut switches = [0; 4];
                for (index, slot) in switches.iter_mut().enumerate() {
                    let Some(switch) = device(units::SERVO_SWITCHES + index) else {
                        return Unit::Still;
                    };
                    *slot = switch;
                }
                let (load, hand) = motor_set(&setup.set);
                let stood = f64::from(was[units::SERVO_ANGLE]);
                Unit::Servo(Box::new(Servo {
                    motor: Motor {
                        minus: second,
                        shaft,
                        winding,
                        takes,
                        hold,
                        spec: setup.def.motor(),
                        free_speed: (10.0 / sixty) * std::f64::consts::TAU / 60.0,
                        load,
                        held: hand,
                        way: None,
                        set: 0.0,
                        angle: 0.0,
                        last: sim.time(),
                        now: 0.0,
                        mean: 0.0,
                        told: Told::of(0.0),
                        turned: 0.0,
                    },
                    signal: node(units::SERVO_SIGNAL),
                    plus: node(units::SERVO_PLUS),
                    ground: node(units::SERVO_GND),
                    switches,
                    closed: [false; 4],
                    band,
                    endless,
                    hand,
                    level: 0.0,
                    high: false,
                    top: 0.0,
                    rose: None,
                    width: 0.0,
                    heard: None,
                    asks: 0.0,
                    drive: 0.0,
                    until: 0.0,
                    // It stands where it stood. One that is new stands in its middle,
                    // as it comes out of its bag.
                    angle: if setup.was.is_some() && stood.is_finite() { stood } else { 90.0 },
                    stop: 0.0,
                    travel: 0.0,
                    mark: None,
                    pace: Told::of(0.0),
                    powered: false,
                }))
            }
            Model::RelayBoard { low } => {
                let (Some(coil), Some(make), Some(breaks)) = (device(units::RELAY_COIL), device(units::RELAY_MAKE), device(units::RELAY_BREAK)) else {
                    return Unit::Still;
                };
                let held = was[0] > 0.9;
                if held {
                    let _ = sim.update_device(make, contact(true));
                    let _ = sim.update_device(breaks, contact(false));
                }
                let rated = units::RELAY_BOARD_VOLTS / units::RELAY_BOARD_OHMS;
                Unit::RelayBoard(RelayBoard {
                    relay: Relay {
                        coil,
                        make,
                        breaks,
                        pick: 0.75 * rated,
                        drop: 0.15 * rated,
                        armature: if held { Armature::Held } else { Armature::Rest },
                        amps: 0.0,
                    },
                    low,
                    signal: node(units::RELAY_BOARD_SIGNAL),
                    plus: node(units::RELAY_BOARD_PLUS),
                    ground: node(units::RELAY_BOARD_GROUND),
                    asked: false,
                    light: false,
                })
            }
            Model::FetBoard { fet } => {
                let Some(switch) = device(units::FET_SWITCH) else {
                    return Unit::Still;
                };
                Unit::Fet(Fet {
                    signal: node(units::FET_SIGNAL),
                    ground: node(units::FET_SUPPLY_GROUND),
                    minus: node(units::FET_MINUS),
                    switch,
                    threshold: fet.spec().threshold,
                    on: false,
                    since: sim.time(),
                    rounds: Rounds::after(was[units::FET_SHARE], was[units::FET_ROUND]),
                    amps: 0.0,
                    keeps: 0.0,
                    most: (0.0, 0.0),
                })
            }
            Model::Sinks { board } => {
                let count = if board { units::SINKS_ON_BOARD } else { units::SINKS };
                let mut each = Vec::with_capacity(count);
                for which in 0..count {
                    let Some(switch) = device(units::sink_switch(board, which)) else {
                        return Unit::Still;
                    };
                    each.push((node(units::sink_pins(board, which).0), switch));
                }
                Unit::Sinks(Sinks {
                    each,
                    ground: node(if board { units::SINK_BOARD_GROUND } else { units::SINKS_GROUND }),
                    on: vec![false; count],
                })
            }
            Model::Stepper { .. } => {
                let mut coils = [0; 4];
                for (index, slot) in coils.iter_mut().enumerate() {
                    let Some(coil) = device(index) else {
                        return Unit::Still;
                    };
                    *slot = coil;
                }
                let spec = setup.def.stepper();
                let (load, held) = motor_set(&setup.set);
                // It stands where it stood, and has made the turns it had made.
                let stood = f64::from(was[units::STEPPER_ANGLE]);
                let place = if stood.is_finite() { stood * spec.ratio } else { 0.0 };
                let turned = f64::from(was[units::STEPPER_TURNS]);
                Unit::Stepper(Box::new(Stepper {
                    spec,
                    coils,
                    place,
                    speed: 0.0,
                    began: place,
                    turned_before: if turned.is_finite() { turned } else { 0.0 },
                    last: sim.time(),
                    field: None,
                    asked: 0.0,
                    made: 0.0,
                    told: [0.0; 2],
                    load,
                    held,
                    on: 0,
                    does: units::STEPPER_LIMP,
                }))
            }
            Model::Brushless { .. } => {
                let (Some(winding), Some(spin), Some(takes), Some(air), Some(&shaft), Some(&star)) = (
                    device(units::BRUSHLESS_WINDING),
                    device(units::BRUSHLESS_SPIN),
                    device(units::BRUSHLESS_TAKES),
                    device(units::BRUSHLESS_AIR),
                    setup.inner.get(units::BRUSHLESS_SHAFT),
                    setup.inner.get(units::BRUSHLESS_STAR),
                ) else {
                    return Unit::Still;
                };
                let stood = f64::from(was[units::BRUSHLESS_ANGLE]);
                let way = setup.mate.map_or(1.0, |mate| mate.way);
                let mut motor = Brushless {
                    def: setup.def,
                    spec: setup.def.brushless(),
                    shaft,
                    star,
                    winding,
                    spin,
                    takes,
                    air,
                    propeller: setup.def.propeller(&setup.set),
                    fresh: false,
                    driven: match setup.mate {
                        Some(mate) if mate.wires == 3 => units::BRUSHLESS_WIRED,
                        Some(_) => units::BRUSHLESS_A_WIRE_SHORT,
                        None => units::BRUSHLESS_ALONE,
                    },
                    way,
                    set: None,
                    angle: if stood.is_finite() { stood.rem_euclid(std::f64::consts::TAU) } else { 0.0 },
                    last: sim.time(),
                    now: 0.0,
                    mean: 0.0,
                    told: 0.0,
                    amps: 0.0,
                    volts: 0.0,
                };
                motor.weigh(sim);
                // It goes on turning as it turned in the circuit before this one.
                let generated = f64::from(was[units::BRUSHLESS_VOLTS]);
                if generated.is_finite() && generated > BRUSHLESS_TURNS {
                    sim.set_state(spin, generated);
                    motor.tune(sim, Some(generated));
                    motor.volts = generated;
                    motor.mean = 60.0 * motor.spec.turns(generated) * way;
                    motor.told = (0.1 * motor.mean).round() * 10.0;
                }
                Unit::Brushless(Box::new(motor))
            }
            Model::Esc { cells, .. } => {
                let mut phases = [0; 3];
                for (index, slot) in phases.iter_mut().enumerate() {
                    let Some(phase) = device(units::ESC_PHASES + index) else {
                        return Unit::Still;
                    };
                    *slot = phase;
                }
                let now = sim.time();
                // One that was armed stays armed, and one that drove goes on driving: a
                // wire moved somewhere else in the circuit is not its battery taken away.
                let does = was[units::ESC_DOES];
                let resumes = setup.was.is_some() && (does == units::ESC_ARMED || does == units::ESC_DRIVES);
                let (limit, drive) = (f64::from(was[units::ESC_LIMIT]), f64::from(was[units::ESC_DRIVE]));
                Unit::Esc(Box::new(Esc {
                    spec: setup.def.esc(),
                    most_cells: cells,
                    signal: node(units::ESC_SIGNAL),
                    rail: node(units::ESC_BEC),
                    ground: node(units::ESC_GND),
                    plus: node(units::ESC_PLUS),
                    minus: node(units::ESC_MINUS),
                    phases,
                    link: device(units::ESC_LINK),
                    gate: device(units::ESC_GATE),
                    mate: setup.mate,
                    level: 0.0,
                    high: false,
                    top: 0.0,
                    rose: None,
                    width: if resumes { 1e-6 * f64::from(was[units::ESC_WIDTH]) } else { 0.0 },
                    heard: resumes.then_some(now),
                    does: if resumes { does } else { units::ESC_OFF },
                    since: now,
                    zero_since: None,
                    cells: if resumes { f64::from(was[units::ESC_CELLS]) } else { 0.0 },
                    drive: if resumes && does == units::ESC_DRIVES && drive.is_finite() { drive.clamp(0.0, 1.0) } else { 0.0 },
                    limit: if resumes && limit.is_finite() && limit > 0.0 { limit.min(1.0) } else { 1.0 },
                    set: (0.0, 0.0),
                    closed: false,
                    hot: setup.set.get(units::ESC_SET_HOT).is_some_and(|hot| *hot > 0.5),
                    amps: 0.0,
                    told: Told::of(if resumes { was[units::ESC_DRIVE] } else { 0.0 }),
                }))
            }
            Model::Radio { chip } => crate::radiolive::RadioUnit::new(setup, chip).map_or(Unit::Still, |radio| Unit::Radio(Box::new(radio))),
            _ => Unit::Still,
        }
    }

    /// Gives it what has been set on the part anew, without starting the circuit again.
    pub fn set(&mut self, set: &[f64]) {
        match self {
            Unit::Motion(unit) => unit.sensor.set_motion(motion_of(set)),
            // Another sound, or a clap: the source inside it is set when it is next looked at.
            Unit::Microphone(microphone) => (microphone.sound, microphone.tone, microphone.claps) = units::mic_set(set),
            Unit::Cell(cell) => {
                let (left, pace, fresh) = units::cell_set(set);
                // Another share set on it is a cell put in anew, and so is another one
                // put in its place. Its pace alone leaves it as full as it is.
                if (left - cell.from).abs() > 1e-9 || (fresh - cell.fresh).abs() > 0.5 {
                    cell.charge = units::Charge::new(left);
                    cell.from = left;
                    cell.fresh = fresh;
                }
                cell.pace = pace;
            }
            // What it then does about it, it does when it is next looked at.
            Unit::Motor(motor) => (motor.load, motor.held) = motor_set(set),
            Unit::Driver(driver) => driver.hot = set.get(units::DRIVER_SET_HOT).is_some_and(|hot| *hot > 0.5),
            Unit::Servo(servo) => (servo.motor.load, servo.hand) = motor_set(set),
            Unit::Stepper(stepper) => (stepper.load, stepper.held) = motor_set(set),
            // Another propeller: it is weighed and met by the air when it is next looked at.
            Unit::Brushless(motor) => {
                let propeller = motor.def.propeller(set);
                if propeller != motor.propeller {
                    motor.propeller = propeller;
                    motor.fresh = true;
                }
            }
            Unit::Esc(esc) => esc.hot = set.get(units::ESC_SET_HOT).is_some_and(|hot| *hot > 0.5),
            Unit::Radio(radio) => radio.set(set),
            _ => {}
        }
    }

    /// Whether anything is to be looked after.
    pub fn watches(&self) -> bool {
        !matches!(self, Unit::Still)
    }

    /// Looks at the circuit as the solver has just left it, and does what the part does.
    /// Returns the moment at which it expects to have to act next, if it can tell: the
    /// solver is then made to stop exactly there.
    pub fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        match self {
            Unit::Still => None,
            Unit::Timer(timer) => timer.watch(sim),
            Unit::Relay(relay) => relay.watch(sim),
            Unit::Latch(latch) => latch.watch(sim),
            Unit::Lamp(lamp) => {
                lamp.warm(sim, false);
                None
            }
            Unit::Microphone(microphone) => microphone.watch(sim),
            Unit::Cell(cell) => cell.watch(sim),
            Unit::Motion(unit) => unit.watch(sim),
            Unit::Motor(motor) => motor.watch(sim),
            Unit::Driver(driver) => driver.watch(sim),
            Unit::Servo(servo) => servo.watch(sim),
            Unit::RelayBoard(board) => board.watch(sim),
            Unit::Fet(fet) => fet.watch(sim),
            Unit::Stepper(stepper) => stepper.watch(sim),
            Unit::Sinks(sinks) => sinks.watch(sim),
            Unit::Brushless(motor) => motor.watch(sim),
            Unit::Esc(esc) => esc.watch(sim),
            Unit::Radio(radio) => radio.watch(sim),
        }
    }

    pub fn shown(&self) -> Shown {
        let mut shown = [0.0; 8];
        match self {
            Unit::Still => {}
            Unit::Timer(timer) => {
                shown[0] = f32::from(u8::from(timer.high));
                shown[1] = f32::from(u8::from(timer.powered && !timer.high));
                shown[2] = f32::from(u8::from(timer.powered));
                (shown[units::TIMER_SHARE], shown[units::TIMER_ROUND]) = timer.rounds.shown();
            }
            Unit::Relay(relay) => {
                shown[0] = match relay.armature {
                    Armature::Rest => 0.0,
                    Armature::Pulling(_) | Armature::Falling(_) => 0.5,
                    Armature::Held => 1.0,
                };
                shown[1] = relay.amps as f32;
            }
            Unit::Latch(latch) => {
                shown[0] = f32::from(u8::from(latch.on));
                (shown[units::LATCH_SHARE], shown[units::LATCH_ROUND]) = latch.rounds.shown();
            }
            Unit::Lamp(lamp) => {
                shown[0] = light_of(lamp.heat) as f32;
                shown[1] = lamp.heat.powi(4) as f32;
                shown[2] = lamp.ohms as f32;
                shown[units::LAMP_LIGHT] = lamp.told[0].share();
                shown[units::LAMP_POWER] = lamp.told[1].share();
                shown[units::LAMP_OHMS] = lamp.told_ohms as f32;
            }
            Unit::Cell(cell) => {
                let (volts, ohms) = cell.given.unwrap_or((0.0, 0.0));
                shown[units::CELL_LEFT] = cell.charge.left as f32;
                shown[units::CELL_FROM] = cell.from as f32;
                shown[units::CELL_EMF] = volts as f32;
                shown[units::CELL_OHMS] = ohms as f32;
                shown[units::CELL_AMPS] = cell.amps as f32;
                shown[units::CELL_FRESH] = cell.fresh as f32;
                shown[units::CELL_HELD] = cell.charge.held() as f32;
                shown[units::CELL_WARM] = cell.celsius as f32;
            }
            Unit::Microphone(microphone) => {
                let (decibels, hertz) = microphone.given.unwrap_or((0.0, 0.0));
                shown[units::MIC_HEARS] = decibels as f32;
                shown[units::MIC_PITCH] = hertz as f32;
            }
            Unit::Motion(unit) => {
                let measured = unit.sensor.last();
                shown[0] = f32::from(u8::from(unit.powered));
                shown[1] = f32::from(u8::from(unit.powered && unit.sensor.awake()));
                shown[2] = measured[0] as f32;
                shown[3] = measured[1] as f32;
                shown[4] = measured[2] as f32;
                shown[5] = unit.sensor.sample_rate() as f32;
                shown[6] = unit.sensor.waiting() as f32 / 1024.0;
                shown[7] = f32::from(u8::from(unit.sensor.interrupts()));
            }
            Unit::Motor(motor) => {
                shown[units::MOTOR_SPEED] = motor.told.share();
                shown[units::MOTOR_HELD] = f32::from(u8::from(motor.held));
                shown[units::MOTOR_STILL] = f32::from(u8::from(motor.way.is_none()));
                shown[units::MOTOR_ANGLE] = motor.angle as f32;
                shown[units::MOTOR_NOW] = motor.now as f32;
                shown[units::MOTOR_LOAD] = motor.load as f32;
            }
            Unit::Driver(driver) => {
                for bridge in 0..2 {
                    shown[units::DRIVER_DOES[bridge]] = driver.does[bridge];
                    let (share, round) = driver.rounds[bridge].shown();
                    shown[units::DRIVER_SHARE[bridge]] = share * driver.way[bridge];
                    shown[units::DRIVER_ROUND[bridge]] = round;
                }
                shown[units::DRIVER_AWAKE] = f32::from(u8::from(driver.awake));
                shown[units::DRIVER_HOT] = f32::from(u8::from(driver.hot));
            }
            Unit::Servo(servo) => {
                shown[units::SERVO_ANGLE] = servo.angle as f32;
                shown[units::SERVO_ASKED] = units::servo_degrees(servo.width) as f32;
                shown[units::SERVO_PULSES] = f32::from(u8::from(servo.powered && servo.heard.is_some_and(|heard| servo.motor.last - heard < SERVO_LISTENS)));
                shown[units::SERVO_WIDTH] = (1e6 * servo.width) as f32;
                shown[units::SERVO_DRIVEN] = servo.asks as f32;
                shown[units::SERVO_STOP] = servo.stop as f32;
                shown[units::SERVO_HELD] = f32::from(u8::from(servo.hand));
                shown[units::SERVO_NOW] = servo.pace.share();
            }
            Unit::RelayBoard(board) => {
                shown[0] = match board.relay.armature {
                    Armature::Rest => 0.0,
                    Armature::Pulling(_) | Armature::Falling(_) => 0.5,
                    Armature::Held => 1.0,
                };
                shown[1] = board.relay.amps as f32;
                shown[units::RELAY_BOARD_LIGHT] = f32::from(u8::from(board.light));
                shown[units::RELAY_BOARD_ASKED] = f32::from(u8::from(board.asked));
            }
            Unit::Fet(fet) => {
                shown[units::FET_ON] = f32::from(u8::from(fet.on));
                (shown[units::FET_SHARE], shown[units::FET_ROUND]) = fet.rounds.shown();
                shown[units::FET_AMPS] = fet.amps as f32;
                shown[units::FET_KEEPS] = fet.keeps as f32;
            }
            Unit::Stepper(stepper) => {
                let (angle, turns) = stepper.shaft();
                shown[units::STEPPER_ANGLE] = angle as f32;
                shown[units::STEPPER_PACE] = (0.1 * stepper.told[0]) as f32;
                shown[units::STEPPER_ASKED] = (0.1 * stepper.told[1]) as f32;
                shown[units::STEPPER_COILS] = f32::from(stepper.on);
                shown[units::STEPPER_DOES] = stepper.does;
                shown[units::STEPPER_TURNS] = turns as f32;
                shown[units::STEPPER_LOAD] = stepper.load as f32;
                shown[units::STEPPER_HELD] = f32::from(u8::from(stepper.held));
            }
            // Which of its switches are on, a bit for each.
            Unit::Sinks(sinks) => {
                shown[0] = sinks.on.iter().enumerate().map(|(index, on)| f32::from(u8::from(*on)) * f32::from(1u8 << index)).sum();
            }
            Unit::Brushless(motor) => {
                shown[units::BRUSHLESS_SPEED] = motor.told as f32;
                shown[units::BRUSHLESS_ANGLE] = motor.angle as f32;
                shown[units::BRUSHLESS_DRIVEN] = motor.driven;
                shown[units::BRUSHLESS_AMPS] = motor.amps.max(0.0) as f32;
                shown[units::BRUSHLESS_VOLTS] = motor.volts as f32;
                shown[units::BRUSHLESS_PROPELLER] = motor.propeller as f32;
                shown[units::BRUSHLESS_NOW] = motor.now as f32;
            }
            Unit::Esc(esc) => {
                shown[units::ESC_DOES] = esc.does;
                shown[units::ESC_CELLS] = esc.cells as f32;
                shown[units::ESC_WIDTH] = (1e6 * esc.width).round() as f32;
                shown[units::ESC_DRIVE] = esc.told.share();
                shown[units::ESC_LIMIT] = esc.limit as f32;
                shown[units::ESC_AMPS] = esc.amps as f32;
                shown[units::ESC_MOTOR] = match esc.mate {
                    Some(mate) if mate.wires == 3 => units::BRUSHLESS_WIRED,
                    Some(_) => units::BRUSHLESS_A_WIRE_SHORT,
                    None => units::BRUSHLESS_ALONE,
                };
                shown[units::ESC_HOT] = f32::from(u8::from(esc.hot));
            }
            Unit::Radio(radio) => shown = radio.shown(),
        }
        shown
    }
}

impl Timer {
    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        let ground = sim.node_voltage(self.nodes[units::TIMER_GND]);
        let at = |pin: usize| sim.node_voltage(self.nodes[pin]) - ground;
        let supply = at(units::TIMER_VCC);
        let powered = supply >= if self.cmos { 1.4 } else { 3.0 };
        // How far TRIG is above a third of the supply, and THRES below two thirds: the
        // output goes high when the first is used up, and low when the second is. The
        // thirds are read off the three resistors themselves, so that a voltage on CTRL
        // moves them as it does in the chip. Where parts drift as they warm the two have
        // moved apart by what its sheet states (`heat::timer`).
        let to_set = at(units::TIMER_TRIG) - self.warm.1 * (sim.node_voltage(self.third) - ground);
        let to_clear = self.warm.0 * at(units::TIMER_CTRL) - at(units::TIMER_THRES);
        let slack = 1e-4 * supply.abs() + 2e-5;
        let mut high = self.high;
        if !powered || at(units::TIMER_RESET) < 0.7 {
            high = false;
        } else if to_set < slack {
            // TRIG wins over THRES, as it does in the chip.
            high = true;
        } else if to_clear < slack {
            high = false;
        }

        let (volts, ohms) = if powered { units::timer_output(self.cmos, high, supply) } else { (0.0, 1e5) };
        if high != self.high || powered != self.powered || !((volts - self.set).abs() <= 0.01) {
            let _ = sim.update_device(
                self.stage,
                DeviceKind::VoltageSource {
                    wave: Waveform::Dc(volts),
                    series_ohms: ohms,
                },
            );
            self.set = volts;
        }
        let drains = powered && !high;
        if drains != (self.powered && !self.high) {
            let _ = sim.update_device(
                self.drain,
                DeviceKind::Switch {
                    closed: drains,
                    on_ohms: 12.0,
                    off_ohms: 1e9,
                },
            );
        }
        let flipped = high != self.high || powered != self.powered;
        let now = sim.time();
        if high != self.high {
            self.rounds.turned(high, now);
            self.since = now;
        } else {
            self.rounds.waited(self.since, now);
        }
        self.high = high;
        self.powered = powered;

        // When will the input that is being waited for get there? From how fast it has
        // been coming, in a straight line: the solver stops there, and it is looked at
        // again. A capacitor that charges slows down as it goes, so the guess is early,
        // never late, and the next one is closer.
        let mut wish = None;
        if powered && !flipped {
            if let Some((then, was_set, was_clear)) = self.last {
                let (before, left) = if high { (was_clear, to_clear) } else { (was_set, to_set) };
                let passed = now - then;
                if passed > 0.0 && left < before && left > slack {
                    let rate = (before - left) / passed;
                    wish = Some(now + (left / rate).max(2e-9));
                }
            }
        }
        self.last = if flipped { None } else { Some((now, to_set, to_clear)) };
        wish
    }
}

impl Relay {
    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        let now = sim.time();
        self.amps = sim.pin_current(self.coil, 0).abs();
        match self.armature {
            Armature::Rest => {
                if self.amps >= self.pick {
                    // It leaves the contact it rests on at once, and is a while on its way.
                    let _ = sim.update_device(self.breaks, contact(false));
                    self.armature = Armature::Pulling(now + OPERATE);
                    return Some(now + OPERATE);
                }
            }
            Armature::Pulling(arrives) => {
                if self.amps < self.drop {
                    let _ = sim.update_device(self.breaks, contact(true));
                    self.armature = Armature::Rest;
                } else if now >= arrives - 1e-12 {
                    let _ = sim.update_device(self.make, contact(true));
                    self.armature = Armature::Held;
                } else {
                    return Some(arrives);
                }
            }
            Armature::Held => {
                if self.amps <= self.drop {
                    let _ = sim.update_device(self.make, contact(false));
                    self.armature = Armature::Falling(now + RELEASE);
                    return Some(now + RELEASE);
                }
            }
            Armature::Falling(arrives) => {
                if self.amps >= self.pick {
                    let _ = sim.update_device(self.make, contact(true));
                    self.armature = Armature::Held;
                } else if now >= arrives - 1e-12 {
                    let _ = sim.update_device(self.breaks, contact(true));
                    self.armature = Armature::Rest;
                } else {
                    return Some(arrives);
                }
            }
        }
        None
    }
}

impl Latch {
    fn turn(&mut self, sim: &mut Simulator, on: bool) {
        let (on_ohms, off_ohms) = (if self.kind == LatchKind::Diac { 1.0 } else { units::LATCH_SHUT }, units::LATCH_OPEN);
        let _ = sim.update_device(
            self.switch,
            DeviceKind::Switch {
                closed: on,
                on_ohms,
                off_ohms,
            },
        );
        self.on = on;
        self.since = sim.time();
        self.last = None;
        self.rounds.turned(on, self.since);
    }

    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        let now = sim.time();
        self.rounds.waited(self.since, now);
        let across = sim.node_voltage(self.nodes[0]) - sim.node_voltage(self.nodes[1]);
        // What passes through it, with its sign, and what goes into its gate.
        let through: f64 = match self.kind {
            LatchKind::Diac => sim.pin_current(self.switch, 0),
            _ => self
                .path
                .iter()
                .enumerate()
                .map(|(way, device)| sim.pin_current(*device, 0) * if way == 0 { 1.0 } else { -1.0 })
                .sum(),
        };
        let gate: f64 = self.gate.iter().map(|device| sim.pin_current(*device, 0).max(0.0)).sum();
        if !self.on {
            // How near it is to being fired: the current into its gate against the one
            // that fires it, and for a DIAC the voltage across it against the one it
            // breaks over at. An SCR needs its anode above its cathode as well.
            let (near, may) = match self.kind {
                LatchKind::Scr => (gate, across > 0.8),
                LatchKind::Triac => (gate, across.abs() > 1.0),
                LatchKind::Diac => (across.abs(), true),
            };
            if may && near >= self.fires * (1.0 - NEAR_ENOUGH) {
                self.turn(sim, true);
                // What it has switched is looked at again at once. A DIAC empties its
                // capacitor into the gate of a TRIAC within millionths of a second: the
                // TRIAC is fired by that, now, and not a step of the solver later.
                return Some(now + AT_ONCE);
            }
            // When will it get there? From how fast it has been coming, in a straight
            // line: the solver stops there, and it is looked at again. Without this it
            // is fired at the end of whichever step of the solver first finds it past
            // its mark, which is up to a step late, and another amount late in every
            // wave: the lamp of a dimmer then has another brightness in each.
            let mut wish = None;
            if let Some((then, before)) = self.last {
                let passed = now - then;
                if may && passed > 0.0 && near > before {
                    let rate = (near - before) / passed;
                    wish = Some(now + ((self.fires - near) / rate).max(2e-9));
                }
            }
            self.last = Some((now, near));
            return wish;
        }
        if now <= self.since {
            return None;
        }
        // It lets go when the current through it falls below what holds it, or has turned
        // round since it was last looked at: alternating current passes through nothing
        // twice in every cycle, and a step of the solver can be longer than that moment.
        let turned = self.last.is_some_and(|(_, before)| before * through < 0.0);
        let driven = self.kind != LatchKind::Diac && gate >= self.fires;
        if (through.abs() < self.hold || turned) && !driven {
            self.turn(sim, false);
            return None;
        }
        // When will the current be nothing, from how fast it is falling?
        let mut wish = None;
        if let Some((then, before)) = self.last {
            let passed = now - then;
            if passed > 0.0 && through.abs() < before.abs() && before * through > 0.0 {
                let rate = (before.abs() - through.abs()) / passed;
                wish = Some(now + (through.abs() / rate).max(2e-9));
            }
        }
        self.last = Some((now, through));
        wish
    }
}

impl Lamp {
    /// Lets the filament take up the power it has had since it was last looked at, less
    /// what it has given off, and sets its resistance to what it is at that heat.
    fn warm(&mut self, sim: &mut Simulator, first: bool) {
        let now = sim.time();
        let passed = (now - self.last).max(0.0);
        self.last = now;
        let across = sim.node_voltage(self.nodes[0]) - sim.node_voltage(self.nodes[1]);
        // In pieces short enough for the sum to follow: a filament gives off with the
        // fourth power of its temperature, which is steep.
        let pieces = (passed / 1e-3).ceil().clamp(1.0, 2000.0);
        for _ in 0..pieces as usize {
            let ohms = self.hot * self.heat.powf(1.2);
            let takes = across * across / ohms.max(1e-6) / self.watts;
            let gives = self.heat.powi(4) - COLD.powi(4);
            self.heat = (self.heat + (takes - gives) * (passed / pieces) / FILAMENT).clamp(COLD, 3.0);
        }
        // Its resistance goes with the 1.2th power of its temperature: at half its voltage
        // it takes more than half its current.
        let ohms = (self.hot * self.heat.powf(1.2)).max(self.cold);
        // Its light, its power and its resistance as whoever looks at the lamp would say
        // them: what they are on average. On the mains a filament is a little hotter and
        // a little cooler a hundred or a hundred and twenty times a second, and its light
        // goes with the eighth power of that: looked at sixty times a second it is
        // another figure every time.
        let blend = 1.0 - (-passed / MEAN_OVER).exp();
        for (mean, now) in self.mean.iter_mut().zip([light_of(self.heat), self.heat.powi(4), ohms]) {
            *mean += (now - *mean) * blend;
        }
        self.told[0].hears(self.mean[0]);
        self.told[1].hears(self.mean[1]);
        if !((self.mean[2] / self.told_ohms - 1.0).abs() <= 0.003) {
            self.told_ohms = self.mean[2];
        }
        if first || (ohms / self.ohms - 1.0).abs() > 0.02 {
            let _ = sim.update_device(self.device, DeviceKind::Resistor { ohms });
            self.ohms = ohms;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_is_told_in_whole_per_cent_and_does_not_flicker_between_two() {
        let mut told = Told::default();
        told.hears(0.5962);
        assert_eq!(told.share(), 0.6);
        // On the edge between two, and a little to either side of it: as it was told.
        for share in [0.5951, 0.5949, 0.5950, 0.6049, 0.6051, 0.5930] {
            told.hears(share);
            assert_eq!(told.share(), 0.6, "after {share}");
        }
        // Moved by most of one per cent, it is the nearest whole one.
        told.hears(0.6080);
        assert_eq!(told.share(), 0.61);
        assert_eq!(Told::of(0.37).share(), 0.37);
    }

    #[test]
    fn how_much_of_the_time_something_is_on_is_measured_from_one_coming_on_to_the_next() {
        let mut rounds = Rounds::default();
        assert_eq!(rounds.shown(), (0.0, 0.0));
        // On for 6 ms of every 10. Nothing is told before a whole round has been seen.
        rounds.turned(true, 0.0);
        rounds.turned(false, 0.006);
        assert_eq!(rounds.shown(), (0.0, 0.0));
        rounds.turned(true, 0.010);
        assert_eq!(rounds.shown(), (0.6, 0.010));
        // A little longer one way round than the other, as a TRIAC is, and each going off
        // a step of the solver early or late: from the second round on, what is told
        // stays as it is.
        let mut rounds = Rounds::default();
        let mut now = 0.0;
        rounds.turned(true, now);
        for round in 0..40 {
            let on = if round % 2 == 0 { 0.0062 } else { 0.0058 };
            let step = 0.000_02 * (f64::from(round * 7 % 5) - 2.0);
            rounds.turned(false, now + on + step);
            now += 0.010;
            rounds.turned(true, now);
            if round > 0 {
                assert_eq!(rounds.shown().0, 0.6, "after round {round}");
            }
        }
        // On for longer: within four rounds that is what is told.
        for _ in 0..4 {
            rounds.turned(false, now + 0.008);
            now += 0.010;
            rounds.turned(true, now);
        }
        assert_eq!(rounds.shown().0, 0.8);
        // The circuit before this one told so much: it goes on from there, and takes what
        // it then measures.
        let mut next = Rounds::after(0.8, 0.010);
        assert_eq!(next.shown(), (0.8, 0.010));
        next.turned(true, 0.0);
        next.turned(false, 0.002);
        next.turned(true, 0.010);
        assert_eq!(next.shown(), (0.2, 0.010));
        assert_eq!(Rounds::after(0.0, 0.0).shown(), (0.0, 0.0));
        // Nothing switches it for three rounds: it does not go round any more.
        rounds.waited(now, now + 0.029);
        assert_eq!(rounds.shown().1, 0.010);
        rounds.waited(now, now + 0.031);
        assert_eq!(rounds.shown(), (0.0, 0.0));
    }
}
