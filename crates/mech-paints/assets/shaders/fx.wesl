// Every flame, trail, spark and puff of smoke, in one draw. Each quad says what it is.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

struct Fx {
    sun: vec4<f32>,
}

@group(3) @binding(0) var<uniform> fx: Fx;

@group(3) @binding(1) var clouds: texture_2d<f32>;
@group(3) @binding(2) var tiled: sampler;

// In whole numbers, because neighboring cells have to agree on the corner they share. With fractions
// some graphics cards round the two differently, and the edges of the cells show.
fn hash(p: vec2<f32>) -> f32 {
    var h = u32(i32(p.x)) * 0x8da6b343u + u32(i32(p.y)) * 0xd8163841u;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    return f32((h ^ (h >> 15u)) >> 8u) / 16777216.0;
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0)), u.x), u.y);
}

// From the picture made in fx.rs, which is 8 across: the cloud, its slope across and down, and a
// softer one. `level` is how small it is on the screen.
fn cloudy(p: vec2<f32>, level: f32) -> vec4<f32> {
    return textureSampleLevel(clouds, tiled, p / 8.0, level);
}

// Fire that takes the usual color times another, or burns in a color of its own if that has less than no red.
// Then it is as bright as usual, and what was near white stays pale. fx.rs does the same for what isn't drawn here.
fn burning(usual: vec3<f32>, color: vec3<f32>) -> vec3<f32> {
    if color.r >= 0.0 {
        return usual * color;
    }
    let own = abs(color);
    let bright = max(own.r, max(own.g, own.b));
    let top = max(max(usual.r, max(usual.g, usual.b)), 0.0001);
    let pale = min(usual.r, min(usual.g, usual.b)) / top;
    return mix(own / bright, vec3(1.0), pale * 0.8) * top * bright;
}

// Bubbles in a grid, each somewhere in its own cell: how much of a skin there is here, and how much of a glint.
fn bubbles(p: vec2<f32>, many: f32) -> vec2<f32> {
    let cell = floor(p);
    let dice = vec3(hash(cell), hash(cell + 71.0), hash(cell + 137.0));
    let wide = 0.16 + 0.3 * dice.z * dice.z;
    let off = fract(p) - wide - dice.xy * (1.0 - 2.0 * wide);
    let r = length(off) / wide;
    let there = step(hash(cell + 31.0), many);
    let skin = smoothstep(1.0, 0.9, r) * (0.14 + 0.86 * smoothstep(0.55, 0.96, r));
    let glint = smoothstep(0.34, 0.0, length(off / wide + vec2(0.34, 0.4)));
    return vec2(skin, glint) * there;
}

// in.color is the light it gives (rgb) and how much it hides (a).
// in.uv_b is the kind, with a seed in its fraction, and the age from 0 to 1 on top of how many
// eighths of a meter it takes to fade into the ground: 200 where there is none, as fx.rs has it.
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let kind = u32(floor(in.uv_b.x));
    let seed = fract(in.uv_b.x) * 97.0;
    let age = fract(in.uv_b.y);
    let soft = floor(in.uv_b.y);
    let q = in.uv * 2.0 - 1.0;
    let r = length(q);
    let level = log2(max(length(dpdx(q)), length(dpdy(q))) * 64.0);
    // What comes between the corners of a sprite may be a hair under 200, and nothing else is over 112.
    let ground = select(clamp(in.world_position.y * 8.0 / max(soft, 0.01), 0.0, 1.0), 1.0, soft > 150.0);
    if kind == 0u {
        // Glow.
        let g = max(0.0, (exp(-r * r * 9.0) + 0.22 * exp(-r * 4.0)) * (1.0 - r * r)) * ground;
        return vec4(in.color.rgb * g, in.color.a * g);
    }
    if kind == 1u || kind == 2u {
        // Smoke, and fire that cools into it.
        if r >= 1.0 {
            return vec4(0.0);
        }
        let bend = cloudy(q * 1.3 + seed + 4.0, level + 3.4);
        let c = cloudy(q * 2.1 + vec2(bend.r - 0.54, bend.a - 0.5) * 1.1 + seed, level + 1.0);
        let n = c.r;
        let d = (1.0 - r * r) * 1.15 + (n - 0.5) * 2.4 - 0.2 - age * 0.35;
        let a = smoothstep(0.0, 0.42, d) * smoothstep(1.0, 0.8, r) * ground;
        let z = sqrt(1.0 - r * r);
        let bump = (c.gb - 0.5) * 3.0;
        let nv = normalize(vec3(q.x - bump.x, -q.y + bump.y, z + 0.35));
        let nw = (view.world_from_view * vec4(nv, 0.0)).xyz;
        let lit = clamp(dot(nw, fx.sun.xyz) * 0.55 + 0.55, 0.0, 1.1);
        if kind == 1u {
            return vec4(in.color.rgb * (0.12 + 1.05 * lit) * a * in.color.a, a * in.color.a);
        }
        let hot = clamp(d * 0.95 + (n - 0.5) * 1.5 + 0.26 - age * 1.35, 0.0, 1.0);
        let flame = vec3(0.9, 0.13, 0.015) * smoothstep(0.0, 0.3, hot) + vec3(2.3, 0.85, 0.12) * smoothstep(0.25, 0.75, hot) + vec3(2.6, 2.1, 1.1) * smoothstep(0.7, 1.05, hot);
        let soot = vec3(0.05, 0.045, 0.045) * (0.3 + lit);
        let hide = a * in.color.a;
        return vec4((burning(flame, in.color.rgb) + soot) * hide, hide * mix(1.0, 0.8, hot));
    }
    if kind == 3u {
        // Streak: bright down the middle, tapering to the tail.
        let across = exp(-q.x * q.x * 7.0) - 0.0009;
        let along = smoothstep(0.0, 0.7, in.uv.y) * smoothstep(1.0, 0.94, in.uv.y);
        let g = max(across, 0.0) * along;
        return vec4(in.color.rgb * g, in.color.a * g);
    }
    if kind == 4u {
        // Shock ring, thin at the front and dragging dust behind it.
        let a = atan2(q.y, q.x);
        let ragged = (cloudy(vec2(a * 5.093, seed + r * 3.0), level + 2.0).r - 0.5) * 0.2;
        let inner = mix(0.78, 0.45, smoothstep(0.0, 0.25, in.color.a));
        let front = smoothstep(0.98, 0.9, r + ragged * 0.3) * smoothstep(inner, 0.92, r + ragged);
        let k = front * (0.4 + 0.6 * cloudy(vec2(a * 14.006, r * 9.0 + seed), level + 3.0).r);
        return vec4(in.color.rgb * k, in.color.a * k);
    }
    if kind == 5u {
        // Beam: a white core in a colored sheath, with ripples running along it.
        let ripple = 0.85 + 0.3 * noise(vec2(in.uv.y * 60.0 - age * 40.0, seed));
        let core = exp(-q.x * q.x * 90.0) * 3.0;
        let sheath = exp(-q.x * q.x * 9.0) - 0.0002;
        return vec4((vec3(core) + in.color.rgb * max(sheath, 0.0)) * ripple, 0.0);
    }
    if kind == 7u {
        // Star: a white middle, and spikes of gas that no two shots share.
        let a = atan2(q.y, q.x);
        let long = 0.35 + 0.65 * noise(vec2(a * 1.6 + 5.0, seed));
        let spike = pow(0.5 + 0.5 * cos(a * 5.0 + seed), 7.0) + 0.6 * pow(0.5 + 0.5 * cos(a * 3.0 - seed * 1.7), 11.0);
        let g = exp(-r * r * 26.0) * 2.4 + spike * exp(-r * 4.2 / long) * (1.0 - r * r) * 1.5;
        let k = max(g, 0.0) * smoothstep(1.0, 0.8, r) * ground;
        return vec4(in.color.rgb * k + vec3(max(k - 1.1, 0.0)) * in.color.r * 0.5, 0.0);
    }
    if kind == 8u {
        // Lightning: a thin line that wanders, pinned at both ends.
        let y = in.uv.y;
        let pin = smoothstep(0.0, 0.2, y) * smoothstep(1.0, 0.7, y);
        let x = ((noise(vec2(y * 5.0, seed)) - 0.5) * 1.3 + (noise(vec2(y * 17.0, seed + 7.0)) - 0.5) * 0.5) * pin;
        let d = q.x - x;
        let k = (exp(-d * d * 420.0) * 1.6 + 0.2 * exp(-d * d * 30.0)) * smoothstep(1.0, 0.75, abs(q.x)) * smoothstep(1.0, 0.9, y);
        return vec4(in.color.rgb * k, 0.0);
    }
    if kind == 9u {
        // Jet: narrow and white at the root, wide and ragged at the end.
        let y = in.uv.y;
        let n = cloudy(vec2(q.x * 1.6 + seed, y * 3.4 - age * 5.0 + seed), level + 1.0).r;
        let wide = 0.16 + 0.74 * pow(y, 0.7);
        let body = 1.0 - abs(q.x) / wide;
        let d = body * 1.2 + (n - 0.5) * 1.9 * (0.3 + y) - y * y * 0.75 - smoothstep(0.7, 1.0, y) * 0.9 - age * 0.3;
        let hot = clamp(d, 0.0, 1.0);
        let flame = vec3(1.0, 0.2, 0.03) * smoothstep(0.0, 0.3, hot) + vec3(2.6, 1.2, 0.25) * smoothstep(0.25, 0.7, hot) + vec3(4.0, 3.6, 2.8) * smoothstep(0.6, 1.0, hot);
        return vec4(burning(flame, in.color.rgb), smoothstep(0.0, 0.4, hot) * in.color.a);
    }
    if kind == 10u {
        // Bubbles: a swarm of them in three sizes, thickest in the middle. From far off only the haze of them is left.
        if r >= 1.0 {
            return vec4(0.0);
        }
        let bend = cloudy(q * 0.9 + seed, level + 3.0);
        let thick = clamp((1.0 - r * r) * 1.25 + (bend.r - 0.5) * 1.7 - age * 0.55, 0.0, 1.0);
        let all = bubbles(q * 2.6 + seed, thick * 0.7) + bubbles(q * 5.3 + seed * 1.7, thick * 0.9) * 0.9 + bubbles(q * 10.5 + seed * 2.3, thick) * 0.75;
        let fine = smoothstep(4.6, 2.6, level);
        let haze = thick * thick * mix(0.5, 0.13, fine);
        let a = clamp(mix(haze, haze + all.x * 0.75, fine), 0.0, 1.0) * in.color.a * ground;
        let top = 0.75 + 0.5 * dot((view.world_from_view * vec4(q.x, -q.y, 0.4, 0.0)).xyz, vec3(0.0, 0.7, 0.0));
        return vec4(in.color.rgb * (a * top + all.y * fine * in.color.a * ground * 0.9), a * 0.72);
    }
    if kind == 11u {
        // A hollow in the water: its skin catches the light all round its edge, and is rough with what it tears along.
        let n = cloudy(q * 1.9 + seed, level + 2.0);
        let edge = r + (n.r - 0.5) * 0.14;
        if edge >= 1.0 {
            return vec4(0.0);
        }
        let skin = smoothstep(0.5, 0.97, edge) * smoothstep(1.0, 0.97, edge);
        let inside = smoothstep(1.0, 0.94, edge) * (0.1 + 0.22 * n.a * n.a);
        let k = (skin * (0.8 + 0.7 * n.r) + inside) * in.color.a;
        return vec4(in.color.rgb * k * 1.5, clamp(k * 0.55, 0.0, 0.9));
    }
    // Trail: a ribbon of smoke, thinning at the sides.
    let n = cloudy(vec2(q.x * 1.4 + seed, in.uv.y * 0.6 + seed), level).r;
    let a = smoothstep(1.0, 0.25, abs(q.x) + (n - 0.5) * 0.9) * in.color.a;
    return vec4(in.color.rgb * a * (0.55 + 0.6 * n), a);
}
