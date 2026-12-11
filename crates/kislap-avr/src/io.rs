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

/// The pins of the two-wire bus, as port and bit: A5 is its clock and A4 its data.
const TWO_WIRE_CLOCK: (usize, u8) = (1, 5);
const TWO_WIRE_DATA: (usize, u8) = (1, 4);

/// The displays on the two-wire bus, as a program that makes the bus pin by pin finds
/// them: each by its address, and one at a time.
struct Displays<'a> {
    displays: &'a mut [Ssd1306],
    to: &'a mut Option<usize>,
}

impl crate::bypins::TwoWirePeer for Displays<'_> {
    fn begin(&mut self, address: u8, _read: bool, seconds: f64) -> bool {
        // A message that begins again without a stop ends the one before it.
        self.end(seconds);
        *self.to = self.displays.iter().position(|display| display.powered && display.address == address);
        match self.to.and_then(|index| self.displays.get_mut(index)) {
            Some(display) => {
                display.start();
                true
            }
            None => false,
        }
    }

    fn write(&mut self, byte: u8, _seconds: f64) -> bool {
        match self.to.and_then(|index| self.displays.get_mut(index)) {
            Some(display) => {
                display.write(byte);
                true
            }
            None => false,
        }
    }

    fn read(&mut self, _seconds: f64) -> u8 {
        // A display asked about itself says whether it is on.
        let on = self.to.and_then(|index| self.displays.get(index)).is_some_and(|display| display.on);
        if on {
            0x00
        } else {
            0x40
        }
    }

    fn end(&mut self, _seconds: f64) {
        if let Some(display) = self.to.take().and_then(|index| self.displays.get_mut(index)) {
            display.stop();
        }
    }
}

/// Something on the four-wire bus that is spoken to a byte at a time: a radio, a memory
/// card. The chip is its master. Every time is the circuit's, in seconds.
pub trait SpiPeer: Send {
    /// Its select wire has gone low: a message to it begins.
    fn selected(&mut self, seconds: f64);
    /// A byte goes out to it: the byte it gives back in the same eight beats of the clock.
    fn exchange(&mut self, out: u8, seconds: f64) -> u8;
    /// Its select wire has gone high: the message is over.
    fn released(&mut self, seconds: f64);
    /// Another wire it listens to has changed, by the number it knows that wire by: the
    /// enable of a radio, a reset. `None` is a wire that the chip no longer drives.
    fn told(&mut self, _wire: u8, _level: Option<bool>, _seconds: f64) {}
    /// The byte it gives back for the next one that goes out to it, before that one has
    /// gone. A program that makes the bus pin by pin reads it off the wire back a bit at
    /// a time while its own byte is still on its way: no chip's answer depends on the
    /// byte it is being given in the same eight beats.
    fn offers(&mut self, _seconds: f64) -> u8 {
        0
    }
}

/// A peer on the bus, and the pins of the chip that its wires are on: each as the port
/// (B, C, D as 0, 1, 2) and the bit.
pub struct SpiSlot {
    pub peer: std::sync::Arc<std::sync::Mutex<dyn SpiPeer>>,
    /// The pin that selects it. Without one it is never spoken to.
    pub select: Option<(usize, u8)>,
    /// The pins of up to two more wires it listens to.
    pub wires: [Option<(usize, u8)>; 2],
    /// The pins its clock, its data-in and its data-out are on, where a program may make
    /// the bus on them pin by pin: any three pins of the chip.
    pub bus: Option<[(usize, u8); 3]>,
    selected: bool,
    levels: [Option<bool>; 2],
    by_pins: crate::bypins::SpiByPins,
}

impl SpiSlot {
    pub fn new(peer: std::sync::Arc<std::sync::Mutex<dyn SpiPeer>>, select: Option<(usize, u8)>, wires: [Option<(usize, u8)>; 2]) -> Self {
        Self {
            peer,
            select,
            wires,
            bus: None,
            selected: false,
            levels: [None; 2],
            by_pins: crate::bypins::SpiByPins::default(),
        }
    }

    /// Whether it is on the bus of the chip itself: pins 13, 11 and 12, which are bits 5,
    /// 3 and 4 of port B. One of which that is not said is taken to be.
    fn on_own_bus(&self) -> bool {
        self.bus.is_none_or(|bus| bus == [(0, 5), (0, 3), (0, 4)])
    }

    /// The same, with its clock, its data-in and its data-out on these pins of the chip.
    pub fn on_pins(mut self, clock: (usize, u8), data_in: (usize, u8), data_out: (usize, u8)) -> Self {
        self.bus = Some([clock, data_in, data_out]);
        self
    }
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
    /// The two-wire bus as a program makes it pin by pin on A5 and A4, while the part of
    /// the chip that is for that bus is switched off; and which display it speaks to.
    two_wire: crate::bypins::TwoWireByPins,
    pins_to: Option<usize>,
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
    /// What is on the bus and answers a byte at a time, and the byte the one that is
    /// selected has given back for the one on its way out.
    pub peers: Vec<SpiSlot>,
    spi_answer: Option<u8>,
    /// A moment of the circuit's time, in seconds, and the clock cycle of the chip it
    /// was: by these the peers are told the time of the circuit.
    pub peer_time: (f64, u64),
    /// Clock cycles a second, for the same.
    pub peer_hertz: u64,
    /// Pins of each port with nothing on them but the wire of a peer that is told of them
    /// here: a change of one is no reason for the circuit to look.
    pub quiet: [u8; 3],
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
            two_wire: crate::bypins::TwoWireByPins::default(),
            pins_to: None,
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
            peers: Vec::new(),
            spi_answer: None,
            peer_time: (0.0, 0),
            peer_hertz: crate::CLOCK,
            quiet: [0; 3],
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

    fn carry_over(&mut self, old: &mut Self, now: u64) {
        self.keep_peers(old, now);
    }

    fn let_go(&mut self, now: u64) {
        self.peers_let_go(now);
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

    /// The time of the circuit at a clock cycle of the chip.
    fn peer_seconds(&self, now: u64) -> f64 {
        self.peer_time.0 + now.saturating_sub(self.peer_time.1) as f64 / self.peer_hertz.max(1) as f64
    }

    /// What a pin does to a wire: low or high where the program drives it, nothing where
    /// it is an input.
    fn wire_level(&self, pin: (usize, u8)) -> Option<bool> {
        let mask = 1u8 << pin.1;
        (self.ddr[pin.0] & mask != 0).then_some(self.port[pin.0] & mask != 0)
    }

    /// Tells what is on the bus of the wires that the program has just changed: a select
    /// wire that went low or high, another wire that changed.
    fn peers_see(&mut self, now: u64) {
        let seconds = self.peer_seconds(now);
        for index in 0..self.peers.len() {
            // Only a pin that is driven low selects: one that is let go is high.
            let selected = self.peers[index].select.is_some_and(|pin| self.wire_level(pin) == Some(false));
            let levels = self.peers[index].wires.map(|pin| pin.and_then(|pin| self.wire_level(pin)));
            // Where the part of the chip for this bus is switched off, a program may make
            // the bus by hand: how it has the clock wire and the wire out just now.
            let by_hand = self.peers[index].bus.filter(|_| self.spcr & 0x40 == 0).map(|[clock, out, _]| (self.wire_level(clock) == Some(true), self.wire_level(out) == Some(true)));
            let slot = &mut self.peers[index];
            let clocked = selected && by_hand.is_some_and(|(clock, _)| clock != slot.by_pins.clock());
            if selected == slot.selected && levels == slot.levels && !clocked {
                continue;
            }
            let Ok(mut peer) = slot.peer.lock() else {
                continue;
            };
            for (wire, level) in levels.iter().enumerate() {
                if *level != slot.levels[wire] && slot.wires[wire].is_some() {
                    peer.told(wire as u8, *level, seconds);
                }
            }
            if selected != slot.selected {
                if selected {
                    peer.selected(seconds);
                    if let Some((clock, _)) = by_hand {
                        slot.by_pins.begin(&mut *peer, clock, seconds);
                    }
                } else {
                    peer.released(seconds);
                    slot.by_pins.end();
                }
            } else if let Some((clock, out)) = by_hand.filter(|_| clocked) {
                slot.by_pins.clocked(&mut *peer, clock, out, seconds);
            }
            drop(peer);
            slot.selected = selected;
            slot.levels = levels;
        }
    }

    /// What the pins of a port read, with what answers a bus that is made pin by pin: the
    /// bit a peer on the four-wire bus has on its wire back, and the data wire of the
    /// two-wire bus held low by a display that answers. Only a pin that is an input reads it.
    fn answered(&self, port: usize, seen: u8) -> u8 {
        let mut seen = seen;
        let mut put = |pin: (usize, u8), high: bool| {
            let mask = 1u8 << pin.1;
            if pin.0 == port && self.ddr[port] & mask == 0 {
                seen = if high { seen | mask } else { seen & !mask };
            }
        };
        for slot in &self.peers {
            if let (Some([_, _, back]), Some(level)) = (slot.bus, slot.by_pins.back()) {
                if slot.selected && self.spcr & 0x40 == 0 {
                    put(back, level);
                }
            }
        }
        if self.two_wire.holds() && self.twcr & 0x04 == 0 {
            put(TWO_WIRE_DATA, false);
        }
        seen
    }

    /// The two-wire bus as a program has its two pins just now, told to the displays on
    /// it. A wire is low only where a pin drives it low: let go, or driven high, the
    /// resistors of the bus have it high.
    fn two_wire_by_hand(&mut self, now: u64, displays: &mut [Ssd1306]) {
        let clock = self.wire_level(TWO_WIRE_CLOCK) != Some(false);
        let data = self.wire_level(TWO_WIRE_DATA) != Some(false);
        let seconds = self.peer_seconds(now);
        let mut bus = Displays { displays, to: &mut self.pins_to };
        self.two_wire.wires(&mut bus, clock, data, seconds);
    }

    /// The chip is held in reset: it lets go of every wire, and what is on the bus is
    /// told so.
    pub(crate) fn peers_let_go(&mut self, now: u64) {
        let seconds = self.peer_seconds(now);
        for slot in &mut self.peers {
            if let Ok(mut peer) = slot.peer.lock() {
                for wire in 0..2 {
                    if slot.levels[wire].is_some() && slot.wires[wire].is_some() {
                        peer.told(wire as u8, None, seconds);
                    }
                }
                if slot.selected {
                    peer.released(seconds);
                }
            }
            slot.selected = false;
            slot.levels = [None; 2];
        }
    }

    /// Takes over what is on the bus from the chip as it was before a reset: the reset
    /// lets go of every wire, and what is on the bus is told so.
    pub(crate) fn keep_peers(&mut self, old: &mut Io, now: u64) {
        std::mem::swap(&mut self.peers, &mut old.peers);
        self.quiet = old.quiet;
        self.peer_time = old.peer_time;
        self.peer_hertz = old.peer_hertz;
        // The cycles count from nought again: the moment of the reset is that nought.
        self.peer_time = (old.peer_seconds(now), 0);
        if !self.peers.is_empty() {
            self.peers_see(0);
        }
    }

    /// Whether a pin does something else than when this was last asked. A pin that only
    /// a peer on the bus hangs on does not count: the peer was told of it as it moved.
    fn pins_changed(&mut self) -> bool {
        let mut now = [0u8; 6];
        for port in 0..3 {
            let heard = !self.quiet[port];
            now[2 * port] = self.ddr[port] & heard;
            now[2 * port + 1] = (self.level_out(port) & self.ddr[port] | self.port[port] & !self.ddr[port]) & heard;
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
                    0 => self.answered(port, self.input[port] & !self.ddr[port] | self.level_out(port) & self.ddr[port]),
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
                if !self.peers.is_empty() {
                    self.peers_see(now);
                }
                if port == 1 && self.twcr & 0x04 == 0 && !displays.is_empty() {
                    self.two_wire_by_hand(now, displays);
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
                    self.spsr &= !0x80;
                    self.spi_seen = false;
                    // What is selected on the bus has the byte whole, and gives its own
                    // back whole: it does not wait for the eight beats one by one.
                    self.spi_answer = None;
                    if !self.peers.is_empty() {
                        let seconds = self.peer_seconds(now);
                        for slot in self.peers.iter().filter(|slot| slot.selected && slot.on_own_bus()) {
                            if let Ok(mut peer) = slot.peer.lock() {
                                let back = peer.exchange(value, seconds);
                                self.spi_answer.get_or_insert(back);
                            }
                        }
                    }
                    // A byte that such a peer has taken moves no pin for the circuit: the
                    // sixteen edges of its clock would be sixteen stops for nothing.
                    if self.spi_answer.is_none() {
                        self.spi_mosi = value & 0x80 != 0;
                        self.spi_sck = self.spcr & 0x08 != 0;
                    }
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
            // One that a peer has taken whole is over at a moment that is known.
            let left = (self.spi_start + 8 * self.spi_period.max(2)).saturating_sub(now).clamp(1, u64::from(crate::BATCH)) as u32;
            quiet = quiet.min(if self.spi_answer.is_some() { left } else { crate::BATCH });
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
        let (sck, mosi) = if self.spi_answer.is_some() {
            (self.spi_sck, self.spi_mosi)
        } else if bit < 8 {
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
            self.spdr = self.spi_answer.take().unwrap_or(self.spi_in);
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

    /// What is on the bus in the test: it writes down what it is told, and answers each
    /// byte with the one before it turned over.
    #[derive(Default)]
    struct Witness {
        said: Vec<String>,
    }

    impl SpiPeer for Witness {
        fn selected(&mut self, seconds: f64) {
            self.said.push(format!("selected at {seconds:.6}"));
        }
        fn exchange(&mut self, out: u8, _seconds: f64) -> u8 {
            self.said.push(format!("byte {out:02X}"));
            !out
        }
        fn released(&mut self, _seconds: f64) {
            self.said.push("released".to_owned());
        }
        fn told(&mut self, wire: u8, level: Option<bool>, _seconds: f64) {
            self.said.push(format!("wire {wire} {level:?}"));
        }
    }

    #[test]
    fn what_is_on_the_four_wire_bus_is_selected_given_each_byte_whole_and_answers_in_the_same_beats() {
        use std::sync::{Arc, Mutex};
        let witness = Arc::new(Mutex::new(Witness::default()));
        let mut io = Io::default();
        // Its select wire on pin 10 (B2), another wire on pin 9 (B1).
        io.peers.push(SpiSlot::new(witness.clone(), Some((0, 2)), [Some((0, 1)), None]));
        // Two seconds of the circuit had passed when the chip was at its cycle 1600.
        io.peer_time = (2.0, 1600);
        let said = |witness: &Arc<Mutex<Witness>>| std::mem::take(&mut witness.lock().unwrap().said);
        let data = [0u8; 0x900];
        let mut none: [Ssd1306; 0] = [];
        // As a sketch does it: the select pin high first, then the pins made outputs.
        io.write(0x25, 0x04, 1600, &mut none);
        assert!(said(&witness).is_empty(), "an input drives nothing");
        io.write(0x24, 0x2E, 1616, &mut none);
        assert_eq!(said(&witness), ["wire 0 Some(false)"]);
        // The bus is switched on as a master, at a quarter of the clock.
        io.write(0x4C, 0x50, 1632, &mut none);
        io.write(0x25, 0x00, 3200, &mut none);
        assert_eq!(said(&witness), ["selected at 2.000100"]);
        // A byte goes out. It has it at once and whole; the program has the answer after
        // the eight beats, and not before.
        io.write(0x4E, 0xA5, 3216, &mut none);
        assert_eq!(said(&witness), ["byte A5"]);
        io.tick(16, 3232, &mut none);
        assert_eq!(io.read(0x4D, 3232, &data) & 0x80, 0, "half the byte is still on its way");
        io.tick(16, 3248, &mut none);
        assert_eq!(io.read(0x4D, 3248, &data) & 0x80, 0x80);
        assert_eq!(io.read(0x4E, 3248, &data), 0x5A);
        // A second byte in the same message, then the message is over.
        io.write(0x4E, 0x0F, 3264, &mut none);
        io.tick(32, 3296, &mut none);
        assert_eq!(io.read(0x4D, 3296, &data) & 0x80, 0x80);
        assert_eq!(io.read(0x4E, 3296, &data), 0xF0);
        io.write(0x25, 0x04, 3312, &mut none);
        assert_eq!(said(&witness), ["byte 0F", "released"]);
        // A byte that is sent while nothing is selected is nobody's: what comes back is
        // what the data-in pin saw, which is nothing.
        io.write(0x4E, 0x77, 3328, &mut none);
        io.tick(32, 3360, &mut none);
        assert_eq!(io.read(0x4E, 3360, &data), 0x00);
        assert!(said(&witness).is_empty());
        // The other wire, and a chip that is held in reset: it lets go of everything.
        io.write(0x25, 0x02, 3376, &mut none);
        assert_eq!(said(&witness), ["wire 0 Some(true)", "selected at 2.000111"]);
        io.peers_let_go(3392);
        assert_eq!(said(&witness), ["wire 0 None", "released"]);
        // After the reset the wires are as a new chip has them, and the peer is still there.
        let mut fresh = Io::default();
        fresh.keep_peers(&mut io, 4800);
        assert_eq!(fresh.peers.len(), 1);
        assert!((fresh.peer_time.0 - 2.0002).abs() < 1e-9 && fresh.peer_time.1 == 0);
        assert!(said(&witness).is_empty());
    }

    /// What is on a four-wire bus and gives back bytes it was handed before, so that it can
    /// say beforehand what it will give.
    #[derive(Default)]
    struct Fixed {
        gives: std::collections::VecDeque<u8>,
        took: Vec<u8>,
    }

    impl SpiPeer for Fixed {
        fn selected(&mut self, _seconds: f64) {}
        fn exchange(&mut self, out: u8, _seconds: f64) -> u8 {
            self.took.push(out);
            self.gives.pop_front().unwrap_or(0)
        }
        fn released(&mut self, _seconds: f64) {}
        fn offers(&mut self, _seconds: f64) -> u8 {
            self.gives.front().copied().unwrap_or(0)
        }
    }

    /// A program that makes the four-wire bus by hand, on pins that are not those of the
    /// chip's own bus: select on pin 7, the clock on 4, data out on 5 and data in on 6.
    /// The peer has each byte whole, and its answer is read off pin 6 a bit at a time.
    #[test]
    fn a_four_wire_bus_made_pin_by_pin_reaches_the_peer_and_reads_its_answer() {
        use std::sync::{Arc, Mutex};
        let peer = Arc::new(Mutex::new(Fixed { gives: [0x0E, 0xC3, 0x5A].into(), ..Fixed::default() }));
        let mut io = Io::default();
        io.peers.push(SpiSlot::new(peer.clone(), Some((2, 7)), [None, None]).on_pins((2, 4), (2, 5), (2, 6)));
        let data = [0u8; 0x900];
        let mut none: [Ssd1306; 0] = [];
        let mut now = 100;
        // PORTD is 0x2B, DDRD 0x2A and PIND 0x29. Select high, then pins 7, 5 and 4 out.
        io.write(0x2B, 0x80, now, &mut none);
        io.write(0x2A, 0xB0, now, &mut none);
        // Nothing is selected: a clock means nothing, and pin 6 reads what the circuit has on it.
        io.write(0x2B, 0x90, now, &mut none);
        io.write(0x2B, 0x80, now, &mut none);
        assert!(peer.lock().unwrap().took.is_empty());
        assert_eq!(io.read(0x29, now, &data) & 0x40, 0);
        // The select wire goes low: from here the peer listens.
        io.write(0x2B, 0x00, 116, &mut none);
        let mut by_hand = |io: &mut Io, out: u8| {
            let mut read = 0u8;
            for bit in (0..8).rev() {
                now += 16;
                let level = (out >> bit & 1) << 5;
                io.write(0x2B, level, now, &mut none);
                io.write(0x2B, level | 0x10, now, &mut none);
                read = read << 1 | (io.read(0x29, now, &data) >> 6 & 1);
                io.write(0x2B, level, now, &mut none);
            }
            read
        };
        assert_eq!(by_hand(&mut io, 0x07), 0x0E);
        assert_eq!(by_hand(&mut io, 0xFF), 0xC3);
        assert_eq!(peer.lock().unwrap().took, [0x07, 0xFF]);
        // Let go, pin 6 reads the circuit again; and with the chip's own bus switched on
        // the pins are that bus's, and a program that moves them by hand moves nothing.
        io.write(0x2B, 0x80, 2000, &mut none);
        assert_eq!(io.read(0x29, 2000, &data) & 0x40, 0);
        io.write(0x4C, 0x50, 2016, &mut none);
        io.write(0x2B, 0x00, 2032, &mut none);
        for _ in 0..8 {
            io.write(0x2B, 0x30, 2048, &mut none);
            io.write(0x2B, 0x20, 2048, &mut none);
        }
        assert_eq!(peer.lock().unwrap().took, [0x07, 0xFF]);
    }

    /// A program that makes the two-wire bus by hand on A5 and A4, as open drains: a pin
    /// is made an output to pull its wire low and an input to let it go. A display at its
    /// address answers, takes what is written, and is read; another address is not answered.
    #[test]
    fn a_two_wire_bus_made_pin_by_pin_reaches_a_display() {
        let mut io = Io::default();
        let mut displays = [Ssd1306::new(0x3C)];
        displays[0].powered = true;
        let data = [0u8; 0x900];
        // The resistors of the bus hold both wires high.
        io.set_input(1, 4, true);
        io.set_input(1, 5, true);
        io.write(0x28, 0x00, 0, &mut displays);
        // DDRC is 0x27 and PINC 0x26: A5 is bit 5, A4 bit 4.
        fn set(io: &mut Io, displays: &mut [Ssd1306], clock: bool, wire: bool) {
            io.write(0x27, u8::from(!clock) << 5 | u8::from(!wire) << 4, 0, displays);
        }
        fn start(io: &mut Io, displays: &mut [Ssd1306]) {
            set(io, displays, true, true);
            set(io, displays, true, false);
            set(io, displays, false, false);
        }
        fn stop(io: &mut Io, displays: &mut [Ssd1306]) {
            set(io, displays, false, false);
            set(io, displays, true, false);
            set(io, displays, true, true);
        }
        fn write(io: &mut Io, displays: &mut [Ssd1306], data: &[u8], byte: u8) -> bool {
            for bit in (0..8).rev() {
                let level = byte >> bit & 1 != 0;
                set(io, displays, false, level);
                set(io, displays, true, level);
                set(io, displays, false, level);
            }
            set(io, displays, false, true);
            set(io, displays, true, true);
            let answered = io.read(0x26, 0, data) & 0x10 == 0;
            set(io, displays, false, true);
            answered
        }
        fn read(io: &mut Io, displays: &mut [Ssd1306], data: &[u8]) -> u8 {
            let mut byte = 0u8;
            for _ in 0..8 {
                set(io, displays, false, true);
                set(io, displays, true, true);
                byte = byte << 1 | (io.read(0x26, 0, data) >> 4 & 1);
                set(io, displays, false, true);
            }
            // And no more is asked for: the wire is left high for the ninth beat.
            set(io, displays, true, true);
            set(io, displays, false, true);
            byte
        }
        assert!(!displays[0].on);
        start(&mut io, &mut displays);
        assert!(write(&mut io, &mut displays, &data, 0x3C << 1), "the display did not answer to its address");
        // Commands follow, and the one that lights it.
        assert!(write(&mut io, &mut displays, &data, 0x00) && write(&mut io, &mut displays, &data, 0xAF));
        stop(&mut io, &mut displays);
        assert!(displays[0].on, "it was told to light, and did not");
        // Asked about itself, it says that it is on: nought in the bit that says off.
        start(&mut io, &mut displays);
        assert!(write(&mut io, &mut displays, &data, 0x3C << 1 | 1));
        assert_eq!(read(&mut io, &mut displays, &data) & 0x40, 0x00);
        stop(&mut io, &mut displays);
        // Nobody has the address 0x50.
        start(&mut io, &mut displays);
        assert!(!write(&mut io, &mut displays, &data, 0x50 << 1));
        stop(&mut io, &mut displays);
        // With the chip's own two-wire bus switched on, the pins are that bus's.
        displays[0].reset();
        io.write(0xBC, 0x04, 0, &mut displays);
        start(&mut io, &mut displays);
        assert!(!write(&mut io, &mut displays, &data, 0x3C << 1));
        stop(&mut io, &mut displays);
        assert!(!displays[0].on);
    }

    /// A pin with nothing on it but the select wire of a peer: the peer hears each time it
    /// moves, and the circuit is not asked to look. Any other pin still asks.
    #[test]
    fn a_pin_that_only_a_peer_hangs_on_is_told_of_and_stops_nothing() {
        use std::sync::{Arc, Mutex};
        let witness = Arc::new(Mutex::new(Witness::default()));
        let mut none: [Ssd1306; 0] = [];
        let moves = |quiet: [u8; 3], witness: &Arc<Mutex<Witness>>, none: &mut [Ssd1306]| {
            let mut io = Io::default();
            io.peers.push(SpiSlot::new(witness.clone(), Some((0, 2)), [None, None]));
            io.quiet = quiet;
            // Pin 10 (B2) and pin 8 (B0) are made outputs, with pin 10 high.
            io.write(0x25, 0x04, 16, none);
            io.write(0x24, 0x05, 32, none);
            let select = [io.write(0x25, 0x00, 48, none), io.write(0x25, 0x04, 64, none)];
            let other = io.write(0x25, 0x05, 80, none);
            // It stays so through a reset.
            let mut fresh = Io::default();
            fresh.keep_peers(&mut io, 96);
            (select, other, fresh.quiet)
        };
        assert_eq!(moves([0; 3], &witness, &mut none), ([true, true], true, [0; 3]));
        assert_eq!(std::mem::take(&mut witness.lock().unwrap().said), ["selected at 0.000003", "released"]);
        assert_eq!(moves([0x04, 0, 0], &witness, &mut none), ([false, false], true, [0x04, 0, 0]));
        assert_eq!(std::mem::take(&mut witness.lock().unwrap().said), ["selected at 0.000003", "released"]);
    }
}
