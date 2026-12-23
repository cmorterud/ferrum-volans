// The weather over a giant planet: the sky with its towers of cloud, the sea of cloud below, and the
// skirts of mist where something stands in it. The light on all of it was worked out beforehand, by
// art/blender/cloud_textures.py, because the sun never moves there.

import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::{view, globals},
    view_transformations::position_world_to_clip,
};

struct Clouds {
    // Toward the sun. w is 0 for the sky, 1 for the sea and 2 for the mist.
    sun: vec4<f32>,
    // x is how high the clouds reach where the fight is.
    top: vec4<f32>,
}

@group(3) @binding(0) var<uniform> clouds: Clouds;
@group(3) @binding(1) var sky: texture_2d<f32>;
@group(3) @binding(2) var sky_sampler: sampler;
@group(3) @binding(3) var sea: texture_2d<f32>;
@group(3) @binding(4) var sea_sampler: sampler;

const PI = 3.14159265;
// How wide a tile of the sea is, near and as hills far off, and how the wind carries each.
const NEAR = 3200.0;
const FAR = 11900.0;
const WIND = vec2(9.0, 5.0);

fn near_uv(p: vec2<f32>) -> vec2<f32> { return (p - WIND * globals.time) / NEAR; }
fn far_uv(p: vec2<f32>) -> vec2<f32> { return (p - WIND * 0.6 * globals.time) / FAR + vec2(0.31, 0.62); }

// It lies low under the fight and heaps up beyond it.
fn hills(r: f32) -> f32 { return smoothstep(1300.0, 9000.0, r); }

fn height(p: vec2<f32>) -> f32 {
    let a = textureSampleLevel(sea, sea_sampler, near_uv(p), 2.0).b;
    let b = textureSampleLevel(sea, sea_sampler, far_uv(p), 2.0).b;
    let far = hills(length(p));
    return clouds.top.x - 44.0 + 60.0 * a + far * ((b - 0.25) * 620.0 + (a - 0.5) * 190.0);
}

@vertex
fn vertex(v: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vert = decompress_vertex(v, v.instance_index);
    var p = mesh_functions::mesh_position_local_to_world(mesh_functions::get_world_from_local(v.instance_index), vec4(vert.position, 1.0));
    if clouds.sun.w > 0.5 {
        // It gives way to a camera that sinks into it, which sees only grey by then, so that the mech
        // in front of it isn't hidden.
        p.y += height(p.xz) - 60.0 * smoothstep(clouds.top.x, clouds.top.x - 14.0, view.world_position.y);
    }
    out.world_position = p;
    out.position = position_world_to_clip(p.xyz);
    out.world_normal = vert.normal;
    out.uv = vert.uv;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = v.instance_index;
    return out;
}

fn hash(n: u32) -> f32 {
    var h = n * 0x8da6b343u;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    return f32((h ^ (h >> 15u)) >> 8u) / 16777216.0;
}

// Lightning deep down: three storms that each flash every few seconds, somewhere else each time.
fn lightning(p: vec2<f32>, wide: f32) -> f32 {
    var sum = 0.0;
    for (var i = 0u; i < 3u; i++) {
        let turn = globals.time / (3.7 + f32(i) * 1.9);
        let n = u32(turn) * 7u + i * 1013u;
        let since = fract(turn) * (3.7 + f32(i) * 1.9);
        let a = hash(n) * 2.0 * PI;
        let far = 350.0 + 3600.0 * hash(n + 1u) * hash(n + 2u);
        let away = p - vec2(cos(a), sin(a)) * far;
        let beat = exp(-since * 5.0) * (0.55 + 0.45 * cos(since * 47.0));
        sum += beat * exp(-dot(away, away) / (wide * wide));
    }
    return sum;
}

fn sky_at(d: vec3<f32>) -> vec3<f32> {
    let up = clamp(asin(clamp(d.y, 0.0, 1.0)) / (PI / 2.0), 0.0, 1.0);
    let uv = vec2(atan2(d.z, d.x) / (2.0 * PI) + 0.5, clamp(1.0 - pow(up, 0.6), 0.0006, 0.9994));
    return textureSampleLevel(sky, sky_sampler, uv, 0.0).rgb * 1.5;
}

// How far the camera has sunk into it, from 0 to 1.
fn sunk() -> f32 { return smoothstep(clouds.top.x + 4.0, clouds.top.x - 12.0, view.world_position.y); }

// Inside the cloud there is nothing to see but its own grey, and the flashes.
fn within(color: vec3<f32>) -> vec3<f32> {
    let deep = sunk();
    let flash = lightning(view.world_position.xz, 1500.0);
    return mix(color, vec3(0.3, 0.27, 0.32) + vec3(0.6, 0.65, 1.1) * flash, deep);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = in.world_position.xyz;
    let away = p - view.world_position;
    let d = normalize(away);
    let toward = max(dot(d, clouds.sun.xyz), 0.0);
    if clouds.sun.w < 0.5 {
        var color = sky_at(d);
        // The sun, behind what haze there is.
        let a = acos(min(toward, 1.0));
        color += vec3(1.0, 0.86, 0.62) * (6.0 * smoothstep(0.017, 0.011, a) + 0.5 * exp(-a * 22.0));
        return vec4(within(color), 1.0);
    }
    let a = textureSample(sea, sea_sampler, near_uv(p.xz));
    let b = textureSample(sea, sea_sampler, far_uv(p.xz));
    let fine = textureSample(sea, sea_sampler, (p.xz - WIND * 1.7 * globals.time) / 790.0 + 0.4);
    let range = length(away);
    let far = hills(length(p.xz));
    // Close by, smaller heaps show on the big ones.
    let close = 0.6 * smoothstep(2200.0, 300.0, range);
    let sun = mix(a.r, a.r * 0.45 + fine.r * 0.55, close) * mix(1.0, 0.35 + 0.8 * b.r, far * 0.8 + 0.2);
    let open = mix(a.g, a.g * fine.g * 1.5, close) * mix(1.0, 0.5 + 0.7 * b.g, far);
    let deep = mix(a.b, b.b, far * 0.6);
    var color = vec3(1.18, 0.9, 0.64) * sun * sun * (0.75 + 0.7 * pow(toward, 4.0));
    color += mix(vec3(0.15, 0.13, 0.215), vec3(0.25, 0.27, 0.37), open) * (0.3 + 0.85 * open);
    color *= 0.72 + 0.4 * deep;
    // Flashes shine through where the cloud is thin.
    color += vec3(0.75, 0.85, 1.7) * lightning(p.xz, 420.0) * (1.25 - deep) * 1.6;
    // It ends in the haze that the sky begins with.
    let haze = 1.0 - exp(-range / 9000.0 - pow(range / 15000.0, 4.0));
    color = mix(color, sky_at(vec3(d.x, 0.0, d.z)), haze);
    var alpha = 1.0;
    if clouds.sun.w > 1.5 {
        alpha = (1.0 - sunk()) * smoothstep(0.0, 1.0, in.uv.y + (fine.b - 0.5) * 1.1 * in.uv.y * (1.0 - in.uv.y) * 4.0);
    }
    return vec4(within(color), alpha);
}
