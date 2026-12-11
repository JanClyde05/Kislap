//! Radios on the four-wire bus while the circuit runs: the chip of each as `kislap-esp` has
//! it, where it is in the circuit, what it takes from its supply, and the air they share.
//!
//! A radio is spoken to a byte at a time by whichever board has it on its bus. An Arduino
//! has it as a peer of its chip (`kislap_avr::SpiPeer`), found when the circuit is read
//! by the three wires of the bus; a board of the ESP32 family finds it by the same wires
//! each time a sketch transfers something (`esplive.rs`). Both tell it of its select wire
//! and of the wire beside it at the moment a sketch moves them, not a step of the circuit
//! later. A wire that no board has is read off the circuit instead.
//!
//! What it sends is in the air of the circuit ([`pass`]), which gives it to the other
//! radios when it has ended, as strong as the way between them leaves it.

use crate::unitlive::{Shown, Unit, UnitSetup};
use crate::units::{self, Radios, RadioSpec};
use kislap_esp::radios::{self, Air, Heard, Mode, Nrf24, Place, Radio, Sx1278, Tally};
use kislap_sim::{DeviceKind, Simulator, Waveform};
use std::sync::{Arc, Mutex};

/// The chip on a radio board.
pub enum RadioChip {
    Nrf(Nrf24),
    Lora(Sx1278),
}

impl RadioChip {
    pub fn radio(&mut self) -> &mut dyn Radio {
        match self {
            RadioChip::Nrf(chip) => chip,
            RadioChip::Lora(chip) => chip,
        }
    }

    fn seen(&self) -> &dyn Radio {
        match self {
            RadioChip::Nrf(chip) => chip,
            RadioChip::Lora(chip) => chip,
        }
    }
}

impl kislap_avr::SpiPeer for RadioChip {
    fn selected(&mut self, seconds: f64) {
        self.radio().select(seconds);
    }

    fn exchange(&mut self, out: u8, seconds: f64) -> u8 {
        self.radio().exchange(out, seconds)
    }

    fn released(&mut self, seconds: f64) {
        self.radio().release(seconds);
    }

    fn told(&mut self, wire: u8, level: Option<bool>, seconds: f64) {
        self.radio().wire(wire, level, seconds);
    }

    /// What it gives back for the next byte is what a copy of it gives back for any byte:
    /// no radio's answer depends on the byte it is being given in the same eight beats.
    /// The copy is thrown away, and the radio itself has been asked nothing.
    fn offers(&mut self, seconds: f64) -> u8 {
        match self {
            RadioChip::Nrf(chip) => chip.clone().exchange(0xFF, seconds),
            RadioChip::Lora(chip) => chip.clone().exchange(0xFF, seconds),
        }
    }
}

/// The Arduino a radio is on the bus of: which of the boards, and the pins of its chip
/// that the select wire and the wire beside it are on, each as the port and the bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Host {
    pub board: usize,
    pub select: Option<(usize, u8)>,
    pub wire: Option<(usize, u8)>,
    /// Whether nothing else is on the select wire, and on the wire beside it.
    pub alone: [bool; 2],
    /// The pins of the chip that its clock, its data-in and its data-out are on.
    pub bus: [(usize, u8); 3],
}

/// A radio on its board.
pub struct RadioUnit {
    pub chip: Arc<Mutex<RadioChip>>,
    kind: Radios,
    spec: RadioSpec,
    /// The solver's nodes of its pins.
    nodes: [usize; 8],
    /// What stands for what it takes from its supply, and for the pin it asks with.
    takes: usize,
    asks: usize,
    powered: bool,
    /// Whether a board tells it of the wire beside the bus. Where none does, it reads
    /// that wire off the circuit.
    wire_told: bool,
    wire_read: Option<bool>,
    /// Whether a board of the ESP32 family has selected it.
    selected: bool,
    /// The bus as such a board makes it pin by pin, and how it last had the clock wire
    /// and the wire out.
    by_pins: kislap_avr::SpiByPins,
    clock: bool,
    out: bool,
    /// What its pin was last set to, and what it was last made to take, A.
    asked: Option<(bool, f64)>,
    taken: f64,
    /// What it is doing, as it is told ([`units::RADIO_DOES`]): by what it is for, not by
    /// what it does in this thousandth of a second.
    does: f32,
    pub place: Place,
}

/// What a radio that listens takes at a speed, A (Nordic's sheet).
fn nrf_listens(rate: u32) -> f64 {
    match rate {
        250_000 => 12.6e-3,
        2_000_000 => 13.5e-3,
        _ => 13.1e-3,
    }
}

impl RadioUnit {
    pub fn new(setup: &UnitSetup, chip: Radios) -> Option<Self> {
        let takes = *setup.devices.get(units::RADIO_TAKES)?;
        let asks = *setup.devices.get(units::RADIO_ASKS)?;
        let mut nodes = [0; 8];
        for (slot, node) in nodes.iter_mut().zip(&setup.nodes) {
            *slot = *node;
        }
        let spec = chip.spec();
        let made = if spec.lora {
            let mut modem = Sx1278::new();
            // The other output of the chip goes nowhere on this board.
            modem.rfo_wired = false;
            RadioChip::Lora(modem)
        } else {
            let mut radio = Nrf24::new();
            radio.boost = spec.boost;
            RadioChip::Nrf(radio)
        };
        let mut unit = Self {
            chip: Arc::new(Mutex::new(made)),
            kind: chip,
            spec,
            nodes,
            takes,
            asks,
            powered: false,
            wire_told: setup.wire_told,
            wire_read: None,
            selected: false,
            by_pins: kislap_avr::SpiByPins::default(),
            clock: false,
            out: false,
            asked: None,
            taken: 0.0,
            does: units::RADIO_OFF,
            place: Place::default(),
        };
        unit.set(&setup.set);
        Some(unit)
    }

    /// Where it stands, from what is set on the part.
    pub fn set(&mut self, set: &[f64]) {
        let stands = units::radio_set(set);
        self.place = Place {
            metres: stands.metres,
            across: stands.across,
            high: stands.high,
            gain: self.spec.gain,
            exponent: units::RADIO_PLACES[stands.place].1,
        };
    }

    /// Whether it is on these three wires of a bus.
    pub fn on_bus(&self, sck: usize, mosi: usize, miso: usize) -> bool {
        self.nodes[units::RADIO_SCK] == sck && self.nodes[units::RADIO_MOSI] == mosi && self.nodes[units::RADIO_MISO] == miso
    }

    pub fn is_selected(&self) -> bool {
        self.selected
    }

    /// A board of the ESP32 family has changed what one of its pins drives, and the
    /// solver's node of that pin is this one: its select wire, or the wire beside it.
    pub fn pin_told(&mut self, node: usize, level: Option<bool>, seconds: f64) {
        let Ok(mut chip) = self.chip.lock() else {
            return;
        };
        if node == self.nodes[units::RADIO_SELECT] {
            let selected = level == Some(false);
            if selected != self.selected {
                self.selected = selected;
                if selected {
                    chip.radio().select(seconds);
                    self.by_pins.begin(&mut *chip, self.clock, seconds);
                } else {
                    chip.radio().release(seconds);
                    self.by_pins.end();
                }
            }
        }
        // Its clock and its data-in, where a sketch makes the bus pin by pin.
        if node == self.nodes[units::RADIO_SCK] || node == self.nodes[units::RADIO_MOSI] {
            if node == self.nodes[units::RADIO_SCK] {
                self.clock = level == Some(true);
            } else {
                self.out = level == Some(true);
            }
            if self.selected {
                self.by_pins.clocked(&mut *chip, self.clock, self.out, seconds);
            }
        }
        if node == self.nodes[units::RADIO_WIRE] {
            self.wire_told = true;
            chip.radio().wire(0, level, seconds);
        }
    }

    /// What a pin of a board reads, where the solver's node of that pin is its data-out
    /// and a sketch makes the bus pin by pin: the bit that stands there. Nothing when it
    /// is not selected.
    pub fn pin_reads(&self, node: usize) -> Option<bool> {
        self.by_pins.back().filter(|_| node == self.nodes[units::RADIO_MISO])
    }

    /// What it takes from its supply in what it is doing, A.
    fn draws(&self, chip: &RadioChip) -> f64 {
        match chip {
            RadioChip::Nrf(radio) => match radio.mode() {
                Mode::Off => 0.0,
                Mode::Sleep => radios::NRF_SLEEPS,
                Mode::Standby => radios::NRF_STANDS,
                Mode::Ready => radios::NRF_READY,
                Mode::Listening => nrf_listens(radio.rate()) + self.spec.listens_more,
                // An amplifier takes the less the less it is asked for.
                Mode::Sending => radios::NRF_SENDS[radio.power_step()] + self.spec.sends_more * (0.3 + 0.7 * radio.power_step() as f64 / 3.0),
            },
            RadioChip::Lora(modem) => match modem.mode() {
                Mode::Off => 0.0,
                Mode::Sleep => radios::LORA_SLEEPS,
                Mode::Standby => radios::LORA_STANDS,
                Mode::Ready => 5.8e-3,
                Mode::Listening => radios::LORA_LISTENS,
                Mode::Sending if modem.boosted() => radios::lora_sends(modem.power_dbm()),
                Mode::Sending => 29e-3,
            },
        }
    }

    /// Looks at the circuit after a step of the solver: whether it has its supply, the
    /// wire no board tells it of, the pin it asks with, and what it takes.
    pub fn watch(&mut self, sim: &mut Simulator) -> Option<f64> {
        let now = sim.time();
        let ground = sim.node_voltage(self.nodes[units::RADIO_GND]);
        let supply = sim.node_voltage(self.nodes[units::RADIO_VCC]) - ground;
        let Ok(mut chip) = self.chip.lock() else {
            return None;
        };
        // It starts at the least its sheet gives, and lets go a little below that.
        let powered = supply >= if self.powered { self.spec.least - 0.15 } else { self.spec.least };
        if powered != self.powered {
            self.powered = powered;
            chip.radio().power(powered, now);
            self.wire_read = None;
            self.selected = false;
            self.by_pins.end();
            self.asked = None;
        }
        if powered && !self.wire_told {
            let volts = sim.node_voltage(self.nodes[units::RADIO_WIRE]) - ground;
            let level = if volts > 0.7 * supply {
                Some(true)
            } else if volts < 0.3 * supply {
                Some(false)
            } else {
                self.wire_read
            };
            if level != self.wire_read {
                self.wire_read = level;
                chip.radio().wire(0, level, now);
            }
        }
        // Its pin follows its supply when it is high.
        let high = chip.seen().irq();
        if self.asked.is_none_or(|(was, at)| was != high || (high && (at - supply).abs() > 0.05)) {
            self.asked = Some((high, supply));
            let _ = sim.update_device(
                self.asks,
                DeviceKind::VoltageSource {
                    wave: Waveform::Dc(if high { supply.max(0.0) } else { 0.0 }),
                    series_ohms: 100.0,
                },
            );
        }
        // What it takes, as a resistor that takes that at the supply it has now. It is
        // set anew when either has moved by a fiftieth.
        let amps = self.draws(&chip);
        let ohms = if amps > 0.0 && supply > 0.1 { (supply / amps).min(units::RADIO_OFF_OHMS) } else { units::RADIO_OFF_OHMS };
        if (ohms - self.taken).abs() > 0.02 * self.taken {
            self.taken = ohms;
            let _ = sim.update_device(self.takes, DeviceKind::Resistor { ohms });
        }
        // What it is doing is told by what it is for. One that sends is between two
        // packets most of the time and listens for an answer after each; one that listens
        // answers; and a modem stands by between whatever it does: each is told as what
        // it was last seen to do, so that its line does not change with every packet.
        self.does = match (&*chip, chip.seen().mode()) {
            (_, Mode::Off) => units::RADIO_OFF,
            (_, Mode::Sleep) => units::RADIO_SLEEPS,
            (RadioChip::Nrf(nrf), Mode::Standby) if nrf.listens() => units::RADIO_STANDS_BY,
            (RadioChip::Nrf(nrf), _) if nrf.listens() => units::RADIO_LISTENS,
            (RadioChip::Nrf(_), _) => units::RADIO_SENDS,
            (RadioChip::Lora(_), Mode::Listening) => units::RADIO_LISTENS,
            (RadioChip::Lora(_), Mode::Sending) => units::RADIO_SENDS,
            (RadioChip::Lora(_), _) if self.does == units::RADIO_LISTENS || self.does == units::RADIO_SENDS => self.does,
            (RadioChip::Lora(_), _) => units::RADIO_STANDS_BY,
        };
        chip.seen().due().filter(|due| *due > now)
    }

    pub fn shown(&self) -> Shown {
        let mut shown = [0.0; 8];
        let Ok(chip) = self.chip.lock() else {
            return shown;
        };
        let radio = chip.seen();
        shown[units::RADIO_DOES] = self.does;
        shown[units::RADIO_MEGAHERTZ] = match &*chip {
            RadioChip::Nrf(nrf) => (nrf.hertz() / 1e6) as f32,
            RadioChip::Lora(modem) => (modem.hertz() / 1e6) as f32,
        };
        let tally = radio.tally();
        shown[units::RADIO_SENT] = tally.sent as f32;
        shown[units::RADIO_AGAIN] = tally.resent as f32;
        shown[units::RADIO_LOST] = tally.failed as f32;
        shown[units::RADIO_TAKEN] = tally.received as f32;
        let heard = radio.last_heard();
        shown[units::RADIO_STRENGTH] = heard.map_or(0.0, |(dbm, _)| dbm as f32);
        shown[units::RADIO_HEARD] = heard_code(heard.map(|(_, heard)| heard));
        shown
    }

    /// Everything its panel shows of it.
    pub fn view(&self) -> Option<RadioView> {
        let chip = self.chip.lock().ok()?;
        let radio = chip.seen();
        let detail = match &*chip {
            RadioChip::Nrf(nrf) => {
                let (wait, tries) = nrf.retries();
                Detail::Nrf {
                    channel: nrf.channel(),
                    rate: nrf.rate(),
                    sends_to: nrf.sends_to(),
                    pipes: (0..6).filter_map(|pipe| nrf.pipe(pipe).map(|address| (pipe as u8, address))).collect(),
                    wait,
                    tries,
                    observed: nrf.observed(),
                    waiting: nrf.waiting(),
                    check: nrf.crc_bytes(),
                    air: nrf.air_time(32),
                    listens: nrf.listens(),
                }
            }
            RadioChip::Lora(modem) => {
                let (above, strength) = modem.last_packet();
                Detail::Lora {
                    is_lora: modem.is_lora(),
                    spreading: modem.spreading(),
                    width: modem.bandwidth(),
                    coding: modem.coding(),
                    preamble: modem.preamble(),
                    sync: modem.sync_word(),
                    checks: modem.checks(),
                    boosted: modem.boosted(),
                    air: modem.air_time(),
                    above,
                    strength,
                }
            }
        };
        let (hertz, dbm, least) = match &*chip {
            RadioChip::Nrf(nrf) => (nrf.hertz(), nrf.power_dbm(), nrf.sensitivity()),
            RadioChip::Lora(modem) => (modem.hertz(), modem.power_dbm(), modem.sensitivity()),
        };
        Some(RadioView {
            kind: self.kind,
            mode: radio.mode(),
            hertz,
            dbm,
            least,
            tally: radio.tally(),
            heard: radio.last_heard(),
            place: self.place,
            amps: self.draws(&chip),
            detail,
        })
    }
}

/// What the panel of a radio shows of it.
#[derive(Clone, Debug, PartialEq)]
pub struct RadioView {
    pub kind: Radios,
    pub mode: Mode,
    /// Where in the band it is, Hz; what leaves its board when it sends, dBm; and how
    /// weak a signal it still reads, dBm.
    pub hertz: f64,
    pub dbm: f64,
    pub least: f64,
    pub tally: Tally,
    pub heard: Option<(f64, Heard)>,
    pub place: Place,
    /// What it takes from its supply just now, A.
    pub amps: f64,
    pub detail: Detail,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Detail {
    Nrf {
        channel: u8,
        rate: u32,
        sends_to: Vec<u8>,
        pipes: Vec<(u8, Vec<u8>)>,
        /// How long it waits for an answer, s, and how often it sends again.
        wait: f64,
        tries: u8,
        /// How often the last packet was sent again, and how many were given up.
        observed: (u8, u8),
        /// How many payloads wait to be sent, and to be read.
        waiting: (usize, usize),
        check: u8,
        /// How long a packet of 32 bytes is in the air, s.
        air: f64,
        listens: bool,
    },
    Lora {
        is_lora: bool,
        spreading: u8,
        width: f64,
        coding: u8,
        preamble: u16,
        sync: u8,
        checks: bool,
        boosted: bool,
        /// How long the packet it last made up is in the air, s.
        air: f64,
        /// What the last packet it took was read at: dB over the noise, and dBm.
        above: f64,
        strength: f64,
    },
}

impl RadioView {
    /// How far it is heard by one like itself that stands as it does, m.
    pub fn reach(&self) -> f64 {
        self.reaches().0
    }

    /// That, and whether it is the curve of the earth that stops it there and not the
    /// place it stands in.
    pub fn reaches(&self) -> (f64, bool) {
        radios::reaches(self.dbm, self.least, self.hertz, &self.place, &self.place)
    }

    /// How far it would be heard if the place alone took from it, m.
    pub fn reach_of_the_place(&self) -> f64 {
        radios::reach_of_the_place(self.dbm, self.least, self.hertz, &self.place, &self.place)
    }
}

/// What became of the last packet that passed a radio, as a number among what a unit
/// shows of itself: nought is nothing yet.
pub fn heard_code(heard: Option<Heard>) -> f32 {
    match heard {
        None => 0.0,
        Some(Heard::Taken(_)) => 1.0,
        Some(Heard::Answer) => 2.0,
        Some(Heard::Again) => 3.0,
        Some(Heard::Asleep) => 4.0,
        Some(Heard::Busy) => 5.0,
        Some(Heard::Foreign) => 6.0,
        Some(Heard::Channel) => 7.0,
        Some(Heard::Rate) => 8.0,
        Some(Heard::Spread) => 9.0,
        Some(Heard::Width) => 10.0,
        Some(Heard::Sync) => 11.0,
        Some(Heard::Turned) => 12.0,
        Some(Heard::Header) => 13.0,
        Some(Heard::Shape) => 14.0,
        Some(Heard::Address) => 15.0,
        Some(Heard::Length) => 16.0,
        Some(Heard::Weak) => 17.0,
        Some(Heard::Full) => 18.0,
        Some(Heard::Late) => 19.0,
        Some(Heard::Collision) => 20.0,
    }
}

/// The same in words, as a sentence that follows what the radio is doing: with a space
/// before it, and empty when nothing has passed yet. `dbm` is how strong the packet was
/// at this radio.
pub fn heard_says(code: f32, dbm: f64) -> String {
    let at = format!("{dbm:.0} dBm");
    let says = match code.round() as i32 {
        1 => format!("The last packet came in at {at}."),
        2 => format!("The answer to its last packet came back at {at}."),
        3 => format!("The last packet, at {at}, was one it had already: the answer to it had been lost on its way back."),
        4 => format!("A packet passed at {at} while it was not listening."),
        5 => "A packet came while it was sending itself.".to_owned(),
        7 => format!("A packet passed at {at} on another frequency."),
        8 => format!("A packet passed at {at}, sent at another speed than this one is set to."),
        9 => format!("A packet passed at {at} with another spreading factor than this one listens for."),
        10 => format!("A packet passed at {at} in another bandwidth than this one is set to."),
        11 => format!("A packet passed at {at} with another sync word: it is of another network."),
        12 => format!("A packet passed at {at} with its chirps the other way up."),
        13 => format!("A packet passed at {at} with a header where this one expects none, or without one."),
        14 => format!("A packet passed at {at} that is made otherwise: another length of address or of check."),
        15 => format!("A packet passed at {at} for another address."),
        16 => format!("A packet passed at {at} that is not as long as this one expects."),
        17 => format!("A packet passed at {at}: weaker than it can read."),
        18 => "A packet came and found its buffer full: the sketch does not read it out fast enough.".to_owned(),
        19 => "The answer came after it had stopped waiting: its wait is too short for this speed.".to_owned(),
        20 => format!("A packet passed at {at} with another lying over it: two sent at once."),
        _ => return String::new(),
    };
    format!(" {says}")
}

/// Lets the air of the circuit go on to `now`: what its radios have begun to send is on
/// its way, and what has ended by now is given to the others. Returns when it next has
/// something to give.
pub fn pass(air: &mut Air, units: &mut [Unit], now: f64) -> Option<f64> {
    let mut held = Vec::new();
    let mut places = Vec::new();
    for unit in units.iter() {
        if let Unit::Radio(radio) = unit {
            if let Ok(chip) = radio.chip.lock() {
                held.push(chip);
                places.push(radio.place);
            }
        }
    }
    if held.is_empty() {
        return None;
    }
    let mut radios: Vec<(&mut dyn Radio, Place)> = held.iter_mut().zip(places).map(|(chip, place)| (chip.radio(), place)).collect();
    air.pass(&mut radios, now)
}
