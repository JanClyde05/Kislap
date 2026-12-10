//! The circuit as real parts on a board. Every model is built from the solids of `mesh`, to
//! the dimensions of the through-hole part it stands for: one grid step is 2.54 mm.

use super::mesh::{Material, MeshBuilder, MAX_PARTS, PART_DESK, PART_NONE};
use super::silk;
use crate::bands::{bands, BAND_COLORS};
use crate::doc::{Doc, Part, PartId, PartKind};
use crate::library::Case;
use glam::{Mat4, Vec3};
use std::f32::consts::FRAC_PI_2;

/// Height of the copper above the board, so that it does not flicker against the solder mask.
pub const COPPER: f32 = 0.010;
pub(super) const PAD: f32 = 0.014;
const MARK: f32 = 0.018;
pub const BOARD_THICKNESS: f32 = 0.63;

/// What the view needs to know about a part once it is on the board.
#[derive(Clone, Debug)]
pub struct PartSlot {
    pub id: PartId,
    /// Middle of the part on the board.
    pub base: Vec3,
    /// Height of its top.
    pub top: f32,
    /// Radius of a ball around it, for clicking on it.
    pub radius: f32,
    /// Where an LED's light comes from, and its colour.
    pub light: Option<(Vec3, [f32; 3])>,
    /// Half the width of what it covers on the board, for the shade under it.
    pub footprint: f32,
    /// For a module: the rectangle of board it covers, which is where it is pointed at.
    pub slab: Option<Area>,
}

pub struct Scene {
    pub mesh: MeshBuilder,
    pub slots: Vec<PartSlot>,
    /// The board: min x, min z, max x, max z.
    pub board: [f32; 4],
    /// Where the name of each part is printed on the board, in the order of the parts. A
    /// ground point has none.
    #[cfg_attr(not(test), allow(dead_code))]
    pub names: Vec<Option<Area>>,
}

/// A rectangle on the board: min x, min z, max x, max z.
pub type Area = [f32; 4];

fn overlap(a: &Area, b: &Area) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// Height of the letters of a part's name.
const NAME_HEIGHT: f32 = 0.72;

/// Where to print a name of the given size next to a part: in front of it if there is room,
/// otherwise behind it, beside it, or off to one side, whichever covers least of what is
/// already on the board. Each obstacle has a weight: how bad it is to print over it.
fn name_place(part: &Area, size: (f32, f32), obstacles: &[(Area, f32)], board: &Area) -> Area {
    let (width, height) = size;
    let gap = 0.38;
    let (cx, cz) = (0.5 * (part[0] + part[2]), 0.5 * (part[1] + part[3]));
    let left = cx - 0.5 * width;
    let front = part[3] + gap;
    let back = part[1] - gap - height;
    let aside = 0.5 * width + 0.7;
    let candidates = [
        (left, front),
        (left, back),
        (part[2] + gap, cz - 0.5 * height),
        (part[0] - gap - width, cz - 0.5 * height),
        (left + aside, front),
        (left - aside, front),
        (left + aside, back),
        (left - aside, back),
    ];
    let mut best = (f32::INFINITY, [left, front, left + width, front + height]);
    for (order, (x, z)) in candidates.into_iter().enumerate() {
        let area = [x, z, x + width, z + height];
        // The order of the candidates is the order of preference.
        let mut cost = 0.12 * order as f32;
        let edge = 0.45;
        if area[0] < board[0] + edge
            || area[1] < board[1] + edge
            || area[2] > board[2] - edge
            || area[3] > board[3] - edge
        {
            cost += 20.0;
        }
        let around = [area[0] - 0.12, area[1] - 0.12, area[2] + 0.12, area[3] + 0.12];
        cost += obstacles
            .iter()
            .filter(|(other, _)| overlap(&around, other))
            .map(|(_, weight)| weight)
            .sum::<f32>();
        if cost < best.0 {
            best = (cost, area);
        }
    }
    best.1
}

pub(super) fn lead_metal() -> Material {
    Material::metal([206, 209, 215], 0.28)
}

pub fn gold() -> Material {
    Material::metal([224, 178, 84], 0.33)
}

pub(super) fn black_plastic() -> Material {
    Material::new([22, 22, 25], 0.48)
}

pub(super) fn dark() -> Material {
    Material::new([5, 7, 10], 0.9)
}

fn silk() -> Material {
    Material::new([226, 230, 236], 0.85)
}

/// A part that is mirrored on the schematic is mirrored on the board, but what is printed
/// on it must still read the right way round: this turns the lettering back.
pub(super) fn readable(placement: Mat4) -> Mat4 {
    let side = if placement.determinant() < 0.0 { -1.0 } else { 1.0 };
    Mat4::from_scale(Vec3::new(side, 1.0, 1.0))
}

/// The grey of a part number laser-marked on a black case.
pub(super) fn marking() -> Material {
    Material::new([150, 152, 158], 0.7)
}

pub(super) fn placement(part: &Part) -> Mat4 {
    Mat4::from_translation(Vec3::new(part.pos.x as f32, 0.0, part.pos.y as f32))
        * Mat4::from_rotation_y(-(part.rot as f32) * FRAC_PI_2)
        * Mat4::from_scale(Vec3::new(if part.flip { -1.0 } else { 1.0 }, 1.0, 1.0))
}

/// A plated hole with its ring of copper.
pub(super) fn pad(b: &mut MeshBuilder, x: f32, z: f32, radius: f32) {
    b.ring(Vec3::new(x, PAD, z), Vec3::Y, 0.15, radius, 16, &gold());
    b.disc(Vec3::new(x, PAD, z), Vec3::Y, 0.15, 10, &dark());
}

/// A short trace from where the schematic symbol has its pin to where the real part has its
/// lead, ending in a pad.
pub(super) fn stub(b: &mut MeshBuilder, from: (f32, f32), to: (f32, f32)) {
    b.ribbon(from, to, 0.26, COPPER, &gold());
    pad(b, to.0, to.1, 0.34);
}

/// A lead of round wire along a path.
pub(super) fn lead(b: &mut MeshBuilder, path: &[Vec3]) {
    b.tube(path, 0.105, &lead_metal());
}

/// An axial part lying on the board: a body turned around the x axis, with a bent lead at each
/// end. `material_of` colours the body along its length, from 0 at the left end to 1.
fn axial(
    b: &mut MeshBuilder,
    length: f32,
    profile: &[(f32, f32)],
    material_of: &dyn Fn(f32) -> Material,
) -> f32 {
    let radius = profile.iter().map(|point| point.1).fold(0.0, f32::max);
    let height = radius + 0.16;
    let start = -0.5 * length;
    for side in [-1.0f32, 1.0] {
        lead(
            b,
            &[
                Vec3::new(2.0 * side, -0.35, 0.0),
                Vec3::new(2.0 * side, height, 0.0),
                Vec3::new((0.5 * length - 0.02) * side, height, 0.0),
            ],
        );
    }
    let scaled: Vec<(f32, f32)> = profile.iter().map(|&(along, r)| (along * length, r)).collect();
    b.lathe(
        Vec3::new(start, height, 0.0),
        Vec3::X,
        &scaled,
        20,
        true,
        &|step, _| material_of(0.5 * (profile[step].0 + profile[step + 1].0)),
    );
    height + radius
}

/// A wirewound resistor in its white cement block, lying on the board.
fn cement_resistor(b: &mut MeshBuilder, watts: f64) -> f32 {
    let (long, high) = if watts <= 5.0 { (1.5, 0.5) } else { (1.9, 0.62) };
    for side in [-1.0f32, 1.0] {
        lead(
            b,
            &[
                Vec3::new(2.0 * side, -0.35, 0.0),
                Vec3::new(2.0 * side, high + 0.1, 0.0),
                Vec3::new(long * side, high + 0.1, 0.0),
            ],
        );
    }
    let cement = Material::new([232, 230, 222], 0.92);
    b.cuboid(Vec3::new(0.0, high + 0.1, 0.0), Vec3::new(long, high, high), &cement);
    // What is printed along it.
    b.cuboid(Vec3::new(0.0, 2.0 * high + 0.105, 0.0), Vec3::new(0.7 * long, 0.004, 0.07), &Material::new([40, 60, 120], 0.7));
    2.0 * high + 0.1
}

fn resistor(b: &mut MeshBuilder, ohms: f64, watts: f64, make: crate::doc::ResKind) -> f32 {
    if make == crate::doc::ResKind::Wirewound {
        return cement_resistor(b, watts);
    }
    let size: f32 = if watts <= 0.13 {
        0.8
    } else if watts <= 0.26 {
        1.0
    } else if watts <= 0.51 {
        1.25
    } else if watts <= 1.01 {
        1.55
    } else {
        1.9
    };
    let length = 2.5 * size.min(1.36);
    let (thin, thick) = (0.36 * size, 0.45 * size);
    // The dog-bone shape of a film resistor, with the stations where the bands begin and end.
    let profile = [
        (0.0, 0.16 * size),
        (0.03, thick * 0.9),
        (0.08, thick),
        (0.10, thick),
        (0.20, thick),
        (0.22, thick),
        (0.28, thin),
        (0.33, thin),
        (0.41, thin),
        (0.47, thin),
        (0.55, thin),
        (0.72, thin),
        (0.78, thick),
        (0.80, thick),
        (0.90, thick),
        (0.92, thick),
        (0.97, thick * 0.9),
        (1.0, 0.16 * size),
    ];
    let code = bands(ohms);
    // Tan for carbon film, blue for metal film, grey-green for metal oxide.
    let [red, green, blue] = make.body();
    let body = Material::new([(255.0 * red) as u8, (255.0 * green) as u8, (255.0 * blue) as u8], 0.55);
    let band = |index: usize| {
        let (_, rgb) = BAND_COLORS[code[index]];
        let metallic = code[index] >= 10;
        if metallic {
            Material::metal(rgb, 0.4)
        } else {
            Material::new(rgb, 0.5)
        }
    };
    axial(b, length, &profile, &|along| {
        if (0.10..0.20).contains(&along) {
            band(0)
        } else if (0.33..0.41).contains(&along) {
            band(1)
        } else if (0.47..0.55).contains(&along) {
            band(2)
        } else if (0.80..0.90).contains(&along) {
            band(3)
        } else {
            body
        }
    })
}

fn diode(b: &mut MeshBuilder, kind: &PartKind) -> f32 {
    let glass = Material::new([196, 92, 40], 0.22);
    let black = Material::new([24, 24, 27], 0.5);
    let dark_band = Material::new([16, 16, 18], 0.5);
    let light_band = Material::metal([200, 202, 206], 0.4);
    let (length, radius, body, band) = match (kind, kind.case()) {
        (_, Some(Case::SmdDiode)) => return smd_diode(b),
        (PartKind::Zener { .. }, _) => (1.5, 0.36, Material::new([150, 60, 36], 0.25), dark_band),
        (_, Some(Case::Do201)) => (2.9, 0.82, black, light_band),
        (_, Some(Case::Do41)) => (2.05, 0.52, black, light_band),
        // A germanium diode is clear glass: the whisker inside shows as a pale body.
        (PartKind::Diode { part }, _) if part.eq_ignore_ascii_case("1N34A") => {
            (1.9, 0.38, Material::new([206, 214, 220], 0.12), dark_band)
        }
        _ => (1.5, 0.36, glass, dark_band),
    };
    let profile = [
        (0.0, radius * 0.45),
        (0.06, radius),
        (0.70, radius),
        (0.72, radius),
        (0.86, radius),
        (0.88, radius),
        (0.94, radius),
        (1.0, radius * 0.45),
    ];
    // The band marks the cathode, which is the second pin.
    axial(b, length, &profile, &|along| {
        if (0.72..0.86).contains(&along) {
            band
        } else {
            body
        }
    })
}

/// A surface-mount diode: a small black block on two pads, with a line at the cathode.
fn smd_diode(b: &mut MeshBuilder) -> f32 {
    for side in [-1.0f32, 1.0] {
        b.ribbon((2.0 * side, 0.0), (0.75 * side, 0.0), 0.26, COPPER, &gold());
        b.cuboid(
            Vec3::new(0.78 * side, PAD, 0.0),
            Vec3::new(0.3, 0.002, 0.34),
            &gold(),
        );
        b.cuboid(
            Vec3::new(0.66 * side, 0.2, 0.0),
            Vec3::new(0.12, 0.19, 0.3),
            &lead_metal(),
        );
    }
    b.cuboid(Vec3::new(0.0, 0.3, 0.0), Vec3::new(0.56, 0.28, 0.36), &black_plastic());
    // The line marks the cathode, which is the second pin.
    b.cuboid(
        Vec3::new(0.36, 0.582, 0.0),
        Vec3::new(0.06, 0.002, 0.36),
        &Material::new([210, 212, 216], 0.6),
    );
    0.58
}

/// A power transistor in its TO-220 case: a black body, a metal tab with a hole to bolt a
/// heat sink to, and three legs. `pins` and `holes` are where the schematic has its pins and
/// where the legs go into the board.
pub(super) fn to220(b: &mut MeshBuilder, swapped: bool, number: &str) -> f32 {
    let sign = if swapped { -1.0 } else { 1.0 };
    let holes = [(0.0, 0.0), (0.0, -1.0 * sign), (0.0, 1.0 * sign)];
    let pins = [(-2.0, 0.0), (1.0, -2.0 * sign), (1.0, 2.0 * sign)];
    for index in 0..3 {
        if index == 0 {
            stub(b, pins[index], holes[index]);
        } else {
            // Round the corner to the outer legs.
            b.ribbon(pins[index], (1.0, holes[index].1), 0.26, COPPER, &gold());
            stub(b, (1.0, holes[index].1), holes[index]);
        }
        b.cuboid(
            Vec3::new(0.0, 0.55, holes[index].1),
            Vec3::new(0.05, 0.9, 0.16),
            &lead_metal(),
        );
    }
    // The tab stands at the back, the body in front of it.
    let tab = Material::metal([188, 190, 196], 0.32);
    b.cuboid(Vec3::new(0.42, 3.3, 0.0), Vec3::new(0.1, 2.3, 1.97), &tab);
    b.cylinder(
        Vec3::new(0.31, 4.9, 0.0),
        Vec3::new(0.53, 4.9, 0.0),
        0.7,
        20,
        &dark(),
        true,
        true,
    );
    b.cuboid(Vec3::new(-0.2, 2.6, 0.0), Vec3::new(0.56, 1.6, 1.97), &black_plastic());
    let outer = b.transform();
    b.set_transform(
        outer
            * Mat4::from_cols(
                Vec3::Z.extend(0.0),
                (-Vec3::X).extend(0.0),
                (-Vec3::Y).extend(0.0),
                Vec3::new(-0.76, 2.5, 0.0).extend(1.0),
            )
            * readable(outer),
    );
    silk::print(b, number, 0.0, 0.006, 0.0, 0.46, &marking());
    b.set_transform(outer);
    5.6
}

/// A surface-mount transistor in its SOT-23 case: a small black block with three feet.
fn sot23(b: &mut MeshBuilder, swapped: bool) -> f32 {
    let sign = if swapped { -1.0 } else { 1.0 };
    let feet = [(-0.5, 0.0), (0.5, -0.37 * sign), (0.5, 0.37 * sign)];
    let pins = [(-2.0, 0.0), (1.0, -2.0 * sign), (1.0, 2.0 * sign)];
    for index in 0..3 {
        if index == 0 {
            b.ribbon(pins[index], feet[index], 0.26, COPPER, &gold());
        } else {
            b.ribbon(pins[index], (1.0, feet[index].1), 0.26, COPPER, &gold());
            b.ribbon((1.0, feet[index].1), feet[index], 0.26, COPPER, &gold());
        }
        b.cuboid(
            Vec3::new(feet[index].0, PAD, feet[index].1),
            Vec3::new(0.22, 0.002, 0.16),
            &gold(),
        );
        b.cuboid(
            Vec3::new(feet[index].0 * 0.86, 0.1, feet[index].1),
            Vec3::new(0.13, 0.06, 0.08),
            &lead_metal(),
        );
    }
    b.cuboid(Vec3::new(0.0, 0.28, 0.0), Vec3::new(0.26, 0.2, 0.57), &black_plastic());
    0.48
}

/// A variable capacitor, as in the tuning of a small radio: a clear case with a dial.
fn variable_capacitor(b: &mut MeshBuilder, turn: f64) -> f32 {
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (side, 0.0));
        lead(b, &[Vec3::new(side, -0.35, 0.0), Vec3::new(side, 0.3, 0.0)]);
    }
    let case = Material::new([222, 226, 230], 0.3);
    b.cuboid(Vec3::new(0.0, 0.85, 0.0), Vec3::new(1.9, 0.75, 1.9), &case);
    let dial = Material::new([32, 34, 38], 0.45);
    b.cylinder(
        Vec3::new(0.0, 1.6, 0.0),
        Vec3::new(0.0, 2.3, 0.0),
        1.45,
        32,
        &dial,
        false,
        true,
    );
    // The line on the dial turns half a turn from one end to the other.
    let outer = b.transform();
    let angle = ((turn as f32).clamp(0.0, 1.0) - 0.5) * 180.0_f32.to_radians();
    b.set_transform(outer * Mat4::from_rotation_y(-angle));
    b.cuboid(
        Vec3::new(0.0, 2.304, -0.7),
        Vec3::new(0.07, 0.004, 0.62),
        &Material::new([238, 236, 224], 0.5),
    );
    b.set_transform(outer);
    2.31
}

/// A resistor that answers to the world. The one for light is a disc with a snaking track
/// under clear lacquer, looking up; the one for heat is a bead of black epoxy.
fn sensor(b: &mut MeshBuilder, sense: crate::doc::Sense) -> f32 {
    let reach = 0.42;
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (reach * side, 0.0));
        lead(
            b,
            &[
                Vec3::new(reach * side, -0.35, 0.0),
                Vec3::new(reach * side, 1.05, 0.0),
            ],
        );
    }
    match sense {
        crate::doc::Sense::Light => {
            let case = Material::new([228, 224, 212], 0.5);
            b.cylinder(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 1.34, 0.0), 0.95, 28, &case, true, false);
            b.disc(Vec3::new(0.0, 1.342, 0.0), Vec3::Y, 0.95, 28, &Material::new([206, 98, 40], 0.3));
            // The track: back and forth across the face.
            let track = Material::new([238, 232, 216], 0.4);
            let rows = [-0.6f32, -0.36, -0.12, 0.12, 0.36, 0.6];
            for (index, z) in rows.iter().enumerate() {
                let half = (0.86f32 * 0.86 - z * z).sqrt() - 0.08;
                b.ribbon((-half, *z), (half, *z), 0.07, 1.348, &track);
                if let Some(next) = rows.get(index + 1) {
                    let end = if index % 2 == 0 { half.min((0.86f32 * 0.86 - next * next).sqrt() - 0.08) } else { -half.min((0.86f32 * 0.86 - next * next).sqrt() - 0.08) };
                    b.ribbon((end, *z), (end, *next), 0.07, 1.348, &track);
                }
            }
            1.5
        }
        crate::doc::Sense::Heat => {
            let bead = Material::new([26, 28, 32], 0.3);
            b.sphere(Vec3::new(0.0, 1.5, 0.0), 0.56, 20, &bead);
            2.1
        }
    }
}

/// A capacitor in a box of plastic or resin, standing on two leads: film, and mica.
fn box_capacitor(b: &mut MeshBuilder, colour: [u8; 3], farads: f64) -> f32 {
    let (wide, high, deep) = if farads <= 22e-9 {
        (0.75, 0.6, 0.3)
    } else if farads <= 330e-9 {
        (1.0, 0.8, 0.4)
    } else {
        (1.35, 1.05, 0.55)
    };
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (0.7 * wide * side, 0.0));
        lead(b, &[Vec3::new(0.7 * wide * side, -0.35, 0.0), Vec3::new(0.7 * wide * side, 0.3, 0.0)]);
    }
    b.cuboid(Vec3::new(0.0, 0.25 + high, 0.0), Vec3::new(wide, high, deep), &Material::new(colour, 0.38));
    // Its value, printed on the face.
    b.cuboid(Vec3::new(0.0, 0.25 + 1.2 * high, deep + 0.004), Vec3::new(0.6 * wide, 0.09, 0.003), &silk());
    0.25 + 2.0 * high
}

/// A tantalum as a dipped drop: yellow, with a stripe and a plus at its positive lead.
fn tantalum(b: &mut MeshBuilder, farads: f64) -> f32 {
    let size: f32 = if farads <= 4.7e-6 {
        0.62
    } else if farads <= 47e-6 {
        0.8
    } else {
        1.0
    };
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (0.45 * side, 0.0));
        lead(b, &[Vec3::new(0.45 * side, -0.35, 0.0), Vec3::new(0.45 * side, 0.5, 0.0)]);
    }
    let resin = Material::new([226, 164, 44], 0.36);
    let profile = [
        (0.0, 0.3 * size),
        (0.25 * size, 0.78 * size),
        (0.8 * size, size),
        (1.4 * size, 0.94 * size),
        (1.9 * size, 0.6 * size),
        (2.1 * size, 0.05),
    ];
    b.lathe(Vec3::new(0.0, 0.42, 0.0), Vec3::Y, &profile, 22, true, &|_, _| resin);
    // The stripe and the plus are on the side of the first pin, which is its positive one.
    let mark = Material::new([70, 44, 20], 0.6);
    b.cuboid(Vec3::new(-0.82 * size, 0.42 + 1.05 * size, 0.0), Vec3::new(0.2 * size, 0.6 * size, 0.06), &mark);
    0.42 + 2.1 * size
}

/// A supercapacitor: a short, fat can.
fn supercap(b: &mut MeshBuilder, farads: f64) -> f32 {
    let (radius, height) = if farads <= 1.5 { (1.7, 1.1) } else { (1.5, 3.6) };
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (0.7 * side, 0.0));
        lead(b, &[Vec3::new(0.7 * side, -0.35, 0.0), Vec3::new(0.7 * side, 0.2, 0.0)]);
    }
    let sleeve = Material::new([24, 24, 28], 0.4);
    let stripe = Material::new([206, 210, 216], 0.5);
    let slices = 28;
    b.lathe(
        Vec3::new(0.0, 0.14, 0.0),
        Vec3::Y,
        &[(0.0, radius - 0.1), (0.1, radius), (height - 0.1, radius), (height, radius - 0.12)],
        slices,
        true,
        &|_, slice| {
            let turn = (slice as f32 + 0.5) / slices as f32;
            if (turn - 0.75).abs() < 0.07 {
                stripe
            } else {
                sleeve
            }
        },
    );
    b.disc(Vec3::new(0.0, 0.14 + height, 0.0), Vec3::Y, radius - 0.12, slices, &Material::metal([198, 201, 207], 0.38));
    0.14 + height
}

/// The capacitor of its kind, as it stands on the board.
fn capacitor(b: &mut MeshBuilder, farads: f64, polarized: bool, make: crate::doc::CapKind) -> f32 {
    use crate::doc::CapKind;
    match make {
        CapKind::Plain if polarized => electrolytic(b, farads, [18, 30, 54]),
        CapKind::Electrolytic => electrolytic(b, farads, [18, 30, 54]),
        // A solid one has a bare can with a coloured mark.
        CapKind::Polymer => electrolytic(b, farads, [150, 152, 160]),
        CapKind::Tantalum => tantalum(b, farads),
        CapKind::Supercap => supercap(b, farads),
        CapKind::FilmPolyester => box_capacitor(b, [34, 120, 70], farads),
        CapKind::FilmPolypropylene => box_capacitor(b, [58, 84, 150], farads),
        CapKind::Mica => box_capacitor(b, [124, 44, 32], farads),
        CapKind::CeramicC0g => ceramic_capacitor(b, [206, 170, 110]),
        CapKind::CeramicX5r | CapKind::CeramicY5v => ceramic_capacitor(b, [222, 184, 64]),
        CapKind::Plain | CapKind::CeramicX7r => ceramic_capacitor(b, [204, 122, 48]),
    }
}

fn ceramic_capacitor(b: &mut MeshBuilder, colour: [u8; 3]) -> f32 {
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (side, 0.0));
        lead(
            b,
            &[
                Vec3::new(side, -0.35, 0.0),
                Vec3::new(side, 0.75, 0.0),
                Vec3::new(0.55 * side, 1.35, 0.0),
            ],
        );
    }
    let body = Material::new(colour, 0.42);
    // A disc standing on edge: turned around the z axis.
    let profile = [
        (0.0, 0.02),
        (0.04, 0.55),
        (0.10, 0.86),
        (0.20, 0.98),
        (0.30, 0.86),
        (0.36, 0.55),
        (0.40, 0.02),
    ];
    b.lathe(
        Vec3::new(0.0, 1.85, -0.2),
        Vec3::Z,
        &profile,
        24,
        true,
        &|_, _| body,
    );
    2.85
}

fn electrolytic(b: &mut MeshBuilder, farads: f64, sleeve: [u8; 3]) -> f32 {
    let (radius, height) = if farads <= 22e-6 {
        (0.8, 2.8)
    } else if farads <= 220e-6 {
        (1.0, 4.3)
    } else if farads <= 1000e-6 {
        (1.55, 5.0)
    } else {
        (1.95, 6.3)
    };
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (0.5 * side, 0.0));
        lead(
            b,
            &[
                Vec3::new(0.5 * side, -0.35, 0.0),
                Vec3::new(0.5 * side, 0.2, 0.0),
            ],
        );
    }
    let sleeve = Material::new(sleeve, 0.32);
    let stripe = Material::new([206, 210, 216], 0.5);
    let rubber = Material::new([14, 14, 16], 0.8);
    let profile = [
        (0.0, radius - 0.12),
        (0.1, radius),
        (0.42, radius),
        (0.5, radius - 0.07),
        (0.58, radius),
        (height - 0.12, radius),
        (height, radius - 0.14),
    ];
    let slices = 28;
    // The light stripe marks the negative lead, which is the second pin.
    b.lathe(
        Vec3::new(0.0, 0.14, 0.0),
        Vec3::Y,
        &profile,
        slices,
        true,
        &|_, slice| {
            let turn = (slice as f32 + 0.5) / slices as f32;
            // Slice angles start along the lathe's own first direction, which for a vertical
            // axis is -z, and run towards -x; the stripe is centred on +x.
            if (turn - 0.75).abs() < 0.085 {
                stripe
            } else {
                sleeve
            }
        },
    );
    b.disc(Vec3::new(0.0, 0.14, 0.0), -Vec3::Y, radius - 0.12, slices, &rubber);
    let top = 0.14 + height;
    let cap = Material::metal([198, 201, 207], 0.38);
    b.disc(Vec3::new(0.0, top, 0.0), Vec3::Y, radius - 0.14, slices, &cap);
    // The pressure vent scored into the top.
    for (half_x, half_z) in [(radius * 0.62, 0.035), (0.035, radius * 0.62)] {
        b.cuboid(
            Vec3::new(0.0, top + 0.004, 0.0),
            Vec3::new(half_x, 0.004, half_z),
            &Material::new([90, 92, 98], 0.6),
        );
    }
    top
}

/// A coil that lies along the board on two leads: the green choke, the bead on its wire,
/// a few turns of bare wire in air.
fn lying_coil(b: &mut MeshBuilder, make: crate::doc::CoilKind) -> f32 {
    use crate::doc::CoilKind;
    match make {
        CoilKind::Bead => {
            let ferrite = Material::new([52, 52, 58], 0.75);
            axial(b, 1.3, &[(0.0, 0.1), (0.04, 0.42), (0.96, 0.42), (1.0, 0.1)], &|_| ferrite)
        }
        CoilKind::AirCore => {
            let copper = Material::metal([206, 126, 66], 0.35);
            let mut profile = vec![(0.0, 0.06)];
            let turns = 7;
            for turn in 0..turns {
                let along = (turn as f32 + 0.5) / turns as f32;
                profile.push((along - 0.05, 0.5));
                profile.push((along, 0.62));
                profile.push((along + 0.05, 0.5));
            }
            profile.push((1.0, 0.06));
            axial(b, 2.4, &profile, &|_| copper)
        }
        _ => {
            let body = Material::new([64, 150, 96], 0.5);
            axial(b, 2.2, &[(0.0, 0.14), (0.06, 0.5), (0.5, 0.56), (0.94, 0.5), (1.0, 0.14)], &|_| body)
        }
    }
}

/// A ferrite ring wound with wire, lying flat.
fn toroid(b: &mut MeshBuilder) -> f32 {
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (1.2 * side, 0.0));
        lead(b, &[Vec3::new(1.2 * side, -0.35, 0.0), Vec3::new(1.2 * side, 0.3, 0.0)]);
    }
    let copper = Material::new([176, 88, 40], 0.42);
    let ferrite = Material::new([30, 30, 33], 0.7);
    // The ring is a circle turned round the upright axis; its wire shows as ribs.
    let (major, minor) = (1.15f32, 0.5f32);
    let steps = 16;
    let profile: Vec<(f32, f32)> = (0..=steps)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as f32 / steps as f32;
            (minor - minor * turn.cos(), major - minor * turn.sin())
        })
        .collect();
    let slices = 36;
    b.lathe(Vec3::new(0.0, 0.2, 0.0), Vec3::Y, &profile, slices, false, &|_, slice| {
        if slice % 3 == 2 {
            ferrite
        } else {
            copper
        }
    });
    0.2 + 2.0 * minor
}

/// The shielded block of a switching regulator, or a chip of nanohenries.
fn block_coil(b: &mut MeshBuilder, chip: bool) -> f32 {
    let (half, high) = if chip { (0.34, 0.2) } else { (1.2, 0.62) };
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), ((half + 0.1) * side, 0.0));
        b.cuboid(Vec3::new((half + 0.02) * side, 0.5 * high, 0.0), Vec3::new(0.12, 0.5 * high, 0.7 * half), &lead_metal());
    }
    let body = if chip { Material::new([196, 198, 204], 0.6) } else { Material::new([44, 44, 48], 0.7) };
    b.cuboid(Vec3::new(0.0, high, 0.0), Vec3::new(half, high, half), &body);
    if !chip {
        b.cuboid(Vec3::new(0.0, 2.0 * high + 0.004, 0.0), Vec3::new(0.5 * half, 0.004, 0.12), &silk());
    }
    2.0 * high
}

fn coil(b: &mut MeshBuilder, make: crate::doc::CoilKind) -> f32 {
    use crate::doc::CoilKind;
    match make {
        CoilKind::Plain | CoilKind::Drum => inductor(b),
        CoilKind::Axial | CoilKind::AirCore | CoilKind::Bead => lying_coil(b, make),
        CoilKind::Toroid => toroid(b),
        CoilKind::Shielded => block_coil(b, false),
        CoilKind::Chip => block_coil(b, true),
    }
}

fn inductor(b: &mut MeshBuilder) -> f32 {
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (side, 0.0));
        lead(
            b,
            &[
                Vec3::new(side, -0.35, 0.0),
                Vec3::new(side, 0.2, 0.0),
            ],
        );
    }
    let ferrite = Material::new([30, 30, 33], 0.7);
    // Enamelled wire: the varnish makes it glossy, but it does not mirror like bare metal,
    // which would flare up under the lights as if the coil were glowing.
    let copper = Material::new([176, 88, 40], 0.42);
    let mut profile = vec![(0.0, 1.3), (0.38, 1.3), (0.38, 0.98)];
    // Turn after turn of enamelled wire.
    let turns = 13;
    for turn in 0..turns {
        let along = 0.38 + 1.7 * (turn as f32 + 0.5) / turns as f32;
        profile.push((along, 1.06));
        profile.push((0.38 + 1.7 * (turn as f32 + 1.0) / turns as f32, 0.98));
    }
    profile.extend([(2.08, 1.3), (2.46, 1.3)]);
    let last = profile.len() - 2;
    b.lathe(
        Vec3::new(0.0, 0.12, 0.0),
        Vec3::Y,
        &profile,
        28,
        false,
        &|step, _| {
            if step < 2 || step >= last - 1 {
                ferrite
            } else {
                copper
            }
        },
    );
    b.disc(Vec3::new(0.0, 0.12 + 2.46, 0.0), Vec3::Y, 1.3, 28, &ferrite);
    0.12 + 2.46
}

fn led(b: &mut MeshBuilder, rgb: [f32; 3]) -> f32 {
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (0.5 * side, 0.0));
        lead(
            b,
            &[
                Vec3::new(0.5 * side, -0.35, 0.0),
                Vec3::new(0.5 * side, 1.25, 0.0),
            ],
        );
    }
    // Inside the lens: the anvil that holds the chip, the post beside it, and the chip itself.
    let frame = lead_metal();
    b.cuboid(Vec3::new(-0.36, 1.75, 0.0), Vec3::new(0.3, 0.55, 0.11), &frame);
    b.cuboid(Vec3::new(0.42, 1.6, 0.0), Vec3::new(0.14, 0.42, 0.1), &frame);
    b.sphere(
        Vec3::new(-0.3, 2.36, 0.0),
        0.17,
        10,
        &Material::linear(rgb, 0.3).emissive(10.0),
    );
    // The lens: a tinted, translucent bullet.
    let tint = [
        0.05 + 0.9 * rgb[0],
        0.05 + 0.9 * rgb[1],
        0.05 + 0.9 * rgb[2],
    ];
    let lens = Material::linear(tint, 0.1).alpha(0.5).emissive(1.7);
    let radius = 0.98;
    let mut profile = vec![(0.0, 1.14), (0.38, 1.14), (0.38, radius), (2.2, radius)];
    for step in 1..=7 {
        let angle = step as f32 / 7.0 * FRAC_PI_2;
        profile.push((2.2 + radius * angle.sin(), (radius * angle.cos()).max(0.02)));
    }
    b.lathe(Vec3::new(0.0, 0.72, 0.0), Vec3::Y, &profile, 28, true, &|_, _| lens);
    b.disc(Vec3::new(0.0, 0.72, 0.0), -Vec3::Y, 1.14, 28, &lens);
    0.72 + 2.2 + radius
}

/// A two-way screw terminal: where power comes onto the board.
fn terminal_block(b: &mut MeshBuilder) -> f32 {
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (side, 0.0));
        lead(b, &[Vec3::new(side, -0.35, 0.0), Vec3::new(side, 0.3, 0.0)]);
    }
    let green = Material::new([34, 142, 76], 0.45);
    b.cuboid(Vec3::new(0.0, 1.15, 0.1), Vec3::new(1.95, 1.15, 1.4), &green);
    b.cuboid(Vec3::new(0.0, 2.75, -0.35), Vec3::new(1.95, 0.45, 0.95), &green);
    let screw = Material::metal([196, 199, 205], 0.32);
    for side in [-1.0f32, 1.0] {
        // The screw head, with its slot.
        b.cylinder(
            Vec3::new(side, 3.2, -0.35),
            Vec3::new(side, 3.26, -0.35),
            0.52,
            18,
            &screw,
            false,
            true,
        );
        b.cuboid(Vec3::new(side, 3.262, -0.35), Vec3::new(0.46, 0.006, 0.07), &dark());
        // The opening the wire goes into.
        b.cuboid(Vec3::new(side, 1.0, 1.505), Vec3::new(0.52, 0.62, 0.006), &dark());
        b.cuboid(
            Vec3::new(side, 1.0, 1.512),
            Vec3::new(0.3, 0.4, 0.006),
            &Material::metal([170, 172, 178], 0.45),
        );
    }
    // Plus is the first pin.
    b.cuboid(Vec3::new(-2.55, MARK, 0.0), Vec3::new(0.3, 0.001, 0.07), &silk());
    b.cuboid(Vec3::new(-2.55, MARK, 0.0), Vec3::new(0.07, 0.001, 0.3), &silk());
    3.27
}

/// A BNC socket: where a function generator's cable plugs in.
fn bnc_socket(b: &mut MeshBuilder) -> f32 {
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (side, 0.0));
        lead(b, &[Vec3::new(side, -0.35, 0.0), Vec3::new(side, 0.3, 0.0)]);
    }
    let shell = Material::metal([186, 188, 194], 0.3);
    b.cuboid(Vec3::new(0.0, 1.35, 0.0), Vec3::new(1.45, 1.35, 1.45), &shell);
    // The barrel points straight up, where a cable can reach it.
    b.cylinder(
        Vec3::new(0.0, 2.7, 0.0),
        Vec3::new(0.0, 4.9, 0.0),
        0.98,
        26,
        &shell,
        false,
        false,
    );
    b.ring(Vec3::new(0.0, 4.9, 0.0), Vec3::Y, 0.74, 0.98, 26, &shell);
    b.disc(
        Vec3::new(0.0, 4.6, 0.0),
        Vec3::Y,
        0.74,
        26,
        &Material::new([236, 236, 230], 0.5),
    );
    b.cylinder(
        Vec3::new(0.0, 4.6, 0.0),
        Vec3::new(0.0, 4.86, 0.0),
        0.2,
        12,
        &gold(),
        false,
        true,
    );
    // The two bayonet pins.
    for side in [-1.0f32, 1.0] {
        b.cylinder(
            Vec3::new(0.94 * side, 4.3, 0.0),
            Vec3::new(1.22 * side, 4.3, 0.0),
            0.13,
            10,
            &shell,
            false,
            true,
        );
    }
    b.cuboid(Vec3::new(-2.55, MARK, 0.0), Vec3::new(0.3, 0.001, 0.07), &silk());
    b.cuboid(Vec3::new(-2.55, MARK, 0.0), Vec3::new(0.07, 0.001, 0.3), &silk());
    4.9
}

fn slide_switch(b: &mut MeshBuilder, closed: bool) -> f32 {
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (side, 0.0));
        lead(b, &[Vec3::new(side, -0.35, 0.0), Vec3::new(side, 0.3, 0.0)]);
    }
    let case = Material::metal([182, 184, 190], 0.36);
    b.cuboid(Vec3::new(0.0, 0.8, 0.0), Vec3::new(1.7, 0.8, 0.86), &case);
    b.cuboid(Vec3::new(0.0, 1.602, 0.0), Vec3::new(1.05, 0.004, 0.34), &dark());
    // The handle sits towards the second pin when the switch is closed.
    let position = if closed { 0.5 } else { -0.5 };
    b.cuboid(
        Vec3::new(position, 1.95, 0.0),
        Vec3::new(0.36, 0.42, 0.3),
        &black_plastic(),
    );
    2.37
}

fn push_button(b: &mut MeshBuilder, pressed: bool) -> f32 {
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (1.28 * side, 0.0));
        for depth in [-0.9f32, 0.9] {
            b.cuboid(
                Vec3::new(1.28 * side, 0.2, depth),
                Vec3::new(0.06, 0.5, 0.14),
                &lead_metal(),
            );
        }
    }
    b.cuboid(Vec3::new(0.0, 0.72, 0.0), Vec3::new(1.2, 0.6, 1.2), &black_plastic());
    b.cuboid(
        Vec3::new(0.0, 1.345, 0.0),
        Vec3::new(1.2, 0.025, 1.2),
        &Material::metal([190, 192, 198], 0.35),
    );
    let travel = if pressed { 0.22 } else { 0.0 };
    b.cylinder(
        Vec3::new(0.0, 1.37, 0.0),
        Vec3::new(0.0, 2.05 - travel, 0.0),
        0.68,
        22,
        &Material::new([28, 28, 31], 0.4),
        false,
        true,
    );
    2.05 - travel
}

/// A square trimmer potentiometer; the slot in its dial shows where the wiper is.
fn trimmer(b: &mut MeshBuilder, wiper: f64) -> f32 {
    stub(b, (-2.0, 0.0), (-1.0, 0.0));
    stub(b, (2.0, 0.0), (1.0, 0.0));
    stub(b, (0.0, -2.0), (0.0, -1.0));
    for (x, z) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0)] {
        lead(b, &[Vec3::new(x, -0.35, z), Vec3::new(x, 0.3, z)]);
    }
    let blue = Material::new([28, 92, 196], 0.4);
    b.cuboid(Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.85, 0.85, 1.85), &blue);
    let dial = Material::new([238, 236, 224], 0.5);
    b.cylinder(
        Vec3::new(0.0, 1.85, 0.0),
        Vec3::new(0.0, 2.08, 0.0),
        1.25,
        28,
        &dial,
        false,
        true,
    );
    // The slot turns through 270 degrees from one end of the track to the other.
    let outer = b.transform();
    let angle = ((wiper as f32).clamp(0.0, 1.0) - 0.5) * 270.0_f32.to_radians();
    b.set_transform(outer * Mat4::from_rotation_y(-angle));
    b.cuboid(Vec3::new(0.0, 2.084, 0.0), Vec3::new(0.09, 0.006, 1.0), &dark());
    b.cuboid(
        Vec3::new(0.0, 2.086, -0.8),
        Vec3::new(0.2, 0.006, 0.2),
        &Material::new([228, 60, 40], 0.5),
    );
    b.set_transform(outer);
    2.09
}

/// A small transistor in its TO-92 case. `swapped` puts the upper and lower lead the other
/// way round, as the PNP and P-channel symbols have them.
pub(super) fn to92(b: &mut MeshBuilder, swapped: bool, number: &str) -> f32 {
    let sign = if swapped { -1.0 } else { 1.0 };
    // Schematic pins: the control pin on the left, the other two on the right.
    let holes = [(-0.5, 0.0), (0.5, -0.5 * sign), (0.5, 0.5 * sign)];
    let pins = [(-2.0, 0.0), (1.0, -2.0 * sign), (1.0, 2.0 * sign)];
    let inside = [(0.0, 0.0), (0.0, -0.5 * sign), (0.0, 0.5 * sign)];
    for index in 0..3 {
        stub(b, pins[index], holes[index]);
        lead(
            b,
            &[
                Vec3::new(holes[index].0, -0.35, holes[index].1),
                Vec3::new(holes[index].0, 0.45, holes[index].1),
                Vec3::new(inside[index].0, 1.15, inside[index].1),
            ],
        );
    }
    // A cylinder with one side cut flat.
    let mut outline = vec![(-0.42, -0.86), (-0.42, 0.86)];
    for step in 0..=10 {
        let angle = (115.0 - 230.0 * step as f32 / 10.0).to_radians();
        outline.push((0.02 + 0.95 * angle.cos(), 0.95 * angle.sin()));
    }
    b.prism(&outline, 1.12, 3.0, &black_plastic());
    // The part number, printed on the flat face in two lines as the makers do.
    let outer = b.transform();
    let split = number.len().min(2);
    for (line, height) in [(&number[..split], 2.42), (&number[split..], 1.86)] {
        // Lettering is laid out flat; this stands it up against the face, reading from the
        // outside.
        b.set_transform(
            outer
                * Mat4::from_cols(
                    Vec3::Z.extend(0.0),
                    (-Vec3::X).extend(0.0),
                    (-Vec3::Y).extend(0.0),
                    Vec3::new(-0.42, height, 0.0).extend(1.0),
                )
                * readable(outer),
        );
        silk::print(b, line, 0.0, 0.006, 0.0, 0.36, &marking());
    }
    b.set_transform(outer);
    3.0
}

/// An eight-pin DIP, the usual case of a single op-amp.
pub(super) fn dip8(b: &mut MeshBuilder, number: &str) -> f32 {
    // Symbol pins and the package pins they go to: IN+ to pin 3, IN- to pin 2, OUT to pin 6,
    // V+ to pin 7 and V- to pin 4, as on a 741.
    for (from, to) in [
        ((-3.0, 1.0), (-1.5, 0.5)),
        ((-3.0, -1.0), (-1.5, -0.5)),
        ((3.0, 0.0), (1.5, 0.5)),
        ((0.0, -2.0), (1.5, -0.5)),
        ((0.0, 2.0), (-1.5, 1.5)),
    ] {
        stub(b, from, to);
    }
    let metal = lead_metal();
    for side in [-1.0f32, 1.0] {
        for row in 0..4 {
            let z = -1.5 + row as f32;
            pad(b, 1.5 * side, z, 0.32);
            b.cuboid(Vec3::new(1.5 * side, 0.3, z), Vec3::new(0.05, 0.62, 0.11), &metal);
            b.cuboid(Vec3::new(1.36 * side, 0.92, z), Vec3::new(0.19, 0.05, 0.2), &metal);
        }
    }
    b.cuboid(Vec3::new(0.0, 0.98, 0.0), Vec3::new(1.25, 0.66, 1.85), &black_plastic());
    // The notch and the dot that mark pin 1.
    let mark = Material::new([70, 72, 78], 0.6);
    b.disc(Vec3::new(0.0, 1.642, -1.85), Vec3::Y, 0.36, 16, &mark);
    b.disc(Vec3::new(-0.82, 1.642, -1.42), Vec3::Y, 0.15, 12, &mark);
    // The part number runs along the case, read with pin 1 at the lower left.
    let outer = b.transform();
    b.set_transform(
        outer
            * Mat4::from_cols(
                Vec3::Z.extend(0.0),
                Vec3::Y.extend(0.0),
                (-Vec3::X).extend(0.0),
                Vec3::new(-0.22, 1.642, 0.22).extend(1.0),
            )
            * readable(outer),
    );
    silk::print(b, number, 0.0, 0.004, 0.0, 0.44, &marking());
    b.set_transform(outer);
    1.64
}

/// A small panel meter. Its reading is drawn over it by the view.
fn meter(b: &mut MeshBuilder, voltmeter: bool) -> f32 {
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (side, 0.0));
        lead(b, &[Vec3::new(side, -0.35, 0.0), Vec3::new(side, 0.3, 0.0)]);
    }
    b.cuboid(Vec3::new(0.0, 0.85, 0.0), Vec3::new(2.3, 0.75, 1.25), &black_plastic());
    let glass = if voltmeter {
        Material::new([70, 8, 10], 0.15).emissive(0.5)
    } else {
        Material::new([8, 30, 70], 0.15).emissive(0.5)
    };
    b.cuboid(Vec3::new(0.0, 1.602, 0.0), Vec3::new(2.0, 0.004, 0.95), &glass);
    b.cuboid(Vec3::new(-2.75, MARK, 0.0), Vec3::new(0.3, 0.001, 0.07), &silk());
    b.cuboid(Vec3::new(-2.75, MARK, 0.0), Vec3::new(0.07, 0.001, 0.3), &silk());
    1.61
}

/// A rectangle with rounded corners, as an outline in the horizontal plane.
/// A surface-mount part: a brick between two pads, with a trace from each pad to where the
/// schematic has the pin. Drawn larger than life, as everything on this board is, but the
/// sizes keep their order.
fn chip_part(b: &mut MeshBuilder, kind: &PartKind, chip: crate::doc::Chip) -> f32 {
    use crate::doc::Chip;
    let (long, wide, tall): (f32, f32, f32) = match chip {
        Chip::C0402 => (0.7, 0.36, 0.22),
        Chip::C0603 => (0.95, 0.5, 0.26),
        Chip::C0805 => (1.25, 0.74, 0.3),
        Chip::C1206 => (1.8, 0.92, 0.32),
        Chip::C2512 => (3.0, 1.5, 0.36),
    };
    let half = 0.5 * long;
    let cap = (0.22 * long).min(0.36);
    // Copper: from each pin to a pad under each end.
    for side in [-1.0f32, 1.0] {
        b.ribbon((side * 2.0, 0.0), (side * (half - 0.1), 0.0), 0.26, COPPER, &gold());
        b.ribbon(
            (side * (half - cap), 0.0),
            (side * (half + 0.16), 0.0),
            wide + 0.16,
            COPPER + 0.002,
            &gold(),
        );
    }
    let body = match kind {
        PartKind::Resistor { .. } | PartKind::Diode { .. } | PartKind::Zener { .. } => Material::new([20, 20, 23], 0.55),
        PartKind::Inductor { .. } => Material::new([44, 52, 70], 0.5),
        PartKind::Led { .. } => Material::new([232, 230, 222], 0.45),
        _ => Material::new([182, 146, 100], 0.55),
    };
    let middle = Vec3::new(0.0, 0.5 * tall + 0.01, 0.0);
    b.cuboid(middle, Vec3::new(half - cap, 0.5 * tall - 0.01, 0.5 * wide - 0.01), &body);
    for side in [-1.0f32, 1.0] {
        b.cuboid(
            middle + Vec3::X * side * (half - 0.5 * cap),
            Vec3::new(0.5 * cap, 0.5 * tall, 0.5 * wide),
            &lead_metal(),
        );
    }
    let top = tall + 0.012;
    match kind {
        PartKind::Resistor { ohms, .. } => {
            // Its value, in the three or four figures that are printed on it. The smallest
            // size has no room for them.
            let code = crate::doc::chip_code(*ohms);
            if chip != Chip::C0402 && !code.is_empty() {
                let across = 2.0 * (half - cap) * 0.82;
                let height = (across / silk::width(&code, 1.0)).min(0.62 * wide);
                silk::print(b, &code, 0.0, top, 0.5 * height, height, &marking());
            }
        }
        PartKind::Inductor { .. } => {
            for band in [-0.3f32, 0.0, 0.3] {
                b.cuboid(
                    Vec3::new(band * (half - cap), top, 0.0),
                    Vec3::new(0.04, 0.006, 0.44 * wide),
                    &Material::metal([214, 142, 82], 0.4),
                );
            }
        }
        PartKind::Diode { .. } | PartKind::Zener { .. } => {
            // The band at the cathode's end.
            b.cuboid(
                Vec3::new(0.62 * (half - cap), top, 0.0),
                Vec3::new(0.07, 0.006, 0.5 * wide - 0.02),
                &marking(),
            );
        }
        PartKind::Led { color } => {
            // The lens over the chip, in its colour, and the mark of the cathode.
            b.cuboid(
                Vec3::new(0.0, top + 0.04, 0.0),
                Vec3::new(0.62 * (half - cap), 0.05, 0.36 * wide),
                &Material::linear(color.rgb(), 0.25).emissive(3.2),
            );
            b.cuboid(
                Vec3::new(0.8 * (half - cap), top, 0.0),
                Vec3::new(0.035, 0.006, 0.5 * wide - 0.02),
                &Material::new([40, 150, 80], 0.6),
            );
        }
        _ => {}
    }
    top + 0.1
}

/// A reflective infrared sensor, the TCRT5000: a black case with two windows side by side,
/// the infrared LED behind the clear one and the transistor that light switches on behind
/// the dark one, with a wall between them so that the one cannot see the other directly.
fn ir_pair(b: &mut MeshBuilder) -> f32 {
    for (pin, hole) in [
        ((-2.0, -1.0), (-1.0, -0.55)),
        ((-2.0, 1.0), (-1.0, 0.55)),
        ((2.0, -1.0), (1.0, -0.55)),
        ((2.0, 1.0), (1.0, 0.55)),
    ] {
        stub(b, pin, hole);
        lead(b, &[Vec3::new(hole.0, -0.35, hole.1), Vec3::new(hole.0, 0.5, hole.1)]);
    }
    let case = black_plastic();
    b.prism(&rounded_outline(-1.95, -1.1, 1.95, 1.1, 0.22), 0.16, 1.7, &case);
    // The rim around the two windows, and the wall between them.
    for (x, half) in [(-1.86, 0.09), (1.86, 0.09), (0.0, 0.1)] {
        b.cuboid(Vec3::new(x, 2.0, 0.0), Vec3::new(half, 0.3, 1.1), &case);
    }
    for z in [-1.02f32, 1.02] {
        b.cuboid(Vec3::new(0.0, 2.0, z), Vec3::new(1.95, 0.3, 0.08), &case);
    }
    let clear = Material::new([120, 168, 226], 0.12);
    let dark_lens = Material::new([16, 14, 22], 0.1);
    for (x, lens) in [(-0.95, clear), (0.95, dark_lens)] {
        b.cylinder(Vec3::new(x, 1.7, 0.0), Vec3::new(x, 1.95, 0.0), 0.62, 22, &lens, false, false);
        b.sphere(Vec3::new(x, 1.95, 0.0), 0.62, 22, &lens);
    }
    2.6
}

/// A USB cable that is in its socket: the plug of metal, the grip moulded round it, and a
/// little of the cord, which runs off over the end of the board and down to the bench.
/// `face` is where the opening of the socket is, along the board; `out` the way the cable
/// leaves, -1 towards the first pins and 1 towards the last; `height` the middle of the
/// socket above the bench.
fn usb_cable(b: &mut MeshBuilder, face: f32, out: f32, height: f32) {
    let steel = Material::metal([188, 190, 196], 0.3);
    let grip = Material::new([30, 30, 34], 0.55);
    b.cuboid(Vec3::new(0.0, height, face + out * 0.25), Vec3::new(0.95, 0.2, 0.3), &steel);
    b.cuboid(Vec3::new(0.0, height, face + out * 1.3), Vec3::new(1.15, 0.36, 0.78), &grip);
    b.cylinder(Vec3::new(0.0, height, face + out * 2.0), Vec3::new(0.0, 0.3, face + out * 3.7), 0.2, 12, &grip, false, true);
}

/// An Arduino Nano on its two rows of pins, to the size of the real one: the board, the USB
/// socket at one end, the microcontroller set cornerwise as it is on the real one, the reset
/// button and the two lights. The light on pin 13 is lit by the view, as the program
/// switches it. `usb` is whether its cable is in.
fn nano(b: &mut MeshBuilder, usb: bool) -> f32 {
    let deck = 1.06;
    let top = deck + 0.14;
    let gold = gold();
    for pin in &crate::doc::PINS_BOARD {
        let (x, z) = (pin.x as f32, pin.y as f32);
        if x.abs() < 4.0 {
            // The supply and ground, each a pin of its own at an end of the board.
            let end = if z < 0.0 { -8.05 } else { 6.05 };
            stub(b, (x, z), (x, end));
            b.cuboid(Vec3::new(x, 0.52, end), Vec3::new(0.1, 0.87, 0.1), &gold);
            b.cuboid(Vec3::new(x, 0.55, end), Vec3::new(0.4, 0.5, 0.4), &black_plastic());
            b.ring(Vec3::new(x, top + 0.004, end), Vec3::Y, 0.13, 0.32, 14, &gold);
        } else {
            stub(b, (x, z), (2.9 * x.signum(), z));
            // A pin beyond the two rows of twelve, as VIN is, stands in a piece of
            // plastic of its own.
            if !(-6.0..=5.0).contains(&z) {
                let side = 2.9 * x.signum();
                b.cuboid(Vec3::new(side, 0.55, z), Vec3::new(0.42, 0.5, 0.45), &black_plastic());
                b.cuboid(Vec3::new(side, 0.52, z), Vec3::new(0.1, 0.87, 0.1), &gold);
                b.ring(Vec3::new(side, top + 0.004, z), Vec3::Y, 0.13, 0.32, 14, &gold);
            }
        }
    }
    for side in [-1.0f32, 1.0] {
        // The strip of plastic that holds a row of pins, and the pins through it.
        b.cuboid(Vec3::new(2.9 * side, 0.55, -0.5), Vec3::new(0.42, 0.5, 5.95), &black_plastic());
        for row in 0..12 {
            let z = -6.0 + row as f32;
            b.cuboid(Vec3::new(2.9 * side, 0.52, z), Vec3::new(0.1, 0.87, 0.1), &gold);
            b.ring(Vec3::new(2.9 * side, top + 0.004, z), Vec3::Y, 0.13, 0.32, 14, &gold);
        }
    }
    let mask = Material::new([14, 62, 118], 0.34);
    b.prism(&rounded_outline(-3.5, -8.6, 3.5, 6.6, 0.4), deck, top, &mask);
    // The USB socket, with its opening looking out over the end of the board.
    let steel = Material::metal([188, 190, 196], 0.3);
    b.cuboid(Vec3::new(0.0, top + 0.5, -7.75), Vec3::new(1.3, 0.5, 1.3), &steel);
    b.cuboid(Vec3::new(0.0, top + 0.5, -9.06), Vec3::new(1.05, 0.3, 0.012), &dark());
    if usb {
        usb_cable(b, -9.06, -1.0, top + 0.5);
    }
    // The reset button.
    b.cuboid(Vec3::new(0.0, top + 0.17, -2.7), Vec3::new(0.62, 0.17, 0.62), &steel);
    b.cylinder(
        Vec3::new(0.0, top + 0.34, -2.7),
        Vec3::new(0.0, top + 0.48, -2.7),
        0.32,
        18,
        &Material::new([36, 36, 40], 0.4),
        false,
        true,
    );
    // The crystal that keeps its time: 16 million beats a second.
    b.prism(&rounded_outline(-0.8, 4.3, 0.8, 4.95, 0.3), top, top + 0.3, &steel);
    // The microcontroller, cornerwise, on its four rows of legs.
    let outer = b.transform();
    b.set_transform(outer * Mat4::from_translation(Vec3::new(0.0, 0.0, 1.6)) * Mat4::from_rotation_y(FRAC_PI_2 * 0.5));
    b.cuboid(Vec3::new(0.0, top + 0.035, 0.0), Vec3::new(1.52, 0.035, 1.52), &lead_metal());
    b.cuboid(Vec3::new(0.0, top + 0.17, 0.0), Vec3::new(1.27, 0.17, 1.27), &black_plastic());
    b.disc(Vec3::new(-0.9, top + 0.342, -0.9), Vec3::Y, 0.13, 12, &Material::new([70, 72, 78], 0.6));
    b.set_transform(outer * Mat4::from_translation(Vec3::new(0.0, top + 0.342, 1.6)) * readable(outer));
    silk::print(b, "328P", 0.0, 0.0, 0.2, 0.4, &marking());
    b.set_transform(outer);
    // The two lights, each with its name: the one on pin 13 and the one that says the board
    // has power. A small dark brick stands for the one that is switched by the program;
    // its light is added by the view.
    b.cuboid(Vec3::new(-0.8, top + 0.06, -5.3), Vec3::new(0.28, 0.06, 0.17), &Material::new([62, 52, 28], 0.4));
    b.cuboid(
        Vec3::new(0.8, top + 0.06, -5.3),
        Vec3::new(0.28, 0.06, 0.17),
        &Material::new([40, 220, 130], 0.3).emissive(2.4),
    );
    let ink = silk();
    b.set_transform(outer * Mat4::from_translation(Vec3::new(0.0, top + 0.004, 0.0)) * readable(outer));
    let turned = if outer.determinant() < 0.0 { -1.0 } else { 1.0 };
    silk::print(b, "L", -0.8 * turned, 0.0, -4.45, 0.4, &ink);
    silk::print(b, "ON", 0.8 * turned, 0.0, -4.45, 0.4, &ink);
    // Between the crystal and the ground pin, clear of the name of that pin.
    silk::print(b, "NANO", 0.0, 0.0, 5.52, 0.5, &ink);
    // The name of every pin, beside it.
    let letters = 0.34;
    for pin in &crate::doc::PINS_BOARD {
        let (x, z) = (pin.x as f32, pin.y as f32);
        let reach = 0.5 * silk::width(pin.name, letters);
        if x.abs() < 4.0 {
            let (end, beside) = if z < 0.0 { (-8.05, x - 0.62 - reach) } else { (6.05, x + 0.62 + reach) };
            silk::print(b, pin.name, beside * turned, 0.0, end + 0.5 * letters, letters, &ink);
        } else {
            silk::print(b, pin.name, (2.3 - reach) * x.signum() * turned, 0.0, z + 0.5 * letters, letters, &ink);
        }
    }
    b.set_transform(outer);
    top + 1.0
}

/// Where the light on a board's pin 13 is: across, how high its face is, and along.
pub const NANO_LIGHT: (f32, f32, f32) = (-0.8, 1.33, -5.3);

/// How high the face of the light of a board of the ESP32 family is.
pub const ESP_LIGHT_HEIGHT: f32 = 1.33;
/// How high the cap of each of its two buttons is, and half its size across and along.
pub const ESP_BUTTON_HEIGHT: f32 = 1.525;
pub const ESP_BUTTON_HALF: (f32, f32) = (0.2, 0.14);

/// A board of the ESP32 family on its two rows of pins: the board itself, its USB plug, its
/// chip (bare on the small boards, under a metal can with its aerial on the large one), its
/// two buttons, its light, and the name of every pin beside it. `usb` is whether its cable
/// is in.
fn esp_board(b: &mut MeshBuilder, board: &crate::esp::EspBoard, usb: bool) -> f32 {
    let deck = 1.06;
    let top = deck + 0.14;
    let gold = gold();
    let row = board.row;
    let [x0, z0, x1, z1] = board.body;
    let (first, last) = board.pins.iter().fold((f32::MAX, f32::MIN), |(low, high), pin| (low.min(pin.y as f32), high.max(pin.y as f32)));
    for pin in board.pins {
        let (x, z) = (pin.x as f32, pin.y as f32);
        let side = x.signum();
        if (x.abs() - row).abs() > 0.01 {
            stub(b, (x, z), (row * side, z));
        }
        b.cuboid(Vec3::new(row * side, 0.52, z), Vec3::new(0.1, 0.87, 0.1), &gold);
        b.ring(Vec3::new(row * side, top + 0.004, z), Vec3::Y, 0.13, 0.32, 14, &gold);
    }
    for side in [-1.0f32, 1.0] {
        b.cuboid(Vec3::new(row * side, 0.55, 0.5 * (first + last)), Vec3::new(0.42, 0.5, 0.5 * (last - first) + 0.45), &black_plastic());
    }
    let mask = Material::new([18, 20, 26], 0.38);
    b.prism(&rounded_outline(x0, z0, x1, z1, 0.3), deck, top, &mask);
    let steel = Material::metal([188, 190, 196], 0.3);
    let button = |b: &mut MeshBuilder, x: f32, z: f32| {
        b.cuboid(Vec3::new(x, top + 0.12, z), Vec3::new(0.42, 0.12, 0.34), &steel);
        b.cuboid(Vec3::new(x, top + 0.27, z), Vec3::new(0.2, 0.05, 0.14), &Material::new([36, 36, 40], 0.4));
    };
    let outer = b.transform();
    if board.plug_low {
        // The plug at the end of the last pins, a button on each side of it.
        b.cuboid(Vec3::new(0.0, top + 0.38, z1 - 0.9), Vec3::new(1.5, 0.38, 1.1), &steel);
        b.cuboid(Vec3::new(0.0, top + 0.38, z1 + 0.21), Vec3::new(1.2, 0.22, 0.012), &dark());
        if usb {
            usb_cable(b, z1 + 0.21, 1.0, top + 0.38);
        }
        for (x, z) in board.buttons() {
            button(b, x, z);
        }
        // The module: a metal can, and beyond it the aerial, a track on bare board.
        b.prism(&rounded_outline(-3.5, z0 + 0.2, 3.5, z0 + 9.9, 0.15), top, top + 0.08, &Material::new([14, 15, 19], 0.5));
        b.prism(&rounded_outline(-3.1, z0 + 2.6, 3.1, z0 + 9.6, 0.12), top + 0.08, top + 0.42, &steel);
        let track = Material::metal([196, 160, 70], 0.4);
        for (from, to) in [((-2.8, 1.9), (-2.8, 0.6)), ((-2.8, 0.6), (-1.6, 0.6)), ((-1.6, 0.6), (-1.6, 1.7)), ((-1.6, 1.7), (-0.4, 1.7)), ((-0.4, 1.7), (-0.4, 0.6)), ((-0.4, 0.6), (0.8, 0.6)), ((0.8, 0.6), (0.8, 1.7)), ((0.8, 1.7), (2.0, 1.7)), ((2.0, 1.7), (2.0, 0.6)), ((2.0, 0.6), (2.9, 0.6))] {
            let (ax, az): (f32, f32) = from;
            let (bx, bz): (f32, f32) = to;
            b.cuboid(
                Vec3::new(0.5 * (ax + bx), top + 0.085, z0 + 0.5 * (az + bz)),
                Vec3::new(0.5 * (ax - bx).abs() + 0.07, 0.006, 0.5 * (az - bz).abs() + 0.07),
                &track,
            );
        }
        b.set_transform(outer * Mat4::from_translation(Vec3::new(0.0, top + 0.424, z0 + 6.1)) * readable(outer));
        silk::print(b, "ESP32", 0.0, 0.0, -0.3, 0.7, &marking());
        silk::print(b, "WROOM-32", 0.0, 0.0, 0.75, 0.42, &marking());
        b.set_transform(outer);
    } else {
        // The plug at the end of the first pins.
        b.cuboid(Vec3::new(0.0, top + 0.38, z0 + 0.9), Vec3::new(1.5, 0.38, 1.1), &steel);
        b.cuboid(Vec3::new(0.0, top + 0.38, z0 - 0.21), Vec3::new(1.2, 0.22, 0.012), &dark());
        if usb {
            usb_cable(b, z0 - 0.21, -1.0, top + 0.38);
        }
        // The chip, bare, and its legs' shine around it.
        b.cuboid(Vec3::new(0.0, top + 0.03, 0.35), Vec3::new(1.42, 0.03, 1.42), &lead_metal());
        b.cuboid(Vec3::new(0.0, top + 0.14, 0.35), Vec3::new(1.3, 0.14, 1.3), &black_plastic());
        b.disc(Vec3::new(-0.95, top + 0.282, -0.6), Vec3::Y, 0.11, 12, &Material::new([70, 72, 78], 0.6));
        b.set_transform(outer * Mat4::from_translation(Vec3::new(0.0, top + 0.284, 0.35)) * readable(outer));
        silk::print(b, "ESP32", 0.0, 0.0, -0.1, 0.46, &marking());
        silk::print(b, board.mark, 0.0, 0.0, 0.6, 0.5, &marking());
        b.set_transform(outer);
        for (x, z) in board.buttons() {
            button(b, x, z);
        }
        // The aerial: a small block of ceramic at the far end.
        b.cuboid(Vec3::new(0.0, top + 0.1, z1 - 0.5), Vec3::new(0.9, 0.1, 0.22), &Material::new([196, 122, 110], 0.5));
    }
    // The light, dark: what it shines is added by the view. And the one that says the
    // board has power.
    let (light_x, light_z) = board.light();
    b.cuboid(Vec3::new(light_x, top + 0.06, light_z), Vec3::new(0.28, 0.06, 0.2), &Material::new([52, 56, 66], 0.4));
    b.cuboid(
        Vec3::new(-light_x, top + 0.06, light_z),
        Vec3::new(0.2, 0.06, 0.14),
        &Material::new([230, 60, 50], 0.3).emissive(2.0),
    );
    // The name of every pin, beside it.
    let ink = silk();
    b.set_transform(outer * Mat4::from_translation(Vec3::new(0.0, top + 0.004, 0.0)) * readable(outer));
    let turned = if outer.determinant() < 0.0 { -1.0 } else { 1.0 };
    let letters = 0.3;
    for pin in board.pins {
        let (x, z) = (pin.x as f32, pin.y as f32);
        let reach = 0.5 * silk::width(pin.name, letters);
        silk::print(b, pin.name, (row - 0.62 - reach) * x.signum() * turned, 0.0, z + 0.5 * letters, letters, &ink);
    }
    b.set_transform(outer);
    top + 1.0
}

/// A small OLED display on its four pins: the board, the black glass, and the names of the
/// pins. What the glass shows is added by the view, point by point.
fn oled(b: &mut MeshBuilder) -> f32 {
    let deck = 1.06;
    let top = deck + 0.14;
    let gold = gold();
    for pin in &crate::doc::PINS_OLED {
        let x = pin.x as f32;
        stub(b, (x, pin.y as f32), (x, -2.6));
        b.cuboid(Vec3::new(x, 0.52, -2.6), Vec3::new(0.11, 0.87, 0.11), &gold);
        b.ring(Vec3::new(x, top + 0.004, -2.6), Vec3::Y, 0.14, 0.36, 14, &gold);
    }
    b.cuboid(Vec3::new(0.0, 0.55, -2.6), Vec3::new(3.9, 0.5, 0.42), &black_plastic());
    let mask = Material::new([16, 52, 132], 0.34);
    b.prism(&rounded_outline(-6.6, -3.2, 6.6, 5.0, 0.4), deck, top, &mask);
    // The glass, a little proud of the board, and darker than anything else on it.
    b.cuboid(
        Vec3::new(0.0, top + 0.1, 1.6),
        Vec3::new(6.15, 0.1, 3.15),
        &Material::new([4, 5, 8], 0.06),
    );
    let outer = b.transform();
    b.set_transform(outer * Mat4::from_translation(Vec3::new(0.0, top + 0.004, 0.0)) * readable(outer));
    let turned = if outer.determinant() < 0.0 { -1.0 } else { 1.0 };
    for pin in &crate::doc::PINS_OLED {
        silk::print(b, pin.name, pin.x as f32 * turned, 0.0, -1.66, 0.34, &silk());
    }
    b.set_transform(outer);
    top + 0.25
}

/// How high the lit points of a display are drawn above the board.
pub const OLED_FACE: f32 = 1.412;

/// A chip in a case with two rows of legs. Each of its legs stands where the real one does:
/// a grid step from the next, the rows three steps apart for a small case and six for a
/// large one. A trace goes from where the schematic has the pin to the leg.
pub(super) fn dip(b: &mut MeshBuilder, pins: &[crate::doc::PinDef], label: &str) -> f32 {
    let per_side = pins.len() / 2;
    let row = if pins.len() > 28 { 3.0 } else { 1.5 };
    // On the schematic the legs of a small chip are two grid steps apart, to leave room for
    // their names; in the case they are one.
    let spread = pins.iter().map(|pin| pin.y).max().unwrap_or(0) - pins.iter().map(|pin| pin.y).min().unwrap_or(0);
    let pitch = if spread as usize > per_side { 0.5 } else { 1.0 };
    let middle = 0.5 * (pins.iter().map(|pin| pin.y).max().unwrap_or(0) + pins.iter().map(|pin| pin.y).min().unwrap_or(0)) as f32;
    let metal = lead_metal();
    for pin in pins {
        let side = (pin.x as f32).signum();
        let z = middle + (pin.y as f32 - middle) * pitch;
        stub(b, (pin.x as f32, pin.y as f32), (row * side, z));
        b.cuboid(Vec3::new(row * side, 0.3, z), Vec3::new(0.05, 0.62, 0.11), &metal);
        b.cuboid(Vec3::new((row - 0.14) * side, 0.92, z), Vec3::new(0.19, 0.05, 0.2), &metal);
    }
    let half_long = 0.5 * per_side as f32 + 0.3;
    b.cuboid(Vec3::new(0.0, 0.98, middle), Vec3::new(row - 0.25, 0.66, half_long), &black_plastic());
    // The notch at the end where leg 1 is, and the dot beside it.
    let mark = Material::new([70, 72, 78], 0.6);
    b.disc(Vec3::new(0.0, 1.642, middle - half_long), Vec3::Y, 0.36, 16, &mark);
    b.disc(Vec3::new(-(row - 0.68), 1.642, middle - half_long + 0.43), Vec3::Y, 0.15, 12, &mark);
    // Its number runs along the case, read with leg 1 at the lower left.
    let outer = b.transform();
    b.set_transform(
        outer
            * Mat4::from_cols(
                Vec3::Z.extend(0.0),
                Vec3::Y.extend(0.0),
                (-Vec3::X).extend(0.0),
                Vec3::new(-0.22, 1.642, middle + 0.1).extend(1.0),
            )
            * readable(outer),
    );
    let height = (1.7 * half_long / silk::width(label, 1.0)).min(if row > 2.0 { 0.9 } else { 0.5 });
    silk::print(b, label, 0.0, 0.004, 0.0, height, &marking());
    b.set_transform(outer);
    1.64
}

/// The place of a chip that is away in a programmer's socket: the socket strips it is
/// pulled out of, with nothing in them.
fn dip_place(b: &mut MeshBuilder, pins: &[crate::doc::PinDef]) -> f32 {
    let per_side = pins.len() / 2;
    let row = if pins.len() > 28 { 3.0 } else { 1.5 };
    let spread = pins.iter().map(|pin| pin.y).max().unwrap_or(0) - pins.iter().map(|pin| pin.y).min().unwrap_or(0);
    let pitch = if spread as usize > per_side { 0.5 } else { 1.0 };
    let middle = 0.5 * (pins.iter().map(|pin| pin.y).max().unwrap_or(0) + pins.iter().map(|pin| pin.y).min().unwrap_or(0)) as f32;
    for pin in pins {
        let side = (pin.x as f32).signum();
        let z = middle + (pin.y as f32 - middle) * pitch;
        stub(b, (pin.x as f32, pin.y as f32), (row * side, z));
        b.cuboid(Vec3::new(row * side, 0.34, z), Vec3::new(0.09, 0.02, 0.09), &gold());
    }
    let half_long = 0.5 * per_side as f32 + 0.1;
    for side in [-1.0f32, 1.0] {
        b.cuboid(Vec3::new(row * side, 0.17, middle), Vec3::new(0.26, 0.16, half_long), &black_plastic());
    }
    0.34
}

/// A mikroProg: a pale box with its cable to the computer at one end and its wires at the
/// other.
fn programmer(b: &mut MeshBuilder) -> f32 {
    for pin in &crate::doc::PINS_PROG {
        let (x, z) = (pin.x as f32, pin.y as f32);
        stub(b, (x, z), (4.3, z));
        b.cuboid(Vec3::new(4.3, 0.45, z), Vec3::new(0.1, 0.8, 0.1), &gold());
    }
    b.cuboid(Vec3::new(4.3, 0.5, 0.5), Vec3::new(0.42, 0.45, 3.1), &black_plastic());
    let shell = Material::new([222, 224, 228], 0.45);
    b.prism(&rounded_outline(-4.2, -3.6, 3.9, 4.6, 0.7), 0.12, 1.7, &shell);
    b.cuboid(Vec3::new(-4.4, 0.9, 0.6), Vec3::new(0.5, 0.42, 0.9), &Material::metal([188, 190, 196], 0.3));
    let outer = b.transform();
    b.set_transform(outer * Mat4::from_translation(Vec3::new(0.0, 1.705, 0.5)) * readable(outer));
    silk::print(b, "MIKROPROG", -0.3, 0.0, 0.0, 0.8, &Material::new([40, 44, 52], 0.6));
    silk::print(b, "FOR PIC", -0.3, 0.0, 1.2, 0.48, &Material::new([40, 44, 52], 0.6));
    b.set_transform(outer);
    1.71
}

/// Where the light of a programmer is: across, how high its face is, and along. On a
/// PICkit it is the middle one of its three, the one that says it is at work.
pub const PROGRAMMER_LIGHT: (f32, f32, f32) = (-2.9, 1.66, 1.8);

/// A PICkit 3: a red case, its black label with three lights, and a row of six sockets at
/// the end that goes to the chip.
fn pickit(b: &mut MeshBuilder) -> f32 {
    for pin in &crate::doc::PINS_PROG {
        let (x, z) = (pin.x as f32, pin.y as f32);
        stub(b, (x, z), (4.3, z));
        b.cuboid(Vec3::new(4.3, 0.45, z), Vec3::new(0.1, 0.8, 0.1), &gold());
    }
    b.cuboid(Vec3::new(4.2, 0.6, 0.5), Vec3::new(0.5, 0.42, 3.1), &black_plastic());
    let shell = Material::new([172, 26, 34], 0.28);
    b.prism(&rounded_outline(-4.2, -3.6, 3.8, 4.6, 1.3), 0.12, 1.6, &shell);
    // Its plug for the cable to the computer, and the loop for a strap.
    b.cuboid(Vec3::new(-4.3, 0.85, 0.6), Vec3::new(0.4, 0.3, 0.7), &Material::metal([188, 190, 196], 0.3));
    // The label, and on it the three lights: power, active, status.
    b.prism(&rounded_outline(-3.6, -3.0, 1.4, 4.0, 0.4), 1.6, 1.63, &Material::new([18, 18, 22], 0.5));
    for (z, rgb) in [(0.7f32, [40u8, 200, 120]), (1.8, [60, 110, 220]), (2.9, [40, 200, 120])] {
        b.disc(Vec3::new(-2.9, 1.635, z), Vec3::Y, 0.2, 12, &Material::new(rgb, 0.4).emissive(0.25));
    }
    // The arrow that marks pin 1.
    b.cuboid(Vec3::new(2.6, 1.61, -2.6), Vec3::new(0.32, 0.004, 0.1), &silk());
    let outer = b.transform();
    b.set_transform(outer * Mat4::from_translation(Vec3::new(-1.1, 1.636, -1.6)) * readable(outer));
    silk::print(b, "PICKIT 3", 0.0, 0.0, 0.0, 0.8, &Material::new([236, 236, 240], 0.6));
    b.set_transform(outer);
    1.64
}

/// The programming seat: a red board with a green lever socket, the jumpers beside it and
/// a row of six pins for the PICkit. A chip in the socket sits with its leg 1 in `row`.
fn seat(b: &mut MeshBuilder, chip: Option<(usize, &str)>, row: u8, j1: u8, straps: u8) -> f32 {
    let board = Material::new([150, 34, 40], 0.5);
    b.prism(&rounded_outline(-7.2, -7.3, 7.6, 6.6, 0.3), 0.12, 0.3, &board);
    for pin in &crate::doc::PINS_SEAT {
        let (x, z) = (pin.x as f32, pin.y as f32);
        stub(b, (x, z), (-6.7, z));
        b.cuboid(Vec3::new(-7.3, 0.62, z), Vec3::new(0.7, 0.07, 0.07), &gold());
    }
    b.cuboid(Vec3::new(-6.7, 0.55, 0.5), Vec3::new(0.3, 0.26, 3.0), &black_plastic());
    // The socket, its twenty rows of contacts, and the lever at its head.
    let green = Material::new([0, 138, 116], 0.45);
    b.cuboid(Vec3::new(4.45, 0.95, -0.2), Vec3::new(2.55, 0.65, 6.1), &green);
    let slot = Material::new([8, 60, 52], 0.7);
    let row_z = |row: f32| -5.72 + 0.585 * (row - 1.0);
    for socket_row in 1..=20 {
        let z = row_z(socket_row as f32);
        for x in [3.1f32, 5.8] {
            b.cuboid(Vec3::new(x, 1.605, z), Vec3::new(0.6, 0.004, 0.17), &slot);
        }
    }
    lead(b, &[Vec3::new(6.6, 1.2, -6.3), Vec3::new(7.3, 2.2, -7.0)]);
    b.cuboid(Vec3::new(7.3, 2.25, -7.0), Vec3::new(0.3, 0.3, 0.3), &green);
    // The jumpers: J1 with its three places, and J2 to J7.
    let cap = black_plastic();
    for place in 1..=3u8 {
        let z = -6.3 + 0.62 * f32::from(place);
        for x in [-3.3f32, -2.7] {
            b.cuboid(Vec3::new(x, 0.62, z), Vec3::new(0.06, 0.32, 0.06), &gold());
        }
        if place == j1 {
            b.cuboid(Vec3::new(-3.0, 0.72, z), Vec3::new(0.56, 0.3, 0.24), &cap);
        }
    }
    for jumper in 0..6u8 {
        let z = -3.3 + 0.9 * f32::from(jumper);
        for x in [-4.2f32, -3.6, -3.0] {
            b.cuboid(Vec3::new(x, 0.62, z), Vec3::new(0.06, 0.32, 0.06), &gold());
        }
        let middle = if straps & (1 << jumper) != 0 { -3.9 } else { -3.3 };
        b.cuboid(Vec3::new(middle, 0.72, z), Vec3::new(0.56, 0.3, 0.24), &cap);
    }
    // The chip, its notch towards the lever.
    let mut top = 1.62;
    if let Some((legs, label)) = chip {
        let half = legs / 2;
        let (first, last) = (row_z(f32::from(row)), row_z(f32::from(row) + half as f32 - 1.0));
        let metal = lead_metal();
        for leg_row in 0..half {
            let z = row_z(f32::from(row) + leg_row as f32);
            for side in [-1.0f32, 1.0] {
                b.cuboid(Vec3::new(4.45 + 1.4 * side, 1.9, z), Vec3::new(0.14, 0.05, 0.11), &metal);
                b.cuboid(Vec3::new(4.45 + 1.5 * side, 1.74, z), Vec3::new(0.05, 0.16, 0.09), &metal);
            }
        }
        let middle = 0.5 * (first + last);
        let half_long = 0.5 * (last - first) + 0.34;
        b.cuboid(Vec3::new(4.45, 2.1, middle), Vec3::new(1.25, 0.34, half_long), &black_plastic());
        let mark = Material::new([70, 72, 78], 0.6);
        b.disc(Vec3::new(4.45, 2.442, middle - half_long + 0.05), Vec3::Y, 0.3, 14, &mark);
        let outer = b.transform();
        b.set_transform(
            outer
                * Mat4::from_cols(
                    Vec3::Z.extend(0.0),
                    Vec3::Y.extend(0.0),
                    (-Vec3::X).extend(0.0),
                    Vec3::new(4.3, 2.442, middle + 0.1).extend(1.0),
                )
                * readable(outer),
        );
        let height = (1.6 * half_long / silk::width(label, 1.0)).min(0.6);
        silk::print(b, label, 0.0, 0.004, 0.0, height, &marking());
        b.set_transform(outer);
        top = 2.45;
    }
    top
}

/// A quartz crystal in its low metal can.
fn crystal(b: &mut MeshBuilder) -> f32 {
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (side, 0.0));
        lead(b, &[Vec3::new(side, -0.35, 0.0), Vec3::new(side, 0.3, 0.0)]);
    }
    let can = Material::metal([200, 202, 208], 0.26);
    b.prism(&rounded_outline(-2.15, -0.92, 2.15, 0.92, 0.9), 0.25, 0.32, &can);
    b.prism(&rounded_outline(-2.0, -0.78, 2.0, 0.78, 0.76), 0.3, 1.55, &can);
    1.56
}

/// A buzzer. With legs it is a black drum with a hole in its top; soldered flat it is a
/// low square with its hole in one side.
fn buzzer(b: &mut MeshBuilder, smd: bool) -> f32 {
    let case = black_plastic();
    if smd {
        for side in [-1.0f32, 1.0] {
            b.ribbon((2.0 * side, 0.0), (1.2 * side, 0.0), 0.26, COPPER, &gold());
            b.ribbon((1.0 * side, 0.0), (1.75 * side, 0.0), 1.2, COPPER + 0.002, &gold());
            b.cuboid(Vec3::new(1.55 * side, 0.2, 0.0), Vec3::new(0.14, 0.2, 0.5), &lead_metal());
        }
        b.prism(&rounded_outline(-1.5, -1.5, 1.5, 1.5, 0.3), 0.02, 1.0, &case);
        b.disc(Vec3::new(0.0, 1.004, 0.0), Vec3::Y, 0.34, 16, &dark());
        b.cuboid(Vec3::new(-1.05, 1.004, -1.05), Vec3::new(0.22, 0.004, 0.05), &silk());
        b.cuboid(Vec3::new(-1.05, 1.004, -1.05), Vec3::new(0.05, 0.004, 0.22), &silk());
        return 1.0;
    }
    for side in [-1.0f32, 1.0] {
        stub(b, (2.0 * side, 0.0), (1.4 * side, 0.0));
        lead(b, &[Vec3::new(1.4 * side, -0.35, 0.0), Vec3::new(1.4 * side, 0.3, 0.0)]);
    }
    b.cylinder(Vec3::new(0.0, 0.15, 0.0), Vec3::new(0.0, 2.3, 0.0), 2.05, 36, &case, true, true);
    b.disc(Vec3::new(0.0, 2.304, 0.0), Vec3::Y, 0.42, 18, &dark());
    // The plus sign moulded into its top, on the side of the longer leg.
    b.cuboid(Vec3::new(-1.3, 2.304, 0.0), Vec3::new(0.3, 0.004, 0.07), &silk());
    b.cuboid(Vec3::new(-1.3, 2.304, 0.0), Vec3::new(0.07, 0.004, 0.3), &silk());
    2.3
}

pub(super) fn rounded_outline(x0: f32, z0: f32, x1: f32, z1: f32, radius: f32) -> Vec<(f32, f32)> {
    let corners = [
        (x1 - radius, z1 - radius, 0.0),
        (x0 + radius, z1 - radius, 90.0),
        (x0 + radius, z0 + radius, 180.0),
        (x1 - radius, z0 + radius, 270.0),
    ];
    let mut outline = Vec::new();
    for (cx, cz, start) in corners {
        for step in 0..=6 {
            let angle = (start + 15.0 * step as f32).to_radians();
            outline.push((cx + radius * angle.cos(), cz + radius * angle.sin()));
        }
    }
    outline
}

/// Builds everything that does not change from frame to frame.
pub fn build(doc: &Doc) -> Scene {
    let mut b = MeshBuilder::new();
    let bounds = doc.bounds().unwrap_or([-6.0, -4.0, 6.0, 4.0]);
    let margin = 3.2;
    let board = [
        bounds[0] - margin,
        bounds[1] - margin,
        bounds[2] + margin,
        bounds[3] + margin,
    ];

    // The desk.
    b.set_part(PART_DESK);
    let (cx, cz) = (0.5 * (board[0] + board[2]), 0.5 * (board[1] + board[3]));
    let reach = 600.0;
    b.quad(
        [
            Vec3::new(cx - reach, -BOARD_THICKNESS, cz - reach),
            Vec3::new(cx + reach, -BOARD_THICKNESS, cz - reach),
            Vec3::new(cx + reach, -BOARD_THICKNESS, cz + reach),
            Vec3::new(cx - reach, -BOARD_THICKNESS, cz + reach),
        ],
        Vec3::Y,
        &Material::new([24, 24, 27], 0.84),
    );

    // The board: glass-fibre with a navy solder mask.
    b.set_part(PART_NONE);
    let outline = rounded_outline(board[0], board[1], board[2], board[3], 1.3);
    b.prism(
        &outline,
        -BOARD_THICKNESS + 0.02,
        -0.03,
        &Material::new([164, 146, 92], 0.7),
    );
    b.prism(&outline, -0.03, 0.0, &Material::new([11, 43, 82], 0.36));
    // The maker's mark in a corner, as boards have: dash, dot, dash, and the name.
    let ink = silk();
    let (mark_x, mark_z) = (board[0] + 3.6, board[3] - 0.95);
    for start in [-1.35f32, 0.45] {
        b.ribbon((mark_x + start + 0.15, mark_z - 1.05), (mark_x + start + 0.75, mark_z - 1.05), 0.3, MARK, &ink);
        for end in [0.15f32, 0.75] {
            b.disc(Vec3::new(mark_x + start + end, MARK, mark_z - 1.05), Vec3::Y, 0.15, 10, &ink);
        }
    }
    b.disc(Vec3::new(mark_x, MARK, mark_z - 1.05), Vec3::Y, 0.17, 12, &Material::new([255, 178, 36], 0.6));
    silk::print(&mut b, "KISLAP", mark_x, MARK, mark_z, 0.5, &ink);

    let holes = [
        (board[0] + 1.3, board[1] + 1.3),
        (board[2] - 1.3, board[1] + 1.3),
        (board[0] + 1.3, board[3] - 1.3),
        (board[2] - 1.3, board[3] - 1.3),
    ];
    for (x, z) in holes {
        b.ring(Vec3::new(x, PAD, z), Vec3::Y, 0.55, 0.92, 24, &gold());
        b.disc(Vec3::new(x, PAD, z), Vec3::Y, 0.55, 20, &dark());
    }

    // A pad wherever the schematic has a pin.
    let mut pins: Vec<crate::doc::P> = doc
        .parts
        .iter()
        .flat_map(|part| part.pin_positions())
        .collect();
    pins.sort();
    pins.dedup();
    for pin in &pins {
        pad(&mut b, pin.x as f32, pin.y as f32, 0.4);
    }

    let mut slots = Vec::new();
    let mut footprints: Vec<Area> = Vec::new();
    for part in &doc.parts {
        let slot_index = slots.len() + 1;
        b.set_part(if slot_index <= MAX_PARTS {
            slot_index
        } else {
            PART_NONE
        });
        b.set_transform(placement(part));
        let mut light = None;
        let chip = part.chip.filter(|_| part.kind.takes_chip());
        let (top, radius) = match &part.kind {
            _ if chip.is_some() => {
                let top = chip_part(&mut b, &part.kind, chip.unwrap_or(crate::doc::Chip::C0805));
                if let PartKind::Led { color } = &part.kind {
                    let center = placement(part).transform_point3(Vec3::new(0.0, top + 0.4, 0.0));
                    light = Some((center, color.rgb()));
                }
                (top, 1.3)
            }
            PartKind::Ground => {
                // A ground point is copper only: three bars, like its symbol.
                for (bar, half) in [(0.75, 0.6), (1.05, 0.4), (1.35, 0.2)] {
                    b.cuboid(Vec3::new(0.0, MARK, bar), Vec3::new(half, 0.001, 0.07), &silk());
                }
                b.cuboid(Vec3::new(0.0, MARK, 0.375), Vec3::new(0.05, 0.001, 0.375), &silk());
                (0.1, 0.9)
            }
            PartKind::Label { .. } => {
                // Where a wire goes under the board, to come up again at another label of
                // its name: a ring of copper round a hole.
                b.ring(Vec3::new(0.0, MARK, 0.0), Vec3::Y, 0.15, 0.36, 20, &gold());
                b.disc(Vec3::new(0.0, MARK + 0.001, 0.0), Vec3::Y, 0.15, 16, &dark());
                (0.1, 0.5)
            }
            PartKind::Battery { .. } => (terminal_block(&mut b), 2.3),
            PartKind::FunctionGen { .. } => (bnc_socket(&mut b), 2.2),
            PartKind::Resistor { ohms, watts, make } => (resistor(&mut b, *ohms, *watts, *make), 1.9),
            PartKind::Capacitor { farads, polarized, make, .. } => (capacitor(&mut b, *farads, *polarized, *make), 1.7),
            PartKind::VarCap { turn, .. } => (variable_capacitor(&mut b, *turn), 2.3),
            PartKind::Sensor { sense, .. } => (sensor(&mut b, *sense), 1.6),
            PartKind::Inductor { make, .. } => (coil(&mut b, *make), 1.8),
            PartKind::Diode { .. } | PartKind::Zener { .. } => (diode(&mut b, &part.kind), 1.8),
            PartKind::Led { color } => {
                let top = led(&mut b, color.rgb());
                let center = placement(part).transform_point3(Vec3::new(0.0, 2.6, 0.0));
                light = Some((center, color.rgb()));
                (top, 1.5)
            }
            PartKind::Switch { closed } => (slide_switch(&mut b, *closed), 1.9),
            PartKind::PushButton { pressed } => (push_button(&mut b, *pressed), 1.7),
            PartKind::Potentiometer { wiper, .. } => (trimmer(&mut b, *wiper), 2.3),
            PartKind::Npn { .. }
            | PartKind::Nmos { .. }
            | PartKind::Pnp { .. }
            | PartKind::Pmos { .. } => {
                // The upper and the lower lead change places for PNP and P-channel parts,
                // as their symbols have them.
                let swapped = matches!(part.kind, PartKind::Pnp { .. } | PartKind::Pmos { .. });
                let number = part.kind.part_number().unwrap_or("");
                match part.kind.case() {
                    Some(Case::To220) => (to220(&mut b, swapped, number), 2.4),
                    Some(Case::Sot23) => (sot23(&mut b, swapped), 1.2),
                    _ => (to92(&mut b, swapped, number), 1.5),
                }
            }
            PartKind::OpAmp { model } => (dip8(&mut b, model.name()), 2.6),
            PartKind::Voltmeter => (meter(&mut b, true), 2.5),
            PartKind::Ammeter => (meter(&mut b, false), 2.5),
            PartKind::IrPair { .. } => (ir_pair(&mut b), 2.0),
            PartKind::Tiny { .. } => (dip(&mut b, part.kind.pins(), "ATTINY85"), 2.2),
            // A chip that is in a programmer's socket has left its place empty.
            PartKind::Pic { away: true, .. } => (dip_place(&mut b, part.kind.pins()), 3.2),
            PartKind::Pic { model, .. } => (dip(&mut b, part.kind.pins(), model.name()), 3.2),
            PartKind::Programmer { tool: crate::doc::ProgTool::Pickit3, .. } => (pickit(&mut b), 4.0),
            PartKind::Programmer { .. } => (programmer(&mut b), 4.0),
            PartKind::Seat { chip, row, j1, straps } => {
                let held = chip.map(|(_, model)| (model.kind().legs().len(), model.name()));
                (seat(&mut b, held, *row, *j1, *straps), 6.0)
            }
            PartKind::Crystal { .. } => (crystal(&mut b), 1.9),
            PartKind::Buzzer { smd, .. } => (buzzer(&mut b, *smd), if *smd { 1.6 } else { 2.1 }),
            PartKind::Board { usb, .. } => (nano(&mut b, *usb), 3.4),
            PartKind::Esp { board, usb, .. } => (esp_board(&mut b, crate::esp::board(board), *usb), 3.4),
            PartKind::Oled => (oled(&mut b), 4.2),
            PartKind::Unit { number, .. } => {
                let (top, radius, lamp) = super::units::body(&mut b, crate::units::def(number));
                if let Some((at, colour)) = lamp {
                    light = Some((placement(part).transform_point3(at), colour));
                }
                (top, radius)
            }
        };
        // Its name, printed in front of it. How far in front depends on which way it lies.
        let (half_x, half_z) = match &part.kind {
            PartKind::Ground => (0.0, 0.0),
            PartKind::Label { .. } => (0.5, 0.5),
            PartKind::Resistor { .. } | PartKind::Diode { .. } | PartKind::Zener { .. } => (2.1, 0.6),
            PartKind::Capacitor { polarized: false, .. } => (2.1, 0.5),
            PartKind::Capacitor { .. } | PartKind::Led { .. } => (2.1, 1.25),
            PartKind::Switch { .. } => (2.1, 1.0),
            PartKind::PushButton { .. } | PartKind::Inductor { .. } | PartKind::Voltmeter | PartKind::Ammeter => (2.4, 1.45),
            PartKind::Battery { .. } | PartKind::FunctionGen { .. } => (2.1, 1.7),
            PartKind::OpAmp { .. } => (3.1, 2.1),
            PartKind::IrPair { .. } => (2.3, 1.5),
            PartKind::Tiny { .. } => (4.3, 4.0),
            PartKind::Pic { model: crate::doc::PicModel::P16F877A, .. } => (6.3, 11.0),
            PartKind::Pic { .. } => (5.3, 5.2),
            PartKind::Programmer { .. } => (5.3, 4.4),
            PartKind::Seat { .. } => (8.3, 7.4),
            PartKind::Crystal { .. } => (2.3, 1.1),
            PartKind::Buzzer { .. } => (2.3, 2.2),
            PartKind::Board { .. } => (5.3, 10.2),
            PartKind::Esp { board, .. } => {
                let [x0, z0, x1, z1] = crate::esp::board(board).body;
                (x1.max(-x0).max(5.0) + 0.3, z1.max(-z0) + 0.4)
            }
            PartKind::Oled => (6.9, 5.3),
            PartKind::Unit { number, .. } => super::units::footprint(crate::units::def(number)),
            _ => (2.1, 2.1),
        };
        let (x, z) = (part.pos.x as f32, part.pos.y as f32);
        footprints.push(if part.kind == PartKind::Ground {
            // The three bars of the symbol, wherever the rotation has put them.
            let (ax, az) = part.place(-0.75, 0.0);
            let (bx, bz) = part.place(0.75, 1.5);
            [ax.min(bx), az.min(bz), ax.max(bx), az.max(bz)]
        } else if part.rot % 2 == 0 {
            [x - half_x, z - half_z, x + half_x, z + half_z]
        } else {
            [x - half_z, z - half_x, x + half_z, z + half_x]
        });
        // A module is a slab, not a ball: it is pointed at anywhere over its board.
        let slab = matches!(
            part.kind,
            PartKind::Board { .. } | PartKind::Esp { .. } | PartKind::Oled | PartKind::Pic { .. } | PartKind::Programmer { .. } | PartKind::Seat { .. }
        )
        .then(|| {
            let [x0, z0, x1, z1] = part.kind.body_rect();
            let (ax, az) = part.place(x0, z0);
            let (bx, bz) = part.place(x1, z1);
            [ax.min(bx), az.min(bz), ax.max(bx), az.max(bz)]
        });
        slots.push(PartSlot {
            id: part.id,
            base: Vec3::new(part.pos.x as f32, 0.0, part.pos.y as f32),
            top,
            radius,
            light,
            footprint: if top > 0.5 && slab.is_none() { half_x.min(half_z).max(0.8) + 0.5 } else { 0.0 },
            slab,
        });
    }
    b.set_transform(Mat4::IDENTITY);
    b.set_part(PART_NONE);

    // The names of the parts, each printed where there is room for it: not over another
    // part, a pad, a trace or a name that is already there.
    let mut obstacles: Vec<(Area, f32)> = footprints.iter().map(|area| (*area, 3.0)).collect();
    obstacles.push(([mark_x - 1.5, mark_z - 1.45, mark_x + 1.5, mark_z + 0.1], 3.0));
    obstacles.extend(holes.iter().map(|&(x, z)| ([x - 1.0, z - 1.0, x + 1.0, z + 1.0], 3.0)));
    obstacles.extend(pins.iter().map(|pin| {
        let (x, z) = (pin.x as f32, pin.y as f32);
        ([x - 0.42, z - 0.42, x + 0.42, z + 0.42], 2.0)
    }));
    for wire in &doc.wires {
        let (ax, az, bx, bz) = (wire.a.x as f32, wire.a.y as f32, wire.b.x as f32, wire.b.y as f32);
        // A slanted wire is covered by a row of small squares.
        let pieces = if wire.a.x == wire.b.x || wire.a.y == wire.b.y {
            1
        } else {
            ((bx - ax).abs().max((bz - az).abs()) * 2.0).ceil() as usize
        };
        for piece in 0..pieces {
            let (from, to) = (piece as f32 / pieces as f32, (piece + 1) as f32 / pieces as f32);
            let (x0, z0) = (ax + (bx - ax) * from, az + (bz - az) * from);
            let (x1, z1) = (ax + (bx - ax) * to, az + (bz - az) * to);
            obstacles.push((
                [x0.min(x1) - 0.2, z0.min(z1) - 0.2, x0.max(x1) + 0.2, z0.max(z1) + 0.2],
                1.5,
            ));
        }
    }
    // A label is printed with the name it gives its wire, right beside its hole, on the
    // side its flag points to on the schematic: five of them in a row stay five lines.
    // They are there first, so that the names of the parts keep clear of them.
    let label_area = |part: &Part| -> Option<Area> {
        let PartKind::Label { name } = &part.kind else {
            return None;
        };
        let wide = silk::width(name.trim(), NAME_HEIGHT);
        let (x, z) = (part.pos.x as f32, part.pos.y as f32);
        let (ahead_x, ahead_z) = part.place(1.0, 0.0);
        let (dx, dz) = (ahead_x - x, ahead_z - z);
        Some(if dx.abs() > dz.abs() {
            let near = x + 0.6 * dx.signum();
            let far = near + wide * dx.signum();
            [near.min(far), z - 0.5 * NAME_HEIGHT, near.max(far), z + 0.5 * NAME_HEIGHT]
        } else {
            let near = z + 0.55 * dz.signum();
            let far = near + NAME_HEIGHT * dz.signum();
            [x - 0.5 * wide, near.min(far), x + 0.5 * wide, near.max(far)]
        })
    };
    obstacles.extend(doc.parts.iter().filter_map(label_area).map(|area| (area, 3.0)));
    let mut names = Vec::new();
    for (part, footprint) in doc.parts.iter().zip(&footprints) {
        if part.kind == PartKind::Ground {
            names.push(None);
            continue;
        }
        if let (Some(area), PartKind::Label { name }) = (label_area(part), &part.kind) {
            silk::print(&mut b, name.trim(), 0.5 * (area[0] + area[2]), MARK, area[3], NAME_HEIGHT, &ink);
            names.push(Some(area));
            continue;
        }
        let printed = part.name.as_str();
        let size = (silk::width(printed, NAME_HEIGHT), NAME_HEIGHT);
        let area = name_place(footprint, size, &obstacles, &board);
        silk::print(
            &mut b,
            printed,
            0.5 * (area[0] + area[2]),
            MARK,
            area[3],
            NAME_HEIGHT,
            &ink,
        );
        obstacles.push((area, 3.0));
        names.push(Some(area));
    }

    Scene {
        mesh: b,
        slots,
        board,
        names,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::examples::EXAMPLES;

    #[test]
    fn every_example_becomes_a_scene_that_sits_on_its_board() {
        for example in &EXAMPLES {
            let doc = (example.build)();
            let scene = build(&doc);
            assert_eq!(scene.slots.len(), doc.parts.len(), "{}", example.id);
            assert!(!scene.mesh.opaque.is_empty());
            assert_eq!(scene.mesh.opaque.len() % 3, 0);
            for vertex in &scene.mesh.vertices {
                assert!(vertex.pos.iter().all(|value| value.is_finite()), "{}", example.id);
                assert!(vertex.normal.iter().all(|value| value.is_finite()));
                let length: f32 = vertex.normal.iter().map(|value| value * value).sum();
                assert!((length - 1.0).abs() < 1e-3, "{}: normal length {length}", example.id);
                // Nothing reaches below the desk.
                assert!(vertex.pos[1] >= -BOARD_THICKNESS - 1e-3, "{}", example.id);
            }
            let count = scene.mesh.vertices.len() as u32;
            assert!(scene.mesh.opaque.iter().all(|&index| index < count));
            assert!(scene.mesh.transparent.iter().all(|&index| index < count));
            // Every part stands inside the outline of the board.
            for slot in &scene.slots {
                assert!(slot.base.x > scene.board[0] && slot.base.x < scene.board[2]);
                assert!(slot.base.z > scene.board[1] && slot.base.z < scene.board[3]);
            }
        }
    }

    #[test]
    fn names_are_printed_clear_of_the_parts_and_of_each_other() {
        for example in &EXAMPLES {
            let doc = (example.build)();
            let scene = build(&doc);
            assert_eq!(scene.names.len(), doc.parts.len());
            let names: Vec<(usize, Area)> = scene
                .names
                .iter()
                .enumerate()
                .filter_map(|(index, area)| area.map(|area| (index, area)))
                .collect();
            for (index, area) in &names {
                let name = &doc.parts[*index].name;
                // On the board, and of the size of the lettering.
                assert!(area[0] > scene.board[0] && area[2] < scene.board[2], "{}: {name}", example.id);
                assert!(area[1] > scene.board[1] && area[3] < scene.board[3], "{}: {name}", example.id);
                assert!((area[3] - area[1] - NAME_HEIGHT).abs() < 1e-4);
                for (other, placed) in &names {
                    if other != index {
                        assert!(
                            !overlap(area, placed),
                            "{}: {name} is printed over {}",
                            example.id,
                            doc.parts[*other].name
                        );
                    }
                }
            }
        }
        // With nothing in the way a name goes in front of its part, centred.
        let board = [-10.0, -10.0, 10.0, 10.0];
        let area = name_place(&[-2.0, -1.0, 2.0, 1.0], (1.0, 0.6), &[], &board);
        assert!(area[1] > 1.0 && (0.5 * (area[0] + area[2])).abs() < 1e-5);
        // With a part standing there, it goes behind instead.
        let blocked = [([-3.0, 1.2, 3.0, 3.0], 3.0)];
        let area = name_place(&[-2.0, -1.0, 2.0, 1.0], (1.0, 0.6), &blocked, &board);
        assert!(area[3] < -1.0);
    }

    #[test]
    fn a_rotated_part_keeps_its_pads_under_its_schematic_pins() {
        let mut doc = Doc::default();
        doc.add_part(
            PartKind::Resistor {
                ohms: 1000.0,
                watts: 0.25,
                make: Default::default(),
            },
            crate::doc::P::new(4, 6),
            1,
            false,
        );
        let part = &doc.parts[0];
        let matrix = placement(part);
        for (index, pin) in part.pin_positions().iter().enumerate() {
            let local = &part.kind.pins()[index];
            let placed = matrix.transform_point3(Vec3::new(local.x as f32, 0.0, local.y as f32));
            assert!((placed.x - pin.x as f32).abs() < 1e-5);
            assert!((placed.z - pin.y as f32).abs() < 1e-5);
        }
    }
}
