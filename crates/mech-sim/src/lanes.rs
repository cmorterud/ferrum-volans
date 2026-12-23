//! Lanes: strips of deck that carry along whatever is on them or low over them, the way a moving
//! walkway does. All of a mech's own moves work on one as they do on the ground beside it, and the
//! lane's speed comes on top. Whoever leaves one keeps that speed and coasts.

use crate::math::{Fp, Vec2Fp, Vec3Fp, fp_int, per_tick};

/// How far above the deck a lane still pulls. A jump doesn't get out of it, but a climb does.
pub const REACH: Fp = fp_int(30);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Lane {
    pub min: Vec2Fp,
    pub max: Vec2Fp,
    /// How fast it carries, in metres a second.
    pub flow: Vec2Fp,
}

impl Lane {
    /// Whether a mech with its feet here is carried.
    pub fn carries(&self, at: Vec3Fp) -> bool {
        at.y < REACH && at.x > self.min.x && at.x < self.max.x && at.z > self.min.z && at.z < self.max.z
    }

    /// Its twin on the other side, half way round the middle. It runs the other way.
    pub(crate) fn across_the_middle(&self) -> Self {
        Self { min: -self.max, max: -self.min, flow: -self.flow }
    }
}

/// What the lanes do to a mech in one tick, taken off before it moves and put back after.
pub(crate) struct Ride<'a> {
    lanes: &'a [Lane],
    flow: Option<Vec2Fp>,
}

impl<'a> Ride<'a> {
    /// Before a move: from here to [`Ride::end`], `velocity` is how fast it goes over the lane.
    pub fn begin(lanes: &'a [Lane], position: Vec3Fp, velocity: &mut Vec3Fp) -> Self {
        let flow = lanes.iter().find(|lane| lane.carries(position)).map(|lane| lane.flow);
        if let Some(flow) = flow {
            *velocity = velocity.with_flat(velocity.flat() - flow);
        }
        Self { lanes, flow }
    }

    /// After it: carries the mech along. Says whether that took it off the lane.
    pub fn end(self, position: &mut Vec3Fp, velocity: &mut Vec3Fp) -> bool {
        let Some(flow) = self.flow else { return false };
        // Nothing stands on a lane or near its ends, so this never moves a mech into a wall.
        *position = position.with_flat(position.flat() + Vec2Fp::new(per_tick(flow.x), per_tick(flow.z)));
        *velocity = velocity.with_flat(velocity.flat() + flow);
        !self.lanes.iter().any(|lane| lane.carries(*position))
    }
}
