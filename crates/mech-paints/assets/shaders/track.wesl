// The light on a cargo track. Its marks go exactly as fast as whatever stands on it is carried.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::globals;

// Its color. w is how fast it goes to +z.
@group(3) @binding(0) var<uniform> light: vec4<f32>;

// From one mark to the next, in metres.
const APART: f32 = 25.0;

// Its color is light, and is added to what little the dark bed lets through.
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let way = sign(light.w);
    let x = abs(in.uv.x * 2.0 - 1.0);
    // Forward along the track, with the arrows' points in the middle.
    let s = (in.world_position.z * way - globals.time * abs(light.w)) / APART + x * 0.42;
    let soft = max(fwidth(s), 0.01);
    let part = fract(s);
    // Too far off to tell apart, the marks become an even glow.
    let clear = 1.0 - smoothstep(0.2, 0.6, soft);
    let mark = smoothstep(0.62 - soft, 0.62 + soft, part) * smoothstep(1.0, 0.96, part);
    let trail = part * part * 0.3;
    let arrows = mix(0.32, mark + trail, clear) * smoothstep(0.9, 0.82, x);
    // Every fourth one is brighter, which can be seen from the other end of the ship.
    let fourth = select(0.7, 1.5, fract(floor(s) / 4.0) < 0.2);
    let rail = smoothstep(0.05, 0.0, abs(x - 0.9)) * 1.1;
    return vec4(light.rgb * (arrows * mix(1.0, fourth, clear) + rail + 0.03), 0.8);
}
