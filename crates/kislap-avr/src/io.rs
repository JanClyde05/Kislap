//! What the chip has besides its processor: the three ports, three timers, the analogue
//! converter, the serial port, the two-wire bus, a little permanent memory, and the
//! interrupts that all of them raise.

use crate::oled::Ssd1306;

pub(crate) const TOV: u8 = 0x01;
pub(crate) const OCFA: u8 = 0x02;
pub(crate) const OCFB: u8 = 0x04;

/// How a timer counts.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Count {
    /// Up to the top and over to zero.
    Normal,
    /// Up to a number that is set, and back to zero.
    Clear,
    /// Up and over, with the outputs set at zero and cleared at their numbers.
    Fast,
    /// Up to the top and down again: the outputs change on the way up and on the way down.
    Phase,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Which {
    Zero,
    One,
    Two,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Timer {
    pub(crate) a: u8,
    pub(crate) b: u8,
    pub(crate) count: u16,
    pub(crate) ocr: [u16; 2],
    pub(crate) icr: u16,
    pub(crate) mask: u8,
    pub(crate) flags: u8,
    /// Clock cycles not yet counted.
    left: u32,
    down: bool,
    /// What the two outputs are at, when the timer has them.
    pub(crate) out: [bool; 2],
}

impl Timer {
    /// How many clock cycles one count takes. Nothing while the timer is stopped.
    fn divider(&self, which: Which) -> u32 {
        let select = (self.b & 7) as usize;
        match which {
            Which::Two => [0, 1, 8, 32, 64, 128, 256, 1024][select],
            _ => [0, 1, 8, 64, 256, 1024, 0, 0][select],
        }
    }

    fn shape(&self, which: Which) -> (Count, u16) {
        if which == Which::One {
            let mode = self.a & 3 | self.b >> 1 & 0x0C;
            return match mode {
                1 => (Count::Phase, 0x00FF),
                2 => (Count::Phase, 0x01FF),
                3 => (Count::Phase, 0x03FF),
                4 => (Count::Clear, self.ocr[0]),
                5 => (Count::Fast, 0x00FF),
                6 => (Count::Fast, 0x01FF),
                7 => (Count::Fast, 0x03FF),
                8 | 10 => (Count::Phase, self.icr),
                9 | 11 => (Count::Phase, self.ocr[0]),
                12 => (Count::Clear, self.icr),
                14 => (Count::Fast, self.icr),
                15 => (Count::Fast, self.ocr[0]),
                _ => (Count::Normal, 0xFFFF),
            };
        }
        match self.a & 3 | self.b >> 1 & 4 {
            1 => (Count::Phase, 0xFF),
            2 => (Count::Clear, self.ocr[0]),
            3 => (Count::Fast, 0xFF),
            5 => (Count::Phase, self.ocr[0]),
            7 => (Count::Fast, self.ocr[0]),
            _ => (Count::Normal, 0xFF),
        }
    }

    /// What the timer does with an output: nothing, toggle, clear or set at its number.
    pub(crate) fn wiring(&self, channel: usize) -> u8 {
        if channel == 0 {
            self.a >> 6 & 3
        } else {
            self.a >> 4 & 3
        }
    }

    /// Counts the clock cycles that have passed. Returns whether an output changed.
    pub(crate) fn tick(&mut self, cycles: u32, which: Which) -> bool {
        let divider = self.divider(which);
        if divider == 0 {
            return false;
        }
        self.left += cycles;
        if self.left < divider {
            return false;
        }
        let before = self.out;
        let (count, top) = self.shape(which);
        while self.left >= divider {
            self.left -= divider;
            self.step(count, top);
        }
        before != self.out
    }

    fn step(&mut self, count: Count, top: u16) {
        if count == Count::Phase {
            if self.down {
                self.count = self.count.saturating_sub(1);
                if self.count == 0 {
                    self.down = false;
                    self.flags |= TOV;
                }
            } else {
                self.count = self.count.saturating_add(1);
                if self.count >= top {
                    self.count = top;
                    self.down = true;
                }
            }
            for channel in 0..2 {
                if self.count == self.ocr[channel] {
                    self.flags |= if channel == 0 { OCFA } else { OCFB };
                    match self.wiring(channel) {
                        2 => self.out[channel] = self.down,
                        3 => self.out[channel] = !self.down,
                        _ => {}
                    }
                }
            }
            return;
        }
        if self.count >= top {
            self.count = 0;
            if count != Count::Clear {
                self.flags |= TOV;
            }
            if count == Count::Fast {
                for channel in 0..2 {
                    match self.wiring(channel) {
                        2 => self.out[channel] = true,
                        3 => self.out[channel] = false,
                        _ => {}
                    }
                }
            }
        } else {
            self.count += 1;
        }
        for channel in 0..2 {
            if self.count == self.ocr[channel] {
                self.flags |= if channel == 0 { OCFA } else { OCFB };
                match self.wiring(channel) {
                    1 if count != Count::Fast => self.out[channel] = !self.out[channel],
                    2 => self.out[channel] = false,
                    3 => self.out[channel] = true,
                    _ => {}
                }
            }
        }
    }

    /// How many clock cycles pass before the timer does something that cannot wait to be
    /// told: raises an interrupt that is switched on, or moves a pin it has been given. It
    /// is the time to the next of its numbers, its top or nought, whichever of them it is
    /// that matters: never later than the thing itself.
    pub(crate) fn quiet(&self, which: Which) -> u32 {
        let divider = self.divider(which);
        // Stopped, or nothing it does is felt outside it. Its flags are set when it is next
        // told of the time, and that is before the program looks at them.
        if divider == 0 || (self.mask & 7 == 0 && self.a & 0xF0 == 0) {
            return u32::MAX;
        }
        let (count, top) = self.shape(which);
        let at = u32::from(self.count);
        let top = u32::from(top);
        // The counts until it next stands on a number that is ahead of it the way it goes.
        let ahead = |upwards: bool| {
            self.ocr
                .iter()
                .map(|&number| u32::from(number))
                .filter(|&number| if upwards { number > at && number <= top } else { number < at })
                .map(|number| number.abs_diff(at))
                .min()
                .unwrap_or(u32::MAX)
        };
        let counts = if count == Count::Phase && self.down {
            // Down to a number, or to nought, where it turns and says that it has.
            ahead(false).min(at.max(1))
        } else if count == Count::Phase {
            // Up to a number, or to the top, where it turns.
            ahead(true).min(top.saturating_sub(at).max(1))
        } else {
            // Up to a number, or over the top to nought.
            ahead(true).min(top.saturating_sub(at) + 1)
        };
        counts.saturating_mul(divider).saturating_sub(self.left).max(1)
    }

    /// The interrupt that waits, by its place among the timer's three, and its flag taken.
    pub(crate) fn take(&mut self) -> Option<u8> {
        let waiting = self.flags & self.mask;
        for (place, flag) in [(0, OCFA), (1, OCFB), (2, TOV)] {
            if waiting & flag != 0 {
                self.flags &= !flag;
                return Some(place);
            }
        }
        None
    }
}

/// What the two-wire bus is in the middle of.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Wire {
    #[default]
    Idle,
    Start,
    Address,
    Send,
    Receive,
}

pub struct Io {
    /// The ports as the program wrote them: B, C, D.
    pub port: [u8; 3],
    pub ddr: [u8; 3],
    /// What the outside puts on the pins.
    input: [u8; 3],
    last: [u8; 6],
    timer0: Timer,
    timer1: Timer,
    timer2: Timer,
    /// The high byte of a sixteen-bit register, kept until its low byte is written or read.
    temp: u8,
    eicra: u8,
    eimsk: u8,
    eifr: u8,
    pcicr: u8,
    pcifr: u8,
    pcmsk: [u8; 3],
    admux: u8,
    adcsra: u8,
    adc: u16,
    adc_due: u64,
    /// Volts at A0 to A5, and the supply the converter measures against.
    pub analog: [f32; 6],
    pub supply: f32,
    ucsra: u8,
    ucsrb: u8,
    /// What sets the speed of the serial port, and the clock cycle at which the last byte
    /// given to it will have left it: nought when none is on its way.
    ubrr: u16,
    sent_at: u64,
    pub serial_out: Vec<u8>,
    twcr: u8,
    twsr: u8,
    /// The two bits of the status register that slow the bus: by 1, 4, 16 or 64.
    twps: u8,
    twdr: u8,
    twbr: u8,
    wire: Wire,
    wire_due: u64,
    wire_begun: bool,
    wire_to: Option<usize>,
    wire_ack: bool,
    eeprom: Vec<u8>,
    eear: u16,
    eedr: u8,
    eecr: u8,
    /// What has arrived at the serial port and has not been read.
    serial_in: std::collections::VecDeque<u8>,
    spcr: u8,
    spsr: u8,
    /// The byte the serial peripheral interface last took in, and the one it is sending.
    spdr: u8,
    spi_out: u8,
    spi_in: u8,
    /// When the byte being sent began, in clock cycles; nought when none is.
    spi_start: u64,
    spi_period: u64,
    /// How many of its bits have been taken in.
    spi_bits: u8,
    spi_sck: bool,
    spi_mosi: bool,
    /// The status was read with the flag up: reading the data then takes the flag down.
    spi_seen: bool,
    /// It has stopped to be told what the data-in pin sees, for the bit it is about to take,
    /// and when it did.
    spi_asked: bool,
    spi_looked: u64,
}

impl Default for Io {
    fn default() -> Self {
        Self {
            port: [0; 3],
            ddr: [0; 3],
            input: [0; 3],
            last: [0; 6],
            timer0: Timer::default(),
            timer1: Timer::default(),
            timer2: Timer::default(),
            temp: 0,
            eicra: 0,
            eimsk: 0,
            eifr: 0,
            pcicr: 0,
            pcifr: 0,
            pcmsk: [0; 3],
            admux: 0,
            adcsra: 0,
            adc: 0,
            adc_due: 0,
            analog: [0.0; 6],
            supply: 5.0,
            ucsra: 0,
            ucsrb: 0,
            ubrr: 0,
            sent_at: 0,
            serial_out: Vec::new(),
            twcr: 0,
            twsr: 0xF8,
            twps: 0,
            twdr: 0xFF,
            twbr: 0,
            wire: Wire::Idle,
            wire_due: 0,
            wire_begun: false,
            wire_to: None,
            wire_ack: false,
            eeprom: vec![0xFF; 1024],
            eear: 0,
            eedr: 0,
            eecr: 0,
            serial_in: std::collections::VecDeque::new(),
            spcr: 0,
            spsr: 0,
            spdr: 0,
            spi_out: 0,
            spi_in: 0,
            spi_start: 0,
            spi_period: 0,
            spi_bits: 0,
            spi_sck: false,
            spi_mosi: false,
            spi_seen: false,
            spi_asked: false,
            spi_looked: 0,
        }
    }
}

impl crate::Model for Io {
    const NAME: &'static str = "ATmega328P";
    const FLASH_WORDS: usize = 16 * 1024;
    const DATA_END: usize = 0x900;
    const RAM_START: usize = 0x100;
    const VECTOR_WORDS: u16 = 2;
    const SIGNATURE: [u8; 3] = [0x1E, 0x95, 0x0F];
    const PAGE_WORDS: usize = 64;
    const FUSES: [u8; 3] = [0xFF, 0xDE, 0xFD];
    const PINS: u8 = 20;

    /// Port B is 0, C is 1, D is 2. Pins 0 to 7 are port D, 8 to 13 port B, A0 to A5 port C.
    fn place(pin: u8) -> (usize, u8) {
        match pin {
            0..=7 => (2, pin),
            8..=13 => (0, pin - 8),
            _ => (1, (pin - 14).min(5)),
        }
    }

    fn hertz(_fuses: &[u8; 3]) -> u64 {
        crate::CLOCK
    }

    fn read(&mut self, address: usize, now: u64, data: &[u8]) -> u8 {
        Io::read(self, address, now, data)
    }

    fn write(&mut self, address: usize, value: u8, now: u64, displays: &mut [Ssd1306]) -> bool {
        Io::write(self, address, value, now, displays)
    }

    fn tick(&mut self, spent: u32, now: u64, displays: &mut [Ssd1306]) -> bool {
        Io::tick(self, spent, now, displays)
    }

    fn take_pending(&mut self) -> Option<u8> {
        Io::take_pending(self)
    }

    fn quiet(&self, now: u64) -> u32 {
        Io::quiet(self, now)
    }

    fn set_input(&mut self, port: usize, bit: u8, high: bool) -> bool {
        Io::set_input(self, port, bit, high)
    }

    fn level_out(&self, port: usize) -> u8 {
        Io::level_out(self, port)
    }

    fn direction(&self, port: usize) -> u8 {
        self.ddr[port]
    }

    fn latch(&self, port: usize) -> u8 {
        self.port[port]
    }

    fn set_analog(&mut self, channel: u8, volts: f32, supply: f32) {
        if let Some(slot) = self.analog.get_mut(channel as usize) {
            *slot = volts;
        }
        self.supply = supply;
    }

    fn take_serial(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.serial_out)
    }

    fn receive(&mut self, byte: u8) {
        // A byte that arrives before the program has switched the receiver on is lost.
        if self.ucsrb & 0x10 != 0 {
            self.serial_in.push_back(byte);
        }
    }

    fn eeprom(&mut self) -> &mut Vec<u8> {
        &mut self.eeprom
    }
}

impl Io {
    /// The levels a port's outputs are at: what the program wrote, or what a timer makes of
    /// a pin it has been given.
    pub fn level_out(&self, port: usize) -> u8 {
        let mut level = self.port[port];
        let mut timed = |timer: &Timer, channel: usize, bit: u8| {
            if timer.wiring(channel) != 0 {
                level = if timer.out[channel] { level | 1 << bit } else { level & !(1 << bit) };
            }
        };
        match port {
            0 => {
                timed(&self.timer1, 0, 1);
                timed(&self.timer1, 1, 2);
                timed(&self.timer2, 0, 3);
                // As a master, the serial peripheral interface has the clock (pin 13) and
                // the data out (pin 11).
                if self.spcr & 0x50 == 0x50 {
                    level = level & !0x28 | u8::from(self.spi_sck) << 5 | u8::from(self.spi_mosi) << 3;
                }
            }
            2 => {
                timed(&self.timer2, 1, 3);
                timed(&self.timer0, 1, 5);
                timed(&self.timer0, 0, 6);
            }
            _ => {}
        }
        level
    }

    /// Whether a pin does something else than when this was last asked.
    fn pins_changed(&mut self) -> bool {
        let mut now = [0u8; 6];
        for port in 0..3 {
            now[2 * port] = self.ddr[port];
            now[2 * port + 1] = self.level_out(port) & self.ddr[port] | self.port[port] & !self.ddr[port];
        }
        std::mem::replace(&mut self.last, now) != now
    }

    /// Says what a pin sees from outside. Returns whether that is new.
    pub fn set_input(&mut self, port: usize, bit: u8, high: bool) -> bool {
        let mask = 1u8 << bit;
        let was = self.input[port] & mask != 0;
        if was == high {
            return false;
        }
        self.input[port] ^= mask;
        // A pin that changed can raise an interrupt: D2 and D3 each their own, any pin its port's.
        if port == 2 && (bit == 2 || bit == 3) {
            let which = bit - 2;
            let sense = self.eicra >> (2 * which) & 3;
            if sense == 1 || (sense == 2 && !high) || (sense == 3 && high) {
                self.eifr |= 1 << which;
            }
        }
        if self.pcmsk[port] & mask != 0 {
            self.pcifr |= 1 << port;
        }
        true
    }

    pub fn read(&mut self, address: usize, now: u64, data: &[u8]) -> u8 {
        match address {
            0x23..=0x2B => {
                let (port, kind) = ((address - 0x23) / 3, (address - 0x23) % 3);
                match kind {
                    0 => self.input[port] & !self.ddr[port] | self.level_out(port) & self.ddr[port],
                    1 => self.ddr[port],
                    _ => self.port[port],
                }
            }
            0x35 => self.timer0.flags,
            0x36 => self.timer1.flags,
            0x37 => self.timer2.flags,
            0x3B => self.pcifr,
            0x3C => self.eifr,
            0x3F => self.eecr & 0x0C,
            0x40 => self.eedr,
            0x46 => self.timer0.count as u8,
            0x4C => self.spcr,
            0x4D => {
                self.spi_seen = self.spsr & 0x80 != 0;
                self.spsr
            }
            0x4E => {
                if self.spi_seen {
                    self.spsr &= !0x80;
                    self.spi_seen = false;
                }
                self.spdr
            }
            0x78 => self.adc_bytes().0,
            0x79 => self.adc_bytes().1,
            0x7A => self.adcsra,
            0x84 => {
                self.temp = (self.timer1.count >> 8) as u8;
                self.timer1.count as u8
            }
            0x85 => self.temp,
            0xB2 => self.timer2.count as u8,
            0xB9 => self.twsr | self.twps,
            0xBB => self.twdr,
            0xBC => self.twcr,
            // The serial port is always ready for the next byte to send; a byte that has
            // arrived waits to be read; and the flag that says the last byte has left is
            // set once it has.
            0xC0 => {
                self.sent(now);
                0x20 | self.ucsra & 0x42 | if self.serial_in.is_empty() { 0 } else { 0x80 }
            }
            0xC6 => self.serial_in.pop_front().unwrap_or(0),
            _ => data[address],
        }
    }

    /// The two bytes of a conversion, low and high, as they are set to be read.
    /// How many clock cycles a byte takes to leave the serial port: a start bit, eight
    /// bits and a stop bit, each as long as the speed that was set makes it.
    fn frame(&self) -> u64 {
        let beats = if self.ucsra & 0x02 != 0 { 8 } else { 16 };
        10 * beats * (u64::from(self.ubrr) + 1)
    }

    /// Sets the flag that says the last byte has left the serial port, once it has.
    fn sent(&mut self, now: u64) {
        if self.sent_at != 0 && now >= self.sent_at {
            self.sent_at = 0;
            self.ucsra |= 0x40;
        }
    }

    fn adc_bytes(&self) -> (u8, u8) {
        if self.admux & 0x20 != 0 {
            ((self.adc << 6) as u8, (self.adc >> 2) as u8)
        } else {
            (self.adc as u8, (self.adc >> 8) as u8)
        }
    }

    /// Writes a register. Returns whether a pin does something else afterwards.
    pub fn write(&mut self, address: usize, value: u8, now: u64, displays: &mut [Ssd1306]) -> bool {
        match address {
            0x23..=0x2B => {
                let (port, kind) = ((address - 0x23) / 3, (address - 0x23) % 3);
                match kind {
                    // Writing a one to an input register turns that output over.
                    0 => self.port[port] ^= value,
                    1 => self.ddr[port] = value,
                    _ => self.port[port] = value,
                }
                return self.pins_changed();
            }
            // A flag is cleared by writing a one to it.
            0x35 => self.timer0.flags &= !value,
            0x36 => self.timer1.flags &= !value,
            0x37 => self.timer2.flags &= !value,
            0x3B => self.pcifr &= !value,
            0x3C => self.eifr &= !value,
            0x3D => self.eimsk = value,
            0x3F => {
                let at = self.eear as usize & 0x3FF;
                if value & 0x01 != 0 {
                    self.eedr = self.eeprom[at];
                }
                if value & 0x02 != 0 && self.eecr & 0x04 != 0 {
                    self.eeprom[at] = self.eedr;
                }
                self.eecr = value & 0x0C;
            }
            0x40 => self.eedr = value,
            0x41 => self.eear = self.eear & 0xFF00 | u16::from(value),
            0x42 => self.eear = self.eear & 0x00FF | u16::from(value) << 8,
            0x44 => {
                self.timer0.a = value;
                return self.pins_changed();
            }
            0x45 => self.timer0.b = value,
            0x46 => self.timer0.count = u16::from(value),
            0x47 => self.timer0.ocr[0] = u16::from(value),
            0x48 => self.timer0.ocr[1] = u16::from(value),
            0x4C => {
                self.spcr = value;
                return self.pins_changed();
            }
            0x4D => self.spsr = self.spsr & 0xC0 | value & 0x01,
            0x4E => {
                if self.spcr & 0x50 == 0x50 && self.spi_start == 0 {
                    // A byte goes out, its highest bit first, eight beats of the clock long.
                    let divider = [4u64, 16, 64, 128][(self.spcr & 3) as usize];
                    self.spi_period = if self.spsr & 1 != 0 { divider / 2 } else { divider };
                    self.spi_out = value;
                    self.spi_in = 0;
                    self.spi_bits = 0;
                    self.spi_asked = false;
                    self.spi_start = now.max(1);
                    self.spi_mosi = value & 0x80 != 0;
                    self.spi_sck = self.spcr & 0x08 != 0;
                    self.spsr &= !0x80;
                    self.spi_seen = false;
                    return self.pins_changed();
                }
            }
            0x68 => self.pcicr = value,
            0x69 => self.eicra = value,
            0x6B..=0x6D => self.pcmsk[address - 0x6B] = value,
            0x6E => self.timer0.mask = value,
            0x6F => self.timer1.mask = value,
            0x70 => self.timer2.mask = value,
            0x7A => {
                // The flag is cleared by a one; a conversion that is asked for is begun.
                let flag = self.adcsra & 0x10 & !value;
                self.adcsra = value & 0xEF | flag;
                if value & 0xC0 == 0xC0 && self.adc_due == 0 {
                    let divider = 1u64 << (value & 7).max(1);
                    self.adc_due = now + 13 * divider;
                }
            }
            0x7C => self.admux = value,
            0x80 => {
                self.timer1.a = value;
                return self.pins_changed();
            }
            0x81 => self.timer1.b = value,
            0x85 | 0x87 | 0x89 | 0x8B => self.temp = value,
            0x84 => self.timer1.count = u16::from(self.temp) << 8 | u16::from(value),
            0x86 => self.timer1.icr = u16::from(self.temp) << 8 | u16::from(value),
            0x88 => self.timer1.ocr[0] = u16::from(self.temp) << 8 | u16::from(value),
            0x8A => self.timer1.ocr[1] = u16::from(self.temp) << 8 | u16::from(value),
            0xB0 => {
                self.timer2.a = value;
                return self.pins_changed();
            }
            0xB1 => self.timer2.b = value,
            0xB2 => self.timer2.count = u16::from(value),
            0xB3 => self.timer2.ocr[0] = u16::from(value),
            0xB4 => self.timer2.ocr[1] = u16::from(value),
            0xB8 => self.twbr = value,
            0xB9 => self.twps = value & 3,
            0xBB => self.twdr = value,
            0xBC => self.wire_control(value, now, displays),
            0xC0 => {
                self.sent(now);
                self.ucsra = self.ucsra & !(value & 0x40) & 0x40 | value & 0x02;
            }
            0xC1 => self.ucsrb = value,
            0xC4 => self.ubrr = self.ubrr & 0x0F00 | u16::from(value),
            0xC5 => self.ubrr = self.ubrr & 0x00FF | u16::from(value & 0x0F) << 8,
            0xC6 => {
                // What is read of it is there at once. On its wire it is ten bits long,
                // and behind whatever is still on its way: the flag that says it has
                // left is set when it has, which is what `Serial.flush()` waits for.
                self.serial_out.push(value);
                self.sent(now);
                self.sent_at = self.sent_at.max(now) + self.frame();
            }
            _ => {}
        }
        false
    }

    /// The control register of the two-wire bus was written: the next piece of a message
    /// begins, and is over a byte's time later.
    fn wire_control(&mut self, value: u8, now: u64, displays: &mut [Ssd1306]) {
        const INT: u8 = 0x80;
        const START: u8 = 0x20;
        const STOP: u8 = 0x10;
        const ENABLE: u8 = 0x04;
        // The flag is cleared by a one, and stays if a nought is written.
        let flag = self.twcr & INT & !value;
        self.twcr = value & 0x65 | flag;
        if value & ENABLE == 0 {
            self.wire = Wire::Idle;
            self.wire_due = 0;
            return;
        }
        if value & INT == 0 {
            return;
        }
        if value & STOP != 0 {
            if let Some(display) = self.wire_to.take().and_then(|index| displays.get_mut(index)) {
                display.stop();
            }
            self.wire_begun = false;
            self.twsr = 0xF8;
            self.wire = Wire::Idle;
            self.wire_due = 0;
        }
        // Nine bits to a byte, at the speed the program has set.
        let prescale = 1u64 << (2 * u32::from(self.twps));
        let byte = 9 * (16 + 2 * u64::from(self.twbr) * prescale);
        if value & START != 0 {
            self.wire = Wire::Start;
            self.wire_due = now + byte / 9 * 2;
        } else if value & STOP == 0 {
            self.wire = match self.twsr {
                0x08 | 0x10 => Wire::Address,
                0x18 | 0x28 => Wire::Send,
                0x40 | 0x50 => Wire::Receive,
                _ => Wire::Idle,
            };
            self.wire_ack = value & 0x40 != 0;
            self.wire_due = if self.wire == Wire::Idle { 0 } else { now + byte };
        }
    }

    fn wire_done(&mut self, displays: &mut [Ssd1306]) {
        match self.wire {
            Wire::Start => {
                self.twsr = if self.wire_begun { 0x10 } else { 0x08 };
                self.wire_begun = true;
            }
            Wire::Address => {
                let (address, read) = (self.twdr >> 1, self.twdr & 1 != 0);
                self.wire_to = displays.iter().position(|display| display.powered && display.address == address);
                match self.wire_to {
                    Some(index) => {
                        displays[index].start();
                        self.twsr = if read { 0x40 } else { 0x18 };
                    }
                    None => self.twsr = if read { 0x48 } else { 0x20 },
                }
            }
            Wire::Send => match self.wire_to.and_then(|index| displays.get_mut(index)) {
                Some(display) => {
                    display.write(self.twdr);
                    self.twsr = 0x28;
                }
                None => self.twsr = 0x30,
            },
            Wire::Receive => {
                // A display asked about itself says whether it is on.
                let on = self.wire_to.and_then(|index| displays.get(index)).is_some_and(|display| display.on);
                self.twdr = if on { 0x00 } else { 0x40 };
                self.twsr = if self.wire_ack { 0x50 } else { 0x58 };
            }
            Wire::Idle => return,
        }
        self.wire = Wire::Idle;
        self.twcr |= 0x80;
    }

    /// Lets `spent` clock cycles pass for everything that counts them. Returns whether a pin
    /// does something else afterwards.
    pub fn tick(&mut self, spent: u32, now: u64, displays: &mut [Ssd1306]) -> bool {
        let mut changed = self.timer0.tick(spent, Which::Zero);
        changed |= self.timer1.tick(spent, Which::One);
        changed |= self.timer2.tick(spent, Which::Two);
        if self.adc_due != 0 && now >= self.adc_due {
            self.adc_due = 0;
            self.convert();
        }
        if self.wire_due != 0 && now >= self.wire_due {
            self.wire_due = 0;
            self.wire_done(displays);
        }
        self.sent(now);
        let mut look = false;
        if self.spi_start != 0 {
            let (pins, wants) = self.spi_tick(now);
            changed |= pins;
            look = wants;
        }
        (changed && self.pins_changed()) || look
    }

    /// How many clock cycles may pass before something here has to be told of the time,
    /// whatever the program does: see [`crate::Model::quiet`].
    pub fn quiet(&self, now: u64) -> u32 {
        let mut quiet = self
            .timer0
            .quiet(Which::Zero)
            .min(self.timer1.quiet(Which::One))
            .min(self.timer2.quiet(Which::Two));
        // A conversion and a byte on the two-wire bus are over at a moment that is known.
        for due in [self.adc_due, self.wire_due] {
            if due != 0 {
                quiet = quiet.min(due.saturating_sub(now).clamp(1, u64::from(u32::MAX)) as u32);
            }
        }
        // A byte on its way out of the serial peripheral interface moves two pins at every
        // beat of its clock, and stops to look at a third: a microsecond at a time, as before.
        if self.spi_start != 0 {
            quiet = quiet.min(crate::BATCH);
        }
        // A program that asked to be interrupted when a byte has left the serial port is
        // told at that moment.
        if self.sent_at != 0 && self.ucsrb & 0x40 != 0 {
            quiet = quiet.min(self.sent_at.saturating_sub(now).clamp(1, u64::from(u32::MAX)) as u32);
        }
        quiet
    }

    /// The byte on its way out of the serial peripheral interface: where its clock and its
    /// data are by now, and what has come in. Returns whether either pin has changed, and
    /// whether whoever runs the chip must be given the time to say what the data-in pin sees.
    ///
    /// Each bit that comes in is taken a quarter of a beat after the clock has risen, not as
    /// it rises. What answers is on the far side of a circuit that is worked out in steps:
    /// it sees the clock a step late, and its answer needs a step to arrive. The chip stops
    /// at the moment it wants to look, the circuit catches up, and then it looks.
    fn spi_tick(&mut self, now: u64) -> (bool, bool) {
        let period = self.spi_period.max(2);
        let elapsed = now - self.spi_start;
        let bit = (elapsed / period).min(8);
        let idle = self.spcr & 0x08 != 0;
        let (sck, mosi) = if bit < 8 {
            let beat = elapsed % period >= period / 2;
            (beat != idle, self.spi_out & (0x80 >> bit) != 0)
        } else {
            (idle, self.spi_mosi)
        };
        let mut look = false;
        if period >= 32 {
            let due = u64::from(self.spi_bits) * period + period / 2 + period / 4;
            if self.spi_bits < 8 && elapsed >= due {
                if !self.spi_asked {
                    self.spi_asked = true;
                    self.spi_looked = now;
                    look = true;
                } else if now >= self.spi_looked + 16 {
                    // Not in the same breath as the asking: only once the chip has been
                    // stopped and started again can the pin have been told anything.
                    self.spi_in = self.spi_in << 1 | u8::from(self.input[0] & 0x10 != 0);
                    self.spi_bits += 1;
                    self.spi_asked = false;
                }
            }
        } else {
            // Too fast for anything in the circuit to answer: the bits are taken as they
            // come, from whatever the pin last saw.
            while self.spi_bits < 8 && elapsed >= (u64::from(self.spi_bits) + 1) * period {
                self.spi_in = self.spi_in << 1 | u8::from(self.input[0] & 0x10 != 0);
                self.spi_bits += 1;
            }
        }
        if self.spi_bits == 8 && elapsed >= 8 * period {
            self.spdr = self.spi_in;
            self.spsr |= 0x80;
            self.spi_start = 0;
        }
        let changed = sck != self.spi_sck || mosi != self.spi_mosi;
        self.spi_sck = sck;
        self.spi_mosi = mosi;
        (changed, look)
    }

    /// A conversion is over: the voltage of the chosen input, as a number from 0 to 1023.
    fn convert(&mut self) {
        let volts = match self.admux & 0x0F {
            channel @ 0..=5 => self.analog[channel as usize],
            // The chip's own thermometer, and its reference of 1.1 V.
            8 => 0.314,
            14 => 1.1,
            _ => 0.0,
        };
        let against = if self.admux >> 6 == 3 { 1.1 } else { self.supply.max(0.1) };
        self.adc = ((volts / against * 1024.0).floor().clamp(0.0, 1023.0)) as u16;
        self.adcsra = self.adcsra & !0x40 | 0x10;
    }

    /// The interrupt that waits and may be taken, by the number of its vector: the lowest
    /// number first, as the chip has it. Its flag is taken with it where the chip does that.
    pub fn take_pending(&mut self) -> Option<u8> {
        for which in 0..2u8 {
            let bit = 1 << which;
            // Set to answer to a low level, it asks for as long as the pin is low.
            let low_level = self.eicra >> (2 * which) & 3 == 0 && self.input[2] & (4 << which) == 0 && self.ddr[2] & (4 << which) == 0;
            if self.eimsk & bit != 0 && (self.eifr & bit != 0 || low_level) {
                self.eifr &= !bit;
                return Some(1 + which);
            }
        }
        for group in 0..3u8 {
            let bit = 1 << group;
            if self.pcicr & self.pcifr & bit != 0 {
                self.pcifr &= !bit;
                return Some(3 + group);
            }
        }
        if let Some(place) = self.timer2.take() {
            return Some(7 + place);
        }
        if let Some(place) = self.timer1.take() {
            return Some(11 + place);
        }
        if let Some(place) = self.timer0.take() {
            return Some(14 + place);
        }
        if self.spcr & self.spsr & 0x80 != 0 {
            self.spsr &= !0x80;
            return Some(17);
        }
        if self.ucsrb & 0x80 != 0 && !self.serial_in.is_empty() {
            return Some(18);
        }
        if self.ucsrb & 0x20 != 0 {
            return Some(19);
        }
        if self.ucsrb & self.ucsra & 0x40 != 0 {
            self.ucsra &= !0x40;
            return Some(20);
        }
        if self.adcsra & 0x18 == 0x18 {
            self.adcsra &= !0x10;
            return Some(21);
        }
        if self.twcr & 0x81 == 0x81 {
            return Some(24);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers that come out the same every time.
    struct Lots(u64);

    impl Lots {
        fn below(&mut self, count: u32) -> u32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            ((self.0 >> 20) % u64::from(count)) as u32
        }
    }

    /// A timer that is told of the time only when it says something is due must not say
    /// so later than the thing happens: an interrupt would be taken late, a pulse would be
    /// the wrong width. Ten thousand timers, of all three kinds, in every way of counting,
    /// with their numbers, their count and their direction drawn by lot: each is run one
    /// clock cycle at a time until a flag goes up or an output moves, and that is never
    /// sooner than it said. Nor does it say sooner than it must where that can be told:
    /// what it says is the first thing it does in more than half of them.
    #[test]
    fn a_timer_says_no_later_than_it_is_when_it_next_does_something() {
        let mut lots = Lots(0x9E37_79B9_7F4A_7C15);
        let (mut happened, mut exact) = (0u32, 0u32);
        for round in 0..10_000 {
            let which = [Which::Zero, Which::One, Which::Two][lots.below(3) as usize];
            let wide = which == Which::One;
            let span = if wide { 0x400 } else { 0x100 };
            let mut timer = Timer {
                // What it does with its outputs and the low two bits of how it counts; the
                // other bits of how it counts, and a clock that runs.
                a: (lots.below(16) << 4 | lots.below(4)) as u8,
                b: (lots.below(4) << 3 | 1 + lots.below(5)) as u8,
                count: lots.below(span) as u16,
                ocr: [lots.below(span) as u16, lots.below(span) as u16],
                icr: lots.below(span) as u16,
                mask: 7,
                ..Timer::default()
            };
            timer.down = lots.below(2) == 1;
            let divider = timer.divider(which);
            timer.left = lots.below(divider);
            let said = timer.quiet(which);
            assert!(said >= 1, "round {round}: a timer that says nothing is due at all");
            let outputs = timer.out;
            let mut cycles = 0u32;
            while cycles < 300_000 {
                timer.tick(1, which);
                cycles += 1;
                if timer.flags != 0 || timer.out != outputs {
                    break;
                }
            }
            if timer.flags != 0 || timer.out != outputs {
                happened += 1;
                assert!(
                    said <= cycles,
                    "round {round}: it said {said} cycles, and after {cycles} it had done something: a {:02X}, b {:02X}",
                    timer.a,
                    timer.b
                );
                exact += u32::from(said == cycles);
            }
        }
        assert!(happened > 9_000, "{happened} of the timers did something");
        assert!(2 * exact > happened, "{exact} of {happened} said the very cycle");
    }

    /// One that is known by heart: timer 0 as an Arduino sets it, a count for every 64
    /// clock cycles, with pin 6 given to it and 128 for its number. From nought the pin
    /// moves after 128 counts, and from there again when the timer goes over its top.
    #[test]
    fn a_timer_with_a_pin_says_when_the_pin_moves() {
        let mut timer = Timer {
            a: 0x83,
            b: 0x03,
            ocr: [128, 0],
            // As it is after it has gone over its top: the pin is high until the number.
            out: [true, false],
            ..Timer::default()
        };
        assert_eq!(timer.quiet(Which::Zero), 128 * 64);
        assert!(!timer.tick(128 * 64 - 1, Which::Zero), "it moved a cycle early");
        assert_eq!(timer.quiet(Which::Zero), 1);
        assert!(timer.tick(1, Which::Zero), "it did not move when it said it would");
        assert_eq!(timer.quiet(Which::Zero), 128 * 64);
        // With no pin and no interrupt nothing of it is felt, and it has all the time there is.
        timer.a = 0x03;
        assert_eq!(timer.quiet(Which::Zero), u32::MAX);
        timer.mask = 1;
        assert_eq!(timer.quiet(Which::Zero), 128 * 64);
    }
}
