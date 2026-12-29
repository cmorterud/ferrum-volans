//! How what a mech holds burns away as it draws its blade, and comes back out of its hands once that is put away. The fire runs
//! from both ends of a gun to the hand that holds it, and a moment later the blade is lit there.
//!
//! Nothing is taken apart for that. What the fire has passed is pressed flat against it by the shader (battle.wesl), which reads
//! from the tag of a part where the fire is, so it costs nothing while it doesn't burn.

use bevy::{math::Affine3A, prelude::*};

/// The places along a part that its tag can tell, in metres from where it hangs. This matches battle.wesl.
const LEAST: f32 = -26.0;
const MOST: f32 = 14.0;
const STEPS: f32 = 127.0;
/// Set in the tag of a part that burns. The seven bits below it are the flash of a hit otherwise.
const BURNS: u32 = 1 << 23;
/// Set if the fire runs up and down it, and not along the way it points.
const UPRIGHT: u32 = 1 << 15;
/// How far ahead of the fire metal glows, in metres.
const GLOWS: f32 = 2.4;
/// Where an arm carries what is strapped to it, from the elbow.
pub(crate) const STRAPPED: Vec3 = Vec3::new(0.0, -1.5, 0.0);

/// Something that a mech holds, with all that is fixed to it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Carried {
    /// Which part the rest of it hangs from.
    pub root: usize,
    /// Which part carries it, a hand or a forearm, and where on that.
    pub by: usize,
    pub on: Vec3,
    /// The box round all of it, as seen from its root.
    pub low: Vec3,
    pub high: Vec3,
}

/// Where the fire is that runs over something a mech holds.
#[derive(Clone, Copy, Debug)]
pub struct Fire {
    /// Its two ends, and the place between them where both are going.
    pub ends: [Vec3; 2],
    pub to: Vec3,
    /// How much of the way there is behind it, from 0 to 1.
    pub done: f32,
}

impl Carried {
    /// A tower of a shield is longest from its top to its bottom.
    fn upright(&self) -> bool {
        let long = self.high - self.low;
        long.y > long.z
    }

    fn axis(&self) -> Vec3 {
        if self.upright() { Vec3::Y } else { Vec3::Z }
    }

    /// Where the two fronts are along it, with the hand at `grip`, all as seen from its root.
    fn fronts(&self, grip: Vec3, done: f32) -> [f32; 2] {
        // It is slow to catch, and quick to be gone.
        let gone = done.powf(1.6);
        let along = |at: Vec3| at.dot(self.axis());
        // One behind its end has nowhere to go but there.
        let to = along(grip).clamp(along(self.low), along(self.high));
        [along(self.low) - GLOWS, along(self.high) + GLOWS].map(|end| end + (to - end) * gone)
    }

    /// The bits that tell the shader of a part of it where the fire is. `root` and `part` are where those are, and `hand` is
    /// where the fire goes.
    pub fn tag(&self, root: Affine3A, part: Affine3A, hand: Vec3, done: f32) -> u32 {
        let own = part.inverse() * root;
        let fronts = self.fronts(root.inverse().transform_point3(hand), done);
        let [front, back] = fronts.map(|at| {
            let at = own.transform_point3(self.axis() * at).dot(self.axis());
            (((at - LEAST) / (MOST - LEAST)).clamp(0.0, 1.0) * STEPS).round() as u32
        });
        BURNS | front << 8 | back << 16 | if self.upright() { UPRIGHT } else { 0 }
    }

    /// Whether a tag can tell of a place this far along a part of it.
    #[cfg(test)]
    pub fn reaches(&self, at: Vec3) -> bool {
        (LEAST..=MOST).contains(&at.dot(self.axis()))
    }

    pub fn fire(&self, root: Affine3A, hand: Vec3, done: f32) -> Fire {
        let (middle, axis) = ((self.low + self.high) / 2.0, self.axis());
        let ends = self.fronts(root.inverse().transform_point3(hand), done).map(|at| {
            let at = at.clamp(self.low.dot(axis), self.high.dot(axis));
            root.transform_point3(middle * (Vec3::ONE - axis) + axis * at)
        });
        Fire { ends, to: hand, done }
    }
}

/// How large what is left of it is. The last of it is drawn into the hand.
pub(crate) fn size(done: f32) -> f32 {
    // Counted from the end, so that in the end it is nothing at all, and not a crumb.
    let left = ((1.0 - done) / 0.28).clamp(0.0, 1.0);
    left * (2.0 - left)
}

/// How large a link is of a belt that leads to a gun. They go one after another, from the gun on.
pub(crate) fn link(which: usize, links: usize, done: f32) -> f32 {
    let late = 1.0 - (which + 1) as f32 / links.max(1) as f32;
    1.0 - ((done * 1.8 - 0.8 * late - 0.1) / 0.3).clamp(0.0, 1.0)
}

/// The bits of a tag for how white a part is from a hit, from 0 to 1.
pub(crate) fn flash(white: f32) -> u32 {
    ((white.clamp(0.0, 1.0) * STEPS) as u32) << 16
}

/// The tag of a part that is cut off a mech, as if nothing of it burned.
pub(crate) fn put_out(tag: u32) -> u32 {
    // Not the flash of the blow that was too much either, which would stay.
    if tag & BURNS != 0 { tag & 0xff00_00ff } else { tag & 0xff00_ffff }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RIFLE: Carried =
        Carried { root: 0, by: 0, on: Vec3::ZERO, low: Vec3::new(-1.0, -1.0, -18.0), high: Vec3::new(1.0, 2.0, 5.0) };

    /// As the shader reads it.
    fn read(tag: u32) -> [f32; 2] {
        [(tag >> 8) & 127, (tag >> 16) & 127].map(|at| LEAST + (MOST - LEAST) * at as f32 / STEPS)
    }

    #[test]
    fn the_fire_begins_past_both_ends_and_meets_in_the_hand() {
        let hand = Vec3::new(0.0, -0.5, 1.0);
        let tag = |done| RIFLE.tag(Affine3A::IDENTITY, Affine3A::IDENTITY, hand, done);
        let [front, back] = read(tag(0.0));
        assert!(front < -18.0 - 1.0 && back > 5.0 + 1.0, "all of it is there: {front} to {back}");
        let [front, back] = read(tag(1.0));
        assert!((front - 1.0).abs() < 0.2 && (back - 1.0).abs() < 0.2, "{front} to {back}");
        assert!(tag(0.5) & BURNS != 0 && tag(0.5) & UPRIGHT == 0);
        assert_eq!((size(0.0), size(1.0)), (1.0, 0.0));
    }

    #[test]
    fn every_part_of_it_has_the_fire_in_the_same_place() {
        let gun = Affine3A::from_rotation_translation(Quat::from_rotation_y(0.7), Vec3::new(40.0, 9.0, -3.0));
        let (hand, off) = (gun.transform_point3(Vec3::Z), Vec3::new(0.0, 1.0, -6.0));
        let whole = read(RIFLE.tag(gun, gun, hand, 0.6));
        let barrel = read(RIFLE.tag(gun, gun * Affine3A::from_translation(off), hand, 0.6));
        for (whole, barrel) in whole.into_iter().zip(barrel) {
            assert!((whole - (barrel + off.z)).abs() < 0.35, "{whole} and {barrel}");
        }
    }

    #[test]
    fn a_belt_goes_from_the_gun_on() {
        for step in 0..=20 {
            let done = step as f32 / 20.0;
            let sizes: Vec<f32> = (0..5).map(|which| link(which, 5, done)).collect();
            assert!(sizes.is_sorted_by(|one, next| one >= next), "{sizes:?}");
        }
        assert!((0..5).all(|which| link(which, 5, 0.0) == 1.0 && link(which, 5, 1.0) == 0.0));
    }

    #[test]
    fn what_is_cut_off_does_not_burn_on() {
        let tag = 0x0700_0021 | RIFLE.tag(Affine3A::IDENTITY, Affine3A::IDENTITY, Vec3::ZERO, 0.4);
        assert_eq!(put_out(tag), 0x0700_0021);
        assert_eq!(put_out(0x0700_4021 | flash(1.0)), 0x0700_4021);
        assert_eq!(flash(1.0) & BURNS, 0, "a hit sets nothing on fire");
    }
}
