// The inside of a colony shaped like a drum: the land that closes overhead, the lamp down its axis,
// its far ends, the clouds, and a hole in the hull. All worked out for each pixel that nothing
// stands in front of, from pictures. Also what is seen through the hole in the ground.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Drum {
    // The color of the air, linear. w is 1 for the hole in the ground, where there is only space.
    air: vec4<f32>,
    // The great hole: its angle round the axis, z, and radius. w is how fast air dims, per metre.
    hole: vec4<f32>,
    // The z of a wall that ends the drum on this side, or 0 for none. There is a hole in it, where nothing solid is.
    wall: vec4<f32>,
}

@group(3) @binding(0) var<uniform> drum: Drum;
@group(3) @binding(1) var land: texture_2d<f32>;
@group(3) @binding(2) var land_sampler: sampler;
@group(3) @binding(3) var clouds: texture_2d<f32>;
@group(3) @binding(4) var clouds_sampler: sampler;
@group(3) @binding(5) var stars: texture_cube<f32>;
@group(3) @binding(6) var stars_sampler: sampler;
@group(3) @binding(7) var globe: texture_2d<f32>;
@group(3) @binding(8) var globe_sampler: sampler;

const PI = 3.14159265;
// These match art/blender/drum_land.py.
const R = 3200.0;
const FLAT = 1000.0;
const AXIS = 3039.74;
const REPEAT = 11000.0;
// From the middle to either end.
const LONG = 11000.0;
// The clouds hang this far from the axis.
const SHELL = 2380.0;
// The drum turns once in two minutes, which is what holds everyone down.
const SPIN = 0.053;

fn cloud(p: vec2<f32>) -> f32 {
    return textureSampleLevel(clouds, clouds_sampler, p, 1.0).r;
}

// Space, as it wheels past. d is a direction inside the drum.
fn outside(d: vec3<f32>) -> vec3<f32> {
    let a = globals.time * SPIN;
    let e = vec3(d.x * cos(a) - d.y * sin(a), d.x * sin(a) + d.y * cos(a), d.z);
    var color = textureSampleLevel(stars, stars_sampler, vec3(e.x, e.y, -e.z), 0.0).rgb * 5.0;
    // The galaxy, as bright as the eye has it once it is used to the dark. Black would look like a floor.
    let plane = dot(e, normalize(vec3(0.62, 0.7, 0.35)));
    let drift = cloud(vec2(atan2(e.x, e.y) * 0.3, e.z * 0.7)) * 0.7 + cloud(e.xz * 1.9 + e.y) * 0.4;
    color += mix(vec3(0.012, 0.02, 0.045), vec3(0.22, 0.2, 0.27), exp(-plane * plane * 9.0) * drift * drift);
    // The sun, and a moon that passes under the city half a turn after the planet has gone over it.
    let sun = dot(e, normalize(vec3(-0.76, 0.5, 0.41)));
    color += vec3(1.0, 0.94, 0.84) * (smoothstep(0.99975, 0.9999, sun) * 40.0 + pow(max(sun, 0.0), 900.0) * 1.2);
    let moon = normalize(vec3(-0.16, -0.52, -0.84));
    let m = dot(e, moon);
    let slack = 0.0576 - (1.0 - m * m);
    if slack > 0.0 && m > 0.0 {
        let q = (e * (m - sqrt(slack)) - moon) / 0.24;
        let rock = cloud(q.xy * 0.35 + 0.2) * 0.8 + cloud(q.yx * 1.3 + q.z * 0.4) * 0.45;
        color = vec3(0.62, 0.58, 0.54) * (0.45 + rock * 0.75) * clamp(dot(q, normalize(vec3(-0.76, 0.5, 0.41))) * 1.3 + 0.12, 0.0, 1.0);
    }
    // The planet, half of it lit.
    // Through a hole in the wall it goes round what is straight ahead.
    let ahead = drum.wall.x < 0.0;
    let to = select(normalize(vec3(0.52, 0.52, -0.68)), normalize(vec3(0.27, 0.24, -0.93)), ahead);
    let wide = select(0.34, 0.4, ahead);
    let b = dot(e, to);
    let gap = wide * wide - (1.0 - b * b);
    if gap > 0.0 && b > 0.0 {
        let q = (e * (b - sqrt(gap)) - to) / wide;
        let at = vec2(atan2(q.x, q.z) / (2.0 * PI) + 0.5, acos(clamp(q.y, -1.0, 1.0)) / PI);
        let day = clamp(dot(q, normalize(vec3(-0.76, 0.5, 0.41))) * 1.2 + 0.1, 0.0, 1.0);
        let edge = pow(1.0 - clamp(dot(q, -e), 0.0, 1.0), 3.0);
        color = textureSampleLevel(globe, globe_sampler, at, 0.0).rgb * day * 1.5 + vec3(0.25, 0.5, 0.95) * edge * day * 1.2;
    }
    return color;
}

// The wall at the end of the drum: rings of terraces and shafts that run in to the harbour on the axis, with the
// lights of those who live in it. m is a place on it from the axis, and px how much of it a pixel covers.
fn bulk(m: vec2<f32>, px: f32) -> vec3<f32> {
    let r = length(m);
    let w = atan2(m.x, -m.y);
    let storey = 104.0;
    let ring = r / storey;
    let level = floor(ring);
    let up = fract(ring);
    // As many bays in each ring as leave them about as wide as they are high.
    let bays = floor(r / 120.0) * 6.0 + 12.0;
    let bay = w / (2.0 * PI) * bays;
    let side = abs(fract(bay) - 0.5);
    let soft = clamp(px / storey, 0.004, 0.5);
    let own = cloud(vec2(floor(bay) * 0.137 + level * 0.391, level * 0.271 + 0.1));
    var color = mix(vec3(0.115, 0.125, 0.14), vec3(0.24, 0.245, 0.245), smoothstep(0.3, 0.7, own));
    // Stains that run down.
    color *= 0.75 + 0.5 * cloud(vec2(w * 3.0, r / 900.0));
    // The edge of each terrace catches the light of the lamp, and has shade under it.
    color *= 1.0 - 0.6 * smoothstep(0.2, 0.0, up) * (1.0 - soft);
    color += vec3(0.2, 0.18, 0.15) * smoothstep(0.95 - soft, 0.97, up);
    color *= 1.0 - 0.55 * smoothstep(0.465 - soft, 0.49, side);
    // Rows of windows, some of the bays dark.
    let cell = vec2(fract(bay) * 14.0, up * 9.0);
    let pane = step(0.25, fract(cell.x)) * step(0.45, fract(cell.y)) * step(1.0, cell.y) * step(cell.y, 8.0);
    let house = smoothstep(0.42, 0.5, own);
    let lone = step(0.42, cloud(vec2(floor(cell.x) * 0.173 + floor(bay) * 0.37, floor(cell.y) * 0.219 + level * 0.41)));
    let fine = smoothstep(9.0, 3.0, px);
    color += vec3(1.1, 0.82, 0.48) * house * mix(0.13, pane * lone * 0.9, fine);
    // Shafts for the lifts, with a line of light down each.
    let shaft = abs(fract(w / (2.0 * PI) * 16.0) - 0.5) * 2.0 * PI * r / 16.0;
    color = mix(color, vec3(0.05, 0.055, 0.065), smoothstep(26.0, 22.0, shaft));
    color += vec3(0.7, 1.1, 1.4) * smoothstep(4.0 + px, 2.0, shaft) * (0.35 + 0.65 * step(0.5, fract(r / 48.0 - globals.time * 0.2)));
    // Great ribs.
    let rib = abs(fract(w / (2.0 * PI) * 16.0 + 0.5) - 0.5) * 2.0 * PI * r / 16.0;
    color = mix(color, vec3(0.33, 0.33, 0.32), smoothstep(20.0, 17.0, rib) * 0.8);
    // The harbour.
    let gate = smoothstep(400.0, 385.0, r);
    color = mix(color, vec3(0.3, 0.3, 0.29) + vec3(0.25) * smoothstep(0.4, 0.5, abs(fract(w * 24.0 / PI) - 0.5)), gate);
    return color + vec3(1.5, 1.25, 0.9) * smoothstep(300.0, 280.0, r);
}

struct Rim {
    // From 0, in the open, to 1, where the land is whole.
    whole: f32,
    // Hot, torn metal along the edge.
    hot: f32,
    away: vec2<f32>,
}

fn torn(q: vec2<f32>) -> Rim {
    var rim: Rim;
    rim.away = q - vec2(drum.hole.x * R, drum.hole.y);
    let far = length(rim.away * vec2(1.0, 0.74));
    let ragged = cloud(q / 1900.0) * 0.6 + cloud(q / 420.0 + 0.3) * 0.25;
    let edge = far * (0.8 + 0.42 * ragged) / drum.hole.z;
    rim.whole = smoothstep(0.9, 1.12, edge);
    rim.hot = smoothstep(0.86, 0.93, edge) * smoothstep(1.02, 0.94, edge);
    return rim;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let o = view.world_position;
    let d = normalize(in.world_position.xyz - o);
    if drum.air.w > 0.5 {
        return vec4(outside(d), 1.0);
    }
    let walled = drum.wall.x < 0.0;
    // How far it is to the wall, for whoever looks that way.
    let near = select(1.0e9, (drum.wall.x - o.z) / d.z, walled && d.z < -1e-4);
    if walled && o.z < drum.wall.x {
        return vec4(outside(d), 1.0);
    }
    let c = vec2(o.x, o.y - AXIS);
    let a = max(dot(d.xy, d.xy), 1e-7);
    let b = dot(c, d.xy);
    let s = dot(c, c);
    var t = (-b + sqrt(max(b * b - a * (s - R * R), 0.0))) / a;
    var p = o + d * t;
    // The strip that the arena is on is flat.
    if p.y < 0.0 && d.y < 0.0 {
        t = -o.y / d.y;
        p = o + d * t;
    }
    var color: vec3<f32>;
    var open = 0.0;
    let turn = atan2(p.x, AXIS - p.y);
    let q = vec2(turn * R, p.z);
    var swirl = vec2(0.0);
    if near < t {
        t = near;
        p = o + d * t;
        // What is not covered by the wall's own model here is where it is open.
        if length(p.xy) < 806.0 {
            return vec4(outside(d), 1.0);
        }
        color = bulk(vec2(p.x, p.y - AXIS), length(fwidth(d)) * t / max(-d.z, 0.1));
    } else if abs(p.z) > LONG {
        // An end of the drum: rings of terraces round the harbour in the middle.
        t = (LONG - o.z * sign(d.z)) / max(abs(d.z), 1e-6);
        p = o + d * t;
        let m = vec2(p.x, p.y - AXIS);
        let r = length(m) / R;
        let w = atan2(m.x, m.y);
        let step = fract(r * 11.0);
        let rib = smoothstep(0.47, 0.5, abs(fract(w * 12.0 / PI) - 0.5)) * smoothstep(0.16, 0.2, r);
        let towns = textureSampleLevel(land, land_sampler, vec2(w / (2.0 * PI) + 0.5, r * 0.7), 1.0).rgb;
        color = mix(vec3(0.16, 0.165, 0.17), towns * 1.6, 0.55) * (0.55 + 0.6 * step) + vec3(0.12) * rib;
        color += vec3(1.5, 1.25, 0.9) * smoothstep(0.125, 0.115, r);
    } else {
        // The slope of the picture on the screen, worked out so that no seam shows where the angle
        // starts again.
        let along = vec3(cos(turn), sin(turn), 0.0);
        let px = max(length(fwidth(d)), 1e-5) * t;
        let lean = max(abs(dot(d, vec3(-sin(turn), cos(turn), 0.0))), 0.05);
        let look = normalize(vec3(d - dot(d, vec3(-sin(turn), cos(turn), 0.0)) * vec3(-sin(turn), cos(turn), 0.0)) + 1e-5);
        let size = vec2(2.0 * PI * R, REPEAT);
        let far = vec2(dot(look, along), look.z) * px * 0.5 / lean / size;
        let wide = vec2(-look.z, dot(look, along)) * px * 0.5 / size;
        let uv = q / size + 0.5;
        color = textureSampleGrad(land, land_sampler, uv, far, wide).rgb;
        // Close by, the picture alone is too coarse.
        let near = exp(-t / 1500.0);
        color *= 1.0 + near * (cloud(q / 90.0) - 0.4) * 0.5;
        // Far land goes grey through the air, so what is left of it is stronger.
        color = max(mix(vec3(dot(color, vec3(0.3, 0.55, 0.15))), color, 1.25), vec3(0.0)) * vec3(2.6, 2.4, 2.1);
        let rim = torn(q);
        if rim.whole < 1.0 {
            let frame = max(smoothstep(0.42, 0.47, abs(fract(q.x / 170.0) - 0.5)), smoothstep(0.42, 0.47, abs(fract(q.y / 210.0) - 0.5)));
            let burnt = vec3(0.045, 0.04, 0.04) * (0.6 + frame);
            open = 1.0 - smoothstep(0.0, 0.3, rim.whole);
            color = mix(burnt, color, smoothstep(0.55, 1.0, rim.whole));
            color = mix(color, outside(d), open * (1.0 - 0.75 * frame * smoothstep(0.0, 0.1, rim.whole + 0.02)));
            color += vec3(1.6, 0.42, 0.08) * rim.hot * 0.12;
        }
        // The air on its way out drags the clouds round with it.
        let pull = exp(-length(rim.away) / 1900.0);
        swirl = vec2(-rim.away.y, rim.away.x) * pull * 0.55 + rim.away * pull * 0.3;
    }
    let haze = 1.0 - exp(-t * drum.hole.w);
    // Toward the lamp the air is brighter, and warmer.
    let across = normalize(d.xy + vec2(0.0, 1e-6));
    let miss = abs(c.x * across.y - c.y * across.x);
    let ahead = -dot(c, across) / max(sqrt(a), 1e-4);
    let warm = vec3(1.0, 0.86, 0.62);
    let glow = select(0.0, exp(-miss / 900.0) * 0.32 + exp(-miss / 210.0) * 0.4, ahead > 0.0);
    color = mix(color, drum.air.rgb, haze * (1.0 - 0.9 * open));

    // Clouds, seen from below or through them.
    let shell = b * b - a * (s - SHELL * SHELL);
    if shell > 0.0 {
        let root = sqrt(shell);
        for (var k = 0; k < 2; k++) {
            // The further side first.
            let u = (-b + root * select(-1.0, 1.0, k == 0)) / a;
            let g = o + d * u;
            if u <= 0.0 || u > t || abs(g.z) > LONG { continue; }
            // A hole in the wall draws them out in long bands.
            let w = vec2(atan2(g.x, AXIS - g.y) * SHELL, select(g.z + globals.time * 6.0, g.z * 0.4 + globals.time * 22.0, walled));
            let puff = cloud((w + swirl) / 5200.0) * 0.8 + cloud((w + swirl * 1.6) / 1500.0 + 0.4) * 0.35;
            let thick = smoothstep(0.3, 0.95, puff) * clamp(abs(dot(vec2(g.x, g.y - AXIS), d.xy)) / SHELL * 3.0, 0.0, 1.0);
            let lit = mix(vec3(0.95, 0.93, 0.88), drum.air.rgb, 1.0 - exp(-u * drum.hole.w * 0.9));
            color = mix(color, lit * (0.75 + 0.35 * puff), thick * 0.85 * (1.0 - open * 0.9));
        }
    }
    if ahead > 0.0 && ahead < t * 1.02 && !(near < 1.0e8 && ahead > near) {
        color += warm * (smoothstep(46.0, 26.0, miss) * 5.0 + glow) * exp(-ahead / 13000.0);
    }
    return vec4(color, 1.0);
}
