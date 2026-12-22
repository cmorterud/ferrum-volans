// Ice, and metal that ice has settled on. Both read the same pictures by where they are in the
// world, so nothing needs texture coordinates and no two blocks look alike.

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::{
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_fragment::pbr_input_from_standard_material,
    mesh_view_bindings::view,
};

struct Frost {
    // How the clear ice looks where it is deep, and where it is shallow. w of the first is 1 for
    // ice and 0 for metal, and w of the second how much lies on what faces up.
    deep: vec4<f32>,
    shallow: vec4<f32>,
}

@group(3) @binding(100) var<uniform> frost: Frost;
@group(3) @binding(101) var maps: texture_2d<f32>;
@group(3) @binding(102) var maps_sampler: sampler;
@group(3) @binding(103) var bumps: texture_2d<f32>;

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
    let p = in.world_position.xyz;
    let dx = dpdx(p);
    let dy = dpdy(p);
    let flat = normalize(in.world_normal);
    let uv = lay(p, flat) / 40.0;
    let ux = lay(dx, flat) / 40.0;
    let uy = lay(dy, flat) / 40.0;
    let near = textureSampleGrad(maps, maps_sampler, uv, ux, uy).rgb;
    // The same picture seven times as large, turned, which hides that the small one repeats.
    let turned = vec2(uv.y * 0.139 + 0.31, 0.137 * uv.x);
    let far = textureSampleGrad(maps, maps_sampler, turned, vec2(ux.y, ux.x) * 0.139, vec2(uy.y, uy.x) * 0.139).rgb;
    let up = clamp(flat.y, 0.0, 1.0);

    if frost.deep.w > 0.5 {
        let bump = textureSampleGrad(bumps, maps_sampler, uv, ux, uy).xyz * 2.0 - 1.0;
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

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
