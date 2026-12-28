//! Liftoff: in front of a rocket until it lifts off, and then on it all the way up.
//!
//! What the rocket does is in `launch.rs`.

use super::{Goal, Objective, PLAIN, Plan, USUAL};
use crate::aces::Ace;
use crate::arena::Place;
use crate::fixtures::FixtureKind;
use crate::launch::{self, FOES, Launch, Step};
use crate::math::fp_int;
use crate::places::spaceport;
use crate::troops::TroopKind::{self, Drummer, Lancer, Skate};
use crate::world::World;

pub(super) const PLAN: Plan = Plan {
    name: "liftoff",
    place: Place::Spaceport,
    goals: GOALS,
    start: (spaceport::START, 0),
    light: FOES,
    foes: &OVER_THE_DESERT,
    rival: (spaceport::RIVAL, 0x8000),
    ace: Ace::Merrin,
    counts: [50, 87, 130],
    fixtures: spaceport::fixtures,
    begins: set_up_the_rocket,
    goes_on: |world, next| {
        if let Some(step) = next.step {
            world.take_step(step);
        }
    },
    ..USUAL
};

/// Who comes for the rocket. The first five go for it while it stands, the next five for whoever defends it, and the
/// last five for the rocket all the way.
#[rustfmt::skip]
const OVER_THE_DESERT: [TroopKind; FOES] = [
    Lancer, Drummer, Lancer, Drummer, Lancer,
    Lancer, Drummer, Skate, Lancer, Skate,
    Skate, Lancer, Skate, Lancer, Skate,
];

const GOALS: &[Goal] = &[
    Goal {
        objective: Objective::Hold,
        order: "STOP THE SIEGE GUNS",
        lands: true,
        lasts: Some(|tuning| tuning.siege_time),
        ..PLAIN
    },
    Goal {
        objective: Objective::Hold,
        order: "STOP THE RAIDERS",
        lasts: Some(|tuning| tuning.raid_time),
        step: Some(Step::Raids),
        ..PLAIN
    },
    Goal {
        objective: Objective::Hold,
        order: "STOP THE SPOTTER",
        lasts: Some(|tuning| tuning.torch_time),
        step: Some(Step::Torches),
        ..PLAIN
    },
    Goal { objective: Objective::Catch, order: "CATCH THE ROCKET", tanks: true, step: Some(Step::LiftsOff), ..PLAIN },
    Goal {
        objective: Objective::Hold,
        order: "DEFEND THE ROCKET",
        lasts: Some(|tuning| tuning.climb_time),
        step: Some(Step::Caught),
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
    launch::shut_the_rest(&mut mission.fixtures, &launch);
    // Two good hits each, with a whole ship that shoots at whoever comes for them.
    let cells = mission.fixtures.iter_mut().filter(|fixture| fixture.kind == FixtureKind::Generator);
    cells.for_each(|cell| cell.armor = cell.armor.min(fp_int(1_000)));
    mission.launch = Some(launch);
    world.set_ship(true);
    // Those that fly aren't there yet. They come over the others' heads.
    let fly = (0..FOES).filter(|place| OVER_THE_DESERT[*place].flies());
    fly.zip(0..).for_each(|(place, after)| world.calls_up(FOES + place, 90 + after * 12));
}
