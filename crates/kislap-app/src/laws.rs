//! The laws no circuit can break, held against every circuit that any test runs.
//!
//! The solver can solve every one of its equations and still show what no circuit could
//! have: the equations are written in one place, and what a part reports of itself (the
//! current in each leg, the heat it gives off, what it holds) in another. So the figures
//! that are shown are held to what holds for every circuit there is, whatever it is made
//! of, at the end of every step (`kislap_sim::Ledger`):
//!
//! - nothing collects at a node: the currents the parts report there add up to nothing;
//! - nothing collects in a part: what goes in at one leg comes out at another;
//! - the power that goes into a part through its legs is, at that moment, the heat it
//!   gives off and the rate at which what it holds grows.
//!
//! No sum is worked by hand for this, and so it reaches every circuit: the books are kept
//! for every bench a test sets up, and are read when the test lets go of it. What they
//! found the first time they were read is in `docs/LEARNED.md`.

use crate::netlist::Netlist;
use kislap_sim::Ledger;

/// What collects at a node, as a share of what flows through it, at the most.
const NODE: f64 = 1e-3;
/// What the legs of one device add up to, A, at the most.
const LEGS: f64 = 1e-12;
/// The power into a device that is neither its heat nor what it holds more of, as a share
/// of the three, at the most.
const POWER: f64 = 1e-6;
/// What the currents into the node inside a device add up to, beyond what the solver is
/// allowed there, as a share of what flowed there, at the most. An op-amp has such a
/// node, and its legs say nothing of it.
const INNER: f64 = 1e-3;

/// The kind of a device, in a word.
fn kind(netlist: &Netlist, device: usize) -> String {
    let mut name = format!("{:?}", netlist.circuit.devices[device].kind);
    name.truncate(name.find([' ', '(', '{']).unwrap_or(name.len()));
    name
}

/// What the books of a bench hold against it, in words, or nothing.
pub(crate) fn complaint(netlist: &Netlist, ledger: &Ledger) -> Option<String> {
    if ledger.node_share > NODE {
        let legs: Vec<String> = ledger.node_legs.iter().map(|&(device, pin, amps)| format!("{} {device} leg {pin}: {amps:.4e} A", kind(netlist, device))).collect();
        return Some(format!(
            "node {} was out by {:.3e} A, {:.2e} of what flowed through it, at {:.4e} s ({})",
            ledger.node,
            ledger.node_amps,
            ledger.node_share,
            ledger.node_time,
            legs.join("; ")
        ));
    }
    if ledger.device_amps > LEGS {
        return Some(format!("the legs of device {} ({}) add up to {:.3e} A", ledger.device, kind(netlist, ledger.device), ledger.device_amps));
    }
    if ledger.power_share > POWER {
        let [into, heat, rate] = ledger.power_watts;
        return Some(format!(
            "device {} ({}) took {into:.6e} W through its legs, gave off {heat:.6e} W and what it holds grew by {rate:.6e} W at {:.4e} s",
            ledger.power_device,
            kind(netlist, ledger.power_device),
            ledger.power_time
        ));
    }
    if ledger.inner_share > INNER {
        return Some(format!(
            "the node inside device {} ({}) was out by {:.3e} A, {:.2e} of what flowed there, at {:.4e} s",
            ledger.inner_device,
            kind(netlist, ledger.inner_device),
            ledger.inner_amps,
            ledger.inner_share,
            ledger.inner_time
        ));
    }
    None
}

/// Reads the books of a bench that a test lets go of, and holds them to the limits above.
/// With `KISLAP_BOOKS` set to a file, what they say is written there too, a line to a
/// bench: the regular check counts those lines, so that a check which has quietly stopped
/// reading any books is seen (`tools/laws_ledger.py`).
pub(crate) fn judge(netlist: &Netlist, ledger: &Ledger) {
    let thread = std::thread::current();
    let test = thread.name().unwrap_or("?");
    if let Ok(path) = std::env::var("KISLAP_BOOKS") {
        use std::io::Write;
        let [into, heat, rate] = ledger.power_watts;
        let line = format!(
            "{test}\t{}\t{}\t{:.4e}\t{:.3e}\t{:.3e}\t{:.3e}\t{:.3e}\t{}\t{into:.5e}\t{heat:.5e}\t{rate:.5e}\t{}\t{:.3e}\n",
            ledger.steps,
            ledger.unsettled,
            ledger.seconds,
            ledger.node_share,
            ledger.node_amps,
            ledger.device_amps,
            ledger.power_share,
            kind(netlist, ledger.power_device),
            netlist.circuit.devices.len(),
            ledger.inner_share,
        );
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = file.write_all(line.as_bytes());
        }
    }
    if let Some(complaint) = complaint(netlist, ledger) {
        panic!("the books of a circuit of {test} do not balance: {complaint}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reading of the books is itself tried: the books of a circuit that is right
    /// are let through, and the same books with one figure made wrong are not, whichever
    /// of the three laws the figure belongs to. A check that lets everything through
    /// looks like a check that finds nothing.
    #[test]
    fn books_that_are_out_are_not_let_through() {
        let doc = (crate::examples::find("led").expect("there is such a circuit").build)();
        let mut bench = crate::live::Bench::new(&doc);
        bench.run(0.02);
        let ledger = bench.books().expect("its books are kept");
        assert!(ledger.steps > 10, "only {} steps were entered", ledger.steps);
        assert_eq!(complaint(&bench.netlist, &ledger), None);

        let at_a_node = Ledger { node_share: 2.0 * NODE, ..ledger.clone() };
        assert!(complaint(&bench.netlist, &at_a_node).is_some_and(|said| said.contains("node")));
        let in_a_part = Ledger { device_amps: 2.0 * LEGS, ..ledger.clone() };
        assert!(complaint(&bench.netlist, &in_a_part).is_some_and(|said| said.contains("legs")));
        let of_power = Ledger { power_share: 2.0 * POWER, ..ledger.clone() };
        assert!(complaint(&bench.netlist, &of_power).is_some_and(|said| said.contains("through its legs")));
        let inside = Ledger { inner_share: 2.0 * INNER, ..ledger.clone() };
        assert!(complaint(&bench.netlist, &inside).is_some_and(|said| said.contains("node inside")));
    }

    /// A circuit with every kind of thing in it that holds energy or bends (a transformer,
    /// a bridge, a capacitor, a regulator) keeps its books from the moment it is switched
    /// on, through the rush into its capacitor: the hardest second of any supply.
    #[test]
    fn a_supply_from_the_wall_keeps_its_books_from_the_first_moment() {
        let doc = (crate::examples::find("supply").expect("there is such a circuit").build)();
        let mut bench = crate::live::Bench::new(&doc);
        bench.run(0.2);
        let ledger = bench.books().expect("its books are kept");
        assert_eq!(ledger.unsettled, 0, "steps the solver could not settle");
        assert_eq!(complaint(&bench.netlist, &ledger), None);
        // And they are not empty books: amperes flowed, and the worst node was looked at.
        assert!(ledger.steps > 1000 && !ledger.node_legs.is_empty(), "{} steps", ledger.steps);
    }
}
