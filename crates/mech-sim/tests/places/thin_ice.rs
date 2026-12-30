//! Thin ice and the crevasses under it, checked by playing them headless.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Bot, Buttons, EventKind, Fp, Input, Place, PropKind, Tuning, Vec3Fp, World, fp_int};

fn glacier() -> World {
    World::new(Place::Glacier.arena(), Tuning::default(), 2)
}

/// A mech at this place on the ground, looking along -z.
fn put(world: &mut World, x: i32, z: i32) {
    let mech = &mut world.mechs[0];
    mech.position = Vec3Fp::ints(x, 0, z);
    mech.grounded = true;
}

/// The plate over a place, if it still lies there.
fn plate(world: &World, x: i32, z: i32) -> Option<usize> {
    let at = Vec3Fp::ints(x, 0, z).flat();
    let props = world.arena.props().iter().enumerate();
    let mut plates = props.filter(|(_, prop)| prop.kind == PropKind::Crust && prop.solid.nearest(at) == at);
    plates.find(|(index, _)| !world.props[*index].broken).map(|(index, _)| index)
}

fn step(world: &mut World, input: Input) {
    world.step(&[input, Input { yaw: 0x8000, ..Input::default() }]);
}

fn ahead(yaw: u16) -> Input {
    Input { move_forward: 127, yaw, ..Input::default() }
}

/// The middle of a plate on the lake, away from its edges.
const LAKE: (i32, i32) = (-300, 170);
/// A quarter turn to the right is +x.
const EAST: u16 = 0xC000;

/// It has to be fair: more than a second and a half, with cracks to hear all the way.
#[test]
fn standing_on_thin_ice_breaks_it_after_a_warning() {
    let mut world = glacier();
    let (x, z) = LAKE;
    put(&mut world, x, z);
    let under = plate(&world, x, z).unwrap();
    let mut cracks = Vec::new();
    let mut broke = None;
    for tick in 0..240 {
        step(&mut world, Input::default());
        if tick == 50 {
            let worn = world.thin_ice_under(0).expect("it stands on it");
            assert!(worn > Fp::lit("0.45") && worn < Fp::lit("0.55"), "{worn}");
        }
        for event in &world.events {
            match event.kind {
                EventKind::PropHit { prop, .. } if prop == under => cracks.push(tick),
                EventKind::PropBroken { prop, .. } if prop == under => broke = Some(tick),
                _ => {}
            }
        }
    }
    let broke = broke.expect("it holds for ever");
    assert!((95..=110).contains(&broke), "it broke after {broke} ticks");
    assert_eq!(cracks.len(), 4, "one at the first step and one at each quarter: {cracks:?}");
    assert!(cracks[0] == 0 && cracks[1] < 30 && cracks[3] < broke - 20, "{cracks:?}");
    assert_eq!(world.mechs[0].position.y, world.arena.floor, "it should lie at the bottom");
    assert_eq!(world.mechs[0].armor, world.tuning.armor_max, "a fall hurts nobody");
}

#[test]
fn boosting_across_the_lake_is_safe_the_first_time() {
    let mut world = glacier();
    put(&mut world, -460, 210);
    for _ in 0..260 {
        step(&mut world, ahead(EAST));
        assert_eq!(world.mechs[0].position.y, 0, "it fell in at {}", world.mechs[0].position.x);
    }
    assert!(world.mechs[0].position.x > -230, "it only got to {}", world.mechs[0].position.x);
}

/// With one foot on what holds, a mech weighs on nothing.
#[test]
fn firm_ground_at_the_edge_bears_a_mech() {
    let mut world = glacier();
    put(&mut world, -442, 170);
    (0..300).for_each(|_| step(&mut world, Input::default()));
    assert_eq!((world.mechs[0].position.y, world.thin_ice_under(0)), (Fp::ZERO, None));
    assert!(world.props.iter().all(|prop| prop.damage == 0 && !prop.broken));
}

/// From anywhere at the bottom, on a full tank and with nothing but the climb.
#[test]
fn a_mech_climbs_out_of_every_crevasse_and_up_through_thin_ice() {
    let arena = Place::Glacier.arena();
    let mut tried = 0;
    for (x, z) in (-24..=24).flat_map(|x| (-24..=24).map(move |z| (x * 40 + 5, z * 40 + 5))) {
        if arena.ground_at(Vec3Fp::ints(x, 0, z).flat()) == 0 {
            continue;
        }
        tried += 1;
        let mut world = glacier();
        world.mechs[0].position = Vec3Fp::ints(x, arena.floor.to_num(), z);
        world.mechs[0].grounded = true;
        let climb = |tick: u32| Input { buttons: if tick > 0 { Buttons::JUMP } else { Buttons::default() }, ..Input::default() };
        let mut out = false;
        for tick in 0..240 {
            step(&mut world, climb(tick));
            out |= world.mechs[0].position.y > 3;
        }
        // Only a bridge stops it, and there it has to go to one side first.
        let at = Vec3Fp::ints(x, 0, z).flat();
        let bridge = |solid: &&mech_sim::Solid| solid.max.y == 0 && solid.min.y > arena.floor && solid.under(at, fp_int(4));
        assert!(out || arena.solids.iter().any(|solid| bridge(&solid)), "stuck at {x}, {z}");
    }
    assert!(tried > 60, "only {tried} places at the bottom");
}

#[test]
fn a_plate_that_breaks_weakens_the_ones_beside_it_and_enough_of_them_take_the_rest_along() {
    let mut world = glacier();
    let (x, z) = LAKE;
    let (under, beside) = (plate(&world, x, z).unwrap(), plate(&world, x + 40, z).unwrap());
    put(&mut world, x, z);
    while !world.props[under].broken {
        step(&mut world, Input::default());
    }
    let share = (world.props[beside].damage / world.tuning.crust_armor).to_num::<f32>();
    assert!((share - 0.3).abs() < 0.02, "{share}");
    // The fuel out on the lake takes a good part of it along.
    let mut world = glacier();
    let tank = world.arena.props().iter().position(|prop| prop.kind == PropKind::Tank && prop.solid.min.x == -389).unwrap();
    let at = world.arena.props()[tank].solid.middle();
    let whole = |world: &World| {
        let props = world.arena.props().iter().zip(&world.props);
        props.filter(|(prop, state)| prop.kind == PropKind::Crust && !state.broken).count()
    };
    let before = whole(&world);
    world.mechs[0].position = at.with_flat(at.flat()) + Vec3Fp::ints(0, 2, 60);
    let mut last = 0;
    for tick in 0..400 {
        // Shoots at the tank, straight ahead.
        step(&mut world, Input { buttons: Buttons::RIGHT_HAND, ..Input::default() });
        if world.events.iter().any(|event| matches!(event.kind, EventKind::PropBroken { .. })) {
            last = tick;
        }
    }
    let went = before - whole(&world);
    assert!((3..=20).contains(&went), "{went} plates went");
    assert!(last > 20, "all at once");
}

#[test]
fn a_hard_landing_goes_straight_through() {
    let mut world = glacier();
    let (x, z) = LAKE;
    world.mechs[0].position = Vec3Fp::ints(x, 90, z);
    world.mechs[0].velocity = Vec3Fp::up(-world.tuning.crust_smash);
    world.mechs[0].grounded = false;
    let under = plate(&world, x, z).unwrap();
    (0..75).for_each(|_| step(&mut world, Input::default()));
    assert!(world.props[under].broken && world.mechs[0].position.y < -10);
    // From a jump it only cracks.
    let mut world = glacier();
    put(&mut world, x, z);
    step(&mut world, Input { buttons: Buttons::JUMP, ..Input::default() });
    while !world.mechs[0].grounded {
        step(&mut world, Input::default());
    }
    let share = world.props[under].damage / world.tuning.crust_armor;
    assert!(share > Fp::lit("0.15") && share < Fp::lit("0.55"), "{share}");
}

/// The same start and the same inputs reach the same end on every machine.
#[test]
fn a_fight_on_the_glacier_reaches_the_known_checksum() {
    let mut world = glacier();
    let mut bots = [Bot::new(1, 0), Bot::new(2, 0x8000)];
    for _ in 0..7_200 {
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
    }
    assert_eq!(format!("{:016x}", world.checksum()), "f0bd999ed458fdf2");
}

/// How often bots end up down in a crevasse, for how long, and how much ice is left. To tune by:
/// `cargo test --release -p mech-sim --test places thin_ice:: -- --ignored --nocapture`
#[test]
#[ignore = "prints what a fight does to the ice, to tune by"]
fn ice_table() {
    for seed in 0..6_u32 {
        let mut world = glacier();
        let mut bots = [Bot::new(seed * 2 + 1, 0), Bot::new(seed * 2 + 2, 0x8000)];
        let (mut falls, mut below, mut longest, mut now) = (0, 0, 0, [0_u32; 2]);
        for _ in 0..10_800 {
            let inputs = [0, 1].map(|index| bots[index].think(&world, index));
            world.step(&inputs);
            for (mech, now) in world.mechs.iter().zip(&mut now) {
                let down = mech.position.y < -20 && mech.alive();
                falls += u32::from(down && *now == 0);
                *now = if down { *now + 1 } else { 0 };
                below += u32::from(down);
                longest = longest.max(*now);
            }
        }
        let plates = || world.arena.props().iter().zip(&world.props).filter(|(prop, _)| prop.kind == PropKind::Crust);
        println!(
            "seed {seed}: {falls} falls, {}% of the time below, at most {:.1} s; {} of {} plates left; {} kills",
            below / 216,
            f64::from(longest) / 60.0,
            plates().filter(|(_, state)| !state.broken).count(),
            plates().count(),
            world.mechs.iter().map(|mech| mech.kills).sum::<u16>(),
        );
    }
}
