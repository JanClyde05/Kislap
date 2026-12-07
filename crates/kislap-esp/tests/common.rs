//! A small bench for the tests: a chip, and sensors wired to its pins by number, with no
//! circuit between them. The application does the same with the circuit solver in between.

#![allow(dead_code)]

use kislap_esp::parts::{I2cDevice, Motion, Mpu6050};
use kislap_esp::{BusError, Chip, Drive, I2cRequest, Image, Machine, World, TICKS_PER_SECOND};
use std::sync::Arc;

/// Where the address pin of a sensor is.
#[derive(Clone, Copy)]
pub enum Tied {
    Low,
    High,
    Pin(u8),
}

pub struct Sensor {
    pub sda: u8,
    pub scl: u8,
    pub interrupt: Option<u8>,
    pub address: Tied,
    pub chip: Mpu6050,
}

pub struct Wires {
    pub sensors: Vec<Sensor>,
    /// What the chip's pins drive, as the bench last saw it.
    pub high: [bool; 49],
    /// The time of the bench at which the chip started, in seconds.
    pub origin: f64,
}

impl World for Wires {
    fn i2c(&mut self, request: &I2cRequest) -> Result<Vec<u8>, BusError> {
        let seconds = self.origin + request.micros as f64 * 1e-6;
        let high = self.high;
        for sensor in &mut self.sensors {
            let pin = match sensor.address {
                Tied::Low => false,
                Tied::High => true,
                Tied::Pin(pin) => high[pin as usize],
            };
            if sensor.sda == request.sda && sensor.scl == request.scl && sensor.chip.answers(request.address, pin) {
                let back = sensor.chip.transfer(seconds, request.write, request.read);
                if std::env::var_os("KISLAP_TRACE").is_some() {
                    eprintln!("{:>9} us  {:#04x} write {:02x?} read {} -> {:02x?}", request.micros, request.address, request.write, request.read, back);
                }
                return back;
            }
        }
        if std::env::var_os("KISLAP_TRACE").is_some() {
            eprintln!("{:>9} us  {:#04x} on {}/{} write {:02x?} read {} -> nobody", request.micros, request.address, request.sda, request.scl, request.write, request.read);
        }
        Err(BusError::NoAnswer)
    }
}

pub struct Bench {
    pub machine: Machine,
    pub wires: Wires,
    pub said: String,
}

impl Bench {
    pub fn new(chip: Chip, elf: &[u8]) -> Self {
        let image = Image::parse(elf).expect("a program");
        Self {
            machine: Machine::new(chip, Arc::new(image)),
            wires: Wires {
                sensors: Vec::new(),
                high: [false; 49],
                origin: 0.0,
            },
            said: String::new(),
        }
    }

    pub fn sensor(&mut self, sda: u8, scl: u8, interrupt: Option<u8>, address: Tied, seed: u64) -> usize {
        self.wires.sensors.push(Sensor {
            sda,
            scl,
            interrupt,
            address,
            chip: Mpu6050::new(seed),
        });
        self.wires.sensors.len() - 1
    }

    pub fn motion(&mut self, sensor: usize, motion: Motion) {
        self.wires.sensors[sensor].chip.set_motion(motion);
    }

    /// Runs the chip and what is on it for so many seconds.
    pub fn run(&mut self, seconds: f64) {
        let end = self.machine.ticks() + (seconds * TICKS_PER_SECOND as f64) as u64;
        while self.machine.ticks() < end {
            // Up to half a millisecond at a time, and no further than the next thing a
            // sensor does on its own.
            let mut until = (self.machine.ticks() + TICKS_PER_SECOND / 2000).min(end);
            for sensor in &self.wires.sensors {
                if let (Some(_), Some(edge)) = (sensor.interrupt, sensor.chip.next_edge()) {
                    let at = (edge * TICKS_PER_SECOND as f64).ceil() as u64;
                    until = until.min(at.max(self.machine.ticks() + 1));
                }
            }
            self.machine.run(until, &mut self.wires);
            let now = self.machine.seconds();
            for pin in 0..49u8 {
                self.wires.high[pin as usize] = self.machine.drive(pin) == Drive::High;
            }
            for sensor in &mut self.wires.sensors {
                sensor.chip.advance(now);
                let edges = sensor.chip.take_edges();
                if let Some(pin) = sensor.interrupt {
                    for (at, level) in edges {
                        self.machine.input(pin, level, if level { 3.3 } else { 0.0 }, (at * TICKS_PER_SECOND as f64) as u64);
                    }
                }
            }
            self.said.push_str(&String::from_utf8_lossy(&self.machine.take_serial(0)));
        }
    }

    /// What the sketch has said since this was last asked.
    pub fn take(&mut self) -> String {
        std::mem::take(&mut self.said)
    }

    pub fn keys(&mut self, text: &str) {
        self.machine.send(0, text.as_bytes());
    }
}
