//! Things that hang from a mech or stand on a spring, and swing by themselves: aerials and cables. Each is a rod
//! that is held at one end, or, held at both, turns about the line between them.

use bevy::prelude::*;

/// What moves such things: how the mech that carries them goes, and what it goes through.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Moves {
    /// Its speed, and how much that changes in a second.
    pub going: Vec3,
    pub change: Vec3,
    /// How strongly things fall.
    pub fall: f32,
    pub time: f32,
}

#[derive(Clone, Debug)]
pub struct Swing {
    /// Where its free end points at rest, as seen from what it hangs from.
    rest: Vec3,
    /// The line it turns about, if it is held at both ends.
    about: Option<Vec3>,
    /// How strongly it wants to go back there, how much it falls, how much of the wind it catches, and how fast it
    /// comes to rest.
    stiff: f32,
    weight: f32,
    catches: f32,
    calms: f32,
    /// How far it can go, in radians.
    most: f32,
    /// The way out from what it hangs round, which it doesn't swing into, and how much it is flung out that way: as
    /// seen from what it hangs from.
    out: Vec3,
    pub(crate) flung: Vec3,
    /// Where it points in the world, and how fast that changes.
    way: Vec3,
    speed: Vec3,
}

impl Swing {
    const STILL: Self = Self {
        rest: Vec3::Y,
        about: None,
        stiff: 0.0,
        weight: 0.0,
        catches: 0.0,
        calms: 1.0,
        most: 1.0,
        out: Vec3::ZERO,
        flung: Vec3::ZERO,
        way: Vec3::ZERO,
        speed: Vec3::ZERO,
    };

    /// A long rod on a spring.
    pub(crate) fn rod() -> Self {
        Self { stiff: 70.0, weight: 0.1, catches: 0.34, calms: 1.6, most: 0.85, ..Self::STILL }
    }

    /// A thick hose that hangs down.
    pub(crate) fn hose() -> Self {
        Self { rest: Vec3::NEG_Y, weight: 0.42, catches: 0.13, calms: 1.1, most: 1.35, ..Self::STILL }
    }

    /// A bundle of them with both ends held, one ahead of the other.
    pub(crate) fn loops() -> Self {
        Self { about: Some(Vec3::Z), most: 0.7, stiff: 6.0, weight: 0.3, ..Self::hose() }
    }

    /// The upper or the lower half of a heavy cable, one of many round a mech.
    pub(crate) fn cable(out: Vec3, lower: bool) -> Self {
        let out = out.with_y(0.0).normalize_or_zero();
        let (catches, most) = if lower { (0.12, 1.1) } else { (0.085, 0.95) };
        Self { stiff: 2.0, catches, calms: 1.5, most, out, ..Self::hose() }
    }

    /// Something that hangs from the hips, too heavy to go far.
    pub(crate) fn keel() -> Self {
        Self { stiff: 22.0, catches: 0.09, calms: 2.4, most: 0.7, ..Self::hose() }
    }

    /// Strikes at something that way, in the world.
    pub(crate) fn lash(&mut self, way: Vec3) {
        self.speed += way * 15.0;
    }

    /// Moves it on by one step, and says how it is turned next to what it hangs from, which is turned like `body`.
    pub(crate) fn step(&mut self, body: Quat, moves: &Moves, dt: f32) -> Quat {
        let rest = body * (self.rest + self.flung).normalize_or(self.rest);
        if self.way == Vec3::ZERO {
            self.way = rest;
        }
        let gust = Vec3::new((moves.time * 5.1).sin(), 0.4 * (moves.time * 7.7).sin(), (moves.time * 4.3 + 1.0).sin());
        // It flutters in the wind.
        let wind = -moves.going + gust * (2.0 + 0.16 * moves.going.length());
        let push = (wind * self.catches).clamp_length_max(60.0) - (moves.change * 0.4).clamp_length_max(70.0);
        let pull = push + Vec3::NEG_Y * moves.fall * self.weight + rest * (self.stiff + 70.0 * self.flung.length());
        // Only what is across it turns it.
        self.speed += pull.reject_from_normalized(self.way) * dt;
        self.speed *= (-self.calms * dt).exp();
        self.way = (self.way + self.speed * dt).normalize_or(rest);
        if let Some(about) = self.about {
            self.way = self.way.reject_from_normalized(body * about).normalize_or(rest);
        }
        // Not into what it hangs round.
        let out = body * self.out;
        let inward = -self.way.dot(out) - 0.2;
        if inward > 0.0 {
            self.way = (self.way + out * inward).normalize_or(rest);
            self.speed += out * (-self.speed.dot(out)).max(0.0);
        }
        let far = rest.angle_between(self.way);
        if far > self.most {
            self.way = rest.rotate_towards(self.way, self.most);
            // It strikes whatever keeps it there.
            self.speed *= 0.4;
        }
        self.speed = self.speed.reject_from_normalized(self.way).clamp_length_max(25.0);
        let turned = Quat::from_rotation_arc(self.rest, (body.inverse() * self.way).normalize_or(self.rest));
        if turned.is_finite() { turned } else { Quat::IDENTITY }
    }

    /// Goes on from how another one hangs.
    pub(crate) fn take_over(&mut self, other: &Self) {
        (self.way, self.speed) = (other.way, other.speed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STILL: Moves = Moves { going: Vec3::ZERO, change: Vec3::ZERO, fall: 22.0, time: 0.0 };

    /// Which way it points on the whole once it is used to that. It never quite comes to rest in the wind.
    fn after(mut swing: Swing, body: Quat, moves: Moves) -> Vec3 {
        let mut sum = Vec3::ZERO;
        for step in 0..600 {
            let turn = swing.step(body, &Moves { time: step as f32 / 60.0, ..moves }, 1.0 / 60.0);
            assert!(turn.is_finite());
            if step >= 300 {
                sum += body * turn * swing.rest;
            }
        }
        sum.normalize()
    }

    #[test]
    fn a_hose_hangs_down_and_streams_behind() {
        let tilted = Quat::from_rotation_x(0.5);
        assert!(after(Swing::hose(), tilted, STILL).angle_between(Vec3::NEG_Y) < 0.25);
        let fast = Moves { going: Vec3::NEG_Z * 120.0, ..STILL };
        assert!(after(Swing::hose(), Quat::IDENTITY, fast).z > 0.7);
    }

    #[test]
    fn an_aerial_bends_but_not_all_the_way() {
        let fast = Moves { going: Vec3::NEG_Z * 300.0, ..STILL };
        let way = after(Swing::rod(), Quat::IDENTITY, fast);
        assert!(way.z > 0.2 && way.y > 0.6, "{way}");
        assert!(after(Swing::rod(), Quat::IDENTITY, STILL).y > 0.98);
    }

    #[test]
    fn a_bundle_held_at_both_ends_turns_about_them() {
        let fast = Moves { going: Vec3::new(-90.0, 0.0, -200.0), ..STILL };
        let way = after(Swing::loops(), Quat::IDENTITY, fast);
        assert!(way.z.abs() < 0.01 && way.x > 0.1, "{way}");
    }
}
