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
///   enough supply to work.
/// - Relay: where its armature is (0 at rest, 1 pulled in, between while it moves), and
///   the current in its coil.
/// - Thyristor: whether it is on.
/// - Lamp: how bright it is (1 at its voltage), how much of its power it has, its
///   resistance now.
pub type Shown = [f32; 8];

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
/// How much heat a filament holds, as the seconds its rated power would take to bring it
/// from nothing to its working temperature.
const FILAMENT: f64 = 0.15;
/// The temperature of a cold filament as a share of its working one, counted from absolute
/// zero: room temperature against 2500 K or so. Its resistance, which goes with the 1.2th
/// power of that, is then a twelfth of what it is hot.
const COLD: f64 = 0.126;

pub enum Unit {
    /// Nothing to look after: the solver does all of it.
    Still,
    Timer(Timer),
    Relay(Relay),
    Latch(Latch),
    Lamp(Lamp),
    Motion(Box<MotionUnit>),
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
                let mut lamp = Lamp {
                    device,
                    nodes: [node(0), node(1)],
                    hot,
                    cold,
                    watts,
                    // What it gives off goes with the fourth power of its temperature.
                    heat: f64::from(was[1]).clamp(0.0, 16.0).powf(0.25).max(COLD),
                    ohms: cold,
                    last: sim.time(),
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
            _ => Unit::Still,
        }
    }

    /// Gives it what has been set on the part anew, without starting the circuit again.
    pub fn set(&mut self, set: &[f64]) {
        if let Unit::Motion(unit) = self {
            unit.sensor.set_motion(motion_of(set));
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
            }
            Unit::Relay(relay) => {
                shown[0] = match relay.armature {
                    Armature::Rest => 0.0,
                    Armature::Pulling(_) | Armature::Falling(_) => 0.5,
                    Armature::Held => 1.0,
                };
                shown[1] = relay.amps as f32;
            }
            Unit::Latch(latch) => shown[0] = f32::from(u8::from(latch.on)),
            Unit::Lamp(lamp) => {
                // Its light goes with about the eighth power of its temperature, and what
                // it gives off as heat with the fourth: a little less voltage is much
                // less light.
                let above = ((lamp.heat - COLD) / (1.0 - COLD)).max(0.0);
                shown[0] = if above < 0.3 { 0.0 } else { lamp.heat.powi(8).min(4.0) as f32 };
                shown[1] = lamp.heat.powi(4) as f32;
                shown[2] = lamp.ohms as f32;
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
        self.high = high;
        self.powered = powered;

        // When will the input that is being waited for get there? From how fast it has
        // been coming, in a straight line: the solver stops there, and it is looked at
        // again. A capacitor that charges slows down as it goes, so the guess is early,
        // never late, and the next one is closer.
        let now = sim.time();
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
    }

    fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        let now = sim.time();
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
            let fires = match self.kind {
                // An SCR needs its anode above its cathode as well as its gate current.
                LatchKind::Scr => gate >= self.fires && across > 0.8,
                LatchKind::Triac => gate >= self.fires && across.abs() > 1.0,
                LatchKind::Diac => across.abs() >= self.fires,
            };
            if fires {
                self.turn(sim, true);
            }
            return None;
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
        if first || (ohms / self.ohms - 1.0).abs() > 0.02 {
            let _ = sim.update_device(self.device, DeviceKind::Resistor { ohms });
            self.ohms = ohms;
        }
    }
}
