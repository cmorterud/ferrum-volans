//! Whoever is behind the engines is thrown back and burnt.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, EventKind, Fp, Input, Tuning, Vec3Fp, World, fp_int};

/// One mech at the middle, looking along -z, and another `right` and `back` of it.
fn pair(right: i32, back: i32) -> World {
    let mut world = World::new(Arena::flat(4_000), Tuning::default(), 2);
    world.mechs[0].position = Vec3Fp::ZERO;
    world.mechs[0].aim_yaw = 0;
    world.mechs[0].body_yaw = 0;
    world.mechs[1].position = Vec3Fp::new(fp_int(right), Fp::ZERO, fp_int(back));
    world
}

/// What the other one has lost, and how fast it was thrown at most, right and back.
fn after(world: &mut World, inputs: &[(u32, Input)]) -> (f64, f64, f64) {
    let whole = world.mechs[1].armor;
    let (mut right, mut back) = (0.0_f64, 0.0_f64);
    for &(ticks, input) in inputs {
        for _ in 0..ticks {
            world.step(&[input, Input::default()]);
            let going = world.mechs[1].velocity;
            right = if going.x.to_num::<f64>().abs() > right.abs() { going.x.to_num() } else { right };
            back = back.max(going.z.to_num());
        }
    }
    ((whole - world.mechs[1].armor).to_num(), right, back)
}

const NOTHING: Input = Input { move_right: 0, move_forward: 0, yaw: 0, pitch: 0, buttons: Buttons(0) };

fn launch() -> [(u32, Input); 2] {
    [(60, Input { buttons: Buttons::AFTERBURNER, ..NOTHING }), (30, NOTHING)]
}

#[test]
fn a_launch_throws_back_whoever_is_behind_it() {
    let (hurt, _, back) = after(&mut pair(0, 14), &launch());
    assert!((150.0..400.0).contains(&hurt) && back > 80.0, "{hurt} and {back}");
    let (further, _, slower) = after(&mut pair(0, 45), &launch());
    assert!(further < hurt && further > 0.0 && slower < back, "{further} and {slower}");
}

#[test]
fn it_does_nothing_in_front_beside_or_far_behind() {
    for (right, back) in [(0, -300), (30, 5), (0, 75)] {
        assert_eq!(after(&mut pair(right, back), &launch()), (0.0, 0.0, 0.0), "{right} right, {back} behind");
    }
}

#[test]
fn a_dash_shoves_whoever_it_leaves_behind() {
    let away = Input { move_right: 127, buttons: Buttons::QUICK_BOOST, ..NOTHING };
    let mut world = pair(-10, 0);
    let (hurt, right, _) = after(&mut world, &[(20, away)]);
    assert!((5.0..80.0).contains(&hurt) && right < -30.0, "{hurt} and {right}");
}

#[test]
fn hot_engines_blow_harder() {
    let hurt = |heat: &str| {
        let mut world = pair(0, 14);
        world.mechs[0].heat = heat.parse().unwrap();
        after(&mut world, &[(60, Input { buttons: Buttons::AFTERBURNER, ..NOTHING }), (1, NOTHING)]).0
    };
    let (cold, hot) = (hurt("0"), hurt("0.8"));
    assert!((hot / cold - 1.4).abs() < 0.03, "{cold} and {hot}");
}

#[test]
fn with_the_old_dash_there_is_none_of_it() {
    let mut world = pair(0, 14);
    world.tuning.dash_holds = Fp::ZERO;
    let mut told = false;
    for (ticks, input) in launch() {
        for _ in 0..ticks {
            world.step(&[input, Input::default()]);
            told |= world.events.iter().any(|event| matches!(event.kind, EventKind::Blasted { .. } | EventKind::Singed { .. }));
        }
    }
    assert!(!told && world.mechs[1].velocity == Vec3Fp::ZERO);
}
