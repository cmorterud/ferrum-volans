//! Twin beams: each gun by itself, the stream they join into, and how long both are empty after that.
#![allow(clippy::float_arithmetic)]

use mech_sim::parts::BARE;
use mech_sim::{Arena, Bot, Buttons, EventKind, Fp, Input, JOINED, Loadout, Slot, Tuning, Vec3Fp, World, fp_int};

const RIGHT: Buttons = Buttons::RIGHT_HAND;
const LEFT: Buttons = Buttons::LEFT_HAND;
const BOTH: Buttons = Buttons(RIGHT.0 | LEFT.0);

fn crosscurrent() -> Loadout {
    let mut made = Loadout::default();
    let own = [
        (Slot::Head, "crosscurrent_head"),
        (Slot::Torso, "crosscurrent_torso"),
        (Slot::Arms, "crosscurrent_arms"),
        (Slot::Legs, "crosscurrent_legs"),
        (Slot::Engines, "crosscurrent_engines"),
        (Slot::RightHand, "crosscurrent_gun"),
        (Slot::Shoulders, BARE),
    ];
    for (slot, id) in own {
        made.set(slot, id).unwrap();
    }
    made
}

/// It looks along -z at another, who doesn't stagger so soon.
fn range(far: i32) -> World {
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), vec![], spawns);
    let mut world = World::with_loadouts(arena, Tuning::default(), &[crosscurrent(), Loadout::default()]);
    world.tuning.stagger_limit = fp_int(2_000);
    world
}

fn hold(buttons: Buttons) -> Input {
    Input { buttons, ..Input::default() }
}

fn still() -> Input {
    Input { yaw: 0x8000, ..Input::default() }
}

fn seconds(of: Fp) -> u32 {
    (of.to_num::<f64>() * 60.0).round() as u32
}

/// What burnt in one tick: which gun, which strand of it.
type Burnt = Vec<(u8, u8)>;

/// Presses `buttons` for the first tick after a lock, and then goes on for `ticks`. What burnt in each.
fn pull(world: &mut World, buttons: Buttons, ticks: u32) -> Vec<Burnt> {
    for _ in 0..120 {
        world.step(&[Input::default(), still()]);
    }
    (0..ticks)
        .map(|tick| {
            world.step(&[hold(if tick == 0 { buttons } else { Buttons(0) }), still()]);
            world.beams.iter().map(|beam| (beam.mount, beam.strand)).collect()
        })
        .collect()
}

fn lost(world: &World) -> f64 {
    (world.tuning_of(1).armor_max - world.mechs[1].armor).to_num()
}

#[test]
fn each_trigger_fires_the_gun_on_its_side() {
    for (buttons, slot) in [(RIGHT, Slot::RightHand), (LEFT, Slot::LeftHand)] {
        let mut world = range(200);
        let burnt = pull(&mut world, buttons, 90);
        let own = world.tuning;
        let begins = burnt.iter().position(|beams| !beams.is_empty()).expect("it burns") as u32;
        assert!(begins.abs_diff(seconds(own.twin_windup)) <= 2, "{begins}");
        assert_eq!(burnt.iter().filter(|beams| !beams.is_empty()).count() as u32, seconds(own.twin_burn));
        assert!(burnt.iter().flatten().all(|beam| *beam == (slot.mount() as u8, 0)), "{buttons:?}");
        assert!(lost(&world) >= 4.0 * own.twin_damage.to_num::<f64>(), "{}", lost(&world));
        assert!(world.mechs[0].beam.is_none() && !world.mechs[0].is_emptied());
    }
}

#[test]
fn fired_in_turn_they_do_not_wait_for_each_other() {
    let mut world = range(200);
    for _ in 0..120 {
        world.step(&[Input::default(), still()]);
    }
    let mut fired = [0, 0];
    for tick in 0..600 {
        // First one and then the other, every half a second.
        let buttons = if tick / 30 % 2 == 0 { RIGHT } else { LEFT };
        world.step(&[hold(buttons), still()]);
        for event in &world.events {
            if let EventKind::TwinFired { mount } = event.kind {
                fired[usize::from(mount) / 2] += 1;
            }
            assert_ne!(event.kind, EventKind::BeamFired, "nothing joins");
        }
    }
    assert!(fired[0] >= 5 && fired[1] >= 5, "{fired:?}");
}

#[test]
fn together_they_join_and_then_both_are_empty() {
    let mut world = range(200);
    let mut single = range(200);
    pull(&mut single, RIGHT, 120);
    let burnt = pull(&mut world, BOTH, 125);
    let own = world.tuning;
    assert_eq!(burnt.iter().filter(|beams| !beams.is_empty()).count() as u32, seconds(own.twin_join_burn));
    assert!(burnt.iter().flatten().all(|beam| *beam == (Slot::RightHand.mount() as u8, JOINED)));
    assert!(lost(&world) > 2.5 * lost(&single), "{} against {}", lost(&world), lost(&single));
    assert!(world.mechs[0].is_emptied());
    let mut empty = 0;
    while world.mechs[0].is_emptied() {
        world.step(&[hold(BOTH), still()]);
        let nothing = world.beams.is_empty();
        assert!(nothing && empty < 400);
        empty += 1;
    }
    assert!(empty > 60, "{empty}");
}

#[test]
fn the_second_trigger_may_come_a_little_later() {
    for late in 1..12 {
        let mut world = range(200);
        for _ in 0..120 {
            world.step(&[Input::default(), still()]);
        }
        let mut joined = false;
        for tick in 0..30 {
            world.step(&[hold(if tick < late { RIGHT } else { BOTH }), still()]);
            joined |= world.mechs[0].joins();
        }
        assert!(joined, "{late} ticks later");
    }
}

#[test]
fn the_tanks_run_out_and_fill_again() {
    let mut world = range(200);
    let cells = |world: &World| world.mechs[0].cells(&world.rig(0)).unwrap().map(|cell| cell.to_num::<f64>());
    assert_eq!(cells(&world), [1.0, 1.0]);
    pull(&mut world, RIGHT, 60);
    let [right, left] = cells(&world);
    assert!(right < 0.5 && left == 1.0, "{right} {left}");
    for _ in 0..200 {
        world.step(&[Input::default(), still()]);
    }
    assert_eq!(cells(&world), [1.0, 1.0]);
    pull(&mut world, BOTH, 120);
    assert!(cells(&world).iter().all(|cell| *cell < 0.2), "{:?}", cells(&world));
}

#[test]
fn with_one_arm_left_the_other_gun_fires_alone() {
    for (gone, left) in [(Slot::RightHand, Slot::LeftHand), (Slot::LeftHand, Slot::RightHand)] {
        // The first is on nobody's side here, so it can lose one too.
        let mut world = range(150);
        world.take_arm(0, gone, Vec3Fp::ZERO);
        assert!(world.mechs[0].has_lost(gone) && !world.mechs[0].has_lost(left));
        let burnt = pull(&mut world, BOTH, 240).concat();
        assert!(!burnt.is_empty() && burnt.iter().all(|&(mount, strand)| usize::from(mount) == left.mount() && strand == 0));
        assert!(!world.mechs[0].is_emptied());
        let cells = world.mechs[0].cells(&world.rig(0)).unwrap();
        assert_eq!(cells[usize::from(gone == Slot::LeftHand)], Fp::ZERO, "nothing is in the one that is gone");
    }
}

#[test]
fn losing_one_while_they_burn_as_one_puts_an_end_to_it() {
    let mut world = range(150);
    let gathers = seconds(world.tuning.twin_join_charge);
    let burnt = pull(&mut world, BOTH, gathers + 20);
    assert!(burnt.concat().contains(&(Slot::RightHand.mount() as u8, JOINED)));
    world.take_arm(0, Slot::RightHand, Vec3Fp::ZERO);
    let after = (0..300).flat_map(|_| {
        world.step(&[hold(LEFT), still()]);
        world.beams.iter().map(|beam| (beam.mount, beam.strand)).collect::<Vec<_>>()
    });
    let after: Vec<_> = after.collect();
    assert!(!after.is_empty() && after.iter().all(|burnt| *burnt == (Slot::LeftHand.mount() as u8, 0)), "{after:?}");
}

#[test]
fn a_launch_takes_the_joined_stream_away() {
    let mut world = range(200);
    pull(&mut world, BOTH, 60);
    assert!(world.mechs[0].burns());
    for _ in 0..3 {
        world.step(&[hold(Buttons::AFTERBURNER), still()]);
    }
    assert!(world.mechs[0].beam.is_none() && world.beams.is_empty() && world.mechs[0].is_emptied());
}

#[test]
fn a_dash_gets_out_of_both() {
    for buttons in [RIGHT, BOTH] {
        let (mut stands, mut runs) = (range(180), range(180));
        pull(&mut stands, buttons, 125);
        for _ in 0..120 {
            runs.step(&[Input::default(), still()]);
        }
        let own = runs.tuning;
        let glows = if buttons == BOTH { own.twin_join_charge } else { own.twin_windup - own.twin_flash / 2 };
        for tick in 0..125 {
            let dash = tick >= seconds(glows) && tick < seconds(glows) + 50;
            let other = Input { move_right: 127, buttons: Buttons(if dash { Buttons::QUICK_BOOST.0 } else { 0 }), ..still() };
            runs.step(&[hold(if tick == 0 { buttons } else { Buttons(0) }), if dash { other } else { still() }]);
        }
        assert!(lost(&runs) < 0.45 * lost(&stands), "{buttons:?}: {} of {}", lost(&runs), lost(&stands));
    }
}

#[test]
fn bots_fire_them_apart_and_together() {
    let (mut apart, mut joined) = (0, 0);
    // Which it does is up to chance, so not just one fight.
    for seed in 1..=4 {
        let mut world = World::with_loadouts(Arena::colony(), Tuning::default(), &[crosscurrent(), Loadout::default()]);
        let mut bots = [Bot::new(seed, 0), Bot::new(90 + seed, 0x8000)];
        for _ in 0..60 * 120 {
            let inputs = [0, 1].map(|index| bots[index].think(&world, index));
            world.step(&inputs);
            apart += world.events.iter().filter(|event| matches!(event.kind, EventKind::TwinFired { .. })).count();
            joined += world.events.iter().filter(|event| event.mech == 0 && event.kind == EventKind::BeamFired).count();
        }
    }
    assert!(apart > 48 && joined > 6, "{apart} apart and {joined} joined");
}
