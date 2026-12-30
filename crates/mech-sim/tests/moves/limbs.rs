//! Mechs that lose an arm: when, which one, what goes with it, and that they fight on.
#![allow(clippy::float_arithmetic)]

use crate::common::forms;
use mech_sim::{
    Ace, Arena, Bot, Buttons, EventKind, Fp, Input, Level, Loadout, Lost, MissionKind, Place, Slot, Tuning, Vec3Fp, World, fp_int,
};

fn on() -> Tuning {
    Tuning { limb_on: Fp::ONE, ..Tuning::default() }
}

/// The first looks down -z at the second, which looks back.
fn facing(far: i32, tuning: Tuning, theirs: Loadout) -> World {
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), Vec::new(), spawns);
    World::with_loadouts(arena, tuning, &[Loadout::default(), theirs])
}

fn still(yaw: u16) -> Input {
    Input { yaw, ..Input::default() }
}

fn with(buttons: Buttons, yaw: u16) -> Input {
    Input { buttons, ..still(yaw) }
}

fn made(parts: &[(Slot, &str)]) -> Loadout {
    let mut loadout = Loadout::default();
    parts.iter().for_each(|(slot, item)| loadout.set(*slot, item).unwrap());
    loadout
}

/// Which arms were lost in the last step, and by whom: whether it was the left one.
fn torn(world: &World) -> Vec<(usize, bool)> {
    let arm = |event: &mech_sim::Event| match event.kind {
        EventKind::LostArm { left, .. } => Some((event.mech, left)),
        _ => None,
    };
    world.events.iter().filter_map(arm).collect()
}

/// Shoots at the second with the laser until this much of its armor is left, in percent, and gives what it lost on the way.
fn shoot_down_to(world: &mut World, share: i32) -> Vec<(usize, bool)> {
    let mut all = Vec::new();
    let least = world.tuning_of(1).armor_max / 100 * share;
    for _ in 0..3_000 {
        world.step(&[with(Buttons::RIGHT_HAND, 0), still(0x8000)]);
        all.extend(torn(world));
        if world.mechs[1].armor <= least || !world.mechs[1].alive() {
            return all;
        }
    }
    panic!("it takes too long");
}

#[test]
fn an_arm_goes_once_there_is_little_armor_left_and_only_one() {
    let mut world = facing(150, on(), Loadout::default());
    assert_eq!(shoot_down_to(&mut world, 60), []);
    assert_eq!(shoot_down_to(&mut world, 40).len(), 1);
    assert!(world.mechs[1].stagger_ticks > 0);
    assert_eq!(shoot_down_to(&mut world, 5), []);
    let Lost { right, left } = world.mechs[1].lost;
    assert!(right != left);
}

#[test]
fn nobody_loses_anything_with_the_switch_off_and_the_player_never_does() {
    let mut off = facing(150, Tuning::default(), Loadout::default());
    assert_eq!(shoot_down_to(&mut off, 5), []);
    let mut world = facing(150, on(), Loadout::default());
    world.mechs[0].armor = world.tuning_of(0).armor_max / 3;
    for _ in 0..600 {
        world.step(&[still(0), with(Buttons::RIGHT_HAND, 0x8000)]);
        assert_eq!(torn(&world), []);
    }
}

#[test]
fn in_a_battle_only_the_other_side_loses_any() {
    let full = [Loadout::default(); 3];
    let mut world = World::for_battle(Place::Colony.arena(), on(), [&full, &full], 0);
    let mut bots: Vec<_> = (0..6).map(|seed| Bot::new(seed + 1, 0x8000)).collect();
    let mut all = Vec::new();
    for _ in 0..60 * 90 {
        let inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
        world.step(&inputs);
        all.extend(torn(&world).iter().map(|(who, _)| *who));
    }
    assert!(all.len() > 1 && all.iter().all(|who| *who >= 3), "{all:?}");
}

#[test]
fn it_is_the_arm_that_was_hit_the_most() {
    for left in [false, true] {
        let mut world = facing(150, on(), Loadout::default());
        let arm = if left { mech_sim::Part::LeftArm } else { mech_sim::Part::RightArm };
        world.mechs[1].part_damage[arm as usize] = fp_int(900);
        assert_eq!(shoot_down_to(&mut world, 40), [(1, left)]);
    }
}

/// How often each mount of the second fires in twenty seconds with every trigger down.
fn volleys(world: &mut World) -> [usize; 3] {
    let all = Buttons::RIGHT_HAND.with(Buttons::SHOULDERS).with(Buttons::LEFT_HAND);
    let mut fired = [0; 3];
    for _ in 0..1_200 {
        world.mechs[0].armor = world.tuning_of(0).armor_max;
        world.step(&[still(0), with(all, 0x8000)]);
        for event in world.events.iter().filter(|event| event.mech == 1) {
            match event.kind {
                EventKind::Launched { mount, .. } => fired[usize::from(mount)] += 1,
                // Those are in the right hand, or in both.
                EventKind::BeamFired => fired[0] += 1,
                _ => {}
            }
        }
    }
    fired
}

#[test]
fn the_gun_goes_with_the_arm_and_the_mech_is_lighter() {
    let [right, shoulders, left] = volleys(&mut facing(150, on(), Loadout::default()));
    assert!(right > 5 && shoulders > 5 && left > 5);
    for (hand, gone) in [(Slot::RightHand, 0), (Slot::LeftHand, 2)] {
        let mut world = facing(150, on(), Loadout::default());
        let whole = world.rig(1).weight;
        world.take_arm(1, hand, Vec3Fp::ints(0, 0, -1));
        assert!(world.mechs[1].has_lost(hand) && world.rig(1).weight < whole);
        world.take_arm(1, hand, Vec3Fp::ZERO);
        assert_eq!(torn(&world), [(1, gone == 2)], "it is gone already");
        let fired = volleys(&mut world);
        for mount in 0..3 {
            assert_eq!(fired[mount] == 0, mount == gone, "{hand:?} {fired:?}");
        }
    }
}

#[test]
fn a_weapon_for_both_hands_stays_and_takes_longer() {
    let two = made(&[(Slot::RightHand, "solstice")]);
    let burns = |lost: bool| {
        let mut world = facing(150, on(), two);
        if lost {
            world.take_arm(1, Slot::RightHand, Vec3Fp::ZERO);
            assert_eq!(world.mechs[1].lost, Lost { right: false, left: true });
        }
        let mut burns = 0;
        for tick in 0..6_000 {
            world.mechs[0].armor = world.tuning_of(0).armor_max;
            // Let go now and then, as it wants to be.
            let mine = if tick % 200 < 190 { with(Buttons::RIGHT_HAND, 0x8000) } else { still(0x8000) };
            world.step(&[still(0), mine]);
            burns += world.events.iter().filter(|event| event.mech == 1 && event.kind == EventKind::BeamFired).count();
        }
        burns
    };
    let (whole, one) = (burns(false), burns(true));
    assert!(one > 3 && one < whole, "{one} of {whole}");
}

#[test]
fn a_blade_keeps_the_arm_that_it_is_in_and_needs_it() {
    let mut world = facing(150, on(), Loadout::default());
    for tick in 0..60 {
        world.step(&[still(0), if tick == 0 { with(Buttons::BLADE, 0x8000) } else { still(0x8000) }]);
    }
    assert!(world.mechs[1].blade.lit());
    world.take_arm(1, Slot::RightHand, Vec3Fp::ZERO);
    assert_eq!(world.mechs[1].lost, Lost { right: false, left: true });
    let mut world = facing(150, on(), Loadout::default());
    world.take_arm(1, Slot::RightHand, Vec3Fp::ZERO);
    for tick in 0..120 {
        world.step(&[still(0), if tick % 9 == 0 { with(Buttons::BLADE, 0x8000) } else { still(0x8000) }]);
        assert!(!world.mechs[1].blade.open());
    }
}

#[test]
fn a_duel_of_nothing_but_blades_says_itself_when() {
    let mut world = World::for_mission(MissionKind::Flashover, on(), Loadout::default(), Loadout::default());
    let mut bots = [Bot::new(4, 0), Bot::new(5, 0x8000)];
    for _ in 0..3_600 {
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
        assert_eq!(torn(&world), []);
    }
    let mut world = World::for_mission(MissionKind::Flashover, Tuning::default(), Loadout::default(), Loadout::default());
    world.take_arm(1, Slot::RightHand, Vec3Fp::ZERO);
    assert_eq!(torn(&world), [(1, true)]);
}

#[test]
fn an_ace_can_lose_one_on_the_way_out() {
    let mut world = facing(150, Tuning::default(), Loadout::default());
    world.cast(1, Ace::Odile, &[Loadout::default()], 0);
    shoot_down_to(&mut world, 0);
    assert!(!world.mechs[1].alive() && world.is_leaving(1));
    world.take_arm(1, Slot::LeftHand, Vec3Fp::ZERO);
    assert_eq!(torn(&world), [(1, true)]);
    while world.is_leaving(1) {
        assert!(world.mechs[1].lost.left && world.mechs[1].stagger_ticks == 0);
        world.step(&[still(0), still(0x8000)]);
    }
    world.take_arm(1, Slot::RightHand, Vec3Fp::ZERO);
    assert!(!world.mechs[1].lost.right);
}

#[test]
fn whoever_comes_back_has_both_arms_again() {
    let mut world = facing(150, on(), Loadout::default());
    shoot_down_to(&mut world, 0);
    assert!(!world.mechs[1].alive() && world.mechs[1].lost.any());
    (0..600).for_each(|_| world.step(&[still(0), still(0x8000)]));
    assert!(world.mechs[1].alive() && !world.mechs[1].lost.any());
}

#[test]
fn every_ace_fights_on_with_either_arm_gone() {
    for ace in Ace::ALL {
        for (number, form) in forms(ace).into_iter().enumerate() {
            for hand in [Slot::RightHand, Slot::LeftHand] {
                // One duel can go by without a hit, so there are three of them.
                let fights = |seed: u32| {
                    let mut world = facing(250, on(), form);
                    world.cast(1, ace, &[form], 0);
                    world.take_arm(1, hand, Vec3Fp::ZERO);
                    let mut bots = [Bot::new(3 + seed, 0), Bot::new(8 + seed * 3, 0x8000)];
                    let mut hurt = Fp::ZERO;
                    for _ in 0..60 * 90 {
                        // Neither of them is ever beaten.
                        world.mechs[0].armor = world.tuning_of(0).armor_max;
                        world.mechs[1].armor = world.tuning_of(1).armor_max / 2;
                        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
                        world.step(&inputs);
                        hurt = (hurt + world.tuning_of(0).armor_max - world.mechs[0].armor).min(fp_int(9_000));
                    }
                    assert!(world.mechs[1].lost.any());
                    hurt > 200
                };
                // Hush does the least, who gets no more than that done with both here, where there is nothing to hide behind.
                assert!((0..3).any(fights), "{} {}, {hand:?}", ace.id(), number + 1);
            }
        }
    }
}

#[test]
fn a_copy_stepped_again_matches() {
    let mut world = World::with_loadouts(Arena::colony(), on(), &[Loadout::default(); 2]);
    let mut bots = [Bot::new(1, 0), Bot::new(78, 0x8000)];
    let (mut sums, mut copies, mut arms) = (Vec::new(), Vec::new(), 0);
    for tick in 0..60 * 240 {
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
        sums.push(world.checksum());
        if !torn(&world).is_empty() {
            arms += 1;
            copies.push((tick + 1, world.clone(), bots.clone()));
        }
    }
    assert!(arms > 1, "{arms}");
    for (tick, mut copy, mut bots) in copies {
        for later in sums.iter().skip(tick).take(200) {
            let inputs = [0, 1].map(|index| bots[index].think(&copy, index));
            copy.step(&inputs);
            assert_eq!(copy.checksum(), *later);
        }
    }
    let mut lost = facing(150, Tuning::default(), Loadout::default());
    let whole = lost.checksum();
    lost.mechs[1].lost.left = true;
    assert_ne!(lost.checksum(), whole);
}

/// `cargo test --release -p mech-sim --test moves limbs::table -- --ignored --nocapture`, with FIGHTS=96 and SET=name=value.
#[test]
#[ignore = "prints what coming apart does to a duel on each level, to tune by"]
fn table() {
    let fights: u32 = std::env::var("FIGHTS").map_or(48, |count| count.parse().unwrap());
    println!("a minute, for the player's stand-in: how often the other one was destroyed, and how often it was itself");
    for level in Level::ALL {
        for apart in [false, true] {
            let run = move |seed: u32| {
                let mut tuning =
                    Tuning { nerve_on: Fp::ONE, grab_on: Fp::ONE, limb_on: if apart { Fp::ONE } else { Fp::ZERO }, ..on() };
                for pair in std::env::var("SET").unwrap_or_default().split(',').filter(|pair| !pair.is_empty()) {
                    let (name, value) = pair.split_once('=').unwrap();
                    Tuning::param(name).unwrap().set(&mut tuning, value.parse().unwrap());
                }
                let mut world = World::with_loadouts(Arena::colony(), tuning, &[Loadout::default(); 2]);
                world.set_level(1, level);
                let mut bots = [Bot::new(seed, 0), Bot::new(seed + 77, 0x8000).with_blade(30)];
                // Arms, and seconds from one to the end of its mech.
                let (mut arms, mut left, mut since) = ([0.0_f64; 2], 0.0_f64, None);
                for tick in 0..7_200_u32 {
                    let mut inputs = [0, 1].map(|index| bots[index].think(&world, index));
                    inputs[0].buttons = inputs[0].buttons.without(Buttons::LEFT_HAND);
                    world.step(&inputs);
                    for (_, is_left) in torn(&world) {
                        arms[usize::from(is_left)] += 1.0;
                        since = Some(tick);
                    }
                    if !world.mechs[1].alive()
                        && let Some(from) = since.take()
                    {
                        left += f64::from(tick - from) / 60.0;
                    }
                }
                [f64::from(world.mechs[0].kills), f64::from(world.mechs[1].kills), arms[0], arms[1], left]
            };
            let mut found = [0.0_f64; 5];
            let seeds: Vec<u32> = (0..fights).map(|seed| seed * 13 + 1).collect();
            for some in seeds.chunks(4) {
                let all: Vec<_> = std::thread::scope(|scope| {
                    let running: Vec<_> = some.iter().map(|seed| scope.spawn(move || run(*seed))).collect();
                    running.into_iter().map(|one| one.join().unwrap()).collect()
                });
                all.iter().for_each(|one| one.iter().zip(&mut found).for_each(|(one, sum)| *sum += one));
            }
            let minutes = f64::from(fights) * 2.0;
            let [won, lost, right, left, after] = found;
            println!(
                "{:>6} {apart:>5} won {:.2} lost {:.2}, right arms {:.2}, left {:.2}, {:.1} s on one",
                level.name(),
                won / minutes,
                lost / minutes,
                right / minutes,
                left / minutes,
                after / (right + left).max(1.0),
            );
        }
    }
}

/// Some that take both hands are a gun in the right one and a shield in the left one, and each goes with its arm.
#[test]
fn a_pair_of_a_gun_and_a_shield_comes_apart() {
    let pair = made(&[(Slot::RightHand, "seawall_gun")]);
    for hand in [Slot::RightHand, Slot::LeftHand] {
        let mut world = facing(150, on(), pair);
        world.take_arm(1, hand, Vec3Fp::ZERO);
        let gun = hand == Slot::LeftHand;
        assert_eq!(world.mechs[1].lost, Lost { right: !gun, left: gun });
        let raised = (0..60).any(|_| {
            world.step(&[still(0), with(Buttons::LEFT_HAND, 0x8000)]);
            world.mechs[1].guarding().is_some()
        });
        assert_eq!(raised, !gun);
        (0..60).for_each(|_| world.step(&[still(0), still(0x8000)]));
        assert_eq!(volleys(&mut world)[0] > 0, gun && !raised);
    }
}
