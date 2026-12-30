// What is inside a thing that was cut open or blown open, and how hot its edges are.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::forward_io::VertexOutput;

// x is which of these it is, as slice paint in severed.rs has them.
@group(3) @binding(0) var<uniform> kind: vec4<f32>;

fn hash(p: vec2<i32>) -> f32 {
    var h = (bitcast<u32>(p.x) * 0x8da6b343u) ^ (bitcast<u32>(p.y) * 0xd8163841u);
    h = (h ^ (h >> 13u)) * 0x5bd1e995u;
    h = h ^ (h >> 15u);
    return f32(h & 0xffffffu) / 16777215.0;
}

fn noise(p: vec2<f32>) -> f32 {
    let cell = vec2<i32>(floor(p));
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    let low = mix(hash(cell), hash(cell + vec2(1, 0)), s.x);
    let high = mix(hash(cell + vec2(0, 1)), hash(cell + vec2(1, 1)), s.x);
    return mix(low, high, s.y);
}

// Metal from cold, through red and orange, to white. Many times too bright, for the bloom.
fn hue(hot: f32) -> vec3<f32> {
    let red = vec3(0.9, 0.05, 0.004) * smoothstep(0.04, 0.4, hot);
    let orange = vec3(4.2, 0.95, 0.08) * smoothstep(0.3, 0.72, hot);
    let white = vec3(9.0, 6.4, 3.4) * smoothstep(0.7, 1.1, hot);
    return red + orange + white;
}

// The inside of a mech: frames, tubes and bundles of cable, cut straight through.
fn machine(p: vec2<f32>) -> vec3<f32> {
    let cell = floor(p / 0.85);
    let at = fract(p / 0.85) - 0.5;
    let one = hash(vec2<i32>(cell));
    let two = hash(vec2<i32>(cell) + vec2(71, 13));
    var color = mix(vec3(0.05, 0.052, 0.06), vec3(0.14, 0.135, 0.13), one);
    // Some cells are a tube, some a bundle, and the rest solid.
    let off = length(at);
    if two > 0.72 {
        color = mix(vec3(0.012), vec3(0.3, 0.29, 0.27), smoothstep(0.3, 0.33, off) * smoothstep(0.42, 0.39, off));
    } else if two < 0.3 {
        let small = fract(at * 4.0) - 0.5;
        let bundle = vec2<i32>(floor(at * 4.0)) + vec2<i32>(cell) * 5;
        let copper = mix(vec3(0.34, 0.13, 0.05), vec3(0.1, 0.1, 0.11), step(0.5, hash(bundle)));
        color = mix(copper, vec3(0.015), smoothstep(0.3, 0.4, length(small)));
    }
    let seam = max(abs(at.x), abs(at.y));
    return mix(color, vec3(0.02), smoothstep(0.46, 0.48, seam));
}

// The inside of a building: decks, and rooms between them.
fn rooms(p: vec3<f32>) -> vec3<f32> {
    let deck = fract(p.y / 4.0);
    let floor_at = i32(floor(p.y / 4.0));
    let slab = step(deck, 0.17);
    let along = p.x + p.z;
    let room = i32(floor(along / 5.5 + hash(vec2(floor_at, 3)) * 7.0));
    let wall = step(fract(along / 5.5 + hash(vec2(floor_at, 3)) * 7.0), 0.07);
    let tone = hash(vec2(room, floor_at));
    let depth = 0.35 + 0.65 * smoothstep(0.17, 0.9, deck);
    var color = mix(vec3(0.05, 0.056, 0.066), vec3(0.17, 0.155, 0.135), tone) * depth;
    color = mix(color, vec3(0.34, 0.325, 0.3), max(slab, wall * 0.7));
    return color * (0.55 + 0.6 * noise(vec2(along, p.y) * 1.3));
}

// The same cut straight across: rooms on both sides of a corridor, thick walls and columns.
fn storey(p: vec2<f32>) -> vec3<f32> {
    let row = i32(floor(p.y / 13.0));
    let across = fract(p.y / 13.0) * 13.0;
    let along = p.x / (5.0 + 3.0 * hash(vec2(row, 5))) + hash(vec2(row, 9));
    let room = vec2(i32(floor(along)), row);
    let corridor = across > 10.2;
    let tone = hash(room);
    var color = mix(vec3(0.05, 0.056, 0.066), vec3(0.2, 0.18, 0.15), tone * tone);
    // Some of them are full of pipes and machines.
    if tone > 0.66 && !corridor {
        color = machine(p * 0.6) * 1.3;
    }
    color = mix(color, vec3(0.1, 0.105, 0.115), f32(corridor));
    let wall = max(step(min(across, abs(across - 10.2)), 0.42), step(fract(along), 0.055) * f32(!corridor));
    let column = step(max(abs(fract(p.x / 9.0) - 0.5) * 9.0, min(across, 13.0 - across)), 1.1);
    color = mix(color, vec3(0.36, 0.345, 0.32), max(wall, column));
    return color * (0.6 + 0.55 * noise(p * 1.3));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let heat = f32(mesh_functions::get_tag(in.instance_index) & 255u) / 255.0;
    let which = u32(kind.x);
    let light = 0.55 + 0.45 * clamp(dot(normalize(in.world_normal), normalize(vec3(0.4, 0.75, 0.35))), -0.4, 1.0);
    if which == 1u {
        // The skin next to a cut. It only adds to the paint under it.
        let off = min(abs(in.uv.x) / in.uv.y, 1.0);
        let near = (1.0 - off) * (1.0 - off);
        return vec4(hue(heat * near * 1.25) * near, 0.0);
    }
    if which == 4u {
        // Melted smooth, with cracks and bubbles in the deep of it, and the rim still running.
        let deep = noise(in.uv * 0.45) * 0.6 + noise(in.uv * 1.9) * 0.4;
        let crack = smoothstep(0.035, 0.0, abs(noise(in.uv * 0.7 + 9.0) - 0.5));
        let clear = mix(vec3(0.03, 0.12, 0.19), vec3(0.3, 0.52, 0.62), deep) + crack * 0.35;
        return vec4(clear * light + hue(heat * (0.35 + 0.5 * deep) + in.color.a * heat * 0.45), 1.0);
    }
    if which == 0u {
        let grain = noise(in.uv * 1.7) * 0.6 + noise(in.uv * 6.1) * 0.4;
        // The line round each shell stays hot the longest.
        let edge = in.color.a;
        let hot = heat * (0.55 + 0.75 * grain) + edge * heat * 0.35;
        let metal = machine(in.uv);
        // What is inside shows through the glow.
        let shows = 0.4 + 3.2 * dot(metal, vec3(0.3, 0.5, 0.2));
        return vec4(metal * light + hue(hot) * shows, 1.0);
    }
    let p = in.world_position.xyz;
    let grain = noise(in.uv * 0.8) * 0.6 + noise(in.uv * 3.3) * 0.4;
    if which == 2u {
        return vec4(rooms(p) * light + hue(heat * (0.05 + 1.1 * grain * grain)), 1.0);
    }
    if which == 5u {
        // The blade went all the way through it, and the walls and the skin stay hot the longest.
        let made = storey(in.uv);
        let shows = 0.35 + 2.4 * dot(made, vec3(0.3, 0.5, 0.2));
        return vec4(made * light + hue(heat * (0.4 + 0.75 * grain) + in.color.a * heat * 0.5) * shows, 1.0);
    }
    // Broken out of a building, and on its way.
    let color = mix(vec3(0.05), vec3(0.24, 0.23, 0.21), noise(in.uv * 0.9));
    return vec4(color * light + hue(heat * grain * grain * 0.8), 1.0);
}
