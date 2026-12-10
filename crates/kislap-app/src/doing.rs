//! What a part is doing, in a line; and when it does nothing, why, and what would make it.
//!
//! A part that is put down and does nothing is the hardest thing to learn from: a buzzer
//! that stays silent, an LED that stays dark. The figures say that no current flows; they
//! do not say why. This says it, part by part, from what the simulation holds.

use crate::doc::{PartKind, BUZZER_STARTS};
use crate::symbols::PartLive;
use kislap_sim::{format_reading, format_si};

/// How it stands with a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    /// It does what it is for.
    Works,
    /// It does nothing, and nothing is wrong with that.
    Rests,
    /// It does nothing, or the wrong thing, and something should be changed.
    Wrong,
}

/// What a part is doing, and how it stands with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Doing {
    pub mood: Mood,
    pub says: String,
}

fn works(says: impl Into<String>) -> Option<Doing> {
    Some(Doing { mood: Mood::Works, says: says.into() })
}

fn rests(says: impl Into<String>) -> Option<Doing> {
    Some(Doing { mood: Mood::Rests, says: says.into() })
}

fn wrong(says: impl Into<String>) -> Option<Doing> {
    Some(Doing { mood: Mood::Wrong, says: says.into() })
}

/// A sentence without its figures: "Lit, with 9.5 mA through it." and "Lit, with 12 mA
/// through it." say the same thing of two readings. A figure is a number and the short
/// unit after it.
pub(crate) fn kind_of(says: &str) -> String {
    let letters: Vec<char> = says.chars().collect();
    let mut out = String::with_capacity(says.len());
    let mut at = 0;
    while at < letters.len() {
        if !letters[at].is_ascii_digit() {
            out.push(letters[at]);
            at += 1;
            continue;
        }
        // The number, with a sign before it and what divides its digits.
        if matches!(out.chars().last(), Some('-' | '\u{2212}' | '+')) {
            out.pop();
        }
        while at < letters.len()
            && (letters[at].is_ascii_digit()
                || (matches!(letters[at], '.' | ',' | '\u{a0}') && letters.get(at + 1).is_some_and(char::is_ascii_digit)))
        {
            at += 1;
        }
        out.push('#');
        // Its unit: up to three letters after a space, as in "mA", "kHz" or "°C".
        let gap = usize::from(matches!(letters.get(at), Some(' ' | '\u{a0}')));
        let unit = letters[(at + gap).min(letters.len())..]
            .iter()
            .take_while(|letter| letter.is_alphabetic() || matches!(letter, '°' | '%' | 'µ' | 'Ω'))
            .count();
        if (1..=3).contains(&unit) {
            at += gap + unit;
        }
    }
    out
}

/// Two changes of what a part is doing within so many seconds: it goes back and forth.
const BACK_AND_FORTH: f64 = 6.0;
/// What is said is written anew this often at the most, in seconds: a sentence whose
/// figures change sixty times a second cannot be read.
const WRITTEN_EVERY: f64 = 0.2;
/// What is added to what is said of a part that does it by turns.
const BY_TURNS: &str = " That comes and goes, as what drives it changes.";

/// One of the things a part was lately seen doing.
#[derive(Clone, Debug)]
struct Lately {
    /// The sentence without its figures; empty when there was nothing to say.
    kind: String,
    doing: Option<Doing>,
    /// When it was last seen doing this, and when the sentence was last written.
    seen: f64,
    written: f64,
}

/// What is said of a part while its panel is open, kept steady.
///
/// A part of a circuit that blinks is lit and dark by turns, and a diode on alternating
/// current conducts and blocks fifty times a second. Said as it is at each instant, the
/// line would change faster than it can be read, would push everything under it up and
/// down, and would be wrong half of the time: an LED that blinks is not "dark: is the
/// loop closed?". So while what a part does goes back and forth, the most that it does is
/// said, with a word that it comes and goes; and when it stays, what it is doing now.
#[derive(Clone, Debug, Default)]
pub struct Steady {
    /// What it was doing a frame ago, as [`kind_of`] has it.
    last: Option<String>,
    /// When it went from one thing to another, the last few times.
    turns: Vec<f64>,
    lately: Vec<Lately>,
    /// Which of those is being said.
    shown: Option<String>,
    /// What was said the last time it was asked: see [`Steady::says`].
    says: Option<Doing>,
}

impl Steady {
    /// What was last said of the part. The application follows every part of the
    /// circuit, frame by frame, whether or not its panel is open: a part that is switched
    /// on for a twentieth of a second has to be seen in that twentieth, and when a panel
    /// is opened, what it says is settled already.
    pub fn says(&self) -> Option<&Doing> {
        self.says.as_ref()
    }

    /// What to say of the part at this moment by the clock, given what it is doing now.
    pub fn say(&mut self, now: Option<Doing>, clock: f64) -> Option<Doing> {
        self.says = self.settle(now, clock);
        self.says.clone()
    }

    fn settle(&mut self, now: Option<Doing>, clock: f64) -> Option<Doing> {
        let kind = now.as_ref().map_or_else(String::new, |doing| kind_of(&doing.says));
        if self.last.as_deref() != Some(kind.as_str()) {
            if self.last.is_some() {
                self.turns.push(clock);
            }
            self.last = Some(kind.clone());
        }
        self.turns.retain(|at| clock - at <= BACK_AND_FORTH);
        match self.lately.iter_mut().find(|lately| lately.kind == kind) {
            Some(lately) => {
                lately.seen = clock;
                if clock - lately.written >= WRITTEN_EVERY {
                    lately.doing = now;
                    lately.written = clock;
                }
            }
            None => self.lately.push(Lately {
                kind: kind.clone(),
                doing: now,
                seen: clock,
                written: clock,
            }),
        }
        self.lately.retain(|lately| clock - lately.seen <= BACK_AND_FORTH);

        // Back and forth: it changed twice lately, and has not rested since for longer
        // than twice the longest it took between two changes.
        let longest = self.turns.windows(2).map(|pair| pair[1] - pair[0]).fold(0.0, f64::max);
        let rested = self.turns.last().map_or(f64::INFINITY, |last| clock - last);
        let by_turns = self.turns.len() >= 2 && rested <= (2.0 * longest).clamp(1.5, BACK_AND_FORTH);
        if !by_turns {
            if self.turns.len() >= 2 {
                // It has come to rest: what went before is no part of what comes next.
                self.turns.clear();
            }
            self.shown = Some(kind.clone());
            return self.lately.iter().find(|lately| lately.kind == kind).and_then(|lately| lately.doing.clone());
        }
        // The most that it does: working before doing nothing worth a word, that before
        // doing wrong, and that before resting. Of two alike, the one already being said.
        let rank = |doing: &Option<Doing>| match doing.as_ref().map(|doing| doing.mood) {
            Some(Mood::Works) => 3,
            None => 2,
            Some(Mood::Wrong) => 1,
            Some(Mood::Rests) => 0,
        };
        let most = self.lately.iter().map(|lately| rank(&lately.doing)).max().unwrap_or(0);
        let stays = self
            .lately
            .iter()
            .find(|lately| Some(&lately.kind) == self.shown.as_ref() && rank(&lately.doing) == most);
        let best = stays.or_else(|| {
            self.lately
                .iter()
                .filter(|lately| rank(&lately.doing) == most)
                .max_by(|a, b| a.seen.total_cmp(&b.seen))
        })?;
        self.shown = Some(best.kind.clone());
        best.doing.clone().map(|doing| Doing {
            mood: doing.mood,
            says: format!("{}{BY_TURNS}", doing.says),
        })
    }
}

/// The smallest current that counts as a current: a microampere.
const FLOWS: f64 = 1e-6;

/// What the part is doing right now. `heard` is whether the sound of the application is
/// on: a buzzer that sounds in the circuit is not heard without it. Nothing for a part
/// whose figures say all there is to say.
pub fn doing(kind: &PartKind, live: &PartLive, heard: bool) -> Option<Doing> {
    let volts = |pin: usize| f64::from(live.volts[pin]);
    let amps = |pin: usize| f64::from(live.amps[pin]);
    let across = volts(0) - volts(1);
    let through = amps(0);
    // What is measured is written as a reading, with all its digits whatever they are;
    // what a part is made for, the short way.
    let v = |value: f64| format_reading(value, "V");
    let a = |value: f64| format_reading(value, "A");
    match kind {
        PartKind::Buzzer { active, .. } => {
            if live.loud > 0.02 {
                let pitch = format_si(f64::from(live.pitch), "Hz");
                return if heard {
                    works(format!("Sounding at {pitch}."))
                } else {
                    works(format!(
                        "Sounding at {pitch}, but the sound of Kislap is switched off: press the speaker at the top right to hear it."
                    ))
                };
            }
            if *active {
                if across < -0.4 {
                    wrong(
                        "Silent: it is the wrong way round. Its + leg has to be on the side of the supply's plus. Press X to mirror it, or swap its two wires.",
                    )
                } else if across >= BUZZER_STARTS {
                    // It has what it needs: the circuit is being held, and holds its sound.
                    rests("It has its voltage, and sounds while the circuit runs: press Space to let it run.")
                } else if across > 0.15 {
                    wrong(format!(
                        "Silent: only {} across it. It starts at about {} and is made for 5 V. Something in series with it is taking the rest: connect it straight across the supply, or switch it with a transistor.",
                        v(across),
                        format_si(BUZZER_STARTS, "V")
                    ))
                } else {
                    rests(
                        "Silent: no voltage across it. Close a loop from the plus of a supply, through it, and back to the minus.",
                    )
                }
            } else if across.abs() > 0.3 {
                wrong(
                    "Silent, and on a steady voltage that is right: a passive buzzer is a small speaker, and a steady voltage only moves it once. Drive it with something that switches (a generator set to a square wave of 2 kHz, two transistors that take turns, a board with tone), or change its kind to Active.",
                )
            } else {
                rests("Silent: nothing drives it. It needs a voltage that goes up and down a few thousand times a second.")
            }
        }
        PartKind::Led { color } => {
            if live.glow > 0.02 {
                if live.stressed {
                    wrong(format!("Lit, with {} through it, which is too much: it is getting hot. Give it a larger resistor.", a(through)))
                } else {
                    works(format!("Lit, with {} through it.", a(through)))
                }
            } else if across < -0.5 {
                wrong(
                    "Dark: it is the wrong way round. Current passes only from its anode, the flat side of the triangle, to its cathode, the bar. Press X to mirror it.",
                )
            } else if across > 0.3 {
                wrong(format!(
                    "Dark: {} across it is not enough. A {} LED begins to light at about {}.",
                    v(across),
                    color.name().to_lowercase(),
                    format_si(color.forward_volts(), "V")
                ))
            } else {
                rests("Dark: no voltage across it. Is the loop closed, and a switch in it on?")
            }
        }
        PartKind::Diode { .. } => {
            if through > FLOWS && across > 0.1 {
                works(format!("Conducting: {} passes, and it drops {}.", a(through), v(across)))
            } else if across < -0.1 {
                rests(format!("Blocking: {} is across it the wrong way, and nothing passes. That is what it is for.", v(-across)))
            } else {
                rests("No voltage across it, so nothing passes.")
            }
        }
        PartKind::Zener { volts: rated } => {
            if -across > 0.95 * rated {
                works(format!("Holding {}: it conducts backwards and keeps that voltage across itself.", v(-across)))
            } else if through > FLOWS && across > 0.4 {
                works(format!("Conducting forwards, as an ordinary diode does: it drops {}.", v(across)))
            } else {
                rests(format!("Below its voltage: with {} across it backwards it passes nothing. It begins at {}.", v((-across).max(0.0)), format_si(*rated, "V")))
            }
        }
        PartKind::Switch { closed } => {
            if !*closed {
                rests("Open: no current passes. Click it to close it.")
            } else if through.abs() > FLOWS {
                works(format!("Closed: {} passes.", a(through.abs())))
            } else {
                rests("Closed, but nothing flows: the loop is open somewhere else.")
            }
        }
        PartKind::PushButton { pressed } => {
            if !*pressed {
                rests("Not pressed: no current passes. Press and hold it with the mouse.")
            } else if through.abs() > FLOWS {
                works(format!("Pressed: {} passes.", a(through.abs())))
            } else {
                rests("Pressed, but nothing flows: the loop is open somewhere else.")
            }
        }
        PartKind::Battery { .. } => {
            // What it delivers leaves by its plus leg.
            let out = -through;
            if out > FLOWS {
                works(format!("Delivering {} at {}: {}.", a(out), v(across), format_reading(out * across, "W")))
            } else if out < -FLOWS {
                wrong(format!("Current is being pushed into it backwards, {}: another source is stronger.", a(-out)))
            } else {
                rests("Nothing draws from it: no loop is closed from its plus to its minus.")
            }
        }
        PartKind::Resistor { .. } | PartKind::Potentiometer { .. } | PartKind::Sensor { .. } | PartKind::Inductor { .. } => {
            if through.abs() < 1e-9 && across.abs() < 1e-6 {
                rests("No current: nothing is driving it. One of its ends may not be joined to anything.")
            } else {
                None
            }
        }
        PartKind::Capacitor { .. } | PartKind::VarCap { .. } => {
            if through.abs() > FLOWS {
                works(format!(
                    "{}: {} flows, and it holds {} now.",
                    if through * across >= 0.0 { "Charging" } else { "Discharging" },
                    a(through.abs()),
                    v(across)
                ))
            } else if across.abs() > 0.01 {
                rests(format!("Charged to {}: no current flows now. Once it is full, a capacitor passes no DC.", v(across)))
            } else {
                rests("Empty: no voltage across it yet.")
            }
        }
        PartKind::Npn { .. } | PartKind::Pnp { .. } => {
            // Collector, base, emitter. A PNP is the same with every sign turned.
            let sign = if matches!(kind, PartKind::Npn { .. }) { 1.0 } else { -1.0 };
            let base = sign * (volts(1) - volts(2));
            let span = sign * (volts(0) - volts(2));
            let collector = sign * amps(0);
            if collector > FLOWS && span < 0.3 {
                works(format!("Fully on: {} through it, and only {} left across it. It is a closed switch.", a(collector), v(span)))
            } else if collector > FLOWS {
                works(format!("Conducting: {} through it, set by {} into its base.", a(collector), a((sign * amps(1)).abs())))
            } else if base < 0.5 {
                rests(format!("Off: its base is {} from its emitter. It begins to conduct at about 0.65 V.", v(base)))
            } else {
                rests("Its base is driven, but nothing can flow through its collector: that loop is open.")
            }
        }
        PartKind::Nmos { .. } | PartKind::Pmos { .. } => {
            // Drain, gate, source.
            let sign = if matches!(kind, PartKind::Nmos { .. }) { 1.0 } else { -1.0 };
            let gate = sign * (volts(1) - volts(2));
            let drain = sign * amps(0);
            if drain > FLOWS {
                works(format!("On: {} from drain to source, with {} on its gate.", a(drain), v(gate)))
            } else if gate < 1.0 {
                rests(format!("Off: {} on its gate is below its threshold.", v(gate)))
            } else {
                rests("Its gate is high enough, but nothing can flow through it: that loop is open.")
            }
        }
        PartKind::OpAmp { model } => {
            // IN+, IN-, OUT, V+, V-. What it gives at its output it makes out of its
            // supply: the first thing to look at when an amplifier that is drawn right
            // gives nothing.
            let spec = model.model();
            let (upper, lower, out) = (volts(3), volts(4), volts(2));
            let supply = upper - lower;
            if supply < -0.6 {
                wrong(format!(
                    "Its supply is the wrong way round: the pin marked + is {} below the pin marked -. Swap what feeds the two. A real one does not survive that.",
                    v(-supply)
                ))
            } else if supply < spec.drop_high + spec.drop_low + 1.0 {
                wrong(format!(
                    "It has no supply to work from: {} between its two supply pins. Its output is made out of its supply. Feed the pin marked + from the plus of a battery, and the pin marked - from the minus of one or from ground.",
                    v(supply)
                ))
            } else if out > upper - spec.drop_high - 0.05 {
                works(format!(
                    "Its output is as high as it goes: {}, which is {} below its supply. Asked for more than that, it clips.",
                    v(out),
                    v(upper - out)
                ))
            } else if out < lower + spec.drop_low + 0.05 {
                works(format!(
                    "Its output is as low as it goes: {}, which is {} above its lower supply. Asked for less than that, it clips.",
                    v(out),
                    v(out - lower)
                ))
            } else {
                works(format!(
                    "Working: its output is at {}, and its two inputs are {} apart.",
                    v(out),
                    v((volts(0) - volts(1)).abs())
                ))
            }
        }
        PartKind::Unit { number, .. } => crate::units::doing(crate::units::def(number), live),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::LedColor;

    fn live(plus: f32, minus: f32, amps: f32) -> PartLive {
        let mut live = PartLive::default();
        live.volts[0] = plus;
        live.volts[1] = minus;
        live.amps[0] = amps;
        live.amps[1] = -amps;
        live
    }

    /// What an LED is doing while it is lit, with this current, and while it is dark.
    fn lit(milliamps: f32) -> Option<Doing> {
        let mut live = live(1.9, 0.0, milliamps / 1000.0);
        live.glow = 0.8;
        doing(&PartKind::Led { color: LedColor::Red }, &live, true)
    }

    fn dark() -> Option<Doing> {
        doing(&PartKind::Led { color: LedColor::Red }, &live(0.0, 0.0, 0.0), true)
    }

    #[test]
    fn figures_are_taken_out_of_what_is_said() {
        assert_eq!(kind_of("Lit, with 9.5 mA through it."), "Lit, with # through it.");
        assert_eq!(kind_of("Lit, with 950 µA through it."), "Lit, with # through it.");
        assert_eq!(kind_of("Delivering 12 mA at 8.98 V: 108 mW."), "Delivering # at #: #.");
        assert_eq!(kind_of("Blocking: -3.2 V is across it."), "Blocking: # is across it.");
        assert_eq!(kind_of("Sounding at 2.3 kHz."), "Sounding at #.");
        // A word that is no unit stays.
        assert_eq!(kind_of("It begins to conduct at about 0.65 V. Then 2 legs."), "It begins to conduct at about #. Then # legs.");
    }

    #[test]
    fn what_a_part_does_is_said_at_once_while_it_stays() {
        let mut steady = Steady::default();
        assert_eq!(steady.say(lit(9.5), 0.0), lit(9.5));
        // Its figures are written anew a few times a second, not sixty.
        assert_eq!(steady.say(lit(9.6), 0.1), lit(9.5));
        assert_eq!(steady.say(lit(9.7), 0.5), lit(9.7));
        // One change is said the moment it happens.
        assert_eq!(steady.say(dark(), 0.6), dark());
        assert_eq!(steady.say(dark(), 3.0), dark());
    }

    #[test]
    fn what_a_part_does_by_turns_is_said_once_and_stays() {
        let mut steady = Steady::default();
        let mut said = Vec::new();
        // An LED that blinks: half a second lit, half a second dark, sixty frames a second.
        for frame in 0..600 {
            let clock = f64::from(frame) / 60.0;
            let on = (frame / 30) % 2 == 0;
            let says = steady.say(if on { lit(9.5) } else { dark() }, clock).map(|doing| doing.says);
            if said.last() != Some(&says) {
                said.push(says);
            }
        }
        // Lit, dark once, and from the second change on that it is lit by turns.
        assert_eq!(said.len(), 3, "{said:?}");
        let last = said[2].as_ref().unwrap();
        assert!(last.starts_with("Lit, with 9.50 mA through it.") && last.ends_with(BY_TURNS), "{last}");

        // When it stays dark, that is said after a moment, and plainly.
        let mut stopped = None;
        for frame in 600..900 {
            let clock = f64::from(frame) / 60.0;
            if steady.say(dark(), clock) == dark() {
                stopped = Some(clock - 10.0);
                break;
            }
        }
        assert!(stopped.is_some_and(|after| (0.5..=2.0).contains(&after)), "{stopped:?}");
    }

    #[test]
    fn a_resistor_in_a_circuit_that_blinks_is_not_said_to_be_left_out() {
        let resistor = PartKind::Resistor {
            ohms: 220.0,
            watts: 0.25,
            make: Default::default(),
        };
        let mut steady = Steady::default();
        let mut boxes = 0;
        let mut before = false;
        for frame in 0..600 {
            let clock = f64::from(frame) / 60.0;
            let on = (frame / 30) % 2 == 0;
            let now = doing(&resistor, &if on { live(1.4, 0.0, 0.0064) } else { live(0.0, 0.0, 0.0) }, true);
            let said = steady.say(now, clock).is_some();
            if said != before {
                boxes += 1;
                before = said;
            }
        }
        // "No current: nothing is driving it" comes once, goes, and does not come back.
        assert_eq!(boxes, 2);
        assert!(!before);
    }

    #[test]
    fn a_buzzer_that_is_silent_says_why() {
        let active = PartKind::Buzzer { active: true, smd: false };
        let backwards = doing(&active, &live(0.0, 9.0, -0.045), true).unwrap();
        assert_eq!(backwards.mood, Mood::Wrong);
        assert!(backwards.says.contains("wrong way round"), "{}", backwards.says);
        let starved = doing(&active, &live(1.1, 0.0, 0.005), true).unwrap();
        assert_eq!(starved.mood, Mood::Wrong);
        assert!(starved.says.contains("only 1.10 V"), "{}", starved.says);
        assert_eq!(doing(&active, &live(0.0, 0.0, 0.0), true).unwrap().mood, Mood::Rests);

        let mut sounding = live(5.0, 0.0, 0.025);
        sounding.loud = 0.9;
        sounding.pitch = 2300.0;
        assert_eq!(doing(&active, &sounding, true).unwrap().says, "Sounding at 2.3 kHz.");
        assert!(doing(&active, &sounding, false).unwrap().says.contains("switched off"));

        // A passive one on a battery is silent by its nature, and is told so.
        let passive = PartKind::Buzzer { active: false, smd: false };
        let steady = doing(&passive, &live(9.0, 0.0, 0.2), true).unwrap();
        assert_eq!(steady.mood, Mood::Wrong);
        assert!(steady.says.contains("Active"), "{}", steady.says);
    }

    #[test]
    fn an_led_that_is_dark_says_why() {
        let led = PartKind::Led { color: LedColor::Red };
        assert!(doing(&led, &live(0.0, 5.0, 0.0), true).unwrap().says.contains("wrong way round"));
        assert!(doing(&led, &live(1.2, 0.0, 0.0), true).unwrap().says.contains("not enough"));
        let mut lit = live(1.9, 0.0, 0.015);
        lit.glow = 0.8;
        assert_eq!(doing(&led, &lit, true).unwrap().mood, Mood::Works);
    }

    #[test]
    fn a_transistor_says_whether_it_is_on() {
        let npn = PartKind::npn("2N3904");
        let mut off = PartLive::default();
        off.volts[0] = 9.0;
        assert!(doing(&npn, &off, true).unwrap().says.starts_with("Off"));
        let mut on = PartLive::default();
        on.volts[..3].copy_from_slice(&[0.1, 0.7, 0.0]);
        on.amps[..3].copy_from_slice(&[0.02, 0.001, -0.021]);
        assert!(doing(&npn, &on, true).unwrap().says.starts_with("Fully on"));
        // A PNP: the same, with every sign turned.
        let pnp = PartKind::pnp("2N3906");
        let mut on = PartLive::default();
        on.volts[..3].copy_from_slice(&[8.9, 8.3, 9.0]);
        on.amps[..3].copy_from_slice(&[-0.02, -0.001, 0.021]);
        assert!(doing(&pnp, &on, true).unwrap().says.starts_with("Fully on"));
    }

    // ---- Every part of the list, in the smallest circuit that should make it do something.

    use crate::doc::{Doc, PartId, Wire, P};
    use crate::netlist::{Issue, Netlist};
    use kislap_sim::{SimOptions, Simulator};

    /// A circuit of parts tied pin to pin by wires that run straight between them, the
    /// parts far enough apart, and on a curve, so that no wire passes over a pin by chance.
    struct Rig {
        doc: Doc,
    }

    impl Rig {
        fn new() -> Self {
            Self { doc: Doc::default() }
        }

        /// Puts a part down and returns it with where its pins are.
        fn put(&mut self, kind: PartKind) -> (PartId, Vec<P>) {
            let count = self.doc.parts.len() as i32;
            let at = P::new(53 * count * count + 7 * count, 40 * count);
            let id = self.doc.add_part(kind, at, 0, false);
            (id, self.doc.part(id).unwrap().pin_positions())
        }

        /// Joins every one of these points to the first of them.
        fn tie(&mut self, points: &[P]) {
            for point in &points[1..] {
                self.doc.wires.push(Wire { a: points[0], b: *point });
            }
        }

        /// A battery of this voltage with its minus on ground: where its plus and ground are.
        fn supply(&mut self, volts: f64) -> (P, P) {
            let (_, battery) = self.put(PartKind::Battery { volts, ohms: 0.1 });
            let (_, ground) = self.put(PartKind::Ground);
            self.tie(&[battery[1], ground[0]]);
            (battery[0], battery[1])
        }

        /// The circuit worked out and run for `seconds` of its own time.
        fn run(&self, seconds: f64) -> Ran {
            let netlist = Netlist::build(&self.doc);
            let open: Vec<&Issue> = netlist
                .issues
                .iter()
                .filter(|issue| matches!(issue, Issue::OpenPin { .. } | Issue::NoGround { .. }))
                .collect();
            assert!(open.is_empty(), "the rig is not wired as meant: {open:?}");
            let options = SimOptions {
                dt_max: seconds / 400.0,
                ..SimOptions::checked()
            };
            let mut sim = Simulator::new(&netlist.circuit, options).unwrap();
            sim.run_until(seconds, 4_000_000).unwrap();
            Ran { netlist, sim }
        }
    }

    struct Ran {
        netlist: Netlist,
        sim: Simulator,
    }

    impl Ran {
        fn volts(&self, at: P) -> f64 {
            self.sim.node_voltage(self.netlist.node_at(at).unwrap())
        }

        /// The current into a pin of a part.
        fn amps(&self, part: PartId, pin: usize) -> f64 {
            self.sim.pin_current(self.netlist.part_device[&part], pin)
        }

        /// What the simulation says of a part, as the panel is given it.
        fn live(&self, part: PartId, pins: &[P]) -> PartLive {
            let mut live = PartLive::default();
            for (index, pin) in pins.iter().enumerate().take(5) {
                live.volts[index] = self.volts(*pin) as f32;
                live.amps[index] = self.amps(part, index) as f32;
            }
            live
        }
    }

    /// A two-legged part in series with a resistor across a supply: the current through it,
    /// the voltage across it, and what the panel would say of it.
    fn in_series(kind: PartKind, volts: f64, ohms: f64, seconds: f64, turned: bool) -> (f64, f64, Option<Doing>) {
        let mut rig = Rig::new();
        let (plus, minus) = rig.supply(volts);
        let (_, resistor) = rig.put(PartKind::Resistor { ohms, watts: 0.25, make: Default::default() });
        let (part, pins) = rig.put(kind.clone());
        let (first, second) = if turned { (pins[1], pins[0]) } else { (pins[0], pins[1]) };
        rig.tie(&[plus, resistor[0]]);
        rig.tie(&[resistor[1], first]);
        rig.tie(&[second, minus]);
        let ran = rig.run(seconds);
        let mut live = ran.live(part, &pins);
        // What the application adds from the current: the light of an LED.
        if matches!(kind, PartKind::Led { .. }) && live.amps[0] > 1e-4 {
            live.glow = 0.5;
        }
        (ran.amps(part, 0), ran.volts(pins[0]) - ran.volts(pins[1]), doing(&kind, &live, true))
    }

    /// A transistor as a switch: its second pin driven through 10 kΩ from the rail that
    /// switches it on, a 1 kΩ load in its first pin. Returns the current in the load.
    fn switched(kind: PartKind, on: bool) -> (f64, Option<Doing>) {
        let rises = matches!(kind, PartKind::Npn { .. } | PartKind::Nmos { .. });
        let mut rig = Rig::new();
        let (plus, minus) = rig.supply(9.0);
        let (part, pins) = rig.put(kind.clone());
        let (_, load) = rig.put(PartKind::Resistor { ohms: 1000.0, watts: 0.25, make: Default::default() });
        let (_, drive) = rig.put(PartKind::Resistor { ohms: 10_000.0, watts: 0.25, make: Default::default() });
        // An NPN or an N-channel MOSFET sits on ground with its load to the plus; the
        // other two sit on the plus with their load to ground.
        let (rail, far) = if rises { (minus, plus) } else { (plus, minus) };
        rig.tie(&[pins[2], rail]);
        rig.tie(&[pins[0], load[0]]);
        rig.tie(&[load[1], far]);
        rig.tie(&[pins[1], drive[0]]);
        rig.tie(&[drive[1], if on { far } else { rail }]);
        let ran = rig.run(2e-3);
        (ran.amps(part, 0).abs(), doing(&kind, &ran.live(part, &pins), true))
    }

    fn mood(doing: &Option<Doing>) -> Option<Mood> {
        doing.as_ref().map(|doing| doing.mood)
    }

    /// An op-amp says what is wrong with its supply: the wrong way round, or none. That is
    /// the mistake behind "the same circuit gives another answer here": copied from a
    /// program in which the symbol had been turned over, its two supply pins are the other
    /// way, the amplifier gives a few millivolts, and until it said so nobody knew why.
    #[test]
    fn an_op_amp_says_when_its_supply_is_wrong() {
        let kind = PartKind::OpAmp { model: crate::doc::OpAmpType::Lm741 };
        // A follower of 1 V. Its supply is two batteries of 15 V about ground: the right
        // way, the wrong way round, or not there at all.
        let look = |right: bool, fed: bool| {
            let mut rig = Rig::new();
            let (above, ground) = rig.supply(15.0);
            let (_, below) = rig.put(PartKind::Battery { volts: 15.0, ohms: 0.1 });
            rig.tie(&[ground, below[0]]);
            let (_, signal) = rig.put(PartKind::Battery { volts: 1.0, ohms: 0.1 });
            rig.tie(&[ground, signal[1]]);
            let (part, pins) = rig.put(kind.clone());
            let (_, load) = rig.put(PartKind::Resistor { ohms: 10_000.0, watts: 0.25, make: Default::default() });
            rig.tie(&[signal[0], pins[0]]);
            rig.tie(&[pins[2], pins[1], load[0]]);
            rig.tie(&[ground, load[1]]);
            if fed {
                let (upper, lower) = if right { (above, below[1]) } else { (below[1], above) };
                rig.tie(&[upper, pins[3]]);
                rig.tie(&[lower, pins[4]]);
            } else {
                // Its two supply pins on ground, and each battery on a resistor of its own.
                rig.tie(&[ground, pins[3], pins[4]]);
                for end in [above, below[1]] {
                    let (_, idle) = rig.put(PartKind::Resistor { ohms: 10_000.0, watts: 0.25, make: Default::default() });
                    rig.tie(&[end, idle[0]]);
                    rig.tie(&[ground, idle[1]]);
                }
            }
            let ran = rig.run(5e-3);
            (ran.volts(pins[2]), doing(&kind, &ran.live(part, &pins), true))
        };
        let (out, says) = look(true, true);
        assert!((out - 1.0).abs() < 0.01 && mood(&says) == Some(Mood::Works), "{out} V: {says:?}");
        let (out, says) = look(false, true);
        assert!(out.abs() < 0.1, "{out} V out with its supply the wrong way round");
        let said = says.as_ref().map_or("", |doing| doing.says.as_str());
        assert!(mood(&says) == Some(Mood::Wrong) && said.contains("wrong way round") && said.contains("30"), "{says:?}");
        let (_, says) = look(true, false);
        let said = says.as_ref().map_or("", |doing| doing.says.as_str());
        assert!(mood(&says) == Some(Mood::Wrong) && said.contains("no supply"), "{says:?}");
    }

    #[test]
    fn every_part_of_the_list_does_something_in_its_smallest_circuit() {
        let mut elsewhere = Vec::new();
        for (_, kinds) in crate::app::catalog() {
            for (kind, label) in kinds {
                match &kind {
                    PartKind::Battery { volts, .. } => {
                        // Across 1 kΩ it delivers its voltage over a thousand ohms.
                        let mut rig = Rig::new();
                        let (part, pins) = rig.put(kind.clone());
                        let (_, ground) = rig.put(PartKind::Ground);
                        let (_, load) = rig.put(PartKind::Resistor { ohms: 1000.0, watts: 0.25, make: Default::default() });
                        rig.tie(&[pins[0], load[0]]);
                        rig.tie(&[pins[1], load[1], ground[0]]);
                        let ran = rig.run(1e-3);
                        let out = -ran.amps(part, 0);
                        assert!((out / (volts / 1000.0) - 1.0).abs() < 0.01, "{label}: {out} A");
                        assert_eq!(mood(&doing(&kind, &ran.live(part, &pins), true)), Some(Mood::Works), "{label}");
                    }
                    PartKind::FunctionGen { freq, .. } => {
                        // Over a period, its output swings both ways across 1 kΩ.
                        let mut rig = Rig::new();
                        let (_, pins) = rig.put(kind.clone());
                        let (_, ground) = rig.put(PartKind::Ground);
                        let (_, load) = rig.put(PartKind::Resistor { ohms: 1000.0, watts: 0.25, make: Default::default() });
                        rig.tie(&[pins[0], load[0]]);
                        rig.tie(&[pins[1], load[1], ground[0]]);
                        let netlist = Netlist::build(&rig.doc);
                        let node = netlist.node_at(pins[0]).unwrap();
                        let options = SimOptions { dt_max: 1.0 / (freq * 60.0), ..SimOptions::checked() };
                        let mut sim = Simulator::new(&netlist.circuit, options).unwrap();
                        let (mut low, mut high) = (0.0f64, 0.0f64);
                        while sim.time() < 2.0 / freq {
                            sim.step().unwrap();
                            low = low.min(sim.node_voltage(node));
                            high = high.max(sim.node_voltage(node));
                        }
                        assert!(high > 0.5 && low < -0.5, "{label}: from {low} V to {high} V");
                    }
                    PartKind::Resistor { .. } | PartKind::Sensor { .. } | PartKind::Inductor { .. } | PartKind::Ammeter => {
                        let (amps, _, _) = in_series(kind.clone(), 9.0, 1000.0, 2e-3, false);
                        assert!(amps > 1e-5, "{label}: {amps} A");
                    }
                    PartKind::Potentiometer { .. } => {
                        // Across a supply, its wiper at the middle stands at half of it.
                        let mut rig = Rig::new();
                        let (plus, minus) = rig.supply(9.0);
                        let (_, pins) = rig.put(kind.clone());
                        let (_, meter) = rig.put(PartKind::Voltmeter);
                        rig.tie(&[plus, pins[0]]);
                        rig.tie(&[minus, pins[1], meter[1]]);
                        rig.tie(&[pins[2], meter[0]]);
                        let ran = rig.run(1e-3);
                        assert!((ran.volts(pins[2]) - 4.5).abs() < 0.05, "{label}: {} V", ran.volts(pins[2]));
                    }
                    PartKind::Capacitor { farads, .. } | PartKind::VarCap { farads, .. } => {
                        // Through 1 kΩ it charges to the supply, and then passes nothing.
                        let (amps, across, says) = in_series(kind.clone(), 9.0, 1000.0, 12.0 * 1000.0 * farads, false);
                        assert!(across > 8.9, "{label}: charged to {across} V");
                        assert!(amps.abs() < 1e-4, "{label}: {amps} A still flows");
                        assert_eq!(mood(&says), Some(Mood::Rests), "{label}: {says:?}");
                    }
                    PartKind::Diode { .. } | PartKind::Led { .. } => {
                        // Forwards it conducts; backwards it does not, and says why.
                        let (amps, _, says) = in_series(kind.clone(), 9.0, 470.0, 2e-3, false);
                        assert!(amps > 5e-3, "{label}: {amps} A forwards");
                        assert_eq!(mood(&says), Some(Mood::Works), "{label}: {says:?}");
                        let (amps, _, says) = in_series(kind.clone(), 9.0, 470.0, 2e-3, true);
                        assert!(amps.abs() < 1e-3, "{label}: {amps} A backwards");
                        assert_ne!(mood(&says), Some(Mood::Works), "{label}: {says:?}");
                    }
                    PartKind::Zener { volts } => {
                        // Backwards, it holds its voltage.
                        let (_, across, says) = in_series(kind.clone(), 9.0, 470.0, 2e-3, true);
                        assert!((-across - volts).abs() < 0.3, "{label}: holds {} V", -across);
                        assert_eq!(mood(&says), Some(Mood::Works), "{label}: {says:?}");
                    }
                    PartKind::Npn { .. } | PartKind::Pnp { .. } | PartKind::Nmos { .. } | PartKind::Pmos { .. } => {
                        let (amps, says) = switched(kind.clone(), true);
                        assert!(amps > 5e-3, "{label}: {amps} A when it is switched on");
                        assert_eq!(mood(&says), Some(Mood::Works), "{label}: {says:?}");
                        let (amps, says) = switched(kind.clone(), false);
                        assert!(amps < 1e-5, "{label}: {amps} A when it is switched off");
                        assert_eq!(mood(&says), Some(Mood::Rests), "{label}: {says:?}");
                    }
                    PartKind::OpAmp { .. } => {
                        // A follower: its output is where its plus input is.
                        let mut rig = Rig::new();
                        let (plus, minus) = rig.supply(9.0);
                        let (_, below) = rig.put(PartKind::Battery { volts: 9.0, ohms: 0.1 });
                        rig.tie(&[minus, below[0]]);
                        let (_, upper) = rig.put(PartKind::Resistor { ohms: 7000.0, watts: 0.25, make: Default::default() });
                        let (_, lower) = rig.put(PartKind::Resistor { ohms: 2000.0, watts: 0.25, make: Default::default() });
                        let (_, pins) = rig.put(kind.clone());
                        let (_, load) = rig.put(PartKind::Resistor { ohms: 10_000.0, watts: 0.25, make: Default::default() });
                        rig.tie(&[plus, upper[0], pins[3]]);
                        rig.tie(&[upper[1], lower[0], pins[0]]);
                        rig.tie(&[minus, lower[1], load[1]]);
                        rig.tie(&[below[1], pins[4]]);
                        rig.tie(&[pins[2], pins[1], load[0]]);
                        let ran = rig.run(5e-3);
                        assert!((ran.volts(pins[2]) - 2.0).abs() < 0.05, "{label}: {} V out", ran.volts(pins[2]));
                        let part = rig.doc.parts.iter().find(|part| part.kind == kind).expect("the amplifier").id;
                        assert_eq!(mood(&doing(&kind, &ran.live(part, &pins), true)), Some(Mood::Works), "{label}");
                    }
                    PartKind::Buzzer { active: true, .. } => {
                        // Straight across a battery, the right way round, it has the
                        // voltage it starts at and more; turned, it says so.
                        let (amps, across, _) = in_series(kind.clone(), 9.0, 1.0, 2e-3, false);
                        assert!(across > BUZZER_STARTS && amps > 0.01, "{label}: {across} V, {amps} A");
                        let (_, _, says) = in_series(kind.clone(), 9.0, 1.0, 2e-3, true);
                        assert_eq!(mood(&says), Some(Mood::Wrong), "{label}: {says:?}");
                    }
                    PartKind::Buzzer { active: false, .. } => {
                        // On a battery it is silent by its nature, and says what to do.
                        let (amps, _, says) = in_series(kind.clone(), 9.0, 100.0, 2e-3, false);
                        assert!(amps > 0.01, "{label}: {amps} A");
                        assert_eq!(mood(&says), Some(Mood::Wrong), "{label}: {says:?}");
                    }
                    PartKind::Switch { .. } => {
                        let (amps, _, says) = in_series(PartKind::Switch { closed: true }, 9.0, 1000.0, 1e-3, false);
                        assert!(amps.abs() > 8e-3, "{label}: {amps} A closed");
                        assert_eq!(mood(&says), Some(Mood::Works));
                        let (amps, _, _) = in_series(PartKind::Switch { closed: false }, 9.0, 1000.0, 1e-3, false);
                        assert!(amps.abs() < 1e-6, "{label}: {amps} A open");
                    }
                    PartKind::PushButton { .. } => {
                        let (amps, _, _) = in_series(PartKind::PushButton { pressed: true }, 9.0, 1000.0, 1e-3, false);
                        assert!(amps.abs() > 8e-3, "{label}: {amps} A pressed");
                        let (amps, _, _) = in_series(PartKind::PushButton { pressed: false }, 9.0, 1000.0, 1e-3, false);
                        assert!(amps.abs() < 1e-6, "{label}: {amps} A let go");
                    }
                    PartKind::Voltmeter => {
                        let mut rig = Rig::new();
                        let (plus, minus) = rig.supply(9.0);
                        let (_, pins) = rig.put(kind.clone());
                        rig.tie(&[plus, pins[0]]);
                        rig.tie(&[minus, pins[1]]);
                        let ran = rig.run(1e-3);
                        assert!((ran.volts(pins[0]) - ran.volts(pins[1]) - 9.0).abs() < 0.01, "{label}");
                    }
                    PartKind::IrPair { .. } => {
                        // With a thing in front, its transistor conducts and pulls its
                        // collector down; with nothing there, the collector is up.
                        let collector = |near: f64| {
                            let mut rig = Rig::new();
                            let (plus, minus) = rig.supply(5.0);
                            let (_, pins) = rig.put(PartKind::IrPair { near });
                            let (_, lamp) = rig.put(PartKind::Resistor { ohms: 220.0, watts: 0.25, make: Default::default() });
                            let (_, pull) = rig.put(PartKind::Resistor { ohms: 10_000.0, watts: 0.25, make: Default::default() });
                            rig.tie(&[plus, lamp[0], pull[0]]);
                            rig.tie(&[lamp[1], pins[0]]);
                            rig.tie(&[pull[1], pins[2]]);
                            rig.tie(&[minus, pins[1], pins[3]]);
                            rig.run(2e-3).volts(pins[2])
                        };
                        let (far, near) = (collector(0.0), collector(1.0));
                        assert!(far > 4.0 && near < 1.5, "{label}: {far} V with nothing there, {near} V with something");
                    }
                    // A ground does nothing by itself; and the boards, the chips, their
                    // programmers and the crystal are run, programs and all, by the tests
                    // of `live.rs` and of the examples that use them.
                    PartKind::Ground
                    | PartKind::Label { .. }
                    | PartKind::Board { .. }
                    | PartKind::Esp { .. }
                    | PartKind::Oled
                    | PartKind::Tiny { .. }
                    | PartKind::Pic { .. }
                    | PartKind::Programmer { .. }
                    | PartKind::Seat { .. }
                    | PartKind::Crystal { .. } => elsewhere.push(label),
                    // The parts of `units.rs` are each run in its smallest circuit by the
                    // tests there, with what looks after them beside the solver.
                    PartKind::Unit { .. } => {}
                }
            }
        }
        assert_eq!(
            elsewhere,
            [
                "Ground",
                "Net label",
                "Arduino Nano",
                "ESP32-S3 SuperMini",
                "ESP32-C3 SuperMini",
                "ESP32 DevKit V1",
                "OLED display",
                "ATtiny85",
                "PIC16F877A",
                "PIC16F84A",
                "PICkit 3",
                "Programming seat",
                "mikroProg",
                "Crystal"
            ]
        );
    }
}
