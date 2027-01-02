// What drifts in the water. All of it is one mesh whose corners only hold dice, as in flurry.wesl: each speck is put somewhere in a box
// round whoever looks, and comes in at one side when it leaves at the other. It is only seen where a light falls on it, and some of
// it lights up by itself where something stirs the water.

import bevy_pbr::render::forward_io::{Vertex, decompress_vertex};
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import mech_art::shaders::undersea::LIFE;

struct Motes {
    // How far the water has carried them, and seconds.
    drift: vec4<f32>,
    // How the eye moves, in metres a second, and how bright it is without any lamp.
    passes: vec4<f32>,
    // Up to three lamps: where each is, and how far it reaches. And which way it shines, and the cosine of half its angle.
    lamps: array<vec4<f32>, 3>,
    ways: array<vec4<f32>, 3>,
    // Where something stirs the water, and how far round.
    stirs: array<vec4<f32>, 6>,
}

@group(3) @binding(0) var<uniform> motes: Motes;

struct Mote {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) at: vec2<f32>,
}

@vertex
fn vertex(v: Vertex) -> Mote {
    let vert = decompress_vertex(v, v.instance_index);
    let dice = vert.position;
    // 0 for a speck, 1 for a large soft one near the eye, 2 for what lives.
    let kind = floor(vert.uv.x / 2.0);
    let corner = vec2(vert.uv.x - 2.0 * kind, vert.uv.y);
    let eye = view.world_position;
    let now = motes.drift.w;
    let own = fract(dice.x * 37.0 + dice.y * 91.0 + dice.z * 53.0);
    let wide = select(select(vec3(120.0, 80.0, 120.0), vec3(24.0, 16.0, 24.0), kind == 1.0), vec3(260.0, 120.0, 260.0), kind == 2.0);
    let whirl = vec3(sin(now * 0.21 + own * 40.0), cos(now * 0.17 + own * 70.0), cos(now * 0.19 + own * 55.0)) * 1.8;
    let off = dice * wide + motes.drift.xyz * (0.6 + 0.8 * own) + whirl - eye;
    let p0 = eye + off - (floor(off / wide) + 0.5) * wide;
    let way = p0 - eye;
    let far = length(way);
    let ahead = way / max(far, 0.01);
    let round = abs(way) / (wide * 0.5);
    let edge = smoothstep(1.0, 0.7, max(round.x, max(round.y, round.z))) * smoothstep(0.5, 2.2, far);

    var light = vec3(motes.passes.w) * vec3(0.35, 0.85, 1.0);
    for (var index = 0; index < 3; index++) {
        let lamp = motes.lamps[index];
        if lamp.w <= 0.0 { continue; }
        let to = p0 - lamp.xyz;
        let away = length(to);
        let cone = smoothstep(motes.ways[index].w, mix(motes.ways[index].w, 1.0, 0.6), dot(to / max(away, 0.1), motes.ways[index].xyz));
        light += vec3(0.75, 0.95, 1.0) * cone * exp(-away / (lamp.w * 0.34)) * 1.5;
    }
    var size = select(0.045 + 0.075 * own * own, 0.14 + 0.2 * own, kind == 1.0);
    var show = select(0.9, 0.13, kind == 1.0);
    if kind == 2.0 {
        var lit = 0.0;
        for (var index = 0; index < 6; index++) {
            let stir = motes.stirs[index];
            if stir.w > 0.0 { lit = max(lit, smoothstep(stir.w, stir.w * 0.35, distance(p0, stir.xyz))); }
        }
        light = LIFE * 5.0 * lit * (0.5 + 0.5 * sin(now * (3.0 + 4.0 * own) + own * 60.0));
        size = 0.06 + 0.12 * own * own;
        show = 1.0;
    }
    let passes = motes.passes.xyz * 0.016;
    let across = passes - ahead * dot(passes, ahead);
    let fast = length(across);
    let least = far * 0.0011;
    let thin = min(size / least, 1.0);
    size = max(size, least);
    let along = select(normalize(cross(ahead, vec3(0.31, 0.9, 0.2))), across / max(fast, 0.0001), fast > 0.002);
    let long = size + min(fast * 0.5, 1.6);
    let side = normalize(cross(along, ahead));
    let p = p0 + along * (corner.x * 2.0 - 1.0) * long + side * (corner.y * 2.0 - 1.0) * size;
    // The water takes it with distance, like everything else.
    let bright = light * edge * show * thin * mix(1.0, 0.5, min(fast, 1.0)) * exp(-far * 0.008);

    var out: Mote;
    out.position = position_world_to_clip(p);
    if max(bright.r, max(bright.g, bright.b)) <= 0.004 { out.position = vec4(2.0, 2.0, 2.0, 1.0); }
    out.color = vec4(bright, 0.0);
    out.at = corner * 2.0 - 1.0;
    return out;
}

@fragment
fn fragment(in: Mote) -> @location(0) vec4<f32> {
    let edge = clamp(1.0 - dot(in.at, in.at), 0.0, 1.0);
    return vec4(in.color.rgb * edge * edge, 0.0);
}
