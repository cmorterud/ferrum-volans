// The light that the great cannon throws. What is drawn is the far side of a cone, and each pixel adds up what lies
// between that and the eye, a few steps along the way. Behind whatever is in its way it stays dark.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

struct Flood {
    // Where it comes out, and how wide it is there.
    from_: vec4<f32>,
    // The way it goes, and how much wider it gets for each metre.
    way: vec4<f32>,
    // The middle of what is in its way, and how large that is.
    shade: vec4<f32>,
    // How strong it is, how far it has come, its seconds, and 1 for a shot or 0 for the dust before one.
    now: vec4<f32>,
}

@group(3) @binding(0) var<uniform> flood: Flood;

const STEPS = 12;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let eye = view.world_position;
    let a = flood.way.xyz;
    let k = flood.way.w;
    let ends = distance(in.world_position.xyz, eye);
    let d = (in.world_position.xyz - eye) / ends;
    // Where the line goes into the cone, if the eye isn't in it.
    let o = eye - flood.from_.xyz;
    let far0 = dot(o, a);
    let faster = dot(d, a);
    let wide0 = flood.from_.w + k * far0;
    let oo = o - a * far0;
    let dd = d - a * faster;
    let qa = dot(dd, dd) - k * k * faster * faster;
    let qb = dot(oo, dd) - wide0 * k * faster;
    let qc = dot(oo, oo) - wide0 * wide0;
    var begins = 0.0;
    if qc > 0.0 || far0 < 0.0 {
        let root = qb * qb - qa * qc;
        if root > 0.0 && abs(qa) > 0.000001 {
            begins = min((-qb - sqrt(root)) / qa, (-qb + sqrt(root)) / qa);
            if begins < 0.0 { begins = max((-qb - sqrt(root)) / qa, (-qb + sqrt(root)) / qa); }
        }
        begins = clamp(begins, 0.0, ends);
        if far0 < 0.0 && faster > 0.0 { begins = max(begins, -far0 / faster); }
    }
    let side = normalize(cross(a, vec3(0.0, 1.0, 0.0)));
    let up = cross(side, a);
    let shade = flood.shade.xyz - flood.from_.xyz;
    let shade_far = dot(shade, a);
    let shade_off = shade - a * shade_far;
    // Steps are closer together near the eye, where more is seen of it.
    let length_ = max(ends - begins, 0.0);
    var sum = 0.0;
    var core = 0.0;
    let grain = fract(52.9829189 * fract(dot(in.position.xy, vec2(0.06711056, 0.00583715))));
    for (var i = 0; i < STEPS; i++) {
        let x0 = f32(i) / f32(STEPS);
        let x1 = f32(i + 1) / f32(STEPS);
        let x = mix(x0, x1, grain);
        let t = begins + length_ * x * x;
        let part = length_ * (x1 * x1 - x0 * x0);
        let p = o + d * t;
        let far = dot(p, a);
        let off = p - a * far;
        let wide = flood.from_.w + k * max(far, 0.0);
        let out = length(off) / wide;
        if far < 0.0 || out > 1.0 || far > flood.now.y { continue; }
        var dense = pow(1.0 - out * out, 1.8) * 1.5;
        // Nobody is to see where it ends.
        dense *= 1.0 - smoothstep(9500.0, 16500.0, far);
        // Dark behind what stands there, which gets wider like the rest.
        if flood.shade.w > 0.0 && far > shade_far {
            let grows = wide / (flood.from_.w + k * shade_far);
            dense *= smoothstep(0.75, 1.15, length(off - shade_off * grows) / (flood.shade.w * grows));
        }
        // Streaks that race along it.
        let u = dot(off, side) / wide;
        let v = dot(off, up) / wide;
        let runs = far * 0.0016 - flood.now.z * 26.0;
        let streak = sin(u * 17.0 + sin(v * 11.0) * 1.7 + runs) * sin(v * 19.0 + sin(u * 13.0) * 1.3 - runs * 1.31);
        dense *= mix(1.0, 0.72 + 0.62 * streak, flood.now.w);
        sum += max(dense, 0.0) * part / wide;
        core += max(dense, 0.0) * smoothstep(0.45, 0.0, out) * part / wide;
    }
    let bright = 1.0 - exp(-sum * 0.26);
    let hot = 1.0 - exp(-core * 0.62);
    let color = vec3(1.0, 0.52, 0.2) * bright * 1.25 + vec3(1.0, 0.86, 0.66) * hot * 2.6;
    // It adds to what is behind it, and what is thick of it hides that too.
    return vec4(color * flood.now.x, min(bright * flood.now.x, 1.0) * 0.8);
}
