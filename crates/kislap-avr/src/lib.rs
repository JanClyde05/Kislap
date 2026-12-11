//! An ATmega328P, the chip of the Arduino Uno and Nano, in software.
//!
//! It runs real firmware: the very `.hex` file the Arduino IDE would send to a board. Nothing
//! is scripted and nothing about a sketch is known in advance. Every instruction is read
//! from the flash memory and carried out as the chip carries it out, with the timers, the
//! analogue converter, the serial port and the two-wire bus counting the same clock cycles.
//!
//! The chip does not know about volts. Whoever uses it says what each pin sees from outside
//! ([`Avr::set_level`], [`Avr::set_volts`]) and asks what each pin does ([`Avr::drive`]).

mod bypins;
mod io;
mod isp;
mod oled;
pub mod stk500;
mod tiny;

pub use bypins::{SpiByPins, TwoWireByPins, TwoWirePeer};
pub use io::{SpiPeer, SpiSlot};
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
    /// Takes over from the chip as it was before a reset whatever is outside it and stays:
    /// what is wired to its bus. `now` is the clock cycle the old one had reached.
    fn carry_over(&mut self, _old: &mut Self, _now: u64) {}
    /// The chip is held in reset and lets go of every pin: what is outside is told so.
    fn let_go(&mut self, _now: u64) {}
}

/// The ATmega328P of an Arduino Uno or Nano.
pub type Avr = Core<io::Io>;

impl Core<io::Io> {
    /// What is on its four-wire bus and is spoken to a byte at a time: see [`SpiSlot`].
    /// It stays through a reset of the chip, as what is soldered to a board does.
    pub fn spi_peers(&mut self) -> &mut Vec<SpiSlot> {
        &mut self.io.peers
    }

    /// Says what the time of the circuit is, in seconds, at the clock cycle the chip has
    /// reached: what is on its bus is told its times by that.
    pub fn set_peer_time(&mut self, seconds: f64) {
        self.io.peer_time = (seconds, self.cycles);
        self.io.peer_hertz = self.hertz().max(1);
    }

    /// The port (B, C, D as 0, 1, 2) and the bit of a pin, as an Arduino numbers its pins.
    pub fn place_of(pin: u8) -> (usize, u8) {
        <io::Io as Model>::place(pin)
    }

    /// A pin, as port and bit, has nothing on it but a wire of something on the bus that
    /// is told of it as it moves ([`SpiSlot`]): the chip need not stop for the circuit to
    /// look each time the program moves it. It stays so through a reset.
    pub fn quiet_pin(&mut self, pin: (usize, u8)) {
        if let Some(port) = self.io.quiet.get_mut(pin.0) {
            *port |= 1u8.checked_shl(u32::from(pin.1)).unwrap_or(0);
        }
    }
}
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

/// What an instruction is, once its word has been read: which of them, and what it works
/// on. A chip reads the word and takes it apart every time it comes to it; here that is
/// done once for each place of a program, the first time it is run, and kept
/// ([`Core::lines`]). The instructions that programs are made of are each a kind of their
/// own. The rest, which are rare (multiplying, a byte of the program itself, a bit of a
/// port, the flags, sleep) or are no instruction at all, are `Plain`: read word by word
/// as before, by the code that also stands as the yardstick for the others in the tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum What {
    /// Not read yet.
    Unread,
    Plain,
    Nop,
    Movw,
    Cpc,
    Sbc,
    Add,
    Cpse,
    Cp,
    Sub,
    Adc,
    And,
    Eor,
    Or,
    Mov,
    Cpi,
    Sbci,
    Subi,
    Ori,
    Andi,
    Ldi,
    /// A byte from memory at Y or Z plus a distance, and to it.
    LoadFar,
    StoreFar,
    /// A byte from the address in the second word, and to it.
    Lds,
    Sts,
    Pop,
    Push,
    /// A byte from where X, Y or Z points, which may move after or before; and to it.
    Load,
    Store,
    Com,
    Neg,
    Swap,
    Inc,
    Asr,
    Lsr,
    Ror,
    Dec,
    Ijmp,
    Icall,
    Jmp,
    Call,
    Adiw,
    Sbiw,
    In,
    Out,
    Rjmp,
    Rcall,
    BranchIfSet,
    BranchIfClear,
    Bld,
    Bst,
    SkipIfSet,
    SkipIfClear,
}

/// One place of a program as it has been read: the instruction, the one or two registers
/// (or the bit) it names, and its number: a constant, a distance, an address, or where
/// it jumps to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Line {
    what: What,
    a: u8,
    b: u8,
    k: u16,
}

impl Line {
    const UNREAD: Line = Line { what: What::Unread, a: 0, b: 0, k: 0 };
    const PLAIN: Line = Line { what: What::Plain, a: 0, b: 0, k: 0 };
}

pub struct Core<M: Model> {
    flash: Vec<u16>,
    /// The program as it has been read so far, place by place: see [`What`]. A place is
    /// read when it is first run, and again after its word has been written anew.
    lines: Vec<Line>,
    /// Read every word each time it is run, and keep nothing: the yardstick of the tests.
    plainly: bool,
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
            lines: vec![Line::UNREAD; M::FLASH_WORDS],
            plainly: false,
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
        self.lines.fill(Line::UNREAD);
        self.reset();
        Ok(count)
    }

    /// As the reset button does: the program starts again, the memory is as it was left.
    pub fn reset(&mut self) {
        let lived = self.cycles;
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
        kept.carry_over(&mut self.io, lived);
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
            if held {
                self.io.let_go(self.cycles);
            }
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
        let place = address & (M::FLASH_WORDS - 1);
        self.flash[place] = word;
        // What was read of this place is no longer so, and neither is what was read of
        // the place before it, if that is an instruction of two words.
        self.lines[place] = Line::UNREAD;
        self.lines[place.wrapping_sub(1) & (M::FLASH_WORDS - 1)] = Line::UNREAD;
    }

    /// The program memory wiped, as a programmer wipes it before it writes.
    pub fn erase(&mut self) {
        self.flash.fill(0xFFFF);
        self.lines.fill(Line::UNREAD);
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

    /// What the word at a place of the program is: see [`What`]. Where the word is no
    /// instruction that has a kind of its own, the place is `Plain`.
    fn line_of(&self, place: usize) -> Line {
        if self.plainly {
            return Line::PLAIN;
        }
        let mask = M::FLASH_WORDS - 1;
        let op = self.flash[place];
        // The second word of an instruction of two, and where the next instruction is.
        let second = self.flash[(place + 1) & mask];
        let after = ((place + 1) & mask) as u16;
        let d = (op >> 4 & 0x1F) as u8;
        let r = (op & 0x0F | op >> 5 & 0x10) as u8;
        let high = (op >> 4 & 0x0F) as u8 + 16;
        let k = op & 0x0F | op >> 4 & 0xF0;
        let line = |what: What, a: u8, b: u8, k: u16| Line { what, a, b, k };
        match op >> 12 {
            0x0 => match op >> 10 & 3 {
                0 => match op >> 8 & 3 {
                    0 if op == 0 => line(What::Nop, 0, 0, 0),
                    1 => line(What::Movw, (op >> 4 & 0x0F) as u8 * 2, (op & 0x0F) as u8 * 2, 0),
                    _ => Line::PLAIN,
                },
                1 => line(What::Cpc, d, r, 0),
                2 => line(What::Sbc, d, r, 0),
                _ => line(What::Add, d, r, 0),
            },
            0x1 => match op >> 10 & 3 {
                0 => line(What::Cpse, d, r, 0),
                1 => line(What::Cp, d, r, 0),
                2 => line(What::Sub, d, r, 0),
                _ => line(What::Adc, d, r, 0),
            },
            0x2 => match op >> 10 & 3 {
                0 => line(What::And, d, r, 0),
                1 => line(What::Eor, d, r, 0),
                2 => line(What::Or, d, r, 0),
                _ => line(What::Mov, d, r, 0),
            },
            0x3 => line(What::Cpi, high, 0, k),
            0x4 => line(What::Sbci, high, 0, k),
            0x5 => line(What::Subi, high, 0, k),
            0x6 => line(What::Ori, high, 0, k),
            0x7 => line(What::Andi, high, 0, k),
            0x8 | 0xA => {
                let distance = op & 7 | op >> 7 & 0x18 | op >> 8 & 0x20;
                let base = if op & 0x08 != 0 { 28 } else { 30 };
                line(if op & 0x0200 != 0 { What::StoreFar } else { What::LoadFar }, d, base, distance)
            }
            0x9 => match op >> 9 & 7 {
                0 | 1 => {
                    let store = op & 0x0200 != 0;
                    match op & 0x0F {
                        0x0 => line(if store { What::Sts } else { What::Lds }, d, 0, second),
                        0xF => line(if store { What::Push } else { What::Pop }, d, 0, 0),
                        0x4..=0x7 if !store => Line::PLAIN,
                        low => {
                            let pointer = match low & 0x0C {
                                0x0 => 30,
                                0x8 => 28,
                                0xC => 26,
                                _ => return Line::PLAIN,
                            };
                            // Moved on afterwards, moved back first, or (X alone) left.
                            let moves = low & 3;
                            if moves == 1 || moves == 2 || (moves == 0 && pointer == 26) {
                                line(if store { What::Store } else { What::Load }, d, pointer, moves)
                            } else {
                                Line::PLAIN
                            }
                        }
                    }
                }
                2 => match op & 0x0F {
                    0x0 => line(What::Com, d, 0, 0),
                    0x1 => line(What::Neg, d, 0, 0),
                    0x2 => line(What::Swap, d, 0, 0),
                    0x3 => line(What::Inc, d, 0, 0),
                    0x5 => line(What::Asr, d, 0, 0),
                    0x6 => line(What::Lsr, d, 0, 0),
                    0x7 => line(What::Ror, d, 0, 0),
                    0xA => line(What::Dec, d, 0, 0),
                    0x9 => match op & 0x01F0 {
                        0x000 => line(What::Ijmp, 0, 0, 0),
                        0x100 => line(What::Icall, 0, 0, 0),
                        _ => Line::PLAIN,
                    },
                    0xC..=0xF => line(if op & 0x02 != 0 { What::Call } else { What::Jmp }, 0, 0, second & mask as u16),
                    _ => Line::PLAIN,
                },
                3 => {
                    let low = 24 + 2 * (op >> 4 & 3) as u8;
                    let amount = op & 0x0F | op >> 2 & 0x30;
                    line(if op & 0x0100 != 0 { What::Sbiw } else { What::Adiw }, low, 0, amount)
                }
                _ => Line::PLAIN,
            },
            0xB => {
                let port = (op & 0x0F | op >> 5 & 0x30) + 0x20;
                line(if op & 0x0800 != 0 { What::Out } else { What::In }, d, 0, port)
            }
            0xC | 0xD => {
                let distance = ((op & 0x0FFF) as i16) << 4 >> 4;
                let to = after.wrapping_add(distance as u16) & mask as u16;
                line(if op >> 12 == 0xC { What::Rjmp } else { What::Rcall }, 0, 0, to)
            }
            0xE => line(What::Ldi, high, 0, k),
            _ => {
                let bit = 1u8 << (op & 7);
                match op >> 9 & 7 {
                    0..=3 => {
                        let distance = ((op >> 3 & 0x7F) as i16) << 9 >> 9;
                        let to = after.wrapping_add(distance as u16) & mask as u16;
                        line(if op & 0x0400 == 0 { What::BranchIfSet } else { What::BranchIfClear }, 0, bit, to)
                    }
                    _ if op & 0x08 != 0 => Line::PLAIN,
                    4 => line(What::Bld, d, bit, 0),
                    5 => line(What::Bst, d, bit, 0),
                    _ => line(if op & 0x0200 != 0 { What::SkipIfSet } else { What::SkipIfClear }, d, bit, 0),
                }
            }
        }
    }

    /// Carries out one instruction. Returns the clock cycles it took. The place it is at
    /// is read once and kept ([`What`]): most of what a program does is then one look
    /// into a table and a few lines, where it was a word taken apart every time.
    #[inline]
    fn step(&mut self) -> u32 {
        let mask = (M::FLASH_WORDS - 1) as u16;
        let at = self.pc;
        let place = (at & mask) as usize;
        let mut line = self.lines[place];
        if line.what == What::Unread {
            line = self.line_of(place);
            self.lines[place] = line;
        }
        self.pc = at.wrapping_add(1) & mask;
        let (a, b, bit) = (line.a as usize, line.b as usize, line.b);
        match line.what {
            What::Unread | What::Plain => self.plain(self.flash[place], at),
            What::Nop => 1,
            What::Movw => {
                self.data[a] = self.data[b];
                self.data[a + 1] = self.data[b + 1];
                1
            }
            What::Cpc => {
                let carry = self.sreg & C != 0;
                self.sub(self.data[a], self.data[b], carry, true);
                1
            }
            What::Sbc => {
                let carry = self.sreg & C != 0;
                self.data[a] = self.sub(self.data[a], self.data[b], carry, true);
                1
            }
            What::Add => {
                self.data[a] = self.add(self.data[a], self.data[b], false);
                1
            }
            What::Cpse => {
                if self.data[a] == self.data[b] {
                    1 + self.skip()
                } else {
                    1
                }
            }
            What::Cp => {
                self.sub(self.data[a], self.data[b], false, false);
                1
            }
            What::Sub => {
                self.data[a] = self.sub(self.data[a], self.data[b], false, false);
                1
            }
            What::Adc => {
                let carry = self.sreg & C != 0;
                self.data[a] = self.add(self.data[a], self.data[b], carry);
                1
            }
            What::And => {
                self.data[a] = self.logic(self.data[a] & self.data[b]);
                1
            }
            What::Eor => {
                self.data[a] = self.logic(self.data[a] ^ self.data[b]);
                1
            }
            What::Or => {
                self.data[a] = self.logic(self.data[a] | self.data[b]);
                1
            }
            What::Mov => {
                self.data[a] = self.data[b];
                1
            }
            What::Cpi => {
                self.sub(self.data[a], line.k as u8, false, false);
                1
            }
            What::Sbci => {
                let carry = self.sreg & C != 0;
                self.data[a] = self.sub(self.data[a], line.k as u8, carry, true);
                1
            }
            What::Subi => {
                self.data[a] = self.sub(self.data[a], line.k as u8, false, false);
                1
            }
            What::Ori => {
                self.data[a] = self.logic(self.data[a] | line.k as u8);
                1
            }
            What::Andi => {
                self.data[a] = self.logic(self.data[a] & line.k as u8);
                1
            }
            What::Ldi => {
                self.data[a] = line.k as u8;
                1
            }
            What::LoadFar => {
                let address = self.pair(b).wrapping_add(line.k);
                self.data[a] = self.read(address);
                2
            }
            What::StoreFar => {
                let address = self.pair(b).wrapping_add(line.k);
                self.write(address, self.data[a]);
                2
            }
            What::Lds => {
                self.pc = self.pc.wrapping_add(1) & mask;
                self.data[a] = self.read(line.k);
                2
            }
            What::Sts => {
                self.pc = self.pc.wrapping_add(1) & mask;
                self.write(line.k, self.data[a]);
                2
            }
            What::Pop => {
                self.data[a] = self.pop();
                2
            }
            What::Push => {
                self.push(self.data[a]);
                2
            }
            What::Load | What::Store => {
                let value = self.pair(b);
                let address = match line.k {
                    1 => {
                        self.set_pair(b, value.wrapping_add(1));
                        value
                    }
                    2 => {
                        let before = value.wrapping_sub(1);
                        self.set_pair(b, before);
                        before
                    }
                    _ => value,
                };
                if line.what == What::Store {
                    self.write(address, self.data[a]);
                } else {
                    self.data[a] = self.read(address);
                }
                2
            }
            What::Com => {
                self.data[a] = self.logic(!self.data[a]);
                self.flag(C, true);
                1
            }
            What::Neg => {
                let value = self.data[a];
                let result = value.wrapping_neg();
                self.flag(H, (result | value) & 0x08 != 0);
                self.flag(C, result != 0);
                self.flag(V, result == 0x80);
                self.nzs(result);
                self.data[a] = result;
                1
            }
            What::Swap => {
                self.data[a] = self.data[a].rotate_left(4);
                1
            }
            What::Inc => {
                let result = self.data[a].wrapping_add(1);
                self.flag(V, result == 0x80);
                self.nzs(result);
                self.data[a] = result;
                1
            }
            What::Asr | What::Lsr | What::Ror => {
                let value = self.data[a];
                let top = match line.what {
                    What::Asr => value & 0x80,
                    What::Lsr => 0,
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
                self.data[a] = result;
                1
            }
            What::Dec => {
                let result = self.data[a].wrapping_sub(1);
                self.flag(V, result == 0x7F);
                self.nzs(result);
                self.data[a] = result;
                1
            }
            What::Ijmp => {
                self.pc = self.pair(30) & mask;
                2
            }
            What::Icall => {
                self.push16(self.pc);
                self.pc = self.pair(30) & mask;
                3
            }
            What::Jmp => {
                self.pc = line.k;
                3
            }
            What::Call => {
                self.pc = self.pc.wrapping_add(1) & mask;
                self.push16(self.pc);
                self.pc = line.k;
                4
            }
            What::Adiw | What::Sbiw => {
                let value = self.pair(a);
                let result = if line.what == What::Sbiw {
                    let result = value.wrapping_sub(line.k);
                    self.flag(V, value & !result & 0x8000 != 0);
                    self.flag(C, result & !value & 0x8000 != 0);
                    result
                } else {
                    let result = value.wrapping_add(line.k);
                    self.flag(V, !value & result & 0x8000 != 0);
                    self.flag(C, !result & value & 0x8000 != 0);
                    result
                };
                self.flag(N, result & 0x8000 != 0);
                self.flag(Z, result == 0);
                let sign = (self.sreg & N != 0) != (self.sreg & V != 0);
                self.flag(S, sign);
                self.set_pair(a, result);
                2
            }
            What::In => {
                self.data[a] = self.read(line.k);
                1
            }
            What::Out => {
                self.write(line.k, self.data[a]);
                1
            }
            What::Rjmp => {
                self.pc = line.k;
                2
            }
            What::Rcall => {
                self.push16(self.pc);
                self.pc = line.k;
                3
            }
            What::BranchIfSet => {
                if self.sreg & bit != 0 {
                    self.pc = line.k;
                    2
                } else {
                    1
                }
            }
            What::BranchIfClear => {
                if self.sreg & bit == 0 {
                    self.pc = line.k;
                    2
                } else {
                    1
                }
            }
            What::Bld => {
                let on = self.sreg & T != 0;
                self.data[a] = if on { self.data[a] | bit } else { self.data[a] & !bit };
                1
            }
            What::Bst => {
                let on = self.data[a] & bit != 0;
                self.flag(T, on);
                1
            }
            What::SkipIfSet => {
                if self.data[a] & bit != 0 {
                    1 + self.skip()
                } else {
                    1
                }
            }
            What::SkipIfClear => {
                if self.data[a] & bit == 0 {
                    1 + self.skip()
                } else {
                    1
                }
            }
        }
    }

    /// Carries out the instruction that was just fetched from `at`, taking its word apart
    /// as it goes: every instruction there is. Returns the clock cycles it took.
    #[inline(never)]
    fn plain(&mut self, op: u16, at: u16) -> u32 {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The programs that come with Kislap for the ATmega328P, and for the ATtiny85.
    const FOR_THE_MEGA: [&str; 20] = [
        "blink",
        "button",
        "esc-throttle",
        "fade",
        "i2c-by-hand",
        "isp",
        "lora-receive",
        "lora-send",
        "motors",
        "nightlight",
        "nrf-receive",
        "nrf-send",
        "obstacle",
        "oled",
        "servo-ends",
        "servo-knob",
        "servo-sweep",
        "spi-by-hand",
        "stepper",
        "voltmeter",
    ];
    const FOR_THE_TINY: [&str; 3] = ["tiny-blink", "tiny-breathe", "tiny-button"];

    /// Those two lists are every program there is: one that is added to `assets/firmware`
    /// is held to the table as the others are, or this says that it is not.
    #[test]
    fn every_program_that_comes_with_kislap_is_on_the_lists() {
        let folder = format!("{}/../../assets/firmware", env!("CARGO_MANIFEST_DIR"));
        let mut there: Vec<String> = std::fs::read_dir(&folder)
            .unwrap_or_else(|error| panic!("{folder}: {error}"))
            .flatten()
            .filter(|entry| entry.path().is_dir())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        there.sort();
        let mut listed: Vec<String> = FOR_THE_MEGA.iter().chain(&FOR_THE_TINY).map(|name| (*name).to_owned()).collect();
        listed.sort();
        assert_eq!(there, listed);
    }

    /// A program that waits until what it has said has left the serial port goes on when
    /// it has: `Serial.flush()` hung for ever while the flag it waits for was set at once,
    /// for the Arduino core takes that flag back as it gives the port a byte. The sketch
    /// writes twenty bytes at 9600 bits a second, waits, and only then goes on.
    #[test]
    fn a_program_that_waits_for_its_last_byte_to_leave_goes_on() {
        let mut chip = flashed::<io::Io>("servo-ends", false);
        let mut said = Vec::new();
        let mut cycles = 0u64;
        // Twenty bytes of ten bits at 9600 bits a second are a little under 21 ms. The
        // first line is there at once; the second comes once the first has left.
        while cycles < CLOCK / 10 && !String::from_utf8_lossy(&said).contains("To 180 degrees.") {
            cycles += chip.run(1000).0;
            said.extend(chip.take_serial());
            if String::from_utf8_lossy(&said).contains("The program begins.") && cycles < CLOCK / 100 {
                assert!(!String::from_utf8_lossy(&said).contains("To 180"), "it did not wait: {}", String::from_utf8_lossy(&said));
            }
        }
        let text = String::from_utf8_lossy(&said).into_owned();
        assert!(text.contains("The program begins.") && text.contains("To 180 degrees."), "after {cycles} cycles it had said: {text:?}");
        let waited = cycles as f64 / CLOCK as f64;
        assert!((0.018..0.03).contains(&waited), "it went on after {waited} s");
    }

    /// A chip with one of those programs in it. `plainly`, it reads every word each time
    /// it runs it, as every chip here did until the table was there.
    fn flashed<M: Model>(name: &str, plainly: bool) -> Core<M> {
        let path = format!("{}/../../assets/firmware/{name}/{name}.hex", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
        let mut chip = Core::<M>::new();
        chip.plainly = plainly;
        chip.load_hex(&text).unwrap();
        chip
    }

    /// Where two chips that should be alike are not: everything an instruction can change,
    /// and what every pin does.
    fn apart<M: Model>(quick: &Core<M>, plain: &Core<M>) -> Option<String> {
        let unlike = |what: &str, one: String, other: String| Some(format!("{what}: {one} with the table, {other} read plainly"));
        if quick.pc != plain.pc {
            return unlike("the place in the program", format!("{:04X}", quick.pc), format!("{:04X}", plain.pc));
        }
        if quick.cycles != plain.cycles {
            return unlike("the clock cycles", quick.cycles.to_string(), plain.cycles.to_string());
        }
        if quick.sreg != plain.sreg {
            return unlike("the flags", format!("{:08b}", quick.sreg), format!("{:08b}", plain.sreg));
        }
        if quick.sp != plain.sp {
            return unlike("the stack", format!("{:04X}", quick.sp), format!("{:04X}", plain.sp));
        }
        if (quick.sleeping, quick.hold, &quick.fault) != (plain.sleeping, plain.hold, &plain.fault) {
            return unlike("asleep, held, at fault", format!("{:?}", (quick.sleeping, quick.hold, &quick.fault)), format!("{:?}", (plain.sleeping, plain.hold, &plain.fault)));
        }
        if let Some(at) = (0..DATA_SPACE).find(|at| quick.data[*at] != plain.data[*at]) {
            return unlike(&format!("the byte at {at:03X}"), format!("{:02X}", quick.data[at]), format!("{:02X}", plain.data[at]));
        }
        if let Some(pin) = (0..M::PINS).find(|pin| quick.drive(*pin) != plain.drive(*pin)) {
            return unlike(&format!("pin {pin}"), format!("{:?}", quick.drive(pin)), format!("{:?}", plain.drive(pin)));
        }
        None
    }

    /// Runs a program on two chips side by side, one with the table and one that reads
    /// every word, for `whole` clock cycles in pieces of `cycles` (a piece ends sooner
    /// when a pin begins to do something else), and holds them against each other after
    /// every piece. Sixteen times on the way something comes from outside, the same to
    /// both: a pin goes up or down, a voltage changes, a byte arrives.
    fn side_by_side<M: Model>(name: &str, whole: u64, cycles: u64) {
        let mut quick = flashed::<M>(name, false);
        let mut plain = flashed::<M>(name, true);
        let (mut pieces, mut turn) = (0_u64, 0_u64);
        while quick.cycles < whole {
            if quick.cycles >= turn * whole / 16 {
                for chip in [&mut quick, &mut plain] {
                    chip.set_level(2 % M::PINS, turn % 2 == 0);
                    chip.set_level(3 % M::PINS, turn % 3 == 0);
                    chip.set_volts(0, 0.3 * turn as f32, 5.0);
                    chip.receive(b'0' + turn as u8);
                }
                turn += 1;
            }
            let ran = (quick.run(cycles), plain.run(cycles));
            pieces += 1;
            if let Some(how) = apart(&quick, &plain) {
                panic!("{name}, after piece {pieces} of {cycles} cycle(s), at {:.6} s of the chip: {how}", plain.seconds());
            }
            assert_eq!(ran.0, ran.1, "{name}: how far piece {pieces} ran, and whether a pin stopped it");
            assert_eq!(quick.take_serial(), plain.take_serial(), "{name}: what was written to the serial port, after piece {pieces}");
        }
        // The table was used: most of the places that were run have a kind of their own.
        let read = quick.lines.iter().filter(|line| line.what != What::Unread).count();
        let own = quick.lines.iter().filter(|line| !matches!(line.what, What::Unread | What::Plain)).count();
        assert!(read > 20 && own * 10 >= read * 8, "{name}: {own} of the {read} places that were run have a kind of their own");
        assert!(plain.lines.iter().all(|line| matches!(line.what, What::Unread | What::Plain)));
    }

    /// The table must not change what a program does by a single bit or a single clock
    /// cycle. Every program that comes with Kislap is run on two chips, one that looks its
    /// instructions up and one that reads each word as it comes to it, and the two are
    /// held against each other after every instruction: where the program is, the flags,
    /// the stack, every byte of memory, what every pin does, what was sent.
    #[test]
    fn the_table_runs_every_program_instruction_by_instruction_as_reading_each_word_does() {
        for name in FOR_THE_MEGA {
            side_by_side::<io::Io>(name, 600_000, 1);
        }
        for name in FOR_THE_TINY {
            side_by_side::<tiny::Io>(name, 600_000, 1);
        }
    }

    /// And over a longer time, in the pieces a circuit runs a chip in: half a second of
    /// each program, with its timers, its interrupts and its sleep, held against each
    /// other sixteen thousand times a second.
    #[test]
    fn the_table_runs_every_program_for_half_a_second_as_reading_each_word_does() {
        for name in FOR_THE_MEGA {
            side_by_side::<io::Io>(name, 8_000_000, 997);
        }
        for name in FOR_THE_TINY {
            side_by_side::<tiny::Io>(name, 500_000, 61);
        }
    }

    /// Words that no compiler would write, counted out and not drawn by lot: two chips
    /// are given the same sixty-four of them, the same registers and the same flags, and
    /// run them side by side until one of the words is no instruction. Whatever the
    /// table makes of a word, reading it plainly makes the same of it.
    #[test]
    fn words_that_no_compiler_wrote_run_the_same_through_the_table() {
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let (mut programs, mut steps, mut own) = (0, 0_u64, 0_u64);
        for program in 0..6_000 {
            let mut quick = Avr::new();
            let mut plain = Avr::new();
            plain.plainly = true;
            // Of every four words, three are made into instructions where they were none,
            // so that a run goes on for a while: nothing that begins 1001, nothing with
            // six noughts at its head, no bit of a register past the seventh.
            let words: Vec<u16> = (0..64)
                .map(|place| {
                    let mut word = next() as u16;
                    if place % 4 != 0 {
                        if word >> 12 == 0x9 {
                            word ^= 0x4000;
                        }
                        if word >> 10 == 0 {
                            word |= 0x0400;
                        }
                        if word >> 12 == 0xF && word >> 9 & 7 >= 4 {
                            word &= !0x0008;
                        }
                    }
                    word
                })
                .collect();
            let registers: Vec<u8> = (0..32).map(|_| next() as u8).collect();
            let flags = next() as u8 & !I;
            for chip in [&mut quick, &mut plain] {
                for (place, word) in words.iter().enumerate() {
                    chip.set_flash_word(place, *word);
                }
                chip.reset();
                chip.data[..32].copy_from_slice(&registers);
                // The three pairs that point into memory point into the memory proper.
                for pair in [26, 28, 30] {
                    chip.data[pair + 1] = 0x01 + (chip.data[pair + 1] & 0x03);
                }
                chip.sreg = flags;
            }
            for step in 0..400 {
                quick.run(1);
                plain.run(1);
                if let Some(how) = apart(&quick, &plain) {
                    panic!("program {program}, step {step}, the words {:04X?}: {how}", &words[..8]);
                }
                steps += 1;
                if quick.fault.is_some() || quick.pc >= 64 {
                    break;
                }
            }
            programs += 1;
            own += quick.lines.iter().filter(|line| !matches!(line.what, What::Unread | What::Plain)).count() as u64;
        }
        // The runs are long enough to mean something, and they went through the table.
        assert!(programs == 6_000 && steps > 30_000 && own > 20_000, "{programs} programs, {steps} steps, {own} places with a kind of their own");
    }

    /// A word that a programmer writes anew is read anew: what the table had of its
    /// place is forgotten, and so is what it had of the place before it, whose second
    /// word it may be.
    #[test]
    fn a_word_that_is_written_anew_is_read_anew() {
        let mut chip = Avr::new();
        // ldi r16, 1; rjmp to the start.
        chip.set_flash_word(0, 0xE001);
        chip.set_flash_word(1, 0xCFFE);
        chip.reset();
        chip.run(12);
        assert_eq!(chip.data[16], 1);
        assert_eq!(chip.lines[0].what, What::Ldi);
        // ldi r16, 2 in its place.
        chip.set_flash_word(0, 0xE002);
        assert_eq!(chip.lines[0].what, What::Unread);
        chip.run(12);
        assert_eq!(chip.data[16], 2);

        // lds r17, 0x0100; rjmp to the start. Then the second word alone is written anew.
        let mut chip = Avr::new();
        chip.set_flash_word(0, 0x9110);
        chip.set_flash_word(1, 0x0100);
        chip.set_flash_word(2, 0xCFFD);
        chip.reset();
        chip.data[0x100] = 5;
        chip.data[0x101] = 9;
        chip.run(16);
        assert_eq!((chip.data[17], chip.lines[0].what, chip.lines[0].k), (5, What::Lds, 0x0100));
        chip.set_flash_word(1, 0x0101);
        assert_eq!(chip.lines[0].what, What::Unread, "the instruction whose second word it is, is read again");
        chip.run(16);
        assert_eq!(chip.data[17], 9);

        // A program that is loaded, and one that is wiped, leave nothing of the one before.
        let mut chip = flashed::<io::Io>("blink", false);
        chip.run(20_000);
        assert!(chip.lines.iter().any(|line| line.what != What::Unread));
        chip.erase();
        assert!(chip.lines.iter().all(|line| line.what == What::Unread));
    }

    /// A measure for the bench, and not a test: how long an instruction takes, on a loop
    /// that touches nothing but registers and on the programs that come with Kislap, with
    /// the table and without. It holds nothing against anything.
    #[test]
    #[ignore = "a measure for the bench: it holds nothing against anything"]
    fn what_an_instruction_costs() {
        use std::time::Instant;
        for plainly in [true, false, true, false] {
            // inc r16; add r17, r16; eor r18, r17; subi r19, 3; rjmp back: six clock cycles.
            let mut chip = Avr::new();
            chip.plainly = plainly;
            for (place, word) in [0x9503_u16, 0x0F10, 0x2721, 0x5033, 0xCFFB].iter().enumerate() {
                chip.set_flash_word(place, *word);
            }
            chip.reset();
            let clock = Instant::now();
            while chip.cycles() < 480_000_000 {
                chip.run(1_000_000);
            }
            let took = clock.elapsed().as_secs_f64();
            println!("measure chip, a loop of five, {}: {:.2} ns an instruction", if plainly { "read plainly" } else { "with the table" }, 1e9 * took / 4e8);
        }
        for name in ["blink", "fade", "oled", "voltmeter", "motors", "servo-sweep"] {
            let mut took = [0.0_f64; 2];
            for round in 0..2 {
                for (index, plainly) in [true, false].into_iter().enumerate() {
                    let mut chip = flashed::<io::Io>(name, plainly);
                    chip.run(CLOCK / 2);
                    let clock = Instant::now();
                    let before = chip.cycles();
                    while chip.cycles() - before < 6 * CLOCK {
                        chip.run(100_000);
                    }
                    let spent = clock.elapsed().as_secs_f64();
                    took[index] = if round == 0 { spent } else { took[index].min(spent) };
                }
            }
            println!("measure chip, {name:12}: {:.1} times as fast as a real one read plainly, {:.1} with the table ({:.2} times)", 6.0 / took[0], 6.0 / took[1], took[0] / took[1]);
        }
    }
}
