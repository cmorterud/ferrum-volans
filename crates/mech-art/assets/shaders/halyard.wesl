// The sky over the space station: the night side of a planet with the lights of its cities, the line of dawn along its
// edge, and the sun low over that. Once a piece of the station is adrift all of it turns, as that piece does.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Night {
    // Toward the sun.
    sun: vec4<f32>,
    // Toward the planet's middle. w is the sine of half its width.
    planet: vec4<f32>,
    // The turn that all of it has made, as a quaternion.
    turned: vec4<f32>,
}

@group(3) @binding(0) var<uniform> night: Night;
@group(3) @binding(1) var stars: texture_cube<f32>;
@group(3) @binding(2) var stars_sampler: sampler;
// Red is the light of cities, green how thick the clouds are, and blue is 1 on land.
@group(3) @binding(3) var land: texture_2d<f32>;
@group(3) @binding(4) var land_sampler: sampler;

const AIR = vec3(0.2, 0.46, 1.0);
const DAWN = vec3(1.0, 0.42, 0.14);

fn turn(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let seen = normalize(in.world_position.xyz - view.world_position);
    // As it was before it turned.
    let d = turn(vec4(-night.turned.xyz, night.turned.w), seen);
    let s = night.sun.xyz;
    let c = night.planet.xyz;
    let r = night.planet.w;

    // Where the line meets the planet, or passes nearest to it. Its middle is 1 away.
    let b = dot(d, c);
    let gap = r * r - (1.0 - b * b);
    let hit = gap > 0.0 && b > 0.0;
    let q = (d * (b - sqrt(max(gap, 0.0))) - c) / r;
    let side = normalize(cross(c, vec3(0.0, 0.0, 1.0)));
    let ahead = cross(side, c);
    let uv = vec2(dot(q, side), dot(q, ahead)) * 1.15 + vec2(0.3, 0.46 + globals.time * 0.0003);
    let dx = dpdx(uv);
    let dy = dpdy(uv);
    if hit {
        let map = textureSampleGrad(land, land_sampler, uv, dx, dy).rgb;
        let near = textureSampleGrad(land, land_sampler, uv * 3.7 + 0.21, dx * 3.7, dy * 3.7).rgb;
        let lit = dot(q, s);
        let facing = clamp(dot(q, -d), 0.0, 1.0);
        let day = smoothstep(-0.05, 0.3, lit);
        let cloud = clamp(map.g * 0.95 + (near.g - 0.4) * 0.35 * map.g, 0.0, 1.0);
        // By day: seas, land and clouds, all in the red light of a low sun.
        let warm = mix(vec3(1.0, 0.36, 0.12), vec3(1.0, 0.9, 0.78), smoothstep(0.0, 0.34, lit));
        let ground = mix(vec3(0.012, 0.03, 0.06), vec3(0.075, 0.075, 0.05), map.b);
        let shine = pow(max(dot(reflect(d, q), s), 0.0), 40.0) * (1.0 - map.b) * (1.0 - cloud);
        var color = (mix(ground, vec3(0.62, 0.66, 0.72), cloud) * warm + vec3(1.0, 0.62, 0.3) * shine * 0.8) * day;
        // By night: moonlight on the clouds, and the cities under them.
        let dark = 1.0 - smoothstep(-0.16, 0.06, lit);
        let bright = map.r * map.r;
        let city = bright * bright * (0.35 + 1.9 * near.r) + bright * 0.02;
        color += vec3(1.0, 0.6, 0.26) * city * 2.1 * dark * (1.0 - 0.8 * cloud);
        color += mix(vec3(0.0016, 0.003, 0.0065), vec3(0.012, 0.017, 0.028), cloud) * dark;
        // More and more air toward its edge.
        let haze = pow(1.0 - facing, 3.2);
        let glow = mix(DAWN, AIR, smoothstep(-0.02, 0.3, lit));
        color = mix(color, glow * day * 0.85 + vec3(0.004, 0.009, 0.02), clamp(haze * 0.94, 0.0, 1.0));
        return vec4(color, 1.0);
    }
    var color = textureSampleLevel(stars, stars_sampler, vec3(d.x, d.y, -d.z), 0.0).rgb * 1.1;
    // The air over the edge: how high the line passes, in planet radii.
    let high = select(1.0 / r - 1.0 - b * 1.6, sqrt(max(1.0 - b * b, 0.0)) / r - 1.0, b > 0.0);
    let edge = dot(normalize(d * max(b, 0.0) - c), s);
    let day = smoothstep(-0.2, 0.3, edge);
    color *= 1.0 - 0.85 * exp(-high * 60.0) * day;
    // Red lies lowest, and blue over it.
    let low = mix(DAWN, AIR, smoothstep(0.0, 0.016, high + edge * 0.02));
    color += (low * 1.5 * exp(-high * 120.0) + AIR * 0.22 * exp(-high * 22.0)) * day;
    color += vec3(0.02, 0.05, 0.045) * exp(-high * 60.0) * (1.0 - day);
    let a = acos(clamp(dot(d, s), -1.0, 1.0));
    color += vec3(1.0, 0.9, 0.76) * (smoothstep(0.012, 0.0095, a) * 1.6 + 0.4 * exp(-a * 22.0) + 0.09 * exp(-a * 4.6));
    return vec4(color, 1.0);
}
