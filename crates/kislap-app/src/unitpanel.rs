//! The formulas of the parts of `units.rs`, as cards of the panel on the right: each with
//! the numbers of the part, and of the circuit where the circuit has them.

use crate::app::App;
use crate::doc::PartKind;
// What these cards say, they say with the figures of the circuit as it runs: every
// sentence here is one that keeps its place while those change.
use crate::inspector::{card, formula, live_faint as faint, live_note as note};
use crate::mathfmt::{frac, sqrt, sub, sup, t};
use crate::symbols::PartLive;
use crate::units::{self, Model, UnitDef};
use egui::Ui;
use kislap_sim::{format_reading, format_si};

impl App {
    /// The part with two legs that joins two nets, if there is exactly that between them.
    fn joins(&self, a: usize, b: usize) -> Option<&PartKind> {
        self.doc.parts.iter().find_map(|part| {
            let pins = part.pin_positions();
            if pins.len() != 2 {
                return None;
            }
            let first = *self.netlist.point_net.get(&pins[0])?;
            let second = *self.netlist.point_net.get(&pins[1])?;
            ((first, second) == (a, b) || (first, second) == (b, a)).then_some(&part.kind)
        })
    }

    /// The resistors and the capacitor that time a 555 of the circuit, when it is wired as
    /// one of its two usual circuits: (RA, RB, C). RB is nothing in the one-shot.
    fn timing_of(&self, name: &str) -> Option<(f64, Option<f64>, f64)> {
        let part = self.doc.parts.iter().find(|part| part.name == name)?;
        let link = self.netlist.units.iter().find(|link| link.part == part.id)?;
        let net = |pin: usize| link.nets.get(pin).copied();
        let (supply, ground) = (net(units::TIMER_VCC)?, net(units::TIMER_GND)?);
        let (drain, threshold) = (net(units::TIMER_DISCH)?, net(units::TIMER_THRES)?);
        let ohms = |a: usize, b: usize| match self.joins(a, b) {
            Some(PartKind::Resistor { ohms, .. }) => Some(*ohms),
            Some(PartKind::Potentiometer { ohms, .. }) => Some(*ohms),
            _ => None,
        };
        let farads = match self.joins(threshold, ground) {
            Some(PartKind::Capacitor { farads, .. }) => *farads,
            _ => return None,
        };
        let first = ohms(supply, drain)?;
        if drain == threshold {
            return Some((first, None, farads));
        }
        Some((first, Some(ohms(drain, threshold)?), farads))
    }

    /// What the simulation shows of a radio on the four-wire bus, by its part.
    pub(crate) fn radio_view(&self, id: crate::doc::PartId) -> Option<&crate::radiolive::RadioView> {
        let index = self.netlist.units.iter().position(|link| link.part == id)?;
        self.snap.radios.get(index)?.as_ref()
    }

    /// The cards of a radio: what its link has to spend and how far that reaches, what a
    /// packet is and how long it is in the air, and what the radio is set to just now.
    fn radio_cards(&self, ui: &mut Ui, name: &str, chip: units::Radios) {
        use crate::radiolive::Detail;
        use kislap_esp::radios;
        let spec = chip.spec();
        let view = self.doc.parts.iter().find(|part| part.name == name).and_then(|part| self.radio_view(part.id));
        let set = self.doc.parts.iter().find(|part| part.name == name).and_then(|part| match &part.kind {
            PartKind::Unit { set, .. } => Some(units::radio_set(set)),
            _ => None,
        });
        let stands = set.unwrap_or_else(|| units::radio_set(&[]));
        let (where_it_is, exponent) = units::RADIO_PLACES[stands.place];
        let dbm = |value: f64| format!("{value:.0} dBm");
        let far = |metres: f64| format_si(metres, "m");
        card(ui, "What a link has to spend", |ui| {
            formula(ui, vec![sub("P", "there"), t("="), sub("P", "sent"), t("+"), sub("G", "1"), t("+"), sub("G", "2"), t("−"), sub("L", "way")]);
            formula(ui, vec![sub("L", "way"), t("= 20 log"), frac(vec![t("4π f")], vec![t("c")]), t("+ 10 n log d")]);
            note(
                ui,
                "What is sent, in dBm, plus what the two antennas add, less what the way takes, is what arrives. The way takes what empty space takes over the first metre, and then ten times n decibels for every tenfold of the distance: n is 2 in empty space and more wherever there is ground, houses or walls.",
            );
            let aside = if stands.across == 0.0 { String::new() } else { format!(" along and {} to the side", far(stands.across)) };
            note(
                ui,
                format!("This one stands at {}{aside}, its antenna {} up, and its place is \"{}\": n = {exponent}.", far(stands.metres), far(stands.high), where_it_is.to_lowercase()),
            );
            match view {
                Some(view) => {
                    let first = radios::path_loss(1.0, exponent, view.hertz);
                    note(
                        ui,
                        format!(
                            "Now: it sends {} and reads down to {}, with an antenna of {:.0} dB at each end. That is {:.0} dB to spend, of which the first metre takes {first:.0} dB: another like it hears it {} away.",
                            dbm(view.dbm),
                            dbm(view.least),
                            view.place.gain,
                            view.dbm - view.least + 2.0 * view.place.gain,
                            far(view.reach())
                        ),
                    );
                    // Whether it is the earth that ends the link there, and not the place.
                    if view.reaches().1 {
                        note(
                            ui,
                            format!(
                                "It is the curve of the earth that stops it there, and not the place: by n = {exponent} alone it would be heard {} away. Antennas higher up are heard further.",
                                far(view.reach_of_the_place())
                            ),
                        );
                    }
                    if let Some((strength, _)) = view.heard {
                        let spare = strength - view.least;
                        note(
                            ui,
                            if spare >= 0.0 {
                                format!("The last packet that passed it was {} here: {spare:.0} dB more than it needs.", dbm(strength))
                            } else {
                                format!("The last packet that passed it was {} here: {:.0} dB less than it needs.", dbm(strength), -spare)
                            },
                        );
                    }
                }
                None => faint(ui, "Run the circuit, and the figures of this radio stand here."),
            }
        });
        card(ui, "As far as the earth lets it", |ui| {
            formula(ui, vec![sub("d", "sight"), t("="), sqrt(vec![t("2 a"), sub("h", "1")]), t("+"), sqrt(vec![t("2 a"), sub("h", "2")])]);
            note(
                ui,
                "Over smooth ground two antennas see each other that far: h is how high each one is, and a is the radius of the earth as a wave finds it, 8495 km, four thirds of what it has, since the air bends a wave a little round the curve. Well inside that the earth takes nothing. Nearer the horizon the ground comes into the way and takes more and more, and behind the horizon it takes some 6 dB more for every ten kilometres at 433 MHz, and 11 dB at 2.4 GHz. The way takes whichever is more: this, or what the place takes.",
            );
            note(
                ui,
                format!("Its antenna is {} up: it sees another as high {} away.", far(stands.high), far(radios::sight(stands.high, stands.high))),
            );
        });
        if spec.lora {
            card(ui, "Slower reaches further", |ui| {
                formula(ui, vec![t("N = −168 dBm + 10 log BW")]);
                formula(ui, vec![sub("P", "least"), t("= N +"), sub("SNR", "SF")]);
                formula(ui, vec![sub("T", "symbol"), t("="), frac(vec![sup("2", "SF")], vec![t("BW")])]);
                note(
                    ui,
                    "The noise in a hertz is -174 dBm, its receiver adds 6 dB to that, and a band of BW hertz lets in that many times more: that is N. A chirp is found below that noise: 7.5 dB below at a spreading factor of 7, and 2.5 dB further for each step up to 12. Each step also doubles the time a symbol takes, so what reaches further is longer in the air.",
                );
                match view.map(|view| (&view.detail, view)) {
                    Some((Detail::Lora { is_lora, spreading, width, coding, preamble, sync, checks, boosted, air, above, strength }, view)) => {
                        if !is_lora {
                            note(ui, "Now: it is set to be the other kind of modem, which Kislap does not have. A sketch sets it to LoRa while it sleeps.");
                            return;
                        }
                        let symbol = radios::lora_symbol(*spreading, *width);
                        let rate = f64::from(*spreading) * 4.0 / f64::from(coding + 4) / symbol;
                        note(
                            ui,
                            format!(
                                "Now: {:.1} MHz, a spreading factor of {spreading} in {}, coded 4/{}. A symbol takes {}, which is {} of data, and the noise is {}: it reads down to {}.",
                                view.hertz / 1e6,
                                format_si(*width, "Hz"),
                                coding + 4,
                                format_si(symbol, "s"),
                                format_si(rate, "bit/s"),
                                dbm(radios::lora_floor(*width)),
                                dbm(view.least)
                            ),
                        );
                        note(
                            ui,
                            format!(
                                "Its packets have {preamble} chirps of preamble, the sync word 0x{sync:02X}{}. The one it last made up is {} in the air.",
                                if *checks { " and a check" } else { " and no check" },
                                format_si(*air, "s")
                            ),
                        );
                        if !boosted {
                            note(ui, "It is set to send through the output that this board does not wire to its antenna: next to nothing leaves it. A sketch chooses the boosted one.");
                        }
                        if view.tally.received > 0 {
                            note(
                                ui,
                                format!(
                                    "The last packet it took: {above:+.1} dB against the noise, and {strength:.0} dBm as the usual sum makes it from its register. Below the noise that register holds the noise."
                                ),
                            );
                        }
                    }
                    _ => faint(ui, "Run the circuit, and what a sketch has set it to stands here."),
                }
            });
        } else {
            card(ui, "A packet, and its answer", |ui| {
                formula(ui, vec![sub("T", "air"), t("="), frac(vec![t("8 + 8 A + 9 + 8 N + 8 C")], vec![t("bits a second")])]);
                note(
                    ui,
                    "A byte of preamble, an address of A bytes, nine bits that number the packet, N bytes that it carries and C bytes of check. The other end answers 130 µs after the last bit, with a packet that carries nothing. The sender waits for that, sends again if it does not come, and gives up after as many tries as it is set to.",
                );
                match view.map(|view| (&view.detail, view)) {
                    Some((Detail::Nrf { channel, rate, sends_to, pipes, wait, tries, observed, waiting, check, air, listens }, view)) => {
                        let written = |address: &[u8]| {
                            if address.iter().all(|byte| byte.is_ascii_graphic()) {
                                format!("\"{}\"", String::from_utf8_lossy(address))
                            } else {
                                address.iter().map(|byte| format!("{byte:02X}")).collect::<Vec<_>>().join(" ")
                            }
                        };
                        note(
                            ui,
                            format!(
                                "Now: channel {channel}, which is {:.0} MHz, at {}, with {check} byte{} of check. A packet of 32 bytes is {} in the air.",
                                view.hertz / 1e6,
                                format_si(f64::from(*rate), "bit/s"),
                                if *check == 1 { "" } else { "s" },
                                format_si(*air, "s")
                            ),
                        );
                        if *listens {
                            let heard: Vec<String> = pipes.iter().map(|(pipe, address)| format!("{} on pipe {pipe}", written(address))).collect();
                            note(
                                ui,
                                format!(
                                    "It listens for {}, and has {} waiting to be read.",
                                    if heard.is_empty() { "nothing, as no pipe is open".to_owned() } else { heard.join(", ") },
                                    waiting.1
                                ),
                            );
                        } else {
                            note(
                                ui,
                                format!(
                                    "It sends to {}, waits {} for the answer and tries {tries} times more. Its last packet was sent again {} time{}; {} given up since the channel was set.",
                                    written(sends_to),
                                    format_si(*wait, "s"),
                                    observed.0,
                                    if observed.0 == 1 { "" } else { "s" },
                                    observed.1
                                ),
                            );
                            let answer = radios::NRF_SETTLES + (8.0 + 8.0 * sends_to.len() as f64 + 9.0 + 8.0 * f64::from(*check)) / f64::from(*rate);
                            if answer > *wait {
                                note(ui, format!("An answer needs {} at this speed, and it waits only {}: every answer comes too late. A sketch sets a longer wait.", format_si(answer, "s"), format_si(*wait, "s")));
                            }
                        }
                    }
                    _ => faint(ui, "Run the circuit, and what a sketch has set it to stands here."),
                }
            });
        }
        card(ui, "What it takes", |ui| {
            let high = if spec.boost.0 > 0.0 { "115 mA while it sends and 45 mA while it listens" } else if spec.lora { "87 mA while it sends at 17 dBm and 11.5 mA while it listens" } else { "11.3 mA while it sends and 13.5 mA while it listens" };
            note(
                ui,
                format!("{high}, for the thousandths of a second that takes, and next to nothing between. What feeds it has to give that without sagging: a capacitor right at its pins carries the moment."),
            );
            if let Some(view) = view {
                note(ui, format!("Now: {}.", format_reading(view.amps, "A")));
            }
        });
    }

    pub(crate) fn unit_cards(&self, ui: &mut Ui, name: &str, def: &UnitDef, live: Option<&PartLive>) {
        // What a part is made for is written as on the part; what is read off it while it
        // runs, with all three of its digits whatever they are, so that the line it stands
        // in is as long in one look as in the next.
        let v = |value: f64| format_si(value, "V");
        let a = |value: f64| format_si(value, "A");
        let read_v = |value: f64| format_reading(value, "V");
        let read_a = |value: f64| format_reading(value, "A");
        let volts = |pin: usize| live.map(|live| f64::from(live.volts[pin]));
        let amps = |pin: usize| live.map(|live| f64::from(live.amps[pin]));
        match def.model {
            Model::Regulator { volts: rated, dropout, own, negative, adjustable, enable, .. } => {
                let sign = if negative { -1.0 } else { 1.0 };
                if adjustable {
                    card(ui, "Two resistors set it", |ui| {
                        formula(
                            ui,
                            vec![sub("V", "OUT"), t("= 1.25 V × (1 +"), frac(vec![sub("R", "2")], vec![sub("R", "1")]), t(")")],
                        );
                        note(
                            ui,
                            "It holds 1.25 V between OUT and ADJ. R1 goes between those two legs, usually 240 Ω, so that 5 mA always flows; R2 goes from ADJ to ground and carries the same 5 mA. For 5 V: R2 = 240 Ω × (5 / 1.25 − 1) = 720 Ω.",
                        );
                    });
                } else {
                    card(ui, "What it needs", |ui| {
                        formula(ui, vec![sub("V", "IN"), t("≥"), sub("V", "OUT"), t("+"), sub("V", "headroom")]);
                        note(
                            ui,
                            format!(
                                "{} at OUT needs {} or more at IN. With less it does not regulate: its output is simply its input less {}.",
                                v(sign * rated),
                                v(sign * (rated + dropout)),
                                v(dropout)
                            ),
                        );
                    });
                }
                card(ui, "What it turns into heat", |ui| {
                    formula(ui, vec![t("P = ("), sub("V", "IN"), t("−"), sub("V", "OUT"), t(") × I")]);
                    if let (Some(input), Some(output), Some(reference), Some(into_out)) = (volts(units::REG_IN), volts(units::REG_OUT), volts(units::REG_REF), amps(units::REG_OUT)) {
                        let (input, output, passes) = (sign * (input - reference), sign * (output - reference), -sign * into_out);
                        if passes > 1e-6 {
                            note(
                                ui,
                                format!(
                                    "Now: ({} − {}) × {} = {}, and {} × {} for itself: {} in all.",
                                    read_v(input),
                                    read_v(output),
                                    read_a(passes),
                                    format_reading((input - output) * passes, "W"),
                                    read_v(input),
                                    a(own),
                                    format_reading((input - output) * passes + input * own, "W")
                                ),
                            );
                        }
                    }
                    if let Some(thermal) = def.thermal() {
                        note(
                            ui,
                            format!(
                                "Its case alone gets rid of heat at {:.0} °C for every watt: one watt is {:.0} °C. Past 150 °C it shuts itself down until it has cooled.",
                                thermal.kelvin_per_watt,
                                25.0 + thermal.kelvin_per_watt
                            ),
                        );
                    }
                    faint(ui, "A linear regulator burns the difference. From 12 V to 5 V it wastes more than it delivers: that is where a switching regulator is used.");
                });
                card(ui, "The capacitors beside it", |ui| {
                    note(
                        ui,
                        "One from IN to ground and one from OUT to ground, close to its legs. For a 78xx, 0.33 µF and 0.1 µF. A low-dropout one must have the capacitor its datasheet names at its output (10 µF or more for an 1117, 1 µF ceramic for the small ones), or the real part oscillates. Kislap's does not: that is one thing the bench will show you that this cannot.",
                    );
                });
                if enable {
                    card(ui, "Its enable leg", |ui| {
                        note(
                            ui,
                            "EN above 1.5 V switches it on; below 0.4 V it is off and draws next to nothing. A pin of a chip can switch a whole part of a board this way: a sensor that is powered only while it is read.",
                        );
                    });
                }
            }
            Model::Timer { .. } => {
                let timing = self.timing_of(name);
                card(ui, "Running by itself (astable)", |ui| {
                    formula(
                        ui,
                        vec![t("f ="), frac(vec![t("1.44")], vec![t("("), sub("R", "A"), t("+ 2"), sub("R", "B"), t(") × C")])],
                    );
                    note(
                        ui,
                        "RA from VCC to DISCH, RB from DISCH to THRES, TRIG joined to THRES, C from there to ground. C charges through both resistors up to two thirds of the supply, and empties through RB down to one third.",
                    );
                    if let Some((first, Some(second), farads)) = timing {
                        let hertz = 1.44 / ((first + 2.0 * second) * farads);
                        note(
                            ui,
                            format!(
                                "Here: 1.44 / (({} + 2 × {}) × {}) = {}. High for {}, low for {}: {:.0} % of the time high.",
                                format_si(first, "Ω"),
                                format_si(second, "Ω"),
                                format_si(farads, "F"),
                                format_si(hertz, "Hz"),
                                format_si(0.693 * (first + second) * farads, "s"),
                                format_si(0.693 * second * farads, "s"),
                                100.0 * (first + second) / (first + 2.0 * second)
                            ),
                        );
                    }
                });
                card(ui, "One pulse (monostable)", |ui| {
                    formula(ui, vec![t("t = 1.1 × R × C")]);
                    note(
                        ui,
                        "R from VCC to THRES and DISCH joined, C from there to ground. A short low pulse on TRIG starts it: the output goes high for t, however short the trigger.",
                    );
                    if let Some((first, None, farads)) = timing {
                        note(
                            ui,
                            format!("Here: 1.1 × {} × {} = {}.", format_si(first, "Ω"), format_si(farads, "F"), format_si(1.1 * first * farads, "s")),
                        );
                    }
                });
                card(ui, "Why thirds", |ui| {
                    note(
                        ui,
                        "Three equal resistors inside it divide the supply into thirds. One comparator watches TRIG against the lower third, another THRES against the upper, and a latch between them remembers. Because both thresholds follow the supply, the timing does not: a 555 keeps its time on a battery that is going flat.",
                    );
                });
            }
            Model::Comparator { open, sink, .. } => {
                card(ui, "It decides", |ui| {
                    formula(ui, vec![sub("V", "+"), t(">"), sub("V", "−"), t("→ high"), t("     "), sub("V", "+"), t("<"), sub("V", "−"), t("→ low")]);
                    note(
                        ui,
                        "It is an amplifier with nothing fed back: the smallest difference between its inputs sends its output all the way to one side. Put a fixed voltage on one input, from a divider, and what is to be watched on the other.",
                    );
                    if let (Some(plus), Some(minus)) = (volts(0), volts(1)) {
                        note(ui, format!("Now: IN+ is at {}, IN− at {}.", read_v(plus), read_v(minus)));
                    }
                });
                if open {
                    card(ui, "The resistor it needs", |ui| {
                        formula(ui, vec![sub("R", "pull"), t("≥"), frac(vec![sub("V", "supply")], vec![sub("I", "sink")])]);
                        note(
                            ui,
                            format!(
                                "Its output is a transistor to ground and nothing else: it can pull down, with up to {}, and cannot push up. A resistor from OUT to a supply makes the high level; 4.7 kΩ to 10 kΩ is usual. That supply may be another one than its own: this is how 12 V is made to talk to 5 V.",
                                a(sink)
                            ),
                        );
                    });
                }
                card(ui, "Keeping it from chattering", |ui| {
                    formula(ui, vec![t("ΔV ≈"), sub("V", "swing"), t("×"), frac(vec![sub("R", "1")], vec![sub("R", "1"), t("+"), sub("R", "2")])]);
                    note(
                        ui,
                        "A signal that hovers at the threshold makes the output flick back and forth. A large resistor R2 from OUT back to IN+, with R1 in the path of the signal, moves the threshold away each time the output changes: the gap is the hysteresis.",
                    );
                });
            }
            Model::Bridge { .. } => {
                card(ui, "What comes out", |ui| {
                    formula(ui, vec![sub("V", "peak"), t("= 1.414 ×"), sub("V", "RMS"), t("− 2 ×"), sub("V", "F")]);
                    note(
                        ui,
                        "A transformer is named by what a meter reads on it, and the peaks are 1.414 times higher. Two diodes of the bridge are in the path at every moment, a volt each at a load. From 12 V: 1.414 × 12 − 2 = 15 V at the peaks.",
                    );
                });
                card(ui, "Smoothing it", |ui| {
                    formula(ui, vec![t("ΔV ≈"), frac(vec![t("I")], vec![t("2 × f × C")])]);
                    note(
                        ui,
                        "A capacitor after the bridge is filled at each peak and emptied by the load between them: 120 times a second on a 60 Hz supply. 1000 µF and half an ampere: 0.5 / (2 × 60 × 0.001) = 4.2 V of ripple. A regulator after it needs the lowest point of that ripple to stay above its own need.",
                    );
                });
            }
            Model::Relay { volts: rated, ohms, .. } => {
                card(ui, "What its coil takes", |ui| {
                    formula(ui, vec![sub("I", "coil"), t("="), frac(vec![sub("V", "coil")], vec![sub("R", "coil")])]);
                    note(
                        ui,
                        format!(
                            "{} / {} = {}. A pin of a chip gives 20 mA at the most: the coil is switched with a transistor, the pin through 1 kΩ to its base, the coil between the supply and its collector.",
                            v(rated),
                            format_si(ohms, "Ω"),
                            a(rated / ohms)
                        ),
                    );
                });
                card(ui, "The diode across the coil", |ui| {
                    formula(ui, vec![t("V = L ×"), frac(vec![t("ΔI")], vec![t("Δt")])]);
                    note(
                        ui,
                        "A coil does not let its current stop. When the transistor opens, the coil drives its own end up to hundreds of volts to keep the current going, and that ends the transistor. A diode across the coil, its bar towards the plus, gives the current a way round until it has died away. Take the diode out here and watch the collector on the scope.",
                    );
                });
                card(ui, "Two circuits that never touch", |ui| {
                    note(
                        ui,
                        "COM rests on NC. While the coil is fed, the armature is pulled over and COM is on NO. Nothing of the coil's side reaches the contact's side: 5 V from a board switches a lamp on the mains.",
                    );
                });
            }
            Model::Transformer { .. } => {
                let (ratio, ..) = def.windings();
                card(ui, "Turns make the ratio", |ui| {
                    formula(
                        ui,
                        vec![frac(vec![sub("V", "S")], vec![sub("V", "P")]), t("="), frac(vec![sub("N", "S")], vec![sub("N", "P")]), t("     "), frac(vec![sub("I", "S")], vec![sub("I", "P")]), t("="), frac(vec![sub("N", "P")], vec![sub("N", "S")])],
                    );
                    note(
                        ui,
                        format!(
                            "{ratio:.1} turns on the first winding for each on the second: the voltage comes down by that, and the current goes up by it. What goes in is what comes out, less the heat in the wire.",
                        ),
                    );
                });
                card(ui, "Only what changes passes", |ui| {
                    note(
                        ui,
                        "The first winding makes a field in the iron, and only a field that changes makes a voltage in the second. A steady voltage passes for a moment, then nothing: and the first winding, which is only wire to a steady current, gets hot.",
                    );
                });
                card(ui, "What a meter reads, and the peak", |ui| {
                    formula(ui, vec![sub("V", "peak"), t("= 1.414 ×"), sub("V", "RMS")]);
                    note(ui, "A transformer of 12 V swings to 17 V each way. A rectifier and a capacitor after it charge to that peak, less the diodes.");
                });
            }
            Model::Jfet { idss, pinch, n_channel } => {
                let sign = if n_channel { 1.0 } else { -1.0 };
                card(ui, "The gate pinches the current", |ui| {
                    formula(
                        ui,
                        vec![sub("I", "D"), t("="), sub("I", "DSS"), t("× (1 −"), frac(vec![sub("V", "GS")], vec![sub("V", "P")]), sup(")", "2")],
                    );
                    note(
                        ui,
                        format!(
                            "With the gate on the source it passes all it can, {}. A gate voltage of {} shuts it. Half of that leaves a quarter of the current.",
                            a(idss),
                            v(-sign * pinch)
                        ),
                    );
                    if let (Some(gate), Some(source), Some(drain)) = (volts(1), volts(2), amps(0)) {
                        let held = sign * (gate - source);
                        let by_formula = idss * (1.0 - (held / -pinch)).clamp(0.0, 1.0).powi(2);
                        note(
                            ui,
                            format!(
                                "Now: VGS = {}, so {} × (1 − {:.2})² = {}. It passes {}.",
                                read_v(sign * held),
                                a(idss),
                                (held / -pinch).clamp(0.0, 1.0),
                                read_a(by_formula),
                                read_a(sign * drain)
                            ),
                        );
                    }
                });
                card(ui, "Biasing itself", |ui| {
                    formula(ui, vec![sub("R", "S"), t("="), frac(vec![t("|"), sub("V", "GS"), t("|")], vec![sub("I", "D")])]);
                    note(
                        ui,
                        "A resistor in the source lifts the source above the gate, which is held at ground through a large resistor: the more current, the more the gate is held back. The current settles where the two agree. Nothing flows into the gate, so the resistor on it can be a megohm.",
                    );
                });
            }
            Model::Darlington { gain, .. } => {
                card(ui, "Two gains multiplied", |ui| {
                    formula(ui, vec![sub("I", "C"), t("≈"), sub("β", "1"), t("×"), sub("β", "2"), t("×"), sub("I", "B")]);
                    note(
                        ui,
                        format!(
                            "What the first transistor passes is the base current of the second. Together their gain is about {gain:.0}: a milliampere into the base lets amperes through the collector.",
                        ),
                    );
                    if let (Some(collector), Some(base)) = (amps(0), amps(1)) {
                        if base.abs() > 1e-7 && collector.abs() > 1e-6 {
                            note(ui, format!("Now: {} in, {} through: {} times as much.", read_a(base.abs()), read_a(collector.abs()), crate::inspector::times(collector.abs() / base.abs())));
                        }
                    }
                });
                card(ui, "What it costs", |ui| {
                    formula(ui, vec![sub("R", "B"), t("="), frac(vec![sub("V", "drive"), t("− 1.3 V")], vec![sub("I", "B")])]);
                    note(
                        ui,
                        "Two junctions in a row at its base: 1.3 V before it conducts, not 0.65 V. And fully on it still has about 0.9 V across it, where a single transistor has 0.1 V and a MOSFET less: at 2 A that is 1.8 W, and it wants a heat sink. Where that heat matters, a MOSFET with a logic-level gate does the same work cold.",
                    );
                });
            }
            Model::Scr { gate, hold, .. } => {
                card(ui, "It stays on", |ui| {
                    note(
                        ui,
                        format!(
                            "{} into the gate, with the anode above the cathode, turns it on. After that the gate has nothing more to say: it conducts until the current through it falls below {}. On DC that means until something else breaks the loop. On AC it lets go by itself at the end of every half wave.",
                            a(gate),
                            a(hold)
                        ),
                    );
                });
                card(ui, "The resistor at its gate", |ui| {
                    formula(ui, vec![sub("R", "G"), t("≤"), frac(vec![sub("V", "drive"), t("− 0.8 V")], vec![sub("I", "GT")])]);
                    note(ui, format!("From 5 V: (5 − 0.8) / {} = {} at the most. A smaller one fires it more surely.", a(gate), format_si(4.2 / gate, "Ω")));
                });
            }
            Model::Triac { gate, .. } => {
                card(ui, "A switch for alternating current", |ui| {
                    note(
                        ui,
                        format!(
                            "{} at the gate, either way round, turns it on in whichever direction the current is going. It lets go each time the current passes through nothing, 120 times a second on a 60 Hz supply, and has to be fired again in the next half wave.",
                            a(gate)
                        ),
                    );
                });
                card(ui, "Dimming", |ui| {
                    formula(ui, vec![t("t ≈ R × C")]);
                    note(
                        ui,
                        "Fire it late in each half wave and the load gets only the rest of the wave. A resistor charges a capacitor; when the capacitor reaches the voltage of a DIAC, the DIAC dumps it into the gate. A larger resistor fires later: a dimmer lamp.",
                    );
                });
            }
            Model::Diac { volts: breaks } => {
                card(ui, "A trigger", |ui| {
                    note(
                        ui,
                        format!(
                            "It passes nothing until {} is across it, either way; then it gives way at once and the voltage across it drops by about 8 V. That sudden step is what the gate of a TRIAC wants: a sharp pulse, at the same point of every half wave.",
                            v(breaks)
                        ),
                    );
                });
            }
            Model::Opto { transfer } => {
                card(ui, "Light carries it across", |ui| {
                    formula(ui, vec![sub("I", "C"), t("= CTR ×"), sub("I", "F")]);
                    note(
                        ui,
                        format!(
                            "The current through the LED makes light; the light lets current through the transistor: {:.0} % of the LED's, if the circuit on that side lets it flow.",
                            100.0 * transfer
                        ),
                    );
                    if let (Some(lamp), Some(passes)) = (amps(0), amps(2)) {
                        if lamp > 1e-5 {
                            note(ui, format!("Now: {} in, {} out.", read_a(lamp), read_a(passes)));
                        }
                    }
                });
                card(ui, "Its two resistors", |ui| {
                    formula(ui, vec![sub("R", "LED"), t("="), frac(vec![sub("V", "drive"), t("− 1.2 V")], vec![sub("I", "F")])]);
                    note(
                        ui,
                        "The LED needs its series resistor: from 5 V, 330 Ω gives about 11 mA. The transistor needs a resistor to its supply, from which the output is taken: it is pulled low while the LED is lit.",
                    );
                });
                card(ui, "Why", |ui| {
                    note(
                        ui,
                        "Nothing but light joins the two sides. A board at 5 V reads a signal that rides on the mains, or switches something there, and a fault on one side cannot reach the other.",
                    );
                });
            }
            Model::Lamp { volts: rated, watts } => {
                let (hot, cold) = def.filament();
                card(ui, "Cold, it is nearly a short", |ui| {
                    formula(ui, vec![sub("R", "hot"), t("="), frac(vec![sup("V", "2")], vec![t("P")])]);
                    note(
                        ui,
                        format!(
                            "{}² / {} = {} while it glows. Cold, the same wire has about a twelfth of that, {}: for the first moment it takes {} and not {}. That rush is what blows lamps at the moment they are switched on.",
                            v(rated),
                            format_si(watts, "W"),
                            format_si(hot, "Ω"),
                            format_si(cold, "Ω"),
                            a(rated / cold),
                            a(rated / hot)
                        ),
                    );
                    if let Some(live) = live {
                        // As it is on average: on the mains it is a little more and a
                        // little less a hundred times a second.
                        let ohms = f64::from(live.unit[crate::units::LAMP_OHMS]);
                        if ohms > 0.0 {
                            note(ui, format!("Now its filament is {}.", format_reading(ohms, "Ω")));
                        }
                    }
                });
            }
            Model::Cell { amp_hours, most, .. } => {
                // How long so many hours are, said as a person says it.
                let lasting = |hours: f64| {
                    if hours >= 48.0 {
                        format!("{:.0} days", hours / 24.0)
                    } else if hours >= 1.0 {
                        format!("{hours:.1} hours")
                    } else {
                        format!("{:.0} minutes", 60.0 * hours)
                    }
                };
                card(ui, "What a load gets", |ui| {
                    formula(ui, vec![t("V = E − I × r")]);
                    let usual = 0.1 * most;
                    note(
                        ui,
                        format!(
                            "E is what it has with nothing drawn from it: {} full, {} empty. r is what is inside it: {} fresh, {} empty. It holds {}: at {} that is {}, for as long as the circuit still works on what is left of its voltage.",
                            v(def.cell_emf(1.0)),
                            v(def.cell_emf(0.0)),
                            format_si(def.cell_ohms(1.0), "Ω"),
                            format_si(def.cell_ohms(0.0), "Ω"),
                            format_si(amp_hours, "Ah"),
                            a(usual),
                            lasting(amp_hours / usual)
                        ),
                    );
                    if let Some(live) = live {
                        let left = f64::from(live.unit[crate::units::CELL_LEFT]);
                        let own = f64::from(live.unit[crate::units::CELL_EMF]);
                        let inside = f64::from(live.unit[crate::units::CELL_OHMS]);
                        let gives = f64::from(live.unit[crate::units::CELL_AMPS]);
                        if inside > 0.0 {
                            note(ui, format!("Now {:.0} % of it is left: E is {}, and r is {}.", 100.0 * left.max(0.0), read_v(own), format_reading(inside, "Ω")));
                        }
                        if left > 0.0 && gives > 1e-6 {
                            note(ui, format!("It gives {}. At that, what is left lasts {} on a bench.", read_a(gives), lasting(left * amp_hours / gives)));
                        }
                    }
                });
            }
            Model::Microphone { sensitivity, load, amps } => {
                let pascals = crate::units::pascals;
                card(ui, "From a sound to millivolts", |ui| {
                    formula(ui, vec![t("V = S × p,"), t("p = 20 µPa ×"), sup("10", "dB / 20")]);
                    note(
                        ui,
                        format!(
                            "Its sheet gives {} for a pascal of sound, across {}. Speech at arm's length is about 65 dB, which is {} of pressure: {} of signal. A clap is taken as {:.0} dB here: {}. That is why a microphone is followed by an amplifier.",
                            v(sensitivity),
                            format_si(load, "Ω"),
                            format_si(pascals(65.0), "Pa"),
                            v(sensitivity * pascals(65.0)),
                            crate::units::CLAP_DB,
                            v(sensitivity * pascals(crate::units::CLAP_DB))
                        ),
                    );
                    if let Some(live) = live {
                        let hears = f64::from(live.unit[crate::units::MIC_HEARS]);
                        if hears >= 1.0 {
                            note(
                                ui,
                                format!(
                                    "Now it hears {:.0} dB: {} of pressure, which is {} across {}.",
                                    hears,
                                    format_si(pascals(hears), "Pa"),
                                    v(sensitivity * pascals(hears)),
                                    format_si(load, "Ω")
                                ),
                            );
                        }
                    }
                });
                card(ui, "The resistor that feeds it", |ui| {
                    formula(ui, vec![sub("V", "capsule"), t("="), sub("V", "supply"), t("− I × R")]);
                    note(
                        ui,
                        format!(
                            "It takes {} whatever the resistor is. On 9 V through 10 kΩ that leaves {} on the capsule, and through 2.2 kΩ {}. It needs a volt or two to work, and the signal grows with the resistor.",
                            a(amps),
                            v(9.0 - amps * 10_000.0),
                            v(9.0 - amps * 2200.0)
                        ),
                    );
                });
            }
            Model::Fuse { amps: rated, slow } => {
                card(ui, "Choosing one", |ui| {
                    formula(ui, vec![sub("I", "fuse"), t("≈ 1.5 ×"), sub("I", "normal")]);
                    note(
                        ui,
                        format!(
                            "This one carries {} for ever and melts above it: {}. Choose the next size above one and a half times what the circuit draws when all is well. A fuse protects the wires and the supply from a fault; it is too slow to save a transistor.",
                            a(rated),
                            if slow {
                                "slowly, so that the rush of a motor or a transformer does not take it"
                            } else {
                                "within a second at twice its current"
                            }
                        ),
                    );
                });
            }
            Model::Motion { .. } => {
                let measured = live.filter(|live| live.unit[1] > 0.5).map(|live| [f64::from(live.unit[2]), f64::from(live.unit[3]), f64::from(live.unit[4])]);
                card(ui, "Counts into g", |ui| {
                    formula(ui, vec![t("a ="), frac(vec![t("counts")], vec![t("16 384")]), t("g")]);
                    match measured {
                        Some([_, _, z]) => note(
                            ui,
                            format!(
                                "Each axis is a number from −32 768 to 32 767, two bytes with the high one first. At ±2 g, 16 384 counts are one g. Z reads {z:+.3} g now: {:.0} counts. A real one is a few hundredths of a g off, each in its own way, and so is this one.",
                                z * 16384.0
                            ),
                        ),
                        None => note(
                            ui,
                            "Each axis is a number from −32 768 to 32 767, two bytes with the high one first. At ±2 g, 16 384 counts are one g; at ±4 g, 8192.",
                        ),
                    }
                });
                card(ui, "Which way is down", |ui| {
                    formula(ui, vec![t("tilt = atan2("), sub("a", "Y"), t(","), sub("a", "Z"), t(")")]);
                    match measured {
                        Some([x, y, z]) => note(
                            ui,
                            format!(
                                "At rest the only acceleration is gravity, one g, straight up out of the ground as the chip feels it. How it divides over the axes says how the chip is held. Now: X {x:+.2}, Y {y:+.2}, Z {z:+.2} g, so it is turned {:.0}° about X and {:.0}° about Y. The three together are {:.2} g.",
                                y.atan2(z).to_degrees(),
                                (-x).atan2((y * y + z * z).sqrt()).to_degrees(),
                                (x * x + y * y + z * z).sqrt()
                            ),
                        ),
                        None => note(
                            ui,
                            "At rest the only acceleration is gravity, one g. How it divides over the three axes says how the chip is held: flat, all of it is on Z.",
                        ),
                    }
                });
                card(ui, "How often it measures", |ui| {
                    formula(ui, vec![sub("f", "s"), t("="), frac(vec![t("1000 Hz")], vec![t("1 + SMPLRT_DIV")])]);
                    note(
                        ui,
                        "With its filter on it measures 1000 times a second, and keeps every (1 + n)th: 4 in register 0x19 gives 200 a second. Its clock is its own and is right to a hundredth, so 200 may be 198 or 202: count its samples against the board's clock to know.",
                    );
                });
                card(ui, "Talking to it", |ui| {
                    note(
                        ui,
                        "It is asleep when it gets power. Write 1 to register 0x6B to wake it; read 0x75 and it answers 0x68, which says it is there; read six bytes from 0x3B for the three accelerations. Wire.beginTransmission(0x68), Wire.write(register), Wire.endTransmission(false), Wire.requestFrom(0x68, 6).",
                    );
                });
            }
            Model::Motor { volts: rated, rpm, idle, stall, ratio, .. } => {
                let spec = def.motor();
                card(ui, "Why it takes less when it runs", |ui| {
                    formula(ui, vec![t("V ="), t("I × R"), t("+"), sub("V", "generated")]);
                    note(
                        ui,
                        format!(
                            "A motor that turns is a generator too: what it generates pushes back against what drives it, and grows with its speed. Free on {}, it generates {} of them at {rpm:.0} rpm, and only {} flows. Held still it generates nothing, and all {} drive current through the {} of its winding: {}.",
                            v(rated),
                            v(spec.free),
                            a(idle),
                            v(rated),
                            format_si(spec.ohms, "Ω"),
                            a(stall)
                        ),
                    );
                    if let (Some(plus), Some(minus), Some(through)) = (volts(0), volts(1), amps(0)) {
                        let across = plus - minus;
                        note(ui, format!("Now: {} across it and {} through it, so it generates {}.", read_v(across), read_a(through), read_v(across - through * spec.ohms)));
                    }
                });
                card(ui, "Current is push", |ui| {
                    formula(ui, vec![t("torque ="), t("k × I")]);
                    note(
                        ui,
                        format!(
                            "Every ampere pushes the motor inside with {}, and the same k is its volts for each radian a second: a motor is one number. Load it and it slows down, generates less, and takes more current, until that current makes the torque the load asks for.{}",
                            format_si(spec.constant, "N·m"),
                            if ratio > 1.0 {
                                format!(" Its gears turn the shaft {ratio:.0} times slower and push that much harder, less what they lose.")
                            } else {
                                String::new()
                            }
                        ),
                    );
                });
                card(ui, "What drives it", |ui| {
                    note(
                        ui,
                        format!(
                            "Never a pin of a board: a pin gives 20 or 40 mA, and this takes {} running and {} for the first moment, which is as much as when it is held still. A transistor, a MOSFET or a driver chip switches it. A diode across the motor, its bar towards the plus, takes the kick of the winding when the current is cut.",
                            a(idle),
                            a(stall)
                        ),
                    );
                });
            }
            Model::Driver { chip } => {
                let spec = chip.spec();
                let at = chip.pins();
                let pin = |index: usize| def.pins()[index].name;
                card(ui, "Four switches turn it either way", |ui| {
                    note(
                        ui,
                        format!(
                            "Each end of a motor has a switch up to the supply and one down to ground. {} up and {} down, and the current goes one way through the motor; the other two, and it goes the other way. That is a bridge, and this has two: {} and {} for one motor, {} and {} for the other.",
                            pin(at.out[0]),
                            pin(at.out[1]),
                            pin(at.out[0]),
                            pin(at.out[1]),
                            pin(at.out[2]),
                            pin(at.out[3])
                        ),
                    );
                });
                card(ui, "What reaches the motor", |ui| {
                    formula(ui, vec![sub("V", "motor"), t("="), sub("V", "supply"), t("−"), sub("V", "driver")]);
                    if spec.bipolar {
                        note(
                            ui,
                            format!(
                                "The current passes two of its transistors, and each has a junction in the way: it keeps {:.1} V at {} and {:.1} V at {}, whatever the supply. A motor made for 6 V wants about 8 V in front of this driver.",
                                spec.keeps(0, 0.25 * spec.amps[0]),
                                a(0.25 * spec.amps[0]),
                                spec.keeps(0, spec.amps[0]),
                                a(spec.amps[0])
                            ),
                        );
                    } else {
                        note(
                            ui,
                            format!(
                                "Its switches are MOSFETs: {} for the two the current passes. At {} that is {}, and the motor gets the rest.",
                                format_si(spec.up[0] + spec.down[0], "Ω"),
                                a(0.5 * spec.amps[0]),
                                v(spec.keeps(0, 0.5 * spec.amps[0]))
                            ),
                        );
                    }
                    if let (Some(supply), Some(ground)) = (volts(at.motors), volts(at.ground)) {
                        for (bridge, letter) in ["A", "B"].into_iter().enumerate() {
                            let (first, second) = (at.out[2 * bridge], at.out[2 * bridge + 1]);
                            if let (Some(one), Some(two), Some(through)) = (volts(first), volts(second), amps(first)) {
                                if through.abs() > 1e-3 {
                                    note(
                                        ui,
                                        format!(
                                            "Now, motor {letter}: {} of the {} across it, with {} through it.",
                                            read_v((one - two).abs()),
                                            read_v(supply - ground),
                                            read_a(through.abs())
                                        ),
                                    );
                                }
                            }
                        }
                    }
                });
                card(ui, "Speed is pulses", |ui| {
                    formula(ui, vec![t("on ="), frac(vec![t("number")], vec![t("255")]), t("of the time")]);
                    note(
                        ui,
                        match spec.asks {
                            units::Asks::Halves => "analogWrite on the pin that enables a bridge switches it on for a share of the time, 490 or 980 times a second: 128 of 255 is half of the time. Between the pulses this chip lets the motor go, and nothing slows it then but its load: with little on its shaft it keeps most of its speed at half the number, and with much it loses more than half.",
                            units::Asks::Pulses => "A motor goes by what its voltage is on average. analogWrite on the PWM pin switches the bridge on for a share of the time: 128 of 255 is half the voltage. Between the pulses this chip brakes the motor, which makes the speed follow the pulses closely.",
                            units::Asks::Pairs => "analogWrite on one input, with the other held low, drives the motor for a share of the time and lets it go between the pulses: with little on its shaft it then keeps most of its speed. With the other held high instead, the motor turns the other way and is braked between the pulses: its speed then follows 255 less the number closely.",
                        },
                    );
                });
                card(ui, "Two supplies, one ground", |ui| {
                    note(
                        ui,
                        match spec.logic {
                            units::Logic::Board => "The motors have their own supply, at 12V. The board that tells the driver what to do is fed apart from it, or from the pin 5V of this one. Their grounds are joined: a pin that says \"high\" says it against its own ground, and the driver has to measure against the same one.",
                            units::Logic::Pin => "The motors have their own supply, and the chip's logic takes the supply of the board that tells it what to do. The grounds of the two are joined: a pin that says \"high\" says it against its own ground, and the driver has to measure against the same one.",
                            units::Logic::Motors => "It runs on the supply of the motors alone. The ground of the board that tells it what to do is joined to its own: a pin that says \"high\" says it against its own ground, and the driver has to measure against the same one.",
                        },
                    );
                });
            }
            Model::Servo { volts: rated, stall, idle, endless, .. } => {
                let shown = live.map(|live| live.unit);
                let pulses = shown.filter(|shown| shown[units::SERVO_PULSES] > 0.5);
                if endless {
                    card(ui, "The pulse is the speed", |ui| {
                        formula(ui, vec![t("speed ∝"), t("t − 1500 µs")]);
                        note(
                            ui,
                            "It is a servo whose horn was let free and whose sense of where it is was fixed at the middle. So it takes every pulse for a wish to be somewhere else, and turns towards it for ever: the further the pulse is from 1500 µs, the faster. write(90) stops it; write(180) and write(0) are all its speed, either way.",
                        );
                        if let Some(shown) = pulses {
                            note(ui, format!("Now: pulses of {:.0} µs.", shown[units::SERVO_WIDTH]));
                        }
                    });
                } else {
                    card(ui, "The width of a pulse is the angle", |ui| {
                        formula(
                            ui,
                            vec![
                                t("angle = 180° ×"),
                                frac(vec![t("t − 544 µs")], vec![t("2400 µs − 544 µs")]),
                            ],
                        );
                        note(
                            ui,
                            "Fifty times a second its signal wire goes high for a moment. How long that moment is, is all it is told: 544 µs is one end, 2400 µs the other, 1472 µs the middle. It measures the pulse, compares it with where its horn is, and drives its motor until the two agree.",
                        );
                        if let Some(shown) = pulses {
                            note(
                                ui,
                                format!(
                                    "Now: pulses of {:.0} µs ask for {:.0}°, and its horn is at {:.0}°.",
                                    shown[units::SERVO_WIDTH],
                                    shown[units::SERVO_ASKED],
                                    shown[units::SERVO_ANGLE]
                                ),
                            );
                        }
                    });
                }
                card(ui, "In a sketch", |ui| {
                    note(
                        ui,
                        if endless {
                            "#include <Servo.h>, then attach(pin) once and write(number) whenever the speed is to change. The library makes the pulses by itself from then on, fifty a second, on any pin. detach() stops them, and the servo with them."
                        } else {
                            "#include <Servo.h>, then attach(pin) once and write(angle) whenever it is to move. The library makes the pulses by itself from then on, fifty a second, on any pin: write(0) is 544 µs and write(180) is 2400 µs. writeMicroseconds(t) sends a pulse of exactly t. After detach() no pulses come, and the servo is limp."
                        },
                    );
                });
                card(ui, "A supply of its own", |ui| {
                    note(
                        ui,
                        format!(
                            "It takes {} while it turns, and {} for the first moment of every move and for as long as it is held. The 5 V pin of a board gives about half an ampere, and the board runs on the same 5 V: a servo that starts pulls it down, and the board starts again. Feed the servo from its own 5 or 6 V ({} are its figures), and join the two grounds.",
                            a(idle),
                            a(stall),
                            v(rated)
                        ),
                    );
                    if let (Some(plus), Some(ground), Some(through)) = (volts(units::SERVO_PLUS), volts(units::SERVO_GND), amps(units::SERVO_PLUS)) {
                        note(ui, format!("Now: {} between V+ and GND, and it takes {}.", read_v(plus - ground), read_a(through.abs())));
                    }
                });
            }
            Model::RelayBoard { low } => {
                let (rated, ohms) = (units::RELAY_BOARD_VOLTS, units::RELAY_BOARD_OHMS);
                let input = def.pins()[units::RELAY_BOARD_SIGNAL].name;
                card(ui, "Why a pin needs help", |ui| {
                    formula(ui, vec![sub("I", "coil"), t("="), frac(vec![sub("V", "coil")], vec![sub("R", "coil")])]);
                    note(
                        ui,
                        format!(
                            "{} / {} = {}, and a pin gives 20 mA. So the pin switches a transistor, and the transistor switches the coil: the transistor passes a hundred times what goes into its base. All of that is on this board.",
                            v(rated),
                            format_si(ohms, "Ω"),
                            a(rated / ohms)
                        ),
                    );
                    if let Some(through) = live.map(|live| f64::from(live.unit[1])).filter(|through| *through > 1e-3) {
                        note(ui, format!("Now: {} in its coil.", read_a(through)));
                    }
                });
                if low {
                    card(ui, "Switched by a low level, across a gap of light", |ui| {
                        formula(ui, vec![sub("I", "IN"), t("="), frac(vec![sub("V", "CC"), t("−"), t("3.1 V"), t("−"), sub("V", "IN")], vec![t("1 kΩ")])]);
                        note(
                            ui,
                            "From VCC the current goes through a small light inside the optocoupler, through a light one can see, through 1 kΩ and into the pin: so it flows when the pin is low. The light inside falls on a transistor that passes the current on to the one that switches the coil. With IN at 3.3 V only 1.7 V are left across the two lights, which is not enough to light them: a pin of 3.3 V switches this board off as well as on.",
                        );
                        if let (Some(plus), Some(signal)) = (volts(units::RELAY_BOARD_PLUS), volts(units::RELAY_BOARD_SIGNAL)) {
                            note(ui, format!("Now: {} between VCC and IN.", read_v(plus - signal)));
                        }
                    });
                } else {
                    card(ui, "What the pin has to give", |ui| {
                        formula(ui, vec![sub("I", "S"), t("="), frac(vec![sub("V", "S"), t("−"), t("0.7 V")], vec![t("1 kΩ")])]);
                        note(
                            ui,
                            "The base of the transistor is behind 1 kΩ: from a pin of 5 V it takes 4.3 mA, from one of 3.3 V it takes 2.6 mA, and either is enough to switch the 71 mA of the coil fully on.",
                        );
                        if let (Some(signal), Some(ground)) = (volts(units::RELAY_BOARD_SIGNAL), volts(units::RELAY_BOARD_GROUND)) {
                            note(ui, format!("Now: {} on S.", read_v(signal - ground)));
                        }
                    });
                }
                card(ui, "The diode across the coil", |ui| {
                    formula(ui, vec![t("V = L ×"), frac(vec![t("ΔI")], vec![t("Δt")])]);
                    note(
                        ui,
                        "A coil does not let its current stop. Switched off, it would drive its own end up by hundreds of volts and end the transistor. The diode across it, its bar towards the plus, gives the current a way round until it has died away. On a bare relay that diode is yours to add; here it is on the board.",
                    );
                });
                card(ui, "Two circuits that never touch", |ui| {
                    note(
                        ui,
                        "COM rests on NC, and is on NO while the relay is pulled in. Nothing of the side that switches reaches the side that is switched: 5 V from a board switch a lamp on the mains, a pump, a door lock. A lamp between NO and its supply is on while the relay is; between NC and its supply, it is on while the relay is not.",
                    );
                });
                card(ui, "In a sketch", |ui| {
                    note(
                        ui,
                        if low {
                            format!("pinMode(pin, OUTPUT), then digitalWrite(pin, LOW) switches it on and HIGH switches it off: the other way round from a light. Write HIGH before pinMode, or the relay clicks once as the board starts. A pin that is still an input leaves {input} open, and the relay stays off.")
                        } else {
                            format!("pinMode(pin, OUTPUT), then digitalWrite(pin, HIGH) switches it on and LOW switches it off. A pin that is still an input leaves {input} open, and the relay stays off.")
                        },
                    );
                });
            }
            Model::FetBoard { fet } => {
                let spec = fet.spec();
                let shown = live.map(|live| live.unit);
                card(ui, "A switch that asks for a voltage", |ui| {
                    formula(ui, vec![sub("R", "on"), t("≈"), frac(vec![t("1")], vec![t("k × ("), sub("V", "GS"), t("−"), sub("V", "th"), t(")")])]);
                    note(
                        ui,
                        format!(
                            "A MOSFET takes no current at its gate once it is switched: it is the voltage there that opens it, and the further above its threshold of about {}, the further. Its sheet gives {} at {}. With 5 V it is {}, and with 3.3 V it is {}.",
                            v(spec.threshold),
                            format_si(spec.on_ohms, "Ω"),
                            v(spec.on_gate),
                            fet.ohms_at(5.0).map_or("off".to_owned(), |ohms| format_si(ohms, "Ω")),
                            fet.ohms_at(3.3).map_or("off".to_owned(), |ohms| format_si(ohms, "Ω"))
                        ),
                    );
                    if let (Some(signal), Some(ground)) = (volts(units::FET_SIGNAL), volts(units::FET_SUPPLY_GROUND)) {
                        note(ui, format!("Now: {} at its input.", read_v(signal - ground)));
                    }
                });
                card(ui, "What it keeps is heat", |ui| {
                    formula(ui, vec![t("P ="), sup("I", "2"), t("×"), sub("R", "on")]);
                    note(
                        ui,
                        format!(
                            "The current of the load passes through that resistance. Fully on, at {}, it turns {} into heat. Half open it turns many times that, and it has nothing to cool it but the air: it warms by {:.0} degrees for every watt.",
                            a(1.0),
                            format_si(spec.on_ohms, "W"),
                            spec.kelvin_per_watt
                        ),
                    );
                    if let Some(shown) = shown.filter(|shown| shown[units::FET_AMPS] > 1e-3) {
                        note(
                            ui,
                            format!(
                                "Now, while it is on: {} through it, and it keeps {}.",
                                read_a(f64::from(shown[units::FET_AMPS])),
                                read_v(f64::from(shown[units::FET_KEEPS]))
                            ),
                        );
                    }
                });
                card(ui, "How much, by pulses", |ui| {
                    formula(ui, vec![t("on ="), frac(vec![t("number")], vec![t("255")]), t("of the time")]);
                    note(
                        ui,
                        "analogWrite(pin, number) switches it on and off 490 or 980 times a second, on for that share of the time. A strip of lights is then as bright as the share, and a motor runs as if on that share of its supply.",
                    );
                    if let Some(shown) = shown.filter(|shown| shown[units::FET_ROUND] > 0.0) {
                        note(
                            ui,
                            format!("Now: on {:.0} % of the time, {:.0} times a second.", 100.0 * shown[units::FET_SHARE], 1.0 / shown[units::FET_ROUND]),
                        );
                    }
                });
                card(ui, "Wiring it", |ui| {
                    note(
                        ui,
                        "The supply of the load goes to the two screws at the top and the bottom, the load between the two on the right. The ground of the board that tells it what to do is joined to its ground, or its \"high\" means nothing here. For a motor, a relay or a valve, add a diode across the load, its bar towards the plus: there is none on this board.",
                    );
                });
            }
            Model::Sinks { board } => {
                card(ui, "A pin says, the chip carries", |ui| {
                    formula(ui, vec![sub("I", "in"), t("="), frac(vec![sub("V", "pin"), t("−"), t("1.4 V")], vec![t("2.7 kΩ")])]);
                    note(
                        ui,
                        "Behind each input are 2.7 kΩ and two transistors, the first feeding the second. A pin of 5 V gives 1.3 mA, one of 3.3 V gives 0.7 mA, and the pair passes up to half an ampere for it.",
                    );
                });
                card(ui, "It switches to ground", |ui| {
                    formula(ui, vec![sub("V", "load"), t("="), sub("V", "supply"), t("−"), t("1 V")]);
                    note(
                        ui,
                        if board {
                            "Each coil of the motor has one end on the red wire, which is the supply, and the other on a switch of the chip that joins it to ground. The two transistors of a switch keep about a volt, so a coil made for 5 V gets 4 V on a 5 V supply."
                        } else {
                            "What is switched has one end on the plus of its supply and the other on an output: the chip joins that output to ground. The two transistors of a switch keep about a volt, so a load on 5 V gets 4 V."
                        },
                    );
                    let count = if board { units::SINKS_ON_BOARD } else { units::SINKS };
                    let total: f64 = (0..count).filter_map(|which| amps(units::sink_pins(board, which).1)).filter(|sinks| *sinks > 1e-4).sum();
                    if total > 1e-4 {
                        note(ui, format!("Now: {} into its outputs in all.", read_a(total)));
                    }
                });
                card(ui, "The kick of a coil", |ui| {
                    note(
                        ui,
                        if board {
                            "A coil that is switched off drives its end up to keep its current going. A diode in the chip, from each output up to the supply, lets that current run out. The board has them joined to the supply already."
                        } else {
                            "A coil that is switched off drives its end up to keep its current going. A diode in the chip, from each output up to COM, lets that current run out, if COM is joined to the plus of the supply of the coils. Left open, COM protects nothing."
                        },
                    );
                });
            }
            Model::Stepper { volts: rated, ohms, steps, ratio, .. } => {
                let whole = steps * ratio;
                let shown = live.map(|live| live.unit);
                card(ui, "It counts steps, not turns", |ui| {
                    formula(ui, vec![t("steps ="), t("turns ×"), t(&format!("{whole:.0}"))]);
                    note(
                        ui,
                        format!(
                            "The motor inside makes {steps:.0} steps a turn, and its gears turn the shaft {ratio:.2} times slower: {whole:.1} steps for one turn of the shaft, {:.3}° each. It is sold as 2048, which is {:.1}° too many in every turn. A sketch that counts its steps knows where the shaft is without measuring it, as long as no step was lost.",
                            360.0 / whole,
                            360.0 * (2048.0 / whole - 1.0)
                        ),
                    );
                    if let Some(shown) = shown.filter(|shown| shown[units::STEPPER_TURNS] != 0.0) {
                        note(ui, format!("Now: {:.3} turns since the circuit was started.", shown[units::STEPPER_TURNS]));
                    }
                });
                card(ui, "The order of its coils is the way it turns", |ui| {
                    note(
                        ui,
                        "Its coils pull the rotor to four places in turn: A, B, C, D turns it one way, D, C, B, A the other. With two neighbours on at a time (AB, BC, CD, DA) it pulls harder, and that is how a sketch usually steps it. A and C are the two halves of one winding and pull against each other, and so do B and D: switched on together they pull nowhere. That is what happens when the four pins are given to the library in the wrong order.",
                    );
                });
                card(ui, "How fast it can be stepped", |ui| {
                    formula(ui, vec![t("turns a minute ="), frac(vec![t("steps a second × 60")], vec![t(&format!("{whole:.0}"))])]);
                    note(
                        ui,
                        "A step takes the rotor a few thousandths of a second: it has weight, and its coils take time to come up to their current. Stepped faster than it can go, it does not go slower: it falls out of step and stands still, buzzing. With nothing on its shaft it starts at up to some 650 steps a second, about 19 turns a minute, and at less with a load.",
                    );
                    if let Some(shown) = shown.filter(|shown| shown[units::STEPPER_ASKED].abs() > 0.2) {
                        note(
                            ui,
                            format!(
                                "Now: asked for {:.1} turns a minute, and doing {:.1}.",
                                shown[units::STEPPER_ASKED].abs(),
                                shown[units::STEPPER_PACE].abs()
                            ),
                        );
                    }
                });
                card(ui, "It takes its current standing still", |ui| {
                    formula(ui, vec![t("I ="), t("2 ×"), frac(vec![sub("V", "coil")], vec![sub("R", "coil")])]);
                    note(
                        ui,
                        format!(
                            "A motor with brushes takes less as it runs. This one takes the same whether it turns or holds: two coils of {} on {} are {} with their whole voltage, and a little less behind its board. To let it rest, a sketch switches all four pins low: it then holds nothing, and only its gears keep the shaft where it is.",
                            format_si(ohms, "Ω"),
                            v(rated),
                            a(2.0 * rated / ohms)
                        ),
                    );
                });
                card(ui, "In a sketch", |ui| {
                    note(
                        ui,
                        "#include <Stepper.h>, then Stepper motor(2048, 8, 10, 9, 11) for IN1 to IN4 on pins 8 to 11: the two in the middle change places, because the library switches its first and third pin together, and those have to be neighbours A and B. setSpeed(10) is ten turns a minute; step(2048) makes one turn and returns when it is made, step(-2048) the same backwards.",
                    );
                });
            }
            Model::Brushless { kv, ohms, idle, amps: most, pairs } => {
                let spec = def.brushless();
                let shown = live.map(|live| live.unit);
                let turning = shown.filter(|shown| shown[units::BRUSHLESS_SPEED].abs() >= 10.0);
                let propeller_of = |shown: &[f32; 8]| &units::PROPELLERS[(shown[units::BRUSHLESS_PROPELLER].max(0.0) as usize).min(units::PROPELLERS.len() - 1)];
                // What it is given, what it generates, what it takes and how many turns a
                // second it makes, as its controller sees it on average.
                let figures = turning.map(|shown| {
                    let generated = f64::from(shown[units::BRUSHLESS_VOLTS]);
                    let takes = f64::from(shown[units::BRUSHLESS_AMPS]);
                    (generated + takes * spec.ohms_at(generated), generated, takes, spec.turns(generated))
                });
                card(ui, "kV: turns a minute for each volt", |ui| {
                    formula(ui, vec![t("n ="), t("kV × ("), t("V − I × R"), t(")")]);
                    note(
                        ui,
                        format!(
                            "With nothing on its shaft it makes {kv:.0} turns a minute for each volt it is given: {} on three lithium cells at 11.1 V. A propeller asks for current, the current loses some of the voltage on its way through the winding, and the motor turns that much more slowly. kV says how fast and not how strong: wound for a lower kV, the same motor turns a larger propeller on the same battery.",
                            thousands(kv * 11.1)
                        ),
                    );
                    if let (Some(shown), Some((given, generated, takes, _))) = (turning, figures) {
                        note(
                            ui,
                            format!(
                                "Now: {:.0} turns a minute. Of the {} it is given it generates {}; {} lose the rest on the way.",
                                shown[units::BRUSHLESS_SPEED].abs(),
                                read_v(given),
                                read_v(generated),
                                read_a(takes)
                            ),
                        );
                    }
                    faint(
                        ui,
                        format!(
                            "Its winding has {} standing still. Turning, it counts for more: its windings are coils, and the faster they are switched the less time the current has to rise in them. Kislap reckons {} more for every 1000 turns a minute, which is what makes this motor do what its sheet says it does.",
                            format_si(ohms, "Ω"),
                            format_si(spec.rises * 1000.0 / kv, "Ω")
                        ),
                    );
                });
                card(ui, "Each ampere is so much torque", |ui| {
                    formula(ui, vec![t("T = ("), t("I −"), sub("I", "0"), t(") ×"), frac(vec![t("60")], vec![t("2π × kV")])]);
                    note(
                        ui,
                        format!(
                            "kV and the torque of an ampere are one thing seen from two sides: {} for each ampere here, after the {} its bearings and its iron take at 10 V. A motor of twice the kV has half the torque for each ampere, and needs twice the current for the same propeller. That is why a large propeller wants a low kV.",
                            format_si(spec.constant, "N·m"),
                            a(idle)
                        ),
                    );
                    if let Some((_, generated, takes, _)) = figures {
                        let lost = spec.loses(generated);
                        note(
                            ui,
                            format!(
                                "Now: ({} − {}) × {} = {}.",
                                read_a(takes),
                                read_a(lost),
                                format_si(spec.constant, "N·m/A"),
                                format_reading((takes - lost).max(0.0) * spec.constant, "N·m")
                            ),
                        );
                    }
                });
                card(ui, "What a propeller asks for", |ui| {
                    formula(ui, vec![t("thrust ="), sub("C", "T"), t("× ρ ×"), sup("n", "2"), t("×"), sup("D", "4")]);
                    formula(ui, vec![t("P ="), sub("C", "P"), t("× ρ ×"), sup("n", "3"), t("×"), sup("D", "5")]);
                    note(
                        ui,
                        "n is its turns a second, D its diameter in metres, and ρ the density of the air, 1.225 kg/m³. The two C are numbers of about 0.1 and 0.05 that a wind tunnel gives for each shape of propeller. Twice the speed is four times the thrust and eight times the power. Twice the diameter at the same speed is thirty-two times the power: a propeller too large for a motor is what burns it.",
                    );
                    if let (Some(shown), Some((_, _, _, turns))) = (turning, figures) {
                        let propeller = propeller_of(&shown);
                        if propeller.metres > 0.0 {
                            note(
                                ui,
                                format!(
                                    "Now: its {} at {:.0} turns a second pushes with {:.0} g and takes {} at the shaft.",
                                    propeller.name,
                                    turns,
                                    propeller.pushes(turns) / 9.806_65 * 1000.0,
                                    format_reading(propeller.takes(turns), "W")
                                ),
                            );
                        } else {
                            note(ui, "Now: there is no propeller on it. Choose one above.");
                        }
                    }
                });
                card(ui, "Where the power goes", |ui| {
                    formula(ui, vec![t("efficiency ="), frac(vec![sub("P", "shaft")], vec![t("V × I")])]);
                    note(
                        ui,
                        format!(
                            "What it is given and does not turn into wind, it turns into heat: in its winding, the current squared times its resistance, and a little in its iron and its bearings. It is best at a third of the current it stands, and it stands {} for a minute. In the wind of its own propeller it gets rid of a watt for every {:.1} °C it is warmer than the air.",
                            a(most),
                            def.thermal().map_or(1.6, |thermal| thermal.kelvin_per_watt)
                        ),
                    );
                    if let (Some(shown), Some((given, _, takes, turns)), Some(live)) = (turning, figures, live) {
                        let (into, shaft) = (given * takes, propeller_of(&shown).takes(turns));
                        if into > 0.5 {
                            note(
                                ui,
                                format!(
                                    "Now: of {} it is given, {} go into the air and {} warm it: {:.0} %.",
                                    format_reading(into, "W"),
                                    format_reading(shaft, "W"),
                                    format_reading(f64::from(live.watts), "W"),
                                    100.0 * shaft / into
                                ),
                            );
                        }
                    }
                });
                card(ui, "Three wires that take turns", |ui| {
                    three_phases(ui);
                    note(
                        ui,
                        format!(
                            "Two of its three wires carry the current at any moment, and its controller changes which two as the magnets pass: six times for each of its {pairs:.0} pairs, {:.0} times a turn. Each wire is on the plus for a third of the time, on the minus for a third, and left alone in between. That is alternating current, and a meter for direct current reads nothing of it. At its three wires Kislap shows the average of it: the same voltage on all three, and no current.",
                            6.0 * pairs
                        ),
                    );
                    if let Some((_, _, takes, turns)) = figures {
                        note(
                            ui,
                            format!(
                                "Now: each wire carries about {} to and fro, {:.0} times a second.",
                                read_a(takes * (2.0f64 / 3.0).sqrt()),
                                turns * pairs
                            ),
                        );
                    }
                    faint(ui, "Change any two of the three wires over, and it turns the other way. There is no wrong order to break it with: only a way it turns.");
                });
                card(ui, "Not without its controller", |ui| {
                    note(
                        ui,
                        format!(
                            "A motor with brushes switches its own windings as it turns. This one has nothing inside that could: on a battery alone it jerks to one place and stays there, with {} of wire as all that stands in the way of the current. It needs a speed controller, which feels where the magnets are by what the idle winding generates, and switches to suit.",
                            format_si(ohms, "Ω")
                        ),
                    );
                });
            }
            Model::Radio { chip } => self.radio_cards(ui, name, chip),
            Model::Esc { amps: most, bec, .. } => {
                let spec = def.esc();
                let shown = live.map(|live| live.unit);
                let battery = match (volts(units::ESC_PLUS), volts(units::ESC_MINUS)) {
                    (Some(plus), Some(minus)) => Some(plus - minus),
                    _ => None,
                };
                let awake = shown.filter(|shown| shown[units::ESC_DOES] != units::ESC_OFF && shown[units::ESC_DOES] != units::ESC_WAKES && shown[units::ESC_DOES] != units::ESC_WEAK);
                let driving = shown.filter(|shown| shown[units::ESC_DOES] == units::ESC_DRIVES);
                card(ui, "The width of a pulse is the throttle", |ui| {
                    formula(ui, vec![t("share ="), frac(vec![t("t − 1000 µs")], vec![t("2000 µs − 1000 µs")])]);
                    note(
                        ui,
                        "It is told what a servo is told: fifty times a second its signal wire goes high for a moment, and how long that moment is, is everything. 1000 µs is no throttle, 2000 µs is the whole voltage of the battery, and from 1060 µs the motor starts. It gives the motor that share of the battery by switching it on and off some thousands of times a second.",
                    );
                    if let Some(shown) = awake.filter(|shown| shown[units::ESC_WIDTH] > 0.0) {
                        note(
                            ui,
                            format!(
                                "Now: pulses of {:.0} µs, which ask for {:.0} %.",
                                shown[units::ESC_WIDTH],
                                100.0 * units::esc_throttle(1e-6 * f64::from(shown[units::ESC_WIDTH]))
                            ),
                        );
                    }
                });
                card(ui, "It waits for zero", |ui| {
                    note(
                        ui,
                        "A propeller that starts the moment a battery is plugged in cuts whoever holds it. So a speed controller does nothing until it has seen the throttle at zero: pulses of 1100 µs or less for half a second. Then it is armed, and says so with a beep through the motor. With the throttle up when it is switched on, it waits; without pulses it lets the motor go within a second, and wants to see zero again.",
                    );
                    faint(ui, "Take the propeller off while you try a sketch on a real one.");
                });
                card(ui, "What it takes from the battery", |ui| {
                    formula(ui, vec![sub("I", "battery"), t("="), t("share ×"), sub("I", "motor")]);
                    note(
                        ui,
                        "It passes power on, and power is voltage times current. Giving the motor half the voltage of the battery, it takes from the battery half the current of the motor: at half throttle 6 A in the motor are 3 A from the battery. That is why a battery lasts so much longer at half throttle than half as long again.",
                    );
                    if let (Some(shown), Some(from)) = (driving, amps(units::ESC_PLUS)) {
                        note(
                            ui,
                            format!(
                                "Now: {:.0} % of {} in the motor, and what its regulator passes on: {} from the battery.",
                                100.0 * shown[units::ESC_DRIVE],
                                read_a(f64::from(shown[units::ESC_AMPS])),
                                read_a(from)
                            ),
                        );
                    }
                });
                card(ui, "It counts the cells, and keeps them", |ui| {
                    formula(ui, vec![sub("V", "least"), t("="), t("cells ×"), t("3.15 V")]);
                    note(
                        ui,
                        "A lithium cell that is run down below 3 V is spoilt. When it is switched on, the controller takes the voltage it finds for so many cells of 4.35 V at the most, and after that it takes its power back whenever the battery falls below 3.15 V for each of them. A battery sags under load by the current times what it has inside: a small or a tired one sags far, and the motor is then given less than the throttle asks for.",
                    );
                    if let (Some(shown), Some(battery)) = (awake, battery) {
                        let cells = f64::from(shown[units::ESC_CELLS]);
                        note(
                            ui,
                            format!(
                                "Now: {cells:.0} cells counted, so it lets the battery fall to {} and no further. The battery has {}.",
                                v(cells * units::CELL_LEAST),
                                read_v(battery)
                            ),
                        );
                    }
                });
                card(ui, "Its 5 V for the board", |ui| {
                    formula(ui, vec![t("P = ("), sub("V", "battery"), t("−"), t("5 V) × I")]);
                    note(
                        ui,
                        format!(
                            "The red wire of its lead gives 5 V and up to {}: enough for the board that tells it what to do, and for a small servo or two. Its regulator is a linear one, and burns the difference: on three cells an ampere is 6 W of heat inside its sleeve. With a board that has its own supply, leave the red wire out and join only the signal and the ground.",
                            a(bec)
                        ),
                    );
                    if let (Some(battery), Some(into)) = (battery, amps(units::ESC_BEC)) {
                        let gives = -into;
                        if battery > 5.5 && gives > 1e-3 {
                            note(
                                ui,
                                format!("Now: ({} − 5 V) × {} = {}.", read_v(battery), read_a(gives), format_reading((battery - spec.bec_volts) * gives, "W")),
                            );
                        }
                    }
                });
                card(ui, "What it turns into heat", |ui| {
                    formula(ui, vec![t("P ="), sup("I", "2"), t("× R")]);
                    note(
                        ui,
                        format!(
                            "The current of the motor goes through two of its switches at a time, {} with their wire. It is made for {}: that is {} of heat, which it gets rid of only in the wind of the propeller. Too hot, it lets the motor go until it has cooled.",
                            format_si(spec.ohms, "Ω"),
                            a(most),
                            format_si(most * most * spec.ohms, "W")
                        ),
                    );
                    if let Some(shown) = driving.filter(|shown| shown[units::ESC_AMPS] > 0.05) {
                        let through = f64::from(shown[units::ESC_AMPS]);
                        note(ui, format!("Now: {} squared × {} = {}.", read_a(through), format_si(spec.ohms, "Ω"), format_reading(through * through * spec.ohms, "W")));
                    }
                });
                card(ui, "In a sketch", |ui| {
                    note(
                        ui,
                        "#include <Servo.h>, then attach(pin, 1000, 2000) once and writeMicroseconds(1000) at the start: that is the zero it waits for. Wait three seconds, and from then on writeMicroseconds(t) with t from 1000 to 2000 is the throttle. On an ESP32 the same lines work with the ESP32Servo library.",
                    );
                });
            }
        }
    }
}

/// A whole number with a space before its last three digits: 11 100.
fn thousands(value: f64) -> String {
    let whole = value.round() as i64;
    if whole.abs() < 10_000 {
        return whole.to_string();
    }
    format!("{} {:03}", whole / 1000, (whole % 1000).abs())
}

/// The three wires of a brushless motor through one round of their switching, as a small
/// picture: each on the plus for a third of the round, on the minus for a third, and on
/// its way from one to the other in between, a third of a round after the wire before it.
fn three_phases(ui: &mut Ui) {
    let wide = ui.available_width().min(260.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(wide, 78.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let rows = [("A", crate::theme::GOLD), ("B", crate::theme::BLUE), ("C", crate::theme::GREEN)];
    let (left, right) = (rect.left() + 16.0, rect.right() - 4.0);
    let tall = 16.0;
    for (row, (name, hue)) in rows.into_iter().enumerate() {
        let middle = rect.top() + 14.0 + 25.0 * row as f32;
        painter.text(
            egui::pos2(rect.left() + 2.0, middle),
            egui::Align2::LEFT_CENTER,
            name,
            crate::theme::medium(11.0),
            crate::theme::TEXT_DIM,
        );
        painter.line_segment(
            [egui::pos2(left, middle), egui::pos2(right, middle)],
            egui::Stroke::new(1.0, crate::theme::with_alpha(crate::theme::TEXT, 0.12)),
        );
        // Two rounds, in twelfths of a round: up for four, down over two, down for four,
        // up over two.
        let level = |twelfth: i32| match (twelfth - 4 * row as i32).rem_euclid(12) {
            0..=4 => 1.0,
            5 => 0.0,
            6..=10 => -1.0,
            _ => 0.0,
        };
        let points: Vec<egui::Pos2> = (0..=24)
            .map(|twelfth| egui::pos2(left + (right - left) * twelfth as f32 / 24.0, middle - 0.5 * tall * level(twelfth)))
            .collect();
        painter.add(egui::Shape::line(points, egui::Stroke::new(1.6, hue)));
    }
}
