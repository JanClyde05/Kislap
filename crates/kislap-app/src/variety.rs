//! The kinds a part comes in, as a list to choose from: every part that has kinds.
//!
//! A resistor is carbon film or metal film; a capacitor ceramic, film, electrolytic or
//! tantalum; a diode a 1N4148 or a 1N5819; an op-amp an LM741 or an LM358. The panel of a
//! part shows the kind it is and offers the others (`inspector.rs`), and its tile on the
//! left says how many there are. A choice gives the whole part back, with whatever else has
//! to change with its kind: a tantalum has a plus and a minus, a coil of another make has
//! another wire.

use crate::doc::{CapKind, CoilKind, LedColor, OpAmpType, PartKind, ResKind};
use crate::library;

/// One kind of a part: its name, what sets it apart, and the part as that kind.
pub struct Kind {
    pub name: String,
    pub about: String,
    pub part: PartKind,
}

/// The value of a list that is nearest to what there was, and not under it if it can be
/// helped: a capacitor of 25 V that becomes a tantalum becomes one of 25 V, not of 16.
fn nearest(wanted: f64, sold: &[f64]) -> f64 {
    sold.iter()
        .copied()
        .find(|value| *value >= wanted - 1e-9)
        .or_else(|| sold.last().copied())
        .unwrap_or(wanted)
}

/// The sources of steady voltage there are to choose from: what each is called, what is to
/// be known of it, its voltage, and the resistance it has inside, which is what makes its
/// voltage sag when much is drawn from it.
pub const SUPPLIES: [(&str, &str, f64, f64); 18] = [
    ("9 V battery (PP3)", "Alkaline, about 500 mAh, with 1.5 Ω inside: for milliamperes. At 300 mA it is empty within the hour.", 9.0, 1.5),
    ("AA cell", "Alkaline: 1.5 V new and 1 V when it is done, 2500 mAh.", 1.5, 0.15),
    ("Two AA cells", "3 V new: the least a red LED and a chip of 3.3 V get by on.", 3.0, 0.3),
    ("Four AA cells", "6 V new: a holder of four, for motors and for a regulator of 5 V with little headroom.", 6.0, 0.6),
    ("AAA cell", "Alkaline: 1.5 V and 1000 mAh, with more inside it than an AA.", 1.5, 0.25),
    ("NiMH AA cell", "Rechargeable: 1.2 V, 2000 mAh, and so little inside that it gives amperes.", 1.2, 0.03),
    ("Coin cell CR2032", "3 V, 220 mAh, and 15 Ω inside: milliamperes only. A radio that takes 100 mA pulls it down to half.", 3.0, 15.0),
    ("Li-ion 18650", "3.7 V on its label: 4.2 V full, 3.0 V empty, 2500 mAh, tens of amperes. It needs a protection circuit.", 3.7, 0.05),
    ("LiPo cell", "3.7 V on its label, 4.2 V full: flat and light, for what is carried or flies.", 3.7, 0.08),
    ("Two Li-ion cells", "The holder of two 18650 cells that robot kits come with: 7.4 V on its label, 8.4 V full, and amperes without sagging.", 7.4, 0.1),
    ("LiPo, two cells", "A pack for what flies: 7.4 V on its label, 8.4 V full and 6 V empty, 1500 mAh, and so little inside that it gives 30 A.", 7.4, 0.04),
    ("LiPo, three cells", "The pack of a first drone, 2200 mAh: 11.1 V on its label, 12.6 V full, and spoilt below 9 V. It gives 40 A and more, and burns what shorts it.", 11.1, 0.03),
    ("Lead-acid 12 V", "A battery of a motorcycle or an emergency light: 7 Ah, and hundreds of amperes into a short.", 12.0, 0.02),
    ("USB port, 5 V", "5 V from a computer, which gives half an ampere, or from a charger, which gives two.", 5.0, 0.25),
    ("5 V supply", "A regulated 5 V: what logic chips and an Arduino run on.", 5.0, 0.1),
    ("3.3 V supply", "A regulated 3.3 V: what an ESP32 and most sensors run on.", 3.3, 0.1),
    ("12 V adapter", "A wall adapter of 12 V and an ampere or two.", 12.0, 0.2),
    ("Bench supply", "Any voltage, held steady whatever is drawn: set it below.", 0.0, 0.01),
];

/// The beads there are, by their ohms at 100 MHz.
pub const BEADS: [f64; 6] = [30.0, 80.0, 120.0, 220.0, 600.0, 1000.0];

/// What the kinds of this part are called together, and the kinds. Nothing for a part that
/// comes in one kind only.
pub fn kinds_of(part: &PartKind) -> Option<(&'static str, Vec<Kind>)> {
    let kind = |name: &str, about: &str, part: PartKind| Kind {
        name: name.to_owned(),
        about: about.to_owned(),
        part,
    };
    Some(match part {
        PartKind::Resistor { ohms, watts, .. } => (
            "What it is made of",
            ResKind::ALL
                .iter()
                .map(|make| {
                    kind(
                        make.name(),
                        make.about(),
                        PartKind::Resistor {
                            ohms: *ohms,
                            watts: nearest(*watts, make.watts()),
                            make: *make,
                        },
                    )
                })
                .collect(),
        ),
        PartKind::Capacitor { farads, polarized, volts, .. } => (
            "What it is made of",
            CapKind::ALL
                .iter()
                .map(|make| {
                    kind(
                        make.name(),
                        make.about(),
                        PartKind::Capacitor {
                            farads: *farads,
                            polarized: make.polarized().unwrap_or(*polarized),
                            volts: nearest(*volts, make.volts()),
                            make: *make,
                        },
                    )
                })
                .collect(),
        ),
        PartKind::Inductor { henries, ohms, make: now } => (
            "How it is made",
            CoilKind::ALL
                .iter()
                .map(|make| {
                    // A bead is told by its ohms at 100 MHz; coming from a coil it is the
                    // usual one of 80 Ω, and going back to a coil it is 10 µH.
                    let henries = match (*now == CoilKind::Bead, *make == CoilKind::Bead) {
                        (false, true) => CoilKind::bead_henries(80.0),
                        (true, false) => 10e-6,
                        _ => *henries,
                    };
                    let ohms = if *make == *now { *ohms } else { make.wire_ohms(henries) };
                    kind(make.name(), make.about(), PartKind::Inductor { henries, ohms, make: *make })
                })
                .collect(),
        ),
        PartKind::Diode { .. } => (
            "Part number",
            library::DIODES
                .iter()
                .map(|spec| kind(spec.number, spec.about, PartKind::diode(spec.number)))
                .collect(),
        ),
        PartKind::Npn { .. } | PartKind::Pnp { .. } => {
            let npn = matches!(part, PartKind::Npn { .. });
            (
                "Part number",
                library::BJTS
                    .iter()
                    .filter(|spec| spec.npn == npn)
                    .map(|spec| {
                        let part = if npn { PartKind::npn(spec.number) } else { PartKind::pnp(spec.number) };
                        kind(spec.number, spec.about, part)
                    })
                    .collect(),
            )
        }
        PartKind::Nmos { .. } | PartKind::Pmos { .. } => {
            let n_channel = matches!(part, PartKind::Nmos { .. });
            (
                "Part number",
                library::MOSFETS
                    .iter()
                    .filter(|spec| spec.n_channel == n_channel)
                    .map(|spec| {
                        let part = if n_channel { PartKind::nmos(spec.number) } else { PartKind::pmos(spec.number) };
                        kind(spec.number, spec.about, part)
                    })
                    .collect(),
            )
        }
        PartKind::Zener { .. } => (
            "Part number",
            library::ZENERS
                .iter()
                .map(|(volts, number)| {
                    let name = format!("{number}  {}", kislap_sim::format_si(*volts, "V"));
                    kind(&name, "", PartKind::Zener { volts: *volts })
                })
                .collect(),
        ),
        PartKind::OpAmp { .. } => (
            "Part number",
            OpAmpType::ALL
                .iter()
                .map(|model| kind(model.name(), model.about(), PartKind::OpAmp { model: *model }))
                .collect(),
        ),
        PartKind::Battery { volts, ohms } => {
            let named = SUPPLIES.iter().any(|supply| supply.2 != 0.0 && (supply.2, supply.3) == (*volts, *ohms));
            (
                "What supplies it",
                SUPPLIES
                    .iter()
                    .map(|(name, about, sold_volts, sold_ohms)| {
                        let part = if *sold_volts == 0.0 {
                            // The last is whatever voltage is set: the source as it is, if
                            // it is none of the others.
                            PartKind::Battery {
                                volts: *volts,
                                ohms: if named { *sold_ohms } else { *ohms },
                            }
                        } else {
                            PartKind::Battery {
                                volts: *sold_volts,
                                ohms: *sold_ohms,
                            }
                        };
                        kind(name, about, part)
                    })
                    .collect(),
            )
        }
        PartKind::Unit { number, .. } => {
            // Every part of its family whose pins are where its own are: one takes the
            // place of another without a wire being moved.
            let def = crate::units::def(number);
            let places = |def: &crate::units::UnitDef| def.pins().iter().map(|pin| (pin.x, pin.y)).collect::<Vec<_>>();
            let here = places(def);
            (
                "Part number",
                crate::units::UNITS
                    .iter()
                    .filter(|other| other.family() == def.family() && places(other) == here)
                    .map(|other| kind(other.number, other.about, PartKind::unit(other.number)))
                    .collect(),
            )
        }
        PartKind::Led { .. } => (
            "Colour",
            LedColor::ALL
                .iter()
                .map(|color| {
                    let about = format!("Lights at about {}.", kislap_sim::format_si(color.forward_volts(), "V"));
                    kind(color.name(), &about, PartKind::Led { color: *color })
                })
                .collect(),
        ),
        _ => return None,
    })
}

/// Which of its kinds a part is: its place in the list of [`kinds_of`].
pub fn chosen(part: &PartKind, kinds: &[Kind]) -> usize {
    let same = |other: &PartKind| match (part, other) {
        (PartKind::Resistor { make: a, .. }, PartKind::Resistor { make: b, .. }) => a == b,
        (PartKind::Capacitor { make: a, .. }, PartKind::Capacitor { make: b, .. }) => a == b,
        (PartKind::Inductor { make: a, .. }, PartKind::Inductor { make: b, .. }) => a == b,
        (PartKind::Diode { part: a }, PartKind::Diode { part: b })
        | (PartKind::Npn { part: a }, PartKind::Npn { part: b })
        | (PartKind::Pnp { part: a }, PartKind::Pnp { part: b })
        | (PartKind::Nmos { part: a }, PartKind::Nmos { part: b })
        | (PartKind::Pmos { part: a }, PartKind::Pmos { part: b })
        | (PartKind::Unit { number: a, .. }, PartKind::Unit { number: b, .. }) => a.eq_ignore_ascii_case(b),
        (PartKind::Zener { volts: a }, PartKind::Zener { volts: b }) => (a - b).abs() < 0.05,
        (a, b) => a == b,
    };
    kinds.iter().position(|kind| same(&kind.part)).unwrap_or(0)
}

/// How many kinds a part comes in: for its tile.
pub fn count(part: &PartKind) -> usize {
    kinds_of(part).map_or(0, |(_, kinds)| kinds.len())
}

/// The kinds of the passive parts whose name holds what is typed: a search for "tantalum"
/// or "metal film" finds the part of that kind.
pub fn matches(wanted: &str) -> Vec<(PartKind, &'static str)> {
    let mut found = Vec::new();
    if wanted.len() < 3 {
        return found;
    }
    let holds = |name: &str| name.to_lowercase().contains(wanted);
    for make in CapKind::ALL {
        if holds(make.name()) && make != CapKind::Plain {
            let (least, most) = make.range();
            let farads = (least * most).sqrt();
            // A round value in the middle of what the kind is made in.
            let farads = 10f64.powf(farads.log10().round());
            found.push((
                PartKind::Capacitor {
                    farads,
                    polarized: make.polarized().unwrap_or(false),
                    volts: nearest(16.0, make.volts()),
                    make,
                },
                make.name(),
            ));
        }
    }
    for make in ResKind::ALL {
        if holds(make.name()) {
            let ohms = if make == ResKind::Shunt { 0.1 } else { 1000.0 };
            found.push((PartKind::Resistor { ohms, watts: make.watts()[0].max(0.25), make }, make.name()));
        }
    }
    for make in CoilKind::ALL {
        if holds(make.name()) && make != CoilKind::Plain {
            let henries = match make {
                CoilKind::Bead => CoilKind::bead_henries(80.0),
                CoilKind::Chip => 2.4e-9,
                CoilKind::AirCore => 100e-9,
                CoilKind::Shielded | CoilKind::Toroid => 10e-6,
                _ => 100e-6,
            };
            found.push((PartKind::Inductor { henries, ohms: make.wire_ohms(henries), make }, make.name()));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_every_part_can_be_chosen_and_is_then_the_one_chosen() {
        let parts = [
            PartKind::Resistor { ohms: 470.0, watts: 0.25, make: ResKind::default() },
            PartKind::Capacitor { farads: 10e-6, polarized: false, volts: 25.0, make: CapKind::default() },
            PartKind::Inductor { henries: 1e-3, ohms: 2.0, make: CoilKind::default() },
            PartKind::diode("1N4148"),
            PartKind::npn("2N3904"),
            PartKind::pnp("2N3906"),
            PartKind::nmos("2N7000"),
            PartKind::pmos("BS250"),
            PartKind::Zener { volts: 5.1 },
            PartKind::OpAmp { model: OpAmpType::Lm741 },
            PartKind::Led { color: LedColor::Red },
        ];
        for part in parts {
            let (title, kinds) = kinds_of(&part).expect("it has kinds");
            assert!(!title.is_empty() && kinds.len() >= 2, "{part:?}");
            for (place, kind) in kinds.iter().enumerate() {
                assert!(!kind.name.is_empty());
                let (_, again) = kinds_of(&kind.part).expect("a kind of it has the same kinds");
                assert_eq!(chosen(&kind.part, &again), place, "{} of {part:?}", kind.name);
                // It still is a part the simulation can take.
                assert!(kind.part.device(1, false, false).is_some(), "{}", kind.name);
            }
        }
        assert!(kinds_of(&PartKind::Ground).is_none());
    }

    #[test]
    fn a_source_is_one_of_those_that_are_sold_or_a_bench_supply() {
        // Every source of the list is itself when it is chosen.
        let (title, kinds) = kinds_of(&PartKind::Battery { volts: 9.0, ohms: 1.5 }).unwrap();
        assert_eq!(title, "What supplies it");
        assert_eq!(kinds.len(), SUPPLIES.len());
        assert_eq!(kinds[chosen(&PartKind::Battery { volts: 9.0, ohms: 1.5 }, &kinds)].name, "9 V battery (PP3)");
        for kind in &kinds[..kinds.len() - 1] {
            let (_, again) = kinds_of(&kind.part).unwrap();
            assert_eq!(again[chosen(&kind.part, &again)].name, kind.name);
        }
        // A voltage of one's own is a bench supply, and stays what it was set to.
        let odd = PartKind::Battery { volts: 7.3, ohms: 0.4 };
        let (_, kinds) = kinds_of(&odd).unwrap();
        let place = chosen(&odd, &kinds);
        assert_eq!(kinds[place].name, "Bench supply");
        assert_eq!(kinds[place].part, odd);
        // From a battery to the bench supply: its voltage stays, and it no longer sags.
        let (_, kinds) = kinds_of(&PartKind::Battery { volts: 9.0, ohms: 1.5 }).unwrap();
        assert_eq!(kinds.last().unwrap().part, PartKind::Battery { volts: 9.0, ohms: 0.01 });
    }

    #[test]
    fn a_kind_brings_what_belongs_to_it() {
        let ceramic = PartKind::Capacitor { farads: 10e-6, polarized: false, volts: 50.0, make: CapKind::CeramicX7r };
        let (_, kinds) = kinds_of(&ceramic).unwrap();
        let tantalum = kinds.iter().find(|kind| kind.name == "Tantalum").unwrap();
        // It has a plus and a minus, and is not sold for 50 V.
        assert_eq!(tantalum.part, PartKind::Capacitor { farads: 10e-6, polarized: true, volts: 35.0, make: CapKind::Tantalum });
        let coil = PartKind::Inductor { henries: 100e-6, ohms: 0.0, make: CoilKind::Plain };
        let (_, kinds) = kinds_of(&coil).unwrap();
        let PartKind::Inductor { henries, ohms, make } = kinds.iter().find(|kind| kind.name == "Ferrite bead").unwrap().part.clone() else {
            panic!("a bead is a coil");
        };
        assert_eq!(make, CoilKind::Bead);
        assert!((CoilKind::bead_ohms(henries) - 80.0).abs() < 1e-6 && ohms > 0.0);
        // What is typed finds a kind.
        assert!(matches("tantalum").iter().any(|(_, name)| *name == "Tantalum"));
        assert!(matches("metal film").iter().any(|(_, name)| *name == "Metal film"));
        assert!(matches("bead").iter().any(|(_, name)| *name == "Ferrite bead"));
        assert!(matches("x").is_empty());
    }
}
