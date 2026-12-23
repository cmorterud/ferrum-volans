//! A sea that froze in the middle of a storm, under a black hole. It is made for duels.
//!
//! It is open on purpose: 1,600 m of flat ice with six great waves on it, stopped as they broke, and
//! nothing at all in the middle. What keeps a mech alive here is moving. Each wave leans over its
//! front, so there is room for a mech under it, out of the way of what comes from above. Its back
//! goes up in steps, to land on. The far side sees the same as the near side.

use crate::arena::{Arena, Place, Solid, block};
use crate::math::{Vec3Fp, fp_int};
use crate::props::{self, Prop, PropKind, boxed};

/// A wave that breaks toward +z: the step at its back, its wall, and the lip that hangs over. The
/// lip starts where the wall ends, and is the only block here with nothing under it.
const fn wave_along_x(x: i32, z: i32, long: i32) -> [Solid; 3] {
    [block(x, z - 20, long, 20, 0, 20), block(x, z, long, 20, 0, 36), block(x, z + 9, long, 38, 36, 56)]
}

/// The same, breaking toward +x.
const fn wave_along_z(x: i32, z: i32, long: i32) -> [Solid; 3] {
    [block(x - 20, z, 20, long, 0, 20), block(x, z, 20, long, 0, 36), block(x + 9, z, 38, long, 36, 56)]
}

const WAVES: [[Solid; 3]; 3] = [
    // Either side of the open middle, near enough to reach with one dash.
    wave_along_x(-190, 120, 110),
    wave_along_z(250, 250, 130),
    // And one a long way out, to turn round at full speed.
    wave_along_z(-520, 330, 170),
];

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
    let near: Vec<Solid> = WAVES.iter().flatten().chain(SLABS).copied().collect();
    let all = near.iter().copied().chain(near.iter().map(Solid::across_the_middle)).collect();
    let spawns = [(Vec3Fp::ints(0, 0, 360), 0), (Vec3Fp::ints(0, 0, -360), 0x8000)];
    Arena::new(fp_int(800), fp_int(450), Vec::new(), spawns)
        .on_ice(Place::FrozenSea, all, Vec::new())
        .with_props(props::both_sides(&[], LOOSE))
}
