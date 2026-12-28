//! Umbra: through a dead fleet toward the cannon that killed it, from one shadow to the next, and then at that cannon.
//!
//! What the cannon does, and what saves from it, is in `gnomon.rs`.

use super::{Goal, Objective, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::gnomon::Gnomon;
use crate::places::umbra;
use crate::troops::TroopKind;
use crate::world::World;

pub(super) const PLAN: Plan = Plan {
    name: "umbra",
    place: Place::Umbra,
    goals: GOALS,
    start: (umbra::START, 0),
    light: 9,
    // Quick ones, and here and there a slow one that burns well.
    foes: &[TroopKind::Garfish, TroopKind::Garfish, TroopKind::Grouper, TroopKind::Garfish, TroopKind::Garfish],
    rival: (umbra::RIVAL, 0x8000),
    ace: Ace::Odile,
    // The one with the guns of a battleship.
    form: Some(2),
    begins: |world| {
        let gnomon = Gnomon::new(&world.arena, &world.tuning);
        world.mission.as_mut().expect("just made").gnomon = Some(gnomon);
    },
    goes_on: |world, next| world.begins_for_the_cannon(next.objective),
    // The living ships fire first.
    too_late: World::is_outgunned,
    counts: [55, 85, 115],
    ..USUAL
};

const GOALS: &[Goal] = &[
    Goal { objective: Objective::Reach(umbra::HALFWAY), order: "CROSS THE DEAD FLEET", ..PLAIN },
    Goal { objective: Objective::Reach(umbra::ACROSS), order: "KEEP TO THE SHADOWS", lands: true, ..PLAIN },
    Goal { objective: Objective::Beat(0), order: "BRING DOWN THE HERMIT", rival: Some(50), ..PLAIN },
    Goal { objective: Objective::Bore, order: "FLY DOWN THE BARREL", tanks: true, ..PLAIN },
    Goal { objective: Objective::Seat, order: "TAKE THE CANNON", mends: false, ..PLAIN },
    Goal { objective: Objective::Fire, order: "FIRE IT ONCE", ..PLAIN },
];
