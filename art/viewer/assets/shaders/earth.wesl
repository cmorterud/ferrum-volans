// Earth and the thin shell of air round it.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Earth {
    // Toward the sun; w is 1 for the shell of air and 0 for the ground.
    sun: vec4<f32>,
}

@group(3) @binding(0) var<uniform> earth: Earth;
@group(3) @binding(1) var day: texture_2d<f32>;
@group(3) @binding(2) var day_sampler: sampler;
@group(3) @binding(3) var clouds: texture_2d<f32>;
@group(3) @binding(4) var clouds_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let n = normalize(in.world_normal);
    let v = normalize(view.world_position - in.world_position.xyz);
    let s = normalize(earth.sun.xyz);
    let lit = dot(n, s);
    let facing = clamp(dot(n, v), 0.0, 1.0);
    let dusk = smoothstep(-0.12, 0.32, lit);
    if earth.sun.w > 0.5 {
        // Air: brightest just outside the ground's edge, fading to nothing above it.
        let a = smoothstep(0.0, 0.21, facing) * pow(1.0 - facing, 5.0) * dusk;
        return vec4(vec3(0.1, 0.32, 1.0) * a * 2.6, 0.0);
    }
    let warm = smoothstep(0.4, 0.02, abs(lit - 0.06));
    var ground = textureSample(day, day_sampler, in.uv).rgb;
    let cover = textureSample(clouds, clouds_sampler, in.uv + vec2(globals.time * 0.00004, 0.0)).r;
    let under = textureSample(clouds, clouds_sampler, in.uv + vec2(0.0012, 0.0008)).r;
    let sea = smoothstep(-0.001, 0.004, ground.b - max(ground.r, ground.g) * 1.05);
    ground = ground * ground * 1.6 + ground * 0.55 + vec3(0.0, 0.004, 0.014);
    let h = normalize(s + v);
    let glint = pow(clamp(dot(n, h), 0.0, 1.0), 260.0) * sea * 0.12;
    var c = ground * (1.0 - under * 0.45) + glint * vec3(1.0, 0.85, 0.6);
    c = mix(c, vec3(1.02, 1.04, 1.08), smoothstep(0.1, 0.8, cover) * 0.96);
    c *= dusk * mix(vec3(1.0), vec3(1.25, 0.62, 0.34), warm);
    // Air between us and the ground, thicker toward the edge.
    let rim = pow(1.0 - facing, 2.6);
    c = mix(c, vec3(0.2, 0.46, 0.98) * dusk, clamp(rim * 0.85 + 0.03, 0.0, 1.0));
    return vec4(c * 0.8, 1.0);
}
