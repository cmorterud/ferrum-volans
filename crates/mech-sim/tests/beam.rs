//! The beam cannon: how it takes up both hands, charges, burns, and can be got away from.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Arena, Bot, Buttons, EventKind, Input, Loadout, Prop, PropKind, Slot, Solid, Tuning, Vec3Fp, Weapon, World, fp_int,
};

const FIRE: Buttons = Buttons::RIGHT_HAND;

fn gunner() -> Loadout {
    let mut made = Loadout::default();
    made.set(Slot::RightHand, "solstice").unwrap();
    made
}

/// Two mechs over open ground, the one with the beam at 0, 0 looking along -z at the other.
fn range(far: i32, solids: Vec<Solid>, props: Vec<Prop>) -> World {
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    let arena = Arena::new(fp_int(3_000), fp_int(1_000), solids, spawns).with_props(props);
    World::with_loadouts(arena, Tuning::default(), &[gunner(), Loadout::default()])
}

/// Steps for as long as `inputs` has something to say, and tells everything that happened.
fn play(world: &mut World, ticks: u32, inputs: impl Fn(u32, &World) -> [Input; 2]) -> Vec<(u32, usize, EventKind)> {
    let mut seen = Vec::new();
    for tick in 0..ticks {
        let inputs = inputs(tick, world);
        world.step(&inputs);
        seen.extend(world.events.iter().map(|event| (tick, event.mech, event.kind)));
    }
    seen
}

fn hold(buttons: Buttons) -> Input {
    Input { buttons, ..Input::default() }
}

fn still() -> Input {
    Input { yaw: 0x8000, ..Input::default() }
}

fn first(seen: &[(u32, usize, EventKind)], what: impl Fn(&EventKind) -> bool) -> Option<u32> {
    seen.iter().find(|(_, _, kind)| what(kind)).map(|(tick, ..)| *tick)
}

fn share_left(world: &World) -> f64 {
    (world.mechs[1].armor / world.tuning.armor_max).to_num()
}

#[test]
fn it_takes_up_both_hands_and_gives_both_back() {
    for hand in [Slot::RightHand, Slot::LeftHand] {
        let mut made = Loadout::default();
        made.set(hand, "solstice").unwrap();
        assert!(made.two_handed());
        assert_eq!([Slot::RightHand, Slot::LeftHand].map(|slot| made.get(slot).id), ["solstice"; 2]);
        assert_eq!([Slot::RightHand, Slot::LeftHand].map(|slot| made.weapon(slot)), [Weapon::Beam, Weapon::Cannon]);
        // Counted once: 100 t, without the two it replaces.
        assert_eq!(made.weight(), 100 - 6 - 5 + made.get(hand).weight);
        made.set(Slot::LeftHand, "millstone").unwrap();
        assert!(!made.two_handed());
        assert_eq!([Slot::RightHand, Slot::LeftHand].map(|slot| made.get(slot).id), ["sunspear", "millstone"]);
    }
    let mut made = gunner();
    assert!(made.set(Slot::Shoulders, "solstice").is_err());
    made.set(Slot::RightHand, "sunspear").unwrap();
    assert_eq!(made, Loadout::default());
}

#[test]
fn it_charges_then_burns_and_takes_about_two_fifths_of_a_mech() {
    let mut world = range(300, vec![], vec![]);
    // It would stagger and be thrown about, but not get away.
    let seen = play(&mut world, 400, |_, _| [hold(FIRE), still()]);
    assert_eq!(first(&seen, |kind| *kind == EventKind::BeamCharging), Some(0));
    let fired = first(&seen, |kind| *kind == EventKind::BeamFired).expect("fires");
    let hit = first(&seen, |kind| matches!(kind, EventKind::Hit { weapon: Weapon::Beam, .. })).expect("hits");
    assert!((60..75).contains(&fired) && hit == fired + 1, "{fired} {hit}");
    let hits: Vec<_> = seen.iter().filter(|(_, _, kind)| matches!(kind, EventKind::Hit { .. })).map(|(tick, ..)| *tick).collect();
    assert_eq!((hits.len(), hits[23] - hits[0]), (24, 115), "12 a second for 2 s");
    let left = share_left(&world);
    assert!((0.55..0.65).contains(&left), "{left}");
    assert!(world.beams.is_empty() && world.mechs[0].beam.is_none() && world.mechs[0].weapons[0].wait > 0, "it cools");
}

#[test]
fn let_go_it_stops_and_a_short_burn_cools_sooner() {
    let wait_after = |held| {
        let mut world = range(300, vec![], vec![]);
        let seen = play(&mut world, held + 2, |tick, _| [if tick < held { hold(FIRE) } else { Input::default() }, still()]);
        assert!(world.mechs[0].beam.is_none() && world.beams.is_empty());
        (world.mechs[0].weapons[0].wait, first(&seen, |kind| *kind == EventKind::BeamFired))
    };
    let (soonest, never) = wait_after(30);
    let (sooner, fired) = wait_after(100);
    let (whole, _) = wait_after(200);
    assert!(never.is_none() && fired.is_some());
    assert!(soonest <= 30 && soonest < sooner && sooner < whole && whole > 300, "{soonest} {sooner} {whole}");
}

#[test]
fn it_cuts_through_what_breaks_and_stops_at_what_holds() {
    let boxed = |z: i32, high: i32| Solid { min: Vec3Fp::ints(-20, 0, z - 4), max: Vec3Fp::ints(20, high, z) };
    let low_wall = Prop { kind: PropKind::Barrier, solid: boxed(-100, 14) };
    let mut world = range(300, vec![], vec![low_wall]);
    // Down at the wall, from a camera that looks over it.
    play(&mut world, 200, |_, _| [Input { pitch: -1_100, ..hold(FIRE) }, still()]);
    assert!(world.props[0].broken);
    assert!(share_left(&world) < 0.8, "it goes on to whoever hides behind it");

    let mut world = range(300, vec![boxed(-100, 40)], vec![]);
    let mut ends = Vec::new();
    for _ in 0..200 {
        world.step(&[hold(FIRE), still()]);
        ends.extend(world.beams.iter().map(|beam| (beam.lands, beam.to.z.to_num::<f64>())));
    }
    assert_eq!(share_left(&world), 1.0);
    assert!(ends.len() > 100 && ends.iter().all(|(lands, z)| *lands && (-101.0..-99.0).contains(z)), "{:?}", ends.first());
}

/// How much is left of a mech that does this under a locked beam that burns the whole way.
fn under_fire(far: i32, target: impl Fn(u32) -> Input) -> f64 {
    let mut world = range(far, vec![], vec![]);
    world.tuning.stagger_limit = fp_int(2_000);
    play(&mut world, 260, |tick, world| {
        let gap = world.mechs[1].position - world.mechs[0].position;
        [Input { yaw: mech_sim::math::yaw_of(gap.flat()), ..hold(FIRE) }, target(tick)]
    });
    share_left(&world)
}

#[test]
fn it_is_slow_to_follow_so_moving_across_it_gets_away() {
    let across = |tick: u32, every: u32| {
        let quick = if tick > 60 && tick % every < 3 { Buttons::QUICK_BOOST } else { Buttons::default() };
        Input { move_right: 127, buttons: quick, ..still() }
    };
    let stands = under_fire(200, |_| still());
    let strafes = under_fire(200, |tick| across(tick, 1_000));
    let dodges = under_fire(200, |tick| across(tick, 45));
    assert!(stands < 0.65 && strafes > stands + 0.1 && dodges > 0.85, "{stands} {strafes} {dodges}");
}

#[test]
fn whoever_fires_it_is_slowed_and_a_stagger_or_the_afterburner_ends_it() {
    let speed = |buttons| {
        let mut world = range(1_000, vec![], vec![]);
        play(&mut world, 110, |_, _| [Input { move_right: 127, ..hold(buttons) }, still()]);
        world.mechs[0].velocity.flat().length().to_num::<f64>()
    };
    let (braced, free) = (speed(FIRE), speed(Buttons::default()));
    assert!(braced < free * 0.75 && braced > free * 0.3, "{braced} {free}");

    let mut world = range(300, vec![], vec![]);
    play(&mut world, 90, |_, _| [hold(FIRE), still()]);
    assert_eq!(world.beams.len(), 1);
    let ended = |world: &World| world.beams.is_empty() && world.mechs[0].beam.is_none();
    let mut leaves = world.clone();
    play(&mut leaves, 1, |_, _| [hold(FIRE.with(Buttons::AFTERBURNER)), still()]);
    assert!(ended(&leaves));

    world.mechs[0].impact = world.tuning.stagger_limit;
    let shoots = Input { buttons: Buttons::RIGHT_HAND, ..still() };
    while !world.events.iter().any(|event| event.kind == EventKind::Staggered && event.mech == 0) {
        assert!(!ended(&world), "it was hit in time");
        world.mechs[1].impact = fp_int(0);
        world.step(&[hold(FIRE), shoots]);
    }
    world.step(&[hold(FIRE), still()]);
    assert!(ended(&world));
}

#[test]
fn the_left_trigger_fires_a_bolt_but_not_during_the_beam() {
    let bolts = |buttons: fn(u32) -> Buttons| -> Vec<u32> {
        let mut world = range(300, vec![], vec![]);
        let seen = play(&mut world, 300, |tick, _| [hold(buttons(tick)), still()]);
        let fired =
            seen.iter().filter(|(_, _, kind)| matches!(kind, EventKind::Launched { weapon: Weapon::Cannon, mount: 2, .. }));
        fired.map(|(tick, ..)| *tick).collect()
    };
    assert_eq!(bolts(|_| Buttons::LEFT_HAND).len(), 3);
    let with_beam = bolts(|_| FIRE.with(Buttons::LEFT_HAND));
    assert!(!with_beam.is_empty() && with_beam.iter().all(|tick| *tick > 180), "{with_beam:?}");
}

/// The state it adds counts, and the game's numbers for it only once somebody carries one.
#[test]
fn a_checksum_knows_about_beams_when_there_are_any() {
    let mut world = range(300, vec![], vec![]);
    play(&mut world, 90, |_, _| [hold(FIRE), still()]);
    let mut other = world.clone();
    other.mechs[0].beam = Some(Vec3Fp::ints(0, 0, -1));
    assert!(world.mechs[0].beam.is_some_and(|way| way != Vec3Fp::ints(0, 0, -1)));
    assert_ne!(world.checksum(), other.checksum());
    let sum = |made: Loadout, turn: i32| {
        let mut world = World::with_loadouts(Arena::flat(1_000), Tuning::default(), &[made, Loadout::default()]);
        world.tuning.beam_turn = fp_int(turn);
        world.checksum()
    };
    assert_eq!(sum(Loadout::default(), 10), sum(Loadout::default(), 20));
    assert_ne!(sum(gunner(), 10), sum(gunner(), 20));
}

/// Both of them at it at once, in the arena, on every machine.
#[test]
fn a_fight_with_beams_reaches_the_known_checksum() {
    let mut world = World::with_loadouts(Arena::colony(), Tuning::default(), &[gunner(), gunner()]);
    let mut bots = [Bot::new(3, 0), Bot::new(4, 0x8000)];
    let mut fired = 0;
    for _ in 0..7_200 {
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
        fired += world.events.iter().filter(|event| event.kind == EventKind::BeamFired).count();
    }
    assert!(fired > 6, "{fired}");
    assert_eq!(format!("{:016x}", world.checksum()), "b43cfaaaab00d1b1");
}
