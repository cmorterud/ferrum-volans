//! The edge of space over the night side of a planet, among what is left of the fortress that came down there. Two
//! mechs fall through it. Only a mission goes here. There is no ground, and what that is like is in `space.rs`.
//!
//! The wreckage falls with them, so it hangs there as if it stood still. It doesn't last: some of it goes while they
//! still have their guns, and by the time they only have their blades there is nothing left but the two of them.

use crate::arena::{Arena, Place, Solid};
use crate::hulks::Hulk;
use crate::math::{Vec3Fp, fp_int};
use crate::places::gravamen::{Lies, SECTIONS};
use crate::space::Space;

/// How far play goes to each side of the middle, and up. The fire shuts long before that: see `plunge.rs`.
const HALF: i32 = 1_800;
const CEILING: i32 = 2_400;
/// The middle of it all.
pub(crate) const MIDDLE: Vec3Fp = Vec3Fp::ints(0, CEILING / 2, 0);

/// Where the player begins, and whoever waits there.
pub(crate) const START: Vec3Fp = Vec3Fp::ints(0, CEILING / 2 - 8, 330);
pub(crate) const RIVAL: Vec3Fp = Vec3Fp::ints(0, CEILING / 2 - 8, -330);

/// How often some of the wreckage goes.
pub(crate) const STAGES: usize = 3;

struct Wreck {
    /// Which section of the fortress it was.
    name: &'static str,
    /// From the middle, and its yaw, pitch and roll in degrees.
    at: [i32; 3],
    turn: [i32; 3],
    /// It goes with this stage, from 1.
    goes: usize,
}

const fn wreck(name: &'static str, at: [i32; 3], turn: [i32; 3], goes: usize) -> Wreck {
    Wreck { name, at, turn, goes }
}

/// Off the line between the two, so that they see each other from the start, and with room for a mech between any two.
const WRECKS: &[Wreck] = &[
    // Two of the horns of its head, one over the other's shoulder.
    wreck("tusk", [-330, 200, -60], [24, 18, 14], 3),
    wreck("tusk", [330, -230, 60], [128, -26, 22], 2),
    // Doors out of its hull, to fly through.
    wreck("lock_c", [150, 150, -210], [205, 16, -14], 2),
    wreck("lock_b", [-148, -231, 226], [93, 15, 23], 3),
    wreck("lock_a", [420, 210, -330], [64, 30, 40], 1),
    // Further out.
    wreck("tusk", [-470, -190, -390], [300, 34, -40], 1),
    wreck("collar", [60, -420, -250], [38, 24, 62], 2),
    wreck("collar", [170, 430, 330], [150, -40, 20], 1),
    // What stood guard in front of it.
    wreck("picket", [70, 40, 90], [20, 30, 12], 3),
    wreck("picket", [-90, 70, -120], [80, -24, 34], 3),
    wreck("picket", [80, -120, -30], [140, 18, -30], 2),
    wreck("picket", [-60, -90, 60], [10, -40, 8], 1),
];

/// The blocks of a section, seen from its own middle.
fn blocks(name: &str) -> Vec<Solid> {
    let section = SECTIONS.iter().find(|section| section.name == name && section.lies == Lies::AsBuilt);
    let section = section.expect("a section of the fortress");
    section.solids().map(|solid| Solid { min: solid.min - section.at, max: solid.max - section.at }).collect()
}

/// The place once so many stages of its wreckage are gone.
pub(crate) fn arena(gone: usize) -> Arena {
    let left = WRECKS.iter().filter(|wreck| wreck.goes > gone);
    let hulks = left.map(|wreck| {
        let [x, y, z] = wreck.at;
        Hulk::new(wreck.name, &blocks(wreck.name), MIDDLE + Vec3Fp::ints(x, y, z), wreck.turn)
    });
    let hulks = hulks.collect();
    let starts = [(START, 0), (RIVAL, 0x8000)];
    let space = Space { edge: fp_int(150) };
    Arena::new(fp_int(HALF), fp_int(CEILING), Vec::new(), starts).in_space(Place::Karman, space, hulks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Fp;

    #[test]
    fn the_two_see_each_other_and_have_room() {
        let arena = arena(0);
        for step in 0..=20 {
            let at = START + (RIVAL - START).scaled(Fp::from_num(step) / 20) + Vec3Fp::up(fp_int(8));
            let near = arena.hulks.iter().find(|hulk| hulk.is_near(at, fp_int(26)));
            assert!(near.is_none(), "{} is in the way at {at:?}", near.unwrap().name);
        }
    }

    #[test]
    fn a_mech_fits_between_any_two_wrecks() {
        let arena = arena(0);
        let inside = |hulk: &Hulk, other: &Hulk| {
            let steps = |from: Fp, to: Fp| {
                let count = ((to - from) / 12).to_num::<i32>() + 1;
                (0..=count).map(move |step| from + (to - from) * step / count)
            };
            hulk.blocks.iter().any(|block| {
                steps(block.min.x, block.max.x).any(|x| {
                    steps(block.min.y, block.max.y).any(|y| {
                        steps(block.min.z, block.max.z)
                            .any(|z| other.is_near(hulk.middle + hulk.world(Vec3Fp::new(x, y, z)), fp_int(24)))
                    })
                })
            })
        };
        for (index, hulk) in arena.hulks.iter().enumerate() {
            for other in &arena.hulks[..index] {
                assert!(!inside(hulk, other), "{} at {:?} is too close to {}", hulk.name, hulk.middle, other.name);
            }
        }
    }

    #[test]
    fn in_the_end_there_is_nothing_left() {
        let left: Vec<usize> = (0..=STAGES).map(|gone| arena(gone).hulks.len()).collect();
        assert!(left.is_sorted_by(|more, less| more > less) && left[STAGES] == 0, "{left:?}");
    }
}
