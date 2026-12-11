//! Applications: real things to design, a stage at a time, with the chapters of the three
//! books each stage puts to use.
//!
//! "Application topics, where we solve a real world engineering problem while learning all
//! concepts and solving methods along the way." An application is a thing to make and the
//! brief an engineer would be given for it. It is solved in stages. A stage has the idea it
//! rests on, the way it is solved, the sums with the numbers of this application, the
//! sections of the books where the same is taught, and what there is in Kislap to do it
//! with: a lesson to watch, a circuit to open, a problem to solve, an exercise of the radio
//! bench.
//!
//! The books are Boylestad and Nashelsky, *Electronic Devices and Circuit Theory* (11th
//! edition); Frenzel, *Principles of Electronic Communication Systems* (4th); and Tomasi,
//! *Electronic Communications Systems* (5th). Every chapter and section of them is listed
//! in `docs/books/07-book-topics.md`, which is read into the application as it is built.
//! Only the titles of their chapters and sections are taken from the books. The
//! applications, their numbers and their words were written for Kislap.

use crate::app::App;
use crate::doc::PartKind;
use crate::icons::{self, Icon};
use crate::mascot;
use crate::mathfmt;
use crate::scroll;
use crate::shell::Leaving;
use crate::symbols::{self, PartStyle};
use crate::theme;
use egui::{Align2, Color32, Id, Order, Pos2, Rect, RichText, Sense, Stroke, Ui};
use std::sync::OnceLock;

/// The three books.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Book {
    Boylestad,
    Frenzel,
    Tomasi,
}

impl Book {
    pub const ALL: [Book; 3] = [Book::Boylestad, Book::Frenzel, Book::Tomasi];

    /// The name it is called by.
    pub fn name(self) -> &'static str {
        match self {
            Book::Boylestad => "Boylestad",
            Book::Frenzel => "Frenzel",
            Book::Tomasi => "Tomasi",
        }
    }

    /// Its title, and its edition.
    pub fn title(self) -> &'static str {
        match self {
            Book::Boylestad => "Electronic Devices and Circuit Theory, 11th edition",
            Book::Frenzel => "Principles of Electronic Communication Systems, 4th edition",
            Book::Tomasi => "Electronic Communications Systems, 5th edition",
        }
    }

    /// The colour it is marked with wherever it is named.
    pub fn color(self) -> Color32 {
        match self {
            Book::Boylestad => Color32::from_rgb(96, 165, 250),
            Book::Frenzel => Color32::from_rgb(52, 211, 153),
            Book::Tomasi => Color32::from_rgb(244, 114, 182),
        }
    }
}

/// What stands for an application on its card.
#[derive(Clone, Copy)]
pub enum Hero {
    Part(fn() -> PartKind),
    Sign(Icon),
}

/// A thing to make, and the stages it is made in.
pub struct Application {
    pub id: &'static str,
    pub title: &'static str,
    /// What is asked for, as an engineer is asked.
    pub brief: &'static str,
    pub hero: Hero,
    pub stages: &'static [Stage],
}

/// One stage of an application.
pub struct Stage {
    pub title: &'static str,
    /// The idea it rests on.
    pub idea: &'static str,
    /// How it is solved.
    pub method: &'static str,
    /// The sums, with the numbers of this application: `{above|below}` is a fraction, `V_Z`
    /// a letter with a small one after it.
    pub sums: &'static [&'static str],
    /// The sections of the books that teach it, by book and number.
    pub books: &'static [(Book, &'static str)],
    /// What there is in Kislap to do it with.
    pub lesson: Option<&'static str>,
    pub example: Option<&'static str>,
    pub practice: Option<&'static str>,
    pub radio: Option<&'static str>,
    /// What Kislap has nothing for yet, said honestly.
    pub lacks: Option<&'static str>,
}

const fn stage(
    title: &'static str,
    idea: &'static str,
    method: &'static str,
    sums: &'static [&'static str],
    books: &'static [(Book, &'static str)],
) -> Stage {
    Stage {
        title,
        idea,
        method,
        sums,
        books,
        lesson: None,
        example: None,
        practice: None,
        radio: None,
        lacks: None,
    }
}

impl Stage {
    const fn watch(mut self, lesson: &'static str) -> Self {
        self.lesson = Some(lesson);
        self
    }

    const fn open(mut self, example: &'static str) -> Self {
        self.example = Some(example);
        self
    }

    const fn solve(mut self, practice: &'static str) -> Self {
        self.practice = Some(practice);
        self
    }

    const fn bench(mut self, exercise: &'static str) -> Self {
        self.radio = Some(exercise);
        self
    }

    const fn lacking(mut self, what: &'static str) -> Self {
        self.lacks = Some(what);
        self
    }
}

use Book::{Boylestad as B, Frenzel as F, Tomasi as T};

pub const APPLICATIONS: &[Application] = &[
    Application {
        id: "supply",
        title: "A 5 V supply from the wall",
        brief: "A sensor board needs a steady 5 V at 50 mA. You have a small transformer that gives 10 V at its peak, at the 60 Hz of the mains. Turn that AC into DC: let it through one way only, smooth it, and hold it at 5 V.",
        hero: Hero::Part(|| PartKind::diode("1N4007")),
        stages: &[
            stage(
                "One way only: the rectifier",
                "A diode lets current through in one direction and keeps about 0.7 V for itself. Put in the way of AC, it passes the half of every wave that goes its way and stops the other half. What comes out never changes direction: it is DC already, though in bumps.",
                "The peak of what comes out is the peak that went in, less the diode's 0.7 V. The average of a half wave is its peak over π.",
                &["V_peak = 10 V − 0.7 V = 9.3 V", "V_average = {9.3 V|π} = 2.96 V"],
                &[(B, "1.6"), (B, "2.6")],
            )
            .watch("d-uses")
            .open("rectifier")
            .solve("diode-series"),
            stage(
                "Fill the gaps: the capacitor",
                "A capacitor after the diode is a tank. It fills at every peak and feeds the load while the diode is shut. The voltage no longer falls to nothing between the bumps: it sags a little and is topped up again. That sag is the ripple.",
                "Between two peaks the load takes its current out of the capacitor. The ripple, from top to bottom, is that current over the frequency of the peaks times the capacitance.",
                &[
                    "I = {9.3 V|1 kΩ} = 9.3 mA",
                    "V_ripple = {I|f × C} = {9.3 mA|60 Hz × 100 µF} = 1.55 V",
                    "for 0.5 V: C = {9.3 mA|60 Hz × 0.5 V} = 310 µF, so 330 µF",
                ],
                &[(B, "15.2"), (B, "15.3"), (B, "B.2")],
            )
            .watch("c-uses")
            .open("rectifier"),
            stage(
                "Both halves: the bridge",
                "Four diodes in a bridge turn the lower half of the wave over instead of throwing it away. The peaks now come twice as often, so the capacitor has half as long to sag, and the ripple is half. The price is a second diode in the way.",
                "Two diodes conduct at a time, so the peak is less by two diode voltages. The peaks come at twice the frequency of the mains.",
                &["V_peak = 10 V − 2 × 0.7 V = 8.6 V", "V_ripple = {I|2 × f × C}: half as much"],
                &[(B, "2.7")],
            )
            .watch("d-uses")
            .open("supply"),
            stage(
                "Hold it at 5 V: the zener",
                "A zener diode, put in backwards, lets nothing through until its voltage is reached, and then holds that voltage whatever the current. A resistor before it takes up the difference. The load, across the zener, sees 5.1 V while the input wanders.",
                "The resistor must pass the current of the load and a little more for the zener, at the lowest the input gets. Then check the heat in both at the highest.",
                &[
                    "R = {8.1 V − 5.1 V|50 mA + 10 mA} = 50 Ω, so 47 Ω",
                    "P_R = {(8.6 V − 5.1 V)^2|47 Ω} = 0.26 W: a half-watt resistor",
                    "no load: P_Z = 74 mA × 5.1 V = 0.38 W: a 1 W zener",
                ],
                &[(B, "1.15"), (B, "2.11"), (B, "15.5")],
            )
            .watch("zener")
            .solve("diode-zener"),
            stage(
                "Or one chip: the regulator",
                "A regulator chip with three legs does what the zener and its resistor do, and far better: it measures its own output and corrects it. It needs the input to stay about 2 V above the output, and it turns the difference into heat.",
                "The lowest point of the ripple must stay above the output plus what the chip needs. Its heat is the voltage it drops times the current.",
                &["V_in ≥ 5 V + 2 V = 7 V, at the bottom of the ripple", "P = (8.6 V − 5 V) × 50 mA = 0.18 W"],
                &[(B, "15.6")],
            )
            .watch("supply-kinds")
            .open("regulator"),
        ],
    },
    Application {
        id: "mic-amp",
        title: "A microphone amplifier",
        brief: "A microphone gives a few thousandths of a volt. Make its signal ten times larger with one 2N3904 transistor on a 9 V battery, without bending its shape.",
        hero: Hero::Part(|| PartKind::npn("2N3904")),
        stages: &[
            stage(
                "Set the working point",
                "A transistor can only follow a signal up and down if it rests in the middle: partly on, with room both ways. Where it rests with no signal is its working point. Two resistors set the base voltage, and the emitter resistor turns that into a current.",
                "The divider sets the base. The emitter is 0.7 V below it. That voltage across the emitter resistor is the current, and the collector resistor drops the rest.",
                &[
                    "V_B = 9 V × {10 kΩ|47 kΩ + 10 kΩ} = 1.58 V",
                    "I_C ≈ {1.58 V − 0.7 V|1 kΩ} = 0.88 mA",
                    "V_C = 9 V − 0.88 mA × 4.7 kΩ = 4.9 V",
                ],
                &[(B, "4.2"), (B, "4.5")],
            )
            .watch("q-amp")
            .solve("bjt-divider"),
            stage(
                "Why a divider, and not one resistor",
                "One resistor from the supply to the base also sets a current, but that current is multiplied by the gain of the transistor, which differs from one transistor to the next by three times and more. The divider sets a voltage instead, and the gain hardly matters.",
                "With fixed bias the collector current is the gain times the base current. Try it for a gain of 100 and of 300.",
                &["I_C = β × {9 V − 0.7 V|R_B}", "β from 100 to 300: three times the current"],
                &[(B, "4.3"), (B, "4.18")],
            )
            .watch("q-kinds")
            .solve("bjt-fixed"),
            stage(
                "How much it amplifies",
                "To a small signal the emitter looks like a small resistance, 26 mV over the current. The gain is the collector resistor over everything in the emitter's way. A capacitor across part of the emitter resistor takes that part out of the way for the signal only.",
                "Work out the small resistance of the emitter. Then choose how much of the emitter resistor is left in the signal's way.",
                &[
                    "r_e = {26 mV|0.88 mA} = 29.6 Ω",
                    "nothing bypassed: A_v = −{4.7 kΩ|29.6 Ω + 1 kΩ} = −4.6",
                    "390 Ω left in: A_v = −{4.7 kΩ|29.6 Ω + 390 Ω} = −11",
                ],
                &[(B, "5.4"), (B, "5.6"), (B, "5.7")],
            )
            .watch("q-amp"),
            stage(
                "In and out: the capacitors",
                "The microphone and whatever comes after must not disturb the working point, so each is joined through a capacitor: it lets the signal pass and stops the DC. With the resistance it works into, it sets the lowest note that gets through.",
                "Find what the input sees: the two bias resistors and the transistor side by side. Then size the capacitor for the lowest frequency wanted.",
                &[
                    "Z_in = 47 kΩ ∥ 10 kΩ ∥ (200 × 420 Ω) = 7.5 kΩ",
                    "C = {1|2π × 100 Hz × 7.5 kΩ} = 0.21 µF, so 1 µF",
                ],
                &[(B, "5.12"), (B, "9.7")],
            )
            .watch("c-uses")
            .lacking("There is no example of this amplifier yet: build it from the parts list, with the generator as the microphone."),
        ],
    },
    Application {
        id: "street-light",
        title: "A light that comes on at dusk",
        brief: "Switch a lamp on by itself when it gets dark and off again in the morning, from a 9 V supply, with nothing to adjust but one resistor.",
        hero: Hero::Part(|| PartKind::Sensor { sense: crate::doc::Sense::Light, level: 300.0 }),
        stages: &[
            stage(
                "A resistor that light opens",
                "A light-dependent resistor is a track of a material that conducts better the more light falls on it: hundreds of kilohms in the dark, under a thousand ohms in a bright room. It is the simplest light sensor there is.",
                "Read its resistance at the light where the lamp should come on. Dusk is about 20 lux.",
                &["300 lux, a bright room: 925 Ω", "20 lux, dusk: 6 kΩ"],
                &[(B, "16.6")],
            )
            .watch("sensors")
            .open("night"),
            stage(
                "From resistance to voltage",
                "A circuit decides on a voltage, not on a resistance. Put the sensor in the lower half of a divider, and the voltage between the two follows the light: low when it is bright, rising as it gets dark.",
                "The voltage is the supply times the lower resistance over both.",
                &["bright: 9 V × {925 Ω|33 kΩ + 925 Ω} = 0.25 V", "dusk: rising towards 0.7 V"],
                &[(B, "4.5")],
            )
            .watch("divider")
            .solve("ohm-divider"),
            stage(
                "The transistor decides",
                "A transistor is off until its base is about 0.65 V above its emitter, and then it conducts. Joined to the divider, it is the part that says dark or not dark. Used as a switch it is driven hard, with several times the base current it needs.",
                "Give the base a fiftieth of the current of the lamp. The resistor above the sensor must supply it.",
                &["I_B = {12 mA|50} = 0.24 mA", "R_1 = {9 V − 0.7 V|0.25 mA} = 33 kΩ"],
                &[(B, "4.16")],
            )
            .watch("q-switch")
            .solve("bjt-switch"),
            stage(
                "The lamp and its resistor",
                "A white LED keeps about 3 V for itself, and the switched-on transistor 0.2 V. The resistor has what is left of the supply, and sets the current.",
                "The resistor is the voltage left for it over the current wanted. Then take the next size that is sold.",
                &["R = {9 V − 3.0 V − 0.2 V|15 mA} = 387 Ω, so 470 Ω", "I = {5.8 V|470 Ω} = 12 mA"],
                &[(B, "1.16")],
            )
            .watch("night-light")
            .solve("diode-led"),
            stage(
                "The same, decided by a program",
                "A microcontroller can read the divider as a number and decide in software. Then the threshold is a number in a program, the light can fade in, and it can wait a minute before it believes the dark.",
                "The converter turns 0 to 5 V into 0 to 1023. Work out the number at which to switch.",
                &["reading = {V|5 V} × 1023", "0.7 V reads as 143"],
                &[(F, "7-3")],
            )
            .watch("night-code")
            .open("dusk"),
        ],
    },
    Application {
        id: "thermostat",
        title: "A fan that starts at 40 °C",
        brief: "Switch a small fan on when the air gets warmer than 40 °C, and off when it has cooled, with a 10 kΩ thermistor and an op-amp on a 5 V supply.",
        hero: Hero::Part(|| PartKind::Sensor { sense: crate::doc::Sense::Heat, level: 25.0 }),
        stages: &[
            stage(
                "Temperature into resistance",
                "A thermistor of the usual kind loses resistance as it warms, steeply: about 4 % for every degree near room temperature. It is 10 kΩ at 25 °C.",
                "Its resistance follows an exponential in one over the temperature, counted in kelvin, with a constant B from its datasheet.",
                &["R = R_25 × e^x, x = B × ({1|T} − {1|298 K})", "at 40 °C: R = 10 kΩ × 0.53 = 5.3 kΩ"],
                &[(B, "16.9")],
            )
            .watch("sensors")
            .open("thermo"),
            stage(
                "Resistance into voltage",
                "Under a fixed resistor of 10 kΩ, the thermistor makes a divider whose voltage falls as it warms. At 25 °C both are equal and the voltage is half the supply.",
                "The supply times the thermistor over both.",
                &["25 °C: 5 V × {10 kΩ|20 kΩ} = 2.5 V", "40 °C: 5 V × {5.3 kΩ|15.3 kΩ} = 1.73 V"],
                &[(B, "4.5")],
            )
            .watch("thermometer")
            .open("thermo"),
            stage(
                "The op-amp compares",
                "An op-amp with no feedback is a comparator: its output goes to one rail when its plus input is the higher, and to the other when its minus input is. Give one input the sensor and the other a fixed 1.73 V, and the output says warmer or cooler than 40 °C.",
                "Make the fixed voltage with a second divider. The sensor goes to the minus input, so that the output rises when the sensor's voltage falls.",
                &["V_ref = 5 V × {5.3 kΩ|10 kΩ + 5.3 kΩ} = 1.73 V"],
                &[(B, "10.4"), (B, "13.2")],
            )
            .watch("opamp-circuits")
            .open("ir"),
            stage(
                "Not to chatter: a little feedback",
                "Right at 40 °C the smallest noise would switch the fan on and off many times a second. A large resistor from the output back to the plus input moves the threshold a little each time the output changes, so that it has to come back by more than the noise.",
                "The step is the swing of the output, divided between the feedback resistor and what the reference divider looks like from its middle.",
                &[
                    "R_ref = 10 kΩ ∥ 5.3 kΩ = 3.5 kΩ",
                    "step = 5 V × {3.5 kΩ|1 MΩ + 3.5 kΩ} = 17 mV",
                    "17 mV is about a third of a degree",
                ],
                &[(B, "13.2"), (B, "14.1")],
            )
            .watch("design-alarm")
            .open("threshold")
            .lacking("The circuit decides on light. For heat, put a thermistor where its light sensor is."),
            stage(
                "Drive the fan",
                "An op-amp gives a few milliamps and a fan takes a hundred and more, so the op-amp switches a MOSFET, and the MOSFET switches the fan. A fan is a coil: when it is switched off its current has to go somewhere, and a diode across it gives it the way.",
                "A MOSFET for logic levels is fully on at 5 V. Its heat is the current squared times its on resistance.",
                &["P = I^2 × R_on = (0.15 A)^2 × 0.025 Ω = 0.6 mW"],
                &[(B, "6.8"), (B, "2.13")],
            )
            .watch("fet-kinds")
            .solve("mos-switch"),
        ],
    },
    Application {
        id: "alarm",
        title: "An alarm that sounds a note",
        brief: "Make a buzzer sound a clear note of about 1 kHz from a 9 V battery, with two transistors and no chip. Then find how to change the note.",
        hero: Hero::Part(|| PartKind::Buzzer { active: false, smd: false }),
        stages: &[
            stage(
                "Two switches that take turns",
                "Two transistor switches, each joined to the base of the other through a capacitor, cannot both stay on. One switches the other off for as long as its capacitor takes to charge through a resistor, and then they change places, for ever.",
                "Each half lasts 0.69 times its resistor times its capacitor.",
                &["t = 0.69 × R × C"],
                &[(B, "4.16"), (B, "14.5")],
            )
            .watch("tone")
            .open("blinker"),
            stage(
                "Set the note",
                "A whole wave is two halves. Slow, with large capacitors, the circuit blinks two lights. A thousand times faster, with small ones, it makes a note.",
                "The frequency is one over both halves together.",
                &["t = 0.69 × 10 kΩ × 68 nF = 0.47 ms", "f = {1|2 × 0.47 ms} = 1.06 kHz"],
                &[(B, "14.5")],
            )
            .watch("tone")
            .open("tone"),
            stage(
                "Choose the buzzer, and protect it",
                "A passive buzzer is a small speaker: it sounds at whatever it is driven with, which is what this circuit needs. Its coil is only 42 Ω, so a resistor in series keeps the current near the 30 mA it is made for.",
                "The current is what is left of the supply over the coil and the resistor together.",
                &["I = {9 V − 0.2 V|42 Ω + 220 Ω} = 34 mA"],
                &[(B, "4.19")],
            )
            .watch("buzzer-pick")
            .open("tone"),
            stage(
                "The same from one chip: the 555",
                "A timer chip holds the two switches, and three parts round it set the note. It is what most alarms are made with.",
                "Its frequency is 1.44 over the capacitor times one resistor plus twice the other.",
                &["f = {1.44|(R_A + 2 R_B) × C}", "f = {1.44|(1 kΩ + 13.6 kΩ) × 100 nF} = 986 Hz"],
                &[(B, "13.4")],
            )
            .watch("buzzer-kinds")
            .open("timer"),
            stage(
                "Or from a program",
                "A microcontroller makes the note with one line: it switches a pin on and off a thousand times a second. The pin cannot drive the coil itself, so a transistor does.",
                "The base resistor is what is left of the pin's 5 V over the base current.",
                &["R_B = {5 V − 0.7 V|5.7 mA} = 754 Ω, so 680 Ω"],
                &[(B, "4.16")],
            )
            .watch("buzzer-pick")
            .open("bell"),
        ],
    },
    Application {
        id: "motor",
        title: "Switch a motor from a pin",
        brief: "A pin of a microcontroller gives 5 V and 20 mA at most. Switch a 12 V motor that takes half an ampere, and then set its speed.",
        hero: Hero::Part(|| PartKind::nmos("IRLZ44N")),
        stages: &[
            stage(
                "Why not straight from the pin",
                "Every part has limits, and a pin's are small: 5 V, and some 20 mA. The motor wants more than twice the voltage and twenty-five times the current. Something has to stand between them that the pin can command.",
                "Compare what is wanted with what the pin may give.",
                &["wanted: 12 V × 0.5 A = 6 W", "a pin: 5 V × 20 mA = 0.1 W"],
                &[(B, "3.7")],
            )
            .watch("pins"),
            stage(
                "A transistor switch, and what it costs",
                "A bipolar transistor switches the half ampere, but it has to be given a tenth of that into its base to be fully on. That is 50 mA: more than the pin can give. Two transistors, one driving the other, would do it.",
                "For a switch, take the collector current over ten for the base current.",
                &["I_B = {0.5 A|10} = 50 mA: too much for a pin"],
                &[(B, "4.16"), (B, "5.17")],
            )
            .watch("q-switch")
            .solve("bjt-switch"),
            stage(
                "The MOSFET: a switch that asks for nothing",
                "A MOSFET is switched by a voltage on its gate and takes no current to stay on. One made for logic levels is fully on at 5 V and is then a resistance of a few hundredths of an ohm.",
                "Its voltage and its heat follow from that small resistance.",
                &["V_DS = 0.5 A × 0.025 Ω = 12.5 mV", "P = (0.5 A)^2 × 0.025 Ω = 6 mW"],
                &[(B, "6.8"), (B, "7.8")],
            )
            .watch("fet-kinds")
            .solve("mos-switch"),
            stage(
                "Protect it: the diode across the motor",
                "A motor is a coil, and the current in a coil cannot stop at once. Switched off, it drives its voltage up until something gives way. A diode across the motor, backwards to the supply, lets that current run out harmlessly.",
                "The diode must stand the supply voltage backwards and the motor's current forwards.",
                &["a 1N4007: 1000 V backwards, 1 A forwards"],
                &[(B, "2.13")],
            )
            .watch("d-uses"),
            stage(
                "Its speed: switching fast",
                "Switched on and off many times a second, the motor sees the average: on for half the time, it runs as if on half the voltage. That is pulse-width modulation, and one line of a program does it.",
                "The average is the supply times the share of the time it is on.",
                &["V_average = 12 V × {64|255} = 3 V", "analogWrite(pin, 64)"],
                &[(F, "7-4")],
            )
            .watch("pwm-adc")
            .open("knob"),
        ],
    },
    Application {
        id: "lora-reach",
        title: "How far will my LoRa link reach?",
        brief: "Two LoRa modules send at 915 MHz with 14 dBm into small antennas. Will one hear the other across two kilometres of open field, and with how much to spare?",
        hero: Hero::Sign(Icon::Antenna),
        stages: &[
            stage(
                "Count in decibels",
                "The power that is sent and the power that arrives are millions of times apart. Decibels turn those ratios into numbers that are added and taken away. A power measured against one milliwatt is written dBm.",
                "Ten times the power is 10 dB more. Twice is 3 dB more.",
                &["14 dBm = 10 dBm + 3 dB + 1 dB", "= 10 mW × 2 × 1.26 = 25 mW"],
                &[(F, "2-1"), (T, "1-2")],
            )
            .watch("db"),
            stage(
                "What space takes",
                "A wave spreads as it travels, like the skin of a balloon that is blown up: the same power over an ever larger sphere. That thinning out is the loss of the path, and it grows with the distance and with the frequency.",
                "With the frequency in megahertz and the distance in kilometres:",
                &["loss = 32.4 + 20 log f + 20 log d", "= 32.4 + 59.2 + 6.0 = 97.6 dB"],
                &[(T, "14-6"), (T, "14-11"), (F, "14-3")],
            )
            .watch("linkbudget"),
            stage(
                "Add it all up",
                "A link budget is a sum: what is sent, plus what the two antennas gain, less what the path loses. What is left is what arrives at the receiver.",
                "Everything in decibels, added in order.",
                &["14 dBm + 2 dBi + 2 dBi − 97.6 dB = −79.6 dBm"],
                &[(T, "24-12"), (F, "14-1")],
            )
            .watch("linkbudget")
            .bench("lora"),
            stage(
                "How faint it may be",
                "A receiver hears a signal only if it stands clear of the noise. Noise grows with the band the receiver listens to. LoRa spreads each bit over many chirps and so digs signals out from below the noise: 7.5 dB below it at spreading factor 7.",
                "The noise of a band, with what the receiver adds; then how far under it LoRa can still hear.",
                &[
                    "noise = −174 dBm + 10 log 125 000 + 6 dB = −117 dBm",
                    "it hears down to −117 − 7.5 = −124.5 dBm",
                ],
                &[(F, "9-5"), (T, "1-7")],
            )
            .watch("noise"),
            stage(
                "What is left over, and what eats it",
                "What arrives, less the faintest that can be heard, is the margin. It is not spare: walls, trees, rain and the ground take from it, and so does the earth itself, which gets in the way of antennas that are low.",
                "The margin is the difference. The horizon follows from the heights of the two antennas, in metres.",
                &["margin = −79.6 dBm − (−124.5 dBm) = 45 dB", "horizon = 4.12 × (√(1.5) + √(1.5)) = 10 km"],
                &[(T, "14-9"), (T, "14-12")],
            )
            .watch("propagation")
            .bench("lora"),
        ],
    },
    Application {
        id: "board-antenna",
        title: "An antenna for an ESP32 board",
        brief: "A board with an ESP32-S3 needs an antenna for Wi-Fi at 2.4 GHz, drawn in its own copper so that it costs nothing, and matched to what the chip wants to see.",
        hero: Hero::Sign(Icon::Chip),
        stages: &[
            stage(
                "How long a wave is",
                "A radio wave travels at the speed of light. How far it gets in one swing is its wavelength, and an antenna is cut to a part of that: a quarter of a wave is the shortest that works well.",
                "The wavelength is the speed of light over the frequency.",
                &["λ = {299 792|2440 MHz} = 122.9 mm", "{λ|4} = 30.7 mm"],
                &[(T, "14-2"), (T, "15-2"), (F, "14-1")],
            )
            .watch("wave"),
            stage(
                "A quarter wave in copper",
                "Along copper that lies on a board a wave runs slower than in air, so the antenna is shorter still. Laid down along the edge of the ground and joined to it at one end, it is the inverted F that most small boards have.",
                "Shorten the quarter wave by the factor of the board, then share it between the part that stands up and the arm.",
                &["30.7 mm × 0.78 = 24.0 mm", "arm = 24.0 mm − 5.5 mm = 18.4 mm"],
                &[(T, "15-13"), (T, "12-14"), (F, "14-2")],
            )
            .watch("board-antenna"),
            stage(
                "What the chip sees",
                "At its feed the antenna is not the 35 Ω the chip wants: here it is 28 − j22 Ω. Part of the power the chip sends comes straight back. How much is the reflection coefficient, and from it follows the standing-wave ratio.",
                "The reflection is the difference of the two impedances over their sum. Its size, squared, is the share of the power that comes back.",
                &[
                    "Γ = {Z − Z_0|Z + Z_0} = {−7 − j22|63 − j22}",
                    "|Γ| = {23.1|66.7} = 0.346, so 12 % comes back",
                    "SWR = {1 + 0.346|1 − 0.346} = 2.06",
                ],
                &[(T, "12-10"), (T, "12-11"), (F, "13-2")],
            )
            .watch("gamma")
            .bench("chip"),
            stage(
                "Match it with two parts",
                "A capacitor to ground and a coil in series, both tiny, turn the antenna into exactly what the chip wants. On the Smith chart each part moves the dot along a circle, and two moves bring it to the middle.",
                "Walk the dot to the circle that passes through the middle, then along that circle into the middle.",
                &["0.93 pF to ground, then 2.34 nH in series", "after it: SWR 1.0, nothing comes back"],
                &[(F, "13-4"), (F, "8-4")],
            )
            .watch("smith")
            .bench("chip"),
            stage(
                "Parts that can be bought",
                "Nobody sells 0.93 pF. Parts come in steps, and the match has to be made from the nearest of them. That is why a board always has three pads between the chip and the antenna: what is soldered there is found by trying.",
                "Round each part to a size that is sold and see what the match has become.",
                &["0.93 pF becomes 0.91 pF, 2.34 nH becomes 2.4 nH", "SWR 1.04: good enough"],
                &[(F, "8-4")],
            )
            .watch("pcb-antenna")
            .bench("drawer"),
        ],
    },
    Application {
        id: "am-station",
        title: "A radio station, and the set that hears it",
        brief: "Send a 1 kHz tone on a carrier of 600 kHz. Then build the simplest receiver that picks that station out from another at 1 MHz and gives the tone back.",
        hero: Hero::Part(|| PartKind::FunctionGen {
            shape: crate::doc::WaveShape::Am,
            amplitude: 2.0,
            offset: 0.0,
            freq: 600e3,
            duty: 0.5,
            ohms: 50.0,
            tone: 1000.0,
            depth: 0.6,
        }),
        stages: &[
            stage(
                "Put the tone on the carrier",
                "A carrier is a steady high frequency that travels well. In amplitude modulation the tone sets the height of the carrier: the tips of the fast wave trace out the slow one. How deeply is the modulation index.",
                "The index is the size of the tone over the size of the carrier.",
                &["m = {V_m|V_c} = 0.6: modulated 60 %"],
                &[(F, "3-1"), (F, "3-2"), (T, "4-2")],
            )
            .watch("am")
            .open("radio"),
            stage(
                "Seen by frequency: the sidebands",
                "Looked at by frequency, the modulated carrier is three things: the carrier, and a copy of the tone on each side of it. The sidebands carry the message, and all of its power.",
                "The sidebands lie one tone above and below the carrier. Their share of the power follows from the index.",
                &["600 kHz ± 1 kHz: 599 kHz and 601 kHz", "bandwidth = 2 × 1 kHz = 2 kHz", "{m^2|2} = {0.36|2} = 18 % of the carrier's power"],
                &[(F, "3-3"), (F, "3-4"), (T, "4-2")],
            )
            .watch("am"),
            stage(
                "Pick one station: the tuned circuit",
                "A coil and a capacitor side by side ring at one frequency, as a bell does, and are all but a short circuit to every other. Turn the capacitor, and the frequency they ring at moves from one station to the next.",
                "They ring where their two reactances are equal.",
                &[
                    "f = {1|2π √(L × C)}",
                    "600 kHz with 220 µH: C = 320 pF",
                    "1 MHz with 220 µH: C = 115 pF",
                ],
                &[(F, "2-2"), (T, "5-2")],
            )
            .watch("ex-radio")
            .open("radio"),
            stage(
                "Get the tone back: the detector",
                "A diode cuts off the lower half of the modulated carrier, and a small capacitor after it holds the tips. What is left follows the tips of the carrier: the tone. A germanium diode is used because it conducts from 0.2 V.",
                "The capacitor and its load must be slow against the carrier and quick against the tone.",
                &["carrier: 1.7 µs a wave. Tone: 1000 µs a wave", "R × C between the two: about 100 µs"],
                &[(F, "4-3"), (T, "5-4")],
            )
            .watch("ex-radio")
            .open("radio"),
            stage(
                "Why real sets do it differently",
                "One tuned circuit lets the neighbours through as well. A real receiver shifts whatever station is wanted to one fixed frequency, where sharp filters and most of the gain are: the superheterodyne. It has one weakness, the image.",
                "The oscillator runs above the station by the fixed frequency. The image lies twice that above the station.",
                &["oscillator = 600 kHz + 455 kHz = 1055 kHz", "image = 600 kHz + 2 × 455 kHz = 1510 kHz"],
                &[(F, "9-2"), (F, "9-4"), (T, "5-3")],
            )
            .watch("superhet"),
            stage(
                "And FM",
                "In frequency modulation the tone moves the frequency of the carrier, and its height stays as it is. Noise, which is mostly a matter of height, can then be clipped off. The price is a far wider band.",
                "The band it needs is twice the deviation and the highest tone together.",
                &["B = 2 × (75 kHz + 15 kHz) = 180 kHz"],
                &[(F, "5-1"), (F, "5-3"), (T, "7-10")],
            )
            .watch("fm"),
        ],
    },
    Application {
        id: "sensor-radio",
        title: "Sensor readings by radio",
        brief: "Send the temperature of a field to a house 500 m away once a minute, from a battery that should last more than a year.",
        hero: Hero::Part(|| crate::examples::board("blink")),
        stages: &[
            stage(
                "A number from the sensor",
                "A radio sends numbers. The converter of a microcontroller measures a voltage as one of 1024 steps. That step is the finest change it can tell.",
                "One step is the 5 V of its range over 1023. A reading is the voltage in such steps.",
                &["one step = {5 V|1023} = 4.9 mV", "2.5 V reads as 512"],
                &[(F, "7-3")],
            )
            .watch("pwm-adc")
            .open("voltmeter"),
            stage(
                "Bits, and how fast they go",
                "A reading of ten bits and a few more for an address and a check make a message of some tens of bits. How many bits go in a second is the bit rate. How many changes of the signal a second is the baud, and one change may carry several bits.",
                "The bit rate is the baud times the bits carried by each change.",
                &["bit rate = baud × bits a symbol", "LoRa, SF7: one chirp carries 7 bits"],
                &[(T, "9-2"), (F, "11-2")],
            )
            .watch("digital"),
            stage(
                "Keying the carrier",
                "Bits are put on a carrier by switching one thing about it: its height, its frequency or its phase. Switching the frequency stands up to noise better than switching the height, and is what most small radios do.",
                "For frequency keying the band is twice the shift and the bit rate together.",
                &["B = 2 × (Δf + f_bit)"],
                &[(T, "9-3"), (T, "9-4"), (T, "9-5"), (F, "11-4")],
            )
            .watch("digital"),
            stage(
                "Spread it out: LoRa",
                "LoRa sends each symbol as a chirp that sweeps the whole band. A higher spreading factor makes each chirp longer: slower, and heard from further away. For a reading a minute, slow is no loss.",
                "The bit rate falls by nearly half for every step of the spreading factor.",
                &[
                    "bit rate = SF × {BW|2^SF} × {4|5}",
                    "SF7: 7 × {125 kHz|128} × 0.8 = 5.5 kbit/s",
                    "SF12: 12 × {125 kHz|4096} × 0.8 = 293 bit/s",
                ],
                &[(F, "11-5")],
            )
            .watch("lora-chirp")
            .bench("lora"),
            stage(
                "Is what arrived right?",
                "Noise can turn a bit over. A few extra bits, worked out from the message and sent with it, let the receiver see that. The simplest is one parity bit. A cyclic check of sixteen bits finds nearly every error there can be.",
                "A parity bit makes the number of ones even. One bit turned over makes it odd, and is seen.",
                &["1011 001 has four ones: parity bit 0"],
                &[(F, "11-7"), (T, "22-5")],
            )
            .watch("digital")
            .lacking("Kislap has no lesson on error checks yet."),
            stage(
                "A year on a battery",
                "The radio draws 40 mA, but only for a tenth of a second in every minute. The rest of the time everything sleeps. What a battery lasts is decided by the average.",
                "Average the current over a minute, then divide the capacity of the battery by it.",
                &[
                    "average = 40 mA × {0.1 s|60 s} + 0.01 mA = 0.077 mA",
                    "{2000 mAh|0.077 mA} = 26 000 h: three years",
                ],
                &[(F, "21-8")],
            )
            .watch("supply-kinds"),
        ],
    },
    Application {
        id: "ship-radar",
        title: "The antenna of a ship's radar",
        brief: "A ferry needs a radar that shows boats and rocks out to 20 km, at night and in rain, and tells two boats apart that are 2° apart. Find how far it can see, how long its antenna must be, how that antenna is made, and how it measures distance.",
        hero: Hero::Sign(Icon::Antenna),
        stages: &[
            stage(
                "How far it can see: the horizon",
                "Radio at these frequencies travels in a straight line, and the sea curves away under it. What is below the horizon cannot be seen, however strong the radar. So the height of the scanner, and of what it looks for, set the furthest it can see.",
                "The radio horizon, with both heights in metres. The air bends the wave a little round the curve, which is why the number is 4.12 and not 3.57.",
                &[
                    "d = 4.12 × (√(h_1) + √(h_2)) km",
                    "scanner at 9 m, a boat 4 m high: 4.12 × (3 + 2) = 20.6 km",
                    "a ship 16 m high: 4.12 × (3 + 4) = 28.8 km",
                ],
                &[(T, "14-9"), (T, "24-11"), (F, "14-3")],
            )
            .watch("propagation"),
            stage(
                "The wave it uses",
                "Ship radars work in the X band, near 9.4 GHz. A short wave makes a thin beam from a small antenna, and it is still long enough to pass through rain. A longer wave, in the S band near 3 GHz, passes heavy rain better, and needs an antenna three times as large.",
                "The wavelength is the speed of light over the frequency: 300 over the megahertz, in metres.",
                &["λ = {300|9410} = 0.0319 m = 3.19 cm", "S band: λ = {300|3050} = 0.0984 m = 9.84 cm"],
                &[(F, "16-1"), (T, "14-2")],
            )
            .watch("wave"),
            stage(
                "How thin the beam must be",
                "The scanner turns, and at each moment the radar sees only what is in its beam. Two boats inside the beam at once are one dot on the screen. So the width of the beam, seen from above, is how well the radar tells directions apart. How thin a beam can be depends on how many wavelengths the antenna measures across.",
                "The width of the beam, in degrees, is about 70 wavelengths over the length of the antenna. Turn it round for the length, then take a size that is made.",
                &[
                    "θ ≈ 70 × {λ|D}",
                    "D = 70 × {3.19 cm|1.9°} = 118 cm, so 1.2 m",
                    "θ = 70 × {3.19 cm|120 cm} = 1.86°",
                    "at 20 km the beam is 20 km × {1.86°|57.3°} = 0.65 km wide",
                ],
                &[(T, "15-8"), (T, "15-4"), (F, "16-6")],
            )
            .watch("design-radar"),
            stage(
                "Tall the other way, and how strong",
                "Up and down, the beam must be wide. A ship rolls and pitches, and a beam as thin both ways would look at the sky and at the water by turns. So the antenna is long and low: a bar. All the power squeezed into that fan is the gain of the antenna.",
                "The same rule gives the height of the beam from the height of the bar. The gain is about 30 000 over the two widths in degrees: a rule of thumb, which allows for what an antenna loses.",
                &["θ_v = 70 × {3.19 cm|10 cm} = 22°", "G ≈ {30 000|1.86 × 22} = 733", "10 log(733) = 28.7 dB"],
                &[(T, "15-5"), (T, "15-8"), (F, "14-1")],
            )
            .watch("antenna-basics"),
            stage(
                "A pipe with slots",
                "At 9 GHz a cable loses too much, so the wave is led through a hollow metal pipe: a waveguide. The antenna is such a pipe laid on its side, with slots cut in its face. A little of the wave leaves at every slot. Spaced so that all of them send in step, the slots add up to one thin beam.",
                "Inside the pipe a wave is longer than in air. The slots are half of that longer wave apart, each leaning the other way from the one before. The pipe is 22.86 mm wide inside.",
                &[
                    "λ_g = {λ|√(1 − ({λ|2 a})^2)},  a = 22.86 mm",
                    "λ_g = {31.9 mm|√(1 − ({31.9|45.72})^2)} = 44.5 mm",
                    "{1200 mm|22.3 mm} = 54 slots",
                ],
                &[(F, "16-3"), (T, "15-18"), (T, "15-17"), (T, "15-15")],
            )
            .watch("design-radar")
            .lacking("The radio bench has no waveguide and no slotted antenna yet: its antennas end at a Yagi. The lesson shows the Yagi's beam, some 50° wide, to set against the radar's 1.9°."),
            stage(
                "A pulse, and its echo",
                "A radar does not send all the time. It sends a very short pulse, and then listens. The echo of a boat comes back after the time the wave needs to get there and back. That time is the distance. And a short pulse tells two boats apart that lie one behind the other.",
                "Distance is the speed of light times the time, over two. The next pulse may only leave when the echo of the furthest thing wanted is back: that limits how many pulses there are in a second.",
                &[
                    "R = {c × t|2}",
                    "20 km: t = {2 × 20 km|300 000 km/s} = 133 µs",
                    "a pulse of 0.08 µs: {300 000 km/s × 0.08 µs|2} = 12 m",
                    "1000 pulses a second: {300 000 km/s|2 × 1000 Hz} = 150 km",
                ],
                &[(F, "16-7"), (T, "14-3")],
            )
            .watch("design-radar"),
            stage(
                "How much comes back",
                "The pulse spreads on its way out, and what little bounces off a boat spreads again on its way back. So what returns falls with the fourth power of the distance: twice as far, a sixteenth. That is why a radar sends kilowatts, and listens for a millionth of a millionth of a watt.",
                "The radar equation. The gain of the antenna counts twice, on the way out and on the way back. σ is how large the boat looks to the wave: 10 m² for a small one.",
                &[
                    "P_r = {P_t × G^2 × λ^2 × σ|(4π)^3 × R^4}",
                    "P_r = {4 kW × 733^2 × (0.0319 m)^2 × 10 m²|(4π)^3 × (10 km)^4} = 1.1 pW",
                    "1.1 pW = −89.6 dBm",
                ],
                &[(F, "16-7"), (T, "14-6"), (T, "15-6")],
            )
            .watch("linkbudget")
            .lacking("Kislap has no radar to try this on: its radio bench works out links that go one way."),
        ],
    },
    Application {
        id: "sensor-amp",
        title: "An amplifier for a sensor's signal",
        brief: "A sensor gives a signal of half a volt, and the stage after it needs 5 V. Make it ten times larger with one op-amp on a supply of +12 V and −12 V, for signals up to 10 kHz, without bending their shape.",
        hero: Hero::Part(|| PartKind::OpAmp { model: crate::doc::OpAmpType::Lm741 }),
        stages: &[
            stage(
                "The gain, as two resistors",
                "An op-amp by itself amplifies a hundred thousand times: far too much, and never the same twice. Two resistors tame it. One leads the signal to its − input, one leads its output back to that input. The op-amp then does whatever it takes to keep its two inputs equal, and the gain is the ratio of the two resistors, with a minus.",
                "The gain wanted is the output over the input. The first resistor is what the sensor sees as its load, so it must not be small. The second is the gain times the first.",
                &["Gain = {5 V|0.5 V} = 10", "R_1 = 10 kΩ, R_2 = 10 × 10 kΩ = 100 kΩ", "V_out = −{100 kΩ|10 kΩ} × 0.5 V = −5 V"],
                &[(B, "10.4"), (B, "10.5"), (B, "11.1")],
            )
            .watch("design-amp")
            .open("opamp")
            .solve("opamp-inverting"),
            stage(
                "Will the chip keep up? Its bandwidth",
                "The more an op-amp is asked to amplify, the slower it becomes: its gain times its bandwidth is one fixed number, given in its datasheet. An LM741 has 1 MHz.",
                "The bandwidth that is left is that number over the gain.",
                &["bandwidth = {1 MHz|10} = 100 kHz", "needed: 10 kHz"],
                &[(B, "10.7"), (B, "10.8")],
            )
            .watch("opamp-kinds"),
            stage(
                "Its slew rate",
                "The output of an op-amp cannot move faster than its slew rate. A large, fast wave is steepest as it crosses zero, and if that is steeper than the chip can follow, a sine comes out as a triangle.",
                "The fastest sine of full size is the slew rate over 2π times its peak voltage.",
                &["an LM741: {0.5 V/µs|2π × 5 V} = 15.9 kHz", "a TL081: {13 V/µs|2π × 5 V} = 414 kHz"],
                &[(B, "10.7")],
            )
            .watch("design-amp")
            .open("opamp"),
            stage(
                "Room at the top",
                "The output can never go beyond the supply, and most op-amps stop a volt or two short of it. Ask for more, and the tops of the wave are cut flat.",
                "Set the largest output wanted against what the chip reaches on its supply.",
                &["on ±12 V an LM741 reaches about ±10.5 V", "wanted: ±5 V", "with 2 V in: −10 × 2 V = −20 V, cut off at −10.5 V"],
                &[(B, "10.5"), (B, "10.6")],
            )
            .watch("opamp")
            .solve("opamp-design"),
        ],
    },
    Application {
        id: "flasher",
        title: "A warning light that flashes",
        brief: "Make a light flash about once a second on a 9 V battery, with two transistors and no chip to program, for a gate that opens by itself. Then find how long the battery lasts.",
        hero: Hero::Part(|| PartKind::Led { color: crate::doc::LedColor::Red }),
        stages: &[
            stage(
                "Two switches that take turns",
                "Two transistors, each with a lamp in its collector, and each joined to the base of the other through a capacitor. When one switches on, its capacitor pushes the base of the other below ground and holds it off. The capacitor then fills through a resistor until that base is back at 0.7 V, and the pair flips over.",
                "Each half lasts 0.69 times the base resistor times the capacitor. A whole turn is two halves.",
                &["t = 0.69 × R × C", "the example: 0.69 × 47 kΩ × 10 µF = 0.32 s"],
                &[(B, "4.16"), (B, "14.5"), (T, "3-2")],
            )
            .watch("tone")
            .open("blinker"),
            stage(
                "The capacitor for one flash a second",
                "The need is one whole turn a second, so each half lasts half a second. The base resistors stay: only the capacitors change.",
                "Turn the formula round for the capacitor, take the size that is sold, and work it out again.",
                &["C = {0.5 s|0.69 × 47 kΩ} = 15.4 µF, so 15 µF", "t = 0.69 × 47 kΩ × 15 µF = 0.49 s"],
                &[(B, "14.5"), (B, "4.11")],
            )
            .watch("design-flasher")
            .open("blinker"),
            stage(
                "The lamps, and enough base current",
                "Each transistor must switch its lamp fully on. The base current it gets through 47 kΩ, times its gain, has to be more than the lamp takes.",
                "The current of a lamp, the current of a base, and the gain that asks for.",
                &[
                    "I_LED = {9 V − 1.85 V − 0.2 V|470 Ω} = 14.8 mA",
                    "I_B = {9 V − 0.7 V|47 kΩ} = 177 µA",
                    "gain needed: {14.8 mA|177 µA} = 84",
                ],
                &[(B, "4.16"), (B, "3.8")],
            )
            .watch("q-switch")
            .solve("bjt-led"),
            stage(
                "How long the battery lasts",
                "One of the two lamps is always on, so the circuit takes the current of one lamp all the time, and a little for the two bases. A product is not finished until this sum is done.",
                "The capacity of the battery, in milliamp hours, over the current.",
                &["I ≈ 14.8 mA + 2 × 0.18 mA = 15.2 mA", "a 9 V block: {500 mAh|15.2 mA} = 33 h"],
                &[(B, "4.19")],
            )
            .watch("supply-kinds"),
        ],
    },
    Application {
        id: "battery-gauge",
        title: "Read a 12 V battery with a 5 V board",
        brief: "A solar lamp runs on a 12 V battery, and its board should show how full the battery is. A pin of the board stands 5 V at most and counts in 1023 steps, and the battery reaches 14.4 V while it charges.",
        hero: Hero::Part(|| PartKind::Voltmeter),
        stages: &[
            stage(
                "A share of the battery",
                "A pin that measures must never see more than its own supply. Two resistors in series hand it a fixed share of the battery: the lower one over both together.",
                "Choose the share so that the most there will ever be to measure arrives as 5 V: here 15 V, so a third.",
                &["R_2 = 10 kΩ, R_1 = 2 × 10 kΩ = 20 kΩ", "V_pin = 12.6 V × {10 kΩ|20 kΩ + 10 kΩ} = 4.2 V"],
                &[(B, "4.5")],
            )
            .watch("divider")
            .solve("divider-design"),
            stage(
                "What the divider costs",
                "The divider is across the battery all the time, and takes current even when nothing is measured. Large resistors take little. But whatever is joined to the middle takes a little too, and through very large resistors that would shift the reading.",
                "The current of the divider, what that is in a year, and what a load across the lower resistor does to it.",
                &[
                    "I = {12.6 V|30 kΩ} = 0.42 mA",
                    "in a year: 0.42 mA × 8760 h = 3.7 Ah",
                    "a 1 MΩ meter across R_2: 10 kΩ ∥ 1 MΩ = 9.9 kΩ",
                ],
                &[(B, "2.4")],
            )
            .watch("design-gauge")
            .solve("divider-loaded"),
            stage(
                "From volts to a number",
                "The converter inside the board compares the pin with its own 5 V, and gives a number from 0 to 1023. The program turns that number back into volts, and multiplies by three for what the divider took away.",
                "The reading is the share of 5 V, times 1023.",
                &[
                    "full, 12.6 V: {4.2 V|5 V} × 1023 = 859",
                    "empty, 11.8 V: {3.93 V|5 V} × 1023 = 804",
                    "V_battery = reading × {5 V|1023} × 3",
                ],
                &[(F, "7-3")],
            )
            .watch("pwm-adc")
            .open("voltmeter"),
            stage(
                "How fine, and how sure",
                "One step of the converter is the smallest change it can see. Through the divider it is three times as large at the battery. And the resistors are only as exact as their tolerance: two of 5 % can put the share off by 6 %, two of 1 % by little more than 1 %.",
                "One step, times three. Then how many steps lie between full and empty.",
                &["one step = {5 V|1023} × 3 = 14.7 mV", "full to empty: {0.8 V|14.7 mV} = 54 steps"],
                &[(F, "7-3"), (B, "13.3")],
            )
            .watch("r-pick")
            .open("voltmeter"),
        ],
    },
    Application {
        id: "noise-filter",
        title: "A filter for a noisy sensor line",
        brief: "A sensor sends a slow voltage down a long wire, and the wire picks up the 1 kHz whine of a motor on its way. Let the slow signal through whole and cut the whine to a tenth, with one resistor and one capacitor.",
        hero: Hero::Part(|| PartKind::Capacitor { farads: 150e-9, polarized: false, volts: 50.0, make: crate::doc::CapKind::CeramicX7r }),
        stages: &[
            stage(
                "Slow through, fast held back",
                "A capacitor takes time to fill through a resistor. A slow signal gives it that time, and the capacitor follows. A fast one does not, and the capacitor hardly moves. Take the output across the capacitor, and that is a low-pass filter.",
                "Where slow ends and fast begins is the corner frequency.",
                &["f_c = {1|2π × R × C}", "the example: {1|2π × 1.5 kΩ × 100 nF} = 1.06 kHz"],
                &[(F, "2-3"), (B, "15.4")],
            )
            .watch("capacitor")
            .open("rc"),
            stage(
                "Where to put the corner",
                "The corner must lie between what is wanted and what is not. Ten times above the corner, a tenth is left. So for a tenth at 1 kHz the corner goes to 100 Hz, and the 10 Hz of the sensor is far enough below it to pass.",
                "Choose the resistor. The capacitor follows from the corner, and then the size that is sold.",
                &["C = {1|2π × 100 Hz × 10 kΩ} = 159 nF, so 150 nF", "f_c = {1|2π × 10 kΩ × 150 nF} = 106 Hz"],
                &[(F, "2-3")],
            )
            .watch("design-filter")
            .open("rc"),
            stage(
                "The check: what is left",
                "At any frequency, what is left of a signal is 1 over the root of 1 plus the square of that frequency over the corner.",
                "Work it out for the whine, and for the signal of the sensor.",
                &[
                    "at 1 kHz: {1|√(1 + ({1000|106})^2)} = 0.105",
                    "at 10 Hz: {1|√(1 + ({10|106})^2)} = 0.996",
                    "in decibels: 20 log(0.105) = −19.6 dB",
                ],
                &[(F, "2-3"), (F, "2-1")],
            )
            .watch("db")
            .open("rc"),
            stage(
                "What it costs",
                "A filter that holds back fast things answers slowly itself: after a sudden change, its output needs time to arrive. And whatever the filter feeds is side by side with its capacitor. It must take little current, or it forms a divider with the resistor and lowers the signal.",
                "The time to settle is about five times R times C.",
                &["R × C = 10 kΩ × 150 nF = 1.5 ms", "settled after 5 × 1.5 ms = 7.5 ms"],
                &[(B, "15.4"), (F, "2-3")],
            )
            .watch("c-uses")
            .solve("cap-divider"),
        ],
    },
    Application {
        id: "led-lamp",
        title: "A lamp of twelve LEDs on 12 V",
        brief: "Make a reading lamp of twelve white LEDs for a 12 V supply. Each LED wants 20 mA and keeps 3 V for itself. Decide how to connect them, find every resistor, and work out what the lamp takes and what it wastes.",
        hero: Hero::Part(|| PartKind::Led { color: crate::doc::LedColor::White }),
        stages: &[
            stage(
                "In a row, or side by side",
                "LEDs in a row share one current, and their voltages add up. Three white LEDs take 9 V, and leave 3 V of the 12 for a resistor. Four would take all 12 V, and leave nothing to set the current with. So: rows of three.",
                "Add the voltages of a row, and see what is left for its resistor.",
                &["3 × 3 V = 9 V", "left for the resistor: 12 V − 9 V = 3 V", "twelve LEDs: 4 rows of 3"],
                &[(B, "1.16"), (B, "2.3")],
            )
            .watch("led-uses")
            .solve("led-two"),
            stage(
                "The resistor of a row",
                "The resistor has what the LEDs leave, and sets the current of its row.",
                "The voltage left for it, over the current wanted. Then its heat.",
                &["R = {12 V − 9 V|20 mA} = 150 Ω", "P = 3 V × 20 mA = 60 mW"],
                &[(B, "1.16"), (B, "2.3")],
            )
            .watch("led")
            .solve("diode-led"),
            stage(
                "Why not one resistor for all",
                "LEDs are never quite alike. Side by side on one resistor, the row that keeps a little less voltage takes most of the current, gets hot, keeps still less, and takes more. With a resistor of its own in each row, the rows share fairly.",
                "Count the rows, and what they take together.",
                &["4 rows × 20 mA = 80 mA", "4 resistors of 150 Ω: one for each row"],
                &[(B, "2.4")],
            )
            .watch("led-uses"),
            stage(
                "What the lamp takes, and what is lost",
                "The supply gives 12 V at the current of all the rows. What the resistors keep of that is turned into heat, and not into light.",
                "Power is voltage times current: for all of it, for the LEDs, and for the resistors.",
                &["P = 12 V × 80 mA = 0.96 W", "in the LEDs: 9 V × 80 mA = 0.72 W", "in the resistors: 3 V × 80 mA = 0.24 W"],
                &[(B, "1.16")],
            )
            .watch("heat"),
            stage(
                "If the supply is not steady",
                "In a car, 12 V is 14.4 V while the engine runs. The LEDs still keep 9 V, so the resistor has 5.4 V in place of 3, and the current nearly doubles. A resistor only sets a current while the voltage stays put. Where it does not, either size the resistor for the highest voltage, or give the row a current source.",
                "Work out the current at the highest voltage. Then the resistor for that voltage, and what it gives at 12 V.",
                &[
                    "I = {14.4 V − 9 V|150 Ω} = 36 mA: too much",
                    "for 14.4 V: R = {14.4 V − 9 V|20 mA} = 270 Ω",
                    "then at 12 V: I = {12 V − 9 V|270 Ω} = 11 mA",
                ],
                &[(B, "4.14")],
            )
            .watch("design-how")
            .solve("bjt-source"),
        ],
    },
    Application {
        id: "scale",
        title: "A scale from a bridge of resistors",
        brief: "A load cell is four resistors in a bridge. On 5 V, its two middles move apart by only 10 mV when 5 kg stand on it. Turn that into a voltage a 5 V board can read, and find how many grams one step of the board is.",
        hero: Hero::Sign(Icon::Target),
        stages: &[
            stage(
                "A bridge: two dividers, and their difference",
                "Two dividers on one supply. With all four resistors equal, both middles are at half the supply, and between them there is nothing. Bend the cell, and two resistors grow while two shrink: one middle rises, the other falls. The difference is the signal, and everything the two halves have in common is gone from it.",
                "Each middle by itself, as a divider. The signal is what lies between them.",
                &["in balance: 5 V × {350 Ω|700 Ω} = 2.5 V on both sides", "full load, 2 mV for each volt: 5 × 2 mV = 10 mV"],
                &[(B, "11.5")],
            )
            .watch("solve-bridge")
            .solve("bridge"),
            stage(
                "Amplify the difference only",
                "Both middles sit at 2.5 V, and the signal is 10 mV between them. An ordinary amplifier would amplify the 2.5 V as well. A difference amplifier, an op-amp with four resistors, amplifies only what differs between its two inputs.",
                "The gain wanted is the voltage the board should get at full load, over the signal.",
                &["V_out = (V_2 − V_1) × {R_2|R_1}", "gain wanted: {4 V|10 mV} = 400"],
                &[(B, "10.9"), (B, "11.5")],
            )
            .watch("solve-opamp-difference")
            .solve("opamp-difference"),
            stage(
                "Two stages",
                "A gain of 400 in one stage asks a great deal: the bandwidth of the chip falls to a four-hundredth, and its own small errors are amplified 400 times. Two stages of 20 are easier on the chip and on the resistors.",
                "The first stage takes the difference, 20 times. The second amplifies that 20 times again.",
                &["first: R_2 = 20 × 10 kΩ = 200 kΩ", "10 mV × 20 = 0.2 V", "second: 0.2 V × 20 = 4 V"],
                &[(B, "10.7"), (B, "11.1")],
            )
            .watch("design-amp")
            .solve("opamp-noninverting"),
            stage(
                "From volts to grams",
                "The board counts the 4 V of a full load in steps of its converter. How many grams one step is worth is how fine the scale weighs.",
                "The voltage for a kilogram, one step of the board, and the one over the other.",
                &[
                    "5 kg gives 4 V: {4 V|5} = 0.8 V for a kilogram",
                    "one step of the board: {5 V|1023} = 4.9 mV",
                    "{4.9 mV|0.8 V} × 1000 g = 6 g for each step",
                ],
                &[(F, "7-3"), (B, "11.5")],
            )
            .watch("pwm-adc")
            .open("voltmeter"),
        ],
    },
    Application {
        id: "backup",
        title: "A supply that falls back on a battery",
        brief: "A weather station runs from a 12 V adapter. When the mains fail it must go on running from a 9 V battery, with nobody throwing a switch, and the adapter must never push current into the battery.",
        hero: Hero::Part(|| PartKind::diode("1N5819")),
        stages: &[
            stage(
                "Two diodes decide",
                "Give each supply a diode to the load. The higher supply lifts the load above the other one, whose diode then has its cathode above its anode, and is shut. When the adapter goes, the battery is the higher of the two, and takes over in that instant.",
                "The load is at the higher supply, less one diode. Then look at the other diode: what is in front of it, and what is behind.",
                &["adapter on: 12 V − 0.7 V = 11.3 V", "the diode of the battery: 9 V in front, 11.3 V behind", "adapter off: 9 V − 0.7 V = 8.3 V"],
                &[(B, "2.5"), (B, "2.4")],
            )
            .watch("solve-diode-or")
            .solve("diode-or"),
            stage(
                "What the diodes cost",
                "Each diode keeps its voltage, and turns it into heat. At half an ampere a silicon diode wastes a third of a watt. A Schottky diode keeps less than half as much.",
                "The heat in a diode is the voltage it keeps times the current through it.",
                &["silicon: 0.7 V × 0.5 A = 0.35 W", "Schottky: 0.3 V × 0.5 A = 0.15 W", "from the battery: 9 V − 0.3 V = 8.7 V"],
                &[(B, "16.2"), (B, "1.12")],
            )
            .watch("d-kinds"),
            stage(
                "Hold it steady for the board",
                "The load now sees 11.7 V or 8.7 V, depending on which supply is on. The board wants 5 V whichever it is: a regulator after the two diodes. It needs about 2 V more than it gives, and turns the rest into heat.",
                "Check the lowest voltage it will get, and its heat at the highest.",
                &["the regulator needs 5 V + 2 V = 7 V, and gets 8.7 V at the least", "heat at the most: (11.7 V − 5 V) × 100 mA = 0.67 W"],
                &[(B, "15.6")],
            )
            .watch("supply-kinds")
            .open("regulator"),
            stage(
                "How long it runs without the mains",
                "On the battery, the regulator passes on the current of the board and takes a little for itself. The capacity of the battery over that current is how many hours the station lasts in the dark.",
                "The current from the battery, and the capacity over it.",
                &["I = 100 mA + 5 mA = 105 mA", "a 9 V block: {500 mAh|105 mA} = 4.8 h", "six AA cells: {2500 mAh|105 mA} = 24 h"],
                &[(B, "15.7")],
            )
            .watch("supply-kinds"),
        ],
    },
    Application {
        id: "lamp-switch",
        title: "Switch a lamp from a board",
        brief: "A board runs on 5 V and a pin of it gives 20 mA. Switch a lamp that has a supply of its own on and off from a program, so that nothing of the lamp's circuit ever touches the board. The same switch then works a pump, a door lock or a lamp on the mains.",
        hero: Hero::Part(|| PartKind::unit("KY-019")),
        stages: &[
            stage(
                "Two circuits that must not touch",
                "There is a circuit that decides, with 5 V and milliamperes, and a circuit that works, with its own voltage and amperes. A relay joins them without a wire in common: a coil on the one side throws a contact on the other.",
                "Compare what the lamp takes with what a pin may give.",
                &["the lamp: 6 V × 0.3 A = 1.8 W", "a pin: 5 V × 20 mA = 0.1 W"],
                &[(B, "3.7")],
            )
            .watch("switch-kinds")
            .open("relay"),
            stage(
                "What the coil asks for",
                "The coil of the small blue relay is 70 Ω of wire, made for 5 V. It pulls its contact over from three quarters of that, and holds on down to a few tenths. Its current is three times what a pin gives.",
                "Ohm's law on the coil, and three quarters of its voltage for pulling in.",
                &["I_coil = {5 V|70 Ω} = 71 mA", "pulls in from 0.75 × 5 V = 3.75 V: not on 3.3 V"],
                &[(B, "4.19")],
            )
            .open("relay"),
            stage(
                "A transistor between the pin and the coil",
                "The pin switches a transistor, and the transistor switches the coil. As a switch a transistor is driven hard: the pin gives its base several times what the coil's current asks of it.",
                "The base current through the resistor, and the gain the coil then asks for.",
                &["I_B = {5 V − 0.7 V|1 kΩ} = 4.3 mA", "gain asked for: {71 mA|4.3 mA} = 17, and it has 200", "from a 3.3 V pin: {3.3 V − 0.7 V|1 kΩ} = 2.6 mA, still enough"],
                &[(B, "4.16")],
            )
            .watch("q-switch")
            .solve("bjt-switch"),
            stage(
                "The kick of the coil",
                "A coil does not let its current stop. When the transistor opens, the coil drives its own end up by hundreds of volts to keep the current going, and that ends the transistor. A diode across the coil, its bar towards the plus, lets the current run round until it has died away.",
                "The voltage of a coil is its inductance times how fast its current changes: cut off at once, that is as large as it gets.",
                &["V = L × {ΔI|Δt}", "a 1N4007: 1000 V backwards, 1 A forwards"],
                &[(B, "2.13")],
            )
            .watch("relay-diode")
            .open("relay"),
            stage(
                "A gap of light, for a pin that must stay safe",
                "Some relay boards put an optocoupler in front of the transistor: the pin lights a small lamp inside a chip, and the light switches what follows. Such a board is switched on by a low level, because its lamp hangs from the supply down to the pin.",
                "The current flows when the pin is low enough for the two lights and the resistor in its way.",
                &["I_IN = {5 V − 3.1 V − V_IN|1 kΩ}", "IN at 0 V: 1.9 mA, on", "IN at 3.3 V: nothing, off"],
                &[(B, "17.14")],
            )
            .watch("pins"),
            stage(
                "The finished switch",
                "All of it is sold on one small board with three pins: the transistor, its resistor, the diode and a light. A press of the button switches the pin over, the board gives the coil its current from the 5 V pin, and the lamp comes on from a battery that shares no wire with it.",
                "Add up what the 5 V pin has to give, and hold the contact to what is printed on the relay.",
                &["each relay that is on: 71 mA + 3 mA for its light", "four of them: 4 × 74 mA = 296 mA, of the 500 mA a USB plug gives", "the contact: 10 A at 250 V AC"],
                &[(B, "3.8")],
            )
            .watch("design-relay")
            .open("relay-board"),
        ],
    },
    Application {
        id: "dimmer-12v",
        title: "Dim a 12 V strip of lights",
        brief: "A strip of lights takes 1.5 A at 12 V. Make it as bright as a knob says, from a board whose pins give 5 V and 20 mA, and keep what switches it cool enough to touch.",
        hero: Hero::Part(|| PartKind::unit("IRF520 module")),
        stages: &[
            stage(
                "Brightness is a share of the time",
                "Lights that are switched on and off faster than the eye follows look as bright as the share of the time they are on. A program sets that share with one line, and nothing is lost in a resistor.",
                "The average is the supply times the share of the time it is on.",
                &["V_average = 12 V × {128|255} = 6 V", "490 times a second: too fast to see"],
                &[(F, "7-4")],
            )
            .watch("pwm-adc")
            .open("knob"),
            stage(
                "A switch that asks for a voltage",
                "A MOSFET takes no current at its gate to stay on: it is the voltage there that opens it. The further that voltage is above its threshold, the smaller the resistance it is.",
                "Its resistance follows from how far the gate is above the threshold.",
                &["R_on = {1|k × (V_GS − V_th)}", "below V_th: off"],
                &[(B, "6.8")],
            )
            .watch("fet-kinds")
            .solve("mos-switch"),
            stage(
                "Read the sheet at the voltage you have",
                "The red board with the IRF520 is sold for this. Its sheet says 0.27 Ω, and says it for 10 V at the gate. A pin gives 5 V: then it is three and a half times that resistance, and it passes about one ampere at the most, however little stands in its way.",
                "Scale the resistance of the sheet by how far each gate voltage is above the threshold of 3 V.",
                &["at 10 V: 0.27 Ω", "at 5 V: 0.27 Ω × {10 V − 3 V|5 V − 3 V} = 0.95 Ω", "the most it passes at 5 V: 1.06 A, and 1.5 A are wanted"],
                &[(B, "6.10")],
            )
            .open("fet-board"),
            stage(
                "What it keeps is heat",
                "What a switch keeps of the voltage, times the current, is heat in the switch. A transistor on a board has only the air to cool it: every watt makes it some 60 degrees warmer.",
                "Heat is the current squared times the resistance, and the rise is so many kelvins a watt.",
                &["IRF520 at 5 V, 0.9 A: 1.2 V × 0.9 A = 1.1 W", "1.1 W × 62 K/W = 68 K above the room", "two AOD4184A, 1.5 A: (1.5 A)^2 × 4.25 mΩ = 10 mW"],
                &[(B, "12.7")],
            )
            .watch("heat")
            .open("fet-board"),
            stage(
                "The finished dimmer",
                "Take a MOSFET that is made for the levels of logic: the board with the D4184 is fully on from 3.3 V. The supply of the strip goes to its screws, the strip between the two on the right, the ground of the board to its ground, and a knob on A0 sets the share.",
                "One line reads the knob and sets the share; check what the switch then keeps.",
                &["analogWrite(9, analogRead(A0) / 4)", "V_DS = 1.5 A × 4.25 mΩ = 6 mV"],
                &[(B, "7.15")],
            )
            .watch("design-dimmer")
            .open("fet-board"),
        ],
    },
    Application {
        id: "blind",
        title: "A blind that opens half way",
        brief: "Turn the rod of a window blind to any place between shut and open from a program, and know where it is without a sensor. The rod takes three and a half turns from one end to the other, and wants 15 mN·m to turn.",
        hero: Hero::Part(|| PartKind::unit("28BYJ-48")),
        stages: &[
            stage(
                "A motor that counts",
                "A motor with brushes runs for as long as it has current, and nobody knows how far it got. A stepper moves one step for every change of its coils: a program that counts its steps knows where the shaft is.",
                "Turns times steps a turn is the count from one end to the other.",
                &["3.5 turns × 2038 steps = 7133 steps", "one step: {360°|2038} = 0.18°"],
                &[(B, "13.7")],
            )
            .watch("first-sketch")
            .open("stepper"),
            stage(
                "Four coils, switched in turn",
                "Its coils pull the rotor to four places, one after the other. Two neighbours on at a time pull harder than one. The order is the way it turns, and two coils that are opposite each other pull nowhere: that is what four pins in the wrong order do.",
                "Write the four patterns down, and read them backwards for the other way.",
                &["AB → BC → CD → DA: one way", "DA → CD → BC → AB: the other", "A with C, B with D: nowhere"],
                &[(B, "2.5")],
            )
            .watch("inductor")
            .open("stepper"),
            stage(
                "What switches a coil",
                "A coil of 50 Ω on 5 V takes five times what a pin gives. A ULN2003 has seven switches for it, each two transistors of which the first feeds the second, and a diode for the kick of each coil. Such a pair keeps about a volt for itself.",
                "Ohm's law on a coil, with the volt the switch keeps taken off the supply.",
                &["I_coil = {5 V|50 Ω} = 100 mA", "behind the ULN2003: {5 V − 1 V|50 Ω} = 80 mA", "two coils on: 160 mA, turning or standing"],
                &[(B, "4.12")],
            )
            .watch("q-switch")
            .open("stepper"),
            stage(
                "How fast it may be asked to go",
                "A step takes the rotor a few thousandths of a second. Stepped faster than it can follow, it does not go slower: it stands still and buzzes, and the count is wrong from then on. So the pace is chosen well inside what it can do.",
                "Turns a minute from steps a second, and the time the whole way takes.",
                &["turns a minute = {steps a second × 60|2038}", "it starts at up to 650 steps a second: 19 turns a minute", "chosen: 8 turns a minute, 272 steps a second", "3.5 turns take {3.5|8} min = 26 s"],
                &[(B, "3.7")],
            )
            .open("stepper"),
            stage(
                "Will it turn the rod?",
                "Its sheet promises 34 mN·m at a crawl, on its full 5 V. Behind its board it has a fifth less current, and the faster it steps the less it pulls. What the rod wants has to be well under what is left.",
                "What it pulls over what is wanted is the margin: under two, take a slower pace or a larger motor.",
                &["wanted: 15 mN·m", "its sheet, at a crawl: 34 mN·m", "margin: {34 mN·m|15 mN·m} = 2.3"],
                &[(B, "3.8")],
            )
            .open("stepper")
            .lacking("The circuit has no rod on it. Select the motor and put a load on its shaft: at a quarter of what it holds it still makes its turn at twelve turns a minute, and at half it stands still."),
            stage(
                "The finished blind",
                "The program keeps one number: where the rod is, in steps. To open half way it steps the difference, and then lets all four coils go: the gears hold the rod, and the motor takes nothing while it waits.",
                "The place asked for, in steps, less the place it is at.",
                &["half open: 0.5 × 7133 = 3566 steps", "motor.step(3566 − where)", "at rest, all four pins low: 0 mA"],
                &[(B, "4.16")],
            )
            .watch("design-blind")
            .open("stepper"),
        ],
    },
    Application {
        id: "arm-supply",
        title: "A servo arm that does not reset its board",
        brief: "An arm with a large servo is run by a board, and one 9 V block feeds them both. Whenever the arm moves, the program begins again. Find what gives way, by the figures, and feed the two so that it cannot.",
        hero: Hero::Part(|| PartKind::unit("MG996R")),
        stages: &[
            stage(
                "Read the fault before you mend it",
                "The arm twitches, and the serial monitor shows the first line of the program again and again. A program prints its first line when it begins: something starts the chip anew. A chip is started anew by its reset pin, or by a supply that falls below what it runs on. Nobody presses reset, so it is the supply.",
                "Write down what the chip needs, and look for the moment it does not have it: the program begins again some six times a second, each time the servo is asked to move.",
                &["the chip stops below 2.7 V", "it begins again 65 ms after its supply is back", "it falls each time the servo starts: the servo is what pulls it down"],
                &[(B, "4.17")],
            )
            .watch("mcu")
            .open("brownout"),
            stage(
                "What feeds the board",
                "The 9 V block goes to VIN. A regulator on the board makes 5 V of that, for the chip and for whatever is joined to the 5 V pin. It needs its input 1.1 V above its output, it passes 0.8 A at the most, and what it takes away it turns into heat.",
                "The headroom says how low the battery may fall. The heat is the voltage it takes away times the current.",
                &[
                    "V_IN ≥ 5 V + 1.1 V = 6.1 V",
                    "the board alone: 15 mA, and (9 V − 5 V) × 15 mA = 60 mW",
                    "at its limit: (9 V − 5 V) × 0.8 A = 3.2 W at the most, in a part the size of a fingernail",
                ],
                &[(B, "15.1"), (B, "15.6")],
            )
            .watch("regulator")
            .open("brownout"),
            stage(
                "What a servo takes as it starts",
                "A motor that stands still is nothing but the resistance of its winding. Only when it turns does it generate a voltage of its own that holds the current back. So a servo takes the most in the first moment of every move, and for as long as a load keeps it slow.",
                "Its sheet gives what it takes held still on 6 V: that is its winding. On 5 V the same winding takes five sixths of it.",
                &["R = {6 V|2.5 A} = 2.4 Ω", "on 5 V, standing: {5 V|2.4 Ω} = 2.1 A", "with an arm on its horn: more than 1 A for as long as it moves"],
                &[(B, "3.8")],
            )
            .watch("servo")
            .open("servo"),
            stage(
                "Where the two meet",
                "The regulator gives 5 V up to 0.8 A, and past that its voltage falls as far as it must to pass no more. The servo takes the more, the more voltage it has. Draw both on one sheet, voltage against current: where the two lines cross is where the circuit sits.",
                "On the line of the servo, find the voltage at which it takes just what the regulator passes.",
                &["the servo, standing: I = {V|2.4 Ω}", "the regulator: 0.8 A and no more", "they cross at 0.8 A × 2.4 Ω = 1.9 V, below the 2.7 V of the chip"],
                &[(B, "2.2")],
            )
            .open("brownout"),
            stage(
                "A capacitor carries a moment, and no more",
                "Every guide puts a large capacitor across a servo. It is a tank: it gives what the regulator cannot, and its voltage falls as it does. How long it lasts is a matter of counting.",
                "A capacitor that gives a current falls by that current times the time, over its capacitance. Turn that round for the time it lasts, and for the capacitor a whole move would ask for.",
                &[
                    "ΔV = {I × t|C}",
                    "470 µF, 1.3 A too much, 2.3 V to lose: t = {470 µF × 2.3 V|1.3 A} = 0.8 ms",
                    "for the 0.2 s of a move: C = {1.3 A × 0.2 s|2.3 V} = 0.11 F",
                ],
                &[(B, "15.3"), (B, "B.2")],
            )
            .watch("c-uses")
            .open("brownout"),
            stage(
                "One battery cannot be two",
                "Every source has some resistance inside, and loses the current times that resistance before anything reaches its terminals. A 9 V block has 1.5 Ω and is made for milliamperes. Four AA cells have 0.6 Ω and give amperes. The servo wants a source that is made for what it takes, and the board one that nothing else pulls at.",
                "What is left at the terminals is the voltage of the source less the current times what it has inside. How far it falls from no load to full load is its regulation.",
                &[
                    "the block at 0.8 A: 9 V − 0.8 A × 1.5 Ω = 7.8 V",
                    "four AA cells at 2 A: 6 V − 2 A × 0.6 Ω = 4.8 V, which a servo stands",
                    "2 A from the block: 9 V − 2 A × 1.5 Ω = 6 V, and empty in minutes",
                ],
                &[(B, "15.2")],
            )
            .watch("supply-kinds"),
            stage(
                "Keep them apart, and keep one ground",
                "The servo gets four cells of its own. Its signal still comes from pin 9 of the board, and a signal is a voltage against a ground: both have to measure it against the same one, so the two minus poles are joined. The two plus poles are not. A Schottky diode between the 5 V of the board and the servo lets nothing of the cells into the board, and keeps 0.4 V for itself where an ordinary diode keeps 0.7 V.",
                "Join the grounds, never the supplies, and count what the diode keeps.",
                &["grounds joined: the pulse is 5 V against the ground of both", "a 1N5822 at 1 A keeps 0.4 V", "the servo on its own cells: the 5 V of the board does not move"],
                &[(B, "16.2"), (B, "1.7"), (B, "13.7")],
            )
            .open("brownout"),
            stage(
                "The finished supply",
                "Click SW1 in the circuit: the servo runs on its own cells, the program begins once, and the horn goes from end to end. What is left is to say how long each battery lasts.",
                "Hours are the capacity over the current.",
                &[
                    "the board: {500 mAh|15 mA + 5 mA} = 25 h on its 9 V block",
                    "the servo, 0.5 A on average while it works: {2500 mAh|500 mA} = 5 h",
                    "the two together on the block: not at all",
                ],
                &[(B, "15.7")],
            )
            .watch("design-arm")
            .open("brownout"),
        ],
    },
    Application {
        id: "drone",
        title: "Four propellers for a drone of 1.2 kg",
        brief: "A small drone weighs 1.2 kg with its battery. Choose a motor, a propeller, a battery and a speed controller for each of its four arms so that it hovers at about half throttle, and work out how long it stays up.",
        hero: Hero::Part(|| PartKind::unit("A2212 1000KV")),
        stages: &[
            stage(
                "How much each propeller must lift",
                "To hover, the four propellers together push with exactly the weight. That is not enough to fly: to climb, to turn and to stand against wind a drone needs as much again in hand. So each propeller is chosen to lift, at full throttle, twice its share of the weight.",
                "Divide the weight by four for the hover, and double it for full throttle. A weight is a force: kilograms times 9.81 are newtons.",
                &["hover: {1200 g|4} = 300 g each", "full throttle: 2 × 300 g = 600 g each, or more", "300 g is 0.3 kg × 9.81 = 2.94 N"],
                &[(B, "4.11")],
            )
            .open("brushless"),
            stage(
                "What a propeller asks for",
                "A propeller pushes air down, and the air pushes it up. How hard goes with the square of its speed and the fourth power of its diameter. The power it takes goes with the cube of its speed and the fifth power of its diameter. Two numbers that a wind tunnel measures for its shape, one about a tenth and the other half of that, do the rest.",
                "Put the turns a second and the diameter in metres into the two laws. For the hover, turn the first one round.",
                &[
                    "thrust = C_T × ρ × n^2 × D^4",
                    "a 10 × 4.5, 0.254 m across: n = √({2.94 N|0.128 × 1.225 × 0.254^4}) = 67 turns a second",
                    "that is 4030 turns a minute",
                    "P = C_P × ρ × n^3 × D^5 = 0.052 × 1.225 × 67^3 × 0.254^5 = 20 W at the shaft",
                ],
                &[(B, "12.1")],
            )
            .open("brushless"),
            stage(
                "Speed for each volt: kV",
                "A motor that turns is a generator as well: it makes a voltage against the one that drives it, so much for each turn a minute. Its kV says that the other way round: turns a minute for each volt. What is left of the battery's voltage drives the current through the winding, and the current is the torque.",
                "Read kV, the resistance of the winding and the idle current off its sheet. The torque of an ampere follows from kV; the power at the shaft over the speed is the torque that is wanted.",
                &[
                    "A2212 of 1000 kV: 1000 turns a minute for each volt, 90 mΩ, 0.5 A idle",
                    "each ampere: {60|2π × 1000} = 9.55 mN·m",
                    "to hover: {20 W|2π × 67} = 48 mN·m",
                    "current: {48 mN·m|9.55 mN·m} + 0.3 A for itself = 5.4 A",
                ],
                &[(B, "3.8")],
            )
            .open("brushless"),
            stage(
                "Where the motor and the propeller meet",
                "Given more voltage the motor turns faster, the propeller asks for more torque, the current grows, and the winding takes more of the voltage away. It settles where what the motor gives is what the propeller takes. That point is found as a load line is: one curve for each, and where they cross.",
                "At the speed of the hover, add what the motor generates to what is lost on the way to it: that is the voltage it must be given, and its share of the battery is the throttle.",
                &[
                    "generated at 4030 turns a minute: 4.03 V",
                    "lost on the way: 5.4 A × 0.19 Ω = 1.0 V",
                    "it must be given 5.05 V: {5.05 V|11.0 V} = 46 % of the battery",
                    "all of the battery: 6880 turns a minute, 15 A and 870 g",
                ],
                &[(B, "2.2")],
            )
            .open("brushless"),
            stage(
                "The controller: a switch, not a tap",
                "A resistor that took the other 54 % of the battery away would burn more than the motor uses. A speed controller is never half on: it switches the battery on and off some thousands of times a second, and the motor takes the average. It gives the motor a share of the voltage, and takes from the battery that share of the current. And as a brushless motor has no brushes to do it, the same switches hand the current from winding to winding as the magnets pass.",
                "The current from the battery is the current of the motor times the share of the time it is switched on. The pulse that asks for that share is 1000 µs and as much of another 1000 µs.",
                &[
                    "I_battery = 0.46 × 5.4 A = 2.5 A",
                    "from the battery: 11.0 V × 2.5 A = 27 W, of which 20 W reach the air: 75 %",
                    "the pulse: 1000 µs + 0.46 × 1000 µs = 1460 µs",
                ],
                &[(B, "12.8"), (F, "7-4")],
            )
            .watch("servo")
            .open("brushless"),
            stage(
                "The battery: how far it sags, how long it lasts",
                "Four motors hang on one battery. It has to give their currents together without sagging below what its cells stand, and its capacity over what they take is the time in the air. A lithium pack is run down to a fifth of its charge and no further, or it does not last.",
                "Add the four currents and what the electronics take. The sag is that current times what the battery has inside; the time is four fifths of its capacity over the current.",
                &[
                    "hover: 4 × 2.5 A + 0.3 A = 10.3 A",
                    "sag: 10.3 A × 30 mΩ = 0.3 V",
                    "time: {0.8 × 2.2 Ah|10.3 A} = 0.17 h, which is 10 minutes",
                    "all four at full throttle: 53 A, and the battery falls to 9.5 V, the least its controllers allow",
                ],
                &[(B, "15.2")],
            )
            .watch("supply-kinds"),
            stage(
                "What is not wind is heat",
                "Hovering, each motor turns a quarter of what it is given into heat, and stays cool. At full throttle it is given 160 W and turns 60 W of them into heat: that is why its sheet allows it 12 A for a minute and no more. The controller turns the current squared times its 10 mΩ into heat, and its regulator burns whatever it takes off the voltage of the battery for the board.",
                "Heat is what goes in less what comes out. For a part that is cooled by air, the rise in temperature is the heat times so many degrees a watt.",
                &[
                    "hover: 27 W − 20 W = 7 W in each motor",
                    "full throttle: 161 W − 101 W = 60 W, and 60 W × 1.6 °C/W = 96 °C above the air",
                    "the controller at 15 A: (15 A)^2 × 10 mΩ = 2.3 W",
                ],
                &[(B, "12.7")],
            )
            .watch("heat")
            .open("brushless"),
            stage(
                "The finished arm",
                "One arm of the drone is on the bench: a board, the controller, the motor with its 10 × 4.5, and three lithium cells. The program arms the controller with three seconds of zero throttle, and follows the knob after that. Roll the knob until the motor pushes with 300 g: that is the hover.",
                "Read the pulse, the speed and the current off the two parts, and hold them against the sums.",
                &["the pulse: about 1460 µs", "the speed: about 4000 turns a minute", "from the battery: about 2.5 A, and four times that for the drone"],
                &[(B, "13.7")],
            )
            .watch("design-drone")
            .open("brushless")
            .lacking("Kislap has one arm on the bench, and no drone that flies. What holds four of them level is a program that reads a motion sensor some hundreds of times a second and corrects each motor: that is another application."),
        ],
    },
    Application {
        id: "radio-link",
        title: "A lamp that follows a knob, thirty metres away",
        brief: "A lamp at the gate is to follow a knob in the house, thirty metres away, with no wire between them. Choose a radio, its channel, its speed and its supply, wire it to a board, and say how far the two can be moved apart before the lamp stops following.",
        hero: Hero::Part(|| PartKind::unit("nRF24L01+")),
        stages: &[
            stage(
                "A band that needs no licence",
                "Most of the radio spectrum is let to somebody. A few bands are left free for small radios. The one from 2400 to 2483.5 MHz is free nearly everywhere, which is why Wi-Fi, Bluetooth and the small radio of every kit live in it. The nRF24L01+ divides it into channels one megahertz apart.",
                "Its channel n is at 2400 MHz plus n. Stay inside the band, and clear of the Wi-Fi channels in use: channels 1 to 11 end at 2473 MHz.",
                &["f = 2400 MHz + 76 × 1 MHz = 2476 MHz", "λ = {300|2476} m = 12.1 cm"],
                &[(F, "1-5"), (T, "1-5"), (F, "21-2")],
            )
            .watch("spectrum"),
            stage(
                "Four wires to a chip",
                "A board does not make radio waves. It tells a chip to, a byte at a time, over a bus of four wires: a clock, a wire for what the board says, a wire for what the chip says, and a wire that picks the chip. Every beat of the clock moves one bit each way, so every byte the board sends brings one back.",
                "A message begins when the select wire goes low. Its first byte is a command: read a register, write one, or take what is to be sent. Count the bytes, and the time follows from the clock.",
                &["one byte = 8 beats of the clock", "at 8 MHz: {8|8 000 000} s = 1 µs a byte", "nine bytes to send: 1 command + 9 = 10 bytes, 10 µs"],
                &[(F, "7-2"), (T, "21-8"), (T, "22-11")],
            )
            .watch("pins")
            .open("nrf-link"),
            stage(
                "What is in a packet",
                "The chip wraps what it is given: a byte of ones and noughts for the receiver to lock on to, the address of whoever it is for, nine bits that number the packet and say how long it is, the bytes themselves, and a check worked out from all of it. A receiver that finds another address, or a check that does not come out, drops the packet and says nothing.",
                "Add the bits up and divide by the speed. Here the knob, a count and two small numbers are nine bytes.",
                &["bits = 8 + 5 × 8 + 9 + 9 × 8 + 8 = 137", "at 1 Mbit/s: 137 µs in the air"],
                &[(T, "23-2"), (F, "11-8"), (T, "22-5")],
            )
            .watch("digital"),
            stage(
                "An answer for every packet",
                "The sender cannot hear whether it was heard. So the receiver answers every good packet at once with a short one of its own, and the sender waits for that. With no answer it sends the same packet again, up to fifteen times, and then gives up and tells the sketch. That is all the certainty there is on the air: it was answered, or it was not.",
                "The answer starts 130 µs after the packet ends. The wait has to be longer than the answer takes to come. The worst case is every try failing.",
                &[
                    "answer: 8 + 40 + 9 + 8 = 65 bits, 65 µs",
                    "a packet and its answer: 130 µs + 137 µs + 130 µs + 65 µs = 462 µs",
                    "sixteen tries with 500 µs after each: 16 × (137 µs + 500 µs) = 10.2 ms",
                ],
                &[(T, "22-4"), (F, "11-7")],
            )
            .watch("digital")
            .open("nrf-link"),
            stage(
                "What arrives thirty metres away",
                "What is sent thins out on its way. In empty space it loses 6 dB each time the distance doubles. Near the ground, with the reflection off it and whatever stands about, it loses more: about 8 dB for each doubling out of doors, which is an exponent of 2.7 where empty space has 2.",
                "What the first metre takes follows from the frequency. After it, ten times the exponent for every tenfold of the distance.",
                &["first metre: 20 log {4π × 2476 MHz|c} = 40.3 dB", "30 m: 40.3 dB + 27 × log 30 = 80.2 dB", "arrives: 0 dBm − 80.2 dB = −80.2 dBm"],
                &[(T, "14-11"), (F, "14-3"), (T, "14-9")],
            )
            .watch("linkbudget"),
            stage(
                "How much is to spare, and how to have more",
                "A receiver reads a packet only if it is stronger than the faintest it can read, and the slower the bits come, the fainter that is. What arrives above it is the margin. A margin is not spare: a person in the way takes a few decibels, and a wall more.",
                "Take the faintest it reads from what arrives. Then try the slowest speed, and see how far each reaches.",
                &[
                    "at 1 Mbit/s it reads down to −85 dBm: −80.2 − (−85) = 4.8 dB to spare",
                    "at 250 kbit/s, down to −94 dBm: 13.8 dB to spare",
                    "at 1 Mbit/s: log d = {85 − 40.3|27} = 1.66, and d = 45 m",
                    "at 250 kbit/s: log d = {94 − 40.3|27} = 1.99, and d = 97 m",
                ],
                &[(T, "14-12"), (T, "24-12"), (F, "9-5")],
            )
            .watch("linkbudget")
            .open("nrf-link"),
            stage(
                "Its supply: 3.3 V, and no more",
                "The chip is made for 1.9 to 3.6 V, and the 5 V of the board ends it. A regulator makes 3.3 V of the 5 V and turns the rest into heat. At a million bits a second the radio takes 13.1 mA while it listens, and 11.3 mA for the moment a packet goes out. That is little, but it comes in bursts, and a capacitor right at its pins keeps the voltage still through them. The radio with an amplifier takes ten times as much: more than the 3.3 V pin of a small board gives.",
                "What the regulator burns is what it takes away times the current. Hold what the radio takes against what feeds it.",
                &["the regulator drops 5 V − 3.3 V = 1.7 V", "listening: 1.7 V × 13.1 mA = 22 mW of heat", "with an amplifier: 115 mA, against the 50 mA of a 3.3 V pin"],
                &[(B, "15.6"), (B, "15.3")],
            )
            .watch("supply-kinds")
            .open("nrf-link"),
            stage(
                "The finished link",
                "Two boards, each with its radio on the four wires of its bus and on a regulator of its own. The first reads its knob ten times a second and sends nine bytes. The second answers each packet and makes its lamp as bright as the knob says. The light of the first is on for as long as the answers come.",
                "Run it and turn the knob. Then move the second radio away until the link breaks. Read off each radio what it has to spend, and hold that against the sums.",
                &["at 30 m: about −80 dBm arrives, 5 dB more than it needs", "at 45 m the answers stop: all 85 dB are spent", "for a lamp that must not fail: 250 kbit/s, and 14 dB to spare"],
                &[(F, "9-7"), (F, "21-8")],
            )
            .watch("design-link")
            .open("nrf-link")
            .lacking("The two sketches that come with Kislap send a million bits a second. For 250 kbit/s, change BITRATE1MBPS to BITRATE250KBPS in both and compile them again, which needs the Arduino IDE on the computer."),
        ],
    },
    Application {
        id: "lora-field",
        title: "A tank in a field, read three kilometres away",
        brief: "The level of a water tank in a field is to be read at the house every ten minutes. The house is three kilometres away, there is no mains at the tank and no network to pay for. Choose a radio that reaches, decide how slowly it has to send, and work out how long two cells last it.",
        hero: Hero::Part(|| PartKind::unit("Ra-02")),
        stages: &[
            stage(
                "Why the radio of the board will not do",
                "The Wi-Fi of a board sends millions of bits a second, and a receiver that takes bits in that fast needs a strong signal: it reads down to about −75 dBm, which is gone after a hundred metres. Sending slowly is the other end of the same bargain. Each halving of the speed lets the receiver listen to half as wide a band, with half the noise in it, and that is 3 dB.",
                "Count how many times slower the one is than the other. Ten times slower is 10 dB less noise to read through.",
                &["54 Mbit/s down to 5.5 kbit/s is 10 000 times slower", "10 log 10 000 = 40 dB"],
                &[(T, "1-6"), (F, "1-6"), (F, "21-1")],
            )
            .watch("noise"),
            stage(
                "A chirp for every symbol",
                "LoRa does not switch its carrier between two notes. Each symbol is a chirp: a tone that sweeps across the whole band, and where in the sweep it begins says which symbol it is. A receiver that knows the sweep finds a chirp where it could find nothing else, because noise does not sweep.",
                "A symbol lasts two to the power of the spreading factor, over the bandwidth. Each step of the spreading factor doubles it.",
                &["T = {2^SF|BW}", "SF 7: {128|125 kHz} = 1.02 ms", "SF 12: {4096|125 kHz} = 32.8 ms"],
                &[(F, "11-5"), (T, "9-2")],
            )
            .watch("lora-chirp")
            .bench("lora"),
            stage(
                "Under the noise",
                "Noise is everywhere: −174 dBm in every hertz at room temperature. A band of 125 kHz lets in 125 000 times that, and the receiver adds 6 dB of its own. An ordinary radio needs its signal well above the noise. A chirp is found below it: 7.5 dB below at a spreading factor of 7, and 2.5 dB further for each step.",
                "Work out the noise of the band, then take what the spreading factor reaches below it.",
                &["noise = −174 dBm + 10 log 125 000 + 6 dB = −117 dBm", "SF 7 reads down to −117 − 7.5 = −124.5 dBm", "SF 12 reads down to −117 − 20 = −137 dBm"],
                &[(F, "9-5"), (T, "1-7")],
            )
            .watch("noise"),
            stage(
                "What three kilometres take",
                "A lower frequency loses less over the first metre, which is why this radio is at 433 MHz and not at 2.4 GHz. After that the way takes ten times its exponent for every tenfold of the distance. Over an open field near the ground the exponent is about 2.7. Between houses it is 3.5 or more, and that changes everything.",
                "The first metre from the frequency, the rest from the distance and the place. Do it for the field, and for a town.",
                &[
                    "first metre: 20 log {4π × 433 MHz|c} = 25.2 dB",
                    "field: 25.2 dB + 27 × log 3000 = 119.1 dB",
                    "town: 25.2 dB + 35 × log 3000 = 146.9 dB",
                    "arrives over the field: 17 dBm − 119.1 dB = −102.1 dBm",
                ],
                &[(T, "14-11"), (T, "14-9"), (F, "14-3")],
            )
            .watch("propagation"),
            stage(
                "Which spreading factor",
                "Over the field, what arrives is 22 dB above what a spreading factor of 7 can read: the fastest setting will do, with room for rain, for a tree and for an antenna that leans. Between houses the same three kilometres leave −130 dBm, and only the slow settings read that. The place decides, and the margin is what is asked of it.",
                "Take the faintest each spreading factor reads from what arrives. Ten decibels to spare is a link that holds.",
                &[
                    "field, SF 7: −102.1 − (−124.5) = 22.4 dB to spare",
                    "town: 17 dBm − 146.9 dB = −129.9 dBm",
                    "town, SF 10 reads to −132 dBm: 2.1 dB to spare",
                    "town, SF 12 reads to −137 dBm: 7.1 dB to spare",
                ],
                &[(T, "14-12"), (T, "24-12")],
            )
            .watch("linkbudget")
            .open("lora-link"),
            stage(
                "What slow costs",
                "A packet at a spreading factor of 12 is in the air twenty-four times as long as at 7, and the radio takes 87 mA for all of that time. Whatever reaches further is paid for from the battery, and in a band that is shared, with time that others cannot use.",
                "Count the symbols of a packet of ten bytes, times what one lasts. Averaged over the ten minutes between two readings, the current of that moment is what the cells see.",
                &[
                    "SF 7: 40.25 symbols × 1.02 ms = 41 ms",
                    "SF 12: 30.25 symbols × 32.8 ms = 991 ms",
                    "SF 7, every 600 s: 87 mA × {0.041 s|600 s} = 0.006 mA",
                    "SF 12: 87 mA × {0.991 s|600 s} = 0.14 mA",
                ],
                &[(F, "11-5"), (T, "9-7")],
            )
            .watch("lora-chirp")
            .open("lora-link"),
            stage(
                "How long two cells last",
                "Between two readings everything sleeps: the radio on a fifth of a microampere, the board on a few. What is left is the moment the board is awake to measure, and the moment the radio sends. The cells are run down by the average of all of it.",
                "Add the averages: the board awake for 0.3 s at 25 mA, the packet, and 0.01 mA asleep. Divide what the cells hold by the sum.",
                &[
                    "awake: 25 mA × {0.3 s|600 s} = 0.0125 mA",
                    "at SF 7: 0.0125 + 0.006 + 0.01 = 0.029 mA",
                    "{2500 mAh|0.029 mA} = 86 000 h: the cells are old before they are empty",
                    "at SF 12: 0.0125 + 0.14 + 0.01 = 0.17 mA, and {2500 mAh|0.17 mA} = 15 000 h, twenty months",
                ],
                &[(F, "21-8"), (F, "21-3")],
            )
            .watch("supply-kinds"),
            stage(
                "The antenna, and the wires",
                "A wire a quarter of a wave long, standing over the board as its ground, is the simplest antenna there is, and the spring on this radio is that wire wound up. Without an antenna, what the amplifier makes cannot leave and comes back into it. The radio is for 3.3 V altogether, its supply and every pin: a board of 3.3 V speaks to it as it is.",
                "A wavelength is the speed of light over the frequency. A quarter of it is the wire.",
                &["λ = {300|433} m = 69.3 cm", "{λ|4} = 17.3 cm of wire"],
                &[(T, "15-13"), (F, "14-1")],
            )
            .watch("monopole"),
            stage(
                "The finished link",
                "Two boards with a radio each. The first sends a line of text every two seconds and says how long it was in the air. The second prints it, with how strong it came in and how far it stood from the noise. A knob on each chooses the spreading factor.",
                "Run it. Put the second radio three kilometres off, and then thirty. Then turn both knobs up, and hold what the boards print against the sums.",
                &[
                    "3 km over the field: −102 dBm, as worked out",
                    "30 km: −129 dBm, 12 dB under the noise, where SF 7 reads to 7.5 dB under it",
                    "SF 12 reads to 20 dB under it, and takes 991 ms for ten bytes",
                ],
                &[(F, "9-7"), (T, "14-12")],
            )
            .watch("design-tank")
            .open("lora-link")
            .lacking("The radios of Kislap stand on smooth ground, and the way between two of them is a sum: what the place takes, and behind the horizon what the curve of the earth takes. A hill and a wet wood are not in it, and neither is the rule of a country for how long a radio may send in an hour."),
        ],
    },
    Application {
        id: "web-lamp",
        title: "A lamp switched from a phone",
        brief: "A lamp in a room is to be switched from any phone in the house, with no app and no wire: only a page with two buttons. Choose the board, say what address its page has and what a press of a button sends, how far from the router the board may stand, and what it takes from its supply.",
        hero: Hero::Part(|| crate::examples::esp("ESP32-C3-SuperMini", "esp-web")),
        stages: &[
            stage(
                "A board with a radio of its own",
                "An ESP32-C3 is a computer and a Wi-Fi radio in one chip, on a board the size of a thumbnail. Its pins are at 3.3 V where those of an Arduino are at 5 V, and 5 V on one of them ends the chip. A light on a pin has its resistor worked out for that voltage.",
                "The resistor takes what the LED leaves of the 3.3 V.",
                &["I = {3.3 V − 1.9 V|220 Ω} = 6.4 mA", "the most a pin stands: 3.6 V"],
                &[(B, "1.16")],
            )
            .watch("esp32")
            .open("esp-blink"),
            stage(
                "An address on the network",
                "The router of a house gives every device that joins it an address of four numbers. The first three name the network and are the same for all of them; the last is the device. Whoever is on the same network and knows the address of the board can ask it for something.",
                "Count what the last number can be: 256, less the two that are kept back.",
                &["2^8 − 2 = 254 devices on one network", "the phone: 192.168.1.23, the board: 192.168.1.57"],
                &[(F, "12-1"), (T, "21-10")],
            )
            .open("esp-web"),
            stage(
                "A server waits, a client asks",
                "The board is a server: it listens at port 80, the door at which web pages are asked for, and does nothing until somebody asks. The browser of the phone is a client: it asks in a line of plain text, and the board answers with a line that says how it went, and the page after it. Then the two part. Every asking is a new one.",
                "Read what is asked and what is answered as the text it is.",
                &["asked: GET /on HTTP/1.1", "answered: HTTP/1.1 303 See Other, with the way back to the page", "asked again: GET / HTTP/1.1, and answered: 200 OK, with the page"],
                &[(F, "15-1"), (T, "21-5"), (T, "21-3")],
            )
            .open("esp-web"),
            stage(
                "A page is text, and text is bytes",
                "The page is not kept anywhere. The sketch writes it afresh for every asking, line by line: some six hundred letters that say what stands where, with the word on or off put in as the light is. Each letter is a byte, and bytes are what goes through the air.",
                "Bits are bytes times eight, and the time is the bits over the speed.",
                &["600 letters × 8 = 4800 bits", "at 1 Mbit/s, the slowest Wi-Fi there is: {4800|1 000 000} s = 4.8 ms"],
                &[(T, "22-2"), (F, "15-2")],
            )
            .open("esp-web"),
            stage(
                "How far from the router",
                "Wi-Fi is at 2.4 GHz, and a house is a hard place for it: every wall takes its share, and what is left arrives by more than one way. Indoors the loss grows by about 35 dB for every tenfold of the distance, where empty space has 20. And the faster the bits, the stronger the signal has to be.",
                "The loss over the first metre, then 35 times the logarithm of the metres. What is sent, less the loss, is what arrives.",
                &[
                    "first metre: 20 log {4π × 2437 MHz|c} = 40.2 dB",
                    "20 m through a house: 40.2 dB + 35 × log 20 = 85.7 dB",
                    "arrives: 20 dBm − 85.7 dB = −65.7 dBm",
                    "at 54 Mbit/s it reads down to −75 dBm: −65.7 − (−75) = 9.3 dB to spare",
                ],
                &[(F, "21-1"), (T, "14-11"), (T, "14-12")],
            )
            .watch("linkbudget"),
            stage(
                "What it takes from its supply",
                "A radio that listens all the time takes current all the time: about 80 mA for this board, with bursts of 350 mA for the moments it sends. The regulator on the board makes its 3.3 V from the 5 V of the plug and turns the difference into heat. A lamp on a plug does not mind. One that runs on a battery does.",
                "Heat is what the regulator drops times the current; hours are the capacity over the current.",
                &["(5 V − 3.3 V) × 80 mA = 136 mW of heat", "a burst: 350 mA, of the 500 mA a USB plug gives", "on a power bank: {10 000 mAh|80 mA} = 125 h"],
                &[(B, "15.6"), (F, "21-8")],
            )
            .watch("supply-kinds"),
            stage(
                "The finished lamp",
                "The board joins the Wi-Fi, says its address on its serial port and serves its page. Each of the two buttons of the page is a link, to /on and to /off: the board switches GPIO 4 and sends the browser back to the page, which now says what the light is. For a lamp on the mains, the pin goes to a relay board in place of the LED.",
                "Open the page, press its buttons, and read what the serial port says of each asking.",
                &["LED1: {3.3 V − 1.9 V|220 Ω} = 6.4 mA", "a press: two askings, one that switches and one for the page", "a lamp on the mains: a relay board on GPIO 4"],
                &[(B, "13.7"), (F, "15-1")],
            )
            .watch("design-page")
            .open("esp-web")
            .lacking("In Kislap the Wi-Fi of the place lets any name and any password in, gives the board the address 10.77.0.11, and the page opens in the browser of this computer. On a board of your own, the name and the password of your Wi-Fi go into the first lines of the sketch, and the phone has to be on the same network."),
        ],
    },
    Application {
        id: "broker-pair",
        title: "A switch and a lamp that do not know each other",
        brief: "A switch in one room is to work a lamp in another, and tomorrow a phone and a second switch are to work the same lamp, without the lamp being told about any of them. Choose how the boards find each other, what is sent, and what becomes of a board that comes late or drops off the network.",
        hero: Hero::Sign(Icon::Link),
        stages: &[
            stage(
                "Each to each does not grow",
                "A switch that sends straight to the lamp has to know the address of the lamp, and the lamp has to be told of everything that may switch it. With every device that is added, every other one has to be told. The pairs grow with the square of the number of devices.",
                "Count the pairs among so many devices, and the links to one broker.",
                &["pairs = {n × (n − 1)|2}", "10 devices: {10 × 9|2} = 45 pairs", "through a broker: 10 links, and one address to know"],
                &[(T, "21-9"), (T, "21-10")],
            )
            .open("esp-mqtt"),
            stage(
                "A topic is a name, not an address",
                "Everything connects to one broker. Whoever has something to say publishes it on a topic, which is a name with strokes in it, like a path. Whoever wants to hear it subscribes to that name. The broker hands each message to all who subscribed, and the two ends never learn of each other.",
                "Write the topics down before any code: who publishes on which, and who subscribes.",
                &[
                    "kislap/lamp/set: the switch publishes, the lamp subscribes",
                    "kislap/lamp/state: the lamp publishes, the switch subscribes",
                    "kislap/lamp/online: the lamp says yes, and the broker says no for it",
                ],
                &[(F, "11-8"), (T, "21-3")],
            )
            .open("esp-mqtt"),
            stage(
                "What a message costs",
                "A message of MQTT is small: two bytes that say what it is and how long, two for the length of the topic, the topic itself, and what is said. That is why it suits a small chip and a poor network. Under it the network wraps every packet once more.",
                "Add up the bytes of one message, then the forty of the two layers under it.",
                &["\"toggle\" on kislap/lamp/set: 2 + 2 + 15 + 6 = 25 bytes", "with TCP and IP: 25 + 20 + 20 = 65 bytes", "65 × 8 = 520 bits: 0.52 ms at 1 Mbit/s"],
                &[(T, "23-2"), (F, "11-3")],
            )
            .open("esp-mqtt"),
            stage(
                "A message that is kept, and a last will",
                "A board that comes late has missed what was said before it came. So the lamp publishes its state as a message to be kept: the broker hands the last one to whoever subscribes later. And when the lamp connects it leaves a last will with the broker, to be published in its name should it drop off without a goodbye.",
                "Say for each topic whether its last message is kept, and what the will says.",
                &[
                    "kislap/lamp/state, kept: on or off, for whoever comes later",
                    "kislap/lamp/online, kept: yes, for as long as the lamp is there",
                    "the will: no, published by the broker once the lamp is gone",
                ],
                &[(F, "11-8"), (T, "22-4")],
            )
            .open("esp-mqtt"),
            stage(
                "Are you still there?",
                "A connection on which nothing is said may be alive or dead, and neither end can tell. So a board promises the broker a sign of life within so many seconds, and sends a tiny message when it has nothing else to say. A broker that hears nothing for one and a half times that long takes the board for gone, and publishes its will.",
                "One and a half times the promised interval is the longest a dead board goes unnoticed.",
                &["the library promises a sign of life every 15 s", "noticed after 1.5 × 15 s = 22.5 s at the most", "the sign of life itself: 2 bytes"],
                &[(T, "23-2"), (F, "11-7")],
            )
            .open("esp-mqtt"),
            stage(
                "With no network at all",
                "Where there is no router, two boards of this family still talk. Each has an address of six bytes burnt into its radio, and ESP-NOW sends a frame of up to 250 bytes straight to such an address, or to everybody who listens. Nothing is kept and nothing is handed on, and a third device cannot join in later without being told of. It is the pair again, without the wire.",
                "Hold the two ways against each other by what each needs and what each gives.",
                &["ESP-NOW: no router, 250 bytes a frame, 6 bytes of address", "MQTT: a router and a broker, and any number of listeners"],
                &[(F, "21-2"), (T, "23-12")],
            )
            .open("esp-now"),
            stage(
                "The finished pair",
                "Two boards, and the broker of the place. A click on SW1 makes the second board publish toggle. The first hears it, switches LED1 and publishes what its lamp now is, and the second lights LED2 to match. Open the broker and publish on, off or toggle yourself: the lamp obeys you as it obeys the button. Press Reset on the first board, and the broker speaks its will.",
                "Follow one press through the topics, in the list the broker keeps.",
                &["a press: \"toggle\" on kislap/lamp/set", "the lamp answers: \"on\" on kislap/lamp/state, kept", "three devices, three links, and no address but the broker's"],
                &[(F, "15-1"), (T, "21-10")],
            )
            .watch("design-broker")
            .open("esp-mqtt")
            .lacking("In Kislap the broker is part of the Wi-Fi of the place. On your own bench it is a program such as Mosquitto on a computer of the network, or a broker on the internet, and its address goes into the sketch. A broker on the internet is open to everybody unless it asks for a name and a password."),
        ],
    },
    Application {
        id: "net-clock",
        title: "A clock that sets itself",
        brief: "A clock on a shelf is to show the hour of Manila to the second and never be set by hand, after a power cut either. Say where a chip gets the hour from, how wrong it goes between two askings, and how the figures get onto a small display over two wires.",
        hero: Hero::Sign(Icon::Clock),
        stages: &[
            stage(
                "A chip counts, it does not know",
                "A chip has no idea what day it is. It has a counter that a crystal steps on, and when its supply comes it begins at nought. Computers agreed long ago to count the seconds since the first moment of 1970, and a date is that count turned into a calendar. Kept in four bytes with a sign, the count runs out in January 2038.",
                "The largest count that four bytes with a sign hold, in years.",
                &["2^31 − 1 = 2 147 483 647 s", "{2 147 483 647|31 556 952} = 68.05 years after 1970"],
                &[(B, "14.9")],
            )
            .open("esp-time"),
            stage(
                "How wrong a crystal goes",
                "The crystal of such a board is good to about twenty parts in a million: it may be that much fast or slow, and more when it is warm. That sounds like nothing. Over a day it is nearly two seconds, and over a month nearly a minute. A clock that is to stay right has to be put right again and again.",
                "The drift is the share that the crystal is off, times the time that passes.",
                &["a day: 86 400 s × {20|1 000 000} = 1.7 s", "a month: 30 × 1.7 s = 51 s", "between two askings an hour apart: 3600 s × {20|1 000 000} = 0.07 s"],
                &[(B, "14.9")],
            )
            .watch("crystal-kinds"),
            stage(
                "Asking a server for the hour",
                "On the network there are servers that keep the time of atomic clocks. A board asks one, and the answer takes a little while to come: when it arrives it is already old. So the board notes when it asked and when the answer came, and takes half of the trip as the age of the answer.",
                "The answer is taken to be half the trip old.",
                &[
                    "asked at 0 ms, answered at 60 ms: the trip took 60 ms",
                    "the answer is taken to be {60 ms|2} = 30 ms old",
                    "had one way taken 40 ms and the other 20 ms: 10 ms wrong, and never more than half the trip",
                ],
                &[(F, "15-2"), (T, "21-3")],
            )
            .open("esp-time"),
            stage(
                "The hour of a place",
                "The servers give one time for the whole world, that of Greenwich. A place adds its own offset: Manila is eight hours ahead all the year round, and has no summer time. The sketch says that once, in seconds, and every date it asks for afterwards is that of Manila.",
                "The offset in seconds is the hours times 3600.",
                &["8 × 3600 s = 28 800 s", "noon in Greenwich is eight in the evening in Manila", "configTime(8 * 3600, 0, \"pool.ntp.org\")"],
                &[(F, "15-1")],
            )
            .open("esp-time"),
            stage(
                "A display on two wires",
                "The small display has 128 by 64 points, and each of them is one bit: lit or dark. The board sends the whole picture over two wires, a clock and a wire for the data, to the address the display answers to. On this family any two pins can be those wires: the sketch names them.",
                "The bits of a picture, with the ninth bit that answers every byte, over the speed of the bus.",
                &["128 × 64 = 8192 points, which is 1024 bytes", "on the wires: 1024 × 9 = 9216 bits", "at 400 kHz: {9216|400 000} s = 23 ms a picture"],
                &[(F, "7-2"), (T, "21-8")],
            )
            .watch("i2c-oled")
            .open("esp-oled"),
            stage(
                "3.3 V on both sides",
                "The wires of this bus are held up to the supply by two resistors on the display, and whoever speaks only ever pulls them down. So they rise to whatever the display is supplied with. Supplied with 5 V they would rise to 5 V, which the pins of this chip do not stand: the display takes its supply from the 3V3 pin.",
                "The current through one of those resistors while its wire is held low, and what the display takes.",
                &["a resistor of 4.7 kΩ held low: {3.3 V|4.7 kΩ} = 0.7 mA", "the display with half its points lit: about 10 mA", "the 3V3 pin gives 500 mA"],
                &[(B, "13.7")],
            )
            .open("esp-oled"),
            stage(
                "The finished clock",
                "The board joins the Wi-Fi, asks for the hour, and draws the time of Manila in large figures once a second, with the date over it and a bar that fills with the seconds. Take the wire off VCC and the display goes dark; put it back and press Reset, and it is drawn on again. After a power cut it asks for the hour anew. Nobody sets it.",
                "Select DS1 to see the display large, and read the serial port of U1.",
                &["a picture a second: 23 ms of every 1000 ms on the bus", "the drift between two askings an hour apart: 0.07 s"],
                &[(T, "22-11"), (F, "15-1")],
            )
            .watch("design-clock")
            .open("esp-oled")
            .lacking("In Kislap the hour comes from the clock of this computer, with or without the internet, and the answer of the server takes no time at all. When to ask again is left to the library, which does so once an hour."),
        ],
    },
    Application {
        id: "mains-dimmer",
        title: "A dimmer for a lamp on the mains",
        brief: "A lamp of 40 W on the 220 V of the wall is to be dimmed by a knob, from full down to a glow, without a resistor that would have to burn off what the lamp does not get. Choose the switch, say when in each half wave it is to close, and work out the parts that decide it.",
        hero: Hero::Part(|| PartKind::unit("BT136-600E")),
        stages: &[
            stage(
                "Why not a resistor",
                "A resistor in series dims a lamp by taking part of the voltage, and what it takes times the current is heat in the resistor. To leave a lamp of 40 W a quarter of its power, the resistor burns as much as the lamp still gets, all the time, in a box in the wall.",
                "Take the lamp as the resistance it has when it is hot, and halve its voltage.",
                &[
                    "the lamp: {40 W|220 V} = 0.18 A",
                    "its resistance, hot: {(220 V)^2|40 W} = 1210 Ω",
                    "at half the voltage: {(110 V)^2|1210 Ω} = 10 W in the lamp",
                    "and in the resistor: 110 V × {110 V|1210 Ω} = 10 W of heat",
                ],
                &[(B, "17.1")],
            )
            .watch("heat"),
            stage(
                "A switch that stays closed by itself",
                "A thyristor is a switch with a gate. A short pulse of current into the gate closes it, and it then stays closed for as long as current flows through it, with about a volt across it. It opens by itself when the current falls to nothing, which on the mains happens at the end of every half wave. A TRIAC is two of them back to back, one for each half.",
                "Hold what the lamp takes against what the TRIAC is made for, and work out the heat of the volt it keeps.",
                &["BT136-600E: 4 A, 600 V, closed by 5 mA into its gate", "the peak of the mains: 220 V × √(2) = 311 V", "heat: 1.4 V × 0.18 A = 0.25 W"],
                &[(B, "17.2"), (B, "17.3"), (B, "17.11")],
            )
            .open("dimmer"),
            stage(
                "Brightness is where in the wave it closes",
                "Closed at the start of each half wave, the TRIAC gives the lamp all of it. Closed half way, at the peak, it gives the lamp the second half of each: half the power. Closed late, a sliver. Nothing is burnt off. For the part of the wave the lamp does not get, no current flows at all.",
                "The share of the power for the angle at which it closes, counted from the start of the half wave.",
                &[
                    "a half wave: {1|2 × 60 Hz} = 8.33 ms, which is 180°",
                    "share = 1 − {α|180°} + {sin 2α|2π}",
                    "closed at 90°, 4.17 ms in: half, 20 W",
                    "closed at 135°, 6.25 ms in: 9 %, 3.6 W",
                ],
                &[(B, "17.5")],
            )
            .open("dimmer"),
            stage(
                "What closes it: a capacitor and a DIAC",
                "The gate wants a short, firm pulse, at a moment the knob chooses. A capacitor fills through the knob from the start of each half wave. A DIAC between the capacitor and the gate passes nothing until it has 32 V across it. Then it gives way all at once, and empties the capacitor into the gate.",
                "What the capacitor holds at 32 V, against what the gate needs.",
                &[
                    "DB3: gives way at 32 V, either way round",
                    "the capacitor then holds {1|2} × 100 nF × (32 V)^2 = 51 µJ",
                    "the gate needs 5 mA at about 1 V for 50 µs: 5 mA × 1 V × 50 µs = 0.25 µJ",
                ],
                &[(B, "17.10"), (B, "17.9")],
            )
            .open("dimmer"),
            stage(
                "The knob sets the moment",
                "How fast the capacitor fills is the resistance in its way times its capacitance. With the knob at nothing only R1 is left, and the capacitor follows the mains almost at once: it fires as soon as the mains itself has passed 32 V. With more of the knob in its way the capacitor lags, and reaches 32 V later in the half wave. It still gets there, because the mains that fills it rises to ten times that.",
                "The time constant at each end of the knob, against the 8.33 ms of a half wave; and the most that R1 lets into the gate.",
                &[
                    "knob at nothing: 4.7 kΩ × 100 nF = 0.47 ms",
                    "knob all in: 254.7 kΩ × 100 nF = 25 ms, three half waves long",
                    "R1 at the peak: {311 V|4.7 kΩ} = 66 mA, and no more ever reaches the gate",
                ],
                &[(B, "17.11"), (B, "17.10")],
            )
            .open("dimmer"),
            stage(
                "What a dimmer does to its neighbours",
                "A current that is switched on in the middle of a wave rises in a millionth of a second. Such an edge is a burst of radio, a hundred and twenty times a second, into the wiring of the house: an old radio near by buzzes. A dimmer that is sold has a coil and a capacitor to round the edge off. And a lamp whose filament is cold has about a tenth of its resistance: the first half wave is the hardest on the switch.",
                "What the cold lamp takes, against the surge the TRIAC stands.",
                &["cold: {1210 Ω|10} = 121 Ω", "switched on at the peak: {311 V|121 Ω} = 2.6 A for a moment", "the BT136 stands 25 A for one half wave"],
                &[(B, "17.4")],
            )
            .open("dimmer"),
            stage(
                "The finished dimmer",
                "The lamp, the TRIAC, the knob with its resistor, the capacitor and the DIAC, on the 220 V of the wall. Turn RV1: the trace across the TRIAC shows the part of each half wave that the lamp does not get, and the lamp is as bright as the rest. The same circuit works a fan or a soldering iron. It does not work an LED lamp, whose electronics take their current in a way of their own.",
                "Read what the lamp takes at three places of the knob, and hold it against the share of the wave it is given.",
                &["knob at nothing: the lamp takes 39 W of its 40 W", "knob half in: 28 W", "knob all in: 6 W, a glow"],
                &[(B, "17.11")],
            )
            .watch("design-mains")
            .open("dimmer")
            .lacking("The mains kills, and so does a dimmer on a breadboard: all of this circuit is at 220 V, its knob included. Build this one in Kislap, and buy the one for the wall."),
        ],
    },
    Application {
        id: "robot-drive",
        title: "Two wheels for a small robot",
        brief: "A robot the size of a shoe is to drive forwards and backwards on two wheels, turn on the spot, and go slowly when it is told to. It has a board, two of the yellow gear motors, and two lithium cells. Choose what stands between the board and the motors, and say how fast it goes and how long the cells last.",
        hero: Hero::Part(|| PartKind::unit("TT 1:48")),
        stages: &[
            stage(
                "What a pin cannot do",
                "The yellow gear motor of every robot kit takes 0.16 A with nothing on its wheel and 1.5 A when it is held, and a pin of a board gives 0.02 A. Something has to stand between them that the pin only tells, and that passes the current of the motor from a supply of the motor's own.",
                "Hold what the motor takes against what a pin gives.",
                &["running free: {160 mA|20 mA} = 8 times what a pin gives", "held still: {1.5 A|20 mA} = 75 times"],
                &[(B, "3.7")],
            )
            .watch("q-switch")
            .open("motor"),
            stage(
                "Speed is a share of the time",
                "A motor goes by what its voltage is on average. Switched on and off five hundred times a second, it gets the supply for a share of the time, and turns as if it had that share of the voltage. That holds for a motor that works. One that runs free coasts through the gaps, and loses less of its speed than the share says.",
                "The share is the number given to analogWrite over 255; the average is that share of the voltage.",
                &["analogWrite(9, 160): {160|255} = 63 % of the time", "working hard: 0.63 × 5.8 V = 3.7 V on average", "running free in Kislap: 164 turns a minute, where full is 194"],
                &[(F, "7-4")],
            )
            .watch("pwm-adc")
            .open("motor"),
            stage(
                "Both ways: four switches",
                "To turn a motor back, its two wires change places. Four switches do that without a hand: two of them, crosswise, send the current one way through the motor, and the other two send it back. Both lower ones together join the two ends of the motor, which brakes it. Two on the same side would join the supply to ground, and the chip sees to it that this cannot be asked for.",
                "Write down what the two inputs of one bridge ask for.",
                &["IN1 high, IN2 low: one way", "IN1 low, IN2 high: the other way", "both the same: the two ends joined, and the wheel braked"],
                &[(B, "4.16")],
            )
            .watch("h-bridge")
            .open("bridge"),
            stage(
                "What the bridge keeps",
                "The switches of an L298N are transistors of the older kind, and two of them are always in the way of the current. Together they keep 1.5 V at a small motor and 2.6 V at an ampere. That is why a motor made for 6 V is given two lithium cells, 7.4 V, and not four AA cells. What the bridge keeps, times the current, is heat in the bridge.",
                "The supply less what the bridge keeps is what the motor gets; the heat is what it keeps times the current.",
                &[
                    "7.4 V − 1.5 V = 5.9 V for a motor that takes 0.16 A",
                    "heat for the two motors: 2 × 1.5 V × 0.16 A = 0.48 W",
                    "and the board of the bridge for itself: 7.4 V × 38 mA = 0.28 W",
                ],
                &[(B, "12.7"), (B, "3.8")],
            )
            .watch("heat")
            .open("bridge"),
            stage(
                "How fast, and how far it turns",
                "A wheel rolls its own rim along the floor with every turn. So the speed of the robot is the turns of the wheel in a second times the length of the rim. To turn on the spot the two wheels run against each other, and each rolls along a circle whose width is the distance between them.",
                "The rim is pi times the width of the wheel; the speed is turns a second times the rim.",
                &[
                    "a wheel of 65 mm: π × 65 mm = 204 mm a turn",
                    "at 194 turns a minute: {194|60} × 0.204 m = 0.66 m/s",
                    "once round on the spot, wheels 13 cm apart: π × 13 cm = 41 cm for each wheel, two turns",
                ],
                &[(B, "4.11")],
            )
            .open("robot"),
            stage(
                "The cells",
                "Two lithium cells in a row give 7.4 V, and hold about two ampere-hours. Driving, the two motors, the bridge and the board take a third of an ampere from them. Held against a wall, each motor takes its 1.5 A, and the cells and the bridge get warm: a robot that pushes at something is switched off by its program.",
                "The hours are the capacity over the current.",
                &["driving: 2 × 0.16 A + 0.04 A = 0.36 A", "{2000 mAh|360 mA} = 5.6 h", "held against a wall: 2 × 1.5 A = 3 A, for a moment and no longer"],
                &[(B, "15.2")],
            )
            .watch("supply-kinds"),
            stage(
                "One ground",
                "A pin that says high says it against its own ground, and the bridge reads it against its own. Only when the two grounds are joined do they mean the same thing. The two supplies stay apart: the cells feed the motors, the cable feeds the board, and the one wire they share is the ground.",
                "Hold what a pin gives against what the bridge takes for high.",
                &["a pin says high with 5 V", "the L298N takes anything above 2.3 V for high", "with the grounds apart: no voltage between them means anything"],
                &[(B, "13.7")],
            )
            .watch("pins")
            .open("robot"),
            stage(
                "The finished drive",
                "A board, the red module with its two bridges, two motors and two cells. The program drives forwards for two seconds, lets go, turns on the spot, lets go and drives back, and says each on its serial port. Select a motor and put a load on its shaft: it slows, takes more, and the bridge keeps more.",
                "Read the three moves off the sketch as shares of the time.",
                &["forwards, 255: all of the time", "the turn, 160 and −160: 63 %, one wheel each way", "backwards, −200: {200|255} = 78 %"],
                &[(B, "4.19")],
            )
            .watch("design-robot")
            .open("robot")
            .lacking("The two motors of Kislap stand on a bench. There is no floor, no wheel that slips and no robot that turns: how far it really turns in a second and a half is found on the floor, and then written into the sketch."),
        ],
    },
    Application {
        id: "tilt-alarm",
        title: "An alarm for a parcel that must stay upright",
        brief: "A parcel with a plant in it must stay upright on its way. A small board inside is to light a lamp as soon as the parcel is tilted by more than 30 degrees, and to tell a tilt from a bump of the road. Choose a sensor, read it over two wires, and turn what it says into an angle.",
        hero: Hero::Part(|| PartKind::unit("MPU-6050 mini")),
        stages: &[
            stage(
                "What feels a tilt",
                "An accelerometer is a speck of silicon on springs, etched into a chip, and it measures how hard it is pulled along each of three axes. At rest the only pull is that of the earth. Lying flat, all of it is along Z. Tilted, part of it moves to X or to Y, and from how much, the tilt can be worked out.",
                "Split the pull of the earth along the axes for a tilt of 30 degrees.",
                &["flat: x 0 g, y 0 g, z 1 g", "tilted 30°: z is cos 30° of the pull, 0.87 g", "and along the slope: sin 30°, 0.5 g"],
                &[(B, "11.5")],
            )
            .open("esp-motion"),
            stage(
                "Counts, not volts",
                "The chip measures and turns what it measures into a number by itself: sixteen bits with a sign for each axis. Set to its finest range, two g either way, one g is 16 384 counts. A program divides by that and has the pull in g.",
                "Half of what sixteen bits hold stands for the two g; one g is half of that again.",
                &["2^15 = 32 768 counts for 2 g", "{32 768|2} = 16 384 counts for 1 g", "8192 counts: {8192|16 384} = 0.5 g"],
                &[(F, "7-3")],
            )
            .watch("pwm-adc"),
            stage(
                "Asked over two wires",
                "The sensor does not speak until it is asked. The board names its address, 0x68, and the number of the register it wants to read from, 0x3B, and the sensor sends the six bytes that begin there: X, Y and Z, each in two bytes with the upper one first. Any two pins of this board can be the two wires.",
                "Put an upper and a lower byte together as one number.",
                &["counts = upper × 256 + lower", "an upper byte of 32 and a lower of 0: 32 × 256 + 0 = 8192 counts", "six bytes, with the ninth bit of each: 6 × 9 = 54 beats of the clock"],
                &[(F, "7-2"), (T, "22-11")],
            )
            .watch("i2c-oled")
            .open("esp-motion"),
            stage(
                "From three pulls to an angle",
                "The tilt is the angle between the Z of the sensor and the way the earth pulls. The pull of the earth is the three readings taken together, and its length is the root of the sum of their squares. Z over that length is the cosine of the tilt.",
                "The length of the pull first, then the angle whose cosine is Z over it.",
                &["tilt = arccos {z|√(x^2 + y^2 + z^2)}", "x 0.5 g, y 0 g, z 0.87 g: √(0.25 + 0 + 0.757) = 1.0 g", "the angle whose cosine is 0.87: 30°"],
                &[(F, "7-5")],
            )
            .open("esp-motion"),
            stage(
                "A bump is not a tilt",
                "A bump of the road adds its own pull for a moment, and one reading in the middle of it says nonsense. Two things tell a tilt from a bump. At rest the length of the pull is one g whichever way the parcel lies: a length far from one g is a bump, and is thrown away. And a tilt stays: an alarm waits for several readings in a row.",
                "Check the length of the pull first, and count the readings that agree.",
                &[
                    "at rest: √(x^2 + y^2 + z^2) = 1 g, whichever way it lies",
                    "a bump of half a g: the length is 1.5 g for some thousandths of a second",
                    "three readings in a row, half a second apart: tilted for a second, and no bump lasts that long",
                ],
                &[(F, "7-5"), (F, "7-3")],
            )
            .open("esp-motion"),
            stage(
                "Its supply and its pins",
                "The sensor takes 3.9 mA and the board, with its radio off, about 25 mA. On a small lithium cell that is a day and a half, which is enough for a parcel. The wires of the bus are held up to 3.3 V, which is what the pins of this board stand.",
                "The hours are the capacity over what the two take together.",
                &["25 mA + 3.9 mA = 28.9 mA", "{1000 mAh|28.9 mA} = 35 h"],
                &[(B, "15.6")],
            )
            .watch("supply-kinds"),
            stage(
                "The finished alarm",
                "The board asks the sensor twice a second, prints the three pulls and which side is up, and lights LED1 when the tilt is more than 30 degrees. Select the sensor and turn it with the sliders of its panel. Then shake it with the third slider, and see the readings jump. Take the wire off its VCC and press Reset on the board: the sketch says that nobody answers.",
                "Turn the sensor past 30 degrees and back, and read the serial port.",
                &["LED1: {3.3 V − 1.9 V|220 Ω} = 6.4 mA", "rolled 20°: dark. Rolled 40°: lit", "flat: about 0 g, 0 g and 1 g, and +Z is up"],
                &[(B, "13.7")],
            )
            .watch("design-tilt")
            .open("esp-motion")
            .lacking("The sketch of Kislap lights its lamp on one reading: the two tests of the stage before are left for you to write into it. The sensor also measures how fast it turns, which this sketch does not ask for."),
        ],
    },
    Application {
        id: "door-counter",
        title: "Count who comes through a door",
        brief: "A shop wants to know how many people came in today. Something at the door is to count each of them as they pass, without touching them and without a gate, and show the count. Choose what sees a person, turn what it sees into a level a board can read, and count each person once.",
        hero: Hero::Part(|| PartKind::IrPair { near: 0.0 }),
        stages: &[
            stage(
                "Light that nobody sees",
                "An infrared LED gives light that the eye does not see, and a phototransistor beside it passes a current that grows with the infrared light that falls on it. With nothing in front, the light of the LED goes away and none comes back. A person in front sends some of it back. The LED is an LED: it has its resistor.",
                "The resistor takes what the LED leaves of the 5 V.",
                &["I = {5 V − 1.2 V|220 Ω} = 17 mA"],
                &[(B, "16.7"), (B, "17.13")],
            )
            .watch("ir-how")
            .open("ir"),
            stage(
                "From a current to a voltage",
                "A pin reads voltages, and the phototransistor gives a current. A resistor up to 5 V turns the one into the other: with no current through it, its lower end is at 5 V, and every bit of current pulls that end down.",
                "The voltage is the supply less the current times the resistor.",
                &["V = 5 V − I × 10 kΩ", "nothing there: 5 V − 0 mA × 10 kΩ = 5 V", "a hand near: 5 V − 0.4 mA × 10 kΩ = 1 V"],
                &[(B, "17.13"), (B, "4.3")],
            )
            .open("ir"),
            stage(
                "High or low, and nothing between",
                "A pin of the board takes anything below 1.5 V for low and anything above 3 V for high. Between the two it promises nothing, and a hand that comes slowly nearer passes through that band. The module that is sold has a comparator and a small screw: the screw sets how near is near, and the comparator says it all at once.",
                "The two limits of a pin are shares of its supply.",
                &["low: below 0.3 × 5 V = 1.5 V", "high: above 0.6 × 5 V = 3 V", "between: either, and it may flicker"],
                &[(B, "13.2")],
            )
            .watch("ir-module")
            .open("ir"),
            stage(
                "Count the moment, not the level",
                "The program looks at the pin fifty times a second. Somebody who stands in the beam for half a second is seen twenty-five times, and a program that adds one whenever it sees somebody would count twenty-five. So it remembers what it saw the last time, and adds one only at the moment that nobody becomes somebody.",
                "How often it looks in a second, and how often it sees one person.",
                &["it looks every 20 ms: {1 s|20 ms} = 50 times a second", "in the beam for 0.5 s: seen {0.5 s|20 ms} = 25 times, counted once"],
                &[(B, "13.7")],
            )
            .watch("ir-counter")
            .open("counter"),
            stage(
                "How fast may they pass?",
                "What is in the beam for less than the time between two looks may never be seen. A person is slow and thick: no risk. A ball that is thrown is neither. And two people side by side are one somebody to a single beam. A counter is right for what it was made for, and its maker says what that is.",
                "The time in the beam is the depth of the thing over its speed.",
                &["a person: {0.3 m|1.5 m/s} = 0.2 s in the beam, 10 looks", "a ball: {0.07 m|10 m/s} = 7 ms, between two looks", "two side by side: one count"],
                &[(F, "7-3")],
            )
            .open("counter"),
            stage(
                "Sunlight",
                "The sun is full of infrared light, thousands of times what the small LED gives. At a door that faces the afternoon, the phototransistor is flooded and reads somebody all day long. A tube round it and a place in the shade help. What really cures it is to flash the LED and to believe only what flashes with it: that is how a remote control gets through a sunny room.",
                "Hold a steady light against one that flashes at a pace of its own.",
                &["sunlight: thousands of times the light of the LED, and steady", "a remote control: 38 000 flashes a second, and a receiver that hears only those"],
                &[(F, "21-5")],
            )
            .watch("sensor-kinds"),
            stage(
                "The finished counter",
                "The sensor, its two resistors, a board and a display. Roll the wheel of the mouse over IR1, in and out: that is somebody passing. Pin 2 goes low, the light on pin 13 is on for as long as somebody is there, and the count on the display is one more. The count lives in the chip, and is gone when its supply goes.",
                "Pass a hand five times, and read the display.",
                &["IR1 near: pin 2 low, and the count one more", "IR1 far: pin 2 high, and the count as it was", "five times in and out: 5"],
                &[(B, "13.7")],
            )
            .watch("design-counter")
            .open("counter")
            .lacking("One beam cannot tell which way somebody walked. For people in and people out there are two beams side by side, and the order in which they are broken says the way."),
        ],
    },
    Application {
        id: "pin-sine",
        title: "A sine wave from a pin that knows on and off",
        brief: "A board is to give a smooth sine wave of a few hertz to try an amplifier with, and its pins know two levels only: 0 V and 3.3 V. Make any voltage between out of pulses, decide how fast the pulses must be and how fine, and choose the two parts that turn pulses into a smooth line.",
        hero: Hero::Sign(Icon::Pulse),
        stages: &[
            stage(
                "A voltage that is a share of the time",
                "A pin of this chip is at 0 V or at 3.3 V, and at nothing between. Switched fast, and on for a share of the time, it is at that share of 3.3 V on average. Whatever is slow enough behind it sees the average, and not the pulses.",
                "The average is the share times 3.3 V.",
                &["on half the time: 0.5 × 3.3 V = 1.65 V", "on a quarter of the time: 0.25 × 3.3 V = 0.83 V"],
                &[(F, "7-4")],
            )
            .watch("pwm-adc")
            .open("esp-sine"),
            stage(
                "How fine: ten bits",
                "How finely the share can be set decides how smooth a wave can be. This sketch divides every pulse into 1024 steps, so the average moves in steps of three thousandths of a volt: far finer than the eye sees on a scope.",
                "Ten bits are 1024 steps, and one step is 3.3 V over that.",
                &["2^10 = 1024 steps", "one step: {3.3 V|1024} = 3.2 mV"],
                &[(B, "13.3"), (F, "7-3")],
            )
            .open("esp-sine"),
            stage(
                "How fast: what the clock allows",
                "The timer that makes the pulses counts at the pace of a clock of 80 MHz, and one pulse is one count from nought to the top. The finer the steps, the longer a pulse takes. With 1024 steps there is room for some 78 000 pulses in a second, and the sketch asks for 20 000: far above what anybody hears, and easy to smooth away.",
                "The pulses in a second are the clock over the steps of one pulse.",
                &["{80 000 000|1024} = 78 125 pulses a second at the most", "asked for: 20 000 pulses a second, each 50 µs long"],
                &[(B, "13.4")],
            )
            .open("esp-sine"),
            stage(
                "A wave is a table of shares",
                "To draw a sine wave the share follows a sine: the middle of the range, and 45 % of it up and down. The sketch works out where in the wave it is from the clock of the chip, some two thousand times a second, and sets the share to match. It stays 5 % away from both ends.",
                "The top and the bottom of the wave are the largest and the smallest share times 3.3 V.",
                &["share = 0.5 + 0.45 × sin(2π × phase)", "top: 0.95 × 3.3 V = 3.14 V", "bottom: 0.05 × 3.3 V = 0.17 V"],
                &[(F, "7-5")],
            )
            .open("esp-sine"),
            stage(
                "Keep the average, let the pulses go",
                "A resistor and a capacitor after the pin are a tank with a narrow pipe: the capacitor cannot follow the pulses, and settles at their average. How slow it is, is the resistor times the capacitor. What is left of the pulses is a ripple, and the larger that product, the smaller the ripple.",
                "The time constant, the corner that goes with it, and the ripple at half share.",
                &["R1 × C1 = 1 kΩ × 2.2 µF = 2.2 ms", "the corner: {1|2π × 2.2 ms} = 72 Hz", "ripple at half share: {3.3 V × 50 µs|4 × 2.2 ms} = 19 mV"],
                &[(B, "15.4"), (F, "2-3")],
            )
            .watch("design-filter")
            .open("esp-sine"),
            stage(
                "How fast a wave may be",
                "The same two parts that take the pulses away take something of the wave too, when the wave comes near their corner. A wave of 5 Hz passes whole. One of 50 Hz loses a fifth. So the corner is put well above the fastest wave that is wanted, and well below the pulses: here there is room for both.",
                "What is left of a wave is one over the root of one plus the square of its frequency over the corner.",
                &["at 5 Hz: {1|√(1 + ({5|72})^2)} = 0.998", "at 50 Hz: {1|√(1 + ({50|72})^2)} = 0.82", "pulses to one wave of 5 Hz: {20 000|5} = 4000"],
                &[(B, "15.4")],
            )
            .watch("design-filter")
            .open("esp-sine"),
            stage(
                "The finished generator",
                "The board pulses GPIO 5, and R1 and C1 smooth it. Channel 1 of the scope is the pin: pulses that grow wider and narrower. Channel 2 is after the resistor: the sine. Select U1 and type 5 into its serial monitor for five waves a second, and then 100, and see the wave shrink as it nears the corner.",
                "Read the top and the bottom of the wave off the scope, and hold them against the sum.",
                &["channel 1: pulses of 3.3 V, 20 000 a second", "channel 2: a sine between 0.17 V and 3.14 V", "typed 100: {1|√(1 + ({100|72})^2)} = 0.58 of that"],
                &[(B, "13.3")],
            )
            .watch("design-sine")
            .open("esp-sine")
            .lacking("What comes after the resistor can give almost no current: a load of 10 kΩ already takes a tenth of the voltage away. A follower with an op-amp after the capacitor hands the wave on to whatever needs it."),
        ],
    },
];

/// A chapter of a book: its number as the book writes it, its title, and its sections by
/// number and title.
pub struct Chapter {
    pub number: String,
    pub title: String,
    pub sections: Vec<(String, String)>,
}

/// A title as the books print it, without the marks the list of topics is written with.
fn plain(title: &str) -> String {
    title.replace("<sub>", "").replace("</sub>", "").replace('*', "")
}

/// The chapters and sections of the three books, read once from the list of topics.
pub fn books() -> &'static [Vec<Chapter>; 3] {
    static BOOKS: OnceLock<[Vec<Chapter>; 3]> = OnceLock::new();
    BOOKS.get_or_init(|| {
        let mut books: [Vec<Chapter>; 3] = [Vec::new(), Vec::new(), Vec::new()];
        let mut book = None;
        for line in include_str!("../../../docs/books/07-book-topics.md").lines() {
            if let Some(rest) = line.strip_prefix("## ") {
                // "1. Boylestad and Nashelsky, ..." begins the first book.
                book = rest
                    .split_once(". ")
                    .and_then(|(number, _)| number.parse::<usize>().ok())
                    .filter(|number| (1..=3).contains(number))
                    .map(|number| number - 1);
            } else if let (Some(rest), Some(book)) = (line.strip_prefix("### "), book) {
                let heading = rest.split(" · ").next().unwrap_or(rest);
                let (number, title) = heading.split_once(": ").unwrap_or(("", heading));
                books[book].push(Chapter {
                    number: number.replace("Chapter ", "").replace("Appendix ", ""),
                    title: plain(title),
                    sections: Vec::new(),
                });
            } else if let (Some(rest), Some(book)) = (line.strip_prefix("- "), book) {
                // A section: its number, a space, its title.
                let Some((number, title)) = rest.split_once(' ') else {
                    continue;
                };
                let numbered = number.contains(['.', '-']) && number.chars().next().is_some_and(char::is_alphanumeric);
                if let (true, Some(chapter)) = (numbered, books[book].last_mut()) {
                    chapter.sections.push((number.to_owned(), plain(title)));
                }
            }
        }
        books
    })
}

fn shelf_of(book: Book) -> &'static [Chapter] {
    &books()[Book::ALL.iter().position(|other| *other == book).unwrap_or(0)]
}

/// The title of a section of a book, by its number.
pub fn section_title(book: Book, number: &str) -> Option<&'static str> {
    shelf_of(book)
        .iter()
        .flat_map(|chapter| &chapter.sections)
        .find(|(other, _)| other == number)
        .map(|(_, title)| title.as_str())
}

/// The stages that put a section to use: the application and the stage, counted from 0.
pub fn used_by(book: Book, number: &str) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    for (index, application) in APPLICATIONS.iter().enumerate() {
        for (step, stage) in application.stages.iter().enumerate() {
            if stage.books.iter().any(|(other, section)| *other == book && *section == number) {
                found.push((index, step));
            }
        }
    }
    found
}

/// How many sections a book has, and how many of them the applications put to use.
pub fn coverage(book: Book) -> (usize, usize) {
    let all: Vec<&(String, String)> = shelf_of(book).iter().flat_map(|chapter| &chapter.sections).collect();
    let used = all.iter().filter(|(number, _)| !used_by(book, number).is_empty()).count();
    (all.len(), used)
}

/// What the page of applications shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Showing {
    /// The applications, as cards.
    All,
    /// One of them, and the stage of it that is open.
    One(usize, usize),
    /// The three books, and which of them.
    Books(usize),
}

impl Default for Showing {
    fn default() -> Self {
        Showing::All
    }
}

/// What a stage of an application offers to do in Kislap, when it is pressed.
enum Doing {
    Watch(usize),
    Open(usize),
    Solve(usize),
    Bench(usize),
    Antenna,
}

/// The picture of an application: a part of its circuit, or a sign.
fn hero(painter: &egui::Painter, area: Rect, hero: Hero, lit: bool) {
    match hero {
        Hero::Part(make) => {
            let style = PartStyle { hovered: lit, ..PartStyle::default() };
            symbols::thumbnail(painter, area, &make(), style);
        }
        Hero::Sign(icon) => icons::paint(
            painter,
            Rect::from_center_size(area.center(), egui::vec2(area.height().min(area.width()), area.height().min(area.width()))),
            icon,
            if lit { Color32::WHITE } else { theme::TEXT },
        ),
    }
}

/// A book named: a dot of its colour and its name.
fn book_tag(ui: &mut Ui, book: Book) {
    let words = ui.painter().layout_no_wrap(book.name().to_owned(), theme::body(10.5), theme::TEXT_DIM);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(words.size().x + 14.0, 16.0), Sense::hover());
    ui.painter().circle_filled(Pos2::new(rect.left() + 4.0, rect.center().y), 3.2, book.color());
    ui.painter().galley(Pos2::new(rect.left() + 12.0, (rect.center().y - 0.5 * words.size().y).round()), words, theme::TEXT_DIM);
}

/// An application as a card: its picture, its name, what is asked, how many stages it has
/// and which books it draws on. `done` is how many of its stages have been ticked.
fn application_card(ui: &mut Ui, application: &Application, width: f32, done: usize) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 158.0), Sense::click());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let press = ui.ctx().animate_bool_with_time(response.id.with("press"), response.is_pointer_button_down_on(), 0.08);
    let rect = rect.shrink(1.5 * press);
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, 14.0, theme::mix(theme::PANEL, theme::PANEL_RAISED, hover));
    painter.rect_stroke(rect, 14.0, Stroke::new(1.0, theme::mix(theme::BORDER, theme::TEXT_FAINT, hover)), egui::StrokeKind::Inside);
    let tile = Rect::from_min_size(rect.min + egui::vec2(14.0, 14.0), egui::vec2(64.0, 52.0));
    painter.rect_filled(tile, 10.0, theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover));
    hero(&painter, tile.shrink2(egui::vec2(9.0, 10.0)), application.hero, response.hovered());
    let left = tile.right() + 12.0;
    let title = painter.layout(application.title.to_owned(), theme::heading(15.5), Color32::WHITE, rect.right() - 12.0 - left);
    painter.galley(Pos2::new(left, rect.top() + 14.0), title, Color32::WHITE);
    let mut job = egui::text::LayoutJob::simple(application.brief.to_owned(), theme::body(11.5), theme::TEXT_DIM, rect.width() - 28.0);
    job.wrap.max_rows = 3;
    job.wrap.overflow_character = Some('…');
    let brief = painter.layout_job(job);
    painter.galley(Pos2::new(rect.left() + 14.0, rect.top() + 76.0), brief, theme::TEXT_DIM);
    // Its foot: how many stages, which books, and how far it has been done.
    let foot = rect.bottom() - 17.0;
    let stages = application.stages.len();
    painter.text(
        Pos2::new(rect.left() + 14.0, foot),
        Align2::LEFT_CENTER,
        if done > 0 { format!("{done} of {stages} stages done") } else { format!("{stages} stages") },
        theme::medium(11.0),
        if done == stages { theme::GREEN } else { theme::TEXT },
    );
    let mut x = rect.right() - 14.0;
    for book in Book::ALL.iter().rev() {
        if application.stages.iter().any(|stage| stage.books.iter().any(|(other, _)| other == book)) {
            let words = painter.layout_no_wrap(book.name().to_owned(), theme::body(10.5), theme::TEXT_DIM);
            x -= words.size().x;
            painter.galley(Pos2::new(x, foot - 0.5 * words.size().y), words, theme::TEXT_DIM);
            x -= 8.0;
            painter.circle_filled(Pos2::new(x + 2.0, foot), 3.0, book.color());
            x -= 10.0;
        }
    }
    // How far along, as a line along the foot.
    if done > 0 {
        let share = done as f32 / stages as f32;
        painter.line_segment(
            [Pos2::new(rect.left() + 14.0, rect.bottom() - 4.0), Pos2::new(rect.left() + 14.0 + (rect.width() - 28.0) * share, rect.bottom() - 4.0)],
            Stroke::new(2.0, theme::GREEN),
        );
    }
    response
}

/// Something to do in Kislap, as a line to press: its sign, what it is, and its name.
fn doing_row(ui: &mut Ui, icon: Icon, lead: &str, name: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 10.0, theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover));
        let disc = Pos2::new(rect.left() + 21.0, rect.center().y);
        painter.circle_filled(disc, 12.0, theme::mix(Color32::WHITE, theme::GOLD, hover));
        icons::paint(&painter, Rect::from_center_size(disc, egui::vec2(11.0, 11.0)), icon, theme::CANVAS);
        painter.text(Pos2::new(rect.left() + 42.0, rect.top() + 6.0), Align2::LEFT_TOP, lead, theme::body(10.5), theme::TEXT_DIM);
        let mut job = egui::text::LayoutJob::simple_singleline(name.to_owned(), theme::medium(12.5), Color32::WHITE);
        job.wrap = egui::text::TextWrapping {
            max_width: rect.right() - 12.0 - (rect.left() + 42.0),
            max_rows: 1,
            break_anywhere: false,
            overflow_character: Some('…'),
        };
        let words = painter.layout_job(job);
        painter.galley(Pos2::new(rect.left() + 42.0, rect.top() + 19.0), words, Color32::WHITE);
    }
    response
}

impl App {
    /// The Apply button in the top bar: it opens the page of applications.
    pub(crate) fn apply_menu(&mut self, ui: &mut Ui) {
        let label = "Apply";
        let width = icons::labelled_width(ui.painter(), label);
        let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 28.0), Sense::click());
        let hover = ui.ctx().animate_bool(response.id, response.hovered() || self.apply_open);
        let press = ui.ctx().animate_bool_with_time(response.id.with("press"), response.is_pointer_button_down_on(), 0.08);
        let shown = rect.shrink(press);
        ui.painter().rect_filled(shown, 7.0, theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover));
        icons::labelled(ui.painter(), shown, Icon::Target, label, Color32::WHITE);
        self.spot("apply", rect);
        if response
            .on_hover_text("Real things to design, a stage at a time, with the chapters of the books each stage uses")
            .clicked()
        {
            self.apply_open = !self.apply_open;
            self.watch_open = false;
        }
    }

    /// The page of applications: all of them as cards, one of them stage by stage, or the
    /// three books with what of them is put to use.
    pub(crate) fn apply_page(&mut self, ctx: &egui::Context) {
        if !self.apply_open {
            return;
        }
        // As the page of lessons does, it gives way to anything else pressed in the top bar.
        let pressed = ctx.input(|input| input.pointer.any_pressed().then(|| input.pointer.interact_pos()).flatten());
        if let (Some(at), Some(top)) = (pressed, self.spot_rect("top")) {
            let own = self.spot_rect("apply").is_some_and(|button| button.contains(at));
            if top.contains(at) && !own {
                self.apply_open = false;
                return;
            }
        }
        let screen = ctx.screen_rect();
        let clock = self.clock;
        let mut showing = self.apply_showing;
        let mut close = ctx.input(|input| input.key_pressed(egui::Key::Escape));
        let mut doing: Option<Doing> = None;
        let mut ticked: Option<String> = None;
        let page = Rect::from_min_max(Pos2::new(screen.left(), screen.top() + 48.0), screen.max);
        egui::Area::new(Id::new("apply page"))
            .order(Order::Foreground)
            .fixed_pos(page.min)
            .show(ctx, |ui| {
                ui.allocate_rect(page, Sense::click());
                ui.painter().rect_filled(page, 0.0, theme::CANVAS);
                let wide = (page.width() - 80.0).min(1120.0);
                let inner = Rect::from_min_max(
                    Pos2::new(page.center().x - 0.5 * wide, page.top() + 20.0),
                    Pos2::new(page.center().x + 0.5 * wide, page.bottom() - 30.0),
                );
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner), |ui| {
                    // The head of the page: Kisla, what the page is, and its two sides.
                    ui.horizontal(|ui| {
                        let (stage, _) = ui.allocate_exact_size(egui::vec2(52.0, 58.0), Sense::hover());
                        let since = clock.rem_euclid(12.0);
                        let act = if since < 3.0 { mascot::Act::Present } else { mascot::Act::Idle };
                        mascot::draw(
                            &ui.painter().with_clip_rect(stage.expand(8.0)),
                            Pos2::new(stage.center().x, stage.bottom() + 4.0),
                            2.0,
                            &act.pose(since),
                            1.0,
                        );
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(RichText::new("Apply it: real things to design").font(theme::heading_bold(28.0)).color(Color32::WHITE));
                            let (all, used): (usize, usize) = Book::ALL
                                .iter()
                                .map(|book| coverage(*book))
                                .fold((0, 0), |sum, (all, used)| (sum.0 + all, sum.1 + used));
                            ui.label(
                                RichText::new(format!(
                                    "Each is solved a stage at a time: the idea, the sums, and where the three books teach it.  ·  {} applications, {used} of the books' {all} sections put to use",
                                    APPLICATIONS.len()
                                ))
                                .font(theme::body(12.5))
                                .color(theme::TEXT_DIM),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            if icons::button(ui, Icon::Close, "Back to the bench (Esc)", false).clicked() {
                                close = true;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        for (label, icon, on, to) in [
                            ("The applications", Icon::Target, !matches!(showing, Showing::Books(_)), Showing::All),
                            ("The three books", Icon::Book, matches!(showing, Showing::Books(_)), Showing::Books(0)),
                        ] {
                            let width = icons::labelled_width(ui.painter(), label);
                            let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 30.0), Sense::click());
                            let lit = ui.ctx().animate_bool(response.id, on);
                            let hover = ui.ctx().animate_bool(response.id.with("hover"), response.hovered());
                            ui.painter().rect_filled(rect, 15.0, theme::mix(theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover), theme::TEXT, lit));
                            icons::labelled(ui.painter(), rect, icon, label, theme::mix(theme::TEXT, theme::CANVAS, lit));
                            // A lesson presses these by their names.
                            let name = if matches!(to, Showing::All) { "apply-all" } else { "apply-books" };
                            self.spot(name, rect);
                            if response.clicked() && !on {
                                showing = to;
                            }
                        }
                        if let Showing::One(index, _) = showing {
                            ui.add_space(10.0);
                            ui.label(RichText::new("›").color(theme::TEXT_FAINT));
                            ui.label(RichText::new(APPLICATIONS[index].title).font(theme::medium(12.5)).color(Color32::WHITE));
                        }
                    });
                    ui.add_space(8.0);
                    self.spot("apply-page", ui.available_rect_before_wrap());
                    match showing {
                        Showing::All => self.apply_all(ui, &mut showing, clock),
                        Showing::One(index, step) => self.apply_one(ui, index, step, &mut showing, &mut doing, &mut ticked, clock),
                        Showing::Books(book) => self.apply_books(ui, book, &mut showing, clock),
                    }
                });
            });
        self.apply_showing = showing;
        if let Some(key) = ticked {
            match self.settings.applied.iter().position(|other| *other == key) {
                Some(at) => {
                    self.settings.applied.remove(at);
                }
                None => {
                    self.settings.applied.push(key);
                    self.sound(crate::sound::Sound::Solved);
                }
            }
            self.settings.save();
        }
        match doing {
            // A lesson of the Arcade Club, where nobody is signed in: the page stays, and the
            // one where a member signs in opens over it.
            Some(Doing::Watch(lesson)) if !crate::edition::has_lesson(&crate::tour::TOURS[lesson]) => self.request(Leaving::Tour(lesson)),
            Some(Doing::Watch(lesson)) => {
                self.apply_open = false;
                self.request(Leaving::Tour(lesson));
            }
            // A circuit of the Arcade Club, where nobody is signed in: the page stays, and
            // the one where a member signs in opens over it.
            Some(Doing::Open(example)) if !crate::edition::has_example(crate::examples::EXAMPLES[example].id) => self.load_example(example),
            Some(Doing::Open(example)) => {
                self.apply_open = false;
                self.leave_radio();
                self.request(Leaving::Example(example));
            }
            Some(Doing::Solve(problem)) => {
                self.apply_open = false;
                self.leave_radio();
                self.request(Leaving::Practice(problem));
            }
            Some(Doing::Bench(exercise)) => {
                self.apply_open = false;
                self.open_radio(Some(exercise));
            }
            Some(Doing::Antenna) => {
                self.apply_open = false;
                self.home_open = false;
                self.antenna = Some(crate::pcbant::Ask::default());
            }
            None => {
                if close {
                    // Esc goes back a step first: from an application to all of them.
                    match self.apply_showing {
                        Showing::One(..) => self.apply_showing = Showing::All,
                        _ => self.apply_open = false,
                    }
                }
            }
        }
    }

    /// How many stages of an application have been ticked as done.
    fn applied(&self, application: &Application) -> usize {
        (0..application.stages.len())
            .filter(|step| self.settings.applied.iter().any(|key| *key == format!("{}:{step}", application.id)))
            .count()
    }

    /// All the applications, as cards.
    fn apply_all(&mut self, ui: &mut Ui, showing: &mut Showing, clock: f64) {
        scroll::plain_bar(ui);
        let out = egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let columns = ((ui.available_width() + 12.0) / 350.0).floor().clamp(1.0, 3.0);
            let card = ((ui.available_width() - 12.0 * (columns - 1.0) - 14.0) / columns).floor();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(12.0, 12.0);
                for (index, application) in APPLICATIONS.iter().enumerate() {
                    let done = self.applied(application);
                    let response = application_card(ui, application, card, done);
                    self.spot_in(ui, &format!("apply:{}", application.id), response.rect);
                    if response.clicked() {
                        *showing = Showing::One(index, 0);
                        self.sound(crate::sound::Sound::Tick);
                    }
                }
            });
            ui.add_space(14.0);
        });
        scroll::more(ui, &out, theme::CANVAS, clock);
    }

    /// One application: what is asked and its stages on the left, the open stage on the right.
    #[allow(clippy::too_many_arguments)]
    fn apply_one(
        &mut self,
        ui: &mut Ui,
        index: usize,
        step: usize,
        showing: &mut Showing,
        doing: &mut Option<Doing>,
        ticked: &mut Option<String>,
        clock: f64,
    ) {
        let application = &APPLICATIONS[index];
        let step = step.min(application.stages.len() - 1);
        let stage = &application.stages[step];
        let whole = ui.available_rect_before_wrap();
        let left = Rect::from_min_max(whole.min, Pos2::new(whole.left() + 330.0, whole.bottom()));
        let right = Rect::from_min_max(Pos2::new(left.right() + 26.0, whole.top()), whole.max);
        ui.allocate_rect(whole, Sense::hover());
        self.spot("apply-stages", left);
        self.spot("apply-stage", right);

        // On the left: what is asked, and the stages one under another.
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(left), |ui| {
            scroll::plain_bar(ui);
            egui::ScrollArea::vertical().id_salt("apply stages").auto_shrink([false, false]).show(ui, |ui| {
                scroll::inside(ui);
                ui.set_max_width(ui.available_width() - 14.0);
                ui.spacing_mut().item_spacing.y = 4.0;
                egui::Frame::new().fill(theme::PANEL).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 12)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (tile, _) = ui.allocate_exact_size(egui::vec2(46.0, 36.0), Sense::hover());
                        ui.painter().rect_filled(tile, 8.0, theme::PANEL_RAISED);
                        hero(&ui.painter().with_clip_rect(tile), tile.shrink2(egui::vec2(7.0, 7.0)), application.hero, true);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.label(RichText::new("What is asked").font(theme::body(11.0)).color(theme::GOLD));
                            ui.label(RichText::new(application.title).font(theme::heading(15.0)).color(Color32::WHITE));
                        });
                    });
                    ui.add_space(4.0);
                    ui.label(RichText::new(application.brief).font(theme::body(12.5)).line_height(Some(18.0)).color(theme::TEXT));
                });
                ui.add_space(8.0);
                for (number, other) in application.stages.iter().enumerate() {
                    let chosen = number == step;
                    let done = self.settings.applied.iter().any(|key| *key == format!("{}:{number}", application.id));
                    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), Sense::click());
                    let hover = ui.ctx().animate_bool(response.id, response.hovered());
                    let lit = ui.ctx().animate_bool(response.id.with("chosen"), chosen);
                    let painter = ui.painter().with_clip_rect(rect.expand(2.0));
                    painter.rect_filled(rect, 10.0, theme::mix(theme::with_alpha(theme::PANEL_RAISED, hover), theme::PANEL_RAISED, lit));
                    painter.rect_stroke(rect, 10.0, Stroke::new(1.3, theme::with_alpha(theme::GOLD, lit)), egui::StrokeKind::Inside);
                    // The line that joins one stage to the next.
                    let disc = Pos2::new(rect.left() + 22.0, rect.center().y);
                    if number + 1 < application.stages.len() {
                        painter.line_segment([disc + egui::vec2(0.0, 11.0), disc + egui::vec2(0.0, 35.0)], Stroke::new(1.4, theme::BORDER));
                    }
                    if done {
                        painter.circle_filled(disc, 10.0, theme::GREEN);
                        icons::paint(&painter, Rect::from_center_size(disc, egui::vec2(10.0, 10.0)), Icon::Check, theme::CANVAS);
                    } else {
                        painter.circle_filled(disc, 10.0, theme::mix(theme::PANEL_HOVER, theme::GOLD, lit));
                        painter.text(disc, Align2::CENTER_CENTER, (number + 1).to_string(), theme::mono_medium(11.0), theme::mix(theme::TEXT, theme::CANVAS, lit));
                    }
                    let mut job = egui::text::LayoutJob::simple_singleline(other.title.to_owned(), theme::medium(12.5), theme::mix(theme::TEXT_DIM, Color32::WHITE, lit.max(hover)));
                    job.wrap = egui::text::TextWrapping {
                        max_width: rect.right() - 10.0 - (rect.left() + 42.0),
                        max_rows: 1,
                        break_anywhere: false,
                        overflow_character: Some('…'),
                    };
                    let words = painter.layout_job(job);
                    painter.galley(Pos2::new(rect.left() + 42.0, rect.center().y - 0.5 * words.size().y), words, Color32::WHITE);
                    if response.clicked() && !chosen {
                        *showing = Showing::One(index, number);
                        self.sound(crate::sound::Sound::Tick);
                    }
                }
                ui.add_space(10.0);
            });
        });

        // On the right: the stage that is open.
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(right), |ui| {
            scroll::plain_bar(ui);
            let out = egui::ScrollArea::vertical().id_salt(("apply stage", index, step)).auto_shrink([false, false]).show(ui, |ui| {
                ui.set_max_width(ui.available_width() - 16.0);
                ui.spacing_mut().item_spacing.y = 5.0;
                ui.label(RichText::new(format!("Stage {} of {}", step + 1, application.stages.len())).font(theme::body(11.5)).color(theme::GOLD));
                ui.label(RichText::new(stage.title).font(theme::heading_bold(24.0)).color(Color32::WHITE));
                ui.add_space(4.0);
                let heading = |ui: &mut Ui, icon: Icon, words: &str| {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (sign, _) = ui.allocate_exact_size(egui::vec2(14.0, 16.0), Sense::hover());
                        icons::paint(ui.painter(), sign.shrink2(egui::vec2(0.0, 1.0)), icon, theme::TEXT_DIM);
                        ui.label(RichText::new(words).font(theme::medium(12.5)).color(theme::TEXT_DIM));
                    });
                };
                heading(ui, Icon::Hint, "The idea");
                ui.label(RichText::new(stage.idea).font(theme::body(13.5)).line_height(Some(20.0)).color(theme::TEXT));
                heading(ui, Icon::Formula, "How it is solved");
                ui.label(RichText::new(stage.method).font(theme::body(13.0)).line_height(Some(19.0)).color(theme::TEXT));
                if !stage.sums.is_empty() {
                    egui::Frame::new().fill(theme::PANEL).corner_radius(12.0).inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 9.0;
                        // The sums come in one after the other when the stage is opened.
                        let opened = ui.ctx().animate_bool_with_time(Id::new(("apply sums", index, step)), true, 0.25 * stage.sums.len() as f32 + 0.4);
                        for (number, line) in stage.sums.iter().enumerate() {
                            let there = (opened * (stage.sums.len() as f32 + 1.0) - number as f32).clamp(0.0, 1.0);
                            let last = number + 1 == stage.sums.len();
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 12.0;
                                let (disc, _) = ui.allocate_exact_size(egui::vec2(20.0, 22.0), Sense::hover());
                                ui.painter().circle_filled(disc.center(), 9.5, theme::with_alpha(theme::PANEL_HOVER, there));
                                ui.painter().text(disc.center(), Align2::CENTER_CENTER, (number + 1).to_string(), theme::mono_medium(10.5), theme::with_alpha(theme::GOLD, there));
                                let ink = if last { theme::GOLD } else { Color32::WHITE };
                                mathfmt::show(ui, &mathfmt::parse(line), 16.0, theme::with_alpha(ink, there));
                            });
                        }
                    });
                }
                heading(ui, Icon::Book, "Where the books teach it");
                for (book, number) in stage.books {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        book_tag(ui, *book);
                        ui.label(RichText::new(*number).font(theme::mono_medium(12.0)).color(Color32::WHITE));
                        ui.label(RichText::new(section_title(*book, number).unwrap_or("")).font(theme::body(12.5)).color(theme::TEXT));
                    });
                }
                heading(ui, Icon::Play, "Do it in Kislap");
                ui.spacing_mut().item_spacing.y = 5.0;
                if let Some(lesson) = stage.lesson.and_then(crate::tour::lesson) {
                    // A lesson of the Arcade Club says so to somebody who is not signed in.
                    let (sign, lead) = if crate::edition::has_lesson(&crate::tour::TOURS[lesson]) {
                        (Icon::Play, "Watch the lesson")
                    } else {
                        (Icon::Lock, "Watch the lesson: for members of the Arcade Club")
                    };
                    if doing_row(ui, sign, lead, crate::tour::TOURS[lesson].title).clicked() {
                        *doing = Some(Doing::Watch(lesson));
                    }
                }
                if let Some(example) = stage.example.and_then(|id| crate::examples::EXAMPLES.iter().position(|example| example.id == id)) {
                    // A circuit of the Arcade Club says so to somebody who is not signed
                    // in: its press leads to the page where a member signs in.
                    let (sign, lead) = if crate::edition::has_example(crate::examples::EXAMPLES[example].id) {
                        (Icon::Schematic, "Open the circuit, and try it")
                    } else {
                        (Icon::Lock, "Open the circuit: for members of the Arcade Club")
                    };
                    if doing_row(ui, sign, lead, crate::examples::EXAMPLES[example].name).clicked() {
                        *doing = Some(Doing::Open(example));
                    }
                }
                if let Some(problem) = stage.practice.and_then(|id| crate::practice::PROBLEMS.iter().position(|problem| problem.id == id)) {
                    if doing_row(ui, Icon::Target, "Solve one like it yourself", crate::practice::PROBLEMS[problem].title).clicked() {
                        *doing = Some(Doing::Solve(problem));
                    }
                }
                if let Some(exercise) = stage.radio.and_then(|id| crate::radio::LESSONS.iter().position(|lesson| lesson.id == id)) {
                    if doing_row(ui, Icon::Antenna, "Do it on the radio bench", crate::radio::LESSONS[exercise].title).clicked() {
                        *doing = Some(Doing::Bench(exercise));
                    }
                }
                if stage.lesson == Some("board-antenna") && doing_row(ui, Icon::Chip, "Draw it, and save it for KiCad", "Design an antenna for a board").clicked() {
                    *doing = Some(Doing::Antenna);
                }
                if let Some(lacks) = stage.lacks {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let (sign, _) = ui.allocate_exact_size(egui::vec2(14.0, 18.0), Sense::hover());
                        icons::paint(ui.painter(), sign.shrink2(egui::vec2(0.0, 2.0)), Icon::Hint, theme::TEXT_FAINT);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(lacks).font(theme::body(12.0)).line_height(Some(17.0)).color(theme::TEXT_DIM));
                        });
                    });
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let key = format!("{}:{step}", application.id);
                    let done = self.settings.applied.iter().any(|other| *other == key);
                    let tick = egui::Button::new(
                        RichText::new(if done { "Done. Tick it off again" } else { "I have done this stage" })
                            .font(theme::medium(12.5))
                            .color(if done { theme::TEXT } else { theme::CANVAS }),
                    )
                    .fill(if done { theme::PANEL_RAISED } else { theme::GREEN })
                    .min_size(egui::vec2(0.0, 32.0));
                    if ui.add(tick).clicked() {
                        *ticked = Some(key);
                    }
                    if step + 1 < application.stages.len() {
                        let onward = egui::Button::new(RichText::new("The next stage  ›").font(theme::medium(12.5))).min_size(egui::vec2(0.0, 32.0));
                        if ui.add(onward).clicked() {
                            *showing = Showing::One(index, step + 1);
                        }
                    } else {
                        let back = egui::Button::new(RichText::new("All the applications").font(theme::medium(12.5))).min_size(egui::vec2(0.0, 32.0));
                        if ui.add(back).clicked() {
                            *showing = Showing::All;
                        }
                    }
                });
                ui.add_space(18.0);
            });
            scroll::more(ui, &out, theme::CANVAS, clock);
        });
    }

    /// The three books: their chapters and sections, and which of them the applications
    /// put to use. What is not used is listed all the same: it shows what is still to come.
    fn apply_books(&mut self, ui: &mut Ui, book: usize, showing: &mut Showing, clock: f64) {
        let book = book.min(2);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for (index, entry) in Book::ALL.iter().enumerate() {
                let (all, used) = coverage(*entry);
                let on = index == book;
                let (rect, response) = ui.allocate_exact_size(egui::vec2(((ui.available_width() + 8.0) / (3 - index) as f32 - 8.0).min(366.0), 58.0), Sense::click());
                let hover = ui.ctx().animate_bool(response.id, response.hovered());
                let lit = ui.ctx().animate_bool(response.id.with("on"), on);
                let painter = ui.painter().with_clip_rect(rect);
                painter.rect_filled(rect, 12.0, theme::mix(theme::PANEL, theme::PANEL_RAISED, hover.max(lit)));
                painter.rect_stroke(rect, 12.0, Stroke::new(1.3, theme::with_alpha(entry.color(), 0.25 + 0.75 * lit)), egui::StrokeKind::Inside);
                painter.circle_filled(rect.min + egui::vec2(16.0, 18.0), 4.5, entry.color());
                painter.text(rect.min + egui::vec2(28.0, 9.0), Align2::LEFT_TOP, entry.name(), theme::heading(15.0), Color32::WHITE);
                let mut job = egui::text::LayoutJob::simple_singleline(entry.title().to_owned(), theme::body(10.5), theme::TEXT_DIM);
                job.wrap = egui::text::TextWrapping {
                    max_width: rect.width() - 150.0,
                    max_rows: 1,
                    break_anywhere: false,
                    overflow_character: Some('…'),
                };
                let words = painter.layout_job(job);
                painter.galley(rect.min + egui::vec2(28.0, 31.0), words, theme::TEXT_DIM);
                // How much of it is put to use: a bar, and the count.
                let bar = Rect::from_min_size(Pos2::new(rect.right() - 112.0, rect.top() + 14.0), egui::vec2(98.0, 5.0));
                painter.rect_filled(bar, 2.5, theme::PANEL_HOVER);
                let share = if all > 0 { used as f32 / all as f32 } else { 0.0 };
                painter.rect_filled(Rect::from_min_size(bar.min, egui::vec2(bar.width() * share, bar.height())), 2.5, entry.color());
                painter.text(Pos2::new(bar.right(), bar.bottom() + 6.0), Align2::RIGHT_TOP, format!("{used} of {all} sections"), theme::body(10.5), theme::TEXT_DIM);
                if response.clicked() && !on {
                    *showing = Showing::Books(index);
                }
            }
        });
        ui.add_space(8.0);
        let entry = Book::ALL[book];
        scroll::plain_bar(ui);
        let out = egui::ScrollArea::vertical().id_salt(("apply book", book)).auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(ui.available_width() - 16.0);
            ui.spacing_mut().item_spacing.y = 2.0;
            for chapter in shelf_of(entry) {
                ui.add_space(12.0);
                let used = chapter.sections.iter().filter(|(number, _)| !used_by(entry, number).is_empty()).count();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui.label(RichText::new(&chapter.number).font(theme::mono_medium(15.0)).color(entry.color()));
                    ui.label(RichText::new(&chapter.title).font(theme::heading(16.0)).color(Color32::WHITE));
                    ui.label(
                        RichText::new(if used == 0 { "not put to use yet".to_owned() } else { format!("{used} of {} put to use", chapter.sections.len()) })
                            .font(theme::body(11.0))
                            .color(if used == 0 { theme::TEXT_FAINT } else { theme::GREEN }),
                    );
                });
                ui.add_space(3.0);
                for (number, title) in &chapter.sections {
                    let users = used_by(entry, number);
                    // A row that goes on to a next line: a section that many stages put
                    // to use once ran out of the page at its right edge.
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 3.0);
                        ui.add_space(6.0);
                        let (dot, _) = ui.allocate_exact_size(egui::vec2(10.0, 18.0), Sense::hover());
                        if users.is_empty() {
                            ui.painter().circle_stroke(dot.center(), 3.0, Stroke::new(1.0, theme::TEXT_FAINT));
                        } else {
                            ui.painter().circle_filled(dot.center(), 3.6, theme::GREEN);
                        }
                        ui.add_sized(
                            [46.0, 18.0],
                            egui::Label::new(RichText::new(number).font(theme::mono(11.5)).color(if users.is_empty() { theme::TEXT_FAINT } else { theme::TEXT })),
                        );
                        ui.label(RichText::new(title).font(theme::body(12.5)).color(if users.is_empty() { theme::TEXT_DIM } else { Color32::WHITE }));
                        // What puts it to use: a press goes there.
                        for (application, step) in users {
                            let name = format!("{}  ·  stage {}", APPLICATIONS[application].title, step + 1);
                            // Each stays one line, and goes to the next row whole.
                            let chip = egui::Button::new(RichText::new(name).font(theme::body(10.5)).color(theme::TEXT))
                                .wrap_mode(egui::TextWrapMode::Extend)
                                .fill(theme::PANEL_RAISED)
                                .corner_radius(9.0);
                            if ui.add(chip).on_hover_text(APPLICATIONS[application].stages[step].title).clicked() {
                                *showing = Showing::One(application, step);
                            }
                        }
                    });
                }
            }
            ui.add_space(16.0);
        });
        scroll::more(ui, &out, theme::CANVAS, clock);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How much of the three books the applications put to use. It is said when the tests
    /// run, for whoever writes it down, and it may grow and may not shrink: an application
    /// that is taken out takes its sections with it, and that should be seen.
    #[test]
    fn the_three_books_are_put_to_use() {
        let (mut all, mut used) = (0, 0);
        for book in Book::ALL {
            let (sections, of_them) = coverage(book);
            all += sections;
            used += of_them;
        }
        println!("{used} of the {all} sections of the three books are put to use");
        assert_eq!(all, 683, "the three books have another number of sections than is written in docs/NEXT.md");
        assert!(used >= 165, "{used} sections are put to use, and there were 165");
    }

    #[test]
    fn the_books_are_read_whole() {
        // 17 chapters and two appendices with numbered sections; 22 chapters and the one
        // that is not in the printed edition; 26 chapters.
        let counts: Vec<usize> = Book::ALL.iter().map(|book| coverage(*book).0).collect();
        assert_eq!(counts, [255, 122, 306]);
        assert_eq!(section_title(Book::Boylestad, "2.6"), Some("Sinusoidal Inputs; Half-Wave Rectification"));
        assert_eq!(section_title(Book::Frenzel, "13-4"), Some("The Smith Chart"));
        assert_eq!(section_title(Book::Tomasi, "14-11"), Some("Free-Space Path Loss"));
        // The marks of the list are not in the titles.
        assert_eq!(section_title(Book::Boylestad, "5.4"), Some("The re Transistor Model"));
    }

    #[test]
    fn every_stage_names_what_there_is() {
        assert!(APPLICATIONS.len() >= 10);
        for (index, application) in APPLICATIONS.iter().enumerate() {
            assert!(APPLICATIONS[..index].iter().all(|other| other.id != application.id), "{}", application.id);
            assert!(application.stages.len() >= 4, "{} has too few stages", application.id);
            assert!(application.brief.len() > 80, "{}", application.id);
            for (step, stage) in application.stages.iter().enumerate() {
                let here = format!("{}, stage {}", application.id, step + 1);
                assert!(!stage.books.is_empty(), "{here} names no section of a book");
                for (book, number) in stage.books {
                    assert!(section_title(*book, number).is_some(), "{here}: {} has no section {number}", book.name());
                }
                if let Some(lesson) = stage.lesson {
                    assert!(crate::tour::lesson(lesson).is_some(), "{here}: no lesson called {lesson}");
                }
                if let Some(example) = stage.example {
                    assert!(crate::examples::find(example).is_some(), "{here}: no example called {example}");
                }
                if let Some(problem) = stage.practice {
                    assert!(crate::practice::PROBLEMS.iter().any(|other| other.id == problem), "{here}: no problem called {problem}");
                }
                if let Some(exercise) = stage.radio {
                    assert!(crate::radio::LESSONS.iter().any(|other| other.id == exercise), "{here}: no exercise called {exercise}");
                }
                // Every stage has something to do, or says what is missing.
                let something = stage.lesson.is_some() || stage.example.is_some() || stage.practice.is_some() || stage.radio.is_some();
                assert!(something || stage.lacks.is_some(), "{here} offers nothing to do");
                // Its sums can be read as formulas, and there are some.
                assert!(!stage.sums.is_empty(), "{here} has no sums");
                for line in stage.sums {
                    assert!(!mathfmt::parse(line).is_empty(), "{here}: {line}");
                    assert_eq!(line.matches('{').count(), line.matches('}').count(), "{here}: {line}");
                }
            }
        }
    }

    #[test]
    fn what_is_put_to_use_is_counted_honestly() {
        // A section is used when a stage names it, and is counted once however many do.
        let (all, used) = coverage(Book::Boylestad);
        assert!(used >= 30 && used < all, "{used} of {all}");
        assert!(!used_by(Book::Boylestad, "4.16").is_empty());
        assert!(used_by(Book::Tomasi, "26-1").is_empty());
        let named: usize = APPLICATIONS
            .iter()
            .flat_map(|application| application.stages)
            .map(|stage| stage.books.len())
            .sum();
        let counted: usize = Book::ALL.iter().map(|book| coverage(*book).1).sum();
        assert!(counted <= named);
    }
}
