//! Building triangle meshes from simple solids. Every part of the 3D view is modelled in code
//! from these, so the application needs no model files.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use std::f32::consts::TAU;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    /// Linear RGB and opacity.
    pub color: [f32; 4],
    /// Metalness, roughness, emission and the index of the part the vertex belongs to.
    pub mat: [f32; 4],
}

/// Part index of the board and of everything else that has no state of its own.
pub const PART_NONE: usize = 0;
/// Part index of the copper traces.
pub const PART_WIRE: usize = 254;
/// Part index of the desk under the board.
pub const PART_DESK: usize = 255;
/// Largest number of parts that can have their own glow, temperature and highlight.
pub const MAX_PARTS: usize = 253;

#[derive(Clone, Copy, Debug)]
pub struct Material {
    /// Linear RGB.
    pub color: [f32; 3],
    pub alpha: f32,
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: f32,
}

fn to_linear(channel: u8) -> f32 {
    (channel as f32 / 255.0).powf(2.2)
}

impl Material {
    /// A plastic or painted surface in the given sRGB colour.
    pub fn new(srgb: [u8; 3], roughness: f32) -> Self {
        Self {
            color: [to_linear(srgb[0]), to_linear(srgb[1]), to_linear(srgb[2])],
            alpha: 1.0,
            metallic: 0.0,
            roughness,
            emissive: 0.0,
        }
    }

    pub fn metal(srgb: [u8; 3], roughness: f32) -> Self {
        Self {
            metallic: 1.0,
            ..Self::new(srgb, roughness)
        }
    }

    pub fn linear(color: [f32; 3], roughness: f32) -> Self {
        Self {
            color,
            alpha: 1.0,
            metallic: 0.0,
            roughness,
            emissive: 0.0,
        }
    }

    pub fn alpha(mut self, alpha: f32) -> Self {
        self.alpha = alpha;
        self
    }

    pub fn emissive(mut self, emissive: f32) -> Self {
        self.emissive = emissive;
        self
    }
}

#[derive(Default)]
pub struct MeshBuilder {
    pub vertices: Vec<Vertex>,
    pub opaque: Vec<u32>,
    pub transparent: Vec<u32>,
    transform: Mat4,
    part: f32,
}

impl MeshBuilder {
    pub fn new() -> Self {
        Self {
            transform: Mat4::IDENTITY,
            ..Self::default()
        }
    }

    pub fn set_transform(&mut self, transform: Mat4) {
        self.transform = transform;
    }

    pub fn transform(&self) -> Mat4 {
        self.transform
    }

    pub fn set_part(&mut self, part: usize) {
        self.part = part as f32;
    }

    fn vertex(&mut self, pos: Vec3, normal: Vec3, material: &Material) -> u32 {
        let pos = self.transform.transform_point3(pos);
        let normal = self.transform.transform_vector3(normal).normalize_or_zero();
        self.vertices.push(Vertex {
            pos: pos.to_array(),
            normal: normal.to_array(),
            color: [
                material.color[0],
                material.color[1],
                material.color[2],
                material.alpha,
            ],
            mat: [
                material.metallic,
                material.roughness,
                material.emissive,
                self.part,
            ],
        });
        (self.vertices.len() - 1) as u32
    }

    fn triangle(&mut self, a: u32, b: u32, c: u32, material: &Material) {
        let target = if material.alpha < 0.999 {
            &mut self.transparent
        } else {
            &mut self.opaque
        };
        target.extend_from_slice(&[a, b, c]);
    }

    /// A flat four-sided face. The corners go around the face.
    pub fn quad(&mut self, corners: [Vec3; 4], normal: Vec3, material: &Material) {
        let indices = corners.map(|corner| self.vertex(corner, normal, material));
        self.triangle(indices[0], indices[1], indices[2], material);
        self.triangle(indices[0], indices[2], indices[3], material);
    }

    /// A box given by its centre and half its size along each axis.
    pub fn cuboid(&mut self, center: Vec3, half: Vec3, material: &Material) {
        let axes = [Vec3::X, Vec3::Y, Vec3::Z];
        for axis in 0..3 {
            let (u, v) = (axes[(axis + 1) % 3], axes[(axis + 2) % 3]);
            let (hu, hv) = (half[(axis + 1) % 3], half[(axis + 2) % 3]);
            for side in [-1.0f32, 1.0] {
                let normal = axes[axis] * side;
                let face = center + normal * half[axis];
                self.quad(
                    [
                        face - u * hu - v * hv,
                        face + u * hu - v * hv,
                        face + u * hu + v * hv,
                        face - u * hu + v * hv,
                    ],
                    normal,
                    material,
                );
            }
        }
    }

    /// Two unit vectors at right angles to `axis` and to each other.
    fn basis(axis: Vec3) -> (Vec3, Vec3) {
        let helper = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let u = axis.cross(helper).normalize();
        (u, axis.cross(u))
    }

    /// A flat disc facing along `normal`.
    pub fn disc(&mut self, center: Vec3, normal: Vec3, radius: f32, segments: u32, material: &Material) {
        let normal = normal.normalize();
        let (u, v) = Self::basis(normal);
        let middle = self.vertex(center, normal, material);
        let rim: Vec<u32> = (0..segments)
            .map(|segment| {
                let angle = segment as f32 / segments as f32 * TAU;
                self.vertex(
                    center + (u * angle.cos() + v * angle.sin()) * radius,
                    normal,
                    material,
                )
            })
            .collect();
        for segment in 0..segments as usize {
            self.triangle(middle, rim[segment], rim[(segment + 1) % rim.len()], material);
        }
    }

    /// A flat ring facing along `normal`.
    pub fn ring(
        &mut self,
        center: Vec3,
        normal: Vec3,
        inner: f32,
        outer: f32,
        segments: u32,
        material: &Material,
    ) {
        let normal = normal.normalize();
        let (u, v) = Self::basis(normal);
        let mut previous: Option<(u32, u32)> = None;
        let mut first: Option<(u32, u32)> = None;
        for segment in 0..segments {
            let angle = segment as f32 / segments as f32 * TAU;
            let direction = u * angle.cos() + v * angle.sin();
            let pair = (
                self.vertex(center + direction * inner, normal, material),
                self.vertex(center + direction * outer, normal, material),
            );
            if let Some(last) = previous {
                self.triangle(last.0, last.1, pair.1, material);
                self.triangle(last.0, pair.1, pair.0, material);
            }
            first.get_or_insert(pair);
            previous = Some(pair);
        }
        if let (Some(last), Some(start)) = (previous, first) {
            self.triangle(last.0, last.1, start.1, material);
            self.triangle(last.0, start.1, start.0, material);
        }
    }

    /// A surface of revolution. `profile` lists (distance along the axis, radius) from the
    /// origin on. `material_of` gives the material of each profile step and each slice around,
    /// which is how colour bands and stripes are made. With `smooth` the surface is shaded as
    /// one curve; without it every step of the profile has its own crisp edge.
    pub fn lathe(
        &mut self,
        origin: Vec3,
        axis: Vec3,
        profile: &[(f32, f32)],
        slices: u32,
        smooth: bool,
        material_of: &dyn Fn(usize, u32) -> Material,
    ) {
        let axis = axis.normalize();
        let (u, v) = Self::basis(axis);
        // The outward direction of each profile step, in (along the axis, away from it).
        let step_normal = |step: usize| -> (f32, f32) {
            let (a0, r0) = profile[step];
            let (a1, r1) = profile[step + 1];
            let (da, dr) = (a1 - a0, r1 - r0);
            let length = (da * da + dr * dr).sqrt().max(1e-6);
            (-dr / length, da / length)
        };
        let steps = profile.len() - 1;
        let point_normal = |point: usize, step: usize| -> (f32, f32) {
            if !smooth {
                return step_normal(step);
            }
            let before = step_normal(point.saturating_sub(1).min(steps - 1));
            let after = step_normal(point.min(steps - 1));
            let (along, away) = (before.0 + after.0, before.1 + after.1);
            let length = (along * along + away * away).sqrt().max(1e-6);
            (along / length, away / length)
        };

        for step in 0..steps {
            let normals = [point_normal(step, step), point_normal(step + 1, step)];
            for slice in 0..slices {
                let material = material_of(step, slice);
                let angles = [
                    slice as f32 / slices as f32 * TAU,
                    (slice + 1) as f32 / slices as f32 * TAU,
                ];
                let mut corner = |point: usize, angle: f32| -> u32 {
                    let (along, radius) = profile[step + point];
                    let radial = u * angle.cos() + v * angle.sin();
                    let (normal_along, normal_away) = normals[point];
                    self.vertex(
                        origin + axis * along + radial * radius,
                        axis * normal_along + radial * normal_away,
                        &material,
                    )
                };
                let a = corner(0, angles[0]);
                let b = corner(0, angles[1]);
                let c = corner(1, angles[1]);
                let d = corner(1, angles[0]);
                self.triangle(a, b, c, &material);
                self.triangle(a, c, d, &material);
            }
        }
    }

    /// A cylinder from `a` to `b`, with flat ends where asked for.
    #[allow(clippy::too_many_arguments)]
    pub fn cylinder(
        &mut self,
        a: Vec3,
        b: Vec3,
        radius: f32,
        slices: u32,
        material: &Material,
        cap_a: bool,
        cap_b: bool,
    ) {
        let length = (b - a).length();
        if length < 1e-6 {
            return;
        }
        let axis = (b - a) / length;
        let material = *material;
        self.lathe(
            a,
            axis,
            &[(0.0, radius), (length, radius)],
            slices,
            false,
            &|_, _| material,
        );
        if cap_a {
            self.disc(a, -axis, radius, slices, &material);
        }
        if cap_b {
            self.disc(b, axis, radius, slices, &material);
        }
    }

    pub fn sphere(&mut self, center: Vec3, radius: f32, slices: u32, material: &Material) {
        let stacks = (slices / 2).max(3);
        let profile: Vec<(f32, f32)> = (0..=stacks)
            .map(|stack| {
                let angle = stack as f32 / stacks as f32 * std::f32::consts::PI;
                (radius * (1.0 - angle.cos()), (radius * angle.sin()).max(1e-4))
            })
            .collect();
        let material = *material;
        self.lathe(
            center - Vec3::Y * radius,
            Vec3::Y,
            &profile,
            slices,
            true,
            &|_, _| material,
        );
    }

    /// A round wire along a path, such as a component lead bent into shape.
    pub fn tube(&mut self, path: &[Vec3], radius: f32, material: &Material) {
        if path.len() < 2 {
            return;
        }
        for pair in path.windows(2) {
            self.cylinder(pair[0], pair[1], radius, 8, material, false, false);
        }
        let last = path.len() - 1;
        for point in &path[1..last] {
            self.sphere(*point, radius, 8, material);
        }
        self.disc(path[0], path[0] - path[1], radius, 8, material);
        self.disc(path[last], path[last] - path[last - 1], radius, 8, material);
    }

    /// A convex outline in the horizontal plane, given as (x, z), raised from `bottom` to `top`.
    pub fn prism(&mut self, outline: &[(f32, f32)], bottom: f32, top: f32, material: &Material) {
        let count = outline.len();
        if count < 3 {
            return;
        }
        // Which way round the outline goes decides which side of each wall is the outside.
        let area: f32 = (0..count)
            .map(|index| {
                let (x0, z0) = outline[index];
                let (x1, z1) = outline[(index + 1) % count];
                x0 * z1 - x1 * z0
            })
            .sum();
        let outward = if area > 0.0 { 1.0 } else { -1.0 };
        for index in 0..count {
            let (x0, z0) = outline[index];
            let (x1, z1) = outline[(index + 1) % count];
            let normal = Vec3::new(z1 - z0, 0.0, -(x1 - x0)) * outward;
            self.quad(
                [
                    Vec3::new(x0, bottom, z0),
                    Vec3::new(x1, bottom, z1),
                    Vec3::new(x1, top, z1),
                    Vec3::new(x0, top, z0),
                ],
                normal,
                material,
            );
        }
        for (height, normal) in [(top, Vec3::Y), (bottom, -Vec3::Y)] {
            let rim: Vec<u32> = outline
                .iter()
                .map(|&(x, z)| self.vertex(Vec3::new(x, height, z), normal, material))
                .collect();
            for index in 1..count - 1 {
                self.triangle(rim[0], rim[index], rim[index + 1], material);
            }
        }
    }

    /// A sheet of `columns` by `rows` points, each with its own place, normal and material:
    /// a surface whose shape and colour are worked out point by point. `through` says whether
    /// it is see-through, whatever its points say.
    pub fn sheet(
        &mut self,
        columns: usize,
        rows: usize,
        through: bool,
        point: &dyn Fn(usize, usize) -> (Vec3, Vec3, Material),
    ) {
        let mut indices = Vec::with_capacity(columns * rows);
        for row in 0..rows {
            for column in 0..columns {
                let (pos, normal, material) = point(column, row);
                indices.push(self.vertex(pos, normal, &material));
            }
        }
        let target = if through {
            &mut self.transparent
        } else {
            &mut self.opaque
        };
        for row in 0..rows.saturating_sub(1) {
            for column in 0..columns.saturating_sub(1) {
                let a = indices[row * columns + column];
                let b = indices[row * columns + column + 1];
                let c = indices[(row + 1) * columns + column + 1];
                let d = indices[(row + 1) * columns + column];
                target.extend_from_slice(&[a, b, c, a, c, d]);
            }
        }
    }

    /// A flat strip lying on the board from one point to another, such as a copper trace.
    pub fn ribbon(&mut self, from: (f32, f32), to: (f32, f32), width: f32, height: f32, material: &Material) {
        let a = Vec3::new(from.0, height, from.1);
        let b = Vec3::new(to.0, height, to.1);
        let along = b - a;
        if along.length_squared() < 1e-8 {
            return;
        }
        let side = Vec3::new(-along.z, 0.0, along.x).normalize() * (0.5 * width);
        self.quad([a - side, b - side, b + side, a + side], Vec3::Y, material);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every triangle of a closed solid must face away from the solid's middle.
    fn outward_share(builder: &MeshBuilder, center: Vec3) -> f32 {
        let mut outward = 0;
        let triangles = builder.opaque.len() / 3;
        for triangle in builder.opaque.chunks_exact(3) {
            let corner = |index: u32| Vec3::from_array(builder.vertices[index as usize].pos);
            let normal = Vec3::from_array(builder.vertices[triangle[0] as usize].normal);
            let middle = (corner(triangle[0]) + corner(triangle[1]) + corner(triangle[2])) / 3.0;
            if normal.dot(middle - center) > 0.0 {
                outward += 1;
            }
        }
        outward as f32 / triangles as f32
    }

    #[test]
    fn solids_have_normals_that_point_outward() {
        let material = Material::new([200, 200, 200], 0.5);

        let mut builder = MeshBuilder::new();
        builder.cuboid(Vec3::new(1.0, 2.0, 3.0), Vec3::new(1.0, 0.5, 2.0), &material);
        assert_eq!(builder.opaque.len(), 36);
        assert_eq!(outward_share(&builder, Vec3::new(1.0, 2.0, 3.0)), 1.0);

        let mut builder = MeshBuilder::new();
        builder.cylinder(Vec3::ZERO, Vec3::new(0.0, 2.0, 0.0), 0.5, 12, &material, true, true);
        assert_eq!(outward_share(&builder, Vec3::new(0.0, 1.0, 0.0)), 1.0);

        let mut builder = MeshBuilder::new();
        builder.sphere(Vec3::new(3.0, 0.0, 0.0), 1.0, 12, &material);
        assert_eq!(outward_share(&builder, Vec3::new(3.0, 0.0, 0.0)), 1.0);

        // Both ways round the outline give the same solid.
        for outline in [
            [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
            [(0.0, 1.0), (2.0, 1.0), (2.0, 0.0), (0.0, 0.0)],
        ] {
            let mut builder = MeshBuilder::new();
            builder.prism(&outline, 0.0, 1.0, &material);
            assert_eq!(outward_share(&builder, Vec3::new(1.0, 0.5, 0.5)), 1.0);
        }
    }

    #[test]
    fn see_through_materials_are_kept_apart() {
        let mut builder = MeshBuilder::new();
        builder.cuboid(Vec3::ZERO, Vec3::ONE, &Material::new([255, 0, 0], 0.2).alpha(0.4));
        assert!(builder.opaque.is_empty());
        assert_eq!(builder.transparent.len(), 36);
    }
}
