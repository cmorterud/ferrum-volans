// The sky over the frozen sea: a black hole, the disk of gas round it, the star that the gas comes
// from, and the stars behind, all bent. black_hole.rs says how light goes, and
// art/blender/frozen_sea.py does the same sums as this for what the ice mirrors.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Hole {
    toward: vec4<f32>,
    first: vec4<f32>,
    second: vec4<f32>,
    out: vec4<f32>,
    star: vec4<f32>,
}

@group(3) @binding(0) var<uniform> hole: Hole;
@group(3) @binding(1) var bent: texture_2d<f32>;
@group(3) @binding(2) var bent_sampler: sampler;
@group(3) @binding(3) var gas: texture_2d<f32>;
@group(3) @binding(4) var gas_sampler: sampler;
@group(3) @binding(5) var stars: texture_cube<f32>;
@group(3) @binding(6) var stars_sampler: sampler;

const PI = 3.14159265;
// The disk's edges, in radii of the hole, and the way it turns.
const INNER = 2.7;
const OUTER = 11.5;
const WIDE = 1.449;
const SPIN = -1.0;
// Seconds after which the gas starts from a picture that is not wound up yet.
const WINDS = 70.0;

// The gas at a place on the disk, seen `t` seconds after it was last unwound: drawn out (x) and in
// clouds (y). `dx` and `dy` are how much further round and out the next pixels are.
fn swirl(az: f32, out: f32, t: f32, speed: f32, dx: vec2<f32>, dy: vec2<f32>) -> vec2<f32> {
    let turned = SPIN * speed * t * 1.15;
    // It winds up, because what is further in goes round faster.
    let wound = 1.5 * WIDE * turned / (2.0 * PI);
    let u = (az - turned) / (2.0 * PI);
    let gx = vec2(dx.x / (2.0 * PI) + dx.y * (wound + 0.293), dx.y);
    let gy = vec2(dy.x / (2.0 * PI) + dy.y * (wound + 0.293), dy.y);
    let v = clamp(out, 0.0, 1.0) * 0.98 + 0.01;
    let streak = textureSampleGrad(gas, gas_sampler, vec2(u + out * 0.293, v), gx, gy).r;
    let cloud = textureSampleGrad(gas, gas_sampler, vec2(2.0 * u + out * 0.195, v * 0.9), gx * 2.0, gy).g;
    return vec2(streak, cloud);
}

// The low glow of ice dust along the horizon. ice_sea.wesl fades into the same.
fn dust(d: vec3<f32>) -> vec3<f32> {
    let warm = pow(max(dot(normalize(vec3(d.x, 0.0, d.z)), normalize(vec3(hole.toward.x, 0.0, hole.toward.z))), 0.0), 7.0);
    return vec3(0.012, 0.021, 0.033) + vec3(0.085, 0.036, 0.018) * warm;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    let toward = clamp(dot(d, hole.toward.xyz), -1.0, 1.0);
    let a = acos(toward);
    let away = d - hole.toward.xyz * toward;
    let p = away / max(length(away), 1e-5);
    let eye = -hole.toward.xyz;
    let far = hole.first.w;
    let edge = hole.toward.w;
    let n = hole.out.xyz;
    let px = max(length(fwidth(d)), 1e-5);

    let across = 0.5 + 0.5 * sign(a - edge) * sqrt(abs(a - edge) / hole.second.w);
    // How far the light would pass the hole if it went straight, and which way round.
    let passes = far * sin(a) / sqrt(1.0 - 1.0 / far);
    let round = passes * dot(cross(eye, p), n);

    var color = vec3(0.0);
    var clear = 1.0;
    var angle = atan2(-dot(n, eye), dot(n, p));
    angle = select(angle, angle + PI, angle < 0.0);
    // It meets the plane of the disk on this side, and again after going round behind.
    for (var k = 0; k < 2; k++) {
        let u = textureSampleLevel(bent, bent_sampler, vec2(across, angle / hole.out.w), 0.0).r;
        let r = 1.0 / max(u, 0.001);
        let at = cos(angle) * eye + sin(angle) * p;
        let dir = vec2(dot(at, hole.first.xyz), dot(at, hole.second.xyz));
        let az = atan2(dir.y, dir.x);
        let out = log(max(r, 1.0) / INNER) / WIDE;
        // From one pixel to the next, without the jump where the way round starts over.
        let side = vec2(-dir.y, dir.x);
        let dx = vec2(dot(dpdx(dir), side), clamp(dpdx(out), -0.5, 0.5));
        let dy = vec2(dot(dpdy(dir), side), clamp(dpdy(out), -0.5, 0.5));
        angle += PI;
        let there = u > 0.012 && across < 0.996;

        if there && out > -0.02 && out < 1.0 {
            let speed = sqrt(0.5 / (r * r * r));
            // What comes toward us is brighter and whiter than what goes away.
            let shift = sqrt(max(1.0 - 1.5 / r, 0.01)) / (1.0 + SPIN * speed * round);
            // Two pictures of the gas take turns, so that neither is ever seen all wound up.
            let phase = fract(globals.time / WINDS);
            let other = fract(phase + 0.5);
            let one = swirl(az, out, (phase - 0.5) * WINDS, speed, dx, dy);
            let two = swirl(az + 2.0, out, (other - 0.5) * WINDS, speed, dx, dy);
            let share = abs(phase * 2.0 - 1.0);
            // Mixing two pictures takes out contrast. This puts it back.
            let sharp = 1.0 / sqrt(share * share + (1.0 - share) * (1.0 - share));
            let g = (mix(one, two, share) - 0.5) * sharp + 0.5;

            var dense = smoothstep(0.0, 0.06, out) * smoothstep(1.0, 0.45, out) * (0.25 + 0.75 * smoothstep(0.32, 0.62, g.x));
            dense *= 1.0 - 0.9 * smoothstep(0.65, 0.3, g.y) * smoothstep(0.25, 0.8, out);
            let heat = pow(INNER / r, 1.15) * shift;
            let h = heat * (0.75 + 0.5 * g.x);
            var light = vec3(smoothstep(0.05, 0.45, h), smoothstep(0.12, 0.85, h) * 0.78, smoothstep(0.3, 1.25, h) * 0.72);
            light *= 5.0 * pow(heat, 1.6) * shift * shift;
            light += vec3(0.10, 0.035, 0.12) * smoothstep(0.35, 0.9, out) * (0.4 + 1.2 * g.y);
            color += clear * dense * light;
            clear *= 1.0 - min(dense * 1.25, 0.97);
        }

        // Gas from the star falls round behind the hole and into the rim of the disk.
        var f = 3.490659 - az + 0.6;
        f = (f - floor(f / (2.0 * PI)) * 2.0 * PI - 0.6) / 3.0;
        if there && f > -0.03 && f < 1.0 {
            let rest = clamp(1.0 - f, 0.0, 1.0);
            let wide = 0.5 + 1.3 * pow(rest, 9.0) + 0.55 * max(f, 0.0);
            let middle = OUTER * 0.7 + (26.0 - OUTER * 0.7) * pow(rest, 1.9);
            let off = (r - middle) / wide;
            let runs = f * 1.5 + globals.time * 0.006;
            let cloud = textureSampleLevel(gas, gas_sampler, vec2(runs, off * 0.1 + 0.5), 2.0).g;
            let thread = textureSampleLevel(gas, gas_sampler, vec2(runs * 0.6, clamp(off * 0.09 + 0.5 + 0.16 * (cloud - 0.5), 0.02, 0.98)), 1.0).r;
            let bends = off + 2.2 * (cloud - 0.5);
            let m = exp(-bends * bends) * smoothstep(-0.03, 0.02, f) * smoothstep(1.0, 0.6, f) * (0.2 + 1.2 * smoothstep(0.3, 0.7, thread));
            let cool = max(f, 0.0);
            // Never thinner than a pixel, so it doesn't break up into dots.
            color += clear * m * vec3(0.32 + 0.75 * cool, 0.55 - 0.1 * cool, 1.05 - 0.75 * cool) * 0.95;
        }
    }

    // Light that went round the hole more than once shows as a thread along the edge of its shadow.
    let thread = max(0.0016, px * 0.7);
    let ring = (a - edge * 1.004) / thread;
    color += clear * vec3(1.5, 0.95, 0.5) * exp(-ring * ring) * 0.0016 / thread;

    if a > edge {
        // The stars, moved out from the hole.
        let less = a - 2.0 / max(passes, 2.6) * (1.0 + 1.2 / max(passes - 2.2, 0.3));
        let source = cos(less) * hole.toward.xyz + sin(less) * p;
        let sky = textureSampleLevel(stars, stars_sampler, vec3(source.x, source.y, -source.z), 0.0).rgb;
        color += clear * sky * vec3(0.95, 1.0, 1.15) * 1.7 * smoothstep(edge, edge * 1.12, a);
    }

    let off = acos(clamp(dot(d, hole.star.xyz), -1.0, 1.0));
    let size = hole.star.w;
    let limb = sqrt(max(1.0 - (off / size) * (off / size), 0.0));
    // Its face boils, too bright to see much of it.
    let face = textureSampleLevel(gas, gas_sampler, (d.xy + d.zy) * 5.0 + vec2(globals.time * 0.002, 0.0), 1.0).g;
    color += mix(vec3(0.7, 1.6, 4.6), vec3(3.4, 4.6, 6.6), limb) * smoothstep(size + px, size - px, off) * (0.35 + 1.3 * face * face);
    color += vec3(0.35, 0.55, 1.0) * (0.9 * exp(-off / size * 1.1) + 0.22 * exp(-off * 9.0));

    color += dust(d) * exp(-max(d.y, 0.0) * 13.0);
    return vec4(color, 1.0);
}
