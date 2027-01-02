//! The harbour on the floor of a sea and the submarine over it, played headless.
#![allow(clippy::float_arithmetic)]

use crate::common::{design, forms};
use mech_sim::{
    Bot, Buttons, DeepPart, EventKind, FixtureKind, Fp, HunterCourse, Input, Level, Loadout, MissionKind, Outcome, Pilot, Slot,
    Tuning, Undersea, Vec3Fp, World, fp_int, keelrest,
};

const KIND: MissionKind = MissionKind::Slackwater;
const READY_MADE: [&str; 7] = ["seawall", "groundswell", "carapace", "skipjack", "cloudburst", "crosscurrent", "marlin"];

/// As the game has it, with Vigil on guard.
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

fn told(world: &World, what: impl Fn(Undersea) -> bool) -> bool {
    world.events.iter().any(|event| matches!(event.kind, EventKind::InTheDeep(it) if what(it)))
}

/// Plays it to its end, and says in which second each goal was reached and with how much of its armor left.
fn play(seed: u32, mech: Loadout, level: Level) -> (World, Vec<(f64, i32)>) {
    let mut world = begin(mech, level);
    world.mechs[0].position.x += fp_int(seed as i32 % 9 * 5 - 20);
    let (mut pilot, mut bot) = (Pilot::new(seed), Bot::new(seed + 50, 0x8000));
    let mut goals = Vec::new();
    let trace = std::env::var("TRACE").is_ok();
    while outcome(&world).is_none() && world.tick < 60 * 60 * 6 {
        let inputs = [pilot.think(&world), bot.think(&world, 1)];
        world.step(&inputs);
        if world.events.iter().any(|event| matches!(event.kind, EventKind::GoalReached { .. })) {
            goals.push((f64::from(world.tick) / 60.0, world.mechs[0].armor.to_num()));
        }
        if trace {
            for event in world.events.iter().filter(|event| event.mech == 0) {
                match event.kind {
                    EventKind::Hit { damage, by, .. } => {
                        println!("     {:>6.1} hit {damage:.0} by {by}", f64::from(world.tick) / 60.0)
                    }
                    EventKind::Blasted { damage, .. } => {
                        println!("     {:>6.1} blasted {damage:.0}", f64::from(world.tick) / 60.0)
                    }
                    _ => {}
                }
            }
            for event in &world.events {
                if let EventKind::InTheDeep(it) = event.kind
                    && it != Undersea::Wakes
                    && !matches!(it, Undersea::Drops { .. })
                {
                    println!("     {:>6.1} {it:?}", f64::from(world.tick) / 60.0);
                }
            }
            if world.tick.is_multiple_of(240) {
                let (me, it, hunter) = (&world.mechs[0], &world.mechs[1], &world.deep().unwrap().hunter);
                println!(
                    "{:>4} me {:?} {:.0} vigil {:?} {:.0} sub {:?} {:?}",
                    world.tick / 60,
                    me.position,
                    me.armor,
                    it.position,
                    it.armor,
                    hunter.at,
                    hunter.course
                );
            }
        }
    }
    (world, goals)
}

#[test]
#[ignore = "prints how it goes with every one of the ready-made mechs"]
fn flights() {
    let only = std::env::var("MECH").unwrap_or_default();
    std::thread::scope(|scope| {
        for name in READY_MADE.into_iter().filter(|name| name.contains(&only)) {
            scope.spawn(move || {
                let level = std::env::var("LEVEL").map_or(Level::Normal, |level| Level::named(&level).unwrap());
                for seed in 0..std::env::var("SEEDS").map_or(3, |count| count.parse().unwrap()) {
                    let (world, goals) = play(seed, design(name).unwrap(), level);
                    println!("{name:>12} {seed}: {:?} in {:?}: {goals:.0?}", outcome(&world), world.deep().unwrap().part);
                }
            });
        }
    });
}

/// The world at the beginning of this part, with nobody else left who could get in the way.
fn at(part: DeepPart) -> World {
    let mut world = begin(design("skipjack").unwrap(), Level::Normal);
    let (mut pilot, mut bot) = (Pilot::new(3), Bot::new(53, 0x8000));
    while world.deep().unwrap().part != part {
        let inputs = [pilot.think(&world), bot.think(&world, 1)];
        world.step(&inputs);
        assert!(outcome(&world).is_none() && world.tick < 60 * 60 * 5, "never got to {part:?}");
    }
    world
}

/// Steps without a key pressed and with everybody else gone, and keeps the player here with their armor full. Says how many ticks
/// that took.
fn waits(world: &mut World, here: Vec3Fp, mut until: impl FnMut(&World) -> bool) -> u32 {
    let from = world.tick;
    while !until(world) {
        for troop in &mut world.battle.as_mut().unwrap().troops {
            troop.armor = Fp::ZERO;
        }
        (world.mechs[0].position, world.mechs[0].velocity) = (here, Vec3Fp::ZERO);
        world.mechs[0].armor = world.tuning_of(0).armor_max;
        world.step(&[Input::default(); 2]);
        assert!(world.tick < from + 60 * 120, "it never came to that");
    }
    world.tick - from
}

/// Opens a cradle, as a shot would.
fn lets_go(world: &mut World, cradle: usize) {
    let mut cradles = world.mission.as_mut().unwrap().fixtures.iter_mut().filter(|fixture| fixture.kind == FixtureKind::Cradle);
    cradles.nth(cradle).unwrap().armor = Fp::ZERO;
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
fn a_mine_on_its_chain_takes_those_beside_it_along() {
    let mut world = begin(Loadout::default(), Level::Normal);
    let here = world.mechs[0].position;
    world.mission.as_mut().unwrap().fixtures[0].armor = Fp::ZERO;
    let mut gone = 0;
    for _ in 0..60 {
        world.mechs[0].position = here;
        world.step(&[Input::default(); 2]);
        gone += usize::from(told(&world, |it| matches!(it, Undersea::MineGoes { .. })));
    }
    assert!(gone > 1, "{gone}");
}

#[test]
fn rock_hides_whoever_stands_behind_it() {
    // In the open it finds them, and torpedoes come.
    let mut world = at(DeepPart::Hunt);
    let open = keelrest::BASIN + Vec3Fp::ints(60, 0, 90);
    waits(&mut world, open, |world| told(world, |it| it == Undersea::Found));
    waits(&mut world, open, |world| told(world, |it| matches!(it, Undersea::Launches { .. })));
    waits(&mut world, open, |world| told(world, |it| matches!(it, Undersea::TorpedoGoes { .. })));

    // Behind a rock, seen from where it is as it calls out, it doesn't.
    let mut world = at(DeepPart::Hunt);
    waits(&mut world, open, |world| told(world, |it| matches!(it, Undersea::Pings { armed: true, .. })));
    let from = world.deep().unwrap().pings.last().unwrap().at;
    let rock =
        keelrest::ROCKS.iter().map(|rock| (rock.min + rock.max).scaled(Fp::ONE / 2)).max_by_key(|at| (*at - from).length());
    let rock = Vec3Fp { y: Fp::ZERO, ..rock.unwrap() };
    let way = (rock - from).flat().normalized();
    let hidden = rock + Vec3Fp::ZERO.with_flat(way.scaled(fp_int(36)));
    waits(&mut world, hidden, |world| {
        assert!(!told(world, |it| it == Undersea::Found));
        told(world, |it| it == Undersea::Missed)
    });
}

#[test]
fn a_mine_let_go_at_the_right_moment_meets_it_and_at_another_it_does_not() {
    let here = keelrest::BASIN + Vec3Fp::ints(0, 0, 40);
    let mut world = at(DeepPart::Hunt);
    // Under nothing at all: it goes off by itself far up.
    let empty = |world: &World| (0..8).find(|index| !world.would_meet(keelrest::cradle(*index), 0)).unwrap();
    let wrong = empty(&world);
    lets_go(&mut world, wrong);
    waits(&mut world, here, |world| {
        assert!(!told(world, |it| matches!(it, Undersea::Strikes { .. })));
        told(world, |it| matches!(it, Undersea::MineGoes { .. }))
    });
    // As soon as it says so.
    waits(&mut world, here, |world| (0..8).any(|index| world.would_meet(keelrest::cradle(index), 0)));
    let right = (0..8).find(|index| world.would_meet(keelrest::cradle(*index), 0)).unwrap();
    lets_go(&mut world, right);
    let took = waits(&mut world, here, |world| told(world, |it| matches!(it, Undersea::Strikes { nth: 1, .. })));
    assert!(took < 60 * 4, "{took}");
    assert_eq!(world.deep().unwrap().part, DeepPart::Dark);
    assert!(!world.deep().unwrap().hunter.lit);
}

#[test]
fn it_shoots_what_rises_ahead_of_its_bow() {
    let mut world = at(DeepPart::Runs);
    let here = keelrest::BASIN + Vec3Fp::ints(40, 0, 30);
    // One that is straight ahead of it and that it comes to much later.
    let ahead = |world: &World| {
        let hunter = &world.deep().unwrap().hunter;
        (0..keelrest::CRADLES).find(|index| {
            let own = hunter.frame.own(keelrest::cradle(*index));
            matches!(hunter.course, HunterCourse::Comes { .. }) && own.z < -330 && own.z > -460 && own.x.abs() < 90
        })
    };
    waits(&mut world, here, |world| ahead(world).is_some());
    let ahead = ahead(&world).unwrap();
    assert!(!world.would_meet(keelrest::cradle(ahead), 0));
    lets_go(&mut world, ahead);
    waits(&mut world, here, |world| {
        assert!(!told(world, |it| matches!(it, Undersea::Strikes { .. })));
        told(world, |it| matches!(it, Undersea::ShootsIt { .. }))
    });
}

#[test]
fn a_shot_gets_a_torpedo_before_it_gets_there() {
    let mut world = at(DeepPart::Hunt);
    let open = keelrest::BASIN + Vec3Fp::ints(60, 0, 90);
    waits(&mut world, open, |world| world.deep().unwrap().torpedoes.iter().any(|torpedo| torpedo.ticks > 90));
    let torpedo = *world.deep().unwrap().torpedoes.iter().max_by_key(|torpedo| torpedo.ticks).unwrap();
    let lasts = |world: &World| world.deep().unwrap().torpedoes.iter().any(|other| other.id == torpedo.id);
    assert!(lasts(&world));
    // The player beside it, with the blade or any gun: here with their fist on the trigger and the barrel right at it.
    let way = torpedo.way.flat();
    let here = torpedo.at - Vec3Fp::up(fp_int(9)) + Vec3Fp::ZERO.with_flat(way.scaled(fp_int(70)));
    world.mechs[0].position = here;
    // The other way round than the torpedo.
    let yaw = (way.x.to_num::<f64>().atan2(way.z.to_num::<f64>()) / std::f64::consts::TAU * 65_536.0) as i32 as u16;
    let mut took = 0;
    while lasts(&world) && took < 40 {
        let buttons = if took % 2 == 0 { Slot::RightHand.button() } else { Buttons::default() };
        world.step(&[Input { yaw, buttons, ..Input::default() }, Input::default()]);
        took += 1;
    }
    assert!(took < 40);
}

#[test]
fn vigil_lets_whoever_gets_nowhere_by() {
    let mut world = at(DeepPart::Guard);
    let here = world.mechs[0].position;
    let took = waits(&mut world, here, |world| world.deep().unwrap().part > DeepPart::Guard);
    assert!(took > 60 * 40, "{took}");
    // They went of their own accord.
    assert!(world.mechs[1].armor > world.tuning_of(1).armor_max / 2);
}

#[test]
fn the_trench_crushes_whoever_goes_down_into_it() {
    let mut world = at(DeepPart::Hunt);
    world.mechs[0].position = Vec3Fp::ints(0, keelrest::DEEP + 2, keelrest::TRENCH - 60);
    let armor = world.mechs[0].armor;
    for _ in 0..60 {
        world.step(&[Input::default(); 2]);
    }
    assert!(world.mechs[0].armor < armor);
}

#[test]
fn what_is_shown_as_the_moment_to_shoot_is_one() {
    // The marks, the music and the word on the screen all go by this, so it may not lie in either direction.
    let here = keelrest::BASIN + Vec3Fp::ints(0, 0, 40);
    let strikes = |world: &World, cradle: usize| {
        let mut world = world.clone();
        lets_go(&mut world, cradle);
        let (mut hit, from) = (false, world.tick);
        waits(&mut world, here, |world| {
            hit |= told(world, |it| matches!(it, Undersea::Strikes { .. }));
            hit || world.tick > from + 60 * 5
        });
        hit
    };
    let (mut right, mut all) = ([0, 0], [0, 0]);
    for part in [DeepPart::Hunt, DeepPart::Dark, DeepPart::Runs] {
        let mut world = at(part);
        for _ in 0..70 {
            let next = world.tick + 31;
            waits(&mut world, here, |world| world.tick >= next);
            for cradle in 0..keelrest::CRADLES {
                let says = world.would_meet(keelrest::cradle(cradle), 0);
                // Most of the time there is nothing over most of them.
                if says || world.tick.is_multiple_of(4) && cradle == 0 {
                    all[usize::from(says)] += 1;
                    right[usize::from(says)] += usize::from(strikes(&world, cradle) == says);
                }
            }
        }
    }
    assert!(all[1] > 20 && right[1] * 100 >= all[1] * 95 && right[0] * 100 >= all[0] * 95, "{right:?} of {all:?}");
}
