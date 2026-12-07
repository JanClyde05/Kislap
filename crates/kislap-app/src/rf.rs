//! The arithmetic of the radio lab: impedances, reflections, matching networks, coaxial
//! cable and how far a link reaches.
//!
//! A radio wants to see one particular resistance at its antenna pin (50 Ω for most, 35 Ω
//! for an ESP32-S3 chip). An antenna is rarely that. What is between them, a few inductors
//! and capacitors and perhaps a length of cable, turns the one into the other, and the Smith
//! chart is the map on which that is planned. Everything here is ordinary circuit theory at
//! one frequency; the tests check it against worked examples from the textbooks.
//!
//! The parts in the tables are typical values from datasheets and antenna theory. An antenna
//! on a real board is never exactly its datasheet: that is why it is measured and matched.

use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// The speed of light, m/s.
const C0: f64 = 299_792_458.0;

/// A complex number: a resistance and a reactance, or the two parts of a reflection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cx {
    pub re: f64,
    pub im: f64,
}

pub const fn cx(re: f64, im: f64) -> Cx {
    Cx { re, im }
}

impl Cx {
    pub const ZERO: Cx = cx(0.0, 0.0);
    pub const ONE: Cx = cx(1.0, 0.0);

    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    pub fn recip(self) -> Cx {
        let size = self.re * self.re + self.im * self.im;
        cx(self.re / size, -self.im / size)
    }

    pub fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

impl Add for Cx {
    type Output = Cx;
    fn add(self, other: Cx) -> Cx {
        cx(self.re + other.re, self.im + other.im)
    }
}

impl Sub for Cx {
    type Output = Cx;
    fn sub(self, other: Cx) -> Cx {
        cx(self.re - other.re, self.im - other.im)
    }
}

impl Mul for Cx {
    type Output = Cx;
    fn mul(self, other: Cx) -> Cx {
        cx(
            self.re * other.re - self.im * other.im,
            self.re * other.im + self.im * other.re,
        )
    }
}

impl Div for Cx {
    type Output = Cx;
    fn div(self, other: Cx) -> Cx {
        self * other.recip()
    }
}

impl Neg for Cx {
    type Output = Cx;
    fn neg(self) -> Cx {
        cx(-self.re, -self.im)
    }
}

/// How much of a wave comes back from an impedance `z` when it arrives along a `z0` line.
pub fn reflection(z: Cx, z0: f64) -> Cx {
    (z - cx(z0, 0.0)) / (z + cx(z0, 0.0))
}

/// The impedance that reflects `gamma` on a `z0` line.
pub fn impedance_of(gamma: Cx, z0: f64) -> Cx {
    cx(z0, 0.0) * (Cx::ONE + gamma) / (Cx::ONE - gamma)
}

/// Standing-wave ratio for a reflection of the given size.
pub fn vswr(reflected: f64) -> f64 {
    let reflected = reflected.clamp(0.0, 0.999_999);
    (1.0 + reflected) / (1.0 - reflected)
}

/// How far down the reflected wave is, in dB. More is better.
pub fn return_loss_db(reflected: f64) -> f64 {
    -20.0 * reflected.max(1e-9).log10()
}

/// A cable to carry the signal.
#[derive(Clone, Copy, Debug)]
pub struct Cable {
    pub name: &'static str,
    pub about: &'static str,
    /// Characteristic impedance, Ω.
    pub z0: f64,
    /// How fast a wave travels in it, as a share of the speed of light.
    pub velocity: f64,
    /// Loss in dB per metre at 1 GHz. It grows with the square root of the frequency.
    pub loss_1ghz: f64,
    /// Outer diameter, mm.
    pub diameter: f64,
}

pub const CABLES: &[Cable] = &[
    Cable {
        name: "1.13 mm micro coax",
        about: "The hair-thin cable of U.FL (IPEX) pigtails. Lossy: keep it short.",
        z0: 50.0,
        velocity: 0.67,
        loss_1ghz: 2.6,
        diameter: 1.13,
    },
    Cable {
        name: "RG-178",
        about: "Thin and heat-proof, for short runs inside equipment.",
        z0: 50.0,
        velocity: 0.70,
        loss_1ghz: 1.45,
        diameter: 1.8,
    },
    Cable {
        name: "RG-174",
        about: "The thin flexible cable of small antennas with SMA plugs.",
        z0: 50.0,
        velocity: 0.66,
        loss_1ghz: 1.0,
        diameter: 2.8,
    },
    Cable {
        name: "RG-316",
        about: "Like RG-174 with a heat-proof jacket and a little less loss.",
        z0: 50.0,
        velocity: 0.69,
        loss_1ghz: 0.95,
        diameter: 2.5,
    },
    Cable {
        name: "RG-58",
        about: "The everyday 5 mm cable of laboratories and CB radio.",
        z0: 50.0,
        velocity: 0.66,
        loss_1ghz: 0.6,
        diameter: 4.95,
    },
    Cable {
        name: "LMR-200",
        about: "As thick as RG-58 with half its loss.",
        z0: 50.0,
        velocity: 0.83,
        loss_1ghz: 0.34,
        diameter: 4.95,
    },
    Cable {
        name: "RG-213",
        about: "The thick 10 mm cable for long runs up a mast.",
        z0: 50.0,
        velocity: 0.66,
        loss_1ghz: 0.27,
        diameter: 10.3,
    },
    Cable {
        name: "LMR-400",
        about: "Thick, stiff and low in loss: the cable of outdoor antennas.",
        z0: 50.0,
        velocity: 0.85,
        loss_1ghz: 0.135,
        diameter: 10.3,
    },
];

impl Cable {
    /// Loss in dB for a length at a frequency, when it is matched.
    pub fn loss_db(&self, metres: f64, hertz: f64) -> f64 {
        self.loss_1ghz * (hertz / 1e9).sqrt() * metres
    }

    /// The length of one wave inside the cable, m.
    pub fn wavelength(&self, hertz: f64) -> f64 {
        self.velocity * C0 / hertz
    }
}

/// One thing between the radio and the antenna.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Element {
    /// An inductor in the path, H.
    SeriesL(f64),
    /// A capacitor in the path, F.
    SeriesC(f64),
    /// An inductor from the path to ground, H.
    ShuntL(f64),
    /// A capacitor from the path to ground, F.
    ShuntC(f64),
    /// A length of cable: which one, and how many metres.
    Line { cable: usize, metres: f64 },
}

impl Element {
    pub fn name(&self) -> &'static str {
        match self {
            Element::SeriesL(_) => "Inductor in series",
            Element::SeriesC(_) => "Capacitor in series",
            Element::ShuntL(_) => "Inductor to ground",
            Element::ShuntC(_) => "Capacitor to ground",
            Element::Line { .. } => "Cable",
        }
    }

    /// How big it is: henries, farads, or metres of cable.
    pub fn size(&self) -> f64 {
        match *self {
            Element::SeriesL(size)
            | Element::SeriesC(size)
            | Element::ShuntL(size)
            | Element::ShuntC(size) => size,
            Element::Line { metres, .. } => metres,
        }
    }

    /// The same kind of element, of another size.
    pub fn with_size(&self, size: f64) -> Element {
        match *self {
            Element::SeriesL(_) => Element::SeriesL(size),
            Element::SeriesC(_) => Element::SeriesC(size),
            Element::ShuntL(_) => Element::ShuntL(size),
            Element::ShuntC(_) => Element::ShuntC(size),
            Element::Line { cable, .. } => Element::Line {
                cable,
                metres: size,
            },
        }
    }

    /// The unit its size is counted in.
    pub fn unit(&self) -> &'static str {
        match self {
            Element::SeriesL(_) | Element::ShuntL(_) => "H",
            Element::SeriesC(_) | Element::ShuntC(_) => "F",
            Element::Line { .. } => "m",
        }
    }

    pub fn is_cable(&self) -> bool {
        matches!(self, Element::Line { .. })
    }

    /// Its reactance at a frequency, Ω: positive for an inductor, negative for a capacitor.
    /// A cable has none of its own.
    pub fn reactance(&self, hertz: f64) -> Option<f64> {
        let omega = TAU * hertz;
        match *self {
            Element::SeriesL(henries) | Element::ShuntL(henries) => Some(omega * henries),
            Element::SeriesC(farads) | Element::ShuntC(farads) => Some(-1.0 / (omega * farads)),
            Element::Line { .. } => None,
        }
    }

    /// The sizes worth trying at a frequency: from a part that does next to nothing to one
    /// that all but blocks or shorts the signal. For a cable, the half wave its length is in:
    /// every half wave further it does the same again.
    pub fn sizes(&self, hertz: f64) -> (f64, f64) {
        let omega = TAU * hertz;
        const LEAST: f64 = 0.25;
        const MOST: f64 = 4000.0;
        match *self {
            Element::SeriesL(_) | Element::ShuntL(_) => (LEAST / omega, MOST / omega),
            Element::SeriesC(_) | Element::ShuntC(_) => (1.0 / (omega * MOST), 1.0 / (omega * LEAST)),
            Element::Line { cable, metres } => {
                let half = 0.5 * CABLES[cable.min(CABLES.len() - 1)].wavelength(hertz);
                let first = (metres / half).floor().max(0.0) * half;
                (first, first + half)
            }
        }
    }

    /// A part of a size one could buy.
    pub fn rounded(&self) -> Element {
        match *self {
            Element::Line { cable, metres } => Element::Line {
                cable,
                // To the centimetre.
                metres: (metres * 100.0).round() / 100.0,
            },
            other => other.with_size(nearest_e24(other.size())),
        }
    }

    /// The same element at a share of its size, from 0 (not there) to 1: for drawing the
    /// path it traces on the chart.
    pub fn grown(&self, share: f64) -> Element {
        let share = share.clamp(1e-6, 1.0);
        match *self {
            // The reactance of an inductor grows with its size, that of a capacitor falls,
            // and for parts to ground it is the other way about.
            Element::SeriesL(henries) => Element::SeriesL(henries * share),
            Element::SeriesC(farads) => Element::SeriesC(farads / share),
            Element::ShuntL(henries) => Element::ShuntL(henries / share),
            Element::ShuntC(farads) => Element::ShuntC(farads * share),
            Element::Line { cable, metres } => Element::Line {
                cable,
                metres: metres * share,
            },
        }
    }

    /// The four numbers (A, B, C, D) that say what the element does to the voltage and the
    /// current passing through it at a frequency.
    fn chain(&self, hertz: f64) -> [Cx; 4] {
        let omega = TAU * hertz;
        match *self {
            Element::SeriesL(henries) => [Cx::ONE, cx(0.0, omega * henries), Cx::ZERO, Cx::ONE],
            Element::SeriesC(farads) => {
                [Cx::ONE, cx(0.0, -1.0 / (omega * farads)), Cx::ZERO, Cx::ONE]
            }
            Element::ShuntL(henries) => {
                [Cx::ONE, Cx::ZERO, cx(0.0, -1.0 / (omega * henries)), Cx::ONE]
            }
            Element::ShuntC(farads) => [Cx::ONE, Cx::ZERO, cx(0.0, omega * farads), Cx::ONE],
            Element::Line { cable, metres } => {
                let cable = &CABLES[cable.min(CABLES.len() - 1)];
                // Nepers and radians along the whole length.
                let loss = cable.loss_db(metres, hertz) / 8.685_889_638;
                let turn = TAU * metres / cable.wavelength(hertz);
                let cosh = cx(loss.cosh() * turn.cos(), loss.sinh() * turn.sin());
                let sinh = cx(loss.sinh() * turn.cos(), loss.cosh() * turn.sin());
                let z0 = cx(cable.z0, 0.0);
                [cosh, z0 * sinh, sinh / z0, cosh]
            }
        }
    }
}

fn cascade(first: [Cx; 4], second: [Cx; 4]) -> [Cx; 4] {
    [
        first[0] * second[0] + first[1] * second[2],
        first[0] * second[1] + first[1] * second[3],
        first[2] * second[0] + first[3] * second[2],
        first[2] * second[1] + first[3] * second[3],
    ]
}

/// What the radio sees and what the antenna gets, for a chain of elements listed from the
/// radio to the antenna.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    /// The impedance at the radio's pin, Ω.
    pub z: Cx,
    /// The reflection there, measured against what the radio wants.
    pub gamma: Cx,
    /// The share of the radio's power that is accepted instead of reflected.
    pub accepted: f64,
    /// The share of the accepted power that survives the chain and reaches the antenna.
    pub through: f64,
}

impl Seen {
    /// The share of the radio's power that reaches the antenna.
    pub fn delivered(&self) -> f64 {
        self.accepted * self.through
    }
}

pub fn seen(elements: &[Element], load: Cx, hertz: f64, wanted: f64) -> Seen {
    let mut all = [Cx::ONE, Cx::ZERO, Cx::ZERO, Cx::ONE];
    for element in elements {
        all = cascade(all, element.chain(hertz));
    }
    let [a, b, c, d] = all;
    let z = (a * load + b) / (c * load + d);
    let gamma = reflection(z, wanted);
    // With V at the radio's pin: the antenna's voltage is V / (A + B / ZL).
    let at_load = (a + b / load).recip();
    let into_load = at_load.abs().powi(2) * load.re / (load.abs().powi(2));
    let into_chain = z.re / z.abs().powi(2);
    let through = if into_chain > 0.0 {
        (into_load / into_chain).clamp(0.0, 1.0)
    } else {
        0.0
    };
    Seen {
        z,
        gamma,
        accepted: (1.0 - gamma.abs().powi(2)).clamp(0.0, 1.0),
        through,
    }
}

/// The impedance seen looking into `elements` (listed from the radio to the antenna) from
/// the place before element `from`.
pub fn seen_from(elements: &[Element], from: usize, load: Cx, hertz: f64) -> Cx {
    let mut z = load;
    for element in elements[from.min(elements.len())..].iter().rev() {
        let [a, b, c, d] = element.chain(hertz);
        z = (a * z + b) / (c * z + d);
    }
    z
}

/// What a kind of antenna looks like, for its picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Chip,
    Whip,
    Dipole,
    Folded,
    Yagi(usize),
    Trace,
    Coil,
    Load,
}

/// An antenna, as the radio's end of the cable sees it.
#[derive(Clone, Copy, Debug)]
pub struct Antenna {
    pub name: &'static str,
    pub about: &'static str,
    pub shape: Shape,
    /// The frequency it is made for, Hz. `None` for one that is cut to whatever the radio
    /// uses.
    pub made_for: Option<f64>,
    /// At that frequency: its resistance and whatever reactance is left over, Ω.
    pub ohms: Cx,
    /// How sharply it is tuned: its reactance changes by `2 R Q` per unit of relative
    /// frequency.
    pub q: f64,
    /// Gain in its best direction, dBi.
    pub gain: f64,
}

pub const ANTENNAS: &[Antenna] = &[
    Antenna {
        name: "Chip antenna on a small board",
        about: "A ceramic chip antenna such as the Johanson 2450AT18B100E, as it might \
                measure on a board smaller than its datasheet's: an example, not a \
                measurement. Every board is different, which is why it is matched.",
        shape: Shape::Chip,
        made_for: Some(2.45e9),
        ohms: cx(28.0, -22.0),
        q: 14.0,
        gain: 1.5,
    },
    Antenna {
        name: "Johanson 2450AT18B100E, as its datasheet",
        about: "The 3.2 x 1.6 mm ceramic chip antenna for 2.4 GHz on the manufacturer's \
                test board with its matching parts: 50 Ω, return loss 9.5 dB or better from \
                2400 to 2500 MHz, 1.5 dBi peak gain.",
        shape: Shape::Chip,
        made_for: Some(2.45e9),
        ohms: cx(50.0, 0.0),
        q: 17.0,
        gain: 1.5,
    },
    Antenna {
        name: "Quarter-wave whip",
        about: "A wire a quarter of a wave long, standing on a ground plane. About 36 Ω.",
        shape: Shape::Whip,
        made_for: None,
        ohms: cx(36.5, 0.0),
        q: 8.0,
        gain: 2.5,
    },
    Antenna {
        name: "Half-wave dipole",
        about: "Two wires, each a quarter of a wave, end to end. The antenna all others are \
                measured against: 73 Ω, 2.15 dBi.",
        shape: Shape::Dipole,
        made_for: None,
        ohms: cx(73.0, 0.0),
        q: 10.0,
        gain: 2.15,
    },
    Antenna {
        name: "Folded dipole",
        about: "A dipole folded back on itself. Four times the resistance of a dipole, about \
                290 Ω, and a wider band.",
        shape: Shape::Folded,
        made_for: None,
        ohms: cx(292.0, 0.0),
        q: 6.0,
        gain: 2.15,
    },
    Antenna {
        name: "Yagi-Uda, 3 elements",
        about: "A dipole with a reflector behind it and a director in front. It listens \
                and sends mostly one way: about 7 dBi. The other elements pull its \
                resistance down to about 25 Ω.",
        shape: Shape::Yagi(3),
        made_for: None,
        ohms: cx(25.0, 0.0),
        q: 18.0,
        gain: 7.1,
    },
    Antenna {
        name: "Yagi-Uda, 5 elements",
        about: "Three directors: a narrower beam and about 9.5 dBi. Longer still, and it \
                gains about 1.5 dB for every doubling of its length.",
        shape: Shape::Yagi(5),
        made_for: None,
        ohms: cx(22.0, 0.0),
        q: 24.0,
        gain: 9.5,
    },
    Antenna {
        name: "Printed inverted-F",
        about: "The bent trace at the end of an ESP32 module's board. Designed to be near \
                50 Ω with no extra parts.",
        shape: Shape::Trace,
        made_for: Some(2.45e9),
        ohms: cx(45.0, 5.0),
        q: 9.0,
        gain: 2.0,
    },
    Antenna {
        name: "Spring antenna, 433 MHz",
        about: "The small coil sold with LoRa modules. Far shorter than a quarter wave, so \
                it is sharply tuned, has a low resistance and loses a few dB.",
        shape: Shape::Coil,
        made_for: Some(433.92e6),
        ohms: cx(22.0, 8.0),
        q: 35.0,
        gain: -1.0,
    },
    Antenna {
        name: "50 Ω test load",
        about: "A resistor in a plug. It radiates nothing: it is for testing a transmitter.",
        shape: Shape::Load,
        made_for: None,
        ohms: cx(50.0, 0.0),
        q: 0.0,
        gain: -100.0,
    },
];

impl Antenna {
    /// Its impedance at a frequency. `band` is the frequency the radio uses, which an
    /// antenna without one of its own is cut for.
    pub fn impedance(&self, hertz: f64, band: f64) -> Cx {
        let centre = self.made_for.unwrap_or(band);
        let detuning = hertz / centre - centre / hertz;
        cx(self.ohms.re, self.ohms.im + self.ohms.re * self.q * detuning)
    }
}

/// How a radio is set, which decides how weak a signal it still hears.
#[derive(Clone, Copy, Debug)]
pub struct Mode {
    pub name: &'static str,
    /// The weakest signal it receives, dBm.
    pub sensitivity: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Radio {
    pub name: &'static str,
    pub about: &'static str,
    /// The frequency it is usually used at, and all it can be tuned to, Hz.
    pub hertz: f64,
    pub band: (f64, f64),
    /// The band it is used in: narrower, where the rules for radio leave only a part free.
    pub used: (f64, f64),
    /// Its transmit power, dBm.
    pub power: f64,
    /// The resistance it wants to see at its antenna pin, Ω.
    pub wants: f64,
    pub modes: &'static [Mode],
}

pub const RADIOS: &[Radio] = &[
    Radio {
        name: "ESP32-S3 chip",
        about: "The bare chip, as on a board of your own. Its radio pin wants to see 35 Ω, \
                not 50: Espressif asks for a capacitor, an inductor and a capacitor between \
                it and the antenna.",
        hertz: 2.45e9,
        band: (2.4e9, 2.5e9),
        used: (2.4e9, 2.4835e9),
        power: 20.0,
        wants: 35.0,
        modes: &[
            Mode {
                name: "Wi-Fi b, 1 Mbit/s",
                sensitivity: -98.0,
            },
            Mode {
                name: "Wi-Fi n, 72 Mbit/s",
                sensitivity: -75.0,
            },
            Mode {
                name: "Bluetooth, 125 kbit/s",
                sensitivity: -104.0,
            },
            Mode {
                name: "Bluetooth, 1 Mbit/s",
                sensitivity: -97.0,
            },
        ],
    },
    Radio {
        name: "nRF24L01+",
        about: "A small 2.4 GHz radio for short links between microcontrollers. One \
                milliwatt, 50 Ω.",
        hertz: 2.45e9,
        band: (2.4e9, 2.525e9),
        used: (2.4e9, 2.525e9),
        power: 0.0,
        wants: 50.0,
        modes: &[
            Mode {
                name: "250 kbit/s",
                sensitivity: -94.0,
            },
            Mode {
                name: "1 Mbit/s",
                sensitivity: -85.0,
            },
            Mode {
                name: "2 Mbit/s",
                sensitivity: -82.0,
            },
        ],
    },
    Radio {
        name: "SX1278 LoRa, 433 MHz",
        about: "A long-range, slow radio, as on the Ra-02 module. The slower it is set (a \
                higher spreading factor), the weaker the signal it still hears.",
        hertz: 433.92e6,
        band: (410e6, 525e6),
        used: (433.05e6, 434.79e6),
        power: 17.0,
        wants: 50.0,
        modes: &[
            Mode {
                name: "SF7, 125 kHz: fastest",
                sensitivity: -123.0,
            },
            Mode {
                name: "SF9, 125 kHz",
                sensitivity: -129.0,
            },
            Mode {
                name: "SF12, 125 kHz: farthest",
                sensitivity: -136.0,
            },
        ],
    },
    Radio {
        name: "SX1276 LoRa, 915 MHz",
        about: "The same radio for the 868 and 915 MHz bands, as on the RFM95W module.",
        hertz: 915e6,
        band: (862e6, 928e6),
        used: (902e6, 928e6),
        power: 17.0,
        wants: 50.0,
        modes: &[
            Mode {
                name: "SF7, 125 kHz: fastest",
                sensitivity: -123.0,
            },
            Mode {
                name: "SF9, 125 kHz",
                sensitivity: -129.0,
            },
            Mode {
                name: "SF12, 125 kHz: farthest",
                sensitivity: -136.0,
            },
        ],
    },
];

/// What is lost on the way through empty space, in dB, between two antennas `metres` apart.
pub fn path_loss_db(metres: f64, hertz: f64) -> f64 {
    20.0 * (4.0 * PI * metres.max(1e-3) * hertz / C0).log10()
}

/// How far apart two stations can be in empty space with `budget` dB to lose on the way.
pub fn reach_metres(budget: f64, hertz: f64) -> f64 {
    10f64.powf(budget / 20.0) * C0 / (4.0 * PI * hertz)
}

/// The preferred sizes parts are made in: twenty-four to the decade.
pub const E24: [f64; 24] = [
    1.0, 1.1, 1.2, 1.3, 1.5, 1.6, 1.8, 2.0, 2.2, 2.4, 2.7, 3.0, 3.3, 3.6, 3.9, 4.3, 4.7, 5.1, 5.6,
    6.2, 6.8, 7.5, 8.2, 9.1,
];

/// The size of that series nearest to `value`, counted by ratio.
pub fn nearest_e24(value: f64) -> f64 {
    if !(value > 0.0) || !value.is_finite() {
        return value;
    }
    let decade = 10f64.powf(value.log10().floor());
    let mut best = decade;
    for step in E24.iter().map(|step| step * decade).chain([10.0 * decade]) {
        if (step / value).ln().abs() < (best / value).ln().abs() {
            best = step;
        }
    }
    best
}

/// How far two stations reach over flat, open ground with `budget` dB to lose on the way,
/// their antennas `height` and `other_height` metres up.
///
/// Near by, the loss is that of empty space. Further out the wave that bounces off the ground
/// arrives too and cancels much of the direct one: from there the loss grows with the fourth
/// power of the distance and no longer depends on the frequency (the two-ray model). And
/// nothing reaches past the horizon.
pub fn ground_reach(budget: f64, hertz: f64, height: f64, other_height: f64) -> Reach {
    let heights = (height * other_height).max(1e-6);
    // Where the two rules meet.
    let turn = 4.0 * PI * heights * hertz / C0;
    let (metres, limit) = if budget <= path_loss_db(turn, hertz) {
        (reach_metres(budget, hertz), Limit::Space)
    } else {
        (heights.sqrt() * 10f64.powf(budget / 40.0), Limit::Ground)
    };
    // The radio horizon, with the usual bending of the air (a four-thirds Earth).
    let horizon = 4120.0 * (height.max(0.0).sqrt() + other_height.max(0.0).sqrt());
    if metres > horizon {
        Reach {
            metres: horizon,
            limit: Limit::Horizon,
        }
    } else {
        Reach { metres, limit }
    }
}

/// What a link runs out of first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    /// The spreading of the wave in space.
    Space,
    /// The reflection from the ground, which cancels the direct wave.
    Ground,
    /// The curve of the Earth.
    Horizon,
}

#[derive(Clone, Copy, Debug)]
pub struct Reach {
    pub metres: f64,
    pub limit: Limit,
}

/// A chain that is matched: the cables of `elements` are kept, the other parts are taken
/// out, and new ones are put in where they belong.
///
/// A cable only carries power well when its far end looks like the cable itself, so the
/// antenna is matched to the cable right at the antenna. What then arrives at the radio is
/// matched to what the radio wants, if it is not that already. `which` chooses between the
/// two answers there usually are. `None` when nothing needs doing.
pub fn matched(
    elements: &[Element],
    load: Cx,
    wanted: f64,
    hertz: f64,
    which: usize,
) -> Option<Vec<Element>> {
    let mut chain: Vec<Element> = elements
        .iter()
        .copied()
        .filter(Element::is_cable)
        .collect();
    let choose = |networks: Vec<Vec<Element>>| -> Option<Vec<Element>> {
        let count = networks.len();
        networks.into_iter().nth(which % count.max(1))
    };
    let mut added = false;
    if let Some(&Element::Line { cable, .. }) = chain.last() {
        let cable = &CABLES[cable.min(CABLES.len() - 1)];
        if reflection(load, cable.z0).abs() > 1e-6 {
            if let Some(network) = choose(l_networks(load, cable.z0, hertz)) {
                chain.extend(network);
                added = true;
            }
        }
    }
    let arriving = seen_from(&chain, 0, load, hertz);
    if reflection(arriving, wanted).abs() > 1e-6 {
        if let Some(network) = choose(l_networks(arriving, wanted, hertz)) {
            chain.splice(0..0, network);
            added = true;
        }
    }
    (added || chain.len() != elements.len()).then_some(chain)
}

/// The size of element `index` that brings the place it ends at on the chart nearest to
/// `target`, a reflection measured against `wanted`: what dragging its dot asks for.
pub fn fitted(
    elements: &[Element],
    index: usize,
    load: Cx,
    hertz: f64,
    wanted: f64,
    target: Cx,
) -> f64 {
    let element = elements[index];
    let beyond = seen_from(elements, index + 1, load, hertz);
    let miss = |size: f64| {
        let z = seen_from(&[element.with_size(size)], 0, beyond, hertz);
        (reflection(z, wanted) - target).abs()
    };
    let (least, most) = element.sizes(hertz);
    // A cable's dot goes round evenly with its length; a part's, with the logarithm of its
    // size.
    let even = element.is_cable();
    let at = |share: f64| {
        if even {
            least + (most - least) * share
        } else {
            least * (most / least).powf(share)
        }
    };
    const STEPS: usize = 240;
    let mut best = 0;
    let mut least_miss = f64::INFINITY;
    for step in 0..=STEPS {
        let found = miss(at(step as f64 / STEPS as f64));
        if found < least_miss {
            least_miss = found;
            best = step;
        }
    }
    // Then closer, between the neighbours of the best one.
    let mut low = best.saturating_sub(1) as f64 / STEPS as f64;
    let mut high = (best + 1).min(STEPS) as f64 / STEPS as f64;
    for _ in 0..40 {
        let third = (high - low) / 3.0;
        if miss(at(low + third)) < miss(at(high - third)) {
            high -= third;
        } else {
            low += third;
        }
    }
    at(0.5 * (low + high))
}

/// The networks of one part in series and one to ground that turn `load` into a pure
/// resistance of `wanted` at a frequency: usually two of them. Each is listed from the radio
/// to the antenna. A load that already has the right resistance needs one part only, to
/// cancel its reactance. There are none when the load is matched already, or has no
/// resistance to work with.
pub fn l_networks(load: Cx, wanted: f64, hertz: f64) -> Vec<Vec<Element>> {
    let omega = TAU * hertz;
    let (r, x) = (load.re, load.im);
    if !(r > 0.0) || !(wanted > 0.0) {
        return Vec::new();
    }
    let series = |reactance: f64| {
        if reactance >= 0.0 {
            Element::SeriesL(reactance / omega)
        } else {
            Element::SeriesC(-1.0 / (omega * reactance))
        }
    };
    let shunt = |susceptance: f64| {
        if susceptance >= 0.0 {
            Element::ShuntC(susceptance / omega)
        } else {
            Element::ShuntL(-1.0 / (omega * susceptance))
        }
    };
    let mut found = Vec::new();
    if (r - wanted).abs() <= 1e-9 * wanted {
        // Already the right resistance: only the reactance is left to cancel.
        if x.abs() > 1e-9 * wanted {
            found.push(vec![series(-x)]);
        }
    } else if r > wanted {
        // The part to ground stands at the antenna, the part in series at the radio.
        let root = (r / wanted).sqrt() * (r * r + x * x - wanted * r).max(0.0).sqrt();
        for sign in [1.0, -1.0] {
            let susceptance = (x + sign * root) / (r * r + x * x);
            let reactance = 1.0 / susceptance + x * wanted / r - wanted / (susceptance * r);
            found.push(vec![series(reactance), shunt(susceptance)]);
        }
    } else {
        // The part in series stands at the antenna, the part to ground at the radio.
        let root = (r * (wanted - r)).sqrt();
        for sign in [1.0, -1.0] {
            let reactance = sign * root - x;
            let susceptance = sign * ((wanted - r) / r).sqrt() / wanted;
            found.push(vec![shunt(susceptance), series(reactance)]);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(value: f64, expected: f64, share: f64) -> bool {
        (value - expected).abs() <= share * expected.abs().max(1e-12)
    }

    #[test]
    fn reflections_match_the_textbook() {
        // A load of 100 + j50 Ω on a 50 Ω line: reflection 0.4 + j0.2, SWR 2.62.
        let gamma = reflection(cx(100.0, 50.0), 50.0);
        assert!(close(gamma.re, 0.4, 1e-9) && close(gamma.im, 0.2, 1e-9));
        assert!(close(vswr(gamma.abs()), 2.618, 1e-3));
        assert!(close(return_loss_db(gamma.abs()), 6.99, 1e-3));
        let back = impedance_of(gamma, 50.0);
        assert!(close(back.re, 100.0, 1e-9) && close(back.im, 50.0, 1e-9));
        // A match reflects nothing; a short reflects everything, upside down.
        assert!(reflection(cx(50.0, 0.0), 50.0).abs() < 1e-12);
        assert!(close(reflection(cx(0.0, 0.0), 50.0).re, -1.0, 1e-12));
    }

    #[test]
    fn an_l_network_matches_as_in_the_textbook() {
        // Pozar, example 5.1: 200 - j100 Ω to a 100 Ω line at 500 MHz. The two answers are
        // a 0.92 pF capacitor to ground with 38.8 nH in series, and 46.1 nH to ground with
        // 2.61 pF in series.
        let load = cx(200.0, -100.0);
        let networks = l_networks(load, 100.0, 500e6);
        assert_eq!(networks.len(), 2);
        let mut parts: Vec<(f64, f64)> = Vec::new();
        for network in &networks {
            let result = seen(network, load, 500e6, 100.0);
            assert!(result.gamma.abs() < 1e-9, "{:?} leaves {:?}", network, result.z);
            assert!(close(result.delivered(), 1.0, 1e-9));
            match network.as_slice() {
                &[Element::SeriesL(henries), Element::ShuntC(farads)] => parts.push((henries, farads)),
                &[Element::SeriesC(farads), Element::ShuntL(henries)] => parts.push((henries, farads)),
                other => panic!("unexpected network {other:?}"),
            }
        }
        assert!(parts.iter().any(|&(l, c)| close(l, 38.8e-9, 0.01) && close(c, 0.92e-12, 0.01)));
        assert!(parts.iter().any(|&(l, c)| close(l, 46.1e-9, 0.01) && close(c, 2.61e-12, 0.01)));
    }

    #[test]
    fn every_antenna_can_be_matched_to_every_radio() {
        for radio in RADIOS {
            for antenna in ANTENNAS {
                let load = antenna.impedance(radio.hertz, radio.hertz);
                let before = seen(&[], load, radio.hertz, radio.wants);
                let networks = l_networks(load, radio.wants, radio.hertz);
                // Nothing to do only when nothing is reflected already.
                assert_eq!(networks.is_empty(), before.gamma.abs() < 1e-9, "{}", antenna.name);
                for network in networks {
                    let after = seen(&network, load, radio.hertz, radio.wants);
                    assert!(
                        after.gamma.abs() < 1e-9,
                        "{} to {}: {:?}",
                        antenna.name,
                        radio.name,
                        after.z
                    );
                    assert!(after.accepted >= before.accepted - 1e-9);
                    // Inductors and capacitors lose nothing.
                    assert!(close(after.through, 1.0, 1e-9));
                }
            }
        }
        // The creator's own case: the chip antenna example to the ESP32-S3's 35 Ω comes out
        // at parts of the sizes Espressif names: a few nanohenries, about a picofarad.
        let load = ANTENNAS[0].impedance(2.45e9, 2.45e9);
        let networks = l_networks(load, 35.0, 2.45e9);
        assert!(networks.iter().any(|network| matches!(
            network.as_slice(),
            &[Element::ShuntC(farads), Element::SeriesL(henries)]
                if close(henries, 2.34e-9, 0.02) && close(farads, 0.93e-12, 0.02)
        )));
    }

    #[test]
    fn cable_turns_and_loses_as_it_should() {
        let rg58 = CABLES.iter().position(|cable| cable.name == "RG-58").unwrap();
        let hertz = 433e6;
        let cable = &CABLES[rg58];
        // A quarter of a wave of cable turns a load into Z0² / ZL.
        let quarter = Element::Line {
            cable: rg58,
            metres: 0.25 * cable.wavelength(hertz),
        };
        let result = seen(&[quarter], cx(100.0, 0.0), hertz, 50.0);
        assert!(close(result.z.re, 25.0, 0.02), "{:?}", result.z);
        assert!(result.z.im.abs() < 0.5);
        // Half a wave brings it back.
        let half = Element::Line {
            cable: rg58,
            metres: 0.5 * cable.wavelength(hertz),
        };
        let result = seen(&[half], cx(100.0, 0.0), hertz, 50.0);
        assert!(close(result.z.re, 100.0, 0.03), "{:?}", result.z);
        // Ten metres into a matched load lose what the table says, and nothing reflects.
        let long = Element::Line {
            cable: rg58,
            metres: 10.0,
        };
        let result = seen(&[long], cx(50.0, 0.0), hertz, 50.0);
        assert!(result.gamma.abs() < 1e-9);
        let lost = -10.0 * result.through.log10();
        assert!(close(lost, cable.loss_db(10.0, hertz), 1e-6), "{lost} dB");
        assert!(close(lost, 3.95, 0.02));
        // Loss grows with frequency, and thin cable loses more than thick.
        assert!(cable.loss_db(1.0, 2.4e9) > 2.0 * cable.loss_db(1.0, 433e6));
        assert!(CABLES[0].loss_1ghz > 15.0 * CABLES[CABLES.len() - 1].loss_1ghz);
    }

    #[test]
    fn a_link_reaches_as_far_as_the_formula_says() {
        // 100 m at 2.45 GHz loses 80.2 dB; a kilometre at 433 MHz, 85.2 dB.
        assert!(close(path_loss_db(100.0, 2.45e9), 80.2, 2e-3));
        assert!(close(path_loss_db(1000.0, 433e6), 85.2, 2e-3));
        // And the other way round.
        assert!(close(reach_metres(80.2, 2.45e9), 100.0, 0.01));
        // Twice as far costs 6 dB.
        assert!(close(path_loss_db(200.0, 915e6) - path_loss_db(100.0, 915e6), 6.02, 1e-3));
    }

    #[test]
    fn an_antenna_is_tuned_to_its_frequency() {
        let dipole = ANTENNAS.iter().find(|antenna| antenna.shape == Shape::Dipole).unwrap();
        // Cut for the band in use: no reactance there, more of it the further off.
        let at = dipole.impedance(433e6, 433e6);
        assert_eq!(at, cx(73.0, 0.0));
        let above = dipole.impedance(450e6, 433e6);
        let below = dipole.impedance(416e6, 433e6);
        assert!(above.im > 10.0 && below.im < -10.0);
        // The chip antenna keeps to 2.45 GHz whatever the radio.
        let chip = &ANTENNAS[1];
        assert_eq!(chip.impedance(2.45e9, 433e6), cx(50.0, 0.0));
        // Its datasheet's return loss, 9.5 dB at the band edges, is what its Q gives.
        let edge = reflection(chip.impedance(2.5e9, 2.45e9), 50.0).abs();
        assert!(close(return_loss_db(edge), 9.6, 0.08), "{}", return_loss_db(edge));
    }

    #[test]
    fn a_grown_element_ends_where_the_whole_one_does() {
        let load = cx(28.0, -22.0);
        for element in [
            Element::SeriesL(2.4e-9),
            Element::SeriesC(1.2e-12),
            Element::ShuntL(4.7e-9),
            Element::ShuntC(1.0e-12),
            Element::Line { cable: 0, metres: 0.05 },
        ] {
            // Hardly there, it leaves the load as it is.
            let start = seen(&[element.grown(0.0)], load, 2.45e9, 50.0).z;
            assert!((start - load).abs() < 0.2, "{element:?}: {start:?}");
            let end = seen(&[element.grown(1.0)], load, 2.45e9, 50.0).z;
            let whole = seen(&[element], load, 2.45e9, 50.0).z;
            assert!((end - whole).abs() < 1e-9);
        }
        assert_eq!(seen_from(&[Element::SeriesL(1e-9)], 1, load, 2.45e9), load);
    }

    #[test]
    fn parts_are_rounded_to_sizes_that_are_made() {
        assert!(close(nearest_e24(2.34e-9), 2.4e-9, 1e-9));
        assert!(close(nearest_e24(0.93e-12), 0.91e-12, 1e-9));
        assert!(close(nearest_e24(1.0), 1.0, 1e-12));
        // The nearest may be the first of the next decade.
        assert!(close(nearest_e24(9.6e-9), 10e-9, 1e-9));
        // Nearest by ratio, not by difference.
        assert!(close(nearest_e24(4.5), 4.7, 1e-9));
        assert_eq!(nearest_e24(0.0), 0.0);
        assert_eq!(
            Element::SeriesL(2.34e-9).rounded(),
            Element::SeriesL(nearest_e24(2.34e-9))
        );
        assert_eq!(
            Element::Line { cable: 4, metres: 1.2345 }.rounded(),
            Element::Line { cable: 4, metres: 1.23 }
        );
    }

    #[test]
    fn the_ground_shortens_a_long_link() {
        // Two stations 1.5 m up at 2.45 GHz: the rules meet at 231 m.
        let turn = 4.0 * PI * 1.5 * 1.5 * 2.45e9 / C0;
        assert!(close(turn, 231.0, 0.01), "{turn}");
        let at_turn = path_loss_db(turn, 2.45e9);
        // Short of that, it is the reach of empty space.
        // (Six decibels, to be exact 6.02, are a factor of two in distance.)
        let double = 20.0 * 2f64.log10();
        let near = ground_reach(at_turn - double, 2.45e9, 1.5, 1.5);
        assert_eq!(near.limit, Limit::Space);
        assert!(close(near.metres, 0.5 * turn, 1e-9));
        // The two rules agree where they meet.
        let just_under = ground_reach(at_turn - 1e-6, 2.45e9, 1.5, 1.5).metres;
        let just_over = ground_reach(at_turn + 1e-6, 2.45e9, 1.5, 1.5).metres;
        assert!(close(just_under, just_over, 1e-5));
        // Beyond it, it takes twice as many decibels to double the distance.
        let far = ground_reach(at_turn + 2.0 * double, 2.45e9, 1.5, 1.5);
        assert_eq!(far.limit, Limit::Ground);
        assert!(close(far.metres, 2.0 * turn, 1e-9));
        // A hundred decibels at 2.45 GHz: about half a kilometre, where space alone would
        // give a whole one.
        let wifi = ground_reach(101.0, 2.45e9, 1.5, 1.5);
        assert!(close(wifi.metres, 502.0, 0.01), "{}", wifi.metres);
        assert!(reach_metres(101.0, 2.45e9) > 1000.0);
        // And however much there is to lose, nothing reaches past the horizon: 10 km for
        // two stations at head height.
        let lora = ground_reach(180.0, 433e6, 1.5, 1.5);
        assert_eq!(lora.limit, Limit::Horizon);
        assert!(close(lora.metres, 10_090.0, 0.01), "{}", lora.metres);
        // Higher antennas see further.
        assert!(ground_reach(180.0, 433e6, 10.0, 10.0).metres > 2.0 * lora.metres);
    }

    #[test]
    fn a_whole_chain_is_matched_where_it_should_be() {
        let hertz = 915e6;
        let yagi = ANTENNAS.iter().find(|antenna| antenna.shape == Shape::Yagi(5)).unwrap();
        let load = yagi.impedance(hertz, hertz);
        let rg58 = CABLES.iter().position(|cable| cable.name == "RG-58").unwrap();
        let cable = Element::Line { cable: rg58, metres: 10.0 };

        // With no cable, two parts at the radio.
        let plain = matched(&[], load, 50.0, hertz, 0).unwrap();
        assert_eq!(plain.len(), 2);
        assert!(seen(&plain, load, hertz, 50.0).gamma.abs() < 1e-9);
        // The other answer is made of other parts and matches as well.
        let other = matched(&[], load, 50.0, hertz, 1).unwrap();
        assert_ne!(plain, other);
        assert!(seen(&other, load, hertz, 50.0).gamma.abs() < 1e-9);

        // With a cable, the parts go to the antenna's end of it: nothing then bounces along
        // the cable, and it loses only what its table says.
        let old = [Element::SeriesL(5e-9), cable, Element::ShuntC(3e-12)];
        let chain = matched(&old, load, 50.0, hertz, 0).unwrap();
        assert_eq!(chain.len(), 3);
        assert_eq!(chain[0], cable);
        let result = seen(&chain, load, hertz, 50.0);
        assert!(result.gamma.abs() < 1e-9);
        let at_cable_end = seen_from(&chain, 1, load, hertz);
        assert!(reflection(at_cable_end, 50.0).abs() < 1e-9);
        let lost = -10.0 * result.delivered().log10();
        assert!(close(lost, CABLES[rg58].loss_db(10.0, hertz), 1e-6), "{lost}");
        // Matched at the radio's end instead, the same cable loses more: the wave goes up
        // and down it more than once.
        let at_radio = {
            let arriving = seen_from(&[cable], 0, load, hertz);
            let mut chain = l_networks(arriving, 50.0, hertz).remove(0);
            chain.push(cable);
            chain
        };
        let worse = seen(&at_radio, load, hertz, 50.0);
        assert!(worse.gamma.abs() < 1e-9);
        assert!(worse.delivered() < result.delivered() - 0.02);

        // A radio that wants something else than the cable gets parts of its own as well.
        let chip = matched(&[cable], load, 35.0, hertz, 0).unwrap();
        assert_eq!(chip.len(), 5);
        assert_eq!(chip[2], cable);
        assert!(seen(&chip, load, hertz, 35.0).gamma.abs() < 1e-9);

        // Nothing to do for a load that is right already; parts that are in the way of one
        // are taken out.
        assert!(matched(&[], cx(50.0, 0.0), 50.0, hertz, 0).is_none());
        assert!(matched(&[cable], cx(50.0, 0.0), 50.0, hertz, 0).is_none());
        assert_eq!(
            matched(&[Element::SeriesL(5e-9)], cx(50.0, 0.0), 50.0, hertz, 0),
            Some(Vec::new())
        );
    }

    #[test]
    fn a_dragged_dot_finds_the_size_that_puts_it_there() {
        let hertz = 2.45e9;
        let load = cx(28.0, -22.0);
        let chain = [
            Element::ShuntC(0.9e-12),
            Element::SeriesL(2.4e-9),
            Element::Line { cable: 0, metres: 0.031 },
            Element::SeriesC(1.8e-12),
            Element::ShuntL(3.9e-9),
        ];
        for index in 0..chain.len() {
            // Where this element ends on the chart.
            let target = reflection(seen_from(&chain, index, load, hertz), 35.0);
            // Start from another size and ask for that place.
            let mut moved = chain;
            moved[index] = if chain[index].is_cable() {
                chain[index].with_size(0.012)
            } else {
                chain[index].with_size(chain[index].size() * 3.7)
            };
            let size = fitted(&moved, index, load, hertz, 35.0, target);
            assert!(
                close(size, chain[index].size(), 2e-3),
                "{:?} came back as {size}",
                chain[index]
            );
        }
        // A place the element cannot reach gives the nearest it can: still a size it has.
        let size = fitted(&chain, 1, load, hertz, 35.0, cx(-0.9, 0.0));
        let (least, most) = chain[1].sizes(hertz);
        assert!(size >= least * 0.999 && size <= most * 1.001);
    }

    #[test]
    fn sizes_and_reactances_are_what_the_formulas_say() {
        // 2.4 nH at 2.45 GHz is +j36.9 Ω; 1 pF is -j65 Ω.
        assert!(close(Element::SeriesL(2.4e-9).reactance(2.45e9).unwrap(), 36.95, 1e-3));
        assert!(close(Element::ShuntC(1e-12).reactance(2.45e9).unwrap(), -64.96, 1e-3));
        assert!(Element::Line { cable: 0, metres: 1.0 }.reactance(2.45e9).is_none());
        for element in [Element::SeriesL(1e-9), Element::ShuntC(1e-12)] {
            let (least, most) = element.sizes(433e6);
            assert!(least < element.size() && element.size() < most);
            assert_eq!(element.with_size(most).size(), most);
        }
        // A cable is tried over the half wave it is in.
        let cable = Element::Line { cable: 4, metres: 1.0 };
        let half = 0.5 * CABLES[4].wavelength(433e6);
        let (least, most) = cable.sizes(433e6);
        assert!(least <= 1.0 && 1.0 < most);
        assert!(close(most - least, half, 1e-12));
        assert_eq!(cable.unit(), "m");
    }
}
