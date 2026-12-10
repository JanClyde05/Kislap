//! The card of a board that says how it is fed: whether its cable is in, what its rail is
//! at, what its regulator makes of what it is given, and what its chip has made of all
//! that. `supply.rs` works it out; this says it.

use crate::app::App;
use crate::doc::{PartId, PartKind};
use crate::icons::Icon;
use crate::inspector::{card, faint, live_text, section_with};
use crate::sound::Sound;
use crate::supply::{SupplyView, USB_MOST};
use crate::theme;
use egui::{RichText, Ui};
use kislap_sim::format_reading;

/// What kind of board is fed, for the words of its card.
#[derive(Clone, Debug)]
pub(crate) struct Fed {
    /// What its chip runs on, as it is called: "5 V" or "3.3 V".
    pub rail: &'static str,
    /// The pin its regulator is fed at, by the name printed on the board.
    pub regulator_pin: &'static str,
    /// What to do for a board that has nothing to run on.
    pub feed_it: String,
    /// What is to be known of its supply while nothing runs.
    pub rule: String,
    /// What to do about more on its rail than its chip stands.
    pub too_much: String,
}

impl Fed {
    /// An Arduino Nano.
    pub(crate) fn nano() -> Self {
        Self {
            rail: "5 V",
            regulator_pin: "VIN",
            feed_it: "Put its cable in, or give its 5V pin 5 V, or its VIN pin 7 to 12 V.".to_owned(),
            rule: "With its cable out it runs on what the circuit gives it: 5 V at its 5V pin, or 7 to 12 V at VIN, of which its regulator makes the 5 V. Its chip stops below 2.7 V, and begins its program again when the supply is back.".to_owned(),
            too_much: "Nothing but 5 V belongs on the 5V pin: a battery of more goes to VIN, where the regulator of the board takes the rest away.".to_owned(),
        }
    }

    /// A board of the ESP32 family: its plug and its regulator are both on one pin.
    pub(crate) fn esp(board: &crate::esp::EspBoard) -> Self {
        let pin = board.special(crate::esp::P5V).map_or("5V", |pin| board.pins[pin].name);
        let stops = crate::supply::esp_stops(board.chip);
        Self {
            rail: "3.3 V",
            regulator_pin: pin,
            feed_it: format!("Put its cable in, or give its {pin} pin 5 V."),
            rule: format!(
                "With its cable out it runs on what the circuit gives its {pin} pin: its regulator makes the 3.3 V of that. Its chip stops below {stops} V, says so on its serial port, and starts again when the supply is back. Its radio takes several times what the chip takes without it."
            ),
            too_much: format!("Nothing but 3.3 V belongs on its 3.3 V pin: what is more goes to {pin}, where the regulator of the board takes the rest away."),
        }
    }
}

/// How a line of the card is meant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    Plain,
    Faint,
    Wrong,
}

/// What is said of the supply of a board as the circuit runs, line by line.
pub(crate) fn supply_says(view: &SupplyView, fed: &Fed) -> Vec<(String, Tone)> {
    let v = |volts: f32| format_reading(f64::from(volts), "V");
    let a = |amps: f32| format_reading(f64::from(amps), "A");
    let mut says = Vec::new();

    // Whether the chip runs on it. A board whose supply gives way several times a second
    // is said to be that, in the same words whether this look finds it running or not.
    let often = if view.falls == 1 { "once".to_owned() } else { format!("{} times", view.falls) };
    if view.restless {
        says.push((
            format!(
                "Its {} has fallen below {} {often}, to {} the last time. Each time the chip stops, and begins its program again when its supply has been back for a moment. Something takes more as it starts than this supply gives: feed that from a supply of its own, or take a supply with less resistance inside.",
                fed.rail,
                v(view.stops),
                v(view.lowest.max(0.0))
            ),
            Tone::Wrong,
        ));
    } else if !view.powered && view.falls == 0 {
        says.push((
            format!("Its chip is not running: its {} is at {}, and below {} the chip stops. {}", fed.rail, v(view.rail.max(0.0)), v(view.stops), fed.feed_it),
            Tone::Wrong,
        ));
    } else if !view.powered {
        says.push((
            format!(
                "Its {} fell to {} and has not come back. Below {} the chip stops. {}",
                fed.rail,
                v(view.lowest.max(0.0)),
                v(view.stops),
                fed.feed_it
            ),
            Tone::Wrong,
        ));
    } else if view.falls > 0 {
        says.push((
            format!(
                "Its {} fell below {} {often}, to {} the last time, and the chip began its program again. It has held since.",
                fed.rail,
                v(view.stops),
                v(view.lowest.max(0.0))
            ),
            Tone::Faint,
        ));
    }

    // More than its chip stands.
    if let Some(stands) = view.too_high {
        says.push((
            format!("Its {} is at {}. Its chip stands {} and no more. {}", fed.rail, v(view.rail), v(stands), fed.too_much),
            Tone::Wrong,
        ));
    }

    // What its rail is at, and what comes in at its plug.
    let mut rail = format!("Its {} is at {}. The board takes {} for itself", fed.rail, v(view.rail), a(view.own.max(0.0)));
    if view.plugged && !view.held_back {
        rail.push_str(&format!(", and its plug gives {}", a(view.plug)));
    }
    rail.push('.');
    says.push((rail, Tone::Plain));
    if view.plugged && view.held_back {
        says.push((
            "Something in the circuit holds that higher than the plug would. The diode after the plug lets nothing back into the computer.".to_owned(),
            Tone::Faint,
        ));
    }
    if view.plug > USB_MOST as f32 {
        says.push((
            format!(
                "Its plug gives {}. The port of a computer stops at {}: what takes this much needs a supply of its own.",
                a(view.plug),
                a(USB_MOST as f32)
            ),
            Tone::Wrong,
        ));
    }

    // What its regulator makes of what it is given.
    if let Some(regulator) = view.regulator {
        let needs = regulator.holds + regulator.headroom;
        if regulator.fed > regulator.stands {
            says.push((
                format!(
                    "Its regulator has {} at {}, and stands {} at the most: on a bench it would be gone by now.",
                    v(regulator.fed),
                    fed.regulator_pin,
                    v(regulator.stands)
                ),
                Tone::Wrong,
            ));
        } else if regulator.shut {
            says.push((
                format!(
                    "Its regulator is shut down by its own heat, and starts again when it has cooled. It was turning into heat what it took away from the {} at {}: lower that voltage, or draw less from the board.",
                    v(regulator.fed),
                    fed.regulator_pin
                ),
                Tone::Wrong,
            ));
        } else if regulator.fed < 0.5 {
            says.push((format!("Nothing comes in at {}.", fed.regulator_pin), Tone::Faint));
        } else if regulator.fed < needs - 0.05 {
            says.push((
                format!(
                    "Its regulator has {} at {}. To give {} it needs {} there: {} more than it gives. It passes on what is left.",
                    v(regulator.fed),
                    fed.regulator_pin,
                    v(regulator.holds),
                    v(needs),
                    v(regulator.headroom)
                ),
                if view.rail < 0.94 * regulator.holds { Tone::Wrong } else { Tone::Plain },
            ));
        } else {
            // What it takes away it turns into heat. That is said as it was over the last
            // moments, which is what its temperature goes by: a board that starts again
            // and again passes much for a moment and next to nothing after it.
            let hot = regulator.celsius > 125.0;
            let mut line = format!(
                "Its regulator has {} at {} and passes {} of the {} it can. What it takes away is heat: {} over the last moments, which has it at {:.0} °C.",
                v(regulator.fed),
                fed.regulator_pin,
                a(regulator.passes),
                a(regulator.most),
                format_reading(f64::from(regulator.heat), "W"),
                regulator.celsius
            );
            if hot {
                line.push_str(" At 150 °C it shuts itself down.");
            }
            says.push((line, if hot { Tone::Wrong } else { Tone::Plain }));
        }
    }
    says
}

impl App {
    /// The card that says how a board is fed, with the box that puts its cable in and
    /// takes it out.
    pub(crate) fn supply_card(&mut self, ui: &mut Ui, id: PartId, plugged: bool, view: Option<&SupplyView>, fed: &Fed) {
        section_with(ui, Some(Icon::Spark), "Its supply");
        let title = match view {
            Some(view) if view.restless => "Its supply keeps giving way",
            Some(view) if !view.powered => "Its chip has stopped",
            _ if plugged => "Its USB cable is in",
            _ => "Its USB cable is out",
        };
        let mut wanted = plugged;
        card(ui, title, |ui| {
            let response = ui
                .checkbox(&mut wanted, RichText::new("USB cable in").font(theme::body(12.5)))
                .on_hover_text("In, the computer feeds the board 5 V. Out, the board runs on what the circuit gives it, as a robot runs on its battery.");
            self.spot_in(ui, "cable", response.rect);
            match view {
                Some(view) => {
                    for (line, tone) in supply_says(view, fed) {
                        let (font, height, colour) = match tone {
                            Tone::Plain => (theme::body(12.5), 18.0, theme::TEXT),
                            Tone::Faint => (theme::body(12.0), 17.0, theme::TEXT_DIM),
                            Tone::Wrong => (theme::body(12.5), 18.0, theme::RED),
                        };
                        live_text(ui, line, font, Some(height), colour);
                    }
                }
                None => faint(ui, fed.rule.as_str()),
            }
        });
        if wanted != plugged {
            self.checkpoint();
            if let Some(PartKind::Board { usb, .. } | PartKind::Esp { usb, .. }) = self.doc.part_mut(id).map(|part| &mut part.kind) {
                *usb = wanted;
            }
            self.sound(Sound::Tick);
            self.rebuild(true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::supply::Regulated;

    fn said(view: &SupplyView) -> String {
        supply_says(view, &Fed::nano()).into_iter().map(|(line, _)| line).collect::<Vec<_>>().join(" | ")
    }

    #[test]
    fn the_card_says_why_a_board_does_not_run_and_how_often_it_began_again() {
        // On its cable, all is well: one plain line, with what the plug gives.
        let well = SupplyView {
            rail: 4.98,
            own: 0.015,
            plug: 0.085,
            ..SupplyView::default()
        };
        let lines = supply_says(&well, &Fed::nano());
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].0.contains("4.98 V") && lines[0].0.contains("15.0 mA") && lines[0].0.contains("85.0 mA") && lines[0].1 == Tone::Plain, "{lines:?}");

        // With nothing to run on, it says what to do.
        let none = SupplyView {
            rail: 0.0,
            powered: false,
            plugged: false,
            ..SupplyView::default()
        };
        let lines = supply_says(&none, &Fed::nano());
        assert!(lines[0].1 == Tone::Wrong && lines[0].0.contains("is not running") && lines[0].0.contains("VIN pin 7 to 12 V"), "{lines:?}");

        // While its supply keeps giving way it says so, and how low it was, in the same
        // words whether this look finds the chip running or stopped.
        let fell = SupplyView {
            rail: 4.9,
            falls: 3,
            lowest: 2.31,
            plugged: false,
            restless: true,
            ..SupplyView::default()
        };
        let says = said(&fell);
        assert!(says.contains("3 times") && says.contains("2.31 V") && says.contains("begins its program again"), "{says}");
        assert!(!says.contains("its plug gives"), "{says}");
        let down = SupplyView { powered: false, ..fell };
        assert_eq!(supply_says(&down, &Fed::nano())[0], supply_says(&fell, &Fed::nano())[0]);
        // Once it has held for a while, that is said, and is no longer a fault.
        let held = SupplyView { restless: false, ..fell };
        let lines = supply_says(&held, &Fed::nano());
        assert!(lines[0].0.contains("It has held since") && lines[0].1 == Tone::Faint, "{lines:?}");
        // And one that went down and stayed down.
        let gone = SupplyView {
            powered: false,
            restless: false,
            ..fell
        };
        assert!(said(&gone).contains("has not come back"), "{}", said(&gone));

        // A regulator without its headroom, one that is warm, and one that has shut.
        let regulated = |fed: f32, passes: f32, celsius: f32, shut: bool, rail: f32| SupplyView {
            rail,
            plugged: false,
            regulator: Some(Regulated {
                fed,
                holds: 5.0,
                headroom: 1.1,
                passes,
                most: 0.8,
                celsius,
                heat: (celsius - 25.0) / 90.0,
                shut,
                stands: 15.0,
            }),
            ..SupplyView::default()
        };
        let says = said(&regulated(6.0, 0.02, 26.0, false, 4.9));
        assert!(says.contains("6.00 V at VIN") && says.contains("it needs 6.10 V there"), "{says}");
        let says = said(&regulated(12.0, 0.3, 140.0, false, 5.0));
        assert!(says.contains("heat: 1.28 W over the last moments") && says.contains("140 °C") && says.contains("At 150 °C it shuts itself down"), "{says}");
        let says = said(&regulated(12.0, 0.0, 149.0, true, 0.2));
        assert!(says.contains("shut down by its own heat"), "{says}");

        // Six volts on a rail of five.
        let high = SupplyView {
            rail: 5.94,
            plugged: false,
            too_high: Some(5.5),
            ..SupplyView::default()
        };
        assert!(said(&high).contains("Its chip stands 5.50 V and no more") && said(&high).contains("goes to VIN"), "{}", said(&high));

        // The plug asked for more than a port gives.
        let much = SupplyView {
            rail: 4.87,
            plug: 0.66,
            ..SupplyView::default()
        };
        assert!(said(&much).contains("The port of a computer stops at 500 mA"), "{}", said(&much));
        // Nothing here is written with a dash for a pause.
        for view in [well, none, fell, held, gone, much] {
            assert!(!said(&view).contains('\u{2014}'));
        }
    }
}
