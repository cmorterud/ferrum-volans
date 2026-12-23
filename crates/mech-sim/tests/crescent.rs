//! The cuts that fly on from a sword: whom each kind reaches, how far, and what they do to what flies at it.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Bot, Buttons, EventKind, Fp, Input, Loadout, Place, Slot, Solid, Tuning, Vec3Fp, Weapon, World, fp_int};

/// One with a sword, and the standard mech over there, looking at it.
fn facing(other: Vec3Fp, solids: Vec<Solid>) -> World {
    let mut sword = Loadout::default();
    sword.set(Slot::RightHand, "estoc").unwrap();
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), solids, [(Vec3Fp::ZERO, 0), (other, 0x8000)]);
    World::with_loadouts(arena, Tuning::default(), &[sword, Loadout::default()])
}

/// Holds the trigger this long. Nobody locks anything: it cuts straight ahead.
fn hold(world: &mut World, held: u32, after: u32, other: Buttons) -> Vec<(u32, usize, EventKind)> {
    let mut seen = Vec::new();
    for tick in 0..held + after {
        let buttons = if tick < held { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.mechs[0].lock = Fp::ZERO;
        world.mechs[0].position = Vec3Fp::ZERO;
        world.step(&[Input { buttons, ..Input::default() }, Input { yaw: 0x8000, buttons: other, ..Input::default() }]);
        seen.extend(world.events.iter().map(|event| (tick, event.mech, event.kind)));
    }
    seen
}

fn count(seen: &[(u32, usize, EventKind)], what: impl Fn(&EventKind) -> bool) -> usize {
    seen.iter().filter(|(_, _, kind)| what(kind)).count()
}

fn cut(kind: &EventKind) -> bool {
    matches!(kind, EventKind::Hit { weapon: Weapon::Crescent, .. })
}

fn left(kind: &EventKind) -> bool {
    matches!(kind, EventKind::Launched { weapon: Weapon::Crescent, .. })
}

#[test]
fn it_makes_three_cuts_and_the_last_is_two_at_once() {
    let mut world = facing(Vec3Fp::ints(0, 0, -800), vec![]);
    let seen = hold(&mut world, 100, 0, Buttons::default());
    let ticks: Vec<u32> = seen.iter().filter(|(_, _, kind)| left(kind)).map(|(tick, ..)| *tick).collect();
    assert_eq!(ticks.len(), 4, "{ticks:?}");
    assert!(ticks[2] == ticks[3] && ticks[1] - ticks[0] >= 20 && ticks[2] - ticks[1] >= 20, "{ticks:?}");
    // They are gone long before they are where the other one is.
    assert_eq!(count(&seen, cut), 0);
    hold(&mut world, 0, 60, Buttons::default());
    assert!(world.projectiles.is_empty());
}

#[test]
fn a_flat_one_reaches_to_the_side_and_an_upright_one_does_not() {
    // The first alone, and then the first two.
    let one = 40;
    let two = 60;
    let beside = Vec3Fp::ints(14, 0, -100);
    assert_eq!(count(&hold(&mut facing(beside, vec![]), one, 60, Buttons::default()), cut), 1);
    assert_eq!(count(&hold(&mut facing(beside, vec![]), two, 60, Buttons::default()), cut), 1);
    let ahead = Vec3Fp::ints(0, 0, -100);
    assert_eq!(count(&hold(&mut facing(ahead, vec![]), two, 60, Buttons::default()), cut), 2);
    // And no more than its width.
    let far_off = Vec3Fp::ints(30, 0, -100);
    assert_eq!(count(&hold(&mut facing(far_off, vec![]), 100, 60, Buttons::default()), cut), 0);
}

#[test]
fn whoever_stops_early_is_ready_sooner() {
    let wait = |held| {
        let mut world = facing(Vec3Fp::ints(0, 0, -800), vec![]);
        hold(&mut world, held, 0, Buttons::default());
        (0..400)
            .find(|_| {
                world.step(&[Input::default(); 2]);
                let mount = &world.mechs[0].weapons[Slot::RightHand.mount()];
                mount.wait == 0 && mount.left == 0
            })
            .expect("it is ready again at some time")
    };
    assert!(wait(25) + 40 < wait(100), "{} and {}", wait(25), wait(100));
}

#[test]
fn a_wall_covers_whoever_is_behind_it() {
    let wall = Solid { min: Vec3Fp::ints(-6, 0, -60), max: Vec3Fp::ints(6, 40, -50) };
    let seen = hold(&mut facing(Vec3Fp::ints(0, 0, -100), vec![wall]), 100, 60, Buttons::default());
    assert_eq!((count(&seen, left), count(&seen, cut)), (4, 0));
}

#[test]
fn they_cut_missiles_out_of_the_air() {
    let taken = |cuts: bool| {
        let mut world = facing(Vec3Fp::ints(0, 0, -220), vec![]);
        // The other one locks it and fires first, and then it cuts.
        hold(&mut world, 0, 90, Buttons::default());
        assert!(world.mechs[1].locked);
        let mut seen = hold(&mut world, 0, 1, Buttons::SHOULDERS);
        seen.extend(hold(&mut world, 0, 30, Buttons::default()));
        seen.extend(hold(&mut world, if cuts { 100 } else { 0 }, 200, Buttons::default()));
        count(&seen, |kind| matches!(kind, EventKind::Hit { weapon: Weapon::Missile, .. }))
    };
    let (without, with) = (taken(false), taken(true));
    assert!(without >= 8 && with + 3 <= without, "{without} without and {with} with it");
}

#[test]
fn a_fight_with_it_is_the_same_every_time() {
    let run = || {
        let mut sword = Loadout::default();
        sword.set(Slot::RightHand, "estoc").unwrap();
        let mut world = World::with_loadouts(Place::Colony.arena(), Tuning::default(), &[sword, Loadout::default()]);
        let mut bots = [0, 1].map(|me| Bot::new(me as u32 + 1, world.mechs[me].aim_yaw));
        for _ in 0..1_200 {
            let inputs = [0, 1].map(|me| bots[me].think(&world, me));
            world.step(&inputs);
        }
        world.checksum()
    };
    assert_eq!(run(), run());
}
