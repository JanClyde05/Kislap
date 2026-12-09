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
    Motion(Box<MotionUnit>),
    Motor(Motor),
    Driver(Box<Driver>),
    Servo(Box<Servo>),
    RelayBoard(RelayBoard),
    Fet(Fet),
    Stepper(Box<Stepper>),
    Sinks(Sinks),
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

/// The least a servo works on, V.
const SERVO_WAKES: f64 = 3.0;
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
        self.powered = supply >= SERVO_WAKES;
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
            _ => Unit::Still,
        }
    }

    /// Gives it what has been set on the part anew, without starting the circuit again.
    pub fn set(&mut self, set: &[f64]) {
        match self {
            Unit::Motion(unit) => unit.sensor.set_motion(motion_of(set)),
            // What it then does about it, it does when it is next looked at.
            Unit::Motor(motor) => (motor.load, motor.held) = motor_set(set),
            Unit::Driver(driver) => driver.hot = set.get(units::DRIVER_SET_HOT).is_some_and(|hot| *hot > 0.5),
            Unit::Servo(servo) => (servo.motor.load, servo.hand) = motor_set(set),
            Unit::Stepper(stepper) => (stepper.load, stepper.held) = motor_set(set),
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
            Unit::Motion(unit) => unit.watch(sim),
            Unit::Motor(motor) => motor.watch(sim),
            Unit::Driver(driver) => driver.watch(sim),
            Unit::Servo(servo) => servo.watch(sim),
            Unit::RelayBoard(board) => board.watch(sim),
            Unit::Fet(fet) => fet.watch(sim),
            Unit::Stepper(stepper) => stepper.watch(sim),
            Unit::Sinks(sinks) => sinks.watch(sim),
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
        // moves them as it does in the chip.
        let to_set = at(units::TIMER_TRIG) - (sim.node_voltage(self.third) - ground);
        let to_clear = at(units::TIMER_CTRL) - at(units::TIMER_THRES);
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
