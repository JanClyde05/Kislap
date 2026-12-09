//! An ATmega328P, the chip of the Arduino Uno and Nano, in software.
//!
//! It runs real firmware: the very `.hex` file the Arduino IDE would send to a board. Nothing
//! is scripted and nothing about a sketch is known in advance. Every instruction is read
//! from the flash memory and carried out as the chip carries it out, with the timers, the
//! analogue converter, the serial port and the two-wire bus counting the same clock cycles.
//!
//! The chip does not know about volts. Whoever uses it says what each pin sees from outside
//! ([`Avr::set_level`], [`Avr::set_volts`]) and asks what each pin does ([`Avr::drive`]).

mod io;
mod isp;
mod oled;
pub mod stk500;
mod tiny;

pub use isp::Isp;
pub use oled::Ssd1306;

/// Cycles a second of an Uno or a Nano: its 16 MHz crystal.
pub const CLOCK: u64 = 16_000_000;
/// How many clock cycles pass before the timers are told of them, where a chip does not
/// say how long nothing will happen in it ([`Model::quiet`]): a microsecond at 16 MHz.
const BATCH: u32 = 16;
/// And the most that pass where it does say: 64 µs at 16 MHz. Longer would gain nothing,
/// for the program looks at a timer more often than that, and a timer is told of the time
/// before anything looks at it.
const LONGEST: u32 = 1024;
/// The data space of the largest chip here: registers, input and output, and 2 KB of RAM.
const DATA_SPACE: usize = 0x900;

/// What differs from one AVR to another: how much memory it has, where its pins are, and
/// everything it has besides its processor.
pub trait Model: Default {
    const NAME: &'static str;
    /// Words of program memory.
    const FLASH_WORDS: usize;
    /// One past the last address of the data space.
    const DATA_END: usize;
    /// Where the memory proper begins: below it are the registers and input and output.
    const RAM_START: usize;
    /// How many words apart the places are that interrupts jump to.
    const VECTOR_WORDS: u16;
    /// The three bytes by which a programmer knows the chip.
    const SIGNATURE: [u8; 3];
    /// Words to a page, as a programmer writes the program memory.
    const PAGE_WORDS: usize;
    /// The fuses of a new chip: low, high, extended.
    const FUSES: [u8; 3];
    /// How many pins a program can use.
    const PINS: u8;
    /// The port and the bit of a pin, as an Arduino numbers the pins.
    fn place(pin: u8) -> (usize, u8);
    /// Clock cycles a second, as the fuses set them. Nought when the chip is set to use a
    /// crystal: there is none in it.
    fn hertz(fuses: &[u8; 3]) -> u64;
    fn read(&mut self, address: usize, now: u64, data: &[u8]) -> u8;
    /// Writes a register. Returns whether a pin does something else afterwards.
    fn write(&mut self, address: usize, value: u8, now: u64, displays: &mut [Ssd1306]) -> bool;
    /// Lets clock cycles pass. Returns whether a pin does something else afterwards.
    fn tick(&mut self, spent: u32, now: u64, displays: &mut [Ssd1306]) -> bool;
    /// How many clock cycles may pass before something happens in the chip by itself that
    /// cannot wait to be told: a timer raises an interrupt that is switched on, or moves a
    /// pin it has been given; a conversion or a byte on the bus is over. It is never more
    /// than is true: an interrupt told late is taken late, and a pulse told late is a
    /// pulse of the wrong width. What only sets a flag can wait, for the timers are told
    /// of the time before the program looks at anything of theirs. A chip that does not
    /// say is told a microsecond at a time, as every chip was.
    fn quiet(&self, _now: u64) -> u32 {
        BATCH
    }
    fn take_pending(&mut self) -> Option<u8>;
    /// Says what a pin sees from outside. Returns whether that is new.
    fn set_input(&mut self, port: usize, bit: u8, high: bool) -> bool;
    /// The levels a port's outputs are at.
    fn level_out(&self, port: usize) -> u8;
    /// Which pins of a port are outputs.
    fn direction(&self, port: usize) -> u8;
    /// What the program wrote to a port.
    fn latch(&self, port: usize) -> u8;
    /// Says how many volts a pin sees, for the converter, and what the supply is.
    fn set_analog(&mut self, pin: u8, volts: f32, supply: f32);
    fn take_serial(&mut self) -> Vec<u8>;
    /// A byte arrives at the serial port.
    fn receive(&mut self, byte: u8);
    /// The memory that keeps what it holds without power.
    fn eeprom(&mut self) -> &mut Vec<u8>;
}

/// The ATmega328P of an Arduino Uno or Nano.
pub type Avr = Core<io::Io>;
/// The ATtiny85: eight pins, five or six of them for the program.
pub type Tiny85 = Core<tiny::Io>;

const C: u8 = 0x01;
const Z: u8 = 0x02;
const N: u8 = 0x04;
const V: u8 = 0x08;
const S: u8 = 0x10;
const H: u8 = 0x20;
const T: u8 = 0x40;
const I: u8 = 0x80;

/// What a pin does to whatever is connected to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drive {
    /// An output at 0 V.
    Low,
    /// An output at the supply.
    High,
    /// An input: it only listens.
    Float,
    /// An input with its pull-up resistor on: about 35 kΩ to the supply.
    PullUp,
}

/// Pins of an Uno as an Arduino numbers them: 0 to 13 are D0 to D13, 14 to 19 are A0 to A5.
pub const PINS: u8 = 20;

pub struct Core<M: Model> {
    flash: Vec<u16>,
    data: [u8; DATA_SPACE],
    pc: u16,
    sp: u16,
    sreg: u8,
    /// Clock cycles since the reset.
    cycles: u64,
    /// One more instruction runs before an interrupt may be taken: after RETI and after SEI.
    hold: bool,
    sleeping: bool,
    fault: Option<String>,
    /// A pin has begun to do something else since this was last cleared.
    changed: bool,
    /// Clock cycles the timers and the rest have not been told of yet. They are told when
    /// something is due to happen in them, and always before the program looks at them.
    owed: u32,
    /// The clock cycle at which they are next told, whatever the program does.
    due: u64,
    /// How often they have been told since the reset.
    told: u64,
    /// Something may be asking for an interrupt: it is looked into before the next
    /// instruction, and not again until something has changed.
    asking: bool,
    io: M,
    /// Displays on the two-wire bus.
    pub displays: Vec<Ssd1306>,
    /// The fuses: low, high, extended. They are what a programmer sets, not the program.
    pub fuses: [u8; 3],
    /// Held in reset from outside: nothing runs, and no pin drives anything.
    held: bool,
}

impl<M: Model> Default for Core<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: Model> Core<M> {
    pub fn new() -> Self {
        let mut chip = Self {
            flash: vec![0xFFFF; M::FLASH_WORDS],
            data: [0; DATA_SPACE],
            pc: 0,
            sp: 0,
            sreg: 0,
            cycles: 0,
            hold: false,
            sleeping: false,
            fault: None,
            changed: false,
            owed: 0,
            due: 0,
            told: 0,
            asking: true,
            io: M::default(),
            displays: Vec::new(),
            fuses: M::FUSES,
            held: false,
        };
        chip.reset();
        chip
    }

    /// Loads firmware in Intel HEX, as the Arduino IDE writes it, and resets the chip.
    /// Returns how many bytes of program it holds.
    pub fn load_hex(&mut self, text: &str) -> Result<usize, String> {
        let mut image = vec![0xFFu8; M::FLASH_WORDS * 2];
        let mut base = 0usize;
        let mut count = 0usize;
        for (number, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let bad = |what: &str| format!("line {} of the firmware {what}", number + 1);
            let digits = line.strip_prefix(':').ok_or_else(|| bad("does not begin with a colon"))?;
            if digits.len() < 10 || digits.len() % 2 != 0 {
                return Err(bad("is cut short"));
            }
            let bytes: Vec<u8> = (0..digits.len() / 2)
                .map(|index| u8::from_str_radix(&digits[2 * index..2 * index + 2], 16))
                .collect::<Result<_, _>>()
                .map_err(|_| bad("has something that is not a hexadecimal figure"))?;
            let length = bytes[0] as usize;
            if bytes.len() != length + 5 {
                return Err(bad("is not as long as it says"));
            }
            if bytes.iter().fold(0u8, |sum, byte| sum.wrapping_add(*byte)) != 0 {
                return Err(bad("fails its checksum"));
            }
            let address = (bytes[1] as usize) << 8 | bytes[2] as usize;
            match bytes[3] {
                0 => {
                    for (offset, byte) in bytes[4..4 + length].iter().enumerate() {
                        let at = base + address + offset;
                        if at >= image.len() {
                            return Err(format!("the firmware is larger than the {} KB of an {}", M::FLASH_WORDS / 512, M::NAME));
                        }
                        image[at] = *byte;
                        count += 1;
                    }
                }
                1 => break,
                2 => base = ((bytes[4] as usize) << 8 | bytes[5] as usize) << 4,
                4 => base = ((bytes[4] as usize) << 8 | bytes[5] as usize) << 16,
                _ => {}
            }
        }
        if count == 0 {
            return Err("the firmware is empty".to_owned());
        }
        for (word, pair) in self.flash.iter_mut().zip(image.chunks_exact(2)) {
            *word = u16::from(pair[0]) | u16::from(pair[1]) << 8;
        }
        self.reset();
        Ok(count)
    }

    /// As the reset button does: the program starts again, the memory is as it was left.
    pub fn reset(&mut self) {
        self.data[..M::RAM_START].fill(0);
        self.pc = 0;
        self.sp = (M::DATA_END - 1) as u16;
        self.sreg = 0;
        self.cycles = 0;
        self.hold = false;
        self.sleeping = false;
        self.fault = None;
        self.changed = true;
        self.owed = 0;
        self.due = 0;
        self.told = 0;
        self.asking = true;
        let mut kept = M::default();
        std::mem::swap(kept.eeprom(), self.io.eeprom());
        self.io = kept;
        for display in &mut self.displays {
            display.reset();
        }
    }

    /// Clock cycles since the reset. Sixteen million are a second.
    pub fn cycles(&self) -> u64 {
        self.cycles
    }

    /// How often the timers and the rest have been told of the time since the reset: what
    /// running the chip costs beside its instructions.
    pub fn tellings(&self) -> u64 {
        self.told
    }

    /// Seconds since the reset, as the chip has lived them.
    pub fn seconds(&self) -> f64 {
        self.cycles as f64 / self.hertz().max(1) as f64
    }

    /// Why the chip has stopped, if it has: firmware that is not for this chip runs into
    /// something that is no instruction.
    pub fn fault(&self) -> Option<&str> {
        self.fault.as_deref()
    }

    /// What a pin does: drives low or high, or listens, with or without its pull-up.
    pub fn drive(&self, pin: u8) -> Drive {
        if self.held {
            return Drive::Float;
        }
        let (port, bit) = M::place(pin);
        let mask = 1 << bit;
        if self.io.direction(port) & mask != 0 {
            if self.io.level_out(port) & mask != 0 {
                Drive::High
            } else {
                Drive::Low
            }
        } else if self.io.latch(port) & mask != 0 {
            Drive::PullUp
        } else {
            Drive::Float
        }
    }

    /// Says what an input pin sees from outside: high or low.
    pub fn set_level(&mut self, pin: u8, high: bool) {
        let (port, bit) = M::place(pin);
        if self.io.set_input(port, bit, high) {
            self.asking = true;
        }
    }

    /// Says how many volts an analogue input sees, and what the supply is, which the
    /// converter measures against. On an Uno the channels are A0 to A5.
    pub fn set_volts(&mut self, channel: u8, volts: f32, supply: f32) {
        self.io.set_analog(channel, volts, supply);
    }

    /// Cycles a second, as the fuses set them.
    pub fn hertz(&self) -> u64 {
        M::hertz(&self.fuses)
    }

    /// A byte arrives at the serial port, as from the computer the board is plugged into.
    pub fn receive(&mut self, byte: u8) {
        self.io.receive(byte);
        self.asking = true;
    }

    /// Holds the chip in reset, or lets it go: as its reset pin does. Let go, it starts
    /// from the beginning.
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

    /// A word of the program memory, and the same written: for a programmer.
    pub fn flash_word(&self, address: usize) -> u16 {
        self.flash[address & (M::FLASH_WORDS - 1)]
    }

    pub fn set_flash_word(&mut self, address: usize, word: u16) {
        self.flash[address & (M::FLASH_WORDS - 1)] = word;
    }

    /// The program memory wiped, as a programmer wipes it before it writes.
    pub fn erase(&mut self) {
        self.flash.fill(0xFFFF);
    }

    /// The permanent memory, for a programmer.
    pub fn eeprom(&mut self) -> &mut Vec<u8> {
        self.io.eeprom()
    }

    /// Whether the program memory holds anything.
    pub fn is_blank(&self) -> bool {
        self.flash.iter().all(|word| *word == 0xFFFF)
    }

    /// The program memory as the lines of an Intel HEX file: what could be loaded again.
    pub fn image(&self) -> String {
        let bytes: Vec<u8> = self.flash.iter().flat_map(|word| [*word as u8, (*word >> 8) as u8]).collect();
        let mut text = String::new();
        for (row, chunk) in bytes.chunks(16).enumerate() {
            if chunk.iter().all(|byte| *byte == 0xFF) {
                continue;
            }
            let address = row * 16;
            let mut line = vec![chunk.len() as u8, (address >> 8) as u8, address as u8, 0];
            line.extend_from_slice(chunk);
            let sum = line.iter().fold(0u8, |sum, byte| sum.wrapping_add(*byte));
            line.push(sum.wrapping_neg());
            text.push(':');
            for byte in line {
                text.push_str(&format!("{byte:02X}"));
            }
            text.push('\n');
        }
        text.push_str(":00000001FF\n");
        text
    }

    /// What the program has sent out of its serial port since this was last asked.
    pub fn take_serial(&mut self) -> Vec<u8> {
        self.io.take_serial()
    }

    /// Runs for `cycles` clock cycles, or until a pin begins to do something else (see
    /// [`Avr::drive`]), whichever comes first. Returns how many cycles it ran, and whether it
    /// stopped for a pin.
    pub fn run(&mut self, cycles: u64) -> (u64, bool) {
        let start = self.cycles;
        let end = start + cycles;
        if self.held || self.hertz() == 0 {
            // In reset, or with no clock: time passes and nothing else does.
            self.cycles = end;
            return (cycles, std::mem::take(&mut self.changed));
        }
        self.changed = false;
        while self.cycles < end && self.fault.is_none() && !self.changed {
            // Asleep, nothing happens until the timers have been told of the time.
            let mut spent = if self.sleeping {
                self.due.saturating_sub(self.cycles).clamp(1, end - self.cycles) as u32
            } else {
                self.step()
            };
            if self.hold {
                self.hold = false;
            } else if self.asking && self.sreg & I != 0 {
                match self.io.take_pending() {
                    Some(vector) => {
                        // The address it was at goes on the stack, and it goes to the vector.
                        self.sleeping = false;
                        self.push16(self.pc);
                        self.sreg &= !I;
                        self.pc = u16::from(vector) * M::VECTOR_WORDS;
                        spent += 4;
                    }
                    None => self.asking = false,
                }
            }
            self.cycles += u64::from(spent);
            self.owed += spent;
            if self.cycles >= self.due {
                self.settle();
            }
        }
        self.settle();
        (self.cycles - start, self.changed)
    }

    /// Tells the timers, the converter and the bus of the time that has passed, and asks
    /// them when they next have to be told.
    fn settle(&mut self) {
        if self.owed != 0 {
            let owed = std::mem::take(&mut self.owed);
            self.told += 1;
            if self.io.tick(owed, self.cycles, &mut self.displays) {
                self.changed = true;
            }
            self.asking = true;
        }
        self.due = self.cycles + u64::from(self.io.quiet(self.cycles).clamp(1, LONGEST));
    }

    fn read(&mut self, address: u16) -> u8 {
        let address = address as usize;
        if address >= M::RAM_START || address < 0x20 {
            return if address < M::DATA_END { self.data[address] } else { 0 };
        }
        match address {
            0x5D => self.sp as u8,
            0x5E => (self.sp >> 8) as u8,
            0x5F => self.sreg,
            _ => {
                // What it reads must be as it is at this very cycle.
                self.settle_before_looking();
                self.io.read(address, self.cycles, &self.data)
            }
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        let address = address as usize;
        if address >= M::RAM_START || address < 0x20 {
            if address < M::DATA_END {
                self.data[address] = value;
            }
            return;
        }
        match address {
            0x5D => self.sp = self.sp & 0xFF00 | u16::from(value),
            0x5E => self.sp = self.sp & 0x00FF | u16::from(value) << 8,
            0x5F => {
                if value & I != 0 && self.sreg & I == 0 {
                    self.hold = true;
                    self.asking = true;
                }
                self.sreg = value;
            }
            _ => {
                self.settle_before_looking();
                self.data[address] = value;
                if self.io.write(address, value, self.cycles, &mut self.displays) {
                    self.changed = true;
                }
                self.asking = true;
                // What was written may have started a timer or moved what it counts to:
                // when they are next told is asked again after this instruction.
                self.due = 0;
            }
        }
    }

    /// The time that has passed up to the instruction being carried out, told to the timers.
    /// The cycles of that instruction itself are counted after it, as before.
    fn settle_before_looking(&mut self) {
        if self.owed != 0 {
            let owed = std::mem::take(&mut self.owed);
            self.told += 1;
            if self.io.tick(owed, self.cycles, &mut self.displays) {
                self.changed = true;
            }
        }
    }

    #[inline(always)]
    fn push(&mut self, value: u8) {
        let at = self.sp as usize;
        if at < M::DATA_END {
            self.data[at] = value;
        }
        self.sp = self.sp.wrapping_sub(1);
    }

    #[inline(always)]
    fn pop(&mut self) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        self.data.get(self.sp as usize).copied().unwrap_or(0)
    }

    #[inline(always)]
    fn push16(&mut self, value: u16) {
        self.push(value as u8);
        self.push((value >> 8) as u8);
    }

    #[inline(always)]
    fn pop16(&mut self) -> u16 {
        let high = self.pop();
        let low = self.pop();
        u16::from(high) << 8 | u16::from(low)
    }

    #[inline(always)]
    fn fetch(&mut self) -> u16 {
        let word = self.flash[self.pc as usize & (M::FLASH_WORDS - 1)];
        self.pc = self.pc.wrapping_add(1) & ((M::FLASH_WORDS - 1) as u16);
        word
    }

    #[inline(always)]
    fn pair(&self, low: usize) -> u16 {
        u16::from(self.data[low]) | u16::from(self.data[low + 1]) << 8
    }

    #[inline(always)]
    fn set_pair(&mut self, low: usize, value: u16) {
        self.data[low] = value as u8;
        self.data[low + 1] = (value >> 8) as u8;
    }

    #[inline(always)]
    fn flag(&mut self, flag: u8, on: bool) {
        if on {
            self.sreg |= flag;
        } else {
            self.sreg &= !flag;
        }
    }

    /// N, Z and S for a result, with V as it has just been set.
    #[inline(always)]
    fn nzs(&mut self, result: u8) {
        self.flag(N, result & 0x80 != 0);
        self.flag(Z, result == 0);
        let sign = (self.sreg & N != 0) != (self.sreg & V != 0);
        self.flag(S, sign);
    }

    #[inline(always)]
    fn add(&mut self, a: u8, b: u8, carry: bool) -> u8 {
        let result = a.wrapping_add(b).wrapping_add(u8::from(carry));
        let through = a & b | b & !result | !result & a;
        self.flag(H, through & 0x08 != 0);
        self.flag(C, through & 0x80 != 0);
        self.flag(V, (a & b & !result | !a & !b & result) & 0x80 != 0);
        self.nzs(result);
        result
    }

    /// `a - b - carry`. With `keep_zero` the zero flag can only be cleared: the comparison of
    /// a number of several bytes is zero only if every byte was.
    #[inline(always)]
    fn sub(&mut self, a: u8, b: u8, carry: bool, keep_zero: bool) -> u8 {
        let result = a.wrapping_sub(b).wrapping_sub(u8::from(carry));
        let borrow = !a & b | b & result | result & !a;
        self.flag(H, borrow & 0x08 != 0);
        self.flag(C, borrow & 0x80 != 0);
        self.flag(V, (a & !b & !result | !a & b & result) & 0x80 != 0);
        let was_zero = self.sreg & Z != 0;
        self.nzs(result);
        if keep_zero {
            self.flag(Z, result == 0 && was_zero);
        }
        result
    }

    #[inline(always)]
    fn logic(&mut self, result: u8) -> u8 {
        self.flag(V, false);
        self.nzs(result);
        result
    }

    /// Skips the instruction that follows. Returns how many cycles that costs.
    #[inline(always)]
    fn skip(&mut self) -> u32 {
        let next = self.flash[self.pc as usize & (M::FLASH_WORDS - 1)];
        // Four instructions are two words long.
        let long = next & 0xFE0F == 0x9000 || next & 0xFE0F == 0x9200 || next & 0xFE0C == 0x940C;
        self.pc = self.pc.wrapping_add(if long { 2 } else { 1 });
        if long {
            2
        } else {
            1
        }
    }

    /// Carries out one instruction. Returns the clock cycles it took.
    #[inline]
    fn step(&mut self) -> u32 {
        let at = self.pc;
        let op = self.fetch();
        let d = (op >> 4 & 0x1F) as usize;
        let r = (op & 0x0F | op >> 5 & 0x10) as usize;
        let high = (op >> 4 & 0x0F) as usize + 16;
        let k = (op & 0x0F | op >> 4 & 0xF0) as u8;
        match op >> 12 {
            0x0 => match op >> 10 & 3 {
                0 => match op >> 8 & 3 {
                    0 => {
                        if op != 0 {
                            return self.bad(op, at);
                        }
                        1
                    }
                    1 => {
                        let (to, from) = ((op >> 4 & 0x0F) as usize * 2, (op & 0x0F) as usize * 2);
                        self.data[to] = self.data[from];
                        self.data[to + 1] = self.data[from + 1];
                        1
                    }
                    2 => {
                        let product = i16::from(self.data[high] as i8) * i16::from(self.data[(op & 0x0F) as usize + 16] as i8);
                        self.multiplied(product as u16, false)
                    }
                    _ => {
                        let (a, b) = (self.data[(op >> 4 & 7) as usize + 16], self.data[(op & 7) as usize + 16]);
                        let product = match (op & 0x80 != 0, op & 0x08 != 0) {
                            (false, false) => (i16::from(a as i8) * i16::from(b)) as u16,
                            (false, true) => u16::from(a) * u16::from(b),
                            (true, false) => (i16::from(a as i8) * i16::from(b as i8)) as u16,
                            (true, true) => (i16::from(a as i8) * i16::from(b)) as u16,
                        };
                        // All but MULSU are the fractional kind: the product is doubled.
                        self.multiplied(product, op & 0x88 != 0)
                    }
                },
                1 => {
                    let carry = self.sreg & C != 0;
                    self.sub(self.data[d], self.data[r], carry, true);
                    1
                }
                2 => {
                    let carry = self.sreg & C != 0;
                    self.data[d] = self.sub(self.data[d], self.data[r], carry, true);
                    1
                }
                _ => {
                    self.data[d] = self.add(self.data[d], self.data[r], false);
                    1
                }
            },
            0x1 => match op >> 10 & 3 {
                0 => {
                    if self.data[d] == self.data[r] {
                        1 + self.skip()
                    } else {
                        1
                    }
                }
                1 => {
                    self.sub(self.data[d], self.data[r], false, false);
                    1
                }
                2 => {
                    self.data[d] = self.sub(self.data[d], self.data[r], false, false);
                    1
                }
                _ => {
                    let carry = self.sreg & C != 0;
                    self.data[d] = self.add(self.data[d], self.data[r], carry);
                    1
                }
            },
            0x2 => {
                self.data[d] = match op >> 10 & 3 {
                    0 => self.logic(self.data[d] & self.data[r]),
                    1 => self.logic(self.data[d] ^ self.data[r]),
                    2 => self.logic(self.data[d] | self.data[r]),
                    _ => self.data[r],
                };
                1
            }
            0x3 => {
                self.sub(self.data[high], k, false, false);
                1
            }
            0x4 => {
                let carry = self.sreg & C != 0;
                self.data[high] = self.sub(self.data[high], k, carry, true);
                1
            }
            0x5 => {
                self.data[high] = self.sub(self.data[high], k, false, false);
                1
            }
            0x6 => {
                self.data[high] = self.logic(self.data[high] | k);
                1
            }
            0x7 => {
                self.data[high] = self.logic(self.data[high] & k);
                1
            }
            0x8 | 0xA => {
                // A byte to or from memory at Y or Z plus a distance.
                let distance = op & 7 | op >> 7 & 0x18 | op >> 8 & 0x20;
                let base = if op & 0x08 != 0 { self.pair(28) } else { self.pair(30) };
                let address = base.wrapping_add(distance);
                if op & 0x0200 != 0 {
                    self.write(address, self.data[d]);
                } else {
                    self.data[d] = self.read(address);
                }
                2
            }
            0x9 => self.step_nine(op, at, d, r),
            0xB => {
                let port = (op & 0x0F | op >> 5 & 0x30) + 0x20;
                if op & 0x0800 != 0 {
                    self.write(port, self.data[d]);
                } else {
                    self.data[d] = self.read(port);
                }
                1
            }
            0xC => {
                self.pc = self.jump(op);
                2
            }
            0xD => {
                self.push16(self.pc);
                self.pc = self.jump(op);
                3
            }
            0xE => {
                self.data[high] = k;
                1
            }
            _ => {
                let bit = 1u8 << (op & 7);
                match op >> 9 & 7 {
                    0 | 1 | 2 | 3 => {
                        // A branch if a flag is set, or if it is clear.
                        let set = self.sreg & bit != 0;
                        if set == (op & 0x0400 == 0) {
                            let distance = ((op >> 3 & 0x7F) as i16) << 9 >> 9;
                            self.pc = self.pc.wrapping_add(distance as u16) & ((M::FLASH_WORDS - 1) as u16);
                            2
                        } else {
                            1
                        }
                    }
                    4 => {
                        if op & 0x08 != 0 {
                            return self.bad(op, at);
                        }
                        let on = self.sreg & T != 0;
                        self.data[d] = if on { self.data[d] | bit } else { self.data[d] & !bit };
                        1
                    }
                    5 => {
                        if op & 0x08 != 0 {
                            return self.bad(op, at);
                        }
                        let on = self.data[d] & bit != 0;
                        self.flag(T, on);
                        1
                    }
                    _ => {
                        if op & 0x08 != 0 {
                            return self.bad(op, at);
                        }
                        let set = self.data[d] & bit != 0;
                        if set == (op & 0x0200 != 0) {
                            1 + self.skip()
                        } else {
                            1
                        }
                    }
                }
            }
        }
    }

    #[inline(always)]
    fn jump(&self, op: u16) -> u16 {
        let distance = ((op & 0x0FFF) as i16) << 4 >> 4;
        self.pc.wrapping_add(distance as u16) & ((M::FLASH_WORDS - 1) as u16)
    }

    fn multiplied(&mut self, product: u16, doubled: bool) -> u32 {
        self.flag(C, product & 0x8000 != 0);
        let product = if doubled { product << 1 } else { product };
        self.flag(Z, product == 0);
        self.set_pair(0, product);
        2
    }

    fn bad(&mut self, op: u16, at: u16) -> u32 {
        self.fault = Some(format!(
            "the program ran into {op:04X} at address {:04X}, which is no instruction of this chip",
            u32::from(at) * 2
        ));
        1
    }

    /// The instructions whose first four bits are 1001: memory, one register, jumps, bits.
    #[inline]
    fn step_nine(&mut self, op: u16, at: u16, d: usize, r: usize) -> u32 {
        match op >> 9 & 7 {
            0 | 1 => {
                let store = op & 0x0200 != 0;
                let address = match op & 0x0F {
                    0x0 => {
                        let address = self.fetch();
                        if store {
                            self.write(address, self.data[d]);
                        } else {
                            self.data[d] = self.read(address);
                        }
                        return 2;
                    }
                    0xF => {
                        if store {
                            self.push(self.data[d]);
                        } else {
                            self.data[d] = self.pop();
                        }
                        return 2;
                    }
                    0x4 | 0x5 | 0x6 | 0x7 if !store => {
                        // A byte of the program itself, at Z.
                        let z = self.pair(30);
                        let word = self.flash[(z >> 1) as usize & (M::FLASH_WORDS - 1)];
                        self.data[d] = if z & 1 != 0 { (word >> 8) as u8 } else { word as u8 };
                        if op & 1 != 0 {
                            self.set_pair(30, z.wrapping_add(1));
                        }
                        return 3;
                    }
                    low => {
                        let pointer = match low & 0x0C {
                            0x0 => 30,
                            0x8 => 28,
                            0xC => 26,
                            _ => return self.bad(op, at),
                        };
                        let value = self.pair(pointer);
                        match low & 3 {
                            1 => {
                                self.set_pair(pointer, value.wrapping_add(1));
                                value
                            }
                            2 => {
                                let before = value.wrapping_sub(1);
                                self.set_pair(pointer, before);
                                before
                            }
                            0 if pointer == 26 => value,
                            _ => return self.bad(op, at),
                        }
                    }
                };
                if store {
                    self.write(address, self.data[d]);
                } else {
                    self.data[d] = self.read(address);
                }
                2
            }
            2 => match op & 0x0F {
                0x0 => {
                    self.data[d] = self.logic(!self.data[d]);
                    self.flag(C, true);
                    1
                }
                0x1 => {
                    let value = self.data[d];
                    let result = value.wrapping_neg();
                    self.flag(H, (result | value) & 0x08 != 0);
                    self.flag(C, result != 0);
                    self.flag(V, result == 0x80);
                    self.nzs(result);
                    self.data[d] = result;
                    1
                }
                0x2 => {
                    self.data[d] = self.data[d].rotate_left(4);
                    1
                }
                0x3 => {
                    let result = self.data[d].wrapping_add(1);
                    self.flag(V, result == 0x80);
                    self.nzs(result);
                    self.data[d] = result;
                    1
                }
                0x5 | 0x6 | 0x7 => {
                    let value = self.data[d];
                    let top = match op & 0x0F {
                        0x5 => value & 0x80,
                        0x6 => 0,
                        _ => (self.sreg & C) << 7,
                    };
                    let result = value >> 1 | top;
                    self.flag(C, value & 1 != 0);
                    self.flag(N, result & 0x80 != 0);
                    let overflow = (self.sreg & N != 0) != (self.sreg & C != 0);
                    self.flag(V, overflow);
                    self.flag(Z, result == 0);
                    let sign = (self.sreg & N != 0) != (self.sreg & V != 0);
                    self.flag(S, sign);
                    self.data[d] = result;
                    1
                }
                0xA => {
                    let result = self.data[d].wrapping_sub(1);
                    self.flag(V, result == 0x7F);
                    self.nzs(result);
                    self.data[d] = result;
                    1
                }
                0x8 => self.step_alone(op, at),
                0x9 => match op & 0x01F0 {
                    0x000 => {
                        self.pc = self.pair(30) & ((M::FLASH_WORDS - 1) as u16);
                        2
                    }
                    0x100 => {
                        self.push16(self.pc);
                        self.pc = self.pair(30) & ((M::FLASH_WORDS - 1) as u16);
                        3
                    }
                    _ => self.bad(op, at),
                },
                0xC | 0xD | 0xE | 0xF => {
                    let target = self.fetch() & ((M::FLASH_WORDS - 1) as u16);
                    if op & 0x02 != 0 {
                        self.push16(self.pc);
                        self.pc = target;
                        4
                    } else {
                        self.pc = target;
                        3
                    }
                }
                _ => self.bad(op, at),
            },
            3 => {
                // A small number added to or taken from one of the four register pairs.
                let low = 24 + 2 * (op >> 4 & 3) as usize;
                let amount = op & 0x0F | op >> 2 & 0x30;
                let value = self.pair(low);
                let result = if op & 0x0100 != 0 {
                    let result = value.wrapping_sub(amount);
                    self.flag(V, value & !result & 0x8000 != 0);
                    self.flag(C, result & !value & 0x8000 != 0);
                    result
                } else {
                    let result = value.wrapping_add(amount);
                    self.flag(V, !value & result & 0x8000 != 0);
                    self.flag(C, !result & value & 0x8000 != 0);
                    result
                };
                self.flag(N, result & 0x8000 != 0);
                self.flag(Z, result == 0);
                let sign = (self.sreg & N != 0) != (self.sreg & V != 0);
                self.flag(S, sign);
                self.set_pair(low, result);
                2
            }
            4 | 5 => {
                // One bit of one of the first thirty-two ports: cleared, set, or looked at.
                let port = (op >> 3 & 0x1F) + 0x20;
                let bit = 1u8 << (op & 7);
                // In a register of flags a flag is cleared by writing a one to it: there a
                // bit is not read, changed and written back, or every flag would go at once.
                let flags = matches!(port, 0x35..=0x37 | 0x3B | 0x3C);
                match op >> 8 & 3 {
                    0 => {
                        if !flags {
                            let value = self.read(port);
                            self.write(port, value & !bit);
                        }
                        2
                    }
                    2 => {
                        if flags {
                            self.write(port, bit);
                        } else {
                            let value = self.read(port);
                            self.write(port, value | bit);
                        }
                        2
                    }
                    which => {
                        let set = self.read(port) & bit != 0;
                        if set == (which == 3) {
                            1 + self.skip()
                        } else {
                            1
                        }
                    }
                }
            }
            _ => {
                let product = u16::from(self.data[d]) * u16::from(self.data[r]);
                self.multiplied(product, false)
            }
        }
    }

    /// The instructions that name no register: flags, returns, sleep.
    fn step_alone(&mut self, op: u16, at: u16) -> u32 {
        if op & 0x0100 == 0 {
            let bit = 1u8 << (op >> 4 & 7);
            if op & 0x0080 != 0 {
                self.sreg &= !bit;
            } else {
                if bit == I && self.sreg & I == 0 {
                    self.hold = true;
                    self.asking = true;
                }
                self.sreg |= bit;
            }
            return 1;
        }
        match op >> 4 & 0x0F {
            0x0 => {
                self.pc = self.pop16() & ((M::FLASH_WORDS - 1) as u16);
                4
            }
            0x1 => {
                self.pc = self.pop16() & ((M::FLASH_WORDS - 1) as u16);
                self.sreg |= I;
                self.hold = true;
                self.asking = true;
                4
            }
            0x8 => {
                self.sleeping = true;
                1
            }
            // A watchdog that is patted, and a write to the program memory that is not done.
            0xA | 0xE => 1,
            0xC | 0xD => {
                let z = self.pair(30);
                let word = self.flash[(z >> 1) as usize & (M::FLASH_WORDS - 1)];
                self.data[0] = if z & 1 != 0 { (word >> 8) as u8 } else { word as u8 };
                3
            }
            _ => self.bad(op, at),
        }
    }
}
