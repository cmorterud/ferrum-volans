// Snow in the air. All of it is one mesh whose corners only hold dice: each flake is put somewhere in a box round whoever
// looks, and comes in at one side when it leaves at the other. Flakes become streaks along the way that they pass the eye.
// Each covers a few pixels, and nothing behind it is hidden.

import bevy_pbr::render::forward_io::{Vertex, decompress_vertex};
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::position_world_to_clip;

// How far the wind has carried them and how hard it blows, their color and how many there are, and how the eye moves.
@group(3) @binding(0) var<uniform> flurry: array<vec4<f32>, 3>;

struct Flake {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) at: vec2<f32>,
}

@vertex
fn vertex(v: Vertex) -> Flake {
    let vert = decompress_vertex(v, v.instance_index);
    let dice = vert.position;
    // 0 for a flake, 1 for a large soft one out of focus, 2 for a wisp that the wind has torn off the ground.
    let kind = floor(vert.uv.x / 2.0);
    let corner = vec2(vert.uv.x - 2.0 * kind, vert.uv.y);
    let eye = view.world_position;
    let own = fract(dice.x * 37.0 + dice.y * 91.0 + dice.z * 53.0);
    let wide = select(select(vec3(84.0, 56.0, 84.0), vec3(26.0, 18.0, 26.0), kind == 1.0), vec3(300.0, 1.0, 300.0), kind == 2.0);
    // Each is a little slower or faster than the wind, and goes round in it.
    let carried = flurry[0].xyz * (0.72 + 0.5 * own);
    let whirl = vec3(sin(carried.x * 0.13 + own * 40.0), cos(carried.y * 0.3 + own * 70.0) * 0.6, cos(carried.z * 0.11 + own * 55.0)) * 1.5;
    let off = dice * wide + carried + whirl - eye;
    var p = eye + off - (floor(off / wide) + 0.5) * wide;
    if kind == 2.0 { p.y = 1.0 + 2.6 * own * own + 1.5 * fract(dice.y * 19.0); }
    let way = p - eye;
    let far = length(way);
    let ahead = way / max(far, 0.01);
    let round = abs(way) / (wide * 0.5);
    var show = smoothstep(1.0, 0.72, max(round.x, max(round.z, select(round.y, 0.0, kind == 2.0)))) * smoothstep(0.0, 0.02, flurry[1].w - own);

    // How it passes the eye, in metres in a fiftieth of a second.
    let passes = flurry[2].xyz * 0.02;
    let across = passes - ahead * dot(passes, ahead);
    let fast = length(across);
    var size = select(0.035 + 0.05 * own, 0.16 + 0.2 * own, kind == 1.0);
    // Never thinner than about a pixel, which would flicker. What is further off becomes fainter instead.
    let least = far * 0.0011;
    let thin = min(size / least, 1.0);
    size = max(size, least);
    var along = select(normalize(cross(ahead, vec3(0.31, 0.9, 0.2))), across / max(fast, 0.0001), fast > 0.002);
    var long = size + min(fast * 0.5, 2.4);
    if kind == 2.0 {
        along = normalize(flurry[2].xyz * vec3(1.0, 0.0, 1.0) + vec3(0.001, 0.0, 0.0));
        along = normalize(along - ahead * dot(along, ahead));
        size = 0.9 + 1.5 * own;
        long = 11.0 + 9.0 * own;
        show *= 0.1 * smoothstep(9.0, 40.0, far) * flurry[0].w;
    } else {
        show *= thin * mix(1.0, 0.42, min(fast * 1.2, 1.0)) * smoothstep(0.7, 2.6, far);
        show *= select(0.85, 0.16, kind == 1.0);
    }
    let side = normalize(cross(along, ahead));
    p += along * (corner.x * 2.0 - 1.0) * long + side * (corner.y * 2.0 - 1.0) * size;

    var out: Flake;
    out.position = position_world_to_clip(p);
    if show <= 0.003 { out.position = vec4(2.0, 2.0, 2.0, 1.0); }
    out.color = vec4(flurry[1].rgb, show);
    out.at = corner * 2.0 - 1.0;
    return out;
}

@fragment
fn fragment(in: Flake) -> @location(0) vec4<f32> {
    let edge = clamp(1.0 - dot(in.at, in.at), 0.0, 1.0);
    return vec4(in.color.rgb, in.color.a * edge * edge);
}
