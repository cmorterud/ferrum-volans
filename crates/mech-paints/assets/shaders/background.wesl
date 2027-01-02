// What goes on far from the fight: ships, trains and columns of mechs on their ways, the fire of a war between two sides,
// and lights that go on and out. background/mod.rs lays all of it out in two meshes, one of solid things and one of
// light, and everything is moved here, so the processor does nothing for any of them.

import bevy_pbr::render::forward_io::{Vertex, decompress_vertex};
import bevy_pbr::render::mesh_view_bindings::{view, lights};
@if(DISTANCE_FOG)
import bevy_pbr::render::mesh_view_bindings::fog;
import bevy_pbr::render::view_transformations::position_world_to_clip;

// These match background/mod.rs.
const GROUPS: u32 = 16;
const ROUTES: u32 = 48;
const POINTS: u32 = 512;

struct Group {
    // Where all of it is moved to.
    at: mat4x4<f32>,
    // When it begins and ends, in seconds, what is done at the end, and how much of a war there is, from 0 to 1.
    when: vec4<f32>,
}

struct Route {
    // The first of its points, how many there are, how long it is in metres, and metres a second.
    // For a war: the first of its four, 0, the seconds of a round, and metres a second.
    way: vec4<f32>,
    // The group, whether it is a circle (1) or gone along once (2), which way is up, and radians a second that things
    // turn about their way. For a war the third is how high its shots climb.
    how: vec4<f32>,
    // Which way is up, or the line it is toward, or the way that something upright faces.
    up: vec4<f32>,
}

struct Background {
    // Seconds.
    clock: vec4<f32>,
    // The light that comes from all sides.
    fill: vec4<f32>,
    groups: array<Group, GROUPS>,
    routes: array<Route, ROUTES>,
    points: array<vec4<f32>, POINTS>,
}

@group(3) @binding(0) var<uniform> background: Background;

const LEAVES = 0.0;
const HALTS = 1.0;
// Seconds that what halts takes to stand.
const BRAKES = 3.0;

fn hash(seed: u32) -> f32 {
    var x = seed * 747796405u + 2891336453u;
    x = ((x >> ((x >> 28u) + 4u)) ^ x) * 277803737u;
    return f32((x >> 22u) ^ x) / 4294967295.0;
}

fn chance(seed: f32, round: f32, which: u32) -> f32 {
    return hash(bitcast<u32>(seed) ^ (u32(max(round, 0.0)) * 40503u + which * 2654435u));
}

struct Stand {
    at: vec3<f32>,
    right: vec3<f32>,
    up: vec3<f32>,
    ahead: vec3<f32>,
    // How large it is, from 0 where there is nothing of it.
    size: f32,
    // Metres gone.
    gone: f32,
}

fn point(route: Route, i: i32) -> vec3<f32> {
    let count = i32(route.way.y);
    let first = i32(route.way.x);
    if route.how.y == 1.0 {
        return background.points[first + ((i % count) + count) % count].xyz;
    }
    // On in a line beyond its ends.
    if i < 0 {
        return 2.0 * background.points[first].xyz - background.points[first + 1].xyz;
    }
    if i >= count {
        return 2.0 * background.points[first + count - 1].xyz - background.points[first + count - 2].xyz;
    }
    return background.points[first + i].xyz;
}

// Where something is that started this many metres behind the first of its kind.
fn stand(route: Route, behind: f32) -> Stand {
    let group = background.groups[u32(route.how.x)];
    let begins = group.when.x;
    let ends = group.when.y;
    let speed = route.way.w;
    let long = route.way.z;
    let now = background.clock.x;
    var out: Stand;
    out.size = select(0.0, 1.0, now >= begins);
    var time = now;
    if now > ends && group.when.z == HALTS {
        time = ends + BRAKES * (1.0 - exp((ends - now) / BRAKES));
    } else if now > ends && (group.when.z != LEAVES || speed == 0.0) {
        out.size = 0.0;
    }
    var gone = behind;
    if speed != 0.0 {
        if route.how.y == 2.0 {
            gone = (time - begins) * speed - behind;
            out.size *= select(0.0, 1.0, gone >= 0.0 && gone <= long);
        } else {
            let whole = time * speed + behind;
            gone = whole - floor(whole / long) * long;
        }
        if route.how.y != 1.0 {
            // Out of nothing at the start of its way, and into nothing at the end.
            let near = min(gone, long - gone) / long;
            out.size *= smoothstep(0.0, 0.015, near);
            // Whatever would have set out before the group began, or after it ended, isn't there.
            let set_out = time - gone / speed;
            if (begins > 0.0 && set_out < begins) || (group.when.z == LEAVES && set_out > ends) {
                out.size = 0.0;
            }
        }
    }
    out.gone = gone;
    let parts = route.way.y - select(1.0, 0.0, route.how.y == 1.0);
    let x = clamp(gone / long, 0.0, 1.0) * parts;
    let i = i32(min(floor(x), parts - 1.0));
    let t = x - f32(i);
    let a = point(route, i - 1);
    let b = point(route, i);
    let c = point(route, i + 1);
    let d = point(route, i + 2);
    // A smooth line through all of them.
    let p = b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)));
    let way = c - a + t * (2.0 * (2.0 * a - 5.0 * b + 4.0 * c - d) + t * 3.0 * (3.0 * (b - c) + d - a));
    var ahead = normalize(way);
    var up = route.up.xyz;
    if route.how.z == 1.0 {
        // Toward a line along z, as on the inside of a drum.
        up = vec3(route.up.xy - p.xy, 0.0);
    } else if route.how.z == 2.0 {
        ahead = route.up.xyz;
        up = vec3(0.0, 1.0, 0.0);
    }
    var right = normalize(cross(ahead, up));
    up = cross(right, ahead);
    if route.how.w != 0.0 {
        let turn = now * route.how.w + behind;
        let turned = right * cos(turn) + up * sin(turn);
        up = up * cos(turn) - right * sin(turn);
        right = turned;
    }
    out.at = p;
    out.right = right;
    out.up = up;
    out.ahead = ahead;
    return out;
}

fn placed(route: Route, p: vec3<f32>) -> vec3<f32> {
    return (background.groups[u32(route.how.x)].at * vec4(p, 1.0)).xyz;
}

fn faced(route: Route, way: vec3<f32>) -> vec3<f32> {
    return (background.groups[u32(route.how.x)].at * vec4(way, 0.0)).xyz;
}

// What the air between takes of it, and what it puts there.
fn hazed(color: vec3<f32>, p: vec3<f32>, puts: f32) -> vec3<f32> {
@if(DISTANCE_FOG) {
    let way = p - view.world_position;
    let far = length(way);
    // Water swallows one color sooner than another.
    let left = exp(-far * select(vec3(fog.be.x), fog.be, fog.be.y > 0.0));
    var air = fog.base_color.rgb;
    if fog.directional_light_color.a > 0.0 {
        for (var i = 0u; i < lights.n_directional_lights; i++) {
            let light = lights.directional_lights[i];
            let toward = pow(max(dot(way / far, light.direction_to_light), 0.0), fog.directional_light_exponent);
            air += toward * light.color.rgb * view.exposure * fog.directional_light_color.rgb;
        }
    }
    return color * left + air * (1.0 - left) * puts;
}
@else {
    return color;
}
}

@if(!LIGHTS)
struct Solid {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
    @location(3) own: vec3<f32>,
    // Its normal before it was turned.
    @location(4) @interpolate(flat) face: vec3<f32>,
    // How wide a plate is, how many of its windows are lit, how much it glows, and a number of its own.
    @location(5) @interpolate(flat) make: vec4<f32>,
}

@if(!LIGHTS)
@vertex
fn vertex(v: Vertex) -> Solid {
    let vert = decompress_vertex(v, v.instance_index);
    let route = background.routes[u32(vert.uv.x)];
    let its = stand(route, vert.uv.y);
    var p = vert.position;
    var n = vert.normal;
    // A leg swings from its hip.
    let swing = vert.uv_b.x;
    if swing != 0.0 {
        let hip = vert.uv_b.y;
        // As long a step as its legs allow.
        let turn = swing * 0.5 * sin(its.gone / (vert.color.a * 0.62));
        let low = p.y - hip;
        p = vec3(p.x, hip + low * cos(turn) - p.z * sin(turn), p.z * cos(turn) + low * sin(turn));
        n = vec3(n.x, n.y * cos(turn) - n.z * sin(turn), n.z * cos(turn) + n.y * sin(turn));
    }
    let q = p * its.size;
    let world = placed(route, its.at + its.right * q.x + its.up * q.y - its.ahead * q.z);
    var out: Solid;
    out.position = position_world_to_clip(world);
    out.world = world;
    out.normal = normalize(faced(route, its.right * n.x + its.up * n.y - its.ahead * n.z));
    out.color = vert.color.rgb;
    out.own = vert.position;
    out.face = vert.normal;
    out.make = vert.tangent;
    return out;
}

@if(!LIGHTS)
@fragment
fn fragment(in: Solid) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    var color = in.color;
    var glow = in.color * in.make.z;
    // The two ways along this face of it.
    let face = abs(in.face);
    var at = in.own.xy;
    if face.x > face.y && face.x > face.z {
        at = in.own.zy;
    } else if face.y > face.z {
        at = in.own.xz;
    }
    let plate = in.make.x;
    let per_dot = fwidth(at);
    if plate > 0.0 {
        let q = at / plate;
        let wide = per_dot / plate;
        let far = smoothstep(0.12, 0.6, max(wide.x, wide.y));
        // Each row is shifted by its own share.
        let row = floor(q.y);
        let shifted = vec2(q.x * 0.36 + hash(u32(i32(row) + 900)) * 7.0, q.y);
        let cell = vec2<u32>(vec2<i32>(floor(shifted)) + 4000);
        let shade = hash(cell.x * 71u + cell.y * 1009u + u32(in.make.w * 977.0));
        let edge = abs(fract(shifted) - 0.5);
        let line = max(smoothstep(0.492 - wide.x, 0.497, edge.x), smoothstep(0.482 - wide.y, 0.493, edge.y));
        color *= mix((0.84 + 0.26 * shade * shade) * (1.0 - 0.35 * line), 0.9, far);
        if in.make.y > 0.0 && face.y < 0.7 {
            let window = plate * vec2(0.34, 0.28);
            let w = at / window;
            let steps = per_dot / window;
            let near = 1.0 - smoothstep(0.25, 1.0, max(steps.x, steps.y));
            let which = vec2<u32>(vec2<i32>(floor(w)) + 4000);
            let lit = step(hash(which.x * 131u + which.y * 3001u + u32(in.make.w * 733.0)), in.make.y);
            let pane = abs(fract(w) - 0.5);
            let inside = step(pane.x, 0.3) * step(pane.y, 0.2);
            glow += vec3(1.5, 1.15, 0.72) * mix(in.make.y * 0.24, lit * inside, near);
        }
    }
    var light = background.fill.rgb * (0.72 + 0.28 * n.y);
    for (var i = 0u; i < lights.n_directional_lights; i++) {
        let sun = lights.directional_lights[i];
        light += max(dot(n, sun.direction_to_light), 0.0) * sun.color.rgb * view.exposure * 0.3183;
    }
    return vec4(hazed(color * light + glow, in.world, 1.0), 1.0);
}

// The kinds of light. These match `Kind` in background/mod.rs.
@if(LIGHTS)
const DOT = 0.0;
@if(LIGHTS)
const JET = 1.0;
@if(LIGHTS)
const FIRE = 2.0;
@if(LIGHTS)
const SMOKE = 3.0;
@if(LIGHTS)
const TRACER = 4.0;
@if(LIGHTS)
const BEAM = 5.0;
@if(LIGHTS)
const BLAST = 6.0;
@if(LIGHTS)
const GLARE = 7.0;

@if(LIGHTS)
struct Light {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) at: vec2<f32>,
    @location(2) @interpolate(flat) kind: f32,
    // A number of its own, and how far a blast has come.
    @location(3) @interpolate(flat) own: vec2<f32>,
    // The place that the air dims it as if it were at.
    @location(4) @interpolate(flat) mid: vec3<f32>,
}

// A place on one of a war's sides.
@if(LIGHTS)
fn position_of(route: Route, side: f32, a: f32, b: f32, c: f32) -> vec3<f32> {
    let first = u32(route.way.x) + select(0u, 2u, side > 0.5);
    return background.points[first].xyz + background.points[first + 1u].xyz * (vec3(a, b, c) * 2.0 - 1.0);
}

@if(LIGHTS)
@vertex
fn vertex(v: Vertex) -> Light {
    let vert = decompress_vertex(v, v.instance_index);
    let route = background.routes[u32(vert.uv.x)];
    let group = background.groups[u32(route.how.x)];
    let now = background.clock.x;
    let corner = vert.uv_b;
    let kind = vert.normal.z;
    var wide = vert.normal.x;
    var long = vert.normal.y;
    let seed = vert.tangent.x;
    var color = vert.color;
    var show = 1.0;
    var p: vec3<f32>;
    // Which way a ribbon lies, from its head.
    var along = vec3(0.0);
    var own = vec2(seed, 0.0);
    if kind < TRACER {
        let its = stand(route, vert.uv.y);
        show *= its.size;
        let q = vert.position;
        p = placed(route, its.at + its.right * q.x + its.up * q.y - its.ahead * q.z);
        along = normalize(faced(route, -its.ahead));
        // They come on one after another, and go out in the same way.
        let after = vert.tangent.w;
        if route.way.w == 0.0 {
            show = step(group.when.x + after, now);
            let dies = now - group.when.y - after;
            // It flickers before it goes.
            let last = step(hash(u32(max(dies, 0.0) * 14.0) + u32(seed * 9999.0)), 0.5) * step(dies, 0.7);
            show *= select(1.0, last, dies > 0.0);
        }
        // How long from one flash to the next, and how much of that it is lit.
        let beat = vert.tangent.y;
        if beat > 0.0 {
            show *= (1.0 - smoothstep(vert.tangent.z * 0.6, vert.tangent.z, fract(now / beat + seed)));
        }
        if kind == FIRE {
            let quick = now * 7.0 + seed * 90.0;
            let before = hash(u32(quick));
            show *= mix(0.6, 1.0, mix(before, hash(u32(quick) + 1u), fract(quick)));
        } else if kind == SMOKE {
            show = min(show, smoothstep(0.0, 25.0, now - group.when.x + select(0.0, 60.0, group.when.x <= 0.0)));
        }
    } else {
        let round = now / route.way.z + seed;
        let which = floor(round);
        // How long ago this round of it began. The shots of a burst follow each other.
        let since = fract(round) * route.way.z - vert.position.x;
        let began = now - since;
        show *= step(0.0, since) * step(chance(seed, 0.0, 9u), group.when.w);
        show *= select(step(group.when.x, began), 1.0, group.when.x <= 0.0) * step(began, group.when.y);
        let side = vert.tangent.y;
        let source = position_of(route, side, chance(seed, which, 1u), chance(seed, which, 2u), chance(seed, which, 3u));
        if kind == TRACER || kind == BEAM {
            let to = position_of(route, 1.0 - side, chance(seed, which, 4u), chance(seed, which, 5u), chance(seed, which, 6u));
            let far = distance(to, source);
            if kind == TRACER {
                let part = since * route.way.w / far;
                let climb = route.how.z * 4.0;
                p = mix(source, to, part) + vec3(0.0, climb * part * (1.0 - part), 0.0);
                along = normalize(faced(route, (source - to) / far - vec3(0.0, climb * (1.0 - 2.0 * part) / far, 0.0)));
                show *= step(part, 1.0) * smoothstep(0.0, 0.03, part);
            } else {
                p = to;
                along = normalize(faced(route, source - to));
                long = far;
                // Sudden, and then it dies away.
                show *= smoothstep(0.0, 0.06, since) * (1.0 - smoothstep(0.2, 0.75, since));
            }
        } else {
            p = source;
            let part = since / vert.tangent.z;
            let size = 0.35 + 0.65 * chance(seed, which, 7u);
            wide *= size * (0.4 + 0.6 * (1.0 - exp(-part * 5.0)));
            // White at first, then a dying red.
            color = vec4(mix(color.rgb, color.rgb * vec3(0.75, 0.32, 0.14), smoothstep(0.05, 0.6, part)), 0.0);
            show *= step(part, 1.0) * exp(-part * 2.4) * (1.0 - part);
            own.y = part;
            own.x = chance(seed, which, 8u);
            if kind == GLARE {
                wide = vert.normal.x * (0.7 + 0.3 * size);
            }
        }
        p = placed(route, p);
    }
    let to_eye = view.world_position - p;
    let away = length(to_eye);
    // Never thinner than a dot of the picture, but then fainter.
    let pixel = away * 2.0 / (view.clip_from_view[1][1] * view.viewport.w);
    let drawn = max(wide, pixel * 1.3);
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    if kind == JET || kind == TRACER || kind == BEAM {
        let side = normalize(cross(along, to_eye));
        // Seen from its end it is round, and not nothing.
        let flat = abs(dot(along, to_eye / away));
        p += side * corner.x * drawn + along * corner.y * long;
        p += cross(side, to_eye / away) * (corner.y - 0.5) * 2.0 * drawn * smoothstep(0.9, 1.0, flat);
        color = vec4(color.rgb * wide / drawn, color.a);
    } else if kind == SMOKE {
        let side = normalize(cross(vec3(0.0, 1.0, 0.0), to_eye));
        // It leans with the wind, and widens as it climbs.
        p += side * (corner.x * wide * (0.25 + 0.75 * corner.y) + corner.y * corner.y * long * 0.3);
        p.y += corner.y * long;
    } else {
        p += (right * corner.x + up * corner.y) * drawn;
        color = vec4(color.rgb * wide * wide / (drawn * drawn), color.a);
    }
    var out: Light;
    out.position = select(vec4(0.0, 0.0, -1.0, 1.0), position_world_to_clip(p), show > 0.0);
    // Light gets further through the air than what it falls on is seen.
    out.mid = mix(p, view.world_position, 0.35);
    out.color = vec4(color.rgb * select(show, 1.0, kind == SMOKE), color.a * show);
    out.at = corner;
    out.kind = kind;
    out.own = own;
    return out;
}

@if(LIGHTS)
fn noise(p: vec2<f32>) -> f32 {
    let i = vec2<i32>(floor(p)) + 1000;
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    let one = vec2<u32>(i);
    let a = hash(one.x + one.y * 577u);
    let b = hash(one.x + 1u + one.y * 577u);
    let c = hash(one.x + (one.y + 1u) * 577u);
    let d = hash(one.x + 1u + (one.y + 1u) * 577u);
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

// Its alpha is how much it hides of what is behind it. Light hides nothing.
@if(LIGHTS)
@fragment
fn fragment(light: Light) -> @location(0) vec4<f32> {
    var in = light;
    // Smoke takes on the color of the air. Light only grows dim in it.
    in.color = vec4(hazed(in.color.rgb, in.mid, select(0.0, 1.0, in.kind == SMOKE)), in.color.a);
    let off = length(in.at);
    if in.kind == JET || in.kind == TRACER || in.kind == BEAM {
        let across = 1.0 - in.at.x * in.at.x;
        // Bright at its head, and drawn out behind.
        let tail = select(pow(max(1.0 - in.at.y, 0.0), 1.6) * smoothstep(0.0, 0.05, in.at.y), 1.0, in.kind == BEAM);
        return vec4(in.color.rgb * across * across * tail, 0.0);
    }
    if in.kind == SMOKE {
        let rise = background.clock.x * 0.045;
        let q = vec2(in.at.x * 1.6 + in.own.x * 40.0, in.at.y * 5.0 - rise);
        let torn = noise(q * 1.5) * 0.6 + noise(q * 4.0 - vec2(0.0, rise * 2.0)) * 0.4;
        let edge = 1.0 - smoothstep(0.25, 1.0, abs(in.at.x) + (0.55 - torn) * 0.8);
        let thick = edge * smoothstep(0.0, 0.05, in.at.y) * pow(max(1.0 - in.at.y, 0.0), 0.8) * in.color.a;
        return vec4(in.color.rgb * (0.65 + 0.6 * torn) * thick, thick);
    }
    let soft = max(1.0 - off, 0.0);
    if in.kind == BLAST {
        let torn = noise(in.at * 3.5 + in.own.x * 80.0);
        let ball = smoothstep(0.0, 0.5, soft + (torn - 0.6) * (0.25 + in.own.y));
        return vec4(in.color.rgb * (ball * 0.75 + soft * soft * 0.5), 0.0);
    }
    if in.kind == GLARE {
        return vec4(in.color.rgb * soft * soft, 0.0);
    }
    // A hard middle in a soft glow.
    return vec4(in.color.rgb * (soft * soft * 0.35 + smoothstep(0.55, 0.8, soft)), 0.0);
}
