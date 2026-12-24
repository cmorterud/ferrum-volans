//! Parts that move with what the mech is doing: what each of them does, and that a mech without them is as it was.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Buttons, EventKind, Fp, Input, Loadout, Moving, Slot, Solid, Tuning, Vec3Fp, World, fp_int};

fn with(slot: Slot, id: &str) -> Loadout {
    let mut made = Loadout::default();
    made.set(slot, id).unwrap();
    made
}

/// This mech, and the default one `far` in front of it, looking at it.
fn facing(made: Loadout, far: i32) -> World {
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    let arena = Arena::new(fp_int(2_000), fp_int(2_000), Vec::new(), spawns);
    World::with_loadouts(arena, Tuning::default(), &[made, Loadout::default()])
}

const STILL: Input = Input { move_right: 0, move_forward: 0, yaw: 0, pitch: 0, buttons: Buttons(0) };
const ACROSS: Input = Input { yaw: 0x4000, ..STILL };

fn run(world: &mut World, input: Input, ticks: u32) -> Vec<EventKind> {
    let mut seen = Vec::new();
    for _ in 0..ticks {
        world.step(&[input, ACROSS]);
        seen.extend(world.events.iter().filter(|event| event.mech == 0).map(|event| event.kind));
    }
    seen
}

fn shields(seen: Vec<EventKind>) -> Vec<EventKind> {
    seen.into_iter().filter(|kind| matches!(kind, EventKind::Shield { .. })).collect()
}

fn fast(world: &World) -> f64 {
    world.mechs[0].velocity.flat().length().to_num()
}

/// What one bolt costs whoever stands or runs there, shot from ahead or from behind.
fn bolt_costs(made: Loadout, faces: u16, moves: i8) -> f64 {
    let mut world = facing(made, 150);
    let whole = world.mechs[0].armor;
    for tick in 0..150 {
        let gap = world.mechs[0].middle() - world.mechs[1].middle();
        let shoots = if tick == 90 { Buttons::RIGHT_HAND } else { Buttons::default() };
        let own = Input { yaw: faces, move_right: moves, ..STILL };
        world.step(&[own, Input { yaw: mech_sim::math::yaw_of(gap.flat()), buttons: shoots, ..STILL }]);
    }
    (whole - world.mechs[0].armor).to_num()
}

#[test]
fn a_shut_shield_halves_a_hit_from_ahead_and_nothing_else() {
    let made = with(Slot::Arms, "stonemason");
    let bare = bolt_costs(Loadout::default(), 0, 0);
    assert!(bare > 0.0);
    let share = |faces, moves| bolt_costs(made, faces, moves) / bare;
    assert!((share(0, 0) - 0.5).abs() < 0.01, "{}", share(0, 0));
    assert!((share(0x8000, 0) - 1.0).abs() < 0.01, "from behind: {}", share(0x8000, 0));
    assert!((share(0x4000, 0) - 1.0).abs() < 0.01, "from the side: {}", share(0x4000, 0));
    let moving = share(0, 60);
    assert!(moving == 0.0 || (moving - 1.0).abs() < 0.01, "on the move it is open: {moving}");
}

#[test]
fn the_shield_shuts_when_it_stops_and_opens_when_it_goes() {
    let mut world = facing(with(Slot::Arms, "stonemason"), 400);
    let seen = shields(run(&mut world, STILL, 30));
    assert_eq!(seen, [EventKind::Shield { shut: true }]);
    assert_eq!(world.mechs[0].moving.shut, Fp::ONE);
    let seen = shields(run(&mut world, Input { move_right: 127, ..STILL }, 60));
    assert_eq!(seen, [EventKind::Shield { shut: false }]);
    assert_eq!(world.mechs[0].moving.shut, Fp::ZERO);
    // Not before it has slowed down.
    let seen = shields(run(&mut world, STILL, 4));
    assert!(seen.is_empty() && fast(&world) > 30.0, "{seen:?} at {}", fast(&world));
    assert_eq!(shields(run(&mut world, STILL, 90)), [EventKind::Shield { shut: true }]);
}

#[test]
fn a_visor_drops_on_whoever_it_is_held_on_and_a_dash_throws_it_up() {
    let mut world = facing(with(Slot::Head, "lookout"), 1_500);
    let locks = |world: &World| world.mechs[0].locked;
    let near = world.tuning_of(0).lock_range;
    let seen = run(&mut world, STILL, 29);
    assert!(seen.is_empty(), "{seen:?}");
    let seen = run(&mut world, STILL, 60);
    assert!(seen.contains(&EventKind::Visor { down: true }) && locks(&world), "from farther than it saw before: {seen:?}");
    assert_eq!(world.tuning_of(0).lock_range, near * 2);
    assert!(world.rig(0).weapons[1].volley_spread < world.tuning.volley_spread / 2);
    let seen = run(&mut world, Input { move_right: 127, buttons: Buttons::QUICK_BOOST, ..STILL }, 12);
    assert!(seen.contains(&EventKind::Visor { down: false }), "{seen:?}");
    assert_eq!(world.tuning_of(0).lock_range, near);
    // Looking away it goes up too, but not at once.
    let mut world = facing(with(Slot::Head, "lookout"), 300);
    run(&mut world, STILL, 60);
    assert!(run(&mut world, Input { yaw: 0x8000, ..STILL }, 10).is_empty());
    assert!(run(&mut world, Input { yaw: 0x8000, ..STILL }, 60).contains(&EventKind::Visor { down: false }));
}

#[test]
fn hot_engines_drive_a_furnace_harder_and_open_it_up() {
    let mut world = facing(with(Slot::Torso, "crucible"), 400);
    let cold = world.tuning_of(0);
    world.mechs[0].heat = Fp::ONE;
    let hot = world.tuning_of(0);
    let more = |of: fn(&Tuning) -> Fp| (of(&hot) / of(&cold)).to_num::<f64>();
    assert!((more(|own| own.boost_speed) - 1.2).abs() < 0.01 && (more(|own| own.regen_ground) - 1.6).abs() < 0.01);
    let costs = |heat: Fp| {
        let mut world = facing(with(Slot::Torso, "crucible"), 150);
        let whole = world.mechs[0].armor;
        for tick in 0..60 {
            world.mechs[0].heat = heat;
            let shoots = if tick == 1 { Buttons::RIGHT_HAND } else { Buttons::default() };
            world.step(&[STILL, Input { yaw: 0x8000, buttons: shoots, ..STILL }]);
        }
        (whole - world.mechs[0].armor).to_num::<f64>()
    };
    let (cool, hot) = (costs(Fp::ZERO), costs(Fp::lit("0.9")));
    assert!(cool > 0.0 && (hot / cool - 1.135).abs() < 0.015, "{cool} {hot}");
}

/// From full speed over the ground to a standstill: how far, and how high a jump right out of it goes.
fn stop_and_jump(made: Loadout) -> (f64, f64) {
    let mut world = facing(made, 1_500);
    run(&mut world, Input { move_right: 127, ..STILL }, 240);
    let from = world.mechs[0].position;
    while fast(&world) > 1.0 {
        run(&mut world, STILL, 1);
    }
    let far = (world.mechs[0].position - from).length().to_num();
    let mut top = 0.0_f64;
    for tick in 0..120 {
        run(&mut world, Input { buttons: if tick == 0 { Buttons::JUMP } else { Buttons::default() }, ..STILL }, 1);
        top = top.max(world.mechs[0].position.y.to_num());
    }
    (far, top)
}

#[test]
fn air_brakes_stop_in_half_the_distance_and_spring_the_next_jump() {
    let (far, high) = stop_and_jump(Loadout::default());
    let (short, higher) = stop_and_jump(with(Slot::Legs, "buttress"));
    assert!(short < far * 0.52 && short > far * 0.35, "{short} instead of {far} m");
    assert!(higher > high * 1.5, "{higher} instead of {high} m");
    // From a standstill it is no better at it than others.
    let mut world = facing(with(Slot::Legs, "buttress"), 1_500);
    run(&mut world, Input { buttons: Buttons::JUMP, ..STILL }, 1);
    assert!(world.mechs[0].velocity.y < fp_int(38));
}

#[test]
fn air_brakes_leave_nothing_on_while_it_moves() {
    let mut world = facing(with(Slot::Legs, "buttress"), 1_500);
    let goes = Input { move_right: 127, ..STILL };
    run(&mut world, goes, 120);
    assert_eq!(world.mechs[0].moving.shed, Fp::ZERO);
    run(&mut world, STILL, 5);
    assert!(world.mechs[0].moving.shed > 0);
    run(&mut world, goes, 1);
    assert_eq!(world.mechs[0].moving.shed, Fp::ZERO);
}

/// How far it turns in the first second of its afterburner, asked to turn round.
fn turns(made: Loadout) -> f64 {
    let mut world = facing(made, 1_500);
    let burns = Input { buttons: Buttons::AFTERBURNER, ..STILL };
    while world.mechs[0].charge < Fp::ONE {
        run(&mut world, burns, 1);
    }
    run(&mut world, STILL, 1);
    assert!(world.mechs[0].burn_ticks > 0);
    let from = world.mechs[0].burn_yaw;
    run(&mut world, Input { yaw: 0x7000, ..STILL }, 60);
    f64::from(world.mechs[0].burn_yaw.wrapping_sub(from)) * 360.0 / 65_536.0
}

#[test]
fn fins_steer_the_afterburner_as_tightly_as_a_dash() {
    let (usual, finned) = (turns(Loadout::default()), turns(with(Slot::Engines, "thunderhead")));
    let dash: f64 = Tuning::default().dash_turn.to_num();
    assert!(finned > usual * 2.0 && (finned - dash).abs() < 10.0, "{finned} instead of {usual} degrees, a dash {dash}");
    let (own, usual) = (facing(with(Slot::Engines, "thunderhead"), 400).tuning_of(0), Tuning::default());
    assert!(own.heat_cool >= usual.heat_cool * 2 && own.boost_accel < usual.boost_accel && own.boost_spool > usual.boost_spool);
}

#[test]
fn nothing_moves_on_a_mech_without_such_parts() {
    let wall = Solid { min: Vec3Fp::ints(-60, 0, -900), max: Vec3Fp::ints(60, 80, -880) };
    let arena = Arena::new(fp_int(2_000), fp_int(2_000), vec![wall], [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -300), 0x8000)]);
    let mut world = World::with_loadouts(arena, Tuning::default(), &[Loadout::default(), with(Slot::Head, "ocelli")]);
    for input in [STILL, Input { move_right: 127, ..STILL }, STILL, Input { buttons: Buttons::QUICK_BOOST, ..STILL }] {
        run(&mut world, input, 60);
        assert!(world.mechs.iter().all(|mech| mech.moving == Moving::default() && !mech.loadout.moves()));
    }
    assert!(with(Slot::Head, "lookout").moves() && with(Slot::Arms, "stonemason").moves());
}
