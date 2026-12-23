// The colony's surfaces: Bevy's own material, with the scars of the fight on it.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
    mesh_view_bindings::globals,
};
import mech_art::shaders::scars::{Skin, add_scar, scarred, slot_of, unmarked, word};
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

// These match scars.rs.
const SCARS: u32 = 1024u;
const CELL: f32 = 8.0;
const CELLS: u32 = 4096u;
const WORDS: u32 = 8u;

// The world is cut into cubes. After the scars comes a table with eight words for each cube, and in
// each word are the numbers of two scars, counted from 1.
fn cell_at(p: vec3<f32>) -> u32 {
    let c = bitcast<vec3<u32>>(vec3<i32>(floor(p / CELL)));
    return (((c.x * 73856093u) ^ (c.y * 19349663u) ^ (c.z * 83492791u)) % CELLS) * WORDS + SCARS * 12u;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    pbr.material.base_color = alpha_discard(pbr.material.flags, pbr.material.alpha_cutoff, pbr.material.base_color);
    let p = in.world_position.xyz;
    let wide = fwidth(p);
    let slot = slot_of(in.instance_index);
    let cell = cell_at(p);
    var pair = word(slot, cell);
    if pair != 0u {
        @if(BINDLESS)
        let kind = surfaces[settings_of(slot)].kind;
        @else
        let kind = surface.kind;
        let px = max(wide.x, max(wide.y, wide.z));
        // The deck is at zero. Whatever stands on it is plated with metal.
        let ground = p.y < 1.2 && pbr.world_normal.y > 0.5;
        // Glass breaks like ceramic does.
        let brittle = ground || kind == 1u;
        var marks = unmarked();
        for (var i = 1u; pair != 0u; i++) {
            add_scar(&marks, slot, (pair & 0xffffu) - 1u, p, pbr.world_normal, pbr.V, px, globals.time, brittle);
            if (pair >> 16u) == 0u || i == WORDS {
                break;
            }
            add_scar(&marks, slot, (pair >> 16u) - 1u, p, pbr.world_normal, pbr.V, px, globals.time, brittle);
            pair = word(slot, cell + i);
        }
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
