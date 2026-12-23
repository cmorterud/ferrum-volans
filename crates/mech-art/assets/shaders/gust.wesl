// What the air of a colony carries out through a hole in its wall: scraps of paper, leaves and plaster, and thin
// streaks of dust. All of them are one mesh, moved here, and each covers only a few pixels.

import bevy_pbr::render::forward_io::{Vertex, decompress_vertex};
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::position_world_to_clip;

// How far the air has come in metres, how strong it blows, how far either door is from the middle, and the seconds
// since the air came to rest. Then how much of it has begun to fly.
@group(3) @binding(0) var<uniform> gust: array<vec4<f32>, 2>;

struct Scrap {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) at: vec2<f32>,
    @location(2) @interpolate(flat) streak: f32,
}

const PI = 3.14159265;
const WALL = -800.0;
// The scraps and streaks round whoever looks are in a box of this size.
const ROOM = 330.0;
// Those of the whole avenue begin this far up the wind, and are lost this far outside.
const BEGINS = 640.0;
const ENDS = -1250.0;

// Everything draws together as it comes near the hole, and spreads again behind it.
fn drawn_in(p: vec3<f32>) -> vec3<f32> {
    let near = smoothstep(-330.0, WALL - 20.0, p.z);
    let gap = max(gust[0].z, 60.0);
    let hole = vec2(clamp(p.x * 0.45, -gap * 0.9, gap * 0.9), 40.0 + clamp(p.y, 0.0, 420.0) * 0.9);
    let spread = 1.0 + max(WALL - p.z, 0.0) / 500.0;
    return vec3(mix(p.xy, hole * spread, near * near), p.z);
}

@vertex
fn vertex(v: Vertex) -> Scrap {
    let vert = decompress_vertex(v, v.instance_index);
    let dice = vert.position;
    let corner = vert.uv;
    let kind = vert.color.a;
    let eye = view.world_position;
    let own = fract(dice.x * 37.0 + dice.y * 91.0 + dice.z * 53.0);
    let still = gust[0].w;
    // Scraps are slower than the air, and streaks as fast.
    let blown = gust[0].x * select(0.55 + own * 0.9, 2.4 + own, kind == 1.0);
    var p: vec3<f32>;
    var show = gust[1].x;
    if kind < 1.5 {
        // Whatever leaves the box at one side comes in at the other.
        let q = vec3(dice.x * ROOM, 0.0, dice.z * ROOM * 2.0 - blown);
        let room = vec2(ROOM, ROOM * 2.0);
        let off = q.xz - eye.xz;
        let round = off - (floor(off / room) + 0.5) * room;
        p = vec3(eye.x + round.x, dice.y * dice.y * 190.0 + 0.4, eye.z + round.y);
        if eye.y > 90.0 {
            // Up there it is all round as well.
            p.y = eye.y + (dice.y - 0.5) * 190.0;
        }
        show *= smoothstep(1.0, 0.7, max(abs(round.x) / room.x, abs(round.y) / room.y) * 2.0);
        show *= step(ENDS, p.z);
    } else {
        let whole = BEGINS - ENDS;
        let s = fract(dice.z - blown / whole);
        // Slowly at first, and faster toward the hole.
        let t = 1.0 - s;
        p = vec3((dice.x - 0.5) * 900.0, dice.y * dice.y * 330.0 + 2.0, BEGINS - whole * (t * 0.7 + 0.3 * t * t * t));
        show *= smoothstep(0.0, 0.05, t) * smoothstep(1.0, 0.8, t);
    }
    p = drawn_in(p);
    // They flutter, more so when they fall.
    let turn = gust[0].x * (0.05 + own * 0.12) + own * 40.0 + still * (1.0 + own * 3.0);
    p.y += sin(turn * 0.7) * (0.8 + own * 1.6);
    p.x += cos(turn * 0.53) * (0.8 + own * 2.0);
    let ground = 0.14 + own * 0.1;
    if still > 0.0 {
        p.y -= still * (3.0 + own * 7.0);
    }
    let lies = p.y < ground;
    p.y = max(p.y, ground);
    let to_eye = eye - p;
    let away = length(to_eye);
    let pixel = away * 2.0 / (view.clip_from_view[1][1] * view.viewport.w);
    var out: Scrap;
    out.at = corner;
    out.streak = select(0.0, 1.0, kind == 1.0);
    if kind == 1.0 {
        // Along the way it goes, and never thinner than a pixel, but then fainter.
        let ahead = drawn_in(vec3(p.x, p.y, p.z)) - drawn_in(vec3(p.x, p.y, p.z + 1.0));
        let way = normalize(vec3(ahead.x, ahead.y, -1.0));
        let long = vert.uv_b.x * (0.4 + 0.6 * gust[0].y);
        let wide = vert.uv_b.y;
        let thick = max(wide, pixel * 0.7);
        p += way * corner.x * long + normalize(cross(way, to_eye)) * corner.y * thick;
        let light = 0.7 * gust[0].y * smoothstep(6.0, 26.0, away) * wide / thick;
        out.color = vec4(vec3(0.72, 0.74, 0.72) * light * show, 0.0);
    } else {
        // Turned about an axis of its own.
        let axis = normalize(vec3(own - 0.5, dice.x - 0.5, dice.z - 0.5) + 0.01);
        let a = normalize(cross(axis, vec3(0.3, 1.0, 0.2)));
        let b = cross(axis, a);
        var right = a * cos(turn) + axis * sin(turn);
        var up = b;
        if lies {
            right = vec3(cos(own * 40.0), 0.0, sin(own * 40.0));
            up = vec3(-right.z, 0.0, right.x);
        }
        // What would be smaller than a pixel is drawn that large, and fainter.
        // And right before the eye it never hides much.
        let size = min(vert.uv_b * show, vec2(away * 0.035));
        let drawn = max(size, vec2(pixel * 0.6));
        let cover = clamp(size.x * size.y / (drawn.x * drawn.y), 0.0, 1.0);
        p += right * corner.x * drawn.x + up * corner.y * drawn.y;
        let normal = normalize(cross(right, up));
        let lamp = normalize(vec3(-0.5, 0.66, 0.42));
        let light = 0.32 + 0.75 * abs(dot(normal, lamp));
        // As far off as other things it is as pale.
        let haze = 1.0 - exp(-away / 5000.0);
        let seen = mix(vert.color.rgb * light * 1.5, vec3(0.27, 0.36, 0.44), haze);
        out.color = vec4(seen, 1.0) * cover;
        if cover < 0.02 {
            p = eye;
        }
    }
    out.position = position_world_to_clip(p);
    return out;
}

@fragment
fn fragment(in: Scrap) -> @location(0) vec4<f32> {
    if in.streak > 0.5 {
        let along = 1.0 - in.at.x * in.at.x;
        return in.color * along * (1.0 - in.at.y * in.at.y);
    }
    return in.color;
}
