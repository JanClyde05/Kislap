//! What of Kislap is open to everybody, and what is for the members of the Arcade Club.
//!
//! There is one Kislap, and everybody may have it. What the first one that was handed out
//! (0.1.0) held is open to all, with every fault that was found since mended. What was made
//! after it (the ESP32 family with its radio and its pages, the parts that are several
//! devices, and what comes next) is for the members of the Arcade Club of JIECEP - CSU: a
//! member signs in once (`club.rs`), and it is open on that computer.
//!
//! What is open to everybody is written down here by name, the tiles of the palette and the
//! circuits that come with Kislap: nothing gets to be open by being added elsewhere and
//! forgotten here. What is not open is not hidden. It is shown with a lock on it, and a
//! press on it leads to the page where a member signs in.
//!
//! Whether somebody is signed in is one thing known to the whole program, kept here. In
//! the tests of the program itself it is so unless `KISLAP_GUEST` is set: they try
//! everything there is.

use crate::doc::{Doc, PartKind};
use std::sync::atomic::{AtomicU8, Ordering};

/// 0: not said yet. 1: nobody is signed in. 2: a member is.
static MEMBER: AtomicU8 = AtomicU8::new(0);

/// Says whether a member of the club is signed in, from here on.
pub fn set_member(member: bool) {
    MEMBER.store(if member { 2 } else { 1 }, Ordering::Relaxed);
}

/// Whether a member of the club is signed in: everything is open then.
pub fn club() -> bool {
    match MEMBER.load(Ordering::Relaxed) {
        0 => {
            let member = cfg!(test) && std::env::var_os("KISLAP_GUEST").is_none();
            set_member(member);
            member
        }
        said => said == 2,
    }
}

/// The version of Kislap.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Who it is open to just now, beside its version in the About window.
pub fn name() -> &'static str {
    if club() {
        "with the Arcade Club signed in"
    } else {
        "as it is open to everybody"
    }
}

/// What a member has that others do not, in a sentence.
pub const FOR_MEMBERS: &str = "The ESP32 family with its Wi-Fi, web pages, WebSockets and MQTT, regulators, timers, relays, transformers, motors, servos, steppers, brushless motors, radios on a bus (nRF24L01+ and LoRa), cells and batteries that run down, labels that join wires by name and fifty-eight more tiles of parts, forty-one more circuits to open, and forty-two lessons that begin with them.";

/// How many of the lessons to watch begin with a circuit of the club, as FOR_MEMBERS says.
#[cfg(test)]
const CLUB_LESSONS: usize = 42;

/// The tiles of the palette that are open to everybody: those of 0.1.0, by the names on them.
pub const PUBLIC_TILES: [&str; 45] = [
    "9 V battery",
    "5 V supply",
    "3.3 V supply",
    "Generator",
    "Radio signal",
    "Ground",
    "Resistor",
    "Potentiometer",
    "Capacitor",
    "Electrolytic",
    "Variable cap",
    "Inductor",
    "Diode",
    "Rectifier",
    "Schottky",
    "Germanium",
    "Zener",
    "LED",
    "NPN",
    "PNP",
    "Power NPN",
    "N-MOSFET",
    "P-MOSFET",
    "Power MOSFET",
    "Op-amp",
    "Light sensor",
    "Thermistor",
    "Arduino Nano",
    "OLED display",
    "Infrared sensor",
    "ATtiny85",
    "PIC16F877A",
    "PIC16F84A",
    "PICkit 3",
    "Programming seat",
    "mikroProg",
    "Crystal",
    "Active buzzer",
    "Passive buzzer",
    "SMD active",
    "SMD passive",
    "Switch",
    "Push button",
    "Voltmeter",
    "Ammeter",
];

/// The circuits that are open to everybody, by their names: those of 0.1.0, and what
/// has been drawn since out of nothing but the parts of 0.1.0. The lock follows the
/// parts: a circuit that holds nothing of the club has nothing to be locked for, and a
/// member's file of it opens for everybody anyway. A test below holds both ways.
pub const PUBLIC_EXAMPLES: [&str; 27] = [
    "led", "divider", "blink", "blinker", "rc", "rectifier", "opamp", "rlc", "radio", "heat", "night", "thermo", "button", "knob", "dusk", "display", "voltmeter", "ir", "counter", "tiny", "pic", "pic84", "icsp", "tone",
    "bell",
    // Two of 0.1.17 that are made of nothing but the parts of 0.1.0.
    "touch", "water",
];

/// Whether a kind of part is one that is open to everybody. A board of the ESP32 family is
/// not, nor is a part that is several devices (a regulator, a 555, a relay ...), nor a
/// label that joins wires by a name: those came after 0.1.0.
fn public_part(kind: &PartKind) -> bool {
    !matches!(kind, PartKind::Esp { .. } | PartKind::Unit { .. } | PartKind::Label { .. })
}

/// Whether a tile of the palette is open to whoever sits here.
pub fn has_tile(kind: &PartKind, name: &str) -> bool {
    club() || (PUBLIC_TILES.contains(&name) && public_part(kind))
}

/// Whether a part found by its number, when it is searched for, is open.
pub fn has_part(kind: &PartKind) -> bool {
    club() || public_part(kind)
}

/// Whether a circuit that comes with Kislap is open.
pub fn has_example(id: &str) -> bool {
    club() || PUBLIC_EXAMPLES.contains(&id)
}

/// Whether a lesson is one of the Arcade Club, whoever sits here: it begins with a circuit
/// that is the club's, and so it cannot be watched without that circuit.
pub fn club_lesson(tour: &crate::tour::Tour) -> bool {
    matches!(tour.start, crate::tour::Start::Example(id) if !PUBLIC_EXAMPLES.contains(&id))
}

/// Whether a lesson is open to whoever sits here.
pub fn has_lesson(tour: &crate::tour::Tour) -> bool {
    club() || !club_lesson(tour)
}

/// Why a circuit cannot be opened, when it cannot: it holds parts that are the club's, and
/// nobody is signed in.
pub fn refuses(doc: &Doc) -> Option<String> {
    if club() {
        return None;
    }
    let strange: Vec<&str> = doc.parts.iter().filter(|part| !public_part(&part.kind)).map(|part| part.name.as_str()).collect();
    match strange.as_slice() {
        [] => None,
        [one] => Some(format!("That circuit has a part that is for the members of the club ({one}). Sign in, and open it again.")),
        many => Some(format!(
            "That circuit has {} parts that are for the members of the club ({} and others). Sign in, and open it again.",
            many.len(),
            many[0]
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_open_to_everybody_is_named_part_by_part() {
        // Every circuit and every tile it names is one that there is.
        for id in PUBLIC_EXAMPLES {
            assert!(crate::examples::EXAMPLES.iter().any(|example| example.id == id), "no circuit called {id}");
        }
        let tiles: Vec<(PartKind, &str)> = crate::app::catalog().into_iter().flat_map(|(_, tiles)| tiles).collect();
        for name in PUBLIC_TILES {
            let (kind, _) = tiles.iter().find(|(_, tile)| *tile == name).unwrap_or_else(|| panic!("no tile called {name}"));
            assert!(public_part(kind), "{name} is a part of the club");
        }
        // None of those circuits holds a part of the club: each opens for everybody.
        for id in PUBLIC_EXAMPLES {
            let doc = (crate::examples::find_any(id).expect("the circuit").build)();
            assert!(doc.parts.iter().all(|part| public_part(&part.kind)), "{id} holds a part of the club");
        }
        // And every other circuit that comes with Kislap holds one: nothing of 0.1.0 was
        // left out by mistake.
        for example in &crate::examples::EXAMPLES {
            if !PUBLIC_EXAMPLES.contains(&example.id) {
                let doc = (example.build)();
                assert!(doc.parts.iter().any(|part| !public_part(&part.kind)), "{} could be open to everybody", example.id);
            }
        }
        // A lesson that begins with a circuit of the club is the club's, and carries a lock
        // where nobody is signed in. Every other lesson can be watched by everybody: what it
        // opens and what it picks from the palette on its way is open to all.
        let mut club_lessons = 0;
        for tour in crate::tour::TOURS.iter() {
            if club_lesson(tour) {
                club_lessons += 1;
                continue;
            }
            for step in tour.steps {
                for command in crate::script::parse(step.act).expect("a lesson is written in commands") {
                    match command {
                        crate::script::Command::Example(id) => {
                            assert!(PUBLIC_EXAMPLES.contains(&id.as_str()), "the lesson {} opens the circuit {id}", tour.id);
                        }
                        crate::script::Command::Pick(title) => {
                            assert!(PUBLIC_TILES.contains(&title.as_str()), "the lesson {} picks the tile {title}", tour.id);
                        }
                        _ => {}
                    }
                }
            }
        }
        assert_eq!(club_lessons, CLUB_LESSONS, "FOR_MEMBERS says how many lessons are the club's");
        // What is said to be for members is what there is.
        let club_tiles = tiles.iter().filter(|(kind, name)| !(PUBLIC_TILES.contains(name) && public_part(kind))).count();
        assert_eq!((club_tiles, crate::examples::EXAMPLES.len() - PUBLIC_EXAMPLES.len()), (58, 41), "FOR_MEMBERS says fifty-eight tiles and forty-one circuits");
    }

    #[test]
    fn a_circuit_with_a_part_of_the_club_is_told_from_one_without() {
        let blink = (crate::examples::find_any("esp-blink").expect("the circuit").build)();
        assert!(blink.parts.iter().any(|part| !public_part(&part.kind)));
        let led = (crate::examples::find_any("led").expect("the circuit").build)();
        assert!(led.parts.iter().all(|part| public_part(&part.kind)));
        // Signed in, as the tests are unless they are told otherwise, everything opens.
        if club() {
            assert_eq!(refuses(&blink), None);
            assert!(has_example("esp-socket") && has_tile(&PartKind::unit("NE555"), "555 timer"));
        } else {
            assert!(refuses(&blink).is_some_and(|why| why.contains("members of the club")));
            assert!(!has_example("esp-socket") && !has_tile(&PartKind::unit("NE555"), "555 timer"));
            assert_eq!(refuses(&led), None);
        }
    }
}
