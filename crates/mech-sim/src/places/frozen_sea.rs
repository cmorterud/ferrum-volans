//! A sea that froze in the middle of a storm, under a black hole. It is made for duels.
//!
//! It is open on purpose: 1,600 m of flat ice with six great waves on it, stopped as they broke, and
//! nothing at all in the middle. What keeps a mech alive here is moving. Each wave leans over its
//! front in the middle, so there is room for a mech under it, out of the way of what comes from above.
//! Its back goes up in terraces, to land on, and its ends run out into the ice. The far side sees the same as the near side.

use crate::arena::{Arena, Place, Solid, block};
use crate::math::{Vec3Fp, fp_int};
use crate::props::{self, Prop, PropKind, boxed};

/// One stretch of a wave, seen from the side with the wave breaking to the right: from where to where
/// each block goes, how low it hangs and how high it stands.
type Stretch = &'static [[i32; 4]];

/// The middle, which has broken: two terraces up its back, its wall, and a lip that hangs over the
/// front, lower at its edge. A mech fits under that.
const BROKEN: Stretch = &[[-42, -26, 0, 12], [-26, -10, 0, 28], [-10, 10, 0, 38], [-10, 20, 38, 56], [20, 28, 34, 50]];
/// Beside it the lip is only beginning to fall.
const BREAKING: Stretch = &[[-40, -25, 0, 10], [-25, -10, 0, 24], [-10, 9, 0, 33], [-10, 17, 33, 47]];
/// Further out the wave still stands up, lower and lower.
const RISING: Stretch = &[[-36, -23, 0, 8], [-23, -10, 0, 20], [-10, 7, 0, 35]];
const LOW: Stretch = &[[-27, -10, 0, 9], [-10, 4, 0, 21]];
const TAIL: Stretch = &[[-20, 0, 0, 9]];

/// A wave with its middle at `x` and `z`, `long` from end to end. It breaks toward +z, or toward +x
/// if it lies `across`. One arm is longer than the other.
fn wave(x: i32, z: i32, long: i32, across: bool) -> Vec<Solid> {
    const ARMS: i32 = 54 + 68;
    let stretches = [
        (TAIL, 13),
        (LOW, 13),
        (RISING, 13),
        (BREAKING, 15),
        (BROKEN, long - ARMS),
        (BREAKING, 19),
        (RISING, 17),
        (LOW, 17),
        (TAIL, 15),
    ];
    let mut solids = Vec::new();
    let mut from = -long / 2;
    for (stretch, wide) in stretches {
        for &[back, front, low, high] in stretch {
            let (near, far) = if across { ([back, from], [front, from + wide]) } else { ([from, back], [from + wide, front]) };
            solids.push(Solid {
                min: Vec3Fp::ints(x + near[0], low, z + near[1]),
                max: Vec3Fp::ints(x + far[0], high, z + far[1]),
            });
        }
        from += wide;
    }
    solids
}

/// Either side of the open middle there is one near enough to reach with one dash, and there is one a
/// long way out, to turn round at full speed.
fn waves() -> Vec<Solid> {
    [wave(-190, 120, 164, false), wave(250, 250, 180, true), wave(-520, 330, 230, true)].concat()
}

/// Slabs of the surface that were pushed up on edge.
const SLABS: &[Solid] = &[block(70, 190, 40, 12, 0, 14), block(-90, 430, 12, 44, 0, 16)];

const LOOSE: &[Prop] = &[
    // Sheets of ice that stand on edge.
    boxed(PropKind::Barrier, -60, 250, 24, 4, 0, 9),
    boxed(PropKind::Barrier, 140, 330, 4, 24, 0, 9),
    boxed(PropKind::Barrier, 380, 90, 4, 24, 0, 9),
    boxed(PropKind::Barrier, -330, 240, 24, 4, 0, 9),
    // Needles of it.
    boxed(PropKind::Mast, 30, 270, 4, 4, 0, 34),
    boxed(PropKind::Mast, -300, 60, 4, 4, 0, 44),
    boxed(PropKind::Mast, 460, 420, 4, 4, 0, 40),
];

pub(crate) fn frozen_sea() -> Arena {
    let near: Vec<Solid> = waves().into_iter().chain(SLABS.iter().copied()).collect();
    let all = near.iter().copied().chain(near.iter().map(Solid::across_the_middle)).collect();
    let spawns = [(Vec3Fp::ints(0, 0, 360), 0), (Vec3Fp::ints(0, 0, -360), 0x8000)];
    Arena::new(fp_int(800), fp_int(450), Vec::new(), spawns)
        .on_ice(Place::FrozenSea, all, Vec::new())
        .with_props(props::both_sides(&[], LOOSE))
}
