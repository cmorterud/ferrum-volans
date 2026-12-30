//! How a mech carries, aims and steadies a gun that is as long as it is tall. Marlin's rifle has two handles, one behind the
//! other, and Groundswell's cannon a grip at its very end and a post on its left flank, so that no arm lies along it. The pieces
//! are in art/blender/marlin.py and groundswell.py.
//!
//! Verdict's rifle is as long as those and held in one hand, with the arm out along it. The other hand is behind its back. While
//! there is nothing to aim at it stands on its butt, and the hand rests on the barrel. That one is in art/blender/verdict.py.
//!
//! What both hands hold and has none of these pieces is held as the solstice is: see `over_posts` in mech.rs.

use bevy::prelude::*;

use crate::mech::FIST;

/// Half of the bill that clamps a rifle's barrel. Whatever has them is such a rifle.
pub(crate) const RAIL: &str = "rail";
/// A leaf of a collar that stands up round the head for a shot.
pub(crate) const COLLAR: &str = "collar";
/// What throws the empty case out of a rifle for one round at a time. A long gun that has one is held in one hand.
const BOLT: &str = "bolt";
/// How far a leaf lies back when the collar is down, in degrees.
const TURNED_DOWN: f32 = 68.0;
/// What digs in behind the heels of whoever braces for a cannon.
pub(crate) const SPADE: &str = "spade";
/// What a cannon draws on, across the back.
pub(crate) const CELL: &str = "cell";
/// The first stretch of the coils in a cannon at the hip.
const WOUND: &str = "light0";
/// How far each rail swings out when the rifle is steadied, in degrees.
const PARTS: f32 = 1.9;
/// And how far they stand open when it only charges.
const STIRS: f32 = 0.7;
/// How far a spade swings, from folded to in the ground, in degrees.
const DIGS: f32 = 101.0;

/// How a weapon for both hands is held. All of it is as seen from the weapon, or from the chest without its twist.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hold {
    /// Where the fists close round it, right and then left, and how they are turned there.
    pub grips: [Vec3; 2],
    pub fists: [Quat; 2],
    /// Where the hollow of its right fist is, from the wrist. The left one mirrors that.
    pub hollow: Vec3,
    /// How far the chest turns to bring the left shoulder forward for it, in degrees.
    pub twist: f32,
    /// How it is turned while there is nothing to aim at.
    pub carried: Quat,
    /// Whether it points ahead instead while the engines burn.
    pub leads: bool,
    /// How far it moves when it is steadied.
    pub shouldered: Vec3,
    /// How far the head leans to the sight then, in degrees.
    pub sights: Vec3,
    /// How it stands on the ground, if one hand is enough for it.
    pub alone: Option<Alone>,
}

/// A gun that one hand holds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Alone {
    /// Where the fist is on the gun while that stands beside its mech, and where it is then from where it aims.
    pub grip: Vec3,
    pub beside: Vec3,
    /// Where the other wrist is behind the back, from the middle of the chest's joint, and how that hand is turned.
    pub wrist: Vec3,
    pub fist: Quat,
}

impl Hold {
    /// Where a wrist is when its fist closes round `grip` and is turned like this.
    pub fn wrist(&self, left: bool, grip: Vec3, fist: Quat) -> Vec3 {
        grip - fist * (self.hollow * Vec3::new(if left { -1.0 } else { 1.0 }, 1.0, 1.0))
    }

    /// How what these pieces make up is held, if it is one of the long guns.
    pub fn of<'a>(mut pieces: impl Iterator<Item = &'a str> + Clone, coiled: bool) -> Option<Self> {
        if pieces.clone().any(|piece| piece.starts_with(RAIL)) {
            return Some(Self::of_a_rifle());
        }
        if !coiled && pieces.clone().any(|piece| piece == WOUND) {
            return Some(Self::of_a_cannon());
        }
        pieces.any(|piece| piece == BOLT).then(Self::of_one_hand)
    }

    /// How a rifle is held that is aimed with one hand.
    pub fn of_one_hand() -> Self {
        Self {
            grips: [Vec3::new(0.0, -1.2, 0.0); 2],
            fists: [Quat::from_rotation_x(1.25); 2],
            hollow: FIST,
            // The side with the rifle comes ahead.
            twist: 24.0,
            carried: toward(Vec3::new(0.05, 1.0, 0.07), Vec3::NEG_Z),
            leads: true,
            shouldered: Vec3::new(0.0, 0.0, 0.25),
            sights: Vec3::new(-3.0, 0.0, -8.0),
            alone: Some(Alone {
                grip: Vec3::new(0.0, 0.0, -5.5),
                beside: Vec3::new(1.5, -6.2, 2.9),
                wrist: Vec3::new(0.75, 0.75, 2.15),
                fist: Quat::from_rotation_y(-0.35) * Quat::from_rotation_z(1.45),
            }),
        }
    }

    fn of_a_rifle() -> Self {
        Self {
            grips: [Vec3::new(0.0, -0.95, 0.0), Vec3::new(0.0, -0.95, -3.9)],
            fists: [Quat::from_rotation_x(1.25), Quat::from_rotation_y(-0.5) * Quat::from_rotation_x(1.35)],
            hollow: FIST,
            twist: -26.0,
            // Across the chest, with its muzzle high over the left shoulder.
            carried: toward(Vec3::new(-0.62, 0.74, -0.26), Vec3::new(0.3, 0.3, -1.0)),
            leads: true,
            shouldered: Vec3::new(-0.35, 2.2, 0.45),
            sights: Vec3::new(-5.0, 0.0, -13.0),
            alone: None,
        }
    }

    fn of_a_cannon() -> Self {
        Self {
            grips: [Vec3::new(0.0, 0.0, 2.4), Vec3::new(-2.15, 0.3, -1.5)],
            fists: [Quat::from_rotation_x(1.0), Quat::from_rotation_y(-0.95) * Quat::from_rotation_x(1.35)],
            hollow: Vec3::new(-0.537, -1.555, -0.16),
            twist: -42.0,
            // At the hip, with its muzzle a little low.
            carried: toward(Vec3::new(0.05, -0.1, -1.0), Vec3::Y),
            leads: true,
            shouldered: Vec3::new(-0.1, 0.25, 0.5),
            sights: Vec3::new(-7.0, 0.0, 0.0),
            alone: None,
        }
    }
}

fn toward(way: Vec3, up: Vec3) -> Quat {
    Transform::default().looking_to(way, up).rotation
}

/// How far a rail stands open, in degrees, from how much the rifle is charged and steadied.
pub(crate) fn parted(charged: f32, steady: f32) -> f32 {
    (STIRS * charged).max(PARTS * steady)
}

/// How far the leaf `which` of a collar lies back, in degrees. Those behind rise first.
pub(crate) fn laid_back(which: usize, up: f32) -> f32 {
    let late = 0.14 * (2 - which.min(2)) as f32;
    let up = ((up * 1.28 - late).clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2).sin();
    TURNED_DOWN * (1.0 - up)
}

/// How far a spade has swung, in degrees. It comes down fast at the end.
pub(crate) fn dug_in(steady: f32) -> f32 {
    DIGS * steady * steady
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As in art/blender: where the right arm hangs from, how long it is, and where the gun is.
    fn both_hands_reach(hold: Hold, shoulder: Vec3, reach: f32, gun: Vec3) {
        let turned = Quat::from_rotation_y(hold.twist.to_radians());
        for (what, turn, up) in
            [("carried", hold.carried, 0.0), ("aimed", Quat::IDENTITY, 0.0), ("steadied", Quat::IDENTITY, 1.0)]
        {
            for (left, side) in [(false, 1.0), (true, -1.0)] {
                let shoulder = turned * (shoulder * Vec3::new(side, 1.0, 1.0));
                let (grip, fist) = (hold.grips[usize::from(left)], turn * hold.fists[usize::from(left)]);
                let far = shoulder.distance(hold.wrist(left, gun + hold.shouldered * up + turn * grip, fist));
                assert!(far < reach, "{what}: {side} is {far} m away");
            }
        }
    }

    #[test]
    fn both_hands_reach_the_rifle_however_it_is_held() {
        both_hands_reach(Hold::of_a_rifle(), Vec3::new(2.5, 15.0, 0.1), 3.25 + 3.15, Vec3::new(1.85, 12.7, -1.5));
    }

    #[test]
    fn both_hands_reach_the_cannon_however_it_is_held() {
        both_hands_reach(Hold::of_a_cannon(), Vec3::new(4.35, 12.75, 0.1), 3.57 + 3.45, Vec3::new(5.1, 9.9, -3.9));
    }
}
