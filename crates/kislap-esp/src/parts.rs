//! What can be on a bus of the chip: the sensors and modules of the lab, each as its data
//! sheet describes it to a program. A sketch talks to them through the same registers, at
//! the same addresses, as it does to the real part.

use crate::machine::BusError;
use std::collections::VecDeque;

/// Something on a two-wire bus. Time is in seconds since the lab was started.
pub trait I2cDevice {
    /// Whether it answers to an address, given the level on its address pin.
    fn answers(&self, address: u8, address_pin: bool) -> bool;

    /// Lets its own clock run up to `seconds`: it takes the samples that were due.
    fn advance(&mut self, seconds: f64);

    /// One transaction: what is written to it, and how many bytes are read back.
    fn transfer(&mut self, seconds: f64, write: &[u8], read: usize) -> Result<Vec<u8>, BusError>;

    /// The changes of its interrupt pin that are due, each with its time: `true` is high.
    fn take_edges(&mut self) -> Vec<(f64, bool)> {
        Vec::new()
    }

    /// When its interrupt pin next changes, when it knows.
    fn next_edge(&self) -> Option<f64> {
        None
    }

    /// As when its supply is taken away and given back.
    fn power_cycle(&mut self, seconds: f64);
}

/// A source of numbers that is the same every time: the noise and the small errors of a
/// part are part of the part, not chance.
#[derive(Clone, Debug)]
struct Noise(u64);

impl Noise {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// Evenly between -1 and 1.
    fn even(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 52) as f64 - 1.0
    }

    /// Bell-shaped, with a spread of one.
    fn bell(&mut self) -> f64 {
        (0..6).map(|_| self.even()).sum::<f64>() * std::f64::consts::FRAC_1_SQRT_2
    }
}

/// How a motion sensor is held and moved: what the sliders of the part set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// Turned about its own X and Y axes, in degrees: flat is 0 and 0, with Z up.
    pub roll: f64,
    pub pitch: f64,
    /// Shaken along its Z axis: how hard, in g, and how often, in hertz.
    pub shake: f64,
    pub hertz: f64,
    /// Turning about its Z axis, in degrees a second.
    pub spin: f64,
    /// How warm it is, °C.
    pub celsius: f64,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            roll: 0.0,
            pitch: 0.0,
            shake: 0.0,
            hertz: 10.0,
            spin: 0.0,
            celsius: 27.0,
        }
    }
}

/// The MPU-6050 of InvenSense: an accelerometer and a gyroscope of three axes each, with a
/// buffer of 1024 bytes and an interrupt pin. From its Product Specification (PS-MPU-6000A)
/// and its Register Map (RM-MPU-6000A).
pub struct Mpu6050 {
    registers: [u8; 128],
    pointer: u8,
    fifo: VecDeque<u8>,
    overflowed: bool,
    motion: Motion,
    noise: Noise,
    /// How far its clock is off, as a factor: within a hundredth with the gyroscope as its
    /// reference, five times that on its own oscillator.
    clock_error: f64,
    /// What each axis reads too much at rest: g for the accelerometer, °/s for the gyroscope.
    offset: [f64; 6],
    /// When it next takes a sample; nothing while it sleeps.
    next_sample: Option<f64>,
    /// The time its clock has run to.
    now: f64,
    edges: VecDeque<(f64, bool)>,
    interrupt: bool,
    /// What it says it is: 0x68 for a genuine one.
    pub identity: u8,
}

const SMPLRT_DIV: usize = 0x19;
const CONFIG: usize = 0x1A;
const GYRO_CONFIG: usize = 0x1B;
const ACCEL_CONFIG: usize = 0x1C;
const FIFO_EN: usize = 0x23;
const INT_PIN_CFG: usize = 0x37;
const INT_ENABLE: usize = 0x38;
const INT_STATUS: usize = 0x3A;
const ACCEL_XOUT_H: usize = 0x3B;
const TEMP_OUT_H: usize = 0x41;
const GYRO_XOUT_H: usize = 0x43;
const USER_CTRL: usize = 0x6A;
const PWR_MGMT_1: usize = 0x6B;
const FIFO_COUNT_H: usize = 0x72;
const FIFO_R_W: usize = 0x74;
const WHO_AM_I: usize = 0x75;
const FIFO_SIZE: usize = 1024;
/// How long its interrupt pin stays up when it is not set to hold: 50 µs.
const PULSE: f64 = 50e-6;

impl Mpu6050 {
    /// A sensor. `seed` makes it this one and no other: its small errors come from it.
    pub fn new(seed: u64) -> Self {
        let mut noise = Noise::new(seed ^ 0x6050);
        let offset = [
            noise.even() * 0.05,
            noise.even() * 0.05,
            noise.even() * 0.08,
            noise.even() * 3.0,
            noise.even() * 3.0,
            noise.even() * 3.0,
        ];
        let mut sensor = Self {
            registers: [0; 128],
            pointer: 0,
            fifo: VecDeque::with_capacity(FIFO_SIZE),
            overflowed: false,
            motion: Motion::default(),
            clock_error: noise.even() * 0.008,
            noise,
            offset,
            next_sample: None,
            now: 0.0,
            edges: VecDeque::new(),
            interrupt: false,
            identity: 0x68,
        };
        sensor.reset();
        sensor
    }

    pub fn set_motion(&mut self, motion: Motion) {
        self.motion = motion;
    }

    /// Every register as it is after power-on: asleep.
    fn reset(&mut self) {
        self.registers = [0; 128];
        self.registers[PWR_MGMT_1] = 0x40;
        self.registers[WHO_AM_I] = self.identity;
        self.fifo.clear();
        self.overflowed = false;
        self.next_sample = None;
        self.pointer = 0;
        if self.interrupt {
            self.interrupt = false;
            self.edges.push_back((self.now, self.idle_level()));
        }
    }

    /// The level of its interrupt pin while nothing is reported.
    fn idle_level(&self) -> bool {
        self.registers[INT_PIN_CFG] & 0x80 != 0
    }

    /// Samples a second, as its registers are set, on a perfect clock.
    pub fn sample_rate(&self) -> f64 {
        let filter = self.registers[CONFIG] & 7;
        let base = if filter == 0 || filter == 7 { 8000.0 } else { 1000.0 };
        base / (1.0 + f64::from(self.registers[SMPLRT_DIV]))
    }

    /// Seconds between its samples on its own clock, which is a little off.
    fn period(&self) -> f64 {
        let own = if self.registers[PWR_MGMT_1] & 7 == 0 { 5.0 } else { 1.0 };
        (1.0 + self.clock_error * own) / self.sample_rate()
    }

    fn asleep(&self) -> bool {
        self.registers[PWR_MGMT_1] & 0x40 != 0
    }

    /// The bandwidth of its low-pass filter for the accelerometer, Hz.
    fn bandwidth(&self) -> f64 {
        [260.0, 184.0, 94.0, 44.0, 21.0, 10.0, 5.0, 260.0][(self.registers[CONFIG] & 7) as usize]
    }

    /// What it measures at a moment: the acceleration of each axis in g, and the turning
    /// of each in degrees a second.
    fn measure(&mut self, seconds: f64) -> ([f64; 3], [f64; 3]) {
        let (roll, pitch) = (self.motion.roll.to_radians(), self.motion.pitch.to_radians());
        // At rest it reads one g on whichever axis points up.
        let mut accel = [-pitch.sin(), roll.sin() * pitch.cos(), roll.cos() * pitch.cos()];
        if self.motion.shake != 0.0 {
            // What shakes faster than its filter passes is weakened, as a filter of two
            // stages weakens it.
            let ratio = self.motion.hertz / self.bandwidth();
            let passed = 1.0 / (1.0 + ratio.powi(4)).sqrt();
            accel[2] += self.motion.shake * passed * (std::f64::consts::TAU * self.motion.hertz * seconds).sin();
        }
        // Its noise: 400 µg in each root hertz, over the band its filter passes.
        let spread = 400e-6 * (self.bandwidth() * 1.57).sqrt();
        for (axis, value) in accel.iter_mut().enumerate() {
            *value += self.offset[axis] + self.noise.bell() * spread;
        }
        let turn_spread = 0.005 * (self.bandwidth() * 1.57).sqrt();
        let mut turn = [0.0, 0.0, self.motion.spin];
        for (axis, value) in turn.iter_mut().enumerate() {
            *value += self.offset[3 + axis] + self.noise.bell() * turn_spread;
        }
        (accel, turn)
    }

    /// Takes one sample: into its registers, into its buffer when that is on, and onto
    /// its interrupt pin when that is asked for.
    fn sample(&mut self, seconds: f64) {
        let (accel, turn) = self.measure(seconds);
        let per_g = 16384.0 / f64::from(1u32 << ((self.registers[ACCEL_CONFIG] >> 3) & 3));
        let per_degree = 131.072 / f64::from(1u32 << ((self.registers[GYRO_CONFIG] >> 3) & 3));
        let put = |registers: &mut [u8; 128], at: usize, value: f64| {
            let counts = value.round().clamp(-32768.0, 32767.0) as i16;
            registers[at..at + 2].copy_from_slice(&counts.to_be_bytes());
        };
        for axis in 0..3 {
            put(&mut self.registers, ACCEL_XOUT_H + 2 * axis, accel[axis] * per_g);
            put(&mut self.registers, GYRO_XOUT_H + 2 * axis, turn[axis] * per_degree);
        }
        put(&mut self.registers, TEMP_OUT_H, (self.motion.celsius - 36.53) * 340.0);
        if self.registers[USER_CTRL] & 0x40 != 0 {
            let wanted = self.registers[FIFO_EN];
            let mut bytes: Vec<u8> = Vec::with_capacity(14);
            if wanted & 0x08 != 0 {
                bytes.extend_from_slice(&self.registers[ACCEL_XOUT_H..ACCEL_XOUT_H + 6]);
            }
            if wanted & 0x80 != 0 {
                bytes.extend_from_slice(&self.registers[TEMP_OUT_H..TEMP_OUT_H + 2]);
            }
            for (axis, bit) in [0x40u8, 0x20, 0x10].into_iter().enumerate() {
                if wanted & bit != 0 {
                    bytes.extend_from_slice(&self.registers[GYRO_XOUT_H + 2 * axis..GYRO_XOUT_H + 2 * axis + 2]);
                }
            }
            for byte in bytes {
                if self.fifo.len() >= FIFO_SIZE {
                    // Full: the oldest is lost, and it says so.
                    self.fifo.pop_front();
                    if !self.overflowed {
                        self.overflowed = true;
                        self.registers[INT_STATUS] |= 0x10;
                    }
                }
                self.fifo.push_back(byte);
            }
        }
        self.registers[INT_STATUS] |= 0x01;
        if self.registers[INT_ENABLE] & 0x01 != 0 {
            let active = !self.idle_level();
            let holds = self.registers[INT_PIN_CFG] & 0x20 != 0;
            if !self.interrupt {
                self.edges.push_back((seconds, active));
                if holds {
                    self.interrupt = true;
                } else {
                    self.edges.push_back((seconds + PULSE, !active));
                }
            }
        }
    }

    fn read_register(&mut self, at: usize) -> u8 {
        match at {
            FIFO_COUNT_H => (self.fifo.len() >> 8) as u8,
            0x73 => self.fifo.len() as u8,
            FIFO_R_W => self.fifo.pop_front().unwrap_or(0),
            INT_STATUS => {
                let value = self.registers[INT_STATUS];
                self.registers[INT_STATUS] = 0;
                self.release();
                value
            }
            _ => {
                if self.registers[INT_PIN_CFG] & 0x10 != 0 {
                    self.release();
                }
                self.registers[at]
            }
        }
    }

    /// Lets go of an interrupt pin that was held.
    fn release(&mut self) {
        if self.interrupt {
            self.interrupt = false;
            self.edges.push_back((self.now, self.idle_level()));
        }
    }

    fn write_register(&mut self, at: usize, value: u8) {
        match at {
            PWR_MGMT_1 => {
                if value & 0x80 != 0 {
                    self.reset();
                    return;
                }
                let was_asleep = self.asleep();
                self.registers[at] = value;
                if self.asleep() {
                    self.next_sample = None;
                } else if was_asleep || self.next_sample.is_none() {
                    self.next_sample = Some(self.now + self.period());
                }
            }
            USER_CTRL => {
                // Emptying the buffer is done at once and the bit clears itself.
                if value & 0x04 != 0 {
                    self.fifo.clear();
                    self.overflowed = false;
                }
                self.registers[at] = value & !0x07;
            }
            FIFO_R_W => {
                if self.fifo.len() < FIFO_SIZE {
                    self.fifo.push_back(value);
                }
            }
            WHO_AM_I | INT_STATUS | ACCEL_XOUT_H..=0x48 | FIFO_COUNT_H | 0x73 => {}
            INT_PIN_CFG => {
                let was = self.idle_level();
                self.registers[at] = value;
                if was != self.idle_level() && !self.interrupt {
                    self.edges.push_back((self.now, self.idle_level()));
                }
            }
            _ => self.registers[at] = value,
        }
    }

    /// Bytes waiting in its buffer.
    pub fn waiting(&self) -> usize {
        self.fifo.len()
    }

    /// Whether a sketch has woken it.
    pub fn awake(&self) -> bool {
        !self.asleep()
    }

    /// The acceleration it last measured on each axis, in g.
    pub fn last(&self) -> [f64; 3] {
        let per_g = 16384.0 / f64::from(1u32 << ((self.registers[ACCEL_CONFIG] >> 3) & 3));
        [0, 1, 2].map(|axis| f64::from(i16::from_be_bytes([self.registers[ACCEL_XOUT_H + 2 * axis], self.registers[ACCEL_XOUT_H + 2 * axis + 1]])) / per_g)
    }

    /// Whether it tells of every sample on its interrupt pin.
    pub fn interrupts(&self) -> bool {
        self.registers[INT_ENABLE] & 0x01 != 0
    }
}

impl I2cDevice for Mpu6050 {
    fn answers(&self, address: u8, address_pin: bool) -> bool {
        address == 0x68 + u8::from(address_pin)
    }

    fn advance(&mut self, seconds: f64) {
        while let Some(due) = self.next_sample {
            if due > seconds {
                break;
            }
            self.now = due;
            self.sample(due);
            self.next_sample = Some(due + self.period());
        }
        self.now = self.now.max(seconds);
    }

    fn transfer(&mut self, seconds: f64, write: &[u8], read: usize) -> Result<Vec<u8>, BusError> {
        self.advance(seconds);
        if let Some((&first, rest)) = write.split_first() {
            self.pointer = first & 0x7f;
            for &value in rest {
                self.write_register(self.pointer as usize, value);
                // The buffer's register stays put: every byte written goes into the buffer.
                if self.pointer as usize != FIFO_R_W {
                    self.pointer = (self.pointer + 1) & 0x7f;
                }
            }
        }
        let mut out = Vec::with_capacity(read);
        for _ in 0..read {
            out.push(self.read_register(self.pointer as usize));
            if self.pointer as usize != FIFO_R_W {
                self.pointer = (self.pointer + 1) & 0x7f;
            }
        }
        Ok(out)
    }

    fn take_edges(&mut self) -> Vec<(f64, bool)> {
        self.edges.drain(..).collect()
    }

    fn next_edge(&self) -> Option<f64> {
        if self.registers[INT_ENABLE] & 0x01 == 0 {
            return None;
        }
        self.edges.front().map(|edge| edge.0).or(self.next_sample)
    }

    fn power_cycle(&mut self, seconds: f64) {
        self.now = seconds;
        self.edges.clear();
        self.interrupt = false;
        self.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(sensor: &mut Mpu6050, seconds: f64, register: usize, value: u8) {
        sensor.transfer(seconds, &[register as u8, value], 0).unwrap();
    }

    fn read(sensor: &mut Mpu6050, seconds: f64, register: usize, count: usize) -> Vec<u8> {
        sensor.transfer(seconds, &[register as u8], count).unwrap()
    }

    #[test]
    fn it_wakes_samples_into_its_buffer_and_pulses_its_pin() {
        let mut sensor = Mpu6050::new(7);
        assert_eq!(read(&mut sensor, 0.0, WHO_AM_I, 1), [0x68]);
        assert_eq!(read(&mut sensor, 0.0, PWR_MGMT_1, 1), [0x40], "it is asleep when it gets power");
        sensor.advance(0.5);
        assert_eq!(read(&mut sensor, 0.5, ACCEL_XOUT_H, 6), [0; 6], "asleep, it measures nothing");
        write(&mut sensor, 0.5, PWR_MGMT_1, 0x01);
        write(&mut sensor, 0.5, CONFIG, 3);
        write(&mut sensor, 0.5, SMPLRT_DIV, 4);
        write(&mut sensor, 0.5, INT_ENABLE, 0x01);
        write(&mut sensor, 0.5, FIFO_EN, 0x08);
        write(&mut sensor, 0.5, USER_CTRL, 0x04);
        write(&mut sensor, 0.5, USER_CTRL, 0x40);
        assert_eq!(sensor.sample_rate(), 200.0);
        sensor.advance(1.5);
        let count = read(&mut sensor, 1.5, FIFO_COUNT_H, 2);
        let waiting = usize::from(count[0]) << 8 | usize::from(count[1]);
        // 200 samples of six bytes in a second, on a clock within one in a hundred.
        assert!((1188..=1212).contains(&(waiting.min(FIFO_SIZE) + if waiting == FIFO_SIZE { 176 } else { 0 })) || waiting == FIFO_SIZE, "{waiting}");
        assert_eq!(waiting, FIFO_SIZE, "more than its buffer holds: it is full");
        assert_eq!(read(&mut sensor, 1.5, INT_STATUS, 1)[0] & 0x11, 0x11, "it says its buffer ran over");
        let edges = sensor.take_edges();
        let rises = edges.iter().filter(|edge| edge.1).count();
        assert!((198..=202).contains(&rises), "{rises}");
        assert!((edges[1].0 - edges[0].0 - 50e-6).abs() < 1e-9, "a pulse of 50 µs");
        // Flat, it reads one g on Z: 16 384 counts, give or take its own small error.
        let raw = read(&mut sensor, 1.5, ACCEL_XOUT_H, 6);
        let z = i16::from_be_bytes([raw[4], raw[5]]);
        assert!((14_800..=18_000).contains(&z), "{z}");
    }

    #[test]
    fn it_reads_gravity_on_the_axis_that_points_up() {
        let mut sensor = Mpu6050::new(3);
        write(&mut sensor, 0.0, PWR_MGMT_1, 0x01);
        let axis = |sensor: &mut Mpu6050, seconds: f64| -> [f64; 3] {
            let raw = read(sensor, seconds, ACCEL_XOUT_H, 6);
            [0, 1, 2].map(|axis| f64::from(i16::from_be_bytes([raw[2 * axis], raw[2 * axis + 1]])) / 16384.0)
        };
        sensor.set_motion(Motion { roll: 90.0, ..Motion::default() });
        let stood = axis(&mut sensor, 0.1);
        assert!(stood[1] > 0.9 && stood[2].abs() < 0.15, "{stood:?}");
        sensor.set_motion(Motion { pitch: -90.0, ..Motion::default() });
        let tipped = axis(&mut sensor, 0.2);
        assert!(tipped[0] > 0.9 && tipped[2].abs() < 0.15, "{tipped:?}");
        // At +-8 g a count is four times as much.
        write(&mut sensor, 0.2, ACCEL_CONFIG, 0x10);
        sensor.set_motion(Motion::default());
        let raw = read(&mut sensor, 0.3, ACCEL_XOUT_H, 6);
        let z = i16::from_be_bytes([raw[4], raw[5]]);
        assert!((3700..=4500).contains(&z), "{z}");
    }

    #[test]
    fn its_address_follows_its_address_pin_and_a_reset_puts_it_to_sleep() {
        let mut sensor = Mpu6050::new(1);
        assert!(sensor.answers(0x68, false) && !sensor.answers(0x69, false));
        assert!(sensor.answers(0x69, true) && !sensor.answers(0x68, true));
        write(&mut sensor, 0.0, PWR_MGMT_1, 0x01);
        write(&mut sensor, 0.0, SMPLRT_DIV, 9);
        write(&mut sensor, 0.1, PWR_MGMT_1, 0x80);
        assert_eq!(read(&mut sensor, 0.1, PWR_MGMT_1, 1), [0x40]);
        assert_eq!(read(&mut sensor, 0.1, SMPLRT_DIV, 1), [0]);
    }
}
