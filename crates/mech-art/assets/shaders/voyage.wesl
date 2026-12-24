// The sky on the way to a fight: stars, a world that is flown to, and one that it lies near. At the end of the way
// the air catches fire, or the clouds come up, and take over the picture.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

// Matches `World` in voyage/mod.rs.
struct World {
    // Toward its middle. w is the sine of half its width, or 0 if there is none.
    toward: vec4<f32>,
    // Which kind it is, how far it has turned, and how much air is round it.
    kind: vec4<f32>,
    // The color of its air. w is how bright it is.
    air: vec4<f32>,
}

struct Voyage {
    // Toward the sun. w is how wide that is, in radians.
    sun: vec4<f32>,
    first: World,
    second: World,
}

@group(3) @binding(0) var<uniform> voyage: Voyage;
@group(3) @binding(1) var stars: texture_cube<f32>;
@group(3) @binding(2) var stars_sampler: sampler;
@group(3) @binding(3) var land: texture_2d<f32>;
@group(3) @binding(4) var tiled: sampler;
@group(3) @binding(5) var clouds: texture_2d<f32>;
@group(3) @binding(6) var bands: texture_2d<f32>;
@group(3) @binding(7) var cracks: texture_2d<f32>;
@group(3) @binding(8) var rings: texture_2d<f32>;

const PI = 3.14159265;
const LAND = 1u;
const SEA = 2u;
const GREEN = 3u;
const GIANT = 4u;
const ICE = 5u;
const STAR = 6u;
const HOLE = 7u;

// Where on a map of the world a place on it is.
fn unrolled(q: vec3<f32>, turned: f32) -> vec2<f32> {
    return vec2(atan2(q.x, q.z) / (2.0 * PI) + turned, 0.5 - asin(clamp(q.y, -1.0, 1.0)) / PI);
}

// How small a picture so many times round the world is drawn. `fine` is how much of the world one pixel covers.
fn level(fine: f32, times: f32, wide: f32) -> f32 {
    return max(log2(fine * times * wide / (2.0 * PI)), 0.0);
}

struct Ground {
    color: vec3<f32>,
    // How much of the sun it throws back like a mirror.
    shine: f32,
    // Light of its own.
    glow: vec3<f32>,
}

fn cover(at: vec2<f32>, fine: f32) -> f32 {
    let wide = textureSampleLevel(clouds, tiled, at, level(fine, 1.0, 2048.0)).r;
    // From close by there is more to see than the picture has.
    let close = textureSampleLevel(clouds, tiled, at * vec2(7.0, 5.0) + 0.37, level(fine, 7.0, 2048.0)).r;
    return clamp(wide + (close - 0.35) * 0.42 * smoothstep(0.02, 0.3, wide), 0.0, 1.0);
}

fn ground(kind: u32, q: vec3<f32>, turned: f32, fine: f32) -> Ground {
    let at = unrolled(q, turned);
    var g = Ground(vec3(0.0), 0.0, vec3(0.0));
    if kind == GIANT {
        let bend = textureSampleLevel(clouds, tiled, at * vec2(3.0, 2.0), level(fine, 3.0, 2048.0)).r;
        let c = textureSampleLevel(bands, tiled, at + vec2(0.0, (bend - 0.4) * 0.012), level(fine, 1.0, 2048.0)).rgb;
        let small = textureSampleLevel(bands, tiled, at * vec2(5.0, 3.0), level(fine, 5.0, 2048.0)).rgb;
        g.color = pow(mix(c, c * (0.55 + small), 0.5), vec3(1.6)) * vec3(1.5, 1.12, 0.86);
        // Storms, some with lightning in them.
        let storm = smoothstep(0.62, 0.95, bend);
        g.color = mix(g.color, vec3(0.95, 0.86, 0.78), storm * 0.35);
        return g;
    }
    if kind == ICE {
        let flat = q.xy * 1.7 + vec2(turned, 0.21);
        let wide = textureSampleLevel(cracks, tiled, flat, level(fine, 10.7, 1024.0));
        let close = textureSampleLevel(cracks, tiled, flat * 4.3 + 0.4, level(fine, 46.0, 1024.0));
        let snow = textureSampleLevel(clouds, tiled, at * vec2(2.0, 1.0), level(fine, 2.0, 2048.0)).r;
        var c = mix(vec3(0.33, 0.47, 0.58), vec3(0.8, 0.88, 0.94), smoothstep(0.1, 0.75, wide.r * 0.6 + snow * 0.6));
        c = mix(c, vec3(0.09, 0.25, 0.36), clamp(wide.g * 1.25 + close.g * 0.5, 0.0, 0.9));
        c *= 0.8 + 0.35 * close.r;
        g.color = c * 0.95;
        g.shine = 0.12;
        return g;
    }
    var c = textureSampleLevel(land, tiled, at, level(fine, 1.0, 4096.0)).rgb;
    let wet = smoothstep(-0.001, 0.004, c.b - max(c.r, c.g) * 1.05);
    c = c * c * 1.6 + c * 0.55 + vec3(0.0, 0.004, 0.014);
    if kind == GREEN {
        // Turned round, so that nobody knows it.
        c = mix(vec3(0.035, 0.11, 0.05) + c.ggg * vec3(0.35, 0.6, 0.3), vec3(0.004, 0.05, 0.055), wet);
    }
    if kind == SEA {
        c = mix(vec3(0.01, 0.055, 0.1), vec3(0.015, 0.09, 0.13), c.g * 3.0);
    }
    let over = cover(at, fine);
    let under = cover(at + vec2(0.0014, 0.001), fine);
    c *= 1.0 - under * 0.5;
    g.color = mix(c, vec3(1.0, 1.02, 1.06), smoothstep(0.1, 0.8, over) * 0.95);
    g.shine = select(wet, 1.0, kind == SEA) * (1.0 - smoothstep(0.0, 0.3, over));
    return g;
}

// A star from too near: it boils, and it is darker toward its edge.
fn boiling(q: vec3<f32>, up: f32, turned: f32, fine: f32) -> vec3<f32> {
    let p = q.xy;
    let t = globals.time * 0.0016;
    let drag = textureSampleLevel(clouds, tiled, p * 0.4 + vec2(t, turned), 3.0).r - 0.3;
    let cells = textureSampleLevel(cracks, tiled, p * 2.1 + drag * 0.16 + vec2(0.0, t), level(fine, 13.0, 1024.0));
    let small = textureSampleLevel(cracks, tiled, p * 5.7 - drag * 0.2 - vec2(t, 0.0), level(fine, 36.0, 1024.0));
    let wide = textureSampleLevel(clouds, tiled, p * 0.6 + 0.2, level(fine, 3.8, 2048.0) + 2.0).r;
    let hot = clamp(0.24 + wide * 0.7 + (cells.r - 0.4) * 0.35 + (small.r - 0.4) * 0.25 - cells.g * 0.45 - small.g * 0.2, 0.0, 1.0);
    let c = mix(vec3(0.13, 0.007, 0.001), vec3(0.95, 0.14, 0.012), smoothstep(0.05, 0.6, hot));
    return mix(c, vec3(1.9, 0.62, 0.1), smoothstep(0.55, 1.0, hot)) * (0.25 + 0.75 * pow(up, 0.7));
}

// The sun on the sea: a wide sheen, with no edge to it.
fn gleam(toward: f32) -> f32 {
    return 0.05 * pow(toward, 9.0) + 0.05 * pow(toward, 40.0);
}

fn world(w: World, d: vec3<f32>, behind: vec3<f32>, px: f32) -> vec3<f32> {
    let r = w.toward.w;
    if r <= 0.0 { return behind; }
    let kind = u32(w.kind.x);
    let c = w.toward.xyz;
    let s = voyage.sun.xyz;
    let b = dot(d, c);
    let off = acos(clamp(b, -1.0, 1.0));
    let half = asin(min(r, 1.0));
    var color = behind;

    if kind == HOLE {
        // Its shadow, the light that was bent all the way round it, and the disk of gas, which shows twice: across
        // it, and over the top, where what lies behind it is bent up.
        let side = normalize(cross(c, normalize(vec3(-0.28, 1.0, 0.0))));
        let top = cross(side, c);
        let p = vec2(dot(d, side), dot(d, top)) / r;
        let a = length(p);
        if b < 0.0 || a > 9.0 { return color; }
        color *= smoothstep(1.0, 1.9, a);
        let flat = vec2(p.x, p.y / 0.13);
        let out = length(flat);
        let t = globals.time * 0.02;
        let gas = textureSampleLevel(clouds, tiled, vec2(atan2(flat.y, flat.x) / (2.0 * PI) + t / max(out, 1.0), out * 0.16), 2.0).r;
        // What comes toward us is brighter.
        let shift = 1.0 + 0.75 * clamp(-p.x / max(a, 0.6), -1.0, 1.0);
        let warm = mix(vec3(1.0, 0.36, 0.08), vec3(1.5, 1.25, 1.0), smoothstep(4.4, 1.7, out));
        let disk = smoothstep(1.55, 2.0, out) * smoothstep(6.4, 2.4, out) * (0.45 + gas * 1.1);
        let before = p.y < 0.0 || a > 1.0;
        let arch = exp(-pow((a - 1.42 - 0.12 * p.y) / 0.2, 2.0)) * (0.55 + 0.45 * smoothstep(-1.4, 0.4, p.y));
        color += warm * disk * shift * 2.2 * select(0.0, 1.0, before);
        color += vec3(1.4, 0.85, 0.42) * arch * shift * 1.1;
        color += vec3(1.6, 1.2, 0.85) * exp(-pow((a - 1.03) / max(0.025, px / r), 2.0)) * shift;
        color += vec3(0.5, 0.2, 0.07) * exp(-a * 0.75) * 0.35 * smoothstep(0.95, 1.1, a);
        return color;
    }

    // Air over its edge, against the dark. It is under the first pixels of the world too, or a dark line would show.
    if b > 0.0 {
        let high = max(off - half, 0.0) / max(half, 0.02);
        let day = smoothstep(-0.25, 0.4, dot(normalize(d * b - c), s));
        if kind == STAR {
            color += vec3(1.0, 0.24, 0.04) * (0.5 * exp(-high * 16.0) + 0.13 * exp(-high * 2.6)) * w.air.w;
        } else {
            color += w.air.rgb * w.air.w * day * w.kind.z * (0.85 * exp(-high * 60.0) + 0.1 * exp(-high * 11.0));
        }
    }

    let gap = r * r - (1.0 - b * b);
    if gap > 0.0 && b > 0.0 {
        let near = b - sqrt(gap);
        let q = (d * near - c) / r;
        let facing = clamp(dot(q, -d), 0.0, 1.0);
        let edge = smoothstep(0.0, px * r * 2.0 + 0.00002, gap);
        // Its face as it is turned to us, whichever way that is.
        let side = normalize(cross(vec3(0.0, 1.0, 0.0), -c));
        let face = vec3(dot(q, side), dot(q, cross(-c, side)), dot(q, -c));
        let fine = px * near / r / max(facing, 0.12);
        if kind == STAR {
            return mix(color, boiling(face, facing, w.kind.y, fine) * w.air.w, edge);
        }
        let g = ground(kind, face, w.kind.y, fine);
        let lit = dot(q, s);
        let day = smoothstep(-0.1, 0.42, lit);
        let warm = mix(vec3(1.0, 0.52, 0.3), vec3(1.0), smoothstep(0.0, 0.34, lit));
        var c0 = g.color * day * warm * 1.05;
        c0 += vec3(1.0, 0.84, 0.6) * gleam(max(dot(reflect(d, q), s), 0.0)) * g.shine * day;
        // Air between us and the ground, thicker toward the edge.
        let haze = pow(1.0 - facing, 2.6) * w.kind.z;
        c0 = mix(c0, w.air.rgb * w.air.w * (0.015 + day), clamp(haze * 0.9 + 0.03 * w.kind.z, 0.0, 1.0));
        color = mix(color, c0, edge);
    }
    // Rings, seen nearly edge on.
    if w.kind.w > 0.0 {
        let n = normalize(vec3(0.3, 0.92, 0.36));
        let t = dot(c, n) / dot(d, n);
        if t > 0.0 {
            let q = (d * t - c) / r;
            let x = (length(q) - 1.32) / 1.13;
            let front = gap <= 0.0 || t < b - sqrt(max(gap, 0.0));
            if x > 0.0 && x < 1.0 && front {
                let ring = textureSampleLevel(rings, tiled, vec2(x, 0.5), 0.0);
                let back = dot(q, s);
                let shade = select(1.0, smoothstep(0.94, 1.04, length(q - s * back)), back < 0.0);
                color = mix(color, ring.rgb * vec3(1.0, 0.95, 0.88) * shade * 0.9, ring.a * 0.9);
            }
        }
    }
    return color;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    let px = max(length(fwidth(d)), 1e-5);
    var color = textureSampleLevel(stars, stars_sampler, vec3(d.x, d.y, -d.z), 0.0).rgb * 1.5;
    let a = acos(clamp(dot(d, voyage.sun.xyz), -1.0, 1.0));
    let wide = voyage.sun.w;
    if wide > 0.0 {
        color += vec3(1.0, 0.95, 0.86) * (smoothstep(wide, wide * 0.8, a) * 3.0 + 0.4 * exp(-a * 26.0) + 0.1 * exp(-a * 6.0));
    }
    color = world(voyage.second, d, color, px);
    color = world(voyage.first, d, color, px);
    return vec4(color, 1.0);
}
