//! Liftoff: in front of a rocket until it lifts off, and then on it all the way up.
//!
//! What the rocket does is in `launch.rs`.

use super::{Goal, Objective, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::fixtures::FixtureKind;
use crate::launch::{self, Launch, Step};
use crate::places::spaceport;
use crate::world::World;

pub(super) const PLAN: Plan = Plan {
    name: "liftoff",
    place: Place::Spaceport,
    goals: GOALS,
    start: (spaceport::START, 0),
    light: 15,
    rival: (spaceport::RIVAL, 0x8000),
    ace: Ace::Merrin,
    fixtures: spaceport::fixtures,
    begins: set_up_the_rocket,
    goes_on: |world, next| {
        if let Some(step) = next.step {
            world.take_step(step);
        }
    },
    ..USUAL
};

const GOALS: &[Goal] = &[
    Goal { objective: Objective::Hold, order: "HOLD THE PAD", lands: true, lasts: Some(|tuning| tuning.hold_time), ..PLAIN },
    Goal {
        objective: Objective::Board,
        order: "GET ON THE ROCKET",
        lasts: Some(|tuning| tuning.light_time),
        step: Some(Step::Ignites),
        ..PLAIN
    },
    Goal {
        objective: Objective::Hold,
        order: "KEEP THEM OFF THE ROCKET",
        lasts: Some(|tuning| tuning.climb_time),
        step: Some(Step::LiftsOff),
        ..PLAIN
    },
    Goal {
        objective: Objective::Climb(spaceport::DECKS[1]),
        order: "GET ABOVE THE BOOSTERS",
        lasts: Some(|tuning| tuning.spent_time),
        ..PLAIN
    },
    Goal {
        objective: Objective::Destroy(FixtureKind::Gunship),
        order: "SHOOT DOWN THE GUNSHIPS",
        step: Some(Step::DropsBoosters),
        ..PLAIN
    },
    Goal {
        objective: Objective::Destroy(FixtureKind::Generator),
        order: "BREAK THE BLOCKADE",
        gap: Some(75),
        rival: Some(1_320),
        step: Some(Step::Floats),
        ..PLAIN
    },
];

fn set_up_the_rocket(world: &mut World) {
    let launch = Launch::new(&world.tuning);
    let mission = world.mission.as_mut().expect("just made");
    mission.launch = Some(launch);
    launch::shut_the_rest(&mut mission.fixtures);
    world.set_ship(true);
}
