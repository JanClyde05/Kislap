//! Radios that a sketch speaks to over the four-wire bus, each by its registers: the
//! nRF24L01+ of Nordic Semiconductor (2.4 GHz, packets of up to 32 bytes that are answered
//! by themselves) and the SX1278 of Semtech (LoRa at 433 MHz: chirps that are read far
//! below the noise). And the air between them.
//!
//! A chip here is what its sheet says a sketch can see of it: the registers and what
//! writing them does, the buffers, the pin that asks for attention, how long a packet is in
//! the air, and how strong a signal has to be for it to be read. It is not the radio as
//! silicon. A packet is in the air from one moment to another, as strong as its sender
//! made it less what the way took, and it arrives whole or not at all: there are no bits
//! that are wrong, no fading from one moment to the next, no frequency that is a little
//! off. The radios stand on one smooth ground, each with its antenna so high above it,
//! and the way between two of them is the straight one: the place takes from a signal, and
//! behind the horizon the curve of the earth does. No hill is in it (see [`Place`]).
//!
//! What was read for it: Nordic Semiconductor, *nRF24L01+ Single Chip 2.4GHz Transceiver,
//! Product Specification v1.0*; Semtech, *SX1276/77/78/79 datasheet, rev. 7* and
//! *AN1200.13, LoRa Modem Designer's Guide*; and the libraries a sketch uses them with,
//! which are what a chip here has to satisfy: RF24 1.6.2, NRFLite 3.1.2 and LoRa 0.8.0.

use std::collections::VecDeque;

/// The speed of light, m/s.
pub const LIGHT: f64 = 299_792_458.0;

/// What a radio has put into the air: from when to when, where in the band and how wide,
/// how strongly at the pin of the chip, and the packet.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub starts: f64,
    pub ends: f64,
    /// The carrier, Hz, and how wide the signal is around it, Hz.
    pub hertz: f64,
    pub wide: f64,
    /// Its power as it leaves the chip, dBm.
    pub dbm: f64,
    pub packet: Packet,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Packet {
    /// As an nRF24L01+ sends it.
    Shock(Shock),
    /// As a LoRa modem sends it.
    Lora(Chirps),
}

/// A packet of an nRF24L01+: its speed in bits a second, the address it is for (the lowest
/// byte first, as the registers hold it), how many bytes of check it carries, whether it
/// has the nine bits that make it one that can be answered, its number among four, whether
/// it asks not to be answered, whether it says its own length, whether it is an answer,
/// and what it carries.
#[derive(Clone, Debug, PartialEq)]
pub struct Shock {
    pub rate: u32,
    pub address: Vec<u8>,
    pub crc: u8,
    pub enhanced: bool,
    pub pid: u8,
    pub no_ack: bool,
    pub dynamic: bool,
    pub ack: bool,
    pub payload: Vec<u8>,
}

/// A packet of a LoRa modem: its spreading factor (6 to 12), its bandwidth in Hz, its
/// coding rate (1 to 4, for 4/5 to 4/8), its sync word, how many symbols of preamble,
/// whether it has no header, whether it carries a check, whether its chirps are turned
/// over, whether it is set for long symbols, and what it carries.
#[derive(Clone, Debug, PartialEq)]
pub struct Chirps {
    pub sf: u8,
    pub bw: f64,
    pub cr: u8,
    pub sync: u8,
    pub preamble: u16,
    pub implicit: bool,
    pub crc: bool,
    pub inverted: bool,
    pub slow: bool,
    pub payload: Vec<u8>,
}

/// What became of a packet that passed a radio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard {
    /// Taken into its buffer. For an nRF24L01+, on this pipe.
    Taken(u8),
    /// The answer it was waiting for.
    Answer,
    /// One it had already, sent again because its answer was lost: answered again, and
    /// not kept twice.
    Again,
    /// It was not listening: asleep, sending, or not yet in its receive mode when the
    /// packet began.
    Asleep,
    /// It was sending just then.
    Busy,
    /// Not a signal of its kind.
    Foreign,
    /// On another frequency.
    Channel,
    /// At another speed (nRF24L01+).
    Rate,
    /// With another spreading factor, another bandwidth, another sync word (LoRa).
    Spread,
    Width,
    Sync,
    /// With its chirps the other way up, or with a header where none is expected.
    Turned,
    Header,
    /// Made otherwise: another length of address, of check, another kind of packet.
    Shape,
    /// For another address.
    Address,
    /// Not as long as this pipe expects.
    Length,
    /// Weaker than it can read.
    Weak,
    /// Its buffer was full.
    Full,
    /// An answer that came after it had stopped waiting.
    Late,
    /// Another signal lay over it.
    Collision,
}

/// What a radio is doing, as its supply feels it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// No supply.
    Off,
    /// Powered down: it keeps its registers and does nothing else.
    Sleep,
    /// Its oscillator runs.
    Standby,
    /// Ready to send at once, with nothing to send.
    Ready,
    Listening,
    Sending,
}

/// What a radio has done since it was switched on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// Packets sent and, where they are answered, answered.
    pub sent: u32,
    /// Packets sent again because no answer came.
    pub resent: u32,
    /// Packets given up.
    pub failed: u32,
    pub received: u32,
}

/// Everything a radio on the four-wire bus is to whoever wires it up and to the air.
pub trait Radio {
    /// Its supply comes or goes. One that comes back finds the chip as new.
    fn power(&mut self, on: bool, seconds: f64);
    /// Its select wire goes low: a message begins.
    fn select(&mut self, seconds: f64);
    /// A byte to it, and the byte it gives back.
    fn exchange(&mut self, out: u8, seconds: f64) -> u8;
    /// Its select wire goes high.
    fn release(&mut self, seconds: f64);
    /// Another of its wires changes: number 0 is the enable of an nRF24L01+ and the reset
    /// of an SX1278. `None` is a wire nobody drives.
    fn wire(&mut self, wire: u8, level: Option<bool>, seconds: f64);
    /// What it has begun to send by `seconds` and has not handed over yet. What it is
    /// about to send stays with it until its first bit: until then it can still be taken
    /// back.
    fn take_sent(&mut self, seconds: f64) -> Vec<Frame>;
    /// A packet has passed its antenna, whole, as strong as `dbm` there. `clear` is
    /// whether nothing else lay over it. Says what became of it.
    fn hear(&mut self, frame: &Frame, dbm: f64, clear: bool) -> Heard;
    /// Everything that could have reached it by `seconds` has: what it waited for and has
    /// not heard did not come.
    fn settle(&mut self, seconds: f64);
    /// What is in the air around it just now: each signal's frequency and its strength here.
    fn around(&mut self, signals: &[(f64, f64)]);
    /// When it next does something by itself, if it will.
    fn due(&self) -> Option<f64>;
    /// The level of the pin with which it asks for attention.
    fn irq(&self) -> bool;
    fn mode(&self) -> Mode;
    fn tally(&self) -> Tally;
    /// The last packet that passed it, how strong it was here, and what became of it.
    fn last_heard(&self) -> Option<(f64, Heard)>;
}

// ---------------------------------------------------------------------------------------
// The nRF24L01+.

const CONFIG: usize = 0x00;
const EN_AA: usize = 0x01;
const EN_RXADDR: usize = 0x02;
const SETUP_AW: usize = 0x03;
const SETUP_RETR: usize = 0x04;
const RF_CH: usize = 0x05;
const RF_SETUP: usize = 0x06;
const STATUS: usize = 0x07;
const OBSERVE_TX: usize = 0x08;
const RPD: usize = 0x09;
const RX_ADDR_P0: usize = 0x0A;
const RX_ADDR_P1: usize = 0x0B;
const TX_ADDR: usize = 0x10;
const RX_PW_P0: usize = 0x11;
const FIFO_STATUS: usize = 0x17;
const DYNPD: usize = 0x1C;
const FEATURE: usize = 0x1D;

const PRIM_RX: u8 = 0x01;
const PWR_UP: u8 = 0x02;
const CRCO: u8 = 0x04;
const EN_CRC: u8 = 0x08;
const MAX_RT: u8 = 0x10;
const TX_DS: u8 = 0x20;
const RX_DR: u8 = 0x40;

/// From powered down to standby, with a crystal, s; and from standby to sending or
/// listening, s.
pub const NRF_WAKES: f64 = 1.5e-3;
pub const NRF_SETTLES: f64 = 130e-6;
/// What it draws, A: powered down, in standby, ready to send with nothing to send,
/// listening at 2 Mbit/s, and sending at each of its four powers.
pub const NRF_SLEEPS: f64 = 0.9e-6;
pub const NRF_STANDS: f64 = 26e-6;
pub const NRF_READY: f64 = 320e-6;
pub const NRF_LISTENS: f64 = 13.5e-3;
pub const NRF_SENDS: [f64; 4] = [7.0e-3, 7.5e-3, 9.0e-3, 11.3e-3];
/// The four powers it sends with, dBm.
pub const NRF_POWERS: [f64; 4] = [-18.0, -12.0, -6.0, 0.0];

/// How weak a signal an nRF24L01+ still reads at a speed, dBm.
pub fn nrf_sensitivity(rate: u32) -> f64 {
    match rate {
        250_000 => -94.0,
        2_000_000 => -82.0,
        _ => -85.0,
    }
}

/// A payload that waits to be sent: its bytes, its number among four, whether it was
/// written as one that is not to be answered, and the pipe whose answer it rides on when
/// it is such a one.
#[derive(Clone, Debug)]
struct Queued {
    bytes: Vec<u8>,
    pid: u8,
    no_ack: bool,
    pipe: Option<u8>,
}

/// A packet on its way out: from when to when, until when an answer may come when one is
/// waited for, how often it has been sent again, and whether it is itself an answer.
#[derive(Clone, Copy, Debug)]
struct Sending {
    starts: f64,
    ends: f64,
    until: Option<f64>,
    tries: u8,
    ack: bool,
}

/// An nRF24L01+.
#[derive(Clone, Debug)]
pub struct Nrf24 {
    powered: bool,
    /// The registers of one byte, by their addresses.
    reg: [u8; 0x1E],
    rx_addr: [[u8; 5]; 2],
    tx_addr: [u8; 5],
    /// The three flags of the status register.
    flags: u8,
    tx: VecDeque<Queued>,
    rx: VecDeque<(u8, Vec<u8>)>,
    selected: bool,
    command: Option<u8>,
    count: usize,
    buffer: Vec<u8>,
    ce: bool,
    /// Its enable wire has gone high since it last looked for something to send.
    pulsed: bool,
    now: f64,
    up_since: f64,
    listening: Option<f64>,
    sending: Option<Sending>,
    pid: u8,
    /// The number and a check of the last packet taken on each pipe.
    last: [Option<(u8, u32)>; 6],
    out: Vec<Frame>,
    reuse: bool,
    plos: u8,
    arc: u8,
    strongest: f64,
    /// What stands between the chip and its antenna on the board it is on: so many dB
    /// more when it sends, and so many dB weaker a signal that it still reads.
    pub boost: (f64, f64),
    pub tally: Tally,
    pub last_heard: Option<(f64, Heard)>,
}

impl Default for Nrf24 {
    fn default() -> Self {
        Self::new()
    }
}

impl Nrf24 {
    /// The chip as it is when its supply comes.
    pub fn new() -> Self {
        let mut reg = [0u8; 0x1E];
        reg[CONFIG] = 0x08;
        reg[EN_AA] = 0x3F;
        reg[EN_RXADDR] = 0x03;
        reg[SETUP_AW] = 0x03;
        reg[SETUP_RETR] = 0x03;
        reg[RF_CH] = 0x02;
        reg[RF_SETUP] = 0x0E;
        reg[0x0C..=0x0F].copy_from_slice(&[0xC3, 0xC4, 0xC5, 0xC6]);
        Self {
            powered: false,
            reg,
            rx_addr: [[0xE7; 5], [0xC2; 5]],
            tx_addr: [0xE7; 5],
            flags: 0,
            tx: VecDeque::new(),
            rx: VecDeque::new(),
            selected: false,
            command: None,
            count: 0,
            buffer: Vec::new(),
            ce: false,
            pulsed: false,
            now: 0.0,
            up_since: 0.0,
            listening: None,
            sending: None,
            pid: 0,
            last: [None; 6],
            out: Vec::new(),
            reuse: false,
            plos: 0,
            arc: 0,
            strongest: -200.0,
            boost: (0.0, 0.0),
            tally: Tally::default(),
            last_heard: None,
        }
    }

    /// The channel it is on, 0 to 125, and that as a frequency.
    pub fn channel(&self) -> u8 {
        self.reg[RF_CH]
    }

    pub fn hertz(&self) -> f64 {
        2.4e9 + 1e6 * f64::from(self.reg[RF_CH])
    }

    /// Bits a second.
    pub fn rate(&self) -> u32 {
        if self.reg[RF_SETUP] & 0x20 != 0 {
            250_000
        } else if self.reg[RF_SETUP] & 0x08 != 0 {
            2_000_000
        } else {
            1_000_000
        }
    }

    /// Which of its four powers it is set to.
    pub fn power_step(&self) -> usize {
        usize::from(self.reg[RF_SETUP] >> 1 & 3)
    }

    /// What leaves the board it is on when it sends, dBm.
    pub fn power_dbm(&self) -> f64 {
        NRF_POWERS[self.power_step()] + self.boost.0
    }

    /// How weak a signal it still reads, dBm.
    pub fn sensitivity(&self) -> f64 {
        nrf_sensitivity(self.rate()) - self.boost.1
    }

    /// How many bytes its addresses have.
    pub fn address_bytes(&self) -> usize {
        match self.reg[SETUP_AW] & 3 {
            1 => 3,
            2 => 4,
            _ => 5,
        }
    }

    /// The address it sends to, the lowest byte first.
    pub fn sends_to(&self) -> Vec<u8> {
        self.tx_addr[..self.address_bytes()].to_vec()
    }

    /// The address of a pipe it listens on, when that pipe is open.
    pub fn pipe(&self, pipe: usize) -> Option<Vec<u8>> {
        if pipe > 5 || self.reg[EN_RXADDR] & 1 << pipe == 0 {
            return None;
        }
        let bytes = self.address_bytes();
        let mut address = self.rx_addr[pipe.min(1)][..bytes].to_vec();
        if pipe > 1 {
            address[0] = self.reg[RX_ADDR_P0 + pipe];
        }
        Some(address)
    }

    /// How long it waits for an answer, s, and how often it sends again without one.
    pub fn retries(&self) -> (f64, u8) {
        (250e-6 * f64::from((self.reg[SETUP_RETR] >> 4) + 1), self.reg[SETUP_RETR] & 0x0F)
    }

    /// How often the packet it last sent was sent again, and how many were given up since
    /// the channel was set.
    pub fn observed(&self) -> (u8, u8) {
        (self.arc, self.plos)
    }

    /// Bytes of check to a packet.
    pub fn crc_bytes(&self) -> u8 {
        if self.reg[CONFIG] & EN_CRC == 0 && self.reg[EN_AA] == 0 {
            0
        } else if self.reg[CONFIG] & CRCO != 0 {
            2
        } else {
            1
        }
    }

    /// Whether its packets are of the kind that can be answered: they are, unless both
    /// the answering and the sending again are switched off altogether.
    fn enhanced(&self) -> bool {
        !(self.reg[EN_AA] == 0 && self.reg[SETUP_RETR] & 0x0F == 0)
    }

    fn dynamic(&self, pipe: usize) -> bool {
        self.reg[FEATURE] & 0x04 != 0 && self.reg[DYNPD] & 1 << pipe != 0
    }

    /// How long a packet with so many bytes is in the air, s: a byte of preamble, the
    /// address, nine bits where it can be answered, what it carries, and its check.
    pub fn air_time(&self, bytes: usize) -> f64 {
        let bits = 8 + 8 * self.address_bytes() + if self.enhanced() { 9 } else { 0 } + 8 * bytes + 8 * usize::from(self.crc_bytes());
        bits as f64 / f64::from(self.rate())
    }

    /// Whether it is set to be the one that listens, and not the one that sends.
    pub fn listens(&self) -> bool {
        self.reg[CONFIG] & PRIM_RX != 0
    }

    /// How many payloads wait to be sent, and how many to be read.
    pub fn waiting(&self) -> (usize, usize) {
        (self.tx.len(), self.rx.len())
    }

    fn status(&self) -> u8 {
        let pipe = self.rx.front().map_or(7, |(pipe, _)| *pipe);
        self.flags | pipe << 1 | u8::from(self.tx.len() >= 3)
    }

    fn fifo_status(&self) -> u8 {
        u8::from(self.reuse) << 6 | u8::from(self.tx.len() >= 3) << 5 | u8::from(self.tx.is_empty()) << 4 | u8::from(self.rx.len() >= 3) << 1 | u8::from(self.rx.is_empty())
    }

    fn read(&self, register: usize, at: usize) -> u8 {
        match register {
            STATUS => self.status(),
            OBSERVE_TX => self.plos << 4 | self.arc,
            RPD => u8::from(self.listening.is_some() && self.strongest > -64.0),
            RX_ADDR_P0 | RX_ADDR_P1 => self.rx_addr[register - RX_ADDR_P0].get(at).copied().unwrap_or(0),
            TX_ADDR => self.tx_addr.get(at).copied().unwrap_or(0),
            FIFO_STATUS => self.fifo_status(),
            0x00..=0x1D => self.reg[register],
            _ => 0,
        }
    }

    fn write(&mut self, register: usize, at: usize, value: u8, seconds: f64) {
        match register {
            RX_ADDR_P0 | RX_ADDR_P1 => {
                if let Some(byte) = self.rx_addr[register - RX_ADDR_P0].get_mut(at) {
                    *byte = value;
                }
            }
            TX_ADDR => {
                if let Some(byte) = self.tx_addr.get_mut(at) {
                    *byte = value;
                }
            }
            _ if at > 0 => {}
            CONFIG => {
                let was = self.reg[CONFIG];
                self.reg[CONFIG] = value & 0x7F;
                if value & PWR_UP != 0 && was & PWR_UP == 0 {
                    self.up_since = seconds;
                }
                self.mode_changed(seconds);
            }
            EN_AA | EN_RXADDR | DYNPD => self.reg[register] = value & 0x3F,
            SETUP_AW => self.reg[register] = value & 0x03,
            SETUP_RETR => self.reg[register] = value,
            RF_CH | RF_SETUP => {
                let next = if register == RF_CH { value & 0x7F } else { value & 0xBF };
                let was = std::mem::replace(&mut self.reg[register], next);
                if register == RF_CH {
                    self.plos = 0;
                }
                // It listens somewhere else from now on, where that is another place.
                if was != next && self.listening.is_some() {
                    self.listening = Some(seconds + NRF_SETTLES);
                }
            }
            STATUS => {
                self.flags &= !(value & 0x70);
                self.try_send(seconds);
            }
            0x0C..=0x0F => self.reg[register] = value,
            0x11..=0x16 => self.reg[register] = value & 0x3F,
            FEATURE => self.reg[register] = value & 0x07,
            _ => {}
        }
    }

    /// Whether it listens follows from its registers and its enable wire; and so does
    /// whether it may send.
    fn mode_changed(&mut self, seconds: f64) {
        let listens = self.powered && self.reg[CONFIG] & PWR_UP != 0 && self.reg[CONFIG] & PRIM_RX != 0 && self.ce;
        match (listens, self.listening) {
            (true, None) => self.listening = Some(seconds.max(self.up_since + NRF_WAKES) + NRF_SETTLES),
            (false, Some(_)) => self.listening = None,
            _ => {}
        }
        self.try_send(seconds);
    }

    /// Begins to send the payload at the head of the queue, if everything allows it.
    fn try_send(&mut self, seconds: f64) {
        if !self.powered || self.sending.is_some() {
            return;
        }
        let config = self.reg[CONFIG];
        if config & PWR_UP == 0 || config & PRIM_RX != 0 || self.flags & MAX_RT != 0 {
            return;
        }
        if !(self.ce || self.pulsed) {
            return;
        }
        self.pulsed = false;
        if self.tx.front().is_none() {
            return;
        }
        self.arc = 0;
        self.transmit(seconds.max(self.up_since + NRF_WAKES) + NRF_SETTLES, 0);
    }

    fn transmit(&mut self, starts: f64, tries: u8) {
        let Some(queued) = self.tx.front().cloned() else {
            return;
        };
        let enhanced = self.enhanced();
        let no_ack = queued.no_ack && self.reg[FEATURE] & 0x01 != 0;
        let waits = enhanced && !no_ack && self.reg[EN_AA] & 0x01 != 0;
        let ends = starts + self.air_time(queued.bytes.len());
        self.out.push(Frame {
            starts,
            ends,
            hertz: self.hertz(),
            wide: if self.rate() == 2_000_000 { 2e6 } else { 1e6 },
            dbm: self.power_dbm(),
            packet: Packet::Shock(Shock {
                rate: self.rate(),
                address: self.sends_to(),
                crc: self.crc_bytes(),
                enhanced,
                pid: queued.pid,
                no_ack,
                dynamic: self.dynamic(0),
                ack: false,
                payload: queued.bytes,
            }),
        });
        self.sending = Some(Sending {
            starts,
            ends,
            until: waits.then(|| ends + self.retries().0),
            tries,
            ack: false,
        });
    }

    /// A packet is out and, where that is asked, answered: its flag goes up, it leaves
    /// the queue, and the next one follows while the enable wire is high.
    fn sent_one(&mut self, at: f64) {
        self.flags |= TX_DS;
        self.tally.sent += 1;
        if !self.reuse {
            self.tx.pop_front();
        }
        self.sending = None;
        self.try_send(at);
    }

    /// What happens by itself as time passes: a packet that nobody is to answer is out
    /// when its last bit is, and an answer is out then too.
    fn advance(&mut self, seconds: f64) {
        self.now = self.now.max(seconds);
        // A queue of packets that are not answered empties itself one after another.
        for _ in 0..4 {
            match self.sending {
                Some(sending) if sending.until.is_none() && seconds >= sending.ends => {
                    if sending.ack {
                        self.sending = None;
                    } else {
                        self.sent_one(sending.ends);
                    }
                }
                _ => break,
            }
        }
    }

    fn note(&mut self, dbm: f64, heard: Heard) -> Heard {
        self.last_heard = Some((dbm, heard));
        heard
    }
}

/// A check of a packet that is good enough to tell one from the next.
fn check_of(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811C_9DC5u32, |sum, byte| (sum ^ u32::from(*byte)).wrapping_mul(0x0100_0193))
}

impl Radio for Nrf24 {
    fn power(&mut self, on: bool, seconds: f64) {
        if on == self.powered {
            return;
        }
        let (boost, tally) = (self.boost, self.tally);
        *self = Self::new();
        self.boost = boost;
        self.tally = if on { Tally::default() } else { tally };
        self.powered = on;
        self.now = seconds;
        self.up_since = seconds;
    }

    fn select(&mut self, seconds: f64) {
        self.advance(seconds);
        self.selected = self.powered;
        self.command = None;
        self.count = 0;
        self.buffer.clear();
    }

    fn exchange(&mut self, out: u8, seconds: f64) -> u8 {
        if !self.powered || !self.selected {
            return 0;
        }
        self.advance(seconds);
        let Some(command) = self.command else {
            // The first byte is the command, and what comes back with it is the status.
            let status = self.status();
            self.command = Some(out);
            match out {
                0xE1 => {
                    self.tx.clear();
                    self.reuse = false;
                    // What it was about to send, and has not begun, is not sent: when it
                    // has settled it finds its queue empty. A library that takes the flag
                    // of a packet it gave up down and then empties the queue, with the
                    // enable wire still high, does this.
                    if let Some(sending) = self.sending.filter(|sending| !sending.ack && sending.starts > seconds) {
                        self.out.retain(|frame| frame.starts != sending.starts);
                        self.sending = None;
                    }
                }
                0xE2 => self.rx.clear(),
                0xE3 => self.reuse = !self.tx.is_empty(),
                _ => {}
            }
            return status;
        };
        let at = self.count;
        self.count += 1;
        match command {
            0x00..=0x1F => self.read(usize::from(command & 0x1F), at),
            0x20..=0x3F => {
                self.write(usize::from(command & 0x1F), at, out, seconds);
                0
            }
            // How long the payload at the head of the queue is.
            0x60 => self.rx.front().filter(|_| at == 0).map_or(0, |(_, bytes)| bytes.len() as u8),
            0x61 => {
                if at == 0 {
                    self.buffer = self.rx.front().map(|(_, bytes)| bytes.clone()).unwrap_or_default();
                }
                self.buffer.get(at).copied().unwrap_or(0)
            }
            0xA0 | 0xB0 | 0xA8..=0xAD => {
                if self.buffer.len() < 32 {
                    self.buffer.push(out);
                }
                0
            }
            _ => 0,
        }
    }

    fn release(&mut self, seconds: f64) {
        if !self.selected {
            return;
        }
        self.selected = false;
        let (command, count) = (self.command.take(), self.count);
        match command {
            // A payload that has been read is gone from the queue.
            Some(0x61) if count > 0 => {
                self.rx.pop_front();
            }
            Some(command @ (0xA0 | 0xB0 | 0xA8..=0xAD)) if !self.buffer.is_empty() && self.tx.len() < 3 => {
                self.pid = (self.pid + 1) & 3;
                self.reuse = false;
                self.tx.push_back(Queued {
                    bytes: std::mem::take(&mut self.buffer),
                    pid: self.pid,
                    no_ack: command == 0xB0,
                    pipe: (command & 0xF8 == 0xA8).then_some(command & 0x07),
                });
                self.try_send(seconds);
            }
            _ => {}
        }
        self.buffer.clear();
    }

    fn wire(&mut self, wire: u8, level: Option<bool>, seconds: f64) {
        if wire != 0 {
            return;
        }
        self.advance(seconds);
        // An enable wire that nobody drives is taken as low.
        let high = level == Some(true);
        if high && !self.ce {
            self.pulsed = true;
        }
        self.ce = high;
        self.mode_changed(seconds);
    }

    fn take_sent(&mut self, seconds: f64) -> Vec<Frame> {
        let (begun, later) = std::mem::take(&mut self.out).into_iter().partition(|frame| frame.starts <= seconds);
        self.out = later;
        begun
    }

    fn hear(&mut self, frame: &Frame, dbm: f64, clear: bool) -> Heard {
        let Packet::Shock(shock) = &frame.packet else {
            return Heard::Foreign;
        };
        if !self.powered || self.reg[CONFIG] & PWR_UP == 0 {
            return Heard::Asleep;
        }
        if (frame.hertz - self.hertz()).abs() > 0.5e6 {
            return self.note(dbm, Heard::Channel);
        }
        if shock.rate != self.rate() {
            return self.note(dbm, Heard::Rate);
        }
        // What it sends itself drowns whatever comes in meanwhile. Where that is the
        // answer to what it sent before, the answer came too late: it has begun again.
        let answers = shock.ack && shock.address == self.sends_to();
        if self.sending.is_some_and(|sending| frame.starts < sending.ends && sending.starts < frame.ends) {
            return self.note(dbm, if answers { Heard::Late } else { Heard::Busy });
        }
        // One that waits for an answer listens for nothing else.
        if let Some(Sending { ends, until: Some(until), .. }) = self.sending {
            let mine = shock.ack && shock.address == self.sends_to() && self.pipe(0).is_some_and(|own| own == shock.address) && frame.starts >= ends;
            if !mine {
                return self.note(dbm, Heard::Address);
            }
            if dbm < self.sensitivity() {
                return self.note(dbm, Heard::Weak);
            }
            if !clear {
                return self.note(dbm, Heard::Collision);
            }
            if frame.ends > until + 1e-9 {
                return self.note(dbm, Heard::Late);
            }
            if !shock.payload.is_empty() && self.rx.len() < 3 {
                self.rx.push_back((0, shock.payload.clone()));
                self.flags |= RX_DR;
                self.tally.received += 1;
            }
            self.sent_one(frame.ends);
            return self.note(dbm, Heard::Answer);
        }
        // An answer is for whoever waits for it: for one that has given up it is late, and
        // to anybody else it is nothing.
        if shock.ack {
            return if answers { self.note(dbm, Heard::Late) } else { Heard::Address };
        }
        let Some(since) = self.listening else {
            return Heard::Asleep;
        };
        if since > frame.starts {
            return self.note(dbm, Heard::Asleep);
        }
        if shock.enhanced != self.enhanced() || shock.crc != self.crc_bytes() || shock.address.len() != self.address_bytes() {
            return self.note(dbm, Heard::Shape);
        }
        let Some(pipe) = (0..6).find(|pipe| self.pipe(*pipe).is_some_and(|own| own == shock.address)) else {
            return self.note(dbm, Heard::Address);
        };
        if dbm < self.sensitivity() {
            return self.note(dbm, Heard::Weak);
        }
        if !clear {
            return self.note(dbm, Heard::Collision);
        }
        // A pipe that takes any length takes only what says its length; one of a set
        // length takes that length and no other.
        let fits = if self.dynamic(pipe) { shock.dynamic } else { shock.payload.len() == usize::from(self.reg[RX_PW_P0 + pipe]) && !shock.payload.is_empty() };
        if !fits {
            return self.note(dbm, Heard::Length);
        }
        let mark = (shock.pid, check_of(&shock.payload));
        let again = shock.enhanced && self.last[pipe] == Some(mark);
        if !again {
            if self.rx.len() >= 3 {
                return self.note(dbm, Heard::Full);
            }
            self.rx.push_back((pipe as u8, shock.payload.clone()));
            self.flags |= RX_DR;
            self.tally.received += 1;
            self.last[pipe] = Some(mark);
        }
        // The answer, with what was laid ready to ride on it for this pipe.
        if shock.enhanced && !shock.no_ack && self.reg[EN_AA] & 1 << pipe != 0 {
            let mut carries = Vec::new();
            if self.reg[FEATURE] & 0x02 != 0 && self.dynamic(pipe) {
                if let Some(place) = self.tx.iter().position(|queued| queued.pipe == Some(pipe as u8)) {
                    carries = self.tx.remove(place).map(|queued| queued.bytes).unwrap_or_default();
                    self.flags |= TX_DS;
                }
            }
            let starts = frame.ends + NRF_SETTLES;
            let ends = starts + self.air_time(carries.len());
            self.out.push(Frame {
                starts,
                ends,
                hertz: self.hertz(),
                wide: frame.wide,
                dbm: self.power_dbm(),
                packet: Packet::Shock(Shock {
                    rate: self.rate(),
                    address: shock.address.clone(),
                    crc: self.crc_bytes(),
                    enhanced: true,
                    pid: shock.pid,
                    no_ack: true,
                    dynamic: self.dynamic(pipe),
                    ack: true,
                    payload: carries,
                }),
            });
            self.sending = Some(Sending {
                starts,
                ends,
                until: None,
                tries: 0,
                ack: true,
            });
        }
        self.note(dbm, if again { Heard::Again } else { Heard::Taken(pipe as u8) })
    }

    fn settle(&mut self, seconds: f64) {
        self.advance(seconds);
        let Some(Sending { until: Some(until), tries, .. }) = self.sending else {
            return;
        };
        if seconds < until {
            return;
        }
        // No answer came. It is sent again, as often as it is set to, and then given up:
        // it stays in the queue, and nothing more goes out until that is seen to.
        self.sending = None;
        if self.tx.is_empty() {
            // The queue was emptied while it waited: there is nothing to send again.
            return;
        }
        if tries < self.retries().1 {
            self.arc = tries + 1;
            self.tally.resent += 1;
            self.transmit(until, tries + 1);
        } else {
            self.flags |= MAX_RT;
            self.plos = (self.plos + 1).min(15);
            self.tally.failed += 1;
        }
    }

    fn around(&mut self, signals: &[(f64, f64)]) {
        let here = self.hertz();
        self.strongest = signals.iter().filter(|(hertz, _)| (hertz - here).abs() <= 1e6).map(|(_, dbm)| *dbm).fold(-200.0, f64::max);
    }

    fn due(&self) -> Option<f64> {
        self.sending.map(|sending| sending.until.unwrap_or(sending.ends))
    }

    /// Its interrupt pin rests high, and goes low while a flag that is not masked is up.
    fn irq(&self) -> bool {
        self.powered && self.flags & !self.reg[CONFIG] & 0x70 == 0
    }

    fn mode(&self) -> Mode {
        if !self.powered {
            Mode::Off
        } else if self.reg[CONFIG] & PWR_UP == 0 {
            Mode::Sleep
        } else if let Some(sending) = self.sending {
            // Between its packet and the answer it listens.
            if sending.until.is_some() && self.now > sending.ends {
                Mode::Listening
            } else {
                Mode::Sending
            }
        } else if self.listening.is_some() {
            Mode::Listening
        } else if self.ce && self.reg[CONFIG] & PRIM_RX == 0 {
            Mode::Ready
        } else {
            Mode::Standby
        }
    }

    fn tally(&self) -> Tally {
        self.tally
    }

    fn last_heard(&self) -> Option<(f64, Heard)> {
        self.last_heard
    }
}

// ---------------------------------------------------------------------------------------
// The SX1278.

const R_FIFO: usize = 0x00;
const R_OP_MODE: usize = 0x01;
const R_FRF: usize = 0x06;
const R_PA_CONFIG: usize = 0x09;
const R_FIFO_PTR: usize = 0x0D;
const R_TX_BASE: usize = 0x0E;
const R_RX_BASE: usize = 0x0F;
const R_RX_CURRENT: usize = 0x10;
const R_IRQ_MASK: usize = 0x11;
const R_IRQ_FLAGS: usize = 0x12;
const R_RX_BYTES: usize = 0x13;
const R_PKT_SNR: usize = 0x19;
const R_PKT_RSSI: usize = 0x1A;
const R_RSSI: usize = 0x1B;
const R_MODEM_1: usize = 0x1D;
const R_MODEM_2: usize = 0x1E;
const R_PREAMBLE: usize = 0x20;
const R_PAYLOAD_LENGTH: usize = 0x22;
const R_RX_BYTE_ADDR: usize = 0x25;
const R_MODEM_3: usize = 0x26;
const R_WIDEBAND: usize = 0x2C;
const R_INVERT: usize = 0x33;
const R_SYNC: usize = 0x39;
const R_DIO_1: usize = 0x40;
const R_VERSION: usize = 0x42;
const R_PA_DAC: usize = 0x4D;

const IRQ_CAD_DETECTED: u8 = 0x01;
const IRQ_CAD_DONE: u8 = 0x04;
const IRQ_TX_DONE: u8 = 0x08;
const IRQ_VALID_HEADER: u8 = 0x10;
const IRQ_CRC_ERROR: u8 = 0x20;
const IRQ_RX_DONE: u8 = 0x40;

/// The bandwidths a LoRa modem can be set to, Hz, in the order of its register.
pub const LORA_WIDTHS: [f64; 10] = [7.8e3, 10.4e3, 15.6e3, 20.8e3, 31.25e3, 41.7e3, 62.5e3, 125e3, 250e3, 500e3];
/// What its receiver adds to the noise, dB.
pub const LORA_NOISE_FIGURE: f64 = 6.0;
/// What it draws, A: asleep, in standby, and listening.
pub const LORA_SLEEPS: f64 = 0.2e-6;
pub const LORA_STANDS: f64 = 1.6e-3;
pub const LORA_LISTENS: f64 = 11.5e-3;
/// What its output that is not the boosted one loses on a board that does not wire it
/// to the antenna, dB.
pub const RFO_UNWIRED: f64 = 60.0;

/// The noise in a bandwidth, at the input of the modem, dBm.
pub fn lora_floor(bw: f64) -> f64 {
    -174.0 + 10.0 * bw.log10() + LORA_NOISE_FIGURE
}

/// How far below (or above) the noise a signal of a spreading factor is still read, dB.
pub fn lora_needs(sf: u8) -> f64 {
    match sf {
        0..=6 => -5.0,
        7 => -7.5,
        8 => -10.0,
        9 => -12.5,
        10 => -15.0,
        11 => -17.5,
        _ => -20.0,
    }
}

/// How weak a signal a LoRa modem still reads, dBm.
pub fn lora_sensitivity(sf: u8, bw: f64) -> f64 {
    lora_floor(bw) + lora_needs(sf)
}

/// How long one symbol lasts, s.
pub fn lora_symbol(sf: u8, bw: f64) -> f64 {
    f64::from(1u32 << sf.clamp(6, 12)) / bw
}

/// How long a packet is in the air, s (Semtech, AN1200.13).
pub fn lora_air_time(chirps: &Chirps) -> f64 {
    let symbol = lora_symbol(chirps.sf, chirps.bw);
    let sf = f64::from(chirps.sf.clamp(6, 12));
    let bits = 8.0 * chirps.payload.len() as f64 - 4.0 * sf + 28.0 + if chirps.crc { 16.0 } else { 0.0 } - if chirps.implicit { 20.0 } else { 0.0 };
    let each = 4.0 * (sf - if chirps.slow { 2.0 } else { 0.0 });
    let symbols = 8.0 + ((bits / each).ceil() * f64::from(chirps.cr.clamp(1, 4) + 4)).max(0.0);
    (f64::from(chirps.preamble) + 4.25 + symbols) * symbol
}

/// What a LoRa modem takes while it sends at a power on its boosted output, A. The
/// sheet gives 87 mA at 17 dBm and 120 mA at 20 dBm; below that it is a straight line to
/// 45 mA at 2 dBm, which the sheet does not give.
pub fn lora_sends(dbm: f64) -> f64 {
    if dbm > 17.0 {
        1e-3 * (87.0 + (dbm - 17.0) * 11.0)
    } else {
        1e-3 * (45.0 + (dbm.max(2.0) - 2.0) * 2.8)
    }
}

/// An SX1278, in its LoRa mode. As the other kind of modem it keeps its registers and
/// does nothing.
#[derive(Clone, Debug)]
pub struct Sx1278 {
    powered: bool,
    /// Its reset pin is held low.
    held: bool,
    reg: [u8; 0x80],
    fifo: [u8; 256],
    selected: bool,
    address: Option<u8>,
    now: f64,
    sending: Option<(f64, f64)>,
    listening: Option<f64>,
    sensing: Option<(f64, f64)>,
    /// Where in its buffer the next packet that comes in is put.
    rx_at: u8,
    out: Vec<Frame>,
    signals: Vec<(f64, f64)>,
    seed: u32,
    /// Whether the output that is not the boosted one reaches the antenna on this board.
    pub rfo_wired: bool,
    pub tally: Tally,
    pub last_heard: Option<(f64, Heard)>,
}

impl Default for Sx1278 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sx1278 {
    /// The chip as it is when its supply comes, or after its reset pin was low.
    pub fn new() -> Self {
        let mut reg = [0u8; 0x80];
        for (address, value) in [
            (R_OP_MODE, 0x09),
            (R_FRF, 0x6C),
            (R_FRF + 1, 0x80),
            (R_PA_CONFIG, 0x4F),
            (0x0A, 0x09),
            (0x0B, 0x2B),
            (0x0C, 0x20),
            (R_TX_BASE, 0x80),
            (R_MODEM_1, 0x72),
            (R_MODEM_2, 0x70),
            (0x1F, 0x64),
            (R_PREAMBLE + 1, 0x08),
            (R_PAYLOAD_LENGTH, 0x01),
            (0x23, 0xFF),
            (0x31, 0xC3),
            (R_INVERT, 0x27),
            (0x37, 0x0A),
            (R_SYNC, 0x12),
            (0x3B, 0x1D),
            (R_VERSION, 0x12),
            (R_PA_DAC, 0x84),
        ] {
            reg[address] = value;
        }
        Self {
            powered: false,
            held: false,
            reg,
            fifo: [0; 256],
            selected: false,
            address: None,
            now: 0.0,
            sending: None,
            listening: None,
            sensing: None,
            rx_at: 0,
            out: Vec::new(),
            signals: Vec::new(),
            seed: 0x2F6E_2B1D,
            rfo_wired: true,
            tally: Tally::default(),
            last_heard: None,
        }
    }

    /// Whether it is set to be a LoRa modem.
    pub fn is_lora(&self) -> bool {
        self.reg[R_OP_MODE] & 0x80 != 0
    }

    /// The frequency it is set to, Hz: its three bytes times 32 MHz over two to the 19.
    pub fn hertz(&self) -> f64 {
        let frf = u32::from(self.reg[R_FRF]) << 16 | u32::from(self.reg[R_FRF + 1]) << 8 | u32::from(self.reg[R_FRF + 2]);
        f64::from(frf) * 32e6 / f64::from(1u32 << 19)
    }

    pub fn spreading(&self) -> u8 {
        (self.reg[R_MODEM_2] >> 4).clamp(6, 12)
    }

    pub fn bandwidth(&self) -> f64 {
        LORA_WIDTHS[usize::from(self.reg[R_MODEM_1] >> 4).min(9)]
    }

    /// Its coding rate, 1 to 4: four bits are sent as five to eight.
    pub fn coding(&self) -> u8 {
        (self.reg[R_MODEM_1] >> 1 & 7).clamp(1, 4)
    }

    pub fn implicit(&self) -> bool {
        self.reg[R_MODEM_1] & 1 != 0
    }

    pub fn checks(&self) -> bool {
        self.reg[R_MODEM_2] & 0x04 != 0
    }

    pub fn preamble(&self) -> u16 {
        u16::from(self.reg[R_PREAMBLE]) << 8 | u16::from(self.reg[R_PREAMBLE + 1])
    }

    pub fn sync_word(&self) -> u8 {
        self.reg[R_SYNC]
    }

    /// What leaves the chip when it sends, dBm.
    pub fn power_dbm(&self) -> f64 {
        let config = self.reg[R_PA_CONFIG];
        let step = f64::from(config & 0x0F);
        if config & 0x80 != 0 {
            // The boosted output: 2 to 17 dBm, and three more with its high power set.
            step + if self.reg[R_PA_DAC] & 0x07 == 0x07 { 5.0 } else { 2.0 }
        } else {
            let most = 10.8 + 0.6 * f64::from(config >> 4 & 7);
            most - (15.0 - step) - if self.rfo_wired { 0.0 } else { RFO_UNWIRED }
        }
    }

    /// Whether it is set to send through its boosted output.
    pub fn boosted(&self) -> bool {
        self.reg[R_PA_CONFIG] & 0x80 != 0
    }

    pub fn sensitivity(&self) -> f64 {
        lora_sensitivity(self.spreading(), self.bandwidth())
    }

    /// The packet it would send with what is in its registers, and so how long that is
    /// in the air.
    pub fn chirps(&self, payload: Vec<u8>) -> Chirps {
        Chirps {
            sf: self.spreading(),
            bw: self.bandwidth(),
            cr: self.coding(),
            sync: self.reg[R_SYNC],
            preamble: self.preamble(),
            implicit: self.implicit(),
            crc: self.checks(),
            // The bit for what it sends is the other way up from the bit for what it hears.
            inverted: self.reg[R_INVERT] & 0x01 == 0,
            slow: self.reg[R_MODEM_3] & 0x08 != 0,
            payload,
        }
    }

    /// How long the packet it last made up, or is making up, is in the air, s.
    pub fn air_time(&self) -> f64 {
        lora_air_time(&self.chirps(vec![0; usize::from(self.reg[R_PAYLOAD_LENGTH])]))
    }

    /// What the last packet it took was read at: its signal over the noise, dB, and its
    /// strength as the usual sum makes it from the register, dBm.
    pub fn last_packet(&self) -> (f64, f64) {
        (f64::from(self.reg[R_PKT_SNR] as i8) / 4.0, f64::from(self.reg[R_PKT_RSSI]) - self.offset())
    }

    fn offset(&self) -> f64 {
        if self.hertz() < 525e6 {
            164.0
        } else {
            157.0
        }
    }

    fn mode_bits(&self) -> u8 {
        self.reg[R_OP_MODE] & 0x07
    }

    fn raise(&mut self, flags: u8) {
        self.reg[R_IRQ_FLAGS] |= flags & !self.reg[R_IRQ_MASK];
    }

    fn stand_by(&mut self) {
        self.reg[R_OP_MODE] = self.reg[R_OP_MODE] & 0xF8 | 0x01;
        self.listening = None;
    }

    /// A mode is written: it begins to send, to listen, or to look for a signal.
    fn enter(&mut self, seconds: f64) {
        self.listening = None;
        self.sensing = None;
        if !self.is_lora() {
            return;
        }
        match self.mode_bits() {
            3 if self.sending.is_none() => {
                let (base, length) = (self.reg[R_TX_BASE], usize::from(self.reg[R_PAYLOAD_LENGTH]));
                let payload = (0..length).map(|at| self.fifo[usize::from(base.wrapping_add(at as u8))]).collect();
                let chirps = self.chirps(payload);
                let ends = seconds + lora_air_time(&chirps);
                self.out.push(Frame {
                    starts: seconds,
                    ends,
                    hertz: self.hertz(),
                    wide: chirps.bw,
                    dbm: self.power_dbm(),
                    packet: Packet::Lora(chirps),
                });
                self.sending = Some((seconds, ends));
            }
            5 | 6 => {
                self.listening = Some(seconds);
                self.rx_at = self.reg[R_RX_BASE];
            }
            7 => {
                // It looks for a preamble for a little under two symbols.
                let long = (f64::from(1u32 << self.spreading()) + 32.0) / self.bandwidth();
                self.sensing = Some((seconds, seconds + long));
            }
            _ => {}
        }
    }

    fn read(&mut self, register: usize) -> u8 {
        match register {
            R_FIFO => {
                let at = self.reg[R_FIFO_PTR];
                self.reg[R_FIFO_PTR] = at.wrapping_add(1);
                self.fifo[usize::from(at)]
            }
            R_RSSI => {
                // What is in its band just now, or its own noise.
                let here = self.hertz();
                let wide = self.bandwidth();
                let floor = lora_floor(wide);
                let milliwatts: f64 = self.signals.iter().filter(|(hertz, _)| (hertz - here).abs() <= wide).map(|(_, dbm)| 10f64.powf(dbm / 10.0)).sum::<f64>() + 10f64.powf(floor / 10.0);
                (10.0 * milliwatts.log10() + self.offset()).round().clamp(0.0, 255.0) as u8
            }
            R_WIDEBAND => {
                self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (self.seed >> 24) as u8
            }
            R_VERSION => 0x12,
            _ => self.reg[register],
        }
    }

    fn write(&mut self, register: usize, value: u8, seconds: f64) {
        match register {
            R_FIFO => {
                let at = self.reg[R_FIFO_PTR];
                self.fifo[usize::from(at)] = value;
                self.reg[R_FIFO_PTR] = at.wrapping_add(1);
            }
            R_OP_MODE => {
                let was = self.reg[R_OP_MODE];
                let mut next = value & 0xCF;
                // Which kind of modem it is can be changed only while it sleeps.
                if was & 0x07 != 0 {
                    next = next & 0x7F | was & 0x80;
                }
                self.reg[R_OP_MODE] = next;
                self.enter(seconds);
            }
            R_IRQ_FLAGS => self.reg[R_IRQ_FLAGS] &= !value,
            // What the chip writes and a sketch only reads.
            R_RX_CURRENT | R_RX_BYTES | 0x14..=0x1C | R_RX_BYTE_ADDR | 0x28..=0x2A | R_WIDEBAND | R_VERSION => {}
            _ => {
                let was = std::mem::replace(&mut self.reg[register], value);
                // Set otherwise while it listens, it listens for something else from now.
                // What is written again as it was changes nothing: a library writes its
                // settings anew each time it looks for a packet.
                let tunes = matches!(register, 0x06..=0x08 | R_MODEM_1 | R_MODEM_2 | R_MODEM_3 | R_INVERT | R_SYNC);
                if tunes && was != value && self.listening.is_some() {
                    self.listening = Some(seconds);
                }
            }
        }
    }

    /// What happens by itself as time passes: a packet is out when its last symbol is,
    /// and a look for a signal is over when it has looked long enough.
    fn advance(&mut self, seconds: f64) {
        self.now = self.now.max(seconds);
        if let Some((_, ends)) = self.sending {
            if seconds >= ends {
                self.sending = None;
                self.tally.sent += 1;
                self.raise(IRQ_TX_DONE);
                if self.mode_bits() == 3 {
                    self.stand_by();
                }
            }
        }
        if let Some((_, until)) = self.sensing {
            if seconds >= until {
                self.sensing = None;
                let (here, wide, least) = (self.hertz(), self.bandwidth(), self.sensitivity());
                let found = self.signals.iter().any(|(hertz, dbm)| (hertz - here).abs() <= 0.25 * wide && *dbm >= least);
                self.raise(IRQ_CAD_DONE | if found { IRQ_CAD_DETECTED } else { 0 });
                self.stand_by();
            }
        }
    }

    fn note(&mut self, dbm: f64, heard: Heard) -> Heard {
        self.last_heard = Some((dbm, heard));
        heard
    }
}

impl Radio for Sx1278 {
    fn power(&mut self, on: bool, seconds: f64) {
        if on == self.powered {
            return;
        }
        let (wired, tally, held) = (self.rfo_wired, self.tally, self.held);
        *self = Self::new();
        self.rfo_wired = wired;
        self.held = held;
        self.tally = if on { Tally::default() } else { tally };
        self.powered = on;
        self.now = seconds;
    }

    fn select(&mut self, seconds: f64) {
        self.advance(seconds);
        self.selected = self.powered && !self.held;
        self.address = None;
    }

    fn exchange(&mut self, out: u8, seconds: f64) -> u8 {
        if !self.selected {
            return 0;
        }
        self.advance(seconds);
        let Some(address) = self.address else {
            self.address = Some(out);
            return 0;
        };
        let register = usize::from(address & 0x7F);
        let back = if address & 0x80 != 0 {
            self.write(register, out, seconds);
            0
        } else {
            self.read(register)
        };
        // More bytes in one message go to the registers that follow, except from the buffer.
        if register != R_FIFO {
            self.address = Some(address & 0x80 | (address & 0x7F).wrapping_add(1) & 0x7F);
        }
        back
    }

    fn release(&mut self, _seconds: f64) {
        self.selected = false;
        self.address = None;
    }

    /// Its reset pin: low, it forgets everything; with nothing on it, the chip holds it
    /// high by itself.
    fn wire(&mut self, wire: u8, level: Option<bool>, seconds: f64) {
        if wire != 0 {
            return;
        }
        let low = level == Some(false);
        if low && !self.held {
            let (powered, wired, tally) = (self.powered, self.rfo_wired, self.tally);
            *self = Self::new();
            self.powered = powered;
            self.rfo_wired = wired;
            self.tally = tally;
            self.now = seconds;
        }
        self.held = low;
    }

    fn take_sent(&mut self, seconds: f64) -> Vec<Frame> {
        let (begun, later) = std::mem::take(&mut self.out).into_iter().partition(|frame| frame.starts <= seconds);
        self.out = later;
        begun
    }

    fn hear(&mut self, frame: &Frame, dbm: f64, clear: bool) -> Heard {
        let Packet::Lora(chirps) = &frame.packet else {
            return Heard::Foreign;
        };
        if !self.powered || self.held || !self.is_lora() {
            return Heard::Asleep;
        }
        let Some(since) = self.listening else {
            return if self.sending.is_some() { self.note(dbm, Heard::Busy) } else { Heard::Asleep };
        };
        if (frame.hertz - self.hertz()).abs() > 0.25 * self.bandwidth() {
            return self.note(dbm, Heard::Channel);
        }
        if (chirps.bw - self.bandwidth()).abs() > 1.0 {
            return self.note(dbm, Heard::Width);
        }
        if chirps.sf != self.spreading() {
            return self.note(dbm, Heard::Spread);
        }
        // It has to be listening before the preamble is nearly over: four of its symbols
        // and the two that follow are what it locks on to.
        let symbol = lora_symbol(chirps.sf, chirps.bw);
        if since > frame.starts + (f64::from(chirps.preamble) - 4.0).max(0.0) * symbol {
            return self.note(dbm, Heard::Asleep);
        }
        if chirps.sync != self.reg[R_SYNC] {
            return self.note(dbm, Heard::Sync);
        }
        if chirps.inverted != (self.reg[R_INVERT] & 0x40 != 0) {
            return self.note(dbm, Heard::Turned);
        }
        if chirps.implicit != self.implicit() {
            return self.note(dbm, Heard::Header);
        }
        if chirps.slow != (self.reg[R_MODEM_3] & 0x08 != 0) {
            return self.note(dbm, Heard::Shape);
        }
        let floor = lora_floor(chirps.bw);
        let above = dbm - floor;
        if above < lora_needs(chirps.sf) {
            return self.note(dbm, Heard::Weak);
        }
        if !clear {
            return self.note(dbm, Heard::Collision);
        }
        // Without a header it is read as its own registers say it is made: where they say
        // otherwise than its sender's, what comes out fails its check.
        let mut bytes = chirps.payload.clone();
        let mut spoilt = false;
        if chirps.implicit {
            let expected = usize::from(self.reg[R_PAYLOAD_LENGTH]);
            spoilt = expected != bytes.len() || chirps.cr != self.coding() || chirps.crc != self.checks();
            bytes.resize(expected, 0);
        }
        let start = self.rx_at;
        for (at, byte) in bytes.iter().enumerate() {
            self.fifo[usize::from(start.wrapping_add(at as u8))] = *byte;
        }
        self.rx_at = start.wrapping_add(bytes.len() as u8);
        self.reg[R_RX_CURRENT] = start;
        self.reg[R_RX_BYTES] = bytes.len() as u8;
        self.reg[R_RX_BYTE_ADDR] = self.rx_at;
        // How far above the noise it was, in quarters of a dB, and its strength: below
        // the noise that register holds the noise, which is what the modem then measures.
        self.reg[R_PKT_SNR] = (above.min(12.0) * 4.0).round().clamp(-128.0, 127.0) as i8 as u8;
        let measured = if above >= 0.0 { dbm } else { dbm - above };
        self.reg[R_PKT_RSSI] = (measured + self.offset()).round().clamp(0.0, 255.0) as u8;
        self.raise(IRQ_RX_DONE | if chirps.implicit { 0 } else { IRQ_VALID_HEADER } | if spoilt && self.checks() { IRQ_CRC_ERROR } else { 0 });
        // One that listens for a single packet has had it.
        if self.mode_bits() == 6 {
            self.stand_by();
        }
        self.tally.received += 1;
        self.note(dbm, Heard::Taken(0))
    }

    fn settle(&mut self, seconds: f64) {
        self.advance(seconds);
    }

    fn around(&mut self, signals: &[(f64, f64)]) {
        self.signals.clear();
        self.signals.extend_from_slice(signals);
    }

    fn due(&self) -> Option<f64> {
        match (self.sending, self.sensing) {
            (Some((_, ends)), _) => Some(ends),
            (None, Some((_, until))) => Some(until),
            _ => None,
        }
    }

    /// Its pin DIO0: high while the flag it is set to show is up.
    fn irq(&self) -> bool {
        if !self.powered || self.held {
            return false;
        }
        let shows = match self.reg[R_DIO_1] >> 6 {
            0 => IRQ_RX_DONE,
            1 => IRQ_TX_DONE,
            2 => IRQ_CAD_DONE,
            _ => 0,
        };
        self.reg[R_IRQ_FLAGS] & shows != 0
    }

    fn mode(&self) -> Mode {
        if !self.powered || self.held {
            return Mode::Off;
        }
        if self.sending.is_some() {
            return Mode::Sending;
        }
        match self.mode_bits() {
            0 => Mode::Sleep,
            1 => Mode::Standby,
            5..=7 if self.is_lora() => Mode::Listening,
            _ => Mode::Ready,
        }
    }

    fn tally(&self) -> Tally {
        self.tally
    }

    fn last_heard(&self) -> Option<(f64, Heard)> {
        self.last_heard
    }
}

// ---------------------------------------------------------------------------------------
// The air.

/// Where a radio stands: so many metres along and to the side on a ground on which all
/// of them are, how high its antenna is above that ground, what its antenna adds, dB, and
/// how fast a signal fades with the distance where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub metres: f64,
    /// How far to the side of the line it stands, m. Two radios are as far apart as the
    /// straight way between them over the ground.
    pub across: f64,
    /// How high its antenna is above the ground, m.
    pub high: f64,
    pub gain: f64,
    /// The exponent of the way: 2 in empty space, about 2.7 near the ground out of
    /// doors, 3.5 between houses, more through walls.
    pub exponent: f64,
}

impl Default for Place {
    fn default() -> Self {
        Self {
            metres: 0.0,
            across: 0.0,
            high: USUAL_HEIGHT,
            gain: 0.0,
            exponent: 2.7,
        }
    }
}

impl Place {
    /// How far it is from another over the ground, m.
    pub fn apart(&self, other: &Place) -> f64 {
        (self.metres - other.metres).hypot(self.across - other.across)
    }
}

/// Two radios are never nearer than this, m: on one bench.
pub const NEAREST: f64 = 1.0;
/// How high an antenna is until it is put somewhere else, m: on a mast or on a roof.
pub const USUAL_HEIGHT: f64 = 10.0;
/// No antenna is lower than this, m.
pub const LOWEST: f64 = 0.5;
/// And none is higher than this, m.
pub const HIGHEST: f64 = 1000.0;
/// The radius of the earth as a radio wave finds it, m: four thirds of the 6371 km it
/// has, since the air bends a wave a little round the curve.
pub const EARTH: f64 = 4.0 / 3.0 * 6_371_000.0;
/// What the ground is taken to be made of: how many times it holds a field better than
/// empty space does, and how well it conducts, S/m. Ground that is neither wet nor dry.
pub const GROUND: (f64, f64) = (15.0, 0.01);

/// What a way takes off a signal, dB: what empty space takes over the first metre, and
/// ten times the exponent for every tenfold of the distance after it.
pub fn path_loss(metres: f64, exponent: f64, hertz: f64) -> f64 {
    20.0 * (4.0 * std::f64::consts::PI * hertz / LIGHT).log10() + 10.0 * exponent * metres.max(NEAREST).log10()
}

/// How far two antennas so high see each other over smooth ground, m: each as far as its
/// own horizon, and the two horizons touching.
pub fn sight(first: f64, second: f64) -> f64 {
    (2.0 * EARTH).sqrt() * (first.max(LOWEST).sqrt() + second.max(LOWEST).sqrt())
}

/// What the earth takes off a signal between two antennas that do not see each other, dB
/// more than empty space takes, on an earth of this `radius`, m: the first term of the
/// series, as section 3.1.1.2 of the recommendation writes it for upright antennas over
/// the ground of [`GROUND`]. In sight its sum may come out under nothing, and means
/// nothing there.
fn behind_the_curve(metres: f64, first: f64, second: f64, megahertz: f64, radius: f64) -> f64 {
    let kilometres = radius / 1000.0;
    let (holds, conducts) = GROUND;
    let lossy = 18_000.0 * conducts / megahertz;
    let level = 0.36 * (kilometres * megahertz).powf(-1.0 / 3.0) * ((holds - 1.0).powi(2) + lossy * lossy).powf(-0.25);
    let upright = level * (holds * holds + lossy * lossy).sqrt();
    let x = 2.188 * megahertz.cbrt() * kilometres.powf(-2.0 / 3.0) * (metres / 1000.0);
    let of_height = |height: f64| {
        let y = 9.575e-3 * megahertz.powf(2.0 / 3.0) * kilometres.powf(-1.0 / 3.0) * height;
        let gain = if y > 2.0 { 17.6 * (y - 1.1).sqrt() - 5.0 * (y - 1.1).log10() - 8.0 } else { 20.0 * (y + 0.1 * y.powi(3)).log10() };
        gain.max(2.0 + 20.0 * upright.log10())
    };
    let of_distance = if x >= 1.6 { 11.0 + 10.0 * x.log10() - 17.6 * x } else { -20.0 * x.log10() - 5.6488 * x.powf(1.425) };
    -(of_distance + of_height(first) + of_height(second))
}

/// What the curve of the earth takes off a signal, dB, on top of what empty space takes:
/// between antennas `first` and `second` metres above smooth ground, `metres` apart, at
/// `hertz`. It is nothing while the way clears the ground by more than 0.55 of the first
/// Fresnel zone, grows from there to the horizon, and grows fast behind it.
///
/// Recommendation ITU-R P.526-15, *Propagation by diffraction*, section 3.2: diffraction
/// over a spherical earth at any distance. No hill is in it, no house and no wood.
pub fn earth_loss(metres: f64, first: f64, second: f64, hertz: f64) -> f64 {
    let megahertz = hertz / 1e6;
    let (first, second) = (first.max(LOWEST), second.max(LOWEST));
    let metres = metres.max(NEAREST);
    if metres >= sight(first, second) {
        return behind_the_curve(metres, first, second, megahertz, EARTH).max(0.0);
    }
    // In sight. Where the wave that the ground throws back leaves the ground: so far from
    // the first antenna, and so far from the second.
    let c = (first - second) / (first + second);
    let m = metres * metres / (4.0 * EARTH * (first + second));
    let b = 2.0 * ((m + 1.0) / (3.0 * m)).sqrt() * (std::f64::consts::FRAC_PI_3 + (1.5 * c * (3.0 * m / (m + 1.0).powi(3)).sqrt()).acos() / 3.0).cos();
    let near = 0.5 * metres * (1.0 + b);
    let far = metres - near;
    // How far the straight way clears the bulge of the earth there, and how far it has to.
    let clears = ((first - near * near / (2.0 * EARTH)) * far + (second - far * far / (2.0 * EARTH)) * near) / metres;
    let wanted = 0.552 * (near * far * (LIGHT / hertz) / metres).sqrt();
    if clears > wanted {
        return 0.0;
    }
    // Between there and the horizon: a share of what an earth takes on which these two
    // antennas would stand just at each other's horizon.
    let smaller = 0.5 * (metres / (first.sqrt() + second.sqrt())).powi(2);
    let at_the_edge = behind_the_curve(metres, first, second, megahertz, smaller);
    if at_the_edge < 0.0 {
        return 0.0;
    }
    (1.0 - clears / wanted) * at_the_edge
}

/// What the whole way between two places takes off a signal, dB: the more of what the
/// place takes ([`path_loss`]; between two places that fade differently, as the mean of
/// the two) and of what empty space and the curve of the earth take ([`earth_loss`]).
pub fn way_loss(hertz: f64, from: &Place, to: &Place) -> f64 {
    let metres = from.apart(to);
    let place = path_loss(metres, 0.5 * (from.exponent + to.exponent), hertz);
    let earth = path_loss(metres, 2.0, hertz) + earth_loss(metres, from.high, to.high, hertz);
    place.max(earth)
}

/// How strong a signal is at another place, dBm.
pub fn strength(dbm: f64, hertz: f64, from: &Place, to: &Place) -> f64 {
    dbm + from.gain + to.gain - way_loss(hertz, from, to)
}

/// How far a signal would reach between two such places before it is weaker than `least`,
/// m, if the place alone took from it and the earth were flat.
pub fn reach_of_the_place(dbm: f64, least: f64, hertz: f64, from: &Place, to: &Place) -> f64 {
    let exponent = 0.5 * (from.exponent + to.exponent);
    let spare = dbm + from.gain + to.gain - least - path_loss(NEAREST, exponent, hertz);
    10f64.powf(spare / (10.0 * exponent)).max(NEAREST)
}

/// How far a signal reaches between two such places before it is weaker than `least`, m,
/// and whether it is the curve of the earth that stops it there, and not the place.
pub fn reaches(dbm: f64, least: f64, hertz: f64, from: &Place, to: &Place) -> (f64, bool) {
    let spend = dbm + from.gain + to.gain - least;
    let by_place = reach_of_the_place(dbm, least, hertz, from, to);
    let over_the_earth = |metres: f64| path_loss(metres, 2.0, hertz) + earth_loss(metres, from.high, to.high, hertz);
    if by_place <= NEAREST || over_the_earth(by_place) <= spend {
        return (by_place, false);
    }
    // The earth takes more than there is to spend before the place does. What it takes
    // never falls with the distance: the way is halved until it is found, by tenfolds.
    let (mut near, mut far) = (NEAREST, by_place);
    for _ in 0..60 {
        let middle = (near * far).sqrt();
        if over_the_earth(middle) <= spend {
            near = middle;
        } else {
            far = middle;
        }
    }
    (near, true)
}

/// How far a signal reaches between two such places before it is weaker than `least`, m.
pub fn reach(dbm: f64, least: f64, hertz: f64, from: &Place, to: &Place) -> f64 {
    reaches(dbm, least, hertz, from, to).0
}

#[derive(Clone, Debug)]
struct Flying {
    from: usize,
    frame: Frame,
}

/// What the radios of one circuit share: the packets that are on their way.
#[derive(Clone, Debug, Default)]
pub struct Air {
    flying: Vec<Flying>,
    /// What has arrived lately, kept for what it may have lain over.
    lately: Vec<Flying>,
    /// How often a packet was lost at a radio because another lay over it.
    pub collisions: u64,
}

/// A signal has to be this much stronger than another that lies over it to be read, dB.
pub const CAPTURE: f64 = 6.0;

impl Air {
    pub fn new() -> Self {
        Self::default()
    }

    /// Lets everything happen that happens in the air up to `now`: what the radios have
    /// begun to send is taken up, what has ended by now is given to every other radio,
    /// and each is told that nothing else has come. Returns when the air next has
    /// something to give, if it has.
    pub fn pass(&mut self, radios: &mut [(&mut dyn Radio, Place)], now: f64) -> Option<f64> {
        for _ in 0..64 {
            let mut busy = false;
            for (index, (radio, _)) in radios.iter_mut().enumerate() {
                for frame in radio.take_sent(now) {
                    self.flying.push(Flying { from: index, frame });
                    busy = true;
                }
            }
            // The one that ends first arrives first.
            self.flying.sort_by(|a, b| a.frame.ends.total_cmp(&b.frame.ends));
            while self.flying.first().is_some_and(|first| first.frame.ends <= now) {
                let arrived = self.flying.remove(0);
                let Some(origin) = radios.get(arrived.from).map(|(_, place)| *place) else {
                    continue;
                };
                for index in 0..radios.len() {
                    if index == arrived.from {
                        continue;
                    }
                    let here = radios[index].1;
                    let dbm = strength(arrived.frame.dbm, arrived.frame.hertz, &origin, &here);
                    // Lain over by another signal in the same part of the band that is
                    // not much weaker here, from a third radio.
                    let covered = self.flying.iter().chain(&self.lately).any(|other| {
                        other.from != arrived.from
                            && other.from != index
                            && other.frame.starts < arrived.frame.ends
                            && arrived.frame.starts < other.frame.ends
                            && (other.frame.hertz - arrived.frame.hertz).abs() < 0.5 * (other.frame.wide + arrived.frame.wide)
                            && !apart(&other.frame.packet, &arrived.frame.packet)
                            && radios.get(other.from).is_some_and(|(_, place)| strength(other.frame.dbm, other.frame.hertz, place, &here) > dbm - CAPTURE)
                    });
                    let heard = radios[index].0.hear(&arrived.frame, dbm, !covered);
                    if heard == Heard::Collision {
                        self.collisions += 1;
                    }
                }
                self.lately.push(arrived);
                busy = true;
            }
            for (radio, _) in radios.iter_mut() {
                radio.settle(now);
            }
            if !busy {
                break;
            }
        }
        self.lately.retain(|flying| flying.frame.ends > now - 10.0);
        // What each radio has around it just now.
        let mut signals = Vec::new();
        for index in 0..radios.len() {
            signals.clear();
            let here = radios[index].1;
            for flying in self.flying.iter().filter(|flying| flying.from != index && flying.frame.starts <= now) {
                if let Some((_, place)) = radios.get(flying.from) {
                    signals.push((flying.frame.hertz, strength(flying.frame.dbm, flying.frame.hertz, place, &here)));
                }
            }
            radios[index].0.around(&signals);
        }
        let mut next = self.flying.iter().map(|flying| flying.frame.ends).fold(f64::INFINITY, f64::min);
        for (radio, _) in radios.iter() {
            if let Some(time) = radio.due() {
                next = next.min(time);
            }
        }
        next.is_finite().then_some(next)
    }

    /// What is in the air just now: from which radio, and the packet.
    pub fn flying(&self) -> impl Iterator<Item = (usize, &Frame)> {
        self.flying.iter().map(|flying| (flying.from, &flying.frame))
    }
}

/// Whether two signals that lie over each other leave each other alone: chirps of one
/// spreading factor are noise to a modem that listens for another.
fn apart(a: &Packet, b: &Packet) -> bool {
    match (a, b) {
        (Packet::Lora(a), Packet::Lora(b)) => a.sf != b.sf,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One message on the bus, as a sketch sends it: what comes back for each byte.
    fn message(radio: &mut dyn Radio, seconds: f64, bytes: &[u8]) -> Vec<u8> {
        radio.select(seconds);
        let back = bytes.iter().map(|byte| radio.exchange(*byte, seconds)).collect();
        radio.release(seconds);
        back
    }

    fn set(radio: &mut dyn Radio, seconds: f64, register: u8, bytes: &[u8]) {
        let mut all = vec![0x20 | register];
        all.extend_from_slice(bytes);
        message(radio, seconds, &all);
    }

    fn get(radio: &mut dyn Radio, seconds: f64, register: u8) -> u8 {
        message(radio, seconds, &[register, 0xFF])[1]
    }

    fn status(radio: &mut dyn Radio, seconds: f64) -> u8 {
        message(radio, seconds, &[0xFF])[0]
    }

    /// Lets the air between two radios go on from one moment to another, a hundredth of
    /// a millisecond at a time.
    fn fly(air: &mut Air, a: (&mut dyn Radio, Place), b: (&mut dyn Radio, Place), from: f64, until: f64) {
        let (first, there) = a;
        let (second, here) = b;
        let mut now = from;
        while now < until {
            now = (now + 10e-6).min(until);
            air.pass(&mut [(&mut *first, there), (&mut *second, here)], now);
        }
    }

    const NODE: [u8; 5] = *b"1Node";

    /// A radio that sends to `NODE` and one that listens for it on its second pipe, set
    /// as the library RF24 sets them: 32 bytes to a packet, two bytes of check, channel 76.
    fn pair(rate: u8, retries: u8) -> (Nrf24, Nrf24) {
        let (mut sender, mut listener) = (Nrf24::new(), Nrf24::new());
        for radio in [&mut sender, &mut listener] {
            radio.power(true, 0.0);
            set(radio, 1e-3, 0x04, &[retries]);
            set(radio, 1e-3, 0x06, &[rate]);
            set(radio, 1e-3, 0x05, &[76]);
            for pipe in 0..6 {
                set(radio, 1e-3, 0x11 + pipe, &[32]);
            }
        }
        set(&mut sender, 1e-3, 0x10, &NODE);
        set(&mut sender, 1e-3, 0x0A, &NODE);
        set(&mut sender, 1e-3, 0x00, &[0x0E]);
        set(&mut listener, 1e-3, 0x0B, &NODE);
        set(&mut listener, 1e-3, 0x00, &[0x0F]);
        listener.wire(0, Some(true), 2e-3);
        (sender, listener)
    }

    fn near() -> Place {
        Place::default()
    }

    fn at(metres: f64) -> Place {
        Place { metres, ..Place::default() }
    }

    #[test]
    fn an_nrf24_answers_the_bus_as_the_chip_does() {
        let mut radio = Nrf24::new();
        // Without its supply nothing comes back.
        assert_eq!(message(&mut radio, 0.0, &[0x00, 0xFF]), [0, 0]);
        radio.power(true, 0.0);
        // The first byte of every message is its status: nothing waiting, nothing sent.
        assert_eq!(status(&mut radio, 5e-3), 0x0E);
        // As it comes: a byte of check, every pipe answering, two pipes open, addresses of
        // five bytes, 2 Mbit/s at its full power on channel 2.
        let fresh: Vec<u8> = (0..7).map(|register| get(&mut radio, 5e-3, register)).collect();
        assert_eq!(fresh, [0x08, 0x3F, 0x03, 0x03, 0x03, 0x02, 0x0E]);
        assert_eq!(message(&mut radio, 5e-3, &[0x0A, 0, 0, 0, 0, 0])[1..], [0xE7; 5]);
        assert_eq!(message(&mut radio, 5e-3, &[0x0B, 0, 0, 0, 0, 0])[1..], [0xC2; 5]);
        assert_eq!(get(&mut radio, 5e-3, 0x0F), 0xC6);
        assert_eq!(get(&mut radio, 5e-3, 0x17), 0x11);
        // What the library RF24 does to find out which chip it has: the old command that
        // unlocked the features changes nothing on this one.
        set(&mut radio, 5e-3, 0x04, &[0x5F]);
        assert_eq!(get(&mut radio, 5e-3, 0x1D), 0);
        message(&mut radio, 5e-3, &[0x50, 0x73]);
        assert_eq!(get(&mut radio, 5e-3, 0x1D), 0);
        // What it writes it reads back, with the bits that are not there left out.
        set(&mut radio, 5e-3, 0x06, &[0x27]);
        assert_eq!(get(&mut radio, 5e-3, 0x06), 0x27);
        assert_eq!((radio.rate(), radio.power_dbm()), (250_000, 0.0));
        set(&mut radio, 5e-3, 0x05, &[0xCC]);
        assert_eq!((get(&mut radio, 5e-3, 0x05), radio.hertz()), (0x4C, 2.476e9));
        set(&mut radio, 5e-3, 0x00, &[0x7C]);
        assert_eq!(get(&mut radio, 5e-3, 0x00), 0x7C);
        set(&mut radio, 5e-3, 0x00, &[0x7E]);
        assert_eq!((get(&mut radio, 5e-3, 0x00), radio.mode()), (0x7E, Mode::Standby));
        set(&mut radio, 5e-3, 0x03, &[0x01]);
        assert_eq!((get(&mut radio, 5e-3, 0x03), radio.address_bytes()), (1, 3));
        // Three payloads fill its queue, and the fourth is not taken.
        for number in 0..4u8 {
            message(&mut radio, 6e-3, &[0xA0, number, number]);
        }
        assert_eq!((radio.waiting().0, status(&mut radio, 6e-3) & 1, get(&mut radio, 6e-3, 0x17)), (3, 1, 0x21));
        message(&mut radio, 6e-3, &[0xE1]);
        assert_eq!((radio.waiting().0, get(&mut radio, 6e-3, 0x17)), (0, 0x11));
        // Its supply gone and back, it is as new.
        radio.power(false, 7e-3);
        radio.power(true, 8e-3);
        assert_eq!((get(&mut radio, 9e-3, 0x00), get(&mut radio, 9e-3, 0x05)), (0x08, 0x02));
    }

    #[test]
    fn a_packet_is_sent_answered_and_read() {
        let (mut sender, mut listener) = pair(0x06, 0x5F);
        let mut air = Air::new();
        let mut packet = vec![0xA0];
        packet.extend((1..=32).map(|byte| byte as u8));
        message(&mut sender, 10e-3, &packet);
        assert_eq!(sender.mode(), Mode::Standby, "nothing goes out before its enable wire is raised");
        sender.wire(0, Some(true), 10e-3);
        assert_eq!(sender.mode(), Mode::Sending);
        // 130 µs to settle, 329 bits at a million a second, 130 µs before the answer, and
        // the 73 bits of that: it is known to have arrived 662 µs after the wire went up.
        fly(&mut air, (&mut sender, near()), (&mut listener, near()), 10e-3, 10.65e-3);
        assert_eq!(status(&mut sender, 10.65e-3) & 0x70, 0, "the answer is still on its way");
        assert_eq!(sender.mode(), Mode::Listening);
        fly(&mut air, (&mut sender, near()), (&mut listener, near()), 10.65e-3, 10.68e-3);
        assert_eq!(status(&mut sender, 10.68e-3), 0x2E);
        assert_eq!((sender.observed(), sender.tally.sent, sender.waiting().0), ((0, 0), 1, 0));
        assert!(!sender.irq() && !listener.irq(), "each asks for attention");
        // The listener has it on its second pipe, whole.
        assert_eq!(status(&mut listener, 11e-3), 0x42);
        assert_eq!(listener.last_heard.map(|(_, heard)| heard), Some(Heard::Taken(1)));
        let mut read = vec![0x61];
        read.extend([0xFF; 32]);
        assert_eq!(message(&mut listener, 11e-3, &read)[1..], packet[1..]);
        assert_eq!(get(&mut listener, 11e-3, 0x17) & 1, 1, "read, it is gone from the queue");
        // Its flag stays up until it is taken down, and the pin with it.
        assert_eq!(status(&mut listener, 11e-3), 0x4E);
        set(&mut listener, 11e-3, 0x07, &[0x40]);
        assert!(listener.irq());
        // A flag that is masked does not move the pin.
        set(&mut sender, 11e-3, 0x00, &[0x7E]);
        assert!(sender.irq());
    }

    #[test]
    fn with_nobody_there_it_sends_again_as_often_as_it_is_set_to_and_gives_up() {
        // Half a millisecond between two tries, and three more tries.
        let (mut sender, mut listener) = pair(0x06, 0x13);
        listener.power(false, 3e-3);
        let mut air = Air::new();
        let mut packet = vec![0xA0];
        packet.extend([7u8; 32]);
        message(&mut sender, 10e-3, &packet);
        sender.wire(0, Some(true), 10e-3);
        // 130 µs to settle, then four times 329 µs in the air with half a millisecond
        // after each: it gives up 3446 µs after the wire went up.
        fly(&mut air, (&mut sender, near()), (&mut listener, near()), 10e-3, 13.43e-3);
        assert_eq!((status(&mut sender, 13.43e-3) & 0x70, sender.tally.resent), (0, 3));
        fly(&mut air, (&mut sender, near()), (&mut listener, near()), 13.43e-3, 13.46e-3);
        assert_eq!(status(&mut sender, 13.46e-3) & 0x70, 0x10);
        assert_eq!((sender.observed(), sender.tally.failed, sender.waiting().0), ((3, 1), 1, 1));
        // Nothing more goes out until the flag is taken down; then the same packet does.
        fly(&mut air, (&mut sender, near()), (&mut listener, near()), 13.46e-3, 20e-3);
        assert_eq!(sender.tally.resent, 3);
        listener.power(true, 20e-3);
        set(&mut listener, 20e-3, 0x0B, &NODE);
        set(&mut listener, 20e-3, 0x06, &[0x06]);
        set(&mut listener, 20e-3, 0x05, &[76]);
        set(&mut listener, 20e-3, 0x12, &[32]);
        set(&mut listener, 20e-3, 0x00, &[0x0F]);
        listener.wire(0, Some(true), 20e-3);
        set(&mut sender, 25e-3, 0x07, &[0x10]);
        fly(&mut air, (&mut sender, near()), (&mut listener, near()), 25e-3, 27e-3);
        assert_eq!((status(&mut sender, 27e-3) & 0x70, sender.tally.sent, listener.tally.received), (0x20, 1, 1));
        // Setting the channel empties the count of what was given up.
        set(&mut sender, 27e-3, 0x05, &[76]);
        assert_eq!(sender.observed().1, 0);
    }

    /// The library NRFLite, when a packet was given up: it takes the flag down, which
    /// lets the chip begin the same packet again, and empties the queue a few hundred
    /// thousandths of a second later, before the chip has settled. Nothing more goes out.
    /// A queue that is emptied after the first bit does not stop what is in the air.
    #[test]
    fn what_is_taken_out_of_the_queue_before_its_first_bit_is_not_sent() {
        let (mut sender, mut listener) = pair(0x06, 0x13);
        listener.power(false, 3e-3);
        let mut air = Air::new();
        let mut packet = vec![0xA0];
        packet.extend([7u8; 32]);
        message(&mut sender, 10e-3, &packet);
        sender.wire(0, Some(true), 10e-3);
        fly(&mut air, (&mut sender, near()), (&mut listener, near()), 10e-3, 14e-3);
        assert_eq!((status(&mut sender, 14e-3) & 0x70, sender.tally.resent, sender.tally.failed), (0x10, 3, 1));
        // The flag down, and the queue emptied 40 µs after it.
        set(&mut sender, 14e-3, 0x07, &[0x10]);
        assert_eq!(sender.mode(), Mode::Sending, "it has begun to settle for the same packet");
        message(&mut sender, 14.04e-3, &[0xE1]);
        fly(&mut air, (&mut sender, near()), (&mut listener, near()), 14.04e-3, 20e-3);
        assert_eq!(air.flying().count(), 0);
        assert_eq!((sender.tally.resent, sender.tally.failed, sender.waiting().0, status(&mut sender, 20e-3) & 0x70), (3, 1, 0, 0));
        assert_ne!(sender.mode(), Mode::Sending);
        // A packet that is already in the air when the queue is emptied goes on, is not
        // answered, and is not sent again: there is nothing left to send.
        message(&mut sender, 20e-3, &packet);
        fly(&mut air, (&mut sender, near()), (&mut listener, near()), 20e-3, 20.2e-3);
        assert_eq!(air.flying().count(), 1);
        message(&mut sender, 20.2e-3, &[0xE1]);
        fly(&mut air, (&mut sender, near()), (&mut listener, near()), 20.2e-3, 30e-3);
        assert_eq!((sender.tally.resent, sender.tally.failed, sender.tally.sent, status(&mut sender, 30e-3) & 0x70), (3, 1, 0, 0));
    }

    /// What the curve of the earth takes, worked a second time away from this file, in
    /// Python, from the text of the recommendation: the frequency in Hz, the two heights
    /// and the distance in m, and the dB.
    const EARTH_TAKES: [(f64, f64, f64, f64, f64); 36] = [
        (4.330e+08, 2.0, 2.0, 300.0, 11.156),
        (4.330e+08, 2.0, 2.0, 1000.0, 20.866),
        (4.330e+08, 2.0, 2.0, 3000.0, 30.566),
        (4.330e+08, 2.0, 2.0, 10000.0, 43.778),
        (4.330e+08, 2.0, 2.0, 30000.0, 59.584),
        (4.330e+08, 2.0, 2.0, 100000.0, 103.774),
        (4.330e+08, 10.0, 10.0, 300.0, 0.000),
        (4.330e+08, 10.0, 10.0, 1000.0, 0.000),
        (4.330e+08, 10.0, 10.0, 3000.0, 4.076),
        (4.330e+08, 10.0, 10.0, 10000.0, 14.932),
        (4.330e+08, 10.0, 10.0, 30000.0, 31.505),
        (4.330e+08, 10.0, 10.0, 100000.0, 75.695),
        (4.330e+08, 1.5, 30.0, 300.0, 0.000),
        (4.330e+08, 1.5, 30.0, 1000.0, 1.445),
        (4.330e+08, 1.5, 30.0, 3000.0, 11.005),
        (4.330e+08, 1.5, 30.0, 10000.0, 22.287),
        (4.330e+08, 1.5, 30.0, 30000.0, 38.018),
        (4.330e+08, 1.5, 30.0, 100000.0, 82.208),
        (2.440e+09, 2.0, 2.0, 300.0, 0.000),
        (2.440e+09, 2.0, 2.0, 1000.0, 7.108),
        (2.440e+09, 2.0, 2.0, 3000.0, 16.309),
        (2.440e+09, 2.0, 2.0, 10000.0, 30.557),
        (2.440e+09, 2.0, 2.0, 30000.0, 53.810),
        (2.440e+09, 2.0, 2.0, 100000.0, 135.750),
        (2.440e+09, 10.0, 10.0, 300.0, 0.000),
        (2.440e+09, 10.0, 10.0, 1000.0, 0.000),
        (2.440e+09, 10.0, 10.0, 3000.0, 0.000),
        (2.440e+09, 10.0, 10.0, 10000.0, 2.054),
        (2.440e+09, 10.0, 10.0, 30000.0, 24.688),
        (2.440e+09, 10.0, 10.0, 100000.0, 106.628),
        (2.440e+09, 1.5, 30.0, 300.0, 0.000),
        (2.440e+09, 1.5, 30.0, 1000.0, 0.000),
        (2.440e+09, 1.5, 30.0, 3000.0, 0.000),
        (2.440e+09, 1.5, 30.0, 10000.0, 7.831),
        (2.440e+09, 1.5, 30.0, 30000.0, 28.564),
        (2.440e+09, 1.5, 30.0, 100000.0, 110.503),
    ];

    #[test]
    fn the_curve_of_the_earth_takes_what_the_recommendation_says() {
        for (hertz, first, second, metres, takes) in EARTH_TAKES {
            let found = earth_loss(metres, first, second, hertz);
            assert!((found - takes).abs() < 0.01, "{hertz} Hz, {first} m and {second} m up, {metres} m apart: {found} dB, and {takes} dB by the second working");
        }
        // Whichever end is the higher one.
        assert!((earth_loss(30_000.0, 1.5, 30.0, 433e6) - earth_loss(30_000.0, 30.0, 1.5, 433e6)).abs() < 1e-6);
    }

    #[test]
    fn the_earth_takes_nothing_near_by_and_never_less_further_out() {
        for hertz in [433e6, 868e6, 2.44e9] {
            for (first, second) in [(0.5, 0.5), (2.0, 2.0), (10.0, 10.0), (1.5, 30.0), (100.0, 2.0), (1000.0, 1000.0), (0.5, 1000.0)] {
                assert_eq!(earth_loss(1.0, first, second, hertz), 0.0, "{hertz} Hz, {first} m and {second} m up");
                let mut last = 0.0;
                let mut metres = 1.0;
                while metres < 200_000.0 {
                    let takes = earth_loss(metres, first, second, hertz);
                    assert!(takes.is_finite() && takes >= last - 1e-9, "{hertz} Hz, {first} m and {second} m up: {takes} dB at {metres} m after {last} dB");
                    last = takes;
                    metres *= 1.02;
                }
            }
        }
    }

    #[test]
    fn the_horizon_is_no_step() {
        // Ten metres up sees 13 km, and two such antennas see each other for 26 km.
        assert!((sight(10.0, 10.0) - 26_069.0).abs() < 1.0, "{} m", sight(10.0, 10.0));
        for (hertz, high) in [(433e6, 2.0), (433e6, 10.0), (2.44e9, 10.0), (433e6, 100.0)] {
            let horizon = sight(high, high);
            let (inside, outside) = (earth_loss(0.9999 * horizon, high, high, hertz), earth_loss(1.0001 * horizon, high, high, hertz));
            assert!((outside - inside).abs() < 0.05, "{hertz} Hz, {high} m up: {inside} dB just inside the horizon and {outside} dB just behind it");
        }
    }

    #[test]
    fn over_flat_ground_it_agrees_with_the_law_of_the_two_rays() {
        // Well past where the wave from the ground first cancels the straight one, and
        // well inside the horizon, a way over flat ground takes 40 log d - 20 log(h1 h2):
        // a law that knows nothing of the recommendation. The two agree within 2.5 dB.
        for (first, second, metres) in [(2.0, 2.0, 1000.0), (2.0, 2.0, 3000.0), (10.0, 10.0, 3000.0), (10.0, 10.0, 10_000.0)] {
            let here = path_loss(metres, 2.0, 433e6) + earth_loss(metres, first, second, 433e6);
            let flat = 40.0 * f64::log10(metres) - 20.0 * f64::log10(first * second);
            assert!((here - flat).abs() < 2.5, "{first} m and {second} m up, {metres} m apart: {here} dB here, {flat} dB over flat ground");
        }
    }

    #[test]
    fn radios_stand_anywhere_on_the_ground() {
        // Three hundred metres along and four hundred to the side are five hundred away.
        let here = near();
        let along = at(300.0);
        let aside = Place { across: 400.0, ..Place::default() };
        assert!((here.apart(&along) - 300.0).abs() < 1e-9 && (here.apart(&aside) - 400.0).abs() < 1e-9 && (along.apart(&aside) - 500.0).abs() < 1e-9);
        assert_eq!(strength(0.0, 2.476e9, &along, &aside), strength(0.0, 2.476e9, &near(), &at(500.0)));
        // And it is as far there as back.
        assert_eq!(strength(0.0, 2.476e9, &along, &aside), strength(0.0, 2.476e9, &aside, &along));
    }

    #[test]
    fn the_earth_stops_a_link_that_the_place_would_let_go_on() {
        // 150 dB to spend at 433 MHz. Near the ground (n = 2.7) the place alone lets that
        // go 42 km: antennas 2 m and 10 m up are stopped by the earth before, one 100 m up
        // is not. In open sky (n = 2) the place would let it go on for 23 000 km.
        let stands = |high: f64, exponent: f64| Place { high, exponent, ..Place::default() };
        for (high, exponent, metres, earth) in [(2.0, 2.7, 10_471.0, true), (10.0, 2.7, 34_209.0, true), (100.0, 2.7, 41_981.0, false), (100.0, 2.0, 97_532.0, true)] {
            let place = stands(high, exponent);
            let (found, by_earth) = reaches(150.0, 0.0, 433e6, &place, &place);
            assert!((found / metres - 1.0).abs() < 0.005 && by_earth == earth, "{high} m up, n = {exponent}: {found} m (by the earth: {by_earth}), and {metres} m by the second working");
            // At the end of its reach a signal is just what can still be read.
            let there = Place { metres: found, ..place };
            assert!(strength(150.0, 433e6, &place, &there).abs() < 0.01, "{high} m up, n = {exponent}: {} dBm at its reach", strength(150.0, 433e6, &place, &there));
            assert!(reach_of_the_place(150.0, 0.0, 433e6, &place, &place) >= found);
        }
        // With nothing to spend it reaches no further than the bench, and no earth is in that.
        assert_eq!(reaches(0.0, 0.0, 433e6, &near(), &near()), (NEAREST, false));
    }

    #[test]
    fn how_far_it_reaches_goes_with_its_speed() {
        // At full power and a million bits a second, near the ground: some 45 m.
        let far = reach(0.0, nrf_sensitivity(1_000_000), 2.476e9, &near(), &near());
        assert!((far - 45.0).abs() < 2.0, "{far} m");
        let slow = reach(0.0, nrf_sensitivity(250_000), 2.476e9, &near(), &near());
        assert!((slow - 97.0).abs() < 4.0, "{slow} m");
        let run = |rate: u8, metres: f64| {
            let (mut sender, mut listener) = pair(rate, 0x5F);
            let mut air = Air::new();
            let mut packet = vec![0xA0];
            packet.extend([1u8; 32]);
            message(&mut sender, 10e-3, &packet);
            sender.wire(0, Some(true), 10e-3);
            fly(&mut air, (&mut sender, near()), (&mut listener, at(metres)), 10e-3, 60e-3);
            (status(&mut sender, 60e-3) & 0x70, listener.last_heard.map(|(_, heard)| heard))
        };
        assert_eq!(run(0x06, 40.0), (0x20, Some(Heard::Taken(1))));
        assert_eq!(run(0x06, 50.0), (0x10, Some(Heard::Weak)));
        assert_eq!(run(0x26, 50.0), (0x20, Some(Heard::Taken(1))));
        assert_eq!(run(0x26, 110.0), (0x10, Some(Heard::Weak)));
        // At a quarter of the power it is heard a third as far.
        assert_eq!(run(0x02, 16.0), (0x20, Some(Heard::Taken(1))));
        assert_eq!(run(0x02, 20.0), (0x10, Some(Heard::Weak)));
    }

    #[test]
    fn an_answer_that_comes_after_the_wait_is_over_is_lost() {
        // At 250 000 bits a second an answer takes 130 µs and 292 µs: a wait of 250 µs is
        // over before it has come, a wait of 500 µs is not. The sheet says the same.
        let run = |retries: u8| {
            let (mut sender, mut listener) = pair(0x26, retries);
            let mut air = Air::new();
            let mut packet = vec![0xA0];
            packet.extend([1u8; 32]);
            message(&mut sender, 10e-3, &packet);
            sender.wire(0, Some(true), 10e-3);
            fly(&mut air, (&mut sender, near()), (&mut listener, near()), 10e-3, 30e-3);
            (status(&mut sender, 30e-3) & 0x70, sender.last_heard.map(|(_, heard)| heard), listener.tally.received, listener.last_heard.map(|(_, heard)| heard))
        };
        // The listener has the packet once, and knows the three that follow for the same.
        assert_eq!(run(0x03), (0x10, Some(Heard::Late), 1, Some(Heard::Again)));
        assert_eq!(run(0x13), (0x20, Some(Heard::Answer), 1, Some(Heard::Taken(1))));
    }

    #[test]
    fn payloads_that_say_their_length_an_answer_that_carries_something_and_one_that_asks_for_none() {
        let (mut sender, mut listener) = pair(0x0E, 0x1F);
        for radio in [&mut sender, &mut listener] {
            set(radio, 3e-3, 0x1C, &[0x03]);
            set(radio, 3e-3, 0x1D, &[0x07]);
        }
        let mut air = Air::new();
        // Three bytes wait at the listener to ride on its next answer on pipe 1.
        message(&mut listener, 4e-3, &[0xA9, 0xAA, 0xBB, 0xCC]);
        // The sender is held ready, and what is written to it goes out by itself.
        sender.wire(0, Some(true), 5e-3);
        assert_eq!(sender.mode(), Mode::Ready);
        message(&mut sender, 10e-3, &[0xA0, 1, 2, 3, 4, 5]);
        fly(&mut air, (&mut sender, near()), (&mut listener, near()), 10e-3, 11e-3);
        assert_eq!(message(&mut listener, 11e-3, &[0x60, 0xFF])[1], 5);
        assert_eq!(message(&mut listener, 11e-3, &[0x61, 0, 0, 0, 0, 0])[1..], [1, 2, 3, 4, 5]);
        // Sent, and something has come back with the answer, on pipe 0.
        assert_eq!(status(&mut sender, 11e-3), 0x60);
        assert_eq!(message(&mut sender, 11e-3, &[0x61, 0, 0, 0])[1..], [0xAA, 0xBB, 0xCC]);
        set(&mut sender, 11e-3, 0x07, &[0x70]);
        // One that asks for no answer is out when its last bit is: 8 + 40 + 9 + 16 + 16
        // bits at two million a second after the 130 µs.
        message(&mut sender, 12e-3, &[0xB0, 9, 9]);
        fly(&mut air, (&mut sender, near()), (&mut listener, near()), 12e-3, 12.17e-3);
        assert_eq!(status(&mut sender, 12.17e-3) & 0x70, 0);
        fly(&mut air, (&mut sender, near()), (&mut listener, near()), 12.17e-3, 12.19e-3);
        assert_eq!(status(&mut sender, 12.19e-3) & 0x70, 0x20);
        fly(&mut air, (&mut sender, near()), (&mut listener, near()), 12.19e-3, 13e-3);
        assert_eq!((listener.tally.received, sender.last_heard.map(|(_, heard)| heard)), (2, Some(Heard::Answer)));
        // A packet of a length the pipe does not expect is not taken, where lengths are set.
        set(&mut listener, 13e-3, 0x1C, &[0x00]);
        message(&mut sender, 14e-3, &[0xA0, 1, 2, 3]);
        fly(&mut air, (&mut sender, near()), (&mut listener, near()), 14e-3, 15e-3);
        assert_eq!(listener.last_heard.map(|(_, heard)| heard), Some(Heard::Length));
    }

    #[test]
    fn two_that_send_at_once_spoil_each_other_unless_one_is_much_the_stronger() {
        let run = |metres: f64| {
            let (mut first, mut listener) = pair(0x06, 0x00);
            let (mut second, _) = pair(0x06, 0x00);
            let mut air = Air::new();
            for sender in [&mut first, &mut second] {
                let mut packet = vec![0xA0];
                packet.extend([3u8; 32]);
                message(sender, 10e-3, &packet);
                sender.wire(0, Some(true), 10e-3);
            }
            let mut now = 10e-3;
            while now < 12e-3 {
                now += 10e-6;
                air.pass(&mut [(&mut first, near()), (&mut second, at(metres)), (&mut listener, at(2.0))], now);
            }
            (listener.tally.received, air.collisions)
        };
        // As far from the listener the one as the other, neither is read.
        assert_eq!(run(0.0).0, 0);
        assert!(run(0.0).1 >= 2);
        // With the second thirty metres off, the first is read through it.
        assert_eq!(run(30.0).0, 1);
    }

    /// A message to an SX1278: a register written, or read.
    fn put(radio: &mut dyn Radio, seconds: f64, register: u8, value: u8) {
        message(radio, seconds, &[0x80 | register, value]);
    }

    fn see(radio: &mut dyn Radio, seconds: f64, register: u8) -> u8 {
        message(radio, seconds, &[register, 0x00])[1]
    }

    /// A modem set up as the library LoRa sets it up for 433 MHz, with a spreading factor.
    fn modem(sf: u8) -> Sx1278 {
        let mut radio = Sx1278::new();
        radio.power(true, 0.0);
        assert_eq!(see(&mut radio, 1e-3, 0x42), 0x12);
        put(&mut radio, 1e-3, 0x01, 0x80);
        for (register, value) in [(0x06, 0x6C), (0x07, 0x40), (0x08, 0x00), (0x0E, 0), (0x0F, 0), (0x26, 0x04), (0x4D, 0x84), (0x0B, 0x2B), (0x09, 0x8F)] {
            put(&mut radio, 1e-3, register, value);
        }
        let lna = see(&mut radio, 1e-3, 0x0C);
        put(&mut radio, 1e-3, 0x0C, lna | 0x03);
        let second = see(&mut radio, 1e-3, 0x1E);
        put(&mut radio, 1e-3, 0x1E, second & 0x0F | sf << 4 | 0x04);
        put(&mut radio, 1e-3, 0x01, 0x81);
        radio
    }

    /// Fills the buffer and sends it, as `beginPacket`, `write` and `endPacket` do.
    fn send(radio: &mut Sx1278, seconds: f64, bytes: &[u8]) {
        put(radio, seconds, 0x01, 0x81);
        put(radio, seconds, 0x0D, 0);
        put(radio, seconds, 0x22, 0);
        for byte in bytes {
            put(radio, seconds, 0x00, *byte);
        }
        put(radio, seconds, 0x22, bytes.len() as u8);
        put(radio, seconds, 0x01, 0x83);
    }

    #[test]
    fn the_lora_modem_is_set_up_as_its_library_does_it() {
        let mut radio = Sx1278::new();
        assert_eq!(see(&mut radio, 0.0, 0x42), 0, "without its supply nothing comes back");
        let mut radio = modem(7);
        assert_eq!(see(&mut radio, 2e-3, 0x01), 0x81);
        assert_eq!((radio.hertz(), radio.spreading(), radio.bandwidth(), radio.coding(), radio.power_dbm()), (433e6, 7, 125e3, 1, 17.0));
        assert_eq!((radio.preamble(), radio.sync_word(), radio.checks(), radio.implicit()), (8, 0x12, true, false));
        assert!((radio.sensitivity() + 124.5).abs() < 0.1, "{}", radio.sensitivity());
        // The other kind of modem can be chosen only while it sleeps.
        put(&mut radio, 2e-3, 0x01, 0x01);
        assert_eq!(see(&mut radio, 2e-3, 0x01), 0x81);
        // Its high power: three more, and only at the top of its range.
        put(&mut radio, 2e-3, 0x4D, 0x87);
        assert_eq!(radio.power_dbm(), 20.0);
        // The output that is not the boosted one, and a board that does not wire it.
        put(&mut radio, 2e-3, 0x09, 0x7E);
        assert!((radio.power_dbm() - 14.0).abs() < 0.01);
        radio.rfo_wired = false;
        assert!(radio.power_dbm() < -40.0);
        // Its reset pin held low, it says nothing; let go, it is as new.
        radio.wire(0, Some(false), 3e-3);
        assert_eq!((see(&mut radio, 3e-3, 0x42), radio.mode()), (0, Mode::Off));
        radio.wire(0, Some(true), 4e-3);
        assert_eq!((see(&mut radio, 4e-3, 0x42), see(&mut radio, 4e-3, 0x01), see(&mut radio, 4e-3, 0x1E)), (0x12, 0x09, 0x70));
        // A message of several bytes goes to the registers that follow.
        message(&mut radio, 5e-3, &[0x86, 0x6C, 0x80, 0x00]);
        assert_eq!(radio.hertz(), 434e6);
    }

    #[test]
    fn how_long_a_lora_packet_is_in_the_air() {
        let chirps = |sf: u8, slow: bool| Chirps {
            sf,
            bw: 125e3,
            cr: 1,
            sync: 0x12,
            preamble: 8,
            implicit: false,
            crc: true,
            inverted: false,
            slow,
            payload: vec![0; 10],
        };
        // Ten bytes: 41.2 ms at a spreading factor of 7 and 991 ms at 12, as Semtech's
        // own calculator has them.
        assert!((lora_air_time(&chirps(7, false)) - 41.216e-3).abs() < 1e-6);
        assert!((lora_air_time(&chirps(12, true)) - 991.232e-3).abs() < 1e-6);
        assert!((lora_sensitivity(12, 125e3) + 137.0).abs() < 0.1);
        assert!((lora_sends(17.0) - 0.087).abs() < 1e-9 && (lora_sends(20.0) - 0.120).abs() < 1e-9);
    }

    #[test]
    fn a_lora_packet_is_sent_and_read_and_at_a_higher_spreading_factor_far_below_the_noise() {
        let run = |sf: u8, metres: f64| {
            let (mut sender, mut listener) = (modem(sf), modem(sf));
            let mut air = Air::new();
            // One packet is listened for.
            put(&mut listener, 5e-3, 0x0D, 0);
            put(&mut listener, 5e-3, 0x01, 0x86);
            send(&mut sender, 10e-3, b"hello");
            assert_eq!((sender.mode(), see(&mut sender, 10e-3, 0x01)), (Mode::Sending, 0x83));
            let long = sender.air_time();
            let (there, here) = (near(), at(metres));
            air.pass(&mut [(&mut sender, there), (&mut listener, here)], 10e-3 + long - 1e-4);
            assert_eq!((see(&mut sender, 10e-3 + long - 1e-4, 0x12), listener.tally.received), (0, 0), "it is still in the air");
            let after = 10e-3 + long + 1e-4;
            air.pass(&mut [(&mut sender, there), (&mut listener, here)], after);
            // The sender is done, and stands by again.
            assert_eq!((see(&mut sender, after, 0x12), see(&mut sender, after, 0x01)), (0x08, 0x81));
            (long, listener, after)
        };
        // Three kilometres at a spreading factor of 7: 15 dB above the noise.
        let (long, mut listener, after) = run(7, 3000.0);
        assert!((long - 30.976e-3).abs() < 1e-6, "{long}");
        assert_eq!(listener.last_heard.map(|(_, heard)| heard), Some(Heard::Taken(0)));
        assert_eq!((see(&mut listener, after, 0x12), see(&mut listener, after, 0x13), see(&mut listener, after, 0x01)), (0x50, 5, 0x81));
        assert!(listener.irq(), "its pin is up for as long as the flag is");
        let start = see(&mut listener, after, 0x10);
        put(&mut listener, after, 0x0D, start);
        let read: Vec<u8> = (0..5).map(|_| see(&mut listener, after, 0x00)).collect();
        assert_eq!(read, b"hello");
        // 17 dBm less 25.2 dB for the first metre and 93.9 dB for the rest: -102 dBm,
        // which is 15 dB over the noise of -117 dBm. The modem tells no more than 12.
        let (snr, dbm) = listener.last_packet();
        assert_eq!((snr, dbm), (12.0, -102.0));
        put(&mut listener, after, 0x12, 0xFF);
        assert!(!listener.irq());
        // Thirty kilometres: 12 dB under the noise by the place alone. A spreading factor of
        // 7 reads down to 7.5 dB under it, one of 10 down to 15 dB.
        let (_, listener, _) = run(7, 30_000.0);
        assert_eq!((listener.tally.received, listener.last_heard.map(|(_, heard)| heard)), (0, Some(Heard::Weak)));
        let (long, listener, _) = run(10, 30_000.0);
        assert_eq!(listener.tally.received, 1);
        assert!(long > 0.2, "and it is in the air eight times as long: {long} s");
        // Under the noise, what the modem measures as strength is the noise. Both antennas
        // are 10 m up, as a place is unless it is told otherwise, and at 30 km the two no
        // longer see each other over the curve of the earth (26 km is as far as they do):
        // the earth takes 0.165 dB more than the place does, and the modem tells the ratio
        // in quarters of a decibel. Until the earth was in, this read -12.00.
        assert_eq!(listener.last_packet(), (-12.25, -117.0));
    }

    #[test]
    fn chirps_made_otherwise_are_not_read_and_the_modem_says_why() {
        let run = |change: &dyn Fn(&mut Sx1278), listens: bool| {
            let (mut sender, mut listener) = (modem(7), modem(7));
            change(&mut listener);
            if listens {
                put(&mut listener, 5e-3, 0x01, 0x85);
            }
            send(&mut sender, 10e-3, b"abc");
            let mut air = Air::new();
            air.pass(&mut [(&mut sender, near()), (&mut listener, near())], 0.1);
            (listener.tally.received, listener.last_heard.map(|(_, heard)| heard))
        };
        assert_eq!(run(&|_| {}, true), (1, Some(Heard::Taken(0))));
        assert_eq!(run(&|_| {}, false), (0, None));
        // A library writes the same settings again each time it looks for a packet, also
        // while one is coming in: that changes nothing.
        let (mut sender, mut listener) = (modem(7), modem(7));
        put(&mut listener, 5e-3, 0x01, 0x86);
        send(&mut sender, 10e-3, b"abc");
        put(&mut listener, 25e-3, 0x1D, 0x72);
        put(&mut listener, 25e-3, 0x1E, 0x74);
        let mut air = Air::new();
        air.pass(&mut [(&mut sender, near()), (&mut listener, near())], 0.1);
        assert_eq!(listener.tally.received, 1);
        assert_eq!(run(&|radio| put(radio, 4e-3, 0x1E, 0x84), true), (0, Some(Heard::Spread)));
        assert_eq!(run(&|radio| put(radio, 4e-3, 0x1D, 0x82), true), (0, Some(Heard::Width)));
        assert_eq!(run(&|radio| put(radio, 4e-3, 0x39, 0x34), true), (0, Some(Heard::Sync)));
        assert_eq!(run(&|radio| put(radio, 4e-3, 0x07, 0x80), true), (0, Some(Heard::Channel)));
        assert_eq!(run(&|radio| put(radio, 4e-3, 0x33, 0x66), true), (0, Some(Heard::Turned)));
        assert_eq!(run(&|radio| put(radio, 4e-3, 0x1D, 0x73), true), (0, Some(Heard::Header)));
        // One that listens on and on keeps listening, and its pin can be set to tell.
        let (mut sender, mut listener) = (modem(7), modem(7));
        put(&mut listener, 5e-3, 0x40, 0x00);
        put(&mut listener, 5e-3, 0x01, 0x85);
        let mut air = Air::new();
        for round in 0..2u8 {
            let begins = 10e-3 + 0.1 * f64::from(round);
            send(&mut sender, begins, &[round; 4]);
            air.pass(&mut [(&mut sender, near()), (&mut listener, near())], begins + 0.09);
            put(&mut sender, begins + 0.09, 0x12, 0xFF);
        }
        assert_eq!((listener.tally.received, see(&mut listener, 0.3, 0x01), see(&mut listener, 0.3, 0x10), see(&mut listener, 0.3, 0x13)), (2, 0x85, 4, 4));
        // And the strength of what is in the air just now can be asked: a random byte
        // comes from another register, as a sketch that wants one takes it.
        assert_ne!(see(&mut listener, 0.3, 0x2C), see(&mut listener, 0.3, 0x2C));
        assert_eq!(see(&mut listener, 0.3, 0x1B), 47, "its own noise, -117 dBm");
    }
}
