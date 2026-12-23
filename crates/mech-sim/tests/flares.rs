//! Flares: that they go off by themselves, draw off most of a barrage, and don't make dodging pointless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, EventKind, Input, Loadout, Mech, Slot, Tuning, Vec3Fp, World, fp_int};

fn carrying(items: &[(Slot, &str)]) -> Loadout {
    let mut made = Loadout::default();
    for (slot, id) in items {
        made.set(*slot, id).unwrap();
    }
    made
}

/// How a mech that stands there, or walks, does when `salvos` barrages are fired at it from `far` away.
struct Fired {
    hits: usize,
    launched: usize,
    salvos: Vec<u32>,
    world: World,
}

fn fire_at(target: Loadout, missiles: &str, far: i32, ticks: u32) -> Fired {
    let shooter = carrying(&[(Slot::Shoulders, missiles)]);
    let mut world = World::with_loadouts(Arena::flat(4_000), Tuning::default(), &[shooter, target]);
    // Tough enough to take it all, so that each missile is counted.
    world.tuning.armor_max = fp_int(16_000);
    world.tuning.stagger_limit = fp_int(2_000);
    world.mechs[0] = Mech::with_loadout(Vec3Fp::ints(0, 0, far / 2), 0, &world.tuning, shooter);
    world.mechs[1] = Mech::with_loadout(Vec3Fp::ints(0, 0, -far / 2), 0x8000, &world.tuning, target);
    let mut fired = Fired { hits: 0, launched: 0, salvos: Vec::new(), world };
    for tick in 0..ticks {
        let buttons = if tick >= 60 { Buttons::SHOULDERS } else { Buttons::default() };
        fired.world.step(&[Input { buttons, ..Input::default() }, Input { yaw: 0x8000, ..Input::default() }]);
        for event in &fired.world.events {
            match event.kind {
                EventKind::Hit { .. } => fired.hits += 1,
                EventKind::Launched { .. } => fired.launched += 1,
                EventKind::Flares => fired.salvos.push(tick),
                _ => {}
            }
        }
    }
    fired
}

/// One barrage, and what of it lands.
fn landed(target: Loadout, missiles: &str, far: i32) -> f64 {
    // Shorter than the time to the second barrage of the quickest rack.
    let fired = fire_at(target, missiles, far, 320);
    fired.hits as f64 / fired.launched as f64
}

#[test]
fn they_go_off_when_missiles_are_fired_and_draw_most_of_them_off() {
    let flares = carrying(&[(Slot::Fitting1, "flares")]);
    for missiles in ["hailstorm", "monsoon", "hammerfall"] {
        for far in [250, 450, 700] {
            let (bare, with) = (landed(Loadout::default(), missiles, far), landed(flares, missiles, far));
            println!("{missiles} from {far} m: {:.0}% land, {:.0}% with flares", bare * 100.0, with * 100.0);
            assert!(bare > 0.9, "{missiles} {far}: {bare}");
            assert!((0.1..0.65).contains(&with), "{missiles} {far}: {with}");
        }
    }
}

#[test]
fn a_salvo_leaves_the_back_fast_and_burns_out() {
    let flares = carrying(&[(Slot::Fitting2, "flares")]);
    let mut world = fire_at(flares, "hailstorm", 600, 75).world;
    assert!(world.flares.len() >= 4);
    // It looks along +z, so its back is toward -z.
    let me = world.mechs[1].position;
    assert!(world.flares.iter().all(|flare| flare.position.z < me.z && flare.velocity.z < -100), "{:?}", world.flares);
    let mut farthest = 0.0_f64;
    for _ in 0..330 {
        world.step(&[Input::default(), Input { yaw: 0x8000, ..Input::default() }]);
        let away = world.flares.iter().map(|flare| (flare.position - me).length().to_num::<f64>());
        farthest = away.fold(farthest, f64::max);
        assert!(world.flares.iter().all(|flare| flare.position.y >= 0));
    }
    assert!(farthest > 90.0, "{farthest}");
    assert!(world.flares.is_empty());
}

#[test]
fn the_next_salvo_is_a_long_time_coming() {
    let flares = carrying(&[(Slot::Fitting1, "flares")]);
    let fired = fire_at(flares, "hailstorm", 400, 60 * 32);
    println!("{:?}", fired.salvos);
    assert_eq!(fired.salvos.len(), 3);
    assert!(fired.salvos.windows(2).all(|two| two[1] - two[0] >= 14 * 60));
    // Three salvos for about seven barrages: most of the time there is nothing for it but to dodge.
    let landed = fired.hits as f64 / fired.launched as f64;
    assert!(landed > 0.6, "{landed}");
}

#[test]
fn nothing_else_sets_them_off() {
    let flares = carrying(&[(Slot::Fitting1, "flares")]);
    let mut world = World::with_loadouts(Arena::flat(2_000), Tuning::default(), &[Loadout::default(), flares]);
    for _ in 0..600 {
        world.step(&[
            Input { buttons: Buttons::RIGHT_HAND.with(Buttons::LEFT_HAND), ..Input::default() },
            Input { yaw: 0x8000, buttons: Buttons::SHOULDERS, ..Input::default() },
        ]);
        assert!(world.flares.is_empty());
    }
}

#[test]
fn a_fitting_is_only_there_once() {
    let mut made = carrying(&[(Slot::Fitting1, "flares"), (Slot::Fitting2, "gyros")]);
    made.set(Slot::Fitting2, "flares").unwrap();
    assert_eq!([Slot::Fitting1, Slot::Fitting2].map(|slot| made.get(slot).id), ["empty", "flares"]);
    made.set(Slot::Fitting1, "empty").unwrap();
    assert_eq!(made.get(Slot::Fitting2).id, "flares");
    assert!(made.has_flares() && !Loadout::default().has_flares());
}

#[test]
fn a_range_finder_marks_where_shots_and_target_meet() {
    let finder = carrying(&[(Slot::Fitting1, "range_finder")]);
    for (mine, there) in [(finder, true), (Loadout::default(), false)] {
        let mut world = World::with_loadouts(Arena::flat(2_000), Tuning::default(), &[mine, Loadout::default()]);
        world.mechs[0].position = Vec3Fp::ints(0, 0, 150);
        world.mechs[1].position = Vec3Fp::ints(0, 0, -150);
        for _ in 0..90 {
            let aside = Input { yaw: 0x8000, move_right: 127, ..Input::default() };
            world.step(&[Input::default(), aside]);
        }
        let Some(at) = world.meeting_point(0) else {
            assert!(!there);
            continue;
        };
        let target = &world.mechs[1];
        let ahead = (at - target.middle()).dot(target.velocity.normalized());
        assert!(there && ahead > 5, "{ahead}");
    }
}
