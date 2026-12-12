//! Live transient simulation.
//!
//! The circuit is written as modified nodal equations and advanced in time with TR-BDF2: each
//! step is a trapezoidal stage followed by a second-order backward difference. It is second
//! order like the trapezoidal rule but damps stiff modes, so it does not produce the numerical
//! ringing that plain trapezoidal integration is known for. Both stages share one system matrix,
//! which lets a linear circuit be factored once per step size.
//!
//! The step size follows a local error estimate and moves on a power-of-two grid so that
//! factorisations are reused. Nonlinear devices are solved with Newton's method.
//!
//! What a circuit costs is how often its equations are solved and what one solving costs,
//! and each of these has what keeps it small:
//!
//! - the equations are written for the unknowns that are solved for alone, and solved with
//!   the entries of the matrix that can be something ([`crate::linalg`]);
//! - a solving sets out from where the unknowns were heading (`Simulator::foresee`);
//! - a junction that conducts and is asked for less is brought to where it passes what it
//!   is asked for, and not down a thermal voltage at each try
//!   ([`crate::device::settle_junction`]);
//! - a solving that comes no nearer is given up at once and tried with a shorter step, and
//!   the step is not made longer again at once after that (`STILL_TRIES`, `HOLD_MOST`);
//! - a step is judged by what the things that store have done in it, and not by what is
//!   too small to see: a small capacitance by its charge (`SimOptions::lte_abs_q`), a
//!   coil against the largest current it has carried, a capacitance that is there for the
//!   solver not at all ([`crate::device::Device::stray`]).

use crate::device::{
    limit_junction, settle_junction, Circuit, DeviceKind, Extra, GMIN, OPAMP_CAP, OPAMP_CLAMP, OPAMP_OVER,
};
use crate::linalg::LuSolver;

/// The TR-BDF2 split point, 2 - sqrt(2). With it both stages share one matrix.
const GAMMA: f64 = 0.585_786_437_626_905;
/// Error constant of TR-BDF2 for this split point.
const LTE_CONSTANT: f64 = (-3.0 * GAMMA * GAMMA + 4.0 * GAMMA - 2.0) / (12.0 * (2.0 - GAMMA));
/// Step levels a restart moves down: the first step after a sudden change is 1/128 of the
/// largest step.
const RESTART_LEVEL: u32 = 7;
const MAX_PINS: usize = 5;

/// How many tries of Newton's method in a row may bring a solving no nearer before it is
/// given up, where the step can still be cut. A solving that stands still at the sixth try
/// stands still at the sixtieth, and a shorter step is what gets past it.
const STILL_TRIES: u32 = 6;
/// The most calm steps that are asked for before a step may grow again, after solvings
/// that did not settle.
const HOLD_MOST: u32 = 16;

#[derive(Clone, Copy, Debug)]
pub struct SimOptions {
    /// Largest time step, s. Set it from what is being looked at, such as the scope timebase.
    pub dt_max: f64,
    /// Smallest time step, s.
    pub dt_min: f64,
    /// Newton convergence: relative tolerance.
    pub reltol: f64,
    /// Newton convergence: absolute voltage tolerance, V.
    pub vntol: f64,
    /// Newton convergence: absolute current tolerance, A.
    pub abstol: f64,
    /// Local truncation error: relative tolerance.
    pub lte_rel: f64,
    /// Local truncation error: absolute tolerance for capacitor voltages, V.
    pub lte_abs_v: f64,
    /// Local truncation error: absolute tolerance for inductor currents, A.
    pub lte_abs_i: f64,
    /// Local truncation error: the charge a capacitance may be out by, C. A voltage across
    /// a small capacitance is allowed this much charge where that is more than
    /// `lte_abs_v`: ten picocoulombs are a tenth of a volt on a hundred picofarads, and
    /// nothing on a hundred nanofarads. What the junctions of a transistor hold is judged
    /// by it, and so a step is not cut to a nanosecond to follow them through an edge that
    /// nobody is looking at: when somebody is, the timebase sets the step.
    pub lte_abs_q: f64,
    pub max_newton: u32,
    /// Whether every matrix is looked through, before it is solved, for an entry where the
    /// shape of the equations has nothing (see [`crate::linalg`]). It costs as much again
    /// as the solving, and is for tests: there it is what says that a device writes only
    /// where it was said to.
    pub checked: bool,
}

impl SimOptions {
    /// The usual options, with every matrix looked through: what a test asks for.
    pub fn checked() -> Self {
        Self {
            checked: true,
            ..Self::default()
        }
    }
}

impl Default for SimOptions {
    fn default() -> Self {
        Self {
            dt_max: 1e-4,
            dt_min: 1e-13,
            reltol: 1e-3,
            vntol: 1e-6,
            abstol: 1e-9,
            lte_rel: 1e-3,
            lte_abs_v: 1e-4,
            lte_abs_i: 1e-6,
            lte_abs_q: 1e-11,
            max_newton: 60,
            checked: cfg!(test),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SimError {
    BadDevice { device: usize, reason: &'static str },
    /// The equations have no unique solution, typically ideal sources that contradict each other.
    Singular { time: f64 },
}

impl std::fmt::Display for SimError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SimError::BadDevice { device, reason } => write!(f, "device {device}: {reason}"),
            SimError::Singular { time } => write!(
                f,
                "the circuit has no unique solution at t = {time:.3e} s (two ideal sources in conflict?)"
            ),
        }
    }
}

impl std::error::Error for SimError {}

#[derive(Clone, Copy, Debug, Default)]
pub struct SimStats {
    pub steps: u64,
    pub rejected: u64,
    pub newton_iterations: u64,
    pub factorizations: u64,
    /// Steps accepted at the smallest step size without Newton convergence.
    pub nonconverged: u64,
    /// How often an order of the pivots was looked for (see [`crate::linalg`]): once for
    /// each matrix of a circuit that stays as it is, and again whenever its numbers have
    /// changed so much that the order found before no longer holds.
    pub orderings: u64,
}

/// One energy-storing element: `x` is a capacitor voltage or an inductor current, `dx` its time
/// derivative, at the start of the step, at the intermediate point and at the end.
#[derive(Clone, Copy, Debug, Default)]
struct StateElem {
    x: f64,
    dx: f64,
    xg: f64,
    dxg: f64,
    x1: f64,
    dx1: f64,
    /// The largest `x` has been, either way.
    peak: f64,
}

/// A source with one end on a node that nothing else is joined to. It passes no current,
/// and its free end stands at its own voltage above (or below) its other end: neither its
/// current nor that node is something to solve for. A board has a source for each of its
/// pins, and most of them are joined to nothing: solved for with the rest, a board of
/// twenty pins made a circuit of twenty unknowns into one of sixty.
#[derive(Clone, Copy, Debug)]
struct Hanging {
    device: usize,
    /// The node that only this source is joined to, and the node of its other end.
    free: usize,
    held: usize,
    /// 1 where the free end is its plus, -1 where it is its minus.
    sign: f64,
}

#[derive(Clone, Debug)]
struct DevRt {
    /// Unknown index of each pin.
    n: [usize; MAX_PINS],
    /// Index of the branch current or internal node, if the device has one.
    extra: usize,
    st: [StateElem; 2],
    /// Junction voltages of the previous Newton iteration, for limiting.
    vlim: [f64; 2],
    /// Of a diode: the current and the slope it had there. Of a regulator: where its input
    /// was taken to be in the try before this one, and one more than the times it has been
    /// set between two earlier tries since this solving began.
    memo: [f64; 2],
    /// Of a regulator: the two voltages its input is known to lie between in this solving.
    reach: [f64; 2],
    /// Of a regulator: its input was set between two earlier tries in this one, and not
    /// where the try before put it.
    seeks: bool,
    /// Current flowing into the device at each pin, A.
    pin_i: [f64; MAX_PINS],
    /// Power turned into heat, W.
    heat: f64,
    /// Charge that has flowed into each pin since the start, C.
    charge: [f64; MAX_PINS],
    /// Heat released since the start, J.
    heat_energy: f64,
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Trapezoid,
    Euler,
    Bdf2,
}

/// The discretisation `dx = alpha * x + history` of one stage.
#[derive(Clone, Copy)]
struct Coef {
    alpha: f64,
    stage: Stage,
    a2: f64,
    a3: f64,
}

impl Coef {
    fn first(h: f64, euler: bool) -> Self {
        let span = GAMMA * h;
        Self {
            alpha: if euler { 1.0 / span } else { 2.0 / span },
            stage: if euler { Stage::Euler } else { Stage::Trapezoid },
            a2: 0.0,
            a3: 0.0,
        }
    }

    fn second(h: f64) -> Self {
        Self {
            // Equal to (2 - gamma) / ((1 - gamma) h) for this gamma, and written like the first
            // stage so that both stages hit the same cached matrix.
            alpha: 2.0 / (GAMMA * h),
            stage: Stage::Bdf2,
            a2: 1.0 / (GAMMA * (1.0 - GAMMA) * h),
            a3: (1.0 - GAMMA) / (GAMMA * h),
        }
    }

    #[inline]
    fn history(&self, state: &StateElem) -> f64 {
        match self.stage {
            Stage::Trapezoid => -self.alpha * state.x - state.dx,
            Stage::Euler => -self.alpha * state.x,
            Stage::Bdf2 => -self.a2 * state.xg + self.a3 * state.x,
        }
    }
}

/// A system matrix of the linear devices for one step size, with its factorisation when the
/// whole circuit is linear.
struct LinearCache {
    alpha_bits: u64,
    version: u64,
    valid: bool,
    matrix: Vec<f64>,
    lu: LuSolver,
    factored: bool,
    regular: bool,
}

pub struct Simulator {
    kinds: Vec<DeviceKind>,
    rt: Vec<DevRt>,
    /// Number of unknowns, including the ground node at index 0.
    n: usize,
    node_count: usize,
    is_current: Vec<bool>,
    opts: SimOptions,
    time: f64,
    level: u32,
    max_level: u32,
    calm: u32,
    restart: bool,
    dt_max_eff: f64,
    version: u64,
    has_nonlinear: bool,
    x: Vec<f64>,
    xg: Vec<f64>,
    iter: Vec<f64>,
    next: Vec<f64>,
    a: Vec<f64>,
    rhs: Vec<f64>,
    rhs_lin: Vec<f64>,
    cache: Vec<LinearCache>,
    cache_cursor: usize,
    lu: LuSolver,
    /// How many of the unknowns are solved for together: all of them, but for the two of
    /// every source that hangs. They stand first in every vector, in the order the
    /// circuit gave them, and the equations are written for them alone: a matrix has
    /// this many rows. The others follow, and are set from what was solved.
    few: usize,
    /// Where in the vectors each node of the circuit stands.
    node_at: Vec<usize>,
    hanging: Vec<Hanging>,
    /// Which devices those are.
    hangs: Vec<bool>,
    /// Which devices are there for the solver and not for the circuit
    /// ([`crate::device::Device::stray`]).
    strays: Vec<bool>,
    stats: SimStats,
    last_step: f64,
    /// Whether the step before this one was the first after a sudden change.
    after_restart: bool,
    /// What the unknowns were a step ago and at the middle of that step, and how long it
    /// was: the curve through them is where a solving sets out from.
    before: Vec<f64>,
    mid: Vec<f64>,
    step_before: f64,
    /// How many calm steps are asked for before the step may grow: two, and more after a
    /// solving that did not settle.
    hold: u32,
    /// Whether the step before this one made the step longer.
    grew: bool,
    /// A moment no step may pass, set from outside.
    stop: Option<f64>,
    /// The voltage of every node summed over time since the start, V·s, and its square
    /// summed over time, V²·s.
    flux: Vec<[f64; 2]>,
    gauges: Vec<GaugeRt>,
    /// The books of the circuit, when they are kept.
    books: Option<Box<Books>>,
}

/// The books of a circuit, kept while it runs when they are asked for
/// ([`Simulator::keep_books`]).
///
/// A simulator solves its equations to a tolerance, and then says device by device what
/// flows into each leg and what is turned into heat. The two are worked out in two places
/// and can differ: a device that is written into the equations one way and into what it
/// reports another way shows figures that no circuit could have, and every equation is
/// still solved. So what is reported is held to what every circuit obeys, at the end of
/// every step. Nothing collects at a node: the currents the devices report there add up to
/// nothing. Nothing collects in a device: what goes in at one leg comes out at another.
/// And the power that goes into a device through its legs is, at that moment, the heat it
/// gives off and the rate at which what it holds grows.
#[derive(Clone, Debug)]
struct Books {
    steps: u64,
    unsettled: u64,
    /// The power into each device through its legs at the end of the last step, W.
    power: Vec<f64>,
    /// The work done on each device through its legs since the books began, J.
    work: Vec<f64>,
    /// What each device had given off as heat, and what it held, when they began, J.
    heat_first: Vec<f64>,
    held_first: Vec<f64>,
    /// Devices whose value was changed from outside while the books were kept: a
    /// capacitor made smaller holds less for no work that was done through its legs.
    changed: Vec<bool>,
    /// For each unknown: the node of the circuit it is, or `usize::MAX`.
    node_of: Vec<usize>,
    /// The currents into the devices at each node, summed, and the sum of their sizes.
    sums: Vec<f64>,
    sizes: Vec<f64>,
    /// The node that was furthest out, and the legs there as they were at that moment:
    /// device, leg, amperes.
    node_share: f64,
    node_amps: f64,
    node: usize,
    node_time: f64,
    node_legs: Vec<(usize, usize, f64)>,
    /// The device whose legs were furthest from adding up to nothing.
    device_amps: f64,
    device: usize,
    /// The device that was furthest from its own balance of power: by what share, the
    /// power into its legs, its heat and the rate at which what it holds grew, in watts,
    /// which device, and the moment.
    power_share: f64,
    power_watts: [f64; 3],
    power_device: usize,
    power_time: f64,
    /// The device whose inner node was furthest out: by what share, by how many
    /// amperes, which device, and the moment.
    inner_share: f64,
    inner_amps: f64,
    inner_device: usize,
    inner_time: f64,
    /// The moment the books began.
    began: f64,
}

/// Two moments nearer to each other than this share of the time they are at are one
/// moment: no step is taken from the one to the other ([`Simulator::step`]).
const NO_STEP: f64 = 1e-12;

/// What flows through a node is counted as at least this much, A, when what collects
/// there is taken as a share of it.
const BOOKS_FLOOR: f64 = 1e-6;

/// A current this small that collects at a node is not held against it, A: the solver is
/// asked for a billionth of an ampere at each of its unknowns, and a node where a
/// thousandth of an ohm meets a thousand million of them keeps a hundred of those.
const NODE_FLOOR: f64 = 1e-7;

/// A power this small is not held against a device, W.
const WATTS_FLOOR: f64 = 1e-9;

impl Books {
    fn enter(&mut self, kinds: &[DeviceKind], rt: &[DevRt], x: &[f64], h: f64, time: f64, forced: bool) {
        self.sums.fill(0.0);
        self.sizes.fill(0.0);
        self.steps += 1;
        for (device, (kind, rt)) in kinds.iter().zip(rt).enumerate() {
            let mut power = 0.0;
            let mut legs = 0.0;
            for pin in 0..kind.pin_count() {
                let (amps, at) = (rt.pin_i[pin], rt.n[pin]);
                self.sums[at] += amps;
                self.sizes[at] += amps.abs();
                power += x[at] * amps;
                legs += amps;
            }
            self.work[device] += 0.5 * (self.power[device] + power) * h;
            self.power[device] = power;
            if forced {
                continue;
            }
            if legs.abs() > self.device_amps {
                self.device_amps = legs.abs();
                self.device = device;
            }
            if let Some((amps, size, allowed)) = inner_balance(kind, rt, x) {
                let share = (amps.abs() - allowed).max(0.0) / (size + BOOKS_FLOOR);
                if share > self.inner_share {
                    self.inner_share = share;
                    self.inner_amps = amps;
                    self.inner_device = device;
                    self.inner_time = time;
                }
            }
            if !gives(kind) {
                let rate = held_rate(kind, rt);
                let share = ((power - rt.heat - rate).abs() - WATTS_FLOOR).max(0.0) / (power.abs() + rt.heat.abs() + rate.abs() + WATTS_FLOOR);
                if share > self.power_share {
                    self.power_share = share;
                    self.power_watts = [power, rt.heat, rate];
                    self.power_device = device;
                    self.power_time = time;
                }
            }
        }
        // A step the solver could not settle is counted, and held to no law.
        if forced {
            self.unsettled += 1;
            return;
        }
        for (at, (&sum, &size)) in self.sums.iter().zip(&self.sizes).enumerate() {
            let node = self.node_of[at];
            if node == usize::MAX {
                continue;
            }
            let share = (sum.abs() - NODE_FLOOR).max(0.0) / (size + BOOKS_FLOOR);
            if share > self.node_share {
                self.node_share = share;
                self.node_amps = sum.abs();
                self.node = node;
                self.node_time = time;
                self.node_legs.clear();
                for (device, (kind, rt)) in kinds.iter().zip(rt).enumerate() {
                    for pin in (0..kind.pin_count()).filter(|&pin| rt.n[pin] == at) {
                        self.node_legs.push((device, pin, rt.pin_i[pin]));
                    }
                }
            }
        }
    }
}

/// The currents into the inner node of a device that has one, as the device says them:
/// their sum, the sum of their sizes, and what the solver is allowed of the first, A.
/// For an op-amp that is the node its gain is made at: what the input stage gives,
/// less what leaks through the resistance there, what its capacitor takes, and what
/// holds the node at the end of its swing. The last bends at a corner, and the solver
/// is allowed a microvolt of it either way ([`CLAMP_VOLTS`]).
fn inner_balance(kind: &DeviceKind, rt: &DevRt, x: &[f64]) -> Option<(f64, f64, f64)> {
    let DeviceKind::OpAmp(model) = kind else {
        return None;
    };
    let p = &rt.n;
    let node = x[rt.extra];
    let (given, _) = opamp_input(model, x[p[0]] - x[p[1]] + model.offset);
    let leaked = node / model.r_gain();
    let stored = OPAMP_CAP * rt.st[0].dx;
    let hold = OPAMP_CLAMP.max(model.i_max() / OPAMP_OVER);
    let held = hold * opamp_over(model, rt, x);
    let allowed = 2.0 * hold * CLAMP_VOLTS + 1e-9;
    Some((given - leaked - stored - held, given.abs() + leaked.abs() + stored.abs() + held.abs(), allowed))
}

/// Whether a device gives what nothing was done to it to give: a source.
fn gives(kind: &DeviceKind) -> bool {
    matches!(kind, DeviceKind::VoltageSource { .. } | DeviceKind::CurrentSource { .. })
}

/// The energy a device holds: in the field of a capacitor or a coil, and in the two
/// junctions of a transistor, J.
fn held(kind: &DeviceKind, rt: &DevRt) -> f64 {
    let (first, second) = (rt.st[0].x, rt.st[1].x);
    match *kind {
        DeviceKind::Capacitor { farads } => 0.5 * farads * first * first,
        DeviceKind::Inductor { henries, .. } => 0.5 * henries * first * first,
        DeviceKind::Bjt(model) => 0.5 * model.cbe * first * first + 0.5 * model.cbc * second * second,
        DeviceKind::Mosfet(model) => 0.5 * model.cgs * first * first + 0.5 * model.cgd * second * second,
        _ => 0.0,
    }
}

/// How fast what a device holds grows, W: by the voltage or the current it stores and how
/// fast that changes. For a coil this is not said twice: what goes into its legs is worked
/// out from the voltages at them, and this from how fast its current changes.
fn held_rate(kind: &DeviceKind, rt: &DevRt) -> f64 {
    let of = |state: usize| rt.st[state].x * rt.st[state].dx;
    match *kind {
        DeviceKind::Capacitor { farads } => farads * of(0),
        DeviceKind::Inductor { henries, .. } => henries * of(0),
        DeviceKind::Bjt(model) => model.cbe * of(0) + model.cbc * of(1),
        DeviceKind::Mosfet(model) => model.cgs * of(0) + model.cgd * of(1),
        _ => 0.0,
    }
}

/// What the books of a circuit say ([`Simulator::ledger`]). Every share in it is nothing
/// in a circuit that could exist, and next to nothing in one that is solved to a tolerance.
#[derive(Clone, Debug, PartialEq)]
pub struct Ledger {
    /// The steps the books were kept for, and how many of them the solver could not
    /// settle: those are counted ([`SimStats::nonconverged`]) and held to no law.
    pub steps: u64,
    pub unsettled: u64,
    /// The node that was furthest out: the currents its devices report, summed, as a
    /// share of what flowed through it; that sum in amperes; the node, and the moment.
    pub node_share: f64,
    pub node_amps: f64,
    pub node: usize,
    pub node_time: f64,
    /// The legs at that node, as they were then: device, leg, amperes.
    pub node_legs: Vec<(usize, usize, f64)>,
    /// The device whose legs were furthest from adding up to nothing, A.
    pub device_amps: f64,
    pub device: usize,
    /// The device, other than a source, that was furthest from its own balance of power
    /// at one moment: the power into its legs, less its heat and the rate at which what it
    /// holds grew, as a share of the three; those three in watts; the device, the moment.
    pub power_share: f64,
    pub power_watts: [f64; 3],
    pub power_device: usize,
    pub power_time: f64,
    /// The device whose inner node was furthest out. A device may have a node of its
    /// own that no other is joined to: an op-amp has the one its gain is made at. The
    /// laws above are held at the legs of a device, and what goes on at such a node
    /// shows at no leg: the output of an op-amp follows that node wherever it stands.
    /// So the currents into it are summed here too, as the device itself says them:
    /// that sum less what the solver is allowed, as a share of what flowed there; the
    /// sum in amperes; the device, and the moment.
    pub inner_share: f64,
    pub inner_amps: f64,
    pub inner_device: usize,
    pub inner_time: f64,
    /// For each device, in joules since the books began: the work done on it through its
    /// legs, the heat it gave off, and how much more it holds than it did. The work is
    /// summed from the two ends of each step: where a step is long against what the
    /// device does in it (a small capacitor that charges within one), it is not what was
    /// done. The power above is held at every moment, and needs no sum.
    pub energy: Vec<[f64; 3]>,
    /// The devices whose value was changed from outside meanwhile: what they hold is not
    /// to be held against the work done on them.
    pub changed: Vec<bool>,
    /// How long the books were kept, s.
    pub seconds: f64,
}

/// What a meter is clipped to, to be read as a meter reads: on average, and as the steady
/// value that would heat a resistor as much (the root of the mean of its square). A
/// figure taken at one instant of a circuit that switches a thousand times a second says
/// nothing; these two say what a meter on it shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Gauge {
    /// The voltage from the first node to the second.
    Between(usize, usize),
    /// The current into these pins of these devices, taken together.
    Into(Vec<(usize, usize)>),
}

struct GaugeRt {
    gauge: Gauge,
    /// What it read after the last step, and that and its square summed over time.
    last: f64,
    sum: f64,
    squares: f64,
}

#[inline]
fn add(a: &mut [f64], n: usize, row: usize, column: usize, value: f64) {
    a[row * n + column] += value;
}

/// Stamps a conductance between two nodes.
#[inline]
fn conductance(a: &mut [f64], n: usize, i: usize, j: usize, g: f64) {
    a[i * n + i] += g;
    a[j * n + j] += g;
    a[i * n + j] -= g;
    a[j * n + i] -= g;
}

/// Stamps a current flowing from `from` through the device to `to`.
#[inline]
fn current(rhs: &mut [f64], from: usize, to: usize, i: f64) {
    rhs[from] -= i;
    rhs[to] += i;
}

/// Puts the free end of every source that hangs where its source holds it, and the
/// current of that source at nothing.
fn hang(hanging: &[Hanging], kinds: &[DeviceKind], rt: &[DevRt], t: f64, x: &mut [f64]) {
    for source in hanging {
        let volts = kinds[source.device].waveform().map_or(0.0, |wave| wave.value(t));
        x[source.free] = x[source.held] + source.sign * volts;
        x[rt[source.device].extra] = 0.0;
    }
}

fn mark(shape: &mut [bool], n: usize, rows: &[usize], columns: &[usize]) {
    for &row in rows {
        for &column in columns {
            shape[row * n + column] = true;
        }
    }
}

/// Where in the equations a device can write, whatever its values and whatever the
/// circuit does: the entries [`stamp_linear`] and [`stamp_nonlinear`] add to. The solver
/// works with these entries alone. An entry written and not named here would be left out
/// of every sum without a word: `SimOptions::checked` is what looks for one.
fn mark_shape(kind: &DeviceKind, rt: &DevRt, shape: &mut [bool], n: usize) {
    let p = &rt.n;
    match kind {
        DeviceKind::Resistor { .. } | DeviceKind::Capacitor { .. } | DeviceKind::Switch { .. } | DeviceKind::Diode(_) => {
            mark(shape, n, &p[..2], &p[..2]);
        }
        DeviceKind::Inductor { .. } | DeviceKind::VoltageSource { .. } => {
            mark(shape, n, &[p[0], p[1], rt.extra], &[rt.extra]);
            mark(shape, n, &[rt.extra], &p[..2]);
        }
        DeviceKind::CurrentSource { .. } => {}
        DeviceKind::Potentiometer { .. } => {
            mark(shape, n, &[p[0], p[2]], &[p[0], p[2]]);
            mark(shape, n, &[p[1], p[2]], &[p[1], p[2]]);
        }
        DeviceKind::Bjt(_) | DeviceKind::Mosfet(_) => mark(shape, n, &p[..3], &p[..3]),
        DeviceKind::OpAmp(_) => {
            let (inp, inn, out, vcc, vee, node) = (p[0], p[1], p[2], p[3], p[4], rt.extra);
            mark(shape, n, &[inp, inn], &[inp, inn]);
            mark(shape, n, &[node], &[inp, inn, vcc, vee, node]);
            mark(shape, n, &[out, vcc, vee], &[node, out]);
            mark(shape, n, &[vcc, vee], &[vcc, vee]);
        }
        DeviceKind::Opto(_) => {
            mark(shape, n, &p[..2], &p[..2]);
            mark(shape, n, &p[2..4], &p[..4]);
        }
        DeviceKind::Regulator(_) => mark(shape, n, &p[..3], &p[..4]),
        DeviceKind::Coupling { .. } => {
            mark(shape, n, &p[..4], &[rt.extra]);
            mark(shape, n, &[rt.extra], &p[..4]);
        }
    }
}

/// The ground node is fixed at zero: its row becomes `x0 = 0`.
fn pin_ground(a: &mut [f64], rhs: &mut [f64], n: usize) {
    for column in 0..n {
        a[column] = 0.0;
    }
    a[0] = 1.0;
    rhs[0] = 0.0;
}

pub(crate) fn switch_ohms(closed: bool, on_ohms: f64, off_ohms: f64) -> f64 {
    if closed {
        on_ohms.max(1e-6)
    } else {
        off_ohms.max(1.0)
    }
}

pub(crate) fn pot_sections(ohms: f64, wiper: f64) -> (f64, f64) {
    let wiper = wiper.clamp(0.0, 1.0);
    let ohms = ohms.max(1.0);
    ((ohms * wiper).max(0.5), (ohms * (1.0 - wiper)).max(0.5))
}

/// Matrix entries that do not depend on the solution.
fn stamp_linear(kind: &DeviceKind, rt: &DevRt, alpha: f64, a: &mut [f64], n: usize) {
    let p = &rt.n;
    match *kind {
        DeviceKind::Resistor { ohms } => conductance(a, n, p[0], p[1], 1.0 / ohms.max(1e-6)),
        DeviceKind::Capacitor { farads } => conductance(a, n, p[0], p[1], farads * alpha),
        DeviceKind::Inductor {
            henries,
            series_ohms,
        } => {
            let branch = rt.extra;
            add(a, n, p[0], branch, 1.0);
            add(a, n, p[1], branch, -1.0);
            add(a, n, branch, p[0], 1.0);
            add(a, n, branch, p[1], -1.0);
            add(a, n, branch, branch, -(series_ohms.max(0.0) + henries * alpha));
        }
        DeviceKind::VoltageSource { series_ohms, .. } => {
            let branch = rt.extra;
            add(a, n, p[0], branch, 1.0);
            add(a, n, p[1], branch, -1.0);
            add(a, n, branch, p[0], 1.0);
            add(a, n, branch, p[1], -1.0);
            add(a, n, branch, branch, -series_ohms.max(0.0));
        }
        DeviceKind::CurrentSource { .. } | DeviceKind::Diode(_) => {}
        DeviceKind::Switch {
            closed,
            on_ohms,
            off_ohms,
        } => conductance(a, n, p[0], p[1], 1.0 / switch_ohms(closed, on_ohms, off_ohms)),
        DeviceKind::Potentiometer { ohms, wiper } => {
            let (upper, lower) = pot_sections(ohms, wiper);
            conductance(a, n, p[0], p[2], 1.0 / upper);
            conductance(a, n, p[1], p[2], 1.0 / lower);
        }
        DeviceKind::Bjt(model) => {
            conductance(a, n, p[1], p[2], model.cbe * alpha);
            conductance(a, n, p[1], p[0], model.cbc * alpha);
        }
        DeviceKind::Mosfet(model) => {
            conductance(a, n, p[1], p[2], model.cgs * alpha);
            conductance(a, n, p[1], p[0], model.cgd * alpha);
        }
        DeviceKind::OpAmp(model) => {
            conductance(a, n, p[0], p[1], 1.0 / model.rin.max(1.0));
            let node = rt.extra;
            add(a, n, node, node, 1.0 / model.r_gain() + OPAMP_CAP * alpha);
        }
        DeviceKind::Coupling { ratio } => {
            // One more unknown, the current into the first winding, and one more equation:
            // the voltage across the first winding is `ratio` times that across the second.
            let branch = rt.extra;
            for (pin, weight) in [(p[0], 1.0), (p[1], -1.0), (p[2], -ratio), (p[3], ratio)] {
                add(a, n, pin, branch, weight);
                add(a, n, branch, pin, weight);
            }
        }
        // All of it depends on the solution.
        DeviceKind::Opto(_) | DeviceKind::Regulator(_) => {}
    }
}

/// Right-hand side entries: sources and the history of energy-storing elements.
fn stamp_rhs(kind: &DeviceKind, rt: &DevRt, t: f64, coef: &Coef, rhs: &mut [f64]) {
    let p = &rt.n;
    match *kind {
        DeviceKind::Capacitor { farads } => {
            current(rhs, p[0], p[1], farads * coef.history(&rt.st[0]));
        }
        DeviceKind::Inductor { henries, .. } => {
            rhs[rt.extra] += henries * coef.history(&rt.st[0]);
        }
        DeviceKind::VoltageSource { wave, .. } => {
            rhs[rt.extra] += wave.value(t);
        }
        DeviceKind::CurrentSource { wave } => {
            current(rhs, p[0], p[1], wave.value(t));
        }
        DeviceKind::Bjt(model) => {
            current(rhs, p[1], p[2], model.cbe * coef.history(&rt.st[0]));
            current(rhs, p[1], p[0], model.cbc * coef.history(&rt.st[1]));
        }
        DeviceKind::Mosfet(model) => {
            current(rhs, p[1], p[2], model.cgs * coef.history(&rt.st[0]));
            current(rhs, p[1], p[0], model.cgd * coef.history(&rt.st[1]));
        }
        DeviceKind::OpAmp(_) => {
            rhs[rt.extra] -= OPAMP_CAP * coef.history(&rt.st[0]);
        }
        DeviceKind::Resistor { .. }
        | DeviceKind::Diode(_)
        | DeviceKind::Opto(_)
        | DeviceKind::Regulator(_)
        | DeviceKind::Coupling { .. }
        | DeviceKind::Switch { .. }
        | DeviceKind::Potentiometer { .. } => {}
    }
}

/// The values of a device's state variables in a solution vector.
fn state_values(kind: &DeviceKind, rt: &DevRt, x: &[f64]) -> [f64; 2] {
    let p = &rt.n;
    match kind {
        DeviceKind::Capacitor { .. } => [x[p[0]] - x[p[1]], 0.0],
        DeviceKind::Inductor { .. } | DeviceKind::OpAmp(_) => [x[rt.extra], 0.0],
        DeviceKind::Bjt(_) | DeviceKind::Mosfet(_) => [x[p[1]] - x[p[2]], x[p[1]] - x[p[0]]],
        _ => [0.0, 0.0],
    }
}

/// Junction or gate voltages used as the reference for Newton limiting.
fn limit_reference(kind: &DeviceKind, rt: &DevRt, x: &[f64]) -> [f64; 2] {
    let p = &rt.n;
    match kind {
        DeviceKind::Bjt(model) => {
            let sign = if model.npn { 1.0 } else { -1.0 };
            [sign * (x[p[1]] - x[p[2]]), sign * (x[p[1]] - x[p[0]])]
        }
        DeviceKind::Mosfet(model) => {
            let sign = if model.n_channel { 1.0 } else { -1.0 };
            [sign * (x[p[1]] - x[p[2]]), sign * (x[p[0]] - x[p[2]])]
        }
        DeviceKind::Opto(_) => [x[p[2]] - x[p[3]], 0.0],
        DeviceKind::Regulator(model) => {
            // How far its output is short of what it aims for.
            let sign = if model.negative { -1.0 } else { 1.0 };
            let vi = sign * (x[p[0]] - x[p[2]]);
            let vo = sign * (x[p[1]] - x[p[2]]);
            [model.aim(vi).0 - vo, 0.0]
        }
        _ => [0.0, 0.0],
    }
}

/// A try of Newton's method that moves the input of a regulator by more than this has
/// leapt, V: from where it takes nothing to where it takes all it can, or back.
const REG_LEAP: f64 = 0.25;
/// How often the input of a regulator is set between two earlier tries in one solving.
/// From twelve volts down to a thousandth of a volt are fourteen halvings.
const REG_HALVINGS: f64 = 24.0;

/// Where the input of a regulator is taken to be in this try of Newton's method.
///
/// What a regulator takes at its input does not change with the voltage there on three
/// long stretches: below nothing it takes nothing, from a volt or two up it takes what it
/// needs for itself, and above its dropout what its load takes. A source that can give all
/// of that puts the input where it belongs at the first try. One that cannot (a large
/// resistor before it, a switch that stands open, a motor that runs out) leaves the input
/// between the stretches, and a try that sets out from a stretch has no slope to go by: it
/// leaps to the far side of the answer, and the next try leaps back, for ever.
///
/// So a leap is remembered. The try it set out from is an end of where the answer lies:
/// the lower end if the leap went up, the upper end if it went down. A try that lands
/// outside the two ends is set down half way between them, which halves the distance each
/// time, until a try lands inside and Newton's method goes on by itself. The ends are gone
/// with the next solving. Other parts of a circuit move between tries too, and may move
/// the answer out from between the ends: after so many halvings the ends are let go.
fn between_tries(rt: &mut DevRt, raw: f64) -> f64 {
    let [last, count] = rt.memo;
    if count == 0.0 || count > REG_HALVINGS {
        // The first try of a solving, or one that has halved long enough: as it is.
        rt.memo = [raw, count.max(1.0)];
        rt.seeks = false;
        return raw;
    }
    let [mut low, mut high] = rt.reach;
    if raw <= low || raw >= high || (raw - last).abs() > REG_LEAP {
        if raw > last {
            low = low.max(last);
        } else if raw < last {
            high = high.min(last);
        }
    }
    let taken = if raw > low && raw < high { raw } else { 0.5 * (low + high) };
    rt.reach = [low, high];
    rt.seeks = taken != raw;
    rt.memo = [taken, if rt.seeks { count + 1.0 } else { count }];
    taken
}

/// The output stage of the op-amp: current delivered to the output node and its slope with
/// respect to the voltage between the internal node and the output.
fn opamp_output(model: &crate::device::OpAmpModel, drive: f64) -> (f64, f64) {
    let g_out = 1.0 / model.rout.max(1e-3);
    let limit = model.i_limit.max(1e-6);
    let tanh = (g_out * drive / limit).tanh();
    (limit * tanh, g_out * (1.0 - tanh * tanh) + 1e-9)
}

/// The input stage of the op-amp: current into the gain node and its transconductance.
fn opamp_input(model: &crate::device::OpAmpModel, differential: f64) -> (f64, f64) {
    let gm = model.gm();
    let limit = model.i_max().max(1e-12);
    let tanh = (gm * differential / limit).tanh();
    (limit * tanh, gm * (1.0 - tanh * tanh) + 1e-15)
}

/// The supply current of the op-amp without load, and its slope with the supply voltage.
fn opamp_quiescent(model: &crate::device::OpAmpModel, supply: f64) -> (f64, f64) {
    let tanh = (0.5 * supply).tanh();
    (
        model.i_quiescent * tanh,
        0.5 * model.i_quiescent * (1.0 - tanh * tanh),
    )
}

/// Linearises a nonlinear device around the Newton iterate `x`. Returns `true` when a junction
/// voltage had to be limited, which means the iterate is not yet a solution.
fn stamp_nonlinear(
    kind: &DeviceKind,
    rt: &mut DevRt,
    x: &[f64],
    a: &mut [f64],
    rhs: &mut [f64],
    n: usize,
) -> bool {
    let p = rt.n;
    match *kind {
        DeviceKind::Diode(model) => {
            let raw = x[p[0]] - x[p[1]];
            // From the second try on, there is a try before it to go by.
            let v = if rt.memo[1] > 0.0 { model.settle(raw, rt.vlim[0], rt.memo) } else { raw };
            let (i, g) = model.eval(v);
            rt.vlim[0] = v;
            rt.memo = [i, g];
            conductance(a, n, p[0], p[1], g);
            current(rhs, p[0], p[1], i - g * v);
            v != raw
        }
        DeviceKind::Bjt(model) => {
            let sign = if model.npn { 1.0 } else { -1.0 };
            let (c, b, e) = (p[0], p[1], p[2]);
            let vbe_raw = sign * (x[b] - x[e]);
            let vbc_raw = sign * (x[b] - x[c]);
            let critical = model.critical_voltage();
            let vbe = settle_junction(limit_junction(vbe_raw, rt.vlim[0], critical), rt.vlim[0]);
            let vbc = settle_junction(limit_junction(vbc_raw, rt.vlim[1], critical), rt.vlim[1]);
            let limited = (vbe - vbe_raw).abs() > 1e-9 || (vbc - vbc_raw).abs() > 1e-9;
            rt.vlim = [vbe, vbc];

            let (ic, ib, d) = model.eval(vbe, vbc);
            // Collector row: current into the collector.
            add(a, n, c, b, d[0] + d[1]);
            add(a, n, c, e, -d[0]);
            add(a, n, c, c, -d[1]);
            rhs[c] -= sign * (ic - d[0] * vbe - d[1] * vbc);
            // Base row.
            add(a, n, b, b, d[2] + d[3]);
            add(a, n, b, e, -d[2]);
            add(a, n, b, c, -d[3]);
            rhs[b] -= sign * (ib - d[2] * vbe - d[3] * vbc);
            // Emitter row: minus the other two.
            add(a, n, e, b, -(d[0] + d[1] + d[2] + d[3]));
            add(a, n, e, e, d[0] + d[2]);
            add(a, n, e, c, d[1] + d[3]);
            rhs[e] += sign * (ic + ib - (d[0] + d[2]) * vbe - (d[1] + d[3]) * vbc);
            limited
        }
        DeviceKind::Mosfet(model) => {
            let sign = if model.n_channel { 1.0 } else { -1.0 };
            let (d, g, s) = (p[0], p[1], p[2]);
            let vgs_raw = sign * (x[g] - x[s]);
            let vds_raw = sign * (x[d] - x[s]);
            // A plain step limit keeps Newton's method from leaping across operating regions.
            let vgs = rt.vlim[0] + (vgs_raw - rt.vlim[0]).clamp(-2.0, 2.0);
            let vds = rt.vlim[1] + (vds_raw - rt.vlim[1]).clamp(-5.0, 5.0);
            let limited = (vgs - vgs_raw).abs() > 1e-9 || (vds - vds_raw).abs() > 1e-9;
            rt.vlim = [vgs, vds];

            let (id, gm, gds) = model.eval(vgs, vds);
            let constant = sign * (id - gm * vgs - gds * vds);
            add(a, n, d, g, gm);
            add(a, n, d, d, gds);
            add(a, n, d, s, -(gm + gds));
            rhs[d] -= constant;
            add(a, n, s, g, -gm);
            add(a, n, s, d, -gds);
            add(a, n, s, s, gm + gds);
            rhs[s] += constant;
            limited
        }
        DeviceKind::Opto(model) => {
            let (anode, cathode, collector, emitter) = (p[0], p[1], p[2], p[3]);
            let lit_raw = x[anode] - x[cathode];
            let v = if rt.memo[1] > 0.0 { model.led.settle(lit_raw, rt.vlim[1], rt.memo) } else { lit_raw };
            let (i, g) = model.led.eval(v);
            rt.vlim[1] = v;
            rt.memo = [i, g];
            conductance(a, n, anode, cathode, g);
            current(rhs, anode, cathode, i - g * v);
            // The transistor passes what the light makes, and less of it as the voltage
            // across it goes to nothing. Above a few tenths of a volt its current does not
            // change with the voltage, and nor does it the wrong way round: a guess that
            // leaps from one of those to the other would leap back for ever, and is set
            // down between them, on the knee.
            let vce_raw = x[collector] - x[emitter];
            let top = 3.0 * crate::device::OPTO_KNEE;
            let before = rt.vlim[0];
            let leapt = (before > top && vce_raw < 0.0) || (before < 0.0 && vce_raw > top);
            let vce = if leapt { crate::device::OPTO_KNEE } else { vce_raw };
            rt.vlim[0] = vce;
            let (passed, slope) = crate::device::opto_knee(vce);
            let light = model.transfer * i.max(0.0);
            let ic = light * passed + crate::device::OPTO_DARK * vce;
            let gm = if i > 0.0 { model.transfer * g * passed } else { 0.0 };
            let go = light * slope + crate::device::OPTO_DARK;
            let constant = ic - gm * v - go * vce;
            let leapt = leapt || v != lit_raw;
            add(a, n, collector, anode, gm);
            add(a, n, collector, cathode, -gm);
            add(a, n, collector, collector, go);
            add(a, n, collector, emitter, -go);
            rhs[collector] -= constant;
            add(a, n, emitter, anode, -gm);
            add(a, n, emitter, cathode, gm);
            add(a, n, emitter, collector, -go);
            add(a, n, emitter, emitter, go);
            rhs[emitter] += constant;
            leapt
        }
        DeviceKind::Regulator(model) => {
            let (input, output, reference, enable) = (p[0], p[1], p[2], p[3]);
            let sign = if model.negative { -1.0 } else { 1.0 };
            // Its input, where a try that leapt past the answer is set down again.
            let vi = between_tries(rt, sign * (x[input] - x[reference]));
            let vo = sign * (x[output] - x[reference]);
            let ve = sign * (x[enable] - x[reference]);
            // Between shut and at its limit lie a few hundredths of a volt, and on either
            // side its current does not change with the voltage at all: a guess that leaps
            // from one side to the other would leap back, for ever. It is set down between
            // the two instead, where the regulator regulates. And a guess that falls from
            // there into "shut" stops at the corner first, where the regulator just
            // begins to pass: from the corner the next guess is right if it regulates
            // after all. Only a guess that falls well below the corner from the corner
            // itself, or keeps falling a little, is taken at its word: shut is what it is.
            let short_raw = model.aim(vi).0 - vo;
            let span = model.span();
            let corner = 0.01 * span;
            let (before, stops) = (rt.vlim[0], rt.vlim[1]);
            let at_corner = before > 0.0 && before <= corner;
            let short = if (before < 0.0 && short_raw > span) || (before > span && short_raw < 0.0) {
                0.5 * span
            } else if short_raw < 0.0 && before > corner && before <= span {
                corner
            } else if short_raw < 0.0 && at_corner && short_raw > -0.02 && stops < 4.0 {
                corner
            } else {
                short_raw
            };
            let leapt = short != short_raw || rt.seeks;
            rt.vlim = [short, if short == corner { stops + 1.0 } else { 0.0 }];
            let vo = vo + (short_raw - short);
            let at = model.eval(vi, vo, ve);
            // The current into each leg, as (what it is, and how it changes with the voltage
            // at IN, at OUT and at EN): what passes goes in at IN and out at OUT; what it
            // draws for itself goes in at IN and out at its reference leg.
            let rows = [
                (input, at.pass + at.own, [at.pass_by[0] + at.own_by[0], at.pass_by[1], at.pass_by[2] + at.own_by[1]]),
                (output, -at.pass, [-at.pass_by[0], -at.pass_by[1], -at.pass_by[2]]),
                (reference, -at.own, [-at.own_by[0], 0.0, -at.own_by[1]]),
            ];
            for (row, amps, by) in rows {
                add(a, n, row, input, by[0]);
                add(a, n, row, output, by[1]);
                add(a, n, row, enable, by[2]);
                add(a, n, row, reference, -(by[0] + by[1] + by[2]));
                rhs[row] -= sign * (amps - by[0] * vi - by[1] * vo - by[2] * ve);
            }
            leapt
        }
        DeviceKind::OpAmp(model) => {
            let (inp, inn, out, vcc, vee) = (p[0], p[1], p[2], p[3], p[4]);
            let node = rt.extra;

            // Input stage: a transconductance that saturates, which gives the slew rate.
            // What stands between its inputs while it rests is added to what is across
            // them: it shifts where the stage balances, and not how steeply it answers.
            let across = x[inp] - x[inn];
            let (i_in, g_in) = opamp_input(&model, across + model.offset);
            add(a, n, node, inp, -g_in);
            add(a, n, node, inn, g_in);
            rhs[node] += i_in - g_in * across;

            // The gain node cannot leave the output swing. What holds it there stands
            // against all the input stage can give. With one conductance for every op-amp
            // it did not: the output went on past where the sheet says it stops, by 30 mV
            // for each volt a microsecond of slew rate, which is a volt and more for a fast
            // one, and beyond its own supply for one that reaches its rails.
            let high = x[vcc] - model.drop_high;
            let low = x[vee] + model.drop_low;
            let hold = OPAMP_CLAMP.max(model.i_max() / OPAMP_OVER);
            if high < low {
                // Too little supply: the node is held where it rests between the rails, by
                // what holds it at the end of a swing. On exactly what the part loses at
                // its two rails the swing has two ends in one place, and that place is
                // where it rests: the part is the same from either side of that supply.
                let (upper, lower, lean) = opamp_rest(&model, x[vcc], x[vee]);
                add(a, n, node, node, hold);
                add(a, n, node, vcc, -upper * hold);
                add(a, n, node, vee, -lower * hold);
                rhs[node] += hold * lean;
            } else if x[node] > high {
                add(a, n, node, node, hold);
                add(a, n, node, vcc, -hold);
                rhs[node] -= hold * model.drop_high;
            } else if x[node] < low {
                add(a, n, node, node, hold);
                add(a, n, node, vee, -hold);
                rhs[node] += hold * model.drop_low;
            }

            // Output stage: follows the gain node through the output resistance, current
            // limited, and draws its current from the rail it is driving from.
            let drive = x[node] - x[out];
            let (i_out, g_out) = opamp_output(&model, drive);
            let constant = i_out - g_out * drive;
            add(a, n, out, node, -g_out);
            add(a, n, out, out, g_out);
            rhs[out] += constant;
            let rail = if i_out >= 0.0 { vcc } else { vee };
            add(a, n, rail, node, g_out);
            add(a, n, rail, out, -g_out);
            rhs[rail] -= constant;

            // Supply current without load.
            let supply = x[vcc] - x[vee];
            let (i_q, g_q) = opamp_quiescent(&model, supply);
            conductance(a, n, vcc, vee, g_q);
            current(rhs, vcc, vee, i_q - g_q * supply);
            false
        }
        _ => false,
    }
}

/// How far a try may still move the voltage across a junction, V, and be taken for the
/// answer. A node may move by a thousandth of its own voltage: at twelve volts that is
/// twelve millivolts, and the current of a junction that hangs on that node goes with the
/// exponential of them. The equations are then solved to within what was asked, and the
/// current the junction reports is not the current they were solved with: at the node
/// where a transistor meets a resistor the two no longer agreed, by a few parts in a
/// hundred where the circuit moved fast, and by all of it at a node five hundred volts
/// from ground. Half a millivolt across a junction is a fiftieth of what its current
/// grows by e over, and its current is then right to two parts in ten thousand.
const JUNCTION_VOLTS: f64 = 0.5e-3;

/// The same for the voltages that open a MOSFET, V. Its current goes with their square,
/// and one made to switch amperes gains ten of them for a volt squared: a tenth of a
/// millivolt keeps it right to a tenth of a microampere.
const CHANNEL_VOLTS: f64 = 0.1e-3;

/// The same for how far the gain node of an op-amp stands past the end of its swing, V.
/// What holds it there takes all the input stage can give within a millivolt (see
/// `OPAMP_OVER`), so a microvolt is a thousandth of that current. And the corner where
/// it begins to hold is a corner: a try that set out on one side of it and came down
/// on the other was worked with the equations of the side it left. Judged by the node
/// alone, which may move by a thousandth of its 2.5 V, such a try was taken for the
/// answer: the node stood where nothing held it, a third of a millivolt past its swing,
/// the next step put it back, and the step after that let it go again. An amplifier
/// that clipped was followed at fifteen nanoseconds a step for as long as it clipped.
const CLAMP_VOLTS: f64 = 1e-6;

/// So many tries one after another that no node could tell apart are taken for the
/// answer, whatever the junctions still say: it comes no nearer.
const CLOSE_TRIES: u32 = 30;

/// How far the voltages that the currents of a device hang on moved between two tries,
/// in units of what they may move by: those across its junctions, or across what bends
/// as sharply.
fn junction_move(kind: &DeviceKind, rt: &DevRt, old: &[f64], new: &[f64]) -> f64 {
    let p = &rt.n;
    let across = |a: usize, b: usize| ((new[p[a]] - new[p[b]]) - (old[p[a]] - old[p[b]])).abs();
    match kind {
        DeviceKind::Diode(_) => across(0, 1) / JUNCTION_VOLTS,
        DeviceKind::Bjt(_) => across(1, 2).max(across(1, 0)) / JUNCTION_VOLTS,
        DeviceKind::Mosfet(_) => across(1, 2).max(across(1, 0)) / CHANNEL_VOLTS,
        DeviceKind::Opto(_) => across(0, 1).max(across(2, 3)) / JUNCTION_VOLTS,
        DeviceKind::Regulator(_) => across(0, 2).max(across(1, 2)).max(across(3, 2)) / JUNCTION_VOLTS,
        DeviceKind::OpAmp(model) => {
            // What its input stage gives bends too, where it runs out. A try takes it for a
            // straight line from where the try before stood, and the node inside the part
            // is left out by as far as what it gives at the new try lies off that line. A
            // follower that came out of slewing was taken for settled with a quarter of a
            // percent of what flowed at that node unaccounted for: the nodes around it had
            // moved by less than a thousandth of their eight volts, which is seven
            // millivolts across inputs that turn the whole stage in fifty. In units of
            // what the hold takes over as many volts as it may move by.
            let over = (opamp_over(model, rt, new) - opamp_over(model, rt, old)).abs() / CLAMP_VOLTS;
            let (before, slope) = opamp_input(model, old[p[0]] - old[p[1]] + model.offset);
            let (after, _) = opamp_input(model, new[p[0]] - new[p[1]] + model.offset);
            let turned = (new[p[0]] - new[p[1]]) - (old[p[0]] - old[p[1]]);
            let hold = OPAMP_CLAMP.max(model.i_max() / OPAMP_OVER);
            over.max((after - before - slope * turned).abs() / (hold * CLAMP_VOLTS))
        }
        _ => 0.0,
    }
}

/// Where the gain node of an op-amp rests when the part has less supply than it loses at
/// its two rails together: half way between where its output would stop on either side.
/// Where that lies outside the supply it rests just inside the nearer rail instead, by as
/// much as all its input stage can push it, so that no output stands beyond what feeds
/// it: an LM358, which reaches its lower rail and stops 1.5 V short of its upper one,
/// would otherwise sit 0.43 V below ground on a supply of 0.6 V. As the shares of the
/// upper and of the lower rail in where it rests, and what is added to them, V.
fn opamp_rest(model: &crate::device::OpAmpModel, upper_rail: f64, lower_rail: f64) -> (f64, f64, f64) {
    let lean = 0.5 * (model.drop_low - model.drop_high);
    let half = 0.5 * (upper_rail - lower_rail);
    let inside = OPAMP_OVER.min(model.drop_low).min(model.drop_high);
    if half < inside {
        (0.5, 0.5, 0.0)
    } else if lean > half - inside {
        (1.0, 0.0, -inside)
    } else if lean < inside - half {
        (0.0, 1.0, inside)
    } else {
        (0.5, 0.5, lean)
    }
}

/// How far the gain node of an op-amp stands past the end of its swing, V: above it,
/// below it (then it is negative), or not at all. With too little supply for any swing
/// it is how far the node stands from where it rests: the two are the same thing on
/// exactly the supply that leaves no swing, where both ends of it are in one place.
fn opamp_over(model: &crate::device::OpAmpModel, rt: &DevRt, x: &[f64]) -> f64 {
    let node = x[rt.extra];
    let high = x[rt.n[3]] - model.drop_high;
    let low = x[rt.n[4]] + model.drop_low;
    if high < low {
        let (upper, lower, lean) = opamp_rest(model, x[rt.n[3]], x[rt.n[4]]);
        node - upper * x[rt.n[3]] - lower * x[rt.n[4]] - lean
    } else if node > high {
        node - high
    } else if node < low {
        node - low
    } else {
        0.0
    }
}

/// Pin currents and heat of a device for the accepted solution `x`.
fn outputs(kind: &DeviceKind, rt: &DevRt, x: &[f64]) -> ([f64; MAX_PINS], f64) {
    let p = &rt.n;
    let mut pins = [0.0; MAX_PINS];
    let heat;
    match *kind {
        DeviceKind::Resistor { ohms } => {
            let i = (x[p[0]] - x[p[1]]) / ohms.max(1e-6);
            pins[0] = i;
            pins[1] = -i;
            heat = i * i * ohms.max(1e-6);
        }
        DeviceKind::Capacitor { farads } => {
            let i = farads * rt.st[0].dx;
            pins[0] = i;
            pins[1] = -i;
            heat = 0.0;
        }
        DeviceKind::Inductor { series_ohms, .. } => {
            let i = x[rt.extra];
            pins[0] = i;
            pins[1] = -i;
            heat = i * i * series_ohms.max(0.0);
        }
        DeviceKind::VoltageSource { series_ohms, .. } => {
            let i = x[rt.extra];
            pins[0] = i;
            pins[1] = -i;
            heat = i * i * series_ohms.max(0.0);
        }
        DeviceKind::CurrentSource { .. } => {
            // Filled in by the caller, which knows the time.
            heat = 0.0;
        }
        DeviceKind::Opto(model) => {
            let v = x[p[0]] - x[p[1]];
            let (i, _) = model.led.eval(v);
            let vce = x[p[2]] - x[p[3]];
            let (passed, _) = crate::device::opto_knee(vce);
            let ic = model.transfer * i.max(0.0) * passed + crate::device::OPTO_DARK * vce;
            pins[0] = i;
            pins[1] = -i;
            pins[2] = ic;
            pins[3] = -ic;
            heat = v * i + vce * ic;
        }
        DeviceKind::Diode(model) => {
            let v = x[p[0]] - x[p[1]];
            let (i, _) = model.eval(v);
            pins[0] = i;
            pins[1] = -i;
            heat = v * i;
        }
        DeviceKind::Regulator(model) => {
            let sign = if model.negative { -1.0 } else { 1.0 };
            let vi = sign * (x[p[0]] - x[p[2]]);
            let vo = sign * (x[p[1]] - x[p[2]]);
            let ve = sign * (x[p[3]] - x[p[2]]);
            let at = model.eval(vi, vo, ve);
            pins[0] = sign * (at.pass + at.own);
            pins[1] = -sign * at.pass;
            pins[2] = -sign * at.own;
            // What it does not pass on, it turns into heat.
            heat = (vi - vo) * at.pass + vi * at.own;
        }
        DeviceKind::Coupling { ratio } => {
            let i = x[rt.extra];
            pins[0] = i;
            pins[1] = -i;
            pins[2] = -ratio * i;
            pins[3] = ratio * i;
            heat = 0.0;
        }
        DeviceKind::Switch {
            closed,
            on_ohms,
            off_ohms,
        } => {
            let ohms = switch_ohms(closed, on_ohms, off_ohms);
            let i = (x[p[0]] - x[p[1]]) / ohms;
            pins[0] = i;
            pins[1] = -i;
            heat = i * i * ohms;
        }
        DeviceKind::Potentiometer { ohms, wiper } => {
            let (upper, lower) = pot_sections(ohms, wiper);
            let i_upper = (x[p[0]] - x[p[2]]) / upper;
            let i_lower = (x[p[1]] - x[p[2]]) / lower;
            pins[0] = i_upper;
            pins[1] = i_lower;
            pins[2] = -(i_upper + i_lower);
            heat = i_upper * i_upper * upper + i_lower * i_lower * lower;
        }
        DeviceKind::Bjt(model) => {
            let sign = if model.npn { 1.0 } else { -1.0 };
            let (c, b, e) = (p[0], p[1], p[2]);
            let (ic, ib, _) = model.eval(sign * (x[b] - x[e]), sign * (x[b] - x[c]));
            let i_cbe = model.cbe * rt.st[0].dx;
            let i_cbc = model.cbc * rt.st[1].dx;
            pins[0] = sign * ic - i_cbc;
            pins[1] = sign * ib + i_cbe + i_cbc;
            pins[2] = -sign * (ic + ib) - i_cbe;
            heat = sign * ic * (x[c] - x[e]) + sign * ib * (x[b] - x[e]);
        }
        DeviceKind::Mosfet(model) => {
            let sign = if model.n_channel { 1.0 } else { -1.0 };
            let (d, g, s) = (p[0], p[1], p[2]);
            let (id, _, _) = model.eval(sign * (x[g] - x[s]), sign * (x[d] - x[s]));
            let i_cgs = model.cgs * rt.st[0].dx;
            let i_cgd = model.cgd * rt.st[1].dx;
            pins[0] = sign * id - i_cgd;
            pins[1] = i_cgs + i_cgd;
            pins[2] = -sign * id - i_cgs;
            heat = sign * id * (x[d] - x[s]);
        }
        DeviceKind::OpAmp(model) => {
            let (inp, inn, out, vcc, vee) = (p[0], p[1], p[2], p[3], p[4]);
            let i_in = (x[inp] - x[inn]) / model.rin.max(1.0);
            let (i_out, _) = opamp_output(&model, x[rt.extra] - x[out]);
            let (i_q, _) = opamp_quiescent(&model, x[vcc] - x[vee]);
            pins[0] = i_in;
            pins[1] = -i_in;
            pins[2] = -i_out;
            pins[3] = i_q + i_out.max(0.0);
            pins[4] = -i_q + i_out.min(0.0);
            heat = x[inp] * pins[0]
                + x[inn] * pins[1]
                + x[out] * pins[2]
                + x[vcc] * pins[3]
                + x[vee] * pins[4];
        }
    }
    (pins, heat)
}

impl Simulator {
    pub fn new(circuit: &Circuit, opts: SimOptions) -> Result<Self, SimError> {
        let node_count = circuit.node_count.max(1);
        let mut n = node_count;
        let mut is_current = vec![false; node_count];
        let mut kinds = Vec::with_capacity(circuit.devices.len());
        let mut rt = Vec::with_capacity(circuit.devices.len());

        for (index, device) in circuit.devices.iter().enumerate() {
            if device.nodes.len() != device.kind.pin_count() {
                return Err(SimError::BadDevice {
                    device: index,
                    reason: "wrong number of pins",
                });
            }
            let mut nodes = [0usize; MAX_PINS];
            for (slot, &node) in nodes.iter_mut().zip(&device.nodes) {
                if node >= node_count {
                    return Err(SimError::BadDevice {
                        device: index,
                        reason: "a pin is connected to a node that does not exist",
                    });
                }
                *slot = node;
            }
            let extra = match device.kind.extra() {
                Extra::None => usize::MAX,
                Extra::Current => {
                    is_current.push(true);
                    n += 1;
                    n - 1
                }
                Extra::Node => {
                    is_current.push(false);
                    n += 1;
                    n - 1
                }
            };
            kinds.push(device.kind);
            rt.push(DevRt {
                n: nodes,
                extra,
                st: [StateElem::default(); 2],
                vlim: [0.0; 2],
                memo: [0.0; 2],
                reach: [f64::NEG_INFINITY, f64::INFINITY],
                seeks: false,
                pin_i: [0.0; MAX_PINS],
                heat: 0.0,
                charge: [0.0; MAX_PINS],
                heat_energy: 0.0,
            });
        }

        // The sources that hang: one end on a node that nothing else is joined to.
        let mut joined = vec![0u32; node_count];
        for (kind, rt) in kinds.iter().zip(&rt) {
            for &node in rt.n.iter().take(kind.pin_count()) {
                joined[node] += 1;
            }
        }
        let mut hanging = Vec::new();
        let mut hangs = vec![false; kinds.len()];
        let mut is_solved = vec![true; n];
        for (index, (kind, rt)) in kinds.iter().zip(&rt).enumerate() {
            if !matches!(kind, DeviceKind::VoltageSource { .. }) {
                continue;
            }
            let (plus, minus) = (rt.n[0], rt.n[1]);
            let ends = if plus != 0 && plus != minus && joined[plus] == 1 {
                Some((plus, minus, 1.0))
            } else if minus != 0 && plus != minus && joined[minus] == 1 {
                Some((minus, plus, -1.0))
            } else {
                None
            };
            if let Some((free, held, sign)) = ends {
                hanging.push(Hanging { device: index, free, held, sign });
                hangs[index] = true;
                is_solved[free] = false;
                is_solved[rt.extra] = false;
            }
        }
        // The unknowns that are solved for stand first, in the order they had, and the
        // others after them: the equations are then a matrix of that many rows, with
        // nothing to pick out of a larger one before every sum.
        let few = is_solved.iter().filter(|&&solved| solved).count();
        let mut place = vec![0usize; n];
        let (mut front, mut back) = (0, few);
        for (unknown, &solved) in is_solved.iter().enumerate() {
            let slot = if solved { &mut front } else { &mut back };
            place[unknown] = *slot;
            *slot += 1;
        }
        for rt in &mut rt {
            for pin in &mut rt.n {
                *pin = place[*pin];
            }
            if rt.extra != usize::MAX {
                rt.extra = place[rt.extra];
            }
        }
        for source in &mut hanging {
            source.free = place[source.free];
            source.held = place[source.held];
        }
        let mut moved = vec![false; n];
        for (unknown, &current) in is_current.iter().enumerate() {
            moved[place[unknown]] = current;
        }
        let is_current = moved;
        let node_at = place[..node_count].to_vec();

        // The shape of the equations: where the devices that have a part in them write.
        // The row of ground is the one that says that ground is at nought.
        let mut shape = vec![false; few * few];
        for ((kind, rt), &hangs) in kinds.iter().zip(&rt).zip(&hangs) {
            if !hangs {
                mark_shape(kind, rt, &mut shape, few);
            }
        }
        shape[..few].fill(false);
        let solver = || {
            let mut lu = LuSolver::with_shape(few, shape.clone());
            lu.set_checked(opts.checked);
            lu
        };

        let has_nonlinear = kinds.iter().any(DeviceKind::is_nonlinear);
        let cache = (0..4)
            .map(|_| LinearCache {
                alpha_bits: 0,
                version: 0,
                valid: false,
                matrix: vec![0.0; few * few],
                lu: solver(),
                factored: false,
                regular: false,
            })
            .collect();
        let lu = solver();

        let mut simulator = Self {
            kinds,
            rt,
            n,
            node_count,
            is_current,
            opts,
            time: 0.0,
            level: 0,
            max_level: 0,
            calm: 0,
            restart: true,
            dt_max_eff: opts.dt_max,
            version: 1,
            has_nonlinear,
            x: vec![0.0; n],
            xg: vec![0.0; n],
            iter: vec![0.0; n],
            next: vec![0.0; n],
            a: vec![0.0; few * few],
            rhs: vec![0.0; n],
            rhs_lin: vec![0.0; n],
            cache,
            cache_cursor: 0,
            lu,
            few,
            node_at,
            hanging,
            hangs,
            strays: circuit.devices.iter().map(|device| device.stray).collect(),
            stats: SimStats::default(),
            last_step: 0.0,
            after_restart: false,
            before: vec![0.0; n],
            mid: vec![0.0; n],
            step_before: 0.0,
            hold: 2,
            grew: false,
            stop: None,
            flux: vec![[0.0; 2]; node_count],
            gauges: Vec::new(),
            books: None,
        };
        simulator.refresh_step_limits();
        Ok(simulator)
    }

    /// Clips a gauge on, and gives the number it is asked by. It reads from this moment.
    pub fn add_gauge(&mut self, gauge: Gauge) -> usize {
        let last = self.reads(&gauge);
        self.gauges.push(GaugeRt {
            gauge,
            last,
            sum: 0.0,
            squares: 0.0,
        });
        self.gauges.len() - 1
    }

    /// What a gauge has read since it was clipped on, summed over time, and the square of
    /// it summed over time: divided by the time between two readings, the difference of
    /// the first is the mean, and of the second the mean of the square.
    pub fn gauge(&self, index: usize) -> (f64, f64) {
        self.gauges.get(index).map_or((0.0, 0.0), |gauge| (gauge.sum, gauge.squares))
    }

    /// The voltage of a node against ground summed over time since the start, V·s, and
    /// its square summed over time: what [`Simulator::gauge`] gives for a gauge.
    pub fn node_flux(&self, node: usize) -> (f64, f64) {
        self.flux.get(node).map_or((0.0, 0.0), |flux| (flux[0], flux[1]))
    }

    fn reads(&self, gauge: &Gauge) -> f64 {
        let volts = |node: usize| self.node_at.get(node).map_or(0.0, |&at| self.x[at]);
        match gauge {
            Gauge::Between(plus, minus) => volts(*plus) - volts(*minus),
            Gauge::Into(pins) => pins
                .iter()
                .map(|&(device, pin)| self.rt.get(device).and_then(|rt| rt.pin_i.get(pin)).copied().unwrap_or(0.0))
                .sum(),
        }
    }

    fn refresh_step_limits(&mut self) {
        let mut dt_max = self.opts.dt_max.max(self.opts.dt_min * 2.0);
        for kind in &self.kinds {
            if let Some(limit) = kind.waveform().and_then(|wave| wave.max_step()) {
                dt_max = dt_max.min(limit);
            }
        }
        self.dt_max_eff = dt_max;
        let levels = (dt_max / self.opts.dt_min).log2().floor();
        self.max_level = levels.clamp(0.0, 60.0) as u32;
        self.level = self.level.min(self.max_level);
    }

    pub fn time(&self) -> f64 {
        self.time
    }

    pub fn node_count(&self) -> usize {
        self.node_count
    }

    /// How many unknowns the circuit has, and how many of them are solved for together:
    /// fewer, where sources hang on nothing.
    pub fn unknowns(&self) -> (usize, usize) {
        (self.n, self.few)
    }

    pub fn device_count(&self) -> usize {
        self.kinds.len()
    }

    pub fn device(&self, index: usize) -> &DeviceKind {
        &self.kinds[index]
    }

    /// Voltage of a node against ground, V.
    pub fn node_voltage(&self, node: usize) -> f64 {
        self.x[self.node_at[node]]
    }

    /// Current flowing into the device at one of its pins, A.
    pub fn pin_current(&self, device: usize, pin: usize) -> f64 {
        self.rt[device].pin_i[pin]
    }

    /// Charge that has flowed into the device at one of its pins since the start, C.
    pub fn pin_charge(&self, device: usize, pin: usize) -> f64 {
        self.rt[device].charge[pin]
    }

    /// Power the device turns into heat right now, W.
    pub fn heat_power(&self, device: usize) -> f64 {
        self.rt[device].heat
    }

    /// Heat the device has released since the start, J.
    pub fn heat_energy(&self, device: usize) -> f64 {
        self.rt[device].heat_energy
    }

    pub fn stats(&self) -> SimStats {
        SimStats {
            orderings: self.lu.orders() + self.cache.iter().map(|entry| entry.lu.orders()).sum::<u64>(),
            ..self.stats
        }
    }

    /// Begins to keep the books of the circuit from this moment (see [`Ledger`]), or begins
    /// them anew. It costs a pass over every leg at every step, and is for tests.
    pub fn keep_books(&mut self) {
        let mut node_of = vec![usize::MAX; self.n];
        for (node, &at) in self.node_at.iter().enumerate() {
            node_of[at] = node;
        }
        let power = self
            .kinds
            .iter()
            .zip(&self.rt)
            .map(|(kind, rt)| (0..kind.pin_count()).map(|pin| self.x[rt.n[pin]] * rt.pin_i[pin]).sum())
            .collect();
        self.books = Some(Box::new(Books {
            steps: 0,
            unsettled: 0,
            power,
            work: vec![0.0; self.kinds.len()],
            heat_first: self.rt.iter().map(|rt| rt.heat_energy).collect(),
            held_first: self.kinds.iter().zip(&self.rt).map(|(kind, rt)| held(kind, rt)).collect(),
            changed: vec![false; self.kinds.len()],
            node_of,
            sums: vec![0.0; self.n],
            sizes: vec![0.0; self.n],
            node_share: 0.0,
            node_amps: 0.0,
            node: 0,
            node_time: 0.0,
            node_legs: Vec::new(),
            device_amps: 0.0,
            device: 0,
            power_share: 0.0,
            power_watts: [0.0; 3],
            power_device: 0,
            power_time: 0.0,
            inner_share: 0.0,
            inner_amps: 0.0,
            inner_device: 0,
            inner_time: 0.0,
            began: self.time,
        }));
    }

    /// What the books say, where they are kept.
    pub fn ledger(&self) -> Option<Ledger> {
        let books = self.books.as_ref()?;
        let energy = self
            .kinds
            .iter()
            .zip(&self.rt)
            .enumerate()
            .map(|(device, (kind, rt))| [books.work[device], rt.heat_energy - books.heat_first[device], held(kind, rt) - books.held_first[device]])
            .collect();
        Some(Ledger {
            steps: books.steps,
            unsettled: books.unsettled,
            node_share: books.node_share,
            node_amps: books.node_amps,
            node: books.node,
            node_time: books.node_time,
            node_legs: books.node_legs.clone(),
            device_amps: books.device_amps,
            device: books.device,
            power_share: books.power_share,
            power_watts: books.power_watts,
            power_device: books.power_device,
            power_time: books.power_time,
            inner_share: books.inner_share,
            inner_amps: books.inner_amps,
            inner_device: books.inner_device,
            inner_time: books.inner_time,
            energy,
            changed: books.changed.clone(),
            seconds: self.time - books.began,
        })
    }

    /// The size of the last accepted step, s.
    pub fn last_step(&self) -> f64 {
        self.last_step
    }

    pub fn options(&self) -> SimOptions {
        self.opts
    }

    /// Changes the largest time step, for example when the scope timebase changes.
    pub fn set_dt_max(&mut self, dt_max: f64) {
        if dt_max > 0.0 && dt_max != self.opts.dt_max {
            self.opts.dt_max = dt_max;
            self.level = 0;
            self.refresh_step_limits();
            self.level = self.level.max(RESTART_LEVEL.min(self.max_level));
        }
    }

    /// Replaces the parameters of a device while the simulation runs: a switch is thrown, a
    /// potentiometer turned, a value edited. The device must stay of the same kind.
    pub fn update_device(&mut self, index: usize, kind: DeviceKind) -> Result<(), SimError> {
        if index >= self.kinds.len() || !self.kinds[index].same_shape(&kind) {
            return Err(SimError::BadDevice {
                device: index,
                reason: "a device can only be updated with one of the same kind",
            });
        }
        if self.kinds[index] != kind {
            self.kinds[index] = kind;
            if let Some(books) = &mut self.books {
                books.changed[index] = true;
            }
            self.refresh_step_limits();
            // A source that hangs is felt by nothing else in the circuit: its free end goes
            // where it now holds it, and the solver carries on as it was.
            if self.hangs[index] {
                hang(&self.hanging, &self.kinds, &self.rt, self.time, &mut self.x);
                return Ok(());
            }
            self.version += 1;
            self.restart = true;
        }
        Ok(())
    }

    /// A moment that no step may pass: the step that would is cut to end exactly there.
    /// Something outside the circuit, such as a microcontroller, changes a source at that
    /// moment. `None` takes the limit away.
    pub fn set_stop(&mut self, time: Option<f64>) {
        self.stop = time;
    }

    /// Sets the voltage of a capacitor or the current of an inductor, as an initial condition.
    pub fn set_state(&mut self, device: usize, value: f64) {
        if self.kinds[device].state_count() >= 1 {
            self.rt[device].st[0].x = value;
            self.rt[device].st[0].dx = 0.0;
            self.restart = true;
            if let Some(books) = &mut self.books {
                books.changed[device] = true;
            }
        }
    }

    /// The voltage of a capacitor or the current of an inductor.
    pub fn state(&self, device: usize) -> Option<f64> {
        (self.kinds[device].state_count() >= 1).then(|| self.rt[device].st[0].x)
    }

    fn next_breakpoint(&self) -> Option<f64> {
        let mut nearest: Option<f64> = None;
        for kind in &self.kinds {
            if let Some(time) = kind
                .waveform()
                .and_then(|wave| wave.next_breakpoint(self.time))
            {
                nearest = Some(nearest.map_or(time, |current: f64| current.min(time)));
            }
        }
        nearest
    }

    /// Finds or builds the matrix of the linear devices for this step size.
    fn linear_cache(&mut self, alpha: f64) -> usize {
        let bits = alpha.to_bits();
        if let Some(index) = self.cache.iter().position(|entry| {
            entry.valid && entry.alpha_bits == bits && entry.version == self.version
        }) {
            return index;
        }
        let index = self.cache_cursor;
        self.cache_cursor = (self.cache_cursor + 1) % self.cache.len();

        // A source that hangs has no part in the equations: both of its unknowns are
        // set from what was solved.
        let few = self.few;
        let entry = &mut self.cache[index];
        entry.matrix.fill(0.0);
        for ((kind, rt), &hangs) in self.kinds.iter().zip(&self.rt).zip(&self.hangs) {
            if !hangs {
                stamp_linear(kind, rt, alpha, &mut entry.matrix, few);
            }
        }
        for unknown in 1..few {
            if !self.is_current[unknown] {
                entry.matrix[unknown * few + unknown] += GMIN;
            }
        }
        for column in 0..few {
            entry.matrix[column] = 0.0;
        }
        entry.matrix[0] = 1.0;
        entry.alpha_bits = bits;
        entry.version = self.version;
        entry.valid = true;
        entry.factored = false;
        entry.regular = false;
        index
    }

    /// Solves the circuit equations at time `t` for one stage. The result is left in
    /// `self.next`; the return value says whether Newton's method converged.
    fn solve_stage(&mut self, t: f64, coef: &Coef, from_intermediate: bool) -> Result<bool, SimError> {
        // For the tests that stand inside the solver: see `UNSOLVABLE`.
        #[cfg(test)]
        {
            if told_unsolvable(from_intermediate) {
                return Err(SimError::Singular { time: t });
            }
        }
        let few = self.few;
        let cache_index = self.linear_cache(coef.alpha);

        self.rhs_lin.fill(0.0);
        for ((kind, rt), &hangs) in self.kinds.iter().zip(&self.rt).zip(&self.hangs) {
            if !hangs {
                stamp_rhs(kind, rt, t, coef, &mut self.rhs_lin);
            }
        }
        self.rhs_lin[0] = 0.0;

        if !self.has_nonlinear {
            let entry = &mut self.cache[cache_index];
            if !entry.factored {
                entry.regular = entry.lu.factor(&entry.matrix);
                entry.factored = true;
                self.stats.factorizations += 1;
            }
            if !entry.regular {
                return Err(SimError::Singular { time: t });
            }
            entry.lu.solve(&self.rhs_lin[..few], &mut self.next[..few]);
            hang(&self.hanging, &self.kinds, &self.rt, t, &mut self.next);
            return Ok(self.next.iter().all(|value| value.is_finite()));
        }

        self.foresee(t, from_intermediate);
        for (kind, rt) in self.kinds.iter().zip(self.rt.iter_mut()) {
            rt.vlim = limit_reference(kind, rt, &self.iter);
            rt.memo = [0.0; 2];
            rt.reach = [f64::NEG_INFINITY, f64::INFINITY];
            rt.seeks = false;
        }

        // Whether a shorter step can still be asked for, should this one not be solved.
        let can_cut = self.level < self.max_level;
        // The nearest a try has come to changing nothing, and the tries since.
        let (mut nearest, mut tries_since) = (f64::INFINITY, 0u32);
        // The tries, one after another, that no node could tell from the one before.
        let mut close = 0u32;
        let mut settled = false;
        for iteration in 0..self.opts.max_newton {
            self.a.copy_from_slice(&self.cache[cache_index].matrix);
            self.rhs.copy_from_slice(&self.rhs_lin);
            // Whether a part held a voltage back, and whether one is halving its way to
            // the answer: that one is not going round and round, whatever the rest says.
            let (mut limited, mut seeking) = (false, false);
            for (kind, rt) in self.kinds.iter().zip(self.rt.iter_mut()) {
                if kind.is_nonlinear() {
                    limited |= stamp_nonlinear(kind, rt, &self.iter, &mut self.a, &mut self.rhs, few);
                    seeking |= rt.seeks;
                }
            }
            pin_ground(&mut self.a, &mut self.rhs, few);

            self.stats.newton_iterations += 1;
            self.stats.factorizations += 1;
            #[cfg(test)]
            self.weary();
            if !self.lu.factor(&self.a) {
                return Err(SimError::Singular { time: t });
            }
            self.lu.solve(&self.rhs[..few], &mut self.next[..few]);
            if !self.next[..few].iter().all(|value| value.is_finite()) {
                break;
            }

            // How much this try changed, against what counts as no change: the unknown
            // that moved the most, in units of what it may move by.
            let mut moved = 0.0f64;
            for unknown in 1..few {
                let (new, old) = (self.next[unknown], self.iter[unknown]);
                let floor = if self.is_current[unknown] {
                    self.opts.abstol
                } else {
                    self.opts.vntol
                };
                moved = moved.max((new - old).abs() / (self.opts.reltol * new.abs().max(old.abs()) + floor));
            }
            if !limited && moved <= 1.0 {
                // No node can tell this try from the last. A junction still can, where the
                // voltage across it moved by more than its current forgives.
                close += 1;
                let mut junction = 0.0f64;
                for (kind, rt) in self.kinds.iter().zip(&self.rt) {
                    if kind.is_nonlinear() {
                        junction = junction.max(junction_move(kind, rt, &self.iter, &self.next));
                    }
                }
                if junction <= 1.0 || close >= CLOSE_TRIES || iteration + 1 == self.opts.max_newton {
                    settled = true;
                    break;
                }
                // It is not going round and round: it is on its way down an exponential, by
                // so much at each try. It goes on from where this try came to, whole.
                self.iter[..few].copy_from_slice(&self.next[..few]);
                continue;
            }
            close = 0;

            // A solving that comes no nearer is on its way round and round. Where a
            // shorter step can be asked for, that is asked for now, and not after sixty
            // tries: two transistors that change places took a million solvings for
            // every second of a circuit for nothing but this.
            if moved < 0.5 * nearest {
                nearest = moved;
                tries_since = 0;
            } else if !seeking {
                tries_since += 1;
                if can_cut && tries_since >= STILL_TRIES {
                    break;
                }
            }

            // When the plain iteration keeps circling, shorten its steps. Not those of a
            // try that a part is halving in: it has to see where the try went, whole.
            let relax = if seeking {
                1.0
            } else if iteration >= 30 {
                0.25
            } else if iteration >= 15 {
                0.5
            } else {
                1.0
            };
            for (value, new) in self.iter[..few].iter_mut().zip(&self.next[..few]) {
                *value += relax * (new - *value);
            }
        }
        if !settled {
            self.next[..few].copy_from_slice(&self.iter[..few]);
        }
        // What hangs is not asked while the rest is looked for, and is set once it is found.
        hang(&self.hanging, &self.kinds, &self.rt, t, &mut self.next);
        Ok(settled)
    }

    /// Where a solving sets out from: `iter` is set to where the unknowns were heading.
    ///
    /// Newton's method finds the answer in fewer tries the nearer it sets out, and the
    /// nearest that is known before any try is where the circuit was going: the curve
    /// through the last three moments the unknowns are known at, carried on to the moment
    /// this solving stands at. Along the smooth stretch of a waveform that is right to
    /// within what counts as an answer, and one try confirms it. It is a guess and
    /// nothing more: whatever it is, the tries that follow it end where the equations say.
    fn foresee(&mut self, t: f64, from_intermediate: bool) {
        let start = if from_intermediate { &self.xg } else { &self.x };
        self.iter.copy_from_slice(start);
        // Nothing to go by before the first step, and nothing that holds across a
        // sudden change.
        if self.step_before <= 0.0 || self.restart || self.after_restart {
            return;
        }
        // Three moments, counted from now, and what the unknowns were at each. Of the
        // first stage: a step ago, the middle of that step, and now. Of the second: the
        // middle of the step before, now, and the first stage of this step.
        let ahead = t - self.time;
        let back = -(1.0 - GAMMA) * self.step_before;
        let (moments, at): ([f64; 3], [&[f64]; 3]) = if from_intermediate {
            ([back, 0.0, GAMMA * ahead], [&self.mid, &self.x, &self.xg])
        } else {
            ([-self.step_before, back, 0.0], [&self.before, &self.mid, &self.x])
        };
        let [a, b, c] = moments;
        let weights = [
            (ahead - b) * (ahead - c) / ((a - b) * (a - c)),
            (ahead - a) * (ahead - c) / ((b - a) * (b - c)),
            (ahead - a) * (ahead - b) / ((c - a) * (c - b)),
        ];
        if weights.iter().all(|weight| weight.is_finite() && weight.abs() < 12.0) {
            for (index, guess) in self.iter.iter_mut().enumerate() {
                *guess = weights[0] * at[0][index] + weights[1] * at[1][index] + weights[2] * at[2][index];
            }
        } else {
            // This step is much longer than the one before it, and a curve carried that
            // far says more about its own bend than about the circuit: the straight line
            // through the two moments that are furthest apart, if that is not as far.
            let (from, to, stretch) = if from_intermediate {
                (at[1], at[2], (ahead - c) / (c - b))
            } else {
                (at[0], at[2], (ahead - c) / (c - a))
            };
            if !(stretch.is_finite() && stretch <= 2.0) {
                return;
            }
            for ((guess, &before), &now) in self.iter.iter_mut().zip(from).zip(to) {
                *guess = now + (now - before) * stretch;
            }
        }
        self.iter[0] = 0.0;
    }

    /// Advances the simulation by one time step and returns its size. Where a moment to
    /// stop at is nearer than a clock can tell, the time is set to it and no step is
    /// taken: the size returned is then nothing.
    pub fn step(&mut self) -> Result<f64, SimError> {
        if self.restart {
            self.level = self.level.max(RESTART_LEVEL.min(self.max_level));
            self.calm = 0;
        }
        let stop = self.stop.filter(|stop| *stop > self.time);
        let breakpoint = match (self.next_breakpoint(), stop) {
            (Some(corner), Some(stop)) => Some(corner.min(stop)),
            (corner, stop) => corner.or(stop),
        };
        // A moment to stop at that is no further off than a clock can tell is reached
        // without a step. Two clocks that mean the same moment do not say it alike: twelve
        // times a fiftieth of a second is not 0.24 s to the last figure. The step between
        // the two was a millionth of a billionth of a second long, and what a capacitor
        // does in that time is nothing that can be told from the rounding of its voltage:
        // its current, which is how fast its voltage changes, came out as nothing or as
        // anything, at a node whose other currents no longer added up, and the step after
        // set out from that slope.
        if let Some(corner) = breakpoint {
            if corner - self.time <= NO_STEP * self.time.abs().max(1e-3) {
                self.time = corner;
                return Ok(0.0);
            }
        }

        loop {
            let nominal = self.dt_max_eff / (1u64 << self.level) as f64;
            let mut h = nominal;
            let mut clipped = false;
            if let Some(corner) = breakpoint {
                let remaining = corner - self.time;
                if remaining > 0.0 && remaining <= 1.25 * h {
                    h = remaining;
                    clipped = true;
                }
            }
            let at_floor = self.level >= self.max_level;
            let euler = self.restart;

            // Stage 1: to the intermediate point.
            let coef = Coef::first(h, euler);
            // A matrix that cannot be solved at one guess of Newton's method is often an
            // accident of that guess, and a shorter step gets past it. Only at the shortest
            // step is it the circuit's own fault.
            let converged = match self.solve_stage(self.time + GAMMA * h, &coef, false) {
                Err(SimError::Singular { .. }) if !at_floor => false,
                other => other?,
            };
            if !converged && !at_floor {
                self.unsettled();
                continue;
            }
            let mut forced = !converged;
            self.xg.copy_from_slice(&self.next);
            for (kind, rt) in self.kinds.iter().zip(self.rt.iter_mut()) {
                let count = kind.state_count();
                if count == 0 {
                    continue;
                }
                let values = state_values(kind, rt, &self.xg);
                for (state, value) in rt.st.iter_mut().zip(values).take(count) {
                    state.xg = value;
                    state.dxg = coef.alpha * value + coef.history(state);
                }
            }

            // Stage 2: to the end of the step.
            let coef = Coef::second(h);
            let converged = match self.solve_stage(self.time + h, &coef, true) {
                Err(SimError::Singular { .. }) if !at_floor => false,
                other => other?,
            };
            if !converged && !at_floor {
                self.unsettled();
                continue;
            }
            forced |= !converged;
            if forced && !self.next.iter().all(|value| value.is_finite()) {
                return Err(SimError::Singular { time: self.time });
            }

            // How far out the step is, by what each thing that stores has done in it.
            let mut error_ratio: f64 = 0.0;
            for ((kind, rt), &stray) in self.kinds.iter().zip(self.rt.iter_mut()).zip(&self.strays) {
                let count = kind.state_count();
                if count == 0 {
                    continue;
                }
                let is_current = matches!(kind, DeviceKind::Inductor { .. });
                // The capacitance behind each voltage that is stored, where it is one.
                let farads = match kind {
                    DeviceKind::Capacitor { farads } => [*farads, 0.0],
                    DeviceKind::Bjt(model) => [model.cbe, model.cbc],
                    DeviceKind::Mosfet(model) => [model.cgs, model.cgd],
                    _ => [0.0, 0.0],
                };
                let values = state_values(kind, rt, &self.next);
                for ((state, value), farads) in rt.st.iter_mut().zip(values).zip(farads).take(count) {
                    state.x1 = value;
                    state.dx1 = coef.alpha * value + coef.history(state);
                    // What is there for the solver and not for the circuit is solved for
                    // with the rest, and is not what a step is judged by.
                    if stray {
                        continue;
                    }
                    let error = 2.0
                        * LTE_CONSTANT
                        * h
                        * (state.dx / GAMMA - state.dxg / (GAMMA * (1.0 - GAMMA))
                            + state.dx1 / (1.0 - GAMMA));
                    let size = state.x.abs().max(value.abs());
                    let tolerance = if is_current {
                        // A current is judged against the largest the coil has carried. A
                        // winding that is switched carries its current and then none, many
                        // times a second: held to a thousandth of what is left of it, the
                        // solver followed the last microampere out of a motor at steps of
                        // a tenth of a microsecond.
                        self.opts.lte_rel * size.max(state.peak) + self.opts.lte_abs_i
                    } else if farads > 0.0 {
                        self.opts.lte_rel * size + self.opts.lte_abs_v.max(self.opts.lte_abs_q / farads)
                    } else {
                        self.opts.lte_rel * size + self.opts.lte_abs_v
                    };
                    error_ratio = error_ratio.max(error.abs() / tolerance);
                }
            }

            // After a sudden change the stored derivatives are stale, so the estimate is not
            // meaningful for that one step. Nor is it for the step after it, which sets out
            // from the slope the first one left: the mean slope across the jump, which is
            // not the slope behind it. Judged by that, a bridge that switches a motor sent
            // the solver down to steps of a nanosecond after every edge, to follow a
            // hundred picofarads that had long settled.
            let judged = !euler && !self.after_restart;
            if judged && error_ratio > 1.0 && !at_floor {
                let shrink = (error_ratio.cbrt().log2().ceil() as u32).clamp(1, 4);
                self.level = (self.level + shrink).min(self.max_level);
                self.calm = 0;
                self.stats.rejected += 1;
                continue;
            }

            // Accept the step.
            if forced {
                self.stats.nonconverged += 1;
                #[cfg(test)]
                self.weary();
            }
            self.before.copy_from_slice(&self.x);
            self.mid.copy_from_slice(&self.xg);
            self.step_before = h;
            std::mem::swap(&mut self.x, &mut self.next);
            self.time += h;
            for (kind, rt) in self.kinds.iter().zip(self.rt.iter_mut()) {
                for state in rt.st.iter_mut().take(kind.state_count()) {
                    state.x = state.x1;
                    state.dx = state.dx1;
                    state.peak = state.peak.max(state.x.abs());
                }
                let (mut pins, heat) = outputs(kind, rt, &self.x);
                if let DeviceKind::CurrentSource { wave } = kind {
                    let value = wave.value(self.time);
                    pins[0] = value;
                    pins[1] = -value;
                }
                for pin in 0..MAX_PINS {
                    rt.charge[pin] += 0.5 * (rt.pin_i[pin] + pins[pin]) * h;
                }
                rt.heat_energy += 0.5 * (rt.heat + heat) * h;
                rt.pin_i = pins;
                rt.heat = heat;
            }
            if let Some(books) = self.books.as_mut() {
                books.enter(&self.kinds, &self.rt, &self.x, h, self.time, forced);
            }
            // What the meters read: `next` holds what the nodes were before this step.
            for (flux, &at) in self.flux.iter_mut().zip(&self.node_at) {
                let (before, now) = (self.next[at], self.x[at]);
                // It went from the one to the other along a straight line.
                flux[0] += 0.5 * (before + now) * h;
                flux[1] += (before * before + before * now + now * now) * h / 3.0;
            }
            if !self.gauges.is_empty() {
                let mut gauges = std::mem::take(&mut self.gauges);
                for gauge in &mut gauges {
                    let (before, now) = (gauge.last, self.reads(&gauge.gauge));
                    gauge.sum += 0.5 * (before + now) * h;
                    gauge.squares += (before * before + before * now + now * now) * h / 3.0;
                    gauge.last = now;
                }
                self.gauges = gauges;
            }
            self.stats.steps += 1;
            #[cfg(test)]
            self.weary();
            self.last_step = h;
            self.restart = false;
            self.after_restart = euler;

            // A step that was made longer and has been taken: the longer step holds, and
            // half of what held the growing back is let go.
            if self.grew {
                self.hold = (self.hold / 2).max(2);
            }
            self.grew = false;
            // Grow the step once the error has stayed well below the tolerance: after
            // two calm steps, or as many as solvings that did not settle have asked for.
            // The error goes with the cube of the length. Where it is so small that a
            // step twice as long would be calm too, half as many are waited for: that is
            // what brings the step back up after an edge, one level at each step.
            let needed = if judged && error_ratio < 0.1 / 8.0 {
                (self.hold / 2).max(1)
            } else {
                self.hold
            };
            if !clipped && !euler && error_ratio < 0.1 {
                self.calm += 1;
                if self.calm >= needed && self.level > 0 {
                    self.level -= 1;
                    self.calm = 0;
                    self.grew = true;
                }
            } else if euler {
                self.calm = 1;
            } else if !clipped {
                self.calm = 0;
            }
            return Ok(h);
        }
    }

    /// A step whose equations were not solved is tried again a quarter as long. A solving
    /// that does not settle says that the circuit is on its way through something the step
    /// is too long for: two transistors changing places, a diode letting go. It is not
    /// over at the next step, and so the step is not made longer again at once: the calm
    /// steps asked for before it may grow are doubled each time, up to `HOLD_MOST`.
    fn unsettled(&mut self) {
        self.level = (self.level + 2).min(self.max_level);
        self.stats.rejected += 1;
        self.hold = (self.hold * 2).min(HOLD_MOST);
        self.calm = 0;
        self.grew = false;
    }

    /// Steps until the simulation time reaches `target`, or `max_steps` steps were taken.
    /// Returns the number of steps.
    pub fn run_until(&mut self, target: f64, max_steps: usize) -> Result<usize, SimError> {
        let mut steps = 0;
        while self.time < target && steps < max_steps {
            self.step()?;
            steps += 1;
        }
        Ok(steps)
    }
}

#[cfg(test)]
thread_local! {
    /// For the tests that stand inside the solver: the stage of a step whose equations are
    /// said to have no one answer (the second, or the first), and how many times more they
    /// are to be said so. No circuit of the tests makes a matrix that cannot be solved at
    /// one length of step and can at a shorter one, and what `step` does then, and what it
    /// does when there is no shorter step left, is too much to leave untried.
    pub(crate) static UNSOLVABLE: std::cell::Cell<Option<(bool, u32)>> = const { std::cell::Cell::new(None) };
}

/// Whether a test has said of this stage of a step that its equations cannot be solved.
/// Each time it is so, one is taken from the times it is still to be said.
#[cfg(test)]
fn told_unsolvable(second: bool) -> bool {
    match UNSOLVABLE.get() {
        Some((stage, times)) if stage == second && times > 0 => {
            UNSOLVABLE.set(Some((stage, times - 1)));
            true
        }
        _ => false,
    }
}

/// The most that one simulator of a test of this crate may be asked for: steps, solvings
/// of a circuit that is not a straight line, and steps that did not settle.
///
/// A change that breaks a model or the choosing of the step seldom makes a test fail. Its
/// circuit no longer settles, the solver goes on at its smallest step and counts, and a
/// test that waits for the end of a run waits for hours: it says nothing, to a person or
/// to a run that tries changes one by one. Of 422 changes tried before this was here, 83
/// ended that way, and one test alone was waited for 168 times.
///
/// Counted over every test of this crate when this was written (0.1.20), no simulator
/// took 32 768 steps or as many solvings, and the one that is starved on purpose left 49
/// steps unsettled. These are fifteen and twenty times that. A test that truly needs more
/// says so by raising them.
#[cfg(test)]
pub(crate) const TEST_STEPS: u64 = 500_000;
#[cfg(test)]
pub(crate) const TEST_SOLVINGS: u64 = 500_000;
#[cfg(test)]
pub(crate) const TEST_UNSETTLED: u64 = 1000;

#[cfg(test)]
impl Simulator {
    /// Stops a test whose simulator is asked for more than any test here needs.
    fn weary(&self) {
        let stats = &self.stats;
        assert!(
            stats.steps <= TEST_STEPS && stats.factorizations <= TEST_SOLVINGS && stats.nonconverged <= TEST_UNSETTLED,
            "a simulator of a test crawls: at {:e} s of its circuit it has taken {} steps, {} of them unsettled, and {} solvings, the last step {:e} s long. No test here needs a fifteenth of that (TEST_STEPS, TEST_SOLVINGS and TEST_UNSETTLED in sim.rs)",
            self.time,
            stats.steps,
            stats.nonconverged,
            stats.factorizations,
            self.last_step,
        );
    }
}

#[cfg(test)]
mod inside;
