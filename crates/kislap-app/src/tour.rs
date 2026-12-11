//! Lessons to watch.
//!
//! Some people learn by reading; more learn by being shown. A lesson to watch is the
//! application operating itself, unhurried, while a voice says what it is doing and why. The
//! pointer moves, parts are put down, a light goes to whatever is being talked about, and the
//! words stand at the bottom of the screen for anyone without sound. It is not a film. It is
//! the application itself, so what was built is still there afterwards to carry on with, and
//! a lesson can be held at any moment.
//!
//! A lesson is a list of steps. Each has what is said, what is done (in the commands that
//! `script.rs` reads, so a lesson is checked the way everything else is) and what the light
//! is put on. The voice is in `voice.rs`.

use crate::app::{App, Tool, ViewMode};
use crate::doc::Doc;
use crate::figures::{self, Figure};
use crate::icons::{self, Icon};
use crate::mascot;
use crate::script::{self, Command, Script};
use crate::scroll;
use crate::shell::Leaving;
use crate::sound::Sound;
use crate::theme;
use crate::voice;
use egui::{Color32, Frame, Id, LayerId, Margin, Order, Pos2, Rect, RichText, Sense, Stroke, Ui};
use std::collections::VecDeque;

/// One step of a lesson.
pub struct Step {
    /// What is said, and shown as words.
    pub say: &'static str,
    /// What is done, in the commands of a script. Empty when the step only shows.
    pub act: &'static str,
    /// What the light is put on: a named place of the interface, `part:NAME`, or nothing.
    pub look: &'static str,
    /// A drawing for the board while this is said, and the stage of it.
    pub show: Option<(Figure, u8)>,
}

/// A step in the application itself.
pub(crate) const fn step(say: &'static str, act: &'static str, look: &'static str) -> Step {
    Step {
        say,
        act,
        look,
        show: None,
    }
}

/// A step at the board: a stage of a drawing, and what is said about it.
pub(crate) const fn draw(figure: Figure, stage: u8, say: &'static str) -> Step {
    Step {
        say,
        act: "",
        look: "",
        show: Some((figure, stage)),
    }
}

/// A step of a problem being worked out, with the sheet of its working beside the circuit.
/// `written` is how many lines are on the sheet once this has been said: one more than
/// before, and the new line is written in while it is said.
pub(crate) const fn work(
    lines: &'static [&'static str],
    written: u8,
    say: &'static str,
    act: &'static str,
    look: &'static str,
) -> Step {
    Step {
        say,
        act,
        look,
        show: Some((Figure::Sheet(lines), written)),
    }
}

/// What a lesson begins with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// An empty canvas.
    New,
    /// One of the examples, by its name.
    Example(&'static str),
    /// A lesson of the radio bench, by its name.
    Radio(&'static str),
    /// The circuit of a practice problem, by its name, with other values: `BT1=9; R1=1500`.
    /// It is dark, as the problem is, until the lesson switches it on.
    Like(&'static str, &'static str),
}

/// The shelves of the Watch page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Course {
    Start,
    Basics,
    Parts,
    Build,
    Chips,
    Tools,
    Radio,
    Hand,
    Antennas,
    Comms,
    Design,
    Practice,
}

impl Course {
    pub const ALL: [Course; 12] = [
        Course::Start,
        Course::Basics,
        Course::Parts,
        Course::Build,
        Course::Chips,
        Course::Tools,
        Course::Radio,
        Course::Hand,
        Course::Antennas,
        Course::Comms,
        Course::Design,
        Course::Practice,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Course::Start => "Start here",
            Course::Basics => "The basics, with pictures",
            Course::Parts => "Parts: which one, and how to use it",
            Course::Build => "Build a module, step by step",
            Course::Chips => "Boards and chips: programs that run",
            Course::Tools => "The oscilloscope and the meters",
            Course::Radio => "Radio, from nothing",
            Course::Hand => "Radio by hand: SWR, impedance, matching",
            Course::Antennas => "Antennas, one by one",
            Course::Comms => "Communications: how a message gets through",
            Course::Design => "Design it: from a need to a circuit",
            Course::Practice => "Practice problems, worked through",
        }
    }

    /// A word or two for a chip that jumps to the shelf.
    pub fn short(self) -> &'static str {
        match self {
            Course::Start => "Start",
            Course::Basics => "Basics",
            Course::Parts => "Parts",
            Course::Build => "Build",
            Course::Chips => "Boards and chips",
            Course::Tools => "Instruments",
            Course::Radio => "Radio",
            Course::Hand => "By hand",
            Course::Antennas => "Antennas",
            Course::Comms => "Communications",
            Course::Design => "Design",
            Course::Practice => "Practice",
        }
    }

    pub fn says(self) -> &'static str {
        match self {
            Course::Start => "What is on the screen, a first circuit, and how to read one that runs.",
            Course::Basics => "One idea in each: what it is like, the formula, and the same thing in a real circuit.",
            Course::Parts => "For each part: its kinds, how to read it, how to choose one, and the circuits it is used in, with the sums done.",
            Course::Build => "A whole small module at a time: what each part is for, every sum, and the circuit running.",
            Course::Chips => {
                "A microcontroller from its first blink to a display, and how a program gets into an ATtiny85 and into a PIC, as on a bench."
            }
            Course::Tools => "How to read the instruments, square by square.",
            Course::Radio => "Watch these in order. No radio knowledge is needed for the first.",
            Course::Hand => "Every number of the radio bench, worked out by hand first, and then found in Kislap.",
            Course::Antennas => "What each antenna is, how to design it by hand, and what it is good for.",
            Course::Comms => "The spectrum, how waves travel, link budgets, modulation, noise and receivers.",
            Course::Design => "Each takes one real need all the way: what is asked, the idea, every sum, the parts that are sold, the check, and the circuit measured.",
            Course::Practice => {
                "One for every practice problem: the same circuit with other numbers, solved a line at a time. Then it is your turn."
            }
        }
    }
}

pub struct Tour {
    pub id: &'static str,
    pub title: &'static str,
    pub gist: &'static str,
    pub course: Course,
    /// The picture on its card: a drawing, and the stage of it.
    pub cover: (Figure, u8),
    pub start: Start,
    pub steps: &'static [Step],
}

pub use crate::lessons::TOURS;

/// A lesson by its name.
pub fn lesson(id: &str) -> Option<usize> {
    TOURS.iter().position(|tour| tour.id == id)
}

/// The lessons about a part, by the name its kind has, the one to begin with first.
pub fn lessons_for_part(title: &str) -> Vec<usize> {
    let lower = title.to_lowercase();
    // The boards, chips and modules first: "OLED display" has "led" in it. And before
    // them the parts of 0.1.1, whose own lessons are still to be spoken: each is given the
    // lessons there are about what it is made of and what it is used for.
    let ids: &[&str] = if lower.contains("lora") {
        // The radios on a bus: what there is about what they send and how far it goes.
        &["design-tank", "lora-registers", "lora-chirp", "linkbudget", "propagation", "noise", "db", "monopole"]
    } else if lower.contains("ghz radio") {
        &["design-link", "spi-wires", "digital", "linkbudget", "propagation", "db", "pcb-antenna", "spectrum"]
    } else if lower.contains("label") {
        &["net-label", "screen", "reading"]
    } else if lower.contains("regulator") {
        &["regulator", "design-arm", "zener", "supply-kinds", "heat"]
    } else if lower.contains("555") {
        &["timer-555", "capacitor", "signal", "scope-measure"]
    } else if lower.contains("comparator") {
        &["comparator", "ex-threshold", "opamp", "opamp-kinds", "divider"]
    } else if lower.contains("bridge") {
        &["bridge-rectifier", "ex-supply", "diode", "d-uses", "d-kinds"]
    } else if lower.contains("transformer") {
        &["transformer", "ex-supply", "inductor", "l-kinds", "impedance"]
    } else if lower.contains("fuse") {
        &["fuse", "ohm", "heat", "r-uses"]
    } else if lower.contains("microphone") {
        // What it hears is a signal: the two modules built round it, then what is
        // open to everybody about a signal and a stage that makes it larger.
        &["clap-switch", "intercom", "q-amp", "signal", "sensor-kinds"]
    } else if lower.contains("jfet") {
        &["jfet", "transistor", "fet-kinds"]
    } else if lower.contains("thyristor") || lower.contains("triac") || lower.contains("diac") {
        &["thyristor", "design-mains", "diode", "q-switch", "d-kinds"]
    } else if lower.contains("optocoupler") {
        &["ir-how", "led", "q-switch"]
    } else if lower.contains("relay") {
        &["relay-diode", "design-relay", "q-switch", "switch-kinds", "inductor"]
    } else if lower.contains("lamp") {
        &["ohm", "heat", "led-uses"]
    } else if lower.contains("brushless") {
        &["design-drone", "servo", "inductor", "pwm-adc", "supply-kinds"]
    } else if lower.contains("speed controller") {
        &["design-drone", "servo", "pwm-adc", "supply-kinds", "first-sketch"]
    } else if lower.contains("servo") {
        &["servo", "ex-servo", "servo-tester", "design-arm", "pwm-adc", "first-sketch"]
    } else if lower.contains("darlington array") || lower.contains("stepper driver") {
        &["design-blind", "q-switch", "inductor", "pins"]
    } else if lower.contains("stepper") {
        &["design-blind", "inductor", "q-switch", "first-sketch"]
    } else if lower.contains("driver") {
        &["design-robot", "h-bridge", "q-switch", "pwm-adc"]
    } else if lower.contains("motor") {
        &["motor-figures", "motor-pulses", "q-switch", "h-bridge", "design-robot", "inductor", "pwm-adc"]
    } else if lower.contains("esp32") {
        &["esp32", "design-page", "design-broker", "design-clock", "mcu", "first-sketch", "pins", "pwm-adc"]
    } else if lower.contains("motion") {
        &["design-tilt", "sensors", "sensor-kinds", "i2c-oled"]
    } else if lower.contains("arduino") {
        &["mcu", "first-sketch", "pins", "pwm-adc", "sketch-ide", "mcu-pick"]
    } else if lower.contains("oled") {
        &["i2c-oled", "display-kinds", "voltmeter"]
    } else if lower.contains("infrared") {
        &["ir-how", "ir-module", "ir-counter", "design-counter", "sensor-kinds"]
    } else if lower.contains("attiny") {
        &["tiny-what", "tiny-program", "mcu-pick"]
    } else if lower.contains("pickit") || lower.contains("mikroprog") {
        &["pic-program", "pic-icsp", "pic-code", "pic-pins"]
    } else if lower.contains("seat") {
        &["pic-program", "pic-pins"]
    } else if lower.contains("pic16") {
        &["pic-what", "pic-code", "pic-program", "pic-pins", "pic-icsp", "mcu-pick"]
    } else if lower.contains("crystal") {
        &["crystal-kinds", "pic-what"]
    } else if lower.contains("buzzer") {
        &["buzzer-kinds", "buzzer-pick", "tone"]
    } else if lower.contains("light sensor") {
        &["sensors", "night-light", "night-code", "sensor-kinds"]
    } else if lower.contains("thermistor") {
        &["sensors", "thermometer", "sensor-kinds"]
    } else if lower.contains("led") {
        &["led", "led-uses", "d-kinds", "smd"]
    } else if lower.contains("resistor") {
        &["ohm", "r-kinds", "r-pick", "r-combine", "r-uses", "heat", "smd"]
    } else if lower.contains("cell") {
        // A cell that runs down, and a battery of them: how long one lasts, the
        // resistance inside it, and how a spent one is told from a fresh one.
        &["supply-kinds", "solve-battery-inside", "battery-tester", "ohm"]
    } else if lower.contains("battery") || lower.contains("supply") || lower.contains("source") {
        &["ohm", "supply-kinds", "reading", "r-combine"]
    } else if lower.contains("potentiometer") {
        &["divider", "pot-kinds", "pwm-adc", "r-uses"]
    } else if lower.contains("variable capacitor") {
        &["capacitor", "ex-radio", "c-kinds"]
    } else if lower.contains("capacitor") || lower.contains("electrolytic") {
        &["capacitor", "c-kinds", "c-uses"]
    } else if lower.contains("zener") {
        &["zener", "diode", "d-kinds"]
    } else if lower.contains("diode") || lower.contains("rectifier") {
        &["diode", "d-kinds", "d-uses"]
    } else if lower.contains("mosfet") {
        // The lesson of the club comes after those that are open to everybody.
        &["transistor", "fet-kinds", "design-dimmer"]
    } else if lower.contains("transistor") || lower.contains("npn") || lower.contains("pnp") {
        &["transistor", "q-kinds", "q-switch", "q-amp"]
    } else if lower.contains("op-amp") || lower.contains("amplifier") {
        &["opamp", "opamp-kinds", "opamp-circuits"]
    } else if lower.contains("inductor") {
        &["inductor", "l-kinds", "impedance"]
    } else if lower.contains("generator") {
        &["signal", "scope", "scope-measure"]
    } else if lower.contains("meter") {
        &["meters", "reading"]
    } else if lower.contains("switch") || lower.contains("button") {
        &["switch-kinds", "pins", "reading"]
    } else if lower.contains("ground") {
        &["reading", "screen"]
    } else {
        &[]
    };
    ids.iter().filter_map(|id| lesson(id)).collect()
}

/// The lesson to begin with for a part.
#[cfg(test)]
pub fn lesson_for_part(title: &str) -> Option<usize> {
    lessons_for_part(title).first().copied()
}

/// The lessons that go with an example, by its name.
pub fn lessons_for_example(example: &str) -> Vec<usize> {
    let ids: &[&str] = match example {
        "led" => &["led", "led-uses", "reading"],
        "divider" => &["divider", "r-uses", "meters"],
        "blinker" => &["transistor", "q-kinds", "q-switch"],
        "rc" => &["capacitor", "c-uses", "scope-measure"],
        "rectifier" => &["diode", "d-uses", "c-uses"],
        "opamp" => &["opamp", "opamp-circuits", "opamp-kinds"],
        "rlc" => &["inductor", "l-kinds"],
        "radio" => &["ex-radio", "am", "superhet"],
        "heat" => &["heat", "r-pick"],
        "night" => &["night-light", "sensors", "q-switch"],
        "thermo" => &["thermometer", "sensors", "divider"],
        "blink" => &["first-sketch", "mcu", "sketch-ide", "mcu-pick"],
        "button" => &["pins", "switch-kinds", "first-sketch"],
        "knob" => &["pwm-adc", "pot-kinds", "pins"],
        "dusk" => &["night-code", "pwm-adc", "night-light"],
        "display" => &["i2c-oled", "display-kinds", "sketch-ide"],
        "voltmeter" => &["voltmeter", "pwm-adc", "i2c-oled"],
        "ir" => &["ir-module", "line-sensor", "ir-how", "sensor-kinds"],
        "counter" => &["ir-counter", "design-counter", "ir-how", "i2c-oled"],
        "tiny" => &["tiny-program", "tiny-what", "mcu-pick"],
        "pic" => &["pic-program", "pic-what", "pic-code", "crystal-kinds"],
        "pic84" => &["pic-pins", "pic-program", "pic-what"],
        "icsp" => &["pic-icsp", "pic-program", "pic-code"],
        "tone" => &["tone", "buzzer-kinds", "buzzer-pick"],
        "bell" => &["buzzer-kinds", "buzzer-pick", "switch-kinds"],
        // The circuits of 0.1.1: the lesson that is spoken about each first, where there
        // is one, and then the lessons about what it is made of.
        "regulator" => &["regulator", "zener", "heat", "supply-kinds"],
        "supply" => &["ex-supply", "transformer", "bridge-rectifier", "fuse", "diode", "c-uses"],
        "timer" => &["timer-555", "capacitor", "signal", "scope-measure"],
        "relay" => &["relay-diode", "q-switch", "inductor", "switch-kinds"],
        "threshold" => &["comparator", "ex-threshold", "opamp", "divider", "sensors"],
        "dimmer" => &["design-mains", "signal", "scope", "d-kinds"],
        "motor" => &["motor-pulses", "motor-figures", "q-switch", "pwm-adc", "inductor", "h-bridge", "design-robot"],
        "bridge" => &["h-bridge", "design-robot", "q-switch", "inductor"],
        "robot" => &["design-robot", "h-bridge", "pwm-adc", "first-sketch"],
        "servo" => &["ex-servo", "servo", "design-arm", "pwm-adc", "first-sketch"],
        "relay-board" => &["design-relay", "relay-diode", "q-switch", "pins", "switch-kinds"],
        "fet-board" => &["design-dimmer", "pwm-adc", "fet-kinds", "transistor"],
        "stepper" => &["design-blind", "inductor", "q-switch", "first-sketch", "sketch-ide"],
        "esp-servo" => &["servo", "esp32", "pwm-adc", "first-sketch", "pins"],
        "esp-blink" => &["esp32", "first-sketch", "mcu", "pins", "mcu-pick"],
        "esp-button" => &["esp32", "pins", "switch-kinds", "first-sketch", "mcu"],
        "esp-motion" => &["design-tilt", "i2c-oled", "sensors", "sensor-kinds"],
        "esp-sine" => &["design-sine", "pwm-adc", "signal", "scope-measure"],
        // The circuits with Wi-Fi.
        "esp-web" => &["design-page", "esp32", "first-sketch", "pins"],
        "esp-mirror" => &["esp-boards", "design-page", "esp32", "first-sketch"],
        "esp-socket" => &["esp-socket", "design-page", "esp32", "pwm-adc", "divider"],
        "esp-now" => &["esp-now", "esp32", "first-sketch", "digital", "pins"],
        "esp-time" => &["design-clock", "esp32", "first-sketch", "mcu"],
        "esp-mqtt" => &["design-broker", "esp32", "first-sketch", "pins"],
        "esp-oled" => &["design-clock", "i2c-oled", "display-kinds", "first-sketch"],
        // The circuits of a supply that gives way.
        "brownout" => &["design-arm", "regulator", "supply-kinds", "servo", "heat"],
        "esp-coin" => &["supply-kinds", "design-arm", "esp32", "mcu"],
        // A brushless motor is told what a servo is told, and lives on a battery.
        "brushless" => &["design-drone", "servo", "pwm-adc", "supply-kinds", "first-sketch"],
        // Two boards and the air between them.
        "nrf-link" => &["design-link", "spi-wires", "net-label", "digital", "linkbudget", "propagation", "first-sketch"],
        "lora-link" => &["design-tank", "lora-registers", "lora-chirp", "linkbudget", "noise", "propagation"],
        // The circuits of 0.1.17: three parts that had none, and the modules to build.
        "fuse" => &["fuse", "ex-supply", "ohm", "heat"],
        "jfet" => &["jfet", "transistor", "fet-kinds"],
        "latch" => &["thyristor", "design-mains", "q-switch"],
        "touch" => &["touch-switch", "transistor", "q-switch"],
        "water" => &["water-alarm", "touch-switch", "q-switch", "buzzer-kinds"],
        "rundown" => &["supply-kinds", "solve-battery-inside", "battery-tester", "led"],
        "battery-test" => &["battery-tester", "comparator", "divider"],
        "continuity" => &["continuity-tester", "comparator", "divider", "buzzer-kinds"],
        "fan" => &["heat-fan", "comparator", "thermometer", "motor-figures"],
        "servo-tester" => &["servo-tester", "timer-555", "servo"],
        "tone-decoder" => &["tone-decoder", "inductor", "comparator", "ex-radio"],
        "clap" => &["clap-switch", "thyristor", "transistor", "q-amp"],
        "intercom" => &["intercom", "opamp", "opamp-circuits", "clap-switch"],
        _ => &[],
    };
    ids.iter().filter_map(|id| lesson(id)).collect()
}

/// The lessons that go with an exercise of the radio bench, by its name.
pub fn lessons_for_exercise(exercise: &str) -> Vec<usize> {
    let ids: &[&str] = match exercise {
        "chip" => &["smith", "lmatch", "smithhand", "handbench", "pcb-antenna", "pattern"],
        "drawer" => &["moving", "smithhand", "handbench"],
        "lora" => &["monopole", "lora-chirp", "reach", "pattern"],
        "cable" => &["line", "dipole", "pattern"],
        "swr" => &["swr", "returnloss", "line"],
        "nrf" => &["db", "linkbudget", "digital"],
        "folded" => &["dipole", "lmatch", "handbench"],
        _ => &["bench", "chart"],
    };
    ids.iter().filter_map(|id| lesson(id)).collect()
}

/// The lessons about an antenna of the radio bench, by its name.
pub fn lessons_for_antenna(name: &str) -> Vec<usize> {
    let lower = name.to_lowercase();
    let ids: &[&str] = if lower.contains("yagi") {
        &["yagi", "antenna-basics", "pattern"]
    } else if lower.contains("dipole") {
        &["dipole", "antenna-basics", "pattern"]
    } else if lower.contains("whip") || lower.contains("spring") {
        &["monopole", "antenna-basics", "pattern"]
    } else if lower.contains("chip") || lower.contains("johanson") || lower.contains("inverted") {
        &["pcb-antenna", "board-antenna", "antenna-basics", "pattern"]
    } else {
        &["antenna-basics", "pattern"]
    };
    ids.iter().filter_map(|id| lesson(id)).collect()
}

/// The lesson that works through a twin of a practice problem, by the name of the problem.
pub fn lesson_for_problem(problem: &str) -> Option<usize> {
    TOURS
        .iter()
        .position(|tour| matches!(tour.start, Start::Like(id, _) if id == problem))
}

/// The lesson that goes with a practice problem, by the name of its topic.
pub fn lesson_for_topic(topic: &str) -> Option<usize> {
    let lower = topic.to_lowercase();
    let id = if lower.contains("ohm") {
        "ohm"
    } else if lower.contains("several resistors") {
        "r-combine"
    } else if lower.contains("capacitor") {
        "capacitor"
    } else if lower.contains("diode") {
        "diode"
    } else if lower.contains("transistor") || lower.contains("mosfet") {
        "transistor"
    } else if lower.contains("op-amp") {
        "opamp"
    } else {
        return None;
    };
    TOURS.iter().position(|tour| tour.id == id)
}

/// The pointer on its way to where the next thing is done.
struct Aim {
    command: Command,
    from: Pos2,
    to: Pos2,
    since: f64,
}

/// A lesson that is being watched.
pub struct Player {
    pub tour: usize,
    pub step: usize,
    /// The hands of the lesson: what it does goes through here, as a script's does.
    pub script: Script,
    /// What this step still has to do.
    queue: VecDeque<Command>,
    /// When this step began, and how long its words take.
    began: f64,
    words: f64,
    /// Whether the words are being spoken, or only shown.
    voiced: bool,
    /// A recording that could not be spoken yet, because the speakers were not open: it is
    /// tried again for a few seconds.
    unspoken: Option<voice::Clip>,
    aim: Option<Aim>,
    /// Something was handed to the hands and is being done.
    busy: bool,
    rest_until: f64,
    /// Since when the next thing to do has not found its place on the screen.
    waiting_since: Option<f64>,
    /// Where the pointer of the lesson is, and whether it has been anywhere yet.
    cursor: Pos2,
    cursor_shown: bool,
    /// Where the pointer ends up once a drag is done.
    cursor_after: Option<Pos2>,
    /// Where this step last did something, and when: the light keeps to it for a moment.
    acted: Option<Pos2>,
    acted_at: f64,
    /// The last click and the last key, and when: each is shown for a moment.
    click: Option<(Pos2, f64)>,
    key: Option<(String, f64)>,
    pub paused: bool,
    paused_at: f64,
    /// The lesson waits at the end of every step until it is told to go on.
    waits: bool,
    /// It is waiting now; and it has been told to go on.
    waiting: bool,
    go: bool,
    /// The step before this one showed the same stage of the same drawing: nothing in it is
    /// new, so nothing comes in.
    same_board: bool,
    /// Since when the lesson has been over: the bar stays for a while and offers the next.
    pub(crate) ended: Option<f64>,
    /// Where the light is.
    light: Option<Rect>,
    /// Where the bar with the words is: real clicks on it get through. And when it last
    /// moved: it goes out of the way of what a step lights and presses, and takes a
    /// quarter of a second over it.
    bar: Rect,
    bar_moved: f64,
    /// No voice and next to no waiting: for a run that only checks that a lesson works.
    quick: bool,
    /// For a run that checks the lessons: this step is over and waits for its picture to
    /// be taken; and the picture has been taken.
    wants_picture: bool,
    pictured: bool,
    /// What the light of this step is on, by its name, and where; and what this step had
    /// to press and could not find on the screen.
    lit: Option<(String, Rect)>,
    lost: Vec<String>,
    /// In the presentation: how long this step rests when its words are over, if it asked
    /// for a time of its own (`hold 3`): for something that has to be seen to its end.
    hold: Option<f64>,
    /// Since when the hands have had nothing to do: in the presentation the pointer goes
    /// away after a moment of that.
    idle_since: f64,
    /// The tag that names what is lit, while there is one.
    tag: Option<Tag>,
}

/// The tag that names what a lesson has its light on, and where it has been put.
struct Tag {
    says: String,
    /// What it was put by: where the light of the step belongs.
    by: Rect,
    /// Where it sits, from the upper left corner of that.
    from: egui::Vec2,
    /// When it was put there: it is not moved again at once.
    since: f64,
    /// Where it was drawn in the last frame.
    at: Rect,
}

/// How wide the sheet of a worked problem is, and how much of the canvas it stands over.
pub const SHEET_WIDE: f32 = 348.0;

/// How long things take: before the hands begin, for the pointer to get somewhere, between
/// two things done, and after a step. And the same for a run in a hurry.
const PACE: [f64; 4] = [1.3, 0.9, 0.6, 1.5];
const QUICK: [f64; 4] = [0.04, 0.07, 0.04, 0.08];
/// How long a step of the presentation rests when its words are over, unless it says.
const SHOW_REST: f64 = 1.7;

/// How long words take to say when there is no recording of them.
fn reading_seconds(text: &str) -> f64 {
    0.9 + 0.062 * text.chars().count() as f64
}

/// A key as it is written on a keyboard.
fn key_label(key: egui::Key, modifiers: egui::Modifiers) -> String {
    let name = match key {
        egui::Key::Escape => "Esc",
        other => other.name(),
    };
    if modifiers.ctrl || modifiers.command {
        format!("Ctrl+{name}")
    } else {
        name.to_owned()
    }
}

impl App {
    /// Begins a lesson: sets the stage for it and takes the first step.
    pub(crate) fn start_tour(&mut self, index: usize) {
        let Some(tour) = TOURS.get(index) else {
            return;
        };
        // While the opening plays, the lesson waits for it.
        if self.intro.showing() {
            self.tour_wanted = Some(index);
            return;
        }
        // A lesson of the Arcade Club begins with a circuit of the club: where nobody is
        // signed in, the page where a member signs in opens in its place.
        if !crate::edition::has_lesson(tour) {
            self.club_only(&format!("The lesson \"{}\"", tour.title));
            return;
        }
        self.audio.hush();
        self.practice = None;
        self.about_open = false;
        self.club.open = false;
        self.home_open = false;
        self.apply_open = false;
        self.dark = false;
        // A window with a sketch in it, left open, would cover what the lesson shows; and
        // so would the plot of a frequency response, and the window of the broker that a
        // lesson before this one opened.
        self.ide = None;
        self.close_response();
        self.broker_open = false;
        match tour.start {
            Start::New => {
                self.path = None;
                self.load_doc(Doc::default());
            }
            Start::Example(id) => {
                if let Some(example) = crate::examples::find(id) {
                    self.path = None;
                    self.load_doc((example.build)());
                }
            }
            Start::Radio(id) => {
                let lesson = crate::radio::LESSONS
                    .iter()
                    .position(|lesson| lesson.id == id)
                    .unwrap_or(0);
                self.open_radio(Some(lesson));
            }
            Start::Like(id, values) => {
                if let Some(problem) = crate::practice::PROBLEMS.iter().find(|problem| problem.id == id) {
                    self.path = None;
                    self.load_doc((problem.build)());
                    for (name, value) in values.split(';').filter_map(|pair| pair.split_once('=')) {
                        self.apply_set(name.trim(), value.trim());
                    }
                    // A problem that asks for a prediction is dark until it is answered, and
                    // so is its twin until the working is done.
                    self.dark = problem.kind == crate::practice::Kind::Predict;
                }
            }
        }
        self.editor.tool = Tool::Select;
        self.view_mode = ViewMode::Schematic;
        let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 700.0));
        self.tour = Some(Player {
            tour: index,
            step: 0,
            script: Script::default(),
            queue: VecDeque::new(),
            began: self.clock,
            words: 0.0,
            voiced: false,
            unspoken: None,
            aim: None,
            busy: false,
            rest_until: 0.0,
            waiting_since: None,
            cursor: screen.center(),
            cursor_shown: false,
            cursor_after: None,
            acted: None,
            acted_at: 0.0,
            click: None,
            key: None,
            paused: false,
            paused_at: 0.0,
            waits: self.settings.wait_for_me,
            waiting: false,
            go: false,
            same_board: false,
            ended: None,
            light: None,
            bar: Rect::NOTHING,
            bar_moved: 0.0,
            quick: self.quick_tours,
            wants_picture: false,
            pictured: false,
            lit: None,
            lost: Vec::new(),
            hold: None,
            idle_since: 0.0,
            tag: None,
        });
        self.enter_step();
    }

    /// Takes up the step the lesson is at: its words begin, and what it does is lined up.
    fn enter_step(&mut self) {
        let clock = self.clock;
        let Some(player) = self.tour.as_mut() else {
            return;
        };
        let tour = &TOURS[player.tour];
        let step = &tour.steps[player.step];
        player.queue = match script::parse(step.act) {
            Ok(commands) => commands.into(),
            Err(error) => {
                eprintln!("lesson {}, step {}: {error}", tour.id, player.step + 1);
                VecDeque::new()
            }
        };
        player.began = clock;
        player.rest_until = clock;
        player.waiting_since = None;
        player.acted = None;
        player.waiting = false;
        player.go = false;
        player.wants_picture = false;
        player.pictured = false;
        player.lost.clear();
        player.hold = None;
        player.same_board = player.step > 0 && step.show.is_some() && tour.steps[player.step - 1].show == step.show;
        player.voiced = false;
        player.words = if player.quick {
            0.2
        } else {
            reading_seconds(step.say)
        };
        player.unspoken = None;
        if !player.quick {
            // A film takes the voice as it was recorded; the application its packed copy.
            let plain = self
                .film
                .as_ref()
                .and_then(|film| film.voice.as_deref())
                .and_then(|folder| voice::plain(folder, tour.id, player.step));
            if let Some(clip) = plain.or_else(|| voice::clip(tour.id, player.step, step.say)) {
                if self.audio.say(clip.samples.clone(), clip.rate) {
                    player.voiced = true;
                    player.words = clip.seconds();
                } else if self.audio.on {
                    // The speakers are still being opened: a moment later they will be.
                    player.unspoken = Some(clip);
                }
            }
        }
        let (number, seconds) = (player.step, player.words);
        self.film_cue(number, step.say, seconds);
    }

    /// The last step of the lesson is over. The bar stays where it is and offers the lesson
    /// that comes next, while the application is the watcher's again. A lesson that hands
    /// over to a practice problem, a run that only checks, and a film are simply over.
    fn end_tour(&mut self) {
        let Some(player) = self.tour.as_ref() else {
            return;
        };
        let tour = &TOURS[player.tour];
        if player.quick || self.film.is_some() || tour.course == Course::Practice {
            self.stop_tour(true);
            return;
        }
        self.mark_watched(tour.id);
        self.audio.hush();
        self.sound(Sound::Solved);
        let clock = self.clock;
        if let Some(player) = self.tour.as_mut() {
            player.ended = Some(clock);
            player.light = None;
            player.aim = None;
            player.cursor_shown = false;
        }
    }

    fn mark_watched(&mut self, id: &str) {
        if !self.settings.watched.iter().any(|watched| watched == id) {
            self.settings.watched.push(id.to_owned());
            self.settings.save();
        }
    }

    /// Ends the lesson. What it built stays.
    pub(crate) fn stop_tour(&mut self, finished: bool) {
        let Some(player) = self.tour.take() else {
            return;
        };
        self.audio.hush();
        self.dark = false;
        if matches!(TOURS[player.tour].start, Start::Like(..)) && !self.editor.moved {
            self.editor.fitted = false;
        }
        if finished && self.show.on {
            // The presentation ends with the closing, and says nothing more.
            return;
        }
        if finished {
            let tour = &TOURS[player.tour];
            self.mark_watched(tour.id);
            self.sound(Sound::Solved);
            if tour.course == Course::Practice {
                self.toast("Your turn: the same steps, with your numbers.", theme::GREEN);
            } else {
                self.toast(
                    &format!("That was \"{}\". Now it is yours to play with.", tour.title),
                    theme::GREEN,
                );
            }
        }
    }

    fn hold_tour(&mut self, hold: bool) {
        let clock = self.clock;
        let Some(player) = self.tour.as_mut() else {
            return;
        };
        if player.paused == hold {
            return;
        }
        player.paused = hold;
        if hold {
            player.paused_at = clock;
        } else {
            // Everything that was to happen happens that much later.
            let held = clock - player.paused_at;
            player.began += held;
            player.rest_until += held;
            if let Some(aim) = player.aim.as_mut() {
                aim.since += held;
            }
            if let Some(since) = player.waiting_since.as_mut() {
                *since += held;
            }
        }
        self.audio.hold_speech(hold);
    }

    /// Goes straight to the end of this step: what it still had to do is done at once.
    fn skip_step(&mut self) {
        let clock = self.clock;
        self.audio.hush();
        let Some(player) = self.tour.as_mut() else {
            return;
        };
        if let Some(aim) = player.aim.take() {
            player.script.push([aim.command]);
        }
        let rest: Vec<Command> = player.queue.drain(..).collect();
        player.script.push(rest);
        player.busy = true;
        player.words = 0.0;
        player.go = true;
        player.began = clock - 60.0;
        if player.paused {
            self.hold_tour(false);
        }
    }

    /// Goes to a step of the lesson, counted from 1, and holds it there with everything of
    /// it showing: for a picture of it. What the steps before it would have done is not done.
    pub(crate) fn tour_step(&mut self, step: usize) {
        let Some(player) = self.tour.as_mut() else {
            return;
        };
        player.step = step.saturating_sub(1).min(TOURS[player.tour].steps.len() - 1);
        self.audio.hush();
        self.enter_step();
        self.hold_tour(true);
        if let Some(player) = self.tour.as_mut() {
            player.same_board = true;
            player.queue.clear();
        }
    }

    /// Says the words of this step once more. What the step did stays done.
    fn repeat_step(&mut self) {
        let clock = self.clock;
        let Some(player) = self.tour.as_mut() else {
            return;
        };
        let tour = &TOURS[player.tour];
        let step = &tour.steps[player.step];
        player.began = clock;
        player.waiting = false;
        player.go = false;
        player.same_board = false;
        if player.voiced {
            if let Some(clip) = voice::clip(tour.id, player.step, step.say) {
                self.audio.say(clip.samples.clone(), clip.rate);
            }
        }
        if self.tour.as_ref().is_some_and(|player| player.paused) {
            self.hold_tour(false);
        }
    }

    /// The keys of a lesson that is playing, and the real mouse kept off the work: while it
    /// plays, only the bar with the words answers to clicks.
    pub(crate) fn tour_input(&mut self, raw_input: &mut egui::RawInput) {
        let Some(player) = self.tour.as_ref() else {
            return;
        };
        // Over, as when held, the application is the watcher's.
        let ended = player.ended.is_some();
        let (bar, paused) = (player.bar, player.paused || ended);
        let next = next_lesson(player.tour);
        let mut stop = false;
        let mut toggle = false;
        let mut skip = false;
        let mut pointer = self.real_pointer;
        raw_input.events.retain(|event| match event {
            egui::Event::Key {
                key, pressed, repeat, ..
            } => {
                let mine = matches!(key, egui::Key::Escape | egui::Key::ArrowRight)
                    || (*key == egui::Key::Space && !ended);
                if mine && *pressed && !*repeat {
                    match key {
                        egui::Key::Escape => stop = true,
                        egui::Key::Space => toggle = true,
                        _ => skip = true,
                    }
                }
                !mine
            }
            egui::Event::PointerMoved(pos) => {
                pointer = Some(*pos);
                true
            }
            // Held, the lesson lets go of the application; playing, it keeps it.
            egui::Event::PointerButton { pos, .. } => paused || bar.contains(*pos),
            egui::Event::MouseWheel { .. } | egui::Event::Zoom(_) => {
                paused || pointer.is_some_and(|pos| bar.contains(pos))
            }
            _ => true,
        });
        self.real_pointer = pointer;
        if ended {
            // Esc puts the bar away; the right arrow goes on to the next lesson.
            if stop {
                self.stop_tour(false);
            } else if skip {
                self.stop_tour(false);
                if let Some(next) = next {
                    self.request(Leaving::Tour(next));
                }
            }
            return;
        }
        if stop {
            self.stop_tour(false);
        } else if skip {
            self.skip_step();
        } else if toggle {
            // A lesson that waits for the watcher goes on; one that plays is held.
            match self.tour.as_mut() {
                Some(player) if player.waiting => player.go = true,
                _ => self.hold_tour(!paused),
            }
        }
    }

    /// Moves the lesson on: the pointer on its way, the next thing done, the next step taken.
    pub(crate) fn tour_tick(&mut self) {
        if let Some(index) = self.tour_wanted {
            if !self.intro.showing() {
                self.tour_wanted = None;
                self.start_tour(index);
            }
            return;
        }
        let clock = self.clock;
        let Some(mut player) = self.tour.take() else {
            return;
        };
        if let Some(since) = player.ended {
            // The card at the end goes away by itself after a while.
            self.tour = Some(player);
            if clock - since > 40.0 {
                self.stop_tour(false);
            }
            return;
        }
        if player.paused || self.pending.is_some() {
            self.tour = Some(player);
            return;
        }
        // Words that could not be spoken when the step began are spoken as soon as the
        // speakers are there, and the step begins again with them.
        if let Some(clip) = player.unspoken.take() {
            if self.audio.say(clip.samples.clone(), clip.rate) {
                player.voiced = true;
                player.words = clip.seconds();
                player.began = clock;
                player.rest_until = clock;
            } else if clock - player.began < 4.0 && player.aim.is_none() && !player.busy {
                player.unspoken = Some(clip);
                self.tour = Some(player);
                return;
            }
        }
        let [lead, glide, rest, after] = if player.quick { QUICK } else { PACE };
        // The hands wait until the voice has said what they are about to do: a third of the
        // way into its words. In the presentation a step begins with its picture: there
        // they do not wait.
        let lead = if self.show.on { lead.min(0.3) } else { lead.max(0.35 * player.words) };
        // And there a step rests for as long as it asked to, or a little longer than a
        // lesson does: the picture is the point of it.
        let after = if self.show.on && !player.quick { player.hold.unwrap_or(SHOW_REST) } else { after };
        if let Some(aim) = &player.aim {
            let share = ((clock - aim.since) / glide).clamp(0.0, 1.0) as f32;
            let eased = share * share * (3.0 - 2.0 * share);
            player.cursor = aim.from + (aim.to - aim.from) * eased;
            player.cursor_shown = true;
            // The bar with the words goes out of the way of what is pressed, and takes a
            // quarter of a second over it. A hand that is there sooner waits until the bar
            // has gone and stands still: a press under the bar is a press on the bar, and
            // on its cross that puts the lesson away. A lesson that is played in a hurry,
            // as a run that checks the lessons plays it, has such a hand.
            let in_the_way = (player.bar.expand(6.0).contains(aim.to) || clock - player.bar_moved < 0.06) && clock - aim.since < glide + 1.5;
            if share >= 1.0 && !in_the_way {
                let aim = player.aim.take().expect("checked above");
                if matches!(aim.command, Command::Click(..) | Command::Pick(_) | Command::Drag(..)) {
                    player.click = Some((aim.to, clock));
                }
                player.acted = Some(aim.to);
                player.acted_at = clock;
                if let Command::Drag(_, to) = &aim.command {
                    player.cursor_after = self.place_on_screen(to);
                }
                player.script.push([aim.command]);
                player.busy = true;
            }
        } else if player.busy {
            if !player.script.is_active() {
                player.busy = false;
                player.idle_since = clock;
                player.rest_until = clock + rest;
                if let Some(end) = player.cursor_after.take() {
                    player.cursor = end;
                }
            }
        } else if clock >= player.rest_until && clock - player.began >= lead {
            // What the presentation is asked for takes no time: it is done at once, and
            // with it whatever comes next. Only its ring is waited for: what follows a
            // ring is done when the picture has gone dark.
            while let Some(Command::Show(key, value)) = player.queue.front().cloned() {
                player.queue.pop_front();
                match key.as_str() {
                    "hold" => player.hold = value.trim().parse().ok(),
                    // A pause for the hands: what comes next waits that long. Only the
                    // presentation has them; a lesson goes by its voice.
                    "beat" => {
                        if self.show.on && !player.quick {
                            player.rest_until = clock + value.trim().parse::<f64>().unwrap_or(0.0);
                            self.tour = Some(player);
                            return;
                        }
                    }
                    _ => self.show_ask(&key, &value),
                }
            }
            if self.show.on && self.show_closing_ring() {
                self.tour = Some(player);
                return;
            }
            if let Some(command) = player.queue.front().cloned() {
                // Where the pointer has to be for it. `Some(None)`: it has a place, which is
                // not on the screen (yet).
                let place = match &command {
                    Command::Click(place, ..)
                    | Command::Move(place)
                    | Command::Scroll(place, _)
                    | Command::Drag(place, _) => Some(self.place_on_screen(place)),
                    Command::Pick(title) => {
                        let shelf = self.spot_rect("palette");
                        let tile = self
                            .spot_rect(&format!("tile:{title}"))
                            .map(|tile| tile.center())
                            .filter(|center| shelf.is_some_and(|shelf| shelf.contains(*center)));
                        match tile {
                            Some(center) => Some(Some(center)),
                            // Scrolled out of sight: it is picked without the pointer.
                            None => None,
                        }
                    }
                    _ => None,
                };
                match place {
                    Some(Some(to)) => {
                        player.queue.pop_front();
                        player.waiting_since = None;
                        player.aim = Some(Aim {
                            command,
                            from: player.cursor,
                            to,
                            since: clock,
                        });
                    }
                    Some(None) if clock - *player.waiting_since.get_or_insert(clock) < 3.0 => {}
                    _ => {
                        player.queue.pop_front();
                        // Its place never came on the screen: it is done blind, and a
                        // run that checks the lessons says so.
                        if player.waiting_since.is_some() {
                            player.lost.push(format!("{command:?}"));
                        }
                        player.waiting_since = None;
                        if let Command::Key(key, modifiers) = &command {
                            player.key = Some((key_label(*key, *modifiers), clock));
                        }
                        player.script.push([command]);
                        player.busy = true;
                    }
                }
            } else if clock - player.began >= player.words + after {
                // The voice may be behind the clock: wireless earphones start late, and a busy
                // computer keeps it waiting. A sentence is not cut short for that. The step
                // waits until it has been said, though not for ever.
                let behind = clock - player.began - player.words - after;
                if player.voiced && !player.quick && self.film.is_none() && behind < 4.0 && self.audio.speaking() {
                    self.tour = Some(player);
                    return;
                }
                // A run that checks the lessons takes a picture of every step first,
                // with everything of the step there.
                if (self.audit.is_some() || self.looked_at) && !player.pictured {
                    player.wants_picture = true;
                    player.same_board = true;
                    self.tour = Some(player);
                    return;
                }
                // In its own time, or in the watcher's.
                if player.waits && !player.go && !player.quick {
                    player.waiting = true;
                    self.tour = Some(player);
                    return;
                }
                if player.step + 1 < TOURS[player.tour].steps.len() {
                    player.step += 1;
                    self.tour = Some(player);
                    self.enter_step();
                } else {
                    self.tour = Some(player);
                    self.end_tour();
                }
                return;
            }
        }
        self.tour = Some(player);
    }

    /// For a run that checks the lessons: the lesson and the step it is at, whether that
    /// step is over and waits for its picture, and what there is to say of it.
    pub(crate) fn tour_waits_for_picture(&self) -> Option<(usize, usize, bool, serde_json::Value)> {
        let player = self.tour.as_ref()?;
        let tour = &TOURS[player.tour];
        let step = &tour.steps[player.step];
        let parts = crate::inspector::PANEL_PARTS;
        let names_parts = !step.look.is_empty() && step.look.split('+').all(|name| parts.contains(&name));
        let lit = player.lit.as_ref();
        // What is wrong with it, if anything: a light that was meant and is not there, a
        // part of the panel that was meant and the whole panel lit instead, a light that
        // is mostly off the screen, something to press that was never found.
        let mut wrong: Vec<String> = Vec::new();
        if step.show.is_none() || matches!(step.show, Some((Figure::Sheet(_), _))) {
            match lit {
                None if !step.look.is_empty() => wrong.push(format!("nothing is lit, and `{}` was meant", step.look)),
                Some((name, _)) if names_parts && name == "inspector" => {
                    wrong.push(format!("the whole panel is lit: `{}` was not found in it", step.look));
                }
                Some((_, rect)) if rect.width() < 24.0 || rect.height() < 18.0 => {
                    wrong.push(format!("the light is {:.0} by {:.0} points", rect.width(), rect.height()));
                }
                // What is taken from the parts is lit where it was put down.
                Some((name, _)) if step.look != "palette" && step.look != "inspector" && step.look != "panel" => {
                    let meant = step.look.split('+').next().unwrap_or_default();
                    if name != meant {
                        wrong.push(format!("the light is on `{name}`, and `{meant}` was meant"));
                    }
                }
                _ => {}
            }
        }
        for lost in &player.lost {
            wrong.push(format!("not found on the screen: {lost}"));
        }
        if let Some(error) = &self.snap.error {
            if self.workspace != crate::radio::Workspace::Radio && !self.doc.parts.is_empty() {
                wrong.push(format!("the circuit cannot be worked out: {error}"));
            }
        }
        let facts = serde_json::json!({
            "lesson": tour.id,
            "step": player.step + 1,
            "look": step.look,
            "does": step.act,
            "board": step.show.is_some(),
            "lit": lit.map(|(name, _)| name.clone()),
            "place": lit.map(|(_, rect)| [rect.left().round(), rect.top().round(), rect.right().round(), rect.bottom().round()]),
            "wrong": wrong,
        });
        Some((player.tour, player.step, player.wants_picture && !player.pictured, facts))
    }

    /// The picture of this step has been taken: the lesson goes on.
    pub(crate) fn tour_pictured(&mut self) {
        if let Some(player) = self.tour.as_mut() {
            player.pictured = true;
            player.wants_picture = false;
        }
    }

    /// Whether the lesson being watched has a sheet of working standing over the left of
    /// the canvas.
    pub(crate) fn tour_has_sheet(&self) -> bool {
        self.tour
            .as_ref()
            .is_some_and(|player| matches!(TOURS[player.tour].start, Start::Like(..)))
    }

    /// Where a place is that a step names, a part of the circuit included: for the camera
    /// of the presentation. Nothing is asked to scroll into sight for it.
    pub(crate) fn tour_place(&self, name: &str) -> Option<Rect> {
        if name.starts_with("part:") {
            return self.tour_look(name);
        }
        self.spot_rect(name)
    }

    /// Where the light of a step goes.
    fn tour_look(&self, look: &str) -> Option<Rect> {
        if look.is_empty() {
            return None;
        }
        if let Some(name) = look.strip_prefix("part:") {
            if self.view_blend > 0.5 || !self.editor.fitted {
                return self.spot_rect("canvas");
            }
            let part = self.doc.parts.iter().find(|part| part.name == name)?;
            let view = self.editor.view;
            let center = view.to_screen(part.pos.x as f32, part.pos.y as f32);
            return Some(Rect::from_center_size(
                center,
                egui::vec2(7.0 * view.zoom, 6.0 * view.zoom),
            ));
        }
        self.spot_seen(look)
    }

    /// Where the light of a step goes, and the name of what it is on. A step that lights
    /// the panel on the right lights the part of it that is meant: the one the lesson names
    /// (`now`, `values`, `formulas`, two of them as `values+now`, and the others of
    /// [`crate::inspector::PANEL_PARTS`]), or, for a step that only says `inspector`, the
    /// one its words are about. A part that is scrolled out of sight is brought into it;
    /// `panel` is the whole panel and nothing less.
    fn tour_look_closely(&self, look: &str, say: &str, act: &str) -> Option<(Rect, String)> {
        let whole = |name: &str| self.tour_look("inspector").map(|rect| (rect, name.to_owned()));
        if look == "panel" {
            return whole("inspector");
        }
        let parts = crate::inspector::PANEL_PARTS;
        let named: Vec<&str> = look.split('+').collect();
        if !look.is_empty() && named.iter().all(|name| parts.contains(name)) {
            // The first that is named is asked for last, and so it is the one brought into
            // sight when both are out of it; what is in sight of them is lit together.
            let mut lit: Option<Rect> = None;
            for name in named.iter().rev() {
                if let Some(rect) = self.spot_seen(name) {
                    lit = Some(lit.map_or(rect, |lit| lit.union(rect)));
                }
            }
            return match lit {
                Some(rect) => Some((rect, named[0].to_owned())),
                None => whole("inspector"),
            };
        }
        if look != "inspector" {
            return self.tour_look(look).map(|rect| (rect, look.to_owned()));
        }
        let say = say.to_lowercase();
        let about = |words: &[&str]| words.iter().any(|word| say.contains(word));
        // A value is changed here when the step sets something of the part in hand.
        let chosen = match self.editor.sel_parts.as_slice() {
            [one] => self.doc.part(*one).map(|part| part.name.as_str()),
            _ => None,
        };
        let sets = chosen.is_some_and(|name| act.contains(&format!("set {name}=")));
        let part = if about(&["serial.print", "prints"]) {
            Some("it-says")
        } else if about(&["sketch", "the program"]) {
            // A board with a radio heads its program "Its sketch".
            Some(if self.spot_rect("its-sketch").is_some() { "its-sketch" } else { "its-program" })
        } else if about(&["formula"]) && !about(&["right now", "is doing"]) {
            Some("formulas")
        } else if about(&["part number", "its type", "which one", "its kind"]) && self.spot_rect("which").is_some() {
            // The kind of a part is chosen in the card under "Which one".
            Some("which")
        } else if sets || about(&["change", "choose", "make it", "made as", "its value", "rating", "colour", "part number", "its type", "slider", "move "]) {
            Some("values")
        } else if about(&["reads", "numbers", "right now", "voltage", "current", " ma", "heat", "watt", "is doing"]) {
            Some("now")
        } else {
            None
        };
        match part.and_then(|part| self.spot_seen(part).map(|rect| (rect, part.to_owned()))) {
            Some(lit) => Some(lit),
            None => whole("inspector"),
        }
    }

    /// What a lesson puts over the application: the light, the pointer, and the bar with
    /// the words.
    pub(crate) fn tour_ui(&mut self, ctx: &egui::Context) {
        let clock = self.clock;
        let Some(mut player) = self.tour.take() else {
            return;
        };
        let tour = &TOURS[player.tour];
        let step = &tour.steps[player.step];
        let screen = ctx.screen_rect();

        // Over: nothing is lit or covered any more. The bar says so and offers what is next.
        if player.ended.is_some() {
            let index = player.tour;
            let next = next_lesson(index);
            let clock = self.clock;
            let width = (screen.width() - 56.0).min(760.0);
            let mut pressed = None;
            let area = egui::Area::new(Id::new("lesson bar"))
                .order(Order::Foreground)
                .fixed_pos(Pos2::new(screen.center().x - 0.5 * width, screen.bottom() - 118.0))
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(theme::PANEL_RAISED)
                        .stroke(Stroke::new(1.0, theme::BORDER))
                        .corner_radius(14.0)
                        .shadow(egui::Shadow {
                            offset: [0, 8],
                            blur: 28,
                            spread: 0,
                            color: Color32::from_black_alpha(140),
                        })
                        .inner_margin(Margin::symmetric(14, 12))
                        .show(ui, |ui| {
                            ui.set_width(width - 28.0);
                            pressed = end_card(ui, tour, next.map(|next| &TOURS[next]), clock);
                        });
                });
            player.bar = area.response.rect;
            self.tour = Some(player);
            match pressed {
                Some(Press::Skip) => {
                    self.stop_tour(false);
                    match next {
                        Some(next) => self.request(Leaving::Tour(next)),
                        None => self.watch_open = true,
                    }
                }
                Some(Press::Again) => self.start_tour(index),
                Some(Press::Stop) => self.stop_tour(false),
                _ => {}
            }
            return;
        }

        // The light: everything else is dimmed a little, and it moves from place to place.
        let looked = self.tour_look_closely(step.look, step.say, step.act);
        let mut lit_name = looked.as_ref().map(|(_, name)| name.clone());
        let mut target = looked.map(|(rect, _)| rect);
        // What is being done is never left in the dark: when the pointer goes out of the
        // light, the light goes with it, to the part of the bench it is going to. When the
        // hands have done, the light goes back to what the step is about: a part is
        // clicked on the canvas, and then it is its readings that are spoken of. Only what
        // is taken from the parts stays lit where it was put down.
        let linger = if player.quick { 0.12 } else { 1.1 };
        let at_work = player.busy || !player.queue.is_empty() || step.look == "palette" || clock - player.acted_at < linger;
        let doing = player
            .aim
            .as_ref()
            .map(|aim| aim.to)
            .or(player.acted.filter(|_| at_work));
        if let (Some(doing), Some(lit)) = (doing, target) {
            if !lit.contains(doing) {
                let found = [
                    "palette", "canvas", "inspector", "scope", "chain", "chart", "readings", "sweep", "top",
                ]
                .iter()
                .filter_map(|name| self.spot_rect(name).map(|rect| (*name, rect)))
                .find(|(_, rect)| rect.contains(doing));
                target = found.map(|(_, rect)| rect);
                lit_name = found.map(|(name, _)| name.to_owned());
            }
        }
        let target = target.map(|rect| rect.intersect(screen).shrink(2.0));
        player.lit = match (&lit_name, target) {
            (Some(name), Some(rect)) => Some((name.clone(), rect)),
            _ => None,
        };
        let dt = ctx.input(|input| input.stable_dt).min(0.1);
        player.light = match (player.light, target) {
            // In a hurry, the light is where it belongs at once.
            (_, Some(target)) if player.quick => Some(target),
            (Some(now), Some(target)) => {
                let share = 1.0 - (-dt * 9.0).exp();
                Some(Rect::from_min_max(
                    now.min + (target.min - now.min) * share,
                    now.max + (target.max - now.max) * share,
                ))
            }
            (None, Some(target)) => Some(target.expand(24.0)),
            (_, None) => None,
        };
        let lit = ctx.animate_bool_with_time(Id::new("lesson lit"), player.light.is_some(), 0.25);
        // The bar with the words has two places, at the foot of the window and at its top,
        // and goes to the top when it would cover more of what is lit at the foot, or the
        // hands are at work down there.
        let width = (screen.width() - 56.0).min(840.0);
        let bar_high = if player.bar.height() > 20.0 { player.bar.height() } else { 112.0 };
        let bar_at = |top: f32| {
            Rect::from_min_size(
                Pos2::new(screen.center().x - 0.5 * width, screen.top() + top),
                egui::vec2(width, bar_high),
            )
        };
        let (below, above) = (bar_at(screen.height() - 142.0), bar_at(62.0));
        let bar_goes_up = |lit: Option<Rect>| {
            // How much of what is lit the bar would cover in each of its two places.
            let covered = |bar: Rect| {
                lit.map_or(0.0, |light| {
                    let both = light.intersect(bar);
                    if both.is_positive() {
                        both.area()
                    } else {
                        0.0
                    }
                })
            };
            covered(below) > covered(above) + 1.0 || doing.is_some_and(|doing| below.expand(26.0).contains(doing))
        };
        // Where the bar will be once the light is where it belongs. It may still be on
        // its way there, across the very place the name of what is lit is to have.
        let bar_rests = if bar_goes_up(target) { above } else { below };
        // A window that stands over the work, as the one of the board antenna does, stands
        // over the light as well: then the light, the bar and the pointer go one higher.
        let over_window = self.antenna.is_some() || self.apply_open;
        let (light_order, bar_order, pointer_order) = if over_window {
            (Order::Tooltip, Order::Debug, Order::Debug)
        } else {
            (Order::Middle, Order::Foreground, Order::Tooltip)
        };
        let painter = ctx.layer_painter(LayerId::new(light_order, Id::new(("lesson light", over_window))));
        // A sheet of working is not a board: it stands beside the circuit, which stays lit.
        let (board, sheet) = match step.show {
            Some((Figure::Sheet(lines), written)) => (None, Some((lines, written))),
            other => (other, None),
        };
        let since = if player.same_board {
            99.0
        } else if player.paused {
            player.paused_at - player.began
        } else {
            clock - player.began
        };
        // The board: for a step that explains with a drawing, the application steps back
        // into the dark and the drawing stands in front of it.
        let boarded = ctx.animate_bool_with_time(Id::new("lesson board"), board.is_some(), 0.3);
        if let Some((figure, stage)) = board {
            let wide = (screen.width() - 120.0).min(920.0);
            let high = 0.5 * wide + 30.0;
            let top = (0.5 * (screen.height() - 150.0 - high) + 16.0).max(54.0);
            let card = Rect::from_min_size(
                Pos2::new(screen.center().x - 0.5 * wide, screen.top() + top),
                egui::vec2(wide, high),
            );
            painter.rect_filled(screen, 0.0, Color32::from_black_alpha((188.0 * boarded) as u8));
            painter.rect_filled(card, 18.0, theme::with_alpha(theme::PANEL, boarded));
            painter.rect_stroke(
                card,
                18.0,
                Stroke::new(1.0, theme::with_alpha(theme::BORDER, boarded)),
                egui::StrokeKind::Inside,
            );
            if boarded > 0.6 {
                figures::draw(&painter, card.shrink2(egui::vec2(26.0, 18.0)), figure, stage, since as f32, clock);
            }
        }
        if let Some(light) = player.light {
            let dim = Color32::from_black_alpha((96.0 * lit) as u8);
            for shade in [
                Rect::from_min_max(screen.min, Pos2::new(screen.right(), light.top())),
                Rect::from_min_max(Pos2::new(screen.left(), light.bottom()), screen.max),
                Rect::from_min_max(
                    Pos2::new(screen.left(), light.top()),
                    Pos2::new(light.left(), light.bottom()),
                ),
                Rect::from_min_max(
                    Pos2::new(light.right(), light.top()),
                    Pos2::new(screen.right(), light.bottom()),
                ),
            ] {
                painter.rect_filled(shade, 0.0, dim);
            }
            let beat = ((clock * 0.8).fract()) as f32;
            painter.rect_stroke(
                light.expand(2.0 + 7.0 * beat),
                12.0,
                Stroke::new(1.2, theme::with_alpha(theme::GOLD, 0.5 * (1.0 - beat) * lit)),
                egui::StrokeKind::Outside,
            );
            painter.rect_stroke(
                light,
                10.0,
                Stroke::new(1.6, theme::with_alpha(theme::GOLD, 0.9 * lit)),
                egui::StrokeKind::Outside,
            );
            // What is lit is named: a tag on the rim of the light, with the sign of the
            // thing and a few words. It comes a moment after the light has arrived, and
            // sits where it lies on nothing that is written and on nothing to press: a
            // name that covers what it names tells nobody anything.
            let arrived = target.is_some_and(|target| (target.center() - light.center()).length() < 24.0);
            let named = ctx.animate_bool_with_time(Id::new("lesson light named"), arrived && board.is_none(), 0.2);
            let caption = lit_name.as_deref().and_then(|name| self.light_caption(name));
            match (caption, target) {
                (Some((icon, words)), Some(by)) if named > 0.0 => {
                    let galley = painter.layout_no_wrap(words.clone(), theme::medium(11.0), theme::CANVAS);
                    let size = egui::vec2(galley.size().x + 32.0, TAG_HIGH);
                    // The bar with the words and the sheet of a worked problem are drawn
                    // after it, and over it.
                    let mut keep_off = vec![bar_rests];
                    if let Some((lines, _)) = sheet {
                        keep_off.push(sheet_place(screen, lines.len()));
                    }
                    let taken = taken_so_far(ctx);
                    // It stays where it was put while the light is on the same thing and
                    // nothing has come under it, and is not moved twice in one moment.
                    let rests = if player.quick { 0.05 } else { 0.3 };
                    let stays = player.tag.as_ref().is_some_and(|tag| {
                        let same = tag.says == words && (tag.by.min - by.min).length() < 3.0 && (tag.by.max - by.max).length() < 3.0;
                        same && (clock - tag.since < rests || lies_on(Rect::from_min_size(by.min + tag.from, size), &keep_off, &taken) == 0.0)
                    });
                    if !stays {
                        let place = tag_place(by, size, screen, &keep_off, &taken);
                        player.tag = Some(Tag {
                            says: words,
                            by,
                            from: place - by.min,
                            since: clock,
                            at: Rect::NOTHING,
                        });
                    }
                    let from = player.tag.as_ref().map_or(egui::Vec2::ZERO, |tag| tag.from);
                    let tag = Rect::from_min_size(light.min + from + egui::vec2(0.0, 4.0 * (1.0 - named)), size);
                    let there = named * lit;
                    painter.rect_filled(tag, 10.0, theme::with_alpha(theme::GOLD, there));
                    icons::paint(
                        &painter,
                        Rect::from_center_size(Pos2::new(tag.left() + 14.0, tag.center().y), egui::vec2(11.0, 11.0)),
                        icon,
                        theme::with_alpha(theme::CANVAS, there),
                    );
                    painter.galley_with_override_text_color(
                        Pos2::new(tag.left() + 24.0, (tag.center().y - 0.5 * galley.size().y).round()),
                        galley,
                        theme::with_alpha(theme::CANVAS, there),
                    );
                    if let Some(kept) = &mut player.tag {
                        kept.at = tag;
                    }
                }
                _ => player.tag = None,
            }
        } else {
            player.tag = None;
        }

        // The sheet of a problem being worked out: on the left, over the parts, which nobody
        // needs while watching. The circuit keeps clear of it (`canvas_ui`).
        let sheeted = ctx.animate_bool_with_time(Id::new("lesson sheet"), sheet.is_some(), 0.25);
        if let Some((lines, written)) = sheet {
            figures::sheet(&painter, sheet_place(screen, lines.len()), lines, written, since as f32, sheeted);
        }

        // The bar with the words. It keeps out of the way of what is being shown: when the
        // light is low on the screen, the bar goes to the top.
        let low = bar_goes_up(player.light);
        let top = ctx.animate_value_with_time(
            Id::new("lesson bar top"),
            if low { 62.0 } else { screen.height() - 142.0 },
            0.25,
        );
        let mut pressed = None;
        let speaking = player.voiced && !player.paused && self.audio.speaking();
        let said = if player.paused {
            (player.paused_at - player.began) / player.words.max(0.1)
        } else {
            (clock - player.began) / player.words.max(0.1)
        };
        if self.show.on {
            // The presentation: Kisla in front of the work says the words, and there is
            // no bar. A film has a voice of its own to go by.
            let speaking = speaking || (self.film.is_some() && said < 1.0);
            self.show_presenter(ctx, step.say, speaking, said as f32);
        }
        if self.show.on {
            player.bar = Rect::NOTHING;
        } else {
            let area = egui::Area::new(Id::new(("lesson bar", over_window)))
                .order(bar_order)
                .fixed_pos(Pos2::new(screen.center().x - 0.5 * width, screen.top() + top))
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(theme::PANEL_RAISED)
                        .stroke(Stroke::new(1.0, theme::BORDER))
                        .corner_radius(14.0)
                        .shadow(egui::Shadow {
                            offset: [0, 8],
                            blur: 28,
                            spread: 0,
                            color: Color32::from_black_alpha(140),
                        })
                        .inner_margin(Margin::symmetric(14, 12))
                        .show(ui, |ui| {
                            ui.set_width(width - 28.0);
                            pressed = bar(ui, tour, &player, speaking, said as f32, clock);
                        });
                });
            if (area.response.rect.min - player.bar.min).length() > 0.5 {
                player.bar_moved = clock;
            }
            player.bar = area.response.rect;
        }

        // The pointer of the lesson, the click it has just made and the key it has just
        // pressed: on top of everything.
        let top_layer = ctx.layer_painter(LayerId::new(pointer_order, Id::new(("lesson pointer", over_window))));
        if let Some((at, when)) = player.click {
            let age = ((clock - when) / 0.5) as f32;
            if age < 1.0 {
                top_layer.circle_stroke(
                    at,
                    6.0 + 20.0 * theme::ease_out(age),
                    Stroke::new(2.0, theme::with_alpha(theme::GOLD, 1.0 - age)),
                );
            } else {
                player.click = None;
            }
        }
        if player.cursor_shown {
            if self.show.on {
                // In the presentation the pointer is there while it does something, and
                // goes a moment after: it is Kisla who is looked at, and a pointer that
                // rests on a thing makes that thing explain itself.
                let idle = if player.aim.is_some() || player.busy { 0.0 } else { clock - player.idle_since };
                let there = 1.0 - (((idle - 1.1) / 0.3) as f32).clamp(0.0, 1.0);
                if there > 0.0 {
                    let mut faded = top_layer.clone();
                    faded.set_opacity(there);
                    pointer(&faded, player.cursor);
                } else if !player.quick {
                    player.cursor_shown = false;
                    player.script.push([Command::Away]);
                }
            } else {
                pointer(&top_layer, player.cursor);
            }
        }
        if let Some((label, when)) = &player.key {
            let age = ((clock - *when) / 1.3) as f32;
            if age < 1.0 {
                let fade = (4.0 * (1.0 - age)).min(1.0);
                let galley = top_layer.layout_no_wrap(
                    label.clone(),
                    theme::mono_medium(17.0),
                    theme::with_alpha(Color32::WHITE, fade),
                );
                let size = egui::vec2((galley.size().x + 22.0).max(40.0), 38.0);
                let at = if player.cursor_shown {
                    player.cursor + egui::vec2(26.0, 26.0)
                } else {
                    screen.center() - 0.5 * size
                };
                let mut cap = Rect::from_min_size(at, size);
                // The key is shown for a moment, the name of what is lit stays: where the
                // two would meet, the key goes under the name.
                if let Some(name) = player.tag.as_ref().map(|tag| tag.at).filter(|name| name.is_positive() && name.expand(4.0).intersects(cap)) {
                    cap = cap.translate(egui::vec2(0.0, name.bottom() + 6.0 - cap.top()));
                }
                top_layer.rect_filled(
                    cap,
                    8.0,
                    theme::with_alpha(Color32::from_rgb(52, 52, 58), fade),
                );
                top_layer.rect_filled(
                    Rect::from_min_max(cap.min, cap.max - egui::vec2(0.0, 4.0)),
                    8.0,
                    theme::with_alpha(theme::PANEL_HOVER, fade),
                );
                top_layer.galley(
                    Pos2::new(
                        cap.center().x - 0.5 * galley.size().x,
                        cap.center().y - 2.0 - 0.5 * galley.size().y,
                    ),
                    galley,
                    Color32::WHITE,
                );
            } else {
                player.key = None;
            }
        }

        let index = player.tour;
        self.tour = Some(player);
        match pressed {
            Some(Press::Hold) => {
                let paused = self.tour.as_ref().is_some_and(|player| player.paused);
                self.hold_tour(!paused);
            }
            Some(Press::Skip) => self.skip_step(),
            Some(Press::Repeat) => self.repeat_step(),
            Some(Press::Wait) => {
                let waits = !self.settings.wait_for_me;
                self.settings.wait_for_me = waits;
                self.settings.save();
                if let Some(player) = self.tour.as_mut() {
                    player.waits = waits;
                    // Told not to wait any more, it goes on.
                    player.go |= !waits;
                }
            }
            Some(Press::Again) => self.start_tour(index),
            Some(Press::Stop) => self.stop_tour(false),
            None => {}
        }
    }

    /// The Watch button in the top bar. It opens the page of lessons, and it is the one
    /// thing in the bar with a sign on it, because it is where somebody who is lost should go.
    pub(crate) fn watch_menu(&mut self, ui: &mut Ui) {
        let label = "Watch";
        let width = icons::labelled_width(ui.painter(), label);
        let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 28.0), Sense::click());
        let hover = ui.ctx().animate_bool(response.id, response.hovered() || self.watch_open);
        let press = ui.ctx().animate_bool_with_time(
            response.id.with("press"),
            response.is_pointer_button_down_on(),
            0.08,
        );
        let shown = rect.shrink(press);
        ui.painter().rect_filled(
            shown,
            7.0,
            theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover),
        );
        icons::labelled(ui.painter(), shown, Icon::Play, label, Color32::WHITE);
        self.spot("watch", rect);
        if response
            .on_hover_text("Lessons to watch: Kislap shows you, with drawings and a voice")
            .clicked()
        {
            self.watch_open = !self.watch_open;
        }
    }

    /// The page of lessons: every lesson there is to watch, shelf by shelf, with how long it
    /// takes and whether it has been watched.
    pub(crate) fn watch_page(&mut self, ctx: &egui::Context) {
        if !self.watch_open {
            return;
        }
        // The page gives way as soon as anything else in the top bar is pressed: a menu, a
        // view, the way back. It covered them, and whoever pressed one saw nothing happen.
        let pressed = ctx.input(|input| {
            input
                .pointer
                .any_pressed()
                .then(|| input.pointer.interact_pos())
                .flatten()
        });
        if let (Some(at), Some(top)) = (pressed, self.spot_rect("top")) {
            let own = self.spot_rect("watch").is_some_and(|button| button.contains(at));
            if top.contains(at) && !own {
                self.watch_open = false;
                return;
            }
        }
        let screen = ctx.screen_rect();
        let now = self.clock;
        let mut chosen = None;
        let mut close = ctx.input(|input| input.key_pressed(egui::Key::Escape));
        let page = Rect::from_min_max(Pos2::new(screen.left(), screen.top() + 48.0), screen.max);
        egui::Area::new(Id::new("watch page"))
            .order(Order::Foreground)
            .fixed_pos(page.min)
            .show(ctx, |ui| {
                ui.allocate_rect(page, Sense::click());
                ui.painter().rect_filled(page, 0.0, theme::CANVAS);
                let wide = (page.width() - 80.0).min(1120.0);
                let inner = Rect::from_min_max(
                    Pos2::new(page.center().x - 0.5 * wide, page.top() + 22.0),
                    Pos2::new(page.center().x + 0.5 * wide, page.bottom() - 34.0),
                );
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner), |ui| {
                    ui.horizontal(|ui| {
                        // Kisla, who gives the lessons, waves from beside their heading.
                        let (stage, _) = ui.allocate_exact_size(egui::vec2(52.0, 62.0), Sense::hover());
                        // She waves every little while; and to someone who has watched
                        // nothing yet she points out where to start.
                        let since = now.rem_euclid(14.0);
                        let act = if since < 2.4 {
                            mascot::Act::Wave
                        } else if self.settings.watched.is_empty() && since > 5.0 && since < 9.0 {
                            mascot::Act::Point
                        } else {
                            mascot::Act::Idle
                        };
                        mascot::draw(
                            &ui.painter().with_clip_rect(stage.expand(8.0)),
                            Pos2::new(stage.center().x, stage.bottom() + 4.0),
                            2.0,
                            &act.pose(since),
                            1.0,
                        );
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(
                                RichText::new("Lessons to watch")
                                    .font(theme::heading_bold(30.0))
                                    .color(Color32::WHITE),
                            );
                            let watched = TOURS
                                .iter()
                                .filter(|tour| self.settings.watched.iter().any(|id| id == tour.id))
                                .count();
                            ui.label(
                                RichText::new(format!(
                                    "{} shows you, with drawings and {}. Space holds a lesson, Esc stops it.  ·  {watched} of {} watched",
                                    mascot::NAME,
                                    if voice::any() { "her voice" } else { "the words on the screen" },
                                    TOURS.len()
                                ))
                                .font(theme::body(13.0))
                                .color(theme::TEXT_DIM),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            if icons::button(ui, Icon::Close, "Back to the bench (Esc)", false).clicked() {
                                close = true;
                            }
                            // Where to go on: the first lesson that has not been watched.
                            let next = TOURS.iter().position(|tour| {
                                tour.course != Course::Practice
                                    && crate::edition::has_lesson(tour)
                                    && !self.settings.watched.iter().any(|id| id == tour.id)
                            });
                            if let Some(next) = next {
                                ui.add_space(10.0);
                                let lead = if self.settings.watched.is_empty() { "Start here" } else { "Next for you" };
                                let words = ui.painter().layout_no_wrap(
                                    format!("{lead}: {}", TOURS[next].title),
                                    theme::medium(12.5),
                                    theme::CANVAS,
                                );
                                let (rect, response) = ui.allocate_exact_size(
                                    egui::vec2(words.size().x + 46.0, 34.0),
                                    Sense::click(),
                                );
                                let hover = ui.ctx().animate_bool(response.id, response.hovered());
                                ui.painter().rect_filled(rect, 9.0, theme::mix(theme::TEXT, Color32::WHITE, hover));
                                icons::paint(
                                    ui.painter(),
                                    Rect::from_center_size(rect.left_center() + egui::vec2(17.0, 0.0), egui::vec2(10.0, 10.0)),
                                    Icon::Play,
                                    theme::CANVAS,
                                );
                                ui.painter().galley(
                                    Pos2::new(rect.left() + 30.0, (rect.center().y - 0.5 * words.size().y).round()),
                                    words,
                                    theme::CANVAS,
                                );
                                if response.clicked() {
                                    chosen = Some(next);
                                }
                            }
                        });
                    });
                    ui.add_space(8.0);
                    // The shelves, as a row to press: each goes to its shelf, the one in
                    // sight is the bright one, and the line under a name is how much of
                    // that shelf has been watched.
                    let sight_id = Id::new("watch shelf in sight");
                    let in_sight: usize = ui.ctx().data(|data| data.get_temp(sight_id)).unwrap_or(0);
                    let mut jump = None;
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                        for (shelf, course) in Course::ALL.iter().enumerate() {
                            let of_it = || TOURS.iter().filter(|tour| tour.course == *course);
                            let all = of_it().count();
                            let watched = of_it()
                                .filter(|tour| self.settings.watched.iter().any(|id| id == tour.id))
                                .count();
                            if shelf_chip(ui, course.short(), all, watched, shelf == in_sight).clicked() {
                                jump = Some(shelf);
                            }
                        }
                    });
                    ui.add_space(4.0);
                    scroll::plain_bar(ui);
                    let mut tops = [f32::INFINITY; Course::ALL.len()];
                    let out = egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let columns = ((ui.available_width() + 10.0) / 350.0).floor().clamp(1.0, 3.0);
                            let card = (ui.available_width() - 10.0 * (columns - 1.0) - 10.0) / columns;
                            for (shelf, course) in Course::ALL.into_iter().enumerate() {
                                ui.add_space(14.0);
                                let heading = ui.label(
                                    RichText::new(course.name())
                                        .font(theme::heading(19.0))
                                        .color(Color32::WHITE),
                                );
                                tops[shelf] = heading.rect.top();
                                if jump == Some(shelf) {
                                    ui.scroll_to_rect(heading.rect.expand2(egui::vec2(0.0, 8.0)), Some(egui::Align::TOP));
                                }
                                ui.label(
                                    RichText::new(course.says())
                                        .font(theme::body(12.0))
                                        .color(theme::TEXT_DIM),
                                );
                                ui.add_space(4.0);
                                // The cards of a row are as tall as the one of them
                                // that has the most to say: a title that needs a second
                                // line gets it, and the row stays even.
                                let of_it: Vec<usize> = (0..TOURS.len()).filter(|index| TOURS[*index].course == course).collect();
                                let under: Vec<f32> = of_it
                                    .iter()
                                    .enumerate()
                                    .map(|(place, index)| card_words(ui, &TOURS[*index], place + 1, card).high())
                                    .collect();
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
                                    for (place, index) in of_it.iter().enumerate() {
                                        let tour = &TOURS[*index];
                                        let row = place - place % columns as usize;
                                        let high = under[row..(row + columns as usize).min(under.len())].iter().copied().fold(0.0, f32::max);
                                        let watched = self.settings.watched.iter().any(|id| id == tour.id);
                                        let locked = !crate::edition::has_lesson(tour);
                                        let pressed = lesson_card(ui, tour, place + 1, watched, locked, egui::vec2(card, high), self.clock);
                                        let pressed = if locked {
                                            pressed.on_hover_text("For the members of the Arcade Club. Sign in, and it opens.")
                                        } else {
                                            pressed
                                        };
                                        if pressed.clicked() {
                                            chosen = Some(*index);
                                        }
                                    }
                                });
                            }
                            ui.add_space(16.0);
                        });
                    // The shelf in sight is the last one whose heading has come up into
                    // the top third of what shows; at the very foot it is the last shelf.
                    let view = out.inner_rect;
                    let line = view.top() + 0.34 * view.height();
                    let mut seen = tops.iter().rposition(|top| *top <= line).unwrap_or(0);
                    if out.state.offset.y + view.height() >= out.content_size.y - 2.0 {
                        seen = tops.iter().rposition(|top| *top < view.bottom()).unwrap_or(seen);
                    }
                    ui.ctx().data_mut(|data| data.insert_temp(sight_id, seen));
                    scroll::more(ui, &out, theme::CANVAS, now);
                });
            });
        if let Some(index) = chosen {
            self.watch_open = false;
            self.request(Leaving::Tour(index));
        } else if close {
            self.watch_open = false;
        }
    }

    /// A way into the lesson that goes with something: a line with the sign for playing,
    /// the name of the lesson and how long it takes. Returns whether it was chosen.
    pub(crate) fn lesson_link(&mut self, ui: &mut Ui, index: usize, lead: &str) {
        let Some(tour) = TOURS.get(index) else {
            return;
        };
        // The name of the lesson is written out in full, on a second line when one is not
        // enough, and the card is as tall as that takes: a name that ends in three dots
        // does not say which lesson it is.
        let room = ui.available_width() - 44.0 - 10.0;
        let below = ui.painter().layout(tour.title.to_owned(), theme::medium(12.5), Color32::WHITE, room);
        let high = (23.0 + below.size().y + 7.0).max(46.0);
        let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), high), Sense::click());
        if ui.is_rect_visible(rect) {
            let hover = ui.ctx().animate_bool(response.id, response.hovered());
            let painter = ui.painter().with_clip_rect(rect);
            painter.rect_filled(rect, 10.0, theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover));
            let disc = Pos2::new(rect.left() + 23.0, rect.center().y);
            painter.circle_filled(disc, 12.0, theme::mix(Color32::WHITE, theme::GOLD, hover));
            if crate::edition::has_lesson(tour) {
                icons::paint(
                    &painter,
                    Rect::from_center_size(disc + egui::vec2(0.8, 0.0), egui::vec2(9.5, 9.5)),
                    Icon::Play,
                    theme::CANVAS,
                );
            } else {
                // A lesson of the Arcade Club, where nobody is signed in.
                icons::paint(&painter, Rect::from_center_size(disc, egui::vec2(9.5, 10.5)), Icon::Lock, theme::CANVAS);
            }
            // What it is a lesson about, and how long it takes: one line, which ends in
            // three dots should it ever not fit.
            let left = rect.left() + 44.0;
            let mut job = egui::text::LayoutJob::simple_singleline(format!("{lead}  ·  {}", minutes(tour)), theme::body(11.0), theme::TEXT_DIM);
            job.wrap = egui::text::TextWrapping {
                max_width: room,
                max_rows: 1,
                break_anywhere: false,
                overflow_character: Some('…'),
            };
            let above = painter.layout_job(job);
            painter.galley(Pos2::new(left, rect.top() + 8.0), above, theme::TEXT_DIM);
            painter.galley(Pos2::new(left, rect.top() + 23.0), below, Color32::WHITE);
        }
        let says = if crate::edition::has_lesson(tour) {
            "Kislap explains it, with drawings and a voice. What you have here is asked about first."
        } else {
            "A lesson for the members of the Arcade Club. Sign in, and it opens."
        };
        if response.on_hover_text(says).clicked() {
            self.request(Leaving::Tour(index));
        }
    }

    /// The lessons that go with something, in a panel: what they are about, the first as a
    /// card, and the others as lines under it.
    pub(crate) fn lesson_list(&mut self, ui: &mut Ui, lessons: &[usize], heading: &str) {
        let Some((first, others)) = lessons.split_first() else {
            return;
        };
        self.lesson_link(ui, *first, heading);
        let mut chosen = None;
        for index in others {
            let Some(tour) = TOURS.get(*index) else {
                continue;
            };
            // How long it takes stands at the right; its name has the room between, and
            // goes on to a second line when it is longer than that: a name cut short
            // says less than a line more costs.
            let long = ui.painter().layout_no_wrap(minutes(tour), theme::body(10.5), theme::TEXT_FAINT);
            let room = ui.available_width() - 10.0 - long.size().x - 8.0 - 44.0;
            let title = ui.painter().layout(tour.title.to_owned(), theme::body(12.0), Color32::PLACEHOLDER, room);
            let high = (title.size().y + 8.0).max(23.0);
            let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), high), Sense::click());
            if ui.is_rect_visible(rect) {
                let hover = ui.ctx().animate_bool(response.id, response.hovered());
                let painter = ui.painter().with_clip_rect(rect);
                painter.rect_filled(rect, 7.0, theme::with_alpha(theme::PANEL_RAISED, hover));
                // The sign and the minutes stand level with the first line of the name.
                let level = rect.top() + 11.5;
                let disc = Pos2::new(rect.left() + 23.0, level);
                let watched = self.settings.watched.iter().any(|id| id == tour.id);
                if !crate::edition::has_lesson(tour) {
                    // A lesson of the Arcade Club, where nobody is signed in.
                    icons::paint(&painter, Rect::from_center_size(disc, egui::vec2(8.5, 9.5)), Icon::Lock, theme::mix(theme::GOLD, Color32::WHITE, hover));
                } else if watched {
                    painter.circle_filled(disc, 6.0, theme::GREEN);
                    icons::paint(&painter, Rect::from_center_size(disc, egui::vec2(7.0, 7.0)), Icon::Check, theme::CANVAS);
                } else {
                    painter.circle_stroke(disc, 6.0, Stroke::new(1.2, theme::mix(theme::TEXT_FAINT, Color32::WHITE, hover)));
                    icons::paint(
                        &painter,
                        Rect::from_center_size(disc + egui::vec2(0.5, 0.0), egui::vec2(5.4, 5.4)),
                        Icon::Play,
                        theme::mix(theme::TEXT_DIM, Color32::WHITE, hover),
                    );
                }
                painter.galley(
                    Pos2::new(rect.left() + 44.0, (rect.center().y - 0.5 * title.size().y).round()),
                    title,
                    theme::mix(theme::TEXT, Color32::WHITE, hover),
                );
                painter.galley(
                    Pos2::new(rect.right() - 10.0 - long.size().x, (level - 0.5 * long.size().y).round()),
                    long,
                    theme::TEXT_FAINT,
                );
            }
            if response.on_hover_text(tour.gist).clicked() {
                chosen = Some(*index);
            }
        }
        if let Some(index) = chosen {
            self.request(Leaving::Tour(index));
        }
    }

    /// What the light of a lesson is on, by its name: the sign of it, and a few words. The
    /// middle of a bench is named by what it shows just now: the canvas is the board when
    /// the circuit is seen as things, and the chart is the set-up in space.
    fn light_caption(&self, name: &str) -> Option<(Icon, String)> {
        let by_view = match name {
            "canvas" => match self.view_mode {
                ViewMode::Schematic => None,
                ViewMode::Bench => Some((Icon::Bench, "The board: the circuit as things")),
                ViewMode::Thermal => Some((Icon::Thermal, "Heat: how warm each part is")),
            },
            "chart" if self.bench.view == crate::radio::BenchView::Space => Some((Icon::Bench, "In space: the set-up as things")),
            _ => None,
        };
        match by_view {
            Some((icon, words)) => Some((icon, words.to_owned())),
            None => light_caption(name),
        }
    }

    /// For a run that checks the lessons: where the tag that names what is lit was drawn
    /// in the last frame, and what it says.
    #[cfg(test)]
    pub(crate) fn tour_tag(&self) -> Option<(Rect, String)> {
        let tag = self.tour.as_ref()?.tag.as_ref()?;
        tag.at.is_positive().then(|| (tag.at, tag.says.clone()))
    }

    /// The lesson being watched, for a script to save and a test to read.
    pub(crate) fn tour_dump(&self) -> serde_json::Value {
        match &self.tour {
            Some(player) => serde_json::json!({
                "id": TOURS[player.tour].id,
                "step": player.step,
                "paused": player.paused,
                "voiced": player.voiced,
            }),
            None => serde_json::Value::Null,
        }
    }
}

/// How long a lesson takes, to the half minute: by its recordings where it has them.
pub fn minutes(tour: &Tour) -> String {
    let seconds: f64 = tour
        .steps
        .iter()
        .enumerate()
        .map(|(index, step)| {
            let words = voice::seconds(tour.id, index, step.say).unwrap_or_else(|| reading_seconds(step.say));
            words + PACE[0] + PACE[3]
        })
        .sum();
    let halves = (seconds / 30.0).round().max(1.0) as u32;
    match halves {
        1 => "½ min".to_owned(),
        other if other % 2 == 0 => format!("{} min", other / 2),
        other => format!("{}½ min", other / 2),
    }
}

/// How high the tag is that names what a lesson has its light on.
const TAG_HIGH: f32 = 20.0;

/// Where the sheet of a worked problem stands: on the left, over the parts.
fn sheet_place(screen: Rect, lines: usize) -> Rect {
    Rect::from_min_size(
        Pos2::new(screen.left() + 12.0, screen.top() + 60.0),
        egui::vec2(SHEET_WIDE, figures::sheet_height(lines)),
    )
}

/// What the tag that names what is lit has to keep off: where something is written, and
/// where there is something to press.
#[derive(Default)]
struct Taken {
    written: Vec<Rect>,
    pressed: Vec<Rect>,
}

/// What is taken as far as this frame is drawn: the words of everything that was drawn
/// before the lesson lays its own things over the application, and what there was to
/// press in the frame before. Words that a page, a window or a menu has since been laid
/// over are not among them, and neither is what is to press under one of those.
fn taken_so_far(ctx: &egui::Context) -> Taken {
    fn read(shape: &egui::Shape, clip: Rect, written: &mut Vec<Rect>) {
        match shape {
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    read(shape, clip, written);
                }
            }
            egui::Shape::Rect(ground) => {
                // The ground of a page, a window, a menu: what it lies on is seen no more.
                let seen = ground.rect.intersect(clip);
                if ground.fill.a() >= 215 && seen.width() >= 120.0 && seen.height() >= 60.0 {
                    written.retain(|words| !seen.expand(1.0).contains_rect(*words));
                }
            }
            egui::Shape::Text(text) => {
                if text.galley.job.text.trim().is_empty() {
                    return;
                }
                let ink = text.galley.mesh_bounds.translate(text.pos.to_vec2()).intersect(clip);
                if ink.width() > 0.0 && ink.height() > 0.0 {
                    written.push(ink);
                }
            }
            _ => {}
        }
    }
    // The layers from the one at the back to the one in front, as they are painted.
    let layers: Vec<LayerId> = ctx.memory(|memory| memory.layer_ids().collect());
    let (written, pressed) = ctx.viewport(|viewport| {
        let mut written = Vec::new();
        for layer in &layers {
            if let Some(list) = viewport.graphics.get(*layer) {
                for entry in list.all_entries() {
                    read(&entry.shape, entry.clip_rect, &mut written);
                }
            }
        }
        // What takes a press and the keyboard is a button, a tile, a box to write in. A
        // little of its edge may be covered; what is tall takes a press anywhere on it,
        // as the canvas does, and is no button.
        let mut pressed: Vec<(LayerId, Rect)> = Vec::new();
        for (layer, widgets) in viewport.prev_pass.widgets.layers() {
            for widget in widgets {
                let at = widget.interact_rect;
                if widget.enabled && widget.sense.senses_click() && widget.sense.is_focusable() && at.height() <= 80.0 && at.width() > 12.0 && at.height() > 12.0 {
                    pressed.push((*layer, at.shrink(6.0)));
                }
            }
        }
        (written, pressed)
    });
    let pressed = pressed
        .into_iter()
        .filter(|(layer, at)| ctx.layer_id_at(at.center()).is_none_or(|top| top == *layer))
        .map(|(_, at)| at)
        .collect();
    Taken { written, pressed }
}

/// How much of a tag lies on what it has to keep off: nothing, where it is in the clear.
/// What is drawn over it afterwards (the bar with the words, the sheet of a worked
/// problem) counts for most, then what is written, then what there is to press.
fn lies_on(tag: Rect, keep_off: &[Rect], taken: &Taken) -> f32 {
    let shared = |other: &Rect| {
        let both = tag.intersect(*other);
        if both.width() > 0.0 && both.height() > 0.0 {
            both.area()
        } else {
            0.0
        }
    };
    1000.0 * keep_off.iter().map(shared).sum::<f32>() + 4.0 * taken.written.iter().map(shared).sum::<f32>() + taken.pressed.iter().map(shared).sum::<f32>()
}

/// Where the tag that names what is lit goes: on the rim of the light at its upper left
/// corner, or as near to that as it can be and lie on nothing: further along the rim,
/// above it, beside the light, below it, on the rim at its foot, inside it. Where there
/// is no such place, where it lies on the least.
fn tag_place(light: Rect, size: egui::Vec2, screen: Rect, keep_off: &[Rect], taken: &Taken) -> Pos2 {
    // Where its upper left corner may be for all of it to be in the window.
    let within = Rect::from_min_max(
        Pos2::new(screen.left() + 8.0, screen.top() + 2.0),
        Pos2::new((screen.right() - 8.0 - size.x).max(screen.left() + 8.0), (screen.bottom() - 2.0 - size.y).max(screen.top() + 2.0)),
    );
    // Along the rim, from the left corner to the right one. A light that is not as wide
    // as the tag has it at its left corner, at its middle and at its right corner.
    let first = light.left() + 10.0;
    let last = light.right() - size.x - 10.0;
    let mut along: Vec<f32> = Vec::new();
    if last > first {
        let mut left = first;
        while left < last {
            along.push(left);
            left += 16.0;
        }
        along.push(last);
    } else {
        along.extend([first, light.center().x - 0.5 * size.x, last]);
    }
    // And on past the right corner, hanging over it: a small thing that is lit, a box
    // to write in or a part, may have no room for its name anywhere else.
    let mut left = last.max(first) + 16.0;
    while left < light.right() - 24.0 {
        along.push(left);
        left += 16.0;
    }
    // Down the side of the light, from its top.
    let down: Vec<f32> = (0..4u8)
        .map(|step| light.top() + 2.0 + 24.0 * f32::from(step))
        .filter(|top| *top == light.top() + 2.0 || top + size.y <= light.bottom())
        .collect();
    let row = |top: f32| along.iter().map(move |left| Pos2::new(*left, top)).collect::<Vec<Pos2>>();
    let column = |left: f32| down.iter().map(move |top| Pos2::new(left, *top)).collect::<Vec<Pos2>>();
    let places = [
        row(light.top() - 0.5 * size.y),
        row(light.top() - size.y - 2.0),
        column(light.left() - size.x - 4.0),
        column(light.right() + 4.0),
        row(light.bottom() + 2.0),
        row(light.bottom() - 0.5 * size.y),
        row(light.top() + 6.0),
    ];
    let mut least: Option<(f32, Pos2)> = None;
    for place in places.into_iter().flatten() {
        if !within.expand(0.5).contains(place) {
            continue;
        }
        // In the clear means a little clear of everything, and more so sideways: a line
        // beside it may grow by a letter without the tag having to move.
        let on = lies_on(Rect::from_min_size(place, size).expand2(egui::vec2(4.0, 1.5)), keep_off, taken);
        if on == 0.0 {
            return place;
        }
        if least.is_none_or(|(so_far, _)| on < so_far) {
            least = Some((on, place));
        }
    }
    least.map_or_else(|| within.clamp(Pos2::new(first, light.top() + 6.0)), |(_, place)| place)
}

/// What the light of a lesson is on, by its name: the sign of it, and a few words.
fn light_caption(name: &str) -> Option<(Icon, String)> {
    if let Some(part) = name.strip_prefix("part:") {
        return Some((Icon::Target, part.to_owned()));
    }
    let (icon, words) = match name {
        "now" => (Icon::Pulse, "Right now: what it is doing"),
        "values" => (Icon::Sliders, "Values: what you can change"),
        "which" => (Icon::Sliders, "Which one: the kind it is"),
        "formulas" => (Icon::Formula, "Formulas, with this circuit's numbers"),
        "its-program" => (Icon::Chip, "Its program"),
        "its-sketch" => (Icon::Formula, "Its sketch"),
        "it-says" => (Icon::Chart, "What its program prints"),
        "its-legs" => (Icon::Pulse, "Its legs, one by one"),
        "uploading" => (Icon::Link, "Upload: the wires, and the button"),
        "holds" => (Icon::Chip, "What is in the chip"),
        "software" => (Icon::Chip, "The programmer's software"),
        "how" => (Icon::Formula, "How it works"),
        "to-check" => (Icon::Hint, "To check"),
        "inspector" => (Icon::Hint, "The panel that explains"),
        "lab" => (Icon::Hint, "Kisla's lab"),
        "canvas" => (Icon::Schematic, "The canvas: the circuit"),
        "palette" => (Icon::Search, "The parts"),
        "scope" => (Icon::Pulse, "The oscilloscope"),
        "top" => (Icon::Bench, "The bar: menus, lessons, views"),
        "views" => (Icon::Bench, "The views"),
        "chain" => (Icon::Link, "From the radio to the antenna"),
        "chart" => (Icon::Chart, "The Smith chart"),
        "readings" => (Icon::Pulse, "What the radio sees"),
        "sweep" => (Icon::Chart, "Across the band"),
        "answer" => (Icon::Target, "Your answer"),
        "status" => (Icon::Hint, "What you can do next"),
        "sketch" => (Icon::Chip, "The sketch"),
        "apply" => (Icon::Target, "Apply"),
        "apply-page" => (Icon::Target, "Real things to design"),
        "apply-stages" => (Icon::Target, "What is asked, and its stages"),
        "apply-stage" => (Icon::Formula, "The stage that is open"),
        "antenna" => (Icon::Antenna, "An antenna for a board"),
        "ant-kinds" => (Icon::Antenna, "Three kinds to choose from"),
        "ant-bands" => (Icon::Pulse, "The frequency, and the board"),
        "ant-drawing" => (Icon::Schematic, "The antenna, to scale"),
        "ant-sums" => (Icon::Formula, "The sums, by hand"),
        "ant-save" => (Icon::Save, "A footprint for KiCad"),
        _ => return None,
    };
    Some((icon, words.to_owned()))
}

/// A shelf of the page of lessons, to press: its name, how many lessons it has, and a line
/// under it that is as long as the share of them already watched.
fn shelf_chip(ui: &mut Ui, name: &str, all: usize, watched: usize, in_sight: bool) -> egui::Response {
    let words = ui.painter().layout_no_wrap(name.to_owned(), theme::medium(12.0), Color32::WHITE);
    let count = ui.painter().layout_no_wrap(format!("{all}"), theme::body(11.0), theme::TEXT_FAINT);
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(words.size().x + count.size().x + 28.0, 28.0),
        Sense::click(),
    );
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let lit = ui.ctx().animate_bool(response.id.with("in sight"), in_sight);
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(
            rect,
            14.0,
            theme::mix(
                theme::mix(theme::PANEL_RAISED, theme::PANEL_HOVER, hover),
                theme::TEXT,
                lit,
            ),
        );
        let ink = theme::mix(theme::mix(theme::TEXT_DIM, Color32::WHITE, hover), theme::CANVAS, lit);
        let left = rect.left() + 11.0;
        painter.galley_with_override_text_color(
            Pos2::new(left, (rect.center().y - 0.5 * words.size().y).round() - 1.0),
            words.clone(),
            ink,
        );
        painter.galley_with_override_text_color(
            Pos2::new(left + words.size().x + 6.0, (rect.center().y - 0.5 * count.size().y).round() - 0.5),
            count,
            theme::mix(theme::TEXT_FAINT, Color32::from_rgb(82, 82, 91), lit),
        );
        // How much of the shelf has been watched.
        if all > 0 && watched > 0 {
            let share = watched as f32 / all as f32;
            let from = Pos2::new(left, rect.bottom() - 5.0);
            let whole = words.size().x;
            painter.line_segment(
                [from, from + egui::vec2(whole, 0.0)],
                Stroke::new(2.0, theme::with_alpha(theme::TEXT_FAINT, 0.35)),
            );
            painter.line_segment(
                [from, from + egui::vec2(whole * share, 0.0)],
                Stroke::new(2.0, theme::mix(theme::GOLD, Color32::from_rgb(180, 110, 0), lit)),
            );
        }
    }
    response.on_hover_text(format!("Go to this shelf  ·  {watched} of {all} watched"))
}

/// The words of the card of a lesson, set for a card of one width: its number on its
/// shelf, its title and what it is about.
struct CardWords {
    numbered: std::sync::Arc<egui::Galley>,
    title: std::sync::Arc<egui::Galley>,
    gist: std::sync::Arc<egui::Galley>,
}

impl CardWords {
    /// How far the title begins to the right of the number.
    fn indent(&self) -> f32 {
        self.numbered.size().x + 8.0
    }

    /// How much taller the title is than one line of it.
    fn second_line(&self) -> f32 {
        let lines = self.title.rows.len().max(1) as f32;
        self.title.size().y * (lines - 1.0) / lines
    }

    /// How tall the card has to be under its picture to hold them: never less than holds
    /// a title of one line and three lines about it.
    fn high(&self) -> f32 {
        (4.0 + 20.0 + self.second_line() + self.gist.size().y + 10.0).ceil().max(78.0)
    }
}

/// A title is written out in full, on a second line when one is not enough: the page of
/// lessons once drew every title on one line, and the longest ran out of its card.
fn card_words(ui: &Ui, tour: &Tour, number: usize, width: f32) -> CardWords {
    let painter = ui.painter();
    let numbered = painter.layout_no_wrap(number.to_string(), theme::mono_medium(11.0), theme::TEXT_FAINT);
    let room = width - 28.0 - (numbered.size().x + 8.0);
    CardWords {
        title: painter.layout(tour.title.to_owned(), theme::medium(13.5), Color32::WHITE, room),
        gist: painter.layout(tour.gist.to_owned(), theme::body(11.5), theme::TEXT_DIM, room),
        numbered,
    }
}

/// The card of a lesson on the page of lessons: its drawing, which moves while the pointer
/// is on it, how long it takes, a tick once it has been watched, and under those its
/// number on the shelf, its name and what it shows. `size` is how wide it is, and how
/// tall under its picture: what the words of the tallest card of its row take.
fn lesson_card(ui: &mut Ui, tour: &Tour, number: usize, watched: bool, locked: bool, size: egui::Vec2, clock: f64) -> egui::Response {
    let (width, under) = (size.x, size.y);
    let picture_high = (0.46 * width).round();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, picture_high + under), Sense::click());
    if ui.is_rect_visible(rect) {
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let press = ui.ctx().animate_bool_with_time(
            response.id.with("press"),
            response.is_pointer_button_down_on(),
            0.08,
        );
        let rect = rect.shrink(1.2 * press);
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 12.0, theme::mix(theme::PANEL, theme::PANEL_RAISED, hover));
        // The drawing of the lesson: still, until the pointer is on it.
        let picture = Rect::from_min_size(rect.min, egui::vec2(rect.width(), picture_high)).shrink(6.0);
        painter.rect_filled(picture, 8.0, Color32::from_rgb(13, 13, 15));
        figures::draw_small(
            &painter.with_clip_rect(picture),
            picture.shrink2(egui::vec2(4.0, 6.0)),
            tour.cover.0,
            tour.cover.1,
            if response.hovered() { clock } else { 0.0 },
        );
        // The sign for playing, and how long it takes. A lesson of the Arcade Club has a
        // lock in its place where nobody is signed in, and its drawing goes faint.
        let disc = picture.left_bottom() + egui::vec2(21.0, -21.0);
        if locked {
            painter.rect_filled(picture, 8.0, Color32::from_black_alpha(120));
            painter.circle_filled(disc, 14.0, theme::mix(Color32::from_rgb(52, 52, 58), theme::GOLD, hover));
            icons::paint(
                &painter,
                Rect::from_center_size(disc, egui::vec2(11.0, 12.0)),
                Icon::Lock,
                theme::mix(theme::GOLD, theme::CANVAS, hover),
            );
        } else {
            painter.circle_filled(disc, 14.0, theme::mix(Color32::from_rgb(52, 52, 58), Color32::WHITE, hover));
            icons::paint(
                &painter,
                Rect::from_center_size(disc + egui::vec2(1.0, 0.0), egui::vec2(10.5, 10.5)),
                Icon::Play,
                theme::mix(Color32::WHITE, theme::CANVAS, hover),
            );
        }
        let long = painter.layout_no_wrap(minutes(tour), theme::medium(10.5), Color32::WHITE);
        let badge = Rect::from_min_max(
            picture.right_bottom() - egui::vec2(long.size().x + 20.0, 28.0),
            picture.right_bottom() - egui::vec2(8.0, 8.0),
        );
        painter.rect_filled(badge, 6.0, Color32::from_black_alpha(190));
        painter.galley(
            Pos2::new(badge.center().x - 0.5 * long.size().x, badge.center().y - 0.5 * long.size().y),
            long,
            Color32::WHITE,
        );
        if watched {
            let tick = picture.right_top() + egui::vec2(-17.0, 17.0);
            painter.circle_filled(tick, 9.0, theme::GREEN);
            icons::paint(
                &painter,
                Rect::from_center_size(tick, egui::vec2(10.0, 10.0)),
                Icon::Check,
                theme::CANVAS,
            );
        }
        let left = rect.left() + 14.0;
        let top = picture.bottom() + 10.0;
        let words = card_words(ui, tour, number, width);
        let indent = words.indent();
        let second_line = words.second_line();
        painter.galley(Pos2::new(left, top + 2.0), words.numbered, theme::TEXT_FAINT);
        painter.galley(Pos2::new(left + indent, top), words.title, Color32::WHITE);
        painter.galley(Pos2::new(left + indent, top + 20.0 + second_line), words.gist, theme::TEXT_DIM);
    }
    response
}

/// The lesson to go on to after this one: the next on its shelf, or the first of the next
/// shelf. The worked problems are not gone on to: each belongs to its problem.
pub fn next_lesson(index: usize) -> Option<usize> {
    if TOURS.get(index)?.course == Course::Practice {
        return None;
    }
    // A lesson of the Arcade Club is passed over where nobody is signed in.
    (index + 1..TOURS.len())
        .take_while(|next| TOURS[*next].course != Course::Practice)
        .find(|next| crate::edition::has_lesson(&TOURS[*next]))
}

/// The bar once a lesson is over: that it is, what the watcher can do now, and the lesson
/// that comes next.
fn end_card(ui: &mut Ui, tour: &Tour, next: Option<&Tour>, clock: f64) -> Option<Press> {
    let mut pressed = None;
    // The lesson that comes next, or the way back to all of them.
    let label = match next {
        Some(next) => format!("Next: {}", next.title),
        None => "All lessons".to_owned(),
    };
    let words = ui.painter().layout_no_wrap(label, theme::medium(12.5), theme::CANVAS);
    let button = words.size().x + 46.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        // Kisla is pleased with whoever watched to the end.
        let (tile, _) = ui.allocate_exact_size(egui::vec2(40.0, 40.0), Sense::hover());
        ui.painter().rect_filled(tile, 11.0, Color32::from_rgb(22, 74, 62));
        let mut pleased = mascot::Act::Idle.pose(clock);
        pleased.mouth = mascot::Mouth::Grin;
        if pleased.eyes != mascot::Eyes::Closed {
            // And now and then she winks.
            pleased.eyes = if clock.rem_euclid(4.6) < 0.5 {
                mascot::Eyes::Wink
            } else {
                mascot::Eyes::Happy
            };
        }
        mascot::portrait(
            &ui.painter().with_clip_rect(tile),
            tile.translate(egui::vec2(0.0, 3.0)),
            &pleased,
            1.0,
        );
        ui.painter().rect_stroke(tile, 11.0, Stroke::new(1.5, theme::GREEN), egui::StrokeKind::Inside);
        // The words keep clear of the buttons: they take a second line if they must.
        let room = ui.available_width() - button - 2.0 * 30.0 - 36.0;
        ui.vertical(|ui| {
            ui.set_max_width(room);
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.label(
                RichText::new(format!("That was \u{201c}{}\u{201d}.", tour.title))
                    .font(theme::medium(14.5))
                    .color(Color32::WHITE),
            );
            ui.label(
                RichText::new("The circuit is yours now. Change something, and see what follows.")
                    .font(theme::body(12.0))
                    .color(theme::TEXT_DIM),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if icons::button(ui, Icon::Close, "Put this away (Esc)", false).clicked() {
                pressed = Some(Press::Stop);
            }
            if icons::button(ui, Icon::Restart, "Watch it once more", false).clicked() {
                pressed = Some(Press::Again);
            }
            ui.add_space(8.0);
            let (rect, response) = ui.allocate_exact_size(egui::vec2(button, 34.0), Sense::click());
            let hover = ui.ctx().animate_bool(response.id, response.hovered());
            ui.painter().rect_filled(rect, 9.0, theme::mix(theme::TEXT, Color32::WHITE, hover));
            icons::paint(
                ui.painter(),
                Rect::from_center_size(rect.left_center() + egui::vec2(17.0, 0.0), egui::vec2(10.0, 10.0)),
                Icon::Play,
                theme::CANVAS,
            );
            ui.painter().galley(
                Pos2::new(rect.left() + 30.0, (rect.center().y - 0.5 * words.size().y).round()),
                words,
                theme::CANVAS,
            );
            if response.on_hover_text("Go on to it (right arrow)").clicked() {
                pressed = Some(Press::Skip);
            }
        });
    });
    pressed
}

/// What was pressed on the bar of a lesson.
#[derive(Clone, Copy)]
enum Press {
    Hold,
    Skip,
    Repeat,
    Wait,
    Again,
    Stop,
}

/// The pointer of a lesson: an arrow like the system's, a little larger, so that it is seen.
fn pointer(painter: &egui::Painter, tip: Pos2) {
    pointer_sized(painter, tip, 1.25, 1.0);
}

/// The same arrow at another size, and as faint as is wanted: the opening has one too, and
/// its pointer comes and goes.
pub(crate) fn pointer_sized(painter: &egui::Painter, tip: Pos2, scale: f32, there: f32) {
    let shape = |offset: egui::Vec2| -> Vec<Pos2> {
        [(0.0, 0.0), (0.0, 17.0), (4.4, 13.0), (7.6, 20.0), (10.4, 18.8), (7.2, 12.0), (12.6, 12.0)]
            .iter()
            .map(|&(x, y)| tip + offset + egui::vec2(x, y) * scale)
            .collect()
    };
    // The arrow is not convex: it is filled as its head and its tail.
    let fill = |points: &[Pos2], color: Color32| {
        painter.add(egui::Shape::convex_polygon(
            vec![points[0], points[1], points[2], points[5], points[6]],
            color,
            Stroke::NONE,
        ));
        painter.add(egui::Shape::convex_polygon(
            vec![points[2], points[3], points[4], points[5]],
            color,
            Stroke::NONE,
        ));
    };
    let shadow = shape(egui::vec2(1.5, 2.5));
    fill(&shadow, theme::with_alpha(Color32::from_black_alpha(90), there));
    let outline = shape(egui::vec2(0.0, 0.0));
    fill(&outline, theme::with_alpha(Color32::WHITE, there));
    painter.add(egui::Shape::closed_line(
        outline,
        Stroke::new(1.3, theme::with_alpha(theme::CANVAS, there)),
    ));
}

/// The bar of a lesson: the voice, the words with what has been said so far brighter than
/// what is still to come, where in the lesson this is, and the buttons.
fn bar(ui: &mut Ui, tour: &Tour, player: &Player, speaking: bool, said: f32, clock: f64) -> Option<Press> {
    let step = &tour.steps[player.step];
    let mut pressed = None;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        // Whose voice it is: Kisla, who speaks while it does and waits while it waits. The
        // rim of her tile is lit for as long as she speaks.
        let (tile, _) = ui.allocate_exact_size(egui::vec2(40.0, 40.0), Sense::hover());
        ui.painter().rect_filled(tile, 11.0, Color32::from_rgb(38, 40, 52));
        let act = if speaking { mascot::Act::Talk } else { mascot::Act::Idle };
        mascot::portrait(
            &ui.painter().with_clip_rect(tile),
            tile.translate(egui::vec2(0.0, 3.0)),
            &act.pose(clock),
            1.0,
        );
        if speaking {
            let lively = 0.55 + 0.45 * (clock * 6.0).sin() as f32;
            ui.painter().rect_stroke(
                tile,
                11.0,
                Stroke::new(1.5, theme::with_alpha(theme::GOLD, lively)),
                egui::StrokeKind::Inside,
            );
        }

        let buttons = 5.0 * 30.0 + 4.0 * 2.0;
        let words_width = ui.available_width() - buttons - 14.0;
        ui.vertical(|ui| {
            ui.set_width(words_width);
            ui.spacing_mut().item_spacing.y = 7.0;
            // What has been said is white; what is to come waits in grey.
            let text = step.say;
            let reached = (said.clamp(0.0, 1.0) * text.chars().count() as f32) as usize;
            let cut = text
                .char_indices()
                .skip(reached)
                .find(|(_, letter)| letter.is_whitespace())
                .map_or(text.len(), |(at, _)| at);
            let cut = if said >= 1.0 { text.len() } else { cut };
            let mut job = egui::text::LayoutJob::default();
            job.wrap.max_width = words_width;
            let format = |color: Color32| egui::TextFormat {
                font_id: theme::body(15.0),
                color,
                line_height: Some(21.0),
                ..Default::default()
            };
            job.append(&text[..cut], 0.0, format(Color32::WHITE));
            job.append(&text[cut..], 0.0, format(theme::TEXT_FAINT));
            ui.label(job);

            // Where in the lesson this is.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                // A mark for every step, as wide as the row has room for beside the
                // count of the steps and the switch at its right: a lesson of thirty
                // steps has narrow ones, and its count does not run into the switch.
                let switch = ui
                    .painter()
                    .layout_no_wrap("wait for me after each step".to_owned(), theme::body(11.0), theme::TEXT_DIM)
                    .size()
                    .x
                    + 36.0;
                let beside = switch + 100.0 + if player.waiting { 112.0 } else { 0.0 };
                let mark = ((ui.available_width() - beside) / tour.steps.len().max(1) as f32 - 3.0).clamp(3.0, 14.0);
                for index in 0..tour.steps.len() {
                    let (pill, _) = ui.allocate_exact_size(egui::vec2(mark, 10.0), Sense::hover());
                    let color = if index == player.step {
                        theme::GOLD
                    } else if index < player.step {
                        theme::TEXT_DIM
                    } else {
                        Color32::from_rgb(52, 52, 58)
                    };
                    ui.painter().rect_filled(
                        Rect::from_center_size(pill.center(), egui::vec2(mark, 3.0)),
                        1.5,
                        color,
                    );
                }
                ui.add_space(8.0);
                ui.label(
                    RichText::new(format!(
                        "{} of {}{}",
                        player.step + 1,
                        tour.steps.len(),
                        if player.paused { "  ·  held" } else { "" }
                    ))
                    .font(theme::body(11.0))
                    .color(theme::TEXT_DIM),
                );
                if player.waiting {
                    ui.add_space(6.0);
                    icons::keycap(ui, "Space");
                    ui.label(
                        RichText::new("goes on")
                            .font(theme::medium(11.5))
                            .color(theme::GOLD),
                    );
                }
                // The switch for those who want to go at their own pace.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let words = ui.painter().layout_no_wrap(
                        "wait for me after each step".to_owned(),
                        theme::body(11.0),
                        theme::TEXT_DIM,
                    );
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(words.size().x + 30.0, 16.0),
                        Sense::click(),
                    );
                    let slide = ui.ctx().animate_bool(response.id, player.waits);
                    let track = Rect::from_center_size(
                        Pos2::new(rect.left() + 11.0, rect.center().y),
                        egui::vec2(22.0, 12.0),
                    );
                    ui.painter().rect_filled(
                        track,
                        6.0,
                        theme::mix(Color32::from_rgb(52, 52, 58), theme::GREEN, slide),
                    );
                    ui.painter().circle_filled(
                        Pos2::new(track.left() + 6.0 + 10.0 * slide, track.center().y),
                        4.0,
                        Color32::WHITE,
                    );
                    ui.painter().galley(
                        Pos2::new(rect.left() + 30.0, rect.center().y - 0.5 * words.size().y),
                        words,
                        theme::TEXT_DIM,
                    );
                    if response
                        .on_hover_text("The lesson stops after every step until you press Space")
                        .clicked()
                    {
                        pressed = Some(Press::Wait);
                    }
                });
            });
        });

        ui.spacing_mut().item_spacing.x = 2.0;
        let (icon, tip) = if player.paused {
            (Icon::Play, "Go on (Space)")
        } else {
            (Icon::Pause, "Hold the lesson here and try it yourself (Space)")
        };
        if icons::button(ui, icon, tip, player.paused).clicked() {
            pressed = Some(Press::Hold);
        }
        if icons::button(ui, Icon::Undo, "Say this step once more", false).clicked() {
            pressed = Some(Press::Repeat);
        }
        if icons::button(ui, Icon::Right, "On to the next step (right arrow)", false).clicked() {
            pressed = Some(Press::Skip);
        }
        if icons::button(ui, Icon::Restart, "From the beginning again", false).clicked() {
            pressed = Some(Press::Again);
        }
        if icons::button(ui, Icon::Close, "Stop the lesson. What it built stays (Esc)", false).clicked() {
            pressed = Some(Press::Stop);
        }
    });
    pressed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lesson_can_be_played() {
        for (index, tour) in TOURS.iter().enumerate() {
            assert!(TOURS[..index].iter().all(|other| other.id != tour.id));
            assert!(tour.steps.len() >= 5, "{}", tour.id);
            match tour.start {
                Start::New => {}
                Start::Example(id) => assert!(crate::examples::find(id).is_some(), "{id}"),
                Start::Radio(id) => {
                    assert!(crate::radio::LESSONS.iter().any(|lesson| lesson.id == id), "{id}");
                }
                Start::Like(id, _) => {
                    assert!(crate::practice::PROBLEMS.iter().any(|problem| problem.id == id), "{id}");
                }
            }
            assert!(figures::stages(tour.cover.0) > tour.cover.1, "{}", tour.id);
            for (number, step) in tour.steps.iter().enumerate() {
                // What is done is written in commands that a script understands.
                let commands = script::parse(step.act)
                    .unwrap_or_else(|error| panic!("{} step {}: {error}", tour.id, number + 1));
                // What Kisla is asked to do in the presentation is one of her films.
                for command in &commands {
                    if let Command::Show(key, value) = command {
                        if key == "kisla" {
                            assert!(
                                crate::showcase::kisla_asked(value).is_some(),
                                "{} step {}: Kisla has no film called `{value}`",
                                tour.id,
                                number + 1
                            );
                        }
                        // Its camera is sent somewhere it can go, and its pauses are numbers.
                        if key == "camera" {
                            assert!(
                                crate::showcase::camera_place(value).is_some(),
                                "{} step {}: the camera cannot go to `{value}`",
                                tour.id,
                                number + 1
                            );
                        }
                        if key == "hold" || key == "beat" {
                            assert!(
                                value.trim().parse::<f64>().is_ok_and(|seconds| (0.0..=8.0).contains(&seconds)),
                                "{} step {}: `{key} {value}` is not a time",
                                tour.id,
                                number + 1
                            );
                        }
                    }
                }
                // A lesson neither waits by itself, nor leaves, nor writes files.
                for command in &commands {
                    assert!(
                        !matches!(
                            command,
                            Command::Wait(_)
                                | Command::Quit
                                | Command::Shot(_)
                                | Command::Dump(_)
                                | Command::Save(_)
                        ),
                        "{} step {}: {command:?}",
                        tour.id,
                        number + 1
                    );
                }
                // The words fit the bar: three lines at most.
                let letters = step.say.chars().count();
                assert!(letters >= 20 && letters <= 235, "{} step {}: {letters} letters", tour.id, number + 1);
                // A drawing is asked for a stage that it has, and nothing is done under it.
                if let Some((figure, stage)) = step.show {
                    assert!(stage < figures::stages(figure), "{} step {}", tour.id, number + 1);
                    // A sheet stands beside the circuit, which goes on being used.
                    if !matches!(figure, Figure::Sheet(_)) {
                        assert!(step.act.is_empty() && step.look.is_empty());
                    }
                }
            }
            assert!(!minutes(tour).is_empty());
        }
    }

    #[test]
    fn every_part_and_every_problem_has_its_lesson() {
        // "When you click or place a component, it should show a lesson about it."
        for (_, kinds) in crate::app::catalog() {
            for (kind, label) in kinds {
                assert!(lesson_for_part(kind.title()).is_some(), "{label}: {}", kind.title());
                assert!(lessons_for_part(kind.title()).len() >= 2, "{label} has one lesson only");
            }
        }
        for problem in crate::practice::PROBLEMS {
            assert!(lesson_for_problem(problem.id).is_some(), "{}", problem.id);
            assert!(lesson_for_topic(problem.topic).is_some(), "{}", problem.topic);
        }
        // Every example, every exercise of the radio bench and every antenna has lessons, and
        // no list names a lesson that is not there.
        for example in crate::examples::EXAMPLES {
            assert!(lessons_for_example(example.id).len() >= 2, "{}", example.id);
        }
        for exercise in crate::radio::LESSONS {
            assert!(lessons_for_exercise(exercise.id).len() >= 2, "{}", exercise.id);
        }
        for antenna in crate::rf::ANTENNAS {
            assert!(!lessons_for_antenna(antenna.name).is_empty(), "{}", antenna.name);
        }
        // The lessons of the shelves follow one another; the worked problems stand alone.
        let last = TOURS.iter().rposition(|tour| tour.course != Course::Practice).unwrap();
        assert_eq!(next_lesson(0), Some(1));
        assert_eq!(next_lesson(last), None);
        assert_eq!(next_lesson(TOURS.len() - 1), None);
        // The shelves are in order: no lesson of an earlier shelf comes after a later one.
        let shelf = |course: Course| Course::ALL.iter().position(|other| *other == course).unwrap();
        assert!(TOURS.windows(2).all(|pair| shelf(pair[0].course) <= shelf(pair[1].course)));
    }

    /// A line of a sheet is written as large as there is room for, and no smaller than
    /// the smallest. One that is too wide even then is cut off at the edge of the sheet,
    /// and what is cut off is the end of the sum: its answer. No check read a sheet as
    /// far as its edge, and two lessons of 0.1.17 had lines without their last figure.
    #[test]
    fn every_line_of_every_sheet_fits_its_sheet() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let room = crate::figures::sheet_room(SHEET_WIDE);
        let mut cut = Vec::new();
        let mut lines_read = 0;
        let mut sheets_read = 0;
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            let mut seen: Vec<&'static [&'static str]> = Vec::new();
            for tour in TOURS {
                for step in tour.steps {
                    let Some((Figure::Sheet(lines), _)) = step.show else {
                        continue;
                    };
                    // A sheet is one table that several steps show: it is read once.
                    if seen.iter().any(|other| std::ptr::eq(*other, lines)) {
                        continue;
                    }
                    seen.push(lines);
                    sheets_read += 1;
                    for line in lines {
                        lines_read += 1;
                        let wide = crate::figures::sheet_line_wide(&painter, line);
                        if wide > room {
                            cut.push(format!("{}: {:.0} of {room:.0}: {line}", tour.id, wide));
                        }
                    }
                }
            }
        });
        println!("{lines_read} lines on {sheets_read} sheets were measured");
        assert!(lines_read > 250, "only {lines_read} lines of sheets were read");
        assert!(cut.is_empty(), "{} lines are cut off at the edge of their sheet:\n{}", cut.len(), cut.join("\n"));
    }

    /// A sheet is written line by line as its steps are said, and the number a step
    /// carries is how many lines stand on it once the step has been said. A sheet whose
    /// last line no step writes shows a sum that is never finished. Four lessons of
    /// 0.1.17 had one: two never came to their last line, and two counted their lines
    /// from nought, so that what was said was always one line ahead of what was written.
    #[test]
    fn every_line_of_every_sheet_is_written_by_a_step() {
        let mut wrong = Vec::new();
        for tour in TOURS {
            let mut sheets: Vec<(&'static [&'static str], u8)> = Vec::new();
            for step in tour.steps {
                let Some((Figure::Sheet(lines), written)) = step.show else {
                    continue;
                };
                let at = sheets.iter().position(|(other, _)| std::ptr::eq(*other, lines));
                let before = at.map_or(0, |at| sheets[at].1);
                // A sheet may come in empty, before anything is worked out.
                if usize::from(written) > lines.len() {
                    wrong.push(format!("{}: a step asks for {written} lines of a sheet that has {}", tour.id, lines.len()));
                }
                if written < before {
                    wrong.push(format!("{}: a sheet goes back from {before} lines to {written}", tour.id));
                }
                match at {
                    Some(at) => sheets[at].1 = written.max(before),
                    None => sheets.push((lines, written)),
                }
            }
            for (lines, written) in sheets {
                if usize::from(written) != lines.len() {
                    wrong.push(format!("{}: no step writes \"{}\"", tour.id, lines[lines.len() - 1]));
                }
            }
        }
        assert!(wrong.is_empty(), "{} sheets are not written to their end:\n{}", wrong.len(), wrong.join("\n"));
    }

    #[test]
    fn words_take_as_long_as_they_are() {
        assert!(reading_seconds("Next, a resistor.") < reading_seconds("Next, a resistor. It will limit the current."));
        assert!((reading_seconds("") - 0.9).abs() < 1e-9);
        assert_eq!(key_label(egui::Key::W, egui::Modifiers::NONE), "W");
        assert_eq!(key_label(egui::Key::Escape, egui::Modifiers::NONE), "Esc");
        assert_eq!(key_label(egui::Key::Z, egui::Modifiers::COMMAND), "Ctrl+Z");
    }

    /// The README and `docs/LESSONS.md` say how many lessons, problems and things to
    /// design there are, and it is what there are. A count that somebody typed goes
    /// stale the day something is added: the README said "a hundred and fourteen lessons"
    /// when there were a hundred and fifty-one. A count that a test reads does not.
    #[test]
    fn what_is_written_about_the_lessons_counts_what_there_is() {
        let readme = include_str!("../../../README.md");
        let ledger = include_str!("../../../docs/LESSONS.md");
        let steps: usize = TOURS.iter().map(|tour| tour.steps.len()).sum();
        let stages: usize = crate::apply::APPLICATIONS.iter().map(|application| application.stages.len()).sum();
        let problems = crate::practice::PROBLEMS.len();
        let things = crate::apply::APPLICATIONS.len();
        let circuits = crate::examples::EXAMPLES.len();
        let mut missing = Vec::new();
        let mut says = |file: &str, text: &str, wanted: String| {
            if !text.contains(&wanted) {
                missing.push(format!("{file} does not say \"{wanted}\""));
            }
        };
        says("README.md", readme, format!("{} lessons", TOURS.len()));
        says("README.md", readme, format!("{} shelves", Course::ALL.len()));
        says("README.md", readme, format!("{problems} practice problems"));
        says("README.md", readme, format!("{things} real things to design"));
        says("README.md", readme, format!("{stages} stages"));
        says("docs/LESSONS.md", ledger, format!("**{}**, in {steps} spoken steps, on {} shelves", TOURS.len(), Course::ALL.len()));
        says("docs/LESSONS.md", ledger, format!("| Practice problems | **{problems}**"));
        says("docs/LESSONS.md", ledger, format!("**{things}** real things to design, in {stages} stages"));
        says("docs/LESSONS.md", ledger, format!("| Circuits that run | {circuits} "));
        says("docs/LESSONS.md", ledger, format!("| Exercises of the radio bench | {} |", crate::radio::LESSONS.len()));
        for course in Course::ALL {
            let count = TOURS.iter().filter(|tour| tour.course == course).count();
            says("README.md", readme, format!("*{}* ({count})", course.name()));
            says("docs/LESSONS.md", ledger, format!("| {} | {count} |", course.name()));
        }
        assert!(missing.is_empty(), "what is written counts something else than there is:\n{}", missing.join("\n"));
    }

    /// The tag that names what is lit sits on the rim of the light at its upper left
    /// corner, and gives way to what is written and to what there is to press: along the
    /// rim, then off the light altogether.
    #[test]
    fn the_name_of_what_is_lit_keeps_off_what_is_there() {
        let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 700.0));
        let size = egui::vec2(120.0, TAG_HIGH);
        let tag_at = |light: Rect, keep_off: &[Rect], taken: &Taken| Rect::from_min_size(tag_place(light, size, screen, keep_off, taken), size);
        let clear = |tag: Rect, keep_off: &[Rect], taken: &Taken| lies_on(tag, keep_off, taken) == 0.0;

        // Nothing in the way: on the rim, at the left corner.
        let pane = Rect::from_min_max(Pos2::new(220.0, 52.0), Pos2::new(976.0, 452.0));
        let nothing = Taken::default();
        let tag = tag_at(pane, &[], &nothing);
        assert_eq!(tag.min, Pos2::new(230.0, 42.0));

        // Words at that corner: it goes along the rim until it is clear of them.
        let words = Taken {
            written: vec![Rect::from_min_max(Pos2::new(226.0, 56.0), Pos2::new(330.0, 70.0))],
            pressed: Vec::new(),
        };
        let tag = tag_at(pane, &[], &words);
        assert!(clear(tag, &[], &words), "it lies on the words: {tag:?}");
        assert!((tag.top() - 42.0).abs() < 0.01 && tag.left() > 330.0, "it is still on the rim, further along: {tag:?}");

        // A switch in the bar at the top, lit: the tag is as wide as the switch, and
        // would hide it. It goes off it, and stays in the window.
        let switch = Rect::from_min_max(Pos2::new(1074.0, 12.0), Pos2::new(1186.0, 36.0));
        let buttons = Taken {
            written: Vec::new(),
            pressed: (0..3u8).map(|index| Rect::from_min_size(Pos2::new(1080.0 + 36.0 * f32::from(index), 16.0), egui::vec2(24.0, 16.0))).collect(),
        };
        let tag = tag_at(switch, &[], &buttons);
        assert!(clear(tag, &[], &buttons), "it lies on the buttons: {tag:?}");
        assert!(!tag.intersects(switch), "it lies on what it names: {tag:?}");
        assert!(screen.contains_rect(tag), "it is not all in the window: {tag:?}");

        // The whole bar at the top, lit: there is no room above it, so the tag hangs
        // under it, and clear of what is written there.
        let bar = Rect::from_min_max(Pos2::new(4.0, 4.0), Pos2::new(1276.0, 44.0));
        let under = Taken {
            written: vec![Rect::from_min_max(Pos2::new(20.0, 62.0), Pos2::new(200.0, 76.0))],
            pressed: Vec::new(),
        };
        let tag = tag_at(bar, &[], &under);
        assert!(clear(tag, &[], &under) && tag.top() > bar.bottom() && tag.left() > 200.0, "{tag:?}");

        // The bar with the words of the lesson is drawn over the tag: it keeps off it
        // before anything else.
        let low = Rect::from_min_max(Pos2::new(4.0, 674.0), Pos2::new(1276.0, 696.0));
        let lesson_bar = Rect::from_min_max(Pos2::new(220.0, 558.0), Pos2::new(1060.0, 680.0));
        let tag = tag_at(low, &[lesson_bar], &nothing);
        assert!(!tag.intersects(lesson_bar) && screen.contains_rect(tag), "{tag:?}");

        // Nowhere is clear: it takes the place where it lies on the least, and is still
        // in the window.
        let full = Taken {
            written: vec![screen],
            pressed: Vec::new(),
        };
        let tag = tag_at(pane, &[], &full);
        assert!(screen.contains_rect(tag), "{tag:?}");
    }
}
