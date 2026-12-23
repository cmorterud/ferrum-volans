// Ice, and metal that ice has settled on. Both read the same pictures by where they are in the
// world, so nothing needs texture coordinates and no two blocks look alike.

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::{
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_fragment::pbr_input_from_standard_material,
    mesh_view_bindings::{globals, view},
};
import mech_art::shaders::scars::{ICE, METAL, Skin, cell_at, marks_at, scarred, scarred_ice, slot_of, word};
@if(BINDLESS)
import bevy_render::bindless::{bindless_samplers_filtering, bindless_textures_2d};
@if(BINDLESS)
import mech_art::shaders::scars::kept;

struct Frost {
    // How the clear ice looks where it is deep, and where it is shallow. w of the first is 1 for
    // ice and 0 for metal, and w of the second how much lies on what faces up.
    deep: vec4<f32>,
    shallow: vec4<f32>,
}

@if(BINDLESS)
@group(3) @binding(101) var<storage> frosts: array<Frost>;
@else {
@group(3) @binding(50) var<uniform> only_frost: Frost;
@group(3) @binding(52) var maps: texture_2d<f32>;
@group(3) @binding(53) var maps_sampler: sampler;
@group(3) @binding(54) var bumps: texture_2d<f32>;
}

fn map(slot: u32, uv: vec2<f32>, ux: vec2<f32>, uy: vec2<f32>) -> vec3<f32> {
    @if(BINDLESS)
    return textureSampleGrad(bindless_textures_2d[kept[slot].maps], bindless_samplers_filtering[kept[slot].maps_sampler], uv, ux, uy).rgb;
    @else
    return textureSampleGrad(maps, maps_sampler, uv, ux, uy).rgb;
}

fn bump_at(slot: u32, uv: vec2<f32>, ux: vec2<f32>, uy: vec2<f32>) -> vec3<f32> {
    @if(BINDLESS)
    return textureSampleGrad(bindless_textures_2d[kept[slot].bumps], bindless_samplers_filtering[kept[slot].maps_sampler], uv, ux, uy).xyz * 2.0 - 1.0;
    @else
    return textureSampleGrad(bumps, maps_sampler, uv, ux, uy).xyz * 2.0 - 1.0;
}

// The two directions of a flat picture laid on from the side that a surface faces most.
fn lay(p: vec3<f32>, n: vec3<f32>) -> vec2<f32> {
    let a = abs(n);
    if a.y > 0.6 { return p.xz; }
    if a.x > a.z { return p.zy; }
    return p.xy;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let slot = slot_of(in.instance_index);
    @if(BINDLESS)
    let frost = frosts[kept[slot].settings];
    @else
    let frost = only_frost;
    let p = in.world_position.xyz;
    let dx = dpdx(p);
    let dy = dpdy(p);
    let flat = normalize(in.world_normal);
    let uv = lay(p, flat) / 40.0;
    let ux = lay(dx, flat) / 40.0;
    let uy = lay(dy, flat) / 40.0;
    let near = map(slot, uv, ux, uy);
    // The same picture seven times as large, turned, which hides that the small one repeats.
    let turned = vec2(uv.y * 0.139 + 0.31, 0.137 * uv.x);
    let far = map(slot, turned, vec2(ux.y, ux.x) * 0.139, vec2(uy.y, uy.x) * 0.139);
    let up = clamp(flat.y, 0.0, 1.0);

    if frost.deep.w > 0.5 {
        let bump = bump_at(slot, uv, ux, uy);
        let distance = length(view.world_position - p);
        let strong = 0.9 / (1.0 + distance * 0.004);
        var n = flat;
        if abs(flat.y) > 0.6 {
            n += vec3(bump.x, 0.0, -bump.y) * strong;
        } else if abs(flat.x) > abs(flat.z) {
            n += vec3(0.0, bump.y, bump.x) * strong;
        } else {
            n += vec3(bump.x, bump.y, 0.0) * strong;
        }
        pbr.N = normalize(n);

        let lies = near.r * 0.6 + far.r * 0.75 - 0.6 + up * frost.shallow.w;
        let snow = smoothstep(0.1, 0.62, lies);
        // Great cracks, stained by what seeps up through them, and small ones that are only white.
        let great = far.g * up;
        let small = near.g * (1.0 - snow * 0.7);
        let shade = in.color.r;
        var color = mix(frost.deep.rgb, frost.shallow.rgb, clamp(near.b * 0.7 + far.b * 0.55 - 0.15, 0.0, 1.0));
        color = mix(color, color * 1.7 + vec3(0.05, 0.07, 0.08), small * 0.8);
        color = mix(color, vec3(0.66, 0.72, 0.79), snow);
        color = mix(color, vec3(0.095, 0.075, 0.085), great * 0.7);
        pbr.material.base_color = vec4(color * shade, 1.0);
        pbr.material.perceptual_roughness = mix(0.24, 0.82, max(snow, great)) + small * 0.2;
        pbr.material.metallic = 0.0;
        // Light that went in elsewhere and comes out here, blue. Least where frost covers it.
        let glow = (1.0 - snow) * (0.35 + 0.65 * near.b) * (0.4 + 0.6 * shade);
        pbr.material.emissive = vec4(frost.shallow.rgb * vec3(0.12, 0.34, 0.46) * glow * 0.42, pbr.material.emissive.a);
    } else {
        let lies = near.r * 0.5 + far.r * 0.62 + 0.18 * near.b - 0.92 + up * frost.shallow.w;
        let snow = smoothstep(0.0, 0.62, lies);
        let color = mix(pbr.material.base_color.rgb, vec3(0.62, 0.68, 0.75), snow * 0.85);
        pbr.material.base_color = vec4(color, 1.0);
        pbr.material.perceptual_roughness = mix(pbr.material.perceptual_roughness, 0.85, snow);
        pbr.material.metallic *= 1.0 - snow;
    }

    let cell = cell_at(p);
    let first = word(slot, cell);
    if first != 0u {
        let wide = max(abs(dx), abs(dy));
        let is_ice = frost.deep.w > 0.5;
        let marks = marks_at(slot, cell, first, p, flat, pbr.V, max(wide.x, max(wide.y, wide.z)), globals.time, select(METAL, ICE, is_ice));
        let m = &pbr.material;
        let was = Skin((*m).base_color.rgb, (*m).perceptual_roughness, (*m).metallic, (*m).emissive.rgb);
        var now = was;
        if is_ice {
            now = scarred_ice(marks, was, frost.deep.rgb);
        } else {
            now = scarred(marks, was, 1.0);
        }
        (*m).base_color = vec4(now.color, 1.0);
        (*m).perceptual_roughness = clamp(now.rough, 0.06, 1.0);
        (*m).metallic = now.metal;
        (*m).emissive = vec4(now.light, (*m).emissive.a);
        pbr.N = normalize(pbr.N + marks.bump);
    }

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
