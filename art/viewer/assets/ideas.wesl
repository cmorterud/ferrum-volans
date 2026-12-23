// Skies, water and clouds for places that are only ideas so far. They are drawn for stills and
// made to look right, not to be fast.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

struct Idea {
    // Toward the sun. w is what is drawn.
    sun: vec4<f32>,
}

@group(3) @binding(0) var<uniform> idea: Idea;
@group(3) @binding(1) var stars: texture_cube<f32>;
@group(3) @binding(2) var stars_sampler: sampler;

const PI = 3.14159265;

fn hash2(p: vec2<f32>) -> f32 {
    var q = fract(vec3(p.x, p.y, p.x) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn hash3(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}
fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), u.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0)), u.x), u.y);
}
fn noise3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(mix(hash3(i), hash3(i + vec3(1.0, 0.0, 0.0)), u.x), mix(hash3(i + vec3(0.0, 1.0, 0.0)), hash3(i + vec3(1.0, 1.0, 0.0)), u.x), u.y),
        mix(mix(hash3(i + vec3(0.0, 0.0, 1.0)), hash3(i + vec3(1.0, 0.0, 1.0)), u.x), mix(hash3(i + vec3(0.0, 1.0, 1.0)), hash3(i + vec3(1.0)), u.x), u.y), u.z);
}
fn fbm2(p0: vec2<f32>) -> f32 {
    var p = p0;
    var s = 0.0;
    var a = 0.5;
    for (var i = 0; i < 6; i++) {
        s += a * noise2(p);
        p = vec2(p.x * 1.6 - p.y * 1.2, p.x * 1.2 + p.y * 1.6) + 7.3;
        a *= 0.5;
    }
    return s;
}
fn fbm3(p0: vec3<f32>) -> f32 {
    var p = p0;
    var s = 0.0;
    var a = 0.5;
    for (var i = 0; i < 5; i++) {
        s += a * noise3(p);
        p = p * 2.03 + vec3(3.1, 7.7, 1.9);
        a *= 0.5;
    }
    return s;
}
// How far from the nearest edge between two cells, and a number that belongs to the cell.
fn cells(p: vec2<f32>) -> vec2<f32> {
    let i = floor(p);
    var one = 9.0;
    var two = 9.0;
    var own = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let c = i + vec2(f32(x), f32(y));
            let d = length(p - c - vec2(hash2(c), hash2(c + 41.7)));
            if d < one {
                two = one;
                one = d;
                own = hash2(c + 11.3);
            } else {
                two = min(two, d);
            }
        }
    }
    return vec2(two - one, own);
}
fn starlight(d: vec3<f32>) -> vec3<f32> {
    return textureSampleLevel(stars, stars_sampler, vec3(d.x, d.y, -d.z), 0.0).rgb;
}

// 1: inside a colony shaped like a drum, 6.4 km across, with land all the way round.
const DRUM = 3200.0;
const LONG = 11000.0;
fn drum(o: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let c = vec2(o.x, o.y - DRUM);
    let a = dot(d.xy, d.xy);
    let b = dot(c, d.xy);
    let t = (-b + sqrt(b * b - a * (dot(c, c) - DRUM * DRUM))) / a;
    var p = o + d * t;
    var far = t;
    var color: vec3<f32>;
    let low = vec3(0.86, 0.47, 0.26);
    // How much of what is seen here is outside.
    var open = 0.0;
    if abs(p.z) > LONG {
        // The end of the drum: a wall of rings and spokes round a harbour of light.
        far = (LONG - o.z * sign(d.z)) / abs(d.z);
        p = o + d * far;
        let r = length(vec2(p.x, p.y - DRUM)) / DRUM;
        let turn = atan2(p.x, p.y - DRUM);
        let ribs = smoothstep(0.04, 0.0, abs(fract(turn / PI * 12.0) - 0.5) * 0.2) + smoothstep(0.02, 0.0, abs(fract(r * 9.0) - 0.5) * 0.15);
        let lights = step(0.93, hash2(floor(vec2(turn * 90.0, r * 80.0)))) * step(0.2, r);
        color = vec3(0.11, 0.12, 0.15) * (0.6 + 0.8 * ribs) + vec3(1.0, 0.75, 0.45) * lights * 0.7 + vec3(1.3, 1.1, 0.85) * smoothstep(0.13, 0.11, r);
    } else {
        let turn = atan2(p.x, DRUM - p.y);
        let q = vec2(turn * DRUM, p.z);
        // Land: fields, woods, water, and towns that have their lamps lit.
        let shape = fbm2(q / 1500.0 + 3.0);
        let field = cells(q / 260.0);
        let wood = fbm2(q / 210.0 + 20.0);
        color = mix(vec3(0.19, 0.2, 0.09), vec3(0.34, 0.29, 0.13), field.y) * (0.75 + 0.5 * wood);
        color = mix(color, vec3(0.06, 0.1, 0.05), smoothstep(0.5, 0.58, wood));
        color *= smoothstep(0.0, 0.05, field.x) * 0.35 + 0.65;
        let town = smoothstep(0.5, 0.6, fbm2(q / 1100.0 + 40.0));
        let block = fract(q / 46.0);
        let roofs = step(0.16, block.x) * step(0.16, block.y);
        let tone = hash2(floor(q / 46.0));
        color = mix(color, mix(vec3(0.07, 0.075, 0.09), vec3(0.2, 0.19, 0.19) * (0.5 + tone), roofs), town);
        let lamp = step(0.6, hash2(floor(q / 23.0) + 5.0)) * town;
        color += vec3(1.0, 0.62, 0.3) * lamp * 0.5;
        let shore = smoothstep(0.415, 0.4, shape);
        color = mix(color, vec3(0.1, 0.16, 0.2) + vec3(0.55, 0.36, 0.2) * pow(max(0.0, 1.0 - abs(turn)), 3.0), shore);
        // The hole. The hull is torn back round it, and stars show through.
        let away = q - vec2(1.72 * DRUM, -5200.0);
        let edge = length(away * vec2(1.0, 0.72)) * (0.78 + 0.6 * fbm2(vec2(atan2(away.y, away.x) * 1.7 + 9.0, 2.0)));
        if edge < 1250.0 {
            let rim = smoothstep(1000.0, 1250.0, edge);
            let bones = smoothstep(0.12, 0.05, abs(fract(q.x / 130.0) - 0.5)) + smoothstep(0.12, 0.05, abs(fract(q.y / 170.0) - 0.5));
            open = 1.0 - rim;
            let globe = dot(d, normalize(vec3(3300.0, 3000.0, -5700.0)));
            let outside = starlight(d) * 2.2 + mix(vec3(0.02, 0.05, 0.13), vec3(0.3, 0.36, 0.42), smoothstep(0.42, 0.7, fbm2(d.xy * vec2(40.0, 90.0)))) * smoothstep(0.9915, 0.9925, globe);
            color = mix(outside, vec3(0.05, 0.05, 0.06) * (1.0 + bones), rim);
            color += vec3(1.0, 0.35, 0.1) * smoothstep(0.985, 1.0, rim) * 0.5;
        }
        color *= 0.85;
        // Air on its way out drags the clouds along.
        let pull = exp(-length(away) / 2100.0);
        let swirl = vec2(-away.y, away.x) / 1400.0 * pull * 2.4;
        let cloud = fbm2((q * vec2(0.6, 1.0) + swirl * 900.0) / 900.0 + 60.0);
        color = mix(color, vec3(0.82, 0.66, 0.55), smoothstep(0.5, 0.74, cloud + pull * 0.16) * 0.8 * smoothstep(850.0, 1500.0, edge));
    }
    // The long lamp down the middle, turned down for the evening.
    let m = vec2(o.x, o.y - DRUM);
    let across = normalize(d.xy);
    let miss = abs(m.x * across.y - m.y * across.x);
    let ahead = -dot(m, across) / length(d.xy);
    color = mix(color, low * 0.62, (1.0 - exp(-far / 19000.0)) * (1.0 - 0.92 * open));
    if ahead > 0.0 && ahead < far {
        color += vec3(1.0, 0.72, 0.44) * (smoothstep(95.0, 60.0, miss) * 2.4 + 0.42 * exp(-miss / 420.0)) * exp(-ahead / 16000.0);
    }
    return color;
}

// 2: a sea an inch deep at sunset, and the cable that a planet's trade goes up.
const CABLE = vec2(560.0, -2100.0);
fn dusk(o: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let s = idea.sun.xyz;
    let up = max(d.y, 0.0);
    let near = pow(max(dot(normalize(vec3(d.x, d.y * 1.6, d.z)), s), 0.0), 5.0);
    var color = mix(vec3(0.95, 0.38, 0.13), vec3(0.23, 0.17, 0.3), smoothstep(0.0, 0.26, up));
    color = mix(color, vec3(0.022, 0.034, 0.09), smoothstep(0.1, 0.75, up));
    color = mix(color * vec3(0.42, 0.5, 0.72), color, 0.25 + 0.75 * near);
    color += vec3(1.3, 0.55, 0.16) * pow(max(dot(d, s), 0.0), 60.0) * 0.8;
    let disc = acos(clamp(dot(d, s), -1.0, 1.0));
    color += vec3(9.0, 4.4, 1.5) * smoothstep(0.05, 0.047, disc);
    color += starlight(d) * smoothstep(0.35, 0.8, up) * 0.7;
    if d.y > 0.004 {
        // Two sheets of cloud, burning from below.
        for (var k = 0; k < 2; k++) {
            let high = 2300.0 + 2600.0 * f32(k);
            let q = (o.xz + d.xz * (high - o.y) / d.y) / (2600.0 + 1700.0 * f32(k));
            let w = fbm2(q * 0.9 + 4.0);
            let n = fbm2(q * vec2(1.0, 2.1) + w * 1.4 + 9.0 * f32(k));
            let thick = smoothstep(0.46, 0.72, n);
            let thin = smoothstep(0.42, 0.52, n) - smoothstep(0.52, 0.7, n);
            let glow = mix(vec3(0.17, 0.11, 0.18), vec3(1.7, 0.56, 0.17), clamp(near * 1.3 + 0.12, 0.0, 1.0) * thin) + vec3(0.03, 0.02, 0.05);
            color = mix(color, mix(glow, vec3(0.1, 0.07, 0.13), thick * 0.7), clamp(thick + thin * 0.6, 0.0, 1.0) * smoothstep(0.004, 0.09, d.y));
        }
    }
    // A squall with rain under it, off to the left.
    let bearing = atan2(d.x, -d.z);
    let storm = exp(-pow((bearing + 0.62) / 0.24, 2.0));
    let tower = smoothstep(0.34, 0.2, d.y - 0.16 * fbm2(vec2(bearing * 9.0, 3.0)));
    let rain = 0.6 + 0.4 * fbm2(vec2(bearing * 60.0 + d.y * 16.0, d.y * 2.0));
    color = mix(color, vec3(0.055, 0.05, 0.085) * rain * 1.6, storm * tower * 0.9);
    let fork = abs(bearing + 0.6 + (noise2(vec2(d.y * 60.0, 2.0)) - 0.5) * 0.05 + (noise2(vec2(d.y * 260.0, 7.0)) - 0.5) * 0.014);
    color += vec3(0.8, 0.85, 1.5) * (smoothstep(0.0022, 0.0, fork) * 5.0 + exp(-fork * 40.0) * 0.35) * smoothstep(0.17, 0.14, d.y) * step(0.0, d.y);
    // The cable: a bundle, with cars going up it.
    let flat = length(d.xz);
    let ahead = dot(CABLE - o.xz, d.xz) / (flat * flat);
    if ahead > 0.0 {
        let miss = (CABLE.x - o.x) * d.z / flat - (CABLE.y - o.z) * d.x / flat;
        let y = o.y + d.y * ahead;
        let fade = exp(-max(y, 0.0) / 9000.0);
        for (var k = -2; k <= 2; k++) {
            let x = miss - f32(k) * 34.0 * (1.0 + 2.2 * exp(-max(y, 0.0) / 420.0));
            let wide = select(9.0, 22.0, k == 0);
            if abs(x) < wide {
                let round = x / wide;
                let lit = clamp(0.35 - round * 0.5, 0.0, 1.0);
                let bands = 0.8 + 0.2 * step(0.5, fract(y / 90.0));
                color = mix(color, vec3(0.05, 0.05, 0.075) * bands + vec3(1.2, 0.46, 0.16) * lit * 0.55, 0.96 * fade + 0.04);
            }
            let car = abs(fract(y / 1250.0 + f32(k) * 0.37) - 0.5) * 1250.0;
            color += vec3(1.5, 1.2, 0.8) * exp(-length(vec2(x / 15.0, car / 26.0))) * fade * 1.3;
        }
        let ring = abs(y - 1500.0);
        if ring < 26.0 && abs(miss) < 230.0 { color = mix(color, vec3(0.06, 0.055, 0.08) + vec3(0.8, 0.3, 0.1) * step(ring, 4.0), 0.9); }
    }
    return color;
}
fn shallows(p: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let far = length(view.world_position - p);
    let q = p.xz;
    let strong = 0.02 / (1.0 + far * 0.0035);
    let e = 0.35;
    let h = fbm2(q * 0.11) + 0.35 * fbm2(q * 0.55 + 4.0);
    let hx = fbm2((q + vec2(e, 0.0)) * 0.11) + 0.35 * fbm2((q + vec2(e, 0.0)) * 0.55 + 4.0);
    let hz = fbm2((q + vec2(0.0, e)) * 0.11) + 0.35 * fbm2((q + vec2(0.0, e)) * 0.55 + 4.0);
    let n = normalize(vec3((h - hx) / e * strong * 9.0, 1.0, (h - hz) / e * strong * 9.0));
    var r = reflect(d, n);
    r.y = abs(r.y) + 0.003;
    let glance = 0.04 + 0.96 * pow(1.0 - max(dot(-d, n), 0.0), 4.0);
    // Sand bars break the surface here and there.
    let bar = smoothstep(0.6, 0.68, fbm2(q / 210.0 + 12.0));
    let bed = mix(vec3(0.035, 0.05, 0.07), vec3(0.12, 0.09, 0.085), bar) * (0.8 + 0.4 * h);
    return mix(bed, dusk(p, normalize(r)), mix(clamp(glance * 1.4, 0.62, 0.96), 0.2, bar * 0.8));
}

// 3: so near a star that it is half the sky.
fn star(d: vec3<f32>) -> vec3<f32> {
    let s = idea.sun.xyz;
    let size = 0.6;
    let b = clamp(dot(d, s), -1.0, 1.0);
    let a = acos(b) / size;
    var color = starlight(d) * 0.5;
    let side = normalize(cross(s, vec3(0.0, 1.0, 0.0)));
    let top = cross(side, s);
    let round = atan2(dot(d, top), dot(d, side));
    if a < 1.0 {
        let z = sqrt(1.0 - a * a);
        let q = vec3(cos(round) * a, sin(round) * a, z);
        let warp = vec3(fbm3(q * 4.0), fbm3(q * 4.0 + 5.0), fbm3(q * 4.0 + 9.0));
        let flow = fbm3(q * 6.5 + warp * 3.0);
        let grain = fbm3(q * 46.0 + warp * 7.0);
        let spots = smoothstep(0.62, 0.74, fbm3(q * 3.1 + 20.0));
        let hot = clamp(0.32 + 1.5 * (flow - 0.42) + 0.75 * (grain - 0.45), 0.0, 1.0);
        var c = mix(vec3(0.3, 0.03, 0.004), vec3(1.15, 0.27, 0.03), smoothstep(0.0, 0.5, hot));
        c = mix(c, vec3(2.3, 1.05, 0.26), smoothstep(0.45, 1.0, hot));
        c *= mix(1.0, 0.18, spots) * (0.4 + 0.6 * pow(z, 0.5));
        color = c;
    }
    // Loops of fire along its edge, and the glow round it.
    let out = a - 1.0;
    let tongue = fbm2(vec2(round * 7.0, 1.0)) * 0.16 + pow(fbm2(vec2(round * 2.1 + 3.0, 8.0)), 4.0) * 1.5;
    let lick = fbm2(vec2(round * 26.0, out * 24.0 + 3.0));
    if out > 0.0 {
        color += vec3(1.7, 0.42, 0.07) * smoothstep(tongue, 0.0, out) * smoothstep(0.32, 0.62, lick);
    }
    color += vec3(0.9, 0.24, 0.045) * exp(-max(out, 0.0) * 5.5) * select(0.0, 1.0, out > 0.0) * 0.5;
    return color;
}
fn melt(p: vec3<f32>, uv: vec2<f32>) -> vec3<f32> {
    let q = p.xz / 9.0;
    let warp = vec2(fbm2(q * 0.5), fbm2(q * 0.5 + 9.0));
    let skin = fbm2(q * vec2(0.8, 0.5) + warp * 3.2);
    let crack = cells(q * 0.55 + warp * 1.3).x;
    let hot = clamp(1.15 - skin * 1.7 + smoothstep(0.12, 0.0, crack) * 0.6, 0.0, 1.0);
    let edge = smoothstep(0.0, 0.1, uv.x) * smoothstep(1.0, 0.9, uv.x);
    return (vec3(0.16, 0.015, 0.003) + vec3(1.9, 0.38, 0.035) * smoothstep(0.15, 0.7, hot) + vec3(3.2, 2.0, 0.6) * smoothstep(0.6, 1.0, hot)) * (0.55 + 0.45 * edge);
}

// 4: over the clouds of a giant planet.
fn heap(p: vec3<f32>) -> f32 {
    // Towers stand up out of the deck of cloud here and there.
    let big = fbm2(p.xz / 5200.0 + 2.6);
    let top = -560.0 + 2700.0 * pow(smoothstep(0.5, 0.86, big), 1.3) + 420.0 * (fbm2(p.xz / 900.0) - 0.5);
    let ball = fbm3(p / vec3(520.0, 380.0, 520.0)) - 0.5;
    return clamp((top - p.y) / 260.0 + ball * 3.3, 0.0, 1.0);
}
fn above_the_clouds(o: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let s = idea.sun.xyz;
    let near = max(dot(d, s), 0.0);
    var color = mix(vec3(0.88, 0.6, 0.4), vec3(0.16, 0.33, 0.42), smoothstep(-0.02, 0.3, d.y));
    color = mix(color, vec3(0.02, 0.05, 0.11), smoothstep(0.16, 0.85, d.y));
    color += vec3(1.0, 0.62, 0.3) * (pow(near, 7.0) * 0.5 + pow(near, 90.0) * 1.3);
    color += starlight(d) * smoothstep(0.3, 0.8, d.y) * 0.6;
    // The planet's rings from below: arcs from one horizon to the other.
    let n = normalize(vec3(0.3, 0.34, 0.9));
    let t = 1.0 / dot(d, n);
    if t > 0.0 && d.y > 0.0 {
        let r = length(d * t - n * 1.0 + vec3(0.0, 0.7, 0.0));
        let band = noise2(vec2(r * 46.0, 1.0)) * 0.6 + noise2(vec2(r * 190.0, 4.0)) * 0.4;
        color += vec3(0.95, 0.85, 0.72) * smoothstep(1.0, 1.05, r) * smoothstep(1.95, 1.9, r) * band * 0.55 * smoothstep(0.0, 0.25, d.y);
    }
    // Then the clouds themselves.
    var left = 1.0;
    var sum = vec3(0.0);
    var x = 260.0 + 120.0 * hash2(d.xy * 913.0);
    for (var i = 0; i < 74; i++) {
        let p = o + d * x;
        let step = 45.0 + x * 0.034;
        if p.y < 2500.0 && p.y > -1500.0 {
            let much = heap(p);
            if much > 0.01 {
                let toward = clamp(much - heap(p + s * 230.0), -1.0, 1.0);
                let lit = clamp(0.27 + toward * 1.05 + p.y / 4200.0, 0.0, 1.0);
                var c = mix(vec3(0.12, 0.15, 0.24), vec3(1.25, 0.87, 0.58), lit);
                c = mix(c, c * vec3(0.5, 0.62, 0.72), smoothstep(-300.0, -900.0, p.y));
                // Lightning, deep down.
                let spark = p - vec3(-1500.0, -500.0, -4200.0);
                c += vec3(0.65, 0.75, 1.6) * exp(-length(spark) / 420.0) * 3.0;
                let air = 1.0 - exp(-x / 34000.0);
                c = mix(c, vec3(0.88, 0.6, 0.4), air);
                let hide = 1.0 - exp(-much * step * 0.0075);
                sum += c * hide * left;
                left *= 1.0 - hide;
            }
        }
        x += step;
        if left < 0.02 { break; }
    }
    return sum + color * left;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let o = view.world_position;
    let p = in.world_position.xyz;
    let d = normalize(p - o);
    var color = vec3(0.0);
    switch u32(idea.sun.w) {
        case 1u: { color = drum(o, d); }
        case 2u: { color = dusk(o, d); }
        case 3u: { color = star(d); }
        case 4u: { color = above_the_clouds(o, d); }
        case 5u: { color = shallows(p, d); }
        case 6u: { color = melt(p, in.uv); }
        default: {}
    }
    return vec4(color, 1.0);
}
