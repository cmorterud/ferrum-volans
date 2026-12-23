//! The storm on cables: whom it strikes, for how long, and what it does to what flies at it.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, EventKind, Fp, Input, Loadout, Slot, Tuning, Vec3Fp, Weapon, World, fp_int};

/// One with cables at this height, and the standard mech this many metres in front of it, looking at it.
fn under(gap: i32, up: i32, tuning: Tuning) -> World {
    let mut bell = Loadout::default();
    bell.set(Slot::RightHand, "medusa").unwrap();
    let spawns = [(Vec3Fp::ints(0, up, 0), 0), (Vec3Fp::ints(0, 0, -gap), 0x8000)];
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), vec![], spawns);
    World::with_loadouts(arena, tuning, &[bell, Loadout::default()])
}

/// Holds the trigger this long, and looks away from the other one all the while.
fn hold(world: &mut World, held: u32, after: u32, other: Buttons) -> Vec<(u32, usize, EventKind)> {
    let mut seen = Vec::new();
    for tick in 0..held + after {
        let buttons = if tick < held { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.step(&[
            Input { yaw: 0x8000, buttons, ..Input::default() },
            Input { yaw: 0x8000, buttons: other, ..Input::default() },
        ]);
        seen.extend(world.events.iter().map(|event| (tick, event.mech, event.kind)));
    }
    seen
}

fn hits(seen: &[(u32, usize, EventKind)]) -> Vec<f64> {
    let hit = |kind: &EventKind| match kind {
        EventKind::Hit { weapon: Weapon::Sting, damage, .. } => Some(damage.to_num()),
        _ => None,
    };
    seen.iter().filter_map(|(_, _, kind)| hit(kind)).collect()
}

#[test]
fn it_strikes_behind_its_back_and_draws_them_in() {
    // Without a refill, so that what it takes out of their tank shows.
    let mut world = under(60, 0, Tuning { regen_ground: Fp::ZERO, ..Tuning::default() });
    let seen = hold(&mut world, 180, 0, Buttons::default());
    assert!((9..=16).contains(&hits(&seen).len()), "{:?}", hits(&seen));
    assert!(world.mechs[1].position.z > -50, "{:?}", world.mechs[1].position);
    assert!(world.mechs[1].energy < world.tuning_of(1).energy_max);
    // Nobody else is that near.
    assert!(hits(&hold(&mut under(160, 0, Tuning::default()), 180, 0, Buttons::default())).is_empty());
}

#[test]
fn it_runs_out_and_a_tap_costs_less() {
    let own = under(60, 0, Tuning::default()).rig(0).weapons[0];
    let whole = ((own.sting_windup + own.sting_time) * 60).to_num::<u32>() + 5;
    let mut world = under(60, 0, Tuning::default());
    let seen = hold(&mut world, whole + 60, 0, Buttons::default());
    let last = seen.iter().filter(|(_, _, kind)| matches!(kind, EventKind::Stung { .. })).map(|(tick, ..)| *tick).max();
    assert!(last.unwrap() <= whole && !world.mechs[0].stings());
    let spent = world.mechs[0].weapons[0].wait;
    let mut world = under(60, 0, Tuning::default());
    hold(&mut world, 60, 6, Buttons::default());
    assert!(world.mechs[0].weapons[0].wait > 0 && world.mechs[0].weapons[0].wait < spent, "{spent}");
}

#[test]
fn from_above_it_strikes_harder() {
    let tuning = Tuning { gravity: Fp::ZERO, ..Tuning::default() };
    let [level, above] = [0, 40].map(|up| hits(&hold(&mut under(30, up, tuning), 90, 0, Buttons::default())));
    assert!(above[0] > level[0] * 1.2, "{above:?} {level:?}");
}

#[test]
fn it_strikes_missiles_and_plasma_out_of_the_air() {
    let struck = |world: &mut World, held: u32| {
        // The other one has locked it by then.
        hold(world, 0, 90, Buttons::default());
        let armor = world.mechs[0].armor;
        let seen = hold(world, held, 150 - held, Buttons::LEFT_HAND.with(Buttons::SHOULDERS));
        let swept = seen.iter().filter(|(_, _, kind)| matches!(kind, EventKind::Stung { foe: false, .. })).count();
        (swept, (armor - world.mechs[0].armor).to_num::<f64>())
    };
    let look = |held| {
        let mut world = under(150, 0, Tuning::default());
        struck(&mut world, held)
    };
    let ((none, bare), (some, covered)) = (look(0), look(150));
    assert!(none == 0 && some > 4 && covered < bare * 0.7, "{none} {some}, {bare} {covered}");
}
