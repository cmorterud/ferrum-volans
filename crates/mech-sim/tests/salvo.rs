//! Three great guns that fire one after another on one pull, and mortar shells that leave a lane between them.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, EventKind, Input, Loadout, Slot, Tuning, Vec3Fp, Weapon, World, fp_int};

fn range(weapon: &str, legs: &str) -> World {
    let mut made = Loadout::default();
    made.set(Slot::RightHand, weapon).unwrap();
    made.set(Slot::Legs, legs).unwrap();
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -300), 0x8000)];
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), vec![], spawns);
    World::with_loadouts(arena, Tuning::default(), &[made, Loadout::default()])
}

/// Pulls the trigger once. When each shell left, from how far to the right, and how hard it was thrown back.
fn salvo(world: &mut World) -> (Vec<(u32, f64)>, f64) {
    let (mut shells, mut back) = (Vec::new(), 0.0_f64);
    for tick in 0..150 {
        let buttons = if tick == 0 { Buttons::RIGHT_HAND } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }, Input { yaw: 0x8000, ..Input::default() }]);
        for event in &world.events {
            if let EventKind::Launched { weapon: Weapon::Shell, at, .. } = event.kind {
                shells.push((tick, (at.x - world.mechs[0].position.x).to_num()));
            }
        }
        back = back.max(world.mechs[0].velocity.z.to_num());
    }
    (shells, back)
}

#[test]
fn one_pull_fires_each_barrel_once() {
    let mut world = range("epitaph", "strider");
    let gap = (world.tuning.shell_gap.to_num::<f64>() * 60.0).round() as u32;
    let (shells, _) = salvo(&mut world);
    assert_eq!(shells.len(), 3);
    assert!(shells.windows(2).all(|two| two[1].0.abs_diff(two[0].0 + gap) <= 1), "{shells:?}");
    let sides: Vec<_> = shells.iter().map(|(_, right)| right.round() as i32).collect();
    assert_eq!(sides, [-2, 2, 0]);
    assert!(world.mechs[0].weapons[0].wait > 60, "it takes long to load again");
}

#[test]
fn other_shell_cannons_still_have_one_barrel() {
    assert_eq!(salvo(&mut range("bellringer", "strider")).0.len(), 1);
}

#[test]
fn it_takes_four_long_legs_to_stand_still_behind_it() {
    let back = |legs| salvo(&mut range("epitaph", legs)).1;
    let (two, four) = (back("strider"), back("outrigger"));
    assert!(four < two * 0.4, "thrown back at {two} m/s on two legs and at {four} on four");
}

/// A salvo of the two standards, with the other one so far to the right of the straight way to where they are aimed at. What
/// is marked, and what the other one lost.
fn order(aside: i32) -> (Vec<(f64, f64, u16)>, f64) {
    let mut made = Loadout::default();
    made.set(Slot::Shoulders, "ensigns").unwrap();
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -200), 0x8000)];
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), vec![], spawns);
    let mut world = World::with_loadouts(arena, Tuning::default(), &[made, Loadout::default()]);
    let away = Input { yaw: 0x8000, ..Input::default() };
    (0..60).for_each(|_| world.step(&[Input::default(), away]));
    let mut marks = Vec::new();
    for tick in 0..300 {
        let buttons = if tick < 3 { Buttons::SHOULDERS } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }, away]);
        if marks.is_empty() && !world.marked.is_empty() {
            marks = world.marked.iter().map(|mark| (mark.at.x.to_num(), mark.at.z.to_num(), mark.ticks)).collect();
            assert!(world.standards(0) > 0, "up they go");
            world.mechs[1].position.x += fp_int(aside);
        }
    }
    let lost = world.tuning_of(1).armor_max - world.mechs[1].armor;
    (marks, lost.to_num())
}

#[test]
fn an_order_leaves_a_lane_between_two_files_of_shells() {
    let (marks, lost) = order(0);
    assert_eq!(marks.len(), 12);
    for pair in marks.chunks(2) {
        let [left, right] = pair else { panic!("one alone") };
        assert!(left.0 * right.0 < 0.0 && left.0.abs() > 20.0 && right.0.abs() > 20.0, "{marks:?}");
        assert!((left.1 - right.1).abs() < 0.5 && left.2 == right.2, "{marks:?}");
    }
    assert!(marks.windows(3).all(|three| three[2].1 < three[0].1 && three[2].2 > three[0].2), "from the shooter on: {marks:?}");
    assert_eq!(lost, 0.0, "nothing falls in the lane");
    let beside = marks[8].0.abs().round() as i32;
    assert!(order(beside).1 > 0.0, "and it is no good to stand beside it");
}

#[test]
fn standards_come_down_again_after_a_while() {
    let mut made = Loadout::default();
    made.set(Slot::Shoulders, "ensigns").unwrap();
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), vec![], [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -200), 0x8000)]);
    let mut world = World::with_loadouts(arena, Tuning::default(), &[made, Loadout::default()]);
    assert_eq!(world.standards(0), 0, "and whoever asks before the first step gets an answer");
    let mut up = 0;
    for tick in 0..900 {
        let buttons = if (60..63).contains(&tick) { Buttons::SHOULDERS } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }, Input { yaw: 0x8000, ..Input::default() }]);
        up += u32::from(world.standards(0) > 0);
    }
    assert!(up > 300 && up < 600 && world.standards(0) == 0, "{up} ticks");
}
