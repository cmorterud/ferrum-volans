// The colony's surfaces: Bevy's own material, with the scars of the fight on it.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
    mesh_view_bindings::globals,
};
import mech_art::shaders::scars::{CERAMIC, METAL, Skin, cell_at, marks_at, scarred, slot_of, word};
@if(BINDLESS)
import mech_art::shaders::scars::settings_of;

struct Surface {
    // 1 for things that light up and go dark when they break, 2 for markings, 0 for the rest.
    kind: u32,
    pad_a: u32,
    pad_b: u32,
    pad_c: u32,
}

@if(BINDLESS)
@group(3) @binding(101) var<storage> surfaces: array<Surface>;
@else
@group(3) @binding(50) var<uniform> surface: Surface;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
@if(VERTEX_UVS_B) {
    // Joined pieces, each with its own paint. See joined.rs.
    pbr.material.perceptual_roughness *= in.uv_b.x;
    pbr.material.metallic *= in.uv_b.y;
}
    pbr.material.base_color = alpha_discard(pbr.material.flags, pbr.material.alpha_cutoff, pbr.material.base_color);
    let p = in.world_position.xyz;
    let wide = fwidth(p);
    let slot = slot_of(in.instance_index);
    let cell = cell_at(p);
    let first = word(slot, cell);
    if first != 0u {
        @if(BINDLESS)
        let kind = surfaces[settings_of(slot)].kind;
        @else
        let kind = surface.kind;
        let px = max(wide.x, max(wide.y, wide.z));
        // The deck is at zero. Whatever stands on it is plated with metal.
        let ground = p.y < 1.2 && pbr.world_normal.y > 0.5;
        // Glass breaks like ceramic does.
        let brittle = ground || kind == 1u;
        let stuff = select(METAL, CERAMIC, brittle);
        let marks = marks_at(slot, cell, first, p, pbr.world_normal, pbr.V, px, globals.time, stuff);
        // Only where markings are drawn. A shader that may throw away a pixel, for whatever reason,
        // has every hidden surface worked out in full.
        @if(MAY_DISCARD)
        if kind == 2u && marks.bare > 0.5 {
            discard;
        }
        let m = &pbr.material;
        let was = Skin((*m).base_color.rgb, (*m).perceptual_roughness, (*m).metallic, (*m).emissive.rgb);
        let now = scarred(marks, was, select(1.0, 0.0, brittle));
        (*m).base_color = vec4(now.color, (*m).base_color.a);
        (*m).perceptual_roughness = clamp(now.rough, 0.06, 1.0);
        (*m).metallic = now.metal;
        (*m).emissive = vec4(now.light, (*m).emissive.a);
        pbr.N = normalize(pbr.N + marks.bump);
    }
    var out: FragmentOutput;
    // Only --profile switches the lighting off.
    if (pbr.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) != 0u {
        out.color = pbr.material.base_color;
    } else {
        out.color = apply_pbr_lighting(pbr);
    }
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
