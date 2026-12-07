// The 3D bench: physically based shading of the parts, shadows from one key light, the light
// that LEDs throw on what is around them, and the false colours of the thermal camera.

struct Globals {
    view_proj: mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    // xyz: direction towards the key light. w: how dark its shadows are.
    light_dir: vec4<f32>,
    // rgb: key light. w: strength of the light from the surroundings.
    light_color: vec4<f32>,
    // x: 1 for the thermal camera. y, z: temperatures at the ends of its colour scale. w: time.
    params: vec4<f32>,
    // rgb: background, which distant things fade into. w: how quickly.
    fog: vec4<f32>,
    // x: number of LED lights. y: number of hot spots. z: number of parts casting contact shade.
    counts: vec4<u32>,
    lights_pos: array<vec4<f32>, 16>,
    lights_col: array<vec4<f32>, 16>,
    // xyz: where a hot part stands. w: how far above ambient it is.
    hot: array<vec4<f32>, 32>,
    // Per part. x: glow. y: temperature. z: 1 when burnt. w: highlight.
    parts: array<vec4<f32>, 256>,
    // Per part. x: how far it has risen out of the board, 0 to 1 and a little beyond.
    rise: array<vec4<f32>, 256>,
    // xy: where a part stands on the board. z: how wide its footprint is. w: how dark under it.
    spots: array<vec4<f32>, 64>,
};

@group(0) @binding(0) var<uniform> g: Globals;
@group(1) @binding(0) var shadow_map: texture_depth_2d;
@group(1) @binding(1) var shadow_sampler: sampler_comparison;

const PI: f32 = 3.14159265;
const PART_WIRE: u32 = 254u;
const PART_DESK: u32 = 255u;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) mat: vec4<f32>,
};

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) mat: vec4<f32>,
    @location(4) shadow: vec3<f32>,
};

// Parts grow out of the board when the 3D view opens. The board, the traces and the desk
// stay where they are.
fn risen(place: vec3<f32>, part: f32) -> vec3<f32> {
    let index = u32(part + 0.5);
    if (index >= 1u && index <= 253u) {
        let rise = g.rise[index].x;
        // A part that has not begun to rise is kept under the desk. Pressed flat on the board,
        // all its faces would lie in one plane and flicker through each other.
        let waiting = 1.0 - step(0.015, rise);
        return vec3<f32>(place.x, place.y * rise - 3.0 * waiting, place.z);
    }
    return place;
}

@vertex
fn vs_main(input: VsIn) -> VsOut {
    var in = input;
    in.pos = risen(input.pos, input.mat.w);
    var out: VsOut;
    out.clip = g.view_proj * vec4<f32>(in.pos, 1.0);
    out.world = in.pos;
    out.normal = in.normal;
    out.color = in.color;
    out.mat = in.mat;
    // Looking up the shadow a little way off the surface keeps a surface from shadowing itself.
    let lit = g.light_view_proj * vec4<f32>(in.pos + in.normal * 0.05, 1.0);
    out.shadow = vec3<f32>(lit.xy * vec2<f32>(0.5, -0.5) + vec2<f32>(0.5, 0.5), lit.z);
    return out;
}

@vertex
fn vs_shadow(in: VsIn) -> @builtin(position) vec4<f32> {
    return g.light_view_proj * vec4<f32>(risen(in.pos, in.mat.w), 1.0);
}

// Where a part stands, little light reaches the board: the soft dark patch that makes a
// thing look as if it rests on a surface instead of floating over it.
fn contact_light(place: vec3<f32>) -> f32 {
    var light = 1.0;
    let count = g.counts.z;
    for (var i = 0u; i < count; i++) {
        let spot = g.spots[i];
        let offset = place.xz - spot.xy;
        light *= 1.0 - spot.w * exp(-dot(offset, offset) / (spot.z * spot.z));
    }
    return light;
}

fn shadow_at(place: vec3<f32>) -> f32 {
    if (place.x <= 0.0 || place.x >= 1.0 || place.y <= 0.0 || place.y >= 1.0 || place.z >= 1.0) {
        return 1.0;
    }
    // Sixteen looks in a spiral around the point, turned by a different amount at every
    // pixel: the edge of a shadow comes out soft, as under a wide lamp, without banding.
    let texel = 1.0 / 2048.0;
    let turn = 6.2831853 * fract(52.9829189 * fract(dot(floor(place.xy * 2048.0 * 4.0), vec2<f32>(0.06711056, 0.00583715))));
    var lit = 0.0;
    for (var i = 0; i < 16; i++) {
        let radius = sqrt((f32(i) + 0.5) / 16.0) * 3.2;
        let angle = f32(i) * 2.3999632 + turn;
        let offset = vec2<f32>(cos(angle), sin(angle)) * radius * texel;
        lit += textureSampleCompareLevel(shadow_map, shadow_sampler, place.xy + offset, place.z - 0.0014);
    }
    return lit / 16.0;
}

// Light arriving from one direction, for a surface of the given material.
fn shade(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, base: vec3<f32>, metallic: f32, rough: f32) -> vec3<f32> {
    let h = normalize(v + l);
    let ndl = max(dot(n, l), 0.0);
    let ndv = max(dot(n, v), 1e-4);
    let ndh = max(dot(n, h), 0.0);
    let vdh = max(dot(v, h), 0.0);
    let a = rough * rough;
    let a2 = a * a;
    let spread = ndh * ndh * (a2 - 1.0) + 1.0;
    let distribution = a2 / (PI * spread * spread);
    let k = (rough + 1.0) * (rough + 1.0) / 8.0;
    let visibility = (ndv / (ndv * (1.0 - k) + k)) * (ndl / (ndl * (1.0 - k) + k));
    let f0 = mix(vec3<f32>(0.04), base, metallic);
    let fresnel = f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - vdh, 5.0);
    let specular = distribution * visibility * fresnel / (4.0 * ndv * ndl + 1e-4);
    let diffuse = (vec3<f32>(1.0) - fresnel) * (1.0 - metallic) * base / PI;
    return (diffuse + specular) * ndl;
}

fn soft_box(direction: vec3<f32>, towards: vec3<f32>, size: f32) -> f32 {
    return smoothstep(1.0 - size, 1.0 - size * 0.35, dot(direction, towards));
}

// What a mirror would show: a studio with two soft lights over a dark floor. Metal has nothing
// to look like without it.
fn surroundings(direction: vec3<f32>, rough: f32) -> vec3<f32> {
    let height = direction.y;
    let floor_color = vec3<f32>(0.035, 0.05, 0.075);
    let wall_color = vec3<f32>(0.30, 0.38, 0.50);
    var color = mix(floor_color, wall_color, smoothstep(-0.25, 0.85, height));
    // A band of light around the horizon: the sides of metal cases reflect it.
    color += vec3<f32>(0.34, 0.37, 0.42) * exp(-pow((height - 0.08) / 0.32, 2.0));
    let blur = 0.10 + rough * 0.75;
    color += vec3<f32>(1.0, 0.95, 0.86) * 2.6 * soft_box(direction, normalize(vec3<f32>(-0.45, 0.82, 0.36)), blur);
    color += vec3<f32>(0.55, 0.72, 1.0) * 1.1 * soft_box(direction, normalize(vec3<f32>(0.7, 0.42, -0.58)), blur);
    return color;
}

// Ironbow, as thermal cameras show heat: black, violet, red, orange, yellow, white.
fn heat_color(amount: f32) -> vec3<f32> {
    let t = clamp(amount, 0.0, 1.0);
    let c0 = vec3<f32>(0.031, 0.024, 0.157);
    let c1 = vec3<f32>(0.275, 0.039, 0.510);
    let c2 = vec3<f32>(0.667, 0.078, 0.471);
    let c3 = vec3<f32>(0.922, 0.275, 0.157);
    let c4 = vec3<f32>(1.0, 0.627, 0.078);
    let c5 = vec3<f32>(1.0, 0.922, 0.353);
    let c6 = vec3<f32>(1.0, 1.0, 0.961);
    var color = mix(c0, c1, smoothstep(0.0, 0.18, t));
    color = mix(color, c2, smoothstep(0.18, 0.38, t));
    color = mix(color, c3, smoothstep(0.38, 0.58, t));
    color = mix(color, c4, smoothstep(0.58, 0.76, t));
    color = mix(color, c5, smoothstep(0.76, 0.90, t));
    color = mix(color, c6, smoothstep(0.90, 1.0, t));
    // The table is in display values; the picture is worked out in linear light.
    return pow(color, vec3<f32>(2.2));
}

// How far above ambient the board is at a point: heat spreads out from every hot part.
fn board_heat(place: vec3<f32>) -> f32 {
    var rise = 0.0;
    let count = g.counts.y;
    for (var i = 0u; i < count; i++) {
        let spot = g.hot[i];
        let offset = place.xz - spot.xz;
        rise += spot.w * 0.55 * exp(-dot(offset, offset) / 5.5);
    }
    return rise;
}

// Lines of a cutting mat: one every grid step, a stronger one every five.
fn mat_lines(place: vec2<f32>, spacing: f32, width: f32) -> f32 {
    let cell = abs(fract(place / spacing + vec2<f32>(0.5)) - vec2<f32>(0.5)) * spacing;
    let distance = min(cell.x, cell.y);
    let blur = fwidth(distance) + 0.0005;
    return 1.0 - smoothstep(width, width + blur * 1.5, distance);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let index = u32(in.mat.w + 0.5);
    let part = g.parts[min(index, 255u)];
    let to_camera = g.camera_pos.xyz - in.world;
    let distance = length(to_camera);
    let v = to_camera / distance;
    // Both sides of every triangle are drawn; a surface seen from behind is lit as if its
    // normal pointed at the viewer. (The models give outward normals but no fixed winding.)
    var n = normalize(in.normal);
    n = n * sign(dot(n, v) + 1e-6);

    // The lines of the desk mat are worked out for every pixel and used only on the desk:
    // screen-space derivatives may not sit inside a branch.
    let fine = mat_lines(in.world.xz, 1.0, 0.012);
    let coarse = mat_lines(in.world.xz, 5.0, 0.03);
    let reach = exp(-distance * 0.012);

    var base = in.color.rgb;
    var rough = clamp(in.mat.y, 0.06, 1.0);
    var metallic = in.mat.x;
    if (index == PART_DESK) {
        base += (vec3<f32>(0.0045, 0.0045, 0.005) * fine + vec3<f32>(0.013, 0.013, 0.015) * coarse) * reach;
    }
    // A burnt part is charred.
    base = mix(base, base * 0.06 + vec3<f32>(0.012), part.z * 0.92);
    rough = mix(rough, 0.95, part.z);
    metallic = mix(metallic, 0.0, part.z);

    if (g.params.x > 0.5) {
        var rise = part.y - g.params.y;
        if (index == 0u || index == PART_DESK || index == PART_WIRE) {
            rise = board_heat(in.world);
            if (index == PART_DESK) {
                rise *= 0.35;
            }
        }
        let amount = clamp(rise / max(g.params.z - g.params.y, 1.0), 0.0, 1.0);
        // Shape and rim are kept, so that a cold part can still be told from its neighbour,
        // and the lines of the desk still show where things are.
        let form = 0.55 + 0.45 * max(dot(n, normalize(vec3<f32>(0.3, 1.0, 0.45))), 0.0);
        var color = heat_color(0.05 + 0.95 * amount) * form;
        color += vec3<f32>(0.035, 0.03, 0.09) * pow(1.0 - max(dot(n, v), 0.0), 2.5);
        if (index == PART_DESK) {
            color += vec3<f32>(0.004, 0.003, 0.012) * (fine + 2.0 * coarse) * reach;
        }
        color += vec3<f32>(1.0, 0.72, 0.16) * part.w * 0.6 * pow(1.0 - max(dot(n, v), 0.0), 2.0);
        return vec4<f32>(color, max(in.color.a, 0.92));
    }

    let l = normalize(g.light_dir.xyz);
    let lit = mix(1.0, shadow_at(in.shadow), g.light_dir.w);
    var color = shade(n, v, l, base, metallic, rough) * g.light_color.rgb * lit;

    // LEDs light what is near them.
    let lights = g.counts.x;
    for (var i = 0u; i < lights; i++) {
        let lamp = g.lights_pos[i];
        let offset = lamp.xyz - in.world;
        let away = length(offset);
        let falloff = (1.0 / (1.0 + away * away * 0.32)) * (1.0 - smoothstep(lamp.w * 0.45, lamp.w, away));
        color += shade(n, v, offset / max(away, 1e-3), base, metallic, rough) * g.lights_col[i].rgb * falloff;
    }

    // Light from the surroundings.
    let f0 = mix(vec3<f32>(0.04), base, metallic);
    let glance = pow(1.0 - max(dot(n, v), 0.0), 5.0);
    let mirror = f0 + (max(vec3<f32>(1.0 - rough), f0) - f0) * glance;
    let sky = mix(vec3<f32>(0.085, 0.08, 0.078), vec3<f32>(0.40, 0.47, 0.58), n.y * 0.5 + 0.5);
    let ambient = g.light_color.w;
    color += base * (1.0 - metallic) * sky * ambient * (0.6 + 0.4 * lit);
    color += surroundings(reflect(-v, n), rough) * mirror * ambient * mix(1.0, 0.3, rough) * (0.55 + 0.45 * lit);

    if (index == 0u || index == PART_WIRE) {
        color *= contact_light(in.world);
    }
    // Light the surface gives off itself.
    color += base * in.mat.z * part.x;
    // The selected part has an amber rim; the one pointed at, a fainter one.
    color += vec3<f32>(1.0, 0.70, 0.14) * part.w * (0.03 + 0.7 * pow(1.0 - max(dot(n, v), 0.0), 2.6));

    let haze = 1.0 - exp(-pow(distance * g.fog.w, 2.0));
    color = mix(color, g.fog.rgb, haze);
    return vec4<f32>(color, in.color.a);
}
