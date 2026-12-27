// A trench that a blade has cut along a wall: its lips, which stand up and are torn, its white-hot inside, and how that
// cools. It is a strip that lies on the wall. Where nothing is cut yet the strip is under the wall and isn't seen.
//
// What is inside isn't there: how deep a line of sight goes in, and what it meets, is worked out for each point.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::forward_io::{Vertex, decompress_vertex};
import bevy_pbr::render::mesh_view_bindings::{view, globals};
import bevy_pbr::render::view_transformations::position_world_to_clip;

struct Rend {
    // Toward the sun. w is how bright the metal is that nobody has heated.
    sun: vec4<f32>,
    // How long the line is and how far the strip goes to each side of it, in metres. z is half the width of the cut and
    // w its depth.
    size: vec4<f32>,
    // x is 1 if the line can be seen where it isn't cut yet, and y is the side that it bends to at its end, or 0.
    line: vec4<f32>,
    // Seconds since each of its 64 parts was cut, less than 0 for one that wasn't, and far less for one that is gone.
    cut: array<vec4<f32>, 16>,
}

@group(3) @binding(0) var<uniform> rend: Rend;
// Blue is a grain that is drawn out along y.
@group(3) @binding(1) var maps: texture_2d<f32>;
@group(3) @binding(2) var maps_sampler: sampler;

struct Cut {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec3<f32>,
    // Metres along the line, and to its side.
    @location(1) at: vec2<f32>,
    @location(2) @interpolate(flat) along: vec3<f32>,
    @location(3) @interpolate(flat) out: vec3<f32>,
}

fn part(index: i32) -> f32 {
    let i = clamp(index, 0, 63);
    return rend.cut[i / 4][i % 4];
}

// Seconds since the line was cut here. It counts down to where the blade is, so that nothing jumps.
fn age(along: f32) -> f32 {
    let x = along / rend.size.x * 64.0 - 0.5;
    let i = i32(floor(x));
    let a = part(i);
    let b = part(i + 1);
    if a < 0.0 && b < 0.0 {
        return max(a, b);
    }
    let f = fract(x);
    if a < 0.0 || b < 0.0 {
        // Half way into the part that is still whole.
        let into = select(f, 1.0 - f, a < 0.0);
        return select(max(a, b), min(a, b), into > 0.5);
    }
    return mix(a, b, f);
}

fn grain(at: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(maps, maps_sampler, at, 0.0).rgb;
}

// The same for what is seen from so far away that a pixel is this many metres wide.
fn seen(at: vec2<f32>, scale: vec2<f32>, pixel: f32) -> vec3<f32> {
    let level = log2(max(pixel * max(scale.x, scale.y) * 2048.0, 1.0));
    return textureSampleLevel(maps, maps_sampler, at * scale, level).rgb;
}

// Half the width of the cut here. Its sides are torn differently.
fn wide(at: vec2<f32>) -> f32 {
    let side = select(0.0, 0.37, at.y > 0.0);
    let torn = grain(vec2(at.x * 0.011 + side, 0.13 + side)).r + 0.5 * grain(vec2(at.x * 0.047 + side, 0.61 + side)).g;
    let old = age(at.x);
    // It opens in a moment, and is narrow where the blade is.
    let opens = select(0.0, 0.35 + 0.65 * smoothstep(0.0, 0.8, old), old >= 0.0);
    return rend.size.z * (0.55 + 0.75 * torn) * opens;
}

@vertex
fn vertex(v: Vertex) -> Cut {
    let vert = decompress_vertex(v, v.instance_index);
    let to_world = mesh_functions::get_world_from_local(v.instance_index);
    let at = vert.uv;
    let old = age(at.x);
    let edge = wide(at);
    let off = abs(at.y);
    // The lips stand up right beside the cut, and slope down to under the wall.
    let far = clamp((off - edge) / max(rend.size.y - edge, 1.0), 0.0, 1.0);
    let ragged = 0.4 + 1.3 * grain(at * vec2(0.021, 0.09) + 0.3).g;
    var high = (1.0 - far) * (1.0 - far) * 3.4 * ragged - far * 1.6;
    let whole = select(-3.0, 0.35, rend.line.x > 0.5 && old > -2.0);
    high = select(whole, mix(0.2, high, smoothstep(0.0, 0.5, old)), old >= 0.0);
    let p = to_world * vec4(vert.position + vert.normal * high, 1.0);
    var out: Cut;
    out.world = p.xyz;
    out.position = position_world_to_clip(p.xyz);
    out.at = at;
    out.out = normalize((to_world * vec4(vert.normal, 0.0)).xyz);
    out.along = normalize((to_world * vec4(vert.tangent.xyz, 0.0)).xyz);
    return out;
}

// What metal gives off that is this hot, from 0 to 1.
fn heat(t: f32) -> vec3<f32> {
    let x = clamp(t, 0.0, 1.0);
    let red = vec3(1.0, 0.11, 0.014) * smoothstep(0.08, 0.42, x) * smoothstep(0.0, 0.42, x) * 1.5;
    let orange = vec3(4.2, 1.15, 0.16) * smoothstep(0.32, 0.7, x);
    let white = vec3(9.0, 6.6, 3.8) * smoothstep(0.66, 1.0, x);
    return red + orange + white;
}

// The line before it is cut: a conduit with lamps in it that run to where it goes, and arrows before a bend.
fn conduit(at: vec2<f32>, pixel: f32) -> vec4<f32> {
    let off = abs(at.y);
    let soft = max(pixel * 0.7, 0.05);
    // They run toward the neck.
    let wave = fract((at.x - globals.time * 170.0) / 260.0);
    let runs = 0.25 + 1.5 * wave * wave * wave;
    let dash = 1.0 - smoothstep(2.6 - soft, 2.6 + soft, abs(fract(at.x / 12.0) * 12.0 - 6.0));
    let lamp = dash * (1.0 - smoothstep(0.7 - soft, 0.7 + soft, off)) * runs;
    let frame = 1.0 - smoothstep(1.7 - soft, 1.7 + soft, off);
    var arrow = 0.0;
    let left = rend.size.x - at.x;
    if rend.line.y != 0.0 && left < 260.0 {
        let along = abs(fract(left / 26.0) * 26.0 - 13.0);
        let tip = at.y * rend.line.y - 11.0 + along;
        arrow = (1.0 - smoothstep(1.5 - soft, 1.5 + soft, abs(tip))) * (1.0 - smoothstep(10.0, 11.0, along));
        arrow *= 0.35 + 1.3 * step(0.5, fract(globals.time * 2.2 + left / 104.0));
    }
    let light = lamp * vec3(1.6, 5.2, 7.5) + arrow * vec3(8.5, 3.6, 0.6);
    let shown = max(frame, arrow);
    return vec4(vec3(0.012, 0.014, 0.018) + light, shown);
}

@fragment
fn fragment(in: Cut) -> @location(0) vec4<f32> {
    let old = age(in.at.x);
    if old < 0.0 {
        if rend.line.x < 0.5 || old < -2.0 {
            discard;
        }
        let there = conduit(in.at, 1.4 * length(view.world_position - in.world) / view.viewport.w);
        if there.a < 0.5 {
            discard;
        }
        return vec4(there.rgb, 1.0);
    }
    let to_eye = view.world_position - in.world;
    let far = length(to_eye);
    let e = to_eye / far;
    let across = cross(in.out, in.along);
    // The line of sight, seen from the strip: along it, to its side, and into it.
    let into = vec3(-dot(e, in.along), -dot(e, across), max(dot(e, in.out), 0.02));
    let pixel = 1.4 * far / (view.viewport.w * max(into.z, 0.12));
    // White for two seconds, orange for half a minute, and then a crust closes over what still glows under it.
    let cools = 0.3 + 0.44 * exp(-old / 14.0) + 0.42 * exp(-old / 1.3);
    let closed = smoothstep(4.0, 24.0, old);
    let edge = wide(in.at);
    let off = abs(in.at.y);
    let fine = seen(in.at, vec2(0.05, 0.05), pixel).b;
    if off < edge {
        // Into the cut: to one of its walls, or to its floor.
        let deep = rend.size.w;
        let to_wall = select(edge - in.at.y, edge + in.at.y, into.y < 0.0) / max(abs(into.y), 1e-3);
        let to_floor = deep / into.z;
        let t = min(to_wall, to_floor);
        let down = into.z * t / deep;
        let there = in.at + into.xy * t;
        var glow: f32;
        if to_wall < to_floor {
            // Decks and frames that were cut through, dark between edges that glow.
            let metres = down * deep;
            let runs = seen(vec2(there.x, metres), vec2(0.045, 0.022), pixel).b;
            let soft = clamp(pixel * 0.5, 0.0, 0.3);
            let deck = smoothstep(0.62 - soft, 0.8 + soft, abs(fract(metres / 5.2) * 2.0 - 1.0));
            let rib = smoothstep(0.8 - soft, 0.93 + soft, abs(fract(there.x / 8.5) * 2.0 - 1.0));
            glow = cools * (0.4 + 0.5 * runs) * mix(1.0, 0.7, closed) + 0.3 * max(deck, rib) * cools + 0.16 * down * down;
        } else {
            // Molten metal runs along the bottom.
            let flow = seen(vec2(there.y, there.x - globals.time * 1.6), vec2(0.05, 0.012), pixel).b;
            let crust = seen(there + vec2(globals.time * 0.12, 0.0), vec2(0.03, 0.03), pixel).g;
            let cracks = 1.0 - smoothstep(0.02, 0.1 + pixel * 0.05, abs(crust - 0.6));
            let open = cools * (0.78 + 0.5 * flow);
            glow = mix(open, 0.17 + 0.2 * flow + 0.42 * cracks, closed);
        }
        return vec4(heat(glow), 1.0);
    }
    // The lips: hot right at the cut, and burnt black further out.
    let gone = (off - edge) / max(rend.size.y - edge, 1.0);
    let bumps = seen(in.at, vec2(0.06, 0.06), pixel);
    let hot = cools * exp(-gone * (4.0 + 4.0 * bumps.g)) * (0.72 + 0.6 * fine) * mix(1.0, 0.8, closed);
    let slope = normalize(in.out + across * sign(in.at.y) * 0.45 + in.along * (bumps.g - 0.6) * 1.1);
    let light = max(dot(slope, rend.sun.xyz), 0.0);
    let bare = mix(vec3(0.03, 0.026, 0.025), vec3(0.19, 0.185, 0.18), smoothstep(0.25, 1.0, gone + 0.5 * (bumps.b - 0.4)));
    return vec4(bare * (light * rend.sun.w + 0.08) + heat(hot), 1.0);
}
