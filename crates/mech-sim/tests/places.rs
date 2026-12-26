//! Every place has to be fair, free of traps, and somewhere the bots can fight.

use mech_sim::{
    Arena, Blow, Bot, Buttons, EventKind, Fp, Input, LANE_REACH, Lane, Place, Pour, Tuning, Vec2Fp, Vec3Fp, World, fp_int,
};

fn world(place: Place) -> World {
    World::new(place.arena(), Tuning::default(), 2)
}

/// Half a turn round the middle.
fn turned(at: Vec3Fp) -> Vec3Fp {
    at.with_flat(-at.flat())
}

#[test]
fn a_place_is_found_by_its_name() {
    for place in Place::ALL {
        assert_eq!(Place::named(place.name()), Some(place));
        assert_eq!(place.arena().place, place);
    }
    assert_eq!(Place::named("nowhere"), None);
}

#[test]
fn neither_side_starts_with_the_better_ground() {
    for place in Place::ALL {
        let arena = place.arena();
        for (index, solid) in arena.solids.iter().enumerate() {
            let twin = arena.solids.iter().position(|other| {
                other.max == turned(solid.min).with_flat(-solid.min.flat()) + Vec3Fp::up(solid.max.y - solid.min.y)
                    && other.min.flat() == -solid.max.flat()
            });
            let twin = twin.unwrap_or_else(|| panic!("{solid:?} in the {} has no twin", place.name()));
            assert_eq!(arena.stuff(index), arena.stuff(twin));
        }
        for vent in &arena.vents {
            assert!(arena.vents.iter().any(|other| other.at == -vent.at && other.first == vent.first), "{vent:?} has no twin");
        }
        for melt in &arena.melts {
            let twin = arena.melts.iter().find(|other| other.min == -melt.max && other.max == -melt.min);
            assert!(twin.is_some_and(|other| other.begins == melt.begins && other.level == melt.level), "{melt:?} has no twin");
        }
        if let Some(breach) = &arena.breach {
            assert_eq!(breach.at, Vec2Fp::ZERO, "it would be nearer to one side");
        }
        let [(near, _), (far, _)] = arena.spawns;
        assert_eq!(near, turned(far));
    }
}

#[test]
fn no_vent_is_under_a_block_or_a_start() {
    for place in Place::ALL {
        let arena = place.arena();
        for vent in &arena.vents {
            for solid in &arena.solids {
                // A little room beside it, so that nothing on the way up is hit.
                assert!(!solid.under(vent.at, vent.radius - fp_int(4)), "{vent:?} is under {solid:?}");
            }
            for (start, _) in arena.spawns {
                assert!((start.flat() - vent.at).length() > vent.radius * 3);
            }
        }
    }
}

/// Standing in a vent, a mech is thrown higher than it could jump, for no energy.
#[test]
fn a_vent_throws_a_mech_up() {
    let mut world = world(Place::Shipfall);
    let vent = world.arena.vents[1];
    world.mechs[0].position = Vec3Fp::ZERO.with_flat(vent.at);
    let mut highest = Fp::ZERO;
    let mut left_the_ground = None;
    for tick in 0..vent.first + 400 {
        world.step(&[Input::default(); 2]);
        let mech = &world.mechs[0];
        if !mech.grounded && left_the_ground.is_none() {
            left_the_ground = Some(tick);
        }
        highest = highest.max(mech.position.y);
    }
    assert_eq!(left_the_ground, Some(vent.first), "it must not lift before it erupts");
    assert!(highest > 150, "it only got to {highest}");
    assert_eq!(world.mechs[0].energy, world.tuning.energy_max);
}

/// The steam between two mechs breaks a lock, and it comes back once the steam is gone.
#[test]
fn a_vent_cuts_the_line_of_sight() {
    let mut world = world(Place::Shipfall);
    let great = world.arena.vents[0];
    let mut seen = [false; 2];
    while world.tick < great.first + 500 {
        let erupts = matches!(great.blow(world.tick), Blow::Erupts(part) if part > Fp::lit("0.3"));
        world.step(&[Input::default(), Input { yaw: 0x8000, ..Input::default() }]);
        if world.tick > 100 {
            seen[usize::from(erupts)] |= world.mechs[0].locked;
        }
    }
    assert_eq!(seen, [true, false], "locked in the open, and locked through the steam");
    assert!(world.mechs[0].locked, "it should have locked again");
}

/// Straight down the hull on the afterburner, from one end to the other.
#[test]
fn an_afterburner_goes_through_the_wreck() {
    let mut world = world(Place::Shipfall);
    let start = Vec3Fp::ints(-740, 0, 0);
    world.mechs[0].position = start;
    // Before any vent goes off.
    for tick in 0..240 {
        let buttons = if tick < 60 { Buttons::AFTERBURNER } else { Buttons::default() };
        // A quarter turn to the right is +x.
        world.step(&[Input { yaw: 0xC000, buttons, ..Input::default() }, Input::default()]);
        assert!(!world.events.iter().any(|event| event.mech == 0 && matches!(event.kind, EventKind::HitWall { .. })));
    }
    let went = world.mechs[0].position.x - start.x;
    assert!(went > 500, "it only went {went} m");
}

/// What the hole in the drum does to a mech that hangs in the air at `height`, or stands.
fn dragged(height: i32, buttons: Buttons) -> (Fp, Fp) {
    let mut world = world(Place::Drum);
    let breach = world.arena.breach.expect("the drum has a hole");
    world.tick = breach.first - 1;
    world.mechs[0].position = Vec3Fp::ints(0, height, 170);
    for _ in 0..240 {
        world.step(&[Input { buttons, ..Input::default() }, Input::default()]);
        assert_eq!(world.mechs[0].velocity.flat().length(), 0, "it drifts, and its own speed stays what it was");
    }
    (fp_int(170) - world.mechs[0].position.z, world.mechs[0].position.y)
}

/// The rushing air carries off what flies. What stands only slides a little.
#[test]
fn the_hole_drags_in_what_flies() {
    let (flying, _) = dragged(150, Buttons::HOVER);
    let (standing, height) = dragged(0, Buttons::default());
    assert!(flying > 100, "it was only dragged {flying} m");
    assert!(standing > 15 && standing < 60, "it slid {standing} m");
    assert_eq!(height, 0);
}

/// A mech can always walk out against it, and climb out of it.
#[test]
fn nobody_is_stuck_in_the_hole() {
    let mut world = world(Place::Drum);
    let breach = world.arena.breach.expect("the drum has a hole");
    world.tick = breach.first;
    world.mechs[0].position = Vec3Fp::ints(0, 0, 30);
    for _ in 0..300 {
        world.step(&[Input { move_forward: -127, ..Input::default() }, Input::default()]);
    }
    let walked = world.mechs[0].position.z - fp_int(30);
    assert!(walked > 40, "it only got {walked} m away");

    world.tick = breach.first + 60;
    world.mechs[0].position = Vec3Fp::ints(0, 0, 60);
    for _ in 0..120 {
        world.step(&[Input { buttons: Buttons::JUMP, ..Input::default() }, Input::default()]);
    }
    let height = world.mechs[0].position.y;
    assert!(height > 25, "it only got {height} m up");
}

/// What a fight between two bots is like in each place, over a few seeds.
#[test]
fn bots_can_fight_everywhere() {
    for place in Place::ALL {
        let mut of_all = 0;
        for seed in 0..4_u32 {
            let mut world = world(place);
            let mut bots = [Bot::new(seed * 2 + 1, 0), Bot::new(seed * 2 + 2, 0x8000)];
            let (mut hits, mut blind, mut longest, mut stuck, mut worst, mut broken) = (0, 0_u32, 0, [0_u32; 2], 0, 0);
            let mut high = 0;
            for _ in 0..10_800 {
                let inputs = [0, 1].map(|index| bots[index].think(&world, index));
                world.step(&inputs);
                for event in &world.events {
                    hits += u32::from(matches!(event.kind, EventKind::Hit { .. }));
                    broken += u32::from(matches!(event.kind, EventKind::PropBroken { .. }));
                }
                blind = if world.mechs.iter().any(|mech| mech.locked) { 0 } else { blind + 1 };
                longest = longest.max(blind);
                for (mech, stuck) in world.mechs.iter().zip(&mut stuck) {
                    *stuck = if mech.velocity.flat().length() < 3 && mech.alive() { *stuck + 1 } else { 0 };
                    worst = worst.max(*stuck);
                    high += u32::from(mech.position.y > 60);
                }
            }
            let kills: u16 = world.mechs.iter().map(|mech| mech.kills).sum();
            println!(
                "{:9} seed {seed}: {kills} kills, {hits} hits, {broken} props, {}% up high, at most {:.1} s with no lock, {:.1} s standing",
                place.name(),
                high / 216,
                f64::from(longest) / 60.0,
                f64::from(worst) / 60.0
            );
            assert!(kills >= 1, "nobody gets anywhere");
            assert!(longest < 60 * 25, "they lost each other for {longest} ticks");
            of_all += kills;
        }
        // One fight in fifty is a slow one, so it takes all of them to tell.
        assert!(of_all >= 14, "{of_all} kills in twelve minutes");
    }
}

/// The same start and the same inputs reach the same end on every machine, in every place.
#[test]
fn a_fight_in_the_wreck_reaches_the_known_checksum() {
    assert_eq!(after_two_minutes(Place::Shipfall), "175465d6ead2e63e");
}

#[test]
fn a_fight_on_the_starship_reaches_the_known_checksum() {
    assert_eq!(after_two_minutes(Place::Headlong), "7fda2434920f30d5");
}

#[test]
fn a_fight_in_the_forge_reaches_the_known_checksum() {
    assert_eq!(after_two_minutes(Place::Forge), "4c2eec2f24ff86b5");
}

fn after_two_minutes(place: Place) -> String {
    let mut world = world(place);
    let mut bots = [Bot::new(1, 0), Bot::new(2, 0x8000)];
    for _ in 0..7_200 {
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
    }
    format!("{:016x}", world.checksum())
}

#[test]
fn a_fight_in_the_drum_reaches_the_known_checksum() {
    let mut world = world(Place::Drum);
    let mut bots = [Bot::new(1, 0), Bot::new(2, 0x8000)];
    for _ in 0..7_200 {
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
    }
    assert_eq!(format!("{:016x}", world.checksum()), "2a4d62f72c13bb5f");
}

/// The place is part of the arena, so two worlds in different places are different.
#[test]
fn the_colony_has_no_vents_and_no_ice() {
    let arena = Arena::colony();
    assert!(arena.breach.is_none());
    assert!(arena.vents.is_empty() && arena.melts.is_empty());
    assert!((0..arena.solids.len()).all(|solid| arena.stuff(solid) == mech_sim::Stuff::Metal));
}

/// Whoever rides a lane at speed must not meet anything on it or just past its ends.
#[test]
fn nothing_stands_on_a_lane() {
    for place in Place::ALL {
        let arena = place.arena();
        for lane in &arena.lanes {
            let twin = |other: &&Lane| other.min == -lane.max && other.max == -lane.min && other.flow == -lane.flow;
            assert!(arena.lanes.iter().any(|other| twin(&other)), "{lane:?} has no twin");
            // A mech's half width beside it, and a second's coasting past the end.
            let (beside, past) = (fp_int(5), fp_int(60));
            let blocks = arena.solids.iter().chain(arena.props().iter().map(|prop| &prop.solid));
            for solid in blocks.filter(|solid| solid.min.y < LANE_REACH + fp_int(5)) {
                let clear = solid.min.x >= lane.max.x + beside
                    || solid.max.x <= lane.min.x - beside
                    || solid.min.z >= lane.max.z + past
                    || solid.max.z <= lane.min.z - past;
                assert!(clear, "{solid:?} is in the way of {lane:?} in the {}", place.name());
            }
        }
    }
}

/// A mech that only stands there is carried along, keeps the speed as it leaves, and then slows down.
#[test]
fn a_lane_carries_a_mech_to_its_end() {
    let mut world = world(Place::Headlong);
    let lane = world.arena.lanes[0];
    let start = Vec3Fp::ints(170, 0, 500);
    world.mechs[0].position = start;
    for _ in 0..300 {
        world.step(&[Input::default(); 2]);
    }
    let mech = &world.mechs[0];
    assert_eq!(mech.velocity.flat(), lane.flow, "it stands still on the lane");
    let went = start.z - mech.position.z;
    // It slides for the first second.
    assert!(went > 460 && went < 500, "it went {went} m in 5 seconds");
    assert_eq!(mech.energy, world.tuning.energy_max);
    while lane.carries(world.mechs[0].position) {
        world.step(&[Input::default(); 2]);
    }
    let left_at = world.mechs[0].position.z;
    assert!(world.mechs[0].velocity.flat().length() > 90, "it has to keep its speed");
    for _ in 0..120 {
        world.step(&[Input::default(); 2]);
    }
    let coasted = left_at - world.mechs[0].position.z;
    assert!(coasted > 25 && coasted < 60, "it coasted {coasted} m");
    assert_eq!(world.mechs[0].velocity, Vec3Fp::ZERO);
}

/// Boosting with a lane adds up, against it goes nowhere, and a climb gets out of it.
#[test]
fn a_mech_moves_on_a_lane_as_it_does_on_the_ground() {
    let speed = |forward: i8, buttons: Buttons| {
        let mut world = world(Place::Headlong);
        world.mechs[0].position = Vec3Fp::ints(170, 0, 400);
        for _ in 0..150 {
            world.step(&[Input { move_forward: forward, buttons, ..Input::default() }, Input::default()]);
        }
        (-world.mechs[0].velocity.z, world.mechs[0].position.y)
    };
    let tuning = Tuning::default();
    let near = |speed: Fp, to: Fp| (speed - to).abs() < 1;
    assert!(near(speed(127, Buttons::default()).0, tuning.boost_speed + fp_int(100)));
    assert!(near(speed(-127, Buttons::default()).0, fp_int(100) - tuning.boost_speed));
    let (up, height) = speed(0, Buttons::JUMP);
    assert!(height > 40 && up < 60, "{up} m/s at {height} m");
}

/// Down the avenue and through the hangar on the afterburner.
#[test]
fn an_afterburner_goes_through_the_hangar() {
    let mut world = world(Place::Headlong);
    world.mechs[0].position = Vec3Fp::ints(-300, 0, 400);
    world.mechs[1].position = Vec3Fp::ints(900, 0, -900);
    let mut tick = 0;
    // A hall stands across the way further on.
    while world.mechs[0].position.z > 0 {
        assert!(tick < 200, "it only got to {}", world.mechs[0].position.z);
        let buttons = if tick < 60 { Buttons::AFTERBURNER } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }, Input::default()]);
        assert!(!world.events.iter().any(|event| matches!(event.kind, EventKind::HitWall { .. })));
        tick += 1;
    }
}

/// Off the edge of a deck with nothing pressed: the storm takes a tenth, and throws the mech back up
/// higher than it started.
#[test]
fn a_storm_throws_back_whoever_falls_into_it() {
    let mut world = world(Place::Refinery);
    // Over the hole in the great deck, beside the column.
    let start = Vec3Fp::ints(52, 150, 52);
    world.mechs[0].position = start;
    world.mechs[0].energy = Fp::ZERO;
    let (mut struck, mut highest) = (0, Fp::ZERO);
    for _ in 0..420 {
        world.step(&[Input::default(); 2]);
        struck += world.events.iter().filter(|event| matches!(event.kind, EventKind::Struck { .. })).count();
        let mech = &world.mechs[0];
        assert!(mech.position.y > 10, "it fell through the storm");
        if struck == 1 {
            assert_eq!(mech.energy, world.tuning.energy_max);
            assert!(mech.armor < world.tuning.armor_max && mech.armor > world.tuning.armor_max * 4 / 5);
            highest = highest.max(mech.position.y);
        }
    }
    assert!(struck >= 1);
    assert!(highest > start.y + fp_int(30), "thrown up to {highest}");
}

/// What is down in the clouds can't be locked on to, and what has come back out of them can.
#[test]
fn clouds_hide_a_mech() {
    let mut world = world(Place::Refinery);
    for (height, locks) in [(100, true), (36, false), (100, true)] {
        for _ in 0..90 {
            // Both held in the open air beside the causeway, one looking straight at the other.
            for (mech, z) in world.mechs.iter_mut().zip([240, 180]) {
                (mech.position, mech.velocity) = (Vec3Fp::ints(-90, height, z), Vec3Fp::ZERO);
            }
            world.step(&[Input::default(), Input { yaw: 0x8000, ..Input::default() }]);
        }
        assert_eq!(world.mechs[0].locked, locks, "{height} m up");
    }
}

/// Bots leap from deck to deck and now and then miss, but they aren't always in the clouds.
#[test]
fn bots_mind_the_edges_of_the_decks() {
    let (mut struck, mut over_nothing, ticks) = (0_u32, 0_u32, 14_400);
    for seed in 0..4_u32 {
        let mut world = world(Place::Refinery);
        let mut bots = [Bot::new(seed * 2 + 1, 0), Bot::new(seed * 2 + 2, 0x8000)];
        for _ in 0..ticks {
            let inputs = [0, 1].map(|index| bots[index].think(&world, index));
            world.step(&inputs);
            struck += world.events.iter().filter(|event| matches!(event.kind, EventKind::Struck { .. })).count() as u32;
            let adrift =
                |mech: &&mech_sim::Mech| world.arena.deck_under(mech.position.flat(), mech.position.y + fp_int(4)).is_none();
            over_nothing += world.mechs.iter().filter(adrift).count() as u32;
        }
    }
    let minutes = 4 * ticks / 3_600;
    println!("struck {struck} times in {minutes} minutes, {}% of the time over nothing", over_nothing * 100 / (8 * ticks));
    assert!(struck < 3 * minutes, "struck {struck} times in {minutes} minutes");
}

#[test]
fn a_fight_over_the_storm_reaches_the_known_checksum() {
    assert_eq!(after_two_minutes(Place::Refinery), "0c8e9c660428735b");
}

/// Standing in a channel costs a mech dearly, nobody gets the credit, and beside it is safe.
#[test]
fn the_channels_burn_whoever_stands_in_them() {
    let mut world = world(Place::Forge);
    let channel = world.arena.melts[2];
    let burnt = |world: &mut World, at: Vec3Fp| {
        world.mechs[0].position = at;
        let before = world.mechs[0].armor;
        (0..60).for_each(|_| world.step(&[Input::default(); 2]));
        before - world.mechs[0].armor
    };
    let middle = Vec3Fp::ZERO.with_flat(channel.min + (channel.max - channel.min).scaled(Fp::lit("0.5")));
    assert_eq!(burnt(&mut world, middle), 260);
    let beside = middle.with_flat(mech_sim::Vec2Fp::new(channel.min.x - fp_int(6), middle.z));
    assert_eq!(burnt(&mut world, beside), 0);
    world.mechs[0].position = middle;
    (0..1_000).for_each(|_| world.step(&[Input::default(); 2]));
    assert_eq!(world.mechs[1].kills, 0);
}

/// One jump at a run gets a mech over a channel without a burn.
#[test]
fn a_jump_clears_a_channel() {
    let mut world = world(Place::Forge);
    let channel = world.arena.melts[3];
    world.mechs[0].position = Vec3Fp::new(fp_int(300), Fp::ZERO, channel.max.z + fp_int(100));
    for _ in 0..180 {
        let near = world.mechs[0].position.z < channel.max.z + fp_int(12);
        let buttons = if near { Buttons::JUMP } else { Buttons::default() };
        world.step(&[Input { move_forward: 127, buttons, ..Input::default() }, Input::default()]);
        assert!(!world.events.iter().any(|event| matches!(event.kind, EventKind::Burned { .. })));
    }
    assert!(world.mechs[0].position.z < channel.min.z);
}

/// The wave comes down the channel after the pour, and reaches a mech that is low over it.
#[test]
fn the_wave_burns_who_is_low_over_a_channel() {
    let mut world = world(Place::Forge);
    let channel = world.arena.melts[2];
    let mut when = Vec::new();
    for tick in 0..1_500 {
        world.mechs[0].position = Vec3Fp::new(fp_int(60), fp_int(15), channel.max.z - fp_int(20));
        world.mechs[0].velocity = Vec3Fp::ZERO;
        world.step(&[Input::default(); 2]);
        if world.events.iter().any(|event| event.mech == 0 && matches!(event.kind, EventKind::Burned { .. })) {
            when.push(tick);
        }
    }
    let poured = (0..1_500).find(|tick| matches!(Pour::at(*tick), Pour::Falls(_))).unwrap();
    let (first, last) = (when[0], *when.last().unwrap());
    assert!(first > poured + 60 && last < poured + 240, "it burned from {first} to {last}, and the ladle opened at {poured}");
}

/// What the heat costs two bots. They should mind it, and not die of it.
#[test]
fn bots_keep_out_of_the_fire() {
    let (mut burnt, mut lost) = (Fp::ZERO, 0);
    for seed in 0..8_u32 {
        let mut world = world(Place::Forge);
        let mut bots = [Bot::new(seed * 2 + 1, 0), Bot::new(seed * 2 + 2, 0x8000)];
        for _ in 0..7_200 {
            let inputs = [0, 1].map(|index| bots[index].think(&world, index));
            world.step(&inputs);
            for event in &world.events {
                match event.kind {
                    EventKind::Burned { damage } => burnt += damage,
                    EventKind::Destroyed { by } if by == event.mech => lost += 1,
                    _ => {}
                }
            }
        }
    }
    println!("{burnt} armor burnt off in sixteen minutes, and {lost} destroyed by it");
    assert!(burnt > 0 && burnt < 24_000 && lost < 12);
}

/// Whoever stands in the water is struck when the ring gets there, and whoever jumps or stands on something is not.
#[test]
fn a_surge_strikes_what_touches_the_water() {
    let first = Place::Tether.arena().surge.expect("the cable has one").first;
    let struck = |at: Vec3Fp, jump: Option<u32>| {
        let mut world = world(Place::Tether);
        world.mechs[0].position = at;
        let mut when = None;
        for tick in 0..first + 300 {
            let buttons = if jump == Some(tick) { Buttons::JUMP } else { Buttons::default() };
            world.step(&[Input { buttons, ..Input::default() }, Input::default()]);
            if world.events.iter().any(|event| event.mech == 0 && matches!(event.kind, EventKind::Shocked { .. })) {
                assert_eq!(when, None, "once is enough");
                when = Some(tick);
            }
        }
        (when, world.mechs[0].armor)
    };
    let full = Tuning::default().armor_max;
    let start = Vec3Fp::ints(0, 0, 440);
    let (when, armor) = struck(start, None);
    assert_eq!(when, Some(first + 440 / 5 + 1));
    assert!(armor < full && armor > full / 2);
    assert_eq!(struck(start, Some(first + 440 / 5 - 20)), (None, full), "it jumped");
    assert_eq!(struck(Vec3Fp::ints(-132, 9, 300), None), (None, full), "it stood on a barge");
}

/// Under the foot of the cable from one start to the other, between its legs.
#[test]
fn an_afterburner_goes_under_the_foot_of_the_cable() {
    let mut world = world(Place::Tether);
    world.mechs[0].position = Vec3Fp::ints(0, 0, 340);
    world.mechs[1].position = Vec3Fp::ints(700, 0, -700);
    for tick in 0..240 {
        let buttons = if tick < 60 { Buttons::AFTERBURNER } else { Buttons::default() };
        world.step(&[Input { buttons, ..Input::default() }, Input::default()]);
        assert!(!world.events.iter().any(|event| event.mech == 0 && matches!(event.kind, EventKind::HitWall { .. })));
    }
    assert!(world.mechs[0].position.z < -150, "it only got to {}", world.mechs[0].position.z);
}

#[test]
fn a_fight_at_the_tether_reaches_the_known_checksum() {
    let mut world = world(Place::Tether);
    let mut bots = [Bot::new(1, 0), Bot::new(2, 0x8000)];
    for _ in 0..7_200 {
        let inputs = [0, 1].map(|index| bots[index].think(&world, index));
        world.step(&inputs);
    }
    assert_eq!(format!("{:016x}", world.checksum()), "11c2ca139487469e");
}
