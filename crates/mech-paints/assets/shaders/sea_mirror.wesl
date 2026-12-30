// What the ice of the frozen sea mirrors, and how well. The ice and the mechs seen in it have to agree
// on this.

const PI = 3.14159265;

// As black_hole.wesl has it, where the sky meets the ice.
fn dust(d: vec3<f32>, hole: vec3<f32>) -> vec3<f32> {
    let warm = pow(max(dot(normalize(vec3(d.x, 0.0, d.z)), normalize(vec3(hole.x, 0.0, hole.z))), 0.0), 7.0);
    return vec3(0.012, 0.021, 0.033) + vec3(0.085, 0.036, 0.018) * warm;
}

// The sky in one direction, blurred by so many radians up and down and to the sides.
fn sky_at(sky: texture_2d<f32>, by: sampler, d: vec3<f32>, blur: vec2<f32>) -> vec3<f32> {
    let u = atan2(d.x, -d.z) / (2.0 * PI) + 0.5;
    let v = (75.0 - degrees(asin(clamp(d.y, -1.0, 1.0)))) / 90.0;
    let c = textureSampleGrad(sky, by, vec2(u, clamp(v, 0.01, 0.99)), vec2(blur.x / (2.0 * PI), 0.0), vec2(0.0, blur.y / (0.5 * PI))).rgb;
    return c * c * 9.0 * smoothstep(0.0, 0.12, v);
}

// The share of light that ice sends back, seen from an angle with this cosine to straight down.
fn mirror_share(facing: f32, rough: f32) -> f32 {
    return 0.02 + (max(1.0 - rough * 1.4, 0.02) - 0.02) * pow(1.0 - facing, 5.0);
}

// Along the wind and across it.
fn downwind(p: vec2<f32>) -> vec2<f32> {
    return vec2(p.x * 0.86 + p.y * 0.51, p.y * 0.86 - p.x * 0.51);
}

struct Cover {
    snow: f32,
    combed: f32,
    drift: f32,
    near: vec3<f32>,
}

// Where the wind left snow: long drifts, all lying the same way.
fn cover_at(maps: texture_2d<f32>, by: sampler, p: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>) -> Cover {
    let wind = downwind(p.xz);
    let wx = downwind(dx.xz);
    let wy = downwind(dy.xz);
    let long = vec2(1.0 / 640.0, 1.0 / 150.0);
    let fine = vec2(0.008, 0.06);
    var out: Cover;
    out.drift = textureSampleGrad(maps, by, wind * long, wx * long, wy * long).b;
    out.combed = textureSampleGrad(maps, by, wind * fine + 0.37, wx * fine, wy * fine).r;
    out.near = textureSampleGrad(maps, by, p.xz / 40.0, dx.xz / 40.0, dy.xz / 40.0).rgb;
    out.snow = smoothstep(0.0, 0.3, out.drift * 1.15 + out.combed * 0.34 + out.near.r * 0.2 - 1.05);
    return out;
}
