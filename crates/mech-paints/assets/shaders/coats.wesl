// How a mech is painted beyond its colors: the pattern on its armor, a finish that shifts with the
// view, and what the weather left on it. coats.rs has the other end, with the same numbers.
//
// Patterns are laid through the mech as it stands unposed, so that they run on from part to part.

// In whole numbers, so that every graphics card gives neighboring cells the same shared corner.
fn hash(p: vec3<f32>) -> f32 {
    var h = u32(i32(p.x)) * 0x8da6b343u + u32(i32(p.y)) * 0xd8163841u + u32(i32(p.z)) * 0xcb1ab31fu;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    return f32((h ^ (h >> 15u)) >> 8u) / 16777216.0;
}

fn noise(x: vec3<f32>) -> f32 {
    let i = floor(x);
    let f = fract(x);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(mix(hash(i), hash(i + vec3(1.0, 0.0, 0.0)), u.x), mix(hash(i + vec3(0.0, 1.0, 0.0)), hash(i + vec3(1.0, 1.0, 0.0)), u.x), u.y),
        mix(mix(hash(i + vec3(0.0, 0.0, 1.0)), hash(i + vec3(1.0, 0.0, 1.0)), u.x), mix(hash(i + vec3(0.0, 1.0, 1.0)), hash(i + vec3(1.0)), u.x), u.y),
        u.z);
}

fn cloud(p: vec3<f32>) -> f32 {
    return noise(p) * 0.55 + noise(p * 2.3 + 5.0) * 0.28 + noise(p * 5.1 + 9.0) * 0.17;
}

const SPLINTER: u32 = 1u;
const HAZARD: u32 = 2u;
const HALVES: u32 = 3u;
const FADED: u32 = 4u;
const BANDS: u32 = 5u;
const MOTTLED: u32 = 6u;

// 1 inside of a stripe that takes up `share` of every whole number, with an edge `soft` wide.
fn stripe(x: f32, share: f32, soft: f32) -> f32 {
    let away = abs(fract(x) - 0.5) - share * 0.5;
    return clamp(0.5 - away / max(soft, 0.0001), 0.0, 1.0);
}

// Which of the paints a shard has: the armor's, the second, or one halfway for the eye.
fn shard(cell: vec3<f32>, half_of_it: f32, first: vec3<f32>, second: vec3<f32>) -> vec3<f32> {
    let pick = hash(cell * 2.0 + vec3(half_of_it, 0.0, 0.0));
    if pick < 0.42 { return first; }
    if pick < 0.76 { return second; }
    return sqrt(first * second);
}

// `p` is the place on the unposed mech in meters, `px` how much of that one dot of the screen covers,
// and `up` how far the surface faces up.
fn patterned(kind: u32, first: vec3<f32>, second: vec3<f32>, p: vec3<f32>, px: f32, up: f32) -> vec3<f32> {
    if kind == SPLINTER {
        // Long slanted blocks, each cut in two. At an edge the shards on both sides mix.
        let q = vec3(dot(p, vec3(0.66, 0.5, 0.3)), dot(p, vec3(-0.21, 0.3, 0.16)), dot(p, vec3(-0.06, -0.24, 0.44)));
        let cell = floor(q);
        let f = q - cell;
        let cut = f.x + f.y - 1.0;
        let own = shard(cell, step(0.0, cut), first, second);
        let near = min(f, 1.0 - f);
        let nearest = min(near.x, min(near.y, near.z));
        var other: vec3<f32>;
        if abs(cut) * 0.7 < nearest {
            other = shard(cell, step(cut, 0.0), first, second);
        } else {
            let to = select(vec3(0.0), sign(f - 0.5), near == vec3(nearest));
            let g = f - to;
            other = shard(cell + to, step(0.0, g.x + g.y - 1.0), first, second);
        }
        let edge = min(abs(cut) * 0.7, nearest);
        return mix(own, other, 0.5 * clamp(1.0 - edge / max(px * 0.55, 0.0001), 0.0, 1.0));
    }
    if kind == HAZARD {
        // Belts of slanted stripes round the limbs and the chest.
        let belt = stripe(p.y / 4.1 + 0.02, 0.27, px / 4.1);
        let rim = stripe(p.y / 4.1 + 0.02, 0.32, px / 4.1);
        let slant = stripe((p.x + p.y + p.z) / 1.15, 0.5, px * 1.7 / 1.15);
        return mix(mix(first, vec3(0.014), rim), mix(vec3(0.014), second, slant), belt);
    }
    if kind == HALVES {
        return mix(first, second, clamp(0.5 + p.x / max(px, 0.0001), 0.0, 1.0));
    }
    if kind == FADED {
        let bleached = smoothstep(-0.5, 1.0, up) * 0.75 + (cloud(p * 0.55) - 0.5) * 1.2;
        return mix(first, second, clamp(bleached, 0.0, 0.9));
    }
    if kind == BANDS {
        return mix(first, second, stripe((p.y + p.z * 0.06) / 3.3 + 0.36, 0.42, px / 3.3));
    }
    if kind == MOTTLED {
        let soft = 0.012 + px * 0.25;
        let a = smoothstep(0.49 - soft, 0.49 + soft, cloud(p * 0.8));
        let b = smoothstep(0.56 - soft, 0.56 + soft, cloud(p.zxy * 0.95 + 20.0));
        return mix(mix(first, second, a), second * 0.4, b);
    }
    return first;
}

// Pearl: another color wherever it is seen at a slant.
fn pearly(color: vec3<f32>, slant: f32) -> vec3<f32> {
    let sheen = 0.5 + 0.5 * cos(6.2832 * (slant * 0.9 + vec3(0.62, 0.36, 0.12)));
    return color * (1.0 - 0.35 * slant) + sheen * sheen * vec3(0.5, 0.42, 0.6) * slant * (0.35 + 0.65 * sqrt(max(color.r, max(color.g, color.b))));
}

const RUST: u32 = 1u;
const SOOT: u32 = 2u;
const FROST: u32 = 3u;
const DUST: u32 = 4u;

struct Weathered {
    color: vec3<f32>,
    rough: f32,
    metal: f32,
}

// `bare` is how near the paint is to being rubbed through, where 0.68 is through, `big` and `small` are
// the clouds that the wear is worked out from, and `amount` is the wear itself.
fn weathered(kind: u32, amount: f32, now: Weathered, p: vec3<f32>, bare: f32, big: f32, small: f32, up: f32) -> Weathered {
    let much = smoothstep(0.0, 1.0, amount);
    if kind == RUST {
        // It eats in from bare metal, and runs down from there.
        let runs = noise(vec3(p.x * 3.7, p.y * 0.45, p.z * 3.7) + 31.0);
        let eaten = smoothstep(0.74 - 0.2 * much, 0.8 - 0.14 * much, bare + (small - 0.5) * 0.12);
        let run = smoothstep(0.72 - 0.2 * much, 0.95, runs + (big - 0.5) * 0.5) * (0.35 + 0.65 * much) * (1.0 - abs(up));
        let deep = mix(vec3(0.21, 0.066, 0.018), vec3(0.055, 0.02, 0.012), small);
        let on = max(eaten, run * 0.75) * min(amount * 4.0, 1.0);
        return Weathered(mix(now.color, deep, on), mix(now.rough, 0.96, on), mix(now.metal, 0.05, on));
    }
    if kind == SOOT {
        let on = clamp(smoothstep(0.62 - 0.34 * much, 0.86 - 0.28 * much, big + (small - 0.5) * 0.25 + up * 0.08) * 0.92, 0.0, 1.0) * min(amount * 4.0, 1.0);
        return Weathered(mix(now.color, vec3(0.013, 0.012, 0.0115), on), mix(now.rough, 0.97, on), mix(now.metal, 0.0, on));
    }
    if kind == FROST {
        let lies = up * 0.55 + big * 0.7 + (small - 0.5) * 0.3;
        let on = smoothstep(0.86 - 0.52 * much, 1.05 - 0.42 * much, lies) * min(amount * 4.0, 1.0);
        return Weathered(mix(now.color, vec3(0.56, 0.66, 0.75), on * 0.95), mix(now.rough, 0.72, on), mix(now.metal, 0.0, on));
    }
    if kind == DUST {
        // Kicked up from below, and settled on whatever faces up.
        let low = smoothstep(7.5, 0.0, p.y);
        let lies = max(up, 0.0) * 0.6 + big * 0.6 + low * 0.45 + (small - 0.5) * 0.16;
        let on = smoothstep(0.85 - 0.5 * much, 1.25 - 0.5 * much, lies) * min(amount * 4.0, 1.0);
        return Weathered(mix(now.color, vec3(0.3, 0.215, 0.135), on * 0.9), mix(now.rough, 1.0, on), mix(now.metal, 0.0, on));
    }
    return now;
}
