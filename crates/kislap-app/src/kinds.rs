//! The kinds a passive part comes in: what a resistor, a capacitor and a coil are made of.
//!
//! A circuit in a book has "a capacitor". A drawer has ceramic ones, film ones, electrolytic
//! ones and tantalum ones, and they are not the same part: they differ in how exact they are,
//! in what they lose, in what they stand, and in how they fail. Here is what Kislap knows of
//! each kind. The numbers are typical ones from the makers' catalogues: good for learning
//! and for a first design.
//!
//! The first kind of each is the part as a book draws it: exact, and without losses. Circuits
//! made before there were kinds are of that kind, and what was worked out for them stays so.

use serde::{Deserialize, Serialize};

/// What a resistor is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResKind {
    /// The tan one of every kit.
    #[default]
    CarbonFilm,
    /// The blue one: exact.
    MetalFilm,
    /// Grey or green: takes heat and surges.
    MetalOxide,
    /// A wire on a ceramic rod, often in a white cement block: for power.
    Wirewound,
    /// A fraction of an ohm, to measure a current by the voltage across it.
    Shunt,
}

impl ResKind {
    pub const ALL: [ResKind; 5] = [
        ResKind::CarbonFilm,
        ResKind::MetalFilm,
        ResKind::MetalOxide,
        ResKind::Wirewound,
        ResKind::Shunt,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ResKind::CarbonFilm => "Carbon film",
            ResKind::MetalFilm => "Metal film",
            ResKind::MetalOxide => "Metal oxide",
            ResKind::Wirewound => "Wirewound",
            ResKind::Shunt => "Shunt",
        }
    }

    /// What sets it apart, in a line.
    pub fn about(self) -> &'static str {
        match self {
            ResKind::CarbonFilm => "The tan one of every kit. Cheap and good enough: within 5 % of what it says.",
            ResKind::MetalFilm => "The blue one. Within 1 %, quiet, and steady when it warms: for dividers, filters and gain.",
            ResKind::MetalOxide => "Grey or green. It stands heat and surges that would crack a film resistor.",
            ResKind::Wirewound => "A wire wound on ceramic, for 5 W and more. Being a coil, it is not for fast signals.",
            ResKind::Shunt => "A fraction of an ohm, within 1 %: the current through it is read as the voltage across it.",
        }
    }

    /// How far a piece may be from what is marked on it, as a fraction.
    pub fn tolerance(self) -> f64 {
        match self {
            ResKind::CarbonFilm | ResKind::MetalOxide | ResKind::Wirewound => 0.05,
            ResKind::MetalFilm | ResKind::Shunt => 0.01,
        }
    }

    /// How much it changes for every kelvin it warms, in millionths.
    pub fn ppm_per_kelvin(self) -> f64 {
        match self {
            ResKind::CarbonFilm => -400.0,
            ResKind::MetalFilm => 50.0,
            ResKind::MetalOxide => 300.0,
            ResKind::Wirewound => 50.0,
            ResKind::Shunt => 75.0,
        }
    }

    /// The powers it is sold in, W.
    pub fn watts(self) -> &'static [f64] {
        match self {
            ResKind::CarbonFilm => &[0.125, 0.25, 0.5, 1.0, 2.0],
            ResKind::MetalFilm => &[0.125, 0.25, 0.5, 0.6, 1.0],
            ResKind::MetalOxide => &[1.0, 2.0, 3.0, 5.0],
            ResKind::Wirewound => &[5.0, 10.0, 20.0, 25.0],
            ResKind::Shunt => &[1.0, 2.0, 3.0, 5.0],
        }
    }

    /// The colour of its body, for the board: red, green, blue.
    pub fn body(self) -> [f32; 3] {
        match self {
            ResKind::CarbonFilm => [0.80, 0.66, 0.44],
            ResKind::MetalFilm => [0.36, 0.60, 0.80],
            ResKind::MetalOxide => [0.52, 0.60, 0.54],
            ResKind::Wirewound => [0.90, 0.90, 0.86],
            ResKind::Shunt => [0.72, 0.52, 0.34],
        }
    }
}

/// What a capacitor is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CapKind {
    /// As a book draws it: exact, and it loses nothing.
    #[default]
    Plain,
    /// Ceramic, C0G (NP0): small and steady.
    CeramicC0g,
    /// Ceramic, X7R: the decoupling capacitor.
    CeramicX7r,
    /// Ceramic, X5R: much capacitance in a small chip.
    CeramicX5r,
    /// Ceramic, Y5V: cheap, and far from what it says.
    CeramicY5v,
    /// Film, polyester.
    FilmPolyester,
    /// Film, polypropylene.
    FilmPolypropylene,
    /// Aluminium electrolytic: the can.
    Electrolytic,
    /// Tantalum: the small drop, or the yellow block.
    Tantalum,
    /// Solid polymer: an electrolytic with next to no resistance.
    Polymer,
    /// A supercapacitor: farads, at a few volts.
    Supercap,
    /// Silver mica: exact, for radio.
    Mica,
}

/// How a capacitor ends when it is asked too much.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapEnd {
    /// It opens: it is a gap in the circuit from then on.
    Open,
    /// It becomes a short, and what feeds it feeds the short.
    Short,
}

impl CapKind {
    pub const ALL: [CapKind; 12] = [
        CapKind::Plain,
        CapKind::CeramicC0g,
        CapKind::CeramicX7r,
        CapKind::CeramicX5r,
        CapKind::CeramicY5v,
        CapKind::FilmPolyester,
        CapKind::FilmPolypropylene,
        CapKind::Electrolytic,
        CapKind::Tantalum,
        CapKind::Polymer,
        CapKind::Supercap,
        CapKind::Mica,
    ];

    pub fn name(self) -> &'static str {
        match self {
            CapKind::Plain => "Ideal",
            CapKind::CeramicC0g => "Ceramic C0G (NP0)",
            CapKind::CeramicX7r => "Ceramic X7R",
            CapKind::CeramicX5r => "Ceramic X5R",
            CapKind::CeramicY5v => "Ceramic Y5V",
            CapKind::FilmPolyester => "Film, polyester",
            CapKind::FilmPolypropylene => "Film, polypropylene",
            CapKind::Electrolytic => "Aluminium electrolytic",
            CapKind::Tantalum => "Tantalum",
            CapKind::Polymer => "Polymer electrolytic",
            CapKind::Supercap => "Supercapacitor",
            CapKind::Mica => "Silver mica",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            CapKind::Plain => "As a book draws it: exactly its value, losing nothing. No such part is sold.",
            CapKind::CeramicC0g => "Small values that do not move with heat or voltage: tuning, timing, radio.",
            CapKind::CeramicX7r => "The capacitor beside every chip. Within 10 %; it holds less near its rated voltage.",
            CapKind::CeramicX5r => "The most capacitance for its size. Under DC it holds far less than is printed on the reel.",
            CapKind::CeramicY5v => "Cheap. It may hold a fifth of its value when it is warm or cold: for bypassing only.",
            CapKind::FilmPolyester => "The green or red box. Steady and unpolarised: audio, timing, and the X2 kind across the mains.",
            CapKind::FilmPolypropylene => "The lowest loss of all: crossovers, snubbers, resonant circuits.",
            CapKind::Electrolytic => "Much capacitance for little money, with some resistance in series. It has a plus and a minus: reversed, it swells and vents.",
            CapKind::Tantalum => "Small, steady, low resistance. Reversed, or a little over its voltage, it fails as a short and burns. Use it at half its rating.",
            CapKind::Polymer => "An electrolytic with a few milliohms in series: after switching regulators and beside processors.",
            CapKind::Supercap => "Farads, at 2.7 V or 5.5 V only, through tens of ohms: it keeps a clock or a memory alive, as a small battery would.",
            CapKind::Mica => "Within 1 % and steady for decades: filters and oscillators at radio frequencies.",
        }
    }

    /// Whether it has a plus and a minus. `None`: as its circuit was drawn.
    pub fn polarized(self) -> Option<bool> {
        match self {
            CapKind::Plain => None,
            CapKind::Electrolytic | CapKind::Tantalum | CapKind::Polymer | CapKind::Supercap => Some(true),
            _ => Some(false),
        }
    }

    /// How far a piece may be from what is marked on it, as a fraction.
    pub fn tolerance(self) -> f64 {
        match self {
            CapKind::Plain => 0.0,
            CapKind::Mica => 0.01,
            CapKind::CeramicC0g | CapKind::FilmPolypropylene => 0.05,
            CapKind::CeramicX7r | CapKind::FilmPolyester | CapKind::Tantalum => 0.10,
            CapKind::CeramicX5r | CapKind::CeramicY5v | CapKind::Electrolytic | CapKind::Polymer | CapKind::Supercap => 0.20,
        }
    }

    /// The resistance it has in series with itself, Ω: what makes ripple, and heat.
    pub fn series_ohms(self, farads: f64) -> f64 {
        let farads = farads.max(1e-15);
        match self {
            CapKind::Plain => 0.0,
            CapKind::CeramicC0g | CapKind::CeramicX5r | CapKind::FilmPolypropylene | CapKind::Mica => 0.01,
            CapKind::CeramicX7r => 0.02,
            CapKind::CeramicY5v | CapKind::FilmPolyester => 0.05,
            // The larger the can, the less: about 1.5 Ω at 100 µF.
            CapKind::Electrolytic => (1.5e-4 / farads).clamp(0.03, 30.0),
            CapKind::Tantalum => (3.0e-5 / farads).clamp(0.1, 8.0),
            CapKind::Polymer => (2.0e-6 / farads).clamp(0.005, 0.05),
            CapKind::Supercap => {
                if farads <= 1.5 {
                    30.0 / farads.sqrt()
                } else {
                    1.0 / farads
                }
            }
        }
    }

    /// What leaks through it, as a resistance across it, Ω. `None`: nothing to speak of.
    pub fn leak_ohms(self, farads: f64) -> Option<f64> {
        let microfarads = (farads * 1e6).max(1e-6);
        match self {
            // 0.01 CV microamperes: a megohm at 100 µF.
            CapKind::Electrolytic | CapKind::Polymer => Some((1e8 / microfarads).clamp(2e4, 5e8)),
            CapKind::Tantalum => Some((2e8 / microfarads).clamp(5e4, 5e8)),
            // A few microamperes for every farad.
            CapKind::Supercap => Some((5e5 / farads.max(1e-3)).clamp(2e3, 5e7)),
            _ => None,
        }
    }

    /// The values it is made in, F: the smallest and the largest.
    pub fn range(self) -> (f64, f64) {
        match self {
            CapKind::Plain => (1e-13, 100.0),
            CapKind::CeramicC0g => (1e-12, 10e-9),
            CapKind::CeramicX7r => (100e-12, 10e-6),
            CapKind::CeramicX5r => (100e-9, 100e-6),
            CapKind::CeramicY5v => (10e-9, 10e-6),
            CapKind::FilmPolyester => (1e-9, 2.2e-6),
            CapKind::FilmPolypropylene => (100e-12, 1e-6),
            CapKind::Electrolytic => (0.47e-6, 10_000e-6),
            CapKind::Tantalum => (0.1e-6, 470e-6),
            CapKind::Polymer => (10e-6, 1000e-6),
            CapKind::Supercap => (0.1, 100.0),
            CapKind::Mica => (1e-12, 10e-9),
        }
    }

    /// The voltages it is sold for, V.
    pub fn volts(self) -> &'static [f64] {
        match self {
            CapKind::Plain => &[6.3, 10.0, 16.0, 25.0, 50.0, 100.0, 250.0, 400.0, 630.0],
            CapKind::CeramicC0g | CapKind::CeramicX7r => &[16.0, 25.0, 50.0, 100.0],
            CapKind::CeramicX5r | CapKind::CeramicY5v => &[6.3, 10.0, 16.0, 25.0],
            CapKind::FilmPolyester => &[63.0, 100.0, 250.0, 400.0],
            CapKind::FilmPolypropylene => &[100.0, 250.0, 400.0, 630.0],
            CapKind::Electrolytic => &[6.3, 10.0, 16.0, 25.0, 35.0, 50.0, 63.0, 100.0, 250.0, 400.0],
            CapKind::Tantalum => &[6.3, 10.0, 16.0, 25.0, 35.0],
            CapKind::Polymer => &[6.3, 10.0, 16.0, 25.0],
            CapKind::Supercap => &[2.7, 5.5],
            CapKind::Mica => &[100.0, 300.0, 500.0],
        }
    }

    /// How much over its rated voltage ends it, as a factor, and how many volts the wrong
    /// way round do.
    pub fn limits(self) -> (f64, f64) {
        match self {
            // A tantalum has no margin: that is why it is used at half its rating.
            CapKind::Tantalum => (1.1, 0.5),
            CapKind::Supercap => (1.15, 0.5),
            _ => (1.3, 1.0),
        }
    }

    pub fn end(self) -> CapEnd {
        match self {
            CapKind::Tantalum => CapEnd::Short,
            _ => CapEnd::Open,
        }
    }
}

/// How a coil is made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoilKind {
    /// As a book draws it: its inductance and the resistance of its wire, and no limit.
    #[default]
    Plain,
    /// A few turns of wire in air: for radio.
    AirCore,
    /// The small green choke with colour bands.
    Axial,
    /// Wire on a ferrite drum, standing on the board.
    Drum,
    /// A ferrite ring.
    Toroid,
    /// The shielded square one of switching regulators.
    Shielded,
    /// A chip of a few nanohenries, for matching an antenna.
    Chip,
    /// A ferrite bead: nothing at DC, a resistor to radio frequencies.
    Bead,
}

impl CoilKind {
    pub const ALL: [CoilKind; 8] = [
        CoilKind::Plain,
        CoilKind::AirCore,
        CoilKind::Axial,
        CoilKind::Drum,
        CoilKind::Toroid,
        CoilKind::Shielded,
        CoilKind::Chip,
        CoilKind::Bead,
    ];

    pub fn name(self) -> &'static str {
        match self {
            CoilKind::Plain => "Ideal",
            CoilKind::AirCore => "Air core",
            CoilKind::Axial => "Axial choke",
            CoilKind::Drum => "Drum core",
            CoilKind::Toroid => "Toroid",
            CoilKind::Shielded => "Shielded power",
            CoilKind::Chip => "Chip inductor",
            CoilKind::Bead => "Ferrite bead",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            CoilKind::Plain => "As a book draws it: its inductance, the resistance of its wire, and no current too large for it.",
            CoilKind::AirCore => "A few turns of wire with nothing in them. Nanohenries to microhenries, and it cannot saturate: tuned circuits, antennas.",
            CoilKind::Axial => "The small green part that looks like a resistor. For filtering a supply line: thin wire, so ohms of resistance and little current.",
            CoilKind::Drum => "Wire on a ferrite drum. Much inductance in little room; its field spills on to what stands near it.",
            CoilKind::Toroid => "A ferrite ring: the field stays inside it. Filters, and coils that carry amperes.",
            CoilKind::Shielded => "The square block beside a switching regulator: milliohms of wire and amperes before it saturates.",
            CoilKind::Chip => "A chip of nanohenries, 0402 or 0603: the series part that walks an antenna to the middle of the Smith chart.",
            CoilKind::Bead => "Not a coil to store energy but a resistor that only fast signals meet: DC passes, noise is turned to heat.",
        }
    }

    /// The resistance of its wire for this inductance, Ω: what such a part typically has.
    pub fn wire_ohms(self, henries: f64) -> f64 {
        let microhenries = (henries * 1e6).max(1e-6);
        match self {
            CoilKind::Plain => 0.0,
            CoilKind::AirCore => (0.002 * microhenries.sqrt()).clamp(0.002, 1.0),
            CoilKind::Axial => (0.35 * microhenries.sqrt()).clamp(0.05, 60.0),
            CoilKind::Drum => (0.03 * microhenries.sqrt()).clamp(0.01, 10.0),
            CoilKind::Toroid => (0.012 * microhenries.sqrt()).clamp(0.005, 3.0),
            CoilKind::Shielded => (0.02 * microhenries.sqrt()).clamp(0.005, 3.0),
            CoilKind::Chip => (2.5 * microhenries.sqrt()).clamp(0.05, 3.0),
            CoilKind::Bead => 0.15,
        }
    }

    /// The current above which its core is full and it stops being a coil, A. `None`: it
    /// has no core to fill.
    pub fn saturates_at(self, henries: f64) -> Option<f64> {
        // A core holds so much energy and no more: half L I squared.
        let joules = match self {
            CoilKind::Plain | CoilKind::AirCore => return None,
            CoilKind::Axial => 5e-6,
            CoilKind::Drum => 50e-6,
            CoilKind::Toroid => 300e-6,
            CoilKind::Shielded => 150e-6,
            CoilKind::Chip => 2e-9,
            // A bead is rated by the current that warms it.
            CoilKind::Bead => return Some(1.0),
        };
        Some((2.0 * joules / henries.max(1e-12)).sqrt())
    }

    /// For a bead: the inductance that stands for so many ohms at 100 MHz.
    pub fn bead_henries(ohms_at_100mhz: f64) -> f64 {
        ohms_at_100mhz / (std::f64::consts::TAU * 100e6)
    }

    /// For a bead: the ohms at 100 MHz that its inductance stands for.
    pub fn bead_ohms(henries: f64) -> f64 {
        henries * std::f64::consts::TAU * 100e6
    }
}

/// How far from what is marked a piece is, when parts are taken as they are bought: a
/// number from -1 to 1, the same for the same piece every time.
pub fn piece(id: u64) -> f64 {
    // Mixed well enough that neighbours in a circuit do not lean the same way.
    let mut bits = id.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(0xD1B5_4A32_D192_ED03);
    bits ^= bits >> 29;
    bits = bits.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    bits ^= bits >> 32;
    (bits % 20_001) as f64 / 10_000.0 - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kinds_have_the_numbers_their_catalogues_give() {
        // A 100 µF can has ohms in series; a tantalum of 10 µF a few; a chip next to none.
        assert!((1.0..=2.0).contains(&CapKind::Electrolytic.series_ohms(100e-6)));
        assert!((2.0..=4.0).contains(&CapKind::Tantalum.series_ohms(10e-6)));
        assert!(CapKind::CeramicX7r.series_ohms(100e-9) < 0.05);
        assert_eq!(CapKind::Plain.series_ohms(1e-6), 0.0);
        // What leaks through 100 µF is about a megohm.
        let leak = CapKind::Electrolytic.leak_ohms(100e-6).unwrap();
        assert!((5e5..=2e6).contains(&leak), "{leak}");
        assert!(CapKind::FilmPolyester.leak_ohms(1e-6).is_none());
        // Only the tantalum ends as a short.
        assert_eq!(CapKind::Tantalum.end(), CapEnd::Short);
        assert_eq!(CapKind::Electrolytic.end(), CapEnd::Open);
        for kind in CapKind::ALL {
            let (least, most) = kind.range();
            assert!(least < most && !kind.volts().is_empty() && !kind.about().is_empty(), "{kind:?}");
        }
        // A bead of 80 Ω at 100 MHz, and back.
        let henries = CoilKind::bead_henries(80.0);
        assert!((CoilKind::bead_ohms(henries) - 80.0).abs() < 1e-6);
        // A 10 µH shielded coil carries amperes; a 100 µH axial choke a fraction of one.
        assert!(CoilKind::Shielded.saturates_at(10e-6).unwrap() > 3.0);
        assert!(CoilKind::Axial.saturates_at(100e-6).unwrap() < 0.5);
        assert!(CoilKind::AirCore.saturates_at(1e-6).is_none());
        for kind in ResKind::ALL {
            assert!(kind.tolerance() > 0.0 && !kind.watts().is_empty());
        }
    }

    #[test]
    fn a_piece_is_off_by_the_same_amount_every_time_and_pieces_differ() {
        let spread: Vec<f64> = (1..=200u64).map(piece).collect();
        assert!(spread.iter().all(|value| (-1.0..=1.0).contains(value)));
        assert_eq!(piece(7), piece(7));
        let mean = spread.iter().sum::<f64>() / spread.len() as f64;
        assert!(mean.abs() < 0.15, "{mean}");
        let above = spread.iter().filter(|value| **value > 0.0).count();
        assert!((70..=130).contains(&above), "{above}");
    }
}
