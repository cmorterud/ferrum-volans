//! The hammers: drawn, held, let go, and what they do to whoever is in front of them.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, EventKind, Fp, Input, Loadout, Slot, Tuning, Vec3Fp, Weapon, World, fp_int};

/// One with hammers, and the standard mech this many metres in front of it.
fn ring(gap: i32) -> World {
    let mut boxer = Loadout::default();
    boxer.set(Slot::RightHand, "haymaker").unwrap();
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -gap), 0x8000)];
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), vec![], spawns);
    World::with_loadouts(arena, Tuning::default(), &[boxer, Loadout::default()])
}

/// Draws for this many ticks and lets go. Returns what happened until everything is over.
fn swing(world: &mut World, held: u32) -> Vec<(u32, usize, EventKind)> {
    let away = Input { yaw: 0x8000, ..Input::default() };
    let mut seen = Vec::new();
    // First it locks.
    for tick in 0..90 + held + 60 {
        let buttons = if (90..90 + held).contains(&tick) { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }, away]);
        seen.extend(world.events.iter().map(|event| (tick, event.mech, event.kind)));
    }
    seen
}

fn hit(seen: &[(u32, usize, EventKind)]) -> Option<f64> {
    seen.iter().find_map(|(_, _, kind)| match kind {
        EventKind::Hit { weapon: Weapon::Hammer, damage, .. } => Some(damage.to_num()),
        _ => None,
    })
}

#[test]
fn it_leaps_as_far_as_its_target_and_hits_once() {
    let mut world = ring(110);
    let armor = world.mechs[1].armor;
    let seen = swing(&mut world, 60);
    let count = |wanted: fn(&EventKind) -> bool| seen.iter().filter(|(_, _, kind)| wanted(kind)).count();
    assert_eq!(count(|kind| matches!(kind, EventKind::Leapt { .. })), 1);
    assert_eq!(count(|kind| matches!(kind, EventKind::Hammered { .. })), 1);
    assert_eq!(count(|kind| matches!(kind, EventKind::Hit { weapon: Weapon::Hammer, .. })), 1);
    assert!(armor - world.mechs[1].armor > 400, "{armor} to {}", world.mechs[1].armor);
    // Both ends of it: one came most of the way, the other was thrown.
    assert!(world.mechs[0].position.z < -70 && world.mechs[1].position.z < -118);
}

#[test]
fn half_drawn_it_does_half_and_a_tap_does_nothing() {
    let [tap, half, whole] = [6, 25, 60].map(|held| hit(&swing(&mut ring(60), held)));
    assert_eq!(tap, None);
    let (half, whole) = (half.unwrap(), whole.unwrap());
    assert!(half < whole * 0.7 && half > whole * 0.3, "{half} and {whole}");
}

#[test]
fn it_waits_drawn_for_as_long_as_it_is_held() {
    let mut world = ring(400);
    for _ in 0..600 {
        world.step(&[Input { buttons: Buttons::RIGHT_HAND, ..Input::default() }, Input::default()]);
    }
    assert_eq!(world.mechs[0].drawn(&world.rig(0)), Some(Fp::ONE));
    assert!(!world.mechs[0].leaps());
}

#[test]
fn a_target_further_off_than_that_is_out_of_reach() {
    assert_eq!(hit(&swing(&mut ring(330), 60)), None);
}

#[test]
fn a_dash_aside_gets_away_from_it() {
    let mut world = ring(110);
    let mut hits = 0;
    for tick in 0..200 {
        let swinging = if (90..150).contains(&tick) { Buttons::RIGHT_HAND } else { Buttons::default() };
        // As soon as it comes, off to the side, and on.
        let (buttons, right) = if tick >= 152 { (Buttons::QUICK_BOOST, 127) } else { (Buttons::default(), 0) };
        let aside = Input { buttons, move_right: right, yaw: 0x8000, ..Input::default() };
        world.step(&[Input { buttons: swinging, ..Input::default() }, aside]);
        hits += world.events.iter().filter(|event| matches!(event.kind, EventKind::Hit { weapon: Weapon::Hammer, .. })).count();
    }
    assert_eq!(hits, 0);
}

#[test]
fn the_burst_sweeps_missiles_out_of_the_air() {
    let mut world = ring(200);
    let (mut fired, mut hits) = (0, 0);
    for tick in 0..260 {
        // Drawn all the while, and let go as they arrive.
        let near =
            world.projectiles.iter().any(|shot| shot.owner == 1 && (shot.position - world.mechs[0].middle()).length() < 60);
        let buttons = if near || fired > 0 && hits > 0 { Buttons::default() } else { Buttons::RIGHT_HAND };
        let launch = if (100..104).contains(&tick) { Buttons::SHOULDERS } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }, Input { buttons: launch, yaw: 0x8000, ..Input::default() }]);
        for event in &world.events {
            match event.kind {
                EventKind::Launched { weapon: Weapon::Missile, .. } => fired += 1,
                EventKind::Hit { weapon: Weapon::Missile, .. } if event.mech == 0 => hits += 1,
                _ => {}
            }
        }
    }
    assert!(fired == 16 && hits < 8, "{hits} of {fired} hit");
}
