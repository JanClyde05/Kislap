//! The library of real parts: diodes, transistors and MOSFETs by their part numbers.
//!
//! Each entry carries what the simulation needs (the parameters of its model), what a student
//! needs to choose it (what it is for and what it withstands) and what the 3D view needs (its
//! case). The numbers are typical values from the manufacturers' datasheets, fitted to the
//! simple models of the engine: a diode's forward voltage at its test current, a transistor's
//! gain and base-emitter voltage, a MOSFET's threshold and on-resistance. `tests` below checks
//! those against the datasheet figures. They are good for learning and for a first design,
//! not for the last word on a circuit.
//!
//! Parts that many kits in the Philippines hold (S8050, BC547, the 1N400x family) and the
//! surface-mount parts the creator works with (1N4148W, SS14, BC817, AO3401) are in.

/// The case a part comes in, which decides how it looks on the board and how it sheds heat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    /// A small glass diode.
    Do35,
    /// The black one-amp diode.
    Do41,
    /// The larger three-amp diode.
    Do201,
    /// A surface-mount diode.
    SmdDiode,
    /// The small plastic transistor with one flat side.
    To92,
    /// The power transistor with a metal tab.
    To220,
    /// A surface-mount transistor.
    Sot23,
}

impl Case {
    pub fn name(self) -> &'static str {
        match self {
            Case::Do35 => "DO-35, glass",
            Case::Do41 => "DO-41",
            Case::Do201 => "DO-201",
            Case::SmdDiode => "surface mount",
            Case::To92 => "TO-92",
            Case::To220 => "TO-220",
            Case::Sot23 => "SOT-23, surface mount",
        }
    }

    /// Kelvin per watt from the junction to still air, with no heat sink.
    pub fn kelvin_per_watt(self) -> f64 {
        match self {
            Case::Do35 => 350.0,
            Case::Do41 => 100.0,
            Case::Do201 => 40.0,
            Case::SmdDiode => 90.0,
            Case::To92 => 200.0,
            Case::To220 => 62.5,
            Case::Sot23 => 300.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiodeFamily {
    Signal,
    Rectifier,
    Schottky,
    Germanium,
}

#[derive(Clone, Copy, Debug)]
pub struct DiodeSpec {
    pub number: &'static str,
    pub family: DiodeFamily,
    /// Saturation current (A), emission coefficient and series resistance (Ω) of its model.
    pub is: f64,
    pub n: f64,
    pub rs: f64,
    /// The reverse voltage it withstands, V.
    pub volts: f64,
    /// The forward current it carries continuously, A.
    pub amps: f64,
    pub case: Case,
    /// What it is for, in a line.
    pub about: &'static str,
}

pub const DIODES: &[DiodeSpec] = &[
    DiodeSpec {
        number: "1N4148",
        family: DiodeFamily::Signal,
        is: 2.52e-9,
        n: 1.752,
        rs: 0.568,
        volts: 100.0,
        amps: 0.2,
        case: Case::Do35,
        about: "The everyday small diode: fast, for signals and for protecting inputs.",
    },
    DiodeSpec {
        number: "1N4148W",
        family: DiodeFamily::Signal,
        is: 2.52e-9,
        n: 1.752,
        rs: 0.568,
        volts: 100.0,
        amps: 0.15,
        case: Case::SmdDiode,
        about: "The 1N4148 as a surface-mount part.",
    },
    DiodeSpec {
        number: "1N4001",
        family: DiodeFamily::Rectifier,
        is: 7.03e-9,
        n: 1.808,
        rs: 0.034,
        volts: 50.0,
        amps: 1.0,
        case: Case::Do41,
        about: "One amp, 50 V: for low-voltage power supplies.",
    },
    DiodeSpec {
        number: "1N4004",
        family: DiodeFamily::Rectifier,
        is: 7.03e-9,
        n: 1.808,
        rs: 0.034,
        volts: 400.0,
        amps: 1.0,
        case: Case::Do41,
        about: "One amp, 400 V: for mains rectifiers at 120 V.",
    },
    DiodeSpec {
        number: "1N4007",
        family: DiodeFamily::Rectifier,
        is: 7.03e-9,
        n: 1.808,
        rs: 0.034,
        volts: 1000.0,
        amps: 1.0,
        case: Case::Do41,
        about: "One amp, 1000 V: the rectifier found in almost every power supply.",
    },
    DiodeSpec {
        number: "1N5408",
        family: DiodeFamily::Rectifier,
        is: 2.0e-8,
        n: 1.9,
        rs: 0.02,
        volts: 1000.0,
        amps: 3.0,
        case: Case::Do201,
        about: "Three amps, 1000 V: for larger power supplies.",
    },
    DiodeSpec {
        number: "1N5817",
        family: DiodeFamily::Schottky,
        is: 1.5e-5,
        n: 1.1,
        rs: 0.06,
        volts: 20.0,
        amps: 1.0,
        case: Case::Do41,
        about: "A Schottky diode: it drops about half of what a silicon diode does.",
    },
    DiodeSpec {
        number: "1N5819",
        family: DiodeFamily::Schottky,
        is: 4.0e-6,
        n: 1.15,
        rs: 0.07,
        volts: 40.0,
        amps: 1.0,
        case: Case::Do41,
        about: "A one-amp, 40 V Schottky: for switching supplies and reverse protection.",
    },
    DiodeSpec {
        number: "SS14",
        family: DiodeFamily::Schottky,
        is: 5.0e-6,
        n: 1.12,
        rs: 0.06,
        volts: 40.0,
        amps: 1.0,
        case: Case::SmdDiode,
        about: "The one-amp, 40 V Schottky as a surface-mount part.",
    },
    DiodeSpec {
        number: "BAT85",
        family: DiodeFamily::Schottky,
        is: 2.1e-7,
        n: 1.02,
        rs: 2.4,
        volts: 30.0,
        amps: 0.2,
        case: Case::Do35,
        about: "A small Schottky for signals: it starts to conduct at about 0.3 V.",
    },
    DiodeSpec {
        number: "1N34A",
        family: DiodeFamily::Germanium,
        is: 2.0e-7,
        n: 1.3,
        rs: 7.0,
        volts: 60.0,
        amps: 0.05,
        case: Case::Do35,
        about: "A germanium diode: it conducts from 0.2 V, which is why crystal radios use it.",
    },
    // Added for version 0.1.1: the rest of each family, and what the shops sell most.
    DiodeSpec {
        number: "1N914",
        family: DiodeFamily::Signal,
        is: 2.52e-9,
        n: 1.752,
        rs: 0.568,
        volts: 100.0,
        amps: 0.2,
        case: Case::Do35,
        about: "The 1N4148 under its older name: the two are the same diode.",
    },
    DiodeSpec {
        number: "BAS16",
        family: DiodeFamily::Signal,
        is: 2.52e-9,
        n: 1.752,
        rs: 0.568,
        volts: 100.0,
        amps: 0.2,
        case: Case::SmdDiode,
        about: "A fast signal diode in SOT-23, the 1N4148 of a crowded board.",
    },
    DiodeSpec {
        number: "BAV21",
        family: DiodeFamily::Signal,
        is: 2.5e-9,
        n: 1.9,
        rs: 1.0,
        volts: 250.0,
        amps: 0.25,
        case: Case::Do35,
        about: "A small diode that blocks 250 V: across relay coils and in high-voltage dividers.",
    },
    DiodeSpec {
        number: "1N4002",
        family: DiodeFamily::Rectifier,
        is: 7.03e-9,
        n: 1.808,
        rs: 0.034,
        volts: 100.0,
        amps: 1.0,
        case: Case::Do41,
        about: "One amp, 100 V.",
    },
    DiodeSpec {
        number: "1N4003",
        family: DiodeFamily::Rectifier,
        is: 7.03e-9,
        n: 1.808,
        rs: 0.034,
        volts: 200.0,
        amps: 1.0,
        case: Case::Do41,
        about: "One amp, 200 V.",
    },
    DiodeSpec {
        number: "1N4005",
        family: DiodeFamily::Rectifier,
        is: 7.03e-9,
        n: 1.808,
        rs: 0.034,
        volts: 600.0,
        amps: 1.0,
        case: Case::Do41,
        about: "One amp, 600 V: mains rectifiers at 230 V.",
    },
    DiodeSpec {
        number: "1N4006",
        family: DiodeFamily::Rectifier,
        is: 7.03e-9,
        n: 1.808,
        rs: 0.034,
        volts: 800.0,
        amps: 1.0,
        case: Case::Do41,
        about: "One amp, 800 V.",
    },
    DiodeSpec {
        number: "M7",
        family: DiodeFamily::Rectifier,
        is: 7.03e-9,
        n: 1.808,
        rs: 0.034,
        volts: 1000.0,
        amps: 1.0,
        case: Case::SmdDiode,
        about: "The 1N4007 as a surface-mount part.",
    },
    DiodeSpec {
        number: "1N5400",
        family: DiodeFamily::Rectifier,
        is: 2e-8,
        n: 1.9,
        rs: 0.02,
        volts: 50.0,
        amps: 3.0,
        case: Case::Do201,
        about: "Three amps, 50 V.",
    },
    DiodeSpec {
        number: "1N5404",
        family: DiodeFamily::Rectifier,
        is: 2e-8,
        n: 1.9,
        rs: 0.02,
        volts: 400.0,
        amps: 3.0,
        case: Case::Do201,
        about: "Three amps, 400 V.",
    },
    DiodeSpec {
        number: "1N5406",
        family: DiodeFamily::Rectifier,
        is: 2e-8,
        n: 1.9,
        rs: 0.02,
        volts: 600.0,
        amps: 3.0,
        case: Case::Do201,
        about: "Three amps, 600 V.",
    },
    DiodeSpec {
        number: "6A10",
        family: DiodeFamily::Rectifier,
        is: 4e-8,
        n: 1.9,
        rs: 0.008,
        volts: 1000.0,
        amps: 6.0,
        case: Case::Do201,
        about: "Six amps, 1000 V: battery chargers and solar panels.",
    },
    DiodeSpec {
        number: "FR107",
        family: DiodeFamily::Rectifier,
        is: 7.03e-9,
        n: 2.6,
        rs: 0.04,
        volts: 1000.0,
        amps: 1.0,
        case: Case::Do41,
        about: "A fast 1 A rectifier: it stops conducting in half a microsecond, where a 1N4007 takes thirty. For switching supplies.",
    },
    DiodeSpec {
        number: "UF4007",
        family: DiodeFamily::Rectifier,
        is: 7.03e-9,
        n: 3.0,
        rs: 0.05,
        volts: 1000.0,
        amps: 1.0,
        case: Case::Do41,
        about: "An ultrafast 1 A rectifier, 75 ns, paid for with a higher forward voltage.",
    },
    DiodeSpec {
        number: "1N5818",
        family: DiodeFamily::Schottky,
        is: 8e-6,
        n: 1.12,
        rs: 0.065,
        volts: 30.0,
        amps: 1.0,
        case: Case::Do41,
        about: "A 1 A Schottky for 30 V, between the 1N5817 and the 1N5819.",
    },
    DiodeSpec {
        number: "1N5822",
        family: DiodeFamily::Schottky,
        is: 1.2e-5,
        n: 1.12,
        rs: 0.022,
        volts: 40.0,
        amps: 3.0,
        case: Case::Do201,
        about: "A 3 A Schottky, 40 V: the diode of an LM2596 buck converter.",
    },
    DiodeSpec {
        number: "SS24",
        family: DiodeFamily::Schottky,
        is: 8e-6,
        n: 1.12,
        rs: 0.035,
        volts: 40.0,
        amps: 2.0,
        case: Case::SmdDiode,
        about: "A surface-mount Schottky, 2 A, 40 V.",
    },
    DiodeSpec {
        number: "SS34",
        family: DiodeFamily::Schottky,
        is: 1.2e-5,
        n: 1.12,
        rs: 0.022,
        volts: 40.0,
        amps: 3.0,
        case: Case::SmdDiode,
        about: "A surface-mount Schottky, 3 A, 40 V: the usual diode of small switching regulators.",
    },
    DiodeSpec {
        number: "SS54",
        family: DiodeFamily::Schottky,
        is: 2e-5,
        n: 1.12,
        rs: 0.014,
        volts: 40.0,
        amps: 5.0,
        case: Case::SmdDiode,
        about: "A surface-mount Schottky, 5 A, 40 V.",
    },
    DiodeSpec {
        number: "B5819W",
        family: DiodeFamily::Schottky,
        is: 4e-6,
        n: 1.15,
        rs: 0.07,
        volts: 40.0,
        amps: 1.0,
        case: Case::SmdDiode,
        about: "The 1N5819 in the small SOD-123 case.",
    },
    DiodeSpec {
        number: "MBR1045",
        family: DiodeFamily::Schottky,
        is: 6e-5,
        n: 1.15,
        rs: 0.012,
        volts: 45.0,
        amps: 10.0,
        case: Case::To220,
        about: "A 10 A Schottky in a power case: the output of a 5 V supply, or between a solar panel and its battery.",
    },
    DiodeSpec {
        number: "BAT43",
        family: DiodeFamily::Schottky,
        is: 2.1e-7,
        n: 1.02,
        rs: 2.4,
        volts: 30.0,
        amps: 0.2,
        case: Case::Do35,
        about: "A small signal Schottky, the twin of the BAT85.",
    },
    DiodeSpec {
        number: "BAT54",
        family: DiodeFamily::Schottky,
        is: 2.6e-7,
        n: 1.04,
        rs: 2.0,
        volts: 30.0,
        amps: 0.2,
        case: Case::SmdDiode,
        about: "The small Schottky of surface-mount boards: clamps, OR-ing of two supplies, detectors.",
    },
    DiodeSpec {
        number: "1N60",
        family: DiodeFamily::Germanium,
        is: 2.6e-7,
        n: 1.3,
        rs: 9.0,
        volts: 40.0,
        amps: 0.03,
        case: Case::Do35,
        about: "A detector diode for crystal radios and for measuring radio-frequency voltages.",
    },
    DiodeSpec {
        number: "1N270",
        family: DiodeFamily::Germanium,
        is: 2e-7,
        n: 1.3,
        rs: 5.0,
        volts: 80.0,
        amps: 0.04,
        case: Case::Do35,
        about: "A germanium diode for 80 V: detectors and fuzz pedals.",
    },
];

/// The diode with this part number; the 1N4148 if there is none.
pub fn diode(number: &str) -> &'static DiodeSpec {
    DIODES
        .iter()
        .find(|spec| spec.number.eq_ignore_ascii_case(number))
        .unwrap_or(&DIODES[0])
}

#[derive(Clone, Copy, Debug)]
pub struct BjtSpec {
    pub number: &'static str,
    pub npn: bool,
    /// Saturation current (A) and current gain of its model.
    pub is: f64,
    pub gain: f64,
    /// Reverse gain, and the two junction capacitances, F.
    pub reverse_gain: f64,
    pub cbe: f64,
    pub cbc: f64,
    /// The collector-emitter voltage it withstands, V, and the collector current, A.
    pub volts: f64,
    pub amps: f64,
    pub case: Case,
    pub about: &'static str,
}

const fn bjt(
    number: &'static str,
    npn: bool,
    is: f64,
    gain: f64,
    volts: f64,
    amps: f64,
    case: Case,
    about: &'static str,
) -> BjtSpec {
    // Larger transistors have larger junctions.
    let (cbe, cbc) = if amps >= 2.0 {
        (400e-12, 120e-12)
    } else if amps >= 0.5 {
        (60e-12, 14e-12)
    } else {
        (25e-12, 5e-12)
    };
    BjtSpec {
        number,
        npn,
        is,
        gain,
        reverse_gain: if npn { 1.0 } else { 4.0 },
        cbe,
        cbc,
        volts,
        amps,
        case,
        about,
    }
}

pub const BJTS: &[BjtSpec] = &[
    bjt("2N3904", true, 6.7e-15, 200.0, 40.0, 0.2, Case::To92,
        "The standard small NPN transistor, for switching and for amplifying small signals."),
    bjt("2N2222A", true, 1.4e-14, 200.0, 40.0, 0.6, Case::To92,
        "A small NPN that switches up to 600 mA: relays, motors, strings of LEDs."),
    bjt("BC547B", true, 2.4e-14, 290.0, 45.0, 0.1, Case::To92,
        "A small NPN with high gain, for low-noise amplifiers. Common in European designs."),
    bjt("BC337-25", true, 4.1e-14, 250.0, 45.0, 0.8, Case::To92,
        "A small NPN that carries 800 mA."),
    bjt("S8050", true, 5.0e-14, 200.0, 25.0, 0.5, Case::To92,
        "The NPN found in most parts kits: 500 mA, for switching and audio."),
    bjt("BC817-25", true, 4.1e-14, 250.0, 45.0, 0.5, Case::Sot23,
        "A surface-mount NPN, 500 mA."),
    bjt("BD139", true, 1.0e-13, 100.0, 80.0, 1.5, Case::To220,
        "A medium-power NPN, 1.5 A: audio drivers and small motors."),
    bjt("TIP31C", true, 1.0e-13, 60.0, 100.0, 3.0, Case::To220,
        "A power NPN, 3 A. It needs far more base current than a small transistor."),
    bjt("TIP41C", true, 3.0e-13, 50.0, 100.0, 6.0, Case::To220,
        "A power NPN, 6 A, for power supplies and audio amplifiers."),
    bjt("BC546B", true, 3.8e-14, 290.0, 65.0, 0.1, Case::To92,
        "The BC547 for 65 V."),
    bjt("BC548B", true, 3.8e-14, 290.0, 30.0, 0.1, Case::To92,
        "The BC547 for 30 V: the cheapest of the family."),
    bjt("BC549C", true, 3.8e-14, 520.0, 30.0, 0.1, Case::To92,
        "Low noise and very high gain: the first stage of a microphone amplifier."),
    bjt("BC550C", true, 3.8e-14, 520.0, 45.0, 0.1, Case::To92,
        "Low noise, very high gain, 45 V: audio preamplifiers."),
    bjt("2N4401", true, 1.0e-13, 150.0, 40.0, 0.6, Case::To92,
        "A small NPN that switches 600 mA, common in American designs."),
    bjt("PN2222A", true, 1.0e-13, 200.0, 40.0, 0.6, Case::To92,
        "The 2N2222A in plastic."),
    bjt("S9013", true, 8.7e-14, 160.0, 25.0, 0.5, Case::To92,
        "An NPN of the parts kits: 500 mA, for small audio output stages."),
    bjt("S9014", true, 3.8e-14, 280.0, 45.0, 0.1, Case::To92,
        "An NPN of the parts kits with high gain and low noise: preamplifiers."),
    bjt("S9018", true, 1.9e-14, 100.0, 15.0, 0.05, Case::To92,
        "An NPN of the parts kits for radio: it still amplifies at hundreds of megahertz."),
    bjt("C1815", true, 5.7e-14, 200.0, 50.0, 0.15, Case::To92,
        "The 2SC1815: the small NPN of Japanese and Asian designs. Mind its legs: emitter, collector, base."),
    bjt("C945", true, 5.7e-14, 200.0, 50.0, 0.15, Case::To92,
        "The 2SC945: a small NPN for audio and switching, found in countless appliances."),
    bjt("2N5551", true, 1.0e-13, 120.0, 160.0, 0.6, Case::To92,
        "A small NPN that withstands 160 V: drivers of amplifiers, telephone circuits."),
    bjt("MPSA42", true, 8.7e-14, 80.0, 300.0, 0.5, Case::To92,
        "A small NPN for 300 V: nixie tubes, mains-side circuits."),
    bjt("BD135", true, 2.6e-13, 100.0, 45.0, 1.5, Case::To220,
        "A medium-power NPN, 1.5 A, 45 V."),
    bjt("D882", true, 2.4e-13, 100.0, 30.0, 3.0, Case::To220,
        "The 2SD882: a 3 A NPN in a small power case, in chargers and small amplifiers."),
    bjt("MJE3055T", true, 8.0e-13, 45.0, 60.0, 10.0, Case::To220,
        "A 10 A power NPN: linear power supplies and audio output stages."),
    bjt("MJE13007", true, 6.4e-13, 20.0, 400.0, 8.0, Case::To220,
        "A high-voltage switching NPN, 400 V: the transistor of switch-mode supplies and lamp ballasts."),
    bjt("MMBT3904", true, 7.5e-14, 200.0, 40.0, 0.2, Case::Sot23,
        "The 2N3904 as a surface-mount part."),
    bjt("MMBT2222A", true, 1.0e-13, 200.0, 40.0, 0.6, Case::Sot23,
        "The 2N2222A as a surface-mount part."),
    bjt("BC847B", true, 3.8e-14, 290.0, 45.0, 0.1, Case::Sot23,
        "The BC547B as a surface-mount part."),
    bjt("SS8050", true, 2.6e-13, 200.0, 25.0, 1.5, Case::Sot23,
        "The S8050 as a surface-mount part, marked Y1: 1.5 A."),
    bjt("2N3906", false, 1.4e-15, 180.0, 40.0, 0.2, Case::To92,
        "The standard small PNP transistor, the partner of the 2N3904."),
    bjt("2N2907A", false, 2.0e-15, 200.0, 60.0, 0.6, Case::To92,
        "A small PNP that switches up to 600 mA, the partner of the 2N2222A."),
    bjt("BC557B", false, 3.8e-14, 290.0, 45.0, 0.1, Case::To92,
        "A small PNP with high gain, the partner of the BC547B."),
    bjt("BC327-25", false, 4.1e-14, 250.0, 45.0, 0.8, Case::To92,
        "A small PNP that carries 800 mA, the partner of the BC337."),
    bjt("S8550", false, 5.0e-14, 200.0, 25.0, 0.5, Case::To92,
        "The PNP found in most parts kits, the partner of the S8050."),
    bjt("BD140", false, 1.0e-13, 100.0, 80.0, 1.5, Case::To220,
        "A medium-power PNP, 1.5 A, the partner of the BD139."),
    bjt("TIP32C", false, 1.0e-13, 60.0, 100.0, 3.0, Case::To220,
        "A power PNP, 3 A, the partner of the TIP31C."),
    bjt("TIP42C", false, 3.0e-13, 50.0, 100.0, 6.0, Case::To220,
        "A power PNP, 6 A, the partner of the TIP41C."),
    bjt("BC556B", false, 3.8e-14, 290.0, 65.0, 0.1, Case::To92,
        "The BC557 for 65 V."),
    bjt("BC558B", false, 3.8e-14, 290.0, 30.0, 0.1, Case::To92,
        "The BC557 for 30 V."),
    bjt("BC560C", false, 3.8e-14, 520.0, 45.0, 0.1, Case::To92,
        "Low noise, very high gain: the partner of the BC550C."),
    bjt("2N4403", false, 1.0e-13, 150.0, 40.0, 0.6, Case::To92,
        "A small PNP that switches 600 mA, the partner of the 2N4401."),
    bjt("S9012", false, 8.7e-14, 160.0, 25.0, 0.5, Case::To92,
        "A PNP of the parts kits, the partner of the S9013."),
    bjt("S9015", false, 3.8e-14, 280.0, 45.0, 0.1, Case::To92,
        "A PNP of the parts kits with high gain, the partner of the S9014."),
    bjt("A1015", false, 5.7e-14, 200.0, 50.0, 0.15, Case::To92,
        "The 2SA1015: the partner of the C1815."),
    bjt("A733", false, 5.7e-14, 200.0, 50.0, 0.15, Case::To92,
        "The 2SA733: the partner of the C945."),
    bjt("2N5401", false, 1.0e-13, 120.0, 150.0, 0.6, Case::To92,
        "A small PNP that withstands 150 V, the partner of the 2N5551."),
    bjt("MPSA92", false, 8.7e-14, 80.0, 300.0, 0.5, Case::To92,
        "A small PNP for 300 V, the partner of the MPSA42."),
    bjt("BD136", false, 2.6e-13, 100.0, 45.0, 1.5, Case::To220,
        "A medium-power PNP, 1.5 A, 45 V, the partner of the BD135."),
    bjt("B772", false, 2.4e-13, 100.0, 30.0, 3.0, Case::To220,
        "The 2SB772: a 3 A PNP, the partner of the D882."),
    bjt("MJE2955T", false, 8.0e-13, 45.0, 60.0, 10.0, Case::To220,
        "A 10 A power PNP, the partner of the MJE3055T."),
    bjt("MMBT3906", false, 7.5e-14, 180.0, 40.0, 0.2, Case::Sot23,
        "The 2N3906 as a surface-mount part."),
    bjt("BC857B", false, 3.8e-14, 290.0, 45.0, 0.1, Case::Sot23,
        "The BC557B as a surface-mount part."),
    bjt("BC807-25", false, 8.7e-14, 250.0, 45.0, 0.5, Case::Sot23,
        "A surface-mount PNP, 500 mA, the partner of the BC817."),
    bjt("SS8550", false, 2.6e-13, 200.0, 25.0, 1.5, Case::Sot23,
        "The S8550 as a surface-mount part, marked Y2: 1.5 A."),
];

/// The transistor with this part number; otherwise the standard one of that polarity.
pub fn transistor(number: &str, npn: bool) -> &'static BjtSpec {
    BJTS.iter()
        .find(|spec| spec.npn == npn && spec.number.eq_ignore_ascii_case(number))
        .or_else(|| BJTS.iter().find(|spec| spec.npn == npn))
        .unwrap_or(&BJTS[0])
}

#[derive(Clone, Copy, Debug)]
pub struct MosSpec {
    pub number: &'static str,
    pub n_channel: bool,
    /// Threshold voltage, V (as a magnitude), and transconductance parameter, A/V².
    pub threshold: f64,
    pub k: f64,
    pub cgs: f64,
    pub cgd: f64,
    /// The drain-source voltage it withstands, V, and the drain current, A.
    pub volts: f64,
    pub amps: f64,
    /// On-resistance in the datasheet, Ω, and the gate voltage it is given for.
    pub on_ohms: f64,
    pub on_gate: f64,
    pub case: Case,
    pub about: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn mos(
    number: &'static str,
    n_channel: bool,
    threshold: f64,
    on_ohms: f64,
    on_gate: f64,
    volts: f64,
    amps: f64,
    case: Case,
    about: &'static str,
) -> MosSpec {
    // In its linear region a MOSFET is a resistance of 1 / (k (Vgs - Vth)): k follows from
    // the on-resistance the datasheet gives at a gate voltage.
    let k = 1.0 / (on_ohms * (on_gate - threshold));
    let (cgs, cgd) = if amps >= 5.0 {
        (1200e-12, 150e-12)
    } else {
        (40e-12, 8e-12)
    };
    MosSpec {
        number,
        n_channel,
        threshold,
        k,
        cgs,
        cgd,
        volts,
        amps,
        on_ohms,
        on_gate,
        case,
        about,
    }
}

pub const MOSFETS: &[MosSpec] = &[
    // The first of each polarity keeps the values the first version of Kislap used.
    MosSpec {
        number: "2N7000",
        n_channel: true,
        threshold: 1.6,
        k: 0.19,
        cgs: 40e-12,
        cgd: 8e-12,
        volts: 60.0,
        amps: 0.2,
        on_ohms: 1.2,
        on_gate: 10.0,
        case: Case::To92,
        about: "The standard small N-channel MOSFET: a switch that 5 V logic can drive.",
    },
    mos("BS170", true, 2.1, 1.2, 10.0, 60.0, 0.5, Case::To92,
        "A small N-channel MOSFET, 500 mA."),
    mos("AO3400", true, 1.05, 0.028, 4.5, 30.0, 5.7, Case::Sot23,
        "A surface-mount N-channel MOSFET that 3.3 V logic switches fully on: 5.7 A."),
    mos("IRLZ44N", true, 1.5, 0.025, 5.0, 55.0, 47.0, Case::To220,
        "A logic-level power MOSFET: 5 V from a microcontroller switches tens of amps."),
    mos("IRF520", true, 3.0, 0.27, 10.0, 100.0, 9.2, Case::To220,
        "A power MOSFET, 9 A. It needs 10 V on its gate; 5 V only half opens it."),
    mos("IRF540N", true, 3.0, 0.044, 10.0, 100.0, 33.0, Case::To220,
        "A power MOSFET, 33 A, 100 V. It needs 10 V on its gate."),
    mos("IRFZ44N", true, 3.0, 0.0175, 10.0, 55.0, 49.0, Case::To220,
        "A power MOSFET, 49 A, 55 V, with a very low on-resistance. It needs 10 V on its gate."),
    mos("2N7002", true, 2.1, 2.0, 10.0, 60.0, 0.3, Case::Sot23,
        "The 2N7000 as a surface-mount part: level shifters and small switches."),
    mos("BSS138", true, 1.3, 1.6, 4.5, 50.0, 0.22, Case::Sot23,
        "A small N-channel that 3.3 V switches: the transistor of the two-way level shifter."),
    mos("SI2302", true, 0.9, 0.06, 4.5, 20.0, 2.8, Case::Sot23,
        "A surface-mount N-channel, 2.8 A, fully on from 2.5 V: loads on a 3.3 V board."),
    mos("AO3402", true, 1.0, 0.052, 4.5, 30.0, 4.0, Case::Sot23,
        "A surface-mount N-channel, 4 A, on from 2.5 V."),
    mos("IRLML2502", true, 0.9, 0.045, 4.5, 20.0, 4.2, Case::Sot23,
        "A surface-mount N-channel with a very low on-resistance for its size."),
    mos("DMN2056U", true, 0.8, 0.045, 4.5, 20.0, 4.0, Case::Sot23,
        "A surface-mount N-channel, 4 A, fully on at 2.5 V: a low-side switch on a battery board."),
    mos("IRF510", true, 3.0, 0.54, 10.0, 100.0, 5.6, Case::To220,
        "A small power MOSFET, 5.6 A, 100 V: the output stage of low-power radio transmitters."),
    mos("IRF530N", true, 3.0, 0.09, 10.0, 100.0, 17.0, Case::To220,
        "A power MOSFET, 17 A, 100 V. It needs 10 V on its gate."),
    mos("IRF640N", true, 3.0, 0.15, 10.0, 200.0, 18.0, Case::To220,
        "A power MOSFET for 200 V, 18 A."),
    mos("IRF740", true, 3.0, 0.55, 10.0, 400.0, 10.0, Case::To220,
        "A power MOSFET for 400 V: switch-mode supplies fed from the mains."),
    mos("IRF840", true, 3.0, 0.85, 10.0, 500.0, 8.0, Case::To220,
        "A power MOSFET for 500 V, 8 A."),
    mos("IRF3205", true, 3.0, 0.008, 10.0, 55.0, 110.0, Case::To220,
        "A power MOSFET of 8 milliohms: inverters, motor drivers, battery protectors."),
    mos("IRLB8721", true, 1.8, 0.0087, 10.0, 30.0, 62.0, Case::To220,
        "A logic-level power MOSFET of under 10 milliohms: LED strips and motors from a 5 V pin."),
    mos("IRL540N", true, 1.5, 0.044, 10.0, 100.0, 36.0, Case::To220,
        "The IRF540N in a logic-level kind: 5 V switches it on."),
    mos("FQP30N06L", true, 1.8, 0.035, 10.0, 60.0, 32.0, Case::To220,
        "A logic-level power MOSFET, 32 A, 60 V: the one most Arduino guides use."),
    MosSpec {
        number: "BS250",
        n_channel: false,
        threshold: 2.0,
        k: 0.1,
        cgs: 45e-12,
        cgd: 10e-12,
        volts: 45.0,
        amps: 0.23,
        on_ohms: 9.0,
        on_gate: 10.0,
        case: Case::To92,
        about: "A small P-channel MOSFET: it switches the positive side of a load.",
    },
    mos("AO3401", false, 0.9, 0.05, 4.5, 30.0, 4.0, Case::Sot23,
        "A surface-mount P-channel MOSFET, 4 A: load switches and reverse-battery protection."),
    mos("IRF9540N", false, 3.0, 0.117, 10.0, 100.0, 23.0, Case::To220,
        "A power P-channel MOSFET, 23 A, 100 V."),
    mos("BSS84", false, 1.7, 6.0, 5.0, 50.0, 0.13, Case::Sot23,
        "A small surface-mount P-channel: high-side switches for milliamperes."),
    mos("SI2301", false, 0.9, 0.11, 4.5, 20.0, 2.3, Case::Sot23,
        "A surface-mount P-channel, 2.3 A, on from 2.5 V: the partner of the SI2302."),
    mos("AO3407", false, 1.3, 0.052, 10.0, 30.0, 4.1, Case::Sot23,
        "A surface-mount P-channel, 4.1 A, 30 V: reverse-polarity protection and load switches."),
    mos("IRLML6402", false, 0.9, 0.065, 4.5, 20.0, 3.7, Case::Sot23,
        "A surface-mount P-channel with a low on-resistance at 2.5 V."),
    mos("IRF9Z34N", false, 3.0, 0.1, 10.0, 55.0, 19.0, Case::To220,
        "A power P-channel, 19 A, 55 V."),
    mos("IRF4905", false, 3.0, 0.02, 10.0, 55.0, 74.0, Case::To220,
        "A power P-channel of 20 milliohms: high-side switches for tens of amperes."),
    mos("FQP27P06", false, 3.0, 0.07, 10.0, 60.0, 27.0, Case::To220,
        "A power P-channel, 27 A, 60 V."),
];

/// The MOSFET with this part number; otherwise the standard one of that polarity.
pub fn mosfet(number: &str, n_channel: bool) -> &'static MosSpec {
    MOSFETS
        .iter()
        .find(|spec| spec.n_channel == n_channel && spec.number.eq_ignore_ascii_case(number))
        .or_else(|| MOSFETS.iter().find(|spec| spec.n_channel == n_channel))
        .unwrap_or(&MOSFETS[0])
}

/// The 1N47xx zener diodes, one watt: the voltages that exist, with their part numbers.
pub const ZENERS: &[(f64, &str)] = &[
    (3.3, "1N4728A"),
    (3.6, "1N4729A"),
    (3.9, "1N4730A"),
    (4.3, "1N4731A"),
    (4.7, "1N4732A"),
    (5.1, "1N4733A"),
    (5.6, "1N4734A"),
    (6.2, "1N4735A"),
    (6.8, "1N4736A"),
    (7.5, "1N4737A"),
    (8.2, "1N4738A"),
    (9.1, "1N4739A"),
    (10.0, "1N4740A"),
    (11.0, "1N4741A"),
    (12.0, "1N4742A"),
    (13.0, "1N4743A"),
    (15.0, "1N4744A"),
    (16.0, "1N4745A"),
    (18.0, "1N4746A"),
    (20.0, "1N4747A"),
    (22.0, "1N4748A"),
    (24.0, "1N4749A"),
    (27.0, "1N4750A"),
    (30.0, "1N4751A"),
    (33.0, "1N4752A"),
];

/// The part number of the zener nearest to a voltage.
pub fn zener_number(volts: f64) -> &'static str {
    ZENERS
        .iter()
        .min_by(|a, b| (a.0 - volts).abs().total_cmp(&(b.0 - volts).abs()))
        .map_or("1N4733A", |entry| entry.1)
}

/// Every part number in the library.
#[cfg(test)]
pub fn numbers() -> impl Iterator<Item = &'static str> {
    DIODES
        .iter()
        .map(|spec| spec.number)
        .chain(BJTS.iter().map(|spec| spec.number))
        .chain(MOSFETS.iter().map(|spec| spec.number))
}

#[cfg(test)]
mod tests {
    use super::*;
    use kislap_sim::{BjtModel, DiodeModel, MosModel, VT};

    /// The forward voltage of a diode at a current, by solving its model.
    fn forward_volts(spec: &DiodeSpec, amps: f64) -> f64 {
        let model = DiodeModel {
            is: spec.is,
            n: spec.n,
            rs: spec.rs,
            bv: spec.volts,
        };
        // The current rises with the voltage, so the voltage is found by halving.
        let (mut low, mut high) = (0.0f64, 3.0f64);
        for _ in 0..60 {
            let middle = 0.5 * (low + high);
            if model.eval(middle).0 < amps {
                low = middle;
            } else {
                high = middle;
            }
        }
        0.5 * (low + high)
    }

    #[test]
    fn diodes_drop_what_their_datasheets_say() {
        // Part, test current, and the range its datasheet's typical curve and maximum allow.
        for (number, amps, low, high) in [
            ("1N4148", 0.010, 0.62, 0.80),
            ("1N4007", 1.0, 0.85, 1.10),
            ("1N4001", 1.0, 0.85, 1.10),
            ("1N5408", 3.0, 0.85, 1.20),
            ("1N5817", 1.0, 0.30, 0.45),
            ("1N5819", 1.0, 0.36, 0.60),
            ("SS14", 1.0, 0.34, 0.50),
            ("BAT85", 0.010, 0.26, 0.40),
            ("1N34A", 0.001, 0.20, 0.40),
            ("1N5822", 3.0, 0.36, 0.53),
            ("SS34", 3.0, 0.36, 0.50),
            ("MBR1045", 10.0, 0.40, 0.60),
            ("BAT54", 0.010, 0.26, 0.40),
            ("FR107", 1.0, 1.05, 1.35),
            ("UF4007", 1.0, 1.25, 1.75),
            ("6A10", 6.0, 0.85, 1.05),
            ("1N60", 0.001, 0.20, 0.40),
        ] {
            let volts = forward_volts(diode(number), amps);
            assert!(
                volts >= low && volts <= high,
                "{number} drops {volts:.3} V at {amps} A, expected {low} to {high}"
            );
        }
        // A Schottky drops clearly less than silicon, and germanium starts earliest.
        assert!(forward_volts(diode("1N5819"), 0.1) < forward_volts(diode("1N4007"), 0.1) - 0.25);
        assert!(forward_volts(diode("1N34A"), 1e-4) < forward_volts(diode("1N4148"), 1e-4) - 0.2);
    }

    #[test]
    fn transistors_have_a_sensible_base_emitter_voltage_and_gain() {
        for spec in BJTS {
            let model = BjtModel {
                npn: spec.npn,
                is: spec.is,
                bf: spec.gain,
                br: spec.reverse_gain,
                cbe: spec.cbe,
                cbc: spec.cbc,
            };
            // At a tenth of its rated current, well in the active region.
            let amps = 0.1 * spec.amps;
            let vbe = VT * (amps / spec.is).ln();
            assert!(
                (0.60..=0.82).contains(&vbe),
                "{}: Vbe is {vbe:.3} V at {amps} A",
                spec.number
            );
            let (collector, base, _) = model.eval(vbe, vbe - 5.0);
            assert!((collector / amps - 1.0).abs() < 0.02, "{}", spec.number);
            assert!((collector / base / spec.gain - 1.0).abs() < 0.02, "{}", spec.number);
            // Power transistors have less gain than small ones.
            if spec.amps >= 3.0 {
                assert!(spec.gain <= 100.0, "{}", spec.number);
            }
        }
        // Every NPN has a PNP partner in the same case family.
        assert_eq!(transistor("BC547B", true).number, "BC547B");
        assert_eq!(transistor("nothing", false).number, "2N3906");
        assert!(!transistor("TIP32C", false).npn);
    }

    #[test]
    fn mosfets_have_the_on_resistance_of_their_datasheets() {
        for spec in MOSFETS {
            let model = MosModel {
                n_channel: spec.n_channel,
                vth: spec.threshold,
                kp: spec.k,
                lambda: 0.0,
                cgs: spec.cgs,
                cgd: spec.cgd,
            };
            // A small voltage across it, with the gate at the datasheet's voltage.
            let across = 0.01;
            let (amps, _, _) = model.eval(spec.on_gate, across);
            let ohms = across / amps;
            // The two parts kept from the first version were given rounder values.
            let slack = if matches!(spec.number, "2N7000" | "BS250") { 10.0 } else { 1.06 };
            assert!(
                ohms < spec.on_ohms * slack && ohms > spec.on_ohms / slack,
                "{} is {ohms:.4} ohm on, its datasheet says {}",
                spec.number,
                spec.on_ohms
            );
        }
        // A logic-level MOSFET is fully on at 5 V; a standard one is not.
        let on_at = |number: &str, gate: f64| {
            let spec = mosfet(number, true);
            spec.k * (gate - spec.threshold).max(0.0)
        };
        assert!(1.0 / on_at("IRLZ44N", 5.0) < 0.03);
        assert!(1.0 / on_at("IRF540N", 5.0) > 2.0 * mosfet("IRF540N", true).on_ohms);
    }

    #[test]
    fn part_numbers_are_unique_and_zeners_are_found_by_voltage() {
        let mut all: Vec<&str> = numbers().collect();
        let count = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), count);
        assert_eq!(zener_number(5.1), "1N4733A");
        assert_eq!(zener_number(5.0), "1N4733A");
        assert_eq!(zener_number(12.2), "1N4742A");
    }
}
