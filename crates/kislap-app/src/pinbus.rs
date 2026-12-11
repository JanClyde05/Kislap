//! The two-wire bus made pin by pin, for what takes a whole message at a time.
//!
//! A sketch can make this bus by hand: it pulls the two wires low and lets them go, bit by
//! bit. [`kislap_avr::TwoWireByPins`] reads that as addresses and bytes. The sensors and
//! displays a board of the ESP32 family speaks to take a message whole, though: what is
//! written, and how many bytes are read back. This stands between the two. It gathers the
//! bytes of a message as they come and hands them over when the message ends or turns
//! round, and asks for the bytes that are read one at a time: a part that is read goes on
//! from where it was read last, as the real ones do.

use kislap_avr::{TwoWireByPins, TwoWirePeer};
use kislap_esp::BusError;

/// One message to a part: its address, what is written, and how many bytes are read
/// back. Nothing when the part is not at that address, or has no supply.
pub type Message<'a> = dyn FnMut(u8, &[u8], usize) -> Option<Result<Vec<u8>, BusError>> + 'a;

/// The end of a part on a bus that is made pin by pin.
pub struct TwoWireEnd {
    bus: TwoWireByPins,
    /// The two wires as the master last had them: high unless it holds them low.
    clock: bool,
    data: bool,
    /// The address that was answered, and what has been written since.
    to: Option<u8>,
    written: Vec<u8>,
}

impl Default for TwoWireEnd {
    fn default() -> Self {
        Self {
            bus: TwoWireByPins::default(),
            clock: true,
            data: true,
            to: None,
            written: Vec::new(),
        }
    }
}

impl TwoWireEnd {
    /// The master has one of the two wires another way: each is high unless it holds it
    /// low, and `None` is the wire that was not moved.
    pub fn told(&mut self, clock: Option<bool>, data: Option<bool>, seconds: f64, message: &mut Message) {
        self.clock = clock.unwrap_or(self.clock);
        self.data = data.unwrap_or(self.data);
        let mut part = Part {
            message,
            to: &mut self.to,
            written: &mut self.written,
        };
        self.bus.wires(&mut part, self.clock, self.data, seconds);
    }

    /// Whether the part holds the data wire low just now.
    pub fn holds(&self) -> bool {
        self.bus.holds()
    }
}

/// A part that takes whole messages, as the bus speaks to it a byte at a time.
struct Part<'a, 'b> {
    message: &'a mut Message<'b>,
    to: &'a mut Option<u8>,
    written: &'a mut Vec<u8>,
}

impl Part<'_, '_> {
    /// What has been written goes to the part, as one message.
    fn hand_over(&mut self) {
        if let Some(address) = *self.to {
            if !self.written.is_empty() {
                (self.message)(address, self.written, 0);
                self.written.clear();
            }
        }
    }
}

impl TwoWirePeer for Part<'_, '_> {
    fn begin(&mut self, address: u8, _read: bool, _seconds: f64) -> bool {
        // A message that begins again without a stop: what was written so far is one
        // message, as where to read from is before it is read.
        self.hand_over();
        // Whether the part is there is asked with a message that has nothing in it.
        let answers = (self.message)(address, &[], 0).is_some_and(|answer| answer.is_ok());
        *self.to = answers.then_some(address);
        answers
    }

    fn write(&mut self, byte: u8, _seconds: f64) -> bool {
        if self.to.is_some() {
            self.written.push(byte);
        }
        self.to.is_some()
    }

    fn read(&mut self, _seconds: f64) -> u8 {
        let read = self.to.and_then(|address| (self.message)(address, &[], 1));
        read.and_then(|answer| answer.ok()).and_then(|bytes| bytes.first().copied()).unwrap_or(0xFF)
    }

    fn end(&mut self, _seconds: f64) {
        self.hand_over();
        *self.to = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A part with registers, as a motion sensor has them: the first byte written is where
    /// to go on from, and reading goes on from there.
    #[derive(Default)]
    struct Registers {
        at: u8,
        said: Vec<String>,
    }

    impl Registers {
        fn message(&mut self, address: u8, write: &[u8], read: usize) -> Option<Result<Vec<u8>, BusError>> {
            if address != 0x68 {
                return None;
            }
            if !write.is_empty() || read > 0 {
                self.said.push(format!("write {write:02X?}, read {read}"));
            }
            if let Some(first) = write.first() {
                self.at = *first;
            }
            let mut back = Vec::new();
            for _ in 0..read {
                back.push(self.at.wrapping_mul(3));
                self.at += 1;
            }
            Some(Ok(back))
        }
    }

    /// A master that makes the bus by hand, one wire at a time, as a sketch does.
    struct Master {
        end: TwoWireEnd,
        part: Registers,
        data: bool,
    }

    impl Master {
        fn wire(&mut self, clock: Option<bool>, data: Option<bool>) {
            self.data = data.unwrap_or(self.data);
            let part = &mut self.part;
            self.end.told(clock, data, 0.0, &mut |address, write, read| part.message(address, write, read));
        }
        fn start(&mut self) {
            self.wire(None, Some(true));
            self.wire(Some(true), None);
            self.wire(None, Some(false));
            self.wire(Some(false), None);
        }
        fn stop(&mut self) {
            self.wire(None, Some(false));
            self.wire(Some(true), None);
            self.wire(None, Some(true));
        }
        fn write(&mut self, byte: u8) -> bool {
            for bit in (0..8).rev() {
                self.wire(None, Some(byte >> bit & 1 != 0));
                self.wire(Some(true), None);
                self.wire(Some(false), None);
            }
            self.wire(None, Some(true));
            self.wire(Some(true), None);
            let answered = self.end.holds();
            self.wire(Some(false), None);
            answered
        }
        fn read(&mut self, another: bool) -> u8 {
            let mut byte = 0u8;
            for _ in 0..8 {
                self.wire(Some(true), None);
                byte = byte << 1 | u8::from(self.data && !self.end.holds());
                self.wire(Some(false), None);
            }
            self.wire(None, Some(!another));
            self.wire(Some(true), None);
            self.wire(Some(false), None);
            self.wire(None, Some(true));
            byte
        }
    }

    #[test]
    fn a_part_that_takes_whole_messages_is_spoken_to_pin_by_pin() {
        let mut master = Master { end: TwoWireEnd::default(), part: Registers::default(), data: true };
        // Where to read from is written, the message turns round, and two bytes are read.
        master.start();
        assert!(master.write(0x68 << 1));
        assert!(master.write(0x75));
        master.start();
        assert!(master.write(0x68 << 1 | 1));
        assert_eq!(master.read(true), 0x75u8.wrapping_mul(3));
        assert_eq!(master.read(false), 0x76u8.wrapping_mul(3));
        master.stop();
        // A register is written: where, and what, as one message at its stop.
        master.start();
        assert!(master.write(0x68 << 1) && master.write(0x6B) && master.write(0x00));
        assert!(master.part.said.len() == 3, "it was handed over before the stop: {:?}", master.part.said);
        master.stop();
        // And nothing is at another address.
        master.start();
        assert!(!master.write(0x3C << 1));
        master.stop();
        assert_eq!(
            master.part.said,
            ["write [75], read 0", "write [], read 1", "write [], read 1", "write [6B, 00], read 0"],
            "what the part was asked, message by message"
        );
    }
}
