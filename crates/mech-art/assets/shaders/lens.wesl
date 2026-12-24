// The last step of the picture, in which its light becomes colors, with what a fight does to the air. lens.rs says what
// there is of it and has the numbers.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import bevy_core_pipeline::tonemapping::{tone_mapping, screen_space_dither};
import bevy_render::view::View;
import bevy_render::maths::powsafe;

struct Lens {
    shocks: array<vec4<f32>, 2>,
    heats: array<vec4<f32>, 4>,
    rays: array<vec4<f32>, 2>,
    colors: array<vec4<f32>, 2>,
    going: vec4<f32>,
    up: vec4<f32>,
    keep: vec4<f32>,
    view: vec4<f32>,
    count: vec4<u32>,
}

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var picture: texture_2d<f32>;
@group(0) @binding(2) var smooth_sampler: sampler;
@group(0) @binding(3) var<uniform> lens: Lens;
@if(!RAYS)
@group(0) @binding(4) var rays_picture: texture_2d<f32>;

// How much of the texture is drawn to, on each side: the picture gets smaller when frames run late.
fn used() -> vec2<f32> {
    return view.viewport.zw / vec2<f32>(textureDimensions(picture));
}

// The light at a place of the picture, from 0 to 1.
fn light_at(place: vec2<f32>, share: vec2<f32>) -> vec4<f32> {
    let edge = 0.75 / view.viewport.zw;
    return textureSampleLevel(picture, smooth_sampler, clamp(place, edge, 1.0 - edge) * share, 0.0);
}

// Differs from each dot to the next so that few steps look like many.
fn uneven(at: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(floor(at), vec2(0.06711056, 0.00583715))));
}

@if(RAYS)
@fragment
fn rays(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let share = used();
    let place = in.uv / share;
    if max(place.x, place.y) > 1.02 {
        return vec4(0.0);
    }
    let tall = vec2(lens.view.z, 1.0);
    var sum = vec3(0.0);
    for (var i = 0u; i < lens.count.z; i++) {
        let ray = lens.rays[i];
        let color = lens.colors[i];
        let far = length((place - ray.xy) * tall) / ray.w;
        if far >= 1.0 {
            continue;
        }
        // Outward from where the light comes from, on the way to here, but only as far as its glow goes. What is dark there
        // leaves a gap all along the ray. Taken over the whole way, a small sun would be lost in the many dark steps.
        const STEPS: i32 = 20;
        let away = place - ray.xy;
        let long = length(away * tall);
        let step = away * min(0.3 * ray.w / max(long, 0.0001), 1.0) / f32(STEPS);
        var at = ray.xy + step * 0.5;
        var got = 0.0;
        var all_weights = 0.0;
        for (var n = 0; n < STEPS; n++) {
            let near = 1.0 - f32(n) / f32(STEPS);
            if all(at >= vec2(0.0)) && all(at <= vec2(1.0)) {
                let light = light_at(at, share).rgb;
                let bright = max(light.r, max(light.g, light.b));
                got += clamp(bright - color.w, 0.0, 2.0) * near;
            }
            all_weights += near;
            at += step;
        }
        let fades = (1.0 - far) * (1.0 - far);
        sum += color.rgb * got / all_weights * fades * ray.z;
    }
    return vec4(sum, 1.0);
}

@if(!RAYS)
// How far a ring of pressed air and the air over hot engines push the picture aside, and how much brighter it is there.
fn bent(place: vec2<f32>) -> vec3<f32> {
    let tall = vec2(lens.view.z, 1.0);
    var off = vec3(0.0);
    for (var i = 0u; i < lens.count.x; i++) {
        let shock = lens.shocks[i];
        let away = (place - shock.xy) * tall;
        let far = length(away);
        let thick = 0.1 * shock.z + 0.012;
        // From 1 at the front to 0 behind it, and at once to nothing ahead of it.
        let behind = (shock.z - far) / thick;
        let in_it = smoothstep(-0.1, 0.05, behind) * (1.0 - smoothstep(0.05, 1.0, behind));
        // The front gathers light in a thin line, and the thin air behind it is darker. Bent alone it can hardly be seen
        // where there is little to bend, as in front of the sky.
        let line = smoothstep(-0.1, 0.03, behind) * (1.0 - smoothstep(0.06, 0.3, behind));
        let dark = smoothstep(0.2, 0.5, behind) * (1.0 - smoothstep(0.6, 1.6, behind));
        let strong = min(shock.w * 45.0, 1.0);
        off += vec3(-away / max(far, 0.001) / tall * shock.w * in_it, (0.55 * line - 0.3 * dark) * strong);
    }
    let time = lens.view.w;
    for (var i = 0u; i < lens.count.y; i++) {
        let heat = lens.heats[i];
        let away = (place - heat.xy) * tall / heat.z;
        let left = max(1.0 - dot(away, away), 0.0);
        if left > 0.0 {
            let wave = vec2(
                sin(away.y * 17.0 + time * 31.0 + 2.0 * sin(away.x * 9.0 - time * 13.0)),
                sin(away.x * 14.0 - time * 23.0 + 2.0 * sin(away.y * 11.0 + time * 17.0)));
            off += vec3(wave * heat.w * left, 0.0);
        }
    }
    return off;
}

@if(!RAYS)
// From where to where whatever is at a place went while the shutter was open, as steps on the picture. The ground is
// where it is, and all else is taken to be a good way off.
fn smear(place: vec2<f32>) -> vec2<f32> {
    let flat = (place - 0.5) * vec2(2.0, -2.0);
    let ray = vec3(flat * lens.view.xy, -1.0);
    let down = -dot(ray, lens.up.xyz);
    let off = min(lens.going.w / max(down, 0.001), 170.0);
    let was = ray * off + lens.going.xyz * 0.5;
    let is = ray * off - lens.going.xyz * 0.5;
    if was.z > -1.0 || is.z > -1.0 {
        return vec2(0.0);
    }
    let gone = (is.xy / -is.z - was.xy / -was.z) / lens.view.xy * vec2(0.5, -0.5);
    // Nothing where one looks: ahead, and at the mech.
    let tall = vec2(lens.view.z, 1.0);
    let edge = smoothstep(0.22, 0.75, length((place - 0.5) * vec2(1.35, 1.0)) * 1.2);
    let mech = smoothstep(0.9, 1.8, length((place - lens.keep.xy) * tall / max(lens.keep.zw, vec2(0.001))));
    let all = gone * edge * mech;
    // No longer than an eighth of the picture.
    let long = length(all * tall);
    return all * min(1.0, 0.125 / max(long, 0.0001));
}

@if(!RAYS)
@fragment
fn finish(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let share = used();
    var place = in.uv / share;
    var gathered = 0.0;
    if lens.count.x + lens.count.y > 0u {
        let off = bent(place);
        place += off.xy;
        gathered = off.z;
    }
    var light = light_at(place, share);
    if lens.count.w > 0u {
        let gone = smear(place);
        // Less than two dots is nothing.
        if length(gone * view.viewport.zw) > 2.0 {
            const STEPS: i32 = 8;
            let start = uneven(in.position.xy) - 0.5;
            var sum = vec3(0.0);
            for (var n = 0; n < STEPS; n++) {
                let part = (f32(n) + 0.5 + start) / f32(STEPS) - 0.5;
                sum += light_at(place + gone * part, share).rgb;
            }
            light = vec4(sum / f32(STEPS), light.a);
        }
    }
    light = vec4(light.rgb * max(1.0 + gathered, 0.4) + max(gathered, 0.0) * 0.05, light.a);
    if lens.count.z > 0u {
        light += vec4(textureSampleLevel(rays_picture, smooth_sampler, in.uv, 0.0).rgb, 0.0);
    }
    var color = tone_mapping(light, view.color_grading).rgb;
@if(DEBAND_DITHER) {
    color = powsafe(color, 1.0 / 2.2);
    color = color + screen_space_dither(in.position.xy);
    color = powsafe(color, 2.2);
}
    return vec4(color, light.a);
}
