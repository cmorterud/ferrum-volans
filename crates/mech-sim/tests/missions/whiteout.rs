//! The snowed-in city and its bunker, played headless.
#![allow(clippy::float_arithmetic)]

use crate::common::{design, forms};
use mech_sim::{
    Blizzard, Bot, Buttons, EventKind, Fp, Input, Level, Loadout, MissionKind, Outcome, Pilot, Slot, StormPart, Tuning, Vec3Fp,
    World, fp_int, hearthside,
};

const KIND: MissionKind = MissionKind::Whiteout;
const READY_MADE: [&str; 7] = ["seawall", "groundswell", "carapace", "skipjack", "cloudburst", "crosscurrent", "marlin"];

/// As the game has it, with Cinder on guard.
fn begin(mech: Loadout, level: Level) -> World {
    let on = Fp::ONE;
    let tuning = Tuning { nerve_on: on, grab_on: on, acts_on: on, commit_on: on, ..Tuning::default() };
    let mut world = World::for_mission(KIND, tuning, mech, Loadout::default());
    world.set_mission_level(level);
    world.expect(1..2, KIND.ace(), &forms(KIND.ace()), 0, 0);
    world.set_level(1, KIND.ace().in_a_mission(level));
    world
}

fn outcome(world: &World) -> Option<Outcome> {
    world.mission.as_ref().unwrap().outcome
}

fn told(world: &World, what: impl Fn(Blizzard) -> bool) -> bool {
    world.events.iter().any(|event| matches!(event.kind, EventKind::InTheStorm(it) if what(it)))
}

/// Plays it to its end, and says in which second each goal was reached and with how much of its armor left, and how often the
/// bunker was fed.
fn play(seed: u32, mech: Loadout, level: Level) -> (World, Vec<(f64, i32)>, usize) {
    let mut world = begin(mech, level);
    world.mechs[0].position.x += fp_int(seed as i32 % 9 * 5 - 20);
    let (mut pilot, mut bot) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
    let (mut goals, mut fed) = (Vec::new(), 0);
    while outcome(&world).is_none() && world.tick < 60 * 60 * 5 {
        let inputs = [pilot.think(&world), bot.think(&world, 1)];
        world.step(&inputs);
        fed += usize::from(told(&world, |it| matches!(it, Blizzard::Feeds { .. })));
        if world.events.iter().any(|event| matches!(event.kind, EventKind::GoalReached { .. })) {
            goals.push((f64::from(world.tick) / 60.0, world.mechs[0].armor.to_num()));
        }
        if std::env::var("TRACE").is_ok() && world.tick.is_multiple_of(60) {
            let (me, it) = (&world.mechs[0], &world.mechs[1]);
            println!("{:>4} me {:?} {:.0} it {:?} {:.0}", world.tick / 60, me.position, me.armor, it.position, it.armor);
        }
    }
    (world, goals, fed)
}

#[test]
#[ignore = "prints how it goes with every one of the ready-made mechs"]
fn flights() {
    let only = std::env::var("MECH").unwrap_or_default();
    std::thread::scope(|scope| {
        for name in READY_MADE.into_iter().filter(|name| name.contains(&only)) {
            scope.spawn(move || {
                for seed in 0..4 {
                    let (world, goals, fed) = play(seed, design(name).unwrap(), Level::Normal);
                    let part = world.whiteout().unwrap().part;
                    println!("{name:>12} {seed}: {:?} in {:?}, fed {fed}: {goals:.0?}", outcome(&world), part);
                }
            });
        }
    });
}

/// The world at the beginning of this part, with nobody else left who could get in the way.
fn at(part: StormPart) -> World {
    let mut world = begin(design("skipjack").unwrap(), Level::Normal);
    let (mut pilot, mut bot) = (Pilot::new(3), Bot::new(53, 0x8000));
    while world.whiteout().unwrap().part != part {
        let inputs = [pilot.think(&world), bot.think(&world, 1)];
        world.step(&inputs);
        assert!(outcome(&world).is_none() && world.tick < 60 * 60 * 5, "never got to {part:?}");
    }
    for troop in &mut world.battle.as_mut().unwrap().troops {
        troop.armor = Fp::ZERO;
    }
    world
}

/// Steps without a key pressed, and keeps the player's armor full.
fn idle(world: &mut World, until: impl Fn(&World) -> bool) {
    let from = world.tick;
    while !until(world) {
        world.mechs[0].armor = world.tuning_of(0).armor_max;
        world.step(&[Input::default(); 2]);
        assert!(world.tick < from + 60 * 90, "it never came to that");
    }
}

#[test]
fn it_can_be_won_with_every_ready_made_mech() {
    std::thread::scope(|scope| {
        for name in READY_MADE {
            scope.spawn(move || {
                let won =
                    (0..3).filter(|seed| outcome(&play(*seed, design(name).unwrap(), Level::Normal).0) == Some(Outcome::Won));
                assert!(won.count() >= 2, "{name}");
            });
        }
    });
}

#[test]
fn it_goes_the_same_way_every_time() {
    let run = || play(2, design("crosscurrent").unwrap(), Level::Hard).0.checksum();
    assert_eq!(run(), run());
}

#[test]
fn nobody_gets_up_before_somebody_comes_by() {
    let mut world = begin(Loadout::default(), Level::Normal);
    // Far enough from all of them.
    world.mechs[0].position.z = fp_int(1_850);
    for _ in 0..600 {
        world.step(&[Input::default(); 2]);
        assert!(!told(&world, |it| it == Blizzard::Wakes), "at {}", world.tick);
    }
    let troops = &world.battle.as_ref().unwrap().troops;
    assert!(troops.iter().filter(|troop| troop.side == 1).all(|troop| troop.sleeps()));
}

#[test]
fn what_hangs_from_the_roofs_buries_whoever_is_under_it() {
    let mut world = at(StormPart::Square);
    let shelf = world.whiteout().unwrap().shelves[0];
    let first = world.mechs.len();
    let under = world.battle.as_ref().unwrap().troops.iter().position(|troop| troop.side == 1).unwrap();
    let troop = &mut world.battle.as_mut().unwrap().troops[under];
    (troop.armor, troop.position) = (fp_int(200), shelf.below());
    // Somebody shot at it.
    world.mission.as_mut().unwrap().fixtures[0].armor = Fp::ZERO;
    idle(&mut world, |world| told(world, |it| it == Blizzard::SnowLands { shelf: 0 }));
    assert!(!world.unit(first + under).alive);
}

#[test]
fn cinder_lets_whoever_gets_nowhere_by() {
    let mut world = at(StormPart::Guard);
    let since = world.tick;
    idle(&mut world, |world| world.whiteout().unwrap().part > StormPart::Guard);
    assert!(world.tick - since > 60 * 30);
    // They went of their own accord.
    assert!(world.mechs[1].armor > world.tuning_of(1).armor_max / 2);
}

/// Stands in front of the shield, looks at what is to be hit there, and pulls the trigger if `fires` says so.
fn aim(world: &mut World, fires: bool) {
    let post = hearthside::BUNKER + Vec3Fp::ints(0, 0, 200);
    (world.mechs[0].position, world.mechs[0].velocity) = (post, Vec3Fp::ZERO);
    world.mechs[0].armor = world.tuning_of(0).armor_max;
    let mut input = Input::default();
    if let Some(mark) = world.bunker_target() {
        // The view is from over the mech.
        let way = mark.at - Vec3Fp::up(fp_int(10)) - world.mechs[0].middle();
        let turns = |up: f64, flat: f64| (up.atan2(flat) / std::f64::consts::TAU * 65_536.0) as i32;
        let (x, y, z) = (way.x.to_num::<f64>(), way.y.to_num::<f64>(), way.z.to_num::<f64>());
        (input.yaw, input.pitch) = (turns(-x, -z) as u16, turns(y, x.hypot(z)) as i16);
        if fires && world.tick.is_multiple_of(2) {
            input.buttons = Slot::RightHand.button();
        }
    }
    world.step(&[input, Input::default()]);
}

/// Goes on with that until something happens, and says how many ticks that took.
fn aims_until(world: &mut World, fires: bool, what: impl Fn(Blizzard) -> bool) -> u32 {
    let from = world.tick;
    loop {
        aim(world, fires);
        if told(world, &what) {
            return world.tick - from;
        }
        assert!(world.tick < from + 60 * 60, "it never came to that");
    }
}

#[test]
fn a_shot_at_the_wrong_moment_only_feeds_the_bunker() {
    let mut world = at(StormPart::Eye);
    aims_until(&mut world, true, |it| matches!(it, Blizzard::Feeds { .. }));
    assert_eq!(world.whiteout().unwrap().cracks, 1);
    // Whoever waits for it, and has loaded again, gets there with a single shot.
    aims_until(&mut world, false, |it| matches!(it, Blizzard::Opens { .. }));
    aims_until(&mut world, false, |it| matches!(it, Blizzard::Opens { .. }));
    let took = aims_until(&mut world, true, |it| matches!(it, Blizzard::Cracks { nth: 2, .. }));
    assert!(took < 45, "{took}");
}

#[test]
fn no_number_of_shots_anywhere_else_wears_the_shield_down() {
    let mut world = at(StormPart::Patch);
    let down = Input { buttons: Slot::RightHand.button(), pitch: 0x0300, ..Input::default() };
    for tick in 0..60 * 20 {
        world.mechs[0].position = hearthside::BUNKER + Vec3Fp::ints(0, 0, 200);
        world.mechs[0].armor = world.tuning_of(0).armor_max;
        // Right over the street is where the patch is now and then, so it waits for those times to go by.
        let ahead = world.bunker_target().is_none_or(|mark| mark.at.z > -920);
        world
            .step(&[if ahead || tick % 2 == 0 { Input { buttons: Buttons::default(), ..down } } else { down }, Input::default()]);
    }
    assert_eq!(world.whiteout().unwrap().cracks, 0);
}

#[test]
fn a_ring_goes_by_under_whoever_jumps() {
    let hit = |height: i32| {
        let mut world = at(StormPart::Eye);
        aims_until(&mut world, true, |it| it == Blizzard::Shivers);
        for _ in 0..240 {
            world.mechs[0].position = hearthside::BUNKER + Vec3Fp::ints(0, height, 200);
            world.step(&[Input::default(); 2]);
            if world.events.iter().any(|event| event.mech == 0 && matches!(event.kind, EventKind::Blasted { .. })) {
                return true;
            }
        }
        false
    };
    assert!(hit(0) && !hit(20));
}

#[test]
fn the_light_can_only_be_answered_while_it_holds_still() {
    let mut world = at(StormPart::Light);
    let long = aims_until(&mut world, true, |it| matches!(it, Blizzard::Cracks { nth: 3, .. }));
    // However long it was shot at before that.
    assert!(long > 120, "{long}");
    idle(&mut world, |world| outcome(world) == Some(Outcome::Won));
}

#[test]
fn whoever_stands_still_in_the_light_is_burned() {
    let mut world = at(StormPart::Light);
    aims_until(&mut world, false, |it| matches!(it, Blizzard::Holds { .. }));
    let before = world.mechs[0].armor;
    for _ in 0..120 {
        world.step(&[Input::default(); 2]);
    }
    assert!(world.mechs[0].armor < before - fp_int(100));
}

/// The same start and the same pilot get to the same end on every machine.
#[test]
fn a_flight_reaches_the_known_checksum() {
    let mut world = begin(Loadout::default(), Level::Normal);
    let (mut pilot, mut bot) = (Pilot::new(3), Bot::new(53, 0x8000));
    while outcome(&world).is_none() && world.tick < 60 * 120 {
        let inputs = [pilot.think(&world), bot.think(&world, 1)];
        world.step(&inputs);
    }
    assert_eq!(format!("{:016x}", world.checksum()), "7ca3fde52b21f1dd");
}
