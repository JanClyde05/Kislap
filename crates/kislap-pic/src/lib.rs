//! Two mid-range PIC microcontrollers in software: the PIC16F877A, with forty pins, and the
//! PIC16F84A, with eighteen.
//!
//! They run real programs: the `.hex` file that mikroC, MPLAB or any other compiler makes.
//! Nothing about a program is known in advance. Every instruction is read from the program
//! memory and carried out as the chip carries it out, with the timers counting the same
//! instruction cycles.
//!
//! Like the real ones they come empty and are filled by a programmer, a bit at a time over
//! two wires, with a third raised to 13 V: `icsp` has both ends of that.
//!
//! The chip does not know about volts. Whoever uses it says what each pin sees from outside
//! and asks what each pin does.

pub mod icsp;

/// Which chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    P16F877A,
    P16F84A,
}

/// What one of the chip's legs is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    /// A pin of a port: the port (0 = A to 4 = E) and the bit.
    Port(u8, u8),
    /// The reset pin, which is also where the programmer puts 13 V.
    Reset,
    Supply,
    Ground,
    /// The two pins the crystal goes between.
    ClockIn,
    ClockOut,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::P16F877A => "PIC16F877A",
            Kind::P16F84A => "PIC16F84A",
        }
    }

    pub fn named(name: &str) -> Option<Kind> {
        let name = name.to_ascii_uppercase().replace("PIC", "P");
        match name.as_str() {
            "P16F877A" => Some(Kind::P16F877A),
            "P16F84A" => Some(Kind::P16F84A),
            _ => None,
        }
    }

    /// Words of program memory.
    pub fn words(self) -> usize {
        match self {
            Kind::P16F877A => 8192,
            Kind::P16F84A => 1024,
        }
    }

    /// Bytes of permanent memory.
    pub fn eeprom(self) -> usize {
        match self {
            Kind::P16F877A => 256,
            Kind::P16F84A => 64,
        }
    }

    /// The number by which a programmer knows the chip, with its revision left as nought.
    pub fn device_id(self) -> u16 {
        match self {
            Kind::P16F877A => 0x0E20,
            Kind::P16F84A => 0x0560,
        }
    }

    /// The legs in the order they are numbered, the first being leg 1, and the name printed
    /// beside each in the data sheet.
    pub fn legs(self) -> &'static [(Leg, &'static str)] {
        use Leg::*;
        match self {
            Kind::P16F877A => &[
                (Reset, "MCLR"),
                (Port(0, 0), "RA0"),
                (Port(0, 1), "RA1"),
                (Port(0, 2), "RA2"),
                (Port(0, 3), "RA3"),
                (Port(0, 4), "RA4"),
                (Port(0, 5), "RA5"),
                (Port(4, 0), "RE0"),
                (Port(4, 1), "RE1"),
                (Port(4, 2), "RE2"),
                (Supply, "VDD"),
                (Ground, "VSS"),
                (ClockIn, "OSC1"),
                (ClockOut, "OSC2"),
                (Port(2, 0), "RC0"),
                (Port(2, 1), "RC1"),
                (Port(2, 2), "RC2"),
                (Port(2, 3), "RC3"),
                (Port(3, 0), "RD0"),
                (Port(3, 1), "RD1"),
                (Port(3, 2), "RD2"),
                (Port(3, 3), "RD3"),
                (Port(2, 4), "RC4"),
                (Port(2, 5), "RC5"),
                (Port(2, 6), "RC6"),
                (Port(2, 7), "RC7"),
                (Port(3, 4), "RD4"),
                (Port(3, 5), "RD5"),
                (Port(3, 6), "RD6"),
                (Port(3, 7), "RD7"),
                (Ground, "VSS"),
                (Supply, "VDD"),
                (Port(1, 0), "RB0"),
                (Port(1, 1), "RB1"),
                (Port(1, 2), "RB2"),
                (Port(1, 3), "RB3"),
                (Port(1, 4), "RB4"),
                (Port(1, 5), "RB5"),
                (Port(1, 6), "RB6"),
                (Port(1, 7), "RB7"),
            ],
            Kind::P16F84A => &[
                (Port(0, 2), "RA2"),
                (Port(0, 3), "RA3"),
                (Port(0, 4), "RA4"),
                (Reset, "MCLR"),
                (Ground, "VSS"),
                (Port(1, 0), "RB0"),
                (Port(1, 1), "RB1"),
                (Port(1, 2), "RB2"),
                (Port(1, 3), "RB3"),
                (Port(1, 4), "RB4"),
                (Port(1, 5), "RB5"),
                (Port(1, 6), "RB6"),
                (Port(1, 7), "RB7"),
                (Supply, "VDD"),
                (ClockOut, "OSC2"),
                (ClockIn, "OSC1"),
                (Port(0, 0), "RA0"),
                (Port(0, 1), "RA1"),
            ],
        }
    }

    /// How many bits each port has: A to E.
    fn widths(self) -> [u8; 5] {
        match self {
            Kind::P16F877A => [6, 8, 8, 8, 3],
            Kind::P16F84A => [5, 8, 0, 0, 0],
        }
    }
}

/// What a pin does to whatever is connected to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drive {
    Low,
    High,
    /// An input, or the one pin that can only pull down while it is not pulling.
    Float,
    /// An input of port B with its weak pull-up on.
    PullUp,
}

/// How the configuration word says the clock is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clock {
    /// A crystal up to 200 kHz, up to 4 MHz, or above.
    Low,
    Crystal,
    Fast,
    /// A resistor and a capacitor.
    ResistorCapacitor,
}

const C: u8 = 0x01;
const DC: u8 = 0x02;
const Z: u8 = 0x04;

/// The configuration word of an erased chip: every bit a one.
pub const BLANK: u16 = 0x3FFF;

pub struct Pic {
    kind: Kind,
    /// The program memory: words of fourteen bits.
    pub(crate) flash: Vec<u16>,
    /// The four words a programmer may write anything into, and the configuration word.
    pub(crate) ids: [u16; 4],
    pub(crate) config: u16,
    pub(crate) eeprom: Vec<u8>,
    /// The memory, by the nine bits of its full address.
    ram: [u8; 512],
    w: u8,
    pc: u16,
    stack: [u16; 8],
    depth: usize,
    /// Instruction cycles since the reset: a quarter of the clock.
    cycles: u64,
    sleeping: bool,
    held: bool,
    fault: Option<String>,
    changed: bool,
    /// The ports as the program wrote them, which way each bit goes, and what the outside
    /// puts on the pins: A to E.
    latch: [u8; 5],
    tris: [u8; 5],
    input: [u8; 5],
    last: [u8; 10],
    option: u8,
    /// Cycles the first timer's prescaler has counted, and the watchdog's.
    scaled: u32,
    watched: u64,
    timer1_left: u32,
    timer2_left: u32,
    timer2_post: u8,
    /// Where the pulses of the two pulse-width outputs are in their period.
    pulse: [bool; 2],
    adc_due: u64,
    analog: [f32; 8],
    supply: f32,
    serial_out: Vec<u8>,
    /// The two bytes that must be written before the permanent memory can be.
    unlock: u8,
    /// Cycles of the clock a second: the crystal. Only the watchdog needs to know.
    hertz: u64,
}

impl Pic {
    pub fn new(kind: Kind) -> Self {
        let mut chip = Self {
            kind,
            flash: vec![BLANK; kind.words()],
            ids: [BLANK; 4],
            config: BLANK,
            eeprom: vec![0xFF; kind.eeprom()],
            ram: [0; 512],
            w: 0,
            pc: 0,
            stack: [0; 8],
            depth: 0,
            cycles: 0,
            sleeping: false,
            held: false,
            fault: None,
            changed: false,
            latch: [0; 5],
            tris: [0xFF; 5],
            input: [0; 5],
            last: [0; 10],
            option: 0xFF,
            scaled: 0,
            watched: 0,
            timer1_left: 0,
            timer2_left: 0,
            timer2_post: 0,
            pulse: [false; 2],
            adc_due: 0,
            analog: [0.0; 8],
            supply: 5.0,
            serial_out: Vec::new(),
            unlock: 0,
            hertz: 4_000_000,
        };
        chip.reset();
        chip
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// Loads a program in Intel HEX, as mikroC and MPLAB write it: the program, the
    /// configuration word at 0x2007 and the permanent memory at 0x2100, each word as two
    /// bytes. Returns how many words of program it holds.
    pub fn load_hex(&mut self, text: &str) -> Result<usize, String> {
        let image = Image::parse(text, self.kind)?;
        self.flash.fill(BLANK);
        for (address, word) in &image.program {
            self.flash[*address] = *word;
        }
        self.config = image.config.unwrap_or(BLANK);
        self.eeprom.fill(0xFF);
        for (address, byte) in &image.data {
            self.eeprom[*address] = *byte;
        }
        self.reset();
        Ok(image.program.len())
    }

    /// What the chip holds, as a HEX file that could be loaded again.
    pub fn image(&self) -> String {
        let mut bytes: Vec<(usize, u8)> = Vec::new();
        for (address, word) in self.flash.iter().enumerate() {
            if *word != BLANK {
                bytes.push((2 * address, *word as u8));
                bytes.push((2 * address + 1, (*word >> 8) as u8));
            }
        }
        let mut text = String::new();
        let mut line = |address: usize, kind: u8, data: &[u8]| {
            let mut row = vec![data.len() as u8, (address >> 8) as u8, address as u8, kind];
            row.extend_from_slice(data);
            let sum = row.iter().fold(0u8, |sum, byte| sum.wrapping_add(*byte));
            row.push(sum.wrapping_neg());
            text.push(':');
            for byte in row {
                text.push_str(&format!("{byte:02X}"));
            }
            text.push('\n');
        };
        let mut index = 0;
        while index < bytes.len() {
            let start = bytes[index].0;
            let mut data = vec![bytes[index].1];
            index += 1;
            while index < bytes.len() && data.len() < 16 && bytes[index].0 == start + data.len() {
                data.push(bytes[index].1);
                index += 1;
            }
            line(start, 0, &data);
        }
        line(0x400E, 0, &[self.config as u8, (self.config >> 8) as u8]);
        for (address, byte) in self.eeprom.iter().enumerate() {
            if *byte != 0xFF {
                line(0x4200 + 2 * address, 0, &[*byte, 0]);
            }
        }
        line(0, 1, &[]);
        text
    }

    pub fn is_blank(&self) -> bool {
        self.flash.iter().all(|word| *word == BLANK)
    }

    pub fn config(&self) -> u16 {
        self.config
    }

    /// How the configuration word says the clock is made.
    pub fn clock(&self) -> Clock {
        match self.config & 3 {
            0 => Clock::Low,
            1 => Clock::Crystal,
            2 => Clock::Fast,
            _ => Clock::ResistorCapacitor,
        }
    }

    /// Whether the watchdog is on: a program that does not clear it is started again.
    pub fn watchdog(&self) -> bool {
        self.config & 0x0004 != 0
    }

    /// As the reset pin does: the program starts again, the memory is as it was left.
    pub fn reset(&mut self) {
        self.pc = 0;
        self.depth = 0;
        self.w = 0;
        self.cycles = 0;
        self.sleeping = false;
        self.fault = None;
        self.changed = true;
        self.latch = [0; 5];
        self.tris = [0xFF; 5];
        self.option = 0xFF;
        self.scaled = 0;
        self.watched = 0;
        self.pulse = [false; 2];
        self.adc_due = 0;
        self.unlock = 0;
        // The registers that have a value after a reset; the memory proper keeps what it had.
        for bank in 0..4 {
            self.ram[bank << 7 | 0x03] = 0x18;
            self.ram[bank << 7 | 0x0A] = 0;
            self.ram[bank << 7 | 0x0B] = 0;
        }
        for address in [0x0C, 0x0D, 0x10, 0x12, 0x14, 0x17, 0x18, 0x1D, 0x1F, 0x8C, 0x8D, 0x9F] {
            self.ram[address] = 0;
        }
        self.ram[0x92] = 0xFF;
        self.ram[0x98] = 0x02;
    }

    /// Holds the chip in reset, or lets it go.
    pub fn hold(&mut self, held: bool) {
        if self.held && !held {
            self.reset();
        }
        if held != self.held {
            self.changed = true;
        }
        self.held = held;
    }

    pub fn is_held(&self) -> bool {
        self.held
    }

    /// Instruction cycles since the reset. With a crystal of 20 MHz, five million are a second.
    pub fn cycles(&self) -> u64 {
        self.cycles
    }

    /// Says what the crystal is. An instruction cycle is four of its beats.
    pub fn set_hertz(&mut self, hertz: u64) {
        self.hertz = hertz.max(4);
    }

    pub fn hertz(&self) -> u64 {
        self.hertz
    }

    pub fn fault(&self) -> Option<&str> {
        self.fault.as_deref()
    }

    /// What a pin of a port does.
    pub fn drive(&self, port: usize, bit: u8) -> Drive {
        let mask = 1u8 << bit;
        if self.held || bit >= self.kind.widths()[port] {
            return Drive::Float;
        }
        if self.tris[port] & mask != 0 {
            // Port B has weak pull-ups that one bit of the option register switches on.
            return if port == 1 && self.option & 0x80 == 0 { Drive::PullUp } else { Drive::Float };
        }
        let high = self.level_out(port) & mask != 0;
        match (port, bit, high) {
            // RA4 can only pull down: left high, it lets go.
            (0, 4, true) => Drive::Float,
            (_, _, true) => Drive::High,
            _ => Drive::Low,
        }
    }

    /// Says what a pin sees from outside: high or low.
    pub fn set_level(&mut self, port: usize, bit: u8, high: bool) {
        let mask = 1u8 << bit;
        let was = self.input[port] & mask != 0;
        if was == high {
            return;
        }
        self.input[port] ^= mask;
        if port == 1 && self.tris[1] & mask != 0 {
            // RB0 has an interrupt of its own, on the edge the option register names; a
            // change on RB4 to RB7 has another.
            if bit == 0 && high == (self.option & 0x40 != 0) {
                self.ram[0x0B] |= 0x02;
            }
            if bit >= 4 {
                self.ram[0x0B] |= 0x01;
            }
        }
    }

    /// Says how many volts an analogue input (AN0 to AN7) sees, and what the supply is.
    pub fn set_volts(&mut self, channel: usize, volts: f32, supply: f32) {
        if let Some(slot) = self.analog.get_mut(channel) {
            *slot = volts;
        }
        self.supply = supply;
    }

    /// What the program has sent out of its serial port since this was last asked.
    pub fn take_serial(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.serial_out)
    }

    /// The levels a port's outputs are at: what the program wrote, or what the pulse-width
    /// outputs make of the pins they have.
    fn level_out(&self, port: usize) -> u8 {
        let mut level = self.latch[port];
        if port == 2 && self.kind == Kind::P16F877A {
            for (channel, register, bit) in [(0, 0x17, 2u8), (1, 0x1D, 1u8)] {
                if self.ram[register] & 0x0C == 0x0C {
                    level = if self.pulse[channel] { level | 1 << bit } else { level & !(1 << bit) };
                }
            }
        }
        level
    }

    fn pins_changed(&mut self) -> bool {
        let mut now = [0u8; 10];
        for port in 0..5 {
            now[2 * port] = self.tris[port];
            now[2 * port + 1] = self.level_out(port) & !self.tris[port];
        }
        now[9] |= self.option & 0x80;
        std::mem::replace(&mut self.last, now) != now
    }

    /// Runs for `cycles` instruction cycles, or until a pin begins to do something else,
    /// whichever comes first. Returns how many cycles it ran, and whether it stopped for a
    /// pin.
    pub fn run(&mut self, cycles: u64) -> (u64, bool) {
        let start = self.cycles;
        let end = start + cycles;
        if self.held {
            self.cycles = end;
            return (cycles, std::mem::take(&mut self.changed));
        }
        self.changed = false;
        while self.cycles < end && self.fault.is_none() && !self.changed {
            let spent = if self.sleeping { 1 } else { self.step() };
            self.cycles += u64::from(spent);
            if self.tick(spent) {
                self.changed = true;
            }
            self.interrupt();
        }
        (self.cycles - start, self.changed)
    }

    /// Takes an interrupt, if one is asked for and allowed.
    fn interrupt(&mut self) {
        let intcon = self.ram[0x0B];
        let mut asked = intcon & (intcon >> 3) & 0x07 != 0;
        if self.kind == Kind::P16F877A && intcon & 0x40 != 0 {
            asked |= self.ram[0x0C] & self.ram[0x8C] != 0 || self.ram[0x0D] & self.ram[0x8D] != 0;
        }
        if !asked {
            return;
        }
        // Anything that asks wakes it; only with the master switch on does it go to the vector.
        self.sleeping = false;
        if intcon & 0x80 != 0 {
            self.push(self.pc);
            self.set_register(0x0B, intcon & 0x7F);
            self.pc = 0x0004;
            self.cycles += 2;
        }
    }

    fn push(&mut self, address: u16) {
        self.stack[self.depth & 7] = address;
        self.depth = (self.depth + 1) & 7;
    }

    fn pop(&mut self) -> u16 {
        self.depth = (self.depth + 7) & 7;
        self.stack[self.depth]
    }

    /// The registers every bank has in the same place, kept the same in all of them.
    fn set_register(&mut self, low: usize, value: u8) {
        for bank in 0..4 {
            self.ram[bank << 7 | low] = value;
        }
    }

    fn status(&self) -> u8 {
        self.ram[0x03]
    }

    fn flag(&mut self, flag: u8, on: bool) {
        let status = if on { self.status() | flag } else { self.status() & !flag };
        self.set_register(0x03, status);
    }

    /// The full address of a register, from the seven bits an instruction has and the bank
    /// the status register selects. Through register 0 it is the pointer that is used.
    fn address(&self, file: u16) -> usize {
        let file = (file & 0x7F) as usize;
        if file == 0 {
            usize::from(self.ram[0x04]) | usize::from(self.status() & 0x80) << 1
        } else {
            file | usize::from(self.status() & 0x60) << 2
        }
    }

    /// Where a register really is: the same register seen from another bank.
    fn place(&self, address: usize) -> usize {
        let (bank, low) = (address >> 7, address & 0x7F);
        match self.kind {
            Kind::P16F877A => match low {
                0x02 | 0x03 | 0x04 | 0x0A | 0x0B => low,
                0x01 | 0x06 if bank >= 2 => (bank - 2) << 7 | low,
                0x70..=0x7F => low,
                _ => address,
            },
            // Its two banks hold the same memory, and above that there is nothing.
            Kind::P16F84A => match low {
                0x02 | 0x03 | 0x04 | 0x0A | 0x0B | 0x0C..=0x4F => low,
                _ => (bank & 1) << 7 | low,
            },
        }
    }

    fn read(&mut self, address: usize) -> u8 {
        let address = self.place(address);
        let big = self.kind == Kind::P16F877A;
        match address {
            0x00 | 0x80 | 0x100 | 0x180 => 0,
            0x02 => self.pc as u8,
            0x05..=0x09 => {
                let port = address - 0x05;
                if !big && port >= 2 {
                    // On the small chip these two are the permanent memory's registers.
                    return self.ram[address];
                }
                let mut seen = self.input[port] & self.tris[port] | self.level_out(port) & !self.tris[port];
                // Pins set to measure a voltage read as nought.
                if big && self.ram[0x9F] & 0x0E != 0x06 {
                    match port {
                        0 => seen &= 0x10,
                        4 => seen = 0,
                        _ => {}
                    }
                }
                seen & (0xFFu16 >> (8 - self.kind.widths()[port])) as u8
            }
            0x81 => self.option,
            0x85..=0x89 => {
                let port = address - 0x85;
                if !big && port >= 2 {
                    return self.ram[address] & 0x1F;
                }
                self.tris[port]
            }
            // The serial port is always ready for the next byte.
            0x0C if big => self.ram[0x0C] | if self.ram[0x98] & 0x20 != 0 { 0x10 } else { 0 },
            0x98 if big => self.ram[0x98] | 0x02,
            _ => self.ram[address & 0x1FF],
        }
    }

    fn write(&mut self, address: usize, value: u8) {
        let address = self.place(address);
        let big = self.kind == Kind::P16F877A;
        match address {
            0x00 | 0x80 | 0x100 | 0x180 => {}
            0x01 => {
                self.ram[0x01] = value;
                self.scaled = 0;
            }
            0x02 => {
                // A sum into the program counter: a jump through a table.
                self.pc = u16::from(value) | u16::from(self.ram[0x0A] & 0x1F) << 8;
                self.cycles += 1;
            }
            0x03 => self.set_register(0x03, value & 0xE7 | self.status() & 0x18),
            0x04 | 0x0A | 0x0B => self.set_register(address, value),
            0x05..=0x09 if big || address <= 0x06 => {
                self.latch[address - 0x05] = value;
                if self.pins_changed() {
                    self.changed = true;
                }
            }
            0x81 => self.option = value,
            0x85..=0x89 if big || address <= 0x86 => {
                self.tris[address - 0x85] = value;
                if self.pins_changed() {
                    self.changed = true;
                }
            }
            0x17 | 0x1D if big => {
                self.ram[address] = value;
                if self.pins_changed() {
                    self.changed = true;
                }
            }
            0x19 if big => {
                if self.ram[0x98] & 0x20 != 0 {
                    self.serial_out.push(value);
                }
            }
            0x1F if big => {
                self.ram[0x1F] = value;
                if value & 0x05 == 0x05 && self.adc_due == 0 {
                    self.adc_due = self.cycles + 24;
                }
            }
            // The permanent memory: its control register, on either chip.
            0x18C if big => self.permanent(value, 0x10D, 0x10C),
            0x88 if !big => self.permanent(value, 0x09, 0x08),
            0x18D if big => self.unlock = if value == 0x55 { 1 } else if value == 0xAA && self.unlock == 1 { 2 } else { 0 },
            0x89 if !big => self.unlock = if value == 0x55 { 1 } else if value == 0xAA && self.unlock == 1 { 2 } else { 0 },
            _ => self.ram[address & 0x1FF] = value,
        }
    }

    /// The control register of the permanent memory was written: a byte is read, or, after
    /// the two bytes that unlock it, written.
    fn permanent(&mut self, value: u8, address: usize, data: usize) {
        let at = self.ram[address] as usize % self.eeprom.len();
        if value & 0x01 != 0 {
            self.ram[data] = self.eeprom[at];
        }
        if value & 0x06 == 0x06 && self.unlock == 2 {
            self.eeprom[at] = self.ram[data];
        }
        self.unlock = 0;
        let place = if self.kind == Kind::P16F877A { 0x18C } else { 0x88 };
        self.ram[place] = value & 0x84;
    }

    /// Lets instruction cycles pass for everything that counts them. Returns whether a pin
    /// does something else afterwards.
    fn tick(&mut self, spent: u32) -> bool {
        // The first timer, behind its prescaler unless the watchdog has that.
        if self.option & 0x20 == 0 {
            let divider = if self.option & 0x08 != 0 { 1 } else { 2u32 << (self.option & 7) };
            self.scaled += spent;
            while self.scaled >= divider {
                self.scaled -= divider;
                let (count, over) = self.ram[0x01].overflowing_add(1);
                self.ram[0x01] = count;
                if self.kind == Kind::P16F877A {
                    self.ram[0x101] = count;
                }
                if over {
                    let intcon = self.ram[0x0B] | 0x04;
                    self.set_register(0x0B, intcon);
                }
            }
        }
        if self.config & 0x0004 != 0 {
            self.watched += u64::from(spent);
        }
        if self.kind != Kind::P16F877A {
            return false;
        }
        let mut changed = false;
        // The second timer: sixteen bits.
        let t1con = self.ram[0x10];
        if t1con & 0x01 != 0 && t1con & 0x02 == 0 {
            let divider = 1u32 << (t1con >> 4 & 3);
            self.timer1_left += spent;
            while self.timer1_left >= divider {
                self.timer1_left -= divider;
                let count = (u16::from(self.ram[0x0F]) << 8 | u16::from(self.ram[0x0E])).wrapping_add(1);
                self.ram[0x0E] = count as u8;
                self.ram[0x0F] = (count >> 8) as u8;
                if count == 0 {
                    self.ram[0x0C] |= 0x01;
                }
            }
        }
        // The third, which also makes the pulses: it counts to a number and begins again.
        let t2con = self.ram[0x12];
        if t2con & 0x04 != 0 {
            let divider = [1u32, 4, 16, 16][(t2con & 3) as usize];
            self.timer2_left += spent;
            while self.timer2_left >= divider {
                self.timer2_left -= divider;
                let count = self.ram[0x11];
                if count >= self.ram[0x92] {
                    self.ram[0x11] = 0;
                    self.timer2_post += 1;
                    if self.timer2_post > t2con >> 3 & 0x0F {
                        self.timer2_post = 0;
                        self.ram[0x0C] |= 0x02;
                    }
                    for (channel, duty) in [(0, 0x15), (1, 0x1B)] {
                        let high = self.ram[duty] != 0;
                        changed |= self.pulse[channel] != high;
                        self.pulse[channel] = high;
                    }
                } else {
                    self.ram[0x11] = count + 1;
                    for (channel, duty) in [(0, 0x15), (1, 0x1B)] {
                        if self.ram[0x11] == self.ram[duty] && self.pulse[channel] {
                            self.pulse[channel] = false;
                            changed = true;
                        }
                    }
                }
            }
        }
        if self.adc_due != 0 && self.cycles >= self.adc_due {
            self.adc_due = 0;
            let channel = (self.ram[0x1F] >> 3 & 7) as usize;
            let number = (self.analog[channel] / self.supply.max(0.1) * 1024.0).floor().clamp(0.0, 1023.0) as u16;
            // Set to the right, the low eight bits are in the low register; to the left,
            // the high eight in the high one.
            if self.ram[0x9F] & 0x80 != 0 {
                self.ram[0x1E] = (number >> 8) as u8;
                self.ram[0x9E] = number as u8;
            } else {
                self.ram[0x1E] = (number >> 2) as u8;
                self.ram[0x9E] = (number << 6) as u8;
            }
            self.ram[0x1F] &= !0x04;
            self.ram[0x0C] |= 0x40;
        }
        changed && self.pins_changed()
    }

    /// The watchdog has not been cleared for longer than it allows: about 18 ms, times its
    /// share of the prescaler.
    fn watchdog_bit(&mut self) -> bool {
        if self.config & 0x0004 == 0 {
            return false;
        }
        let share = if self.option & 0x08 != 0 { 1u64 << (self.option & 7) } else { 1 };
        self.watched > self.hertz / 4 * 18 / 1000 * share
    }

    /// Carries out one instruction. Returns the instruction cycles it took.
    fn step(&mut self) -> u32 {
        if self.watchdog_bit() {
            self.reset();
            return 1;
        }
        let at = self.pc as usize;
        let op = self.flash[at % self.flash.len()];
        self.pc = (self.pc + 1) & 0x1FFF;
        let file = op & 0x7F;
        let keep = op & 0x80 != 0;
        let literal = op as u8;
        match op >> 12 {
            0 => {
                let code = op >> 8 & 0x0F;
                if code == 0 {
                    if keep {
                        let address = self.address(file);
                        self.write(address, self.w);
                        return 1;
                    }
                    return match op & 0x7F {
                        0x00 | 0x20 | 0x40 | 0x60 => 1,
                        0x08 => {
                            self.pc = self.pop();
                            2
                        }
                        0x09 => {
                            self.pc = self.pop();
                            let intcon = self.ram[0x0B] | 0x80;
                            self.set_register(0x0B, intcon);
                            2
                        }
                        0x62 => {
                            self.option = self.w;
                            1
                        }
                        0x63 => {
                            self.sleeping = true;
                            self.watched = 0;
                            1
                        }
                        0x64 => {
                            self.watched = 0;
                            1
                        }
                        0x65..=0x67 => {
                            let port = (op & 3) as usize;
                            self.tris[port - 1] = self.w;
                            if self.pins_changed() {
                                self.changed = true;
                            }
                            1
                        }
                        _ => self.bad(op, at),
                    };
                }
                if code == 1 {
                    if keep {
                        let address = self.address(file);
                        self.write(address, 0);
                    } else {
                        self.w = 0;
                    }
                    self.flag(Z, true);
                    return 1;
                }
                let address = self.address(file);
                let value = self.read(address);
                let mut cycles = 1;
                let result = match code {
                    0x2 => self.subtract(value, self.w),
                    0x3 => {
                        let result = value.wrapping_sub(1);
                        self.flag(Z, result == 0);
                        result
                    }
                    0x4 => {
                        let result = value | self.w;
                        self.flag(Z, result == 0);
                        result
                    }
                    0x5 => {
                        let result = value & self.w;
                        self.flag(Z, result == 0);
                        result
                    }
                    0x6 => {
                        let result = value ^ self.w;
                        self.flag(Z, result == 0);
                        result
                    }
                    0x7 => self.add(value, self.w),
                    0x8 => {
                        self.flag(Z, value == 0);
                        value
                    }
                    0x9 => {
                        let result = !value;
                        self.flag(Z, result == 0);
                        result
                    }
                    0xA => {
                        let result = value.wrapping_add(1);
                        self.flag(Z, result == 0);
                        result
                    }
                    0xB | 0xF => {
                        let result = if code == 0xB { value.wrapping_sub(1) } else { value.wrapping_add(1) };
                        if result == 0 {
                            self.pc = (self.pc + 1) & 0x1FFF;
                            cycles = 2;
                        }
                        result
                    }
                    0xC => {
                        let carry = self.status() & C;
                        self.flag(C, value & 1 != 0);
                        value >> 1 | carry << 7
                    }
                    0xD => {
                        let carry = self.status() & C;
                        self.flag(C, value & 0x80 != 0);
                        value << 1 | carry
                    }
                    _ => value << 4 | value >> 4,
                };
                if keep {
                    self.write(address, result);
                } else {
                    self.w = result;
                }
                cycles
            }
            1 => {
                let address = self.address(file);
                let bit = 1u8 << (op >> 7 & 7);
                let value = self.read(address);
                match op >> 10 & 3 {
                    0 => self.write(address, value & !bit),
                    1 => self.write(address, value | bit),
                    test => {
                        // Skip the next instruction if the bit is clear, or if it is set.
                        if (value & bit != 0) == (test == 3) {
                            self.pc = (self.pc + 1) & 0x1FFF;
                            return 2;
                        }
                    }
                }
                1
            }
            2 => {
                if op & 0x0800 == 0 {
                    self.push(self.pc);
                }
                self.pc = op & 0x07FF | u16::from(self.ram[0x0A] & 0x18) << 8;
                2
            }
            _ => match op >> 8 & 0x0F {
                0x0..=0x3 => {
                    self.w = literal;
                    1
                }
                0x4..=0x7 => {
                    self.w = literal;
                    self.pc = self.pop();
                    2
                }
                0x8 => {
                    self.w |= literal;
                    self.flag(Z, self.w == 0);
                    1
                }
                0x9 => {
                    self.w &= literal;
                    self.flag(Z, self.w == 0);
                    1
                }
                0xA => {
                    self.w ^= literal;
                    self.flag(Z, self.w == 0);
                    1
                }
                0xC | 0xD => {
                    self.w = self.subtract(literal, self.w);
                    1
                }
                0xE | 0xF => {
                    self.w = self.add(literal, self.w);
                    1
                }
                _ => self.bad(op, at),
            },
        }
    }

    fn add(&mut self, a: u8, b: u8) -> u8 {
        let result = a.wrapping_add(b);
        self.flag(C, u16::from(a) + u16::from(b) > 0xFF);
        self.flag(DC, (a & 0x0F) + (b & 0x0F) > 0x0F);
        self.flag(Z, result == 0);
        result
    }

    /// `a - b`. The carry is set when nothing had to be borrowed.
    fn subtract(&mut self, a: u8, b: u8) -> u8 {
        let result = a.wrapping_sub(b);
        self.flag(C, a >= b);
        self.flag(DC, (a & 0x0F) >= (b & 0x0F));
        self.flag(Z, result == 0);
        result
    }

    fn bad(&mut self, op: u16, at: usize) -> u32 {
        self.fault = Some(format!(
            "The program ran into 0x{op:04X} at address 0x{at:04X}, which is no instruction of this chip."
        ));
        1
    }
}

/// What a HEX file holds for one of these chips.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Image {
    /// The words of the program, by their address, in order.
    pub program: Vec<(usize, u16)>,
    pub config: Option<u16>,
    /// The bytes of the permanent memory, by their address.
    pub data: Vec<(usize, u8)>,
}

impl Image {
    pub fn parse(text: &str, kind: Kind) -> Result<Self, String> {
        let mut bytes: std::collections::BTreeMap<usize, u8> = std::collections::BTreeMap::new();
        let mut base = 0usize;
        for (number, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let bad = |what: &str| format!("line {} of the program {what}", number + 1);
            let digits = line.strip_prefix(':').ok_or_else(|| bad("does not begin with a colon"))?;
            if digits.len() < 10 || digits.len() % 2 != 0 {
                return Err(bad("is cut short"));
            }
            let row: Vec<u8> = (0..digits.len() / 2)
                .map(|index| u8::from_str_radix(&digits[2 * index..2 * index + 2], 16))
                .collect::<Result<_, _>>()
                .map_err(|_| bad("has something that is not a hexadecimal figure"))?;
            let length = row[0] as usize;
            if row.len() != length + 5 {
                return Err(bad("is not as long as it says"));
            }
            if row.iter().fold(0u8, |sum, byte| sum.wrapping_add(*byte)) != 0 {
                return Err(bad("fails its checksum"));
            }
            let address = usize::from(row[1]) << 8 | usize::from(row[2]);
            match row[3] {
                0 => {
                    for (offset, byte) in row[4..4 + length].iter().enumerate() {
                        bytes.insert(base + address + offset, *byte);
                    }
                }
                1 => break,
                4 => base = (usize::from(row[4]) << 8 | usize::from(row[5])) << 16,
                _ => {}
            }
        }
        let word_at = |address: usize| -> Option<u16> {
            let low = bytes.get(&(2 * address))?;
            let high = bytes.get(&(2 * address + 1)).copied().unwrap_or(0x3F);
            Some((u16::from(*low) | u16::from(high) << 8) & 0x3FFF)
        };
        let mut image = Image::default();
        let words: std::collections::BTreeSet<usize> = bytes.keys().map(|address| address / 2).collect();
        for address in words {
            let Some(word) = word_at(address) else {
                continue;
            };
            match address {
                0x2007 => image.config = Some(word),
                0x2000..=0x20FF => {}
                0x2100..=0x21FF => {
                    if address - 0x2100 < kind.eeprom() {
                        image.data.push((address - 0x2100, word as u8));
                    }
                }
                _ if address < kind.words() => image.program.push((address, word)),
                _ => {
                    return Err(format!(
                        "the program is larger than the {} words of a {}: it was made for another chip",
                        kind.words(),
                        kind.name()
                    ))
                }
            }
        }
        if image.program.is_empty() {
            return Err("the program is empty".to_owned());
        }
        Ok(image)
    }
}

/// What the configuration word sets, in the words of mikroProg Suite.
pub fn describe_config(config: u16, kind: Kind) -> Vec<(&'static str, String)> {
    let on = |bit: u16| config & bit != 0;
    let mut lines = vec![
        (
            "Oscillator",
            match config & 3 {
                0 => "LP: a crystal up to 200 kHz",
                1 => "XT: a crystal up to 4 MHz",
                2 => "HS: a crystal above 4 MHz",
                _ => "RC: a resistor and a capacitor",
            }
            .to_owned(),
        ),
        ("Watchdog timer", if on(0x0004) { "On" } else { "Off" }.to_owned()),
        ("Power-up timer", if on(0x0008) { "Off" } else { "On" }.to_owned()),
    ];
    if kind == Kind::P16F877A {
        lines.push(("Brown-out reset", if on(0x0040) { "On" } else { "Off" }.to_owned()));
        lines.push(("Low-voltage programming", if on(0x0080) { "On: RB3 is taken" } else { "Off" }.to_owned()));
        lines.push(("Code protection", if on(0x2000) { "Off" } else { "On" }.to_owned()));
    } else {
        lines.push(("Code protection", if config & 0x3FF0 == 0x3FF0 { "Off" } else { "On" }.to_owned()));
    }
    lines
}
