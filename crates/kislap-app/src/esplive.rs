//! A board of the ESP32 family while it runs: the chip of `kislap-esp` with a sketch in it,
//! joined to the circuit. Each of its pins that is joined to something is two resistors of
//! the solver, between its 3.3 V and its ground; the voltages of the circuit are what its
//! pins read; what is on its buses is found by the wires; and what feeds it is looked
//! after by `supply.rs`, which stops the chip when that is too little.
//!
//! The chip runs a little ahead of the circuit, to the moment it next changes a pin, and
//! the circuit is then stepped exactly that far. After the sketch has changed a pin the
//! chip is held for a microsecond, while the circuit takes in what the pin now does: what
//! the sketch reads next is what a real pin would read.

use crate::netlist::{Driver, PIN_OPEN_OHMS};
use crate::supply::{Power, Supply, SupplySetup, SupplyView};
use crate::unitlive::Unit;
use kislap_esp::{Air, BusError, Chip, Drive, I2cRequest, Image, Machine, RadioAnswer, RadioRequest, RadioView, State, World, TICKS_PER_SECOND};
use kislap_sim::{DeviceKind, Simulator, Waveform};
use std::sync::{Arc, Mutex};

/// What the chip of such a board runs on when all is well, V: what its regulator holds.
pub const FULL: f64 = 3.3;

/// What a pin of the chip is to the circuit, by what it does: volts behind ohms, with its
/// supply at what it should be. A pin of this family is at 3.3 V; its weak resistors are
/// 45 kΩ.
pub fn pin_source(drive: Drive) -> (f64, f64) {
    match drive {
        Drive::Low => (0.0, 30.0),
        Drive::High => (FULL, 30.0),
        Drive::PullUp => (FULL, 45_000.0),
        Drive::PullDown => (0.0, 45_000.0),
        Drive::Float => (0.0, crate::netlist::PIN_FLOAT_OHMS),
    }
}

/// How long the chip is held after its sketch has changed a pin, s.
const SETTLE: f64 = 1e-6;

/// What a button of the board is while it is down, Ω, and what holds the reset pin up
/// while its button is not: 3.3 V behind 10 kΩ, as the netlist puts it there.
const BUTTON_OHMS: f64 = 0.1;
const ENABLE_REST: (f64, f64) = (FULL, 10_000.0);

/// Below this a pin is plainly low, V. The chip reads its BOOT pin so as it leaves reset.
const PLAINLY_LOW: f64 = 0.25 * FULL;

/// The shortest a button of the board is down, s: about what the quickest tap of a finger
/// lasts. A sketch that looks a hundred times a second sees every tap, as on a real board.
const SHORTEST_PRESS: f64 = 0.05;

/// What the chip itself says on its serial port as its detector stops it.
const SAYS_LOW: &str = "\nBrownout detector was triggered\n\n";

/// What a pin is to the circuit when more than the chip is on it, on the board itself: a
/// resistor that holds it up to 3.3 V, and a button that pulls it to ground while it is
/// down. Sources side by side are one source: their conductances add up, and so do the
/// currents each would push into a short.
pub fn on_board(pin: (f64, f64), pull_up: Option<f64>, pressed: bool) -> (f64, f64) {
    if pull_up.is_none() && !pressed {
        return pin;
    }
    let mut conductance = 1.0 / pin.1;
    let mut amps = pin.0 / pin.1;
    if let Some(ohms) = pull_up {
        conductance += 1.0 / ohms;
        amps += FULL / ohms;
    }
    if pressed {
        conductance += 1.0 / BUTTON_OHMS;
    }
    (amps / conductance, 1.0 / conductance)
}

/// The same as the two resistors of a pin that is joined to something: the one up to the
/// 3.3 V of the board and the one down to its ground. What the chip does, the resistor
/// the board holds the pin up with, and its button are all in them, and the pin is as
/// high as the 3.3 V is.
pub fn pin_pair(pin: (f64, f64), pull_up: Option<f64>, pressed: bool) -> (f64, f64) {
    let share = (pin.0 / FULL).clamp(0.0, 1.0);
    let mut up = share / pin.1;
    let mut down = (1.0 - share) / pin.1;
    if let Some(ohms) = pull_up {
        up += 1.0 / ohms;
    }
    if pressed {
        down += 1.0 / BUTTON_OHMS;
    }
    let ohms = |conductance: f64| if conductance > 1.0 / PIN_OPEN_OHMS { 1.0 / conductance } else { PIN_OPEN_OHMS };
    (ohms(up), ohms(down))
}

/// What the chip itself says on its serial port when it is started with its BOOT pin held
/// low: it runs no sketch, and waits for one to be sent. The words are those of its ROM.
fn waiting_for_download(chip: Chip) -> &'static str {
    match chip {
        Chip::Esp32 => "ets Jun  8 2016 00:22:57\n\nrst:0x1 (POWERON_RESET),boot:0x3 (DOWNLOAD_BOOT(UART0/UART1/SDIO_REI_REO_V2))\nwaiting for download\n",
        Chip::Esp32S2 => "ESP-ROM:esp32s2-rc4-20191025\nBuild:Oct 25 2019\nrst:0x1 (POWERON),boot:0x0 (DOWNLOAD(USB/UART0/UART1/SPI))\nwaiting for download\n",
        Chip::Esp32S3 => "ESP-ROM:esp32s3-20210327\nBuild:Mar 27 2021\nrst:0x1 (POWERON),boot:0x0 (DOWNLOAD(USB/UART0))\nwaiting for download\n",
        Chip::Esp32C3 => "ESP-ROM:esp32c3-api1-20210207\nBuild:Feb  7 2021\nrst:0x1 (POWERON),boot:0x4 (DOWNLOAD(USB/UART0/1))\nwaiting for download\n",
        Chip::Esp32C6 => "ESP-ROM:esp32c6-20220919\nBuild:Sep 19 2022\nrst:0x1 (POWERON),boot:0x4 (DOWNLOAD(USB/UART0/SDIO_FEI_FEO))\nwaiting for download\n",
        Chip::Esp32H2 => "ESP-ROM:esp32h2-20221101\nBuild:Nov  1 2022\nrst:0x1 (POWERON),boot:0x4 (DOWNLOAD(USB/UART0))\nwaiting for download\n",
    }
}

/// One pin of the chip that is on the board.
#[derive(Clone, Copy, Debug)]
pub struct EspPin {
    pub gpio: u8,
    /// What stands for it in the solver, and its node.
    pub driver: Driver,
    pub node: usize,
    /// Which of the part's pins it is.
    pub place: usize,
    /// The resistor with which the board itself holds it up to its 3.3 V, Ω.
    pub pull_up: Option<f64>,
}

/// A board of the family, as the simulation needs it.
#[derive(Clone, Debug)]
pub struct EspSetup {
    pub chip: Chip,
    /// Its program, or why it has none.
    pub image: Result<Arc<Image>, String>,
    pub pins: Vec<EspPin>,
    /// How many pins the part has.
    pub places: usize,
    /// The nodes of its ground and of the pin that holds it in reset, where the board has
    /// that pin and it is joined to something.
    pub ground: usize,
    pub enable: Option<usize>,
    /// What stands for that pin, which the button that resets the board pulls down.
    pub enable_driver: Driver,
    /// How it is fed.
    pub feed: SupplySetup,
    /// The GPIO its BOOT button pulls to ground, and the node of that pin where the board
    /// has it among its pins.
    pub boot: u8,
    pub boot_node: Option<usize>,
    /// The GPIO of its plain light and whether HIGH lights it, and of its coloured one.
    pub led: Option<(u8, bool)>,
    pub pixel: Option<u8>,
    /// Its pins, a bit for each by its number, that have nothing on them but the select
    /// wire of a radio or the wire beside it: see [`Machine::quiet`].
    pub quiet: u64,
}

/// Every board of the family in a circuit, as the simulation needs it.
pub(crate) fn esp_setups(doc: &crate::doc::Doc, netlist: &crate::netlist::Netlist) -> Vec<EspSetup> {
    use crate::esp::{PEN, PGND};
    netlist
        .esps
        .iter()
        .map(|link| {
            let board = link.board;
            let image = match doc.part(link.part).map(|part| &part.kind) {
                Some(crate::doc::PartKind::Esp { firmware, .. }) => crate::firmware::esp_image_of(firmware, board.chip),
                _ => Err("There is no board here.".to_owned()),
            };
            let node = |code: i8| board.special(code).map(|pin| link.nodes[pin]);
            // A radio hears of its select wire, and of the wire beside it, from the chip
            // at the moment a sketch moves them. Where nothing else is on such a wire, the
            // circuit need not look each time.
            let mut quiet = 0u64;
            for unit in &netlist.units {
                use crate::units::{Model, RADIO_SELECT, RADIO_WIRE};
                if !matches!(unit.def.model, Model::Radio { .. }) || unit.devices.is_empty() {
                    continue;
                }
                for net in [RADIO_SELECT, RADIO_WIRE].map(|pin| unit.nets[pin]) {
                    if netlist.net_pins.get(net) != Some(&2) {
                        continue;
                    }
                    for (place, gpio) in board.gpio.iter().enumerate() {
                        if link.nets[place] == net && (0..64).contains(gpio) {
                            quiet |= 1 << *gpio;
                        }
                    }
                }
            }
            EspSetup {
                chip: board.chip,
                image,
                pins: board
                    .gpio
                    .iter()
                    .enumerate()
                    .filter_map(|(place, gpio)| {
                        Some(EspPin {
                            gpio: u8::try_from(*gpio).ok()?,
                            driver: Some(link.drivers[place]).filter(|driver| *driver != Driver::None)?,
                            node: link.nodes[place],
                            place,
                            pull_up: board.pull_up(u8::try_from(*gpio).ok()?),
                        })
                    })
                    .collect(),
                places: board.pins.len(),
                ground: node(PGND).unwrap_or(0),
                // A reset pin with nothing on it is not looked at: the button is all
                // there is to it.
                enable: board.special(PEN).filter(|pin| matches!(link.drivers[*pin], Driver::Pair(..))).map(|pin| link.nodes[pin]),
                enable_driver: board.special(PEN).map_or(Driver::None, |pin| link.drivers[pin]),
                feed: SupplySetup::esp(link.feed, board, doc.heat.then(|| doc.room())),
                boot: board.boot,
                boot_node: board.pin_of(board.boot).map(|pin| link.nodes[pin]),
                led: board.led,
                pixel: board.pixel,
                quiet,
            }
        })
        .collect()
}

/// A display that is on no Arduino's bus: a board of this family finds it by the two wires
/// it is on, whichever of its pins those are. The nodes of its GND, VCC, SCL and SDA.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplaySetup {
    pub nodes: [usize; 4],
}

/// The displays of a circuit that no Arduino board has on its A4 and A5, in the order the
/// circuit has them.
pub(crate) fn display_setups(netlist: &crate::netlist::Netlist) -> Vec<DisplaySetup> {
    netlist.displays.iter().filter(|display| display.board.is_none()).map(|display| DisplaySetup { nodes: display.nodes }).collect()
}

/// Such a display while the circuit runs: the chip in it, and its picture as it was last
/// asked for.
pub(crate) struct DisplayUnit {
    nodes: [usize; 4],
    chip: kislap_avr::Ssd1306,
    picture: (Vec<u8>, bool, u64),
    /// Its bus as a sketch makes it pin by pin.
    by_pins: crate::pinbus::TwoWireEnd,
}

impl DisplayUnit {
    pub(crate) fn new(setup: DisplaySetup) -> Self {
        Self {
            nodes: setup.nodes,
            chip: kislap_avr::Ssd1306::new(0x3C),
            picture: (vec![0; 1024], false, u64::MAX),
            by_pins: crate::pinbus::TwoWireEnd::default(),
        }
    }

    /// A board has one of the two wires of its bus another way, pin by pin: the wire is
    /// high unless the board holds it low.
    pub(crate) fn pin_told(&mut self, sim: &Simulator, node: usize, high: bool, seconds: f64) {
        let (scl, sda) = (self.nodes[2], self.nodes[3]);
        let (clock, data) = ((node == scl).then_some(high), (node == sda).then_some(high));
        if clock.is_none() && data.is_none() {
            return;
        }
        let mut end = std::mem::take(&mut self.by_pins);
        end.told(clock, data, seconds, &mut |address, write, read| self.transfer(sim, sda, scl, address, write, read));
        self.by_pins = end;
    }

    /// Whether it holds this wire low just now, as its answer on a bus made pin by pin.
    pub(crate) fn holds(&self, node: usize) -> bool {
        node == self.nodes[3] && self.by_pins.holds()
    }

    /// Looks at its supply: without it, it does not answer, and forgets.
    pub(crate) fn listen(&mut self, sim: &Simulator) {
        let powered = sim.node_voltage(self.nodes[1]) - sim.node_voltage(self.nodes[0]) > 2.7;
        if self.chip.powered && !powered {
            self.chip.reset();
        }
        self.chip.powered = powered;
    }

    /// A message on the wires `sda` and `scl`. Nothing when this display is not on those
    /// wires, has no supply, or is not the one that is addressed.
    pub(crate) fn transfer(&mut self, sim: &Simulator, sda: usize, scl: usize, address: u8, write: &[u8], read: usize) -> Option<Result<Vec<u8>, BusError>> {
        if self.nodes[2] != scl || self.nodes[3] != sda {
            return None;
        }
        self.listen(sim);
        if !self.chip.powered || address != self.chip.address {
            return None;
        }
        self.chip.start();
        for byte in write {
            self.chip.write(*byte);
        }
        self.chip.stop();
        // Asked to speak, it says one thing: whether it is switched off, in bit 6.
        Some(Ok(vec![if self.chip.on { 0x00 } else { 0x40 }; read]))
    }

    /// Its picture, 16 bytes to a row and 64 rows, and whether it is switched on.
    pub(crate) fn view(&mut self) -> (Vec<u8>, bool) {
        if self.picture.2 != self.chip.version {
            self.picture = (self.chip.picture(), self.chip.on, self.chip.version);
        }
        (self.picture.0.clone(), self.picture.1)
    }
}

/// Why a board is not running its sketch.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum EspState {
    #[default]
    Running,
    /// It crashed, and is starting again.
    Restarting,
    /// It is held in reset: by its button, or by its reset pin held low.
    Held,
    /// It came out of reset with its BOOT pin low: it waits for a program to be sent, and
    /// runs none until it is reset again.
    Download,
    /// Its supply is too low for its chip: it runs nothing until that is back.
    NoSupply,
    /// It has no program it can run: why.
    NoProgram(String),
}

/// What a board of the family is doing, as the interface shows it.
#[derive(Clone, Debug, Default)]
pub struct EspView {
    /// Seconds since it last started.
    pub seconds: f64,
    pub state: EspState,
    /// How often its sketch has crashed, and what the last crash was.
    pub crashes: u32,
    pub last_crash: Option<String>,
    /// What each pin of the part does: 0 listens, 1 listens pulled up, 2 drives low, 3
    /// drives high, 4 listens pulled down, 5 is pulsed.
    pub drives: Vec<u8>,
    /// For each pin that is pulsed: how much of the time it is high, and how often.
    pub pulsed: Vec<Option<(f32, u32)>>,
    /// What its sketch has written to its serial port: the last of it.
    pub serial: String,
    /// How bright its plain light is, 0 or 1, and the colour of its coloured one.
    pub lit: f32,
    pub colour: [u8; 3],
    /// Turns of its `loop` so far, and its two-wire buses: data pin, clock pin, hertz.
    pub turns: u64,
    pub buses: [Option<(u8, u8, u32)>; 2],
    /// What its radio is doing: the network it is on, its servers, its frames.
    pub radio: RadioView,
    /// Its two buttons, as they are held just now: BOOT, and the one that resets it.
    pub buttons: [bool; 2],
    /// How it is fed, and whether that is enough.
    pub supply: SupplyView,
}

pub(crate) struct EspUnit {
    pub(crate) setup: EspSetup,
    machine: Option<Machine>,
    why_not: Option<String>,
    /// The moment of the circuit's time at which the chip's own clock began.
    origin: f64,
    /// The moment of the circuit's time the chip has run to.
    pub(crate) time: f64,
    applied: Vec<Option<(f64, f64)>>,
    levels: Vec<bool>,
    /// What each pin was at when the circuit was last looked at, and when that was.
    before: Vec<f64>,
    looked: f64,
    serial: String,
    held: bool,
    /// Its two buttons, as they are held just now.
    boot_down: bool,
    reset_down: bool,
    /// When BOOT went down, and when it is let go where that was asked for sooner than a
    /// finger can let go ([`SHORTEST_PRESS`]).
    boot_since: f64,
    boot_lets_go: Option<f64>,
    /// BOOT was down when the other button was let go: kept until the chip has started.
    strap: bool,
    /// Its BOOT pin was plainly low when the circuit was last looked at.
    boot_seen_low: bool,
    /// It came out of reset with BOOT low: it waits for a program and runs none.
    download: bool,
    /// What the source of its reset pin was last set to.
    enable_applied: Option<(f64, f64)>,
    /// What feeds it; whether that is too little for its chip just now; what its 3.3 V
    /// was at when the pins were last looked at, and when the sources of the pins with
    /// nothing on them were last set; and since when its radio has been on.
    supply: Supply,
    low: bool,
    rail: f64,
    rail_shown: f64,
    radio_since: Option<f64>,
    /// The node of each GPIO, for what is found by its wires.
    nodes: [usize; 49],
    /// The air its radio is in, which it shares with the other boards of the circuit, and
    /// the number it is known by there.
    air: Arc<Mutex<Air>>,
    board: usize,
}

/// What the chip can reach beyond the voltage on its pins: the sensors on its buses, found
/// by which wires they are on.
struct Wires<'a> {
    sim: &'a Simulator,
    units: &'a mut [Unit],
    displays: &'a mut [DisplayUnit],
    nodes: &'a [usize; 49],
    ground: usize,
    origin: f64,
    air: &'a Mutex<Air>,
    board: usize,
}

impl World for Wires<'_> {
    fn i2c(&mut self, request: &I2cRequest) -> Result<Vec<u8>, BusError> {
        let (sda, scl) = (self.nodes[request.sda as usize % 49], self.nodes[request.scl as usize % 49]);
        if sda == usize::MAX || scl == usize::MAX {
            return Err(BusError::NoAnswer);
        }
        // Both wires of the bus rest high: one that is held down, or that nothing pulls
        // up, lets nobody speak.
        let ground = self.sim.node_voltage(self.ground);
        if [sda, scl].iter().any(|node| self.sim.node_voltage(*node) - ground < 0.7 * 3.3) {
            return Err(BusError::Stuck);
        }
        let seconds = self.origin + request.micros as f64 * 1e-6;
        for unit in self.units.iter_mut() {
            if let Unit::Motion(sensor) = unit {
                if let Some(answer) = sensor.transfer(self.sim, sda, scl, request.address, seconds, request.write, request.read) {
                    return answer;
                }
            }
        }
        for display in self.displays.iter_mut() {
            if let Some(answer) = display.transfer(self.sim, sda, scl, request.address, request.write, request.read) {
                return answer;
            }
        }
        Err(BusError::NoAnswer)
    }

    /// A transfer on the four-wire bus: it goes to the radio that is on those three
    /// wires and is selected, a byte at a time. With nothing there, nothing drives the
    /// wire the answer comes on, and every bit of it is read as nought.
    fn spi(&mut self, request: &kislap_esp::SpiRequest, out: &[u8]) -> Vec<u8> {
        let node = |pin: i8| usize::try_from(pin).ok().and_then(|pin| self.nodes.get(pin)).copied().filter(|node| *node != usize::MAX);
        let (Some(sck), Some(miso), Some(mosi)) = (node(request.sck), node(request.miso), node(request.mosi)) else {
            return vec![0; out.len()];
        };
        let begins = self.origin + request.micros as f64 * 1e-6;
        let each = 8.0 / f64::from(request.hertz.max(1));
        for unit in self.units.iter_mut() {
            let Unit::Radio(radio) = unit else {
                continue;
            };
            if !radio.is_selected() || !radio.on_bus(sck, mosi, miso) {
                continue;
            }
            if let Ok(mut chip) = radio.chip.lock() {
                return out.iter().enumerate().map(|(index, byte)| chip.radio().exchange(*byte, begins + each * index as f64)).collect();
            }
        }
        vec![0; out.len()]
    }

    /// A pin has been made to drive something else: a radio that has its select wire,
    /// or the wire beside its bus, on that pin hears of it now.
    fn pin_wrote(&mut self, gpio: u8, level: Option<bool>, micros: u64) {
        let Some(node) = self.nodes.get(usize::from(gpio)).copied().filter(|node| *node != usize::MAX) else {
            return;
        };
        let seconds = self.origin + micros as f64 * 1e-6;
        // A wire of a two-wire bus is high unless the pin holds it low.
        let high = level != Some(false);
        for unit in self.units.iter_mut() {
            match unit {
                Unit::Radio(radio) => radio.pin_told(node, level, seconds),
                Unit::Motion(sensor) => sensor.pin_told(self.sim, node, high, seconds),
                _ => {}
            }
        }
        for display in self.displays.iter_mut() {
            display.pin_told(self.sim, node, high, seconds);
        }
    }

    /// What answers a bus that the sketch makes pin by pin has its answer on a pin: the
    /// bit a radio gives back, or a data wire held low by a sensor or a display.
    fn pin_reads(&mut self, gpio: u8, _micros: u64) -> Option<bool> {
        let node = self.nodes.get(usize::from(gpio)).copied().filter(|node| *node != usize::MAX)?;
        for unit in self.units.iter() {
            match unit {
                Unit::Radio(radio) => {
                    if let Some(level) = radio.pin_reads(node) {
                        return Some(level);
                    }
                }
                Unit::Motion(sensor) if sensor.holds(node) => return Some(false),
                _ => {}
            }
        }
        self.displays.iter().any(|display| display.holds(node)).then_some(false)
    }

    // What the sketch asks of its radio goes to the air of the circuit.
    fn radio(&mut self, request: &RadioRequest) -> RadioAnswer {
        match self.air.lock() {
            Ok(mut air) => air.radio(self.board, request),
            Err(_) => RadioAnswer::Done(-1, Vec::new()),
        }
    }

    fn radio_looks(&mut self, code: u32, a: u32, b: u32, micros: u64) -> bool {
        self.air.lock().is_ok_and(|mut air| air.looks(self.board, code, a, b, micros))
    }

    fn radio_news(&mut self, micros: u64) -> bool {
        self.air.lock().is_ok_and(|mut air| air.news(self.board, micros))
    }

    fn radio_reset(&mut self) {
        if let Ok(mut air) = self.air.lock() {
            air.reset(self.board);
        }
    }
}

impl EspUnit {
    /// A board, put into the air of its circuit as the `board`-th of it.
    pub(crate) fn new(setup: EspSetup, now: f64, air: Arc<Mutex<Air>>, board: usize) -> Self {
        let mut nodes = [usize::MAX; 49];
        for pin in &setup.pins {
            if let Some(slot) = nodes.get_mut(pin.gpio as usize) {
                *slot = pin.node;
            }
        }
        let (mut machine, why_not) = match &setup.image {
            Ok(image) => (Some(Machine::new(setup.chip, image.clone())), None),
            Err(said) => (None, Some(said.clone())),
        };
        // Every board has an address of its own, as from the factory: four apart, since a
        // chip has one for its station, one for its own network and one for Bluetooth.
        let mut mac: [u8; 6] = [0x34, 0x85, 0x18, 0x4B, 0x15, 0x1A];
        mac[5] = mac[5].wrapping_add((4 * board) as u8);
        if let Some(machine) = &mut machine {
            machine.mac = mac;
            machine.quiet = setup.quiet;
        }
        let entered = air.lock().map_or(board, |mut air| air.enter(mac, setup.chip.radios().0));
        debug_assert_eq!(entered, board, "the boards enter their air in order");
        Self {
            applied: vec![None; setup.pins.len()],
            levels: vec![false; setup.pins.len()],
            before: vec![0.0; setup.pins.len()],
            looked: now,
            supply: Supply::new(setup.feed),
            // With its cable out it starts once its supply has been seen.
            low: !setup.feed.feed.plugged,
            rail: FULL,
            rail_shown: FULL,
            radio_since: None,
            setup,
            machine,
            why_not,
            origin: now,
            time: now,
            serial: String::new(),
            held: false,
            boot_down: false,
            reset_down: false,
            boot_since: now,
            boot_lets_go: None,
            strap: false,
            boot_seen_low: false,
            download: false,
            enable_applied: None,
            nodes,
            air,
            board: entered,
        }
    }

    fn ticks_of(&self, seconds: f64) -> u64 {
        ((seconds - self.origin).max(0.0) * TICKS_PER_SECOND as f64).round() as u64
    }

    /// The chip comes out of reset. It looks at its BOOT pin once: high, its sketch starts
    /// from its beginning; low, it waits for a program to be sent and runs none.
    fn start(&mut self, boot_low: bool) {
        self.serial.clear();
        self.start_again(boot_low);
    }

    /// The same, with what it has said so far left standing: after its supply has been
    /// too low, what it said as it went down is what there is to read.
    fn start_again(&mut self, boot_low: bool) {
        self.strap = false;
        self.download = boot_low;
        self.radio_since = None;
        if let Some(machine) = &mut self.machine {
            machine.restart();
        }
        if boot_low {
            self.serial.push_str(waiting_for_download(self.setup.chip));
        }
    }

    /// Whether the chip would find its BOOT pin low just now: its button is down, or the
    /// circuit holds the pin down. What its own sketch does to that pin does not count, for
    /// a chip in reset lets go of every pin.
    fn boot_low(&self) -> bool {
        if self.boot_down || self.strap {
            return true;
        }
        let running = !self.held && !self.download && !self.low;
        let own = running && self.machine.as_ref().is_some_and(|machine| machine.drive(self.setup.boot) == Drive::Low);
        self.boot_seen_low && !own
    }

    /// As a tap on the button that resets it: the chip starts again.
    pub(crate) fn reset(&mut self) {
        let boot_low = self.boot_low();
        self.start(boot_low);
    }

    /// One of its two buttons goes down, or is let go. A click of the mouse can be over
    /// within one picture of the screen, which is sooner than a sketch looks: BOOT stays
    /// down for as long as the shortest tap of a finger lasts.
    pub(crate) fn button(&mut self, button: crate::esp::Button, down: bool) {
        match button {
            crate::esp::Button::Boot if down => {
                if !self.boot_down {
                    self.boot_since = self.time;
                }
                self.boot_down = true;
                self.boot_lets_go = None;
            }
            crate::esp::Button::Boot => {
                let until = self.boot_since + SHORTEST_PRESS;
                if self.boot_down && self.time < until {
                    self.boot_lets_go = Some(until);
                } else {
                    self.boot_down = false;
                }
            }
            crate::esp::Button::Reset => {
                if down {
                    self.reset_down = true;
                    self.held = true;
                } else if self.reset_down {
                    self.reset_down = false;
                    // What BOOT was at this moment is what counts, though it may be let
                    // go before the chip is looked at again.
                    self.strap = self.boot_down;
                    // A board with no reset pin starts at once. One that has the pin
                    // starts when the pin has come up again: something in the circuit
                    // may be holding it down as well, or slowing its rise.
                    if self.setup.enable.is_none() {
                        let boot_low = self.boot_low();
                        self.held = false;
                        self.start(boot_low);
                    }
                }
            }
        }
    }

    /// Bytes for the sketch to read from its serial port: what is typed in the monitor.
    pub(crate) fn send(&mut self, bytes: &[u8]) {
        if self.download {
            return;
        }
        if let Some(machine) = &mut self.machine {
            machine.send(0, bytes);
        }
    }

    /// Whether a pin reads high: above three quarters of the supply it does, below a
    /// quarter it does not, and between the two it keeps what it had.
    fn reads(level: &mut bool, volts: f64, supply: f64) -> bool {
        if volts > 0.75 * supply {
            *level = true;
        } else if volts < 0.25 * supply {
            *level = false;
        }
        *level
    }

    /// Brings the chip's clock up to the circuit's, and tells it what its pins see.
    pub(crate) fn listen(&mut self, sim: &Simulator) {
        let now = sim.time();
        self.time = self.time.max(now);
        // A tap that was over too soon is over now.
        if self.boot_lets_go.is_some_and(|at| self.time >= at) {
            self.boot_lets_go = None;
            self.boot_down = false;
        }
        let ticks = self.ticks_of(self.time);
        let ground = sim.node_voltage(self.setup.ground);
        // What the circuit does to its BOOT pin, where the board has that pin: known once
        // the circuit has been solved at all.
        if now > 0.0 {
            if let Some(node) = self.setup.boot_node {
                self.boot_seen_low = sim.node_voltage(node) - ground < PLAINLY_LOW;
            }
        }
        // The detector of the chip: with too little on its 3.3 V it says so and stops,
        // and it starts again when that has been back for a moment. A board that never
        // had a supply has said nothing.
        match self.supply.listen(sim) {
            Power::Fell(was_there) => {
                self.low = true;
                if was_there {
                    self.serial.push_str(SAYS_LOW);
                } else {
                    self.serial.clear();
                }
            }
            Power::Back => {
                self.low = false;
                if !self.held && !self.reset_down {
                    if self.supply.view().falls > 0 {
                        self.serial.push_str(crate::supply::esp_boots_after_low(self.setup.chip));
                    }
                    let boot_low = self.boot_low();
                    self.start_again(boot_low);
                }
            }
            Power::On | Power::Off => {}
        }
        // What its pins are read against: its 3.3 V as it is, down to where it stops.
        self.rail = if now > 0.0 { self.supply.rail(sim).max(1.0) } else { FULL };
        // Its reset pin: held low, nothing runs; let go, the chip starts again. A chip
        // without its supply has no reset pin to speak of.
        if let Some(enable) = self.setup.enable.filter(|_| !self.low) {
            let volts = sim.node_voltage(enable) - ground;
            if volts < 0.6 && !self.held {
                self.held = true;
            } else if volts > 1.2 && self.held && !self.reset_down {
                self.held = false;
                self.reset();
            }
        }
        let rail = self.rail;
        let boot_down = self.boot_down;
        let (boot, boot_node) = (self.setup.boot, self.setup.boot_node);
        let Some(machine) = &mut self.machine else {
            return;
        };
        machine.stall(ticks);
        for (index, pin) in self.setup.pins.iter().enumerate() {
            let volts = sim.node_voltage(pin.node) - ground;
            let level = Self::reads(&mut self.levels[index], volts, rail);
            machine.input(pin.gpio, level, volts as f32, ticks);
            self.before[index] = volts;
        }
        // A BOOT pin that is not one of the board's pins is held up on the board, and
        // pulled down by its button: a sketch reads it as any pin.
        if boot_node.is_none() {
            machine.input(boot, !boot_down, if boot_down { 0.0 } else { 3.3 }, ticks);
        }
        self.looked = now;
    }

    /// Looks at the pins the sketch waits on, after a step of the solver: a pin that has
    /// crossed over is told to the chip with the moment it crossed.
    pub(crate) fn watch(&mut self, sim: &Simulator) {
        let Some(machine) = &mut self.machine else {
            return;
        };
        let now = sim.time();
        let ground = sim.node_voltage(self.setup.ground);
        let watched: Vec<u8> = machine.watched().collect();
        for gpio in watched {
            let Some(index) = self.setup.pins.iter().position(|pin| pin.gpio == gpio) else {
                continue;
            };
            let volts = sim.node_voltage(self.setup.pins[index].node) - ground;
            let was = self.levels[index];
            let before = self.before[index];
            let level = Self::reads(&mut self.levels[index], volts, self.rail);
            if level != was {
                // Where between the last look and this one it passed the threshold.
                let threshold = if level { 0.75 * self.rail } else { 0.25 * self.rail };
                let share = if (volts - before).abs() > 1e-9 { ((threshold - before) / (volts - before)).clamp(0.0, 1.0) } else { 1.0 };
                let at = self.looked + share * (now - self.looked);
                let ticks = ((at - self.origin).max(0.0) * TICKS_PER_SECOND as f64).round() as u64;
                machine.input(gpio, level, volts as f32, ticks);
            }
            self.before[index] = volts;
        }
        self.looked = now;
    }

    /// The detector of the chip feels its supply after every step of the solver.
    pub(crate) fn watch_supply(&mut self, sim: &Simulator) {
        self.supply.watch(sim);
    }

    /// Whether the sketch waits on a pin: its pins are then looked at after every step.
    pub(crate) fn watches(&self) -> bool {
        self.machine.as_ref().is_some_and(|machine| machine.watched().next().is_some())
    }

    /// Lets the chip run from where it is to `until` at most, and less if it changes a pin.
    pub(crate) fn run(&mut self, until: f64, sim: &Simulator, units: &mut [Unit], displays: &mut [DisplayUnit]) {
        let goal = self.ticks_of(until);
        let Some(machine) = &mut self.machine else {
            self.time = until;
            return;
        };
        if self.held || self.download || self.low {
            machine.stall(goal);
            self.time = until;
            return;
        }
        let mut wires = Wires {
            sim,
            units,
            displays,
            nodes: &self.nodes,
            ground: self.setup.ground,
            origin: self.origin,
            air: &self.air,
            board: self.board,
        };
        machine.run(goal, &mut wires);
        let said = machine.take_serial(0);
        self.time = if machine.ticks() >= goal { until } else { self.origin + machine.seconds() };
        if !said.is_empty() {
            self.serial.push_str(&String::from_utf8_lossy(&said));
            if self.serial.len() > 24_000 {
                let cut = self.serial.len() - 16_000;
                let cut = (cut..self.serial.len()).find(|at| self.serial.is_char_boundary(*at)).unwrap_or(0);
                self.serial.drain(..cut);
            }
        }
    }

    /// Sets what stands for each pin in the solver to what the pin now does, and lets the
    /// supply of the board do what it does by itself. When it was the sketch that changed
    /// a pin, the chip is held for a moment while the circuit takes it in.
    pub(crate) fn apply(&mut self, sim: &mut Simulator) {
        let now = sim.time();
        // A chip in reset, one that waits for a program, and one without its supply let
        // go of every pin.
        let quiet = self.held || self.download || self.low;
        self.supply.tend(sim);
        // What the chip takes of its 3.3 V: next to nothing while it is held, more with
        // its radio on, and most for the first moment of that.
        let (rests, listens, sends) = crate::supply::esp_takes(self.setup.chip);
        let radio = !quiet && self.machine.is_some() && self.air.lock().is_ok_and(|air| air.radio_on(self.board));
        if !radio {
            self.radio_since = None;
        } else if self.radio_since.is_none() {
            self.radio_since = Some(now);
        }
        let takes = match self.radio_since {
            _ if quiet || self.machine.is_none() => crate::supply::ESP_HELD_TAKES,
            Some(since) if now - since < crate::supply::ESP_RADIO_BEGINS => sends,
            Some(_) => listens,
            None => rests,
        };
        self.supply.takes(sim, takes, FULL);
        // A pin that is joined to something follows the 3.3 V by itself. The source of
        // one that is joined to nothing shows what it would be at, and is set again when
        // the 3.3 V has moved.
        let rail = self.supply.rail(sim);
        let moved = now > 0.0 && (rail - self.rail_shown).abs() > 0.02;
        if moved {
            self.rail_shown = rail;
        }
        let shown = self.rail_shown / FULL;
        let source = |(volts, ohms): (f64, f64)| DeviceKind::VoltageSource {
            wave: Waveform::Dc(volts * shown),
            series_ohms: ohms,
        };
        let mut changed = false;
        for (index, pin) in self.setup.pins.iter().enumerate() {
            let own = match &self.machine {
                Some(machine) if !quiet => match machine.analog(pin.gpio) {
                    Some(volts) => (f64::from(volts), 100.0),
                    None => pin_source(machine.drive(pin.gpio)),
                },
                _ => pin_source(Drive::Float),
            };
            // What the board itself has on the pin is there whatever the chip does.
            let pressed = self.boot_down && pin.gpio == self.setup.boot;
            let wanted = on_board(own, pin.pull_up, pressed);
            let same = self.applied[index] == Some(wanted);
            match pin.driver {
                Driver::Pair(up, down) if !same => {
                    let (upper, lower) = pin_pair(own, pin.pull_up, pressed);
                    let _ = sim.update_device(up, DeviceKind::Resistor { ohms: upper });
                    let _ = sim.update_device(down, DeviceKind::Resistor { ohms: lower });
                }
                Driver::Source(device) if !same || moved => {
                    let _ = sim.update_device(device, source(wanted));
                }
                _ => {}
            }
            if !same {
                self.applied[index] = Some(wanted);
                changed = true;
            }
        }
        // The button that resets the board pulls its reset pin to ground, where the board
        // has that pin: what else is on the pin feels it.
        let wanted = if self.reset_down { (0.0, BUTTON_OHMS) } else { ENABLE_REST };
        let same = self.enable_applied == Some(wanted);
        // Left as the netlist made it until the button is first used.
        let touched = self.enable_applied.is_some() || self.reset_down;
        match self.setup.enable_driver {
            Driver::Pair(_, down) if !same && touched => {
                let ohms = if self.reset_down { BUTTON_OHMS } else { PIN_OPEN_OHMS };
                let _ = sim.update_device(down, DeviceKind::Resistor { ohms });
            }
            Driver::Source(device) if (!same && touched) || moved => {
                let _ = sim.update_device(device, source(wanted));
            }
            _ => {}
        }
        if self.setup.enable_driver != Driver::None {
            self.enable_applied = Some(wanted);
        }
        if changed && self.machine.as_ref().is_some_and(Machine::acted) {
            self.time = self.time.max(sim.time()) + SETTLE;
        }
    }

    pub(crate) fn view(&mut self) -> EspView {
        let mut view = EspView {
            drives: vec![0; self.setup.places],
            pulsed: vec![None; self.setup.places],
            serial: self.serial.clone(),
            radio: self.air.lock().map(|air| air.view(self.board)).unwrap_or_default(),
            buttons: [self.boot_down, self.reset_down],
            supply: self.supply.view(),
            ..EspView::default()
        };
        let Some(machine) = &self.machine else {
            view.state = EspState::NoProgram(self.why_not.clone().unwrap_or_default());
            return view;
        };
        view.seconds = machine.uptime();
        view.state = match (&machine.state, self.held, self.download) {
            _ if self.low => EspState::NoSupply,
            (_, true, _) => EspState::Held,
            (_, _, true) => EspState::Download,
            (State::Running, ..) => EspState::Running,
            (State::Restarting(_), ..) => EspState::Restarting,
            (State::Dead(said), ..) => EspState::NoProgram(said.clone()),
        };
        let quiet = self.held || self.download || self.low;
        view.crashes = machine.crashes;
        view.last_crash = machine.last_crash.clone();
        view.turns = machine.turns;
        for (slot, bus) in view.buses.iter_mut().zip(machine.buses()) {
            *slot = bus.map(|bus| (bus.sda, bus.scl, bus.hertz));
        }
        for pin in &self.setup.pins {
            let pulsed = machine.pulsed(pin.gpio).filter(|(share, _)| *share > 0.0 && *share < 1.0);
            view.pulsed[pin.place] = pulsed;
            view.drives[pin.place] = match (pulsed, machine.drive(pin.gpio)) {
                _ if quiet => 0,
                (Some(_), _) => 5,
                (_, Drive::Float) => 0,
                (_, Drive::PullUp) => 1,
                (_, Drive::Low) => 2,
                (_, Drive::High) => 3,
                (_, Drive::PullDown) => 4,
            };
        }
        // Its own light: a plain one follows its pin, pulsed or not; one that takes a
        // colour shows what the sketch last gave it.
        if let Some((gpio, lit_high)) = self.setup.led {
            let share = match machine.pulsed(gpio) {
                Some((share, _)) => share,
                None => match machine.drive(gpio) {
                    Drive::High => 1.0,
                    Drive::Low => 0.0,
                    // A pin that only listens leaves the light dark.
                    _ => if lit_high { 0.0 } else { 1.0 },
                },
            };
            view.lit = if lit_high { share } else { 1.0 - share };
            if quiet {
                view.lit = 0.0;
            }
        }
        if let (Some(pixel), Some((pin, colour))) = (self.setup.pixel, machine.pixel) {
            if pin == pixel && !quiet {
                view.colour = colour;
                view.lit = f32::from(colour.iter().copied().max().unwrap_or(0)) / 64.0;
            }
        }
        view
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Doc, PartId, PartKind, P};
    use crate::live::Bench;

    fn example(id: &str) -> Doc {
        (crate::examples::EXAMPLES.iter().find(|example| example.id == id).expect("the example").build)()
    }

    /// The board of a circuit, and where its pins are.
    fn board_of(doc: &Doc) -> (PartId, Vec<P>) {
        let part = doc.parts.iter().find(|part| matches!(part.kind, PartKind::Esp { .. })).expect("a board of the family");
        (part.id, part.pin_positions())
    }

    /// The sensors of a circuit, in the order they were put down.
    fn sensors_of(doc: &Doc) -> Vec<PartId> {
        doc.parts.iter().filter(|part| part.kind.unit_def().is_some_and(|def| matches!(def.model, crate::units::Model::Motion { .. }))).map(|part| part.id).collect()
    }

    /// The number that follows a word in a line.
    fn after(line: &str, word: &str) -> f64 {
        let rest = &line[line.find(word).unwrap_or_else(|| panic!("no {word} in {line}")) + word.len()..];
        let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+')).unwrap_or(rest.len());
        rest[..end].parse().unwrap_or_else(|_| panic!("no number after {word} in {line}"))
    }

    /// Every board of the family in a circuit, in the order they were put down.
    fn boards_of(doc: &Doc) -> Vec<(PartId, Vec<P>)> {
        doc.parts.iter().filter(|part| matches!(part.kind, PartKind::Esp { .. })).map(|part| (part.id, part.pin_positions())).collect()
    }

    /// Asks a server on this computer for a page, as a browser would. What the board
    /// answers is taken by [`answered`].
    fn browse(door: std::net::SocketAddr, path: &str) -> std::net::TcpStream {
        use std::io::Write;
        let mut stream = std::net::TcpStream::connect(door).expect("the server of the board");
        stream.write_all(format!("GET {path} HTTP/1.1\r\nHost: {}\r\n\r\n", door.ip()).as_bytes()).unwrap();
        // What comes back is taken a little at a time, while the boards are run.
        stream.set_nonblocking(true).unwrap();
        stream
    }

    /// Runs the boards until a server has answered a browser and closed the line, and for
    /// no less than so many seconds of the circuit's time. Returns what it answered.
    ///
    /// What a browser sends comes through the network of this computer, a moment later by
    /// the clock on the wall, and the board answers once it has got through the time that
    /// takes it. On a computer with other things to do, neither had happened when a set
    /// stretch of the circuit's time was over: the test then sat reading a line on which
    /// nothing more could come, because the boards were no longer run, and gave up after
    /// five seconds (LEARNED 158). So the boards are run a little at a time, and what has
    /// come is taken after each bit, until the board has closed the line.
    fn answered(bench: &mut Bench, stream: &mut std::net::TcpStream, seconds: f64) -> String {
        use std::io::Read;
        const BIT: f64 = 0.05;
        let began = std::time::Instant::now();
        let mut held = Vec::new();
        let mut some = [0u8; 4096];
        let (mut bits, mut closed) = (0u32, false);
        while !closed || f64::from(bits) * BIT < seconds - 1e-9 {
            assert!(
                began.elapsed() < std::time::Duration::from_secs(30),
                "the board has not answered and closed the line in thirty seconds; what came: {:?}",
                String::from_utf8_lossy(&held)
            );
            bench.run(BIT);
            bits += 1;
            while !closed {
                match stream.read(&mut some) {
                    Ok(0) => closed = true,
                    Ok(count) => held.extend_from_slice(&some[..count]),
                    Err(error) if matches!(error.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => break,
                    Err(error) => panic!("the line to the board broke: {error}; what came: {:?}", String::from_utf8_lossy(&held)),
                }
            }
            if !closed {
                // What is on its way through this computer gets a moment by the clock on
                // the wall as well.
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
        String::from_utf8_lossy(&held).into_owned()
    }

    #[test]
    fn a_page_in_the_browser_switches_the_led_of_the_board() {
        let doc = example("esp-web");
        let (board, pins) = board_of(&doc);
        let mut bench = Bench::new(&doc);
        // GPIO 4 is the fourth pin down the right of the board, the twelfth of all.
        let pin = pins[11];
        bench.run(2.5);
        let view = bench.esp(board);
        assert!(view.serial.contains("The web server is up: http://10.77.0.11/"), "{}", view.serial);
        assert_eq!((view.radio.status, view.radio.ip, view.radio.servers.clone()), (3, [10, 77, 0, 11], vec![(80, None)]));
        assert_eq!(view.radio.hostname, "light");
        assert!(bench.volts(pin).abs() < 0.05, "the light is off: {} V", bench.volts(pin));
        // "Open its page", and a press on "Switch it on".
        let door = bench.open_page(board, 80).expect("a place on the computer");
        let mut stream = browse(door, "/on");
        let answer = answered(&mut bench, &mut stream, 0.3);
        assert!(answer.starts_with("HTTP/1.1 303 See Other"), "{answer}");
        // HIGH is 3.3 V less what the LED's 6 mA drop in the pin.
        assert!((3.0..3.3).contains(&bench.volts(pin)), "the light is on: {} V", bench.volts(pin));
        let mut stream = browse(door, "/off");
        answered(&mut bench, &mut stream, 0.3);
        assert!(bench.volts(pin).abs() < 0.05, "the light is off again: {} V", bench.volts(pin));
        let view = bench.esp(board);
        assert_eq!(view.radio.servers, [(80, Some(door))]);
        assert_eq!((view.crashes, view.state.clone()), (0, EspState::Running));
        assert_eq!(bench.unsettled(), 0);
    }

    #[test]
    fn a_second_board_follows_the_light_of_the_first_over_the_wifi() {
        let doc = example("esp-mirror");
        let boards = boards_of(&doc);
        assert_eq!(boards.len(), 2);
        let (first, second) = (boards[0].0, boards[1].0);
        let (first_led, second_led) = (boards[0].1[11], boards[1].1[11]);
        let mut bench = Bench::new(&doc);
        bench.run(4.0);
        assert!(bench.esp(second).serial.contains("The other board says its light is off: mine follows"), "{}", bench.esp(second).serial);
        assert_eq!(bench.esp(second).radio.ip, [10, 77, 0, 12]);
        assert!(bench.volts(first_led).abs() < 0.05 && bench.volts(second_led).abs() < 0.05);
        let door = bench.open_page(first, 80).expect("a place on the computer");
        let mut stream = browse(door, "/on");
        answered(&mut bench, &mut stream, 0.0);
        // The second board asks the first now and then: it is given its time once the
        // first has answered the browser.
        bench.run(1.3);
        // Both lights are on, each through its own resistor: nothing but the air joins them.
        assert!(bench.volts(first_led) > 3.0, "{} V", bench.volts(first_led));
        assert!(bench.volts(second_led) > 3.0, "{} V", bench.volts(second_led));
        assert!(bench.esp(second).serial.contains("The other board says its light is on: mine follows"));
        // The first board is reset: until it is back on the network, nobody answers.
        bench.reset_esp(first);
        bench.run(1.2);
        assert!(bench.esp(second).serial.contains("No answer from light.local"), "{}", bench.esp(second).serial);
        bench.run(3.0);
        assert!(bench.esp(second).serial.rsplit("No answer from light.local").next().unwrap().contains("its light is off: mine follows"), "{}", bench.esp(second).serial);
        assert_eq!(bench.unsettled(), 0);
    }

    #[test]
    fn two_boards_call_and_answer_by_esp_now_and_their_leds_blink() {
        let doc = example("esp-now");
        let boards = boards_of(&doc);
        let mut bench = Bench::new(&doc);
        // The light of a board is on for a tenth of a second after each answer: it is
        // looked for every 20 ms.
        let mut lit = [false; 2];
        for _ in 0..180 {
            bench.run(0.02);
            for (index, (_, pins)) in boards.iter().enumerate() {
                lit[index] |= bench.volts(pins[11]) > 2.5;
            }
        }
        assert_eq!(lit, [true, true]);
        for (index, (board, _)) in boards.iter().enumerate() {
            let view = bench.esp(*board);
            assert!(view.serial.contains("Answer to call 2 from 34:85:18:4B:15:"), "{}", view.serial);
            let (sent, received) = view.radio.now.expect("it has begun ESP-NOW");
            assert!(sent >= 5 && received >= 5, "board {index}: {sent} sent, {received} received");
            assert!(!view.radio.station || view.radio.status != 3, "it has joined no network");
        }
        assert_eq!(bench.unsettled(), 0);
    }

    #[test]
    fn a_button_publishes_and_the_lamp_of_the_other_board_obeys_through_the_broker() {
        let doc = example("esp-mqtt");
        let boards = boards_of(&doc);
        assert_eq!(boards.len(), 2);
        let (lamp, switch) = (boards[0].0, boards[1].0);
        let (lamp_led, switch_led) = (boards[0].1[11], boards[1].1[11]);
        // GPIO 5 is the first pin down the left of the board.
        let button_pin = boards[1].1[0];
        let button = doc.parts.iter().find(|part| matches!(part.kind, PartKind::PushButton { .. })).expect("the button").id;
        let mut bench = Bench::new(&doc);
        bench.run(3.0);
        assert!(bench.esp(lamp).serial.contains("Connected to the broker as \"lamp\""), "{}", bench.esp(lamp).serial);
        assert!(bench.esp(switch).serial.contains("Connected to the broker as \"switch\""), "{}", bench.esp(switch).serial);
        // The button is up, and the chip itself holds its pin at 3.3 V.
        assert!(bench.volts(button_pin) > 3.0, "{} V", bench.volts(button_pin));
        assert!(bench.volts(lamp_led).abs() < 0.05 && bench.volts(switch_led).abs() < 0.05);
        // What the panel of the lamp shows of it.
        let radio = bench.esp(lamp).radio;
        assert_eq!(radio.mqtt.len(), 1);
        assert_eq!((radio.mqtt[0].name.as_deref(), radio.mqtt[0].asked.as_str(), radio.mqtt[0].stands_in), (Some("lamp"), "broker.kislap.test", false));
        assert_eq!(radio.mqtt[0].filters, ["kislap/lamp/set"]);

        // A press. The switch publishes, the lamp obeys and says what it now is, and the
        // light of the switch follows: both LEDs are on, and no wire joins the boards.
        bench.press(button, true);
        bench.run(0.15);
        assert!(bench.volts(button_pin).abs() < 0.1, "{} V", bench.volts(button_pin));
        bench.press(button, false);
        bench.run(0.3);
        assert!(bench.volts(lamp_led) > 3.0, "{} V", bench.volts(lamp_led));
        assert!(bench.volts(switch_led) > 3.0, "{} V", bench.volts(switch_led));
        assert!(bench.esp(switch).serial.contains("Pressed: \"toggle\" published on kislap/lamp/set"));

        // The window of the broker: who is there, what was said last, and a message of
        // one's own, which the lamp obeys as it obeys the button.
        let broker = bench.broker();
        assert_eq!(broker.clients.len(), 2);
        let last = broker.messages.last().expect("something was said");
        assert_eq!((last.topic.as_str(), last.payload.as_slice(), last.from.as_str(), last.retain, last.heard_by), ("kislap/lamp/state", b"on".as_slice(), "lamp", true, 1));
        bench.publish("kislap/lamp/set", "off", false);
        bench.run(0.2);
        assert!(bench.volts(lamp_led).abs() < 0.05 && bench.volts(switch_led).abs() < 0.05);
        let broker = bench.broker();
        assert!(broker.messages.iter().any(|seen| seen.from == crate::brokerwin::BENCH && seen.topic == "kislap/lamp/set" && seen.payload == b"off"));
        assert_eq!(broker.retained, [("kislap/lamp/online".to_owned(), b"yes".to_vec()), ("kislap/lamp/state".to_owned(), b"off".to_vec())]);

        // The lamp is reset and says no goodbye: the broker publishes its will. When the
        // board is back on the network it says that it is there again.
        bench.reset_esp(lamp);
        bench.run(0.05);
        assert_eq!(bench.broker().retained[0], ("kislap/lamp/online".to_owned(), b"no".to_vec()));
        assert!(bench.esp(lamp).radio.mqtt.is_empty());
        bench.run(3.0);
        assert_eq!(bench.broker().retained[0], ("kislap/lamp/online".to_owned(), b"yes".to_vec()));
        assert_eq!(bench.unsettled(), 0);
    }

    #[test]
    fn a_program_on_this_computer_switches_the_lamp_through_the_broker() {
        use std::io::{Read, Write};
        let doc = example("esp-mqtt");
        let boards = boards_of(&doc);
        let lamp_led = boards[0].1[11];
        let mut bench = Bench::new(&doc);
        bench.run(3.0);
        assert_eq!(bench.broker().open_on, None);
        // "Open it to this computer", in the window of the broker.
        let port = bench.open_broker().expect("a port of the computer");
        let mut program = std::net::TcpStream::connect(("127.0.0.1", port)).expect("the door of the broker");
        program.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        // It says that it is "desk", and publishes "on" where the lamp listens.
        program.write_all(&[0x10, 16, 0, 4, b'M', b'Q', b'T', b'T', 4, 2, 0, 0, 0, 4, b'd', b'e', b's', b'k']).unwrap();
        let topic = b"kislap/lamp/set";
        let mut publish = vec![0x30, (2 + topic.len() + 2) as u8, 0, topic.len() as u8];
        publish.extend_from_slice(topic);
        publish.extend_from_slice(b"on");
        program.write_all(&publish).unwrap();
        // What it sent comes through the network of this computer, a moment later by the
        // clock on the wall: the boards are run a little at a time until the lamp is lit.
        let began = std::time::Instant::now();
        while bench.volts(lamp_led) < 3.0 && began.elapsed() < std::time::Duration::from_secs(10) {
            bench.run(0.05);
        }
        assert!(bench.volts(lamp_led) > 3.0, "{} V", bench.volts(lamp_led));
        let mut answer = [0u8; 4];
        program.read_exact(&mut answer).unwrap();
        assert_eq!(answer, [0x20, 2, 0, 0]);
        let broker = bench.broker();
        assert!(broker.clients.iter().any(|client| client.name == "desk" && client.from == kislap_esp::air::COMPUTER));
        assert!(broker.messages.iter().any(|seen| seen.from == "desk" && seen.payload == b"on" && seen.heard_by == 1));
        assert_eq!(bench.unsettled(), 0);
    }

    /// Whether a point of a display's picture is lit: `x` across, `y` down.
    fn lit(picture: &[u8], x: usize, y: usize) -> bool {
        picture[y * 16 + x / 8] & (0x80 >> (x % 8)) != 0
    }

    #[test]
    fn a_board_of_the_family_writes_the_hour_on_a_display_on_two_of_its_pins() {
        let doc = example("esp-oled");
        let (board, _) = board_of(&doc);
        let display = doc.parts.iter().find(|part| part.kind == PartKind::Oled).expect("the display").id;
        let mut bench = Bench::new(&doc);
        // Before the sketch has spoken to it, it is dark.
        assert!(!bench.display(display).1);
        bench.run(0.5);
        // "Kislap" in large letters, and under it what the board is doing.
        let (picture, on) = bench.display(display);
        assert!(on);
        let points = |picture: &[u8]| picture.iter().map(|byte| byte.count_ones()).sum::<u32>();
        assert!((250..900).contains(&points(&picture)), "{} points are lit", points(&picture));
        // The K of the name, twice the size of the small letters: its upright is the
        // first two columns, fourteen points high.
        assert!((0..14).all(|y| lit(&picture, 0, y) && lit(&picture, 1, y)));
        assert!(!lit(&picture, 0, 14) && !lit(&picture, 0, 15));

        bench.run(4.0);
        let said = bench.esp(board).serial;
        assert!(!said.contains("No display answers"), "{said}");
        let hour = said.lines().rev().find(|line| line.len() == 8 && line.as_bytes()[2] == b':' && line.as_bytes()[5] == b':').unwrap_or_else(|| panic!("no hour in:\n{said}")).to_owned();
        let (picture, on) = bench.display(display);
        assert!(on);
        // "Manila" in small letters at the top left. Its M: two uprights of seven points
        // and a point between them one row down, as the font of the library has it.
        assert!((0..7).all(|y| lit(&picture, 0, y) && lit(&picture, 4, y)), "the uprights of the M");
        assert!(lit(&picture, 1, 1) && lit(&picture, 3, 1) && !lit(&picture, 2, 0) && !lit(&picture, 1, 4), "the middle of the M");
        // The frame of the bar of the seconds, and as much of it filled as the hour says.
        assert!((2..126).all(|x| lit(&picture, x, 50) && lit(&picture, x, 58)));
        let seconds: usize = hour[6..8].parse().unwrap();
        let filled = (4..124).filter(|x| lit(&picture, *x, 54)).count();
        // The hour is that of the computer, and the bar begins anew with every minute:
        // 118 points at second 59 and none at second 0. The hour that was said last and
        // the picture are a second apart at the most, and across the turn of a minute
        // that is 118 points the long way round and two the short way.
        let apart = |filled: usize, seconds: usize| {
            let straight = filled.abs_diff(seconds * 2);
            straight.min(120 - straight)
        };
        assert_eq!((apart(0, 59), apart(118, 0), apart(60, 30), apart(66, 30)), (2, 2, 0, 6));
        assert!(apart(filled, seconds) <= 2, "{filled} points of the bar are filled at {hour}");
        // What the panel of the display says of it: on which pins of which board it is.
        assert_eq!(bench.esp(board).buses[0].map(|(sda, scl, _)| (sda, scl)), Some((7, 6)));
        assert_eq!(bench.unsettled(), 0);

        // Without its supply it does not answer, and the sketch says so.
        let mut dark = example("esp-oled");
        let supply = dark.parts.iter().find(|part| part.kind == PartKind::Oled).expect("the display").pin_positions()[1];
        dark.wires.retain(|wire| wire.a != supply && wire.b != supply);
        let display = dark.parts.iter().find(|part| part.kind == PartKind::Oled).expect("the display").id;
        let (board, _) = board_of(&dark);
        let mut bench = Bench::new(&dark);
        bench.run(1.0);
        assert!(bench.esp(board).serial.contains("No display answers at 0x3C"), "{}", bench.esp(board).serial);
        assert!(!bench.display(display).1);
    }

    /// For trying a library by hand: the program named by `KISLAP_TRY_ELF` (as `espc`
    /// makes it) runs on the board of the display circuit, and what it says and what it
    /// draws are printed, the picture one letter for every two points across and four down.
    #[test]
    #[ignore = "needs a program named by KISLAP_TRY_ELF"]
    fn a_program_named_by_hand_draws_on_the_display() {
        let Some(path) = std::env::var_os("KISLAP_TRY_ELF") else {
            return;
        };
        let bytes = std::fs::read(&path).expect("the program");
        let mut doc = example("esp-oled");
        let display = doc.parts.iter().find(|part| part.kind == PartKind::Oled).expect("the display").id;
        let (board, _) = board_of(&doc);
        if let Some(PartKind::Esp { firmware, .. }) = doc.part_mut(board).map(|part| &mut part.kind) {
            firmware.name = "by hand".to_owned();
            firmware.hex = Some(crate::firmware::to_text(&bytes));
        }
        let mut bench = Bench::new(&doc);
        let seconds: f64 = std::env::var("KISLAP_TRY_SECONDS").ok().and_then(|text| text.parse().ok()).unwrap_or(2.0);
        bench.run(seconds);
        let view = bench.esp(board);
        eprintln!("---- it said:\n{}", view.serial);
        eprintln!("---- state {:?}, {} crashes, last {:?}", view.state, view.crashes, view.last_crash);
        let (picture, on) = bench.display(display);
        eprintln!("---- the display is {}, {} points lit", if on { "on" } else { "dark" }, picture.iter().map(|byte| byte.count_ones()).sum::<u32>());
        for row in (0..64).step_by(4) {
            let line: String = (0..128).step_by(2).map(|x| if (0..4).any(|dy| lit(&picture, x, row + dy) || lit(&picture, x + 1, row + dy)) { '#' } else { '.' }).collect();
            eprintln!("{line}");
        }
    }

    #[test]
    fn a_board_asks_the_hour_of_the_computer() {
        let doc = example("esp-time");
        let (board, _) = board_of(&doc);
        let mut bench = Bench::new(&doc);
        bench.run(3.2);
        let said = bench.esp(board).serial;
        let line = said.lines().find(|line| line.starts_with("The hour has come: ")).unwrap_or_else(|| panic!("{said}"));
        // The year is the computer's own: not the 1970 of a chip that was never told.
        let year: i32 = line.split(", ").nth(1).and_then(|date| date.rsplit(' ').next()).and_then(|year| year.parse().ok()).unwrap_or_else(|| panic!("{line}"));
        assert!(year >= 2024, "{line}");
        assert!(!bench.esp(board).radio.wants_outside);
    }

    #[test]
    fn blink_blinks_the_board_and_the_led_on_its_pin_in_turns() {
        let doc = example("esp-blink");
        let (board, pins) = board_of(&doc);
        let mut bench = Bench::new(&doc);
        // GPIO 8 is the fourth pin down the left of the board.
        let pin = pins[3];
        bench.run(0.25);
        let (high, lit_high) = (bench.volts(pin), bench.esp(board).lit);
        bench.run(0.5);
        let (low, lit_low) = (bench.volts(pin), bench.esp(board).lit);
        // HIGH is 3.3 V less what the LED's 6 mA drops in the pin; the board's own light
        // is lit when the pin is LOW.
        assert!((3.0..3.3).contains(&high) && low.abs() < 0.05, "{high} V, then {low} V");
        assert!(lit_high < 0.1 && lit_low > 0.9, "{lit_high}, then {lit_low}");
        let view = bench.esp(board);
        assert_eq!(view.state, EspState::Running);
        assert!(view.serial.contains("Blink on an ESP32-C3 with 1 core(s) at 160 MHz"), "{}", view.serial);
        assert!(view.serial.contains("on  0") && view.serial.contains("off 0"), "{}", view.serial);
        assert_eq!(view.drives[3], 2, "it drives its pin low");
        assert_eq!(bench.unsettled(), 0);
    }

    /// For the tests: three motion sensors on the two buses of an ESP32-S3, with the sketch
    /// of the tests of the chip (`motion-three`) in the board. Two of the sensors share a bus
    /// and are told apart by their address pins, and two have their interrupt lines wired:
    /// more than a circuit that comes with Kislap needs, and all of what a sensor on a bus
    /// can ask of the circuit.
    fn three_sensors() -> Doc {
        const THREE: &[u8] = include_bytes!("../../kislap-esp/tests/sketches/motion-three/motion-three.esp32s3.elf");
        let mut doc = Doc::default();
        doc.timebase = 2e-3;
        let mut part = |kind: PartKind, x: i32, y: i32, rot: u8| doc.add_part(kind, P::new(x, y), rot, false);
        part(
            PartKind::Esp {
                board: "ESP32-S3-SuperMini".to_owned(),
                firmware: crate::doc::Firmware {
                    name: "motion-three".to_owned(),
                    hex: Some(crate::firmware::to_text(THREE)),
                    source: None,
                    files: Vec::new(),
                },
                usb: true,
            },
            0,
            0,
            0,
        );
        let sensor = || PartKind::unit("MPU-6050 mini");
        // The two lights, on IO3 and IO12, each through 1 kΩ.
        part(crate::examples::resistor(1000.0), -9, 0, 0);
        part(PartKind::Led { color: crate::doc::LedColor::Green }, -15, 0, 2);
        part(PartKind::Ground, -19, 2, 0);
        part(crate::examples::resistor(1000.0), 13, 0, 0);
        part(PartKind::Led { color: crate::doc::LedColor::Yellow }, 18, 0, 0);
        part(PartKind::Ground, 22, 2, 0);
        // The ground of the board; the third sensor on the left (C), the first below (A),
        // the second on the right (B), each with its ground.
        part(PartKind::Ground, 9, -3, 0);
        part(sensor(), -14, 9, 0);
        part(PartKind::Ground, -14, 13, 0);
        part(sensor(), 2, 24, 0);
        part(PartKind::Ground, 2, 28, 0);
        part(PartKind::Ground, 8, 27, 0);
        part(sensor(), 16, 9, 0);
        part(PartKind::Ground, 16, 13, 0);
        let mut wire = |path: &[(i32, i32)]| {
            for pair in path.windows(2) {
                doc.add_wire(P::new(pair[0].0, pair[0].1), P::new(pair[1].0, pair[1].1));
            }
        };
        wire(&[(-5, 0), (-7, 0)]);
        wire(&[(-11, 0), (-13, 0)]);
        wire(&[(-17, 0), (-19, 0), (-19, 2)]);
        wire(&[(5, 0), (11, 0)]);
        wire(&[(15, 0), (16, 0)]);
        wire(&[(20, 0), (22, 0), (22, 2)]);
        wire(&[(5, -3), (9, -3)]);
        // 3.3 V over the top and down both sides.
        wire(&[(5, -2), (7, -2), (7, -8)]);
        wire(&[(7, -8), (-24, -8), (-24, 5), (-14, 5)]);
        wire(&[(7, -8), (24, -8), (24, 5), (16, 5)]);
        wire(&[(24, 5), (24, 20), (2, 20)]);
        // C: its interrupt to IO4, its address pin to IO5, and the first bus (IO6, IO7).
        wire(&[(-10, 8), (-8, 8), (-8, 1), (-5, 1)]);
        wire(&[(-10, 10), (-7, 10), (-7, 2), (-5, 2)]);
        wire(&[(-18, 8), (-20, 8), (-20, 16), (-6, 16), (-6, 3), (-5, 3)]);
        wire(&[(-18, 10), (-19, 10), (-19, 18), (-5, 18), (-5, 4)]);
        // A: on the same bus, its address pin on ground.
        wire(&[(-6, 16), (-3, 16), (-3, 23), (-2, 23)]);
        wire(&[(-5, 18), (-4, 18), (-4, 25), (-2, 25)]);
        wire(&[(6, 25), (8, 25), (8, 27)]);
        // B: the second bus on IO10 and IO11, its interrupt to IO8, its address pin to IO9.
        wire(&[(5, 2), (9, 2), (9, 8), (12, 8)]);
        wire(&[(5, 1), (10, 1), (10, 10), (12, 10)]);
        wire(&[(20, 8), (22, 8), (22, 17), (7, 17), (7, 4), (5, 4)]);
        wire(&[(20, 10), (21, 10), (21, 16), (8, 16), (8, 3), (5, 3)]);
        doc
    }

    #[test]
    fn three_sensors_on_two_buses_are_read_through_the_circuit() {
        let doc = three_sensors();
        let (board, pins) = board_of(&doc);
        let sensors = sensors_of(&doc);
        assert_eq!(sensors.len(), 3);
        let mut bench = Bench::new(&doc);
        bench.run(4.6);
        let view = bench.esp(board);
        let said = view.serial.clone();
        for line in ["sensor A on bus 0 at 0x68: answers", "sensor B on bus 1 at 0x68: answers", "sensor C on bus 0 at 0x69: answers"] {
            assert!(said.contains(line), "{said}");
        }
        let table: Vec<&str> = said.rsplit("---").next().unwrap().lines().filter(|line| line.contains("rate by buffer")).collect();
        assert_eq!(table.len(), 3, "{said}");
        for line in &table {
            assert!(line.contains("up +Z"), "{line}");
            let rate = after(line, "rate by buffer ");
            assert!((197.0..=203.0).contains(&rate), "{line}");
        }
        // B and C have their interrupt lines wired: the pulses, counted through the
        // circuit, are as many as the samples.
        for line in &table[1..] {
            assert!((after(line, "by pin ") - after(line, "rate by buffer ")).abs() < 2.5, "{line}");
        }
        assert!(!table[0].contains("by pin"));
        // The buses it began, the pin it holds high for the address of C, and its two
        // lights, which take turns.
        assert_eq!(view.buses, [Some((7, 6, 400_000)), Some((11, 10, 400_000))]);
        assert!(bench.volts(pins[6]) > 3.2, "IO5 is high: {} V", bench.volts(pins[6]));
        let (first, second) = (bench.volts(pins[4]), bench.volts(pins[13]));
        assert!((first > 2.0) != (second > 2.0), "IO3 at {first} V and IO12 at {second} V");
        // The sensors show that they are awake, and which way is down.
        let shown = bench.shown(sensors[0]);
        assert!(shown[0] > 0.5 && shown[1] > 0.5 && (0.85..1.15).contains(&shown[4]) && shown[5] == 200.0, "{shown:?}");
        // The second sensor put down is A. Stood on its tail, the sketch says so.
        bench.set_unit(sensors[1], &[90.0, 0.0, 0.0, 10.0]);
        bench.run(2.1);
        let said = bench.esp(board).serial;
        let line = said.lines().rev().find(|line| line.starts_with("A  ")).unwrap_or_else(|| panic!("{said}"));
        assert!(line.contains("up +Y"), "{line}");
        // A hundred lines a second when "s" is typed, until "q".
        bench.type_to(board, "s");
        bench.run(1.0);
        bench.type_to(board, "q");
        bench.run(0.2);
        let said = bench.esp(board).serial;
        let lines: Vec<&str> = said.lines().filter(|line| line.starts_with("D,")).collect();
        assert!((98..=101).contains(&lines.len()), "{} lines", lines.len());
        let stamp = |line: &str| line.split(',').nth(2).unwrap().parse::<i64>().unwrap();
        assert!((99_900..=100_100).contains(&(stamp(lines[70]) - stamp(lines[60]))));
        let end = said.lines().find(|line| line.starts_with("#STREAM END")).unwrap_or_else(|| panic!("{said}"));
        assert!(end.contains("late=0 errors=0"), "{end}");
        assert_eq!(bench.esp(board).crashes, 0);
        assert_eq!(bench.unsettled(), 0);
    }

    #[test]
    fn a_sensor_without_its_supply_or_off_its_bus_does_not_answer() {
        // The wire that brings 3.3 V to the sensors on the left is taken away: C and A
        // are dark, and B still answers.
        let mut doc = three_sensors();
        let before = doc.wires.len();
        doc.wires.retain(|wire| !(wire.a == P::new(7, -8) && wire.b == P::new(-24, -8)) && !(wire.a == P::new(24, 5) && wire.b == P::new(24, 20)));
        assert_eq!(doc.wires.len(), before - 2);
        let (board, _) = board_of(&doc);
        let sensors = sensors_of(&doc);
        let mut bench = Bench::new(&doc);
        bench.run(2.2);
        let said = bench.esp(board).serial;
        assert!(said.contains("sensor A on bus 0 at 0x68: NO ANSWER"), "{said}");
        assert!(said.contains("sensor B on bus 1 at 0x68: answers"), "{said}");
        assert!(said.contains("sensor C on bus 0 at 0x69: NO ANSWER"), "{said}");
        assert!(bench.shown(sensors[0])[0] < 0.5 && bench.shown(sensors[2])[0] > 0.5);
    }

    #[test]
    fn a_motion_sensor_is_asked_with_nothing_but_wire_and_a_light_says_when_it_is_tilted() {
        let doc = example("esp-motion");
        let (board, pins) = board_of(&doc);
        let sensor = sensors_of(&doc)[0];
        // GPIO 4 is the twelfth pin of the board.
        let led = pins[11];
        let mut bench = Bench::new(&doc);
        bench.run(1.3);
        let said = bench.esp(board).serial;
        assert!(said.contains("A sensor answers at 0x68 and says it is 0x68"), "{said}");
        let line = said.lines().rev().find(|line| line.starts_with("x ")).unwrap_or_else(|| panic!("{said}"));
        // A real sensor is a little off: a few hundredths of a g, a few degrees.
        assert!(line.contains("+Z is up") && after(line, "tilted ") < 8.0, "{line}");
        assert!((0.9..1.1).contains(&after(line, "z ")), "{line}");
        assert!(bench.volts(led).abs() < 0.05, "flat, the light is off: {} V", bench.volts(led));
        assert_eq!(bench.esp(board).buses[0].map(|(sda, scl, _)| (sda, scl)), Some((7, 6)));
        // Turned by 45 degrees: the light is on. Stood on its side: Y is up.
        bench.set_unit(sensor, &[45.0, 0.0, 0.0, 10.0]);
        bench.run(1.2);
        assert!(bench.volts(led) > 3.0, "tilted, the light is on: {} V", bench.volts(led));
        bench.set_unit(sensor, &[90.0, 0.0, 0.0, 10.0]);
        bench.run(1.2);
        let said = bench.esp(board).serial;
        let line = said.lines().rev().find(|line| line.starts_with("x ")).unwrap_or_else(|| panic!("{said}"));
        assert!(line.contains("+Y is up") && (82.0..98.0).contains(&after(line, "tilted ")), "{line}");
        assert_eq!(bench.esp(board).crashes, 0);
        assert_eq!(bench.unsettled(), 0);

        // Without its supply nobody answers, and the sketch says so.
        let mut dark = example("esp-motion");
        let before = dark.wires.len();
        dark.wires.retain(|wire| !(wire.a == P::new(-14, -6) && wire.b == P::new(-14, -7)));
        assert_eq!(dark.wires.len(), before - 1);
        let (board, _) = board_of(&dark);
        let mut bench = Bench::new(&dark);
        bench.run(1.3);
        let said = bench.esp(board).serial;
        assert!(said.contains("No sensor answers at 0x68"), "{said}");
        assert!(said.contains("The sensor did not answer"), "{said}");
    }

    #[test]
    fn a_pin_that_is_pulsed_draws_a_sine_wave_behind_a_resistor_and_a_capacitor() {
        let doc = example("esp-sine");
        let (board, _) = board_of(&doc);
        // Where the resistor meets the capacitor.
        let capacitor = P::new(-15, -4);
        let mut bench = Bench::new(&doc);
        bench.run(0.3);
        bench.type_to(board, "4\n");
        bench.run(0.5);
        let view = bench.esp(board);
        assert!(view.serial.contains("A sine wave of 2.0 Hz on GPIO 5"), "{}", view.serial);
        assert!(view.serial.contains("Now 4.0 Hz"), "{}", view.serial);
        assert!(view.pulsed.iter().flatten().any(|(_, hertz)| *hertz == 20_000), "a pin is pulsed at 20 kHz: {:?}", view.pulsed);
        // Half a second, two waves at 4 Hz. Behind the resistor the voltage swings about
        // the middle of 3.3 V by 45 % of it, and crosses the middle four times.
        let middle = 1.65;
        let (mut least, mut most, mut crossings, mut last) = (f64::MAX, f64::MIN, 0, 0.0f64);
        bench.watch(0.5, 250, |bench| {
            let across = bench.volts(capacitor) - middle;
            least = least.min(across);
            most = most.max(across);
            // A crossing is counted once: when it is well on the other side.
            if across.abs() > 0.2 {
                if across * last < 0.0 {
                    crossings += 1;
                }
                last = across;
            }
        });
        // 45 % of 3.3 V is 1.49 V; at 4 Hz the resistor and the capacitor take next to
        // nothing of it.
        assert!((1.3..1.6).contains(&most) && (-1.6..-1.3).contains(&least), "{least} V to {most} V");
        assert!((3..=5).contains(&crossings), "{crossings} crossings");
        assert_eq!(bench.esp(board).crashes, 0);
    }

    /// A board of the family alone with the sketch that reads its BOOT button, its ground
    /// on a ground: the board and where its pins are, and the circuit.
    fn board_with_buttons(board: &str) -> (Doc, PartId, Vec<P>) {
        let mut b = crate::examples::Builder::new("the two buttons", "", 0.2, 1.0);
        let id = b.part(crate::examples::esp(board, "esp-button"), 0, 0, 0);
        let def = crate::esp::board(board);
        let ground = &def.pins[def.special(crate::esp::PGND).expect("a ground pin")];
        let away = if ground.x < 0 { -3 } else { 3 };
        b.wire(&[(ground.x, ground.y), (ground.x + away, ground.y)]);
        b.ground(ground.x + away, ground.y);
        let pins = b.doc.part(id).expect("the board").pin_positions();
        (b.doc, id, pins)
    }

    #[test]
    fn the_boot_button_is_a_button_a_sketch_reads_and_the_circuit_feels() {
        use crate::esp::Button;
        let doc = example("esp-button");
        let (board, pins) = board_of(&doc);
        // GPIO 9 is the fifth pin down the left of an ESP32-C3 SuperMini.
        let boot = pins[4];
        let mut bench = Bench::new(&doc);
        bench.run(0.2);
        let view = bench.esp(board);
        assert!(view.serial.contains("Started. BOOT is on GPIO 9: press it."), "{}", view.serial);
        assert_eq!((view.buttons, view.state.clone()), ([false, false], EspState::Running));
        // The board holds the pin up through 10 kΩ, and the sketch through the chip's own
        // weak resistor: nothing pulls it down.
        assert!((bench.volts(boot) - 3.3).abs() < 0.01, "{} V", bench.volts(boot));
        assert!(view.lit < 0.1, "its light is dark: {}", view.lit);
        // Held down, the button is 0.1 Ω to ground against those two resistors.
        bench.esp_button(board, Button::Boot, true);
        bench.run(0.1);
        assert!(bench.volts(boot).abs() < 0.01, "{} V", bench.volts(boot));
        let view = bench.esp(board);
        assert!(view.serial.contains("press 1: the light is on"), "{}", view.serial);
        assert!(view.lit > 0.9 && view.buttons == [true, false], "{} {:?}", view.lit, view.buttons);
        // However long it is held, it is one press.
        bench.run(0.3);
        assert!(!bench.esp(board).serial.contains("press 2"));
        bench.esp_button(board, Button::Boot, false);
        bench.run(0.1);
        assert!((bench.volts(boot) - 3.3).abs() < 0.01, "{} V", bench.volts(boot));
        bench.esp_button(board, Button::Boot, true);
        bench.run(0.1);
        bench.esp_button(board, Button::Boot, false);
        bench.run(0.1);
        let view = bench.esp(board);
        assert!(view.serial.contains("press 2: the light is off") && view.lit < 0.1, "{}", view.serial);
        // A click of the mouse on the button of its panel: down and up again before the
        // circuit has gone on at all. It is a tap, the sketch counts it, and the button
        // is up again a moment later.
        bench.esp_button(board, Button::Boot, true);
        bench.esp_button(board, Button::Boot, false);
        assert_eq!(bench.esp(board).buttons, [true, false]);
        bench.run(0.03);
        assert!(bench.volts(boot).abs() < 0.01, "{} V while it is still down", bench.volts(boot));
        bench.run(0.07);
        let view = bench.esp(board);
        assert!(view.serial.contains("press 3: the light is on") && view.buttons == [false, false], "{} {:?}", view.serial, view.buttons);
        assert!((bench.volts(boot) - 3.3).abs() < 0.01, "{} V", bench.volts(boot));
        bench.run(0.3);
        assert!(!bench.esp(board).serial.contains("press 4"), "{}", bench.esp(board).serial);
        assert_eq!((view.crashes, bench.unsettled()), (0, 0));
    }

    #[test]
    fn the_other_button_stops_the_chip_and_its_sketch_starts_again_when_it_is_let_go() {
        use crate::esp::Button;
        let doc = example("esp-button");
        let (board, pins) = board_of(&doc);
        let mut bench = Bench::new(&doc);
        bench.run(0.2);
        bench.esp_button(board, Button::Boot, true);
        bench.run(0.1);
        bench.esp_button(board, Button::Boot, false);
        bench.run(0.1);
        assert!(bench.esp(board).serial.contains("press 1: the light is on"));
        // Held in reset the chip lets go of every pin: its light is dark, and only the
        // resistors of the board are left on its pins.
        bench.esp_button(board, Button::Reset, true);
        bench.run(0.3);
        let view = bench.esp(board);
        assert_eq!((view.state.clone(), view.buttons), (EspState::Held, [false, true]));
        assert!(view.lit < 0.1 && view.drives.iter().all(|drive| *drive == 0), "{:?}", view.drives);
        assert!((bench.volts(pins[4]) - 3.3).abs() < 0.01, "GPIO 9 on its 10 kΩ: {} V", bench.volts(pins[4]));
        assert!((bench.volts(pins[3]) - 3.3).abs() < 0.01, "GPIO 8 on its 10 kΩ: {} V", bench.volts(pins[3]));
        assert!(bench.volts(pins[0]).abs() < 0.01, "GPIO 5 has none: {} V", bench.volts(pins[0]));
        let turns = view.turns;
        bench.run(0.2);
        assert_eq!(bench.esp(board).turns, turns, "nothing runs while it is held");
        // Let go, the sketch starts from its beginning: the count is at nothing again.
        bench.esp_button(board, Button::Reset, false);
        bench.run(0.2);
        let view = bench.esp(board);
        assert_eq!((view.state.clone(), view.buttons), (EspState::Running, [false, false]));
        assert!(view.serial.contains("Started.") && !view.serial.contains("press 1"), "{}", view.serial);
        assert!(view.seconds < 0.25, "it has only just started: {} s", view.seconds);
        bench.esp_button(board, Button::Boot, true);
        bench.run(0.1);
        assert!(bench.esp(board).serial.contains("press 1: the light is on"));
        assert_eq!(bench.unsettled(), 0);
    }

    #[test]
    fn boot_held_while_the_board_is_reset_makes_the_chip_wait_for_a_program() {
        use crate::esp::Button;
        let doc = example("esp-button");
        let (board, _) = board_of(&doc);
        let mut bench = Bench::new(&doc);
        bench.run(0.2);
        // As two fingers do it: BOOT down, the other down and up, BOOT up.
        bench.esp_button(board, Button::Boot, true);
        bench.run(0.05);
        bench.esp_button(board, Button::Reset, true);
        bench.run(0.05);
        bench.esp_button(board, Button::Reset, false);
        bench.run(0.05);
        bench.esp_button(board, Button::Boot, false);
        bench.run(0.3);
        let view = bench.esp(board);
        assert_eq!(view.state, EspState::Download);
        assert!(view.serial.contains("boot:0x4 (DOWNLOAD(USB/UART0/1))") && view.serial.ends_with("waiting for download\n"), "{}", view.serial);
        assert!(!view.serial.contains("Started."), "its sketch does not run: {}", view.serial);
        assert_eq!(view.turns, 0);
        // BOOT is nobody's button now, and what is typed is read by nobody.
        bench.esp_button(board, Button::Boot, true);
        bench.type_to(board, "hello\n");
        bench.run(0.2);
        bench.esp_button(board, Button::Boot, false);
        bench.run(0.1);
        assert!(!bench.esp(board).serial.contains("press"), "{}", bench.esp(board).serial);
        // A reset with BOOT let go, and the sketch runs again.
        bench.esp_button(board, Button::Reset, true);
        bench.run(0.05);
        bench.esp_button(board, Button::Reset, false);
        bench.run(0.2);
        let view = bench.esp(board);
        assert_eq!(view.state, EspState::Running);
        assert!(view.serial.starts_with("\r\nStarted.") || view.serial.contains("Started."), "{}", view.serial);
        // All four within one look at the board, as the third button of its panel does it.
        for (button, down) in [(Button::Boot, true), (Button::Reset, true), (Button::Reset, false), (Button::Boot, false)] {
            bench.esp_button(board, button, down);
        }
        bench.run(0.2);
        assert_eq!(bench.esp(board).state, EspState::Download);
        // The button of the panel that only resets does what a tap on the board does.
        bench.reset_esp(board);
        bench.run(0.2);
        assert_eq!(bench.esp(board).state, EspState::Running);
        assert_eq!(bench.unsettled(), 0);
    }

    #[test]
    fn a_boot_pin_that_the_circuit_holds_low_makes_the_chip_wait_too() {
        use crate::esp::Button;
        // A wire from GPIO 9 to ground: what a careless circuit on that pin does to a real
        // ESP32-C3. It runs from the start here, and waits after its first reset.
        let mut doc = example("esp-button");
        let (board, pins) = board_of(&doc);
        let ground = pins[9];
        doc.add_wire(pins[4], P::new(pins[4].x - 3, pins[4].y));
        doc.add_wire(P::new(pins[4].x - 3, pins[4].y), P::new(pins[4].x - 3, pins[4].y - 8));
        doc.add_wire(P::new(pins[4].x - 3, pins[4].y - 8), P::new(ground.x + 3, pins[4].y - 8));
        doc.add_wire(P::new(ground.x + 3, pins[4].y - 8), P::new(ground.x + 3, ground.y));
        let mut bench = Bench::new(&doc);
        bench.run(0.2);
        assert!(bench.volts(pins[4]).abs() < 0.01, "{} V", bench.volts(pins[4]));
        assert!(bench.esp(board).serial.contains("press 1"), "the sketch reads the pin low: {}", bench.esp(board).serial);
        bench.esp_button(board, Button::Reset, true);
        bench.run(0.05);
        bench.esp_button(board, Button::Reset, false);
        bench.run(0.2);
        assert_eq!(bench.esp(board).state, EspState::Download);
    }

    #[test]
    fn the_buttons_of_the_large_board_and_of_the_one_with_a_coloured_light() {
        use crate::esp::Button;
        // The ESP32 DevKit: BOOT is on GPIO 0, which is not one of its pins; its other
        // button pulls its EN pin to ground, and a capacitor there slows its rise.
        let (mut doc, board, pins) = board_with_buttons("ESP32-DevKit-V1");
        let enable = pins[0];
        let mut bench = Bench::new(&doc);
        bench.run(0.2);
        assert!(bench.esp(board).serial.contains("Started. BOOT is on GPIO 0: press it."), "{}", bench.esp(board).serial);
        assert!((bench.volts(enable) - 3.3).abs() < 0.01, "{} V", bench.volts(enable));
        bench.esp_button(board, Button::Boot, true);
        bench.run(0.1);
        bench.esp_button(board, Button::Boot, false);
        let view = bench.esp(board);
        assert!(view.serial.contains("press 1: the light is on") && view.lit > 0.9, "{} {}", view.serial, view.lit);
        bench.esp_button(board, Button::Reset, true);
        bench.run(0.1);
        assert!(bench.volts(enable).abs() < 0.01, "EN is pulled down: {} V", bench.volts(enable));
        assert_eq!(bench.esp(board).state, EspState::Held);
        bench.esp_button(board, Button::Reset, false);
        bench.run(0.1);
        let view = bench.esp(board);
        assert!((bench.volts(enable) - 3.3).abs() < 0.01 && view.state == EspState::Running, "{} V {:?}", bench.volts(enable), view.state);
        assert!(view.serial.contains("Started.") && !view.serial.contains("press 1"), "{}", view.serial);
        // BOOT held as it comes out of reset: the words of the first ESP32.
        for (button, down) in [(Button::Boot, true), (Button::Reset, true), (Button::Reset, false), (Button::Boot, false)] {
            bench.esp_button(board, button, down);
        }
        bench.run(0.2);
        let view = bench.esp(board);
        assert_eq!(view.state, EspState::Download);
        assert!(view.serial.contains("boot:0x3 (DOWNLOAD_BOOT(UART0/UART1/SDIO_REI_REO_V2))"), "{}", view.serial);

        // 10 µF from EN to ground, against the 10 kΩ that holds the pin up: a tenth of a
        // second. The chip starts when the pin has passed 1.2 V, 45 ms after the button.
        let capacitor = doc.add_part(
            PartKind::Capacitor {
                farads: 10e-6,
                polarized: false,
                volts: 25.0,
                make: crate::doc::CapKind::CeramicX7r,
            },
            P::new(enable.x - 4, enable.y),
            0,
            false,
        );
        let legs = doc.part(capacitor).expect("the capacitor").pin_positions();
        let (near, far) = if (legs[0].x - enable.x).abs() < (legs[1].x - enable.x).abs() { (legs[0], legs[1]) } else { (legs[1], legs[0]) };
        doc.add_wire(enable, near);
        doc.add_wire(far, P::new(far.x - 2, far.y));
        doc.add_part(PartKind::Ground, P::new(far.x - 2, far.y), 0, false);
        let mut bench = Bench::new(&doc);
        bench.run(1.0);
        assert_eq!(bench.esp(board).state, EspState::Running);
        bench.esp_button(board, Button::Reset, true);
        bench.run(0.05);
        bench.esp_button(board, Button::Reset, false);
        bench.run(0.02);
        assert_eq!(bench.esp(board).state, EspState::Held, "EN is at {} V", bench.volts(enable));
        bench.run(0.08);
        let view = bench.esp(board);
        assert_eq!(view.state, EspState::Running, "EN is at {} V", bench.volts(enable));
        assert!((0.03..0.07).contains(&view.seconds), "it started 45 ms after the button: {} s ago", 0.1 - view.seconds);

        // The ESP32-S3 SuperMini: BOOT on GPIO 0 as well, no reset pin, a light that takes
        // a colour and is lit white.
        let (doc, board, _) = board_with_buttons("ESP32-S3-SuperMini");
        let mut bench = Bench::new(&doc);
        bench.run(0.2);
        bench.esp_button(board, Button::Boot, true);
        bench.run(0.1);
        bench.esp_button(board, Button::Boot, false);
        let view = bench.esp(board);
        assert!(view.serial.contains("press 1: the light is on"), "{}", view.serial);
        assert!(view.lit > 0.5 && view.colour[0] == view.colour[1] && view.colour[1] == view.colour[2] && view.colour[0] > 0, "{:?}", view.colour);
        bench.esp_button(board, Button::Reset, true);
        bench.run(0.05);
        assert_eq!(bench.esp(board).state, EspState::Held);
        bench.esp_button(board, Button::Boot, true);
        bench.esp_button(board, Button::Reset, false);
        bench.esp_button(board, Button::Boot, false);
        bench.run(0.1);
        let view = bench.esp(board);
        assert_eq!(view.state, EspState::Download);
        assert!(view.serial.contains("ESP-ROM:esp32s3") && view.serial.contains("waiting for download"), "{}", view.serial);
    }

    #[test]
    fn what_is_on_a_pin_of_the_board_itself_is_one_source_with_the_chip() {
        // Nothing of the board on it: the pin as the chip has it.
        assert_eq!(on_board((3.3, 30.0), None, false), (3.3, 30.0));
        // Listening, a pin with 10 kΩ to 3.3 V on the board is 3.3 V behind 10 kΩ.
        let (volts, ohms) = on_board(pin_source(Drive::Float), Some(10_000.0), false);
        assert!((volts - 3.3).abs() < 1e-3 && (ohms - 10_000.0).abs() < 2.0, "{volts} V behind {ohms} Ω");
        // Driven low against that resistor: 30 Ω beside 10 kΩ, and 10 mV.
        let (volts, ohms) = on_board(pin_source(Drive::Low), Some(10_000.0), false);
        assert!((volts - 3.3 * 30.0 / 10_030.0).abs() < 1e-6 && (ohms - 29.91).abs() < 0.01, "{volts} V behind {ohms} Ω");
        // The button down: a tenth of an ohm to ground wins over everything.
        let (volts, ohms) = on_board(pin_source(Drive::PullUp), Some(10_000.0), true);
        assert!(volts < 1e-4 && (ohms - 0.1).abs() < 1e-3, "{volts} V behind {ohms} Ω");
        // Every chip says in its own words that it waits.
        for chip in [Chip::Esp32, Chip::Esp32S2, Chip::Esp32S3, Chip::Esp32C3, Chip::Esp32C6, Chip::Esp32H2] {
            assert!(waiting_for_download(chip).ends_with("waiting for download\n") && waiting_for_download(chip).contains("DOWNLOAD"));
        }
    }

    /// A page's end of a WebSocket, for the tests: the greeting of RFC 6455, and frames of
    /// text both ways.
    struct PageSocket {
        stream: std::net::TcpStream,
        held: Vec<u8>,
    }

    impl PageSocket {
        /// Knocks at the door of a server: the request to turn a web connection into a
        /// WebSocket, with the key the standard itself gives as its example.
        fn knock(door: std::net::SocketAddr) -> Self {
            use std::io::Write;
            let mut stream = std::net::TcpStream::connect(door).expect("the WebSocket of the board");
            stream.set_read_timeout(Some(std::time::Duration::from_millis(30))).unwrap();
            let request = format!(
                "GET / HTTP/1.1\r\nHost: {door}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\nOrigin: http://{}\r\n\r\n",
                door.ip()
            );
            stream.write_all(request.as_bytes()).unwrap();
            Self { stream, held: Vec::new() }
        }

        /// Takes what has come so far. False when the board has closed the line.
        fn take(&mut self) -> bool {
            use std::io::Read;
            let mut some = [0u8; 4096];
            loop {
                match self.stream.read(&mut some) {
                    Ok(0) => return false,
                    Ok(count) => self.held.extend_from_slice(&some[..count]),
                    Err(error) if matches!(error.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => return true,
                    Err(_) => return false,
                }
            }
        }

        /// The answer to the knock, once all of it has come: its head, up to the empty line.
        fn greeted(&mut self) -> Option<String> {
            self.take();
            let end = self.held.windows(4).position(|four| four == b"\r\n\r\n")? + 4;
            let head: Vec<u8> = self.held.drain(..end).collect();
            Some(String::from_utf8_lossy(&head).into_owned())
        }

        /// Says a line of text: one frame, masked as a page must mask what it sends.
        fn say(&mut self, text: &str) {
            use std::io::Write;
            assert!(text.len() < 126);
            let mask = [0x37u8, 0xFA, 0x21, 0x3D];
            let mut frame = vec![0x81, 0x80 | text.len() as u8];
            frame.extend_from_slice(&mask);
            frame.extend(text.bytes().enumerate().map(|(index, byte)| byte ^ mask[index % 4]));
            self.stream.write_all(&frame).unwrap();
        }

        /// The lines of text that have come since this was last asked, in their order.
        fn heard(&mut self) -> Vec<String> {
            self.take();
            let mut lines = Vec::new();
            while self.held.len() >= 2 {
                let length = (self.held[1] & 0x7F) as usize;
                assert!(length < 126 && self.held[1] & 0x80 == 0, "a short frame, not masked: {:02X?}", &self.held[..2]);
                if self.held.len() < 2 + length {
                    break;
                }
                let frame: Vec<u8> = self.held.drain(..2 + length).collect();
                // 0x81 is a whole frame of text. A ping or a close is not a line.
                if frame[0] == 0x81 {
                    lines.push(String::from_utf8_lossy(&frame[2..]).into_owned());
                }
            }
            lines
        }
    }

    /// A slider on a page of the board turns a servo. The page asks the board for an
    /// angle, the board changes the width of the pulses its chip makes, fifty a second,
    /// and the horn of the servo goes there: nothing between the browser and the horn is
    /// anything but what it would be on a bench.
    #[test]
    fn a_page_turns_a_servo() {
        let doc = example("esp-servo");
        let (board, _) = board_of(&doc);
        let servo = doc.parts.iter().find(|part| part.name == "SV1").expect("the servo").id;
        let mut bench = Bench::new(&doc);
        bench.run(2.0);
        let view = bench.esp(board);
        assert!(view.serial.contains("The servo is sent to 90 degrees: pulses of 1472 microseconds"), "{}", view.serial);
        assert!(view.serial.contains("The page is at http://10.77.0.11/"), "{}", view.serial);
        // The chip counts a pulse in 16 384ths of twenty thousandths of a second: it is
        // within two millionths of what was asked for, and the servo is told so.
        let shown = bench.shown(servo);
        assert!((shown[crate::units::SERVO_WIDTH] - 1472.0).abs() < 2.0, "pulses of {} µs", shown[crate::units::SERVO_WIDTH]);
        assert!(shown[crate::units::SERVO_PULSES] == 1.0 && (shown[crate::units::SERVO_ANGLE] - 90.0).abs() < 1.0, "{shown:?}");

        // The slider is moved to 150: the page asks for /to?angle=150.
        let page = bench.open_page(board, 80).expect("a place on the computer");
        let mut stream = browse(page, "/to?angle=150");
        let answer = answered(&mut bench, &mut stream, 0.0);
        assert!(answer.starts_with("HTTP/1.1 200 OK") && answer.trim_end().ends_with("150"), "{answer}");
        // The horn takes its time to get there, by the clock of the circuit, from when
        // the board has answered.
        bench.run(1.0);
        let shown = bench.shown(servo);
        assert!((shown[crate::units::SERVO_ANGLE] - 150.0).abs() < 1.5, "sent to 150°, its horn is at {}°", shown[crate::units::SERVO_ANGLE]);
        assert!(bench.esp(board).serial.contains("The servo is sent to 150 degrees: pulses of 2090 microseconds"));
        // More than it turns is held to what it turns: the sketch does not send it
        // against its stop.
        let mut stream = browse(page, "/to?angle=400");
        answered(&mut bench, &mut stream, 0.0);
        bench.run(1.0);
        let shown = bench.shown(servo);
        assert!((shown[crate::units::SERVO_ANGLE] - 180.0).abs() < 1.5 && shown[crate::units::SERVO_STOP] == 0.0, "{shown:?}");
        // And the page that is served next has its slider where the servo is.
        let mut stream = browse(page, "/");
        let answer = answered(&mut bench, &mut stream, 0.5);
        assert!(answer.contains("<title>A servo on an ESP32</title>") && answer.contains("value=\"180\""), "{}", &answer[..answer.len().min(600)]);
    }

    #[test]
    fn a_page_and_a_board_speak_over_a_websocket_as_things_happen() {
        use crate::esp::Button;
        let doc = example("esp-socket");
        let (board, pins) = board_of(&doc);
        let knob = doc.parts.iter().find(|part| matches!(part.kind, PartKind::Potentiometer { .. })).expect("the knob").id;
        // GPIO 7 is the third pin down the left of the board.
        let led_pin = 2;
        let mut bench = Bench::new(&doc);
        bench.run(2.5);
        let view = bench.esp(board);
        assert!(view.serial.contains("The page is at http://10.77.0.11/ and its WebSocket at ws://10.77.0.11:81/"), "{}", view.serial);
        let mut ports: Vec<u16> = view.radio.servers.iter().map(|(port, _)| *port).collect();
        ports.sort_unstable();
        assert_eq!(ports, [80, 81]);

        // "Open its page" opens both servers to the computer, at one address of it.
        let page = bench.open_page(board, 80).expect("a place on the computer");
        let line = bench.esp(board).radio.servers.iter().find(|(port, _)| *port == 81).and_then(|(_, door)| *door).expect("the WebSocket is open too");
        assert!(page.ip().is_loopback() && line.ip().is_loopback());
        let mut stream = browse(page, "/");
        let answer = answered(&mut bench, &mut stream, 0.5);
        assert!(answer.starts_with("HTTP/1.1 200 OK") && answer.contains("<title>A board on a WebSocket</title>"), "{}", &answer[..answer.len().min(300)]);
        // The page is served as the sketch has it, to the letter: nothing of the making of
        // the program was put into it.
        let source = crate::firmware::esp_sketch("esp-socket").expect("the sketch").files[0].1;
        let written = &source[source.find("R\"PAGE(").expect("where the page begins") + 7..source.find(")PAGE\"").expect("where it ends")];
        let served = &answer[answer.find("\r\n\r\n").expect("the end of the head") + 4..];
        assert!(served == written, "the page as it came:\n{served}");
        assert!(served.contains("new WebSocket('ws://' + location.hostname + ':81/')") && served.trim_end().ends_with("</html>"));

        // The page knocks, and the board answers as the standard says: with the digest
        // (SHA-1, then base64) of the key and a fixed line, which the chip works out.
        let mut first = PageSocket::knock(line);
        bench.run(0.3);
        let head = first.greeted().expect("the answer to the knock");
        assert!(head.starts_with("HTTP/1.1 101 Switching Protocols\r\n"), "{head}");
        assert!(head.contains("Sec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\r\n"), "{head}");
        // Told how things stand: the LED is dark, the knob as it is set, the button up.
        let told = first.heard();
        assert_eq!(told.len(), 3, "{told:?}");
        assert_eq!((told[0].as_str(), told[2].as_str()), ("led 0", "boot 0"));
        let at = after(&told[1], "knob ");
        assert!((at - 40.0).abs() <= 1.0 || (at - 60.0).abs() <= 1.0, "the knob is at {at} %");
        assert!(bench.esp(board).serial.contains("Page 0 is on the line"));

        // The slider of the page: the LED is pulsed for 180 parts of 255, and every page
        // is told.
        first.say("led 180");
        bench.run(0.3);
        assert_eq!(first.heard(), ["led 180"]);
        let view = bench.esp(board);
        let (share, _) = view.pulsed[led_pin].expect("the pin of the LED is pulsed");
        assert!((share - 180.0 / 255.0).abs() < 0.01, "{share}");
        assert!(view.serial.contains("Page 0 says: led 180"), "{}", view.serial);

        // What happens on the bench reaches the page by itself: the button, and the knob.
        bench.esp_button(board, Button::Boot, true);
        bench.run(0.2);
        assert_eq!(first.heard(), ["boot 1"]);
        bench.esp_button(board, Button::Boot, false);
        bench.run(0.2);
        assert_eq!(first.heard(), ["boot 0"]);
        let full = if at > 50.0 { 0.0 } else { 1.0 };
        bench.change(knob, &PartKind::Potentiometer { ohms: 10_000.0, wiper: full });
        bench.run(0.3);
        assert_eq!(first.heard(), ["knob 100"]);
        // 3.3 kΩ above the knob: its top is at 3.3 V × 10 / 13.3, as much as the chip measures.
        let middle = pins[12];
        assert!((bench.volts(middle) - 2.48).abs() < 0.02, "{} V", bench.volts(middle));
        bench.change(knob, &PartKind::Potentiometer { ohms: 10_000.0, wiper: 1.0 - full });
        bench.run(0.3);
        assert_eq!(first.heard(), ["knob 0"]);

        // A second page: told how things stand, and from then on both hear everything.
        let mut second = PageSocket::knock(line);
        bench.run(0.3);
        assert!(second.greeted().is_some_and(|head| head.starts_with("HTTP/1.1 101")));
        assert_eq!(second.heard(), ["led 180", "knob 0", "boot 0"]);
        second.say("led 20");
        bench.run(0.3);
        assert_eq!((first.heard(), second.heard()), (vec!["led 20".to_owned()], vec!["led 20".to_owned()]));
        // What is not understood is said on the serial port, and nothing breaks.
        first.say("hello");
        bench.run(0.2);
        assert!(bench.esp(board).serial.contains("Page 0 says something else: hello"));

        // The board is reset: its lines are closed. When its sketch has begun its servers
        // again they are open to the computer as before, and a page gets back on the line.
        bench.esp_button(board, Button::Reset, true);
        bench.run(0.1);
        bench.esp_button(board, Button::Reset, false);
        bench.run(0.2);
        assert!(!first.take(), "the line is closed");
        bench.run(2.5);
        let view = bench.esp(board);
        assert_eq!(view.radio.servers.iter().find(|(port, _)| *port == 81).and_then(|(_, door)| *door), Some(line), "at the same place: {:?}", view.radio.servers);
        let mut third = PageSocket::knock(line);
        bench.run(0.3);
        assert!(third.greeted().is_some_and(|head| head.starts_with("HTTP/1.1 101")));
        assert_eq!(third.heard()[0], "led 0");
        assert_eq!((bench.esp(board).crashes, bench.unsettled()), (0, 0));
    }
}
