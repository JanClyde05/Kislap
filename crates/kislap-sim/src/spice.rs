//! A circuit written the way SPICE reads one, for a second opinion.
//!
//! What holds this engine otherwise holds it against sums, against papers and against
//! itself. Here a circuit is written down so that another program can solve it: ngspice,
//! which other people wrote, and which has the same equations for a junction and for a
//! channel because both have them from Berkeley. `tools/second_opinion.py` has a circuit
//! solved there, and holds what the two programs found against each other.
//!
//! A circuit is written in one of two ways. [`whole`] writes it as it is, to be run there
//! from nothing as it was run here. [`held`] writes it as it stands at one moment: every
//! capacitance is a source of the voltage it has, every coil a source of the current it
//! carries, and every source gives what it gives at that moment. What is left has no time
//! in it, and whatever the two programs then disagree on is in the equations of the parts
//! or in the solving of them.
//!
//! Only what both programs mean the same thing by can be written: resistors, capacitors,
//! coils, sources, diodes, transistors, switches, potentiometers and two windings with
//! nothing lost between them. An op-amp, a regulator and an optocoupler are models of
//! this engine alone, and a circuit with one of them in it is not written.
//!
//! One thing this engine does that SPICE does not do by itself is written as a part: every
//! wire leaks a picosiemens to ground here, so that a wire nothing holds still has an
//! answer. Left out, it showed as half a part in a thousand at a divider of two gigaohms.

use crate::device::{square_duty, Device, DeviceKind, Waveform, EDGE, GMIN, GND};
use crate::sim::{pot_sections, switch_ohms};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A circuit as it stands at one moment.
pub struct Stand<'a> {
    /// The moment, s.
    pub time: f64,
    /// The voltage of every node, V.
    pub volts: &'a [f64],
    /// The current into the first pin of every device, A. Only that of a coil is read.
    pub amps: &'a [f64],
}

/// What is known of a circuit that is written down, beside the circuit itself.
pub struct Told<'a> {
    /// The test that ran it.
    pub test: &'a str,
    /// Whether nothing in it moved any more.
    pub rest: bool,
    /// Whether a hand was on it since it began.
    pub touched: bool,
    /// Whether a part of it was changed while it ran.
    pub changed: bool,
    /// Whether the solver ran it alone, with nothing beside it that works by itself.
    pub alone: bool,
}

/// How many circuits this program has kept, for the names of their files.
static KEPT: AtomicUsize = AtomicUsize::new(0);

/// What stands beside a coil that is held, in ohms: two of them one after the other are
/// then no cut of sources, which SPICE refuses as well.
const BESIDE_OHMS: f64 = 1e12;
/// The junctions in the body of a MOSFET, which this engine does not have, are given a
/// saturation current that lets nothing through.
const NO_BODY: f64 = 1e-40;

/// The circuit as it is: to be run from nothing.
pub fn whole(devices: &[Device]) -> Result<String, &'static str> {
    lines(devices, None)
}

/// The circuit as it stands at a moment, with nothing in it that takes time.
pub fn held(devices: &[Device], stand: &Stand) -> Result<String, &'static str> {
    lines(devices, Some(stand))
}

fn node(number: usize) -> String {
    if number == GND {
        "0".to_owned()
    } else {
        format!("n{number}")
    }
}

fn figure(value: f64) -> Result<String, &'static str> {
    if value.is_finite() {
        Ok(format!("{value:e}"))
    } else {
        Err("a figure that is not a number")
    }
}

/// What a source gives, in the words SPICE has for it.
#[derive(Clone, Debug, PartialEq)]
enum Shape {
    Level(f64),
    Sine {
        offset: f64,
        amplitude: f64,
        freq: f64,
        phase_deg: f64,
    },
    /// From `low` up to `high` in `edge` seconds, there for `wide`, down again in `edge`,
    /// and all of it again every `period`.
    Pulse {
        low: f64,
        high: f64,
        edge: f64,
        wide: f64,
        period: f64,
    },
    /// Straight lines from corner to corner, each a time and a level, and all of it again
    /// from the last corner on.
    Corners(Vec<(f64, f64)>),
    /// A carrier whose size follows a tone: there is no shape for it, so it is a formula.
    Carrier {
        amplitude: f64,
        freq: f64,
        tone: f64,
        depth: f64,
    },
}

impl Shape {
    fn of(wave: &Waveform, stand: Option<&Stand>) -> Self {
        if let Some(stand) = stand {
            return Shape::Level(wave.value(stand.time));
        }
        match *wave {
            Waveform::Dc(level) => Shape::Level(level),
            Waveform::Sine {
                offset,
                amplitude,
                freq,
                phase_deg,
            } if freq > 0.0 => Shape::Sine {
                offset,
                amplitude,
                freq,
                phase_deg,
            },
            Waveform::Square {
                offset,
                amplitude,
                freq,
                duty,
            } if freq > 0.0 => {
                let period = 1.0 / freq;
                Shape::Pulse {
                    low: offset - amplitude,
                    high: offset + amplitude,
                    edge: EDGE * period,
                    wide: (square_duty(duty) - EDGE) * period,
                    period,
                }
            }
            Waveform::Triangle { offset, amplitude, freq } if freq > 0.0 => {
                let period = 1.0 / freq;
                Shape::Corners(vec![
                    (0.0, offset),
                    (0.25 * period, offset + amplitude),
                    (0.75 * period, offset - amplitude),
                    (period, offset),
                ])
            }
            Waveform::Sawtooth { offset, amplitude, freq } if freq > 0.0 => {
                let period = 1.0 / freq;
                Shape::Corners(vec![
                    (0.0, offset - amplitude),
                    ((1.0 - EDGE) * period, offset + amplitude),
                    (period, offset - amplitude),
                ])
            }
            Waveform::Am {
                amplitude,
                freq,
                tone,
                depth,
            } => Shape::Carrier {
                amplitude,
                freq,
                tone,
                depth: depth.clamp(0.0, 1.0),
            },
            // A shape that never turns is the level it begins at.
            _ => Shape::Level(wave.value(0.0)),
        }
    }

    /// The element of a source with this shape: its letter is `V` or `I`, and a formula
    /// makes it a `B` that gives a voltage or a current.
    fn element(&self, letter: char, index: usize, from: &str, to: &str) -> Result<String, &'static str> {
        Ok(match self {
            Shape::Level(level) => format!("{letter}{index} {from} {to} DC {}\n", figure(*level)?),
            Shape::Sine {
                offset,
                amplitude,
                freq,
                phase_deg,
            } => format!(
                "{letter}{index} {from} {to} SIN({} {} {} 0 0 {})\n",
                figure(*offset)?,
                figure(*amplitude)?,
                figure(*freq)?,
                figure(*phase_deg)?
            ),
            Shape::Pulse {
                low,
                high,
                edge,
                wide,
                period,
            } => format!(
                "{letter}{index} {from} {to} PULSE({} {} 0 {} {} {} {})\n",
                figure(*low)?,
                figure(*high)?,
                figure(*edge)?,
                figure(*edge)?,
                figure(*wide)?,
                figure(*period)?
            ),
            Shape::Corners(corners) => {
                let mut said = Vec::new();
                for (time, level) in corners {
                    said.push(format!("{} {}", figure(*time)?, figure(*level)?));
                }
                format!("{letter}{index} {from} {to} PWL({}) r=0\n", said.join(" "))
            }
            Shape::Carrier {
                amplitude,
                freq,
                tone,
                depth,
            } => format!(
                "B{index} {from} {to} {letter}={}*(1+{}*sin(2*pi*{}*time))*sin(2*pi*{}*time)\n",
                figure(*amplitude)?,
                figure(*depth)?,
                figure(*tone)?,
                figure(*freq)?
            ),
        })
    }
}

/// Which nodes are tied to which by sources of voltage. A capacitance that is held is a
/// source, and one between two nodes that are tied already would close a loop of
/// sources: SPICE refuses such a loop, and where it is talked into one, what flows round
/// it is whatever the last figure of the arithmetic makes it.
struct Tied(Vec<usize>);

impl Tied {
    fn of(&mut self, node: usize) -> usize {
        let mut at = node;
        while self.0[at] != at {
            self.0[at] = self.0[self.0[at]];
            at = self.0[at];
        }
        at
    }

    /// Ties two nodes, and says whether they were apart until now.
    fn tie(&mut self, a: usize, b: usize) -> bool {
        let (a, b) = (self.of(a), self.of(b));
        if a != b {
            self.0[a] = b;
        }
        a != b
    }
}

/// A capacitance between two nodes: itself, or a source of the voltage it has where the
/// circuit is held and its two nodes are not tied by sources already.
fn capacitance(out: &mut String, name: &str, a: usize, b: usize, farads: f64, stand: Option<(&Stand, &mut Tied)>) -> Result<(), &'static str> {
    if farads <= 0.0 {
        return Ok(());
    }
    match stand {
        None => out.push_str(&format!("C{name} {} {} {}\n", node(a), node(b), figure(farads)?)),
        Some((stand, tied)) => {
            if tied.tie(a, b) {
                out.push_str(&format!("VC{name} {} {} DC {}\n", node(a), node(b), figure(stand.volts[a] - stand.volts[b])?));
            }
        }
    }
    Ok(())
}

fn lines(devices: &[Device], stand: Option<&Stand>) -> Result<String, &'static str> {
    let mut out = String::new();
    // The sources of the circuit itself tie their nodes before any capacitance does.
    let mut tied = Tied((0..stand.map_or(0, |stand| stand.volts.len())).collect());
    if stand.is_some() {
        for device in devices {
            if let DeviceKind::VoltageSource { series_ohms, .. } = device.kind {
                if series_ohms <= 0.0 {
                    tied.tie(device.nodes[0], device.nodes[1]);
                }
            }
        }
    }
    for (index, device) in devices.iter().enumerate() {
        let pin = |which: usize| node(device.nodes[which]);
        match device.kind {
            DeviceKind::Resistor { ohms } => {
                out.push_str(&format!("R{index} {} {} {}\n", pin(0), pin(1), figure(ohms.max(1e-6))?));
            }
            DeviceKind::Switch {
                closed,
                on_ohms,
                off_ohms,
            } => {
                out.push_str(&format!("R{index} {} {} {}\n", pin(0), pin(1), figure(switch_ohms(closed, on_ohms, off_ohms))?));
            }
            DeviceKind::Potentiometer { ohms, wiper } => {
                let (upper, lower) = pot_sections(ohms, wiper);
                out.push_str(&format!("RA{index} {} {} {}\n", pin(0), pin(2), figure(upper)?));
                out.push_str(&format!("RB{index} {} {} {}\n", pin(1), pin(2), figure(lower)?));
            }
            DeviceKind::Capacitor { farads } => {
                capacitance(&mut out, &index.to_string(), device.nodes[0], device.nodes[1], farads, stand.map(|stand| (stand, &mut tied)))?;
            }
            DeviceKind::Inductor { henries, series_ohms } => match stand {
                Some(stand) => {
                    out.push_str(&format!("IL{index} {} {} DC {}\n", pin(0), pin(1), figure(stand.amps[index])?));
                    out.push_str(&format!("RIL{index} {} {} {}\n", pin(0), pin(1), figure(BESIDE_OHMS)?));
                }
                None if henries <= 0.0 => {
                    out.push_str(&format!("RL{index} {} {} {}\n", pin(0), pin(1), figure(series_ohms.max(1e-6))?));
                }
                None if series_ohms > 0.0 => {
                    out.push_str(&format!("L{index} {} x{index} {}\n", pin(0), figure(henries)?));
                    out.push_str(&format!("RL{index} x{index} {} {}\n", pin(1), figure(series_ohms)?));
                }
                None => {
                    out.push_str(&format!("L{index} {} {} {}\n", pin(0), pin(1), figure(henries)?));
                }
            },
            DeviceKind::VoltageSource { wave, series_ohms } => {
                let shape = Shape::of(&wave, stand);
                if series_ohms > 0.0 {
                    out.push_str(&shape.element('V', index, &pin(0), &format!("x{index}"))?);
                    out.push_str(&format!("RV{index} x{index} {} {}\n", pin(1), figure(series_ohms)?));
                } else {
                    out.push_str(&shape.element('V', index, &pin(0), &pin(1))?);
                }
            }
            DeviceKind::CurrentSource { wave } => {
                out.push_str(&Shape::of(&wave, stand).element('I', index, &pin(0), &pin(1))?);
            }
            DeviceKind::Diode(model) => {
                out.push_str(&format!("D{index} {} {} DM{index}\n", pin(0), pin(1)));
                // Where it breaks down it is the same junction the other way round, behind
                // the voltage it breaks down at. SPICE has that too, and takes the voltage
                // as it is given where no more is said to flow at it than leaks backwards.
                let breaks = if model.bv.is_finite() {
                    format!(" BV={} IBV={} NBV={}", figure(model.bv)?, figure(model.is)?, figure(model.n)?)
                } else {
                    String::new()
                };
                out.push_str(&format!(
                    ".model DM{index} D(IS={} N={} RS={}{breaks})\n",
                    figure(model.is)?,
                    figure(model.n)?,
                    figure(model.rs.max(1e-3))?
                ));
            }
            DeviceKind::Bjt(model) => {
                out.push_str(&format!("Q{index} {} {} {} QM{index}\n", pin(0), pin(1), pin(2)));
                out.push_str(&format!(
                    ".model QM{index} {}(IS={} BF={} BR={})\n",
                    if model.npn { "NPN" } else { "PNP" },
                    figure(model.is)?,
                    figure(model.bf)?,
                    figure(model.br)?
                ));
                capacitance(&mut out, &format!("be{index}"), device.nodes[1], device.nodes[2], model.cbe, stand.map(|stand| (stand, &mut tied)))?;
                capacitance(&mut out, &format!("bc{index}"), device.nodes[1], device.nodes[0], model.cbc, stand.map(|stand| (stand, &mut tied)))?;
            }
            DeviceKind::Mosfet(model) => {
                out.push_str(&format!("M{index} {} {} {} {} MM{index}\n", pin(0), pin(1), pin(2), pin(2)));
                out.push_str(&format!(
                    ".model MM{index} {}(LEVEL=1 VTO={} KP={} LAMBDA={} IS={})\n",
                    if model.n_channel { "NMOS" } else { "PMOS" },
                    figure(if model.n_channel { model.vth } else { -model.vth })?,
                    figure(model.kp)?,
                    figure(model.lambda)?,
                    figure(NO_BODY)?
                ));
                capacitance(&mut out, &format!("gs{index}"), device.nodes[1], device.nodes[2], model.cgs, stand.map(|stand| (stand, &mut tied)))?;
                capacitance(&mut out, &format!("gd{index}"), device.nodes[1], device.nodes[0], model.cgd, stand.map(|stand| (stand, &mut tied)))?;
            }
            DeviceKind::Coupling { ratio } => {
                // The current into the first winding is read in a source of no voltage,
                // and comes out of the second winding `ratio` times.
                out.push_str(&format!("VS{index} {} x{index} DC 0\n", pin(0)));
                out.push_str(&format!("E{index} x{index} {} {} {} {}\n", pin(1), pin(2), pin(3), figure(ratio)?));
                out.push_str(&format!("F{index} {} {} VS{index} {}\n", pin(3), pin(2), figure(ratio)?));
            }
            DeviceKind::OpAmp(_) => return Err("an op-amp"),
            DeviceKind::Opto(_) => return Err("an optocoupler"),
            DeviceKind::Regulator(_) => return Err("a regulator"),
        }
    }
    // The leak of every wire to ground is a part of what is solved here, and is written
    // as one: once for a wire, however many parts are on it, and never for ground.
    let mut wires: Vec<usize> = devices.iter().flat_map(|device| device.nodes.iter().copied()).filter(|&wire| wire != GND).collect();
    wires.sort_unstable();
    wires.dedup();
    for wire in wires {
        out.push_str(&format!("RLEAK{wire} {} 0 {}\n", node(wire), figure(1.0 / GMIN)?));
    }
    Ok(out)
}

/// How quickly the quickest source of a circuit turns, Hz. Nought where every source
/// gives one level and no more.
pub fn quickest(devices: &[Device]) -> f64 {
    devices
        .iter()
        .filter_map(|device| match device.kind {
            DeviceKind::VoltageSource { wave, .. } | DeviceKind::CurrentSource { wave } => wave.frequency(),
            _ => None,
        })
        .fold(0.0, f64::max)
}

/// A circuit written down for `tools/second_opinion.py`: what is known of it, where every
/// wire of it stands, and its lines both ways. What SPICE has no word for is said in
/// place of the lines.
pub fn written_down(devices: &[Device], stand: &Stand, told: &Told) -> String {
    let said = |yes: bool| if yes { "yes" } else { "no" };
    let mut text = String::new();
    let _ = writeln!(text, "* test {}", told.test);
    let _ = writeln!(text, "* time {:e}", stand.time);
    let _ = writeln!(text, "* rest {}", said(told.rest));
    let _ = writeln!(text, "* touched {}", said(told.touched));
    let _ = writeln!(text, "* changed {}", said(told.changed));
    let _ = writeln!(text, "* alone {}", said(told.alone));
    let _ = writeln!(text, "* quickest {:e}", quickest(devices));
    for (node, volts) in stand.volts.iter().enumerate().skip(1) {
        let _ = writeln!(text, "* v n{node} {volts:e}");
    }
    match (whole(devices), held(devices, stand)) {
        (Ok(whole), Ok(held)) => {
            text.push_str("*whole\n");
            text.push_str(&whole);
            text.push_str("*held\n");
            text.push_str(&held);
        }
        (Err(why), _) | (_, Err(why)) => {
            let _ = writeln!(text, "* none {why}");
        }
    }
    text
}

/// Keeps what was written down in a file of its own in the folder, and says which. Two
/// programs that write into one folder do not take each other's names.
pub fn kept(folder: &Path, test: &str, text: &str) -> std::io::Result<PathBuf> {
    let number = KEPT.fetch_add(1, Ordering::Relaxed);
    let name: String = test.chars().map(|letter| if letter.is_ascii_alphanumeric() { letter } else { '_' }).collect();
    let path = folder.join(format!("{}-{number:05}-{name}.txt", std::process::id()));
    std::fs::create_dir_all(folder)?;
    std::fs::write(&path, text)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::{BjtModel, DiodeModel, MosModel, OpAmpModel, OptoModel, RegModel};

    fn device(kind: DeviceKind, nodes: &[usize]) -> Device {
        Device {
            kind,
            nodes: nodes.to_vec(),
            stray: false,
        }
    }

    fn bench() -> Vec<Device> {
        vec![
            device(
                DeviceKind::VoltageSource {
                    wave: Waveform::Dc(9.0),
                    series_ohms: 0.5,
                },
                &[1, GND],
            ),
            device(DeviceKind::Resistor { ohms: 1000.0 }, &[1, 2]),
            device(DeviceKind::Capacitor { farads: 1e-6 }, &[2, GND]),
            device(
                DeviceKind::Inductor {
                    henries: 0.01,
                    series_ohms: 2.0,
                },
                &[2, 3],
            ),
            device(DeviceKind::Diode(DiodeModel::signal()), &[3, GND]),
            device(
                DeviceKind::Switch {
                    closed: true,
                    on_ohms: 0.01,
                    off_ohms: 1e9,
                },
                &[3, 4],
            ),
            device(DeviceKind::Potentiometer { ohms: 10_000.0, wiper: 0.25 }, &[4, GND, 5]),
            device(DeviceKind::Bjt(BjtModel::npn_small_signal()), &[6, 5, GND]),
            device(DeviceKind::Mosfet(MosModel::n_small_signal()), &[6, 5, GND]),
            device(DeviceKind::CurrentSource { wave: Waveform::Dc(0.001) }, &[GND, 6]),
            device(DeviceKind::Coupling { ratio: 10.0 }, &[1, GND, 7, GND]),
        ]
    }

    #[test]
    fn every_part_both_programs_know_is_written_as_spice_reads_it() {
        let is = "\
V0 n1 x0 DC 9e0
RV0 x0 0 5e-1
R1 n1 n2 1e3
C2 n2 0 1e-6
L3 n2 x3 1e-2
RL3 x3 n3 2e0
D4 n3 0 DM4
.model DM4 D(IS=2.52e-9 N=1.752e0 RS=5.68e-1 BV=1e2 IBV=2.52e-9 NBV=1.752e0)
R5 n3 n4 1e-2
RA6 n4 n5 2.5e3
RB6 0 n5 7.5e3
Q7 n6 n5 0 QM7
.model QM7 NPN(IS=6.7e-15 BF=2e2 BR=1e0)
Cbe7 n5 0 2.5e-11
Cbc7 n5 n6 5e-12
M8 n6 n5 0 0 MM8
.model MM8 NMOS(LEVEL=1 VTO=1.6e0 KP=1.9e-1 LAMBDA=2e-2 IS=1e-40)
Cgs8 n5 0 4e-11
Cgd8 n5 n6 8e-12
I9 0 n6 DC 1e-3
VS10 n1 x10 DC 0
E10 x10 0 n7 0 1e1
F10 0 n7 VS10 1e1
RLEAK1 n1 0 1e12
RLEAK2 n2 0 1e12
RLEAK3 n3 0 1e12
RLEAK4 n4 0 1e12
RLEAK5 n5 0 1e12
RLEAK6 n6 0 1e12
RLEAK7 n7 0 1e12
";
        assert_eq!(whole(&bench()).unwrap(), is);
    }

    #[test]
    fn every_wire_leaks_to_ground_as_it_does_here() {
        // Three parts on one wire and one on another: each wire leaks once, by the
        // picosiemens of this engine, and ground does not leak into itself.
        let devices = [
            device(DeviceKind::Resistor { ohms: 1e9 }, &[4, 2]),
            device(DeviceKind::Resistor { ohms: 1e9 }, &[2, GND]),
            device(DeviceKind::Capacitor { farads: 1e-9 }, &[2, GND]),
        ];
        let leak = format!("{:e}", 1.0 / GMIN);
        assert_eq!(leak, "1e12");
        for said in [
            whole(&devices).unwrap(),
            held(&devices, &Stand { time: 0.0, volts: &[0.0, 0.0, 2.5, 0.0, 5.0], amps: &[0.0; 3] }).unwrap(),
        ] {
            let leaks: Vec<&str> = said.lines().filter(|line| line.starts_with("RLEAK")).collect();
            assert_eq!(leaks, ["RLEAK2 n2 0 1e12", "RLEAK4 n4 0 1e12"], "{said}");
            // They come after the parts, so that a part keeps the line it had.
            assert!(said.starts_with("R0 n4 n2 1e9\nR1 n2 0 1e9\n"), "{said}");
        }
        // A circuit with nothing in it has no wire to leak.
        assert_eq!(whole(&[]).unwrap(), "");
    }

    #[test]
    fn a_circuit_that_is_held_has_nothing_in_it_that_takes_time() {
        let volts = [0.0, 8.5, 6.0, 0.7, 0.69, 0.5, 4.0, 0.85];
        let mut amps = [0.0; 11];
        amps[3] = 0.0025;
        let said = held(
            &bench(),
            &Stand {
                time: 0.25,
                volts: &volts,
                amps: &amps,
            },
        )
        .unwrap();
        // The capacitor is the six volts it has, and the coil the current it carries.
        assert!(said.contains("\nVC2 n2 0 DC 6e0\n"), "{said}");
        assert!(said.contains("IL3 n2 n3 DC 2.5e-3\nRIL3 n2 n3 1e12\n"), "{said}");
        // So are the capacitances inside the first transistor: base to emitter, and base
        // to collector.
        assert!(said.contains("\nVCbe7 n5 0 DC 5e-1\nVCbc7 n5 n6 DC -3.5e0\n"), "{said}");
        // Those of the second are between the same nodes, which are tied by now: a second
        // source there would close a loop of sources, and is left out.
        assert!(!said.contains("VCgs8") && !said.contains("VCgd8"), "{said}");
        for line in said.lines() {
            assert!(!line.starts_with('C') && !line.starts_with('L'), "{line} takes time");
        }
        // What has no time in it is written as it is.
        let whole = whole(&bench()).unwrap();
        for line in ["R1 n1 n2 1e3", "D4 n3 0 DM4", "Q7 n6 n5 0 QM7", "F10 0 n7 VS10 1e1"] {
            assert!(said.contains(line) && whole.contains(line), "{line}");
        }
    }

    #[test]
    fn a_source_that_is_held_gives_what_it_gives_at_that_moment() {
        let sine = Waveform::Sine {
            offset: 1.0,
            amplitude: 2.0,
            freq: 50.0,
            phase_deg: 0.0,
        };
        let devices = [
            device(DeviceKind::VoltageSource { wave: sine, series_ohms: 0.0 }, &[1, GND]),
            device(DeviceKind::CurrentSource { wave: sine }, &[GND, 1]),
        ];
        // A quarter of a period in, a sine stands at its top.
        let said = held(
            &devices,
            &Stand {
                time: 0.005,
                volts: &[0.0, 3.0],
                amps: &[0.0, 0.0],
            },
        )
        .unwrap();
        assert_eq!(said, "V0 n1 0 DC 3e0\nI1 0 n1 DC 3e0\nRLEAK1 n1 0 1e12\n");
        assert_eq!(
            whole(&devices).unwrap(),
            "V0 n1 0 SIN(1e0 2e0 5e1 0 0 0e0)\nI1 0 n1 SIN(1e0 2e0 5e1 0 0 0e0)\nRLEAK1 n1 0 1e12\n"
        );
    }

    /// A pulse as SPICE runs it: at its low until it rises, and again every period.
    fn pulse(low: f64, high: f64, edge: f64, wide: f64, period: f64, time: f64) -> f64 {
        let into = time - (time / period).floor() * period;
        if into < edge {
            low + (high - low) * into / edge
        } else if into < edge + wide {
            high
        } else if into < 2.0 * edge + wide {
            high - (high - low) * (into - edge - wide) / edge
        } else {
            low
        }
    }

    /// Corners as SPICE runs them: straight lines between them, and from the last again.
    fn corners(corners: &[(f64, f64)], time: f64) -> f64 {
        let period = corners[corners.len() - 1].0;
        let into = time - (time / period).floor() * period;
        for pair in corners.windows(2) {
            if into <= pair[1].0 {
                return pair[0].1 + (pair[1].1 - pair[0].1) * (into - pair[0].0) / (pair[1].0 - pair[0].0);
            }
        }
        corners[0].1
    }

    #[test]
    fn a_shape_is_written_as_it_runs_here() {
        let square = Waveform::Square {
            offset: 2.5,
            amplitude: 2.5,
            freq: 1000.0,
            duty: 0.3,
        };
        let triangle = Waveform::Triangle {
            offset: 0.5,
            amplitude: 2.0,
            freq: 400.0,
        };
        let sawtooth = Waveform::Sawtooth {
            offset: -1.0,
            amplitude: 3.0,
            freq: 250.0,
        };
        for wave in [square, triangle, sawtooth] {
            let shape = Shape::of(&wave, None);
            let period = 1.0 / wave.frequency().unwrap();
            for step in 0..4000 {
                // Three periods and a bit, at moments that are on no corner.
                let time = (step as f64 + 0.37) * period * 3.3 / 4000.0;
                let runs = match &shape {
                    Shape::Pulse {
                        low,
                        high,
                        edge,
                        wide,
                        period,
                    } => pulse(*low, *high, *edge, *wide, *period, time),
                    Shape::Corners(list) => corners(list, time),
                    other => panic!("{wave:?} was written as {other:?}"),
                };
                assert!((runs - wave.value(time)).abs() < 1e-9, "{wave:?} at {time}: {runs} is not {}", wave.value(time));
            }
        }
        assert_eq!(
            Shape::of(&square, None).element('V', 3, "n1", "0").unwrap(),
            "V3 n1 0 PULSE(0e0 5e0 0 2e-6 2e-6 2.98e-4 1e-3)\n"
        );
        assert_eq!(
            Shape::of(&triangle, None).element('I', 4, "0", "n2").unwrap(),
            "I4 0 n2 PWL(0e0 5e-1 6.25e-4 2.5e0 1.875e-3 -1.5e0 2.5e-3 5e-1) r=0\n"
        );
        // A carrier with a tone on it is a formula, and a source that gives a formula is a B.
        let station = Waveform::Am {
            amplitude: 0.1,
            freq: 600_000.0,
            tone: 1000.0,
            depth: 0.5,
        };
        assert_eq!(
            Shape::of(&station, None).element('V', 5, "n1", "0").unwrap(),
            "B5 n1 0 V=1e-1*(1+5e-1*sin(2*pi*1e3*time))*sin(2*pi*6e5*time)\n"
        );
        // And one that never turns is the level it begins at.
        let still = Waveform::Square {
            offset: 1.0,
            amplitude: 2.0,
            freq: 0.0,
            duty: 0.5,
        };
        assert_eq!(Shape::of(&still, None), Shape::Level(3.0));
    }

    #[test]
    fn a_capacitor_across_a_source_is_no_second_source_when_it_is_held() {
        // A battery with nothing in series, a capacitor across it, and two more one after
        // the other across both: the first is tied by the battery, and of the other two
        // the first ties its node and the second would close the loop.
        let devices = [
            device(DeviceKind::VoltageSource { wave: Waveform::Dc(5.0), series_ohms: 0.0 }, &[1, GND]),
            device(DeviceKind::Capacitor { farads: 1e-6 }, &[1, GND]),
            device(DeviceKind::Capacitor { farads: 1e-6 }, &[1, 2]),
            device(DeviceKind::Capacitor { farads: 2e-6 }, &[2, GND]),
            device(DeviceKind::Capacitor { farads: 3e-6 }, &[2, 2]),
        ];
        let said = held(
            &devices,
            &Stand {
                time: 1.0,
                volts: &[0.0, 5.0, 3.0],
                amps: &[0.0; 5],
            },
        )
        .unwrap();
        assert_eq!(said, "V0 n1 0 DC 5e0\nVC2 n1 n2 DC 2e0\nRLEAK1 n1 0 1e12\nRLEAK2 n2 0 1e12\n");
        // A battery with something in series ties nothing, and the capacitor across it is held.
        let soft = [
            device(DeviceKind::VoltageSource { wave: Waveform::Dc(5.0), series_ohms: 1.0 }, &[1, GND]),
            device(DeviceKind::Capacitor { farads: 1e-6 }, &[1, GND]),
        ];
        let said = held(
            &soft,
            &Stand {
                time: 1.0,
                volts: &[0.0, 4.5],
                amps: &[0.0; 2],
            },
        )
        .unwrap();
        assert_eq!(said, "V0 n1 x0 DC 5e0\nRV0 x0 0 1e0\nVC1 n1 0 DC 4.5e0\nRLEAK1 n1 0 1e12\n");
    }

    #[test]
    fn what_is_written_down_says_what_is_known_of_the_circuit() {
        let sine = Waveform::Sine {
            offset: 0.0,
            amplitude: 1.0,
            freq: 440.0,
            phase_deg: 0.0,
        };
        let devices = [
            device(DeviceKind::VoltageSource { wave: sine, series_ohms: 0.0 }, &[1, GND]),
            device(DeviceKind::Resistor { ohms: 100.0 }, &[1, 2]),
            device(DeviceKind::Capacitor { farads: 1e-6 }, &[2, GND]),
        ];
        assert_eq!(quickest(&devices), 440.0);
        assert_eq!(quickest(&devices[1..]), 0.0);
        let stand = Stand {
            time: 0.0,
            volts: &[0.0, 0.0, 0.25],
            amps: &[0.0; 3],
        };
        let told = Told {
            test: "a::test",
            rest: false,
            touched: true,
            changed: false,
            alone: true,
        };
        let text = written_down(&devices, &stand, &told);
        assert!(
            text.starts_with("* test a::test\n* time 0e0\n* rest no\n* touched yes\n* changed no\n* alone yes\n* quickest 4.4e2\n* v n1 0e0\n* v n2 2.5e-1\n*whole\nV0 n1 0 SIN("),
            "{text}"
        );
        assert!(
            text.ends_with("*held\nV0 n1 0 DC 0e0\nR1 n1 n2 1e2\nVC2 n2 0 DC 2.5e-1\nRLEAK1 n1 0 1e12\nRLEAK2 n2 0 1e12\n"),
            "{text}"
        );
        // With a part in it that SPICE has no word for, that is said and no line is written.
        let mut with_more = devices.to_vec();
        with_more.push(device(DeviceKind::Regulator(RegModel::fixed(5.0)), &[1, 2, GND, 1]));
        let told = Told { rest: true, touched: false, ..told };
        let text = written_down(&with_more, &Stand { amps: &[0.0; 4], ..stand }, &told);
        assert!(text.contains("* rest yes\n* touched no\n") && text.ends_with("* none a regulator\n") && !text.contains("*whole"), "{text}");
        // It is kept in a file of its own, and a second one beside it.
        let folder = std::env::temp_dir().join(format!("kislap-spice-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let first = kept(&folder, "a::test", &text).unwrap();
        let second = kept(&folder, "a::test", "other").unwrap();
        assert_ne!(first, second);
        assert!(first.file_name().unwrap().to_str().unwrap().ends_with("-a__test.txt"), "{first:?}");
        assert_eq!(std::fs::read_to_string(&first).unwrap(), text);
        assert_eq!(std::fs::read_to_string(&second).unwrap(), "other");
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_coil_is_written_with_what_its_wire_resists_or_without() {
        let coils = [
            device(DeviceKind::Inductor { henries: 0.5, series_ohms: 0.0 }, &[1, 2]),
            device(DeviceKind::Inductor { henries: 0.0, series_ohms: 3.0 }, &[2, GND]),
        ];
        assert_eq!(whole(&coils).unwrap(), "L0 n1 n2 5e-1\nRL1 n2 0 3e0\nRLEAK1 n1 0 1e12\nRLEAK2 n2 0 1e12\n");
    }

    #[test]
    fn a_p_channel_and_a_pnp_are_written_the_other_way_round() {
        let devices = [
            device(DeviceKind::Bjt(BjtModel::pnp_small_signal()), &[1, 2, 3]),
            device(DeviceKind::Mosfet(MosModel::p_small_signal()), &[1, 2, 3]),
            device(DeviceKind::Diode(DiodeModel::led(2.0)), &[1, GND]),
        ];
        let said = whole(&devices).unwrap();
        assert!(said.contains(".model QM0 PNP(IS=1.4e-15 BF=1.8e2 BR=4e0)"), "{said}");
        assert!(said.contains(".model MM1 PMOS(LEVEL=1 VTO=-2e0 KP=1e-1 LAMBDA=2e-2 IS=1e-40)"), "{said}");
        // A light does not break down: nothing is said of a voltage it would break down at.
        let light = said.lines().find(|line| line.starts_with(".model DM2 ")).expect("the model of the light");
        assert!(light.starts_with(".model DM2 D(IS=") && light.ends_with(" N=1.5e0 RS=5.5e0)") && !light.contains("BV"), "{light}");
    }

    #[test]
    fn what_spice_has_no_word_for_is_said_and_nothing_is_written() {
        for (kind, nodes, why) in [
            (DeviceKind::OpAmp(OpAmpModel::lm741()), vec![1, 2, 3, 4, GND], "an op-amp"),
            (
                DeviceKind::Opto(OptoModel {
                    led: DiodeModel::led(1.2),
                    transfer: 1.0,
                }),
                vec![1, 2, 3, GND],
                "an optocoupler",
            ),
            (DeviceKind::Regulator(RegModel::fixed(5.0)), vec![1, 2, GND, 1], "a regulator"),
        ] {
            let devices = [device(DeviceKind::Resistor { ohms: 1.0 }, &[1, GND]), device(kind, &nodes)];
            assert_eq!(whole(&devices), Err(why));
        }
        let endless = [device(DeviceKind::Capacitor { farads: f64::INFINITY }, &[1, GND])];
        assert_eq!(whole(&endless), Err("a figure that is not a number"));
    }
}
