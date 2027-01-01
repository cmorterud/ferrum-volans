// The storm over the snowed-in city. It turns round what drinks the city's heat, and glows over that. Once that is off, it tears
// open from there, with the end of a clear night behind it.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

// The color of the air and how far the clouds have been blown, the middle of the storm and how hot that glows, and how far it has
// torn open and how much of the morning is there.
@group(3) @binding(0) var<uniform> squall: array<vec4<f32>, 3>;
@group(3) @binding(1) var clouds: texture_2d<f32>;
@group(3) @binding(2) var clouds_sampler: sampler;
@group(3) @binding(3) var stars: texture_cube<f32>;
@group(3) @binding(4) var stars_sampler: sampler;

// How high the clouds are.
const HIGH: f32 = 620.0;

fn turned(p: vec2<f32>, a: f32) -> vec2<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec2(c * p.x - s * p.y, s * p.x + c * p.y);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    let air = squall[0].rgb;
    let up = max(d.y, 0.0);
    let middle = squall[1].xyz;
    // Where this line of sight meets the clouds, seen from under the middle of the storm.
    let at = view.world_position.xz + d.xz * (HIGH / max(d.y, 0.045)) - middle.xz;
    let out = length(at);
    // The nearer to the middle, the faster it goes round.
    let blown = squall[0].w;
    let wound = turned(at, 320.0 / (out + 260.0) * 2.6 - blown * 0.00042);
    let one = textureSampleLevel(clouds, clouds_sampler, wound / 1750.0 + 0.2, 1.0).r;
    let two = textureSampleLevel(clouds, clouds_sampler, wound.yx / 690.0 + vec2(blown * 0.00002, 0.0), 1.5).r;
    let thick = one * 0.62 + two * 0.38;

    // Low down there is nothing but what is in the air.
    let seen = smoothstep(0.03, 0.34, up);
    var color = mix(air, mix(air * 0.5, air * 1.34, thick), seen);
    // What is stolen glows in it.
    let hot = squall[1].w;
    let under = exp(-out / 330.0);
    color += vec3(1.0, 0.34, 0.09) * hot * (under * (0.12 + 0.75 * thick) * smoothstep(0.02, 0.2, up));
    let toward = normalize(middle + vec3(0.0, 60.0, 0.0) - view.world_position);
    let near = max(dot(d, toward), 0.0);
    color += vec3(0.75, 0.27, 0.09) * hot * (pow(near, 26.0) * 0.16 + pow(near, 6.0) * 0.035);

    let open = squall[2].x;
    if open > 0.0 {
        // The edge of the clouds runs out from the middle, and light falls on it from behind.
        let edge = out - open * 9000.0 + (thick - 0.5) * (260.0 + 900.0 * open);
        let clear = smoothstep(120.0, -160.0, edge) * smoothstep(0.0, 0.05, up + open * 0.05);
        let morning = squall[2].y;
        var behind = textureSampleLevel(stars, stars_sampler, vec3(d.x, d.y, -d.z), 0.0).rgb * 1.5 * (1.0 - 0.6 * morning);
        behind += mix(vec3(0.03, 0.055, 0.12), vec3(0.01, 0.02, 0.055), smoothstep(0.0, 0.6, up));
        let east = max(dot(normalize(vec3(d.x, 0.0, d.z) + vec3(0.0001)), normalize(vec3(0.35, 0.0, -1.0))), 0.0);
        behind += (vec3(1.0, 0.42, 0.16) * exp(-up * 9.0) + vec3(0.34, 0.16, 0.2) * exp(-up * 3.4)) * (0.16 + 0.84 * east * east) * morning;
        // Curtains of light, far up.
        let fold = textureSampleLevel(clouds, clouds_sampler, vec2(d.x / (d.y + 0.35) * 0.34 + globals.time * 0.004, 0.37), 2.0).r;
        let hem = up - 0.3 - 0.2 * fold;
        behind += (vec3(0.05, 0.42, 0.26) * exp(-max(hem, 0.0) * 9.0) + vec3(0.16, 0.06, 0.3) * exp(-max(hem, 0.0) * 4.0)) * smoothstep(-0.03, 0.02, hem) * (0.1 + 0.5 * fold) * (1.0 - 0.5 * morning);
        color = mix(color, behind, clear);
        color += vec3(1.0, 0.62, 0.34) * smoothstep(300.0, 0.0, abs(edge)) * seen * (0.07 + 0.2 * morning) * thick;
    }
    return vec4(color, 1.0);
}
