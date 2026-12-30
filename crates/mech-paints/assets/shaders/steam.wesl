// A column of steam on one upright card: it boils upward, spreads, and is lit from the sun's side.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Steam {
    // Toward the sun. w tells one column from another.
    sun: vec4<f32>,
    // The light on it, and in the shade.
    bright: vec4<f32>,
    dim: vec4<f32>,
}

@group(3) @binding(0) var<uniform> steam: Steam;
@group(3) @binding(1) var maps: texture_2d<f32>;
@group(3) @binding(2) var maps_sampler: sampler;

fn boil(p: vec2<f32>) -> f32 {
    return textureSample(maps, maps_sampler, p).r * 0.66 + textureSample(maps, maps_sampler, p * 2.3 + 0.37).r * 0.34;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // The tag is how hard it blows, from 0 to 1.
    let force = f32(mesh_functions::get_tag(in.instance_index) & 1023u) / 1023.0;
    let up = 1.0 - in.uv.y;
    let x = in.uv.x * 2.0 - 1.0;
    let t = globals.time;
    let seed = steam.sun.w;
    // A jet at the foot, that slows and billows out toward its top.
    let sway = (boil(vec2(seed, up * 0.4 - t * 0.09)) - 0.5) * 0.55 * up;
    let wide = 0.24 + 0.6 * pow(up, 0.7);
    let q = (x + sway) / wide;
    // The card is about two and a half times as high as it is wide.
    let p = vec2(x * 0.55 + seed, up * 1.35 - t * 0.42);
    let puff = boil(p);
    // Rounder toward the light: what is denser a step away from it is in front of this.
    let right = normalize(vec3(view.world_from_view[0].x, 0.0, view.world_from_view[0].z));
    let side = dot(right, steam.sun.xyz);
    let bump = boil(p + vec2(0.035 * sign(side), 0.03)) - puff;
    let top = force * 1.05;
    let body = (1.0 - q * q) * 1.15 + (puff - 0.5) * 1.5 - 0.12 - smoothstep(top - 0.4, top, up) * 1.8;
    let jet = exp(-up * 7.0) * (1.0 - smoothstep(0.5, 1.0, abs(q)));
    let a = smoothstep(0.0, 0.85, body + jet) * smoothstep(1.0, 0.8, abs(x)) * smoothstep(0.0, 0.05, force) * smoothstep(0.0, 0.02, up);
    let lit = clamp(0.5 + side * q * 0.42 - bump * 1.7 + (puff - 0.5) * 0.35, 0.0, 1.0);
    let color = mix(steam.dim.rgb, steam.bright.rgb, lit * lit) + vec3(0.1, 0.25, 0.32) * jet;
    return vec4(color, a * (0.93 - 0.4 * up));
}
