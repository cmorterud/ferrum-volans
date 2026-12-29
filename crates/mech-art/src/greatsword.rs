//! How a mech carries a sword as long as it is tall, and what the rest of it does as it strikes with that: see
//! mech-sim/src/greatsword.rs for the blows. As long as it keeps its vow the sword hangs on its back in a case, its hands are
//! folded, and it strikes with its fists. The pieces are in art/blender/penitent.py.
//!
//! All places are counted from the middle between the shoulders, and all ways and turns are as seen from the mech, without
//! any lean or twist of its chest.

use bevy::{math::Affine3A, prelude::*};
use std::f32::consts::PI;

/// The two halves of the case. Whatever has them carries its sword like this.
pub(crate) const CASE: &str = "case";
/// What the sword hangs from on the back.
pub(crate) const SADDLE: &str = "saddle";
/// The long plates in the middle of a coat, before and behind.
pub(crate) const APRON: &str = "apron";
pub(crate) const TRAIN: &str = "train";
/// Half of what is locked across the eyes of a helm.
pub(crate) const BAND: &str = "band";
/// How far each half of that swings out, in radians.
pub(crate) const PARTS: f32 = 1.25;
/// The hilt runs on so far behind the right hand to where the left one is, in metres.
pub(crate) const LEFT_GRIP: Vec3 = Vec3::new(0.0, 0.0, 2.15);
/// Where the blade begins, and ends.
pub const ROOT: Vec3 = Vec3::new(0.0, 0.0, -2.6);
pub const TIP: Vec3 = Vec3::new(0.0, 0.0, -14.5);
/// Where the hilt is while the sword is on the back, how far to the side it leans, and how far away from the legs.
const SLUNG: Vec3 = Vec3::new(2.44, 4.6, 3.3);
const LEANS: (f32, f32) = (0.42, 0.13);

/// What it is doing with the sword or its fists. Each blow goes from 0 to 4: to 1 it is raised, to 2 it flashes, to 3 it goes
/// there, and from there on it strikes and comes to rest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Bout {
    #[default]
    Rest,
    /// Level, from behind on the right all round the front.
    Sweep(f32),
    /// From overhead into the ground.
    Cleave(f32),
    /// The right fist, at the end of a lunge.
    Hook(f32),
    /// Both fists into the ground.
    Slam(f32),
    /// The long knife in the right hand, straight ahead.
    Stab(f32),
    /// Both of them, from far out on each side until they lie across each other in front.
    Shear(f32),
    /// A lance, as far ahead as an arm and all of that reach.
    Thrust(f32),
    /// A lance under the arm all the way there, and pushed home at the end.
    Charge(f32),
}

/// Where a hand or a hilt is, and how it is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Held {
    pub at: Vec3,
    pub turn: Quat,
}

/// The sword and both fists, on their way to where they should be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Grasp {
    pub sword: Held,
    pub fists: [Held; 2],
}

impl Default for Grasp {
    fn default() -> Self {
        Self { sword: carried(0.0), fists: [false, true].map(folded) }
    }
}

impl Grasp {
    /// `drawn` is how far the sword is drawn and `fast` how fast the mech goes, both from 0 to 1.
    pub(crate) fn follow(&mut self, bout: Bout, drawn: f32, fast: f32, dt: f32) {
        let share = 1.0 - (-bout.haste() * dt).exp();
        let go = |held: &mut Held, want: Held| {
            held.at = held.at.lerp(want.at, share);
            held.turn = held.turn.slerp(want.turn, share);
        };
        // It comes off the back overhead, and is lowered from there.
        let sword = if drawn < 0.88 { cleaving(0.0) } else { bout.sword(fast) };
        go(&mut self.sword, sword);
        for left in [false, true] {
            go(&mut self.fists[usize::from(left)], bout.fist(left, drawn));
        }
    }
}

impl Bout {
    /// How far the blow itself is done, and how far it has come to rest after that, both 0 to 1.
    pub(crate) fn done(self) -> (f32, f32) {
        let (part, from, to) = match self {
            Self::Rest => return (0.0, 0.0),
            Self::Sweep(part) => (part, 2.98, 3.4),
            Self::Cleave(part) => (part, 2.96, 3.24),
            Self::Hook(part) => (part, 2.85, 3.15),
            Self::Stab(part) => (part, 2.75, 3.05),
            Self::Shear(part) => (part, 2.9, 3.3),
            Self::Thrust(part) => (part, 2.6, 3.0),
            Self::Charge(part) => (part, 2.93, 3.12),
            // This one doesn't go anywhere first, so it is known when it lands.
            Self::Slam(part) => (part, 1.7, 2.95),
        };
        let stays = if matches!(self, Self::Slam(_) | Self::Cleave(_)) { 3.6 } else { 3.5 };
        (ramp(from, to, part), smooth(stays, 4.0, part))
    }

    /// How far it is raised, from 0 to 1.
    fn raised(self) -> f32 {
        match self {
            Self::Rest => 0.0,
            Self::Sweep(part)
            | Self::Cleave(part)
            | Self::Hook(part)
            | Self::Slam(part)
            | Self::Stab(part)
            | Self::Shear(part)
            | Self::Thrust(part)
            | Self::Charge(part) => smooth(0.0, 0.8, part),
        }
    }

    fn sword(self, fast: f32) -> Held {
        let (done, rests) = self.done();
        match self {
            // The arms go with whatever the blade does, and bring it back to where it is carried.
            Self::Sweep(_) if rests == 0.0 => sweeping(done),
            Self::Cleave(_) if rests == 0.0 => cleaving(done),
            Self::Sweep(_) => brought_back(-0.62, rests, fast),
            Self::Cleave(_) => brought_back(0.0, rests, fast),
            _ => carried(fast),
        }
    }

    /// A hand that isn't on the hilt.
    fn fist(self, left: bool, drawn: f32) -> Held {
        let side = if left { -1.0 } else { 1.0 };
        let place =
            |at: Vec3, way: Vec3, palm: Vec3| fist(left, at * Vec3::new(side, 1.0, 1.0), way * Vec3::new(side, 1.0, 1.0), palm);
        let (done, rests) = self.done();
        match self {
            Self::Hook(_) if rests < 0.1 => match (left, done > 0.0) {
                (true, _) => place(Vec3::new(1.9, -1.7, -3.6), Vec3::new(-0.35, 0.75, -0.55), Vec3::NEG_X),
                (_, false) => place(Vec3::new(4.9, -1.3, 2.7), Vec3::new(-0.2, 0.25, -0.95), Vec3::NEG_X),
                _ => place(Vec3::new(-0.4, -0.4, -8.4), Vec3::new(-0.35, 0.0, -0.94), Vec3::NEG_Y),
            },
            Self::Slam(_) if rests < 0.1 => {
                if done > 0.0 {
                    place(Vec3::new(1.0, -7.0, -4.6), Vec3::new(-0.1, -1.0, -0.15), Vec3::NEG_X)
                } else {
                    place(Vec3::new(1.0, 5.8, 0.4), Vec3::new(-0.3, 0.9, 0.3), Vec3::NEG_X)
                }
            }
            // The seals burst, and its arms fly apart.
            _ if drawn > 0.0 => place(Vec3::new(6.6, -3.4, -1.4), Vec3::new(0.45, -0.75, -0.45), Vec3::NEG_Z),
            _ => folded(left),
        }
    }

    /// How far the chest turns to the left for it, how far that and the hips lean back, both in degrees, and how far the
    /// legs give, from 0 to 1.
    pub(crate) fn body(self, drawn: f32) -> (f32, f32, f32) {
        let (done, rests) = self.done();
        let up = self.raised();
        let (from, to) = match self {
            Self::Rest => ((-18.0 * drawn, 0.0, 0.0), (0.0, 0.0, 0.0)),
            Self::Sweep(_) => ((-56.0, 4.0, 0.35), (58.0, -13.0, 0.5)),
            Self::Cleave(_) => ((-10.0, 15.0, 0.1), (4.0, -38.0, 0.85)),
            Self::Hook(_) => ((-48.0, 2.0, 0.3), (46.0, -18.0, 0.45)),
            Self::Slam(_) => ((0.0, 18.0, 0.05), (0.0, -58.0, 1.0)),
            Self::Stab(_) => ((-44.0, 2.0, 0.35), (44.0, -20.0, 0.5)),
            Self::Shear(_) => ((0.0, 10.0, 0.25), (0.0, -26.0, 0.6)),
            Self::Thrust(_) => ((-46.0, 3.0, 0.3), (42.0, -20.0, 0.5)),
            Self::Charge(_) => ((-24.0, -14.0, 0.45), (22.0, -26.0, 0.5)),
        };
        if self == Self::Rest {
            return from;
        }
        let calm = -18.0 * drawn;
        let blow = |from: f32, to: f32, calm: f32| {
            let there = calm + (from - calm) * up;
            let there = there + (to - there) * done;
            there + (calm - there) * rests
        };
        (blow(from.0, to.0, calm), blow(from.1, to.1, 0.0), blow(from.2, to.2, 0.0))
    }

    /// Whether the chest has to be as quick as the arms.
    pub(crate) fn is_struck(self) -> bool {
        self.done().0 > 0.0 && self.done().1 < 0.1
    }

    pub(crate) fn haste(self) -> f32 {
        let (done, rests) = self.done();
        match self {
            Self::Rest => 8.0,
            _ if rests > 0.0 => 9.0,
            _ if done > 0.0 => 60.0,
            _ => 15.0,
        }
    }
}

/// Low on the right with the blade trailing, the faster it goes the straighter.
fn carried(fast: f32) -> Held {
    let at = Vec3::new(2.7, -3.7, -1.5).lerp(Vec3::new(3.3, -3.3, 0.6), fast);
    let way = Vec3::new(0.44, -0.3, 0.85).lerp(Vec3::new(0.24, 0.03, 0.97), fast);
    pointing(at, way, Vec3::NEG_Y)
}

/// From behind on the right, round the front, to behind on the left. It is held far enough out at first that whoever stands
/// before it sees the whole blade.
fn sweeping(done: f32) -> Held {
    let angle = (0.64 - 1.26 * done) * PI;
    let (sin, cos) = (angle * 0.61).sin_cos();
    let way = Vec3::new(angle.sin(), 0.13 - 0.22 * done, -angle.cos());
    // Raised, its flat side shows. It turns over as it goes.
    let tilt = 1.6 * (1.0 - 0.8 * smooth(0.0, 0.3, done));
    pointing(Vec3::new(2.9 * sin, -2.4 - 0.6 * done, -0.9 - 3.7 * cos), way, Vec3::new(-angle.cos(), tilt, -angle.sin()))
}

/// From where a blow ended round the front and the right to where it is carried, or it would go through its own mech.
/// `from` is how far round that was, in half turns to the right.
fn brought_back(from: f32, done: f32, fast: f32) -> Held {
    let angle = (from + (0.85 - from) * done) * PI;
    let (sin, cos) = (angle * 0.61).sin_cos();
    let way = Vec3::new(angle.sin(), -0.1 - 0.2 * done, -angle.cos());
    let edge = Vec3::new(-angle.cos(), 0.0, -angle.sin()).lerp(Vec3::NEG_Y, done);
    let round = pointing(Vec3::new(2.9 * sin, -3.0 - 0.7 * done, -0.9 - 3.7 * cos), way, edge);
    let (there, share) = (carried(fast), smooth(0.7, 1.0, done));
    Held { at: round.at.lerp(there.at, share), turn: round.turn.slerp(there.turn, share) }
}

/// From behind over the head, down in front into the ground.
fn cleaving(done: f32) -> Held {
    let angle = (-0.3 + 0.97 * done) * PI;
    let (sin, cos) = (angle * 0.72).sin_cos();
    let at = Vec3::new(0.35 * (1.0 - done), 5.0 * cos - 1.0 * done, -1.5 - 3.4 * sin);
    pointing(at, Vec3::new(0.0, angle.cos(), -angle.sin()), Vec3::new(0.0, -angle.sin(), -angle.cos()))
}

fn pointing(at: Vec3, way: Vec3, edge: Vec3) -> Held {
    Held { at, turn: Transform::default().looking_to(way, edge).rotation }
}

/// Before the belly, one hand over the other.
fn folded(left: bool) -> Held {
    if left {
        fist(true, Vec3::new(-1.35, -2.75, -3.15), Vec3::new(0.93, -0.32, -0.15), Vec3::Z)
    } else {
        fist(false, Vec3::new(1.3, -3.15, -2.65), Vec3::new(-0.95, -0.28, -0.1), Vec3::Z)
    }
}

/// A hand with the wrist there, the knuckles that way from it, and the palm turned that way.
pub(crate) fn fist(left: bool, wrist: Vec3, way: Vec3, palm: Vec3) -> Held {
    let up = -way.normalize();
    let out = if left { palm } else { -palm };
    let out = out.reject_from_normalized(up).normalize_or(up.any_orthonormal_vector());
    Held { at: wrist, turn: Quat::from_mat3(&Mat3::from_cols(out, up, out.cross(up))) }
}

/// How a hand is turned that closes round a hilt: across the arm that it is at the end of.
pub(crate) fn round_the_hilt(sword: Quat, grip: Vec3, shoulder: Vec3) -> Quat {
    let way = sword * Vec3::NEG_Z;
    Transform::default().looking_to(way, (shoulder - grip).reject_from_normalized(way).normalize_or(sword * Vec3::Y)).rotation
}

/// Where the sword is on the back, `clear` metres further from it than usual, from the middle between the shoulders and as
/// turned as the chest is.
pub(crate) fn on_the_back(clear: f32) -> Affine3A {
    let (side, out) = LEANS;
    let way = Vec3::new(-side, -1.0, out);
    let turn = Transform::default().looking_to(way, Vec3::X).rotation;
    Affine3A::from_rotation_translation(turn, SLUNG + Vec3::Z * clear)
}

/// How far the right hand is on its way to the hilt, how far the sword is off the back, and how far the left hand is on its way
/// to it as well, when it is drawn so far.
pub(crate) fn hands_on(drawn: f32) -> (f32, f32, f32) {
    (smooth(0.12, 0.4, drawn), smooth(0.42, 0.8, drawn), smooth(0.66, 0.9, drawn))
}

/// Where half of the case has gone from where it was shut, and how large it is.
pub(crate) fn opened(right: bool, drawn: f32) -> (Vec3, Quat, bool) {
    let side = if right { 1.0 } else { -1.0 };
    let open = smooth(0.0, 0.13, drawn);
    (Vec3::X * side * 2.4 * open, Quat::from_rotation_y(-0.35 * side * open), drawn < 0.13)
}

fn ramp(from: f32, to: f32, at: f32) -> f32 {
    ((at - from) / (to - from)).clamp(0.0, 1.0)
}

fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let x = ramp(from, to, at);
    x * x * (3.0 - 2.0 * x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn way(held: Held) -> Vec3 {
        held.turn * Vec3::NEG_Z
    }

    #[test]
    fn a_sweep_is_level_and_goes_round_the_front() {
        let (from, to) = (way(sweeping(0.0)), way(sweeping(1.0)));
        assert!(from.x > 0.8 && from.z > 0.3, "it starts behind on the right: {from}");
        assert!(to.x < -0.4 && to.z > 0.1, "it ends on the left: {to}");
        assert!((0..=20).all(|step| way(sweeping(step as f32 / 20.0)).y.abs() < 0.16));
        assert!((1..20).any(|step| way(sweeping(step as f32 / 20.0)).z < -0.98), "it passes straight ahead");
    }

    #[test]
    fn a_cleave_comes_down_from_behind_the_head() {
        let (from, to) = (way(cleaving(0.0)), way(cleaving(1.0)));
        assert!(from.y > 0.4 && from.z > 0.6, "{from}");
        assert!(to.y < -0.4 && to.z < -0.7, "{to}");
    }

    #[test]
    fn both_hands_reach_the_hilt_in_every_blow() {
        for blow in [Bout::Sweep, Bout::Cleave] {
            let mut grasp = Grasp::default();
            grasp.follow(Bout::Rest, 1.0, 0.0, 9.0);
            // About as long as each part of it takes, and then a while at rest.
            for step in 0..240 {
                let part = step as f32 / 60.0;
                let part = (part / 0.4).min(1.0) + ((part - 0.4) / 0.2).clamp(0.0, 1.0) + ((part - 0.6) / 0.4).clamp(0.0, 2.0);
                let bout = blow(part);
                grasp.follow(bout, 1.0, 0.0, 1.0 / 60.0);
                let (twist, ..) = bout.body(1.0);
                let sword = grasp.sword;
                for (side, grip) in [(1.0, Vec3::ZERO), (-1.0, LEFT_GRIP)] {
                    let shoulder = Quat::from_rotation_y(twist.to_radians()) * Vec3::X * 4.05 * side;
                    let far = shoulder.distance(sword.at + sword.turn * grip);
                    assert!(far < 7.6, "{bout:?}: {side} is {far} m away");
                }
            }
        }
    }

    #[test]
    fn it_never_goes_through_its_own_mech_on_the_way_back() {
        for blow in [Bout::Sweep, Bout::Cleave] {
            for step in 0..=50 {
                let sword = blow(3.5 + step as f32 / 100.0).sword(0.0);
                // Half way to the point, as seen from above.
                let at = (sword.at + way(sword) * 7.0).with_y(0.0);
                assert!(at.x > 1.0 || at.z < -1.5 || at.length() > 5.5, "{:?}: {at}", blow(3.5 + step as f32 / 100.0));
            }
        }
    }

    #[test]
    fn a_blow_begins_and_ends_at_rest() {
        for bout in [Bout::Sweep, Bout::Cleave, Bout::Hook, Bout::Slam] {
            for part in [0.0, 4.0] {
                let (now, rest) = (bout(part).body(1.0), Bout::Rest.body(1.0));
                assert!(
                    (now.0 - rest.0).abs() + (now.1 - rest.1).abs() + (now.2 - rest.2).abs() < 1e-3,
                    "{:?}: {now:?}",
                    bout(part)
                );
            }
            assert!(!bout(1.5).is_struck() || matches!(bout(1.5), Bout::Slam(_)), "it waits until it is there");
            assert!(bout(3.3).is_struck());
        }
    }
}
