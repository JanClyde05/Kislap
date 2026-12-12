//! What every circuit that comes with Kislap gives, written down.
//!
//! A sum holds a circuit of the textbook to what a student works out by hand, and the page
//! of sums holds every figure of those from one version of Kislap to the next
//! (`byhand.rs`, `docs/CALCULATIONS.md`). The circuits of the menu have no sum. What one of
//! them gives at a moment nobody wrote down could move from one version to the next, and
//! nothing would say so: a change to the solver or to the model of a part that stays
//! inside what every sum allows.
//!
//! So each of them is left to itself for a while and then watched for a while of its own
//! time, and what every wire of it stood at is printed: the least, the mean and the most,
//! and with them the heat its parts gave off. `tools/figures_ledger.py` writes those lines
//! into `docs/FIGURES.md`, and the regular check holds every figure of a run against that
//! page, to one in its last place. A figure that moves needs its reason in
//! `tools/figures-moved.txt` before the page is written again.
//!
//! Nothing here says that a figure is right. It says that it is what it was.

#[cfg(test)]
mod tests {
    use crate::doc::{Doc, PartKind, P};
    use crate::examples::EXAMPLES;
    use crate::live::Bench;
    use crate::netlist::Netlist;
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    /// How often a circuit is looked at in the while it is watched.
    const LOOKS: usize = 400;
    /// Below this nothing is told apart, in volts or in watts: it is what is left of a sum
    /// that should have come to nothing.
    const FLOOR: f64 = 1e-9;
    /// How many circuits are run at a time.
    const AT_ONCE: usize = 4;

    /// The least, the most and the sum of what was seen of one thing.
    #[derive(Clone, Copy)]
    struct Seen {
        least: f64,
        most: f64,
        sum: f64,
    }

    impl Seen {
        const NOTHING: Seen = Seen {
            least: f64::INFINITY,
            most: f64::NEG_INFINITY,
            sum: 0.0,
        };

        fn see(&mut self, value: f64) {
            self.least = self.least.min(value);
            self.most = self.most.max(value);
            self.sum += value;
        }

        /// The three figures as the page has them: in one unit, and to the same place.
        fn said(&self, unit: &str) -> String {
            let largest = self.least.abs().max(self.most.abs());
            format!(
                "{} | {} | {}",
                said(self.least, largest, unit),
                said(self.sum / LOOKS as f64, largest, unit),
                said(self.most, largest, unit)
            )
        }
    }

    /// A figure to the fourth place of the largest that was seen with it, and to nothing
    /// below the floor: 9.000 V, 28.02 mV, 0 nV. The prefix goes by the largest as well, so
    /// that the three figures of a wire read alike.
    fn said(value: f64, largest: f64, unit: &str) -> String {
        let lowest = FLOOR.log10().round() as i32;
        let place = (largest.abs().max(FLOOR).log10().floor() as i32 - 3).max(lowest);
        let step = 10f64.powi(place);
        let mut rounded = (value / step).round() * step;
        if rounded == 0.0 {
            // Nothing has no sign.
            rounded = 0.0;
        }
        let size = largest.abs().max(step);
        let thousand = ((size.log10().floor() as i32).div_euclid(3) * 3).clamp(-12, 6);
        let decimals = (thousand - place).max(0) as usize;
        let prefix = match thousand {
            -12 => "p",
            -9 => "n",
            -6 => "\u{b5}",
            -3 => "m",
            0 => "",
            3 => "k",
            _ => "M",
        };
        format!("{:.*} {prefix}{unit}", decimals, rounded / 10f64.powi(thousand))
    }

    /// For how long a circuit is left to itself first, and for how long it is then
    /// watched, in seconds of its own time: five screens of its oscilloscope and no more
    /// than a tenth of a second, then a hundred screens and no more than two seconds. A
    /// light that blinks once a second is seen lit and dark in that.
    fn whiles(id: &str, doc: &Doc) -> (f64, f64) {
        // The two bridges begin their pulses in the third second of the program.
        let first = if id == "robot" { 3.1 } else { (50.0 * doc.timebase).min(0.1) };
        // The radio has a carrier to follow, a million turns of it in a second: it is
        // watched for five screens, which is a minute less of the computer's time.
        let screens = if id == "radio" { 50.0 } else { 1000.0 };
        (first, (screens * doc.timebase).min(2.0))
    }

    /// The wires of a circuit that two pins or more are on, ground left out, each with its
    /// name and a point on it. A wire goes by the label on it, and where it has none by
    /// the pin on it that comes first in the alphabet: by nothing that changes when the
    /// solver numbers its unknowns another way.
    fn wires(doc: &Doc, netlist: &Netlist) -> Vec<(String, P)> {
        let mut names: BTreeMap<usize, ((u8, String), P)> = BTreeMap::new();
        for part in &doc.parts {
            for (index, pin) in part.kind.pins().iter().enumerate() {
                let at = part.pin_pos(index);
                let Some(&net) = netlist.point_net.get(&at) else {
                    continue;
                };
                if netlist.net_node[net] == kislap_sim::GND || netlist.net_pins[net] < 2 {
                    continue;
                }
                // A part can have two pins of one name, as a bridge has two for what
                // alternates: they are told apart by their order.
                let pins = part.kind.pins();
                let alike = pins.iter().filter(|other| other.name == pin.name).count();
                let which = pins[..index].iter().filter(|other| other.name == pin.name).count() + 1;
                let name = match &part.kind {
                    PartKind::Label { name } => (0, format!("the wire {name}")),
                    _ if alike > 1 => (1, format!("{} {} {which}", part.name, pin.name)),
                    _ => (1, format!("{} {}", part.name, pin.name)),
                };
                match names.get(&net) {
                    Some((held, _)) if *held <= name => {}
                    _ => {
                        names.insert(net, (name, at));
                    }
                }
            }
        }
        let mut wires: Vec<(String, P)> = names.into_values().map(|((_, name), at)| (name.replace('|', "/"), at)).collect();
        wires.sort_by(|a, b| a.0.cmp(&b.0));
        wires
    }

    /// One circuit, watched: the lines it is written down with.
    fn watched(id: &str, doc: &Doc) -> Vec<String> {
        let netlist = Netlist::build(doc);
        let wires = wires(doc, &netlist);
        for pair in wires.windows(2) {
            assert_ne!(pair[0].0, pair[1].0, "{id}: two wires go by one name");
        }
        let (first, long) = whiles(id, doc);
        let mut bench = Bench::new(doc);
        bench.run_to(first);
        let mut seen = vec![Seen::NOTHING; wires.len()];
        let mut heat = Seen::NOTHING;
        for look in 1..=LOOKS {
            bench.run_to(first + long * look as f64 / LOOKS as f64);
            for (seen, (_, at)) in seen.iter_mut().zip(&wires) {
                seen.see(bench.volts(*at));
            }
            let sim = bench.sim();
            heat.see((0..sim.device_count()).map(|device| sim.heat_power(device)).sum());
        }
        assert_eq!(bench.unsettled(), 0, "{id}: a step did not settle");
        let mut lines = vec![format!(
            "watch: {id} | {} | {} | {}",
            doc.title.replace('|', "/"),
            said(first, first, "s"),
            said(long, long, "s")
        )];
        for ((name, _), seen) in wires.iter().zip(&seen) {
            lines.push(format!("gives: {id} | {name} | {}", seen.said("V")));
        }
        lines.push(format!("gives: {id} | the heat of its parts | {}", heat.said("W")));
        lines
    }

    #[test]
    fn a_figure_is_said_to_its_fourth_place_and_to_nothing_below_the_floor() {
        for (value, largest, is) in [
            (9.0, 9.0, "9.000 V"),
            (12.344, 12.344, "12.34 V"),
            (0.02802, 0.02802, "28.02 mV"),
            (-0.5e-3, 0.02802, "-0.50 mV"),
            (123.44, 123.44, "123.4 V"),
            (1234.4, 1234.4, "1.234 kV"),
            (5.0e-6, 5.0e-6, "5.000 \u{b5}V"),
            (3.0e-13, 3.0e-13, "0 nV"),
            (-3.0e-13, 3.0e-13, "0 nV"),
            (4.4e-9, 2.0e-8, "4 nV"),
            (0.0, 9.0, "0.000 V"),
            (0.1, 0.1, "100.0 mV"),
        ] {
            assert_eq!(said(value, largest, "V"), is, "{value} beside {largest}");
        }
    }

    /// Every circuit of the menu, watched, with what it gave printed for the page. The
    /// books of each are read as it is let go of (`laws.rs`), so what is written down is
    /// at least what a circuit could give.
    #[test]
    fn every_circuit_that_comes_with_kislap_says_what_it_gives() {
        let next = AtomicUsize::new(0);
        let said: Mutex<Vec<(usize, Vec<String>)>> = Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..AT_ONCE {
                scope.spawn(|| loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(example) = EXAMPLES.get(index) else {
                        break;
                    };
                    let began = std::time::Instant::now();
                    let lines = watched(example.id, &(example.build)());
                    eprintln!("watched {:14} in {:6.1} s", example.id, began.elapsed().as_secs_f64());
                    said.lock().unwrap().push((index, lines));
                });
            }
        });
        let mut said = said.into_inner().unwrap();
        said.sort_by_key(|(index, _)| *index);
        assert_eq!(said.len(), EXAMPLES.len());
        for (_, lines) in &said {
            // A board with nothing joined to it has no wire, and still gives off heat.
            assert!(lines.len() >= 2, "a circuit that gives nothing: {lines:?}");
            for line in lines {
                println!("{line}");
            }
        }
    }
}
