//! Kislap simulation engine.
//!
//! A circuit is a set of numbered nodes with devices between them. [`Simulator`] advances it in
//! time, one adaptive step per call, and can have device parameters changed while it runs. The
//! crate has no dependencies and no notion of a user interface, so it runs the same in the
//! application, in tests and from a command line.
//!
//! ```
//! use kislap_sim::{Circuit, DeviceKind, SimOptions, Simulator, Waveform, GND};
//!
//! // A 9 V battery across a divider of 2 kΩ and 1 kΩ.
//! let mut circuit = Circuit::new();
//! let top = circuit.node();
//! let middle = circuit.node();
//! circuit.add(
//!     DeviceKind::VoltageSource { wave: Waveform::Dc(9.0), series_ohms: 0.0 },
//!     &[top, GND],
//! );
//! circuit.add(DeviceKind::Resistor { ohms: 2000.0 }, &[top, middle]);
//! circuit.add(DeviceKind::Resistor { ohms: 1000.0 }, &[middle, GND]);
//!
//! let mut simulator = Simulator::new(&circuit, SimOptions::default()).unwrap();
//! simulator.step().unwrap();
//! assert!((simulator.node_voltage(middle) - 3.0).abs() < 1e-6);
//! ```

pub mod device;
pub mod linalg;
pub mod signal;
pub mod sim;
pub mod spice;
pub mod units;

#[cfg(test)]
mod audit;
#[cfg(test)]
mod tests;

pub use device::{
    BjtModel, Circuit, Device, DeviceKind, DiodeModel, MosModel, OpAmpModel, OptoModel, RegModel,
    RegPoint, Waveform, GMIN, GND, VT,
};
pub use signal::{analyze, analyze_after, describe, SignalKind, WaveStats};
pub use sim::{Gauge, Ledger, SimError, SimOptions, SimStats, Simulator};
pub use units::{format_percent, format_reading, format_si, format_si_digits, parse_si};
