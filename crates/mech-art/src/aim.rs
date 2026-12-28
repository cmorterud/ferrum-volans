//! How a mech takes aim: it bends all of its body toward whom it fights, hunched over for somebody below and leaning back for
//! somebody above, and its arms do the rest, so that a gun points where its shots go.

use bevy::prelude::*;

/// What a mech aims at, for [`crate::mech::Drive`]. All places are in the world.
#[derive(Clone, Copy, Debug, Default)]
pub struct Aims {
    /// Whom the body bends to, and how much it does, 0 to 1.
    pub mark: Option<Vec3>,
    pub bends: f32,
    /// What the guns in the right and in the left hand point at, and how far each is raised, 0 to 1. A hand that has no
    /// say in this is raised with [`crate::mech::Drive::aim`].
    pub hands: [Option<Vec3>; 2],
    pub raised: [f32; 2],
    /// The beams that burn out of them. Whatever else the arms are at, the barrels lie along these.
    pub burns: [Option<Burn>; 2],
    /// The same for the guns in the torso and the racks on the shoulders, if those shoot straight. How far the gates are open says
    /// how much the first do it.
    pub chest: Option<Vec3>,
    pub racks: Option<Vec3>,
    pub racked: f32,
}

/// A beam, for whatever it comes out of.
#[derive(Clone, Copy, Debug)]
pub struct Burn {
    /// The way it goes, of length 1.
    pub way: Vec3,
    /// Where it ends, if it has to get there from wherever the barrel is.
    pub to: Option<Vec3>,
}

impl Burn {
    /// The way out of a barrel that ends at `muzzle`. What is right in front of that is no place to point at, or the barrel would
    /// swing about as the beam goes over it.
    pub fn out_of(&self, muzzle: Vec3) -> Vec3 {
        const RIGHT_IN_FRONT: f32 = 6.0;
        const CLEAR: f32 = 20.0;
        let Some(gap) = self.to.map(|to| to - muzzle) else { return self.way };
        let clear = ((gap.dot(self.way) - RIGHT_IN_FRONT) / (CLEAR - RIGHT_IN_FRONT)).clamp(0.0, 1.0);
        self.way.lerp(gap.normalize_or(self.way), clear).normalize_or(self.way)
    }
}

/// How far each part of the body turns on top of its stance, in degrees: pitch, which is back for a positive one, and yaw, which
/// is to the left.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Bow {
    pub hips: Vec2,
    pub chest: Vec2,
    pub head: Vec2,
    /// How far it goes down on its knees for it, if it stands on them, 0 to 1.
    pub knees: f32,
}

/// What it stands on decides who does the bending.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Footing {
    Ground,
    /// Four legs hold the hips nearly level.
    Four,
    /// In the air all of it tips.
    Air,
}

impl Bow {
    /// The bow for somebody in this direction, as the body sees it. `flat_out` is how much of it is laid out for speed, 0 to 1:
    /// such a one only lifts its guns.
    pub fn toward(way: Vec3, footing: Footing, flat_out: f32) -> Self {
        let way = way.normalize_or(Vec3::NEG_Z);
        let rise = way.y.asin().to_degrees();
        // Straight over or under it there is no left or right.
        let sure = (way.xz().length() * 3.0).min(1.0);
        let aside = (-way.x).atan2(-way.z).to_degrees() * sure;
        let share = 1.0 - 0.75 * flat_out;
        let bend = |of: f32, down: f32, up: f32| (rise * of).clamp(-down, up) * share;
        let (hips, chest) = match footing {
            Footing::Ground => (bend(0.34, 24.0, 10.0), bend(0.5, 38.0, 22.0)),
            Footing::Four => (bend(0.16, 10.0, 6.0), bend(0.55, 42.0, 24.0)),
            Footing::Air => (bend(0.48, 40.0, 26.0), bend(0.38, 32.0, 20.0)),
        };
        let hips_aside = if footing == Footing::Air { (aside * 0.3).clamp(-20.0, 20.0) * share } else { 0.0 };
        let chest_aside = (aside * 0.7).clamp(-36.0, 36.0) * share;
        let head =
            Vec2::new((rise * 0.95 - hips - chest).clamp(-18.0, 30.0), (aside - hips_aside - chest_aside).clamp(-55.0, 55.0));
        Self {
            hips: Vec2::new(hips, hips_aside),
            chest: Vec2::new(chest, chest_aside),
            head,
            knees: if footing == Footing::Ground { (-rise / 70.0).clamp(0.0, 0.55) * share } else { 0.0 },
        }
    }

    pub fn scaled(self, by: f32) -> Self {
        Self { hips: self.hips * by, chest: self.chest * by, head: self.head * by, knees: self.knees * by }
    }
}

/// Bends a joint that a stance has at `pitch`. One that leans forward already goes no further than it would from upright.
pub(crate) fn bent(pitch: f32, bow: f32, most: f32) -> f32 {
    (pitch + bow).max(pitch.min(-most))
}

/// How one arm takes aim, carried from step to step.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Steady {
    /// The way it points, as the body sees it. Nothing until it has aimed.
    way: Option<Vec3>,
    /// How much of a kick there still is in the arm, 0 to 1: it doesn't make up for that.
    pub thrown: f32,
}

impl Steady {
    /// Follows `want`. Something this heavy doesn't snap round.
    pub fn follow(&mut self, want: Vec3, dt: f32) -> Vec3 {
        const FOLLOWS: f32 = 17.0;
        let was = self.way.unwrap_or(want);
        let turn = Quat::from_rotation_arc(was, want);
        let way = (Quat::IDENTITY.slerp(turn, 1.0 - (-FOLLOWS * dt).exp()) * was).normalize_or(want);
        self.way = Some(way);
        way
    }

    /// It points this way, as the body sees it, and goes on from there.
    pub fn hold(&mut self, way: Vec3) {
        self.way = Some(way);
    }

    pub fn rest(&mut self) {
        self.way = None;
    }

    pub fn settle(&mut self, dt: f32) {
        self.thrown = (self.thrown - dt / 0.4).max(0.0);
    }
}

/// The turn about the shoulder that makes a gun point at a place. `from` is the shoulder, `muzzle` the end of the barrel from there,
/// `way` the way it points now, and `chest` how the chest is turned: an arm only goes so far across it. `out` is 1 for a right arm and
/// -1 for a left one.
pub(crate) fn turn_to(to: Vec3, from: Vec3, muzzle: Vec3, way: Vec3, chest: Quat, out: f32) -> Quat {
    /// The sine of the angle that a gun goes across the chest, and the most that an arm is turned.
    const ACROSS: f32 = 0.72;
    const MOST: f32 = 2.2;
    let mut turn = Quat::IDENTITY;
    // The muzzle goes with the arm, so once more from where that is then.
    for _ in 0..3 {
        let gap = to - from - turn * muzzle;
        let near = to - from;
        // Something right in front of the muzzle is no place to aim at from there.
        let gap = if near.length() < 2.0 * muzzle.length() + 4.0 { near } else { gap };
        let mut want = chest.inverse() * gap.normalize_or(way);
        if want.x * out < -ACROSS {
            // As far across as it goes, and in front of the chest.
            let rest = Vec2::new(want.y, -want.z.abs()).normalize_or(Vec2::NEG_Y) * (1.0 - ACROSS * ACROSS).sqrt();
            want = Vec3::new(-ACROSS * out, rest.x, rest.y);
        }
        turn = Quat::from_rotation_arc(way, chest * want.normalize_or(Vec3::NEG_Z));
    }
    let (axis, angle) = turn.to_axis_angle();
    Quat::from_axis_angle(axis, angle.min(MOST))
}

/// The same for something that is bolted on and has little room: it nods and turns no more than `most` radians.
pub(crate) fn nod(way: Vec3, want: Vec3, most: f32) -> Quat {
    let (axis, angle) = Quat::from_rotation_arc(way, want).to_axis_angle();
    Quat::from_axis_angle(axis, angle.min(most))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_bends_down_and_leans_back_and_never_folds_up() {
        let at = |degrees: f32| Vec3::new(0.0, degrees.to_radians().sin(), -degrees.to_radians().cos());
        for footing in [Footing::Ground, Footing::Four, Footing::Air] {
            let (down, up) = (Bow::toward(at(-60.0), footing, 0.0), Bow::toward(at(50.0), footing, 0.0));
            assert!(down.hips.x < 0.0 && down.chest.x < -20.0 && up.chest.x > 10.0, "{footing:?}: {down:?} {up:?}");
            for degrees in -90..=90 {
                let bow = Bow::toward(at(degrees as f32), footing, 0.0);
                assert!(bow.hips.x.abs() + bow.chest.x.abs() < 75.0, "{footing:?} at {degrees}: {bow:?}");
                assert!(bow.hips.y.abs() + bow.chest.y.abs() < 0.1, "{footing:?} at {degrees}: {bow:?}");
            }
            assert_eq!(Bow::toward(Vec3::NEG_Z, footing, 0.0).chest, Vec2::ZERO);
        }
    }

    #[test]
    fn an_arm_turns_until_its_gun_points_at_the_place() {
        let (shoulder, muzzle) = (Vec3::new(4.0, 13.0, 0.0), Vec3::new(0.3, -2.0, -7.0));
        for to in [Vec3::new(0.0, -40.0, -30.0), Vec3::new(20.0, 60.0, -50.0), Vec3::new(-20.0, 10.0, -60.0)] {
            let turn = turn_to(to, shoulder, muzzle, Vec3::NEG_Z, Quat::IDENTITY, 1.0);
            let off = (turn * Vec3::NEG_Z).angle_between(to - shoulder - turn * muzzle);
            assert!(off < 0.03, "{to}: {off}");
        }
        // Not through its own chest, and not round to its back.
        let turn = turn_to(Vec3::new(-90.0, 13.0, 5.0), shoulder, muzzle, Vec3::NEG_Z, Quat::IDENTITY, 1.0);
        let way = turn * Vec3::NEG_Z;
        assert!(way.is_finite() && way.x > -0.75 && way.z < -0.5, "{way}");
    }

    #[test]
    fn a_barrel_lies_along_its_beam_and_does_not_swing_about_right_in_front_of_a_wall() {
        let beam = Burn { way: Vec3::NEG_Z, to: Some(Vec3::new(0.0, 0.0, -90.0)) };
        let muzzle = Vec3::new(4.0, 2.0, -5.0);
        assert!(beam.out_of(muzzle).angle_between(Vec3::new(-4.0, -2.0, -85.0)) < 1e-3);
        let mut was = beam.out_of(muzzle);
        for step in 0..90 {
            let near = Burn { to: Some(Vec3::new(0.0, 0.0, step as f32 - 85.0)), ..beam };
            let way = near.out_of(muzzle);
            assert!(way.angle_between(was) < 0.05 && way.angle_between(beam.way) < 0.3, "{step}: {way}");
            was = way;
        }
        assert_eq!(was, beam.way);
        assert_eq!(Burn { to: None, ..beam }.out_of(muzzle), beam.way);
    }

    #[test]
    fn a_gun_swings_round_without_a_jump_and_gets_there() {
        let mut arm = Steady::default();
        let mut was = arm.follow(Vec3::NEG_Z, 1.0 / 60.0);
        let to = Vec3::new(0.3, -0.9, -0.3).normalize();
        for _ in 0..30 {
            let now = arm.follow(to, 1.0 / 60.0);
            assert!(now.angle_between(was) < 0.4);
            was = now;
        }
        assert!(was.angle_between(to) < 0.02);
    }
}
