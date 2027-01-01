// What a hit leaves on a surface: holes, craters, melted metal, burns, and the glow while they cool.
//
// Nothing is laid on top. Each surface asks which scars are near and changes its own color, shape
// and light, so a scar follows every plate and recess under it. A mech asks in the space of the
// struck part and the colony in the space of the world; the scars themselves are the same.

import bevy_pbr::render::mesh_bindings::mesh;

@if(BINDLESS)
import bevy_render::bindless::bindless_textures_2d;

// Where a material keeps its own settings, and which picture has its scars. surfaces.rs fills it in.
@if(BINDLESS) {
struct Kept {
    settings: u32,
    scars: u32,
    // Only ice has these.
    maps: u32,
    maps_sampler: u32,
    bumps: u32,
    // What the place lays on things: see mantle.wesl.
    mantle: u32,
}
@group(3) @binding(100) var<storage> kept: array<Kept>;
}
@else {
@group(3) @binding(51) var scars: texture_2d<f32>;
@group(3) @binding(55) var mantle: texture_2d<f32>;
}

// The place of a thing's material among all of its kind.
fn slot_of(instance: u32) -> u32 {
    return mesh[instance].material_and_lightmap_bind_group_slot & 0xffffu;
}

@if(BINDLESS)
fn settings_of(slot: u32) -> u32 {
    return kept[slot].settings;
}

// A number from the picture. Each dot holds one, a byte to a color. The width matches scars.rs.
fn word(slot: u32, i: u32) -> u32 {
    let at = vec2(i % 256u, i / 256u);
    @if(BINDLESS)
    let dot = textureLoad(bindless_textures_2d[kept[slot].scars], at, 0);
    @else
    let dot = textureLoad(scars, at, 0);
    return pack4x8unorm(dot);
}

fn four(slot: u32, i: u32) -> vec4<f32> {
    return bitcast<vec4<f32>>(vec4(word(slot, i), word(slot, i + 1u), word(slot, i + 2u), word(slot, i + 3u)));
}

// Numbers in one scar.
const NUMBERS: u32 = 12u;

// What a surface is made of, which decides how it breaks.
const METAL: u32 = 0u;
const CERAMIC: u32 = 1u;
const ICE: u32 = 2u;

struct Scar {
    at: vec3<f32>,
    // How far from `at` it shows.
    reach: f32,
    // Straight out of the surface.
    out: vec3<f32>,
    // Which kind, with a seed in the fraction.
    kind: f32,
    // The way the shot was going.
    way: vec3<f32>,
    // When, by the shader clock. Below zero it is cold.
    born: f32,
}

const BULLET: u32 = 0u;
const SHELL: u32 = 1u;
const BEAM: u32 = 2u;
const BLAST: u32 = 3u;
const PLASMA_COOL: u32 = 4u;
const PLASMA_WARM: u32 = 5u;

// What all the scars at one place add up to.
struct Marks {
    soot: f32,
    // Paint gone, down to what is under it.
    bare: f32,
    // Melted and set again.
    slag: f32,
    hole: f32,
    // Colors that heat leaves in steel, from 0 at the melt to 1 where it stayed cool.
    temper: f32,
    crack: f32,
    light: vec3<f32>,
    // Added to the normal, in the space the scars are in.
    bump: vec3<f32>,
}

fn unmarked() -> Marks {
    return Marks(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, vec3(0.0), vec3(0.0));
}

// In whole numbers, so that every graphics card gets the same for a corner that cells share.
fn hash2(p: vec2<f32>) -> vec2<f32> {
    var h = u32(i32(p.x)) * 0x8da6b343u + u32(i32(p.y)) * 0xd8163841u;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    h = h ^ (h >> 15u);
    return vec2(f32(h & 0xffffu), f32(h >> 16u)) / 65536.0;
}

fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash2(i).x, hash2(i + vec2(1.0, 0.0)).x, u.x),
        mix(hash2(i + vec2(0.0, 1.0)).x, hash2(i + vec2(1.0)).x, u.x), u.y);
}

// Broken pieces: how near the line between two is (x), and a number for the piece (y).
fn pieces(p: vec2<f32>) -> vec2<f32> {
    let i = floor(p);
    let f = p - i;
    var near = vec2(9.0);
    var own = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let c = vec2(f32(x), f32(y));
            let h = hash2(i + c);
            let d = length(c + h * 0.86 + 0.07 - f);
            if d < near.x {
                near = vec2(d, near.x);
                own = h.x;
            } else {
                near.y = min(near.y, d);
            }
        }
    }
    return vec2(near.y - near.x, own);
}

fn ridge(x: f32, at: f32, wide: f32) -> f32 {
    let d = (x - at) / wide;
    return exp(-d * d);
}

// How far in from the edge at `edge`, over `soft` each way.
fn inside(x: f32, edge: f32, soft: f32) -> f32 {
    return smoothstep(edge + soft, edge - soft, x);
}

// Up is out of the surface. `l` is the distance from the middle, already ragged.
fn height(kind: u32, l: f32, n: f32) -> f32 {
    switch kind {
        case 0u: {
            // A clean hole with a lip pushed up round it, in a dent.
            return -0.34 * inside(l, 0.17, 0.05) + 0.085 * ridge(l, 0.245, 0.05) - 0.07 * inside(l, 0.42, 0.2);
        }
        case 1u: {
            // Torn wide open, with petals of metal bent outward.
            return -0.42 * inside(l, 0.3, 0.12) + 0.15 * ridge(l, 0.4, 0.07) * (0.35 + n) - 0.06 * inside(l, 0.7, 0.25) + 0.05 * (n - 0.5) * inside(l, 0.8, 0.2);
        }
        case 2u: {
            // Sunk where it ran, piled up at the sides, and rippled where it set.
            return -0.2 * inside(l, 0.3, 0.14) + 0.075 * ridge(l, 0.46, 0.075) + 0.011 * sin(l * 74.0 + n * 9.0) * ridge(l, 0.36, 0.2);
        }
        case 3u: {
            return -0.2 * inside(l, 0.32, 0.3) + 0.05 * ridge(l, 0.56, 0.1) * n + 0.09 * (n - 0.5) * inside(l, 0.66, 0.2);
        }
        default: {
            // Eaten into, unevenly.
            return -0.12 * inside(l, 0.42, 0.22) * (0.4 + n) + 0.05 * (n - 0.5) * inside(l, 0.68, 0.2);
        }
    }
}

// Dull red, through orange, to nearly white.
fn hot(h: f32) -> vec3<f32> {
    return vec3(1.3, 0.1, 0.012) * smoothstep(0.03, 0.4, h) + vec3(6.0, 1.7, 0.26) * smoothstep(0.28, 0.75, h)
        + vec3(9.0, 7.6, 5.6) * smoothstep(0.66, 1.0, h);
}

// Adds one scar as seen at `p`. `n` is the surface there and `v` points to the eye. `px` is how much
// of the surface one pixel covers, so that fine lines soften far off instead of flickering.
// The scar is number `which` in the picture. Says whether there is one.
fn add_scar(marks: ptr<function, Marks>, slot: u32, which: u32, p: vec3<f32>, n: vec3<f32>, v: vec3<f32>, px: f32, now: f32, stuff: u32) -> bool {
    // Most are out of reach, and then the rest of it need not be read.
    let place = four(slot, which * NUMBERS);
    let d = p - place.xyz;
    if dot(d, d) < place.w * place.w {
        let out = four(slot, which * NUMBERS + 4u);
        let way = four(slot, which * NUMBERS + 8u);
        draw_scar(marks, Scar(place.xyz, place.w, out.xyz, out.w, way.xyz, way.w), d, n, v, px, now, stuff);
    }
    return place.w > 0.0;
}

fn draw_scar(marks: ptr<function, Marks>, s: Scar, d: vec3<f32>, n: vec3<f32>, v: vec3<f32>, px: f32, now: f32, stuff: u32) {
    let facing = smoothstep(-0.15, 0.4, dot(n, s.out)) * smoothstep(0.8, 0.5, abs(dot(d, s.out)) / s.reach);
    if facing <= 0.0 {
        return;
    }
    let kind = u32(s.kind);
    let seed = fract(s.kind) * 91.0;
    // Longer along the way the shot came in when it came in at a slant.
    let flat_way = s.way - s.out * dot(s.way, s.out);
    let slant = length(flat_way);
    let side = select(vec3(1.0, 0.0, 0.0), vec3(0.0, 0.0, 1.0), abs(s.out.x) > 0.7);
    let t = select(normalize(cross(s.out, side)), flat_way / max(slant, 0.01), slant > 0.12);
    let b = cross(s.out, t);
    let narrow = 1.0 + 0.9 * slant * slant;
    let q = vec2(dot(d, t), dot(d, b) * narrow) / s.reach;
    let fuzz = px / s.reach;
    // Looking into the hole at a slant shows its far side: two steps along the line of sight find it.
    let into = vec2(dot(v, t), dot(v, b) * narrow) / max(dot(v, s.out), 0.35);
    var e = q;
    let rough = noise2(q * 5.5 + seed);
    e = q + into * min(height(kind, length(q) + (rough - 0.5) * 0.12, rough), 0.0);
    e = q + into * min(height(kind, length(e) + (rough - 0.5) * 0.12, rough), 0.0);

    let grain = noise2(e * 17.0 + seed * 1.7);
    let n1 = noise2(e * 5.5 + seed);
    let r = length(e);
    let l = r + (n1 - 0.5) * 0.15 + (grain - 0.5) * 0.06 * clamp(1.0 - fuzz * 12.0, 0.0, 1.0);
    let ray = noise2(e / max(r, 0.02) * 4.5 + seed * 2.3);
    let fine = noise2(e / max(r, 0.02) * 15.0 + seed);

    // The slope of it, for the light to catch.
    let h = 0.02 + fuzz;
    let h0 = height(kind, l, n1);
    let away = e / max(r, 0.02);
    let slope = clamp((height(kind, l + h, n1) - h0) / h, -2.6, 2.6);
    var tilt = away * slope + (vec2(noise2(e * 17.0 + seed * 1.7 + vec2(0.4, 0.0)), noise2(e * 17.0 + seed * 1.7 + vec2(0.0, 0.4))) - grain) * 1.1 * inside(l, 0.62, 0.15);

    let age = select(1000.0, now - s.born, s.born >= 0.0);
    var soot = 0.0;
    var bare = 0.0;
    var slag = 0.0;
    var hole = 0.0;
    var crack = 0.0;
    var temper = 0.0;
    var light = vec3(0.0);
    // What burns with a color of its own.
    var burning = vec3(0.0);
    // Heat leaves the thin edges first and the middle last.
    let cool = age * (1.0 + 1.3 * smoothstep(0.1, 0.6, r) + 0.5 * n1);
    switch kind {
        case 0u: {
            hole = inside(l, 0.165, 0.025 + fuzz);
            bare = inside(l + (ray - 0.5) * 0.24, 0.42, 0.03 + fuzz);
            soot = 0.55 * inside(l + (fine - 0.5) * 0.5, 0.55, 0.35) * (0.4 + ray);
            let warm = exp(-cool / 0.55);
            light = hot(warm * 1.05 * ridge(l, 0.2, 0.09)) + hot(warm * 0.75) * hole;
        }
        case 1u: {
            hole = inside(l, 0.3, 0.05 + fuzz);
            bare = inside(l + (ray - 0.5) * 0.34, 0.6, 0.04 + fuzz);
            // The bent petals are scraped bright. Soot is thrown out past them.
            soot = inside(l + (fine - 0.5) * 0.45 + (ray - 0.5) * 0.35, 0.76, 0.24) * (0.25 + 0.75 * smoothstep(0.44, 0.62, l + (grain - 0.5) * 0.1));
            let warm = exp(-cool / 2.4);
            // The torn edge glows, and what is behind it burns in patches.
            let fire = smoothstep(0.5, 0.85, noise2(e * 9.0 + seed + vec2(0.0, -age * 0.5)));
            light = hot(warm * (1.0 * ridge(l, 0.33, 0.055) + 0.45 * ridge(l, 0.44, 0.08) * grain)) + hot(warm * 0.85 * fire) * hole;
        }
        case 2u: {
            slag = inside(l, 0.47, 0.05 + fuzz);
            hole = 0.7 * inside(l, 0.13, 0.06 + fuzz);
            bare = inside(l + (ray - 0.5) * 0.16, 0.76, 0.05 + fuzz);
            temper = clamp((l - 0.42) / 0.36, 0.0, 1.0) * bare;
            soot = 0.7 * inside(l + (fine - 0.5) * 0.3, 0.86, 0.12) * smoothstep(0.62, 0.8, l) + 0.35 * slag;
            // A crust forms and breaks, and the melt shows through the cracks until last.
            let crust = smoothstep(0.32, 0.62, noise2(e * 11.0 + seed + vec2(0.0, min(age, 9.0) * 0.12)));
            let warm = exp(-cool / 4.6) * (1.0 - 0.5 * crust * smoothstep(0.4, 2.2, age));
            light = hot(warm * 1.15 * inside(l, 0.44, 0.16)) + hot(exp(-cool / 1.3) * 0.5 * inside(l, 0.8, 0.25));
        }
        case 3u: {
            bare = inside(l + (ray - 0.5) * 0.4, 0.42, 0.06 + fuzz) * (0.55 + 0.45 * smoothstep(0.35, 0.6, grain));
            hole = 0.45 * inside(l, 0.12, 0.12);
            // Soot thrown out in fingers.
            soot = inside(l * (0.62 + 0.75 * ray) + (fine - 0.5) * 0.16, 0.6, 0.26) * (0.72 + 0.28 * n1);
            let warm = exp(-cool / 1.5);
            light = hot(warm * 0.85 * inside(l, 0.4, 0.2) * smoothstep(0.42, 0.75, grain));
        }
        default: {
            // It runs outward from the middle in branches, thin as lightning.
            let bend = (noise2(e * 9.0 + seed) - 0.5) * 0.85 + (n1 - 0.5) * 0.9;
            let vein = abs(noise2(away * 3.6 + seed * 3.1 + bend) * 2.0 - 1.0) * r;
            let twig = abs(noise2(away * 8.0 + seed * 1.3 + bend * 1.6) * 2.0 - 1.0) * r;
            let veins = max(smoothstep(0.045 + fuzz, 0.008, vein), 0.7 * smoothstep(0.035 + fuzz, 0.006, twig) * inside(r, 0.7, 0.15))
                * inside(l, 0.88, 0.1) * smoothstep(0.1, 0.3, r);
            slag = inside(l, 0.42, 0.1 + fuzz) * 0.8;
            bare = max(inside(l + (ray - 0.5) * 0.3, 0.5, 0.08 + fuzz), veins * 0.8);
            soot = max(0.88 * inside(l + (n1 - 0.5) * 0.4, 0.74, 0.2), veins);
            // It clings and burns with its own color before the metal under it shows red.
            let own = select(vec3(0.3, 3.6, 2.5), vec3(4.4, 0.45, 2.4), kind == PLASMA_WARM);
            let flicker = 0.75 + 0.25 * sin(now * 31.0 + seed + e.x * 9.0);
            let warm = exp(-cool / 2.6);
            burning = own * exp(-age / 1.5) * (inside(l, 0.55, 0.3) * (0.35 + grain) + veins * 2.6) * flicker;
            light = hot(warm * 0.62 * inside(l, 0.4, 0.25)) * smoothstep(0.2, 1.4, age);
        }
    }
    if stuff == ICE {
        // Ice doesn't glow for long, and hardly takes soot. It is crushed white, and cracks run far.
        light *= 0.35 * exp(-age / 0.35);
        soot *= 0.3;
        temper = 0.0;
        let great = kind == SHELL || kind == BLAST;
        let spread = select(select(0.4, 0.62, great), 0.5, kind == BEAM);
        let piece = pieces(e * select(6.5, 4.6, great) + seed);
        let broken = inside(l + (piece.y - 0.5) * 0.34, spread * 0.8, 0.03 + fuzz);
        // Long cracks out from the middle, and short ones between the pieces.
        let bend = (n1 - 0.5) * 0.35;
        let run = abs(noise2(away * 3.1 + seed * 2.7 + bend) * 2.0 - 1.0) * r;
        let long = smoothstep(0.045 + fuzz, 0.012, run) * inside(r + (ray - 0.5) * 0.4, 0.9, 0.1) * smoothstep(0.08, 0.2, r);
        let short = smoothstep(0.07 + fuzz * 3.0, 0.015, piece.x) * inside(r + (piece.y - 0.5) * 0.4, spread + 0.12, 0.1);
        crack = max(long * select(0.7, 1.0, great), short * 0.8) * clamp(1.0 - fuzz * 6.0, 0.0, 1.0);
        tilt += (vec2(piece.y, fract(piece.y * 7.3)) - 0.5) * 0.9 * broken * (1.0 - slag);
        bare = broken * (1.0 - slag) * (0.55 + 0.45 * grain);
    }
    if stuff == CERAMIC {
        // The deck is ceramic over metal. It doesn't dent, it breaks.
        let spread = select(select(0.55, 0.85, kind == SHELL || kind == BLAST), 0.35, kind == BEAM || kind >= PLASMA_COOL);
        let piece = pieces(e * select(6.0, 4.4, kind == SHELL || kind == BLAST) + seed);
        let broken = inside(l + (piece.y - 0.5) * 0.3, spread * 0.72, 0.02 + fuzz);
        crack = smoothstep(0.09 + fuzz * 3.0, 0.02, piece.x) * inside(r + (piece.y - 0.5) * 0.4, spread, 0.1) * clamp(1.0 - fuzz * 6.0, 0.0, 1.0);
        tilt += (vec2(piece.y, fract(piece.y * 7.3)) - 0.5) * 0.75 * broken;
        bare = max(bare * 0.8, broken * (1.0 - slag));
        temper = 0.0;
        soot *= 0.9;
    }
    let show = facing;
    (*marks).soot = 1.0 - (1.0 - (*marks).soot) * (1.0 - clamp(soot, 0.0, 1.0) * show);
    (*marks).temper = select((*marks).temper, temper, bare * show > (*marks).bare);
    (*marks).bare = max((*marks).bare, bare * show);
    (*marks).slag = max((*marks).slag, slag * show);
    (*marks).hole = max((*marks).hole, hole * show);
    (*marks).crack = max((*marks).crack, crack * show);
    (*marks).light += (light + burning) * show;
    (*marks).bump -= (t * tilt.x + b * tilt.y * narrow) * show;
}

struct Skin {
    color: vec3<f32>,
    rough: f32,
    metal: f32,
    light: vec3<f32>,
}

// What the surface looks like with its scars. `shine` is how much of what is under the paint is bright
// metal rather than pale ceramic.
fn scarred(m: Marks, skin: Skin, shine: f32) -> Skin {
    var s = skin;
    let under = mix(vec3(0.44, 0.42, 0.39), vec3(0.4, 0.39, 0.38), shine);
    // A line of primer shows between the paint and the metal.
    let primer = smoothstep(0.05, 0.3, m.bare) * smoothstep(0.75, 0.4, m.bare) * shine;
    s.color = mix(s.color, vec3(0.3, 0.17, 0.07), primer);
    s.color = mix(s.color, under, smoothstep(0.35, 0.8, m.bare));
    s.metal = mix(s.metal, 0.95 * shine, m.bare);
    s.rough = mix(s.rough, mix(0.95, 0.38, shine), m.bare);
    // Straw, purple and blue, the way hot steel turns.
    let k = m.temper;
    let tint = mix(mix(vec3(0.42, 0.52, 0.78), vec3(0.62, 0.44, 0.58), smoothstep(0.15, 0.45, k)), vec3(0.98, 0.8, 0.52), smoothstep(0.45, 0.8, k));
    s.color *= mix(vec3(1.0), tint, 0.85 * smoothstep(0.0, 0.12, k) * smoothstep(1.0, 0.85, k) * m.bare * shine);
    s.color = mix(s.color, vec3(0.055, 0.05, 0.05), m.slag);
    s.rough = mix(s.rough, 0.3, m.slag);
    s.metal = mix(s.metal, 0.55, m.slag);
    s.color *= mix(1.0, 0.09, m.soot);
    s.rough = mix(s.rough, 0.95, m.soot * (1.0 - m.slag * 0.7));
    s.metal *= 1.0 - 0.75 * m.soot * (1.0 - m.slag);
    let deep = max(m.hole, m.crack * 0.85);
    s.color *= 1.0 - 0.96 * deep;
    s.metal *= 1.0 - deep;
    s.rough = mix(s.rough, 1.0, deep);
    s.light = s.light * (1.0 - clamp(max(m.bare, m.soot) * 1.4, 0.0, 1.0)) + m.light;
    return s;
}

// The same for ice. `clear` is its color where it is deep.
fn scarred_ice(m: Marks, skin: Skin, clear: vec3<f32>) -> Skin {
    var s = skin;
    // Crushed, it scatters all light. A crack is a white sheet in clear ice, and a blue gap in snow.
    let snowy = smoothstep(0.25, 0.5, skin.color.g);
    let crack = m.crack * (1.0 - m.hole);
    let white = clamp(max(m.bare, crack * 0.85 * (1.0 - snowy)), 0.0, 1.0);
    s.color = mix(s.color, vec3(0.7, 0.78, 0.86), white * 0.9);
    s.color = mix(s.color, clear * 1.1, crack * max(snowy, m.bare) * 0.75);
    s.rough = mix(s.rough, 0.88, white);
    // What melted has frozen again, clear and smooth.
    s.color = mix(s.color, clear * 1.7 + 0.02, m.slag);
    s.rough = mix(s.rough, 0.07, m.slag);
    s.color *= 1.0 - 0.75 * m.soot * (1.0 - m.hole);
    // Deep in a hole it is blue, and then dark.
    s.color = mix(s.color, clear * 0.4, m.hole * (1.0 - 0.6 * m.slag));
    s.light = s.light * (1.0 - 0.8 * max(white, m.hole)) + clear * vec3(0.2, 0.5, 0.62) * m.slag * 0.5 + m.light;
    return s;
}

// These match scars.rs.
const SCARS: u32 = 1024u;
const CELL: f32 = 8.0;
const CELLS: u32 = 4096u;
const WORDS: u32 = 8u;

// Where the scars near a place are listed. The world is cut into cubes. After the scars comes a table
// with eight words for each cube, and in each word are the numbers of two scars, counted from 1.
fn cell_at(p: vec3<f32>) -> u32 {
    let c = bitcast<vec3<u32>>(vec3<i32>(floor(p / CELL)));
    return (((c.x * 73856093u) ^ (c.y * 19349663u) ^ (c.z * 83492791u)) % CELLS) * WORDS + SCARS * NUMBERS;
}

// All the scars at a place in the world. `cell` is from `cell_at`, and `first` the word there.
fn marks_at(slot: u32, cell: u32, first: u32, p: vec3<f32>, n: vec3<f32>, v: vec3<f32>, px: f32, now: f32, stuff: u32) -> Marks {
    var marks = unmarked();
    var pair = first;
    for (var i = 1u; pair != 0u; i++) {
        add_scar(&marks, slot, (pair & 0xffffu) - 1u, p, n, v, px, now, stuff);
        if (pair >> 16u) == 0u || i == WORDS {
            break;
        }
        add_scar(&marks, slot, (pair >> 16u) - 1u, p, n, v, px, now, stuff);
        pair = word(slot, cell + i);
    }
    return marks;
}
