//! Flying in open space: as good as free, slow to stop, and with an end to it.

use mech_sim::{Bot, Buttons, EventKind, Fp, Input, Loadout, Place, Slot, Tuning, Vec3Fp, World, fp_int};

/// A mech on its own, high up in the middle of the field with nothing near it on the way to -z or up.
fn world() -> World {
    let mut world = World::new(Place::Drift.arena(), Tuning::default(), 2);
    world.mechs[0].position = Vec3Fp::ints(-240, 520, 200);
    world.mechs[0].velocity = Vec3Fp::ZERO;
    world.mechs[0].grounded = false;
    world
}

fn fly(world: &mut World, ticks: u32, input: Input) {
    (0..ticks).for_each(|_| world.step(&[input, Input::default()]));
}

const AHEAD: Input = Input { move_forward: 127, move_right: 0, yaw: 0, pitch: 0, buttons: Buttons(0) };

#[test]
fn flying_is_free_and_a_dodge_is_not() {
    let mut world = world();
    let full = world.tuning.energy_max;
    fly(&mut world, 120, AHEAD);
    let mech = &world.mechs[0];
    assert_eq!(mech.energy, full, "boosting should cost nothing");
    assert!(mech.velocity.length() > world.tuning.boost_speed * 9 / 10, "only {} m/s", mech.velocity.length());
    fly(&mut world, 20, Input { buttons: Buttons::QUICK_BOOST, ..AHEAD });
    assert!(world.mechs[0].energy < full, "a quick boost should cost what it always does");
}

#[test]
fn it_hangs_where_it_is_and_nothing_pulls_it_down() {
    let mut world = world();
    let before = world.mechs[0].position;
    fly(&mut world, 300, Input::default());
    assert_eq!(world.mechs[0].position, before);
}

#[test]
fn it_goes_on_when_let_go_and_stops_in_the_end() {
    let mut world = world();
    fly(&mut world, 120, AHEAD);
    let speed = world.mechs[0].velocity.length();
    fly(&mut world, 60, Input::default());
    let after = world.mechs[0].velocity.length();
    assert!(after > speed / 2, "{after} of {speed} m/s left after a second");
    fly(&mut world, 240, Input::default());
    assert_eq!(world.mechs[0].velocity, Vec3Fp::ZERO);
}

#[test]
fn it_flies_where_it_looks_and_up_and_down() {
    let went = |input: Input| {
        let mut world = world();
        let from = world.mechs[0].position;
        fly(&mut world, 90, input);
        world.mechs[0].position - from
    };
    let steep = went(Input { pitch: 0x1000, ..AHEAD });
    assert!(steep.y > 20 && steep.z < -40, "looking up and flying ahead: {steep:?}");
    let up = went(Input { buttons: Buttons::JUMP, ..Input::default() });
    let down = went(Input { buttons: Buttons::HOVER, ..Input::default() });
    assert!(up.y > 25 && down.y < -25, "{up:?} and {down:?}");
    assert_eq!(up.y, -down.y, "neither way is easier");
}

/// A dodge can go straight up, which it can't anywhere else.
#[test]
fn a_dodge_goes_any_way() {
    let mut world = world();
    fly(&mut world, 1, Input { buttons: Buttons::JUMP, ..Input::default() });
    let mut fastest = Fp::ZERO;
    for _ in 0..30 {
        fly(&mut world, 1, Input { buttons: Buttons::JUMP.with(Buttons::QUICK_BOOST), ..Input::default() });
        fastest = fastest.max(world.mechs[0].velocity.y);
    }
    assert!(fastest > world.tuning.boost_speed * 3 / 2, "only {fastest} m/s up");
    assert_eq!(world.mechs[0].velocity.flat().length(), 0);
}

/// The afterburner straight at the edge, from close by.
#[test]
fn the_edge_stops_everything_and_lets_it_back_in() {
    for (yaw, pitch) in [(0x4000, 0), (0, 0), (0, 0x3000), (0, -0x3000)] {
        let mut world = world();
        world.mechs[0].position = Vec3Fp::ints(-600, if pitch < 0 { 200 } else { 500 }, -600);
        fly(&mut world, 70, Input { yaw, pitch, buttons: Buttons::AFTERBURNER, ..AHEAD });
        let mut end = Fp::ZERO;
        for _ in 0..600 {
            fly(&mut world, 1, Input { yaw, pitch, ..AHEAD });
            let at = world.mechs[0].position;
            let arena = &world.arena;
            assert!(at.x.abs().max(at.z.abs()) <= arena.half && at.y >= 0 && at.y <= arena.ceiling, "{at:?}");
            end = arena.space.as_ref().unwrap().at_the_edge(arena, at);
        }
        assert!(end > Fp::lit("0.5"), "it never got to the edge: {end}");
        fly(&mut world, 240, Input { yaw: yaw + 0x8000, pitch: -pitch, ..AHEAD });
        let (arena, at) = (&world.arena, world.mechs[0].position);
        assert!(arena.space.as_ref().unwrap().at_the_edge(arena, at) < end, "it can't get away from the edge");
    }
}

/// How long a mech of some weight takes to stop.
#[test]
fn flares_hang_there_too() {
    let mut carrier = Loadout::default();
    carrier.set(Slot::FITTINGS[0], "flares").unwrap();
    let mut world = World::with_loadouts(Place::Drift.arena(), Tuning::default(), &[Loadout::default(), carrier]);
    world.mechs[0].position = Vec3Fp::ints(-240, 520, 200);
    world.mechs[1].position = Vec3Fp::ints(-240, 520, 0);
    let mut lowest = Fp::ZERO;
    let mut burnt = 0;
    for tick in 0..420 {
        let buttons = if tick >= 60 { Buttons::SHOULDERS } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }, Input { yaw: 0x8000, ..Input::default() }]);
        for flare in &world.flares {
            burnt += 1;
            lowest = lowest.min(flare.position.y - world.mechs[1].position.y);
        }
    }
    assert!(burnt > 0, "nobody fired at it");
    assert!(lowest > -20, "a flare fell to {lowest} m below the mech");
}

#[test]
fn a_heavy_mech_takes_longer_to_stop() {
    let stop = |weight: Fp| {
        let mut tuning = Tuning::default();
        tuning.space_brake /= weight;
        let mut world = World::new(Place::Drift.arena(), tuning, 1);
        world.mechs[0].position = Vec3Fp::ints(-240, 520, 200);
        world.mechs[0].velocity = Vec3Fp::ints(0, 0, -60);
        (0..).find(|_| {
            world.step(&[Input::default()]);
            world.mechs[0].velocity == Vec3Fp::ZERO
        })
    };
    assert!(stop(Fp::lit("1.4")) > stop(Fp::ONE));
}

/// A deck that floats level is ground like any other.
#[test]
fn it_can_stand_on_the_deck_of_a_carrier() {
    let mut world = world();
    world.mechs[0].position = Vec3Fp::ints(-20, 330, 520);
    let mut landed = false;
    for _ in 0..240 {
        fly(&mut world, 1, Input { buttons: Buttons::HOVER, ..Input::default() });
        landed |= world.events.iter().any(|event| event.mech == 0 && matches!(event.kind, EventKind::Landed { .. }));
    }
    assert!(landed && world.mechs[0].grounded);
    assert_eq!(world.mechs[0].position.y, fp_int(288));
    // And off again.
    fly(&mut world, 90, Input { buttons: Buttons::JUMP, ..Input::default() });
    assert!(world.mechs[0].position.y > 300 && !world.mechs[0].grounded);
}

#[test]
fn a_battle_here_ends_and_reaches_the_known_checksum() {
    let side = [Loadout::default(); 3];
    let mut world = World::for_battle(Place::Drift.arena(), Tuning::default(), [&side, &side], 15);
    let mut bots: Vec<Bot> = (0..6).map(|index| Bot::new(index + 1, 0)).collect();
    let mut kills = 0;
    let mut known = String::new();
    while world.battle.as_ref().unwrap().winner.is_none() && world.tick < 36_000 {
        let inputs: Vec<Input> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
        world.step(&inputs);
        kills += world.events.iter().filter(|event| matches!(event.kind, EventKind::Destroyed { .. })).count();
        if world.tick == 3_600 {
            known = format!("{:016x}", world.checksum());
        }
    }
    let battle = world.battle.as_ref().unwrap();
    println!("over after {} s, {kills} lost, {:?} left", world.tick / 60, battle.strength);
    assert!(battle.winner.is_some(), "nobody wins");
    assert_eq!(known, "0e021d6f396920b7");
}

#[test]
fn a_launch_straight_from_the_start_crosses_the_harbour() {
    for (index, ahead) in [(0, -1), (1, 1)] {
        let mut world = World::new(Place::Drift.arena(), Tuning::default(), 2);
        let mut fastest = Fp::ZERO;
        for tick in 0..300 {
            let buttons = if tick < 90 { Buttons::AFTERBURNER } else { Buttons::default() };
            let mut inputs = [Input::default(), Input { yaw: 0x8000, ..Input::default() }];
            inputs[index].buttons = buttons;
            world.step(&inputs);
            if world.mechs[index].position.z * ahead > 0 {
                fastest = fastest.max(world.mechs[index].velocity.length());
                break;
            }
        }
        assert!(fastest > 200, "it got to the middle at {fastest} m/s");
    }
}

#[test]
fn what_falls_elsewhere_still_finds_a_mech_that_floats() {
    for (slot, id) in [(Slot::Shoulders, "carillon"), (Slot::RightHand, "chandelier")] {
        let mut shooter = Loadout::default();
        shooter.set(slot, id).unwrap();
        let mut world = World::with_loadouts(Place::Drift.arena(), Tuning::default(), &[shooter, Loadout::default()]);
        world.mechs[0].position = Vec3Fp::ints(-240, 520, 200);
        world.mechs[1].position = Vec3Fp::ints(-240, 520, 0);
        let button = [Buttons::RIGHT_HAND, Buttons::SHOULDERS, Buttons::LEFT_HAND][slot.mount()];
        for tick in 0..400 {
            let buttons = if tick == 60 { button } else { Buttons::default() };
            world.step(&[Input { buttons, ..Input::default() }, Input { yaw: 0x8000, ..Input::default() }]);
        }
        let lost = world.tuning.armor_max - world.mechs[1].armor;
        println!("{id}: {lost}");
        assert!(lost > 400, "{id} only took {lost}");
    }
}
