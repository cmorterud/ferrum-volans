// Ice, and metal that ice has settled on. Both read the same pictures by where they are in the
// world, so nothing needs texture coordinates and no two blocks look alike.

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::{
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_fragment::pbr_input_from_standard_material,
    mesh_view_bindings::{globals, view},
};
import mech_art::shaders::scars::{ICE, METAL, Skin, cell_at, marks_at, pieces, scarred, scarred_ice, slot_of, word};
@if(BINDLESS)
import bevy_render::bindless::{bindless_samplers_filtering, bindless_textures_2d};
@if(BINDLESS)
import mech_art::shaders::scars::kept;
@if(MANTLED)
import mech_art::shaders::mantle;

struct Frost {
    // How the clear ice looks where it is deep, and where it is shallow. w of the first is 1 for
    // ice and 0 for metal, and w of the second how much lies on what faces up.
    deep: vec4<f32>,
    shallow: vec4<f32>,
    // For a glacier: how plain its layers are, how much light comes through the walls of its
    // crevasses, whether this is thin ice, and how worn that is.
    glacier: vec4<f32>,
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
@if(VERTEX_UVS_B) {
    // Joined pieces, each with its own paint. See joined.rs.
    pbr.material.perceptual_roughness *= in.uv_b.x;
    pbr.material.metallic *= in.uv_b.y;
}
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
    // What blasts, jets and feet have done to what lies here.
    @if(MANTLED)
    let swept = mantle::swept_ground(slot, p, flat.y);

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
        let thin = frost.glacier.z;
        // Hardly any gets down into a crevasse.
        let sunk = frost.glacier.x * smoothstep(-3.0, -40.0, p.y);
        var snow = smoothstep(0.1, 0.62, lies - 0.5 * sunk) * (1.0 - thin);
        @if(MANTLED)
        snow = max(snow, swept.piled * (1.0 - thin)) * (1.0 - swept.cleared);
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
        @if(MANTLED) {
            pbr.material.base_color = vec4(pbr.material.base_color.rgb * (1.0 - 0.35 * swept.wet), 1.0);
            pbr.material.perceptual_roughness = mix(pbr.material.perceptual_roughness, 0.07, swept.wet);
            pbr.N = normalize(pbr.N - vec3(swept.slope.x, 0.0, swept.slope.y) * 0.7);
        }
        pbr.material.metallic = 0.0;
        // Light that went in elsewhere and comes out here, blue. Least where frost covers it.
        let glow = (1.0 - snow) * (0.35 + 0.65 * near.b) * (0.4 + 0.6 * shade);
        pbr.material.emissive = vec4(frost.shallow.rgb * vec3(0.12, 0.34, 0.46) * glow * 0.42, pbr.material.emissive.a);

        if frost.glacier.x > 0.0 {
            // A layer for every winter: white with air, or blue and clear, and here and there one of dust.
            let bend = (far.b - 0.5) * 22.0 + (near.b - 0.5) * 0.9;
            let high = p.y + bend + p.x * 0.09 - p.z * 0.06;
            let grain = vec2(length(vec2(dx.y, dy.y)) + 0.02, 0.0);
            let layer = map(slot, vec2(high * 0.011, 0.37), grain * 0.011, grain.yx * 0.011).b;
            let fine = map(slot, vec2(0.71, high * 0.031), grain.yx * 0.031, grain * 0.031).b;
            let bare = (1.0 - snow) * (1.0 - up) * frost.glacier.x;
            let airy = smoothstep(0.4, 0.68, layer * 0.65 + fine * 0.35);
            let dust = smoothstep(0.1, 0.0, abs(fine - 0.36)) * smoothstep(0.5, 0.42, layer);
            var c = pbr.material.base_color.rgb;
            c = mix(c, vec3(0.4, 0.53, 0.63) * shade, airy * bare * (0.18 + 0.5 * far.r));
            c = mix(c, vec3(0.05, 0.055, 0.07), dust * bare * 0.45);
            pbr.material.base_color = vec4(c, 1.0);
            // Down in a crevasse only blue is left of the light, and near the bottom not much of that.
            let down = clamp(-p.y / 56.0, 0.0, 1.0);
            let through = smoothstep(0.0, 0.2, down) * (1.0 - 0.62 * smoothstep(0.35, 1.0, down)) * (0.55 + 0.75 * near.b) * (1.0 - 0.45 * airy);
            pbr.material.emissive += vec4(vec3(0.008, 0.115, 0.26) * through * frost.glacier.y, 0.0);
        }
        if thin > 0.0 {
            // What is under it shows through, dark, with bubbles frozen in and a web that whitens as it wears.
            let worn = frost.glacier.w;
            let place = p.xz + (vec2(near.b, far.b) - 0.5) * 3.0;
            let large = pieces(place / 13.0).x * 13.0;
            let little = pieces(place / 4.7 + 9.0).x * 4.7;
            let blur = length(vec2(length(dx), length(dy))) * 0.7;
            let line = smoothstep(0.16 + worn * 0.5 + blur, 0.04, large) * (0.25 + 0.75 * smoothstep(0.0, 0.3, worn));
            let web = smoothstep(0.1 + worn * 0.24 + blur, 0.02, little) * smoothstep(0.35, 0.8, worn);
            let crack = max(line, web);
            // It breaks loose along the great ones last.
            let open = smoothstep(0.34 * worn, 0.1 * worn, large) * smoothstep(0.7, 0.8, worn);
            let bubbles = smoothstep(0.55, 0.9, near.r) * 0.16;
            var c = pbr.material.base_color.rgb + vec3(0.1, 0.15, 0.17) * bubbles;
            c = mix(c, vec3(0.62, 0.74, 0.8), crack * (0.55 + 0.4 * worn));
            c = mix(c, vec3(0.004, 0.012, 0.02), open);
            pbr.material.base_color = vec4(c * shade, 1.0);
            pbr.material.perceptual_roughness = mix(0.12, 0.7, crack);
            // Without this a low sun turns it to brass, and then nobody would take it for ice.
            pbr.material.reflectance = mix(vec3(0.07, 0.16, 0.21), vec3(0.42), crack);
            pbr.N = normalize(mix(flat, pbr.N, 0.3 + 0.5 * crack));
            let lit = vec3(0.004, 0.028, 0.045) * (0.5 + near.b) + vec3(0.12, 0.3, 0.36) * crack * worn * worn * (1.0 - open);
            pbr.material.emissive = vec4(lit, pbr.material.emissive.a);
        }
    } else {
        let lies = near.r * 0.5 + far.r * 0.62 + 0.18 * near.b - 0.92 + up * frost.shallow.w;
        var snow = smoothstep(0.0, 0.62, lies);
        @if(MANTLED)
        snow *= 1.0 - swept.cleared;
        // In a desert it is sand that settles.
        let settled = select(vec3(0.62, 0.68, 0.75), frost.shallow.rgb, frost.shallow.r > 0.0);
        let color = mix(pbr.material.base_color.rgb, settled, snow * 0.85);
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
