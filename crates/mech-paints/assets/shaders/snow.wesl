// Snow on the ground of a city: drifts that sink where something swept or melted them, with the wet street under them, the
// light of street lamps in it, and more snow that the wind drives over it. The same paint is on what hangs from the roofs.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex};
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::{
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_fragment::pbr_input_from_standard_material,
    mesh_view_bindings::view,
};
import mech_art::shaders::mantle::{Swept, is_mapped, ragged, swept_in};

struct Snow {
    // How far the wind has blown, which way, and how hard.
    wind: vec4<f32>,
    // How far the warm ring is from the bunker, how much snow it leaves, 1 for what hangs, and how bright the lamps are.
    melt: vec4<f32>,
    // Where the bunker is, and from where to where along the street there are lamps.
    place: vec4<f32>,
    // How a place on the ground is found on the map of what was swept away. See mantle.wesl.
    frame: vec4<f32>,
}

@group(3) @binding(50) var<uniform> snow: Snow;
@group(3) @binding(52) var maps: texture_2d<f32>;
@group(3) @binding(53) var maps_sampler: sampler;
@group(3) @binding(54) var bumps: texture_2d<f32>;
@group(3) @binding(55) var swept: texture_2d<f32>;

// How far apart the lamps are along the street, where the first is, and how far each is from the middle of the street: as
// places/hearthside.rs has them.
const LAMPS: f32 = 96.0;
const FIRST: f32 = 1698.0;
const ASIDE: f32 = 42.0;

// How a place moves from one dot of the screen to the next. On ground that is seen from the side one of the two is many times as
// long as the other, and the card then looks the picture up as often as that. Nobody sees more than four of them in soft snow,
// and there are seven pictures on every dot of it.
struct Steps {
    x: vec2<f32>,
    y: vec2<f32>,
}

fn steps(x: vec2<f32>, y: vec2<f32>) -> Steps {
    let a = length(x);
    let b = length(y);
    let least = max(a, b) * 0.25;
    return Steps(x * max(least / max(a, 1e-6), 1.0), y * max(least / max(b, 1e-6), 1.0));
}

// What the warm ring has done here, from 0 to 1.
fn warmed(p: vec2<f32>) -> f32 {
    let far = distance(p, snow.place.xy);
    return smoothstep(0.0, 70.0, snow.melt.x - far) * (1.0 - snow.melt.y);
}

@vertex
fn vertex(v: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vert = decompress_vertex(v, v.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(v.instance_index);
    var p = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vert.position, 1.0));
    if snow.melt.z < 0.5 {
        // Pressed down where something has been, and thrown up round that.
        let here = swept_in(swept, snow.frame, p.xz);
        let gone = max(here.cleared, warmed(p.xz) * 0.97);
        p.y += min(vert.uv.x, 2.0) * 0.45 * here.piled * (1.0 - gone) - vert.uv.x * gone * 0.98;
    }
    out.world_position = p;
    out.position = position_world_to_clip(p.xyz);
    out.uv = vert.uv;
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vert.normal, v.instance_index);
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = v.instance_index;
    return out;
}

// The light of the lamps along both sides of the street, as it lies on the ground.
fn lamps(p: vec3<f32>) -> f32 {
    let along = (FIRST - p.z) / LAMPS;
    let nearest = FIRST - clamp(round(along), 0.0, 40.0) * LAMPS;
    if nearest < snow.place.z || nearest > snow.place.w || abs(nearest - 114.0) < 60.0 { return 0.0; }
    let off = vec2(abs(p.x) - ASIDE, p.z - nearest);
    let high = max(22.0 - p.y, 3.0);
    let far = dot(off, off) + high * high;
    return high * high * high / (far * sqrt(far));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let p = in.world_position.xyz;
    let away = length(view.world_position - p);
    let dx = dpdx(p);
    let dy = dpdy(p);
    let flat = normalize(in.world_normal);
    let hangs = snow.melt.z > 0.5;
    // Over 1 it shines by itself.
    let ice = in.uv.y;

    // Two sizes of the same picture, and the ripples that the wind leaves, which lie across it.
    let uv = p.xz + p.yy * vec2(0.7, 0.9);
    let step = steps(dx.xz + dx.yy * vec2(0.7, 0.9), dy.xz + dy.yy * vec2(0.7, 0.9));
    let ux = step.x;
    let uy = step.y;
    let near = textureSampleGrad(maps, maps_sampler, uv / 23.0, ux / 23.0, uy / 23.0).rgb;
    let broad = textureSampleGrad(maps, maps_sampler, uv.yx / 171.0, ux.yx / 171.0, uy.yx / 171.0).rgb;
    let ripple = textureSampleGrad(bumps, maps_sampler, uv * vec2(0.021, 0.052), ux * vec2(0.021, 0.052), uy * vec2(0.021, 0.052)).xyz * 2.0 - 1.0;
    // The finest of it is gone long before the haze has taken the rest.
    var grain = vec2(0.0);
    let fine = smoothstep(130.0, 90.0, away);
    if fine > 0.0 {
        grain = (textureSampleGrad(bumps, maps_sampler, uv / 5.3, ux / 5.3, uy / 5.3).xy * 2.0 - 1.0) * fine;
    }

    // How much is gone, and which way that slopes.
    var here = Swept(0.0, 0.0, 0.0, 0.0, vec2(0.0));
    var ring = 0.0;
    if !hangs {
        // The map ends not far from whoever fights, and all that is beyond it can do without the noise.
        if is_mapped(snow.frame, p.xz) { here = swept_in(swept, snow.frame, ragged(p.xz)); }
        ring = warmed(p.xz);
    }
    let all = max(here.cleared, ring);
    // What is left here in metres, with an edge that is never a smooth line.
    let ragged = (near.r - 0.5) * 0.7 + (broad.r - 0.5) * 0.5 + grain.x * 0.12;
    // Nothing but heat takes the last of it: whatever a blast or a jet has swept still lies in patches.
    let rest = 0.34 + 0.75 * (1.0 - clamp(here.wet + here.hot + ring, 0.0, 1.0));
    let left = in.uv.x * (1.0 - all) + (ragged + 0.06) * rest * smoothstep(0.02, 0.6, all + (1.0 - smoothstep(0.1, 0.9, in.uv.x)));
    let cover = select(smoothstep(0.05, 0.3, left), 1.0, hangs);
    let heat = here.hot;

    let soft = 1.0 / (1.0 + away * 0.012);
    var n = flat - vec3(here.slope.x, 0.0, here.slope.y) * min(in.uv.x, 2.2);
    n += vec3(ripple.x * 0.6 + grain.x * 0.34 * soft, 0.0, ripple.y * 0.6 + grain.y * 0.34 * soft);
    n = normalize(n);

    // Snow is never grey: blue where it turns away, and darker where something has been through it.
    let trodden = smoothstep(0.02, 0.5, all) * (1.0 - smoothstep(0.8, 1.0, all));
    var white = mix(vec3(0.4, 0.49, 0.63), vec3(0.72, 0.78, 0.86), clamp(near.b * 0.55 + broad.r * 0.75 - 0.05, 0.0, 1.0));
    white *= 1.0 - 0.2 * trodden * (0.5 + near.r);
    // More of it on its way over the ground, in long thin streams.
    let blown = dot(p.xz, snow.wind.yz);
    let side = dot(p.xz, vec2(-snow.wind.z, snow.wind.y));
    let stream = vec2((blown - snow.wind.x) / 95.0, side / 17.0);
    let along = vec2(dot(dx.xz, snow.wind.yz) / 95.0, dot(dx.xz, vec2(-snow.wind.z, snow.wind.y)) / 17.0);
    let across = vec2(dot(dy.xz, snow.wind.yz) / 95.0, dot(dy.xz, vec2(-snow.wind.z, snow.wind.y)) / 17.0);
    var drives = 0.0;
    if !hangs && snow.wind.w > 0.0 {
        let g = steps(along, across);
        let drift = textureSampleGrad(maps, maps_sampler, stream, g.x, g.y).r
            * textureSampleGrad(maps, maps_sampler, stream * vec2(0.37, 0.41) + 0.3, g.x * 0.4, g.y * 0.4).b;
        drives = smoothstep(0.1, 0.55, drift) * snow.wind.w * (1.0 - 0.45 * heat) * (1.0 - ring);
    }

    // The street: dark, wet where the snow has just gone, and with what was spilled and mended on it.
    let street = vec3(0.06, 0.066, 0.076) * (0.65 + 0.8 * near.b + 0.3 * broad.g);
    let wet = clamp(smoothstep(0.25, 0.75, broad.b * 0.6 + near.b * 0.5) * 0.7 + here.wet + ring, 0.0, 1.0);

    // Between snow and street there is slush: grey, soaked and half see-through.
    let slush = smoothstep(0.0, 0.2, left) * (1.0 - smoothstep(0.2, 0.62, left)) * (1.0 - f32(hangs));
    var color = mix(street, mix(white, vec3(0.2, 0.25, 0.31), 0.72 * slush), select(smoothstep(0.0, 0.32, left), 1.0, hangs));
    color = mix(color, vec3(0.74, 0.8, 0.88), drives * 0.62);
    var rough = mix(mix(0.62, 0.2, wet), 0.86, max(cover, drives * 0.8));
    // Ice that hangs: clear, blue, and bright where light comes through it.
    color = mix(color, vec3(0.3, 0.5, 0.62), min(ice, 1.0));
    rough = mix(rough, 0.12, min(ice, 1.0));
    if cover < 0.5 && !hangs { n = normalize(mix(vec3(0.0, 1.0, 0.0), n, mix(0.35, 0.06, wet))); }
    pbr.N = n;
    pbr.material.base_color = vec4(color, 1.0);
    pbr.material.perceptual_roughness = rough;
    pbr.material.metallic = 0.0;
    pbr.material.reflectance = mix(vec3(0.5), vec3(0.28), cover * (1.0 - min(ice, 1.0)));

    // Light that went in elsewhere comes out of it here, and single crystals flash at whoever goes by.
    var glow = vec3(0.016, 0.027, 0.046) * cover * (0.55 + 0.45 * n.y) * (1.0 - 0.3 * trodden);
    glow += vec3(0.02, 0.05, 0.07) * min(ice, 1.0) + vec3(0.25, 0.6, 0.9) * max(ice - 1.0, 0.0);
    if away < 75.0 && cover > 0.0 {
        let sheen = textureSampleGrad(bumps, maps_sampler, uv / 1.9, ux / 1.9, uy / 1.9).xyz * 2.0 - 1.0;
        let glint = normalize(vec3(sheen.x * 2.4, 0.7, sheen.y * 2.4));
        let flash = pow(max(dot(glint, pbr.V), 0.0), 90.0) * smoothstep(75.0, 8.0, away) * cover;
        glow += vec3(0.5, 0.6, 0.75) * flash * 0.5;
    }
    // The lamps. Wet stone throws more of it at the eye than it keeps.
    let lit = lamps(p) * snow.melt.w;
    glow += vec3(1.25, 0.66, 0.25) * lit * (color * 0.9 + vec3(0.03)) * (0.45 + 0.55 * max(n.y, 0.0));
    // What a blast has just melted still glows at the bottom, and is gone within a second.
    glow += vec3(1.9, 0.42, 0.07) * smoothstep(0.72, 1.0, heat) * (1.0 - cover) * (0.35 + 0.9 * near.r);
    pbr.material.emissive = vec4(glow, pbr.material.emissive.a);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
