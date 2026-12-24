//! The needles out of a mech's spines: darts that trail light on their way out, then a fan of them that stands round
//! whoever they are for with every point turned in, and the streaks as they close. While they hang there, thin lines
//! run in from their points and meet where they will. That is what to get away from.

use crate::art::Drawn;
use crate::combat::Quads;
use crate::sim::vec3;
use bevy::prelude::*;
use mech_art::mech::Mech as Body;
use mech_sim::{Bristling, Projectile, Quill};

/// How long a needle is.
const LONG: f32 = 9.0;
/// Streaks are at most this long.
const STREAK: f32 = 46.0;

fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// One needle. `at` is where its middle is, and `hot` the color it glows in.
pub(crate) fn draw(shot: &Projectile, quill: Quill, at: Vec3, hot: Vec3, view: &Transform, glow: &mut Quads) {
    let (velocity, off) = (vec3(shot.velocity), vec3(shot.off));
    let flies = velocity.normalize_or(Vec3::Y);
    let (color, white) = (hot.extend(1.0), Vec4::splat(5.0));
    match quill {
        Quill::Opens(done) => {
            let done: f32 = done.to_num();
            // It leaves point first, and turns over to look at the middle of the fan.
            let inward = (-off).normalize_or(flies);
            let turned = smooth(0.45, 0.95, done);
            let way =
                (flies * (1.0 - turned) + inward * turned).try_normalize().unwrap_or_else(|| flies.any_orthonormal_vector());
            dart(at, way, (color * 0.9, white * (0.35 + 0.3 * done)), view, glow);
            glow.spot(at - way * LONG * 0.5, 1.7, view, color * 0.5);
        }
        Quill::Hangs(done) => {
            let (done, inward) = (done.to_num::<f32>(), flies);
            // It flashes as it stops, sinks, and is at its brightest as it goes.
            let flash = (1.0 - smooth(0.0, 0.3, done)).max(smooth(0.55, 1.0, done));
            dart(at, inward, (color * (1.0 + 0.8 * flash), white * (0.7 + 0.5 * flash)), view, glow);
            let point = at + inward * LONG * 0.5;
            glow.spot(point, 2.0 + 3.8 * flash, view, color * (0.4 + 0.6 * flash));
            glow.spot(point, 0.8 + 1.2 * flash, view, white * (0.5 + 0.5 * flash));
            // The line runs in to the middle, and stays.
            let reach = (off.length() - LONG * 0.5).max(0.0) * smooth(0.0, 0.45, done);
            glow.stripe(point, point + inward * reach, (0.45, 0.16), (0.3, 0.7), view, (color * 0.9, color * 0.35));
            // A piece of the rim to each side. Together they are the half circle that the needles stand on.
            let level = off.with_y(0.0).normalize_or(Vec3::X);
            let along = (level * -off.y + Vec3::Y * off.dot(level)).normalize_or(Vec3::Y);
            let far = off.length() * 0.21 * smooth(0.0, 0.25, done);
            for side in [-1.0, 1.0] {
                glow.stripe(at, at + along * side * far, (0.5, 0.1), (0.3, 0.7), view, (color * 0.6, color * 0.1));
            }
        }
        Quill::Strikes => {
            let come = vec3(shot.position).distance(at).max(1.0) + (velocity.length() * f32::from(shot.age) / 60.0).min(STREAK);
            let tail = at - flies * come.min(STREAK);
            glow.stripe(tail, at + flies * LONG * 0.5, (0.4, 2.6), (0.1, 0.9), view, (color * 0.2, color));
            glow.stripe(tail, at + flies * LONG * 0.5, (0.15, 0.95), (0.2, 0.9), view, (color * 0.3, white));
            glow.spot(at + flies * LONG * 0.3, 3.2, view, color * 0.8);
        }
    }
}

/// Thick in the middle and pointed at both ends.
fn dart(at: Vec3, way: Vec3, (color, core): (Vec4, Vec4), view: &Transform, glow: &mut Quads) {
    let (back, waist, front) = (at - way * LONG * 0.5, at - way * LONG * 0.12, at + way * LONG * 0.5);
    for (half, paint) in [(1.25, color), (0.5, core)] {
        glow.stripe(back, waist, (0.05, half), (0.2, 0.5), view, (paint * 0.3, paint));
        glow.stripe(waist, front, (half, 0.06), (0.5, 0.8), view, (paint, paint));
    }
}

/// The ends of the spines light up one after another before the needles leave.
pub(crate) fn draw_tips(bristling: Bristling, (_, body): (&Drawn, &Body), hot: Vec3, view: &Transform, glow: &mut Quads) {
    let on = bristling.on.to_num::<f32>();
    for (spine, _, at, way) in body.tips() {
        if !bristling.all && !(3..5).contains(&spine) {
            continue;
        }
        let lit = smooth(0.0, 0.45, on * 1.5 - 0.1 * spine as f32 - 0.05);
        if lit > 0.02 {
            glow.stripe(
                at - way * 5.0,
                at + way * 1.5,
                (0.1, 0.9),
                (0.2, 0.8),
                view,
                ((hot * 0.1).extend(1.0) * lit, hot.extend(1.0) * lit),
            );
            glow.spot(at, 0.8 + 2.6 * lit, view, hot.extend(1.0) * (0.7 * lit));
            glow.spot(at, 0.3 + 0.9 * lit, view, Vec4::splat(4.5) * lit);
        }
    }
}
