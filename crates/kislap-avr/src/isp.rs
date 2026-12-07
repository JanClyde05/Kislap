//! How an AVR is programmed in the circuit it sits in: with its reset pin held low, three of
//! its pins become a serial port, and whatever holds the other end can read and write its
//! program memory, its permanent memory and its fuses, four bytes at a time.
//!
//! This is the chip's side of that: what an Arduino running the ArduinoISP sketch, or any
//! other programmer, talks to.

use crate::{Core, Model};

#[derive(Default)]
pub struct Isp {
    /// How many bits of the instruction being received have arrived, and the instruction.
    count: u8,
    bytes: [u8; 4],
    clock: bool,
    /// The instruction that allows all the others has been given.
    enabled: bool,
    /// What is waiting to be written as one page.
    page: Vec<Option<u16>>,
    /// What the chip has on its data-out pin.
    out: bool,
    /// How many pages and fuses have been written: for whoever watches.
    pub written: u32,
}

impl Isp {
    pub fn new() -> Self {
        Self::default()
    }

    /// The reset pin has gone low: whatever was half said is forgotten.
    pub fn begin(&mut self) {
        *self = Self {
            written: self.written,
            ..Self::default()
        };
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// The clock and the data-in pin as they are now. Returns what the chip puts on its
    /// data-out pin: a bit is taken in as the clock rises, and the next one is put out as
    /// it falls.
    pub fn clock<M: Model>(&mut self, chip: &mut Core<M>, clock: bool, data: bool) -> bool {
        if clock == self.clock {
            return self.out;
        }
        self.clock = clock;
        if clock {
            let index = (self.count / 8) as usize;
            self.bytes[index] = self.bytes[index] << 1 | u8::from(data);
            self.count += 1;
            if self.count == 32 {
                self.carry_out(chip);
                self.count = 0;
            }
        } else {
            // The byte that goes out while byte `index` comes in: the one before it comes
            // back, except where the chip has something of its own to say.
            let index = (self.count / 8) as usize;
            let byte = match index {
                0 => 0,
                3 => self.answer(chip),
                _ => self.bytes[index - 1],
            };
            self.out = byte & (0x80 >> (self.count % 8)) != 0;
        }
        self.out
    }

    /// What the chip says in the fourth byte of an instruction that asks it something.
    fn answer<M: Model>(&self, chip: &mut Core<M>) -> u8 {
        let [first, second, third, _] = self.bytes;
        if !self.enabled {
            return third;
        }
        let word = (usize::from(second) << 8 | usize::from(third)) & (M::FLASH_WORDS - 1);
        match (first, second) {
            (0x20, _) => chip.flash_word(word) as u8,
            (0x28, _) => (chip.flash_word(word) >> 8) as u8,
            (0x30, _) => M::SIGNATURE[(third & 3) as usize % 3],
            (0xA0, _) => {
                let at = usize::from(second & 1) << 8 | usize::from(third);
                chip.eeprom().get(at).copied().unwrap_or(0xFF)
            }
            (0x50, 0x00) => chip.fuses[0],
            (0x58, 0x08) => chip.fuses[1],
            (0x50, 0x08) => chip.fuses[2],
            // The lock bits: nothing is locked. And it is never busy.
            (0x58, 0x00) => 0xFF,
            (0xF0, _) => 0x00,
            _ => third,
        }
    }

    /// An instruction is complete.
    fn carry_out<M: Model>(&mut self, chip: &mut Core<M>) {
        let [first, second, third, fourth] = self.bytes;
        if (first, second) == (0xAC, 0x53) {
            self.enabled = true;
            return;
        }
        if !self.enabled {
            return;
        }
        if self.page.len() != M::PAGE_WORDS {
            self.page = vec![None; M::PAGE_WORDS];
        }
        let within = usize::from(third) & (M::PAGE_WORDS - 1);
        match (first, second) {
            (0xAC, erase) if erase & 0xE0 == 0x80 => {
                chip.erase();
                chip.eeprom().fill(0xFF);
                self.written += 1;
            }
            (0x40, _) => {
                let high = self.page[within].unwrap_or(0xFFFF) & 0xFF00;
                self.page[within] = Some(high | u16::from(fourth));
            }
            (0x48, _) => {
                let low = self.page[within].unwrap_or(0xFFFF) & 0x00FF;
                self.page[within] = Some(low | u16::from(fourth) << 8);
            }
            (0x4C, _) => {
                let base = (usize::from(second) << 8 | usize::from(third)) & !(M::PAGE_WORDS - 1);
                for (offset, word) in self.page.iter_mut().enumerate() {
                    if let Some(word) = word.take() {
                        // Writing can only take bits away; it is erasing that gives them back.
                        let was = chip.flash_word(base + offset);
                        chip.set_flash_word(base + offset, was & word);
                    }
                }
                self.written += 1;
            }
            (0xC0, _) => {
                let at = usize::from(second & 1) << 8 | usize::from(third);
                if let Some(slot) = chip.eeprom().get_mut(at) {
                    *slot = fourth;
                }
            }
            (0xAC, 0xA0) => {
                chip.fuses[0] = fourth;
                self.written += 1;
            }
            (0xAC, 0xA8) => {
                chip.fuses[1] = fourth;
                self.written += 1;
            }
            (0xAC, 0xA4) => {
                chip.fuses[2] = fourth;
                self.written += 1;
            }
            _ => {}
        }
    }
}
