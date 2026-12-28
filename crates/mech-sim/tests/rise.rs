//! Dashes that go where the view goes, and the burst and the climb that go straight up.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, EventKind, Fp, Input, Mech, Tuning, Vec3Fp, World, fp_int};

const DASH: Buttons = Buttons::QUICK_BOOST;
const UP: Buttons = Buttons::JUMP;
const HIGH: i32 = 300;

fn on_the_ground() -> World {
    World::new(Arena::flat(16_000), Tuning::default(), 1)
}

fn in_the_air() -> World {
    let mut world = on_the_ground();
    let mech = &mut world.mechs[0];
    (mech.position, mech.grounded) = (Vec3Fp::ints(0, HIGH, 0), false);
    world
}

/// The stick, how many degrees up it looks, and what is held.
fn asks(right: i8, forward: i8, degrees: i32, buttons: Buttons) -> Input {
    Input { move_right: right, move_forward: forward, pitch: (degrees * 65_536 / 360) as i16, buttons, ..Input::default() }
}

fn hold(world: &mut World, input: Input, ticks: u32) {
    (0..ticks).for_each(|_| world.step(&[input]));
}

fn going(world: &World) -> (f64, f64, f64) {
    let Vec3Fp { x, y, z } = world.mechs[0].velocity;
    (x.to_num(), y.to_num(), -z.to_num::<f64>())
}

/// How many degrees up it goes after a dash was held for this long.
fn angle(mut world: World, input: Input) -> f64 {
    hold(&mut world, input, 30);
    let (x, y, z) = going(&world);
    let speed = (x * x + y * y + z * z).sqrt();
    assert!((speed - world.tuning.dash_speed.to_num::<f64>()).abs() < 2.0, "{speed} m/s");
    y.atan2(x.hypot(z)).to_degrees()
}

#[test]
fn forward_goes_where_it_looks_from_the_ground_and_in_the_air() {
    for up in [30, 45, 70] {
        for world in [on_the_ground(), in_the_air()] {
            let went = angle(world, asks(0, 127, up, DASH));
            assert!((went - f64::from(up)).abs() < 1.0, "{went} for {up}");
        }
    }
    let went = angle(in_the_air(), asks(0, 127, -40, DASH));
    assert!((went + 40.0).abs() < 1.0, "{went}");
}

#[test]
fn a_view_that_is_nearly_level_is_level_and_from_there_nothing_jumps() {
    let mut last = 0.0;
    for up in 0..=40 {
        let went = angle(in_the_air(), asks(0, 127, up, DASH));
        assert!(up > 11 || went == 0.0, "{went} for {up}");
        assert!((last..last + 2.6).contains(&went), "{went} for {up}, after {last}");
        last = went;
    }
    let mut world = on_the_ground();
    hold(&mut world, asks(0, 127, 11, DASH), 40);
    assert!(world.mechs[0].grounded);
}

#[test]
fn on_the_ground_nothing_goes_down_or_hops_backward() {
    for input in [asks(0, 127, -50, DASH), asks(0, -127, -50, DASH), asks(0, -127, 50, DASH), asks(127, 0, 60, DASH)] {
        let mut world = on_the_ground();
        hold(&mut world, input, 40);
        let (x, y, z) = going(&world);
        assert!(world.mechs[0].grounded && y == 0.0);
        assert!((x.hypot(z) - 165.0).abs() < 1.0, "{x} {z}");
    }
}

#[test]
fn backward_in_the_air_is_straight_away_from_where_it_looks() {
    let went = angle(in_the_air(), asks(0, -127, -40, DASH));
    assert!((went - 40.0).abs() < 1.0, "{went}");
    // Pulled back out of a dive, it runs back up the same line.
    let mut world = in_the_air();
    hold(&mut world, asks(0, 127, -40, DASH), 40);
    let down = going(&world);
    hold(&mut world, asks(0, -127, -40, DASH), 40);
    let up = going(&world);
    assert!((down.1 + up.1).abs() < 1.0 && (down.2 + up.2).abs() < 1.0, "{down:?} {up:?}");
}

#[test]
fn to_the_side_it_stays_level() {
    for up in [-60, 60] {
        assert_eq!(angle(in_the_air(), asks(127, 0, up, DASH)), 0.0);
    }
}

#[test]
fn a_dive_goes_on_along_the_ground() {
    let mut world = in_the_air();
    hold(&mut world, asks(0, 127, -60, DASH), 150);
    let (_, y, z) = going(&world);
    assert!(world.mechs[0].grounded && y == 0.0 && (z - 165.0).abs() < 1.0, "{z}");
}

#[test]
fn it_costs_more_the_more_it_climbs() {
    let cost = |forward: i8, up: i32| {
        let mut world = in_the_air();
        hold(&mut world, asks(0, forward, up, DASH), 60);
        (world.tuning.energy_max - world.mechs[0].energy).to_num::<f64>()
    };
    let level = cost(127, 0);
    assert!((cost(127, -45) - level).abs() < 0.1, "down is no dearer");
    assert!(cost(127, 30) > level * 1.25 && cost(127, 80) > level * 1.5);
    assert!((cost(-127, -45) - cost(127, 45)).abs() < 0.1, "backing up and away costs as much");
}

/// The highest that it got, and when it was down again.
fn hop(input: Input, held: u32) -> (f64, u32) {
    let mut world = on_the_ground();
    hold(&mut world, input, held);
    let mut top = Fp::ZERO;
    for tick in held..1_200 {
        world.step(&[Input::default()]);
        top = top.max(world.mechs[0].position.y);
        if world.mechs[0].grounded {
            return (top.to_num(), tick);
        }
    }
    panic!("it never came down");
}

#[test]
fn a_tap_is_a_sharp_burst_and_holding_climbs_fast() {
    let (high, down) = hop(asks(0, 0, 0, UP), 4);
    assert!((25.0..36.0).contains(&high), "{high} m");
    assert!(down < 105, "{down} ticks in the air");
    let mut world = on_the_ground();
    hold(&mut world, asks(0, 0, 0, UP), 12);
    assert!(world.mechs[0].position.y > 17, "over its own height at once: {}", world.mechs[0].position.y);
    hold(&mut world, asks(0, 0, 0, UP), 60);
    let (_, up, _) = going(&world);
    assert!((90.0..110.0).contains(&up) && world.mechs[0].climbing, "{up} m/s");
}

#[test]
fn a_climb_that_ends_doesnt_shoot_on_up() {
    let mut world = on_the_ground();
    hold(&mut world, asks(0, 0, 0, UP), 90);
    let from = world.mechs[0].position.y;
    let mut top = from;
    for _ in 0..120 {
        world.step(&[Input::default()]);
        top = top.max(world.mechs[0].position.y);
    }
    assert!((5..20).contains(&(top - from).to_num::<i32>()), "{}", top - from);
}

#[test]
fn it_bursts_up_in_the_air_too_and_waits_for_its_rest() {
    let mut world = in_the_air();
    let mut bursts = Vec::new();
    for tick in 0..90 {
        let pressed = tick % 6 < 3;
        world.step(&[asks(0, 0, 0, if pressed { UP } else { Buttons::default() })]);
        if world.events.iter().any(|event| event.kind == EventKind::Vaulted) {
            bursts.push(tick);
        }
    }
    assert!(bursts.len() >= 3 && bursts.windows(2).all(|pair| pair[1] - pair[0] >= 30), "{bursts:?}");
}

#[test]
fn with_an_empty_tank_its_legs_still_jump() {
    let mut world = on_the_ground();
    (world.mechs[0].energy, world.mechs[0].burnout) = (Fp::ZERO, true);
    let mut top = Fp::ZERO;
    for tick in 0..60 {
        world.step(&[asks(0, 0, 0, if tick < 30 { UP } else { Buttons::default() })]);
        top = top.max(world.mechs[0].position.y);
        assert!(!world.mechs[0].climbing);
    }
    assert!((5..16).contains(&top.to_num::<i32>()), "{top}");
}

#[test]
fn a_burst_up_works_in_the_middle_of_a_dash_and_throws_the_aim_off() {
    let mut world = on_the_ground();
    hold(&mut world, asks(127, 0, 0, DASH), 40);
    hold(&mut world, asks(127, 0, 0, DASH.with(UP)), 6);
    let (x, y, _) = going(&world);
    assert!(x > 160.0 && y > 100.0, "{x} {y}");
    let mut world = on_the_ground();
    hold(&mut world, asks(0, 0, 0, UP), 2);
    assert!(world.mechs[0].sway > Fp::lit("0.3"), "{}", world.mechs[0].sway);
}

/// How high one full tank takes it, by every way there is. Taps with a rest in between go on for as long as somebody
/// likes, since the tank fills in the air: fights between bots say that there is nothing to be won up there.
#[test]
fn a_full_tank_only_goes_so_high() {
    let high = |input: fn(u32) -> Input| {
        let mut world = on_the_ground();
        let mut top = Fp::ZERO;
        for tick in 0..1_800 {
            world.step(&[input(tick)]);
            top = top.max(world.mechs[0].position.y);
            if world.mechs[0].burnout {
                return (top.to_num::<f64>(), f64::from(tick) / 60.0);
            }
        }
        (top.to_num(), 30.0)
    };
    type Way = (&'static str, fn(u32) -> Input);
    let ways: [Way; 4] = [
        ("climb", |_| asks(0, 0, 0, UP)),
        ("bursts", |tick| asks(0, 0, 0, if tick % 32 < 4 { UP } else { Buttons::default() })),
        ("dash", |_| asks(0, 127, 80, DASH)),
        ("afterburner", |tick| asks(0, 0, 80, if tick % 140 < 60 { Buttons::AFTERBURNER } else { Buttons::default() })),
    ];
    for (name, way) in ways {
        let (metres, seconds) = high(way);
        println!("{name}: {metres:.0} m in {seconds:.1} s");
        assert!(name == "afterburner" || metres < 640.0, "{name}: {metres} m");
    }
}

/// With the old dash everything is level, and nothing bursts.
#[test]
fn the_old_dash_knows_none_of_it() {
    let mut world = on_the_ground();
    world.tuning.dash_holds = fp_int(0);
    hold(&mut world, asks(0, 127, 60, DASH), 10);
    assert!(world.mechs[0].grounded);
    hold(&mut world, asks(0, 0, 0, UP), 30);
    let Mech { velocity, .. } = &world.mechs[0];
    assert!(velocity.y <= 46, "{}", velocity.y);
}
