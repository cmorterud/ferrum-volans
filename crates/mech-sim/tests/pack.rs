//! The pack of drones, and the shield that throws back what it swallows.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, EventKind, Fp, Input, Loadout, Slot, Solid, Tuning, Vec3Fp, Weapon, World, fp_int};

fn facing(slot: Slot, id: &str, far: i32, solids: Vec<Solid>) -> World {
    let mut made = Loadout::default();
    made.set(slot, id).unwrap();
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    let arena = Arena::new(fp_int(1_000), fp_int(1_000), solids, spawns);
    World::with_loadouts(arena, Tuning::default(), &[made, Loadout::default()])
}

fn hold(buttons: Buttons) -> Input {
    Input { buttons, ..Input::default() }
}

fn other(buttons: Buttons) -> Input {
    Input { yaw: 0x8000, buttons, ..Input::default() }
}

fn hurt(world: &World, mech: usize) -> f64 {
    (world.tuning.armor_max - world.mechs[mech].armor).to_num()
}

#[test]
fn a_pack_circles_its_target_and_fires_in_turn_until_it_is_spent() {
    let mut world = facing(Slot::Shoulders, "wolfpack", 300, Vec::new());
    let (mut left, mut down, mut fired) = (0, 0, Vec::new());
    for tick in 0..900 {
        let buttons = if tick == 60 { Buttons::SHOULDERS } else { Buttons::default() };
        world.step(&[hold(buttons), other(Buttons::default())]);
        for event in &world.events {
            match event.kind {
                EventKind::Released { .. } => left += 1,
                EventKind::DroneDown { .. } => down += 1,
                EventKind::Launched { weapon: Weapon::Drone, .. } => fired.push(tick),
                _ => {}
            }
        }
        if tick == 450 {
            assert_eq!(world.drones.len(), 6);
            for drone in &world.drones {
                let far = (drone.position - world.mechs[1].middle()).length();
                assert!((30..90).contains(&far.to_num::<i32>()), "{far} m off");
            }
        }
    }
    assert_eq!((left, down, world.drones.len()), (6, 6, 0), "they last twelve seconds");
    assert!(fired.windows(2).all(|two| two[1] - two[0] >= 15), "one at a time");
    assert!(fired.len() > 25 && hurt(&world, 1) > 300.0, "{} shots, {} of damage", fired.len(), hurt(&world, 1));
}

#[test]
fn drones_can_be_shot_down_and_outrun() {
    let mut world = facing(Slot::Shoulders, "wolfpack", 300, Vec::new());
    for tick in 0..200 {
        let buttons = if tick == 60 { Buttons::SHOULDERS } else { Buttons::default() };
        world.step(&[hold(buttons), other(Buttons::default())]);
    }
    let mut shot_at = world.clone();
    // The other one looks straight at one of them, and lets off its laser.
    let mut down = false;
    for tick in 0..200 {
        let Some(drone) = shot_at.drones.first().copied() else { break };
        let gap = drone.position + drone.velocity.scaled(Fp::lit("0.08")) - (shot_at.mechs[1].position + Vec3Fp::up(fp_int(20)));
        let yaw = mech_sim::math::yaw_of(gap.flat());
        let pitch = (gap.y.to_num::<f64>().atan2(gap.flat().length().to_num()) / std::f64::consts::TAU * 65_536.0) as i16;
        let buttons = if tick % 4 < 2 { Buttons::RIGHT_HAND } else { Buttons::default() };
        shot_at.mechs[1].locked = false;
        shot_at.mechs[1].lock = Fp::ZERO;
        shot_at.step(&[Input::default(), Input { yaw, pitch, buttons, ..Input::default() }]);
        down |= shot_at.events.iter().any(|event| matches!(event.kind, EventKind::DroneDown { .. }));
        if down {
            break;
        }
    }
    assert!(down, "none was hit");

    // An afterburner takes it out of their reach.
    for tick in 0..240 {
        let buttons = if tick < 70 { Buttons::AFTERBURNER } else { Buttons::default() };
        world.step(&[Input::default(), other(buttons)]);
    }
    let near = world.drones.iter().map(|drone| (drone.position - world.mechs[1].middle()).length()).min().unwrap();
    assert!(near > 170, "{near} m behind");
}

#[test]
fn a_shield_swallows_fire_and_throws_it_back() {
    let mut world = facing(Slot::RightHand, "floodgate", 200, Vec::new());
    let (mut swallowed, mut most, mut wave, mut struck) = (0, Fp::ZERO, None, 0.0);
    for tick in 0..340 {
        let up = if tick >= 60 { Buttons::RIGHT_HAND } else { Buttons::default() };
        let fires = if (70..200).contains(&tick) { Buttons::RIGHT_HAND.with(Buttons::SHOULDERS) } else { Buttons::default() };
        world.step(&[hold(up), other(fires)]);
        most = most.max(world.mechs[0].wards[0]);
        for event in &world.events {
            match event.kind {
                EventKind::Swallowed { .. } => swallowed += 1,
                EventKind::Launched { weapon: Weapon::Ward, .. } => wave = Some(tick),
                EventKind::Hit { weapon: Weapon::Ward, damage, .. } => struck = damage.to_num(),
                _ => {}
            }
        }
        if tick < 240 {
            assert_eq!(hurt(&world, 0), 0.0, "nothing gets through at {tick}");
        }
    }
    assert!(swallowed > 5 && most > 300, "{swallowed} shots, {most}");
    assert_eq!(wave, Some(60 + 180), "after three seconds");
    let least = world.tuning.ward_least;
    assert!((struck - (least + most).to_num::<f64>()).abs() < 2.0, "{struck} from {most}");
    assert_eq!(world.mechs[0].wards, [Fp::ZERO; 2]);
}

#[test]
fn letting_go_throws_it_back_at_once() {
    let mut world = facing(Slot::RightHand, "floodgate", 200, Vec::new());
    let mut waves = Vec::new();
    for tick in 0..300 {
        // A long hold, and then a tap.
        let up = if (60..150).contains(&tick) { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.step(&[hold(up), other(Buttons::RIGHT_HAND)]);
        let thrown = |event: &mech_sim::Event| matches!(event.kind, EventKind::Launched { weapon: Weapon::Ward, .. });
        waves.extend(world.events.iter().any(thrown).then_some(tick));
    }
    assert_eq!(waves, [150]);
    let mut world = facing(Slot::RightHand, "floodgate", 200, Vec::new());
    for _ in 0..60 {
        world.step(&[Input::default(), other(Buttons::default())]);
    }
    let tap = |tick: i32| hold(if tick == 0 { Buttons::RIGHT_HAND } else { Buttons::default() });
    let up = (0..60).filter(|tick| {
        world.step(&[tap(*tick), other(Buttons::default())]);
        world.mechs[0].ward().is_some()
    });
    assert_eq!(up.count(), 15, "a quarter of a second at least");
}

#[test]
fn a_shield_is_open_behind_and_gives_little_if_nobody_shoots() {
    // It looks the other way.
    let mut world = facing(Slot::RightHand, "floodgate", 200, Vec::new());
    for tick in 0..200 {
        let up = if tick >= 60 { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.step(&[Input { yaw: 0x8000, ..hold(up) }, other(Buttons::RIGHT_HAND)]);
    }
    assert!(hurt(&world, 0) > 100.0);

    let mut world = facing(Slot::RightHand, "floodgate", 200, Vec::new());
    for tick in 0..340 {
        let up = if tick == 60 { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.step(&[hold(up), other(Buttons::default())]);
    }
    assert!((hurt(&world, 1) - world.tuning.ward_least.to_num::<f64>()).abs() < 1.0, "{}", hurt(&world, 1));
}
