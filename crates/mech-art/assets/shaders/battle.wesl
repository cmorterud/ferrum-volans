// The mech's surface. On top of Bevy's own material it adds the things a fight changes:
// plates that break off, scorching, bare metal, hot edges, and engine parts that glow.
//
// Each part carries one number, its tag: damage, heat, hit flash, and which list of wounds is its own,
// a byte each.

import bevy_pbr::render::mesh_functions;

@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex};
@else
import bevy_pbr::render::forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex};

import bevy_pbr::render::view_transformations::position_world_to_clip;

@if(!PREPASS_PIPELINE)
import bevy_pbr::render::{
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_fragment::pbr_input_from_standard_material,
    mesh_view_bindings::globals,
};

@if(!PREPASS_PIPELINE)
import mech_art::shaders::scars::{METAL, Skin, add_scar, scarred, slot_of, unmarked, word};
@if(!PREPASS_PIPELINE && BINDLESS)
import mech_art::shaders::scars::settings_of;

struct Battle {
    // The kind of surface: 0 paint, 1 machinery under the plates, 2 engine heat, 3 bare metal, 4 marking.
    kind: u32,
    // How worn the paint is before any fight, from 0 to 1.
    wear: f32,
    glow: f32,
    pad: f32,
    // For joined pieces, two for each paint: its color and how rough it is, then its metal, kind and glow.
    paints: array<vec4<f32>, 18>,
}

// What there is to know of one spot of it.
struct Surface {
    kind: u32,
    wear: f32,
    glow: f32,
}

@if(BINDLESS)
@group(3) @binding(101) var<storage> battles: array<Battle>;
@else
@group(3) @binding(50) var<uniform> only_battle: Battle;

// Wounds in each part's list. This matches scars.rs.
const PER_PART: u32 = 16u;

fn tag_damage(tag: u32) -> f32 { return f32(tag & 255u) / 255.0; }
fn tag_heat(tag: u32) -> f32 { return f32((tag >> 8u) & 255u) / 255.0; }
fn tag_flash(tag: u32) -> f32 { return f32((tag >> 16u) & 255u) / 255.0; }

@vertex
fn vertex(v: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vert = decompress_vertex(v, v.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(v.instance_index);
    var p = vert.position;
@if(VERTEX_COLORS) {
    // A plate past what it can stand shrinks to nothing, taking its bolts and markings along.
    if tag_damage(mesh_functions::get_tag(v.instance_index)) > vert.color.a * 2.0 {
        p = vec3(0.0);
    }
    out.color = vert.color;
}
    out.world_position = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(p, 1.0));
    out.position = position_world_to_clip(out.world_position.xyz);
@if(PREPASS_PIPELINE && UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}
@if(VERTEX_UVS_A)
    out.uv = vert.uv;
@if(!PREPASS_PIPELINE && VERTEX_UVS_B)
    out.uv_b = vert.uv_b;
@if(!PREPASS_PIPELINE && VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vert.normal, v.instance_index);
@if(!PREPASS_PIPELINE && VERTEX_TANGENTS)
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(world_from_local, vert.tangent, v.instance_index);
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = v.instance_index;
    return out;
}

// In whole numbers, so that every graphics card gives neighboring cells the same shared corner.
fn hash(p: vec3<f32>) -> f32 {
    var h = u32(i32(p.x)) * 0x8da6b343u + u32(i32(p.y)) * 0xd8163841u + u32(i32(p.z)) * 0xcb1ab31fu;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    return f32((h ^ (h >> 15u)) >> 8u) / 16777216.0;
}

fn noise(x: vec3<f32>) -> f32 {
    let i = floor(x);
    let f = fract(x);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(mix(hash(i), hash(i + vec3(1.0, 0.0, 0.0)), u.x), mix(hash(i + vec3(0.0, 1.0, 0.0)), hash(i + vec3(1.0, 1.0, 0.0)), u.x), u.y),
        mix(mix(hash(i + vec3(0.0, 0.0, 1.0)), hash(i + vec3(1.0, 0.0, 1.0)), u.x), mix(hash(i + vec3(0.0, 1.0, 1.0)), hash(i + vec3(1.0)), u.x), u.y),
        u.z);
}

fn cloud(p: vec3<f32>) -> f32 {
    return noise(p) * 0.55 + noise(p * 2.3 + 5.0) * 0.28 + noise(p * 5.1 + 9.0) * 0.17;
}

@if(!PREPASS_PIPELINE)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let slot = slot_of(in.instance_index);
    @if(BINDLESS)
    let settings = settings_of(slot);
    @if(BINDLESS)
    var battle = Surface(battles[settings].kind, battles[settings].wear, battles[settings].glow);
    @else
    var battle = Surface(only_battle.kind, only_battle.wear, only_battle.glow);
@if(VERTEX_UVS_B) {
    // Joined pieces: every corner has the number of its paint. See joined.rs.
    let number = 2u * u32(in.uv_b.x + 0.5);
    @if(BINDLESS)
    let paint = battles[settings].paints[number];
    @else
    let paint = only_battle.paints[number];
    @if(BINDLESS)
    let more = battles[settings].paints[number + 1u];
    @else
    let more = only_battle.paints[number + 1u];
    pbr.material.base_color = vec4(pbr.material.base_color.rgb * paint.rgb, pbr.material.base_color.a);
    pbr.material.perceptual_roughness *= paint.a;
    pbr.material.metallic *= more.x;
    battle.kind = u32(more.y);
    battle.glow = more.z;
}
    let tag = mesh_functions::get_tag(in.instance_index);
    let damage = tag_damage(tag);
    let heat = tag_heat(tag);
    let local = (mesh_functions::get_local_from_world(in.instance_index) * in.world_position).xyz;
    let wide = fwidth(local);
    let px = max(wide.x, max(wide.y, wide.z));
    var color = pbr.material.base_color.rgb;
    var alpha = 1.0;
    var rough = pbr.material.perceptual_roughness;
    var metal = pbr.material.metallic;
    var light = pbr.material.emissive.rgb;
    // Markings have no plate edges of their own.
    let shade = select(in.color.r, 0.62, battle.kind == 4u);

    if battle.kind == 0u || battle.kind == 4u {
        // Wear: paint rubbed through to primer and metal, most of all along the edges.
        let n = cloud(local * 2.1 + 3.0);
        let fine = noise(local * 13.0);
        let edge = smoothstep(0.64, 0.95, shade);
        let bare = smoothstep(0.66, 0.7, n * 0.62 + fine * 0.2 + edge * 0.34 + battle.wear * 0.12 + damage * 0.07);
        // Damage: soot in patches that spread.
        let patches = cloud(local * 0.75 + 11.0);
        let soot = smoothstep(0.78, 0.5, patches + (1.0 - damage) * 0.5 + (fine - 0.5) * 0.12);
        if battle.kind == 0u {
            color = mix(color, vec3(0.3, 0.29, 0.28) * shade * 1.5, bare * 0.85);
            metal = mix(metal, 0.95, bare);
            rough = mix(rough, 0.42, bare);
        } else {
            alpha = pbr.material.base_color.a / max(in.color.a, 0.01) * (1.0 - bare * 0.9);
        }
        color *= mix(vec3(1.0), vec3(0.06, 0.055, 0.05), soot * 0.93);
        rough = mix(rough, 0.95, soot);
        metal = mix(metal, 0.1, soot * 0.8);
        // The rims of plates about to go run hot.
        let close = smoothstep(0.16, 0.0, in.color.a * 2.0 - damage) * step(0.02, damage);
        light += vec3(2.6, 0.55, 0.07) * close * edge * smoothstep(0.45, 0.7, fine);
    } else if battle.kind == 1u {
        // Machinery: dark in the seams, but lit by its own fires once it is laid bare.
        let ember = smoothstep(0.56, 0.78, cloud(local * 1.5 + vec3(0.0, globals.time * 0.12, 0.0)));
        let flicker = 0.7 + 0.3 * sin(globals.time * 23.0 + local.y * 5.0);
        light += vec3(3.4, 0.7, 0.09) * ember * smoothstep(0.35, 0.9, damage) * flicker;
        color *= 1.0 + damage * 1.6;
    } else if battle.kind == 2u {
        // Heat: dull red, through orange, to almost white.
        let h = heat * (0.86 + 0.14 * noise(local * 3.0 + vec3(0.0, globals.time * 3.0, 0.0)));
        light = (vec3(1.5, 0.13, 0.015) * smoothstep(0.02, 0.45, h) + vec3(6.0, 1.9, 0.35) * smoothstep(0.3, 0.85, h)
            + vec3(5.0, 5.0, 4.5) * smoothstep(0.75, 1.0, h)) * battle.glow;
        color = vec3(0.05, 0.035, 0.03);
    } else if battle.kind == 3u {
        // Bare metal picks up heat from the engine it is part of, and soot from hits.
        light += vec3(1.1, 0.12, 0.012) * battle.glow * smoothstep(0.55, 1.0, heat);
        let soot = smoothstep(0.8, 0.5, cloud(local * 0.75 + 11.0) + (1.0 - damage) * 0.5);
        color *= mix(1.0, 0.12, soot);
        rough = mix(rough, 0.9, soot);
    }

    // Wounds, where each shot struck this part.
    let part = tag >> 24u;
    if part != 0u && battle.kind != 2u && battle.kind != 5u && word(slot, part * PER_PART * 12u + 3u) != 0u {
        let to_world = mesh_functions::get_world_from_local(in.instance_index);
        let turn = mat3x3(to_world[0].xyz, to_world[1].xyz, to_world[2].xyz);
        let n = normalize(pbr.world_normal * turn);
        let v = normalize(pbr.V * turn);
        var marks = unmarked();
        for (var i = 0u; i < PER_PART; i++) {
            // The list has no gaps.
            if !add_scar(&marks, slot, part * PER_PART + i, local, n, v, px, globals.time, METAL) {
                break;
            }
        }
        let now = scarred(marks, Skin(color, rough, metal, light), 1.0);
        color = now.color;
        rough = now.rough;
        metal = now.metal;
        light = now.light;
        alpha *= 1.0 - step(0.5, marks.bare);
        pbr.N = normalize(pbr.N + turn * marks.bump);
    }
    light += vec3(9.0, 6.0, 3.5) * tag_flash(tag) * (0.3 + 0.7 * noise(local * 2.0));

    pbr.material.base_color = vec4(color, alpha);
    pbr.material.perceptual_roughness = clamp(rough, 0.06, 1.0);
    pbr.material.metallic = metal;
    pbr.material.emissive = vec4(light, pbr.material.emissive.a);
    // Only in the markings' own shader: one that may throw away a pixel, for whatever reason, has
    // every hidden surface worked out in full.
    @if(MAY_DISCARD)
    if battle.kind == 4u && alpha < 0.5 {
        discard;
    }
    pbr.material.base_color.a = 1.0;
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
