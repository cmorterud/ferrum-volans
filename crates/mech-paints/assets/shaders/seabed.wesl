// The floor of the sea and the rock round it, and everything that has lain down there for years: silt on whatever faces up, the light
// of the lamps along the road, the rings of a sonar as they run over it all, and what lives there and lights up.
//
// The submarine has the same paint with less silt on it. Where its lamps are out, only what lives in the water shows its shape.

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::{
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_fragment::pbr_input_from_standard_material,
    mesh_view_bindings::view,
};
import mech_art::shaders::mantle::{Swept, UNTOUCHED, is_mapped, ragged, swept_in};
import mech_art::shaders::undersea::{LIFE, beams, living, rings, told, four};

struct Seabed {
    // What it is: 0 for ground and rock, 1 for what was built, 2 for the submarine, 3 for what shines on it. Then how much silt lies on
    // it, for a submarine which of its lengths this is, and for what shines whether it is its mouth.
    what: vec4<f32>,
    // How a place on the ground is found on the map of what was swept away. See mantle.wesl.
    frame: vec4<f32>,
}

@group(3) @binding(50) var<uniform> seabed: Seabed;
@group(3) @binding(52) var maps: texture_2d<f32>;
@group(3) @binding(53) var maps_sampler: sampler;
@group(3) @binding(54) var bumps: texture_2d<f32>;
@group(3) @binding(55) var swept: texture_2d<f32>;

// The lamps of the road: how many there are, where the first is, and how far apart. places/keelrest.rs has the same. Where each of
// them is, is in the picture.
const LAMPS: i32 = 16;
const FIRST: f32 = 1420.0;
const APART: f32 = 78.0;
const SILT: vec3<f32> = vec3(0.2, 0.2, 0.165);

fn lay(p: vec3<f32>, n: vec3<f32>) -> vec2<f32> {
    let a = abs(n);
    if a.y > 0.6 { return p.xz; }
    if a.x > a.z { return p.zy; }
    return p.xy;
}

// The light of the lamps along the road. Two of them at most reach any place.
fn lamps(p: vec3<f32>, n: vec3<f32>) -> f32 {
    let along = (FIRST - p.z) / APART;
    if along < -1.0 || along > f32(LAMPS) { return 0.0; }
    var all = 0.0;
    for (var index = 0; index < 2; index++) {
        let which = i32(floor(along)) + index;
        if which < 0 || which >= LAMPS { continue; }
        let lamp = four(swept, vec2(which * 4, 4));
        let way = lamp.xyz - p;
        let far = length(way);
        let under = max(way.y / far, 0.0);
        // It shines down, in a pool with a soft edge, and the water takes the rest.
        all += lamp.w * smoothstep(0.42, 0.86, under) * max(dot(n, way / far), 0.0) * 190.0 / (far * far) * exp(-far * 0.012);
    }
    return all;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
@if(VERTEX_UVS_B) {
    // Joined pieces, each with its own paint. See joined.rs.
    pbr.material.perceptual_roughness *= in.uv_b.x;
    pbr.material.metallic *= in.uv_b.y;
}
    let p = in.world_position.xyz;
    let sea = told(swept, 0);
    let now = sea.x;
    let kind = u32(seabed.what.x);
    var out: FragmentOutput;
    if kind == 3u {
        // Lamps and windows. Each length of the ship has its own, and they go out by themselves. Its mouth lights up as it calls.
        var bright = told(swept, 6)[i32(seabed.what.z)];
        if seabed.what.w > 0.5 { bright = 0.03 + sea.w; }
        pbr.material.emissive = vec4(pbr.material.emissive.rgb * bright, pbr.material.emissive.a);
        out.color = apply_pbr_lighting(pbr);
        out.color = main_pass_post_lighting_processing(pbr, out.color);
        return out;
    }
    let away = length(view.world_position - p);
    let dx = dpdx(p);
    let dy = dpdy(p);
    let finely = max(length(dx), length(dy));
    let flat = normalize(in.world_normal);
    // The ship takes its rust and its silt along.
    let hunter = told(swept, 4);
    let bow = told(swept, 5);
    let own = select(p, p - hunter.xyz, kind == 2u);

    let uv = lay(own, flat) / 37.0;
    let ux = lay(dx, flat) / 37.0;
    let uy = lay(dy, flat) / 37.0;
    let near = textureSampleGrad(maps, maps_sampler, uv, ux, uy).rgb;
    let turned = vec2(uv.y * 0.139 + 0.31, 0.137 * uv.x);
    let broad = textureSampleGrad(maps, maps_sampler, turned, ux.yx * 0.139, uy.yx * 0.139).rgb;
    let up = clamp(flat.y, 0.0, 1.0);

    var light = vec3(0.0);
    var n = pbr.N;
    var color = pbr.material.base_color.rgb;
    var rough = pbr.material.perceptual_roughness;
    var metal = pbr.material.metallic;
    var stirred = 0.0;
    if kind == 0u {
        var here = UNTOUCHED;
        if up > 0.5 && abs(p.y) < 3.0 && is_mapped(seabed.frame, p.xz) { here = swept_in(swept, seabed.frame, ragged(p.xz)); }
        // Rock in layers, with everything that grows on it, and silt wherever it is level enough to lie.
        let bump = textureSampleGrad(bumps, maps_sampler, uv * 1.7, ux * 1.7, uy * 1.7).xyz * 2.0 - 1.0;
        let layer = textureSampleGrad(maps, maps_sampler, vec2(p.y * 0.021 + broad.b * 0.16, 0.37), vec2(length(vec2(dx.y, dy.y)) * 0.021, 0.0), vec2(0.0)).b;
        var rock = mix(vec3(0.045, 0.052, 0.056), vec3(0.15, 0.145, 0.13), clamp(near.b * 0.7 + layer * 0.8 - 0.45, 0.0, 1.0));
        rock = mix(rock, vec3(0.2, 0.085, 0.06), smoothstep(0.55, 0.85, near.r * broad.r * 2.2) * 0.55);
        rock *= 1.0 - 0.6 * near.g;
        let lies = smoothstep(0.42, 0.74, up + (near.r - 0.5) * 0.3 + (broad.r - 0.5) * 0.24) * (1.0 - 0.86 * here.cleared);
        let ripple = textureSampleGrad(bumps, maps_sampler, p.xz * vec2(0.026, 0.061), dx.xz * vec2(0.026, 0.061), dy.xz * vec2(0.026, 0.061)).xyz * 2.0 - 1.0;
        color = mix(rock, SILT * (0.66 + 0.5 * broad.b + 0.22 * near.b), lies);
        // Stones show where it was blown away, and what was blown away lies round that, pale.
        color = mix(color, color * 1.4, here.piled * lies);
        let strong = 1.0 / (1.0 + away * 0.006);
        if abs(flat.y) > 0.6 {
            n = flat + vec3(mix(bump.x * 1.1, bump.x * 0.3 + ripple.x * 0.6, lies), 0.0, mix(bump.y * 1.1, bump.y * 0.3 + ripple.y * 0.6, lies)) * strong;
            n -= vec3(here.slope.x, 0.0, here.slope.y) * 1.5;
        } else if abs(flat.x) > abs(flat.z) {
            n = flat + vec3(0.0, bump.y, bump.x) * 1.1 * strong;
        } else {
            n = flat + vec3(bump.x, bump.y, 0.0) * 1.1 * strong;
        }
        n = normalize(n);
        rough = mix(0.72, 0.95, lies);
        metal = 0.0;
        stirred = here.hot;
    } else {
        // Silt settles on it, rust runs down it, and pale crusts grow where the plates meet.
        let lies = smoothstep(0.5, 0.95, up * 0.95 * seabed.what.y + (near.r - 0.5) * 0.5 + (broad.r - 0.5) * 0.4);
        let runs = textureSampleGrad(maps, maps_sampler, vec2(uv.x * 3.1, uv.y * 0.22), ux * vec2(3.1, 0.22), uy * vec2(3.1, 0.22)).r;
        let rust = smoothstep(0.5, 0.8, runs * 0.7 + broad.b * 0.5) * (1.0 - up) * 0.65;
        color = mix(color, vec3(0.11, 0.05, 0.026), rust);
        let crust = smoothstep(0.62, 0.85, near.r * 0.6 + broad.r * 0.55) * min(seabed.what.y, 1.0);
        color = mix(color, vec3(0.19, 0.19, 0.16), crust * 0.6);
        color = mix(color, SILT * 0.9, lies);
        rough = mix(mix(rough, 0.85, max(rust, crust)), 0.95, lies);
        metal *= (1.0 - lies) * (1.0 - max(rust, crust));
        n = normalize(mix(n, flat, lies * 0.6));
    }
    pbr.N = n;
    pbr.material.base_color = vec4(color, 1.0);
    pbr.material.perceptual_roughness = clamp(rough, 0.08, 1.0);
    pbr.material.metallic = metal;
    pbr.material.reflectance = vec3(0.3);

    light += vec3(1.3, 0.92, 0.5) * lamps(p, n) * (color + 0.012) * sea.z;
    light += beams(swept, p, n) * (color + 0.01);
    let sounds = rings(swept, p, n);
    light += sounds * (0.1 + 0.9 * color * 2.0);

    // What lives here. A ring of sound frightens it, and so does a jet, a blast, and whatever goes by overhead.
    stirred = max(stirred, clamp(max(sounds.g, sounds.r) * 0.35, 0.0, 0.4));
    if hunter.w > 0.0 {
        let off = p - hunter.xyz;
        let along = clamp(dot(off, bow.xyz), -190.0, 160.0);
        let near_it = length(off - bow.xyz * along);
        if kind == 2u {
            // It streams along the hull, most where that pushes the water aside.
            let skims = pow(1.0 - abs(dot(pbr.V, flat)), 2.0);
            let pushes = max(dot(flat, bow.xyz), 0.0);
            light += LIFE * hunter.w * (0.03 + 0.34 * skims * skims + 0.16 * pushes) * (0.35 + 0.65 * broad.r);
            stirred = hunter.w * clamp(0.16 + 0.75 * skims + 0.9 * pushes, 0.0, 1.0);
        } else {
            stirred = max(stirred, hunter.w * 0.9 * smoothstep(130.0, 25.0, near_it));
        }
    }
    // At the end all of it lights up, from the middle outward.
    if sea.y > 0.0 {
        let out = length(p.xz - vec2(0.0, -640.0));
        let front = sea.y - out + (broad.r - 0.5) * 120.0;
        let here = smoothstep(0.0, 160.0, front);
        let edge = exp(-abs(front) / 30.0);
        stirred = max(stirred, here * 0.62 + 0.5 * edge);
        // It grows in patches, and light runs over those in slow waves.
        let grows = smoothstep(0.42, 0.8, near.r * 0.45 + broad.r * 0.4 + near.b * 0.3);
        let waves = 0.35 + 0.65 * pow(0.5 + 0.5 * sin(out * 0.045 - now * 1.1 + broad.g * 5.0), 2.0);
        let hue = mix(LIFE, vec3(0.06, 0.85, 0.5), smoothstep(0.45, 0.7, broad.b));
        light += hue * (grows * waves * here * 0.8 + (0.12 + 0.7 * grows) * edge * step(0.0, front + 40.0));
    }
    if stirred > 0.01 {
        let flows = select(p, own + bow.xyz * now * bow.w * 0.9, kind == 2u);
        let points = living(flows, now, clamp(stirred, 0.0, 1.0), finely);
        let veil = smoothstep(0.3, 0.9, broad.r * 0.6 + near.r * 0.6) * 0.05;
        light += LIFE * (points * 4.0 + veil) * smoothstep(0.0, 0.25, stirred) * mix(1.0, 0.5, stirred * 0.5);
    }
    pbr.material.emissive = vec4(light, pbr.material.emissive.a);

    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
