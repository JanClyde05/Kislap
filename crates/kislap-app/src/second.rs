//! A second opinion on every circuit a test runs.
//!
//! The sums hold Kislap against what a student works out, and the laws hold it against
//! what no circuit can break. Both are Kislap looked at by Kislap. Where `KISLAP_SECOND`
//! names a folder, every bench that a test lets go of is written into it the way SPICE
//! reads a circuit (`kislap_sim::spice`), with what every wire of it stood at.
//! `tools/second_opinion.py` then has ngspice solve each of them, and holds the two
//! programs against each other:
//!
//! - a circuit that has come to rest is held as it stands, and ngspice is asked whether
//!   it would stand there too;
//! - a circuit that was still moving, and that nothing had touched since it began, is
//!   run by ngspice from nothing for as long as it ran here, and the two are compared at
//!   that moment.
//!
//! Without the variable nothing is written, and no bench is run a moment longer.

use crate::live::Bench;
use kislap_sim::spice::{self, Stand, Told};
use kislap_sim::Device;
use std::path::Path;

/// A wire that moves by less than this while it is watched a little longer, in volts and
/// as a share of what it stands at, is at rest.
const STILL_VOLTS: f64 = 1e-8;
const STILL_SHARE: f64 = 1e-7;

/// The devices of a bench as they are now: a part that was changed while the circuit ran
/// is what it was changed to.
fn devices(bench: &Bench) -> Vec<Device> {
    let sim = bench.sim();
    bench
        .netlist
        .circuit
        .devices
        .iter()
        .enumerate()
        .map(|(index, device)| Device {
            kind: *sim.device(index),
            nodes: device.nodes.clone(),
            stray: device.stray,
        })
        .collect()
}

fn volts(bench: &Bench) -> Vec<f64> {
    let sim = bench.sim();
    (0..sim.node_count()).map(|node| sim.node_voltage(node)).collect()
}

/// Writes down the circuit of a bench that is being let go of, where that was asked for.
pub(crate) fn written(bench: &mut Bench) {
    if let Some(folder) = std::env::var_os("KISLAP_SECOND") {
        written_into(bench, Path::new(&folder));
    }
}

fn written_into(bench: &mut Bench, folder: &Path) {
    if bench.time() <= 0.0 {
        return;
    }
    // A circuit whose sources each give one level is let run a little longer, to see
    // whether anything in it still moves.
    let mut rest = false;
    if spice::quickest(&devices(bench)) == 0.0 {
        let before = volts(bench);
        let longer = (20.0 * bench.sim().options().dt_max).max(0.02 * bench.time());
        if bench.runs_on(longer, 30.0) {
            rest = before
                .iter()
                .zip(&volts(bench))
                .all(|(was, is)| (was - is).abs() <= STILL_VOLTS + STILL_SHARE * was.abs().max(is.abs()));
        }
    }
    let devices = devices(bench);
    let sim = bench.sim();
    let stands = volts(bench);
    let amps: Vec<f64> = (0..devices.len()).map(|index| sim.pin_current(index, 0)).collect();
    let changed = devices.iter().zip(&bench.netlist.circuit.devices).any(|(now, was)| now.kind != was.kind);
    let netlist = &bench.netlist;
    let alone = netlist.boards.is_empty() && netlist.chips.is_empty() && netlist.units.is_empty() && netlist.esps.is_empty();
    let test = std::thread::current().name().unwrap_or("unnamed").to_owned();
    let stand = Stand {
        time: bench.time(),
        volts: &stands,
        amps: &amps,
    };
    let told = Told {
        test: &test,
        rest,
        touched: bench.touched,
        changed,
        alone,
    };
    if let Err(error) = spice::kept(folder, &test, &spice::written_down(&devices, &stand, &told)) {
        panic!("{}: {error}", folder.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What one bench was written down as, in a folder of its own that is cleared away.
    fn written_of(id: &str, seconds: f64, then: impl FnOnce(&mut Bench, &crate::doc::Doc)) -> String {
        let folder = std::env::temp_dir().join(format!("kislap-second-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let doc = (crate::examples::find_any(id).expect("an example").build)();
        let mut bench = Bench::new(&doc);
        bench.run(seconds);
        then(&mut bench, &doc);
        written_into(&mut bench, &folder);
        let mut files: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().path()).collect();
        assert_eq!(files.len(), 1, "{files:?}");
        let text = std::fs::read_to_string(files.remove(0)).unwrap();
        let _ = std::fs::remove_dir_all(&folder);
        text
    }

    #[test]
    fn a_circuit_at_rest_is_written_down_as_it_stands_and_as_it_is() {
        let text = written_of("divider", 0.05, |_, _| {});
        assert!(text.contains("* rest yes\n* touched no\n* changed no\n* alone yes\n* quickest 0e0\n"), "{text}");
        assert!(text.contains("* test second::tests::a_circuit_at_rest_is_written_down_as_it_stands_and_as_it_is\n"), "{text}");
        let (whole, held) = text.split_once("*whole\n").unwrap().1.split_once("*held\n").unwrap();
        // Two resistors and a battery have no time in them: they are the same held.
        assert_eq!(whole, held, "{text}");
        assert!(whole.lines().filter(|line| line.starts_with('R')).count() >= 2, "{text}");
        assert!(text.lines().any(|line| line.starts_with("* v n1 ")), "{text}");
    }

    #[test]
    fn a_circuit_that_still_moves_is_said_to_and_one_that_was_touched_as_well() {
        // A capacitor on its way up through a resistor, a fifth of its time in.
        let moving = written_of("rc", 1e-4, |_, _| {});
        assert!(moving.contains("* rest no\n* touched no\n"), "{moving}");
        // The lines of what is held have no capacitor in them, and those of the whole do.
        let (whole, held) = moving.split_once("*whole\n").unwrap().1.split_once("*held\n").unwrap();
        assert!(whole.lines().any(|line| line.starts_with('C')), "{moving}");
        assert!(held.lines().all(|line| !line.starts_with('C')) && held.contains("\nVC"), "{moving}");
        // A hand on a part is a thing ngspice was not there for.
        let touched = written_of("led", 0.01, |bench, doc| {
            let part = doc.parts.iter().find(|part| matches!(part.kind, crate::doc::PartKind::Resistor { .. })).expect("a resistor");
            bench.change(part.id, &part.kind);
        });
        assert!(touched.contains("* touched yes\n"), "{touched}");
    }

    #[test]
    fn what_spice_has_no_word_for_is_said_in_place_of_the_circuit() {
        let text = written_of("opamp", 0.002, |_, _| {});
        assert!(text.contains("* none an op-amp\n"), "{text}");
        assert!(!text.contains("*whole") && !text.contains("*held"), "{text}");
    }
}
