// The air that something tears open as it falls: flames in tongues that are ripped off it and streak away behind.
// It is drawn on hoses round what falls, open to the camera from both sides, and only adds light.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Wake {
    // Its color where it is hottest and where it thins out. The first w is how much brighter it is where the eye
    // looks along it, and the second how near to the eye it begins to go.
    hot: vec4<f32>,
    thin: vec4<f32>,
    // How many repeats of the grain go round it and along it, how many a second go by, and how torn it is.
    grain: vec4<f32>,
    // x is how much it glows at its front, where it meets the air. y is how hollow it is: at 1 it is only seen at
    // its rims, and not in front of what it goes round. z is over how much of its length it sets in, and w how softly
    // its rims end. A large one far off needs some of that, or it has an outline of dots.
    front: vec4<f32>,
}

@group(3) @binding(0) var<uniform> wake: Wake;
@group(3) @binding(1) var threads: texture_2d<f32>;
@group(3) @binding(2) var threads_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // The tag is how strong it is, from 0 to 1.
    let force = f32(mesh_functions::get_tag(in.instance_index) & 1023u) / 1023.0;
    let to_eye = view.world_position - in.world_position.xyz;
    let far = length(to_eye);
    let facing = min(abs(dot(normalize(in.world_normal), to_eye / far)), 1.0);
    // x goes round it, and y from its front to its end. Right at the end y can come out a little over 1, and what isn't
    // a number after that was an outline of dots.
    let at = vec2(in.uv.x, clamp(in.uv.y, 0.0, 1.0));
    let run = globals.time * wake.grain.z;
    // Broad tongues, from a coarser copy of the picture, with fine threads in them.
    let one = textureSampleBias(threads, threads_sampler, vec2(at.x * wake.grain.x, at.y * wake.grain.y - run), 2.6).b;
    let two = textureSample(threads, threads_sampler, vec2(at.x * wake.grain.x * 2.0 + 0.37, at.y * wake.grain.y * 1.6 - run * 1.7)).b;
    // The further from its front, the fewer of its tongues are left, and the thinner. A weak one is torn more.
    let left = at.y + (1.0 - force) * 0.35;
    let tongue = clamp(((one - 0.5) * 1.9 + 0.5 + (two - 0.5) * 0.7 - 0.02 - left * wake.grain.w) * 2.1, 0.0, 1.3);
    // White where it meets the air, before anything is torn.
    let front = wake.front.x * exp(-at.y * 11.0) * smoothstep(0.0, 0.035, at.y);
    let along = pow(max(1.0 - at.y, 0.0), 1.2) * smoothstep(0.0, max(wake.front.z, 0.001), at.y);
    let hollow = mix(1.0, 1.5 * pow(1.0 - facing, 1.6), wake.front.y);
    let rim = hollow * (1.0 + wake.hot.w * pow(1.0 - facing, 3.0)) * smoothstep(wake.front.w * 0.5, 0.16 + wake.front.w, facing);
    let strong = (tongue * along + front * smoothstep(0.3, 0.75, one)) * rim * force;
    let near = smoothstep(0.1, 1.0, far / wake.thin.w);
    let color = mix(wake.thin.rgb, wake.hot.rgb, smoothstep(0.35, 1.2, strong));
    return vec4(color * min(strong, 1.3) * near, 0.0);
}
