//! Towers that are brought down on somebody, and bridges that are shot out from under them.
#![allow(clippy::float_arithmetic)]

use mech_sim::{Arena, Bot, Buttons, EventKind, Fate, Footing, Fp, Input, Loadout, Place, Slot, Tuning, Vec3Fp, World, fp_int};

/// Whoever shoots stands to the east of the slim tower, and the other one behind it.
const TOWER: usize = 0;
const BRIDGE: usize = 6;

fn world(gun: &str) -> World {
    let mut mech = Loadout::default();
    mech.set(Slot::RightHand, gun).unwrap();
    let tuning = Tuning { topple_on: Fp::ONE, ..Tuning::default() };
    World::with_loadouts(Arena::colony(), tuning, &[mech, Loadout::default()])
}

fn put(world: &mut World, first: (i32, i32), second: (i32, i32)) {
    for (index, (x, z)) in [first, second].into_iter().enumerate() {
        world.mechs[index].position = Vec3Fp::ints(x, 0, z);
    }
}

/// The first looks west, along -x, and holds these.
fn step(world: &mut World, buttons: Buttons) {
    let yaw = 0x4000;
    world.step(&[Input { yaw, buttons, ..Input::default() }, Input::default()]);
}

fn told(world: &World, wanted: impl Fn(&EventKind) -> bool) -> bool {
    world.events.iter().any(|event| wanted(&event.kind))
}

fn tower_ready() -> World {
    let mut world = world("solstice");
    put(&mut world, (200, 40), (40, 40));
    world
}

/// Fires until it comes down, and says after how many ticks.
fn bring_down(world: &mut World) -> u32 {
    (1..=1200)
        .find(|tick| {
            step(world, if tick % 240 < 230 { Buttons::RIGHT_HAND } else { Buttons::default() });
            told(world, |kind| matches!(kind, EventKind::LandmarkFalls { .. }))
        })
        .expect("it falls in the end")
}

#[test]
fn a_tower_cracks_and_then_falls_onto_whoever_hides_behind_it() {
    let mut world = tower_ready();
    let whole = world.arena.solids.len();
    bring_down(&mut world);
    let one = world.ruins.toppling[0].clone();
    assert_eq!((one.landmark, world.wear(TOWER).footing), (TOWER, Footing::Falls));
    assert!(world.ruins.holes.is_empty());
    assert_eq!(world.arena.solids.len(), whole - 1, "nothing stops a shot there any more");
    assert!(world.is_in_lane(1, &one.lane), "{:?}", one.lane);
    assert!((90..180).contains(&one.takes), "{}", one.takes);
    let armor = world.mechs[1].armor;
    assert_eq!(armor, world.tuning.armor_max);
    for _ in 1..one.takes {
        step(&mut world, Buttons::default());
    }
    step(&mut world, Buttons::default());
    assert!(told(&world, |kind| matches!(kind, EventKind::LandmarkFell { landmark: TOWER })));
    assert_eq!(world.mechs[1].armor, armor - world.tuning.topple_damage);
    assert!(world.mechs[1].stagger_ticks > 0);
    assert_eq!(world.wear(TOWER).footing, Footing::Lies);
    assert!(world.arena.solids.len() >= whole, "what is left of it lies there");
    // Nobody is stuck in that.
    for _ in 0..120 {
        step(&mut world, Buttons::default());
    }
    let at = world.mechs[1].position;
    assert!(world.solids().all(|solid| solid.max.y <= at.y || solid.min.y > at.y || !solid.under(at.flat(), fp_int(4))));
}

#[test]
fn it_cracks_half_way_there() {
    let mut world = tower_ready();
    let mut cracked = false;
    for tick in 0..1200 {
        step(&mut world, if tick % 240 < 230 { Buttons::RIGHT_HAND } else { Buttons::default() });
        cracked |= told(&world, |kind| matches!(kind, EventKind::LandmarkCracks { landmark: TOWER }));
        if told(&world, |kind| matches!(kind, EventKind::LandmarkFalls { .. })) {
            assert!(cracked);
            return;
        }
        assert_eq!(cracked, world.wear(TOWER).footing == Footing::Cracked);
    }
    panic!("it never fell");
}

#[test]
fn a_dash_to_the_side_gets_out_from_under_it_and_pays() {
    let mut world = tower_ready();
    world.tuning.nerve_on = Fp::ONE;
    bring_down(&mut world);
    let armor = world.mechs[1].armor;
    let nerve = world.mechs[1].nerve.charge;
    while !world.ruins.toppling.is_empty() {
        let left = world.ruins.toppling[0].left;
        let dash = Input { move_right: 127, buttons: Buttons::QUICK_BOOST, ..Input::default() };
        world.step(&[Input::default(), if left < 30 { Input { yaw: 0x4000, ..dash } } else { Input::default() }]);
    }
    assert!(world.mechs[1].armor > armor - world.tuning.topple_shock, "{}", world.mechs[1].armor);
    assert!(world.mechs[1].nerve.charge > nerve);
}

#[test]
fn it_swats_whoever_flies_in_its_way_but_not_whoever_is_over_it() {
    for (height, struck) in [(50, true), (150, false)] {
        let mut world = tower_ready();
        bring_down(&mut world);
        let armor = world.mechs[1].armor;
        let mut when = None;
        while !world.ruins.toppling.is_empty() {
            world.mechs[1].position = Vec3Fp::ints(60, height, 40);
            world.mechs[1].velocity = Vec3Fp::ZERO;
            step(&mut world, Buttons::default());
            if world.mechs[1].armor < armor && when.is_none() {
                when = world.ruins.toppling.first().map(|one| one.left);
            }
        }
        assert_eq!(when.is_some(), struck, "at {height} m");
        assert!(when.is_none_or(|left| left > 10), "well before it lands: {when:?}");
    }
}

#[test]
fn a_bridge_drops_with_whoever_is_on_it_onto_whoever_is_under_it() {
    let mut world = world("solstice");
    assert_eq!(world.arena.landmarks[BRIDGE].fate, Fate::Drops);
    // The leg at its east end is in front of the gun.
    put(&mut world, (-60, 150), (-280, 150));
    bring_down(&mut world);
    assert_eq!(world.ruins.toppling[0].landmark, BRIDGE);
    let armor = world.mechs[1].armor;
    let takes = world.ruins.toppling[0].takes;
    for _ in 0..takes {
        step(&mut world, Buttons::default());
    }
    // The fuel under it went up as well.
    assert!(world.mechs[1].armor <= armor - world.tuning.topple_damage);
    let deck = world.arena.landmarks[BRIDGE].blocks[0];
    assert!(!world.arena.solids.contains(&deck));
    assert!(world.arena.solids.iter().any(|solid| solid.min.y == 0 && solid.min.x == deck.min.x && solid.max.x == deck.max.x));
}

/// Draws the blade here, and strikes once. The mech is on its way then.
fn strike(world: &mut World, at: Vec3Fp, yaw: u16) {
    for tick in 0..60 {
        (world.mechs[0].position, world.mechs[0].velocity) = (at, Vec3Fp::ZERO);
        let buttons = if tick == 0 { Buttons::BLADE } else { Buttons::default() };
        world.step(&[Input { yaw, buttons, ..Input::default() }, Input::default()]);
    }
    world.step(&[Input { yaw, buttons: Buttons::SHOULDERS, ..Input::default() }, Input::default()]);
}

fn beside_the_tower(high: i32) -> World {
    let mut world = tower_ready();
    let block = world.arena.landmarks[TOWER].blocks[0];
    let at = Vec3Fp { x: block.max.x + fp_int(30), y: fp_int(high), z: block.middle().z };
    // Nobody is in front.
    world.mechs[1].position = Vec3Fp::ints(300, 0, 300);
    strike(&mut world, at, 0x4000);
    world
}

#[test]
fn a_blade_goes_all_along_a_tower_and_what_is_over_the_cut_comes_down() {
    for high in [0, 60] {
        let mut world = beside_the_tower(high);
        let whole = world.arena.landmarks[TOWER].clone();
        let block = whole.blocks[0];
        let count = world.arena.solids.len();
        let rip = world.rips(0).expect("it goes for the tower").clone();
        // From one edge of the wall to the other one.
        let [from, to] = rip.line;
        assert_eq!((from.x, to.x), (block.max.x, block.max.x));
        assert_eq!((from.z.min(to.z), from.z.max(to.z)), (block.min.z, block.max.z));
        let mut ran = 0;
        while let Some(rip) = world.rips(0) {
            let (runs, along) = (rip.runs(), rip.along(fp_int(rip.age().into())));
            if runs && along >= 0 && along <= (to - from).length() {
                ran += 1;
                let gap = world.mechs[0].position.x - block.max.x;
                assert!((gap - fp_int(16)).abs() <= 2, "a blade reaches it from {gap} m");
                assert_eq!(world.wear(TOWER).footing, Footing::Stands);
            }
            step(&mut world, Buttons::default());
            assert!(ran < 90);
        }
        assert!(ran > 8, "{ran}");
        assert!(told(&world, |kind| matches!(kind, EventKind::LandmarkFalls { landmark: TOWER, .. })));
        assert_eq!(world.wear(TOWER).cut, Some([from, to]));
        let height = world.wear(TOWER).stump().unwrap();
        assert!(height >= 12 && (height - fp_int(high)).abs() <= 14, "{height}");
        // The rest stands, and still stops shots.
        let stump = world.arena.solids.iter().find(|solid| solid.min == block.min && solid.max.x == block.max.x).copied();
        assert_eq!((stump.unwrap().max.y, world.arena.solids.len()), (height, count));
        let one = world.ruins.toppling[0].clone();
        assert_eq!((one.lane.foot, one.lane.long), (height, whole.height() - height));
        assert!(one.takes > 100, "{}", one.takes);
        world.mechs[1].position = Vec3Fp::ZERO.with_flat(one.lane.from + one.lane.way().scaled(one.lane.long / 2));
        let armor = world.mechs[1].armor;
        for _ in 0..one.takes {
            step(&mut world, Buttons::default());
        }
        assert_eq!(world.wear(TOWER).footing, Footing::Lies);
        assert_eq!(world.mechs[1].armor, armor - world.tuning.topple_damage);
        assert!(world.arena.solids.contains(&stump.unwrap()));
        assert!(world.arena.solids.len() > count, "what came down lies there");
    }
}

#[test]
fn a_dash_or_a_stagger_ends_it_and_the_tower_stands() {
    for dash in [true, false] {
        let mut world = beside_the_tower(0);
        while !world.rips(0).expect("it is on its way").runs() {
            step(&mut world, Buttons::default());
        }
        if !dash {
            world.mechs[0].stagger_ticks = 30;
        }
        step(&mut world, if dash { Buttons::QUICK_BOOST } else { Buttons::default() });
        step(&mut world, Buttons::default());
        assert!(world.rips(0).is_none(), "dash: {dash}");
        for _ in 0..120 {
            step(&mut world, Buttons::default());
        }
        assert_eq!(world.wear(TOWER).footing, Footing::Stands);
    }
}

#[test]
fn an_enemy_in_front_comes_before_a_tower() {
    let mut world = tower_ready();
    let block = world.arena.landmarks[TOWER].blocks[0];
    let at = Vec3Fp { x: block.max.x + fp_int(40), y: Fp::ZERO, z: block.middle().z };
    world.mechs[1].position = at - Vec3Fp::ints(22, 0, 0);
    strike(&mut world, at, 0x4000);
    assert!(world.rips(0).is_none() && world.mechs[0].blade.strike.is_some());
}

#[test]
fn a_blade_goes_across_a_bridge_where_it_strikes() {
    let mut world = world("solstice");
    let deck = world.arena.landmarks[BRIDGE].blocks[0];
    let at = Vec3Fp { x: deck.max.x - fp_int(60), y: deck.max.y, z: deck.max.z + fp_int(20) };
    world.mechs[1].position = Vec3Fp::ints(0, 0, 300);
    // It looks along -z, over the edge.
    strike(&mut world, at, 0);
    assert!(world.rips(0).is_some_and(|rip| rip.into.y < 0), "{:?}", world.rips(0));
    for _ in 0..200 {
        world.step(&[Input::default(), Input::default()]);
        if world.wear(BRIDGE).footing == Footing::Falls {
            break;
        }
    }
    let [from, to] = world.wear(BRIDGE).cut.expect("it was cut");
    assert!((from.x - at.x).abs() < 12 && from.x == to.x, "{from:?}");
    assert_eq!((from.z, to.z), (deck.max.z, deck.min.z));
    assert!(!world.arena.solids.contains(&deck));
}

/// From how many sides and heights each of them can be cut.
#[test]
fn a_blade_can_go_through_every_landmark() {
    let mut never = Vec::new();
    for place in Place::ALL {
        let whole = World::new(place.arena(), Tuning { topple_on: Fp::ONE, ..Tuning::default() }, 1);
        for (landmark, mark) in whole.arena.landmarks.iter().enumerate() {
            let block = mark.blocks[0];
            let size = block.max - block.min;
            let mut goes = Vec::new();
            for (yaw, x, z) in [(0u16, 0, 1), (0x4000, 1, 0), (0x8000, 0, -1), (0xC000, -1, 0)] {
                for high in [2, 30, 60, 90] {
                    let mut world = whole.clone();
                    let base = if mark.fate == Fate::Drops { block.max.y } else { block.min.y };
                    let off =
                        Vec3Fp { x: (size.x / 2 + fp_int(28)) * x, y: base + fp_int(high), z: (size.z / 2 + fp_int(28)) * z };
                    let at = off + Vec3Fp::ZERO.with_flat(block.middle().flat());
                    for tick in 0..40 {
                        (world.mechs[0].position, world.mechs[0].velocity) = (at, Vec3Fp::ZERO);
                        let buttons = if tick == 0 { Buttons::BLADE } else { Buttons::default() };
                        world.step(&[Input { yaw, buttons, ..Input::default() }]);
                    }
                    world.step(&[Input { yaw, buttons: Buttons::SHOULDERS, ..Input::default() }]);
                    if world.rips(0).is_some_and(|rip| rip.landmark == landmark) {
                        for _ in 0..200 {
                            world.step(&[Input { yaw, ..Input::default() }]);
                        }
                        assert!(world.wear(landmark).cut.is_some(), "{} {landmark}", place.name());
                        goes.push((yaw >> 14, high));
                    }
                }
            }
            println!("{} {landmark} {:?}: {goes:?}", place.name(), mark.fate);
            if goes.is_empty() {
                never.push((place.name(), landmark));
            }
        }
    }
    assert!(never.is_empty(), "{never:?}");
}

#[test]
fn whoever_is_thrown_into_a_tower_brings_it_down_with_them() {
    let mut world = tower_ready();
    let block = world.arena.landmarks[TOWER].blocks[0];
    world.tuning.grab_on = Fp::ONE;
    // Side by side on the way to it, at full speed.
    put(&mut world, (260, 40), (190, 40));
    let mut fell = false;
    for tick in 0..240 {
        let buttons = if tick < 60 { Buttons::AFTERBURNER } else { Buttons::default() };
        step(&mut world, buttons);
        fell |= told(&world, |kind| matches!(kind, EventKind::LandmarkFalls { landmark: TOWER, .. }));
    }
    assert!(fell && !world.arena.solids.contains(&block));
}

#[test]
fn every_landmark_has_room_to_fall_most_ways() {
    for place in Place::ALL {
        let arena = place.arena();
        let tuning = Tuning { topple_on: Fp::ONE, topple_bends: Fp::ZERO, ..Tuning::default() };
        let world = World::new(arena, tuning, 2);
        for (index, mark) in world.arena.landmarks.iter().enumerate().filter(|(_, mark)| mark.fate == Fate::Topples) {
            let goes = (0..32u16).filter(|turn| {
                let yaw = turn * 0x800;
                world.would_fall(0, index, mech_sim::mech::forward(yaw)).yaw == yaw
            });
            let goes = goes.count();
            println!("{} {index}: {:?}, {goes} of 32 ways", place.name(), mark.blocks[0].middle().flat());
            assert!(goes >= 15, "{} {index}: only {goes}", place.name());
        }
    }
}

/// Whoever stays in the lane that is shown is hit, wherever that is.
#[test]
fn every_landmark_strikes_whoever_stays_in_its_lane() {
    let mut missed = Vec::new();
    let mut struck = 0;
    for place in Place::ALL {
        let whole = World::new(place.arena(), Tuning { topple_on: Fp::ONE, ..Tuning::default() }, 2);
        for landmark in 0..whole.arena.landmarks.len() {
            for turn in 0..8u16 {
                let mut world = whole.clone();
                let lane = world.would_fall(0, landmark, mech_sim::mech::forward(turn * 0x2000));
                let at = lane.from + lane.way().scaled(lane.long * 3 / 5);
                world.mechs[1].position = Vec3Fp::up(lane.low).with_flat(at);
                // Somewhere in the clouds, or beside what holds it up.
                for _ in 0..30 {
                    step(&mut world, Buttons::default());
                }
                // It bends toward somebody nearly in its way.
                let lane = world.would_fall(0, landmark, mech_sim::mech::forward(turn * 0x2000));
                if !world.is_in_lane(1, &lane) || !world.mechs[1].grounded {
                    continue;
                }
                let armor = world.mechs[1].armor;
                world.fell(0, landmark, mech_sim::mech::forward(turn * 0x2000));
                for _ in 0..300 {
                    step(&mut world, Buttons::default());
                }
                struck += 1;
                if world.mechs[1].armor > armor - world.tuning.topple_damage / 2 {
                    missed.push(format!("{} {landmark} {turn}: {:?} {lane:?}", place.name(), world.mechs[1].position));
                }
            }
        }
    }
    println!("{struck} struck");
    assert!(
        missed.is_empty() && struck > 200,
        "{struck}, but not {}: {:#?}",
        missed.len(),
        missed.iter().take(8).collect::<Vec<_>>()
    );
}

#[test]
fn with_the_switch_off_nothing_changes_and_two_worlds_with_it_on_agree() {
    let run = |on: bool, zeroed: bool| {
        let mut world = world("epitaph");
        world.tuning.topple_on = if on { Fp::ONE } else { Fp::ZERO };
        if zeroed {
            world.tuning.topple_armor = fp_int(777);
        }
        let mut bots = [Bot::new(3, 0), Bot::new(4, 0)];
        for _ in 0..7200 {
            let inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
            world.step(&inputs);
        }
        world.checksum()
    };
    assert_eq!(run(true, false), run(true, false));
    assert_eq!(run(false, false), run(false, true));
}

/// `cargo test --release -p mech-sim --test places topple::how_often -- --ignored --nocapture`
#[test]
#[ignore = "it measures"]
fn how_often() {
    use mech_sim::Level;
    const FIGHTS: u32 = 48;
    const TICKS: u32 = 3 * 3600;
    let places = std::env::var("ARENA").map_or(vec![Place::Colony], |name| vec![Place::named(&name).expect("an arena")]);
    println!("a minute of a duel: cracked, felled, crushed, beside it; destroyed player and bot; us a tick");
    for place in places {
        for level in [Level::Easy, Level::Normal, Level::Hard] {
            for on in [false, true] {
                let one = |seed: u32| {
                    let tuning = Tuning {
                        topple_on: if on { Fp::ONE } else { Fp::ZERO },
                        nerve_on: Fp::ONE,
                        grab_on: Fp::ONE,
                        ..Tuning::default()
                    };
                    let mut world = World::new(place.arena(), tuning, 2);
                    world.set_level(1, level);
                    let mut bots = [Bot::new(seed * 2 + 1, 0), Bot::new(seed * 2 + 2, 0)];
                    let mut found = [0.0f64; 7];
                    #[allow(clippy::disallowed_types, clippy::disallowed_methods)]
                    let from = std::time::Instant::now();
                    for tick in 0..TICKS {
                        let inputs: Vec<_> = bots.iter_mut().enumerate().map(|(index, bot)| bot.think(&world, index)).collect();
                        world.step(&inputs);
                        // A new skyline every three minutes, as in a duel that somebody wins.
                        let _ = tick;
                        for event in &world.events {
                            match event.kind {
                                EventKind::LandmarkCracks { .. } => found[0] += 1.0,
                                EventKind::LandmarkFalls { .. } => found[1] += 1.0,
                                EventKind::Blasted { damage, .. } if damage == tuning.topple_damage => found[2] += 1.0,
                                EventKind::Destroyed { .. } => found[4 + event.mech] += 1.0,
                                _ => {}
                            }
                        }
                    }
                    found[6] = from.elapsed().as_secs_f64() * 1e6 / f64::from(TICKS) * 3.0;
                    found
                };
                let all: Vec<[f64; 7]> = std::thread::scope(|scope| {
                    let runs: Vec<_> = (0..4)
                        .map(|part| scope.spawn(move || (0..FIGHTS / 4).map(|seed| one(seed * 4 + part)).collect::<Vec<_>>()))
                        .collect();
                    runs.into_iter().flat_map(|run| run.join().unwrap()).collect()
                });
                let mean = |index: usize| all.iter().map(|found| found[index]).sum::<f64>() / f64::from(FIGHTS) / 3.0;
                println!(
                    "{:>9} {level:?} {}: {:.2} {:.2} {:.2}; {:.3} {:.3}; {:.0}",
                    place.name(),
                    if on { "on " } else { "off" },
                    mean(0),
                    mean(1),
                    mean(2),
                    mean(4),
                    mean(5),
                    mean(6)
                );
            }
        }
    }
}
