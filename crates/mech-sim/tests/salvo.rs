//! What fires many at once: slugs, rockets, mortar shells and bomblets.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, EventKind, Fp, Input, Loadout, Mech, Slot, Solid, Tuning, Vec3Fp, Weapon, World, fp_int};

/// One with this weapon, and another that stands `far` in front of it.
fn facing(slot: Slot, id: &str, far: i32, solids: Vec<Solid>) -> World {
    let mut made = Loadout::default();
    made.set(slot, id).unwrap();
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    let arena = Arena::new(fp_int(1_000), fp_int(1_000), solids, spawns);
    let mut tuning = Tuning::default();
    // Tough enough to be hit by all of it.
    (tuning.armor_max, tuning.stagger_limit) = (fp_int(20_000), fp_int(2_000));
    World::with_loadouts(arena, tuning, &[made, Loadout::default()])
}

/// Pulls the trigger once after a second, for the lock, while the other one does as it is told.
fn fire(world: &mut World, slot: Slot, ticks: u32, other: impl Fn(u32) -> Input) -> Vec<(u32, EventKind)> {
    let button = [Buttons::CANNON, Buttons::MISSILES, Buttons::PLASMA][slot.mount()];
    let mut seen = Vec::new();
    for tick in 0..ticks {
        let buttons = if tick == 60 { button } else { Buttons::default() };
        let gap = world.mechs[1].position - world.mechs[0].position;
        let yaw = mech_sim::math::yaw_of(gap.flat());
        let up = gap.y.to_num::<f64>().atan2(gap.flat().length().to_num());
        let pitch = (up / std::f64::consts::TAU * 65_536.0) as i16;
        world.step(&[Input { yaw, pitch, buttons, ..Input::default() }, other(tick)]);
        seen.extend(world.events.iter().map(|event| (tick, event.kind)));
    }
    seen
}

fn stands(_: u32) -> Input {
    Input { yaw: 0x8000, ..Input::default() }
}

/// Boosts to its side from when the trigger is pulled.
fn runs(tick: u32) -> Input {
    Input { yaw: 0x8000, move_right: if tick > 60 { 127 } else { 0 }, ..Input::default() }
}

fn count(seen: &[(u32, EventKind)], what: impl Fn(&EventKind) -> bool) -> usize {
    seen.iter().filter(|(_, kind)| what(kind)).count()
}

fn hurt(world: &World) -> f64 {
    (world.tuning.armor_max - world.mechs[1].armor).to_num()
}

#[test]
fn a_scatter_cannon_is_brutal_close_by_and_wasted_far_off() {
    let share = |far| {
        let mut world = facing(Slot::RightHand, "thresher", far, Vec::new());
        let seen = fire(&mut world, Slot::RightHand, 130, stands);
        let fired = count(&seen, |kind| matches!(kind, EventKind::Launched { weapon: Weapon::Scatter, .. }));
        assert_eq!(fired, 14);
        count(&seen, |kind| matches!(kind, EventKind::Hit { weapon: Weapon::Scatter, .. })) as f64 / fired as f64
    };
    let [close, middle, far] = [25, 100, 220].map(share);
    assert!(close > 0.8 && (0.2..0.7).contains(&middle) && far < 0.25, "{close} {middle} {far}");
}

#[test]
fn a_volley_of_rockets_rolls_on_and_goes_straight() {
    let mut world = facing(Slot::Shoulders, "stampede", 200, Vec::new());
    let seen = fire(&mut world, Slot::Shoulders, 300, stands);
    let fired: Vec<u32> = seen
        .iter()
        .filter(|(_, kind)| matches!(kind, EventKind::Launched { weapon: Weapon::Rocket, .. }))
        .map(|(tick, _)| *tick)
        .collect();
    assert_eq!((fired.len(), fired[39] - fired[0]), (40, 39 * 3), "two seconds of it");
    assert!(hurt(&world) > 700.0, "only {} on what stands still", hurt(&world));
    // None of them turns.
    assert!(world.projectiles.iter().all(|shot| shot.target.is_none()));
}

#[test]
fn shells_fall_where_they_were_marked_and_when() {
    let mut world = facing(Slot::Shoulders, "carillon", 300, Vec::new());
    let seen = fire(&mut world, Slot::Shoulders, 300, stands);
    let marked: Vec<(u32, Vec3Fp)> = seen
        .iter()
        .filter_map(|(tick, kind)| if let EventKind::Lobbed { at, .. } = kind { Some((*tick, *at)) } else { None })
        .collect();
    assert_eq!(marked.len(), 8);
    let landed: Vec<(u32, Vec3Fp)> = (seen.iter())
        .filter_map(|(tick, kind)| match kind {
            EventKind::Burst { weapon: Weapon::Mortar, at, .. } | EventKind::Hit { weapon: Weapon::Mortar, at, .. } => {
                Some((*tick, *at))
            }
            _ => None,
        })
        .collect();
    assert_eq!(landed.len(), 8);
    for ((when, at), (then, there)) in marked.iter().zip(&landed) {
        assert!((90..=97).contains(&(then - when)), "a warning of {} ticks", then - when);
        assert!((*at - *there).flat().length() < 1, "{at:?} {there:?}");
    }
    assert!(hurt(&world) > 900.0, "only {} on what stands still", hurt(&world));
}

/// Dead on for what stands, and for what goes on as it was. What turns round in time gets away.
#[test]
fn whoever_moves_off_the_marks_is_safe() {
    let after = |other: fn(u32) -> Input| {
        let mut world = facing(Slot::Shoulders, "carillon", 300, Vec::new());
        fire(&mut world, Slot::Shoulders, 300, other);
        hurt(&world)
    };
    let weaves = |tick: u32| Input {
        yaw: 0x8000,
        move_right: if (tick / 40).is_multiple_of(2) { 127 } else { -127 },
        buttons: if tick.is_multiple_of(40) { Buttons::QUICK_BOOST } else { Buttons::default() },
        ..Input::default()
    };
    let (stood, wove) = (after(stands), after(weaves));
    assert!(wove < stood * 0.6, "{stood} {wove}");
}

#[test]
fn a_roof_keeps_shells_off() {
    let roof = Solid { min: Vec3Fp::ints(-90, 40, -390), max: Vec3Fp::ints(90, 44, -210) };
    let mut world = facing(Slot::Shoulders, "carillon", 300, vec![roof]);
    let seen = fire(&mut world, Slot::Shoulders, 300, stands);
    let on_top = |kind: &EventKind| matches!(kind, EventKind::Lobbed { at, .. } if (at.y - fp_int(44)).abs() < Fp::ONE);
    assert_eq!((count(&seen, on_top), hurt(&world)), (8, 0.0));
}

#[test]
fn a_shell_opens_over_its_target_and_rains_behind_cover() {
    // Too high to shoot over, but it stands a little in front.
    let wall = Solid { min: Vec3Fp::ints(-40, 0, -285), max: Vec3Fp::ints(40, 14, -280) };
    for (cover, solids) in [(false, Vec::new()), (true, vec![wall])] {
        let mut world = facing(Slot::RightHand, "chandelier", 300, solids);
        if cover {
            // It sees over the wall from up there, and shoots down.
            world.mechs[0] = Mech::with_loadout(Vec3Fp::ints(0, 200, 0), 0, &world.tuning, world.mechs[0].loadout);
        }
        let seen = fire(&mut world, Slot::RightHand, 260, stands);
        let opened = seen.iter().find_map(|(_, kind)| match kind {
            EventKind::Burst { weapon: Weapon::Cluster, at, .. } => Some(*at),
            _ => None,
        });
        if !cover {
            let at = opened.expect("it opens");
            assert!((30..60).contains(&at.y.to_num::<i32>()) && (at.z + fp_int(300)).abs() < 20, "{at:?}");
            assert_eq!(count(&seen, |kind| matches!(kind, EventKind::Launched { weapon: Weapon::Bomblet, .. })), 22);
        }
        assert!(hurt(&world) > 250.0, "only {}", hurt(&world));
        assert!(world.projectiles.is_empty(), "all of it comes down");
    }
}

#[test]
fn marks_belong_to_the_checksum() {
    let mut world = facing(Slot::Shoulders, "carillon", 300, Vec::new());
    fire(&mut world, Slot::Shoulders, 70, runs);
    let whole = world.checksum();
    world.marked.pop();
    assert_ne!(whole, world.checksum());
}
