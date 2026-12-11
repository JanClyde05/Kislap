//! The chip around the processor: its clock, its pins, its serial port, its timers and its
//! buses. A sketch asks for all of these through calls that the processor hands to the
//! machine, as a real one asks its own built-in program.
//!
//! Time is counted in instructions: 80 million of them make a second. A sketch that waits
//! does not run, and its time is moved on to where its wait ends.

use crate::cpu::{Context, Cpu, Memory, Stop, Trap, RAM_BASE, RAM_SIZE};
use crate::elf::Image;
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

/// Instructions in a microsecond.
pub const TICKS_PER_MICRO: u64 = 80;
/// Instructions in a second.
pub const TICKS_PER_SECOND: u64 = TICKS_PER_MICRO * 1_000_000;
/// How many pins a chip can have: the highest is GPIO 48, on the ESP32-S3.
pub const PINS: usize = 49;
/// The stack of the sketch: the bottom of the working memory.
pub const STACK_SIZE: u32 = 32 * 1024;

/// The numbers of the calls a sketch makes: the same list as `kislap_host.h` of the core.
pub mod call {
    pub const EXIT: u32 = 1;
    pub const WRITE: u32 = 2;
    pub const AVAILABLE: u32 = 3;
    pub const READ: u32 = 4;
    pub const PEEK: u32 = 5;
    pub const SBRK: u32 = 6;
    pub const SERIAL_BEGIN: u32 = 7;
    pub const ABORT: u32 = 8;
    pub const HEAP_LEFT: u32 = 9;
    pub const MICROS: u32 = 10;
    pub const SLEEP_UNTIL: u32 = 11;
    pub const YIELD: u32 = 12;
    pub const IRQ_NEXT: u32 = 13;
    pub const LOOP_DONE: u32 = 14;
    pub const PIN_MODE: u32 = 20;
    pub const PIN_WRITE: u32 = 21;
    pub const PIN_READ: u32 = 22;
    pub const ADC_READ: u32 = 23;
    pub const ADC_SET: u32 = 24;
    pub const PWM_ATTACH: u32 = 25;
    pub const PWM_WRITE: u32 = 26;
    pub const PWM_DETACH: u32 = 27;
    pub const PWM_READ: u32 = 28;
    pub const IRQ_ATTACH: u32 = 29;
    pub const IRQ_DETACH: u32 = 30;
    pub const PULSE_IN: u32 = 31;
    pub const DAC_WRITE: u32 = 32;
    pub const RGB_WRITE: u32 = 33;
    pub const TIMER_CREATE: u32 = 40;
    pub const TIMER_START: u32 = 41;
    pub const TIMER_STOP: u32 = 42;
    pub const TIMER_DELETE: u32 = 43;
    pub const I2C_BEGIN: u32 = 50;
    pub const I2C_TRANSFER: u32 = 51;
    pub const I2C_END: u32 = 52;
    pub const SPI_BEGIN: u32 = 55;
    pub const SPI_TRANSFER: u32 = 56;
    pub const SPI_END: u32 = 57;
    pub const CHIP_INFO: u32 = 60;
    pub const RESTART: u32 = 61;
    pub const RANDOM: u32 = 62;
    pub const NVS_GET: u32 = 70;
    pub const NVS_SET: u32 = 71;
    pub const NVS_ERASE: u32 = 72;
    pub const TASK_CREATE: u32 = 75;
    pub const TASK_DELETE: u32 = 76;
    pub const TASK_CURRENT: u32 = 77;
    pub const TASK_NOTIFY: u32 = 78;
    pub const TASK_WAIT: u32 = 79;
    pub const RADIO: u32 = 80;
}

/// Which chip it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Chip {
    /// The first ESP32: two Xtensa cores, Wi-Fi and Bluetooth.
    Esp32,
    #[default]
    Esp32S3,
    Esp32C3,
    Esp32C6,
    Esp32H2,
    Esp32S2,
}

impl Chip {
    pub const ALL: [Chip; 6] = [Chip::Esp32, Chip::Esp32S2, Chip::Esp32S3, Chip::Esp32C3, Chip::Esp32C6, Chip::Esp32H2];

    /// As `ESP.getChipModel()` answers.
    pub fn model(self) -> &'static str {
        match self {
            Chip::Esp32 => "ESP32-D0WD-V3",
            Chip::Esp32S2 => "ESP32-S2",
            Chip::Esp32S3 => "ESP32-S3",
            Chip::Esp32C3 => "ESP32-C3",
            Chip::Esp32C6 => "ESP32-C6",
            Chip::Esp32H2 => "ESP32-H2",
        }
    }

    /// Its name as it is said, and as the compiler is told of it.
    pub fn name(self) -> &'static str {
        match self {
            Chip::Esp32 => "ESP32",
            Chip::Esp32S2 => "ESP32-S2",
            Chip::Esp32S3 => "ESP32-S3",
            Chip::Esp32C3 => "ESP32-C3",
            Chip::Esp32C6 => "ESP32-C6",
            Chip::Esp32H2 => "ESP32-H2",
        }
    }

    /// The word the sketches test for: `CONFIG_IDF_TARGET_ESP32S3` and its like.
    pub fn target(self) -> &'static str {
        match self {
            Chip::Esp32 => "ESP32",
            Chip::Esp32S2 => "ESP32S2",
            Chip::Esp32S3 => "ESP32S3",
            Chip::Esp32C3 => "ESP32C3",
            Chip::Esp32C6 => "ESP32C6",
            Chip::Esp32H2 => "ESP32H2",
        }
    }

    pub fn cores(self) -> u32 {
        match self {
            Chip::Esp32 | Chip::Esp32S3 => 2,
            _ => 1,
        }
    }

    /// The clock of its processor, in MHz.
    pub fn megahertz(self) -> u32 {
        match self {
            Chip::Esp32 | Chip::Esp32S2 | Chip::Esp32S3 => 240,
            Chip::Esp32C3 | Chip::Esp32C6 => 160,
            Chip::Esp32H2 => 96,
        }
    }

    /// The memory a sketch has for what it makes while it runs, in bytes: about what is
    /// left of the chip's own after the system has taken its part.
    pub fn heap(self) -> u32 {
        match self {
            Chip::Esp32 => 290_000,
            Chip::Esp32S2 => 250_000,
            Chip::Esp32S3 => 380_000,
            Chip::Esp32C3 => 320_000,
            Chip::Esp32C6 => 400_000,
            Chip::Esp32H2 => 260_000,
        }
    }

    /// Whether the chip has such a pin at all.
    pub fn has_pin(self, pin: u8) -> bool {
        match self {
            Chip::Esp32 => pin <= 39 && !matches!(pin, 20 | 24 | 28..=31),
            Chip::Esp32S2 => pin <= 46 && !matches!(pin, 22..=25 | 47),
            Chip::Esp32S3 => pin <= 48 && !matches!(pin, 22..=25),
            Chip::Esp32C3 => pin <= 21,
            Chip::Esp32C6 => pin <= 30,
            Chip::Esp32H2 => pin <= 27,
        }
    }

    /// Whether a pin can only listen: the last few of the first ESP32.
    pub fn input_only(self, pin: u8) -> bool {
        self == Chip::Esp32 && (34..=39).contains(&pin)
    }

    /// Whether a pin can measure a voltage.
    pub fn measures(self, pin: u8) -> bool {
        match self {
            Chip::Esp32 => matches!(pin, 0 | 2 | 4 | 12..=15 | 25..=27 | 32..=39),
            Chip::Esp32S2 | Chip::Esp32S3 => (1..=20).contains(&pin),
            Chip::Esp32C3 => pin <= 5,
            Chip::Esp32C6 => pin <= 6,
            Chip::Esp32H2 => (1..=5).contains(&pin),
        }
    }

    /// The voltage at which a measurement is at its most, with the widest range set, V.
    pub fn full_scale(self) -> f32 {
        match self {
            Chip::Esp32 => 3.3,
            Chip::Esp32S2 => 2.5,
            Chip::Esp32S3 => 3.1,
            Chip::Esp32C3 => 2.5,
            Chip::Esp32C6 | Chip::Esp32H2 => 3.3,
        }
    }

    /// The pin it uses for a thing when a sketch names none: the two of the first two-wire
    /// bus, the four of the four-wire bus, the two of its serial port, and its light. They
    /// are the ones of the boards of the Arduino core.
    pub fn usual_pin(self, which: u32) -> i32 {
        let pins: [i32; 9] = match self {
            Chip::Esp32 => [21, 22, 18, 19, 23, 5, 1, 3, 2],
            Chip::Esp32S2 => [8, 9, 36, 37, 35, 34, 43, 44, 15],
            Chip::Esp32S3 => [8, 9, 12, 13, 11, 10, 43, 44, 48],
            Chip::Esp32C3 => [8, 9, 4, 5, 6, 7, 21, 20, 8],
            Chip::Esp32C6 => [23, 22, 21, 20, 19, 18, 16, 17, 8],
            Chip::Esp32H2 => [12, 22, 10, 11, 25, 0, 24, 23, 8],
        };
        pins.get(which as usize).copied().unwrap_or(-1)
    }

    /// How many pin numbers it has: one more than its highest.
    pub fn pin_count(self) -> u32 {
        match self {
            Chip::Esp32 => 40,
            Chip::Esp32S2 => 47,
            Chip::Esp32S3 => 49,
            Chip::Esp32C3 => 22,
            Chip::Esp32C6 => 31,
            Chip::Esp32H2 => 28,
        }
    }

    /// What it has of radio: Wi-Fi, Bluetooth, and the 802.15.4 of Zigbee and Thread.
    pub fn radios(self) -> (bool, bool, bool) {
        match self {
            Chip::Esp32 | Chip::Esp32S3 | Chip::Esp32C3 => (true, true, false),
            Chip::Esp32S2 => (true, false, false),
            Chip::Esp32C6 => (true, true, true),
            Chip::Esp32H2 => (false, true, true),
        }
    }
}

/// What a pin does to the wire on it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Drive {
    /// It only listens.
    #[default]
    Float,
    /// It listens, with its weak resistor to the supply.
    PullUp,
    /// It listens, with its weak resistor to ground.
    PullDown,
    Low,
    High,
}

#[derive(Clone, Copy, Debug, Default)]
struct Pwm {
    /// The length of one cycle and of its high part, in ticks.
    period: u64,
    high: u64,
    /// When a cycle began.
    start: u64,
    hertz: u32,
    bits: u8,
    duty: u32,
}

impl Pwm {
    fn level(&self, now: u64) -> bool {
        if self.high == 0 {
            false
        } else if self.high >= self.period {
            true
        } else {
            (now.wrapping_sub(self.start)) % self.period < self.high
        }
    }

    /// When it next changes, after `now`.
    fn next_edge(&self, now: u64) -> Option<u64> {
        if self.high == 0 || self.high >= self.period {
            return None;
        }
        let phase = now.wrapping_sub(self.start) % self.period;
        Some(if phase < self.high { now + (self.high - phase) } else { now + (self.period - phase) })
    }

    fn set_duty(&mut self, duty: u32) {
        let full = 1u64 << self.bits;
        self.duty = duty;
        // As the chip does: the whole of the range, and one less than it, are always on.
        self.high = if u64::from(duty) >= full - 1 { self.period } else { self.period * u64::from(duty) / full };
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Pin {
    output: bool,
    open_drain: bool,
    pull_up: bool,
    pull_down: bool,
    out: bool,
    /// What it reads, and the voltage on it.
    level: bool,
    volts: f32,
    pwm: Option<Pwm>,
    /// A routine to run when it changes: its address, what to give it, and on which change.
    routine: Option<(u32, u32, u8)>,
    /// The voltage a pin that makes one (a DAC) is set to.
    analog: Option<f32>,
    /// It was used: a sketch set it up or wrote to it.
    used: bool,
}

/// An interrupt that waits to be served.
#[derive(Clone, Copy, Debug)]
struct Irq {
    routine: u32,
    argument: u32,
    /// When what caused it happened, in ticks: the routine is told this is the time.
    stamp: Option<u64>,
}

#[derive(Clone, Copy, Debug)]
struct Timer {
    routine: u32,
    argument: u32,
    period: u64,
    next: u64,
    repeats: bool,
    running: bool,
}

/// One of the two-wire buses: its pins and its speed.
#[derive(Clone, Copy, Debug)]
pub struct I2cBus {
    pub sda: u8,
    pub scl: u8,
    pub hertz: u32,
}

/// A serial port: what the sketch has written and what waits for it to read.
#[derive(Clone, Debug, Default)]
struct Port {
    out: Vec<u8>,
    waiting: VecDeque<u8>,
    baud: u32,
    begun: bool,
}

/// What a sketch asks of a bus: the wires it is on, who it is for, what is written and how
/// many bytes are to be read back.
#[derive(Clone, Copy, Debug)]
pub struct I2cRequest<'a> {
    pub sda: u8,
    pub scl: u8,
    pub hertz: u32,
    pub address: u8,
    pub write: &'a [u8],
    pub read: usize,
    /// The time of the chip when it begins, in microseconds since it was switched on.
    pub micros: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BusError {
    /// Nothing answered to the address.
    NoAnswer,
    /// It answered, and then refused a byte.
    Refused,
    /// A wire of the bus is held low, or has nothing to pull it up.
    Stuck,
}

/// A transfer on the four-wire bus: its pins, its speed and how its clock idles.
#[derive(Clone, Copy, Debug)]
pub struct SpiRequest {
    pub sck: i8,
    pub miso: i8,
    pub mosi: i8,
    pub hertz: u32,
    pub mode: u8,
    pub micros: u64,
}

/// Everything outside the chip that a sketch can reach other than through the voltage on a
/// pin: what is on its buses, and the air its radio is in.
pub trait World {
    /// One transaction on a two-wire bus. Returns what was read.
    fn i2c(&mut self, request: &I2cRequest) -> Result<Vec<u8>, BusError>;

    /// A transfer on the four-wire bus: as many bytes come back as go out.
    fn spi(&mut self, _request: &SpiRequest, out: &[u8]) -> Vec<u8> {
        vec![0xFF; out.len()]
    }

    /// A sketch has changed what a pin drives: low, high, or nothing where it has been
    /// made an input. What hangs on a bus hears its select wire by this at the moment it
    /// moves, not a step of the circuit later. `micros` is the time of the chip.
    fn pin_wrote(&mut self, _gpio: u8, _level: Option<bool>, _micros: u64) {}

    /// What a pin reads where something on a bus that the sketch makes pin by pin has its
    /// answer on that pin: the bit a radio has on its wire back, a data wire that a sensor
    /// holds low. `None` where nothing has, and the pin reads its voltage.
    fn pin_reads(&mut self, _gpio: u8, _micros: u64) -> Option<bool> {
        None
    }

    /// The radio: something the sketch asks of it, and what comes back. One that has to
    /// wait for the world outside says so, and is asked again.
    fn radio(&mut self, _request: &RadioRequest) -> RadioAnswer {
        RadioAnswer::Done(-1, Vec::new())
    }

    /// Whether what a sketch asks of its radio would, just now, only be a look: nothing
    /// has come, nothing has changed. A turn of the loop that only looks has done nothing.
    fn radio_looks(&mut self, _code: u32, _a: u32, _b: u32, _micros: u64) -> bool {
        false
    }

    /// Whether the radio has news the sketch has not been told: a frame that came, a
    /// network that was joined. `micros` is the time of the chip.
    fn radio_news(&mut self, _micros: u64) -> bool {
        false
    }

    /// The chip has started again: what its radio had open is gone.
    fn radio_reset(&mut self) {}
}

/// What a sketch asks of its radio: the request, two numbers, the bytes it gives, how much
/// room it has for the answer, and the time of the chip in microseconds since it started.
/// The requests are the list of [`crate::air::ask`].
#[derive(Clone, Copy, Debug)]
pub struct RadioRequest<'a> {
    pub code: u32,
    pub a: u32,
    pub b: u32,
    pub data: &'a [u8],
    pub room: usize,
    pub micros: u64,
}

/// What the radio answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RadioAnswer {
    /// A number, and bytes.
    Done(i32, Vec<u8>),
    /// Not yet: the sketch sleeps for so many microseconds and asks again.
    Later(u64),
}

/// A world with nothing in it.
pub struct Nothing;

impl World for Nothing {
    fn i2c(&mut self, _request: &I2cRequest) -> Result<Vec<u8>, BusError> {
        Err(BusError::NoAnswer)
    }
}

/// Why a sketch is not running.
#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Running,
    /// It crashed, and starts again at this time.
    Restarting(u64),
    /// It has no program, or its program cannot be run at all.
    Dead(String),
}

/// A thread of the sketch. The first is the one `setup` and `loop` run in.
struct Thread {
    /// Its registers, while another runs.
    context: Context,
    /// When it may run again, in ticks: 0 when it can, `u64::MAX` while it waits to be told.
    wake: u64,
    alive: bool,
    /// How often it was notified and has not yet taken it.
    notified: u32,
}

/// A pulse a sketch waits to measure: `pulseIn`.
#[derive(Clone, Copy, Debug)]
struct PulseWait {
    pin: u8,
    level: bool,
    /// 0: waits for the pin to leave the level, 1: waits for the pulse, 2: in it, 3: over.
    phase: u8,
    began: u64,
    length: u64,
    gives_up: u64,
}

/// How long a thread runs before another that is ready gets its turn: a tick of the system.
const SLICE: u64 = TICKS_PER_SECOND / 1000;

/// The most time that is passed over at once while a sketch only looks at the clock and at
/// its pins: 200 µs. See [`Idle`].
const LEAP_MOST: u64 = 200 * TICKS_PER_MICRO;

/// A sketch that waits without `delay` runs its `loop` again and again, each turn asking
/// the time and finding nothing to do. Running every such turn is most of the work of
/// running the chip, and all of it is for nothing.
///
/// So the machine watches the turns of `loop`. A turn that stores nothing that lasts (only
/// on the stack, which is dead once `loop` has come back) and asks only for what asking does
/// not change (the time, a pin, whether a byte has come) has done nothing: the chip is as
/// it was, but for the time. After a few such turns the next is tried further on in time.
/// If that turn also does nothing, the time between is passed over. If it is about to do
/// something (a store that lasts, a write to a pin), it is not let: the registers are put
/// back, the time is put back, and the moment at which the sketch first has something to
/// do is found by halving. That turn is then run for real, at its moment to within the
/// length of one turn, which is how exactly the real chip would have noticed.
#[derive(Default)]
struct Idle {
    /// The registers as they were when the last turn was over.
    at_turn: Context,
    /// When the turn that runs began, and whether it has done something that lasts.
    began: u64,
    effects: bool,
    /// How many turns in a row did nothing, and how long the last of them took.
    quiet: u32,
    length: u64,
    /// How far the last leap went.
    jump: u64,
    /// While a turn is tried ahead of its time: the time it was leapt from.
    leapt_from: Option<u64>,
    /// A time at which a turn is known to have something to do.
    busy_at: Option<u64>,
    /// How many turns were passed over, for the curious.
    passed: u64,
}

pub struct Machine {
    pub cpu: Cpu,
    pub memory: Memory,
    image: Arc<Image>,
    pub chip: Chip,
    /// Time since the chip was made, in ticks, and the tick at which it last started.
    ticks: u64,
    boot: u64,
    pins: [Pin; PINS],
    ports: [Port; 4],
    irqs: VecDeque<Irq>,
    /// While a routine is served that was caused at a known moment: that moment.
    frozen: Option<u64>,
    timers: Vec<Option<Timer>>,
    buses: [Option<I2cBus>; 2],
    spi: Option<(i8, i8, i8)>,
    brk: u32,
    heap_end: u32,
    pub state: State,
    changed: bool,
    /// Whether it was the sketch that changed a pin in the last run, and not only a pulse
    /// that reached its edge.
    acted: bool,
    resolution: u8,
    /// What it remembers through a restart and a loss of power: namespace and key to bytes.
    pub kept: BTreeMap<(String, String), Vec<u8>>,
    /// Counts the changes of what it remembers.
    pub kept_version: u32,
    random: u64,
    /// How often it has crashed, and what the last crash was.
    pub crashes: u32,
    pub last_crash: Option<String>,
    threads: Vec<Thread>,
    /// Which thread runs, and when its turn is over.
    current: usize,
    slice_end: u64,
    pulse: Option<PulseWait>,
    idle: Idle,
    /// How far the chip may run in the turn it is in: to its next own event at most.
    horizon: u64,
    /// Whether turns of the loop that do nothing may be passed over.
    pub leaps: bool,
    /// The light that takes a colour, when a sketch has set one: its pin and the colour.
    pub pixel: Option<(u8, [u8; 3])>,
    /// Turns of `loop` since it started.
    pub turns: u64,
    /// Its address on the air, as it comes from the factory.
    pub mac: [u8; 6],
    /// The routine of the sketch that is run when its radio has news, and whether it has
    /// been asked for and not yet run.
    radio_routine: u32,
    radio_raised: bool,
    /// The chip has started again and the world has not yet been told.
    radio_reset: bool,
    /// Pins, a bit for each by its number, with nothing on them but a wire of something
    /// that is told of them as they move ([`World::pin_wrote`]): the chip does not stop for
    /// the circuit to look when a sketch writes one of them. It stays so through a restart.
    pub quiet: u64,
}

fn seconds_of(ticks: u64) -> f64 {
    ticks as f64 / TICKS_PER_SECOND as f64
}

impl Machine {
    /// A chip with a program in it, as it is before it is switched on.
    pub fn new(chip: Chip, image: Arc<Image>) -> Self {
        let mut machine = Self {
            cpu: Cpu::new(),
            memory: Memory::new(),
            image,
            chip,
            ticks: 0,
            boot: 0,
            pins: [Pin::default(); PINS],
            ports: Default::default(),
            irqs: VecDeque::new(),
            frozen: None,
            timers: Vec::new(),
            buses: [None; 2],
            spi: None,
            brk: 0,
            heap_end: 0,
            state: State::Running,
            changed: false,
            acted: false,
            resolution: 12,
            kept: BTreeMap::new(),
            kept_version: 0,
            random: 0x9E37_79B9_7F4A_7C15,
            crashes: 0,
            last_crash: None,
            threads: Vec::new(),
            current: 0,
            slice_end: 0,
            pulse: None,
            idle: Idle::default(),
            horizon: 0,
            leaps: true,
            pixel: None,
            turns: 0,
            mac: [0x34, 0x85, 0x18, 0x4B, 0x15, 0x1A],
            radio_routine: 0,
            radio_raised: false,
            radio_reset: false,
            quiet: 0,
        };
        machine.cpu.program((machine.image.rom_end - crate::cpu::ROM_BASE) as usize + 4);
        machine.restart();
        machine
    }

    /// As the reset button does, and as switching it on does: the program starts again.
    pub fn restart(&mut self) {
        self.image.load(&mut self.memory);
        self.cpu.reset(self.image.entry);
        self.boot = self.ticks;
        for pin in &mut self.pins {
            let (level, volts) = (pin.level, pin.volts);
            *pin = Pin {
                level,
                volts,
                ..Pin::default()
            };
        }
        for port in &mut self.ports {
            port.waiting.clear();
            port.begun = false;
        }
        self.irqs.clear();
        self.frozen = None;
        self.timers.clear();
        self.buses = [None; 2];
        self.spi = None;
        self.brk = (self.image.ram_end + 15) & !15;
        self.heap_end = (self.brk + self.chip.heap()).min(RAM_BASE + RAM_SIZE);
        self.resolution = 12;
        self.threads.clear();
        self.threads.push(Thread {
            context: Context::default(),
            wake: 0,
            alive: true,
            notified: 0,
        });
        self.current = 0;
        self.slice_end = self.ticks + SLICE;
        self.pulse = None;
        self.idle = Idle::default();
        self.memory.lasting = STACK_SIZE as usize;
        self.memory.guard = false;
        self.memory.wrote = false;
        self.pixel = None;
        self.turns = 0;
        self.changed = true;
        self.acted = true;
        self.state = State::Running;
        self.radio_routine = 0;
        self.radio_raised = false;
        self.radio_reset = true;
    }

    /// Seconds since the chip was made.
    pub fn seconds(&self) -> f64 {
        seconds_of(self.ticks)
    }

    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    /// Microseconds since it last started, as `micros()` gives them.
    pub fn micros(&self) -> u64 {
        (self.frozen.unwrap_or(self.ticks).saturating_sub(self.boot)) / TICKS_PER_MICRO
    }

    /// What a pin does to its wire just now.
    pub fn drive(&self, pin: u8) -> Drive {
        let Some(pin) = self.pins.get(pin as usize) else {
            return Drive::Float;
        };
        let rest = if pin.pull_up {
            Drive::PullUp
        } else if pin.pull_down {
            Drive::PullDown
        } else {
            Drive::Float
        };
        if !pin.output {
            return rest;
        }
        let high = pin.pwm.as_ref().map_or(pin.out, |pwm| pwm.level(self.ticks));
        match (high, pin.open_drain) {
            (false, _) => Drive::Low,
            (true, false) => Drive::High,
            (true, true) => rest,
        }
    }

    /// The voltage a pin that makes one is set to, when it is.
    pub fn analog(&self, pin: u8) -> Option<f32> {
        self.pins.get(pin as usize).and_then(|pin| pin.analog)
    }

    /// Whether a sketch has used a pin at all.
    pub fn used(&self, pin: u8) -> bool {
        self.pins.get(pin as usize).is_some_and(|pin| pin.used)
    }

    /// How much of the time a pin is high, when it is pulsed: 0 to 1, with its frequency.
    pub fn pulsed(&self, pin: u8) -> Option<(f32, u32)> {
        let pwm = self.pins.get(pin as usize)?.pwm.as_ref()?;
        Some((pwm.high as f32 / pwm.period.max(1) as f32, pwm.hertz))
    }

    /// The pins that have a routine to run when they change, and the one whose pulse a
    /// sketch is measuring: these are watched closely.
    pub fn watched(&self) -> impl Iterator<Item = u8> + '_ {
        let measured = self.pulse.map(|pulse| pulse.pin);
        self.pins.iter().enumerate().filter(move |(index, pin)| pin.routine.is_some() || measured == Some(*index as u8)).map(|(index, _)| index as u8)
    }

    /// Tells the chip what a pin sees: whether it reads high, and the voltage, as they
    /// were at `ticks`. A change runs the routine a sketch has set for the pin.
    pub fn input(&mut self, pin: u8, level: bool, volts: f32, ticks: u64) {
        let Some(slot) = self.pins.get_mut(pin as usize) else {
            return;
        };
        slot.volts = volts;
        if slot.level == level {
            return;
        }
        slot.level = level;
        if let Some(pulse) = &mut self.pulse {
            if pulse.pin == pin {
                let at = ticks.max(self.boot);
                match (pulse.phase, level == pulse.level) {
                    (0, false) => pulse.phase = 1,
                    (1, true) => {
                        pulse.phase = 2;
                        pulse.began = at;
                    }
                    (2, false) => {
                        pulse.phase = 3;
                        pulse.length = at.saturating_sub(pulse.began);
                        // Whoever waits for it is told at once.
                        for thread in &mut self.threads {
                            if thread.wake == pulse.gives_up {
                                thread.wake = 0;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some((routine, argument, mode)) = slot.routine {
            let fires = match mode {
                1 | 5 | 0x0D => level,
                2 | 4 | 0x0C => !level,
                _ => true,
            };
            if fires && self.irqs.len() < 4096 {
                self.irqs.push_back(Irq {
                    routine,
                    argument,
                    stamp: Some(ticks.max(self.boot)),
                });
            }
        }
    }

    /// What the sketch has written to a serial port since this was last asked.
    pub fn take_serial(&mut self, port: usize) -> Vec<u8> {
        std::mem::take(&mut self.ports[port.min(3)].out)
    }

    /// Bytes for the sketch to read from a serial port.
    pub fn send(&mut self, port: usize, bytes: &[u8]) {
        let port = &mut self.ports[port.min(3)];
        if port.waiting.len() + bytes.len() <= 65_536 {
            port.waiting.extend(bytes);
        }
    }

    /// The buses a sketch has begun, with their pins.
    pub fn buses(&self) -> [Option<I2cBus>; 2] {
        self.buses
    }

    /// When the chip next does something by itself: a pulse changes, a timer runs out, a
    /// wait ends. In ticks.
    fn next_event(&self) -> u64 {
        let mut next = u64::MAX;
        for pin in &self.pins {
            if let (true, Some(pwm)) = (pin.output, &pin.pwm) {
                if let Some(edge) = pwm.next_edge(self.ticks) {
                    next = next.min(edge);
                }
            }
        }
        for timer in self.timers.iter().flatten() {
            if timer.running {
                next = next.min(timer.next);
            }
        }
        next
    }

    /// Does what has come due: timers that ran out ask for their routine.
    fn service(&mut self) {
        let now = self.ticks;
        for timer in self.timers.iter_mut().flatten() {
            if timer.running && timer.next <= now {
                if self.irqs.len() < 4096 {
                    self.irqs.push_back(Irq {
                        routine: timer.routine,
                        argument: timer.argument,
                        stamp: Some(timer.next),
                    });
                }
                if timer.repeats && timer.period > 0 {
                    timer.next += timer.period;
                    if timer.next <= now {
                        // It has fallen behind: it takes up from here, as the chip's own do.
                        timer.next = now + timer.period;
                    }
                } else {
                    timer.running = false;
                }
            }
        }
    }

    /// Lets the chip run up to `until`, in ticks, and less if a pin of it changes what it
    /// does. Returns whether one did.
    pub fn run(&mut self, until: u64, world: &mut dyn World) -> bool {
        self.changed = false;
        self.acted = false;
        let mut pulses = self.pulse_levels();
        while self.ticks < until {
            if self.radio_reset {
                self.radio_reset = false;
                world.radio_reset();
            }
            match self.state {
                State::Running => {}
                State::Restarting(at) => {
                    if at > until {
                        self.ticks = until;
                        break;
                    }
                    self.ticks = self.ticks.max(at);
                    self.restart();
                    break;
                }
                State::Dead(_) => {
                    self.ticks = until;
                    break;
                }
            }
            self.service();
            // A pulse that has reached its edge is a change of the pin.
            let now = self.pulse_levels();
            if now != pulses {
                pulses = now;
                self.changed = true;
            }
            if self.changed {
                break;
            }
            // News of the radio is told as an interrupt is: the routine the sketch's own
            // system has named is run, whatever the sketch is doing.
            if self.radio_routine != 0 && !self.radio_raised && world.radio_news(self.micros()) {
                if self.idle.leapt_from.is_some() {
                    // A turn that was being tried ahead of its time is taken back first.
                    self.idle.quiet = 0;
                    self.unleap(false);
                }
                self.idle.quiet = 0;
                self.radio_raised = true;
                if self.irqs.len() < 4096 {
                    self.irqs.push_back(Irq {
                        routine: self.radio_routine,
                        argument: 0,
                        stamp: None,
                    });
                }
            }
            let horizon = until.min(self.next_event());
            let may_switch = self.cpu.interrupts_enabled();
            if may_switch && !self.irqs.is_empty() {
                // A routine is served by whichever thread is there, and wakes it for that.
                self.threads[self.current].wake = 0;
                self.idle.effects = true;
                self.cpu.interrupt(11);
            } else {
                let now = self.ticks;
                let waits = |thread: &Thread| !thread.alive || thread.wake > now;
                if may_switch && self.threads.len() > 1 && (waits(&self.threads[self.current]) || now >= self.slice_end) {
                    let count = self.threads.len();
                    let next = (1..count).map(|step| (self.current + step) % count).find(|&index| !waits(&self.threads[index]));
                    if let Some(next) = next {
                        self.switch_to(next);
                    }
                    self.slice_end = now + SLICE;
                }
                if waits(&self.threads[self.current]) {
                    // Nothing can run: time moves on to when something can.
                    let wake = if may_switch {
                        self.threads.iter().filter(|thread| thread.alive).map(|thread| thread.wake).min().unwrap_or(u64::MAX)
                    } else {
                        self.threads[self.current].wake
                    };
                    self.ticks = wake.min(horizon).max(self.ticks);
                    if self.ticks >= horizon {
                        // Nothing more happens before the end of this turn.
                        if horizon >= until {
                            break;
                        }
                    }
                    continue;
                }
            }
            if self.ticks >= horizon {
                continue;
            }
            let mut budget = horizon - self.ticks;
            if self.threads.len() > 1 {
                budget = budget.min(self.slice_end.saturating_sub(self.ticks).max(1));
            }
            self.horizon = horizon;
            let (ran, stop) = self.cpu.run(&mut self.memory, budget);
            self.ticks += ran;
            match stop {
                Stop::Budget | Stop::Interrupts => {}
                Stop::Call => self.call(world),
                Stop::Wait => self.threads[self.current].wake = horizon.max(self.ticks + 1),
                Stop::Trap(Trap::Guarded) => self.unleap(true),
                Stop::Trap(trap) => self.crash(trap),
            }
            // A turn that was tried ahead and is not over when the time allowed is: it is
            // taken back, and run from where time really was.
            if self.idle.leapt_from.is_some() && self.ticks >= horizon {
                self.unleap(false);
                self.idle.quiet = 0;
            }
        }
        self.changed
    }

    /// A turn of the loop is over. If it did nothing, and the ones before it did nothing,
    /// the next is tried further on in time.
    fn turn_done(&mut self) {
        self.turns += 1;
        let quiet = !self.memory.wrote && !self.idle.effects && self.irqs.is_empty() && self.threads.len() == 1;
        if self.idle.leapt_from.take().is_some() {
            self.idle.passed += 1;
        }
        self.memory.guard = false;
        if quiet {
            self.idle.quiet += 1;
            self.idle.length = (self.ticks - self.idle.began).max(1);
        } else {
            self.idle.quiet = 0;
            self.idle.jump = 0;
            self.idle.busy_at = None;
        }
        self.begin_turn();
    }

    /// Begins a turn of the loop at the time it is, or, when the last turns did nothing,
    /// at a time further on.
    fn begin_turn(&mut self) {
        self.idle.began = self.ticks;
        self.idle.effects = false;
        self.memory.wrote = false;
        if !self.leaps || self.idle.quiet < 3 {
            return;
        }
        let length = self.idle.length;
        let room = self.horizon.saturating_sub(self.ticks).saturating_sub(2 * length);
        let leap = match self.idle.busy_at {
            // Between here and a time that is known to be busy: half way.
            Some(busy) if busy > self.ticks + length => (busy - self.ticks) / 2,
            // Next to it: this turn is run for real.
            Some(_) => {
                self.idle.busy_at = None;
                self.idle.jump = 0;
                0
            }
            None => (self.idle.jump * 2).max(length).min(LEAP_MOST),
        }
        .min(room);
        if leap >= length {
            self.idle.at_turn = self.cpu.context();
            self.idle.leapt_from = Some(self.ticks);
            self.idle.jump = leap;
            self.ticks += leap;
            self.idle.began = self.ticks;
            self.memory.guard = true;
        }
    }

    /// Takes back a turn that was tried ahead of its time: the registers and the time are
    /// as they were before it. `busy` says that the turn had something to do.
    fn unleap(&mut self, busy: bool) {
        let Some(from) = self.idle.leapt_from.take() else {
            return;
        };
        if busy {
            self.idle.busy_at = Some(self.idle.began);
        }
        self.cpu.restore(&self.idle.at_turn);
        self.ticks = from;
        self.memory.guard = false;
        self.begin_turn();
    }

    /// Whether a call leaves something changed: one that does not is only a look.
    fn lasting(&self, number: u32, a: &[u32; 6]) -> bool {
        match number {
            call::MICROS | call::AVAILABLE | call::PEEK | call::HEAP_LEFT | call::PWM_READ | call::YIELD | call::LOOP_DONE | call::RANDOM | call::ADC_READ | call::TASK_CURRENT => false,
            call::PIN_READ => false,
            call::READ => !self.ports[(a[0] as usize).min(3)].waiting.is_empty(),
            call::PIN_WRITE => {
                let count = self.chip.pin_count();
                if a[0] >= count {
                    let lit = self.pixel.is_some_and(|(_, colour)| colour != [0; 3]);
                    self.pixel.is_none() || lit != (a[1] != 0)
                } else {
                    self.pins.get(a[0] as usize).is_none_or(|pin| pin.pwm.is_some() || pin.out != (a[1] != 0) || !pin.used)
                }
            }
            call::PWM_WRITE => self.pins.get(a[0] as usize).and_then(|pin| pin.pwm).is_some_and(|pwm| pwm.duty != a[1]),
            call::CHIP_INFO => matches!(a[0], 0 | 4),
            _ => true,
        }
    }

    /// Lets another thread run: what the one that ran has in its registers is put by.
    fn switch_to(&mut self, next: usize) {
        if next == self.current {
            return;
        }
        let mut context = Context::default();
        self.cpu.swap(&mut context);
        self.threads[self.current].context = context;
        let mut context = std::mem::take(&mut self.threads[next].context);
        self.cpu.swap(&mut context);
        self.current = next;
    }

    /// Whether each pulsed pin is high, as bits: to notice an edge.
    fn pulse_levels(&self) -> u64 {
        let mut levels = 0u64;
        for (index, pin) in self.pins.iter().enumerate() {
            if let (true, Some(pwm)) = (pin.output, &pin.pwm) {
                if pwm.level(self.ticks) {
                    levels |= 1 << index;
                }
            }
        }
        levels
    }

    fn say(&mut self, text: &str) {
        self.ports[0].out.extend_from_slice(text.as_bytes());
    }

    /// What the chip's own panic handler prints, and then it starts again.
    fn crash(&mut self, trap: Trap) {
        let pc = self.cpu.pc;
        let x = self.cpu.x;
        let cause = match trap {
            Trap::InstructionAccess(_) => 1,
            Trap::IllegalInstruction(_) => 2,
            Trap::Breakpoint => 3,
            Trap::LoadAccess(_) => 5,
            Trap::StoreAccess(_) | Trap::Guarded => 7,
        };
        let place = |address: u32, image: &Image| match image.function_at(address) {
            Some((name, offset)) => format!("{name} + {offset:#x}"),
            None => "outside the program".to_owned(),
        };
        // A stack that ran out shows as a store below the working memory.
        let overflow = matches!(trap, Trap::StoreAccess(address) | Trap::LoadAccess(address) if address < RAM_BASE && address >= RAM_BASE - 0x10000);
        let mut text = String::new();
        if overflow {
            text.push_str("\r\nGuru Meditation Error: Core  0 panic'ed (Stack protection fault). \r\n\r\nDetected in task \"loopTask\"\r\n");
        } else {
            text.push_str(&format!("\r\nGuru Meditation Error: Core  0 panic'ed ({}). Exception was unhandled.\r\n", trap.name()));
        }
        text.push_str(&format!(
            "\r\nCore  0 register dump:\r\nMEPC    : {pc:#010x}  RA      : {:#010x}  SP      : {:#010x}  GP      : {:#010x}  \r\nA0      : {:#010x}  A1      : {:#010x}  A2      : {:#010x}  A3      : {:#010x}  \r\nMCAUSE  : {cause:#010x}  MTVAL   : {:#010x}  \r\n",
            x[1],
            x[2],
            x[3],
            x[10],
            x[11],
            x[12],
            x[13],
            trap.value(),
        ));
        text.push_str(&format!("\r\nDecoded: it stopped in {}, called from {}.\r\n", place(pc, &self.image), place(x[1], &self.image)));
        let why = if overflow {
            "the stack ran out: a function keeps too much in itself, or calls itself without end".to_owned()
        } else {
            match trap {
                Trap::LoadAccess(address) | Trap::StoreAccess(address) if address < 0x1000 => "it used a pointer that points nowhere (null)".to_owned(),
                Trap::LoadAccess(address) => format!("it read from {address:#010x}, where there is no memory"),
                Trap::StoreAccess(address) if self.memory.slice(address, 1).is_some() => format!("it wrote to {address:#010x}, which is in the flash and can only be read"),
                Trap::StoreAccess(address) => format!("it wrote to {address:#010x}, where there is no memory"),
                Trap::InstructionAccess(address) => format!("it jumped to {address:#010x}, where there is no program"),
                Trap::IllegalInstruction(_) => "it ran into something that is not an instruction".to_owned(),
                Trap::Breakpoint | Trap::Guarded => "it reached a breakpoint".to_owned(),
            }
        };
        text.push_str("\r\nRebooting...\r\n");
        self.say(&text);
        self.crashes += 1;
        self.last_crash = Some(format!("{} in {}: {why}.", trap.name(), place(pc, &self.image)));
        self.halt();
    }

    /// Stops everything the sketch was doing, and has it start again in a moment.
    fn halt(&mut self) {
        for pin in &mut self.pins {
            let (level, volts) = (pin.level, pin.volts);
            *pin = Pin {
                level,
                volts,
                ..Pin::default()
            };
        }
        self.timers.clear();
        self.irqs.clear();
        self.changed = true;
        self.acted = true;
        self.state = State::Restarting(self.ticks + TICKS_PER_SECOND / 2);
    }

    fn pin_mut(&mut self, pin: u32) -> Option<&mut Pin> {
        if pin < PINS as u32 && self.chip.has_pin(pin as u8) {
            self.pins.get_mut(pin as usize)
        } else {
            None
        }
    }

    /// The length of what a sketch may hand over at once.
    const MOST: usize = 1 << 20;

    fn bytes(&self, address: u32, len: u32) -> Vec<u8> {
        self.memory.slice(address, (len as usize).min(Self::MOST)).map(<[u8]>::to_vec).unwrap_or_default()
    }

    /// Answers a call of the sketch. The number is in `a7`, what it gives in `a0` to `a5`,
    /// and what it gets back goes into `a0` and `a1`.
    fn call(&mut self, world: &mut dyn World) {
        let a: [u32; 6] = [self.cpu.x[10], self.cpu.x[11], self.cpu.x[12], self.cpu.x[13], self.cpu.x[14], self.cpu.x[15]];
        let number = self.cpu.x[17];
        let mut back: (u32, u32) = (0, self.cpu.x[11]);
        let lasting = if number == call::RADIO {
            // Naming the routine for news is the sketch's own system setting itself up.
            a[0] == crate::air::ask::ROUTINE || !world.radio_looks(a[0], a[1], a[2], self.micros())
        } else {
            self.lasting(number, &a)
        };
        if lasting {
            if self.idle.leapt_from.is_some() {
                // A turn tried ahead of its time has something to do: it is not let.
                self.unleap(true);
                return;
            }
            self.idle.effects = true;
        }
        match number {
            call::EXIT => {
                self.say(&format!("\r\nThe sketch ended (exit {}).\r\nRebooting...\r\n", a[0] as i32));
                self.halt();
            }
            call::ABORT => {
                let said = self.memory.text(a[0], 200);
                let pc = self.cpu.x[1];
                let place = self.image.function_at(pc).map_or_else(|| "the program".to_owned(), |(name, _)| name.to_owned());
                if said.is_empty() {
                    self.say(&format!("\r\nabort() was called at PC {pc:#010x} on core 0\r\n\r\nDecoded: in {place}.\r\n\r\nRebooting...\r\n"));
                } else {
                    self.say(&format!("\r\n{said}\r\n\r\nabort() was called at PC {pc:#010x} on core 0\r\n\r\nRebooting...\r\n"));
                }
                self.crashes += 1;
                self.last_crash = Some(if said.is_empty() { format!("abort() was called in {place}.") } else { said });
                self.halt();
            }
            call::WRITE => {
                let port = (a[0] as usize).min(3);
                let bytes = self.bytes(a[1], a[2]);
                let out = &mut self.ports[port].out;
                out.extend_from_slice(&bytes);
                // What nobody reads is not kept for ever.
                if out.len() > 1 << 20 {
                    let cut = out.len() - (1 << 19);
                    out.drain(..cut);
                }
                back.0 = bytes.len() as u32;
            }
            call::AVAILABLE => back.0 = self.ports[(a[0] as usize).min(3)].waiting.len() as u32,
            call::READ => back.0 = self.ports[(a[0] as usize).min(3)].waiting.pop_front().map_or(u32::MAX, u32::from),
            call::PEEK => back.0 = self.ports[(a[0] as usize).min(3)].waiting.front().map_or(u32::MAX, |byte| u32::from(*byte)),
            call::SERIAL_BEGIN => {
                let port = &mut self.ports[(a[0] as usize).min(3)];
                port.baud = a[1];
                port.begun = a[1] != 0;
            }
            call::SBRK => {
                let wanted = self.brk.wrapping_add(a[0]);
                if wanted > self.heap_end || wanted < (self.image.ram_end & !15) {
                    back.0 = u32::MAX;
                } else {
                    back.0 = self.brk;
                    self.brk = wanted;
                }
            }
            call::HEAP_LEFT => back.0 = self.heap_end.saturating_sub(self.brk),
            call::MICROS => {
                let micros = self.micros();
                back = (micros as u32, (micros >> 32) as u32);
            }
            call::SLEEP_UNTIL => {
                let deadline = self.boot + (u64::from(a[0]) | u64::from(a[1]) << 32).saturating_mul(TICKS_PER_MICRO);
                if deadline > self.ticks {
                    // The call is made again when the wait is over, or after a routine has
                    // been served in the middle of it.
                    self.cpu.pc = self.cpu.pc.wrapping_sub(4);
                    self.threads[self.current].wake = deadline;
                    return;
                }
            }
            call::YIELD => self.slice_end = self.ticks,
            call::LOOP_DONE => {
                self.cpu.x[10] = 0;
                self.turn_done();
                return;
            }
            call::PULSE_IN => {
                // a0: the pin, a1: the level of the pulse, a2: how long to wait at most, µs.
                let pin = a[0] as u8;
                match self.pulse {
                    Some(pulse) if pulse.pin == pin && pulse.phase == 3 => {
                        self.pulse = None;
                        back.0 = (pulse.length / TICKS_PER_MICRO) as u32;
                    }
                    Some(pulse) if pulse.pin == pin && self.ticks >= pulse.gives_up => {
                        self.pulse = None;
                        back.0 = 0;
                    }
                    Some(pulse) if pulse.pin == pin => {
                        self.cpu.pc = self.cpu.pc.wrapping_sub(4);
                        self.threads[self.current].wake = pulse.gives_up;
                        return;
                    }
                    _ => {
                        let level = a[1] != 0;
                        let gives_up = self.ticks + u64::from(a[2]).max(1) * TICKS_PER_MICRO;
                        let now = self.pins.get(pin as usize).is_some_and(|slot| slot.level);
                        self.pulse = Some(PulseWait {
                            pin,
                            level,
                            phase: u8::from(now != level),
                            began: 0,
                            length: 0,
                            gives_up,
                        });
                        self.cpu.pc = self.cpu.pc.wrapping_sub(4);
                        self.threads[self.current].wake = gives_up;
                        return;
                    }
                }
            }
            call::RGB_WRITE => {
                let count = self.chip.pin_count();
                let pin = if a[0] >= count { a[0] - count } else { a[0] };
                self.pixel = Some((pin as u8, [a[1] as u8, a[2] as u8, a[3] as u8]));
                self.changed = true;
            }
            call::TASK_CREATE => {
                // a0: its function, a1: what it is given, a2: the top of its stack.
                back.0 = 0;
                if let (Some(start), true) = (self.image.function("kislap_task_start"), self.threads.len() < 64) {
                    let mut context = Context::default();
                    context.pc = start;
                    context.x[10] = a[0];
                    context.x[11] = a[1];
                    context.x[2] = a[2];
                    context.x[3] = self.cpu.x[3];
                    context.x[4] = self.cpu.x[4];
                    self.threads.push(Thread {
                        context,
                        wake: 0,
                        alive: true,
                        notified: 0,
                    });
                    back.0 = self.threads.len() as u32;
                }
            }
            call::TASK_CURRENT => back.0 = self.current as u32 + 1,
            call::TASK_DELETE => {
                let index = if a[0] == 0 { self.current } else { a[0] as usize - 1 };
                if index != 0 {
                    if let Some(thread) = self.threads.get_mut(index) {
                        thread.alive = false;
                        thread.wake = u64::MAX;
                    }
                }
            }
            call::TASK_NOTIFY => {
                if let Some(thread) = self.threads.get_mut((a[0] as usize).wrapping_sub(1)) {
                    if a[1] == 1 {
                        thread.notified = thread.notified.saturating_add(1);
                    }
                    if thread.alive {
                        thread.wake = 0;
                    }
                }
            }
            call::TASK_WAIT => {
                if a[1] == 2 {
                    // Put to sleep until it is woken by name.
                    let index = if a[0] == 0 { self.current } else { a[0] as usize - 1 };
                    if let Some(thread) = self.threads.get_mut(index) {
                        thread.wake = u64::MAX;
                    }
                } else {
                    let micros = u64::from(a[2]) | u64::from(a[3]) << 32;
                    let deadline = if micros == u64::MAX { u64::MAX } else { self.boot.saturating_add(micros.saturating_mul(TICKS_PER_MICRO)) };
                    let thread = &mut self.threads[self.current];
                    if thread.notified > 0 {
                        back.0 = thread.notified;
                        thread.notified = if a[1] == 1 { 0 } else { thread.notified - 1 };
                    } else if self.ticks >= deadline {
                        back.0 = 0;
                    } else {
                        self.cpu.pc = self.cpu.pc.wrapping_sub(4);
                        thread.wake = deadline;
                        return;
                    }
                }
            }
            call::IRQ_NEXT => match self.irqs.pop_front() {
                Some(irq) => {
                    self.frozen = irq.stamp;
                    back = (irq.routine, irq.argument);
                }
                None => {
                    self.frozen = None;
                    back = (0, 0);
                }
            },
            // A pin beyond the last is the light that takes a colour: it needs no setting up.
            call::PIN_MODE if a[0] >= self.chip.pin_count() && a[0] < self.chip.pin_count() * 2 => {}
            call::PIN_WRITE if a[0] >= self.chip.pin_count() && a[0] < self.chip.pin_count() * 2 => {
                // Written high it is white, at the brightness the boards give it.
                let level = if a[1] != 0 { 64 } else { 0 };
                self.pixel = Some(((a[0] - self.chip.pin_count()) as u8, [level; 3]));
                self.changed = true;
            }
            call::PIN_READ if a[0] >= self.chip.pin_count() && a[0] < self.chip.pin_count() * 2 => {
                back.0 = u32::from(self.pixel.is_some_and(|(_, colour)| colour != [0; 3]));
            }
            call::PIN_MODE => {
                let (chip, mode) = (self.chip, a[1]);
                let input_only = chip.input_only(a[0] as u8);
                match self.pin_mut(a[0]) {
                    Some(pin) => {
                        pin.used = true;
                        pin.output = mode & 0x02 != 0 && !input_only;
                        pin.open_drain = mode & 0x10 != 0;
                        pin.pull_up = mode & 0x04 != 0 && !input_only;
                        pin.pull_down = mode & 0x08 != 0 && !input_only;
                        if !pin.output {
                            pin.pwm = None;
                        }
                        pin.analog = None;
                        let drives = pin.output.then_some(pin.out);
                        self.changed = true;
                        world.pin_wrote(a[0] as u8, drives, (self.ticks - self.boot) / TICKS_PER_MICRO);
                    }
                    None => {
                        let line = format!("E ({}) gpio: gpio_config: GPIO{} does not exist on this chip\r\n", self.micros() / 1000, a[0] as i32);
                        self.say(&line);
                    }
                }
            }
            call::PIN_WRITE => {
                let level = a[1] != 0;
                let mut changed = false;
                let mut told = false;
                if let Some(pin) = self.pin_mut(a[0]) {
                    pin.used = true;
                    if pin.pwm.is_some() {
                        pin.pwm = None;
                        changed = true;
                    }
                    if pin.out != level {
                        pin.out = level;
                        changed |= pin.output;
                        told = pin.output;
                    }
                }
                // A pin that only such a wire hangs on moves nothing in the circuit.
                let quiet = a[0] < 64 && self.quiet >> a[0] & 1 != 0;
                self.changed |= changed && !quiet;
                if told {
                    world.pin_wrote(a[0] as u8, Some(level), (self.ticks - self.boot) / TICKS_PER_MICRO);
                }
            }
            call::PIN_READ => {
                let ticks = self.ticks;
                // What answers a bus that is made pin by pin is asked at the moment the
                // sketch looks, not a step of the circuit later.
                let answered = world.pin_reads(a[0] as u8, (self.ticks - self.boot) / TICKS_PER_MICRO);
                back.0 = self.pins.get(a[0] as usize).map_or(0, |pin| {
                    // A pin that drives reads what it drives, as the chip's does.
                    if pin.output && !pin.open_drain {
                        u32::from(pin.pwm.as_ref().map_or(pin.out, |pwm| pwm.level(ticks)))
                    } else {
                        u32::from(answered.unwrap_or(pin.level))
                    }
                });
            }
            call::ADC_READ => {
                let pin = a[0] as u8;
                if !self.chip.measures(pin) {
                    let line = format!("E ({}) ARDUINO: Pin {} is not ADC pin!\r\n", self.micros() / 1000, a[0] as i32);
                    self.say(&line);
                    back.0 = 0;
                } else {
                    let volts = self.pins[pin as usize].volts.max(0.0);
                    // A little noise, as the chip's own converter has.
                    self.random = self.random.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                    let noise = ((self.random >> 40) & 0xff) as f32 / 255.0 - 0.5;
                    if a[1] == 1 {
                        back.0 = (volts * 1000.0 + noise * 4.0).clamp(0.0, self.chip.full_scale() * 1000.0) as u32;
                    } else {
                        let top = ((1u32 << self.resolution) - 1) as f32;
                        back.0 = (volts / self.chip.full_scale() * top + noise * top / 1000.0).clamp(0.0, top) as u32;
                    }
                }
            }
            call::ADC_SET => {
                if a[0] == 0 {
                    self.resolution = a[1].clamp(9, 16) as u8;
                }
            }
            call::PWM_ATTACH => {
                let ticks = self.ticks;
                let (hertz, bits) = (a[1].max(1), a[2].clamp(1, 20) as u8);
                // The chip divides its 80 MHz clock: what does not divide to at least one
                // step for each count cannot be made.
                let makes = u64::from(hertz) << bits <= 80_000_000 * 256;
                back.0 = 0;
                if makes {
                    if let Some(pin) = self.pin_mut(a[0]) {
                        let period = (TICKS_PER_SECOND / u64::from(hertz)).max(2);
                        let duty = pin.pwm.map_or(0, |old| old.duty);
                        let mut pwm = Pwm {
                            period,
                            high: 0,
                            start: ticks,
                            hertz,
                            bits,
                            duty: 0,
                        };
                        pwm.set_duty(duty.min((1 << bits) - 1));
                        pin.pwm = Some(pwm);
                        pin.output = true;
                        pin.open_drain = false;
                        pin.used = true;
                        back.0 = 1;
                        self.changed = true;
                    }
                } else {
                    let line = format!("E ({}) ledc: requested frequency {} and duty resolution {} can not be achieved, try reducing freq_hz or duty_resolution.\r\n", self.micros() / 1000, hertz, bits);
                    self.say(&line);
                }
            }
            call::PWM_WRITE => {
                back.0 = 0;
                if let Some(pin) = self.pin_mut(a[0]) {
                    if let Some(pwm) = &mut pin.pwm {
                        if pwm.duty != a[1] {
                            pwm.set_duty(a[1]);
                            self.changed = true;
                        }
                        back.0 = 1;
                    }
                }
            }
            call::PWM_DETACH => {
                if let Some(pin) = self.pin_mut(a[0]) {
                    if pin.pwm.take().is_some() {
                        pin.output = false;
                        self.changed = true;
                    }
                }
            }
            call::PWM_READ => {
                back.0 = self.pins.get(a[0] as usize).and_then(|pin| pin.pwm).map_or(0, |pwm| if a[1] == 1 { pwm.hertz } else { pwm.duty });
            }
            call::DAC_WRITE => {
                if let Some(pin) = self.pin_mut(a[0]) {
                    pin.analog = Some(a[1].min(255) as f32 / 255.0 * 3.3);
                    pin.used = true;
                    self.changed = true;
                }
            }
            call::IRQ_ATTACH => {
                if let Some(pin) = self.pin_mut(a[0]) {
                    pin.routine = Some((a[1], a[2], a[3] as u8));
                    pin.used = true;
                }
            }
            call::IRQ_DETACH => {
                if let Some(pin) = self.pin_mut(a[0]) {
                    pin.routine = None;
                }
            }
            call::TIMER_CREATE => {
                let timer = Timer {
                    routine: a[0],
                    argument: a[1],
                    period: 0,
                    next: 0,
                    repeats: false,
                    running: false,
                };
                let slot = match self.timers.iter().position(Option::is_none) {
                    Some(free) => {
                        self.timers[free] = Some(timer);
                        free
                    }
                    None => {
                        self.timers.push(Some(timer));
                        self.timers.len() - 1
                    }
                };
                back.0 = slot as u32 + 1;
            }
            call::TIMER_START => {
                let ticks = self.ticks;
                back.0 = 0;
                if let Some(Some(timer)) = self.timers.get_mut((a[0] as usize).wrapping_sub(1)) {
                    let period = (u64::from(a[1]) | u64::from(a[2]) << 32).saturating_mul(TICKS_PER_MICRO).max(TICKS_PER_MICRO);
                    timer.period = period;
                    timer.next = ticks + period;
                    timer.repeats = a[3] != 0;
                    timer.running = true;
                    back.0 = 1;
                }
            }
            call::TIMER_STOP => {
                if let Some(Some(timer)) = self.timers.get_mut((a[0] as usize).wrapping_sub(1)) {
                    back.0 = u32::from(timer.running);
                    timer.running = false;
                }
            }
            call::TIMER_DELETE => {
                if let Some(slot) = self.timers.get_mut((a[0] as usize).wrapping_sub(1)) {
                    *slot = None;
                }
            }
            call::I2C_BEGIN => {
                let bus = (a[0] as usize).min(1);
                if a[1] < PINS as u32 && a[2] < PINS as u32 {
                    self.buses[bus] = Some(I2cBus {
                        sda: a[1] as u8,
                        scl: a[2] as u8,
                        hertz: a[3].clamp(1000, 1_000_000),
                    });
                    // Both wires are let go, with the chip's weak resistors up.
                    for pin in [a[1], a[2]] {
                        if let Some(pin) = self.pin_mut(pin) {
                            pin.used = true;
                            pin.output = true;
                            pin.open_drain = true;
                            pin.out = true;
                            pin.pull_up = true;
                            pin.pull_down = false;
                            pin.pwm = None;
                        }
                    }
                    self.changed = true;
                    back.0 = 1;
                }
            }
            call::I2C_END => {
                if let Some(bus) = self.buses[(a[0] as usize).min(1)].take() {
                    for pin in [bus.sda, bus.scl] {
                        self.pins[pin as usize].output = false;
                        self.pins[pin as usize].pull_up = false;
                    }
                    self.changed = true;
                }
            }
            call::I2C_TRANSFER => {
                // a0: bus, a1: address, a2 a3: what to write, a4 a5: where to read into.
                // The bus is the low byte of a0; above it is how long to wait for a stuck wire, ms.
                let Some(bus) = self.buses[(a[0] & 1) as usize] else {
                    self.cpu.x[10] = 4;
                    self.cpu.x[11] = 0;
                    return;
                };
                let write = self.bytes(a[2], a[3]);
                let read = (a[5] as usize).min(4096);
                let request = I2cRequest {
                    sda: bus.sda,
                    scl: bus.scl,
                    hertz: bus.hertz,
                    address: a[1] as u8,
                    write: &write,
                    read,
                    micros: (self.ticks - self.boot) / TICKS_PER_MICRO,
                };
                let bit = TICKS_PER_SECOND / u64::from(bus.hertz);
                match world.i2c(&request) {
                    Ok(bytes) => {
                        let got = bytes.len().min(read);
                        if let Some(room) = self.memory.slice_mut(a[4], got) {
                            room.copy_from_slice(&bytes[..got]);
                        }
                        // A start, nine bits for the address and for every byte, and a stop.
                        let mut bits = 2 + 9 * (1 + write.len() as u64);
                        if read > 0 {
                            bits += if write.is_empty() { 9 * read as u64 } else { 1 + 9 * (1 + read as u64) };
                        }
                        self.ticks += bits * bit;
                        back = (0, got as u32);
                    }
                    Err(BusError::NoAnswer) => {
                        self.ticks += 11 * bit;
                        back = (2, 0);
                    }
                    Err(BusError::Refused) => {
                        self.ticks += 20 * bit;
                        back = (3, 0);
                    }
                    Err(BusError::Stuck) => {
                        // It waits as long as it was told to, and gives up.
                        self.ticks += u64::from(a[0] >> 8).max(1) * 1000 * TICKS_PER_MICRO;
                        back = (5, 0);
                    }
                }
            }
            call::SPI_BEGIN => {
                self.spi = Some((a[0] as i8, a[1] as i8, a[2] as i8));
                back.0 = 1;
            }
            call::SPI_END => self.spi = None,
            call::SPI_TRANSFER => {
                // a0 a1: what goes out and how long, a2: where what comes back goes, a3: speed, a4: mode.
                let out = self.bytes(a[0], a[1]);
                let (sck, miso, mosi) = self.spi.unwrap_or((-1, -1, -1));
                let hertz = a[3].clamp(1000, 80_000_000);
                let request = SpiRequest {
                    sck,
                    miso,
                    mosi,
                    hertz,
                    mode: a[4] as u8,
                    micros: (self.ticks - self.boot) / TICKS_PER_MICRO,
                };
                let bytes = world.spi(&request, &out);
                if a[2] != 0 {
                    let got = bytes.len().min(out.len());
                    if let Some(room) = self.memory.slice_mut(a[2], got) {
                        room.copy_from_slice(&bytes[..got]);
                    }
                }
                self.ticks += 8 * out.len() as u64 * TICKS_PER_SECOND / u64::from(hertz);
                back.0 = out.len() as u32;
            }
            call::CHIP_INFO => {
                back.0 = match a[0] {
                    0 => {
                        let text = self.chip.model().as_bytes().to_vec();
                        if let Some(room) = self.memory.slice_mut(a[1], (text.len() + 1).min(a[2] as usize)) {
                            let most = room.len() - 1;
                            room[..most].copy_from_slice(&text[..most]);
                            room[most] = 0;
                        }
                        text.len() as u32
                    }
                    1 => self.chip.cores(),
                    2 => self.chip.megahertz(),
                    3 => 4 << 20,
                    4 => {
                        if let Some(room) = self.memory.slice_mut(a[1], 6) {
                            room.copy_from_slice(&self.mac);
                        }
                        6
                    }
                    5 => self.chip.heap(),
                    6 => (self.image.rom_end - crate::cpu::ROM_BASE) + (self.image.ram_end - RAM_BASE - STACK_SIZE),
                    7 => self.crashes,
                    // The second two-wire bus has no pins of its own until a sketch names them.
                    10 | 11 if a[1] == 1 => u32::MAX,
                    10..=18 => self.chip.usual_pin(a[0] - 10) as u32,
                    _ => 0,
                };
            }
            call::RESTART => {
                self.say("\r\nRebooting...\r\n");
                self.halt();
            }
            call::RANDOM => {
                self.random ^= self.random << 13;
                self.random ^= self.random >> 7;
                self.random ^= self.random << 17;
                back.0 = (self.random >> 16) as u32;
            }
            call::NVS_GET => {
                let key = (self.memory.text(a[0], 32), self.memory.text(a[1], 32));
                back.0 = match self.kept.get(&key) {
                    Some(value) => {
                        let got = value.len().min(a[3] as usize);
                        if a[2] != 0 {
                            if let Some(room) = self.memory.slice_mut(a[2], got) {
                                room.copy_from_slice(&value[..got]);
                            }
                        }
                        value.len() as u32
                    }
                    None => u32::MAX,
                };
            }
            call::NVS_SET => {
                let key = (self.memory.text(a[0], 32), self.memory.text(a[1], 32));
                let value = self.bytes(a[2], a[3]);
                back.0 = value.len() as u32;
                if self.kept.get(&key) != Some(&value) {
                    self.kept.insert(key, value);
                    self.kept_version += 1;
                }
            }
            call::NVS_ERASE => {
                let space = self.memory.text(a[0], 32);
                let before = self.kept.len();
                if a[1] == 0 {
                    self.kept.retain(|key, _| key.0 != space);
                } else {
                    let name = self.memory.text(a[1], 32);
                    self.kept.remove(&(space, name));
                }
                back.0 = (before - self.kept.len()) as u32;
                if back.0 != 0 {
                    self.kept_version += 1;
                }
            }
            call::RADIO => {
                // a0: what is asked, a1 a2: two numbers, a3 a4: the bytes given,
                // a5 a6: where the answer goes and how much room there is.
                let room = if a[5] == 0 { 0 } else { (self.cpu.x[16] as usize).min(Self::MOST) };
                if a[0] == crate::air::ask::ROUTINE {
                    self.radio_routine = a[1];
                    self.radio_raised = false;
                } else {
                    if a[0] == crate::air::ask::NEWS {
                        // The routine is fetching its news: it may be asked for again.
                        self.radio_raised = false;
                    }
                    let data = self.bytes(a[3], a[4]);
                    let request = RadioRequest {
                        code: a[0],
                        a: a[1],
                        b: a[2],
                        data: &data,
                        room,
                        micros: self.micros(),
                    };
                    match world.radio(&request) {
                        RadioAnswer::Done(result, bytes) => {
                            let got = bytes.len().min(room);
                            if got > 0 {
                                if let Some(place) = self.memory.slice_mut(a[5], got) {
                                    place.copy_from_slice(&bytes[..got]);
                                }
                            }
                            back = (result as u32, got as u32);
                        }
                        RadioAnswer::Later(micros) => {
                            // The call is made again when the wait is over.
                            self.cpu.pc = self.cpu.pc.wrapping_sub(4);
                            self.threads[self.current].wake = self.ticks + micros.max(1) * TICKS_PER_MICRO;
                            return;
                        }
                    }
                }
            }
            _ => {
                let line = format!("E ({}) kislap: the sketch asked for something this chip does not have (call {number})\r\n", self.micros() / 1000);
                self.say(&line);
                back.0 = u32::MAX;
            }
        }
        self.cpu.x[10] = back.0;
        self.cpu.x[11] = back.1;
        // Whatever changed a pin in here, the sketch did.
        self.acted |= self.changed;
    }

    /// Whether it was the sketch itself that changed what a pin does in the last run.
    pub fn acted(&self) -> bool {
        self.acted
    }

    /// Moves its clock on to `ticks` without running anything: the chip is held up that long.
    pub fn stall(&mut self, ticks: u64) {
        self.ticks = self.ticks.max(ticks);
    }

    /// Seconds since it last started.
    pub fn uptime(&self) -> f64 {
        seconds_of(self.ticks - self.boot)
    }

    /// The function the processor is in, for the curious.
    pub fn place(&self) -> Option<&str> {
        self.image.function_at(self.cpu.pc).map(|(name, _)| name)
    }
}
