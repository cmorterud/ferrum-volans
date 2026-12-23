// Ice that the sea turned into: clear, dark and polished by wind. The ground mirrors the sky, with
// cracks hanging in it at different depths, and light shines through the thin parts of the waves.

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::{
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_fragment::pbr_input_from_standard_material,
    mesh_view_bindings::{globals, view},
};
import mech_art::shaders::sea_mirror::{cover_at, downwind, dust, mirror_share, sky_at};
import mech_art::shaders::scars::{ICE, Skin, cell_at, marks_at, scarred_ice, word};

struct Sea {
    // Toward the star, and 0 for the ground or 1 for a wave.
    star: vec4<f32>,
    // Toward the hole, and how many things stand on the ice.
    hole: vec4<f32>,
    // Two corners of a box, or the middle of a dome with 1 and how far it reaches each way.
    solids: array<vec4<f32>, 32>,
}

@group(3) @binding(50) var<uniform> sea: Sea;
@group(3) @binding(52) var maps: texture_2d<f32>;
@group(3) @binding(53) var maps_sampler: sampler;
@group(3) @binding(54) var bumps: texture_2d<f32>;
@group(3) @binding(55) var mirrored: texture_2d<f32>;

const CLEAR = vec3<f32>(0.008, 0.034, 0.05);
const PALE = vec3<f32>(0.62, 0.7, 0.78);

// Whether something stands on the ice in this direction, for it to be mirrored instead of the sky.
fn blocked(p: vec3<f32>, d: vec3<f32>) -> f32 {
    let over = 1.0 / d;
    var hit = 0.0;
    for (var i = 0u; i < u32(sea.hole.w); i++) {
        let one = sea.solids[i * 2u];
        let two = sea.solids[i * 2u + 1u];
        var near = 0.0;
        var last = -1.0;
        if one.w > 0.5 {
            // A dome, for a wave.
            let start = (p - one.xyz) / two.xyz;
            let way = d / two.xyz;
            let a = dot(way, way);
            let b = dot(start, way);
            let left = b * b - a * (dot(start, start) - 1.0);
            if left <= 0.0 { continue; }
            near = (-b - sqrt(left)) / a;
            last = (-b + sqrt(left)) / a;
        } else {
            let a = (one.xyz - p) * over;
            let b = (two.xyz - p) * over;
            let lo = min(a, b);
            let hi = max(a, b);
            near = max(lo.x, max(lo.y, lo.z));
            last = min(hi.x, min(hi.y, hi.z));
        }
        // Its edges are soft, more so the further off it is.
        hit = max(hit, smoothstep(0.0, 0.08, (last - max(near, 0.0)) / max(near, 8.0)));
    }
    return hit;
}

// Cracks at one depth: `at` is where the line of sight gets there. Drawn this large they would be as
// wide as roads, so only the middle of each is kept.
fn sheet(at: vec2<f32>, size: f32, dx: vec2<f32>, dy: vec2<f32>) -> f32 {
    let g = textureSampleGrad(maps, maps_sampler, at / size, dx / size, dy / size).g;
    let far = clamp((length(dx) + length(dy)) * 0.35, 0.0, 1.0);
    return mix(smoothstep(0.62, 0.98, g), g * 0.3, far);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let p = in.world_position.xyz;
    let dx = dpdx(p);
    let dy = dpdy(p);
    let ux = dpdx(in.uv);
    let uy = dpdy(in.uv);
    let flat = normalize(pbr.world_normal);
    let v = pbr.V;
    let distance = length(view.world_position - p);
    var light = vec3(0.0);
    var color = CLEAR;
    var rough = 0.1;
    var n = flat;
    var snow = 0.0;
    var thin = 0.0;

    if sea.star.w < 0.5 {
        let cover = cover_at(maps, maps_sampler, p, dx, dy);
        let near = cover.near;
        snow = cover.snow;

        // Looking down into it. Light bends as it goes in, so it never gets very slanted.
        let down = refract(-v, vec3(0.0, 1.0, 0.0), 1.0 / 1.31);
        let into = down.xz / max(-down.y, 0.3);
        let top = sheet(p.xz + 11.0, 420.0, dx.xz, dy.xz);
        let mid = sheet(p.zx + into.yx * 3.5, 210.0, dx.zx, dy.zx);
        let low = sheet(p.xz + into * 10.0 + 57.0, 330.0, dx.xz, dy.xz);
        let deep = textureSampleGrad(maps, maps_sampler, (p.xz + into * 16.0) / 310.0, dx.xz / 310.0, dy.xz / 310.0).b;
        let hair = near.g * smoothstep(420.0, 60.0, distance);
        color = CLEAR * (0.45 + 1.5 * deep * deep);
        color += vec3(0.03, 0.09, 0.115) * low * 0.7;
        color += vec3(0.07, 0.17, 0.2) * mid * 0.7;
        let white = clamp(top * 0.8 + hair * 0.16, 0.0, 1.0);
        color = mix(color, vec3(0.42, 0.54, 0.6), white * 0.85);
        color = mix(color, PALE, snow);
        // What the star sends into it comes back out blue.
        light += vec3(0.004, 0.018, 0.026) * (0.4 + deep) * (1.0 - snow);

        let bump = textureSampleGrad(bumps, maps_sampler, p.xz / 40.0, dx.xz / 40.0, dy.xz / 40.0).xyz * 2.0 - 1.0;
        let swell = textureSampleGrad(bumps, maps_sampler, downwind(p.xz) * vec2(0.0021, 0.0065), downwind(dx.xz) * vec2(0.0021, 0.0065), downwind(dy.xz) * vec2(0.0021, 0.0065)).xyz * 2.0 - 1.0;
        let tilt = bump.xy * mix(0.022, 0.5, snow) / (1.0 + distance * 0.004) + swell.xy * 0.018;
        n = normalize(vec3(tilt.x, 1.0, -tilt.y));
        rough = mix(0.02 + 0.12 * white + 0.04 * cover.combed, 0.8, snow);
    } else {
        // A wave: ribs run up its face the way the water went.
        thin = in.color.g;
        let rib = vec2(1.0 / 26.0, 1.0 / 120.0);
        let near = textureSampleGrad(maps, maps_sampler, in.uv * rib, ux * rib, uy * rib).rgb;
        let wide = rib * vec2(0.21, 0.4);
        let far = textureSampleGrad(maps, maps_sampler, in.uv * wide + 0.3, ux * wide, uy * wide).rgb;
        let up = clamp(flat.y, 0.0, 1.0);
        snow = smoothstep(0.3, 0.85, up * 0.75 + near.r * 0.35 + far.r * 0.3 - 0.3);
        let clear = 0.35 + 0.65 * far.b;
        color = mix(CLEAR * 1.6, vec3(0.1, 0.3, 0.36), clamp(thin * 0.8 + near.b * 0.35 - 0.1, 0.0, 1.0)) * clear * 1.4;
        color = mix(color, vec3(0.4, 0.56, 0.62), clamp(near.g * 0.6 + far.g * 0.3, 0.0, 1.0));
        color = mix(color, PALE, snow) * (0.35 + 0.65 * in.color.r);

        // Its bumps lie along the face.
        let bump = textureSampleGrad(bumps, maps_sampler, in.uv * rib, ux * rib, uy * rib).xyz * 2.0 - 1.0;
        let det = ux.x * uy.y - ux.y * uy.x;
        let along = normalize((dx * uy.y - dy * ux.y) * sign(det) + vec3(1e-6));
        let upward = cross(flat, along);
        n = normalize(flat + (along * bump.x + upward * bump.y) * 0.7 / (1.0 + distance * 0.0016));

        // Light from behind comes through, blue-green, most where it is thin.
        for (var i = 0; i < 2; i++) {
            let to = select(sea.hole.xyz, sea.star.xyz, i == 0);
            let tint = select(vec3(1.0, 0.62, 0.34), vec3(0.6, 0.8, 1.0), i == 0);
            let through = 0.35 * max(dot(-n, to), 0.0) + 0.9 * pow(max(dot(-v, to), 0.0), 5.0);
            light += through * tint * mix(vec3(0.004, 0.05, 0.07), vec3(0.1, 0.46, 0.52), thin * thin) * thin * (0.25 + 1.1 * far.b * near.b + 0.4 * near.g) * (1.0 - 0.7 * snow) * 1.1;
        }
        rough = mix(0.16, 0.8, max(snow, near.g * 0.5));
    }

    // Marks that the fight left.
    let cell = cell_at(p);
    let first = word(0u, cell);
    if first != 0u && distance < 1500.0 {
        let wide = max(abs(dx), abs(dy));
        let marks = marks_at(0u, cell, first, p, flat, v, max(wide.x, max(wide.y, wide.z)), globals.time, ICE);
        let now = scarred_ice(marks, Skin(color, rough, 0.0, light), CLEAR * 3.0);
        color = now.color;
        rough = clamp(now.rough, 0.03, 1.0);
        light = now.light;
        n = normalize(n + marks.bump);
        snow = max(snow, clamp(marks.bare, 0.0, 1.0));
    }

    pbr.N = n;
    pbr.material.base_color = vec4(color, 1.0);
    pbr.material.perceptual_roughness = max(rough, 0.09);
    pbr.material.metallic = 0.0;
    pbr.material.emissive = vec4(light, pbr.material.emissive.a);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);

    // The sky in it. Bevy's own reflections come from a small picture, far too soft for a mirror.
    if snow < 0.97 {
        let facing = max(dot(n, v), 0.02);
        var r = reflect(-v, n);
        r.y = max(r.y, 0.004);
        r = normalize(r);
        let share = mirror_share(facing, rough);
        // Far off, bumps smaller than a pixel smear it out, mostly up and down.
        let blur = rough * 0.4 + 0.022 * smoothstep(60.0, 900.0, distance);
        var seen = sky_at(mirrored, maps_sampler, r, vec2(blur * mix(0.25, 1.0, facing), blur)) + dust(r, sea.hole.xyz) * exp(-r.y * 13.0);
        if sea.star.w < 0.5 {
            seen = mix(seen, vec3(0.01, 0.035, 0.045), blocked(p + vec3(0.0, 0.05, 0.0), r));
        }
        out.color = vec4(out.color.rgb + seen * share * (1.0 - snow), 1.0);
    }

    // The far ice fades into the sky's lowest glow, so that no line shows between them.
    let haze = 1.0 - exp(-max(distance - 300.0, 0.0) * 0.00016);
    out.color = vec4(mix(out.color.rgb, dust(-v, sea.hole.xyz), haze * exp(-max(-v.y, 0.0) * 13.0)), 1.0);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
