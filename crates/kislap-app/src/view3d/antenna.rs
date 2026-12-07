//! The radio bench in space: the board with the radio on it, the matching parts as the little
//! chips they are, the cable, the antenna as a thing, and where its power goes.
//!
//! Nothing here is to scale. A chip antenna is three millimetres long and the wave it sends
//! twelve centimetres; drawn truly, one of the two could not be seen. What is true is what
//! the picture is for: the order of the parts, the shape of each antenna, the directions it
//! favours, and that a bad match sends less out and more back.

use super::mesh::{Material, MeshBuilder, PART_DESK, PART_NONE, PART_WIRE};
use super::parts::{gold, rounded_outline, BOARD_THICKNESS, COPPER};
use super::render::Globals;
use super::{linear, silk, smooth, Camera, FOV};
use crate::app::App;
use crate::doc::AMBIENT_C;
use crate::radio::{self, Setup};
use crate::rf::{Element, Shape as Kind, CABLES};
use crate::theme;
use eframe::egui_wgpu::wgpu;
use egui::{Align2, Color32, Pos2, Rect, RichText, Sense, Stroke, Ui};
use glam::{Mat4, Vec3, Vec4};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Half the width of a board.
const BOARD_HALF: f32 = 3.0;
/// From one part on the trace to the next.
const PITCH: f32 = 2.1;
/// One wavelength, as the scene draws it. The wire antennas are cut to it.
const WAVE: f32 = 13.0;
/// How high ink and bare patches lie above the solder mask.
const INK: f32 = 0.018;
/// Where the radio's chip sits on its board.
const CHIP_X: f32 = 2.7;
/// How high an antenna on a mast is.
const MAST: f32 = 5.6;
/// The part index of everything that stands up: it rises when the view opens.
const STANDING: usize = 1;
/// The part index of the cloud and its outlines.
const CLOUD: usize = 2;
/// How far out the antenna that sends the same all round would reach, as the cloud draws it.
const REACH: f32 = 2.6;

/// How an antenna shares its power out among the directions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pattern {
    /// It sends nothing: a test load.
    None,
    /// A half-wave of wire along `axis`: a ring round the wire, nothing off its ends.
    Dipole { axis: Vec3 },
    /// A quarter-wave standing on a ground: the upper half of that ring.
    Whip,
    /// A Yagi-Uda looking along x: one lobe ahead, a little one behind.
    Beam { sharp: f32 },
    /// An antenna much shorter than its wave, along `axis`: nearly all round, with two
    /// soft spots.
    Small { axis: Vec3 },
}

impl Pattern {
    /// How strongly it sends in a direction, from 0 to 1 in its best one.
    pub fn strength(&self, direction: Vec3) -> f32 {
        let ring = |along: f32| {
            let across = (1.0 - along * along).max(0.0).sqrt();
            if across < 1e-3 {
                0.0
            } else {
                ((FRAC_PI_2 * along).cos() / across).abs()
            }
        };
        match *self {
            Pattern::None => 0.0,
            Pattern::Dipole { axis } => ring(direction.dot(axis).clamp(-1.0, 1.0)),
            Pattern::Whip => {
                if direction.y < 0.0 {
                    0.0
                } else {
                    ring(direction.y.min(1.0))
                }
            }
            Pattern::Beam { sharp } => {
                let lobe = (0.5 * (1.0 + direction.x)).max(0.0).powf(sharp);
                let back = 0.2 * (0.5 * (1.0 - direction.x)).max(0.0).powf(5.0);
                // Its elements lie along z, and send little off their own ends.
                let elements = 0.3 + 0.7 * (1.0 - direction.z * direction.z).max(0.0).sqrt();
                (lobe + back) * elements
            }
            Pattern::Small { axis } => {
                let along = direction.dot(axis);
                (0.18 + 0.82 * (1.0 - along * along).max(0.0)).sqrt()
            }
        }
    }
}

/// A few words that hang over a thing in the scene.
pub struct Label {
    pub at: Vec3,
    pub title: String,
    pub detail: String,
}

/// What was built, for what moves over it and is written on it.
pub struct Stage {
    /// The way the power takes from the radio to the antenna.
    pub path: Vec<Vec3>,
    /// Where the antenna sends from.
    pub centre: Vec3,
    pub pattern: Pattern,
    pub labels: Vec<Label>,
    /// What the camera must keep in the picture.
    pub keep: Vec<Vec3>,
    /// Where things stand on a board, for the shade under them.
    pub spots: Vec<[f32; 4]>,
}

/// The bench in space, and what it remembers between frames.
pub struct Space {
    built: Option<u64>,
    stage: Option<Stage>,
    camera: Camera,
    framed: bool,
    waves: MeshBuilder,
}

impl Default for Space {
    fn default() -> Self {
        Self {
            built: None,
            stage: None,
            camera: Camera {
                target: Vec3::ZERO,
                yaw: -0.92,
                pitch: 0.4,
                distance: 60.0,
            },
            framed: false,
            waves: MeshBuilder::new(),
        }
    }
}

impl Space {
    /// The board of the circuit has been put in the renderer: this scene must be built again
    /// before it is shown.
    pub fn forget(&mut self) {
        self.built = None;
    }
}

fn silver() -> Material {
    Material::metal([206, 209, 215], 0.3)
}

fn aluminium() -> Material {
    Material::metal([186, 190, 198], 0.42)
}

fn black() -> Material {
    Material::new([22, 22, 25], 0.5)
}

fn ink() -> Material {
    Material::new([226, 230, 236], 0.85)
}

/// A length as it is said: 3.1 mm, 16.4 cm, 1.64 m.
pub fn length(metres: f64) -> String {
    if metres >= 0.9995 {
        format!("{metres:.2} m")
    } else if metres >= 0.00995 {
        format!("{:.1} cm", metres * 100.0)
    } else {
        format!("{:.1} mm", metres * 1000.0)
    }
}

/// A smooth run from `from` to `to`, leaving towards `leave` and arriving from `arrive`.
fn curve(from: Vec3, leave: Vec3, arrive: Vec3, to: Vec3, steps: usize) -> Vec<Vec3> {
    (0..=steps)
        .map(|step| {
            let t = step as f32 / steps as f32;
            let u = 1.0 - t;
            from * (u * u * u) + leave * (3.0 * u * u * t) + arrive * (3.0 * u * t * t) + to * (t * t * t)
        })
        .collect()
}

/// A board from `x0` to `x1`, with a strip of bare glass-fibre at its far end where an antenna
/// on the board needs the copper kept away.
fn board(b: &mut MeshBuilder, x0: f32, x1: f32, bare_from: Option<f32>) {
    b.set_part(PART_NONE);
    let outline = rounded_outline(x0, -BOARD_HALF, x1, BOARD_HALF, 0.5);
    b.prism(&outline, -BOARD_THICKNESS + 0.02, -0.03, &Material::new([164, 146, 92], 0.7));
    b.prism(&outline, -0.03, 0.0, &Material::new([11, 43, 82], 0.36));
    if let Some(from) = bare_from {
        let patch = rounded_outline(from, -BOARD_HALF + 0.12, x1 - 0.12, BOARD_HALF - 0.12, 0.35);
        b.prism(&patch, 0.0, 0.006, &Material::new([186, 170, 116], 0.75));
    }
}

/// A part as it is soldered to a board: a little brick with a metal cap at each end. A coil is
/// dark and wound; a capacitor is the colour of clay.
fn smd(b: &mut MeshBuilder, x: f32, z: f32, along_x: bool, coil: bool) {
    b.set_part(STANDING);
    let turn = |half: Vec3| if along_x { half } else { Vec3::new(half.z, half.y, half.x) };
    let offset = |along: f32| if along_x { Vec3::new(along, 0.0, 0.0) } else { Vec3::new(0.0, 0.0, along) };
    let centre = Vec3::new(x, 0.2, z);
    let body = if coil {
        Material::new([44, 52, 70], 0.5)
    } else {
        Material::new([182, 146, 100], 0.55)
    };
    b.cuboid(centre, turn(Vec3::new(0.34, 0.19, 0.3)), &body);
    for side in [-1.0f32, 1.0] {
        b.cuboid(centre + offset(side * 0.42), turn(Vec3::new(0.12, 0.2, 0.31)), &silver());
    }
    if coil {
        // The winding shows through the top.
        for band in [-0.18f32, 0.0, 0.18] {
            b.cuboid(
                centre + offset(band) + Vec3::Y * 0.19,
                turn(Vec3::new(0.035, 0.012, 0.26)),
                &Material::metal([214, 142, 82], 0.4),
            );
        }
    }
}

/// A trace along x with the parts of a chain on it, from `x` on. Returns where it ends.
fn strip(b: &mut MeshBuilder, parts: &[(usize, Element)], x: f32, stage: &mut Stage) -> f32 {
    let copper = gold();
    let mut at = x;
    for (_, element) in parts {
        let middle = at + 0.5 * PITCH;
        let coil = matches!(element, Element::SeriesL(_) | Element::ShuntL(_));
        b.set_part(PART_NONE);
        match element {
            Element::SeriesL(_) | Element::SeriesC(_) => {
                // The trace is cut, and the part bridges the cut.
                b.ribbon((at, 0.0), (middle - 0.3, 0.0), 0.34, COPPER, &copper);
                b.ribbon((middle + 0.3, 0.0), (at + PITCH, 0.0), 0.34, COPPER, &copper);
                for side in [-1.0f32, 1.0] {
                    b.ribbon((middle + side * 0.26, 0.0), (middle + side * 0.62, 0.0), 0.74, COPPER + 0.002, &copper);
                }
                smd(b, middle, 0.0, true, coil);
                stage.spots.push([middle, 0.0, 0.7, 0.4]);
                stage.labels.push(Label {
                    at: Vec3::new(middle, 0.45, 0.0),
                    title: element.name().to_owned(),
                    detail: radio::size_text(element),
                });
            }
            _ => {
                // The trace goes on, and the part hangs from it to a hole that goes through
                // to the ground on the other side.
                b.ribbon((at, 0.0), (at + PITCH, 0.0), 0.34, COPPER, &copper);
                b.ribbon((middle, 0.0), (middle, 0.62), 0.34, COPPER, &copper);
                for pad in [0.56f32, 1.4] {
                    b.ribbon((middle, pad - 0.2), (middle, pad + 0.2), 0.74, COPPER + 0.002, &copper);
                }
                b.ribbon((middle, 1.4), (middle, 2.0), 0.34, COPPER, &copper);
                b.ring(Vec3::new(middle, COPPER + 0.004, 2.05), Vec3::Y, 0.11, 0.3, 16, &copper);
                b.disc(Vec3::new(middle, COPPER + 0.004, 2.05), Vec3::Y, 0.11, 10, &Material::new([5, 7, 10], 0.9));
                // The sign for ground, in ink.
                for (bar, half) in [(2.5f32, 0.34f32), (2.64, 0.22), (2.78, 0.1)] {
                    b.cuboid(Vec3::new(middle, INK, bar), Vec3::new(half, 0.001, 0.035), &ink());
                }
                smd(b, middle, 0.98, false, coil);
                stage.spots.push([middle, 0.98, 0.7, 0.4]);
                stage.labels.push(Label {
                    at: Vec3::new(middle, 0.45, 0.98),
                    title: element.name().to_owned(),
                    detail: radio::size_text(element),
                });
            }
        }
        stage.path.push(Vec3::new(middle, COPPER + 0.09, 0.0));
        at += PITCH;
    }
    at
}

/// A socket at the edge of a board, looking along x, and the nut of the plug screwed on it.
fn socket(b: &mut MeshBuilder, x: f32, towards: f32) {
    b.set_part(STANDING);
    let metal = gold();
    b.cuboid(Vec3::new(x - towards * 0.1, 0.32, 0.0), Vec3::new(0.1, 0.34, 0.42), &metal);
    b.cylinder(
        Vec3::new(x, 0.32, 0.0),
        Vec3::new(x + towards * 0.75, 0.32, 0.0),
        0.26,
        18,
        &metal,
        false,
        true,
    );
    b.cylinder(
        Vec3::new(x + towards * 0.3, 0.32, 0.0),
        Vec3::new(x + towards * 0.72, 0.32, 0.0),
        0.36,
        6,
        &metal,
        true,
        true,
    );
}

/// A mast on a foot, from the desk up to `top`.
fn mast(b: &mut MeshBuilder, x: f32, z: f32, top: f32, stage: &mut Stage) {
    b.set_part(STANDING);
    let floor = -BOARD_THICKNESS;
    b.cylinder(Vec3::new(x, floor, z), Vec3::new(x, floor + 0.14, z), 0.95, 28, &black(), false, true);
    b.cylinder(Vec3::new(x, floor + 0.14, z), Vec3::new(x, top, z), 0.12, 14, &aluminium(), false, true);
    stage.spots.push([x, z, 1.4, 0.45]);
}

/// A straight rod with a rounded end, such as an antenna's element.
fn rod(b: &mut MeshBuilder, from: Vec3, to: Vec3, radius: f32) {
    b.cylinder(from, to, radius, 10, &aluminium(), true, true);
}

/// The antenna itself. `anchor` is where the signal reaches it: the end of a trace on a
/// board, the socket at a board's edge, or the foot of a mast.
struct Raised {
    centre: Vec3,
    pattern: Pattern,
    /// Where the label hangs.
    top: Vec3,
    /// How to cut it for this frequency, in a few words.
    cut: String,
}

/// An antenna that lives on the board, built on the bare strip that begins at `from`.
fn on_board(b: &mut MeshBuilder, kind: Kind, from: f32, wave: f64, stage: &mut Stage) -> Raised {
    let copper = gold();
    match kind {
        Kind::Chip => {
            let x = from + 1.75;
            b.set_part(PART_NONE);
            b.ribbon((from - 0.3, 0.0), (x - 0.62, 0.0), 0.34, COPPER + 0.008, &copper);
            for side in [-1.0f32, 1.0] {
                b.ribbon((x + side * 0.6, 0.0), (x + side * 0.98, 0.0), 0.9, COPPER + 0.009, &copper);
            }
            b.set_part(STANDING);
            b.cuboid(Vec3::new(x, 0.19, 0.0), Vec3::new(0.66, 0.18, 0.38), &Material::new([236, 233, 224], 0.5));
            for side in [-1.0f32, 1.0] {
                b.cuboid(Vec3::new(x + side * 0.72, 0.19, 0.0), Vec3::new(0.13, 0.19, 0.39), &silver());
            }
            silk::print(b, "ANT", x, INK, 1.45, 0.42, &ink());
            stage.spots.push([x, 0.0, 1.0, 0.35]);
            stage.path.push(Vec3::new(x, COPPER + 0.09, 0.0));
            Raised {
                centre: Vec3::new(x, 0.3, 0.0),
                pattern: Pattern::Small { axis: Vec3::X },
                top: Vec3::new(x, 0.45, 0.0),
                cut: "3.2 × 1.6 mm of ceramic, with the board as its other half".to_owned(),
            }
        }
        Kind::Trace => {
            // An inverted F: an arm along the edge of the ground, held to it at one end and
            // fed a little way along.
            let arm = from + 1.25;
            let height = COPPER + 0.008;
            b.set_part(PART_NONE);
            b.ribbon((from - 0.3, 0.0), (arm, 0.0), 0.34, height, &copper);
            b.ribbon((from - 0.05, -1.15), (arm, -1.15), 0.34, height, &copper);
            b.ribbon((arm, -1.32), (arm, 2.37), 0.34, height, &copper);
            b.ribbon((arm - 0.17, 2.2), (arm + 1.0, 2.2), 0.34, height, &copper);
            b.ribbon((arm + 0.83, 2.37), (arm + 0.83, 0.9), 0.34, height, &copper);
            stage.path.push(Vec3::new(arm, COPPER + 0.09, 0.0));
            stage.path.push(Vec3::new(arm, COPPER + 0.09, 2.2));
            stage.path.push(Vec3::new(arm + 0.83, COPPER + 0.09, 2.2));
            stage.path.push(Vec3::new(arm + 0.83, COPPER + 0.09, 0.9));
            Raised {
                centre: Vec3::new(arm + 0.3, 0.2, 0.6),
                pattern: Pattern::Small { axis: Vec3::Z },
                top: Vec3::new(arm + 0.4, 0.1, 0.9),
                cut: format!("a bent trace about a quarter wave long: {}", length(0.25 * wave * 0.62)),
            }
        }
        _ => {
            // A spring soldered to a pad, standing up.
            let x = from + 1.6;
            b.set_part(PART_NONE);
            b.ribbon((from - 0.3, 0.0), (x - 0.42, 0.0), 0.34, COPPER + 0.008, &copper);
            b.disc(Vec3::new(x - 0.42, COPPER + 0.01, 0.0), Vec3::Y, 0.42, 18, &copper);
            b.set_part(STANDING);
            let (turns, rise, radius) = (9usize, 0.3f32, 0.42f32);
            let mut wire = vec![Vec3::new(x - radius, 0.02, 0.0), Vec3::new(x - radius, 0.5, 0.0)];
            for step in 1..=turns * 14 {
                let angle = PI + step as f32 / 14.0 * TAU;
                wire.push(Vec3::new(
                    x + radius * angle.cos(),
                    0.5 + rise * step as f32 / 14.0,
                    radius * angle.sin(),
                ));
            }
            b.tube(&wire, 0.07, &copper);
            let tall = 0.5 + rise * turns as f32;
            stage.spots.push([x, 0.0, 0.9, 0.4]);
            stage.path.push(Vec3::new(x - radius, 0.3, 0.0));
            stage.path.push(Vec3::new(x, 0.5 * tall, 0.0));
            Raised {
                centre: Vec3::new(x, 0.5 * tall + 0.2, 0.0),
                pattern: Pattern::Small { axis: Vec3::Y },
                top: Vec3::new(x, tall + 0.1, 0.0),
                cut: "a coil far shorter than its quarter wave: sharp, and a little deaf".to_owned(),
            }
        }
    }
}

/// An antenna that stands by itself, fed at `feed` from a socket or a cable. `x` is where
/// its mast or its body is.
fn standing(b: &mut MeshBuilder, kind: Kind, x: f32, on_socket: bool, wave: f64, stage: &mut Stage) -> Raised {
    let quarter = 0.95 * 0.25 * WAVE;
    let half_wave = length(0.95 * 0.5 * wave);
    match kind {
        Kind::Whip if on_socket => {
            // Screwed straight on to the board's socket, and bent upright.
            b.set_part(STANDING);
            b.cylinder(Vec3::new(x, 0.1, 0.0), Vec3::new(x, 0.95, 0.0), 0.28, 16, &black(), true, true);
            rod(b, Vec3::new(x, 0.95, 0.0), Vec3::new(x, 0.95 + quarter, 0.0), 0.07);
            b.sphere(Vec3::new(x, 0.95 + quarter, 0.0), 0.12, 12, &black());
            stage.spots.push([x, 0.0, 0.8, 0.35]);
            stage.path.push(Vec3::new(x, 0.5, 0.0));
            stage.path.push(Vec3::new(x, 0.95 + 0.6 * quarter, 0.0));
            Raised {
                centre: Vec3::new(x, 0.95 + 0.5 * quarter, 0.0),
                pattern: Pattern::Whip,
                top: Vec3::new(x, 1.1 + quarter, 0.0),
                cut: format!("0.95 × λ/4 = {} of wire, with the board as its ground", length(0.95 * 0.25 * wave)),
            }
        }
        Kind::Whip => {
            // On a mast, with four wires for the ground it stands on.
            let top = 3.0;
            mast(b, x, 0.0, top, stage);
            b.cylinder(Vec3::new(x, top - 0.1, 0.0), Vec3::new(x, top + 0.25, 0.0), 0.26, 16, &black(), true, true);
            for (dx, dz) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                let out = Vec3::new(dx, 0.0, dz).normalize() * 0.86 * quarter - Vec3::Y * 0.5 * quarter;
                rod(b, Vec3::new(x, top, 0.0), Vec3::new(x, top, 0.0) + out, 0.055);
            }
            rod(b, Vec3::new(x, top + 0.25, 0.0), Vec3::new(x, top + 0.25 + quarter, 0.0), 0.07);
            stage.path.push(Vec3::new(x, top + 0.6 * quarter, 0.0));
            Raised {
                centre: Vec3::new(x, top + 0.5 * quarter, 0.0),
                pattern: Pattern::Whip,
                top: Vec3::new(x, top + 0.4 + quarter, 0.0),
                cut: format!("0.95 × λ/4 = {} of wire, over four wires as long", length(0.95 * 0.25 * wave)),
            }
        }
        Kind::Dipole | Kind::Folded => {
            mast(b, x, 0.0, MAST - 0.2, stage);
            b.set_part(STANDING);
            b.cuboid(Vec3::new(x, MAST, 0.0), Vec3::new(0.2, 0.22, 0.3), &black());
            let folded = kind == Kind::Folded;
            if folded {
                let (low, high) = (MAST - 0.26, MAST + 0.26);
                let wire = [
                    Vec3::new(x, low, -0.14),
                    Vec3::new(x, low, -quarter),
                    Vec3::new(x, high, -quarter),
                    Vec3::new(x, high, quarter),
                    Vec3::new(x, low, quarter),
                    Vec3::new(x, low, 0.14),
                ];
                b.tube(&wire, 0.065, &aluminium());
            } else {
                for side in [-1.0f32, 1.0] {
                    rod(b, Vec3::new(x, MAST, side * 0.3), Vec3::new(x, MAST, side * quarter), 0.07);
                }
            }
            stage.path.push(Vec3::new(x, MAST, 0.0));
            Raised {
                centre: Vec3::new(x, MAST, 0.0),
                pattern: Pattern::Dipole { axis: Vec3::Z },
                top: Vec3::new(x, MAST + 0.5, 0.0),
                cut: if folded {
                    format!("a loop 0.95 × λ/2 = {half_wave} from end to end")
                } else {
                    format!("0.95 × λ/2 = {half_wave} from tip to tip: {} each arm", length(0.95 * 0.25 * wave))
                },
            }
        }
        Kind::Yagi(count) => {
            // The driven element is a dipole; the one behind it is longer, the ones in front
            // shorter and shorter.
            let driven = x;
            let gap = 0.2 * WAVE;
            let mut places = vec![(driven - gap, 1.05f32), (driven, 1.0)];
            let mut ahead = driven;
            for director in 0..count.saturating_sub(2) {
                ahead += gap * (1.0 + 0.1 * director as f32);
                places.push((ahead, 0.95 - 0.02 * director as f32));
            }
            let (first, last) = (driven - gap - 0.5, ahead + 0.5);
            let foot = if count > 3 { driven + 0.5 * gap } else { driven - 0.5 * gap };
            mast(b, foot, 0.0, MAST - 0.3, stage);
            b.set_part(STANDING);
            b.cuboid(
                Vec3::new(0.5 * (first + last), MAST - 0.16, 0.0),
                Vec3::new(0.5 * (last - first), 0.1, 0.1),
                &aluminium(),
            );
            for (index, (place, scale)) in places.iter().enumerate() {
                let reach = quarter * scale;
                if index == 1 {
                    b.cuboid(Vec3::new(*place, MAST, 0.0), Vec3::new(0.18, 0.2, 0.28), &black());
                    for side in [-1.0f32, 1.0] {
                        rod(b, Vec3::new(*place, MAST, side * 0.28), Vec3::new(*place, MAST, side * reach), 0.07);
                    }
                } else {
                    rod(b, Vec3::new(*place, MAST, -reach), Vec3::new(*place, MAST, reach), 0.06);
                }
            }
            stage.path.push(Vec3::new(foot, MAST - 0.3, 0.0));
            stage.path.push(Vec3::new(driven, MAST, 0.0));
            stage.keep.push(Vec3::new(last, MAST, 0.0));
            Raised {
                centre: Vec3::new(driven + 0.6, MAST, 0.0),
                pattern: Pattern::Beam {
                    sharp: if count > 3 { 5.0 } else { 2.4 },
                },
                top: Vec3::new(driven, MAST + 0.5, 0.0),
                cut: format!(
                    "driven element {half_wave}; reflector 5 % longer, directors 5 % shorter"
                ),
            }
        }
        _ => {
            // A resistor in a plug, with fins to lose its heat.
            b.set_part(STANDING);
            let y = if on_socket { 0.32 } else { -BOARD_THICKNESS + 0.62 };
            b.cylinder(Vec3::new(x, y, 0.0), Vec3::new(x + 0.45, y, 0.0), 0.36, 6, &gold(), true, true);
            b.cylinder(Vec3::new(x + 0.45, y, 0.0), Vec3::new(x + 2.0, y, 0.0), 0.36, 18, &black(), true, true);
            for fin in 0..6 {
                let at = x + 0.62 + 0.25 * fin as f32;
                b.cylinder(Vec3::new(at, y, 0.0), Vec3::new(at + 0.07, y, 0.0), 0.6, 20, &black(), true, true);
            }
            stage.path.push(Vec3::new(x + 0.4, y + 0.42, 0.0));
            stage.path.push(Vec3::new(x + 1.9, y + 0.42, 0.0));
            Raised {
                centre: Vec3::new(x + 1.2, y, 0.0),
                pattern: Pattern::None,
                top: Vec3::new(x + 1.2, y + 0.65, 0.0),
                cut: "a resistor in a plug: all heat, nothing sent".to_owned(),
            }
        }
    }
}

/// The cloud round an antenna: how far out it reaches in a direction is how strongly the
/// antenna sends that way.
fn cloud(b: &mut MeshBuilder, centre: Vec3, pattern: Pattern, reach: f32) {
    if pattern == Pattern::None || reach < 0.05 {
        return;
    }
    b.set_part(CLOUD);
    let glow = linear(theme::GOLD);
    let skin = Material::linear(glow, 0.6).alpha(0.13).emissive(0.5);
    let (columns, rows) = (65usize, 33usize);
    b.sheet(columns, rows, true, &|column, row| {
        let around = column as f32 / (columns - 1) as f32 * TAU;
        let down = row as f32 / (rows - 1) as f32 * PI;
        let direction = Vec3::new(down.sin() * around.cos(), down.cos(), down.sin() * around.sin());
        let out = reach * pattern.strength(direction).max(0.015);
        (centre + direction * out, direction, skin)
    });
    // Its outline seen from above and seen from the side: the two drawings a datasheet gives.
    let line = Material::linear(glow, 0.5).emissive(2.4);
    let side_axis = match pattern {
        Pattern::Dipole { axis } | Pattern::Small { axis } if axis.y.abs() < 0.5 => axis,
        _ => Vec3::X,
    };
    let other_axis = side_axis.cross(Vec3::Y).normalize();
    for (first, second) in [(Vec3::X, Vec3::Z), (side_axis, Vec3::Y), (other_axis, Vec3::Y)] {
        let outline: Vec<Vec3> = (0..=96)
            .map(|step| {
                let angle = step as f32 / 96.0 * TAU;
                let direction = first * angle.cos() + second * angle.sin();
                centre + direction * (reach * pattern.strength(direction).max(0.015))
            })
            .collect();
        for pair in outline.windows(2) {
            b.cylinder(pair[0], pair[1], 0.028, 5, &line, false, false);
        }
    }
}

/// Builds what does not change from frame to frame.
pub fn build(setup: &Setup, with_cloud: bool) -> (MeshBuilder, Stage) {
    let mut b = MeshBuilder::new();
    let mut stage = Stage {
        path: Vec::new(),
        centre: Vec3::ZERO,
        pattern: Pattern::None,
        labels: Vec::new(),
        keep: Vec::new(),
        spots: Vec::new(),
    };
    let reading = setup.reading();
    let radio = setup.radio();
    let antenna = setup.antenna();
    let wave = 299_792_458.0 / setup.hertz;
    let floor = -BOARD_THICKNESS;

    // The desk.
    b.set_part(PART_DESK);
    let far = 600.0;
    b.quad(
        [
            Vec3::new(-far, floor, -far),
            Vec3::new(far, floor, -far),
            Vec3::new(far, floor, far),
            Vec3::new(-far, floor, far),
        ],
        Vec3::Y,
        &Material::new([24, 24, 27], 0.84),
    );

    // The chain, in three: the parts before the first cable, the cables, the parts after.
    let numbered: Vec<(usize, Element)> = setup.elements.iter().copied().enumerate().collect();
    let first_cable = numbered.iter().position(|(_, element)| element.is_cable());
    let (near, rest) = numbered.split_at(first_cable.unwrap_or(numbered.len()));
    let cables: Vec<(usize, Element)> = rest.iter().copied().filter(|(_, element)| element.is_cable()).collect();
    let far_parts: Vec<(usize, Element)> = rest.iter().copied().filter(|(_, element)| !element.is_cable()).collect();
    let lives_on_board = matches!(antenna.shape, Kind::Chip | Kind::Trace | Kind::Coil);

    // The radio's chip, with what a chip needs beside it.
    b.set_part(STANDING);
    b.cuboid(Vec3::new(CHIP_X, 0.17, 0.0), Vec3::new(1.25, 0.16, 1.25), &black());
    for side in 0..4 {
        for pin in 0..6 {
            let along = -1.0 + 0.4 * pin as f32;
            let (x, z, half) = match side {
                0 => (CHIP_X + along, 1.27, Vec3::new(0.09, 0.03, 0.1)),
                1 => (CHIP_X + along, -1.27, Vec3::new(0.09, 0.03, 0.1)),
                2 => (CHIP_X - 1.27, along, Vec3::new(0.1, 0.03, 0.09)),
                _ => (CHIP_X + 1.27, along, Vec3::new(0.1, 0.03, 0.09)),
            };
            b.cuboid(Vec3::new(x, 0.03, z), half, &silver());
        }
    }
    b.disc(Vec3::new(CHIP_X - 0.9, 0.335, 0.9), Vec3::Y, 0.1, 12, &Material::new([120, 122, 128], 0.7));
    let marking: String = radio
        .name
        .split_whitespace()
        .next()
        .unwrap_or("RADIO")
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '-' || *character == '+')
        .collect();
    let letters = (2.0 / silk::width(&marking, 1.0)).min(0.34);
    silk::print(&mut b, &marking, CHIP_X, 0.336, 0.12, letters, &Material::new([150, 152, 158], 0.7));
    // Its crystal, and the two capacitors that keep its supply still.
    b.cuboid(Vec3::new(1.0, 0.16, -2.0), Vec3::new(0.56, 0.15, 0.34), &Material::metal([200, 203, 210], 0.25));
    smd(&mut b, 0.75, 1.75, true, false);
    smd(&mut b, 2.2, -2.2, true, false);
    silk::print(&mut b, "KISLAP", 1.85, INK, 2.72, 0.38, &ink());
    stage.spots.push([CHIP_X, 0.0, 1.9, 0.42]);
    stage.labels.push(Label {
        at: Vec3::new(CHIP_X, 0.4, 0.0),
        title: radio.name.to_owned(),
        detail: format!("wants to see {} Ω", radio::tidy(radio.wants)),
    });

    // Its board, and the trace that leaves the chip with the first parts on it.
    let start = CHIP_X + 1.3;
    stage.path.push(Vec3::new(start, COPPER + 0.09, 0.0));
    b.set_part(PART_NONE);
    b.ribbon((start, 0.0), (start + 0.9, 0.0), 0.34, COPPER, &gold());
    let mut end = strip(&mut b, near, start + 0.9, &mut stage);
    let alone = cables.is_empty() && far_parts.is_empty();
    let raised;
    if alone && lives_on_board {
        // The antenna is on the radio's own board.
        b.set_part(PART_NONE);
        b.ribbon((end, 0.0), (end + 0.7, 0.0), 0.34, COPPER, &gold());
        let bare = end + 0.7;
        board(&mut b, 0.0, bare + 3.6, Some(bare));
        raised = on_board(&mut b, antenna.shape, bare, wave, &mut stage);
        stage.keep.push(Vec3::new(bare + 3.6, 0.0, BOARD_HALF));
    } else {
        // The board ends in a socket.
        b.set_part(PART_NONE);
        b.ribbon((end, 0.0), (end + 1.1, 0.0), 0.34, COPPER, &gold());
        end += 1.1;
        board(&mut b, 0.0, end, None);
        socket(&mut b, end, 1.0);
        stage.path.push(Vec3::new(end + 0.4, 0.62, 0.0));
        let plug = Vec3::new(end + 0.75, 0.32, 0.0);
        let needs_board = lives_on_board || !far_parts.is_empty();
        let direct = cables.is_empty() && !needs_board && matches!(antenna.shape, Kind::Whip | Kind::Load);
        if direct {
            // It screws straight on to the socket.
            raised = standing(&mut b, antenna.shape, end + 1.05, true, wave, &mut stage);
        } else {
            // A cable runs from the socket: the one in the chain, or a lead too short to
            // count.
            let (thick, name) = match cables.first() {
                Some((_, Element::Line { cable, .. })) => (
                    (CABLES[*cable].diameter as f32 * 0.036).clamp(0.07, 0.3),
                    Some(CABLES[*cable].name),
                ),
                _ => (0.09, None),
            };
            let run = if cables.is_empty() { 4.4 } else { 6.6 };
            let lies = floor + thick;
            let jacket = black();
            // Where the cable arrives: at a second board, at the foot of a mast, or at the
            // thing itself.
            let on_mast = !needs_board && !matches!(antenna.shape, Kind::Load);
            let arrive = if needs_board {
                Vec3::new(end + run, 0.32, 0.0)
            } else if on_mast {
                Vec3::new(end + run, lies, 0.4)
            } else {
                Vec3::new(end + run, floor + 0.62, 0.0)
            };
            let flat: Vec<Vec3> = curve(
                plug,
                plug + Vec3::new(0.38 * run, 0.0, 2.6),
                arrive + Vec3::new(-0.38 * run, 0.0, -2.6),
                arrive,
                30,
            );
            // It droops to the desk between its ends.
            let mut wire: Vec<Vec3> = flat
                .iter()
                .enumerate()
                .map(|(step, point)| {
                    let t = step as f32 / 30.0;
                    let down = smooth(t / 0.24) * (1.0 - smooth((t - 0.76) / 0.24));
                    let level = plug.y + (arrive.y - plug.y) * smooth((t - 0.76) / 0.24);
                    Vec3::new(point.x, level + (lies - level) * down, point.z)
                })
                .collect();
            let middle = wire[15];
            let mut feed = arrive;
            let place;
            if needs_board {
                // A second board at the far end, with the parts that come after the cable.
                let x0 = arrive.x + 0.75;
                socket(&mut b, x0, -1.0);
                b.set_part(PART_NONE);
                b.ribbon((x0, 0.0), (x0 + 1.0, 0.0), 0.34, COPPER, &gold());
                stage.path.extend(wire.iter().map(|point| *point + Vec3::Y * (thick + 0.06)));
                stage.path.push(Vec3::new(x0 + 0.5, COPPER + 0.09, 0.0));
                let mut far_end = strip(&mut b, &far_parts, x0 + 1.0, &mut stage);
                if lives_on_board {
                    b.set_part(PART_NONE);
                    b.ribbon((far_end, 0.0), (far_end + 0.7, 0.0), 0.34, COPPER, &gold());
                    let bare = far_end + 0.7;
                    board(&mut b, x0, bare + 3.6, Some(bare));
                    place = on_board(&mut b, antenna.shape, bare, wave, &mut stage);
                    stage.keep.push(Vec3::new(bare + 3.6, 0.0, BOARD_HALF));
                } else {
                    b.set_part(PART_NONE);
                    b.ribbon((far_end, 0.0), (far_end + 1.1, 0.0), 0.34, COPPER, &gold());
                    far_end += 1.1;
                    board(&mut b, x0, far_end, None);
                    socket(&mut b, far_end, 1.0);
                    stage.path.push(Vec3::new(far_end + 0.4, 0.62, 0.0));
                    if matches!(antenna.shape, Kind::Whip | Kind::Load) {
                        place = standing(&mut b, antenna.shape, far_end + 1.05, true, wave, &mut stage);
                    } else {
                        // A short lead to the mast.
                        let foot = Vec3::new(far_end + 4.2, floor + 0.09, 0.4);
                        let from = Vec3::new(far_end + 0.75, 0.32, 0.0);
                        let lead = curve(
                            from,
                            from + Vec3::new(1.6, 0.0, 1.2),
                            foot + Vec3::new(-1.6, 0.0, -0.4),
                            foot,
                            14,
                        );
                        let mut lead: Vec<Vec3> = lead
                            .iter()
                            .enumerate()
                            .map(|(step, point)| {
                                let t = step as f32 / 14.0;
                                Vec3::new(point.x, from.y + (foot.y - from.y) * smooth(t / 0.5), point.z)
                            })
                            .collect();
                        let x = if let Kind::Yagi(count) = antenna.shape {
                            foot.x + if count > 3 { -0.1 * WAVE } else { 0.1 * WAVE }
                        } else {
                            foot.x
                        };
                        let top = if antenna.shape == Kind::Whip { 3.0 } else { MAST };
                        lead.push(Vec3::new(foot.x - 0.02, top - 0.5, 0.16));
                        lead.push(Vec3::new(x, top - 0.12, 0.0));
                        b.set_part(STANDING);
                        b.tube(&lead, 0.09, &jacket);
                        stage.path.extend(lead.iter().map(|point| *point + Vec3::Y * 0.12));
                        place = standing(&mut b, antenna.shape, x, false, wave, &mut stage);
                    }
                }
            } else if on_mast {
                // Up the mast to the antenna.
                let x = if let Kind::Yagi(count) = antenna.shape {
                    arrive.x + if count > 3 { -0.1 * WAVE } else { 0.1 * WAVE }
                } else {
                    arrive.x
                };
                let top = if antenna.shape == Kind::Whip { 3.0 } else { MAST };
                wire.push(Vec3::new(arrive.x - 0.02, top - 0.5, 0.16 + thick));
                feed = Vec3::new(x, top - 0.12, 0.0);
                wire.push(feed);
                stage.path.extend(wire.iter().map(|point| *point + Vec3::Y * (thick + 0.06)));
                place = standing(&mut b, antenna.shape, x, false, wave, &mut stage);
            } else {
                stage.path.extend(wire.iter().map(|point| *point + Vec3::Y * (thick + 0.06)));
                place = standing(&mut b, antenna.shape, arrive.x, false, wave, &mut stage);
            }
            let _ = feed;
            b.set_part(STANDING);
            b.tube(&wire, thick, &jacket);
            if let Some(name) = name {
                let metres: f64 = cables
                    .iter()
                    .map(|(_, element)| match element {
                        Element::Line { metres, .. } => *metres,
                        _ => 0.0,
                    })
                    .sum();
                let loss: f64 = cables
                    .iter()
                    .map(|(_, element)| match element {
                        Element::Line { cable, metres } => CABLES[*cable].loss_db(*metres, setup.hertz),
                        _ => 0.0,
                    })
                    .sum();
                stage.labels.push(Label {
                    at: middle + Vec3::Y * (thick + 0.1),
                    title: format!("{name}  ·  {}", radio::length_text(metres)),
                    detail: format!("the cable keeps {} dB of the power", radio::tidy((loss * 10.0).round() / 10.0)),
                });
            }
            raised = place;
        }
    }
    stage.labels.push(Label {
        at: raised.top,
        title: antenna.name.to_owned(),
        detail: raised.cut.clone(),
    });
    stage.centre = raised.centre;
    stage.pattern = raised.pattern;

    // The cloud: as far out as the antenna's gain and the power that reaches it allow.
    let gain = 10f64.powf(antenna.gain / 20.0) as f32;
    let reach = REACH * gain * (reading.seen.delivered().max(0.0) as f32).sqrt();
    if with_cloud {
        cloud(&mut b, raised.centre, raised.pattern, reach);
    }

    // What the camera keeps in view: the boards, the antenna and the near part of its cloud.
    stage.keep.push(Vec3::new(0.0, 0.0, -BOARD_HALF));
    stage.keep.push(Vec3::new(0.0, 0.0, BOARD_HALF));
    let room = if raised.pattern == Pattern::None { 1.0 } else { reach.clamp(2.5, 4.2) };
    for corner in [
        Vec3::new(room, 0.0, 0.0),
        Vec3::new(0.0, room, 0.0),
        Vec3::new(-room, 0.0, 0.0),
        Vec3::new(0.0, 0.0, room),
        Vec3::new(0.0, 0.0, -room),
    ] {
        stage.keep.push(raised.centre + corner);
    }
    stage.keep.push(raised.top + Vec3::Y * 1.2);
    (b, stage)
}

/// The waves leaving the antenna, as ripples on water in the plane it stands in. Where the
/// antenna sends more, they stand higher and shine more; crest to crest is one wavelength.
fn ripples(waves: &mut MeshBuilder, stage: &Stage, clock: f32, age: f32, strength: f32) {
    waves.vertices.clear();
    waves.transparent.clear();
    if stage.pattern == Pattern::None || strength < 0.02 {
        return;
    }
    waves.set_part(PART_WIRE);
    let glow = linear(theme::GOLD);
    let level = stage.centre.y.max(0.5);
    let (inner, outer) = (1.3f32, 46.0f32);
    // They set out when the view opens, and run at six a second.
    let speed = 6.0;
    let front = (age * speed * 1.6).min(outer);
    let (columns, rows) = (97usize, 120usize);
    let pattern = stage.pattern;
    let centre = stage.centre;
    waves.sheet(columns, rows, true, &|column, row| {
        let around = column as f32 / (columns - 1) as f32 * TAU;
        let out = inner + (outer - inner) * row as f32 / (rows - 1) as f32;
        let direction = Vec3::new(around.cos(), 0.0, around.sin());
        let sends = pattern.strength(direction);
        let phase = TAU * (out - speed * clock) / WAVE;
        let swing = phase.cos();
        let crest = (0.5 * (swing + 1.0)).powi(5);
        // Weaker with distance, as a wave that spreads is.
        let spread = 4.0 / (4.0 + out);
        let edge = smooth((out - inner) / 2.0) * (1.0 - smooth((out - 0.55 * front) / (0.45 * front).max(0.01)));
        let height = level + 1.1 * strength * sends * spread * swing * edge;
        let shine = (sends * strength).min(1.6);
        let skin = Material::linear(glow, 0.5)
            .alpha((0.62 * crest * edge * shine.min(1.0) * (0.35 + 0.65 * spread * 2.2).min(1.0)).min(0.8))
            .emissive(1.9 * crest * shine);
        (
            Vec3::new(centre.x + direction.x * out, height, centre.z + direction.z * out),
            Vec3::Y,
            skin,
        )
    });
}

/// The lights that run along the trace and the cable: gold for the power on its way out,
/// red for what the antenna sends back.
fn pulses(lights: &mut MeshBuilder, stage: &Stage, clock: f32, back: f32) {
    lights.vertices.clear();
    lights.opaque.clear();
    lights.set_part(PART_WIRE);
    if stage.path.len() < 2 {
        return;
    }
    let lengths: Vec<f32> = stage.path.windows(2).map(|pair| (pair[1] - pair[0]).length()).collect();
    let whole: f32 = lengths.iter().sum();
    if whole < 0.5 {
        return;
    }
    let at = |along: f32| -> Vec3 {
        let mut left = along.rem_euclid(whole);
        for (index, length) in lengths.iter().enumerate() {
            if left <= *length {
                return stage.path[index].lerp(stage.path[index + 1], left / length.max(1e-4));
            }
            left -= length;
        }
        stage.path[stage.path.len() - 1]
    };
    let gap = 1.5;
    let count = (whole / gap).floor().max(1.0) as usize;
    let gap = whole / count as f32;
    let out = Material::linear(linear(theme::GOLD), 0.4).emissive(5.0);
    for index in 0..count {
        let along = index as f32 * gap + (clock * 3.4).rem_euclid(gap);
        lights.sphere(at(along), 0.085, 8, &out);
    }
    // What comes back is as bright as it is much.
    if back > 0.004 {
        let home = Material::linear(linear(theme::RED), 0.4).emissive(2.0 + 9.0 * back.sqrt());
        for index in 0..count {
            let along = whole - (index as f32 * gap + (clock * 3.4 + 0.5 * gap).rem_euclid(gap));
            lights.sphere(at(along) + Vec3::new(0.0, 0.0, 0.16), 0.05 + 0.07 * back.sqrt(), 8, &home);
        }
    }
}

impl App {
    /// The radio bench as things in space, in the middle of the bench.
    pub(crate) fn space_ui(&mut self, ui: &mut Ui) {
        let rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(rect, Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        let say = |text: &str| {
            painter.rect_filled(rect, 0.0, theme::CANVAS);
            painter.text(rect.center(), Align2::CENTER_CENTER, text, theme::body(14.0), theme::TEXT_DIM);
        };
        let Some(state) = self.render_state.clone() else {
            say("The 3D view needs a graphics driver with Vulkan, DirectX 12 or OpenGL ES 3.");
            return;
        };
        self.view3d.prepare(&state);
        let pixels = ui.ctx().pixels_per_point();
        let size = [
            ((rect.width() * pixels).round() as u32).clamp(16, 2560),
            ((rect.height() * pixels).round() as u32).clamp(16, 1600),
        ];
        if let Some(renderer) = &mut self.view3d.renderer {
            if renderer.needs_resize(size) {
                state.device.push_error_scope(wgpu::ErrorFilter::Validation);
                renderer.resize(&state, size);
                if let Some(error) = pollster::block_on(state.device.pop_error_scope()) {
                    self.view3d.failure = Some(error.to_string());
                    self.view3d.renderer = None;
                }
            }
        }
        if self.view3d.failure.is_some() {
            say("This graphics driver cannot show the 3D view. The chart works as before.");
            return;
        }
        // The circuit's own board is no longer what the renderer holds.
        self.view3d.built = None;

        let clock = self.clock as f32;
        let age = (self.clock - self.bench.opened_view).max(0.0) as f32;
        let aspect = rect.width().max(1.0) / rect.height().max(1.0);
        let setup = self.bench.setup.clone();
        let reading = setup.reading();
        let (show_waves, show_cloud) = (self.bench.waves, self.bench.cloud);
        let key = {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            format!("{setup:?}{show_cloud}").hash(&mut hasher);
            hasher.finish()
        };
        let space = &mut self.view3d.space;
        if space.built != Some(key) {
            let (mesh, stage) = build(&setup, show_cloud);
            if let Some(renderer) = &mut self.view3d.renderer {
                renderer.set_board(&state.device, &mesh.vertices, &mesh.opaque, &mesh.transparent);
            }
            space.stage = Some(stage);
            space.built = Some(key);
        }
        let Some(stage) = &space.stage else {
            return;
        };

        // The camera: framed once, then the user's.
        let frame = |camera: &mut Camera| {
            let (mut low, mut high) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for point in &stage.keep {
                low = low.min(*point);
                high = high.max(*point);
            }
            camera.target = 0.5 * (low + high);
            camera.target.y = (0.35 * high.y).max(0.4);
            // The part of the picture that is free: less on the left, where the key stands,
            // and at the top, where the labels hang.
            let (left, right, bottom, top) = (-0.4f32, 0.93f32, -0.8f32, 0.64f32);
            let seen = |camera: &Camera| -> Option<[f32; 4]> {
                let view_proj = camera.view_proj(aspect);
                let mut span = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
                for point in &stage.keep {
                    let clip = view_proj * point.extend(1.0);
                    if clip.w <= 1e-3 {
                        return None;
                    }
                    let (x, y) = (clip.x / clip.w, clip.y / clip.w);
                    span = [span[0].min(x), span[1].max(x), span[2].min(y), span[3].max(y)];
                }
                Some(span)
            };
            // As near as keeps everything in that part, then moved so that it sits in the
            // middle of it, and nearer again.
            for _ in 0..4 {
                let (mut near, mut far) = (4.0f32, 400.0f32);
                for _ in 0..24 {
                    camera.distance = 0.5 * (near + far);
                    let fits = seen(camera).is_some_and(|span| {
                        span[0] > left && span[1] < right && span[2] > bottom && span[3] < top
                    });
                    if fits {
                        far = camera.distance;
                    } else {
                        near = camera.distance;
                    }
                }
                camera.distance = far.clamp(8.0, 260.0);
                let Some(span) = seen(camera) else {
                    break;
                };
                let half_height = camera.distance * (0.5 * FOV).tan();
                let forward = (camera.target - camera.eye()).normalize();
                let up = camera.right().cross(forward).normalize();
                let aside = 0.5 * (span[0] + span[1]) - 0.5 * (left + right);
                let above = 0.5 * (span[2] + span[3]) - 0.5 * (bottom + top);
                camera.target += camera.right() * (aside * half_height * aspect) + up * (above * half_height);
            }
        };
        if !space.framed {
            space.camera.yaw = -0.92;
            space.camera.pitch = 0.4;
            frame(&mut space.camera);
            space.framed = true;
        }
        {
            let camera = &mut space.camera;
            if response.dragged_by(egui::PointerButton::Primary) {
                let delta = response.drag_delta();
                camera.yaw -= delta.x * 0.0075;
                camera.pitch = (camera.pitch + delta.y * 0.0075).clamp(0.06, 1.55);
            }
            if response.dragged_by(egui::PointerButton::Secondary) || response.dragged_by(egui::PointerButton::Middle) {
                let delta = response.drag_delta();
                let scale = camera.distance * 2.0 * (0.5 * FOV).tan() / rect.height().max(1.0);
                camera.target += (camera.ahead() * delta.y - camera.right() * delta.x) * scale;
            }
            if response.hovered() {
                let scroll = ui.ctx().input(|input| input.smooth_scroll_delta.y);
                let pinch = ui.ctx().input(|input| input.zoom_delta());
                camera.distance = (camera.distance * (-scroll * 0.0018).exp() / pinch).clamp(6.0, 260.0);
            }
            if response.double_clicked() {
                camera.yaw = -0.92;
                camera.pitch = 0.4;
                frame(camera);
            }
        }
        // It swings in as the view opens.
        let arriving = 1.0 - theme::ease_out((age / 1.1).min(1.0));
        let mut camera = space.camera;
        camera.yaw -= 0.75 * arriving;
        camera.distance *= 1.0 + 0.3 * arriving;
        let view_proj = camera.view_proj(aspect);
        let eye = camera.eye();

        let mut globals: Globals = bytemuck::Zeroable::zeroed();
        globals.view_proj = view_proj.to_cols_array();
        globals.camera_pos = [eye.x, eye.y, eye.z, 1.0];
        let to_light = Vec3::new(-0.42, 0.86, 0.3).normalize();
        let middle = camera.target;
        let reach = 34.0;
        let light_view = Mat4::look_at_rh(middle + to_light * reach * 2.0, middle, Vec3::Y);
        let light_proj = Mat4::orthographic_rh(-reach, reach, -reach, reach, 0.1, reach * 4.0);
        globals.light_view_proj = (light_proj * light_view).to_cols_array();
        globals.light_dir = [to_light.x, to_light.y, to_light.z, 0.86];
        globals.light_color = [3.3, 3.15, 2.95, 1.0];
        let ambient = AMBIENT_C as f32;
        let risen = theme::ease_out_back(((age - 0.15) / 0.8).clamp(0.0, 1.0));
        globals.parts[PART_NONE] = [1.0, ambient, 0.0, 0.0];
        globals.parts[STANDING] = [1.0, ambient, 0.0, 0.0];
        globals.parts[CLOUD] = [smooth((age - 0.7) / 0.8), ambient, 0.0, 0.0];
        globals.parts[PART_WIRE] = [1.0, ambient, 0.0, 0.0];
        globals.parts[PART_DESK] = [0.0, ambient, 0.0, 0.0];
        globals.rise[STANDING] = [risen, 0.0, 0.0, 0.0];
        globals.rise[CLOUD] = [smooth((age - 0.7) / 0.8).max(0.02), 0.0, 0.0, 0.0];
        for (slot, spot) in globals.spots.iter_mut().zip(&stage.spots) {
            *slot = [spot[0], spot[1], spot[2], spot[3] * risen.min(1.0)];
        }
        globals.counts = [0, 0, stage.spots.len().min(64) as u32, 0];
        globals.params = [0.0, ambient, 60.0, clock];
        let background = linear(theme::CANVAS);
        globals.fog = [background[0], background[1], background[2], 1.0 / 260.0];

        // What moves: the lights along the wire, and the waves.
        let delivered = reading.seen.delivered().clamp(0.0, 1.0) as f32;
        let back = (1.0 - reading.seen.accepted).clamp(0.0, 1.0) as f32;
        let gain = 10f64.powf(setup.antenna().gain / 20.0) as f32;
        pulses(&mut self.view3d.traces, stage, clock, back);
        if show_waves {
            ripples(&mut space.waves, stage, clock, (age - 0.9).max(0.0), delivered.sqrt() * gain.min(3.2) * 0.62);
        } else {
            space.waves.vertices.clear();
            space.waves.transparent.clear();
        }

        let mut texture = None;
        if let Some(renderer) = &mut self.view3d.renderer {
            renderer.set_traces(
                &state.device,
                &state.queue,
                &self.view3d.traces.vertices,
                &self.view3d.traces.opaque,
            );
            renderer.set_waves(&state.device, &state.queue, &space.waves.vertices, &space.waves.transparent);
            renderer.render(
                &state.device,
                &state.queue,
                &globals,
                [0.85, 1.0, 0.0, 0.4],
                [background[0] as f64, background[1] as f64, background[2] as f64],
            );
            texture = renderer.texture_id;
        }
        match texture {
            Some(texture) => {
                painter.image(
                    texture,
                    rect,
                    Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            None => {
                painter.rect_filled(rect, 0.0, theme::CANVAS);
            }
        }
        ui.ctx().request_repaint();

        // The key, on the left as the chart has its own.
        let key_rect = Rect::from_min_max(
            Pos2::new(rect.left() + 18.0, rect.top() + 14.0),
            Pos2::new(rect.left() + 18.0 + 172.0, rect.bottom() - 10.0),
        );
        let project = |point: Vec3| -> Option<Pos2> {
            let clip = view_proj * Vec4::new(point.x, point.y, point.z, 1.0);
            if clip.w <= 1e-4 {
                return None;
            }
            Some(Pos2::new(
                rect.left() + (clip.x / clip.w * 0.5 + 0.5) * rect.width(),
                rect.top() + (0.5 - clip.y / clip.w * 0.5) * rect.height(),
            ))
        };

        // What each thing is, hung over it.
        let presence = smooth((age - 0.6) / 0.5);
        let mut taken: Vec<Rect> = Vec::new();
        if presence > 0.01 {
            for label in &stage.labels {
                let Some(anchor) = project(label.at) else {
                    continue;
                };
                if !rect.shrink(8.0).contains(anchor) {
                    continue;
                }
                let title = painter.layout_no_wrap(label.title.clone(), theme::medium(11.5), Color32::WHITE);
                let detail = painter.layout_no_wrap(label.detail.clone(), theme::body(10.5), theme::TEXT_DIM);
                let size = egui::vec2(
                    title.size().x.max(detail.size().x) + 16.0,
                    title.size().y + detail.size().y + 9.0,
                );
                let mut chip = Rect::from_center_size(anchor - egui::vec2(0.0, 30.0 + 0.5 * size.y), size);
                // Inside the picture, and clear of the labels that are there already.
                let shift = (key_rect.right() + 14.0 - chip.left()).max(0.0) - (chip.right() - rect.right() + 6.0).max(0.0);
                chip = chip.translate(egui::vec2(shift, 0.0));
                for _ in 0..10 {
                    if taken.iter().any(|other| other.expand(3.0).intersects(chip)) {
                        chip = chip.translate(egui::vec2(0.0, -(0.5 * size.y + 4.0)));
                    } else {
                        break;
                    }
                }
                if chip.top() < rect.top() + 4.0 {
                    continue;
                }
                let faded = |color: Color32, alpha: f32| theme::with_alpha(color, alpha * presence);
                painter.line_segment(
                    [anchor, Pos2::new(anchor.x.clamp(chip.left() + 6.0, chip.right() - 6.0), chip.bottom())],
                    Stroke::new(1.0, faded(Color32::WHITE, 0.4)),
                );
                painter.circle_filled(anchor, 2.4, faded(Color32::WHITE, 0.95));
                painter.rect_filled(chip, 7.0, faded(theme::CANVAS, 0.88));
                painter.rect_stroke(chip, 7.0, Stroke::new(1.0, faded(theme::BORDER, 1.0)), egui::StrokeKind::Inside);
                painter.galley(chip.min + egui::vec2(8.0, 4.0), title.clone(), faded(Color32::WHITE, 1.0));
                painter.galley(
                    chip.min + egui::vec2(8.0, 4.0 + title.size().y + 1.0),
                    detail,
                    faded(theme::TEXT_DIM, 1.0),
                );
                taken.push(chip);
            }
        }

        // The key itself.
        let antenna = setup.antenna();
        let radiates = stage.pattern != Pattern::None;
        let wave = 299_792_458.0 / setup.hertz;
        let bench = &mut self.bench;
        let patch = painter.add(egui::Shape::Noop);
        let used = ui.allocate_new_ui(egui::UiBuilder::new().max_rect(key_rect), |ui| {
            ui.spacing_mut().item_spacing.y = 7.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label(RichText::new("In space").font(theme::heading(20.0)).color(Color32::WHITE));
                radio::ask(ui, bench, "pattern");
            });
            ui.label(
                RichText::new("The same set-up as things. Drawn to be seen, not to scale.")
                    .font(theme::body(11.5))
                    .line_height(Some(15.5))
                    .color(theme::TEXT_DIM),
            );
            ui.add_space(2.0);
            radio::key_row(
                ui,
                |painter, rect| {
                    painter.circle_filled(rect.center(), 3.6, theme::GOLD);
                },
                "Power on its way to the antenna",
            );
            radio::key_row(
                ui,
                |painter, rect| {
                    painter.circle_filled(rect.center(), 3.0, theme::RED);
                },
                "Power the antenna sends back",
            );
            if radiates {
                radio::key_row(
                    ui,
                    |painter, rect| {
                        painter.circle_filled(rect.center(), 6.5, theme::with_alpha(theme::GOLD, 0.25));
                        painter.circle_stroke(rect.center(), 6.5, Stroke::new(1.2, theme::GOLD));
                    },
                    "The cloud: where it sends. Farther out is stronger",
                );
                radio::key_row(
                    ui,
                    |painter, rect| {
                        for ring in [3.0f32, 6.5] {
                            painter.circle_stroke(rect.center(), ring, Stroke::new(1.2, theme::with_alpha(theme::GOLD, 0.8)));
                        }
                    },
                    &format!("The wave leaving. Crest to crest is one wavelength: {}", length(wave)),
                );
                ui.add_space(2.0);
                if radio::switch(ui, bench.waves, "Waves", "The wave leaving the antenna, drawn as ripples on water.") {
                    bench.waves = !bench.waves;
                }
                if radio::switch(
                    ui,
                    bench.cloud,
                    "Cloud",
                    "The radiation pattern: how strongly the antenna sends in every direction.",
                ) {
                    bench.cloud = !bench.cloud;
                }
                ui.add_space(2.0);
                ui.label(radio::small("Its best direction"));
                ui.label(
                    RichText::new(format!("{} dBi", radio::tidy(antenna.gain)))
                        .font(theme::mono_medium(15.0))
                        .color(Color32::WHITE),
                );
                let times = 10f64.powf(antenna.gain / 10.0);
                ui.label(
                    RichText::new(format!(
                        "{} times what an antenna that sends the same all round would send that way.",
                        radio::tidy((times * 10.0).round() / 10.0)
                    ))
                    .font(theme::body(11.5))
                    .line_height(Some(15.5))
                    .color(theme::TEXT_DIM),
                );
            } else {
                ui.label(
                    RichText::new("A test load sends nothing out: no cloud, no waves.")
                        .font(theme::body(11.5))
                        .line_height(Some(15.5))
                        .color(theme::TEXT_DIM),
                );
            }
        });
        let behind = Rect::from_min_max(key_rect.min, Pos2::new(key_rect.right(), used.response.rect.bottom()));
        painter.set(
            patch,
            egui::Shape::rect_filled(
                behind.expand2(egui::vec2(10.0, 8.0)),
                10.0,
                theme::with_alpha(theme::CANVAS, 0.74),
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rf::ANTENNAS;

    #[test]
    fn every_antenna_is_built_and_sends_where_it_should() {
        for (index, antenna) in ANTENNAS.iter().enumerate() {
            for elements in [
                vec![],
                vec![Element::SeriesL(2e-9), Element::ShuntC(1e-12)],
                vec![Element::SeriesC(1e-12), Element::Line { cable: 4, metres: 2.0 }],
                vec![Element::Line { cable: 0, metres: 0.1 }, Element::ShuntL(3e-9)],
            ] {
                // On a radio of its own band: an antenna far off its frequency takes nothing
                // in, and has no cloud to show.
                let radio = crate::rf::RADIOS
                    .iter()
                    .position(|radio| antenna.made_for.is_none_or(|hertz| radio.band.0 <= hertz && hertz <= radio.band.1))
                    .unwrap_or(0);
                let setup = Setup {
                    radio,
                    hertz: crate::rf::RADIOS[radio].hertz,
                    antenna: index,
                    elements,
                    ..Setup::default()
                };
                let (mesh, stage) = build(&setup, true);
                assert!(!mesh.opaque.is_empty(), "{} has nothing to show", antenna.name);
                assert!(stage.path.len() >= 2, "{} has no way for the power", antenna.name);
                assert!(
                    mesh.vertices.iter().all(|vertex| vertex.pos.iter().all(|value| value.is_finite())),
                    "{} has a point that is nowhere",
                    antenna.name
                );
                // A label for the radio, for the antenna and for every part.
                assert!(stage.labels.len() >= 2 + setup.elements.iter().filter(|e| !e.is_cable()).count());
                // The cloud is there for whatever sends, and for nothing else.
                assert_eq!(mesh.transparent.is_empty(), antenna.gain < -50.0, "{}", antenna.name);
                assert_eq!(stage.pattern == Pattern::None, antenna.gain < -50.0, "{}", antenna.name);
            }
        }
    }

    #[test]
    fn patterns_are_strongest_where_the_books_say() {
        let dipole = Pattern::Dipole { axis: Vec3::Z };
        assert!((dipole.strength(Vec3::X) - 1.0).abs() < 1e-4);
        assert!(dipole.strength(Vec3::Z) < 1e-3);
        // Half the power at 39 degrees off the best direction: a beam 78 degrees wide.
        let off = 39f32.to_radians();
        let half = dipole.strength(Vec3::new(off.cos(), 0.0, off.sin()));
        assert!((half * half - 0.5).abs() < 0.02, "{half}");

        let whip = Pattern::Whip;
        assert!((whip.strength(Vec3::X) - 1.0).abs() < 1e-4);
        assert_eq!(whip.strength(-Vec3::Y), 0.0);

        for sharp in [2.4f32, 5.0] {
            let beam = Pattern::Beam { sharp };
            assert!((beam.strength(Vec3::X) - 1.0).abs() < 1e-4);
            assert!(beam.strength(-Vec3::X) < 0.25);
            assert!(beam.strength(Vec3::Y) < beam.strength(Vec3::X));
        }
        let narrow = Pattern::Beam { sharp: 5.0 }.strength(Vec3::new(0.8, 0.6, 0.0));
        let wide = Pattern::Beam { sharp: 2.4 }.strength(Vec3::new(0.8, 0.6, 0.0));
        assert!(narrow < wide, "more elements make a narrower beam");

        let small = Pattern::Small { axis: Vec3::X };
        assert!(small.strength(Vec3::X) > 0.3 && small.strength(Vec3::X) < 0.6);
        assert!((small.strength(Vec3::Y) - 1.0).abs() < 1e-4);
        assert_eq!(Pattern::None.strength(Vec3::X), 0.0);
    }

    #[test]
    fn lengths_are_said_as_people_say_them() {
        assert_eq!(length(0.0031), "3.1 mm");
        assert_eq!(length(0.164), "16.4 cm");
        assert_eq!(length(1.642), "1.64 m");
    }
}
