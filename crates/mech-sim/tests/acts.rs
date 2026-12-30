//! How each rival comes in, changes and leaves.
#![allow(clippy::float_arithmetic)]

mod common;

use common::forms;
use mech_sim::{Ace, Bot, EventKind, Fp, Input, Loadout, MissionKind, Pilot, Place, TURNS, Tuning, Turn, Vec3Fp, World};

fn on() -> Tuning {
    Tuning { acts_on: Fp::ONE, ..Tuning::default() }
}

fn duel(place: Place, ace: Ace) -> World {
    let mut world = World::new(place.arena(), on(), 2);
    world.cast(1, ace, &forms(ace), 0);
    world
}

/// Goes on until they fight, and says after how many ticks that is.
fn until_they_fight(world: &mut World) -> u32 {
    let mut bot = Bot::new(3, 0x8000);
    while world.comes_in(1).is_some() {
        let input = bot.think(world, 1);
        world.step(&[Input::default(), input]);
        let shoots = world.events.iter().any(|event| event.mech == 1 && matches!(event.kind, EventKind::Launched { .. }));
        assert!(!shoots, "shoots on the way in");
        assert!(world.tick < 480, "nobody looks at that for longer than eight seconds");
    }
    world.tick
}

#[test]
fn everybody_gets_there_everywhere() {
    for (ace, place) in Ace::ALL.into_iter().flat_map(|ace| Place::ALL.map(|place| (ace, place))) {
        let mut world = duel(place, ace);
        let start = world.arena.spawns[1].0;
        until_they_fight(&mut world);
        let off = world.mechs[1].position - start;
        let name = format!("{} at {}: {off:.0?}", ace.id(), place.name());
        assert!(off.flat().length() < 14, "{name}");
        assert!(world.mechs[1].armor == world.tuning_of(1).armor_max, "{name}");
        if world.arena.space.is_none() {
            assert_eq!(world.mechs[1].grounded, ace != Ace::Merrin, "{name}");
            assert!(ace != Ace::Merrin || off.y > 15, "{name}");
        }
    }
}

#[test]
fn no_two_of_them_come_alike() {
    let seen = |ace: Ace| {
        let mut world = duel(Place::Colony, ace);
        let begins = world.mechs[1].position - world.arena.spawns[1].0;
        (begins.y, begins.flat().length(), until_they_fight(&mut world))
    };
    let (marrow, hush, patience) = (seen(Ace::Marrow), seen(Ace::Hush), seen(Ace::Patience));
    let vigil = seen(Ace::Vigil);
    assert!(vigil.0 < 1 && vigil.1 < 1, "Vigil has been there for longer than that: {vigil:?}");
    let cinder = seen(Ace::Cinder);
    assert!(cinder.0 > 200 && cinder.1 > 200, "Cinder falls at a slant: {cinder:?}");
    let marshal = seen(Ace::Marshal);
    assert!(marshal.0 < 80 && marshal.1 > 400, "Marshal comes down its lane: {marshal:?}");
    let verdict = seen(Ace::Verdict);
    assert!(
        verdict.0 < 1 && verdict.1 < 1 && verdict.2 > hush.2 + 30,
        "so was Verdict, who has to be looked at for longer: {verdict:?}"
    );
    let (merrin, volans, penitent) = (seen(Ace::Merrin), seen(Ace::Volans), seen(Ace::Penitent));
    assert!(marrow.1 > marrow.0 * 4, "Marrow comes in low: {marrow:?}");
    assert!(hush.0 < 1 && hush.1 < 1, "Hush was there all along: {hush:?}");
    assert!(patience.0 < 1 && patience.1 > 20, "Patience walks: {patience:?}");
    assert!(merrin.0 > 200 && volans.0 > 200 && penitent.0 > 200, "from above: {merrin:?} {volans:?} {penitent:?}");
    assert!(penitent.2 + 40 < volans.2, "one falls, and the other is in no hurry: {penitent:?} {volans:?}");
}

#[test]
fn half_of_the_armor_changes_them_once() {
    for ace in Ace::ALL {
        let mut world = duel(Place::Colony, ace);
        until_they_fight(&mut world);
        world.mechs[1].armor = world.tuning_of(1).armor_max / 2 - Fp::ONE;
        let (mut turned, mut bot) = (0, Bot::new(3, 0x8000));
        for tick in 0..400 {
            let input = bot.think(&world, 1);
            world.step(&[Input::default(), input]);
            turned += world.events.iter().filter(|event| event.mech == 1 && event.kind == EventKind::Turned).count();
            assert!(
                tick != 10 || ace == Ace::Penitent || matches!(world.turn(1), Turn::Turns(left) if left < TURNS),
                "{}",
                ace.id()
            );
        }
        // Penitent draws the sword instead.
        assert_eq!(
            (turned, world.turn(1)),
            if ace == Ace::Penitent { (0, Turn::Whole) } else { (1, Turn::Turned) },
            "{}",
            ace.id()
        );
    }
}

#[test]
fn everybody_gets_away_and_comes_back_whole() {
    for ace in Ace::ALL {
        let mut world = duel(Place::Colony, ace);
        until_they_fight(&mut world);
        world.mechs[1].armor = Fp::ONE;
        beat(&mut world);
        let (beaten, mut sets_off) = (world.mechs[1].position, 0);
        while world.leaves_since(1).is_some() {
            world.step(&[Input::default(); 2]);
            sets_off += world.events.iter().filter(|event| event.kind == EventKind::TakesOff).count();
        }
        let far = (world.mechs[1].position - beaten).length();
        // Behind the smoke nobody sees whether Hush has gone.
        assert!(far > 80 || ace == Ace::Hush, "{} is only {far:.0} m away", ace.id());
        assert_eq!(sets_off, usize::from(ace != Ace::Hush), "{}", ace.id());
        for _ in 0..600 {
            world.step(&[Input::default(); 2]);
        }
        assert!(world.mechs[1].alive() && world.turn(1) == Turn::Whole, "{}", ace.id());
    }
}

#[test]
fn a_mission_that_is_a_duel_tells_its_own_story() {
    for kind in MissionKind::ALL {
        let mut world = World::for_mission(kind, on(), Loadout::default(), Loadout::default());
        for _ in 0..60 {
            world.step(&vec![Input::default(); world.mechs.len()]);
        }
        assert_eq!(world.comes_and_goes(1), !kind.is_a_duel() && !kind.brings_a_friend(), "{kind:?}");
        // Whoever leads the other side there does.
        assert!(kind.led_by().is_none_or(|(_, mech)| world.comes_and_goes(mech)), "{kind:?}");
    }
}

#[test]
fn without_them_everything_is_as_it_was() {
    let mut world = World::new(Place::Colony.arena(), Tuning::default(), 2);
    world.cast(1, Ace::Marrow, &forms(Ace::Marrow), 0);
    assert_eq!(world.comes_in(1), None);
    world.mechs[1].armor = Fp::ONE;
    (0..60).for_each(|_| world.step(&[Input::default(); 2]));
    assert_eq!(world.turn(1), Turn::Whole);
}

#[test]
#[ignore = "prints how each comes in, everywhere"]
fn ways_in() {
    for ace in Ace::ALL {
        for place in Place::ALL {
            let mut world = duel(place, ace);
            let start = world.arena.spawns[1].0;
            let begin = world.mechs[1].position - start;
            let mut bot = Bot::new(3, 0x8000);
            let mut landed = None;
            while world.comes_in(1).is_some() {
                let left = world.comes_in(1).unwrap();
                if world.events.iter().any(|event| event.mech == 1 && matches!(event.kind, EventKind::Landed { .. })) {
                    landed = Some(left);
                }
                if left == 0 {
                    println!(
                        "{} {}: from {:.0} {:.0} {:.0} in {} ticks, landed at {landed:?}, at {:?} then",
                        ace.id(),
                        place.name(),
                        begin.x,
                        begin.y,
                        begin.z,
                        world.tick,
                        world.mechs[1].position - start
                    );
                }
                let input = bot.think(&world, 1);
                world.step(&[Input::default(), input]);
            }
        }
    }
}

#[test]
#[ignore = "prints how each leaves"]
fn ways_out() {
    for ace in Ace::ALL {
        let mut world = duel(Place::Colony, ace);
        let mut bot = Bot::new(3, 0x8000);
        while world.comes_in(1).is_some() {
            let input = bot.think(&world, 1);
            world.step(&[Input::default(), input]);
        }
        beat(&mut world);
        while let Some(since) = world.leaves_since(1) {
            if since % 20 == 0 {
                let to = world.mechs[1].position - world.mechs[0].position;
                println!("{} {since}: {to:.0?} at {:.0} m/s", ace.id(), world.mechs[1].velocity.length());
            }
            world.step(&[Input::default(); 2]);
        }
    }
}

#[test]
#[ignore = "prints when a rival comes and goes in each mission of the scripted pilot"]
fn in_missions() {
    for kind in MissionKind::ALL.into_iter().filter(|kind| !kind.is_a_duel()) {
        let mut world = World::for_mission(kind, on(), Loadout::default(), Loadout::default());
        world.expect(1..2, kind.ace(), &forms(kind.ace()), 0, 0);
        let (mut pilot, mut bot) = (Pilot::new(0), Bot::new(50, 0x8000));
        let mut was = (false, false);
        while world.mission.as_ref().unwrap().outcome.is_none() && world.tick < 60 * 300 {
            let inputs = [pilot.think(&world), bot.think(&world, 1)];
            world.step(&inputs);
            let is = (world.comes_in(1).is_some(), world.leaves_since(1).is_some());
            if is != was {
                let goal = world.mission.as_ref().unwrap().goal;
                println!(
                    "{kind:?} {}: tick {}, goal {goal}, comes {:?}, goes {:?}",
                    kind.ace().id(),
                    world.tick,
                    world.comes_in(1),
                    world.leaves_since(1)
                );
            }
            was = is;
        }
        println!("{kind:?} ends at {} with {:?}", world.tick, world.mission.as_ref().unwrap().outcome);
    }
}

/// Has a fuel tank or whatever it may be end them.
fn beat(world: &mut World) {
    world.mechs[1].armor = Fp::DELTA;
    let at = world.mechs[1].position;
    world.mechs[0].position = at.with_flat((at + Vec3Fp::ints(0, 0, 70)).flat());
    (world.mechs[0].aim_yaw, world.mechs[0].body_yaw) = (0, 0);
    for _ in 0..600 {
        let hold = Input { buttons: mech_sim::Buttons::RIGHT_HAND, ..Input::default() };
        world.step(&[hold, Input::default()]);
        if !world.mechs[1].alive() {
            return;
        }
    }
    panic!("they stand");
}
