//! A dash that burns for as long as it is held: how it moves, what it costs, and what it does to the aim.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, EventKind, Fp, Input, Place, Tuning, Vec3Fp, World, fp_int};

const DASH: Buttons = Buttons::QUICK_BOOST;

fn flat(mechs: usize) -> World {
    World::new(Arena::flat(16_000), Tuning::default(), mechs)
}

/// The stick pushed to the right and ahead, with the dash held or not.
fn steer(right: i8, forward: i8, dash: bool) -> Input {
    let buttons = if dash { DASH } else { Buttons::default() };
    Input { move_right: right, move_forward: forward, buttons, ..Input::default() }
}

/// Holds one input for `ticks`, and gives how fast it went to the right and ahead after each.
fn go(world: &mut World, input: Input, ticks: u32) -> Vec<(f64, f64)> {
    let inputs: Vec<Input> = world.mechs.iter().enumerate().map(|(i, _)| if i == 0 { input } else { Input::default() }).collect();
    let step = |_| {
        world.step(&inputs);
        let going = world.mechs[0].velocity;
        (going.x.to_num(), -going.z.to_num::<f64>())
    };
    (0..ticks).map(step).collect()
}

fn top(world: &World) -> f64 {
    world.tuning.dash_speed.to_num()
}

#[test]
fn a_tap_is_the_short_burst_it_always_was() {
    let path = |holds: i32| {
        let mut world = flat(1);
        world.tuning.dash_holds = fp_int(holds);
        let mut path = go(&mut world, steer(127, 0, true), 4);
        path.extend(go(&mut world, steer(127, 0, false), 60));
        (path, world.mechs[0].energy)
    };
    assert_eq!(path(1), path(0));
}

#[test]
fn held_it_burns_on_far_faster_than_cruising() {
    let mut world = flat(1);
    let path = go(&mut world, steer(127, 0, true), 120);
    let top = top(&world);
    assert!(top > 1.5 * world.tuning.boost_speed.to_num::<f64>());
    assert!(path[10..].iter().all(|(right, _)| *right > top - 0.5), "{path:?}");
    assert!(world.mechs[0].dash_ticks > 90);
}

#[test]
fn it_curves_without_losing_speed() {
    let mut world = flat(1);
    go(&mut world, steer(0, 127, true), 60);
    let path = go(&mut world, steer(127, 0, true), 60);
    let slowest = path.iter().map(|(right, ahead)| right.hypot(*ahead)).fold(f64::MAX, f64::min);
    assert!(slowest > top(&world) - 1.0, "slowed to {slowest}");
    assert!(path[10].1 > path[10].0, "it can't turn on the spot: {path:?}");
    assert!(path[45].0 > top(&world) - 1.0 && path[45].1.abs() < 5.0, "after three quarters of a second {:?}", path[45]);
}

#[test]
fn pushed_the_other_way_it_reverses_on_the_spot() {
    let mut world = flat(1);
    go(&mut world, steer(127, 0, true), 60);
    let path = go(&mut world, steer(-127, 0, true), 40);
    let turned = path.iter().position(|(right, _)| *right < 0.0).unwrap();
    let whole = path.iter().position(|(right, _)| *right < 1.0 - top(&world)).unwrap();
    assert!(turned <= 14 && whole <= 26, "stood still after {turned} ticks, was back at speed after {whole}");
    assert!(path.iter().all(|(_, ahead)| ahead.abs() < 1.0), "it went round instead");
}

#[test]
fn it_drains_the_tank_and_ends_when_that_is_empty() {
    let mut world = flat(1);
    let full = world.mechs[0].energy.to_num::<f64>();
    let mut ticks = 0;
    let input = steer(127, 0, true);
    while !world.mechs[0].burnout {
        assert!(ticks < 600, "it never ran dry");
        go(&mut world, input, 1);
        ticks += 1;
    }
    let cost = world.tuning.quick_cost.to_num::<f64>();
    let seconds = 0.2 + (full - cost) / world.tuning.dash_drain.to_num::<f64>();
    assert!((f64::from(ticks) / 60.0 - seconds).abs() < 0.3, "{ticks} ticks, but {seconds} s expected");
    go(&mut world, input, 2);
    assert!(!world.mechs[0].dashing());
}

#[test]
fn let_go_it_carries_its_speed_on_for_a_while() {
    let mut world = flat(1);
    go(&mut world, steer(127, 0, true), 60);
    let path = go(&mut world, steer(127, 0, false), 60);
    let (top, boost) = (top(&world), world.tuning.boost_speed.to_num::<f64>());
    assert!(path[12].0 > (top + boost) / 2.0, "it stopped short: {}", path[12].0);
    assert!((path[59].0 - boost).abs() < 2.0, "it never came down: {}", path[59].0);
}

#[test]
fn in_the_air_it_keeps_its_height_and_jump_climbs() {
    let mut world = flat(1);
    go(&mut world, Input { buttons: Buttons::JUMP, ..Input::default() }, 60);
    let up = |world: &World| world.mechs[0].position.y.to_num::<f64>();
    go(&mut world, steer(127, 0, true), 30);
    let from = up(&world);
    go(&mut world, steer(127, 0, true), 60);
    assert!((up(&world) - from).abs() < 1.0);
    go(&mut world, Input { buttons: DASH.with(Buttons::JUMP), ..steer(127, 0, true) }, 45);
    assert!(up(&world) > from + 5.0);
}

#[test]
fn pressed_too_early_and_held_it_still_comes() {
    let mut world = flat(1);
    let bursts = |world: &World| world.events.iter().filter(|event| matches!(event.kind, EventKind::QuickBoost { .. })).count();
    let mut count = 0;
    for tick in 0..90 {
        // Taps, lets go, and then holds while it still has to wait.
        world.step(&[steer(127, 0, !(3..=14).contains(&tick))]);
        count += bursts(&world);
    }
    assert_eq!(count, 2);
    assert!(world.mechs[0].dash_ticks > 0);
}

#[test]
fn it_goes_up_and_down_in_space() {
    let mut world = World::new(Place::Drift.arena(), Tuning::default(), 1);
    let from = world.mechs[0].position.y;
    go(&mut world, Input { buttons: DASH.with(Buttons::JUMP), ..Input::default() }, 45);
    let mech = &world.mechs[0];
    assert!(mech.dash_ticks > 0 && mech.velocity.y > world.tuning.dash_speed - fp_int(2), "{:?}", mech.velocity);
    assert!(mech.position.y > from + fp_int(90));
}

/// How far a mech's aim is off after `ticks` of what `input` says.
fn sway(input: impl Fn(u32) -> Input, ticks: u32) -> f64 {
    let mut world = flat(1);
    for tick in 0..ticks {
        world.step(&[input(tick)]);
    }
    world.mechs[0].sway.to_num()
}

#[test]
fn a_hard_reversal_throws_the_aim_off_the_most_and_it_settles_after() {
    let straight = sway(|_| steer(127, 0, true), 90);
    let reversed = sway(|tick| steer(if tick < 65 { 127 } else { -127 }, 0, true), 90);
    assert!(sway(|_| steer(127, 0, false), 90) == 0.0, "cruising is steady");
    assert!((0.5..0.7).contains(&straight), "{straight}");
    assert!(reversed > 0.9, "{reversed}");
    let after = |wait: u32| sway(|tick| steer(127, 0, tick < 60), 60 + wait);
    assert!(after(10) > 0.3 && after(60) == 0.0, "{} and {}", after(10), after(60));
}

/// Two mechs 300 m apart, one of them looking at the other.
fn facing() -> World {
    let mut world = flat(2);
    for (mech, z) in world.mechs.iter_mut().zip([150, -150]) {
        mech.position = Vec3Fp::ints(0, 0, z);
    }
    world
}

#[test]
fn a_held_dash_loses_the_lock_and_letting_go_wins_it_back() {
    let mut world = facing();
    // Not far enough to a side to look past it.
    let weave = |tick: u32, dash| steer(if tick % 40 < 20 { 127 } else { -127 }, 0, dash);
    go(&mut world, Input::default(), 90);
    assert!(world.mechs[0].locked);
    for tick in 0..90 {
        go(&mut world, weave(tick, true), 1);
    }
    assert!(!world.mechs[0].locked && world.mechs[0].lock_target.is_some(), "it knows whom it wants, but has no hold");
    go(&mut world, Input::default(), 120);
    assert!(world.mechs[0].locked);
}

/// How far off its line the first shot of the cannon goes, in degrees.
fn stray(sway: i32) -> f64 {
    let mut world = facing();
    go(&mut world, Input::default(), 90);
    let mut worst = 0.0_f64;
    for _ in 0..240 {
        // Held where it is, as it would be in the middle of a dash.
        world.mechs[0].sway = fp_int(sway);
        go(&mut world, Input { buttons: Buttons::RIGHT_HAND, ..Input::default() }, 1);
        for shot in &world.projectiles {
            let (side, on) = (shot.velocity.x.to_num::<f64>(), -shot.velocity.z.to_num::<f64>());
            worst = worst.max(side.atan2(on).abs().to_degrees());
        }
        world.projectiles.clear();
    }
    worst
}

#[test]
fn shots_go_wide_of_somebody_who_was_thrown_about() {
    let (steady, thrown) = (stray(0), stray(1));
    assert!(steady < 1.0, "{steady}");
    assert!(thrown > 2.0 && thrown < 12.0, "{thrown}");
}

const CHARGE: Buttons = Buttons::AFTERBURNER;

/// Dashes to the right, winds the afterburner up from the 40th tick on, and lets go of both once it has been
/// full for `late` ticks, or `-late` ticks before it is. Then flies on for `ticks`.
fn chain(world: &mut World, late: i32, ticks: u32) -> Vec<(f64, f64)> {
    go(world, steer(127, 0, true), 40);
    let whole = world.tuning.chain_time.to_num::<f64>() * 60.0;
    let held = Input { buttons: DASH.with(CHARGE), ..steer(127, 0, true) };
    let mut path = go(world, held, (whole.round() as i32 + late) as u32);
    path.extend(go(world, Input::default(), ticks));
    path
}

fn bursts(world: &World) -> bool {
    world.mechs[0].burst_ticks > 0
}

#[test]
fn a_dash_winds_up_the_afterburner_without_bracing_and_flows_into_it() {
    let mut world = flat(1);
    let path = chain(&mut world, 0, 40);
    let slowest = path.iter().map(|(right, ahead)| right.hypot(*ahead)).fold(f64::MAX, f64::min);
    assert!(slowest > 0.6 * top(&world), "slowed to {slowest}");
    let burn = world.tuning.burn_speed.to_num::<f64>();
    assert!(path.last().unwrap().1 > burn, "{:?}", path.last());
    assert_eq!(world.mechs[0].dash_ticks, 0);
}

#[test]
fn a_launch_let_go_in_time_is_a_burst_and_cheaper() {
    let launch = |late: i32| {
        let mut world = flat(1);
        chain(&mut world, late, 2);
        let before = world.mechs[0].energy;
        let burst = bursts(&world);
        let burns = world.mechs[0].burn_ticks > 0;
        let speed = go(&mut world, Input::default(), 30).last().unwrap().1;
        (burst, burns, speed, before.to_num::<f64>())
    };
    let (in_time, late, early) = (launch(2), launch(20), launch(-12));
    assert!(in_time.0 && in_time.1 && !late.0 && late.1 && !early.0 && early.1, "{in_time:?} {late:?} {early:?}");
    assert!(in_time.2 > 1.1 * late.2 && late.2 > early.2, "{in_time:?} {late:?} {early:?}");
    // The late one also paid for a third of a second more of dashing.
    assert!(in_time.3 > late.3 + 18.0);
}

#[test]
fn a_launch_from_a_stand_can_be_a_burst_too() {
    let launch = |held: u32| {
        let mut world = flat(1);
        go(&mut world, Input { buttons: CHARGE, ..Input::default() }, held);
        go(&mut world, Input::default(), 2);
        bursts(&world)
    };
    assert!(launch(54) && launch(58) && launch(51));
    assert!(!launch(46) && !launch(70));
}

#[test]
fn a_dash_breaks_out_of_a_burn_and_goes_on_from_there() {
    let mut world = flat(1);
    chain(&mut world, 0, 30);
    let path = go(&mut world, steer(-127, 0, true), 60);
    assert!(world.mechs[0].burn_ticks == 0 && world.mechs[0].dash_ticks > 0);
    assert!(path.last().unwrap().0 < 1.0 - top(&world), "{:?}", path.last());
}

const CUT: Buttons = Buttons::AFTERBURNER;

/// In the air at the end of a launch straight ahead, with the engines cut.
fn glide() -> World {
    let mut world = flat(1);
    go(&mut world, Input { buttons: Buttons::JUMP, ..Input::default() }, 90);
    go(&mut world, Input { buttons: CHARGE, ..Input::default() }, 56);
    go(&mut world, Input::default(), 40);
    go(&mut world, Input { buttons: CUT, ..Input::default() }, 1);
    assert!(world.mechs[0].gliding && world.mechs[0].burn_ticks == 0 && world.mechs[0].boosting);
    world
}

#[test]
fn with_its_engines_cut_it_keeps_its_way_and_faces_any_other() {
    let mut world = glide();
    let before = world.mechs[0].velocity;
    let energy = world.mechs[0].energy;
    let path = go(&mut world, Input { yaw: 0x8000, ..Input::default() }, 60);
    let mech = &world.mechs[0];
    assert_eq!(mech.body_yaw, 0x8000, "it has turned right round");
    assert!(path[59].1 > before.flat().length().to_num::<f64>() - 40.0 && path[59].0.abs() < 1.0, "{:?}", path[59]);
    assert!(mech.gliding && mech.energy > energy + fp_int(20), "the engines rest: {} from {energy}", mech.energy);
    assert!(mech.position.y > 20, "it hardly falls: {}", mech.position.y);
}

#[test]
fn a_dash_out_of_a_glide_swings_all_of_its_speed_round() {
    let mut world = glide();
    let speed = world.mechs[0].velocity.length().to_num::<f64>();
    go(&mut world, steer(127, 0, false), 30);
    let path = go(&mut world, steer(127, 0, true), 14);
    assert!(path[13].0 > speed - 30.0 && path[13].0 > 280.0, "{:?} from {speed}", path[13]);
    assert!(!world.mechs[0].gliding);
}

#[test]
fn a_glide_ends_by_itself_or_with_a_jump_and_never_starts_from_a_cruise() {
    let mut world = flat(1);
    go(&mut world, steer(0, 127, false), 120);
    go(&mut world, Input { buttons: CUT, ..steer(0, 127, false) }, 2);
    assert!(!world.mechs[0].gliding && world.mechs[0].charging, "there it winds up a launch");

    let mut world = glide();
    go(&mut world, Input { buttons: CUT, ..Input::default() }, 6);
    go(&mut world, steer(0, 127, false), 30);
    assert!(world.mechs[0].gliding && !world.mechs[0].charging, "a tap only cuts the engines");
    go(&mut world, Input { buttons: Buttons::JUMP, ..Input::default() }, 1);
    assert!(!world.mechs[0].gliding);

    let mut world = glide();
    go(&mut world, steer(0, 127, false), 60 * 14);
    assert!(!world.mechs[0].gliding && world.mechs[0].boosting);
    let boost = world.tuning.boost_speed.to_num::<f64>();
    assert!((world.mechs[0].velocity.length().to_num::<f64>() - boost).abs() < 1.0);
}

#[test]
fn a_launch_can_be_wound_up_in_a_glide_and_goes_where_it_looks() {
    let mut world = glide();
    let back = Input { yaw: 0x8000, ..Input::default() };
    // The button is still down from cutting the engines.
    let slowest = go(&mut world, Input { buttons: CHARGE, ..back }, 64).last().unwrap().1;
    assert!(slowest > 260.0, "it braced itself: {slowest}");
    let path = go(&mut world, back, 30);
    assert!(path[29].1 < -330.0 && bursts(&world), "{:?}", path[29]);
}

#[test]
fn hot_engines_push_harder() {
    let fastest = |heat: &str| {
        let mut world = flat(1);
        world.mechs[0].heat = heat.parse().unwrap();
        let path = go(&mut world, steer(127, 0, true), 60);
        assert_eq!(world.mechs[0].runs_hot(&world.tuning), heat != "0");
        path[59].0
    };
    let (cold, hot) = (fastest("0"), fastest("0.6"));
    assert!((hot / cold - 1.15).abs() < 0.01, "{cold} and {hot}");
}

#[test]
fn a_dash_and_two_launches_in_a_row_run_hot_and_burning_on_puts_the_engines_out() {
    let mut world = flat(1);
    let look = Input { pitch: 0x0800, ..Input::default() };
    go(&mut world, Input { buttons: Buttons::QUICK_BOOST, ..steer(0, 127, true) }, 40);
    let mut hot = None;
    for launch in 0..4 {
        world.mechs[0].energy = world.tuning.energy_max;
        go(&mut world, Input { buttons: CHARGE, ..look }, 56);
        for _ in 0..85 {
            go(&mut world, look, 1);
            let mech = &world.mechs[0];
            if mech.runs_hot(&world.tuning) {
                hot = hot.or(Some(launch));
            }
            if mech.overheated {
                assert!(hot.is_some_and(|hot| launch > hot), "hot in {hot:?}, out in {launch}");
                // In the middle of the launch: dead engines, and all of its speed.
                assert!(mech.gliding && mech.burn_ticks == 0 && mech.velocity.length() > 300);
                return;
            }
        }
    }
    panic!("it never got too hot: {}", world.mechs[0].heat);
}

#[test]
fn overheated_engines_neither_dash_nor_launch_until_they_have_cooled() {
    let mut world = flat(1);
    world.mechs[0].heat = "0.99".parse().unwrap();
    // The burst still goes off, and that was the last of it.
    go(&mut world, steer(0, 127, true), 18);
    assert!(world.mechs[0].overheated && !world.mechs[0].dashing());
    let all = Buttons::QUICK_BOOST.with(Buttons::AFTERBURNER);
    let path = go(&mut world, Input { buttons: all, ..steer(0, 127, false) }, 120);
    assert!(world.mechs[0].overheated && !world.mechs[0].charging);
    assert!(path.windows(2).all(|pair| pair[1].1 <= pair[0].1), "nothing pushes it: {path:?}");
    go(&mut world, Input::default(), 40);
    assert!(!world.mechs[0].overheated && world.mechs[0].heat < Fp::lit("0.5"));
    go(&mut world, steer(0, 127, true), 5);
    assert!(world.mechs[0].dashing());
}

#[test]
fn cutting_the_engines_cools_them_down_in_no_time() {
    let mut world = glide();
    world.mechs[0].heat = "0.9".parse().unwrap();
    go(&mut world, Input::default(), 90);
    assert!(world.mechs[0].gliding && world.mechs[0].heat < Fp::lit("0.4"), "{}", world.mechs[0].heat);
    let mut world = flat(1);
    world.mechs[0].heat = "0.9".parse().unwrap();
    go(&mut world, steer(0, 127, false), 90);
    assert!(world.mechs[0].heat > Fp::lit("0.7"), "a cruise takes longer: {}", world.mechs[0].heat);
}
