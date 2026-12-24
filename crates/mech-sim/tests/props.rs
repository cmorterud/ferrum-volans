//! What breaks, what breaks it and what comes of that, checked by playing it headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Bot, Buttons, EventKind, Fp, Input, Mech, Prop, PropKind, Solid, Tuning, Vec3Fp, World, fp_int};

/// A prop by its middle on the ground, its size and the height of its underside.
fn prop(kind: PropKind, at: (i32, i32), size: (i32, i32, i32), bottom: i32) -> Prop {
    let ((x, z), (wide, tall, deep)) = (at, size);
    let min = Vec3Fp::ints(x - wide / 2, bottom, z - deep / 2);
    Prop { kind, solid: Solid { min, max: Vec3Fp::ints(x + wide / 2, bottom + tall, z + deep / 2) } }
}

fn cargo(z: i32, bottom: i32) -> Prop {
    prop(PropKind::Cargo, (0, z), (16, 8, 8), bottom)
}

/// One mech at the middle facing -z, one 300 m ahead of it, and these on open ground.
fn yard(props: Vec<Prop>) -> World {
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -300), 0x8000)];
    World::new(Arena::new(fp_int(1_000), fp_int(450), Vec::new(), spawns).with_props(props), Tuning::default(), 2)
}

fn forward(buttons: Buttons) -> Input {
    Input { move_forward: 127, buttons, ..Input::default() }
}

/// Steps with the first mech doing `input`, and says which props broke in which tick.
fn run(world: &mut World, ticks: u32, mut input: impl FnMut(u32) -> Input) -> Vec<(u32, usize)> {
    let mut broken = Vec::new();
    for tick in 0..ticks {
        world.step(&[input(tick), Input { yaw: 0x8000, ..Input::default() }]);
        for event in &world.events {
            if let EventKind::PropBroken { prop, .. } = event.kind {
                broken.push((tick, prop));
            }
        }
    }
    broken
}

#[test]
fn a_boosting_mech_goes_through_a_container_and_a_walking_one_does_not() {
    let mut world = yard(vec![cargo(-100, 0)]);
    let mut slowest = Fp::MAX;
    let broken = run(&mut world, 150, |_| forward(Buttons::default()));
    assert_eq!(broken.len(), 1);
    assert!(world.mechs[0].position.z < -110);

    let mut world = yard(vec![cargo(-100, 0)]);
    for _ in 0..150 {
        world.step(&[forward(Buttons::default()), Input::default()]);
        if world.props[0].broken {
            slowest = slowest.min(-world.mechs[0].velocity.z);
        }
    }
    let top = world.tuning.boost_speed;
    assert!(slowest > top - top / 10, "slowed to {slowest}");

    let mut world = yard(vec![cargo(-40, 0)]);
    let broken = run(&mut world, 300, |tick| forward(if tick == 0 { Buttons::BOOST } else { Buttons::default() }));
    assert!(broken.is_empty() && world.mechs[0].position.z == -32, "at {}", world.mechs[0].position.z);
}

#[test]
fn a_low_wall_stops_a_boost_but_not_an_afterburner() {
    let wall = || prop(PropKind::Barrier, (0, -100), (24, 9, 4), 0);
    let mut world = yard(vec![wall()]);
    assert!(run(&mut world, 200, |_| forward(Buttons::default())).is_empty());
    assert_eq!(world.mechs[0].position.z, -94);

    let mut world = yard(vec![wall()]);
    let launch = |tick| forward(if tick < 60 { Buttons::AFTERBURNER } else { Buttons::default() });
    assert_eq!(run(&mut world, 120, launch).len(), 1);
    assert!(world.mechs[0].burn_ticks > 0, "the burn goes on");
}

#[test]
fn a_bolt_goes_through_a_container_and_hits_what_is_behind_it() {
    let shoot = |props| {
        let mut world = yard(props);
        world.tuning.lock_range = fp_int(50);
        let at_the_middle = |tick| Input {
            pitch: -0x0170,
            buttons: if tick == 0 { Buttons::RIGHT_HAND } else { Buttons::default() },
            ..Input::default()
        };
        let broken = run(&mut world, 60, at_the_middle).len();
        (broken, world.mechs[1].armor < world.tuning.armor_max)
    };
    assert_eq!(shoot(vec![]), (0, true));
    assert_eq!(shoot(vec![cargo(-200, 0), cargo(-200, 8), cargo(-220, 8)]), (2, true));
    let wall = |z| prop(PropKind::Barrier, (0, z), (24, 30, 4), 0);
    assert_eq!(shoot(vec![wall(-200)]), (0, false), "a wall takes more than one");
}

#[test]
fn a_stack_comes_down_with_whoever_stands_on_it() {
    let mut world = yard(vec![cargo(-200, 0), cargo(-200, 8), cargo(-200, 16), cargo(-216, 8)]);
    world.mechs[0] = Mech::new(Vec3Fp::ints(0, 24, -200), 0, &world.tuning);
    run(&mut world, 5, |_| Input::default());
    assert_eq!(world.mechs[0].position.y, 24);
    world.props[0].damage = world.tuning.cargo_armor - Fp::ONE;
    // Something small lands beside the lowest one.
    world.projectiles = vec![missile(Vec3Fp::ints(12, 2, -200), Vec3Fp::ints(-250, 0, 0))];
    let broken = run(&mut world, 90, |_| Input::default());
    assert_eq!(broken.iter().map(|(_, prop)| *prop).collect::<Vec<_>>(), [0, 1, 2], "and not the one next to it");
    assert!(world.mechs[0].grounded && world.mechs[0].position.y == 0);
}

fn missile(position: Vec3Fp, velocity: Vec3Fp) -> mech_sim::Projectile {
    let weapon = mech_sim::Weapon::Missile;
    mech_sim::Projectile {
        id: 9_000,
        weapon,
        mount: 1,
        owner: 1,
        target: None,
        decoy: None,
        fuse: 0,
        committed: false,
        position,
        velocity,
        age: 100,
        power: Fp::ZERO,
        passed: 0,
        upright: false,
        off: Vec3Fp::ZERO,
    }
}

#[test]
fn a_fall_onto_a_container_crushes_it_and_a_hop_does_not() {
    let mut world = yard(vec![cargo(0, 0)]);
    world.mechs[0] = Mech::new(Vec3Fp::ints(0, 8, 0), 0, &world.tuning);
    // On its legs alone. The thrusters throw it high enough to come down hard.
    world.mechs[0].vault_rest = 300;
    let hop = |tick| Input { buttons: if tick < 3 { Buttons::JUMP } else { Buttons::default() }, ..Input::default() };
    assert!(run(&mut world, 120, hop).is_empty());
    assert!(world.mechs[0].grounded && world.mechs[0].position.y == 8);

    world.mechs[0] = Mech::new(Vec3Fp::ints(0, 60, 0), 0, &world.tuning);
    assert_eq!(run(&mut world, 120, |_| Input::default()).len(), 1);
    assert!(world.mechs[0].grounded && world.mechs[0].position.y == 0);
}

/// Which props a drawn blade's strike takes down in a second and a half, and whether each was cut.
fn strike(world: &mut World, with: Buttons) -> Vec<(usize, bool)> {
    let mut told = Vec::new();
    let mut press = |world: &mut World, buttons, ticks| {
        for tick in 0..ticks {
            let buttons = if tick == 0 { buttons } else { Buttons::default() };
            world.step(&[Input { buttons, ..Input::default() }, Input { yaw: 0x8000, ..Input::default() }]);
            told.extend(world.events.iter().filter_map(|event| match event.kind {
                EventKind::PropBroken { prop, cut, .. } => Some((prop, cut)),
                _ => None,
            }));
        }
    };
    press(world, Buttons::BLADE, 60);
    assert!(world.mechs[0].blade.lit());
    press(world, with, 90);
    told
}

#[test]
fn a_blade_cuts_what_it_reaches_and_what_stood_on_it_comes_down() {
    let mast = |at| prop(PropKind::Mast, at, (4, 60, 4), 0);
    let low = |z| prop(PropKind::Barrier, (0, z), (24, 9, 4), 0);
    // A stack in front of the mech, a mast beside it, and one each behind it and out of reach.
    let mut world = yard(vec![cargo(-20, 0), cargo(-20, 8), mast((18, -14)), mast((0, 18)), mast((0, -90))]);
    assert_eq!(strike(&mut world, Buttons::SHOULDERS), [(0, true), (1, true), (2, true)]);

    // One strike goes through a wall that takes two bolts.
    assert_eq!(strike(&mut yard(vec![low(-20)]), Buttons::SHOULDERS), [(0, true)]);
}

#[test]
fn a_lunge_cuts_its_way_through_and_fuel_blows_up_instead() {
    let mut world = yard(vec![prop(PropKind::Barrier, (0, -60), (24, 9, 4), 0), cargo(-90, 0)]);
    assert_eq!(strike(&mut world, Buttons::RIGHT_HAND), [(0, true), (1, true)]);
    assert!(world.mechs[0].position.z < -95, "stopped at {}", world.mechs[0].position.z);

    let mut world = yard(vec![prop(PropKind::Tank, (0, -24), (10, 10, 10), 0)]);
    assert_eq!(strike(&mut world, Buttons::SHOULDERS), [(0, false)]);
    assert!(world.mechs[0].armor < world.tuning.armor_max, "too close to an explosion");
}

#[test]
fn only_a_blade_brings_down_a_spar_and_what_lies_on_it() {
    let spars = || vec![prop(PropKind::Spar, (0, -24), (6, 78, 14), 0), prop(PropKind::Spar, (0, -50), (6, 12, 80), 78)];
    let mut world = yard(spars());
    // Neither a mech at full speed nor everything that it shoots.
    assert!(run(&mut world, 60, |tick| forward(if tick < 40 { Buttons::BOOST } else { Buttons::QUICK_BOOST })).is_empty());
    let guns = Input { buttons: Buttons::LEFT_HAND.with(Buttons::RIGHT_HAND).with(Buttons::SHOULDERS), ..Input::default() };
    assert!(run(&mut world, 900, |_| guns).is_empty());
    assert!(world.mechs[0].position.z > -17, "went through to {}", world.mechs[0].position.z);

    assert_eq!(strike(&mut yard(spars()), Buttons::SHOULDERS), [(0, true), (1, true)]);
    assert_eq!(strike(&mut yard(spars()), Buttons::RIGHT_HAND), [(0, true), (1, true)]);
}

#[test]
fn one_tank_sets_off_the_next_and_burns_whoever_did_it() {
    let tank = |z| prop(PropKind::Tank, (0, z), (10, 14, 10), 0);
    let mut world = yard(vec![tank(-60), tank(-85), tank(-110), cargo(-130, 0), tank(-250)]);
    let broken = run(&mut world, 90, |_| forward(Buttons::default()));
    let order: Vec<usize> = broken.iter().map(|(_, prop)| *prop).collect();
    assert_eq!(order[..4], [0, 1, 2, 3], "{broken:?}");
    assert!(!order.contains(&4), "too far off");
    let when: Vec<u32> = broken.iter().map(|(tick, _)| *tick).collect();
    assert!(when[1] > when[0] && when[2] > when[1], "one after another: {broken:?}");
    assert!(world.mechs[0].armor < world.tuning.armor_max);

    // It can be what finishes a mech, and then nobody scores.
    let mut world = yard(vec![tank(-30)]);
    world.mechs[0].armor = Fp::ONE;
    let quick = |tick| forward(if tick == 0 { Buttons::QUICK_BOOST } else { Buttons::default() });
    run(&mut world, 40, quick);
    assert!(!world.mechs[0].alive());
    assert_eq!((world.mechs[0].kills, world.mechs[1].kills), (0, 0));
}

#[test]
fn a_stack_hides_a_mech_until_it_is_gone() {
    let mut world = yard(vec![cargo(-150, 0), cargo(-150, 8)]);
    run(&mut world, 120, |_| Input::default());
    assert!(!world.mechs[0].locked);
    world.props[1].broken = true;
    run(&mut world, 60, |_| Input::default());
    assert!(world.mechs[0].locked);
}

#[test]
#[ignore = "prints what a fight breaks, to tune by"]
fn breakage_table() {
    for seed in 1..7 {
        let mut world = World::new(Arena::colony(), Tuning::default(), 2);
        let mut bots = [Bot::new(seed, 0), Bot::new(seed + 77, 0x8000)];
        let (mut broken, mut own_goals, mut burnt, mut kills) = ([0; 4], 0, 0.0, 0);
        for _ in 0..180 * 60 {
            let inputs = [0, 1].map(|index| bots[index].think(&world, index));
            world.step(&inputs);
            let tanks = world.events.iter().filter(|event| match event.kind {
                EventKind::PropBroken { prop, .. } => world.arena.props()[prop].kind == PropKind::Tank,
                _ => false,
            });
            let tanks = tanks.count();
            for event in &world.events {
                match event.kind {
                    EventKind::PropBroken { prop, .. } => broken[world.arena.props()[prop].kind as usize] += 1,
                    EventKind::Destroyed { by } if by == event.mech => own_goals += 1,
                    EventKind::Destroyed { .. } => kills += 1,
                    EventKind::Blasted { damage, .. } if tanks > 0 => burnt += damage.to_num::<f64>(),
                    _ => {}
                }
            }
        }
        println!("seed {seed}: cargo, tanks, masts, walls broken {broken:?} of {}, ", world.props.len());
        println!("    {kills} kills, {own_goals} of itself, {burnt:.0} damage from tanks");
    }
}
