// The cape's stormy sky and the open sea in front of it, which mirrors that sky, whatever stands near,
// and every beam that burns over it. places/cape.rs says which of the two a thing gets.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

// These match places/cape.rs.
const BOXES = 24u;
const BEAMS = 12u;
const WAKE = 20u;
const MECHS = 4u;
const FADES = 0.000105;

struct Cape {
    // Toward the sun as it is seen, and toward where its light comes from.
    sun: vec4<f32>,
    light: vec4<f32>,
    // How many boxes, beams and places of the wake there are.
    counts: vec4<f32>,
    // Where mechs are, and how hard their engines burn. Below -900 there is none.
    mechs: array<vec4<f32>, MECHS>,
    // What stands nearest.
    low: array<vec4<f32>, BOXES>,
    high: array<vec4<f32>, BOXES>,
    // Beams, from their guns to where they end. w is how bright, and 1 for the lamp's color.
    from_gun: array<vec4<f32>, BEAMS>,
    to_end: array<vec4<f32>, BEAMS>,
    // Where the player went by close over the water: x, z, seconds ago and how strong.
    wake: array<vec4<f32>, WAKE>,
}

@group(3) @binding(0) var<uniform> cape: Cape;
@group(3) @binding(1) var storm: texture_2d<f32>;
@group(3) @binding(2) var storm_sampler: sampler;
@group(3) @binding(3) var waves: texture_2d<f32>;
@group(3) @binding(4) var waves_sampler: sampler;

const PI = 3.14159265;

// art/blender/storm.py draws the picture, laid out as dusk.py says.
fn sky(d: vec3<f32>) -> vec3<f32> {
    let u = atan2(d.x, -d.z) / (2.0 * PI);
    let lift = asin(clamp(d.y, 0.0, 1.0)) / (PI / 2.0);
    let v = clamp(1.0 - sqrt(lift), 0.0008, 0.9985);
    return textureSampleLevel(storm, storm_sampler, vec2(u, v), 0.0).rgb * 2.0;
}

fn faded(color: vec3<f32>, d: vec3<f32>, far: f32) -> vec3<f32> {
    return mix(sky(vec3(d.x, 0.004, d.z)) * 0.8, color, exp(-far * FADES));
}

@if(SKY)
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    var color = sky(d);
    let s = cape.sun.xyz;
    // The sun is only a tear in the cloud.
    let up = d.y - s.y;
    let side = d.x * s.z - d.z * s.x;
    if dot(d, s) > 0.0 {
        let cloud = textureSampleLevel(waves, waves_sampler, vec2(side * 0.9 + 0.3, d.y * 5.0), 1.0).b;
        let off = length(vec2(side * 0.55, up * 2.4));
        color += vec3(3.4, 2.4, 1.3) * smoothstep(0.075, 0.0, off) * smoothstep(0.62, 0.4, cloud);
        color += vec3(0.8, 0.52, 0.25) * (exp(-off * 11.0) * 0.5 + exp(-off * 30.0) * 0.6);
    }
    // Lightning inside the wall of cloud behind the coast.
    let bearing = atan2(d.x, -d.z);
    let beat = floor(globals.time * 0.37);
    let dice = textureLoad(waves, vec2<i32>(i32(beat) * 37 % 512, i32(beat) * 101 % 512), 0).rgb;
    let since = globals.time - beat / 0.37 - dice.r * 1.6;
    if dice.g > 0.45 && since > 0.0 && since < 0.7 && abs(bearing) < 1.3 {
        let flicker = exp(-since * 6.0) * (0.6 + 0.4 * sin(since * 70.0));
        let spot = vec2(bearing - (dice.b - 0.5) * 1.6, (d.y - 0.14) * 1.5);
        let cloud = textureSampleLevel(waves, waves_sampler, vec2(bearing, d.y) * 1.3, 2.0).b;
        color += vec3(0.62, 0.82, 1.15) * flicker * exp(-dot(spot, spot) * 38.0) * (0.25 + 1.0 * cloud);
    }
    return vec4(color, 1.0);
}

@if(SEA)
struct Seen {
    color: vec3<f32>,
    // How much of the sky it hides, and how near the water breaks on something.
    hides: f32,
    breaks: f32,
}

// What the water shows along a mirrored ray: walls and rocks as plain boxes, and mechs as shapes about as
// tall and wide as they are.
@if(SEA)
fn mirrored(p: vec3<f32>, r: vec3<f32>) -> Seen {
    let inverse = 1.0 / (r + vec3(1e-5));
    var nearest = 1e9;
    var hit = 0u;
    var shore = 1e9;
    let count = u32(cape.counts.x);
    for (var i = 0u; i < count; i++) {
        let low = cape.low[i].xyz;
        let high = cape.high[i].xyz;
        let a = (low - p) * inverse;
        let b = (high - p) * inverse;
        let lo = min(a, b);
        let hi = max(a, b);
        let enter = max(max(lo.x, lo.y), max(lo.z, 0.0));
        let leave = min(min(hi.x, hi.y), hi.z);
        if enter < leave && enter < nearest {
            nearest = enter;
            hit = i;
        }
        let off = max(max(low.xz - p.xz, p.xz - high.xz), vec2(0.0));
        shore = min(shore, dot(off, off));
    }
    var seen = Seen(vec3(0.0), 0.0, sqrt(shore));
    if nearest < 1e8 {
        let q = p + r * nearest;
        let part = (q - (cape.low[hit].xyz + cape.high[hit].xyz) * 0.5) / ((cape.high[hit].xyz - cape.low[hit].xyz) * 0.5);
        let size = abs(part);
        var n = vec3(0.0, -1.0, 0.0);
        if size.x > size.y && size.x > size.z { n = vec3(sign(part.x), 0.0, 0.0); }
        else if size.z > size.y { n = vec3(0.0, 0.0, sign(part.z)); }
        let band = 0.85 + 0.15 * step(0.5, fract(q.y / 24.0));
        let color = (vec3(0.05, 0.062, 0.07) + vec3(0.34, 0.27, 0.19) * max(dot(n, cape.light.xyz), 0.0)) * band * cape.low[hit].w;
        seen.color = faded(color, r, nearest);
        seen.hides = 1.0;
    }
    let level = max(dot(r.xz, r.xz), 1e-5);
    for (var i = 0u; i < MECHS; i++) {
        let m = cape.mechs[i];
        if m.y < -900.0 { break; }
        let to = m.xz - p.xz;
        let t = dot(to, r.xz) / level;
        if t < 0.0 || t > nearest { continue; }
        let miss = abs(to.x * r.z - to.y * r.x) / sqrt(level);
        let y = r.y * t - m.y;
        let there = smoothstep(5.4, 3.6, miss) * smoothstep(-0.6, 0.4, y) * smoothstep(17.5, 16.5, y);
        seen.color = mix(seen.color, vec3(0.03, 0.036, 0.042), there);
        seen.hides = max(seen.hides, there);
        let flame = vec2(miss, y - 8.0);
        seen.color += vec3(3.0, 1.5, 0.6) * m.w * exp(-dot(flame, flame) * 0.02);
    }
    return seen;
}

// The light of the beams: mirrored, drawn out by the waves, and spread over the water under them.
@if(SEA)
fn beams(p: vec3<f32>, r: vec3<f32>, foam: f32) -> vec3<f32> {
    var sum = vec3(0.0);
    let count = u32(cape.counts.y);
    for (var i = 0u; i < count; i++) {
        let a = cape.from_gun[i];
        let b = cape.to_end[i];
        let tint = mix(vec3(3.4, 0.62, 0.2), vec3(3.4, 2.5, 1.3), b.w) * a.w;
        let long = length(b.xyz - a.xyz);
        let l = (b.xyz - a.xyz) / long;
        let w = p - a.xyz;
        let k = dot(r, l);
        let wl = dot(w, l);
        let wr = dot(w, r);
        let open = max(1.0 - k * k, 1e-4);
        let t = (k * wl - wr) / open;
        let s = (wl - k * wr) / open;
        if t > 0.0 && s > 0.0 && s < long {
            let miss = w + r * t - l * s;
            let wide = 3.0 + 14.0 * b.w + t * 0.05;
            sum += tint * 0.9 * exp(-dot(miss, miss) / (wide * wide));
        }
        let near = w - l * clamp(wl, 0.0, long);
        let reach = 14.0 + 30.0 * b.w;
        sum += tint * (0.05 + 0.4 * foam) / (1.0 + dot(near, near) / (reach * reach));
        let end = p - b.xyz;
        sum += tint * (0.35 + foam) * exp(-dot(end, end) / (reach * reach * 2.4));
    }
    return sum;
}

@if(SEA)
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = in.world_position.xyz;
    let off = p - view.world_position;
    let far = length(off);
    let d = off / far;
    let t = globals.time;
    let q = p.xz;

    // A swell from far off, wind waves over it, and ripples. The smaller copies of the picture smooth them
    // out with distance.
    let swell = textureSample(waves, waves_sampler, q / 1150.0 + vec2(t * 0.008, t * 0.012));
    let long = textureSample(waves, waves_sampler, q.yx / 370.0 + vec2(t * 0.02, -t * 0.013));
    let short = textureSample(waves, waves_sampler, q / 97.0 + vec2(-t * 0.031, t * 0.05));
    let small = textureSample(waves, waves_sampler, q / 23.0 + vec2(t * 0.09, -t * 0.061));
    let gust = smoothstep(0.35, 0.75, textureSample(waves, waves_sampler, q / 2300.0 + vec2(t * 0.006, 0.0)).b);
    let calm = exp(-far / 2600.0);
    let slope = (swell.rg - 0.5) * 0.17 + (long.gr - 0.5) * 0.2 + ((short.rg - 0.5) * 0.24 + (small.rg - 0.5) * 0.2 * exp(-far / 300.0)) * (0.55 + 0.6 * gust) * (0.35 + 0.65 * calm);
    let n = normalize(vec3(-slope.x, 1.0, -slope.y));

    var r = reflect(d, n);
    r.y = abs(r.y) + 0.01;
    r = normalize(r);
    let face = max(dot(-d, n), 0.0);
    let glance = 0.025 + 0.975 * pow(1.0 - face, 5.0);
    // Far off, all that is seen of the waves is their near sides, which show the water and not the horizon.
    let mirror = clamp(glance * 0.85 + 0.04, 0.0, 0.62);

    // Light comes through the tops of the waves.
    let crest = swell.b * 0.4 + long.b * 0.35 + short.b * 0.25;
    var body = mix(vec3(0.008, 0.026, 0.036), vec3(0.022, 0.085, 0.092), smoothstep(0.42, 0.78, crest));
    body += vec3(0.03, 0.026, 0.014) * pow(max(dot(d.xz, cape.sun.xz), 0.0), 3.0);

    let seen = mirrored(p, r);
    var back = mix(sky(r), seen.color, seen.hides) + seen.color * (1.0 - seen.hides);
    let s = cape.sun.xyz;
    let side = r.x * s.z - r.z * s.x;
    let road = exp(-side * side * 60.0) * exp(-pow((r.y - s.y) * 7.0, 2.0)) * step(0.0, dot(r.xz, s.xz)) * (1.0 - seen.hides);
    back += vec3(1.8, 1.15, 0.55) * road * smoothstep(0.4, 0.8, small.b * 0.4 + short.b * 0.6);

    // Foam: on crests that break, in lines that the wind draws out, and wherever water meets a wall.
    let wind = vec2(q.x * 0.8 + q.y * 0.6, q.y * 0.8 - q.x * 0.6);
    let lines = textureSample(waves, waves_sampler, wind / vec2(420.0, 46.0) + vec2(t * 0.01, 0.0)).b;
    let lace = 0.35 + 0.65 * smoothstep(0.42, 0.62, small.b * 0.55 + short.b * 0.45);
    let caps = smoothstep(0.61, 0.72, crest + (small.b - 0.5) * 0.12 * calm) * (0.35 + 0.65 * gust);
    let drawn = smoothstep(0.62, 0.86, lines) * (0.12 + 0.3 * gust);
    let surf = smoothstep(26.0 + 30.0 * (long.b - 0.4), 0.0, seen.breaks);
    var foam = max(max(caps, drawn), surf * 0.95) * lace;

    // What the player leaves behind: two lines that part, and torn water between them.
    let count = i32(cape.counts.z);
    for (var i = 0; i + 1 < count; i++) {
        let a = cape.wake[i];
        let b = cape.wake[i + 1];
        let l = b.xy - a.xy;
        let part = clamp(dot(q - a.xy, l) / max(dot(l, l), 0.01), 0.0, 1.0);
        let miss = length(q - a.xy - l * part);
        let age = mix(a.z, b.z, part);
        let strong = mix(a.w, b.w, part) * exp(-age * 0.55);
        let spread = 2.0 + age * 11.0;
        let edge = (miss - spread) / (1.6 + age * 2.4);
        foam = max(foam, strong * (exp(-edge * edge) + 0.75 * smoothstep(spread, spread * 0.3, miss) * exp(-age * 0.7)) * (0.45 + 0.55 * lace));
    }

    let white = vec3(0.34, 0.4, 0.42) + vec3(0.2, 0.15, 0.08) * max(dot(n, cape.light.xyz), 0.0);
    var color = mix(mix(body, back, mirror), white, clamp(foam, 0.0, 0.92));
    color += beams(p, r, foam) * (0.35 + 0.65 * mirror);
    return vec4(faded(color, d, far), 1.0);
}
