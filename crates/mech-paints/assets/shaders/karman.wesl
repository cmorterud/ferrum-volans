// The sky round two mechs that fall out of orbit: a planet at night with its cities, storms and polar light, the sun
// that goes down behind its edge, and then the air, which burns round them more and more. All of that fire is painted
// here, on the sky, so it is behind everything that somebody has to see.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Fall {
    // Toward the sun. w is how much of it there is.
    sun: vec4<f32>,
    // Toward the planet's middle. w is the sine of half its width.
    planet: vec4<f32>,
    // The way that the air streams past. w is how much of it burns, from 0 to 1.
    wind: vec4<f32>,
    // x is how far down it is, y how much of the fire is over, and z how long it has been falling, in seconds.
    air: vec4<f32>,
}

@group(3) @binding(0) var<uniform> fall: Fall;
@group(3) @binding(1) var stars: texture_cube<f32>;
@group(3) @binding(2) var stars_sampler: sampler;
// Red is the light of cities, green how thick the clouds are, and blue is 1 on land.
@group(3) @binding(3) var land: texture_2d<f32>;
@group(3) @binding(4) var land_sampler: sampler;
// Red is how thick clouds are, green how they are lit, and blue a grain drawn out along y.
@group(3) @binding(5) var clouds: texture_2d<f32>;
@group(3) @binding(6) var clouds_sampler: sampler;

const AIR = vec3(0.2, 0.46, 1.0);
const DAWN = vec3(1.0, 0.42, 0.14);
const PI = 3.14159265;

fn chance(n: vec2<f32>) -> vec2<f32> {
    let p = fract(n * vec2(0.1031, 0.103) + vec2(0.137, 0.331));
    let q = p + dot(p, p.yx + 33.33);
    return fract((q.xx + q.yx) * q.xy);
}

// What the air burns like, from the first of it to the last.
fn flame(heat: f32) -> vec3<f32> {
    let first = mix(vec3(0.2, 0.22, 1.0), vec3(0.9, 0.2, 0.75), smoothstep(0.16, 0.46, heat));
    let then = mix(first, vec3(1.0, 0.33, 0.08), smoothstep(0.44, 0.72, heat));
    return mix(then, vec3(1.0, 0.41, 0.09), smoothstep(0.78, 1.0, heat));
}

fn planet_at(q: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let s = fall.sun.xyz;
    let c = fall.planet.xyz;
    let low = fall.air.x;
    let side = normalize(cross(c, vec3(0.0, 0.0, 1.0)));
    let ahead = cross(side, c);
    let flat = vec2(dot(q, side), dot(q, ahead));
    // It goes by under them, faster the lower they are.
    let uv = flat * 3.6 + vec2(0.34, 0.4 + fall.air.z * 0.0012);
    let dx = dpdx(uv);
    let dy = dpdy(uv);
    let map = textureSampleGrad(land, land_sampler, uv, dx, dy).rgb;
    let near = textureSampleGrad(land, land_sampler, uv * 4.3 + 0.21, dx * 4.3, dy * 4.3).rgb;
    let sky = uv * 2.2 + 0.4;
    let cover = textureSampleGrad(clouds, clouds_sampler, sky, dx * 2.2, dy * 2.2);
    let close = textureSampleGrad(clouds, clouds_sampler, uv * 9.0, dx * 9.0, dy * 9.0);
    let lit = dot(q, s);
    let facing = clamp(dot(q, -d), 0.0, 1.0);
    let day = smoothstep(-0.03, 0.2, lit) * fall.sun.w;
    let cloud = clamp(max(map.g * 0.7, cover.r * 1.1) + (close.r - 0.35) * 0.4 * (0.25 + cover.r) + fall.air.y * 0.26, 0.0, 1.0);
    let bumps = 0.55 + 0.75 * mix(cover.g, close.g, 0.5);
    let warm = mix(vec3(1.0, 0.34, 0.12), vec3(1.0, 0.86, 0.7), smoothstep(0.0, 0.26, lit));
    let ground = mix(vec3(0.012, 0.03, 0.06), vec3(0.06, 0.06, 0.045), map.b);
    var color = mix(ground, vec3(0.7, 0.72, 0.78) * bumps, cloud) * warm * day;
    // The cities under the clouds, and moonlight on those.
    let dark = 1.0 - smoothstep(-0.1, 0.06, lit) * fall.sun.w;
    let bright = map.r * map.r;
    let city = bright * bright * (0.3 + 2.4 * near.r * near.r) + bright * 0.025;
    color += vec3(1.0, 0.58, 0.24) * city * 2.4 * (1.0 - 0.7 * fall.wind.w) * dark * (1.0 - 0.86 * cloud);
    color += mix(vec3(0.003, 0.007, 0.015), vec3(0.04, 0.058, 0.1) * bumps, cloud) * dark;
    // Lightning goes off inside of them, here and there.
    for (var storm = 0; storm < 3; storm++) {
        let beat = globals.time * 0.62 + f32(storm) * 0.37;
        let which = chance(vec2(floor(beat), f32(storm) * 7.0));
        let off = flat - (which - 0.5) * 0.17;
        let since = fract(beat);
        let flash = exp(-since * 9.0) * (0.55 + 0.45 * sin(since * 90.0));
        color += vec3(0.55, 0.66, 1.0) * flash * exp(-dot(off, off) * 9000.0) * (0.15 + cloud) * 0.9 * dark;
    }
    // More and more air toward its edge.
    let haze = pow(1.0 - facing, 3.0);
    let glow = mix(DAWN, AIR, smoothstep(-0.02, 0.22, lit));
    return mix(color, glow * day * 0.8 + vec3(0.01, 0.026, 0.058), clamp(haze * 0.9, 0.0, 1.0));
}

// How much of the day there is where this line passes the edge.
fn day_at(d: vec3<f32>, b: f32) -> f32 {
    let level = normalize(d * max(b, 0.0) - fall.planet.xyz);
    return smoothstep(-0.16, 0.12, dot(level, fall.sun.xyz)) * fall.sun.w;
}

// The air over the edge at this height, in planet radii.
fn air_at(d: vec3<f32>, high: f32, day: f32) -> vec3<f32> {
    // Red lies lowest, and blue over it.
    let low = mix(DAWN, AIR, smoothstep(0.0, 0.02, high));
    // The nearer to where the sun is, the more of it.
    let toward = 0.35 + 0.65 * pow(clamp(dot(d, fall.sun.xyz) * 0.5 + 0.5, 0.0, 1.0), 5.0);
    let lit = (low * 1.35 * exp(-high * 100.0) + AIR * 0.34 * exp(-high * 15.0)) * day * toward;
    return lit + vec3(0.05, 0.12, 0.17) * exp(-high * 46.0) * (1.0 - day);
}

// Pieces of the fortress come down all round like shooting stars, more of them the longer it goes on. Copper burns pale
// green, which is the color of nothing that anybody has to look out for.
fn pieces_at(d: vec3<f32>, c: vec3<f32>, heat: f32) -> vec3<f32> {
    var color = vec3(0.0);
    let calm = 1.0 - fall.air.y;
    // The same six for each quarter of the sky, but not at the same time or place, so that some are always in sight.
    let quarter = floor(atan2(d.x, d.z) / (0.5 * PI));
    for (var i = 0; i < 6; i++) {
        let one = f32(i);
        let beat = globals.time * (0.13 + 0.017 * one) + one * 0.37 + quarter * 0.23;
        let seed = floor(beat) + quarter * 17.0;
        let which = chance(vec2(seed + 43.0, one * 5.0 + 1.0));
        let more = chance(vec2(seed + 51.0, one * 3.0 + 2.0));
        let t = fract(beat) * 2.6;
        if t > 1.0 || more.y > 0.35 + heat || calm < 0.01 {
            continue;
        }
        // From somewhere over the edge of the planet, down and with the wind.
        let round = (quarter + 0.2 + 0.6 * which.x) * 0.5 * PI;
        let start = normalize(vec3(sin(round), 0.12 + 0.5 * which.y, cos(round)));
        let way = normalize(cross(cross(start, normalize(c + fall.wind.xyz * 0.6 + (more.x - 0.5) * 0.5)), start));
        let off = d - start;
        let along = dot(off, way);
        let aside = distance(off, way * along);
        let head = t * (0.3 + 0.3 * more.x);
        let behind = head - along;
        let tail = 0.08 + 0.26 * sin(PI * t);
        let long = clamp(behind / tail, 0.0, 1.0);
        let wide = mix(0.0042, 0.0008, long);
        let trail = smoothstep(-0.0012, 0.0004, behind) * (1.0 - long) * (1.0 - long) * (1.0 - smoothstep(wide * 0.25, wide, aside));
        let glow = exp(-length(d - start - way * head) * 150.0);
        color += (vec3(0.72, 1.0, 0.82) * trail * 2.2 + vec3(0.45, 0.9, 0.7) * glow * 1.2) * sin(PI * t);
    }
    return color * calm;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    let s = fall.sun.xyz;
    let c = fall.planet.xyz;
    let r = fall.planet.w;
    let heat = fall.wind.w;

    // Where the line meets the planet, or passes nearest to it. Its middle is 1 away.
    let b = dot(d, c);
    let gap = r * r - (1.0 - b * b);
    var color: vec3<f32>;
    if gap > 0.0 && b > 0.0 {
        let q = (d * (b - sqrt(gap)) - c) / r;
        // Right at its edge there is only air to see, the same as over it.
        color = mix(planet_at(q, d), air_at(d, 0.0, day_at(d, b)), pow(1.0 - clamp(dot(q, -d), 0.0, 1.0), 9.0));
    } else {
        color = textureSampleLevel(stars, stars_sampler, vec3(d.x, d.y, -d.z), 0.0).rgb * 1.15 * (1.0 - 0.75 * heat);
        // The air over the edge: how high the line passes, in planet radii.
        let high = select(1.0 / r - 1.0 + 1.3 * b * b, sqrt(max(1.0 - b * b, 0.0)) / r - 1.0, b > 0.0);
        let day = day_at(d, b);
        color *= 1.0 - 0.85 * exp(-high * 60.0) * day;
        color += air_at(d, high, day);
        // Curtains of polar light on the other side.
        let round = atan2(d.x, -d.z);
        let folds = textureSampleLevel(clouds, clouds_sampler, vec2(round * 2.1 + globals.time * 0.004, 0.3 + globals.time * 0.01), 2.0).b;
        let fine = textureSampleLevel(clouds, clouds_sampler, vec2(round * 9.0 - globals.time * 0.011, 0.7), 1.0).b;
        let foot = 0.012 + 0.016 * folds;
        let curtain = smoothstep(foot - 0.004, foot + 0.003, high) * exp(-max(high - foot, 0.0) * mix(26.0, 60.0, fine));
        let there = smoothstep(0.35, 0.75, folds) * smoothstep(0.1, 0.9, -dot(normalize(vec3(d.x, 0.0, d.z) + 1e-4), normalize(vec3(s.x, 0.0, s.z))));
        let green = mix(vec3(0.1, 0.9, 0.5), vec3(0.4, 0.16, 0.8), smoothstep(0.0, 0.05, high - foot));
        color += green * curtain * there * (0.25 + 0.75 * fine) * 0.5 * (1.0 - heat) * (1.0 - 0.8 * day);
        let a = acos(clamp(dot(d, s), -1.0, 1.0));
        let up = smoothstep(-0.004, 0.006, high);
        color += vec3(1.0, 0.84, 0.64) * fall.sun.w * (smoothstep(0.013, 0.01, a) * 1.8 * up + 0.3 * exp(-a * 26.0) + 0.09 * exp(-a * 4.6));
    }
    if heat > 0.004 {
        // Fire runs along a tube round the way they fall, from what is ahead and below to what is behind and above.
        let w = fall.wind.xyz;
        let side = normalize(cross(w, vec3(0.0, 1.0, 0.0)));
        let over = cross(side, w);
        let across = vec2(dot(d, side), dot(d, over));
        let off = max(length(across), 1e-4);
        let along = dot(d, w) / off;
        let round = atan2(across.y, across.x) / (2.0 * PI);
        let t = globals.time;
        let one = textureSampleLevel(clouds, clouds_sampler, vec2(round * 3.0, along * 0.17 - t * 1.05), 0.0).b;
        let two = textureSampleLevel(clouds, clouds_sampler, vec2(round * 2.0 + 0.4, along * 0.075 - t * 0.5), 0.0).b;
        let broad = textureSampleLevel(clouds, clouds_sampler, vec2(round + 0.7, along * 0.05 - t * 0.31), 3.5).b;
        let ends = 1.0 - smoothstep(3.0, 9.0, abs(along));
        // The more it burns, the more of the sky it has: threads at first, and then sheets.
        let sheet = smoothstep(0.92 - 0.62 * heat, 1.25 - 0.5 * heat, broad + (one - 0.5) * 0.5) * ends;
        let thread = one * two * ends;
        let ahead = acos(clamp(-dot(d, w), -1.0, 1.0));
        let glow = exp(-ahead * 1.6);
        let strong = heat * heat;
        // It hides what is behind it, and the light of the fire is never as bright as that of a blade.
        color *= 1.0 - 0.75 * heat * (0.25 + 0.55 * sheet + 0.35 * glow);
        let hot = flame(min(heat + 0.22 * glow, 1.0));
        let cool = flame(max(heat - 0.24, 0.0));
        color += cool * (thread * (0.35 * heat + 0.45 * strong) + 0.05 * heat);
        color += hot * strong * (0.34 * sheet + 0.34 * glow + 0.5 * exp(-ahead * 5.0));
        color += flame(min(heat + 0.3, 1.0)) * thread * sheet * strong * 0.75;
    }
    return vec4(color + pieces_at(d, c, heat), 1.0);
}
