// Stars that a ship at full speed goes by, and the plumes of its engines: ribbons along z that turn
// to the camera. All of them are one mesh, moved here.

import bevy_pbr::render::forward_io::{Vertex, decompress_vertex};
import bevy_pbr::render::mesh_view_bindings::{view, globals};
import bevy_pbr::render::view_transformations::position_world_to_clip;

// x is how fast the stars go by, toward +z. y is how much dimmer they are than they could be, and z how far
// along the way what they go by has come. w is how high the middle of it all is.
@group(3) @binding(0) var<uniform> rush: vec4<f32>;

struct Ribbon {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) at: vec2<f32>,
    @location(2) @interpolate(flat) star: f32,
}

@vertex
fn vertex(v: Vertex) -> Ribbon {
    let vert = decompress_vertex(v, v.instance_index);
    let corner = vert.uv;
    let long = vert.uv_b.x;
    var wide = vert.uv_b.y;
    let star = vert.color.a;
    var p = vert.position;
    var glow = vert.color.rgb;
    if star > 0.5 {
        // It comes round again after 24 times its distance from the ship's middle.
        let off = length(p.xy);
        let turn = off * 24.0;
        let z = p.z + globals.time * rush.x - rush.z + turn * 0.5;
        p.z = z - floor(z / turn) * turn - turn * 0.5;
        // Gone before it gets so far ahead or astern that all of them would run together.
        let share = off / max(abs(p.z), 1.0);
        glow *= smoothstep(0.045, 0.14, share);
        // Blue ahead and red astern.
        glow *= mix(vec3(0.75, 0.95, 1.2), vec3(1.2, 0.85, 0.7), smoothstep(-2.0, 2.0, p.z / off));
        glow *= 1.0 - rush.y;
        p.z += rush.z - long * corner.y;
        p.y += rush.w;
    } else {
        p.z += long * corner.y;
        wide *= 1.0 + corner.y * 0.6;
    }
    let to_eye = view.world_position - p;
    let away = length(to_eye);
    // Never thinner than a pixel, but then fainter.
    let pixel = away * 2.0 / (view.clip_from_view[1][1] * view.viewport.w);
    let drawn = max(wide, pixel * 1.1);
    let side = normalize(cross(vec3(0.0, 0.0, 1.0), to_eye));
    p += side * corner.x * drawn;
    var out: Ribbon;
    out.position = position_world_to_clip(p);
    out.color = glow * (wide / drawn);
    out.at = corner;
    out.star = star;
    return out;
}

// No alpha: it only adds light.
@fragment
fn fragment(in: Ribbon) -> @location(0) vec4<f32> {
    let across = 1.0 - in.at.x * in.at.x;
    if in.star > 0.5 {
        // Bright at its head, and drawn out behind.
        let tail = (1.0 - in.at.y) * smoothstep(0.0, 0.04, in.at.y);
        return vec4(in.color * across * tail, 0.0);
    }
    let fade = pow(1.0 - in.at.y, 2.2);
    let flicker = 0.93 + 0.07 * sin(globals.time * 31.0 + in.at.y * 40.0);
    return vec4(in.color * across * across * fade * flicker, 0.0);
}
