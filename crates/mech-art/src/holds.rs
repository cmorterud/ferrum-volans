//! How a mech carries, aims and steadies a gun that is as long as it is tall. Marlin's rifle has two handles, one behind the
//! other, and Groundswell's cannon two bars, one on either flank. The pieces are in art/blender/marlin.py and groundswell.py.
//!
//! What both hands hold and has none of these pieces is held as the solstice is: see `over_posts` in mech.rs.

use bevy::prelude::*;

/// Half of the bill that clamps a rifle's barrel. Whatever has them is such a rifle.
pub(crate) const RAIL: &str = "rail";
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
}

impl Hold {
    /// How what these pieces make up is held, if it is one of the long guns.
    pub fn of<'a>(mut pieces: impl Iterator<Item = &'a str> + Clone, coiled: bool) -> Option<Self> {
        if pieces.clone().any(|piece| piece.starts_with(RAIL)) {
            return Some(Self::of_a_rifle());
        }
        (!coiled && pieces.any(|piece| piece == WOUND)).then(Self::of_a_cannon)
    }

    fn of_a_rifle() -> Self {
        Self {
            grips: [Vec3::new(0.0, -0.95, 0.0), Vec3::new(0.0, -0.95, -3.9)],
            fists: [Quat::from_rotation_x(1.25), Quat::from_rotation_y(-0.5) * Quat::from_rotation_x(1.35)],
            twist: -26.0,
            // Across the chest, with its muzzle high over the left shoulder.
            carried: toward(Vec3::new(-0.62, 0.74, -0.26), Vec3::new(0.3, 0.3, -1.0)),
            leads: true,
            shouldered: Vec3::new(-0.35, 2.2, 0.45),
            sights: Vec3::new(-5.0, 0.0, -13.0),
        }
    }

    fn of_a_cannon() -> Self {
        Self {
            grips: [Vec3::new(2.75, 0.45, 1.6), Vec3::new(-2.7, 0.55, -3.1)],
            fists: [Quat::from_rotation_x(1.45), Quat::from_rotation_y(-0.65) * Quat::from_rotation_x(1.45)],
            twist: -34.0,
            // At the hip, with its muzzle a little low.
            carried: toward(Vec3::new(0.05, -0.1, -1.0), Vec3::Y),
            leads: true,
            shouldered: Vec3::new(-0.1, 0.25, 0.5),
            sights: Vec3::new(-7.0, 0.0, 0.0),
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
            for (side, grip) in [(1.0, hold.grips[0]), (-1.0, hold.grips[1])] {
                let shoulder = turned * (shoulder * Vec3::new(side, 1.0, 1.0));
                let far = shoulder.distance(gun + hold.shouldered * up + turn * grip);
                assert!(far < reach + 0.5, "{what}: {side} is {far} m away");
            }
        }
    }

    #[test]
    fn both_hands_reach_the_rifle_however_it_is_held() {
        both_hands_reach(Hold::of_a_rifle(), Vec3::new(2.5, 15.0, 0.1), 3.25 + 3.15, Vec3::new(1.85, 12.7, -1.5));
    }

    #[test]
    fn both_hands_reach_the_cannon_however_it_is_held() {
        both_hands_reach(Hold::of_a_cannon(), Vec3::new(4.35, 12.75, 0.1), 3.57 + 3.45, Vec3::new(5.0, 9.9, -1.0));
    }
}
