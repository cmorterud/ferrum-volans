//! A rifle with one slug for each pull of the trigger, and a magazine that fills itself.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, EventKind, Input, Loadout, Magazine, Slot, Tuning, Vec3Fp, Weapon, World, fp_int};

/// One with such a rifle, and the standard mech so far in front of it, each looking at the other.
fn facing(far: i32) -> World {
    let mut made = Loadout::default();
    made.set(Slot::RightHand, "skipjack_gun").unwrap();
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), vec![], [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)]);
    World::with_loadouts(arena, Tuning::default(), &[made, Loadout::default()])
}

fn magazine(world: &World) -> Magazine {
    world.mechs[0].magazine(&world.rig(0)).unwrap()
}

/// How many slugs leave it over so many ticks, with the trigger down in those that `down` says.
fn fired(world: &mut World, ticks: u32, down: impl Fn(u32) -> bool) -> usize {
    let mut all = 0;
    for tick in 0..ticks {
        let mine = Input { buttons: if down(tick) { Buttons::RIGHT_HAND } else { Buttons::default() }, ..Input::default() };
        world.step(&[mine, Input { yaw: 0x8000, ..Input::default() }]);
        all += world
            .events
            .iter()
            .filter(|event| event.mech == 0 && matches!(event.kind, EventKind::Launched { weapon: Weapon::Slug, .. }))
            .count();
    }
    all
}

#[test]
fn it_fires_once_for_each_pull_however_long_that_is() {
    let mut world = facing(300);
    assert_eq!(fired(&mut world, 1, |_| true), 1, "at once");
    assert_eq!(fired(&mut world, 240, |_| true), 0, "held, it stays silent");
    fired(&mut world, 1, |_| false);
    assert_eq!(fired(&mut world, 1, |_| true), 1);
}

#[test]
fn a_pull_that_comes_a_little_too_soon_is_not_lost() {
    let gap = {
        let world = facing(300);
        (world.rig(0).weapons[Slot::RightHand.mount()].shell_gap.to_num::<f32>() * 60.0).round() as u32
    };
    // A tap in the first tick, and one more so long before the rifle is ready again.
    let second = |early: u32| fired(&mut facing(300), gap + 5, |tick| tick == 0 || tick == gap - early) - 1;
    assert_eq!((second(5), second(gap - 2)), (1, 0), "a gap of {gap} ticks");
}

#[test]
fn nobody_can_pull_it_faster_than_it_loads() {
    let mut world = facing(300);
    let most = usize::from(magazine(&world).most);
    let taps = fired(&mut world, 60, |tick| tick % 2 == 0);
    assert!((3..=5).contains(&taps) && taps < most, "{taps} in a second");
}

#[test]
fn the_magazine_is_changed_once_it_is_empty_or_left_alone() {
    let mut world = facing(300);
    let most = magazine(&world).most;
    let mut count = 0;
    while magazine(&world).changes.is_none() {
        count += fired(&mut world, 2, |tick| tick == 0);
        assert!(count <= usize::from(most));
    }
    assert_eq!((count, magazine(&world).rounds), (usize::from(most), 0));
    let mut waited = 0;
    while magazine(&world).changes.is_some() {
        let down = waited % 2 == 0 && waited < 40;
        assert_eq!(fired(&mut world, 1, |_| down), 0, "empty");
        waited += 1;
    }
    assert!((50..150).contains(&waited), "{waited} ticks");
    // Then some of them, and a pause.
    assert_eq!(fired(&mut world, 60, |tick| tick % 30 == 0), 2);
    assert_eq!(magazine(&world).rounds, most - 2);
    fired(&mut world, 160, |_| false);
    assert_eq!(magazine(&world), Magazine { rounds: most, most, changes: None });
}

#[test]
fn a_slug_hurts_whoever_it_is_locked_on() {
    let mut world = facing(300);
    fired(&mut world, 60, |_| false);
    let before = world.mechs[1].armor;
    fired(&mut world, 60, |tick| tick == 0);
    let lost = (before - world.mechs[1].armor).to_num::<f32>();
    assert!((50.0..200.0).contains(&lost), "{lost}");
}

/// Whether it hits somebody so far off who stands there, or who dashes to the side so many ticks after the shot.
fn hits(far: i32, dash: Option<u32>) -> bool {
    let mut world = facing(far);
    fired(&mut world, 60, |_| false);
    let mut hit = false;
    for tick in 0..120 {
        let mine = Input { buttons: if tick == 0 { Buttons::RIGHT_HAND } else { Buttons::default() }, ..Input::default() };
        let mut other = Input { yaw: 0x8000, ..Input::default() };
        if dash.is_some_and(|dash| tick >= dash) {
            (other.move_right, other.buttons) = (127, Buttons::QUICK_BOOST);
        }
        world.step(&[mine, other]);
        hit |=
            world.events.iter().any(|event| event.mech == 1 && matches!(event.kind, EventKind::Hit { weapon: Weapon::Slug, .. }));
    }
    hit
}

#[test]
fn from_far_off_there_is_time_to_dash_and_from_near_there_is_not() {
    assert!(hits(150, None) && hits(450, None), "whoever stands there");
    // A fifth of a second is as quick as anybody sees something and does something about it.
    assert!(!hits(600, Some(12)) && hits(300, Some(12)));
    // Whoever dashes just as it is fired isn't where it goes.
    assert!(!hits(300, Some(0)));
}

#[test]
fn its_bullets_are_the_fastest_thing_that_flies() {
    let (world, usual) = (facing(300), Tuning::default());
    let own = world.rig(0).weapons[Slot::RightHand.mount()].shell_speed;
    // The fastest bolts of a laser cannon are a fifth faster than that.
    assert!(own > usual.cannon_speed * 6 / 5, "{own}");
}
