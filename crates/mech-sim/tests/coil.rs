//! The coil: how it is wound, let go, runs out and gets lost.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Bot, Buttons, EventKind, Input, Loadout, Slot, Tuning, Vec3Fp, Weapon, World, fp_int};

const FIRE: Buttons = Buttons::RIGHT_HAND;

fn gunner() -> Loadout {
    let mut made = Loadout::default();
    made.set(Slot::RightHand, "volute").unwrap();
    made
}

/// The one with the coil looks along -z at the other, who doesn't stagger so soon.
fn range(far: i32) -> World {
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    let mut world = World::with_loadouts(
        Arena::new(fp_int(3_000), fp_int(1_000), vec![], spawns),
        Tuning::default(),
        &[gunner(), Loadout::default()],
    );
    world.tuning.stagger_limit = fp_int(2_000);
    world
}

fn hold(buttons: Buttons) -> Input {
    Input { buttons, ..Input::default() }
}

fn still() -> Input {
    Input { yaw: 0x8000, ..Input::default() }
}

/// Holds the trigger for so many ticks and lets go. For how many ticks it burnt after that, and how long
/// it cools once it has gone out.
fn shot(world: &mut World, held: u32) -> (u32, u16) {
    let mut burnt = 0;
    for _ in 0..held {
        world.step(&[hold(FIRE), still()]);
        assert!(world.beams.is_empty(), "nothing comes out while it is held");
    }
    for _ in 0..400 {
        world.step(&[Input::default(), still()]);
        burnt += world.beams.len() as u32;
        if world.mechs[0].beam.is_none() {
            break;
        }
    }
    (burnt, world.mechs[0].weapons[0].wait)
}

fn left(world: &World) -> f64 {
    (world.mechs[1].armor / world.tuning.armor_max).to_num()
}

#[test]
fn it_burns_for_as_long_as_it_was_wound() {
    let (mut full, mut half) = (range(300), range(300));
    let wind = (full.tuning.coil_wind.to_num::<f64>() * 60.0) as u32;
    let (long, cools) = shot(&mut full, wind + 200);
    let (short, cools_less) = shot(&mut half, wind / 2);
    assert_eq!(long, (full.tuning.coil_burn.to_num::<f64>() * 60.0) as u32);
    assert!((long / 2 - 3..=long / 2 + 3).contains(&short), "{short} of {long}");
    assert!(cools_less * 2 <= cools + 8 && cools > 200, "{cools_less} {cools}");
    assert!((0.2..0.5).contains(&left(&full)) && left(&half) > left(&full) + 0.2, "{} {}", left(&full), left(&half));
}

#[test]
fn it_says_how_full_it_is_and_waits_like_that() {
    let mut world = range(300);
    let mut last = 0.0;
    for tick in 0..600 {
        world.step(&[hold(FIRE), still()]);
        let full: f64 = world.charge(0).expect("it winds").to_num();
        assert!(full >= last && !world.mechs[0].burns(), "{tick}: {full} after {last}");
        last = full;
    }
    assert_eq!(last, 1.0);
}

#[test]
fn hardly_wound_nothing_comes_of_it() {
    let mut world = range(300);
    assert_eq!(shot(&mut world, 20).0, 0);
    assert!(world.mechs[0].weapons[0].wait <= 30 && left(&world) == 1.0);
}

#[test]
fn nothing_calls_it_back_but_a_stagger_or_the_afterburner() {
    let mut world = range(300);
    for tick in 0..260 {
        // A second press once it burns changes nothing.
        let input = if !(210..=240).contains(&tick) { hold(FIRE) } else { Input::default() };
        world.step(&[input, still()]);
    }
    assert_eq!(world.beams.len(), 1);
    let mut leaves = world.clone();
    leaves.step(&[hold(Buttons::AFTERBURNER), still()]);
    assert!(leaves.beams.is_empty() && leaves.mechs[0].beam.is_none() && leaves.mechs[0].weapons[0].wait > 200);

    let mut world = range(300);
    (0..100).for_each(|_| world.step(&[hold(FIRE), still()]));
    world.step(&[hold(FIRE.with(Buttons::AFTERBURNER)), still()]);
    assert!(world.mechs[0].beam.is_none(), "and what was only wound is lost");
}

#[test]
fn the_beam_is_as_wide_as_a_mech() {
    let aside = |weapon: &str| {
        let mut world = range(300);
        world.mechs[0].loadout.set(Slot::RightHand, weapon).unwrap();
        world.mechs[1].position = Vec3Fp::ints(9, 0, -300);
        // Straight ahead, because there is nobody it could lock on to.
        world.tuning.lock_range = fp_int(100);
        for tick in 0..400 {
            let holds = weapon == "solstice" || tick < 210;
            world.step(&[if holds { hold(FIRE) } else { Input::default() }, still()]);
        }
        left(&world)
    };
    assert_eq!(aside("solstice"), 1.0);
    assert!(aside("volute") < 0.6);
}

/// Bots know that they have to let go. Both of them at it, on every machine.
#[test]
fn a_fight_with_coils_reaches_the_known_checksum() {
    let mut world = World::with_loadouts(Arena::colony(), Tuning::default(), &[gunner(), gunner()]);
    let mut bots = [Bot::new(3, 0), Bot::new(4, 0x8000)];
    let (mut fired, mut hits) = (0, 0);
    for _ in 0..7_200 {
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
        fired += world.events.iter().filter(|event| event.kind == EventKind::BeamFired).count();
        let burnt = |kind| matches!(kind, EventKind::Hit { weapon: Weapon::Coil, .. });
        hits += world.events.iter().filter(|event| burnt(event.kind)).count();
    }
    assert!(fired > 6 && hits > 20, "{fired} {hits}");
    assert_eq!(format!("{:016x}", world.checksum()), "e3cf38a30279a027");
}
