// The sky on the way up from a launch site: a desert before sunrise, the clouds that it goes through, and then
// Earth, its thin air and the sun that comes up over its edge. How high it is says all of that.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Ascent {
    // Toward the sun. w is how high over the ground it is, in kilometres.
    sun: vec4<f32>,
    // How the rocket has turned round: cosine and sine. Then how thick the cloud round it is.
    turn: vec4<f32>,
}

@group(3) @binding(0) var<uniform> ascent: Ascent;
@group(3) @binding(1) var stars: texture_cube<f32>;
@group(3) @binding(2) var stars_sampler: sampler;
@group(3) @binding(3) var land: texture_2d<f32>;
@group(3) @binding(4) var land_sampler: sampler;
// Red is how thick the clouds are, green how they are lit, and blue a grain drawn out along y.
@group(3) @binding(5) var clouds: texture_2d<f32>;
@group(3) @binding(6) var clouds_sampler: sampler;

const PI = 3.14159265;
const EARTH = 6371.0;
// The launch site: 27 degrees north and 31 east, in a desert with a river, a sea and the sunrise to the east of it.
const LATITUDE = 0.471;
const LONGITUDE = 0.541;
// How high the clouds are, in kilometres.
const CLOUDS = 3.2;

fn level(at: vec2<f32>) -> vec2<f32> {
    return vec2(at.x * ascent.turn.x - at.y * ascent.turn.y, at.x * ascent.turn.y + at.y * ascent.turn.x);
}

// How much daylight reaches a place where the sun stands this high, and what color it has.
fn daylight(high: f32) -> vec3<f32> {
    let day = smoothstep(-0.1, 0.3, high);
    return mix(vec3(1.0, 0.42, 0.2), vec3(1.0, 0.95, 0.88), smoothstep(-0.02, 0.3, high)) * day;
}

// Earth from above. q is out of the ground there, and far how far off it is, in kilometres.
fn earth_at(q: vec3<f32>, d: vec3<f32>, far: f32) -> vec3<f32> {
    let h = ascent.sun.w;
    // Laid out flat round the launch site, east to the right and north up.
    let place = level(q.xz) * EARTH;
    let e = place.x / EARTH;
    let n = -place.y / EARTH;
    let at = vec2(LONGITUDE + atan2(e, q.y * cos(LATITUDE) - n * sin(LATITUDE)), asin(clamp(q.y * sin(LATITUDE) + n * cos(LATITUDE), -1.0, 1.0)));
    let uv = vec2(at.x / (2.0 * PI) + 0.5, 0.5 - at.y / PI);
    var ground = textureSampleGrad(land, land_sampler, uv, dpdx(uv), dpdy(uv)).rgb;
    ground = ground * ground * 1.3 + ground * 0.45 + vec3(0.0, 0.003, 0.012);
    // Hills and dry rivers, which that picture is too coarse for.
    let hills = place / 61.0;
    let hill = textureSampleGrad(clouds, clouds_sampler, hills, dpdx(hills), dpdy(hills)).g;
    let folds = place.yx / 9.0;
    let fold = textureSampleGrad(clouds, clouds_sampler, folds, dpdx(folds), dpdy(folds)).g;
    ground *= 1.0 + ((hill - 0.5) * 1.5 + (fold - 0.5) * 1.2) * smoothstep(700.0, 60.0, far);

    let broad_at = place / 1900.0 + vec2(0.62, 0.3) + globals.time * 0.0003;
    let broad = textureSampleGrad(clouds, clouds_sampler, broad_at, dpdx(broad_at), dpdy(broad_at));
    let near_at = place / 270.0 + vec2(0.1, 0.55);
    let near = textureSampleGrad(clouds, clouds_sampler, near_at, dpdx(near_at), dpdy(near_at));
    let fine_at = place / 31.0 + vec2(0.4, 0.2);
    let fine = textureSampleGrad(clouds, clouds_sampler, fine_at, dpdx(fine_at), dpdy(fine_at));
    // Near the launch site there is more of it, since that is what the rocket comes through.
    let home = exp(-dot(place, place) / (260.0 * 260.0));
    var cover = broad.r * 0.95 + near.r * (0.3 + 0.5 * home) + fine.r * (0.18 + 0.3 * home) - 0.12;
    cover = clamp(cover, 0.0, 1.0) * smoothstep(CLOUDS * 0.5, CLOUDS * 1.15, h);
    let bumps = 0.62 + broad.g * 0.3 + (near.g - 0.5) * 0.7 + (fine.g - 0.5) * 0.6 * smoothstep(400.0, 30.0, far) + 0.22;

    let high = dot(q, ascent.sun.xyz);
    let sun = daylight(high);
    let sea = smoothstep(-0.001, 0.004, ground.b - max(ground.r, ground.g) * 1.05);
    let shine = pow(max(dot(reflect(d, q), ascent.sun.xyz), 0.0), 60.0) * sea * (1.0 - cover);
    // Clouds catch the sun before the ground under them does.
    let early = daylight(high + 0.07);
    var color = mix(ground * sun * (1.0 - broad.r * 0.35), vec3(0.86, 0.88, 0.94) * bumps * early, cover);
    // What the twilight leaves.
    color += mix(ground, vec3(0.5), cover) * vec3(0.035, 0.055, 0.1) * bumps;
    color += vec3(1.0, 0.7, 0.4) * shine * 0.8 * sun;
    return color;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    let s = ascent.sun.xyz;
    let h = ascent.sun.w;
    // How far under level the edge of Earth is seen, and how far over that edge this is.
    let dip = acos(EARTH / (EARTH + h));
    let up = asin(clamp(d.y, -1.0, 1.0)) + dip;
    // How much air is left up here.
    let air = exp(-h / 13.0);
    let sun_up = asin(clamp(s.y, -1.0, 1.0)) + dip;
    let toward = max(dot(normalize(d.xz + vec2(1e-5)), normalize(s.xz)), 0.0) * 0.5 + max(dot(d, s), 0.0) * 0.5;
    let day = smoothstep(-0.12, 0.2, sun_up);

    // The air as it is seen along the edge of Earth. The higher up, the thinner it is drawn.
    let thick = mix(0.021, 0.34, air);
    let band = exp(-max(up, 0.0) / thick);
    let low = exp(-max(up, 0.0) / (thick * 0.27));
    let blue = mix(vec3(0.055, 0.12, 0.27), vec3(0.17, 0.42, 0.95), day);
    let glow = pow(toward, 5.0);
    let dawn = (1.0 - smoothstep(0.02, 0.42, sun_up)) * (0.16 + 0.84 * glow);
    var limb = blue * band * (0.3 + 0.7 * day) * (0.6 + 0.4 * toward);
    limb = mix(limb, vec3(1.35, 0.46, 0.13) * (0.5 + 0.5 * low), dawn * low * 0.95);
    limb += vec3(0.62, 0.2, 0.16) * dawn * band * (1.0 - low) * 0.75;

    var color: vec3<f32>;
    if up < 0.0 {
        // The line meets the ground this many kilometres on.
        let b = -d.y;
        let q = (2.0 * EARTH * h + h * h) / ((EARTH + h) * (EARTH + h));
        let root = sqrt(max(b * b - q, 0.0));
        let far = (EARTH + h) * q / max(b + root, 1e-5);
        let out = normalize(d * far + vec3(0.0, EARTH + h, 0.0));
        color = earth_at(out, d, far);
        // More and more air lies in between toward the edge.
        let through = 1.0 - exp(-far / mix(330.0, 46.0, air) * mix(1.0, 1.0, air));
        let edge = pow(clamp(1.0 - dot(out, -d), 0.0, 1.0), 2.2);
        color = mix(color, limb, clamp(max(edge * 0.92, through * 0.8), 0.0, 1.0));
    } else {
        let night = 1.0 - smoothstep(0.0, 0.9, (day * 1.1 + 0.12) * air + band * 0.8);
        color = textureSampleLevel(stars, stars_sampler, vec3(d.x, d.y, -d.z), 0.0).rgb * night;
        // Overhead.
        let zenith = mix(vec3(0.012, 0.026, 0.07), vec3(0.05, 0.15, 0.42), day);
        color += zenith * air * (1.0 - band);
        color += limb;
        // High, thin clouds that are lit from under the horizon.
        if h < 9.0 && d.y > 0.02 {
            let over = level(d.xz) / (d.y + 0.05);
            let one = textureSampleLevel(clouds, clouds_sampler, vec2(over.x * 0.02 + over.y * 0.012, over.y * 0.045 - over.x * 0.01) + vec2(0.66, 0.1) + globals.time * 0.0002, 0.0);
            let two = textureSampleLevel(clouds, clouds_sampler, vec2(over.x * 0.07 + over.y * 0.04, over.y * 0.17 - over.x * 0.03) + vec2(0.1, 0.72), 0.0);
            let wisp = clamp(one.r * 0.55 + two.r * (0.18 + 0.6 * one.r) - 0.06, 0.0, 1.0) * smoothstep(0.02, 0.2, d.y) * smoothstep(9.0, 5.0, h);
            let lit = mix(vec3(0.09, 0.11, 0.19), vec3(1.15, 0.42, 0.24), clamp(glow * 1.2 + 0.12, 0.0, 1.0) * exp(-d.y * 1.4));
            color = mix(color, mix(lit, vec3(0.9), day * 0.7) * (0.7 + 0.6 * one.g), wisp * 0.8);
        }
        // The sun, once Earth's edge is out of its way.
        let a = acos(clamp(dot(d, s), -1.0, 1.0));
        let whole = smoothstep(-0.002, 0.006, up);
        color += vec3(1.0, 0.93, 0.84) * (smoothstep(0.0125, 0.0098, a) * 5.0 * whole + 0.5 * exp(-a * 26.0) * smoothstep(-0.05, 0.03, sun_up));
    }
    let a = acos(clamp(dot(d, s), -1.0, 1.0));
    color += mix(vec3(1.0, 0.5, 0.22), vec3(1.0, 0.85, 0.7), day) * 0.16 * exp(-a * 5.0) * smoothstep(-0.13, 0.06, sun_up);
    // Inside the clouds there is nothing to be seen but them.
    let shreds = textureSampleLevel(clouds, clouds_sampler, d.xz * 0.6 + vec2(d.y, 0.3 - d.y) * 0.4 + globals.time * vec2(0.0, 0.7), 2.0).r;
    let white = mix(vec3(0.16, 0.2, 0.29), vec3(0.85, 0.5, 0.36), clamp(glow * 0.8 + d.y * 0.3, 0.0, 1.0));
    color = mix(color, white, clamp(ascent.turn.z * (0.85 + 0.3 * shreds), 0.0, 1.0));
    return vec4(color, 1.0);
}
