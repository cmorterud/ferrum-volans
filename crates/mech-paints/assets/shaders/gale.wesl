// Air rushing down into the hole: streaks of dust and vapor on a funnel round it.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Gale {
    // The color of the dust, linear. w tells one funnel from another.
    dust: vec4<f32>,
}

@group(3) @binding(0) var<uniform> gale: Gale;
@group(3) @binding(1) var maps: texture_2d<f32>;
@group(3) @binding(2) var maps_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // The tag is how hard it pulls, from 0 to 1.
    let force = f32(mesh_functions::get_tag(in.instance_index) & 1023u) / 1023.0;
    // u runs round the funnel, and v from its foot out to its edge.
    // At the edge of a triangle v can come out a hair under 0, and that has no root.
    let v = clamp(in.uv.y, 0.0, 1.0);
    let t = globals.time;
    let seed = gale.dust.w;
    let turn = in.uv.x + v * 0.22;
    let run = pow(v, 0.6) * 0.5 + t * (0.34 + 0.1 * seed);
    let streak = textureSample(maps, maps_sampler, vec2(turn * 9.0 + seed, run * 0.55)).r;
    let thread = textureSample(maps, maps_sampler, vec2(turn * 31.0 + seed * 3.0, run * 0.8 + 0.3)).r;
    let body = smoothstep(0.42, 0.85, streak * 0.55 + thread * 0.5);
    // Nothing at the edges, and nothing right in front of the eye.
    let far = length(in.world_position.xyz - view.world_position);
    let fade = smoothstep(1.0, 0.55, v) * smoothstep(0.0, 0.1, v) * smoothstep(12.0, 90.0, far);
    let a = body * fade * force * 0.42;
    return vec4(gale.dust.rgb * (0.7 + 0.6 * thread), a);
}
