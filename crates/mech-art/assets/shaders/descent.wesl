// The sky over a ship that is on its way down: Earth, which grows until it fills all that is ahead, its
// air, and at the end the fire that the ship makes of that air.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Descent {
    // Toward the sun.
    sun: vec4<f32>,
    // Toward Earth's middle. w is the sine of half its width.
    earth: vec4<f32>,
    // How much of the air burns, and how far down it is, both from 0 to 1. z is how far evening has come over it.
    air: vec4<f32>,
}

@group(3) @binding(0) var<uniform> descent: Descent;
@group(3) @binding(1) var stars: texture_cube<f32>;
@group(3) @binding(2) var stars_sampler: sampler;
@group(3) @binding(3) var land: texture_2d<f32>;
@group(3) @binding(4) var land_sampler: sampler;
// Red is how thick the clouds are, green how they are lit, and blue a grain drawn out along y.
@group(3) @binding(5) var clouds: texture_2d<f32>;
@group(3) @binding(6) var clouds_sampler: sampler;

const PI = 3.14159265;
const AIR = vec3(0.17, 0.42, 0.95);
// What the ship falls toward: 36 degrees north and 6 west, where a sea begins between two coasts.
const LATITUDE = 0.63;
const LONGITUDE = -0.1;

fn chance(p: vec2<f32>) -> vec3<f32> {
    var q = fract(vec3(p.xyx) * vec3(0.1031, 0.103, 0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.xxy + q.yzz) * q.zyx);
}

// The lights of towns, one to each cell, so many cells to the width of the planet. Most are faint. None is smaller than a pixel.
fn lamps(flat: vec2<f32>, often: f32, share: f32) -> f32 {
    let p = flat * often;
    let cell = floor(p);
    let dice = chance(cell);
    let off = p - cell - 0.25 - 0.5 * dice.xy;
    let pixel = max(fwidth(p.x) + fwidth(p.y), 1e-4) * 0.6;
    let wide = max(0.05 + 0.11 * dice.z, pixel);
    // It is as bright in all, however many pixels it is.
    let size = (0.05 + 0.11 * dice.z) / wide;
    return smoothstep(1.0, 0.0, length(off) / wide) * size * size * step(1.0 - share, dice.x * 0.5 + dice.y * 0.5) * (0.3 + 1.7 * dice.z * dice.z);
}

// Night over land: towns, thick in some places and thin in others, and more of them the nearer it is.
fn towns(flat: vec2<f32>, grain: f32, land_there: f32) -> vec3<f32> {
    let low = descent.air.y;
    let here = textureSampleLevel(clouds, clouds_sampler, flat * 2.1 + vec2(0.31, 0.77), 0.0).r;
    let thick = 0.16 + 0.5 * smoothstep(0.1, 0.7, here);
    let many = lamps(flat, 210.0, thick) + lamps(flat, 640.0, thick) * (0.35 + low) + lamps(flat + 0.13, 1900.0, thick) * low * 1.6;
    let glow = 0.035 * smoothstep(0.25, 0.8, here) * (0.5 + grain);
    return (vec3(1.0, 0.66, 0.32) * (many * 1.5 + glow)) * land_there;
}

fn earth_at(q: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let s = descent.sun.xyz;
    let out = -descent.earth.xyz;
    let east = normalize(cross(vec3(0.0, 1.0, 0.0), out));
    let north = cross(out, east);
    let e = dot(q, east);
    let n = dot(q, north);
    let o = dot(q, out);
    let at = vec2(LONGITUDE + atan2(e, o * cos(LATITUDE) - n * sin(LATITUDE)), asin(clamp(o * sin(LATITUDE) + n * cos(LATITUDE), -1.0, 1.0)));
    let uv = vec2(at.x / (2.0 * PI) + 0.5, 0.5 - at.y / PI);
    var ground = textureSampleGrad(land, land_sampler, uv, dpdx(uv), dpdy(uv)).rgb;
    ground = ground * ground * 1.5 + ground * 0.5 + vec3(0.0, 0.004, 0.014);
    // Clouds are laid out flat round what it falls toward, so that they are finest there.
    let away = acos(clamp(o, -1.0, 1.0));
    let flat = vec2(e, -n) * (away / max(sin(away), 1e-3));
    let low = descent.air.y;
    let sky = flat * 0.95 + vec2(0.5, 0.47) + globals.time * vec2(0.0004, 0.0001);
    let broad = textureSampleGrad(clouds, clouds_sampler, sky, dpdx(sky), dpdy(sky));
    let near = flat * 5.3 + globals.time * vec2(0.0014, 0.0005);
    let fine = textureSampleGrad(clouds, clouds_sampler, near, dpdx(near), dpdy(near));
    let cover = clamp(broad.r * 1.05 + fine.r * (0.1 + 0.5 * low) * (0.25 + broad.r) - 0.03, 0.0, 1.0);
    let bumps = 0.62 + broad.g * 0.5 + (fine.g - 0.5) * 0.7 * low;

    let lit = dot(q, s) - descent.air.z;
    let day = smoothstep(-0.06, 0.42, lit);
    let warm = mix(vec3(1.0, 0.48, 0.26), vec3(1.0), smoothstep(0.02, 0.34, lit));
    let sea = smoothstep(-0.001, 0.004, ground.b - max(ground.r, ground.g) * 1.05);
    let shine = pow(max(dot(reflect(d, q), s), 0.0), 110.0) * sea * (1.0 - cover);
    var color = mix(ground * (1.0 - broad.r * 0.3), vec3(0.86, 0.9, 0.96) * bumps, cover);
    color = color * day * warm + towns(flat, fine.b, (1.0 - sea) * (1.0 - 0.85 * cover)) * (1.0 - smoothstep(-0.03, 0.16, lit));
    color += vec3(1.0, 0.8, 0.55) * shine * 0.45 * day;
    // More and more air toward its edge.
    let facing = clamp(dot(q, -d), 0.0, 1.0);
    let haze = pow(1.0 - facing, 2.4);
    return mix(color, AIR * (0.015 + day * 0.85), clamp(haze * 0.9 + 0.05, 0.0, 1.0));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    let s = descent.sun.xyz;
    let c = descent.earth.xyz;
    let r = descent.earth.w;
    let burn = descent.air.x;
    let low = descent.air.y;

    // Where the line meets Earth, or passes nearest to it. Its middle is 1 away.
    let b = dot(d, c);
    let gap = r * r - (1.0 - b * b);
    var color: vec3<f32>;
    if gap > 0.0 && b > 0.0 {
        color = earth_at((d * (b - sqrt(gap)) - c) / r, d);
    } else {
        color = textureSampleLevel(stars, stars_sampler, vec3(d.x, d.y, -d.z), 0.0).rgb * 1.05 * (1.0 - 0.8 * low);
        let high = select(1.0 / r - 1.0 - b * 1.6, sqrt(max(1.0 - b * b, 0.0)) / r - 1.0, b > 0.0);
        let day = smoothstep(-0.2, 0.4, dot(normalize(d * max(b, 0.0) - c), s));
        color *= 1.0 - 0.85 * exp(-high * 50.0) * day;
        // The lower it is, the further up the blue reaches.
        color += AIR * day * (0.95 * exp(-high * mix(95.0, 22.0, low)) + 0.17 * exp(-high * mix(17.0, 3.0, low)));
        let a = acos(clamp(dot(d, s), -1.0, 1.0));
        color += vec3(1.0, 0.95, 0.87) * (smoothstep(0.012, 0.0095, a) * 1.5 + 0.34 * exp(-a * 24.0) + 0.07 * exp(-a * 5.0));
    }
    if burn > 0.004 {
        // Fire runs along a tube round the way the ship flies, from what is ahead to what is behind.
        let off = max(length(d.xy), 1e-4);
        let along = -d.z / off;
        let round = atan2(d.y, d.x) / (2.0 * PI);
        let t = globals.time;
        let one = textureSampleLevel(clouds, clouds_sampler, vec2(round * 3.0, along * 0.16 + t * 0.9), 0.0).b;
        let two = textureSampleLevel(clouds, clouds_sampler, vec2(round * 2.0 + 0.4, along * 0.07 + t * 0.47), 0.0).b;
        let thread = one * two * (1.0 - smoothstep(4.0, 11.0, abs(along)));
        let ahead = acos(clamp(dot(d, normalize(vec3(0.0, -0.18, -1.0))), -1.0, 1.0));
        let glow = exp(-ahead * 1.5);
        let strong = burn * burn;
        color *= 1.0 - 0.45 * burn * (0.35 + 0.65 * glow);
        color += vec3(1.0, 0.3, 0.07) * strong * (0.07 + 0.3 * glow + 0.7 * exp(-ahead * 5.0));
        color += vec3(1.0, 0.42, 0.13) * thread * strong * (0.2 + 0.6 * glow);
    }
    return vec4(color, 1.0);
}
