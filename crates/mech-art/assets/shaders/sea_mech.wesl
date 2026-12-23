// A mech as the ice mirrors it: its simple shape, turned upside down under the ice. What it is drawn
// at is the depth of the ice there, so whatever stands before the ice hides it too.

import bevy_pbr::render::{
    forward_io::{Vertex, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::view,
    view_transformations::position_world_to_clip,
};
import mech_art::shaders::sea_mirror::{cover_at, dust, mirror_share, sky_at};

struct Mirror {
    star: vec4<f32>,
    hole: vec4<f32>,
    // The mech's, from afar.
    color: vec4<f32>,
}

@group(3) @binding(0) var<uniform> mirror: Mirror;
@group(3) @binding(1) var maps: texture_2d<f32>;
@group(3) @binding(2) var maps_sampler: sampler;
@group(3) @binding(3) var mirrored: texture_2d<f32>;

struct Seen {
    // It is drawn twice, and has to come out the same both times.
    @invariant @builtin(position) position: vec4<f32>,
    // Where it really is.
    @location(0) at: vec3<f32>,
}

@vertex
fn vertex(v: Vertex) -> Seen {
    let vert = decompress_vertex(v, v.instance_index);
    var p = mesh_functions::mesh_position_local_to_world(mesh_functions::get_world_from_local(v.instance_index), vec4(vert.position, 1.0)).xyz;
    p.y = max(p.y, 0.01);
    let eye = view.world_position;
    let under = vec3(p.x, -p.y, p.z);
    let on_ice = mix(eye, under, max(eye.y, 0.1) / (max(eye.y, 0.1) + p.y));
    let ice = position_world_to_clip(on_ice);
    var out: Seen;
    out.position = position_world_to_clip(under);
    // A little nearer than the ice, and what is nearer under it still comes first. The ice is one
    // huge sheet, and far off its depth is out by about a fixed amount.
    out.position.z = out.position.w * (ice.z / ice.w * 1.0006 + 1.5e-6) + out.position.z * 0.004;
    out.at = p;
    return out;
}

@fragment
fn fragment(in: Seen) -> @location(0) vec4<f32> {
@if(ONLY_DEPTH)
    return vec4(0.0);
@else {
    let eye = view.world_position;
    let down = normalize(vec3(in.at.x, -in.at.y, in.at.z) - eye);
    let ice = eye + (vec3(in.at.x, -in.at.y, in.at.z) - eye) * (eye.y / (eye.y + in.at.y));
    let dx = dpdx(ice);
    let dy = dpdy(ice);
    let cover = cover_at(maps, maps_sampler, ice, dx, dy);
    let clear = 1.0 - cover.snow;

    var n = normalize(cross(dpdx(in.at), dpdy(in.at)));
    // It is lit as the mech is. The side that faces the ice is the one seen.
    let to_ice = normalize(ice - in.at);
    n = select(-n, n, dot(n, to_ice) > 0.0);
    let star = vec3(0.78, 0.89, 1.0) * max(dot(n, mirror.star.xyz), 0.0) * 4.5;
    let disk = vec3(1.0, 0.68, 0.42) * max(dot(n, mirror.hole.xyz), 0.0) * 3.0;
    let lit = mirror.color.rgb * (star + disk + vec3(0.16, 0.22, 0.3));

    let facing = max(-down.y, 0.02);
    // A little more than ice sends back, or a mech would hardly see itself from close by.
    let share = mirror_share(facing, 0.05 + 0.04 * cover.combed) + 0.05;
    // It takes the place of the sky there. The rest of what the ice shows stays.
    let up = vec3(down.x, max(-down.y, 0.004), down.z);
    let sky = sky_at(mirrored, maps_sampler, up, vec2(0.03, 0.04)) + dust(up, mirror.hole.xyz) * exp(-up.y * 13.0);
    let gone = dot(sky, vec3(0.3, 0.5, 0.2)) * share;
    let hides = gone / (gone + 0.035);
    // Ice blurs what stands high above it.
    let sharp = exp(-in.at.y / 90.0) * clear;
    return vec4(lit * share * sharp, hides * sharp);
}
}
