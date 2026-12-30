// The cloth of a cloak: coarse and heavy, with a border, torn at the hem and burnt where the fight got to it.
// cloak.rs moves it. The color of each corner says how much life the cloth has left there, how much it glows,
// and how many meters it is to the side.

@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{VertexOutput, FragmentOutput};
@else
import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};

@if(!PREPASS_PIPELINE)
import bevy_pbr::render::{
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_fragment::pbr_input_from_standard_material,
    mesh_view_bindings::globals,
};
import mech_art::shaders::coats::noise;

struct Cloth {
    color: vec4<f32>,
    trim: vec4<f32>,
}

@if(!PREPASS_PIPELINE)
@group(3) @binding(50) var<uniform> cloth: Cloth;

// What is left at a spot, less than nothing where it is gone. The threads down it last longer than the others.
fn left_of(uv: vec2<f32>, corner: vec4<f32>) -> f32 {
    let broad = noise(vec3(uv * 0.8, 3.0)) - 0.5;
    let fine = noise(vec3(uv.x * 4.6, uv.y * 1.7, 8.0)) - 0.5;
    let thread = noise(vec3(uv.x * 21.0, uv.y * 2.4, 1.0)) - 0.5;
    let left = corner.r + broad * 0.17 + fine * 0.09 + thread * 0.035;
    return min(left, (corner.b - 0.1 + broad * 0.5 + fine * 0.35) * 0.4);
}

@if(PREPASS_PIPELINE && PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    if left_of(in.uv, in.color) < 0.0 {
        discard;
    }
    var out: FragmentOutput;
    @if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
    return out;
}

@if(PREPASS_PIPELINE && !PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput) {
    if left_of(in.uv, in.color) < 0.0 {
        discard;
    }
}

@if(!PREPASS_PIPELINE)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let left = left_of(in.uv, in.color);
    // Before anything is thrown away, because neighboring dots are compared.
    let creases = noise(vec3(in.uv.x * 1.9, in.uv.y * 0.42, 5.0)) * 0.13 + noise(vec3(in.uv * vec2(3.6, 1.6), 2.0)) * 0.045;
    let across = dpdx(in.world_position.xyz);
    let down = dpdy(in.world_position.xyz);
    let slope = vec2(dpdx(creases), dpdy(creases));
    if left < 0.0 {
        discard;
    }
    var pbr = pbr_input_from_standard_material(in, is_front);
    let n = pbr.N;
    let one = cross(down, n);
    let other = cross(n, across);
    let area = dot(across, one);
    pbr.N = normalize(abs(area) * n - sign(area) * (slope.x * one + slope.y * other));

    let blotch = noise(vec3(in.uv * 0.5, 11.0));
    let fine = noise(vec3(in.uv * vec2(9.0, 9.0), 4.0));
    let weave = noise(vec3(in.uv.x * 34.0, in.uv.y * 5.0, 7.0)) * 0.5 + noise(vec3(in.uv.x * 5.0, in.uv.y * 34.0, 6.0)) * 0.5;
    // The border, a line inside it, and seams between the lengths it was sewn from.
    let side = in.color.b;
    let border = 1.0 - smoothstep(0.52, 0.56, side);
    let line = smoothstep(0.66, 0.69, side) * (1.0 - smoothstep(0.76, 0.79, side));
    let seam = abs(fract(in.uv.y / 2.35 + 0.1) - 0.5) * 2.35;
    let stitch = 1.0 - smoothstep(0.02, 0.07, seam);
    var color = mix(cloth.color.rgb, cloth.trim.rgb, max(border, line) * (0.55 + 0.45 * smoothstep(0.25, 0.5, blotch + fine * 0.3)));
    color *= (0.62 + 0.55 * blotch) * (0.7 + 0.6 * weave) * (1.0 - 0.45 * stitch);
    // Dust and old soot toward the hem, and char along every edge.
    color = mix(color, vec3(0.1, 0.085, 0.07), smoothstep(0.42, 0.05, left + (fine - 0.5) * 0.2) * 0.6);
    let char = smoothstep(0.13, 0.015, left + (fine - 0.5) * 0.05);
    color = mix(color, vec3(0.012, 0.011, 0.01), char * (0.55 + 0.45 * in.color.g));
    // The rim that burns.
    let flicker = 0.55 + 0.45 * noise(vec3(in.uv * 3.0, globals.time * 5.0));
    let rim = smoothstep(0.03, 0.0, left) + smoothstep(0.1, 0.0, left) * 0.12 * smoothstep(0.45, 0.8, fine);
    let light = vec3(11.0, 2.5, 0.3) * rim * in.color.g * flicker;

    pbr.material.base_color = vec4(color, 1.0);
    pbr.material.emissive = vec4(light, 0.0);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
