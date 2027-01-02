// Light that is seen from the side, because there is something in the water for it to fall on: the cone of a lamp. The mesh is a cone
// whose tip is at the lamp, one metre long and one wide at its end. It is drawn on top of what is behind it and hides nothing.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{globals, view};
import mech_art::shaders::undersea::WATER;

// Its color and how bright it is, and then how long it is in metres, how much of it is smoke that moves, and how near something may be.
@group(3) @binding(0) var<uniform> shaft: array<vec4<f32>, 2>;
@group(3) @binding(1) var clouds: texture_2d<f32>;
@group(3) @binding(2) var clouds_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = in.world_position.xyz;
    let way = view.world_position - p;
    let far = length(way);
    // From 0 at the lamp to 1 at the end.
    let along = in.uv.y;
    // Thick in the middle, where the line of sight goes through most of it, and nothing at its edge.
    let through = abs(dot(normalize(in.world_normal), way / max(far, 0.01)));
    let body = through * through * (0.6 + 0.4 * through);
    let fades = exp(-along * shaft[1].x / 90.0) * (1.0 - along) * (1.0 - along) * smoothstep(0.0, 0.012, along);
    let drift = textureSampleLevel(clouds, clouds_sampler, p.xz / 130.0 + vec2(p.y / 90.0 + globals.time * 0.006, globals.time * 0.004), 2.0).r;
    let bright = shaft[0].a * body * fades * mix(1.0, 0.35 + 1.3 * drift, shaft[1].y);
    // Whoever is in it isn't blinded by it, and what is far off drowns.
    let seen = smoothstep(shaft[1].z * 0.3, shaft[1].z, far) * exp(-far * 0.0042);
    return vec4(shaft[0].rgb * bright * seen, 0.0);
}
