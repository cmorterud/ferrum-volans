// Metal that glows because air rubs on it: brightest where it faces the wind and at its front and its rims, and
// drawn out into streaks along its sides. It lies on the hull itself, over its paint, and only adds light.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::globals;

struct Scorch {
    // The middle of what falls, across the wind, and half its size there.
    middle: vec4<f32>,
    // How far behind its front it is still hot, and how many meters one repeat of the grain covers.
    reach: vec4<f32>,
}

@group(3) @binding(0) var<uniform> scorch: Scorch;
@group(3) @binding(1) var threads: texture_2d<f32>;
@group(3) @binding(2) var threads_sampler: sampler;

// What metal shines like, from dull red at 0.2 to white above 1.
fn glow(hot: f32) -> vec3<f32> {
    let red = vec3(0.8, 0.055, 0.008) * smoothstep(0.05, 0.5, hot);
    let orange = vec3(1.6, 0.5, 0.05) * smoothstep(0.42, 0.9, hot);
    let white = vec3(2.6, 2.3, 1.6) * smoothstep(0.8, 1.35, hot);
    return red + orange + white;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // How hot it is, and above that where its front is.
    let tag = mesh_functions::get_tag(in.instance_index);
    let force = f32(tag & 1023u) / 1023.0;
    let front = f32(tag >> 10u) - 16384.0;
    let p = in.world_position.xyz;
    let n = normalize(in.world_normal);
    // The wind comes from -z.
    let meets = max(-n.z, 0.0);
    let back = exp(-max(p.z - front, 0.0) / scorch.reach.x);
    let out = length((p.xy - scorch.middle.xy) / scorch.middle.zw);
    let rim = smoothstep(0.35, 1.1, out);
    // Along the sides it streaks with the wind, and on what faces that it creeps outward.
    let round = select(p.x + p.y * 0.3, p.y + p.x * 0.3, abs(n.x) > abs(n.y));
    let along = vec2(round / scorch.reach.y, p.z / scorch.reach.y * 0.35 - globals.time * 0.35);
    let across = vec2(atan2(p.y - scorch.middle.y, p.x - scorch.middle.x) * 1.9, out * 0.6 - globals.time * 0.16);
    let streaks = textureSample(threads, threads_sampler, along).b;
    let creeps = textureSample(threads, threads_sampler, across).b;
    let grain = mix(streaks, creeps, smoothstep(0.4, 0.8, meets));
    let hot = force * back * (0.24 + 0.5 * meets) * (0.22 + 1.05 * rim * rim) * (0.35 + 1.3 * grain);
    return vec4(glow(hot) * smoothstep(0.02, 0.2, force), 0.0);
}
