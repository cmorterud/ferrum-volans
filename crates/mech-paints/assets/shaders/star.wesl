// The sky of the star forge: a red star that fills a third of it, seen from much too near.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

// Toward the star. w is half its width in radians.
@group(3) @binding(0) var<uniform> star: vec4<f32>;
@group(3) @binding(1) var stars: texture_cube<f32>;
@group(3) @binding(2) var stars_sampler: sampler;
// Folds of heat, how far from a crack in the crust, and grain.
@group(3) @binding(3) var fire: texture_2d<f32>;
@group(3) @binding(4) var fire_sampler: sampler;

const TURN = 6.2831853;

fn at(p: vec2<f32>, level: f32) -> vec3<f32> {
    return textureSampleLevel(fire, fire_sampler, p, level).rgb;
}

// The face of the star at a place on its disc, where 1 is the edge.
fn face(p: vec2<f32>, a: f32) -> vec3<f32> {
    let up = sqrt(max(1.0 - a * a, 0.0));
    // Laid on a ball: what is near the edge is seen from the side.
    let q = p * (asin(min(a, 1.0)) / max(a, 0.001));
    let t = globals.time;
    // The heat drags its own pattern along, slowly.
    let drag = (at(q * 0.37 + t * 0.0006, 3.0).rb - 0.5) * 0.09;
    let wide = at(q * 0.31 + 0.6, 4.5).r;
    // Heat wells up in countless cells, with darker lanes between them.
    let cells = at(q * 4.6 + drag + vec2(0.31, t * 0.0012), 0.0);
    let small = at(q * 11.0 - drag * 1.6 + vec2(t * 0.002, 0.7), 0.0);
    let wells = smoothstep(0.0, 0.3, cells.g) * 0.13 + smoothstep(0.0, 0.3, small.g) * 0.09;
    let threads = at(q * 0.9 + drag * 2.2, 1.0).r;
    let spots = smoothstep(0.7, 0.86, at(q * 1.25 + 0.43 + drag * 0.5, 3.0).r + (small.r - 0.5) * 0.16);
    let hot = clamp(0.14 + wide * 0.5 + wells + (threads - 0.5) * 0.34 + (small.r - 0.5) * 0.16, 0.0, 1.0);
    var c = mix(vec3(0.14, 0.008, 0.001), vec3(0.6, 0.085, 0.008), smoothstep(0.15, 0.62, hot));
    c = mix(c, vec3(1.15, 0.33, 0.045), smoothstep(0.55, 1.0, hot));
    // It is darker toward its edge, which makes it round.
    return c * mix(1.0, 0.36, spots) * (0.22 + 0.78 * pow(up, 0.75));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    let s = star.xyz;
    let a = acos(clamp(dot(d, s), -1.0, 1.0)) / star.w;
    var color = textureSampleLevel(stars, stars_sampler, vec3(d.x, d.y, -d.z), 0.0).rgb * smoothstep(1.0, 2.6, a) * 0.9;
    let side = normalize(cross(s, vec3(0.0, 1.0, 0.0)));
    let top = cross(side, s);
    let way = normalize(vec2(dot(d, side), dot(d, top)) + 1e-6);
    if a < 1.0 {
        color = face(way * a, a);
    }
    // A thin bright rim, loops of fire that stand up from it, and a glow that reaches far out.
    let out = a - 1.0;
    let round = atan2(way.y, way.x) / TURN;
    let t = globals.time * 0.004;
    if out > -0.02 && out < 0.2 {
        // Only here and there does one stand high.
        let high = 0.008 + pow(at(vec2(round * 9.0 + t * 0.1, 0.2), 4.0).r, 5.0) * 0.17;
        let thread = at(vec2(round * 90.0 - out * 9.0, out * 16.0 - t * 2.0), 1.0);
        let part = max(out, 0.0) / high;
        let body = clamp(1.0 - part, 0.0, 1.0) * smoothstep(0.25 + 0.3 * part, 0.9, thread.r);
        color += vec3(0.75, 0.1, 0.008) * body * smoothstep(-0.02, 0.0, out);
    }
    let near = exp(-max(out, 0.0) * 5.0) * 0.16 + exp(-max(out, 0.0) * 1.6) * 0.05;
    color += vec3(0.95, 0.25, 0.055) * near * smoothstep(-0.02, 0.01, out);
    return vec4(color, 1.0);
}
