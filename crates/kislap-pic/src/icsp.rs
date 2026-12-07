//! How a PIC is programmed in its circuit: its reset pin is raised to 13 V, and two of its
//! pins become a clock and a data wire. Six bits say what is to be done, sixteen more carry a
//! word in or out, and after "begin programming" the chip needs four thousandths of a second
//! to write.
//!
//! Both ends are here. [`Slave`] is the chip's side. [`Master`] is the programmer's: it turns
//! "write this program" into the rises and falls of the clock and the data, as the
//! mikroProg does when mikroProg Suite is told to write.
//!
//! The chips write a word at a time here. A real PIC16F877A takes its program in blocks; the
//! commands and what they do are the same.

use crate::{Image, Kind, Pic, BLANK};
use std::collections::VecDeque;

/// Where the configuration memory begins.
const CONFIG: usize = 0x2000;

/// The chip's side of in-circuit serial programming.
#[derive(Default)]
pub struct Slave {
    /// Where in the memory it is: the program, or from 0x2000 the configuration.
    address: usize,
    clock: bool,
    /// The bits of the command or the word being taken in, how many have come, and the
    /// command that is having its word taken in or sent out.
    bits: u16,
    count: u8,
    command: Option<u8>,
    /// A word on its way out, and how many beats of the clock it has had.
    sending: Option<u16>,
    beats: u8,
    /// What "load data" has left to be written, and whether it is for the permanent memory.
    latch: u16,
    data_memory: bool,
    /// What the chip puts on the data wire while it is sending; nothing while it listens.
    out: Option<bool>,
    /// How many words have been written: for whoever watches.
    pub written: u32,
}

impl Slave {
    pub fn new() -> Self {
        Self::default()
    }

    /// The reset pin has been raised to the programming voltage: begin at the beginning.
    pub fn begin(&mut self) {
        *self = Self {
            written: self.written,
            ..Self::default()
        };
    }

    /// The clock and the data wire as they are now. Returns what the chip puts on the data
    /// wire, while it has something to say. What the programmer sends is taken as the clock
    /// falls; what the chip sends is put out as the clock rises.
    pub fn clock(&mut self, chip: &mut Pic, clock: bool, data: bool) -> Option<bool> {
        if clock == self.clock {
            return self.out;
        }
        self.clock = clock;
        if let Some(word) = self.sending {
            if clock {
                // Sixteen beats: a nought, the fourteen bits lowest first, and a nought.
                self.beats += 1;
                self.out = match self.beats {
                    2..=15 => Some(word >> (self.beats - 2) & 1 != 0),
                    _ => None,
                };
            } else if self.beats == 16 {
                // The last beat is over as its clock falls: the next fall is a command's.
                self.sending = None;
                self.beats = 0;
            }
            return self.out;
        }
        if clock {
            return self.out;
        }
        // The clock has fallen: a bit of a command, or of the word that follows one.
        self.bits |= u16::from(data) << self.count;
        self.count += 1;
        match self.command {
            None if self.count == 6 => {
                let command = self.bits as u8 & 0x3F;
                self.bits = 0;
                self.count = 0;
                match command {
                    0x00 | 0x02 | 0x03 => self.command = Some(command),
                    0x04 => self.sending = Some(self.word(chip)),
                    0x05 => self.sending = Some(u16::from(chip.eeprom[self.address % chip.eeprom.len()])),
                    0x06 => {
                        self.address = if self.address >= CONFIG {
                            CONFIG + (self.address + 1 - CONFIG) % 0x100
                        } else {
                            (self.address + 1) % chip.flash.len()
                        };
                    }
                    0x08 => self.write(chip, true),
                    0x18 => self.write(chip, false),
                    0x09 | 0x1F => {
                        // Everything back to ones. On the larger chip that is one command;
                        // on the smaller, this one wipes the program and the next the rest.
                        chip.flash.fill(BLANK);
                        if command == 0x1F || self.address >= CONFIG {
                            chip.config = BLANK;
                            chip.ids = [BLANK; 4];
                        }
                        if command == 0x1F {
                            chip.eeprom.fill(0xFF);
                        }
                        self.written += 1;
                    }
                    0x0B => {
                        chip.eeprom.fill(0xFF);
                        self.written += 1;
                    }
                    _ => {}
                }
            }
            Some(command) if self.count == 16 => {
                let word = self.bits >> 1 & 0x3FFF;
                self.bits = 0;
                self.count = 0;
                self.command = None;
                self.latch = word;
                match command {
                    0x00 => {
                        self.address = CONFIG;
                        self.data_memory = false;
                    }
                    0x03 => self.data_memory = true,
                    _ => self.data_memory = false,
                }
            }
            _ => {}
        }
        self.out
    }

    /// The word at the address: of the program, or of the configuration memory.
    fn word(&self, chip: &Pic) -> u16 {
        match self.address {
            address if address < CONFIG => chip.flash[address % chip.flash.len()],
            0x2000..=0x2003 => chip.ids[self.address - CONFIG],
            0x2006 => chip.kind().device_id(),
            0x2007 => chip.config,
            _ => BLANK,
        }
    }

    /// "Begin programming": what was loaded is written where the address points.
    fn write(&mut self, chip: &mut Pic, erase_first: bool) {
        let keep = |was: u16, new: u16| if erase_first { new } else { was & new };
        if self.data_memory {
            let at = self.address % chip.eeprom.len();
            chip.eeprom[at] = self.latch as u8;
        } else {
            match self.address {
                address if address < CONFIG => {
                    let at = address % chip.flash.len();
                    chip.flash[at] = keep(chip.flash[at], self.latch);
                }
                0x2000..=0x2003 => chip.ids[self.address - CONFIG] = keep(chip.ids[self.address - CONFIG], self.latch),
                0x2007 => chip.config = keep(chip.config, self.latch),
                _ => {}
            }
        }
        self.written += 1;
    }
}

/// What the programmer does with its wires at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lines {
    /// 13 V on the chip's reset pin: it listens to the programmer instead of running.
    pub high_voltage: bool,
    /// The programmer has the wires: while it has not, it lets go of all of them and the
    /// chip runs.
    pub active: bool,
    pub clock: bool,
    /// What it puts on the data wire; nothing while it listens.
    pub data: Option<bool>,
}

impl Lines {
    pub const IDLE: Lines = Lines {
        high_voltage: false,
        active: false,
        clock: false,
        data: None,
    };
}

/// What the programmer is asked to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Task {
    /// Ask the chip what it is.
    Detect,
    /// Erase, write the program, and read it back to compare.
    Write(Image),
    /// Read the chip back and compare it with a program.
    Verify(Image),
    /// Read what is in the chip.
    Read,
    Erase,
    /// Read the chip and say whether there is anything in it.
    BlankCheck,
}

/// Whose words the programmer prints: those of the program on the computer that works it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Voice {
    /// mikroProg Suite for PIC, with a mikroProg.
    #[default]
    MikroProg,
    /// MPLAB IPE, with a PICkit 3. It asks the chip what it is before it does anything.
    Ipe,
}

/// One small thing the programmer does: put the wires some way and hold them so for a time.
enum Op {
    Hold(Lines, f64),
    /// Take the level of the data wire as bit `n` of the word being read.
    Sample(u8),
    /// The word that was read is complete: what it was for.
    Got(Want),
    Say(String),
    Phase(&'static str),
}

#[derive(Clone, Copy)]
enum Want {
    DeviceId,
    Config,
    /// A word of the program at an address: to compare, when there is something to compare with.
    Program(usize, Option<u16>),
    Data(usize, Option<u8>),
    ConfigIs(u16),
    /// A word that should be as an erased chip has it.
    Blank,
}

/// The programmer's side: mikroProg, told what to do by mikroProg Suite.
pub struct Master {
    kind: Kind,
    ops: VecDeque<Op>,
    lines: Lines,
    until: f64,
    word: u16,
    total: usize,
    /// Where the chip's address counter is, as far as the programmer knows.
    address: usize,
    /// What it printed, a line at a time.
    pub log: String,
    pub phase: &'static str,
    pub progress: f32,
    pub done: Option<bool>,
    /// What was read: the number the chip gave for itself, its configuration word, and its
    /// memory when that was asked for.
    pub device_id: Option<u16>,
    pub config: Option<u16>,
    pub read: Image,
    mismatches: u32,
    voice: Voice,
    /// Why it did not succeed, when it did not.
    pub trouble: Option<Trouble>,
    /// What a blank check found: words that are not as an erased chip has them.
    filled: u32,
    blank_checked: bool,
    /// What is said when all has gone well.
    farewell: Option<String>,
}

/// Half a beat of the programmer's clock, in seconds: it clocks at 50 kHz.
const HALF: f64 = 10e-6;

impl Master {
    pub fn new(kind: Kind, task: Task) -> Self {
        Self::with_voice(kind, task, Voice::MikroProg)
    }

    pub fn with_voice(kind: Kind, task: Task, voice: Voice) -> Self {
        let mut master = Self {
            voice,
            trouble: None,
            filled: 0,
            blank_checked: false,
            farewell: None,
            kind,
            ops: VecDeque::new(),
            lines: Lines::IDLE,
            until: 0.0,
            word: 0,
            total: 1,
            address: 0,
            log: String::new(),
            phase: "Starting",
            progress: 0.0,
            done: None,
            device_id: None,
            config: None,
            read: Image::default(),
            mismatches: 0,
        };
        master.plan(task);
        master.total = master.ops.len().max(1);
        master
    }

    fn hold(&mut self, lines: Lines, seconds: f64) {
        self.ops.push_back(Op::Hold(lines, seconds));
    }

    fn quiet(high_voltage: bool) -> Lines {
        Lines {
            high_voltage,
            active: true,
            clock: false,
            data: Some(false),
        }
    }

    /// Clock and data low, then the high voltage: the chip stops and listens.
    fn enter(&mut self) {
        self.hold(Self::quiet(false), 200e-6);
        self.hold(Self::quiet(true), 200e-6);
        self.address = 0;
    }

    fn leave(&mut self) {
        self.hold(Self::quiet(false), 200e-6);
        self.hold(Lines::IDLE, 100e-6);
    }

    /// Six bits, the lowest first, each taken by the chip as the clock falls.
    fn command(&mut self, command: u8) {
        for bit in 0..6 {
            let data = Some(command >> bit & 1 != 0);
            self.hold(Lines { high_voltage: true, active: true, clock: true, data }, HALF);
            self.hold(Lines { high_voltage: true, active: true, clock: false, data }, HALF);
        }
        self.hold(Self::quiet(true), 2.0 * HALF);
    }

    /// A word to the chip: a nought, fourteen bits, a nought.
    fn send(&mut self, word: u16) {
        let framed = (word & 0x3FFF) << 1;
        for bit in 0..16 {
            let data = Some(framed >> bit & 1 != 0);
            self.hold(Lines { high_voltage: true, active: true, clock: true, data }, HALF);
            self.hold(Lines { high_voltage: true, active: true, clock: false, data }, HALF);
        }
        self.hold(Self::quiet(true), 2.0 * HALF);
    }

    /// A word from the chip. It puts each bit out as the clock rises; the programmer lets go
    /// of the data wire and looks at it at the end of each beat.
    fn receive(&mut self, want: Want) {
        let listening = |clock: bool| Lines {
            high_voltage: true,
            active: true,
            clock,
            data: None,
        };
        for beat in 0..16u8 {
            self.hold(listening(true), HALF);
            self.hold(listening(false), HALF);
            if (1..=14).contains(&beat) {
                self.ops.push_back(Op::Sample(beat - 1));
            }
        }
        self.ops.push_back(Op::Got(want));
        self.hold(Self::quiet(true), 2.0 * HALF);
    }

    /// Moves the chip's address counter up to an address of the program.
    fn go_to(&mut self, address: usize) {
        while self.address < address {
            self.command(0x06);
            self.address += 1;
        }
    }

    /// Into the configuration memory, at one of its eight words.
    fn go_to_config(&mut self, word: usize) {
        self.command(0x00);
        self.send(BLANK);
        for _ in 0..word {
            self.command(0x06);
        }
        self.address = CONFIG + word;
    }

    fn erase(&mut self) {
        self.ops.push_back(Op::Phase("Erasing"));
        match self.kind {
            Kind::P16F877A => {
                self.command(0x1F);
                self.hold(Self::quiet(true), 8e-3);
            }
            Kind::P16F84A => {
                // The smaller chip is wiped in pieces: its configuration and program, and
                // then its permanent memory.
                self.go_to_config(0);
                self.command(0x02);
                self.send(BLANK);
                self.command(0x09);
                self.command(0x08);
                self.hold(Self::quiet(true), 10e-3);
                self.command(0x0B);
                self.command(0x08);
                self.hold(Self::quiet(true), 10e-3);
            }
        }
        // Out and in again, so that the address begins at nought.
        self.hold(Self::quiet(false), 200e-6);
        self.hold(Self::quiet(true), 200e-6);
        self.address = 0;
    }

    fn write_time(&self) -> f64 {
        match self.kind {
            Kind::P16F877A => 4e-3,
            Kind::P16F84A => 8e-3,
        }
    }

    /// MPLAB IPE asks the chip what it is before anything else, and stops if the answer is
    /// not the chip it was told to expect.
    fn identify(&mut self) {
        self.ops.push_back(Op::Phase("Asking the chip what it is"));
        self.go_to_config(6);
        self.command(0x04);
        self.receive(Want::DeviceId);
        // Out and in again, so that the address begins at nought.
        self.hold(Self::quiet(false), 200e-6);
        self.hold(Self::quiet(true), 200e-6);
        self.address = 0;
    }

    /// The memory an image fills, as MPLAB IPE lists it before it works on it.
    fn areas(image: &Image) -> String {
        let last = image.program.iter().map(|(address, _)| *address).max().unwrap_or(0);
        let mut said = format!("program memory: start address = 0x0, end address = 0x{last:x}\n");
        if image.config.is_some() {
            said.push_str("configuration memory\n");
        }
        if !image.data.is_empty() {
            said.push_str("EEData memory\n");
        }
        said
    }

    fn plan(&mut self, task: Task) {
        let name = self.kind.name();
        let ipe = self.voice == Voice::Ipe;
        match task {
            Task::Detect => {
                self.ops.push_back(Op::Phase("Asking the chip what it is"));
                self.enter();
                self.go_to_config(6);
                self.command(0x04);
                self.receive(Want::DeviceId);
                self.command(0x06);
                self.command(0x04);
                self.receive(Want::Config);
                self.leave();
            }
            Task::Erase => {
                self.enter();
                if ipe {
                    self.identify();
                    self.ops.push_back(Op::Say("Erasing...\n\nThe following memory area(s) will be erased:\nprogram memory\nconfiguration memory\nEEData memory\n".to_owned()));
                    self.farewell = Some("Erase successful".to_owned());
                }
                self.erase();
                if !ipe {
                    self.ops.push_back(Op::Say(format!("{name}: erased.")));
                }
                self.leave();
            }
            Task::Write(image) => {
                self.enter();
                if ipe {
                    self.identify();
                    self.ops.push_back(Op::Say(format!("Programming...\n\nThe following memory area(s) will be programmed:\n{}", Self::areas(&image))));
                    self.farewell = Some("Programming/Verify complete".to_owned());
                }
                self.erase();
                self.ops.push_back(Op::Phase("Programming the program memory"));
                if !ipe {
                    self.ops.push_back(Op::Say(format!("Programming {} words of program memory…", image.program.len())));
                }
                let time = self.write_time();
                for (address, word) in &image.program {
                    self.go_to(*address);
                    self.command(0x02);
                    self.send(*word);
                    self.command(0x08);
                    self.hold(Self::quiet(true), time);
                }
                if !image.data.is_empty() {
                    self.ops.push_back(Op::Phase("Programming the EEPROM"));
                    // The data memory is addressed by the same counter, from nought.
                    self.hold(Self::quiet(false), 200e-6);
                    self.hold(Self::quiet(true), 200e-6);
                    self.address = 0;
                    for (address, byte) in &image.data {
                        self.go_to(*address);
                        self.command(0x03);
                        self.send(u16::from(*byte));
                        self.command(0x08);
                        self.hold(Self::quiet(true), time);
                    }
                }
                self.ops.push_back(Op::Phase("Programming the configuration bits"));
                let config = image.config.unwrap_or(BLANK);
                self.go_to_config(7);
                self.command(0x02);
                self.send(config);
                self.command(0x08);
                self.hold(Self::quiet(true), time);
                if !ipe {
                    self.ops.push_back(Op::Say(format!("Configuration word: 0x{config:04X}")));
                }
                self.verify(&image);
                self.leave();
            }
            Task::Verify(image) => {
                self.enter();
                if ipe {
                    self.identify();
                    self.ops.push_back(Op::Say(format!("Verifying...\n\nThe following memory area(s) will be verified:\n{}", Self::areas(&image))));
                    self.farewell = Some("Verification successful.".to_owned());
                }
                self.verify(&image);
                self.leave();
            }
            Task::Read | Task::BlankCheck => {
                let blank = task == Task::BlankCheck;
                self.enter();
                if ipe {
                    self.identify();
                    self.ops.push_back(Op::Say(
                        if blank {
                            "Blank Checking..."
                        } else {
                            "Reading...\n\nThe following memory area(s) will be read:\nprogram memory\nconfiguration memory\nEEData memory\n"
                        }
                        .to_owned(),
                    ));
                }
                self.ops.push_back(Op::Phase(if blank { "Looking for anything in the chip" } else { "Reading the chip" }));
                for address in 0..self.kind.words() {
                    self.go_to(address);
                    self.command(0x04);
                    self.receive(if blank { Want::Blank } else { Want::Program(address, None) });
                }
                if !blank {
                    self.hold(Self::quiet(false), 200e-6);
                    self.hold(Self::quiet(true), 200e-6);
                    self.address = 0;
                    for address in 0..self.kind.eeprom() {
                        self.go_to(address);
                        self.command(0x05);
                        self.receive(Want::Data(address, None));
                    }
                    self.go_to_config(7);
                    self.command(0x04);
                    self.receive(Want::Config);
                    if ipe {
                        self.farewell = Some("Read complete".to_owned());
                    } else {
                        self.ops.push_back(Op::Say("Reading done.".to_owned()));
                    }
                }
                self.leave();
            }
        }
    }

    /// Reads back what a program says should be there, and compares.
    fn verify(&mut self, image: &Image) {
        self.ops.push_back(Op::Phase("Verifying"));
        self.hold(Self::quiet(false), 200e-6);
        self.hold(Self::quiet(true), 200e-6);
        self.address = 0;
        for (address, word) in &image.program {
            self.go_to(*address);
            self.command(0x04);
            self.receive(Want::Program(*address, Some(*word)));
        }
        if !image.data.is_empty() {
            self.hold(Self::quiet(false), 200e-6);
            self.hold(Self::quiet(true), 200e-6);
            self.address = 0;
            for (address, byte) in &image.data {
                self.go_to(*address);
                self.command(0x05);
                self.receive(Want::Data(*address, Some(*byte)));
            }
        }
        if let Some(config) = image.config {
            self.go_to_config(7);
            self.command(0x04);
            self.receive(Want::ConfigIs(config));
        }
    }

    fn say(&mut self, line: String) {
        self.log.push_str(&line);
        self.log.push('\n');
    }

    /// What the wires are to be now. `data` is the data wire as the programmer last saw it.
    /// Returns the wires, and the moment it next wants to be asked.
    pub fn step(&mut self, now: f64, data: bool) -> (Lines, f64) {
        loop {
            if now < self.until {
                return (self.lines, self.until);
            }
            let Some(op) = self.ops.pop_front() else {
                if self.done.is_none() {
                    self.finish();
                }
                return (Lines::IDLE, f64::INFINITY);
            };
            self.progress = 1.0 - self.ops.len() as f32 / self.total as f32;
            match op {
                Op::Hold(lines, seconds) => {
                    self.lines = lines;
                    self.until = now.max(self.until) + seconds;
                }
                Op::Sample(bit) => {
                    if bit == 0 {
                        self.word = 0;
                    }
                    self.word |= u16::from(data) << bit;
                }
                Op::Got(want) => self.got(want),
                Op::Say(line) => self.say(line),
                Op::Phase(phase) => self.phase = phase,
            }
            if self.done == Some(false) {
                self.ops.clear();
                self.lines = Lines::IDLE;
                return (Lines::IDLE, f64::INFINITY);
            }
        }
    }

    fn got(&mut self, want: Want) {
        let word = self.word & 0x3FFF;
        let ipe = self.voice == Voice::Ipe;
        match want {
            Want::DeviceId => {
                self.device_id = Some(word);
                let known = [Kind::P16F877A, Kind::P16F84A].into_iter().find(|kind| kind.device_id() == word & 0x3FE0);
                match known {
                    Some(kind) if ipe && kind != self.kind => {
                        self.say(format!(
                            "Target Device ID (0x{:x}) does not match expected Device ID (0x{:x}).",
                            word & 0x3FE0,
                            self.kind.device_id()
                        ));
                        self.trouble = Some(Trouble::OtherChip(kind));
                        self.done = Some(false);
                    }
                    Some(kind) if ipe => {
                        self.say(format!("Target voltage detected\nTarget device {} found.\nDevice ID Revision = {}\n", kind.name(), word & 0x1F));
                    }
                    Some(kind) => self.say(format!("MCU detected: {} (device ID 0x{word:04X})", kind.name())),
                    None if word == 0 || word == BLANK => {
                        self.say(if ipe {
                            format!("Target Device ID (0x{:x}) is an Invalid Device ID. Please check your connections to the Target Device.", word & 0x3FE0)
                        } else {
                            "No MCU detected. Check the five wires: MCLR, the supply, ground, the clock (PGC) and the data (PGD).".to_owned()
                        });
                        self.trouble = Some(Trouble::NoAnswer);
                        self.done = Some(false);
                    }
                    None if ipe => {
                        self.say(format!("Target Device ID (0x{:x}) is an Invalid Device ID. Please check your connections to the Target Device.", word & 0x3FE0));
                        self.trouble = Some(Trouble::NoAnswer);
                        self.done = Some(false);
                    }
                    None => self.say(format!("Unknown device ID 0x{word:04X}")),
                }
            }
            Want::Config => {
                self.config = Some(word);
                self.read.config = Some(word);
                if !ipe {
                    self.say(format!("Configuration word: 0x{word:04X}"));
                }
            }
            Want::Program(address, None) => {
                if word != BLANK {
                    self.read.program.push((address, word));
                }
            }
            Want::Data(address, None) => {
                if word as u8 != 0xFF {
                    self.read.data.push((address, word as u8));
                }
            }
            Want::Program(address, Some(wanted)) => {
                if word != wanted {
                    self.mismatch("program memory", address, wanted, word);
                }
            }
            Want::Data(address, Some(wanted)) => {
                if word as u8 != wanted {
                    self.mismatch("EEData memory", address, u16::from(wanted), word & 0xFF);
                }
            }
            Want::ConfigIs(wanted) => {
                self.config = Some(word);
                if word != wanted {
                    self.mismatch("configuration memory", 0x2007, wanted, word);
                }
            }
            Want::Blank => {
                self.blank_checked = true;
                if word != BLANK {
                    self.filled += 1;
                }
            }
        }
    }

    fn mismatch(&mut self, memory: &str, address: usize, wanted: u16, word: u16) {
        self.mismatches += 1;
        if self.mismatches > 1 {
            return;
        }
        if self.voice == Voice::Ipe {
            self.say(format!("{memory}\nAddress: {address:x} Expected Value: {wanted:x} Received Value: {word:x}"));
            self.say(if self.farewell.as_deref() == Some("Verification successful.") { "Verify failed" } else { "Failed to program device" }.to_owned());
        } else {
            let place = match memory {
                "program memory" => format!("program memory 0x{address:04X}"),
                "EEData memory" => format!("EEPROM 0x{address:02X}"),
                _ => "configuration word".to_owned(),
            };
            self.say(format!("Verify failed at {place}: 0x{wanted:04X} written, 0x{word:04X} read."));
            self.say(
                "What was read is not what was written. Check that MCLR, PGC and PGD go to the right legs of this chip, and that it has its supply."
                    .to_owned(),
            );
        }
        self.trouble = Some(Trouble::Mismatch);
        self.done = Some(false);
    }

    fn finish(&mut self) {
        if self.mismatches != 0 {
            self.done = Some(false);
            return;
        }
        let ipe = self.voice == Voice::Ipe;
        if self.blank_checked {
            let filled = self.filled;
            self.say(match (ipe, filled) {
                (true, 0) => "Blank check complete, device is blank.".to_owned(),
                (true, _) => "Blank check complete, device is not blank.".to_owned(),
                (false, 0) => "The chip is blank: every word of it is as an erased chip has it.".to_owned(),
                (false, _) => format!("The chip is not blank: {filled} words of it hold something."),
            });
        } else if let Some(farewell) = self.farewell.take() {
            self.say(farewell);
        } else if self.phase == "Verifying" {
            self.say("Verify: OK. The chip holds what was written.".to_owned());
        }
        self.phase = "Done";
        self.progress = 1.0;
        self.done = Some(true);
    }
}

/// Why a task did not succeed, for whoever explains it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// The chip said nothing: it is not there, not powered, or not reached.
    NoAnswer,
    /// A chip answered, and it is another one than was expected.
    OtherChip(Kind),
    /// What was read back is not what was written.
    Mismatch,
}
