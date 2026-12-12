//! The circuit as the user draws it: parts on a grid, wires between grid points, scope probes.

pub use crate::kinds::{CapEnd, CapKind, CoilKind, ResKind};
use kislap_sim::{
    format_si, BjtModel, DeviceKind, DiodeModel, MosModel, OpAmpModel, Waveform,
};
use crate::library::{self, Case, DiodeFamily};
use serde::{Deserialize, Serialize};

pub type PartId = u64;

/// A point of the schematic grid. One grid step stands for 2.54 mm (0.1 inch) in the 3D view.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize,
)]
pub struct P {
    pub x: i32,
    pub y: i32,
}

impl P {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn offset(self, dx: i32, dy: i32) -> Self {
        Self::new(self.x + dx, self.y + dy)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LedColor {
    Red,
    Yellow,
    Green,
    Blue,
    White,
    Orange,
    Pink,
    WarmWhite,
    /// Light that is not seen: what a remote control sends.
    Infrared,
    Ultraviolet,
}

impl LedColor {
    pub const ALL: [LedColor; 10] = [
        LedColor::Red,
        LedColor::Orange,
        LedColor::Yellow,
        LedColor::Green,
        LedColor::Blue,
        LedColor::White,
        LedColor::WarmWhite,
        LedColor::Pink,
        LedColor::Infrared,
        LedColor::Ultraviolet,
    ];

    pub fn name(self) -> &'static str {
        match self {
            LedColor::Red => "Red",
            LedColor::Yellow => "Yellow",
            LedColor::Green => "Green",
            LedColor::Blue => "Blue",
            LedColor::White => "White",
            LedColor::Orange => "Orange",
            LedColor::Pink => "Pink",
            LedColor::WarmWhite => "Warm white",
            LedColor::Infrared => "Infrared (940 nm)",
            LedColor::Ultraviolet => "Ultraviolet (395 nm)",
        }
    }

    /// Forward voltage at 20 mA.
    pub fn forward_volts(self) -> f64 {
        match self {
            LedColor::Red => 1.9,
            LedColor::Yellow => 2.05,
            LedColor::Green => 2.1,
            LedColor::Blue => 3.1,
            LedColor::White => 3.1,
            LedColor::Orange => 2.0,
            LedColor::Pink => 3.1,
            LedColor::WarmWhite => 3.0,
            LedColor::Infrared => 1.25,
            LedColor::Ultraviolet => 3.3,
        }
    }

    /// Colour of the light, linear RGB. Infrared is not seen: the faint red is what a few
    /// such LEDs show of themselves.
    pub fn rgb(self) -> [f32; 3] {
        match self {
            LedColor::Red => [1.0, 0.07, 0.04],
            LedColor::Yellow => [1.0, 0.72, 0.05],
            LedColor::Green => [0.1, 1.0, 0.18],
            LedColor::Blue => [0.08, 0.3, 1.0],
            LedColor::White => [1.0, 0.95, 0.85],
            LedColor::Orange => [1.0, 0.42, 0.03],
            LedColor::Pink => [1.0, 0.32, 0.62],
            LedColor::WarmWhite => [1.0, 0.80, 0.52],
            LedColor::Infrared => [0.16, 0.01, 0.02],
            LedColor::Ultraviolet => [0.42, 0.16, 1.0],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WaveShape {
    Sine,
    Square,
    Triangle,
    Sawtooth,
    /// A carrier whose amplitude follows a tone: an AM radio signal.
    Am,
}

impl WaveShape {
    pub const ALL: [WaveShape; 5] = [
        WaveShape::Sine,
        WaveShape::Square,
        WaveShape::Triangle,
        WaveShape::Sawtooth,
        WaveShape::Am,
    ];

    pub fn name(self) -> &'static str {
        match self {
            WaveShape::Sine => "Sine",
            WaveShape::Square => "Square",
            WaveShape::Triangle => "Triangle",
            WaveShape::Sawtooth => "Sawtooth",
            WaveShape::Am => "AM radio signal",
        }
    }
}

fn default_tone() -> f64 {
    1000.0
}

fn default_depth() -> f64 {
    0.6
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OpAmpType {
    Lm741,
    Lm358,
    Tl072,
    Tl081,
    Lm324,
    Ne5532,
    Mcp6002,
    Lmv358,
    Op07,
    Ca3140,
    Tl071,
    Tl074,
    Tl082,
    Tl084,
    Lm2904,
    Lm833,
    Jrc4558,
    Ne5534,
    Opa2134,
    Lf353,
    Lf356,
    Lmc6482,
    Mcp6001,
    Mcp6004,
    Op27,
    Ad822,
    Lm318,
    Tlc272,
    Ua741,
}

impl OpAmpType {
    pub const ALL: [OpAmpType; 29] = [
        OpAmpType::Lm741,
        OpAmpType::Lm358,
        OpAmpType::Tl072,
        OpAmpType::Tl081,
        OpAmpType::Lm324,
        OpAmpType::Ne5532,
        OpAmpType::Mcp6002,
        OpAmpType::Lmv358,
        OpAmpType::Op07,
        OpAmpType::Ca3140,
        OpAmpType::Tl071,
        OpAmpType::Tl074,
        OpAmpType::Tl082,
        OpAmpType::Tl084,
        OpAmpType::Lm2904,
        OpAmpType::Lm833,
        OpAmpType::Jrc4558,
        OpAmpType::Ne5534,
        OpAmpType::Opa2134,
        OpAmpType::Lf353,
        OpAmpType::Lf356,
        OpAmpType::Lmc6482,
        OpAmpType::Mcp6001,
        OpAmpType::Mcp6004,
        OpAmpType::Op27,
        OpAmpType::Ad822,
        OpAmpType::Lm318,
        OpAmpType::Tlc272,
        OpAmpType::Ua741,
    ];

    pub fn name(self) -> &'static str {
        match self {
            OpAmpType::Lm741 => "LM741",
            OpAmpType::Lm358 => "LM358",
            OpAmpType::Tl072 => "TL072",
            OpAmpType::Tl081 => "TL081",
            OpAmpType::Lm324 => "LM324",
            OpAmpType::Ne5532 => "NE5532",
            OpAmpType::Mcp6002 => "MCP6002",
            OpAmpType::Lmv358 => "LMV358",
            OpAmpType::Op07 => "OP07",
            OpAmpType::Ca3140 => "CA3140",
            OpAmpType::Tl071 => "TL071",
            OpAmpType::Tl074 => "TL074",
            OpAmpType::Tl082 => "TL082",
            OpAmpType::Tl084 => "TL084",
            OpAmpType::Lm2904 => "LM2904",
            OpAmpType::Lm833 => "LM833",
            OpAmpType::Jrc4558 => "JRC4558",
            OpAmpType::Ne5534 => "NE5534",
            OpAmpType::Opa2134 => "OPA2134",
            OpAmpType::Lf353 => "LF353",
            OpAmpType::Lf356 => "LF356",
            OpAmpType::Lmc6482 => "LMC6482",
            OpAmpType::Mcp6001 => "MCP6001",
            OpAmpType::Mcp6004 => "MCP6004",
            OpAmpType::Op27 => "OP27",
            OpAmpType::Ad822 => "AD822",
            OpAmpType::Lm318 => "LM318",
            OpAmpType::Tlc272 => "TLC272",
            OpAmpType::Ua741 => "uA741",
        }
    }

    /// What sets it apart, in a line.
    pub fn about(self) -> &'static str {
        match self {
            OpAmpType::Lm741 => "The classic. Slow, and it needs a supply on both sides of ground.",
            OpAmpType::Lm358 => "Works from one supply; its output reaches ground. Two in a case.",
            OpAmpType::Tl072 => "Fast, with inputs that draw almost nothing. For audio. Two in a case.",
            OpAmpType::Tl081 => "The TL072, one in a case.",
            OpAmpType::Lm324 => "Four LM358s in one case.",
            OpAmpType::Ne5532 => "Low noise and fast: the audio op-amp. Two in a case.",
            OpAmpType::Mcp6002 => "For 3.3 V and 5 V circuits: its output swings from rail to rail.",
            OpAmpType::Lmv358 => "An LM358 for low voltages, with an output that reaches both rails.",
            OpAmpType::Op07 => "Precise: almost no offset. For sensors and measuring. Slow.",
            OpAmpType::Ca3140 => "MOSFET inputs that draw nothing, and an output that reaches ground.",
            OpAmpType::Tl071 => "The TL072, one in a case: the audio op-amp of effects pedals.",
            OpAmpType::Tl074 => "Four TL072s in one case.",
            OpAmpType::Tl082 => "JFET inputs, 4 MHz and fast. Two in a case: filters and sample-and-hold.",
            OpAmpType::Tl084 => "Four TL082s in one case.",
            OpAmpType::Lm2904 => "The LM358 made for cars: the same op-amp, for a wider range of temperature.",
            OpAmpType::Lm833 => "Low noise, 15 MHz. Two in a case: preamplifiers for records and microphones.",
            OpAmpType::Jrc4558 => "The op-amp of the classic overdrive pedals: 3 MHz, two in a case.",
            OpAmpType::Ne5534 => "The NE5532, one in a case, and faster: mixing desks.",
            OpAmpType::Opa2134 => "For audio at its best: FET inputs, 8 MHz, 20 V/µs. Two in a case.",
            OpAmpType::Lf353 => "JFET inputs, 4 MHz. Two in a case: an older twin of the TL082.",
            OpAmpType::Lf356 => "JFET inputs, 5 MHz, and it settles quickly: converters and integrators.",
            OpAmpType::Lmc6482 => "CMOS: inputs and output both reach both rails, on 3 V to 15 V. Two in a case.",
            OpAmpType::Mcp6001 => "The MCP6002, one in a small case: the op-amp beside a 3.3 V microcontroller.",
            OpAmpType::Mcp6004 => "Four MCP6002s in one case.",
            OpAmpType::Op27 => "Precise and quiet, and faster than the OP07: strain gauges, thermocouples.",
            OpAmpType::Ad822 => "FET inputs, one supply, an output that reaches both rails: sensors on a battery. Two in a case.",
            OpAmpType::Lm318 => "Fast: 15 MHz and 70 V/µs, where an LM741 is too slow.",
            OpAmpType::Tlc272 => "CMOS, on one supply from 3 V, with an output that reaches ground. Two in a case.",
            OpAmpType::Ua741 => "The LM741 under its first name.",
        }
    }

    /// Typical values from the datasheets.
    pub fn model(self) -> OpAmpModel {
        // Gain, gain-bandwidth (Hz), slew rate (V/s), input resistance, output resistance,
        // distance from the positive and the negative rail, output current limit, supply
        // current.
        let model = |gain, gbw, slew, rin, rout, drop_high, drop_low, i_limit, i_quiescent| OpAmpModel {
            gain,
            gbw,
            slew,
            rin,
            rout,
            drop_high,
            drop_low,
            i_limit,
            i_quiescent,
            offset: 0.0,
        };
        match self {
            OpAmpType::Lm741 => OpAmpModel::lm741(),
            OpAmpType::Lm358 => OpAmpModel::lm358(),
            OpAmpType::Tl072 => OpAmpModel::tl072(),
            OpAmpType::Tl081 => OpAmpModel::tl072(),
            OpAmpType::Lm324 => model(1e5, 1e6, 0.4e6, 10e6, 100.0, 1.5, 0.02, 0.04, 0.7e-3),
            OpAmpType::Ne5532 => model(1e5, 10e6, 9e6, 300e3, 50.0, 2.0, 2.0, 0.038, 4e-3),
            OpAmpType::Mcp6002 => model(2e5, 1e6, 0.6e6, 1e13, 100.0, 0.025, 0.025, 0.023, 100e-6),
            OpAmpType::Lmv358 => model(1e5, 1e6, 1e6, 1e10, 100.0, 0.1, 0.065, 0.06, 105e-6),
            OpAmpType::Op07 => model(4e5, 0.6e6, 0.3e6, 50e6, 60.0, 2.0, 2.0, 0.03, 2.5e-3),
            OpAmpType::Ca3140 => model(1e5, 4.5e6, 9e6, 1.5e12, 60.0, 2.0, 0.13, 0.04, 4e-3),
            OpAmpType::Tl071 => OpAmpModel::tl072(),
            OpAmpType::Tl074 => OpAmpModel::tl072(),
            OpAmpType::Tl082 => model(2e5, 4e6, 13e6, 1e12, 100.0, 1.5, 1.5, 0.04, 1.4e-3),
            OpAmpType::Tl084 => model(2e5, 4e6, 13e6, 1e12, 100.0, 1.5, 1.5, 0.04, 1.4e-3),
            OpAmpType::Lm2904 => OpAmpModel::lm358(),
            OpAmpType::Lm833 => model(3e5, 15e6, 7e6, 175e3, 40.0, 1.5, 1.5, 0.04, 2.5e-3),
            OpAmpType::Jrc4558 => model(1e5, 3e6, 1e6, 5e6, 75.0, 1.5, 1.5, 0.04, 1.75e-3),
            OpAmpType::Ne5534 => model(1e5, 10e6, 13e6, 100e3, 50.0, 2.0, 2.0, 0.038, 4e-3),
            OpAmpType::Opa2134 => model(1e6, 8e6, 20e6, 1e13, 10.0, 1.0, 1.0, 0.04, 4e-3),
            OpAmpType::Lf353 => model(1e5, 4e6, 13e6, 1e12, 100.0, 1.5, 1.5, 0.03, 1.8e-3),
            OpAmpType::Lf356 => model(2e5, 5e6, 12e6, 1e12, 100.0, 2.0, 2.0, 0.025, 5e-3),
            OpAmpType::Lmc6482 => model(6e5, 1.5e6, 1.3e6, 1e13, 100.0, 0.02, 0.02, 0.02, 0.5e-3),
            OpAmpType::Mcp6001 => model(2e5, 1e6, 0.6e6, 1e13, 100.0, 0.025, 0.025, 0.023, 100e-6),
            OpAmpType::Mcp6004 => model(2e5, 1e6, 0.6e6, 1e13, 100.0, 0.025, 0.025, 0.023, 100e-6),
            OpAmpType::Op27 => model(1.8e6, 8e6, 2.8e6, 6e6, 70.0, 2.0, 2.0, 0.03, 3e-3),
            OpAmpType::Ad822 => model(1e6, 1.8e6, 3e6, 1e13, 100.0, 0.03, 0.01, 0.015, 0.7e-3),
            OpAmpType::Lm318 => model(2e5, 15e6, 70e6, 3e6, 50.0, 2.0, 2.0, 0.02, 5e-3),
            OpAmpType::Tlc272 => model(2.3e4, 1.7e6, 3.6e6, 1e12, 100.0, 1.2, 0.05, 0.03, 1.4e-3),
            OpAmpType::Ua741 => OpAmpModel::lm741(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PartKind {
    Ground,
    /// A name for the wire it is on. Every label of the same name is one net, as if a
    /// wire joined them: what is far apart on the drawing need not be crossed by wires.
    /// Capital letters count. Its one pin is the wire it names.
    Label { name: String },
    /// A DC source with internal resistance. Pins: +, -.
    Battery { volts: f64, ohms: f64 },
    /// A function generator with its output impedance. Pins: +, -.
    FunctionGen {
        shape: WaveShape,
        amplitude: f64,
        offset: f64,
        freq: f64,
        duty: f64,
        ohms: f64,
        /// For an AM signal: the tone it carries, Hz, and how deeply, 0 to 1.
        #[serde(default = "default_tone")]
        tone: f64,
        #[serde(default = "default_depth")]
        depth: f64,
    },
    /// `make` is what it is made of: see [`crate::kinds`].
    Resistor {
        ohms: f64,
        watts: f64,
        #[serde(default)]
        make: ResKind,
    },
    /// Pins: +, -. `volts` is the voltage rating, `make` what it is made of.
    Capacitor {
        farads: f64,
        polarized: bool,
        volts: f64,
        #[serde(default)]
        make: CapKind,
    },
    /// A capacitor that is turned, as in the tuning of a radio: `turn` runs from 0 (a
    /// twentieth of `farads`) to 1 (all of it).
    VarCap { farads: f64, turn: f64 },
    /// A resistor that answers to the world: to light, in lux, or to its own temperature, in
    /// °C. `level` is that light or that temperature.
    Sensor { sense: Sense, level: f64 },
    /// `ohms` is the resistance of its wire, `make` how it is made.
    Inductor {
        henries: f64,
        ohms: f64,
        #[serde(default)]
        make: CoilKind,
    },
    /// Pins: anode, cathode. `part` is its number in the library.
    Diode { part: String },
    Zener { volts: f64 },
    Led { color: LedColor },
    Switch { closed: bool },
    PushButton { pressed: bool },
    /// Pins: A, B, wiper.
    Potentiometer { ohms: f64, wiper: f64 },
    /// Pins: collector, base, emitter. `part` is its number in the library.
    Npn { part: String },
    Pnp { part: String },
    /// Pins: drain, gate, source.
    Nmos { part: String },
    Pmos { part: String },
    /// Pins: IN+, IN-, OUT, V+, V-.
    OpAmp { model: OpAmpType },
    /// Pins: +, -. A real meter: 10 MΩ across its terminals.
    Voltmeter,
    /// Pins: in, out. A real meter: 0.1 Ω in series.
    Ammeter,
    /// An infrared LED and a phototransistor side by side, looking the same way: what comes
    /// back from a thing in front of them lets current through the transistor. `near` runs
    /// from 0 (nothing in front) to 1 (a white card as close as it sees best).
    /// Pins: anode, cathode, collector, emitter.
    IrPair { near: f64 },
    /// An Arduino Nano: an ATmega328P that runs real firmware. Pins: D13 down to D2, 5V,
    /// GND, A0 to A5, RST and VIN. They are laid out as a schematic has them, not as the
    /// board does: what goes in on the left, what comes out on the right, the supply above
    /// and ground below. `usb` is whether its cable is in: out, the board runs on what the
    /// circuit gives its 5V pin or its VIN pin, and on nothing if that is nothing.
    Board {
        firmware: Firmware,
        #[serde(default = "plugged")]
        usb: bool,
    },
    /// A 128 by 64 OLED display on the two-wire bus. Pins: GND, VCC, SCL, SDA.
    Oled,
    /// An ATtiny85, as it comes: its eight legs in the order they are numbered. `flash` is
    /// what is in its program memory, as a HEX file, and nothing while it is new; `fuses`
    /// are low, high and extended; `sketch` is what waits to be sent to it.
    Tiny {
        #[serde(default)]
        flash: Option<String>,
        #[serde(default = "new_fuses")]
        fuses: [u8; 3],
        sketch: Firmware,
    },
    /// A PIC16F877A or a PIC16F84A, its legs in the order they are numbered. `flash` is
    /// what a programmer has written into it, and nothing while it is new.
    Pic {
        model: PicModel,
        #[serde(default)]
        flash: Option<String>,
        /// Taken out of its circuit and put into the socket of a programming seat.
        #[serde(default)]
        away: bool,
    },
    /// The programmer of a PIC: a PICkit 3, or a mikroProg. Pins, in the order of the
    /// PICkit's six: VPP (to MCLR), VDD, GND, PGD, PGC, and PGM, which is left unused.
    /// `model` is the chip chosen in the programmer's software, `program` the HEX file loaded
    /// into it, and `power` whether the programmer supplies the chip.
    Programmer {
        model: PicModel,
        program: Firmware,
        #[serde(default)]
        tool: ProgTool,
        #[serde(default)]
        power: bool,
    },
    /// The seat a PICkit plugs into: a board with a forty-pin lever socket for the chip and
    /// jumpers that are set by how many legs the chip has. Pins: the six of the PICkit.
    /// `chip` is the PIC of the circuit that is in the socket, `row` the row of the socket
    /// its leg 1 is in (1 at the lever), `j1` where the cap of J1 is (1, 2 or 3), and
    /// `straps` which of J2 to J7 have been moved from 2-3 to 1-2, a bit for each.
    Seat {
        #[serde(default)]
        chip: Option<(PartId, PicModel)>,
        row: u8,
        j1: u8,
        #[serde(default)]
        straps: u8,
    },
    /// A quartz crystal: the clock of a chip that has none of its own.
    Crystal { hertz: f64 },
    /// A buzzer. An active one makes its own tone when it is given its voltage; a passive
    /// one sounds at whatever frequency it is driven with. `smd` is the small one that is
    /// soldered flat. Pins: +, -.
    Buzzer { active: bool, smd: bool },
    /// A board of the ESP32 family, by its name in the catalogue of `esp.rs`. It runs a
    /// sketch as the compiler of the Arduino IDE makes it: `firmware.hex` is that program
    /// (an ELF file, as text) when the sketch is not one that comes with Kislap. `usb` is
    /// whether its cable is in, as for the Arduino.
    Esp {
        board: String,
        firmware: Firmware,
        #[serde(default = "plugged")]
        usb: bool,
    },
    /// A part of the catalogue of `units.rs`, by its number: a regulator, a 555, a relay, a
    /// bridge, a transformer. `set` is what has been set on it, for one that can be set.
    Unit {
        number: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        set: Vec<f64>,
    },
}

/// The fuses of an ATtiny85 as it comes from the shop: its own oscillator, divided by eight.
/// A board comes with its cable in: that is how every circuit drawn before the cable
/// could be pulled was meant.
pub fn plugged() -> bool {
    true
}

pub fn new_fuses() -> [u8; 3] {
    [0x62, 0xDF, 0xFF]
}

/// Which programmer of PICs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProgTool {
    /// Microchip's PICkit 3, worked from MPLAB IPE.
    #[default]
    Pickit3,
    /// MikroElektronika's mikroProg, worked from mikroProg Suite for PIC.
    MikroProg,
}

impl ProgTool {
    pub const ALL: [ProgTool; 2] = [ProgTool::Pickit3, ProgTool::MikroProg];

    pub fn name(self) -> &'static str {
        match self {
            ProgTool::Pickit3 => "PICkit 3",
            ProgTool::MikroProg => "mikroProg",
        }
    }

    /// The program on the computer that works it.
    pub fn software(self) -> &'static str {
        match self {
            ProgTool::Pickit3 => "MPLAB IPE",
            ProgTool::MikroProg => "mikroProg Suite for PIC",
        }
    }
}

/// One of the five wires of in-circuit programming, in the order of a PICkit's pins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    Vpp,
    Vdd,
    Ground,
    Data,
    Clock,
}

impl Signal {
    /// Which pin of the programmer, and of the seat's header, carries it.
    pub fn pin(self) -> usize {
        match self {
            Signal::Vpp => 0,
            Signal::Vdd => 1,
            Signal::Ground => 2,
            Signal::Data => 3,
            Signal::Clock => 4,
        }
    }
}

/// The rows of the seat's socket that its two marks point at: leg 1 of a chip with 28 or 40
/// legs goes to the first, at the lever; leg 1 of one with 8, 14, 18 or 20 to the second.
pub const SEAT_ROW_LARGE: u8 = 1;
pub const SEAT_ROW_SMALL: u8 = 11;

/// Where the seat wants a chip with so many legs: the row for its leg 1, and the place of
/// the cap of J1. J2 to J7 stay on 2-3 for all of them.
pub fn seat_setting(legs: usize) -> (u8, u8) {
    if legs >= 28 {
        (SEAT_ROW_LARGE, 3)
    } else {
        (SEAT_ROW_SMALL, 2)
    }
}

/// Which pin of the forty-pin socket a leg of a chip is in, with its leg 1 in `row`: the
/// socket's pins are numbered as a forty-leg chip's are, down one side and up the other.
/// Nothing if the chip sticks out past the end of the socket.
pub fn seat_socket_pin(row: u8, legs: usize, leg: usize) -> Option<usize> {
    let (row, half) = (usize::from(row), legs / 2);
    if row == 0 || row + half > 21 || leg == 0 || leg > legs {
        return None;
    }
    Some(if leg <= half {
        row - 1 + leg
    } else {
        // Opposite the leg it faces across the chip.
        41 - (row - 1 + (legs + 1 - leg))
    })
}

/// What the seat puts on a pin of its socket, with the cap of J1 at `j1` and `straps` saying
/// which of J2 to J7 have been moved. The supply, ground, data and clock go to every pin
/// where one of the chips it is made for has them; only the 13 V of VPP is sent to one pin
/// alone, chosen by J1, because it would harm any other.
pub fn seat_signal(socket_pin: usize, j1: u8, straps: u8) -> Option<Signal> {
    let high = match j1 {
        3 => 1,
        2 => 14,
        _ => 24,
    };
    if socket_pin == high {
        return Some(Signal::Vpp);
    }
    // With a cap of J2 to J7 moved, the board is set for one of the odd chips (a PIC10F,
    // a PIC16F57 or a PIC16F59), and the usual ones are not reached.
    if straps != 0 {
        return None;
    }
    match socket_pin {
        11 | 32 | 26 => Some(Signal::Vdd),
        12 | 31 | 30 | 15 => Some(Signal::Ground),
        40 | 29 | 25 => Some(Signal::Data),
        39 | 28 | 24 => Some(Signal::Clock),
        _ => None,
    }
}

/// Which PIC.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PicModel {
    #[default]
    P16F877A,
    P16F84A,
}

impl PicModel {
    pub const ALL: [PicModel; 2] = [PicModel::P16F877A, PicModel::P16F84A];

    pub fn kind(self) -> kislap_pic::Kind {
        match self {
            PicModel::P16F877A => kislap_pic::Kind::P16F877A,
            PicModel::P16F84A => kislap_pic::Kind::P16F84A,
        }
    }

    pub fn name(self) -> &'static str {
        self.kind().name()
    }

    /// The legs a programmer's five wires go to: MCLR, the supply, ground, PGD and PGC.
    /// They are different legs on chips with different numbers of legs.
    pub fn programming_legs(self) -> [(&'static str, &'static [u8]); 5] {
        match self {
            PicModel::P16F877A => [("VPP", &[1]), ("VDD", &[11, 32]), ("GND", &[12, 31]), ("PGD", &[40]), ("PGC", &[39])],
            PicModel::P16F84A => [("VPP", &[4]), ("VDD", &[14]), ("GND", &[5]), ("PGD", &[13]), ("PGC", &[12])],
        }
    }
}

/// How a buzzer sounds: the frequency it is made for, in hertz.
/// The voltage, the right way round, at which the oscillator of an active buzzer starts.
/// It is made for five volts, and is as loud as it gets there.
pub const BUZZER_STARTS: f64 = 1.5;

pub fn buzzer_hertz(smd: bool) -> f64 {
    if smd {
        2700.0
    } else {
        2300.0
    }
}

/// The program a board runs: one that is built in, by its name, or one loaded from a `.hex`
/// file, which is then kept in the circuit so that the circuit is whole wherever it goes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Firmware {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hex: Option<String>,
    /// The sketch it was compiled from, when it was written in Kislap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The other files of the sketch's folder, each with its name: headers and the like.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<(String, String)>,
}

impl Firmware {
    pub fn built_in(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            hex: None,
            source: None,
            files: Vec::new(),
        }
    }
}

/// The pins of the board, in the order the part has them, as an Arduino numbers them: D13
/// down to D2, then the two for the supply (which have no number), then A0 to A5 as 14 to
/// 19, then its reset pin and the pin its regulator is fed at.
pub const BOARD_PINS: [Option<u8>; 22] = [
    Some(13),
    Some(12),
    Some(11),
    Some(10),
    Some(9),
    Some(8),
    Some(7),
    Some(6),
    Some(5),
    Some(4),
    Some(3),
    Some(2),
    None,
    None,
    Some(14),
    Some(15),
    Some(16),
    Some(17),
    Some(18),
    Some(19),
    None,
    None,
];
/// Where the board's 5 V, ground and reset pins are among its pins, and the pin that
/// feeds its regulator.
pub const BOARD_5V: usize = 12;
pub const BOARD_GND: usize = 13;
pub const BOARD_RST: usize = 20;
pub const BOARD_VIN: usize = 21;

/// What a sensor answers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sense {
    /// A light-dependent resistor of cadmium sulphide, such as the GL5528.
    Light,
    /// A thermistor whose resistance falls as it warms: 10 kΩ at 25 °C, B = 3950 K.
    Heat,
}

impl Sense {
    /// The resistance at a light, in lux, or at a temperature, in °C.
    pub fn ohms(self, level: f64) -> f64 {
        match self {
            // 10 kΩ at 10 lux, and a slope of 0.7 on paper ruled in logarithms both ways.
            Sense::Light => 10_000.0 * (level.clamp(0.05, 100_000.0) / 10.0).powf(-0.7),
            Sense::Heat => {
                let kelvin = level.clamp(-55.0, 150.0) + 273.15;
                10_000.0 * (3950.0 * (1.0 / kelvin - 1.0 / 298.15)).exp()
            }
        }
    }

    /// The least and the most of what it answers to that the sliders offer.
    pub fn range(self) -> (f64, f64) {
        match self {
            Sense::Light => (0.1, 1000.0),
            Sense::Heat => (-10.0, 110.0),
        }
    }
}

pub struct PinDef {
    pub x: i32,
    pub y: i32,
    pub name: &'static str,
}

pub const fn pin(x: i32, y: i32, name: &'static str) -> PinDef {
    PinDef { x, y, name }
}

const PINS_GROUND: [PinDef; 1] = [pin(0, 0, "GND")];
const PINS_LABEL: [PinDef; 1] = [pin(0, 0, "wire")];
/// The name a label has on its tile: one that is placed with it is given its own
/// designator for a name, so that two new labels are not joined before they are named.
pub const LABEL_NEW: &str = "NET";
/// How large the letters of a label are, in squares of the grid, and how wide each is:
/// they are of the face in which every letter is as wide as every other.
pub const LABEL_LETTERS: f32 = 0.62;
pub const LABEL_LETTER_WIDTH: f32 = 0.6 * LABEL_LETTERS;
/// Where the flag of a label begins to be as high as its letters, from its pin.
pub const LABEL_NECK: f32 = 0.5;

/// How long the flag of a label is, from its pin to its far end, in squares.
pub fn label_length(name: &str) -> f32 {
    LABEL_NECK + 0.3 + LABEL_LETTER_WIDTH * name.trim().chars().count().max(1) as f32 + 0.3
}
const PINS_POLAR: [PinDef; 2] = [pin(-2, 0, "+"), pin(2, 0, "-")];
const PINS_PLAIN: [PinDef; 2] = [pin(-2, 0, "A"), pin(2, 0, "B")];
const PINS_DIODE: [PinDef; 2] = [pin(-2, 0, "anode"), pin(2, 0, "cathode")];
const PINS_POT: [PinDef; 3] = [pin(-2, 0, "A"), pin(2, 0, "B"), pin(0, -2, "wiper")];
const PINS_NPN: [PinDef; 3] = [
    pin(1, -2, "collector"),
    pin(-2, 0, "base"),
    pin(1, 2, "emitter"),
];
const PINS_PNP: [PinDef; 3] = [
    pin(1, 2, "collector"),
    pin(-2, 0, "base"),
    pin(1, -2, "emitter"),
];
const PINS_NMOS: [PinDef; 3] = [pin(1, -2, "drain"), pin(-2, 0, "gate"), pin(1, 2, "source")];
const PINS_PMOS: [PinDef; 3] = [pin(1, 2, "drain"), pin(-2, 0, "gate"), pin(1, -2, "source")];
const PINS_IR: [PinDef; 4] = [
    pin(-2, -1, "anode"),
    pin(-2, 1, "cathode"),
    pin(2, -1, "collector"),
    pin(2, 1, "emitter"),
];
pub const PINS_OLED: [PinDef; 4] = [pin(-3, -4, "GND"), pin(-1, -4, "VCC"), pin(1, -4, "SCL"), pin(3, -4, "SDA")];
pub const PINS_BOARD: [PinDef; 22] = [
    // Down the right side, a grid step apart as on the board itself: what a program
    // switches and reads as on or off.
    pin(5, -6, "D13"),
    pin(5, -5, "D12"),
    pin(5, -4, "D11"),
    pin(5, -3, "D10"),
    pin(5, -2, "D9"),
    pin(5, -1, "D8"),
    pin(5, 0, "D7"),
    pin(5, 1, "D6"),
    pin(5, 2, "D5"),
    pin(5, 3, "D4"),
    pin(5, 4, "D3"),
    pin(5, 5, "D2"),
    // The supply at the top and ground at the bottom, as schematics have them.
    pin(2, -10, "5V"),
    pin(0, 8, "GND"),
    // Down the left side, what measures a voltage. A4 and A5 are also the two wires of
    // the bus a display is on.
    pin(-5, 5, "A0"),
    pin(-5, 3, "A1"),
    pin(-5, 1, "A2"),
    pin(-5, -1, "A3"),
    pin(-5, -3, "A4"),
    pin(-5, -5, "A5"),
    // Its reset pin: pulled low, the program starts again. A capacitor from here to ground
    // keeps the board from being reset when a port is opened.
    pin(-2, -10, "RST"),
    // What feeds its regulator: 7 to 12 V here, and the board makes its 5 V of it. It
    // comes in at the foot of the left side, next to ground as on the board itself.
    pin(-5, 6, "VIN"),
];
/// The legs of an ATtiny85 as they are numbered, from the dot round: 1 to 4 down the left, 5 to 8 up the right.
pub const PINS_TINY: [PinDef; 8] = [
    pin(-4, -3, "RST"),
    pin(-4, -1, "PB3"),
    pin(-4, 1, "PB4"),
    pin(-4, 3, "GND"),
    pin(4, 3, "PB0"),
    pin(4, 1, "PB1"),
    pin(4, -1, "PB2"),
    pin(4, -3, "VCC"),
];
/// The pin of a board, as an Arduino numbers it, that each leg of an ATtiny85 is to a sketch.
pub const TINY_PINS: [Option<u8>; 8] = [Some(5), Some(3), Some(4), None, Some(0), Some(1), Some(2), None];
pub const TINY_RESET: usize = 0;
pub const TINY_GND: usize = 3;
pub const TINY_VCC: usize = 7;
/// The forty legs of a PIC16F877A: 1 to 20 down the left, 21 to 40 up the right.
pub const PINS_PIC40: [PinDef; 40] = [
    pin(-6, -10, "MCLR"),
    pin(-6, -9, "RA0"),
    pin(-6, -8, "RA1"),
    pin(-6, -7, "RA2"),
    pin(-6, -6, "RA3"),
    pin(-6, -5, "RA4"),
    pin(-6, -4, "RA5"),
    pin(-6, -3, "RE0"),
    pin(-6, -2, "RE1"),
    pin(-6, -1, "RE2"),
    pin(-6, 0, "VDD"),
    pin(-6, 1, "VSS"),
    pin(-6, 2, "OSC1"),
    pin(-6, 3, "OSC2"),
    pin(-6, 4, "RC0"),
    pin(-6, 5, "RC1"),
    pin(-6, 6, "RC2"),
    pin(-6, 7, "RC3"),
    pin(-6, 8, "RD0"),
    pin(-6, 9, "RD1"),
    pin(6, 9, "RD2"),
    pin(6, 8, "RD3"),
    pin(6, 7, "RC4"),
    pin(6, 6, "RC5"),
    pin(6, 5, "RC6"),
    pin(6, 4, "RC7"),
    pin(6, 3, "RD4"),
    pin(6, 2, "RD5"),
    pin(6, 1, "RD6"),
    pin(6, 0, "RD7"),
    pin(6, -1, "VSS"),
    pin(6, -2, "VDD"),
    pin(6, -3, "RB0"),
    pin(6, -4, "RB1"),
    pin(6, -5, "RB2"),
    pin(6, -6, "RB3"),
    pin(6, -7, "RB4"),
    pin(6, -8, "RB5"),
    pin(6, -9, "RB6"),
    pin(6, -10, "RB7"),
];
/// The eighteen legs of a PIC16F84A: 1 to 9 down the left, 10 to 18 up the right.
pub const PINS_PIC18: [PinDef; 18] = [
    pin(-5, -4, "RA2"),
    pin(-5, -3, "RA3"),
    pin(-5, -2, "RA4"),
    pin(-5, -1, "MCLR"),
    pin(-5, 0, "VSS"),
    pin(-5, 1, "RB0"),
    pin(-5, 2, "RB1"),
    pin(-5, 3, "RB2"),
    pin(-5, 4, "RB3"),
    pin(5, 4, "RB4"),
    pin(5, 3, "RB5"),
    pin(5, 2, "RB6"),
    pin(5, 1, "RB7"),
    pin(5, 0, "VDD"),
    pin(5, -1, "OSC2"),
    pin(5, -2, "OSC1"),
    pin(5, -3, "RA0"),
    pin(5, -4, "RA1"),
];
/// The six pins of a PIC programmer, in the order of a PICkit's: the arrow on its case
/// points at the first. The sixth is for low-voltage programming, and is left unused.
pub const PINS_PROG: [PinDef; 6] = [
    pin(5, -2, "VPP"),
    pin(5, -1, "VDD"),
    pin(5, 0, "GND"),
    pin(5, 1, "PGD"),
    pin(5, 2, "PGC"),
    pin(5, 3, "PGM"),
];
pub const PROG_GND: usize = 2;
/// The header of the programming seat: the same six, where the PICkit plugs in. A seat
/// thirteen squares to the right of a PICkit is plugged into it.
pub const PINS_SEAT: [PinDef; 6] = [
    pin(-8, -2, "VPP"),
    pin(-8, -1, "VDD"),
    pin(-8, 0, "GND"),
    pin(-8, 1, "PGD"),
    pin(-8, 2, "PGC"),
    pin(-8, 3, "PGM"),
];
const PINS_OPAMP: [PinDef; 5] = [
    pin(-3, 1, "IN+"),
    pin(-3, -1, "IN-"),
    pin(3, 0, "OUT"),
    pin(0, -2, "V+"),
    pin(0, 2, "V-"),
];

/// How a part heats up: thermal resistance to the surrounding air, the temperature it is rated
/// for and the temperature at which it is destroyed. These are typical values for through-hole
/// parts and give an indication, not a thermal design.
#[derive(Clone, Copy, Debug)]
pub struct Thermal {
    pub kelvin_per_watt: f64,
    pub rated_c: f64,
    pub fail_c: f64,
}

pub const AMBIENT_C: f64 = 25.0;
/// The coldest and the warmest a room can be made, °C.
pub const ROOM_COLDEST: f64 = -40.0;
pub const ROOM_WARMEST: f64 = 85.0;

fn default_room() -> f64 {
    AMBIENT_C
}

impl PartKind {
    pub fn diode(part: &str) -> Self {
        PartKind::Diode {
            part: part.to_owned(),
        }
    }

    pub fn npn(part: &str) -> Self {
        PartKind::Npn {
            part: part.to_owned(),
        }
    }

    pub fn pnp(part: &str) -> Self {
        PartKind::Pnp {
            part: part.to_owned(),
        }
    }

    pub fn nmos(part: &str) -> Self {
        PartKind::Nmos {
            part: part.to_owned(),
        }
    }

    pub fn pmos(part: &str) -> Self {
        PartKind::Pmos {
            part: part.to_owned(),
        }
    }

    /// A label that names the wire it is on.
    pub fn label(name: &str) -> Self {
        PartKind::Label { name: name.to_owned() }
    }

    /// A part of the catalogue of `units.rs`, by its number.
    pub fn unit(number: &str) -> Self {
        PartKind::Unit {
            number: number.to_owned(),
            set: Vec::new(),
        }
    }

    /// What the catalogue of `units.rs` says of this part, if it is one of its parts.
    pub fn unit_def(&self) -> Option<&'static crate::units::UnitDef> {
        match self {
            PartKind::Unit { number, .. } => Some(crate::units::def(number)),
            _ => None,
        }
    }

    /// The case of a part from the library.
    pub fn case(&self) -> Option<Case> {
        match self {
            PartKind::Diode { part } => Some(library::diode(part).case),
            PartKind::Npn { part } => Some(library::transistor(part, true).case),
            PartKind::Pnp { part } => Some(library::transistor(part, false).case),
            PartKind::Nmos { part } => Some(library::mosfet(part, true).case),
            PartKind::Pmos { part } => Some(library::mosfet(part, false).case),
            _ => None,
        }
    }

    /// Whether this part is also made to be soldered flat on the board.
    pub fn takes_chip(&self) -> bool {
        matches!(
            self,
            PartKind::Resistor { .. }
                | PartKind::Capacitor { polarized: false, .. }
                | PartKind::Inductor { .. }
                | PartKind::Led { .. }
                | PartKind::Diode { .. }
                | PartKind::Zener { .. }
        )
    }

    /// The capacitance of a variable capacitor at a turn of its shaft.
    pub fn var_cap_farads(farads: f64, turn: f64) -> f64 {
        farads * (0.05 + 0.95 * turn.clamp(0.0, 1.0))
    }

    pub fn title(&self) -> &'static str {
        match self {
            PartKind::Ground => "Ground",
            PartKind::Label { .. } => "Net label",
            PartKind::Battery { .. } => "DC source",
            PartKind::FunctionGen { .. } => "Function generator",
            PartKind::Resistor { .. } => "Resistor",
            PartKind::Capacitor {
                polarized: true, ..
            } => "Electrolytic capacitor",
            PartKind::Capacitor { .. } => "Capacitor",
            PartKind::VarCap { .. } => "Variable capacitor",
            PartKind::Sensor { sense: Sense::Light, .. } => "Light sensor (LDR)",
            PartKind::Sensor { sense: Sense::Heat, .. } => "Thermistor",
            PartKind::IrPair { .. } => "Infrared sensor",
            PartKind::Board { .. } => "Arduino Nano",
            PartKind::Esp { board, .. } => crate::esp::board(board).title,
            PartKind::Oled => "OLED display",
            PartKind::Tiny { .. } => "ATtiny85",
            PartKind::Pic { model: PicModel::P16F877A, .. } => "PIC16F877A",
            PartKind::Pic { model: PicModel::P16F84A, .. } => "PIC16F84A",
            PartKind::Programmer { tool: ProgTool::Pickit3, .. } => "PICkit 3",
            PartKind::Programmer { .. } => "mikroProg",
            PartKind::Seat { .. } => "Programming seat",
            PartKind::Crystal { .. } => "Crystal",
            PartKind::Buzzer { active: true, .. } => "Active buzzer",
            PartKind::Buzzer { active: false, .. } => "Passive buzzer",
            PartKind::Inductor { .. } => "Inductor",
            PartKind::Diode { part } => match library::diode(part).family {
                DiodeFamily::Signal => "Diode",
                DiodeFamily::Rectifier => "Rectifier diode",
                DiodeFamily::Schottky => "Schottky diode",
                DiodeFamily::Germanium => "Germanium diode",
            },
            PartKind::Zener { .. } => "Zener diode",
            PartKind::Led { .. } => "LED",
            PartKind::Switch { .. } => "Switch",
            PartKind::PushButton { .. } => "Push button",
            PartKind::Potentiometer { .. } => "Potentiometer",
            PartKind::Npn { .. } => "NPN transistor",
            PartKind::Pnp { .. } => "PNP transistor",
            PartKind::Nmos { .. } => "N-channel MOSFET",
            PartKind::Pmos { .. } => "P-channel MOSFET",
            PartKind::OpAmp { .. } => "Op-amp",
            PartKind::Voltmeter => "Voltmeter",
            PartKind::Ammeter => "Ammeter",
            PartKind::Unit { number, .. } => crate::units::def(number).title(),
        }
    }

    /// What the part does, in words for someone who has never used one.
    pub fn plain(&self) -> &'static str {
        match self {
            PartKind::Ground => "The zero-volt reference. Every circuit needs one.",
            PartKind::Label { .. } => "A name for the wire it is on. Wires that carry the same name are joined, however far apart they are drawn.",
            PartKind::Battery { .. } => "Supplies a steady voltage, like a battery.",
            PartKind::FunctionGen { .. } => {
                "Makes a repeating signal: a sine, square, triangle or sawtooth wave."
            }
            PartKind::Resistor { .. } => "Limits how much current flows.",
            PartKind::Capacitor {
                polarized: true, ..
            } => "A larger capacitor, with a plus side and a minus side.",
            PartKind::Capacitor { .. } => {
                "Stores a little charge. Blocks a steady current and lets changes through."
            }
            PartKind::VarCap { .. } => {
                "A capacitor you can turn. With a coil it tunes a radio to a station."
            }
            PartKind::Sensor { sense: Sense::Light, .. } => {
                "A resistor that light opens: hundreds of kilohms in the dark, hundreds of ohms in the sun."
            }
            PartKind::Sensor { sense: Sense::Heat, .. } => {
                "A resistor that heat opens: 10 kΩ at 25 °C, and less the warmer it is."
            }
            PartKind::IrPair { .. } => {
                "An infrared LED and a phototransistor side by side. What comes back from a thing in front of them lets current through."
            }
            PartKind::Board { .. } => {
                "A small computer on a board. It runs a real Arduino program, and its pins switch, measure and talk."
            }
            PartKind::Esp { board, .. } => crate::esp::board(board).about,
            PartKind::Oled => "A small screen, 128 points by 64, that a board draws on over two wires.",
            PartKind::Tiny { .. } => {
                "A whole computer in eight legs. It comes empty: an Arduino, wired to it as a programmer, puts a sketch into it."
            }
            PartKind::Pic { model: PicModel::P16F877A, .. } => {
                "A microcontroller with forty legs and five ports. It comes empty: a programmer writes a program into it over three wires."
            }
            PartKind::Pic { .. } => {
                "A small microcontroller with eighteen legs and two ports. It comes empty: a programmer writes a program into it."
            }
            PartKind::Programmer { tool: ProgTool::Pickit3, .. } => {
                "Microchip's programmer for PICs. It writes a HEX file into a chip through five wires, as MPLAB IPE tells it to."
            }
            PartKind::Programmer { .. } => {
                "The mikroProg: it writes a HEX file into a PIC through five wires, as mikroProg Suite tells it to."
            }
            PartKind::Seat { .. } => {
                "The board a PICkit plugs into. The chip goes into its lever socket, and its jumpers are set by how many legs the chip has."
            }
            PartKind::Crystal { .. } => "A slice of quartz that rings at one frequency: the clock of a chip that has none of its own.",
            PartKind::Buzzer { active: true, .. } => "Makes its own tone as soon as it is given its voltage. It has a plus side.",
            PartKind::Buzzer { active: false, .. } => "A small speaker: it sounds at whatever frequency it is driven with.",
            PartKind::Inductor { .. } => "A coil. It resists changes in current.",
            PartKind::Diode { .. } => "Lets current through one way only.",
            PartKind::Zener { .. } => "A diode that holds a fixed voltage when put in backwards.",
            PartKind::Led { .. } => "A diode that lights up. It needs a resistor in series.",
            PartKind::Switch { .. } => "Opens and closes a path. Click it to throw it.",
            PartKind::PushButton { .. } => "Closes a path for as long as you hold it.",
            PartKind::Potentiometer { .. } => "A resistor you can turn.",
            PartKind::Npn { .. } | PartKind::Pnp { .. } => {
                "A small current into its base switches a much larger one."
            }
            PartKind::Nmos { .. } | PartKind::Pmos { .. } => {
                "A switch that a voltage on its gate turns on."
            }
            PartKind::OpAmp { .. } => "An amplifier. Two resistors set how much it amplifies.",
            PartKind::Voltmeter => "Shows the voltage between its two ends.",
            PartKind::Ammeter => "Shows the current flowing through it.",
            PartKind::Unit { number, .. } => crate::units::def(number).plain(),
        }
    }

    /// The letters a designator starts with: R1, C2, Q3.
    pub fn prefix(&self) -> &'static str {
        match self {
            PartKind::Ground => "GND",
            PartKind::Label { .. } => LABEL_NEW,
            PartKind::Battery { .. } => "BT",
            PartKind::FunctionGen { .. } => "VG",
            PartKind::Resistor { .. } => "R",
            PartKind::Sensor { sense: Sense::Light, .. } => "LDR",
            PartKind::Sensor { sense: Sense::Heat, .. } => "TH",
            PartKind::IrPair { .. } => "IR",
            PartKind::Board { .. } => "A",
            PartKind::Oled => "DS",
            PartKind::Tiny { .. } | PartKind::Pic { .. } | PartKind::Esp { .. } => "U",
            PartKind::Programmer { .. } => "PG",
            PartKind::Seat { .. } => "ZIF",
            PartKind::Crystal { .. } => "X",
            PartKind::Buzzer { .. } => "BZ",
            PartKind::Capacitor { .. } | PartKind::VarCap { .. } => "C",
            PartKind::Inductor { .. } => "L",
            PartKind::Diode { .. } | PartKind::Zener { .. } => "D",
            PartKind::Led { .. } => "LED",
            PartKind::Switch { .. } | PartKind::PushButton { .. } => "SW",
            PartKind::Potentiometer { .. } => "RV",
            PartKind::Npn { .. }
            | PartKind::Pnp { .. }
            | PartKind::Nmos { .. }
            | PartKind::Pmos { .. } => "Q",
            PartKind::OpAmp { .. } => "U",
            PartKind::Voltmeter => "VM",
            PartKind::Ammeter => "AM",
            PartKind::Unit { number, .. } => crate::units::def(number).prefix(),
        }
    }

    /// The part number of the real component the model stands for, when there is one.
    pub fn part_number(&self) -> Option<&'static str> {
        match self {
            PartKind::Diode { part } => Some(library::diode(part).number),
            PartKind::Zener { volts } => Some(library::zener_number(*volts)),
            PartKind::Npn { part } => Some(library::transistor(part, true).number),
            PartKind::Pnp { part } => Some(library::transistor(part, false).number),
            PartKind::Nmos { part } => Some(library::mosfet(part, true).number),
            PartKind::Pmos { part } => Some(library::mosfet(part, false).number),
            PartKind::OpAmp { model } => Some(model.name()),
            PartKind::Unit { number, .. } => Some(crate::units::def(number).number),
            _ => None,
        }
    }

    pub fn pins(&self) -> &'static [PinDef] {
        match self {
            PartKind::Ground => &PINS_GROUND,
            PartKind::Label { .. } => &PINS_LABEL,
            PartKind::Battery { .. }
            | PartKind::FunctionGen { .. }
            | PartKind::Capacitor { .. }
            | PartKind::Voltmeter
            | PartKind::Ammeter => &PINS_POLAR,
            PartKind::VarCap { .. } | PartKind::Sensor { .. } => &PINS_PLAIN,
            PartKind::Resistor { .. }
            | PartKind::Inductor { .. }
            | PartKind::Switch { .. }
            | PartKind::PushButton { .. } => &PINS_PLAIN,
            PartKind::Diode { .. } | PartKind::Zener { .. } | PartKind::Led { .. } => &PINS_DIODE,
            PartKind::Potentiometer { .. } => &PINS_POT,
            PartKind::Npn { .. } => &PINS_NPN,
            PartKind::Pnp { .. } => &PINS_PNP,
            PartKind::Nmos { .. } => &PINS_NMOS,
            PartKind::Pmos { .. } => &PINS_PMOS,
            PartKind::OpAmp { .. } => &PINS_OPAMP,
            PartKind::IrPair { .. } => &PINS_IR,
            PartKind::Board { .. } => &PINS_BOARD,
            PartKind::Esp { board, .. } => crate::esp::board(board).pins,
            PartKind::Oled => &PINS_OLED,
            PartKind::Tiny { .. } => &PINS_TINY,
            PartKind::Pic { model: PicModel::P16F877A, .. } => &PINS_PIC40,
            PartKind::Pic { model: PicModel::P16F84A, .. } => &PINS_PIC18,
            PartKind::Programmer { .. } => &PINS_PROG,
            PartKind::Seat { .. } => &PINS_SEAT,
            PartKind::Crystal { .. } => &PINS_PLAIN,
            PartKind::Buzzer { .. } => &PINS_POLAR,
            PartKind::Unit { number, .. } => crate::units::def(number).pins(),
        }
    }

    /// The value as it is written next to the symbol.
    pub fn value_text(&self) -> String {
        match self {
            PartKind::Ground | PartKind::Voltmeter | PartKind::Ammeter => String::new(),
            PartKind::Label { name } => name.trim().to_owned(),
            PartKind::Battery { volts, .. } => format_si(*volts, "V"),
            PartKind::FunctionGen {
                shape: WaveShape::Am,
                freq,
                tone,
                ..
            } => format!("AM {} with {}", format_si(*freq, "Hz"), format_si(*tone, "Hz")),
            PartKind::FunctionGen {
                shape,
                amplitude,
                freq,
                ..
            } => format!(
                "{} {} {}",
                shape.name().to_lowercase(),
                format_si(*freq, "Hz"),
                format_si(2.0 * amplitude, "Vpp")
            ),
            PartKind::VarCap { farads, turn } => {
                format_si(PartKind::var_cap_farads(*farads, *turn), "F")
            }
            PartKind::Sensor { sense, level } => format_si(sense.ohms(*level), "Ω"),
            PartKind::Resistor { ohms, .. } => format_si(*ohms, "Ω"),
            PartKind::Capacitor { farads, .. } => format_si(*farads, "F"),
            PartKind::Inductor { henries, .. } => format_si(*henries, "H"),
            PartKind::Zener { volts } => format_si(*volts, "V"),
            PartKind::Potentiometer { ohms, .. } => format_si(*ohms, "Ω"),
            PartKind::Led { .. } | PartKind::Switch { .. } | PartKind::PushButton { .. } => {
                String::new()
            }
            PartKind::IrPair { .. } => "TCRT5000".to_owned(),
            PartKind::Board { firmware, .. } => firmware.name.clone(),
            PartKind::Esp { firmware, .. } => crate::firmware::esp_sketch(&firmware.name).filter(|_| firmware.hex.is_none()).map_or_else(|| firmware.name.clone(), |sketch| sketch.title.to_owned()),
            PartKind::Oled => "SSD1306".to_owned(),
            PartKind::Tiny { flash, .. } => if flash.is_some() { "ATtiny85" } else { "ATtiny85, new" }.to_owned(),
            PartKind::Pic { model, away: true, .. } => format!("{}, in the socket", model.name()),
            PartKind::Pic { model, flash, .. } => {
                if flash.is_some() {
                    model.name().to_owned()
                } else {
                    format!("{}, new", model.name())
                }
            }
            // What it is stands on its case.
            PartKind::Programmer { .. } => String::new(),
            PartKind::Seat { j1, .. } => format!("J1 on {j1}"),
            PartKind::Crystal { hertz } => format_si(*hertz, "Hz"),
            PartKind::Buzzer { active, smd } => format!(
                "{}, {}",
                if *active { "active" } else { "passive" },
                format_si(buzzer_hertz(*smd), "Hz")
            ),
            PartKind::Unit { number, .. } => crate::units::def(number).value(),
            _ => self.part_number().unwrap_or("").to_owned(),
        }
    }

    /// Rotation a new part of this kind is placed with: sources stand upright, plus on top.
    pub fn default_rot(&self) -> u8 {
        match self {
            PartKind::Battery { .. } | PartKind::FunctionGen { .. } => 1,
            _ => 0,
        }
    }

    /// The outline of the symbol in its own coordinates: min x, min y, max x, max y.
    pub fn body_rect(&self) -> [f32; 4] {
        match self {
            PartKind::Ground => [-0.8, 0.0, 0.8, 1.3],
            PartKind::Label { name } => [0.0, -0.55, label_length(name), 0.55],
            PartKind::Potentiometer { .. } => [-1.4, -1.5, 1.4, 0.7],
            PartKind::Npn { .. }
            | PartKind::Pnp { .. }
            | PartKind::Nmos { .. }
            | PartKind::Pmos { .. } => [-1.2, -1.6, 1.7, 1.6],
            PartKind::OpAmp { .. } => [-2.1, -1.9, 2.1, 1.9],
            PartKind::IrPair { .. } => [-1.3, -1.7, 1.3, 1.7],
            PartKind::Board { .. } => [-3.5, -8.6, 3.5, 6.6],
            PartKind::Esp { board, .. } => crate::esp::board(board).body,
            PartKind::Oled => [-6.6, -3.2, 6.6, 5.0],
            PartKind::Tiny { .. } => [-2.5, -4.0, 2.5, 4.0],
            PartKind::Pic { model: PicModel::P16F877A, .. } => [-4.5, -11.0, 4.5, 10.0],
            PartKind::Pic { model: PicModel::P16F84A, .. } => [-3.5, -5.0, 3.5, 5.0],
            PartKind::Programmer { .. } => [-4.2, -3.6, 4.2, 4.6],
            PartKind::Seat { .. } => [-7.2, -7.3, 7.6, 6.6],
            PartKind::Crystal { .. } => [-0.9, -0.9, 0.9, 0.9],
            PartKind::Buzzer { .. } => [-1.2, -1.2, 1.2, 1.2],
            PartKind::Unit { number, .. } => crate::units::def(number).body(),
            PartKind::Battery { .. }
            | PartKind::FunctionGen { .. }
            | PartKind::Voltmeter
            | PartKind::Ammeter => [-1.1, -1.0, 1.1, 1.0],
            _ => [-1.4, -0.8, 1.4, 0.8],
        }
    }

    pub fn thermal(&self) -> Option<Thermal> {
        let spec = |kelvin_per_watt: f64, rated_c: f64, fail_c: f64| {
            Some(Thermal {
                kelvin_per_watt,
                rated_c,
                fail_c,
            })
        };
        match self {
            // A resistor is rated so that it reaches about 110 °C at its rated power.
            PartKind::Resistor { watts, .. } => spec(85.0 / watts.max(0.01), 110.0, 280.0),
            PartKind::Led { .. } => spec(600.0, 85.0, 150.0),
            PartKind::Diode { .. } => {
                spec(self.case()?.kelvin_per_watt(), 150.0, 220.0)
            }
            PartKind::Zener { .. } => spec(300.0, 150.0, 220.0),
            PartKind::Npn { .. }
            | PartKind::Pnp { .. }
            | PartKind::Nmos { .. }
            | PartKind::Pmos { .. } => spec(self.case()?.kelvin_per_watt(), 125.0, 175.0),
            PartKind::OpAmp { .. } => spec(100.0, 100.0, 160.0),
            PartKind::Inductor { .. } => spec(100.0, 105.0, 180.0),
            PartKind::Potentiometer { .. } => spec(170.0, 100.0, 180.0),
            // What a source can lose as heat goes with its size, and its size shows in what
            // it has inside: a pack that gives tens of amperes is large, a 9 V block is
            // small. The block, with 1.5 Ω inside, is the measure: four watts end it. A
            // lithium pack of three cells gives its 15 A to a motor and stays cool, and
            // still burns when it is shorted.
            PartKind::Battery { ohms, .. } => spec((12.0 * ohms).clamp(0.1, 18.0), 55.0, 95.0),
            PartKind::FunctionGen { .. } => spec(15.0, 60.0, f64::INFINITY),
            PartKind::Unit { number, .. } => crate::units::def(number).thermal(),
            _ => None,
        }
    }

    /// The source waveform of a function generator.
    pub fn waveform(&self) -> Option<Waveform> {
        match *self {
            PartKind::FunctionGen {
                shape,
                amplitude,
                offset,
                freq,
                duty,
                tone,
                depth,
                ..
            } => Some(match shape {
                WaveShape::Am => Waveform::Am {
                    amplitude,
                    freq,
                    tone,
                    depth,
                },
                WaveShape::Sine => Waveform::Sine {
                    offset,
                    amplitude,
                    freq,
                    phase_deg: 0.0,
                },
                WaveShape::Square => Waveform::Square {
                    offset,
                    amplitude,
                    freq,
                    duty,
                },
                WaveShape::Triangle => Waveform::Triangle {
                    offset,
                    amplitude,
                    freq,
                },
                WaveShape::Sawtooth => Waveform::Sawtooth {
                    offset,
                    amplitude,
                    freq,
                },
            }),
            _ => None,
        }
    }

    /// Whether it is a part that moves as it warms, where a circuit reckons with that.
    pub fn drifts(&self) -> bool {
        matches!(
            self,
            PartKind::Resistor { .. }
                | PartKind::Capacitor { .. }
                | PartKind::Inductor { .. }
                | PartKind::Diode { .. }
                | PartKind::Zener { .. }
                | PartKind::Led { .. }
                | PartKind::Npn { .. }
                | PartKind::Pnp { .. }
                | PartKind::Nmos { .. }
                | PartKind::Pmos { .. }
        )
    }

    /// The device the solver sees. `burnt` parts have become an open circuit.
    #[cfg(test)]
    pub fn device(&self, id: PartId, burnt: bool, bought: bool) -> Option<DeviceKind> {
        self.device_at(id, burnt, bought, None)
    }

    /// The device the solver sees when the part is this warm, °C: what its sheet states
    /// at 25 °C, moved by as much as its kind moves from there (see [`crate::heat`]).
    /// With `None` it is what its sheet states.
    pub fn device_at(&self, id: PartId, burnt: bool, bought: bool, warm: Option<f64>) -> Option<DeviceKind> {
        const OPEN: f64 = 1e12;
        // At the temperature of its sheet nothing is moved, to the last bit.
        let celsius = warm.unwrap_or(AMBIENT_C);
        if burnt {
            // A tantalum ends as a short: what feeds it feeds the short from then on.
            if let PartKind::Capacitor { make, .. } = self {
                if make.end() == CapEnd::Short {
                    return Some(DeviceKind::Resistor { ohms: 0.3 });
                }
            }
            // Parts with three or more pins keep their kind in the solver; they are left out of
            // the netlist instead (see `netlist`).
            return match self.pins().len() {
                2 => Some(DeviceKind::Resistor { ohms: OPEN }),
                _ => None,
            };
        }
        // As it is bought, a piece is off by something within its tolerance.
        let off = |tolerance: f64| if bought { 1.0 + tolerance * crate::kinds::piece(id) } else { 1.0 };
        // No two real transistors are identical. A small spread, fixed per part, is also what
        // lets symmetric oscillators start as they do on a bench.
        let spread = 1.0 + 0.04 * (((id * 37) % 11) as f64 / 10.0 - 0.5);
        let transistor = |part: &str, npn: bool| {
            let spec = library::transistor(part, npn);
            DeviceKind::Bjt(BjtModel {
                npn,
                is: crate::heat::junction(spec.is * spread, 1.0, celsius),
                bf: spec.gain * crate::heat::gain(celsius),
                br: spec.reverse_gain,
                cbe: spec.cbe,
                cbc: spec.cbc,
            })
        };
        let mosfet = |part: &str, n_channel: bool| {
            let spec = library::mosfet(part, n_channel);
            DeviceKind::Mosfet(MosModel {
                n_channel,
                vth: crate::heat::threshold(spec.threshold, celsius),
                kp: spec.k * crate::heat::channel(celsius),
                lambda: 0.02,
                cgs: spec.cgs,
                cgd: spec.cgd,
            })
        };
        Some(match self {
            PartKind::Ground | PartKind::Label { .. } => return None,
            PartKind::Battery { volts, ohms } => DeviceKind::VoltageSource {
                wave: Waveform::Dc(*volts),
                series_ohms: ohms.max(0.0),
            },
            PartKind::FunctionGen { ohms, .. } => DeviceKind::VoltageSource {
                wave: self.waveform()?,
                series_ohms: ohms.max(0.0),
            },
            PartKind::Resistor { ohms, make, .. } => DeviceKind::Resistor {
                ohms: (ohms * off(make.tolerance()) * crate::heat::resistor(*make, celsius)).max(1e-3),
            },
            PartKind::Sensor { sense, level } => DeviceKind::Resistor {
                ohms: sense.ohms(*level).max(1e-3),
            },
            PartKind::Capacitor { farads, make, .. } => DeviceKind::Capacitor {
                farads: (farads * off(make.tolerance()) * crate::heat::capacitor(*make, celsius)).max(1e-15),
            },
            PartKind::VarCap { farads, turn } => DeviceKind::Capacitor {
                farads: PartKind::var_cap_farads(*farads, *turn).max(1e-15),
            },
            PartKind::Inductor { henries, ohms, .. } => DeviceKind::Inductor {
                henries: henries.max(1e-12),
                series_ohms: ohms.max(0.0) * crate::heat::copper(celsius),
            },
            PartKind::Diode { part } => {
                let spec = library::diode(part);
                DeviceKind::Diode(DiodeModel {
                    is: crate::heat::junction(spec.is, spec.n, celsius),
                    n: spec.n,
                    rs: spec.rs,
                    bv: spec.volts,
                })
            }
            PartKind::Zener { volts } => DeviceKind::Diode(DiodeModel::zener(crate::heat::zener(*volts, celsius))),
            PartKind::Led { color } => {
                let cold = DiodeModel::led(color.forward_volts());
                DeviceKind::Diode(DiodeModel {
                    is: crate::heat::junction(cold.is, cold.n, celsius),
                    ..cold
                })
            }
            PartKind::Switch { closed } => DeviceKind::Switch {
                closed: *closed,
                on_ohms: 0.01,
                off_ohms: 1e9,
            },
            PartKind::PushButton { pressed } => DeviceKind::Switch {
                closed: *pressed,
                on_ohms: 0.05,
                off_ohms: 1e9,
            },
            PartKind::Potentiometer { ohms, wiper } => DeviceKind::Potentiometer {
                ohms: ohms.max(1.0),
                wiper: *wiper,
            },
            PartKind::Npn { part } => transistor(part, true),
            PartKind::Pnp { part } => transistor(part, false),
            PartKind::Nmos { part } => mosfet(part, true),
            PartKind::Pmos { part } => mosfet(part, false),
            // Where parts drift as they warm, what stands between its inputs has moved.
            PartKind::OpAmp { model } => DeviceKind::OpAmp(OpAmpModel {
                offset: crate::heat::offset(*model, celsius),
                ..model.model()
            }),
            PartKind::Voltmeter => DeviceKind::Resistor { ohms: 10e6 },
            PartKind::Ammeter => DeviceKind::Resistor { ohms: 0.1 },
            PartKind::IrPair { near } => DeviceKind::Opto(kislap_sim::OptoModel {
                led: DiodeModel::led(1.2),
                // A TCRT5000 passes about a tenth of the LED's current with a white card
                // at the distance it sees best.
                transfer: 0.1 * near.clamp(0.0, 1.0),
            }),
            // Built by the netlist from several devices: a driver for every pin.
            PartKind::Board { .. }
            | PartKind::Esp { .. }
            | PartKind::Oled
            | PartKind::Tiny { .. }
            | PartKind::Pic { .. }
            | PartKind::Programmer { .. }
            | PartKind::Seat { .. }
            | PartKind::Unit { .. } => return None,
            // A crystal lets nothing through that a meter would see.
            PartKind::Crystal { .. } => DeviceKind::Resistor { ohms: 1e9 },
            // An active buzzer draws about 25 mA at 5 V; the coil of a passive one is 42 Ω,
            // 16 Ω in the small ones.
            PartKind::Buzzer { active: true, .. } => DeviceKind::Resistor { ohms: 200.0 },
            PartKind::Buzzer { active: false, smd } => DeviceKind::Resistor { ohms: if *smd { 16.0 } else { 42.0 } },
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Part {
    pub id: PartId,
    pub kind: PartKind,
    pub pos: P,
    /// Quarter turns clockwise.
    pub rot: u8,
    #[serde(default)]
    pub flip: bool,
    pub name: String,
    /// Destroyed by overheating, over-voltage or reverse polarity. Repaired from the inspector.
    #[serde(default)]
    pub burnt: bool,
    /// Made to be soldered flat on the board, in this size, and not with leads through it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chip: Option<Chip>,
}

/// The size of a surface-mount part. Its name is its length and its width in hundredths of an
/// inch: an 0805 is 0.08 by 0.05 inches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Chip {
    C0402,
    C0603,
    C0805,
    C1206,
    C2512,
}

impl Chip {
    pub const ALL: [Chip; 5] = [Chip::C0402, Chip::C0603, Chip::C0805, Chip::C1206, Chip::C2512];

    pub fn name(self) -> &'static str {
        match self {
            Chip::C0402 => "0402",
            Chip::C0603 => "0603",
            Chip::C0805 => "0805",
            Chip::C1206 => "1206",
            Chip::C2512 => "2512",
        }
    }

    pub fn named(name: &str) -> Option<Chip> {
        Chip::ALL.into_iter().find(|chip| chip.name() == name)
    }

    /// Its length and its width, mm.
    pub fn mm(self) -> (f64, f64) {
        match self {
            Chip::C0402 => (1.0, 0.5),
            Chip::C0603 => (1.6, 0.8),
            Chip::C0805 => (2.0, 1.25),
            Chip::C1206 => (3.2, 1.6),
            Chip::C2512 => (6.3, 3.2),
        }
    }

    /// What a resistor of this size may turn into heat, W: the usual rating of thick-film
    /// chip resistors.
    pub fn watts(self) -> f64 {
        match self {
            Chip::C0402 => 0.0625,
            Chip::C0603 => 0.1,
            Chip::C0805 => 0.125,
            Chip::C1206 => 0.25,
            Chip::C2512 => 1.0,
        }
    }

    /// The rating as it is said: 1/16 W.
    pub fn rating(self) -> &'static str {
        match self {
            Chip::C0402 => "1/16 W",
            Chip::C0603 => "1/10 W",
            Chip::C0805 => "1/8 W",
            Chip::C1206 => "1/4 W",
            Chip::C2512 => "1 W",
        }
    }
}

/// The three or four figures printed on a chip resistor: two or three figures of the value and
/// the number of noughts that follow. 10 kΩ is 103; 4.7 Ω is 4R7.
pub fn chip_code(ohms: f64) -> String {
    if !(ohms.is_finite() && ohms > 0.0) {
        return String::new();
    }
    if ohms < 10.0 {
        let text = format!("{ohms:.1}");
        return text.replace('.', "R");
    }
    // Three figures where two do not say it: 1.21 kΩ is 1211.
    for figures in [2i32, 3] {
        let power = ohms.log10().floor() as i32 - (figures - 1);
        let mut front = (ohms / 10f64.powi(power)).round();
        let mut power = power;
        if front >= 10f64.powi(figures) {
            front /= 10.0;
            power += 1;
        }
        let exact = (front * 10f64.powi(power) / ohms - 1.0).abs() < 1e-3;
        if (exact || figures == 3) && power >= 0 {
            return format!("{front:.0}{power}");
        }
    }
    // Below 100 Ω with three figures: the R stands where the point is.
    format!("{ohms:.1}").replace('.', "R")
}

impl Part {
    /// Turns a point of the symbol's own coordinates into grid coordinates.
    pub fn place(&self, x: f32, y: f32) -> (f32, f32) {
        let x = if self.flip { -x } else { x };
        let (x, y) = match self.rot % 4 {
            0 => (x, y),
            1 => (-y, x),
            2 => (-x, -y),
            _ => (y, -x),
        };
        (x + self.pos.x as f32, y + self.pos.y as f32)
    }

    pub fn pin_pos(&self, index: usize) -> P {
        let def = &self.kind.pins()[index];
        let (x, y) = self.place(def.x as f32, def.y as f32);
        P::new(x.round() as i32, y.round() as i32)
    }

    pub fn pin_positions(&self) -> Vec<P> {
        (0..self.kind.pins().len())
            .map(|index| self.pin_pos(index))
            .collect()
    }

    /// Whether a point in grid coordinates lies on the symbol.
    pub fn contains(&self, x: f32, y: f32, margin: f32) -> bool {
        // Bring the point into the symbol's own coordinates.
        let (dx, dy) = (x - self.pos.x as f32, y - self.pos.y as f32);
        let (lx, ly) = match self.rot % 4 {
            0 => (dx, dy),
            1 => (dy, -dx),
            2 => (-dx, -dy),
            _ => (-dy, dx),
        };
        let lx = if self.flip { -lx } else { lx };
        let [x0, y0, x1, y1] = self.kind.body_rect();
        lx >= x0 - margin && lx <= x1 + margin && ly >= y0 - margin && ly <= y1 + margin
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Wire {
    pub a: P,
    pub b: P,
}

impl Wire {
    /// Whether a grid point lies on the wire, ends included.
    pub fn touches(&self, p: P) -> bool {
        let (ax, ay, bx, by) = (
            self.a.x as i64,
            self.a.y as i64,
            self.b.x as i64,
            self.b.y as i64,
        );
        let (px, py) = (p.x as i64, p.y as i64);
        let cross = (bx - ax) * (py - ay) - (by - ay) * (px - ax);
        cross == 0
            && px >= ax.min(bx)
            && px <= ax.max(bx)
            && py >= ay.min(by)
            && py <= ay.max(by)
    }

    /// Distance from a point in grid coordinates to the wire.
    pub fn distance(&self, x: f32, y: f32) -> f32 {
        let (ax, ay) = (self.a.x as f32, self.a.y as f32);
        let (bx, by) = (self.b.x as f32, self.b.y as f32);
        let (dx, dy) = (bx - ax, by - ay);
        let length_squared = dx * dx + dy * dy;
        let along = if length_squared > 0.0 {
            (((x - ax) * dx + (y - ay) * dy) / length_squared).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (cx, cy) = (ax + along * dx, ay + along * dy);
        ((x - cx).powi(2) + (y - cy).powi(2)).sqrt()
    }
}

/// A scope probe on a point of the circuit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Probe {
    pub at: P,
    pub channel: usize,
}

pub const SCOPE_CHANNELS: usize = 4;

fn default_timebase() -> f64 {
    1e-3
}

fn default_speed() -> f64 {
    1.0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Doc {
    pub title: String,
    /// What the circuit shows, for the examples.
    #[serde(default)]
    pub about: String,
    pub parts: Vec<Part>,
    pub wires: Vec<Wire>,
    #[serde(default)]
    pub probes: Vec<Probe>,
    pub next_id: PartId,
    /// Scope timebase, seconds per division.
    #[serde(default = "default_timebase")]
    pub timebase: f64,
    /// Simulated seconds per real second.
    #[serde(default = "default_speed")]
    pub speed: f64,
    /// Parts as they are bought: each is off by something within its tolerance, the same
    /// piece always by the same amount. Off, every part is exactly what is marked on it,
    /// which is what lessons and problems reckon with.
    #[serde(default)]
    pub as_bought: bool,
    /// Parts that drift as they warm: each is what its sheet states at 25 °C, moved by as
    /// much as its kind moves at the temperature it has (see [`crate::heat`]). Off, a
    /// part is what its sheet states however warm it gets, which is what lessons and
    /// problems reckon with.
    #[serde(default)]
    pub heat: bool,
    /// How warm the room is where parts drift as they warm, °C.
    #[serde(default = "default_room")]
    pub room: f64,
}

impl Default for Doc {
    fn default() -> Self {
        Self {
            title: "Untitled".to_owned(),
            about: String::new(),
            parts: Vec::new(),
            wires: Vec::new(),
            probes: Vec::new(),
            next_id: 1,
            timebase: default_timebase(),
            speed: default_speed(),
            as_bought: false,
            heat: false,
            room: default_room(),
        }
    }
}

impl Doc {
    /// How warm it is round the parts, °C: the room where parts drift as they warm, and
    /// the 25 °C of every sheet where they do not.
    pub fn room(&self) -> f64 {
        if self.heat && self.room.is_finite() {
            self.room.clamp(ROOM_COLDEST, ROOM_WARMEST)
        } else {
            AMBIENT_C
        }
    }

    pub fn part(&self, id: PartId) -> Option<&Part> {
        self.parts.iter().find(|part| part.id == id)
    }

    pub fn part_mut(&mut self, id: PartId) -> Option<&mut Part> {
        self.parts.iter_mut().find(|part| part.id == id)
    }

    fn next_name(&self, prefix: &str) -> String {
        if prefix == "GND" {
            return "GND".to_owned();
        }
        let mut number = 1;
        loop {
            let candidate = format!("{prefix}{number}");
            if !self.parts.iter().any(|part| part.name == candidate) {
                return candidate;
            }
            number += 1;
        }
    }

    pub fn add_part(&mut self, kind: PartKind, pos: P, rot: u8, flip: bool) -> PartId {
        let id = self.next_id;
        self.next_id += 1;
        let name = self.next_name(kind.prefix());
        // A label that comes off its tile is called by its own designator: no two new
        // ones are joined before somebody names them.
        let kind = match kind {
            PartKind::Label { name: called } if called == LABEL_NEW => PartKind::Label { name: name.clone() },
            other => other,
        };
        self.parts.push(Part {
            id,
            kind,
            pos,
            rot: rot % 4,
            flip,
            name,
            burnt: false,
            chip: None,
        });
        id
    }

    /// Makes a part a surface-mount one of a size, or one with leads again. A resistor's power
    /// rating follows its size. Returns whether anything changed.
    pub fn set_chip(&mut self, id: PartId, chip: Option<Chip>) -> bool {
        let Some(part) = self.parts.iter_mut().find(|part| part.id == id) else {
            return false;
        };
        if !part.kind.takes_chip() || part.chip == chip {
            return false;
        }
        part.chip = chip;
        if let PartKind::Resistor { watts, .. } = &mut part.kind {
            *watts = chip.map_or(0.25, Chip::watts);
        }
        true
    }

    pub fn remove_part(&mut self, id: PartId) {
        self.parts.retain(|part| part.id != id);
    }

    /// The seat whose socket a chip is in, with where it sits and how the seat's jumpers are
    /// set: the seat, the row of the chip's leg 1, the place of J1's cap, and the caps of
    /// J2 to J7 that have been moved.
    pub fn seat_of(&self, chip: PartId) -> Option<(&Part, u8, u8, u8)> {
        self.parts.iter().find_map(|part| match part.kind {
            PartKind::Seat {
                chip: Some((held, _)),
                row,
                j1,
                straps,
            } if held == chip => Some((part, row, j1, straps)),
            _ => None,
        })
    }

    /// Puts a PIC of the circuit into the socket of a seat, at the mark for a chip with as
    /// many legs as it has, or takes out whatever is in the socket. A chip that was in
    /// another seat leaves it. Returns whether anything changed.
    pub fn seat_chip(&mut self, seat: PartId, chip: Option<PartId>) -> bool {
        let model = chip.and_then(|chip| match self.part(chip).map(|part| &part.kind) {
            Some(PartKind::Pic { model, .. }) => Some(*model),
            _ => None,
        });
        if chip.is_some() && model.is_none() {
            return false;
        }
        let held = chip.zip(model);
        let mut changed = false;
        for part in &mut self.parts {
            if let PartKind::Seat { chip: slot, .. } = &mut part.kind {
                if part.id == seat {
                    changed |= *slot != held;
                    *slot = held;
                } else if held.is_some() && slot.map(|(id, _)| id) == chip {
                    *slot = None;
                    changed = true;
                }
            }
        }
        self.tidy_seats();
        changed
    }

    /// Makes what the seats say and what the chips say agree: a seat holds no chip that is
    /// gone or changed, and a chip is away exactly while a seat holds it. Returns whether
    /// anything had to be put right.
    pub fn tidy_seats(&mut self) -> bool {
        let pics: Vec<(PartId, PicModel)> = self
            .parts
            .iter()
            .filter_map(|part| match part.kind {
                PartKind::Pic { model, .. } => Some((part.id, model)),
                _ => None,
            })
            .collect();
        let mut changed = false;
        let mut held: Vec<PartId> = Vec::new();
        for part in &mut self.parts {
            if let PartKind::Seat { chip, .. } = &mut part.kind {
                // A chip can only be in one socket, and only as the chip it is.
                let stays = chip.is_some_and(|(id, _)| !held.contains(&id) && pics.iter().any(|(other, _)| *other == id));
                if chip.is_some() && !stays {
                    *chip = None;
                    changed = true;
                }
                if let Some((id, model)) = chip {
                    let now = pics.iter().find(|(other, _)| other == id).map_or(*model, |(_, model)| *model);
                    changed |= *model != now;
                    *model = now;
                    held.push(*id);
                }
            }
        }
        for part in &mut self.parts {
            if let PartKind::Pic { away, .. } = &mut part.kind {
                let now = held.contains(&part.id);
                changed |= *away != now;
                *away = now;
            }
        }
        changed
    }

    /// Adds a wire unless it has no length or is already there.
    pub fn add_wire(&mut self, a: P, b: P) {
        if a == b {
            return;
        }
        let exists = self
            .wires
            .iter()
            .any(|wire| (wire.a == a && wire.b == b) || (wire.a == b && wire.b == a));
        if !exists {
            self.wires.push(Wire { a, b });
        }
    }

    /// Whether a grid point is something a wire can connect to: a pin or a wire.
    pub fn is_connection_point(&self, p: P) -> bool {
        self.wires.iter().any(|wire| wire.touches(p))
            || self
                .parts
                .iter()
                .any(|part| part.pin_positions().contains(&p))
    }

    /// The area the circuit covers in grid coordinates: min x, min y, max x, max y.
    pub fn bounds(&self) -> Option<[f32; 4]> {
        let mut bounds: Option<[f32; 4]> = None;
        let mut include = |x: f32, y: f32| {
            let entry = bounds.get_or_insert([x, y, x, y]);
            entry[0] = entry[0].min(x);
            entry[1] = entry[1].min(y);
            entry[2] = entry[2].max(x);
            entry[3] = entry[3].max(y);
        };
        for part in &self.parts {
            let [x0, y0, x1, y1] = part.kind.body_rect();
            for (x, y) in [(x0, y0), (x1, y0), (x0, y1), (x1, y1)] {
                let (wx, wy) = part.place(x, y);
                include(wx, wy);
            }
            for pin in part.pin_positions() {
                include(pin.x as f32, pin.y as f32);
            }
        }
        for wire in &self.wires {
            include(wire.a.x as f32, wire.a.y as f32);
            include(wire.b.x as f32, wire.b.y as f32);
        }
        bounds
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_moves_pins_clockwise() {
        let mut doc = Doc::default();
        let id = doc.add_part(
            PartKind::Resistor {
                ohms: 1000.0,
                watts: 0.25,
                make: Default::default(),
            },
            P::new(10, 10),
            1,
            false,
        );
        let part = doc.part(id).unwrap();
        // A quarter turn clockwise puts the left pin on top.
        assert_eq!(part.pin_pos(0), P::new(10, 8));
        assert_eq!(part.pin_pos(1), P::new(10, 12));
        assert!(part.contains(10.0, 11.0, 0.0));
        assert!(!part.contains(12.0, 10.0, 0.0));
    }

    #[test]
    fn designators_count_up_per_prefix() {
        let mut doc = Doc::default();
        let resistor = PartKind::Resistor {
            ohms: 1000.0,
            watts: 0.25,
            make: Default::default(),
        };
        let first = doc.add_part(resistor.clone(), P::new(0, 0), 0, false);
        let second = doc.add_part(resistor.clone(), P::new(0, 4), 0, false);
        let led = doc.add_part(
            PartKind::Led {
                color: LedColor::Red,
            },
            P::new(0, 8),
            0,
            false,
        );
        assert_eq!(doc.part(first).unwrap().name, "R1");
        assert_eq!(doc.part(second).unwrap().name, "R2");
        assert_eq!(doc.part(led).unwrap().name, "LED1");
        doc.remove_part(first);
        let third = doc.add_part(resistor, P::new(0, 12), 0, false);
        assert_eq!(doc.part(third).unwrap().name, "R1");
    }

    #[test]
    fn wires_know_which_points_they_touch() {
        let wire = Wire {
            a: P::new(0, 0),
            b: P::new(6, 0),
        };
        assert!(wire.touches(P::new(0, 0)));
        assert!(wire.touches(P::new(3, 0)));
        assert!(!wire.touches(P::new(7, 0)));
        assert!(!wire.touches(P::new(3, 1)));
        assert!((wire.distance(3.0, 0.5) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn a_document_survives_saving_and_loading() {
        let mut doc = Doc::default();
        doc.add_part(
            PartKind::Battery {
                volts: 9.0,
                ohms: 1.5,
            },
            P::new(0, 0),
            1,
            false,
        );
        doc.add_wire(P::new(0, -2), P::new(4, -2));
        doc.probes.push(Probe {
            at: P::new(4, -2),
            channel: 0,
        });
        let loaded = Doc::from_json(&doc.to_json()).unwrap();
        assert_eq!(loaded, doc);
    }

    #[test]
    fn chip_resistors_are_marked_as_they_are_in_the_shop() {
        assert_eq!(chip_code(10_000.0), "103");
        assert_eq!(chip_code(4_700.0), "472");
        assert_eq!(chip_code(470.0), "471");
        assert_eq!(chip_code(47.0), "470");
        assert_eq!(chip_code(10.0), "100");
        assert_eq!(chip_code(1_000_000.0), "105");
        assert_eq!(chip_code(4.7), "4R7");
        assert_eq!(chip_code(1_210.0), "1211");
        assert_eq!(chip_code(12.1), "12R1");
        assert_eq!(chip_code(0.0), "");
        for chip in Chip::ALL {
            assert_eq!(Chip::named(chip.name()), Some(chip));
            let (long, wide) = chip.mm();
            assert!(long > wide);
        }
        assert!(Chip::ALL.windows(2).all(|pair| pair[0].watts() < pair[1].watts()));
    }

    #[test]
    fn a_part_made_as_a_chip_is_saved_as_one_and_rated_by_its_size() {
        let mut doc = Doc::default();
        let resistor = doc.add_part(
            PartKind::Resistor {
                ohms: 470.0,
                watts: 0.25,
                make: Default::default(),
            },
            P::new(0, 0),
            0,
            false,
        );
        let battery = doc.add_part(
            PartKind::Battery {
                volts: 9.0,
                ohms: 1.5,
            },
            P::new(6, 0),
            1,
            false,
        );
        assert!(doc.set_chip(resistor, Some(Chip::C0402)));
        assert!(!doc.set_chip(resistor, Some(Chip::C0402)), "nothing changes the second time");
        assert!(!doc.set_chip(battery, Some(Chip::C0805)), "a battery is not made as a chip");
        assert_eq!(
            doc.part(resistor).unwrap().kind,
            PartKind::Resistor {
                ohms: 470.0,
                watts: 0.0625,
                make: Default::default(),
            }
        );
        let loaded = Doc::from_json(&doc.to_json()).unwrap();
        assert_eq!(loaded.part(resistor).unwrap().chip, Some(Chip::C0402));
        // A circuit saved before there were chips opens as it was: with leads.
        let old = doc.to_json().replace(",\"chip\":\"C0402\"", "").replace(",\n      \"chip\": \"C0402\"", "");
        assert_eq!(Doc::from_json(&old).unwrap().part(resistor).unwrap().chip, None);
        assert!(doc.set_chip(resistor, None));
        assert_eq!(
            doc.part(resistor).unwrap().kind,
            PartKind::Resistor {
                ohms: 470.0,
                watts: 0.25,
                make: Default::default(),
            }
        );
    }

    #[test]
    fn sensors_read_what_their_datasheets_say() {
        let close = |value: f64, expected: f64| (value / expected - 1.0).abs() < 0.02;
        // A light sensor: 10 kΩ at 10 lux, and a fifth of it for ten times the light.
        assert!(close(Sense::Light.ohms(10.0), 10_000.0));
        assert!(close(Sense::Light.ohms(100.0), 1_995.0));
        assert!(close(Sense::Light.ohms(300.0), 925.0));
        assert!(Sense::Light.ohms(0.1) > 200_000.0);
        // A thermistor of 10 kΩ and B = 3950 K.
        assert!(close(Sense::Heat.ohms(25.0), 10_000.0));
        assert!(close(Sense::Heat.ohms(50.0), 3_588.0));
        assert!(close(Sense::Heat.ohms(0.0), 33_620.0));
        for sense in [Sense::Light, Sense::Heat] {
            let (low, high) = sense.range();
            assert!(sense.ohms(low) > sense.ohms(high), "more of it means fewer ohms");
            let kind = PartKind::Sensor { sense, level: low };
            assert_eq!(kind.pins().len(), 2);
            assert!(kind.device(1, false, false).is_some());
        }
    }

    #[test]
    fn a_label_off_its_tile_is_called_by_its_own_designator_and_one_that_is_named_keeps_its_name() {
        let mut doc = Doc::default();
        let first = doc.add_part(PartKind::label(LABEL_NEW), P::new(0, 0), 0, false);
        let second = doc.add_part(PartKind::label(LABEL_NEW), P::new(0, 4), 0, false);
        let named = doc.add_part(PartKind::label("SCK"), P::new(0, 8), 0, false);
        let called = |id| match &doc.part(id).unwrap().kind {
            PartKind::Label { name } => name.clone(),
            other => panic!("{other:?}"),
        };
        // Two that are new are not joined before somebody names them.
        assert_eq!((called(first), called(second), called(named)), ("NET1".to_owned(), "NET2".to_owned(), "SCK".to_owned()));
        assert_eq!(doc.part(named).unwrap().name, "NET3");
        // It has one pin, where it is, and no device: it is a name and nothing else.
        let part = doc.part(named).unwrap();
        assert_eq!(part.pin_positions(), vec![P::new(0, 8)]);
        assert!(part.kind.device(part.id, false, false).is_none());
        assert_eq!(part.kind.value_text(), "SCK");
        // Its flag is as long as its name needs, and is found where it is drawn.
        let long = PartKind::label("A_LONG_NAME").body_rect();
        let short = PartKind::label("A").body_rect();
        assert!(long[2] > short[2] + 3.0 && short[2] > 1.0, "{long:?} {short:?}");
        assert!(part.contains(1.0, 8.0, 0.0) && !part.contains(-1.0, 8.0, 0.0));
        // And it is kept in a file as it is.
        let back = Doc::from_json(&doc.to_json()).expect("it reads what it wrote");
        assert_eq!(back.parts, doc.parts);
    }

    /// What a source stands goes with its size, and its size shows in what it has inside.
    /// A pack of three lithium cells gives a brushless motor its 15 A and stays cool, and
    /// gives the 40 A of its label; shorted, it burns. A 9 V block is done for at four
    /// watts, as it always was.
    #[test]
    fn a_large_source_stands_what_a_small_one_does_not() {
        let warm = |ohms: f64, amps: f64| {
            let thermal = PartKind::Battery { volts: 11.1, ohms }.thermal().expect("a source warms");
            (25.0 + amps * amps * ohms * thermal.kelvin_per_watt, thermal)
        };
        let (at, thermal) = warm(0.03, 15.2);
        assert!(at < 30.0 && at < thermal.rated_c, "{at} °C at full throttle");
        let (at, thermal) = warm(0.03, 40.0);
        assert!(at < thermal.fail_c, "{at} °C at what its label allows");
        let (at, thermal) = warm(0.03, 11.1 / 0.03);
        assert!(at > thermal.fail_c, "{at} °C shorted");
        let (at, thermal) = warm(1.5, 1.7);
        assert!(thermal.kelvin_per_watt == 18.0 && at > thermal.fail_c, "{at} °C: a 9 V block at more than four watts");
        // No source is so small that it cannot lose what a block loses, and none loses
        // heat for nothing.
        for (_, _, _, ohms) in crate::variety::SUPPLIES {
            let (_, thermal) = warm(ohms, 0.0);
            assert!((0.1..=18.0).contains(&thermal.kelvin_per_watt), "{ohms} Ω: {} K/W", thermal.kelvin_per_watt);
        }
    }
}
