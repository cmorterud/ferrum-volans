//! Whiteout: up the main street of a city that is snowed in, to a bunker that nobody switched off, and three shots at that.
//!
//! What lies under the snow, what hangs over it and what the bunker does is in `whiteout.rs`.

use super::{Goal, Objective, Outcome, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::places::hearthside;
use crate::troops::TroopKind::{self, Drummer, Lancer, Stoker};
use crate::whiteout::Part;
use crate::world::World;

pub(super) const PLAN: Plan = Plan {
    name: "whiteout",
    place: Place::Hearthside,
    goals: GOALS,
    start: (hearthside::START, 0),
    light: hearthside::LEFT_HERE,
    foes: FOES,
    rival: (hearthside::RIVAL, 0x8000),
    ace: Ace::Cinder,
    counts: [40, 58, 75],
    fixtures: hearthside::fixtures,
    begins: World::begin_the_whiteout,
    goes_on: |world, next| {
        world.begin_in_the_storm(match next.objective {
            Objective::Storm(part) => part,
            Objective::Beat(_) => Part::Guard,
            _ => Part::Run,
        });
    },
    ends: |world, outcome| {
        if outcome == Outcome::Won {
            world.switch_it_off();
        }
    },
    ..USUAL
};

/// Those in the street, those round the square by threes, and those at the bunker.
const FOES: &[TroopKind] = &[
    Lancer, Lancer, Lancer, Drummer, Lancer, Lancer, Lancer, Lancer, Drummer, Lancer, Lancer, Lancer, Lancer, //
    Lancer, Drummer, Lancer, //
    Lancer, Stoker, Lancer, //
    Lancer, Drummer, Lancer, //
    Lancer, Stoker, Lancer, //
    Lancer, Lancer, Lancer, Lancer, Lancer,
];

const GOALS: &[Goal] = &[
    Goal { objective: Objective::Reach(345), order: "FOLLOW THE WARM STREET", lands: true, mends: false, ..PLAIN },
    Goal { objective: Objective::Storm(Part::Square), order: "DROP THE ROOF SNOW ON THEM", ..PLAIN },
    // Until they have had enough of it, which is sooner than the end of their armor.
    Goal { objective: Objective::Beat(60), order: "GET PAST CINDER", rival: Some(70), ..PLAIN },
    Goal { objective: Objective::Reach(-620), order: "RUN FOR THE BUNKER", mends: false, ..PLAIN },
    Goal { objective: Objective::Storm(Part::Patch), order: "HIT THE BARE PATCH", gap: Some(150), ..PLAIN },
    Goal { objective: Objective::Storm(Part::Eye), order: "FIRE AS THE EYE OPENS", gap: Some(190), mends: false, ..PLAIN },
    Goal { objective: Objective::Storm(Part::Light), order: "SHOOT BACK INTO THE LIGHT", mends: false, ..PLAIN },
];
