// The shield round the bunker: a skin of frost, with the city's heat running up it in threads. What there is to hit is part of
// it: a bare patch, an eye, or the place that a light comes from. Each can be read from a street away, by its shape and by its
// brightness, and not by its color alone.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

struct Shield {
    ball: vec4<f32>,
    mark: vec4<f32>,
    state: vec4<f32>,
    life: vec4<f32>,
    scars: array<vec4<f32>, 3>,
    fed: vec4<f32>,
}

@group(3) @binding(0) var<uniform> shield: Shield;
@group(3) @binding(1) var threads: texture_2d<f32>;
@group(3) @binding(2) var threads_sampler: sampler;
@group(3) @binding(3) var frost: texture_2d<f32>;
@group(3) @binding(4) var frost_sampler: sampler;

const PATCH: f32 = 1.0;
const EYE: f32 = 2.0;
const LIGHT: f32 = 3.0;
const HOT = vec3<f32>(1.0, 0.36, 0.07);
const COLD = vec3<f32>(0.34, 0.66, 0.9);

// A place on it as seen from right in front of `way`: across, up, and how far off along the skin in metres.
fn around(q: vec3<f32>, way: vec3<f32>, radius: f32) -> vec3<f32> {
    let right = normalize(cross(vec3(0.0, 1.0, 0.0), way) + vec3(0.0001, 0.0, 0.0));
    let up = cross(way, right);
    let flat = vec2(dot(q, right), dot(q, up));
    let far = acos(clamp(dot(q, way), -1.0, 1.0)) * radius;
    return vec3(flat / max(length(flat), 0.0001) * far, far);
}

// Lines that run out from the middle of a hit, each in its own way.
fn cracked(at: vec3<f32>, since: f32, reach: f32) -> f32 {
    let grown = reach * (1.0 - exp(-since * 5.0));
    let round = atan2(at.y, at.x);
    let bent = round + sin(at.z * 0.35) * 0.1 + sin(at.z * 0.13 + 2.0) * 0.16;
    var line = 0.0;
    for (var i = 0; i < 2; i++) {
        let count = 7.0 + f32(i) * 6.0;
        let part = bent / 6.2831853 * count + f32(i) * 0.37;
        let which = floor(part);
        let own = fract(which * 0.618 + 0.21);
        let off = abs(fract(part) - 0.5) / count * 6.2831853 * at.z;
        let long = grown * (0.35 + 0.65 * own) * (1.0 - 0.45 * f32(i));
        line = max(line, smoothstep(1.1 - 0.4 * f32(i), 0.12, off) * smoothstep(long, long * 0.6, at.z));
    }
    // And rings that join them.
    let rings = abs(fract(at.z / 7.5 + sin(round * 5.0) * 0.14) - 0.5) * 7.5;
    line = max(line, smoothstep(0.55, 0.1, rings) * smoothstep(grown * 0.62, grown * 0.3, at.z) * 0.7);
    return line;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> @location(0) vec4<f32> {
    let p = in.world_position.xyz;
    let radius = shield.ball.w;
    let q = normalize(p - shield.ball.xyz);
    let v = normalize(view.world_position - p);
    let facing = abs(dot(q, v));
    let t = shield.life.x;
    let breath = shield.life.y;
    let gone = shield.life.w;

    let turn = atan2(q.x, q.z) / 6.2831853;
    let high = asin(clamp(q.y, -1.0, 1.0)) * radius;
    // Frost grows over it from the ground. There is a line behind it where the two ends of the picture meet, so they are mixed.
    let seam = smoothstep(0.46, 0.5, abs(turn));
    let fern_a = textureSampleLevel(frost, frost_sampler, vec2(turn * 6.0, high / 84.0), 0.5);
    let fern_b = textureSampleLevel(frost, frost_sampler, vec2(0.37, high / 84.0), 2.0);
    let fern = mix(fern_a, fern_b, seam);
    // The heat goes up in threads, faster while it breathes in.
    let run = high / 120.0 - t * 0.16;
    let warp = fern.b * 0.05;
    let thread_a = textureSampleLevel(threads, threads_sampler, vec2(turn * 10.0 + warp, run), 0.0);
    let thread_b = textureSampleLevel(threads, threads_sampler, vec2(turn * 23.0 - warp, run * 1.7 + 0.4), 0.0);
    let threaded = pow(clamp(thread_a.r * 0.6 + thread_b.g * 0.5, 0.0, 1.0), 4.0) * (1.0 - seam);
    let low = exp(-high / 34.0);

    let rim = pow(1.0 - facing, 2.6);
    let veins = smoothstep(0.35, 0.95, fern.g);
    var light = COLD * (0.035 + 0.5 * rim + 0.16 * veins * (0.4 + rim)) * (0.7 + 0.5 * breath);
    var solid = 0.1 + 0.34 * rim + 0.1 * smoothstep(0.3, 0.8, fern.r);
    light += HOT * threaded * (0.5 + 1.1 * low + 0.7 * breath) * (0.55 + 0.45 * rim);
    light += HOT * low * (0.1 + 0.22 * rim);

    let kind = shield.state.x;
    let ripe = shield.state.y;
    let open = shield.state.z;
    let since = shield.state.w;
    let reach = shield.mark.w;
    if kind > 0.5 && dot(q, shield.mark.xyz) > 0.3 {
        let at = around(q, shield.mark.xyz, radius);
        let far = at.z;
        let comes = smoothstep(0.0, 0.35, since);
        if kind == PATCH {
            // Nothing grows here. The heat pours in, and everything round it runs toward it.
            let wob = (fern.b - 0.5) * 3.0;
            let bare = smoothstep(reach + 1.0, reach - 2.2, far + wob);
            let pour = textureSampleLevel(threads, threads_sampler, vec2(atan2(at.y, at.x) / 6.2831853 * 3.0, far / 30.0 + t * 0.55), 0.0);
            let core = exp(-far * far / (reach * reach * 0.34));
            light = mix(light, HOT * (0.55 + 2.4 * core + 2.2 * pow(pour.r, 2.5)) + vec3(1.0, 0.75, 0.4) * core * core * 2.2, bare * comes);
            solid = mix(solid, 0.75, bare * comes);
            let hem = smoothstep(2.0, 0.2, abs(far + wob - reach));
            light += vec3(1.0, 0.62, 0.3) * hem * (1.1 + 0.5 * sin(t * 9.0)) * comes;
            let pull = smoothstep(reach * 3.4, reach, far) * (1.0 - bare);
            light += HOT * pow(pour.g, 3.0) * pull * 1.3 * comes;
        } else if kind == EYE {
            // Two lids. While they are shut a ring draws in on them, and when it is there they open.
            let gape = reach * mix(0.1, 0.92, open);
            let lid = gape * sqrt(max(1.0 - pow(abs(at.x) / (reach * 1.35), 2.0), 0.0));
            let inside = smoothstep(0.7, -0.7, abs(at.y) - lid) * step(abs(at.x), reach * 1.35);
            let pupil = exp(-far * far / (reach * reach * 0.16));
            let ball = mix(vec3(0.3, 0.05, 0.02), vec3(1.0, 0.55, 0.2) * 2.6 + vec3(1.0, 0.95, 0.85) * pupil * 7.0, open);
            light = mix(light, ball, inside * comes);
            solid = mix(solid, 0.92, inside * comes);
            // The lids themselves are thick ice, so that it can be found while it is shut.
            let lids = smoothstep(reach * 1.5, reach * 1.2, length(at.xy * vec2(0.9, 1.25))) * (1.0 - inside);
            let folds = smoothstep(0.55, 0.9, abs(sin((abs(at.y) - lid) * 0.85)));
            light = mix(light, COLD * (0.16 + 0.42 * folds), lids * 0.85 * comes);
            solid = mix(solid, 0.9, lids * comes);
            light += HOT * 1.4 * smoothstep(1.1, 0.2, abs(abs(at.y) - lid)) * step(abs(at.x), reach * 1.35) * (0.5 + open) * comes;
            let draws = mix(reach * 4.6, reach * 1.45, ripe);
            let ring = smoothstep(1.3 + 1.2 * (1.0 - ripe), 0.15, abs(far - draws)) * (1.0 - open);
            light += mix(COLD, vec3(1.0, 0.85, 0.6), ripe) * ring * (0.5 + 2.6 * ripe * ripe) * smoothstep(0.02, 0.12, ripe);
            light += vec3(1.0, 0.6, 0.28) * open * exp(-max(far - reach, 0.0) / 9.0) * 1.3 * (1.0 - inside);
        } else {
            // What the light comes from: a lens, white once it stands still, with four marks that close in on it.
            let lens = exp(-far * far / (reach * reach * 0.3));
            let bright = mix(0.8, 1.0, ripe) * (1.0 + 2.2 * open);
            light += vec3(1.0, 0.93, 0.8) * lens * bright * 2.2 * comes;
            solid = mix(solid, 0.85, lens * comes);
            let draws = mix(reach * 3.8, reach * 1.25, ripe);
            let round = fract(atan2(at.y, at.x) / 6.2831853 * 4.0 + 0.5);
            let arc = smoothstep(0.34, 0.26, abs(round - 0.5)) ;
            let ring = smoothstep(1.5, 0.3, abs(far - draws)) * max(arc, open);
            light += mix(COLD, vec3(1.0, 0.42, 0.12), max(open, ripe * 0.5)) * ring * (0.8 + 1.8 * ripe + 2.4 * open) * comes;
        }
    }

    // What the shots have done to it so far stays.
    for (var i = 0; i < 3; i++) {
        let scar = shield.scars[i];
        if scar.w < 0.0 { continue; }
        let at = around(q, scar.xyz, radius);
        if at.z > radius * 1.7 { continue; }
        let lines = cracked(at, scar.w, 46.0 + 16.0 * f32(i));
        let fresh = exp(-scar.w * 1.7);
        light += (HOT * 1.5 + vec3(1.0, 0.8, 0.55) * 4.0 * fresh) * lines;
        solid = max(solid, lines * 0.8);
        let core = exp(-at.z * at.z / 46.0);
        light += vec3(1.0, 0.52, 0.18) * core * (1.1 + 7.0 * fresh);
        // A wave goes over all of it.
        let wave = exp(-pow((at.z - scar.w * 210.0) / 7.0, 2.0)) * exp(-scar.w * 2.4);
        light += vec3(0.95, 0.9, 0.85) * wave * 2.0;
    }
    if shield.fed.w >= 0.0 && shield.fed.w < 1.2 {
        // It drinks what hit it: rings that draw together where that was.
        let at = around(q, shield.fed.xyz, radius);
        let draws = 34.0 * (1.0 - shield.fed.w / 1.2);
        light += COLD * 2.4 * smoothstep(2.4, 0.3, abs(at.z - draws)) * (1.0 - shield.fed.w / 1.2);
        light += COLD * 1.3 * exp(-at.z / 9.0) * exp(-shield.fed.w * 4.0);
    }
    light *= 1.0 + 0.9 * shield.life.z;

    if gone > 0.0 {
        // In the end it breaks from the last of them outward, and every edge of it burns.
        let at = around(q, shield.scars[2].xyz, radius);
        let when = at.z / (radius * 3.2) * 0.62 + (1.0 - fern.r) * 0.24 + fern.g * 0.1;
        let front = gone * 1.15 - when;
        let left = smoothstep(0.025, 0.0, front);
        light = light * left + (HOT * 2.5 + vec3(1.0, 0.8, 0.5) * 1.5) * smoothstep(-0.07, 0.0, front) * left;
        solid *= left;
    }
    // Inside of it is the far half, which is seen through the near one.
    let share = select(0.45, 1.0, is_front);
    return vec4(light * share, clamp(solid, 0.0, 0.95) * share);
}
