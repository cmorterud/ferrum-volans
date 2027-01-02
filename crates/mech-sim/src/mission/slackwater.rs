//! Slackwater: down to a harbour on the floor of a sea, and after a submarine that nobody called home.
//!
//! What hangs over the road there and how the submarine hunts is in `deep.rs`.

use super::{Goal, Objective, Outcome, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::deep::Part;
use crate::places::keelrest;
use crate::troops::TroopKind::{self, Drummer, Garfish, Lancer};
use crate::world::World;

pub(super) const PLAN: Plan = Plan {
    name: "slackwater",
    place: Place::Keelrest,
    goals: GOALS,
    start: (keelrest::START, 0),
    light: keelrest::ON_THE_ROAD + keelrest::ABOARD,
    foes: FOES,
    rival: (keelrest::RIVAL, 0x8000),
    ace: Ace::Vigil,
    counts: [40, 58, 75],
    fixtures: keelrest::fixtures,
    begins: World::begin_the_dive,
    goes_on: |world, next| {
        world.go_on_below(match next.objective {
            Objective::Deep(part) => part,
            Objective::Beat(_) => Part::Guard,
            _ => Part::Road,
        });
    },
    ends: |world, outcome| {
        if outcome == Outcome::Won {
            world.sink_it();
        }
    },
    ..USUAL
};

/// Those at the road by threes, and those that come out of the submarine.
const FOES: &[TroopKind] = &[
    Lancer, Lancer, Lancer, //
    Lancer, Drummer, Lancer, //
    Lancer, Lancer, Drummer, //
    Lancer, Lancer, Lancer, //
    Garfish, Garfish, Garfish, Garfish, Garfish, Garfish, Garfish, Garfish,
];

const GOALS: &[Goal] = &[
    Goal { objective: Objective::Deep(Part::Sink), order: "SINK TO THE BOTTOM", lands: true, mends: false, ..PLAIN },
    Goal { objective: Objective::Reach(560), order: "FOLLOW THE LAMPS", ..PLAIN },
    // Until they have had enough of it, which is sooner than the end of their armor.
    Goal { objective: Objective::Beat(60), order: "GET PAST VIGIL", rival: Some(70), ..PLAIN },
    Goal { objective: Objective::Deep(Part::Hunt), order: "FREE A MINE UNDER ITS KEEL", ..PLAIN },
    Goal { objective: Objective::Deep(Part::Dark), order: "HIT IT AGAIN IN THE DARK", ..PLAIN },
    Goal { objective: Objective::Deep(Part::Runs), order: "LURE IT OVER A MINE", mends: false, ..PLAIN },
];
