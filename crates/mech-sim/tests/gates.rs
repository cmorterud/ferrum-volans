//! The guns in a torso: they open, fire and close by themselves, and an open mech is hurt more.

use mech_sim::{Arena, Buttons, CHEST, EventKind, Fp, Input, Loadout, Slot, Tuning, Vec3Fp, Weapon, World, fp_int};

fn portcullis() -> Loadout {
    let mut made = Loadout::default();
    made.set(Slot::Torso, "portcullis").unwrap();
    made
}

/// The one with the guns, and another that stands `far` in front of it.
fn facing(made: Loadout, far: i32) -> World {
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    let arena = Arena::new(fp_int(1_000), fp_int(1_000), Vec::new(), spawns);
    World::with_loadouts(arena, Tuning::default(), &[made, Loadout::default()])
}

/// Presses on these ticks, and returns what happened to the first mech or came from it.
fn play(world: &mut World, presses: &[u32], ticks: u32) -> Vec<(u32, EventKind)> {
    let mut seen = Vec::new();
    for tick in 0..ticks {
        let buttons = if presses.contains(&tick) { Buttons::GATES } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }, Input { yaw: 0x8000, ..Input::default() }]);
        seen.extend(world.events.iter().map(|event| (tick, event.kind)));
    }
    seen
}

fn gates(seen: &[(u32, EventKind)]) -> Vec<(u32, bool)> {
    let moved = |(tick, kind): &(u32, EventKind)| if let EventKind::Gates { open } = kind { Some((*tick, *open)) } else { None };
    seen.iter().filter_map(moved).collect()
}

fn rounds(seen: &[(u32, EventKind)]) -> Vec<u32> {
    let fired = |kind: &EventKind| matches!(kind, EventKind::Launched { weapon: Weapon::Rotary, mount, .. } if usize::from(*mount) == CHEST);
    seen.iter().filter(|(_, kind)| fired(kind)).map(|(tick, _)| *tick).collect()
}

#[test]
fn one_press_opens_fires_and_closes() {
    let mut world = facing(portcullis(), 200);
    let seen = play(&mut world, &[60], 400);
    let (moved, fired) = (gates(&seen), rounds(&seen));
    assert_eq!(fired.len(), 60);
    let [(opened, true), (closed, false)] = moved[..] else { panic!("{moved:?}") };
    assert_eq!(opened, 60);
    // Long enough to see it coming, and closed as the last round leaves.
    assert!(fired[0] >= opened + 40 && closed == *fired.last().unwrap(), "{} {closed}", fired[0]);
    let hits = seen.iter().filter(|(_, kind)| matches!(kind, EventKind::Hit { weapon: Weapon::Rotary, .. })).count();
    assert!(hits > 33, "most of them hit what stands still, not {hits}");
}

#[test]
fn another_press_closes_them_and_the_drums_still_have_to_be_changed() {
    let mut world = facing(portcullis(), 200);
    let seen = play(&mut world, &[60, 120, 200], 400);
    assert_eq!(gates(&seen), [(60, true), (120, false)]);
    let fired = rounds(&seen);
    assert!((1..30).contains(&fired.len()) && *fired.last().unwrap() < 120, "{fired:?}");
}

#[test]
fn an_open_mech_is_hurt_more() {
    let hurt = |presses: &[u32]| {
        let mut world = facing(portcullis(), 200);
        play(&mut world, presses, 70);
        let before = world.mechs[0].armor;
        // The other one shoots once.
        for tick in 0..40 {
            let buttons = if tick == 0 { Buttons::RIGHT_HAND } else { Buttons::default() };
            world.step(&[Input::default(), Input { yaw: 0x8000, buttons, ..Input::default() }]);
        }
        before - world.mechs[0].armor
    };
    let (closed, open) = (hurt(&[]), hurt(&[60]));
    assert!(closed > 0 && (open / closed - Fp::lit("1.5")).abs() < Fp::lit("0.01"), "{closed} {open}");
}

#[test]
fn a_stagger_slams_them_shut() {
    let mut world = facing(portcullis(), 200);
    play(&mut world, &[60], 90);
    assert!(world.mechs[0].gates_open());
    world.mechs[0].stagger_ticks = 30;
    let seen = play(&mut world, &[], 200);
    assert_eq!((gates(&seen), rounds(&seen).len()), (vec![(0, false)], 0));
}

#[test]
fn other_torsos_have_none() {
    let mut world = facing(Loadout::default(), 200);
    assert!(
        play(&mut world, &[60], 200)
            .iter()
            .all(|(_, kind)| !matches!(kind, EventKind::Gates { .. } | EventKind::Launched { .. }))
    );
}
