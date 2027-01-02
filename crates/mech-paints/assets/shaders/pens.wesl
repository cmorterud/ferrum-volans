// Sea pens: thin stalks with a light at the end, all over the floor of the basin. They bend in the current, shrink from whatever comes
// near, and light up when something wakes them. One mesh has many of them. Each corner knows where its stalk stands, and
// where on it it is.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::forward_io::{Vertex, decompress_vertex};
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import mech_art::shaders::undersea::{CALL, LIFE, WATER, told};

struct Pens {
    // Where something is that wakes them, and how far round. The first is the player.
    stirs: array<vec4<f32>, 6>,
    // Where the player's lamp is and how bright, and which way it shines.
    lamp: vec4<f32>,
    way: vec4<f32>,
}

@group(3) @binding(0) var<uniform> pens: Pens;
@group(3) @binding(1) var sea: texture_2d<f32>;

struct Pen {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
}

// The position is the corner's place on the stalk, from its foot, before it bends. The normal holds where the foot is, in
// thousands of metres, and the coordinates are how far up the stalk it is, and a number of its own.
@vertex
fn vertex(v: Vertex) -> Pen {
    let vert = decompress_vertex(v, v.instance_index);
    let foot = vec3(vert.normal.x, 0.0, vert.normal.z) * 1000.0;
    let up = vert.uv.x;
    let own = vert.uv.y;
    let state = told(sea, 0);
    let now = state.x;
    let eye = view.world_position;
    let far = distance(eye, foot);

    // They draw back from whoever comes near, and bend away from the blast of a jet.
    var wakes = 0.0;
    var shrinks = 0.0;
    var leans = vec2(0.0);
    for (var index = 0; index < 6; index++) {
        let stir = pens.stirs[index];
        if stir.w <= 0.0 { continue; }
        let off = foot.xz - stir.xz;
        let near = length(vec3(off.x, stir.y * 0.6, off.y)) / stir.w;
        wakes = max(wakes, smoothstep(1.0, 0.45, near));
        shrinks = max(shrinks, smoothstep(0.3, 0.1, near));
        leans += off / max(length(off), 0.5) * smoothstep(0.7, 0.1, near);
    }
    // A ring of sound goes through them like wind through grass.
    for (var index = 0; index < 2; index++) {
        let ring = told(sea, 1 + index);
        if ring.w > 0.0 {
            let behind = ring.w - distance(ring.xyz, foot);
            wakes = max(wakes, exp(-max(behind, 0.0) / 60.0) * smoothstep(-6.0, 0.0, behind) * 0.8);
            leans += normalize(foot.xz - ring.xz + 0.001) * exp(-abs(behind) / 16.0) * 0.7;
        }
    }
    let hunter = told(sea, 4);
    if hunter.w > 0.0 { wakes = max(wakes, hunter.w * smoothstep(170.0, 40.0, distance(foot.xz, hunter.xz))); }
    let out = length(foot.xz - vec2(0.0, -640.0));
    if state.y > 0.0 { wakes = max(wakes, smoothstep(0.0, 120.0, state.y - out)); }

    let sways = vec2(sin(now * 0.7 + foot.x * 0.05 + own * 6.0), cos(now * 0.55 + foot.z * 0.06 + own * 9.0)) * 0.16 + vec2(0.14, 0.05);
    let bends = (sways + leans * 0.8) * up * up;
    let high = 1.0 - 0.72 * shrinks;
    let place = mesh_functions::mesh_position_local_to_world(mesh_functions::get_world_from_local(v.instance_index), vec4(foot, 1.0)).xyz;
    let tall = vert.position.y;
    let p = place + vec3(vert.position.x + bends.x * tall, tall * high * (1.0 - 0.3 * dot(bends, bends)), vert.position.z + bends.y * tall);

    // A stalk is only seen in a light. Its tip has one of its own.
    let to = p - pens.lamp.xyz;
    let reach = length(to);
    let cone = smoothstep(0.84, 0.95, dot(to / max(reach, 0.1), pens.way.xyz)) * pens.lamp.w * exp(-reach / 80.0);
    let tip = smoothstep(0.8, 0.9, up);
    let beats = 0.75 + 0.25 * sin(now * (1.5 + own * 2.0) + own * 50.0);
    var color = mix(vec3(0.16, 0.1, 0.085), vec3(0.3, 0.2, 0.17), up) * (0.05 + cone);
    let hue = mix(LIFE, vec3(0.1, 0.9, 0.62), smoothstep(0.6, 0.9, own));
    color += hue * (tip * (0.06 + 3.4 * wakes * beats) + wakes * up * 0.12);
    let gone = exp(-far * vec3(0.0098, 0.0042, 0.0036));

    var result: Pen;
    result.position = position_world_to_clip(p);
    result.color = vec4(color * gone + WATER * (1.0 - gone), 1.0);
    return result;
}

@fragment
fn fragment(in: Pen) -> @location(0) vec4<f32> {
    return in.color;
}
