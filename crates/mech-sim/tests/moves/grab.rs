//! Grabbing somebody on the afterburner, taking them through things, throwing them, and getting out of it.
#![allow(clippy::float_arithmetic)]

use mech_sim::{
    Arena, Bot, Buttons, EventKind, Fp, Hold, Input, Level, Loadout, Prop, PropKind, Solid, Tuning, Vec3Fp, World, fp_int,
};

fn on() -> Tuning {
    Tuning { grab_on: Fp::ONE, nerve_on: Fp::ONE, ..Tuning::default() }
}

/// The first looks down -z at the second, which looks back.
fn facing(far: i32, solids: Vec<Solid>, props: Vec<Prop>) -> World {
    let spawns = [(Vec3Fp::ZERO, 0), (Vec3Fp::ints(0, 0, -far), 0x8000)];
    World::new(Arena::new(fp_int(3_000), fp_int(1_000), solids, spawns).with_props(props), on(), 2)
}

fn still(yaw: u16) -> Input {
    Input { yaw, ..Input::default() }
}

fn with(buttons: Buttons, yaw: u16) -> Input {
    Input { buttons, ..still(yaw) }
}

fn across(z: i32, thick: i32, high: i32) -> Solid {
    Solid { min: Vec3Fp::ints(-60, 0, z - thick), max: Vec3Fp::ints(60, high, z) }
}

fn saw(world: &World, wanted: fn(&EventKind) -> bool) -> usize {
    world.events.iter().filter(|event| wanted(&event.kind)).count()
}

const LAUNCH: u32 = 56;

/// The first launches at the second and holds on to what it gets. Gives the world right after the grab.
fn grabbed(solids: Vec<Solid>, props: Vec<Prop>) -> World {
    let mut world = facing(200, solids, props);
    for tick in 0..200 {
        let mine = if tick < LAUNCH { with(Buttons::AFTERBURNER, 0) } else { still(0) };
        world.step(&[mine, still(0x8000)]);
        if world.mechs[0].grab.holds() == Some(1) {
            return world;
        }
    }
    panic!("nobody was grabbed");
}

/// Steps on with these inputs until something is seen, and says after how many ticks.
fn until(
    world: &mut World,
    most: u32,
    inputs: impl Fn(&World, u32) -> [Input; 2],
    wanted: fn(&EventKind) -> bool,
) -> Option<u32> {
    (0..most).find(|tick| {
        let now = inputs(world, *tick);
        world.step(&now);
        saw(world, wanted) > 0
    })
}

const HANDS_OFF: fn(&World, u32) -> [Input; 2] = |_, _| [still(0), still(0x8000)];

#[test]
fn a_launch_into_somebody_grabs_them_and_they_go_where_it_looks() {
    let mut world = grabbed(vec![], vec![]);
    assert_eq!(world.mechs[1].grab.hold, Hold::Held(0));
    assert!(world.mechs[1].armor < 2_400 && world.mechs[0].armor == 2_400, "a clean hit costs nothing");
    let from = world.mechs[1].position;
    for _ in 0..60 {
        world.step(&[Input { yaw: 0x4000, ..Input::default() }, still(0x8000)]);
    }
    let [mine, theirs] = [0, 1].map(|index| world.mechs[index].position);
    assert!((theirs - mine).length().to_num::<f32>() < 12.0, "still in its hands");
    // Round to the left, which is -x.
    assert!(theirs.x < from.x - fp_int(40) && theirs.z < from.z - fp_int(40), "{from:?} {theirs:?}");
    // And in the end it throws them by itself.
    assert!(until(&mut world, 200, HANDS_OFF, |kind| matches!(kind, EventKind::Threw { .. })).is_some());
    assert!(world.mechs[1].grab.thrown() && !world.mechs[0].grab.busy());
}

/// A launch let go right as it is full is the fastest there is: eleven meters in a tick.
#[test]
fn a_burst_never_flies_through_anybody() {
    for far in 285..315 {
        let mut world = facing(far, vec![], vec![]);
        let mut burst = false;
        let caught = (0..200).any(|tick| {
            world.step(&[if tick < LAUNCH { with(Buttons::AFTERBURNER, 0) } else { still(0) }, still(0x8000)]);
            burst |= saw(&world, |kind| *kind == EventKind::WellTimed) > 0;
            world.mechs[0].grab.holds().is_some()
        });
        assert!(burst && caught, "{far}");
    }
}

/// So whoever holds somebody can still get out of the way of a shot.
#[test]
fn a_dash_lets_go_of_them_and_goes_where_it_should() {
    let mut world = grabbed(vec![], vec![]);
    let from = world.mechs[0].position.x;
    let dash = |_: &World, tick| {
        let buttons = if tick == 10 { Buttons::QUICK_BOOST } else { Buttons::default() };
        [Input { move_right: 127, ..with(buttons, 0) }, still(0x8000)]
    };
    let threw = until(&mut world, 40, dash, |kind| matches!(kind, EventKind::Threw { .. }));
    assert!(threw.is_some_and(|tick| (10..16).contains(&tick)), "{threw:?}");
    for _ in 0..15 {
        world.step(&dash(&world, 20));
    }
    assert!((world.mechs[0].position.x - from).abs() > fp_int(10), "{:?}", world.mechs[0].position);
}

#[test]
fn nobody_is_grabbed_without_a_launch_or_from_the_side_or_with_the_switch_off() {
    let grabs = |change: fn(&mut World), orders: fn(u32) -> Input| {
        let mut world = facing(200, vec![], vec![]);
        change(&mut world);
        let mut grabs = 0;
        for tick in 0..260 {
            world.step(&[orders(tick), still(0x8000)]);
            grabs += saw(&world, |kind| matches!(kind, EventKind::Grabbed { .. }));
        }
        grabs
    };
    let launch: fn(u32) -> Input = |tick| if tick < LAUNCH { with(Buttons::AFTERBURNER, 0) } else { still(0) };
    assert_eq!(grabs(|_| {}, launch), 1);
    assert_eq!(grabs(|world| world.tuning.grab_on = Fp::ZERO, launch), 0);
    assert_eq!(grabs(|world| world.mechs[1].position.x = fp_int(26), launch), 0, "it only brushed by");
    let ahead = Input { move_forward: 127, ..Input::default() };
    assert_eq!(grabs(|_| {}, |_| Input { move_forward: 127, ..Input::default() }), 0, "{ahead:?}");
    assert_eq!(grabs(|_| {}, |_| Input { buttons: Buttons::QUICK_BOOST, move_forward: 127, ..Input::default() }), 0);
    assert_eq!(grabs(|world| world.mechs[1].grab.rest = 400, launch), 0, "not again right after");
}

#[test]
fn a_dash_at_the_last_moment_slips_out_and_is_worth_a_near_miss() {
    for early in [4, 8] {
        let mut world = facing(200, vec![], vec![]);
        let mut slipped = 0;
        let mut dashed = false;
        for tick in 0..260 {
            let mine = if tick < LAUNCH { with(Buttons::AFTERBURNER, 0) } else { still(0) };
            let soon = world.grab_comes(1).is_some_and(|(_, left)| left < Fp::from_num(early) / 60);
            let theirs = Input {
                buttons: if soon && !dashed { Buttons::QUICK_BOOST } else { Buttons::default() },
                move_right: 127,
                ..still(0x8000)
            };
            // They only move as they dash.
            let theirs = if soon { theirs } else { still(0x8000) };
            dashed |= soon;
            world.step(&[mine, theirs]);
            slipped += saw(&world, |kind| matches!(kind, EventKind::Slipped { by: 0 }));
            assert!(!world.mechs[1].grab.busy() && !world.mechs[0].grab.busy());
        }
        assert_eq!(slipped, 1, "{early}");
        // Its engines may singe them as it goes by.
        assert!(world.mechs[1].armor > 2_360, "{}", world.mechs[1].armor);
        assert!(world.mechs[1].nerve.charge > 0 || early == 8);
    }
}

#[test]
fn a_dash_as_a_ring_shuts_breaks_free_and_hammering_never_does() {
    // They press once, so many ticks before the first ring is shut.
    let press = |early: i32| {
        let mut world = grabbed(vec![], vec![]);
        let mut pressed = false;
        let mut freed = None;
        for tick in 0..60 {
            let grip = world.grip(1);
            let now = !pressed && grip.is_some_and(|grip| grip.left <= early + 1);
            pressed |= now;
            let buttons = if now { Buttons::QUICK_BOOST } else { Buttons::default() };
            world.step(&[still(0), Input { move_right: 127, ..with(buttons, 0x8000) }]);
            if saw(&world, |kind| matches!(kind, EventKind::BrokeFree { from: 0 })) > 0 {
                freed = Some(tick);
                break;
            }
        }
        (freed.is_some(), world)
    };
    for early in [0, 5, -4] {
        let (free, mut world) = press(early);
        assert!(free, "{early}");
        assert!(world.mechs[0].stagger_ticks > 0 && world.mechs[1].stagger_ticks == 0);
        // And the dash goes off.
        let dash = until(
            &mut world,
            8,
            |_, _| [still(0), Input { move_right: 127, ..still(0x8000) }],
            |kind| matches!(kind, EventKind::QuickBoost { .. }),
        );
        assert!(dash.is_some());
    }
    assert!(!press(14).0 && !press(9).0);

    for gap in 2..8 {
        let mut world = grabbed(vec![], vec![]);
        let hammers = move |_: &World, tick: u32| {
            let buttons = if tick.is_multiple_of(gap) { Buttons::QUICK_BOOST } else { Buttons::default() };
            [still(0), with(buttons, 0x8000)]
        };
        let ended = until(&mut world, 200, hammers, |kind| matches!(kind, EventKind::BrokeFree { .. } | EventKind::Threw { .. }));
        assert!(ended.is_some() && saw(&world, |kind| matches!(kind, EventKind::Threw { .. })) == 1, "a press every {gap} ticks");
    }
}

#[test]
fn they_go_through_what_breaks_and_crash_into_what_does_not() {
    let crate_at =
        |z: i32| Prop { kind: PropKind::Cargo, solid: Solid { min: Vec3Fp::ints(-8, 0, z - 8), max: Vec3Fp::ints(8, 8, z) } };
    let low = Prop { kind: PropKind::Barrier, solid: Solid { min: Vec3Fp::ints(-12, 0, -424), max: Vec3Fp::ints(12, 9, -420) } };
    let mut world = grabbed(vec![across(-520, 30, 80)], vec![crate_at(-320), crate_at(-360), low]);
    let before = world.mechs[1].armor;
    let end = until(&mut world, 200, HANDS_OFF, |kind| matches!(kind, EventKind::Crashed { other: 1, .. }));
    assert!(end.is_some());
    assert!(world.props.iter().all(|prop| prop.broken));
    let lost = (before - world.mechs[1].armor).to_num::<f32>();
    assert!((500.0..700.0).contains(&lost), "{lost}");
    assert!(world.mechs[1].stagger_ticks > 30 && !world.mechs[0].grab.busy() && !world.mechs[1].grab.busy());
    let at = world.mechs[1].position.z;
    assert!(at > -520 && at < -505, "in front of the wall: {at}");
    assert!(world.mechs[0].armor == 2_400);
}

#[test]
fn a_building_that_breaks_is_gone_through_and_one_that_was_thrown_leaves_a_dent() {
    for throws in [false, true] {
        let mut world = grabbed(vec![across(-420, 40, 90)], vec![]);
        world.ruins.breaks = true;
        let orders = move |world: &World, _: u32| {
            let near = world.mechs[1].position.z < -330;
            [with(if throws && near { Buttons::RIGHT_HAND } else { Buttons::default() }, 0), still(0x8000)]
        };
        let end = until(&mut world, 240, orders, |kind| matches!(kind, EventKind::Crashed { .. } | EventKind::Threw { .. }));
        assert!(end.is_some());
        if throws {
            assert!(until(&mut world, 60, orders, |kind| matches!(kind, EventKind::Crashed { other: 1, .. })).is_some());
            assert_eq!(world.ruins.holes.len(), 1);
            assert!(world.mechs[1].position.z > -425);
        } else {
            assert!(world.mechs[1].position.z < -470, "out on the other side: {:?}", world.mechs[1].position);
            assert!(world.mechs[0].position.z < -460 && (1..=4).contains(&world.ruins.holes.len()));
        }
    }
}

#[test]
fn a_thrown_one_rights_itself_with_a_dash_but_not_at_once() {
    let throw = |world: &mut World| {
        // The burn may already be a few ticks old, so this has to be a new press.
        until(
            world,
            20,
            |_, tick| [with(if tick == 9 { Buttons::LEFT_HAND } else { Buttons::default() }, 0), still(0x8000)],
            |kind| matches!(kind, EventKind::Threw { .. }),
        )
        .expect("a throw")
    };
    let mut world = grabbed(vec![], vec![]);
    throw(&mut world);
    let hammers = |_: &World, tick: u32| {
        [still(0), with(if tick.is_multiple_of(4) { Buttons::QUICK_BOOST } else { Buttons::default() }, 0x8000)]
    };
    let righted = until(&mut world, 120, hammers, |kind| *kind == EventKind::Righted).expect("it gets up");
    assert!((22..30).contains(&righted), "{righted}");
    assert!(world.mechs[1].alive() && world.mechs[1].armor > 1_900);
}

#[test]
fn whoever_was_thrown_loses_armor_for_as_long_as_they_skid() {
    let mut world = grabbed(vec![], vec![]);
    // No trigger, or its gun would fire after them as well.
    assert!(until(&mut world, 200, HANDS_OFF, |kind| matches!(kind, EventKind::Threw { .. })).is_some());
    let (mut skids, first) = (0, world.mechs[1].armor);
    let mut left = first;
    while world.mechs[1].grab.thrown() {
        world.step(&HANDS_OFF(&world, 0));
        let grab = &world.mechs[1].grab;
        skids += u32::from(grab.scrapes);
        // The last of it may be what brings them to rest.
        assert!(world.mechs[1].armor == left || grab.scrapes || !grab.thrown(), "only the ground does that");
        left = world.mechs[1].armor;
    }
    assert!(skids > 20 && left < first - fp_int(25), "{skids} {first} {left}");
}

#[test]
fn somebody_who_comes_to_grab_is_told_of_in_time_for_any_dash() {
    // Aside and ahead, a moment after the word.
    for (right, ahead) in [(127, 0), (-127, 0), (0, 127)] {
        let mut world = facing(320, vec![], vec![]);
        let (mut told, mut heard) = (0, false);
        for tick in 0..260 {
            let mine = if tick < LAUNCH { with(Buttons::AFTERBURNER, 0) } else { still(0) };
            let threat = world.grab_threat(1);
            heard |= threat.is_some_and(|threat| !threat.committed && threat.way.z > 0);
            told += u32::from(told > 0 || threat.is_some_and(|threat| threat.committed));
            let dashes = (15..19).contains(&told);
            let theirs = Input { move_right: right, move_forward: ahead, ..with(Buttons::QUICK_BOOST, 0x8000) };
            world.step(&[mine, if dashes { theirs } else { still(0x8000) }]);
            assert!(!world.mechs[1].grab.busy(), "{right} {ahead}");
        }
        assert!(told > 0 && heard);
    }
}

#[test]
fn the_one_in_front_takes_the_blast_of_a_tank() {
    let tank = Prop { kind: PropKind::Tank, solid: Solid { min: Vec3Fp::ints(-5, 0, -330), max: Vec3Fp::ints(5, 14, -320) } };
    let mut world = grabbed(vec![], vec![tank]);
    let before = world.mechs[1].armor;
    for _ in 0..40 {
        world.step(&HANDS_OFF(&world, 0));
    }
    assert!(world.props[0].broken && world.mechs[0].grab.busy(), "and it doesn't end it");
    let [mine, theirs] = [fp_int(2_400) - world.mechs[0].armor, before - world.mechs[1].armor].map(|lost| lost.to_num::<f32>());
    assert!(mine > 0.0 && mine < theirs * 0.5, "{mine} {theirs}");
}

#[test]
fn neither_shoots_meanwhile_and_whoever_was_held_is_not_grabbed_again_right_away() {
    let mut world = grabbed(vec![], vec![]);
    let trigger = Buttons::SHOULDERS;
    for _ in 0..50 {
        world.step(&[still(0), with(trigger, 0x8000)]);
        assert_eq!(saw(&world, |kind| matches!(kind, EventKind::Launched { .. })), 0);
    }
    until(&mut world, 200, HANDS_OFF, |kind| matches!(kind, EventKind::Threw { .. })).unwrap();
    while world.mechs[1].grab.busy() {
        world.step(&HANDS_OFF(&world, 0));
    }
    assert!(world.mechs[1].grab.rest > 200);
}

#[test]
fn a_copy_of_a_fight_full_of_grabs_goes_the_same_way() {
    // Those on Easy dodge the least.
    let eager = Tuning { easy_grabs: fp_int(100), ..on() };
    let mut world = World::new(Arena::colony(), eager, 2);
    world.ruins.breaks = true;
    (0..2).for_each(|index| world.set_level(index, Level::Easy));
    let mut bots = [Bot::new(17, 0), Bot::new(18, 0x8000)];
    let (mut grabs, mut sums) = (0, Vec::new());
    let mut copies: Vec<(u32, World, [Bot; 2])> = Vec::new();
    for tick in 0..9_000 {
        if world.mechs.iter().any(|mech| mech.grab.busy())
            && copies.len() < 3
            && copies.last().is_none_or(|last| tick > last.0 + 300)
        {
            copies.push((tick, world.clone(), bots.clone()));
        }
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
        sums.push(world.checksum());
        grabs += saw(&world, |kind| matches!(kind, EventKind::Grabbed { .. }));
    }
    assert!(grabs > 1, "{grabs}");
    for (tick, mut copy, mut bots) in copies {
        for later in tick..tick + 200 {
            let inputs = [0, 1].map(|index| bots[index].think(&copy, index));
            copy.step(&inputs);
            assert_eq!(copy.checksum(), sums[later as usize]);
        }
    }
}

/// `cargo test --release -p mech-sim --test moves grab::table -- --ignored --nocapture`, with FIGHTS=96 and SET=name=value.
#[test]
#[ignore = "prints how often bots grab each other, and what comes of it, to tune by"]
fn table() {
    let fights: u32 = std::env::var("FIGHTS").map_or(48, |count| count.parse().unwrap());
    println!("a minute: level, on: destroyed by the player's stand-in, and the stand-in destroyed");
    for level in Level::ALL {
        for on_too in [false, true] {
            let mut found = [0.0_f64; 10];
            let run = move |seed: u32| {
                let mut tuning = Tuning { grab_on: if on_too { Fp::ONE } else { Fp::ZERO }, ..on() };
                for pair in std::env::var("SET").unwrap_or_default().split(',').filter(|pair| !pair.is_empty()) {
                    let (name, value) = pair.split_once('=').unwrap();
                    Tuning::param(name).unwrap().set(&mut tuning, value.parse().unwrap());
                }
                let mut world = World::with_loadouts(Arena::colony(), tuning, &[Loadout::default(); 2]);
                world.ruins.breaks = true;
                world.set_level(1, level);
                let mut bots = [Bot::new(seed, 0), Bot::new(seed + 77, 0x8000)];
                let mut found = [0.0_f64; 10];
                for _ in 0..7_200 {
                    let mut inputs = [0, 1].map(|index| bots[index].think(&world, index));
                    inputs[0].buttons = inputs[0].buttons.without(Buttons::LEFT_HAND);
                    world.step(&inputs);
                    for event in &world.events {
                        let column = match event.kind {
                            EventKind::Grabbed { .. } => 2 + event.mech,
                            EventKind::BrokeFree { .. } => 4 + event.mech,
                            EventKind::Slipped { .. } => 6 + event.mech,
                            EventKind::Crashed { .. } => 8,
                            EventKind::Smashed { heavy: true, .. } => 9,
                            _ => continue,
                        };
                        found[column] += 1.0;
                    }
                }
                (found[0], found[1]) = (f64::from(world.mechs[0].kills), f64::from(world.mechs[1].kills));
                found
            };
            let seeds: Vec<u32> = (0..fights).map(|seed| seed * 13 + 1).collect();
            for some in seeds.chunks(4) {
                let all: Vec<[f64; 10]> = std::thread::scope(|scope| {
                    let running: Vec<_> = some.iter().map(|seed| scope.spawn(move || run(*seed))).collect();
                    running.into_iter().map(|one| one.join().unwrap()).collect()
                });
                all.iter().for_each(|one| one.iter().zip(&mut found).for_each(|(one, sum)| *sum += one));
            }
            let minutes = f64::from(fights) * 2.0;
            let [won, lost, mine, theirs, free, freed, slips, slipped, crashes, holes] = found.map(|sum| sum / minutes);
            println!(
                "{:>6} {on_too:>5} won {won:.2} lost {lost:.2} | grabs {mine:.2} {theirs:.2}, broke free {free:.2} {freed:.2}, slipped {slips:.2} {slipped:.2}, crashes {crashes:.2}, buildings {holes:.2}",
                level.name()
            );
        }
    }
}
