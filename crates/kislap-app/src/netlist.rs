//! Turns the drawing into what the solver needs: which pins are connected, and by which wires.

use crate::doc::{Doc, PartId, PartKind, P};
use kislap_sim::{Circuit, DeviceKind};
use std::collections::HashMap;

/// A piece of wire between two neighbouring connection points. Currents are worked out per
/// piece, so that the animation shows where the current actually goes at a junction.
#[derive(Clone, Copy, Debug)]
pub struct Segment {
    pub a: P,
    pub b: P,
    pub net: usize,
    /// The wire of the drawing this piece is part of.
    pub wire: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Issue {
    /// There is no ground symbol; the named part's negative pin is used as 0 V.
    NoGround { reference: Option<String> },
    /// A pin that is connected to nothing.
    OpenPin { part: String, pin: &'static str },
    /// A label whose name no other label has: it joins its wire to nothing. `like` is a
    /// name another label has that differs from it only in its capital letters.
    LoneLabel { name: String, like: Option<String> },
    /// A label that is on no wire and on no pin.
    LabelOnNothing { name: String },
    Empty,
}

impl Issue {
    pub fn text(&self) -> String {
        match self {
            Issue::NoGround {
                reference: Some(name),
            } => format!(
                "No ground symbol. Voltages are measured from the negative pin of {name}."
            ),
            Issue::NoGround { reference: None } => {
                "No ground symbol and no source: there is nothing to measure against.".to_owned()
            }
            Issue::OpenPin { part, pin } => format!("{part}: the {pin} pin is not connected."),
            Issue::LoneLabel { name, like: Some(like) } => {
                format!("The label {name} is the only one of its name. There is a {like}: capital letters count.")
            }
            Issue::LabelOnNothing { name } => format!("A label {name} is on no wire and on no pin."),
            Issue::LoneLabel { name, like: None } => {
                format!("The label {name} is the only one of its name: it joins its wire to nothing. Give another wire the same name.")
            }
            Issue::Empty => "Place parts from the left and wire them together.".to_owned(),
        }
    }
}

/// One step of the walk over a net's wires that turns pin currents into wire currents.
#[derive(Clone, Copy, Debug)]
struct TreeEdge {
    /// The piece of wire, or [`HOP`] for the way from one label to another of its name,
    /// which carries current as a wire does and is not drawn.
    segment: usize,
    /// Point further from the root.
    child: usize,
    parent: usize,
    /// Whether the segment runs from the child to the parent.
    child_is_a: bool,
}

/// What stands for a piece of wire in the walk where there is none: two labels of one name.
const HOP: usize = usize::MAX;

#[derive(Clone, Debug, Default)]
pub struct Netlist {
    pub circuit: Circuit,
    /// Device index of each part that the solver simulates.
    pub part_device: HashMap<PartId, usize>,
    /// Solver node of each net.
    pub net_node: Vec<usize>,
    /// Net of every connection point: pins and wire ends.
    pub point_net: HashMap<P, usize>,
    pub segments: Vec<Segment>,
    pub issues: Vec<Issue>,
    /// Points where three or more wire pieces or pins meet, drawn as dots.
    pub junctions: Vec<P>,
    /// Pins with nothing connected to them.
    pub open_pins: Vec<P>,
    /// Every board with a microcontroller, and how its pins are joined to the solver.
    pub boards: Vec<BoardLink>,
    /// Every display, and the board whose two-wire bus it is on.
    pub displays: Vec<DisplayLink>,
    /// Every chip that the circuit itself powers, and every programmer.
    pub chips: Vec<ChipLink>,
    /// Every part of the catalogue of `units.rs`: a regulator, a 555, a relay.
    pub units: Vec<UnitLink>,
    /// Every board of the ESP32 family.
    pub esps: Vec<EspLink>,
    /// How warm the room is, °C, where parts drift as they warm. A cell is as warm.
    pub room: Option<f64>,
    /// How many pins of parts are on each net. A label is none: it is the wire itself.
    pub net_pins: Vec<u16>,

    /// Pins at each point, as (device, pin).
    point_pins: Vec<Vec<(usize, usize)>>,
    /// Tree edges ordered so that every child comes after its parent.
    tree: Vec<TreeEdge>,
}

/// A board in the circuit. Its 5 V pin is its rail: its USB plug feeds it, and so does its
/// regulator from VIN, and the board itself draws from it. Each pin that is joined to
/// something is two resistors, one up to that rail and one down to the board's ground:
/// what a pin gives comes out of the rail, and is no more than the rail has. A pin with
/// nothing on it is a source of its own that nothing feels.
#[derive(Clone, Debug)]
pub struct BoardLink {
    pub part: PartId,
    /// What stands for each pin, in the order the part has its pins. The supply pins and
    /// ground have nothing here.
    pub drivers: [Driver; 22],
    pub nodes: [usize; 22],
    pub nets: [usize; 22],
    /// What feeds it and what it takes: see [`Feed`].
    pub feed: Feed,
    /// The resistor that holds its reset pin up to the rail and the one that tugs it
    /// down, where that pin is joined to anything.
    pub reset: Option<(usize, usize)>,
}

/// How a board is fed, as the solver has it. `crate::supply` looks after these while the
/// circuit runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct Feed {
    /// The source that is its USB plug, the node it feeds, and whether the cable is in.
    pub plug: Option<(usize, usize)>,
    pub plugged: bool,
    /// The resistor that takes what the board takes for itself.
    pub own: Option<usize>,
    /// Its regulator, and the node of the pin it is fed at.
    pub regulator: Option<(usize, usize)>,
    /// The node of the rail its chip runs on, and of its ground.
    pub rail: usize,
    pub ground: usize,
    /// The capacitors the board has on that rail, and on the pin its plug feeds where
    /// that is another.
    pub rail_cap: Option<usize>,
    pub plug_cap: Option<usize>,
}

/// What kind of chip a [`ChipLink`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipKind {
    Tiny,
    Pic(crate::doc::PicModel),
    Programmer,
}

/// What stands for a pin of a chip in the solver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Driver {
    /// Nothing: a supply pin, a pin that only listens, or a pin with nothing on it.
    None,
    /// A source between the pin and the part's ground pin.
    Source(usize),
    /// A resistor up to the chip's supply pin and one down to its ground: the two halves
    /// of an output. Both are next to nothing while the pin listens.
    Pair(usize, usize),
}

/// A chip that the circuit itself powers (an ATtiny85, a PIC), or a programmer: the node and
/// the net of each of its pins, in the order the part has them, and what stands for each.
#[derive(Clone, Debug)]
pub struct ChipLink {
    pub part: PartId,
    pub kind: ChipKind,
    pub nodes: Vec<usize>,
    pub nets: Vec<usize>,
    pub drivers: Vec<Driver>,
    /// Whether anything is joined to each pin.
    pub wired: Vec<bool>,
    /// For a PIC: the crystal between its two clock pins, in hertz. A chip that is away in
    /// the socket of a seat has none there.
    pub crystal: Option<f64>,
    /// The crystal of the circuit the chip belongs to, wherever the chip is just now: what
    /// a program for it has to be built for.
    pub home_crystal: Option<f64>,
}

/// A part of the catalogue of `units.rs` in the circuit: what it is, where its pins are in
/// the solver, and the devices it is made of.
#[derive(Clone, Debug)]
pub struct UnitLink {
    pub part: PartId,
    pub def: &'static crate::units::UnitDef,
    pub nodes: Vec<usize>,
    pub nets: Vec<usize>,
    /// Its devices, in the order its family has them, and the solver's nodes of the
    /// points inside it. None of either for a part that is burnt.
    pub devices: Vec<usize>,
    pub inner: Vec<usize>,
    /// For each pin, the devices that end there, each with which of its own pins: the
    /// current into the pin is the sum of theirs.
    pub attached: Vec<Vec<(usize, usize)>>,
    /// What is set on the part: how a sensor is held and moved.
    pub set: Vec<f64>,
    /// For a speed controller, the brushless motor on its three outputs; for that motor,
    /// the controller.
    pub mate: Option<Mate>,
    /// For a radio, the Arduino whose four-wire bus it is on.
    pub host: Option<Host>,
    /// For a radio, whether some board has the wire beside its bus on one of its pins.
    pub wire_told: bool,
}

/// The Arduino that has a radio on its four-wire bus: which of the boards it is, and the
/// pins of it, as an Arduino numbers them, that the select wire of the radio and the wire
/// beside it are on. A radio is on the bus of a board when its clock, its data-in and its
/// data-out are each joined to a pin of that board by wires alone. On pins 13, 11 and 12
/// that is the bus of the chip itself, which a library speaks through; on those or on any
/// others a sketch can make the bus pin by pin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Host {
    pub board: usize,
    pub select: Option<u8>,
    pub wire: Option<u8>,
    /// Whether nothing but that pin of the board and the pin of the radio is on the select
    /// wire, and on the wire beside it: such a wire moves nothing else in the circuit.
    pub alone: [bool; 2],
    /// The pins its clock, its data-in and its data-out are on.
    pub bus: [u8; 3],
}

/// What a speed controller and the brushless motor on its outputs are to one another.
/// They are joined by wires alone: a part between an output and a wire of the motor is
/// not what a controller can drive a motor through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mate {
    /// Which of the units the other is.
    pub unit: usize,
    /// How many of the three wires are joined, each to one of the other's.
    pub wires: u8,
    /// Which way the motor turns: 1 with its wires A to A, B to B and C to C, or moved on
    /// by one or two all three; -1 with two of them changed over.
    pub way: f64,
}

/// A board of the ESP32 family in the circuit. Its 5 V pin is where its USB plug feeds
/// it; its regulator makes the 3.3 V of its other supply pin from that, and the chip and
/// its radio draw from there. Each pin of the chip that is joined to something is two
/// resistors, one up to the 3.3 V and one down to the board's ground, as on the Arduino;
/// a pin with nothing on it is a source of its own that nothing feels.
#[derive(Clone, Debug)]
pub struct EspLink {
    pub part: PartId,
    pub board: &'static crate::esp::EspBoard,
    /// What stands for each pin, in the order the part has its pins.
    pub drivers: Vec<Driver>,
    pub nodes: Vec<usize>,
    pub nets: Vec<usize>,
    pub feed: Feed,
}

/// What a pin that is switched to nothing still lets through, Ω.
pub const PIN_OPEN_OHMS: f64 = 1e9;

/// A display in the circuit, with the nodes and nets of its pins: GND, VCC, SCL, SDA.
#[derive(Clone, Debug)]
pub struct DisplayLink {
    pub part: PartId,
    pub nodes: [usize; 4],
    pub nets: [usize; 4],
    /// The board it answers to, and which of that board's displays it is: its clock and data
    /// pins are wired to that board's A5 and A4.
    pub board: Option<(usize, usize)>,
}

/// What a pin that only listens is to the circuit, Ω.
pub const PIN_FLOAT_OHMS: f64 = 1e8;

struct UnionFind {
    parent: Vec<usize>,
}

impl UnionFind {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
        }
    }

    fn find(&mut self, mut item: usize) -> usize {
        while self.parent[item] != item {
            self.parent[item] = self.parent[self.parent[item]];
            item = self.parent[item];
        }
        item
    }

    fn union(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        if a != b {
            self.parent[a] = b;
        }
    }
}

impl Netlist {
    pub fn build(doc: &Doc) -> Self {
        // Every pin and every wire end is a point where things can connect.
        let mut points: Vec<P> = Vec::new();
        let mut index_of: HashMap<P, usize> = HashMap::new();
        let mut point_index = |p: P, points: &mut Vec<P>| -> usize {
            *index_of.entry(p).or_insert_with(|| {
                points.push(p);
                points.len() - 1
            })
        };
        let mut part_pins: Vec<Vec<usize>> = Vec::with_capacity(doc.parts.len());
        for part in &doc.parts {
            let pins = part
                .pin_positions()
                .into_iter()
                .map(|p| point_index(p, &mut points))
                .collect();
            part_pins.push(pins);
        }
        for wire in &doc.wires {
            point_index(wire.a, &mut points);
            point_index(wire.b, &mut points);
        }

        // A wire connects everything that lies on it. Two wires that merely cross do not
        // connect: neither has an end on the other.
        let mut sets = UnionFind::new(points.len());
        let mut on_wire: Vec<Vec<usize>> = Vec::with_capacity(doc.wires.len());
        for wire in &doc.wires {
            let mut touching: Vec<usize> = points
                .iter()
                .enumerate()
                .filter(|(_, p)| wire.touches(**p))
                .map(|(index, _)| index)
                .collect();
            let anchor = index_of[&wire.a];
            for &index in &touching {
                sets.union(index, anchor);
            }
            // Order the points along the wire to cut it into pieces.
            touching.sort_by_key(|&index| {
                let p = points[index];
                ((p.x - wire.a.x) as i64).pow(2) + ((p.y - wire.a.y) as i64).pow(2)
            });
            on_wire.push(touching);
        }

        // Labels: every wire that carries the same name is one net, as if a wire ran from
        // the first label of that name to each of the others. Those ways are kept, so
        // that the current that passes from one piece of the net to another is counted.
        let mut named: HashMap<&str, (usize, usize)> = HashMap::new();
        let mut hops: Vec<(usize, usize)> = Vec::new();
        let mut labels_at = vec![0usize; points.len()];
        for (part, pins) in doc.parts.iter().zip(&part_pins) {
            let PartKind::Label { name } = &part.kind else {
                continue;
            };
            labels_at[pins[0]] += 1;
            let name = name.trim();
            if name.is_empty() {
                continue;
            }
            match named.get_mut(name) {
                Some((first, count)) => {
                    *count += 1;
                    if sets.find(*first) != sets.find(pins[0]) {
                        hops.push((*first, pins[0]));
                    }
                    sets.union(pins[0], *first);
                }
                None => {
                    named.insert(name, (pins[0], 1));
                }
            }
        }

        // Number the nets.
        let mut net_of_root: HashMap<usize, usize> = HashMap::new();
        let mut point_net_index: Vec<usize> = Vec::with_capacity(points.len());
        for index in 0..points.len() {
            let root = sets.find(index);
            let next = net_of_root.len();
            point_net_index.push(*net_of_root.entry(root).or_insert(next));
        }
        let net_count = net_of_root.len();
        let mut net_pins = vec![0u16; net_count];
        for (part, pins) in doc.parts.iter().zip(&part_pins) {
            if matches!(part.kind, PartKind::Label { .. }) {
                continue;
            }
            for pin in pins {
                let count = &mut net_pins[point_net_index[*pin]];
                *count = count.saturating_add(1);
            }
        }

        // Which nets are ground.
        let mut issues = Vec::new();
        let mut is_ground = vec![false; net_count];
        let mut has_ground = false;
        for (part, pins) in doc.parts.iter().zip(&part_pins) {
            if part.kind == PartKind::Ground {
                is_ground[point_net_index[pins[0]]] = true;
                has_ground = true;
            }
        }
        if doc.parts.is_empty() {
            issues.push(Issue::Empty);
        } else if !has_ground {
            let reference = doc.parts.iter().zip(&part_pins).find(|(part, _)| {
                matches!(
                    part.kind,
                    PartKind::Battery { .. } | PartKind::FunctionGen { .. }
                )
            });
            match reference {
                Some((part, pins)) => {
                    is_ground[point_net_index[pins[1]]] = true;
                    issues.push(Issue::NoGround {
                        reference: Some(part.name.clone()),
                    });
                }
                None => {
                    if net_count > 0 {
                        is_ground[0] = true;
                    }
                    issues.push(Issue::NoGround { reference: None });
                }
            }
        }

        // Parts that lie about unwired, or are wired to each other and to no ground, are
        // islands: nothing says what their voltages are measured from. Each gets one point
        // to be reckoned from. Without it the solver has only its smallest conductance to
        // hold an island by, and against a large capacitor that is too little to count.
        let mut island = UnionFind::new(net_count);
        for (part, pins) in doc.parts.iter().zip(&part_pins) {
            // The two sides of a transformer, a relay or an optocoupler have nothing
            // between them that conducts: each side is of whatever island it is wired to.
            if let Some(def) = part.kind.unit_def() {
                for side in def.sides() {
                    for pair in side.windows(2) {
                        if let (Some(&a), Some(&b)) = (pins.get(pair[0]), pins.get(pair[1])) {
                            island.union(point_net_index[a], point_net_index[b]);
                        }
                    }
                }
                continue;
            }
            for pair in pins.windows(2) {
                island.union(point_net_index[pair[0]], point_net_index[pair[1]]);
            }
        }
        let mut held = vec![false; net_count];
        for net in 0..net_count {
            if is_ground[net] {
                held[island.find(net)] = true;
            }
        }
        // Where an island has something with a ground of its own, that is its point: the
        // minus of a source, the ground wire of a programmer, the ground pin of a board or a
        // chip. What reads its pins reads them against that.
        let mut own_ground: Vec<usize> = Vec::new();
        for (part, pins) in doc.parts.iter().zip(&part_pins) {
            let pin = match &part.kind {
                PartKind::Battery { .. } | PartKind::FunctionGen { .. } => Some(1),
                PartKind::Programmer { .. } | PartKind::Seat { .. } => Some(crate::doc::PROG_GND),
                PartKind::Board { .. } => Some(crate::doc::BOARD_GND),
                PartKind::Esp { board, .. } => crate::esp::board(board).special(crate::esp::PGND),
                PartKind::Tiny { .. } => Some(crate::doc::TINY_GND),
                PartKind::Pic { model, .. } => model.kind().legs().iter().position(|(leg, _)| *leg == kislap_pic::Leg::Ground),
                PartKind::Unit { number, .. } => crate::units::def(number).ground(),
                _ => None,
            };
            if let Some(point) = pin.and_then(|pin| pins.get(pin)) {
                own_ground.push(point_net_index[*point]);
            }
        }
        for net in own_ground.into_iter().chain(0..net_count) {
            let root = island.find(net);
            if !held[root] {
                is_ground[net] = true;
                held[root] = true;
            }
        }

        let mut circuit = Circuit::new();
        let net_node: Vec<usize> = is_ground
            .iter()
            .map(|&ground| if ground { 0 } else { circuit.node() })
            .collect();

        // Count what is attached to every point, to report open pins and to draw junction dots.
        // A label is no pin of anything: it makes no dot where it sits on a wire.
        let mut attached = vec![0usize; points.len()];
        for (part, pins) in doc.parts.iter().zip(&part_pins) {
            if matches!(part.kind, PartKind::Label { .. }) {
                continue;
            }
            for &point in pins {
                attached[point] += 1;
            }
        }
        let mut segments = Vec::new();
        for (wire, touching) in on_wire.iter().enumerate() {
            for pair in touching.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                if a == b {
                    continue;
                }
                attached[a] += 1;
                attached[b] += 1;
                segments.push(Segment {
                    a: points[a],
                    b: points[b],
                    net: point_net_index[a],
                    wire,
                });
            }
        }
        let junctions = points
            .iter()
            .zip(&attached)
            .filter(|(_, &count)| count >= 3)
            .map(|(p, _)| *p)
            .collect();

        // Devices.
        let mut part_device = HashMap::new();
        let mut point_pins: Vec<Vec<(usize, usize)>> = vec![Vec::new(); points.len()];
        let mut open_pins = Vec::new();
        let mut boards: Vec<BoardLink> = Vec::new();
        let mut displays: Vec<DisplayLink> = Vec::new();
        let mut chips: Vec<ChipLink> = Vec::new();
        let mut units: Vec<UnitLink> = Vec::new();
        let mut esps: Vec<EspLink> = Vec::new();
        for (part, pins) in doc.parts.iter().zip(&part_pins) {
            // A board or a chip has more pins than a circuit uses: one left open is nothing
            // to report. Nor is the control leg of a 555, or the contact of a relay that is
            // not used.
            let many_pins = matches!(
                part.kind,
                PartKind::Board { .. } | PartKind::Esp { .. } | PartKind::Tiny { .. } | PartKind::Pic { .. } | PartKind::Programmer { .. } | PartKind::Seat { .. }
            ) || part.kind.unit_def().is_some_and(|def| !def.open_matters());
            if let PartKind::Label { name } = &part.kind {
                // A label is told of by its name: that it is on nothing, or that no
                // other label is called as it is.
                let name = name.trim();
                if attached[pins[0]] == 0 {
                    open_pins.push(points[pins[0]]);
                    issues.push(Issue::LabelOnNothing { name: name.to_owned() });
                } else if !name.is_empty() && named.get(name).is_some_and(|(_, count)| *count == 1) {
                    let like = named.keys().find(|other| **other != name && other.eq_ignore_ascii_case(name)).map(|other| (*other).to_owned());
                    issues.push(Issue::LoneLabel { name: name.to_owned(), like });
                }
                continue;
            }
            if part.kind != PartKind::Ground && !many_pins {
                for (pin, &point) in pins.iter().enumerate() {
                    // A label on a pin is as good as a wire to it.
                    if attached[point] + labels_at[point] < 2 {
                        open_pins.push(points[point]);
                        issues.push(Issue::OpenPin {
                            part: part.name.clone(),
                            pin: part.kind.pins()[pin].name,
                        });
                    }
                }
            }
            let nodes: Vec<usize> = pins
                .iter()
                .map(|&point| net_node[point_net_index[point]])
                .collect();
            match part.kind {
                PartKind::Board { usb, .. } => {
                    use crate::doc::{BOARD_5V, BOARD_GND, BOARD_PINS, BOARD_RST, BOARD_VIN};
                    let mut link = BoardLink {
                        part: part.id,
                        drivers: [Driver::None; 22],
                        nodes: [0; 22],
                        nets: [0; 22],
                        feed: Feed {
                            plugged: usb,
                            rail: nodes[BOARD_5V],
                            ground: nodes[BOARD_GND],
                            ..Feed::default()
                        },
                        reset: None,
                    };
                    for (pin, &point) in pins.iter().enumerate() {
                        link.nodes[pin] = nodes[pin];
                        link.nets[pin] = point_net_index[point];
                    }
                    // A device between some of its pins, each end where that pin is.
                    let mut add = |kind: DeviceKind, ends: &[usize]| -> usize {
                        let at: Vec<usize> = ends.iter().map(|pin| nodes[*pin]).collect();
                        let device = circuit.add(kind, &at);
                        for (end, pin) in ends.iter().enumerate() {
                            point_pins[pins[*pin]].push((device, end));
                        }
                        device
                    };
                    let wired = |pin: usize| attached[pins[pin]] >= 2;
                    let source = |volts: f64, ohms: f64| DeviceKind::VoltageSource {
                        wave: kislap_sim::Waveform::Dc(volts),
                        series_ohms: ohms,
                    };
                    // Its rail is its 5 V pin. The plug feeds it while the cable is in, and
                    // the board takes from it what it takes for itself.
                    link.feed.plug = Some((add(crate::supply::plug(usb), &[BOARD_5V, BOARD_GND]), nodes[BOARD_5V]));
                    let own = crate::supply::USB_VOLTS / crate::supply::NANO_TAKES;
                    link.feed.own = Some(add(DeviceKind::Resistor { ohms: own }, &[BOARD_5V, BOARD_GND]));
                    // And the capacitors the board has on that rail.
                    link.feed.rail_cap = Some(add(DeviceKind::Capacitor { farads: crate::supply::NANO_RAIL_FARADS }, &[BOARD_5V, BOARD_GND]));
                    // Its regulator makes the rail from VIN, where VIN is joined to anything.
                    if wired(BOARD_VIN) {
                        let model = crate::supply::regulator(crate::supply::NANO_REGULATOR, doc.heat.then(|| doc.room())).model;
                        let device = add(DeviceKind::Regulator(model), &[BOARD_VIN, BOARD_5V, BOARD_GND, BOARD_VIN]);
                        link.feed.regulator = Some((device, nodes[BOARD_VIN]));
                    }
                    for (pin, number) in BOARD_PINS.iter().enumerate() {
                        link.drivers[pin] = match (number, pin) {
                            // A pin that a program uses begins as an input. Joined to
                            // something, it is two resistors between the rail and ground;
                            // joined to nothing, a source that nothing feels.
                            (Some(_), _) if wired(pin) => {
                                let (up, down) = crate::supply::pair_of((0.0, PIN_FLOAT_OHMS), crate::supply::USB_VOLTS);
                                Driver::Pair(
                                    add(DeviceKind::Resistor { ohms: up }, &[pin, BOARD_5V]),
                                    add(DeviceKind::Resistor { ohms: down }, &[pin, BOARD_GND]),
                                )
                            }
                            (Some(_), _) => Driver::Source(add(source(0.0, PIN_FLOAT_OHMS), &[pin, BOARD_GND])),
                            // The reset pin is held up to the rail by 10 kΩ, and the
                            // computer tugs it down as it opens the port.
                            (None, BOARD_RST) if wired(pin) => {
                                let pull = add(DeviceKind::Resistor { ohms: 10_000.0 }, &[pin, BOARD_5V]);
                                let tug = add(DeviceKind::Resistor { ohms: PIN_OPEN_OHMS }, &[pin, BOARD_GND]);
                                link.reset = Some((pull, tug));
                                Driver::None
                            }
                            (None, BOARD_RST) => Driver::Source(add(source(crate::supply::USB_VOLTS, 10_000.0), &[pin, BOARD_GND])),
                            _ => Driver::None,
                        };
                    }
                    boards.push(link);
                    continue;
                }
                // The seat is only wiring: what is in its socket is joined to its six pins.
                PartKind::Seat { .. } => continue,
                PartKind::Tiny { .. } | PartKind::Pic { .. } | PartKind::Programmer { .. } => {
                    // Where each leg is joined: to its own pin of the drawing, or, for a PIC
                    // that sits in the socket of a seat, to the pin of the seat that the
                    // socket leads it to. A leg that the socket leads nowhere has nothing.
                    let mut places: Vec<Option<usize>> = pins.iter().map(|&point| Some(point)).collect();
                    if let PartKind::Pic { away: true, model, .. } = &part.kind {
                        let legs = model.kind().legs().len();
                        let seat = doc.seat_of(part.id).and_then(|(seat, row, j1, straps)| {
                            let index = doc.parts.iter().position(|other| other.id == seat.id)?;
                            Some((&part_pins[index], row, j1, straps))
                        });
                        for (leg, place) in places.iter_mut().enumerate() {
                            *place = seat.and_then(|(header, row, j1, straps)| {
                                let socket_pin = crate::doc::seat_socket_pin(row, legs, leg + 1)?;
                                let signal = crate::doc::seat_signal(socket_pin, j1, straps)?;
                                Some(header[signal.pin()])
                            });
                        }
                    }
                    let leg_nodes: Vec<usize> = places.iter().map(|place| place.map_or(0, |point| net_node[point_net_index[point]])).collect();
                    let mut link = ChipLink {
                        part: part.id,
                        kind: match &part.kind {
                            PartKind::Tiny { .. } => ChipKind::Tiny,
                            PartKind::Pic { model, .. } => ChipKind::Pic(*model),
                            _ => ChipKind::Programmer,
                        },
                        nodes: leg_nodes.clone(),
                        nets: places.iter().map(|place| place.map_or(usize::MAX, |point| point_net_index[point])).collect(),
                        drivers: vec![Driver::None; pins.len()],
                        wired: places.iter().map(|place| place.is_some_and(|point| attached[point] >= 2)).collect(),
                        crystal: None,
                        home_crystal: None,
                    };
                    // A device between two legs, where both are joined to something and not
                    // to the same thing.
                    let mut add = |kind: DeviceKind, a: usize, b: usize| -> Option<usize> {
                        let (from, to) = (places[a]?, places[b]?);
                        if leg_nodes[a] == leg_nodes[b] {
                            return None;
                        }
                        let device = circuit.add(kind, &[leg_nodes[a], leg_nodes[b]]);
                        point_pins[from].push((device, 0));
                        point_pins[to].push((device, 1));
                        Some(device)
                    };
                    let open = DeviceKind::Resistor { ohms: PIN_OPEN_OHMS };
                    match link.kind {
                        ChipKind::Programmer => {
                            // Every wire of it is a source against its ground wire. A
                            // mikroProg always supplies the chip; a PICkit only when it is
                            // told to. The other wires do nothing until it works.
                            let supplies = match &part.kind {
                                PartKind::Programmer { tool, power, .. } => *tool == crate::doc::ProgTool::MikroProg || *power,
                                _ => false,
                            };
                            let ground = crate::doc::PROG_GND;
                            for pin in 0..pins.len() {
                                if pin == ground {
                                    continue;
                                }
                                let (volts, ohms) = if pin == 1 && supplies { (5.0, 0.5) } else { (0.0, PIN_FLOAT_OHMS) };
                                let source = DeviceKind::VoltageSource {
                                    wave: kislap_sim::Waveform::Dc(volts),
                                    series_ohms: ohms,
                                };
                                if let Some(device) = add(source, pin, ground) {
                                    link.drivers[pin] = Driver::Source(device);
                                }
                            }
                        }
                        ChipKind::Tiny => {
                            let (supply, ground, reset) = (crate::doc::TINY_VCC, crate::doc::TINY_GND, crate::doc::TINY_RESET);
                            // What it draws while it runs, and the resistor inside it that
                            // holds its reset pin up.
                            add(DeviceKind::Resistor { ohms: 1000.0 }, supply, ground);
                            add(DeviceKind::Resistor { ohms: 50_000.0 }, reset, supply);
                            for pin in 0..pins.len() {
                                if crate::doc::TINY_PINS[pin].is_some() && pin != reset {
                                    if let (Some(up), Some(down)) = (add(open, pin, supply), add(open, pin, ground)) {
                                        link.drivers[pin] = Driver::Pair(up, down);
                                    }
                                }
                            }
                        }
                        ChipKind::Pic(model) => {
                            use kislap_pic::Leg;
                            let legs = model.kind().legs();
                            let first = |wanted: Leg| legs.iter().position(|(leg, _)| *leg == wanted).unwrap_or(0);
                            let (supply, ground) = (first(Leg::Supply), first(Leg::Ground));
                            add(DeviceKind::Resistor { ohms: 1000.0 }, supply, ground);
                            for (pin, (leg, _)) in legs.iter().enumerate() {
                                match leg {
                                    // Its two supply legs are joined inside it, and its two grounds.
                                    Leg::Supply if pin != supply => {
                                        add(DeviceKind::Resistor { ohms: 1.0 }, pin, supply);
                                    }
                                    Leg::Ground if pin != ground => {
                                        add(DeviceKind::Resistor { ohms: 1.0 }, pin, ground);
                                    }
                                    // A leg with nothing on it needs nothing to stand for it.
                                    Leg::Port(..) if link.wired[pin] => {
                                        if let (Some(up), Some(down)) = (add(open, pin, supply), add(open, pin, ground)) {
                                            link.drivers[pin] = Driver::Pair(up, down);
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    chips.push(link);
                    continue;
                }
                PartKind::Esp { ref board, usb, .. } => {
                    use crate::esp::{P3V3, P5V, PEN, PGND};
                    let board = crate::esp::board(board);
                    let ground = board.special(PGND).unwrap_or(0);
                    let (five, three) = (board.special(P5V), board.special(P3V3));
                    let mut link = EspLink {
                        part: part.id,
                        board,
                        drivers: vec![Driver::None; pins.len()],
                        nets: pins.iter().map(|&point| point_net_index[point]).collect(),
                        nodes: nodes.clone(),
                        feed: Feed {
                            plugged: usb,
                            rail: three.map_or(0, |pin| nodes[pin]),
                            ground: nodes[ground],
                            ..Feed::default()
                        },
                    };
                    // A device between some of its pins, each end where that pin is.
                    let mut add = |kind: DeviceKind, ends: &[usize]| -> usize {
                        let at: Vec<usize> = ends.iter().map(|pin| nodes[*pin]).collect();
                        let device = circuit.add(kind, &at);
                        for (end, pin) in ends.iter().enumerate() {
                            point_pins[pins[*pin]].push((device, end));
                        }
                        device
                    };
                    let wired = |pin: usize| attached[pins[pin]] >= 2;
                    let source = |volts: f64, ohms: f64| DeviceKind::VoltageSource {
                        wave: kislap_sim::Waveform::Dc(volts),
                        series_ohms: ohms,
                    };
                    let resistor = |ohms: f64| DeviceKind::Resistor { ohms };
                    // The plug feeds its 5 V pin while the cable is in; its regulator makes
                    // the 3.3 V from that; and the chip takes what it takes from the 3.3 V.
                    if let (Some(five), Some(three)) = (five, three) {
                        if nodes[five] != nodes[ground] {
                            link.feed.plug = Some((add(crate::supply::plug(usb), &[five, ground]), nodes[five]));
                        }
                        let model = crate::supply::regulator(board.regulator, doc.heat.then(|| doc.room())).model;
                        link.feed.regulator = Some((add(DeviceKind::Regulator(model), &[five, three, ground, five]), nodes[five]));
                        let (quiet, _, _) = crate::supply::esp_takes(board.chip);
                        link.feed.own = Some(add(resistor(crate::esplive::FULL / quiet), &[three, ground]));
                        // And the capacitors the board has on each of the two.
                        if nodes[five] != nodes[ground] {
                            link.feed.plug_cap = Some(add(DeviceKind::Capacitor { farads: crate::supply::ESP_PLUG_FARADS }, &[five, ground]));
                        }
                        if nodes[three] != nodes[ground] {
                            link.feed.rail_cap = Some(add(DeviceKind::Capacitor { farads: crate::supply::ESP_RAIL_FARADS }, &[three, ground]));
                        }
                    }
                    for pin in 0..pins.len() {
                        let code = board.gpio.get(pin).copied().unwrap_or(PGND);
                        link.drivers[pin] = match code {
                            // The pins the supply itself is on.
                            PGND if pin == ground => Driver::None,
                            P5V if Some(pin) == five => Driver::None,
                            P3V3 if Some(pin) == three => Driver::None,
                            // Every other pin of that name is the same copper.
                            PGND | P5V | P3V3 => {
                                let first = match code {
                                    P5V => five,
                                    P3V3 => three,
                                    _ => Some(ground),
                                };
                                match first {
                                    Some(first) if nodes[pin] != nodes[first] => Driver::Source(add(source(0.0, 0.01), &[pin, first])),
                                    _ => Driver::None,
                                }
                            }
                            // The chip runs while this pin is up: a resistor holds it at
                            // the 3.3 V, and the button of the board pulls it down.
                            PEN => match three {
                                Some(three) if wired(pin) => Driver::Pair(add(resistor(10_000.0), &[pin, three]), add(resistor(PIN_OPEN_OHMS), &[pin, ground])),
                                _ if nodes[pin] != nodes[ground] => Driver::Source(add(source(crate::esplive::FULL, 10_000.0), &[pin, ground])),
                                _ => Driver::None,
                            },
                            // A pin of the chip listens until its sketch says otherwise. The
                            // board itself holds some of them up through a resistor.
                            gpio => {
                                let pull_up = u8::try_from(gpio).ok().and_then(|gpio| board.pull_up(gpio));
                                let rests = (0.0, PIN_FLOAT_OHMS);
                                match three {
                                    Some(three) if wired(pin) => {
                                        let (up, down) = crate::esplive::pin_pair(rests, pull_up, false);
                                        Driver::Pair(add(resistor(up), &[pin, three]), add(resistor(down), &[pin, ground]))
                                    }
                                    _ if nodes[pin] != nodes[ground] => {
                                        let (volts, ohms) = crate::esplive::on_board(rests, pull_up, false);
                                        Driver::Source(add(source(volts, ohms), &[pin, ground]))
                                    }
                                    _ => Driver::None,
                                }
                            }
                        };
                    }
                    esps.push(link);
                    continue;
                }
                PartKind::Unit { ref number, ref set } => {
                    let def = crate::units::def(number);
                    let built = crate::units::build(def, &nodes, part.burnt, doc.heat.then(|| doc.room()), &mut circuit);
                    for (pin, ends) in built.attached.iter().enumerate() {
                        for &end in ends {
                            point_pins[pins[pin]].push(end);
                        }
                    }
                    units.push(UnitLink {
                        part: part.id,
                        def,
                        nets: pins.iter().map(|&point| point_net_index[point]).collect(),
                        nodes,
                        devices: built.devices,
                        inner: built.inner,
                        attached: built.attached,
                        set: set.clone(),
                        mate: None,
                        host: None,
                        wire_told: false,
                    });
                    continue;
                }
                PartKind::Oled => {
                    // What it draws from its supply: about 15 mA at 5 V.
                    let device = circuit.add(DeviceKind::Resistor { ohms: 330.0 }, &[nodes[1], nodes[0]]);
                    point_pins[pins[1]].push((device, 0));
                    point_pins[pins[0]].push((device, 1));
                    // The two resistors the module has on its board: each wire of the bus
                    // rests at the supply, and whoever speaks pulls it down.
                    for wire in [2, 3] {
                        let pull = circuit.add(DeviceKind::Resistor { ohms: 4700.0 }, &[nodes[1], nodes[wire]]);
                        point_pins[pins[1]].push((pull, 0));
                        point_pins[pins[wire]].push((pull, 1));
                    }
                    displays.push(DisplayLink {
                        part: part.id,
                        nodes: [nodes[0], nodes[1], nodes[2], nodes[3]],
                        nets: [0, 1, 2, 3].map(|pin| point_net_index[pins[pin]]),
                        board: None,
                    });
                    continue;
                }
                _ => {}
            }
            // Where parts drift as they warm, each is as warm as the room until it runs.
            let Some(kind) = part.kind.device_at(part.id, part.burnt, doc.as_bought, doc.heat.then(|| doc.room())) else {
                continue;
            };
            // A capacitor of a real kind has some resistance in series with itself, and lets
            // a little through; a ferrite bead is a resistor to what is fast. Each is more
            // than one thing to the solver, behind the two pins of the part.
            match &part.kind {
                PartKind::Capacitor { farads, make, .. } if !part.burnt && make.series_ohms(*farads) > 0.0 => {
                    let inner = circuit.node();
                    let wire = circuit.add(DeviceKind::Resistor { ohms: make.series_ohms(*farads) }, &[nodes[0], inner]);
                    let device = circuit.add(kind, &[inner, nodes[1]]);
                    part_device.insert(part.id, device);
                    point_pins[pins[0]].push((wire, 0));
                    point_pins[pins[1]].push((device, 1));
                    if let Some(leak) = make.leak_ohms(*farads) {
                        let leak = circuit.add(DeviceKind::Resistor { ohms: leak }, &[nodes[0], nodes[1]]);
                        point_pins[pins[0]].push((leak, 0));
                        point_pins[pins[1]].push((leak, 1));
                    }
                    continue;
                }
                PartKind::Inductor { henries, make: crate::doc::CoilKind::Bead, .. } if !part.burnt => {
                    let ohms = crate::doc::CoilKind::bead_ohms(*henries);
                    let lossy = circuit.add(DeviceKind::Resistor { ohms }, &[nodes[0], nodes[1]]);
                    point_pins[pins[0]].push((lossy, 0));
                    point_pins[pins[1]].push((lossy, 1));
                }
                _ => {}
            }
            let device = circuit.add(kind, &nodes);
            part_device.insert(part.id, device);
            for (pin, &point) in pins.iter().enumerate() {
                point_pins[point].push((device, pin));
            }
        }

        // A spanning tree of every net's wire pieces. In a tree the current in each piece
        // follows from the pin currents alone.
        let mut neighbours: Vec<Vec<(usize, usize)>> = vec![Vec::new(); points.len()];
        for (index, segment) in segments.iter().enumerate() {
            let (a, b) = (index_of[&segment.a], index_of[&segment.b]);
            neighbours[a].push((b, index));
            neighbours[b].push((a, index));
        }
        for &(a, b) in &hops {
            neighbours[a].push((b, HOP));
            neighbours[b].push((a, HOP));
        }
        let mut visited = vec![false; points.len()];
        let mut tree = Vec::new();
        for root in 0..points.len() {
            if visited[root] {
                continue;
            }
            visited[root] = true;
            let mut queue = std::collections::VecDeque::from([root]);
            while let Some(point) = queue.pop_front() {
                for &(other, segment) in &neighbours[point] {
                    if visited[other] {
                        continue;
                    }
                    visited[other] = true;
                    tree.push(TreeEdge {
                        segment,
                        child: other,
                        parent: point,
                        child_is_a: segment != HOP && index_of[&segments[segment].a] == other,
                    });
                    queue.push_back(other);
                }
            }
        }

        let point_net = points
            .iter()
            .zip(&point_net_index)
            .map(|(p, &net)| (*p, net))
            .collect();

        // A speed controller and the brushless motor on its three outputs belong together.
        // What the controller does to the three wires it does many hundred times a second;
        // what the battery and the motor have of that on average is the power of the
        // battery passed on, at as much of its voltage as the throttle asks for. That is a
        // transformer with a ratio the controller sets, from its battery wires to the motor
        // that is reckoned with inside the brushless motor (`units::build`), and behind it
        // the switches of the controller. Both are the controller's.
        for esc in 0..units.len() {
            use crate::units::{Model, BRUSHLESS_INPUT, BRUSHLESS_STAR, ESC_MINUS, ESC_OPEN, ESC_OUT, ESC_PLUS};
            if !matches!(units[esc].def.model, Model::Esc { .. }) || units[esc].devices.is_empty() {
                continue;
            }
            let outs = ESC_OUT.map(|pin| units[esc].nets[pin]);
            // The motor that has the most of its wires on these outputs, each on another.
            let mut best: Option<Mate> = None;
            for (index, link) in units.iter().enumerate() {
                if !matches!(link.def.model, Model::Brushless { .. }) || link.mate.is_some() || link.devices.is_empty() {
                    continue;
                }
                let on: Vec<Option<usize>> = link.nets.iter().map(|net| outs.iter().position(|out| out == net)).collect();
                let mut reached = [false; 3];
                for place in on.iter().flatten() {
                    reached[*place] = true;
                }
                let wires = reached.iter().filter(|reached| **reached).count() as u8;
                if wires < 2 {
                    continue;
                }
                // Three wires in their order, or moved on by one or two, turn it one way;
                // two of them changed over turn it the other.
                let way = match on[..] {
                    [Some(0), Some(1), Some(2)] | [Some(1), Some(2), Some(0)] | [Some(2), Some(0), Some(1)] => 1.0,
                    _ if wires == 3 => -1.0,
                    _ => 1.0,
                };
                if best.is_none_or(|found| wires > found.wires) {
                    best = Some(Mate { unit: index, wires, way });
                }
            }
            let Some(found) = best else {
                continue;
            };
            let motor = found.unit;
            units[esc].mate = Some(found);
            units[motor].mate = Some(Mate { unit: esc, ..found });
            if found.wires < 3 {
                continue;
            }
            let (plus, minus) = (units[esc].nodes[ESC_PLUS], units[esc].nodes[ESC_MINUS]);
            let (star, input) = (units[motor].inner[BRUSHLESS_STAR], units[motor].inner[BRUSHLESS_INPUT]);
            let between = circuit.node();
            let link = circuit.add(DeviceKind::Coupling { ratio: crate::units::ESC_AT_REST }, &[plus, minus, between, star]);
            let gate = circuit.add(
                DeviceKind::Switch {
                    closed: false,
                    on_ohms: units[esc].def.esc().ohms,
                    off_ohms: ESC_OPEN,
                },
                &[between, input],
            );
            units[esc].inner.push(between);
            units[esc].devices.extend([link, gate]);
            let part = doc.parts.iter().position(|part| part.id == units[esc].part);
            for (pin, leg) in [(ESC_PLUS, 0), (ESC_MINUS, 1)] {
                units[esc].attached[pin].push((link, leg));
                if let Some(part) = part {
                    point_pins[part_pins[part][pin]].push((link, leg));
                }
            }
        }

        // A radio is on the four-wire bus of the Arduino that its clock, its data-in and
        // its data-out reach, each on a pin: 13, 11 and 12 are the bus of the chip itself,
        // and on any three a sketch can make the bus pin by pin. Its select wire, and the
        // wire beside it, are then on whichever pins of that board they reach, if they
        // reach any. And the wire beside the bus is told of by a board of the ESP32 family
        // that has it on a pin.
        for unit in &mut units {
            use crate::doc::BOARD_PINS;
            use crate::units::{Model, RADIO_MISO, RADIO_MOSI, RADIO_SCK, RADIO_SELECT, RADIO_WIRE};
            if !matches!(unit.def.model, Model::Radio { .. }) || unit.devices.is_empty() {
                continue;
            }
            unit.host = boards.iter().enumerate().find_map(|(index, board)| {
                // The pin of the board that a wire of the radio is on: where the bus of
                // the chip itself is on it too, that one.
                let pin_on = |net: usize| {
                    let on = |wanted: fn(u8) -> bool| BOARD_PINS.iter().enumerate().find_map(|(place, pin)| pin.filter(|pin| board.nets[place] == net && wanted(*pin)));
                    on(|pin| (11..=13).contains(&pin)).or_else(|| on(|_| true))
                };
                let bus = [pin_on(unit.nets[RADIO_SCK])?, pin_on(unit.nets[RADIO_MOSI])?, pin_on(unit.nets[RADIO_MISO])?];
                Some(Host {
                    board: index,
                    select: pin_on(unit.nets[RADIO_SELECT]),
                    wire: pin_on(unit.nets[RADIO_WIRE]),
                    alone: [RADIO_SELECT, RADIO_WIRE].map(|pin| net_pins[unit.nets[pin]] == 2),
                    bus,
                })
            });
            unit.wire_told = unit.host.is_some_and(|host| host.wire.is_some())
                || esps.iter().any(|esp| esp.nets.iter().zip(esp.board.gpio.iter()).any(|(net, gpio)| *gpio >= 0 && *net == unit.nets[RADIO_WIRE]));
        }

        // A display is on the bus of the board whose A5 and A4 its clock and data reach.
        let mut counts = vec![0usize; boards.len()];
        for display in &mut displays {
            let found = boards.iter().position(|board| {
                board.nets[crate::doc::BOARD_PINS.iter().position(|pin| *pin == Some(19)).unwrap_or(19)] == display.nets[2]
                    && board.nets[crate::doc::BOARD_PINS.iter().position(|pin| *pin == Some(18)).unwrap_or(18)] == display.nets[3]
            });
            if let Some(board) = found {
                display.board = Some((board, counts[board]));
                counts[board] += 1;
            }
        }

        // The clock of a PIC is the crystal that sits between its two clock legs: between
        // the pins of the drawing, which is where the chip belongs even while it is away.
        for chip in &mut chips {
            let ChipKind::Pic(model) = chip.kind else {
                continue;
            };
            let Some(index) = doc.parts.iter().position(|part| part.id == chip.part) else {
                continue;
            };
            let legs = model.kind().legs();
            let net_of = |wanted: kislap_pic::Leg| {
                legs.iter().position(|(leg, _)| *leg == wanted).map(|pin| point_net_index[part_pins[index][pin]])
            };
            let (Some(clock_in), Some(clock_out)) = (net_of(kislap_pic::Leg::ClockIn), net_of(kislap_pic::Leg::ClockOut)) else {
                continue;
            };
            chip.home_crystal = doc.parts.iter().zip(&part_pins).find_map(|(part, pins)| {
                let PartKind::Crystal { hertz } = part.kind else {
                    return None;
                };
                let nets = [point_net_index[pins[0]], point_net_index[pins[1]]];
                (nets == [clock_in, clock_out] || nets == [clock_out, clock_in]).then_some(hertz)
            });
            let away = matches!(doc.parts[index].kind, PartKind::Pic { away: true, .. });
            chip.crystal = chip.home_crystal.filter(|_| !away);
        }

        Self {
            circuit,
            part_device,
            net_node,
            point_net,
            segments,
            issues,
            junctions,
            open_pins,
            boards,
            displays,
            chips,
            units,
            esps,
            room: doc.heat.then(|| doc.room()),
            net_pins,
            point_pins,
            tree,
        }
    }

    /// The solver node of a grid point, if anything is connected there.
    #[cfg(test)]
    pub fn node_at(&self, p: P) -> Option<usize> {
        self.point_net.get(&p).map(|&net| self.net_node[net])
    }

    /// The net of a grid point: its own if it is a connection point, else that of a wire piece
    /// passing through it.
    pub fn net_at(&self, p: P) -> Option<usize> {
        if let Some(&net) = self.point_net.get(&p) {
            return Some(net);
        }
        self.segments
            .iter()
            .find(|segment| {
                crate::doc::Wire {
                    a: segment.a,
                    b: segment.b,
                }
                .touches(p)
            })
            .map(|segment| segment.net)
    }

    /// Current in every wire piece, flowing from its `a` end to its `b` end, given the current
    /// flowing into each device at each of its pins.
    pub fn segment_currents(&self, pin_current: impl Fn(usize, usize) -> f64) -> Vec<f64> {
        // Current that each point feeds into the wires: what comes out of the pins there.
        let mut subtotal: Vec<f64> = self
            .point_pins
            .iter()
            .map(|pins| {
                pins.iter()
                    .map(|&(device, pin)| -pin_current(device, pin))
                    .sum()
            })
            .collect();
        let mut currents = vec![0.0; self.segments.len()];
        // Children come after their parents in `tree`, so walking backwards sums each subtree
        // before it is handed up.
        for edge in self.tree.iter().rev() {
            let flow = subtotal[edge.child];
            subtotal[edge.parent] += flow;
            if edge.segment == HOP {
                continue;
            }
            currents[edge.segment] = if edge.child_is_a { flow } else { -flow };
        }
        currents
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{LedColor, PartKind};
    use kislap_sim::{SimOptions, Simulator};

    /// Battery, resistor and LED in a loop, with a ground on the negative side.
    fn led_loop() -> Doc {
        let mut doc = Doc::default();
        doc.add_part(
            PartKind::Battery {
                volts: 9.0,
                ohms: 1.5,
            },
            P::new(0, 0),
            1,
            false,
        );
        doc.add_part(
            PartKind::Resistor {
                ohms: 470.0,
                watts: 0.25,
                make: Default::default(),
            },
            P::new(4, -2),
            0,
            false,
        );
        doc.add_part(
            PartKind::Led {
                color: LedColor::Red,
            },
            P::new(8, 0),
            1,
            false,
        );
        doc.add_part(PartKind::Ground, P::new(0, 3), 0, false);
        doc.add_wire(P::new(0, -2), P::new(2, -2));
        doc.add_wire(P::new(6, -2), P::new(8, -2));
        doc.add_wire(P::new(8, 2), P::new(8, 3));
        doc.add_wire(P::new(8, 3), P::new(0, 3));
        doc.add_wire(P::new(0, 2), P::new(0, 3));
        doc
    }

    /// The engine is not built for its own tests when this crate is tested, so its usual
    /// options look no matrix through: `checked()` is what asks for that, here and in
    /// every other test of the app that runs a circuit. If it stopped asking, they would
    /// all go on passing, and one thing fewer would be held.
    #[test]
    fn the_options_a_test_asks_for_look_every_matrix_through() {
        assert!(SimOptions::checked().checked);
        assert!(!SimOptions::default().checked);
    }

    #[test]
    fn a_loop_becomes_three_nets_and_carries_one_current() {
        let doc = led_loop();
        let netlist = Netlist::build(&doc);
        assert!(netlist.issues.is_empty(), "{:?}", netlist.issues);
        assert_eq!(netlist.circuit.node_count, 3);
        assert_eq!(netlist.circuit.devices.len(), 3);

        let mut sim = Simulator::new(&netlist.circuit, SimOptions::checked()).unwrap();
        sim.run_until(1e-3, 1000).unwrap();
        let currents = netlist.segment_currents(|device, pin| sim.pin_current(device, pin));
        // About (9 V - 1.9 V) / 471.5 Ω.
        let expected = 0.0151;
        for (segment, current) in netlist.segments.iter().zip(&currents) {
            assert!(
                (current.abs() - expected).abs() < 0.0005,
                "{segment:?} carries {current} A"
            );
        }
        // The wire leaving the battery's positive pin carries current away from it.
        let first = netlist
            .segments
            .iter()
            .position(|segment| segment.a == P::new(0, -2))
            .unwrap();
        assert!(currents[first] > 0.0);
    }

    #[test]
    fn crossing_wires_do_not_connect_but_a_tee_does() {
        let mut doc = Doc::default();
        doc.add_wire(P::new(0, 0), P::new(10, 0));
        doc.add_wire(P::new(5, -5), P::new(5, 5));
        let netlist = Netlist::build(&doc);
        assert_ne!(
            netlist.net_at(P::new(0, 0)),
            netlist.net_at(P::new(5, 5)),
            "crossing wires are separate"
        );

        doc.add_wire(P::new(5, 0), P::new(5, 5));
        let netlist = Netlist::build(&doc);
        assert_eq!(netlist.net_at(P::new(0, 0)), netlist.net_at(P::new(5, 5)));
        assert!(netlist.junctions.contains(&P::new(5, 0)));
    }

    #[test]
    fn missing_ground_and_open_pins_are_reported() {
        let mut doc = led_loop();
        doc.parts.retain(|part| part.kind != PartKind::Ground);
        doc.wires.pop();
        let netlist = Netlist::build(&doc);
        assert!(netlist
            .issues
            .iter()
            .any(|issue| matches!(issue, Issue::NoGround { reference: Some(name) } if name == "BT1")));
        assert!(netlist
            .issues
            .iter()
            .any(|issue| matches!(issue, Issue::OpenPin { part, .. } if part == "BT1")));
    }

    #[test]
    fn current_splits_at_a_junction() {
        // A battery feeding two resistors in parallel.
        let mut doc = Doc::default();
        doc.add_part(
            PartKind::Battery {
                volts: 10.0,
                ohms: 0.0,
            },
            P::new(0, 0),
            1,
            false,
        );
        for (x, ohms) in [(6, 1000.0), (12, 2000.0)] {
            doc.add_part(PartKind::Resistor { ohms, watts: 0.25, make: Default::default() }, P::new(x, 0), 1, false);
        }
        doc.add_part(PartKind::Ground, P::new(0, 2), 0, false);
        doc.add_wire(P::new(0, -2), P::new(12, -2));
        doc.add_wire(P::new(0, 2), P::new(12, 2));
        let netlist = Netlist::build(&doc);
        let mut sim = Simulator::new(&netlist.circuit, SimOptions::checked()).unwrap();
        sim.run_until(1e-3, 1000).unwrap();
        let currents = netlist.segment_currents(|device, pin| sim.pin_current(device, pin));
        let flow = |from: P, to: P| -> f64 {
            netlist
                .segments
                .iter()
                .zip(&currents)
                .find_map(|(segment, &current)| {
                    if segment.a == from && segment.b == to {
                        Some(current)
                    } else if segment.a == to && segment.b == from {
                        Some(-current)
                    } else {
                        None
                    }
                })
                .unwrap()
        };
        // 15 mA leaves the battery, 10 mA turns into the first resistor, 5 mA goes on.
        assert!((flow(P::new(0, -2), P::new(6, -2)) - 0.015).abs() < 1e-6);
        assert!((flow(P::new(6, -2), P::new(12, -2)) - 0.005).abs() < 1e-6);
    }
    /// A source, a resistor and one part in a loop, as `led_loop` has them.
    fn loop_with(source: PartKind, ohms: f64, part: PartKind) -> Doc {
        let mut doc = Doc::default();
        doc.add_part(source, P::new(0, 0), 1, false);
        doc.add_part(PartKind::Resistor { ohms, watts: 0.25, make: Default::default() }, P::new(4, -2), 0, false);
        doc.add_part(part, P::new(8, 0), 1, false);
        doc.add_part(PartKind::Ground, P::new(0, 3), 0, false);
        doc.add_wire(P::new(0, -2), P::new(2, -2));
        doc.add_wire(P::new(6, -2), P::new(8, -2));
        doc.add_wire(P::new(8, 2), P::new(8, 3));
        doc.add_wire(P::new(8, 3), P::new(0, 3));
        doc.add_wire(P::new(0, 2), P::new(0, 3));
        doc
    }

    #[test]
    fn a_capacitor_of_a_real_kind_has_resistance_in_series_and_an_ideal_one_has_none() {
        use crate::doc::CapKind;
        let battery = PartKind::Battery { volts: 10.0, ohms: 1.5 };
        let capacitor = |make| PartKind::Capacitor { farads: 100e-6, polarized: true, volts: 25.0, make };
        // The moment it is switched on an empty capacitor is a short, but for what it has
        // in series: 10 V shared by 10 Ω, the battery's 1.5 Ω and the capacitor's own 1.5 Ω.
        let start = |make| {
            let netlist = Netlist::build(&loop_with(battery.clone(), 10.0, capacitor(make)));
            assert!(netlist.issues.is_empty(), "{:?}", netlist.issues);
            let mut sim = Simulator::new(&netlist.circuit, SimOptions { dt_max: 1e-7, ..SimOptions::checked() }).unwrap();
            sim.run_until(1e-6, 1000).unwrap();
            (sim.node_voltage(netlist.node_at(P::new(8, -2)).unwrap()), netlist.circuit.devices.len())
        };
        let (ideal, parts) = start(CapKind::Plain);
        assert!(ideal < 0.02 && parts == 3, "{ideal} V, {parts} devices");
        let (can, parts) = start(CapKind::Electrolytic);
        assert!((1.0..=1.3).contains(&can), "{can} V across an electrolytic at the start");
        // Its series resistance, itself, and what leaks through it.
        assert_eq!(parts, 5);
        let (tantalum, _) = start(CapKind::Tantalum);
        assert!(tantalum < can && tantalum > ideal, "{tantalum}");
        // The current of the part is the current of the capacitor inside it.
        let netlist = Netlist::build(&loop_with(battery.clone(), 10.0, capacitor(CapKind::Electrolytic)));
        let mut sim = Simulator::new(&netlist.circuit, SimOptions { dt_max: 1e-7, ..SimOptions::checked() }).unwrap();
        sim.run_until(1e-6, 1000).unwrap();
        let currents = netlist.segment_currents(|device, pin| sim.pin_current(device, pin));
        for (segment, current) in netlist.segments.iter().zip(&currents) {
            assert!((current.abs() - 10.0 / 13.0).abs() < 0.02, "{segment:?} carries {current} A");
        }
    }

    #[test]
    fn a_ferrite_bead_lets_dc_by_and_stands_in_the_way_of_what_is_fast() {
        use crate::doc::{CoilKind, WaveShape};
        let bead = PartKind::Inductor { henries: CoilKind::bead_henries(80.0), ohms: 0.15, make: CoilKind::Bead };
        // DC: all but nothing is lost across it.
        let netlist = Netlist::build(&loop_with(PartKind::Battery { volts: 5.0, ohms: 0.0 }, 100.0, bead.clone()));
        let mut sim = Simulator::new(&netlist.circuit, SimOptions::checked()).unwrap();
        sim.run_until(1e-3, 10_000).unwrap();
        let across = sim.node_voltage(netlist.node_at(P::new(8, -2)).unwrap());
        assert!(across.abs() < 0.02, "{across} V across a bead at DC");
        // 100 MHz from a 50 Ω source into the bead: it is 80 Ω of loss beside 80 Ω of coil,
        // so about half of the voltage stays across it.
        let radio = PartKind::FunctionGen {
            shape: WaveShape::Sine,
            amplitude: 1.0,
            offset: 0.0,
            freq: 100e6,
            duty: 0.5,
            ohms: 50.0,
            tone: 1000.0,
            depth: 0.6,
        };
        let netlist = Netlist::build(&loop_with(radio, 0.001, bead));
        let mut sim = Simulator::new(&netlist.circuit, SimOptions { dt_max: 1e-10, ..SimOptions::checked() }).unwrap();
        let node = netlist.node_at(P::new(8, -2)).unwrap();
        let mut peak = 0.0f64;
        while sim.time() < 60e-9 {
            sim.step().unwrap();
            if sim.time() > 30e-9 {
                peak = peak.max(sim.node_voltage(node).abs());
            }
        }
        // |Z| of 80 Ω beside j80 Ω is 56.6 Ω at 45 degrees; against 50 Ω that leaves 0.58 V.
        assert!((0.48..=0.68).contains(&peak), "{peak} V across the bead at 100 MHz");
    }

    #[test]
    fn parts_as_they_are_bought_are_off_within_their_tolerance_and_a_spent_tantalum_is_a_short() {
        use crate::doc::{CapKind, ResKind};
        let battery = PartKind::Battery { volts: 9.0, ohms: 1.5 };
        let mut doc = loop_with(battery, 470.0, PartKind::Resistor { ohms: 1000.0, watts: 0.25, make: ResKind::MetalFilm });
        let ohms_of = |doc: &Doc| -> Vec<f64> {
            Netlist::build(doc)
                .circuit
                .devices
                .iter()
                .filter_map(|device| match device.kind {
                    DeviceKind::Resistor { ohms } => Some(ohms),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(ohms_of(&doc), vec![470.0, 1000.0]);
        doc.as_bought = true;
        let bought = ohms_of(&doc);
        // The carbon film one within 5 %, the metal film one within 1 %, and neither exact.
        assert!((bought[0] / 470.0 - 1.0).abs() <= 0.05 && bought[0] != 470.0, "{bought:?}");
        assert!((bought[1] / 1000.0 - 1.0).abs() <= 0.01 && bought[1] != 1000.0, "{bought:?}");
        assert_eq!(ohms_of(&doc), bought);
        // What is left of a capacitor that was asked too much.
        let spent = |make| PartKind::Capacitor { farads: 10e-6, polarized: true, volts: 16.0, make }.device(1, true, false);
        assert!(matches!(spent(CapKind::Tantalum), Some(DeviceKind::Resistor { ohms }) if ohms < 1.0));
        assert!(matches!(spent(CapKind::Electrolytic), Some(DeviceKind::Resistor { ohms }) if ohms > 1e9));
    }

    #[test]
    fn where_parts_drift_as_they_warm_the_netlist_has_them_as_warm_as_the_room() {
        use crate::doc::ResKind;
        let battery = PartKind::Battery { volts: 9.0, ohms: 1.5 };
        let mut doc = loop_with(battery, 470.0, PartKind::Resistor { ohms: 1000.0, watts: 0.25, make: ResKind::MetalFilm });
        let ohms_of = |doc: &Doc| -> Vec<f64> {
            Netlist::build(doc)
                .circuit
                .devices
                .iter()
                .filter_map(|device| match device.kind {
                    DeviceKind::Resistor { ohms } => Some(ohms),
                    _ => None,
                })
                .collect()
        };
        // A room that is set warm means nothing until parts are said to drift.
        doc.room = 85.0;
        assert_eq!(ohms_of(&doc), vec![470.0, 1000.0]);
        doc.heat = true;
        let warm = ohms_of(&doc);
        // Carbon film: 400 millionths less for every kelvin. Metal film: 50 more.
        assert!((warm[0] - 470.0 * (1.0 - 400e-6 * 60.0)).abs() < 1e-9 && (warm[1] - 1000.0 * (1.0 + 50e-6 * 60.0)).abs() < 1e-9, "{warm:?}");
        // At 25 °C it is what its sheet states, to the last bit; and no room is warmer
        // than the warmest there is.
        doc.room = 25.0;
        assert_eq!(ohms_of(&doc), vec![470.0, 1000.0]);
        doc.room = 1000.0;
        assert_eq!(ohms_of(&doc), warm);
    }

    #[test]
    fn parts_that_lie_about_unwired_do_not_stop_the_circuit() {
        use crate::doc::CapKind;
        // A circuit that runs, and beside it ten capacitors joined to nothing, a
        // supercapacitor among them: each an island of its own.
        let mut doc = led_loop();
        for (place, make) in CapKind::ALL.iter().enumerate() {
            let farads = if *make == CapKind::Supercap { 1.0 } else { 10e-6 };
            doc.add_part(
                PartKind::Capacitor { farads, polarized: false, volts: 16.0, make: *make },
                P::new(20 + 6 * place as i32, 10),
                1,
                false,
            );
        }
        let netlist = Netlist::build(&doc);
        let mut sim = Simulator::new(&netlist.circuit, SimOptions::checked()).unwrap();
        sim.run_until(2e-3, 100_000).expect("the islands do not stop it");
        let currents = netlist.segment_currents(|device, pin| sim.pin_current(device, pin));
        assert!(currents.iter().any(|current| (current.abs() - 0.0151).abs() < 0.0005), "{currents:?}");
    }

    /// The loop of the LED with its first wire taken out: the plus of the battery and the
    /// resistor each have a short wire that ends in a label instead.
    fn led_loop_by_name(first: &str, second: &str) -> Doc {
        let mut doc = led_loop();
        doc.wires.remove(0);
        doc.add_wire(P::new(0, -2), P::new(-3, -2));
        doc.add_part(PartKind::label(first), P::new(-3, -2), 2, false);
        doc.add_wire(P::new(2, -2), P::new(2, -5));
        doc.add_part(PartKind::label(second), P::new(2, -5), 3, false);
        doc
    }

    #[test]
    fn wires_that_carry_one_name_are_one_net_and_the_current_passes_between_them() {
        let doc = led_loop_by_name("SUPPLY", "SUPPLY");
        let netlist = Netlist::build(&doc);
        assert!(netlist.issues.is_empty(), "{:?}", netlist.issues);
        // The same three nets and the same three devices as with the wire: a label is no
        // device, and two labels are no net of their own.
        assert_eq!(netlist.circuit.node_count, 3);
        assert_eq!(netlist.circuit.devices.len(), 3);
        assert_eq!(netlist.net_at(P::new(-3, -2)), netlist.net_at(P::new(2, -5)));

        let mut sim = Simulator::new(&netlist.circuit, SimOptions::checked()).unwrap();
        sim.run_until(1e-3, 1000).unwrap();
        let currents = netlist.segment_currents(|device, pin| sim.pin_current(device, pin));
        // Every piece carries the current of the loop, the two that end in a label too:
        // what leaves the one comes out of the other.
        for (segment, current) in netlist.segments.iter().zip(&currents) {
            assert!((current.abs() - 0.0151).abs() < 0.0005, "{segment:?} carries {current} A");
        }
        let flow = |from: P, to: P| -> f64 {
            netlist
                .segments
                .iter()
                .zip(&currents)
                .find_map(|(segment, &current)| match (segment.a == from && segment.b == to, segment.a == to && segment.b == from) {
                    (true, _) => Some(current),
                    (_, true) => Some(-current),
                    _ => None,
                })
                .expect("a piece of wire between the two")
        };
        assert!(flow(P::new(0, -2), P::new(-3, -2)) > 0.0, "away from the plus of the battery, to its label");
        assert!(flow(P::new(2, -5), P::new(2, -2)) > 0.0, "from the other label, to the resistor");
        // Neither label makes a dot, and neither end is an open one.
        assert!(!netlist.junctions.contains(&P::new(-3, -2)) && !netlist.junctions.contains(&P::new(2, -5)), "{:?}", netlist.junctions);
        assert!(netlist.open_pins.is_empty());
    }

    #[test]
    fn a_label_that_is_alone_is_told_of_and_capital_letters_count() {
        let doc = led_loop_by_name("SUPPLY", "supply");
        let netlist = Netlist::build(&doc);
        assert_ne!(netlist.net_at(P::new(-3, -2)), netlist.net_at(P::new(2, -5)), "two names, two nets");
        for (name, other) in [("SUPPLY", "supply"), ("supply", "SUPPLY")] {
            assert!(
                netlist.issues.iter().any(|issue| matches!(issue, Issue::LoneLabel { name: said, like: Some(like) } if said == name && like == other)),
                "{name}: {:?}",
                netlist.issues
            );
        }
        let said = Issue::LoneLabel { name: "SUPPLY".to_owned(), like: Some("supply".to_owned()) }.text();
        assert!(said.contains("capital letters count"), "{said}");

        // One that is on no wire is told of as that, and marked as an open end.
        let mut doc = led_loop_by_name("SUPPLY", "SUPPLY");
        doc.add_part(PartKind::label("SUPPLY"), P::new(20, 20), 0, false);
        let netlist = Netlist::build(&doc);
        assert_eq!(netlist.issues, vec![Issue::LabelOnNothing { name: "SUPPLY".to_owned() }]);
        assert_eq!(netlist.open_pins, vec![P::new(20, 20)]);
        // It brings nothing to the net: the loop is the three nets it was.
        assert_eq!(netlist.circuit.node_count, 3);
    }

    #[test]
    fn a_label_on_a_pin_is_as_good_as_a_wire_to_it_and_one_in_the_middle_of_a_wire_makes_no_dot() {
        // No wire at all between the plus of the battery and the resistor: a label sits
        // on each of the two pins.
        let mut doc = led_loop();
        doc.wires.remove(0);
        doc.add_part(PartKind::label("A"), P::new(0, -2), 2, false);
        doc.add_part(PartKind::label("A"), P::new(2, -2), 3, false);
        // And a third of another name in the middle of the long wire along the bottom,
        // with its fellow on the minus of the battery: a second way round, which changes
        // nothing.
        doc.add_part(PartKind::label("RETURN"), P::new(4, 3), 1, false);
        doc.add_part(PartKind::label("RETURN"), P::new(0, 2), 2, false);
        let netlist = Netlist::build(&doc);
        assert!(netlist.issues.is_empty(), "{:?}", netlist.issues);
        assert!(netlist.open_pins.is_empty());
        assert!(!netlist.junctions.contains(&P::new(4, 3)), "{:?}", netlist.junctions);
        assert_eq!(netlist.circuit.node_count, 3);
        let mut sim = Simulator::new(&netlist.circuit, SimOptions::checked()).unwrap();
        sim.run_until(1e-3, 1000).unwrap();
        let resistor = netlist.part_device[&doc.parts[1].id];
        assert!((sim.pin_current(resistor, 0).abs() - 0.0151).abs() < 0.0005);
        // The wires that are drawn still carry all of it: labels that name a net twice
        // over do not take the current off the wires.
        let currents = netlist.segment_currents(|device, pin| sim.pin_current(device, pin));
        for (segment, current) in netlist.segments.iter().zip(&currents) {
            assert!((current.abs() - 0.0151).abs() < 0.0005, "{segment:?} carries {current} A");
        }
    }
}
