// The tether's sky, its water, the surge and the cable out of reach: four shaders that share a
// picture of the sky. places/tether.rs says which one a thing gets.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

// These match places/tether.rs.
const BOXES = 48u;
const MECHS = 8u;

struct Tether {
    // Toward the sun as it is seen. w is how many boxes there are.
    sun: vec4<f32>,
    // Toward where its light comes from. w is 1 for a sky without a squall.
    light: vec4<f32>,
    // How far the surge has run, how much of it is left, and how far it has gathered, from 0 to 1. The last is how far out
    // of the air this is seen from.
    surge: vec4<f32>,
    // Where mechs stand, and how hard their engines burn. Below -1 there is none.
    mechs: array<vec4<f32>, MECHS>,
    // What is big enough to be mirrored.
    low: array<vec4<f32>, BOXES>,
    high: array<vec4<f32>, BOXES>,
}

@group(3) @binding(0) var<uniform> tether: Tether;
@group(3) @binding(1) var dusk: texture_2d<f32>;
@group(3) @binding(2) var dusk_sampler: sampler;
@group(3) @binding(3) var waves: texture_2d<f32>;
@group(3) @binding(4) var waves_sampler: sampler;

const PI = 3.14159265;
const SPARK = vec3(0.42, 0.72, 2.3);

// art/blender/dusk.py draws the picture and says how it is laid out.
fn sky(d: vec3<f32>) -> vec3<f32> {
    let u = atan2(d.x, -d.z) / (2.0 * PI);
    let lift = asin(clamp(d.y, 0.0, 1.0)) / (PI / 2.0);
    let v = clamp(1.0 - sqrt(lift), 0.0008, 0.9985);
    return textureSampleLevel(dusk, dusk_sampler, vec2(u, v), 0.0).rgb * 2.0;
}

// What far things fade into: the sky where it meets the water.
fn haze(d: vec3<f32>) -> vec3<f32> {
    return sky(vec3(d.x, 0.004, d.z));
}

fn faded(color: vec3<f32>, d: vec3<f32>, far: f32) -> vec3<f32> {
    // From above the air only its last glow is left of that.
    return mix(haze(d) * (1.0 - 0.85 * tether.surge.w), color, exp(-far * 0.00019));
}

@if(SKY)
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    var color = sky(d);
    let s = tether.sun.xyz;
    // The sun is pressed flat by the air, and bars of cloud cross it.
    let up = d.y - s.y;
    let side = d.x * s.z - d.z * s.x;
    let off = length(vec2(side, up * 1.18));
    if dot(d, s) > 0.0 {
        let bars = textureSampleLevel(waves, waves_sampler, vec2(side * 0.7 + 0.2, d.y * 7.0), 1.0).b;
        let clear = 1.0 - 0.75 * smoothstep(0.52, 0.72, bars) * smoothstep(0.02, -0.03, up);
        color += vec3(13.0, 5.6, 1.6) * smoothstep(0.047, 0.0445, off) * clear;
        color += vec3(1.0, 0.36, 0.09) * (exp(-off * 13.0) * 0.75 + exp(-off * 42.0) * 1.1);
    }
    // Now and then the squall lights up from inside.
    let bearing = atan2(d.x, -d.z) - 0.92;
    let beat = floor(globals.time * 0.31);
    let dice = textureLoad(waves, vec2<i32>(i32(beat) * 37 % 512, i32(beat) * 101 % 512), 0).rgb;
    let since = globals.time - beat / 0.31 - dice.r * 1.6;
    if tether.light.w < 0.5 && dice.g > 0.5 && since > 0.0 && since < 0.7 && abs(bearing) < 0.6 {
        let flicker = exp(-since * 7.0) * (0.6 + 0.4 * sin(since * 70.0));
        let spot = vec2(bearing - (dice.b - 0.5) * 0.5, (d.y - 0.12) * 1.3);
        let cloud = textureSampleLevel(waves, waves_sampler, vec2(bearing, d.y) * 1.1, 2.0).b;
        color += vec3(0.75, 0.62, 1.5) * flicker * exp(-dot(spot, spot) * 60.0) * (0.35 + 0.9 * cloud);
    }
    return vec4(mix(color, outside(d), tether.surge.w), 1.0);
}

// What is left of all that above the air: stars, and a thin line of light along the rim of the world, which is brightest
// where the sun has just gone behind it.
@if(SKY)
fn outside(d: vec3<f32>) -> vec3<f32> {
    // The rim is a little lower than the horizon was.
    let up = d.y + 0.06;
    let toward = max(dot(normalize(d.xz), normalize(tether.sun.xz)), 0.0);
    let rim = exp(-abs(up) * select(150.0, 34.0, up > 0.0));
    let glow = mix(vec3(0.05, 0.12, 0.34), vec3(2.6, 0.95, 0.3), pow(toward, 14.0));
    var color = glow * rim + vec3(0.5, 0.17, 0.05) * pow(toward, 40.0) * exp(-abs(up) * 9.0);
    let s = normalize(vec3(tether.sun.x, 0.012, tether.sun.z));
    let off = length(vec2(d.x * s.z - d.z * s.x, d.y - s.y));
    if toward > 0.0 {
        color += vec3(16.0, 7.6, 2.8) * smoothstep(0.03, 0.027, off) + vec3(1.0, 0.42, 0.13) * exp(-off * 30.0) * 0.9;
    }
    // One in some hundreds of the picture's own grains.
    let grid = vec2(atan2(d.x, -d.z) * 90.0, d.y * 110.0);
    let cell = vec2<i32>(floor(grid));
    let dice = textureLoad(waves, vec2<i32>((cell.x * 37 + cell.y * 11) & 511, (cell.y * 101 + cell.x * 7) & 511), 0).rgb;
    let star = length(fract(grid) - 0.25 - 0.5 * fract(dice.rg * 57.0));
    let bright = step(0.8, fract(dice.r * 91.0 + dice.g * 37.0)) * smoothstep(0.1, 0.0, star);
    color += vec3(0.85, 0.92, 1.1) * bright * (0.3 + 1.6 * fract(dice.b * 77.0)) * smoothstep(0.0, 0.12, up);
    // Over the sun, one that is none of them. It doesn't twinkle, and it doesn't move.
    let one = length(d - normalize(vec3(-0.43, 0.2, -0.9)));
    return color + vec3(0.8, 0.9, 1.15) * (6.0 * smoothstep(0.0034, 0.0016, one) + 0.32 * exp(-one * 95.0));
}

// Bright threads that crawl: where two moving pictures of waves are at the same height. `soft` leaves
// out the finest waves, which would break them up into dots.
fn threads(p: vec2<f32>, wide: f32, soft: f32) -> f32 {
    let t = globals.time;
    let a = textureSampleBias(waves, waves_sampler, p + vec2(t * 0.05, t * 0.03), soft).b;
    let b = textureSampleBias(waves, waves_sampler, p * 1.37 + vec2(-t * 0.04, t * 0.06) + 0.31, soft).b;
    return smoothstep(wide, 0.0, abs(a - b));
}

@if(WATER)
struct Seen {
    color: vec3<f32>,
    // How much of the sky it hides.
    hides: f32,
}

// What the water shows along a mirrored ray: buildings as plain boxes, and mechs as shapes about as
// tall and wide as they are.
@if(WATER)
fn mirrored(p: vec3<f32>, r: vec3<f32>) -> Seen {
    let inverse = 1.0 / (r + vec3(1e-5));
    var nearest = 1e9;
    var hit = 0u;
    let count = u32(tether.sun.w);
    for (var i = 0u; i < count; i++) {
        let a = (tether.low[i].xyz - p) * inverse;
        let b = (tether.high[i].xyz - p) * inverse;
        let lo = min(a, b);
        let hi = max(a, b);
        let enter = max(max(lo.x, lo.y), max(lo.z, 0.0));
        let leave = min(min(hi.x, hi.y), hi.z);
        if enter < leave && enter < nearest {
            nearest = enter;
            hit = i;
        }
    }
    var seen = Seen(vec3(0.0), 0.0);
    if nearest < 1e8 {
        let q = p + r * nearest;
        let low = tether.low[hit].xyz;
        let high = tether.high[hit].xyz;
        let part = (q - (low + high) * 0.5) / ((high - low) * 0.5);
        let size = abs(part);
        var n = vec3(0.0, -1.0, 0.0);
        var along = 0.0;
        if size.x > size.y && size.x > size.z { n = vec3(sign(part.x), 0.0, 0.0); along = q.z; }
        else if size.z > size.y { n = vec3(0.0, 0.0, sign(part.z)); along = q.x; }
        let lit = max(dot(n, tether.light.xyz), 0.0);
        // Bands of plates, and rows of lit windows up the sides.
        let band = 0.8 + 0.2 * step(0.5, fract(q.y / 24.0));
        var color = (vec3(0.075, 0.066, 0.1) + vec3(0.85, 0.36, 0.14) * lit) * band * tether.low[hit].w;
        let glass = vec2(abs(fract(along / 7.0) - 0.5), abs(fract(q.y / 9.0) - 0.5));
        let cell = vec2<i32>(i32(floor(along / 7.0)) & 511, i32(floor(q.y / 9.0)) & 511);
        let on = textureLoad(waves, cell, 0).r;
        color += vec3(1.1, 0.72, 0.38) * f32(on > 0.66 && glass.x < 0.24 && glass.y < 0.2) * abs(n.x + n.z) * exp(-(nearest + length(p - view.world_position)) / 240.0);
        seen = Seen(faded(color, r, nearest), 1.0);
    }
    let level = max(dot(r.xz, r.xz), 1e-5);
    for (var i = 0u; i < MECHS; i++) {
        let m = tether.mechs[i];
        if m.y < -0.5 { break; }
        let to = m.xz - p.xz;
        let t = dot(to, r.xz) / level;
        if t < 0.0 || t > nearest { continue; }
        let miss = abs(to.x * r.z - to.y * r.x) / sqrt(level);
        let y = r.y * t - m.y;
        // Two legs, wide shoulders and a small head.
        let wide = 3.3 + 2.4 * smoothstep(8.5, 10.5, y) - 4.3 * smoothstep(13.0, 14.6, y);
        let gap = mix(1.0, smoothstep(0.3, 1.3, miss), smoothstep(7.5, 5.5, y));
        let there = smoothstep(wide + 0.6, wide - 0.6, miss) * gap * smoothstep(-0.6, 0.4, y) * smoothstep(17.5, 16.5, y);
        seen.color = mix(seen.color, vec3(0.03, 0.026, 0.04), there);
        seen.hides = max(seen.hides, there);
        // Its engines show brighter than it does.
        let flame = vec2(miss, y - 8.0);
        seen.color += vec3(3.4, 1.5, 0.5) * m.w * exp(-dot(flame, flame) * 0.035);
    }
    return seen;
}

@if(WATER)
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = in.world_position.xyz;
    let off = p - view.world_position;
    let far = length(off);
    let d = off / far;
    let t = globals.time;
    let q = p.xz;

    // Wind waves of three lengths. The smaller copies of the picture smooth them out with distance.
    let long = textureSample(waves, waves_sampler, q / 310.0 + vec2(t * 0.012, t * 0.006));
    let short = textureSample(waves, waves_sampler, q / 71.0 + vec2(-t * 0.021, t * 0.029));
    let small = textureSample(waves, waves_sampler, q / 19.0 + vec2(t * 0.05, -t * 0.037));
    // Where the bed comes near the surface, and where gusts roughen it.
    let wide = textureSample(waves, waves_sampler, q / 2900.0 + 0.13).b * 0.6 + textureSample(waves, waves_sampler, q / 1130.0 + 0.4).b * 0.4;
    let bar = smoothstep(0.56, 0.64, wide + (long.b - 0.5) * 0.06);
    let gust = smoothstep(0.35, 0.75, textureSample(waves, waves_sampler, q / 1700.0 + vec2(t * 0.004, 0.0)).b);
    let rough = mix(0.22 + 0.75 * gust, 0.12, bar);
    var slope = ((long.rg - 0.5) * 0.05 + (short.rg - 0.5) * 0.06 + (small.rg - 0.5) * 0.075 * exp(-far / 260.0)) * rough;

    // The surge: a wall of water a few metres wide, and what it leaves behind.
    let middle = length(q);
    let out = q / max(middle, 0.1);
    let behind = tether.surge.x - middle;
    let front = exp(-behind * behind / 14.0) * tether.surge.y;
    let trail = select(0.0, exp(-behind / 55.0), behind > 0.0) * tether.surge.y;
    slope += out * front * 0.5 * sign(behind);
    let n = normalize(vec3(-slope.x, 1.0, -slope.y));

    var r = reflect(d, n);
    r.y = abs(r.y) + 0.002;
    r = normalize(r);
    let glance = 0.03 + 0.97 * pow(1.0 - max(dot(-d, n), 0.0), 5.0);
    let mirror = mix(clamp(glance * 0.9 + 0.42, 0.0, 0.95), 0.08 + 0.5 * glance, bar * 0.8);

    // The bed: wet sand where it is shallow, and dark where it isn't.
    let grain = 0.72 + 0.55 * small.b * short.b * 2.0;
    let bed = mix(vec3(0.02, 0.03, 0.05), vec3(0.135, 0.098, 0.088) * grain, bar) + vec3(0.02, 0.008, 0.004) * gust;

    var back = sky(r);
    let seen = mirrored(p, r);
    back = mix(back, seen.color, seen.hides) + seen.color * (1.0 - seen.hides);
    // The sun's road: each wave shows it a little, over a tall and narrow stretch.
    let s = tether.sun.xyz;
    let side = r.x * s.z - r.z * s.x;
    let up = (r.y - s.y) / (0.035 + 0.5 * rough * min(far / 900.0, 1.0) * 0.3);
    let ahead = step(0.0, dot(r.xz, s.xz));
    let road = exp(-side * side * 420.0) * exp(-up * up * 0.5) * ahead * (1.0 - seen.hides);
    let glint = smoothstep(0.35, 0.9, small.b * 0.5 + short.b * 0.5 + 0.12);
    back += vec3(5.2, 2.05, 0.6) * road * (0.35 + 1.5 * glint);

    var color = mix(bed, back, mirror);
    // Foam where gusts tear it, in lines down the wind.
    color += vec3(0.30, 0.2, 0.19) * smoothstep(0.8, 0.97, short.b * 0.55 + long.b * 0.55) * gust * exp(-far / 500.0);
    color = faded(color, d, far);

    // The current in the water: threads of it that gather under the cable, then the ring that runs out.
    let gather = tether.surge.z;
    let calling = gather * smoothstep(260.0 * gather + 20.0, 30.0, middle) * 1.8;
    let charge = max(calling * (0.55 + 0.45 * sin(middle * 0.12 + t * 14.0)), trail);
    if charge + front > 0.004 {
        let veins = threads(q / 260.0, 0.035, 3.0) + 0.8 * threads(q / 90.0, 0.04, 2.5) * exp(-far / 500.0);
        color += SPARK * charge * (veins * 2.6 + 0.16 + 0.5 * gather);
        color += (SPARK * 3.2 + vec3(1.2, 1.3, 1.0) * veins) * front;
    }
    return vec4(color, 1.0);
}

// A curtain of sparks: round the surge as it runs, and between the foot and the water before that.
// uv.x goes round it and uv.y from its top down.
@if(CURTAIN)
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let up = 1.0 - in.uv.y;
    let p = in.world_position.xyz;
    let round = in.uv.x * max(tether.surge.x, 6.0) * 2.0 * PI;
    // Threads that stand up from the water and flicker.
    let q = vec2(round / 34.0, p.y / 60.0 - globals.time * 0.5);
    let arcs = threads(q * 0.4, 0.05, 2.0) + 0.5 * threads(q + 0.2, 0.06, 2.0);
    let flame = textureSample(waves, waves_sampler, vec2(round / 90.0, globals.time * 0.6)).b;
    let top = smoothstep(0.35 + 0.65 * flame, 0.0, up);
    let strong = tether.surge.y * (arcs * 2.6 * top + exp(-up * 7.0) * 0.9 + 0.12 * top);
    // The nearer it is seen from, the less it may blind.
    let far = length(p - view.world_position);
    return vec4(SPARK * strong * smoothstep(0.0, 30.0, far) * exp(-far * 0.00025), 0.0);
}

// One strand of the cable, on its way up out of the air.
@if(STRAND)
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = in.world_position.xyz;
    let off = p - view.world_position;
    let far = length(off);
    let d = off / far;
    let n = normalize(in.world_normal);
    let lit = max(dot(n, tether.light.xyz), 0.0);
    // Higher up the sun hasn't set, so it burns brighter and whiter there.
    let day = smoothstep(500.0, 9000.0, p.y);
    let band = 0.82 + 0.18 * step(0.5, fract(p.y / 60.0));
    var color = (vec3(0.06, 0.055, 0.085) + mix(vec3(0.95, 0.4, 0.15), vec3(1.5, 1.05, 0.7), day) * lit) * band;
    // A lamp each kilometre, and pulses of current that come down it.
    let lamp = abs(fract(p.y / 640.0) - 0.5) * 640.0;
    color += vec3(3.0, 0.5, 0.25) * exp(-lamp * lamp / 60.0) * (0.5 + 0.5 * sin(globals.time * 2.0));
    let pulse = fract(p.y / 5200.0 + globals.time * 0.35);
    color += SPARK * (0.25 + 2.2 * tether.surge.z) * exp(-pulse * 46.0);
    let clear = exp(-max(far - 600.0, 0.0) * 0.00016);
    let clearer = mix(clear, 1.0, tether.surge.w);
    return vec4(mix(sky(d), color, clearer), 1.0 - smoothstep(9000.0, 26000.0, p.y));
}
