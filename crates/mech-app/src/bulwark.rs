//! The light on a shield of steel that is held up in front: a line round its edge, brighter the more it has taken, white for as
//! long as it stops everything, and a ring that runs out from wherever something strikes it.

use bevy::prelude::*;
use mech_art::raised::Face;

use crate::combat::Quads;

/// What there is to say about it.
pub struct State<'a> {
    /// How much of what it can take it has taken, 0 to 1.
    pub worn: f32,
    /// It has just come up, and stops everything.
    pub fresh: bool,
    /// From which way something struck it, seen from the middle of the mech, and how many seconds ago.
    pub blows: &'a [(Vec3, f32)],
}

/// The corners of its outline, as shares of the way to its edges.
const CORNERS: [(f32, f32); 8] =
    [(0.55, 1.0), (1.0, 0.5), (1.0, -0.4), (0.51, -1.0), (-0.51, -1.0), (-1.0, -0.4), (-1.0, 0.5), (-0.55, 1.0)];
/// Seconds that a ring lasts.
const RING: f32 = 0.4;

pub fn draw(face: &Face, state: &State, hot: Vec3, now: f32, view: &Transform, glow: &mut Quads) {
    let ahead = face.up.cross(face.right).normalize_or(Vec3::NEG_Z);
    let at = |across: f32, high: f32| face.middle + ahead * 0.25 + face.right * across + face.up * high;
    let struck = state.blows.iter().map(|(_, age)| (1.0 - age / RING).max(0.0)).fold(0.0, f32::max);
    // The more it has taken, the less steadily it burns.
    let flickers = 1.0 - 0.45 * state.worn * (0.5 + 0.5 * (now * 41.0).sin());
    let bright = if state.fresh { 2.2 } else { (0.5 + 0.5 * state.worn) * flickers + 1.4 * struck };
    let color = if state.fresh { hot * 0.4 + 0.6 } else { hot * 0.6 + 0.2 * struck };
    let edge = |size: f32, half: f32, bright: f32| {
        let corners = CORNERS.iter().chain(&CORNERS[..1]);
        corners.map(|(across, high)| (at(across * size, high * size), half, color.extend(1.0) * bright)).collect::<Vec<_>>()
    };
    glow.band(&edge(1.02, 0.16, bright), 0.35, view);
    glow.band(&edge(1.05, 0.7, bright * 0.22), 0.0, view);
    let reach = face.up.length();
    for (way, age) in state.blows {
        let old = age / RING;
        if old >= 1.0 {
            continue;
        }
        // Where the line that it came along goes through the face, or as near to that as there is any of it.
        let (across, high) = (way.dot(face.right.normalize_or_zero()), way.dot(face.up.normalize_or_zero()));
        let hit = at((across * 1.6).clamp(-0.7, 0.7), (high * 1.6).clamp(-0.7, 0.7));
        glow.spot(hit, 1.2 + 2.6 * (1.0 - old), view, (hot * 0.6 + 0.7).extend(1.0) * (1.0 - old).powi(2));
        glow.ring(
            hit,
            (face.right.normalize_or(Vec3::X), face.up.normalize_or(Vec3::Y)),
            reach * (0.15 + 0.9 * old),
            0.22,
            hot.extend(1.0) * 0.8 * (1.0 - old),
        );
    }
}
