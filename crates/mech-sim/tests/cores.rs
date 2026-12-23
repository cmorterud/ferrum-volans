//! Cores: what fills them, and what each of them does.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, CoreKind, EventKind, Fp, Input, Loadout, Slot, Tuning, Vec3Fp, World, fp_int};

/// One with this core, its shoulders on the other, who stands `far` in front of it.
fn facing(core: &str, far: i32) -> World {
    let mut made = Loadout::default();
    made.set(Slot::Core, core).unwrap();
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    let arena = Arena::new(fp_int(1_000), fp_int(1_000), Vec::new(), spawns);
    World::with_loadouts(arena, Tuning::default(), &[made, Loadout::default()])
}

fn hold(buttons: Buttons) -> [Input; 2] {
    [Input { buttons, ..Input::default() }, Input { yaw: 0x8000, ..Input::default() }]
}

/// Steps with these buttons down, and tells what happened to the first.
fn play(world: &mut World, ticks: u32, buttons: Buttons) -> Vec<EventKind> {
    let mut seen = Vec::new();
    for _ in 0..ticks {
        world.step(&hold(buttons));
        seen.extend(world.events.iter().filter(|event| event.mech == 0).map(|event| event.kind));
    }
    seen
}

fn fill(world: &mut World) {
    world.mechs[0].core.charge = Fp::ONE;
}

#[test]
fn damage_dealt_and_taken_fills_it() {
    let mut world = facing("floodtide", 200);
    play(&mut world, 60, Buttons::default());
    assert_eq!(world.mechs[0].core.charge, 0);
    // The other one is shot at until it falls.
    let (mut ready, mut before) = (false, Fp::ZERO);
    for _ in 0..3_000 {
        world.step(&hold(Buttons::RIGHT_HAND.with(Buttons::LEFT_HAND)));
        ready |= world.events.iter().any(|event| event.mech == 0 && event.kind == EventKind::CoreReady);
        assert!(world.mechs[0].core.charge >= before);
        before = world.mechs[0].core.charge;
    }
    assert!(ready && world.mechs[0].core_ready());
    // The one without a core has nothing to show for all it took.
    assert_eq!(world.mechs[1].core, Default::default());

    let mut world = facing("floodtide", 200);
    for _ in 0..400 {
        let fire = Input { yaw: 0x8000, buttons: Buttons::RIGHT_HAND, ..Input::default() };
        world.step(&[Input::default(), fire]);
    }
    assert!(world.mechs[0].core.charge > 0, "it was hit");
}

#[test]
fn a_press_does_nothing_until_it_is_full_and_empties_it() {
    let mut world = facing("floodtide", 200);
    world.mechs[0].core.charge = Fp::lit("0.9");
    assert!(!play(&mut world, 2, Buttons::CORE).contains(&EventKind::Core { kind: CoreKind::Floodtide }));
    play(&mut world, 1, Buttons::default());
    fill(&mut world);
    assert!(play(&mut world, 2, Buttons::CORE).contains(&EventKind::Core { kind: CoreKind::Floodtide }));
    assert_eq!(world.mechs[0].core.charge, 0);
}

#[test]
fn a_floodtide_keeps_the_energy_full_for_eight_seconds() {
    let mut world = facing("floodtide", 200);
    let (climbs, full) = (Buttons::JUMP, world.tuning.energy_max);
    play(&mut world, 200, climbs);
    assert!(world.mechs[0].energy < full - fp_int(40), "climbing costs energy");
    fill(&mut world);
    play(&mut world, 1, climbs.with(Buttons::CORE));
    for _ in 0..478 {
        world.step(&hold(climbs));
        assert!(world.mechs[0].energy > full - Fp::ONE, "{}", world.mechs[0].energy);
    }
    let seen = play(&mut world, 120, climbs);
    assert!(seen.contains(&EventKind::CoreSpent) && world.mechs[0].energy < full - fp_int(10));
}

#[test]
fn a_broadside_loads_and_fires_everything() {
    let mut world = facing("broadside", 200);
    // Everything has just been fired.
    let all = Buttons::RIGHT_HAND.with(Buttons::SHOULDERS).with(Buttons::LEFT_HAND);
    play(&mut world, 60, Buttons::default());
    play(&mut world, 60, all);
    let waits = world.mechs[0].weapons.map(|mount| mount.wait);
    assert!(waits.iter().filter(|wait| **wait > 0).count() >= 2, "{waits:?}");
    fill(&mut world);
    let seen = play(&mut world, 60, Buttons::CORE);
    for mount in 0..3 {
        let fired = seen.iter().filter(|kind| matches!(kind, EventKind::Launched { mount: from, .. } if *from == mount));
        assert!(fired.count() > 0, "the weapon at {mount}");
    }
}

#[test]
fn a_broadside_burns_a_whole_beam_and_opens_the_chest() {
    let mut world = facing("broadside", 200);
    world.mechs[0].loadout.set(Slot::RightHand, "solstice").unwrap();
    world.mechs[0].loadout.set(Slot::Torso, "portcullis").unwrap();
    play(&mut world, 60, Buttons::default());
    fill(&mut world);
    play(&mut world, 1, Buttons::CORE);
    let (mut burnt, mut open) = (0, false);
    for _ in 0..400 {
        world.step(&hold(Buttons::default()));
        burnt += world.beams.len();
        open |= world.mechs[0].gates_open();
    }
    assert!(open && burnt >= 115, "it burned for {burnt} ticks");
    assert_eq!(world.mechs[0].core.left, 0, "and is over");
}

#[test]
fn a_molt_stops_missiles_strikes_who_is_near_and_leaves_a_lighter_mech() {
    let mut world = facing("molt", 40);
    let before = world.rig(0);
    // Missiles that are almost there.
    for _ in 0..75 {
        world.step(&[Input::default(), Input { yaw: 0x8000, buttons: Buttons::SHOULDERS, ..Input::default() }]);
    }
    assert!(!world.projectiles.is_empty());
    fill(&mut world);
    let (armor, theirs) = (world.mechs[0].armor, world.mechs[1].armor);
    play(&mut world, 1, Buttons::CORE);
    play(&mut world, 24, Buttons::default());
    let own = world.tuning;
    assert!(world.projectiles.iter().all(|shot| (shot.position - world.mechs[0].middle()).length() > 40), "they are gone");
    assert!(world.mechs[1].armor <= theirs - own.molt_damage + Fp::ONE);
    assert!(world.mechs[0].core.molted && world.mechs[0].armor > armor - fp_int(200));
    let after = world.rig(0);
    assert!(after.weight == before.weight - own.molt_weight && after.body.boost_speed > before.body.boost_speed);

    // From now on every hit does more, and there is nothing left to throw.
    let hit = |molted: bool| {
        let mut world = facing("molt", 200);
        world.mechs[0].core.molted = molted;
        for _ in 0..200 {
            world.step(&[Input::default(), Input { yaw: 0x8000, buttons: Buttons::RIGHT_HAND, ..Input::default() }]);
        }
        assert!(!molted || world.mechs[0].core.charge == 0);
        (world.tuning.armor_max - world.mechs[0].armor).to_num::<f64>()
    };
    let (whole, bare) = (hit(false), hit(true));
    assert!(whole > 0.0 && (bare / whole - 1.3).abs() < 0.02, "{bare} against {whole}");
}

#[test]
fn a_mech_that_comes_back_is_whole_again() {
    let mut world = facing("molt", 200);
    fill(&mut world);
    play(&mut world, 1, Buttons::CORE);
    assert!(world.mechs[0].core.molted);
    world.mechs[0].armor = Fp::ONE;
    let shoots = Input { yaw: 0x8000, buttons: Buttons::RIGHT_HAND, ..Input::default() };
    for _ in 0..600 {
        world.step(&[Input::default(), shoots]);
        if world.events.iter().any(|event| event.kind == EventKind::Respawned) {
            assert_eq!(world.mechs[0].core, Default::default());
            return;
        }
    }
    panic!("it never came back");
}

#[test]
fn a_floodtide_drives_engines_and_loads_weapons_harder() {
    // How far it gets in five seconds, and how often it fires.
    let run = |core: bool| {
        let mut world = facing("floodtide", 900);
        play(&mut world, 60, Buttons::default());
        if core {
            fill(&mut world);
            play(&mut world, 1, Buttons::CORE);
        }
        let from = world.mechs[0].position;
        let mut shots = 0;
        for _ in 0..300 {
            world.step(&[Input { move_right: 127, buttons: Buttons::RIGHT_HAND, ..Input::default() }, Input::default()]);
            shots += world.events.iter().filter(|event| matches!(event.kind, EventKind::Launched { .. })).count();
        }
        ((world.mechs[0].position - from).length().to_num::<f64>(), shots)
    };
    let ((usual, few), (far, many)) = (run(false), run(true));
    assert!(far > usual * 1.2, "{far} m, and {usual} m");
    assert!(many > few, "{many} shots, and {few}");
}
