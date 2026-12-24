//! Three great guns that fire one after another on one pull.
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
