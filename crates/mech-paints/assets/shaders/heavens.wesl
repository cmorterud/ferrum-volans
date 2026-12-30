// The whole sky of a place, worked out for each pixel that nothing stands in front of.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Heavens {
    // Toward the sun. w is which sky it is: 2 is one without any air.
    sun: vec4<f32>,
    // Toward the giant's middle. w is the sine of half its width.
    giant: vec4<f32>,
    // The axis it turns and its rings lie round. w turns it to the side that faces us.
    axis: vec4<f32>,
}

@group(3) @binding(0) var<uniform> sky: Heavens;
@group(3) @binding(1) var stars: texture_cube<f32>;
@group(3) @binding(2) var stars_sampler: sampler;
@group(3) @binding(3) var giant: texture_2d<f32>;
@group(3) @binding(4) var giant_sampler: sampler;
@group(3) @binding(5) var rings: texture_2d<f32>;
@group(3) @binding(6) var rings_sampler: sampler;

const PI = 3.14159265;
// Where the rings begin and end, in the giant's own radius.
const INNER = 1.32;
const OUTER = 2.45;

fn ring_at(r: f32) -> vec4<f32> {
    let x = (r - INNER) / (OUTER - INNER);
    if x < 0.0 || x > 1.0 { return vec4(0.0); }
    return textureSampleLevel(rings, rings_sampler, vec2(x, 0.5), 0.0);
}

fn ringed_giant(d: vec3<f32>, behind: vec3<f32>) -> vec3<f32> {
    let s = sky.sun.xyz;
    let n = sky.axis.xyz;
    let c = sky.giant.xyz;
    let r = sky.giant.w;
    var color = behind;
    let b = dot(d, c);
    let gap = r * r - (1.0 - b * b);
    var ball = 1e9;
    if gap > 0.0 && b > 0.0 {
        ball = b - sqrt(gap);
        let q = (d * ball - c) / r;
        let side = normalize(cross(n, vec3(0.0, 0.0, 1.0)));
        let ahead = cross(side, n);
        let lon = atan2(dot(q, ahead), dot(q, side)) / (2.0 * PI) + sky.axis.w;
        let lat = 0.5 - asin(clamp(dot(q, n), -1.0, 1.0)) / PI;
        var c0 = textureSampleLevel(giant, giant_sampler, vec2(lon, lat), 0.0).rgb;
        c0 = pow(c0, vec3(1.7)) * vec3(1.16, 1.0, 0.9);
        let lit = dot(q, s);
        let facing = dot(q, -d);
        var day = smoothstep(-0.08, 0.75, lit);
        // The rings' shadow falls across it.
        let along = dot(q, n) / dot(s, n);
        if along < 0.0 {
            day *= 1.0 - 0.8 * ring_at(length(q - s * along)).a;
        }
        let warm = mix(vec3(1.0, 0.55, 0.36), vec3(1.0), smoothstep(0.0, 0.45, lit));
        c0 = c0 * day * warm * (0.45 + 0.55 * smoothstep(0.0, 0.55, facing)) * 1.75;
        // Haze along the lit edge.
        c0 += vec3(0.42, 0.5, 0.62) * pow(1.0 - clamp(facing, 0.0, 1.0), 3.5) * day * 0.55;
        c0 += vec3(0.006, 0.008, 0.014);
        color = mix(color, c0, smoothstep(0.0, 0.0016, gap));
    }
    let t = dot(c, n) / dot(d, n);
    if t > 0.0 {
        let q = (d * t - c) / r;
        let ring = ring_at(length(q));
        // In the giant's shadow it is dark.
        let back = dot(q, s);
        let off = length(q - s * back);
        let shade = select(1.0, smoothstep(0.96, 1.03, off), back < 0.0);
        // Seen against the light the ice in it glows, and with the light it shines.
        let glow = 0.75 + 0.5 * pow(max(dot(d, s), 0.0), 3.0);
        let front = select(1.0, 0.0, t > ball);
        color = mix(color, ring.rgb * vec3(1.0, 0.95, 0.88) * shade * glow, ring.a * front * 0.94);
    }
    return color;
}

fn moon(d: vec3<f32>, c: vec3<f32>, r: f32, tone: vec3<f32>, behind: vec3<f32>) -> vec3<f32> {
    let b = dot(d, c);
    let gap = r * r - (1.0 - b * b);
    if gap <= 0.0 || b < 0.0 { return behind; }
    let q = (d * (b - sqrt(gap)) - c) / r;
    let spots = textureSampleLevel(giant, giant_sampler, q.zy * 0.13 + 0.4, 1.0).g;
    let lit = clamp(dot(q, sky.sun.xyz), 0.0, 1.0);
    return mix(behind, tone * (0.5 + spots * 0.8) * lit + 0.002, smoothstep(0.0, 0.00004, gap));
}

fn sun_disc(d: vec3<f32>, size: f32) -> vec3<f32> {
    let a = acos(clamp(dot(d, sky.sun.xyz), -1.0, 1.0));
    return vec3(1.0, 0.95, 0.86) * (smoothstep(size, size * 0.8, a) + 0.3 * exp(-a * 26.0) + 0.08 * exp(-a * 6.0));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    var color = textureSampleLevel(stars, stars_sampler, vec3(d.x, d.y, -d.z), 0.0).rgb * 1.1;
    color += sun_disc(d, 0.011);
    color = ringed_giant(d, color);
    color = moon(d, normalize(vec3(-0.34, 0.46, -1.0)), 0.021, vec3(0.8, 0.72, 0.62), color);
    color = moon(d, normalize(vec3(-0.1, 0.3, -1.0)), 0.009, vec3(0.75, 0.8, 0.86), color);
    // Ice crystals in what little air there is, low over the ground.
    color += vec3(0.05, 0.085, 0.115) * exp(-max(d.y, 0.0) * 15.0) * step(sky.sun.w, 1.5);
    return vec4(color, 1.0);
}
