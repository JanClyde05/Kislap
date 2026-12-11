//! The lessons to watch: what each one says, shows and does.
//!
//! A lesson is a list of steps (`tour.rs` plays them). A step is said by the voice and is
//! one of three kinds: something done in the application itself (`step`), a stage of a
//! drawing at the board (`draw`), or a line of working on the sheet beside a circuit
//! (`work`). The formulas, tables and kinds that the board shows are written here, next to
//! the lessons that use them. After the words of a lesson change, `tools/make_voice.py`
//! speaks them again.
//!
//! The ideas are those of any course in electronics and in electronic communications, in
//! the order such courses teach them (Boylestad and Nashelsky for devices and circuits;
//! Tomasi, and Frenzel, for communications). The words, the examples and the numbers were
//! written for Kislap: nothing is copied from those books.

use crate::figures::{Aerial, Figure, Formula, Glyph, Kind, Scheme, Table};
use crate::tour::{draw, step, work, Course, Start, Tour};

// The working of each practice problem's twin, as it is written on the sheet: a line for
// each thing said. `{above|below}` is a fraction, `V_R` a letter with a small one after it,
// `V^2` a power.
const WORK_OHM_CURRENT: &[&str] = &[
    "V = 9 V",
    "R = 1.5 kΩ = 1500 Ω",
    "I = {V|R}",
    "I = {9 V|1500 Ω} = 6 mA",
];

const WORK_OHM_DIVIDER: &[&str] = &[
    "R1 + R2 = 2 kΩ + 1 kΩ = 3 kΩ",
    "I = {9 V|3 kΩ} = 3 mA",
    "V_2 = 3 mA × 1 kΩ = 3 V",
    "V_2 = 9 V × {R2|R1 + R2} = 3 V",
];

const WORK_OHM_POWER: &[&str] = &[
    "P = V × I = {V^2|R}",
    "P = {(12 V)^2|1000 Ω} = 144 mW",
    "144 mW is less than 250 mW: it survives",
];

const WORK_DIODE_SERIES: &[&str] = &[
    "The diode conducts",
    "It keeps about 0.7 V",
    "V_R = 9 V − 0.7 V = 8.3 V",
    "I = {8.3 V|1000 Ω} = 8.3 mA",
];

const WORK_DIODE_REVERSE: &[&str] = &[
    "Backwards: no current flows",
    "V_R = 0 A × 1000 Ω = 0 V",
    "V_D = 9 V − 0 V = 9 V",
];

const WORK_DIODE_TWO: &[&str] = &[
    "V_D = 2 × 0.7 V = 1.4 V",
    "V_R = 12 V − 1.4 V = 10.6 V",
    "I = {10.6 V|1000 Ω} = 10.6 mA",
];

const WORK_DIODE_LED: &[&str] = &[
    "V_R = 12 V − 1.85 V = 10.15 V",
    "R = {10.15 V|15 mA} = 677 Ω",
    "Next size up that is sold: 680 Ω",
    "I = {10.15 V|680 Ω} = 14.9 mA",
];

const WORK_DIODE_ZENER: &[&str] = &[
    "V_R1 = 9 V − 5.1 V = 3.9 V",
    "I_R1 = {3.9 V|220 Ω} = 17.7 mA",
    "I_load = {5.1 V|1 kΩ} = 5.1 mA",
    "I_Z = 17.7 mA − 5.1 mA = 12.6 mA",
];

const WORK_BJT_FIXED: &[&str] = &[
    "V_R1 = 9 V − 0.7 V = 8.3 V",
    "I_B = {8.3 V|330 kΩ} = 25.2 µA",
    "I_C = β × I_B = 200 × 25.2 µA = 5.03 mA",
];

const WORK_BJT_DIVIDER: &[&str] = &[
    "V_B = 12 V × {10 kΩ|43 kΩ} = 2.79 V",
    "V_E = 2.79 V − 0.7 V = 2.09 V",
    "I_E = {2.09 V|1 kΩ} = 2.09 mA",
    "V_C = 12 V − 2.09 mA × 2.2 kΩ = 7.4 V",
];

const WORK_BJT_SWITCH: &[&str] = &[
    "I_B = {5 V − 0.7 V|10 kΩ} = 430 µA",
    "β × I_B = 200 × 430 µA = 86 mA",
    "Most that R1 lets through: {12 V|470 Ω} = 25.5 mA",
    "I_C = {12 V − 0.2 V|470 Ω} = 25.1 mA",
];

const WORK_MOS_SWITCH: &[&str] = &[
    "R = 47 Ω + 0.025 Ω ≈ 47 Ω",
    "I = {12 V|47 Ω} = 255 mA",
    "Into the gate: nothing",
];

const WORK_OPAMP_INVERTING: &[&str] = &[
    "Gain = −{R2|R1}",
    "Gain = −{4.7 kΩ|1 kΩ} = −4.7",
    "V_out = −4.7 × 1 V = −4.7 V",
];

const WORK_OPAMP_NONINVERTING: &[&str] = &[
    "Gain = 1 + {R2|R1}",
    "Gain = 1 + {10 kΩ|1 kΩ} = 11",
    "V_out = 11 × 0.5 V = 5.5 V",
];

const WORK_SERIES_THREE: &[&str] = &[
    "R = 470 Ω + 1 kΩ + 1.5 kΩ = 2.97 kΩ",
    "I = {9 V|2.97 kΩ} = 3.03 mA",
    "V_2 = 3.03 mA × 1 kΩ = 3.03 V",
];

const WORK_PARALLEL_TOTAL: &[&str] = &[
    "I_1 = {12 V|2.2 kΩ} = 5.45 mA",
    "I_2 = {12 V|3.3 kΩ} = 3.64 mA",
    "I = 5.45 mA + 3.64 mA = 9.09 mA",
];

const WORK_SERIES_PARALLEL: &[&str] = &[
    "R_2 ∥ R_3 = {1 kΩ × 1 kΩ|1 kΩ + 1 kΩ} = 500 Ω",
    "V = 9 V × {500 Ω|470 Ω + 500 Ω}",
    "V = 4.64 V",
];

const WORK_CURRENT_DIVIDER: &[&str] = &[
    "R_2 ∥ R_3 = {2.2 kΩ × 3.3 kΩ|5.5 kΩ} = 1.32 kΩ",
    "V = 12 V × {1.32 kΩ|1 kΩ + 1.32 kΩ} = 6.83 V",
    "I_3 = {6.83 V|3.3 kΩ} = 2.07 mA",
];

const WORK_DIVIDER_LOADED: &[&str] = &[
    "Without a load: 9 V × {10 kΩ|20 kΩ} = 4.5 V",
    "R_2 ∥ R_3 = {10 kΩ × 22 kΩ|32 kΩ} = 6.88 kΩ",
    "V = 9 V × {6.88 kΩ|10 kΩ + 6.88 kΩ} = 3.67 V",
];

const WORK_DIVIDER_DESIGN: &[&str] = &[
    "R_2 = R_1 × {5 V|9 V − 5 V}",
    "R_2 = 4.7 kΩ × {5 V|4 V} = 5.88 kΩ",
    "Nearest that is sold: 5.6 kΩ",
    "V = 9 V × {5.6 kΩ|4.7 kΩ + 5.6 kΩ} = 4.89 V",
];

const WORK_BATTERY_INSIDE: &[&str] = &[
    "R = 1 Ω + 22 Ω = 23 Ω",
    "I = {9 V|23 Ω} = 391 mA",
    "Lost inside: 391 mA × 1 Ω = 0.39 V",
    "V = 9 V − 0.39 V = 8.61 V",
];

const WORK_TWO_SOURCES: &[&str] = &[
    "V = 9 V − 3 V = 6 V",
    "R = 1 kΩ + 2 kΩ = 3 kΩ",
    "I = {6 V|3 kΩ} = 2 mA",
];

const WORK_NODE_VOLTAGE: &[&str] = &[
    "{9 V − V|1 kΩ} + {3 V − V|1 kΩ} = {V|1 kΩ}",
    "9 V − V + 3 V − V = V",
    "12 V = 3 × V",
    "V = 4 V",
];

const WORK_BRIDGE: &[&str] = &[
    "Left: 12 V × {3 kΩ|1 kΩ + 3 kΩ} = 9 V",
    "Right: 12 V × {2 kΩ|2 kΩ + 2 kΩ} = 6 V",
    "V = 9 V − 6 V = 3 V",
];

const WORK_CAP_BLOCKS: &[&str] = &[
    "Full: I = 0",
    "V_R = 0 A × 4.7 kΩ = 0 V",
    "V_C = 5 V − 0 V = 5 V",
];

const WORK_CAP_DIVIDER: &[&str] = &[
    "Full: the capacitor takes no current",
    "V = 9 V × {4.7 kΩ|4.7 kΩ + 4.7 kΩ}",
    "V = 4.5 V",
];

const WORK_COIL_STEADY: &[&str] = &[
    "Steady: the coil is its wire, 5 Ω",
    "R = 470 Ω + 5 Ω = 475 Ω",
    "I = {9 V|475 Ω} = 18.9 mA",
];

const WORK_DIODE_OR: &[&str] = &[
    "BT2 is higher: 12 V",
    "Its diode conducts: 0.7 V",
    "V = 12 V − 0.7 V = 11.3 V",
];

const WORK_DIODE_CLAMP: &[&str] = &[
    "I_R1 = {12 V − 0.7 V|2.2 kΩ} = 5.14 mA",
    "I_load = {0.7 V|470 Ω} = 1.49 mA",
    "I_D = 5.14 mA − 1.49 mA = 3.65 mA",
];

const WORK_ZENER_HEAT: &[&str] = &[
    "I = {9 V − 5.1 V|220 Ω} = 17.7 mA",
    "P = 5.1 V × 17.7 mA = 90 mW",
];

const WORK_LED_TWO: &[&str] = &[
    "V_LEDs = 2 × 1.85 V = 3.7 V",
    "V_R = 12 V − 3.7 V = 8.3 V",
    "I = {8.3 V|470 Ω} = 17.7 mA",
];

const WORK_BJT_FIXED_VCE: &[&str] = &[
    "I_B = {9 V − 0.7 V|470 kΩ} = 17.7 µA",
    "I_C = 200 × 17.7 µA = 3.54 mA",
    "V_C = 9 V − 3.54 mA × 1 kΩ = 5.46 V",
];

const WORK_BJT_EMITTER_BIAS: &[&str] = &[
    "I_B = {9 V − 0.7 V|470 kΩ + 201 × 470 Ω} = 14.7 µA",
    "I_C = 200 × 14.7 µA = 2.94 mA",
    "V_C = 9 V − 2.94 mA × 1 kΩ = 6.06 V: not saturated",
];

const WORK_BJT_FEEDBACK: &[&str] = &[
    "I_B = {9 V − 0.7 V|150 kΩ + 201 × 1 kΩ} = 23.6 µA",
    "I_R1 = 201 × 23.6 µA = 4.74 mA",
    "V_C = 9 V − 4.74 mA × 1 kΩ = 4.26 V",
];

const WORK_BJT_FOLLOWER: &[&str] = &[
    "V_BE = 0.7 V",
    "V_E = 3.3 V − 0.7 V = 2.6 V",
    "I_E = {2.6 V|470 Ω} = 5.53 mA",
];

const WORK_BJT_SOURCE: &[&str] = &[
    "V_E = 5 V − 0.7 V = 4.3 V",
    "I_E = {4.3 V|470 Ω} = 9.15 mA",
    "I_LED ≈ I_E = 9.15 mA",
];

const WORK_BJT_LED: &[&str] = &[
    "I_B = {5 V − 0.7 V|10 kΩ} = 430 µA",
    "β × I_B = 200 × 430 µA = 86 mA: far more than needed",
    "V_R = 12 V − 1.85 V − 0.2 V = 9.95 V",
    "I = {9.95 V|680 Ω} = 14.6 mA",
];

const WORK_MOS_HEAT: &[&str] = &[
    "I = {12 V|47 Ω + 0.025 Ω} = 255 mA",
    "In the MOSFET: (255 mA)^2 × 0.025 Ω = 1.6 mW",
    "P = (255 mA)^2 × 47 Ω = 3.06 W",
];

const WORK_MOS_OFF: &[&str] = &[
    "V_GS = 0 V: off",
    "V_R1 = 0 A × 100 Ω = 0 V",
    "V_D = 9 V − 0 V = 9 V",
];

const WORK_OPAMP_FOLLOWER: &[&str] = &[
    "V_+ = 5 V × {10 kΩ|10 kΩ + 10 kΩ} = 2.5 V",
    "Gain = 1",
    "V_out = V_+ = 2.5 V",
];

const WORK_OPAMP_SUMMING: &[&str] = &[
    "V_out = −({V_1|R_1} + {V_2|R_2}) × R_3",
    "V_out = −({1 V|10 kΩ} + {2 V|10 kΩ}) × 10 kΩ",
    "V_out = −(1 V + 2 V) = −3 V",
];

const WORK_OPAMP_DIFFERENCE: &[&str] = &[
    "V_out = (V_2 − V_1) × {R_2|R_1}",
    "V_out = (3 V − 1 V) × {10 kΩ|10 kΩ}",
    "V_out = 2 V",
];

const WORK_OPAMP_DESIGN: &[&str] = &[
    "Gain = {−4.7 V|1 V} = −4.7",
    "R_2 = 4.7 × R_1 = 4.7 × 1 kΩ = 4.7 kΩ",
    "V_out = −4.7 × 1 V = −4.7 V",
];

// ---------------------------------------------------------------------------------------
// Parts: which one, and how to use it
// ---------------------------------------------------------------------------------------

const T_SMD: Table = Table {
    title: "Chip sizes: the name is the size, in hundredths of an inch",
    heads: &["size", "in millimetres", "as a resistor"],
    rows: &[
        &["0402", "1.0 × 0.5", "1/16 W: for machines to place"],
        &["0603", "1.6 × 0.8", "1/10 W: by hand, with care"],
        &["0805", "2.0 × 1.25", "1/8 W: by hand, start here"],
        &["1206", "3.2 × 1.6", "1/4 W: by hand, easily"],
        &["2512", "6.3 × 3.2", "1 W: for real heat"],
    ],
};
const W_SMD_CODE: &[&str] = &[
    "103: 10, then 3 noughts",
    "103 = 10 000 Ω = 10 kΩ",
    "471 = 470 Ω      4R7 = 4.7 Ω",
    "1002: 100, then 2 noughts = 10 kΩ, 1 %",
];
const K_SENSORS: &[Kind] = &[
    Kind { glyph: Glyph::Text("LDR"), name: "Light sensor", says: "light opens it\ndark: 250 kΩ\nbright room: 900 Ω" },
    Kind { glyph: Glyph::Text("NTC"), name: "Thermistor", says: "heat opens it\n25 °C: 10 kΩ\n50 °C: 3.6 kΩ" },
    Kind { glyph: Glyph::Divide, name: "Read by a divider", says: "a fixed resistor above:\nthe voltage between\nfollows the world" },
];
const F_SENSE_DIVIDER: Formula = Formula {
    name: "A sensor in a divider",
    pieces: &["V", " = ", "V_S", " × ", "{R_sensor|R + R_sensor}"],
    points: &[],
    with: &[
        "at 25 °C:  V = 5 V × {10 kΩ|10 kΩ + 10 kΩ} = 2.5 V",
        "at 50 °C:  V = 5 V × {3.6 kΩ|10 kΩ + 3.6 kΩ} = 1.32 V",
    ],
};
const K_NIGHT: &[Kind] = &[
    Kind { glyph: Glyph::Text("1"), name: "Sense", says: "an LDR: its resistance\nfollows the light" },
    Kind { glyph: Glyph::Text("2"), name: "Decide", says: "a transistor: on when\nits base reaches 0.7 V" },
    Kind { glyph: Glyph::Text("3"), name: "Act", says: "an LED, and the resistor\nthat protects it" },
];
const W_NIGHT_LED: &[&str] = &[
    "white LED: 3.0 V, I = 15 mA",
    "R_2 = {9 V − 3.0 V − 0.2 V|15 mA} = 387 Ω",
    "use 470 Ω:  I = {5.8 V|470 Ω} = 12 mA",
];
const W_NIGHT_BASE: &[&str] = &[
    "I_B = {I_C|50} = {12 mA|50} = 0.25 mA",
    "R_1 = {9 V − 0.7 V|0.25 mA} = 33 kΩ",
];
const W_NIGHT_DARK: &[&str] = &[
    "on when V_B reaches 0.65 V",
    "I in R_1 = {9 V − 0.65 V|33 kΩ} = 0.25 mA",
    "R_LDR = {0.65 V|0.25 mA} = 2.6 kΩ",
    "2.6 kΩ: the LDR at about 70 lux",
];
const W_THERMO: &[&str] = &[
    "at 25 °C:  R_TH = 10 kΩ",
    "V = 5 V × {10 kΩ|10 kΩ + 10 kΩ} = 2.5 V",
    "at 50 °C:  R_TH = 3.6 kΩ",
    "V = 5 V × {3.6 kΩ|10 kΩ + 3.6 kΩ} = 1.32 V",
];
const W_THERMO_BACK: &[&str] = &[
    "read 1.32 V: which temperature?",
    "R_TH = 10 kΩ × {1.32 V|5 V − 1.32 V} = 3.6 kΩ",
    "{1|T} = {1|298} + {1|3950} × ln {3.6|10}",
    "T = 323 K = 50 °C",
];
const K_R_KINDS: &[Kind] = &[
    Kind { glyph: Glyph::ResistorAxial, name: "Film resistor", says: "the everyday one\n¼ W, 5 % or 1 %\nvalue in colour bands" },
    Kind { glyph: Glyph::ResistorPower, name: "Power resistor", says: "wirewound or cement\n2 W and more\nfor real heat" },
    Kind { glyph: Glyph::ResistorChip, name: "Chip (SMD)", says: "0402, 0603, 0805\nvalue as a number: 472\nwhat factories use" },
    Kind { glyph: Glyph::Trimmer, name: "Trimmer, pot", says: "a resistor you can turn\nfor setting and tuning" },
];
const T_R_CODE: Table = Table {
    title: "Reading a resistor",
    heads: &["what you see", "how to read it", "value"],
    rows: &[
        &["yellow, violet, red, gold", "4, 7, then two zeros; gold: 5 %", "4.7 kΩ"],
        &["brown, black, orange, gold", "1, 0, then three zeros", "10 kΩ"],
        &["472 on a chip", "4, 7, then two zeros", "4.7 kΩ"],
        &["103 on a chip", "1, 0, then three zeros", "10 kΩ"],
    ],
};
const K_R_PICK: &[Kind] = &[
    Kind { glyph: Glyph::Text("Ω"), name: "Value", says: "from Ohm's law, then\nthe nearest size\nthat is sold" },
    Kind { glyph: Glyph::Text("W"), name: "Power", says: "the heat it must take,\nwith room to spare" },
    Kind { glyph: Glyph::Text("%"), name: "Tolerance", says: "5 % for most things\n1 % where it matters" },
];
const T_E12: Table = Table {
    title: "The sizes that are sold: twelve in every ten",
    heads: &["", "", "", "", "", ""],
    rows: &[
        &["10", "12", "15", "18", "22", "27"],
        &["33", "39", "47", "56", "68", "82"],
        &["100", "120", "150", "180", "220", "and so on"],
    ],
};
const F_R_POWER: Formula = Formula {
    name: "Heat in a resistor",
    pieces: &["P", " = ", "I^2", " × ", "R"],
    points: &[],
    with: &["P = (20 mA)^2 × 470 Ω", "P = 0.19 W: too much for ¼ W", "use ½ W: twice the heat, at least"],
};
const F_PARALLEL: Formula = Formula {
    name: "Two resistors side by side",
    pieces: &["R", " = ", "{R1 × R2|R1 + R2}"],
    points: &[],
    with: &["R = {100 Ω × 220 Ω|100 Ω + 220 Ω}", "R = {22 000|320} = 68.8 Ω"],
};
const K_R_USES: &[Kind] = &[
    Kind { glyph: Glyph::Limit, name: "Limit a current", says: "in series with an LED\nR = (Vs − Vled) ÷ I" },
    Kind { glyph: Glyph::PullUp, name: "Pull a pin up or down", says: "10 kΩ to supply or ground:\nan input never floats" },
    Kind { glyph: Glyph::Divide, name: "Divide a voltage", says: "two in a row\nVout = Vin × R2 ÷ (R1 + R2)" },
    Kind { glyph: Glyph::Sense, name: "Measure a current", says: "a small one in the path\nI = V ÷ R" },
];
const W_DIVIDE: &[&str] = &[
    "V_out = V_in × {R2|R1 + R2}",
    "V_out = 12 V × {10 kΩ|27 kΩ + 10 kΩ}",
    "V_out = 3.24 V",
];
const K_C_KINDS: &[Kind] = &[
    Kind { glyph: Glyph::CapCeramic, name: "Ceramic", says: "1 pF to 10 µF\nno polarity\ndecoupling, radio" },
    Kind { glyph: Glyph::CapElectrolytic, name: "Electrolytic", says: "1 µF to 10 000 µF\nhas a plus and a minus\nsmoothing a supply" },
    Kind { glyph: Glyph::CapFilm, name: "Film", says: "1 nF to 1 µF\nstable and exact\naudio, timing" },
    Kind { glyph: Glyph::CapChip, name: "Chip (SMD)", says: "ceramic, 0402 to 1206\nno marking at all:\nkeep them in their tape" },
];
const T_C_CODE: Table = Table {
    title: "Reading a capacitor",
    heads: &["printed", "means", "value"],
    rows: &[
        &["104", "10, then four zeros, in pF", "100 nF"],
        &["103", "10, then three zeros, in pF", "10 nF"],
        &["22", "just 22 pF", "22 pF"],
        &["100 µF 25 V", "the value, and the most it may see", "100 µF"],
    ],
};
const K_C_USES: &[Kind] = &[
    Kind { glyph: Glyph::Smooth, name: "Smooth a supply", says: "after a rectifier\nC = I ÷ (f × ripple)" },
    Kind { glyph: Glyph::Decouple, name: "Decouple a chip", says: "100 nF at every supply\npin, close to it" },
    Kind { glyph: Glyph::Timing, name: "Set a time", says: "with a resistor\ntime = R × C" },
    Kind { glyph: Glyph::Block, name: "Block DC, pass AC", says: "in series with a signal,\nbetween two stages" },
];
const F_SMOOTH: Formula = Formula {
    name: "How large a smoothing capacitor",
    pieces: &["C", " = ", "{I|f × ΔV}"],
    points: &[(2, "the load's current, over how often the peaks come, times the ripple you accept")],
    with: &["C = {0.1 A|120 Hz × 1 V}", "C = 833 µF: use 1000 µF"],
};
const K_C_PICK: &[Kind] = &[
    Kind { glyph: Glyph::Text("µF"), name: "Value", says: "from the job: the\nformula, then the\nnext size up" },
    Kind { glyph: Glyph::Text("V"), name: "Voltage", says: "at least 1.5 times\nwhat it will see" },
    Kind { glyph: Glyph::Text("+"), name: "Kind", says: "ceramic if it can be,\nelectrolytic if it\nmust be large" },
];
const K_L_KINDS: &[Kind] = &[
    Kind { glyph: Glyph::CoilAxial, name: "Choke", says: "µH to mH\nholds back noise\non a supply line" },
    Kind { glyph: Glyph::CoilToroid, name: "Power inductor", says: "on a ferrite core\nfor converters\nmind its current rating" },
    Kind { glyph: Glyph::CoilChip, name: "Chip inductor", says: "nH, in 0402 or 0603\nmatches antennas\nat radio frequencies" },
];
const F_XL: Formula = Formula {
    name: "The reactance of a coil",
    pieces: &["X_L", " = ", "2π", " × ", "f", " × ", "L"],
    points: &[(0, "how hard it resists AC, in ohms"), (4, "the frequency"), (6, "the inductance, in henries")],
    with: &["X_L = 2π × 2.45 GHz × 2.4 nH", "X_L = 37 Ω"],
};
const K_D_KINDS: &[Kind] = &[
    Kind { glyph: Glyph::DiodeGlass, name: "Signal diode", says: "1N4148\nfast, up to 200 mA\nsignals and logic" },
    Kind { glyph: Glyph::DiodeBlack, name: "Rectifier", says: "1N4007\n1 A, up to 1000 V\nslow: mains power" },
    Kind { glyph: Glyph::DiodeSchottky, name: "Schottky", says: "1N5819\nkeeps only 0.3 V\nfast: converters" },
    Kind { glyph: Glyph::DiodeZener, name: "Zener", says: "used backwards\nholds a fixed voltage" },
    Kind { glyph: Glyph::Led, name: "LED", says: "gives light\nkeeps 2 to 3 V" },
];
const T_D_PICK: Table = Table {
    title: "Picking a diode",
    heads: &["ask", "rule"],
    rows: &[
        &["How much current?", "rated for 1.5 times the load, at least"],
        &["How much voltage backwards?", "rated for twice the peak, at least"],
        &["How fast does it switch?", "above 10 kHz: a Schottky, or a fast diode"],
        &["Does the 0.7 V hurt?", "on low voltages: a Schottky, 0.3 V"],
    ],
};
const K_D_USES: &[Kind] = &[
    Kind { glyph: Glyph::Flyback, name: "Across a coil", says: "catches the spark when\na relay or a motor\nis switched off" },
    Kind { glyph: Glyph::Guard, name: "Battery backwards", says: "a Schottky in series\nlets current through\nonly the right way" },
    Kind { glyph: Glyph::Clamp, name: "Protect an input", says: "two diodes to the\nsupply rails keep a pin\ninside its limits" },
];
const F_ZENER: Formula = Formula {
    name: "The resistor of a zener regulator",
    pieces: &["R_S", " = ", "{V_in − V_Z|I_load + I_Z}"],
    points: &[(0, "the resistor in series: it takes up the difference"), (2, "the voltage to lose, over all the current through it")],
    with: &["R_S = {12 V − 5.1 V|20 mA + 10 mA}", "R_S = 230 Ω: use 220 Ω", "P_Z = 5.1 V × 31 mA = 160 mW"],
};
const T_LED: Table = Table {
    title: "What an LED keeps for itself",
    heads: &["colour", "voltage", "usual current"],
    rows: &[
        &["red", "1.8 to 2.0 V", "10 to 20 mA"],
        &["yellow, old green", "2.0 to 2.2 V", "10 to 20 mA"],
        &["blue, white, pure green", "3.0 to 3.3 V", "10 to 20 mA"],
        &["infrared", "1.2 to 1.5 V", "20 to 50 mA"],
    ],
};
const W_LED3: &[&str] = &[
    "V_R = 12 V − 3 × 1.85 V = 6.45 V",
    "R = {6.45 V|15 mA} = 430 Ω",
    "use 470 Ω: 13.7 mA",
];
const K_LED_MANY: &[Kind] = &[
    Kind { glyph: Glyph::Text("yes"), name: "In a row", says: "one resistor, and the\nsame current in each" },
    Kind { glyph: Glyph::Text("no"), name: "Side by side, one resistor", says: "no two LEDs are alike:\none takes most, and dies" },
    Kind { glyph: Glyph::Text("yes"), name: "Side by side, one each", says: "every LED with a\nresistor of its own" },
];
const K_Q_KINDS: &[Kind] = &[
    Kind { glyph: Glyph::To92, name: "Small signal", says: "2N3904, BC547\nup to 100 or 200 mA\nLEDs, buzzers, relays" },
    Kind { glyph: Glyph::To220, name: "Power", says: "TIP31, TIP120\namperes, with a tab\nfor a heat sink" },
    Kind { glyph: Glyph::Sot23, name: "Chip (SMD)", says: "BC817, MMBT3904\nthe same transistors\nin a tiny case" },
];
const T_Q_SHEET: Table = Table {
    title: "Four numbers on a transistor's datasheet",
    heads: &["number", "means", "2N3904"],
    rows: &[
        &["I_C max", "the most collector current", "200 mA"],
        &["V_CEO", "the most voltage across it", "40 V"],
        &["h_FE", "its gain: collector over base current", "100 to 300"],
        &["P_D", "the most heat it can shed", "625 mW"],
    ],
};
const K_Q_SWITCH: &[Kind] = &[
    Kind { glyph: Glyph::Text("1"), name: "The load", says: "between the supply\nand the collector" },
    Kind { glyph: Glyph::Text("2"), name: "The emitter", says: "to ground" },
    Kind { glyph: Glyph::Text("3"), name: "The base", says: "to the pin, through\na resistor" },
];
const W_Q_SWITCH: &[&str] = &[
    "I_C = 100 mA",
    "I_B = {I_C|20} = 5 mA",
    "R_B = {3.3 V − 0.7 V|5 mA} = 520 Ω",
    "use 470 Ω",
];
const K_Q_AMP: &[Kind] = &[
    Kind { glyph: Glyph::Text("1"), name: "Bias", says: "two resistors hold the\nbase steady: the tap\nhalf open" },
    Kind { glyph: Glyph::Text("2"), name: "Signal in", says: "through a capacitor,\nwhich leaves the bias\nundisturbed" },
    Kind { glyph: Glyph::Text("3"), name: "Signal out", says: "at the collector:\nlarger, upside down" },
];
const F_Q_GAIN: Formula = Formula {
    name: "The gain of a simple amplifier",
    pieces: &["Gain", " ≈ ", "−", "{R_C|R_E}"],
    points: &[(3, "the collector resistor over the emitter resistor"), (2, "minus: the output is upside down")],
    with: &["Gain ≈ −{2.2 kΩ|1 kΩ} = −2.2"],
};
const T_FET: Table = Table {
    title: "Reading a MOSFET's datasheet",
    heads: &["number", "means", "IRLZ44N"],
    rows: &[
        &["V_DS", "the most voltage across it", "55 V"],
        &["I_D", "the most current", "47 A"],
        &["R_DS(on)", "its resistance when fully on", "0.022 Ω at 5 V"],
        &["V_GS(th)", "where it only begins to open", "1 to 2 V"],
    ],
};
const K_BRIDGE: &[Kind] = &[
    Kind { glyph: Glyph::Text("1"), name: "One way", says: "the upper switch on the\nleft and the lower one\non the right" },
    Kind { glyph: Glyph::Text("2"), name: "The other way", says: "the other two: the\ncurrent goes back\nthrough the motor" },
    Kind { glyph: Glyph::Text("3"), name: "Brake", says: "both lower ones: the\ntwo ends of the motor\nare joined" },
    Kind { glyph: Glyph::Text("4"), name: "Let go", says: "all four open:\nit runs out" },
];
const T_DRIVERS: Table = Table {
    title: "Two bridges in a chip, and what each keeps for itself",
    heads: &["driver", "each motor", "keeps"],
    rows: &[
        &["L298N", "2 A", "2.6 V at 1 A"],
        &["L293D", "0.6 A", "2.6 V at 0.6 A"],
        &["TB6612FNG", "1.2 A", "0.5 V at 1 A"],
        &["DRV8833", "1.5 A", "0.36 V at 1 A"],
    ],
};
pub(crate) const W_BRIDGE: &[&str] = &[
    "V_battery = 7.4 V",
    "V_driver = 1.5 V",
    "V_motor = 7.4 V − 1.5 V = 5.9 V",
];
const K_SERVO: &[Kind] = &[
    Kind { glyph: Glyph::Text("M"), name: "A motor", says: "small and fast, with\ngears that make it\nslow and strong" },
    Kind { glyph: Glyph::Text("°"), name: "A sense of place", says: "a knob on the same\nshaft tells where\nthe horn is" },
    Kind { glyph: Glyph::Text("IC"), name: "A driver", says: "a chip that turns the\nmotor until the\ntwo agree" },
];
const K_SERVO_WIRES: &[Kind] = &[
    Kind { glyph: Glyph::Text("S"), name: "Orange", says: "the signal: to a pin\nof the board" },
    Kind { glyph: Glyph::Text("−"), name: "Brown", says: "ground: to its supply\nand to the board" },
    Kind { glyph: Glyph::Text("+"), name: "Red", says: "its supply: 5 or 6 V,\nand not from the board" },
];
const F_SERVO: Formula = Formula {
    name: "The pulse for an angle",
    pieces: &["t", " = ", "544 µs", " + ", "{angle|180°}", " × ", "1856 µs"],
    points: &[(2, "the pulse for 0°: the shortest"), (6, "from 0° to 180°: 2400 µs − 544 µs")],
    with: &["t = 544 µs + {90°|180°} × 1856 µs = 1472 µs"],
};
pub(crate) const W_SERVO_HELD: &[&str] = &[
    "I_turning = 100 mA",
    "I_held = 650 mA",
    "P_held = 4.8 V × 0.65 A = 3.1 W",
];
const K_FET_DRIVE: &[Kind] = &[
    Kind { glyph: Glyph::Text("N"), name: "N-channel", says: "between the load and\nground: the usual choice" },
    Kind { glyph: Glyph::Text("5 V"), name: "Logic level", says: "fully on at the voltage\nyour pin gives" },
    Kind { glyph: Glyph::Text("10k"), name: "Gate to ground", says: "a resistor keeps it off\nwhile the pin is not set" },
];
const F_FET_HEAT: Formula = Formula {
    name: "Heat in a MOSFET that is on",
    pieces: &["P", " = ", "I^2", " × ", "R_DS(on)"],
    points: &[],
    with: &["P = (5 A)^2 × 0.022 Ω", "P = 0.55 W: warm, no heat sink"],
};
const T_OPAMPS: Table = Table {
    title: "Three op-amps, and what to check",
    heads: &["", "LM358", "TL081", "LM741"],
    rows: &[
        &["supply", "3 to 32 V, one battery", "±5 to ±18 V", "±5 to ±18 V"],
        &["output reaches", "down to ground", "within 1.5 V", "within 2 V"],
        &["gain × bandwidth", "1 MHz", "3 MHz", "1 MHz"],
        &["slew rate", "0.3 V/µs", "13 V/µs", "0.5 V/µs"],
        &["good for", "sensors, batteries", "audio, fast signals", "learning"],
    ],
};
const K_OP_CIRCUITS: &[Kind] = &[
    Kind { glyph: Glyph::Follower, name: "Follower", says: "gain of 1: copies a\nvoltage, and can\nfeed a load" },
    Kind { glyph: Glyph::NonInverting, name: "Non-inverting", says: "gain = 1 + R2 ÷ R1\nsame way up" },
    Kind { glyph: Glyph::Inverting, name: "Inverting", says: "gain = −R2 ÷ R1\nupside down" },
    Kind { glyph: Glyph::Comparator, name: "Comparator", says: "no feedback: the\noutput slams high\nor low" },
    Kind { glyph: Glyph::Summer, name: "Summing", says: "adds several inputs:\na mixer" },
];
const F_HEAT: Formula = Formula {
    name: "How hot a part gets",
    pieces: &["T", " = ", "T_air", " + ", "P", " × ", "θ"],
    points: &[(4, "the power it turns into heat, in watts"), (6, "how badly it sheds heat: degrees for every watt")],
    with: &["T = 25 °C + 0.54 W × 290 °C/W", "T = 180 °C: far too hot"],
};

// Buzzers, supplies, switches, potentiometers, crystals, displays and sensor modules.
const K_BUZZ_ACTIVE: &[Kind] = &[
    Kind { glyph: Glyph::Text("DC"), name: "Active", says: "its own oscillator inside\ngive it its voltage: it sounds\none note only" },
    Kind { glyph: Glyph::Text("~"), name: "Passive", says: "a coil or a crystal, no more\nsounds at whatever\nit is driven with: any note" },
];
const K_BUZZ_KINDS: &[Kind] = &[
    Kind { glyph: Glyph::BuzzerTht, name: "With legs (THT)", says: "a 12 mm drum\nits legs go through\nthe board: by hand" },
    Kind { glyph: Glyph::BuzzerSmd, name: "Flat (SMD)", says: "5 to 9 mm square\nsoldered on the surface:\nfor machines to place" },
    Kind { glyph: Glyph::Piezo, name: "Bare piezo disc", says: "brass and a crystal\nno case of its own\nalmost no current" },
    Kind { glyph: Glyph::Speaker, name: "Small speaker", says: "8 Ω: louder, fuller\nneeds an amplifier" },
];
const T_BUZZ_FOUR: Table = Table {
    title: "The four buzzers among Kislap's parts",
    heads: &["", "with legs (THT)", "flat (SMD)"],
    rows: &[
        &["active", "5 V, 25 mA, sounds at 2.3 kHz", "5 V, 25 mA, sounds at 2.7 kHz"],
        &["passive", "a 42 Ω coil, loudest near 2.3 kHz", "a 16 Ω coil, loudest near 2.7 kHz"],
    ],
};
const T_BUZZ_PICK: Table = Table {
    title: "Picking a buzzer: ask in this order",
    heads: &["ask", "then"],
    rows: &[
        &["One beep, or notes?", "one beep: active. A tune: passive"],
        &["Built by hand, or by machine?", "by hand: with legs. By machine: flat"],
        &["What voltage is there?", "its rated voltage: 3 V, 5 V or 12 V"],
        &["How loud?", "85 dB at 10 cm fills a room"],
        &["How much current?", "with a coil: 30 mA. A piezo: 5 mA"],
    ],
};
const F_BUZZ_DRIVE: Formula = Formula {
    name: "Can a pin drive it?",
    pieces: &["I", " = ", "{V|R_coil}"],
    points: &[(2, "the supply, over the resistance of the buzzer's coil")],
    with: &["I = {5 V|42 Ω} = 119 mA", "a pin gives 20 mA: it needs a transistor"],
};
const K_BUZZ_DRIVE: &[Kind] = &[
    Kind { glyph: Glyph::Text("pin"), name: "Straight from a pin", says: "only a piezo, or an\nactive one that takes\nless than 20 mA" },
    Kind { glyph: Glyph::To92, name: "Through a transistor", says: "the pin switches the\ntransistor, and that\nswitches the buzzer" },
    Kind { glyph: Glyph::Flyback, name: "A diode across a coil", says: "a coil kicks back when\nit is switched off:\nthe diode catches it" },
];
const W_BUZZ_BASE: &[&str] = &[
    "I_C = {5 V − 0.2 V|42 Ω} = 114 mA",
    "I_B = {114 mA|20} = 5.7 mA",
    "R_B = {5 V − 0.7 V|5.7 mA} = 754 Ω",
    "use 680 Ω: the next size down",
];
const K_SUPPLY: &[Kind] = &[
    Kind { glyph: Glyph::CoinCell, name: "Coin cell", says: "CR2032: 3 V, 220 mAh\nfor small currents:\nclocks, remotes" },
    Kind { glyph: Glyph::CellAa, name: "AA cell", says: "1.5 V, 2500 mAh\nthree in a row\nmake 4.5 V" },
    Kind { glyph: Glyph::Block9V, name: "9 V block", says: "six tiny cells in a case\nonly 500 mAh\nmeters, smoke alarms" },
    Kind { glyph: Glyph::LiIon, name: "Lithium cell", says: "3.7 V, 2500 mAh\ncan be charged again\nneeds protecting" },
    Kind { glyph: Glyph::UsbPlug, name: "USB", says: "5 V, 500 mA and more\nnever runs out" },
];
const F_HOURS: Formula = Formula {
    name: "How long a battery lasts",
    pieces: &["t", " = ", "{capacity|current}"],
    points: &[(2, "milliampere-hours, over the milliamperes the circuit draws")],
    with: &["an AA cell:  t = {2500 mAh|20 mA} = 125 h", "a 9 V block:  t = {500 mAh|20 mA} = 25 h"],
};
const F_SAG: Formula = Formula {
    name: "Why a battery's voltage sags under load",
    pieces: &["V", " = ", "V_0", " − ", "I", " × ", "R_inside"],
    points: &[(6, "every battery has a small resistance inside it")],
    with: &["a coin cell has about 15 Ω inside. At 20 mA:", "V = 3 V − 20 mA × 15 Ω = 2.7 V"],
};
const T_SUPPLY_PICK: Table = Table {
    title: "Picking a supply",
    heads: &["ask", "then"],
    rows: &[
        &["What voltage?", "cells in a row add: 3 × 1.5 V = 4.5 V"],
        &["How much current, at most?", "coin cell: 3 mA. AA: 1 A. USB: 500 mA"],
        &["For how long?", "capacity ÷ current = hours"],
        &["Must the voltage be exact?", "then a regulator after the battery"],
    ],
};
const K_SWITCH: &[Kind] = &[
    Kind { glyph: Glyph::Tactile, name: "Push button", says: "closed only while pressed\n12 V, 50 mA\nfor a pin to read" },
    Kind { glyph: Glyph::SlideSwitch, name: "Slide switch", says: "stays where it is put\nthree legs: one way\nor the other" },
    Kind { glyph: Glyph::ToggleSwitch, name: "Toggle switch", says: "a lever, for a panel\nseveral amperes" },
    Kind { glyph: Glyph::DipSwitch, name: "DIP switch", says: "a row of tiny ones\nfor settings that are\nset once" },
    Kind { glyph: Glyph::Relay, name: "Relay", says: "a switch that a current\nthrows: a coil pulls\nits contact shut" },
];
const T_POLES: Table = Table {
    title: "Poles and throws: how a switch is named",
    heads: &["name", "what it is", "used for"],
    rows: &[
        &["SPST", "one path: open or closed", "on and off"],
        &["SPDT", "one path, two ways to go", "choosing between two"],
        &["DPDT", "two paths, two ways each", "reversing a motor"],
    ],
};
const K_SWITCH_PICK: &[Kind] = &[
    Kind { glyph: Glyph::Text("A"), name: "Current", says: "what it must carry:\na button 50 mA,\na toggle amperes" },
    Kind { glyph: Glyph::Text("V"), name: "Voltage", says: "what it must break:\nnever the mains with\na switch made for 12 V" },
    Kind { glyph: Glyph::Text("?"), name: "Stay, or spring back", says: "a switch stays\na button springs back" },
];
const K_POT: &[Kind] = &[
    Kind { glyph: Glyph::PotPanel, name: "Panel potentiometer", says: "a shaft for a knob\n10 kΩ is the usual one\nvolume, brightness" },
    Kind { glyph: Glyph::Trimmer, name: "Trimmer", says: "turned with a screwdriver\nset once, and left" },
    Kind { glyph: Glyph::PotSlide, name: "Slide potentiometer", says: "moves in a line\nmixing desks" },
    Kind { glyph: Glyph::Text("25×"), name: "Multi-turn trimmer", says: "25 turns end to end\nfor setting something\nexactly" },
];
const K_POT_USE: &[Kind] = &[
    Kind { glyph: Glyph::Divide, name: "As a divider", says: "all three legs:\nthe wiper gives a share\nof the voltage" },
    Kind { glyph: Glyph::Limit, name: "As a variable resistor", says: "the wiper and one end:\na resistor that\nyou can change" },
];
const F_POT: Formula = Formula {
    name: "What the wiper gives",
    pieces: &["V", " = ", "V_S", " × ", "{how far it is turned|a whole turn}"],
    points: &[],
    with: &["a third of the way, on 9 V:  V = 9 V × {1|3} = 3 V"],
};
const T_POT_PICK: Table = Table {
    title: "Picking a potentiometer",
    heads: &["ask", "then"],
    rows: &[
        &["What value?", "10 kΩ for a pin to read"],
        &["Linear or logarithmic?", "B: linear, settings. A: logarithmic, volume"],
        &["Knob or screwdriver?", "a knob for the user, a trimmer for the builder"],
        &["How much heat?", "a tenth of a watt: signals only"],
    ],
};
const K_XTAL: &[Kind] = &[
    Kind { glyph: Glyph::CrystalCan, name: "Crystal", says: "two legs, either way round\nneeds two small capacitors\n4 to 20 MHz" },
    Kind { glyph: Glyph::CrystalSmd, name: "SMD crystal", says: "the same, flat\nfour pads, two of them\nthe crystal" },
    Kind { glyph: Glyph::Resonator, name: "Ceramic resonator", says: "three legs: its capacitors\nare inside it\ncheaper, less exact" },
    Kind { glyph: Glyph::OscillatorCan, name: "Oscillator module", says: "four legs: give it 5 V,\na finished clock\ncomes out" },
];
const F_XTAL_LOAD: Formula = Formula {
    name: "The two capacitors beside a crystal",
    pieces: &["C", " = ", "2 × (", "C_L", " − ", "C_stray", ")"],
    points: &[(3, "the load its datasheet asks for: often 18 pF"), (5, "what the board adds by itself: about 5 pF")],
    with: &["C = 2 × (18 pF − 5 pF) = 26 pF", "use 22 pF: the usual value"],
};
const F_TCY: Formula = Formula {
    name: "How long one instruction of a PIC takes",
    pieces: &["t", " = ", "{4|f}"],
    points: &[(2, "four beats of the crystal for every instruction")],
    with: &["at 20 MHz:  t = {4|20 MHz} = 0.2 µs", "5 million instructions a second"],
};
const T_XTAL_PICK: Table = Table {
    title: "Which frequency, and why",
    heads: &["frequency", "why that one"],
    rows: &[
        &["32.768 kHz", "halves fifteen times to one second: clocks"],
        &["4 MHz", "slow and thrifty"],
        &["11.0592 MHz", "divides exactly to the speeds of a serial port"],
        &["16 MHz", "what an Arduino Uno runs at"],
        &["20 MHz", "the most a PIC16F877A may be given"],
    ],
};
const K_DISPLAY: &[Kind] = &[
    Kind { glyph: Glyph::Led, name: "Single LEDs", says: "a pin each\non or off\na status, an alarm" },
    Kind { glyph: Glyph::SevenSegment, name: "Seven segments", says: "a digit from seven bars\nbright, read from afar\na pin for every bar" },
    Kind { glyph: Glyph::Lcd, name: "Character LCD", says: "16 letters, 2 rows\nclear in daylight\nneeds a backlight at night" },
    Kind { glyph: Glyph::OledModule, name: "OLED", says: "128 by 64 points\nevery point its own light\ntwo pins" },
];
const T_DISPLAY_PICK: Table = Table {
    title: "Picking a display",
    heads: &["ask", "then"],
    rows: &[
        &["What is to be shown?", "on or off: an LED. Numbers: 7 segments. Words: LCD, OLED"],
        &["How many pins are free?", "on the two-wire bus: only two"],
        &["Read where?", "in sunlight: LCD. In the dark: OLED, LEDs"],
        &["On a battery?", "LCD, no backlight: 1 mA. OLED: 10 to 20 mA"],
    ],
};
const K_SENSOR_OUT: &[Kind] = &[
    Kind { glyph: Glyph::Divide, name: "A resistance", says: "an LDR, a thermistor:\nput it in a divider\nand read a voltage" },
    Kind { glyph: Glyph::Text("V"), name: "A voltage", says: "an analogue module:\nits output follows\nwhat it measures" },
    Kind { glyph: Glyph::Text("0/1"), name: "Yes or no", says: "a comparator and a screw\ninside: one pin,\nhigh or low" },
    Kind { glyph: Glyph::Text("I²C"), name: "Numbers, on a bus", says: "a chip that measures,\ndoes the sums, and\nanswers in numbers" },
];
const T_SENSOR_PICK: Table = Table {
    title: "Picking a sensor",
    heads: &["ask", "then"],
    rows: &[
        &["What is to be measured?", "light, heat, distance, movement"],
        &["Over what range?", "its datasheet says from where to where"],
        &["What does the program need?", "a number: analogue or a bus. Yes or no: digital"],
        &["What supply?", "3.3 V or 5 V: it must match the board"],
    ],
};
const K_IR: &[Kind] = &[
    Kind { glyph: Glyph::IrLed, name: "Infrared LED", says: "clear, or tinted blue\n940 nm: 1.2 V, 20 mA\nit sends" },
    Kind { glyph: Glyph::IrEye, name: "Phototransistor", says: "black: lets infrared in\nand keeps daylight out\nit catches" },
    Kind { glyph: Glyph::IrReceiver, name: "Remote receiver", says: "three legs: hears only\nlight that flashes\n38 000 times a second" },
];

// Modules built from parts: the infrared obstacle sensor, and the tone generator.
const K_IR_JOBS: &[Kind] = &[
    Kind { glyph: Glyph::IrLed, name: "1. Send", says: "an infrared LED,\nand its resistor" },
    Kind { glyph: Glyph::IrEye, name: "2. Catch", says: "a phototransistor, and\na resistor that makes\nits current a voltage" },
    Kind { glyph: Glyph::Comparator, name: "3. Decide", says: "a comparator, and a\nscrew for the threshold" },
    Kind { glyph: Glyph::Led, name: "4. Say", says: "a light that comes on\nwhen something is there" },
];
const W_IR_LED: &[&str] = &[
    "V_R1 = 5 V − 1.2 V = 3.8 V",
    "R_1 = {3.8 V|20 mA} = 190 Ω",
    "use 220 Ω:  I = {3.8 V|220 Ω} = 17 mA",
];
const W_IR_EYE: &[&str] = &[
    "nothing near:  I = 0,  V = 5 V",
    "a white card, close:  I = {17 mA|10} = 1.7 mA",
    "V = 5 V − I × R_2",
    "R_2 = 10 kΩ:  at 0 V with only 0.5 mA",
];
const W_IR_SET: &[&str] = &[
    "RV1 in the middle:  V_set = 2.5 V",
    "V below 2.5 V:  the output goes low",
    "I_LED = {5 V − 2 V|1 kΩ} = 3 mA",
];
const W_TONE: &[&str] = &[
    "t = 0.69 × R × C",
    "t = 0.69 × 10 kΩ × 68 nF = 0.47 ms",
    "T = 2 × t = 0.94 ms",
    "f = {1|T} = {1|0.94 ms} = 1.07 kHz",
];
const W_TONE_NEW: &[&str] = &[
    "wanted:  f = 2.3 kHz",
    "T = {1|2.3 kHz} = 0.43 ms",
    "C = {T|1.38 × R} = {0.43 ms|1.38 × 10 kΩ} = 31 nF",
    "use 33 nF:  f = 2.2 kHz",
];

// Boards and chips.
const K_MCU_PARTS: &[Kind] = &[
    Kind { glyph: Glyph::Text("CPU"), name: "A processor", says: "one small step\nafter another,\nmillions a second" },
    Kind { glyph: Glyph::Text("ROM"), name: "Program memory", says: "holds your program,\nwith or without power" },
    Kind { glyph: Glyph::Text("RAM"), name: "Working memory", says: "what it is counting\nright now: gone when\nthe power goes" },
    Kind { glyph: Glyph::Text("I/O"), name: "Pins", says: "its hands and ears:\nthey switch, measure\nand talk" },
];
const K_PIN_LIMITS: &[Kind] = &[
    Kind { glyph: Glyph::Text("20 mA"), name: "From one pin", says: "an LED and its resistor: yes\na motor, a relay, a buzzer\nwith a coil: no" },
    Kind { glyph: Glyph::Text("5 V"), name: "Never more", says: "more than its supply\non a pin harms the chip" },
    Kind { glyph: Glyph::Text("GND"), name: "One ground", says: "the board and what it\ntalks to share\ntheir ground" },
];
const W_DUSK: &[&str] = &[
    "V = 5 V × {R_LDR|R_1 + R_LDR}",
    "bright, 900 Ω:  V = 0.41 V, reads 84",
    "dusk, 6.7 kΩ:  V = 2.0 V, reads 409",
    "dark, 250 kΩ:  V = 4.8 V, reads 984",
];
const W_VOLT: &[&str] = &[
    "reading = {V|5 V} × 1023",
    "V = reading × {5 V|1023}",
    "reading 470:  V = 470 × {5 V|1023} = 2.30 V",
    "one step = {5 V|1023} = 4.9 mV",
];
const W_VOLT_RANGE: &[&str] = &[
    "more than 5 V: a divider in front",
    "V_A0 = V_in × {R_2|R_1 + R_2}",
    "30 kΩ above 10 kΩ:  a quarter",
    "20 V in gives 5 V on A0",
];
const T_MCU: Table = Table {
    title: "Five chips, side by side",
    heads: &["chip", "legs", "program room", "supply", "known for"],
    rows: &[
        &["ATtiny85", "8", "8 kB", "2.7 to 5.5 V", "small: no crystal needed"],
        &["ATmega328P", "28", "32 kB", "1.8 to 5.5 V", "the Arduino Uno and Nano"],
        &["PIC16F84A", "18", "1 k words", "2 to 5.5 V", "the classic to learn on"],
        &["PIC16F877A", "40", "8 k words", "2 to 5.5 V", "33 pins, much built in"],
        &["ESP32", "module", "4 MB", "3.3 V only", "Wi-Fi and Bluetooth"],
    ],
};
const K_MCU_ASK: &[Kind] = &[
    Kind { glyph: Glyph::Dip40, name: "How many pins?", says: "count what it must\nswitch, read\nand talk to" },
    Kind { glyph: Glyph::Text("kB"), name: "How much program?", says: "a blink: 1 kB\na display: 12 kB" },
    Kind { glyph: Glyph::CoinCell, name: "What supply?", says: "a coin cell: 3 V\nUSB: 5 V\nan ESP32: 3.3 V only" },
    Kind { glyph: Glyph::RadioModule, name: "Radio?", says: "Wi-Fi or Bluetooth:\na chip that has it" },
    Kind { glyph: Glyph::NanoBoard, name: "How does it get in?", says: "a board has a plug\na bare chip needs\na programmer" },
];
const T_TINY_LEGS: Table = Table {
    title: "The eight legs of an ATtiny85",
    heads: &["leg", "name", "what it does"],
    rows: &[
        &["1", "RESET", "held low, the chip stops and listens"],
        &["2, 3", "PB3, PB4", "pins 3 and 4 of a sketch"],
        &["4", "GND", "ground"],
        &["5, 6, 7", "PB0, PB1, PB2", "pins 0, 1, 2: also the programming wires"],
        &["8", "VCC", "its supply: 2.7 V to 5.5 V"],
    ],
};
const F_TINY_CLOCK: Formula = Formula {
    name: "Why a new ATtiny85 is slow",
    pieces: &["f", " = ", "{8 MHz|8}", " = 1 MHz"],
    points: &[(2, "its own clock, divided by eight: that is how it is sold")],
    with: &["a delay of 1 s then lasts 8 s", "Burn Bootloader sets a fuse: the division is gone"],
};
const K_PIC_NEEDS: &[Kind] = &[
    Kind { glyph: Glyph::Text("5 V"), name: "A supply", says: "5 V on VDD,\nground on VSS" },
    Kind { glyph: Glyph::PullUp, name: "MCLR held high", says: "10 kΩ from MCLR\nto the supply:\nlow means reset" },
    Kind { glyph: Glyph::CrystalCan, name: "A clock", says: "a crystal, and 22 pF\nfrom each of its legs\nto ground" },
    Kind { glyph: Glyph::Text("HEX"), name: "A program", says: "written into it\nby a programmer" },
];
const T_PIC_CONFIG: Table = Table {
    title: "The configuration bits of Blink: 0x2F4A",
    heads: &["bit", "set to", "which means"],
    rows: &[
        &["Oscillator", "HS", "a crystal above 4 MHz"],
        &["Watchdog timer", "off", "nothing resets it while it works"],
        &["Brown-out reset", "on", "it stops if the supply falls below 4 V"],
        &["Low-voltage programming", "off", "leg 36 stays an ordinary pin"],
    ],
};

// ---------------------------------------------------------------------------------------
// The oscilloscope and the meters
// ---------------------------------------------------------------------------------------

const W_SCOPE_F: &[&str] = &["one wave = 5 squares × 200 µs = 1 ms", "f = {1|1 ms} = 1 kHz"];
const W_SCOPE_PHASE: &[&str] = &["late by 125 µs, of 1 ms", "phase = {125 µs|1 ms} × 360° = 45°"];
const K_METERS: &[Kind] = &[
    Kind { glyph: Glyph::Text("V"), name: "Voltmeter", says: "across the part:\none lead on each side" },
    Kind { glyph: Glyph::Text("A"), name: "Ammeter", says: "in the path: the current\nhas to go through it" },
    Kind { glyph: Glyph::Text("!"), name: "Never", says: "an ammeter across a\nbattery: it is a short\ncircuit" },
];

// ---------------------------------------------------------------------------------------
// Radio by hand: SWR, impedance, matching
// ---------------------------------------------------------------------------------------

const T_DB: Table = Table {
    title: "Decibels to remember",
    heads: &["change", "means"],
    rows: &[
        &["+3 dB", "twice the power"],
        &["+10 dB", "ten times the power"],
        &["+20 dB", "a hundred times"],
        &["−3 dB", "half"],
        &["−10 dB", "a tenth"],
    ],
};
const F_Z: Formula = Formula {
    name: "Impedance",
    pieces: &["Z", " = ", "R", " + ", "j", "X"],
    points: &[(2, "resistance: really uses the power up"), (5, "reactance: stores it, and gives it back"), (4, "j is only a label: of another kind")],
    with: &["Z = 28 − j22 Ω"],
};
const F_GAMMA: Formula = Formula {
    name: "The reflection coefficient",
    pieces: &["Γ", " = ", "{Z_L − Z_0|Z_L + Z_0}"],
    points: &[(0, "gamma: the share of the wave that comes back"), (2, "the load, compared with what the line expects")],
    with: &["Γ = {75 Ω − 50 Ω|75 Ω + 50 Ω}", "Γ = {25|125} = 0.2"],
};
const W_GAMMA_POWER: &[&str] = &["power back = Γ^2", "= 0.2 × 0.2 = 0.04", "4 % comes back: 96 % goes out"];
const F_SWR: Formula = Formula {
    name: "Standing wave ratio",
    pieces: &["SWR", " = ", "{1 + Γ|1 − Γ}"],
    points: &[(2, "one plus gamma, over one minus gamma")],
    with: &["SWR = {1 + 0.2|1 − 0.2} = {1.2|0.8}", "SWR = 1.5"],
};
const T_SWR: Table = Table {
    title: "SWR, and what it costs",
    heads: &["SWR", "comes back", "verdict"],
    rows: &[
        &["1.0", "0 %", "perfect"],
        &["1.5", "4 %", "very good"],
        &["2.0", "11 %", "good enough"],
        &["3.0", "25 %", "poor"],
        &["6.0", "51 %", "bad: half is lost"],
    ],
};
const F_RL: Formula = Formula {
    name: "Return loss",
    pieces: &["RL", " = ", "−20 log", " Γ"],
    points: &[(0, "how far below the forward wave the returning one is, in dB")],
    with: &["RL = −20 log 0.2 = 14 dB"],
};
const T_RL: Table = Table {
    title: "Three ways of saying one thing",
    heads: &["SWR", "return loss", "lost to the mismatch"],
    rows: &[
        &["1.2", "21 dB", "0.04 dB"],
        &["1.5", "14 dB", "0.18 dB"],
        &["2.0", "9.5 dB", "0.51 dB"],
        &["3.0", "6 dB", "1.25 dB"],
    ],
};
const K_L_NETWORK: &[Kind] = &[
    Kind { glyph: Glyph::Text("1"), name: "A part in series", says: "on the side of the\nsmaller resistance" },
    Kind { glyph: Glyph::Text("2"), name: "A part across", says: "on the side of the\nlarger resistance" },
    Kind { glyph: Glyph::Text("L+C"), name: "One of each", says: "a coil and a capacitor:\nan L network" },
];
const W_LMATCH_Q: &[&str] = &[
    "Q = √({R_high|R_low} − 1) = √({35|28} − 1) = 0.5",
    "X_series = Q × R_low = 0.5 × 28 Ω = 14 Ω",
    "X_across = {R_high|Q} = {35 Ω|0.5} = 70 Ω",
];
const W_LMATCH_PARTS: &[&str] = &[
    "coil: 14 Ω + 22 Ω = 36 Ω",
    "L = {X|2π f} = {36|2π × 2.45 GHz} = 2.34 nH",
    "C = {1|2π f X} = {1|2π × 2.45 GHz × 70} = 0.93 pF",
];
const K_LINES: &[Kind] = &[
    Kind { glyph: Glyph::Coax, name: "Coaxial cable", says: "a wire inside a shield:\nkeeps the signal in,\nand noise out" },
    Kind { glyph: Glyph::PcbTrace, name: "A track on a board", says: "copper over a ground\nplane: the same\nthing, flat" },
];
const F_Z0: Formula = Formula {
    name: "What sets a cable's impedance",
    pieces: &["Z_0", " = ", "{138|√(ε)}", " × ", "log {D|d}"],
    points: &[(0, "what the cable looks like to a wave travelling along it"), (4, "the width of the shield, over the width of the wire"), (2, "what the plastic between them is")],
    with: &["made to be: Z_0 = 50 Ω"],
};
const T_CABLES: Table = Table {
    title: "What 10 m of cable cost, at 915 MHz",
    heads: &["cable", "as thick as", "loses", "what arrives"],
    rows: &[
        &["RG-174", "2.8 mm", "9.6 dB", "a tenth"],
        &["RG-58", "5 mm", "5.7 dB", "a quarter"],
        &["LMR-400", "10 mm", "1.3 dB", "three quarters"],
    ],
};

// ---------------------------------------------------------------------------------------
// Antennas, one by one
// ---------------------------------------------------------------------------------------

const T_GAIN: Table = Table {
    title: "The gain of common antennas",
    heads: &["antenna", "gain", "sends"],
    rows: &[
        &["chip antenna", "about 1.5 dBi", "all round, weakly"],
        &["quarter-wave whip", "2 to 5 dBi", "all round the horizon"],
        &["half-wave dipole", "2.15 dBi", "broadside, not off its ends"],
        &["Yagi, 3 elements", "about 7 dBi", "one way"],
        &["dish", "20 dBi and more", "a narrow beam"],
    ],
};
const K_POLARISED: &[Kind] = &[
    Kind { glyph: Glyph::Whip, name: "Upright", says: "a whip standing up" },
    Kind { glyph: Glyph::Dipole, name: "Lying flat", says: "a dipole on its side" },
    Kind { glyph: Glyph::Text("−20 dB"), name: "One of each", says: "the two do not suit:\nyou can lose 20 dB" },
];
const W_DIPOLE: &[&str] = &[
    "λ = {300|f in MHz} = {300|433} = 0.693 m",
    "length = 0.95 × {λ|2} = 0.329 m",
    "each half: 16.5 cm",
];
const W_WHIP: &[&str] = &[
    "length = 0.95 × {λ|4} = {71|f in MHz} m",
    "433 MHz: {71|433} = 16.4 cm",
    "2.45 GHz: {71|2450} = 2.9 cm",
];
const T_YAGI: Table = Table {
    title: "A Yagi of three elements, for 433 MHz",
    heads: &["element", "length", "does"],
    rows: &[
        &["reflector", "34.6 cm", "behind: throws the wave forward"],
        &["driven dipole", "32.9 cm", "the only one with a cable"],
        &["director", "31.3 cm", "in front: pulls the wave on"],
        &["between them", "about 14 cm", "a fifth of a wavelength"],
    ],
};
const K_BOARD_ANTENNAS: &[Kind] = &[
    Kind { glyph: Glyph::PcbTrace, name: "Inverted-F track", says: "drawn in copper: free\nneeds 15 by 6 mm\nof clear board" },
    Kind { glyph: Glyph::ChipAntenna, name: "Chip antenna", says: "a ceramic block,\n3 by 1.5 mm, with an\narea to keep clear" },
    Kind { glyph: Glyph::Spring, name: "Wire or spring", says: "soldered on:\ngood, but tall" },
];
const K_TRACE_KINDS: &[Kind] = &[
    Kind { glyph: Glyph::PcbStraight, name: "Quarter-wave trace", says: "straight up from the\nedge of the ground:\nsimplest, and tallest" },
    Kind { glyph: Glyph::PcbMeander, name: "Meander", says: "the same trace,\nfolded to and fro:\nlow, a narrower band" },
    Kind { glyph: Glyph::PcbTrace, name: "Inverted F", says: "lying down, joined to\nground at one end,\nfed a little way along" },
];
const W_BOARD_QUARTER: &[&str] = &[
    "λ = {c|f} = {299 792|2440 MHz} = 122.9 mm",
    "{λ|4} = {122.9 mm|4} = 30.7 mm",
    "on a 1.6 mm board: 30.7 mm × 0.78 = 24.0 mm",
];
const W_BOARD_F: &[&str] = &[
    "height = 0.045 × λ = 5.5 mm",
    "arm = 24.0 mm − 5.5 mm = 18.4 mm",
    "feed to short = 0.03 × λ = 3.7 mm",
];
const K_BOARD_RULES: &[Kind] = &[
    Kind { glyph: Glyph::Text("1"), name: "Keep copper away", says: "no ground and no tracks\nunder or beside it" },
    Kind { glyph: Glyph::Text("2"), name: "At the edge", says: "of the board,\npointing outward" },
    Kind { glyph: Glyph::Text("3"), name: "Leave three pads", says: "for matching parts,\nbetween chip\nand antenna" },
];

// ---------------------------------------------------------------------------------------
// Communications: how a message gets through
// ---------------------------------------------------------------------------------------

const W_HORIZON: &[&str] = &[
    "d = 4.12 × (√(h_1) + √(h_2)) km",
    "both at 1.5 m: 4.12 × (1.22 + 1.22) = 10 km",
    "one at 10 m: 4.12 × (3.16 + 1.22) = 18 km",
];
const F_PATH_LOSS: Formula = Formula {
    name: "Loss on the way, through open air",
    pieces: &["loss", " = ", "32.4", " + ", "20 log f", " + ", "20 log d"],
    points: &[(4, "the frequency, in MHz: higher loses more"), (6, "the distance, in km: twice as far, 6 dB more")],
    with: &["433 MHz, 1 km: 32.4 + 52.7 + 0 = 85 dB"],
};
const F_AM_WIDTH: Formula = Formula {
    name: "The room an AM signal needs",
    pieces: &["BW", " = ", "2", " × ", "f_m"],
    points: &[(4, "the highest frequency in the message")],
    with: &["speech up to 5 kHz: BW = 10 kHz"],
};
const K_FM_WHY: &[Kind] = &[
    Kind { glyph: Glyph::Text("AM"), name: "Noise adds to the height", says: "and an AM receiver\nhears all of it" },
    Kind { glyph: Glyph::Text("FM"), name: "The height is ignored", says: "only the frequency\ncounts: it sounds clean" },
];
const F_CARSON: Formula = Formula {
    name: "Carson's rule",
    pieces: &["BW", " = ", "2", " × ", "(", "Δf", " + ", "f_m", ")"],
    points: &[(5, "how far the carrier is pushed off its frequency"), (7, "the highest frequency in the message")],
    with: &["FM radio: 2 × (75 kHz + 15 kHz) = 180 kHz"],
};
const K_DIGITAL: &[Kind] = &[
    Kind { glyph: Glyph::Text("ASK"), name: "Height", says: "carrier on for 1,\noff for 0\nsimple; hears noise" },
    Kind { glyph: Glyph::Text("FSK"), name: "Frequency", says: "one frequency for 1,\nanother for 0\nBluetooth, nRF24" },
    Kind { glyph: Glyph::Text("PSK"), name: "Phase", says: "the wave is flipped\nover for a 1\nWi-Fi" },
];
const F_SHANNON: Formula = Formula {
    name: "The most data a channel can carry",
    pieces: &["C", " = ", "B", " × ", "log_2", " (1 + {S|N})"],
    points: &[(2, "the bandwidth: how much room you have"), (5, "signal over noise: how clearly you are heard")],
    with: &[],
};
const T_SF: Table = Table {
    title: "LoRa, 125 kHz wide",
    heads: &["setting", "data", "hears down to"],
    rows: &[
        &["SF7", "5500 bits a second", "−123 dBm"],
        &["SF9", "1800 bits a second", "−129 dBm"],
        &["SF12", "290 bits a second", "−136 dBm"],
    ],
};
const F_NOISE: Formula = Formula {
    name: "The noise a receiver lets in",
    pieces: &["N", " = ", "−174 dBm", " + ", "10 log B"],
    points: &[(2, "the noise in every hertz, at room temperature"), (4, "the bandwidth of the receiver, in hertz")],
    with: &["B = 125 kHz: N = −174 + 51 = −123 dBm"],
};
const K_SUPERHET: &[Kind] = &[
    Kind { glyph: Glyph::Text("RF"), name: "Amplify", says: "everything the\nantenna brings" },
    Kind { glyph: Glyph::Text("×"), name: "Mix", says: "with a tone made inside:\nmoves the station to\none fixed frequency" },
    Kind { glyph: Glyph::Text("IF"), name: "Filter", says: "sharply, at that\nfixed frequency" },
    Kind { glyph: Glyph::Text("out"), name: "Detect", says: "take the message\noff the carrier" },
];
const W_SUPERHET: &[&str] = &[
    "f_tone = f_station + f_filter",
    "f_tone = 1000 kHz + 455 kHz = 1455 kHz",
    "image = 1000 + 2 × 455 = 1910 kHz",
];
const F_RESONANCE: Formula = Formula {
    name: "Where a coil and a capacitor ring",
    pieces: &["f", " = ", "{1|2π √(L C)}"],
    points: &[],
    with: &["220 µH and 320 pF: f = 600 kHz"],
};
// The lessons that design something: a need, the idea, the sums, the parts that are sold,
// the check, and the circuit measured.
const K_DESIGN_STEPS: &[Kind] = &[
    Kind { glyph: Glyph::Text("1"), name: "The need", says: "what it must do,\nin numbers" },
    Kind { glyph: Glyph::Text("2"), name: "The idea", says: "the circuit that can\ndo it, as blocks" },
    Kind { glyph: Glyph::Text("3"), name: "The sums", says: "each part worked out\nby its formula" },
    Kind { glyph: Glyph::Text("4"), name: "Real parts", says: "the nearest value\nthat is sold" },
    Kind { glyph: Glyph::Text("5"), name: "The check", says: "the worst case, the\nheat, and a test" },
];
const W_DESIGN_LED: &[&str] = &[
    "need: a green LED at 10 mA, from 12 V",
    "R = {12 V − 2.1 V|10 mA} = 990 Ω, so 1 kΩ",
    "I = {9.9 V|1 kΩ} = 9.9 mA, and P = 9.9 V × 9.9 mA = 98 mW",
    "worst case, 14.4 V: I = {14.4 V − 2.1 V|1 kΩ} = 12.3 mA",
];
const W_RADAR_HORIZON: &[&str] = &[
    "d = 4.12 × (√(h_1) + √(h_2)) km",
    "h_1 = 9 m,  h_2 = 4 m",
    "d = 4.12 × (3 + 2) = 20.6 km",
];
const W_RADAR_WAVE: &[&str] = &["f = 9410 MHz", "λ = {300|9410} = 0.0319 m = 3.19 cm"];
const W_RADAR_BEAM: &[&str] = &[
    "θ ≈ 70 × {λ|D}",
    "D = 70 × {3.19 cm|1.9°} = 118 cm",
    "a bar of 1.2 m:  θ = 70 × {3.19 cm|120 cm} = 1.86°",
];
const W_RADAR_GAIN: &[&str] = &[
    "θ_v = 70 × {3.19 cm|10 cm} = 22°",
    "G ≈ {30 000|θ_h × θ_v} = {30 000|1.86 × 22} = 733",
    "10 log(733) = 28.7 dB",
];
const W_RADAR_RANGE: &[&str] = &[
    "R = {c × t|2}",
    "echo after 133 µs:  R = {300 000 km/s × 133 µs|2} = 20 km",
    "a pulse of 0.08 µs:  {300 000 km/s × 0.08 µs|2} = 12 m",
];
const K_SUPPLY_BLOCKS: &[Kind] = &[
    Kind { glyph: Glyph::DiodeBlack, name: "One way only", says: "a diode: AC becomes\nbumps of DC" },
    Kind { glyph: Glyph::CapElectrolytic, name: "Fill the gaps", says: "a capacitor holds on\nbetween two peaks" },
    Kind { glyph: Glyph::To220, name: "Hold it at 5 V", says: "a regulator turns what\nis too much into heat" },
];
const W_SUPPLY_CAP: &[&str] = &[
    "V_peak = 10 V − 0.7 V = 9.3 V",
    "I = 20 mA,  ripple allowed: 1 V",
    "C = {I|f × ΔV} = {20 mA|60 Hz × 1 V} = 333 µF",
    "use 470 µF:  ΔV = {20 mA|60 Hz × 470 µF} = 0.71 V",
];
const W_SUPPLY_REG: &[&str] = &[
    "lowest: 9.3 V − 0.71 V = 8.59 V",
    "the regulator needs 5 V + 2 V = 7 V: enough",
    "heat: (9 V − 5 V) × 20 mA = 80 mW",
];
const T_FILTER_NEED: Table = Table {
    title: "What the filter must do",
    heads: &["signal", "how fast", "must come out"],
    rows: &[&["the sensor", "under 10 Hz", "whole"], &["the whine of a motor", "1 kHz", "a tenth, or less"]],
};
const F_FILTER_CORNER: Formula = Formula {
    name: "The corner of an RC filter",
    pieces: &["f_c", " = ", "{1|2π × R × C}"],
    points: &[],
    with: &[],
};
const W_FILTER: &[&str] = &[
    "corner at 100 Hz:  R = 10 kΩ",
    "C = {1|2π × 100 Hz × 10 kΩ} = 159 nF, so 150 nF",
    "f_c = {1|2π × 10 kΩ × 150 nF} = 106 Hz",
    "at 1 kHz:  {1|√(1 + ({1000|106})^2)} = 0.105",
];
const T_AMP_NEED: Table = Table {
    title: "What the amplifier must do",
    heads: &["", "wanted"],
    rows: &[&["goes in", "0.5 V, up to 10 kHz"], &["comes out", "5 V, the same shape"], &["supply", "+12 V and −12 V"]],
};
const W_AMP: &[&str] = &[
    "Gain = {5 V|0.5 V} = 10",
    "R_1 = 10 kΩ:  R_2 = 10 × 10 kΩ = 100 kΩ",
    "bandwidth: {1 MHz|10} = 100 kHz",
    "slew rate: {0.5 V/µs|2π × 5 V} = 15.9 kHz",
];
const W_FLASH: &[&str] = &[
    "one turn a second:  each half 0.5 s",
    "t = 0.69 × R × C",
    "C = {0.5 s|0.69 × 47 kΩ} = 15.4 µF, so 15 µF",
    "t = 0.69 × 47 kΩ × 15 µF = 0.49 s",
];
const W_FLASH_CHECK: &[&str] = &[
    "I_LED = {9 V − 1.85 V − 0.2 V|470 Ω} = 14.8 mA",
    "I_B = {9 V − 0.7 V|47 kΩ} = 177 µA",
    "it needs a gain of {14.8 mA|177 µA} = 84",
];
const K_ALARM_BLOCKS: &[Kind] = &[
    Kind { glyph: Glyph::Sense, name: "The sensor", says: "a thermistor in a divider:\ntemperature becomes volts" },
    Kind { glyph: Glyph::Divide, name: "The reference", says: "a second divider: the\nvoltage that means 40 °C" },
    Kind { glyph: Glyph::Comparator, name: "The decision", says: "a comparator: above or\nbelow, nothing between" },
];
const W_ALARM: &[&str] = &[
    "x = 3950 × ({1|313.15} − {1|298.15}) = −0.635",
    "R_TH = 10 kΩ × exp(−0.635) = 5.3 kΩ",
    "V = 5 V × {5.3 kΩ|10 kΩ + 5.3 kΩ} = 1.73 V",
    "reference: 5 V × {10 kΩ|20 kΩ + 10 kΩ} = 1.67 V",
];
const W_GAUGE: &[&str] = &[
    "the most to measure: 15 V, as 5 V at the pin: a third",
    "R_2 = 10 kΩ,  R_1 = 2 × 10 kΩ = 20 kΩ",
    "full, 12.6 V:  {12.6 V|3} = 4.2 V,  reading {4.2 V|5 V} × 1023 = 859",
    "one step = {5 V|1023} × 3 = 14.7 mV of the battery",
];

// The figures of the lessons of 0.1.16: the things to design that end in a circuit of the
// Arcade Club, and the parts those circuits are made of.
const K_RELAY_TWO: &[Kind] = &[
    Kind { glyph: Glyph::NanoBoard, name: "What decides", says: "a board on 5 V: a pin\ngives 20 mA" },
    Kind { glyph: Glyph::Text("6 V"), name: "What works", says: "a lamp, a pump, a lock:\na supply of its own" },
    Kind { glyph: Glyph::Relay, name: "A relay between", says: "a coil here throws\na contact there" },
];

const W_RELAY_COIL: &[&str] = &[
    "the coil: I = {5 V|70 Ω} = 71 mA",
    "a pin gives 20 mA: {71 mA|20 mA} = 3.6 times too little",
    "through a transistor: I_B = {5 V − 0.7 V|1 kΩ} = 4.3 mA",
    "gain asked for: {71 mA|4.3 mA} = 17, and it has 200",
];

const K_RELAY_BOARD: &[Kind] = &[
    Kind { glyph: Glyph::To92, name: "A transistor", says: "the pin switches it,\nit switches the coil" },
    Kind { glyph: Glyph::Flyback, name: "A diode", says: "the way round for\nthe kick of the coil" },
    Kind { glyph: Glyph::Led, name: "A light", says: "lit for as long as\nthe coil is on" },
];

const W_RELAY_LOAD: &[&str] = &[
    "the lamp: 6 V × 0.3 A = 1.8 W",
    "the contact stands 10 A at 250 V AC",
    "from the 5 V pin: 71 mA + 3 mA for the light = 74 mA",
];

const K_FET_SWITCH: &[Kind] = &[
    Kind { glyph: Glyph::To220, name: "A MOSFET", says: "its gate takes a voltage,\nand no current" },
    Kind { glyph: Glyph::Text("V_GS"), name: "How far it opens", says: "the higher its gate,\nthe less it resists" },
    Kind { glyph: Glyph::Text("R_on"), name: "What it keeps", says: "current times its\nresistance, as heat" },
];

const T_FET_SHEET: Table = Table {
    title: "Two boards, on the 5 V of a pin",
    heads: &["", "IRF520", "D4184"],
    rows: &[&["made for a gate of", "10 V", "2.5 V and more"], &["on 5 V it is", "0.5 Ω, and passes 1 A", "0.006 Ω"], &["a lamp of 5 W", "keeps 0.2 V", "keeps 0.003 V"], &["a lamp of 21 W", "half open: it burns", "keeps 0.01 V"]],
};

const W_FET_HEAT: &[&str] = &[
    "the lamp: {5 W|12 V} = 0.42 A",
    "IRF520 on 5 V: 0.42 A × 0.5 Ω = 0.21 V, and 0.09 W",
    "a brake lamp: {21 W|12 V} = 1.75 A, more than it passes",
    "D4184: (1.75 A)^2 × 6 mΩ = 18 mW",
];

const K_STEP_WHY: &[Kind] = &[
    Kind { glyph: Glyph::Text("?"), name: "A plain motor", says: "runs while it has\ncurrent: how far?" },
    Kind { glyph: Glyph::Text("1 2 3"), name: "A stepper", says: "one step for every\nchange of its coils" },
    Kind { glyph: Glyph::Text("2038"), name: "Counting", says: "so many steps are\none turn of its shaft" },
];

const W_BLIND_STEPS: &[&str] = &[
    "one turn is 2038 steps: one step is {360°|2038} = 0.18°",
    "the rod turns 3.5 times: 3.5 × 2038 = 7133 steps",
    "half open: 0.5 × 7133 = 3566 steps",
];

const W_BLIND_COIL: &[&str] = &[
    "one coil: I = {5 V|50 Ω} = 100 mA, five times a pin",
    "behind the ULN2003: {5 V − 1 V|50 Ω} = 80 mA",
    "two coils on at a time: 2 × 80 mA = 160 mA",
];

const W_BLIND_PACE: &[&str] = &[
    "12 turns a minute: {12 × 2038|60} = 408 steps a second",
    "it starts at up to 650 steps a second",
    "3.5 turns at 12 a minute: {3.5|12} × 60 s = 17.5 s",
];

const T_ARM_FAULT: Table = Table {
    title: "Read the fault before you mend it",
    heads: &["what is seen", "what it means"],
    rows: &[&["the first line, again and again", "the program begins anew"], &["nobody presses reset", "then it is the supply"], &["it happens as the servo starts", "the servo pulls it down"]],
};

const W_ARM_SERVO: &[&str] = &[
    "the servo, standing still: R = {6 V|2.5 A} = 2.4 Ω",
    "on 5 V it asks for {5 V|2.4 Ω} = 2.1 A",
    "the regulator of the board gives 0.8 A, and no more",
    "they meet at 0.8 A × 2.4 Ω = 1.9 V, under the 2.7 V of the chip",
];

const W_ARM_CAP: &[&str] = &[
    "a capacitor gives what is missing: ΔV = {I × t|C}",
    "470 µF, 1.3 A too much, 2.3 V to lose",
    "t = {470 µF × 2.3 V|1.3 A} = 0.8 ms",
    "for a move of 0.2 s: C = {1.3 A × 0.2 s|2.3 V} = 0.11 F",
];

const K_ARM_CURE: &[Kind] = &[
    Kind { glyph: Glyph::CellAa, name: "Its own cells", says: "four AA cells give\namperes, and gladly" },
    Kind { glyph: Glyph::Text("GND"), name: "One ground", says: "both measure the\npulse against it" },
    Kind { glyph: Glyph::DiodeSchottky, name: "A diode between", says: "nothing of the cells\ngets into the board" },
];

const W_DRONE_LIFT: &[&str] = &[
    "the drone weighs 1200 g: {1200 g|4} = 300 g to each propeller",
    "to climb and to turn: twice that, 600 g at full throttle",
    "300 g is 0.3 × 9.81 = 2.94 N",
];

const W_DRONE_PROP: &[&str] = &[
    "thrust = C_T × ρ × n^2 × D^4",
    "a 10 × 4.5 propeller: 67 turns a second for 2.94 N",
    "that is 4030 turns a minute",
    "and it takes 20 W at its shaft",
];

const W_DRONE_MOTOR: &[&str] = &[
    "1000 kV: 1000 turns a minute for each volt",
    "4030 turns a minute generate 4.03 V",
    "the winding and the wires lose 5.4 A × 0.19 Ω = 1.0 V",
    "it is given {5.05 V|11.0 V} = 46 % of the battery",
];

const W_DRONE_BATTERY: &[&str] = &[
    "from the battery: 0.46 × 5.4 A = 2.5 A for each motor",
    "four of them: 4 × 2.5 A + 0.3 A = 10.3 A",
    "{0.8 × 2.2 Ah|10.3 A} = 0.17 h, which is 10 minutes",
];

const K_LINK_PARTS: &[Kind] = &[
    Kind { glyph: Glyph::NanoBoard, name: "A board", says: "reads the knob, and\ntells the radio" },
    Kind { glyph: Glyph::RadioModule, name: "A radio chip", says: "makes the waves:\nnRF24L01+, 2.4 GHz" },
    Kind { glyph: Glyph::Text("SPI"), name: "Four wires", says: "a clock, two for data,\none picks the chip" },
];

const W_LINK_PACKET: &[&str] = &[
    "an address of 5 bytes, and 9 bytes of ours",
    "bits = 8 + 5 × 8 + 9 + 9 × 8 + 8 = 137",
    "at 1 Mbit/s: 137 µs in the air",
    "no answer: sent again, up to 15 times",
];

const W_LINK_BUDGET: &[&str] = &[
    "the first metre takes 40.3 dB",
    "30 m near the ground: 40.3 dB + 27 × log 30 = 80.2 dB",
    "arrives: 0 dBm − 80.2 dB = −80.2 dBm",
    "it reads down to −85 dBm: 4.8 dB to spare",
];

const W_LINK_REACH: &[&str] = &[
    "all 85 dB spent: log d = {85 − 40.3|27} = 1.66",
    "d = 45 m at 1 Mbit/s",
    "at 250 kbit/s it reads to −94 dBm: 97 m",
];

const W_TANK_NOISE: &[&str] = &[
    "noise: −174 dBm + 10 log 125 000 + 6 dB = −117 dBm",
    "SF 7 reads 7.5 dB under it: −124.5 dBm",
    "SF 12 reads 20 dB under it: −137 dBm",
];

const W_TANK_PATH: &[&str] = &[
    "the first metre at 433 MHz takes 25.2 dB",
    "3 km over a field: 25.2 dB + 27 × log 3000 = 119.1 dB",
    "arrives: 17 dBm − 119.1 dB = −102.1 dBm",
    "to spare at SF 7: −102.1 − (−124.5) = 22.4 dB",
];

const W_TANK_COST: &[&str] = &[
    "a symbol lasts {2^SF|125 kHz}: 1.02 ms at 7, 32.8 ms at 12",
    "ten bytes: 41 ms at SF 7, 991 ms at SF 12",
    "the radio takes 87 mA for all of that time",
];

const K_PAGE_PARTS: &[Kind] = &[
    Kind { glyph: Glyph::Text("Wi-Fi"), name: "Join the network", says: "the router gives\nthe board an address" },
    Kind { glyph: Glyph::Text(":80"), name: "Wait at a door", says: "a server listens until\nsomebody asks" },
    Kind { glyph: Glyph::Text("GET"), name: "Answer in text", says: "what is asked and what\nis sent is plain text" },
];

const T_PAGE_ASK: Table = Table {
    title: "One press of a button on the page",
    heads: &["who", "says"],
    rows: &[&["the phone", "GET /on HTTP/1.1"], &["the board", "303: go back to the page"], &["the phone", "GET / HTTP/1.1"], &["the board", "200 OK, and the page"]],
};

const W_PAGE_PIN: &[&str] = &[
    "a pin of this board is at 3.3 V, not 5 V",
    "the LED keeps 1.9 V: I = {3.3 V − 1.9 V|220 Ω} = 6.4 mA",
];

const W_PAGE_REACH: &[&str] = &[
    "20 m through a house: 40.2 dB + 35 × log 20 = 85.7 dB",
    "arrives: 20 dBm − 85.7 dB = −65.7 dBm",
    "it reads to −75 dBm at full speed: 9.3 dB to spare",
];

const W_BROKER_PAIRS: &[&str] = &[
    "each to each: pairs = {n × (n − 1)|2}",
    "10 devices: {10 × 9|2} = 45 pairs",
    "through a broker: 10 links, and one address to know",
];

const T_BROKER_TOPICS: Table = Table {
    title: "Who says what, and where",
    heads: &["topic", "who publishes", "who subscribes"],
    rows: &[&["kislap/lamp/set", "the switch", "the lamp"], &["kislap/lamp/state", "the lamp", "the switch"], &["kislap/lamp/online", "the lamp, or the broker for it", "whoever cares"]],
};

const W_BROKER_COST: &[&str] = &[
    "toggle on kislap/lamp/set: 2 + 2 + 15 + 6 = 25 bytes",
    "kept: the last state, for whoever comes late",
    "the last will: published when the lamp drops off",
];

const W_CLOCK_DRIFT: &[&str] = &[
    "a crystal is good to 20 parts in a million",
    "a day: 86 400 s × {20|1 000 000} = 1.7 s",
    "a month: 30 × 1.7 s = 51 s",
];

const W_CLOCK_ASK: &[&str] = &[
    "asked at 0 ms, answered at 60 ms",
    "the answer is taken to be {60 ms|2} = 30 ms old",
    "Manila: 8 × 3600 s = 28 800 s ahead of Greenwich",
];

const K_CLOCK_BUS: &[Kind] = &[
    Kind { glyph: Glyph::Text("SCL"), name: "A clock wire", says: "says when to look\nat the data" },
    Kind { glyph: Glyph::Text("SDA"), name: "A data wire", says: "one bit at every\ntick of the clock" },
    Kind { glyph: Glyph::OledModule, name: "An address", says: "the display answers\nto 0x3C, and no other" },
];

const W_CLOCK_SCREEN: &[&str] = &[
    "128 × 64 = 8192 points, one bit each",
    "{8192|8} = 1024 bytes for a picture",
    "at 400 kHz: {1024 × 9|400 000} s = 23 ms a picture",
];

const W_MAINS_WHY: &[&str] = &[
    "the lamp: {40 W|220 V} = 0.18 A, and {(220 V)^2|40 W} = 1210 Ω",
    "at half its voltage: {(110 V)^2|1210 Ω} = 10 W in the lamp",
    "and the resistor burns the same 10 W, all the time",
];

const K_MAINS_PARTS: &[Kind] = &[
    Kind { glyph: Glyph::To220, name: "A TRIAC", says: "a pulse closes it, till\nthe half wave ends" },
    Kind { glyph: Glyph::CapFilm, name: "A capacitor", says: "fills through the knob\nin every half wave" },
    Kind { glyph: Glyph::Text("32 V"), name: "A DIAC", says: "gives way at 32 V,\nand fires the gate" },
];

const W_MAINS_SHARE: &[&str] = &[
    "a half wave: {1|2 × 60 Hz} = 8.33 ms",
    "closed at 90°, 4.17 ms in: half the power, 20 W",
    "closed at 135°, 6.25 ms in: 9 %, 3.6 W",
];

const W_MAINS_KNOB: &[&str] = &[
    "knob at nothing: 4.7 kΩ × 100 nF = 0.47 ms",
    "knob all in: 254.7 kΩ × 100 nF = 25 ms",
    "R1 at the peak: {311 V|4.7 kΩ} = 66 mA at the most",
];

const W_ROBOT_NEED: &[&str] = &[
    "the motor: 0.16 A running free, 1.5 A held still",
    "a pin gives 0.02 A: {0.16 A|0.02 A} = 8 times too little",
];

const K_ROBOT_BRIDGE: &[Kind] = &[
    Kind { glyph: Glyph::Text("IN1"), name: "One way", says: "two switches, crosswise:\nthe motor turns" },
    Kind { glyph: Glyph::Text("IN2"), name: "The other way", says: "the other two:\nit turns back" },
    Kind { glyph: Glyph::Text("ENA"), name: "How fast", says: "on for a share\nof the time" },
];

const W_ROBOT_KEEP: &[&str] = &[
    "the L298N keeps 1.5 V: 7.4 V − 1.5 V = 5.9 V for the motor",
    "heat: 2 × 1.5 V × 0.16 A = 0.48 W for the two motors",
];

const W_ROBOT_SPEED: &[&str] = &[
    "a wheel of 65 mm: π × 65 mm = 204 mm a turn",
    "at 194 turns a minute: {194|60} × 0.204 m = 0.66 m/s",
    "the cells: {2000 mAh|360 mA} = 5.6 h of driving",
];

const K_TILT_AXES: &[Kind] = &[
    Kind { glyph: Glyph::Text("Z"), name: "Lying flat", says: "all of the pull of the\nearth is along Z" },
    Kind { glyph: Glyph::Text("X"), name: "Tilted", says: "part of it moves\nto X or to Y" },
    Kind { glyph: Glyph::Text("g"), name: "At rest", says: "the three together\nare always one g" },
];

const W_TILT_COUNTS: &[&str] = &[
    "16 bits with a sign: 2^15 = 32 768 counts for 2 g",
    "one g: {32 768|2} = 16 384 counts",
    "8192 counts are {8192|16 384} = 0.5 g",
];

const T_TILT_ASK: Table = Table {
    title: "Asked over two wires",
    heads: &["the board says", "the sensor answers"],
    rows: &[&["its address: 0x68", "here"], &["the register: 0x3B", "six bytes: X, Y and Z"], &["upper × 256 + lower", "counts, with a sign"]],
};

const W_TILT_ANGLE: &[&str] = &[
    "tilt = arccos {z|√(x^2 + y^2 + z^2)}",
    "x 0.5 g, y 0 g, z 0.87 g: the pull is 1.0 g long",
    "the angle whose cosine is 0.87 is 30°",
];

const K_COUNT_PARTS: &[Kind] = &[
    Kind { glyph: Glyph::IrLed, name: "A light nobody sees", says: "an infrared LED\nshines ahead" },
    Kind { glyph: Glyph::IrEye, name: "An eye for it", says: "passes a current when\nlight comes back" },
    Kind { glyph: Glyph::NanoBoard, name: "A board", says: "counts each time\nsomebody comes" },
];

const W_COUNT_SUMS: &[&str] = &[
    "the LED: I = {5 V − 1.2 V|220 Ω} = 17 mA",
    "nothing there: 5 V − 0 mA × 10 kΩ = 5 V",
    "a hand near: 5 V − 0.4 mA × 10 kΩ = 1 V",
];

const W_COUNT_EDGE: &[&str] = &[
    "it looks every 20 ms: {1 s|20 ms} = 50 times a second",
    "in the beam for 0.5 s: seen {0.5 s|20 ms} = 25 times",
    "counted once: at the moment nobody becomes somebody",
];

const W_SINE_SHARE: &[&str] = &[
    "a pin is at 0 V or at 3.3 V, and nothing between",
    "on half the time: 0.5 × 3.3 V = 1.65 V on average",
    "in 1024 steps: {3.3 V|1024} = 3.2 mV a step",
];

const W_SINE_RC: &[&str] = &[
    "R1 × C1 = 1 kΩ × 2.2 µF = 2.2 ms",
    "their corner: {1|2π × 2.2 ms} = 72 Hz",
    "ripple left: {3.3 V × 50 µs|4 × 2.2 ms} = 19 mV",
];

const W_SINE_LIMIT: &[&str] = &[
    "at 5 Hz: {1|√(1 + ({5|72})^2)} = 0.998",
    "at 50 Hz: {1|√(1 + ({50|72})^2)} = 0.82",
    "at 100 Hz: {1|√(1 + ({100|72})^2)} = 0.58",
];

const K_REG_LEGS: &[Kind] = &[
    Kind { glyph: Glyph::To220, name: "7805", says: "three legs: in,\nground and out" },
    Kind { glyph: Glyph::Text("5 V"), name: "What it holds", says: "its output, whatever\ngoes in" },
    Kind { glyph: Glyph::Text("2 V"), name: "What it needs", says: "its input 2 V above\nits output" },
    Kind { glyph: Glyph::Text("W"), name: "What it costs", says: "the difference,\nas heat" },
];

const W_REG_HEAT: &[&str] = &[
    "it drops 12 V − 5 V = 7 V",
    "at 13 mA: 7 V × 13 mA = 91 mW, which is nothing",
    "at 0.5 A: 7 V × 0.5 A = 3.5 W",
    "a bare case: 3.5 W × 65 °C/W = 228 °C above the room",
];

const T_REG_PICK: Table = Table {
    title: "Three regulators for 5 V",
    heads: &["", "needs above 5 V", "gives"],
    rows: &[&["7805", "2 V", "1 A, with a heat sink"], &["78L05", "1.7 V", "0.1 A"], &["LM2940-5.0", "0.5 V", "1 A, from a low battery"]],
};

const K_555_IN: &[Kind] = &[
    Kind { glyph: Glyph::Dip8, name: "NE555", says: "eight legs, and\nthree parts inside" },
    Kind { glyph: Glyph::Comparator, name: "Two comparators", says: "at one third and two\nthirds of the supply" },
    Kind { glyph: Glyph::Text("S R"), name: "A latch", says: "remembers which of\nthe two spoke last" },
    Kind { glyph: Glyph::To92, name: "A switch", says: "empties the capacitor\nwhen the latch says" },
];

const W_555_TIME: &[&str] = &[
    "high: 0.69 × (R1 + R2) × C1 = 0.69 × 78 kΩ × 10 µF = 0.54 s",
    "low: 0.69 × R2 × C1 = 0.69 × 68 kΩ × 10 µF = 0.47 s",
    "one blink: 0.54 s + 0.47 s = 1.01 s",
    "f = {1.44|(10 kΩ + 2 × 68 kΩ) × 10 µF} = 0.99 Hz",
];

const W_555_TONE: &[&str] = &[
    "C1 = 100 nF: {1.44|(10 kΩ + 2 × 68 kΩ) × 100 nF} = 99 Hz",
    "the LED: {9 V − 1.5 V − 1.9 V|470 Ω} = 12 mA",
];

const K_RELAY_IN: &[Kind] = &[
    Kind { glyph: Glyph::Relay, name: "A coil", says: "current through it\nmakes a magnet" },
    Kind { glyph: Glyph::Text("COM"), name: "A contact", says: "the magnet pulls\nit across" },
    Kind { glyph: Glyph::Text("NO"), name: "Normally open", says: "joined to COM while\nthe coil is on" },
    Kind { glyph: Glyph::Text("NC"), name: "Normally closed", says: "joined to COM while\nthe coil is off" },
];

const W_RELAY_DRIVE: &[&str] = &[
    "the coil: {5 V|70 Ω} = 71 mA",
    "the base: {5 V − 0.7 V|1 kΩ} = 4.3 mA",
    "V = L × {ΔI|Δt}: cut off at once, hundreds of volts",
];

const T_ESP_VS: Table = Table {
    title: "Two boards for a first project",
    heads: &["", "Arduino Nano", "ESP32-C3"],
    rows: &[&["its pins are at", "5 V", "3.3 V"], &["its program may be", "32 kB", "4 MB"], &["its clock runs at", "16 MHz", "160 MHz"], &["its radio", "none", "Wi-Fi and Bluetooth"]],
};

const K_ESP_RULES: &[Kind] = &[
    Kind { glyph: Glyph::Text("3.3"), name: "Never 5 V on a pin", says: "3.6 V is the most\na pin stands" },
    Kind { glyph: Glyph::Text("mA"), name: "It is hungry", says: "80 mA with its radio,\n350 mA in bursts" },
    Kind { glyph: Glyph::Text("GPIO"), name: "Pins by number", says: "GPIO 8 is its own\nlight, lit when LOW" },
];

const W_ESP_LED: &[&str] = &[
    "on this board: I = {3.3 V − 1.9 V|220 Ω} = 6.4 mA",
    "on an Arduino: I = {5 V − 1.9 V|220 Ω} = 14 mA",
];

// The lessons of 0.1.17: the parts of the club that had circuits and no lesson, what
// moves, boards that talk, a wire by its name, and modules to build. Every figure in them
// was read off the circuit they begin with.
const K_CMP: &[Kind] = &[
    Kind { glyph: Glyph::Comparator, name: "A comparator", says: "two inputs, and one\nanswer: which is higher" },
    Kind { glyph: Glyph::Text("+ −"), name: "Plus and minus", says: "plus above minus:\nit lets its output go" },
    Kind { glyph: Glyph::PullUp, name: "Open collector", says: "it can only pull down:\na resistor pulls up" },
    Kind { glyph: Glyph::Text("2 mV"), name: "How fine", says: "two thousandths of a\nvolt send it over" },
];

const T_CMP_VS: Table = Table {
    title: "Two chips that look the same in a drawing",
    heads: &["", "LM393, a comparator", "LM358, an op-amp"],
    rows: &[&["it is made to", "decide", "amplify"], &["its output", "a switch to ground", "pushes up and down"], &["to go over", "1.3 µs", "about 20 µs"]],
};

const W_CMP_LED: &[&str] = &[
    "LED lit: the output at 0.13 V, the LED keeps 1.96 V",
    "R_2 has 5 V − 1.96 V − 0.13 V = 2.91 V",
    "I = {2.91 V|330 Ω} = 8.8 mA",
];

const W_THR_DIV: &[&str] = &[
    "bright, 300 lux: the sensor is 925 Ω",
    "V_+ = 5 V × {10 kΩ|10 kΩ + 925 Ω} = 4.58 V",
    "the line, V_+ = V_−: 10 kΩ × {5 V − 2.5 V|2.5 V} = 10 kΩ",
    "this sensor is 10 kΩ at 10 lux",
];

const W_THR_KNOB: &[&str] = &[
    "the knob at a tenth: V_− = 5 V × 0.9 = 4.5 V",
    "sensor = 10 kΩ × {5 V − 4.5 V|4.5 V} = 1.11 kΩ",
    "this sensor is 1.11 kΩ at about 230 lux",
];

const K_RECT_BRIDGE: &[Kind] = &[
    Kind { glyph: Glyph::DiodeBlack, name: "Four diodes", says: "in a ring, in one\ncase with four legs" },
    Kind { glyph: Glyph::Text("~ ~"), name: "Two legs in", says: "the wave, whichever\nway round it is" },
    Kind { glyph: Glyph::Text("+ −"), name: "Two legs out", says: "always the same\nway round" },
    Kind { glyph: Glyph::Text("1.6 V"), name: "What it costs", says: "two diodes are in\nthe way at any time" },
];

const W_BRIDGE_PEAK: &[&str] = &[
    "the transformer gives 13.8 V with nothing drawn",
    "its peak: 13.8 V × 1.414 = 19.5 V",
    "less two diodes: 19.5 V − 1.6 V = 17.9 V on C1",
];

const T_BRIDGE_PICK: Table = Table {
    title: "Four bridges that are sold",
    heads: &["", "carries", "stands backwards"],
    rows: &[&["DB107", "1 A", "1000 V"], &["W10M", "1.5 A", "1000 V"], &["KBP307", "3 A", "1000 V"], &["GBU808", "8 A", "800 V"]],
};

const K_TRAFO: &[Kind] = &[
    Kind { glyph: Glyph::CoilToroid, name: "Two windings", says: "on one core of iron,\nand no wire between" },
    Kind { glyph: Glyph::Text("N"), name: "The turns", says: "the voltages are as\nthe numbers of turns" },
    Kind { glyph: Glyph::Text("VA"), name: "What passes", says: "volts times amperes:\nthe same on both sides" },
    Kind { glyph: Glyph::Guard, name: "Apart", says: "the far side does not\ntouch the mains" },
];

const W_TRAFO: &[&str] = &[
    "with nothing drawn: 220 V in, 13.8 V out",
    "its turns: {220 V|13.8 V} = 15.9 to one",
    "the bridge takes 265 mA: {265 mA|15.9} = 16.7 mA from the mains",
    "and 16.3 mA magnetise the iron, load or no load",
];

const W_SUPPLY_RIPPLE: &[&str] = &[
    "C1 is filled 120 times a second, and empties in between",
    "it sags by {I|2 f C} = {125 mA|120 Hz × 1000 µF} = 1.04 V",
    "the regulator needs 12 V + 2 V = 14 V",
    "C1 holds 16.4 V on average: enough",
];

const W_SUPPLY_HEAT: &[&str] = &[
    "what goes in: 16.4 V × 125 mA = 2.05 W",
    "what comes out: 12 V × 120 mA = 1.44 W",
    "what stays in the regulator: 2.05 W − 1.44 W = 0.61 W",
];

const K_FUSE: &[Kind] = &[
    Kind { glyph: Glyph::Text("1 A"), name: "Its current", says: "what it carries for\nas long as you like" },
    Kind { glyph: Glyph::Text("F"), name: "Fast", says: "gives way at once:\nfor electronics" },
    Kind { glyph: Glyph::Text("T"), name: "Slow", says: "lets a short rush pass:\nlamps, motors, coils" },
    Kind { glyph: Glyph::Text("250 V"), name: "Its voltage", says: "what it can break\nwithout a spark" },
];

const W_FUSE: &[&str] = &[
    "LA1: {5 W|12 V} = 0.42 A",
    "LA2: {21 W|12 V} = 1.75 A",
    "both: 0.42 A + 1.75 A = 2.17 A",
    "the next fuse above that: 5 A, if the wires carry 5 A",
];

const K_JFET: &[Kind] = &[
    Kind { glyph: Glyph::To92, name: "2N5457", says: "three legs: drain,\ngate and source" },
    Kind { glyph: Glyph::Text("on"), name: "On by itself", says: "with its gate at its\nsource, it conducts" },
    Kind { glyph: Glyph::Text("−V"), name: "Closed by volts", says: "the gate, taken below\nthe source, shuts it" },
    Kind { glyph: Glyph::Text("0 A"), name: "Nothing in", says: "no current flows\ninto its gate" },
];

const W_JFET: &[&str] = &[
    "gate at the source: I = 3.17 mA",
    "gate 0.75 V below, half way: 3.17 mA × 0.5^2 = 0.79 mA",
    "gate 1.2 V below: 3.17 mA × 0.2^2 = 0.13 mA",
    "gate 1.5 V below: nothing",
];

const K_SCR: &[Kind] = &[
    Kind { glyph: Glyph::To220, name: "A thyristor", says: "anode, cathode,\nand a gate" },
    Kind { glyph: Glyph::Text("G"), name: "A touch starts it", says: "a few milliamperes\ninto the gate" },
    Kind { glyph: Glyph::Text("I"), name: "It holds itself", says: "for as long as\ncurrent flows" },
    Kind { glyph: Glyph::Text("0"), name: "What stops it", says: "its current falling\nto nothing" },
];

const W_SCR: &[&str] = &[
    "the gate: {12 V − 1.3 V|1 kΩ} = 10.7 mA. It needs 0.2 mA",
    "the lamp: 0.4 A. A few milliamperes hold it on",
    "across it while on: 1.1 V × 0.4 A = 0.44 W",
];

const T_MOTOR_FIGS: Table = Table {
    title: "The yellow gear motor, as its makers list it",
    heads: &["", "figure", "what it means"],
    rows: &[
        &["voltage", "6 V", "the others are at this"],
        &["free speed", "200 turns a minute", "nothing on the shaft"],
        &["free current", "0.16 A", "its own friction"],
        &["stall current", "1.5 A", "held still, the most"],
        &["stall torque", "0.8 kg cm", "held still, its push"],
    ],
};

const W_MOTOR: &[&str] = &[
    "its winding: {6 V|1.5 A} = 4 Ω",
    "a quarter of the stall: 0.16 A + {1.5 A − 0.16 A|4} = 0.5 A",
    "held still on a stiff supply: 6 V × 1.5 A = 9 W, all of it heat",
];

const T_MOTOR_DUTY: Table = Table {
    title: "The same motor, switched 500 times a second",
    heads: &["on for", "it turns at", "it takes"],
    rows: &[&["20 %", "29 %", "115 mA"], &["40 %", "64 %", "137 mA"], &["60 %", "80 %", "147 mA"], &["80 %", "88 %", "153 mA"], &["all the time", "94 %", "157 mA"]],
};

const W_PWM_GATE: &[&str] = &[
    "R_1: the gate is filled with {5 V|100 Ω} = 50 mA at the most",
    "R_2: 10 kΩ hold the gate at 0 V while nothing drives it",
];

const W_KNOB_SERVO: &[&str] = &[
    "the knob at a quarter: 1.25 V on A0",
    "the board reads {1.25 V|5 V} × 1023 = 255",
    "map: {255|1023} × 180 = 44.9",
    "the board keeps the whole degrees: 44°",
    "the pulse: 544 µs + 44 × 10.3 µs = 997 µs",
];

const T_WS_VS: Table = Table {
    title: "A page that asks, and a line that stays open",
    heads: &["", "a page (HTTP)", "a WebSocket"],
    rows: &[
        &["who speaks", "the browser asks", "either side, any time"],
        &["the line", "closed after the answer", "stays open"],
        &["a new reading", "a whole request", "seven letters"],
        &["made for", "a page, a button", "a dial that moves"],
    ],
};

const W_WS_KNOB: &[&str] = &[
    "the knob: 10 kΩ under R_2 = 3.3 kΩ, on 3.3 V",
    "its top: 3.3 V × {10 kΩ|10 kΩ + 3.3 kΩ} = 2.48 V",
    "the pin measures up to 2.5 V: the whole turn fits",
];

const K_WIFI_BOARDS: &[Kind] = &[
    Kind { glyph: Glyph::RadioModule, name: "The router", says: "every board talks\nthrough it" },
    Kind { glyph: Glyph::Text("IP"), name: "An address", says: "the router gives each\nboard a number" },
    Kind { glyph: Glyph::Text("abc"), name: "A name", says: "light.local finds it,\nwhatever its number" },
    Kind { glyph: Glyph::Text("GET"), name: "One asks", says: "the other waits, and\nanswers when asked" },
];

const K_NOW: &[Kind] = &[
    Kind { glyph: Glyph::Text("MAC"), name: "Its own address", says: "six bytes, given\nat the factory" },
    Kind { glyph: Glyph::Text("250"), name: "A frame", says: "up to 250 bytes, to\none board or to all" },
    Kind { glyph: Glyph::Text("ok?"), name: "Delivered or not", says: "the sender is told,\nframe by frame" },
    Kind { glyph: Glyph::Text("ms"), name: "At once", says: "nothing to join: a few\nthousandths of a second" },
];

const K_LABEL: &[Kind] = &[
    Kind { glyph: Glyph::Text("SCK"), name: "A label", says: "a name, set on\nthe end of a wire" },
    Kind { glyph: Glyph::Text("= ="), name: "The same name", says: "the same wire, however\nfar apart" },
    Kind { glyph: Glyph::Text("1 2"), name: "Another name", says: "another wire: SCK1\nis not SCK2" },
    Kind { glyph: Glyph::Text("3V3"), name: "Supplies too", says: "3V3 and GND are names\nlike any other" },
];

const T_SPI: Table = Table {
    title: "The four wires",
    heads: &["wire", "who drives it", "what it carries"],
    rows: &[
        &["SCK", "the board", "the tick: one a bit"],
        &["MOSI", "the board", "bits to the chip"],
        &["MISO", "the chip", "bits back to the board"],
        &["CSN", "the board", "low: this chip is meant"],
    ],
};

const W_SPI: &[&str] = &[
    "one byte: 8 ticks",
    "to read a register: its number, and a byte back: 16 ticks",
    "at 4 MHz: {16|4 MHz} = 4 µs",
];

const T_LORA_REG: Table = Table {
    title: "Five registers of the chip in a Ra-02",
    heads: &["number", "holds", "here"],
    rows: &[
        &["6, 7 and 8", "the frequency", "433 MHz"],
        &["29", "bandwidth and coding", "125 kHz, 4 in 5"],
        &["30", "the spreading factor", "7 to 12"],
        &["0", "the bytes of a packet", "reading 0"],
        &["18", "what has happened", "sent, or received"],
    ],
};

const W_LORA_FRF: &[&str] = &[
    "one step of the frequency: {32 MHz|524288} = 61 Hz",
    "433 MHz: {433 MHz × 524288|32 MHz} = 7094272 steps",
    "as three bytes: 108, 64 and 0",
];

const W_LORA_AIR: &[&str] = &[
    "one symbol at 7: {128|125 kHz} = 1.024 ms",
    "one symbol at 12: {4096|125 kHz} = 32.8 ms",
];

const K_TOUCH: &[Kind] = &[
    Kind { glyph: Glyph::Sense, name: "Sense", says: "a finger across\ntwo bare pads" },
    Kind { glyph: Glyph::To92, name: "Decide", says: "two transistors, one\nbehind the other" },
    Kind { glyph: Glyph::Led, name: "Act", says: "a light, with\nits resistor" },
];

const W_TOUCH: &[&str] = &[
    "skin: about 1 MΩ. Through it: {9 V − 1.3 V|1 MΩ} = 7.7 µA",
    "the LED wants {9 V − 1.85 V − 0.8 V|470 Ω} = 13.5 mA",
    "the gain that is needed: {13.5 mA|7.7 µA} = 1753",
    "one transistor: 100 to 300. Two: 100 × 100 = 10000",
];

const K_WATER: &[Kind] = &[
    Kind { glyph: Glyph::Sense, name: "Sense", says: "two bare wires\nin the tank" },
    Kind { glyph: Glyph::To92, name: "Decide", says: "a transistor, held off\nby a resistor" },
    Kind { glyph: Glyph::BuzzerTht, name: "Act", says: "a buzzer that makes\nits own tone" },
];

const W_WATER: &[&str] = &[
    "the buzzer: {5.8 V|200 Ω} = 29 mA",
    "into the base, at a gain of 100: {29 mA|100} = 0.29 mA",
    "so the water may be up to {6 V − 0.75 V|0.29 mA} = 18 kΩ",
    "tap water, 10 kΩ: {5.25 V|10 kΩ} = 0.53 mA",
];

const K_BATT: &[Kind] = &[
    Kind { glyph: Glyph::CellAa, name: "A load", says: "a cell shows what it\nhas only under load" },
    Kind { glyph: Glyph::Divide, name: "A line", says: "1.2 V: under that,\nit is finished" },
    Kind { glyph: Glyph::Comparator, name: "A judge", says: "above the line,\nthe light is lit" },
];

const W_BATT: &[&str] = &[
    "the load: {1.5 V|22 Ω} = 68 mA, about what a toy takes",
    "the line: 9 V × {2 kΩ|13 kΩ + 2 kΩ} = 1.2 V",
    "the light: {9 V − 2 V|1 kΩ} = 7 mA",
];

const K_CONT: &[Kind] = &[
    Kind { glyph: Glyph::Text("Ω"), name: "A question", says: "is this joined:\nunder 50 ohms?" },
    Kind { glyph: Glyph::Divide, name: "Two dividers", says: "one with what is tested,\none that is the line" },
    Kind { glyph: Glyph::BuzzerTht, name: "An answer", says: "a sound: the eyes\nstay on the probes" },
];

const W_CONT: &[&str] = &[
    "what is tested, R_5: {R_5|1 kΩ + R_5} of the supply",
    "50 Ω there: {50 Ω|1 kΩ + 50 Ω} = {1|21} of the supply",
    "the line: {1 kΩ|20 kΩ + 1 kΩ} = {1|21} of the supply",
    "the most through what is tested: {6 V|1 kΩ} = 6 mA",
];

const K_FAN: &[Kind] = &[
    Kind { glyph: Glyph::Sense, name: "Sense", says: "a thermistor: warmer,\nand it conducts better" },
    Kind { glyph: Glyph::Comparator, name: "Decide", says: "warmer than the knob\nsays: yes or no" },
    Kind { glyph: Glyph::To220, name: "Act", says: "a MOSFET switches\nthe motor of the fan" },
];

const W_FAN: &[&str] = &[
    "at 25 °C: 10 kΩ. V_+ = {3 V × 3.3 kΩ|3.3 kΩ + 10 kΩ} = 0.74 V",
    "at 36 °C: 6.24 kΩ. V_+ = {3 V × 3.3 kΩ|3.3 kΩ + 6.24 kΩ} = 1.04 V",
    "the knob: V_− = 1.02 V, between the two",
    "the fan: 0.15 A running, 2.1 A for an instant as it starts",
];

const K_LINE: &[Kind] = &[
    Kind { glyph: Glyph::IrLed, name: "A light down", says: "an infrared LED\nshines at the floor" },
    Kind { glyph: Glyph::IrEye, name: "An eye beside it", says: "white sends much back,\nblack hardly any" },
    Kind { glyph: Glyph::Comparator, name: "A line between", says: "a knob says where\nwhite ends" },
    Kind { glyph: Glyph::Text("L R"), name: "Two of them", says: "one each side of the\nline steer a robot" },
];

const T_LINE_RULE: Table = Table {
    title: "Two sensors, and what the robot does",
    heads: &["left sees", "right sees", "the robot"],
    rows: &[&["floor", "floor", "goes straight on"], &["the line", "floor", "turns left"], &["floor", "the line", "turns right"], &["the line", "the line", "a crossing: it decides"]],
};

const K_STEST: &[Kind] = &[
    Kind { glyph: Glyph::Dip8, name: "A 555", says: "makes pulses, with no\nboard and no sketch" },
    Kind { glyph: Glyph::DiodeGlass, name: "A diode", says: "it fills one way and\nempties another" },
    Kind { glyph: Glyph::PotPanel, name: "A knob", says: "how long the pulse\nis: the angle" },
];

const W_STEST: &[&str] = &[
    "the pause, R_2: 0.693 × 270 kΩ × 100 nF = 18.7 ms",
    "the pulse, at half: 0.693 × 17.8 kΩ × 100 nF = 1.23 ms",
    "measured: 1.5 ms. The diode keeps 0.6 V and slows it",
    "from end to end of the knob: 0.58 ms to 2.4 ms",
];

const K_CLAP: &[Kind] = &[
    Kind { glyph: Glyph::Sense, name: "Hear", says: "a microphone, and the\nresistor that feeds it" },
    Kind { glyph: Glyph::To92, name: "Decide", says: "a transistor that lets go\nwhen it is loud enough" },
    Kind { glyph: Glyph::Led, name: "Remember", says: "a thyristor: once on,\nit stays on" },
];
const W_CLAP: &[&str] = &[
    "talking, 70 dB: 0.063 Pa. A clap, 110 dB: 6.3 Pa",
    "the microphone, 2.9 µA a pascal: 0.18 µA and 18 µA",
    "R2: {9 V − 0.65 V|1 MΩ} = 8.4 µA. Needed: {0.4 mA|200} = 2 µA",
    "more than 6 µA must be taken away: only the clap can",
    "the gate: {9 V − 0.7 V|22 kΩ + 10 kΩ} = 0.26 mA. It fires at 0.1 mA",
];
const K_INTERCOM: &[Kind] = &[
    Kind { glyph: Glyph::Sense, name: "Hear", says: "a microphone:\nhalf a millivolt" },
    Kind { glyph: Glyph::NonInverting, name: "Amplify", says: "an op-amp and two\nresistors: 821 times" },
    Kind { glyph: Glyph::Speaker, name: "Speak", says: "a small speaker\nin another room" },
];
const W_INTERCOM: &[&str] = &[
    "talking, 65 dB: 0.036 Pa of pressure",
    "6.3 mV a pascal across 2.2 kΩ. Across 4.7 kΩ: 0.45 mV",
    "the speaker wants a third of a volt: {0.36 V|0.45 mV} = 800",
    "gain = 1 + {R3|R2} = 1 + {820 kΩ|1 kΩ} = 821",
];
const K_TONE: &[Kind] = &[
    Kind { glyph: Glyph::CoilAxial, name: "Pick", says: "a coil and a capacitor\nring at one frequency" },
    Kind { glyph: Glyph::DiodeGlass, name: "Measure", says: "a diode and a capacitor:\nhow tall is the wave?" },
    Kind { glyph: Glyph::Comparator, name: "Decide", says: "tall enough: that\nis my tone" },
];

const W_TONE_PICK: &[&str] = &[
    "f = {1|2π √(L C)}: 100 mH and 220 nF ring at 1073 Hz",
    "at 1070 Hz: 2 V on the coil, 1.48 V behind the diode",
    "at 800 Hz: 0.15 V behind the diode",
    "the line: 9 V × {10 kΩ|110 kΩ + 10 kΩ} = 0.75 V",
];

pub const TOURS: &[Tour] = &[
    Tour {
        id: "screen",
        title: "A tour of the screen",
        gist: "What every part of the screen is for. Start with this one.",
        course: Course::Start,
        cover: (Figure::Screen, 1),
        start: Start::Example("led"),
        steps: &[
            step("Welcome to Kislap. I am Kisla, and I will show you round. Before we build anything, let us look at what is on the screen. If I go too fast for you, press Space, and I will wait. Or switch on wait for me, here in this bar.", "", ""),
            draw(Figure::Screen, 0, "The screen has five parts. The canvas in the middle. The parts on the left. The panel that explains, on the right. The oscilloscope below. And the bar across the top."),
            step("In the middle is the canvas. This is where a circuit is drawn, and where it runs.", "", "canvas"),
            step("This one is already running. The red glow is a lit LED, and the yellow dots are current, moving round the loop.", "", "part:LED1"),
            step("On the left are the parts: batteries, resistors, LEDs and many more. You click one, then click on the canvas to put it down.", "", "palette"),
            step("On the right is the panel that explains. Click any part, and it tells you what that part is doing, with the numbers and the formula.", "select R1", "panel"),
            step("At the bottom is the oscilloscope. It draws how a voltage changes with time, like a heart monitor for the circuit.", "", "scope"),
            step("At the top right are three views of the same circuit. Schematic is the drawing you see now.", "", "views"),
            step("3D shows it as real parts on a board.", "view 3d", "canvas"),
            step("And Thermal shows where the heat is.", "view thermal", "canvas"),
            step("The top bar has the menus. File saves your work. Examples opens circuits that already work. Practice gives you problems. Radio opens the radio bench. Watch has lessons like this one, and Apply has real things to design.", "view schematic", "top"),
            step("And the line at the very bottom always tells you what you can do next. When you are lost, read that line.", "", "status"),
        ],
    },
    Tour {
        id: "first",
        title: "Your first circuit",
        gist: "From an empty canvas to a lit LED: how Kislap is used.",
        course: Course::Start,
        cover: (Figure::Water, 1),
        start: Start::New,
        steps: &[
            step("This is Kislap. Let us build a circuit that lights an LED, starting from nothing.", "", "canvas"),
            draw(Figure::Water, 0, "Think of a circuit as water in a pipe. The battery is a pump: it pushes."),
            draw(Figure::Water, 1, "What it pushes round is the current. It only flows when the pipe is a closed loop. So we are going to build a loop."),
            step("The parts are on the left. Click one, then click on the canvas to put it down. First, a 9 V battery.", "pick 9 V battery; gclick -6 0", "palette"),
            step("Next, a resistor. It will keep the current small enough for the LED.", "pick Resistor; gclick 0 -4", "palette"),
            step("Then the LED itself. Pressing R turns a part before you put it down.", "pick LED; key R; gclick 6 0", "palette"),
            step("And a ground: the point every voltage is measured from. Every circuit needs one.", "pick Ground; gclick 0 4; key Escape", "palette"),
            step("Now the wires. Press W, and click from pin to pin: from the battery to the resistor.", "key W; gclick -6 -2; gclick -6 -4; gclick -2 -4", "canvas"),
            step("From the resistor to the LED.", "gclick 2 -4; gclick 6 -4; gclick 6 -2", "canvas"),
            step("And back to the battery through the ground, which closes the loop.", "gclick 6 2; gclick 6 4; gclick 0 4; gclick -6 2; gclick -6 4; gclick 0 4; key Escape", "canvas"),
            step("The moment the loop is closed, the circuit is live. The moving dots are the current, and the colour of a wire is its voltage.", "", "canvas"),
            step("Click a part to see what it is doing right now: its voltage, its current, and the formulas behind them.", "gclick 0 -4", "now"),
            step("Change a value and the circuit follows at once. With 330 Ω instead of 1 kΩ, three times the current flows, and the LED is brighter.", "set R1=330", "values+now"),
            step("The 3D view shows the same circuit as real parts on a board.", "view 3d", "views"),
            step("And the thermal view shows where the heat is.", "view thermal", "views"),
            step("That is all there is to it. Now it is your turn: change a part, add a switch, or open one of the examples.", "view schematic", ""),
        ],
    },
    Tour {
        id: "reading",
        title: "Reading a live circuit",
        gist: "What the colours, the moving dots, the panel and the scope are telling you.",
        course: Course::Start,
        cover: (Figure::Live, 0),
        start: Start::Example("led"),
        steps: &[
            step("A circuit in Kislap is alive. Let us learn to read it.", "", "canvas"),
            step("The colour of a wire is its voltage. Red is the highest: here, the 9 V at the top of the battery. Grey is 0 V, the ground.", "", "canvas"),
            step("The moving dots are current. They go from plus to minus, and the faster they move, the more current there is.", "", "canvas"),
            step("Click the switch, and the loop is broken. The dots stop, and the LED goes dark.", "gclick 4 -4", "canvas"),
            step("Click it again, and the current is back.", "gclick 4 -4", "canvas"),
            step("Click a part to read it. This is the resistor: about 7 V across it, and 15 mA through it.", "select R1", "now"),
            step("Under the numbers are the formulas, with this circuit's own values filled in.", "", "formulas"),
            step("To see a voltage change in time, press P and click a wire. That puts a probe on it, and the scope draws it.", "", "scope"),
            step("And when things happen too fast to see, slow time down with the box at the top.", "", "top"),
            step("Reading is half of electronics. The other half is changing something, and watching what follows. Try it now.", "", ""),
        ],
    },
    Tour {
        id: "signal",
        title: "Signals and the oscilloscope",
        gist: "Amplitude, period and frequency, and how to read them off the scope.",
        course: Course::Start,
        cover: (Figure::Signal, 3),
        start: Start::Example("rc"),
        steps: &[
            draw(Figure::Signal, 0, "A signal is a voltage that changes with time. An oscilloscope draws it: time runs from left to right, and voltage goes up and down."),
            draw(Figure::Signal, 1, "How high it goes is its amplitude. This one reaches 2 V above the middle, and 2 V below."),
            draw(Figure::Signal, 2, "How long one whole wave takes is its period. Here, one wave takes 1 millisecond."),
            draw(Figure::Signal, 3, "How many waves fit into one second is its frequency: one, divided by the period. That makes 1000 waves a second, or 1 kHz."),
            draw(Figure::Signal, 4, "Not every signal is a smooth wave. A square wave is fully on, then fully off. That is what digital signals look like."),
            step("Here is a real one. This generator makes the wave, and it travels along the wire.", "", "part:VG1"),
            step("The scope at the bottom draws it. Each channel has its own colour: yellow is channel 1, blue is channel 2.", "", "scope"),
            step("The squares are the ruler. The numbers under them say how much time, and how many volts, one square is worth.", "", "scope"),
            step("And beside the picture, Kislap says in words what each channel shows. To look at another wire, press P and click it.", "", "scope"),
        ],
    },
    Tour {
        id: "apply",
        title: "Apply it: real things to design",
        gist: "Real things to design, each solved a stage at a time, with the chapters of the three books it uses.",
        course: Course::Start,
        cover: (Figure::Drop, 2),
        start: Start::Example("led"),
        steps: &[
            step("A lesson teaches one idea at a time. An application puts many of them to work on one real thing. Press Apply, at the top.", "click @apply", "apply-page"),
            step("Here are real things to design: a supply, an amplifier, a light that knows when it is dark, a radio link. Each card says what is asked, and which of the three books it draws on.", "", "apply-page"),
            step("Open the first one: a 5 V supply from the wall.", "click @apply:supply", "apply-page"),
            step("On the left is what is asked, the way an engineer is asked it. Under it are the stages, in the order the work is done.", "", "apply-stages"),
            step("On the right is the stage that is open. First the idea. Then how it is solved, with the sums done for this very supply.", "", "apply-stage"),
            step("Below the sums is where the books teach it, by chapter and section. And below that is what to do in Kislap: a lesson to watch, a circuit to open, a problem to solve.", "", "apply-stage"),
            step("The three books lists every chapter and section of Boylestad, Frenzel and Tomasi, and marks what the applications put to use so far.", "click @apply-books", "apply-page"),
            step("Back to the applications. Tick a stage when you have done it, and go on to the next. When every stage is ticked, the thing is designed.", "click @apply-all", "apply-page"),
        ],
    },
    Tour {
        id: "showcase",
        title: "All of Kislap in five minutes",
        gist: "Everything that is in the application, one thing after another. Filmed, it is the presentation of Kislap.",
        course: Course::Start,
        cover: (Figure::Screen, 1),
        start: Start::Example("led"),
        steps: &[
            step("Hi! I am Kisla, and this is Kislap: a live circuit lab, made in the Philippines for students of electronics. Give me five minutes, and I will show you all of it.", "kisla wave with both arms middle; camera 1.14 @canvas 11; hold 1.0", ""),
            step("This is a circuit, and it is alive. The red glow is a lit LED. The yellow dots are the current, moving round the loop.", "kisla point left; title A circuit, alive; camera 1.5 part:LED1 1.8", "part:LED1"),
            step("Every part explains itself. Choose one, and the panel gives its voltage, its current and its heat, and the formulas with this circuit's own numbers in them.", "gclick 10 -4; kisla explain left; camera 1.4 @inspector 1.6", "now"),
            step("The same circuit as real parts on a board, in 3D. Turn it, and look at it from any side.", "camera off 0.9; kisla look at it in 3D right; view 3d; beat 1.0; drag 560 300 760 336; beat 0.4; drag 720 330 540 290", "canvas"),
            step("And this is what a thermal camera would see: where the heat is. Parts get hot in Kislap, and they fail the way real ones do.", "kisla take the temperature right; view thermal", "canvas"),
            step("Watch. I make this resistor far too small. The LED takes all the current it can get, and burns out.", "kisla worry right; beat 1.6; set R1=22; beat 1.4; kisla singed right; hold 2.2", "part:LED1"),
            step("There are twenty-seven circuits ready to run, from a first LED to an AM radio that you can tune.", "view schematic; kisla show Ohm's law right; title Twenty-seven circuits, forty-five parts; beat 1.5; click @examples; beat 1.5; scroll 300 420 -600", ""),
            step("Here two transistors take turns, and the oscilloscope draws what each of them does. Put a probe on any wire to see it.", "key Escape; wipe; example blinker; kisla watch the oscilloscope left; beat 2.2; camera 1.25 @scope 1.6", "scope"),
            step("To build your own, there are more than forty parts on the left: sources, resistors, capacitors, diodes, transistors, sensors, boards, chips and buzzers.", "camera off 0.9; kisla point right; beat 0.9; scroll 100 420 -420; beat 0.6; scroll 100 420 -520; beat 0.6; scroll 100 420 -520", "palette"),
            step("A part that does nothing tells you why. This buzzer is silent, and the panel says what it waits for.", "wipe; example bell; select BZ1; kisla think left; beat 1.0; camera 1.35 @inspector 1.5", "now"),
            step("Press the button, and it sounds.", "camera off 0.9; beat 1.0; kisla a buzzer sounds left; set SW1=1; beat 1.9; set SW1=0; hold 1.0", "part:BZ1"),
            step("Boards run real programs. This Arduino Nano runs the same code a real one would, and draws on its display, dot for dot.", "wipe; example voltmeter; title Boards and chips; select DS1; kisla a little screen says hello left; beat 2.4; camera 1.3 @inspector 1.6; beat 1.2; gscroll 5 10 -260", "panel"),
            step("And the program is yours to write. This window holds the sketch: ordinary Arduino code, built by the real Arduino compiler.", "camera off 0.9; select A1; click @write; kisla write a program right; beat 0.8; camera 1.2 @sketch 1.6", "sketch"),
            step("Chips are programmed as on a real bench: an ATtiny85 through an Arduino, and a PIC like this one in the lever socket of its seat.", "camera off 0.9; wipe; example pic; kisla hold a chip left; beat 2.4; select U1; click @socket; hold 1.4", "canvas"),
            step("The PICkit 3 writes the program into it. Then the chip goes back, and its lights begin to blink.", "select PG1; set PG1=power; click @program; beat 1.8; select U1; click @socket; kisla it works left; hold 3.2", "canvas"),
            step("Practice problems are worked out by hand first. The circuit stays dark until you give your answer.", "wipe; practice ohm-current; title Practice; kisla calculate left", "panel"),
            step("Twelve volts over 2.2 kΩ is 5.45 mA. I type it in, the circuit is switched on, and it agrees.", "click @answer; type 5.45 mA; key Enter; beat 1.0; kisla cheer left; hold 2.0", "panel"),
            step("Radio has a bench of its own: a radio, an antenna, and between them the Smith chart, which shows how well the two fit.", "wipe; view radio; bench lesson chip; title The radio bench; kisla listen to the radio right", "chart"),
            step("One press, and two small parts walk the dot to the middle of the chart. Matched: all of the power now reaches the antenna.", "click @match; beat 2.4; kisla it works right; hold 2.0", "chart"),
            step("You can also match it by your own hand. The chart shows which way each kind of part moves the dot.", "click @hand; kisla think right; beat 0.6; camera 1.25 @chart 1.6", "chart"),
            step("In 3D you see the board and its antenna, the waves that leave it, and where it sends most strongly.", "camera off 0.9; click @hand; bench view 3d; kisla hold up an antenna right; beat 1.4; drag 600 300 760 330; hold 2.4", "chart"),
            step("Need an antenna on your own board? Kislap works it out, draws it to scale, and writes a footprint that KiCad opens.", "bench view chart; antenna open; kisla solder right; beat 2.0; antenna kind meander; beat 2.0; antenna kind f; hold 2.2", "ant-drawing"),
            step("For all of it there are lessons: more than a hundred, with drawings, my voice, and the application itself doing the work.", "antenna close; wipe; example led; title Lessons, and things to design; beat 1.4; click @watch; kisla teach from the book right; beat 1.0; scroll 640 420 -700; beat 0.8; scroll 640 420 -900", ""),
            step("And when you know the ideas, apply them. Real things to design, a stage at a time, with the chapters of Boylestad, Frenzel and Tomasi that each one uses.", "click @apply; kisla show Ohm's law left; beat 2.2; click @apply:supply; beat 0.8; camera 1.18 @apply-stage 1.6", "apply-page"),
            step("And I am with you all the while, in my lab above the panel. I watch what you build, I cheer when it works, and I know which lesson fits what you are doing.", "camera off 0.8; wipe; example blinker; kisla watch you work left; beat 0.8; camera 1.7 @lab 1.6", "lab"),
            step("Kislap was created by Jan Clyde Talosig, of JIECEP at Cagayan State University, for the students who come after him.", "camera off 0.9; click 50 24; kisla proud right; beat 0.6; camera 1.2 @about 1.6; hold 2.4", ""),
            step("It is free. Build something, break something, and find out why. See you at the bench. Paalam!", "camera off 0.8; wipe; example led; kisla wave with both arms middle; hold 1.4", ""),
        ],
    },
    Tour {
        id: "ohm",
        title: "Voltage, current and resistance",
        gist: "Electricity as water in a pipe, and Ohm's law with real numbers.",
        course: Course::Basics,
        cover: (Figure::Ohm, 2),
        start: Start::Example("led"),
        steps: &[
            draw(Figure::Water, 0, "Electricity is easier to picture as water. Voltage is the push. A battery is a pump: it pushes."),
            draw(Figure::Water, 1, "Current is the flow: how much goes round each second. It only flows when the pipe is a closed loop."),
            draw(Figure::Water, 2, "Resistance is a narrow place in the pipe. A resistor holds the flow back."),
            draw(Figure::Water, 3, "Push twice as hard, and twice as much flows."),
            draw(Figure::Water, 4, "Make the pipe twice as narrow, and half as much flows."),
            draw(Figure::Ohm, 0, "That is all of Ohm's law. Current is voltage, divided by resistance."),
            draw(Figure::Ohm, 1, "With numbers: 9 V across 470 Ω."),
            draw(Figure::Ohm, 2, "9 divided by 470 is 0.019 amperes. That is 19 mA."),
            draw(Figure::Ohm, 3, "The same law can be turned round, to find the voltage, or the resistance."),
            step("Now see it in a real circuit. The panel on the right shows the law at work: the voltage across this resistor, and the current through it.", "select R1", "now"),
            step("Make the resistor smaller, 330 Ω, and the current goes up, just as the law says.", "set R1=330", "values+now"),
            step("Whenever you are unsure, come back to the picture: a push, a flow, and a narrow place.", "", ""),
        ],
    },
    Tour {
        id: "led",
        title: "Why an LED needs a resistor",
        gist: "Ohm's law at work: choosing the resistor, and what happens without it.",
        course: Course::Basics,
        cover: (Figure::Drop, 2),
        start: Start::Example("led"),
        steps: &[
            step("An LED is not like a lamp. Once it is on, it lets almost any current through, until it burns out.", "", "part:LED1"),
            step("So something else has to set the current. That is the job of this resistor.", "select R1", "part:R1"),
            draw(Figure::Drop, 0, "Follow the voltage. The battery gives 9 V."),
            draw(Figure::Drop, 1, "The LED keeps about 2 V of them. The other 7 V are left across the resistor."),
            draw(Figure::Drop, 2, "Ohm's law does the rest. 7 V across 470 Ω makes 15 mA."),
            step("That is exactly what the panel on the right reads.", "", "now"),
            step("Now make the resistor ten times smaller: 47 Ω. The current is ten times larger.", "set R1=47", "values+now"),
            step("The thermal view shows what that means. The LED is far hotter than it can stand.", "view thermal", "canvas"),
            step("And it burns out. On a real bench that is a dead part, and a smell you do not forget.", "", "canvas"),
            draw(Figure::Drop, 3, "So, to choose the resistor: take the supply voltage, subtract what the LED keeps, and divide by the current you want. Then take the next size up that is sold."),
            step("Try it yourself. Open Practice at the top, and work out the resistor for an LED before the circuit shows you.", "view schematic", "top"),
        ],
    },
    Tour {
        id: "divider",
        title: "The voltage divider",
        gist: "Two resistors that make a smaller voltage, and the knob that is one.",
        course: Course::Basics,
        cover: (Figure::Divider, 1),
        start: Start::Example("divider"),
        steps: &[
            draw(Figure::Divider, 0, "Often you need a smaller voltage than your battery gives. Two resistors in a row can make one."),
            draw(Figure::Divider, 1, "The voltage is shared between them. Here the lower one is twice as large, so it keeps twice as much: 6 of the 9 V."),
            draw(Figure::Divider, 2, "The rule: the output is the supply, times the lower resistor, over both together."),
            draw(Figure::Divider, 3, "Two resistors alike share it equally: exactly half."),
            step("A potentiometer is a divider you can turn. Its knob moves the point between the two resistors.", "", "canvas"),
            step("Turn it, and the voltmeter follows.", "gscroll 8 0 150", "canvas"),
            step("Turn it the other way, and the voltage rises again.", "gscroll 8 0 -300", "canvas"),
            step("This is how a volume knob works, and how a sensor's reading becomes a voltage that a microcontroller can measure.", "", ""),
        ],
    },
    Tour {
        id: "capacitor",
        title: "What a capacitor does",
        gist: "A tank that fills through a narrow pipe: charging, R times C, and a filter.",
        course: Course::Basics,
        cover: (Figure::Charge, 2),
        start: Start::Example("rc"),
        steps: &[
            draw(Figure::Charge, 0, "A capacitor stores charge, as a tank stores water. Fed through a resistor, a narrow pipe, it fills."),
            draw(Figure::Charge, 1, "Fast at first, then slower and slower as it gets full. This curve is its voltage."),
            draw(Figure::Charge, 2, "The time it takes is set by R times C. After that long, it is 63 % full."),
            draw(Figure::Charge, 3, "A bigger resistor or a bigger capacitor makes it slower."),
            step("In this circuit a signal goes through a resistor into a capacitor.", "", "canvas"),
            step("The yellow trace is the signal going in. The blue one is the capacitor: it cannot keep up, so it is smaller, and late.", "", "scope"),
            step("That makes a filter. Slow signals pass, fast ones are held back. It is in every audio circuit and behind every sensor.", "", ""),
        ],
    },
    Tour {
        id: "diode",
        title: "What a diode does",
        gist: "A one-way valve for current, and how it turns AC into DC.",
        course: Course::Basics,
        cover: (Figure::Valve, 0),
        start: Start::Example("rectifier"),
        steps: &[
            draw(Figure::Valve, 0, "A diode is a one-way valve. Current that pushes this way opens the flap, and passes."),
            draw(Figure::Valve, 1, "Current that pushes the other way presses it shut. Nothing passes."),
            draw(Figure::Valve, 2, "It does not open for free. It takes about 0.7 V of push, and a diode always keeps that much for itself."),
            draw(Figure::Valve, 3, "Feed it a current that goes to and fro, and only the halves going one way come out."),
            step("Here is that circuit. The generator pushes to and fro, and the diode lets one direction through.", "", "canvas"),
            step("The scope shows it. Yellow is what goes in. Blue is what gets through: only the upper halves.", "", "scope"),
            step("Now close the switch, and a capacitor joins in. It fills at every peak, and feeds the circuit in between.", "gclick 12 -2", "canvas"),
            step("The bumps have become almost steady DC. That is how every charger turns the AC of the wall socket into the DC your phone needs.", "", "scope"),
        ],
    },
    Tour {
        id: "transistor",
        title: "The transistor as a switch",
        gist: "A tap that a small current opens for a large one. And the MOSFET.",
        course: Course::Basics,
        cover: (Figure::Tap, 2),
        start: Start::Example("blinker"),
        steps: &[
            draw(Figure::Tap, 0, "A transistor is a tap in a pipe. With nothing coming in at the side, it is shut."),
            draw(Figure::Tap, 1, "A small current into the base opens it, and a large current flows from collector to emitter."),
            draw(Figure::Tap, 2, "About a hundred times as large. That number is the transistor's gain."),
            draw(Figure::Tap, 3, "So a weak signal can switch something strong: an LED, a motor, a relay."),
            draw(Figure::Tap, 4, "A MOSFET does the same job, but its tap is turned by voltage alone. Nothing flows into its gate, which is why it is used wherever power matters."),
            step("In this circuit two transistors switch each other on and off, and take turns lighting two LEDs.", "", "canvas"),
            step("Watch the dots. Each LED lights only while its own transistor is open.", "", "canvas"),
            step("Every microcontroller pin that drives something bigger than an LED does it through a transistor.", "", ""),
        ],
    },
    Tour {
        id: "opamp",
        title: "What an op-amp does",
        gist: "An amplifier as a lever: two resistors set how much.",
        course: Course::Basics,
        cover: (Figure::Lever, 2),
        start: Start::Example("opamp"),
        steps: &[
            draw(Figure::Lever, 0, "An op-amp with two resistors works like a lever. The pivot is held still, at 0 V."),
            draw(Figure::Lever, 1, "Push the short end a little, and the long end moves the other way, further. That is the output."),
            draw(Figure::Lever, 2, "How much further is set by the two resistors alone. The gain is the feedback resistor, over the input resistor."),
            draw(Figure::Lever, 3, "And it cannot go past its supply. Ask for more, and the top of the signal is cut flat."),
            step("Here is the real thing: an inverting amplifier.", "", "canvas"),
            step("The scope shows the signal going in, and coming out larger, and upside down.", "", "scope"),
            step("Make the feedback resistor half as large, 4.7 kΩ, and the output is half as large.", "set R2=4700", "scope"),
            step("Two resistors, and you decide how much it amplifies. Now change one yourself.", "", ""),
        ],
    },
    Tour {
        id: "inductor",
        title: "What an inductor does",
        gist: "A heavy wheel in the pipe: slow to start, slow to stop. And ringing.",
        course: Course::Basics,
        cover: (Figure::Wheel, 3),
        start: Start::Example("rlc"),
        steps: &[
            draw(Figure::Wheel, 0, "An inductor is a coil of wire. Picture it as a heavy wheel in the pipe: the water has to turn it to get past."),
            draw(Figure::Wheel, 1, "A heavy wheel is slow to start. When the push begins, the current builds up gradually."),
            draw(Figure::Wheel, 2, "And it is slow to stop. Take the push away, and the wheel keeps the current going for a moment. That is why switching a coil off can make a spark."),
            draw(Figure::Wheel, 3, "Put a coil together with a capacitor, and they pass energy to and fro, like a swing. They ring at one frequency of their own."),
            step("In this circuit a coil and a capacitor are kicked by a square wave: the yellow trace.", "", "canvas"),
            step("The blue trace is the capacitor. After every kick it swings above and below, and dies away. That is ringing.", "", "scope"),
            step("The resistor is the brake. Make it larger, 470 Ω, and the ringing is gone.", "set R1=470", "scope"),
            step("A coil and a capacitor that ring at one frequency are how a radio picks one station out of all the others.", "", ""),
        ],
    },
    Tour {
        id: "r-kinds",
        title: "Resistors: kinds, sizes and codes",
        gist: "Film, power, chip and trimmer, and how to read the value off each.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_R_KINDS), 3),
        start: Start::Example("led"),
        steps: &[
            draw(Figure::Kinds(K_R_KINDS), 0, "Resistors come in a few kinds. The everyday one is a small film resistor with coloured bands. It can take a quarter of a watt."),
            draw(Figure::Kinds(K_R_KINDS), 1, "When there is real heat to get rid of, 2 W or more, a power resistor is used. It is larger, so that it can shed the heat."),
            draw(Figure::Kinds(K_R_KINDS), 2, "On factory-made boards you find chip resistors, soldered flat onto the surface. They are tiny, and are named by their size."),
            draw(Figure::Kinds(K_R_KINDS), 3, "And a trimmer, or a potentiometer, is a resistor you can turn: for anything that has to be set by hand."),
            draw(Figure::Table(&T_R_CODE), 0, "The value is printed as a code. On a film resistor, the first two bands are digits, and the third says how many zeros follow. Yellow, violet, red is 4, 7, and two zeros: 4700 Ω."),
            draw(Figure::Table(&T_R_CODE), 1, "Brown, black, orange is 1, 0, and three zeros: 10 kΩ. The last band, gold, says the value is within 5 %."),
            draw(Figure::Table(&T_R_CODE), 3, "A chip resistor says the same thing in numbers. 4 7 2 is 4, 7, and two zeros: again 4.7 kΩ. And 1 0 3 is 10 kΩ."),
            step("In Kislap, click a resistor, and the panel shows its value and its power rating. Change either, and the circuit follows.", "select R1", "values"),
        ],
    },
    Tour {
        id: "r-pick",
        title: "Choosing a resistor: value, power, tolerance",
        gist: "The sizes that are sold, how much heat one can take, and how exact it must be.",
        course: Course::Parts,
        cover: (Figure::Formula(&F_R_POWER), 2),
        start: Start::Example("heat"),
        steps: &[
            draw(Figure::Kinds(K_R_PICK), 0, "Three things decide which resistor to buy. First, its value. You work it out with Ohm's law, then take the nearest size that is sold."),
            draw(Figure::Table(&T_E12), 2, "Resistors are not sold in every value. The common series has twelve values in every ten: 10, 12, 15, 18, 22, 27, 33, 39, 47, 56, 68, 82. Then the same again, ten times larger."),
            draw(Figure::Kinds(K_R_PICK), 1, "Second, power. A resistor turns power into heat, and each size can only get rid of so much."),
            draw(Figure::Formula(&F_R_POWER), 0, "The heat is the current squared, times the resistance."),
            draw(Figure::Formula(&F_R_POWER), 1, "Say 20 mA flows through 470 Ω."),
            draw(Figure::Formula(&F_R_POWER), 2, "That makes 0.19 W of heat. A quarter-watt resistor would run far too hot."),
            draw(Figure::Formula(&F_R_POWER), 3, "The rule: choose a resistor rated for at least twice the heat it has to take. Here, half a watt."),
            draw(Figure::Kinds(K_R_PICK), 2, "Third, tolerance: how far the real value may be off. 5 % is fine for LEDs and pull-ups. For a divider that has to set a voltage exactly, use 1 %."),
            step("Here is one that was chosen badly. This quarter-watt resistor is making half a watt of heat. The thermal view shows it glowing.", "view thermal", "canvas"),
            step("The panel says so too: far above its rating. A resistor made for 1 W would survive here.", "view schematic; select R1", "now"),
        ],
    },
    Tour {
        id: "r-combine",
        title: "Resistors in series and in parallel",
        gist: "One pipe after another, or two pipes side by side: how resistances add.",
        course: Course::Parts,
        cover: (Figure::Combine, 2),
        start: Start::Example("led"),
        steps: &[
            draw(Figure::Combine, 0, "Put two resistors one after the other, in series, and the current has to squeeze through both. Their resistances add up."),
            draw(Figure::Combine, 1, "Put them side by side, in parallel, and the current has two ways through. Together they resist less than either one alone."),
            draw(Figure::Formula(&F_PARALLEL), 0, "For two in parallel there is a shortcut: their product, over their sum."),
            draw(Figure::Formula(&F_PARALLEL), 1, "Take 100 Ω and 220 Ω. Multiply them, and divide by their sum."),
            draw(Figure::Formula(&F_PARALLEL), 2, "That gives 68.8 Ω. Less than the smaller of the two, as it must be."),
            draw(Figure::Combine, 2, "In series, the same two make 320 Ω. So two parts give you three values: each alone, both in a row, and both side by side."),
            draw(Figure::Combine, 3, "Two checks that catch most mistakes. In series, the total is larger than the largest. In parallel, it is smaller than the smallest."),
            step("Try it here. Put a second resistor beside this one, wire it across, and watch the current rise.", "", "part:R1"),
        ],
    },
    Tour {
        id: "r-uses",
        title: "What resistors are used for",
        gist: "Limiting a current, pulling a pin up, dividing a voltage, measuring a current.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_R_USES), 3),
        start: Start::Example("divider"),
        steps: &[
            draw(Figure::Kinds(K_R_USES), 0, "Almost every resistor in a circuit is doing one of four jobs. The first: limiting a current, as for an LED."),
            draw(Figure::Kinds(K_R_USES), 1, "The second: a pull-up, or a pull-down. A microcontroller pin with nothing on it picks up noise. A resistor of 10 kΩ to the supply, or to ground, holds it at a known level until a button says otherwise."),
            draw(Figure::Kinds(K_R_USES), 2, "The third: dividing a voltage. Two resistors in a row bring a 12 V battery down to something a 3.3 V pin may measure."),
            draw(Figure::Working(W_DIVIDE), 2, "The rule: the input, times the lower resistor, over both together. Try 27 kΩ on top, and 10 kΩ below."),
            draw(Figure::Working(W_DIVIDE), 3, "12 V, times 10, over 37, is 3.24 V. Just under the limit of the pin."),
            draw(Figure::Kinds(K_R_USES), 3, "The fourth: measuring a current. Put a small resistor in the path, measure the voltage across it, and Ohm's law gives the current. That is how chargers know what they deliver."),
            step("This example is the third job, with a knob in place of the two resistors. Turn it, and the voltmeter follows.", "gscroll 8 0 150", "canvas"),
        ],
    },
    Tour {
        id: "c-kinds",
        title: "Capacitors: kinds, and how to read them",
        gist: "Ceramic, electrolytic, film and chip, and the codes printed on them.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_C_KINDS), 3),
        start: Start::Example("rectifier"),
        steps: &[
            draw(Figure::Kinds(K_C_KINDS), 0, "Capacitors come in kinds that suit different jobs. Ceramic ones are small and cheap, and have no polarity. They are everywhere: beside every chip, and in every radio circuit."),
            draw(Figure::Kinds(K_C_KINDS), 1, "Electrolytic ones hold far more charge, so they smooth power supplies. But they have a plus and a minus. Put one in backwards, and it can burst."),
            draw(Figure::Kinds(K_C_KINDS), 2, "Film capacitors are stable and exact. They are chosen for audio and for timing, where the value matters."),
            draw(Figure::Kinds(K_C_KINDS), 3, "On a factory board the small ceramics are chips, and they carry no marking at all. Keep them in their labelled tape."),
            draw(Figure::Table(&T_C_CODE), 0, "A ceramic or film capacitor is marked with a code, in picofarads. 1 0 4 means 10, and four zeros: 100 000 pF, which is 100 nF."),
            draw(Figure::Table(&T_C_CODE), 3, "An electrolytic is printed in plain numbers, with the highest voltage it may ever see. Never go above that."),
            step("In Kislap the electrolytic shows its plus side, and the panel shows its voltage rating.", "select C1", "values"),
        ],
    },
    Tour {
        id: "c-uses",
        title: "What capacitors are used for, and how to choose one",
        gist: "Smoothing, decoupling, timing and blocking, with the sum for each.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_C_USES), 3),
        start: Start::Example("rectifier"),
        steps: &[
            draw(Figure::Kinds(K_C_USES), 0, "A capacitor does four jobs. First, smoothing. After a rectifier, a large capacitor holds the voltage up between the peaks."),
            draw(Figure::Formula(&F_SMOOTH), 1, "Its size comes from three things: the current the load takes, how often the peaks come, and how much ripple you can accept."),
            draw(Figure::Formula(&F_SMOOTH), 2, "Say the load takes 100 mA. After a bridge rectifier on 60 Hz mains, the peaks come 120 times a second. And we accept 1 V of ripple."),
            draw(Figure::Formula(&F_SMOOTH), 3, "That needs 833 µF. The next size that is sold is 1000 µF."),
            draw(Figure::Kinds(K_C_USES), 1, "Second, decoupling. A chip takes its current in sudden gulps. A 100 nF ceramic right beside its supply pin is a small tank that feeds those gulps. Every chip gets one."),
            draw(Figure::Kinds(K_C_USES), 2, "Third, timing. A capacitor fills through a resistor in a time of R times C. 10 kΩ and 100 µF make one second."),
            draw(Figure::Kinds(K_C_USES), 3, "Fourth, blocking. A capacitor in series lets a changing signal through, and stops a steady voltage. That is how sound passes from one stage of an amplifier to the next."),
            draw(Figure::Kinds(K_C_PICK), 1, "When you buy one, check its voltage rating. It should be at least one and a half times the voltage in your circuit. A 12 V supply wants capacitors rated for 25 V."),
            step("Here is the first job. Close the switch, and this capacitor smooths the bumps.", "gclick 12 -2", "scope"),
        ],
    },
    Tour {
        id: "l-kinds",
        title: "Inductors: kinds, and where they are used",
        gist: "Chokes, power inductors and chip inductors, and what reactance is.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_L_KINDS), 2),
        start: Start::Example("rlc"),
        steps: &[
            draw(Figure::Kinds(K_L_KINDS), 0, "Inductors, too, come in kinds. A small choke on a supply line lets DC through, and holds back fast noise."),
            draw(Figure::Kinds(K_L_KINDS), 1, "A power inductor, on a ferrite core, stores energy in a converter: the circuit that turns 12 V into 5 V without wasting heat. It has a current rating. Above it, the core is full, and the coil stops working."),
            draw(Figure::Kinds(K_L_KINDS), 2, "And at radio frequencies, a chip inductor of a few nanohenries is what matches an antenna."),
            draw(Figure::Formula(&F_XL), 1, "To AC, a coil resists. How much is called its reactance. It is measured in ohms, like resistance, but it wastes no power."),
            draw(Figure::Formula(&F_XL), 2, "It grows with the frequency. A coil that is nothing at DC is a wall at radio frequencies."),
            draw(Figure::Formula(&F_XL), 3, "And it grows with the inductance."),
            draw(Figure::Formula(&F_XL), 4, "Take Wi-Fi's frequency, 2.45 GHz, and a coil of only 2.4 nH."),
            draw(Figure::Formula(&F_XL), 5, "That is 37 Ω. So in radio, even a millimetre of wire matters."),
            step("In this circuit you can change the coil, and watch the ringing change with it.", "select L1", "values"),
        ],
    },
    Tour {
        id: "d-kinds",
        title: "Diodes: kinds, and which one to pick",
        gist: "Signal, rectifier, Schottky, zener and LED, and four questions that choose.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_D_KINDS), 4),
        start: Start::Example("rectifier"),
        steps: &[
            draw(Figure::Kinds(K_D_KINDS), 0, "Every diode is a one-way valve, but they are built for different work. The small glass one, the 1N4148, is fast, and meant for signals."),
            draw(Figure::Kinds(K_D_KINDS), 1, "The black 1N4007 is a rectifier. It carries 1 A, and stands 1000 V the wrong way round. It is slow, which does not matter at mains frequency."),
            draw(Figure::Kinds(K_D_KINDS), 2, "A Schottky diode, like the 1N5819, keeps only about 0.3 V for itself, instead of 0.7. And it is fast. It is the one for switching converters, and for low voltages."),
            draw(Figure::Kinds(K_D_KINDS), 3, "A zener is used backwards on purpose. It holds a fixed voltage across itself, which makes a simple regulator."),
            draw(Figure::Kinds(K_D_KINDS), 4, "And an LED is a diode that gives light, and keeps 2 to 3 V."),
            draw(Figure::Table(&T_D_PICK), 0, "To pick one, ask four things. How much current flows? Take a diode rated for one and a half times that."),
            draw(Figure::Table(&T_D_PICK), 1, "How much voltage will push against it backwards? Take twice the peak."),
            draw(Figure::Table(&T_D_PICK), 3, "Must it switch fast? And does the voltage it keeps matter? If either is yes, take a Schottky."),
            step("In Kislap, click a diode, and choose its part number in the panel. The circuit then behaves as that real part does.", "select D1", "which"),
        ],
    },
    Tour {
        id: "d-uses",
        title: "Diode circuits: rectifiers and protection",
        gist: "Half-wave, bridge and smoothing, and three ways a diode protects.",
        course: Course::Parts,
        cover: (Figure::Rectify, 3),
        start: Start::Example("rectifier"),
        steps: &[
            draw(Figure::Rectify, 0, "The mains gives AC: the voltage swings up and down, sixty times a second. Electronics needs DC."),
            draw(Figure::Rectify, 1, "One diode lets only the upper halves through. That is a half-wave rectifier. Half of the power is thrown away."),
            draw(Figure::Rectify, 2, "Four diodes in a bridge turn the lower halves over as well. Now every half is used. The price: two diodes are always in the path, so 1.4 V is lost."),
            draw(Figure::Rectify, 3, "A capacitor after the bridge fills at each peak, and holds the voltage up in between. What is left is a small ripple."),
            draw(Figure::Kinds(K_D_USES), 0, "Diodes also protect. A relay or a motor is a coil, and a coil that is switched off makes a spark. A diode across it, pointing against the supply, gives that current a safe way round."),
            draw(Figure::Kinds(K_D_USES), 1, "A Schottky diode in series with the battery saves a circuit from a battery put in backwards."),
            draw(Figure::Kinds(K_D_USES), 2, "And two diodes, from an input pin to the supply rails, keep it from being pushed above the supply or below ground."),
            step("This example is the half-wave rectifier. Close the switch to add the capacitor, and watch the blue trace.", "gclick 12 -2", "scope"),
        ],
    },
    Tour {
        id: "zener",
        title: "The zener diode: a voltage that stays",
        gist: "Designing a zener regulator: the series resistor, and the heat.",
        course: Course::Parts,
        cover: (Figure::Formula(&F_ZENER), 4),
        start: Start::Example("rectifier"),
        steps: &[
            draw(Figure::Valve, 1, "An ordinary diode blocks when it is turned backwards. A zener blocks too, but only up to its own voltage."),
            draw(Figure::Formula(&F_ZENER), 0, "Above that voltage it conducts, backwards, and holds the voltage steady. With one resistor in front of it, that makes a simple regulator."),
            draw(Figure::Formula(&F_ZENER), 1, "The resistor takes up the difference between the supply and the zener voltage."),
            draw(Figure::Formula(&F_ZENER), 2, "Its value is that difference, divided by the current through it: what the load needs, plus a little that keeps the zener working. 10 mA is usual."),
            draw(Figure::Formula(&F_ZENER), 3, "An example. From 12 V, we want 5.1 V, for a load that takes 20 mA."),
            draw(Figure::Formula(&F_ZENER), 4, "6.9 V, over 30 mA, is 230 Ω. The next size that is sold is 220 Ω."),
            draw(Figure::Formula(&F_ZENER), 5, "One check. If the load is unplugged, all of the current goes through the zener: 31 mA, at 5.1 V, is 160 mW. A half-watt zener is safe."),
            step("A zener regulator wastes power, so it is for small loads. Above about 50 mA, use a regulator chip. Practice has this circuit, as A zener regulator.", "", "top"),
        ],
    },
    Tour {
        id: "led-uses",
        title: "LEDs: colours, voltages, and several at once",
        gist: "Why a blue LED is not a red one, and how to run three from one resistor.",
        course: Course::Parts,
        cover: (Figure::Table(&T_LED), 3),
        start: Start::Example("led"),
        steps: &[
            draw(Figure::Table(&T_LED), 0, "Not every LED keeps the same voltage. A red one keeps about 1.9 V."),
            draw(Figure::Table(&T_LED), 2, "Blue and white ones keep about 3 V. That matters: on a 3.3 V supply, a blue LED leaves almost nothing for its resistor."),
            draw(Figure::Table(&T_LED), 3, "Infrared ones, the kind in a remote control, keep only about 1.3 V, and are usually driven harder."),
            draw(Figure::Working(W_LED3), 1, "Several LEDs can share one resistor if they are in a row. Their voltages add up. Three red LEDs on 12 V keep 5.55 V between them, and leave 6.45 V for the resistor."),
            draw(Figure::Working(W_LED3), 2, "For 15 mA, that is 430 Ω."),
            draw(Figure::Working(W_LED3), 3, "The next size that is sold is 470 Ω, which gives 13.7 mA. One resistor, three LEDs, and the same current through all of them."),
            draw(Figure::Kinds(K_LED_MANY), 1, "What you must not do is put LEDs side by side on one resistor. No two LEDs are alike. One takes most of the current, and burns out first."),
            step("Change the colour of this LED in the panel, and watch the current change with its voltage.", "select LED1", "values+now"),
        ],
    },
    Tour {
        id: "q-kinds",
        title: "Transistors: NPN, PNP, and reading the datasheet",
        gist: "Small signal, power and chip, and the four numbers that matter.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_Q_KINDS), 2),
        start: Start::Example("blinker"),
        steps: &[
            draw(Figure::Tap, 1, "A transistor is a tap that a small current opens. There are two kinds. An NPN is opened by current flowing into its base. A PNP, by current flowing out of it. NPN is the one you will use most."),
            draw(Figure::Kinds(K_Q_KINDS), 0, "They come in sizes. Small-signal ones, like the 2N3904 and the BC547, switch up to about 100 mA: LEDs, buzzers, small relays."),
            draw(Figure::Kinds(K_Q_KINDS), 1, "Power transistors carry amperes. They have a metal tab, to bolt to a heat sink."),
            draw(Figure::Kinds(K_Q_KINDS), 2, "And the same transistors come as tiny chips, for factory boards."),
            draw(Figure::Table(&T_Q_SHEET), 0, "A datasheet has pages of numbers. Four matter at first. The largest collector current: stay well under it."),
            draw(Figure::Table(&T_Q_SHEET), 1, "The largest voltage it stands while it is off."),
            draw(Figure::Table(&T_Q_SHEET), 2, "Its gain, written h F E: how many times the base current the collector current can be. It varies a lot from one part to the next, so never count on the exact number."),
            draw(Figure::Table(&T_Q_SHEET), 3, "And the heat it can get rid of."),
            step("In Kislap, click a transistor, and choose its part number. The panel shows these same numbers.", "select Q1", "which+values"),
        ],
    },
    Tour {
        id: "q-switch",
        title: "Designing a transistor switch",
        gist: "Driving a relay from a 3.3 V pin: the one sum, and the diode not to forget.",
        course: Course::Parts,
        cover: (Figure::Working(W_Q_SWITCH), 4),
        start: Start::Example("blinker"),
        steps: &[
            draw(Figure::Tap, 3, "A microcontroller pin gives only a few milliamps. To switch something bigger, a relay, a buzzer, a strip of LEDs, it needs a transistor."),
            draw(Figure::Kinds(K_Q_SWITCH), 2, "The circuit is always the same. The load goes between the supply and the collector. The emitter goes to ground. And the pin drives the base, through a resistor."),
            draw(Figure::Working(W_Q_SWITCH), 1, "The only sum is that base resistor. Start with the load current. Say a relay that takes 100 mA."),
            draw(Figure::Working(W_Q_SWITCH), 2, "The transistor must be opened fully, so give the base plenty: a twentieth of the load current. That is 5 mA."),
            draw(Figure::Working(W_Q_SWITCH), 3, "The pin gives 3.3 V. The base keeps 0.7. So the resistor has 2.6 V across it, at 5 mA: 520 Ω."),
            draw(Figure::Working(W_Q_SWITCH), 4, "Take the next size down that is sold: 470 Ω. A little more base current only opens it harder."),
            draw(Figure::Kinds(K_D_USES), 0, "If the load is a coil, a relay or a motor, add a diode across it. Without one, the spark at switch-off kills the transistor."),
            step("Practice has this circuit, as Switched hard on. Solve it by hand, then let the circuit check you.", "", "top"),
        ],
    },
    Tour {
        id: "q-amp",
        title: "The transistor as an amplifier",
        gist: "Bias, signal in, signal out, and the two resistors that set the gain.",
        course: Course::Parts,
        cover: (Figure::Formula(&F_Q_GAIN), 3),
        start: Start::Example("blinker"),
        steps: &[
            draw(Figure::Tap, 2, "Opened only part of the way, a transistor is an amplifier. A small wiggle in the base current becomes a large wiggle in the collector current."),
            draw(Figure::Kinds(K_Q_AMP), 0, "First it has to be set half open. That is called biasing. Two resistors, a voltage divider, hold the base at a steady voltage."),
            draw(Figure::Kinds(K_Q_AMP), 1, "The signal comes in through a capacitor, which lets the wiggle pass, and keeps the steady bias from leaking away."),
            draw(Figure::Kinds(K_Q_AMP), 2, "And it comes out at the collector: larger, and upside down."),
            draw(Figure::Formula(&F_Q_GAIN), 1, "How much larger is set by two resistors. The gain is about the collector resistor, over the emitter resistor."),
            draw(Figure::Formula(&F_Q_GAIN), 2, "The minus sign says that the output goes down when the input goes up."),
            draw(Figure::Formula(&F_Q_GAIN), 3, "With 2.2 kΩ and 1 kΩ, the gain is 2.2. For more, a capacitor is put across the emitter resistor."),
            step("Practice has this circuit, as Voltage-divider bias. Work out its voltages by hand, then let the circuit check you.", "", "top"),
        ],
    },
    Tour {
        id: "fet-kinds",
        title: "MOSFETs: which one, and how to drive it",
        gist: "On resistance, threshold, logic level, and the resistor on the gate.",
        course: Course::Parts,
        cover: (Figure::Table(&T_FET), 3),
        start: Start::Example("blinker"),
        steps: &[
            draw(Figure::Tap, 4, "A MOSFET is a tap turned by voltage. No current flows into its gate, so a small pin can drive a very large one directly."),
            draw(Figure::Table(&T_FET), 1, "Its datasheet gives the voltage it stands, and the current it carries."),
            draw(Figure::Table(&T_FET), 2, "The number that matters most is its resistance when it is fully on. The smaller, the less heat. Here, 22 thousandths of an ohm."),
            draw(Figure::Table(&T_FET), 3, "And beware of the threshold voltage. That is where it only begins to open, not where it is fully on. Look for the gate voltage at which the on resistance is given."),
            draw(Figure::Kinds(K_FET_DRIVE), 1, "For a 3.3 V or a 5 V pin you need a logic-level MOSFET: one that is fully on at that voltage."),
            draw(Figure::Kinds(K_FET_DRIVE), 2, "Add a resistor of about 10 kΩ from the gate to ground. While a microcontroller starts up, its pins float, and this keeps the load off."),
            draw(Figure::Formula(&F_FET_HEAT), 1, "How hot does it get? Current squared, times the on resistance. Take 5 A."),
            draw(Figure::Formula(&F_FET_HEAT), 2, "0.55 W. Warm, and no heat sink is needed. A transistor doing the same job would waste five times as much."),
            step("Practice has it, as A MOSFET as a switch.", "", "top"),
        ],
    },
    Tour {
        id: "h-bridge",
        title: "A motor that turns both ways: the H-bridge",
        gist: "Four switches, what a driver chip keeps for itself, and speed by pulses.",
        course: Course::Parts,
        cover: (Figure::Table(&T_DRIVERS), 3),
        start: Start::Example("knob"),
        steps: &[
            draw(Figure::Kinds(K_BRIDGE), 0, "A motor turns the other way when its two wires change places. Four switches do that with no hand: one from each end of the motor up to the supply, and one from each end down to ground."),
            draw(Figure::Kinds(K_BRIDGE), 0, "Close the upper one on the left and the lower one on the right, and the current goes through the motor one way."),
            draw(Figure::Kinds(K_BRIDGE), 1, "Close the other two instead, and it goes back through the motor. Drawn on paper, the four switches and the motor make the letter H. That is why this is called an H-bridge."),
            draw(Figure::Kinds(K_BRIDGE), 2, "Close both lower switches, and the two ends of the motor are joined. A motor that turns is a generator, and joined so, it brakes itself."),
            draw(Figure::Kinds(K_BRIDGE), 3, "Open all four, and the motor runs out by itself. The two on one side are never closed together: that would join the supply to ground."),
            draw(Figure::Table(&T_DRIVERS), 1, "A driver is two such bridges in one chip, with inputs that a pin of a board can work. The two oldest are built from ordinary transistors, and those keep 2 V and more for themselves."),
            draw(Figure::Table(&T_DRIVERS), 3, "The newer ones are built from MOSFETs. All that is in the way of the current is half an ohm, or less. The motor gets nearly all of the battery, and the chip stays cool."),
            draw(Figure::Working(W_BRIDGE), 3, "So the sum for a driver is a subtraction. With a small motor, the red board of every robot kit keeps 1.5 V. Of a battery of 7.4 V the motor gets 5.9 V. A motor made for 6 V wants that battery, and not one of 6 V."),
            draw(Figure::Pwm, 3, "For the speed, a board switches the bridge on and off, some hundreds of times a second. The longer it is on each time, the faster the motor turns. In a sketch that is analogWrite."),
            step("This circuit does that to a light: turned up, the knob makes the pulses of the yellow trace wider. A board that drives two motors so is under Examples, with the circuits of the Arcade Club.", "set RV1=0.85", "scope"),
        ],
    },
    Tour {
        id: "servo",
        title: "A servo: an angle in the width of a pulse",
        gist: "Three wires, fifty pulses a second, and why it wants a supply of its own.",
        course: Course::Parts,
        cover: (Figure::Formula(&F_SERVO), 3),
        start: Start::Example("knob"),
        steps: &[
            draw(Figure::Kinds(K_SERVO), 2, "A servo is three things in one small case. A motor with gears. A knob on the same shaft, which tells where the horn is. And a chip that drives the motor until the horn is where it was told to be."),
            draw(Figure::Kinds(K_SERVO_WIRES), 2, "It has three wires. Orange is the signal: that one goes to a pin of the board. Brown is ground. And red is its supply, 5 or 6 V."),
            draw(Figure::Formula(&F_SERVO), 0, "On the signal wire it is told one thing only: an angle. Fifty times a second the pin goes high for a moment, and how long that moment is, is the angle."),
            draw(Figure::Formula(&F_SERVO), 1, "The shortest pulse, 544 µs, is one end: 0 degrees."),
            draw(Figure::Formula(&F_SERVO), 2, "And 1856 µs more is the other end, 180 degrees. That is about 10 µs for every degree."),
            draw(Figure::Formula(&F_SERVO), 3, "For the middle, 90 degrees, that makes 1472 µs. A sketch never works this out. It says write 90, and the Servo library makes the pulses."),
            draw(Figure::Working(W_SERVO_HELD), 1, "While it turns freely, a small servo takes about 100 mA."),
            draw(Figure::Working(W_SERVO_HELD), 3, "Held, by a load or against its own stop, it takes 650 mA, and turns 3.1 W into heat. It hums, and in time it burns. Never ask a servo for an angle it cannot reach."),
            draw(Figure::Kinds(K_SERVO_WIRES), 2, "That current is also why a servo has a supply of its own. Taken from the 5 V pin of a board, it pulls the board down with it at every move. Give it its own cells, and join the two grounds."),
            step("Here a knob sets how bright a light is. The same knob turning a servo is under Examples, with the circuits of the Arcade Club: A knob and a servo.", "set RV1=0.85", "part:RV1"),
        ],
    },
    Tour {
        id: "opamp-kinds",
        title: "Op-amps: what the datasheet numbers mean",
        gist: "Supply, how far the output reaches, bandwidth and slew rate.",
        course: Course::Parts,
        cover: (Figure::Table(&T_OPAMPS), 4),
        start: Start::Example("opamp"),
        steps: &[
            draw(Figure::Lever, 3, "An op-amp is the lever of electronics. But real ones have limits, and the datasheet tells you four of them."),
            draw(Figure::Table(&T_OPAMPS), 0, "The supply. An LM358 runs from a single battery, from 3 V up. A TL081 or an LM741 wants a positive and a negative supply."),
            draw(Figure::Table(&T_OPAMPS), 1, "How close the output gets to the supply. An LM741 on 12 V cannot go above about 10 V. If your signal is cut flat at the top, this is why."),
            draw(Figure::Table(&T_OPAMPS), 2, "Gain times bandwidth. With 1 MHz of it, an op-amp can give a gain of 10 up to 100 kHz, or a gain of 100 up to only 10 kHz. More gain, less speed."),
            draw(Figure::Table(&T_OPAMPS), 3, "And the slew rate: how fast the output can move. Too slow, and a sine wave comes out as a triangle."),
            draw(Figure::Table(&T_OPAMPS), 4, "So: an LM358 for sensors and battery circuits. A TL081 for audio and fast signals."),
            step("In Kislap, click the op-amp, and change its type. The scope shows the difference.", "select U1", "which"),
        ],
    },
    Tour {
        id: "opamp-circuits",
        title: "Five op-amp circuits",
        gist: "Follower, non-inverting, inverting, comparator and summing.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_OP_CIRCUITS), 4),
        start: Start::Example("opamp"),
        steps: &[
            draw(Figure::Kinds(K_OP_CIRCUITS), 0, "Five circuits cover most of what op-amps do. The follower has a gain of one. It copies a voltage, and can feed a load that the source could not."),
            draw(Figure::Kinds(K_OP_CIRCUITS), 1, "The non-inverting amplifier. Two resistors set its gain: one, plus the feedback resistor over the other."),
            draw(Figure::Kinds(K_OP_CIRCUITS), 2, "The inverting amplifier. Its gain is the feedback resistor over the input resistor, and the signal comes out upside down."),
            draw(Figure::Kinds(K_OP_CIRCUITS), 3, "The comparator has no feedback at all. It compares its two inputs, and its output slams all the way up, or all the way down. It turns a slow sensor voltage into a clean on or off."),
            draw(Figure::Kinds(K_OP_CIRCUITS), 4, "And the summing amplifier adds several inputs together. An audio mixer is this circuit."),
            step("The example here is the inverting one. Practice has both amplifiers to solve.", "", "canvas"),
        ],
    },
    Tour {
        id: "heat",
        title: "Heat: why parts burn, and how to prevent it",
        gist: "The Heat and failure example: how hot a part gets, worked out.",
        course: Course::Parts,
        cover: (Figure::Formula(&F_HEAT), 4),
        start: Start::Example("heat"),
        steps: &[
            step("Every part turns some power into heat. This resistor is turning half a watt into heat, and it is only made for a quarter.", "select R1", "now"),
            step("The thermal view shows it. Bright means hot.", "view thermal", "canvas"),
            draw(Figure::Formula(&F_HEAT), 0, "How hot a part gets is easy to estimate. Start from the air around it, and add the power, times a number that says how badly the part sheds heat."),
            draw(Figure::Formula(&F_HEAT), 1, "The power is voltage times current. Here, 0.54 W."),
            draw(Figure::Formula(&F_HEAT), 2, "The second number is in the datasheet, in degrees for every watt. A small part has a large one: about 290 for a quarter-watt resistor."),
            draw(Figure::Formula(&F_HEAT), 4, "So this resistor climbs to about 180 degrees. It will scorch the board."),
            step("Now close the second switch. It puts an LED straight across the battery, with no resistor at all.", "view schematic; gclick 14 -2", "canvas"),
            step("It burns out at once. Kislap tells you which part failed, and why.", "", "canvas"),
            step("Three cures. A larger resistor value, so that less power is made. A part with a higher power rating. Or a heat sink, for transistors and regulators.", "", ""),
        ],
    },
    Tour {
        id: "smd",
        title: "Surface-mount parts: the same parts, without legs",
        gist: "0402 to 2512: what the sizes mean, what is printed on them, and how to choose.",
        course: Course::Parts,
        cover: (Figure::Table(&T_SMD), 2),
        start: Start::Example("led"),
        steps: &[
            draw(Figure::Kinds(K_R_KINDS), 2, "Most parts you have met stand on wire legs that go through holes. In a phone, a laptop or an ESP32 board, almost nothing does. The parts are tiny bricks, soldered flat on the surface."),
            draw(Figure::Table(&T_SMD), 0, "They are named by their size in inches, with the point left out. An 0402 is 0.04 by 0.02 inches: one millimetre by a half. Almost too small to see."),
            draw(Figure::Table(&T_SMD), 2, "An 0805 is 2 mm by 1.25: the size to learn soldering with."),
            draw(Figure::Table(&T_SMD), 3, "Smaller is weaker in one way: heat. An 0402 resistor may turn only a sixteenth of a watt into heat. A 1206 takes a quarter of a watt, like the resistor with legs."),
            draw(Figure::Table(&T_SMD), 4, "So choose the size by the heat first, and by how well you can solder second."),
            draw(Figure::Working(W_SMD_CODE), 1, "A chip resistor has no colour bands. Its value is printed as three figures: two figures of the value, and then how many noughts follow."),
            draw(Figure::Working(W_SMD_CODE), 2, "So 103 is ten, with three noughts after it: ten thousand ohms."),
            draw(Figure::Working(W_SMD_CODE), 3, "471 is 470 Ω. And below ten ohms, the letter R stands where the point would be."),
            draw(Figure::Working(W_SMD_CODE), 4, "Four figures mean a part made to 1 %: three figures of the value, and then the noughts."),
            step("Now in Kislap. This is the LED and its resistor. Select the resistor.", "select R1", "panel"),
            step("Under its values is Made as. Choose 0805.", "set R1=0805", "values"),
            step("The schematic does not change: a resistor is a resistor. But its power rating is now an eighth of a watt, and it is already warm.", "", "values+now"),
            step("In 3D it is a small black brick between two pads, with its value printed on it: 471.", "view 3d", "canvas"),
            step("Capacitors, coils, diodes and LEDs can be made the same way. Chip capacitors carry no marking at all, so keep them in their tape.", "set LED1=1206", "canvas"),
            step("Learn with legs, and build small with chips. The circuit is the same.", "view schematic", "canvas"),
        ],
    },
    Tour {
        id: "sensors",
        title: "Sensors that are resistors: light and heat",
        gist: "The LDR and the thermistor, and the divider that turns either into a voltage.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_SENSORS), 2),
        start: Start::Example("night"),
        steps: &[
            draw(Figure::Kinds(K_SENSORS), 0, "Some resistors answer to the world. A light sensor, an LDR, is hundreds of kilohms in the dark, and under a thousand ohms in a bright room. Light opens it, like a tap."),
            draw(Figure::Kinds(K_SENSORS), 1, "A thermistor answers to heat. This kind is 10 kΩ at 25 °C, and less as it warms: about 3.6 kΩ at 50."),
            draw(Figure::Kinds(K_SENSORS), 2, "A microcontroller cannot read ohms. It reads volts. So the sensor goes into a divider, with a fixed resistor above it."),
            draw(Figure::Formula(&F_SENSE_DIVIDER), 0, "The voltage between the two is the supply, times the sensor's share of the total resistance."),
            draw(Figure::Formula(&F_SENSE_DIVIDER), 1, "A thermistor of 10 kΩ, under a resistor of 10 kΩ, on 5 V: half. 2.5 V at 25 °C."),
            draw(Figure::Formula(&F_SENSE_DIVIDER), 2, "At 50 °C it is 3.6 kΩ, and the voltage is 1.32 V. The voltage has followed the temperature."),
            step("Both sensors are in the parts list, under Sensors. This is the night light, from the examples. Its light sensor is LDR1.", "select LDR1", "panel"),
            step("In the panel, move the light that falls on it. Or point at the part and roll the mouse wheel. Its resistance follows, and so does the circuit.", "set LDR1=10", "values"),
            step("In 3D the light sensor is a disc with a snaking track under clear lacquer. A thermistor is a black bead on two legs.", "view 3d", "canvas"),
            step("Build a module has two whole circuits made with them: a night light, and a thermometer.", "view schematic", "top"),
        ],
    },
    Tour {
        id: "buzzer-kinds",
        title: "Buzzers: active or passive, with legs or flat",
        gist: "What moves inside one, why one kind needs only a voltage, and how to tell them apart.",
        course: Course::Parts,
        cover: (Figure::Buzz, 1),
        start: Start::Example("bell"),
        steps: &[
            draw(Figure::Buzz, 0, "A buzzer is a thin plate that a coil or a crystal pulls. Give a plain one a steady voltage, and the plate moves once. You hear one click, and then nothing."),
            draw(Figure::Buzz, 1, "Push it and let it go, again and again, a thousand times a second, and the clicks run together into a tone. That is all a sound is: air pushed to and fro."),
            draw(Figure::Buzz, 2, "How often it is pushed is the note you hear. Slowly gives a low note, quickly a high one. A plain buzzer plays whatever it is driven with."),
            draw(Figure::Buzz, 3, "An active buzzer has the pushing built in: a small oscillator sits inside its case. It needs only its voltage, the right way round, and it sounds its one note."),
            draw(Figure::Kinds(K_BUZZ_ACTIVE), 0, "So the first question about any buzzer: active or passive. Active is the easy one. A pin goes high, and it beeps. But it only ever has one note."),
            draw(Figure::Kinds(K_BUZZ_ACTIVE), 1, "Passive needs a signal that goes on and off, from a program or from a circuit. In return it plays any note you like: a tune, a siren, a quiet tick."),
            draw(Figure::Kinds(K_BUZZ_KINDS), 0, "The second question is how it is fixed to the board. The common one is a small drum with two legs that go through holes. It is easy to solder by hand."),
            draw(Figure::Kinds(K_BUZZ_KINDS), 1, "The flat kind has no legs. It is soldered onto the surface, and its sound comes out of a hole in its side. Machines place these, in things made by the thousand."),
            draw(Figure::Table(&T_BUZZ_FOUR), 1, "Two questions with two answers each: that makes the four buzzers among Kislap's parts. Active or passive, with legs or flat."),
            draw(Figure::Buzz, 4, "Turned over, they tell you which they are. An active one is sealed in black, with a label and a plus. A passive one shows a green board, and both its legs are alike."),
            step("Here is an active one. It gets its 5 V only while the button is held. Now the button is pressed.", "set SW1=1", "part:BZ1"),
            step("That is its own note: 2300 hertz. Select the buzzer, and the panel says what it is. Make it passive there, or flat, and hear the difference.", "set SW1=0; select BZ1", "values"),
        ],
    },
    Tour {
        id: "buzzer-pick",
        title: "Choosing a buzzer, and driving it",
        gist: "Five questions that pick one, and the transistor a pin needs to drive it.",
        course: Course::Parts,
        cover: (Figure::Working(W_BUZZ_BASE), 4),
        start: Start::Example("tone"),
        steps: &[
            draw(Figure::Table(&T_BUZZ_PICK), 0, "To pick a buzzer, ask five things in order. First: must it only beep, or play notes? One beep: take an active one. A tune or a siren: a passive one."),
            draw(Figure::Table(&T_BUZZ_PICK), 1, "Second: who solders it? If you build by hand, take the one with legs. For a board that a machine will fill, take the flat one."),
            draw(Figure::Table(&T_BUZZ_PICK), 2, "Third: the voltage you have. A buzzer is sold for 3, 5 or 12 V. An active one for 5 V starts to sound at about half of that, and is harmed by much more."),
            draw(Figure::Table(&T_BUZZ_PICK), 3, "Fourth: how loud. The datasheet says it in decibels, measured 10 cm away. 85 dB is plenty for a room. Every 10 dB more sounds twice as loud."),
            draw(Figure::Table(&T_BUZZ_PICK), 4, "Fifth: current. One with a coil takes about 30 mA. A piezo takes 5 mA or less, which matters when a small battery has to last."),
            draw(Figure::Formula(&F_BUZZ_DRIVE), 0, "Now, how to drive it. A pin of a microcontroller can give about 20 mA. So work out what the buzzer takes."),
            draw(Figure::Formula(&F_BUZZ_DRIVE), 1, "For a passive one, it is the supply over the resistance of its coil."),
            draw(Figure::Formula(&F_BUZZ_DRIVE), 2, "5 V across 42 Ω is 119 mA. Six times what a pin can give."),
            draw(Figure::Formula(&F_BUZZ_DRIVE), 3, "So the pin does not drive the buzzer. It drives a transistor, and the transistor switches the buzzer."),
            draw(Figure::Kinds(K_BUZZ_DRIVE), 1, "The buzzer goes between the supply and the collector. The pin goes to the base, through a resistor. What size of resistor?"),
            draw(Figure::Working(W_BUZZ_BASE), 1, "The transistor has to carry the buzzer's current. Its collector sits at 0.2 V when it is hard on, so the coil has 4.8 V: 114 mA."),
            draw(Figure::Working(W_BUZZ_BASE), 2, "To switch it hard on, give its base a twentieth of that: 5.7 mA. A pin can give that easily."),
            draw(Figure::Working(W_BUZZ_BASE), 3, "The base resistor takes what is left of the pin's 5 V after the 0.7 V of the base. Divided by the current: 754 Ω."),
            draw(Figure::Working(W_BUZZ_BASE), 4, "Take the next size down that is sold, 680 Ω. Down, not up, so that the base gets a little more than it needs."),
            draw(Figure::Kinds(K_BUZZ_DRIVE), 2, "One part more for a buzzer with a coil: a diode across it, pointing up to the supply. A coil kicks back when it is switched off, and the diode catches the kick."),
            step("Here a transistor drives a passive buzzer in just this way. Q2 switches it a thousand times a second, and R4 keeps its current near 30 mA.", "", "part:BZ1"),
        ],
    },
    Tour {
        id: "supply-kinds",
        title: "Batteries and supplies: kinds, and how long one lasts",
        gist: "Coin cell, AA, 9 V, lithium and USB; hours from milliampere-hours; why a voltage sags.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_SUPPLY), 4),
        start: Start::Example("led"),
        steps: &[
            draw(Figure::Kinds(K_SUPPLY), 0, "Every circuit needs something to push the current round. The smallest is a coin cell: 3 V, the size of a button. It suits things that sip current, like a clock or a remote control."),
            draw(Figure::Kinds(K_SUPPLY), 1, "An AA cell gives 1.5 V, and can give a lot of current. Put cells in a row, and their voltages add up: three of them make 4.5 V."),
            draw(Figure::Kinds(K_SUPPLY), 2, "The 9 V block is six tiny cells in one case. Its voltage is handy, but it holds little: about 500 mAh. It is for things that are switched on now and then."),
            draw(Figure::Kinds(K_SUPPLY), 3, "A lithium cell gives 3.7 V and can be charged hundreds of times. It must never be shorted or overcharged, so it comes with a small board that protects it."),
            draw(Figure::Kinds(K_SUPPLY), 4, "And a USB plug gives a steady 5 V for as long as it is plugged in. That is what feeds an Arduino on your desk."),
            draw(Figure::Formula(&F_HOURS), 0, "How long will a battery last? Its capacity is printed on it in mAh: milliampere-hours. Divide that by what your circuit draws."),
            draw(Figure::Formula(&F_HOURS), 1, "The capacity on top, the current underneath. The answer comes out in hours."),
            draw(Figure::Formula(&F_HOURS), 2, "A circuit that draws 20 mA runs for 125 hours on an AA cell. That is five days."),
            draw(Figure::Formula(&F_HOURS), 3, "The same circuit on a 9 V block: 25 hours. One day. That is the difference capacity makes."),
            draw(Figure::Formula(&F_SAG), 0, "One more thing. No battery is perfect: each has a small resistance inside it. The more current you draw, the more of its voltage is lost on the way out."),
            draw(Figure::Formula(&F_SAG), 1, "What you get is what the cell makes, minus the current times that resistance inside."),
            draw(Figure::Formula(&F_SAG), 3, "A coin cell has about 15 Ω inside. Draw 20 mA, and 0.3 V are gone: you get 2.7 V. That is why a coin cell cannot run a motor."),
            draw(Figure::Table(&T_SUPPLY_PICK), 1, "So, to pick a supply: first the voltage the circuit needs, then the most current it will ever draw. A coin cell gives a few milliamps, an AA cell a whole ampere."),
            draw(Figure::Table(&T_SUPPLY_PICK), 3, "Then how long it must last: capacity over current. And if the voltage has to be exact, put a regulator after the battery, because a battery's voltage falls as it empties."),
            step("In Kislap, select a source. The panel shows its voltage and the resistance inside it. Raise that resistance, and watch the voltage sag as the LED draws its current.", "select BT1", "values"),
        ],
    },
    Tour {
        id: "switch-kinds",
        title: "Switches and buttons: kinds, and how to choose one",
        gist: "Button, slide, toggle, DIP and relay; poles and throws; and why a contact bounces.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_SWITCH), 4),
        start: Start::Example("button"),
        steps: &[
            draw(Figure::Kinds(K_SWITCH), 0, "A switch opens and closes a path. The simplest is a push button: it is closed only while your finger is on it. It carries a small current, enough for a pin to read."),
            draw(Figure::Kinds(K_SWITCH), 1, "A slide switch stays where you put it. It has three legs: the middle one is joined to one side or to the other."),
            draw(Figure::Kinds(K_SWITCH), 2, "A toggle switch is the lever you find on a panel. It is built for amperes, where the others are built for milliamperes."),
            draw(Figure::Kinds(K_SWITCH), 3, "A DIP switch is a row of tiny switches in one case. You set them once, with the tip of a pen: an address, an option."),
            draw(Figure::Kinds(K_SWITCH), 4, "And a relay is a switch that a current throws instead of a finger. A coil pulls its contact shut. A small circuit can switch a large one with it, and the two never touch."),
            draw(Figure::Table(&T_POLES), 0, "Switches are named by their poles and throws. A pole is a path that is switched. A throw is a way it can go. One pole, one throw: a plain on and off."),
            draw(Figure::Table(&T_POLES), 1, "One pole, two throws: the path goes one way or the other. That is the slide switch with three legs."),
            draw(Figure::Table(&T_POLES), 2, "Two poles, two throws: two paths switched together. Wired crosswise, it turns a motor round the other way."),
            draw(Figure::Kinds(K_SWITCH_PICK), 0, "To pick one, start with the current it must carry. A button is good for 50 mA. A lamp or a motor needs a switch rated in amperes."),
            draw(Figure::Kinds(K_SWITCH_PICK), 1, "Then the voltage it must break. A switch made for 12 V must never be put on the mains: the gap inside it is too small."),
            draw(Figure::Kinds(K_SWITCH_PICK), 2, "And whether it should stay, or spring back. To switch a whole device on and off: a switch. For something a program should notice: a button."),
            step("A button on a pin needs something to hold the pin while it is open. Here a resistor inside the chip holds it at 5 V, and the button pulls it down to ground.", "", "part:SW1"),
            step("Now it is pressed. The yellow trace falls to 0 V, the program sees it fall, and the light changes over.", "set SW1=1", "scope"),
            step("A real contact bounces for a few thousandths of a second as it closes. So this sketch waits 10 ms before it looks again. Without that, one press could count as five.", "set SW1=0; select A1", "its-program"),
        ],
    },
    Tour {
        id: "pot-kinds",
        title: "Potentiometers: kinds, and how to choose one",
        gist: "Knob, trimmer and slider; a divider or a variable resistor; linear or logarithmic.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_POT), 3),
        start: Start::Example("divider"),
        steps: &[
            draw(Figure::Kinds(K_POT), 0, "A potentiometer is a resistor with a third leg: a wiper that slides along it. The common one has a shaft for a knob. Its value, say 10 kΩ, is what it measures from end to end."),
            draw(Figure::Kinds(K_POT), 1, "A trimmer is the same thing made small, and turned with a screwdriver. It is set once when the circuit is built, and then left alone."),
            draw(Figure::Kinds(K_POT), 2, "A slide potentiometer moves in a straight line instead of a circle. You know it from a mixing desk."),
            draw(Figure::Kinds(K_POT), 3, "And where a setting has to be exact, a multi-turn trimmer takes 25 turns to go from one end to the other."),
            draw(Figure::Kinds(K_POT_USE), 0, "It is used in two ways. With all three legs it is a voltage divider: the wiper picks off a share of the voltage across the two ends."),
            draw(Figure::Formula(&F_POT), 0, "That share is simply how far it has been turned."),
            draw(Figure::Formula(&F_POT), 1, "A third of the way round, on 9 V, gives 3 V."),
            draw(Figure::Kinds(K_POT_USE), 1, "With two legs, the wiper and one end, it is a resistor that you can change. That sets a current. Always put a fixed resistor in series, for the end of its travel, where it is 0 Ω."),
            draw(Figure::Table(&T_POT_PICK), 0, "To pick one, first its value. For a pin of a microcontroller to read, 10 kΩ is right. Much smaller wastes current. Much larger makes the reading unsteady."),
            draw(Figure::Table(&T_POT_PICK), 1, "Then its law. Linear, marked B, changes evenly: use it for settings. Logarithmic, marked A, starts slowly: the ear hears loudness that way, so it is for volume."),
            draw(Figure::Table(&T_POT_PICK), 3, "And mind its power. Most take a tenth of a watt. A potentiometer is for signals. It is never the dimmer of a lamp."),
            step("Here is one as a divider. The wheel of the mouse turns it, and the voltmeter follows the wiper.", "gscroll 8 0 150", "canvas"),
        ],
    },
    Tour {
        id: "crystal-kinds",
        title: "Crystals: the clock of a chip",
        gist: "Crystal, resonator and oscillator; the two 22 pF capacitors; which frequency, and why.",
        course: Course::Parts,
        cover: (Figure::Formula(&F_XTAL_LOAD), 4),
        start: Start::Example("pic"),
        steps: &[
            draw(Figure::Kinds(K_XTAL), 0, "A chip that counts time needs a clock. A crystal is a thin slice of quartz that rings at one exact frequency, like a tiny bell. It has two legs, and goes in either way round."),
            draw(Figure::Kinds(K_XTAL), 1, "The flat kind is the same slice in a smaller box. It has four pads, and two of them are the crystal."),
            draw(Figure::Kinds(K_XTAL), 2, "A ceramic resonator is cheaper and less exact. Its two capacitors are inside it, which is why it has three legs: the middle one goes to ground."),
            draw(Figure::Kinds(K_XTAL), 3, "And an oscillator module is a crystal with its circuit, in one can. Give it 5 V, and a finished clock comes out. It costs more, and needs no thought."),
            draw(Figure::Formula(&F_XTAL_LOAD), 0, "A bare crystal needs two small capacitors, one from each leg to ground. Their value comes from the crystal's datasheet."),
            draw(Figure::Formula(&F_XTAL_LOAD), 1, "The datasheet names a load capacitance. Often it is 18 pF."),
            draw(Figure::Formula(&F_XTAL_LOAD), 2, "From that, take away what the board and the legs of the chip add by themselves: about 5 pF."),
            draw(Figure::Formula(&F_XTAL_LOAD), 3, "Twice what is left: 26 pF."),
            draw(Figure::Formula(&F_XTAL_LOAD), 4, "The nearest value that is sold is 22 pF. That is why you see 22 pF beside nearly every crystal."),
            draw(Figure::Table(&T_XTAL_PICK), 0, "Which frequency? A watch crystal rings 32 768 times a second. Halve that fifteen times, and you have exactly one second."),
            draw(Figure::Table(&T_XTAL_PICK), 2, "11.0592 MHz looks odd. It is chosen because it divides exactly into the speeds of a serial port."),
            draw(Figure::Table(&T_XTAL_PICK), 4, "And 20 MHz is the fastest a PIC16F877A may be given."),
            draw(Figure::Formula(&F_TCY), 1, "The crystal sets the pace of everything. A PIC takes four of its beats for each instruction."),
            draw(Figure::Formula(&F_TCY), 3, "At 20 MHz an instruction takes 0.2 millionths of a second. That is five million instructions every second."),
            step("Here is the crystal, X1, with its two capacitors, on legs 13 and 14 of the chip. A program built for one crystal keeps wrong time on another: its delays are counted in instructions.", "select X1", "part:X1"),
        ],
    },
    Tour {
        id: "display-kinds",
        title: "Displays: which one for which job",
        gist: "An LED, seven segments, a character LCD or an OLED: what each shows, and what it costs in pins.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_DISPLAY), 3),
        start: Start::Example("display"),
        steps: &[
            draw(Figure::Kinds(K_DISPLAY), 0, "The simplest display is a single LED: one pin, on or off. For a yes or a no, nothing is better."),
            draw(Figure::Kinds(K_DISPLAY), 1, "Seven bars in the shape of an eight make any digit. A seven-segment display is bright and can be read from across a room. It takes a pin for every bar."),
            draw(Figure::Kinds(K_DISPLAY), 2, "A character LCD shows two rows of sixteen letters. It is cheap, and clear in daylight. In the dark it needs its backlight."),
            draw(Figure::Kinds(K_DISPLAY), 3, "An OLED has 128 by 64 points, each one its own tiny light. It can draw anything: letters of any size, a graph, a picture. And it needs only two pins."),
            draw(Figure::Table(&T_DISPLAY_PICK), 0, "To pick one, ask what must be shown. On or off: an LED. A number: seven segments. Words or a picture: an LCD or an OLED."),
            draw(Figure::Table(&T_DISPLAY_PICK), 1, "Then count your free pins. A display on the two-wire bus needs only two, however much it shows."),
            draw(Figure::Table(&T_DISPLAY_PICK), 2, "Where will it be read? In sunlight, an LCD is clearest. In the dark, an OLED or LEDs."),
            draw(Figure::Table(&T_DISPLAY_PICK), 3, "And on a battery, mind the current. An LCD with its backlight off takes one milliampere. An OLED takes ten or twenty, by how many of its points are lit."),
            step("This is the OLED. Four wires: two for its supply, and two for everything it is told. Select it to see its picture large.", "select DS1", "panel"),
            step("How two wires can carry a whole picture is the lesson called A display on two wires, on the shelf of boards and chips.", "", "top"),
        ],
    },
    Tour {
        id: "sensor-kinds",
        title: "Sensor modules: what comes out of them",
        gist: "A resistance, a voltage, a yes or no, or numbers on a bus; and the infrared pair.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_IR), 2),
        start: Start::Example("ir"),
        steps: &[
            draw(Figure::Kinds(K_SENSOR_OUT), 0, "A sensor turns something in the world into something a circuit can read. Sensors differ most in what comes out of them. The simplest is only a resistance that changes."),
            draw(Figure::Kinds(K_SENSOR_OUT), 1, "An analogue module gives a voltage that follows what it measures. One wire to an analogue pin, and the program reads a number."),
            draw(Figure::Kinds(K_SENSOR_OUT), 2, "A digital module has decided already. Inside it is a comparator, and a small screw sets the point where it changes over. One pin: high or low."),
            draw(Figure::Kinds(K_SENSOR_OUT), 3, "And some sensors are whole chips. They measure, do the sums, and answer in numbers over the two-wire bus."),
            draw(Figure::Table(&T_SENSOR_PICK), 1, "To pick one, begin with what must be measured, and over what range. A thermistor made for a room is of no use in an oven."),
            draw(Figure::Table(&T_SENSOR_PICK), 2, "Then what your program needs. To know how bright or how far, it needs a number: analogue, or a bus. To know only whether something is there, yes or no will do."),
            draw(Figure::Table(&T_SENSOR_PICK), 3, "And the supply. A module made for 3.3 V is harmed on a 5 V board. One made for 5 V does not work on 3.3 V."),
            draw(Figure::Kinds(K_IR), 0, "Infrared sensors work in pairs. An infrared LED sends light that the eye cannot see."),
            draw(Figure::Kinds(K_IR), 1, "A phototransistor catches it. Its black case lets infrared through, and keeps daylight out."),
            draw(Figure::Kinds(K_IR), 2, "The receiver of a remote control has three legs, and hears only infrared that flashes 38 000 times a second. So sunlight and lamps cannot fool it."),
            step("This circuit is an obstacle sensor of the yes-or-no kind, built from its parts: the pair, a comparator, and the screw that sets how near is near.", "", "canvas"),
            step("Now something comes near it. The voltage from the pair falls, crosses the setting, and the light comes on.", "set IR1=0.8", "part:LED1"),
        ],
    },
    Tour {
        id: "regulator",
        title: "The regulator with three legs",
        gist: "What a 7805 holds, what it needs above its output, and why the volts it takes away must go somewhere.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_REG_LEGS), 3),
        start: Start::Example("regulator"),
        steps: &[
            draw(Figure::Kinds(K_REG_LEGS), 1, "A chip wants a steady 5 V, and what there is, is an adapter of 12 V, or a battery that sags. A regulator with three legs stands between them. In goes whatever there is, and out come 5 V."),
            draw(Figure::Kinds(K_REG_LEGS), 2, "It asks for one thing: its input must stay about 2 V above its output. Below that it cannot hold on, and the output follows the input down."),
            draw(Figure::Kinds(K_REG_LEGS), 3, "And it has a price. All of the current flows through it, and the volts it takes away are turned into heat."),
            draw(Figure::Working(W_REG_HEAT), 2, "From 12 V down to 5 V it drops 7 V. At the 13 mA of a small light that is a tenth of a watt: nothing."),
            draw(Figure::Working(W_REG_HEAT), 4, "At half an ampere it is three and a half watts. A bare case rises 65 degrees for each watt: far too hot. It needs a heat sink, or less to drop."),
            draw(Figure::Table(&T_REG_PICK), 2, "So a regulator is chosen by two numbers: how much it needs above its output, and how much current it gives. The small 78L05 is for a tenth of an ampere. A low-dropout kind holds 5 V from a battery of 5.5."),
            step("Here is a 7805 on an adapter of 12 V. The first trace is what goes in, the second what comes out: 5 V.", "", "scope"),
            step("The adapter is taken down to 6 V. Six is less than seven: the regulator lets go, and its output is two volts under its input.", "set BT1=6", "scope"),
            step("Back to 12 V, and the switch is closed: half an ampere now, and three and a half watts in a bare case. Seen as heat, it shuts itself down, cools, and starts again.", "set BT1=12; set SW1=1; view thermal", "canvas"),
            step("That is what its protection is for. The answer of a design is a heat sink, or an adapter of 9 V in place of 12: then it drops 4 V, and burns 2 W.", "set SW1=0; view schematic", "canvas"),
        ],
    },
    Tour {
        id: "timer-555",
        title: "The 555: a timer in eight legs",
        gist: "Two comparators, a latch and a switch round one capacitor, and the two resistors that set its pace.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_555_IN), 3),
        start: Start::Example("timer"),
        steps: &[
            draw(Figure::Kinds(K_555_IN), 0, "Something is to blink, beep or wait, and there is no board to program. For fifty years the answer has been a chip with eight legs: the 555. It is a timer made of three simple parts."),
            draw(Figure::Kinds(K_555_IN), 1, "Two comparators watch one voltage, that of a capacitor outside the chip. One speaks when it rises above two thirds of the supply, the other when it falls below one third."),
            draw(Figure::Kinds(K_555_IN), 3, "A latch remembers which of them spoke last. When the upper one has, a switch empties the capacitor. When the lower one has, the switch lets go, and the capacitor fills again. So the chip swings by itself."),
            draw(Figure::Working(W_555_TIME), 2, "The capacitor fills through two resistors, and empties through one of them. So the output is high for 0.69 times both resistors times the capacitor, and low for 0.69 times the second one alone."),
            draw(Figure::Working(W_555_TIME), 4, "With 10 kΩ, 68 kΩ and 10 µF that is 0.54 seconds high and 0.47 low: one blink a second. In one formula: 1.44, over the first resistor plus twice the second, times the capacitor."),
            step("Here it is. The first trace is the output, which lights the LED. The second is the capacitor: a sawtooth between one third and two thirds of the 9 V.", "", "scope"),
            draw(Figure::Working(W_555_TONE), 1, "To change the pace, change the capacitor. A hundred times smaller is a hundred times faster: 99 Hz, which is a tone."),
            step("C1 is made 100 nF. The LED now flickers too fast to see, and looks half bright. Put a buzzer where the LED is, and you hear the tone.", "set C1=100n", "scope"),
            step("Back to 10 µF. Select the timer, and read what it is doing right now. Change R2, and both halves of the blink grow longer or shorter.", "set C1=10u; select U1", "now"),
        ],
    },
    Tour {
        id: "relay-diode",
        title: "The relay, and the diode across its coil",
        gist: "A switch worked by a magnet, the three ends of its contact, and what its coil does when it is let go.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_RELAY_IN), 3),
        start: Start::Example("relay"),
        steps: &[
            draw(Figure::Kinds(K_RELAY_IN), 1, "A relay is a switch that is worked by a magnet. A coil of thin wire becomes a magnet when current flows through it, and the magnet pulls a contact across."),
            draw(Figure::Kinds(K_RELAY_IN), 3, "The contact has three ends. COM is joined to NC while the coil is off, and to NO while it is on. What the contact switches is another circuit altogether: it shares no wire with the coil."),
            draw(Figure::Working(W_RELAY_DRIVE), 2, "The coil of the small blue relay takes 71 mA at 5 V. A transistor switches it, and 4 mA into its base are plenty."),
            step("Here it is. The button SW1 feeds the base of the transistor Q1 through R1. The lamp on the right has a battery of its own, 12 V, and touches nothing of the left.", "", "canvas"),
            step("The button is held. The transistor closes, the coil takes about 70 mA, the contact goes over, and the lamp lights.", "set SW1=1", "part:LA1"),
            draw(Figure::Working(W_RELAY_DRIVE), 3, "Now the button is to be let go. A coil does not let its current stop. Its voltage is its inductance times how fast the current changes, and a transistor cuts the current off at once."),
            step("It is let go. The current of the coil circles through the diode D1 until it has died away. The trace is the collector of the transistor: it rises to the supply, and no further.", "set SW1=0", "scope"),
            step("Now the same without the diode. D1 is taken out, and the button is pressed again. The lamp lights as before: while the coil is on, the diode does nothing.", "select D1; key Delete; set SW1=1", "part:LA1"),
            step("It is let go. With no way round, the coil drives the collector far above the 40 V this transistor stands, and it does not survive. That is what the diode across every coil is for.", "set SW1=0", "part:Q1"),
        ],
    },
    Tour {
        id: "comparator",
        title: "The comparator: which of two is higher",
        gist: "Two inputs, one answer, an output that can only pull down, and why it is not an op-amp.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_CMP), 3),
        start: Start::Example("threshold"),
        steps: &[
            draw(Figure::Kinds(K_CMP), 0, "A night light with one transistor fades in as dusk falls: half dark, half lit. Often a circuit must make up its mind. A comparator does that. It looks at two voltages and says one thing: which of them is higher."),
            draw(Figure::Kinds(K_CMP), 1, "Its two inputs are marked plus and minus. While plus is above minus, its output is let go. The moment plus falls below minus, the output is pulled to ground. There is nothing in between."),
            draw(Figure::Kinds(K_CMP), 2, "The output of this kind is a transistor to ground and nothing else: an open collector. It can pull down, and it cannot push up. A resistor to the supply does that, or the load itself, as the LED will here."),
            draw(Figure::Kinds(K_CMP), 3, "And it is fine. Two thousandths of a volt between its inputs send it fully one way. Inside it is an amplifier with a gain of two hundred thousand, and nothing to hold it back."),
            draw(Figure::Table(&T_CMP_VS), 2, "An op-amp looks the same in a drawing, and is made for the opposite: to stay in between. Driven to one end, it is slow to come back. For a yes or a no, take a comparator. The LM393 holds two of them in eight legs."),
            step("Here is one. Its plus input hangs on the light sensor: 4.6 V in a bright room. Its minus input hangs on the knob: 2.5 V. Plus is above minus, the output is let go, and the LED is dark.", "select U1", "now"),
            step("The room goes dark. The plus input falls to 1.9 V, below the 2.5 V of the knob, and the output is pulled down to an eighth of a volt. The LED lights with 8.8 mA, all at once.", "set LDR1=5", "part:LED1"),
            work(W_CMP_LED, 3, "Those 8.8 mA are a sum like that of any LED. Of the 5 V, the LED keeps 1.96 V and the output 0.13 V. The rest lies across R2, 330 ohms.", "", "part:R2"),
            step("Now the light comes back, a little: 12 lux. The inputs were level at 10. A hair above that, and the LED is dark again. The next lesson follows this circuit part by part.", "set LDR1=12", "part:LED1"),
        ],
    },
    Tour {
        id: "ex-threshold",
        title: "A comparator that decides, part by part",
        gist: "A light sensor, a knob, a comparator and an LED: where the line lies, and how the knob moves it.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_CMP), 1),
        start: Start::Example("threshold"),
        steps: &[
            step("This circuit switches a light on when it gets dark, and it does it all at once. Let us go through it part by part, from the left.", "", "canvas"),
            step("The battery gives 5 V. Everything else hangs between its two rails.", "", "part:BT1"),
            work(W_THR_DIV, 2, "The light sensor and R1 divide those 5 V. In a bright room the sensor is under a thousand ohms, most of the voltage lies across R1, and the plus input is at 4.58 V.", "", "part:LDR1"),
            step("The knob is a divider too. Halfway, it puts 2.5 V on the minus input. That is the line the light has to cross.", "", "part:RV1"),
            work(W_THR_DIV, 4, "Where is that line, in light? The inputs are level when the sensor is as large as R1: 10 kΩ. This sensor is that at 10 lux: late dusk.", "", "part:U1"),
            step("The comparator holds the two against each other. Plus above minus: it lets its output go, and no current can flow through R2 and the LED. They hang from the supply and end in the air.", "select U1", "now"),
            step("Dusk. At 5 lux the plus input is under the minus input, the output is pulled to ground, and R2 and the LED have their circuit: 8.8 mA.", "set LDR1=5", "part:LED1"),
            work(W_THR_KNOB, 3, "Should it come on earlier, while there is still light? Turn the knob. At a tenth of its way it puts 4.5 V on the minus input, and the line is at 1.11 kΩ: about 230 lux.", "set LDR1=300; set RV1=0.1", "part:RV1"),
            step("The room is at 200 lux, a lit room in the evening, and the light is on already. One knob says how dark is dark: that is what a comparator adds to a sensor.", "set LDR1=200", "part:LED1"),
        ],
    },
    Tour {
        id: "bridge-rectifier",
        title: "The bridge rectifier: four diodes in one case",
        gist: "Both halves of the wave, turned the same way round: what it costs, and the two numbers it is bought by.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_RECT_BRIDGE), 3),
        start: Start::Example("supply"),
        steps: &[
            draw(Figure::Kinds(K_RECT_BRIDGE), 0, "The mains goes back and forth sixty times a second. A circuit wants current that goes one way. One diode lets the forward half through and throws the other half away. Four diodes in a ring use both."),
            draw(Figure::Kinds(K_RECT_BRIDGE), 2, "They are sold as one part with four legs. Two are marked with a wave: there the alternating voltage goes in, either way round. Two are marked plus and minus: there it comes out, always the same way round."),
            draw(Figure::Kinds(K_RECT_BRIDGE), 3, "In each half wave the current passes two of the four diodes, one on its way out and one on its way back. Each keeps about 0.8 V. So a bridge costs 1.6 V, whatever it carries."),
            draw(Figure::Working(W_BRIDGE_PEAK), 3, "What comes out rises to the peak of the wave, less those two diodes. The peak of a sine is 1.41 times what a meter calls its voltage. From this transformer, that makes 17.9 V."),
            draw(Figure::Table(&T_BRIDGE_PICK), 3, "A bridge is bought by two numbers. The current it carries: take twice what the circuit draws, for it flows in short, tall pulses. And the voltage it stands backwards: well above the peak."),
            step("Here is one, behind a transformer. The first trace is what it puts on the capacitor C1: 16 V with a ripple, a hundred and twenty times a second. Both halves of the wave are used.", "", "scope"),
            step("Select the bridge. 265 mA flow through it, though the circuit behind takes only 125. The capacitor is filled in short pulses near each peak, and they are tall.", "select BR1", "now"),
            step("It turns a fifth of a watt into heat doing so, and is at 33 degrees. A bridge for 1.5 A, as this one is, has room to spare here. That is how it should be.", "", "part:BR1"),
        ],
    },
    Tour {
        id: "transformer",
        title: "The transformer: volts for amperes",
        gist: "Two windings and no wire between them: what the turns do, what passes, and why it gives more than its label says.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_TRAFO), 3),
        start: Start::Example("supply"),
        steps: &[
            draw(Figure::Kinds(K_TRAFO), 0, "A transformer is two coils of wire on one core of iron. Current in the first makes a magnetic field in the iron, and the field makes a voltage in the second. No wire joins the two."),
            draw(Figure::Kinds(K_TRAFO), 1, "Only a field that changes makes a voltage. So a transformer passes alternating current and nothing else: on a battery it is a short circuit that gets hot. What it does to the voltage is set by its turns."),
            draw(Figure::Kinds(K_TRAFO), 2, "Sixteen times fewer turns on the second coil: a sixteenth of the voltage. Nothing is given away. What the far side gains in current it has lost in voltage: volts times amperes stay the same, less a little heat."),
            draw(Figure::Kinds(K_TRAFO), 3, "And the far side does not touch the mains. A hand on its 12 V is a hand on 12 V. That is why almost everything that is plugged into a wall begins with a transformer."),
            step("Here is one, for 220 V on one side and 12 V on the other, with its fuse before it. Select the bridge behind it: 13.5 V arrive there, not 12. A transformer is named by what it gives at its full current.", "select BR1", "now"),
            draw(Figure::Working(W_TRAFO), 2, "With nothing drawn at all, it gives 13.8 V. That tells its turns: 220 to 13.8 is 15.9 to one."),
            draw(Figure::Working(W_TRAFO), 4, "The bridge takes 265 mA. Through the turns, that is 16.7 mA from the mains. And 16.3 mA more flow whether anything is connected or not: they magnetise the iron. That is why a wall adapter is warm with nothing plugged in."),
            step("Select the transformer: 22.7 mA from the mains. That is less than the two together, for they are not in step. And a fifth of a watt stays in it as heat.", "select T1", "now"),
        ],
    },
    Tour {
        id: "ex-supply",
        title: "A supply from the wall, part by part",
        gist: "Fuse, transformer, bridge, capacitor, regulator: five jobs in a row, and what the size of the capacitor decides.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_RECT_BRIDGE), 2),
        start: Start::Example("supply"),
        steps: &[
            step("From 220 V that go back and forth to a steady 12 V: five parts in a row, each with one job. Let us follow the current from the wall.", "", "canvas"),
            step("The generator on the left is the wall socket: 220 V, sixty times a second. The first thing after it is a fuse. Should anything behind it fail, the fuse gives way and nothing else burns.", "", "part:F1"),
            step("The transformer brings the 220 V down to about 13, and parts the circuit from the mains. From here on, nothing is dangerous to touch.", "", "part:T1"),
            step("The bridge turns both halves of the wave the same way round. What leaves it rises to 18 V and falls to nothing, a hundred and twenty times a second: one way, and far from steady.", "", "part:BR1"),
            work(W_SUPPLY_RIPPLE, 2, "The large capacitor is the tank. It is filled at each peak and feeds the circuit in between. While it does, it sags: by the current, over twice the mains frequency times its size. One volt here.", "", "part:C1"),
            work(W_SUPPLY_RIPPLE, 4, "That sag is why the regulator comes next, and why it can work. It needs 2 V more than the 12 it gives. The tank holds 16.4 V on average, and never falls to 14.", "", "part:U1"),
            step("So the output is 12 V with no ripple at all: the second trace is flat. The small capacitor C2 behind the regulator keeps it steady when the load changes quickly.", "", "scope"),
            work(W_SUPPLY_HEAT, 3, "What does it cost? Two watts go into the regulator, and 1.44 W come out to the load. Six tenths of a watt stay in it as heat: it is at 57 degrees with no heat sink, which it stands.", "select U1", "part:U1"),
            step("Now the tank is made ten times smaller: 100 µF. It sags ten times as deep, below what the regulator needs, and the output dips with every hump of the mains. The size of that capacitor is not a detail.", "set C1=100u", "scope"),
            step("Back to 1000 µF, and the output is flat again. The rule of thumb for such a supply: a thousand microfarads for each half ampere.", "set C1=1000u", "scope"),
        ],
    },
    Tour {
        id: "fuse",
        title: "The fuse: the part that is meant to fail",
        gist: "Fast and slow, a current and a voltage, and what a burnt fuse is telling you.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_FUSE), 3),
        start: Start::Example("fuse"),
        steps: &[
            draw(Figure::Kinds(K_FUSE), 0, "Every circuit has a weakest piece. When too much current flows, that piece burns. A fuse makes sure which piece it is: a thin wire in a glass tube, made to melt at a current that is printed on its cap."),
            draw(Figure::Kinds(K_FUSE), 2, "They come fast and slow. A fast one, marked F, melts within a few milliseconds. A slow one, marked T, lets a short rush pass: a cold lamp, a motor that starts and a transformer all take several times their current for a moment."),
            draw(Figure::Kinds(K_FUSE), 3, "It has a voltage too: the most it can break. When its wire melts, the gap must not be bridged by a spark. A fuse for a car is not a fuse for the mains."),
            work(W_FUSE, 1, "Here two lamps hang behind a fuse of 1 A. The small one is lit, and takes 0.42 A. The fuse carries that all day.", "", "part:F1"),
            work(W_FUSE, 3, "The large lamp behind the switch would take 1.75 A more. Together that is 2.17 A: over twice what the fuse is made for.", "", "part:LA2"),
            step("The switch is closed. The fuse melts at once, and both lamps are dark. It says why: 3 A went through it, for a cold lamp takes more than its share in the first moment.", "set SW1=1", "part:F1"),
            work(W_FUSE, 4, "A burnt fuse is a message. Before another goes in, find what took so much. Here it was a lamp too many, so the fuse must be larger: 5 A, the next size above 2.17, and the wires must carry that.", "set F1=F5A", "part:F1"),
            step("Both lamps burn, and 2.2 A flow through a fuse that would let 5 pass. A fuse protects the wire, not the lamp. Choose it above what flows when all is well, and below what the thinnest wire stands.", "", "part:LA2"),
        ],
    },
    Tour {
        id: "jfet",
        title: "The JFET: a channel that a voltage closes",
        gist: "On by itself, shut by a voltage on its gate, and no current into that gate at all.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_JFET), 3),
        start: Start::Example("jfet"),
        steps: &[
            draw(Figure::Kinds(K_JFET), 1, "A transistor of the usual kind is off until it is told to conduct. A JFET is the other way round. Between its drain and its source lies a channel that conducts by itself, with nothing on its gate at all."),
            draw(Figure::Kinds(K_JFET), 2, "The gate closes it. Take the gate below the source, and the channel narrows. At a voltage called the pinch-off, 1.5 V for this one, it is shut."),
            draw(Figure::Kinds(K_JFET), 3, "And the gate takes no current to do so: it is a diode that is kept the wrong way round. That is why the first stage of a guitar amplifier, of a microphone and of a voltmeter is so often a JFET. It loads nothing."),
            work(W_JFET, 1, "Here is one, with a meter in its drain. Its gate is at the voltage of its source, and 3.2 mA flow: all that this JFET lets through, whatever the battery.", "", "part:AM1"),
            work(W_JFET, 2, "The knob takes the gate down to 0.75 V below the source: half way to pinch-off. The current does not halve. It falls to a quarter: the channel closes by the square.", "set RV1=0.75", "part:AM1"),
            work(W_JFET, 3, "At 1.2 V below, four fifths of the way, there is a twenty-fifth left: an eighth of a milliampere.", "set RV1=0.6", "part:AM1"),
            work(W_JFET, 4, "And at 1.5 V it is shut: the meter reads nothing. Through all of this, no current went into the gate. A voltage alone did the steering.", "set RV1=0.5", "part:Q1"),
            step("Back to the gate at the source, and the battery is taken down from 9 V to 6. The meter hardly moves: 3.1 mA. A JFET with its gate tied to its source is the simplest current source there is.", "set RV1=1; set BT1=6", "part:AM1"),
        ],
    },
    Tour {
        id: "thyristor",
        title: "The thyristor: a switch that holds itself on",
        gist: "One touch on its gate starts it, nothing on its gate stops it, and what does.",
        course: Course::Parts,
        cover: (Figure::Kinds(K_SCR), 3),
        start: Start::Example("latch"),
        steps: &[
            draw(Figure::Kinds(K_SCR), 1, "A transistor conducts for as long as its base is fed. A thyristor needs to be told once. A few milliamperes into its gate, for an instant, and it switches on between anode and cathode."),
            draw(Figure::Kinds(K_SCR), 2, "Then it holds itself on. The gate may be let go, or even pulled down: it has no more say. Inside are two transistors, each feeding the base of the other."),
            draw(Figure::Kinds(K_SCR), 3, "Only one thing stops it: its current falling to nothing. On a battery, something has to break the circuit. On the mains the current passes through nothing a hundred and twenty times a second, by itself. That is how a dimmer uses it."),
            step("Here is one, with a lamp on its anode. The switch SW1 is closed, and the lamp is dark: the thyristor blocks all 12 V.", "select Q1", "now"),
            work(W_SCR, 1, "The button SW2 is pressed. Through R1, 10.7 mA flow into the gate: fifty times what this thyristor needs. It switches on, and the lamp lights.", "set SW2=1", "part:LA1"),
            step("The button is let go. Nothing changes: the lamp stays lit. The thyristor carries the 0.4 A of the lamp, and that current is what keeps it on.", "set SW2=0", "part:LA1"),
            work(W_SCR, 3, "While on, it keeps 1.1 V for itself: more than a transistor that is switched hard on. At 0.4 A that is under half a watt. At 10 A it would be eleven, and it would sit on a heat sink.", "select Q1", "now"),
            step("Now SW1 is opened. The current falls to nothing, and the lamp goes dark.", "set SW1=0", "part:SW1"),
            step("SW1 is closed again, and the lamp stays dark. The thyristor has let go, and waits for the next press of the button. That is how an alarm remembers that it was set off.", "set SW1=1", "part:LA1"),
        ],
    },
    Tour {
        id: "motor-figures",
        title: "A motor and the figures it is sold with",
        gist: "Five figures on a page, the straight line between free and held, and which of them to read first.",
        course: Course::Parts,
        cover: (Figure::Table(&T_MOTOR_FIGS), 4),
        start: Start::Example("motor"),
        steps: &[
            draw(Figure::Table(&T_MOTOR_FIGS), 1, "A motor is sold with five figures. The first is its voltage: 6 V for this yellow gear motor. The second is how fast it turns on that voltage with nothing on its shaft: 200 turns a minute."),
            draw(Figure::Table(&T_MOTOR_FIGS), 2, "With nothing on its shaft it still takes 0.16 A. That is what its brushes, its bearings and its gears rub away."),
            draw(Figure::Table(&T_MOTOR_FIGS), 4, "The last two are for a shaft that is held still. Then it takes all it can, 1.5 A, and pushes as hard as it can: 0.8 kilogram at one centimetre from the shaft. A motor that is held burns in the end."),
            draw(Figure::Working(W_MOTOR), 1, "The stall current tells its winding: 6 V at 1.5 A are 4 ohms. Everything between free and held lies on a straight line. The more it has to push, the slower it turns and the more it takes."),
            step("Here it is, switched fully on, with nothing on its shaft. Select it: it turns at 94 per cent of its free speed and takes 0.16 A. The battery is a little under its 6 V, and that is the missing six.", "set VG1=duty:99; select M1", "now"),
            work(W_MOTOR, 2, "A load is put on its shaft: a quarter of what would stall it. The sum says half an ampere, and so does the meter. It turns at 61 per cent. The battery, with 1.5 ohms of its own, is down to 5.2 V.", "set M1=load:25", "now"),
            step("Half of what stalls it: 0.8 A, and it crawls at 27 per cent. More current, less speed. Its heat is greatest about here: 2.7 W go into a motor the size of a thumb.", "set M1=load:50", "now"),
            work(W_MOTOR, 3, "And held still: over an ampere, all of it heat, and the battery sags to 4.5 V. Whatever switches a motor must stand its stall current, not its free one. That is the figure to read first.", "set M1=held:1", "now"),
            step("Let go, it runs free again. A motor is chosen so that its work lies near a quarter of what stalls it. There it is fast, takes little, and stays cool.", "set M1=held:0; set M1=load:0", "part:M1"),
        ],
    },
    Tour {
        id: "motor-pulses",
        title: "A motor on pulses, and the diode beside it",
        gist: "On and off five hundred times a second: what the motor makes of it, two resistors at a gate, and what the diode saves.",
        course: Course::Parts,
        cover: (Figure::Table(&T_MOTOR_DUTY), 4),
        start: Start::Example("motor"),
        steps: &[
            step("A pin of a board cannot be half on. To run a motor slowly, it is switched fully on and fully off, hundreds of times a second, and what counts is how much of the time it is on. Here a generator does what the pin would do.", "", "part:VG1"),
            step("The MOSFET Q1 is the switch. A pin gives 20 mA. The motor takes eight times that, and ten times more as it starts. So the pin only tells the MOSFET, and the MOSFET carries the current.", "", "part:Q1"),
            work(W_PWM_GATE, 2, "Two resistors belong to it. R1 keeps the pin from being asked for too much in the instant the gate fills. R2 holds the gate down while the board starts up and its pin drives nothing: without it, the motor might run by itself.", "", "part:R2"),
            step("The pulses are on for a fifth of the time. The motor turns at 29 per cent of its free speed.", "set VG1=duty:20; select M1", "now"),
            step("On for two fifths: 64 per cent. That is more than twice as fast. Between pulses the wheel runs on by itself, and a motor with nothing to push hardly slows down.", "set VG1=duty:40", "now"),
            draw(Figure::Table(&T_MOTOR_DUTY), 4, "Here is the whole of it, measured. The first steps do the most. With a load on the shaft the line straightens, and that is why a robot is tuned on its wheels, not on the bench."),
            step("Now the diode. Each time Q1 opens, the current of the winding cannot stop at once. It circles through D1 until it has died away. The trace of the drain rises to the 6 V of the battery, and no further.", "set VG1=duty:60; select D1", "scope"),
            step("D1 is taken out. At the very next pulse the winding drives the drain to over 200 V. Q1 stands 55, and it is gone. A diode across every motor, relay and coil, its bar towards the plus: no cheaper part saves so much.", "select D1; key Delete", "part:Q1"),
        ],
    },
    Tour {
        id: "ex-servo",
        title: "A knob and a servo, part by part",
        gist: "From a voltage to a number, from the number to an angle, from the angle to a pulse: and why the servo has cells of its own.",
        course: Course::Parts,
        cover: (Figure::Working(W_KNOB_SERVO), 5),
        start: Start::Example("servo"),
        steps: &[
            step("A knob in the hand, and a servo that follows it. Between them, a board that reads the one and tells the other. Let us go through it part by part.", "", "canvas"),
            step("The knob is a divider across the 5 V of the board. Its middle leg goes to the pin A0, and carries a voltage between nothing and 5 V: where the knob is.", "", "part:RV1"),
            work(W_KNOB_SERVO, 2, "The board turns that voltage into a number between 0 and 1023. At a quarter of its way the knob gives 1.25 V, and the board reads 255.", "set RV1=0.25", "part:A1"),
            work(W_KNOB_SERVO, 5, "The sketch stretches that number onto the 180 degrees of the servo with one word, map. It makes 44 degrees, and the Servo library makes the pulse for it: 997 millionths of a second, fifty times a second.", "select A1", "its-program"),
            step("The servo has three wires. The orange one is its signal, on pin 9. Select it: its panel says how long the last pulse was, and where the horn stands: at 44 degrees.", "select SV1", "now"),
            step("Its red wire does not go to the board. The servo has cells of its own, 6 V, and only the grounds are joined: the signal needs a ground to be measured against. A servo that is fed by the board pulls it down at every move.", "", "part:BT1"),
            step("The knob is turned to three quarters, and the horn follows to 134 degrees. The board reads its knob and writes the angle fifty times a second. The two can never be apart for long.", "set RV1=0.75", "part:SV1"),
            step("Now a hand holds the horn, and the knob asks for more. The servo pushes with all it has: three quarters of an ampere from its cells, and four watts of heat in a case the size of a matchbox. Let go soon.", "set SV1=held:1; set RV1=0.9", "now"),
            step("It is let go, and goes where it was told. That is all a servo does, and all a sketch has to say to it is an angle.", "set SV1=held:0", "part:SV1"),
        ],
    },
    Tour {
        id: "night-light",
        title: "Build a night light: a light sensor module",
        gist: "Sense, decide, act: six parts, three sums, and an LED that comes on at dusk.",
        course: Course::Build,
        cover: (Figure::Kinds(K_NIGHT), 2),
        start: Start::Example("night"),
        steps: &[
            draw(Figure::Kinds(K_NIGHT), 0, "Every sensor module has three jobs: sense, decide, act. In a night light, a light sensor does the sensing. It is an LDR: a resistor that light opens."),
            draw(Figure::Kinds(K_NIGHT), 1, "A transistor decides. It switches on when its base reaches about 0.7 V."),
            draw(Figure::Kinds(K_NIGHT), 2, "And an LED acts, with the resistor that protects it. Now the sums, one job at a time, starting at the end."),
            work(W_NIGHT_LED, 1, "The LED. A white one keeps about 3 V, and 15 mA is plenty.", "", "part:LED1"),
            work(W_NIGHT_LED, 2, "Its resistor has what is left of the 9 V: less the LED, less 0.2 V across the transistor. At 15 mA, that is 387 Ω.", "", "part:R2"),
            work(W_NIGHT_LED, 3, "The next size that is sold is 470 Ω. That gives 12 mA: bright enough.", "", "part:R2"),
            work(W_NIGHT_BASE, 1, "Next, the transistor. To switch it fully on, give its base a fiftieth of the LED current: a quarter of a milliamp.", "", "part:Q1"),
            work(W_NIGHT_BASE, 2, "That current comes through R1, from 9 V down to the 0.7 V of the base. So R1 is 33 kΩ.", "", "part:R1"),
            work(W_NIGHT_DARK, 1, "Last, the sensor. It sits between the base and ground, and steals R1's current. The transistor comes on only when the voltage across the sensor reaches 0.65 V.", "", "part:LDR1"),
            work(W_NIGHT_DARK, 2, "At that moment a quarter of a milliamp flows through R1, and all of it goes on through the sensor.", "", "part:R1"),
            work(W_NIGHT_DARK, 3, "0.65 V at a quarter of a milliamp: the sensor must be 2.6 kΩ.", "", "part:LDR1"),
            work(W_NIGHT_DARK, 4, "This LDR is 2.6 kΩ at about 70 lux: a dim room. Darker than that, and the light comes on.", "", "part:LDR1"),
            step("Now run it. The room is bright: 300 lux. The sensor is under a thousand ohms, the base is held near zero, and the LED is off.", "select LDR1", "values"),
            step("Dusk falls. At 20 lux the sensor is 6 kΩ, the base reaches 0.7 V, and the LED lights.", "set LDR1=20", "part:LED1"),
            step("Should it come on earlier, while there is still some light? Make R1 smaller. Later? Make it bigger. That one resistor decides how dark, dark is.", "", "part:R1"),
            step("In 3D, the sensor is the disc with the snaking track. This is a module you can build on a breadboard tonight.", "view 3d", "canvas"),
        ],
    },
    Tour {
        id: "thermometer",
        title: "Build a thermometer: a thermistor and one resistor",
        gist: "Temperature into volts, and volts back into temperature: the sums a chip does.",
        course: Course::Build,
        cover: (Figure::Working(W_THERMO_BACK), 4),
        start: Start::Example("thermo"),
        steps: &[
            draw(Figure::Kinds(K_SENSORS), 1, "A thermistor is a resistor that heat opens. This one is 10 kΩ at 25 °C. To make a thermometer of it, it needs one more part: a fixed resistor."),
            step("Here they are, in a row across 5 V. The meter reads the voltage between them.", "", "canvas"),
            work(W_THERMO, 1, "At 25 °C the thermistor is 10 kΩ, the same as the resistor above it.", "", "part:TH1"),
            work(W_THERMO, 2, "The divider gives the thermistor its share of the 5 V: half. 2.5 V, as the meter says.", "", "canvas"),
            work(W_THERMO, 3, "Now warm it to 50 °C. Its resistance falls to 3.6 kΩ.", "set TH1=50", "part:TH1"),
            work(W_THERMO, 4, "Its share of the 5 V falls with it, to 1.32 V. Warmer means a lower voltage.", "", "canvas"),
            work(W_THERMO_BACK, 1, "A microcontroller does this sum backwards. It reads 1.32 V, and must find the temperature.", "", "canvas"),
            work(W_THERMO_BACK, 2, "First the resistance, from the divider turned round: 3.6 kΩ.", "", "part:TH1"),
            work(W_THERMO_BACK, 3, "Then the thermistor's own formula, turned round. B is 3950, from its datasheet. It gives one over the temperature, in kelvin.", "", "part:TH1"),
            work(W_THERMO_BACK, 4, "323 kelvin. Take away 273: 50 °C. Those two lines are all the code a thermometer needs.", "", "canvas"),
            step("Select the thermistor and move its temperature, or point at it and roll the mouse wheel. The meter follows.", "select TH1", "values"),
            step("Why 10 kΩ for the fixed resistor? Because the voltage moves most where the two are equal. Choose it equal to the sensor at the temperature you care about.", "", "part:R1"),
        ],
    },
    Tour {
        id: "ir-how",
        title: "Infrared: light you cannot see",
        gist: "An LED that sends it, a transistor that catches it, and what comes back from a thing in front.",
        course: Course::Build,
        cover: (Figure::Reflect, 1),
        start: Start::Example("ir"),
        steps: &[
            draw(Figure::Reflect, 0, "Infrared is light with a wave a little longer than red. Your eye cannot see it, but an LED can make it and a transistor can catch it. With nothing in front, it goes out and is gone."),
            draw(Figure::Reflect, 1, "Put something in front, and some of the light comes back. The eye of the sensor sits beside the LED, looking the same way, and catches it."),
            draw(Figure::Reflect, 2, "The nearer the thing, the more comes back. White paper sends back most. Black swallows nearly all of it: that is how a robot tells a black line from a white floor."),
            draw(Figure::Reflect, 3, "A sensor that must only say whether something is there compares what comes back with a threshold. Above it: seen. Below it: clear."),
            draw(Figure::Kinds(K_IR), 0, "The LED is the kind that is in a remote control. It keeps 1.2 V for itself, and likes 20 mA."),
            draw(Figure::Kinds(K_IR), 1, "The eye is a phototransistor: a transistor whose base is light. More light, more current through it."),
            step("In Kislap the two come as one part, as they do in the sensor called TCRT5000. Its upper half is the LED, its lower half the eye.", "select IR1", "part:IR1"),
            step("The slider in its panel is how near something is. Nothing is there now, so no current flows through the eye.", "", "values"),
            step("Now something comes near. Current flows through the eye, and the yellow trace, the voltage above it, falls.", "set IR1=0.7", "scope"),
            step("Daylight has infrared in it too. That is why these sensors work badly in the sun, and why a remote control flashes its light instead of leaving it on.", "set IR1=0", ""),
        ],
    },
    Tour {
        id: "ir-module",
        title: "Build an infrared obstacle sensor",
        gist: "The module robots carry, from its parts: every resistor worked out, and the screw that sets how near is near.",
        course: Course::Build,
        cover: (Figure::Kinds(K_IR_JOBS), 3),
        start: Start::Example("ir"),
        steps: &[
            draw(Figure::Kinds(K_IR_JOBS), 3, "The obstacle sensor that robots carry is four small jobs in a row. Send light. Catch what comes back. Decide whether that is enough. And say so."),
            step("Here it is, built from its parts. First the sending: an infrared LED, the upper half of IR1, with R1 in series.", "", "part:R1"),
            work(W_IR_LED, 1, "The LED keeps 1.2 V of the 5 V. The other 3.8 V are across R1.", "", "part:R1"),
            work(W_IR_LED, 2, "We want 20 mA. 3.8 V over 20 mA is 190 Ω.", "", "part:R1"),
            work(W_IR_LED, 3, "The next size that is sold is 220 Ω. That gives 17 mA: a little less light, and a safe LED.", "select R1", "values+now"),
            step("Now the catching. The lower half of IR1 is a phototransistor, with R2 above it. Light makes it conduct, and its current comes down through R2.", "select R2", "part:R2"),
            work(W_IR_EYE, 1, "With nothing in front, no current flows. Nothing is lost in R2, so the point between them sits at 5 V.", "", "scope"),
            work(W_IR_EYE, 2, "With a white card close by, about a tenth of the LED's current comes through: 1.7 mA.", "set IR1=1", "part:IR1"),
            work(W_IR_EYE, 3, "That current is drawn through R2, and the voltage between them falls by the current times R2.", "", "scope"),
            work(W_IR_EYE, 4, "With 10 kΩ, half a milliampere already brings it all the way down. A larger R2 makes the sensor see further. Too large, and daylight alone trips it.", "", "part:R2"),
            step("Third, the deciding. U1 compares that voltage with the one from the screw, RV1. A comparator's output is either high or low, with nothing between.", "set IR1=0; select U1", "part:U1"),
            work(W_IR_SET, 1, "RV1 divides the 5 V. In the middle it gives 2.5 V: that is the threshold.", "", "part:RV1"),
            work(W_IR_SET, 2, "When the voltage from the eye falls below it, the output of U1 goes low.", "set IR1=0.8", "scope"),
            work(W_IR_SET, 3, "And a low output lets current through LED1 from the supply: about 3 mA, through R3. The light says: something is there.", "", "part:LED1"),
            step("Turn the screw, and the threshold moves: how near is near. It is the small blue trimmer on the module you can buy.", "set RV1=0.8", "part:RV1"),
            step("The output of U1 is what a microcontroller reads: one wire, high for clear and low for seen. The lesson on the obstacle counter uses it so.", "set RV1=0.5; set IR1=0", ""),
        ],
    },
    Tour {
        id: "tone",
        title: "Build a tone generator: two transistors and a buzzer",
        gist: "Why two transistors take turns, the formula for the note, and a new capacitor for a new note.",
        course: Course::Build,
        cover: (Figure::Astable, 3),
        start: Start::Example("tone"),
        steps: &[
            draw(Figure::Astable, 0, "Two transistors can make a tone out of nothing but a battery. Each one, when it switches on, switches the other off. Then they change places, again and again."),
            draw(Figure::Astable, 1, "Watched over time, each collector is a square wave. One is high while the other is low."),
            draw(Figure::Astable, 2, "What sets the pace is a capacitor at each base. It fills through a resistor. When the base reaches 0.7 V, that transistor switches on, and the pair flips over."),
            draw(Figure::Astable, 3, "A whole turn is two such waits: 1.38 times R times C. And the frequency is one over that."),
            step("Here is the circuit. R2 and R3 are the two resistors, 10 kΩ each. C1 and C2 are the two capacitors, 68 nF each.", "", "canvas"),
            work(W_TONE, 1, "Each half lasts 0.69 times R times C.", "", "part:C1"),
            work(W_TONE, 2, "With 10 kΩ and 68 nF, that is 0.47 thousandths of a second.", "", "part:C1"),
            work(W_TONE, 3, "Two halves make a whole turn: 0.94 ms.", "", "canvas"),
            work(W_TONE, 4, "One divided by that: 1070 turns a second. A little over 1 kHz.", "", "scope"),
            step("The scope agrees: about 1.1 kHz, measured on the collector of Q2.", "", "scope"),
            step("On that collector hangs the buzzer, a passive one, with R4 to keep its current near 30 mA. It is pushed a thousand times a second: that is the note you hear.", "select BZ1", "part:BZ1"),
            work(W_TONE_NEW, 1, "This buzzer is loudest near 2.3 kHz. So let us design for that.", "", "part:BZ1"),
            work(W_TONE_NEW, 2, "One turn must then last 0.43 ms.", "", "canvas"),
            work(W_TONE_NEW, 3, "Turn the formula round to find C. With the same 10 kΩ: 31 nF.", "", "part:C2"),
            work(W_TONE_NEW, 4, "The size that is sold is 33 nF. In it goes, on both sides.", "set C1=33n; set C2=33n", "canvas"),
            step("The note has risen to about 2.2 kHz. And it is louder, because the buzzer now rings at the frequency it is made for.", "", "scope"),
            step("The LED on the other side looks steady. It is really flashing two thousand times a second: far too fast for an eye.", "", "part:LED1"),
        ],
    },
    Tour {
        id: "touch-switch",
        title: "Build a touch switch",
        gist: "A finger gives eight millionths of an ampere: two transistors make a light of it.",
        course: Course::Build,
        cover: (Figure::Kinds(K_TOUCH), 2),
        start: Start::Example("touch"),
        steps: &[
            draw(Figure::Kinds(K_TOUCH), 0, "A switch with nothing that moves: two bare pads, and a finger laid across them. Skin conducts, a little. Through a finger, a battery of 9 V drives a few microamperes."),
            draw(Figure::Kinds(K_TOUCH), 2, "That is the sensing. A light is to act on it, and a light wants thousands of times more. So the deciding in the middle has one job here: to multiply."),
            work(W_TOUCH, 1, "The sums, from the finger. A million ohms of skin, and 9 V less the two bases: 7.7 millionths of an ampere.", "", "part:R1"),
            work(W_TOUCH, 3, "The LED, with its 470 ohms, wants 13.5 mA. That is 1750 times what the finger gives.", "", "part:LED1"),
            work(W_TOUCH, 4, "One transistor multiplies by a hundred or two. Not enough. So the first hands its current to the base of a second, and their gains multiply: ten thousand, at the least. That is a Darlington pair.", "", "part:Q2"),
            step("The finger is laid on. SW1 stands for it, and R1 for its skin. 7.7 µA go in, and the LED lights with its full 13.5 mA.", "set SW1=1", "part:LED1"),
            step("A dry finger is ten times worse: 10 megohms. Under one millionth of an ampere now, and the light is as bright as before. There was gain to spare.", "set R1=10M", "part:LED1"),
            step("The finger is lifted, and the light goes out. R3 sees to that. With gain like this, the little that creeps across a damp board would light it. Ten megohms from the first base to ground take that away.", "set SW1=0", "part:R3"),
        ],
    },
    Tour {
        id: "water-alarm",
        title: "Build a water-level alarm",
        gist: "Two bare wires, a transistor and a buzzer: how much water conducts, and when one transistor is not enough.",
        course: Course::Build,
        cover: (Figure::Kinds(K_WATER), 2),
        start: Start::Example("water"),
        steps: &[
            draw(Figure::Kinds(K_WATER), 0, "A tank is filling, and somebody should be told before it runs over. Two bare wires hang in it at the height that matters. Dry, nothing flows between them. Wet, water joins them: not well, but enough."),
            draw(Figure::Kinds(K_WATER), 2, "A transistor makes the little that flows through water into the current of a buzzer. The buzzer is an active one: it needs only its voltage."),
            work(W_WATER, 2, "The sums start at the end. The buzzer takes 29 mA. A small transistor multiplies by a hundred at the least, so its base wants 0.29 mA.", "", "part:BZ1"),
            work(W_WATER, 4, "Six volts, less the base: the water may be as much as 18 kΩ. Tap water between two wires a finger apart is about 10. Half a milliampere flows: enough, with room to spare.", "", "part:R1"),
            step("Dry. SW1 stands for the water, and it is open. R2 holds the base at ground, so that a damp wall, or a long wire that picks up hum, sets nothing off.", "", "part:R2"),
            step("The water reaches the wires. Half a milliampere into the base, the transistor switches fully on, and the buzzer sounds with 29 mA.", "set SW1=1", "part:BZ1"),
            step("Rain water is purer and conducts worse: 100 kΩ. A twentieth of a milliampere is too little. The transistor is only half on, and the buzzer is faint.", "set R1=100k", "part:BZ1"),
            step("The cure is the pair of the touch switch: a second transistor behind the first. And one thing more for a real tank: wires that carry current in water are eaten away. Stainless steel lasts longer.", "set R1=10k", "part:Q1"),
        ],
    },
    Tour {
        id: "battery-tester",
        title: "Build a battery tester",
        gist: "A cell tells the truth only under load: a load, a line at 1.2 V, and a light that says which side it is on.",
        course: Course::Build,
        cover: (Figure::Kinds(K_BATT), 2),
        start: Start::Example("battery-test"),
        steps: &[
            draw(Figure::Kinds(K_BATT), 0, "A cell that is nearly empty still shows 1.4 V on a meter, for a meter takes nothing from it. Ask it for current, and its voltage falls away. So a tester does two things at once: it loads the cell, and it looks."),
            draw(Figure::Kinds(K_BATT), 2, "A fresh cell holds over 1.4 V under load. Under 1.2 V a toy stops and a clock runs slow. That is the line. A comparator holds the cell against it, and a light says which side it is on."),
            work(W_BATT, 1, "The load is R1: 22 ohms take 68 mA from a fresh cell. That is what a small motor or a lamp would ask of it.", "", "part:R1"),
            work(W_BATT, 2, "The line comes from the 9 V of the tester itself. Two resistors divide it: 2 kΩ under 13 kΩ leave 1.2 V.", "", "part:R3"),
            work(W_BATT, 3, "The comparator lets its output go while the cell is above the line, and then R4 lights the LED with 7 mA. Below the line it pulls its output down, and takes that current itself.", "select U1", "now"),
            step("A fresh cell, 1.5 V. Under its load it holds 1.48 V. The light is on.", "select BT2", "now"),
            step("A cell half used: 1.3 V, and 1.28 under load. Still on.", "set BT2=1.3", "part:LED1"),
            step("And 1.2 V: under load it is just below the line, and the light goes out, all at once. No guessing at a needle. Change the two resistors, and the same tester judges a 9 V block or a lithium cell.", "set BT2=1.2", "part:LED1"),
        ],
    },
    Tour {
        id: "continuity-tester",
        title: "Build a continuity tester",
        gist: "It sounds under 50 ohms and for nothing else: two dividers, a comparator, and a current that harms no part.",
        course: Course::Build,
        cover: (Figure::Kinds(K_CONT), 2),
        start: Start::Example("continuity"),
        steps: &[
            draw(Figure::Kinds(K_CONT), 0, "Is this wire whole? Is this joint soldered? Are these two tracks one? A continuity tester answers with a sound, so that the eyes can stay on the probes. The question it really asks is: are there less than 50 ohms between them?"),
            draw(Figure::Kinds(K_CONT), 2, "It asks with two dividers and a comparator. One divider has what is tested as its lower half. The other is fixed, and is the line. The buzzer sounds when the first is below the second."),
            work(W_CONT, 3, "What is tested sits under 1 kΩ. With 50 ohms there, it has one twenty-first of the supply. The line is made the same: 1 kΩ under 20. Both hang on one battery, so a tired battery moves both alike.", "", "part:R5"),
            work(W_CONT, 4, "And R1 does a second job. Whatever the probes touch, no more than 6 mA can flow. That harms no part, and lights no LED on the board that is tested.", "", "part:R1"),
            step("R5 is what is between the probes: 2 ohms now, a good joint. The comparator lets go, R4 feeds the base of Q1, and the buzzer sounds.", "", "part:BZ1"),
            step("47 ohms: a long thin wire. Still under the line, and it still sounds.", "set R5=47", "part:BZ1"),
            step("100 ohms: silent. A resistor, a coil of fine wire or a lamp is not a joint, and this tester does not call it one. A bare buzzer and a battery would sound for all three.", "set R5=100", "part:BZ1"),
            step("And air: a million ohms, the probes apart. Silent, and the whole tester takes under 2 mA while it waits. Four small cells last for months.", "set R5=1M", "part:BT1"),
        ],
    },
    Tour {
        id: "heat-fan",
        title: "Build a fan that follows the heat",
        gist: "A thermistor, a comparator and a MOSFET: a fan that starts when it is needed, and what a starting motor asks for.",
        course: Course::Build,
        cover: (Figure::Kinds(K_FAN), 2),
        start: Start::Example("fan"),
        steps: &[
            draw(Figure::Kinds(K_FAN), 0, "A box of electronics gets warm, and a fan would help. But a fan that always runs is loud and wears out. It should start when it is needed. The sensing is done by a thermistor: a resistor that conducts better the warmer it gets."),
            draw(Figure::Kinds(K_FAN), 2, "A comparator decides, against a knob that says how warm is too warm. And a MOSFET acts: it switches the motor, which takes far more than the comparator could give."),
            work(W_FAN, 2, "The sums. The thermistor is the upper half of a divider. At 25 degrees it is 10 kΩ, and the plus input has 0.74 V. At 36 degrees it is 6.24 kΩ, and the input has risen to 1.04 V.", "", "part:TH1"),
            work(W_FAN, 3, "The knob puts 1.02 V on the minus input: between the two. Cool, the comparator holds the gate of the MOSFET down. Warm, it lets go, and R2 pulls the gate up to the supply.", "", "part:RV1"),
            step("It is 25 degrees. The plus input is under the minus input, the gate is at nothing, and the fan stands still.", "select U1", "now"),
            step("The box warms up, to 36 degrees. The plus input crosses the line, the gate rises to 3 V, and the motor runs: 0.15 A, at nearly its full speed.", "set TH1=36", "part:M1"),
            work(W_FAN, 4, "A motor that starts takes fourteen times what it takes running. The MOSFET must stand that, and so must the battery. D1 is the way round for the current of the winding when the MOSFET opens.", "", "part:Q1"),
            step("Now the knob is turned halfway. The line is at 1.5 V, which the sensor reaches only at 52 degrees, and the fan stops. In a real box a fan cools its own sensor: a megohm from the output back to the plus input keeps it from stuttering.", "set RV1=0.5", "part:M1"),
        ],
    },
    Tour {
        id: "line-sensor",
        title: "Build a line-following sensor",
        gist: "The obstacle sensor, turned to look at the floor: white, black, the knob between them, and two of them that steer.",
        course: Course::Build,
        cover: (Figure::Table(&T_LINE_RULE), 3),
        start: Start::Example("ir"),
        steps: &[
            draw(Figure::Kinds(K_LINE), 1, "A robot that follows a black line on a white floor needs to know one thing: is the line under me? The obstacle sensor of an earlier lesson answers that, turned to look down. White sends its infrared light back. Black swallows it."),
            draw(Figure::Kinds(K_LINE), 2, "What comes back is a voltage, and a knob sets the line between much and little. Above it, the light of the module is lit: floor. Below it: the black line."),
            step("Here is the module. The floor under it is white. Nearly all of the light comes back, 4.9 V on the resistor of the sensor, and the LED is lit.", "set IR1=0.6", "part:LED1"),
            step("The black line slides under it. Very little comes back: under one volt. The LED goes out.", "set IR1=0.05", "part:LED1"),
            step("Now a floor that is grey and worn. It gives 2.1 V, under the 2.5 of the knob, and the module takes it for the line. A robot on this floor would turn in circles.", "set IR1=0.12", "part:LED1"),
            step("The knob is turned down to 1.5 V. Grey is floor again, and black is still the line. That is why every such module has a small blue knob: it is set on the floor it has to run on.", "set RV1=0.3", "part:RV1"),
            draw(Figure::Table(&T_LINE_RULE), 3, "One sensor can only say on the line or off it. Two, one each side of it, can steer. Both on the floor: straight on. The left one on the line: the robot has drifted right, and turns left. The same the other way."),
            draw(Figure::Kinds(K_LINE), 3, "Mount them a centimetre above the floor, a little wider apart than the line is wide, and in front of the wheels. And shade them: sunlight is full of infrared, and blinds them."),
        ],
    },
    Tour {
        id: "servo-tester",
        title: "Build a servo tester",
        gist: "A 555, a diode and a knob make the pulses a servo listens for: no board, no sketch.",
        course: Course::Build,
        cover: (Figure::Kinds(K_STEST), 2),
        start: Start::Example("servo-tester"),
        steps: &[
            draw(Figure::Kinds(K_STEST), 0, "A servo that does not move: is it the servo, the board or the sketch? A servo tester answers that without any of the three. It makes the pulses a servo listens for, and a knob sets how long they are."),
            draw(Figure::Kinds(K_STEST), 2, "The pulses come from a 555. As it is usually wired, its pulse is longer than its pause. A servo wants a short pulse and a long pause. A diode does that: the capacitor fills through one path and empties through another."),
            work(W_STEST, 1, "The pause first. The capacitor empties through R2 alone: 270 kΩ and 100 nF give 18.7 thousandths of a second.", "", "part:R2"),
            work(W_STEST, 3, "The pulse is the filling, through R1, half of the knob and the diode. The usual sum says 1.23 thousandths. The scope says 1.5. The diode keeps 0.6 V for itself, and that slows the filling by a fifth.", "", "part:D1"),
            step("Here it is, with the knob at its middle. The first trace is the output of the 555: short pulses, fifty a second. Select the servo: the pulse it last heard was 1498 millionths of a second long, and its horn stands at 93 degrees.", "select SV1", "now"),
            step("The knob at one end: 584 millionths, and the horn goes to 4 degrees.", "set RV1=0", "part:SV1"),
            work(W_STEST, 4, "At the other end: 2400 millionths, and 180 degrees. R1 was chosen for that. The whole turn of the knob is the whole sweep of the horn, with nothing wasted and no hard stop.", "set RV1=1", "part:SV1"),
            step("The servo has cells of its own, and shares only the ground with the 555. A servo that hums at one end of the knob is asked for more than it can reach: back the knob off. That, too, is what a tester is for.", "set RV1=0.5", "part:BT2"),
        ],
    },
    Tour {
        id: "tone-decoder",
        title: "Build a tone decoder",
        gist: "Pick, measure, decide: a coil and a capacitor that ring at one tone, and a light that says when it is there.",
        course: Course::Build,
        cover: (Figure::Kinds(K_TONE), 2),
        start: Start::Example("tone-decoder"),
        steps: &[
            draw(Figure::Kinds(K_TONE), 0, "One wire, many tones on it, and a receiver that must act on one of them: that is how the first remote controls worked, and how a telephone knew which key was pressed. A coil and a capacitor pick the tone."),
            draw(Figure::Kinds(K_TONE), 2, "Together they ring at one frequency, and a tone at it builds up a voltage across them. Any other is passed to ground: low ones by the coil, high ones by the capacitor. A diode measures the voltage, and a comparator decides."),
            work(W_TONE_PICK, 1, "Which tone? One over two pi times the root of coil times capacitor. A tenth of a henry and 220 nF ring at 1073 Hz.", "", "part:L1"),
            work(W_TONE_PICK, 4, "On its tone, 1.48 V stand behind the diode. Three hundred hertz lower, a tenth of that. The line is set between them: 0.75 V, from 9 V and two resistors.", "", "part:R3"),
            step("The generator sends 1070 Hz. The first trace is the coil and the capacitor, ringing with 2 V. The second is behind the diode: a steady voltage above the line. The light is on.", "", "scope"),
            step("The tone is taken down to 800 Hz. The ringing collapses, the second trace sinks to the bottom, and the light goes out.", "set VG1=800", "part:LED1"),
            step("At 1000 Hz it is on again, and at 1200 it would be off: it answers to a band about 230 Hz wide. R1 sets how wide. A larger one loads the ringing less, and the band gets narrower, and slower to answer.", "set VG1=1000", "part:LED1"),
            step("Two such circuits side by side, tuned apart, tell two tones. Seven of them read the keys of a telephone. Today a chip does it, and inside it does the same: pick, measure, decide.", "set VG1=1070", "canvas"),
        ],
    },
    Tour {
        id: "clap-switch",
        title: "Build a clap switch",
        gist: "Hear, decide, remember: a microphone, a transistor that lets go, and a thyristor that keeps the light on.",
        course: Course::Build,
        cover: (Figure::Kinds(K_CLAP), 2),
        start: Start::Example("clap"),
        steps: &[
            draw(Figure::Kinds(K_CLAP), 0, "A light that a clap of the hands puts on. A microphone hears the room all the time: talk, music, a door. The circuit has to tell a clap from all of that, and a clap is over in a fiftieth of a second."),
            draw(Figure::Kinds(K_CLAP), 2, "So it needs three things. An ear. Something that decides what is loud enough. And something that remembers, because the clap is gone before an eye could see a light come on."),
            work(W_CLAP, 2, "How loud is a clap? Sound is pressure, and every 20 decibels are ten times as much. Talking is 70 decibels. A clap beside the microphone is taken as 110 here: a hundred times the pressure, and a hundred times the current.", "", "part:MK1"),
            work(W_CLAP, 4, "R2 holds the transistor on with 8.4 millionths of an ampere, four times what it needs. Only a sound that takes 6 of them away lets it go. Talking takes a fifth of one.", "", "part:R2"),
            work(W_CLAP, 5, "When it lets go, its collector rises, and R3 and R4 pass a quarter of a milliampere to the gate of the thyristor. A tenth is enough to fire it.", "", "part:R4"),
            step("At rest. The microphone stands at 5.8 V and takes a third of a milliampere. Q1 is fully on, its collector a tenth of a volt above ground, and the thyristor sleeps.", "", "part:Q1"),
            step("Somebody talks: 70 decibels at the microphone. A few tenths of a millivolt ride on its voltage, and nothing else changes. The light stays dark.", "set MK1=sound:70", "part:MK1"),
            step("A clap. For a moment Q1 lets go, and its collector jumps up. The thyristor fires, and the light is on, with 18.7 mA.", "set MK1=clap:1", "part:LED1"),
            step("The room is silent again, and the light still burns. A thyristor needs no more than one push: its own current holds it on.", "set MK1=sound:0", "part:Q2"),
            step("SW1 is opened. The current stops, the thyristor lets go, and the light is out.", "set SW1=open", "part:SW1"),
            step("Closed again, it waits for the next clap. A light that a second clap puts out takes a part that counts to two: a flip-flop.", "set SW1=closed", "canvas"),
        ],
    },
    Tour {
        id: "intercom",
        title: "Build an intercom",
        gist: "From half a millivolt to a speaker: a microphone, an amplifier of 821 times, and why what feeds the microphone has to be quiet.",
        course: Course::Build,
        cover: (Figure::Kinds(K_INTERCOM), 2),
        start: Start::Example("intercom"),
        steps: &[
            draw(Figure::Kinds(K_INTERCOM), 0, "A voice in one room, heard in another, over two wires. A microphone turns the voice into a voltage. But a small one: half a thousandth of a volt for somebody talking."),
            draw(Figure::Kinds(K_INTERCOM), 2, "A speaker wants a thousand times that. So between the two stands an amplifier: an op-amp, and two resistors that tell it how much."),
            work(W_INTERCOM, 2, "The sums, from the microphone. Talking is 65 decibels, which is 0.036 pascal. Its sheet promises 6.3 mV for a pascal across 2.2 kΩ. Across R1, which is twice as large, twice as much: 0.45 mV.", "", "part:MK1"),
            work(W_INTERCOM, 4, "The speaker should get a third of a volt. That is 800 times as much. The gain is one plus R3 over R2: 820 kΩ and 1 kΩ make 821.", "", "part:R3"),
            step("It is silent in the room, and the speaker is silent. The microphone stands at 2.7 V and takes a third of a milliampere through R5 and R1.", "", "part:MK1"),
            step("Somebody talks. 0.46 mV at the input of the amplifier, 0.36 V at the speaker, and it sounds. The first trace is what goes in, the second what comes out.", "set MK1=sound:65", "scope"),
            step("A raised voice, 80 decibels. The amplifier would have to give two volts, and 50 mA into the speaker. It has 38. The tops of the wave are cut off: it gets no louder, only rougher.", "set MK1=sound:80", "part:U1"),
            step("Back to talking, and C2 is taken out. Now every push at the speaker pulls the battery down a little. The microphone is fed from that battery, and hears it. The voice is seven times weaker: the amplifier works against itself.", "set MK1=sound:65; set C2=1p", "part:C2"),
            step("C2 is back, and so is the voice. R5 and C2 are a filter: what feeds the microphone is the battery with its ripples taken out. Every amplifier with a microphone has one.", "set C2=100u", "part:R5"),
            step("Two of these, one each way, and a switch to talk or to listen, are an intercom for a door. For more than a small speaker there are chips made to drive one, such as the LM386.", "set MK1=sound:0", "canvas"),
        ],
    },
    Tour {
        id: "mcu",
        title: "What a microcontroller is",
        gist: "A whole computer in one chip: its processor, its memories, its pins, and how a program reaches it.",
        course: Course::Chips,
        cover: (Figure::Toolchain, 3),
        start: Start::Example("blink"),
        steps: &[
            draw(Figure::Kinds(K_MCU_PARTS), 0, "A microcontroller is a whole computer in one chip. It has a processor, which does one small step after another, millions of them every second."),
            draw(Figure::Kinds(K_MCU_PARTS), 1, "It has a memory for its program. The program stays there when the power is off, and starts from its beginning each time the power comes back."),
            draw(Figure::Kinds(K_MCU_PARTS), 2, "It has a small working memory, for whatever it is counting or remembering at the moment."),
            draw(Figure::Kinds(K_MCU_PARTS), 3, "And it has pins. Through them it switches things on and off, measures voltages, and talks to other chips. Everything it does to the world, it does through a pin."),
            draw(Figure::Toolchain, 0, "You tell it what to do by writing a program, in a language called C."),
            draw(Figure::Toolchain, 1, "A compiler turns your words into the chip's own: a file of numbers called a HEX file."),
            draw(Figure::Toolchain, 2, "A programmer writes that file into the chip."),
            draw(Figure::Toolchain, 3, "From then on the chip runs it by itself. No computer is needed any more."),
            step("This board is an Arduino Nano. The black square in its middle is the microcontroller. The rest of the board is its supply, its clock, and the plug to your computer.", "", "part:A1"),
            step("It is running a program now. Pin 13 goes high for a second and low for a second: the light blinks.", "", "part:LED1"),
            step("Select the board, and the panel shows every pin, what the program prints, and the program itself.", "select A1", "panel"),
        ],
    },
    Tour {
        id: "first-sketch",
        title: "Your first sketch: Blink",
        gist: "setup once, loop for ever: the smallest program there is, line by line.",
        course: Course::Chips,
        cover: (Figure::Program, 2),
        start: Start::Example("blink"),
        steps: &[
            draw(Figure::Program, 0, "An Arduino program is called a sketch. Every sketch has two parts, and here is the smallest one there is. It blinks a light."),
            draw(Figure::Program, 1, "The first part is called setup. It runs once, when the board gets its power. Here it says: pin 13 is an output."),
            draw(Figure::Program, 2, "The second part is called loop. It sets pin 13 high, which lights the LED. It waits. It sets the pin low. It waits again."),
            draw(Figure::Program, 3, "And when loop reaches its end, it starts again from its top. For ever, or until the power is gone."),
            draw(Figure::Program, 4, "The wait is given in thousandths of a second. A thousand of them make one second."),
            step("Here it runs. Pin 13 is on the right of the board. From it the current goes through R1 and the LED to ground.", "", "part:LED1"),
            step("The scope shows the pin: 5 V for a second, 0 V for a second.", "", "scope"),
            step("R1 is there for the usual reason: an LED needs a resistor. 5 V minus the LED's 1.9 V, over 220 Ω, is 14 mA.", "select R1", "now"),
            step("Now the board is selected. Its panel shows what every pin is doing, and the sketch it runs.", "select A1", "panel"),
            step("To change the sketch, press Write one. A window opens with the code, and Kislap compiles it with the Arduino compiler on this computer.", "", "write"),
            step("Try this first: make the two delays 200 instead of 1000, and watch the light blink five times as fast.", "", ""),
        ],
    },
    Tour {
        id: "pins",
        title: "Pins: outputs, inputs, and a button",
        gist: "What is behind a pin, why an input must never float, and the pull-up that is already inside the chip.",
        course: Course::Chips,
        cover: (Figure::Pins, 3),
        start: Start::Example("button"),
        steps: &[
            draw(Figure::Pins, 0, "Every pin can be an output or an input. As an output, it is a pair of switches inside the chip. Set high, the pin is joined to 5 V, and current flows out of it."),
            draw(Figure::Pins, 1, "Set low, it is joined to ground instead: 0 V on the pin."),
            draw(Figure::Kinds(K_PIN_LIMITS), 0, "A pin is not a power supply. It can give about 20 mA: enough for an LED with its resistor. Anything hungrier needs a transistor in between."),
            draw(Figure::Pins, 2, "As an input, the pin only listens: is the voltage on it high, or low? But a pin with nothing joined to it reads anything at all. It floats."),
            draw(Figure::Pins, 3, "So an input needs something to hold it. The chip has a resistor inside for just that. With it switched on, the pin reads high, until a button joins it to ground."),
            step("Here is that circuit. The button, SW1, goes from pin 2 to ground. There is nothing else: the resistor is inside the chip.", "", "part:SW1"),
            step("The yellow trace is pin 2. It sits at 5 V, held up from inside.", "", "scope"),
            step("Now the button is pressed. Pin 2 falls to 0 V. The program sees it go low, and switches the light on pin 13 over.", "set SW1=1", "scope"),
            step("It is let go, and the light stays as it is. The program acts on the moment the pin goes low, not on how long it stays low.", "set SW1=0", "part:LED1"),
            step("In the sketch that is three lines. pinMode with INPUT_PULLUP in setup. digitalRead in loop. And a comparison with what was read the last time round.", "select A1", "its-program"),
            draw(Figure::Kinds(K_PIN_LIMITS), 1, "Two rules keep a chip alive. First: never put more than its supply voltage on a pin."),
            draw(Figure::Kinds(K_PIN_LIMITS), 2, "Second: always join its ground to the ground of whatever it talks to. Without a shared ground, high and low mean nothing."),
        ],
    },
    Tour {
        id: "pwm-adc",
        title: "A knob and a dimmer: analogRead and PWM",
        gist: "A voltage read as a number up to 1023, and a pin that dims a light by switching fast.",
        course: Course::Chips,
        cover: (Figure::Pwm, 1),
        start: Start::Example("knob"),
        steps: &[
            draw(Figure::Adc, 0, "A pin can do more than tell high from low. The analogue pins, A0 to A5, measure how many volts are on them."),
            draw(Figure::Adc, 1, "The chip cannot write down a voltage, so it counts steps. It cuts the range from 0 V to 5 V into 1024 steps, and says which one the voltage is on: a number from 0 to 1023."),
            draw(Figure::Adc, 2, "Half of 5 V reads as half of 1023: that is 512."),
            draw(Figure::Adc, 3, "The rule: the reading is the voltage over 5 V, times 1023. So 3.3 V reads as 675."),
            draw(Figure::Pwm, 0, "Going the other way is harder. A pin can only be at 5 V or at 0 V. But it can switch very quickly. On for a quarter of the time, a light gets a quarter of the power."),
            draw(Figure::Pwm, 1, "On for half of the time: half the power."),
            draw(Figure::Pwm, 2, "On for three quarters of the time: three quarters. This is called pulse width modulation, or PWM. It happens 490 times a second, so the eye sees steady light."),
            draw(Figure::Pwm, 3, "In a sketch it is one line: analogWrite, with a pin and a number from 0 to 255. 191 of 255 is three quarters."),
            step("Here both are at work. The knob, RV1, divides 5 V, and its wiper goes to A0.", "", "part:RV1"),
            step("The sketch reads A0, a number up to 1023. It divides that by 4, to get a number up to 255, and writes it to pin 9.", "select A1", "its-program"),
            step("The yellow trace is pin 9: only ever 0 V or 5 V. Now the knob is turned up. The pulses grow wider, and the light is brighter.", "set RV1=0.85", "scope"),
            step("Turned down, the pulses are narrow slivers, and the light is dim.", "set RV1=0.1", "scope"),
            step("Only some pins can do this: 3, 5, 6, 9, 10 and 11 on this board. The same trick sets the speed of a motor.", "set RV1=0.5", "part:A1"),
        ],
    },
    Tour {
        id: "night-code",
        title: "The night light again, as a program",
        gist: "The same sensor, with one number in a sketch deciding how dark is dark.",
        course: Course::Chips,
        cover: (Figure::Working(W_DUSK), 4),
        start: Start::Example("dusk"),
        steps: &[
            step("This is the night light from the shelf of modules, built again. There, a transistor decided when it was dark. Here, a program decides.", "", "canvas"),
            step("The sensing is the same: a light sensor and R1 in a row across 5 V. The darker it gets, the larger the sensor's resistance, and the higher the voltage between them.", "", "part:LDR1"),
            work(W_DUSK, 1, "It is a voltage divider, with the sensor as its lower half.", "", "part:LDR1"),
            work(W_DUSK, 2, "In a bright room the sensor is 900 Ω. The divider gives 0.41 V, and A0 reads 84.", "", "part:A1"),
            work(W_DUSK, 3, "At dusk it is 6.7 kΩ: 2 V, and a reading of 409.", "", "part:A1"),
            work(W_DUSK, 4, "In the dark, 250 kΩ: 4.8 V, and 984.", "", "part:A1"),
            step("The sketch has one number in it: the threshold, 400. Below it the light stays off. Above it the light fades up, brighter the darker it gets.", "select A1", "its-program"),
            step("Now the light in the room is taken away. The yellow trace, the voltage on A0, climbs.", "set LDR1=5", "scope"),
            step("Past 400 the pin begins to pulse, and the LED comes on. It is the same PWM as with the knob.", "", "part:LED1"),
            step("What is gained over the transistor: to change how dark is dark, you change one number and load the sketch again. Nothing is soldered.", "set LDR1=300", ""),
        ],
    },
    Tour {
        id: "i2c-oled",
        title: "A display on two wires",
        gist: "A clock, a data wire and an address for every chip: how I²C carries a whole picture.",
        course: Course::Chips,
        cover: (Figure::Bus, 2),
        start: Start::Example("display"),
        steps: &[
            draw(Figure::Bus, 0, "A display has thousands of points. It cannot have a wire for each. Instead it is told what to show over two wires. One carries the data. The other is a clock, which says when to look."),
            draw(Figure::Bus, 1, "Many chips can hang on the same two wires. Each has a number of its own: its address. This display is 0x3C, which is sixty in everyday numbers."),
            draw(Figure::Bus, 2, "The board begins by calling an address. Every chip hears it. Only the one whose number it is answers. The others stay quiet."),
            draw(Figure::Bus, 3, "Then the bytes follow: eight bits each, one bit at every tick of the clock. For this display, a whole picture is 1024 bytes."),
            draw(Figure::Bus, 4, "This is called I²C, or the two-wire bus. On a Nano the data wire is A4 and the clock is A5. With supply and ground, that makes four wires."),
            step("Here they are: VCC and GND, and the two wires of the bus, from A4 and A5 of the board to SDA and SCL of the display.", "", "part:DS1"),
            step("Both wires need a resistor up to the supply. The display module has them on its own board, which is why you see none here.", "", "canvas"),
            step("Select the display to see its picture large. The program draws into its own memory first, and then sends the whole picture.", "select DS1", "panel"),
            step("In the sketch a library does the talking. display.print writes letters, display.drawLine draws, and display.display sends it all down the two wires.", "select A1", "its-program"),
            step("If a display stays dark, check three things: its supply, whether SDA and SCL are swapped, and its address. Some of these displays are 0x3D.", "", ""),
        ],
    },
    Tour {
        id: "voltmeter",
        title: "Build a voltmeter with a display",
        gist: "A reading turned back into volts, shown in figures; and a divider to measure more than 5 V.",
        course: Course::Chips,
        cover: (Figure::Working(W_VOLT), 4),
        start: Start::Example("voltmeter"),
        steps: &[
            step("Three parts make an instrument: something to measure, a board to do the sum, and a display to show it. This is a voltmeter.", "", "canvas"),
            step("RV1 stands in for whatever is measured. Its wiper gives a voltage between 0 V and 5 V, and that goes to A0.", "", "part:RV1"),
            work(W_VOLT, 1, "The board reads A0 as a number: the voltage over 5 V, times 1023.", "", "part:A1"),
            work(W_VOLT, 2, "To show volts, the sketch turns that round: the reading, times 5 V, over 1023.", "", "part:A1"),
            work(W_VOLT, 3, "A reading of 470 comes out as 2.30 V.", "", "part:DS1"),
            work(W_VOLT, 4, "The finest it can tell apart is one step: 4.9 thousandths of a volt.", "", "part:DS1"),
            step("The display shows both: the raw reading on top, the volts in large figures, and a bar.", "select DS1", "panel"),
            step("Now the knob is turned, and the figures follow.", "set RV1=0.8", "panel"),
            work(W_VOLT_RANGE, 1, "A pin must never see more than 5 V. To measure a higher voltage, put a divider in front of it.", "set RV1=0.46", "part:RV1"),
            work(W_VOLT_RANGE, 2, "The divider passes on a fixed share of what comes in.", "", "part:RV1"),
            work(W_VOLT_RANGE, 3, "30 kΩ above 10 kΩ passes on a quarter.", "", "part:RV1"),
            work(W_VOLT_RANGE, 4, "So 20 V in gives 5 V on the pin. The sketch then multiplies by four, and the meter reads up to 20 V.", "", "part:A1"),
            step("That is all a bought multimeter does on its volts range: a divider, a converter, a sum and a display.", "", ""),
        ],
    },
    Tour {
        id: "ir-counter",
        title: "Build an obstacle counter",
        gist: "An infrared pair on a pin, a count on a display, and the three lines that count each thing once.",
        course: Course::Chips,
        cover: (Figure::Reflect, 3),
        start: Start::Example("counter"),
        steps: &[
            step("This counts things that pass, without touching them. An infrared pair looks out. A board watches it. A display shows the count.", "", "canvas"),
            step("The sensor is the pair from the lesson on the obstacle sensor. R1 sets the LED's current, and R2 turns what the eye catches into a voltage.", "", "part:IR1"),
            step("That voltage goes straight to pin 2. There is no comparator this time: a digital pin is one already. Above about 3 V it reads high. Below about 1.5 V it reads low.", "", "part:A1"),
            step("With nothing in front, the yellow trace sits near 5 V: high.", "", "scope"),
            step("Now a hand comes near. The trace drops to nearly 0 V: low. The program adds one, and writes the count on the display.", "set IR1=0.9", "scope"),
            step("The hand goes away, and the pin is high again. Nothing is counted on the way up.", "set IR1=0", "scope"),
            step("And a second hand. The display says two.", "set IR1=0.9", "part:DS1"),
            step("The trick is in three lines of the sketch. It remembers whether something was there the last time round. It counts only when something is there now and was not there before.", "set IR1=0; select A1", "its-program"),
            step("Without that memory it would count the same hand hundreds of times: once every time round the loop, for as long as the hand stayed.", "", "its-program"),
            step("The same three lines count presses of a button, turns of a wheel, or people through a door. It is called detecting an edge.", "", ""),
        ],
    },
    Tour {
        id: "sketch-ide",
        title: "Writing a sketch of your own",
        gist: "The window where a sketch is written, compiled by the real Arduino compiler, and loaded.",
        course: Course::Chips,
        cover: (Figure::Program, 3),
        start: Start::Example("blink"),
        steps: &[
            step("Kislap runs sketches that you write yourself. Select the board. Its panel lists the sketches that come with Kislap, and has a button to write one.", "select A1", "its-program"),
            step("Write one opens this window, with the sketch the board is running now.", "click @write", "sketch"),
            step("It is ordinary Arduino code. Whatever compiles in the Arduino IDE for an Uno or a Nano compiles here, libraries too.", "", "sketch"),
            step("Compile and load turns it into the chip's own words and puts it on the board. That takes some seconds: it is the real Arduino compiler at work.", "", "compile"),
            step("For that, the Arduino IDE has to be installed on this computer. It is free. Without it, the sketches that come with Kislap still run.", "", "sketch"),
            step("If there is a mistake in the code, the compiler says on which line, just as the Arduino IDE does. Mend it, and compile again.", "", "sketch"),
            step("Whatever the sketch prints with Serial.print appears in the board's panel. It is the best tool there is for finding out what a program really does.", "", "it-says"),
            step("A good first change: in Blink, make the delays 200 and 800. A short flash and a long pause. Then try to make it flash twice.", "", ""),
        ],
    },
    Tour {
        id: "mcu-pick",
        title: "Which chip for which job",
        gist: "ATtiny85, ATmega328P, two PICs and an ESP32 side by side, and five questions that choose.",
        course: Course::Chips,
        cover: (Figure::Kinds(K_MCU_ASK), 4),
        start: Start::Example("blink"),
        steps: &[
            draw(Figure::Table(&T_MCU), 0, "There are thousands of microcontrollers. Here are five you will meet. The ATtiny85 is the smallest: eight legs, of which five are yours. It needs no crystal, and runs from a coin cell."),
            draw(Figure::Table(&T_MCU), 1, "The ATmega328P is the chip on an Arduino Uno and Nano: 28 legs, room for a large program, and more ready-made code than for any other chip."),
            draw(Figure::Table(&T_MCU), 2, "The PIC16F84A is the classic to learn on: eighteen legs, two ports, and nothing hidden. Its program memory is small: 1024 instructions."),
            draw(Figure::Table(&T_MCU), 3, "The PIC16F877A is its big brother: forty legs, five ports, and a converter, timers and a serial port built in."),
            draw(Figure::Table(&T_MCU), 4, "And the ESP32 has radio in it: Wi-Fi and Bluetooth. It is far faster than the others, and runs on 3.3 V only."),
            draw(Figure::Kinds(K_MCU_ASK), 0, "To pick one, count first. Every LED, button, sensor and bus needs pins. Add them up, and keep two or three spare."),
            draw(Figure::Kinds(K_MCU_ASK), 1, "Then the size of the program. Blinking a light takes one kilobyte. The library for a display takes twelve: more than an ATtiny85 can hold."),
            draw(Figure::Kinds(K_MCU_ASK), 2, "Then the supply. On a coin cell, take a chip that runs at 3 V. And remember that an ESP32 is harmed by 5 V on its pins."),
            draw(Figure::Kinds(K_MCU_ASK), 3, "If the project must talk without wires, the choice is made: a chip with radio in it."),
            draw(Figure::Kinds(K_MCU_ASK), 4, "And last, how the program gets in. An Arduino board has its own plug. A bare ATtiny or PIC needs a programmer, as the next lessons show."),
            step("A good habit: prove the idea on an Arduino first, where everything is easy. When it works, move it to the smallest chip that fits.", "", "part:A1"),
        ],
    },
    Tour {
        id: "tiny-what",
        title: "The ATtiny85: a computer in eight legs",
        gist: "Its eight legs, its own clock, why a new one is slow, and when it is the right chip.",
        course: Course::Chips,
        cover: (Figure::Table(&T_TINY_LEGS), 4),
        start: Start::Example("tiny"),
        steps: &[
            step("This small chip, U1, is an ATtiny85. It is a whole computer, like the one on the Arduino beside it, with eight legs instead of twenty-eight.", "", "part:U1"),
            draw(Figure::Table(&T_TINY_LEGS), 0, "Leg 1 is its reset. The legs are counted from the dot: down one side, and up the other."),
            draw(Figure::Table(&T_TINY_LEGS), 1, "Legs 2 and 3 are two of its pins. In a sketch they are called 3 and 4."),
            draw(Figure::Table(&T_TINY_LEGS), 2, "Leg 4 is its ground: the 0 V of the circuit."),
            draw(Figure::Table(&T_TINY_LEGS), 3, "Legs 5, 6 and 7 are pins 0, 1 and 2. They are also the three wires on which a programmer talks to the chip."),
            draw(Figure::Table(&T_TINY_LEGS), 4, "And leg 8 is its supply. Anything from 2.7 V to 5.5 V will do: two AA cells, a coin cell, or 5 V."),
            draw(Figure::Formula(&F_TINY_CLOCK), 0, "It needs no crystal: it has its own clock inside, at 8 MHz. But as it is sold, it divides that clock by eight."),
            draw(Figure::Formula(&F_TINY_CLOCK), 2, "So a new chip runs at 1 MHz, and a sketch built for 8 MHz runs eight times too slowly. A light meant to blink each second takes eight."),
            draw(Figure::Formula(&F_TINY_CLOCK), 3, "Three bytes called fuses hold that setting. Burn Bootloader in the Arduino IDE writes them, once. Kislap has the same button."),
            step("When is it the right chip? When the job is small and the space smaller: a light that blinks or fades, one sensor, one button. It costs less than the board it replaces.", "", "part:U1"),
            step("It comes empty. The next lesson puts a sketch into it, through the six wires you see here.", "", "canvas"),
        ],
    },
    Tour {
        id: "tiny-program",
        title: "Programming an ATtiny85 with an Arduino",
        gist: "Six wires and a capacitor, Burn Bootloader once, then Upload: as the Arduino IDE does it.",
        course: Course::Chips,
        cover: (Figure::Isp, 3),
        start: Start::Example("tiny"),
        steps: &[
            draw(Figure::Isp, 0, "An ATtiny85 has no plug for a computer. So another board does the talking for it: an Arduino, running a sketch called ArduinoISP. That makes the Arduino a programmer."),
            draw(Figure::Isp, 1, "Six wires go from the Arduino to the chip. Two are its supply: 5 V to leg 8, and ground to leg 4."),
            draw(Figure::Isp, 2, "Three carry the program. Pin 13 is the clock, to leg 7. Pin 11 carries data to the chip, on leg 5. Pin 12 brings the chip's answers back, from leg 6."),
            draw(Figure::Isp, 3, "The sixth is reset: pin 10 to leg 1. While the Arduino holds it low, the chip stops running and listens."),
            draw(Figure::Isp, 4, "One part more, on the Arduino itself: a capacitor of 10 µF from its reset pin to ground. Without it the Arduino is reset when the upload begins, and answers for itself."),
            step("Here it all is. A1 is the Arduino, with ArduinoISP on it. U1 is the new chip. C1 is the capacitor. And on leg 2 hangs an LED for the sketch to blink.", "", "canvas"),
            step("Select the chip. Its panel is the Arduino IDE in small. It lists the six wires and the capacitor, with a tick on each one that is right.", "select U1", "uploading"),
            step("First, Burn bootloader. For this chip it burns no bootloader at all: it only sets the fuses, so that the chip runs at 8 MHz. It is done once in a chip's life.", "click @burn", "burn"),
            step("What scrolls past is avrdude, the program the Arduino IDE itself uses. It asked the chip for its signature, got the right three bytes back, and wrote the fuses.", "", "log"),
            step("Now Upload. The sketch goes to the Arduino over its serial port, and from the Arduino into the chip, a bit at a time, down the wires you see.", "click @upload", "upload"),
            step("It writes the program, then reads all of it back and compares. Verified: the chip holds what was sent.", "", "log"),
            step("And the Arduino lets go of reset. The chip starts its sketch, and the light on leg 2 blinks once a second.", "", "part:LED1"),
            step("If you see Yikes, invalid device signature, a wire is on the wrong leg. If the Arduino's own signature comes back, the capacitor is missing. Take a wire away, and try it.", "", ""),
        ],
    },
    Tour {
        id: "pic-what",
        title: "The PIC: what it needs before it runs",
        gist: "Supply, MCLR, a crystal and a program; ports and TRIS; and the configuration bits.",
        course: Course::Chips,
        cover: (Figure::Kinds(K_PIC_NEEDS), 3),
        start: Start::Example("pic"),
        steps: &[
            step("This is a PIC16F877A: a microcontroller with forty legs. It is new and empty. Around it is everything it needs before it can run.", "", "part:U1"),
            draw(Figure::Kinds(K_PIC_NEEDS), 0, "It needs four things. First a supply: 5 V on its VDD legs, ground on its VSS legs. This chip has two of each, on opposite sides."),
            draw(Figure::Kinds(K_PIC_NEEDS), 1, "Second, its reset leg, MCLR, must be held high. A resistor of 10 kΩ to the supply does that. Left unconnected, the chip resets itself at random."),
            draw(Figure::Kinds(K_PIC_NEEDS), 2, "Third, a clock: a crystal between OSC1 and OSC2, with 22 pF from each of them to ground."),
            draw(Figure::Kinds(K_PIC_NEEDS), 3, "And fourth, a program. A new chip has none."),
            step("Here they are. BT1 is the supply, on legs 11 and 12.", "", "part:BT1"),
            step("R1 holds MCLR, leg 1, up at 5 V.", "", "part:R1"),
            step("X1 is the crystal, 20 MHz, on legs 13 and 14, with C1 and C2.", "", "part:X1"),
            step("Its pins come in ports of eight, named by letters. Port B is legs 33 to 40. Four lights hang on its lowest four pins.", "", "part:LED1"),
            step("In a program, two registers belong to each port. TRISB says which way each pin goes: a nought makes it an output. PORTB is what the outputs are set to.", "select U1", "its-legs"),
            draw(Figure::Table(&T_PIC_CONFIG), 0, "One word more is written into the chip with the program: the configuration bits. They say how the chip itself is set. The oscillator: HS, for a crystal above 4 MHz."),
            draw(Figure::Table(&T_PIC_CONFIG), 1, "The watchdog timer: off. Left on, it resets the chip again and again, unless the program keeps clearing it."),
            draw(Figure::Table(&T_PIC_CONFIG), 3, "And low-voltage programming: off, so that leg 36 stays an ordinary pin. With these set wrong, a perfectly good program does nothing at all."),
            step("The panel says what the chip lacks: now, a program. The next lessons write one, and put it in.", "", "holds"),
        ],
    },
    Tour {
        id: "pic-code",
        title: "From mikroC to a HEX file",
        gist: "Two programs on the computer: one builds the HEX file, the other sends it to the programmer.",
        course: Course::Chips,
        cover: (Figure::Toolchain, 2),
        start: Start::Example("pic"),
        steps: &[
            draw(Figure::Toolchain, 0, "A PIC is programmed in two stages, with two programs on the computer. First you write the code and build it. That is mikroC PRO for PIC."),
            draw(Figure::Toolchain, 1, "Building makes a HEX file: the instructions as numbers, and at its end the configuration bits."),
            draw(Figure::Toolchain, 2, "Then a second program sends the HEX file to the programmer: MPLAB IPE, with a PICkit 3. The programmer writes it into the chip."),
            draw(Figure::Toolchain, 3, "And the chip runs it, alone."),
            step("Kislap has both in small. Select the programmer, PG1. Its panel is MPLAB IPE, and the HEX file loaded in it is Blink.", "select PG1", "software"),
            step("Blink came out of mikroC. Write code shows its source, and is where you write your own.", "click @write", "sketch"),
            step("This is all of it. TRISB equals nought: every pin of port B is an output. Then, for ever: all of port B on, wait a second, all off, wait a second.", "", "sketch"),
            step("Delay_ms is worked out by mikroC from the frequency of the crystal, which you give it when you make the project. This project said 20 MHz.", "", "sketch"),
            step("Build makes the HEX file and loads it into the programmer. For that, mikroC PRO for PIC must be installed on this computer. The programs that come with Kislap need nothing.", "", "compile"),
            step("A mistake in the code is reported with its line, as mikroC's own window reports it.", "", "sketch"),
            step("In mikroC itself the same happens under Build, and the HEX file appears in the folder of your project. That is the file MPLAB IPE asks for.", "", ""),
        ],
    },
    Tour {
        id: "pic-program",
        title: "Programming a PIC with the PICkit 3 and its seat",
        gist: "The chip into the lever socket, the one tick everyone forgets, Program, and back into its circuit.",
        course: Course::Chips,
        cover: (Figure::Seat, 1),
        start: Start::Example("pic"),
        steps: &[
            draw(Figure::Seat, 0, "This is how a PIC gets its program on a bench. A PICkit 3, plugged into its seat: a board with a lever socket. The chip comes out of its circuit and goes into the socket."),
            draw(Figure::Seat, 1, "The seat is only wiring. It leads the PICkit's five wires to the pins of the socket where the chip has its MCLR, its supply, its ground, its data pin and its clock pin."),
            step("Here is the bench: the circuit above, the PICkit and its seat below. First the chip goes into the socket: select it, and press Put it in the socket.", "select U1; click @socket", "socket"),
            step("Its place in the circuit is empty now. The chip sits in the green socket, its notch towards the lever, at the mark for chips with 40 legs.", "", "part:ZIF1"),
            step("Select the PICkit. Its panel is MPLAB IPE. The device is set to PIC16F877A, and the HEX file is Blink.", "select PG1", "software"),
            step("Program is pressed, and it fails. Read what it says: target device was not found, could not detect target voltage. The chip has no supply.", "click @program", "log"),
            step("In the seat, only the PICkit can supply it. Tick Power target circuit from tool. In the real MPLAB IPE that box hides under Settings, Advanced Mode, Power.", "click @power", "power"),
            step("Program again. It finds the chip, erases it, writes the 36 words of Blink and the configuration bits, and reads everything back.", "click @program", "program"),
            step("Programming and verify complete. The blue light on the PICkit was the writing.", "", "log"),
            step("Now the chip goes back. Select it, and press Put it back in its circuit.", "select U1; click @socket", "socket"),
            step("It has its supply, its crystal, and now a program. The lights on port B go on and off.", "", "part:LED1"),
            step("Once a second, as it was written: Blink was built for a crystal of 20 MHz, and that is the crystal here. A program built for another crystal runs fast or slow by as much: Blink8 is there to try.", "", "scope"),
        ],
    },
    Tour {
        id: "pic-pins",
        title: "Another chip, another setting: the jumpers of the seat",
        gist: "Eighteen legs instead of forty: the second mark of the socket, and the cap of J1 from 3 to 2.",
        course: Course::Chips,
        cover: (Figure::Seat, 3),
        start: Start::Example("pic84"),
        steps: &[
            draw(Figure::Icsp, 1, "Every PIC is programmed over the same five wires. But they are different legs on chips with different numbers of legs. On a chip with 40 legs, MCLR is leg 1."),
            draw(Figure::Icsp, 2, "On one with 18 legs, MCLR is leg 4, the supply is leg 14, and the data and the clock are legs 13 and 12."),
            draw(Figure::Seat, 2, "The seat is made for both. A small chip goes lower in the socket, with its leg 1 at the second mark. And the 13 V must now go to another pin: that is what J1 is for."),
            draw(Figure::Seat, 3, "The table is printed on the board. 28 or 40 legs: J1 on 3. 8, 14, 18 or 20 legs: J1 on 2. J2 to J7 stay on 2-3 for all of them."),
            step("Here the chip is a PIC16F84A, with 18 legs. The seat is still set as the big chip left it. The chip goes into the socket.", "select U1; click @socket", "socket"),
            step("The PICkit is selected, its device is set to PIC16F84A with a program for that chip, and it is told to supply the chip.", "set PG1=PIC16F84A; set PG1=Count84A; set PG1=power; select PG1", "software"),
            step("Program. It fails: target device ID is an invalid device ID. Nothing answered. The panel says why: the chip sits at the wrong mark.", "click @program", "log"),
            step("Select the seat. Its panel shows the socket and the jumpers. The chip's leg 1 is moved to the 8/14/18/20P mark.", "select ZIF1; click @mark", "mark"),
            step("And the cap of J1 is moved from 3 to 2. Now the 13 V goes to the pin where this chip has its MCLR.", "click @j1", "j1"),
            step("Back to the PICkit, and Program is pressed once more.", "select PG1; click @program", "program"),
            step("Complete. The same PICkit, the same seat, another chip: only the mark and one jumper changed.", "", "log"),
            step("The chip is put back in its circuit, and its count runs on the four lights.", "select U1; click @socket", "part:LED1"),
            draw(Figure::Seat, 4, "Remember the message. Invalid device ID nearly always means the seat: the wrong mark, J1 in the wrong place, or the chip in backwards. Check those before anything else."),
        ],
    },
    Tour {
        id: "pic-icsp",
        title: "Programming a PIC where it sits: five wires",
        gist: "In-circuit serial programming: the PICkit's pins, the legs they go to, and what to keep free.",
        course: Course::Chips,
        cover: (Figure::Icsp, 3),
        start: Start::Example("icsp"),
        steps: &[
            draw(Figure::Icsp, 0, "A chip does not have to leave its circuit to be programmed. Five wires from the PICkit to the right legs are enough. This is called in-circuit serial programming."),
            draw(Figure::Icsp, 1, "Pin 1 of the PICkit is at the arrow on its case: 13 V, to MCLR. Pin 2 is the supply, pin 3 ground. Pin 4 is the data, to RB7. Pin 5 is the clock, to RB6. Pin 6 stays free."),
            step("Here they are, wired to a PIC16F877A on its board. The two at the top go over the chip to legs 40 and 39.", "", "part:PG1"),
            step("The 13 V wire goes to MCLR, leg 1. R1 is still there, to hold MCLR high when the PICkit lets go. It also keeps the 13 V away from the supply.", "", "part:R1"),
            step("Select the PICkit. The list under its buttons checks each of the five wires against the legs of the chip it finds.", "select PG1", "software"),
            step("This board has no supply of its own, so the PICkit must give it one. Power target circuit from tool is ticked.", "click @power", "power"),
            step("Then Program is pressed, as before.", "click @program", "program"),
            step("While it writes, the chip is stopped: 13 V on MCLR is what tells it to listen instead of run.", "", "part:U1"),
            step("Done, and the PICkit lets go. The program starts at once, and the lights blink.", "", "part:LED1"),
            step("Two things to mind on a board of your own. Keep RB6 and RB7 free of anything that loads them heavily. And give the board five pins in a row for the PICkit: a programming header.", "", ""),
        ],
    },
    Tour {
        id: "esp32",
        title: "The ESP32: a board with a radio",
        gist: "What it has that an Arduino lacks, and the three rules it brings: 3.3 V, its hunger, and pins by number.",
        course: Course::Chips,
        cover: (Figure::Table(&T_ESP_VS), 3),
        start: Start::Example("esp-blink"),
        steps: &[
            draw(Figure::Table(&T_ESP_VS), 2, "An ESP32 is a whole computer and a radio in one chip, on a board the size of a thumbnail. Beside an Arduino Nano it is ten times as fast, and holds a program more than a hundred times as long."),
            draw(Figure::Table(&T_ESP_VS), 3, "And it has what the Nano lacks: a radio for Wi-Fi and for Bluetooth. A board that can join a network can serve a page, ask for the hour, or talk to another board across a house."),
            draw(Figure::Kinds(K_ESP_RULES), 0, "It has rules of its own. Its pins are at 3.3 V, and 3.6 V is the most one of them stands. A sensor that gives 5 V ends the chip."),
            draw(Figure::Kinds(K_ESP_RULES), 2, "It is hungry: 80 mA while its radio listens, and bursts of 350 mA when it sends. And its pins go by numbers. On this small board GPIO 8 is its own blue light, which is lit while the pin is low."),
            draw(Figure::Working(W_ESP_LED), 2, "An LED on a pin has its resistor worked out for 3.3 V. The 220 ohms that give 14 mA on an Arduino give 6.4 mA here: less bright, and still plenty."),
            step("Here is the smallest board of the family, with an LED on GPIO 8. The sketch blinks that pin. The light of the board and the LED take turns: the one is lit while the pin is low, the other while it is high.", "", "part:U1"),
            step("Select the board. Its sketch is the blink that an Arduino runs. LED_BUILTIN is the light each board has of its own, and on this one that is GPIO 8.", "select U1", "its-sketch"),
            step("Its serial port says what the sketch prints. And every board of this family has two buttons: Reset starts the sketch anew, and BOOT is a button the sketch can read.", "", "it-says"),
            step("Reset is pressed, and the sketch begins again from its first line. The circuits of the Arcade Club go on from here: a page it serves, the hour from the network, two boards and a broker.", "set U1=reset", "it-says"),
        ],
    },
    Tour {
        id: "esp-socket",
        title: "A live page: a line that stays open",
        gist: "Why a page that only asks cannot follow a knob, what a WebSocket is, and a board that speaks when it has something to say.",
        course: Course::Chips,
        cover: (Figure::Table(&T_WS_VS), 3),
        start: Start::Example("esp-socket"),
        steps: &[
            draw(Figure::Table(&T_WS_VS), 1, "A web page is asked for, answered, and the line is closed. That suits a page with two buttons. It does not suit a dial that should follow a knob: the page would have to ask again and again, and mostly for nothing new."),
            draw(Figure::Table(&T_WS_VS), 3, "A WebSocket begins as such a request, and then stays open. From then on either side may speak at any moment, in messages of a few letters. The board says knob 55 when the knob moves. The page says led 128 when its slider does."),
            step("Here is a board with a knob on GPIO 3 and an LED on GPIO 7. Select it and read its serial port: it has joined the Wi-Fi, its page is at port 80, and its WebSocket waits at port 81.", "select U1", "it-says"),
            work(W_WS_KNOB, 3, "The knob does not hang on the 3.3 V directly. R2 above it takes a quarter, so that the knob ends at 2.48 V. This pin measures up to 2.5 V, and what is above that it cannot tell apart.", "", "part:R2"),
            step("The sketch looks at the knob twenty times a second, and speaks only when it has moved by two parts in a hundred. A line that is open costs nothing while nothing is said.", "", "its-sketch"),
            step("Now it is yours. Press Open its page in the panel, and the page opens in the browser of this computer. Turn the knob here: the bar on the page moves with it, and the page counts the messages it was sent.", "set RV1=0.3", "panel"),
            step("Move the slider of the page: the LED on GPIO 7 dims with it, and the serial port prints each word the page says. Hold the BOOT button of the board, and a dot on the page lights. Both ways, at once: that is the line.", "", "part:LED1"),
        ],
    },
    Tour {
        id: "esp-boards",
        title: "Boards on one Wi-Fi: one serves, one asks",
        gist: "An address from the router, a name that stays, and two boards of which one waits and the other asks.",
        course: Course::Chips,
        cover: (Figure::Kinds(K_WIFI_BOARDS), 3),
        start: Start::Example("esp-mirror"),
        steps: &[
            draw(Figure::Kinds(K_WIFI_BOARDS), 1, "Two boards in one house are to act together: a switch here, a light there. Both join the same Wi-Fi. They do not hear each other directly. Everything goes through the router, which gives each of them an address."),
            draw(Figure::Kinds(K_WIFI_BOARDS), 2, "The address is a number, and the router may give another one tomorrow. So the first board also takes a name, light dot local, and the second asks for it by that name."),
            draw(Figure::Kinds(K_WIFI_BOARDS), 3, "One of the two is a server. It waits, and answers. The other is a client. Twice a second it asks one short question, what is your light, and gets one short answer."),
            step("Here they are. The first board serves the page with two buttons of an earlier lesson. Select the second and read its serial port: it joined, asked the other, and was told that its light is off.", "select U2", "it-says"),
            step("Its sketch is short. It gets the address light dot local, slash state, looks for the word led in the answer, and switches its own pin to match. Then it waits half a second and asks again.", "", "its-sketch"),
            step("Now it is yours. Select the first board and press Open its page. Switch its light on from the page: within half a second the second board has asked, and its LED follows.", "select U1", "panel"),
            step("And when the first board is gone? Its cable is pulled. The second goes on asking, gets no answer, and says so. A design has to decide what a follower does then. This one keeps its light as it was.", "set U1=cable:out; select U2", "it-says"),
            step("The cable goes back in, the first board starts and joins again, and the questions are answered once more. With no router at all, boards can still talk: that is the next lesson.", "set U1=cable:in", "it-says"),
        ],
    },
    Tour {
        id: "esp-now",
        title: "Board to board with no router: ESP-NOW",
        gist: "An address from the factory, a frame of 250 bytes, and two boards that find each other with nothing to join.",
        course: Course::Chips,
        cover: (Figure::Kinds(K_NOW), 3),
        start: Start::Example("esp-now"),
        steps: &[
            draw(Figure::Kinds(K_NOW), 0, "A Wi-Fi needs a router, a password, and some seconds to join. Two boards in a field have none of that. Their radios can still talk directly. Every chip has an address of its own from the factory: six bytes."),
            draw(Figure::Kinds(K_NOW), 1, "With ESP-NOW a board sends a frame of up to 250 bytes straight to such an address. Or to all ones, which means everybody in reach. There is nothing to join."),
            draw(Figure::Kinds(K_NOW), 3, "The sender is told whether the frame arrived. And it is quick: a board can wake, send and sleep again within a few thousandths of a second. That is what a sensor on a battery wants."),
            step("Here are two boards with the same sketch. Select the first and read its serial port. It says its own address. Once a second it calls to everybody, and the other board answers it alone.", "select U1", "it-says"),
            step("The sketch has two halves. One sends a call each second. The other is run by the radio whenever a frame comes in: for a call it sends an answer back to the caller, and for an answer it blinks the LED.", "", "its-sketch"),
            step("The second board is unplugged. The first goes on calling, and after five calls with no answer it says so: nobody answers. Its LED stays dark.", "set U2=cable:out", "it-says"),
            step("It is plugged in again, starts, and hears the next call. Within a second the answers are back. Neither board ever knew the name of a network: that is the whole of ESP-NOW.", "set U2=cable:in", "it-says"),
        ],
    },
    Tour {
        id: "spi-wires",
        title: "Four wires to a chip: SPI",
        gist: "A clock, two lines of data and a wire that says who is meant: how a board talks to a radio, a card or a display.",
        course: Course::Chips,
        cover: (Figure::Table(&T_SPI), 3),
        start: Start::Example("nrf-link"),
        steps: &[
            draw(Figure::Table(&T_SPI), 0, "A board talks to a radio chip, a memory card or a display over four wires. The first is a clock, and the board drives it. Each tick of the clock is one bit."),
            draw(Figure::Table(&T_SPI), 2, "Two wires carry the bits. On one the board speaks and the chip listens. On the other the chip speaks. They go at the same time: with every tick a bit goes out and a bit comes back."),
            draw(Figure::Table(&T_SPI), 3, "The fourth wire says who is meant. While it is low, this chip listens. So several chips can share the first three wires, each with a select wire of its own. There are no addresses, as there are on a bus of two wires."),
            draw(Figure::Working(W_SPI), 3, "It is fast. To read one register of the radio, the board sends its number and clocks one byte back: sixteen ticks. At four million ticks a second, that takes four millionths of a second."),
            step("Here it is on a real radio. Pins 13, 12 and 11 of the board are the clock and the two data wires: on this board they are fixed. The select wire may be any pin, and here it is pin 10.", "select A1", "part:A1"),
            step("The radio has a fifth wire of its own, CE, on pin 9: it tells the chip when to send or to listen. And it wants 3.3 V, which the regulator U1 makes from the 5 V of the board. Its pins stand 5 V. Its supply does not.", "select RF1", "part:RF1"),
            step("Select the board and read what it prints. Each packet was handed over these four wires, sent, and answered. When a wire is wrong, the first thing a sketch notices is that the chip does not answer.", "select A1", "it-says"),
        ],
    },
    Tour {
        id: "lora-registers",
        title: "LoRa on a bus: from its registers to a line of text",
        gist: "A chip with a hundred numbered boxes: where the frequency lives, how a packet is sent, and the one box that sets how far it goes.",
        course: Course::Chips,
        cover: (Figure::Table(&T_LORA_REG), 4),
        start: Start::Example("lora-link"),
        steps: &[
            draw(Figure::Table(&T_LORA_REG), 2, "A LoRa module is a chip with about a hundred registers: numbered boxes that each hold a byte. Nothing is set by wires. The frequency is three bytes, in boxes 6, 7 and 8. The spreading factor is half a byte in box 30."),
            draw(Figure::Table(&T_LORA_REG), 4, "A packet is sent by writing its bytes into box 0, one after another, and then one byte more into the box that sets what the chip is doing. The chip does the rest, and raises a flag in box 18 when it is done."),
            draw(Figure::Working(W_LORA_FRF), 3, "The frequency is not written in hertz. The chip counts in steps of its crystal, 61 Hz each. For 433 MHz that is seven million steps, which fit in three bytes."),
            step("Nobody writes those bytes by hand. A library does. The sketch says begin at 433 million, and the library works out the three bytes and sends them over the bus of four wires. Select the first board and read its sketch.", "select U1", "its-sketch"),
            step("Print works on the radio as it does on the serial port. Begin packet, print, end packet: the words go into box 0 byte by byte, and are in the air for 41 thousandths of a second.", "", "it-says"),
            step("The second board lists what its radio takes: the words, how strong they came in, and how far above the noise. Its radio raised a wire of its own to say that a packet had arrived.", "select U2", "it-says"),
            draw(Figure::Working(W_LORA_AIR), 2, "One box sets how far it reaches. Each step of the spreading factor doubles the time a symbol takes: from one thousandth of a second at 7 to 33 at 12. What is sent more slowly is heard fainter."),
            step("Both knobs are turned to the top: spreading factor 12. The same nine letters are now in the air for a whole second. Both ends must agree on that box, or the receiver hears nothing at all.", "set RV1=0.9; set RV2=0.9; select U1", "it-says"),
        ],
    },
    Tour {
        id: "scope",
        title: "The oscilloscope, control by control",
        gist: "Volts per square, time per square, the trigger, and Kislap's own scope.",
        course: Course::Tools,
        cover: (Figure::ScopeRead, 2),
        start: Start::Example("rc"),
        steps: &[
            step("The oscilloscope is the most useful instrument on the bench. It draws a voltage against time. Let us learn its controls.", "", "scope"),
            draw(Figure::ScopeRead, 0, "The screen is a grid of squares. Up and down is voltage. Each square is worth so many volts: that is the volts per division."),
            draw(Figure::ScopeRead, 1, "Left to right is time. Each square is worth so much time: the time per division. Make it smaller to stretch a fast signal out. Make it larger to see more waves."),
            draw(Figure::ScopeRead, 2, "A wave never stands still, so the scope needs a rule for when to start drawing. That rule is the trigger: start each sweep when the signal rises through this level. Then every sweep lands on the last, and the picture is steady."),
            step("In Kislap, the time per division is at the top of the scope, with two arrows to change it.", "", "scope"),
            step("The volts per division are chosen for you, so that the trace always fits. The numbers under the grid say what one square is worth.", "", "scope"),
            step("Each channel has its own colour, and its own line of readings: the average, the peak to peak, and the frequency.", "", "scope"),
            step("To look at any wire, press P and click it. Click it again to take the probe off. There are four channels.", "", "canvas"),
            step("And when things happen too fast to follow, slow the circuit's own time down, with the box at the top.", "", "top"),
        ],
    },
    Tour {
        id: "scope-measure",
        title: "Measuring with the oscilloscope",
        gist: "Peak, peak to peak and RMS, frequency from squares, and phase.",
        course: Course::Tools,
        cover: (Figure::ScopeRead, 4),
        start: Start::Example("rc"),
        steps: &[
            draw(Figure::ScopeRead, 0, "To measure a voltage, count squares. This wave is 4 squares tall, at 1 V a square. So it is 4 V from its lowest point to its highest. That is its peak to peak."),
            draw(Figure::ScopeRead, 4, "A sine wave has three sizes. Peak to peak: 4 V. Peak: half of that, 2 V. And RMS, the one that matters for power: 0.707 times the peak, 1.41 V. A multimeter shows RMS."),
            draw(Figure::ScopeRead, 1, "To measure a frequency, count squares across one whole wave. Here, 5 squares, at 200 µs each."),
            draw(Figure::Working(W_SCOPE_F), 2, "That is 1 millisecond. Frequency is one, divided by that: 1000 waves a second. 1 kHz."),
            draw(Figure::ScopeRead, 3, "With two channels you can measure how late one signal is. The blue wave crosses the middle 125 µs after the yellow one."),
            draw(Figure::Working(W_SCOPE_PHASE), 2, "As a share of the whole wave, times 360: that is 45 degrees of phase."),
            step("Kislap does this counting for you. The readings beside the picture give the peak to peak and the frequency of each channel.", "", "scope"),
            step("But count the squares yourself a few times. On a real bench, that is how you know the scope is telling the truth.", "", "scope"),
        ],
    },
    Tour {
        id: "meters",
        title: "The voltmeter and the ammeter",
        gist: "Across for volts, in the path for amps, and what a meter does to a circuit.",
        course: Course::Tools,
        cover: (Figure::Kinds(K_METERS), 2),
        start: Start::Example("divider"),
        steps: &[
            draw(Figure::Kinds(K_METERS), 0, "Two meters, two rules. A voltmeter measures the push between two points. So it goes across the part: one lead on each side."),
            draw(Figure::Kinds(K_METERS), 1, "An ammeter measures the flow. The current has to go through it. So you break the circuit, and put the meter in the gap."),
            draw(Figure::Kinds(K_METERS), 2, "Never put an ammeter across a battery. It is almost a piece of wire, and it will short the battery out."),
            step("This circuit has a voltmeter on the output of a divider. It reads the voltage directly.", "", "part:VM1"),
            step("A real voltmeter takes a tiny current itself: it is like a resistor of 10 megohms. Across a divider made of large resistors, that pulls the reading down. Kislap's meters do the same, so that you can see it happen.", "", "part:VM1"),
            step("You find both meters among the parts, on the left.", "", "palette"),
        ],
    },
    Tour {
        id: "net-label",
        title: "A wire by its name",
        gist: "Two labels with the same name are one wire: what that does for a drawing, and what one wrong letter does.",
        course: Course::Tools,
        cover: (Figure::Kinds(K_LABEL), 3),
        start: Start::Example("nrf-link"),
        steps: &[
            draw(Figure::Kinds(K_LABEL), 0, "A radio module has eight legs, and seven of them go to a board. Drawn as lines, seven wires cross whatever lies between, and nobody can follow them. A label does the same work without the line: a name, set on the end of a wire."),
            draw(Figure::Kinds(K_LABEL), 1, "Two wire ends with the same name are one wire. It makes no difference how far apart they are. The drawing is left with short stubs with words on them, and the words say what each wire is for."),
            draw(Figure::Kinds(K_LABEL), 3, "The names must be exact. SCK1 and SCK2 are two wires. That is used here on purpose: there are two boards, each with a clock line of its own, and their names keep them apart. A supply can go by a name as well."),
            step("Here are two boards, each with a radio. Not one long line joins a board to its radio. Look at pin 13 of the first board: a stub, and the name SCK1.", "select NET1", "part:NET1"),
            step("And here is the same name again, at the clock leg of its radio. The two stubs are one wire: when the board ticks its clock, this leg ticks.", "select NET2", "part:NET2"),
            step("A label is a part like any other. It is among the parts, under Label, and its name is typed in its panel. Give two labels the same name, and they are joined. Change one letter, and they are apart again.", "select NET1", "panel"),
            step("One letter is changed: SCK9. The clock of the board now ends in the air. The radio hears no ticks, and the sketch says that its radio does not answer. Kislap says it too: this label is the only one of its name.", "set NET1=name:SCK9; select A1", "it-says"),
            step("The name is put back, and the link works again. Use labels for buses and for supplies, and lines for what is short. A drawing is read far more often than it is drawn.", "set NET1=name:SCK1", "canvas"),
        ],
    },
    Tour {
        id: "wave",
        title: "What a radio wave is",
        gist: "Wavelength, frequency, and why antennas are the size they are.",
        course: Course::Radio,
        cover: (Figure::Wave, 1),
        start: Start::Radio("lora"),
        steps: &[
            draw(Figure::Wave, 0, "Radio is a wave of electricity and magnetism. It leaves an antenna and travels at the speed of light."),
            draw(Figure::Wave, 1, "The length of one wave is its wavelength. How many waves pass in a second is its frequency."),
            draw(Figure::Wave, 2, "The two go together. LoRa at 433 MHz has waves 69 cm long. Wi-Fi at 2.4 GHz has waves of 12 and a half cm."),
            draw(Figure::Wave, 3, "An antenna works best when it fits its wave. About a quarter of a wavelength is right: 17 cm for LoRa, 3 cm for Wi-Fi."),
            draw(Figure::Wave, 3, "That is why a 433 MHz antenna is long, and the antenna inside your phone is tiny."),
            step("So the first question about any radio is: what frequency? Everything else follows from it.", "", ""),
        ],
    },
    Tour {
        id: "match",
        title: "Why an antenna must match",
        gist: "What bounces back when it does not, and what SWR means.",
        course: Course::Radio,
        cover: (Figure::Bounce, 3),
        start: Start::Radio("chip"),
        steps: &[
            draw(Figure::Bounce, 0, "A radio sends its power down a line to the antenna."),
            draw(Figure::Bounce, 1, "If the antenna looks to the radio exactly as the radio expects, all of the power goes out. That is a match."),
            draw(Figure::Bounce, 2, "If it does not, part of the wave bounces off the antenna and comes back, like a wave hitting a wall."),
            draw(Figure::Bounce, 3, "What comes back is wasted. Here 12 % returns, and only 88 % is sent."),
            draw(Figure::Bounce, 4, "The number for this is the standing wave ratio, SWR. 1 is perfect. Up to 2 is good enough. Much more, and you lose range, and can even harm the radio."),
            step("What a radio expects is a resistance: 50 Ω for most radios, 35 Ω for an ESP32 chip.", "", "chain"),
            step("Making an antenna look like that is called matching. The tool for it is the Smith chart, which is the next lesson.", "", "chart"),
        ],
    },
    Tour {
        id: "chart",
        title: "The Smith chart, from nothing",
        gist: "It is a map of antennas, and the middle is where you want to be.",
        course: Course::Radio,
        cover: (Figure::Smith, 3),
        start: Start::Radio("chip"),
        steps: &[
            draw(Figure::Smith, 0, "The Smith chart looks hard. It is not. Start with a line of resistances: none at the left end, endless at the right."),
            draw(Figure::Smith, 0, "In the middle is the resistance the radio wants. Here that is 35 Ω."),
            draw(Figure::Smith, 1, "But an antenna is never only a resistance. It also acts a little like a coil, or a little like a capacitor. So the line grows into a circle: coil above, capacitor below."),
            draw(Figure::Smith, 2, "Every point in this circle is one possible antenna. The fine lines are like the lines on a map: they let you read off the numbers."),
            draw(Figure::Smith, 3, "Two places matter most. The middle is a perfect match: nothing comes back. The rim is the worst: everything comes back."),
            draw(Figure::Smith, 3, "So the whole chart asks one thing: how far is this antenna from the middle?"),
            draw(Figure::Smith, 4, "Here is our antenna. It sits below the middle, so it is a little like a capacitor."),
            step("And here is the same dot on the real chart. Matching means walking it to the middle. How, is the next lesson.", "", "chart"),
        ],
    },
    Tour {
        id: "moving",
        title: "Moving the dot: coils and capacitors",
        gist: "What an inductor and a capacitor each do to the dot on the chart.",
        course: Course::Radio,
        cover: (Figure::Smith, 7),
        start: Start::Radio("chip"),
        steps: &[
            draw(Figure::Smith, 4, "Our antenna is the white dot. We want it in the middle."),
            draw(Figure::Smith, 5, "Put a coil in the path, an inductor in series, and the dot climbs, round a circle."),
            draw(Figure::Smith, 6, "Then a capacitor from the path to ground swings it down, into the middle."),
            draw(Figure::Smith, 7, "Two small parts, and the antenna is matched. All of the power gets through."),
            step("Now on the real bench. Here is the same antenna, the white dot.", "", "chart"),
            step("Add a part: an inductor in series. Its path starts at the antenna and climbs.", "move @add; bench add coil", "chart"),
            step("You can drag the dot at the end of the path to make the coil bigger or smaller. Or let Kislap find both parts: press Match it for me.", "click @match", "chain"),
            step("Watch them walk the dot to the middle.", "redraw", "chart"),
            step("Now try the lessons on this bench. Each one is a different antenna to match.", "", "chain"),
        ],
    },
    Tour {
        id: "bench",
        title: "The radio bench: what is on the screen",
        gist: "The chain, the chart, the answer, and the one button that matters.",
        course: Course::Radio,
        cover: (Figure::Bench, 1),
        start: Start::Radio("chip"),
        steps: &[
            step("This is the radio bench. It looks busy, so let us take it one part at a time.", "", ""),
            draw(Figure::Bench, 0, "It has three parts. On the left, the chain from the radio to the antenna. In the middle, the Smith chart. On the right, the answer: how much power gets through, and how far it reaches."),
            step("On the left is the chain: the radio at the top, the antenna at the bottom, and between them the parts you add.", "", "chain"),
            step("At the top of it is the lesson, with numbered things to do. Each one is ticked when you have done it.", "", "chain"),
            step("In the middle is the Smith chart. The white dot is the antenna. The gold ring is what the radio sees.", "", "chart"),
            step("The green circle is the target. Inside it, the match is good enough.", "", "chart"),
            step("On the right is the answer: how much of the radio's power reaches the antenna, and how much comes back.", "", "readings"),
            step("Below that is how far the link can reach, between two stations like this one.", "", "readings"),
            step("The big button does the matching for you. Press it, and watch.", "click @match", "chain"),
            step("The parts it chose appear in the chain, and their paths on the chart.", "redraw", "chart"),
            step("At the top right, Simple shows only this. Everything adds the numbers and the formulas, for when you want them.", "", "top"),
            step("Start with the first lesson on the left, and do what it asks. That is the fastest way to learn the chart.", "", "chain"),
        ],
    },
    Tour {
        id: "smith",
        title: "Matching an antenna on the Smith chart",
        gist: "A chip antenna and an ESP32-S3: two parts, then parts you can buy.",
        course: Course::Radio,
        cover: (Figure::Smith, 6),
        start: Start::Radio("chip"),
        steps: &[
            step("A radio only gives all of its power to an antenna that looks the way it expects. This chip, an ESP32-S3, expects 35 Ω.", "", "chain"),
            step("This is a Smith chart. Every point on it is an impedance, and the middle is a perfect match.", "", "chart"),
            step("The white dot is our antenna. It sits below the middle, so it behaves a little like a capacitor, and 12 % of the power comes back to the radio.", "", "readings"),
            step("Two parts can move the dot to the middle. Kislap works them out: press Match it for me.", "click @match", "chain"),
            step("First an inductor in series lifts the dot along a circle. Then a capacitor to ground swings it into the middle.", "redraw", "chart"),
            step("Now all of the power reaches the antenna. But nobody sells an inductor of 2.34 nH.", "", "readings"),
            step("So we round to parts that are sold: 2.4 nH and 0.91 pF. The dot hardly moves. That is engineering: close enough, with parts you can buy.", "click @round", "chart"),
            step("The curve at the bottom shows the match frequency by frequency. The dip is where little comes back, and it should sit on the band the radio uses.", "detail on", "sweep"),
            step("And on the right is how far the link reaches. Change the antenna, the cable or the radio, and see what each one costs.", "", "readings"),
        ],
    },
    Tour {
        id: "reach",
        title: "How far a link reaches",
        gist: "Why a signal fades with distance, and three ways to go further.",
        course: Course::Radio,
        cover: (Figure::Reach, 2),
        start: Start::Radio("lora"),
        steps: &[
            draw(Figure::Reach, 0, "A radio signal spreads out as it travels, so it gets weaker with distance."),
            draw(Figure::Reach, 1, "Twice as far, and only a quarter of the strength arrives."),
            draw(Figure::Reach, 2, "Every receiver has a weakest signal it can still hear. Where the signal sinks below that, the link ends. That distance is the reach."),
            draw(Figure::Reach, 3, "To reach further you can raise the antennas, use a better antenna, or pick a slower setting, which hears weaker signals."),
            step("The bench works this out for you, here on the right. This is LoRa at 433 MHz, with its small coil antenna.", "", "readings"),
            step("Now set the radio from SF7 to SF12, the slowest setting.", "bench mode 2", "chain"),
            step("It reaches further, because a slow signal can still be heard when it is much weaker.", "", "readings"),
            step("These distances are for open ground with nothing in the way. Walls and trees take most of it: indoors, expect a tenth.", "", ""),
        ],
    },
    Tour {
        id: "db",
        title: "Decibels and dBm",
        gist: "Twice is 3 dB, ten times is 10 dB, and 0 dBm is one milliwatt.",
        course: Course::Hand,
        cover: (Figure::Decibel, 3),
        start: Start::Radio("nrf"),
        steps: &[
            draw(Figure::Decibel, 0, "Radio powers are spread over an enormous range. A transmitter sends a tenth of a watt. A receiver hears a millionth of a millionth of that. Decibels put such numbers on one small scale."),
            draw(Figure::Decibel, 1, "A decibel says how many times larger, not how much. Twice the power is always plus 3 dB."),
            draw(Figure::Decibel, 2, "Ten times the power is plus 10 dB."),
            draw(Figure::Decibel, 3, "And because they count multiplying, decibels simply add. A hundred times is 10 plus 10: 20 dB."),
            draw(Figure::Table(&T_DB), 4, "Going down works the same. Half is minus 3 dB. A tenth is minus 10."),
            draw(Figure::Decibel, 4, "dBm is a real power: decibels compared with one milliwatt. 0 dBm is 1 mW. 20 dBm is 100 mW, which is what an ESP32 sends. And minus 100 dBm is what a good receiver can still hear."),
            step("On the bench, switch to Everything, and each gain and each loss is listed in decibels, with the total under them.", "detail on", "readings"),
        ],
    },
    Tour {
        id: "impedance",
        title: "Impedance: resistance and reactance",
        gist: "What coils and capacitors do to AC, and what 28 − j22 Ω means.",
        course: Course::Hand,
        cover: (Figure::Reactance, 3),
        start: Start::Radio("chip"),
        steps: &[
            draw(Figure::Reactance, 0, "A resistor resists the same at every frequency. But a radio signal is AC, and to AC, coils and capacitors resist as well."),
            draw(Figure::Reactance, 1, "A coil resists more, the higher the frequency. Think of the heavy wheel in the pipe: the faster you try to shake it to and fro, the harder it fights."),
            draw(Figure::Reactance, 2, "A capacitor resists less, the higher the frequency. It is a small tank: quick ripples pass straight through it."),
            draw(Figure::Formula(&F_Z), 0, "This kind of resisting is called reactance. Together with resistance it makes impedance, written Z."),
            draw(Figure::Formula(&F_Z), 1, "R is the resistance. It really uses power up. In an antenna, that is the power that leaves as radio waves."),
            draw(Figure::Formula(&F_Z), 2, "X is the reactance. It only stores power for a moment, and gives it back. Plus means it acts like a coil. Minus, like a capacitor."),
            draw(Figure::Formula(&F_Z), 3, "The letter j is only a label. It says: do not add this to the resistance. They are two different things."),
            draw(Figure::Formula(&F_Z), 4, "So our chip antenna, 28 minus j 22 Ω, has 28 Ω of resistance, and acts a little like a capacitor."),
            draw(Figure::Reactance, 3, "A coil's plus and a capacitor's minus can cancel. Where they do, only resistance is left. That is the whole trick of matching."),
            step("On the bench, the antenna's impedance is written under its name, and the white dot shows it on the chart.", "", "chain"),
        ],
    },
    Tour {
        id: "gamma",
        title: "The reflection coefficient",
        gist: "One number for how much bounces back, and how to work it out.",
        course: Course::Hand,
        cover: (Figure::Formula(&F_GAMMA), 4),
        start: Start::Radio("chip"),
        steps: &[
            draw(Figure::Bounce, 2, "When a wave reaches an antenna that does not match, part of it bounces back. How large a part is given by one number."),
            draw(Figure::Formula(&F_GAMMA), 0, "It is called the reflection coefficient, and written with the Greek letter gamma."),
            draw(Figure::Formula(&F_GAMMA), 1, "Gamma is the share of the wave's voltage that returns. Zero means nothing comes back. One means all of it does."),
            draw(Figure::Formula(&F_GAMMA), 2, "You get it from two impedances: the load, and what the line expects. Their difference, over their sum."),
            draw(Figure::Formula(&F_GAMMA), 3, "Take an antenna of 75 Ω, on a radio made for 50."),
            draw(Figure::Formula(&F_GAMMA), 4, "25 over 125 is 0.2. A fifth of the voltage comes back."),
            draw(Figure::Working(W_GAMMA_POWER), 3, "Power goes with the square. 0.2 times 0.2 is 0.04. So only 4 % of the power returns. Not bad at all."),
            step("On the bench, gamma is how far the dot is from the middle of the chart. In the middle it is zero. On the rim it is one.", "", "chart"),
        ],
    },
    Tour {
        id: "swr",
        title: "SWR: by hand, and in Kislap",
        gist: "What a standing wave is, the formula, a worked example, and what it costs.",
        course: Course::Hand,
        cover: (Figure::Standing, 3),
        start: Start::Radio("chip"),
        steps: &[
            draw(Figure::Standing, 0, "Send a wave down a matched line, and it only travels forward. The voltage is the same height everywhere along the line."),
            draw(Figure::Standing, 1, "With a mismatch, a second wave comes back the other way."),
            draw(Figure::Standing, 2, "The two add up. In some places they help each other, in others they cancel. That pattern stands still: a standing wave. The voltage is now high in some places, and low in others."),
            draw(Figure::Standing, 3, "The standing wave ratio, SWR, is the highest voltage on the line, divided by the lowest."),
            draw(Figure::Formula(&F_SWR), 0, "You do not have to measure along the line. SWR follows from gamma."),
            draw(Figure::Formula(&F_SWR), 1, "One plus gamma, over one minus gamma."),
            draw(Figure::Formula(&F_SWR), 2, "For the 75 Ω antenna, gamma was 0.2. That gives 1.2, over 0.8."),
            draw(Figure::Formula(&F_SWR), 3, "That makes an SWR of 1.5. Very good."),
            draw(Figure::Table(&T_SWR), 2, "What does it cost? At 1.5, only 4 % comes back. At 2, 11 %. Up to 2 is usually called good enough."),
            draw(Figure::Table(&T_SWR), 4, "At 3, a quarter of the power returns. At 6, half."),
            draw(Figure::Standing, 4, "And with no antenna at all, everything comes back. The SWR is endless. That can damage a transmitter. Never switch one on without its antenna."),
            step("In Kislap, switch the bench to Everything, and the SWR is written on the right, with the share that comes back.", "detail on", "readings"),
        ],
    },
    Tour {
        id: "returnloss",
        title: "Return loss, and what a mismatch really costs",
        gist: "The bounce in decibels, and why a poor match costs less than people fear.",
        course: Course::Hand,
        cover: (Figure::Table(&T_RL), 3),
        start: Start::Radio("swr"),
        steps: &[
            draw(Figure::Bounce, 3, "Engineers also give the bounce in decibels. That is the return loss: how much weaker the returning wave is than the one going forward."),
            draw(Figure::Formula(&F_RL), 1, "A large return loss is good. It means that very little comes back."),
            draw(Figure::Formula(&F_RL), 2, "For a gamma of 0.2, it is 14 dB."),
            draw(Figure::Table(&T_RL), 1, "SWR, return loss and gamma are three ways of saying one thing. An SWR of 1.5 is a return loss of 14 dB."),
            draw(Figure::Table(&T_RL), 2, "An SWR of 2 is 9.5 dB. Datasheets of antennas usually promise better than 10."),
            draw(Figure::Table(&T_RL), 3, "The last column is what you really lose because of the mismatch. Even at an SWR of 3, it is only 1.25 dB. A poor match costs range, but less than people fear."),
            step("What really costs is a long, thin cable. This exercise shows one. The SWR at the radio looks perfect, because the cable swallows the wave on its way to the antenna, and the echo on its way back.", "", "readings"),
        ],
    },
    Tour {
        id: "lmatch",
        title: "Designing a match by formula",
        gist: "The L network: a recipe of three sums, worked for a chip antenna.",
        course: Course::Hand,
        cover: (Figure::Working(W_LMATCH_PARTS), 3),
        start: Start::Radio("chip"),
        steps: &[
            draw(Figure::Kinds(K_L_NETWORK), 2, "Two parts can match any antenna to any radio: one in series, and one across. One of them is a coil, and the other a capacitor. It is called an L network, and there is a recipe for it."),
            draw(Figure::Working(W_LMATCH_Q), 1, "Our antenna has 28 Ω of resistance, and the radio wants 35. First, a number called Q. Divide the larger by the smaller: 1.25. Take one away: 0.25. Its square root is 0.5."),
            draw(Figure::Working(W_LMATCH_Q), 2, "The part in series must have a reactance of Q, times the smaller resistance: 0.5 times 28 is 14 Ω."),
            draw(Figure::Working(W_LMATCH_Q), 3, "The part across must have the larger resistance, over Q: 35 over 0.5 is 70 Ω."),
            draw(Figure::Working(W_LMATCH_PARTS), 1, "Now the antenna's own reactance. It is minus 22 Ω, like a capacitor. Our series coil has to cancel that first, and then add the 14. So the coil needs 36 Ω."),
            draw(Figure::Working(W_LMATCH_PARTS), 2, "Turn ohms into henries: divide by 2 pi, times the frequency. At 2.45 GHz, 36 Ω is 2.34 nH."),
            draw(Figure::Working(W_LMATCH_PARTS), 3, "And the capacitor: one, over 2 pi, times the frequency, times its 70 Ω. That is 0.93 pF."),
            step("Now press Match it for me, and compare. Kislap finds the same two parts: 2.34 nH, and 0.93 pF.", "click @match", "chain"),
            step("The recipe and the chart always agree. The chart lets you see why.", "redraw", "chart"),
        ],
    },
    Tour {
        id: "smithhand",
        title: "Matching by hand on the Smith chart",
        gist: "Normalise, plot, climb the circle, swing to the middle, read the parts off.",
        course: Course::Hand,
        cover: (Figure::SmithHand, 5),
        start: Start::Radio("chip"),
        steps: &[
            draw(Figure::SmithHand, 0, "Now the same match, drawn instead of calculated. First, divide the antenna's impedance by what the radio wants. 28 minus j 22, over 35, is 0.8 minus j 0.63. That is called normalising."),
            draw(Figure::SmithHand, 1, "Find the circle marked 0.8. It holds every impedance with that resistance. Follow it down to minus 0.63. That point is our antenna."),
            draw(Figure::SmithHand, 2, "A coil in series changes only the reactance. So the dot stays on its circle, and climbs. We stop where that circle crosses this other one: the circle that passes through the middle."),
            draw(Figure::SmithHand, 3, "Read how far it climbed: from minus 0.63, to plus 0.4. That is 1.03. Times 35 Ω, it is 36 Ω of coil: 2.34 nH. The same as the formula gave."),
            draw(Figure::SmithHand, 4, "A capacitor to ground moves the dot along the second circle, and that one leads straight into the middle. The distance along it is 0.5."),
            draw(Figure::SmithHand, 5, "0.5, divided by 35 Ω, is the size of the capacitor as a conductance. It works out to 0.93 pF. Two moves, and we are in the middle."),
            step("Two rules to remember. A part in series moves the dot along a circle of one resistance. A part to ground moves it along the mirror image of such a circle.", "", "chart"),
            step("Coils move the dot up. Capacitors move it down. With those four moves, you can walk from any point to the middle.", "", "chart"),
        ],
    },
    Tour {
        id: "handbench",
        title: "Match it yourself, on the bench",
        gist: "No button this time: two parts, placed by you, with the chart showing the way.",
        course: Course::Hand,
        cover: (Figure::SmithHand, 4),
        start: Start::Radio("chip"),
        steps: &[
            step("This is the chip antenna from the first exercise: the white dot, below the middle. This time no button will match it. You will.", "", "chart"),
            step("Switch on Match it yourself. Five parts come out: a coil and a capacitor in series, a coil and a capacitor to ground, and a cable.", "bench hand on", "hand"),
            step("The chart now has two dashed circles. They are the two roads into the middle. Land the dot on either one, and one more part finishes the match.", "", "chart"),
            step("At the dot, four arrows show where each part would take it. The blue ones ride a circle of resistance: parts in series. The violet ones ride a circle of conductance: parts to ground.", "", "chart"),
            step("Beside the chart, Kislap reads it for you: z, and its upside-down, y. Below that is the next move. It says there are two ways from here.", "", "chart"),
            step("We take a coil in series. Press its button. Its dot climbs the blue circle.", "move @parts; bench add coil", "parts"),
            step("Drag that dot until it lands on the dashed circle marked g equals one. Here, that is 2.4 nanohenries.", "bench size 0=2.4n", "chart"),
            step("The advice has changed. We are on the circle, and it has done the sum for us: what is left of y, turned into ohms, and into a capacitor to ground.", "", "chart"),
            step("So add a capacitor to ground. It comes in too big, and overshoots the middle.", "move @parts; bench add capacitor-to-ground", "parts"),
            step("Drag it back along the violet circle to one picofarad. The dot is in the middle, and the advice turns green.", "bench size 0=1p", "chart"),
            step("You did what Match it for me does, and you know why each part is there. On the right, nearly all of the power now reaches the antenna.", "", "readings"),
            step("One more switch: Only sizes that are sold. With it on, a dragged dot jumps from one real size to the next, so what you match with is what you can buy.", "bench real on", "hand"),
            step("Now take the parts out and try the other road: a capacitor to ground first, to the circle marked r equals one.", "", "chart"),
        ],
    },
    Tour {
        id: "line",
        title: "Transmission lines: coax, 50 Ω, and loss",
        gist: "What characteristic impedance is, and what a cable costs you.",
        course: Course::Hand,
        cover: (Figure::Table(&T_CABLES), 2),
        start: Start::Radio("cable"),
        steps: &[
            draw(Figure::Kinds(K_LINES), 0, "A radio signal cannot run along just any wire. It needs a transmission line: two conductors kept an exact distance apart. Coaxial cable is one: a wire inside a shield."),
            draw(Figure::Kinds(K_LINES), 1, "A track on a circuit board, over a ground plane, is another."),
            draw(Figure::Formula(&F_Z0), 1, "Every line has a characteristic impedance. It is not a resistance that a meter can measure. It is what the line looks like to a wave travelling along it."),
            draw(Figure::Formula(&F_Z0), 2, "It comes from the shape: how wide the shield is, compared with the wire inside."),
            draw(Figure::Formula(&F_Z0), 3, "And from the plastic between them."),
            draw(Figure::Formula(&F_Z0), 4, "Cables for radio are made to be 50 Ω. That is why radios and antennas are made for 50 Ω too: so that nothing bounces where they join."),
            draw(Figure::Table(&T_CABLES), 0, "A cable also turns power into heat: more at higher frequencies, and more the thinner it is. 10 m of thin RG-174, at 915 MHz, lose nearly 10 dB. Only a tenth arrives."),
            draw(Figure::Table(&T_CABLES), 2, "The same length of thick LMR-400 loses just over 1 dB."),
            step("This exercise has a dipole at the end of a cable. Change the cable, or its length, and watch what reaches the antenna.", "", "chain"),
        ],
    },
    Tour {
        id: "antenna-basics",
        title: "How an antenna works: pattern, gain, polarisation",
        gist: "Why length matters, where it sends, and what dBi means.",
        course: Course::Antennas,
        cover: (Figure::Aerial(Aerial::Dipole), 2),
        start: Start::Radio("cable"),
        steps: &[
            draw(Figure::Aerial(Aerial::Dipole), 0, "An antenna turns the current in a wire into a radio wave, and a wave back into current. The same antenna sends and receives."),
            draw(Figure::Aerial(Aerial::Dipole), 1, "It works because the current on it swings to and fro at the radio frequency. A wire about half a wavelength long suits that swing best. The current is largest in the middle, and zero at the ends."),
            draw(Figure::Aerial(Aerial::Dipole), 2, "No antenna sends equally in all directions. The shape of where it sends is called its pattern. A dipole sends best sideways, and nothing at all off its ends."),
            draw(Figure::Table(&T_GAIN), 2, "Gain says how much stronger an antenna is in its best direction than one that would send equally everywhere. It is given in dBi. A dipole has 2.15."),
            draw(Figure::Table(&T_GAIN), 3, "Gain is not free power. An antenna with gain takes power from the directions you do not need, and puts it where you do. A Yagi sends one way, 7 dBi strong."),
            draw(Figure::Kinds(K_POLARISED), 2, "One more thing: polarisation. The wave swings the way the antenna points, and both ends of a link must point the same way. One upright and one lying flat can lose 20 dB."),
            step("On the bench, the antenna's gain is part of how far the link reaches. Choose another antenna here, and watch the distance.", "", "chain"),
        ],
    },
    Tour {
        id: "dipole",
        title: "The half-wave dipole: design one by hand",
        gist: "One sum for its length, why it needs no matching, and how to hang it.",
        course: Course::Antennas,
        cover: (Figure::Aerial(Aerial::Dipole), 3),
        start: Start::Radio("cable"),
        steps: &[
            draw(Figure::Aerial(Aerial::Dipole), 0, "The half-wave dipole is the antenna all others are measured against. Two wires in a line, fed in the middle."),
            draw(Figure::Working(W_DIPOLE), 1, "Designing one is a single sum. First the wavelength in metres: 300, divided by the frequency in megahertz. For 433 MHz, that is 0.693 m."),
            draw(Figure::Working(W_DIPOLE), 2, "A dipole is half of that. In practice a little shorter, about 95 %, because a wave travels slower on a wire than in the air. 33 cm in all."),
            draw(Figure::Working(W_DIPOLE), 3, "So each half is 16 and a half cm of wire."),
            draw(Figure::Aerial(Aerial::Dipole), 3, "To the radio, a dipole looks like about 73 Ω. On a radio made for 50 Ω, that is an SWR of 1.5: good enough with no matching at all. That is why it is everybody's first antenna."),
            draw(Figure::Aerial(Aerial::Dipole), 2, "It sends best broadside. So hang it across the direction you want to reach, not pointing at it. And stand it upright if the other station's antenna is upright."),
            step("On the bench, this exercise uses the half-wave dipole. Its impedance and its gain are filled in, and the chart shows where it sits.", "", "chain"),
            step("A folded dipole is the same antenna with a second wire. It looks like 300 Ω: six times too much for the radio. The exercise called A folded dipole has you match it.", "", "top"),
        ],
    },
    Tour {
        id: "monopole",
        title: "The quarter-wave whip, and its ground plane",
        gist: "Half a dipole on a mirror: its length, its pattern, and the LoRa spring.",
        course: Course::Antennas,
        cover: (Figure::Aerial(Aerial::Whip), 2),
        start: Start::Radio("lora"),
        steps: &[
            draw(Figure::Aerial(Aerial::Whip), 0, "Cut a dipole in half, stand one half on a sheet of metal, and the metal acts as a mirror for the missing half. That is a quarter-wave whip."),
            draw(Figure::Working(W_WHIP), 2, "Its length is a quarter of a wavelength: about 71, divided by the frequency in megahertz, in metres. For 433 MHz, that is 16 cm. This is the antenna on most LoRa boards."),
            draw(Figure::Working(W_WHIP), 3, "For 2.45 GHz, it is only 3 cm."),
            draw(Figure::Aerial(Aerial::Whip), 1, "The metal under it is half of the antenna. It is called the ground plane. On a small board there is very little of it, and the antenna works badly. Give it a board, or wires, at least a quarter wave long."),
            draw(Figure::Aerial(Aerial::Whip), 2, "A whip sends equally all round the horizon, and nothing straight up. That suits anything that moves, or that does not know where the other station is."),
            draw(Figure::Aerial(Aerial::Whip), 3, "Over a good ground plane it looks like 36 Ω. Bending the ground wires downward brings it near 50."),
            step("The little spring that comes with LoRa modules is a whip wound up to save room. It is far shorter than a quarter wave, and it pays for that. This exercise shows how far it is from the middle.", "", "chart"),
        ],
    },
    Tour {
        id: "yagi",
        title: "The Yagi-Uda: gain from extra elements",
        gist: "Reflector, driven element and directors, with lengths for 433 MHz.",
        course: Course::Antennas,
        cover: (Figure::Aerial(Aerial::Yagi), 2),
        start: Start::Radio("cable"),
        steps: &[
            draw(Figure::Aerial(Aerial::Yagi), 0, "A Yagi is a dipole with company. Only one element is connected to the cable. The others are plain rods, which steer the wave."),
            draw(Figure::Table(&T_YAGI), 0, "Behind the dipole is the reflector. It is about 5 % longer, and it throws the wave forward."),
            draw(Figure::Table(&T_YAGI), 2, "In front are one or more directors, about 5 % shorter. They pull the wave onward."),
            draw(Figure::Table(&T_YAGI), 3, "The elements sit about a fifth of a wavelength apart."),
            draw(Figure::Aerial(Aerial::Yagi), 2, "The result is a beam. Three elements give about 7 dBi. That is three times the power of a dipole in one direction, and much less in all the others."),
            draw(Figure::Aerial(Aerial::Yagi), 3, "The price: the rods pull the dipole's impedance down to 20 or 30 Ω, so a Yagi needs matching. And it has to be pointed."),
            step("On the bench, choose the Yagi as the antenna, and see how much further the link reaches. Then remember: only in one direction.", "", "chain"),
        ],
    },
    Tour {
        id: "pcb-antenna",
        title: "Antennas on a circuit board, and their matching parts",
        gist: "Inverted-F and chip antennas, three rules of layout, and the three pads.",
        course: Course::Antennas,
        cover: (Figure::Aerial(Aerial::Pcb), 2),
        start: Start::Radio("chip"),
        steps: &[
            draw(Figure::Kinds(K_BOARD_ANTENNAS), 0, "On a small board, the antenna is often part of the board itself. An inverted-F antenna is just a track of copper, about a quarter wave long, folded over. It costs nothing."),
            draw(Figure::Kinds(K_BOARD_ANTENNAS), 1, "A chip antenna is a tiny ceramic block. It is smaller still, but less efficient, and fussy about what is near it."),
            draw(Figure::Aerial(Aerial::Pcb), 2, "Both work like a short whip. The copper of the board is the other half of the antenna, so the size of the board matters as much as the antenna itself."),
            draw(Figure::Kinds(K_BOARD_RULES), 0, "Three rules for both. One: keep copper away. No ground and no tracks under the antenna, on any layer. Its datasheet draws the area to keep clear."),
            draw(Figure::Kinds(K_BOARD_RULES), 1, "Two: put it at the edge of the board, pointing outward, away from batteries and metal cases."),
            draw(Figure::Kinds(K_BOARD_RULES), 2, "Three: between the radio chip and the antenna, always leave room for three small parts. Your first board will not be matched. With those pads, you can put that right without a new board."),
            draw(Figure::Kinds(K_L_KINDS), 2, "The parts that go on those pads are chip inductors and chip capacitors of size 0402: nanohenries and picofarads."),
            step("That is exactly this exercise. A chip antenna on a small board, 28 minus j 22 Ω, and an ESP32-S3 that wants 35.", "", "chain"),
            step("Match it, then round to real parts. Those are the two values you would order.", "click @match", "chain"),
        ],
    },
    Tour {
        id: "board-antenna",
        title: "Design a board antenna: by hand, then in Kislap",
        gist: "A quarter wave in copper, straight, folded or lying down: the sums, the window that draws it, and a footprint for KiCad.",
        course: Course::Antennas,
        cover: (Figure::Kinds(K_TRACE_KINDS), 2),
        start: Start::Radio("chip"),
        steps: &[
            draw(Figure::Kinds(K_TRACE_KINDS), 0, "An antenna can be drawn in the copper of the board itself. The simplest is a straight trace, a quarter of a wave long, standing away from the edge of the ground."),
            draw(Figure::Kinds(K_TRACE_KINDS), 1, "Fold that trace to and fro, and it is a meander. It takes far less height, and pays for it with a narrower band and a little less range."),
            draw(Figure::Kinds(K_TRACE_KINDS), 2, "Lay it down along the ground, join one end to ground, and feed it a little way along. That is the inverted F, which most small radio boards have."),
            draw(Figure::Working(W_BOARD_QUARTER), 1, "All three begin with the same sum. The wavelength is the speed of light over the frequency. At 2440 MHz, the middle of the Wi-Fi band, it is 122.9 mm."),
            draw(Figure::Working(W_BOARD_QUARTER), 2, "A quarter of that is 30.7 mm. In air, that would be the length."),
            draw(Figure::Working(W_BOARD_QUARTER), 3, "But a wave runs slower along copper that lies on a board. On a board 1.6 mm thick, the quarter wave is shorter by a factor of about 0.78. That makes 24 mm."),
            draw(Figure::Working(W_BOARD_F), 1, "For an inverted F, part of that length stands up from the ground: about 5.5 mm."),
            draw(Figure::Working(W_BOARD_F), 2, "The rest lies down. That is the arm: 24 less 5.5 is 18.4 mm."),
            draw(Figure::Working(W_BOARD_F), 3, "And it is fed 3.7 mm from its grounded end. That distance sets the match: nearer the ground, the radio sees fewer ohms. Further away, it sees more."),
            step("Now in Kislap. In the Radio menu, choose Design an antenna for a board. This window opens.", "antenna open", "antenna"),
            step("Choose the kind here. The inverted F is chosen now.", "antenna kind f", "ant-kinds"),
            step("The drawing is to scale. Below is the ground of the board. Above it is the trace, with its measures. The thin frame is the room that must stay free of other copper, on every layer.", "", "ant-drawing"),
            step("The dots are the current. It is greatest where the antenna is fed, and there is none at the open end. The voltage is the other way round: the open end glows where it is highest.", "", "ant-drawing"),
            step("On the right are the sums we did on the board, with the same answers: 24 mm, 5.5 mm, 18.4 mm and 3.7 mm.", "", "ant-sums"),
            step("Change the frequency to 915 MHz, for LoRa. The wave is longer, so every measure grows.", "antenna mhz 915", "ant-bands"),
            step("Standing straight, the trace would be 64 mm tall. That is too much for a small board.", "antenna kind trace", "ant-drawing"),
            step("Folded, it is 21 mm wide and only 7 mm high. That is what a meander is for.", "antenna kind meander", "ant-drawing"),
            step("Back to the inverted F at 2440 MHz. Save as a KiCad footprint writes a file that KiCad places on a board: the copper, a pad for the ground, and the area to keep clear.", "antenna kind f; antenna mhz 2440", "ant-save"),
            step("One warning. These lengths are where to start, and a little long. A real antenna is measured, and trimmed at its open end, a millimetre at a time, until it rings at your frequency.", "", "ant-sums"),
            step("After that it still has to be matched. That is what the three pads between the chip and the antenna are for, and this exercise shows how.", "antenna close", "chain"),
        ],
    },
    Tour {
        id: "pattern",
        title: "The bench in 3D: where an antenna sends",
        gist: "The board, the cable and the antenna as things, with its cloud and its waves.",
        course: Course::Antennas,
        cover: (Figure::Aerial(Aerial::Yagi), 3),
        start: Start::Radio("cable"),
        steps: &[
            step("Every set-up on the radio bench can be seen as things. Press 3D, at the top.", "bench view 3d", "views"),
            step("This is the dipole from the exercise. In front is the radio's board. Two metres of cable run to the antenna on its mast.", "", "chart"),
            step("Gold lights run from the radio to the antenna: power on its way out. Red lights run back: power the antenna refused, because it is not matched.", "", "chart"),
            step("The gold cloud round the antenna is its radiation pattern. Where the cloud reaches farther out, the antenna sends more strongly.", "", "chart"),
            step("A dipole's cloud is a doughnut round the wire. Broadside to the wire it is fat. Off the ends of the wire there is a hole: almost nothing goes that way.", "", "chart"),
            step("The ripples are the wave leaving, like rings on water. From one crest to the next is one wavelength: 69 centimetres at 433 megahertz.", "", "chart"),
            step("Now a Yagi with five elements, on the same mast.", "bench antenna 6", "chain"),
            step("Its cloud is no doughnut. It is one long lobe pointing forward, with a small one behind. The same power, squeezed into one direction: that is what gain means.", "", "chart"),
            step("9.5 dBi: nearly nine times what an all-round antenna would send that way. And far less to the sides and behind.", "", "chart"),
            step("Now match it. Watch the red lights go out, and the cloud grow: more of the power is reaching the antenna.", "click @match", "chart"),
            step("Drag to turn the view. Scroll to come closer. And Chart, at the top, goes back to the Smith chart.", "bench view chart", "views"),
        ],
    },
    Tour {
        id: "spectrum",
        title: "The radio spectrum: who lives where",
        gist: "From AM radio to Wi-Fi: the bands, and how each one behaves.",
        course: Course::Comms,
        cover: (Figure::Spectrum, 4),
        start: Start::Radio("lora"),
        steps: &[
            draw(Figure::Spectrum, 0, "All radio shares one thing: the spectrum, from a few kilohertz up to hundreds of gigahertz. It is divided into bands, and each band behaves differently."),
            draw(Figure::Spectrum, 1, "Medium frequencies, around 1 MHz. Waves hundreds of metres long, that follow the ground for hundreds of kilometres. AM radio lives here."),
            draw(Figure::Spectrum, 2, "High frequencies, 3 to 30 MHz: shortwave. These bounce off the sky, and can cross oceans."),
            draw(Figure::Spectrum, 3, "Very high frequencies, 30 to 300 MHz. FM radio and television. From here upward, waves travel in straight lines."),
            draw(Figure::Spectrum, 4, "Ultra high, 300 MHz to 3 GHz. This is where you will work: LoRa at 433 and 915 MHz, mobile phones, and Wi-Fi and Bluetooth at 2.4 GHz."),
            draw(Figure::Spectrum, 5, "Above 3 GHz: faster Wi-Fi, satellites, radar. There is more room for data, but the waves are stopped by walls, and even by rain."),
            draw(Figure::Wave, 2, "The rule behind it all: the higher the frequency, the shorter the wave, the smaller the antenna, the more data, and the shorter the reach."),
            step("Every radio on the bench says which frequency it uses. The bands at 433 MHz and 2.4 GHz may be used at low power without a licence in most countries. Check the rules of your own.", "", "chain"),
        ],
    },
    Tour {
        id: "propagation",
        title: "How radio waves travel",
        gist: "Along the ground, off the sky, or in a straight line; and the radio horizon.",
        course: Course::Comms,
        cover: (Figure::Propagation, 2),
        start: Start::Radio("lora"),
        steps: &[
            draw(Figure::Propagation, 0, "A radio wave can reach a receiver in three ways. Low frequencies hug the ground, and follow the curve of the Earth. That is the ground wave."),
            draw(Figure::Propagation, 1, "Shortwave goes up, and is bent back down by a layer of the upper air, the ionosphere. That is the sky wave. It can skip a thousand kilometres, and miss everything in between."),
            draw(Figure::Propagation, 2, "Above about 30 MHz, the wave goes straight, and on through the ionosphere into space. The two antennas have to see each other. That is line of sight."),
            draw(Figure::Propagation, 3, "How far can they see? The Earth curves away. With the heights in metres, the distance in kilometres is about 4, times the two square roots added."),
            draw(Figure::Working(W_HORIZON), 2, "Two people holding radios at 1.5 m can see each other for about 10 km, on flat, open ground."),
            draw(Figure::Working(W_HORIZON), 3, "Raise one antenna to 10 m, and it becomes 18 km. Height is the cheapest way to more range."),
            draw(Figure::Reach, 2, "Long before the horizon, the signal has usually faded too far anyway. And buildings and trees take a great deal more."),
            step("The bench works out the reach for open ground, and stops at the horizon. Indoors, expect a tenth of it.", "", "readings"),
        ],
    },
    Tour {
        id: "linkbudget",
        title: "The link budget: will it reach?",
        gist: "Adding a link up in decibels, from the transmitter to the margin.",
        course: Course::Comms,
        cover: (Figure::Budget, 4),
        start: Start::Radio("lora"),
        steps: &[
            draw(Figure::Budget, 0, "Will a link work? Add it up in decibels. Start with what the transmitter sends. A LoRa module: 17 dBm, which is 50 mW."),
            draw(Figure::Budget, 1, "Add the gain of its antenna: 2 dBi."),
            draw(Figure::Formula(&F_PATH_LOSS), 0, "Then comes the big loss: the way through the air. The wave spreads out, and only a tiny part of it lands on the other antenna."),
            draw(Figure::Formula(&F_PATH_LOSS), 1, "It depends on the frequency. Higher frequencies lose more."),
            draw(Figure::Formula(&F_PATH_LOSS), 2, "And on the distance. Every time the distance doubles, another 6 dB are lost."),
            draw(Figure::Formula(&F_PATH_LOSS), 3, "For 433 MHz over 1 km, that is 85 dB."),
            draw(Figure::Budget, 2, "85 dB is a factor of three hundred million. That is normal. Receivers are built for it."),
            draw(Figure::Budget, 3, "Add the 2 dBi of the receiving antenna. What arrives is minus 64 dBm."),
            draw(Figure::Budget, 4, "Now compare that with what the receiver can still hear. A LoRa receiver on its slowest setting hears minus 136 dBm. We have 72 dB to spare. That spare is the link margin. It pays for walls, trees and rain."),
            step("The bench does this sum on the right. In Everything, each line of it is shown.", "detail on", "readings"),
        ],
    },
    Tour {
        id: "am",
        title: "AM: putting a voice on a carrier",
        gist: "Why a carrier is needed, what sidebands are, and the room AM takes.",
        course: Course::Comms,
        cover: (Figure::Modulated(Scheme::Am), 2),
        start: Start::Example("radio"),
        steps: &[
            draw(Figure::Modulated(Scheme::Am), 0, "A voice is a slow wave: a few thousand swings a second. Slow waves need enormous antennas, so a voice cannot be sent as it is."),
            draw(Figure::Modulated(Scheme::Am), 1, "A radio wave is fast: a million swings a second, and it leaves a small antenna easily. It is called the carrier. By itself it carries nothing."),
            draw(Figure::Modulated(Scheme::Am), 2, "Amplitude modulation, AM, lets the voice set the height of the carrier. The outline of the fast wave is now the voice."),
            draw(Figure::Modulated(Scheme::Am), 3, "Seen by frequency, an AM signal is three things: the carrier in the middle, and a copy of the voice on each side of it. Those are the sidebands."),
            draw(Figure::Formula(&F_AM_WIDTH), 1, "So the signal takes up room on both sides: twice the highest frequency in the message."),
            draw(Figure::Formula(&F_AM_WIDTH), 2, "Speech up to 5 kHz needs 10 kHz. That is how far apart AM stations sit."),
            step("This example is an AM receiver. Two stations are on the air. The coil and the capacitor pick one. The diode and the second capacitor take the outline off the carrier: that is the voice again.", "", "canvas"),
            step("Channel 1 is the radio signal. Channel 2 is the tone that comes out. Scroll over the tuning capacitor to find the other station.", "", "scope"),
        ],
    },
    Tour {
        id: "fm",
        title: "FM: moving the frequency",
        gist: "Why FM shrugs off noise, and Carson's rule for the room it needs.",
        course: Course::Comms,
        cover: (Figure::Modulated(Scheme::Fm), 2),
        start: Start::Example("radio"),
        steps: &[
            draw(Figure::Modulated(Scheme::Fm), 0, "Here is a message again: a slow wave."),
            draw(Figure::Modulated(Scheme::Fm), 2, "Frequency modulation, FM, leaves the carrier's height alone. The message moves its frequency instead: up when the message is high, down when it is low."),
            draw(Figure::Kinds(K_FM_WHY), 1, "Why bother? Lightning, motors and switches all add to the height of a wave. An AM receiver hears every crackle. An FM receiver ignores the height altogether."),
            draw(Figure::Modulated(Scheme::Fm), 3, "The price is room. An FM signal spreads over many sidebands."),
            draw(Figure::Formula(&F_CARSON), 1, "Carson's rule says how much. Add two things. How far the carrier is pushed: that is called the deviation."),
            draw(Figure::Formula(&F_CARSON), 2, "And the highest frequency in the message. Then double the sum."),
            draw(Figure::Formula(&F_CARSON), 3, "An FM radio station pushes its carrier 75 kHz, for sound up to 15. That needs 180 kHz: eighteen times the room of an AM station."),
            step("That is why FM radio lives up at 100 MHz, where there is room, and AM down at 1 MHz.", "", ""),
        ],
    },
    Tour {
        id: "digital",
        title: "Digital modulation: ASK, FSK, PSK",
        gist: "Three ways for a carrier to carry a bit, and the law of how fast.",
        course: Course::Comms,
        cover: (Figure::Modulated(Scheme::Fsk), 2),
        start: Start::Radio("nrf"),
        steps: &[
            draw(Figure::Modulated(Scheme::Ask), 2, "Digital radio sends ones and zeros. The simplest way: carrier on for a one, off for a zero. That is amplitude shift keying. Cheap remote controls use it."),
            draw(Figure::Modulated(Scheme::Fsk), 2, "Better: one frequency for a one, another for a zero. Frequency shift keying. Like FM, it shrugs off noise. Bluetooth and the nRF24 work this way."),
            draw(Figure::Modulated(Scheme::Psk), 2, "Or keep the frequency, and flip the wave over for a one. Phase shift keying. It packs the most data into the least room. Wi-Fi uses it."),
            draw(Figure::Kinds(K_DIGITAL), 2, "So three things can carry a bit: the height, the frequency, or the phase of the carrier."),
            draw(Figure::Formula(&F_SHANNON), 0, "How fast can you send? There is a law for that."),
            draw(Figure::Formula(&F_SHANNON), 1, "More bandwidth carries more data."),
            draw(Figure::Formula(&F_SHANNON), 2, "And so does a signal that is stronger than the noise. Far away, the signal is weak, so the only way to stay connected is to send slower. Every radio you use makes this trade, all the time."),
            step("On the bench, each radio has several settings. A slower one always reaches further.", "", "chain"),
        ],
    },
    Tour {
        id: "lora-chirp",
        title: "LoRa: chirps and the spreading factor",
        gist: "Why LoRa reaches kilometres on milliwatts, and what SF7 to SF12 trade.",
        course: Course::Comms,
        cover: (Figure::Modulated(Scheme::Chirp), 1),
        start: Start::Radio("lora"),
        steps: &[
            draw(Figure::Modulated(Scheme::Chirp), 0, "LoRa sends its data in an unusual way: as chirps. A chirp is a tone that sweeps from the bottom of the band to the top."),
            draw(Figure::Modulated(Scheme::Chirp), 1, "The data is in where each chirp starts. A chirp that begins partway up, and wraps round, stands for a different number."),
            draw(Figure::Modulated(Scheme::Chirp), 2, "A receiver that knows what a chirp looks like can pick it out, even when it is far weaker than the noise. No ordinary radio can do that. It is why LoRa reaches kilometres on a few milliwatts."),
            draw(Figure::Table(&T_SF), 0, "You choose how long each chirp lasts, with the spreading factor. SF7 chirps are short: fast data."),
            draw(Figure::Table(&T_SF), 2, "SF12 chirps last 32 times as long. The data is nineteen times slower. But the receiver hears signals 13 dB weaker, which is more than four times the distance."),
            step("Set the radio from SF7 to SF12 here, and the reach on the right grows.", "bench mode 2", "readings"),
            step("The price is time on the air. A slow message uses the battery longer, and keeps the channel from others. Use the fastest setting that still gets through.", "", ""),
        ],
    },
    Tour {
        id: "noise",
        title: "Noise, bandwidth and sensitivity",
        gist: "Why no receiver hears forever, and the three ways to hear further.",
        course: Course::Comms,
        cover: (Figure::Formula(&F_NOISE), 3),
        start: Start::Radio("lora"),
        steps: &[
            draw(Figure::Budget, 4, "A receiver cannot hear forever, because the world is never silent. Every warm thing makes radio noise, the receiver itself included."),
            draw(Figure::Formula(&F_NOISE), 0, "How much noise depends on how wide the receiver's ear is open."),
            draw(Figure::Formula(&F_NOISE), 1, "In every single hertz of bandwidth, at room temperature, there is minus 174 dBm of noise. That number never changes."),
            draw(Figure::Formula(&F_NOISE), 2, "A wider receiver lets more of it in."),
            draw(Figure::Formula(&F_NOISE), 3, "A LoRa receiver 125 kHz wide collects minus 123 dBm of noise."),
            draw(Figure::Table(&T_SF), 2, "A signal normally has to be stronger than the noise. LoRa's slowest setting can dig 13 dB under it. That is how SF12 gets down to minus 136."),
            step("So there are only three ways to hear further: a narrower bandwidth, a slower setting, or a quieter receiver. Sending slower is nearly always the cheapest.", "", ""),
        ],
    },
    Tour {
        id: "superhet",
        title: "How a receiver picks one station",
        gist: "The superheterodyne: mix, filter, detect; and the image to keep out.",
        course: Course::Comms,
        cover: (Figure::Kinds(K_SUPERHET), 3),
        start: Start::Example("radio"),
        steps: &[
            step("This crystal set picks a station with one coil and one capacitor. It works, but it is not sharp: a strong neighbour leaks through.", "", "canvas"),
            draw(Figure::Kinds(K_SUPERHET), 0, "Real receivers use a trick, called the superheterodyne. First, amplify everything the antenna brings."),
            draw(Figure::Kinds(K_SUPERHET), 1, "Then mix it with a tone made inside the radio. Mixing two frequencies produces their difference. So the wanted station is moved down, to one fixed frequency."),
            draw(Figure::Kinds(K_SUPERHET), 2, "At that fixed frequency sits a very sharp filter. Because the station is moved to the filter, the filter never has to be tuned."),
            draw(Figure::Kinds(K_SUPERHET), 3, "Last, the message is taken off the carrier."),
            draw(Figure::Working(W_SUPERHET), 2, "To tune, you only change the tone inside. For a station at 1000 kHz, and a filter at 455, the tone is set to 1455."),
            draw(Figure::Working(W_SUPERHET), 3, "One catch. A station at 1910 kHz also lands 455 away from the tone. It is called the image, and a filter at the front has to keep it out."),
            step("Every radio chip you will use, from an ESP32 to a LoRa module, is a superheterodyne inside.", "", ""),
        ],
    },
    Tour {
        id: "ex-radio",
        title: "The AM radio example, part by part",
        gist: "Following a station through the crystal set, from the aerial to the tone.",
        course: Course::Comms,
        cover: (Figure::Formula(&F_RESONANCE), 1),
        start: Start::Example("radio"),
        steps: &[
            step("This is the simplest radio there is: a crystal set. Let us follow the signal through it, part by part.", "", "canvas"),
            step("These two generators stand for two stations on the air. One at 600 kHz, and one at 1 MHz.", "", "part:VG1"),
            step("This resistor stands for the aerial: a long wire that picks the signals up, weakly.", "", "part:R1"),
            step("The coil, and the tuning capacitor beside it, are the heart of it. Together they ring at one frequency, and only a station at that frequency builds up a voltage across them.", "", "part:L1"),
            draw(Figure::Formula(&F_RESONANCE), 0, "That frequency comes from their two values."),
            draw(Figure::Formula(&F_RESONANCE), 1, "220 µH with 320 pF rings at 600 kHz: the first station."),
            step("The diode lets through only the upper half of the radio wave.", "", "part:D1"),
            step("And this capacitor smooths the fast carrier away. What is left is the outline: the tone that the station is sending.", "", "part:C2"),
            step("Now tune it yourself. Scroll over the tuning capacitor, down to about 115 pF, and the other station comes in.", "", "part:C1"),
        ],
    },
    Tour {
        id: "design-how",
        title: "How a circuit is designed",
        gist: "Five steps from a need to a circuit that works, tried on the smallest product there is.",
        course: Course::Design,
        cover: (Figure::Kinds(K_DESIGN_STEPS), 4),
        start: Start::Example("led"),
        steps: &[
            draw(Figure::Kinds(K_DESIGN_STEPS), 0, "Every circuit begins as a need, not as a drawing. Something must light, switch, measure or send. The first job is to write that need down in numbers: which voltage, how much current, how fast, how far."),
            draw(Figure::Kinds(K_DESIGN_STEPS), 1, "Then comes the idea: which circuit can do it at all? A divider, a switch, a regulator, a filter, an amplifier. Draw it as blocks first. Most products are a handful of blocks you already know, joined together."),
            draw(Figure::Kinds(K_DESIGN_STEPS), 2, "Now the sums. Each block has its own small formula, and the numbers of the need go into it. Ohm's law does most of the work. This is where the lessons and the practice problems pay off."),
            draw(Figure::Kinds(K_DESIGN_STEPS), 3, "The sums give values that nobody sells: 387 Ω, 5.88 kΩ. So you take the nearest value that is sold, and work out again what that one gives. Which way to round is part of the design: to the safe side."),
            draw(Figure::Kinds(K_DESIGN_STEPS), 4, "Last, the check. What if the supply is a little high, the part a little off, the day hot? Work out the worst case, and the heat in every part. Then build it and measure: a sum can be wrong, and a circuit cannot lie."),
            draw(Figure::Working(W_DESIGN_LED), 1, "Try it on the smallest product there is: a light that shows a 12 V device is on. The need, in numbers: a green LED, at 10 mA, from 12 V."),
            draw(Figure::Working(W_DESIGN_LED), 2, "The idea is one resistor in series. The sum: the resistor takes what the LED leaves, 9.9 V, at 10 mA. That is 990 Ω. The value that is sold is 1 kΩ."),
            draw(Figure::Working(W_DESIGN_LED), 3, "Work it out again with 1 kΩ: 9.9 mA. And the heat in the resistor is 98 mW, so an ordinary quarter-watt part is enough."),
            draw(Figure::Working(W_DESIGN_LED), 4, "Now the worst case. In a car, 12 V is 14.4 V while the engine runs. Then the LED gets 12.3 mA: still well inside what it stands. The design holds."),
            step("Then build it, and measure. This circuit is that very idea, with other numbers. Select the resistor, change its value, and watch the current follow. Every lesson on this shelf takes one real need all the way.", "select R1", "now"),
        ],
    },
    Tour {
        id: "design-radar",
        title: "Design the antenna of a ship's radar",
        gist: "How far it sees, how thin its beam must be, and why the bar on the mast is 1.2 m long.",
        course: Course::Design,
        cover: (Figure::Radar, 3),
        start: Start::Radio("cable"),
        steps: &[
            draw(Figure::Radar, 0, "A ferry crosses the strait at night, in rain. Its crew must see every boat and every rock around it, out to 20 km. That is the work of a radar, and the heart of a radar is its antenna. Let us design one."),
            draw(Figure::Radar, 1, "First: how far can it see at all? Radio goes straight, and the sea curves away. With the scanner 9 m above the water, a boat that stands 4 m high comes into view at about 20 km."),
            draw(Figure::Working(W_RADAR_HORIZON), 3, "The sum is the radio horizon: 4.12, times the square roots of the two heights in metres. Root 9 is 3, root 4 is 2. 4.12 times 5 is 20.6 km. A higher mast sees further: that is why the scanner sits on top."),
            draw(Figure::Working(W_RADAR_WAVE), 2, "Now the wave. Ship radars use the X band, near 9.4 GHz, because a short wave makes a sharp beam from a small antenna. The wavelength is 300 over the megahertz: 0.0319 m. That is 3.19 cm."),
            draw(Figure::Radar, 2, "Seen from above, the beam must be thin. As the antenna turns, it paints one thin line after another on the screen. Two boats closer together than the beam is wide melt into one dot. We want to tell boats that are 2 degrees apart."),
            draw(Figure::Radar, 3, "How thin a beam is depends on one thing: how many wavelengths long the antenna is. The width of the beam, in degrees, is about 70 times the wavelength, over the length of the antenna."),
            draw(Figure::Working(W_RADAR_BEAM), 3, "Turn it round for the length. 70, times 3.19 cm, over 1.9 degrees, is 118 cm. So the antenna is a bar 1.2 m long: the scanner you see turning on every ferry. It gives a beam 1.86 degrees wide."),
            draw(Figure::Radar, 4, "Up and down, the beam must be the opposite: tall. A ship rolls, and a thin beam would point at the sky, and then at the water. So the bar is only 10 cm high, three wavelengths, and its beam is about 22 degrees tall."),
            draw(Figure::Working(W_RADAR_GAIN), 3, "A thin beam is a strong one, because all the power goes one way. The gain is about 30 thousand, over the two beam widths multiplied. That is 733 times: 28.7 decibels. What it sends looks 733 times stronger to whatever it points at."),
            draw(Figure::Radar, 5, "The bar is a hollow metal pipe, a waveguide, with the wave running along inside it. Slots cut in its face let a little out at each one. Half a wave apart inside the pipe, 22 mm, they all send in step: 54 slots along the bar."),
            draw(Figure::Radar, 6, "And how does it measure distance? It sends a very short pulse, and listens. Radio travels 300 thousand kilometres in a second. The distance is that speed, times the time the echo took, over two: there and back."),
            draw(Figure::Working(W_RADAR_RANGE), 3, "An echo that takes 133 millionths of a second comes from 20 km away. And the pulse must be short, or two boats one behind the other melt together. A pulse of 0.08 µs is 12 m long on the water."),
            step("Kislap's radio bench has no radar scanner yet. But it draws the beam of every antenna it has. Here is a Yagi with five elements, in 3D.", "bench antenna 6; bench view 3d", "chart"),
            step("Its beam is some 50 degrees wide, from an antenna about one wavelength long. The radar's bar is 38 wavelengths long, and that is where its 1.9 degrees come from. The longer in wavelengths, the thinner the beam.", "", "chart"),
        ],
    },
    Tour {
        id: "design-supply",
        title: "Design a 5 V supply for a sensor board",
        gist: "A diode, a capacitor sized for its ripple, and a regulator checked for room and heat.",
        course: Course::Design,
        cover: (Figure::Working(W_SUPPLY_CAP), 4),
        start: Start::Example("rectifier"),
        steps: &[
            draw(Figure::Rectify, 0, "A sensor board needs a steady 5 V, at 20 mA. All there is, is a small transformer on the mains: 10 V at its peaks, swinging up and down sixty times a second. Three blocks turn that into what the board needs."),
            draw(Figure::Kinds(K_SUPPLY_BLOCKS), 0, "The first block lets the current through one way only: a diode. It keeps 0.7 V for itself, so the peaks that come out are 9.3 V. But between two peaks there is nothing at all."),
            draw(Figure::Rectify, 1, "This is what one diode gives: only the upper halves of the wave, sixty bumps a second, with gaps between them. No chip can live on that."),
            draw(Figure::Kinds(K_SUPPLY_BLOCKS), 1, "The second block fills the gaps: a capacitor. It fills at each peak, and feeds the board until the next one. While it does, its voltage sags a little. That sag is called the ripple, and its size is ours to choose."),
            draw(Figure::Working(W_SUPPLY_CAP), 3, "The ripple is the current of the load, over the frequency times the capacitance. We allow 1 V of it. 20 mA, over 60 Hz times 1 V, is 333 µF."),
            draw(Figure::Working(W_SUPPLY_CAP), 4, "The size that is sold is 470 µF, and a larger tank is the safe side here. With it the ripple is 0.71 V."),
            draw(Figure::Kinds(K_SUPPLY_BLOCKS), 2, "The third block is a regulator chip with three legs. It measures its own output and holds it at 5 V. It only asks that what goes in stays about 2 V above what comes out, and it turns the difference into heat."),
            draw(Figure::Working(W_SUPPLY_REG), 3, "So check both. At the bottom of the ripple there are still 8.59 V, and the chip needs 7: enough. Its heat is the 4 V it drops, times 20 mA: 80 mW. It will not even get warm."),
            step("Now build it, and measure. This circuit has the diode, and a load that takes 20 mA. Without the capacitor, the blue trace on the scope falls to nothing between the peaks.", "set R1=470; set C1=470u", "scope"),
            step("Close the switch, and the capacitor is in. The blue trace now stays near the top, and sags only a little between the peaks: no more than the sum allowed. What is left is the work of the regulator.", "set SW1=1", "scope"),
        ],
    },
    Tour {
        id: "design-filter",
        title: "Design a filter for a noisy sensor line",
        gist: "Where to put the corner of an RC filter, which two parts make it, and the check at 1 kHz.",
        course: Course::Design,
        cover: (Figure::Working(W_FILTER), 4),
        start: Start::Example("rc"),
        steps: &[
            draw(Figure::Table(&T_FILTER_NEED), 0, "A sensor sends a slow voltage down a long wire: it changes a few times a second at most. But the wire passes a motor, and picks up its whine at 1 kHz. The board reads nonsense. The slow signal must come through whole."),
            draw(Figure::Table(&T_FILTER_NEED), 1, "And the whine must be cut to a tenth or less. Slow through, fast held back: that is a low-pass filter. The simplest is one resistor and one capacitor."),
            draw(Figure::Formula(&F_FILTER_CORNER), 0, "It has one number, its corner frequency: 1, over 2 pi times R times C. Well below the corner a signal passes. Above it the signal shrinks, and ten times above, only a tenth is left."),
            draw(Figure::Working(W_FILTER), 2, "So put the corner between the two: at 100 Hz. Choose the resistor first: 10 kΩ. Then the capacitor is 1, over 2 pi times 100 Hz times 10 kΩ. That is 159 nF. The size that is sold is 150."),
            draw(Figure::Working(W_FILTER), 3, "With 150 nF the corner is at 106 Hz. Close enough."),
            draw(Figure::Working(W_FILTER), 4, "Now the check. At 1 kHz, what is left is 1, over the root of 1 plus the square of 1000 over 106. That is 0.105: about a tenth. A whine of 2 V becomes 0.2 V."),
            step("Build it, and measure. The generator plays the whine: 1 kHz, at 2 V. Yellow is what goes in.", "set R1=10k; set C1=150n", "scope"),
            step("Blue is what comes out: about a tenth, as the sum said. The filter works on the whine.", "", "scope"),
            step("And the slow signal of the sensor, at 10 Hz? The same sum gives 0.996: it passes almost whole. Change the generator to any frequency, and set what the scope shows against what the sum says.", "select VG1", "now"),
        ],
    },
    Tour {
        id: "design-amp",
        title: "Design an amplifier for a small signal",
        gist: "Two resistors for the gain, then two checks of the chip: its bandwidth and its slew rate.",
        course: Course::Design,
        cover: (Figure::Working(W_AMP), 4),
        start: Start::Example("opamp"),
        steps: &[
            draw(Figure::Table(&T_AMP_NEED), 0, "A sensor gives a signal of only half a volt, and the stage after it needs 5 V to work with. Notes up to 10 kHz must come through, with their shape unchanged."),
            draw(Figure::Table(&T_AMP_NEED), 1, "The need, in one number: make it ten times larger."),
            draw(Figure::Kinds(K_OP_CIRCUITS), 2, "The block for that is an op-amp with two resistors. We take the inverting kind: the signal comes out upside down, which hardly ever matters, and the gain is simply one resistor over the other."),
            draw(Figure::Working(W_AMP), 2, "Which two resistors? The signal sees R1 as its load, so R1 must not be small: take 10 kΩ. Then R2 is ten times that: 100 kΩ. Both are sold."),
            draw(Figure::Table(&T_OPAMPS), 2, "Now check the chip itself. Every op-amp has a gain times bandwidth: 1 MHz for an LM741. Asked for a gain of 10, it follows signals up to a tenth of that."),
            draw(Figure::Working(W_AMP), 3, "1 MHz over 10 is 100 kHz. We need 10 kHz: enough."),
            draw(Figure::Table(&T_OPAMPS), 3, "The second check is the slew rate: how fast the output can move at all. An LM741 manages half a volt in a millionth of a second."),
            draw(Figure::Working(W_AMP), 4, "A wave of 5 V is steepest as it crosses zero. The slew rate, over 2 pi times 5 V, gives 15.9 kHz: above that the wave is bent. We need 10 kHz. It holds, but not by much: a TL081 is 26 times faster."),
            step("Build it, and measure. This is the inverting amplifier, now with our two resistors. Yellow is the half volt going in.", "set R1=10k; set R2=100k", "scope"),
            step("Blue is what comes out: ten times as large, and upside down. Select the op-amp and change its type, or raise the frequency of the generator, and find where the chip gives up.", "select U1", "which"),
        ],
    },
    Tour {
        id: "design-flasher",
        title: "Design a warning light that flashes",
        gist: "Two transistors, and the capacitor that makes them change over once a second.",
        course: Course::Design,
        cover: (Figure::Working(W_FLASH), 4),
        start: Start::Example("blinker"),
        steps: &[
            draw(Figure::Astable, 0, "A gate that opens by itself needs a warning light: one that flashes about once a second, from a 9 V battery, with no chip to program. Two transistors can do that. Each switches the other off in turn."),
            draw(Figure::Astable, 2, "What sets the pace is a capacitor at each base, which fills through a resistor. While it fills, one light is on. Then the pair flips over, and the other light takes its turn."),
            draw(Figure::Working(W_FLASH), 2, "The need, in numbers: one whole turn a second, so each half lasts half a second. And the formula of this circuit: a half lasts 0.69 times R times C."),
            draw(Figure::Working(W_FLASH), 3, "Keep the 47 kΩ resistors, and turn the formula round for the capacitor. Half a second, over 0.69 times 47 kΩ, is 15.4 µF. The size that is sold is 15."),
            draw(Figure::Working(W_FLASH), 4, "Work it out again with 15 µF: each half lasts 0.49 seconds. Close enough to half a second: nobody times a warning light."),
            draw(Figure::Working(W_FLASH_CHECK), 3, "One more check. Each LED takes 14.8 mA, and each base gets 177 µA. So a transistor needs a gain of 84 to switch fully on. A 2N3904 has 100 and more. It holds, with little to spare."),
            step("Build it, and measure. This circuit is the pair, with capacitors of 10 µF. The two lights take turns, a little faster than we want.", "", "canvas"),
            step("Now our 15 µF, on both sides. Count the flashes of one light: close to one a second. The scope draws each turn of the pair.", "set C1=15u; set C2=15u", "scope"),
        ],
    },
    Tour {
        id: "design-alarm",
        title: "Design a temperature alarm",
        gist: "A thermistor, the voltage that means 40 °C, and a reference to compare it with.",
        course: Course::Design,
        cover: (Figure::Working(W_ALARM), 4),
        start: Start::Example("thermo"),
        steps: &[
            draw(Figure::Kinds(K_ALARM_BLOCKS), 0, "A cabinet of electronics must not get hotter than 40 °C: above that, a fan has to start. Three blocks do it. The first turns temperature into a voltage: a thermistor, in a divider with a 10 kΩ resistor, on 5 V."),
            draw(Figure::Kinds(K_ALARM_BLOCKS), 1, "The second block is a fixed voltage to compare with: the voltage the first block has at exactly 40 °C. Our work is to find that number."),
            draw(Figure::Kinds(K_ALARM_BLOCKS), 2, "And the third decides: a comparator. It looks at the two voltages and says which is higher. Its output is all or nothing, which is what a fan wants."),
            draw(Figure::Working(W_ALARM), 2, "So what is the thermistor at 40 °C? Its datasheet gives a number called B: 3950. The formula takes temperatures in kelvins, and 40 °C is 313.15. It comes to 5.3 kΩ: about half of what it is in a cool room."),
            draw(Figure::Working(W_ALARM), 3, "In the divider that gives 5 V, times 5.3 over 15.3: 1.73 V. Below that voltage, it is hotter than 40 °C."),
            draw(Figure::Working(W_ALARM), 4, "The reference is a second divider. 20 kΩ over 10 kΩ gives 1.67 V, and the fan then starts a little above 41 °C. Close enough, and a trimmer in its place sets it exactly."),
            step("Build the first block, and measure. This circuit is the thermistor and its resistor, in a cool room: the meter reads half the supply.", "select TH1", "now"),
            step("Now warm the thermistor to 40 °C. The meter falls to 1.73 V, as the sum said. A design is a number you worked out, and then saw.", "set TH1=40", "part:VM1"),
        ],
    },
    Tour {
        id: "design-gauge",
        title: "Design a battery gauge for a 5 V board",
        gist: "A 12 V battery read by a pin that stands 5 V: the divider, the count, and how fine it is.",
        course: Course::Design,
        cover: (Figure::Working(W_GAUGE), 4),
        start: Start::Example("voltmeter"),
        steps: &[
            draw(Figure::Adc, 0, "A solar lamp runs on a 12 V battery, and its board should show how full the battery is. But a pin of the board stands 5 V at most, and the battery reaches 14.4 V while it charges. The pin must never see that."),
            draw(Figure::Divider, 1, "The block for this is the voltage divider: two resistors that hand the pin a fixed share of the battery. Which share? The most we ever want to measure, 15 V, must arrive as 5 V. A third."),
            draw(Figure::Working(W_GAUGE), 2, "For a third, the upper resistor is twice the lower one. Take 10 kΩ below, and 20 kΩ above. Large values, so that the divider itself takes little from the battery: under half a milliamp."),
            draw(Figure::Working(W_GAUGE), 3, "Now the check, with a full battery: 12.6 V. A third of it is 4.2 V at the pin, safely under 5. The board counts that as 859, of 1023."),
            draw(Figure::Working(W_GAUGE), 4, "And how fine does it measure? One count is 5 V over 1023, times three: 14.7 millivolts of the battery. Fine enough to tell full from empty, which are 0.8 V apart."),
            step("Build it, and measure. This circuit is a voltmeter: a board that reads a pin, and writes the volts on its display. The knob stands in for the battery behind its divider.", "", "canvas"),
            step("At this position the pin has 4.2 V: a full battery. In the program, one line multiplies by three, and the display would say 12.6. Open the sketch of the board to see where.", "set RV1=0.84; select A1", "its-program"),
        ],
    },
    Tour {
        id: "design-relay",
        title: "Design a switch for a lamp, worked by a board",
        gist: "Two circuits that must not touch, what a coil asks for, and the small board that does it all.",
        course: Course::Design,
        cover: (Figure::Working(W_RELAY_COIL), 4),
        start: Start::Example("relay-board"),
        steps: &[
            draw(Figure::Kinds(K_RELAY_TWO), 0, "A board is to switch a lamp, and later a pump or the lock of a door. The board lives on 5 V, and one of its pins gives twenty thousandths of an ampere. That is the circuit that decides."),
            draw(Figure::Kinds(K_RELAY_TWO), 1, "The lamp is another circuit. It has a voltage of its own, and it takes amperes. The two must never touch."),
            draw(Figure::Kinds(K_RELAY_TWO), 2, "Between them goes a relay. A coil on the one side throws a contact on the other, and the two sides share no wire."),
            draw(Figure::Working(W_RELAY_COIL), 2, "What does the coil ask for? It is 70 ohms of wire, made for 5 V. Ohm's law gives 71 mA: three and a half times what a pin gives. A pin cannot drive it."),
            draw(Figure::Working(W_RELAY_COIL), 4, "So the pin switches a transistor, and the transistor switches the coil. Through 1 kΩ the pin gives the base 4.3 mA. The coil then asks for a gain of 17, and the transistor has 200: it is driven hard, as a switch should be."),
            draw(Figure::Kinds(K_RELAY_BOARD), 1, "A coil does not let its current stop. When the transistor opens, the coil drives its own end up by hundreds of volts, and that ends the transistor. A diode across the coil lets the current run round until it has died away."),
            draw(Figure::Kinds(K_RELAY_BOARD), 2, "All of that is sold on one small board with three pins: the transistor, its resistor, the diode and a light. What is left for us is to check it against the lamp."),
            draw(Figure::Working(W_RELAY_LOAD), 3, "The lamp takes 0.3 A at 6 V, and the contact stands 10 A: far more than enough. While it is on, the board takes 74 mA from the 5 V pin. Four of them would take 296 mA, still inside what a USB plug gives."),
            step("Now build it, and measure. Here is the board, the relay module K1, and a lamp with four cells of its own. The lamp is dark: the contact is open.", "", "part:K1"),
            step("The button is pressed. The program switches pin 13 over, the coil pulls its contact across, and the lamp lights from its own cells.", "set SW1=1", "part:LA1"),
            step("It is let go, and the lamp stays on: the program acts on the press, not on how long it lasts. Select the relay, and read what it takes from the 5 V pin.", "set SW1=0; select K1", "now"),
            step("Under Which one there is the other kind of relay board, the kind that is on while its pin is low. Change it and press the button: the same program switches the lamp the other way round.", "", "which"),
        ],
    },
    Tour {
        id: "design-dimmer",
        title: "Design a dimmer for a 12 V lamp",
        gist: "Brightness as a share of the time, a MOSFET as the switch, and why its sheet is read at 5 V.",
        course: Course::Design,
        cover: (Figure::Pwm, 2),
        start: Start::Example("fet-board"),
        steps: &[
            draw(Figure::Pwm, 0, "A lamp on 12 V is to be as bright as a knob says. A resistor in series would do it, and burn what the lamp does not get. Instead the lamp is switched: on for a part of the time, and off for the rest."),
            draw(Figure::Pwm, 2, "Switched faster than the eye follows, a lamp looks as bright as the share of the time it is on. A quarter, a half, three quarters. Nothing is lost in a resistor."),
            draw(Figure::Pwm, 3, "On a board that is one line. analogWrite gives a pin a share between 0 and 255, and the pin goes high for that share, 490 times a second. But a pin gives 20 mA, and this lamp takes twenty times that."),
            draw(Figure::Kinds(K_FET_SWITCH), 0, "So the pin only tells, and a MOSFET does the switching. Its gate takes no current to stay on. It is the voltage on the gate that opens it."),
            draw(Figure::Kinds(K_FET_SWITCH), 2, "How far it opens depends on how high its gate is above a threshold. Fully open, it is a resistor of a small part of an ohm. Half open it is a real resistor, and the current through it makes heat."),
            draw(Figure::Table(&T_FET_SHEET), 1, "This is where a datasheet has to be read at the voltage you have. The red board with the IRF520 is sold for this, and its sheet promises a quarter of an ohm: with 10 V on the gate. A pin gives 5 V, and then it is twice that."),
            draw(Figure::Working(W_FET_HEAT), 2, "For the small lamp of this circuit that is good enough. It takes 0.42 A, the IRF520 keeps a fifth of a volt, and turns a tenth of a watt into heat."),
            step("Here it is. The knob RV1 is read on A0, pin 9 is high for that share of the time, and the lamp follows. The second trace is the lower end of the lamp: low while the MOSFET is on.", "set RV1=0.3", "scope"),
            step("More of the knob, and the pulses grow wider: the lamp is brighter. Select the MOSFET, and read what it keeps.", "set RV1=0.9; select Q1", "now"),
            draw(Figure::Working(W_FET_HEAT), 4, "Now the lamp is to be the brake lamp of a car: 21 W, 1.75 A. Half open, the IRF520 does not even pass that much, and what it keeps is volts. A MOSFET made for the levels of logic keeps 18 thousandths of a watt."),
            step("Try it the wrong way first. The lamp is changed for the brake lamp, with the IRF520 still in its place. It gets hot, and it burns.", "set LA1=12V 21W", "part:Q1"),
            step("And now the right part: the board with the D4184, which is fully open from 3.3 V. The same pin, the same program, and the brake lamp is as bright as the knob says.", "set Q1=D4184 module", "part:LA1"),
        ],
    },
    Tour {
        id: "design-blind",
        title: "Design a blind that opens half way",
        gist: "A motor that counts: steps to a turn, what switches its coils, and how fast it may be asked to go.",
        course: Course::Design,
        cover: (Figure::Working(W_BLIND_STEPS), 3),
        start: Start::Example("stepper"),
        steps: &[
            draw(Figure::Kinds(K_STEP_WHY), 0, "A blind is to open half way when a program says so, and stop there. A plain motor runs for as long as it has current, and nobody knows how far it got."),
            draw(Figure::Kinds(K_STEP_WHY), 2, "A stepper does not run: it steps. Every change of its coils moves the shaft by one small step, always the same. A program that counts its steps knows where the shaft is."),
            draw(Figure::Working(W_BLIND_STEPS), 3, "The small 28BYJ-48 makes 2038 steps to a turn, so one step is less than a fifth of a degree. The rod of the blind turns three and a half times from shut to open: 7133 steps. Half open is 3566."),
            draw(Figure::Working(W_BLIND_COIL), 3, "Each coil is 50 ohms: on 5 V that is 100 mA, five times what a pin gives. So a ULN2003 stands between them, a chip with seven switches. It keeps about a volt, and two coils are on at a time: 160 mA."),
            draw(Figure::Working(W_BLIND_PACE), 3, "How fast may it go? Stepped faster than it can follow, a stepper does not slow down. It stands still and buzzes, and the count is wrong from then on. This one starts at up to 650 steps a second, and the program asks for 408."),
            step("Here it is. The board switches the four inputs of the driver board U1 in turn, and the lights of U1 show the coils going round. The motor makes one turn, rests, and makes the turn back.", "", "part:U1"),
            step("Select the motor, and read its pace and how far it has turned. While it steps it takes its current. While it rests, the program lets all four coils go, and it takes nothing.", "select M1", "now"),
            step("Now a load on its shaft, a quarter of what stalls it. It still makes its turn. With half, it would stand still: that is the margin a design has to leave.", "set M1=load:25", "now"),
            step("In the sketch the whole motor is three lines: the steps of one turn, its pins, and setSpeed. To open the blind half way it would step 3566, and remember where it is.", "set M1=load:0; select A1", "its-program"),
        ],
    },
    Tour {
        id: "design-arm",
        title: "Design a supply for a servo arm",
        gist: "A board that starts again and again: the fault read from its signs, found by a sum, and cured.",
        course: Course::Design,
        cover: (Figure::Working(W_ARM_SERVO), 4),
        start: Start::Example("brownout"),
        steps: &[
            draw(Figure::Table(&T_ARM_FAULT), 0, "An arm with a servo twitches, and the serial monitor shows the first line of the program again and again. A program prints its first line when it begins. Something starts the chip anew."),
            draw(Figure::Table(&T_ARM_FAULT), 2, "A chip starts anew when its reset is pressed, or when its supply falls below what it runs on. Nobody presses reset. And it happens each time the servo starts to move: the servo pulls the supply down."),
            draw(Figure::Working(W_ARM_SERVO), 2, "Why? A motor that stands still is nothing but the resistance of its winding: 2.4 ohms for this servo. On 5 V it asks for more than two amperes in the first moment of every move."),
            draw(Figure::Working(W_ARM_SERVO), 4, "The regulator on the board gives 0.8 A and no more. Past that its voltage falls until the two agree: at 1.9 V. The chip stops below 2.7 V. That is the fault, found by a sum."),
            draw(Figure::Working(W_ARM_CAP), 4, "Every guide says: put a large capacitor across the servo. Count it. With 470 µF the voltage holds for eight tenths of a thousandth of a second. A move lasts two tenths of a second, and that would need a tenth of a farad."),
            draw(Figure::Kinds(K_ARM_CURE), 2, "The cure is a supply that is made for amperes: four cells for the servo alone. The two grounds are joined, because the pulse on the signal wire is a voltage against ground. And a diode keeps the cells out of the board."),
            step("This is the faulty arm. The board runs on its 9 V block, and the servo hangs on the 5 V of the board. Select the board and read its serial monitor: the program begins, again and again.", "select A1", "it-says"),
            step("The second trace of the scope is that 5 V. Each time the servo starts, it falls, and the chip stops.", "", "scope"),
            step("Now the switch is closed: the servo has four cells of its own. The 5 V of the board no longer moves, the program begins once, and the horn goes from end to end.", "set SW1=1", "part:SV1"),
            step("Select the cells, and read what the servo takes from them as it moves. That is the current the regulator of the board was being asked for.", "select BT2", "now"),
        ],
    },
    Tour {
        id: "design-drone",
        title: "Design one arm of a drone",
        gist: "From the weight to the propeller, from the propeller to the motor, and how long the battery lasts.",
        course: Course::Design,
        cover: (Figure::Working(W_DRONE_MOTOR), 4),
        start: Start::Example("brushless"),
        steps: &[
            draw(Figure::Working(W_DRONE_LIFT), 1, "A drone of 1.2 kg has four propellers. To hover, the four together push with exactly its weight: 300 grams each."),
            draw(Figure::Working(W_DRONE_LIFT), 3, "That is not enough to fly. To climb, to turn and to stand against wind it needs as much again in hand. So each propeller is chosen to lift twice its share at full throttle: 600 grams."),
            draw(Figure::Working(W_DRONE_PROP), 4, "How fast must a propeller turn for 300 grams? Its thrust goes with the square of its speed and the fourth power of its width. A propeller of ten inches needs 67 turns a second, and 20 W at its shaft."),
            draw(Figure::Working(W_DRONE_MOTOR), 2, "Now the motor. A brushless motor is sold by its kV: the turns a minute it makes for each volt. A motor that turns is a generator too. At 4030 turns a minute this one makes 4 V against whatever drives it."),
            draw(Figure::Working(W_DRONE_MOTOR), 4, "The current that makes the torque is 5.4 A, and the winding loses a volt on the way. So the motor is given 5 V of the 11 of its battery: 46 %. A speed controller gives it that share by switching, as a dimmer does."),
            draw(Figure::Working(W_DRONE_BATTERY), 3, "From the battery each motor takes 2.5 A, and the four together 10.3 A. A lithium pack is run down to a fifth of its charge and no further. Its 2.2 ampere-hours last ten minutes in the air."),
            step("One arm of the drone is on the bench: a board, the controller, the motor with its propeller, and three lithium cells. For its first three seconds the program sends zero throttle: a controller does nothing until it has seen that.", "", "part:U1"),
            step("Then the knob is the throttle. It is turned to 46 %. Select the motor: it reads its speed, and what its propeller pushes with. That is the hover.", "set RV1=0.46; select M1", "now"),
            step("Select the controller, and read what it takes from the battery: about 2.5 A, for one motor of four. The second trace is the battery, which sags as it is asked for more.", "select U1", "now"),
            step("The knob goes to the top for a moment. The battery gives six times the current now, for not quite three times the push: the top of the throttle is dear. Its sheet allows the motor that for a minute, and no more.", "set RV1=1; select M1", "now"),
            step("Back to the hover. One arm is designed. A drone is four of them, and a program that corrects each motor some hundreds of times a second to keep it level.", "set RV1=0.46", "canvas"),
        ],
    },
    Tour {
        id: "design-robot",
        title: "Design the drive of a small robot",
        gist: "Two motors, the bridge that turns them both ways, what it keeps, and how fast the robot goes.",
        course: Course::Design,
        cover: (Figure::Working(W_ROBOT_SPEED), 3),
        start: Start::Example("robot"),
        steps: &[
            draw(Figure::Working(W_ROBOT_NEED), 2, "A robot the size of a shoe is to drive on two wheels. Each of its yellow gear motors takes 0.16 A when it runs free, and 1.5 A when it is held. A pin gives an eighth of the least of that."),
            draw(Figure::Kinds(K_ROBOT_BRIDGE), 1, "And it must turn both ways. Four switches round the motor do that: two of them, crosswise, send the current one way, and the other two send it back. That is a bridge, and two pins say which pair is closed."),
            draw(Figure::Kinds(K_ROBOT_BRIDGE), 2, "A third pin switches the bridge on for a share of the time. The motor goes by the average, so that share is its speed. Three pins for each motor: two for the way, one for how fast."),
            draw(Figure::Working(W_ROBOT_KEEP), 2, "The red module of every kit has two such bridges. Its transistors are of the older kind, and keep a volt and a half. So a motor made for 6 V is fed from two lithium cells, 7.4 V, and gets 5.9."),
            draw(Figure::Working(W_ROBOT_SPEED), 3, "How fast is that? A wheel of 65 mm rolls 204 mm with every turn. At 194 turns a minute the robot does two thirds of a metre in a second. And two cells of two ampere-hours last it five and a half hours."),
            step("Here is the drive: the board, the module, two motors and the cells. The program drives forwards, lets go, turns on the spot and drives back. Its serial monitor says which.", "select A1", "it-says"),
            step("Select a motor, and read its speed and what it takes. The module beside it reads what it keeps, and the heat that makes.", "select M1", "now"),
            step("Now a load on its shaft, half of what stalls it: a wheel on a carpet. At full drive it crawls and takes five times the current. At less than full it stands still, and the module keeps more.", "set M1=load:50", "now"),
            step("The grounds of the board and of the module are joined: a pin that says high says it against its own ground. The two supplies stay apart. That one wire is the rule for every motor you will ever drive.", "set M1=load:0", "canvas"),
        ],
    },
    Tour {
        id: "design-mains",
        title: "Design a dimmer for a lamp on the mains",
        gist: "A switch that closes late in every half wave, and the capacitor and the DIAC that say when.",
        course: Course::Design,
        cover: (Figure::Working(W_MAINS_SHARE), 3),
        start: Start::Example("dimmer"),
        steps: &[
            draw(Figure::Working(W_MAINS_WHY), 3, "A lamp of 40 W on the mains is to be dimmed by a knob. A resistor that halves its voltage leaves the lamp 10 W, and burns another 10 W itself, all the time, in a box in the wall."),
            draw(Figure::Kinds(K_MAINS_PARTS), 0, "So the lamp is switched instead. A TRIAC is a switch with a gate. A short pulse closes it, and it stays closed until the current falls to nothing, at the end of every half wave. Then it opens by itself."),
            draw(Figure::Working(W_MAINS_SHARE), 3, "How bright the lamp is depends on when in each half wave the TRIAC is closed. At the start: all of it. Half way, at the peak: half the power. Late: a sliver. For the part the lamp does not get, no current flows at all."),
            draw(Figure::Kinds(K_MAINS_PARTS), 2, "What chooses the moment? A capacitor fills through the knob from the start of each half wave. A DIAC passes nothing until it has 32 V across it. Then it gives way all at once, and empties the capacitor into the gate."),
            draw(Figure::Working(W_MAINS_KNOB), 3, "The knob sets how fast the capacitor fills. With the knob at nothing, half a thousandth of a second: the TRIAC fires almost at once. With all of it in, the capacitor lags far behind, and fires late in the half wave."),
            step("Here it is, on the 220 V of the wall, with the knob half in. The trace across the TRIAC shows the part of each half wave that the lamp does not get.", "", "scope"),
            step("The knob at nothing: the TRIAC fires at the very start, and the lamp has nearly all of its 40 W. Select the lamp, and read it.", "set RV1=0; select LA1", "now"),
            step("All of the knob in: it fires late, and the lamp only glows. About 6 W are left.", "set RV1=1", "now"),
            step("Every part of this circuit is at 220 V, its knob included. Build it here, and buy the one for the wall. And it is for lamps with a filament: an LED lamp takes its current in a way of its own.", "set RV1=0.5", "canvas"),
        ],
    },
    Tour {
        id: "design-counter",
        title: "Design a counter for a door",
        gist: "Light that nobody sees, a current turned into a level, and a program that counts each visitor once.",
        course: Course::Design,
        cover: (Figure::Working(W_COUNT_EDGE), 3),
        start: Start::Example("counter"),
        steps: &[
            draw(Figure::Kinds(K_COUNT_PARTS), 1, "A shop wants to know how many people came in today, with no gate, and without touching anybody. An infrared LED shines ahead, and an eye beside it passes a current when some of that light comes back."),
            draw(Figure::Working(W_COUNT_SUMS), 1, "The LED is an LED: it has its resistor. 220 ohms on 5 V give 17 mA."),
            draw(Figure::Working(W_COUNT_SUMS), 3, "A pin reads voltages, and the eye gives a current. A resistor up to 5 V turns the one into the other. With nothing there the pin sees 5 V. With a hand near, the current pulls it down to 1 V."),
            draw(Figure::Working(W_COUNT_EDGE), 2, "Now the program. It looks at the pin fifty times a second. Somebody who stands in the beam for half a second is seen twenty-five times. Counting each look would count one person as twenty-five."),
            draw(Figure::Working(W_COUNT_EDGE), 3, "So the program remembers what it saw the last time, and adds one only at the moment that nobody becomes somebody."),
            step("Here is the counter: the sensor IR1 with its two resistors, the board, and a display for the count. The trace is pin 2: high, with nothing there.", "", "scope"),
            step("Somebody passes. The pin goes low, the light of the board comes on, and the display counts one.", "set IR1=1", "part:DS1"),
            step("They have gone by. The pin is high again, and the count stays. Roll the wheel of the mouse over the sensor, in and out, and count your own visitors.", "set IR1=0", "part:IR1"),
        ],
    },
    Tour {
        id: "design-link",
        title: "Design a radio link for thirty metres",
        gist: "A knob here and a lamp there: what is in a packet, what arrives at the far end, and where it ends.",
        course: Course::Design,
        cover: (Figure::Working(W_LINK_BUDGET), 4),
        start: Start::Example("nrf-link"),
        steps: &[
            draw(Figure::Kinds(K_LINK_PARTS), 2, "A lamp at the gate is to follow a knob in the house, thirty metres away, with no wire between them. A board does not make radio waves. It tells a chip to, over a bus of four wires."),
            draw(Figure::Working(W_LINK_PACKET), 3, "The chip wraps what it is given: an address, so that only the right receiver takes it, nine bytes of ours, and a check. That makes 137 bits, which are in the air for 137 millionths of a second."),
            draw(Figure::Working(W_LINK_PACKET), 4, "The sender cannot hear whether it was heard. So the receiver answers every good packet at once. With no answer, the sender sends the same again, up to fifteen times, and then gives up and tells the sketch."),
            draw(Figure::Working(W_LINK_BUDGET), 3, "Will it reach? What is sent thins out on its way. Near the ground it loses 40 dB over the first metre, and 27 more for every tenfold of the distance. At thirty metres that is 80 dB: a thousandth of a watt arrives as −80 dBm."),
            draw(Figure::Working(W_LINK_BUDGET), 4, "The receiver reads a packet down to −85 dBm. So there are 5 dB to spare. That is not much: a person in the way takes a few decibels, and a wall takes more."),
            draw(Figure::Working(W_LINK_REACH), 3, "Turn the sum round for the distance at which nothing is left: 45 metres. Sent four times as slowly, the same radio is read 9 dB fainter, and reaches 97 metres. Slower reaches further."),
            step("Here is the link. The first board reads its knob ten times a second and hands nine bytes to its radio. The second radio hears them and answers, and its board makes the light LED2 as bright as the knob says.", "set RV1=0.8", "part:LED2"),
            step("The second radio is carried 30 metres off. Select it: its panel says how strong the first arrives there, about −80 dBm, as the sum said. The light still follows the knob.", "set RF2=at:30; select RF2", "now"),
            step("Now it is carried to 60 metres. Every packet is sent sixteen times and given up. The light LED1 of the sender, which is lit while answers come back, goes out, and LED2 after it.", "set RF2=at:60", "part:LED1"),
            step("Back to 40 metres, and the answers come again. At 45 metres the signal is down at −85 dBm, the faintest this radio reads at this speed. One step further and nothing comes. A design keeps well inside that.", "set RF2=at:40", "now"),
        ],
    },
    Tour {
        id: "design-tank",
        title: "Design a link for three kilometres",
        gist: "A tank in a field read at the house: under the noise with LoRa, and what slow costs the battery.",
        course: Course::Design,
        cover: (Figure::Working(W_TANK_PATH), 4),
        start: Start::Example("lora-link"),
        steps: &[
            draw(Figure::Budget, 0, "The level of a water tank in a field is to be read at the house, three kilometres away. There is no mains at the tank, and no network to pay for. The Wi-Fi of a board is gone after a hundred metres."),
            draw(Figure::Budget, 3, "A link is added up in decibels. What is sent, plus what the antenna adds, less what the way takes, is what arrives."),
            draw(Figure::Budget, 4, "What arrives must be above the weakest signal the receiver still reads, and the gap between the two is the margin. LoRa is made to read very weak signals: weaker than the noise."),
            draw(Figure::Working(W_TANK_NOISE), 3, "Noise is everywhere. In a band of 125 kHz it adds up to −117 dBm. LoRa sends each symbol as a sweep across the band, and a sweep is found under the noise: 7.5 dB under it at a spreading factor of 7, and 20 dB under it at 12."),
            draw(Figure::Working(W_TANK_PATH), 4, "Now the way. At 433 MHz the first metre takes 25 dB, and three kilometres over an open field take 119 dB in all. Of the 17 dBm that are sent, −102 dBm arrive: 22 dB above what the fastest setting reads."),
            draw(Figure::Working(W_TANK_COST), 3, "Why not always the slowest setting, which reaches furthest? Every step up doubles the time in the air. Ten bytes take 41 ms at 7 and nearly a second at 12, and the radio takes 87 mA all the while. On two cells that matters."),
            step("Here are the two ends. The first board sends a line every two seconds, and lights its blue lamp while the line is in the air. The trace is that lamp: a short nick, 41 ms long.", "", "scope"),
            step("The second radio is put three kilometres off. Select the second board and read what it prints: every line still comes in, at about −102 dBm, as the sum said.", "set RF2=at:3000; select U2", "it-says"),
            step("At thirty kilometres nothing comes. The signal is 12 dB under the noise, and at 7 the radio reads only 7.5 dB under it.", "set RF2=at:30000", "it-says"),
            step("Both knobs go to the top: a spreading factor of 12 at both ends. Each line is now in the air for a second, and it arrives. That is the bargain of LoRa: slower reaches further.", "set RV1=1; set RV2=1", "scope"),
        ],
    },
    Tour {
        id: "design-page",
        title: "Design a lamp that a phone switches",
        gist: "A board on the Wi-Fi that serves a page of its own: an address, a server, and what a press sends.",
        course: Course::Design,
        cover: (Figure::Table(&T_PAGE_ASK), 3),
        start: Start::Example("esp-web"),
        steps: &[
            draw(Figure::Kinds(K_PAGE_PARTS), 0, "A lamp is to be switched from any phone in the house, with no app: only a page with two buttons. The board for that has a Wi-Fi radio in its chip. First it joins the network, and the router gives it an address."),
            draw(Figure::Kinds(K_PAGE_PARTS), 1, "Then it waits. A server listens at a door with a number, 80 for web pages, and does nothing until somebody asks. The browser of a phone is the one that asks."),
            draw(Figure::Table(&T_PAGE_ASK), 1, "What is asked is a line of plain text: GET, and the name of what is wanted. A press on the button of the page asks for /on. The board switches its pin, and answers: go back to the page."),
            draw(Figure::Table(&T_PAGE_ASK), 3, "So the browser asks again, for the page itself, and gets it: some six hundred letters that the sketch writes afresh each time, with the word on or off put in as the light now is."),
            draw(Figure::Working(W_PAGE_PIN), 2, "The lamp of this circuit is an LED. The pins of this board are at 3.3 V, so its resistor is worked out for that: 220 ohms give 6.4 mA. A lamp on the mains would hang on a relay board in its place."),
            draw(Figure::Working(W_PAGE_REACH), 3, "How far from the router may it stand? Indoors, every wall takes its share. Twenty metres through a house cost 86 dB, and what arrives is still 9 dB above what the board needs at full speed."),
            step("Here is the board. Select it and read its serial port: it has joined the Wi-Fi, it says its address, and its web server is up.", "select U1", "it-says"),
            step("The page is made by the sketch itself, line by line: two links, to /on and to /off, and a line that says how often it was asked.", "", "its-sketch"),
            step("Now it is yours. Press Open its page in the panel: the page opens in the browser of this computer, and its two buttons switch the light on GPIO 4. Each press is printed on the serial port.", "", "panel"),
        ],
    },
    Tour {
        id: "design-broker",
        title: "Design a switch and a lamp that do not know each other",
        gist: "Why ten devices want a broker, what a topic is, and a message that is kept for whoever comes late.",
        course: Course::Design,
        cover: (Figure::Table(&T_BROKER_TOPICS), 2),
        start: Start::Example("esp-mqtt"),
        steps: &[
            draw(Figure::Working(W_BROKER_PAIRS), 2, "A switch in one room is to work a lamp in another. Tomorrow a phone is to work it too, and a second switch. If each had to know each, ten devices would be 45 pairs to set up."),
            draw(Figure::Working(W_BROKER_PAIRS), 3, "So nobody knows anybody. Everything connects to one broker, and needs one address: that of the broker."),
            draw(Figure::Table(&T_BROKER_TOPICS), 1, "Whoever has something to say publishes it on a topic, which is a name like a path. Whoever wants to hear it subscribes to that name. The switch publishes on set. The lamp publishes what it now is on state."),
            draw(Figure::Table(&T_BROKER_TOPICS), 2, "On a third topic the lamp says that it is there. And it leaves a last will with the broker: should it drop off without a goodbye, the broker publishes no in its name."),
            draw(Figure::Working(W_BROKER_COST), 3, "A message is small: 25 bytes for toggle. The state is published to be kept, so a board that comes late is told at once what the lamp is."),
            step("Here are two boards, and the broker of the place. The lower board has the button, the upper one the lamp. Both have joined the Wi-Fi and connected to the broker.", "", "canvas"),
            step("The button is pressed. The lower board publishes toggle. The upper one hears it and switches its lamp, publishes that it is on, and the lower board lights its own to match.", "set SW1=1", "part:LED1"),
            step("The button is let go. And here is the broker itself: every message in a list, with its topic, and a mark on those that are kept.", "set SW1=0; view broker", "broker-window"),
            step("From here you can publish yourself: on, off or toggle on kislap/lamp/set. The lamp obeys you as it obeys the button, and does not know the difference. That is what a broker is for.", "", "broker-window"),
        ],
    },
    Tour {
        id: "design-clock",
        title: "Design a clock that sets itself",
        gist: "A chip that only counts, a crystal that drifts, the hour asked from the network, and a display on two wires.",
        course: Course::Design,
        cover: (Figure::Working(W_CLOCK_DRIFT), 3),
        start: Start::Example("esp-oled"),
        steps: &[
            draw(Figure::Working(W_CLOCK_DRIFT), 1, "A clock on a shelf is to show the hour to the second, and never be set by hand. A chip has no idea what day it is. It counts the beats of a crystal, from the moment its supply comes."),
            draw(Figure::Working(W_CLOCK_DRIFT), 3, "And a crystal is a little off: twenty parts in a million. That is nearly two seconds a day, and nearly a minute a month. A clock that is to stay right has to be put right again and again."),
            draw(Figure::Working(W_CLOCK_ASK), 2, "So it asks. On the network there are servers that keep the time of atomic clocks. The answer takes a moment to come, so the board notes when it asked, and takes half of the trip as the age of the answer."),
            draw(Figure::Working(W_CLOCK_ASK), 3, "The servers give the time of Greenwich. Manila is eight hours ahead all the year round, and the sketch says so once, in seconds."),
            draw(Figure::Kinds(K_CLOCK_BUS), 2, "Now the display. It hangs on two wires: a clock, and a wire for the data. Many chips can share them, for each has a number of its own. This display answers to 0x3C."),
            draw(Figure::Working(W_CLOCK_SCREEN), 3, "It has 128 by 64 points, and each is one bit: 1024 bytes for a whole picture. At the speed of this bus that takes 23 thousandths of a second, so a picture a second is easy."),
            step("Here it is: the board, and the display on two of its pins, GPIO 7 for the data and GPIO 6 for the clock. On this family any two pins can be the bus. The display takes its supply from the 3.3 V pin.", "", "part:DS1"),
            step("Select the display to see it large: the time of Manila, the date over it, and a bar that fills with the seconds.", "select DS1", "panel"),
            step("The serial port of the board says the same, once a second. After a power cut it asks for the hour anew. Nobody sets this clock.", "select U1", "it-says"),
        ],
    },
    Tour {
        id: "design-tilt",
        title: "Design an alarm for a parcel that tilts",
        gist: "A sensor that feels which way is down: counts, three pulls, and the angle between them.",
        course: Course::Design,
        cover: (Figure::Working(W_TILT_ANGLE), 3),
        start: Start::Example("esp-motion"),
        steps: &[
            draw(Figure::Kinds(K_TILT_AXES), 0, "A parcel with a plant in it must stay upright, and a board inside is to light a lamp when it is tilted by more than 30 degrees. What feels a tilt? A chip that measures how hard it is pulled, along three axes."),
            draw(Figure::Kinds(K_TILT_AXES), 2, "At rest the only pull is that of the earth. Lying flat, all of it is along Z. Tilted, part of it moves to X or to Y. And whichever way it lies, the three together are one g."),
            draw(Figure::Working(W_TILT_COUNTS), 3, "The chip gives numbers, not volts: sixteen bits with a sign for each axis. At its finest range one g is 16 384 counts. So 8192 counts are half a g."),
            draw(Figure::Table(&T_TILT_ASK), 2, "It does not speak until it is asked. The board names its address and the register it wants to read from, and the sensor sends six bytes: two for each axis, the upper one first."),
            draw(Figure::Working(W_TILT_ANGLE), 3, "From three pulls to an angle. The length of the pull is the root of the sum of the squares. Z over that length is the cosine of the tilt. With 0.87 g on Z, the tilt is 30 degrees."),
            step("Here is the board of the parcel, with the sensor on two of its pins. Select the board and read its serial port: the three pulls, twice a second, and which side is up.", "select U1", "it-says"),
            step("The sensor is rolled by 20 degrees. Part of the pull has moved to another axis, and the tilt is printed. The lamp stays dark.", "set U2=roll:20", "it-says"),
            step("Rolled to 40 degrees: past the limit, and the lamp lights.", "set U2=roll:40", "part:LED1"),
            step("A bump of the road is not a tilt. Shaken, the readings jump. A real alarm throws away a reading whose length is far from one g, and waits for three in a row. That is yours to write into the sketch.", "set U2=roll:0; set U2=shake:0.5", "it-says"),
        ],
    },
    Tour {
        id: "design-sine",
        title: "Design a sine wave out of pulses",
        gist: "A pin that knows on and off, an average that follows a sine, and two parts that let the pulses go.",
        course: Course::Design,
        cover: (Figure::Working(W_SINE_RC), 3),
        start: Start::Example("esp-sine"),
        steps: &[
            draw(Figure::Working(W_SINE_SHARE), 2, "A board is to give a smooth sine wave, and its pins know two levels only: 0 V and 3.3 V. But a pin that is on for half the time is at half of 3.3 V, on average."),
            draw(Figure::Working(W_SINE_SHARE), 3, "This sketch pulses a pin twenty thousand times a second, and sets the share of each pulse in 1024 steps: three thousandths of a volt for each. A share that follows a sine makes an average that is a sine."),
            draw(Figure::Working(W_SINE_RC), 2, "What keeps the average and lets the pulses go? A resistor and a capacitor: a tank with a narrow pipe. Their product is how slow they are, 2.2 milliseconds, and that puts their corner at 72 Hz."),
            draw(Figure::Working(W_SINE_RC), 3, "The pulses are far above that corner. What is left of them is a ripple of 19 thousandths of a volt, on a wave of three volts."),
            draw(Figure::Working(W_SINE_LIMIT), 3, "The wave itself must stay well below the corner, or it is cut down too. A wave of five hertz passes whole. One of fifty loses a fifth, and one of a hundred nearly half."),
            step("Here it is. Channel 1 of the scope is the pin: pulses that grow wider and narrower. Channel 2 is after the resistor: the sine, two waves a second.", "", "scope"),
            step("Five is typed into the serial monitor of the board. Five waves a second now, and as tall as before.", "set U1=say:5", "scope"),
            step("And a hundred. The wave is faster than the corner of the two parts, and it has shrunk to a little more than half. The sum said 0.58.", "set U1=say:100", "scope"),
            step("To move the corner, change C1. A smaller one lets faster waves through, and more of the pulses with them. Every filter is that bargain.", "set U1=say:5; select C1", "values"),
        ],
    },
    Tour {
        id: "solve-ohm-current",
        title: "One resistor",
        gist: "Ohm's law for a current: voltage divided by resistance.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_OHM_CURRENT), 4),
        start: Start::Like("ohm-current", "BT1=9; R1=1500"),
        steps: &[
            work(WORK_OHM_CURRENT, 0, "Here is a problem like the one you are about to get. A 9 V supply across a resistor of 1.5 kΩ. How much current flows?", "", "canvas"),
            work(WORK_OHM_CURRENT, 1, "Start by writing down what you know. The supply gives 9 V.", "", "part:BT1"),
            work(WORK_OHM_CURRENT, 2, "The resistor is 1.5 kΩ. Kilo means a thousand, so that is 1500 Ω.", "", "part:R1"),
            work(WORK_OHM_CURRENT, 3, "The law that ties them together is Ohm's law: current is voltage, divided by resistance.", "", ""),
            work(WORK_OHM_CURRENT, 4, "Put the numbers in. 9 divided by 1500 is 0.006 A. That is 6 mA.", "", ""),
            work(WORK_OHM_CURRENT, 4, "Now let the circuit check us. Switched on, it reads 6 mA through the resistor.", "cover off; select R1", "now"),
            work(WORK_OHM_CURRENT, 4, "Now it is your turn: 12 V, and 2.2 kΩ. The steps are the same. Type the current in the box, and press Check.", "practice ohm-current", "answer"),
        ],
    },
    Tour {
        id: "solve-ohm-divider",
        title: "A voltage divider",
        gist: "Two resistors in a row: the current first, then the share of each.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_OHM_DIVIDER), 4),
        start: Start::Like("ohm-divider", "BT1=9; R1=2000; R2=1000"),
        steps: &[
            work(WORK_OHM_DIVIDER, 0, "Here is a problem like yours. Two resistors in a row across 9 V. R1 is 2 kΩ, and R2 is 1 kΩ. What is the voltage across R2?", "", "canvas"),
            work(WORK_OHM_DIVIDER, 1, "The two are in series, so the same current flows through both, and their resistances add up: 3 kΩ in all.", "", "part:R1"),
            work(WORK_OHM_DIVIDER, 2, "So the current is 9 V divided by 3 kΩ. That is 3 mA.", "", ""),
            work(WORK_OHM_DIVIDER, 3, "That current through R2 makes a voltage: 3 mA times 1 kΩ is 3 V.", "", "part:R2"),
            work(WORK_OHM_DIVIDER, 4, "There is a shortcut that does both steps at once: the supply, times R2, over the two added together.", "", ""),
            work(WORK_OHM_DIVIDER, 4, "Switch it on. The circuit agrees: 3 V across R2.", "cover off; select R2", "now"),
            work(WORK_OHM_DIVIDER, 4, "Now yours: 12 V, with 10 kΩ and 4.7 kΩ. Work out the voltage across R2 the same way, type it in the box, and press Check.", "practice ohm-divider", "answer"),
        ],
    },
    Tour {
        id: "solve-ohm-power",
        title: "Will it survive?",
        gist: "Power in a resistor, and whether it is more than the part can take.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_OHM_POWER), 3),
        start: Start::Like("ohm-power", "BT1=12; R1=1000"),
        steps: &[
            work(WORK_OHM_POWER, 0, "Here is a problem like yours. A resistor of 1 kΩ across a 12 V supply. How much power does it turn into heat, and can it take that?", "", "canvas"),
            work(WORK_OHM_POWER, 1, "Power is voltage times current. With Ohm's law that becomes: voltage squared, divided by resistance.", "", "part:R1"),
            work(WORK_OHM_POWER, 2, "12 squared is 144. Divided by 1000 Ω, that is 0.144 W, or 144 mW.", "", ""),
            work(WORK_OHM_POWER, 3, "Now compare it with what the part is rated for. A quarter of a watt is 250 mW, and 144 is well inside that.", "", ""),
            work(WORK_OHM_POWER, 3, "Switch it on. The panel reads 144 mW of heat: warm, but safe.", "cover off; select R1", "now"),
            work(WORK_OHM_POWER, 3, "Now yours: 330 Ω across 9 V. Work out the power, type it in the box, and press Check. Then ask yourself: is it inside a quarter of a watt?", "practice ohm-power", "answer"),
        ],
    },
    Tour {
        id: "solve-series-three",
        title: "Three in a row",
        gist: "Resistors in series: add them, find the one current, then each share.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_SERIES_THREE), 3),
        start: Start::Like("series-three", "BT1=9; R1=470; R2=1000; R3=1500"),
        steps: &[
            work(WORK_SERIES_THREE, 0, "Here is a problem like yours. Three resistors in a row across 9 V: 470 Ω, 1 kΩ and 1.5 kΩ. What is the voltage across the middle one?", "", "canvas"),
            work(WORK_SERIES_THREE, 1, "In series, resistances simply add. 470, plus 1000, plus 1500, is 2970 Ω. That is 2.97 kΩ.", "", ""),
            work(WORK_SERIES_THREE, 2, "There is only one path, so the same current flows through all three. 9 V over 2.97 kΩ is 3.03 mA.", "", ""),
            work(WORK_SERIES_THREE, 3, "Each resistor takes its share of the voltage: its own resistance, times that current. For R2, 3.03 mA times 1 kΩ is 3.03 V.", "", "part:R2"),
            work(WORK_SERIES_THREE, 3, "Switch it on. R2 has 3.03 V across it. And the three shares add up to the 9 V of the supply, as they must.", "cover off; select R2", "now"),
            work(WORK_SERIES_THREE, 3, "Now yours: 12 V, with 1 kΩ, 2.2 kΩ and 3.3 kΩ. Add them, find the current, and type the voltage across R2 in the box.", "practice series-three", "answer"),
        ],
    },
    Tour {
        id: "solve-parallel-total",
        title: "Two side by side",
        gist: "Resistors in parallel: each takes its own current, and the supply gives them all.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_PARALLEL_TOTAL), 3),
        start: Start::Like("parallel-total", "BT1=12; R1=2200; R2=3300"),
        steps: &[
            work(WORK_PARALLEL_TOTAL, 0, "Here is a problem like yours. Two resistors side by side across 12 V: 2.2 kΩ and 3.3 kΩ. How much current does the supply give?", "", "canvas"),
            work(WORK_PARALLEL_TOTAL, 1, "Side by side, each resistor is joined straight to the supply. So each has the whole 12 V across it. Through R1, that is 12 V over 2.2 kΩ: 5.45 mA.", "", "part:R1"),
            work(WORK_PARALLEL_TOTAL, 2, "And through R2, 12 V over 3.3 kΩ: 3.64 mA. The larger resistor takes less.", "", "part:R2"),
            work(WORK_PARALLEL_TOTAL, 3, "The supply has to give both. 5.45 plus 3.64 is 9.09 mA.", "", "part:BT1"),
            work(WORK_PARALLEL_TOTAL, 3, "Switch it on. The supply gives 9.09 mA: more than either resistor would take alone. Two paths side by side always carry more than one.", "cover off; select BT1", "now"),
            work(WORK_PARALLEL_TOTAL, 3, "Now yours: 9 V, with 1 kΩ and 2.2 kΩ. Find each current, add them, and type the current of the supply in the box.", "practice parallel-total", "answer"),
        ],
    },
    Tour {
        id: "solve-series-parallel",
        title: "One, then two side by side",
        gist: "Make one resistor of the pair. What is left is a voltage divider.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_SERIES_PARALLEL), 3),
        start: Start::Like("series-parallel", "BT1=9; R1=470; R2=1000; R3=1000"),
        steps: &[
            work(WORK_SERIES_PARALLEL, 0, "Here is a problem like yours. R1, 470 Ω, feeds two resistors of 1 kΩ that are side by side, from 9 V. What is the voltage across R2?", "", "canvas"),
            work(WORK_SERIES_PARALLEL, 1, "Two resistors side by side act as one. Their product, over their sum: 1 kΩ times 1 kΩ, over 2 kΩ, is 500 Ω. Two equal ones always make half.", "", "part:R2"),
            work(WORK_SERIES_PARALLEL, 2, "Now the circuit is a voltage divider: 470 Ω on top, and 500 Ω below. The pair gets 500 over 970 of the supply.", "", ""),
            work(WORK_SERIES_PARALLEL, 3, "9 V times 500 over 970 is 4.64 V. And both resistors of the pair have that same voltage.", "", "part:R3"),
            work(WORK_SERIES_PARALLEL, 3, "Switch it on. R2 has 4.64 V across it, and so has R3.", "cover off; select R2", "now"),
            work(WORK_SERIES_PARALLEL, 3, "Now yours: 12 V, 1 kΩ on top, then 2.2 kΩ and 3.3 kΩ side by side. Make one resistor of the pair first, and type the voltage across R2 in the box.", "practice series-parallel", "answer"),
        ],
    },
    Tour {
        id: "solve-current-divider",
        title: "Which way the current goes",
        gist: "The voltage across a pair, then the current in one of the two.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_CURRENT_DIVIDER), 3),
        start: Start::Like("current-divider", "BT1=12; R1=1000; R2=2200; R3=3300"),
        steps: &[
            work(WORK_CURRENT_DIVIDER, 0, "Here is a problem like yours. R1, 1 kΩ, feeds 2.2 kΩ and 3.3 kΩ side by side, from 12 V. How much current flows through R3?", "", "canvas"),
            work(WORK_CURRENT_DIVIDER, 1, "First make one resistor of the pair. 2.2 times 3.3, over 5.5, is 1.32 kΩ.", "", "part:R2"),
            work(WORK_CURRENT_DIVIDER, 2, "Then the divider. The pair gets 1.32 over 2.32 of the 12 V. That is 6.83 V.", "", ""),
            work(WORK_CURRENT_DIVIDER, 3, "That voltage stands across R3 by itself. 6.83 V over 3.3 kΩ is 2.07 mA.", "", "part:R3"),
            work(WORK_CURRENT_DIVIDER, 3, "Switch it on. R3 carries 2.07 mA, and R2 carries more: 3.1 mA. The smaller resistor takes the larger share.", "cover off; select R3", "now"),
            work(WORK_CURRENT_DIVIDER, 3, "Now yours: 9 V, 470 Ω on top, then 1 kΩ and 1.5 kΩ. Find the voltage across the pair, then the current through R3, and type it in the box.", "practice current-divider", "answer"),
        ],
    },
    Tour {
        id: "solve-divider-loaded",
        title: "A divider with something on it",
        gist: "Why a divider gives less as soon as something is connected to it.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_DIVIDER_LOADED), 3),
        start: Start::Like("divider-loaded", "BT1=9; R3=22000"),
        steps: &[
            work(WORK_DIVIDER_LOADED, 0, "Here is a problem like yours. Two resistors of 10 kΩ divide 9 V, and a load of 22 kΩ is connected across the lower one. What is the voltage across the load?", "", "canvas"),
            work(WORK_DIVIDER_LOADED, 1, "Without the load it would be easy: two equal resistors, so half of 9 V. That is 4.5 V.", "", "part:R2"),
            work(WORK_DIVIDER_LOADED, 2, "But the load is side by side with R2, and the two act as one smaller resistor. 10 times 22, over 32, is 6.88 kΩ.", "", "part:R3"),
            work(WORK_DIVIDER_LOADED, 3, "Now the divider has 10 kΩ on top, and only 6.88 kΩ below. 9 V times 6.88 over 16.88 is 3.67 V. The load has pulled the voltage down.", "", ""),
            work(WORK_DIVIDER_LOADED, 3, "Switch it on. The load has 3.67 V, not 4.5. That is why a divider is only good for loads that take very little.", "cover off; select R3", "now"),
            work(WORK_DIVIDER_LOADED, 3, "Now yours: 12 V, and all three resistors are 10 kΩ. Type the voltage across the load, R3, in the box.", "practice divider-loaded", "answer"),
        ],
    },
    Tour {
        id: "solve-divider-design",
        title: "Make 3.3 V out of 5 V",
        gist: "Choosing the lower resistor of a divider for the voltage you want.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_DIVIDER_DESIGN), 4),
        start: Start::Like("divider-design", "BT1=9; R1=4700"),
        steps: &[
            work(WORK_DIVIDER_DESIGN, 0, "Here is a problem like yours. A chip wants 5 V, and there is only a 9 V battery. R1 is 4.7 kΩ. Which resistor below it gives 5 V?", "", "canvas"),
            work(WORK_DIVIDER_DESIGN, 1, "R2 has to take 5 V, and leave 4 V for R1. The same current flows through both, so their resistances stand as their voltages do: 5 to 4.", "", ""),
            work(WORK_DIVIDER_DESIGN, 2, "So R2 is 4.7 kΩ, times 5 over 4. That is 5.88 kΩ.", "", "part:R2"),
            work(WORK_DIVIDER_DESIGN, 3, "Nobody sells 5.88 kΩ. The nearest that is sold is 5.6 kΩ.", "", "part:R2"),
            work(WORK_DIVIDER_DESIGN, 4, "Check what 5.6 kΩ gives. 9 V times 5.6 over 10.3 is 4.89 V. Close enough for most chips.", "", ""),
            work(WORK_DIVIDER_DESIGN, 4, "So set R2 to 5.6 kΩ, and read the voltage across it.", "set R2=5600; select R2", "now"),
            work(WORK_DIVIDER_DESIGN, 4, "Now yours: 5 V, R1 is 10 kΩ, and 3.3 V is wanted. Select R2, and change its value until the voltage across it is 3.3 V.", "practice divider-design", "panel"),
        ],
    },
    Tour {
        id: "solve-battery-inside",
        title: "A battery is not perfect",
        gist: "The resistance inside a battery, and the voltage that never reaches the load.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_BATTERY_INSIDE), 4),
        start: Start::Like("battery-inside", "R1=22"),
        steps: &[
            work(WORK_BATTERY_INSIDE, 0, "Here is a problem like yours. A 9 V battery with 1 Ω inside it feeds a load of 22 Ω. What voltage does the load really get?", "", "canvas"),
            work(WORK_BATTERY_INSIDE, 1, "The resistance inside the battery is in series with the load. The current has to pass through both: 1 plus 22 is 23 Ω.", "", "part:BT1"),
            work(WORK_BATTERY_INSIDE, 2, "So the current is 9 V over 23 Ω: 391 mA.", "", ""),
            work(WORK_BATTERY_INSIDE, 3, "That current drops some voltage inside the battery itself. 391 mA times 1 Ω is 0.39 V. It never reaches the load, and it warms the battery.", "", "part:BT1"),
            work(WORK_BATTERY_INSIDE, 4, "The load gets the rest: 9 minus 0.39 is 8.61 V.", "", "part:R1"),
            work(WORK_BATTERY_INSIDE, 4, "Switch it on. The load has 8.61 V. The more current you take from a battery, the more of its voltage stays inside.", "cover off; select R1", "now"),
            work(WORK_BATTERY_INSIDE, 4, "Now yours: the same battery, with a load of 47 Ω. Type the voltage across R1 in the box.", "practice battery-inside", "answer"),
        ],
    },
    Tour {
        id: "solve-two-sources",
        title: "Two supplies, one loop",
        gist: "Kirchhoff's voltage law: once round the loop, and the pushes are added up.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_TWO_SOURCES), 3),
        start: Start::Like("two-sources", "BT1=9; BT2=3; R1=1000; R2=2000"),
        steps: &[
            work(WORK_TWO_SOURCES, 0, "Here is a problem like yours. Two supplies, 9 V and 3 V, in one loop with 1 kΩ and 2 kΩ. They are joined plus to plus, so they push against each other. How much current flows?", "", "canvas"),
            work(WORK_TWO_SOURCES, 1, "Go once round the loop, and add up the pushes. The 9 V supply pushes one way, the 3 V supply the other. What is left to drive the current is the difference: 6 V.", "", "part:BT2"),
            work(WORK_TWO_SOURCES, 2, "The two resistors are in series, so they add: 3 kΩ.", "", "part:R2"),
            work(WORK_TWO_SOURCES, 3, "6 V over 3 kΩ is 2 mA. And it flows the way the stronger supply pushes: backwards through the weaker one, which is how a battery is charged.", "", "part:R1"),
            work(WORK_TWO_SOURCES, 3, "Switch it on. 2 mA flows through R1, and through everything else in the loop.", "cover off; select R1", "now"),
            work(WORK_TWO_SOURCES, 3, "Now yours: 12 V against 5 V, with 1 kΩ and 2.2 kΩ. Type the current through R1 in the box.", "practice two-sources", "answer"),
        ],
    },
    Tour {
        id: "solve-node-voltage",
        title: "Two supplies, one meeting point",
        gist: "Kirchhoff's current law: what flows into a point flows out of it.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_NODE_VOLTAGE), 4),
        start: Start::Like("node-voltage", "BT1=9; BT2=3; R1=1000; R2=1000; R3=1000"),
        steps: &[
            work(WORK_NODE_VOLTAGE, 0, "Here is a problem like yours. A 9 V supply and a 3 V supply each feed one meeting point through 1 kΩ, and a third 1 kΩ goes from that point to ground. What is the voltage at the meeting point?", "", "canvas"),
            work(WORK_NODE_VOLTAGE, 1, "Call that voltage V. The rule is that what flows into a point flows out of it. From the left comes 9 minus V, over 1 kΩ. From the right, 3 minus V, over 1 kΩ. And V over 1 kΩ leaves through R3.", "", "part:R3"),
            work(WORK_NODE_VOLTAGE, 2, "All three resistors are 1 kΩ here. Multiply everything by 1 kΩ, and it is gone: 9 minus V, plus 3 minus V, equals V.", "", ""),
            work(WORK_NODE_VOLTAGE, 3, "Bring every V to one side. 12 V equals three times V.", "", ""),
            work(WORK_NODE_VOLTAGE, 4, "So V is 4 V. Look at what that means: the 3 V supply is below the meeting point, so current flows into it, not out of it.", "", "part:R2"),
            work(WORK_NODE_VOLTAGE, 4, "Switch it on. R3 has 4 V across it.", "cover off; select R3", "now"),
            work(WORK_NODE_VOLTAGE, 4, "Now yours: 12 V through 1 kΩ, 6 V through 2 kΩ, and 3 kΩ to ground. The resistors differ, so keep them in the sum. Type the voltage across R3 in the box.", "practice node-voltage", "answer"),
        ],
    },
    Tour {
        id: "solve-bridge",
        title: "A bridge out of balance",
        gist: "Two dividers and a meter between them: the bridge that sensors are read with.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_BRIDGE), 3),
        start: Start::Like("bridge", "BT1=12; R2=3000; R3=2000; R4=2000"),
        steps: &[
            work(WORK_BRIDGE, 0, "Here is a problem like yours. Two dividers side by side on 12 V: 1 kΩ over 3 kΩ on the left, and 2 kΩ over 2 kΩ on the right. A meter joins their middles. What does it read?", "", "canvas"),
            work(WORK_BRIDGE, 1, "Take the left divider by itself. Its middle is at 12 V times 3 over 4: 9 V.", "", "part:R2"),
            work(WORK_BRIDGE, 2, "Now the right one. Two equal resistors, so its middle is at half: 6 V.", "", "part:R4"),
            work(WORK_BRIDGE, 3, "The meter is between the two middles, so it reads their difference: 9 minus 6 is 3 V. It has a million ohms, so it disturbs neither divider.", "", "part:R5"),
            work(WORK_BRIDGE, 3, "Switch it on. The meter has 3 V across it. Make both dividers the same, and it would read nothing. That is a bridge in balance, and it is how the small changes of a sensor are measured.", "cover off; select R5", "now"),
            work(WORK_BRIDGE, 3, "Now yours: 10 V, with 1 kΩ over 2 kΩ, and 1 kΩ over 1 kΩ. Type the voltage across the meter, R5, in the box.", "practice bridge", "answer"),
        ],
    },
    Tour {
        id: "solve-cap-blocks",
        title: "A capacitor in the way",
        gist: "A full capacitor lets no steady current through, and takes all the voltage.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_CAP_BLOCKS), 3),
        start: Start::Like("cap-blocks", "BT1=5; R1=4700"),
        steps: &[
            work(WORK_CAP_BLOCKS, 0, "Here is a problem like yours. A capacitor in series with 4.7 kΩ, across 5 V. The supply has been on for a long time. What is the voltage across the capacitor?", "", "canvas"),
            work(WORK_CAP_BLOCKS, 1, "A capacitor is a tank. Current flows into it while it fills, and stops when it is full. After a long time it is full: no current flows any more.", "", "part:C1"),
            work(WORK_CAP_BLOCKS, 2, "With no current, the resistor drops nothing. Zero amps times 4.7 kΩ is 0 V.", "", "part:R1"),
            work(WORK_CAP_BLOCKS, 3, "So the capacitor has taken everything: 5 V. The size of the resistor only decides how long the filling takes, not where it ends.", "", "part:C1"),
            work(WORK_CAP_BLOCKS, 3, "Switch it on. Almost at once the capacitor is at 5 V, and the dots stop moving: no current.", "cover off; select C1", "now"),
            work(WORK_CAP_BLOCKS, 3, "Now yours: 9 V, and 10 kΩ. Type the voltage across C1 in the box.", "practice cap-blocks", "answer"),
        ],
    },
    Tour {
        id: "solve-cap-divider",
        title: "A capacitor on a divider",
        gist: "Once it is full, a capacitor is as if it were not there.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_CAP_DIVIDER), 3),
        start: Start::Like("cap-divider", "BT1=9; R1=4700; R2=4700"),
        steps: &[
            work(WORK_CAP_DIVIDER, 0, "Here is a problem like yours. Two resistors of 4.7 kΩ divide 9 V, and a capacitor is across the lower one. Long after switching on, what is the voltage across the capacitor?", "", "canvas"),
            work(WORK_CAP_DIVIDER, 1, "While it fills, the capacitor takes current, and the voltage is still rising. But once it is full it takes none. Then it is as if it were not there.", "", "part:C1"),
            work(WORK_CAP_DIVIDER, 2, "What is left is a plain divider. The lower resistor gets 4.7 over 9.4 of the supply: half.", "", "part:R2"),
            work(WORK_CAP_DIVIDER, 3, "Half of 9 V is 4.5 V. The capacitor is across R2, so that is its voltage too.", "", "part:C1"),
            work(WORK_CAP_DIVIDER, 3, "Switch it on. The capacitor settles at 4.5 V. This is how a capacitor steadies a voltage: it holds it, and takes nothing.", "cover off; select C1", "now"),
            work(WORK_CAP_DIVIDER, 3, "Now yours: 12 V, with 10 kΩ over 22 kΩ. Type the voltage across C1 in the box.", "practice cap-divider", "answer"),
        ],
    },
    Tour {
        id: "solve-coil-steady",
        title: "A coil on DC",
        gist: "To a steady current a coil is only its wire.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_COIL_STEADY), 3),
        start: Start::Like("coil-steady", "BT1=9; R1=470"),
        steps: &[
            work(WORK_COIL_STEADY, 0, "Here is a problem like yours. A coil whose wire has 5 Ω, in series with 470 Ω, across 9 V. Long after switching on, how much current flows?", "", "canvas"),
            work(WORK_COIL_STEADY, 1, "A coil fights every change of its current. But a steady current does not change, so there is nothing to fight. What is left of the coil is its wire: 5 Ω.", "", "part:L1"),
            work(WORK_COIL_STEADY, 2, "That is in series with the resistor: 475 Ω in all.", "", "part:R1"),
            work(WORK_COIL_STEADY, 3, "9 V over 475 Ω is 18.9 mA. The coil hardly matters: without it, it would be 19.1.", "", ""),
            work(WORK_COIL_STEADY, 3, "Switch it on. The current climbs for a moment, and stays at 18.9 mA.", "cover off; select L1", "now"),
            work(WORK_COIL_STEADY, 3, "Now yours: 12 V, and 1 kΩ. Type the current through L1 in the box.", "practice coil-steady", "answer"),
        ],
    },
    Tour {
        id: "solve-diode-series",
        title: "A diode in the way",
        gist: "Take off the 0.7 V the diode keeps, then use Ohm's law.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_DIODE_SERIES), 4),
        start: Start::Like("diode-series", "BT1=9; R1=1000"),
        steps: &[
            work(WORK_DIODE_SERIES, 0, "Here is a problem like yours. A diode and a 1 kΩ resistor in a row, across 9 V. How much current flows?", "", "canvas"),
            work(WORK_DIODE_SERIES, 1, "First, look which way the diode points. Its arrow points the way the current wants to go, so it conducts.", "", "part:D1"),
            work(WORK_DIODE_SERIES, 2, "A silicon diode that conducts keeps about 0.7 V for itself.", "", "part:D1"),
            work(WORK_DIODE_SERIES, 3, "The resistor gets what is left: 9 minus 0.7 is 8.3 V.", "", "part:R1"),
            work(WORK_DIODE_SERIES, 4, "And Ohm's law gives the current: 8.3 V divided by 1000 Ω is 8.3 mA.", "", ""),
            work(WORK_DIODE_SERIES, 4, "Switch it on. The circuit reads a little more, because a real diode keeps slightly less than 0.7 V. That is close enough.", "cover off; select R1", "now"),
            work(WORK_DIODE_SERIES, 4, "Now yours: 12 V, and 2.2 kΩ. Take 0.7 V off for the diode, then use Ohm's law. Type the current in the box, and press Check.", "practice diode-series", "answer"),
        ],
    },
    Tour {
        id: "solve-diode-reverse",
        title: "The diode turned round",
        gist: "A diode the wrong way round: no current, and all the voltage across it.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_DIODE_REVERSE), 3),
        start: Start::Like("diode-reverse", "BT1=9; R1=1000"),
        steps: &[
            work(WORK_DIODE_REVERSE, 0, "Here is a problem like yours. The same circuit, but the diode is put in backwards. What is the voltage across the diode?", "", "canvas"),
            work(WORK_DIODE_REVERSE, 1, "The arrow now points against the current. A diode the wrong way round is a closed valve: no current flows.", "", "part:D1"),
            work(WORK_DIODE_REVERSE, 2, "With no current, the resistor has no voltage across it. Ohm's law: nothing, times 1000 Ω, is nothing.", "", "part:R1"),
            work(WORK_DIODE_REVERSE, 3, "So all 9 V of the supply stand across the diode. It holds the whole voltage back.", "", "part:D1"),
            work(WORK_DIODE_REVERSE, 3, "Switch it on. No dots move, and the diode has 9 V across it.", "cover off; select D1", "now"),
            work(WORK_DIODE_REVERSE, 3, "Now yours, with a 12 V supply. Type the voltage across the diode in the box, and press Check.", "practice diode-reverse", "answer"),
        ],
    },
    Tour {
        id: "solve-diode-two",
        title: "Two diodes in a row",
        gist: "Each diode keeps its 0.7 V. The resistor gets the rest.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_DIODE_TWO), 3),
        start: Start::Like("diode-two", "BT1=12; R1=1000"),
        steps: &[
            work(WORK_DIODE_TWO, 0, "Here is a problem like yours. Two diodes and a 1 kΩ resistor in a row, across 12 V. How much current flows?", "", "canvas"),
            work(WORK_DIODE_TWO, 1, "Both diodes point the way of the current, so both conduct, and each keeps its 0.7 V. Together that is 1.4 V.", "", "part:D1"),
            work(WORK_DIODE_TWO, 2, "The resistor gets the rest: 12 minus 1.4 is 10.6 V.", "", "part:R1"),
            work(WORK_DIODE_TWO, 3, "Ohm's law: 10.6 V divided by 1000 Ω is 10.6 mA.", "", ""),
            work(WORK_DIODE_TWO, 3, "Switch it on. The circuit agrees: 10.6 mA.", "cover off; select R1", "now"),
            work(WORK_DIODE_TWO, 3, "Now yours: 9 V, and 680 Ω. Take off 0.7 V for each diode first. Type the current in the box, and press Check.", "practice diode-two", "answer"),
        ],
    },
    Tour {
        id: "solve-diode-led",
        title: "A resistor for an LED",
        gist: "Choosing the resistor that gives an LED the current you want.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_DIODE_LED), 4),
        start: Start::Like("diode-led", "BT1=12"),
        steps: &[
            work(WORK_DIODE_LED, 0, "Here is a problem like yours. This LED should carry 15 mA from a 12 V supply. Which resistor does that?", "", "canvas"),
            work(WORK_DIODE_LED, 1, "A red LED keeps about 1.85 V when it is lit. The resistor has to take up the rest: 12 minus 1.85 is 10.15 V.", "", "part:LED1"),
            work(WORK_DIODE_LED, 2, "We want 15 mA through it. Ohm's law, turned round: resistance is voltage divided by current. That gives 677 Ω.", "", "part:R1"),
            work(WORK_DIODE_LED, 3, "Nobody sells 677 Ω. Take the next size up that is sold: 680 Ω. A little more resistance is the safe side for the LED.", "", "part:R1"),
            work(WORK_DIODE_LED, 4, "With 680 Ω, the current is 10.15 V over 680 Ω: 14.9 mA. Close enough.", "", ""),
            work(WORK_DIODE_LED, 4, "So set R1 to 680 Ω, and read the current of the LED. That is how every LED resistor is chosen.", "set R1=680; select LED1", "now"),
            work(WORK_DIODE_LED, 4, "Now yours: a 5 V supply, and 10 mA. Select R1, and change its value until the LED current is 10 mA.", "practice diode-led", "panel"),
        ],
    },
    Tour {
        id: "solve-diode-zener",
        title: "A zener regulator",
        gist: "The current in the series resistor, less what the load takes.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_DIODE_ZENER), 4),
        start: Start::Like("diode-zener", "BT1=9; R1=220"),
        steps: &[
            work(WORK_DIODE_ZENER, 0, "Here is a problem like yours. A zener diode holds 5.1 V across a 1 kΩ load. The supply is 9 V, and the series resistor is 220 Ω. How much current flows through the zener?", "", "canvas"),
            work(WORK_DIODE_ZENER, 1, "The zener holds its own voltage: 5.1 V. So R1 has 9 V on one side and 5.1 V on the other. That leaves 3.9 V across it.", "", "part:R1"),
            work(WORK_DIODE_ZENER, 2, "That makes the current through R1: 3.9 V divided by 220 Ω is 17.7 mA.", "", "part:R1"),
            work(WORK_DIODE_ZENER, 3, "Part of it goes to the load. The load has 5.1 V across 1 kΩ, so it takes 5.1 mA.", "", "part:R2"),
            work(WORK_DIODE_ZENER, 4, "The zener takes what is left: 17.7 minus 5.1 is 12.6 mA.", "", "part:D1"),
            work(WORK_DIODE_ZENER, 4, "Switch it on. The zener carries a little over 12 mA, and the load sits at 5.1 V. That is close to what we worked out.", "cover off; select D1", "now"),
            work(WORK_DIODE_ZENER, 4, "Now yours: 12 V, and 470 Ω. Find the current in R1, take off what the load uses, and type the zener's current in the box.", "practice diode-zener", "answer"),
        ],
    },
    Tour {
        id: "solve-diode-or",
        title: "Whichever is higher",
        gist: "Two supplies and two diodes: the higher one feeds the load, the other is shut out.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_DIODE_OR), 3),
        start: Start::Like("diode-or", "BT1=5; BT2=12"),
        steps: &[
            work(WORK_DIODE_OR, 0, "Here is a problem like yours. Two supplies, 5 V and 12 V, each feed the same load through a diode of its own. What is the voltage across the load?", "", "canvas"),
            work(WORK_DIODE_OR, 1, "Ask which supply can lift the load higher. Here it is BT2, with 12 V.", "", "part:BT2"),
            work(WORK_DIODE_OR, 2, "Its diode conducts, and keeps 0.7 V for itself.", "", "part:D2"),
            work(WORK_DIODE_OR, 3, "So the load is at 12 minus 0.7: 11.3 V. Now look at the other diode. It has 5 V in front of it and 11.3 V behind. It is backwards, and lets nothing through.", "", "part:D1"),
            work(WORK_DIODE_OR, 3, "Switch it on. The load has 11.3 V, and all of its current comes from BT2. This is how a device changes over from its battery to a charger by itself.", "cover off; select R1", "now"),
            work(WORK_DIODE_OR, 3, "Now yours: BT1 is 9 V, and BT2 is 6 V. Type the voltage across R1 in the box.", "practice diode-or", "answer"),
        ],
    },
    Tour {
        id: "solve-diode-clamp",
        title: "A diode across the load",
        gist: "What comes through the resistor, less what the load takes.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_DIODE_CLAMP), 3),
        start: Start::Like("diode-clamp", "BT1=12; R1=2200; R2=470"),
        steps: &[
            work(WORK_DIODE_CLAMP, 0, "Here is a problem like yours. 2.2 kΩ feeds a diode from 12 V, and a load of 470 Ω is across the diode. How much current flows through the diode?", "", "canvas"),
            work(WORK_DIODE_CLAMP, 1, "The diode conducts, so it holds 0.7 V. R1 has 12 V on one side and 0.7 V on the other. 11.3 V over 2.2 kΩ is 5.14 mA.", "", "part:R1"),
            work(WORK_DIODE_CLAMP, 2, "The load is across the diode, so it has the same 0.7 V. 0.7 V over 470 Ω is 1.49 mA.", "", "part:R2"),
            work(WORK_DIODE_CLAMP, 3, "What comes through R1 divides between the two. The diode takes what the load leaves: 5.14 minus 1.49 is 3.65 mA.", "", "part:D1"),
            work(WORK_DIODE_CLAMP, 3, "Switch it on. The diode carries about 3.8 mA: a little more than we worked out, because at so small a current it keeps a little less than 0.7 V. The load never sees more than that: this is how an input is protected.", "cover off; select D1", "now"),
            work(WORK_DIODE_CLAMP, 3, "Now yours: 9 V, and both resistors are 1 kΩ. Type the current through D1 in the box.", "practice diode-clamp", "answer"),
        ],
    },
    Tour {
        id: "solve-zener-heat",
        title: "A zener with nothing to feed",
        gist: "The heat in a zener is its voltage times its current, and most with no load.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_ZENER_HEAT), 2),
        start: Start::Like("zener-heat", "BT1=9; R1=220"),
        steps: &[
            work(WORK_ZENER_HEAT, 0, "Here is a problem like yours. A 5.1 V zener is fed from 9 V through 220 Ω, with nothing connected across it. How much heat does the zener make?", "", "canvas"),
            work(WORK_ZENER_HEAT, 1, "The zener holds 5.1 V, so R1 has 3.9 V across it. 3.9 V over 220 Ω is 17.7 mA. With no load, all of it goes through the zener.", "", "part:R1"),
            work(WORK_ZENER_HEAT, 2, "Power is voltage times current. 5.1 V times 17.7 mA is 90 mW.", "", "part:D1"),
            work(WORK_ZENER_HEAT, 2, "Switch it on. The zener turns about 90 mW into heat. A small zener is rated for 500 mW, so this one is safe. But a regulator like this is at its hottest when nothing is connected.", "cover off; select D1", "now"),
            work(WORK_ZENER_HEAT, 2, "Now yours: 12 V, and 470 Ω. Type the power of the zener in the box.", "practice zener-heat", "answer"),
        ],
    },
    Tour {
        id: "solve-led-two",
        title: "Two LEDs in a row",
        gist: "Each LED keeps its own voltage. One resistor serves them both.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_LED_TWO), 3),
        start: Start::Like("led-two", "BT1=12; R1=470"),
        steps: &[
            work(WORK_LED_TWO, 0, "Here is a problem like yours. Two red LEDs and 470 Ω in series across 12 V. How much current flows?", "", "canvas"),
            work(WORK_LED_TWO, 1, "A lit red LED keeps about 1.85 V. Two in a row keep twice that: 3.7 V.", "", "part:LED1"),
            work(WORK_LED_TWO, 2, "The resistor has what is left: 12 minus 3.7 is 8.3 V.", "", "part:R1"),
            work(WORK_LED_TWO, 3, "And Ohm's law gives the current: 8.3 V over 470 Ω is 17.7 mA. The same current lights both LEDs, so one resistor is enough for the two.", "", ""),
            work(WORK_LED_TWO, 3, "Switch it on. About 17.5 mA flows, and both LEDs are lit. They keep a little more than 1.85 V at this current, so the circuit gives slightly less than the sum.", "cover off; select R1", "now"),
            work(WORK_LED_TWO, 3, "Now yours: 9 V, and 220 Ω. Type the current through R1 in the box.", "practice led-two", "answer"),
        ],
    },
    Tour {
        id: "solve-bjt-fixed",
        title: "Fixed bias",
        gist: "The base current first. The collector current is beta times that.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_BJT_FIXED), 3),
        start: Start::Like("bjt-fixed", "BT1=9; R1=330000"),
        steps: &[
            work(WORK_BJT_FIXED, 0, "Here is a problem like yours. The base of this transistor is fed from 9 V through 330 kΩ. Its gain, beta, is 200. How much current flows into the collector?", "", "canvas"),
            work(WORK_BJT_FIXED, 1, "Start at the base. A transistor that is on has about 0.7 V from base to emitter. So R1 has 9 V at one end and 0.7 V at the other: 8.3 V across it.", "", "part:R1"),
            work(WORK_BJT_FIXED, 2, "That gives the base current: 8.3 V divided by 330 kΩ is about 25 µA.", "", "part:R1"),
            work(WORK_BJT_FIXED, 3, "The collector current is beta times that: 200 times 25 µA is 5 mA.", "", "part:Q1"),
            work(WORK_BJT_FIXED, 3, "Switch it on. The collector carries about 5 mA: two hundred times what goes into the base.", "cover off; select Q1", "now"),
            work(WORK_BJT_FIXED, 3, "Now yours: 12 V, and 470 kΩ. Find the base current first, then multiply by beta. Type the collector current in the box.", "practice bjt-fixed", "answer"),
        ],
    },
    Tour {
        id: "solve-bjt-divider",
        title: "Voltage-divider bias",
        gist: "Base, emitter, current, collector: four small steps.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_BJT_DIVIDER), 4),
        start: Start::Like("bjt-divider", "R1=33000"),
        steps: &[
            work(WORK_BJT_DIVIDER, 0, "Here is a problem like yours. R1 and R2 set the base voltage of the transistor. R3 is in the collector, and R4 in the emitter. What is the voltage at the collector?", "", "canvas"),
            work(WORK_BJT_DIVIDER, 1, "R1 and R2 are a voltage divider. The base sits at 12 V, times 10 kΩ, over 43 kΩ. That is 2.79 V.", "", "part:R2"),
            work(WORK_BJT_DIVIDER, 2, "The emitter is 0.7 V below the base: 2.09 V.", "", "part:Q1"),
            work(WORK_BJT_DIVIDER, 3, "That voltage across R4 sets the current: 2.09 V over 1 kΩ is 2.09 mA. Nearly the same current flows in the collector.", "", "part:R4"),
            work(WORK_BJT_DIVIDER, 4, "It makes a drop across R3: 2.09 mA times 2.2 kΩ is 4.6 V. Take that off the 12 V supply, and 7.4 V are left at the collector.", "", "part:R3"),
            work(WORK_BJT_DIVIDER, 4, "Switch it on. The circuit reads a little more. The difference is the small current the base takes, which we left out.", "cover off; select Q1", "now"),
            work(WORK_BJT_DIVIDER, 4, "Now yours, with 47 kΩ for R1. The steps are the same: base, emitter, current, collector. Type the collector voltage in the box.", "practice bjt-divider", "answer"),
        ],
    },
    Tour {
        id: "solve-bjt-switch",
        title: "Switched hard on",
        gist: "When the resistor, not the transistor, decides the current.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_BJT_SWITCH), 4),
        start: Start::Like("bjt-switch", "R1=470"),
        steps: &[
            work(WORK_BJT_SWITCH, 0, "Here is a problem like yours. 5 V drives the base through 10 kΩ. The collector hangs from 12 V on a 470 Ω resistor. Beta is 200. How much current flows into the collector?", "", "canvas"),
            work(WORK_BJT_SWITCH, 1, "First the base current. 5 minus 0.7 is 4.3 V, across 10 kΩ. That is 430 µA.", "", "part:R2"),
            work(WORK_BJT_SWITCH, 2, "Beta times that would be 86 mA.", "", "part:Q1"),
            work(WORK_BJT_SWITCH, 3, "But can R1 let that much through? Even with all 12 V across it, 470 Ω passes only 25.5 mA. So the transistor is fully on. That is called saturated.", "", "part:R1"),
            work(WORK_BJT_SWITCH, 4, "A saturated transistor is a closed switch, with about 0.2 V left across it. So the current is 11.8 V over 470 Ω: 25.1 mA.", "", "part:Q1"),
            work(WORK_BJT_SWITCH, 4, "Switch it on. The collector carries about 25 mA. The resistor decides the current, not the transistor.", "cover off; select Q1", "now"),
            work(WORK_BJT_SWITCH, 4, "Now yours, with 1 kΩ for R1. Check first whether the transistor is saturated. Then type the collector current in the box.", "practice bjt-switch", "answer"),
        ],
    },
    Tour {
        id: "solve-bjt-fixed-vce",
        title: "Where the collector sits",
        gist: "From the base current to the voltage at the collector, in three lines.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_BJT_FIXED_VCE), 3),
        start: Start::Like("bjt-fixed-vce", "BT1=9; R1=470000"),
        steps: &[
            work(WORK_BJT_FIXED_VCE, 0, "Here is a problem like yours. The base is fed from 9 V through 470 kΩ, and the collector hangs from 9 V on 1 kΩ. Beta is 200. What is the voltage at the collector?", "", "canvas"),
            work(WORK_BJT_FIXED_VCE, 1, "Start at the base. R1 has 9 V on one end and 0.7 V on the other. 8.3 V over 470 kΩ is 17.7 µA.", "", "part:R1"),
            work(WORK_BJT_FIXED_VCE, 2, "The collector current is beta times that. 200 times 17.7 µA is 3.54 mA.", "", "part:Q1"),
            work(WORK_BJT_FIXED_VCE, 3, "That current flows through R2, and drops 3.54 V there. The collector has what is left of the 9 V: 5.46 V.", "", "part:R2"),
            work(WORK_BJT_FIXED_VCE, 3, "Switch it on. The collector sits near 5.5 V: about half way, with room to swing up and down. That is where an amplifier wants it.", "cover off; select Q1", "now"),
            work(WORK_BJT_FIXED_VCE, 3, "Now yours: 12 V, and 560 kΩ to the base. Type the voltage at the collector in the box.", "practice bjt-fixed-vce", "answer"),
        ],
    },
    Tour {
        id: "solve-bjt-emitter-bias",
        title: "A resistor under the emitter",
        gist: "Seen from the base, the emitter resistor looks two hundred times as large.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_BJT_EMITTER_BIAS), 3),
        start: Start::Like("bjt-emitter-bias", "BT1=9; R2=1000; R3=470"),
        steps: &[
            work(WORK_BJT_EMITTER_BIAS, 0, "Here is a problem like yours. 470 kΩ feeds the base from 9 V. There is 1 kΩ in the collector, and 470 Ω under the emitter. Beta is 200. How much current flows into the collector?", "", "canvas"),
            work(WORK_BJT_EMITTER_BIAS, 1, "The base current flows through R1, and then, 201 times as large, through the emitter resistor. So seen from the base, R3 looks 201 times as large as it is. 8.3 V, over 470 kΩ plus 94 kΩ, is 14.7 µA.", "", "part:R3"),
            work(WORK_BJT_EMITTER_BIAS, 2, "The collector current is beta times that: 2.94 mA.", "", "part:Q1"),
            work(WORK_BJT_EMITTER_BIAS, 3, "One check, always. Beta times the base current only holds while the transistor is not saturated. The collector is at 9 minus 2.94: 6.06 V. That is well above the emitter, so it holds.", "", "part:R2"),
            work(WORK_BJT_EMITTER_BIAS, 3, "Switch it on. The collector carries about 2.9 mA. The resistor under the emitter makes the current depend less on beta: that is why it is there.", "cover off; select Q1", "now"),
            work(WORK_BJT_EMITTER_BIAS, 3, "Now yours: 12 V, 470 kΩ to the base, 2.2 kΩ in the collector, and 1 kΩ under the emitter. Type the collector current in the box.", "practice bjt-emitter-bias", "answer"),
        ],
    },
    Tour {
        id: "solve-bjt-feedback",
        title: "Bias from the collector",
        gist: "A base resistor fed from the collector: a bias that corrects itself.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_BJT_FEEDBACK), 3),
        start: Start::Like("bjt-feedback", "BT1=9; R1=1000; R2=150000"),
        steps: &[
            work(WORK_BJT_FEEDBACK, 0, "Here is a problem like yours. The collector hangs from 9 V on 1 kΩ, and the base resistor, 150 kΩ, comes from the collector instead of from the supply. Beta is 200. What is the voltage at the collector?", "", "canvas"),
            work(WORK_BJT_FEEDBACK, 1, "Follow the base current. It passes through R1 together with the collector current, 201 times the base current in all, and then through R2. So 8.3 V stands across 150 kΩ, plus 201 times 1 kΩ. That gives 23.6 µA.", "", "part:R2"),
            work(WORK_BJT_FEEDBACK, 2, "Through R1 flows 201 times that: 4.74 mA.", "", "part:R1"),
            work(WORK_BJT_FEEDBACK, 3, "R1 drops 4.74 V, so the collector is at 9 minus 4.74: 4.26 V.", "", "part:Q1"),
            work(WORK_BJT_FEEDBACK, 3, "Switch it on. The collector sits at about 4.25 V. This bias corrects itself: if the transistor conducts more, the collector falls, and the base gets less.", "cover off; select Q1", "now"),
            work(WORK_BJT_FEEDBACK, 3, "Now yours: 12 V, 2.2 kΩ in the collector, and 220 kΩ to the base. Type the voltage at the collector in the box.", "practice bjt-feedback", "answer"),
        ],
    },
    Tour {
        id: "solve-bjt-follower",
        title: "An emitter follower",
        gist: "The emitter sits 0.7 V under the base, whatever the load.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_BJT_FOLLOWER), 3),
        start: Start::Like("bjt-follower", "BT2=3.3; R1=470"),
        steps: &[
            work(WORK_BJT_FOLLOWER, 0, "Here is a problem like yours. 3.3 V goes straight to the base. The collector is on 12 V, and 470 Ω goes from the emitter to ground. What is the voltage at the emitter?", "", "canvas"),
            work(WORK_BJT_FOLLOWER, 1, "The transistor conducts, so from base to emitter there is 0.7 V, as across any diode that conducts.", "", "part:Q1"),
            work(WORK_BJT_FOLLOWER, 2, "So the emitter is 0.7 V under the base: 3.3 minus 0.7 is 2.6 V. It follows the base wherever that goes, which is where the name comes from.", "", "part:Q1"),
            work(WORK_BJT_FOLLOWER, 3, "The load decides only the current: 2.6 V over 470 Ω is 5.53 mA. Nearly all of it comes from the 12 V supply through the collector, and hardly any from the base.", "", "part:R1"),
            work(WORK_BJT_FOLLOWER, 3, "Switch it on. The emitter sits near 2.6 V. A follower gives no more voltage, but far more current than what drives it could.", "cover off; select Q1", "now"),
            work(WORK_BJT_FOLLOWER, 3, "Now yours: 5 V on the base, and 1 kΩ under the emitter. Type the voltage at the emitter in the box.", "practice bjt-follower", "answer"),
        ],
    },
    Tour {
        id: "solve-bjt-source",
        title: "A current that stays the same",
        gist: "A held base and an emitter resistor fix the current, whatever hangs in the collector.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_BJT_SOURCE), 3),
        start: Start::Like("bjt-source", "R1=470"),
        steps: &[
            work(WORK_BJT_SOURCE, 0, "Here is a problem like yours. 5 V holds the base. 470 Ω is under the emitter, and an LED hangs from 12 V in the collector. How much current flows through the LED?", "", "canvas"),
            work(WORK_BJT_SOURCE, 1, "Begin at the emitter, not at the LED. The emitter is 0.7 V under the base: 4.3 V.", "", "part:Q1"),
            work(WORK_BJT_SOURCE, 2, "That voltage stands across R1, and fixes the current through it: 4.3 V over 470 Ω is 9.15 mA.", "", "part:R1"),
            work(WORK_BJT_SOURCE, 3, "The emitter current comes down through the collector, all but the tiny part that enters at the base. So the LED carries 9.15 mA too.", "", "part:LED1"),
            work(WORK_BJT_SOURCE, 3, "Switch it on. The LED carries about 9 mA. Notice what was never used: the voltage of the LED, and the 12 V. The current stays the same whatever hangs in the collector.", "cover off; select LED1", "now"),
            work(WORK_BJT_SOURCE, 3, "Now yours: the same circuit, with 220 Ω under the emitter. Type the current through the LED in the box.", "practice bjt-source", "answer"),
        ],
    },
    Tour {
        id: "solve-bjt-led",
        title: "A lamp on a switch",
        gist: "A transistor switched hard on, an LED, and the resistor that sets its current.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_BJT_LED), 4),
        start: Start::Like("bjt-led", "R1=680"),
        steps: &[
            work(WORK_BJT_LED, 0, "Here is a problem like yours. 5 V drives the base through 10 kΩ. In the collector, a red LED and 680 Ω hang from 12 V. How much current flows through the LED?", "", "canvas"),
            work(WORK_BJT_LED, 1, "First the base current. 4.3 V over 10 kΩ is 430 µA.", "", "part:R2"),
            work(WORK_BJT_LED, 2, "Beta times that would be 86 mA. An LED with this resistor can never take that much, so the transistor is fully on: a closed switch, with 0.2 V across it.", "", "part:Q1"),
            work(WORK_BJT_LED, 3, "Now go down the collector side. The LED keeps 1.85 V, the switch 0.2 V. The resistor has the rest: 9.95 V.", "", "part:LED1"),
            work(WORK_BJT_LED, 4, "9.95 V over 680 Ω is 14.6 mA.", "", "part:R1"),
            work(WORK_BJT_LED, 4, "Switch it on. The LED carries about 14.8 mA. Change the base resistor a little, and nothing happens: a switch that is fully on stays fully on.", "cover off; select LED1", "now"),
            work(WORK_BJT_LED, 4, "Now yours: the same circuit, with 470 Ω for R1. Type the current through the LED in the box.", "practice bjt-led", "answer"),
        ],
    },
    Tour {
        id: "solve-mos-switch",
        title: "A MOSFET as a switch",
        gist: "Switched on, a MOSFET is as good as a piece of wire.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_MOS_SWITCH), 3),
        start: Start::Like("mos-switch", "R1=47"),
        steps: &[
            work(WORK_MOS_SWITCH, 0, "Here is a problem like yours. 5 V on the gate switches a MOSFET on. Its load is 47 Ω, on a 12 V supply. Fully on, the MOSFET itself is only 0.025 Ω. How much current flows through the load?", "", "canvas"),
            work(WORK_MOS_SWITCH, 1, "A MOSFET that is on is a very small resistance, in series with the load. Add the two: 47 Ω, and 0.025 Ω. It hardly matters.", "", "part:Q1"),
            work(WORK_MOS_SWITCH, 2, "It is as good as a piece of wire. So the current is 12 V over 47 Ω: 255 mA.", "", "part:R1"),
            work(WORK_MOS_SWITCH, 3, "And nothing flows into the gate. That is the difference from a transistor: a MOSFET is switched by voltage alone.", "", "part:Q1"),
            work(WORK_MOS_SWITCH, 3, "Switch it on. 255 mA through the load, and the MOSFET stays cold.", "cover off; select R1", "now"),
            work(WORK_MOS_SWITCH, 3, "Now yours, with a load of 100 Ω. Type the current through R1 in the box, and press Check.", "practice mos-switch", "answer"),
        ],
    },
    Tour {
        id: "solve-mos-heat",
        title: "How hot is the load?",
        gist: "Where the power goes when a MOSFET switches a heater: nearly all to the heater.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_MOS_HEAT), 3),
        start: Start::Like("mos-heat", "R1=47"),
        steps: &[
            work(WORK_MOS_HEAT, 0, "Here is a problem like yours. A MOSFET, fully on at 0.025 Ω, switches a 47 Ω heater on 12 V. How much power does the heater turn into heat?", "", "canvas"),
            work(WORK_MOS_HEAT, 1, "The MOSFET and the heater are in series. 12 V over 47.025 Ω is 255 mA. The MOSFET hardly counts.", "", "part:R1"),
            work(WORK_MOS_HEAT, 2, "See what the MOSFET itself wastes: the current squared, times its resistance. 255 mA squared, times 0.025 Ω, is 1.6 mW. It stays cold.", "", "part:Q1"),
            work(WORK_MOS_HEAT, 3, "The heater gets the same current through 47 Ω. 255 mA squared, times 47, is 3.06 W. Nearly all the power goes where it is wanted.", "", "part:R1"),
            work(WORK_MOS_HEAT, 3, "Switch it on. The heater turns 3.06 W into heat, and the MOSFET almost nothing. That is why a MOSFET is the switch for heavy loads.", "cover off; select R1", "now"),
            work(WORK_MOS_HEAT, 3, "Now yours: a heater of 24 Ω. Type the power of R1 in the box.", "practice mos-heat", "answer"),
        ],
    },
    Tour {
        id: "solve-mos-off",
        title: "A MOSFET that is off",
        gist: "No gate voltage, no current: the whole supply stands at the drain.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_MOS_OFF), 3),
        start: Start::Like("mos-off", "BT1=9"),
        steps: &[
            work(WORK_MOS_OFF, 0, "Here is a problem like yours. Nothing drives the gate of this MOSFET: a 10 kΩ resistor holds it at ground. A load hangs from 9 V in its drain. What is the voltage at the drain?", "", "canvas"),
            work(WORK_MOS_OFF, 1, "A MOSFET conducts only when its gate is some volts above its source. Here the gate is at 0 V. It is off: an open switch.", "", "part:R2"),
            work(WORK_MOS_OFF, 2, "No current flows, so the load drops nothing. Zero amps times 100 Ω is 0 V.", "", "part:R1"),
            work(WORK_MOS_OFF, 3, "So the drain is at the full supply: 9 V. It is the same as with a capacitor that is full, or a diode put in backwards: where no current flows, the whole voltage stands across the gap.", "", "part:Q1"),
            work(WORK_MOS_OFF, 3, "Switch it on. The drain is at 9 V, and nothing flows. Without R2 the gate would float, and the MOSFET could switch on by itself from the charge of a finger.", "cover off; select Q1", "now"),
            work(WORK_MOS_OFF, 3, "Now yours: the same circuit on 12 V. Type the voltage at the drain in the box.", "practice mos-off", "answer"),
        ],
    },
    Tour {
        id: "solve-opamp-inverting",
        title: "An inverting amplifier",
        gist: "The gain is the feedback resistor over the input resistor, with a minus.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_OPAMP_INVERTING), 3),
        start: Start::Like("opamp-inverting", "R2=4700; BT3=1"),
        steps: &[
            work(WORK_OPAMP_INVERTING, 0, "Here is a problem like yours. 1 V goes into an inverting amplifier through R1, which is 1 kΩ. The feedback resistor R2 is 4.7 kΩ. What is the voltage at the output?", "", "canvas"),
            work(WORK_OPAMP_INVERTING, 1, "In an inverting amplifier, the gain is set by the two resistors alone: the feedback resistor, over the input resistor, with a minus sign.", "", "part:U1"),
            work(WORK_OPAMP_INVERTING, 2, "Here that is 4.7 kΩ over 1 kΩ: a gain of minus 4.7.", "", "part:R2"),
            work(WORK_OPAMP_INVERTING, 3, "The output is the gain times the input: minus 4.7, times 1 V, is minus 4.7 V. The minus means the signal is turned upside down.", "", "part:U1"),
            work(WORK_OPAMP_INVERTING, 3, "Switch it on. The output sits at minus 4.7 V.", "cover off; select U1", "now"),
            work(WORK_OPAMP_INVERTING, 3, "Now yours: 0.5 V in, and 10 kΩ of feedback. Mind the sign when you type the output voltage in the box.", "practice opamp-inverting", "answer"),
        ],
    },
    Tour {
        id: "solve-opamp-noninverting",
        title: "A non-inverting amplifier",
        gist: "The gain is one, plus the feedback resistor over the other one.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_OPAMP_NONINVERTING), 3),
        start: Start::Like("opamp-noninverting", "R2=10000; BT3=0.5"),
        steps: &[
            work(WORK_OPAMP_NONINVERTING, 0, "Here is a problem like yours. 0.5 V goes straight to the plus input. R1, 1 kΩ, goes to ground, and R2, 10 kΩ, comes back from the output. What is the voltage at the output?", "", "canvas"),
            work(WORK_OPAMP_NONINVERTING, 1, "In a non-inverting amplifier, the gain is one, plus the feedback resistor over the other one.", "", "part:U1"),
            work(WORK_OPAMP_NONINVERTING, 2, "Here: 1, plus 10 kΩ over 1 kΩ. A gain of 11.", "", "part:R2"),
            work(WORK_OPAMP_NONINVERTING, 3, "The output is the gain times the input: 11 times 0.5 V is 5.5 V. No minus sign this time: the signal stays the right way up.", "", "part:U1"),
            work(WORK_OPAMP_NONINVERTING, 3, "Switch it on. The output sits at 5.5 V.", "cover off; select U1", "now"),
            work(WORK_OPAMP_NONINVERTING, 3, "Now yours: 0.4 V in, and 4.7 kΩ of feedback. Type the output voltage in the box, and press Check.", "practice opamp-noninverting", "answer"),
        ],
    },
    Tour {
        id: "solve-opamp-follower",
        title: "A buffer",
        gist: "An op-amp that copies a voltage, and gives the current the divider cannot.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_OPAMP_FOLLOWER), 3),
        start: Start::Like("opamp-follower", "BT3=5; R1=10000"),
        steps: &[
            work(WORK_OPAMP_FOLLOWER, 0, "Here is a problem like yours. Two resistors of 10 kΩ divide 5 V, and their middle goes to the plus input of an op-amp. Its output is joined straight back to its minus input. What is the voltage at the output?", "", "canvas"),
            work(WORK_OPAMP_FOLLOWER, 1, "No current flows into the input of an op-amp. So the divider is not loaded, whatever hangs on the output. Its middle is at half of 5 V: 2.5 V.", "", "part:R2"),
            work(WORK_OPAMP_FOLLOWER, 2, "The op-amp moves its output until its two inputs are equal. Here the minus input is the output itself. So the output simply copies the plus input: a gain of 1.", "", "part:U1"),
            work(WORK_OPAMP_FOLLOWER, 3, "The output is at 2.5 V. And it stays there with a load on it, because the current of the load comes from the supply of the op-amp, not from the divider.", "", "part:U1"),
            work(WORK_OPAMP_FOLLOWER, 3, "Switch it on. The output sits at 2.5 V, with a 10 kΩ load on it. On the divider itself, that load would have pulled it down to 1.67 V.", "cover off; select U1", "now"),
            work(WORK_OPAMP_FOLLOWER, 3, "Now yours: 9 V, with 22 kΩ over 10 kΩ. Type the voltage at the output in the box.", "practice opamp-follower", "answer"),
        ],
    },
    Tour {
        id: "solve-opamp-summing",
        title: "Adding two voltages",
        gist: "Each input sends its own current to one point: the op-amp adds them up.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_OPAMP_SUMMING), 3),
        start: Start::Like("opamp-summing", "R2=10000; BT4=2"),
        steps: &[
            work(WORK_OPAMP_SUMMING, 0, "Here is a problem like yours. 1 V and 2 V each come in through 10 kΩ to the minus input of an op-amp, and the feedback resistor is 10 kΩ too. What is the voltage at the output?", "", "canvas"),
            work(WORK_OPAMP_SUMMING, 1, "The op-amp holds its minus input at 0 V, since its plus input is grounded. So each input sends its own current into that point: its voltage, over its resistor. Both currents leave through the feedback resistor.", "", "part:U1"),
            work(WORK_OPAMP_SUMMING, 2, "Put the numbers in. 1 V over 10 kΩ, plus 2 V over 10 kΩ, times 10 kΩ.", "", "part:R3"),
            work(WORK_OPAMP_SUMMING, 3, "With all three resistors the same, that is simply 1 plus 2, upside down: minus 3 V. The circuit adds.", "", ""),
            work(WORK_OPAMP_SUMMING, 3, "Switch it on. The output sits at minus 3 V. An audio mixer is this circuit, with a knob in place of every input resistor.", "cover off; select U1", "now"),
            work(WORK_OPAMP_SUMMING, 3, "Now yours: 1 V through 10 kΩ, and 0.5 V through 4.7 kΩ. The second input counts for more, because its resistor is smaller. Type the output voltage in the box, with its sign.", "practice opamp-summing", "answer"),
        ],
    },
    Tour {
        id: "solve-opamp-difference",
        title: "The difference of two voltages",
        gist: "Four resistors, and only what differs between the two inputs comes out.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_OPAMP_DIFFERENCE), 3),
        start: Start::Like("opamp-difference", "R2=10000; R4=10000; BT4=3"),
        steps: &[
            work(WORK_OPAMP_DIFFERENCE, 0, "Here is a problem like yours. 1 V goes to the minus input through 10 kΩ, and 3 V to the plus input through 10 kΩ. The two other resistors are 10 kΩ as well. What is the voltage at the output?", "", "canvas"),
            work(WORK_OPAMP_DIFFERENCE, 1, "With the two pairs of resistors the same, this circuit amplifies only the difference of its two inputs: the plus one, less the minus one, times R2 over R1.", "", "part:U1"),
            work(WORK_OPAMP_DIFFERENCE, 2, "The difference is 3 minus 1: 2 V. And R2 over R1 is 1.", "", "part:R2"),
            work(WORK_OPAMP_DIFFERENCE, 3, "So the output is 2 V. What the two inputs have in common, the first volt of each, has vanished.", "", ""),
            work(WORK_OPAMP_DIFFERENCE, 3, "Switch it on. The output sits at 2 V. This is how a small signal is picked out between two wires that both carry the same hum.", "cover off; select U1", "now"),
            work(WORK_OPAMP_DIFFERENCE, 3, "Now yours: 1 V and 1.5 V, with 22 kΩ for R2 and R4. Type the output voltage in the box.", "practice opamp-difference", "answer"),
        ],
    },
    Tour {
        id: "solve-opamp-design",
        title: "Set the gain",
        gist: "Choosing the feedback resistor for the output you want.",
        course: Course::Practice,
        cover: (Figure::Sheet(WORK_OPAMP_DESIGN), 3),
        start: Start::Like("opamp-design", "BT3=1"),
        steps: &[
            work(WORK_OPAMP_DESIGN, 0, "Here is a problem like yours. 1 V goes into an inverting amplifier through 1 kΩ, and the output should be minus 4.7 V. Which feedback resistor does that?", "", "canvas"),
            work(WORK_OPAMP_DESIGN, 1, "The gain wanted is the output over the input: minus 4.7 V over 1 V is minus 4.7.", "", "part:U1"),
            work(WORK_OPAMP_DESIGN, 2, "In an inverting amplifier the gain is the feedback resistor over the input resistor, with a minus. So R2 must be 4.7 times R1: 4.7 kΩ. That value is sold.", "", "part:R2"),
            work(WORK_OPAMP_DESIGN, 3, "Check it: minus 4.7, times 1 V, is minus 4.7 V.", "", ""),
            work(WORK_OPAMP_DESIGN, 3, "So set R2 to 4.7 kΩ, and read the output.", "set R2=4700; select U1", "now"),
            work(WORK_OPAMP_DESIGN, 3, "Now yours: 0.5 V in, and minus 3.3 V wanted. The resistor you work out is not sold, so take the nearest. Select R2, and change its value.", "practice opamp-design", "panel"),
        ],
    },
];
