//! A bus that a program makes pin by pin: the wires as it moves them, read as the bytes
//! they mean.
//!
//! A chip has a part of itself for each bus, and a library speaks through that part. A
//! program can also do it by hand: it puts a bit on one pin, raises the clock on another,
//! and reads a third. What hangs on those wires cannot tell the one from the other, and
//! neither can these two: each is told of the wires as they move, gives what is on the
//! bus its bytes whole, and says what that puts on the wire back.

use crate::io::SpiPeer;

/// The four-wire bus read off its wires. The clock rests low, a bit is taken as it rises
/// and the next is put out as it falls, the high bit first: the way the radios here
/// speak, which their sheets call mode 0.
#[derive(Clone, Copy, Debug, Default)]
pub struct SpiByPins {
    live: bool,
    clock: bool,
    /// The bits of the byte on its way in, and how many of them there are.
    taken: u8,
    count: u8,
    /// The byte on its way out, and what of it stands on the wire back just now.
    gives: u8,
    back: bool,
}

impl SpiByPins {
    /// The peer has been selected, with the clock wire at this level.
    pub fn begin(&mut self, peer: &mut dyn SpiPeer, clock: bool, seconds: f64) {
        let gives = peer.offers(seconds);
        *self = Self {
            live: true,
            clock,
            taken: 0,
            count: 0,
            gives,
            back: gives & 0x80 != 0,
        };
    }

    /// The peer has been let go: a byte that was not whole is dropped.
    pub fn end(&mut self) {
        self.live = false;
    }

    /// Where the clock wire was when this was last told of it.
    pub fn clock(&self) -> bool {
        self.clock
    }

    /// The clock wire is at this level, and the wire out at that.
    pub fn clocked(&mut self, peer: &mut dyn SpiPeer, clock: bool, data: bool, seconds: f64) {
        if !self.live || clock == self.clock {
            return;
        }
        self.clock = clock;
        if clock {
            self.taken = self.taken << 1 | u8::from(data);
            self.count += 1;
            if self.count == 8 {
                peer.exchange(self.taken, seconds);
                self.taken = 0;
                self.count = 0;
                self.gives = peer.offers(seconds);
            }
        } else {
            self.back = self.gives << self.count & 0x80 != 0;
        }
    }

    /// What stands on the wire back, while the peer is selected.
    pub fn back(&self) -> Option<bool> {
        self.live.then_some(self.back)
    }
}

/// What is on a two-wire bus, a byte at a time.
pub trait TwoWirePeer {
    /// A message begins, for this address, to be read from or written to. Whether
    /// something answers to it.
    fn begin(&mut self, address: u8, read: bool, seconds: f64) -> bool;
    /// A byte is written. Whether it is taken.
    fn write(&mut self, byte: u8, seconds: f64) -> bool;
    /// A byte is read.
    fn read(&mut self, seconds: f64) -> u8;
    /// The message is over.
    fn end(&mut self, seconds: f64);
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Turn {
    /// Nobody speaks.
    #[default]
    Idle,
    /// The address is on its way.
    Address,
    /// Bytes are written to what answered.
    Write,
    /// Bytes are read from it.
    Read,
    /// Nothing answered, or the master has had enough: until the bus is let go or begun again.
    Over,
}

/// The two-wire bus read off its wires. A start is the data wire falling while the clock
/// is high and a stop is its rising; between them every bit is taken as the clock rises,
/// the ninth of each byte is the answer of the other side, and whoever answers holds the
/// data wire low for it. A wire is high when nobody holds it low.
#[derive(Clone, Copy, Debug)]
pub struct TwoWireByPins {
    clock: bool,
    data: bool,
    turn: Turn,
    /// How many times the clock has risen in this byte, and the byte.
    count: u8,
    byte: u8,
    /// Whether what is on the bus answers the byte that has just come, whether it is
    /// then read from, and whether the master asked for another byte.
    answers: bool,
    reads: bool,
    more: bool,
    /// Whether what is on the bus holds the data wire low just now.
    holds: bool,
}

impl Default for TwoWireByPins {
    fn default() -> Self {
        Self {
            clock: true,
            data: true,
            turn: Turn::Idle,
            count: 0,
            byte: 0,
            answers: false,
            reads: false,
            more: false,
            holds: false,
        }
    }
}

impl TwoWireByPins {
    /// Whether what is on the bus holds the data wire low just now: its answer, or a
    /// nought of a byte that is read from it.
    pub fn holds(&self) -> bool {
        self.holds
    }

    /// Whether a message is on its way.
    pub fn busy(&self) -> bool {
        self.turn != Turn::Idle
    }

    /// The master has its two wires so: each high unless it holds it low.
    pub fn wires(&mut self, peer: &mut dyn TwoWirePeer, clock: bool, data: bool, seconds: f64) {
        let (was_clock, was_data) = (self.clock, self.data);
        self.clock = clock;
        self.data = data;
        if was_clock && clock {
            if was_data && !data {
                // A start, or a start again in the middle of a message.
                self.turn = Turn::Address;
                self.count = 0;
                self.byte = 0;
                self.holds = false;
            } else if !was_data && data {
                if self.turn != Turn::Idle {
                    peer.end(seconds);
                }
                self.turn = Turn::Idle;
                self.holds = false;
            }
            return;
        }
        if clock && !was_clock {
            match self.turn {
                Turn::Address | Turn::Write => {
                    if self.count < 8 {
                        self.byte = self.byte << 1 | u8::from(data);
                    }
                    self.count += 1;
                    if self.count == 8 {
                        if self.turn == Turn::Address {
                            self.reads = self.byte & 1 != 0;
                            self.answers = peer.begin(self.byte >> 1, self.reads, seconds);
                        } else {
                            self.answers = peer.write(self.byte, seconds);
                        }
                    }
                }
                Turn::Read => {
                    self.count += 1;
                    if self.count == 9 {
                        // The master answers a byte it has read: low asks for another.
                        self.more = !data;
                    }
                }
                Turn::Idle | Turn::Over => {}
            }
        } else if !clock && was_clock {
            match self.turn {
                Turn::Address | Turn::Write if self.count == 8 => self.holds = self.answers,
                Turn::Address | Turn::Write if self.count == 9 => {
                    self.count = 0;
                    self.byte = 0;
                    self.holds = false;
                    if !self.answers {
                        self.turn = Turn::Over;
                    } else if self.turn == Turn::Address && self.reads {
                        self.turn = Turn::Read;
                        self.byte = peer.read(seconds);
                        self.holds = self.byte & 0x80 == 0;
                    } else {
                        self.turn = Turn::Write;
                    }
                }
                Turn::Read if self.count < 8 => self.holds = self.byte << self.count & 0x80 == 0,
                Turn::Read if self.count == 8 => self.holds = false,
                Turn::Read => {
                    self.count = 0;
                    if self.more {
                        self.byte = peer.read(seconds);
                        self.holds = self.byte & 0x80 == 0;
                    } else {
                        self.turn = Turn::Over;
                        self.holds = false;
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is on a four-wire bus, for a test: it says what it was given, and gives back
    /// bytes it was handed before.
    #[derive(Default)]
    struct Answers {
        gives: std::collections::VecDeque<u8>,
        took: Vec<u8>,
    }

    impl SpiPeer for Answers {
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

    /// A byte by hand, as a sketch does it: the bit out, the clock up, the wire back
    /// read, the clock down. What was read.
    fn by_hand(bus: &mut SpiByPins, peer: &mut Answers, out: u8) -> u8 {
        let mut read = 0u8;
        for bit in (0..8).rev() {
            let data = out >> bit & 1 != 0;
            bus.clocked(peer, false, data, 0.0);
            bus.clocked(peer, true, data, 0.0);
            read = read << 1 | u8::from(bus.back() == Some(true));
            bus.clocked(peer, false, data, 0.0);
        }
        read
    }

    #[test]
    fn a_byte_made_pin_by_pin_is_the_byte_and_its_answer_comes_bit_by_bit() {
        let mut peer = Answers { gives: [0x0E, 0xA5, 0x3C].into(), ..Answers::default() };
        let mut bus = SpiByPins::default();
        // Not selected, the wires mean nothing to it and it puts nothing on the wire back.
        bus.clocked(&mut peer, true, true, 0.0);
        bus.clocked(&mut peer, false, true, 0.0);
        assert!(peer.took.is_empty() && bus.back().is_none());
        bus.begin(&mut peer, false, 0.0);
        // Selected, the first bit of its answer stands there before the clock has moved.
        assert_eq!(bus.back(), Some(false));
        assert_eq!(by_hand(&mut bus, &mut peer, 0x07), 0x0E);
        assert_eq!(by_hand(&mut bus, &mut peer, 0xFF), 0xA5);
        assert_eq!(by_hand(&mut bus, &mut peer, 0x81), 0x3C);
        assert_eq!(peer.took, [0x07, 0xFF, 0x81]);
        // Let go in the middle of a byte, the bits that came are dropped.
        for _ in 0..3 {
            bus.clocked(&mut peer, true, true, 0.0);
            bus.clocked(&mut peer, false, true, 0.0);
        }
        bus.end();
        assert_eq!(bus.back(), None);
        peer.gives = [0x55].into();
        bus.begin(&mut peer, false, 0.0);
        assert_eq!(by_hand(&mut bus, &mut peer, 0x20), 0x55);
        assert_eq!(peer.took, [0x07, 0xFF, 0x81, 0x20]);
    }

    /// What is on a two-wire bus, for a test: one address, and it says what it was asked.
    #[derive(Default)]
    struct Listens {
        gives: std::collections::VecDeque<u8>,
        said: Vec<String>,
    }

    impl TwoWirePeer for Listens {
        fn begin(&mut self, address: u8, read: bool, _seconds: f64) -> bool {
            self.said.push(format!("begin {address:02X} {}", if read { "read" } else { "write" }));
            address == 0x3C
        }
        fn write(&mut self, byte: u8, _seconds: f64) -> bool {
            self.said.push(format!("write {byte:02X}"));
            true
        }
        fn read(&mut self, _seconds: f64) -> u8 {
            self.said.push("read".to_owned());
            self.gives.pop_front().unwrap_or(0xFF)
        }
        fn end(&mut self, _seconds: f64) {
            self.said.push("end".to_owned());
        }
    }

    /// A master that makes the bus by hand. Its two wires are high unless it holds them
    /// low, and what it reads on the data wire is low when either side holds it.
    struct Master {
        bus: TwoWireByPins,
        peer: Listens,
        clock: bool,
        data: bool,
    }

    impl Master {
        fn new(gives: &[u8]) -> Self {
            Self {
                bus: TwoWireByPins::default(),
                peer: Listens { gives: gives.iter().copied().collect(), ..Listens::default() },
                clock: true,
                data: true,
            }
        }
        fn set(&mut self, clock: bool, data: bool) {
            (self.clock, self.data) = (clock, data);
            self.bus.wires(&mut self.peer, clock, data, 0.0);
        }
        fn seen(&self) -> bool {
            self.data && !self.bus.holds()
        }
        fn start(&mut self) {
            self.set(self.clock, true);
            self.set(true, true);
            self.set(true, false);
            self.set(false, false);
        }
        fn stop(&mut self) {
            self.set(false, false);
            self.set(true, false);
            self.set(true, true);
        }
        /// Writes a byte, and says whether it was answered.
        fn write(&mut self, byte: u8) -> bool {
            for bit in (0..8).rev() {
                let data = byte >> bit & 1 != 0;
                self.set(false, data);
                self.set(true, data);
                self.set(false, data);
            }
            self.set(false, true);
            self.set(true, true);
            let answered = !self.seen();
            self.set(false, true);
            answered
        }
        /// Reads a byte, and answers it: low for another, high for no more.
        fn read(&mut self, another: bool) -> u8 {
            let mut byte = 0u8;
            for _ in 0..8 {
                self.set(false, true);
                self.set(true, true);
                byte = byte << 1 | u8::from(self.seen());
                self.set(false, true);
            }
            self.set(false, !another);
            self.set(true, !another);
            self.set(false, !another);
            self.set(false, true);
            byte
        }
    }

    #[test]
    fn a_message_made_pin_by_pin_is_written_answered_and_ended() {
        let mut master = Master::new(&[]);
        assert!(!master.bus.busy());
        master.start();
        assert!(master.write(0x3C << 1), "nothing answered to its address");
        assert!(master.write(0x00) && master.write(0xAF));
        // Between two bytes nothing holds the wire.
        assert!(master.seen());
        master.stop();
        assert_eq!(master.peer.said, ["begin 3C write", "write 00", "write AF", "end"]);
        assert!(!master.bus.busy() && !master.bus.holds());
    }

    #[test]
    fn an_address_that_nothing_has_is_not_answered() {
        let mut master = Master::new(&[]);
        master.start();
        assert!(!master.write(0x50 << 1));
        // What is written after that goes to nobody, and nobody answers it.
        assert!(!master.write(0x12));
        master.stop();
        assert_eq!(master.peer.said, ["begin 50 write", "end"]);
    }

    #[test]
    fn bytes_are_read_pin_by_pin_until_the_master_has_enough() {
        let mut master = Master::new(&[0x12, 0x80, 0x01]);
        // Where to read from is written first, and the message begins again without a stop.
        master.start();
        assert!(master.write(0x3C << 1) && master.write(0x75));
        master.start();
        assert!(master.write(0x3C << 1 | 1));
        assert_eq!(master.read(true), 0x12);
        assert_eq!(master.read(true), 0x80);
        assert_eq!(master.read(false), 0x01);
        // It was told that was the last: it lets the wire go, and a stop can be made.
        assert!(master.seen());
        master.stop();
        assert_eq!(master.peer.said, ["begin 3C write", "write 75", "begin 3C read", "read", "read", "read", "end"]);
    }
}
