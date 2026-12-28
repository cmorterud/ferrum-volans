// Everything that burns in the burning ship: flames on cards that turn to the camera, walls of fire, what is at
// the bottom of the well, the smoke under the roof, and embers. All of it is one material, so that the graphics card
// never has to change over. What it is comes with the corners of the mesh.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::forward_io::{Vertex, decompress_vertex};
import bevy_pbr::render::mesh_view_bindings::{view, globals};
import bevy_pbr::render::view_transformations::position_world_to_clip;

struct Blaze {
    // x is how far astern the wall of fire is, along z, and y how wide the ring is that the last hall leaves free.
    // z is the middle of that ring, along z, and w how bright everything is.
    state: vec4<f32>,
    // Which way the air of the last hall goes, by how much it takes the flames with it. w is how much of its side is gone.
    air: vec4<f32>,
    // How far it has taken the embers.
    drift: vec4<f32>,
}

// Where the last hall begins, along z, and past what x its fire is on the wall that comes off.
const LAST = -398.0;
const TORN = 160.0;

@group(3) @binding(0) var<uniform> blaze: Blaze;
@group(3) @binding(1) var maps: texture_2d<f32>;
@group(3) @binding(2) var maps_sampler: sampler;

// What a corner belongs to. places/candlemas.rs has the same numbers.
const SPREADS = 0.0;
const BEHIND = 1.0;
const OUTSIDE = 2.0;
const VENT = 3.0;
const WALL = 4.0;
const SEA = 5.0;
const SMOKE = 6.0;
const EMBER = 7.0;
const JET = 8.0;

struct Fire {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec3<f32>,
    // Metres across and up.
    @location(1) at: vec2<f32>,
    // From -1 to 1 across, and from 0 to 1 up.
    @location(2) share: vec2<f32>,
    // How strong it is, a number that tells it from others, how large its pictures are, and what it is.
    @location(3) @interpolate(flat) about: vec4<f32>,
}

@vertex
fn vertex(v: Vertex) -> Fire {
    let vert = decompress_vertex(v, v.instance_index);
    let corner = vert.uv;
    let size = vert.uv_b;
    let kind = floor(vert.color.b + 0.5);
    let when = vert.color.g;
    let seed = vert.color.r;
    let tag = f32(mesh_functions::get_tag(v.instance_index) & 1023u) / 1023.0;
    let to_world = mesh_functions::get_world_from_local(v.instance_index);
    var p = (to_world * vec4(vert.position, 1.0)).xyz;
    var strong = tag;
    var out: Fire;
    out.at = vec2(corner.x * size.x, corner.y * size.y);
    out.share = corner;
    if kind < 3.5 {
        if kind == SPREADS {
            strong = smoothstep(when, when + 0.12, tag);
            // What it was on is no longer there.
            strong *= 1.0 - blaze.air.w * step(TORN, p.x) * step(p.z, LAST);
        } else if kind == BEHIND {
            strong = smoothstep(blaze.state.x - 14.0, blaze.state.x + 10.0, p.z);
        } else if kind == OUTSIDE {
            strong = smoothstep(blaze.state.y + 6.0, blaze.state.y + 30.0, length(p - vec3(0.0, p.y, blaze.state.z)));
        }
        // It stands upright, and turns to the camera.
        let away = view.world_position - p;
        let side = normalize(vec3(away.z, 0.0, -away.x) + vec3(1e-4, 0.0, 0.0));
        let grown = 0.35 + 0.65 * strong;
        p += side * corner.x * size.x * grown + vec3(0.0, corner.y * size.y * grown, 0.0);
        p += blaze.air.xyz * corner.y * corner.y * size.y * grown * step(p.z, LAST);
        // Nothing at all where nothing burns.
        p = select(p, vec3(0.0, -9000.0, 0.0), strong <= 0.002);
    } else if kind == EMBER {
        // They drift up and toward the bow, in a box round the camera that they never leave.
        let box = vec3(150.0, 90.0, 150.0);
        let t = globals.time;
        let wind = vec3(3.0 * sin(t * 0.7 + seed * 40.0), 9.0 + 9.0 * when, -16.0 - 14.0 * when);
        let sway = vec3(sin(t * (1.1 + when) + seed * 60.0), 0.0, cos(t * (0.9 + when) + seed * 90.0)) * 3.0;
        let taken = blaze.drift.xyz * (0.7 + 0.6 * when);
        let place = vert.position * box + vec3(0.0, wind.y, wind.z) * t + taken + sway - view.world_position;
        p = place - floor(place / box + 0.5) * box + view.world_position;
        let to_eye = view.world_position - p;
        let far = length(to_eye);
        let long = normalize(wind);
        let side = normalize(cross(long, to_eye));
        let pixel = far * 2.0 / (view.clip_from_view[1][1] * view.viewport.w);
        let drawn = max(size.x, pixel * 0.9);
        p += side * corner.x * drawn + long * (corner.y - 0.5) * size.y;
        strong = tag * (size.x / drawn) * smoothstep(75.0, 50.0, far) * smoothstep(12.0, 30.0, far);
        strong *= 0.55 + 0.45 * sin(t * (5.0 + 9.0 * when) + seed * 80.0);
    } else if kind == WALL {
        p += blaze.air.xyz * corner.y * corner.y * size.y * 0.6 * step(p.z, LAST);
    }
    out.world = p;
    out.position = position_world_to_clip(p);
    out.about = vec4(strong, seed, size.x, kind);
    return out;
}

// From how hot it is, 0 to 1 and past it, to light. The last is how much of what is behind it hides.
fn glow(heat: f32) -> vec4<f32> {
    let h = clamp(heat, 0.0, 1.3);
    let light = vec3(1.5, 0.165, 0.013) * h + vec3(2.7, 0.7, 0.06) * h * h + vec3(2.6, 1.75, 0.62) * h * h * h * h;
    return vec4(light, smoothstep(0.02, 0.6, h) * 0.86);
}

// The same for what the ship's drive runs on.
fn drive_glow(heat: f32) -> vec3<f32> {
    let h = clamp(heat, 0.0, 1.3);
    return vec3(0.01, 0.4, 0.36) * h + vec3(0.03, 1.5, 1.3) * h * h + vec3(1.9, 2.9, 2.7) * h * h * h * h;
}

// Flames that rise. `at` is in repeats of the picture, and `up` from 0 at the foot to 1 at the top.
fn burning(at: vec2<f32>, up: f32, edge: f32, rise: f32, far: f32) -> f32 {
    let t = globals.time * rise;
    // Close by, the threads of the picture would look like marble.
    let soft = 3.2 * (1.0 - smoothstep(20.0, 130.0, far));
    let pull = textureSample(maps, maps_sampler, at * 0.31 + vec2(0.17, t * 0.22)).b - 0.5;
    let p = vec2(at.x + pull * 0.2 * (0.3 + up), -at.y);
    let one = textureSampleBias(maps, maps_sampler, p + vec2(0.0, t), soft).r;
    let two = textureSampleBias(maps, maps_sampler, p * vec2(1.7, 1.5) + vec2(0.41, t * 1.9), soft).g;
    let body = one * 0.62 + two * 0.38;
    // Whole at the foot. Further up, less and less of it is left.
    let left = edge * (1.28 - up * 1.12);
    return max(0.0, (body - 1.0 + left) * 1.5) * smoothstep(0.0, 0.12, edge);
}

// No fog on any of this: it is what lights the smoke.
@fragment
fn fragment(in: Fire) -> @location(0) vec4<f32> {
    let strong = in.about.x;
    let seed = in.about.y;
    let kind = in.about.w;
    let far = distance(view.world_position, in.world);
    // Right before the eye it would be all there is to see.
    let near = smoothstep(6.0, 44.0, far);
    if kind == EMBER {
        let across = 1.0 - in.share.x * in.share.x;
        let along = 4.0 * in.share.y * (1.0 - in.share.y);
        return vec4(vec3(6.0, 1.8, 0.26) * across * along * strong * blaze.state.w, 0.0);
    }
    if kind == SMOKE {
        let t = globals.time;
        let p = in.world.xz * 0.0042;
        let one = textureSample(maps, maps_sampler, p + vec2(0.0, t * 0.022)).b;
        let two = textureSample(maps, maps_sampler, p * 2.3 + vec2(0.3 + t * 0.006, t * 0.041)).b;
        let puff = one * 0.65 + two * 0.35;
        let thick = smoothstep(1.02 - strong, 1.5 - strong, puff + 0.32);
        // Lit from below, most where it is thin.
        let fire = textureSampleBias(maps, maps_sampler, p * 0.45 + vec2(0.6, t * 0.03), 2.0).r;
        let light = vec3(0.05, 0.02, 0.011) * (0.5 + 1.6 * (1.0 - puff)) + vec3(0.34, 0.075, 0.011) * fire * fire * (1.0 - two) * strong;
        return vec4(light * thick * blaze.state.w, thick * 0.93);
    }
    if kind == SEA {
        // What the drive runs on, loose at the bottom of the well: it rises in cells that turn over.
        let t = globals.time;
        let p = in.world.xz / 125.0;
        let pull = textureSample(maps, maps_sampler, p * 0.5 + vec2(t * 0.013, -t * 0.009)).b - 0.5;
        let one = textureSample(maps, maps_sampler, p + pull * 0.35 + vec2(t * 0.028, t * 0.017)).r;
        let two = textureSample(maps, maps_sampler, p.yx * 1.6 - pull * 0.3 + vec2(-t * 0.036, t * 0.021)).r;
        let heat = one * two * 1.5 + 0.2 + 0.1 * sin(t * 2.1 + pull * 9.0);
        return vec4(drive_glow(heat) * 0.9 * blaze.state.w, 1.0);
    }
    if kind == WALL {
        // Forty metres high tongues, over a foot that is one white glare.
        let heat = burning(vec2(in.at.x / 170.0 + seed, in.at.y / 215.0), in.share.y, 1.0, 0.62, far) + 0.42 * exp(-in.at.y / 13.0);
        let gone = glow(heat * strong);
        // It is far too large to be flown through without a word.
        return gone * vec4(vec3(blaze.state.w), 1.0) * smoothstep(15.0, 80.0, far);
    }
    if kind == JET {
        // It streams outward, and frays as it goes. While it is only seen coming, it is a red shimmer.
        let edge = smoothstep(0.0, 0.3, 1.0 - abs(in.share.x));
        let heat = burning(vec2(in.at.x / 44.0 + seed, in.at.y / 95.0), in.share.y * 0.6, edge, 2.1, far);
        let core = 0.5 * edge * exp(-in.at.y / 60.0);
        return glow((heat * 0.72 + core * 0.6) * strong) * vec4(vec3(blaze.state.w), 1.0) * smoothstep(2.0, 16.0, far);
    }
    let wide = in.about.z;
    let across = abs(in.share.x);
    let up = in.share.y;
    // A flame is narrow at the top. A blast from below is as wide as its mouth, and stays so.
    let round = select(1.0 - pow(across / (1.02 - 0.62 * up), 2.2), 1.0 - pow(across, 4.0) * (1.0 - 0.25 * up), kind == VENT);
    let edge = clamp(round, 0.0, 1.0) * smoothstep(0.0, 0.03, up + 0.012);
    let rise = select(0.55 + 12.0 / (wide + 14.0), 1.9, kind == VENT);
    let repeat = max(wide * 2.6, 22.0);
    let heat = burning(vec2(in.at.x / repeat + seed * 7.3, in.at.y / (repeat * 1.3) + seed * 3.1), up, edge, rise, far);
    let more = select(1.0, 1.35, kind == VENT);
    return glow(heat * more * (0.35 + 0.65 * strong)) * vec4(vec3(blaze.state.w), 1.0) * smoothstep(0.0, 0.2, strong) * near;
}
