// The sky on the way down from orbit in the last of the night: the edge of Earth with the sun behind it, the lights
// of cities and of a war under the clouds, the clouds themselves, and what is seen of them from below. How high it is
// says all of that.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Plunge {
    // Toward the sun. w is how high over the ground it is, in kilometres.
    sun: vec4<f32>,
    // How thick the cloud round it is, how much of the day has come, and how much the ground under it burns.
    air: vec4<f32>,
    // Where shells go off in the clouds, in kilometres from the base, and how bright. y is how wide that is seen.
    flashes: array<vec4<f32>, 4>,
}

@group(3) @binding(0) var<uniform> plunge: Plunge;
@group(3) @binding(1) var stars: texture_cube<f32>;
@group(3) @binding(2) var stars_sampler: sampler;
@group(3) @binding(3) var land: texture_2d<f32>;
@group(3) @binding(4) var land_sampler: sampler;
// Red is how thick the clouds are, green how they are lit, and blue a grain drawn out along y.
@group(3) @binding(5) var clouds: texture_2d<f32>;
@group(3) @binding(6) var clouds_sampler: sampler;

const PI = 3.14159265;
const EARTH = 6371.0;
// A plain in the north, in winter.
const LATITUDE = 0.87;
const LONGITUDE = 1.08;
// How high the clouds are, in kilometres.
const CLOUDS = 3.2;

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2(0.1031, 0.1030) + 0.07);
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x * 7.13);
}

fn cloud_at(uv: vec2<f32>) -> vec4<f32> {
    return textureSampleGrad(clouds, clouds_sampler, uv, dpdx(uv), dpdy(uv));
}

// Small lights that lie along roads, on a grid of cells this wide. What one of them covers is spread over `blur` cells.
fn lamps(place: vec2<f32>, wide: f32, blur: f32) -> f32 {
    let at = place / wide;
    let cell = floor(at);
    let one = hash(cell);
    let off = fract(at) - 0.5 - (vec2(hash(cell + 7.1), hash(cell + 3.7)) - 0.5) * 0.6;
    let size = max(0.09, blur);
    return smoothstep(size, size * 0.3, length(off)) * step(0.45, one) * (0.4 + one) * (0.0081 / (size * size));
}

fn earth_at(q: vec3<f32>, d: vec3<f32>, far: f32) -> vec3<f32> {
    let h = plunge.sun.w;
    // Laid out flat round the base, east to the right and north up.
    let place = q.xz * EARTH;
    let e = q.x;
    let n = -q.z;
    let at = vec2(LONGITUDE + atan2(e, q.y * cos(LATITUDE) - n * sin(LATITUDE)), asin(clamp(q.y * sin(LATITUDE) + n * cos(LATITUDE), -1.0, 1.0)));
    let uv = vec2(at.x / (2.0 * PI) + 0.5, 0.5 - at.y / PI);
    let earth = textureSampleGrad(land, land_sampler, uv, dpdx(uv), dpdy(uv)).rgb;
    let sea = smoothstep(-0.001, 0.004, earth.b - max(earth.r, earth.g) * 1.05);
    // Snow over all of it, thin where there are woods.
    let hills = cloud_at(place / 61.0);
    let folds = cloud_at(place.yx / 9.0);
    var ground = mix(vec3(0.34, 0.39, 0.48), vec3(0.05, 0.07, 0.08), clamp(hills.r * 1.1 + folds.r * 0.5 - 0.35, 0.0, 1.0) * 0.8);
    ground = mix(ground * (0.7 + 0.6 * folds.g), vec3(0.01, 0.018, 0.03), sea);

    // More and more of them the nearer it is.
    let near = smoothstep(60.0, 4.0, far);
    let broad = cloud_at(place / 1500.0 + vec2(0.22, 0.61) + globals.time * 0.0002);
    let middle = cloud_at(place / 210.0 + vec2(0.1, 0.55));
    let fine = cloud_at(place / 26.0 + vec2(0.4, 0.2));
    let shreds = cloud_at(place / 5.3 + vec2(0.7, 0.3));
    let home = exp(-dot(place, place) / (150.0 * 150.0));
    var cover = broad.r * 0.75 + middle.r * (0.35 + 0.75 * home) + fine.r * (0.16 + 0.5 * home) + shreds.r * 0.3 * near - 0.1;
    cover = clamp(cover, 0.0, 1.0) * smoothstep(CLOUDS * 0.7, CLOUDS * 1.2, h);
    let bumps = 0.2 + broad.g * 0.35 + (middle.g - 0.5) * 0.8 + (fine.g - 0.5) * 0.9 * smoothstep(400.0, 30.0, far) + (shreds.g - 0.5) * 0.9 * near + 0.35;

    // Clouds catch what light there is over the edge before the ground does.
    let high = dot(q, plunge.sun.xyz);
    let day = smoothstep(-0.06, 0.22, high);
    let early = smoothstep(-0.16, 0.12, high);
    let red = mix(vec3(1.0, 0.36, 0.16), vec3(1.0, 0.93, 0.85), smoothstep(0.0, 0.25, high));
    var color = ground * (red * day + vec3(0.04, 0.062, 0.12));
    // Cities, and the towns between them.
    let blur = clamp(far / 900.0, 0.0, 0.5);
    let town = smoothstep(0.5, 0.8, middle.g * 0.7 + broad.b * 0.35 + 0.35 * home) * (1.0 - sea) * (1.0 - day);
    let lit = lamps(place, 1.9, blur * 0.8) + 0.8 * lamps(place.yx + 31.7, 4.7, blur * 0.4);
    color += vec3(1.0, 0.56, 0.2) * lit * town * 1.5;
    let white = vec3(0.62, 0.68, 0.8) * max(bumps, 0.05);
    color = mix(color, white * (red * early * 0.95 + vec3(0.07, 0.1, 0.19)) + vec3(1.0, 0.5, 0.18) * town * 0.05, cover);
    // Shells that go off in there light them from inside.
    for (var i = 0; i < 4; i++) {
        let flash = plunge.flashes[i];
        let off = length(place - flash.xz) / flash.y;
        color += vec3(1.0, 0.55, 0.24) * flash.w * exp(-off * off * 2.0) * (0.25 + 0.75 * cover) * (0.35 + max(bumps, 0.0));
    }
    return color;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    let s = plunge.sun.xyz;
    let h = plunge.sun.w;
    let dip = acos(EARTH / (EARTH + h));
    let up = asin(clamp(d.y, -1.0, 1.0)) + dip;
    let air = exp(-h / 11.0);
    let sun_up = asin(clamp(s.y, -1.0, 1.0)) + dip;
    let toward = max(dot(normalize(d.xz + vec2(1e-5)), normalize(s.xz)), 0.0) * 0.6 + max(dot(d, s), 0.0) * 0.4;
    let day = smoothstep(-0.11, 0.2, sun_up);

    // The air as it is seen along the edge of Earth. The higher up, the thinner it is drawn.
    let thick = mix(0.024, 0.3, air);
    let band = exp(-max(up, 0.0) / thick);
    let low = exp(-max(up, 0.0) / (thick * 0.3));
    let glow = pow(toward, 4.0);
    let dawn = 0.1 + 0.9 * glow;
    var limb = mix(vec3(0.05, 0.1, 0.24), vec3(0.16, 0.42, 1.0), max(day, 0.5 * (1.0 - air) * glow)) * band * (0.35 + 0.75 * toward);
    limb += vec3(1.5, 0.46, 0.12) * dawn * low * (0.55 + 0.9 * plunge.air.y);
    limb += vec3(0.55, 0.17, 0.2) * dawn * band * (1.0 - low) * 0.8;

    var color: vec3<f32>;
    if up < 0.0 {
        // Down to the top of the clouds from over them, or else to the ground.
        let over = select(h, h - CLOUDS + 0.12, h > CLOUDS);
        let b = -d.y;
        let q = (2.0 * EARTH * over + over * over) / ((EARTH + over) * (EARTH + over));
        let root = sqrt(max(b * b - q, 0.0));
        let far = (EARTH + over) * q / max(b + root, 1e-5);
        let out = normalize(d * far + vec3(0.0, EARTH + over, 0.0));
        color = earth_at(out, d, far);
        let through = 1.0 - exp(-far / mix(420.0, 40.0, air));
        let edge = pow(clamp(1.0 - dot(out, -d), 0.0, 1.0), 2.4);
        color = mix(color, limb, clamp(max(edge * 0.9, through * 0.8), 0.0, 1.0));
    } else {
        let night = 1.0 - smoothstep(0.0, 0.9, (day * 0.7 + 0.1) * air + band * 0.8);
        color = textureSampleLevel(stars, stars_sampler, vec3(d.x, d.y, -d.z), 0.0).rgb * night;
        color += mix(vec3(0.012, 0.024, 0.07), vec3(0.06, 0.13, 0.32), plunge.air.y) * air * (1.0 - band);
        color += limb;
        // The clouds from below: a ceiling with a gap along the edge where the day comes in.
        if h < CLOUDS && d.y > 0.0 {
            let far = (CLOUDS - h) / (d.y + 0.012);
            let at = d.xz * far;
            let one = cloud_at(at / 21.0 + vec2(0.4, 0.2));
            let two = cloud_at(at / 6.1 + vec2(0.1, 0.72) + globals.time * 0.0006);
            let three = cloud_at(at / 1.7 + vec2(0.3, 0.1));
            let thick_there = clamp(0.35 + one.r * 0.9 + two.r * 0.5 + three.r * 0.15, 0.0, 1.0);
            let shape = 0.5 + (one.g - 0.5) * 0.9 + (two.g - 0.5) * 0.8 + (three.g - 0.5) * 0.35;
            // Lit from under them: by the day far off, and by what burns down here.
            let under = exp(-d.y * 3.2);
            var ceiling = vec3(0.034, 0.048, 0.09) * (0.55 + 0.9 * shape);
            ceiling += vec3(1.0, 0.3, 0.13) * (0.1 + 0.9 * glow) * under * (0.14 + 0.7 * shape * shape) * (0.6 + 1.2 * plunge.air.y);
            ceiling += vec3(1.0, 0.45, 0.16) * exp(-dot(at, at) / 9.0) * (0.03 + 0.24 * plunge.air.z) * shape;
            for (var i = 0; i < 4; i++) {
                let flash = plunge.flashes[i];
                let off = length(at - flash.xz) / flash.y;
                ceiling += vec3(1.0, 0.6, 0.3) * flash.w * exp(-off * off * 2.0) * (0.2 + shape);
            }
            color = mix(color, ceiling, thick_there * smoothstep(0.012, 0.13, d.y));
        }
        // The sun, for as long as Earth's edge isn't in its way.
        let a = acos(clamp(dot(d, s), -1.0, 1.0));
        let clear = 1.0 - smoothstep(0.3, 0.9, air);
        color += vec3(1.0, 0.92, 0.82) * clear * (smoothstep(0.0125, 0.0098, a) * 6.0 * smoothstep(-0.002, 0.006, up) + 0.55 * exp(-a * 24.0) * smoothstep(-0.05, 0.03, sun_up));
    }
    // Inside the clouds there is nothing to be seen but them.
    let shreds = textureSampleLevel(clouds, clouds_sampler, d.xz * 0.6 + vec2(d.y, 0.3 - d.y) * 0.4 - globals.time * vec2(0.0, 1.1), 2.0).r;
    var gray = mix(vec3(0.06, 0.082, 0.14), vec3(0.42, 0.25, 0.2), clamp(glow * 0.5 + d.y * 0.2, 0.0, 1.0));
    for (var i = 0; i < 4; i++) {
        gray += vec3(1.0, 0.55, 0.25) * plunge.flashes[i].w * 0.22;
    }
    color = mix(color, gray * (0.75 + 0.6 * shreds), clamp(plunge.air.x * (0.8 + 0.35 * shreds), 0.0, 1.0));
    return vec4(color, 1.0);
}
