//! The practice range: nothing there does the player any harm, and what they spend is soon back.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Bot, Buttons, EventKind, Fp, Input, Level, Loadout, Place, Slot, Target, Tuning, World};

/// A range and its target's pilot. Near misses and speed and `commit` are off in the tuning, as they are by default.
fn range(place: Place, loadouts: [Loadout; 2], target: Target) -> (World, Bot) {
    let world = World::for_practice(place.arena(), Tuning::default(), &loadouts, target);
    let bot = Bot::new(1, world.mechs[1].aim_yaw).with_blade(100);
    (world, bot)
}

fn with(slot: Slot, id: &str) -> Loadout {
    let mut loadout = Loadout::default();
    loadout.set(slot, id).unwrap();
    loadout
}

fn press(buttons: Buttons) -> Input {
    Input { buttons, ..Input::default() }
}

/// One step in which the player does this. Gives what happened to the player.
fn step(world: &mut World, bot: &mut Bot, input: Input) -> Vec<EventKind> {
    let theirs = bot.think(world, 1);
    world.step(&[input, theirs]);
    world.events.iter().filter(|event| event.mech == 0).map(|event| event.kind).collect()
}

#[test]
fn the_target_never_attacks_whatever_it_has_and_wherever_it_is() {
    let armed = [
        Loadout::default(),
        with(Slot::Core, "broadside"),
        with(Slot::Core, "molt"),
        with(Slot::Torso, "portcullis"),
        with(Slot::RightHand, "estoc"),
        with(Slot::Shoulders, "wolfpack"),
    ];
    for (place, theirs) in Place::ALL.into_iter().zip(armed.into_iter().cycle()) {
        for target in Target::ALL {
            let (mut world, mut bot) = range(place, [Loadout::default(), theirs], target);
            // The player's own shots at it give it every reason to.
            let mut player = Bot::new(7, world.mechs[0].aim_yaw);
            for _ in 0..1_800 {
                let input = player.think(&world, 0);
                let input = Input { buttons: input.buttons.without(Buttons::REPRISAL), ..input };
                step(&mut world, &mut bot, input);
                let theirs = |kind: &EventKind| {
                    matches!(
                        kind,
                        EventKind::Launched { .. }
                            | EventKind::BladeDrawn
                            | EventKind::Core { .. }
                            | EventKind::Reprisal
                            | EventKind::Gates { .. }
                            | EventKind::BeamFired
                            | EventKind::Arced { .. }
                            | EventKind::Pierced { .. }
                    )
                };
                for event in &world.events {
                    assert!(event.mech != 1 || !theirs(&event.kind), "{place:?} {target:?}: {event:?}");
                    let by = match event.kind {
                        EventKind::Hit { by, .. } | EventKind::Blasted { by, .. } | EventKind::Singed { by, .. } => by,
                        _ => 0,
                    };
                    // The spray of a tank that it ran into is no attack.
                    let struck = event.mech == 0 && by == 1 && !matches!(event.kind, EventKind::Blasted { .. });
                    assert!(!struck, "{place:?} {target:?}: {event:?}");
                }
                assert!(world.mechs[0].alive());
                assert_eq!(world.mechs[0].armor, world.tuning_of(0).armor_max);
            }
        }
    }
}

#[test]
fn it_moves_or_stands_as_it_is_told_and_can_be_told_otherwise() {
    let (mut world, mut bot) = range(Place::Colony, [Loadout::default(); 2], Target::Stands);
    let start = world.mechs[1].position;
    let mut run = |world: &mut World| {
        (0..300).for_each(|_| drop(step(world, &mut bot, Input::default())));
        (world.mechs[1].position - start).length().to_num::<f32>()
    };
    assert!(run(&mut world) < 1.0);
    world.practice = Some(Target::Moves);
    assert!(run(&mut world) > 20.0);
    assert_eq!((world.level(0), world.level(1)), (Level::Hard, Level::Normal));
}

/// How many seconds pass until this happens to a player who does nothing.
fn until(world: &mut World, bot: &mut Bot, wanted: EventKind) -> f32 {
    for tick in 1..1_200 {
        if step(world, bot, Input::default()).contains(&wanted) {
            return tick as f32 / 60.0;
        }
    }
    panic!("{wanted:?} never came");
}

#[test]
fn a_nerve_is_full_again_soon_after_a_reprisal_and_after_a_commit() {
    let (mut world, mut bot) = range(Place::Colony, [Loadout::default(); 2], Target::Stands);
    assert!((0.9..1.1).contains(&until(&mut world, &mut bot, EventKind::NerveFull)));
    // A tap is a reprisal.
    step(&mut world, &mut bot, press(Buttons::REPRISAL));
    assert!(step(&mut world, &mut bot, Input::default()).contains(&EventKind::Reprisal));
    assert_eq!(world.mechs[0].nerve.charge, Fp::ZERO);
    assert!(until(&mut world, &mut bot, EventKind::NerveFull) < 2.0);
    // Held, it is a move, and it isn't filled while that goes on.
    (0..20).for_each(|_| drop(step(&mut world, &mut bot, press(Buttons::REPRISAL))));
    assert!(world.mechs[0].commit.poised && world.mechs[0].nerve.charge == Fp::ONE);
    step(&mut world, &mut bot, press(Buttons::RIGHT_HAND));
    while world.mechs[0].commit.under_way() {
        assert_eq!(world.mechs[0].nerve.charge, Fp::ZERO);
        step(&mut world, &mut bot, Input::default());
    }
    assert!(until(&mut world, &mut bot, EventKind::NerveFull) < 1.1);
}

#[test]
fn every_core_can_be_spent_again_and_again() {
    for id in ["floodtide", "broadside", "molt"] {
        let (mut world, mut bot) = range(Place::Colony, [with(Slot::Core, id), Loadout::default()], Target::Stands);
        for _ in 0..3 {
            until(&mut world, &mut bot, EventKind::CoreReady);
            assert!(!world.mechs[0].core.molted, "its armor is back on");
            let spent = step(&mut world, &mut bot, press(Buttons::CORE));
            assert!(spent.iter().any(|kind| matches!(kind, EventKind::Core { .. })), "{id}");
            until(&mut world, &mut bot, EventKind::CoreSpent);
            assert!(until(&mut world.clone(), &mut bot.clone(), EventKind::CoreReady) < 2.1, "{id}");
        }
    }
}

#[test]
fn the_target_comes_back_after_it_was_destroyed() {
    let (mut world, mut bot) = range(Place::Colony, [Loadout::default(); 2], Target::Moves);
    let mut player = Bot::new(7, world.mechs[0].aim_yaw);
    let (mut lost, mut back) = (0, 0);
    for _ in 0..60 * 120 {
        let input = player.think(&world, 0);
        step(&mut world, &mut bot, input);
        lost += world.events.iter().filter(|event| matches!(event.kind, EventKind::Destroyed { .. })).count();
        back += world.events.iter().filter(|event| matches!(event.kind, EventKind::Respawned)).count();
    }
    assert!(lost >= 2 && back + 1 >= lost, "{lost} lost, {back} back");
}

/// What a move is shown to come to while it is decided on is read off a copy.
#[test]
fn a_copy_of_a_range_is_the_same_range() {
    let (mut world, mut bot) = range(Place::Colony, [with(Slot::Core, "broadside"), Loadout::default()], Target::Moves);
    let mut player = Bot::new(7, world.mechs[0].aim_yaw);
    for tick in 0..1_500 {
        let mut input = player.think(&world, 0);
        if tick % 200 < 15 {
            input.buttons = Buttons::REPRISAL;
        }
        if tick % 300 == 100 {
            let (mut copy, mut other) = (world.clone(), bot.clone());
            let (mut real, mut own) = (world.clone(), bot.clone());
            for _ in 0..90 {
                step(&mut copy, &mut other, input);
                step(&mut real, &mut own, input);
            }
            assert_eq!(copy.checksum(), real.checksum());
            assert!(copy.practice.is_some() && copy.mechs[0].nerve.charge > 0);
        }
        step(&mut world, &mut bot, input);
    }
    assert!(!world.tuning.rewards_nerve() && !world.tuning.commits(), "the tuning is left as it was");
    let duel = World::with_loadouts(Place::Colony.arena(), world.tuning, &[Loadout::default(); 2]);
    assert!(!duel.rewards_nerve() && !duel.commits());
}

#[test]
fn an_open_place_is_ahead_and_a_target_can_be_sent_away_and_brought_there() {
    let mut open = 0;
    for place in Place::ALL {
        let (mut world, mut bot) = range(place, [Loadout::default(); 2], Target::Stands);
        for far in [120, 460] {
            let at = world.open_place(Fp::from_num(far));
            open += usize::from(at.is_some());
            let Some(at) = at else { continue };
            let way = (at - world.mechs[0].position).flat();
            let gap = way.length().to_num::<f32>() / far as f32;
            assert!((0.55..1.3).contains(&gap), "{place:?}: {gap} of {far} m");
        }
        world.send_target_away();
        for _ in 0..900 {
            step(&mut world, &mut bot, Input::default());
            assert!(!world.mechs[1].alive());
            // Whoever needs it to stay away says so in every tick.
            world.send_target_away();
        }
        assert!(world.target_is_away());
        let Some(at) = world.open_place(Fp::from_num(120)) else { continue };
        world.mechs[1].kills = 2;
        world.bring_target(at);
        assert!(world.mechs[1].alive() && !world.target_is_away() && world.mechs[1].kills == 2);
        assert!(world.events.iter().any(|event| (event.mech, event.kind) == (1, EventKind::Respawned)));
        (0..240).for_each(|_| drop(step(&mut world, &mut bot, Input::default())));
        let target = &world.mechs[1];
        assert!(target.alive() && (target.position - at).flat().length() < 20, "{place:?}: it comes down there");
    }
    assert!(open > Place::ALL.len(), "most places have one: {open}");
    // The colony, where the first flight is, has both.
    let (world, _) = range(Place::Colony, [Loadout::default(); 2], Target::Stands);
    assert!([170, 460].iter().all(|far| world.open_place(Fp::from_num(*far)).is_some()));

    let mut duel = World::with_loadouts(Place::Colony.arena(), Tuning::default(), &[Loadout::default(); 2]);
    let before = duel.checksum();
    duel.send_target_away();
    duel.bring_target(duel.arena.spawns[0].0);
    assert!(duel.checksum() == before && !duel.target_is_away(), "nobody is moved about in a real fight");
}
