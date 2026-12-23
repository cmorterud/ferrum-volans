// The sky over the field of wrecks: a green planet from low orbit, its air against the dark, and the sun.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Orbit {
    // Toward the sun.
    sun: vec4<f32>,
    // Toward the planet's middle. w is the sine of half its width.
    planet: vec4<f32>,
}

@group(3) @binding(0) var<uniform> orbit: Orbit;
@group(3) @binding(1) var stars: texture_cube<f32>;
@group(3) @binding(2) var stars_sampler: sampler;
@group(3) @binding(3) var land: texture_2d<f32>;
@group(3) @binding(4) var land_sampler: sampler;

const AIR = vec3(0.16, 0.62, 0.55);

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    let s = orbit.sun.xyz;
    let c = orbit.planet.xyz;
    let r = orbit.planet.w;

    // Where the line meets the planet, or passes nearest to it. Its middle is 1 away.
    let b = dot(d, c);
    let gap = r * r - (1.0 - b * b);
    let hit = gap > 0.0 && b > 0.0;
    let t = b - sqrt(max(gap, 0.0));
    let q = (d * t - c) / r;
    // The part of it that shows is laid out flat, and goes by underneath.
    let side = normalize(cross(c, vec3(0.0, 0.0, 1.0)));
    let ahead = cross(side, c);
    let uv = vec2(dot(q, side), dot(q, ahead)) * 0.92 + vec2(0.21, 0.4 + globals.time * 0.00035);
    let dx = dpdx(uv);
    let dy = dpdy(uv);

    if hit {
        var color = textureSampleGrad(land, land_sampler, uv, dx, dy).rgb;
        let lit = dot(q, s);
        let facing = clamp(dot(q, -d), 0.0, 1.0);
        let day = smoothstep(-0.06, 0.5, lit);
        let warm = mix(vec3(1.0, 0.5, 0.28), vec3(1.0), smoothstep(0.02, 0.32, lit));
        // The sun glints off its seas, which are the dark parts.
        let shine = pow(max(dot(reflect(d, q), s), 0.0), 60.0) * (1.0 - smoothstep(0.05, 0.3, color.g));
        color = color * day * warm * 1.25 + vec3(1.0, 0.8, 0.55) * shine * 0.7 * day;
        // More and more air toward its edge.
        let haze = pow(1.0 - facing, 2.6);
        color = mix(color, AIR * (0.02 + day * 0.95), clamp(haze * 0.92, 0.0, 1.0));
        return vec4(color, 1.0);
    }
    var color = textureSampleLevel(stars, stars_sampler, vec3(d.x, d.y, -d.z), 0.0).rgb * 1.05;
    // The air over the edge: how high the line passes, in planet radii.
    let high = select(1.0 / r - 1.0 - b * 1.6, sqrt(max(1.0 - b * b, 0.0)) / r - 1.0, b > 0.0);
    let near = normalize(d * max(b, 0.0) - c);
    let day = smoothstep(-0.12, 0.4, dot(near, s));
    color *= 1.0 - 0.85 * exp(-high * 60.0) * day;
    color += AIR * day * (0.95 * exp(-high * 95.0) + 0.16 * exp(-high * 17.0));
    // What fills this orbit, edge on: a long faint band of dust.
    let band = d.y + 0.05 * d.x - 0.1;
    color += vec3(0.05, 0.062, 0.055) * exp(-band * band * 260.0) * (0.55 + 0.45 * dot(d, s));
    let a = acos(clamp(dot(d, s), -1.0, 1.0));
    color += vec3(1.0, 0.96, 0.88) * (smoothstep(0.012, 0.0095, a) * 1.5 + 0.34 * exp(-a * 24.0) + 0.07 * exp(-a * 5.0));
    return vec4(color, 1.0);
}
