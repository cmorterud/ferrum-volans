// What goes on in the water over the sunken harbour, for every surface that it can be seen on: the rings of the submarine's
// sonar as they run over things, and what lives in the water and lights up when it is disturbed.
//
// All of it is in the third and the fourth row of the picture that mantle.rs keeps, four dots to a number, so that whatever has that
// picture knows it, and no paint has to be changed for it. places/keelrest.rs in mech-art writes them.

// How many of each there are.
const RINGS: i32 = 2;
const ROCKS: i32 = 14;
// The color of water with nothing in it, as deep as this is. keelrest.rs has the same.
const WATER: vec3<f32> = vec3(0.0085, 0.041, 0.051);
// What sound looks like, and sound that somebody is after you with.
const CALL: vec3<f32> = vec3(0.16, 0.95, 0.8);
const HUNTS: vec3<f32> = vec3(1.6, 0.42, 0.07);
// What lives here.
const LIFE: vec3<f32> = vec3(0.05, 0.62, 0.95);

fn four(map: texture_2d<f32>, at: vec2<i32>) -> vec4<f32> {
    return bitcast<vec4<f32>>(vec4(
        pack4x8unorm(textureLoad(map, at, 0)), pack4x8unorm(textureLoad(map, at + vec2(1, 0), 0)),
        pack4x8unorm(textureLoad(map, at + vec2(2, 0), 0)), pack4x8unorm(textureLoad(map, at + vec2(3, 0), 0))));
}

// 0: seconds, how far from the middle of the basin everything that lives there has lit up, how bright the lamps of the road are, and
//    how bright the submarine's mouth is.
// 1, 2: where a ring of sound began, and how far out it is, or less than nothing.
// 3: for each of those whether something comes after it, and how much of it is left.
// 4: the middle of the submarine, and how much lights up round it.
// 5: which way its bow points, and how fast it goes.
// 6: how bright the lamps in each of its four lengths are.
// 7, 9, 11: where the lamps are that shine far (the player's own, and the two eyes of the submarine), and how bright.
// 8, 10, 12: which way each of those shines, and how wide: the cosine of the angle at which its light ends.
fn told(map: texture_2d<f32>, which: i32) -> vec4<f32> {
    return four(map, vec2(which * 4, 2));
}

fn hash3(p: vec3<f32>) -> vec3<f32> {
    let i = vec3<u32>(vec3<i32>(floor(p))) * vec3(0x8da6b343u, 0xd8163841u, 0xcb1ab31fu);
    var h = i.x ^ i.y ^ i.z;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    h = h ^ (h >> 15u);
    return vec3(f32(h & 1023u), f32((h >> 10u) & 1023u), f32((h >> 20u) & 1023u)) / 1023.0;
}

// Whether a rock that reaches from `low` to `high` is between `p` and where `way` leads from there.
fn hides(low: vec3<f32>, high: vec3<f32>, p: vec3<f32>, way: vec3<f32>) -> bool {
    let inverse = 1.0 / select(way, vec3(0.001), abs(way) < vec3(0.001));
    let a = (low - p) * inverse;
    let b = (high - p) * inverse;
    let near = min(a, b);
    let far = max(a, b);
    let enters = max(max(near.x, near.y), near.z);
    let leaves = min(min(far.x, far.y), far.z);
    // What is on the rock itself doesn't count as behind it.
    return leaves > enters && leaves > 0.02 && enters < 0.98 && leaves - max(enters, 0.0) > 0.004;
}

// How much of a ring gets here past the rocks in the basin: nothing, if one of them is in between. That is where to stand.
fn heard(map: texture_2d<f32>, p: vec3<f32>, at: vec3<f32>) -> f32 {
    for (var index = 0; index < ROCKS; index++) {
        if hides(four(map, vec2(index * 8, 3)).xyz, four(map, vec2(index * 8 + 4, 3)).xyz, p, at - p) { return 0.0; }
    }
    return 1.0;
}

// The light that one ring throws on a surface as it runs over it: a hard front, and lines behind that which follow its shape until they
// have faded. `state` says whether something comes after it, and how much of it is left.
fn ring_on(ring: vec4<f32>, state: vec2<f32>, p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    if ring.w <= 0.0 { return vec3(0.0); }
    let way = ring.xyz - p;
    let out = length(way);
    let behind = ring.w - out;
    if behind < -4.0 || behind > 150.0 { return vec3(0.0); }
    // Only what faces it throws it back.
    let faces = 0.25 + 0.75 * max(dot(n, way / max(out, 0.1)), 0.0);
    let front = exp(-abs(behind) * 0.55) * 1.7;
    let wash = exp(-max(behind, 0.0) / 34.0) * smoothstep(-1.0, 1.0, behind);
    let lines = smoothstep(0.72, 1.0, abs(fract(p.y / 5.0) * 2.0 - 1.0)) * (1.0 - abs(n.y)) + smoothstep(0.86, 1.0, abs(fract(out / 11.0) * 2.0 - 1.0)) * abs(n.y);
    let bright = (front + wash * (0.09 + 0.5 * lines)) * faces * state.y;
    return mix(CALL, HUNTS, state.x) * select(bright, 0.0, bright < 0.004);
}

// All the rings on a surface. mantle.wesl has the same for mechs, whose pictures come in one long list.
fn rings(map: texture_2d<f32>, p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let state = told(map, 3);
    var all = vec3(0.0);
    for (var index = 0; index < RINGS; index++) {
        let ring = told(map, 1 + index);
        let light = ring_on(ring, select(state.zw, state.xy, index == 0), p, n);
        if light.y > 0.0 { all += light * heard(map, p, ring.xyz); }
    }
    return all;
}

// What those lamps throw on a surface. They are worked out here and not as lights of the engine, whose spotlights showed nothing on any
// surface of ours. So they also cost next to nothing, and the rocks in the basin throw shadows in the light of the submarine.
fn beams(map: texture_2d<f32>, p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var all = 0.0;
    for (var index = 0; index < 3; index++) {
        let lamp = told(map, 7 + index * 2);
        if lamp.w <= 0.0 { continue; }
        let way = p - lamp.xyz;
        let out = length(way);
        if out > 420.0 { continue; }
        let shines = told(map, 8 + index * 2);
        let middle = dot(way / max(out, 0.1), shines.xyz);
        if middle < shines.w { continue; }
        let soft = smoothstep(shines.w, mix(shines.w, 1.0, 0.75), middle);
        // Silt throws some of it back however flat it comes in.
        let faces = 0.16 + 0.84 * max(dot(n, -way / max(out, 0.1)), 0.0);
        let bright = lamp.w * soft * faces / (1.0 + out * out / 3600.0) * exp(-out * 0.0035);
        if bright < 0.003 { continue; }
        // Nobody sees what hides behind something from a lamp that is right beside them, and looking for it costs most of this.
        if index == 0 { all += bright; } else { all += bright * heard(map, p, lamp.xyz); }
    }
    return vec3(0.86, 1.0, 0.94) * all;
}

// Points that light up where the water is stirred, from 0 to 1. `many` says how stirred it is, `finely` how wide a dot of the
// screen is here.
fn living(p: vec3<f32>, now: f32, many: f32, finely: f32) -> f32 {
    var all = 0.0;
    var size = 1.7;
    for (var index = 0; index < 2; index++) {
        let q = p / size + f32(index) * 13.7;
        let dice = hash3(q);
        let at = 0.25 + 0.5 * dice;
        let off = (fract(q) - at) * size;
        let wide = 0.10 + 0.16 * dice.y * size;
        let blurred = max(wide, finely * 0.9);
        let bright = wide * wide / (blurred * blurred);
        let blinks = 0.55 + 0.45 * sin(now * (2.0 + 5.0 * dice.z) + dice.x * 40.0);
        all += smoothstep(1.0 - many, 1.0 - many + 0.12, dice.z) * smoothstep(1.0, 0.1, length(off) / blurred) * bright * blinks;
        size *= 2.9;
    }
    return all;
}
