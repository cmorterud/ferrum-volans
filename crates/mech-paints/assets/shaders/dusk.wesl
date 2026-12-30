// The sky over the glacier: a sun that never quite sets, the dark rising opposite it, thin cloud lit from
// below, and curtains of aurora. Worked out for each pixel that nothing stands in front of.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

// Toward the sun.
@group(3) @binding(0) var<uniform> sun: vec4<f32>;
@group(3) @binding(1) var stars: texture_cube<f32>;
@group(3) @binding(2) var stars_sampler: sampler;
@group(3) @binding(3) var billows: texture_2d<f32>;
@group(3) @binding(4) var billows_sampler: sampler;

fn billow(p: vec2<f32>) -> f32 {
    return textureSampleLevel(billows, billows_sampler, p, 0.0).r;
}

// Curtains: folds along a line, seen from below through several heights.
fn aurora(d: vec3<f32>) -> vec3<f32> {
    const LAYERS = 14;
    if d.y < 0.03 { return vec3(0.0); }
    let t = globals.time;
    var sum = vec3(0.0);
    for (var i = 0; i < LAYERS; i++) {
        let high = f32(i) / f32(LAYERS);
        let p = d.xz / (d.y + 0.1) * (1.0 + high * 0.34);
        // The folds wander, and the light runs along them.
        let bend = (billow(p * 0.045 + vec2(t * 0.0011, 0.13)) - 0.5) * 2.6 + (billow(p * 0.13 + vec2(0.4, t * 0.0023)) - 0.5) * 0.7;
        let across = p.y * 0.42 + p.x * 0.16 + bend;
        let fold = abs(fract(across) - 0.5) * 2.0;
        let line = pow(1.0 - fold, 7.0);
        let run = smoothstep(0.35, 0.75, billow(vec2(p.x * 0.09 - t * 0.004, floor(across) * 0.37 + 0.2)));
        let rays = 0.55 + 0.9 * billow(vec2(p.x * 0.8 + bend * 0.6, 0.5 + t * 0.006));
        let color = mix(vec3(0.09, 0.95, 0.46), vec3(0.42, 0.16, 0.85), smoothstep(0.25, 1.0, high));
        // Bright at its lower edge, and fading upward.
        sum += color * line * run * rays * exp(-high * 2.3);
    }
    // Lost in the light on the sun's side.
    let away = smoothstep(0.75, -0.35, dot(normalize(d.xz), normalize(sun.xz)));
    return sum * 0.2 * smoothstep(0.03, 0.26, d.y) * (0.12 + 0.88 * away);
}

fn air(d: vec3<f32>) -> vec3<f32> {
    let toward = dot(normalize(d.xz + vec2(1e-5)), normalize(sun.xz)) * 0.5 + 0.5;
    let up = max(d.y, 0.0);
    let zenith = vec3(0.012, 0.03, 0.088);
    let middle = mix(vec3(0.035, 0.075, 0.18), vec3(0.17, 0.17, 0.24), toward * toward);
    // Opposite the sun the world's own shadow stands on the horizon, with a rose band over it.
    let rose = mix(vec3(0.075, 0.105, 0.19), vec3(0.25, 0.17, 0.235), smoothstep(0.0, 0.11, up) * smoothstep(0.34, 0.12, up));
    let gold = mix(vec3(0.95, 0.38, 0.13), vec3(0.62, 0.36, 0.27), smoothstep(0.0, 0.16, up));
    let low = mix(rose, gold, smoothstep(0.45, 1.0, toward));
    var color = mix(low, middle, smoothstep(0.02, 0.32, up));
    return mix(color, zenith, smoothstep(0.2, 0.85, up));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    var color = air(d);
    let a = acos(clamp(dot(d, sun.xyz), -1.0, 1.0));
    let dark = smoothstep(0.3, 0.02, max(color.r, max(color.g, color.b)));
    color += textureSampleLevel(stars, stars_sampler, vec3(d.x, d.y, -d.z), 0.0).rgb * dark * 0.8;
    color += aurora(d);
    // Long thin cloud, that the light comes to from below.
    if d.y > 0.0 {
        let p = d.xz / (d.y + 0.09);
        let q = vec2(p.x * 0.05 - p.y * 0.02, p.y * 0.13 + p.x * 0.03) + globals.time * 0.0006;
        let streak = billow(q) * 0.62 + billow(q * 3.1 + 0.4) * 0.38;
        let cover = smoothstep(0.5, 0.82, streak) * smoothstep(0.02, 0.1, d.y) * smoothstep(0.62, 0.2, d.y);
        let warm = exp(-a * 1.5);
        color = mix(color, mix(vec3(0.075, 0.075, 0.13), vec3(1.15, 0.5, 0.24), warm), cover * 0.72);
    }
    color += vec3(1.0, 0.74, 0.46) * (smoothstep(0.024, 0.02, a) * 5.0 + 0.5 * exp(-a * 17.0) + 0.16 * exp(-a * 4.5));
    // Haze low over the ice.
    color = mix(color, vec3(0.13, 0.15, 0.22) + vec3(0.6, 0.27, 0.1) * exp(-a * 2.4), exp(-max(d.y, 0.0) * 26.0) * 0.6);
    return vec4(color, 1.0);
}
