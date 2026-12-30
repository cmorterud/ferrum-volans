// The skin of a blast as large as a ship: clouds of fire that swell, cool from white to black, and are torn
// open by the wind. It is solid, so there is only ever one layer of it to draw, and what it has swallowed costs
// nothing.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Fireball {
    // Toward the sun. w is how much further out its highest bumps are than its deepest creases.
    sun: vec4<f32>,
}

@group(3) @binding(0) var<uniform> ball: Fireball;
// Red is cloud, green and blue how it slopes, and alpha a softer one.
@group(3) @binding(1) var clouds: texture_2d<f32>;
@group(3) @binding(2) var clouds_sampler: sampler;

// The cloud on all three sides of a place, by the way that is out there.
fn cloud(p: vec3<f32>, w: vec3<f32>) -> vec2<f32> {
    let x = textureSample(clouds, clouds_sampler, p.zy).ra;
    let y = textureSample(clouds, clouds_sampler, p.xz).ra;
    let z = textureSample(clouds, clouds_sampler, p.xy).ra;
    return x * w.x + y * w.y + z * w.z;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) outside: bool) -> @location(0) vec4<f32> {
    // From 0 to 1: how hot it is, and how much of it the wind has torn away. The last bits make it differ from others.
    let tag = mesh_functions::get_tag(in.instance_index);
    let heat = f32(tag & 1023u) / 1023.0;
    let torn = f32((tag >> 10u) & 1023u) / 1023.0;
    let other = vec3(f32(tag >> 20u) * 0.137);

    let to_world = mesh_functions::get_world_from_local(in.instance_index);
    let turn = mat3x3(to_world[0].xyz, to_world[1].xyz, to_world[2].xyz);
    let size = length(turn[0]);
    // On a ball of 1, and how far out on its bumps.
    let own = transpose(turn) * (in.world_position.xyz - to_world[3].xyz) / (size * size);
    let out = normalize(own);
    let high = clamp((length(own) - 1.0) / ball.sun.w, 0.0, 1.0);

    var w = pow(abs(out), vec3(5.0));
    w /= w.x + w.y + w.z;
    let t = globals.time;
    let broad = cloud(out * 0.62 + other + vec3(0.011, -0.017, 0.009) * t, w);
    // The broad one bends the fine one, so that it curls.
    let fine = cloud(out * 2.3 + other * 1.7 + (broad.y - 0.5) * 0.5 - vec3(0.02, 0.03, -0.024) * t, w);
    let grain = cloud(out * 8.5 + other + (fine.x - 0.5) * 0.35, w).x;
    let rough = (broad.x - 0.5) * 0.9 + (fine.x - 0.5) * 0.85 + (grain - 0.5) * 0.42;

    // Holes open where it is thin, and their edges still burn.
    let thick = clamp(0.5 + rough * 1.15, 0.0, 1.0);
    let to_eye = normalize(view.world_position - in.world_position.xyz);
    let n = normalize(in.world_normal) * select(-1.0, 1.0, outside);
    let facing = clamp(dot(n, to_eye), 0.0, 1.0);
    // It is ragged at its rim.
    let left = thick + 0.02 - torn * 1.04 - (1.0 - smoothstep(0.0, 0.3, facing)) * (0.75 - thick) * 0.9;
    if left < 0.0 {
        discard;
    }

    // Deep in its creases it is hottest, and its bumps cool first.
    let warm = heat * 1.3 - high * 0.62 + rough * 1.05 + 0.1;
    let fire = clamp(warm, 0.0, 1.3);
    let glow = vec3(7.5 * pow(fire, 1.7), 4.6 * pow(fire, 3.1), 2.6 * pow(fire, 5.2));

    // Smoke, in the sun and in the light of what still burns below it.
    let lit = clamp(dot(n, ball.sun.xyz) * 0.55 + 0.45, 0.0, 1.0);
    let soot = 0.05 + 0.13 * clamp(0.45 + rough * 1.3, 0.0, 1.0);
    let smoke = soot * (vec3(1.7, 1.5, 1.25) * lit + vec3(0.2, 0.22, 0.26) + vec3(1.9, 0.62, 0.17) * heat * 2.0 * (1.0 - high * 0.6));
    let edge = 1.0 - smoothstep(0.0, 0.09, left);
    let color = smoke * (1.0 - smoothstep(0.25, 0.8, fire)) + glow + vec3(2.6, 0.75, 0.13) * edge * heat * min(torn * 6.0, 1.0);
    return vec4(color, 1.0);
}
