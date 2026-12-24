//! A move that is decided on beforehand: told from a tap, seen ahead to the last bit, and not to be changed.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Arena, Bot, Buttons, Commit, EventKind, Fp, Input, Loadout, Place, Stance, Tuning, Vec3Fp, Weapon, World, fp_int,
};

fn on() -> Tuning {
    Tuning { nerve_on: Fp::ONE, commit_on: Fp::ONE, ..Tuning::default() }
}

/// The first mech in the middle looking down -z with a full nerve, and the second `far` in front of it.
fn facing(far: i32, tuning: Tuning) -> World {
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    let mut world = World::new(Arena::new(fp_int(3_000), fp_int(1_000), Vec::new(), spawns), tuning, 2);
    world.mechs[0].nerve.charge = Fp::ONE;
    world
}

fn stands() -> Input {
    Input { yaw: 0x8000, ..Input::default() }
}

/// A dash without any attack.
const DASH: Buttons = Buttons::QUICK_BOOST;
const HOLD: Input = Input { move_right: 0, move_forward: 0, yaw: 0, pitch: 0, buttons: Buttons::REPRISAL };

fn go(right: i8, forward: i8, attack: Buttons) -> Input {
    Input { move_right: right, move_forward: forward, buttons: attack, ..Input::default() }
}

/// Holds the button until it is poised, and a little longer.
fn poise(world: &mut World) {
    for _ in 0..14 {
        world.step(&[HOLD, stands()]);
    }
    assert!(world.mechs[0].commit.poised);
}

/// Carries out this order to the end. Gives where the mech was after each tick, and all that happened.
fn carry_out(world: &mut World, order: Input, then: Input) -> (Vec<Vec3Fp>, Vec<(usize, EventKind)>) {
    let (mut places, mut seen) = (Vec::new(), Vec::new());
    for tick in 0..200 {
        world.step(&[if tick == 0 { order } else { then }, stands()]);
        places.push(world.mechs[0].position);
        seen.extend(world.events.iter().map(|event| (event.mech, event.kind)));
        if !world.mechs[0].commit.under_way() {
            return (places, seen);
        }
    }
    panic!("it never ends");
}

#[test]
fn a_tap_is_still_a_reprisal_and_no_later_than_it_was() {
    let first_spear = |tuning: Tuning, down: u32| {
        let mut world = facing(300, tuning);
        for tick in 0..60 {
            world.step(&[if tick < down { HOLD } else { Input::default() }, stands()]);
            if world.events.iter().any(|event| matches!(event.kind, EventKind::Launched { weapon: Weapon::Spear, .. })) {
                return tick;
            }
        }
        panic!("no spear");
    };
    let before = first_spear(Tuning { commit_on: Fp::ZERO, ..on() }, 1);
    for down in [1, 4, 9] {
        assert_eq!(first_spear(on(), down), before, "held for {down} ticks");
    }
}

#[test]
fn held_it_is_a_move_and_the_nerve_is_spent_as_it_sets_off() {
    let mut world = facing(300, on());
    poise(&mut world);
    assert_eq!((world.mechs[0].nerve.charge, world.mechs[0].position), (Fp::ONE, Vec3Fp::ZERO));
    let (_, seen) = carry_out(&mut world, go(0, 127, DASH), Input::default());
    assert!(seen.iter().any(|(mech, kind)| *mech == 0 && matches!(kind, EventKind::Committed { .. })));
    assert!(!seen.iter().any(|(_, kind)| matches!(kind, EventKind::Reprisal | EventKind::Launched { .. })));
    assert_eq!(world.mechs[0].nerve.charge, Fp::ZERO);
}

#[test]
fn once_time_is_slow_the_button_can_be_let_go_and_only_an_attack_or_a_dash_sets_it_off() {
    for (attack, shoots) in [(Buttons::RIGHT_HAND, true), (DASH, false)] {
        let mut world = facing(300, on());
        poise(&mut world);
        for _ in 0..60 {
            world.step(&[Input { move_right: 127, ..Input::default() }, stands()]);
            assert!(world.mechs[0].commit.poised && world.mechs[0].position == Vec3Fp::ZERO);
        }
        let (_, seen) = carry_out(&mut world, go(127, 60, attack), Input::default());
        let shot = seen.iter().any(|(mech, kind)| *mech == 1 && matches!(kind, EventKind::Hit { .. }));
        assert_eq!(shot, shoots, "{attack:?}");
    }
}

#[test]
fn the_button_again_calls_it_off_for_half_the_nerve_and_nothing_else_comes_of_it() {
    let mut world = facing(300, on());
    poise(&mut world);
    (0..5).for_each(|_| world.step(&[Input::default(), stands()]));
    // However long it is held this time.
    for down in 0..60 {
        world.step(&[if down < 40 { HOLD } else { Input::default() }, stands()]);
        let mech = &world.mechs[0];
        assert!(!mech.commit.poised && !mech.commit.under_way() && !mech.striking(), "{down}");
        assert_eq!(mech.nerve.charge, Fp::lit("0.5"));
    }
    assert!(!world.can_commit(0));
}

#[test]
fn it_backs_off_level_from_the_ground_and_straight_away_from_the_view_in_the_air() {
    let ends = |up: i32| {
        let mut world = facing(900, on());
        world.mechs[0].position.y = fp_int(up);
        world.mechs[0].grounded = up == 0;
        poise(&mut world);
        // It falls a little while it is poised.
        let from = world.mechs[0].position;
        let order = Input { pitch: -0x1000, ..go(0, -127, DASH) };
        let gone = *carry_out(&mut world, order, Input::default()).0.last().unwrap() - from;
        [gone.x, gone.y, gone.z].map(|part| part.to_num::<f32>())
    };
    let (ground, air) = (ends(0), ends(200));
    assert!(ground[1].abs() < 1.0 && ground[2] > 150.0, "{ground:?}");
    assert!(air[1] > 40.0 && air[2] > 100.0, "{air:?}");
}

#[test]
fn without_a_full_nerve_or_with_the_switch_off_nothing_comes_of_holding_it() {
    let mut world = facing(300, on());
    world.mechs[0].nerve.charge = Fp::lit("0.9");
    (0..60).for_each(|_| world.step(&[HOLD, stands()]));
    assert_eq!((world.mechs[0].commit.poised, world.mechs[0].nerve.charge), (false, Fp::lit("0.9")));

    let mut world = facing(300, Tuning { commit_on: Fp::ZERO, ..on() });
    (0..30).for_each(|_| world.step(&[HOLD, stands()]));
    assert!(world.mechs[0].commit == Commit::default() && world.mechs[0].striking(), "it went off at the press");
}

#[test]
fn the_side_it_is_pushed_to_and_the_view_bend_its_way() {
    let ends = |right, forward| {
        let mut world = facing(900, on());
        poise(&mut world);
        let (places, _) = carry_out(&mut world, go(right, forward, DASH), Input::default());
        let end = places.last().unwrap();
        (end.x.to_num::<f32>(), end.z.to_num::<f32>())
    };
    let (ahead, right, left, back) = (ends(0, 127), ends(127, 0), ends(-127, 0), ends(0, -127));
    assert!(ahead.0.abs() < 1.0 && (-240.0..-150.0).contains(&ahead.1), "{ahead:?}");
    assert_eq!(ends(0, 0), ahead, "with nothing pushed it goes where it looks");
    assert!(right.0 > 60.0 && right.1 < -60.0, "round to the right and on ahead: {right:?}");
    assert!((left.0 + right.0).abs() < 1.0 && (left.1 - right.1).abs() < 1.0, "{left:?}");
    assert!(back.0.abs() < 1.0 && back.1 > 150.0, "{back:?}");
}

#[test]
fn nothing_that_is_pressed_changes_it() {
    let run = |then: Input| {
        let mut world = facing(300, on());
        poise(&mut world);
        carry_out(&mut world, go(90, 90, Buttons::RIGHT_HAND), then)
    };
    let everything = Input { move_right: -127, move_forward: -127, yaw: 0x4000, pitch: 0x1000, buttons: Buttons(!0) };
    assert_eq!(run(Input::default()), run(everything));
}

#[test]
fn it_shoots_straight_at_the_end_and_comes_out_hot() {
    let mut world = facing(300, on());
    // Nothing it was doing is in the way of that.
    world.mechs[0].weapons[0].wait = 500;
    world.mechs[0].sway = Fp::ONE;
    poise(&mut world);
    let (_, seen) = carry_out(&mut world, go(127, 60, Buttons::RIGHT_HAND), Input::default());
    let hits = seen.iter().filter(|(mech, kind)| *mech == 1 && matches!(kind, EventKind::Hit { weapon: Weapon::Cannon, .. }));
    assert_eq!(hits.count(), 1);
    let (mech, tuning) = (&world.mechs[0], world.tuning_of(0));
    assert!(mech.runs_hot(&tuning) && !mech.overheated, "{}", mech.heat);
    assert!(mech.velocity.length() < 110, "it has dug in: {}", mech.velocity.length());
}

#[test]
fn with_the_blade_out_it_ends_in_a_strike() {
    for (attack, far) in [(Buttons::RIGHT_HAND, 230), (Buttons::SHOULDERS, 150)] {
        let mut world = facing(far, on());
        for tick in 0..50 {
            world.step(&[Input { buttons: if tick == 0 { Buttons::BLADE } else { Buttons::default() }, ..HOLD }, stands()]);
        }
        assert_eq!(world.mechs[0].blade.stance, Stance::Drawn);
        poise(&mut world);
        let (_, seen) = carry_out(&mut world, go(60, 127, attack), Input::default());
        let cuts = seen.iter().filter(|(mech, kind)| *mech == 1 && matches!(kind, EventKind::Hit { weapon: Weapon::Blade, .. }));
        assert_eq!(cuts.count(), 1, "{attack:?}");
    }
}

/// What the game draws while its pilot decides comes from a copy, so that has to come true, bots and all.
#[test]
fn a_copy_that_is_stepped_on_shows_what_is_going_to_happen() {
    let mut told = 0;
    for (seed, place) in [(1, Place::Colony), (2, Place::Glacier), (3, Place::Drum), (4, Place::Tether)] {
        let mut world = World::with_loadouts(place.arena(), on(), &[Loadout::default(); 2]);
        let mut bots = [0, 1].map(|index| Bot::new(seed * 2 + index as u32, world.mechs[index].aim_yaw).with_blade(30));
        for tick in 0..3_600_u32 {
            let mut inputs = [0, 1].map(|index| bots[index].think(&world, index));
            if tick % 400 == 399 {
                world.mechs[0].nerve.charge = Fp::ONE;
            }
            let since = tick % 400;
            if (0..16).contains(&since) {
                inputs[0].buttons = Buttons::REPRISAL;
            }
            if since == 16 && world.mechs[0].commit.poised {
                let attack = [Buttons::RIGHT_HAND, Buttons::SHOULDERS, Buttons::LEFT_HAND][tick as usize / 400 % 3];
                let order = Input { buttons: attack, ..inputs[0] };
                let (mut copy, mut other) = (world.clone(), bots[1].clone());
                loop {
                    let theirs = other.think(&copy, 1);
                    let first = !copy.mechs[0].commit.under_way();
                    copy.step(&[if first { order } else { Input::default() }, theirs]);
                    let theirs = bots[1].think(&world, 1);
                    // Whatever the hands do meanwhile.
                    let mine = bots[0].think(&world, 0);
                    world.step(&[if first { order } else { mine }, theirs]);
                    let where_all_are = |world: &World| {
                        let shots: Vec<_> = world.projectiles.iter().map(|shot| shot.position).collect();
                        (world.mechs.iter().map(|mech| (mech.position, mech.armor)).collect::<Vec<_>>(), shots)
                    };
                    assert_eq!(where_all_are(&copy), where_all_are(&world), "{place:?}, tick {}", world.tick);
                    told += 1;
                    if !copy.mechs[0].commit.under_way() {
                        break;
                    }
                }
                continue;
            }
            world.step(&inputs);
        }
    }
    assert!(told > 500, "only {told} ticks were looked at");
}
