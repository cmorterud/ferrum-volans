// Everything in the star forge that is hot enough to give off its own light and moves: the metal in
// the channels, its light on the deck, the stream out of the ladle, and flames.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

// x is which of the four it is, as places/forge.rs has them.
@group(3) @binding(0) var<uniform> kind: vec4<f32>;
// Folds of heat, how far from a crack in the crust, and grain.
@group(3) @binding(1) var fire: texture_2d<f32>;
@group(3) @binding(2) var fire_sampler: sampler;

// From front to back of the wave, in metres. The simulation's is the same.
const WAVE = 120.0;

fn hue(hot: f32) -> vec3<f32> {
    let low = mix(vec3(0.05, 0.004, 0.001), vec3(1.1, 0.15, 0.012), smoothstep(0.05, 0.5, hot));
    return mix(low, vec3(3.0, 1.25, 0.28), smoothstep(0.45, 1.0, hot));
}

// How much of the wave is over a place that far along the channels: all at its front, less behind.
fn wave(tag: u32, along: f32) -> f32 {
    let behind = f32(tag & 0xffffu) * 0.5 - along;
    return smoothstep(-7.0, 1.0, behind) * smoothstep(WAVE, WAVE * 0.35, behind) * step(1.0, f32(tag & 0xffffu));
}

fn sheet(p: vec2<f32>, course: vec2<f32>, bed: vec2<f32>, tag: u32) -> vec3<f32> {
    let way = vec2(cos(bed.x), sin(bed.x));
    // It runs, but never far from where it was: two pictures take turns.
    let beat = globals.time * 0.09;
    let one = fract(beat);
    let two = fract(beat + 0.5);
    let q = p / 74.0;
    let a = textureSample(fire, fire_sampler, q - way * one * 0.75);
    let b = textureSample(fire, fire_sampler, q - way * two * 0.75 + 0.37);
    let m = mix(a, b, abs(one * 2.0 - 1.0)).rgb;
    let fine = textureSample(fire, fire_sampler, p / 17.0 - way * globals.time * 0.05).rgb;
    let come = wave(tag, course.y);
    // The pool heats up while the ladle gets ready.
    let ready = f32((tag >> 16u) & 1023u) / 1023.0 * smoothstep(110.0, 10.0, course.y);
    // Slag gathers along the sides.
    let slag = smoothstep(9.0, 0.0, bed.y - abs(course.x) + (m.b - 0.5) * 9.0);
    let crack = smoothstep(0.2, 0.0, m.g) * 0.34 + smoothstep(0.22, 0.0, fine.g) * 0.1;
    var hot = 0.12 + m.r * 0.62 + crack + (fine.r - 0.5) * 0.2 - slag * 0.4;
    hot += come * 0.42 + ready * 0.34;
    return hue(clamp(hot, 0.0, 1.0)) * (0.85 + come * 0.45 + ready * 0.25);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let tag = mesh_functions::get_tag(in.instance_index);
    let which = u32(kind.x);
    let away = distance(in.world_position.xyz, view.world_position);
    let clear = exp(-away * 0.00022);
    let t = globals.time;
    @if(VERTEX_UVS_B) {
        if which == 0u {
            return vec4(mix(vec3(0.16, 0.055, 0.02), sheet(in.world_position.xz, in.uv, in.uv_b, tag), clear), 1.0);
        }
        // Its light on the deck, most of it close by.
        let off = clamp(in.uv.x / in.uv_b.y, 0.0, 1.0);
        let come = wave(tag, in.uv.y);
        let grain = textureSample(fire, fire_sampler, in.world_position.xz / 31.0).b;
        let near = (1.0 - off) * (1.0 - off) * (0.7 + 0.6 * grain);
        return vec4(mix(vec3(0.3, 0.05, 0.007), vec3(1.5, 0.52, 0.1), come) * near * clear, 0.0);
    }
    if which == 2u {
        // Metal that falls: drawn out into strings, and brightest where it is thick.
        let at = vec2(in.uv.x * 2.0, in.uv.y * 0.9 - t * 1.5);
        let strings = textureSample(fire, fire_sampler, at).rgb;
        let fine = textureSample(fire, fire_sampler, at * vec2(3.0, 1.3) - vec2(0.0, t * 0.6)).r;
        let hot = clamp(0.5 + strings.r * 0.42 + (fine - 0.5) * 0.45, 0.0, 1.0);
        return vec4(hue(hot) * 1.5, 1.0);
    }
    // A flame on a card. Like the light on the deck it only adds to what is behind it. Its foot is at the bottom, and its tongues tear off toward the top.
    let force = f32(tag & 1023u) / 1023.0;
    let up = 1.0 - in.uv.y;
    let x = in.uv.x * 2.0 - 1.0;
    // Every card burns in its own way.
    let seed = fract(dot(vec3(mesh_functions::get_world_from_local(in.instance_index)[3].xz, 1.0), vec3(0.0137, 0.0071, 0.3)));
    let big = textureSample(fire, fire_sampler, vec2(x * 0.17 + seed, up * 0.32 - t * 0.55)).rgb;
    let small = textureSample(fire, fire_sampler, vec2(x * 0.42 - seed, up * 0.75 - t * 1.05)).rgb;
    let sway = x + (big.r - 0.5) * 0.9 * up;
    let wide = mix(0.8, 0.22, up);
    let body = 1.0 - (sway * sway) / (wide * wide);
    let tongues = big.r * 0.75 + small.r * 0.55 - 0.62;
    let hot = clamp(body * 0.75 + tongues * 1.2 - up * 1.05 / max(force, 0.05) + 0.42, 0.0, 1.0);
    let ends = smoothstep(1.0, 0.75, abs(x)) * smoothstep(0.0, 0.04, up) * smoothstep(1.0, 0.8, up);
    let color = mix(vec3(0.7, 0.09, 0.006), vec3(1.9, 0.72, 0.14), smoothstep(0.3, 1.0, hot)) * smoothstep(0.0, 0.45, hot);
    return vec4(color * ends * smoothstep(0.0, 0.2, force) * clear, 0.0);
}
