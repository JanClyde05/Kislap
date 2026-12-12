//! The simulation runs on its own thread so that the interface stays smooth however hard the
//! circuit is to solve. The interface sends commands and reads snapshots.

use kislap_avr::stk500;
use kislap_avr::{Avr, Drive, Isp, Ssd1306, Tiny85, CLOCK};
use kislap_pic::icsp;
use kislap_pic::{Kind, Pic};
use kislap_sim::{Circuit, DeviceKind, SimOptions, Simulator, Waveform};
use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// How many scope samples are kept: eight screens at 1000 samples a screen.
pub const SCOPE_BINS: usize = 8000;
/// Scope samples per division.
pub const BINS_PER_DIV: f64 = 100.0;

pub enum Command {
    Load {
        circuit: Circuit,
        probes: Vec<usize>,
        dt_max: f64,
        bin: f64,
        /// Capacitor voltages and inductor currents carried over from the previous circuit.
        states: Vec<(usize, f64)>,
        /// The boards with a microcontroller, and the firmware of each.
        boards: Vec<BoardSetup>,
        /// The chips the circuit itself powers, and the programmers.
        chips: Vec<ChipSetup>,
        /// The buzzers: what is listened to, to know how each sounds.
        buzzers: Vec<BuzzerSetup>,
        /// The parts that do something of their own beside the solver: a 555, a relay.
        units: Vec<crate::unitlive::UnitSetup>,
        /// The boards of the ESP32 family, and the program of each.
        esps: Vec<crate::esplive::EspSetup>,
        /// The displays that such a board finds on its bus: those of no Arduino.
        displays: Vec<crate::esplive::DisplaySetup>,
    },
    /// The reset button of a board.
    ResetBoard(usize),
    /// The reset button of a board of the ESP32 family.
    ResetEsp(usize),
    /// One of the two buttons of such a board goes down, or is let go.
    EspButton { board: usize, button: crate::esp::Button, down: bool },
    /// What is typed into the serial monitor of such a board.
    EspSend { board: usize, bytes: Vec<u8> },
    /// What of the world outside Kislap the sketches of such boards may reach.
    EspOutside(kislap_esp::Outside),
    /// Opens the servers of such a board to this computer, so that its browser can come:
    /// the one on `port` first.
    EspExpose { board: usize, port: u16 },
    /// What is published from the window of the broker, as whoever sits at the bench.
    Publish { topic: String, payload: Vec<u8>, retain: bool },
    /// Opens the broker to this computer, so that its programs can connect to it.
    BrokerOpen,
    /// What is set on a unit, changed while the circuit runs: how a sensor is held.
    UnitSet { unit: usize, set: Vec<f64> },
    /// As `avrdude` does: through a board that is wired as a programmer, write a program
    /// or the fuses into the chip on its wires.
    Upload { board: usize, job: stk500::Job },
    /// What mikroProg Suite tells a PIC programmer to do, and the chip it is set to.
    Program { chip: usize, task: (Kind, icsp::Task) },
    Update {
        device: usize,
        kind: DeviceKind,
    },
    /// What the circuit that was last loaded is to be read by, as meters read: the
    /// snapshot then carries what each has read (`Snapshot::gauges`).
    Gauges(Vec<kislap_sim::Gauge>),
    Timebase {
        dt_max: f64,
        bin: f64,
    },
    Run(bool),
    Speed(f64),
    /// Back to t = 0 with everything discharged.
    Restart,
    Quit,
    /// For a test: the thread that takes it breaks down, as a fault in a circuit would
    /// break it. And once more as soon as a circuit is given to the one that replaces it,
    /// if it is told to.
    #[cfg(test)]
    Break,
}

/// A board with a microcontroller, as the simulation needs it.
#[derive(Clone, Debug)]
pub struct BoardSetup {
    /// The firmware, as the Arduino IDE writes it: Intel HEX.
    pub hex: String,
    /// Each pin the program can use: its number on an Arduino, what stands for it in the
    /// solver, and its node.
    pub pins: Vec<(u8, crate::netlist::Driver, usize)>,
    /// The nodes of the board's ground and of its 5 V pin, which is its rail.
    pub ground: usize,
    pub supply: usize,
    /// The displays on its two-wire bus: the nodes of each one's supply and ground.
    pub displays: Vec<(usize, usize)>,
    /// Its reset pin, where it is joined to something: the resistor that tugs it down,
    /// and its node. And where it is joined to nothing, the source that shows it.
    pub reset: Option<(usize, usize)>,
    pub reset_shown: Option<usize>,
    /// How it is fed.
    pub feed: crate::supply::SupplySetup,
}

/// One pin of a chip that the circuit powers: what it is to the chip (a bit of a port), the
/// two resistors that stand for its output, and its node.
#[derive(Clone, Copy, Debug)]
pub struct PairPin {
    pub port: u8,
    pub bit: u8,
    /// Which of the part's pins it is.
    pub place: usize,
    pub up: usize,
    pub down: usize,
    pub node: usize,
}

/// A chip that the circuit powers, or a programmer, as the simulation needs it.
#[derive(Clone, Debug)]
pub enum ChipSetup {
    Tiny {
        /// What is in it, as a HEX file; nothing while it is new.
        flash: Option<String>,
        fuses: [u8; 3],
        pins: Vec<PairPin>,
        reset: usize,
        supply: usize,
        ground: usize,
    },
    Pic {
        kind: Kind,
        flash: Option<String>,
        pins: Vec<PairPin>,
        /// How many legs it has: what it shows is given leg by leg.
        legs: usize,
        reset: usize,
        supply: usize,
        ground: usize,
        /// The crystal between its clock legs, in hertz, if there is one.
        crystal: Option<f64>,
    },
    Programmer {
        /// The sources of its high-voltage, data and clock wires, each with its node.
        high: (usize, usize),
        data: (usize, usize),
        clock: (usize, usize),
        ground: usize,
        /// The node of its supply wire: a PICkit looks for the chip's supply on it before
        /// it does anything.
        supply: usize,
        tool: crate::doc::ProgTool,
    },
}

/// Every board of a circuit as the simulation needs it: its firmware, and the source and the
/// node of each of its pins.
pub(crate) fn board_setups(doc: &crate::doc::Doc, netlist: &crate::netlist::Netlist) -> Vec<BoardSetup> {
    use crate::doc::{PartKind, BOARD_5V, BOARD_GND, BOARD_PINS, BOARD_RST};
    use crate::netlist::Driver;
    netlist
        .boards
        .iter()
        .enumerate()
        .map(|(index, link)| {
            let hex = match doc.part(link.part).map(|part| &part.kind) {
                Some(PartKind::Board { firmware, .. }) => crate::firmware::hex_of(firmware).unwrap_or_default().to_owned(),
                _ => String::new(),
            };
            BoardSetup {
                hex,
                pins: BOARD_PINS
                    .iter()
                    .enumerate()
                    .filter_map(|(pin, number)| Some(((*number)?, link.drivers[pin], link.nodes[pin])))
                    .filter(|(_, driver, _)| *driver != Driver::None)
                    .collect(),
                ground: link.nodes[BOARD_GND],
                supply: link.nodes[BOARD_5V],
                displays: netlist
                    .displays
                    .iter()
                    .filter(|display| display.board.map(|(board, _)| board) == Some(index))
                    .map(|display| (display.nodes[1], display.nodes[0]))
                    .collect(),
                reset: link.reset.map(|(_, tug)| (tug, link.nodes[BOARD_RST])),
                reset_shown: match link.drivers[BOARD_RST] {
                    Driver::Source(device) => Some(device),
                    _ => None,
                },
                feed: crate::supply::SupplySetup::nano(link.feed, doc.heat.then(|| doc.room())),
            }
        })
        .collect()
}

/// Every chip that a circuit powers, and every programmer, as the simulation needs it.
pub(crate) fn chip_setups(doc: &crate::doc::Doc, netlist: &crate::netlist::Netlist) -> Vec<ChipSetup> {
    use crate::doc::PartKind;
    use crate::netlist::{ChipKind, Driver};
    netlist
        .chips
        .iter()
        .map(|link| {
            let part = doc.part(link.part).map(|part| &part.kind);
            let pair = |place: usize, port: u8, bit: u8| match link.drivers[place] {
                Driver::Pair(up, down) => Some(PairPin {
                    port,
                    bit,
                    place,
                    up,
                    down,
                    node: link.nodes[place],
                }),
                _ => None,
            };
            let source = |place: usize| match link.drivers[place] {
                Driver::Source(device) => (device, link.nodes[place]),
                _ => (0, link.nodes[place]),
            };
            match link.kind {
                ChipKind::Tiny => {
                    let (flash, fuses) = match part {
                        Some(PartKind::Tiny { flash, fuses, .. }) => (flash.clone(), *fuses),
                        _ => (None, crate::doc::new_fuses()),
                    };
                    ChipSetup::Tiny {
                        flash,
                        fuses,
                        pins: crate::doc::TINY_PINS
                            .iter()
                            .enumerate()
                            .filter_map(|(place, bit)| pair(place, 0, (*bit)?))
                            .collect(),
                        reset: link.nodes[crate::doc::TINY_RESET],
                        supply: link.nodes[crate::doc::TINY_VCC],
                        ground: link.nodes[crate::doc::TINY_GND],
                    }
                }
                ChipKind::Pic(model) => {
                    use kislap_pic::Leg;
                    let legs = model.kind().legs();
                    let first = |wanted: Leg| legs.iter().position(|(leg, _)| *leg == wanted).unwrap_or(0);
                    ChipSetup::Pic {
                        kind: model.kind(),
                        flash: match part {
                            Some(PartKind::Pic { flash, .. }) => flash.clone(),
                            _ => None,
                        },
                        pins: legs
                            .iter()
                            .enumerate()
                            .filter_map(|(place, (leg, _))| match leg {
                                Leg::Port(port, bit) => pair(place, *port, *bit),
                                _ => None,
                            })
                            .collect(),
                        legs: legs.len(),
                        reset: link.nodes[first(Leg::Reset)],
                        supply: link.nodes[first(Leg::Supply)],
                        ground: link.nodes[first(Leg::Ground)],
                        crystal: link.crystal,
                    }
                }
                ChipKind::Programmer => ChipSetup::Programmer {
                    high: source(0),
                    data: source(3),
                    clock: source(4),
                    ground: link.nodes[crate::doc::PROG_GND],
                    supply: link.nodes[1],
                    tool: match part {
                        Some(PartKind::Programmer { tool, .. }) => *tool,
                        _ => crate::doc::ProgTool::default(),
                    },
                },
            }
        })
        .collect()
}

/// A buzzer, as the simulation needs it: its two nodes, plus first; whether it makes its
/// own tone; and the frequency it is made for.
#[derive(Clone, Copy, Debug)]
pub struct BuzzerSetup {
    pub plus: usize,
    pub minus: usize,
    pub active: bool,
    pub hertz: f64,
}

/// How a buzzer sounds at one moment: its pitch in hertz, and how loud, 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tone {
    pub hertz: f32,
    pub level: f32,
}

/// What listens to a buzzer: it finds how often the voltage across it rises through its
/// middle, in the circuit's own time, and how far it swings.
struct Ear {
    setup: BuzzerSetup,
    high: f64,
    low: f64,
    mean: f64,
    above: bool,
    last_rise: f64,
    period: f64,
    last: f64,
}

impl Ear {
    fn new(setup: BuzzerSetup) -> Self {
        Self {
            setup,
            high: 0.0,
            low: 0.0,
            mean: 0.0,
            above: false,
            last_rise: -1.0,
            period: 0.0,
            last: 0.0,
        }
    }

    fn hear(&mut self, time: f64, volts: f64) {
        let passed = (time - self.last).max(0.0);
        self.last = time;
        // The highest and the lowest of the last few hundredths of a second.
        let forget = (passed / 0.03).min(1.0);
        self.high = self.high.max(volts) - (self.high.max(volts) - volts) * forget;
        self.low = self.low.min(volts) + (volts - self.low.min(volts)) * forget;
        self.mean += (volts - self.mean) * (passed / 0.004).min(1.0);
        let (middle, swing) = (0.5 * (self.high + self.low), self.high - self.low);
        if swing > 0.2 {
            if !self.above && volts > middle + 0.15 * swing {
                self.above = true;
                if self.last_rise >= 0.0 {
                    let period = time - self.last_rise;
                    self.period = if self.period > 0.0 && (period / self.period - 1.0).abs() < 0.3 {
                        0.6 * self.period + 0.4 * period
                    } else {
                        period
                    };
                }
                self.last_rise = time;
            } else if self.above && volts < middle - 0.15 * swing {
                self.above = false;
            }
        }
        // Nothing has risen for a while: it is no longer a tone.
        if time - self.last_rise > 0.06 {
            self.period = 0.0;
        }
    }

    fn tone(&self) -> Tone {
        if self.setup.active {
            // Its own oscillator starts at about a third of the voltage it is made for,
            // the right way round, faintly; at its five volts it is as loud as it gets.
            let starts = crate::doc::BUZZER_STARTS;
            let level = ((self.mean - starts) / (5.0 - starts)).clamp(0.0, 1.0);
            return Tone {
                hertz: self.setup.hertz as f32,
                level: if self.mean > starts { (0.2 + 0.8 * level) as f32 } else { 0.0 },
            };
        }
        if self.period <= 0.0 {
            return Tone::default();
        }
        let hertz = 1.0 / self.period;
        // It is loudest at the frequency it is made for, and falls away to both sides.
        let off = (hertz / self.setup.hertz).ln().abs();
        let response = 0.3 + 0.7 / (1.0 + 3.0 * off * off);
        // As loud as it gets with about the current it is made for through its coil: a
        // volt and a half across it.
        let swing = ((self.high - self.low) / 1.5).clamp(0.0, 1.0);
        Tone {
            hertz: hertz as f32,
            level: (swing * response) as f32,
        }
    }
}

/// What a programmer, or `avrdude`, has printed, and how far along it is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JobView {
    pub log: String,
    pub phase: String,
    pub progress: f32,
    /// Over: whether it went well.
    pub done: Option<bool>,
}

/// What a chip holds, when that has changed: for the circuit to keep.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChipImage {
    /// Counts the changes: the same number is the same contents.
    pub version: u32,
    pub hex: Option<String>,
    pub fuses: [u8; 3],
}

/// Why a chip does what it does, or does nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChipState {
    #[default]
    Running,
    /// It has power, and no program.
    Blank,
    /// Its reset pin is held low.
    Reset,
    /// A programmer has it.
    Programming,
    NoSupply,
    /// It is set to run from a crystal, and there is none on its clock pins.
    NoClock,
}

/// What a chip or a programmer is doing, as the interface shows it.
#[derive(Clone, Debug, Default)]
pub struct ChipView {
    pub seconds: f64,
    pub fault: Option<String>,
    pub state: ChipState,
    /// What each pin of the part does: 0 listens, 1 listens with a pull-up, 2 drives low,
    /// 3 drives high.
    pub drives: Vec<u8>,
    /// Beats of its clock a second.
    pub hertz: f64,
    pub serial: String,
    pub image: Option<Arc<ChipImage>>,
    /// For a programmer: what it is doing or has done, and what it found.
    pub job: Option<JobView>,
    pub found: Option<(u16, Option<u16>)>,
    pub read: Option<Arc<String>>,
    /// For a programmer whose last task failed: why.
    pub trouble: Option<ProgTrouble>,
}

/// What a board is doing, as the interface shows it.
#[derive(Clone, Debug, Default)]
pub struct BoardView {
    /// Seconds the program has run since its reset.
    pub seconds: f64,
    /// Why the chip stopped, or why it never started.
    pub fault: Option<String>,
    /// What each pin does, by its number on an Arduino: 0 listens, 1 listens with its
    /// pull-up on, 2 drives low, 3 drives high.
    pub drives: [u8; 20],
    /// What the program has written to its serial port: the last of it.
    pub serial: String,
    /// The picture on each display: 16 bytes to a row, 64 rows, and whether it is on.
    pub pictures: Vec<(Vec<u8>, bool)>,
    /// What `avrdude` has printed, while the board is used as a programmer.
    pub upload: Option<JobView>,
    /// Its reset pin is held low.
    pub held: bool,
    /// How it is fed, and whether that is enough.
    pub supply: crate::supply::SupplyView,
}

/// The state of the circuit at one moment, as the interface reads it.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    /// Counts circuits loaded; a snapshot belongs to the netlist with the same number.
    pub generation: u64,
    pub time: f64,
    /// Voltage of each solver node, V.
    pub nodes: Vec<f64>,
    /// Current flowing into each device at each pin, A.
    pub pin_current: Vec<[f64; 5]>,
    /// Charge that has flowed into each pin since the start, C.
    pub pin_charge: Vec<[f64; 5]>,
    /// Heat each device has released since the start, J.
    pub heat_energy: Vec<f64>,
    pub heat_power: Vec<f64>,
    /// The voltage of each node summed over time since the start, V·s, and its square
    /// summed over time.
    pub node_flux: Vec<[f64; 2]>,
    /// What each gauge has read since the start, summed over time, and its square summed
    /// over time (`Command::Gauges`).
    pub gauges: Vec<[f64; 2]>,
    /// Capacitor voltage or inductor current of each device that stores energy.
    pub states: Vec<Option<f64>>,
    pub error: Option<String>,
    pub running: bool,
    /// Simulated seconds per real second actually reached.
    pub achieved_speed: f64,
    pub steps_per_second: f64,
    pub nonconverged: u64,
    /// One for every board, in the order of the netlist.
    pub boards: Vec<BoardView>,
    /// One for every other chip and every programmer, in the order of the netlist.
    pub chips: Vec<ChipView>,
    /// One for every buzzer, in the order they were given.
    pub tones: Vec<Tone>,
    /// One for every unit, in the order of the netlist: what it shows of itself.
    pub units: Vec<crate::unitlive::Shown>,
    /// For every unit that is a radio on the four-wire bus, what its panel shows of it:
    /// in the order of the units, with nothing for the others, and empty where the
    /// circuit has no such radio.
    pub radios: Vec<Option<crate::radiolive::RadioView>>,
    /// One for every board of the ESP32 family, in the order of the netlist.
    pub esps: Vec<crate::esplive::EspView>,
    /// The picture on every display that is on no Arduino's bus, in the order of the
    /// netlist, 16 bytes to a row and 64 rows, and whether it is switched on.
    pub displays: Vec<(Vec<u8>, bool)>,
    /// The broker that such boards meet at when they speak MQTT: who is connected to it,
    /// and what was said.
    pub broker: kislap_esp::BrokerView,
    /// For every device that is a transistor, the most there has been between its first
    /// and its last pin (collector and emitter, drain and source) in the last moments, V:
    /// the kick of a coil is over long before a picture of the circuit is taken. Nothing
    /// for other devices.
    pub spans: Vec<f32>,
}

/// What the scope has recorded: one (lowest, highest) pair per sample interval and channel, as
/// a real scope keeps in peak-detect mode.
#[derive(Clone, Debug, Default)]
pub struct ScopeData {
    /// Seconds per sample.
    pub bin: f64,
    /// Sample number of the oldest stored sample; sample `k` covers `k * bin .. (k + 1) * bin`.
    pub first: i64,
    pub channels: Vec<VecDeque<(f32, f32)>>,
}

impl ScopeData {
    pub fn len(&self) -> usize {
        self.channels.first().map_or(0, VecDeque::len)
    }

    /// Sample number one past the newest stored sample.
    pub fn end(&self) -> i64 {
        self.first + self.len() as i64
    }

    fn clear(&mut self, bin: f64, channels: usize) {
        self.bin = bin;
        self.first = 0;
        self.channels = vec![VecDeque::new(); channels];
    }
}

#[derive(Default)]
struct Shared {
    snapshot: Snapshot,
    scope: ScopeData,
}

/// Collects solver steps, which come at uneven times, into evenly spaced scope samples.
struct Binner {
    bin: f64,
    index: i64,
    started: bool,
    low: Vec<f32>,
    high: Vec<f32>,
    last: Vec<f32>,
    staged: Vec<Vec<(f32, f32)>>,
    staged_first: i64,
}

impl Binner {
    fn new(bin: f64, channels: usize) -> Self {
        Self {
            bin,
            index: 0,
            started: false,
            low: vec![0.0; channels],
            high: vec![0.0; channels],
            last: vec![0.0; channels],
            staged: vec![Vec::new(); channels],
            staged_first: 0,
        }
    }

    fn record(&mut self, time: f64, values: &[f32]) {
        let index = (time / self.bin).floor() as i64;
        if !self.started {
            self.started = true;
            self.index = index;
            self.staged_first = index;
            self.low.copy_from_slice(values);
            self.high.copy_from_slice(values);
        } else if index == self.index {
            for (channel, &value) in values.iter().enumerate() {
                self.low[channel] = self.low[channel].min(value);
                self.high[channel] = self.high[channel].max(value);
            }
        } else {
            let gap = (index - self.index).clamp(1, SCOPE_BINS as i64);
            for (channel, &value) in values.iter().enumerate() {
                self.staged[channel].push((self.low[channel], self.high[channel]));
                // A solver step longer than a sample: fill in along a straight line.
                for step in 1..gap {
                    let part = step as f32 / gap as f32;
                    let between = self.last[channel] + (value - self.last[channel]) * part;
                    self.staged[channel].push((between, between));
                }
                self.low[channel] = value;
                self.high[channel] = value;
            }
            if index - self.index > gap {
                // An enormous jump: what was staged is no longer contiguous with the new sample.
                self.staged_first = index - self.staged[0].len() as i64;
            }
            self.index = index;
        }
        self.last.copy_from_slice(values);
    }

    fn flush(&mut self, out: &mut ScopeData) {
        if self.staged.is_empty() || self.staged[0].is_empty() {
            return;
        }
        if out.len() == 0 || out.end() != self.staged_first {
            for channel in &mut out.channels {
                channel.clear();
            }
            out.first = self.staged_first;
        }
        let added = self.staged[0].len() as i64;
        for (target, source) in out.channels.iter_mut().zip(&mut self.staged) {
            target.extend(source.drain(..));
            while target.len() > SCOPE_BINS {
                target.pop_front();
            }
        }
        self.staged_first += added;
        // After trimming, `first` must name the oldest sample that is left.
        out.first = self.staged_first - out.len() as i64;
    }
}

pub struct LiveSim {
    sender: Sender<Command>,
    shared: Arc<Mutex<Shared>>,
    thread: Option<JoinHandle<()>>,
}

impl LiveSim {
    pub fn new() -> Self {
        Self::after(0)
    }

    /// One that takes the place of another, which had been given so many circuits: it
    /// counts on from there, and what it shows of the next circuit is known for that one's.
    pub fn after(circuits: u64) -> Self {
        let (sender, receiver) = mpsc::channel();
        let shared = Arc::new(Mutex::new(Shared::default()));
        let worker_shared = Arc::clone(&shared);
        let thread = std::thread::Builder::new()
            .name("kislap-sim".to_owned())
            .spawn(move || worker(receiver, worker_shared, circuits))
            .ok();
        Self {
            sender,
            shared,
            thread,
        }
    }

    pub fn send(&self, command: Command) {
        let _ = self.sender.send(command);
    }

    /// Whether the thread that runs the circuit is still there. It is gone when something
    /// in a circuit broke it, and nothing sent to it is done any more.
    pub fn alive(&self) -> bool {
        self.thread.as_ref().is_some_and(|thread| !thread.is_finished())
    }

    pub fn snapshot(&self) -> Snapshot {
        self.shared
            .lock()
            .map(|shared| shared.snapshot.clone())
            .unwrap_or_default()
    }

    pub fn scope(&self) -> ScopeData {
        self.shared
            .lock()
            .map(|shared| shared.scope.clone())
            .unwrap_or_default()
    }
}

impl Drop for LiveSim {
    fn drop(&mut self) {
        let _ = self.sender.send(Command::Quit);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Worker {
    sim: Option<Simulator>,
    circuit: Option<Circuit>,
    probes: Vec<usize>,
    binner: Binner,
    scope_cleared: bool,
    running: bool,
    speed: f64,
    dt_max: f64,
    generation: u64,
    error: Option<String>,
    /// Simulation time that should have been reached by now.
    target: f64,
    last: Instant,
    achieved_speed: f64,
    steps_per_second: f64,
    values: Vec<f32>,
    boards: Vec<Board>,
    chips: Vec<Chip>,
    /// How the chips of the circuit are wired, to make them anew when it starts again.
    chip_setups: Vec<ChipSetup>,
    /// The units of the circuit, and how they are wired, to make them anew.
    units: Vec<crate::unitlive::Unit>,
    unit_setups: Vec<crate::unitlive::UnitSetup>,
    /// What the circuit is read by as meters read, to clip them on anew.
    gauges: Vec<kislap_sim::Gauge>,
    /// The boards of the ESP32 family, and how they are wired, to make them anew.
    esps: Vec<crate::esplive::EspUnit>,
    esp_setups: Vec<crate::esplive::EspSetup>,
    /// The displays those boards find on their buses.
    displays: Vec<crate::esplive::DisplayUnit>,
    display_setups: Vec<crate::esplive::DisplaySetup>,
    /// The air the radios of those boards share: a new one each time the circuit starts.
    /// And what of the world outside their sketches may reach, which the user decides.
    air: Arc<Mutex<kislap_esp::Air>>,
    outside: kislap_esp::Outside,
    /// The broker of that air is to be open to this computer: asked for once, it is
    /// opened again in every air that follows.
    broker_door: bool,
    /// When a unit next expects to have to act, as it last said: the solver stops there.
    unit_wish: Option<f64>,
    /// The air between the radios that are on the four-wire bus: a new one each time the
    /// circuit starts. And whether there is such a radio at all.
    radio_air: kislap_esp::radios::Air,
    radios: bool,
    /// Every transistor of the circuit: its device, the nodes of its first and last pin,
    /// the most there has been between them, and when that was.
    spans: Vec<(usize, usize, usize, f32, Instant)>,
    ears: Vec<Ear>,
    /// How long one turn of stepping may take before the interface is given the results.
    budget: Duration,
}

/// How far a board may run ahead of the circuit before the circuit catches up, in seconds.
/// It is how late a pin can notice a voltage.
const AHEAD: f64 = 0.5e-3;


/// A board while it runs: the chip, how it is wired, and what it has said and done.
struct Board {
    setup: BoardSetup,
    chip: Avr,
    /// The moment of the circuit's time the chip has run to. It runs ahead of the circuit,
    /// to its next change of a pin, and the circuit is stepped exactly that far.
    time: f64,
    /// What each pin's source in the solver is set to.
    applied: Vec<Drive>,
    /// Whether each pin reads high: it changes only when the voltage has clearly crossed.
    levels: Vec<bool>,
    serial: String,
    fault: Option<String>,
    pictures: Vec<(Vec<u8>, bool, u64)>,
    /// `avrdude` on the other end of its serial port, what it has still to send, and when
    /// the next byte may go.
    host: Option<stk500::Host>,
    to_board: VecDeque<u8>,
    next_byte: f64,
    held: bool,
    /// What feeds it, and whether that is enough for its chip.
    supply: crate::supply::Supply,
    /// What its rail was at when the sources of the pins with nothing on them were last
    /// set: they show what the pin would be at, and so follow the rail.
    rail_shown: f64,
}

impl Board {
    fn new(setup: BoardSetup) -> Self {
        let mut chip = Avr::new();
        let fault = chip.load_hex(&setup.hex).err();
        chip.displays = setup.displays.iter().map(|_| Ssd1306::new(0x3C)).collect();
        Self {
            applied: vec![Drive::Float; setup.pins.len()],
            levels: vec![false; setup.pins.len()],
            pictures: setup.displays.iter().map(|_| (vec![0; 1024], false, u64::MAX)).collect(),
            supply: crate::supply::Supply::new(setup.feed),
            rail_shown: crate::supply::USB_VOLTS,
            setup,
            chip,
            time: 0.0,
            serial: String::new(),
            fault,
            host: None,
            to_board: VecDeque::new(),
            next_byte: 0.0,
            held: false,
        }
    }

    /// As the reset button does.
    fn reset(&mut self, time: f64) {
        self.chip.reset();
        self.time = time;
        self.serial.clear();
    }

    fn upload_view(&self) -> Option<JobView> {
        self.host.as_ref().map(|host| JobView {
            log: host.log.clone(),
            phase: host.phase.to_owned(),
            progress: host.progress,
            done: host.done,
        })
    }

    /// Tells the chip what its pins see: the voltages of the circuit as they are now. And
    /// whether it runs at all: not without its supply, and not with its reset pin low.
    fn listen(&mut self, sim: &Simulator) {
        use crate::supply::Power;
        let ground = sim.node_voltage(self.setup.ground);
        let supply = (sim.node_voltage(self.setup.supply) - ground).max(0.5);
        // The detector of the chip. A board that never had a supply has said nothing:
        // whatever its program did before the circuit was first looked at was not done.
        if self.supply.listen(sim) == Power::Fell(false) {
            self.serial.clear();
        }
        let fed = self.supply.powered();
        // Its reset pin: held low, nothing runs; let go, the program starts again. With
        // nothing on the pin it is held up by the board, and a board without its supply
        // has no reset pin to speak of.
        match self.setup.reset {
            Some((_, node)) if fed => {
                let reset = sim.node_voltage(node) - ground;
                if reset < 0.4 * supply && !self.held {
                    self.held = true;
                } else if reset > 0.52 * supply && self.held {
                    self.held = false;
                    self.serial.clear();
                }
            }
            _ => self.held = false,
        }
        // Nor does anything run before the circuit has been solved for the first time:
        // there is no voltage anywhere yet.
        let stopped = self.held || !fed || sim.time() <= 0.0;
        if stopped != self.chip.is_held() {
            self.chip.hold(stopped);
        }
        for (index, &(pin, _, node)) in self.setup.pins.iter().enumerate() {
            let volts = sim.node_voltage(node) - ground;
            // High above three fifths of the supply, low below three tenths, and between
            // the two whatever it was: as the chip's own inputs are.
            if volts > 0.6 * supply {
                self.levels[index] = true;
            } else if volts < 0.3 * supply {
                self.levels[index] = false;
            }
            self.chip.set_level(pin, self.levels[index]);
            if pin >= 14 {
                self.chip.set_volts(pin - 14, volts as f32, supply as f32);
            }
        }
        // A display without its supply does not answer, and forgets.
        for (display, &(supply, ground)) in self.chip.displays.iter_mut().zip(&self.setup.displays) {
            let powered = sim.node_voltage(supply) - sim.node_voltage(ground) > 2.7;
            if display.powered && !powered {
                display.reset();
            }
            display.powered = powered;
        }
    }

    /// Lets the chip run from where it is to `until` at most, and less if it changes a pin.
    fn run(&mut self, until: f64) {
        if self.fault.is_some() {
            self.time = until;
            return;
        }
        // The computer on its serial port: what the board has said goes to it, and what it
        // says goes to the board, a byte in the time 19 200 bits a second allow.
        if let Some(host) = &mut self.host {
            let said = self.chip.take_serial();
            let sends = host.poll(self.time, &said);
            self.to_board.extend(sends);
            if self.time >= self.next_byte {
                if let Some(byte) = self.to_board.pop_front() {
                    self.chip.receive(byte);
                    self.next_byte = self.time + 10.0 / 19_200.0;
                }
            }
        }
        while self.time < until {
            let cycles = ((until - self.time) * CLOCK as f64).ceil().max(1.0) as u64;
            // What is on its four-wire bus is told its times as the circuit's.
            self.chip.set_peer_time(self.time);
            let (ran, changed) = self.chip.run(cycles);
            self.time += ran as f64 / CLOCK as f64;
            if let Some(fault) = self.chip.fault() {
                self.fault = Some(fault.to_owned());
                self.time = until;
                break;
            }
            if changed {
                break;
            }
        }
        // While `avrdude` has the port, what the board says is for it, not for the monitor.
        let said = if self.host.as_ref().is_some_and(|host| host.done.is_none()) { Vec::new() } else { self.chip.take_serial() };
        if !said.is_empty() {
            self.serial.push_str(&String::from_utf8_lossy(&said));
            if self.serial.len() > 6000 {
                let cut = self.serial.len() - 4000;
                let cut = (cut..self.serial.len()).find(|at| self.serial.is_char_boundary(*at)).unwrap_or(0);
                self.serial.drain(..cut);
            }
        }
    }

    /// Sets what stands for each pin in the solver to what the pin now does, and lets
    /// the supply of the board do what it does by itself.
    fn apply(&mut self, sim: &mut Simulator) {
        use crate::netlist::Driver;
        use crate::supply::USB_VOLTS;
        self.supply.tend(sim);
        // A pin that is joined to something follows the rail by itself. The source of one
        // that is joined to nothing shows what it would be at, and is set again when the
        // rail has moved.
        let rail = self.supply.rail(sim);
        let moved = sim.time() > 0.0 && (rail - self.rail_shown).abs() > 0.02;
        for (index, &(pin, driver, _)) in self.setup.pins.iter().enumerate() {
            let drive = self.chip.drive(pin);
            let shows = moved && matches!(driver, Driver::Source(_)) && matches!(drive, Drive::High | Drive::PullUp);
            if drive == self.applied[index] && !shows {
                continue;
            }
            self.applied[index] = drive;
            let pin_is = match drive {
                Drive::Low => (0.0, 25.0),
                Drive::High => (USB_VOLTS, 25.0),
                Drive::PullUp => (USB_VOLTS, 35_000.0),
                Drive::Float => (0.0, crate::netlist::PIN_FLOAT_OHMS),
            };
            let now = if moved { rail } else { self.rail_shown };
            crate::supply::drive(sim, driver, pin_is, USB_VOLTS, now);
        }
        if moved {
            self.rail_shown = rail;
            if let Some(device) = self.setup.reset_shown {
                crate::supply::drive(sim, Driver::Source(device), (USB_VOLTS, 10_000.0), USB_VOLTS, rail);
            }
        }
    }

    fn view(&mut self) -> BoardView {
        let mut drives = [0u8; 20];
        for (slot, pin) in drives.iter_mut().zip(0u8..) {
            *slot = match self.chip.drive(pin) {
                Drive::Float => 0,
                Drive::PullUp => 1,
                Drive::Low => 2,
                Drive::High => 3,
            };
        }
        for (kept, display) in self.pictures.iter_mut().zip(&self.chip.displays) {
            if kept.2 != display.version {
                *kept = (display.picture(), display.on, display.version);
            }
        }
        BoardView {
            seconds: self.chip.seconds(),
            fault: self.fault.clone(),
            drives,
            serial: self.serial.clone(),
            pictures: self.pictures.iter().map(|(picture, on, _)| (picture.clone(), *on)).collect(),
            upload: self.upload_view(),
            held: self.held,
            supply: self.supply.view(),
        }
    }
}

/// The code a pin's doing has in what the interface is shown.
fn code(drive: Drive) -> u8 {
    match drive {
        Drive::Float => 0,
        Drive::PullUp => 1,
        Drive::Low => 2,
        Drive::High => 3,
    }
}

/// Sets the two resistors of a pin to what the pin does: one closed to the supply, one to
/// ground, a weak one to the supply, or neither.
fn set_pair(sim: &mut Simulator, pin: &PairPin, drive: Drive) {
    let open = crate::netlist::PIN_OPEN_OHMS;
    let (up, down) = match drive {
        Drive::High => (25.0, open),
        Drive::Low => (open, 25.0),
        Drive::PullUp => (35_000.0, open),
        Drive::Float => (open, open),
    };
    let _ = sim.update_device(pin.up, DeviceKind::Resistor { ohms: up });
    let _ = sim.update_device(pin.down, DeviceKind::Resistor { ohms: down });
}

/// Whether a pin reads high: above three fifths of the supply it does, below three tenths
/// it does not, and between the two it keeps what it had.
fn reads(level: &mut bool, volts: f64, supply: f64) -> bool {
    if volts > 0.6 * supply {
        *level = true;
    } else if volts < 0.3 * supply {
        *level = false;
    }
    *level
}

/// Why a programmer could not do what it was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgTrouble {
    /// A PICkit found no supply on the chip.
    NoSupply,
    /// The chip said nothing.
    NoAnswer,
    /// Another chip answered than the one that was chosen.
    OtherChip(Kind),
    /// What was read back is not what was written.
    Mismatch,
}

/// A chip that the circuit powers, or a programmer, while it runs.
enum Chip {
    Tiny(Box<TinyUnit>),
    Pic(Box<PicUnit>),
    Programmer(Box<ProgUnit>),
}

struct TinyUnit {
    pins: Vec<PairPin>,
    reset: usize,
    supply: usize,
    ground: usize,
    chip: Tiny85,
    isp: Isp,
    time: f64,
    applied: Vec<Drive>,
    levels: Vec<bool>,
    reset_level: bool,
    powered: bool,
    programming: bool,
    /// What it answers the programmer with on its data-out pin.
    answer: bool,
    version: u32,
    image: Option<Arc<ChipImage>>,
    fault: Option<String>,
}

struct PicUnit {
    kind: Kind,
    pins: Vec<PairPin>,
    legs: usize,
    reset: usize,
    supply: usize,
    ground: usize,
    crystal: Option<f64>,
    chip: Pic,
    slave: icsp::Slave,
    time: f64,
    applied: Vec<Drive>,
    levels: Vec<bool>,
    /// What the parts on its pins were last told of each pin, where it makes a bus pin by
    /// pin, and what they answer on each just now: a wire held low, or a bit given back.
    told: Vec<Drive>,
    answers: Vec<Option<bool>>,
    powered: bool,
    released: bool,
    programming: bool,
    answer: Option<bool>,
    version: u32,
    image: Option<Arc<ChipImage>>,
    serial: String,
}

struct ProgUnit {
    high: (usize, usize),
    data: (usize, usize),
    clock: (usize, usize),
    ground: usize,
    supply: usize,
    tool: crate::doc::ProgTool,
    /// What its software printed before the programmer began on the chip.
    preamble: String,
    trouble: Option<ProgTrouble>,
    master: Option<icsp::Master>,
    kind: Kind,
    time: f64,
    wake: f64,
    applied: icsp::Lines,
    job: Option<JobView>,
    found: Option<(u16, Option<u16>)>,
    read: Option<Arc<String>>,
}

impl Chip {
    fn new(setup: ChipSetup) -> Self {
        match setup {
            ChipSetup::Tiny {
                flash,
                fuses,
                pins,
                reset,
                supply,
                ground,
            } => {
                let mut chip = Tiny85::new();
                chip.fuses = fuses;
                let fault = flash.as_deref().and_then(|hex| chip.load_hex(hex).err());
                chip.fuses = fuses;
                chip.hold(true);
                Chip::Tiny(Box::new(TinyUnit {
                    applied: vec![Drive::Float; pins.len()],
                    levels: vec![false; pins.len()],
                    pins,
                    reset,
                    supply,
                    ground,
                    chip,
                    isp: Isp::new(),
                    time: 0.0,
                    reset_level: true,
                    powered: false,
                    programming: false,
                    answer: false,
                    version: 0,
                    image: None,
                    fault,
                }))
            }
            ChipSetup::Pic {
                kind,
                flash,
                pins,
                legs,
                reset,
                supply,
                ground,
                crystal,
            } => {
                let mut chip = Pic::new(kind);
                if let Some(hex) = flash.as_deref() {
                    let _ = chip.load_hex(hex);
                }
                if let Some(hertz) = crystal {
                    chip.set_hertz(hertz as u64);
                }
                chip.hold(true);
                Chip::Pic(Box::new(PicUnit {
                    kind,
                    applied: vec![Drive::Float; pins.len()],
                    levels: vec![false; pins.len()],
                    told: vec![Drive::Float; pins.len()],
                    answers: vec![None; pins.len()],
                    pins,
                    legs,
                    reset,
                    supply,
                    ground,
                    crystal,
                    chip,
                    slave: icsp::Slave::new(),
                    time: 0.0,
                    powered: false,
                    released: false,
                    programming: false,
                    answer: None,
                    version: 0,
                    image: None,
                    serial: String::new(),
                }))
            }
            ChipSetup::Programmer {
                high,
                data,
                clock,
                ground,
                supply,
                tool,
            } => Chip::Programmer(Box::new(ProgUnit {
                high,
                data,
                clock,
                ground,
                supply,
                tool,
                preamble: String::new(),
                trouble: None,
                master: None,
                kind: Kind::P16F877A,
                time: 0.0,
                wake: f64::INFINITY,
                applied: icsp::Lines::IDLE,
                job: None,
                found: None,
                read: None,
            })),
        }
    }

    fn time(&self) -> f64 {
        match self {
            Chip::Tiny(unit) => unit.time,
            Chip::Pic(unit) => unit.time,
            Chip::Programmer(unit) => unit.time,
        }
    }

    fn set_time(&mut self, time: f64) {
        match self {
            Chip::Tiny(unit) => unit.time = time,
            Chip::Pic(unit) => unit.time = time,
            Chip::Programmer(unit) => unit.time = time,
        }
    }

    /// Takes in what the circuit puts on the pins, and does at once whatever is only an
    /// answer to that: what a chip says to its programmer, and what a programmer does next.
    fn listen(&mut self, sim: &mut Simulator) {
        match self {
            Chip::Tiny(unit) => unit.listen(sim),
            Chip::Pic(unit) => unit.listen(sim),
            Chip::Programmer(unit) => unit.listen(sim),
        }
    }

    /// What the parts on its pins answer it, where its program makes a bus pin by pin.
    fn hears(&mut self, units: &[crate::unitlive::Unit]) {
        if let Chip::Pic(unit) = self {
            unit.hears(units);
        }
    }

    /// Tells the parts on its pins what it has done with them.
    fn speaks(&mut self, sim: &Simulator, units: &mut [crate::unitlive::Unit]) {
        if let Chip::Pic(unit) = self {
            unit.speaks(sim, units);
        }
    }

    /// Lets it run from where it is to `until` at most, and less if it changes a pin.
    fn run(&mut self, until: f64) {
        match self {
            Chip::Tiny(unit) => unit.run(until),
            Chip::Pic(unit) => unit.run(until),
            Chip::Programmer(unit) => unit.time = until.min(unit.wake.max(unit.time + 1e-9)),
        }
    }

    /// Sets what stands for its pins in the solver to what the pins now do.
    fn apply(&mut self, sim: &mut Simulator) {
        match self {
            Chip::Tiny(unit) => unit.apply(sim),
            Chip::Pic(unit) => unit.apply(sim),
            Chip::Programmer(_) => {}
        }
    }

    /// Whether it is only waiting: held in reset, in a programmer's hands, or with nothing
    /// to run. It has then not run ahead of the circuit, whatever time it was given.
    fn waits(&self) -> bool {
        match self {
            Chip::Tiny(unit) => unit.chip.is_held() || unit.chip.hertz() == 0 || unit.chip.fault().is_some(),
            Chip::Pic(unit) => unit.clock().is_none() || unit.chip.is_held() || unit.chip.fault().is_some(),
            Chip::Programmer(_) => true,
        }
    }

    fn view(&mut self) -> ChipView {
        match self {
            Chip::Tiny(unit) => unit.view(),
            Chip::Pic(unit) => unit.view(),
            Chip::Programmer(unit) => unit.view(),
        }
    }
}

impl TinyUnit {
    /// What each pin is to do now.
    fn wanted(&self, index: usize) -> Drive {
        let pin = &self.pins[index];
        if !self.powered {
            Drive::Float
        } else if self.programming {
            // In the programmer's hands every pin lets go, except the one it answers on.
            match (pin.bit, self.isp.enabled(), self.answer) {
                (1, true, true) => Drive::High,
                (1, true, false) => Drive::Low,
                _ => Drive::Float,
            }
        } else {
            self.chip.drive(pin.bit)
        }
    }

    fn listen(&mut self, sim: &mut Simulator) {
        let ground = sim.node_voltage(self.ground);
        let supply = sim.node_voltage(self.supply) - ground;
        if supply > 2.6 {
            self.powered = true;
        } else if supply < 1.8 {
            self.powered = false;
        }
        let low = !reads(&mut self.reset_level, sim.node_voltage(self.reset) - ground, supply.max(0.5));
        for index in 0..self.pins.len() {
            let pin = self.pins[index];
            let volts = sim.node_voltage(pin.node) - ground;
            let level = reads(&mut self.levels[index], volts, supply.max(0.5));
            self.chip.set_level(pin.bit, level);
            self.chip.set_volts(pin.bit, volts as f32, supply.max(0.5) as f32);
        }
        if !self.powered {
            self.programming = false;
            self.chip.hold(true);
        } else if low {
            if !self.programming {
                self.programming = true;
                self.chip.hold(true);
                self.isp.begin();
            }
            // Its clock is pin 2 and what it is told comes in on pin 0.
            let level = |bit: u8| self.pins.iter().position(|pin| pin.bit == bit).is_some_and(|index| self.levels[index]);
            let (clock, data) = (level(2), level(0));
            self.answer = self.isp.clock(&mut self.chip, clock, data);
        } else {
            self.programming = false;
            // With nothing in it there is nothing to run.
            let blank = self.chip.is_blank();
            self.chip.hold(blank);
        }
        // What it answers a programmer with cannot wait for the circuit's next step.
        if self.programming || !self.powered {
            self.apply(sim);
        }
        if self.isp.written != self.version || self.image.is_none() {
            self.version = self.isp.written;
            self.image = Some(Arc::new(ChipImage {
                version: self.version,
                hex: (!self.chip.is_blank()).then(|| self.chip.image()),
                fuses: self.chip.fuses,
            }));
        }
    }

    fn run(&mut self, until: f64) {
        let hertz = self.chip.hertz();
        if self.chip.is_held() || hertz == 0 || self.chip.fault().is_some() {
            self.time = until;
            return;
        }
        while self.time < until {
            let cycles = ((until - self.time) * hertz as f64).ceil().max(1.0) as u64;
            let (ran, changed) = self.chip.run(cycles);
            self.time += ran as f64 / hertz as f64;
            if self.chip.fault().is_some() {
                self.time = until;
                break;
            }
            if changed {
                break;
            }
        }
    }

    fn apply(&mut self, sim: &mut Simulator) {
        for index in 0..self.pins.len() {
            let drive = self.wanted(index);
            if drive != self.applied[index] {
                self.applied[index] = drive;
                set_pair(sim, &self.pins[index], drive);
            }
        }
    }

    fn view(&mut self) -> ChipView {
        // By the part's pins: its eight legs.
        let mut drives = vec![0u8; 8];
        for (index, pin) in self.pins.iter().enumerate() {
            drives[pin.place] = code(self.wanted(index));
        }
        let state = if !self.powered {
            ChipState::NoSupply
        } else if self.programming {
            ChipState::Programming
        } else if self.chip.hertz() == 0 {
            ChipState::NoClock
        } else if self.chip.is_blank() {
            ChipState::Blank
        } else {
            ChipState::Running
        };
        ChipView {
            seconds: self.chip.seconds(),
            fault: self.fault.clone().or_else(|| self.chip.fault().map(str::to_owned)),
            state,
            drives,
            hertz: self.chip.hertz() as f64,
            image: self.image.clone(),
            ..ChipView::default()
        }
    }
}

impl PicUnit {
    fn wanted(&self, index: usize) -> Drive {
        let pin = &self.pins[index];
        if !self.powered {
            return Drive::Float;
        }
        if self.programming {
            // The chip puts its answer on RB7 while it has one.
            return match (pin.port, pin.bit, self.answer) {
                (1, 7, Some(true)) => Drive::High,
                (1, 7, Some(false)) => Drive::Low,
                _ => Drive::Float,
            };
        }
        match self.chip.drive(pin.port as usize, pin.bit) {
            kislap_pic::Drive::High => Drive::High,
            kislap_pic::Drive::Low => Drive::Low,
            kislap_pic::Drive::PullUp => Drive::PullUp,
            kislap_pic::Drive::Float => Drive::Float,
        }
    }

    /// What the parts on its pins answer just now, where its program makes a bus pin by
    /// pin: a data wire that a sensor holds low, or the bit a radio gives back.
    fn hears(&mut self, units: &[crate::unitlive::Unit]) {
        use crate::unitlive::Unit;
        for (answer, pin) in self.answers.iter_mut().zip(&self.pins) {
            *answer = None;
            for unit in units {
                match unit {
                    Unit::Radio(radio) => {
                        if let Some(level) = radio.pin_reads(pin.node) {
                            *answer = Some(level);
                        }
                    }
                    Unit::Motion(sensor) if sensor.holds(pin.node) => *answer = Some(false),
                    _ => {}
                }
            }
        }
    }

    /// Tells the parts on its pins what it now does with each, at its own time: a sensor
    /// or a radio reads a bus that a program makes pin by pin off these.
    fn speaks(&mut self, sim: &Simulator, units: &mut [crate::unitlive::Unit]) {
        use crate::unitlive::Unit;
        for index in 0..self.pins.len() {
            let drive = self.wanted(index);
            if drive == self.told[index] {
                continue;
            }
            self.told[index] = drive;
            let node = self.pins[index].node;
            let level = match drive {
                Drive::High => Some(true),
                Drive::Low => Some(false),
                _ => None,
            };
            for unit in units.iter_mut() {
                match unit {
                    Unit::Radio(radio) => radio.pin_told(node, level, self.time),
                    // A wire of a two-wire bus is high unless the pin holds it low.
                    Unit::Motion(sensor) => sensor.pin_told(sim, node, level != Some(false), self.time),
                    _ => {}
                }
            }
        }
    }

    /// Whether the chip has what it needs to run: a crystal, when it is set to use one.
    fn clock(&self) -> Option<f64> {
        match self.chip.clock() {
            kislap_pic::Clock::ResistorCapacitor => None,
            _ => self.crystal,
        }
    }

    fn listen(&mut self, sim: &mut Simulator) {
        let ground = sim.node_voltage(self.ground);
        let supply = sim.node_voltage(self.supply) - ground;
        // With its brown-out reset on, the large chip stops below 4 V.
        let least = if self.kind == Kind::P16F877A && self.chip.config() & 0x0040 != 0 { 4.0 } else { 2.2 };
        if supply > least {
            self.powered = true;
        } else if supply < least - 0.3 {
            self.powered = false;
        }
        let reset = sim.node_voltage(self.reset) - ground;
        for index in 0..self.pins.len() {
            let pin = self.pins[index];
            let volts = sim.node_voltage(pin.node) - ground;
            let level = reads(&mut self.levels[index], volts, supply.max(0.5));
            // A part that answers a bus made pin by pin has its answer on the pin.
            let level = self.answers[index].unwrap_or(level);
            self.chip.set_level(pin.port as usize, pin.bit, level);
            // The pins that can measure: AN0 to AN3 on port A, AN4 on RA5, AN5 to AN7 on port E.
            let channel = match (pin.port, pin.bit) {
                (0, bit @ 0..=3) => Some(bit as usize),
                (0, 5) => Some(4),
                (4, bit) => Some(5 + bit as usize),
                _ => None,
            };
            if let Some(channel) = channel {
                self.chip.set_volts(channel, volts as f32, supply.max(0.5) as f32);
            }
        }
        if self.powered && reset > 9.0 {
            // The programming voltage: the chip stops and listens on RB6 and RB7.
            if !self.programming {
                self.programming = true;
                self.chip.hold(true);
                self.slave.begin();
            }
            let level = |bit: u8| {
                self.pins.iter().position(|pin| pin.port == 1 && pin.bit == bit).is_some_and(|index| self.levels[index])
            };
            let (clock, data) = (level(6), level(7));
            self.answer = self.slave.clock(&mut self.chip, clock, data);
        } else {
            self.programming = false;
            self.answer = None;
            if reset > 0.8 * supply {
                self.released = true;
            } else if reset < 0.5 * supply {
                self.released = false;
            }
            let runs = self.powered && self.released && self.clock().is_some() && !self.chip.is_blank();
            self.chip.hold(!runs);
        }
        if self.programming || !self.powered {
            self.apply(sim);
        }
        if self.slave.written != self.version || self.image.is_none() {
            self.version = self.slave.written;
            self.image = Some(Arc::new(ChipImage {
                version: self.version,
                hex: (!self.chip.is_blank()).then(|| self.chip.image()),
                fuses: [0; 3],
            }));
        }
    }

    fn run(&mut self, until: f64) {
        let Some(hertz) = self.clock().filter(|_| !self.chip.is_held() && self.chip.fault().is_none()) else {
            self.time = until;
            return;
        };
        // An instruction takes four beats of the crystal.
        let rate = hertz / 4.0;
        while self.time < until {
            let cycles = ((until - self.time) * rate).ceil().max(1.0) as u64;
            let (ran, changed) = self.chip.run(cycles);
            self.time += ran as f64 / rate;
            if self.chip.fault().is_some() {
                self.time = until;
                break;
            }
            if changed {
                break;
            }
        }
        let said = self.chip.take_serial();
        if !said.is_empty() {
            self.serial.push_str(&String::from_utf8_lossy(&said));
            if self.serial.len() > 6000 {
                let cut = self.serial.len() - 4000;
                let cut = (cut..self.serial.len()).find(|at| self.serial.is_char_boundary(*at)).unwrap_or(0);
                self.serial.drain(..cut);
            }
        }
    }

    fn apply(&mut self, sim: &mut Simulator) {
        for index in 0..self.pins.len() {
            let drive = self.wanted(index);
            if drive != self.applied[index] {
                self.applied[index] = drive;
                set_pair(sim, &self.pins[index], drive);
            }
        }
    }

    fn view(&mut self) -> ChipView {
        let mut drives = vec![0u8; self.legs];
        for (place, (leg, _)) in self.kind.legs().iter().enumerate() {
            if let kislap_pic::Leg::Port(port, bit) = leg {
                // A leg with nothing on it still shows what the program does with it.
                let drive = match self.pins.iter().position(|pin| pin.place == place) {
                    Some(index) => self.wanted(index),
                    None if !self.powered || self.programming => Drive::Float,
                    None => match self.chip.drive(*port as usize, *bit) {
                        kislap_pic::Drive::High => Drive::High,
                        kislap_pic::Drive::Low => Drive::Low,
                        kislap_pic::Drive::PullUp => Drive::PullUp,
                        kislap_pic::Drive::Float => Drive::Float,
                    },
                };
                drives[place] = code(drive);
            }
        }
        let state = if !self.powered {
            ChipState::NoSupply
        } else if self.programming {
            ChipState::Programming
        } else if !self.released {
            ChipState::Reset
        } else if self.chip.is_blank() {
            // An empty chip has nothing to say about its clock yet.
            ChipState::Blank
        } else if self.clock().is_none() {
            ChipState::NoClock
        } else {
            ChipState::Running
        };
        let rate = self.crystal.unwrap_or(4e6) / 4.0;
        ChipView {
            seconds: self.chip.cycles() as f64 / rate,
            fault: self.chip.fault().map(str::to_owned),
            state,
            drives,
            hertz: self.crystal.unwrap_or(0.0),
            serial: self.serial.clone(),
            image: self.image.clone(),
            ..ChipView::default()
        }
    }
}

impl ProgUnit {
    fn listen(&mut self, sim: &mut Simulator) {
        let Some(master) = &mut self.master else {
            self.wake = f64::INFINITY;
            return;
        };
        let seen = sim.node_voltage(self.data.1) - sim.node_voltage(self.ground) > 2.5;
        let (lines, next) = master.step(self.time, seen);
        self.wake = next;
        if lines != self.applied {
            self.applied = lines;
            let source = |volts: f64, driven: bool| DeviceKind::VoltageSource {
                wave: Waveform::Dc(volts),
                series_ohms: if driven { 100.0 } else { crate::netlist::PIN_FLOAT_OHMS },
            };
            let high = if lines.high_voltage { 13.0 } else { 0.0 };
            let _ = sim.update_device(self.high.0, source(high, lines.active));
            let _ = sim.update_device(self.clock.0, source(if lines.clock { 5.0 } else { 0.0 }, lines.active));
            let data = lines.data.filter(|_| lines.active);
            let _ = sim.update_device(self.data.0, source(if data == Some(true) { 5.0 } else { 0.0 }, data.is_some()));
        }
        self.job = Some(JobView {
            log: format!("{}{}", self.preamble, master.log),
            phase: master.phase.to_owned(),
            progress: master.progress,
            done: master.done,
        });
        self.trouble = master.trouble.map(|trouble| match trouble {
            icsp::Trouble::NoAnswer => ProgTrouble::NoAnswer,
            icsp::Trouble::OtherChip(kind) => ProgTrouble::OtherChip(kind),
            icsp::Trouble::Mismatch => ProgTrouble::Mismatch,
        });
        if master.done.is_some() && !next.is_finite() {
            if let Some(id) = master.device_id {
                self.found = Some((id, master.config));
            }
            if !master.read.program.is_empty() {
                let mut chip = Pic::new(self.kind);
                let image = &master.read;
                self.read = Some(Arc::new(image_hex(&mut chip, image)));
            }
            self.master = None;
        }
    }

    fn view(&mut self) -> ChipView {
        ChipView {
            job: self.job.clone(),
            found: self.found,
            read: self.read.clone(),
            trouble: self.trouble,
            state: if self.master.is_some() { ChipState::Programming } else { ChipState::Running },
            ..ChipView::default()
        }
    }
}

/// The chip mikroProg Suite was set to when it gave a task.
fn task_kind(task: &(Kind, icsp::Task)) -> Option<Kind> {
    Some(task.0)
}

/// What a programmer read out of a chip, as a HEX file.
fn image_hex(chip: &mut Pic, image: &kislap_pic::Image) -> String {
    let mut text = String::new();
    let mut line = |address: usize, data: &[u8]| {
        let mut row = vec![data.len() as u8, (address >> 8) as u8, address as u8, 0];
        row.extend_from_slice(data);
        let sum = row.iter().fold(0u8, |sum, byte| sum.wrapping_add(*byte));
        row.push(sum.wrapping_neg());
        text.push(':');
        for byte in row {
            text.push_str(&format!("{byte:02X}"));
        }
        text.push('\n');
    };
    for (address, word) in &image.program {
        line(2 * address, &[*word as u8, (*word >> 8) as u8]);
    }
    if let Some(config) = image.config {
        line(0x400E, &[config as u8, (config >> 8) as u8]);
    }
    for (address, byte) in &image.data {
        line(0x4200 + 2 * address, &[*byte, 0]);
    }
    text.push_str(":00000001FF\n");
    // Loaded into a chip and written out again, it has the usual shape.
    match chip.load_hex(&text) {
        Ok(_) => chip.image(),
        Err(_) => text,
    }
}

impl Worker {
    fn build(&mut self, states: &[(usize, f64)]) {
        self.error = None;
        self.sim = None;
        self.target = 0.0;
        self.last = Instant::now();
        let Some(circuit) = &self.circuit else {
            return;
        };
        let options = SimOptions {
            dt_max: self.dt_max,
            // In a test every matrix is looked through for an entry that a part writes
            // where it was not said to: see `kislap_sim::linalg`.
            checked: cfg!(test),
            ..SimOptions::default()
        };
        match Simulator::new(circuit, options) {
            Ok(mut sim) => {
                for &(device, value) in states {
                    if device < sim.device_count() {
                        sim.set_state(device, value);
                    }
                }
                // A board whose cable is in was fed before the circuit was started.
                for board in &self.boards {
                    board.setup.feed.begin(&mut sim);
                }
                for esp in &self.esp_setups {
                    esp.feed.begin(&mut sim);
                }
                // The units begin as the circuit before this one left them: a relay that
                // was pulled in is pulled in.
                self.units = self.unit_setups.iter().map(|setup| crate::unitlive::Unit::new(setup, &mut sim)).collect();
                self.unit_wish = None;
                for gauge in &self.gauges {
                    sim.add_gauge(gauge.clone());
                }
                let now = Instant::now();
                self.spans = circuit
                    .devices
                    .iter()
                    .enumerate()
                    .filter(|(_, device)| matches!(device.kind, DeviceKind::Bjt(_) | DeviceKind::Mosfet(_)))
                    .map(|(index, device)| (index, device.nodes[0], device.nodes[2], 0.0, now))
                    .collect();
                // A board of the ESP32 family starts again with the circuit too, in an air
                // that is new: nothing of the last run is still on it.
                let began = sim.time();
                self.air = kislap_esp::Air::shared();
                if let Ok(mut air) = self.air.lock() {
                    air.outside = self.outside;
                    if self.broker_door {
                        let _ = air.open_broker();
                    }
                }
                self.esps = self
                    .esp_setups
                    .iter()
                    .enumerate()
                    .map(|(board, setup)| crate::esplive::EspUnit::new(setup.clone(), began, self.air.clone(), board))
                    .collect();
                // The displays on their buses are dark again.
                self.displays = self.display_setups.iter().map(|setup| crate::esplive::DisplayUnit::new(*setup)).collect();
                self.sim = Some(sim);
                // Every board starts again with the circuit, from its reset; a chip keeps
                // what a programmer has put into it.
                let setups: Vec<BoardSetup> = self.boards.drain(..).map(|board| board.setup).collect();
                self.boards = setups.into_iter().map(Board::new).collect();
                // A radio that is on the four-wire bus of a board is given to its chip,
                // which speaks to it a byte at a time. The air between them is new.
                self.radio_air = kislap_esp::radios::Air::new();
                self.radios = false;
                for (unit, setup) in self.units.iter().zip(&self.unit_setups) {
                    let crate::unitlive::Unit::Radio(radio) = unit else {
                        continue;
                    };
                    self.radios = true;
                    if let Some((host, board)) = setup.host.and_then(|host| Some((host, self.boards.get_mut(host.board)?))) {
                        let peer: Arc<Mutex<dyn kislap_avr::SpiPeer>> = radio.chip.clone();
                        board.chip.spi_peers().push(kislap_avr::SpiSlot::new(peer, host.select, [host.wire, None]).on_pins(host.bus[0], host.bus[1], host.bus[2]));
                        // A wire that only the radio hangs on moves nothing else: the chip
                        // need not stop for the circuit each time the sketch moves it.
                        for (pin, alone) in [host.select, host.wire].into_iter().zip(host.alone) {
                            if let Some(pin) = pin.filter(|_| alone) {
                                board.chip.quiet_pin(pin);
                            }
                        }
                    }
                }
                let setups = self.chip_setups.clone();
                let kept: Vec<Option<Arc<ChipImage>>> = self
                    .chips
                    .iter()
                    .map(|chip| match chip {
                        Chip::Tiny(unit) => unit.image.clone(),
                        Chip::Pic(unit) => unit.image.clone(),
                        Chip::Programmer(_) => None,
                    })
                    .collect();
                self.chips = setups
                    .into_iter()
                    .enumerate()
                    .map(|(index, mut setup)| {
                        if let Some(image) = kept.get(index).cloned().flatten() {
                            match &mut setup {
                                ChipSetup::Tiny { flash, fuses, .. } => {
                                    *flash = image.hex.clone();
                                    *fuses = image.fuses;
                                }
                                ChipSetup::Pic { flash, .. } => *flash = image.hex.clone(),
                                ChipSetup::Programmer { .. } => {}
                            }
                        }
                        Chip::new(setup)
                    })
                    .collect();
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn reset_scope(&mut self, bin: f64) {
        self.binner = Binner::new(bin, self.probes.len());
        self.values = vec![0.0; self.probes.len()];
        self.scope_cleared = true;
    }

    /// Returns `false` when the thread should end.
    fn handle(&mut self, command: Command) -> bool {
        match command {
            Command::Load {
                circuit,
                probes,
                dt_max,
                bin,
                states,
                boards,
                chips,
                buzzers,
                units,
                esps,
                displays,
            } => {
                self.unit_setups = units;
                self.esp_setups = esps;
                self.display_setups = displays;
                self.ears = buzzers.into_iter().map(Ear::new).collect();
                // The gauges of the circuit before this one name its nodes, not these.
                self.gauges.clear();
                self.circuit = Some(circuit);
                self.probes = probes;
                self.dt_max = dt_max;
                self.generation += 1;
                self.boards = boards.into_iter().map(Board::new).collect();
                // The chips are made from what the circuit says is in them.
                self.chips.clear();
                self.chip_setups = chips;
                self.build(&states);
                self.reset_scope(bin);
            }
            Command::ResetBoard(index) => {
                let now = self.sim.as_ref().map_or(0.0, Simulator::time);
                if let Some(board) = self.boards.get_mut(index) {
                    board.reset(now);
                }
            }
            Command::ResetEsp(index) => {
                if let Some(esp) = self.esps.get_mut(index) {
                    esp.reset();
                }
            }
            Command::EspButton { board, button, down } => {
                if let Some(esp) = self.esps.get_mut(board) {
                    esp.button(button, down);
                    // What the button does to the circuit, it does at once.
                    if let Some(sim) = &mut self.sim {
                        esp.apply(sim);
                    }
                }
            }
            Command::EspSend { board, bytes } => {
                if let Some(esp) = self.esps.get_mut(board) {
                    esp.send(&bytes);
                }
            }
            Command::EspOutside(outside) => {
                self.outside = outside;
                if let Ok(mut air) = self.air.lock() {
                    air.outside = outside;
                }
            }
            Command::EspExpose { board, port } => {
                // Whether it went well is seen in what the board shows of its servers. All of
                // them are opened with the one that was asked for: a page the board serves
                // may count on the others, as one with a WebSocket beside it does.
                if let Ok(mut air) = self.air.lock() {
                    let _ = air.expose(board, port);
                    let others: Vec<u16> = air.view(board).servers.iter().map(|(other, _)| *other).filter(|other| *other != port).collect();
                    for other in others {
                        let _ = air.expose(board, other);
                    }
                }
            }
            Command::Publish { topic, payload, retain } => {
                // The window that sends it has looked at the topic already; one that the
                // broker still will not take is seen there as a message that never came.
                if let Ok(mut air) = self.air.lock() {
                    let _ = air.publish(crate::brokerwin::BENCH, &topic, &payload, retain);
                }
            }
            Command::BrokerOpen => {
                // Whether it went well is seen in what the window shows: its address.
                self.broker_door = true;
                if let Ok(mut air) = self.air.lock() {
                    let _ = air.open_broker();
                }
            }
            Command::UnitSet { unit, set } => {
                if let Some(live) = self.units.get_mut(unit) {
                    live.set(&set);
                }
                // It is set so too when the circuit is next made anew.
                if let Some(setup) = self.unit_setups.get_mut(unit) {
                    setup.set = set;
                }
            }
            Command::Upload { board, job } => {
                if let (Some(sim), true) = (&mut self.sim, board < self.boards.len()) {
                    // Opening the port tugs at the board's reset pin, as the computer's
                    // serial adapter does. If the pin gives way, the board is reset and its
                    // boot loader answers instead of the sketch on it. A pin with nothing
                    // on it always gives way.
                    let ground = self.boards[board].setup.ground;
                    let held_up = match self.boards[board].setup.reset {
                        Some((tug, node)) => {
                            let _ = sim.update_device(tug, DeviceKind::Resistor { ohms: 1000.0 });
                            let end = sim.time() + 100e-6;
                            sim.set_stop(Some(end));
                            while sim.time() < end {
                                if sim.step().is_err() {
                                    break;
                                }
                            }
                            let held_up = sim.node_voltage(node) - sim.node_voltage(ground) > 2.5;
                            let _ = sim.update_device(tug, DeviceKind::Resistor { ohms: crate::netlist::PIN_OPEN_OHMS });
                            held_up
                        }
                        None => false,
                    };
                    // The circuit went on alone for that moment: whatever a pin began to do
                    // in it is done now, not forgotten.
                    for unit in &mut self.boards {
                        if unit.time <= sim.time() + 1e-12 {
                            unit.apply(sim);
                        }
                    }
                    for chip in &mut self.chips {
                        if chip.time() <= sim.time() + 1e-12 {
                            chip.apply(sim);
                        }
                    }
                    let board = &mut self.boards[board];
                    board.to_board.clear();
                    board.chip.take_serial();
                    board.host = Some(if held_up {
                        stk500::Host::new(stk500::TINY85, job)
                    } else {
                        board.reset(sim.time());
                        stk500::Host::answered_by_the_boot_loader(stk500::TINY85)
                    });
                }
            }
            Command::Program { chip, task } => {
                // The programmer is told which chip it is to expect by the chip its wires reach.
                let kind = self.chips.iter().find_map(|chip| match chip {
                    Chip::Pic(unit) => Some(unit.kind),
                    _ => None,
                });
                if let Some(Chip::Programmer(unit)) = self.chips.get_mut(chip) {
                    let kind = task_kind(&task).or(kind).unwrap_or(Kind::P16F877A);
                    unit.kind = kind;
                    unit.found = None;
                    unit.read = None;
                    unit.trouble = None;
                    unit.master = None;
                    if unit.tool == crate::doc::ProgTool::Pickit3 {
                        // What MPLAB IPE prints as it takes hold of the PICkit. Then the
                        // PICkit looks for the chip's supply on its second pin, and will
                        // not go on without one.
                        unit.preamble = "Connecting to MPLAB PICkit 3...\n\nCurrently loaded firmware on PICkit 3\nFirmware Suite Version.....01.51.08\nFirmware type..............Midrange\n\n".to_owned();
                        let volts = self.sim.as_ref().map_or(0.0, |sim| sim.node_voltage(unit.supply) - sim.node_voltage(unit.ground));
                        if volts < 2.0 {
                            unit.job = Some(JobView {
                                log: format!(
                                    "{}Target device was not found (could not detect target voltage VDD). You must connect to a target device to use PICkit 3.\n",
                                    unit.preamble
                                ),
                                phase: "Looking for the chip's supply".to_owned(),
                                progress: 0.0,
                                done: Some(false),
                            });
                            unit.trouble = Some(ProgTrouble::NoSupply);
                            return true;
                        }
                        unit.master = Some(icsp::Master::with_voice(kind, task.1, icsp::Voice::Ipe));
                    } else {
                        unit.preamble.clear();
                        unit.master = Some(icsp::Master::new(kind, task.1));
                    }
                    unit.wake = unit.time;
                }
            }
            Command::Gauges(gauges) => {
                // A circuit that is begun again has them clipped on anew: see `build`.
                self.gauges = gauges;
                if let Some(sim) = &mut self.sim {
                    for gauge in &self.gauges {
                        sim.add_gauge(gauge.clone());
                    }
                }
            }
            Command::Update { device, kind } => {
                if let Some(sim) = &mut self.sim {
                    let _ = sim.update_device(device, kind);
                }
                // Keep the stored circuit in step, so that a restart uses the new value.
                if let Some(circuit) = &mut self.circuit {
                    if let Some(entry) = circuit.devices.get_mut(device) {
                        entry.kind = kind;
                    }
                }
            }
            Command::Timebase { dt_max, bin } => {
                self.dt_max = dt_max;
                if let Some(sim) = &mut self.sim {
                    sim.set_dt_max(dt_max);
                }
                self.reset_scope(bin);
            }
            Command::Run(running) => {
                self.running = running;
                self.last = Instant::now();
                if let Some(sim) = &self.sim {
                    self.target = sim.time();
                }
            }
            Command::Speed(speed) => {
                self.speed = speed.max(0.0);
                if let Some(sim) = &self.sim {
                    self.target = sim.time();
                }
            }
            Command::Restart => {
                for setup in &mut self.unit_setups {
                    setup.was = None;
                }
                self.build(&[]);
                let bin = self.binner.bin;
                self.reset_scope(bin);
            }
            Command::Quit => return false,
            #[cfg(test)]
            Command::Break => panic!("broken on purpose, by a test"),
        }
        true
    }

    fn advance(&mut self) {
        let now = Instant::now();
        let wall = now.duration_since(self.last).as_secs_f64().min(0.1);
        self.last = now;
        let Some(sim) = &mut self.sim else {
            return;
        };
        self.target += wall * self.speed;
        // When the circuit is too hard to keep up with, run slower instead of piling up work.
        let max_lag = 0.15 * self.speed;
        if self.target - sim.time() > max_lag {
            self.target = sim.time() + max_lag;
        }

        let start_time = sim.time();
        let steps = self.run_to_target(Some(now + self.budget));
        let Some(sim) = &self.sim else {
            return;
        };
        if wall > 0.0 {
            let blend = (wall / 0.5).min(1.0);
            let speed = (sim.time() - start_time) / wall;
            self.achieved_speed += (speed - self.achieved_speed) * blend;
            self.steps_per_second += (steps as f64 / wall - self.steps_per_second) * blend;
        }
    }

    /// Steps the circuit, and everything that runs beside it, up to the moment it is meant
    /// to have reached, or until `deadline` if that comes first. Returns the steps taken.
    fn run_to_target(&mut self, deadline: Option<Instant>) -> u32 {
        let Some(sim) = &mut self.sim else {
            return 0;
        };
        let mut steps = 0u32;
        let began = Instant::now();
        let units = !self.boards.is_empty() || !self.chips.is_empty() || !self.esps.is_empty();
        let watched = self.units.iter().any(crate::unitlive::Unit::watches);
        'run: while sim.time() < self.target {
            // Each board and chip runs ahead of the circuit, to where it next changes a pin,
            // and the circuit is then stepped exactly that far: the change happens when it
            // happens.
            let mut stop = self.target;
            if units {
                let here = sim.time();
                stop = stop.min(here + AHEAD).max(here + 1e-9);
                // With radios, no chip runs past the moment the air next has something to
                // give: a sketch that waits for an answer finds it when it has come, not
                // when the chip next stops for the circuit.
                if let Some(wish) = self.unit_wish.filter(|_| self.radios) {
                    stop = stop.min(wish.max(here + 1e-9));
                }
                for board in &mut self.boards {
                    if board.time <= here + 1e-12 {
                        board.time = board.time.max(here);
                        board.listen(sim);
                        board.run(stop);
                    }
                    stop = stop.min(board.time.max(here + 1e-9));
                }
                for chip in &mut self.chips {
                    if chip.time() <= here + 1e-12 {
                        chip.set_time(chip.time().max(here));
                        chip.hears(&self.units);
                        chip.listen(sim);
                        chip.run(stop);
                        chip.speaks(sim, &mut self.units);
                    }
                    stop = stop.min(chip.time().max(here + 1e-9));
                }
                for esp in &mut self.esps {
                    if esp.time <= here + 1e-12 {
                        esp.listen(sim);
                        esp.run(stop, sim, &mut self.units, &mut self.displays);
                    }
                    stop = stop.min(esp.time.max(here + 1e-9));
                }
                // A chip that only waits is back at the circuit's very next stop, to hear
                // what the others have done by then: it was given its time before the ones
                // after it had said when they would next do something.
                for chip in &mut self.chips {
                    if chip.waits() && chip.time() > stop {
                        chip.set_time(stop);
                    }
                }
            }
            // What a unit said it would next do is not stepped over: a sensor's pulse of
            // fifty millionths of a second begins and ends at its own moments.
            if let Some(wish) = self.unit_wish.filter(|_| watched) {
                stop = stop.min(wish.max(sim.time() + 1e-9));
            }
            if units || watched {
                sim.set_stop(Some(stop));
            }
            // Out of time for this frame: the circuit goes on from here in the next one.
            let mut late = false;
            while sim.time() < stop {
                if let Err(error) = sim.step() {
                    self.error = Some(error.to_string());
                    break 'run;
                }
                // Every unit looks at what the step has left, and does what it does. One
                // that knows when it will next have to act has the solver stop there.
                if watched {
                    // The air first: what has arrived by now is given to the radios, and
                    // each then shows on its pin that it has something.
                    let mut wish: Option<f64> = if self.radios { crate::radiolive::pass(&mut self.radio_air, &mut self.units, sim.time()) } else { None };
                    for unit in &mut self.units {
                        if let Some(time) = unit.watch(sim) {
                            wish = Some(wish.map_or(time, |sooner| sooner.min(time)));
                        }
                    }
                    self.unit_wish = wish;
                    if let Some(time) = wish {
                        let time = time.max(sim.time() + 1e-9);
                        if time < stop {
                            stop = time;
                            sim.set_stop(Some(stop));
                        }
                    }
                }
                // The detector of a chip feels its supply all the time: a dip that is
                // over before the board next looks is kept for that look.
                for board in &mut self.boards {
                    board.supply.watch(sim);
                }
                // A pin that a sketch waits on is looked at after every step: the moment it
                // crosses over is the moment the sketch is told of.
                for esp in &mut self.esps {
                    esp.watch_supply(sim);
                    if esp.watches() {
                        esp.watch(sim);
                    }
                }
                for (value, &node) in self.values.iter_mut().zip(&self.probes) {
                    *value = sim.node_voltage(node) as f32;
                }
                for span in &mut self.spans {
                    let across = (sim.node_voltage(span.1) - sim.node_voltage(span.2)).abs() as f32;
                    if across > span.3 {
                        span.3 = across;
                        span.4 = began;
                    }
                }
                for ear in &mut self.ears {
                    let volts = sim.node_voltage(ear.setup.plus) - sim.node_voltage(ear.setup.minus);
                    ear.hear(sim.time(), volts);
                }
                if !self.values.is_empty() {
                    self.binner.record(sim.time(), &self.values);
                }
                steps += 1;
                if steps % 32 == 0 && deadline.is_some_and(|deadline| Instant::now() >= deadline) {
                    late = true;
                    break;
                }
            }
            // What a pin began to do at the moment the circuit has now reached is done to the
            // circuit before anything else, whatever ended the stepping: a change that was
            // skipped would be a clock edge the other chip never sees.
            for board in &mut self.boards {
                if board.time <= sim.time() + 1e-12 {
                    board.apply(sim);
                }
            }
            for chip in &mut self.chips {
                if chip.time() <= sim.time() + 1e-12 {
                    chip.apply(sim);
                }
            }
            for esp in &mut self.esps {
                if esp.time <= sim.time() + 1e-12 {
                    esp.apply(sim);
                }
            }
            if late {
                break;
            }
        }
        steps
    }

    fn publish(&mut self, shared: &Mutex<Shared>) {
        let Ok(mut shared) = shared.lock() else {
            return;
        };
        if self.scope_cleared {
            shared.scope.clear(self.binner.bin, self.probes.len());
            self.scope_cleared = false;
        }
        self.binner.flush(&mut shared.scope);

        let snapshot = &mut shared.snapshot;
        snapshot.generation = self.generation;
        snapshot.error = self.error.clone();
        snapshot.running = self.running;
        snapshot.achieved_speed = self.achieved_speed;
        snapshot.steps_per_second = self.steps_per_second;
        snapshot.boards = self.boards.iter_mut().map(Board::view).collect();
        snapshot.chips = self.chips.iter_mut().map(Chip::view).collect();
        snapshot.tones = self.ears.iter().map(Ear::tone).collect();
        snapshot.units = self.units.iter().map(crate::unitlive::Unit::shown).collect();
        snapshot.radios.clear();
        if self.radios {
            snapshot.radios.extend(self.units.iter().map(|unit| match unit {
                crate::unitlive::Unit::Radio(radio) => radio.view(),
                _ => None,
            }));
        }
        snapshot.esps = self.esps.iter_mut().map(crate::esplive::EspUnit::view).collect();
        // A display whose supply was taken away goes dark, whether anybody speaks to it
        // or not.
        if let Some(sim) = &self.sim {
            for display in &mut self.displays {
                display.listen(sim);
            }
        }
        snapshot.displays = self.displays.iter_mut().map(crate::esplive::DisplayUnit::view).collect();
        // A program of this computer that speaks to the broker is answered here too, so
        // that it is not kept waiting while the boards stand still.
        snapshot.broker = if self.esps.is_empty() {
            Default::default()
        } else {
            self.air
                .lock()
                .map(|mut air| {
                    air.tend();
                    air.broker()
                })
                .unwrap_or_default()
        };
        match &self.sim {
            Some(sim) => {
                let devices = sim.device_count();
                // The most there has been across each transistor is kept for a third of
                // a second, long enough to be seen whenever the interface looks.
                snapshot.spans.clear();
                snapshot.spans.resize(devices, 0.0);
                for span in &mut self.spans {
                    if span.4.elapsed() > Duration::from_millis(330) {
                        span.3 = (sim.node_voltage(span.1) - sim.node_voltage(span.2)).abs() as f32;
                        span.4 = Instant::now();
                    }
                    if let Some(slot) = snapshot.spans.get_mut(span.0) {
                        *slot = span.3;
                    }
                }
                snapshot.time = sim.time();
                snapshot.nodes.clear();
                snapshot
                    .nodes
                    .extend((0..sim.node_count()).map(|node| sim.node_voltage(node)));
                snapshot.node_flux.clear();
                snapshot.node_flux.extend((0..sim.node_count()).map(|node| {
                    let (sum, squares) = sim.node_flux(node);
                    [sum, squares]
                }));
                snapshot.gauges.clear();
                snapshot.gauges.extend((0..self.gauges.len()).map(|index| {
                    let (sum, squares) = sim.gauge(index);
                    [sum, squares]
                }));
                snapshot.pin_current.resize(devices, [0.0; 5]);
                snapshot.pin_charge.resize(devices, [0.0; 5]);
                snapshot.heat_energy.resize(devices, 0.0);
                snapshot.heat_power.resize(devices, 0.0);
                snapshot.states.resize(devices, None);
                for device in 0..devices {
                    for pin in 0..sim.device(device).pin_count() {
                        snapshot.pin_current[device][pin] = sim.pin_current(device, pin);
                        snapshot.pin_charge[device][pin] = sim.pin_charge(device, pin);
                    }
                    snapshot.heat_energy[device] = sim.heat_energy(device);
                    snapshot.heat_power[device] = sim.heat_power(device);
                    snapshot.states[device] = sim.state(device);
                }
                snapshot.nonconverged = sim.stats().nonconverged;
            }
            None => {
                snapshot.time = 0.0;
                snapshot.spans.clear();
                snapshot.nodes.clear();
                snapshot.node_flux.clear();
                snapshot.gauges.clear();
                snapshot.pin_current.clear();
                snapshot.pin_charge.clear();
                snapshot.heat_energy.clear();
                snapshot.heat_power.clear();
                snapshot.states.clear();
            }
        }
    }
}

impl Worker {
    fn new() -> Self {
        Self {
            sim: None,
            circuit: None,
            probes: Vec::new(),
            binner: Binner::new(1e-5, 0),
            scope_cleared: true,
            running: true,
            speed: 1.0,
            dt_max: 1e-4,
            generation: 0,
            error: None,
            target: 0.0,
            last: Instant::now(),
            achieved_speed: 0.0,
            steps_per_second: 0.0,
            values: Vec::new(),
            boards: Vec::new(),
            chips: Vec::new(),
            chip_setups: Vec::new(),
            units: Vec::new(),
            unit_setups: Vec::new(),
            gauges: Vec::new(),
            esps: Vec::new(),
            esp_setups: Vec::new(),
            displays: Vec::new(),
            display_setups: Vec::new(),
            air: kislap_esp::Air::shared(),
            outside: kislap_esp::Outside::NONE,
            broker_door: false,
            unit_wish: None,
            radio_air: kislap_esp::radios::Air::new(),
            radios: false,
            spans: Vec::new(),
            ears: Vec::new(),
            budget: Duration::from_millis(10),
        }
    }
}

fn worker(receiver: Receiver<Command>, shared: Arc<Mutex<Shared>>, circuits: u64) {
    let mut worker = Worker::new();
    worker.generation = circuits;

    loop {
        let active = worker.running && worker.sim.is_some() && worker.error.is_none();
        // While there is nothing to compute, wait for a command instead of spinning.
        let mut command = if active {
            match receiver.try_recv() {
                Ok(command) => Some(command),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => return,
            }
        } else {
            match receiver.recv_timeout(Duration::from_millis(40)) {
                Ok(command) => Some(command),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        };
        while let Some(next) = command {
            if !worker.handle(next) {
                return;
            }
            command = receiver.try_recv().ok();
        }

        let active = worker.running && worker.sim.is_some() && worker.error.is_none();
        if active {
            worker.advance();
        } else {
            worker.last = Instant::now();
            worker.achieved_speed = 0.0;
            worker.steps_per_second = 0.0;
        }
        worker.publish(&shared);

        if active {
            let caught_up = worker
                .sim
                .as_ref()
                .is_some_and(|sim| sim.time() >= worker.target);
            if caught_up {
                std::thread::sleep(Duration::from_millis(2));
            } else {
                std::thread::yield_now();
            }
        }
    }
}

/// A circuit run by itself, as fast as this computer runs it and with nobody watching:
/// what a sweep of frequencies measures on (`response.rs`). The parts that do something of
/// their own beside the solver are there; boards do not run their programs.
pub(crate) struct Trial {
    worker: Worker,
}

impl Trial {
    pub(crate) fn new() -> Self {
        Self { worker: Worker::new() }
    }

    /// Starts `circuit`, which is the netlist's with whatever the trial has changed in
    /// it, from nought, or from the voltages of its capacitors and the currents of its
    /// coils that are given. No step of the solver is longer than `dt_max`.
    pub(crate) fn load(&mut self, netlist: &crate::netlist::Netlist, circuit: Circuit, dt_max: f64, states: Vec<(usize, f64)>) {
        self.worker.handle(Command::Load {
            circuit,
            probes: Vec::new(),
            dt_max,
            bin: dt_max,
            states,
            boards: Vec::new(),
            chips: Vec::new(),
            buzzers: Vec::new(),
            units: crate::unitlive::unit_setups(netlist, &Default::default()),
            esps: Vec::new(),
            displays: Vec::new(),
        });
    }

    /// Lets it run until this moment of its own time. False when the solver gave up, or
    /// the circuit is one it does not take.
    pub(crate) fn run_to(&mut self, time: f64) -> bool {
        // The step that would pass that moment is cut to end exactly there: what is
        // weighed against a sine has to be looked at when the sine is where it is taken
        // to be.
        if let Some(sim) = &mut self.worker.sim {
            sim.set_stop(Some(time));
        }
        self.worker.target = time;
        self.worker.run_to_target(None);
        self.worker.error.is_none() && self.worker.sim.is_some()
    }

    /// Its own time, s.
    pub(crate) fn time(&self) -> f64 {
        self.worker.sim.as_ref().map_or(0.0, kislap_sim::Simulator::time)
    }

    /// The voltage at a node of the solver.
    pub(crate) fn volts(&self, node: usize) -> f64 {
        self.worker.sim.as_ref().map_or(0.0, |sim| sim.node_voltage(node))
    }

    /// What its capacitors and coils hold now, device by device: where another run of the
    /// same circuit can begin.
    pub(crate) fn states(&self, devices: usize) -> Vec<(usize, f64)> {
        let Some(sim) = &self.worker.sim else {
            return Vec::new();
        };
        (0..devices).filter_map(|device| sim.state(device).map(|value| (device, value))).collect()
    }
}

/// For the tests of other modules: a circuit run as the application runs it, with every
/// board, chip and unit beside the solver, for as much of its own time as is asked.
#[cfg(test)]
pub(crate) struct Bench {
    worker: Worker,
    pub(crate) netlist: crate::netlist::Netlist,
    /// Whether a hand was on it since it began: a button pressed, a part changed, or a
    /// circuit that went on from another with what its capacitors held.
    pub(crate) touched: bool,
}

/// A test that lets go of a bench has its books read (`crate::laws`).
#[cfg(test)]
impl Drop for Bench {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        // Where a second opinion is asked for, the circuit is written down for it first.
        crate::second::written(self);
        if let Some(ledger) = self.books() {
            crate::laws::judge(&self.netlist, &ledger);
        }
    }
}

#[cfg(test)]
impl Bench {
    pub(crate) fn new(doc: &crate::doc::Doc) -> Self {
        let netlist = crate::netlist::Netlist::build(doc);
        let mut worker = Worker::new();
        worker.handle(Command::Load {
            circuit: netlist.circuit.clone(),
            probes: Vec::new(),
            dt_max: doc.timebase / 25.0,
            bin: doc.timebase / BINS_PER_DIV,
            states: Vec::new(),
            boards: board_setups(doc, &netlist),
            chips: chip_setups(doc, &netlist),
            buzzers: Vec::new(),
            units: crate::unitlive::unit_setups(&netlist, &Default::default()),
            esps: crate::esplive::esp_setups(doc, &netlist),
            displays: crate::esplive::display_setups(&netlist),
        });
        Self::with_books(worker, netlist)
    }

    /// The circuit as it goes on after its drawing was changed while it ran: a part taken
    /// out, a wire moved. As the application does it, capacitors keep their charge and
    /// coils their current, part by part, and every unit begins as it was.
    pub(crate) fn goes_on(&self, doc: &crate::doc::Doc) -> Self {
        let netlist = crate::netlist::Netlist::build(doc);
        let states = self
            .netlist
            .part_device
            .iter()
            .filter_map(|(part, &device)| {
                let value = self.sim().state(device)?;
                Some((*netlist.part_device.get(part)?, value))
            })
            .collect();
        let was: std::collections::HashMap<crate::doc::PartId, crate::unitlive::Shown> =
            self.netlist.units.iter().zip(&self.worker.units).map(|(link, unit)| (link.part, unit.shown())).collect();
        let mut worker = Worker::new();
        worker.handle(Command::Load {
            circuit: netlist.circuit.clone(),
            probes: Vec::new(),
            dt_max: doc.timebase / 25.0,
            bin: doc.timebase / BINS_PER_DIV,
            states,
            boards: board_setups(doc, &netlist),
            chips: chip_setups(doc, &netlist),
            buzzers: Vec::new(),
            units: crate::unitlive::unit_setups(&netlist, &was),
            esps: crate::esplive::esp_setups(doc, &netlist),
            displays: crate::esplive::display_setups(&netlist),
        });
        let mut bench = Self::with_books(worker, netlist);
        bench.touched = true;
        bench
    }

    /// The bench with its books begun (`kislap_sim::Ledger`): every circuit a test runs is
    /// held to what no circuit can break, and that is read when the test lets go of it.
    fn with_books(mut worker: Worker, netlist: crate::netlist::Netlist) -> Self {
        if let Some(sim) = &mut worker.sim {
            sim.keep_books();
        }
        Self {
            worker,
            netlist,
            touched: false,
        }
    }

    /// What the books of the circuit say; nothing where there is no circuit or it took
    /// no step.
    pub(crate) fn books(&self) -> Option<kislap_sim::Ledger> {
        self.worker.sim.as_ref()?.ledger().filter(|ledger| ledger.steps > 0)
    }

    /// What an Arduino board is doing.
    pub(crate) fn board(&mut self, part: crate::doc::PartId) -> BoardView {
        let index = self.netlist.boards.iter().position(|link| link.part == part).expect("it is a board");
        self.worker.boards[index].view()
    }

    /// What a board of the ESP32 family is doing.
    pub(crate) fn esp(&mut self, part: crate::doc::PartId) -> crate::esplive::EspView {
        let index = self.netlist.esps.iter().position(|link| link.part == part).expect("it is a board of the family");
        self.worker.esps[index].view()
    }

    /// Presses the reset button of such a board.
    pub(crate) fn reset_esp(&mut self, part: crate::doc::PartId) {
        self.touched = true;
        let index = self.netlist.esps.iter().position(|link| link.part == part).expect("it is a board of the family");
        self.worker.handle(Command::ResetEsp(index));
    }

    /// One of the two buttons of such a board goes down, or is let go.
    pub(crate) fn esp_button(&mut self, part: crate::doc::PartId, button: crate::esp::Button, down: bool) {
        self.touched = true;
        let index = self.netlist.esps.iter().position(|link| link.part == part).expect("it is a board of the family");
        self.worker.handle(Command::EspButton { board: index, button, down });
    }

    /// Opens the servers of such a board to this computer, as "Open its page" does.
    /// Returns the address of the computer the one on `port` is then at.
    pub(crate) fn open_page(&mut self, part: crate::doc::PartId, port: u16) -> Option<std::net::SocketAddr> {
        let index = self.netlist.esps.iter().position(|link| link.part == part).expect("it is a board of the family");
        self.worker.handle(Command::EspExpose { board: index, port });
        self.worker.esps[index].view().radio.servers.iter().find(|(each, _)| *each == port).and_then(|(_, on)| *on)
    }

    /// Publishes at the broker of the circuit, as the window of the broker does.
    pub(crate) fn publish(&mut self, topic: &str, payload: &str, retain: bool) {
        self.touched = true;
        self.worker.handle(Command::Publish {
            topic: topic.to_owned(),
            payload: payload.as_bytes().to_vec(),
            retain,
        });
    }

    /// The broker of the circuit as it stands.
    pub(crate) fn broker(&self) -> kislap_esp::BrokerView {
        self.worker.air.lock().expect("the air of the circuit").broker()
    }

    /// Opens the broker of the circuit to this computer, as the window of the broker
    /// does. Returns the port of the computer it is then on.
    pub(crate) fn open_broker(&mut self) -> Option<u16> {
        self.worker.handle(Command::BrokerOpen);
        self.broker().open_on
    }

    /// The picture on a display that a board of the ESP32 family draws on, 16 bytes to a
    /// row and 64 rows, and whether it is switched on.
    pub(crate) fn display(&mut self, part: crate::doc::PartId) -> (Vec<u8>, bool) {
        let index = self.netlist.displays.iter().filter(|display| display.board.is_none()).position(|display| display.part == part).expect("a display on no Arduino's bus");
        self.worker.displays[index].view()
    }

    /// Presses a push button of the circuit, or lets it go.
    pub(crate) fn press(&mut self, part: crate::doc::PartId, down: bool) {
        self.touched = true;
        let device = self.netlist.part_device[&part];
        let kind = crate::doc::PartKind::PushButton { pressed: down }.device(part, false, false).expect("a button is a switch");
        self.worker.handle(Command::Update { device, kind });
    }

    /// Changes what a part is while the circuit runs, as a hand on it does: a knob is
    /// turned.
    pub(crate) fn change(&mut self, part: crate::doc::PartId, kind: &crate::doc::PartKind) {
        self.touched = true;
        let device = self.netlist.part_device[&part];
        let kind = kind.device(part, false, false).expect("a part that is one device of the solver");
        self.worker.handle(Command::Update { device, kind });
    }

    /// Types into the serial monitor of such a board.
    pub(crate) fn type_to(&mut self, part: crate::doc::PartId, text: &str) {
        self.touched = true;
        let index = self.netlist.esps.iter().position(|link| link.part == part).expect("it is a board of the family");
        self.worker.handle(Command::EspSend {
            board: index,
            bytes: text.as_bytes().to_vec(),
        });
    }

    /// Sets what is set on a unit while the circuit runs: how a sensor is held.
    pub(crate) fn set_unit(&mut self, part: crate::doc::PartId, set: &[f64]) {
        self.touched = true;
        let index = self.netlist.units.iter().position(|link| link.part == part).expect("it is a unit");
        self.worker.handle(Command::UnitSet { unit: index, set: set.to_vec() });
    }

    pub(crate) fn sim(&self) -> &Simulator {
        self.worker.sim.as_ref().expect("the circuit is one the solver takes")
    }

    pub(crate) fn time(&self) -> f64 {
        self.sim().time()
    }

    /// Lets the circuit run for so many seconds of its own time. A circuit that drives
    /// the solver to its smallest step would never get there: that is said, after two
    /// minutes of the clock on the wall, in place of a test that hangs for ever.
    pub(crate) fn run(&mut self, seconds: f64) {
        let until = self.time() + seconds;
        assert!(
            self.run_within(seconds, 120.0),
            "the solver is stuck: at {} s of the circuit it takes steps of {:e} s, and will never reach {until} s ({:?})",
            self.time(),
            self.sim().last_step(),
            self.sim().stats()
        );
    }

    /// Lets the circuit run for so many seconds of its own time, and gives up after so
    /// many seconds of the clock on the wall: whether it got there. A circuit that drives
    /// the solver to its smallest step is then seen, where `run` would never come back.
    pub(crate) fn run_within(&mut self, seconds: f64, patience: f64) -> bool {
        let until = self.time() + seconds;
        let deadline = Instant::now() + Duration::from_secs_f64(patience);
        self.worker.target = until;
        while self.time() < until && Instant::now() < deadline {
            self.worker.run_to_target(Some(deadline));
            assert!(self.worker.error.is_none(), "the simulation stopped: {:?}", self.worker.error);
        }
        self.time() >= until
    }

    /// Lets the circuit run on for so many seconds more, and says whether it got there.
    /// Nothing is asked of it: this is for what is looked at as a bench is let go of.
    pub(crate) fn runs_on(&mut self, seconds: f64, patience: f64) -> bool {
        let until = self.time() + seconds;
        let deadline = Instant::now() + Duration::from_secs_f64(patience);
        self.worker.target = until;
        while self.time() < until && Instant::now() < deadline && self.worker.error.is_none() {
            self.worker.run_to_target(Some(deadline));
        }
        self.worker.error.is_none() && self.time() >= until
    }

    /// Lets the circuit run until this moment of its own time, and no further: the step
    /// that would pass it is cut to end there, so that what is read then is read at that
    /// moment exactly.
    pub(crate) fn run_to(&mut self, time: f64) {
        if let Some(sim) = &mut self.worker.sim {
            sim.set_stop(Some(time));
        }
        let seconds = time - self.time();
        if seconds > 0.0 {
            self.run(seconds);
        }
    }

    /// Lets it run for so many seconds, a little at a time, and calls `see` after each.
    pub(crate) fn watch(&mut self, seconds: f64, pieces: usize, mut see: impl FnMut(&Bench)) {
        for _ in 0..pieces {
            self.run(seconds / pieces as f64);
            see(self);
        }
    }

    /// The voltage at a point of the drawing.
    pub(crate) fn volts(&self, at: crate::doc::P) -> f64 {
        self.sim().node_voltage(self.netlist.node_at(at).expect("something is joined there"))
    }

    /// What a unit shows of itself.
    pub(crate) fn shown(&self, part: crate::doc::PartId) -> crate::unitlive::Shown {
        let index = self.netlist.units.iter().position(|link| link.part == part).expect("it is a unit");
        self.worker.units[index].shown()
    }

    /// The current into a pin of a part, whatever it is made of.
    pub(crate) fn amps(&self, part: crate::doc::PartId, pin: usize) -> f64 {
        if let Some(link) = self.netlist.units.iter().find(|link| link.part == part) {
            return link.attached[pin].iter().map(|&(device, leg)| self.sim().pin_current(device, leg)).sum();
        }
        self.sim().pin_current(self.netlist.part_device[&part], pin)
    }

    /// The heat a unit gives off, W.
    pub(crate) fn heat(&self, part: crate::doc::PartId) -> f64 {
        let link = self.netlist.units.iter().find(|link| link.part == part).expect("it is a unit");
        let unheated = link.def.unheated();
        let devices: f64 = link.devices.iter().enumerate().filter(|(place, _)| !unheated.contains(place)).map(|(_, &device)| self.sim().heat_power(device)).sum();
        devices + link.def.heat_beside(&self.shown(part))
    }

    /// Steps that did not settle: there should be none.
    pub(crate) fn unsettled(&self) -> u64 {
        self.sim().stats().nonconverged
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binner_turns_uneven_steps_into_even_samples() {
        let mut binner = Binner::new(1.0, 1);
        let mut scope = ScopeData::default();
        scope.clear(1.0, 1);
        // Three steps inside sample 0, then a jump to sample 3.
        binner.record(0.1, &[1.0]);
        binner.record(0.5, &[3.0]);
        binner.record(0.9, &[2.0]);
        binner.record(3.2, &[8.0]);
        binner.flush(&mut scope);
        let samples: Vec<(f32, f32)> = scope.channels[0].iter().copied().collect();
        assert_eq!(samples, vec![(1.0, 3.0), (4.0, 4.0), (6.0, 6.0)]);
        assert_eq!(scope.first, 0);
        assert_eq!(scope.end(), 3);

        binner.record(4.5, &[9.0]);
        binner.flush(&mut scope);
        assert_eq!(scope.end(), 4);
        assert_eq!(scope.channels[0].back().copied(), Some((8.0, 8.0)));
    }

    /// A circuit of the examples, running as the application runs it.
    fn running(example: &str) -> Worker {
        let doc = (crate::examples::find(example).expect("there is such an example").build)();
        let netlist = crate::netlist::Netlist::build(&doc);
        let mut worker = Worker::new();
        worker.handle(Command::Load {
            circuit: netlist.circuit.clone(),
            probes: Vec::new(),
            dt_max: doc.timebase / 25.0,
            bin: doc.timebase / BINS_PER_DIV,
            states: Vec::new(),
            boards: board_setups(&doc, &netlist),
            chips: chip_setups(&doc, &netlist),
            buzzers: Vec::new(),
            units: crate::unitlive::unit_setups(&netlist, &Default::default()),
            esps: crate::esplive::esp_setups(&doc, &netlist),
            displays: crate::esplive::display_setups(&netlist),
        });
        worker
    }

    /// Lets the circuit run until `over` says so, and fails if that takes more of the
    /// circuit's time than `seconds`.
    fn run_until(worker: &mut Worker, seconds: f64, mut over: impl FnMut(&mut Worker) -> bool) {
        let end = worker.sim.as_ref().expect("a circuit is loaded").time() + seconds;
        while !over(worker) {
            assert!(worker.error.is_none(), "the simulation stopped: {:?}", worker.error);
            assert!(worker.sim.as_ref().unwrap().time() < end, "not over after {seconds} s");
            worker.advance();
        }
    }

    /// Sends a job to the programmer of the circuit and waits for `avrdude` to finish.
    fn upload(worker: &mut Worker, job: stk500::Job) -> (Option<bool>, String) {
        worker.handle(Command::Upload { board: 0, job });
        run_until(worker, 30.0, |worker| worker.boards[0].host.as_ref().is_some_and(|host| host.done.is_some()));
        let host = worker.boards[0].host.as_ref().unwrap();
        (host.done, host.log.clone())
    }

    #[test]
    fn a_chip_is_programmed_through_its_wires_when_every_frame_is_cut_short() {
        // A frame that is out of time stops the stepping wherever it happens to be. It once
        // stopped it on the very moment a pin changed and the change was lost: one edge of
        // the clock in thousands, after which the chip took every bit for its neighbour.
        // Here every frame is out of time at once.
        let mut worker = running("tiny");
        worker.budget = Duration::ZERO;
        worker.speed = 1000.0;
        run_until(&mut worker, 5.0, |worker| worker.sim.as_ref().unwrap().time() > 0.2);

        let (done, log) = upload(&mut worker, stk500::Job::Fuses([0xE2, 0xDF, 0xFF]));
        assert_eq!(done, Some(true), "{log}");
        let hex = crate::firmware::sketch("tiny-blink").expect("the sketch is built in").hex;
        let image = stk500::image_of(hex).expect("it is a HEX file");
        let (done, log) = upload(&mut worker, stk500::Job::Program(image));
        assert_eq!(done, Some(true), "{log}");

        // Let go, the chip runs what was put into it: the light on its pin 3 goes on and off.
        let (mut on, mut off) = (false, false);
        run_until(&mut worker, 4.0, |worker| {
            if let Chip::Tiny(unit) = &worker.chips[0] {
                match unit.chip.drive(3) {
                    Drive::High => on = true,
                    Drive::Low => off = true,
                    _ => {}
                }
            }
            on && off
        });
    }

    /// Has the programmer of an example write a program into the PIC its wires reach, and
    /// returns how that went, with what the programmer printed.
    fn write_pic(worker: &mut Worker, program: &str) -> (Option<bool>, String) {
        let programmer = worker.chips.iter().position(|chip| matches!(chip, Chip::Programmer(_))).expect("a programmer");
        let kind = worker
            .chips
            .iter()
            .find_map(|chip| match chip {
                Chip::Pic(unit) => Some(unit.kind),
                _ => None,
            })
            .expect("a PIC");
        let hex = crate::firmware::pic_program(program).expect("the program is built in").hex;
        let image = kislap_pic::Image::parse(hex, kind).expect("it is a HEX file for this chip");
        worker.handle(Command::Program {
            chip: programmer,
            task: (kind, icsp::Task::Write(image)),
        });
        let mut result = (None, String::new());
        run_until(worker, 10.0, |worker| {
            let Chip::Programmer(unit) = &worker.chips[programmer] else {
                return true;
            };
            match &unit.job {
                Some(job) if job.done.is_some() && unit.master.is_none() => {
                    result = (job.done, job.log.clone());
                    true
                }
                _ => false,
            }
        });
        result
    }

    /// Whether a pin of port B of the PIC goes both high and low within some seconds.
    fn port_b_blinks(worker: &mut Worker, bit: u8, seconds: f64) -> bool {
        let (mut on, mut off) = (false, false);
        let end = worker.sim.as_ref().unwrap().time() + seconds;
        while !(on && off) && worker.sim.as_ref().unwrap().time() < end {
            worker.advance();
            for chip in &worker.chips {
                if let Chip::Pic(unit) = chip {
                    match unit.chip.drive(1, bit) {
                        kislap_pic::Drive::High => on = true,
                        kislap_pic::Drive::Low => off = true,
                        _ => {}
                    }
                }
            }
        }
        on && off
    }

    /// A circuit of the examples as it is after something was done to its drawing.
    fn rebuilt(doc: &crate::doc::Doc) -> Worker {
        let netlist = crate::netlist::Netlist::build(doc);
        let mut worker = Worker::new();
        worker.budget = Duration::ZERO;
        worker.speed = 1000.0;
        worker.handle(Command::Load {
            circuit: netlist.circuit.clone(),
            probes: Vec::new(),
            dt_max: doc.timebase / 25.0,
            bin: doc.timebase / BINS_PER_DIV,
            states: Vec::new(),
            boards: board_setups(doc, &netlist),
            chips: chip_setups(doc, &netlist),
            buzzers: Vec::new(),
            units: crate::unitlive::unit_setups(&netlist, &Default::default()),
            esps: crate::esplive::esp_setups(doc, &netlist),
            displays: crate::esplive::display_setups(&netlist),
        });
        run_until(&mut worker, 5.0, |worker| worker.sim.as_ref().unwrap().time() > 0.05);
        worker
    }

    /// The parts of an example by what they are: the PIC, its programmer, and the seat.
    fn pic_parts(doc: &crate::doc::Doc) -> (crate::doc::PartId, crate::doc::PartId, Option<crate::doc::PartId>) {
        use crate::doc::PartKind;
        let find = |wanted: fn(&PartKind) -> bool| doc.parts.iter().find(|part| wanted(&part.kind)).map(|part| part.id);
        (
            find(|kind| matches!(kind, PartKind::Pic { .. })).expect("a PIC"),
            find(|kind| matches!(kind, PartKind::Programmer { .. })).expect("a programmer"),
            find(|kind| matches!(kind, PartKind::Seat { .. })),
        )
    }

    /// Sets what a student sets on the programmer: the chip, and whether it supplies it.
    fn set_programmer(doc: &mut crate::doc::Doc, id: crate::doc::PartId, chip: crate::doc::PicModel, supplies: bool) {
        if let Some(crate::doc::PartKind::Programmer { model, power, .. }) = doc.part_mut(id).map(|part| &mut part.kind) {
            *model = chip;
            *power = supplies;
        }
    }

    #[test]
    fn a_pickit_programs_a_pic_where_it_sits_once_it_supplies_it() {
        // The chip comes before its programmer in the circuit's list. It was once given its
        // time before the programmer had said when it would next move a wire, and slept
        // through every beat of the clock.
        let mut doc = (crate::examples::find("icsp").unwrap().build)();
        let (_, programmer, _) = pic_parts(&doc);
        // As the example opens, nothing supplies the chip, and the PICkit says so.
        let mut worker = rebuilt(&doc);
        let (done, log) = write_pic(&mut worker, "Blink");
        assert_eq!(done, Some(false), "{log}");
        assert!(log.contains("could not detect target voltage VDD"), "{log}");

        set_programmer(&mut doc, programmer, crate::doc::PicModel::P16F877A, true);
        let mut worker = rebuilt(&doc);
        let (done, log) = write_pic(&mut worker, "Blink");
        assert_eq!(done, Some(true), "{log}");
        assert!(log.contains("Target device PIC16F877A found.") && log.contains("Programming/Verify complete"), "{log}");
        assert!(port_b_blinks(&mut worker, 0, 3.0), "the light on RB0 does not blink");
    }

    #[test]
    fn a_mikroprog_supplies_the_chip_itself_and_speaks_as_its_suite_does() {
        let mut doc = (crate::examples::find("icsp").unwrap().build)();
        let (_, programmer, _) = pic_parts(&doc);
        if let Some(crate::doc::PartKind::Programmer { tool, .. }) = doc.part_mut(programmer).map(|part| &mut part.kind) {
            *tool = crate::doc::ProgTool::MikroProg;
        }
        let mut worker = rebuilt(&doc);
        let (done, log) = write_pic(&mut worker, "Blink");
        assert_eq!(done, Some(true), "{log}");
        assert!(log.contains("Programming 36 words of program memory") && log.contains("Verify: OK"), "{log}");
        assert!(port_b_blinks(&mut worker, 0, 3.0));
    }

    #[test]
    fn a_pic_is_programmed_in_the_seat_and_runs_when_it_is_put_back() {
        for (example, program, model) in [
            ("pic", "Blink", crate::doc::PicModel::P16F877A),
            ("pic84", "Count84A", crate::doc::PicModel::P16F84A),
        ] {
            let mut doc = (crate::examples::find(example).unwrap().build)();
            let (chip, programmer, seat) = pic_parts(&doc);
            let seat = seat.expect("a seat");
            set_programmer(&mut doc, programmer, model, true);

            // The socket is empty: nothing answers.
            let mut worker = rebuilt(&doc);
            let (done, log) = write_pic(&mut worker, program);
            assert_eq!(done, Some(false), "{example}: {log}");
            assert!(log.contains("Invalid Device ID"), "{example}: {log}");

            // The chip goes in. The seat of the second example is still set for forty legs:
            // nothing answers there until both the mark and J1 are right.
            assert!(doc.seat_chip(seat, Some(chip)));
            let (want_row, want_j1) = crate::doc::seat_setting(model.kind().legs().len());
            for step in 0..3 {
                let crate::doc::PartKind::Seat { row, j1, .. } = &mut doc.part_mut(seat).unwrap().kind else {
                    unreachable!();
                };
                match step {
                    1 => *row = want_row,
                    2 => *j1 = want_j1,
                    _ => {}
                }
                let right = *row == want_row && *j1 == want_j1;
                let mut worker = rebuilt(&doc);
                let (done, log) = write_pic(&mut worker, program);
                assert_eq!(done, Some(right), "{example}, step {step}: {log}");
                if !right {
                    continue;
                }
                // In the socket it has no crystal: it holds its program and does not run.
                let image = worker.chips.iter().find_map(|chip| match chip {
                    Chip::Pic(unit) => unit.image.clone(),
                    _ => None,
                });
                let hex = image.and_then(|image| image.hex.clone()).expect("the chip holds a program");
                assert!(!port_b_blinks(&mut worker, 0, 0.5), "{example}: it runs in the socket");
                // Back in its circuit, with what was written into it.
                if let crate::doc::PartKind::Pic { flash, .. } = &mut doc.part_mut(chip).unwrap().kind {
                    *flash = Some(hex);
                }
                assert!(doc.seat_chip(seat, None));
                let mut worker = rebuilt(&doc);
                assert!(port_b_blinks(&mut worker, 0, 3.0), "{example}: the light on RB0 does not blink");
                break;
            }
        }
    }

    #[test]
    fn the_pickit_says_so_when_another_chip_answers_than_the_one_it_was_told_of() {
        let mut doc = (crate::examples::find("pic").unwrap().build)();
        let (chip, programmer, seat) = pic_parts(&doc);
        // MPLAB IPE is set to the small chip, and the large one is in the socket.
        set_programmer(&mut doc, programmer, crate::doc::PicModel::P16F84A, true);
        assert!(doc.seat_chip(seat.unwrap(), Some(chip)));
        let mut worker = rebuilt(&doc);
        let index = worker.chips.iter().position(|chip| matches!(chip, Chip::Programmer(_))).unwrap();
        let hex = crate::firmware::pic_program("Count84A").unwrap().hex;
        let image = kislap_pic::Image::parse(hex, Kind::P16F84A).unwrap();
        worker.handle(Command::Program {
            chip: index,
            task: (Kind::P16F84A, icsp::Task::Write(image)),
        });
        run_until(&mut worker, 5.0, |worker| match &worker.chips[index] {
            Chip::Programmer(unit) => unit.master.is_none() && unit.job.as_ref().is_some_and(|job| job.done.is_some()),
            _ => true,
        });
        let Chip::Programmer(unit) = &worker.chips[index] else {
            unreachable!();
        };
        let log = &unit.job.as_ref().unwrap().log;
        assert!(log.contains("Target Device ID (0xe20) does not match expected Device ID (0x560)."), "{log}");
        assert_eq!(unit.trouble, Some(ProgTrouble::OtherChip(Kind::P16F877A)));
    }

    #[test]
    fn scope_keeps_only_the_newest_samples() {
        let mut binner = Binner::new(1.0, 1);
        let mut scope = ScopeData::default();
        scope.clear(1.0, 1);
        for step in 0..(SCOPE_BINS + 500) {
            binner.record(step as f64 + 0.5, &[step as f32]);
        }
        binner.flush(&mut scope);
        assert_eq!(scope.len(), SCOPE_BINS);
        assert_eq!(scope.end(), (SCOPE_BINS + 499) as i64);
        // The oldest sample left is the one `first` names.
        let oldest = scope.channels[0].front().copied().unwrap();
        assert_eq!(oldest.0 as i64, scope.first);
    }
}
