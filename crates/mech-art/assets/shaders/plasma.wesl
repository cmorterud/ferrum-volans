// Fire that streams along something: the drives' plumes, and the air that burns round whatever falls
// through it. It is drawn on hoses that are open to the camera from both sides, and only adds light.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Plasma {
    // Its color where it is hottest and where it thins out. The second w is how near to the eye it begins to go.
    hot: vec4<f32>,
    thin: vec4<f32>,
    // How many repeats of the grain go round it and along it, how many a second go by, and how soft its edges are.
    grain: vec4<f32>,
}

@group(3) @binding(0) var<uniform> plasma: Plasma;
@group(3) @binding(1) var threads: texture_2d<f32>;
@group(3) @binding(2) var threads_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // The tag is how strong it is, from 0 to 1.
    let force = f32(mesh_functions::get_tag(in.instance_index) & 1023u) / 1023.0;
    let to_eye = view.world_position - in.world_position.xyz;
    let far = length(to_eye);
    let facing = abs(dot(normalize(in.world_normal), to_eye / far));
    // x goes round it, and y from its front to its end.
    let at = in.uv;
    let run = globals.time * plasma.grain.z;
    let one = textureSample(threads, threads_sampler, vec2(at.x * plasma.grain.x, at.y * plasma.grain.y - run)).b;
    let two = textureSample(threads, threads_sampler, vec2(at.x * plasma.grain.x * 0.6 + 0.3, at.y * plasma.grain.y * 0.45 - run * 0.6)).b;
    // It frays more and more toward its end.
    // The graphics card may put y a hair past 1, and a root of less than nothing is no color at all.
    let whole = pow(max(1.0 - at.y, 0.0), 1.3) * smoothstep(0.0, 0.05, at.y);
    let body = clamp(whole * 1.35 + (one * 0.6 + two * 0.7 - 0.62) * (0.45 + at.y), 0.0, 1.4) * whole;
    let edge = pow(facing, plasma.grain.w);
    let strong = body * edge * force;
    // Right before the eye it would be all there is to see.
    let near = smoothstep(0.1, 1.0, far / plasma.thin.w);
    return vec4(mix(plasma.thin.rgb, plasma.hot.rgb, clamp(strong * 1.1, 0.0, 1.0)) * strong * near, 0.0);
}
