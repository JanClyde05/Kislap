//! The computer's side of programming a chip through an Arduino that runs the ArduinoISP
//! sketch: what the Arduino IDE's `avrdude` says over the serial port, and what it expects
//! to hear back. The protocol is STK500, version 1, at 19 200 bits a second.
//!
//! Nothing here touches the chip that is programmed. Bytes go to the Arduino; the Arduino's
//! own program turns them into the clock and data of the serial programming of the target,
//! and what the target answers comes back the same way.

use std::collections::VecDeque;

const EOP: u8 = 0x20;
const INSYNC: u8 = 0x14;
const OK: u8 = 0x10;

/// What `avrdude` must know about the chip it programs.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub name: &'static str,
    /// As `avrdude` abbreviates it.
    pub short: &'static str,
    pub signature: [u8; 3],
    pub page_bytes: usize,
    pub flash_bytes: usize,
    pub eeprom_bytes: usize,
}

pub const TINY85: Target = Target {
    name: "ATtiny85",
    short: "t85",
    signature: [0x1E, 0x93, 0x0B],
    page_bytes: 64,
    flash_bytes: 8192,
    eeprom_bytes: 512,
};

/// What is to be done.
#[derive(Clone, Debug)]
pub enum Job {
    /// Write a program: its bytes from the first of the program memory on.
    Program(Vec<u8>),
    /// Set the fuses, low, high and extended, as "Burn Bootloader" does for a chip that has
    /// no boot loader: it is how a new chip is told which clock to run from.
    Fuses([u8; 3]),
}

enum Step {
    /// Is anyone there?
    Sync(u8),
    /// A command that is answered with nothing more than "done".
    Plain(Vec<u8>),
    /// A command that is answered with one byte, and what the byte is.
    Value(Vec<u8>, Value),
    /// Read some of the program memory, and compare it with what should be there.
    Verify(Vec<u8>, usize, usize),
    /// Let some time pass.
    Wait(f64),
    /// Forget whatever has arrived that nobody asked for.
    Drain,
    Say(String),
    /// A step of the bar that shows how far it is.
    Bar(&'static str),
    Finish,
}

#[derive(Clone, Copy)]
enum Value {
    Ignore,
    Signature(usize),
    /// A fuse that was written, read back: which, and what it must be.
    Fuse(&'static str, u8),
}

/// One conversation with the programmer, from "is anyone there" to "thank you".
pub struct Host {
    target: Target,
    job: Job,
    steps: VecDeque<Step>,
    /// What has been sent and is waiting for its answer, when it was sent, and how many
    /// bytes the answer has between its first and its last.
    waiting: Option<(Step, f64, usize)>,
    wait_until: f64,
    inbox: Vec<u8>,
    signature: [u8; 3],
    total: usize,
    /// What `avrdude` prints, line by line.
    pub log: String,
    /// What is being done now, in a word or two, and how far along it is, 0 to 1.
    pub phase: &'static str,
    pub progress: f32,
    /// Over: whether it went well.
    pub done: Option<bool>,
    /// The programmer has been told to take hold of the chip, and not yet to let it go.
    entered: bool,
    failed: bool,
}

impl Host {
    pub fn new(target: Target, job: Job) -> Self {
        let mut host = Self {
            target,
            job,
            steps: VecDeque::new(),
            waiting: None,
            wait_until: 0.0,
            inbox: Vec::new(),
            signature: [0; 3],
            total: 1,
            log: String::new(),
            phase: "Looking for the programmer",
            progress: 0.0,
            done: None,
            entered: false,
            failed: false,
        };
        host.say(format!(
            "avrdude: Version 6.3\n         Using Programmer : stk500v1 (Arduino as ISP)\n         Baud Rate        : 19200\n         AVR Part         : {}",
            target.name
        ));
        // A board that has only just started may answer the first call late, and twice:
        // call, let it settle, forget what came, and call once more.
        host.steps.push_back(Step::Sync(1));
        host.steps.push_back(Step::Wait(0.05));
        host.steps.push_back(Step::Drain);
        host.steps.push_back(Step::Sync(1));
        host.plan_start();
        host.total = host.steps.len();
        host
    }

    /// The board was reset as the port was opened, so its boot loader answers instead of the
    /// sketch on it: what happens without the capacitor on its reset pin.
    pub fn answered_by_the_boot_loader(target: Target) -> Self {
        let mut host = Self::new(target, Job::Fuses([0; 3]));
        host.steps.clear();
        host.say("avrdude: AVR device initialized and ready to accept instructions".to_owned());
        host.say("avrdude: Device signature = 0x1e950f (probably m328p)".to_owned());
        host.say(format!(
            "avrdude: Expected signature for {} is {:02X} {:02X} {:02X}\n         Double check chip, or use -F to override this check.",
            target.name, target.signature[0], target.signature[1], target.signature[2]
        ));
        host.say("avrdude done.  Thank you.".to_owned());
        host.say(
            "\nThe board itself answered, not the sketch on it: opening the port reset the board, and for a moment its boot loader was listening. A capacitor of 10 µF from its RST pin to ground keeps it from being reset."
                .to_owned(),
        );
        host.phase = "The board answered for itself";
        host.done = Some(false);
        host
    }

    fn say(&mut self, line: String) {
        self.log.push_str(&line);
        self.log.push('\n');
    }

    /// One of the four-byte instructions of serial programming, passed on as it is.
    fn universal(bytes: [u8; 4]) -> Vec<u8> {
        vec![0x56, bytes[0], bytes[1], bytes[2], bytes[3], EOP]
    }

    /// Everything up to the reading of the signature. What follows is planned once the
    /// signature is known to be the right one.
    fn plan_start(&mut self) {
        let target = self.target;
        for parameter in [0x80, 0x81, 0x82] {
            self.steps.push_back(Step::Value(vec![0x41, parameter, EOP], Value::Ignore));
        }
        let mut device = vec![
            0x42,
            0x14,
            0,
            0,
            1,
            1,
            1,
            1,
            3,
            0xFF,
            0xFF,
            0xFF,
            0xFF,
            (target.page_bytes >> 8) as u8,
            target.page_bytes as u8,
            (target.eeprom_bytes >> 8) as u8,
            target.eeprom_bytes as u8,
        ];
        device.extend_from_slice(&(target.flash_bytes as u32).to_be_bytes());
        device.push(EOP);
        self.steps.push_back(Step::Plain(device));
        self.steps.push_back(Step::Plain(vec![0x45, 5, 4, 0xD7, 0xC2, 0, EOP]));
        self.steps.push_back(Step::Bar("Asking the chip who it is"));
        self.steps.push_back(Step::Plain(vec![0x50, EOP]));
        self.steps.push_back(Step::Say("avrdude: AVR device initialized and ready to accept instructions".to_owned()));
        for index in 0..3 {
            self.steps.push_back(Step::Value(Self::universal([0x30, 0x00, index as u8, 0x00]), Value::Signature(index)));
        }
    }

    /// The signature is right: now the work itself.
    fn plan_work(&mut self) {
        let page = self.target.page_bytes;
        self.steps.push_back(Step::Say("avrdude: erasing chip".to_owned()));
        self.steps.push_back(Step::Bar("Erasing"));
        self.steps.push_back(Step::Value(Self::universal([0xAC, 0x80, 0x00, 0x00]), Value::Ignore));
        self.steps.push_back(Step::Wait(0.02));
        match self.job.clone() {
            Job::Program(image) => {
                let pages: Vec<(usize, Vec<u8>)> = image
                    .chunks(page)
                    .enumerate()
                    .filter(|(_, chunk)| chunk.iter().any(|byte| *byte != 0xFF))
                    .map(|(index, chunk)| {
                        let mut bytes = chunk.to_vec();
                        bytes.resize(page, 0xFF);
                        (index * page, bytes)
                    })
                    .collect();
                self.steps.push_back(Step::Say(format!("avrdude: writing flash ({} bytes):", image.len())));
                self.steps.push_back(Step::Bar("Writing"));
                for (address, bytes) in &pages {
                    let word = address / 2;
                    self.steps.push_back(Step::Plain(vec![0x55, word as u8, (word >> 8) as u8, EOP]));
                    let mut command = vec![0x64, (page >> 8) as u8, page as u8, b'F'];
                    command.extend_from_slice(bytes);
                    command.push(EOP);
                    self.steps.push_back(Step::Plain(command));
                }
                self.steps.push_back(Step::Say(format!("avrdude: {} bytes of flash written", image.len())));
                self.steps.push_back(Step::Say("avrdude: verifying flash memory against the sketch:".to_owned()));
                self.steps.push_back(Step::Bar("Reading it back"));
                for (address, _) in &pages {
                    let word = address / 2;
                    self.steps.push_back(Step::Plain(vec![0x55, word as u8, (word >> 8) as u8, EOP]));
                    self.steps
                        .push_back(Step::Verify(vec![0x74, (page >> 8) as u8, page as u8, b'F', EOP], page, *address));
                }
                self.steps.push_back(Step::Say(format!("avrdude: {} bytes of flash verified", image.len())));
            }
            Job::Fuses(fuses) => {
                self.steps.push_back(Step::Bar("Setting the fuses"));
                let places: [(&'static str, u8, [u8; 2]); 3] =
                    [("efuse", 0xA4, [0x50, 0x08]), ("hfuse", 0xA8, [0x58, 0x08]), ("lfuse", 0xA0, [0x50, 0x00])];
                for (index, (name, write, read)) in [(2usize, places[0]), (1, places[1]), (0, places[2])] {
                    let value = fuses[index];
                    self.steps.push_back(Step::Say(format!("avrdude: writing {name} (1 bytes): 0x{value:02x}")));
                    self.steps.push_back(Step::Value(Self::universal([0xAC, write, 0x00, value]), Value::Ignore));
                    self.steps.push_back(Step::Wait(0.01));
                    self.steps
                        .push_back(Step::Value(Self::universal([read[0], read[1], 0x00, 0x00]), Value::Fuse(name, value)));
                }
            }
        }
        self.steps.push_back(Step::Bar("Letting the chip go"));
        self.steps.push_back(Step::Plain(vec![0x51, EOP]));
        self.steps.push_back(Step::Say("\navrdude done.  Thank you.".to_owned()));
        self.steps.push_back(Step::Finish);
        self.total = self.steps.len();
    }

    /// Something went wrong: say what, and stop. A chip that is being held is let go
    /// first, as `avrdude` does: left held, it would not run, and the next attempt would
    /// find the programmer in the middle of the last one.
    fn fail(&mut self, why: String) {
        self.say(why);
        self.steps.clear();
        self.waiting = None;
        if self.entered && !self.failed {
            self.failed = true;
            self.steps.push_back(Step::Plain(vec![0x51, EOP]));
            self.steps.push_back(Step::Finish);
        } else {
            self.failed = true;
            self.done = Some(false);
        }
    }

    /// What has arrived from the programmer since this was last asked, and the time. Returns
    /// what is to be sent to it now.
    pub fn poll(&mut self, now: f64, received: &[u8]) -> Vec<u8> {
        self.inbox.extend_from_slice(received);
        loop {
            if self.done.is_some() {
                return Vec::new();
            }
            if let Some((step, sent, length)) = self.waiting.take() {
                if self.inbox.len() < length + 2 {
                    // A page takes a while to write and to read; nothing else does.
                    let patience = match step {
                        Step::Sync(_) => 0.4,
                        _ => 2.0,
                    };
                    if now - sent <= patience {
                        self.waiting = Some((step, sent, length));
                        return Vec::new();
                    }
                    match step {
                        Step::Sync(attempt) if attempt < 10 => {
                            self.inbox.clear();
                            self.steps.push_front(Step::Sync(attempt + 1));
                            continue;
                        }
                        Step::Sync(_) => {
                            self.fail(
                                "avrdude: stk500_getsync() attempt 10 of 10: not in sync: resp=0x00\n\nThe board does not answer as a programmer. It must be running the ArduinoISP sketch."
                                    .to_owned(),
                            );
                        }
                        _ => self.fail("avrdude: stk500_recv(): programmer is not responding".to_owned()),
                    }
                    continue;
                }
                let answer: Vec<u8> = self.inbox.drain(..length + 2).collect();
                if answer[0] != INSYNC || answer[length + 1] != OK {
                    if let Step::Sync(attempt) = step {
                        if attempt < 10 {
                            self.inbox.clear();
                            self.steps.push_front(Step::Sync(attempt + 1));
                            continue;
                        }
                    }
                    self.fail(format!("avrdude: stk500_cmd(): programmer is out of sync (0x{:02x})", answer[0]));
                    continue;
                }
                self.answered(step, &answer[1..length + 1]);
                continue;
            }
            if now < self.wait_until {
                return Vec::new();
            }
            let Some(step) = self.steps.pop_front() else {
                return Vec::new();
            };
            if self.total > 0 {
                self.progress = 1.0 - self.steps.len() as f32 / self.total as f32;
            }
            match step {
                Step::Say(line) => self.say(line),
                Step::Bar(phase) => self.phase = phase,
                Step::Wait(seconds) => self.wait_until = now + seconds,
                Step::Drain => self.inbox.clear(),
                Step::Finish if self.failed => self.done = Some(false),
                Step::Finish => {
                    self.phase = "Done";
                    self.progress = 1.0;
                    self.done = Some(true);
                }
                Step::Sync(attempt) => {
                    self.waiting = Some((Step::Sync(attempt), now, 0));
                    return vec![0x30, EOP];
                }
                Step::Plain(bytes) => {
                    let send = bytes.clone();
                    self.waiting = Some((Step::Plain(bytes), now, 0));
                    return send;
                }
                Step::Value(bytes, value) => {
                    let send = bytes.clone();
                    self.waiting = Some((Step::Value(bytes, value), now, 1));
                    return send;
                }
                Step::Verify(bytes, length, address) => {
                    let send = bytes.clone();
                    self.waiting = Some((Step::Verify(bytes, length, address), now, length));
                    return send;
                }
            }
        }
    }

    /// A command has been answered in good order: what the answer means.
    fn answered(&mut self, step: Step, payload: &[u8]) {
        match step {
            Step::Value(_, Value::Signature(index)) => {
                self.signature[index] = payload[0];
                if index < 2 {
                    return;
                }
                let [a, b, c] = self.signature;
                let expected = self.target.signature;
                if [a, b, c] == expected {
                    self.say(format!("avrdude: Device signature = 0x{a:02x}{b:02x}{c:02x} (probably {})", self.target.short));
                    self.plan_work();
                } else if a == b && b == c && (a == 0x00 || a == 0xFF) {
                    self.fail(format!(
                        "avrdude: Device signature = 0x{a:02x}{b:02x}{c:02x}\navrdude: Yikes!  Invalid device signature.\n         Double check connections and try again, or use -F to override\n         this check.\n\nThe chip did not answer. Check its six wires: reset, the clock, the two data wires (they cross: MOSI to MOSI, MISO to MISO), its supply and its ground."
                    ));
                } else {
                    self.fail(format!(
                        "avrdude: Device signature = 0x{a:02x}{b:02x}{c:02x}\navrdude: Expected signature for {} is {:02X} {:02X} {:02X}\n         Double check chip, or use -F to override this check.",
                        self.target.name, expected[0], expected[1], expected[2]
                    ));
                }
            }
            Step::Value(_, Value::Fuse(name, wanted)) => {
                if payload[0] == wanted {
                    self.say(format!("avrdude: 1 bytes of {name} verified"));
                } else {
                    self.fail(format!(
                        "avrdude: verification error, first mismatch at byte 0x0000\n         0x{wanted:02x} != 0x{:02x}\navrdude: verification error; content mismatch",
                        payload[0]
                    ));
                }
            }
            // Taking hold of the chip, and letting it go.
            Step::Plain(bytes) if bytes.first() == Some(&0x50) => self.entered = true,
            Step::Plain(bytes) if bytes.first() == Some(&0x51) => self.entered = false,
            Step::Verify(_, _, address) => {
                let Job::Program(image) = &self.job else {
                    return;
                };
                for (offset, got) in payload.iter().enumerate() {
                    let wanted = image.get(address + offset).copied().unwrap_or(0xFF);
                    if *got != wanted {
                        let at = address + offset;
                        self.fail(format!(
                            "avrdude: verification error, first mismatch at byte 0x{at:04x}\n         0x{wanted:02x} != 0x{got:02x}\navrdude: verification error; content mismatch"
                        ));
                        return;
                    }
                }
            }
            _ => {}
        }
    }
}

/// The bytes of a program from its Intel HEX file: from the first of the program memory to
/// the last that the file sets.
pub fn image_of(hex: &str) -> Result<Vec<u8>, String> {
    let mut image: Vec<u8> = Vec::new();
    for line in hex.lines() {
        let line = line.trim();
        let Some(digits) = line.strip_prefix(':') else {
            continue;
        };
        let bytes: Vec<u8> = (0..digits.len() / 2)
            .map(|index| u8::from_str_radix(&digits[2 * index..2 * index + 2], 16))
            .collect::<Result<_, _>>()
            .map_err(|_| "the program is not a HEX file".to_owned())?;
        if bytes.len() < 5 || bytes.len() != bytes[0] as usize + 5 {
            return Err("the program is not a HEX file".to_owned());
        }
        match bytes[3] {
            0 => {
                let address = usize::from(bytes[1]) << 8 | usize::from(bytes[2]);
                let data = &bytes[4..bytes.len() - 1];
                if image.len() < address + data.len() {
                    image.resize(address + data.len(), 0xFF);
                }
                image[address..address + data.len()].copy_from_slice(data);
            }
            1 => break,
            _ => {}
        }
    }
    if image.is_empty() {
        return Err("the program is empty".to_owned());
    }
    Ok(image)
}
