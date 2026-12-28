// The sky of the dead fleet: the night side of a green planet, the sun behind its edge, and stars.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Dark {
    // Toward the sun.
    sun: vec4<f32>,
    // Toward the planet's middle. w is the sine of half its width.
    planet: vec4<f32>,
    // Where the light of a shot comes from. w is how strong it is.
    shot: vec4<f32>,
}

@group(3) @binding(0) var<uniform> dark: Dark;
@group(3) @binding(1) var stars: texture_cube<f32>;
@group(3) @binding(2) var stars_sampler: sampler;
@group(3) @binding(3) var land: texture_2d<f32>;
@group(3) @binding(4) var land_sampler: sampler;

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    let s = dark.sun.xyz;
    let c = dark.planet.xyz;
    let r = dark.planet.w;
    let b = dot(d, c);
    let gap = r * r - (1.0 - b * b);
    let hit = gap > 0.0 && b > 0.0;
    let t = b - sqrt(max(gap, 0.0));
    let q = (d * t - c) / r;
    let side = normalize(cross(vec3(0.0, 1.0, 0.0), c));
    let up = cross(c, side);
    let flat_at = vec2(dot(q, side), dot(q, up));
    let uv = flat_at * 0.8 + vec2(0.21, 0.4 + globals.time * 0.0003);
    let dx = dpdx(uv);
    let dy = dpdy(uv);
    // The light comes round the edge where that is next to the sun.
    let along = dot(normalize(d - c * b + vec3(0.0001)), normalize(s - c * dot(s, c)));
    let near_sun = pow(0.5 + 0.5 * along, 5.0);

    if hit {
        let ground = textureSampleGrad(land, land_sampler, uv, dx, dy).rgb;
        let facing = clamp(dot(q, -d), 0.0, 1.0);
        // By starlight, and by what storms there are.
        var color = ground * vec3(0.012, 0.02, 0.028);
        let cell = floor(uv * 34.0);
        let beat = floor(globals.time * 1.6 + hash(cell) * 9.0);
        let strikes = step(0.972, hash(cell + beat * 0.37));
        let within = fract(uv * 34.0) - 0.5;
        let flicker = fract(globals.time * 1.6 + hash(cell) * 9.0);
        color += vec3(0.16, 0.24, 0.34) * strikes * exp(-dot(within, within) * 22.0) * exp(-flicker * 5.0) * smoothstep(0.1, 0.3, ground.g);
        let haze = pow(1.0 - facing, 5.0);
        color += (vec3(0.05, 0.13, 0.12) * (0.1 + 0.6 * near_sun) + vec3(1.0, 0.42, 0.16) * near_sun * near_sun * 0.9) * haze;
        return vec4(color, 1.0);
    }
    var color = textureSampleLevel(stars, stars_sampler, vec3(d.x, d.y, -d.z), 0.0).rgb * 1.15;
    // The air over the edge: how high the line passes, in planet radii.
    let high = select(4.0, sqrt(max(1.0 - b * b, 0.0)) / r - 1.0, b > 0.0);
    color *= 1.0 - 0.9 * exp(-high * 60.0) * near_sun;
    let ring = exp(-high * 150.0);
    color += (vec3(1.0, 0.5, 0.2) * 5.5 * near_sun * near_sun + vec3(0.12, 0.5, 0.46) * (0.05 + near_sun)) * ring;
    color += vec3(0.5, 0.3, 0.17) * exp(-high * 22.0) * near_sun * near_sun * 0.55;
    // What fills this orbit, edge on: the dust of a fleet. A shot lights it up.
    let band = d.y + 0.05 * d.x - 0.04;
    let glare = dark.shot.w;
    let away = acos(clamp(dot(d, normalize(dark.shot.xyz - view.world_position)), -1.0, 1.0));
    color += vec3(0.028, 0.036, 0.042) * exp(-band * band * 160.0) * (1.0 + 2.0 * near_sun);
    color += vec3(1.0, 0.74, 0.46) * glare * (0.035 + 0.1 * exp(-band * band * 60.0) + 0.3 * exp(-away * 5.0));
    let a = acos(clamp(dot(d, s), -1.0, 1.0));
    color += vec3(1.0, 0.72, 0.46) * (0.9 * exp(-a * 30.0) + 0.12 * exp(-a * 6.0));
    return vec4(color, 1.0);
}
