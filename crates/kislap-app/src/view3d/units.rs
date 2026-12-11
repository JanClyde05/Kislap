//! The bodies of the parts of `units.rs` on the board: each in the case its catalogue line
//! names, built from the same solids as the other parts and to the same scale (one grid
//! step is 2.54 mm), with a trace from where the schematic has each pin to where the real
//! part has its leg.

use super::mesh::{Material, MeshBuilder};
use super::parts::{black_plastic, dark, dip, dip8, gold, lead, lead_metal, marking, pad, readable, stub, to220, to92, COPPER, PAD};
use super::silk;
use crate::units::{Model, Pack, UnitDef};
use glam::{Mat4, Vec3};

/// Lettering on a face that stands upright and looks to the front, its base line at
/// `height` above the board and `front` in front of the middle of the part.
fn face_print(b: &mut MeshBuilder, text: &str, height: f32, front: f32, size: f32, ink: &Material) {
    let outer = b.transform();
    b.set_transform(
        outer
            * Mat4::from_cols(
                Vec3::X.extend(0.0),
                Vec3::Z.extend(0.0),
                (-Vec3::Y).extend(0.0),
                Vec3::new(0.0, height, front).extend(1.0),
            )
            * readable(outer),
    );
    silk::print(b, text, 0.0, 0.006, 0.0, size, ink);
    b.set_transform(outer);
}

/// Lettering that lies on top of a part, read from the front.
fn top_print(b: &mut MeshBuilder, text: &str, top: f32, base: f32, size: f32, ink: &Material) {
    let outer = b.transform();
    b.set_transform(outer * readable(outer));
    silk::print(b, text, 0.0, top + 0.006, base, size, ink);
    b.set_transform(outer);
}

/// The size of lettering that fits `text` into `room`, and is no taller than `most`.
fn fit(text: &str, room: f32, most: f32) -> f32 {
    (room / silk::width(text, 1.0).max(0.1)).min(most)
}

/// A part that stands on three legs in a row: a TO-220 with its tab, a TO-126, or the small
/// TO-92. `pins` are where the schematic has the pins that go to the left, the middle and
/// the right leg.
fn standing(b: &mut MeshBuilder, pack: Pack, pins: [(f32, f32); 3], number: &str) -> (f32, f32) {
    let pitch = if pack == Pack::To92 { 0.5 } else { 1.0 };
    for (index, pin) in pins.iter().enumerate() {
        let x = (index as f32 - 1.0) * pitch;
        // Round a corner where the pin is not in line with its leg.
        if (pin.0 - x).abs() > 0.01 && pin.1.abs() > 0.01 {
            b.ribbon(*pin, (x, pin.1), 0.26, COPPER, &gold());
            stub(b, (x, pin.1), (x, 0.0));
        } else {
            stub(b, *pin, (x, 0.0));
        }
    }
    match pack {
        Pack::To92 => {
            for index in 0..3 {
                let x = (index as f32 - 1.0) * pitch;
                lead(b, &[Vec3::new(x, -0.35, 0.0), Vec3::new(x, 1.15, 0.0)]);
            }
            // A cylinder with its front cut flat.
            let mut outline = vec![(-0.86, 0.42), (0.86, 0.42)];
            for step in 0..=10 {
                let angle = (27.6 - 235.2 * step as f32 / 10.0).to_radians();
                outline.push((0.95 * angle.cos(), -0.02 + 0.95 * angle.sin()));
            }
            b.prism(&outline, 1.12, 3.0, &black_plastic());
            let split = number.len().min(number.len().div_ceil(2));
            for (line, height) in [(&number[..split], 2.42), (&number[split..], 1.86)] {
                face_print(b, line, height - 0.36, 0.42, fit(line, 1.5, 0.34), &marking());
            }
            (3.0, 1.5)
        }
        _ => {
            let (wide, tall) = if pack == Pack::To126 { (1.5, 1.5) } else { (1.97, 1.6) };
            for index in 0..3 {
                let x = (index as f32 - 1.0) * pitch;
                b.cuboid(Vec3::new(x, 0.55, 0.0), Vec3::new(0.16, 0.9, 0.05), &lead_metal());
            }
            // The tab stands at the back, the body in front of it.
            if pack != Pack::To126 {
                let tab = Material::metal([188, 190, 196], 0.32);
                b.cuboid(Vec3::new(0.0, 3.3, -0.42), Vec3::new(wide, 2.3, 0.1), &tab);
                b.cylinder(Vec3::new(0.0, 4.9, -0.31), Vec3::new(0.0, 4.9, -0.53), 0.7, 20, &dark(), true, true);
            }
            b.cuboid(Vec3::new(0.0, 1.0 + tall, 0.2), Vec3::new(wide, tall, 0.56), &black_plastic());
            face_print(b, number, 2.3, 0.76, fit(number, 3.3, 0.46), &marking());
            (if pack == Pack::To126 { 4.1 } else { 5.6 }, 2.4)
        }
    }
}

/// A part that is soldered flat: a small black block with feet on pads. `feet` are where
/// each foot stands, in the order of `pins`.
fn flat(b: &mut MeshBuilder, half: (f32, f32, f32), pins: &[(f32, f32)], feet: &[(f32, f32)], number: &str) -> (f32, f32) {
    for (pin, foot) in pins.iter().zip(feet) {
        if (pin.0 - foot.0).abs() > 0.01 && (pin.1 - foot.1).abs() > 0.01 {
            b.ribbon(*pin, (pin.0, foot.1), 0.24, COPPER, &gold());
            b.ribbon((pin.0, foot.1), *foot, 0.24, COPPER, &gold());
        } else {
            b.ribbon(*pin, *foot, 0.24, COPPER, &gold());
        }
        b.cuboid(Vec3::new(foot.0, PAD, foot.1), Vec3::new(0.2, 0.002, 0.2), &gold());
        b.cuboid(Vec3::new(foot.0, 0.1, foot.1), Vec3::new(0.13, 0.06, 0.13), &lead_metal());
    }
    b.cuboid(Vec3::new(0.0, 0.06 + half.1, 0.0), Vec3::new(half.0, half.1, half.2), &black_plastic());
    let top = 0.06 + 2.0 * half.1;
    let size = fit(number, 1.7 * half.0, 0.4 * half.2.max(0.5));
    top_print(b, number, top, 0.5 * size, size, &marking());
    (top, half.0.max(half.2) + 0.5)
}

/// A chip in two rows of legs whose schematic symbol has its pins elsewhere: the chip stands
/// in the middle, and from each pin of the symbol, in the order of the legs, a trace runs to
/// its leg on the other side of the board, where traces may cross under each other as they
/// do on a real board of two layers.
fn dip_wired(b: &mut MeshBuilder, pins: &[(f32, f32)], number: &str) -> f32 {
    let per_side = pins.len() / 2;
    let half_long = 0.5 * per_side as f32 + 0.3;
    let first = -0.5 * (per_side as f32 - 1.0);
    let under = Material::new([18, 60, 108], 0.42);
    let metal = lead_metal();
    for (index, pin) in pins.iter().enumerate() {
        // Down the left from the notch, and back up the right.
        let (x, z) = if index < per_side {
            (-1.5, first + index as f32)
        } else {
            (1.5, first + (pins.len() - 1 - index) as f32)
        };
        pad(b, pin.0, pin.1, 0.36);
        let corner = if pin.1.abs() > half_long + 0.4 { (pin.0, z) } else { (x, pin.1) };
        b.ribbon(*pin, corner, 0.22, 0.5 * COPPER, &under);
        b.ribbon(corner, (x, z), 0.22, 0.5 * COPPER, &under);
        pad(b, x, z, 0.32);
        let side = x.signum();
        b.cuboid(Vec3::new(x, 0.3, z), Vec3::new(0.05, 0.62, 0.11), &metal);
        b.cuboid(Vec3::new(x - 0.14 * side, 0.92, z), Vec3::new(0.19, 0.05, 0.2), &metal);
    }
    b.cuboid(Vec3::new(0.0, 0.98, 0.0), Vec3::new(1.25, 0.66, half_long), &black_plastic());
    // The notch at the end where leg 1 is, and the dot beside it.
    let mark = Material::new([70, 72, 78], 0.6);
    b.disc(Vec3::new(0.0, 1.642, -half_long), Vec3::Y, 0.36, 16, &mark);
    b.disc(Vec3::new(-0.82, 1.642, -half_long + 0.43), Vec3::Y, 0.15, 12, &mark);
    // Its number runs along the case, read with leg 1 at the lower left.
    let outer = b.transform();
    b.set_transform(
        outer
            * Mat4::from_cols(
                Vec3::Z.extend(0.0),
                Vec3::Y.extend(0.0),
                (-Vec3::X).extend(0.0),
                Vec3::new(-0.22, 1.642, 0.1).extend(1.0),
            )
            * readable(outer),
    );
    silk::print(b, number, 0.0, 0.004, 0.0, fit(number, 1.7 * half_long, 0.5), &marking());
    b.set_transform(outer);
    1.64
}

/// A sensor on its small board: the board on a row of pins, a trace from where the
/// schematic has each pin to the pin of the board, the chip, and the name of each pin.
/// `across` and `along` are half the board; the pins stand in a row along its front edge,
/// and, of a board with pads on two edges, the last `behind` of them along its back.
fn breakout(b: &mut MeshBuilder, pins: &[(f32, f32)], names: &[&str], half: (f32, f32), behind: usize, chip: &str, colour: [u8; 3]) -> (f32, Vec3) {
    let deck = 0.92;
    let top = deck + 0.12;
    let metal = gold();
    let under = Material::new([18, 60, 108], 0.42);
    let front = pins.len() - behind;
    let place = |index: usize| -> (f32, f32) {
        if index < front {
            (-0.5 * (front as f32 - 1.0) + index as f32, half.1 - 0.5)
        } else {
            (0.5 * (behind as f32 - 1.0) - (index - front) as f32, -half.1 + 0.5)
        }
    };
    for (index, pin) in pins.iter().enumerate() {
        let (x, z) = place(index);
        pad(b, pin.0, pin.1, 0.36);
        // Out to the side of the board first, then along to its pin: no trace under another.
        let corner = if pin.0.abs() > half.0 { (pin.0, z) } else { (x, pin.1) };
        b.ribbon(*pin, corner, 0.2, 0.5 * COPPER, &under);
        b.ribbon(corner, (x, z), 0.2, 0.5 * COPPER, &under);
        pad(b, x, z, 0.3);
        b.cuboid(Vec3::new(x, 0.45, z), Vec3::new(0.1, 0.72, 0.1), &metal);
        b.ring(Vec3::new(x, top + 0.004, z), Vec3::Y, 0.13, 0.3, 12, &metal);
    }
    for (count, z) in [(front, half.1 - 0.5), (behind, -half.1 + 0.5)] {
        if count > 0 {
            b.cuboid(Vec3::new(0.0, 0.5, z), Vec3::new(0.5 * count as f32, 0.42, 0.4), &black_plastic());
        }
    }
    let board = Material::new(colour, 0.36);
    b.prism(&super::parts::rounded_outline(-half.0, -half.1, half.0, half.1, 0.25), deck, top, &board);
    // The chip, with its dot, and the regulator and capacitors beside it.
    b.cuboid(Vec3::new(0.0, top + 0.1, -0.25), Vec3::new(0.82, 0.1, 0.82), &black_plastic());
    b.disc(Vec3::new(-0.55, top + 0.202, -0.8), Vec3::Y, 0.09, 10, &Material::new([70, 72, 78], 0.6));
    b.cuboid(Vec3::new(-half.0 + 0.75, top + 0.09, -half.1 + 0.9), Vec3::new(0.42, 0.09, 0.26), &black_plastic());
    b.cuboid(Vec3::new(half.0 - 0.7, top + 0.07, -half.1 + 0.9), Vec3::new(0.2, 0.07, 0.34), &Material::new([176, 150, 110], 0.5));
    let outer = b.transform();
    b.set_transform(outer * Mat4::from_translation(Vec3::new(0.0, top + 0.204, -0.25)) * readable(outer));
    silk::print(b, chip, 0.0, 0.0, 0.14, 0.26, &marking());
    b.set_transform(outer);
    let ink = Material::new([226, 230, 236], 0.6);
    b.set_transform(outer * Mat4::from_translation(Vec3::new(0.0, top + 0.004, 0.0)) * readable(outer));
    let turned = if outer.determinant() < 0.0 { -1.0 } else { 1.0 };
    for (index, name) in names.iter().enumerate() {
        let (x, z) = place(index);
        let inward = if index < front { -0.62 } else { 0.75 };
        silk::print(b, name, x * turned, 0.0, z + inward, 0.2, &ink);
    }
    b.set_transform(outer);
    // Where its small light is, that says it has power.
    (top + 0.6, Vec3::new(half.0 - 0.55, top + 0.3, 0.2))
}

/// Builds the body of a unit; returns the height of its top and the radius of a ball around
/// it, and where its light comes from if it gives any.
pub(super) fn body(b: &mut MeshBuilder, def: &UnitDef) -> (f32, f32, Option<(Vec3, [f32; 3])>) {
    let pins: Vec<(f32, f32)> = def.pins().iter().map(|pin| (pin.x as f32, pin.y as f32)).collect();
    let none = |(top, radius): (f32, f32)| (top, radius, None);
    match def.model {
        Model::Regulator { enable, .. } => match def.pack {
            Pack::To220 | Pack::To126 | Pack::To92 => none(standing(b, def.pack, [pins[0], pins[2], pins[1]], def.number)),
            Pack::Sot223 => {
                // Three feet at the front, and the wide tab at the back, which is its output too.
                b.cuboid(Vec3::new(0.0, 0.1, -0.95), Vec3::new(0.6, 0.06, 0.25), &lead_metal());
                none(flat(b, (1.28, 0.3, 0.7), &[pins[0], pins[2], pins[1]], &[(-0.9, 1.0), (0.0, 1.0), (0.9, 1.0)], def.number))
            }
            _ => {
                // Five feet at the most: three on one side, two on the other.
                let mut feet = vec![(-0.37, 0.62), (0.37, -0.62), (0.0, 0.62)];
                if enable {
                    feet.push((0.37, 0.62));
                }
                none(flat(b, (0.6, 0.2, 0.34), &pins, &feet, def.number))
            }
        },
        Model::Timer { .. } => none((dip_wired(b, &pins, def.number), 2.4)),
        Model::Comparator { .. } => none((dip8(b, def.number), 2.6)),
        Model::Bridge { .. } => match def.pack {
            Pack::Round => {
                for (pin, hole) in pins.iter().zip([(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)]) {
                    stub(b, *pin, hole);
                    lead(b, &[Vec3::new(hole.0, -0.35, hole.1), Vec3::new(hole.0, 0.5, hole.1)]);
                }
                b.cylinder(Vec3::new(0.0, 0.45, 0.0), Vec3::new(0.0, 2.6, 0.0), 1.8, 32, &black_plastic(), true, true);
                // What is moulded into its top: plus, minus, and the name.
                top_print(b, "+", 2.6, -0.85, 0.5, &marking());
                top_print(b, "-", 2.6, 1.45, 0.5, &marking());
                let size = fit(def.number, 2.6, 0.42);
                top_print(b, def.number, 2.6, 0.5 * size, size, &marking());
                none((2.6, 2.3))
            }
            Pack::Flat | Pack::Square => {
                // Four legs in a row: plus, the two alternating ones, minus.
                let order = [2, 0, 1, 3];
                for (place, pin) in order.iter().enumerate() {
                    let x = -1.5 + place as f32;
                    let from = pins[*pin];
                    if from.1.abs() > 0.01 {
                        b.ribbon(from, (x, from.1), 0.26, COPPER, &gold());
                        stub(b, (x, from.1), (x, 0.0));
                    } else {
                        stub(b, from, (x, 0.0));
                    }
                    b.cuboid(Vec3::new(x, 0.5, 0.0), Vec3::new(0.13, 0.85, 0.05), &lead_metal());
                }
                let square = def.pack == Pack::Square;
                let (half_x, half_y, half_z) = if square { (2.3, 1.9, 1.0) } else { (2.6, 1.7, 0.45) };
                b.cuboid(Vec3::new(0.0, 1.2 + half_y, 0.0), Vec3::new(half_x, half_y, half_z), &if square { Material::metal([96, 98, 104], 0.4) } else { black_plastic() });
                if square {
                    b.cylinder(Vec3::new(0.0, 1.2 + half_y, -half_z - 0.01), Vec3::new(0.0, 1.2 + half_y, half_z + 0.01), 0.5, 20, &dark(), true, true);
                }
                face_print(b, def.number, 1.55 + half_y * 1.1, half_z + 0.004, fit(def.number, 1.7 * half_x, 0.5), &marking());
                face_print(b, "+", 1.5, half_z + 0.004, 0.42, &marking());
                none((1.2 + 2.0 * half_y, 3.0))
            }
            _ => {
                let feet = [(-0.9, 0.0), (0.9, 0.0), (0.0, -0.75), (0.0, 0.75)];
                none(flat(b, (0.75, 0.35, 0.6), &pins, &feet, def.number))
            }
        },
        Model::Relay { .. } => {
            for pin in &pins {
                pad(b, pin.0, pin.1, 0.36);
                lead(b, &[Vec3::new(pin.0, -0.35, pin.1), Vec3::new(pin.0, 0.3, pin.1)]);
            }
            // The blue block, with what it is printed on its top.
            let blue = Material::new([28, 92, 186], 0.38);
            b.cuboid(Vec3::new(0.0, 0.12, 0.0), Vec3::new(3.7, 0.1, 3.4), &black_plastic());
            b.cuboid(Vec3::new(0.0, 3.1, 0.0), Vec3::new(3.7, 2.9, 3.4), &blue);
            let ink = Material::new([236, 240, 248], 0.7);
            let size = fit(def.number, 6.4, 0.62);
            top_print(b, def.number, 6.0, 0.2, size, &ink);
            top_print(b, "10A 250VAC", 6.0, 1.6, 0.46, &ink);
            none((6.0, 4.6))
        }
        Model::Transformer { .. } => {
            for pin in &pins {
                pad(b, pin.0, pin.1, 0.36);
                let toward = if pin.0 < 0.0 { -1.0 } else { 1.0 };
                lead(b, &[Vec3::new(pin.0, -0.35, pin.1), Vec3::new(pin.0, 0.7, pin.1), Vec3::new(1.9 * toward, 1.2, 0.8 * pin.1.signum())]);
            }
            // The iron: a stack of sheets, with the frame that holds it down.
            let iron = Material::metal([92, 94, 102], 0.5);
            b.cuboid(Vec3::new(0.0, 2.5, 0.0), Vec3::new(1.5, 2.2, 2.9), &iron);
            b.cuboid(Vec3::new(0.0, 0.2, 0.0), Vec3::new(1.7, 0.1, 3.4), &Material::metal([170, 172, 178], 0.4));
            // The windings on their bobbin, under yellow tape, coming out of the iron to
            // both sides.
            let tape = Material::new([214, 172, 44], 0.55);
            b.cuboid(Vec3::new(0.0, 2.5, 0.0), Vec3::new(2.6, 1.55, 1.75), &tape);
            b.cuboid(Vec3::new(0.0, 2.5, 0.0), Vec3::new(2.75, 1.7, 0.12), &Material::new([36, 36, 40], 0.6));
            top_print(b, "220V", 4.06, 0.3, 0.44, &Material::new([40, 40, 44], 0.7));
            none((4.7, 3.8))
        }
        Model::Jfet { n_channel, .. } => none((to92(b, !n_channel, def.number), 1.5)),
        // Its legs are where a transistor's are: collector and emitter change places for a PNP.
        Model::Darlington { npn, .. } => match def.pack {
            Pack::To92 => none((to92(b, !npn, def.number), 1.5)),
            _ => none((to220(b, !npn, def.number), 2.4)),
        },
        Model::Scr { .. } | Model::Triac { .. } => none(standing(b, def.pack, [pins[0], pins[2], pins[1]], def.number)),
        Model::Diac { .. } => {
            // A bead of blue glass on two wires.
            for side in [-1.0f32, 1.0] {
                lead(b, &[Vec3::new(2.0 * side, -0.35, 0.0), Vec3::new(2.0 * side, 0.5, 0.0), Vec3::new(0.55 * side, 0.5, 0.0)]);
            }
            let glass = Material::new([64, 120, 196], 0.18);
            let profile = [(0.0, 0.14), (0.1, 0.34), (1.1, 0.34), (1.2, 0.14)];
            b.lathe(Vec3::new(-0.6, 0.5, 0.0), Vec3::X, &profile, 16, true, &|_, _| glass);
            none((0.85, 1.6))
        }
        Model::Opto { .. } => {
            let top = dip(b, def.pins(), def.number);
            none((top, 2.2))
        }
        Model::Lamp { .. } => {
            for side in [-1.0f32, 1.0] {
                stub(b, (2.0 * side, 0.0), (0.7 * side, 0.0));
                lead(b, &[Vec3::new(0.7 * side, -0.35, 0.0), Vec3::new(0.7 * side, 0.4, 0.0)]);
            }
            // Its holder, the screw base, and the glass with the filament in it.
            b.cylinder(Vec3::new(0.0, 0.05, 0.0), Vec3::new(0.0, 1.0, 0.0), 1.05, 24, &black_plastic(), true, true);
            b.cylinder(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 1.75, 0.0), 0.68, 20, &Material::metal([198, 164, 92], 0.35), true, true);
            let warm = [1.0, 0.72, 0.36];
            b.sphere(Vec3::new(0.0, 2.55, 0.0), 0.2, 10, &Material::linear(warm, 0.3).emissive(12.0));
            b.sphere(Vec3::new(0.0, 2.6, 0.0), 1.0, 20, &Material::linear([0.9, 0.9, 0.86], 0.08).alpha(0.3).emissive(1.4));
            (3.6, 1.6, Some((Vec3::new(0.0, 2.6, 0.0), warm)))
        }
        Model::Cell { cells, .. } => {
            // A tenth of an inch is one step of the board.
            let steps = |millimetres: f32| millimetres / 2.54;
            let steel = Material::metal([206, 209, 215], 0.3);
            for side in [-1.0f32, 1.0] {
                stub(b, (2.0 * side, 0.0), (0.6 * side, 0.0));
            }
            match def.pack {
                Pack::Block9 => {
                    // 26.5 mm wide, 17.5 mm deep and 48.5 mm tall with its snaps, on end.
                    let (wide, deep, tall) = (0.5 * steps(26.5), 0.5 * steps(17.5), steps(46.0));
                    b.cuboid(Vec3::new(0.0, 0.1 + 0.5 * tall, 0.0), Vec3::new(wide, 0.5 * tall, deep), &black_plastic());
                    b.cuboid(Vec3::new(0.0, 0.1 + 0.3 * tall, 0.0), Vec3::new(wide + 0.02, 0.16 * tall, deep + 0.02), &Material::metal([196, 150, 60], 0.4));
                    // The small snap is its plus, the wide one its minus.
                    for (side, across) in [(-1.0f32, 2.9f32), (1.0, 3.9)] {
                        let at = steps(6.35) * side;
                        b.cylinder(Vec3::new(at, 0.1 + tall, 0.0), Vec3::new(at, 0.1 + tall + steps(2.5), 0.0), steps(across), 16, &steel, true, true);
                    }
                    none((0.1 + tall + steps(2.5), wide + 0.4))
                }
                Pack::Coin => {
                    // 20 mm across and 3.2 mm high, flat in a holder of plastic.
                    b.cylinder(Vec3::new(0.0, 0.1, 0.0), Vec3::new(0.0, 0.35, 0.0), steps(11.0), 28, &black_plastic(), true, true);
                    b.cylinder(Vec3::new(0.0, 0.35, 0.0), Vec3::new(0.0, 0.35 + steps(3.2), 0.0), steps(10.0), 32, &steel, true, true);
                    none((0.35 + steps(3.2), steps(11.0)))
                }
                Pack::Holder => {
                    // Round cells on end in a holder of black plastic: two by two, or two.
                    let (across, tall) = def.cell_size();
                    let (radius, pitch) = (0.5 * steps(across), steps(across + 1.5));
                    let rows = if cells > 2 { 2 } else { 1 };
                    let (half_wide, half_deep) = (pitch, 0.5 * pitch * rows as f32);
                    b.cuboid(Vec3::new(0.0, 0.25, 0.0), Vec3::new(half_wide + 0.15, 0.25, half_deep + 0.15), &black_plastic());
                    for row in 0..rows {
                        for column in 0..2 {
                            let x = (column as f32 - 0.5) * pitch;
                            let z = (row as f32 - 0.5 * (rows - 1) as f32) * pitch;
                            b.cylinder(Vec3::new(x, 0.5, z), Vec3::new(x, 0.5 + steps(tall), z), radius, 20, &Material::new([52, 96, 168], 0.4), true, true);
                            b.cylinder(Vec3::new(x, 0.5 + steps(tall), z), Vec3::new(x, 0.5 + steps(tall + 1.0), z), 0.35 * radius, 12, &steel, true, true);
                        }
                    }
                    none((0.5 + steps(tall + 1.0), half_wide.max(half_deep) + 0.5))
                }
                _ => {
                    // A round cell on end, its button up.
                    let (across, tall) = def.cell_size();
                    let radius = 0.5 * steps(across);
                    b.cylinder(Vec3::new(0.0, 0.1, 0.0), Vec3::new(0.0, 0.1 + steps(tall - 1.0), 0.0), radius, 24, &Material::new([52, 96, 168], 0.4), true, true);
                    b.cylinder(Vec3::new(0.0, 0.1 + steps(tall - 1.0), 0.0), Vec3::new(0.0, 0.1 + steps(tall), 0.0), 0.35 * radius, 12, &steel, true, true);
                    none((0.1 + steps(tall), radius + 0.3))
                }
            }
        }
        Model::Microphone { .. } => {
            for side in [-1.0f32, 1.0] {
                stub(b, (2.0 * side, 0.0), (0.5 * side, 0.0));
                lead(b, &[Vec3::new(0.5 * side, -0.35, 0.0), Vec3::new(0.5 * side, 0.3, 0.0)]);
            }
            // A can of aluminium, 9.7 mm across and 4.5 mm high, with black felt over
            // the opening the sound comes in by.
            b.cylinder(Vec3::new(0.0, 0.25, 0.0), Vec3::new(0.0, 2.0, 0.0), 1.9, 28, &Material::metal([196, 199, 204], 0.3), true, true);
            b.cylinder(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, 2.05, 0.0), 1.55, 24, &black_plastic(), true, true);
            none((2.1, 2.0))
        }
        Model::Fuse { .. } => {
            let metal = Material::metal([206, 209, 215], 0.3);
            for side in [-1.0f32, 1.0] {
                stub(b, (2.0 * side, 0.0), (1.45 * side, 0.0));
                // A clip that holds its cap.
                b.cuboid(Vec3::new(1.45 * side, 0.45, 0.0), Vec3::new(0.3, 0.45, 0.5), &metal);
                b.cylinder(Vec3::new(1.75 * side, 0.85, 0.0), Vec3::new(1.05 * side, 0.85, 0.0), 0.46, 16, &metal, true, true);
            }
            let glass = Material::linear([0.86, 0.9, 0.92], 0.06).alpha(0.28);
            b.cylinder(Vec3::new(-1.05, 0.85, 0.0), Vec3::new(1.05, 0.85, 0.0), 0.4, 18, &glass, false, false);
            b.cylinder(Vec3::new(-1.05, 0.85, 0.0), Vec3::new(1.05, 0.85, 0.0), 0.035, 6, &Material::metal([190, 190, 196], 0.4), false, false);
            none((1.35, 2.0))
        }
        Model::Motion { small } => {
            let names: Vec<&str> = def.pins().iter().map(|pin| if small { &pin.name[..1] } else { pin.name }).collect();
            // 20 by 16 mm, and the small one 15 by 12 mm with pads on two of its edges.
            let (half, behind) = if small { ((2.9, 2.3), 2) } else { ((4.0, 3.1), 0) };
            let (top, lamp) = breakout(b, &pins, &names, half, behind, "MPU", [22, 62, 150]);
            b.cuboid(lamp - Vec3::new(0.0, 0.24, 0.0), Vec3::new(0.14, 0.05, 0.1), &Material::new([30, 70, 44], 0.4));
            (top, half.0 + 0.6, Some((lamp, [0.2, 1.0, 0.45])))
        }
        Model::Motor { .. } => {
            let steel = Material::metal([186, 190, 198], 0.32);
            let brass = Material::metal([200, 166, 92], 0.36);
            let white = Material::new([232, 234, 236], 0.55);
            // Two wires from the pads to the tabs at its back.
            let wires = |b: &mut MeshBuilder, back: f32, height: f32, apart: f32| {
                for (side, colour) in [(-1.0f32, [200, 52, 44]), (1.0, [34, 36, 40])] {
                    stub(b, (2.0 * side, 0.0), (1.45 * side, 0.0));
                    b.tube(
                        &[
                            Vec3::new(1.45 * side, 0.06, 0.0),
                            Vec3::new(1.45 * side, 0.3, -0.3),
                            Vec3::new(1.0 * side, 0.3, back - 0.25),
                            Vec3::new(apart * side, height, back - 0.12),
                        ],
                        0.07,
                        &Material::new(colour, 0.6),
                    );
                }
            };
            match def.pack {
                Pack::Gearbox => {
                    // The yellow box of gears lies along the board, the motor at its back,
                    // and the shaft for a wheel goes through it from side to side.
                    let yellow = Material::new([236, 190, 40], 0.5);
                    b.cuboid(Vec3::new(0.0, 0.72, 0.15), Vec3::new(0.62, 0.62, 1.15), &yellow);
                    b.cylinder(Vec3::new(0.0, 0.72, 1.3), Vec3::new(0.0, 0.72, 1.5), 0.6, 20, &yellow, false, true);
                    b.cylinder(Vec3::new(0.0, 0.72, -1.9), Vec3::new(0.0, 0.72, -1.0), 0.52, 20, &steel, true, true);
                    b.cylinder(Vec3::new(0.0, 0.72, -2.05), Vec3::new(0.0, 0.72, -1.9), 0.44, 16, &white, true, false);
                    b.cylinder(Vec3::new(-0.95, 0.72, 0.75), Vec3::new(0.95, 0.72, 0.75), 0.13, 12, &white, true, true);
                    wires(b, -1.9, 0.72, 0.3);
                    none((1.5, 2.3))
                }
                Pack::MicroGear => {
                    // A small can, plates of brass with the gears between them, and a shaft
                    // with a flat on it.
                    b.cuboid(Vec3::new(0.0, 0.1, -0.2), Vec3::new(0.5, 0.1, 0.9), &black_plastic());
                    b.cylinder(Vec3::new(0.0, 0.62, -1.0), Vec3::new(0.0, 0.62, 0.15), 0.44, 18, &steel, true, true);
                    b.cylinder(Vec3::new(0.0, 0.62, -1.12), Vec3::new(0.0, 0.62, -1.0), 0.36, 14, &white, true, false);
                    b.cuboid(Vec3::new(0.0, 0.62, 0.45), Vec3::new(0.44, 0.38, 0.3), &brass);
                    b.cylinder(Vec3::new(0.0, 0.62, 0.75), Vec3::new(0.0, 0.62, 1.2), 0.1, 10, &steel, false, true);
                    wires(b, -1.0, 0.62, 0.22);
                    none((1.2, 1.9))
                }
                _ => {
                    // A can of steel in a clip, a cap of plastic at its back, and its shaft.
                    b.cuboid(Vec3::new(0.0, 0.1, -0.1), Vec3::new(0.62, 0.1, 0.9), &black_plastic());
                    b.cylinder(Vec3::new(0.0, 0.8, -0.95), Vec3::new(0.0, 0.8, 0.7), 0.68, 24, &steel, true, true);
                    b.cylinder(Vec3::new(0.0, 0.8, -1.15), Vec3::new(0.0, 0.8, -0.95), 0.6, 20, &white, true, false);
                    b.cylinder(Vec3::new(0.0, 0.8, 0.7), Vec3::new(0.0, 0.8, 0.86), 0.24, 14, &steel, false, true);
                    b.cylinder(Vec3::new(0.0, 0.8, 0.86), Vec3::new(0.0, 0.8, 1.3), 0.07, 8, &steel, false, true);
                    wires(b, -0.95, 0.8, 0.34);
                    none((1.6, 1.9))
                }
            }
        }
        Model::Driver { chip } => {
            use crate::units::Bridges;
            let at = chip.pins();
            let names: Vec<&str> = def.pins().iter().map(|pin| pin.name).collect();
            if chip == Bridges::L293D {
                // Its sixteen legs in the order they are numbered. Four of them are its
                // ground, and carry its heat into the board.
                let (logic, ground) = (at.logic.unwrap_or(at.motors), at.ground);
                let legs = [0, 1, at.out[0], ground, ground, at.out[1], 2, at.motors, 5, 3, at.out[2], ground, ground, at.out[3], 4, logic];
                let places: Vec<(f32, f32)> = legs.iter().map(|&leg| pins[leg]).collect();
                return none((dip_wired(b, &places, def.number), 4.6));
            }
            // What a board tells it stands in a row along the front; the motors and the
            // supplies along the back.
            let front = at.out[0];
            let behind = pins.len() - front;
            let wide = 0.5 * front.max(behind) as f32 + 0.6;
            let (half, colour, mark) = match chip {
                Bridges::L298N => ((wide.max(4.6), 4.4), [150, 28, 30], "L298N"),
                Bridges::Tb6612 => ((wide, 2.6), [22, 62, 150], "TB6612"),
                Bridges::Drv8833 => ((wide, 2.4), [84, 40, 128], "8833"),
                _ => ((wide, 2.4), [150, 28, 30], "1508"),
            };
            let (top, lamp) = breakout(b, &pins, &names, half, behind, mark, colour);
            if chip == Bridges::L298N {
                // The chip stands upright against a heat sink of black fins, which is most
                // of what one sees of this board; in front of it, its regulator.
                let fin = Material::new([26, 27, 31], 0.5);
                b.cuboid(Vec3::new(0.0, top + 1.5, -1.3), Vec3::new(2.4, 1.5, 0.16), &fin);
                for step in 0..7 {
                    let x = -2.1 + 0.7 * step as f32;
                    b.cuboid(Vec3::new(x, top + 1.5, -1.95), Vec3::new(0.1, 1.5, 0.55), &fin);
                }
                b.cuboid(Vec3::new(0.0, top + 0.9, -1.0), Vec3::new(1.9, 0.9, 0.2), &black_plastic());
                b.cuboid(Vec3::new(2.9, top + 0.35, 0.4), Vec3::new(0.5, 0.35, 0.45), &black_plastic());
                return (top + 3.0, half.0 + 0.8, Some((lamp, [0.2, 1.0, 0.45])));
            }
            (top, half.0 + 0.6, Some((lamp, [0.2, 1.0, 0.45])))
        }
        Model::Servo { .. } => {
            // Its case stands on the board with its two ears, the tower for its shaft at
            // one end, and its three wires going to their pads: orange, red and brown.
            // (Smaller than life, as the motors are: at its true size it would stand on
            // its own pads and on its neighbours.)
            let big = def.pack == Pack::Standard;
            let (half, tall, colour) = if big { ((1.1, 2.2), 4.4, [30, 31, 36]) } else { ((0.9, 1.7), 3.4, [38, 96, 196]) };
            let case = Material::new(colour, 0.45);
            b.cuboid(Vec3::new(0.6, 0.5 * tall, 0.0), Vec3::new(half.1, 0.5 * tall, half.0), &case);
            b.cuboid(Vec3::new(0.6, 0.72 * tall, 0.0), Vec3::new(half.1 + 0.6, 0.09, half.0), &case);
            let shaft = servo_shaft(def);
            b.cylinder(Vec3::new(shaft.x, tall, shaft.z), Vec3::new(shaft.x, shaft.y - 0.06, shaft.z), 0.75 * half.0, 18, &case, false, true);
            b.cylinder(Vec3::new(shaft.x, shaft.y - 0.08, shaft.z), shaft, 0.2, 10, &Material::new([226, 228, 232], 0.5), false, true);
            for (pin, wire) in pins.iter().zip([[226, 132, 30], [200, 52, 44], [96, 58, 34]]) {
                pad(b, pin.0, pin.1, 0.34);
                b.tube(
                    &[
                        Vec3::new(pin.0, 0.06, pin.1),
                        Vec3::new(pin.0 + 0.5, 0.3, pin.1),
                        Vec3::new(-1.2, 0.3, 0.6 * pin.1),
                        Vec3::new(0.6 - half.1, 0.35, 0.3 * pin.1),
                    ],
                    0.07,
                    &Material::new(wire, 0.6),
                );
            }
            none((shaft.y + 0.2, half.1 + 1.6))
        }
        Model::RelayBoard { low } => {
            // Its board, with what a board tells it in a row along the front and the three
            // screws of its contact along the back, and on it the blue block of the relay.
            let names: Vec<&str> = def.pins().iter().map(|pin| pin.name).collect();
            let colour = if low { [22, 62, 150] } else { [26, 28, 34] };
            let half = (4.2, 5.6);
            let (top, lamp) = breakout(b, &pins, &names, half, 3, "", colour);
            let blue = Material::new([28, 92, 186], 0.38);
            b.cuboid(Vec3::new(0.0, top + 2.3, -1.1), Vec3::new(3.5, 2.3, 3.2), &blue);
            let ink = Material::new([236, 240, 248], 0.7);
            let outer = b.transform();
            b.set_transform(outer * Mat4::from_translation(Vec3::new(0.0, top + 4.604, -1.1)) * readable(outer));
            silk::print(b, "SRD-05VDC-SL-C", 0.0, 0.0, -0.5, fit("SRD-05VDC-SL-C", 6.2, 0.5), &ink);
            silk::print(b, "10A 250VAC", 0.0, 0.0, 0.7, 0.4, &ink);
            b.set_transform(outer);
            // The screws of its contact, in a block of blue plastic.
            b.cuboid(Vec3::new(0.0, top + 0.55, -half.1 + 0.6), Vec3::new(1.6, 0.55, 0.55), &Material::new([40, 110, 200], 0.5));
            let hue = if low { [0.2, 1.0, 0.45] } else { [1.0, 0.25, 0.2] };
            (top + 4.7, half.1 + 0.6, Some((Vec3::new(lamp.x, lamp.y, half.1 - 1.6), hue)))
        }
        Model::FetBoard { fet } => {
            use crate::units::Fets;
            // Its board: the two pins a board tells it by along the front, and the four
            // screws of the supply and the load along the back.
            let names: Vec<&str> = def.pins().iter().map(|pin| pin.name).collect();
            let half = (2.9, 3.4);
            let (colour, mark) = if fet == Fets::Irf520 { ([150, 28, 30], "") } else { ([22, 62, 150], "") };
            let (top, lamp) = breakout(b, &pins, &names, half, 4, mark, colour);
            let steel = Material::metal([186, 190, 198], 0.32);
            if fet == Fets::Irf520 {
                // The transistor stands upright: its black body, and the metal tab above it
                // with its hole.
                b.cuboid(Vec3::new(0.0, top + 0.9, -0.2), Vec3::new(1.0, 0.9, 0.42), &black_plastic());
                b.cuboid(Vec3::new(0.0, top + 2.3, -0.5), Vec3::new(1.0, 0.6, 0.12), &steel);
                let outer = b.transform();
                b.set_transform(outer * Mat4::from_translation(Vec3::new(0.0, top + 1.0, 0.224)) * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2));
                silk::print(b, "IRF520", 0.0, 0.0, 0.0, 0.3, &marking());
                b.set_transform(outer);
                (top + 2.9, half.1 + 0.6, Some((lamp, [1.0, 0.25, 0.2])))
            } else {
                // Two flat ones side by side, each on its square of copper.
                for x in [-1.1f32, 1.1] {
                    b.cuboid(Vec3::new(x, top + 0.04, -0.3), Vec3::new(0.85, 0.04, 0.95), &steel);
                    b.cuboid(Vec3::new(x, top + 0.26, -0.15), Vec3::new(0.7, 0.2, 0.62), &black_plastic());
                }
                none((top + 0.5, half.1 + 0.6))
            }
        }
        Model::Sinks { board: false } => none((dip_wired(b, &pins, def.number), 4.6)),
        Model::Sinks { board: true } => {
            // Its board: the four inputs along the front; along the back the plug of the
            // motor and the two pins of its supply. On it the chip in its socket, a light
            // for each coil, and the white plug.
            let names: Vec<&str> = def.pins().iter().map(|pin| pin.name).collect();
            let half = (4.2, 3.9);
            let (top, _) = breakout(b, &pins, &names, half, 7, "ULN2003", [16, 104, 70]);
            b.cuboid(Vec3::new(-0.6, top + 0.36, -0.25), Vec3::new(1.5, 0.36, 0.9), &black_plastic());
            let white = Material::new([232, 234, 236], 0.55);
            b.cuboid(Vec3::new(-0.5, top + 0.55, -half.1 + 1.55), Vec3::new(1.45, 0.55, 0.45), &white);
            for light in 0..4 {
                b.cuboid(Vec3::new(1.7 + 0.55 * light as f32, top + 0.1, 0.9), Vec3::new(0.16, 0.1, 0.3), &Material::new([214, 60, 52], 0.4));
            }
            none((top + 1.2, half.0 + 0.6))
        }
        Model::Stepper { .. } => {
            // A round can standing on the board with its two ears, a cap of blue plastic
            // where its wires come out, and its shaft up out of the lid, off the middle.
            // Its five wires go down to their pads in the colours they have.
            let steel = Material::metal([196, 200, 206], 0.3);
            let blue = Material::new([40, 96, 200], 0.45);
            let (centre, radius, tall) = (Vec3::new(1.3, 0.0, 0.0), 2.3, 1.9);
            b.cylinder(Vec3::new(centre.x, 0.05, centre.z), Vec3::new(centre.x, tall, centre.z), radius, 32, &steel, true, true);
            for side in [-1.0f32, 1.0] {
                b.cuboid(Vec3::new(centre.x, tall - 0.06, side * (radius + 0.45)), Vec3::new(0.5, 0.06, 0.5), &steel);
            }
            b.cuboid(Vec3::new(centre.x - radius - 0.15, 0.75, 0.0), Vec3::new(0.5, 0.7, 1.2), &blue);
            let shaft = stepper_shaft();
            b.cylinder(Vec3::new(shaft.x, tall, shaft.z), Vec3::new(shaft.x, tall + 0.25, shaft.z), 0.62, 18, &steel, false, true);
            b.cylinder(Vec3::new(shaft.x, tall + 0.25, shaft.z), Vec3::new(shaft.x, shaft.y, shaft.z), 0.2, 12, &Material::metal([212, 196, 120], 0.34), false, true);
            let wires = [[64, 132, 236], [240, 140, 190], [236, 206, 64], [240, 150, 60], [224, 68, 60]];
            for (pin, wire) in pins.iter().zip(wires) {
                pad(b, pin.0, pin.1, 0.34);
                b.tube(
                    &[
                        Vec3::new(pin.0, 0.06, pin.1),
                        Vec3::new(pin.0 + 0.5, 0.3, pin.1),
                        Vec3::new(centre.x - radius - 0.9, 0.5, 0.5 * pin.1),
                        Vec3::new(centre.x - radius - 0.3, 0.8, 0.4 * pin.1),
                    ],
                    0.07,
                    &Material::new(wire, 0.6),
                );
            }
            none((shaft.y + 0.2, radius + 2.6))
        }
        Model::Brushless { kv, .. } => {
            // It stands on the board as it stands on the arm of a drone: a foot, the
            // windings that stand still, the bell with its magnets around them, and on
            // top the nut that holds a propeller. Its three wires go down to their pads.
            // (Smaller than life, as the other motors are.)
            let silver = Material::metal([196, 200, 206], 0.3);
            let bell = Material::metal([34, 35, 40], 0.42);
            let gold_cap = Material::metal([214, 170, 70], 0.34);
            let copper = Material::metal([196, 118, 62], 0.45);
            let centre = brushless_shaft();
            let (x, z) = (centre.x, centre.z);
            b.cylinder(Vec3::new(x, 0.04, z), Vec3::new(x, 0.2, z), 1.5, 28, &silver, true, true);
            // The windings show between the foot and the bell.
            b.cylinder(Vec3::new(x, 0.2, z), Vec3::new(x, 0.55, z), 1.15, 24, &copper, false, false);
            b.cylinder(Vec3::new(x, 0.5, z), Vec3::new(x, 1.75, z), 1.42, 32, &bell, true, true);
            b.cylinder(Vec3::new(x, 1.75, z), Vec3::new(x, 1.95, z), 1.2, 28, &silver, false, true);
            b.cylinder(Vec3::new(x, 1.95, z), Vec3::new(x, centre.y - 0.12, z), 0.3, 14, &gold_cap, false, true);
            b.cylinder(Vec3::new(x, centre.y - 0.12, z), Vec3::new(x, centre.y + 0.34, z), 0.1, 8, &silver, false, true);
            // What it is, on the bell, where it is read from the front.
            let outer = b.transform();
            b.set_transform(outer * Mat4::from_translation(Vec3::new(x, 0.0, z)));
            let words = format!("{kv:.0}KV");
            face_print(b, "A2212", 1.22, 1.43, 0.3, &marking());
            face_print(b, &words, 0.82, 1.43, 0.3, &marking());
            b.set_transform(outer);
            for (pin, wire) in pins.iter().zip([[226, 190, 40], [34, 36, 40], [200, 52, 44]]) {
                pad(b, pin.0, pin.1, 0.36);
                b.tube(
                    &[
                        Vec3::new(pin.0, 0.06, pin.1),
                        Vec3::new(pin.0 + 0.5, 0.32, pin.1),
                        Vec3::new(x - 2.1, 0.32, 0.55 * pin.1),
                        Vec3::new(x - 1.2, 0.3, 0.35 * pin.1),
                    ],
                    0.1,
                    &Material::new(wire, 0.6),
                );
            }
            none((centre.y + 0.5, 4.2))
        }
        Model::Radio { chip } => {
            use crate::units::Radios;
            let under = Material::new([18, 60, 108], 0.42);
            let metal = gold();
            let can = Material::metal([196, 198, 204], 0.3);
            let ink = Material::new([226, 230, 236], 0.6);
            // A trace from where the schematic has a pin to where the board has it: out to
            // the side first where the pin is beside the board, along first where it is not.
            let routed = |b: &mut MeshBuilder, pin: (f32, f32), to: (f32, f32), beside: f32| {
                pad(b, pin.0, pin.1, 0.36);
                let corner = if pin.0.abs() > beside { (pin.0, to.1) } else { (to.0, pin.1) };
                b.ribbon(pin, corner, 0.2, 0.5 * COPPER, &under);
                b.ribbon(corner, to, 0.2, 0.5 * COPPER, &under);
                pad(b, to.0, to.1, 0.3);
            };
            if chip == Radios::Ra02 {
                // 17 by 16 mm, soldered flat by the half-holes along two of its edges,
                // under a can of metal, with a spring of wire for an antenna.
                let (half_x, half_z, thick) = (3.35, 3.15, 0.32);
                for (index, pin) in pins.iter().enumerate() {
                    let to = match index {
                        // Its supply and its ground on the right edge, with the pin that tells.
                        0 => (half_x, -2.0),
                        1 => (half_x, 2.0),
                        7 => (half_x, 0.0),
                        // What a board tells it, down the left edge.
                        _ => (-half_x, index as f32 - 4.0),
                    };
                    if index < 2 {
                        // Round the corner of the module to its edge.
                        pad(b, pin.0, pin.1, 0.36);
                        b.ribbon(*pin, (half_x + 0.6, pin.1), 0.2, 0.5 * COPPER, &under);
                        b.ribbon((half_x + 0.6, pin.1), (half_x + 0.6, to.1), 0.2, 0.5 * COPPER, &under);
                        b.ribbon((half_x + 0.6, to.1), to, 0.2, 0.5 * COPPER, &under);
                    } else {
                        routed(b, *pin, to, half_x);
                    }
                    b.cuboid(Vec3::new(to.0, 0.5 * thick, to.1), Vec3::new(0.16, 0.5 * thick + 0.02, 0.22), &metal);
                }
                b.prism(&super::parts::rounded_outline(-half_x, -half_z, half_x, half_z, 0.12), 0.03, 0.03 + thick, &Material::new([22, 62, 150], 0.36));
                let top = 0.03 + thick + 0.82;
                b.prism(&super::parts::rounded_outline(-half_x + 0.5, -half_z + 0.35, half_x - 0.5, half_z - 0.9, 0.12), 0.03 + thick, top, &can);
                top_print(b, "Ra-02", top, 0.1, 0.62, &Material::new([40, 42, 48], 0.7));
                top_print(b, "433 MHz", top, 1.0, 0.36, &Material::new([40, 42, 48], 0.7));
                // The socket for another antenna, and the spring that is soldered in: 5 mm
                // across and 32 mm tall, a quarter of a wave wound up.
                b.ring(Vec3::new(2.2, 0.04 + thick, half_z - 0.45), Vec3::Y, 0.12, 0.3, 14, &metal);
                let (centre, radius, turns, tall) = (Vec3::new(-2.4, 0.0, -half_z + 0.1), 0.95, 11.0f32, 12.6f32);
                let mut path = vec![Vec3::new(centre.x + radius, 0.03 + thick, centre.z)];
                for step in 0..=(turns as usize * 12) {
                    let along = step as f32 / (turns * 12.0);
                    let angle = along * turns * std::f32::consts::TAU;
                    path.push(Vec3::new(centre.x + radius * angle.cos(), 0.5 + thick + along * tall, centre.z + radius * angle.sin()));
                }
                b.tube(&path, 0.1, &Material::metal([214, 214, 220], 0.28));
                return (top, 5.2, None);
            }
            // The nRF24L01+ stands on two rows of four pins at its front end, and reaches
            // back from there: 15 by 29 mm, or 16 by 41 mm with its amplifier.
            let strong = chip == Radios::Nrf24Pa;
            let (half_x, front, back) = if strong { (3.15, 3.4, -12.7) } else { (2.95, 3.4, -8.0) };
            let (deck, thick) = (0.92, 0.14);
            let top = deck + thick;
            for (index, pin) in pins.iter().enumerate() {
                // GND and VCC at one end of the two rows, the wire that tells at the other,
                // as the board has them.
                let place = [1usize, 0, 2, 3, 4, 5, 6, 7][index];
                let to = (-1.5 + (place / 2) as f32, front - 0.5 - (place % 2) as f32);
                routed(b, *pin, to, half_x);
                b.cuboid(Vec3::new(to.0, 0.45, to.1), Vec3::new(0.1, 0.72, 0.1), &metal);
                b.ring(Vec3::new(to.0, top + 0.004, to.1), Vec3::Y, 0.13, 0.3, 12, &metal);
            }
            b.cuboid(Vec3::new(0.0, 0.5, front - 1.0), Vec3::new(2.0, 0.42, 1.0), &black_plastic());
            b.prism(&super::parts::rounded_outline(-half_x, back, half_x, front, 0.2), deck, top, &Material::new([24, 26, 30], 0.4));
            // The chip, its crystal, and a square mark at the first pin.
            b.cuboid(Vec3::new(-0.3, top + 0.08, -0.6), Vec3::new(0.8, 0.08, 0.8), &black_plastic());
            b.cuboid(Vec3::new(1.7, top + 0.13, 0.2), Vec3::new(0.5, 0.13, 1.15), &can);
            top_print(b, "nRF24L01+", top, -2.2, 0.4, &ink);
            if strong {
                // The amplifier, and the socket at the far end with the antenna screwed
                // on and turned up: 108 mm of it.
                b.cuboid(Vec3::new(0.0, top + 0.07, -6.2), Vec3::new(0.6, 0.07, 0.6), &black_plastic());
                top_print(b, "PA LNA", top, -3.6, 0.4, &ink);
                let brass = Material::metal([206, 170, 88], 0.34);
                let height = top + 0.75;
                b.cuboid(Vec3::new(0.0, height, back + 0.6), Vec3::new(1.25, 0.75, 0.6), &brass);
                b.cylinder(Vec3::new(0.0, height, back), Vec3::new(0.0, height, back - 2.6), 1.15, 18, &brass, true, true);
                let rubber = Material::new([22, 22, 26], 0.62);
                b.cylinder(Vec3::new(0.0, height, back - 2.6), Vec3::new(0.0, height, back - 4.4), 1.5, 18, &rubber, true, true);
                b.sphere(Vec3::new(0.0, height, back - 4.4), 1.7, 14, &rubber);
                b.cylinder(Vec3::new(0.0, height, back - 4.4), Vec3::new(0.0, height + 9.0, back - 4.4), 1.8, 18, &rubber, true, true);
                b.cylinder(Vec3::new(0.0, height + 9.0, back - 4.4), Vec3::new(0.0, height + 38.0, back - 4.4), 1.4, 18, &rubber, true, true);
                (top + 0.5, 9.0, None)
            } else {
                // Its antenna: a track of the board that winds across its far end.
                let (near, far) = (-4.4, -7.5);
                for bar in 0..5 {
                    let x = -2.3 + 1.15 * bar as f32;
                    b.cuboid(Vec3::new(x, top + 0.006, 0.5 * (near + far)), Vec3::new(0.09, 0.004, 0.5 * (near - far)), &metal);
                    if bar < 4 {
                        let end = if bar % 2 == 0 { far } else { near };
                        b.cuboid(Vec3::new(x + 0.575, top + 0.006, end), Vec3::new(0.665, 0.004, 0.09), &metal);
                    }
                }
                (top + 0.5, 6.4, None)
            }
        }
        Model::Esc { .. } => {
            // A narrow board in a sleeve of yellow plastic that has been shrunk on to it,
            // lying along the board. Out of one end come the two thick wires to the
            // battery and the thin lead of three; out of the other, the three to the motor.
            let sleeve = Material::new([226, 196, 48], 0.55);
            let (half_x, half_z, top) = (2.5, 1.25, 0.62);
            b.cuboid(Vec3::new(0.0, 0.06 + 0.5 * top, 0.0), Vec3::new(half_x, 0.5 * top, half_z), &sleeve);
            // The strip of aluminium under the sleeve that takes its heat, and the
            // capacitor across its battery wires.
            b.cuboid(Vec3::new(0.5, 0.07 + top, 0.0), Vec3::new(1.5, 0.012, half_z - 0.15), &Material::new([214, 186, 44], 0.5));
            b.cylinder(Vec3::new(-half_x - 0.1, 0.5, -0.5), Vec3::new(-half_x - 0.1, 0.5, 0.5), 0.36, 16, &Material::new([34, 36, 44], 0.5), true, true);
            let ink = Material::new([30, 30, 34], 0.7);
            let name = def.number.split(' ').next().unwrap_or(def.number);
            top_print(b, name, 0.08 + top, -0.1, 0.62, &ink);
            top_print(b, "ESC", 0.08 + top, 0.7, 0.42, &ink);
            let red = Material::new([200, 52, 44], 0.6);
            let black = Material::new([34, 36, 40], 0.6);
            // Its lead of three, in the colours of a servo's: the signal, the 5 V, ground.
            for (pin, wire) in pins[..3].iter().zip([[240, 240, 236], [200, 52, 44], [34, 36, 40]]) {
                pad(b, pin.0, pin.1, 0.34);
                b.tube(
                    &[
                        Vec3::new(pin.0, 0.06, pin.1),
                        Vec3::new(pin.0 + 0.4, 0.28, pin.1),
                        Vec3::new(-half_x - 0.7, 0.3, 0.45 * pin.1),
                        Vec3::new(-half_x + 0.1, 0.34, 0.3 * pin.1),
                    ],
                    0.06,
                    &Material::new(wire, 0.6),
                );
            }
            // The two thick wires to the battery, out of the same end and round to
            // their pads above and below.
            for (pin, side, wire) in [(pins[crate::units::ESC_PLUS], -1.0f32, &red), (pins[crate::units::ESC_MINUS], 1.0, &black)] {
                pad(b, pin.0, pin.1, 0.44);
                b.tube(
                    &[
                        Vec3::new(pin.0, 0.06, pin.1),
                        Vec3::new(pin.0, 0.36, pin.1 - 0.5 * side),
                        Vec3::new(-half_x - 0.9, 0.4, 2.6 * side),
                        Vec3::new(-half_x - 0.9, 0.4, 1.0 * side),
                        Vec3::new(-half_x + 0.1, 0.36, 0.9 * side),
                    ],
                    0.15,
                    wire,
                );
            }
            // The three to the motor.
            for (pin, wire) in pins[5..].iter().zip([[226, 190, 40], [34, 36, 40], [200, 52, 44]]) {
                pad(b, pin.0, pin.1, 0.38);
                b.tube(
                    &[
                        Vec3::new(pin.0, 0.06, pin.1),
                        Vec3::new(pin.0 - 0.4, 0.32, pin.1),
                        Vec3::new(half_x + 0.5, 0.34, 0.6 * pin.1),
                        Vec3::new(half_x - 0.1, 0.34, 0.55 * pin.1),
                    ],
                    0.11,
                    &Material::new(wire, 0.6),
                );
            }
            // Where its small light is.
            (0.1 + top, 4.6, Some((Vec3::new(1.9, 0.12 + top, -0.8), [0.3, 1.0, 0.5])))
        }
    }
}

/// Where the shaft of a brushless motor comes out of the nut on its bell, in the
/// coordinates of the part.
fn brushless_shaft() -> Vec3 {
    Vec3::new(0.3, 2.45, 0.0)
}

/// Where the shaft of a stepper comes out of its lid, in the coordinates of the part.
fn stepper_shaft() -> Vec3 {
    Vec3::new(2.1, 2.75, 0.0)
}

/// Where the shaft of a servo comes out of the top of its case, in the coordinates of
/// the part.
fn servo_shaft(def: &UnitDef) -> Vec3 {
    if def.pack == Pack::Standard {
        Vec3::new(1.7, 5.0, 0.0)
    } else {
        Vec3::new(1.4, 3.95, 0.0)
    }
}

/// What stands on a shaft that turns, to show that it turns and which way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Turns {
    /// The wheel of a gear motor.
    Wheel,
    /// Two blades on a bare shaft.
    Blades,
    /// The arm of a servo.
    Horn,
    /// The propeller of a brushless motor, as large as it is set.
    Propeller,
}

/// Where the shaft of a motor or of a servo comes out of its body, in the coordinates of
/// the part, which way it points, and what stands on it: the wheel of a gear motor, a small
/// propeller that shows which way a bare shaft turns, or the horn of a servo.
pub(super) fn shaft(def: &UnitDef) -> Option<(Vec3, Vec3, Turns)> {
    match def.model {
        Model::Motor { .. } => Some(match def.pack {
            Pack::Gearbox => (Vec3::new(0.97, 0.72, 0.75), Vec3::X, Turns::Wheel),
            Pack::MicroGear => (Vec3::new(0.0, 0.62, 1.22), Vec3::Z, Turns::Blades),
            _ => (Vec3::new(0.0, 0.8, 1.32), Vec3::Z, Turns::Blades),
        }),
        Model::Servo { .. } => Some((servo_shaft(def), Vec3::Y, Turns::Horn)),
        Model::Stepper { .. } => Some((stepper_shaft(), Vec3::Y, Turns::Blades)),
        Model::Brushless { .. } => Some((brushless_shaft(), Vec3::Y, Turns::Propeller)),
        _ => None,
    }
}

/// How far a propeller reaches from its shaft on the board, in grid steps: smaller than
/// life, as the motor under it is, and as large beside the others as it is.
pub(super) fn propeller_reach(index: usize) -> f32 {
    let propellers = &crate::units::PROPELLERS;
    let largest = propellers[propellers.len() - 1].metres;
    match propellers.get(index) {
        Some(propeller) if propeller.metres > 0.0 => 1.9 + 1.5 * (propeller.metres / largest) as f32,
        _ => 0.0,
    }
}

/// Half of what a unit covers on the board, across and front to back: where its name must
/// not be printed.
pub(super) fn footprint(def: &UnitDef) -> (f32, f32) {
    match def.model {
        Model::Relay { .. } => (3.9, 3.6),
        Model::Transformer { .. } => (3.2, 3.6),
        Model::Timer { .. } => (4.3, 5.2),
        Model::Comparator { .. } => (3.1, 2.1),
        Model::Bridge { .. } => (3.1, 3.1),
        Model::Opto { .. } => (3.2, 1.9),
        Model::Regulator { .. } => (3.1, 2.1),
        Model::Lamp { .. } | Model::Fuse { .. } | Model::Diac { .. } => (2.2, 1.2),
        Model::Microphone { .. } => (3.9, 3.9),
        Model::Cell { cells, .. } => match def.pack {
            Pack::Block9 => (5.6, 3.9),
            Pack::Coin => (4.6, 4.6),
            Pack::Holder if cells > 2 => (6.8, 6.8),
            Pack::Holder => (8.2, 4.4),
            _ => (0.5 * def.cell_size().0 / 2.54 + 0.5, 0.5 * def.cell_size().0 / 2.54 + 0.5),
        },
        Model::Jfet { .. } | Model::Darlington { .. } | Model::Scr { .. } | Model::Triac { .. } => (2.1, 2.1),
        Model::Motion { small: true } => (4.3, 4.3),
        Model::Motion { .. } => (4.4, 4.3),
        Model::Motor { .. } if def.pack == Pack::Gearbox => (2.3, 2.6),
        Model::Motor { .. } => (2.3, 1.9),
        Model::Driver { .. } => (5.2, 5.2),
        Model::Servo { .. } => (3.6, 2.4),
        Model::RelayBoard { .. } => (4.5, 5.9),
        Model::FetBoard { .. } => (3.2, 3.7),
        Model::Sinks { board: false } => (4.3, 4.6),
        Model::Sinks { board: true } => (4.5, 4.2),
        Model::Stepper { .. } => (4.3, 3.2),
        Model::Brushless { .. } => (3.4, 2.0),
        Model::Esc { .. } => (4.4, 4.4),
        Model::Radio { .. } => (4.4, 4.4),
    }
}
