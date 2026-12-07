// After the scene is drawn: bright things bloom, and the result is tone-mapped for the screen.

struct Post {
    // x: bloom strength. y: exposure. z: 1 for the thermal camera, which is shown as it is.
    // w: how dark the corners get.
    settings: vec4<f32>,
};

@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;
@group(1) @binding(0) var bloom: texture_2d<f32>;
@group(1) @binding(1) var<uniform> post: Post;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

// One triangle that covers the whole target.
@vertex
fn vs_full(@builtin(vertex_index) index: u32) -> VsOut {
    var out: VsOut;
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    out.clip = vec4<f32>(corner * 2.0 - vec2<f32>(1.0), 0.0, 1.0);
    out.uv = vec2<f32>(corner.x, 1.0 - corner.y);
    return out;
}

fn box_blur(uv: vec2<f32>, reach: f32) -> vec3<f32> {
    let texel = reach / vec2<f32>(textureDimensions(source));
    var sum = textureSample(source, source_sampler, uv + texel * vec2<f32>(-1.0, -1.0)).rgb;
    sum += textureSample(source, source_sampler, uv + texel * vec2<f32>(1.0, -1.0)).rgb;
    sum += textureSample(source, source_sampler, uv + texel * vec2<f32>(-1.0, 1.0)).rgb;
    sum += textureSample(source, source_sampler, uv + texel * vec2<f32>(1.0, 1.0)).rgb;
    return sum * 0.25;
}

// Keeps only what is brighter than white, at half the size.
@fragment
fn fs_bright(in: VsOut) -> @location(0) vec4<f32> {
    let color = min(box_blur(in.uv, 1.0), vec3<f32>(60.0));
    let brightest = max(color.r, max(color.g, color.b));
    let over = max(brightest - 1.0, 0.0) / max(brightest, 1e-4);
    return vec4<f32>(color * over, 1.0);
}

@fragment
fn fs_down(in: VsOut) -> @location(0) vec4<f32> {
    return vec4<f32>(box_blur(in.uv, 1.0), 1.0);
}

// Added onto the next larger level.
@fragment
fn fs_up(in: VsOut) -> @location(0) vec4<f32> {
    return vec4<f32>(box_blur(in.uv, 0.75), 1.0);
}

// Filmic tone curve (Narkowicz's fit of ACES).
fn tone(color: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((color * (a * color + b)) / (color * (c * color + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fs_final(in: VsOut) -> @location(0) vec4<f32> {
    let scene = textureSample(source, source_sampler, in.uv).rgb;
    let glow = textureSample(bloom, source_sampler, in.uv).rgb;
    var color = scene + glow * post.settings.x;
    if (post.settings.z < 0.5) {
        color = tone(color * post.settings.y);
    } else {
        color = clamp(color, vec3<f32>(0.0), vec3<f32>(1.0));
    }
    let offset = in.uv - vec2<f32>(0.5);
    color *= 1.0 - dot(offset, offset) * post.settings.w;
    return vec4<f32>(color, 1.0);
}
