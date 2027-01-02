// What a place lays on things: snow, ash, sand, water that runs off, and frost. Mechs carry it along on their armor, and the
// ground has it until a blast or a jet clears it away. mantle.rs has the other end, and keeps how much there is of it where.
//
// All of that comes in one picture. Its first rows are a list, like those of the scars: what the place lays, and then one
// dot for each part of each mech. Below them is a map of the ground.

import mech_art::shaders::coats::{cloud, noise};
import mech_art::shaders::scars::noise2;
import mech_art::shaders::undersea::{RINGS, ROCKS, hides, ring_on};
@if(BINDLESS)
import bevy_render::bindless::bindless_textures_2d;
@if(BINDLESS)
import mech_art::shaders::scars::kept;
@else
import mech_art::shaders::scars::mantle;

// These match mantle.rs.
const HEAD: i32 = 8;
const PARTS: i32 = 1;

fn dot_at(slot: u32, at: vec2<i32>) -> vec4<f32> {
    @if(BINDLESS)
    return textureLoad(bindless_textures_2d[kept[slot].mantle], at, 0);
    @else
    return textureLoad(mantle, at, 0);
}

// Four numbers of the list, a dot to each.
fn told(slot: u32, which: i32) -> vec4<f32> {
    return four(slot, vec2(which * 4, 0));
}

fn four(slot: u32, at: vec2<i32>) -> vec4<f32> {
    return bitcast<vec4<f32>>(vec4(
        pack4x8unorm(dot_at(slot, at)), pack4x8unorm(dot_at(slot, at + vec2(1, 0))),
        pack4x8unorm(dot_at(slot, at + vec2(2, 0))), pack4x8unorm(dot_at(slot, at + vec2(3, 0)))));
}

// What a part of a mech carries: how much lies on it, how wet it is, how much frost is on it, and how much of it still glows.
fn on_part(slot: u32, part: u32) -> vec4<f32> {
    return dot_at(slot, vec2(i32(part), PARTS));
}

// What goes on in the water round it, if this is a place on the floor of a sea: the light of a sonar as it runs over it.
// A picture out of the long list of them must be read where it is taken from, as above. Handed on to a function, as undersea.wesl
// does with one that stands alone, it crashed NVIDIA's driver while the game loaded.
fn in_the_water(slot: u32, p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    // These rows are where `told` in undersea.wesl finds them.
    let state = four(slot, vec2(12, 2));
    var all = vec3(0.0);
    for (var index = 0; index < RINGS; index++) {
        let ring = four(slot, vec2(4 + index * 4, 2));
        let light = ring_on(ring, select(state.zw, state.xy, index == 0), p, n);
        if light.y <= 0.0 { continue; }
        var open = 1.0;
        for (var rock = 0; rock < ROCKS; rock++) {
            if hides(four(slot, vec2(rock * 8, 3)).xyz, four(slot, vec2(rock * 8 + 4, 3)).xyz, p, ring.xyz - p) {
                open = 0.0;
                break;
            }
        }
        all += light * open;
    }
    return all;
}

struct Coat {
    color: vec3<f32>,
    rough: f32,
    metal: f32,
    light: vec3<f32>,
    // Added to the normal, in the world.
    tilt: vec3<f32>,
}

// How high it lies at a place on a part, from 0 to 1. `up` is how far the surface faces up, `shade` is less in seams and
// corners, where the wind leaves more of it.
fn heap(p: vec3<f32>, lies: f32, up: f32, shade: f32) -> f32 {
    let n = noise(p * 1.25 + 4.0) * 0.62 + noise(p * 4.3 + 17.0) * 0.38;
    let holds = up * 0.78 + (n - 0.5) * 0.85 + (0.62 - shade) * 0.4;
    let least = mix(1.28, 0.04, lies * (2.0 - lies));
    return smoothstep(least, least + 0.3, holds);
}

// Water on its way down: threads of it that run, and beads that stand on what is level.
fn runs(p: vec3<f32>, now: f32, up: f32) -> f32 {
    let down = noise(vec3(p.x * 4.1, p.y * 0.62 + now * 2.1, p.z * 4.1) + 40.0);
    let beads = noise(p * 11.0 + 3.0);
    return mix(smoothstep(0.58, 0.76, down), smoothstep(0.66, 0.8, beads) * 0.7, smoothstep(0.35, 0.8, abs(up)));
}

// The slope that two steps to the side make, as something to add to the normal.
fn slope(n: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, h: f32, hx: f32, hy: f32) -> vec3<f32> {
    let a = cross(dy, n);
    let b = cross(n, dx);
    let det = dot(dx, a);
    return -(a * (hx - h) + b * (hy - h)) * sign(det) / max(abs(det), 1e-7);
}

// `p` is the place in the part's own space, with its steps to the next dots of the screen, `wx` and `wy` are the same in
// the world. `bare` says how much a hit has just burned off here.
fn covered(slot: u32, on: vec4<f32>, was: Coat, p: vec3<f32>, px: vec3<f32>, py: vec3<f32>, wx: vec3<f32>, wy: vec3<f32>,
    n: vec3<f32>, up: f32, shade: f32, bare: f32, now: f32) -> Coat {
    var out = was;
    // Fine bumps are left out where one dot of the screen covers more than they are wide.
    let near = clamp(1.3 - length(px) * 9.0, 0.0, 1.0);
    if on.y > 0.0 {
        let film = on.y * (1.0 - 0.6 * on.x);
        let h = runs(p, now, up);
        let wets = clamp(film * 1.9 + (h - 0.5) * 0.7 * film, 0.0, 1.0);
        out.color *= mix(1.0, 0.42, wets * (1.0 - 0.7 * out.metal));
        out.rough = mix(out.rough, mix(0.2, 0.05, h), wets);
        if near > 0.0 {
            out.tilt += slope(n, wx, wy, h, runs(p + px, now, up), runs(p + py, now, up)) * 0.016 * film * near;
        }
    }
    if on.z > 0.0 {
        // Frost grows from the edges, in feathers.
        let feathers = noise(p * 6.5 + 2.0) * 0.5 + noise(p * 19.0) * 0.28 + cloud(p * 0.9 + 7.0) * 0.5;
        let rime = smoothstep(1.12 - on.z * 0.75, 1.34 - on.z * 0.75, feathers + smoothstep(0.55, 0.95, shade) * 0.34) * (1.0 - bare);
        out.color = mix(out.color, vec3(0.5, 0.6, 0.69), rime * 0.72);
        out.rough = mix(out.rough, 0.55, rime);
        out.metal *= 1.0 - rime * 0.85;
    }
    if on.x > 0.0 {
        let stuff = told(slot, 0);
        let lies = on.x * (1.0 - bare);
        let h = heap(p, lies, up, shade);
        if h > 0.0 {
            let grain = noise(p * 15.0);
            let full = smoothstep(0.08, 0.5, h);
            // Dark and wet along its edge, where it begins to go.
            out.color *= 1.0 - 0.45 * smoothstep(0.0, 0.1, h) * (1.0 - full);
            out.color = mix(out.color, stuff.rgb * (0.82 + 0.26 * grain) * (0.72 + 0.28 * smoothstep(0.1, 0.9, h)), full);
            out.rough = mix(out.rough, stuff.a, full);
            out.metal *= 1.0 - full;
            out.light *= 1.0 - full;
            let hx = heap(p + px, lies, up, shade);
            let hy = heap(p + py, lies, up, shade);
            out.tilt += slope(n, wx, wy, h, hx, hy) * told(slot, 1).x;
        }
    }
    if on.w > 0.0 {
        // Sparks that came down on it, and go out one by one.
        let spot = noise(p * 11.0 + 60.0) * 0.75 + noise(p * 27.0) * 0.25;
        let hot = smoothstep(0.88 - 0.17 * on.w, 0.95 - 0.17 * on.w, spot) * on.w * (0.75 + 0.25 * sin(now * 5.0 + p.y * 4.0 + p.x * 7.0));
        out.light += vec3(5.2, 1.15, 0.13) * hot * (1.0 - bare);
    }
    return out;
}

// What the map says of a place on the ground: how far it is cleared, how wet it is, how hot, and how much was thrown up
// onto it, each from 0 to 1. And how the clearing and the heap slope, along x and z, for each meter.
struct Swept {
    cleared: f32,
    wet: f32,
    hot: f32,
    piled: f32,
    slope: vec2<f32>,
}

// `frame` is where the map begins, how many dots it has for a meter, and how wide it is in dots.
fn between(a: vec4<f32>, b: vec4<f32>, c: vec4<f32>, d: vec4<f32>, f: vec2<f32>, finely: f32) -> Swept {
    let all = mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
    let x = mix(b - a, d - c, f.y);
    let z = mix(c - a, d - b, f.x);
    return Swept(all.x, all.y, all.z, all.w, vec2(x.w - x.x, z.w - z.x) * finely);
}

// Whether the map has anything to say here, however the edges on it are bent.
fn is_mapped(frame: vec4<f32>, p: vec2<f32>) -> bool {
    let at = (p - frame.xy) * frame.z;
    let bent = 2.0 * frame.z;
    return all(at > vec2(-bent)) && all(at < vec2(frame.w + bent));
}

// For a ground with a shader of its own, which has the picture bound as it likes.
fn swept_in(map: texture_2d<f32>, frame: vec4<f32>, p: vec2<f32>) -> Swept {
    let at = (p - frame.xy) * frame.z - 0.5;
    if any(at < vec2(0.0)) || any(at >= vec2(frame.w - 1.0)) {
        return UNTOUCHED;
    }
    let i = vec2<i32>(floor(at)) + vec2(0, HEAD);
    return between(textureLoad(map, i, 0), textureLoad(map, i + vec2(1, 0), 0), textureLoad(map, i + vec2(0, 1), 0),
        textureLoad(map, i + vec2(1, 1), 0), fract(at), frame.z);
}

fn swept_at(slot: u32, p: vec2<f32>) -> Swept {
    let frame = told(slot, 2);
    let at = (p - frame.xy) * frame.z - 0.5;
    if any(at < vec2(0.0)) || any(at >= vec2(frame.w - 1.0)) {
        return UNTOUCHED;
    }
    let i = vec2<i32>(floor(at)) + vec2(0, HEAD);
    return between(dot_at(slot, i), dot_at(slot, i + vec2(1, 0)), dot_at(slot, i + vec2(0, 1)), dot_at(slot, i + vec2(1, 1)),
        fract(at), frame.z);
}

// Bends the edges of what the map says, which is only as fine as a meter or two.
fn ragged(p: vec2<f32>) -> vec2<f32> {
    return p + (vec2(noise2(p * 0.55), noise2(p * 0.55 + 31.0)) - 0.5) * 2.6 + (vec2(noise2(p * 2.1 + 7.0), noise2(p * 2.1 + 53.0)) - 0.5) * 0.8;
}

const UNTOUCHED: Swept = Swept(0.0, 0.0, 0.0, 0.0, vec2(0.0));

// The same, for a surface that may be no ground at all. Only what lies level, near to where the ground is, has a place on the map.
fn swept_ground(slot: u32, p: vec3<f32>, up: f32) -> Swept {
    if up < 0.5 || abs(p.y) > 2.5 {
        return UNTOUCHED;
    }
    return swept_at(slot, ragged(p.xz));
}
