// The sky round a ship at full speed: cold light ahead, the glow of the engines astern, stars too
// far off to move, and thin clouds that stream from one to the other.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

// Toward the sun. w is how fast the ship goes. It flies toward -z.
@group(3) @binding(0) var<uniform> sun: vec4<f32>;
@group(3) @binding(1) var stars: texture_cube<f32>;
@group(3) @binding(2) var stars_sampler: sampler;
@group(3) @binding(3) var clouds: texture_2d<f32>;
@group(3) @binding(4) var clouds_sampler: sampler;

const PI = 3.14159265;

// Clouds on a tube round the way the ship flies, `wide` metres across.
fn veil(round: f32, along: f32, wide: f32, turns: f32, shift: f32) -> f32 {
    let z = along * wide + globals.time * sun.w;
    // Drawn out along the way: a repeat is far longer than it is wide.
    let at = vec2(round * turns + shift, z / (wide * 9.0));
    return textureSampleLevel(clouds, clouds_sampler, at, 1.0).r;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    let off = max(length(d.xy), 1e-4);
    // How far ahead of the camera the view meets a tube round it, in its own widths.
    let along = -d.z / off;
    let ahead = acos(clamp(-d.z, -1.0, 1.0));
    let astern = PI - ahead;
    let round = atan2(d.y, d.x) / (2.0 * PI);

    var color = vec3(0.004, 0.008, 0.021);
    // What is ahead crowds together and turns blue, and what is astern spreads out and turns red.
    color += vec3(0.045, 0.11, 0.25) * exp(-ahead * 2.9) + vec3(0.35, 0.72, 1.0) * exp(-ahead * 11.0) * 0.9;
    color += vec3(0.12, 0.036, 0.014) * exp(-astern * 2.6) + vec3(1.0, 0.45, 0.16) * exp(-astern * 9.0) * 0.55;

    let still = textureSampleLevel(stars, stars_sampler, vec3(d.x, d.y, -d.z), 0.0).rgb;
    color += still * mix(vec3(0.55, 0.36, 0.28), vec3(0.6, 0.8, 1.05), smoothstep(-0.7, 0.7, -d.z)) * 0.7;

    // Two veils at different distances slide over each other. They end short of both ends of the
    // tube, where they would be drawn too fine.
    let near = veil(round, along, 9000.0, 3.0, 0.0);
    let far = veil(round, along, 26000.0, 2.0, 0.37);
    let wisp = pow(near, 2.5) * 0.55 + pow(far, 2.0) * 0.6;
    let tint = mix(vec3(0.16, 0.07, 0.075), vec3(0.05, 0.12, 0.23), smoothstep(-0.8, 0.5, -d.z));
    color += tint * wisp * smoothstep(9.0, 2.5, abs(along));

    let a = acos(clamp(dot(d, sun.xyz), -1.0, 1.0));
    color += vec3(1.0, 0.94, 0.84) * (smoothstep(0.012, 0.009, a) * 8.0 + 0.35 * exp(-a * 24.0) + 0.05 * exp(-a * 6.0));
    return vec4(color, 1.0);
}
