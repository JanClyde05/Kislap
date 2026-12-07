//! What an ATtiny85 has besides its processor: one port of six pins, two timers, the analogue
//! converter, a little permanent memory, and the interrupts they raise.

use crate::io::{Timer, Which, OCFA, OCFB, TOV};
use crate::oled::Ssd1306;

pub struct Io {
    port: u8,
    ddr: u8,
    /// What the outside puts on the pins.
    input: u8,
    last: [u8; 2],
    timer0: Timer,
    tccr1: u8,
    gtccr: u8,
    count1: u8,
    /// The three numbers of the second timer: A, B, and C, which is its top.
    ocr1: [u8; 3],
    left1: u32,
    out1: [bool; 2],
    /// The flags of the second timer, in the places the first has them: over, A, B.
    flags1: u8,
    timsk: u8,
    mcucr: u8,
    gimsk: u8,
    gifr: u8,
    pcmsk: u8,
    admux: u8,
    adcsra: u8,
    adc: u16,
    adc_due: u64,
    /// Volts at each pin of the port, and the supply the converter measures against.
    analog: [f32; 6],
    supply: f32,
    eeprom: Vec<u8>,
    eear: u16,
    eedr: u8,
    eecr: u8,
}

impl Default for Io {
    fn default() -> Self {
        Self {
            port: 0,
            ddr: 0,
            input: 0,
            last: [0; 2],
            timer0: Timer::default(),
            tccr1: 0,
            gtccr: 0,
            count1: 0,
            ocr1: [0, 0, 0xFF],
            left1: 0,
            out1: [false; 2],
            flags1: 0,
            timsk: 0,
            mcucr: 0,
            gimsk: 0,
            gifr: 0,
            pcmsk: 0,
            admux: 0,
            adcsra: 0,
            adc: 0,
            adc_due: 0,
            analog: [0.0; 6],
            supply: 5.0,
            eeprom: vec![0xFF; 512],
            eear: 0,
            eedr: 0,
            eecr: 0,
        }
    }
}

impl Io {
    fn pins_changed(&mut self) -> bool {
        let now = [self.ddr, self.level() & self.ddr | self.port & !self.ddr];
        std::mem::replace(&mut self.last, now) != now
    }

    /// The levels the outputs are at: what the program wrote, or what a timer makes of a pin
    /// it has been given.
    fn level(&self) -> u8 {
        let mut level = self.port;
        let mut timed = |on: bool, out: bool, bit: u8| {
            if on {
                level = if out { level | 1 << bit } else { level & !(1 << bit) };
            }
        };
        timed(self.timer0.wiring(0) != 0, self.timer0.out[0], 0);
        timed(self.timer0.wiring(1) != 0, self.timer0.out[1], 1);
        timed(self.tccr1 & 0x40 != 0 && self.tccr1 & 0x30 != 0, self.out1[0], 1);
        timed(self.gtccr & 0x40 != 0 && self.gtccr & 0x30 != 0, self.out1[1], 4);
        level
    }

    /// The second timer counts. Returns whether one of its outputs changed.
    fn tick1(&mut self, cycles: u32) -> bool {
        let select = u32::from(self.tccr1 & 0x0F);
        if select == 0 {
            return false;
        }
        let divider = 1u32 << (select - 1);
        self.left1 += cycles;
        let before = self.out1;
        // It counts to its top and begins again when it compares against it or makes pulses;
        // left to itself it counts to 255.
        let top = if self.tccr1 & 0xC0 != 0 || self.gtccr & 0x40 != 0 { self.ocr1[2] } else { 0xFF };
        while self.left1 >= divider {
            self.left1 -= divider;
            if self.count1 >= top {
                self.count1 = 0;
                self.flags1 |= TOV;
                for (channel, wired) in [(0, self.tccr1 >> 4 & 3), (1, self.gtccr >> 4 & 3)] {
                    match wired {
                        1 | 2 => self.out1[channel] = true,
                        3 => self.out1[channel] = false,
                        _ => {}
                    }
                }
            } else {
                self.count1 += 1;
            }
            for (channel, wired) in [(0, self.tccr1 >> 4 & 3), (1, self.gtccr >> 4 & 3)] {
                if self.count1 == self.ocr1[channel] {
                    self.flags1 |= if channel == 0 { OCFA } else { OCFB };
                    match wired {
                        1 | 2 => self.out1[channel] = false,
                        3 => self.out1[channel] = true,
                        _ => {}
                    }
                }
            }
        }
        before != self.out1
    }

    /// A conversion is over: the voltage of the chosen input, as a number from 0 to 1023.
    fn convert(&mut self) {
        let volts = match self.admux & 0x0F {
            0 => self.analog[5],
            1 => self.analog[2],
            2 => self.analog[4],
            3 => self.analog[3],
            // The chip's own reference of 1.1 V, and its thermometer.
            12 => 1.1,
            15 => 0.3,
            _ => 0.0,
        };
        let against = match (self.admux >> 6, self.admux & 0x10 != 0) {
            (2, false) => 1.1,
            (2, true) | (3, true) => 2.56,
            _ => self.supply.max(0.1),
        };
        self.adc = ((volts / against * 1024.0).floor().clamp(0.0, 1023.0)) as u16;
        self.adcsra = self.adcsra & !0x40 | 0x10;
    }

    fn adc_bytes(&self) -> (u8, u8) {
        if self.admux & 0x20 != 0 {
            ((self.adc << 6) as u8, (self.adc >> 2) as u8)
        } else {
            (self.adc as u8, (self.adc >> 8) as u8)
        }
    }

    /// The flags of both timers as the chip keeps them in one register.
    fn tifr(&self) -> u8 {
        let zero = self.timer0.flags;
        let one = self.flags1;
        u8::from(zero & TOV != 0) << 1
            | u8::from(zero & OCFB != 0) << 3
            | u8::from(zero & OCFA != 0) << 4
            | u8::from(one & TOV != 0) << 2
            | u8::from(one & OCFB != 0) << 5
            | u8::from(one & OCFA != 0) << 6
    }
}

impl crate::Model for Io {
    const NAME: &'static str = "ATtiny85";
    const FLASH_WORDS: usize = 4096;
    const DATA_END: usize = 0x260;
    const RAM_START: usize = 0x60;
    const VECTOR_WORDS: u16 = 1;
    const SIGNATURE: [u8; 3] = [0x1E, 0x93, 0x0B];
    const PAGE_WORDS: usize = 32;
    /// A new chip runs from its own oscillator at 8 MHz, divided by eight: 1 MHz.
    const FUSES: [u8; 3] = [0x62, 0xDF, 0xFF];
    const PINS: u8 = 6;

    /// The pins are the bits of the one port: pin 0 is PB0, and so on to PB5.
    fn place(pin: u8) -> (usize, u8) {
        (0, pin.min(5))
    }

    fn hertz(fuses: &[u8; 3]) -> u64 {
        let source = match fuses[0] & 0x0F {
            0x2 => 8_000_000,
            0x1 => 16_000_000,
            0x4 => 128_000,
            _ => 0,
        };
        if fuses[0] & 0x80 == 0 {
            source / 8
        } else {
            source
        }
    }

    fn read(&mut self, address: usize, _now: u64, data: &[u8]) -> u8 {
        match address {
            0x24 => self.adc_bytes().0,
            0x25 => self.adc_bytes().1,
            0x26 => self.adcsra,
            0x27 => self.admux,
            0x35 => self.pcmsk,
            0x36 => self.input & !self.ddr | self.level() & self.ddr,
            0x37 => self.ddr,
            0x38 => self.port,
            0x3C => self.eecr & 0x0C,
            0x3D => self.eedr,
            // The lock of the fast clock is there as soon as it is asked for.
            0x47 => data[address] | 0x01,
            0x48 => self.timer0.ocr[1] as u8,
            0x49 => self.timer0.ocr[0] as u8,
            0x4B => self.ocr1[1],
            0x4D => self.ocr1[2],
            0x4E => self.ocr1[0],
            0x4F => self.count1,
            0x52 => self.timer0.count as u8,
            0x58 => self.tifr(),
            0x59 => self.timsk,
            0x5A => self.gifr,
            0x5B => self.gimsk,
            _ => data[address],
        }
    }

    fn write(&mut self, address: usize, value: u8, now: u64, _displays: &mut [Ssd1306]) -> bool {
        match address {
            0x26 => {
                // The flag is cleared by a one; a conversion that is asked for is begun.
                let flag = self.adcsra & 0x10 & !value;
                self.adcsra = value & 0xEF | flag;
                if value & 0xC0 == 0xC0 && self.adc_due == 0 {
                    let divider = 1u64 << (value & 7).max(1);
                    self.adc_due = now + 13 * divider;
                }
            }
            0x27 => self.admux = value,
            0x35 => self.pcmsk = value,
            // Writing a one to the input register turns that output over.
            0x36 => {
                self.port ^= value;
                return self.pins_changed();
            }
            0x37 => {
                self.ddr = value & 0x3F;
                return self.pins_changed();
            }
            0x38 => {
                self.port = value & 0x3F;
                return self.pins_changed();
            }
            0x3C => {
                let at = self.eear as usize & 0x1FF;
                if value & 0x01 != 0 {
                    self.eedr = self.eeprom[at];
                }
                if value & 0x02 != 0 && self.eecr & 0x04 != 0 {
                    self.eeprom[at] = self.eedr;
                }
                self.eecr = value & 0x0C;
            }
            0x3D => self.eedr = value,
            0x3E => self.eear = self.eear & 0xFF00 | u16::from(value),
            0x3F => self.eear = self.eear & 0x00FF | u16::from(value) << 8,
            0x48 => self.timer0.ocr[1] = u16::from(value),
            0x49 => self.timer0.ocr[0] = u16::from(value),
            0x4A => {
                self.timer0.a = value;
                return self.pins_changed();
            }
            0x4B => self.ocr1[1] = value,
            0x4C => {
                self.gtccr = value;
                return self.pins_changed();
            }
            0x4D => self.ocr1[2] = value,
            0x4E => self.ocr1[0] = value,
            0x4F => self.count1 = value,
            0x50 => {
                self.tccr1 = value;
                return self.pins_changed();
            }
            0x52 => self.timer0.count = u16::from(value),
            0x53 => self.timer0.b = value,
            0x55 => self.mcucr = value,
            0x58 => {
                // A flag is cleared by writing a one to it.
                if value & 0x02 != 0 {
                    self.timer0.flags &= !TOV;
                }
                if value & 0x10 != 0 {
                    self.timer0.flags &= !OCFA;
                }
                if value & 0x08 != 0 {
                    self.timer0.flags &= !OCFB;
                }
                if value & 0x04 != 0 {
                    self.flags1 &= !TOV;
                }
                if value & 0x40 != 0 {
                    self.flags1 &= !OCFA;
                }
                if value & 0x20 != 0 {
                    self.flags1 &= !OCFB;
                }
            }
            0x59 => {
                self.timsk = value;
                self.timer0.mask = u8::from(value & 0x02 != 0) * TOV
                    | u8::from(value & 0x10 != 0) * OCFA
                    | u8::from(value & 0x08 != 0) * OCFB;
            }
            0x5A => self.gifr &= !value,
            0x5B => self.gimsk = value,
            _ => {}
        }
        false
    }

    fn tick(&mut self, spent: u32, now: u64, _displays: &mut [Ssd1306]) -> bool {
        let mut changed = self.timer0.tick(spent, Which::Zero);
        changed |= self.tick1(spent);
        if self.adc_due != 0 && now >= self.adc_due {
            self.adc_due = 0;
            self.convert();
        }
        changed && self.pins_changed()
    }

    /// The interrupt that waits and may be taken, by the number of its vector: the lowest
    /// number first.
    fn take_pending(&mut self) -> Option<u8> {
        // Pin 2 has an interrupt of its own. Set to answer to a low level, it asks for as
        // long as the pin is low.
        let low_level = self.mcucr & 3 == 0 && self.input & 4 == 0 && self.ddr & 4 == 0;
        if self.gimsk & 0x40 != 0 && (self.gifr & 0x40 != 0 || low_level) {
            self.gifr &= !0x40;
            return Some(1);
        }
        if self.gimsk & self.gifr & 0x20 != 0 {
            self.gifr &= !0x20;
            return Some(2);
        }
        if self.timsk & 0x40 != 0 && self.flags1 & OCFA != 0 {
            self.flags1 &= !OCFA;
            return Some(3);
        }
        if self.timsk & 0x04 != 0 && self.flags1 & TOV != 0 {
            self.flags1 &= !TOV;
            return Some(4);
        }
        let zero = self.timer0.flags & self.timer0.mask;
        if zero & TOV != 0 {
            self.timer0.flags &= !TOV;
            return Some(5);
        }
        if self.adcsra & 0x18 == 0x18 {
            self.adcsra &= !0x10;
            return Some(8);
        }
        if self.timsk & 0x20 != 0 && self.flags1 & OCFB != 0 {
            self.flags1 &= !OCFB;
            return Some(9);
        }
        if zero & OCFA != 0 {
            self.timer0.flags &= !OCFA;
            return Some(10);
        }
        if zero & OCFB != 0 {
            self.timer0.flags &= !OCFB;
            return Some(11);
        }
        None
    }

    fn set_input(&mut self, _port: usize, bit: u8, high: bool) -> bool {
        let mask = 1u8 << bit;
        if (self.input & mask != 0) == high {
            return false;
        }
        self.input ^= mask;
        if bit == 2 {
            let sense = self.mcucr & 3;
            if sense == 1 || (sense == 2 && !high) || (sense == 3 && high) {
                self.gifr |= 0x40;
            }
        }
        if self.pcmsk & mask != 0 {
            self.gifr |= 0x20;
        }
        true
    }

    fn level_out(&self, _port: usize) -> u8 {
        self.level()
    }

    fn direction(&self, _port: usize) -> u8 {
        self.ddr
    }

    fn latch(&self, _port: usize) -> u8 {
        self.port
    }

    fn set_analog(&mut self, pin: u8, volts: f32, supply: f32) {
        if let Some(slot) = self.analog.get_mut(pin as usize) {
            *slot = volts;
        }
        self.supply = supply;
    }

    fn take_serial(&mut self) -> Vec<u8> {
        Vec::new()
    }

    fn receive(&mut self, _byte: u8) {}

    fn eeprom(&mut self) -> &mut Vec<u8> {
        &mut self.eeprom
    }
}
