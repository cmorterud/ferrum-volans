// The water all round, where there is nothing else: black below, and a little less so above, where the day is a long way up.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{globals, view};
import mech_art::shaders::undersea::{LIFE, WATER};

// How bright the day above is, how far from the middle of the basin everything lives and shines, and how deep this is.
@group(3) @binding(0) var<uniform> fathoms: vec4<f32>;
@group(3) @binding(1) var clouds: texture_2d<f32>;
@group(3) @binding(2) var clouds_sampler: sampler;

// How high the surface is over the ground.
const SURFACE: f32 = 1140.0;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    let eye = view.world_position;
    var color = WATER * mix(0.55, 1.0, smoothstep(-0.5, 0.25, d.y));
    if d.y > 0.0 {
        let day = fathoms.x * smoothstep(0.0, 1100.0, eye.y + 500.0);
        color += vec3(0.006, 0.052, 0.062) * day * pow(d.y, 2.5);
        // The window in the surface that the day comes through, broken by the waves.
        let at = eye.xz + d.xz * ((SURFACE - eye.y) / max(d.y, 0.1));
        let waves = textureSampleLevel(clouds, clouds_sampler, at / 760.0 + globals.time * 0.011, 1.0).r * textureSampleLevel(clouds, clouds_sampler, at.yx / 470.0 - globals.time * 0.014, 1.0).r;
        color += vec3(0.02, 0.15, 0.16) * day * smoothstep(0.66, 0.97, d.y) * (0.25 + 2.2 * waves);
    }
    // What shines from the ground at the end is in the water too.
    color += LIFE * 0.018 * smoothstep(0.0, 1200.0, fathoms.y) * smoothstep(0.35, -0.1, abs(d.y));
    return vec4(color, 1.0);
}
