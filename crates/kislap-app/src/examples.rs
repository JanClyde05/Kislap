//! Circuits that come with the application. Each one is built for something to try by hand.

use crate::doc::{Doc, LedColor, OpAmpType, PartId, PartKind, Probe, Sense, WaveShape, P};
use crate::icons::Icon;

pub struct Example {
    pub id: &'static str,
    /// A short name, for a list. The circuit itself carries its full title.
    pub name: &'static str,
    /// What it shows, in a line that needs no knowledge to read.
    pub gist: &'static str,
    /// The part whose symbol stands for the example in a list.
    pub hero: fn() -> PartKind,
    pub build: fn() -> Doc,
}

/// The examples as a menu lists them: under headings, in the order they are best met. Every
/// example is on one shelf and one only (a test sees to it).
pub const SHELVES: [(&str, Icon, &[&str]); 11] = [
    ("Start here", Icon::Spark, &["led", "divider", "bell", "heat"]),
    ("Signals: filters, AC and amplifiers", Icon::Pulse, &["rc", "rectifier", "rlc", "opamp", "jfet"]),
    ("Transistors that take turns", Icon::Schematic, &["blinker", "tone"]),
    (
        "Power, timing and switching",
        Icon::Clock,
        &["regulator", "supply", "rundown", "fuse", "timer", "relay", "relay-board", "fet-board", "threshold", "latch", "dimmer", "brownout"],
    ),
    ("Things that move", Icon::Motor, &["motor", "bridge", "robot", "servo", "stepper", "brushless"]),
    ("Sensors", Icon::Target, &["night", "thermo", "ir"]),
    (
        "Modules to build",
        Icon::Bench,
        &["touch", "water", "battery-test", "continuity", "fan", "servo-tester", "tone-decoder", "clap", "intercom"],
    ),
    (
        "A board and its program",
        Icon::Bench,
        &["blink", "button", "knob", "dusk", "display", "voltmeter", "counter"],
    ),
    (
        "The ESP32 family",
        Icon::Antenna,
        &["esp-blink", "esp-button", "esp-web", "esp-socket", "esp-servo", "esp-mirror", "esp-now", "esp-time", "esp-oled", "esp-mqtt", "esp-motion", "esp-sine", "esp-coin"],
    ),
    ("Chips to program", Icon::Chip, &["tiny", "pic", "pic84", "icsp"]),
    ("Radio", Icon::Antenna, &["radio", "nrf-link", "lora-link"]),
];

pub const EXAMPLES: [Example; 68] = [
    Example {
        id: "esp-blink",
        name: "ESP32: a first sketch",
        gist: "An ESP32-C3 runs a real sketch, and says so on its serial port.",
        hero: || esp("ESP32-C3-SuperMini", "esp-blink"),
        build: esp_blink,
    },
    Example {
        id: "esp-button",
        name: "ESP32: its two buttons",
        gist: "BOOT is a button a sketch can read; RST starts the sketch again.",
        hero: || esp("ESP32-C3-SuperMini", "esp-button"),
        build: esp_button,
    },
    Example {
        id: "esp-web",
        name: "ESP32: a page and a light",
        gist: "It serves a page whose buttons switch an LED, from your browser.",
        hero: || esp("ESP32-C3-SuperMini", "esp-web"),
        build: esp_web,
    },
    Example {
        id: "esp-socket",
        name: "ESP32: a live page",
        gist: "A WebSocket: a slider dims an LED, and a knob moves the page.",
        hero: || esp("ESP32-C3-SuperMini", "esp-socket"),
        build: esp_socket,
    },
    Example {
        id: "esp-servo",
        name: "ESP32: a page turns a servo",
        gist: "A slider on a web page sends a servo to an angle, over the Wi-Fi.",
        hero: || PartKind::unit("SG90"),
        build: esp_servo,
    },
    Example {
        id: "esp-mirror",
        name: "ESP32: boards on one Wi-Fi",
        gist: "One board serves a page; the other asks it over the Wi-Fi and follows.",
        hero: || esp("ESP32-C3-SuperMini", "esp-mirror"),
        build: esp_mirror,
    },
    Example {
        id: "esp-now",
        name: "ESP32: board to board",
        gist: "ESP-NOW: one board calls, the other answers, and no router is needed.",
        hero: || esp("ESP32-C3-SuperMini", "esp-now-ping"),
        build: esp_now,
    },
    Example {
        id: "esp-time",
        name: "ESP32: the hour by Wi-Fi",
        gist: "A board with no clock asks a time server for the hour of Manila.",
        hero: || esp("ESP32-S3-SuperMini", "esp-time"),
        build: esp_time,
    },
    Example {
        id: "esp-oled",
        name: "ESP32: a clock on a display",
        gist: "A small display on two pins shows the hour from the network.",
        hero: || PartKind::Oled,
        build: esp_oled,
    },
    Example {
        id: "esp-mqtt",
        name: "ESP32: two boards, a broker",
        gist: "MQTT: a button on one board switches the lamp on the other.",
        hero: || esp("ESP32-C3-SuperMini", "esp-mqtt-lamp"),
        build: esp_mqtt,
    },
    Example {
        id: "esp-motion",
        name: "ESP32: a motion sensor",
        gist: "An MPU-6050 says which way is down: turn it, and a light comes on.",
        hero: || PartKind::unit("MPU-6050 mini"),
        build: esp_motion,
    },
    Example {
        id: "esp-sine",
        name: "ESP32: a sine from pulses",
        gist: "A pin that is only on or off draws a sine wave with its pulses.",
        hero: || esp("ESP32-C3-SuperMini", "esp-sine"),
        build: esp_sine,
    },
    Example {
        id: "led",
        name: "LED and resistor",
        gist: "A light and the resistor that protects it. Start here.",
        hero: || PartKind::Led {
            color: LedColor::Red,
        },
        build: led,
    },
    Example {
        id: "divider",
        name: "Voltage divider",
        gist: "Turn a knob and watch a voltage follow it.",
        hero: || PartKind::Potentiometer {
            ohms: 10_000.0,
            wiper: 0.5,
        },
        build: divider,
    },
    Example {
        id: "blink",
        name: "Blink: a first program",
        gist: "A board runs a real program and switches a light with it.",
        hero: || board("blink"),
        build: blink,
    },
    Example {
        id: "blinker",
        name: "Two-transistor blinker",
        gist: "Two transistors take turns lighting two LEDs.",
        hero: || PartKind::npn("2N3904"),
        build: blinker,
    },
    Example {
        id: "rc",
        name: "Low-pass filter",
        gist: "Lets slow signals through and holds fast ones back.",
        hero: || ceramic(100e-9),
        build: rc_filter,
    },
    Example {
        id: "rectifier",
        name: "Rectifier",
        gist: "Turns the back-and-forth of AC into steady DC.",
        hero: || PartKind::diode("1N4007"),
        build: rectifier,
    },
    Example {
        id: "opamp",
        name: "Inverting amplifier",
        gist: "An amplifier whose gain two resistors set.",
        hero: || PartKind::OpAmp {
            model: OpAmpType::Lm741,
        },
        build: inverting_amplifier,
    },
    Example {
        id: "rlc",
        name: "RLC ringing",
        gist: "A coil and a capacitor that ring like a bell.",
        hero: || PartKind::Inductor {
            henries: 10e-3,
            ohms: 2.0,
            make: crate::doc::CoilKind::Drum,
        },
        build: rlc,
    },
    Example {
        id: "radio",
        name: "AM radio receiver",
        gist: "Tune a coil and a capacitor to a station and hear its tone.",
        hero: || PartKind::VarCap {
            farads: 365e-12,
            turn: 0.5,
        },
        build: radio,
    },
    Example {
        id: "heat",
        name: "Heat and failure",
        gist: "What happens when a part is asked for too much.",
        hero: || resistor(150.0),
        build: heat,
    },
    Example {
        id: "night",
        name: "Night light",
        gist: "A light sensor module: an LED that comes on when it gets dark.",
        hero: || PartKind::Sensor {
            sense: Sense::Light,
            level: 300.0,
        },
        build: night_light,
    },
    Example {
        id: "thermo",
        name: "Thermometer",
        gist: "A thermistor and a resistor turn temperature into a voltage.",
        hero: || PartKind::Sensor {
            sense: Sense::Heat,
            level: 25.0,
        },
        build: thermometer,
    },
    Example {
        id: "button",
        name: "A button and a light",
        gist: "A program reads a button and switches a light over.",
        hero: || PartKind::PushButton { pressed: false },
        build: button,
    },
    Example {
        id: "knob",
        name: "A knob and a light",
        gist: "A program measures a voltage and dims a light to match.",
        hero: || PartKind::Potentiometer {
            ohms: 10_000.0,
            wiper: 0.5,
        },
        build: knob,
    },
    Example {
        id: "dusk",
        name: "Night light, as a program",
        gist: "The night light again, with the deciding done in software.",
        hero: || PartKind::Sensor {
            sense: Sense::Light,
            level: 300.0,
        },
        build: dusk,
    },
    Example {
        id: "display",
        name: "A display",
        gist: "Words and a moving wave on a small OLED screen, over two wires.",
        hero: || PartKind::Oled,
        build: display,
    },
    Example {
        id: "voltmeter",
        name: "A voltmeter of your own",
        gist: "A knob, a board and a display: a voltage in large figures.",
        hero: || PartKind::Oled,
        build: voltmeter,
    },
    Example {
        id: "ir",
        name: "Infrared obstacle sensor",
        gist: "The module from its parts: it sees what comes near without touching it.",
        hero: || PartKind::IrPair { near: 0.6 },
        build: ir_module,
    },
    Example {
        id: "counter",
        name: "Obstacle counter",
        gist: "An infrared sensor, a board and a display count what passes.",
        hero: || PartKind::IrPair { near: 0.6 },
        build: counter,
    },
    Example {
        id: "tiny",
        name: "Program an ATtiny85",
        gist: "An Arduino as the programmer: six wires, a capacitor, and Upload.",
        hero: new_tiny,
        build: tiny,
    },
    Example {
        id: "pic",
        name: "Program a PIC16F877A",
        gist: "Into the lever socket of the PICkit 3's seat, Program, and back.",
        hero: || new_programmer(crate::doc::ProgTool::Pickit3, crate::doc::PicModel::P16F877A, "Blink"),
        build: pic,
    },
    Example {
        id: "pic84",
        name: "Program a PIC16F84A",
        gist: "Eighteen legs: another mark in the socket, and J1 moved from 3 to 2.",
        hero: new_seat,
        build: pic84,
    },
    Example {
        id: "icsp",
        name: "Program a PIC where it sits",
        gist: "Five wires from the PICkit 3 to a chip that stays in its circuit.",
        hero: || new_pic(crate::doc::PicModel::P16F877A),
        build: icsp,
    },
    Example {
        id: "tone",
        name: "A tone from two transistors",
        gist: "The blinker, a thousand times faster: a buzzer makes it a note.",
        hero: || PartKind::Buzzer { active: false, smd: false },
        build: tone,
    },
    Example {
        id: "bell",
        name: "A buzzer and a button",
        gist: "An active buzzer needs only its voltage: press, and it sounds.",
        hero: || PartKind::Buzzer { active: true, smd: false },
        build: bell,
    },
    Example {
        id: "regulator",
        name: "A steady 5 V",
        gist: "A regulator holds 5 V whatever goes in, and what that costs in heat.",
        hero: || PartKind::unit("7805"),
        build: regulator,
    },
    Example {
        id: "supply",
        name: "A supply from the wall",
        gist: "Transformer, bridge, capacitor, regulator: 220 V AC becomes 12 V DC.",
        hero: || PartKind::unit("220/12V 1A"),
        build: supply,
    },
    Example {
        id: "timer",
        name: "A 555 that blinks",
        gist: "Two resistors and a capacitor set how fast a 555 switches a light.",
        hero: || PartKind::unit("NE555"),
        build: timer,
    },
    Example {
        id: "relay",
        name: "A relay and its diode",
        gist: "A button, a transistor and a coil switch a lamp in a circuit of its own.",
        hero: || PartKind::unit("SRD-05VDC-SL-C"),
        build: relay,
    },
    Example {
        id: "threshold",
        name: "A comparator decides",
        gist: "Darker than the knob says, and the light comes on: no in-between.",
        hero: || PartKind::unit("LM393"),
        build: threshold,
    },
    Example {
        id: "dimmer",
        name: "A lamp dimmer",
        gist: "A TRIAC, fired later or sooner in each half wave, dims a lamp on the mains.",
        hero: || PartKind::unit("BT136-600E"),
        build: dimmer,
    },
    Example {
        id: "motor",
        name: "A motor and its speed",
        gist: "Pulses through a MOSFET set how fast a gear motor turns.",
        hero: || PartKind::unit("TT 1:48"),
        build: motor,
    },
    Example {
        id: "bridge",
        name: "A bridge, by hand",
        gist: "Two switches say which way a driver turns a motor, and when it brakes.",
        hero: || PartKind::unit("L298N module"),
        build: bridge,
    },
    Example {
        id: "robot",
        name: "Two motors and a board",
        gist: "A program drives two motors through an L298N: forwards, a turn, backwards.",
        hero: || PartKind::unit("L298N module"),
        build: robot,
    },
    Example {
        id: "servo",
        name: "A knob and a servo",
        gist: "A knob turns a servo: the width of a pulse is an angle.",
        hero: || PartKind::unit("SG90"),
        build: servo,
    },
    Example {
        id: "relay-board",
        name: "A board and a relay",
        gist: "A board clicks a relay, and the relay switches a lamp it could never feed.",
        hero: || PartKind::unit("KY-019"),
        build: relay_board,
    },
    Example {
        id: "fet-board",
        name: "A MOSFET and a lamp",
        gist: "A knob sets pulses, and a MOSFET on its board dims a 12 V lamp with them.",
        hero: || PartKind::unit("IRF520 module"),
        build: fet_board,
    },
    Example {
        id: "stepper",
        name: "A stepper, step by step",
        gist: "A program counts steps: the shaft makes one turn, and the turn back.",
        hero: || PartKind::unit("28BYJ-48"),
        build: stepper,
    },
    Example {
        id: "brownout",
        name: "A board that starts again",
        gist: "A servo pulls the supply of its board down, and the board starts again.",
        hero: || PartKind::unit("MG996R"),
        build: brownout,
    },
    Example {
        id: "esp-coin",
        name: "A radio on a coin cell",
        gist: "A coin cell runs the chip but not its radio: the chip says why it starts again.",
        hero: || supply_of("Coin cell CR2032"),
        build: esp_coin,
    },
    Example {
        id: "brushless",
        name: "A propeller and its throttle",
        gist: "A knob is the throttle of a brushless motor, through the controller it needs.",
        hero: || PartKind::unit("A2212 1000KV"),
        build: brushless,
    },
    Example {
        id: "nrf-link",
        name: "A knob here, a light there",
        gist: "One board sends its knob by radio, and the other dims a light by it.",
        hero: || PartKind::unit("nRF24L01+"),
        build: nrf_link,
    },
    Example {
        id: "lora-link",
        name: "A reading from far away",
        gist: "A line of text goes kilometres by LoRa: slower reaches further.",
        hero: || PartKind::unit("Ra-02"),
        build: lora_link,
    },
    Example {
        id: "fuse",
        name: "A fuse that gives way",
        gist: "One lamp too many, and the fuse melts before a wire does.",
        hero: || PartKind::unit("F1A"),
        build: fuse,
    },
    Example {
        id: "jfet",
        name: "A JFET and its gate",
        gist: "A channel that conducts by itself, and a voltage on its gate that closes it.",
        hero: || PartKind::unit("2N5457"),
        build: jfet,
    },
    Example {
        id: "latch",
        name: "A thyristor that stays on",
        gist: "One press on its gate, and it conducts until its current is cut.",
        hero: || PartKind::unit("C106D"),
        build: latch,
    },
    Example {
        id: "touch",
        name: "A touch switch",
        gist: "A finger across two pads, two transistors, and a light.",
        hero: || PartKind::npn("2N3904"),
        build: touch,
    },
    Example {
        id: "water",
        name: "A water-level alarm",
        gist: "Water between two bare wires, a transistor, and a buzzer that says so.",
        hero: || PartKind::Buzzer { active: true, smd: false },
        build: water,
    },
    Example {
        id: "rundown",
        name: "A battery that runs down",
        gist: "A 9 V block feeds a light, an hour in every second, until nothing is left in it.",
        hero: || PartKind::unit("6LR61"),
        build: rundown,
    },
    Example {
        id: "battery-test",
        name: "A battery tester",
        gist: "A cell under a load, held against the voltage that says what is still good.",
        hero: || PartKind::Battery { volts: 1.5, ohms: 0.3 },
        build: battery_tester,
    },
    Example {
        id: "continuity",
        name: "A continuity tester",
        gist: "It sounds for a joint under 50 ohms, and is silent for anything more.",
        hero: || PartKind::unit("LM393"),
        build: continuity,
    },
    Example {
        id: "fan",
        name: "A fan that follows the heat",
        gist: "Warmer than a knob says, and a MOSFET starts the fan.",
        hero: || PartKind::unit("130"),
        build: fan,
    },
    Example {
        id: "servo-tester",
        name: "A servo tester",
        gist: "A 555 makes the pulses a servo listens for: a knob sets the angle.",
        hero: || PartKind::unit("SG90"),
        build: servo_tester,
    },
    Example {
        id: "tone-decoder",
        name: "A tone decoder",
        gist: "A coil and a capacitor pick one tone, and a light says it is there.",
        hero: || PartKind::Inductor {
            henries: 0.1,
            ohms: 60.0,
            make: crate::doc::CoilKind::Drum,
        },
        build: tone_decoder,
    },
    Example {
        id: "clap",
        name: "A clap switch",
        gist: "A microphone, a transistor, and a light that a clap of the hands puts on.",
        hero: || PartKind::unit("CMA-4544PF-W"),
        build: clap,
    },
    Example {
        id: "intercom",
        name: "An intercom",
        gist: "A voice at a microphone, made loud enough for the next room.",
        hero: || PartKind::Buzzer { active: false, smd: false },
        build: intercom,
    },
];

/// A circuit that is open to whoever sits here, by its name. One of the Arcade Club is
/// not found where nobody is signed in.
pub fn find(id: &str) -> Option<&'static Example> {
    find_any(id).filter(|example| crate::edition::has_example(example.id))
}

/// A circuit by its name, whoever it is open to.
pub fn find_any(id: &str) -> Option<&'static Example> {
    EXAMPLES
        .iter()
        .find(|example| example.id.eq_ignore_ascii_case(id))
}

/// The circuits that are open to whoever sits here, each with its place among all of them.
pub fn shown() -> Vec<(usize, &'static Example)> {
    EXAMPLES.iter().enumerate().filter(|(_, example)| crate::edition::has_example(example.id)).collect()
}

/// The circuit that is on the bench when nothing else was asked for: the first one there
/// ever was, which is open to everybody.
pub fn first() -> &'static Example {
    find_any("led").unwrap_or(&EXAMPLES[0])
}

/// Which example a circuit is, by the title it carries: an example that has been changed
/// is still that example.
pub fn named(title: &str) -> Option<&'static str> {
    static TITLES: std::sync::OnceLock<Vec<(String, &'static str)>> = std::sync::OnceLock::new();
    TITLES
        .get_or_init(|| EXAMPLES.iter().map(|example| ((example.build)().title, example.id)).collect())
        .iter()
        .find(|(known, _)| known == title)
        .map(|(_, id)| *id)
}

pub(crate) struct Builder {
    pub(crate) doc: Doc,
}

impl Builder {
    pub(crate) fn new(title: &str, about: &str, timebase: f64, speed: f64) -> Self {
        Self {
            doc: Doc {
                title: title.to_owned(),
                about: about.to_owned(),
                timebase,
                speed,
                ..Doc::default()
            },
        }
    }

    pub(crate) fn part(&mut self, kind: PartKind, x: i32, y: i32, rot: u8) -> PartId {
        self.doc.add_part(kind, P::new(x, y), rot, false)
    }

    fn flipped(&mut self, kind: PartKind, x: i32, y: i32, rot: u8) -> PartId {
        self.doc.add_part(kind, P::new(x, y), rot, true)
    }

    /// Wires along a path of corner points.
    pub(crate) fn wire(&mut self, path: &[(i32, i32)]) {
        for pair in path.windows(2) {
            self.doc
                .add_wire(P::new(pair[0].0, pair[0].1), P::new(pair[1].0, pair[1].1));
        }
    }

    pub(crate) fn ground(&mut self, x: i32, y: i32) {
        self.part(PartKind::Ground, x, y, 0);
    }

    fn probe(&mut self, x: i32, y: i32, channel: usize) {
        self.doc.probes.push(Probe {
            at: P::new(x, y),
            channel,
        });
    }
}

pub(crate) fn resistor(ohms: f64) -> PartKind {
    PartKind::Resistor {
        ohms,
        watts: 0.25,
        make: crate::doc::ResKind::CarbonFilm,
    }
}

/// A board of the ESP32 family with one of the sketches that come with Kislap.
pub(crate) fn esp(board: &str, sketch: &str) -> PartKind {
    PartKind::Esp {
        board: board.to_owned(),
        firmware: crate::doc::Firmware::built_in(sketch),
        usb: true,
    }
}

/// A board with its cable out: it runs on what the circuit gives it.
fn on_its_own(kind: PartKind) -> PartKind {
    match kind {
        PartKind::Board { firmware, .. } => PartKind::Board { firmware, usb: false },
        PartKind::Esp { board, firmware, .. } => PartKind::Esp { board, firmware, usb: false },
        other => other,
    }
}

fn brownout() -> Doc {
    let mut b = Builder::new(
        "A board that starts again",
        "Select A1: its serial monitor says \"The program begins.\" again and again, and the horn \
         of SV1 gets nowhere. The cable of the board is out. It runs on the 9 V block BT1 \
         through its own regulator, and the servo is on the 5 V of the board, through D1. With \
         an arm on its horn, as its panel has it, a servo of this size takes more than an \
         ampere for as long as it moves. The regulator passes 0.8 A: the 5 V falls, and below \
         2.7 V the chip stops and begins its program again. \"Its supply\" counts how often, \
         and the second trace is that 5 V. C1 carries the first thousandths of a second of a \
         start, and no more. Now click SW1: the servo has four cells of its own, D1 lets \
         nothing of them into the board, and the horn goes from end to end. The grounds stay \
         joined.",
        20e-3,
        1.0,
    );
    b.part(on_its_own(board("servo-ends")), 0, 0, 0);
    // What feeds the board, on its left: a 9 V block straight into VIN.
    b.part(supply_of("9 V battery (PP3)"), -10, 8, 1);
    b.wire(&[(-10, 6), (-5, 6)]);
    // The servo on the right, its three wires towards the right, with four tenths of
    // what stalls it on its horn: the 5 V of the board comes to it over the top through
    // a diode, and its pulse over its own top.
    b.flipped(
        PartKind::Unit {
            number: "MG996R".to_owned(),
            set: vec![0.4, 0.0],
        },
        15,
        -1,
        0,
    );
    b.part(PartKind::diode("1N5822"), 10, -12, 0);
    b.wire(&[(2, -10), (2, -12), (8, -12)]);
    b.wire(&[(12, -12), (20, -12), (20, -1), (18, -1)]);
    b.wire(&[(5, -2), (9, -2), (9, -5), (19, -5), (19, -2), (18, -2)]);
    // The capacitor every guide puts across a servo, and four cells for the servo alone
    // behind a switch that is open.
    b.part(electrolytic(470e-6), 22, 3, 1);
    b.part(PartKind::Switch { closed: false }, 24, -1, 0);
    b.part(supply_of("Four AA cells"), 28, 1, 1);
    b.wire(&[(20, -1), (22, -1), (22, 1)]);
    b.wire(&[(26, -1), (28, -1)]);
    // One ground for all of it, along the bottom.
    b.wire(&[(-10, 10), (28, 10), (28, 3)]);
    b.wire(&[(0, 8), (0, 10)]);
    b.wire(&[(18, 0), (18, 10)]);
    b.wire(&[(22, 5), (22, 10)]);
    b.ground(9, 10);
    b.probe(7, -2, 0);
    b.probe(5, -12, 1);
    b.doc
}

fn brushless() -> Doc {
    let mut b = Builder::new(
        "A propeller and its throttle",
        "Roll the mouse wheel over RV1: it is the throttle of M1. A brushless motor has three \
         wires and no brushes. The speed controller U1 switches the three in turn, and gives \
         the motor as much of the battery as the pulses on pin 9 ask for: 1000 µs is nothing, \
         2000 µs is everything. For its first three seconds the program sends 1000 µs whatever \
         the knob says, because a controller does nothing until it has seen the throttle at \
         zero. Then the propeller turns. Select M1 for its speed and for what its propeller \
         pushes with; select U1 for what it takes from the battery. The second trace is that \
         battery, three lithium cells, which sag as they are asked for more. The board has no \
         cable: it runs on the 5 V the controller gives it. Move two of the three wires of M1 \
         to each other's place, and it turns the other way.",
        2e-3,
        1.0,
    );
    b.part(on_its_own(board("esc-throttle")), 0, 0, 0);
    // The throttle: a knob across the 5 V of the board, its wiper on A0.
    b.flipped(
        PartKind::Potentiometer {
            ohms: 10_000.0,
            wiper: 0.35,
        },
        -9,
        5,
        1,
    );
    b.wire(&[(-5, 5), (-7, 5)]);
    supply_over_the_top(&mut b, -9, 3);
    b.ground(-9, 7);
    // The controller: its signal straight across from pin 9, the 5 V it gives up to
    // the supply of the board, and its ground down to the ground of everything.
    b.part(PartKind::unit("30A ESC"), 14, -1, 0);
    b.wire(&[(5, -2), (10, -2)]);
    b.wire(&[(10, -1), (8, -1), (8, -12), (2, -12)]);
    b.wire(&[(10, 0), (10, 10)]);
    // The motor, its three wires straight across from the three of the controller.
    b.part(PartKind::unit("A2212 1000KV"), 24, -1, 0);
    for y in [-2, -1, 0] {
        b.wire(&[(18, y), (21, y)]);
    }
    // Three lithium cells: their plus over the top of the motor, their minus along
    // the bottom, which is the ground of the board as well.
    b.part(supply_of("LiPo, three cells"), 31, -1, 1);
    b.wire(&[(31, -3), (31, -7), (14, -7), (14, -5)]);
    b.wire(&[(31, 1), (31, 10), (0, 10), (0, 8)]);
    b.wire(&[(14, 3), (14, 10)]);
    b.ground(5, 10);
    b.probe(7, -2, 0);
    b.probe(22, -7, 1);
    b.doc
}

/// One end of a link by an nRF24L01+, with its board at `y`: the regulator that makes
/// the 3.3 V of the radio from the 5 V of the board, the radio with a capacitor at its
/// supply, and a light on pin 3. The five wires between the board and the radio are not
/// drawn across: each ends in a label, and `mark` is what the names of this end close with.
fn nrf_end(b: &mut Builder, sketch: &str, y: i32, mark: &str) {
    b.part(board(sketch), 0, y, 0);
    b.ground(0, y + 8);
    // The light on pin 3, through its resistor, to ground.
    b.wire(&[(5, y + 4), (8, y + 4)]);
    b.part(resistor(330.0), 10, y + 4, 0);
    b.part(PartKind::Led { color: LedColor::Green }, 14, y + 4, 0);
    b.wire(&[(16, y + 4), (16, y + 6)]);
    b.ground(16, y + 6);
    // The regulator: the 5 V of the board in, 3.3 V out, along the top to the radio and
    // on to the capacitor that stands by its supply.
    b.part(PartKind::unit("AMS1117-3.3"), 9, y - 12, 0);
    b.wire(&[(2, y - 10), (2, y - 12), (6, y - 12)]);
    b.ground(9, y - 10);
    b.part(PartKind::unit("nRF24L01+"), 22, y - 8, 0);
    b.wire(&[(12, y - 12), (28, y - 12)]);
    b.ground(22, y - 4);
    b.part(electrolytic(10e-6), 28, y - 10, 1);
    b.ground(28, y - 8);
    // The bus and the two wires beside it, each by its name: the clock, what the radio
    // says, what it is told, the wire that picks it, and the wire that lets it send.
    for (pin, at, name) in [(-6, -8, "SCK"), (-5, -6, "MISO"), (-4, -7, "MOSI"), (-3, -9, "CSN"), (-2, -10, "CE")] {
        let called = format!("{name}{mark}");
        b.wire(&[(5, y + pin), (6, y + pin)]);
        b.part(PartKind::label(&called), 6, y + pin, 0);
        b.wire(&[(18, y + at), (17, y + at)]);
        b.part(PartKind::label(&called), 17, y + at, 2);
    }
}

fn nrf_link() -> Doc {
    let mut b = Builder::new(
        "A knob here, a light there",
        "Roll the mouse wheel over RV1: the light D2 of the other board follows it, and the two \
         boards share no wire. Ten times a second A1 reads its knob and hands nine bytes to its \
         radio RF1 over the four wires of a bus. RF1 sends them at 2.5 GHz; RF2 hears them and \
         answers by itself, and D1 is lit for as long as those answers come back. Each wire of a \
         bus ends in a label here: wires of one name are one wire. Now select RF2 and move it \
         away, under \"Stands at\". At a million bits a second and a thousandth of a watt it is \
         heard some 45 m off, near the ground. Further than that every packet is sent sixteen \
         times and given up, D1 goes out, and D2 after it. Select a radio for what it has to \
         spend and where that goes. A radio of this kind takes 3.3 V and no more: U1 and U2 make \
         it from the 5 V of the boards.",
        1e-3,
        1.0,
    );
    nrf_end(&mut b, "nrf-send", 0, "1");
    // The knob of the first board: across its 5 V, its wiper on A0.
    b.flipped(
        PartKind::Potentiometer {
            ohms: 10_000.0,
            wiper: 0.35,
        },
        -9,
        5,
        1,
    );
    b.wire(&[(-5, 5), (-7, 5)]);
    b.wire(&[(2, -12), (-9, -12), (-9, 3)]);
    b.ground(-9, 7);
    nrf_end(&mut b, "nrf-receive", 26, "2");
    b.probe(7, 30, 0);
    b.doc
}

/// One end of a link by LoRa, with its board at `y`: an ESP32-C3 SuperMini, a Ra-02 on
/// its 3.3 V, and a knob on GPIO 0 that chooses the spreading factor. The wires between
/// the board and the radio are joined by their names, which close with `mark`.
fn lora_end(b: &mut Builder, sketch: &str, y: i32, mark: &str, wiper: f64) {
    b.part(esp("ESP32-C3-SuperMini", sketch), 0, y, 0);
    b.part(PartKind::unit("Ra-02"), 20, y - 2, 0);
    // The 3.3 V of a board is written apart from its number: "3V31" would read as a name
    // of its own.
    let called = |name: &str| PartKind::label(&if name == "3V3" { format!("3V3_{mark}") } else { format!("{name}{mark}") });
    // On the left of the board: what the radio says, what it is told, the wire that
    // picks it, and its reset.
    for (pin, name) in [(-4, "MISO"), (-3, "MOSI"), (-2, "NSS"), (1, "RST")] {
        b.wire(&[(-5, y + pin), (-6, y + pin)]);
        b.part(called(name), -6, y + pin, 2);
    }
    // On its right: its 3.3 V, the clock, and the pin on which the radio tells.
    for (pin, name) in [(-2, "3V3"), (-1, "SCK"), (0, "DIO")] {
        b.wire(&[(5, y + pin), (6, y + pin)]);
        b.part(called(name), 6, y + pin, 0);
    }
    b.wire(&[(5, y - 3), (11, y - 3)]);
    b.ground(11, y - 3);
    // The radio: its five wires down its left, its supply above, ground below.
    for (pin, name) in [(-4, "RST"), (-3, "NSS"), (-2, "SCK"), (-1, "MOSI"), (0, "MISO")] {
        b.wire(&[(16, y + pin), (15, y + pin)]);
        b.part(called(name), 15, y + pin, 2);
    }
    b.wire(&[(20, y - 6), (20, y - 7)]);
    b.part(called("3V3"), 20, y - 7, 3);
    b.wire(&[(24, y - 2), (25, y - 2)]);
    b.part(called("DIO"), 25, y - 2, 0);
    b.ground(20, y + 2);
    // The knob: across the 3.3 V, its wiper on GPIO 0.
    b.part(PartKind::Potentiometer { ohms: 10_000.0, wiper }, 9, y + 6, 0);
    b.wire(&[(5, y + 3), (9, y + 3), (9, y + 4)]);
    b.ground(7, y + 6);
    b.part(called("3V3"), 11, y + 6, 0);
}

fn lora_link() -> Doc {
    let mut b = Builder::new(
        "A reading from far away",
        "Select RF2 and put it three kilometres off, under \"Stands at\": U2 still prints every \
         line that U1 sends, with how strong it came in. Put it thirty kilometres off, and \
         nothing comes. Now roll the mouse wheel over RV1 and over RV2 until both stand at \
         the top: the knobs choose the spreading factor, from 7 up to 12, and both ends have \
         to use the same. Each step up makes a symbol last twice as long, and lets it be read \
         2.5 dB further below the noise. At 12 a line of ten letters is in the air for a \
         second, and it arrives where at 7 it did not. That is the bargain of LoRa: slower \
         reaches further. The blue light of U1 is lit for as long as a line is in the air, and \
         the trace is the pin of that light, low while it is lit: a nick of 41 ms at 7, a whole \
         second at 12. The serial monitor of U1 says the same in figures, and that of U2 how far \
         each line stood above or below the noise. A Ra-02 is for 3.3 V altogether, which is \
         what these boards have at their pins.",
        0.2,
        1.0,
    );
    lora_end(&mut b, "esp-lora-send", 0, "1", 0.05);
    lora_end(&mut b, "esp-lora-receive", 20, "2", 0.05);
    // The pin of U1's own light, GPIO 8: low while a line is in the air.
    b.probe(-5, -1, 0);
    b.doc
}

fn esp_coin() -> Doc {
    let mut b = Builder::new(
        "ESP32: a radio on a coin cell",
        "Select U1: its serial monitor says \"Brownout detector was triggered\" again and again. \
         The cable of the board is out, and the coin cell BT1 is on its 3.3 V pin: 3 V, with 15 Ω \
         inside it. The chip alone takes 23 mA, which leaves it 2.65 V, and it runs. Then its \
         sketch switches the radio on, and for a moment that asks for a third of an ampere. The \
         cell falls to a volt, the detector in the chip stops it below 2.51 V, and it starts \
         again from the beginning: the trace is its 3.3 V. Select BT1 and change it for two AA \
         cells under \"Which one\". They have 0.3 Ω inside, and the board joins the network. A \
         coin cell is for what takes milliamperes, or sleeps nearly all the time.",
        20e-3,
        1.0,
    );
    b.part(on_its_own(esp("ESP32-C3-SuperMini", "esp-web")), 0, 0, 0);
    // The cell on the right of the board: its plus to 3V3, its minus round the outside
    // to the ground pin above that.
    b.part(supply_of("Coin cell CR2032"), 10, 0, 1);
    b.wire(&[(5, -2), (10, -2)]);
    b.wire(&[(5, -3), (12, -3), (12, 2), (10, 2)]);
    b.wire(&[(12, 2), (12, 3)]);
    b.ground(12, 3);
    b.probe(7, -2, 0);
    b.doc
}

fn esp_blink() -> Doc {
    let mut b = Builder::new(
        "ESP32: a first sketch",
        "U1 is an ESP32-C3 SuperMini: a computer with Wi-Fi the size of a thumbnail. It runs the sketch \
         as the compiler of the Arduino IDE made it. LED_BUILTIN is its own blue light, on GPIO 8, \
         and that light is lit when the pin is LOW: so the board's light and the LED on the same pin \
         take turns. The pins of this family are at 3.3 V, not 5 V: (3.3 V - 1.9 V) / 220 Ω is 6 mA. \
         Select U1 to read what it says on its serial port, and to change its sketch.",
        0.2,
        1.0,
    );
    b.part(esp("ESP32-C3-SuperMini", "esp-blink"), 0, 0, 0);
    // The LED on GPIO 8, on the left of the board: through its resistor to ground.
    b.part(resistor(220.0), -9, -1, 0);
    b.part(PartKind::Led { color: LedColor::Red }, -15, -1, 2);
    b.wire(&[(-5, -1), (-7, -1)]);
    b.wire(&[(-11, -1), (-13, -1)]);
    b.wire(&[(-17, -1), (-19, -1), (-19, 1)]);
    b.ground(-19, 1);
    b.wire(&[(5, -3), (8, -3)]);
    b.ground(8, -3);
    b.probe(-6, -1, 0);
    b.doc
}

fn esp_button() -> Doc {
    let mut b = Builder::new(
        "ESP32: the two buttons of the board",
        "Every board of the family has two buttons, and both can be held here with the mouse: on the board \
         itself, or under \"Its buttons\" when U1 is selected. BOOT is between GPIO 9 and ground. The board \
         holds that pin up through 10 kΩ, so the probe reads 3.3 V, and 0 V while the button is down: the \
         sketch counts each press and turns the light of the board over. RST stops the chip while it is \
         down, and the sketch starts from its beginning when it is let go. Hold BOOT while RST is tapped \
         (Shift on RST does it, and so does the third button of the panel), and the chip waits for a \
         program instead of running its sketch, as the real one does.",
        0.2,
        1.0,
    );
    b.part(esp("ESP32-C3-SuperMini", "esp-button"), 0, 0, 0);
    b.wire(&[(5, -3), (8, -3)]);
    b.ground(8, -3);
    b.probe(-5, 0, 0);
    b.doc
}

/// An ESP32-C3 SuperMini with an LED on GPIO 4, the fourth pin down its right side, and its
/// ground: what the sketches that switch a light are written for. `y` is where the board is.
fn esp_with_light(b: &mut Builder, sketch: &str, y: i32, color: LedColor) {
    b.part(esp("ESP32-C3-SuperMini", sketch), 0, y, 0);
    b.part(resistor(220.0), 13, y - 1, 0);
    b.part(PartKind::Led { color }, 18, y - 1, 0);
    b.wire(&[(5, y - 1), (11, y - 1)]);
    b.wire(&[(15, y - 1), (16, y - 1)]);
    b.wire(&[(20, y - 1), (22, y - 1), (22, y + 1)]);
    b.ground(22, y + 1);
    // Its ground: a step up, and the symbol hangs from the end of the wire, clear of
    // the wire to the LED and of the probe on it.
    b.wire(&[(5, y - 3), (6, y - 3), (6, y - 4), (8, y - 4)]);
    b.ground(8, y - 4);
}

fn esp_web() -> Doc {
    let mut b = Builder::new(
        "ESP32: a web page that switches a light",
        "U1 joins the Wi-Fi and starts a web server: select it and read its serial port. Then press \
         \"Open its page\" under Its radio: the page the board serves opens in the browser of this \
         computer, and its two buttons switch LED1 on GPIO 4. The page is made by the sketch itself, \
         line by line: press \"Write a sketch\" to read it and change it. In Kislap the Wi-Fi of the \
         place lets any name and any password in; on your own board, put the name and the password \
         of your Wi-Fi into the first lines of the sketch. (3.3 V - 1.9 V) / 220 Ω is 6 mA.",
        0.2,
        1.0,
    );
    esp_with_light(&mut b, "esp-web", 0, LedColor::Red);
    b.probe(8, -1, 0);
    b.doc
}

fn esp_servo() -> Doc {
    let mut b = Builder::new(
        "ESP32: a page that turns a servo",
        "U1 joins the Wi-Fi and serves a page with a slider: select U1 and press \"Open its \
         page\" under Its radio. Move the slider in the browser, and the horn of SV1 goes to \
         that angle. The page asks the board for /to?angle=120, and the board changes the \
         width of the pulses on GPIO 4: the scope shows them, fifty a second. The chip makes \
         them by itself (ledcAttach, ledcWrite), and a pin of 3.3 V tells a servo as well as \
         one of 5 V. The servo runs on the four cells of BT1, not on the board.",
        2e-3,
        1.0,
    );
    b.part(esp("ESP32-C3-SuperMini", "esp-servo"), 0, 0, 0);
    // Its ground: a step up, and the symbol hangs from the end of the wire.
    b.wire(&[(5, -3), (6, -3), (6, -4), (8, -4)]);
    b.ground(8, -4);
    // The signal, straight across from GPIO 4; the servo's own supply under it.
    b.part(PartKind::unit("SG90"), 13, 0, 0);
    b.wire(&[(5, -1), (10, -1)]);
    b.part(supply_of("Four AA cells"), 8, 7, 1);
    b.wire(&[(10, 0), (8, 0), (8, 5)]);
    b.wire(&[(10, 1), (10, 3), (14, 3), (14, 11), (8, 11), (8, 9)]);
    b.ground(11, 11);
    b.probe(7, -1, 0);
    b.doc
}

fn esp_socket() -> Doc {
    let mut b = Builder::new(
        "ESP32: a page that works the circuit live",
        "A page of your own that works a circuit as it happens. U1 serves one page on port 80, and \
         the page opens a WebSocket to it on port 81: a line that stays open, on which either side \
         speaks when it has something to say. Select U1 and press \"Open its page\". Move the slider \
         of the page: LED1 on GPIO 7 dims, by pulses the scope shows on channel 1. Turn RV1 here with \
         the wheel of the mouse, or hold BOOT on the board: the page follows at once, and nothing was \
         asked for again. R2 keeps the top of the knob at 2.5 V, as much as this chip measures: \
         3.3 V × 10 kΩ / 13.3 kΩ. Open the page in two windows: both follow each other.",
        0.002,
        1.0,
    );
    b.part(esp("ESP32-C3-SuperMini", "esp-socket"), 0, 0, 0);
    // The LED on GPIO 7, on the left of the board: through its resistor to ground.
    b.part(resistor(220.0), -9, -2, 0);
    b.part(PartKind::Led { color: LedColor::Red }, -15, -2, 2);
    b.wire(&[(-5, -2), (-7, -2)]);
    b.wire(&[(-11, -2), (-13, -2)]);
    b.wire(&[(-17, -2), (-19, -2), (-19, 0)]);
    b.ground(-19, 0);
    // The knob on GPIO 3, on the right: 3.3 kΩ from 3.3 V to its top, its foot on ground,
    // its middle leg to the pin.
    b.part(resistor(3_300.0), 11, -2, 0);
    b.part(
        PartKind::Potentiometer {
            ohms: 10_000.0,
            wiper: 0.4,
        },
        14,
        2,
        3,
    );
    b.wire(&[(5, -2), (9, -2)]);
    b.wire(&[(13, -2), (14, -2), (14, 0)]);
    b.wire(&[(5, 0), (9, 0), (9, 2), (12, 2)]);
    b.wire(&[(14, 4), (14, 6)]);
    b.ground(14, 6);
    // Its ground: a step up, clear of the wire from 3V3, and the symbol hangs from there.
    b.wire(&[(5, -3), (6, -3), (6, -4), (8, -4)]);
    b.ground(8, -4);
    b.probe(-6, -2, 0);
    b.probe(10, 2, 1);
    b.doc
}

fn esp_mirror() -> Doc {
    let mut b = Builder::new(
        "ESP32: two boards on one Wi-Fi",
        "Two boards, and no wire between them. U1 serves a web page that switches its light and \
         calls itself light.local. U2 asks U1 twice a second, over the Wi-Fi, what its light is, \
         and switches its own LED to match. Select U1 and press \"Open its page\", then switch \
         the light on in the browser: LED1 lights, and within a second LED2 follows. Select U2 to \
         read what it says, and press Reset on U1 to see what U2 says when nobody answers.",
        0.2,
        1.0,
    );
    esp_with_light(&mut b, "esp-web", 0, LedColor::Red);
    esp_with_light(&mut b, "esp-mirror", 14, LedColor::Green);
    b.probe(8, -1, 0);
    b.probe(8, 13, 1);
    b.doc
}

fn esp_now() -> Doc {
    let mut b = Builder::new(
        "ESP32: two boards, no network",
        "ESP-NOW: frames from board to board by their addresses, with no Wi-Fi network at all. Both \
         boards run the same sketch. Once a second each calls out to everyone who listens; a board \
         that hears a call answers the caller alone, and the caller's LED blinks when the answer has \
         arrived. Select a board and read its serial port: it says its own address and whose calls \
         it hears. Delete one board and run again: the other says that nobody answers.",
        0.2,
        1.0,
    );
    esp_with_light(&mut b, "esp-now-ping", 0, LedColor::Red);
    esp_with_light(&mut b, "esp-now-ping", 14, LedColor::Yellow);
    b.probe(8, -1, 0);
    b.probe(8, 13, 1);
    b.doc
}

fn esp_time() -> Doc {
    let mut b = Builder::new(
        "ESP32: the hour from the network",
        "A chip has no clock that knows the date: when it starts, it is 1 January 1970 to it. U1 \
         joins the Wi-Fi, names a time server and says that Manila is eight hours ahead of \
         Greenwich. From then on it knows the date and the hour: select it and read its serial \
         port. In Kislap the hour comes from the clock of this computer, with or without the \
         internet.",
        0.2,
        1.0,
    );
    b.part(esp("ESP32-S3-SuperMini", "esp-time"), 0, 0, 0);
    b.wire(&[(5, -3), (9, -3)]);
    b.ground(9, -3);
    b.doc
}

fn esp_oled() -> Doc {
    let mut b = Builder::new(
        "ESP32: a clock on a display",
        "DS1 is a small screen on the two-wire bus, and on this family any two pins can be that \
         bus: the sketch names GPIO 7 for the data and GPIO 6 for the clock with Wire.begin(7, 6). \
         U1 joins the Wi-Fi, asks a time server for the hour and writes the time of Manila on the \
         display: select DS1 to see it large. The display takes its supply from the 3V3 pin and \
         not from 5 V: its own two resistors pull the wires of the bus up to its supply, and the \
         pins of this family do not stand 5 V. Take the wire off VCC and the display goes dark; \
         put it back and press Reset on U1, and it is drawn on again.",
        0.2,
        1.0,
    );
    b.part(esp("ESP32-C3-SuperMini", "esp-oled"), 0, 0, 0);
    b.part(PartKind::Oled, -16, 4, 0);
    // Its clock to GPIO 6 and its data to GPIO 7, the second and third pins down the left.
    b.wire(&[(-15, 0), (-15, -3), (-5, -3)]);
    b.wire(&[(-13, 0), (-13, -2), (-5, -2)]);
    // Its supply from the 3V3 pin, over the top of the board.
    b.wire(&[(-17, 0), (-17, -7), (9, -7), (9, -2), (5, -2)]);
    // Ground, for the display and for the board.
    b.wire(&[(-19, 0), (-19, -2), (-25, -2), (-25, 0)]);
    b.ground(-25, 0);
    b.wire(&[(5, -3), (7, -3), (7, -5)]);
    b.ground(7, -5);
    b.doc
}

fn esp_mqtt() -> Doc {
    let mut b = Builder::new(
        "ESP32: two boards and a broker",
        "MQTT is how small things talk without knowing each other. Both boards connect to a broker, \
         which in Kislap is part of the Wi-Fi of the place. Click SW1: U2 publishes \"toggle\" on the \
         topic kislap/lamp/set. U1 subscribed to that topic, so the broker hands it the message and \
         LED1 switches over. U1 then publishes what its lamp is, and LED2 on U2 follows. Select a \
         board and press \"See the broker\" under Its radio: every message is listed there, and you \
         can publish your own. Send on, off or toggle to kislap/lamp/set, and the lamp obeys you as \
         it obeys the button. Press Reset on U1 and the broker publishes its last will.",
        0.2,
        1.0,
    );
    esp_with_light(&mut b, "esp-mqtt-lamp", 0, LedColor::Yellow);
    esp_with_light(&mut b, "esp-mqtt-switch", 14, LedColor::Green);
    // The button of U2: from GPIO 5, the first pin down its left side, to ground.
    b.part(PartKind::PushButton { pressed: false }, -9, 10, 0);
    b.wire(&[(-5, 10), (-7, 10)]);
    b.wire(&[(-11, 10), (-13, 10), (-13, 12)]);
    b.ground(-13, 12);
    b.probe(8, -1, 0);
    b.probe(8, 13, 1);
    b.doc
}

/// A motion sensor on two pins of a board, and a light that says when it is tilted.
fn esp_motion() -> Doc {
    let mut b = Builder::new(
        "ESP32: a motion sensor",
        "The MPU-6050 feels which way is down. U1 asks it over two wires, GPIO 7 the data and \
         GPIO 6 the clock, with nothing but Wire: an address, the number of a register, and the \
         bytes that are there. Select U1 and read its serial port: the pull of the earth along \
         the three axes of the sensor, and which side is up. Then select the sensor and turn it \
         with the sliders of its panel: past 30 degrees LED1 lights. Take the wire off its VCC, \
         press Reset on U1, and the sketch says that nobody answers.",
        0.2,
        1.0,
    );
    b.part(esp("ESP32-C3-SuperMini", "esp-motion"), 0, 0, 0);
    // The light on GPIO 4, and the ground of the board.
    b.part(resistor(220.0), 13, -1, 0);
    b.part(PartKind::Led { color: LedColor::Red }, 18, -1, 0);
    b.wire(&[(5, -1), (11, -1)]);
    b.wire(&[(15, -1), (16, -1)]);
    b.wire(&[(20, -1), (22, -1), (22, 1)]);
    b.ground(22, 1);
    b.wire(&[(5, -3), (7, -3), (7, -5)]);
    b.ground(7, -5);
    // The sensor, turned so that the two pins of its bus face the board: its clock to
    // GPIO 6 and its data to GPIO 7.
    b.flipped(PartKind::unit("MPU-6050 mini"), -14, -2, 0);
    b.wire(&[(-10, -3), (-5, -3)]);
    b.wire(&[(-10, -1), (-8, -1), (-8, -2), (-5, -2)]);
    // Its supply from the 3V3 pin, over the top of the board; its ground; and its address
    // pin on ground, so that it answers at 0x68.
    b.wire(&[(-14, -6), (-14, -7), (9, -7), (9, -2), (5, -2)]);
    b.ground(-14, 2);
    b.wire(&[(-18, -1), (-20, -1), (-20, 1)]);
    b.ground(-20, 1);
    b.doc
}

fn esp_sine() -> Doc {
    let mut b = Builder::new(
        "ESP32: a sine wave made of pulses",
        "A pin is only ever at 0 V or at 3.3 V. U1 pulses GPIO 5 twenty thousand times a second \
         and makes each pulse a little longer or shorter than the last, so that the average \
         follows a sine wave. R1 and C1 keep the average and let the pulses go: channel 1 of the \
         scope is the pin, channel 2 what comes after the resistor. Select U1 and type a number \
         into its serial monitor: 5 for five waves a second. R1 times C1 is 2.2 ms, so a wave \
         much faster than that is smoothed away with the pulses.",
        50e-3,
        1.0,
    );
    b.part(esp("ESP32-C3-SuperMini", "esp-sine"), 0, 0, 0);
    b.wire(&[(5, -3), (8, -3)]);
    b.ground(8, -3);
    // GPIO 5, the first pin down the left: through the resistor to the capacitor.
    b.part(resistor(1000.0), -9, -4, 0);
    b.wire(&[(-5, -4), (-7, -4)]);
    b.part(ceramic(2.2e-6), -15, -2, 1);
    b.wire(&[(-11, -4), (-15, -4)]);
    b.ground(-15, 0);
    b.probe(-6, -4, 0);
    b.probe(-13, -4, 1);
    b.doc
}

/// A board with one of the sketches that come with Kislap.
pub(crate) fn board(sketch: &str) -> PartKind {
    PartKind::Board {
        firmware: crate::doc::Firmware::built_in(sketch),
        usb: true,
    }
}

fn battery(volts: f64) -> PartKind {
    PartKind::Battery { volts, ohms: 1.5 }
}

/// One of the supplies there are to choose from, by its name.
fn supply_of(name: &str) -> PartKind {
    let (_, _, volts, ohms) = crate::variety::SUPPLIES.iter().find(|supply| supply.0 == name).expect("a supply of that name");
    PartKind::Battery { volts: *volts, ohms: *ohms }
}

fn electrolytic(farads: f64) -> PartKind {
    PartKind::Capacitor {
        farads,
        polarized: true,
        volts: 25.0,
        make: crate::doc::CapKind::Electrolytic,
    }
}

/// A small capacitor without a plus and a minus: C0G where that is made, X7R above it.
fn ceramic(farads: f64) -> PartKind {
    PartKind::Capacitor {
        farads,
        polarized: false,
        volts: 50.0,
        make: if farads <= 10e-9 { crate::doc::CapKind::CeramicC0g } else { crate::doc::CapKind::CeramicX7r },
    }
}

/// The wall socket: 220 V as a meter reads it, sixty times a second.
fn mains() -> PartKind {
    PartKind::FunctionGen {
        shape: WaveShape::Sine,
        amplitude: 311.0,
        offset: 0.0,
        freq: 60.0,
        duty: 0.5,
        ohms: 0.5,
        tone: 1000.0,
        depth: 0.6,
    }
}

fn regulator() -> Doc {
    let mut b = Builder::new(
        "A steady 5 V",
        "BT1 is a 12 V adapter. U1 holds 5 V at its output whatever goes in, as long as that is \
         7 V or more: select BT1 and take it down to 6 V, and the output follows the input \
         down, two volts below it. What U1 takes away it turns into heat. Close SW1: half an \
         ampere now, and (12 V - 5 V) x 0.5 A is 3.5 W in a case that gets rid of one. It \
         shuts itself down, cools, and starts again. Open the thermal view and watch.",
        2e-3,
        1.0,
    );
    b.part(PartKind::Battery { volts: 12.0, ohms: 0.2 }, 0, 2, 1);
    b.part(ceramic(330e-9), 4, 2, 1);
    b.part(PartKind::unit("7805"), 10, -4, 0);
    b.part(ceramic(100e-9), 16, 2, 1);
    b.part(PartKind::Voltmeter, 20, 2, 1);
    b.part(resistor(220.0), 24, -1, 1);
    b.part(PartKind::Led { color: LedColor::Green }, 24, 4, 1);
    b.part(PartKind::Switch { closed: false }, 28, -1, 1);
    b.part(
        PartKind::Resistor {
            ohms: 10.0,
            watts: 5.0,
            make: crate::doc::ResKind::Wirewound,
        },
        28,
        4,
        1,
    );
    // What goes in, along the top, and what comes out.
    b.wire(&[(0, 0), (0, -4), (7, -4)]);
    b.wire(&[(4, -4), (4, 0)]);
    b.wire(&[(13, -4), (28, -4)]);
    b.wire(&[(16, -4), (16, 0)]);
    b.wire(&[(20, -4), (20, 0)]);
    b.wire(&[(24, -4), (24, -3)]);
    b.wire(&[(24, 1), (24, 2)]);
    b.wire(&[(28, -4), (28, -3)]);
    b.wire(&[(28, 1), (28, 2)]);
    // Ground, along the bottom.
    b.wire(&[(0, 4), (0, 8), (28, 8)]);
    b.wire(&[(4, 4), (4, 8)]);
    b.wire(&[(10, -2), (10, 8)]);
    b.wire(&[(16, 4), (16, 8)]);
    b.wire(&[(20, 4), (20, 8)]);
    b.wire(&[(24, 6), (24, 8)]);
    b.wire(&[(28, 6), (28, 8)]);
    b.ground(12, 8);
    b.probe(2, -4, 0);
    b.probe(14, -4, 1);
    b.doc
}

fn supply() -> Doc {
    let mut b = Builder::new(
        "A supply from the wall",
        "VG1 is the wall socket: 220 V, which swings to 311 V each way. T1 brings it down to \
         12 V and keeps the two sides apart. BR1 turns both halves of the wave the same way \
         round, C1 fills at each peak and feeds the gap between them, and U1 makes a steady \
         12 V of what is left. Probe 1 is before the regulator: see the ripple, 120 times a \
         second. Probe 2 is after it. Make C1 100 µF and watch the ripple reach down to where \
         the regulator can no longer hold on.",
        5e-3,
        1.0,
    );
    b.part(mains(), -24, 0, 1);
    b.part(PartKind::unit("T500mA"), -19, -2, 0);
    b.part(PartKind::unit("220/12V 1A"), -12, 0, 0);
    b.part(PartKind::unit("W10M"), 0, 0, 1);
    b.part(
        PartKind::Capacitor {
            farads: 1000e-6,
            polarized: true,
            volts: 35.0,
            make: crate::doc::CapKind::Electrolytic,
        },
        7,
        2,
        1,
    );
    b.part(PartKind::unit("7812"), 13, 0, 0);
    b.part(ceramic(100e-9), 19, 2, 1);
    b.part(
        PartKind::Resistor {
            ohms: 100.0,
            watts: 2.0,
            make: crate::doc::ResKind::MetalOxide,
        },
        23,
        2,
        1,
    );
    b.part(PartKind::Voltmeter, 27, 2, 1);
    // The side of the mains: the fuse, and the first winding.
    b.wire(&[(-24, -2), (-21, -2)]);
    b.wire(&[(-17, -2), (-15, -2)]);
    b.wire(&[(-15, 2), (-24, 2)]);
    // The second winding to the two alternating legs of the bridge.
    b.wire(&[(-9, -2), (-9, -5), (0, -5), (0, -3)]);
    b.wire(&[(-9, 2), (-9, 5), (0, 5), (0, 3)]);
    // Its minus is ground; its plus goes on to the capacitor and the regulator.
    b.wire(&[(-3, 0), (-5, 0)]);
    b.ground(-5, 0);
    b.wire(&[(3, 0), (10, 0)]);
    b.wire(&[(16, 0), (27, 0)]);
    b.wire(&[(7, 4), (7, 6), (27, 6)]);
    b.wire(&[(13, 2), (13, 6)]);
    b.wire(&[(19, 4), (19, 6)]);
    b.wire(&[(23, 4), (23, 6)]);
    b.wire(&[(27, 4), (27, 6)]);
    b.ground(16, 6);
    b.probe(5, 0, 0);
    b.probe(17, 0, 1);
    b.doc
}

fn timer() -> Doc {
    let mut b = Builder::new(
        "A 555 that blinks",
        "C1 fills through R1 and R2 until it reaches two thirds of the supply; the 555 then \
         empties it through R2 down to one third, and it starts again. While it fills, the \
         output is high and the LED is lit. f = 1.44 / ((R1 + 2 x R2) x C1): about once a \
         second here. Make C1 100 nF and it is a tone of a hundred hertz; put a buzzer where \
         the LED is. Probe 2 is on the capacitor: a sawtooth between the two thirds.",
        0.2,
        1.0,
    );
    b.part(battery(9.0), -16, 1, 1);
    b.part(PartKind::unit("NE555"), 0, 0, 0);
    b.part(resistor(10_000.0), -8, -5, 1);
    b.part(resistor(68_000.0), -8, 0, 1);
    b.part(electrolytic(10e-6), -8, 5, 1);
    b.part(ceramic(10e-9), 1, 7, 1);
    b.part(resistor(470.0), 8, 0, 0);
    b.part(PartKind::Led { color: LedColor::Red }, 12, 3, 1);
    // The supply along the top: the 555, its reset, and the top of R1.
    b.wire(&[(-16, -1), (-16, -8), (1, -8), (1, -5)]);
    b.wire(&[(-1, -8), (-1, -5)]);
    b.wire(&[(-8, -8), (-8, -7)]);
    // Between the two resistors: the discharge leg. Below R2: threshold and trigger, and C1.
    b.wire(&[(-8, -3), (-8, -2)]);
    b.wire(&[(-4, -2), (-8, -2)]);
    b.wire(&[(-4, 2), (-8, 2)]);
    b.wire(&[(-4, 0), (-6, 0), (-6, 2)]);
    b.wire(&[(-8, 2), (-8, 3)]);
    // Its output, and the light.
    b.wire(&[(4, 0), (6, 0)]);
    b.wire(&[(10, 0), (12, 0), (12, 1)]);
    // Ground along the bottom.
    b.wire(&[(-16, 3), (-16, 10), (12, 10), (12, 5)]);
    b.wire(&[(-8, 7), (-8, 10)]);
    b.wire(&[(-1, 5), (-1, 10)]);
    b.wire(&[(1, 9), (1, 10)]);
    b.ground(-12, 10);
    b.probe(5, 0, 0);
    b.probe(-7, 2, 1);
    b.doc
}

fn relay() -> Doc {
    let mut b = Builder::new(
        "A relay and its diode",
        "Press and hold SW1. Four milliamperes into the base of Q1 switch the 71 mA of the \
         coil of K1; its armature goes over, and LA1 lights in a circuit of its own, with its \
         own battery, that touches nothing of the first. Let go: the coil's current cannot \
         stop at once, and circles through D1 until it has died away. Now delete D1, press \
         and let go again: with no way round, the coil drives the collector up by hundreds of \
         volts, and Q1 does not survive it. That is what the diode is for.",
        5e-3,
        1.0,
    );
    b.part(PartKind::Battery { volts: 5.0, ohms: 0.1 }, -18, 0, 1);
    b.part(PartKind::PushButton { pressed: false }, -22, 8, 0);
    b.part(resistor(1000.0), -16, 8, 0);
    b.part(PartKind::npn("2N2222A"), -10, 8, 0);
    b.part(PartKind::diode("1N4007"), -9, 0, 3);
    b.part(PartKind::unit("SRD-05VDC-SL-C"), 0, 0, 0);
    b.part(PartKind::unit("12V 5W"), 12, -4, 0);
    b.part(battery(12.0), 18, 2, 1);
    // Five volts along the top: the button, the coil, and the bar of the diode.
    b.wire(&[(-18, -2), (-18, -6)]);
    b.wire(&[(-24, 8), (-24, -6), (-9, -6)]);
    b.wire(&[(-9, -6), (-9, -4)]);
    b.wire(&[(-9, -4), (-9, -2)]);
    b.wire(&[(-3, -1), (-5, -1), (-5, -4), (-9, -4)]);
    // The other end of the coil: the diode, and the collector.
    b.wire(&[(-3, 1), (-5, 1), (-5, 4), (-9, 4)]);
    b.wire(&[(-9, 2), (-9, 4)]);
    b.wire(&[(-9, 4), (-9, 6)]);
    // The button, through R1, to the base.
    b.wire(&[(-20, 8), (-18, 8)]);
    b.wire(&[(-14, 8), (-12, 8)]);
    b.wire(&[(-18, 2), (-18, 4)]);
    b.ground(-18, 4);
    b.wire(&[(-9, 10), (-9, 11)]);
    b.ground(-9, 11);
    // The other circuit: its battery, the lamp, and the contact.
    b.wire(&[(18, 0), (18, -4), (14, -4)]);
    b.wire(&[(10, -4), (6, -4), (6, -1), (3, -1)]);
    b.wire(&[(0, 3), (0, 8), (18, 8), (18, 4)]);
    b.probe(-9, 5, 0);
    b.probe(8, -4, 1);
    b.doc
}

fn threshold() -> Doc {
    let mut b = Builder::new(
        "A comparator decides",
        "LDR1 and R1 divide the supply by how much light there is: the darker, the lower the \
         voltage on IN+. RV1 sets a voltage on IN- to compare it with. While IN+ is above IN- \
         the comparator lets its output go, and the LED is dark. The moment IN+ falls below, \
         it pulls its output down and the LED lights: all at once, nothing in between. Select \
         LDR1 and take its light away, slowly. Then turn RV1: it is the knob for how dark is \
         dark.",
        1e-3,
        1.0,
    );
    b.part(PartKind::Battery { volts: 5.0, ohms: 0.1 }, -18, 0, 1);
    b.part(
        PartKind::Sensor {
            sense: Sense::Light,
            level: 300.0,
        },
        -12,
        -1,
        1,
    );
    b.part(resistor(10_000.0), -12, 5, 1);
    b.part(
        PartKind::Potentiometer {
            ohms: 10_000.0,
            wiper: 0.5,
        },
        -7,
        -1,
        1,
    );
    b.part(PartKind::unit("LM393"), 0, 0, 0);
    b.part(resistor(330.0), 7, -4, 1);
    b.part(PartKind::Led { color: LedColor::Yellow }, 7, 0, 1);
    // The supply along the top.
    b.wire(&[(-18, -2), (-18, -6), (7, -6)]);
    b.wire(&[(-12, -6), (-12, -3)]);
    b.wire(&[(-7, -6), (-7, -3)]);
    b.wire(&[(0, -6), (0, -2)]);
    // What the knob says, to IN-. What the light says, to IN+.
    b.wire(&[(-5, -1), (-3, -1)]);
    b.wire(&[(-12, 1), (-12, 3)]);
    b.wire(&[(-12, 3), (-5, 3), (-5, 1), (-3, 1)]);
    b.ground(-7, 1);
    // The output pulls the LED's cathode down.
    b.wire(&[(3, 0), (5, 0), (5, 2), (7, 2)]);
    // Ground along the bottom.
    b.wire(&[(-18, 2), (-18, 8), (0, 8), (0, 2)]);
    b.wire(&[(-12, 7), (-12, 8)]);
    b.ground(-15, 8);
    b.probe(-9, 3, 0);
    b.probe(4, 0, 1);
    b.doc
}

fn fuse() -> Doc {
    let mut b = Builder::new(
        "A fuse that gives way",
        "F1 is the weakest piece of this circuit, on purpose. LA1 takes 0.4 A through it, and \
         a fuse of 1 A lets that pass for as long as you like. Close SW1: LA2 takes 1.75 A \
         more, the fuse carries twice what it is made for, and its wire melts before any \
         other wire gets warm. Both lamps go dark. Select F1 and choose a kind to put a new \
         one in: one that stands a little above what the circuit takes when all is well, and \
         below what its wires can carry.",
        1e-3,
        1.0,
    );
    b.part(PartKind::Battery { volts: 12.0, ohms: 0.1 }, -12, 1, 1);
    b.part(PartKind::unit("F1A"), -7, -6, 0);
    b.part(PartKind::unit("12V 5W"), -2, -1, 1);
    b.part(PartKind::Switch { closed: false }, 4, -6, 0);
    b.part(PartKind::unit("12V 21W"), 8, -1, 1);
    // From the battery through the fuse: everything else hangs behind it.
    b.wire(&[(-12, -1), (-12, -6), (-9, -6)]);
    b.wire(&[(-5, -6), (2, -6)]);
    b.wire(&[(-2, -6), (-2, -3)]);
    b.wire(&[(6, -6), (8, -6), (8, -3)]);
    // Back along the bottom.
    b.wire(&[(-12, 3), (-12, 6), (8, 6), (8, 1)]);
    b.wire(&[(-2, 1), (-2, 6)]);
    b.ground(-7, 6);
    b.probe(0, -6, 0);
    b.doc
}

fn jfet() -> Doc {
    let mut b = Builder::new(
        "A JFET and its gate",
        "Q1 is a channel that conducts by itself: with its gate at the voltage of its source, \
         3 mA flow, and AM1 shows them. RV1 takes the gate below the source, down to the 3 V \
         of BT2, which stands the other way round. Turn RV1: the further down the gate goes, \
         the narrower the channel, and at 1.5 V below the source nothing flows any more. No \
         current goes into the gate at any of this: it steers by its voltage alone.",
        1e-3,
        1.0,
    );
    b.part(battery(9.0), -12, 1, 1);
    b.part(PartKind::Ammeter, -6, -6, 0);
    b.part(resistor(1000.0), 1, -3, 1);
    b.part(PartKind::unit("2N5457"), 0, 3, 0);
    b.part(PartKind::Battery { volts: 3.0, ohms: 1.0 }, -9, 5, 3);
    b.part(
        PartKind::Potentiometer {
            ohms: 10_000.0,
            wiper: 1.0,
        },
        -6,
        5,
        1,
    );
    // Nine volts through the meter and R1 to the drain.
    b.wire(&[(-12, -1), (-12, -6), (-8, -6)]);
    b.wire(&[(-4, -6), (1, -6), (1, -5)]);
    b.wire(&[(1, -1), (1, 1)]);
    // The gate hangs on the knob, which lies between ground and 3 V below it.
    b.wire(&[(-9, 3), (-6, 3)]);
    b.wire(&[(-4, 5), (-3, 5), (-3, 3), (-2, 3)]);
    // Ground along the bottom: the source, the foot of the knob, and the plus of BT2.
    b.wire(&[(-12, 3), (-12, 8), (1, 8), (1, 5)]);
    b.wire(&[(-9, 7), (-9, 8)]);
    b.wire(&[(-6, 7), (-6, 8)]);
    b.ground(-3, 8);
    b.probe(-3, 4, 0);
    b.probe(1, 0, 1);
    b.doc
}

fn latch() -> Doc {
    let mut b = Builder::new(
        "A thyristor that stays on",
        "Press SW2 for a moment. Eleven milliamperes into the gate of Q1 are enough: it \
         switches on, LA1 lights, and it stays lit after the button is let go. A thyristor \
         holds itself on for as long as current flows through it. The gate can start it and \
         cannot stop it. Open SW1 to cut the current, close it again, and the lamp stays \
         dark until the next press. That is how an alarm remembers that it was set off.",
        1e-3,
        1.0,
    );
    b.part(PartKind::Battery { volts: 12.0, ohms: 0.1 }, -12, 1, 1);
    b.part(PartKind::Switch { closed: true }, -7, -6, 0);
    b.part(PartKind::PushButton { pressed: false }, -4, 2, 1);
    b.part(resistor(1000.0), 0, 4, 0);
    b.part(PartKind::unit("12V 5W"), 4, -3, 1);
    b.part(PartKind::unit("C106D"), 4, 3, 1);
    // Twelve volts through SW1 to the lamp, and to the button.
    b.wire(&[(-12, -1), (-12, -6), (-9, -6)]);
    b.wire(&[(-5, -6), (4, -6), (4, -5)]);
    b.wire(&[(-4, -6), (-4, 0)]);
    // The button, through R1, to the gate.
    b.wire(&[(-4, 4), (-2, 4)]);
    // The lamp on the anode, the cathode to ground.
    b.wire(&[(4, -1), (4, 1)]);
    b.wire(&[(-12, 3), (-12, 8), (4, 8), (4, 5)]);
    b.ground(-8, 8);
    b.probe(4, 0, 0);
    b.doc
}

fn touch() -> Doc {
    let mut b = Builder::new(
        "A touch switch",
        "SW1 and R1 stand for a finger laid across two bare pads: skin is about a million \
         ohms. Hold SW1. Eight millionths of an ampere flow through the finger into the base \
         of Q1. Q1 makes them a hundred times more and hands them to the base of Q2, which \
         does the same again: enough to light LED1 fully. Two transistors one behind the \
         other are called a Darlington pair. R3 holds the first base down, so that the little \
         that creeps across a damp board lights nothing. Make R1 ten megohms, a dry finger: \
         it still lights.",
        1e-3,
        1.0,
    );
    b.part(battery(9.0), -14, 1, 1);
    b.part(PartKind::PushButton { pressed: false }, -10, -3, 1);
    b.part(resistor(1_000_000.0), -10, 2, 1);
    b.part(PartKind::npn("2N3904"), -4, 4, 0);
    b.part(PartKind::npn("2N3904"), 2, 6, 0);
    b.part(resistor(470.0), 3, -4, 1);
    b.part(PartKind::Led { color: LedColor::Red }, 3, 0, 1);
    b.part(resistor(10_000_000.0), -7, 6, 1);
    // Nine volts along the top: the finger, and the resistor of the light.
    b.wire(&[(-14, -1), (-14, -6), (3, -6)]);
    b.wire(&[(-10, -6), (-10, -5)]);
    b.wire(&[(-10, -1), (-10, 0)]);
    // Through the finger to the first base; the first emitter to the second base.
    b.wire(&[(-10, 4), (-6, 4)]);
    b.wire(&[(-3, 6), (0, 6)]);
    // Both collectors on the cathode of the light.
    b.wire(&[(-3, 2), (3, 2)]);
    b.wire(&[(3, 2), (3, 4)]);
    b.wire(&[(-14, 3), (-14, 8), (3, 8)]);
    b.ground(-8, 8);
    b.probe(-8, 4, 0);
    b.probe(3, 3, 1);
    b.doc
}

fn water() -> Doc {
    let mut b = Builder::new(
        "A water-level alarm",
        "SW1 and R1 stand for water that has risen to two bare wires: tap water between them \
         is some ten thousand ohms. Close SW1. Half a milliampere flows through the water \
         into the base of Q1, and Q1 switches the 30 mA of the buzzer. R2 holds the base \
         down while the wires are dry, so that nothing but water sets it off. Make R1 100 kΩ, \
         rain water: the buzzer is too faint. A second transistor behind the first, as in the \
         touch switch, puts that right.",
        1e-3,
        1.0,
    );
    b.part(battery(6.0), -14, 1, 1);
    b.part(PartKind::Switch { closed: false }, -10, -3, 1);
    b.part(resistor(10_000.0), -10, 2, 1);
    b.part(resistor(100_000.0), -7, 6, 1);
    b.part(PartKind::npn("2N3904"), -4, 4, 0);
    b.part(PartKind::Buzzer { active: true, smd: false }, -3, -2, 1);
    // Six volts along the top: the first wire in the tank, and the buzzer.
    b.wire(&[(-14, -1), (-14, -6), (-3, -6), (-3, -4)]);
    b.wire(&[(-10, -6), (-10, -5)]);
    b.wire(&[(-10, -1), (-10, 0)]);
    // Through the water to the base, which R2 holds down.
    b.wire(&[(-10, 4), (-6, 4)]);
    // The buzzer on the collector.
    b.wire(&[(-3, 0), (-3, 2)]);
    b.wire(&[(-3, 6), (-3, 8)]);
    b.wire(&[(-14, 3), (-14, 8), (-3, 8)]);
    b.ground(-11, 8);
    b.probe(-8, 4, 0);
    b.probe(-3, 1, 1);
    b.doc
}

fn rundown() -> Doc {
    let mut b = Builder::new(
        "A battery that runs down",
        "BT1 is a 9 V block as it is bought: 0.62 Ah in it, and 1.7 Ω inside it while it is \
         fresh. LED1 and R1 take 23 mA at first and less as its voltage falls: it lasts a day \
         and a half. Here an hour passes in every second: watch the voltmeter. The voltage \
         falls quickly at first, then slowly for a long while, and away at the end, and the \
         light dims with it. \
         Select BT1 to see how full it is and how much stays inside it, to put another one \
         in, or to let it run down as slowly as on a bench.",
        1.0,
        1.0,
    );
    b.part(
        PartKind::Unit {
            number: "6LR61".to_owned(),
            set: vec![1.0, 3600.0],
        },
        0,
        0,
        1,
    );
    b.part(PartKind::Switch { closed: true }, 4, -4, 0);
    b.part(resistor(330.0), 10, -4, 0);
    b.part(PartKind::Led { color: LedColor::Red }, 14, 0, 1);
    b.part(PartKind::Voltmeter, -6, 0, 1);
    b.wire(&[(0, -2), (0, -4), (2, -4)]);
    b.wire(&[(6, -4), (8, -4)]);
    b.wire(&[(12, -4), (14, -4), (14, -2)]);
    b.wire(&[(14, 2), (14, 4), (0, 4), (0, 2)]);
    // The meter stands across the block itself.
    b.wire(&[(-6, -2), (-6, -4), (0, -4)]);
    b.wire(&[(-6, 2), (-6, 4), (0, 4)]);
    b.ground(7, 4);
    b.probe(0, -4, 0);
    b.doc
}

fn battery_tester() -> Doc {
    let mut b = Builder::new(
        "A battery tester",
        "BT2 is the cell that is tested. A cell near its end still shows 1.4 V on a meter \
         that takes nothing from it, so R1 takes 70 mA while it is looked at. R2 and R3 make \
         1.2 V out of the 9 V of the tester: a cell that holds more than that under load is \
         good. The comparator holds the two against each other, and LED1 is lit for a good \
         cell. Select BT2 and take its voltage down, a tenth at a time: at 1.2 V the light \
         goes out, all at once.",
        1e-3,
        1.0,
    );
    b.part(battery(9.0), -22, 1, 1);
    b.part(PartKind::Battery { volts: 1.5, ohms: 0.3 }, -18, 4, 1);
    b.part(resistor(22.0), -15, 4, 1);
    b.part(resistor(13_000.0), -8, -4, 1);
    b.part(resistor(2000.0), -11, -1, 0);
    b.part(PartKind::unit("LM393"), 0, 0, 0);
    b.part(resistor(1000.0), 6, -4, 1);
    b.part(PartKind::Led { color: LedColor::Green }, 6, 2, 1);
    // Nine volts along the top: the divider, the comparator, and the resistor of the light.
    b.wire(&[(-22, -1), (-22, -6), (6, -6)]);
    b.wire(&[(0, -6), (0, -2)]);
    // 1.2 V from between R2 and R3, to IN-.
    b.wire(&[(-9, -1), (-8, -1)]);
    b.wire(&[(-8, -2), (-8, -1), (-3, -1)]);
    b.ground(-13, -1);
    // The cell under its load, to IN+.
    b.wire(&[(-18, 2), (-15, 2)]);
    b.wire(&[(-15, 2), (-5, 2), (-5, 1), (-3, 1)]);
    b.wire(&[(-18, 6), (-18, 8)]);
    b.wire(&[(-15, 6), (-15, 8)]);
    // The output lets go for a good cell, and R4 lights the LED.
    b.wire(&[(3, 0), (6, 0)]);
    b.wire(&[(6, -2), (6, 0)]);
    b.wire(&[(6, 4), (6, 8)]);
    b.wire(&[(0, 2), (0, 8)]);
    b.wire(&[(-22, 3), (-22, 8), (6, 8)]);
    b.ground(-10, 8);
    b.probe(-10, 2, 0);
    b.probe(4, 0, 1);
    b.doc
}

fn continuity() -> Doc {
    let mut b = Builder::new(
        "A continuity tester",
        "R5 stands for what is between the two probes: a wire, a solder joint, a track. R1 \
         sends at most 6 mA through it, too little to harm any part. The voltage across it \
         is held against a twenty-first of the supply, from R2 and R3: that is what 50 Ω \
         between the probes would give. Under 50 Ω the comparator lets its output go, Q1 \
         switches on and the buzzer sounds. Make R5 47 Ω, then 100 Ω, then 1 MΩ, which is \
         air: it sounds for the first alone.",
        1e-3,
        1.0,
    );
    b.part(battery(6.0), -20, 1, 1);
    b.part(resistor(1000.0), -6, -4, 1);
    b.part(resistor(20_000.0), -14, -3, 1);
    b.part(resistor(1000.0), -14, 3, 1);
    b.part(PartKind::unit("LM393"), 0, 0, 0);
    b.part(resistor(4700.0), 5, -4, 1);
    b.part(PartKind::npn("2N3904"), 9, 0, 0);
    b.part(PartKind::Buzzer { active: true, smd: false }, 10, -4, 1);
    b.part(resistor(2.0), -9, -1, 0);
    // Six volts along the top.
    b.wire(&[(-20, -1), (-20, -6), (10, -6)]);
    b.wire(&[(-14, -6), (-14, -5)]);
    b.wire(&[(0, -6), (0, -2)]);
    // Between R1 and what is tested: the voltage that is judged, to IN-.
    b.wire(&[(-6, -2), (-6, -1), (-3, -1)]);
    b.wire(&[(-7, -1), (-6, -1)]);
    b.ground(-11, -1);
    // A twenty-first of the supply, to IN+.
    b.wire(&[(-14, -1), (-14, 1)]);
    b.wire(&[(-14, 1), (-3, 1)]);
    b.wire(&[(-14, 5), (-14, 8)]);
    // The output, pulled up by R4, is the base of Q1; the buzzer is on its collector.
    b.wire(&[(3, 0), (7, 0)]);
    b.wire(&[(5, -2), (5, 0)]);
    b.wire(&[(10, 2), (10, 8)]);
    b.wire(&[(0, 2), (0, 8)]);
    b.wire(&[(-20, 3), (-20, 8), (10, 8)]);
    b.ground(-17, 8);
    b.probe(-5, -1, 0);
    b.probe(4, 0, 1);
    b.doc
}

fn fan() -> Doc {
    let mut b = Builder::new(
        "A fan that follows the heat",
        "TH1 and R1 divide the supply by how warm it is: the warmer, the higher the voltage \
         on IN+. RV1 sets the voltage on IN- to hold it against. Cooler than the knob says, \
         the comparator pulls the gate of Q1 down and the fan stands still. Warmer, it lets \
         go, R2 lifts the gate, and Q1 switches the motor on. Select TH1 and warm it past \
         35 °C. Then turn RV1: it is the knob for how warm is too warm. D1 is the way round \
         for the current of the winding when Q1 opens.",
        1e-3,
        1.0,
    );
    b.part(PartKind::Battery { volts: 3.0, ohms: 0.2 }, -20, 1, 1);
    b.part(
        PartKind::Sensor {
            sense: Sense::Heat,
            level: 25.0,
        },
        -15,
        -3,
        1,
    );
    b.part(resistor(3300.0), -15, 4, 1);
    b.part(
        PartKind::Potentiometer {
            ohms: 10_000.0,
            wiper: 0.66,
        },
        -8,
        -3,
        1,
    );
    b.part(PartKind::unit("LM393"), 0, 0, 0);
    b.part(resistor(10_000.0), 5, -4, 1);
    b.part(PartKind::nmos("IRLZ44N"), 9, 0, 0);
    b.part(PartKind::unit("130"), 10, -4, 1);
    b.part(PartKind::diode("1N5819"), 13, -4, 3);
    // Three volts along the top: the sensor, the knob, the comparator, R2, the motor.
    b.wire(&[(-20, -1), (-20, -6), (13, -6)]);
    b.wire(&[(-15, -6), (-15, -5)]);
    b.wire(&[(-8, -6), (-8, -5)]);
    b.wire(&[(0, -6), (0, -2)]);
    // What the sensor says, to IN+. What the knob says, to IN-.
    b.wire(&[(-15, -1), (-15, 2)]);
    b.wire(&[(-15, 1), (-3, 1)]);
    b.wire(&[(-15, 6), (-15, 8)]);
    b.ground(-8, -1);
    b.wire(&[(-6, -3), (-4, -3), (-4, -1), (-3, -1)]);
    // The output, pulled up by R2, is the gate. The motor and its diode on the drain.
    b.wire(&[(3, 0), (7, 0)]);
    b.wire(&[(5, -2), (5, 0)]);
    b.wire(&[(10, -2), (13, -2)]);
    b.wire(&[(10, 2), (10, 8)]);
    b.wire(&[(0, 2), (0, 8)]);
    b.wire(&[(-20, 3), (-20, 8), (10, 8)]);
    b.ground(-18, 8);
    b.probe(-10, 1, 0);
    b.probe(6, 0, 1);
    b.doc
}

fn servo_tester() -> Doc {
    let mut b = Builder::new(
        "A servo tester",
        "A servo is told its angle by pulses: about fifty a second, each between half a \
         millisecond and two and a half. This 555 makes them with no board and no program. C1 \
         fills through RV1, R1 and D1, and that is the pulse; it empties through R2 alone, \
         and that is the pause, 19 ms. Turn RV1: the pulse grows from 0.6 to 2.4 ms, and the \
         horn of SV1 follows from one end to the other. The servo has cells of its own, BT2, \
         and shares only the ground.",
        5e-3,
        1.0,
    );
    b.part(battery(6.0), -18, 1, 1);
    b.part(
        PartKind::Potentiometer {
            ohms: 22_000.0,
            wiper: 0.5,
        },
        -12,
        -5,
        1,
    );
    b.part(resistor(6800.0), -8, -5, 0);
    b.part(resistor(270_000.0), -6, 0, 1);
    b.part(PartKind::diode("1N4148"), -8, 0, 1);
    b.part(ceramic(100e-9), -8, 5, 1);
    b.part(PartKind::unit("NE555"), 0, 0, 0);
    b.part(ceramic(10e-9), 1, 7, 1);
    b.part(PartKind::unit("SG90"), 14, 0, 0);
    b.part(PartKind::Battery { volts: 6.0, ohms: 0.3 }, 8, 6, 1);
    // The supply along the top: the 555, its reset, and the head of the knob.
    b.wire(&[(-18, -1), (-18, -8), (1, -8), (1, -5)]);
    b.wire(&[(-1, -8), (-1, -5)]);
    b.wire(&[(-12, -8), (-12, -7)]);
    // The knob as a resistor that changes: its foot is joined to its wiper.
    b.wire(&[(-12, -3), (-10, -3), (-10, -5)]);
    // Through R1 to the discharge leg, where D1 and R2 begin.
    b.wire(&[(-6, -5), (-6, -2)]);
    b.wire(&[(-8, -2), (-4, -2)]);
    // Below D1 and R2: trigger and threshold, and C1.
    b.wire(&[(-8, 2), (-4, 2)]);
    b.wire(&[(-4, 0), (-5, 0), (-5, 2)]);
    b.wire(&[(-8, 2), (-8, 3)]);
    // The pulses, to the signal wire of the servo. Its own cells feed it.
    b.wire(&[(4, 0), (6, 0), (6, -1), (11, -1)]);
    b.wire(&[(11, 0), (8, 0), (8, 4)]);
    // Ground along the bottom, shared by both.
    b.wire(&[(-18, 3), (-18, 10), (11, 10)]);
    b.wire(&[(-8, 7), (-8, 10)]);
    b.wire(&[(-1, 5), (-1, 10)]);
    b.wire(&[(1, 9), (1, 10)]);
    b.wire(&[(8, 8), (8, 10)]);
    b.wire(&[(11, 1), (11, 10)]);
    b.ground(-14, 10);
    b.probe(5, 0, 0);
    b.probe(-7, 2, 1);
    b.doc
}

fn tone_decoder() -> Doc {
    let mut b = Builder::new(
        "A tone decoder",
        "VG1 is a tone that arrives on a wire. L1 and C1 ring at one frequency, 1073 Hz, and \
         only a tone near it builds up a voltage across them: any other is passed to ground \
         by the coil or by the capacitor. D1 and C2 turn the height of that voltage into a \
         steady one, and the comparator lights LED1 when it is above 0.75 V. Select VG1 and \
         take its frequency away from 1070 Hz, up or down: a few hundred hertz off, and the \
         light goes out. This is how a receiver knows its own tone among many.",
        1e-3,
        1.0,
    );
    b.part(battery(9.0), -26, 1, 1);
    b.part(
        PartKind::FunctionGen {
            shape: WaveShape::Sine,
            amplitude: 5.0,
            offset: 0.0,
            freq: 1070.0,
            duty: 0.5,
            ohms: 50.0,
            tone: 1000.0,
            depth: 0.6,
        },
        -22,
        3,
        1,
    );
    b.part(resistor(10_000.0), -18, 1, 0);
    b.part(
        PartKind::Inductor {
            henries: 0.1,
            ohms: 60.0,
            make: crate::doc::CoilKind::Drum,
        },
        -14,
        4,
        1,
    );
    b.part(ceramic(220e-9), -11, 4, 1);
    b.part(PartKind::diode("1N4148"), -8, 1, 0);
    b.part(ceramic(100e-9), -6, 4, 1);
    b.part(resistor(100_000.0), -4, 4, 1);
    b.part(resistor(110_000.0), -8, -4, 1);
    b.part(resistor(10_000.0), -12, -2, 0);
    b.part(PartKind::unit("LM393"), 0, 0, 0);
    b.part(resistor(1000.0), 6, -4, 1);
    b.part(PartKind::Led { color: LedColor::Green }, 6, 2, 1);
    // Nine volts along the top: the divider, the comparator, and the resistor of the light.
    b.wire(&[(-26, -1), (-26, -6), (6, -6)]);
    b.wire(&[(0, -6), (0, -2)]);
    // The tone, through R1, to the coil and the capacitor that ring.
    b.wire(&[(-22, 1), (-20, 1)]);
    b.wire(&[(-16, 1), (-10, 1)]);
    b.wire(&[(-14, 1), (-14, 2)]);
    b.wire(&[(-11, 1), (-11, 2)]);
    // Through D1 to C2 and R2, and to IN+.
    b.wire(&[(-6, 1), (-3, 1)]);
    b.wire(&[(-6, 1), (-6, 2)]);
    b.wire(&[(-4, 1), (-4, 2)]);
    // 0.75 V from between R3 and R4, to IN-.
    b.wire(&[(-10, -2), (-8, -2)]);
    b.wire(&[(-8, -2), (-8, -1), (-3, -1)]);
    b.ground(-14, -2);
    // The output lets go when the tone is there, and R5 lights the LED.
    b.wire(&[(3, 0), (6, 0)]);
    b.wire(&[(6, -2), (6, 0)]);
    b.wire(&[(6, 4), (6, 8)]);
    b.wire(&[(0, 2), (0, 8)]);
    // Ground along the bottom.
    b.wire(&[(-26, 3), (-26, 8), (6, 8)]);
    b.wire(&[(-22, 5), (-22, 8)]);
    b.wire(&[(-14, 6), (-14, 8)]);
    b.wire(&[(-11, 6), (-11, 8)]);
    b.wire(&[(-6, 6), (-6, 8)]);
    b.wire(&[(-4, 6), (-4, 8)]);
    b.ground(-18, 8);
    b.probe(-13, 1, 0);
    b.probe(-5, 1, 1);
    b.doc
}

fn clap() -> Doc {
    let mut b = Builder::new(
        "A clap switch",
        "MK1 is a microphone. R2 holds Q1 fully on, so its collector is near nothing and \
         the thyristor Q2 sleeps. Select MK1 and press Clap. For a moment the sound takes \
         more out of the base of Q1 than R2 puts in: Q1 lets go, its collector jumps up, \
         and a quarter of a milliampere through R4 fires Q2. LED1 lights and stays lit, \
         long after the clap is over: a thyristor remembers. Open SW1 to put it out, and \
         close it again. Now set the sound at MK1 to 70 dB, somebody talking: nothing \
         happens. Talking is a hundred times weaker than a clap.",
        1e-3,
        1.0,
    );
    b.part(battery(9.0), -22, 1, 1);
    b.part(resistor(10_000.0), -18, -6, 1);
    b.part(PartKind::unit("CMA-4544PF-W"), -18, 1, 1);
    b.part(ceramic(100e-9), -14, -1, 0);
    b.part(resistor(1_000_000.0), -12, -5, 1);
    b.part(PartKind::npn("2N3904"), -8, -1, 0);
    b.part(resistor(22_000.0), -7, -6, 1);
    b.part(resistor(10_000.0), -3, -3, 0);
    b.part(resistor(47_000.0), -1, 7, 1);
    b.part(PartKind::Switch { closed: true }, 2, -8, 0);
    b.part(resistor(330.0), 4, -5, 1);
    b.part(PartKind::Led { color: LedColor::Red }, 4, -1, 1);
    b.part(PartKind::unit("C106D"), 4, 3, 1);
    // Nine volts along the top: to R1, R2, R3 and the switch.
    b.wire(&[(-22, -1), (-22, -8), (-18, -8)]);
    b.wire(&[(-18, -8), (-12, -8)]);
    b.wire(&[(-12, -8), (-12, -7)]);
    b.wire(&[(-12, -8), (-7, -8)]);
    b.wire(&[(-7, -8), (0, -8)]);
    // R1 feeds the microphone; C1 takes what it hears to the base.
    b.wire(&[(-18, -4), (-18, -1)]);
    b.wire(&[(-18, -1), (-16, -1)]);
    b.wire(&[(-12, -1), (-10, -1)]);
    b.wire(&[(-12, -3), (-12, -1)]);
    // The collector under R3, and through R4 to the gate, which R5 holds down.
    b.wire(&[(-7, -4), (-7, -3)]);
    b.wire(&[(-7, -3), (-5, -3)]);
    b.wire(&[(-1, -3), (-1, 4), (2, 4)]);
    b.wire(&[(-1, 4), (-1, 5)]);
    // Through SW1, R6 and the LED to the thyristor.
    b.wire(&[(4, -8), (4, -7)]);
    // Ground along the bottom.
    b.wire(&[(-22, 3), (-22, 10), (-18, 10)]);
    b.wire(&[(-18, 3), (-18, 10)]);
    b.wire(&[(-18, 10), (-7, 10)]);
    b.wire(&[(-7, 1), (-7, 10)]);
    b.wire(&[(-7, 10), (-1, 10)]);
    b.wire(&[(-1, 9), (-1, 10)]);
    b.wire(&[(-1, 10), (4, 10)]);
    b.wire(&[(4, 5), (4, 10)]);
    b.ground(-12, 10);
    b.probe(-17, -1, 0);
    b.probe(-6, -3, 1);
    b.doc
}

fn intercom() -> Doc {
    let mut b = Builder::new(
        "An intercom",
        "MK1 is a microphone and BZ1 a small speaker in another room. Select MK1 and set \
         the sound at it to 65 dB, somebody talking: BZ1 sounds. What the microphone gives \
         is half a millivolt, and U1 makes it 821 times as much, which is 1 + R3 / R2: a \
         third of a volt at the speaker. Make the sound 80 dB, a raised voice: U1 gives \
         all the current it has, and the speaker gets no louder. R5 and C2 keep what feeds \
         the microphone quiet. Make C2 1 pF: now each push at the speaker pulls at the \
         battery, the microphone hears that, and the voice is seven times weaker.",
        1e-3,
        1.0,
    );
    b.part(battery(4.5), -28, -3, 1);
    b.part(battery(4.5), -28, 5, 1);
    b.part(resistor(4700.0), -20, -4, 0);
    b.part(resistor(1000.0), -9, -1, 0);
    b.part(resistor(820_000.0), 0, -5, 0);
    b.part(resistor(100_000.0), -10, 3, 1);
    b.part(resistor(1000.0), -24, -6, 1);
    b.part(PartKind::unit("CMA-4544PF-W"), -18, 1, 1);
    b.part(ceramic(100e-9), -15, -1, 0);
    b.part(electrolytic(100e-6), -24, -2, 1);
    b.part(PartKind::OpAmp { model: OpAmpType::Ne5532 }, -3, 0, 0);
    b.part(PartKind::Buzzer { active: false, smd: false }, 6, 2, 1);
    // Two batteries with ground between them: 4.5 V above it and 4.5 V below.
    b.wire(&[(-28, -1), (-28, 1)]);
    b.wire(&[(-28, 1), (-28, 3)]);
    b.ground(-28, 1);
    b.wire(&[(-28, -5), (-28, -8), (-24, -8)]);
    b.wire(&[(-24, -8), (-3, -8)]);
    b.wire(&[(-28, 7), (-28, 10), (-3, 10)]);
    // What feeds the microphone is made quiet first: R5 and C2, then R1.
    b.ground(-24, 0);
    b.wire(&[(-24, -4), (-22, -4)]);
    b.wire(&[(-18, -4), (-18, -1)]);
    b.ground(-18, 3);
    // C1 takes what it hears to IN+, which R4 holds at ground.
    b.wire(&[(-18, -1), (-17, -1)]);
    b.wire(&[(-13, -1), (-13, 1), (-10, 1)]);
    b.wire(&[(-10, 1), (-6, 1)]);
    b.ground(-10, 5);
    // R2 from IN- to ground, and R3 from the output back to IN-: they set the gain.
    b.ground(-11, -1);
    b.wire(&[(-7, -1), (-6, -1)]);
    b.wire(&[(-7, -1), (-7, -5), (-2, -5)]);
    b.wire(&[(2, -5), (2, 0)]);
    b.wire(&[(0, 0), (2, 0)]);
    // The amplifier on its two supplies.
    b.wire(&[(-3, -2), (-3, -8)]);
    b.wire(&[(-3, 2), (-3, 10)]);
    // The speaker, between the output and ground.
    b.wire(&[(2, 0), (6, 0)]);
    b.ground(6, 4);
    b.probe(-8, 1, 0);
    b.probe(4, 0, 1);
    b.doc
}

fn dimmer() -> Doc {
    let mut b = Builder::new(
        "A lamp dimmer",
        "Q1 is off at the start of every half wave of the mains. R1 and RV1 fill C1; when C1 \
         reaches the 32 V of the DIAC D1, it is dumped into the gate, Q1 switches on, and the \
         lamp gets the rest of that half wave. Q1 lets go by itself when the current next \
         passes through nothing. Turn RV1: the more resistance, the later it fires, and the \
         dimmer the lamp. Probe 1 shows the voltage across Q1: the part of each wave the lamp \
         does not get.",
        5e-3,
        1.0,
    );
    b.part(mains(), -14, 0, 1);
    b.part(PartKind::unit("220V 40W"), -8, -6, 0);
    b.part(PartKind::unit("BT136-600E"), 4, -2, 1);
    b.part(resistor(4700.0), -3, -3, 1);
    b.part(
        PartKind::Potentiometer {
            ohms: 250_000.0,
            wiper: 0.5,
        },
        -3,
        1,
        1,
    );
    b.part(
        PartKind::Capacitor {
            farads: 100e-9,
            polarized: false,
            volts: 400.0,
            make: crate::doc::CapKind::FilmPolyester,
        },
        -1,
        5,
        1,
    );
    b.part(PartKind::unit("DB3"), 1, 3, 0);
    // The mains through the lamp to the TRIAC, and back along the bottom.
    b.wire(&[(-14, -2), (-14, -6), (-10, -6)]);
    b.wire(&[(-6, -6), (4, -6), (4, -4)]);
    b.wire(&[(4, 0), (4, 8), (-14, 8), (-14, 2)]);
    // The resistor and the knob fill the capacitor.
    b.wire(&[(-3, -6), (-3, -5)]);
    b.wire(&[(-3, 3), (-1, 3)]);
    b.wire(&[(-1, 1), (-1, 3)]);
    b.wire(&[(-1, 7), (-1, 8)]);
    // The DIAC from the capacitor to the gate.
    b.wire(&[(3, 3), (3, 1), (2, 1), (2, -1)]);
    b.ground(-6, 8);
    b.probe(2, -6, 0);
    b.probe(-2, 3, 1);
    b.doc
}

fn motor() -> Doc {
    let mut b = Builder::new(
        "A motor and its speed",
        "VG1 switches Q1 on and off five hundred times a second, about as often as a pin of \
         an Arduino does when it is given analogWrite, and Q1 switches M1, which takes far \
         more than a pin of a board gives. Select VG1 and change its duty: the wider the \
         pulses, the faster the wheel turns, for the motor goes by what the voltage is on \
         average. D1 is the way round for the current of the winding each time Q1 cuts it: \
         delete D1, and probe 1 shows what the winding does then. Select M1 and put a load \
         on its shaft, or hold it still: it slows down, and takes more.",
        1e-3,
        1.0,
    );
    // The motor stands to the left of the transistor, which is tall: on the board, seen
    // from the front, it is then in sight.
    b.part(battery(6.0), -17, 1, 1);
    b.part(PartKind::unit("TT 1:48"), -5, -2, 1);
    b.part(PartKind::diode("1N5819"), -1, -2, 3);
    b.part(PartKind::nmos("IRLZ44N"), 1, 4, 0);
    b.part(
        PartKind::FunctionGen {
            shape: WaveShape::Square,
            amplitude: 2.5,
            offset: 2.5,
            freq: 500.0,
            duty: 0.6,
            ohms: 50.0,
            tone: 1000.0,
            depth: 0.6,
        },
        -8,
        6,
        1,
    );
    b.part(resistor(100.0), -4, 4, 0);
    b.part(resistor(10_000.0), -1, 6, 1);
    // Six volts along the top: the motor, and the bar of the diode.
    b.wire(&[(-17, -1), (-17, -6), (-5, -6), (-5, -4)]);
    b.wire(&[(-5, -6), (-1, -6), (-1, -4)]);
    // The other end of the motor: the diode, and the drain.
    b.wire(&[(-5, 0), (-1, 0)]);
    b.wire(&[(-1, 0), (2, 0), (2, 2)]);
    // The pulses, through R1, to the gate; R2 holds the gate down when nothing drives it.
    b.wire(&[(-8, 4), (-6, 4)]);
    b.wire(&[(-2, 4), (-1, 4)]);
    // Ground along the bottom.
    b.wire(&[(-17, 3), (-17, 8), (2, 8), (2, 6)]);
    b.ground(-13, 8);
    b.probe(-3, 0, 0);
    b.probe(-7, 4, 1);
    b.doc
}

fn bridge() -> Doc {
    let mut b = Builder::new(
        "A bridge, by hand",
        "U1 has four switches for each motor, and SW1 and SW2 say which of them are closed. \
         Close SW1: OUT1 goes to the supply and OUT2 to ground, and the motor turns. Open it \
         and close SW2, and it turns back. Close both, and the two ends of the motor are \
         joined, which brakes it: it stands much sooner than when both are opened. The \
         probes show what the motor gets of the 7.4 V of BT1: the transistors of an L298N \
         keep about 2 V of them. R1 and R2 hold the inputs low while the switches are open.",
        2e-3,
        1.0,
    );
    b.part(PartKind::unit("L298N module"), 4, 0, 0);
    // The supply of the motor, into 12V; the 5 V the board makes of it feeds the switches.
    b.part(supply_of("Two Li-ion cells"), -2, -7, 2);
    b.wire(&[(2, -5), (2, -7), (0, -7)]);
    b.ground(-4, -7);
    b.wire(&[(6, -5), (6, -11), (-12, -11), (-12, 4)]);
    b.part(PartKind::Switch { closed: true }, -10, -2, 0);
    b.part(PartKind::Switch { closed: false }, -10, 4, 0);
    // IN1 and IN2, each with the resistor that holds it down.
    b.wire(&[(-8, -2), (-1, -2)]);
    b.wire(&[(-8, 4), (-4, 4), (-4, -1), (-1, -1)]);
    b.part(resistor(10_000.0), -6, 0, 1);
    b.ground(-6, 2);
    b.part(resistor(10_000.0), -6, 6, 1);
    b.ground(-6, 8);
    b.ground(4, 5);
    // The motor, between the two ends of the first bridge.
    b.part(PartKind::unit("TT 1:48"), 12, -2, 1);
    b.wire(&[(9, -3), (10, -3), (10, -4), (12, -4)]);
    b.wire(&[(9, -1), (10, -1), (10, 0), (12, 0)]);
    b.probe(10, -3, 0);
    b.probe(10, -1, 1);
    b.doc
}

fn robot() -> Doc {
    let mut b = Builder::new(
        "Two motors and a board",
        "The board only says which way and how fast: three of its pins for each motor. IN1 \
         and IN2 choose the way, and analogWrite on ENA sets the speed by switching the \
         bridge on for a share of the time. The current of the motors comes from BT1 through \
         U1, and never through the board. The program drives forwards, turns on the spot and \
         drives backwards; the serial monitor says which. Their grounds are joined: a pin \
         that says high says it against its own ground. Select a motor and put a load on its \
         shaft, and watch what the L298N then takes. Two bridges switched five hundred times \
         a second are much to work out: on a small computer the clock at the top may go a \
         little slower than a watch while the pulses run.",
        2e-3,
        1.0,
    );
    b.part(board("motors"), 0, 0, 0);
    b.part(PartKind::unit("L298N module"), 14, 1, 0);
    // Three pins for each motor, straight across.
    for y in [-2, -1, 0, 2, 3, 4] {
        b.wire(&[(5, y), (9, y)]);
    }
    b.part(PartKind::unit("TT 1:48"), 24, -2, 0);
    b.part(PartKind::unit("TT 1:48"), 24, 4, 0);
    b.wire(&[(19, -2), (22, -2)]);
    b.wire(&[(19, 0), (27, 0), (27, -2), (26, -2)]);
    b.wire(&[(19, 4), (22, 4)]);
    b.wire(&[(19, 2), (27, 2), (27, 4), (26, 4)]);
    // The supply of the motors, to the right of them: round over the top to 12V, and
    // along the bottom to the two grounds.
    b.part(supply_of("Two Li-ion cells"), 31, 1, 1);
    b.wire(&[(31, -1), (31, -6), (12, -6), (12, -4)]);
    b.wire(&[(31, 3), (31, 8), (14, 8), (14, 6)]);
    b.wire(&[(14, 8), (0, 8)]);
    b.ground(20, 8);
    b.probe(7, -2, 0);
    b.probe(20, -2, 1);
    b.doc
}

fn servo() -> Doc {
    let mut b = Builder::new(
        "A knob and a servo",
        "Roll the mouse wheel over RV1, and the horn of SV1 follows. A0 measures the knob, \
         and the program sends pin 9 high for a moment, fifty times a second: 544 µs for 0°, \
         2400 µs for 180°. The scope shows those pulses, and the width of each is the angle. \
         The servo has a supply of its own, the four cells of BT1: it takes 0.65 A for the \
         first moment of every move, which is more than the 5 V pin of a board should be \
         asked for. Select SV1 and hold its horn, and see what it takes then.",
        2e-3,
        1.0,
    );
    b.part(board("servo-knob"), 0, 0, 0);
    b.flipped(
        PartKind::Potentiometer {
            ohms: 10_000.0,
            wiper: 0.5,
        },
        -9,
        5,
        1,
    );
    b.wire(&[(-5, 5), (-7, 5)]);
    supply_over_the_top(&mut b, -9, 3);
    b.ground(-9, 7);
    // The signal, straight across from pin 9; the servo's own supply under it.
    b.part(PartKind::unit("SG90"), 13, -1, 0);
    b.wire(&[(5, -2), (10, -2)]);
    b.part(supply_of("Four AA cells"), 8, 6, 1);
    b.wire(&[(10, -1), (8, -1), (8, 4)]);
    b.wire(&[(10, 0), (10, 2), (14, 2), (14, 10), (8, 10), (8, 8)]);
    b.wire(&[(8, 10), (0, 10), (0, 8)]);
    b.ground(4, 10);
    b.probe(7, -2, 0);
    b.probe(-6, 5, 1);
    b.doc
}

fn relay_board() -> Doc {
    let mut b = Builder::new(
        "A board and a relay",
        "Click SW1. The program switches pin 13 over at every press, and pin 13 is all the \
         relay module K1 needs: a few milliamperes into S. On the module a transistor gives \
         the coil its 70 mA from the 5 V pin, a diode takes the kick of the coil, and a light \
         shows that it is on. The lamp has a battery of its own and shares no wire with the \
         board: the relay is what joins COM to NO. Select K1 to read what it takes, and put \
         a probe on S. Swap it for the other kind under \"Which one\", and the same program \
         switches the lamp the other way round.",
        0.2,
        1.0,
    );
    b.part(board("button"), 0, 0, 0);
    b.part(PartKind::PushButton { pressed: false }, 9, 5, 0);
    b.wire(&[(5, 5), (7, 5)]);
    b.wire(&[(11, 5), (13, 5), (13, 7)]);
    b.ground(13, 7);
    b.ground(0, 8);
    // The module above the button: S from pin 13, its plus from the 5 V pin over the
    // top, and its minus to a ground of its own below it.
    b.part(PartKind::unit("KY-019"), 14, -6, 0);
    b.wire(&[(5, -6), (7, -6), (7, -7), (10, -7)]);
    b.wire(&[(2, -10), (2, -12), (9, -12), (9, -6), (10, -6)]);
    b.wire(&[(10, -5), (10, -3)]);
    b.ground(10, -3);
    // What it switches, to the right of it, in a loop of its own.
    b.part(PartKind::unit("6V 0.3A"), 22, -9, 0);
    b.part(supply_of("Four AA cells"), 26, -5, 1);
    b.wire(&[(18, -7), (19, -7), (19, -9), (20, -9)]);
    b.wire(&[(24, -9), (26, -9), (26, -7)]);
    b.wire(&[(26, -3), (26, -1), (19, -1), (19, -6), (18, -6)]);
    b.probe(8, -7, 0);
    b.probe(19, -8, 1);
    b.doc
}

fn fet_board() -> Doc {
    let mut b = Builder::new(
        "A MOSFET and a lamp",
        "Roll the mouse wheel over RV1. A0 measures the knob, and pin 9 goes high for that \
         share of the time, 490 times a second. The pin only tells: the current of the lamp, \
         from the 12 V of BT1, goes through the MOSFET on Q1 to ground and never through the \
         board. The lamp is as bright as the share. Select Q1 and read what it keeps: an \
         IRF520 is made for 10 V at its gate, and with the 5 V of a pin it is a resistor of \
         about an ohm. Change LA1 for the brake lamp of a car under \"Which one\", and it \
         says that it is half open; then change Q1 for the D4184.",
        1e-3,
        1.0,
    );
    b.part(board("fade"), 0, 0, 0);
    b.flipped(
        PartKind::Potentiometer {
            ohms: 10_000.0,
            wiper: 0.6,
        },
        -9,
        5,
        1,
    );
    b.wire(&[(-5, 5), (-7, 5)]);
    supply_over_the_top(&mut b, -9, 3);
    b.ground(-9, 7);
    b.ground(0, 8);
    // The module: its input straight across from pin 9, and its ground beside it.
    b.part(PartKind::unit("IRF520 module"), 13, -1, 0);
    b.wire(&[(5, -2), (9, -2)]);
    b.wire(&[(9, 0), (9, 2)]);
    b.ground(9, 2);
    // The lamp between the two screws on the right, and the supply of the lamp round
    // the outside: its plus to the top of the module, its minus to the bottom.
    b.part(PartKind::unit("12V 5W"), 20, -1, 1);
    b.wire(&[(17, -2), (18, -2), (18, -3), (20, -3)]);
    b.wire(&[(17, 0), (18, 0), (18, 1), (20, 1)]);
    b.part(supply_of("12 V adapter"), 25, -1, 1);
    b.wire(&[(25, -3), (25, -6), (13, -6), (13, -4)]);
    b.wire(&[(25, 1), (25, 5), (13, 5), (13, 2)]);
    b.ground(19, 5);
    b.probe(7, -2, 0);
    b.probe(18, 0, 1);
    b.doc
}

fn stepper() -> Doc {
    let mut b = Builder::new(
        "A stepper, step by step",
        "M1 does not run: it steps. The program switches its four coils in turn through the \
         switches of U1, two neighbours at a time, and every change moves the shaft by a \
         2038th of a turn. So the program knows where the shaft is by counting: one turn, a \
         rest with all coils off, and the turn back. The lights of U1 show the coils going \
         round. Select M1 to read its pace and its turns, put a load on its shaft, or hold \
         it. Open the sketch and ask for 25 turns a minute in setSpeed: it stands still and \
         buzzes, because it cannot follow.",
        2e-3,
        1.0,
    );
    b.part(board("stepper"), 0, 0, 0);
    b.ground(0, 8);
    // The board of the motor, upside down so that IN1 to IN4 face pins 8 to 11, and
    // the motor beside it the same way up, wire for wire.
    b.flipped(PartKind::unit("ULN2003 board"), 13, -3, 2);
    for y in [-1, -2, -3, -4] {
        b.wire(&[(5, y), (9, y)]);
    }
    b.flipped(PartKind::unit("28BYJ-48"), 23, -3, 2);
    for y in [-1, -2, -3, -4, -5] {
        b.wire(&[(17, y), (20, y)]);
    }
    // The supply of the motor: its plus to the foot of the board, its minus to its head
    // and to the ground of everything.
    b.part(supply_of("USB port, 5 V"), 30, 0, 3);
    b.wire(&[(13, 1), (13, 4), (30, 4), (30, 2)]);
    b.wire(&[(13, -7), (13, -9), (30, -9), (30, -2)]);
    b.ground(34, -9);
    b.wire(&[(30, -9), (34, -9)]);
    b.probe(7, -1, 0);
    b.probe(18, -1, 1);
    b.doc
}

fn led() -> Doc {
    let mut b = Builder::new(
        "LED with a series resistor",
        "Click the switch to open and close the circuit. The resistor sets the LED current: \
         (9 V - 1.9 V) / 470 Ω is about 15 mA. Select R1 and make it 47 Ω to see why the \
         resistor is there, then look at the 3D and thermal views.",
        1e-3,
        1.0,
    );
    b.part(battery(9.0), 0, 0, 1);
    b.part(PartKind::Switch { closed: true }, 4, -4, 0);
    b.part(resistor(470.0), 10, -4, 0);
    b.part(
        PartKind::Led {
            color: LedColor::Red,
        },
        14,
        0,
        1,
    );
    b.wire(&[(0, -2), (0, -4), (2, -4)]);
    b.wire(&[(6, -4), (8, -4)]);
    b.wire(&[(12, -4), (14, -4), (14, -2)]);
    b.wire(&[(14, 2), (14, 4), (0, 4), (0, 2)]);
    b.ground(7, 4);
    b.probe(13, -4, 0);
    b.doc
}

fn night_light() -> Doc {
    let mut b = Builder::new(
        "Night light",
        "A light sensor module. R1 pulls the base of Q1 up; LDR1 pulls it down. In the light \
         the sensor is a few hundred ohms and wins: the base stays near 0 V and the LED is \
         off. In the dark it is hundreds of kilohms, the base reaches 0.7 V and the LED comes \
         on. Select LDR1 and move its light, or point at it and roll the mouse wheel. R1 \
         decides how dark is dark.",
        1e-3,
        1.0,
    );
    b.part(battery(9.0), -12, 0, 1);
    b.part(resistor(33_000.0), -6, -3, 1);
    b.part(
        PartKind::Sensor {
            sense: Sense::Light,
            level: 300.0,
        },
        -6,
        3,
        1,
    );
    b.part(PartKind::npn("2N3904"), 0, 0, 0);
    b.part(resistor(470.0), 1, -8, 1);
    b.part(
        PartKind::Led {
            color: LedColor::White,
        },
        1,
        -4,
        1,
    );
    // The supply, along the top.
    b.wire(&[(-12, -2), (-12, -10), (-6, -10)]);
    b.wire(&[(-6, -10), (1, -10)]);
    b.wire(&[(-6, -10), (-6, -5)]);
    // Where the two meet, and across to the base.
    b.wire(&[(-6, -1), (-6, 0)]);
    b.wire(&[(-6, 0), (-6, 1)]);
    b.wire(&[(-6, 0), (-2, 0)]);
    // Ground, along the bottom.
    b.wire(&[(-12, 2), (-12, 8), (-6, 8)]);
    b.wire(&[(-6, 8), (1, 8)]);
    b.wire(&[(-6, 5), (-6, 8)]);
    b.wire(&[(1, 2), (1, 8)]);
    b.ground(-9, 8);
    b.probe(-4, 0, 0);
    b.doc
}

fn thermometer() -> Doc {
    let mut b = Builder::new(
        "Thermometer",
        "A thermistor and a fixed resistor make a divider, so the voltage between them follows \
         the temperature. At 25 °C both are 10 kΩ and the meter reads half the supply. Select \
         TH1 and warm it: its resistance falls, and so does the voltage. This is how a \
         microcontroller reads a temperature.",
        1e-3,
        1.0,
    );
    b.part(battery(5.0), -8, 0, 1);
    b.part(resistor(10_000.0), -2, -3, 1);
    b.part(
        PartKind::Sensor {
            sense: Sense::Heat,
            level: 25.0,
        },
        -2,
        3,
        1,
    );
    b.part(PartKind::Voltmeter, 4, 3, 1);
    b.wire(&[(-8, -2), (-8, -7), (-2, -7), (-2, -5)]);
    b.wire(&[(-2, -1), (-2, 0)]);
    b.wire(&[(-2, 0), (-2, 1)]);
    b.wire(&[(-2, 0), (4, 0), (4, 1)]);
    b.wire(&[(-8, 2), (-8, 7), (-2, 7)]);
    b.wire(&[(-2, 7), (-2, 5)]);
    b.wire(&[(-2, 7), (4, 7), (4, 5)]);
    b.ground(-5, 7);
    b.probe(1, 0, 0);
    b.doc
}

/// A light on a pin of an upright board: a resistor, the LED, and ground. `pin_y` is where
/// the pin is.
fn pin_light(b: &mut Builder, pin_y: i32, color: LedColor) {
    b.part(resistor(220.0), 9, pin_y, 0);
    b.part(PartKind::Led { color }, 15, pin_y, 0);
    b.wire(&[(5, pin_y), (7, pin_y)]);
    b.wire(&[(11, pin_y), (13, pin_y)]);
    b.wire(&[(17, pin_y), (19, pin_y), (19, pin_y + 2)]);
    b.ground(19, pin_y + 2);
}

fn blink() -> Doc {
    let mut b = Builder::new(
        "Blink: a first program",
        "A1 is a small computer. It runs the program a real Arduino would be sent: pin 13 goes to \
         5 V for a second and back to 0 V for a second, for ever. R1 keeps the LED to 14 mA: \
         (5 V - 1.9 V) / 220 Ω. The small light marked L on the board is on the same pin. Select \
         A1 to see every pin, to read the sketch, and to change it.",
        0.5,
        1.0,
    );
    b.part(board("blink"), 0, 0, 0);
    pin_light(&mut b, -6, LedColor::Red);
    b.ground(0, 8);
    b.probe(6, -6, 0);
    b.doc
}

fn button() -> Doc {
    let mut b = Builder::new(
        "A button and a light",
        "Click SW1. Pin 2 listens: a resistor inside the chip holds it at 5 V, and the button \
         pulls it down to 0 V. The program notices the moment it goes down and switches the LED \
         on pin 13 over. One wire and no resistor of your own: that is what INPUT_PULLUP is for.",
        0.2,
        1.0,
    );
    b.part(board("button"), 0, 0, 0);
    pin_light(&mut b, -6, LedColor::Green);
    b.part(PartKind::PushButton { pressed: false }, 9, 5, 0);
    b.wire(&[(5, 5), (7, 5)]);
    b.wire(&[(11, 5), (13, 5), (13, 7)]);
    b.ground(13, 7);
    b.ground(0, 8);
    b.probe(6, 5, 0);
    b.probe(6, -6, 1);
    b.doc
}

/// What an upright board measures on A0, on its left: the supply comes over the top.
fn supply_over_the_top(b: &mut Builder, x: i32, down_to: i32) {
    b.wire(&[(2, -10), (2, -12), (x, -12), (x, down_to)]);
}

fn knob() -> Doc {
    let mut b = Builder::new(
        "A knob and a light",
        "Roll the mouse wheel over RV1. The knob divides 5 V; A0 measures what it gives as a \
         number from 0 to 1023, and the program makes pin 9 stay on for that share of the time. \
         The scope shows it: the pin is only ever at 0 V or 5 V, and the width of each pulse is \
         the brightness. That is PWM.",
        1e-3,
        1.0,
    );
    b.part(board("fade"), 0, 0, 0);
    b.flipped(
        PartKind::Potentiometer {
            ohms: 10_000.0,
            wiper: 0.3,
        },
        -9,
        5,
        1,
    );
    b.wire(&[(-5, 5), (-7, 5)]);
    supply_over_the_top(&mut b, -9, 3);
    b.ground(-9, 7);
    pin_light(&mut b, -2, LedColor::Blue);
    b.ground(0, 8);
    b.probe(6, -2, 0);
    b.probe(-6, 5, 1);
    b.doc
}

fn dusk() -> Doc {
    let mut b = Builder::new(
        "Night light, as a program",
        "The same night light, with a program doing the deciding. R1 and LDR1 divide 5 V: the \
         darker it gets, the higher the voltage on A0. Below 400 of 1023 the light stays off; \
         above it, it fades up. Select LDR1 and take its light away, or roll the mouse wheel \
         over it. To change how dark is dark, change one number in the sketch.",
        1e-3,
        1.0,
    );
    b.part(board("nightlight"), 0, 0, 0);
    b.part(resistor(10_000.0), -9, -2, 1);
    b.part(
        PartKind::Sensor {
            sense: Sense::Light,
            level: 300.0,
        },
        -9,
        8,
        1,
    );
    supply_over_the_top(&mut b, -9, -4);
    b.wire(&[(-9, 0), (-9, 5)]);
    b.wire(&[(-9, 5), (-9, 6)]);
    b.wire(&[(-9, 5), (-5, 5)]);
    b.ground(-9, 10);
    pin_light(&mut b, -2, LedColor::White);
    b.ground(0, 8);
    b.probe(-7, 5, 0);
    b.probe(6, -2, 1);
    b.doc
}

/// A board lying on its side with a display under it: the two wires of the bus go straight
/// down, and the supply comes round from the end of the board.
fn board_and_display(b: &mut Builder, sketch: &str) {
    b.part(board(sketch), 0, 0, 3);
    b.part(PartKind::Oled, -6, 12, 0);
    // SCL and SDA.
    b.wire(&[(-5, 5), (-5, 8)]);
    b.wire(&[(-3, 5), (-3, 8)]);
    // The supply.
    b.wire(&[(-10, -2), (-13, -2)]);
    b.wire(&[(-13, -2), (-13, 6)]);
    b.wire(&[(-13, 6), (-7, 6), (-7, 8)]);
    // Ground, for the display and for the board.
    b.wire(&[(-9, 8), (-9, 7), (-11, 7)]);
    b.ground(-11, 7);
    b.ground(8, 0);
}

fn display() -> Doc {
    let mut b = Builder::new(
        "A display",
        "DS1 has 8 192 lights of its own and needs only four wires: two for its supply and two \
         for everything it is told. SCL beats time, SDA carries the bits. The program draws into \
         its own memory and sends the whole picture, again and again. Select DS1 to see it \
         large; select A1 to read the sketch.",
        1e-3,
        1.0,
    );
    board_and_display(&mut b, "oled");
    b.doc
}

fn voltmeter() -> Doc {
    let mut b = Builder::new(
        "A voltmeter of your own",
        "Three parts make an instrument. RV1 gives a voltage, A0 measures it as a number from 0 \
         to 1023, and the program turns the number back into volts and writes it on the display: \
         reading ÷ 1023 × 5 V. Roll the mouse wheel over RV1 and watch the figures follow.",
        1e-3,
        1.0,
    );
    board_and_display(&mut b, "voltmeter");
    b.part(
        PartKind::Potentiometer {
            ohms: 10_000.0,
            wiper: 0.46,
        },
        5,
        10,
        0,
    );
    b.wire(&[(5, 5), (5, 8)]);
    // The knob's supply goes round under the display, so that no wire crosses another.
    b.wire(&[(-13, 6), (-13, 19), (7, 19), (7, 10)]);
    b.ground(3, 10);
    b.probe(5, 7, 0);
    b.doc
}

fn ir_module() -> Doc {
    let mut b = Builder::new(
        "Infrared obstacle sensor",
        "The module that robots and counters use, from its parts. IR1 sends infrared light and \
         catches what comes back: select it and bring something near, or roll the mouse wheel \
         over it. R2 turns what it catches into a voltage, which falls as the thing comes \
         nearer. U1 compares that with the voltage RV1 is set to: below it, the output goes \
         low and LED1 lights. RV1 is the screw on the bought module: how near is near.",
        1e-3,
        1.0,
    );
    b.part(PartKind::Battery { volts: 5.0, ohms: 0.1 }, -14, 0, 1);
    // The two rails.
    b.wire(&[(-14, -2), (-14, -8), (-8, -8)]);
    b.wire(&[(-8, -8), (0, -8)]);
    b.wire(&[(0, -8), (7, -8)]);
    b.wire(&[(7, -8), (8, -8)]);
    b.wire(&[(8, -8), (14, -8)]);
    b.wire(&[(-14, 2), (-14, 8), (-6, 8)]);
    b.wire(&[(-6, 8), (-2, 8)]);
    b.wire(&[(-2, 8), (8, 8)]);
    b.ground(-10, 8);
    // The light it sends, and what catches it.
    b.part(resistor(220.0), -8, -5, 1);
    b.part(PartKind::IrPair { near: 0.0 }, -4, 0, 0);
    b.wire(&[(-8, -8), (-8, -7)]);
    b.wire(&[(-8, -3), (-8, -1), (-6, -1)]);
    b.wire(&[(-6, 1), (-6, 8)]);
    b.part(resistor(10_000.0), 0, -5, 1);
    b.wire(&[(0, -8), (0, -7)]);
    b.wire(&[(0, -3), (0, -1)]);
    b.wire(&[(0, -1), (-2, -1)]);
    b.wire(&[(-2, 1), (-2, 8)]);
    // What decides: the comparator, and the knob that sets how near is near.
    b.part(
        PartKind::OpAmp {
            model: OpAmpType::Lm358,
        },
        8,
        0,
        0,
    );
    b.wire(&[(0, -1), (2, -1), (2, 1), (5, 1)]);
    b.part(
        PartKind::Potentiometer {
            ohms: 10_000.0,
            wiper: 0.5,
        },
        5,
        -5,
        2,
    );
    b.wire(&[(5, -3), (5, -1)]);
    b.wire(&[(7, -5), (7, -8)]);
    b.ground(3, -5);
    b.wire(&[(8, -2), (8, -8)]);
    b.wire(&[(8, 2), (8, 8)]);
    // What it says: a light that comes on when something is there.
    b.part(resistor(1000.0), 14, -5, 1);
    b.part(
        PartKind::Led {
            color: LedColor::Green,
        },
        14,
        0,
        1,
    );
    b.wire(&[(14, -8), (14, -7)]);
    b.wire(&[(14, -3), (14, -2)]);
    b.wire(&[(14, 2), (14, 4), (11, 4), (11, 0)]);
    b.probe(1, -1, 0);
    b.probe(11, 2, 1);
    b.doc
}

fn counter() -> Doc {
    let mut b = Builder::new(
        "Obstacle counter",
        "Things that pass are counted, with nothing touching them. IR1 sends infrared light and \
         catches what comes back; R2 turns that into a voltage on pin 2, high with nothing there \
         and low with something near. The program adds one each time it goes low and writes the \
         count on the display. Roll the mouse wheel over IR1, in and out: that is a hand passing.",
        1e-3,
        1.0,
    );
    board_and_display(&mut b, "obstacle");
    // The supply, over the top to the sensor. The two resistors stand a step further
    // out than the legs of the sensor they feed: its name is written between them.
    b.wire(&[(-13, -2), (-13, -8), (11, -8)]);
    b.wire(&[(11, -8), (17, -8)]);
    b.flipped(PartKind::IrPair { near: 0.0 }, 14, 0, 0);
    b.part(resistor(220.0), 17, -4, 1);
    b.part(resistor(10_000.0), 11, -4, 1);
    b.wire(&[(11, -8), (11, -6)]);
    b.wire(&[(17, -8), (17, -6)]);
    b.wire(&[(11, -2), (11, -1), (12, -1)]);
    b.wire(&[(17, -2), (17, -1), (16, -1)]);
    // Pin 2 listens where the resistor meets the transistor.
    b.wire(&[(5, -5), (5, -6), (10, -6), (10, -1), (11, -1)]);
    b.wire(&[(12, 1), (12, 3), (14, 3)]);
    b.wire(&[(14, 3), (16, 3), (16, 1)]);
    b.ground(14, 3);
    b.probe(10, -3, 0);
    b.doc
}

/// An ATtiny85 as it comes from the shop, with the Blink sketch waiting for it.
/// A PIC as it comes: nothing in it.
pub(crate) fn new_pic(model: crate::doc::PicModel) -> PartKind {
    PartKind::Pic {
        model,
        flash: None,
        away: false,
    }
}

/// A programmer of PICs with one of the programs that come with Kislap loaded in its
/// software. It does not supply the chip until it is told to.
pub(crate) fn new_programmer(tool: crate::doc::ProgTool, model: crate::doc::PicModel, program: &str) -> PartKind {
    PartKind::Programmer {
        model,
        program: crate::doc::Firmware::built_in(program),
        tool,
        power: false,
    }
}

/// The seat a PICkit plugs into, as it is set for a chip with forty legs, and empty.
pub(crate) fn new_seat() -> PartKind {
    PartKind::Seat {
        chip: None,
        row: crate::doc::SEAT_ROW_LARGE,
        j1: 3,
        straps: 0,
    }
}

pub(crate) fn new_tiny() -> PartKind {
    PartKind::Tiny {
        flash: None,
        fuses: crate::doc::new_fuses(),
        sketch: crate::doc::Firmware::built_in("tiny-blink"),
    }
}

fn tiny() -> Doc {
    let mut b = Builder::new(
        "Program an ATtiny85",
        "U1 is new: there is nothing in it. A1 runs the ArduinoISP sketch, which makes it a \
         programmer. Its pins 13, 12 and 11 are the clock and the two data wires, pin 10 holds \
         U1 in reset, and C1 keeps A1 itself from being reset when the upload begins. Select \
         U1. Press Burn bootloader once, to set its clock to 8 MHz, and then Upload: the sketch \
         goes in through the wires, a bit at a time, and LED1 begins to blink.",
        0.5,
        1.0,
    );
    // The programmer, mirrored so that its digital pins face the chip.
    b.flipped(board("isp"), 0, 0, 0);
    b.part(new_tiny(), -15, -7, 0);
    // The clock, data from the chip, data to the chip: pins 13, 12, 11 to legs 7, 6, 5.
    b.wire(&[(-5, -6), (-6, -6), (-6, -8), (-11, -8)]);
    b.wire(&[(-5, -5), (-7, -5), (-7, -6), (-11, -6)]);
    b.wire(&[(-5, -4), (-11, -4)]);
    // Pin 10 to its reset, round the outside.
    b.wire(&[(-5, -3), (-7, -3), (-7, -1), (-34, -1), (-34, -10), (-19, -10)]);
    // Its supply, from the board's 5 V.
    b.wire(&[(-2, -10), (-11, -10)]);
    b.ground(-19, -4);
    b.ground(0, 8);
    // The capacitor on the board's own reset pin.
    b.part(electrolytic(10e-6), 7, -10, 1);
    b.wire(&[(2, -10), (2, -12), (7, -12)]);
    b.ground(7, -8);
    // What the sketch will blink: a light on pin 3, leg 2.
    b.part(resistor(220.0), -23, -8, 0);
    b.part(
        PartKind::Led {
            color: LedColor::Green,
        },
        -29,
        -8,
        2,
    );
    b.wire(&[(-19, -8), (-21, -8)]);
    b.wire(&[(-25, -8), (-27, -8)]);
    b.wire(&[(-31, -8), (-32, -8), (-32, -6)]);
    b.ground(-32, -6);
    b.probe(-20, -8, 0);
    b.doc
}

/// A light on a leg of a chip: a resistor and an LED in a row to the right, to a ground rail.
fn leg_light(b: &mut Builder, y: i32, color: LedColor) {
    b.part(resistor(220.0), 18, y, 0);
    b.part(PartKind::Led { color }, 24, y, 0);
    b.wire(&[(20, y), (22, y)]);
    b.wire(&[(26, y), (28, y)]);
}

/// The crystal of the large PIC with its two capacitors, and the resistor that holds its
/// MCLR high: what the chip needs around it whatever it is to do.
fn pic40_needs(b: &mut Builder) {
    // MCLR is held high through R1.
    b.part(resistor(10_000.0), -10, -5, 1);
    b.wire(&[(-10, -10), (-10, -7)]);
    b.wire(&[(-10, -3), (-10, 0)]);
    b.wire(&[(-10, -10), (-6, -10)]);
    b.wire(&[(-10, 0), (-6, 0)]);
    // The crystal and its two capacitors.
    b.part(PartKind::Crystal { hertz: 20e6 }, -10, 4, 1);
    b.wire(&[(-6, 2), (-10, 2)]);
    b.wire(&[(-6, 3), (-8, 3), (-8, 6), (-10, 6)]);
    b.part(ceramic(22e-12), -14, 2, 0);
    b.part(ceramic(22e-12), -14, 6, 0);
    b.wire(&[(-12, 2), (-10, 2)]);
    b.wire(&[(-12, 6), (-10, 6)]);
    // Ground: leg 12 and the far ends of the two capacitors.
    b.wire(&[(-6, 1), (-18, 1), (-18, 2)]);
    b.wire(&[(-16, 2), (-18, 2)]);
    b.wire(&[(-18, 2), (-18, 6)]);
    b.wire(&[(-16, 6), (-18, 6)]);
    b.wire(&[(-18, 6), (-18, 8)]);
    b.ground(-18, 8);
}

/// Four lights on RB3 down to RB0 of the large PIC. The light that is lowest takes the wire
/// that turns nearest the chip, so that no two of them cross.
fn pic40_lights(b: &mut Builder) {
    let colors = [LedColor::Red, LedColor::Yellow, LedColor::Yellow, LedColor::Green];
    for (index, color) in colors.into_iter().enumerate() {
        // Four squares from one light to the next, so that their names do not run together.
        let (leg, row) = (-6 + index as i32, -6 + 4 * index as i32);
        let channel = 14 - index as i32;
        if index == 0 {
            b.wire(&[(6, leg), (16, row)]);
        } else {
            b.wire(&[(6, leg), (channel, leg), (channel, row), (16, row)]);
        }
        leg_light(b, row, color);
    }
    b.wire(&[(28, -6), (28, 8)]);
    b.ground(28, 8);
    b.probe(15, 6, 0);
}

fn pic() -> Doc {
    let mut b = Builder::new(
        "Program a PIC16F877A",
        "U1 is new and empty. Around it is what it needs to run: 5 V on leg 11, ground on leg \
         12, R1 to hold MCLR high, and the crystal X1 with C1 and C2. A program is put into it \
         in the socket of ZIF1, which the PICkit 3 is plugged into. Select U1 and press Put it \
         in the socket. Select PG1, tick Power target circuit from tool, and press Program. \
         Then put U1 back: Blink runs, and the lights on port B go on and off.",
        0.5,
        1.0,
    );
    b.part(new_pic(crate::doc::PicModel::P16F877A), 0, 0, 0);
    // Its own supply: the programmer is not part of the circuit.
    b.part(PartKind::Battery { volts: 5.0, ohms: 0.5 }, -22, 3, 1);
    b.wire(&[(-22, 1), (-22, 0), (-10, 0)]);
    b.wire(&[(-22, 5), (-22, 8), (-18, 8)]);
    pic40_needs(&mut b);
    pic40_lights(&mut b);
    // The PICkit 3, and the seat it is plugged into: pin to pin, the arrow at the top.
    b.part(
        new_programmer(crate::doc::ProgTool::Pickit3, crate::doc::PicModel::P16F877A, "Blink"),
        13,
        18,
        0,
    );
    b.part(new_seat(), 26, 18, 0);
    b.doc
}

fn pic84() -> Doc {
    let mut b = Builder::new(
        "Program a PIC16F84A",
        "The same PICkit 3 and the same seat, for a chip with eighteen legs. ZIF1 is still set \
         as the chip with forty left it. Select U1 and put it in the socket. Then select ZIF1: \
         move leg 1 to the 8/14/18/20P mark, and the cap of J1 from 3 to 2, as the table on \
         the board says. Select PG1, set the device to PIC16F84A, tick Power target circuit \
         from tool, and press Program. Put U1 back, and the count runs on its four lights.",
        0.2,
        1.0,
    );
    b.part(new_pic(crate::doc::PicModel::P16F84A), 0, 0, 0);
    // Its supply, to leg 14.
    b.part(PartKind::Battery { volts: 5.0, ohms: 0.5 }, 21, 2, 1);
    b.wire(&[(5, 0), (19, 0)]);
    b.wire(&[(19, 0), (21, 0)]);
    b.ground(21, 4);
    // R1 from the supply, over the top of everything, to MCLR on the far side.
    b.part(resistor(10_000.0), -9, -6, 1);
    b.wire(&[(19, 0), (19, -10), (-9, -10), (-9, -8)]);
    b.wire(&[(-9, -4), (-9, -1), (-5, -1)]);
    // Ground for leg 5.
    b.wire(&[(-5, 0), (-13, 0)]);
    b.ground(-13, 0);
    // The crystal on legs 16 and 15, and a capacitor from each of its ends to ground.
    b.part(PartKind::Crystal { hertz: 20e6 }, 8, -5, 1);
    b.wire(&[(5, -2), (6, -2), (6, -7), (8, -7)]);
    b.wire(&[(5, -1), (8, -1), (8, -3)]);
    b.wire(&[(8, -7), (11, -7)]);
    b.wire(&[(8, -3), (11, -3)]);
    b.part(ceramic(22e-12), 13, -7, 0);
    b.part(ceramic(22e-12), 13, -3, 0);
    b.wire(&[(15, -7), (15, -5)]);
    b.wire(&[(15, -5), (15, -3)]);
    b.wire(&[(15, -5), (17, -5)]);
    b.ground(17, -5);
    // Four lights on RB0 to RB3, legs 6 to 9. The light that is highest takes the wire that
    // goes furthest out, so that no two of them cross.
    let colors = [LedColor::Green, LedColor::Green, LedColor::Yellow, LedColor::Red];
    for (index, color) in colors.into_iter().enumerate() {
        let (leg, row) = (1 + index as i32, 3 + 4 * index as i32);
        let channel = -9 + index as i32;
        b.wire(&[(-5, leg), (channel, leg), (channel, row), (-15, row)]);
        b.part(resistor(220.0), -17, row, 0);
        b.doc.add_part(PartKind::Led { color }, P::new(-23, row), 2, false);
        b.wire(&[(-19, row), (-21, row)]);
        b.wire(&[(-25, row), (-27, row)]);
    }
    b.wire(&[(-27, 3), (-27, 17)]);
    b.ground(-27, 17);
    b.probe(-14, 3, 0);
    // The PICkit 3 and its seat, the seat as it was set for the chip with forty legs.
    b.part(
        new_programmer(crate::doc::ProgTool::Pickit3, crate::doc::PicModel::P16F877A, "Blink"),
        10,
        14,
        0,
    );
    b.part(new_seat(), 23, 14, 0);
    b.doc
}

fn icsp() -> Doc {
    let mut b = Builder::new(
        "Program a PIC where it sits",
        "The chip can stay in its circuit if five wires reach it: that is in-circuit serial \
         programming. The PICkit's pin 1, at its arrow, goes to MCLR; pin 2 to the supply; pin \
         3 to ground; pin 4 to RB7 and pin 5 to RB6. Pin 6 stays free. Select PG1, tick Power \
         target circuit from tool, since this board has no supply of its own, and press \
         Program. Wires that cross without a dot are not joined.",
        0.5,
        1.0,
    );
    b.part(new_pic(crate::doc::PicModel::P16F877A), 0, 0, 0);
    // The PICkit, turned over so that its clock and data pins are at the top: they go over
    // the chip to the far side, and the others to the near one.
    b.doc.add_part(
        new_programmer(crate::doc::ProgTool::Pickit3, crate::doc::PicModel::P16F877A, "Blink"),
        P::new(-27, -10),
        2,
        true,
    );
    // The clock to RB6 and the data to RB7, over the top of the chip.
    b.wire(&[(-22, -12), (-20, -12), (-20, -14), (10, -14), (10, -9), (6, -9)]);
    b.wire(&[(-22, -11), (-19, -11), (-19, -13), (8, -13), (8, -10), (6, -10)]);
    b.wire(&[(-22, -10), (-17, -10)]);
    b.ground(-17, -10);
    // The supply to leg 11.
    b.wire(&[(-22, -9), (-20, -9), (-20, -7), (-14, -7), (-14, 0), (-10, 0)]);
    // The high voltage to MCLR. It crosses the supply wire, and is not joined to it.
    b.wire(&[(-22, -8), (-21, -8), (-21, -6), (-12, -6), (-12, -10), (-10, -10)]);
    pic40_needs(&mut b);
    pic40_lights(&mut b);
    b.doc
}

fn tone() -> Doc {
    let mut b = Builder::new(
        "A tone from two transistors",
        "The blinker again, with small capacitors: each half now lasts 0.7 R C = 0.7 × 10 kΩ × \
         68 nF, about half a thousandth of a second, so the two transistors change places a \
         thousand times a second. BZ1 is a passive buzzer: it sounds at whatever it is driven \
         with. Make C1 and C2 larger and the note falls; smaller and it rises. The LED on the \
         other side looks steady, because it flickers too fast to see.",
        0.5e-3,
        1.0,
    );
    b.part(battery(9.0), -10, 0, 1);
    // Left half: a light.
    b.part(
        PartKind::Led {
            color: LedColor::Red,
        },
        -6,
        -4,
        1,
    );
    b.part(resistor(470.0), -6, 0, 1);
    b.flipped(PartKind::npn("2N3904"), -5, 6, 0);
    // Base resistors.
    b.part(resistor(10_000.0), -2, -4, 1);
    b.part(resistor(10_000.0), 2, -4, 1);
    // Right half: the buzzer.
    b.part(PartKind::Buzzer { active: false, smd: false }, 6, -4, 1);
    // 220 Ω keeps the current through the buzzer's coil near the 30 mA it is made for.
    b.part(resistor(220.0), 6, 0, 1);
    b.part(PartKind::npn("2N3904"), 5, 6, 0);
    b.part(ceramic(68e-9), -4, 2, 0);
    b.part(ceramic(68e-9), 4, 2, 0);

    b.wire(&[(-10, -2), (-10, -6), (6, -6)]);
    b.wire(&[(-10, 2), (-10, 10), (6, 10)]);
    b.wire(&[(-6, 2), (-6, 4)]);
    b.wire(&[(6, 2), (6, 4)]);
    b.wire(&[(-6, 8), (-6, 10)]);
    b.wire(&[(6, 8), (6, 10)]);
    b.wire(&[(-2, -2), (-2, 2), (-2, 5), (3, 5), (3, 6)]);
    b.wire(&[(2, -2), (2, 2), (2, 7), (-3, 7), (-3, 6)]);
    b.ground(0, 10);
    b.probe(6, 3, 0);
    b.doc
}

fn bell() -> Doc {
    let mut b = Builder::new(
        "A buzzer and a button",
        "BZ1 is an active buzzer: it has its own oscillator inside, and sounds as soon as it \
         has its 5 V the right way round. Click SW1 and hold. It draws 25 mA, which is why a \
         chip switches one through a transistor and not straight from a pin. Select BZ1 and \
         make it passive: now the same voltage only makes it click.",
        1e-3,
        1.0,
    );
    b.part(PartKind::Battery { volts: 5.0, ohms: 0.5 }, 0, 0, 1);
    b.part(PartKind::PushButton { pressed: false }, 5, -4, 0);
    b.part(PartKind::Buzzer { active: true, smd: false }, 11, 0, 1);
    b.wire(&[(0, -2), (0, -4), (3, -4)]);
    b.wire(&[(7, -4), (11, -4), (11, -2)]);
    b.wire(&[(11, 2), (11, 4), (0, 4), (0, 2)]);
    b.ground(5, 4);
    b.probe(9, -4, 0);
    b.doc
}

fn divider() -> Doc {
    let mut b = Builder::new(
        "Voltage divider with a potentiometer",
        "A potentiometer is two resistors in one. Scroll the mouse wheel over RV1 to turn it \
         and watch the voltmeter: the output is the supply times the lower share of the track. \
         The meter is a real one, 10 MΩ across its probes.",
        1e-3,
        1.0,
    );
    b.part(battery(9.0), 0, 0, 1);
    b.part(
        PartKind::Potentiometer {
            ohms: 10_000.0,
            wiper: 0.35,
        },
        8,
        0,
        1,
    );
    b.part(PartKind::Voltmeter, 14, 2, 1);
    b.wire(&[(0, -2), (0, -4), (8, -4), (8, -2)]);
    b.wire(&[(10, 0), (14, 0)]);
    b.wire(&[(0, 2), (0, 4), (14, 4)]);
    b.wire(&[(8, 2), (8, 4)]);
    b.ground(4, 4);
    b.probe(12, 0, 0);
    b.doc
}

fn blinker() -> Doc {
    let mut b = Builder::new(
        "Two-transistor blinker",
        "An astable multivibrator: each transistor switches the other off through a capacitor, \
         then waits for it to recharge through a 47 kΩ resistor. Each half lasts about \
         0.7 R C. Change C1 or R2 and the rhythm changes. Channel 2 shows the base being \
         pushed below ground at every switch.",
        0.1,
        1.0,
    );
    b.part(battery(9.0), -10, 0, 1);
    // Left half.
    b.part(
        PartKind::Led {
            color: LedColor::Red,
        },
        -6,
        -4,
        1,
    );
    b.part(resistor(470.0), -6, 0, 1);
    b.flipped(PartKind::npn("2N3904"), -5, 6, 0);
    // Base resistors.
    b.part(resistor(47_000.0), -2, -4, 1);
    b.part(resistor(47_000.0), 2, -4, 1);
    // Right half.
    b.part(
        PartKind::Led {
            color: LedColor::Green,
        },
        6,
        -4,
        1,
    );
    b.part(resistor(470.0), 6, 0, 1);
    b.part(PartKind::npn("2N3904"), 5, 6, 0);
    // Cross-coupling capacitors, positive side on the collectors.
    b.part(electrolytic(10e-6), -4, 2, 0);
    b.part(electrolytic(10e-6), 4, 2, 2);

    b.wire(&[(-10, -2), (-10, -6), (6, -6)]);
    b.wire(&[(-10, 2), (-10, 10), (6, 10)]);
    b.wire(&[(-6, 2), (-6, 4)]);
    b.wire(&[(6, 2), (6, 4)]);
    b.wire(&[(-6, 8), (-6, 10)]);
    b.wire(&[(6, 8), (6, 10)]);
    // From each base resistor down to its capacitor, then across to the other transistor.
    b.wire(&[(-2, -2), (-2, 2), (-2, 5), (3, 5), (3, 6)]);
    b.wire(&[(2, -2), (2, 2), (2, 7), (-3, 7), (-3, 6)]);
    b.ground(0, 10);
    b.probe(-6, 3, 0);
    b.probe(3, 5, 1);
    b.doc
}

fn rc_filter() -> Doc {
    let mut b = Builder::new(
        "RC low-pass filter",
        "The generator makes a 1 kHz sine; the filter's corner is 1 / (2π R C), also about \
         1 kHz. At the corner the output is 0.707 of the input and lags it by 45°. Raise the \
         frequency and the output shrinks. Time is slowed 1000 times so that you can watch the \
         current reverse.",
        200e-6,
        1e-3,
    );
    b.part(
        PartKind::FunctionGen {
            shape: WaveShape::Sine,
            amplitude: 2.0,
            offset: 0.0,
            freq: 1000.0,
            duty: 0.5,
            ohms: 50.0,
            tone: 1000.0,
            depth: 0.6,
        },
        0,
        0,
        1,
    );
    b.part(resistor(1500.0), 6, -4, 0);
    b.part(ceramic(100e-9), 12, 0, 1);
    b.wire(&[(0, -2), (0, -4), (4, -4)]);
    b.wire(&[(8, -4), (12, -4), (12, -2)]);
    b.wire(&[(12, -4), (16, -4)]);
    b.wire(&[(12, 2), (12, 4), (0, 4), (0, 2)]);
    b.ground(6, 4);
    b.probe(2, -4, 0);
    b.probe(16, -4, 1);
    b.doc
}

fn rectifier() -> Doc {
    let mut b = Builder::new(
        "Rectifier and smoothing capacitor",
        "The diode lets only the positive half of the 60 Hz wave through. Close SW1 to add the \
         capacitor: it charges at each peak and feeds the load in between, which turns the \
         pulses into DC with ripple. A bigger capacitor or a lighter load means less ripple.",
        5e-3,
        0.1,
    );
    b.part(
        PartKind::FunctionGen {
            shape: WaveShape::Sine,
            amplitude: 10.0,
            offset: 0.0,
            freq: 60.0,
            duty: 0.5,
            ohms: 2.0,
            tone: 1000.0,
            depth: 0.6,
        },
        0,
        0,
        1,
    );
    b.part(PartKind::diode("1N4007"), 6, -4, 0);
    b.part(PartKind::Switch { closed: false }, 12, -2, 1);
    b.part(electrolytic(100e-6), 12, 2, 1);
    b.part(resistor(1000.0), 18, 0, 1);
    b.wire(&[(0, -2), (0, -4), (4, -4)]);
    b.wire(&[(8, -4), (18, -4), (18, -2)]);
    b.wire(&[(18, 2), (18, 4), (0, 4), (0, 2)]);
    b.ground(6, 4);
    b.probe(2, -4, 0);
    b.probe(15, -4, 1);
    b.doc
}

fn inverting_amplifier() -> Doc {
    let mut b = Builder::new(
        "Inverting amplifier",
        "The op-amp holds its two inputs at the same voltage, so the current through R1 has \
         to go on through R2: the gain is -R2 / R1. The generator's own 50 Ω adds to R1, a \
         detail that bites on a real bench too. Raise the input to 2 V and the output clips \
         1.5 V short of the supply rails.",
        200e-6,
        1e-3,
    );
    b.part(
        PartKind::FunctionGen {
            shape: WaveShape::Sine,
            amplitude: 0.5,
            offset: 0.0,
            freq: 1000.0,
            duty: 0.5,
            ohms: 50.0,
            tone: 1000.0,
            depth: 0.6,
        },
        0,
        2,
        1,
    );
    b.part(resistor(1000.0), 4, -1, 0);
    b.part(resistor(10_000.0), 10, -5, 0);
    b.part(
        PartKind::OpAmp {
            model: OpAmpType::Lm741,
        },
        10,
        0,
        0,
    );
    b.part(resistor(10_000.0), 18, 2, 1);
    b.part(
        PartKind::Battery {
            volts: 12.0,
            ohms: 0.5,
        },
        20,
        -1,
        1,
    );
    b.part(
        PartKind::Battery {
            volts: 12.0,
            ohms: 0.5,
        },
        20,
        3,
        1,
    );
    // Input.
    b.wire(&[(0, 0), (0, -1), (2, -1)]);
    b.ground(0, 4);
    b.wire(&[(6, -1), (7, -1)]);
    // Feedback.
    b.wire(&[(6, -1), (6, -5), (8, -5)]);
    b.wire(&[(12, -5), (14, -5), (14, 0)]);
    b.wire(&[(13, 0), (18, 0)]);
    // Non-inverting input to ground.
    b.wire(&[(7, 1), (7, 3)]);
    b.ground(7, 3);
    b.ground(18, 4);
    // Supplies.
    b.wire(&[(10, -2), (10, -3), (20, -3)]);
    b.wire(&[(10, 2), (10, 7), (20, 7), (20, 5)]);
    b.wire(&[(20, 1), (22, 1)]);
    b.ground(22, 1);
    b.probe(1, -1, 0);
    b.probe(16, 0, 1);
    b.doc
}

fn rlc() -> Doc {
    let mut b = Builder::new(
        "RLC ringing",
        "Each edge of the square wave kicks the inductor and capacitor, which trade energy \
         back and forth at 1 / (2π √(L C)), about 5 kHz, until the resistance has turned it \
         into heat. Raise R1 to 470 Ω and the ringing disappears: the circuit is then \
         overdamped.",
        500e-6,
        1e-3,
    );
    b.part(
        PartKind::FunctionGen {
            shape: WaveShape::Square,
            amplitude: 2.5,
            offset: 2.5,
            freq: 200.0,
            duty: 0.5,
            ohms: 50.0,
            tone: 1000.0,
            depth: 0.6,
        },
        0,
        0,
        1,
    );
    b.part(resistor(22.0), 6, -4, 0);
    b.part(
        PartKind::Inductor {
            henries: 10e-3,
            ohms: 2.0,
            make: crate::doc::CoilKind::Drum,
        },
        12,
        -4,
        0,
    );
    b.part(ceramic(100e-9), 18, 0, 1);
    b.wire(&[(0, -2), (0, -4), (4, -4)]);
    b.wire(&[(8, -4), (10, -4)]);
    b.wire(&[(14, -4), (18, -4), (18, -2)]);
    b.wire(&[(18, 2), (18, 4), (0, 4), (0, 2)]);
    b.ground(9, 4);
    b.probe(2, -4, 0);
    b.probe(16, -4, 1);
    b.doc
}

/// How far a 365 pF variable capacitor is turned to resonate with 220 µH at `hertz`.
#[cfg(test)]
fn tuned_to(hertz: f64) -> f64 {
    let farads = 1.0 / ((std::f64::consts::TAU * hertz).powi(2) * 220e-6);
    (farads / 365e-12 - 0.05) / 0.95
}

/// A crystal set: the simplest radio there is, with two stations on the air.
fn radio() -> Doc {
    let mut b = Builder::new(
        "AM radio receiver",
        "Two stations are on the air: VG1 at 600 kHz carrying a 1 kHz tone, VG2 at 1 MHz \
         carrying a 2.5 kHz tone. The coil L1 and the capacitor C1 pick one of them out; the \
         diode D1 and C2 keep the tone and drop the carrier, and R2 stands for the earphone. \
         Channel 1 shows the radio signal, channel 2 the tone. Put the pointer on C1 and \
         scroll the wheel to tune to the other station, near 115 pF. Time is slowed 1000 \
         times.",
        200e-6,
        1e-3,
    );
    let station = |carrier: f64, tone: f64| PartKind::FunctionGen {
        shape: WaveShape::Am,
        amplitude: 2.0,
        offset: 0.0,
        freq: carrier,
        duty: 0.5,
        ohms: 50.0,
        tone,
        depth: 0.6,
    };
    b.part(station(600e3, 1000.0), 0, 4, 1);
    b.part(station(1e6, 2500.0), 0, -2, 1);
    // The aerial: a long wire has a high resistance to the signal it picks up.
    b.part(resistor(47_000.0), 4, -4, 0);
    b.part(
        PartKind::Inductor {
            henries: 220e-6,
            ohms: 5.0,
            make: crate::doc::CoilKind::AirCore,
        },
        8,
        2,
        1,
    );
    // Turned to where it resonates with the coil at 600 kHz: about 320 pF.
    b.part(
        PartKind::VarCap {
            farads: 365e-12,
            turn: 0.87,
        },
        12,
        2,
        1,
    );
    b.part(PartKind::diode("1N34A"), 16, -4, 0);
    b.part(ceramic(1e-9), 20, 2, 1);
    b.part(resistor(100_000.0), 24, 2, 1);

    b.wire(&[(0, 0), (0, 2)]);
    b.wire(&[(0, -4), (2, -4)]);
    b.wire(&[(6, -4), (8, -4)]);
    b.wire(&[(8, -4), (8, 0)]);
    b.wire(&[(8, -4), (12, -4)]);
    b.wire(&[(12, -4), (12, 0)]);
    b.wire(&[(12, -4), (14, -4)]);
    b.wire(&[(18, -4), (20, -4)]);
    b.wire(&[(20, -4), (20, 0)]);
    b.wire(&[(20, -4), (24, -4), (24, 0)]);
    b.wire(&[(0, 6), (0, 8), (4, 8)]);
    b.wire(&[(4, 8), (8, 8)]);
    b.wire(&[(8, 4), (8, 8)]);
    b.wire(&[(8, 8), (12, 8)]);
    b.wire(&[(12, 4), (12, 8)]);
    b.wire(&[(12, 8), (20, 8)]);
    b.wire(&[(20, 4), (20, 8)]);
    b.wire(&[(20, 8), (24, 8), (24, 4)]);
    b.ground(4, 8);
    b.probe(10, -4, 0);
    b.probe(22, -4, 1);
    b.doc
}

fn heat() -> Doc {
    let mut b = Builder::new(
        "Heat and failure",
        "Parts turn power into heat, and each has a limit. R1 is a quarter-watt resistor \
         dissipating about half a watt: switch to the thermal view to see it glow. Then close \
         SW2, which puts an LED straight across the battery with nothing to limit its current.",
        1e-3,
        1.0,
    );
    b.part(battery(9.0), 0, 0, 1);
    b.part(PartKind::Switch { closed: true }, 6, -2, 1);
    b.part(resistor(150.0), 6, 2, 1);
    b.part(PartKind::Switch { closed: false }, 14, -2, 1);
    b.part(
        PartKind::Led {
            color: LedColor::Blue,
        },
        14,
        2,
        1,
    );
    b.wire(&[(0, -2), (0, -4), (14, -4)]);
    b.wire(&[(0, 2), (0, 4), (14, 4)]);
    b.ground(3, 4);
    b.probe(6, 0, 0);
    b.doc
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::netlist::{Issue, Netlist};
    use kislap_sim::{SimOptions, Simulator};

    #[test]
    fn every_example_is_on_one_shelf_of_the_menu() {
        for example in &EXAMPLES {
            let shelves = SHELVES
                .iter()
                .filter(|(_, _, ids)| ids.contains(&example.id))
                .count();
            assert_eq!(shelves, 1, "{} is on {shelves} shelves", example.id);
        }
        for (heading, _, ids) in &SHELVES {
            for id in *ids {
                assert!(
                    EXAMPLES.iter().any(|example| example.id == *id),
                    "{heading} lists {id}, which is no example"
                );
            }
        }
    }

    /// The name of an example stands on one line of its card, in the menu and on an empty
    /// canvas; in the menu a circuit of the Arcade Club gives some of its room to a lock.
    #[test]
    fn the_name_of_every_example_fits_its_card() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let mut widths = Vec::new();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            for example in &EXAMPLES {
                let name = ctx.fonts(|fonts| fonts.layout_no_wrap(example.name.to_owned(), crate::theme::medium(12.5), egui::Color32::WHITE));
                widths.push((example.id, example.name, name.size().x));
            }
        });
        let room = crate::app::CARD_WIDE - crate::app::CARD_TAKEN - crate::app::CARD_LOCK;
        let long: Vec<String> = widths.iter().filter(|(_, _, width)| *width > room).map(|(id, name, width)| format!("{id} \"{name}\" is {width:.0} wide")).collect();
        assert!(long.is_empty(), "there is room for {room:.0}: {long:?}");
    }

    /// What an example shows is said in two lines of its card at most: a third would be
    /// cut off at the foot of the card.
    #[test]
    fn what_every_example_shows_is_said_in_two_lines() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let room = crate::app::CARD_WIDE - crate::app::CARD_TAKEN;
        let mut long = Vec::new();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            for example in &EXAMPLES {
                let gist = ctx.fonts(|fonts| fonts.layout(example.gist.to_owned(), crate::theme::body(11.5), egui::Color32::WHITE, room));
                if gist.rows.len() > 2 {
                    long.push(format!("{} ({} lines): {}", example.id, gist.rows.len(), example.gist));
                }
            }
        });
        assert!(long.is_empty(), "too long for a card {room:.0} wide:\n{}", long.join("\n"));
    }

    #[test]
    fn every_example_is_wired_completely_and_simulates() {
        for example in &EXAMPLES {
            let doc = (example.build)();
            let netlist = Netlist::build(&doc);
            let open: Vec<&Issue> = netlist
                .issues
                .iter()
                .filter(|issue| matches!(issue, Issue::OpenPin { .. } | Issue::NoGround { .. }))
                .collect();
            assert!(open.is_empty(), "{}: {open:?}", example.id);
            for probe in &doc.probes {
                assert!(
                    netlist.net_at(probe.at).is_some(),
                    "{}: probe at {:?} touches nothing",
                    example.id,
                    probe.at
                );
            }
            let options = SimOptions {
                dt_max: doc.timebase / 25.0,
                ..SimOptions::checked()
            };
            let mut sim = Simulator::new(&netlist.circuit, options).unwrap();
            sim.run_until(doc.timebase * 20.0, 2_000_000)
                .unwrap_or_else(|error| panic!("{}: {error}", example.id));
            assert_eq!(sim.stats().nonconverged, 0, "{}", example.id);
        }
    }

    /// What each circuit that comes with Kislap asks of the solver for a second of its
    /// own time: how often it has to solve its equations, times how many unknowns it
    /// solves them for. That is what a solving costs, near enough, since the solver works
    /// with what is in a row of its matrix and not with the nothing: three or four entries
    /// for each unknown, however many unknowns there are. It is counted, not timed, so it
    /// is the same on every computer and whatever else the computer is doing.
    ///
    /// Three circuits did not keep up with a watch on the computer Kislap is made on, and
    /// this is what was wrong with each (`docs/LEARNED.md`, 51 to 58). Two bridges and a
    /// board asked for 406 thousand solvings of 32 unknowns; they ask for 138 thousand.
    /// Two transistors that make a tone asked for 2.3 million of 11, and ask for 0.7
    /// million. A motor on pulses asked for 687 thousand of 9, and asks for 363 thousand.
    /// This holds every circuit to what it asks now, with room, and says so for each when
    /// it is asked to (`cargo test ... -- --nocapture`).
    #[test]
    fn no_example_asks_more_of_the_solver_than_it_did() {
        let mut asked: Vec<(f64, &str)> = Vec::new();
        for example in &EXAMPLES {
            let doc = (example.build)();
            let mut bench = crate::live::Bench::new(&doc);
            // Five screens of its oscilloscope, after five to settle in. The two bridges
            // are weighed while their pulses run: switched 490 times a second, from the
            // third second of the program on.
            let span = (50.0 * doc.timebase).min(0.1);
            let warm = if example.id == "robot" { 3.1 } else { span };
            bench.run(warm);
            let before = bench.sim().stats();
            bench.run(span);
            let after = bench.sim().stats();
            let (all, few) = bench.sim().unknowns();
            let solved = (after.newton_iterations - before.newton_iterations).max(after.steps - before.steps) as f64 / span;
            // A circuit that is too quick to watch is shown slowed down: what it asks
            // for a second of the watch is what counts.
            let work = solved * few as f64 * doc.speed;
            println!(
                "{:12} {all:3} unknowns, {few:3} solved for; {:9.0} steps and {solved:9.0} solvings a second of its own, at {:.0e} of the speed of a watch: {work:.2e}",
                example.id,
                (after.steps - before.steps) as f64 / span,
                doc.speed
            );
            asked.push((work, example.id));
            // A board has a source for each pin: the open ones are not solved for.
            if doc.parts.iter().any(|part| matches!(part.kind, PartKind::Board { .. })) {
                assert!(all - few >= 16, "{}: {all} unknowns, and {few} of them solved for", example.id);
            }
            // The order of the pivots is found when a circuit begins and when what
            // conducts in it has changed, not at every solving: a hundredth of them at
            // the most, and that only where transistors switch.
            assert!(
                (after.orderings - before.orderings) as f64 <= 0.01 * (after.newton_iterations - before.newton_iterations) as f64 + 2.0,
                "{}: an order of the pivots was looked for {} times in {} solvings",
                example.id,
                after.orderings - before.orderings,
                after.newton_iterations - before.newton_iterations
            );
        }
        let of = |id: &str| asked.iter().find(|(_, name)| *name == id).map_or(0.0, |(work, _)| *work);
        // The three that were slow, each held to a third more than it asks now: the tone
        // 7.6 million (it was 26), the two bridges 4.4 (13), the motor 3.3 (6.2).
        assert!(of("tone") < 1.0e7, "the tone asks {:.2e}", of("tone"));
        assert!(of("robot") < 6.0e6, "the two bridges ask {:.2e}", of("robot"));
        assert!(of("motor") < 4.4e6, "the motor asks {:.2e}", of("motor"));
        // And nothing else asks as much as they do.
        asked.sort_by(|a, b| b.0.total_cmp(&a.0));
        let heaviest: Vec<&str> = asked.iter().take(3).map(|(_, id)| *id).collect();
        assert_eq!(heaviest, ["tone", "robot", "motor"], "{:?}", &asked[..5]);
    }

    /// The two circuits of a supply that gives way do what each is there for.
    #[test]
    fn a_supply_that_gives_way_is_seen_and_its_cure_cures_it() {
        use crate::units::SERVO_ANGLE;
        let named = |doc: &Doc, name: &str| doc.parts.iter().find(|part| part.name == name).unwrap_or_else(|| panic!("no part called {name}")).id;

        // The servo on the 5 V of a board that runs on a 9 V block: the board begins
        // again and again, and the horn does not get to either end.
        let mut doc = (find_any("brownout").expect("the circuit").build)();
        let (board, servo, switch) = (named(&doc, "A1"), named(&doc, "SV1"), named(&doc, "SW1"));
        let mut bench = crate::live::Bench::new(&doc);
        let (mut least, mut most) = (f32::MAX, f32::MIN);
        bench.watch(3.0, 150, |bench| {
            let angle = bench.shown(servo)[SERVO_ANGLE];
            least = least.min(angle);
            most = most.max(angle);
        });
        let view = bench.board(board);
        // Six times a second: the servo pulls for the two hundredths of a second its
        // last pulse lasts it, the chip waits 65 ms after its supply is back, and says
        // its two lines before it asks the servo for anything.
        assert!((15..=21).contains(&view.supply.falls), "it began again {} times: {:?}", view.supply.falls, view.supply);
        assert!((2.0..2.68).contains(&view.supply.lowest), "{:?}", view.supply);
        // It says so each time it begins: once at first, and once more after every fall
        // but, it may be, the last.
        let begun = view.serial.matches("The program begins.").count() as u32;
        assert!(begun == view.supply.falls || begun == view.supply.falls + 1, "it began {begun} times and fell {}:\n{}", view.supply.falls, view.serial);
        assert!(!view.serial.contains("To 0 degrees."), "{}", view.serial);
        assert!(most - least < 5.0, "the horn went from {least} to {most}");
        assert_eq!(bench.unsettled(), 0);

        // SW1 gives the servo its own four cells: the program begins once, and the
        // horn goes from end to end.
        if let Some(PartKind::Switch { closed }) = doc.part_mut(switch).map(|part| &mut part.kind) {
            *closed = true;
        }
        let mut bench = crate::live::Bench::new(&doc);
        let (mut least, mut most) = (f32::MAX, f32::MIN);
        bench.watch(5.5, 275, |bench| {
            let angle = bench.shown(servo)[SERVO_ANGLE];
            least = least.min(angle);
            most = most.max(angle);
        });
        let view = bench.board(board);
        assert_eq!(view.supply.falls, 0, "{:?}", view.supply);
        assert_eq!(view.serial.matches("The program begins.").count(), 1, "{}", view.serial);
        assert!(view.serial.contains("To 0 degrees.") && view.serial.matches("To 180 degrees.").count() >= 2, "{}", view.serial);
        // With what is on its horn it is slower than its sheet says, and gets there.
        assert!(least < 10.0 && most > 172.0, "the horn went from {least} to {most}");
        assert!((view.supply.rail - 5.0).abs() < 0.05, "{:?}", view.supply);
        assert_eq!(bench.unsettled(), 0);

        // A radio on a coin cell: the chip says what stopped it, and never joins.
        let doc = (find_any("esp-coin").expect("the circuit").build)();
        let (board, cell) = (named(&doc, "U1"), named(&doc, "BT1"));
        let mut bench = crate::live::Bench::new(&doc);
        bench.run(2.0);
        let view = bench.esp(board);
        assert!(view.serial.matches("Brownout detector was triggered").count() >= 3 && !view.serial.contains("The web server is up"), "{}", view.serial);
        assert_eq!(bench.unsettled(), 0);
        // On two AA cells it does.
        let mut doc = doc;
        let (_, kinds) = crate::variety::kinds_of(&doc.part(cell).expect("the cell").kind).expect("a source comes in kinds");
        let cells = kinds.into_iter().find(|kind| kind.name == "Two AA cells").expect("two AA cells");
        doc.part_mut(cell).expect("the cell").kind = cells.part;
        let mut bench = crate::live::Bench::new(&doc);
        bench.run(2.5);
        let view = bench.esp(board);
        assert!(view.serial.contains("The web server is up") && view.supply.falls == 0, "{:?}\n{}", view.supply, view.serial);
        assert_eq!(bench.unsettled(), 0);
    }

    /// The three circuits of 0.1.13 do what each is there for. That a circuit is wired
    /// completely and that the solver takes it says nothing of a supply that is drawn the
    /// wrong way round: the stepper stood still so, with every other test passing.
    #[test]
    fn a_relay_a_mosfet_and_a_stepper_do_in_their_circuits_what_they_are_there_for() {
        use crate::units::{FET_ROUND, FET_SHARE, LAMP_LIGHT, STEPPER_DOES, STEPPER_FOLLOWS, STEPPER_LIMP, STEPPER_TURNS};
        let named = |doc: &Doc, name: &str| doc.parts.iter().find(|part| part.name == name).unwrap_or_else(|| panic!("no part called {name}")).id;

        // The stepper makes one turn in five seconds, rests with its coils off, and is
        // on its way back two seconds later.
        let doc = (find_any("stepper").expect("the circuit").build)();
        let motor = named(&doc, "M1");
        let mut bench = crate::live::Bench::new(&doc);
        bench.run(2.5);
        let half = bench.shown(motor);
        assert!((half[STEPPER_TURNS] - 0.5).abs() < 0.02 && half[STEPPER_DOES] == STEPPER_FOLLOWS, "after 2.5 s: {half:?}");
        bench.run(3.0);
        let whole = bench.shown(motor);
        assert!((whole[STEPPER_TURNS] - 1.0).abs() < 0.003 && whole[STEPPER_DOES] == STEPPER_LIMP, "after 5.5 s: {whole:?}");
        bench.run(2.5);
        let back = bench.shown(motor);
        assert!((0.55..0.75).contains(&back[STEPPER_TURNS]), "after 8 s it is on its way back: {back:?}");
        assert_eq!(bench.unsettled(), 0);

        // A press of the button pulls the relay in and lights the lamp; the next lets
        // it go again.
        let doc = (find_any("relay-board").expect("the circuit").build)();
        let (button, relay, lamp) = (named(&doc, "SW1"), named(&doc, "K1"), named(&doc, "LA1"));
        let mut bench = crate::live::Bench::new(&doc);
        bench.run(0.5);
        assert_eq!((bench.shown(relay)[0], bench.shown(lamp)[LAMP_LIGHT]), (0.0, 0.0));
        for lit in [true, false] {
            bench.press(button, true);
            bench.run(0.15);
            bench.press(button, false);
            bench.run(0.8);
            let (armature, light) = (bench.shown(relay)[0], bench.shown(lamp)[LAMP_LIGHT]);
            if lit {
                assert!(armature == 1.0 && light > 0.8, "after a press: armature {armature}, light {light}");
            } else {
                assert!(armature == 0.0 && light < 0.05, "after the next press: armature {armature}, light {light}");
            }
        }
        assert_eq!(bench.unsettled(), 0);

        // The knob stands at six tenths: the MOSFET is on for six tenths of the time,
        // 490 times a second, and the lamp glows.
        let doc = (find_any("fet-board").expect("the circuit").build)();
        let (fet, lamp) = (named(&doc, "Q1"), named(&doc, "LA1"));
        let mut bench = crate::live::Bench::new(&doc);
        bench.run(1.0);
        let shown = bench.shown(fet);
        assert!((shown[FET_SHARE] - 0.6).abs() < 0.02 && (1.0 / shown[FET_ROUND] - 490.0).abs() < 3.0, "{shown:?}");
        let light = bench.shown(lamp)[LAMP_LIGHT];
        assert!((0.15..0.8).contains(&light), "the lamp is at {light} of its light");
        assert_eq!(bench.unsettled(), 0);
    }

    /// The circuit of the brushless motor does what it is there for: the controller arms
    /// on the three seconds of zero the program sends, the knob is the throttle after
    /// that, and the board lives on the 5 V the controller gives it, whatever the motor
    /// takes of the battery.
    #[test]
    fn a_knob_is_the_throttle_of_a_brushless_motor() {
        use crate::units::{BRUSHLESS_NOW, ESC_ARMED, ESC_CELLS, ESC_DOES, ESC_DRIVE, ESC_DRIVES, ESC_PLUS};
        let named = |doc: &Doc, name: &str| doc.parts.iter().find(|part| part.name == name).unwrap_or_else(|| panic!("no part called {name}")).id;
        let doc = (find_any("brushless").expect("the circuit").build)();
        let (board, esc, motor, knob) = (named(&doc, "A1"), named(&doc, "U1"), named(&doc, "M1"), named(&doc, "RV1"));
        let mut bench = crate::live::Bench::new(&doc);
        // Its first three seconds: the motor stands, and the controller has armed.
        bench.run(2.5);
        let view = bench.board(board);
        assert!(view.supply.powered && (view.supply.rail - 5.0).abs() < 0.05 && !view.supply.plugged, "{:?}", view.supply);
        assert!(view.serial.contains("Throttle at zero: the controller arms.") && !view.serial.contains("Armed."), "{}", view.serial);
        let shown = bench.shown(esc);
        assert_eq!((shown[ESC_DOES], shown[ESC_CELLS], bench.shown(motor)[BRUSHLESS_NOW]), (ESC_ARMED, 3.0, 0.0));
        // The knob stands at 35 hundredths, and that is what the motor is given.
        bench.run(3.0);
        let shown = bench.shown(esc);
        let turns = bench.shown(motor)[BRUSHLESS_NOW];
        assert!(shown[ESC_DOES] == ESC_DRIVES && (shown[ESC_DRIVE] - 0.35).abs() < 0.011, "{shown:?}");
        assert!((3000.0..3500.0).contains(&turns), "{turns} turns a minute");
        let gentle = bench.amps(esc, ESC_PLUS);
        assert!((1.0..1.6).contains(&gentle), "{gentle} A from the battery");
        let view = bench.board(board);
        assert!(view.serial.contains("Armed. The knob is the throttle.") && view.serial.contains("1349 us"), "{}", view.serial);
        // All the way up: fifteen amperes from three cells, which sag by half a volt,
        // and the board notices nothing of it.
        bench.change(
            knob,
            &PartKind::Potentiometer {
                ohms: 10_000.0,
                wiper: 1.0,
            },
        );
        bench.run(2.5);
        let (shown, turns, gives) = (bench.shown(esc), bench.shown(motor)[BRUSHLESS_NOW], bench.amps(esc, ESC_PLUS));
        assert!(shown[ESC_DOES] == ESC_DRIVES && shown[ESC_DRIVE] > 0.99, "{shown:?}");
        assert!((6600.0..7100.0).contains(&turns) && (14.0..16.5).contains(&gives), "{turns} turns a minute on {gives} A");
        let view = bench.board(board);
        assert!(view.supply.falls == 0 && (view.supply.rail - 5.0).abs() < 0.05, "{:?}", view.supply);
        assert_eq!(view.serial.matches("Throttle at zero").count(), 1, "{}", view.serial);
        assert_eq!(bench.unsettled(), 0);
        // And the pack stands that: what it loses inside it at fifteen amperes leaves it
        // cool. Reckoned as a 9 V block, as every source once was, it burnt within two
        // seconds of full throttle, and the controller after it.
        let pack = doc.parts.iter().find(|part| part.name == "BT1").expect("the battery");
        let PartKind::Battery { ohms, .. } = pack.kind else {
            panic!("BT1 is a source");
        };
        let thermal = pack.kind.thermal().expect("a source warms");
        let warm = 25.0 + gives * gives * ohms * thermal.kelvin_per_watt;
        assert!(warm < thermal.rated_c, "the pack would be at {warm:.0} °C");
    }

    /// The battery is taken out of the drawing at full throttle. The controller and the
    /// motor go on as they were, and all that is left on the battery wires of the controller
    /// is its own regulator and the motor that runs out behind switches that have let go.
    /// A regulator fed through next to nothing was a thing the solver could not solve: it
    /// stood still at the moment the battery went, with 706 V the wrong way round on the
    /// wires, and for that the controller burnt.
    #[test]
    fn a_battery_taken_out_at_full_throttle_leaves_a_controller_that_is_off() {
        use crate::units::{BRUSHLESS_NOW, ESC_DOES, ESC_DRIVES, ESC_MINUS, ESC_OFF, ESC_PLUS};
        let named = |doc: &Doc, name: &str| doc.parts.iter().find(|part| part.name == name).unwrap_or_else(|| panic!("no part called {name}")).id;
        let mut doc = (find_any("brushless").expect("the circuit").build)();
        let (esc, motor, knob, battery) = (named(&doc, "U1"), named(&doc, "M1"), named(&doc, "RV1"), named(&doc, "BT1"));
        let full = PartKind::Potentiometer {
            ohms: 10_000.0,
            wiper: 1.0,
        };
        let mut bench = crate::live::Bench::new(&doc);
        bench.run(2.5);
        bench.change(knob, &full);
        bench.run(4.0);
        let turns = bench.shown(motor)[BRUSHLESS_NOW];
        assert!(bench.shown(esc)[ESC_DOES] == ESC_DRIVES && turns > 6000.0, "{turns} turns a minute");

        doc.parts.iter_mut().find(|part| part.id == knob).expect("the knob").kind = full;
        doc.remove_part(battery);
        let mut bench = bench.goes_on(&doc);
        assert!(bench.run_within(2.0, 60.0), "the solver is stuck at {} s: {:?}", bench.time(), bench.sim().stats());
        assert_eq!(bench.unsettled(), 0);
        let controller = doc.part(esc).expect("the controller");
        let across = bench.volts(controller.pin_pos(ESC_PLUS)) - bench.volts(controller.pin_pos(ESC_MINUS));
        assert!(across.abs() < 1.0, "{across} V on the battery wires, and no battery");
        let (does, turns) = (bench.shown(esc)[ESC_DOES], bench.shown(motor)[BRUSHLESS_NOW]);
        assert!(does == ESC_OFF && turns < 0.5 * 6000.0, "it does {does}, and the motor turns {turns} times a minute");
    }

    /// Two boards with a radio each, and no wire between them: what the knob of the first
    /// stands at is what the second makes of its light. The radios are spoken to by the
    /// sketches as they are, through a library that reads and writes their registers; each
    /// packet is answered; and a radio that is moved too far off is not heard any more.
    #[test]
    fn a_knob_is_sent_by_radio_and_a_light_follows_it() {
        use crate::units::{RADIO_AGAIN, RADIO_DOES, RADIO_LISTENS, RADIO_LOST, RADIO_SENDS, RADIO_SENT, RADIO_TAKEN, RADIO_VCC};
        let named = |doc: &Doc, name: &str| doc.parts.iter().find(|part| part.name == name).unwrap_or_else(|| panic!("no part called {name}")).id;
        let doc = (find_any("nrf-link").expect("the circuit").build)();
        let netlist = crate::netlist::Netlist::build(&doc);
        assert!(netlist.issues.is_empty(), "{:?}", netlist.issues);
        let (sender, listener, near, far) = (named(&doc, "A1"), named(&doc, "A2"), named(&doc, "RF1"), named(&doc, "RF2"));
        let mut bench = crate::live::Bench::new(&doc);
        bench.run(1.0);
        // Each radio answered its board, and has its 3.3 V.
        let (said, heard) = (bench.board(sender).serial, bench.board(listener).serial);
        assert!(said.contains("Sending the knob on channel 76") && !said.contains("no answer"), "{said}");
        assert!(heard.contains("Listening on channel 76"), "{heard}");
        for radio in [near, far] {
            let supply = bench.volts(doc.part(radio).unwrap().pin_pos(RADIO_VCC));
            assert!((supply - 3.3).abs() < 0.05, "{supply} V at a radio");
        }
        // The knob stands at 35 hundredths: 358 of 1023, give or take what the converter does.
        let line = heard.lines().rev().find(|line| line.starts_with("From radio 1: knob ")).unwrap_or_else(|| panic!("{heard}"));
        let knob: f64 = line["From radio 1: knob ".len()..].split(',').next().unwrap().parse().unwrap();
        assert!((knob - 358.0).abs() < 6.0, "{line}");
        assert!(line.ends_with(", 0 lost before it"), "{line}");
        // Every packet was sent once and answered, and the other radio has taken each.
        let (there, here) = (bench.shown(near), bench.shown(far));
        assert_eq!((there[RADIO_DOES], here[RADIO_DOES]), (RADIO_SENDS, RADIO_LISTENS));
        assert!(there[RADIO_SENT] >= 7.0 && there[RADIO_LOST] == 0.0 && there[RADIO_AGAIN] == 0.0, "{there:?}");
        assert!((here[RADIO_TAKEN] - there[RADIO_SENT]).abs() <= 1.0, "{here:?} {there:?}");
        assert!(said.matches(", answered").count() >= 7, "{said}");
        // The one that listens takes what its sheet says for a million bits a second.
        let takes = bench.amps(far, RADIO_VCC);
        assert!((takes - 13.1e-3).abs() < 0.3e-3, "the radio that listens takes {takes} A");
        // Sixty metres off, at this speed and this power, it is not heard: every packet
        // is sent sixteen times and given up, and the light of the other board goes out.
        bench.set_unit(far, &[60.0, 1.0]);
        bench.run(1.0);
        let (said, heard) = (bench.board(sender).serial, bench.board(listener).serial);
        assert!(said.lines().last().is_some_and(|line| line.ends_with(", no answer")), "{said}");
        assert!(heard.contains("Nothing for half a second: the link is down."), "{heard}");
        // Fifteen times again for each that is given up, and no more: the one it is at
        // may be some tries in.
        let there = bench.shown(near);
        assert!(there[RADIO_LOST] >= 5.0 && there[RADIO_AGAIN] >= 15.0 * there[RADIO_LOST] && there[RADIO_AGAIN] < 15.0 * (there[RADIO_LOST] + 1.0), "{there:?}");
        // Thirty metres off it is heard again.
        bench.set_unit(far, &[30.0, 1.0]);
        bench.run(1.0);
        let said = bench.board(sender).serial;
        assert!(said.lines().last().is_some_and(|line| line.ends_with(", answered")), "{said}");
        assert_eq!(bench.unsettled(), 0);
    }

    /// A helper for the bench, not a test: the same two boards with two programs that
    /// use the library RF24 in place of the ones that come with Kislap. That library is
    /// under the GPL, and a program made with it is not kept here: `KISLAP_TRY_RF24` names
    /// a folder with `send.hex` and `receive.hex`, as the Arduino IDE makes them of two
    /// sketches that call `radio.begin()`, `radio.write(..)` and `radio.read(..)` with
    /// the address "1Node". It prints what the two boards say.
    #[test]
    #[ignore = "it needs two programs made with the library RF24, named by hand"]
    fn the_library_rf24_speaks_to_the_same_radio() {
        let Some(folder) = std::env::var_os("KISLAP_TRY_RF24") else {
            println!("KISLAP_TRY_RF24 names no folder: there is nothing to try.");
            return;
        };
        let named = |doc: &Doc, name: &str| doc.parts.iter().find(|part| part.name == name).unwrap_or_else(|| panic!("no part called {name}")).id;
        let mut doc = (find_any("nrf-link").expect("the circuit").build)();
        let (sender, listener, far) = (named(&doc, "A1"), named(&doc, "A2"), named(&doc, "RF2"));
        for (board, file) in [(sender, "send.hex"), (listener, "receive.hex")] {
            let path = std::path::Path::new(&folder).join(file);
            let hex = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            if let Some(PartKind::Board { firmware, .. }) = doc.part_mut(board).map(|part| &mut part.kind) {
                firmware.name = file.to_owned();
                firmware.hex = Some(hex);
            }
        }
        let mut bench = crate::live::Bench::new(&doc);
        bench.run(1.0);
        println!("--- side by side, the sender:\n{}\n--- the listener:\n{}", bench.board(sender).serial, bench.board(listener).serial);
        println!("the radios: {:?} {:?}", bench.shown(named(&doc, "RF1")), bench.shown(far));
        bench.set_unit(far, &[60.0, 1.0]);
        bench.run(0.5);
        println!("--- sixty metres apart, the sender:\n{}", bench.board(sender).serial);
        println!("the radios: {:?} {:?}", bench.shown(named(&doc, "RF1")), bench.shown(far));
    }

    /// The four-wire bus made pin by pin. A sketch that asks a radio for its registers with
    /// digitalWrite and digitalRead alone gets what a library gets: first on the pins of
    /// the chip's own bus, which stays switched off, then on five other pins, with the
    /// same sketch compiled for those and the circuit wired to them.
    #[test]
    fn a_radio_answers_a_bus_that_a_sketch_makes_pin_by_pin() {
        use crate::doc::{Firmware, BOARD_PINS};
        let named = |doc: &Doc, name: &str| doc.parts.iter().find(|part| part.name == name).unwrap_or_else(|| panic!("no part called {name}")).id;
        let runs = |doc: &mut Doc, firmware: Firmware| {
            let board = named(doc, "A1");
            match &mut doc.part_mut(board).unwrap().kind {
                PartKind::Board { firmware: loaded, .. } => *loaded = firmware,
                other => panic!("{other:?} is no board"),
            }
            let mut bench = crate::live::Bench::new(doc);
            bench.run(0.6);
            assert_eq!(bench.unsettled(), 0);
            bench.board(board).serial
        };
        // What a new nRF24L01+ has in those registers, by its sheet, and the 76 written.
        let found = ["STATUS = 0x0E", "CONFIG = 0x08", "SETUP_AW = 0x03", "RF_CH = 0x02", "RF_CH, after 76 was written to it, = 0x4C", "The radio answers."];
        let mut doc = (find_any("nrf-link").expect("the circuit").build)();
        let said = runs(&mut doc, Firmware::built_in("spi-by-hand"));
        for line in found {
            assert!(said.lines().any(|said| said == line), "\"{line}\" is not among what it said:\n{said}");
        }

        // The five wires of the first radio are moved: the clock from pin 13 to pin 4,
        // data in from 12 to 6, data out from 11 to 5, the select wire from 10 to 7 and
        // the wire beside it from 9 to 8.
        let board = named(&doc, "A1");
        let at = doc.part(board).unwrap().pin_positions();
        let place = |pin: u8| BOARD_PINS.iter().position(|each| *each == Some(pin)).expect("a pin of the board");
        for (was, now) in [(13, 4), (12, 6), (11, 5), (10, 7), (9, 8)] {
            let (from, to) = (at[place(was)], at[place(now)]);
            let wire = doc.wires.iter_mut().find(|wire| wire.a == from || wire.b == from).unwrap_or_else(|| panic!("no wire at pin {was}"));
            if wire.a == from {
                wire.a = to;
            } else {
                wire.b = to;
            }
        }
        let netlist = crate::netlist::Netlist::build(&doc);
        assert!(netlist.issues.is_empty(), "{:?}", netlist.issues);
        let host = netlist.units.iter().find(|unit| unit.part == named(&doc, "RF1")).and_then(|unit| unit.host).expect("the radio is on the bus of no board");
        assert_eq!((host.bus, host.select, host.wire), ([4, 5, 6], Some(7), Some(8)));
        // The sketch for the pins of the chip's own bus finds nothing there now.
        let said = runs(&mut doc, Firmware::built_in("spi-by-hand"));
        assert!(said.contains("STATUS = 0x00") && said.contains("Nothing answers."), "{said}");
        // Compiled for the other five, it finds the radio as it did.
        let other = Firmware {
            name: "spi-by-hand, on other pins".to_owned(),
            hex: Some(include_str!("../../../assets/firmware/spi-by-hand/spi-by-hand.other.hex").to_owned()),
            source: None,
            files: Vec::new(),
        };
        let said = runs(&mut doc, other);
        for line in found {
            assert!(said.lines().any(|said| said == line), "on the other pins, \"{line}\" is not among what it said:\n{said}");
        }
    }

    /// The two-wire bus made pin by pin. A sketch that calls every address with pinMode
    /// and digitalRead alone is answered by the display and by nothing else, and what it
    /// then writes lights every point of the display.
    #[test]
    fn a_display_answers_a_bus_that_a_sketch_makes_pin_by_pin() {
        use crate::doc::Firmware;
        let named = |doc: &Doc, name: &str| doc.parts.iter().find(|part| part.name == name).unwrap_or_else(|| panic!("no part called {name}")).id;
        let mut doc = (find_any("display").expect("the circuit").build)();
        let board = named(&doc, "A1");
        match &mut doc.part_mut(board).unwrap().kind {
            PartKind::Board { firmware, .. } => *firmware = Firmware::built_in("i2c-by-hand"),
            other => panic!("{other:?} is no board"),
        }
        let mut bench = crate::live::Bench::new(&doc);
        bench.run(0.05);
        // The display is on the bus of this board, and the board keeps its picture.
        assert!(bench.board(board).pictures.first().is_some_and(|(_, on)| !on), "the display is lit before anything was said to it");
        bench.run(0.75);
        assert_eq!(bench.unsettled(), 0);
        let said = bench.board(board).serial;
        let answered: Vec<&str> = said.lines().filter(|line| line.ends_with(" answers.")).collect();
        assert_eq!(answered, ["0x3C answers."], "{said}");
        assert!(said.contains("A display there is lit now, every point of it."), "{said}");
        let (picture, on) = bench.board(board).pictures.first().cloned().expect("the picture of the display");
        assert!(on && picture.len() == 1024 && picture.iter().all(|byte| *byte == 0xFF), "on: {on}, and {} of its 1024 bytes are all lit", picture.iter().filter(|byte| **byte == 0xFF).count());
    }

    /// The buses made pin by pin on a board of the ESP32 family: three sketches of the tests,
    /// each compiled as the Arduino IDE compiles one, on three circuits that come with
    /// Kislap. A LoRa modem gives its version and takes a register, a motion sensor says
    /// who it is and is woken, and a display is lit, to digitalWrite and digitalRead alone.
    #[test]
    fn a_modem_a_sensor_and_a_display_answer_a_bus_that_an_esp32_makes_pin_by_pin() {
        const BY_FOUR_WIRES: &[u8] = include_bytes!("../../kislap-esp/tests/sketches/pins-spi/pins-spi.esp32c3.elf");
        const BY_TWO_WIRES: &[u8] = include_bytes!("../../kislap-esp/tests/sketches/pins-i2c/pins-i2c.esp32c3.elf");
        // A circuit with the first of its boards given a program: the circuit, the bench
        // after so many seconds, and what the board has said.
        let runs = |circuit: &str, program: &[u8], seconds: f64| {
            let mut doc = (find_any(circuit).expect("the circuit").build)();
            let board = doc.parts.iter().find(|part| matches!(part.kind, PartKind::Esp { .. })).expect("a board of the family").id;
            match &mut doc.part_mut(board).unwrap().kind {
                PartKind::Esp { board: name, firmware, .. } => {
                    assert!(name.contains("C3"), "{name}: the programs of this test are compiled for an ESP32-C3");
                    *firmware = crate::doc::Firmware {
                        name: "a bus by hand".to_owned(),
                        hex: Some(crate::firmware::to_text(program)),
                        source: None,
                        files: Vec::new(),
                    };
                }
                other => panic!("{other:?} is no board"),
            }
            let mut bench = crate::live::Bench::new(&doc);
            bench.run(seconds);
            assert_eq!(bench.unsettled(), 0);
            let said = bench.esp(board).serial;
            (doc, bench, said)
        };
        let has = |said: &str, lines: &[&str]| {
            for line in lines {
                assert!(said.lines().any(|said| said.trim() == *line), "\"{line}\" is not among what it said:\n{said}");
            }
        };
        let answered = |said: &str| said.lines().filter(|line| line.starts_with("answers:")).count();

        // The modem: its version is 0x12 by its sheet, and a register keeps what is written.
        let (_, _, said) = runs("lora-link", BY_FOUR_WIRES, 0.5);
        has(&said, &["version 0x12", "sync word 0x34", "sync word 0x12", "done"]);

        // The sensor: it is 0x68, it sleeps when it is new (bit 6 of register 0x6B), and
        // it is woken by a nought written there.
        let (_, _, said) = runs("esp-motion", BY_TWO_WIRES, 0.6);
        has(&said, &["answers: 0x68", "who am I: 0x68", "asleep: 0x40", "awake: 0x00", "who, and the next: 0x68", "done"]);
        assert_eq!(answered(&said), 1, "{said}");

        // The display: it answers at 0x3C and nothing else does, and it is lit.
        let (doc, mut bench, said) = runs("esp-oled", BY_TWO_WIRES, 0.6);
        has(&said, &["answers: 0x3C", "lit", "done"]);
        assert_eq!(answered(&said), 1, "{said}");
        let display = doc.parts.iter().find(|part| matches!(part.kind, PartKind::Oled)).expect("the display").id;
        let (picture, on) = bench.display(display);
        assert!(on && picture.iter().all(|byte| *byte == 0xFF), "on: {on}, and {} of its {} bytes are all lit", picture.iter().filter(|byte| **byte == 0xFF).count(), picture.len());
    }

    /// Two boards of the ESP32 family with a LoRa modem each. A line of text goes from the
    /// one to the other through the library as it is; what the second says of its strength
    /// is what the way leaves of it; too far off for the spreading factor it is not read;
    /// and with the highest spreading factor on both ends it is, at eight times the time.
    #[test]
    fn a_line_is_sent_by_lora_and_a_higher_spreading_factor_reaches_further() {
        use crate::units::{RADIO_DOES, RADIO_LISTENS, RADIO_SENT, RADIO_TAKEN, RADIO_VCC};
        let named = |doc: &Doc, name: &str| doc.parts.iter().find(|part| part.name == name).unwrap_or_else(|| panic!("no part called {name}")).id;
        let doc = (find_any("lora-link").expect("the circuit").build)();
        let netlist = crate::netlist::Netlist::build(&doc);
        assert!(netlist.issues.is_empty(), "{:?}", netlist.issues);
        let (sender, listener, near, far) = (named(&doc, "U1"), named(&doc, "U2"), named(&doc, "RF1"), named(&doc, "RF2"));
        // What the listener says of each packet, its two lines as one.
        let lines = |bench: &mut crate::live::Bench| {
            let said = bench.esp(listener).serial;
            let all: Vec<&str> = said.lines().collect();
            all.iter()
                .enumerate()
                .filter(|(_, line)| line.starts_with("\"reading "))
                .map(|(index, line)| format!("{line} {}", all.get(index + 1).map_or("", |next| next.trim())))
                .collect::<Vec<_>>()
        };
        let mut bench = crate::live::Bench::new(&doc);
        // The light of the board that sends is on its fourth pin, GPIO 8, and is lit while
        // that pin is low: it is looked at every five thousandths of a second.
        let light = doc.part(sender).unwrap().pin_pos(3);
        let mut lit = 0u32;
        bench.watch(3.0, 600, |bench| lit += u32::from(bench.volts(light) < 0.5));
        // Two lines went out in that time, and the light was lit while each was in the air.
        assert!((15..=19).contains(&lit), "the light was seen lit {lit} times");
        // The modems answered their boards, are on the 3.3 V of the boards, and the first
        // line is over: ten bytes are 41 ms in the air at a spreading factor of 7.
        let (said, heard) = (bench.esp(sender).serial, bench.esp(listener).serial);
        assert!(said.contains("Spreading factor 7") && !said.contains("does not answer"), "{said}");
        assert!(heard.contains("Listening with a spreading factor of 7"), "{heard}");
        let supply = bench.volts(doc.part(far).unwrap().pin_pos(RADIO_VCC));
        assert!((supply - 3.3).abs() < 0.1, "{supply} V at the radio");
        let took: f64 = said.lines().find(|line| line.starts_with("Sent reading 0: ")).unwrap_or_else(|| panic!("{said}"))["Sent reading 0: ".len()..].split(' ').next().unwrap().parse().unwrap();
        assert!((41.0..=45.0).contains(&took), "{took} ms");
        // Side by side it comes in strong: 17 dBm less the 25 dB of the first metre.
        let first = lines(&mut bench);
        assert!(first.first().is_some_and(|line| line == "\"reading 0\" came in at -8 dBm, 12.00 dB against the noise."), "{heard}");
        assert_eq!((bench.shown(far)[RADIO_DOES], bench.shown(far)[RADIO_TAKEN]), (RADIO_LISTENS, bench.shown(near)[RADIO_SENT]));
        // Three kilometres off, near the ground: -102 dBm, still well over the noise.
        bench.set_unit(far, &[3000.0, 1.0]);
        bench.run(2.5);
        let then = lines(&mut bench);
        assert!(then.len() > first.len() && then.last().is_some_and(|line| line.ends_with(" came in at -102 dBm, 12.00 dB against the noise.")), "{then:?}");
        // Thirty kilometres off it is 12 dB under the noise, and a spreading factor of 7
        // reads no further than 7.5 dB under it: nothing comes. Antennas ten metres up
        // are 4 km behind each other's horizon there, and the curve of the earth takes a
        // sixth of a decibel more than the place does: 12.25 dB under, as the modem
        // counts it, in quarters.
        bench.set_unit(far, &[30_000.0, 1.0]);
        bench.run(4.5);
        assert_eq!(lines(&mut bench).len(), then.len());
        // Both knobs to the top: a spreading factor of 12 reads 20 dB under the noise.
        // The line takes a second now, and comes in.
        for knob in ["RV1", "RV2"] {
            bench.change(named(&doc, knob), &PartKind::Potentiometer { ohms: 10_000.0, wiper: 1.0 });
        }
        bench.run(7.0);
        let (said, heard) = (bench.esp(sender).serial, bench.esp(listener).serial);
        assert!(said.contains("Spreading factor 12") && heard.contains("Listening with a spreading factor of 12"), "{said}\n{heard}");
        let last = lines(&mut bench);
        assert!(last.len() > then.len() && last.last().is_some_and(|line| line.ends_with(" came in at -117 dBm, -12.25 dB against the noise.")), "{last:?}");
        let slow: f64 = said.lines().rev().find(|line| line.starts_with("Sent reading ")).and_then(|line| line.split(": ").nth(1)?.split(' ').next()?.parse().ok()).unwrap_or(0.0);
        assert!((990.0..=1200.0).contains(&slow), "{slow} ms");
        // Eighteen kilometres along and twenty-four to the side are thirty kilometres too.
        bench.set_unit(far, &[18_000.0, 1.0, 24_000.0]);
        bench.run(3.0);
        let aside = lines(&mut bench);
        assert!(aside.len() > last.len() && aside.last().is_some_and(|line| line.ends_with(" came in at -117 dBm, -12.25 dB against the noise.")), "{aside:?}");
        // Sixty kilometres off under an open sky, antennas ten metres up are 34 km behind
        // each other's horizon: the earth takes 50 dB, and nothing comes.
        bench.set_unit(near, &[0.0, 0.0]);
        bench.set_unit(far, &[60_000.0, 0.0]);
        bench.run(3.0);
        assert_eq!(lines(&mut bench).len(), aside.len());
        // On masts of a hundred metres they see each other for 82 km: the earth takes
        // 2.4 dB of the 17 dBm less the 121 dB of the way, and the line comes in at
        // -106 dBm, 11 dB over the noise.
        bench.set_unit(near, &[0.0, 0.0, 0.0, 100.0]);
        bench.set_unit(far, &[60_000.0, 0.0, 0.0, 100.0]);
        bench.run(3.0);
        let high = lines(&mut bench);
        let over: f64 = high.last().and_then(|line| line.split("dBm, ").nth(1)?.split(' ').next()?.parse().ok()).unwrap_or(f64::NAN);
        assert!(high.len() > aside.len() && high.last().is_some_and(|line| line.contains(" came in at -106 dBm, ")) && (10.5..=11.25).contains(&over), "{high:?}");
        assert_eq!(bench.unsettled(), 0);
    }

    /// Every circuit that comes with Kislap, run for a good while: a thousand divisions
    /// of its scope, four seconds of its own time at the most, and no further than three
    /// hundred thousand steps of the solver, so that it is the same run on every computer.
    /// A circuit that does well for a moment may still go wrong later (the blinker once
    /// stopped after 12.8 s): in all that time the solver finds every step, and nothing
    /// in the circuit takes a voltage no circuit has.
    #[test]
    fn no_circuit_goes_wrong_in_a_good_while() {
        /// The steps of the solver after which a circuit has been run for long enough.
        const ENOUGH_STEPS: u64 = 300_000;
        /// In how many pieces the while is run, to look at the count between them.
        const PIECES: usize = 40;
        for example in &EXAMPLES {
            let doc = (example.build)();
            let span = (1000.0 * doc.timebase).min(4.0);
            let mut bench = crate::live::Bench::new(&doc);
            for _ in 0..PIECES {
                if bench.sim().stats().steps >= ENOUGH_STEPS {
                    break;
                }
                bench.run(span / PIECES as f64);
            }
            let stats = bench.sim().stats();
            assert_eq!(
                stats.nonconverged, 0,
                "{}: the solver gave up on {} step(s) of {} in {:.4} s of the circuit",
                example.id, stats.nonconverged, stats.steps, bench.time()
            );
            let wild: Vec<(usize, f64)> = (1..bench.sim().node_count())
                .map(|node| (node, bench.sim().node_voltage(node)))
                .filter(|(_, volts)| !volts.is_finite() || volts.abs() > 1e4)
                .collect();
            assert!(wild.is_empty(), "{}: after {:.4} s there are nodes at {wild:?}", example.id, bench.time());
        }
    }

    #[test]
    fn the_blinker_keeps_blinking() {
        // It once stopped after 12.8 s of its own time: one guess of Newton's method gave a
        // matrix that could not be solved, and that was taken for the circuit's fault.
        let doc = blinker();
        let netlist = Netlist::build(&doc);
        for dt_max in [doc.timebase / 25.0, doc.timebase / 100.0, 1e-3] {
            let options = SimOptions {
                dt_max,
                ..SimOptions::checked()
            };
            let mut sim = Simulator::new(&netlist.circuit, options).unwrap();
            sim.run_until(40.0, 50_000_000)
                .unwrap_or_else(|error| panic!("with steps of {dt_max} s: {error}"));
        }
    }

    /// The frequency of the tone at the earphone of the radio, with its capacitor turned to
    /// `turn`, and how large that tone is, peak to peak.
    fn received(turn: f64) -> (f64, f64) {
        let mut doc = radio();
        for part in &mut doc.parts {
            if let PartKind::VarCap { turn: shaft, .. } = &mut part.kind {
                *shaft = turn;
            }
        }
        let netlist = Netlist::build(&doc);
        let earphone = netlist.node_at(P::new(20, -4)).unwrap();
        let mut sim = Simulator::new(
            &netlist.circuit,
            SimOptions {
                dt_max: doc.timebase / 25.0,
                ..SimOptions::checked()
            },
        )
        .unwrap();
        sim.run_until(3e-3, 5_000_000).unwrap();
        let mut samples: Vec<(f64, f64)> = Vec::new();
        while sim.time() < 9e-3 {
            sim.step().unwrap();
            samples.push((sim.time(), sim.node_voltage(earphone)));
        }
        let low = samples.iter().map(|sample| sample.1).fold(f64::INFINITY, f64::min);
        let high = samples.iter().map(|sample| sample.1).fold(f64::NEG_INFINITY, f64::max);
        let middle = 0.5 * (low + high);
        // Upward crossings of the middle, with some room so that ripple is not counted.
        let room = 0.15 * (high - low);
        let mut rises = Vec::new();
        let mut below = true;
        for (time, volts) in &samples {
            if below && *volts > middle + room {
                rises.push(*time);
                below = false;
            } else if !below && *volts < middle - room {
                below = true;
            }
        }
        let hertz = if rises.len() >= 2 {
            (rises.len() - 1) as f64 / (rises[rises.len() - 1] - rises[0])
        } else {
            0.0
        };
        (hertz, high - low)
    }

    #[test]
    fn the_radio_receives_the_station_it_is_tuned_to() {
        // Tuned to 600 kHz, the tone at the earphone is that station's 1 kHz.
        let (hertz, swing) = received(tuned_to(600e3));
        assert!((hertz - 1000.0).abs() < 40.0, "tone {hertz} Hz");
        assert!(swing > 0.15, "the tone is only {swing} V");
        // Tuned to 1 MHz, it is the other station's 2.5 kHz.
        let (hertz, swing) = received(tuned_to(1e6));
        assert!((hertz - 2500.0).abs() < 100.0, "tone {hertz} Hz");
        assert!(swing > 0.1, "the tone is only {swing} V");
        // The example opens tuned to the first station.
        assert!((tuned_to(600e3) - 0.87).abs() < 0.01);
    }

    #[test]
    fn the_blinker_blinks() {
        let doc = blinker();
        let netlist = Netlist::build(&doc);
        let collector = netlist.node_at(P::new(-6, 4)).unwrap();
        let mut sim = Simulator::new(
            &netlist.circuit,
            SimOptions {
                dt_max: doc.timebase / 25.0,
                ..SimOptions::checked()
            },
        )
        .unwrap();
        let mut rises = Vec::new();
        let mut was_high = false;
        while sim.time() < 3.0 {
            sim.step().unwrap();
            let high = sim.node_voltage(collector) > 4.0;
            if high && !was_high {
                rises.push(sim.time());
            }
            was_high = high;
        }
        assert!(rises.len() >= 3, "{} flashes in 3 s", rises.len());
        let period = (rises[rises.len() - 1] - rises[1]) / (rises.len() - 2) as f64;
        assert!((0.4..0.9).contains(&period), "period {period} s");
    }

    #[test]
    fn the_inverting_amplifier_inverts_and_amplifies() {
        let doc = inverting_amplifier();
        let netlist = Netlist::build(&doc);
        let output = netlist.node_at(P::new(18, 0)).unwrap();
        let mut sim = Simulator::new(
            &netlist.circuit,
            SimOptions {
                dt_max: doc.timebase / 25.0,
                ..SimOptions::checked()
            },
        )
        .unwrap();
        sim.run_until(2e-3, 1_000_000).unwrap();
        let mut peak: f64 = 0.0;
        while sim.time() < 4e-3 {
            sim.step().unwrap();
            peak = peak.max(sim.node_voltage(output).abs());
        }
        // 0.5 V times 10 kΩ / (1 kΩ + 50 Ω of the generator).
        assert!((peak - 4.76).abs() < 0.1, "output amplitude {peak} V");
    }
}
